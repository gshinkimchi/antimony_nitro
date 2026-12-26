//! MathML into the nodes of formulas. Calls of functions that the model
//! defines are replaced by the functions' formulas on the way, which is what
//! Antimony has libSBML do before it looks at a model.

use crate::bail;
use crate::lex::*;
use crate::model::*;
use crate::sbml::Obj;
use crate::names::{D_BVAR, D_FUNC};

pub const MATHML: &[u8] = b"http://www.w3.org/1998/Math/MathML";

/// A function that the model defines.
#[derive(Clone, Copy)]
pub struct Lambda {
    /// Range of `Sbml::bvars`.
    pub b0: u32,
    pub b1: u32,
    pub body: u32,
}

fn operation(name: &[u8]) -> Option<u8> {
    Some(match name {
        b"times" => N_TIMES,
        b"plus" => N_PLUS,
        b"divide" => N_DIV,
        b"minus" => N_MINUS,
        b"power" => N_POW,
        b"and" => N_AND,
        b"or" => N_OR,
        b"xor" => N_XOR,
        b"not" => N_NOT,
        b"eq" => N_EQ,
        b"neq" => N_NEQ,
        b"lt" => N_LT,
        b"leq" => N_LE,
        b"gt" => N_GT,
        b"geq" => N_GE,
        b"log" => N_LOG,
        b"root" => N_ROOT,
        b"ln" => N_LN,
        b"abs" => N_ABS,
        b"arccos" => N_ABS + 1,
        b"arccosh" => N_ABS + 2,
        b"arccot" => N_ABS + 3,
        b"arccoth" => N_ABS + 4,
        b"arccsc" => N_ABS + 5,
        b"arccsch" => N_ABS + 6,
        b"arcsec" => N_ABS + 7,
        b"arcsech" => N_ABS + 8,
        b"arcsin" => N_ABS + 9,
        b"arcsinh" => N_ABS + 10,
        b"arctan" => N_ABS + 11,
        b"arctanh" => N_ABS + 12,
        b"ceiling" => N_CEILING,
        b"cos" => N_ABS + 14,
        b"cosh" => N_ABS + 15,
        b"cot" => N_ABS + 16,
        b"coth" => N_ABS + 17,
        b"csc" => N_ABS + 18,
        b"csch" => N_ABS + 19,
        b"exp" => N_ABS + 20,
        b"factorial" => N_ABS + 21,
        b"floor" => N_FLOOR,
        b"sec" => N_ABS + 23,
        b"sech" => N_ABS + 24,
        b"sin" => N_ABS + 25,
        b"sinh" => N_ABS + 26,
        b"tan" => N_ABS + 27,
        b"tanh" => N_ABS + 28,
        _ => return None,
    })
}

/// How Antimony writes the functions from `N_ABS` on.
pub const NAMES: [&[u8]; 32] = [
    b"abs", b"acos", b"arccosh", b"arccot", b"arccoth", b"arccsc", b"arccsch", b"arcsec", b"arcsech", b"asin",
    b"arcsinh", b"atan", b"arctanh", b"ceil", b"cos", b"cosh", b"cot", b"coth", b"csc", b"csch", b"exp",
    b"factorial", b"floor", b"sec", b"sech", b"sin", b"sinh", b"tan", b"tanh", b"ln",
    b"max", b"min",
];

impl Model {
    fn trimmed(&self, s: Str) -> Str {
        let b = self.b(s);
        let space = |c: &u8| matches!(c, b' ' | b'\t' | b'\n');
        let from = b.iter().position(|c| !space(c)).unwrap_or(b.len());
        let to = b.iter().rposition(|c| !space(c)).map_or(from, |i| i + 1);
        Str { off: s.off + from as u32, len: (to - from) as u32 }
    }

    pub fn push(&mut self, op: u8, neg: bool, n: u16, a: u32, b: u32) -> u32 {
        self.nodes.push(Node { op, neg, n, a, b, next: NONE });
        self.nodes.len() as u32 - 1
    }

    /// Reads the element `math` that comes next, and the end of the element
    /// `of` that it is in.
    pub fn math_in(&mut self, of: &[u8], o: &mut Obj) -> R<u32> {
        if !self.lost_info(o)? {
            bail!();
        }
        let n = self.math()?;
        self.sb.mixed |= self.is_truth(n) != (of == b"trigger");
        self.end_of(of)?;
        Ok(n)
    }

    /// Reads the rest of the element `math`.
    pub fn math(&mut self) -> R<u32> {
        self.math_start()?;
        let n = self.math_node(0)?;
        self.end_of(b"math")?;
        Ok(n)
    }

    /// Whether this is true or false rather than a number. A `piecewise` of
    /// truth values counts as mixed up.
    pub fn is_truth(&self, n: u32) -> bool {
        matches!(self.nodes[n as usize].op, N_AND..=N_GE | N_TRUE | N_FALSE)
    }

    /// The text of a number.
    fn literal(&self, n: u32) -> Str {
        let d = self.nodes[n as usize];
        Str { off: d.a, len: d.b }
    }

    fn math_start(&mut self) -> R<()> {
        if self.b(self.x.name) != b"math" || self.x.empty || self.x.attrs.len() != 1 {
            bail!();
        }
        let a = self.x.attrs[0];
        if self.b(a.name) != b"xmlns" || self.b(a.val) != MATHML || !self.child()? {
            bail!();
        }
        Ok(())
    }

    /// A function definition's formula: its arguments and its body.
    pub fn lambda(&mut self) -> R<Lambda> {
        self.math_start()?;
        if self.b(self.x.name) != b"lambda" || self.x.empty || !self.x.attrs.is_empty() {
            bail!();
        }
        let b0 = self.sb.bvars.len();
        let body = loop {
            if !self.child()? {
                bail!();
            }
            if self.b(self.x.name) != b"bvar" {
                break self.math_node(0)?;
            }
            if self.x.empty || !self.x.attrs.is_empty() || !self.child()? {
                bail!();
            }
            let s = self.ci()?;
            self.end_of(b"bvar")?;
            if self.sb.bvars[b0..].contains(&s) {
                bail!();
            }
            self.sb.bvars.push(s);
        };
        self.end_of(b"lambda")?;
        self.end_of(b"math")?;
        Ok(Lambda { b0: b0 as u32, b1: self.sb.bvars.len() as u32, body })
    }

    /// The symbol that the element `ci` names.
    fn ci(&mut self) -> R<u32> {
        if self.b(self.x.name) != b"ci" || self.x.empty || !self.x.attrs.is_empty() {
            bail!();
        }
        // Nearly always ` name `.
        let from = self.pos + (self.src[self.pos] == b' ') as usize;
        let mut i = from;
        while CLS[self.src[i] as usize] != 0 {
            i += 1;
        }
        let rest = i + (self.src[i] == b' ') as usize;
        let name = if self.src[rest..].starts_with(b"</ci>") {
            self.pos = rest + 5;
            Str { off: from as u32, len: (i - from) as u32 }
        } else {
            let t = self.text(b"ci")?;
            self.trimmed(t)
        };
        let b = self.b(name);
        if b.is_empty() || CLS[b[0] as usize] != 1 || b.iter().any(|c| CLS[*c as usize] == 0) {
            bail!();
        }
        Ok(self.intern(name))
    }

    /// Reads the element whose start tag was read last.
    fn math_node(&mut self, depth: u32) -> R<u32> {
        if depth > 200 {
            bail!();
        }
        let name = self.b(self.x.name);
        match name {
            b"ci" => {
                let s = self.ci()?;
                Ok(self.push(N_NAME, false, 0, s, 0))
            }
            b"cn" => self.cn(),
            b"apply" => self.apply(depth),
            b"csymbol" => {
                if self.csymbol()? != b"http://www.sbml.org/sbml/symbols/time" {
                    bail!();
                }
                Ok(self.push(N_TIME, false, 0, 0, 0))
            }
            b"piecewise" => self.piecewise(depth),
            b"pi" => self.constant(N_PI, b"pi"),
            b"exponentiale" => self.constant(N_EXPO, b"exponentiale"),
            b"true" => self.constant(N_TRUE, b"true"),
            b"false" => self.constant(N_FALSE, b"false"),
            _ => bail!(),
        }
    }

    fn constant(&mut self, op: u8, name: &[u8]) -> R<u32> {
        self.nothing(name)?;
        Ok(self.push(op, false, 0, 0, 0))
    }

    /// The element read last has no attributes and nothing in it.
    fn nothing(&mut self, name: &[u8]) -> R<()> {
        if !self.x.attrs.is_empty() {
            bail!();
        }
        if !self.x.empty {
            self.end_of(name)?;
        }
        Ok(())
    }

    /// The URL of a csymbol. libSBML takes its text for a name when it looks
    /// for formulas that depend on each other.
    fn csymbol(&mut self) -> R<&'static [u8]> {
        const URLS: [&[u8]; 2] = [b"http://www.sbml.org/sbml/symbols/time", b"http://www.sbml.org/sbml/symbols/delay"];
        if self.x.empty || self.x.attrs.len() != 2 {
            bail!();
        }
        let mut url: Option<&'static [u8]> = None;
        for a in &self.x.attrs {
            match (self.b(a.name), self.b(a.val)) {
                (b"encoding", b"text") => {}
                (b"definitionURL", u) => url = URLS.iter().find(|x| **x == u).copied(),
                _ => bail!(),
            }
        }
        let t = self.text(b"csymbol")?;
        let t = self.trimmed(t);
        if t.len == 0 {
            bail!();
        }
        let s = self.intern(t);
        if !self.sb.csymbols.contains(&s) {
            self.sb.csymbols.push(s);
        }
        match url {
            Some(u) => Ok(u),
            _ => bail!(),
        }
    }

    fn cn(&mut self) -> R<u32> {
        if self.x.empty || self.x.attrs.len() > 1 {
            bail!();
        }
        let mut op = N_REAL;
        if let Some(a) = self.x.attrs.first() {
            op = match (self.b(a.name), self.b(a.val)) {
                (b"type", b"integer") => N_INT,
                (b"type", b"real") => N_REAL,
                (b"type", b"e-notation") => N_E,
                _ => bail!(),
            };
        }
        if op == N_E {
            return self.e_notation();
        }
        let t = self.text(b"cn")?;
        let t = self.trimmed(t);
        let whole = !self.b(t).iter().any(|c| matches!(c, b'.' | b'e' | b'E'));
        let (neg, t) = self.decimal(t)?;
        let b = self.b(t);
        if op == N_INT && (!whole || b.len() > 9 || neg && b == b"0") {
            bail!();
        }
        Ok(self.push(op, neg, 0, t.off, t.len))
    }

    fn e_notation(&mut self) -> R<u32> {
        let from = self.pos;
        let mut i = from;
        while !matches!(self.src[i], b'<' | b'&' | 0) {
            i += 1;
        }
        let m = self.trimmed(Str { off: from as u32, len: (i - from) as u32 });
        self.pos = i;
        if !self.child()? || self.b(self.x.name) != b"sep" {
            bail!();
        }
        self.nothing(b"sep")?;
        let t = self.text(b"cn")?;
        let e = self.trimmed(t);
        let (neg, m) = self.decimal(m)?;
        let (m, e) = (self.b(m), self.b(e));
        let digits = e.strip_prefix(b"-").unwrap_or(e);
        let plain = m.iter().all(|c| c.is_ascii_digit() || *c == b'.');
        if !plain || m == b"0" || digits.is_empty() || digits.len() > 2 || !digits.iter().all(|c| c.is_ascii_digit()) {
            bail!();
        }
        let e: i32 = std::str::from_utf8(e).unwrap().parse().unwrap();
        let t = [m, format!("e{e}").as_bytes()].concat();
        let t = self.keep(&t);
        Ok(self.push(N_REAL, neg, 0, t.off, t.len))
    }

    /// A number the way C prints it with 15 digits, without its sign.
    pub fn decimal(&mut self, s: Str) -> R<(bool, Str)> {
        let b = self.b(s);
        let neg = b.first() == Some(&b'-');
        let s = Str { off: s.off + neg as u32, len: s.len - neg as u32 };
        let b = self.b(s);
        let digits = |b: &[u8]| b.iter().take_while(|c| c.is_ascii_digit()).count();
        let whole = digits(b);
        let mut i = whole;
        let mut plain = whole > 0 && whole <= 15 && (whole == 1 || b[0] != b'0');
        if whole == 0 {
            bail!();
        }
        if b.get(i) == Some(&b'.') {
            let n = digits(&b[i + 1..]);
            if n == 0 {
                bail!();
            }
            i += 1 + n;
            plain &= b[i - 1] != b'0' && whole + n <= 15 && (b[0] != b'0' || b[2] != b'0');
        }
        if i < b.len() {
            plain = false;
            if !matches!(b[i], b'e' | b'E') {
                bail!();
            }
            i += 1;
            i += matches!(b.get(i), Some(b'-' | b'+')) as usize;
            let n = digits(&b[i..]);
            if n == 0 || n > 3 || i + n != b.len() {
                bail!();
            }
        }
        if plain {
            return Ok((neg, s));
        }
        let mut out = std::mem::take(&mut self.scratch);
        out.clear();
        let r = crate::num::canonical(self.b(s), &mut out);
        let k = if out == self.b(s) { s } else { self.keep(&out) };
        self.scratch = out;
        match r {
            Some(()) => Ok((neg, k)),
            None => bail!(),
        }
    }

    /// Reads the arguments up to an end tag. `call` is for those of the
    /// model's own functions. `truth` says which of them, the first and so on
    /// or the second and so on, are true or false rather than numbers.
    fn arguments(&mut self, depth: u32, call: bool, truth: [bool; 2]) -> R<(u16, u32, u32)> {
        let (mut n, mut first, mut last) = (0u16, NONE, NONE);
        while self.child()? {
            let number = self.b(self.x.name) == b"cn";
            let k = self.math_node(depth + 1)?;
            self.sb.mixed |= self.is_truth(k) != truth[n as usize & 1];
            if call && self.nodes[k as usize].op == N_REAL {
                // Antimony writes these anew. If it is what another function
                // gives, that depends on which one it looks at first.
                let old = self.literal(k);
                let s = self.decimal(old)?.1;
                if !number && self.b(s) != self.b(old) {
                    bail!();
                }
                (self.nodes[k as usize].a, self.nodes[k as usize].b) = (s.off, s.len);
            }
            if n == 0 {
                first = k;
            } else {
                self.nodes[last as usize].next = k;
            }
            last = k;
            n += 1;
            if n > 10000 {
                bail!();
            }
        }
        Ok((n, first, last))
    }

    fn apply(&mut self, depth: u32) -> R<u32> {
        if self.x.empty || !self.x.attrs.is_empty() || !self.child()? {
            bail!();
        }
        let name = self.x.name;
        let op = match operation(self.b(name)) {
            Some(op) => op,
            None => match self.b(name) {
                b"ci" => {
                    let f = self.ci()?;
                    let (n, first, _) = self.arguments(depth, true, [false; 2])?;
                    self.end_of(b"apply")?;
                    return self.inlined(f, n, first);
                }
                b"csymbol" => {
                    if self.csymbol()? != b"http://www.sbml.org/sbml/symbols/delay" {
                        bail!();
                    }
                    let (n, a, b) = self.arguments(depth, false, [false; 2])?;
                    self.end_of(b"apply")?;
                    if n != 2 {
                        bail!();
                    }
                    return Ok(self.push(N_DELAY, false, 2, a, b));
                }
                b"max" | b"min" if self.sb.level == 3 && self.sb.version == 2 && self.x.empty && self.x.attrs.is_empty() => {
                    let op = if self.b(name) == b"max" { N_MAX } else { N_MIN };
                    let (n, a, b) = self.arguments(depth, false, [false; 2])?;
                    self.end_of(b"apply")?;
                    // Fewer are allowed too, but nobody writes that.
                    if n < 2 {
                        bail!();
                    }
                    return Ok(self.push(op, false, n, a, b));
                }
                _ => bail!(),
            },
        };
        if !self.x.attrs.is_empty() {
            bail!();
        }
        if !self.x.empty {
            self.end_at(name)?;
        }
        if op == N_LOG || op == N_ROOT {
            return self.log_or_root(op, depth);
        }
        let (n, a, b) = self.arguments(depth, false, [matches!(op, N_AND..=N_NOT); 2])?;
        self.end_of(b"apply")?;
        let good = match op {
            N_PLUS | N_TIMES | N_AND | N_OR | N_XOR => n >= 2,
            N_MINUS => n == 1 || n == 2,
            N_DIV | N_POW | N_EQ..=N_GE => n == 2,
            _ => n == 1,
        };
        if !good {
            bail!();
        }
        // The two print each other's parentheses in their own way.
        if op == N_NOT && self.nodes[a as usize].neg {
            bail!();
        }
        Ok(self.push(op, false, n, a, b))
    }

    fn log_or_root(&mut self, op: u8, depth: u32) -> R<u32> {
        let tag: &[u8] = if op == N_LOG { b"logbase" } else { b"degree" };
        if !self.child()? {
            bail!();
        }
        let first = if self.b(self.x.name) == tag {
            if self.x.empty || !self.x.attrs.is_empty() || !self.child()? {
                bail!();
            }
            let n = self.math_node(depth + 1)?;
            self.end_of(tag)?;
            if !self.child()? {
                bail!();
            }
            n
        } else {
            let t = self.keep(if op == N_LOG { b"10" } else { b"2" });
            self.push(N_INT, false, 0, t.off, t.len)
        };
        let second = self.math_node(depth + 1)?;
        self.sb.mixed |= self.is_truth(first) || self.is_truth(second);
        self.end_of(b"apply")?;
        self.nodes[first as usize].next = second;
        Ok(self.push(op, false, 2, first, second))
    }

    fn piecewise(&mut self, depth: u32) -> R<u32> {
        if self.x.empty || !self.x.attrs.is_empty() {
            bail!();
        }
        let (mut n, mut first, mut last) = (0u16, NONE, NONE);
        let mut done = false;
        while self.child()? {
            let name = self.x.name;
            let count = match self.b(name) {
                b"piece" => 2,
                b"otherwise" => 1,
                _ => bail!(),
            };
            if done || self.x.empty || !self.x.attrs.is_empty() {
                bail!();
            }
            done = count == 1;
            let (k, a, b) = self.arguments(depth, false, [false, true])?;
            if k != count {
                bail!();
            }
            self.end_of(if done { b"otherwise" } else { b"piece" })?;
            if n == 0 {
                first = a;
            } else {
                self.nodes[last as usize].next = a;
            }
            last = b;
            n += k;
        }
        self.end_of(b"piecewise")?;
        if n < 2 {
            bail!();
        }
        let start = self.nodes[first as usize];
        if n == 3 && start.op == N_MINUS && start.n == 2 && self.nodes[start.next as usize].op == N_XOR {
            return self.long_modulo(first);
        }
        Ok(self.push(N_PIECEWISE, false, n, first, last))
    }

    /// What Antimony's `%` becomes in SBML, made a `%` again:
    /// `piecewise(x - y*ceil(x/y), xor(x < 0, y < 0), x - y*floor(x/y))`.
    fn long_modulo(&mut self, up: u32) -> R<u32> {
        let test = self.nodes[up as usize].next;
        let down = self.nodes[test as usize].next;
        let (x, product) = self.pair_of(up, N_MINUS)?;
        let y = self.pair_of(product, N_TIMES)?.0;
        for (part, round) in [(up, N_CEILING), (down, N_FLOOR)] {
            let (x1, product) = self.pair_of(part, N_MINUS)?;
            let (y1, whole) = self.pair_of(product, N_TIMES)?;
            let d = self.nodes[whole as usize];
            if d.op != round {
                bail!();
            }
            let (x2, y2) = self.pair_of(d.a, N_DIV)?;
            if !(self.equal(x, x1) && self.equal(x, x2) && self.equal(y, y1) && self.equal(y, y2)) {
                bail!();
            }
        }
        let (a, b) = self.pair_of(test, N_XOR)?;
        for (v, less) in [(x, a), (y, b)] {
            let (v1, zero) = self.pair_of(less, N_LT)?;
            let z = self.nodes[zero as usize];
            if !self.equal(v, v1) || z.op != N_INT || z.neg || self.b(self.literal(zero)) != b"0" {
                bail!();
            }
        }
        self.nodes[x as usize].next = y;
        Ok(self.push(N_MOD, false, 2, x, y))
    }

    /// The parts of `n`, which must be `op` with two of them.
    fn pair_of(&self, n: u32, op: u8) -> R<(u32, u32)> {
        let d = self.nodes[n as usize];
        if d.op != op || d.n != 2 {
            bail!();
        }
        Ok((d.a, self.nodes[d.a as usize].next))
    }

    fn equal(&self, a: u32, b: u32) -> bool {
        let (x, y) = (self.nodes[a as usize], self.nodes[b as usize]);
        if (x.op, x.n, x.neg) != (y.op, y.n, y.neg) {
            return false;
        }
        if x.n == 0 {
            return match x.op {
                N_INT | N_REAL => self.b(self.literal(a)) == self.b(self.literal(b)),
                _ => (x.a, x.b) == (y.a, y.b),
            };
        }
        let (mut a, mut b) = (x.a, y.a);
        for _ in 0..x.n {
            if !self.equal(a, b) {
                return false;
            }
            (a, b) = (self.nodes[a as usize].next, self.nodes[b as usize].next);
        }
        true
    }

    fn inlined(&mut self, f: u32, n: u16, first: u32) -> R<u32> {
        if self.syms[f as usize].qual != D_FUNC {
            bail!();
        }
        let l = self.sb.lambdas[self.syms[f as usize].var as usize];
        if l.b1 - l.b0 != n as u32 {
            bail!();
        }
        // While the body is copied, the arguments are found through these.
        let mut arg = first;
        for i in l.b0..l.b1 {
            let s = &mut self.syms[self.sb.bvars[i as usize] as usize];
            self.sb.saved.push((s.qual, s.var));
            s.qual = D_BVAR;
            s.var = arg;
            arg = self.nodes[arg as usize].next;
        }
        let root = self.instance(l.body);
        for i in (l.b0..l.b1).rev() {
            let (qual, var) = self.sb.saved.pop().unwrap();
            let s = &mut self.syms[self.sb.bvars[i as usize] as usize];
            s.qual = qual;
            s.var = var;
        }
        root
    }

    /// A copy of a function's body with the arguments put in.
    fn instance(&mut self, n: u32) -> R<u32> {
        let d = self.nodes[n as usize];
        if d.op == N_NAME && self.syms[d.a as usize].qual == D_BVAR {
            let arg = self.syms[d.a as usize].var;
            return self.duplicate(arg);
        }
        if d.n == 0 {
            return Ok(self.push(d.op, d.neg, 0, d.a, d.b));
        }
        self.copy_kids(d, Self::instance)
    }

    fn duplicate(&mut self, n: u32) -> R<u32> {
        let d = self.nodes[n as usize];
        if d.n == 0 {
            return Ok(self.push(d.op, d.neg, 0, d.a, d.b));
        }
        self.copy_kids(d, Self::duplicate)
    }

    fn copy_kids(&mut self, d: Node, copy: fn(&mut Self, u32) -> R<u32>) -> R<u32> {
        // Functions of functions can grow without limit.
        if self.nodes.len() > 20_000_000 {
            bail!();
        }
        let (mut first, mut last) = (NONE, NONE);
        let mut c = d.a;
        for _ in 0..d.n {
            let k = copy(self, c)?;
            if first == NONE {
                first = k;
            } else {
                self.nodes[last as usize].next = k;
            }
            last = k;
            c = self.nodes[c as usize].next;
        }
        if d.op == N_NOT && self.nodes[first as usize].neg {
            bail!();
        }
        Ok(self.push(d.op, d.neg, d.n, first, last))
    }
}
