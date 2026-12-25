//! Flux balance models: the constructs that Antimony translates to SBML's
//! `fbc` package.

use crate::bail;
use crate::lex::*;
use crate::model::*;

#[derive(Default)]
pub struct Fbc {
    /// Something in the model needs the package.
    pub used: bool,
    pub strict: bool,
    pub constraints: Vec<Constraint>,
    pub objective: u32,
    pub maximize: bool,
    pub fluxes: Vec<Flux>,
    /// Per species with a charge or a chemical formula, see `Var::px`.
    pub species: Vec<Chemistry>,
    /// Parameters for the bounds that are numbers.
    pub params: Vec<(u32, Str, bool)>,
}

#[derive(Clone, Copy, Default)]
pub struct Chemistry {
    pub negative: bool,
    pub charge: Str,
    pub formula: Str,
}

/// One part of the objective: a coefficient and a reaction, or two.
pub struct Flux {
    pub coefficient: f64,
    pub first: u32,
    pub second: u32,
}

/// `a <= r <= b`, or two of these three.
pub struct Constraint {
    op: u8,
    end: [Option<End>; 3],
}

#[derive(Clone, Copy)]
enum End {
    Var(u32),
    Num(Str, bool),
}

impl Fbc {
    pub fn clear(&mut self) {
        self.used = false;
        self.strict = true;
        self.constraints.clear();
        self.objective = NONE;
        self.fluxes.clear();
        self.species.clear();
        self.params.clear();
    }
}

pub fn compares(k: u8) -> bool {
    matches!(k, b'<' | b'>' | T_LE | T_GE | T_EQ)
}

impl Model {
    // ---- parsing ----

    /// `constraint: a < r`, `constraint name: a < r`
    pub fn named_constraint(&mut self) -> R<()> {
        self.next()?;
        let name = if self.tk.k == T_WORD {
            let v = self.var(self.tk.v);
            self.next()?;
            v
        } else {
            self.numbered(b"_con", 2)
        };
        if self.vars[name as usize].ty != Ty::Undef || self.tk.k != b':' {
            bail!();
        }
        self.vars[name as usize].ty = Ty::Con;
        self.next()?;
        let end = self.end()?;
        self.bounds(end)
    }

    /// The same without a name. `first` is the variable already read.
    pub fn constraint(&mut self, first: u32) -> R<()> {
        let end = if first == NONE { self.end()? } else { End::Var(first) };
        if self.tk.k == T_EQ {
            bail!();
        }
        let v = self.numbered(b"_con", 2);
        self.vars[v as usize].ty = Ty::Con;
        self.bounds(end)
    }

    fn end(&mut self) -> R<End> {
        let neg = self.tk.k == b'-';
        if neg {
            self.next()?;
        }
        let e = match self.tk.k {
            T_WORD if !neg => End::Var(self.var(self.tk.v)),
            T_NUM => {
                let t = self.number_text(self.tk.s)?.1;
                // Antimony prints some of these numbers with six digits.
                let b = self.b(t);
                if b.contains(&b'e') || b.iter().filter(|c| **c != b'.').count() > 6 || (neg && b == b"0") {
                    bail!();
                }
                End::Num(t, neg)
            }
            _ => bail!(),
        };
        self.next()?;
        Ok(e)
    }

    fn bounds(&mut self, first: End) -> R<()> {
        let op = self.tk.k;
        if !compares(op) {
            bail!();
        }
        self.next()?;
        let mut end = [Some(first), Some(self.end()?), None];
        if !matches!(self.tk.k, b';' | b'\n' | T_EOF) {
            let same = match op {
                b'<' | T_LE => matches!(self.tk.k, b'<' | T_LE),
                b'>' | T_GE => matches!(self.tk.k, b'>' | T_GE),
                _ => false,
            };
            if !same {
                bail!();
            }
            self.next()?;
            end[2] = Some(self.end()?);
        }
        self.fbc.constraints.push(Constraint { op, end });
        Ok(())
    }

    /// `maximize f`, `name: maximize f`
    pub fn objective(&mut self, name: u32) -> R<()> {
        let maximize = self.tk.v == K_MAXIMIZE;
        self.next()?;
        if self.fbc.objective != NONE {
            bail!();
        }
        let f = self.formula()?;
        if f.kind == FK::Empty || f.units {
            bail!();
        }
        let r = self.nodes[f.root as usize];
        let mut v = name;
        if v == NONE && r.op == N_NAME {
            // The name of a formula, not of a reaction.
            let x = self.syms[r.a as usize].var;
            if matches!(self.vars[x as usize].ty, Ty::Undef | Ty::Form) {
                self.fvars.truncate(f.v0 as usize);
                v = x;
            }
        }
        if v == NONE || v == name {
            if v == NONE {
                v = self.numbered(b"_objective", 3);
            }
            if self.fvars[f.v0 as usize..].contains(&v) {
                bail!();
            }
            self.set_formula(v, f)?;
        }
        self.fbc.objective = v;
        self.fbc.maximize = maximize;
        Ok(())
    }

    /// `geneProduct a, b`
    pub fn gene_products(&mut self) -> R<()> {
        loop {
            self.next()?;
            if self.tk.k != T_WORD {
                bail!();
            }
            let v = self.var(self.tk.v);
            self.set_type(v, Ty::Gene)?;
            self.next()?;
            if self.tk.k != b',' {
                return Ok(());
            }
        }
    }

    /// `r.geneProductAssociation = (a && b) || c`
    pub fn gene_association(&mut self, v: u32) -> R<()> {
        let x = self.vars[v as usize];
        if x.ty != Ty::Rxn || x.px == NONE || self.tk.k != b'=' {
            bail!();
        }
        self.next()?;
        let f = self.formula()?;
        if f.kind == FK::Empty || self.rxns[x.px as usize].genes != NONE {
            bail!();
        }
        self.only_genes(f.root)?;
        for i in f.v0..f.v1 {
            self.set_type(self.fvars[i as usize], Ty::Gene)?;
        }
        self.rxns[x.px as usize].genes = f.root;
        self.fbc.used = true;
        Ok(())
    }

    fn only_genes(&self, n: u32) -> R<()> {
        let d = self.nodes[n as usize];
        match d.op {
            N_NAME => return Ok(()),
            N_AND | N_OR if d.n >= 2 => {}
            _ => bail!(),
        }
        let mut c = d.a;
        for _ in 0..d.n {
            self.only_genes(c)?;
            c = self.nodes[c as usize].next;
        }
        Ok(())
    }

    /// `s.charge = 1` and `s.formula is "H2O"`, from the `=` or `is` on.
    pub fn chemistry(&mut self, v: u32, charge: bool) -> R<()> {
        self.set_type(v, Ty::Spec)?;
        let mut c = Chemistry::default();
        if charge {
            if self.tk.k != b'=' {
                bail!();
            }
            self.next()?;
            let f = self.formula()?;
            if f.kind != FK::Number || self.not_finite || (f.neg && self.b(f.val) == b"0") {
                bail!();
            }
            c.charge = f.val;
            c.negative = f.neg;
        } else {
            if self.tk.k != T_KW || self.tk.v != K_IS {
                bail!();
            }
            self.next()?;
            if self.tk.k != T_TEXT || !is_chemical(self.b(self.tk.s)) {
                bail!();
            }
            c.formula = self.tk.s;
            self.next()?;
        }
        self.fbc.used = true;
        let i = self.vars[v as usize].px;
        if i == NONE {
            self.vars[v as usize].px = self.fbc.species.len() as u32;
            self.fbc.species.push(c);
            return Ok(());
        }
        let old = &mut self.fbc.species[i as usize];
        if charge {
            old.charge = c.charge;
            old.negative = c.negative;
        } else {
            old.formula = c.formula;
        }
        Ok(())
    }

    // ---- when the model is complete ----

    pub fn finish_fbc(&mut self) -> R<()> {
        let genes = !self.by_type[Ty::Gene as usize].is_empty();
        self.fbc.used |= genes || !self.fbc.constraints.is_empty() || self.fbc.objective != NONE;
        if !self.fbc.used {
            return Ok(());
        }
        if !self.events.is_empty() {
            bail!();
        }
        for x in &self.vars {
            match x.ty {
                Ty::Con | Ty::Gene => {
                    if x.unit != NONE || x.comp != NONE || x.ft != FT::Initial || x.cn != Cn::Default {
                        bail!();
                    }
                }
                _ => {
                    self.no_logic(&x.val)?;
                    if x.ft == FT::Rate {
                        self.no_logic(&self.rates[x.rate as usize])?;
                    }
                }
            }
        }
        for f in self.rxns.iter().map(|r| &r.kl).chain(self.funcs.iter().map(|f| &f.body)) {
            self.no_logic(f)?;
        }
        if genes {
            let mut labels = std::collections::HashSet::new();
            for v in &self.by_type[Ty::Gene as usize] {
                let x = &self.vars[*v as usize];
                let label = if x.disp.len > 0 { self.b(x.disp) } else { self.var_name(*v) };
                if !labels.insert(label) {
                    bail!();
                }
            }
        }
        self.flux_bounds()?;
        self.fluxes()?;
        self.fbc.strict = self.is_strict();
        Ok(())
    }

    /// Antimony takes any error, even one that it ignores, as a reason not to
    /// be strict; those are about numbers used as truth values.
    fn no_logic(&self, f: &Formula) -> R<()> {
        if f.root == NONE || !matches!(f.kind, FK::General) {
            return Ok(());
        }
        let mut todo = vec![f.root];
        while let Some(n) = todo.pop() {
            let d = self.nodes[n as usize];
            if matches!(d.op, N_AND..=N_GE | N_TRUE | N_FALSE | N_PIECEWISE) {
                bail!();
            }
            let mut c = d.a;
            for _ in 0..d.n + (d.op == N_UFUNC) as u16 {
                todo.push(c);
                c = self.nodes[c as usize].next;
            }
        }
        Ok(())
    }

    fn flux_bounds(&mut self) -> R<()> {
        let list = std::mem::take(&mut self.fbc.constraints);
        for c in &list {
            let reaction = |m: &Model, e: Option<End>| match e {
                Some(End::Var(v)) if m.vars[v as usize].ty == Ty::Rxn => m.vars[v as usize].px,
                _ => NONE,
            };
            let rising = matches!(c.op, b'<' | T_LE);
            let (r, low, high) = if c.end[2].is_some() {
                (reaction(self, c.end[1]), c.end[0], c.end[2])
            } else if reaction(self, c.end[1]) != NONE {
                (reaction(self, c.end[1]), c.end[0], None)
            } else {
                (reaction(self, c.end[0]), None, c.end[1])
            };
            if r == NONE {
                bail!();
            }
            let (low, high) = if c.op == T_EQ {
                (low.or(high), low.or(high))
            } else if rising {
                (low, high)
            } else {
                (high, low)
            };
            for (i, e) in [low, high].into_iter().enumerate() {
                if let Some(e) = e {
                    self.rxns[r as usize].bounds[i] = self.bound(e)?;
                }
            }
        }
        self.fbc.constraints = list;
        Ok(())
    }

    /// The symbol of the parameter for a bound.
    fn bound(&mut self, e: End) -> R<u32> {
        let (t, neg) = match e {
            End::Var(v) => {
                if !matches!(self.vars[v as usize].ty, Ty::Form | Ty::Undef) || v == self.fbc.objective {
                    bail!();
                }
                return Ok(self.vars[v as usize].sym);
            }
            End::Num(t, neg) => (t, neg),
        };
        let mut id = if neg { b"fb_neg_".to_vec() } else { b"fb_".to_vec() };
        id.extend(self.b(t).iter().map(|c| if *c == b'.' { b'_' } else { *c }));
        let s = self.intern_new(&id);
        if self.syms[s as usize].var != NONE {
            bail!();
        }
        match self.fbc.params.iter().find(|p| p.0 == s) {
            // `0.5` and `0_5` cannot both be numbers.
            Some(_) => {}
            None => self.fbc.params.push((s, t, neg)),
        }
        Ok(s)
    }

    fn fluxes(&mut self) -> R<()> {
        let v = self.fbc.objective;
        if v == NONE {
            return Ok(());
        }
        let x = self.vars[v as usize];
        if x.ty != Ty::Form || x.ft != FT::Initial || x.val.kind == FK::Empty || x.ann != NONE || x.unit != NONE || x.comp != NONE {
            bail!();
        }
        if self.fvars.contains(&v) {
            bail!();
        }
        let mut list = Vec::new();
        self.fluxes_of(x.val.root, &mut list)?;
        if list.iter().any(|f| f.coefficient == 0.0) {
            bail!();
        }
        self.fbc.fluxes = list;
        self.by_type[Ty::Form as usize].retain(|w| *w != v);
        Ok(())
    }

    fn fluxes_of(&self, n: u32, out: &mut Vec<Flux>) -> R<()> {
        let d = self.nodes[n as usize];
        let name = |n: u32| -> R<u32> {
            let d = self.nodes[n as usize];
            if d.op != N_NAME || self.vars[self.syms[d.a as usize].var as usize].ty != Ty::Rxn {
                bail!();
            }
            Ok(d.a)
        };
        let next = |n: u32| self.nodes[n as usize].next;
        match d.op {
            N_NAME => out.push(Flux { coefficient: 1.0, first: name(n)?, second: NONE }),
            N_PLUS => {
                let mut c = d.a;
                for _ in 0..d.n {
                    self.fluxes_of(c, out)?;
                    c = next(c);
                }
            }
            N_MINUS => {
                if d.n == 2 {
                    self.fluxes_of(d.a, out)?;
                }
                let from = out.len();
                self.fluxes_of(d.b, out)?;
                for f in &mut out[from..] {
                    f.coefficient = -f.coefficient;
                }
            }
            N_TIMES if d.n == 2 || d.n == 3 => {
                let c = self.nodes[d.a as usize];
                let (coefficient, first, rest) = if matches!(c.op, N_INT | N_REAL | N_E) {
                    let t = self.b(Str { off: c.a, len: c.b });
                    let x: f64 = std::str::from_utf8(t).unwrap().parse().unwrap();
                    (if c.neg { -x } else { x }, next(d.a), d.n - 2)
                } else {
                    (1.0, d.a, d.n - 1)
                };
                let second = match rest {
                    0 => NONE,
                    1 => name(next(first))?,
                    _ => bail!(),
                };
                out.push(Flux { coefficient, first: name(first)?, second });
            }
            _ => bail!(),
        }
        Ok(())
    }

    /// What `fbc:strict` asks for.
    fn is_strict(&self) -> bool {
        let number = |t: Str, neg: bool| {
            let x = std::str::from_utf8(self.b(t)).unwrap().parse::<f64>().unwrap_or(f64::NAN);
            if neg { -x } else { x }
        };
        // Few bounds are shared by many reactions.
        let mut known = std::collections::HashMap::new();
        let mut value = |s: u32| -> f64 {
            *known.entry(s).or_insert_with(|| {
                if let Some(p) = self.fbc.params.iter().find(|p| p.0 == s) {
                    return number(p.1, p.2);
                }
                let x = &self.vars[self.syms[s as usize].var as usize];
                if x.val.kind != FK::Number || x.ft != FT::Initial || !x.is_const {
                    return f64::NAN;
                }
                number(x.val.val, x.val.neg)
            })
        };
        for r in &self.rxns {
            if !matches!(r.arrow, Arrow::Reversible | Arrow::Irreversible) {
                continue;
            }
            if r.bounds.contains(&NONE) {
                return false;
            }
            let (low, high) = (value(r.bounds[0]), value(r.bounds[1]));
            if low.is_nan() || high.is_nan() || low == f64::INFINITY || high == f64::NEG_INFINITY || low > high {
                return false;
            }
        }
        self.parts.iter().all(|p| {
            p.sv == NONE || {
                let x = &self.vars[p.sv as usize];
                x.val.kind == FK::Number && x.ft == FT::Initial && x.is_const && number(x.val.val, x.val.neg).is_finite()
            }
        })
    }
}

/// Capital letter first, and after each number.
fn is_chemical(b: &[u8]) -> bool {
    !b.is_empty()
        && b.iter().all(u8::is_ascii_alphanumeric)
        && b[0].is_ascii_uppercase()
        && b.windows(2).all(|w| !w[0].is_ascii_digit() || !w[1].is_ascii_lowercase())
}
