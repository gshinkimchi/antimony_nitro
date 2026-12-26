//! A pull scanner for the XML that SBML files are made of.
//!
//! It checks that everything it passes over is well-formed, and gives up on
//! what is rare in SBML: carriage returns, CDATA sections, document types,
//! processing instructions, and names that are not plain ASCII.

use crate::bail;
use crate::model::*;

#[derive(Clone, Copy, Default)]
pub struct Attr {
    pub name: Str,
    pub val: Str,
}

/// The start tag read last.
#[derive(Default)]
pub struct Xml {
    pub name: Str,
    /// It ends itself, with `/>`.
    pub empty: bool,
    pub attrs: Vec<Attr>,
    /// The prefixes that are in scope and their URIs.
    pub ns: Vec<(Str, Str)>,
    /// Open elements inside something that is skipped, and the length of `ns`
    /// outside of them.
    stack: Vec<(Str, u32)>,
}

const SPACE: u8 = 1;
const NAME: u8 = 2;
/// May not be in an attribute value without a closer look.
const ODD: u8 = 4;
/// May not be in text without a closer look.
const TEXT: u8 = 8;

static CLASS: [u8; 256] = {
    let mut t = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        let c = i as u8;
        if c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.' | b':') {
            t[i] = NAME;
        }
        if c < b' ' {
            t[i] |= ODD | TEXT;
        }
        i += 1;
    }
    t[b' ' as usize] |= SPACE;
    t[b'\n' as usize] = SPACE | ODD;
    t[b'\t' as usize] = SPACE | ODD;
    t[b'<' as usize] |= ODD | TEXT;
    t[b'&' as usize] |= ODD | TEXT;
    t[b'"' as usize] |= ODD;
    t[b'\'' as usize] |= ODD;
    t
};

const ONES: u64 = 0x0101_0101_0101_0101;
const HIGH: u64 = 0x8080_8080_8080_8080;

/// The high bit of each byte that is zero. Bytes above the first such one
/// may be marked wrongly, which does not matter for finding the first.
#[inline(always)]
fn zero(w: u64) -> u64 {
    w.wrapping_sub(ONES) & !w & HIGH
}

#[inline(always)]
fn word(b: &[u8], i: usize) -> u64 {
    u64::from_le_bytes(b[i..i + 8].try_into().unwrap())
}

/// Where the next `a`, `b` or control character is. The text must end with
/// eight zeros.
#[inline(always)]
fn find2(t: &[u8], mut i: usize, a: u8, b: u8) -> usize {
    loop {
        let w = word(t, i);
        let low = w.wrapping_sub(ONES * 32) & !w & HIGH;
        let hit = low | zero(w ^ (ONES * a as u64)) | zero(w ^ (ONES * b as u64));
        if hit != 0 {
            return i + (hit.trailing_zeros() / 8) as usize;
        }
        i += 8;
    }
}

/// The first byte from `i` on that is no space.
#[inline(always)]
pub fn after_spaces(t: &[u8], mut i: usize) -> usize {
    loop {
        let other = word(t, i) ^ (ONES * b' ' as u64);
        if other != 0 {
            return i + (other.trailing_zeros() / 8) as usize;
        }
        i += 8;
    }
}

/// As `find2`, for three.
#[inline(always)]
pub fn find3(t: &[u8], mut i: usize, a: u8, b: u8, c: u8) -> usize {
    loop {
        let w = word(t, i);
        let low = w.wrapping_sub(ONES * 32) & !w & HIGH;
        let hit = low | zero(w ^ (ONES * a as u64)) | zero(w ^ (ONES * b as u64)) | zero(w ^ (ONES * c as u64));
        if hit != 0 {
            return i + (hit.trailing_zeros() / 8) as usize;
        }
        i += 8;
    }
}

impl Model {
    pub fn tag(&self) -> &[u8] {
        self.b(self.x.name)
    }

    /// The next child must be `name`.
    pub fn expect(&mut self, name: &[u8]) -> R<()> {
        if !self.child()? || self.tag() != name {
            bail!();
        }
        Ok(())
    }

    /// The only attribute of the tag read last, which must be `name`.
    pub fn sole_attr(&self, name: &[u8]) -> R<Str> {
        match &self.x.attrs[..] {
            [a] if self.b(a.name) == name => Ok(a.val),
            _ => bail!(),
        }
    }

    /// Past the XML declaration.
    pub fn xml_start(&mut self) -> R<()> {
        self.pos = 0;
        if self.src.starts_with(b"<?xml") {
            // Anything else gets a second declaration from libSBML.
            if !self.src.starts_with(b"<?xml version=") {
                bail!();
            }
            let end = match self.src[..self.n.min(200)].windows(2).position(|w| w == b"?>") {
                Some(e) => e,
                None => bail!(),
            };
            let d = &self.src[5..end];
            let mut words = d.split(|c| matches!(c, b' ' | b'\n')).filter(|w| !w.is_empty());
            if !matches!(words.next(), Some(b"version=\"1.0\"" | b"version='1.0'")) {
                bail!();
            }
            match words.next() {
                Some(b"encoding=\"UTF-8\"" | b"encoding='UTF-8'" | b"encoding=\"utf-8\"" | b"encoding='utf-8'") => {}
                _ => bail!(),
            }
            // BioModels writes this into nearly every file. It changes nothing.
            let alone: [&[u8]; 4] =
                [b"standalone=\"no\"", b"standalone='no'", b"standalone=\"yes\"", b"standalone='yes'"];
            if words.next().is_some_and(|w| !alone.contains(&w)) || words.next().is_some() {
                bail!();
            }
            self.pos = end + 2;
        }
        Ok(())
    }

    #[inline(always)]
    pub fn space(&mut self) {
        self.pos += (self.src[self.pos] == b'\n') as usize;
        self.pos = after_spaces(&self.src, self.pos);
        while CLASS[self.src[self.pos] as usize] & SPACE != 0 {
            self.pos += 1;
        }
    }

    fn comment(&mut self) -> R<()> {
        // At `<!`.
        if !self.src[self.pos..].starts_with(b"<!--") {
            bail!();
        }
        let mut i = self.pos + 4;
        loop {
            i = find2(&self.src, i, b'-', b'-');
            match self.src[i] {
                b'-' if self.src[i + 1] == b'-' => {
                    if self.src[i + 2] != b'>' {
                        bail!();
                    }
                    self.pos = i + 3;
                    return Ok(());
                }
                b'-' | b'\n' | b'\t' => i += 1,
                _ => bail!(),
            }
        }
    }

    /// Reads the start tag of the next child. False if there is none; then
    /// the end tag is next.
    pub fn child(&mut self) -> R<bool> {
        loop {
            self.space();
            if self.src[self.pos] != b'<' {
                bail!();
            }
            match self.src[self.pos + 1] {
                b'/' => return Ok(false),
                b'!' => self.comment()?,
                _ => {
                    self.start_tag()?;
                    return Ok(true);
                }
            }
        }
    }

    /// Reads the start tag that begins here.
    pub fn start_tag(&mut self) -> R<()> {
        let from = self.pos + 1;
        let mut i = from;
        while CLASS[self.src[i] as usize] & NAME != 0 {
            i += 1;
        }
        if !(self.src[from].is_ascii_alphabetic() || self.src[from] == b'_') {
            bail!();
        }
        self.x.name = Str { off: from as u32, len: (i - from) as u32 };
        self.x.attrs.clear();
        loop {
            let c = self.src[i];
            if c == b'>' {
                self.x.empty = false;
                self.pos = i + 1;
                return Ok(());
            }
            if c == b'/' {
                if self.src[i + 1] != b'>' {
                    bail!();
                }
                self.x.empty = true;
                self.pos = i + 2;
                return Ok(());
            }
            if CLASS[c as usize] & SPACE == 0 {
                bail!();
            }
            while CLASS[self.src[i] as usize] & SPACE != 0 {
                i += 1;
            }
            let c = self.src[i];
            if c == b'>' || c == b'/' {
                continue;
            }
            let from = i;
            if !(c.is_ascii_alphabetic() || c == b'_') {
                bail!();
            }
            while CLASS[self.src[i] as usize] & NAME != 0 {
                i += 1;
            }
            let name = Str { off: from as u32, len: (i - from) as u32 };
            let q = self.src[i + 1];
            if self.src[i] != b'=' || !(q == b'"' || q == b'\'') {
                bail!();
            }
            i += 2;
            let from = i;
            i = find3(&self.src, i, q, b'&', b'<');
            let mut val = Str { off: from as u32, len: (i - from) as u32 };
            if self.src[i] != q {
                while self.src[i] != q {
                    if self.src[i] == 0 {
                        bail!();
                    }
                    i += 1;
                }
                val.len = (i - from) as u32;
                if self.src[from..i].contains(&b'<') {
                    bail!();
                }
                val = self.decoded(val, true)?;
            }
            for a in &self.x.attrs {
                if same(self.b(a.name), self.b(name)) {
                    bail!();
                }
            }
            self.x.attrs.push(Attr { name, val });
            i += 1;
        }
    }

    /// Text or an attribute value without its entities.
    pub fn decoded(&mut self, s: Str, attribute: bool) -> R<Str> {
        let mut out = std::mem::take(&mut self.scratch);
        out.clear();
        let r = decode(self.b(s), attribute, &mut out);
        let k = self.keep(&out);
        self.scratch = out;
        r.map(|_| k)
    }

    /// Reads the end tag of the element with the qualified name `name`.
    pub fn end_of(&mut self, name: &[u8]) -> R<()> {
        self.space();
        while self.src[self.pos] == b'<' && self.src[self.pos + 1] == b'!' {
            self.comment()?;
            self.space();
        }
        self.end_tag(name)
    }

    /// The same with the name as it was in the start tag.
    pub fn end_at(&mut self, name: Str) -> R<()> {
        self.space();
        while self.src[self.pos] == b'<' && self.src[self.pos + 1] == b'!' {
            self.comment()?;
            self.space();
        }
        let i = self.pos + 2;
        let n = name.len as usize;
        if self.src[self.pos] != b'<' || self.src[self.pos + 1] != b'/' || self.src.len() < i + n || !same(self.b(name), &self.src[i..i + n]) {
            bail!();
        }
        self.pos = i + n;
        self.space();
        if self.src[self.pos] != b'>' {
            bail!();
        }
        self.pos += 1;
        Ok(())
    }

    fn end_tag(&mut self, name: &[u8]) -> R<()> {
        let i = self.pos + 2;
        let t = &self.src[self.pos..];
        if t[0] != b'<' || t[1] != b'/' || t.len() < name.len() + 3 || !same(&t[2..2 + name.len()], name) {
            bail!();
        }
        self.pos = i + name.len();
        self.space();
        if self.src[self.pos] != b'>' {
            bail!();
        }
        self.pos += 1;
        Ok(())
    }

    /// The text up to the end tag of `name`, which has no elements in it.
    pub fn text(&mut self, name: &[u8]) -> R<Str> {
        let from = self.pos;
        let mut odd = false;
        let mut i = from;
        loop {
            i = find2(&self.src, i, b'<', b'&');
            match self.src[i] {
                b'<' => break,
                b'&' => odd = true,
                b'\n' | b'\t' => {}
                _ => bail!(),
            }
            i += 1;
        }
        let mut s = Str { off: from as u32, len: (i - from) as u32 };
        self.pos = i;
        self.end_tag(name)?;
        if self.b(s).contains(&b']') && self.b(s).windows(3).any(|w| w == b"]]>") {
            bail!();
        }
        if odd {
            s = self.decoded(s, false)?;
        }
        Ok(s)
    }

    /// Goes past the rest of the element whose start tag was read last.
    pub fn skip(&mut self) -> R<()> {
        if self.x.empty {
            return Ok(());
        }
        let mut stack = std::mem::take(&mut self.x.stack);
        stack.clear();
        stack.push((self.x.name, self.x.ns.len() as u32));
        while let Some((top, scope)) = stack.last().copied() {
            let from = self.pos;
            let mut i = from;
            let mut odd = false;
            loop {
                i = find2(&self.src, i, b'<', b'&');
                match self.src[i] {
                    b'<' => break,
                    b'&' => odd = true,
                    b'\n' | b'\t' => {}
                    _ => bail!(),
                }
                i += 1;
            }
            let s = Str { off: from as u32, len: (i - from) as u32 };
            if odd {
                self.decoded(s, false)?;
            }
            if self.b(s).contains(&b']') && self.b(s).windows(3).any(|w| w == b"]]>") {
                bail!();
            }
            self.pos = i;
            match self.src[i + 1] {
                b'/' => {
                    let name = top;
                    let (a, b) = (name.off as usize, name.len as usize);
                    if self.src[i + 2..].len() < b || !same(&self.src[a..a + b], &self.src[i + 2..i + 2 + b]) {
                        bail!();
                    }
                    self.pos = i + 2 + b;
                    self.space();
                    if self.src[self.pos] != b'>' {
                        bail!();
                    }
                    self.pos += 1;
                    self.x.ns.truncate(scope as usize);
                    stack.pop();
                }
                b'!' => self.comment()?,
                _ => {
                    let scope = self.x.ns.len();
                    self.start_tag()?;
                    self.prefixes()?;
                    if self.x.empty {
                        self.x.ns.truncate(scope);
                    } else {
                        stack.push((self.x.name, scope as u32));
                    }
                }
            }
        }
        self.x.stack = stack;
        Ok(())
    }

    /// Adds the prefixes that the tag read last declares to those in scope,
    /// and checks that it uses no others.
    pub fn prefixes(&mut self) -> R<()> {
        for i in 0..self.x.attrs.len() {
            let a = self.x.attrs[i];
            if self.b(a.name).starts_with(b"xmlns") {
                // The parser of the C++ library refuses spaces, and two names
                // that are its own. A reference could be either.
                let u = self.b(a.val);
                if u.iter().any(|c| *c <= b' ' || *c == b'&') || u.starts_with(b"http://www.w3.org/XML/") || u.starts_with(b"http://www.w3.org/2000/xmlns") {
                    bail!();
                }
            }
            if self.b(a.name).starts_with(b"xmlns:") {
                let p = Str { off: a.name.off + 6, len: a.name.len - 6 };
                if p.len == 0 || a.val.len == 0 || self.b(p).contains(&b':') || self.b(p).starts_with(b"xml") {
                    bail!();
                }
                self.x.ns.push((p, a.val));
            }
        }
        self.known(self.x.name)?;
        for i in 0..self.x.attrs.len() {
            let n = self.x.attrs[i].name;
            if self.b(n).contains(&b':') && !self.b(n).starts_with(b"xmlns:") {
                self.known(n)?;
            }
        }
        Ok(())
    }

    fn known(&self, name: Str) -> R<()> {
        let b = self.b(name);
        if let Some(i) = b.iter().position(|c| *c == b':') {
            let local = &b[i + 1..];
            if !(local.first().is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')) || local.contains(&b':') {
                bail!();
            }
            if self.uri(&b[..i]).is_none() {
                bail!();
            }
        }
        Ok(())
    }

    /// What the prefix stands for.
    pub fn uri(&self, prefix: &[u8]) -> Option<Str> {
        self.x.ns.iter().rev().find(|n| same(self.b(n.0), prefix)).map(|n| n.1)
    }

    /// Nothing but white space and comments is left.
    pub fn xml_end(&mut self) -> R<()> {
        loop {
            self.space();
            if self.pos == self.n {
                return Ok(());
            }
            if self.src[self.pos] != b'<' || self.src[self.pos + 1] != b'!' {
                bail!();
            }
            self.comment()?;
        }
    }
}

fn decode(b: &[u8], attribute: bool, out: &mut Vec<u8>) -> R<()> {
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c != b'&' {
            out.push(match c {
                b'\n' | b'\t' if attribute => b' ',
                0..=31 if c != b'\n' && c != b'\t' => bail!(),
                _ => c,
            });
            i += 1;
            continue;
        }
        let end = match b[i..].iter().take(12).position(|c| *c == b';') {
            Some(e) => i + e,
            None => bail!(),
        };
        match &b[i + 1..end] {
            b"amp" => out.push(b'&'),
            b"lt" => out.push(b'<'),
            b"gt" => out.push(b'>'),
            b"quot" => out.push(b'"'),
            b"apos" => out.push(b'\''),
            [b'#', d @ ..] => {
                let (d, radix) = match d {
                    [b'x', h @ ..] => (h, 16),
                    _ => (d, 10),
                };
                if d.is_empty() || !d.iter().all(|c| c.is_ascii_hexdigit()) {
                    bail!();
                }
                let n = u32::from_str_radix(std::str::from_utf8(d).unwrap(), radix).map_err(|_| "xml.rs: number")?;
                match char::from_u32(n) {
                    Some(c) if n >= 32 && !(0x7f..0xa0).contains(&n) && n < 0xfffe => {
                        out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes())
                    }
                    _ => bail!(),
                }
            }
            _ => bail!(),
        }
        i = end + 1;
    }
    Ok(())
}
