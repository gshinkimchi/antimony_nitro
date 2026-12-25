//! Formulas. Antimony glues the tokens of a formula together and hands the
//! text to libSBML's L3 formula parser; this gives the same tree directly.

use crate::bail;
use crate::lex::*;
use crate::model::*;

/// Binding strengths of libSBML's grammar, from loose to tight.
const LOGIC: u8 = 1;
const COMPARE: u8 = 2;
const SUM: u8 = 3;
const PRODUCT: u8 = 4;
const SIGN: u8 = 5;
const POWER: u8 = 6;

const MAX_DEPTH: u32 = 200;

fn is_compare(op: u8) -> bool {
    (N_EQ..=N_GE).contains(&op)
}

impl Model {
    /// Reads a formula from the current token up to the first that cannot
    /// be part of one.
    pub fn formula(&mut self) -> R<Formula> {
        let v0 = self.fvars.len() as u32;
        self.unit_syms.clear();
        self.not_finite = false;
        if !self.starts_operand() {
            return Ok(EMPTY);
        }
        let first = self.ntok;
        let root = self.expr(0)?;
        let count = self.ntok - first;
        match self.tk.k {
            b';' | b'\n' | T_EOF | b',' | b':' | T_KW => {}
            _ => bail!(),
        }
        let mut f = Formula { root, kind: FK::General, units: !self.unit_syms.is_empty(), v0, v1: self.fvars.len() as u32, ..EMPTY };
        let r = self.nodes[root as usize];
        if self.not_finite && count != 1 + r.neg as u32 {
            bail!();
        }
        match r.op {
            N_INT | N_REAL | N_E if count == 1 + r.neg as u32 => {
                f.kind = FK::Number;
                f.neg = r.neg;
                f.val = Str { off: r.a, len: r.b };
            }
            N_INF | N_NAN => {
                f.kind = FK::Number;
                f.neg = r.neg;
                f.val = self.keep(if r.op == N_INF { b"INF" } else { b"NaN" });
            }
            N_DIV | N_TIMES if r.n == 2 => {
                let (l, r2) = (self.nodes[r.a as usize], self.nodes[r.b as usize]);
                if matches!(l.op, N_INT | N_REAL | N_E) && r2.op == N_NAME && count == 3 + l.neg as u32 {
                    f.kind = if r.op == N_DIV { FK::Over } else { FK::Times };
                    f.neg = l.neg;
                    f.val = Str { off: l.a, len: l.b };
                    f.over = self.syms[r2.a as usize].var;
                }
            }
            _ => {}
        }
        Ok(f)
    }

    #[inline]
    fn starts_operand(&self) -> bool {
        matches!(self.tk.k, T_NUM | T_WORD | T_CONST | T_FUNC | T_UFUNC | b'(' | b'-' | b'+' | b'!' | T_MOD)
    }

    #[inline]
    fn node(&mut self, op: u8, a: u32, b: u32, n: u16) -> u32 {
        self.nodes.push(Node { op, neg: false, n, a, b, next: NONE });
        self.nodes.len() as u32 - 1
    }

    fn append(&mut self, parent: u32, child: u32) -> R<()> {
        let last = self.nodes[parent as usize].b;
        self.nodes[last as usize].next = child;
        let p = &mut self.nodes[parent as usize];
        p.b = child;
        if p.n == u16::MAX {
            bail!();
        }
        p.n += 1;
        Ok(())
    }

    fn pair(&mut self, op: u8, l: u32, r: u32) -> u32 {
        self.nodes[l as usize].next = r;
        self.node(op, l, r, 2)
    }

    fn expr(&mut self, above: u8) -> R<u32> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            bail!();
        }
        let mut l = self.operand()?;
        let mut nested = 0;
        loop {
            let (op, power) = match self.tk.k {
                b'*' => (N_TIMES, PRODUCT),
                b'+' => (N_PLUS, SUM),
                b'-' => (N_MINUS, SUM),
                b'/' => (N_DIV, PRODUCT),
                b'^' => (N_POW, POWER),
                T_AND => (N_AND, LOGIC),
                T_OR => (N_OR, LOGIC),
                T_EQ => (N_EQ, COMPARE),
                T_NE => (N_NEQ, COMPARE),
                b'<' => (N_LT, COMPARE),
                b'>' => (N_GT, COMPARE),
                T_LE => (N_LE, COMPARE),
                T_GE => (N_GE, COMPARE),
                b'%' => (N_MODULO, PRODUCT),
                _ => break,
            };
            if power <= above {
                break;
            }
            self.next()?;
            let r = self.expr(if op == N_POW { POWER - 1 } else { power })?;
            let lop = self.nodes[l as usize].op;
            match op {
                N_MODULO => l = self.modulo(l, r)?,
                N_PLUS | N_TIMES | N_AND | N_OR if lop == op => self.append(l, r)?,
                _ => {
                    if power == COMPARE
                        && (is_compare(lop) || lop == N_AND || is_compare(self.nodes[r as usize].op))
                    {
                        // Chained comparisons have rules of their own.
                        bail!();
                    }
                    nested += 1;
                    if nested > MAX_DEPTH {
                        bail!();
                    }
                    l = self.pair(op, l, r);
                }
            }
        }
        self.depth -= 1;
        Ok(l)
    }

    fn operand(&mut self) -> R<u32> {
        let t = self.tk;
        match t.k {
            T_WORD => {
                let n = if let Some(args) = &self.in_func {
                    if !args.contains(&t.v) {
                        bail!();
                    }
                    self.node(N_NAME, t.v, 0, 0)
                } else {
                    let v = self.var(t.v);
                    self.fvars.push(v);
                    self.node(N_NAME, t.v, 0, 0)
                };
                self.next()?;
                self.after_operand()?;
                Ok(n)
            }
            T_NUM => {
                let n = self.num_node(t.s)?;
                self.next()?;
                if self.tk.k == T_WORD {
                    if self.in_func.is_some() {
                        bail!();
                    }
                    let u = self.tk.v;
                    let v = self.var(u);
                    self.fvars.push(v);
                    self.unit_syms.push(u);
                    self.next()?;
                    self.after_operand()?;
                    return Ok(self.node(N_UNITS, n, u, 0));
                }
                self.after_operand()?;
                Ok(n)
            }
            b'(' => {
                self.next()?;
                let first = self.ntok;
                let n = self.expr(0)?;
                let count = self.ntok - first;
                if self.tk.k != b')' {
                    bail!();
                }
                self.next()?;
                self.after_operand()?;
                self.ratio(n, count)
            }
            b'-' => {
                self.next()?;
                let n = self.expr(SIGN)?;
                let d = self.nodes[n as usize];
                match d.op {
                    N_INT | N_REAL | N_E | N_RAT => {
                        self.nodes[n as usize].neg = !d.neg;
                        Ok(n)
                    }
                    N_UNITS => {
                        let c = &mut self.nodes[d.a as usize];
                        c.neg = !c.neg;
                        Ok(n)
                    }
                    N_INF if !d.neg => {
                        self.nodes[n as usize].neg = true;
                        Ok(n)
                    }
                    N_INF | N_NAN => bail!(),
                    N_MINUS if d.n == 1 => Ok(d.a),
                    _ => Ok(self.node(N_MINUS, n, n, 1)),
                }
            }
            b'+' => {
                self.next()?;
                self.expr(SIGN)
            }
            b'!' => {
                self.next()?;
                let n = self.expr(SIGN)?;
                Ok(self.node(N_NOT, n, n, 1))
            }
            T_CONST => {
                let op = self.syms[t.v as usize].arg;
                if self.in_func.is_some() && matches!(op, N_TIME | N_AVO) {
                    bail!();
                }
                self.not_finite |= matches!(op, N_INF | N_NAN);
                let n = self.node(op, 0, 0, 0);
                self.next()?;
                self.after_operand()?;
                Ok(n)
            }
            T_FUNC | T_UFUNC => self.call(t),
            _ => bail!(),
        }
    }

    fn copy(&mut self, n: u32) -> R<u32> {
        if self.nodes.len() > 1 << 24 {
            bail!();
        }
        let d = self.nodes[n as usize];
        let me = self.node(d.op, d.a, d.b, d.n);
        self.nodes[me as usize].neg = d.neg;
        if d.op == N_UNITS || d.op == N_RAT {
            let a = self.copy(d.a)?;
            self.nodes[me as usize].a = a;
            if d.op == N_RAT {
                self.nodes[me as usize].b = self.copy(d.b)?;
            }
        } else if d.n > 0 || d.op == N_UFUNC {
            let mut c = d.a;
            let mut last = self.copy(c)?;
            self.nodes[me as usize].a = last;
            while c != d.b {
                c = self.nodes[c as usize].next;
                let k = self.copy(c)?;
                self.nodes[last as usize].next = k;
                last = k;
            }
            self.nodes[me as usize].b = last;
        }
        Ok(me)
    }

    /// `x % y`, for which libSBML writes
    /// `piecewise(x - y*ceil(x/y), xor(x < 0, y < 0), x - y*floor(x/y))`.
    fn modulo(&mut self, x: u32, y: u32) -> R<u32> {
        let mut branch = |rounding: u8| -> R<u32> {
            let (a, b) = (self.copy(x)?, self.copy(y)?);
            let q = self.pair(N_DIV, a, b);
            let q = self.node(rounding, q, q, 1);
            let b = self.copy(y)?;
            let p = self.pair(N_TIMES, b, q);
            let a = self.copy(x)?;
            Ok(self.pair(N_MINUS, a, p))
        };
        let up = branch(N_CEILING)?;
        let down = branch(N_FLOOR)?;
        let mut negative = |v: u32| -> R<u32> {
            let v = self.copy(v)?;
            let s = self.keep(b"0");
            let zero = self.node(N_INT, s.off, s.len, 0);
            Ok(self.pair(N_LT, v, zero))
        };
        let (a, b) = (negative(x)?, negative(y)?);
        let test = self.pair(N_XOR, a, b);
        let me = self.pair(N_PIECEWISE, up, test);
        self.append(me, down)?;
        Ok(me)
    }

    /// Two operands in a row mean something only in libSBML's lexer.
    #[inline]
    fn after_operand(&self) -> R<()> {
        if matches!(self.tk.k, T_WORD | T_NUM | T_CONST | T_FUNC | T_UFUNC | T_MOD | b'(' | T_TEXT | b'!') {
            bail!();
        }
        Ok(())
    }

    /// `(1/2)` is one token to libSBML: a rational number.
    pub fn ratio(&mut self, n: u32, count: u32) -> R<u32> {
        let d = self.nodes[n as usize];
        if d.op != N_DIV || d.n != 2 {
            return Ok(n);
        }
        let (l, r) = (self.nodes[d.a as usize], self.nodes[d.b as usize]);
        let whole = |m: &Model, c: Node| {
            matches!(c.op, N_INT | N_REAL) && m.b(Str { off: c.a, len: c.b }).iter().all(u8::is_ascii_digit)
        };
        if !whole(self, l) || !whole(self, r) {
            return Ok(n);
        }
        if l.op != N_INT || r.op != N_INT || count != 3 + l.neg as u32 + r.neg as u32 || self.b(Str { off: r.a, len: r.b }) == b"0" {
            bail!();
        }
        Ok(self.node(N_RAT, d.a, d.b, 0))
    }

    fn num_node(&mut self, s: Str) -> R<u32> {
        let (op, t) = self.number_text(s)?;
        Ok(self.node(op, t.off, t.len, 0))
    }

    /// The number as Antimony prints it, and what libSBML takes it for.
    pub fn number_text(&mut self, s: Str) -> R<(u8, Str)> {
        let b = self.b(s);
        // Most are in their final form: no zeros to strip, no exponent.
        let mut dot = usize::MAX;
        let mut plain = b.len() <= 15;
        for (i, c) in b.iter().enumerate() {
            if *c == b'.' {
                dot = i;
            } else if !c.is_ascii_digit() {
                plain = false;
            }
        }
        let n = b.len();
        plain = plain
            && if dot == usize::MAX {
                n < 10 && (b[0] != b'0' || n == 1)
            } else {
                dot > 0
                    && b[n - 1] != b'0'
                    && dot != n - 1
                    && if b[0] == b'0' { dot == 1 && n > 2 && (b[2] != b'0' || (n > 3 && b[3] != b'0')) } else { true }
            };
        if plain {
            return Ok((if dot == usize::MAX { N_INT } else { N_REAL }, s));
        }
        let b = b.to_vec();
        let off = self.extra.len() as u32 | 1 << 31;
        if crate::num::canonical(&b, &mut self.extra).is_none() {
            bail!();
        }
        let t = Str { off, len: (self.extra.len() as u32 | 1 << 31) - off };
        let c = self.b(t);
        let op = if c.contains(&b'e') {
            N_E
        } else if c.contains(&b'.') {
            N_REAL
        } else if c.len() < 10 || (c.len() == 10 && c <= b"2147483647") {
            N_INT
        } else {
            N_REAL
        };
        Ok((op, t))
    }

    fn call(&mut self, t: Tok) -> R<u32> {
        let code = if t.k == T_UFUNC { N_UFUNC } else { self.syms[t.v as usize].arg };
        if code == F_OTHER || (code == N_DELAY && self.in_func.is_some()) {
            bail!();
        }
        self.next()?;
        if self.tk.k != b'(' {
            bail!();
        }
        self.next()?;
        // User functions keep their name as the first child.
        let me = self.node(code, NONE, NONE, 0);
        if t.k == T_UFUNC {
            let name = self.node(N_NAME, t.v, 0, 0);
            let m = &mut self.nodes[me as usize];
            m.a = name;
            m.b = name;
        }
        let mut n = 0;
        let mut count = 0;
        if self.tk.k != b')' {
            loop {
                let first = self.ntok;
                let c = self.expr(0)?;
                count = self.ntok - first;
                n += 1;
                if self.nodes[me as usize].b == NONE {
                    let m = &mut self.nodes[me as usize];
                    m.a = c;
                    m.b = c;
                    m.n = 1;
                } else {
                    self.append(me, c)?;
                }
                if self.tk.k == b',' {
                    self.next()?;
                    continue;
                }
                if self.tk.k == b')' {
                    break;
                }
                bail!();
            }
        }
        self.next()?;
        self.after_operand()?;
        if n == 1 {
            // f(1/2) is a name followed by a rational: a syntax error.
            let c = self.nodes[me as usize].b;
            if self.ratio(c, count)? != c {
                bail!();
            }
        }
        let ok = match code {
            N_UFUNC => {
                let f = self.syms[t.v as usize].var as usize;
                n == self.funcs[f].args.len()
            }
            N_POW | N_ROOT | N_DELAY | N_DIV | N_NEQ => n == 2,
            F_LOG => n == 1 || n == 2,
            N_MINUS => n == 1 || n == 2,
            N_PLUS | N_TIMES | N_AND | N_OR | N_XOR => n >= 2,
            N_EQ..=N_GE | N_MAX | N_MIN => n >= 2,
            N_PIECEWISE => n >= 1,
            _ => n == 1,
        };
        if !ok {
            bail!();
        }
        let arg = self.nodes[me as usize].a;
        match code {
            F_LN => self.nodes[me as usize].op = N_ABS + 29,
            F_LOG if n == 1 => self.nodes[me as usize].op = N_ABS + 29,
            F_LOG => self.nodes[me as usize].op = N_LOG,
            F_SQR => {
                let two = self.two();
                self.nodes[me as usize].op = N_POW;
                self.append(me, two)?;
            }
            F_SQRT | F_LOG10 => {
                let base = if code == F_SQRT { self.two() } else { self.ten() };
                self.nodes[base as usize].next = arg;
                let m = &mut self.nodes[me as usize];
                m.op = if code == F_SQRT { N_ROOT } else { N_LOG };
                m.a = base;
                m.n = 2;
            }
            _ => {}
        }
        Ok(me)
    }

    fn two(&mut self) -> u32 {
        let s = self.keep(b"2");
        self.node(N_INT, s.off, s.len, 0)
    }

    fn ten(&mut self) -> u32 {
        let s = self.keep(b"10");
        self.node(N_INT, s.off, s.len, 0)
    }
}
