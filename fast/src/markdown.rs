//! From the notes of an SBML object to the Markdown that Antimony prints.
//!
//! Three steps, all of which can be seen in the result: libSBML writes the
//! notes out again with its own indentation (`Html`), turns that into Markdown
//! (`convert`, a port of the bundled `html2md`), and Antimony tidies it up.

use crate::bail;
use crate::model::*;

/// `XMLOutputStream`, for the notes of one object.
#[derive(Default)]
struct Html {
    out: Vec<u8>,
    indent: usize,
    in_start: bool,
    in_text: bool,
    skip_indent: bool,
}

impl Html {
    fn line(&mut self, end: bool) {
        if self.indent > 0 || end {
            self.out.push(b'\n');
        }
        for _ in 0..self.indent {
            self.out.extend_from_slice(b"  ");
        }
    }

    fn start(&mut self, name: &[u8]) {
        if self.in_start {
            self.out.push(b'>');
            self.indent += 1;
        }
        self.in_start = true;
        if self.in_text && self.skip_indent {
            self.skip_indent = false;
        } else {
            self.line(false);
        }
        self.out.push(b'<');
        self.out.extend_from_slice(name);
    }

    fn end(&mut self, name: &[u8], text: bool) {
        if self.in_start {
            self.in_start = false;
            self.out.extend_from_slice(b"/>");
            return;
        }
        if self.in_text || text {
            self.in_text = false;
            self.skip_indent = false;
        } else {
            self.indent = self.indent.saturating_sub(1);
            self.line(true);
        }
        self.out.extend_from_slice(b"</");
        self.out.extend_from_slice(name);
        self.out.push(b'>');
    }

    fn text(&mut self, t: &[u8]) {
        if self.in_start {
            self.in_start = false;
            self.out.push(b'>');
        }
        crate::notes::escape(t, &mut self.out);
        self.in_text = true;
        self.skip_indent = true;
    }
}

impl Model {
    /// Reads the notes whose start tag was read last. What Antimony prints for
    /// them ends up in `html`.
    pub fn read_notes(&mut self) -> R<Str> {
        if self.x.empty || !self.x.attrs.is_empty() {
            bail!();
        }
        let mut h = Html { out: std::mem::take(&mut self.scratch), ..Html::default() };
        h.out.clear();
        h.start(b"notes");
        // The open elements, and whether they have text in them.
        let mut stack = [(Str::default(), false); 32];
        let mut depth = 0;
        let (mut tops, mut body) = (0, false);
        // In Level 2 from Version 2 on, <html> must contain a <head> with a <title>,
        // then a <body>, and nothing else.
        let (mut page, mut kids, mut title, mut wrong) = (false, 0, false, false);
        loop {
            // Text up to the next tag.
            let from = self.pos;
            let mut i = from;
            let mut odd = false;
            let mut white = true;
            while self.src[i] != b'<' {
                match self.src[i] {
                    b' ' | b'\n' | b'\t' => {}
                    0..=31 => bail!(),
                    c => {
                        white = false;
                        odd |= c == b'&';
                    }
                }
                i += 1;
            }
            self.pos = i;
            if !white {
                if depth == 0 {
                    bail!();
                }
                let mut s = Str { off: from as u32, len: (i - from) as u32 };
                if self.b(s).contains(&b']') && self.b(s).windows(3).any(|w| w == b"]]>") {
                    bail!();
                }
                if odd {
                    s = self.decoded(s, false)?;
                    if self.b(s).iter().all(|c| matches!(c, b' ' | b'\n' | b'\t')) {
                        bail!();
                    }
                }
                h.text(self.b(s));
                stack[depth - 1].1 = true;
                wrong |= depth == 1;
            }
            if self.src[self.pos + 1] == b'/' {
                if depth == 0 {
                    break;
                }
                depth -= 1;
                let (name, text) = stack[depth];
                let name = &self.src[name.off as usize..(name.off + name.len) as usize];
                h.end(name, text);
                let at = self.pos + 2;
                if self.src[at..].len() < name.len() + 1 || &self.src[at..at + name.len()] != name {
                    bail!();
                }
                self.pos = at + name.len();
                while matches!(self.src[self.pos], b' ' | b'\n' | b'\t') {
                    self.pos += 1;
                }
                if self.src[self.pos] != b'>' {
                    bail!();
                }
                self.pos += 1;
                continue;
            }
            self.start_tag()?;
            let name = self.b(self.x.name);
            if !name.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()) {
                bail!();
            }
            h.start(name);
            let ns = match self.x.attrs.iter().position(|a| self.b(a.name) == b"xmlns") {
                Some(i) => {
                    if self.b(self.x.attrs[i].val) != b"http://www.w3.org/1999/xhtml" {
                        bail!();
                    }
                    h.out.extend_from_slice(b" xmlns=\"http://www.w3.org/1999/xhtml\"");
                    i
                }
                None => usize::MAX,
            };
            if depth == 0 {
                // libSBML wants these, in the namespace of XHTML.
                tops += 1;
                body |= matches!(name, b"body" | b"html");
                page |= name == b"html";
                if ns == usize::MAX || (tops > 1 && body) || !matches!(name, b"html" | b"body" | b"p" | b"div" | b"h1" | b"h2" | b"h3" | b"ul" | b"ol" | b"table") {
                    bail!();
                }
            }
            if depth == 1 {
                wrong |= name != [&b"head"[..], b"body", b""][kids.min(2)];
                kids += 1;
            }
            title |= depth == 2 && kids == 1 && name == b"title";
            for (i, a) in self.x.attrs.iter().enumerate() {
                if i == ns {
                    continue;
                }
                let (k, v) = (self.b(a.name), self.b(a.val));
                if v.is_empty() || !k.iter().all(|c| c.is_ascii_lowercase() || *c == b'-') {
                    bail!();
                }
                h.out.push(b' ');
                h.out.extend_from_slice(k);
                h.out.extend_from_slice(b"=\"");
                crate::notes::escape(v, &mut h.out);
                h.out.push(b'"');
            }
            if self.x.empty {
                h.end(b"", false);
            } else {
                if depth == stack.len() {
                    bail!();
                }
                stack[depth] = (self.x.name, false);
                depth += 1;
            }
        }
        if tops == 0 || (page && self.sb.level == 2 && self.sb.version > 1 && (wrong || kids != 2 || !title)) {
            bail!();
        }
        self.end_of(b"notes")?;
        h.end(b"notes", false);
        let from = self.html.len();
        let mut md = std::mem::take(&mut self.md);
        let r = convert(&h.out, &mut md).map(|_| tidy(&md, &mut self.html));
        self.md = md;
        self.scratch = h.out;
        r?;
        Ok(Str { off: from as u32, len: (self.html.len() - from) as u32 })
    }
}

/// `html2md::Converter`
struct Converter<'a> {
    html: &'a [u8],
    md: &'a mut Vec<u8>,
    chars: usize,
    /// The names of the current tag and the one before.
    tag: &'a [u8],
    before: &'a [u8],
    last: u8,
    last_but_one: u8,
    code: bool,
    pre: bool,
    list: bool,
    ordered: bool,
    number: u8,
    lists: u8,
    href: Vec<u8>,
    title: Vec<u8>,
    table: bool,
    /// In a cell or a caption.
    cell: bool,
    /// Where the rows of the table begin in `md`.
    rows: usize,
    /// The line below the cells of a header.
    rule: Vec<u8>,
}

/// Lines are broken at the next space after this many characters, and at the
/// one before if none comes for a while.
const SOFT: usize = 80;
const HARD: usize = 100;

fn convert(html: &[u8], md: &mut Vec<u8>) -> R<()> {
    // Antimony rewrites `href = ` even in plain text.
    for (i, _) in html.iter().enumerate().filter(|(i, c)| **c == b'=' && *i >= 5) {
        let before = html[..i].iter().rposition(|c| *c != b' ').map_or(0, |e| e + 1);
        let word = &html[before.saturating_sub(4)..before];
        if word.eq_ignore_ascii_case(b"href") && (before != i || word != b"href" || html[i + 1] == b' ') {
            bail!();
        }
    }
    md.clear();
    let mut c = Converter {
        html,
        md,
        chars: 0,
        tag: b"",
        before: b"",
        last: 0,
        last_but_one: 0,
        code: false,
        pre: false,
        list: false,
        ordered: false,
        number: 0,
        lists: 0,
        href: Vec::new(),
        title: Vec::new(),
        table: false,
        cell: false,
        rows: 0,
        rule: Vec::new(),
    };
    let mut i = 0;
    while i < html.len() {
        let ch = html[i];
        if ch != b'<' {
            c.content(ch);
            i += 1;
            continue;
        }
        let end = i + html[i..].iter().position(|c| *c == b'>').unwrap();
        if html[i + 1] == b'/' {
            c.enter();
            c.close(&html[i + 2..end]);
        } else {
            let itself = html[end - 1] == b'/';
            let t = &html[i + 1..end - itself as usize];
            c.enter();
            c.open(t, i + 1, end + 1)?;
            if itself {
                let tag = c.tag;
                // `<br/>` is made `<br></br>` first, unless it is not just letters.
                if t.iter().all(|c| c.is_ascii_alphabetic()) {
                    c.enter();
                }
                c.close(tag);
            }
        }
        i = end + 1;
    }
    Ok(())
}

impl<'a> Converter<'a> {
    fn see(&mut self) {
        let n = self.md.len();
        if n > 0 {
            self.last = self.md[n - 1];
            if n > 1 {
                self.last_but_one = self.md[n - 2];
            }
        }
    }

    fn put(&mut self, s: &[u8]) {
        self.md.extend_from_slice(s);
        match s.iter().rposition(|c| *c == b'\n') {
            Some(i) => self.chars = s.len() - 1 - i,
            None => self.chars += s.len(),
        }
    }

    fn enter(&mut self) {
        self.before = self.tag;
        self.tag = b"";
        self.see();
    }

    fn content(&mut self, ch: u8) {
        if self.code {
            self.md.push(ch);
            return;
        }
        match ch {
            b'\n' => return,
            b' ' | b'\t' if self.table && !self.cell => return,
            b'*' => self.put(b"\\*"),
            b'`' => self.put(b"\\`"),
            b'\\' => self.put(b"\\\\"),
            _ => {
                self.md.push(ch);
                self.chars += 1;
            }
        }
        if self.chars > SOFT && !self.table && !self.list && self.tag != b"a" {
            if ch == b' ' {
                self.md.push(b'\n');
                self.chars = 0;
            } else if self.chars > HARD {
                self.break_before();
            }
        }
    }

    /// `ReplacePreviousSpaceInLineByNewline`
    fn break_before(&mut self) {
        if self.tag == b"p" || self.md.is_empty() {
            return;
        }
        let mut i = self.md.len() - 1;
        loop {
            match self.md[i] {
                b'\n' => return,
                b' ' => {
                    self.md[i] = b'\n';
                    self.chars = self.md.len() - i;
                    return;
                }
                _ => {}
            }
            if i <= 1 {
                return;
            }
            i -= 1;
        }
    }

    /// `ExtractAttributeFromTagLeftOf`
    fn attribute(&self, tag: &[u8], name: &[u8]) -> Vec<u8> {
        let find = |c: u8, from: usize| tag[from..].iter().position(|x| *x == c).map(|i| from + i);
        let at = tag.windows(name.len()).position(|w| w.eq_ignore_ascii_case(name));
        let open = at.and_then(|i| find(b'=', i)).and_then(|i| find(b'"', i));
        match open.and_then(|a| find(b'"', a + 1).map(|b| (a, b))) {
            Some((a, b)) => tag[a + 1..b].to_vec(),
            None => Vec::new(),
        }
    }

    fn open(&mut self, t: &'a [u8], from: usize, end: usize) -> R<()> {
        self.see();
        for hidden in [&b"display:none"[..], b"visibility:hidden", b"opacity:0"] {
            if t.len() > hidden.len() && t.windows(hidden.len()).any(|w| w.eq_ignore_ascii_case(hidden)) {
                bail!();
            }
        }
        self.tag = t.split(|c| *c == b' ').next().unwrap();
        match self.tag {
            b"a" => {
                if from > 0xffff {
                    bail!();
                }
                let tag = &self.html[from..end];
                self.title = self.attribute(tag, b"title");
                self.put(b"[");
                self.href = self.attribute(tag, b"href");
            }
            b"b" | b"strong" => self.put(b"**"),
            b"i" | b"em" | b"dfn" | b"cite" => self.put(b"*"),
            b"u" => self.put(b"<u>"),
            b"del" | b"s" => self.put(b"~"),
            b"br" => {
                if self.list {
                    self.put(b"  \n");
                    for _ in 0..self.lists {
                        self.put(b"  ");
                    }
                } else if self.table {
                    self.put(b"<br>");
                } else if !self.md.is_empty() {
                    self.put(b"  \n");
                }
            }
            b"li" | b"ol" | b"ul" if self.table => {}
            b"div" => {
                if self.last != b'\n' {
                    self.put(b"\n");
                }
                if self.last_but_one != b'\n' {
                    self.put(b"\n");
                }
            }
            b"h1" => self.put(b"\n# "),
            b"h2" => self.put(b"\n## "),
            b"h3" => self.put(b"\n### "),
            b"h4" => self.put(b"\n#### "),
            b"h5" => self.put(b"\n##### "),
            b"h6" => self.put(b"\n###### "),
            b"li" => {
                if self.ordered {
                    if self.number == 255 {
                        bail!();
                    }
                    self.number += 1;
                    self.put(format!("{}. ", self.number).as_bytes());
                } else {
                    self.put(b"- ");
                }
            }
            b"ol" => {
                self.list = true;
                self.ordered = true;
                self.number = 0;
                self.lists += 1;
                self.break_before();
                self.put(b"\n");
            }
            b"ul" => {
                if !self.list {
                    self.list = true;
                    self.lists += 1;
                    self.put(b"\n");
                }
            }
            b"p" => {
                if self.list && self.before == b"p" {
                    self.put(b"\n\t");
                } else if !self.list {
                    self.put(b"\n");
                }
            }
            b"pre" => {
                if self.list {
                    bail!();
                }
                self.pre = true;
                if self.last != b'\n' {
                    self.put(b"\n");
                }
                if self.last_but_one != b'\n' {
                    self.put(b"\n");
                }
                self.put(b"```");
            }
            b"code" => {
                self.code = true;
                if !self.pre {
                    self.put(b"`");
                } else if self.list {
                } else if t == b"code" {
                    self.put(b"\n");
                } else {
                    bail!();
                }
            }
            b"hr" => self.put(b"\n---\n"),
            b"table" => {
                // A table in a cell mixes the rows of both.
                if self.table {
                    bail!();
                }
                self.table = true;
                self.put(b"\n");
                self.rows = self.md.len();
            }
            b"tr" => self.put(b"\n"),
            b"th" => {
                if from > 0xffff {
                    bail!();
                }
                self.cell = true;
                // The first "align" in the tag, even if that is a "valign".
                self.rule.extend_from_slice(match &self.attribute(&self.html[from..end], b"align")[..] {
                    b"left" => b"| :- ",
                    b"center" => b"| :-: ",
                    b"right" => b"| -: ",
                    _ => b"| - ",
                });
                self.put(b"| ");
            }
            b"td" => {
                self.cell = true;
                if self.last_but_one != b'|' {
                    self.put(b"| ");
                }
            }
            b"caption" => {
                self.cell = true;
                self.put(b"**");
            }
            b"notes" | b"html" | b"body" | b"span" | b"sup" | b"sub" | b"small" | b"big" | b"tt" | b"font" | b"center"
            | b"address" | b"dl" | b"dt" | b"dd" | b"abbr" | b"acronym" | b"q" | b"var" | b"kbd" | b"samp" | b"head" | b"meta" | b"title"
            | b"thead" | b"tbody" | b"tfoot" => {}
            _ => bail!(),
        }
        Ok(())
    }

    fn close(&mut self, t: &'a [u8]) {
        self.see();
        self.tag = t;
        match self.tag {
            b"a" => {
                if self.last == b'[' {
                    self.md.pop();
                    self.chars = self.chars.saturating_sub(1);
                    self.see();
                    return;
                }
                self.put(b"](");
                let href = std::mem::take(&mut self.href);
                self.put(&href);
                self.href = href;
                if !self.title.is_empty() {
                    let title = std::mem::take(&mut self.title);
                    self.put(b" \"");
                    self.put(&title);
                    self.put(b"\"");
                }
                self.put(b")");
            }
            b"b" | b"strong" => self.put(b"**"),
            b"i" | b"em" | b"dfn" | b"cite" => self.put(b"*"),
            b"u" => self.put(b"</u>"),
            b"del" | b"s" => self.put(b"~"),
            b"h1" | b"h2" | b"h3" | b"h4" | b"h5" | b"h6" => {
                if self.last_but_one != b' ' {
                    self.put(b"\n");
                }
            }
            b"li" | b"ol" | b"ul" if self.table => {}
            b"li" => {
                if self.last != b'\n' {
                    self.put(b"\n");
                }
            }
            b"ol" => {
                self.ordered = false;
                self.lists = self.lists.saturating_sub(1);
                self.list = self.lists != 0;
                self.put(b"\n");
            }
            b"ul" => {
                self.lists = self.lists.saturating_sub(1);
                self.list = self.lists != 0;
                if self.last_but_one == b'\n' && self.last == b'\n' {
                    self.md.pop();
                    self.chars = self.chars.saturating_sub(1);
                    self.see();
                } else if self.last != b'\n' {
                    self.put(b"\n");
                }
            }
            b"p" => {
                if !self.md.is_empty() {
                    self.put(b"\n");
                }
            }
            b"pre" => {
                self.pre = false;
                if !self.list {
                    self.put(b"```\n");
                }
            }
            b"code" => {
                self.code = false;
                if !self.pre {
                    self.put(b"`");
                }
            }
            b"title" => {
                self.md.push(b'\n');
                self.md.resize(self.md.len() + self.chars, b'=');
                self.put(b"\n\n");
            }
            b"table" => {
                self.table = false;
                self.md.push(b'\n');
                let t = grid(&self.md[self.rows..]);
                self.md.truncate(self.rows);
                self.see();
                self.md.extend_from_slice(&t);
                self.put(b"\n");
            }
            b"tr" => {
                self.put(if self.last == b'|' { b"\n" } else { b"|" });
                if !self.rule.is_empty() {
                    if self.last != b'\n' {
                        self.put(b"\n");
                    }
                    let mut rule = std::mem::take(&mut self.rule);
                    rule.extend_from_slice(b"|\n");
                    self.put(&rule);
                }
            }
            b"th" | b"td" => self.cell = false,
            b"caption" => {
                self.cell = false;
                self.put(b"**\n\n");
                self.rows = self.md.len();
            }
            _ => {}
        }
    }
}

/// `formatMarkdownTable`: a table with columns of one width, in bytes.
fn grid(t: &[u8]) -> Vec<u8> {
    let trim = |c: &'_ [u8]| -> std::ops::Range<usize> {
        let from = c.iter().position(|b| *b != b' ').unwrap_or(c.len());
        from..c.iter().rposition(|b| *b != b' ').map_or(from, |i| i + 1)
    };
    let row = |l: &'_ [u8]| -> Vec<Vec<u8>> {
        l.split(|b| *b == b'|').filter(|c| !c.is_empty()).map(|c| c[trim(c)].to_vec()).collect()
    };
    let rows: Vec<Vec<Vec<u8>>> = t.split(|b| *b == b'\n').map(row).filter(|r| !r.is_empty()).collect();
    let mut widths = vec![0; rows.iter().map(Vec::len).max().unwrap_or(0)];
    for (i, c) in rows.iter().flat_map(|r| r.iter().enumerate()) {
        widths[i] = c.len().max(widths[i]);
    }
    let mut out = Vec::new();
    for (n, r) in rows.iter().enumerate() {
        let rule = n == 1 && r.iter().all(|c| !c.is_empty() && c.iter().all(|b| matches!(b, b'-' | b':')));
        out.push(b'|');
        for (c, w) in r.iter().zip(&widths) {
            let from = out.len();
            if rule {
                out.resize(from + w + 2, b'-');
                if c[0] == b':' {
                    out[from] = b':';
                }
                if c.len() > 1 && c[c.len() - 1] == b':' {
                    out[from + w + 1] = b':';
                }
            } else {
                out.push(b' ');
                out.extend_from_slice(c);
                out.resize(from + w + 2, b' ');
            }
            out.push(b'|');
        }
        out.push(b'\n');
    }
    out
}

fn space(c: &u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

/// `CleanUpMarkdown`, then `trimAndRemoveDoubleSpaces`, appended to `out`.
fn tidy(md: &[u8], out: &mut Vec<u8>) {
    let from = out.len();
    let mut blank = 0;
    let mut code = false;
    let mut lines = md.split(|c| *c == b'\n').peekable();
    while let Some(mut l) = lines.next() {
        if lines.peek().is_none() && l.is_empty() {
            break;
        }
        code ^= l.starts_with(b"```") || l.starts_with(b"~~~");
        if !code && !l.starts_with(b"\t") {
            l = &l[l.iter().position(|c| !space(c)).unwrap_or(l.len())..];
        }
        if !code && !l.ends_with(b"  ") {
            l = &l[..l.iter().rposition(|c| !space(c)).map_or(0, |i| i + 1)];
        }
        if !code && l.is_empty() {
            if blank < 2 && out.len() > from {
                out.push(b'\n');
                blank += 1;
            }
            continue;
        }
        if !code {
            blank = 0;
        }
        let mut i = 0;
        while i < l.len() {
            if l[i] == b'&' {
                const NAMES: [(&[u8], &[u8]); 6] = [
                    (b"&quot;", b"\""),
                    (b"&lt;", b"<"),
                    (b"&gt;", b">"),
                    (b"&amp;", b"&"),
                    (b"&nbsp;", b" "),
                    (b"&rarr;", "→".as_bytes()),
                ];
                if let Some((n, r)) = NAMES.iter().find(|(n, _)| l[i..].starts_with(n)) {
                    out.extend_from_slice(r);
                    i += n.len();
                    continue;
                }
            }
            out.push(l[i]);
            i += 1;
        }
        out.push(b'\n');
    }
    const FIXES: [(&[u8], &[u8]); 6] = [
        (b" , ", b", "),
        (b"\n.\n", b".\n"),
        ("\n↵\n".as_bytes(), " ↵\n".as_bytes()),
        (b"\n*\n", b"\n"),
        (b"\n. ", b".\n"),
        (b"\t\t  ", b"\t\t"),
    ];
    for (what, with) in FIXES {
        replace_all(out, from, what, with);
    }
    trim(out, from);
    if replace_all(out, from, b"```", b"") {
        trim(out, from);
        replace_all(out, from, b"```", b"");
    }
}

/// Most of `trimAndRemoveDoubleSpaces`, for what is in `out` after `from`.
/// Antimony calls that twice, and it also removes "```".
fn trim(out: &mut Vec<u8>, from: usize) {
    let t = &out[from..];
    let a = from + t.iter().position(|c| !space(c)).unwrap_or(t.len());
    let b = out.iter().rposition(|c| !space(c)).map_or(a, |i| i + 1).max(a);
    let mut to = from;
    for i in a..b {
        if out[i] != b' ' || to == from || out[to - 1] != b' ' {
            out[to] = out[i];
            to += 1;
        }
    }
    out.truncate(to);
}

fn replace_all(out: &mut Vec<u8>, from: usize, what: &[u8], with: &[u8]) -> bool {
    let found = out[from..].windows(what.len()).any(|w| w == what);
    if found {
        let new = replace(&out[from..], what, with);
        out.truncate(from);
        out.extend_from_slice(&new);
    }
    found
}

fn replace(b: &[u8], what: &[u8], with: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i..].starts_with(what) {
            out.extend_from_slice(with);
            i += what.len();
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    out
}
