//! Tokens. Follows `antimony_yylex` in `antimony.ypp`.

use crate::bail;
use crate::model::*;
use crate::xml::{after_spaces, find3};

/// Keyword codes.
pub const K_MODULE: u32 = 0;
pub const K_END: u32 = 1;
pub const K_SPECIES: u32 = 2;
pub const K_FORMULA: u32 = 3;
pub const K_REACTION: u32 = 4;
pub const K_COMPARTMENT: u32 = 5;
pub const K_HAS: u32 = 6;
pub const K_IN: u32 = 7;
pub const K_IS: u32 = 8;
pub const K_VAR: u32 = 9;
pub const K_CONST: u32 = 10;
pub const K_SUBST: u32 = 11;
pub const K_AT: u32 = 12;
pub const K_AFTER: u32 = 13;
pub const K_FUNCTION: u32 = 14;
pub const K_UNIT: u32 = 15;
pub const K_CONSTRAINT: u32 = 16;
pub const K_MAXIMIZE: u32 = 17;
pub const K_MINIMIZE: u32 = 18;
pub const K_GENE: u32 = 19;
/// Words of constructs that only the C++ implementation handles.
/// Not a word of Antimony, but a name that only the C++ code gets like the
/// original. `__main` is the module that all else is in.
pub const K_ODD: u32 = 98;
pub const K_OTHER: u32 = 99;

/// Node operations. Those from `N_PLUS` to `N_LAST_SIMPLE` have an element
/// name in `write::TAGS`.
pub const N_NAME: u8 = 0;
pub const N_INT: u8 = 1;
pub const N_REAL: u8 = 2;
pub const N_E: u8 = 3;
pub const N_RAT: u8 = 4;
pub const N_UNITS: u8 = 5;
pub const N_TRUE: u8 = 6;
pub const N_FALSE: u8 = 7;
pub const N_PI: u8 = 8;
pub const N_EXPO: u8 = 9;
pub const N_INF: u8 = 10;
pub const N_NAN: u8 = 11;
pub const N_TIME: u8 = 12;
pub const N_AVO: u8 = 13;
pub const N_UFUNC: u8 = 14;
pub const N_PIECEWISE: u8 = 15;
pub const N_DELAY: u8 = 16;
pub const N_LOG: u8 = 17;
pub const N_ROOT: u8 = 18;
/// Only from SBML, where it is a long `piecewise`.
pub const N_MOD: u8 = 19;
pub const N_PLUS: u8 = 20;
pub const N_TIMES: u8 = 21;
pub const N_MINUS: u8 = 22;
pub const N_DIV: u8 = 23;
pub const N_POW: u8 = 24;
pub const N_AND: u8 = 25;
pub const N_OR: u8 = 26;
pub const N_XOR: u8 = 27;
pub const N_NOT: u8 = 28;
pub const N_EQ: u8 = 29;
pub const N_NEQ: u8 = 30;
pub const N_LT: u8 = 31;
pub const N_LE: u8 = 32;
pub const N_GT: u8 = 33;
pub const N_GE: u8 = 34;
/// First of the functions with one argument, in the order of `write::TAGS`.
pub const N_ABS: u8 = 35;

pub const N_MAX: u8 = N_ABS + 30;
pub const N_MIN: u8 = N_ABS + 31;
pub const N_CEILING: u8 = N_ABS + 13;
pub const N_LN: u8 = N_ABS + 29;
pub const N_FLOOR: u8 = N_ABS + 22;
/// Only while parsing.
pub const N_MODULO: u8 = 100;

/// Function codes that are not node operations.
pub const F_SQRT: u8 = 200;
pub const F_SQR: u8 = 201;
pub const F_LN: u8 = 202;
pub const F_LOG10: u8 = 203;
pub const F_LOG: u8 = 204;
pub const F_OTHER: u8 = 255;

/// One-argument functions, as Antimony spells them, with their MathML names.
const UNARY: &[(&[&[u8]], u8)] = &[
    (&[b"abs"], 0),
    (&[b"acos", b"arccos"], 1),
    (&[b"acosh", b"arccosh"], 2),
    (&[b"acot", b"arccot"], 3),
    (&[b"acoth", b"arccoth"], 4),
    (&[b"acsc", b"arccsc"], 5),
    (&[b"acsch", b"arccsch"], 6),
    (&[b"asec", b"arcsec"], 7),
    (&[b"asech", b"arcsech"], 8),
    (&[b"asin", b"arcsin"], 9),
    (&[b"arcsinh"], 10),
    (&[b"atan", b"arctan"], 11),
    (&[b"atanh", b"arctanh"], 12),
    (&[b"ceil", b"ceiling"], 13),
    (&[b"cos"], 14),
    (&[b"cosh"], 15),
    (&[b"cot"], 16),
    (&[b"coth"], 17),
    (&[b"csc"], 18),
    (&[b"csch"], 19),
    (&[b"exp"], 20),
    (&[b"factorial"], 21),
    (&[b"floor"], 22),
    (&[b"sec"], 23),
    (&[b"sech"], 24),
    (&[b"sin"], 25),
    (&[b"sinh"], 26),
    (&[b"tan"], 27),
    (&[b"tanh"], 28),
];

fn special(b: &[u8]) -> (u8, u8) {
    let kw = |k: u32| (T_KW, k as u8);
    let f = |k: u8| (T_FUNC, k);
    let c = |k: u8| (T_CONST, k);
    match b {
        b"module" | b"model" => kw(K_MODULE),
        b"end" => kw(K_END),
        b"species" => kw(K_SPECIES),
        b"formula" => kw(K_FORMULA),
        b"reaction" => kw(K_REACTION),
        b"compartment" => kw(K_COMPARTMENT),
        b"has" => kw(K_HAS),
        b"in" => kw(K_IN),
        b"is" => kw(K_IS),
        b"var" => kw(K_VAR),
        b"const" | b"ext" => kw(K_CONST),
        b"substanceOnly" => kw(K_SUBST),
        b"at" => kw(K_AT),
        b"after" => kw(K_AFTER),
        b"function" => kw(K_FUNCTION),
        b"unit" => kw(K_UNIT),
        b"constraint" => kw(K_CONSTRAINT),
        b"maximize" => kw(K_MAXIMIZE),
        b"minimize" => kw(K_MINIMIZE),
        b"geneProduct" => kw(K_GENE),
        b"DNA" | b"gene" | b"operator" | b"import" | b"event" | b"delete" => kw(K_OTHER),
        b"true" | b"True" | b"TRUE" => c(N_TRUE),
        b"false" | b"False" | b"FALSE" => c(N_FALSE),
        b"pi" => c(N_PI),
        b"exponentiale" => c(N_EXPO),
        b"avogadro" => c(N_AVO),
        b"time" => c(N_TIME),
        // Only as plain values; Antimony reads its own `INF` and `NaN` as names.
        b"INF" | b"NaN" => kw(K_OTHER),
        // As a unit, it loses its `s`, and is a number then.
        b"avogadros" => kw(K_ODD),
        b"inf" | b"infinity" => c(N_INF),
        b"nan" | b"NAN" | b"notanumber" => c(N_NAN),
        b"sqrt" => f(F_SQRT),
        b"sqr" => f(F_SQR),
        b"ln" => f(F_LN),
        b"log" => f(F_LOG),
        b"log10" => f(F_LOG10),
        b"pow" | b"power" => f(N_POW),
        b"root" => f(N_ROOT),
        b"delay" => f(N_DELAY),
        b"piecewise" => f(N_PIECEWISE),
        b"and" => f(N_AND),
        b"or" => f(N_OR),
        b"xor" => f(N_XOR),
        b"not" => f(N_NOT),
        b"eq" | b"equals" => f(N_EQ),
        b"neq" => f(N_NEQ),
        b"lt" => f(N_LT),
        b"leq" => f(N_LE),
        b"gt" => f(N_GT),
        b"geq" => f(N_GE),
        b"plus" => f(N_PLUS),
        b"minus" => f(N_MINUS),
        b"times" => f(N_TIMES),
        b"divide" => f(N_DIV),
        b"max" => f(N_MAX),
        b"min" => f(N_MIN),
        b"rateOf" | b"quotient" | b"rem" | b"implies" | b"normal" | b"truncatedNormal"
        | b"uniform" | b"exponential" | b"truncatedExponential" | b"gamma" | b"truncatedGamma" | b"poisson"
        | b"truncatedPoisson" | b"bernoulli" | b"binomial" | b"cauchy" | b"chisquare" | b"laplace"
        | b"lognormal" | b"rayleigh" => f(F_OTHER),
        _ => {
            for (names, k) in UNARY {
                if names.contains(&b) {
                    return f(N_ABS + k);
                }
            }
            (T_WORD, 0)
        }
    }
}

/// `truncatedDistribToSBML` replaces these also in the middle of a name.
fn odd(b: &[u8]) -> bool {
    let words: [&[u8]; 4] = [b"truncatedNormal", b"truncatedPoisson", b"truncatedExponential", b"truncatedGamma"];
    words.iter().any(|w| b.len() > w.len() && b.windows(w.len()).any(|x| x == *w))
}

/// What a word is, from its spelling alone.
#[inline]
pub fn classify(b: &[u8]) -> (u8, u8) {
    // Every special word is made of letters, except `log10`, and is short.
    let last = b[b.len() - 1];
    if (b.len() > 14 && odd(b)) || b == b"__main" {
        return (T_KW, K_ODD as u8);
    }
    if b.len() < 2 || b.len() > 20 || b.contains(&b'_') || (last.is_ascii_digit() && last != b'0') {
        return (T_WORD, 0);
    }
    special(b)
}

/// Character classes: 1 letter or `_`, 2 digit.
pub static CLS: [u8; 256] = {
    let mut t = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        let c = i as u8;
        if c.is_ascii_alphabetic() || c == b'_' {
            t[i] = 1;
        } else if c.is_ascii_digit() {
            t[i] = 2;
        }
        i += 1;
    }
    t
};

impl Model {
    #[inline(always)]
    fn at(&self, i: usize) -> u8 {
        // The source is followed by zeros, and nothing looks ahead by more.
        self.src[i]
    }

    /// Reads the next token into `tk`.
    pub fn next(&mut self) -> R<()> {
        self.ntok += 1;
        while self.ahead.feed.is_some() {
            let part = &self.ahead.part;
            let Some(t) = part.tokens.get(self.ahead.at) else {
                self.next_part();
                continue;
            };
            self.ahead.at += 1;
            self.tk = *t;
            if matches!(t.k, T_WORD | T_FUNC | T_CONST) {
                // The parser may know more about it than who read it.
                (self.tk.v, self.tk.k) = part.syms[t.v as usize];
            } else if t.s.off & EXTRA != 0 {
                self.tk.s.off += part.extra;
            }
            return Ok(());
        }
        let mut p = self.pos;
        loop {
            let c = self.at(p);
            if CLS[c as usize] == 1 {
                let start = p;
                p += 1;
                while CLS[self.at(p) as usize] != 0 {
                    p += 1;
                }
                if self.at(p) == b':' && p - start == 3 && self.src[start..p].eq_ignore_ascii_case(b"sbo") {
                    // SBO:0000123 is the number 123.
                    let num = p + 1;
                    let mut q = num;
                    while self.at(q).is_ascii_digit() {
                        q += 1;
                    }
                    if q == num || CLS[self.at(q) as usize] != 0 || self.at(q) == b'.' {
                        bail!();
                    }
                    return self.token(T_NUM, 0, num, q);
                }
                let name = Str { off: start as u32, len: (p - start) as u32 };
                let id = self.intern(name);
                let s = self.syms[id as usize];
                self.pos = p;
                self.tk = Tok { k: s.kind, v: if s.kind == T_KW { s.arg as u32 } else { id }, s: name };
                return Ok(());
            }
            match c {
                b' ' if self.at(p + 1) == b' ' => p = after_spaces(&self.src, p + 2),
                b' ' | b'\t' => p += 1,
                b'0'..=b'9' => return self.number(p),
                b'.' => {
                    if self.at(p + 1).is_ascii_digit() {
                        return self.number(p);
                    }
                    if self.at(p + 1) == b'.' {
                        bail!();
                    }
                    return self.token(c, 0, p, p + 1);
                }
                b'\n' => return self.token(b'\n', 0, p, p + 1),
                b'\r' => {
                    let e = if self.at(p + 1) == b'\n' { p + 2 } else { p + 1 };
                    return self.token(b'\n', 0, p, e);
                }
                b';' | b',' | b'(' | b')' | b'+' | b'*' | b'^' | b'%' | b'$' | b':' | b'\'' => {
                    return self.token(c, 0, p, p + 1)
                }
                b'-' => match self.at(p + 1) {
                    b'>' => return self.token(T_REV, 0, p, p + 2),
                    b'-' => bail!(),
                    b'|' => return self.token(T_INHIBITS, 0, p, p + 2),
                    b'o' if matches!(self.at(p + 2), b' ' | b';') => return self.token(T_ACTIVATES, 0, p, p + 2),
                    _ => return self.token(c, 0, p, p + 1),
                },
                b'=' => match self.at(p + 1) {
                    b'>' => return self.token(T_IRR, 0, p, p + 2),
                    b'=' => return self.token(T_EQ, 0, p, p + 2),
                    _ => return self.token(c, 0, p, p + 1),
                },
                b'<' => {
                    if self.at(p + 1) == b'=' {
                        if matches!(self.at(p + 2), b'=' | b'>') {
                            bail!();
                        }
                        return self.token(T_LE, 0, p, p + 2);
                    }
                    return self.token(c, 0, p, p + 1);
                }
                b'>' => {
                    if self.at(p + 1) == b'=' {
                        return self.token(T_GE, 0, p, p + 2);
                    }
                    return self.token(c, 0, p, p + 1);
                }
                b'!' => {
                    if self.at(p + 1) == b'=' {
                        return self.token(T_NE, 0, p, p + 2);
                    }
                    return self.token(c, 0, p, p + 1);
                }
                b'&' if self.at(p + 1) == b'&' => return self.token(T_AND, 0, p, p + 2),
                b'|' if self.at(p + 1) == b'|' => return self.token(T_OR, 0, p, p + 2),
                b'/' => match self.at(p + 1) {
                    b'/' => p = self.line_end(p),
                    b'*' => {
                        p += 2;
                        while !(self.at(p) == b'*' && self.at(p + 1) == b'/') {
                            if p >= self.n {
                                bail!();
                            }
                            p += 1;
                        }
                        p += 2;
                    }
                    _ => return self.token(c, 0, p, p + 1),
                },
                b'#' => p = self.line_end(p),
                b'"' => return self.quoted(p + 1),
                b'`' if self.at(p + 1) == b'`' && self.at(p + 2) == b'`' => {
                    let from = p + 3;
                    p = from;
                    loop {
                        p = find(&self.src, p, |c| c == b'`');
                        if p >= self.n {
                            bail!();
                        }
                        if self.at(p + 1) == b'`' && self.at(p + 2) == b'`' {
                            break;
                        }
                        p += 1;
                    }
                    self.pos = p + 3;
                    self.tk = Tok { k: T_TEXT, v: 1, s: Str { off: from as u32, len: (p - from) as u32 } };
                    return Ok(());
                }
                0 if p >= self.n => return self.token(T_EOF, 0, self.n, self.n),
                _ => bail!(),
            }
        }
    }

    #[inline(always)]
    fn token(&mut self, k: u8, v: u32, from: usize, to: usize) -> R<()> {
        self.pos = to;
        self.tk = Tok { k, v, s: Str { off: from as u32, len: (to - from) as u32 } };
        Ok(())
    }

    fn line_end(&self, mut p: usize) -> usize {
        while p < self.n && self.src[p] != b'\n' && self.src[p] != b'\r' {
            p += 1;
        }
        p
    }

    fn number(&mut self, from: usize) -> R<()> {
        let mut p = from;
        while self.at(p).is_ascii_digit() {
            p += 1;
        }
        if self.at(p) == b'.' {
            p += 1;
            while self.at(p).is_ascii_digit() {
                p += 1;
            }
        }
        if self.at(p) | 32 == b'e' {
            p += 1;
            if matches!(self.at(p), b'+' | b'-') {
                p += 1;
            }
            if !self.at(p).is_ascii_digit() {
                bail!();
            }
            while self.at(p).is_ascii_digit() {
                p += 1;
            }
        }
        // `strtod` and the C++ streams disagree about what follows here.
        if CLS[self.at(p) as usize] != 0 || self.at(p) == b'.' {
            bail!();
        }
        self.token(T_NUM, 0, from, p)
    }

    fn quoted(&mut self, from: usize) -> R<()> {
        let mut p = from;
        let mut escaped = false;
        loop {
            match self.at(p) {
                b'"' => break,
                b'\\' => {
                    escaped = true;
                    p += 2;
                }
                b'\n' | b'\r' => bail!(),
                0 => bail!(),
                _ => p = find3(&self.src, p + 1, b'"', b'\\', b'"'),
            }
            if p >= self.n {
                bail!();
            }
        }
        let mut s = Str { off: from as u32, len: (p - from) as u32 };
        let odd = self.src[from..p].iter().fold(false, |o, c| o | (*c < b' '));
        if escaped {
            let mut t = Vec::with_capacity(p - from);
            let mut i = from;
            while i < p {
                if self.src[i] == b'\\' {
                    i += 1;
                }
                t.push(self.src[i]);
                i += 1;
            }
            s = self.keep(&t);
        }
        self.pos = p + 1;
        self.tk = Tok { k: T_TEXT, v: odd as u32, s };
        Ok(())
    }

    /// The token after `tk`, which stays the current one.
    pub fn peek(&mut self) -> R<Tok> {
        // A line never ends in between, so the part of the feed stays the same.
        let (pos, at, tk, n) = (self.pos, self.ahead.at, self.tk, self.ntok);
        let fed = self.ahead.feed.is_some();
        self.next()?;
        let t = self.tk;
        // The feed ends early at something that is no token.
        self.pos = if fed && self.ahead.feed.is_none() { self.ahead.end } else { pos };
        self.ahead.at = at;
        self.tk = tk;
        self.ntok = n;
        Ok(t)
    }
}
