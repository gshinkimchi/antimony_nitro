//! Notes: Markdown to XHTML the way maddy does it inside libSBML, written
//! with the line breaks and indentation of libSBML's XML writer.

use crate::bail;
use crate::model::*;
use std::borrow::Cow;

/// Escapes text as libSBML does: an `&` that already starts an entity stays.
pub fn escape(b: &[u8], out: &mut Vec<u8>) {
    let (mut from, mut i) = (0, 0);
    loop {
        i = find(b, i, |c| (c == b'&') | (c == b'\'') | (c == b'<') | (c == b'>') | (c == b'"'));
        let e: &[u8] = match b.get(i) {
            Some(b'&') if starts_entity(&b[i..]) => {
                i += 1;
                continue;
            }
            Some(b'&') => b"&amp;",
            Some(b'\'') => b"&apos;",
            Some(b'<') => b"&lt;",
            Some(b'>') => b"&gt;",
            Some(_) => b"&quot;",
            None => break,
        };
        out.extend_from_slice(&b[from..i]);
        out.extend_from_slice(e);
        i += 1;
        from = i;
    }
    out.extend_from_slice(&b[from..]);
}

fn starts_entity(b: &[u8]) -> bool {
    for e in [&b"&amp;"[..], b"&apos;", b"&lt;", b"&gt;", b"&quot;"] {
        if b.starts_with(e) {
            return true;
        }
    }
    if b.len() > 3 && b[1] == b'#' {
        let (hex, d) = if b[2] == b'x' { (true, &b[3..]) } else { (false, &b[2..]) };
        let n = d.iter().take_while(|c| if hex { c.is_ascii_hexdigit() } else { c.is_ascii_digit() }).count();
        return n > 0 && d.get(n) == Some(&b';');
    }
    false
}

fn has(b: &[u8], what: &[u8]) -> bool {
    let mut i = 0;
    loop {
        i = find(b, i, |c| c == what[0]);
        if i == b.len() || b[i..].starts_with(what) {
            return i < b.len();
        }
        i += 1;
    }
}

fn replace(b: &[u8], what: &[u8], with: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len() + 16);
    let (mut from, mut i) = (0, 0);
    loop {
        i = find(b, i, |c| c == what[0]);
        if i == b.len() {
            break;
        }
        if b[i..].starts_with(what) {
            out.extend_from_slice(&b[from..i]);
            out.extend_from_slice(with);
            i += what.len();
            from = i;
        } else {
            i += 1;
        }
    }
    out.extend_from_slice(&b[from..]);
    out
}

/// `trimAndRemoveDoubleSpaces`
fn tidy(b: &[u8]) -> Cow<'_, [u8]> {
    let space = |c: &u8| matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c);
    let from = b.iter().position(|c| !space(c)).unwrap_or(b.len());
    let to = b.iter().rposition(|c| !space(c)).map_or(from, |i| i + 1);
    let b = &b[from..to];
    if !has(b, b"  ") && !has(b, b"```") {
        return b.into();
    }
    let mut out = Vec::with_capacity(b.len());
    for c in b {
        if *c != b' ' || out.last() != Some(&b' ') {
            out.push(*c);
        }
    }
    replace(&out, b"```", b"").into()
}

/// `[text](url "title")`, from the `[` on: text, url, title and total length.
type Link = ((usize, usize), (usize, usize), Option<(usize, usize)>, usize);

fn link(b: &[u8], titled: bool) -> Option<Link> {
    let skip = |mut i: usize| {
        while b.get(i) == Some(&b' ') {
            i += 1;
        }
        i
    };
    let end = b.iter().position(|c| *c == b']')?;
    if b.get(end + 1) != Some(&b'(') {
        return None;
    }
    let from = skip(end + 2);
    let mut to = from;
    while to < b.len() && !matches!(b[to], b')' | b' ' | b'"') {
        to += 1;
    }
    let mut i = skip(to);
    let mut title = None;
    if titled {
        if b.get(i) != Some(&b'"') {
            return None;
        }
        let e = i + 1 + b[i + 1..].iter().position(|c| *c == b'"')?;
        title = Some((i + 1, e));
        i = skip(e + 1);
    }
    if b.get(i) != Some(&b')') {
        return None;
    }
    Some(((1, end), (from, to), title, i + 1))
}

fn links(b: Vec<u8>, titled: bool) -> Vec<u8> {
    if !b.contains(&b'[') {
        return b;
    }
    let mut out = Vec::with_capacity(b.len() + 32);
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'[' {
            let s = &b[i..];
            if let Some((t, u, title, n)) = link(s, titled) {
                out.extend_from_slice(b"<a href=\"");
                out.extend_from_slice(&s[u.0..u.1]);
                if let Some(q) = title {
                    out.extend_from_slice(b"\" title=\"");
                    out.extend_from_slice(&s[q.0..q.1]);
                }
                out.extend_from_slice(b"\">");
                out.extend_from_slice(&s[t.0..t.1]);
                out.extend_from_slice(b"</a>");
                i += n;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

/// `\*\*(?!\s)(.*?[^\s])\*\*`
fn strong(b: Vec<u8>) -> Vec<u8> {
    let find = |from: usize| (from..b.len().saturating_sub(1)).find(|i| b[*i] == b'*' && b[*i + 1] == b'*');
    let space = |c: u8| matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c);
    let mut out = Vec::with_capacity(b.len() + 32);
    let mut i = 0;
    while let Some(s) = find(i) {
        let text = s + 2;
        let mut end = None;
        if text < b.len() && !space(b[text]) {
            let mut from = text + 1;
            while let Some(e) = find(from) {
                if !space(b[e - 1]) {
                    end = Some(e);
                    break;
                }
                from = e + 1;
            }
        }
        match end {
            Some(e) => {
                out.extend_from_slice(&b[i..s]);
                out.extend_from_slice(b"<strong>");
                out.extend_from_slice(&b[text..e]);
                out.extend_from_slice(b"</strong>");
                i = e + 2;
            }
            None => {
                out.extend_from_slice(&b[i..s + 1]);
                i = s + 1;
            }
        }
    }
    out.extend_from_slice(&b[i..]);
    out
}

/// `\*([^\*]*)\*`
fn italic(b: Vec<u8>) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len() + 16);
    let mut i = 0;
    while let Some(s) = b[i..].iter().position(|c| *c == b'*') {
        let s = i + s;
        let Some(e) = b[s + 1..].iter().position(|c| *c == b'*') else { break };
        let e = s + 1 + e;
        out.extend_from_slice(&b[i..s]);
        out.extend_from_slice(b"<i>");
        out.extend_from_slice(&b[s + 1..e]);
        out.extend_from_slice(b"</i>");
        i = e + 1;
    }
    out.extend_from_slice(&b[i..]);
    out
}

/// Whether `_text_` could be emphasis: an underscore that opens and a later
/// one that closes a word.
fn emphasis(b: &[u8]) -> bool {
    let word = |c: Option<&u8>| c.is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_');
    let mut open = false;
    for (i, c) in b.iter().enumerate() {
        if *c == b'_' {
            if open && !word(b.get(i + 1)) {
                return true;
            }
            if i == 0 || !word(b.get(i - 1)) {
                open = true;
            }
        }
    }
    false
}

fn inline(line: &[u8]) -> R<Cow<'_, [u8]>> {
    let marks = |c| (c == b'`') | (c == b'[') | (c == b'~') | (c == b'_') | (c == b'*');
    if find(line, 0, marks) == line.len() {
        return Ok(line.into());
    }
    if line.contains(&b'`') || has(line, b"![") || has(line, b"~~") {
        bail!();
    }
    let mut l = links(line.to_vec(), true);
    l = links(l, false);
    if emphasis(&l) {
        bail!();
    }
    if l.contains(&b'*') {
        l = italic(strong(l));
    }
    Ok(l.into())
}

/// Replays libSBML's XML writer, whose indentation depends on what came last.
struct Xml<'a> {
    out: &'a mut Vec<u8>,
    indent: usize,
    in_start: bool,
    in_text: bool,
    skip: bool,
    /// The names of the open elements, one after the other.
    names: Vec<u8>,
    /// Per open element: where its name starts, and whether it has text of its
    /// own.
    open: Vec<(usize, bool)>,
}

impl Xml<'_> {
    fn new_line(&mut self) {
        self.out.push(b'\n');
        self.out.resize(self.out.len() + 2 * self.indent, b' ');
    }

    fn start(&mut self, tag: &[u8]) {
        if self.in_start {
            self.out.push(b'>');
            self.indent += 1;
        }
        self.in_start = true;
        if self.in_text && self.skip {
            self.skip = false;
        } else {
            self.new_line();
        }
        self.out.push(b'<');
        self.out.extend_from_slice(tag);
        self.open.push((self.names.len(), false));
        self.names.extend_from_slice(tag.split(|c| *c == b' ').next().unwrap());
    }

    fn text(&mut self, t: &[u8]) {
        if self.in_start {
            self.in_start = false;
            self.out.push(b'>');
        }
        escape(t, self.out);
        self.in_text = true;
        self.skip = true;
        if let Some(e) = self.open.last_mut() {
            e.1 = true;
        }
    }

    fn end(&mut self) {
        let (name, text) = self.open.pop().unwrap();
        if self.in_start {
            self.in_start = false;
            self.out.extend_from_slice(b"/>");
            self.names.truncate(name);
            return;
        }
        if self.in_text || text {
            self.in_text = false;
            self.skip = false;
        } else {
            self.indent -= 1;
            self.new_line();
        }
        self.out.extend_from_slice(b"</");
        self.out.extend_from_slice(&self.names[name..]);
        self.out.push(b'>');
        self.names.truncate(name);
    }

    /// One block of HTML as maddy writes it.
    fn block(&mut self, h: &[u8]) -> R<()> {
        let mut i = 0;
        while i < h.len() {
            if h[i] != b'<' {
                let e = h[i..].iter().position(|c| *c == b'<').map_or(h.len(), |e| i + e);
                let t = &h[i..e];
                // The XML reader drops text that is only white space.
                if t.iter().any(|c| !matches!(c, b' ' | b'\t' | b'\n' | b'\r')) {
                    if t.contains(&b'&') {
                        let t = replace(&replace(t, b"&lt;", b"<"), b"&gt;", b">");
                        self.text(&replace(&t, b"&amp;", b"&"));
                    } else {
                        self.text(t);
                    }
                }
                i = e;
                continue;
            }
            // Attribute values cannot hold a `>`: it was encoded.
            let Some(e) = h[i..].iter().position(|c| *c == b'>') else { bail!() };
            let tag = &h[i + 1..i + e];
            i += e + 1;
            if tag[0] == b'/' {
                if self.open.last().map(|o| &self.names[o.0..]) != Some(&tag[1..]) {
                    bail!();
                }
                self.end();
            } else if tag[tag.len() - 1] == b'/' {
                self.start(&tag[..tag.len() - 1]);
                self.end();
            } else {
                let mut t = Vec::with_capacity(tag.len());
                // name attr="value" attr="value"
                for (k, part) in tag.split(|c| *c == b'"').enumerate() {
                    if k % 2 == 0 {
                        t.extend_from_slice(part);
                    } else {
                        let v = replace(&replace(part, b"&lt;", b"<"), b"&gt;", b">");
                        t.push(b'"');
                        escape(&replace(&v, b"&amp;", b"&"), &mut t);
                        t.push(b'"');
                    }
                }
                self.start(&t);
            }
        }
        Ok(())
    }
}

enum Block {
    None,
    Paragraph(Vec<u8>),
    /// Whether it is ordered, and its HTML so far.
    List(bool, Vec<u8>),
    Table(Vec<u8>),
}

/// The length of the mark that starts a list item, if there is one.
fn item(line: &[u8], ordered: bool) -> Option<usize> {
    let mark = line.len() > 1 && line[1] == b' ';
    if !ordered {
        return (mark && b"+*-".contains(&line[0])).then_some(2);
    }
    if mark && line[0] == b'*' {
        return Some(2);
    }
    let n = line.iter().take_while(|c| c.is_ascii_digit()).count();
    (n > 0 && line[0] != b'0' && line[n..].starts_with(b". ")).then_some(n + 2)
}

fn cells(line: &[u8]) -> Vec<&[u8]> {
    line.split(|c| *c == b'|').map(<[u8]>::trim_ascii).filter(|c| !c.is_empty()).collect()
}

fn row(line: &[u8], tag: &[u8], out: &mut Vec<u8>) -> R<()> {
    out.extend_from_slice(b"<tr>");
    for c in cells(line) {
        out.extend_from_slice(&[&b"<"[..], tag, b">", &inline(c)?, b"</", tag, b">"].concat());
    }
    out.extend_from_slice(b"</tr>");
    Ok(())
}

/// Whether this is one paragraph without any marks, which only needs its line
/// ends replaced.
fn plain(t: &[u8]) -> bool {
    let mark = |c: u8| {
        ((c < b' ') & (c != b'\n'))
            | (c == b'&') | (c == b'<') | (c == b'>') | (c == b'"')
            | (c == b'`') | (c == b'[') | (c == b'~') | (c == b'_') | (c == b'*')
            | (c == 0xef)
    };
    if !t.first().is_some_and(u8::is_ascii_alphabetic) || t.ends_with(b" ") || t.ends_with(b"\n") {
        return false;
    }
    if find(t, 0, mark) < t.len() || has(t, b"  ") || has(t, b"\n\n") {
        return false;
    }
    // The first two lines may start a table.
    let second = t.split(|c| *c == b'\n').nth(1);
    second.is_none_or(|l| l.iter().any(|c| !b"|-: ".contains(c)))
}

/// What comes before and after the text of a plain paragraph.
fn frame(depth: usize) -> (&'static [u8], &'static [u8]) {
    if depth == 2 {
        (
            b"\n    <notes>\n      <body xmlns=\"http://www.w3.org/1999/xhtml\">\n        <p>",
            b" </p>\n      </body>\n    </notes>",
        )
    } else {
        (
            b"\n        <notes>\n          <body xmlns=\"http://www.w3.org/1999/xhtml\">\n            <p>",
            b" </p>\n          </body>\n        </notes>",
        )
    }
}

/// Adds the `<notes>` element for the pieces of text to `out`. The `depth` of
/// the model is 2, that of everything else 4.
pub fn write(pieces: &[&[u8]], depth: usize, out: &mut Vec<u8>) -> R<()> {
    let [text] = pieces else { return convert(pieces, depth, out) };
    if !plain(text) {
        return convert(pieces, depth, out);
    }
    let (before, after) = frame(depth);
    out.extend_from_slice(before);
    let from = out.len();
    escape(text, out);
    out[from..].iter_mut().filter(|c| **c == b'\n').for_each(|c| *c = b' ');
    out.extend_from_slice(after);
    Ok(())
}

fn convert(pieces: &[&[u8]], depth: usize, out: &mut Vec<u8>) -> R<()> {
    let joined: Cow<[u8]> = if let [one] = pieces { (*one).into() } else { pieces.join(&b'\n').into() };
    if joined.iter().any(|c| *c < b' ' && *c != b'\n' && *c != b'\t') {
        bail!();
    }
    if has(&joined, &[0xef, 0xbf, 0xbe]) || has(&joined, &[0xef, 0xbf, 0xbf]) {
        bail!();
    }
    let t = tidy(&joined);
    if has(&t, b"&#") {
        bail!();
    }
    if t.is_empty() || t[0] == b'<' || has(&t, b"\"\"\"") {
        bail!();
    }
    let t = if t.contains(&b'&') { replace(&replace(&t, b"&", b"&amp;"), b"&amp;amp;", b"&amp;").into() } else { t };
    let t = if t.contains(&b'<') { replace(&t, b"<", b"&lt;").into() } else { t };
    let t = if t.contains(&b'>') { replace(&t, b">", b"&gt;").into() } else { t };

    let mut x = Xml { out, indent: depth, in_start: false, in_text: false, skip: false, names: Vec::new(), open: Vec::new() };
    x.start(b"notes");
    x.start(b"body xmlns=\"http://www.w3.org/1999/xhtml\"");
    let mut block = Block::None;
    let mut lines = t.split(|c| *c == b'\n').chain([&b""[..]]).peekable();
    while let Some(line) = lines.next() {
        match &mut block {
            Block::Paragraph(p) => {
                if line.is_empty() {
                    p.extend_from_slice(b"</p>");
                    x.block(p)?;
                    block = Block::None;
                } else {
                    p.extend_from_slice(&inline(line)?);
                    p.push(b' ');
                }
                continue;
            }
            Block::List(ordered, l) => {
                let other = item(line, !*ordered);
                if line.is_empty() {
                    l.extend_from_slice(if *ordered { b"</li></ol>" } else { b"</li></ul>" });
                    x.block(l)?;
                    block = Block::None;
                } else if let Some(n) = item(line, *ordered) {
                    l.extend_from_slice(b"</li><li>");
                    l.extend_from_slice(&inline(&line[n..])?);
                } else if other.is_some() || line.starts_with(b"  ") || line.contains(&b'\t') {
                    // A list in a list.
                    bail!();
                } else {
                    l.extend_from_slice(&inline(line)?);
                }
                continue;
            }
            Block::Table(b) => {
                if line.is_empty() {
                    b.extend_from_slice(b"</tbody></table>");
                    x.block(b)?;
                    block = Block::None;
                } else {
                    row(line, b"td", b)?;
                }
                continue;
            }
            Block::None => {}
        }
        if line.is_empty() {
            continue;
        }
        if line == b"---" {
            x.block(b"<hr/>")?;
            continue;
        }
        let marks = line.iter().take_while(|c| **c == b'#').count();
        if (1..=6).contains(&marks) && line.get(marks) == Some(&b' ') {
            let h = marks as u8 + b'0';
            let mut b = vec![b'<', b'h', h, b'>'];
            b.extend_from_slice(&inline(&line[marks + 1..])?);
            b.extend_from_slice(&[b'<', b'/', b'h', h, b'>']);
            x.block(&b)?;
            continue;
        }
        if line.contains(&b'|') && line.iter().any(|c| !matches!(c, b' ' | b'\t')) {
            if let Some(next) = lines.peek() {
                let rule = cells(next);
                let dashes = |c: &&[u8]| {
                    let c = c.strip_prefix(b":").unwrap_or(c);
                    let c = c.strip_suffix(b":").unwrap_or(c);
                    !c.is_empty() && c.iter().all(|c| *c == b'-')
                };
                if next.contains(&b'|') && rule.iter().all(dashes) && rule.len() == cells(line).len() {
                    lines.next();
                    let mut b = b"<table><thead>".to_vec();
                    row(line, b"th", &mut b)?;
                    b.extend_from_slice(b"</thead><tbody>");
                    block = Block::Table(b);
                    continue;
                }
            }
        } else {
            let ordered = line.starts_with(b"1. ");
            if line.starts_with(b"$$") || line.starts_with(b"- [") {
                bail!();
            }
            if ordered || (item(line, false).is_some()) {
                let mut l = if ordered { b"<ol><li>".to_vec() } else { b"<ul><li>".to_vec() };
                l.extend_from_slice(&inline(&line[item(line, ordered).unwrap()..])?);
                block = Block::List(ordered, l);
                continue;
            }
        }
        let mut p = b"<p>".to_vec();
        p.extend_from_slice(&inline(line)?);
        p.push(b' ');
        block = Block::Paragraph(p);
    }
    x.end();
    x.end();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The short way for plain text gives what the long way gives.
    #[test]
    fn plain_is_converted_alike() {
        let words = [
            "a", "Note", " ", "  ", "\n", "\n\n", "\n ", " \n", "1. ", "- ", "+ ", "---", "|", "|-|-|", "a | b", "# ", "#", "'",
            "(x)", ".", ":", "$$", "\u{e9}", "\u{fffe}", "\"", "&", "http://a.b/c-d?e=f", "=", "\t", "_", "*", "]", "!", "{", "\\",
        ];
        let (mut seed, mut both) = (1u64, 0);
        for _ in 0..300_000 {
            let mut text = String::new();
            let mut pick = |n: usize| {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                (seed >> 33) as usize % n
            };
            for _ in 0..1 + pick(7) {
                text += words[pick(words.len())];
            }
            for depth in [2, 4] {
                let (mut short, mut long) = (Vec::new(), Vec::new());
                let (a, b) = (write(&[text.as_bytes()], depth, &mut short), convert(&[text.as_bytes()], depth, &mut long));
                assert_eq!(a, b, "{text:?}");
                if a.is_ok() {
                    assert_eq!(String::from_utf8(short), String::from_utf8(long), "{text:?}");
                    both += plain(text.as_bytes()) as u32;
                }
            }
        }
        assert!(both > 10_000, "{both}");
    }
}
