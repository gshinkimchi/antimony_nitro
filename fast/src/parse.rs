//! Statements. Follows the grammar in `antimony.ypp` and the rules for what
//! may be set on which kind of variable in `variable.cpp`.

use crate::bail;
use crate::lex::*;
use crate::model::*;

/// Qualifier codes: model qualifiers, then biology ones from `Q_BIOL`.
pub const Q_BIOL: u8 = 8;
const Q_NOTES: u8 = 30;
const Q_CREATED: u8 = 31;
const Q_MODIFIED: u8 = 32;
const Q_NONE: u8 = 40;
// Not qualifiers, but what may come after `x.`
const Q_SBO: u8 = 41;
const Q_GPA: u8 = 42;
const Q_SPECIES: u8 = 43;
const Q_CHARGE: u8 = 44;
const Q_FORMULA: u8 = 45;

fn qualifier(w: &[u8]) -> u8 {
    match w {
        b"is" | b"identity" | b"biological_entity_is" => Q_BIOL,
        b"hasPart" | b"part" => Q_BIOL + 1,
        b"isPartOf" | b"parthood" => Q_BIOL + 2,
        b"isVersionOf" | b"hypernym" | b"biological_system" => Q_BIOL + 3,
        b"hasVersion" | b"version" => Q_BIOL + 4,
        b"isHomologTo" | b"homolog" => Q_BIOL + 5,
        b"isDescribedBy" | b"description" => Q_BIOL + 6,
        b"isEncodedBy" | b"encoder" => Q_BIOL + 7,
        b"encodes" | b"encodement" => Q_BIOL + 8,
        b"occursIn" | b"container" => Q_BIOL + 9,
        b"hasProperty" | b"property" => Q_BIOL + 10,
        b"isPropertyOf" | b"propertyBearer" => Q_BIOL + 11,
        b"hasTaxon" | b"taxon" => Q_BIOL + 12,
        b"model_entity_is" | b"model_source" => 0,
        b"publication" => 1,
        b"isDerivedFrom" | b"origin" => 2,
        b"isInstanceOf" | b"class" => 3,
        b"hasInstance" | b"instance" => 4,
        _ if w.eq_ignore_ascii_case(b"notes") => Q_NOTES,
        _ if w.eq_ignore_ascii_case(b"created") => Q_CREATED,
        _ if w.eq_ignore_ascii_case(b"modified") => Q_MODIFIED,
        _ if w.eq_ignore_ascii_case(b"sboterm") => Q_SBO,
        _ if w.eq_ignore_ascii_case(b"geneproductassociation") || w.eq_ignore_ascii_case(b"gpa") => Q_GPA,
        _ if w.eq_ignore_ascii_case(b"associatedspecies") => Q_SPECIES,
        _ if w.eq_ignore_ascii_case(b"charge") => Q_CHARGE,
        _ if w.eq_ignore_ascii_case(b"formula") || w.eq_ignore_ascii_case(b"chemicalformula") => Q_FORMULA,
        _ => Q_NONE,
    }
}

/// `YYYY-MM-DDThh:mm:ssZ` or with `+hh:mm`, everything in range.
pub fn good_date(b: &[u8]) -> bool {
    let two = |i: usize| (b[i] - b'0') * 10 + b[i + 1] - b'0';
    let shape: &[u8] = match b.len() {
        20 => b"dddd-dd-ddTdd:dd:ddZ",
        25 => b"dddd-dd-ddTdd:dd:dd+dd:dd",
        _ => return false,
    };
    for (c, s) in b.iter().zip(shape) {
        let ok = match s {
            b'd' => c.is_ascii_digit(),
            b'+' => matches!(c, b'+' | b'-'),
            _ => c == s,
        };
        if !ok {
            return false;
        }
    }
    let (mo, d) = (two(5), two(8));
    let days = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    b[0] != b'0'
        && &b[..4] != b"1000"
        && (1..=12).contains(&mo)
        && d >= 1
        && d <= days[mo as usize - 1]
        && two(11) <= 23
        && two(14) <= 59
        && two(17) <= 59
        && (b.len() == 20 || (two(20) <= 12 && two(23) <= 59 && &b[20..] != b"00:00"))
}

#[derive(Clone, Copy)]
struct Decl {
    cn: Cn,
    subst: bool,
    ty: Ty,
}

impl Model {
    /// Parses all of the source.
    pub fn parse(&mut self) -> R<()> {
        self.next()?;
        // What is outside of a model belongs to one called `__main`.
        let mut main = false;
        let mut done = false;
        loop {
            match self.tk.k {
                T_EOF => break,
                b'\n' | b';' => self.next()?,
                T_UFUNC => {
                    self.about_function()?;
                    self.end_of_line()?;
                }
                _ if done => {
                    // Only its name and annotations may follow the model.
                    if self.tk.k != T_MOD {
                        bail!();
                    }
                    self.next()?;
                    if self.tk.k == T_KW && self.tk.v == K_IS {
                        self.next()?;
                        self.model_name()?;
                    } else {
                        self.model_annotation()?;
                    }
                    self.end_of_line()?;
                }
                T_KW if self.tk.v == K_FUNCTION && !main => self.function()?,
                T_KW if self.tk.v == K_MODULE => {
                    let next = self.peek()?;
                    let named = if next.k == T_WORD {
                        // `model notes "..."` is about the current model.
                        self.next()?;
                        let after = self.peek()?;
                        if after.k == T_TEXT || after.k == b'.' {
                            bail!();
                        }
                        true
                    } else {
                        self.next()?;
                        self.tk.k == b'*'
                    };
                    if main || !named {
                        bail!();
                    }
                    self.module()?;
                    done = true;
                }
                _ => {
                    main = true;
                    self.statement()?;
                    self.end_of_line()?;
                }
            }
        }
        if !done {
            if !main {
                bail!();
            }
            self.id = self.keep(b"__main");
        }
        Ok(())
    }

    fn end_of_line(&mut self) -> R<()> {
        match self.tk.k {
            b';' | b'\n' => self.next(),
            T_EOF => Ok(()),
            _ => bail!(),
        }
    }

    fn module(&mut self) -> R<()> {
        if self.tk.k == b'*' {
            self.next()?;
        }
        if self.tk.k != T_WORD {
            bail!();
        }
        let id = self.tk.v;
        self.set_kind(id, T_MOD);
        self.id = self.tk.s;
        self.next()?;
        if self.tk.k == b'(' {
            self.next()?;
            let mut ports = Vec::new();
            while self.tk.k != b')' {
                let v = self.variable()?;
                if ports.contains(&v) {
                    bail!();
                }
                ports.push(v);
                self.set_type(v, Ty::Form)?;
                if self.tk.k == b',' {
                    self.next()?;
                    if self.tk.k == b')' {
                        bail!();
                    }
                } else if self.tk.k != b')' {
                    bail!();
                }
            }
            self.next()?;
        }
        let mut empty = true;
        loop {
            match self.tk.k {
                T_EOF => bail!(),
                b'\n' | b';' => {
                    self.next()?;
                    empty = false;
                }
                T_KW if self.tk.v == K_END => {
                    if empty {
                        bail!();
                    }
                    return self.next();
                }
                T_KW if self.tk.v == K_MODULE => {
                    self.next()?;
                    self.model_annotation()?;
                    self.end_of_line()?;
                }
                _ => {
                    self.statement()?;
                    self.end_of_line()?;
                    empty = false;
                }
            }
        }
    }

    fn model_name(&mut self) -> R<()> {
        if self.tk.k != T_TEXT {
            bail!();
        }
        let s = self.tk.s;
        // Unlike others, a model keeps a name that repeats its id.
        self.disp = self.display_name(s, Str::default(), self.disp)?;
        self.next()
    }

    fn about_function(&mut self) -> R<()> {
        let f = self.syms[self.tk.v as usize].var as usize;
        self.next()?;
        if self.tk.k == T_KW && self.tk.v == K_IS {
            self.next()?;
            if self.tk.k != T_TEXT {
                bail!();
            }
            self.funcs[f].disp = self.display_name(self.tk.s, Str::default(), Str::default())?;
            return self.next();
        }
        bail!()
    }

    fn function(&mut self) -> R<()> {
        self.next()?;
        if self.tk.k != T_WORD || self.syms[self.tk.v as usize].var != NONE {
            bail!();
        }
        let sym = self.tk.v;
        // libSBML has functions of these names.
        if matches!(self.sym_name(sym), b"asinh" | b"lambda" | b"vector" | b"selector") {
            bail!();
        }
        self.next()?;
        if self.tk.k != b'(' {
            bail!();
        }
        self.next()?;
        let mut args = Vec::new();
        while self.tk.k != b')' {
            if self.tk.k != T_WORD || args.contains(&self.tk.v) || self.tk.v == sym {
                bail!();
            }
            args.push(self.tk.v);
            self.next()?;
            if self.tk.k == b',' {
                self.next()?;
                if self.tk.k != T_WORD {
                    bail!();
                }
            } else if self.tk.k != b')' {
                bail!();
            }
        }
        self.next()?;
        while matches!(self.tk.k, b'\n' | b';') {
            self.next()?;
        }
        self.in_func = Some(args);
        let first = self.ntok;
        let body = self.formula()?;
        let count = self.ntok - first;
        let args = self.in_func.take().unwrap();
        if body.kind == FK::Empty {
            bail!();
        }
        // `lambda(1/2)` has a rational for its argument list.
        if args.is_empty() && self.ratio(body.root, count)? != body.root {
            bail!();
        }
        while matches!(self.tk.k, b'\n' | b';') {
            self.next()?;
        }
        if self.tk.k != T_KW || self.tk.v != K_END {
            bail!();
        }
        // The name turns into a function before the word after `end` is read.
        self.set_kind(sym, T_UFUNC);
        self.syms[sym as usize].var = self.funcs.len() as u32;
        self.funcs.push(Func { sym, args, body, disp: Str::default(), sbo: 0, ann: NONE });
        self.next()
    }

    // ---- variables ----

    /// The variable with this name, added if it is new.
    pub fn var(&mut self, sym: u32) -> u32 {
        let v = self.syms[sym as usize].var;
        if v != NONE {
            return v;
        }
        self.new_var(sym)
    }

    fn new_var(&mut self, sym: u32) -> u32 {
        let v = self.push_var(sym);
        let unit: &[(&[u8], f64)] = match self.sym_name(sym) {
            b"substance" => &[(b"mole", 1.0)],
            b"volume" => &[(b"litre", 1.0)],
            b"area" => &[(b"metre", 2.0)],
            b"length" => &[(b"metre", 1.0)],
            b"time_unit" => &[(b"second", 1.0)],
            b"extent" => &[(b"item", 1.0)],
            b"default_compartment" => {
                let one = self.keep(b"1");
                let root = self.nodes.len() as u32;
                self.nodes.push(Node { op: N_INT, neg: false, n: 0, a: one.off, b: one.len, next: NONE });
                let x = &mut self.vars[v as usize];
                x.ty = Ty::Comp;
                x.val = Formula { root, kind: FK::Number, val: one, ..EMPTY };
                x.sbo = 410;
                x.cn = Cn::Const;
                self.explicit_default = v;
                return v;
            }
            _ => return v,
        };
        let kind = self.intern_new(unit[0].0);
        self.default_unit(v, kind, unit[0].1);
        let k = self.var(kind);
        // Fails for a name that is something else already.
        self.unit_clash |= self.set_type(k, Ty::Unit).is_err();
        v
    }

    fn push_var(&mut self, sym: u32) -> u32 {
        let v = self.vars.len() as u32;
        self.vars.push(Var {
            sym,
            ty: Ty::Undef,
            ft: FT::Initial,
            cn: Cn::Default,
            subst: false,
            is_const: false,
            mark: 0,
            sbo: 0,
            unit: NONE,
            comp: NONE,
            sup: NONE,
            disp: Str::default(),
            ann: NONE,
            px: NONE,
            rate: NONE,
            val: EMPTY,
        });
        self.syms[sym as usize].var = v;
        v
    }

    pub fn default_unit(&mut self, v: u32, kind: u32, exp: f64) {
        let name = self.var_name(v).to_vec();
        self.units.push(UnitDef { name, auto: false, el: vec![Elem { kind, exp, mult: 1.0, scale: 0 }] });
        let x = &mut self.vars[v as usize];
        x.ty = Ty::Unit;
        x.px = self.units.len() as u32 - 1;
    }

    /// Adds one of the default unit variables without its elements.
    pub fn push_default_unit(&mut self, sym: u32, kind: u32, exp: f64) -> u32 {
        let v = self.push_var(sym);
        self.default_unit(v, kind, exp);
        v
    }

    pub fn set_type(&mut self, v: u32, t: Ty) -> R<()> {
        let x = &mut self.vars[v as usize];
        if x.ty == t || t == Ty::Undef {
            return Ok(());
        }
        if matches!(x.ty, Ty::Gene | Ty::Con) || matches!(t, Ty::Gene | Ty::Con) && x.ty != Ty::Undef {
            bail!();
        }
        if t == Ty::Spec && x.ft != FT::Initial {
            x.cn = Cn::Const;
        }
        match x.ty {
            Ty::Undef => x.ty = t,
            Ty::Form => {
                if t == Ty::Unit && (x.val.kind != FK::Empty || x.ft != FT::Initial) {
                    bail!();
                }
                if x.ft != FT::Initial && matches!(t, Ty::Evt | Ty::Rxn | Ty::Int) {
                    bail!();
                }
                x.ty = t;
            }
            _ => {
                if t != Ty::Form {
                    bail!();
                }
            }
        }
        Ok(())
    }

    fn set_const(&mut self, v: u32, c: Cn) -> R<()> {
        let x = &mut self.vars[v as usize];
        if matches!(x.ty, Ty::Rxn | Ty::Int | Ty::Evt | Ty::Unit | Ty::Gene | Ty::Con) {
            bail!();
        }
        x.cn = c;
        Ok(())
    }

    fn set_comp(&mut self, v: u32, c: u32) -> R<()> {
        self.set_type(c, Ty::Comp)?;
        let x = &mut self.vars[v as usize];
        if (x.comp != NONE && x.comp != c) || c == v {
            bail!();
        }
        x.comp = c;
        Ok(())
    }

    /// A formula that names variables cannot be replaced here: the loop
    /// check sees only the last one, Antimony checks each as it comes.
    fn replaceable(&self, f: &Formula) -> bool {
        matches!(f.kind, FK::Empty | FK::Number)
    }

    fn mark_units(&mut self) -> R<()> {
        for i in 0..self.unit_syms.len() {
            let v = self.var(self.unit_syms[i]);
            self.set_type(v, Ty::Unit)?;
        }
        Ok(())
    }

    pub fn set_formula(&mut self, v: u32, mut f: Formula) -> R<()> {
        let x = self.vars[v as usize];
        match x.ty {
            Ty::Undef => self.vars[v as usize].ty = Ty::Form,
            Ty::Form | Ty::Comp | Ty::Spec | Ty::Stoi => {}
            Ty::Gene if f.root != NONE && self.nodes[f.root as usize].op == N_NAME && f.v1 == f.v0 + 1 => {
                self.set_type(self.fvars[f.v0 as usize], Ty::Spec)?;
            }
            _ => bail!(),
        }
        if x.ft == FT::Assign || !self.replaceable(&x.val) {
            bail!();
        }
        if f.units {
            self.mark_units()?;
            let r = self.nodes[f.root as usize];
            if self.fvars[f.v0 as usize..f.v1 as usize].contains(&v) {
                bail!();
            }
            if r.op == N_UNITS {
                // A number with units: they become those of the variable.
                let c = self.nodes[r.a as usize];
                if !matches!(c.op, N_INT | N_REAL | N_E) {
                    bail!();
                }
                // Zero loses its sign then.
                if c.neg && !self.b(Str { off: c.a, len: c.b }).iter().any(|c| matches!(c, b'1'..=b'9')) {
                    bail!();
                }
                let u = self.fixed_unit(r.b);
                let u = self.var(u);
                self.set_type(u, Ty::Unit)?;
                self.vars[v as usize].unit = u;
                f = Formula {
                    root: r.a,
                    kind: FK::Number,
                    neg: c.neg,
                    val: Str { off: c.a, len: c.b },
                    v0: 0,
                    v1: 0,
                    ..EMPTY
                };
            }
        }
        self.vars[v as usize].val = f;
        Ok(())
    }

    fn set_assignment(&mut self, v: u32, f: Formula) -> R<()> {
        let x = self.vars[v as usize];
        if f.kind == FK::Empty || !matches!(x.ty, Ty::Undef | Ty::Form | Ty::Comp | Ty::Spec | Ty::Stoi) {
            bail!();
        }
        if x.ft == FT::Rate || !self.replaceable(&x.val) {
            bail!();
        }
        self.mark_units()?;
        let x = &mut self.vars[v as usize];
        if x.ty == Ty::Undef {
            x.ty = Ty::Form;
        }
        x.ft = FT::Assign;
        x.val = f;
        Ok(())
    }

    fn set_rate(&mut self, v: u32, f: Formula) -> R<()> {
        let x = self.vars[v as usize];
        if f.kind == FK::Empty || !matches!(x.ty, Ty::Undef | Ty::Form | Ty::Comp | Ty::Spec | Ty::Stoi) {
            bail!();
        }
        if x.ft == FT::Assign || x.ft == FT::Rate && !self.replaceable(&self.rates[x.rate as usize]) {
            bail!();
        }
        self.mark_units()?;
        self.rates.push(f);
        let x = &mut self.vars[v as usize];
        if x.ty == Ty::Undef {
            x.ty = Ty::Form;
        }
        x.ft = FT::Rate;
        x.rate = self.rates.len() as u32 - 1;
        Ok(())
    }

    /// Reads a unit formula and gives its variable.
    fn unit_of(&mut self) -> R<u32> {
        let first = self.ntok;
        let f = self.formula()?;
        if f.kind == FK::Empty {
            bail!();
        }
        for i in f.v0..f.v1 {
            let v = self.fvars[i as usize];
            self.set_type(v, Ty::Unit)?;
        }
        let r = self.nodes[f.root as usize];
        if r.op == N_NAME && self.ntok - first == 1 {
            return Ok(self.syms[r.a as usize].var);
        }
        let mut u = match self.unit_from(f.root)? {
            Some(u) => u,
            None => bail!(),
        };
        u.auto = true;
        self.find_unit(u)
    }

    // ---- statements ----

    /// `$x`, `x`.
    fn variable(&mut self) -> R<u32> {
        let mut constant = false;
        while self.tk.k == b'$' {
            constant = true;
            self.next()?;
        }
        if self.tk.k != T_WORD {
            bail!();
        }
        let v = self.var(self.tk.v);
        self.next()?;
        if constant {
            if self.tk.k == b'.' {
                bail!();
            }
            self.set_const(v, Cn::Const)?;
        }
        Ok(v)
    }

    /// `x`, `x in c`. True if there was an `in`.
    fn var_maybe_in(&mut self) -> R<(u32, bool)> {
        let v = self.variable()?;
        if self.tk.k == T_KW && self.tk.v == K_IN {
            self.next()?;
            let c = self.variable()?;
            self.set_comp(v, c)?;
            return Ok((v, true));
        }
        Ok((v, false))
    }

    fn at_end(&self) -> bool {
        matches!(self.tk.k, b';' | b'\n' | T_EOF)
    }

    /// `= f`, `:= f`, `'= f`, `has u` after a variable, if there is one.
    fn setting(&mut self, v: u32) -> R<bool> {
        let assigns = self.tk.k == b':' && self.peek()?.k == b'=';
        match self.tk.k {
            b'=' => {
                self.next()?;
                let f = self.formula()?;
                self.set_formula(v, f)?;
            }
            b':' if assigns => {
                self.next()?;
                self.next()?;
                let f = self.formula()?;
                self.set_assignment(v, f)?;
            }
            b'\'' => {
                self.next()?;
                if self.tk.k != b'=' {
                    bail!();
                }
                self.next()?;
                let f = self.formula()?;
                self.set_rate(v, f)?;
            }
            T_KW if self.tk.v == K_HAS => {
                self.next()?;
                let u = self.unit_of()?;
                self.vars[v as usize].unit = u;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn statement(&mut self) -> R<()> {
        match self.tk.k {
            T_WORD | b'$' => self.about_variable(),
            b'-' => self.constraint(NONE),
            T_NUM => {
                if matches!(self.peek()?.k, b'<' | b'>' | T_LE | T_GE) {
                    return self.constraint(NONE);
                }
                self.reaction(NONE, NONE)
            }
            T_REV | T_IRR | T_INHIBITS | T_ACTIVATES => self.reaction(NONE, NONE),
            T_KW => match self.tk.v {
                K_SPECIES | K_COMPARTMENT | K_FORMULA | K_REACTION | K_VAR | K_CONST | K_SUBST => self.declaration(),
                K_UNIT => self.unit(),
                K_AT => self.event(NONE),
                K_CONSTRAINT => self.named_constraint(),
                K_MAXIMIZE | K_MINIMIZE => self.objective(NONE),
                K_GENE => self.gene_products(),
                _ => bail!(),
            },
            _ => bail!(),
        }
    }

    /// What `about_variable` does for a simple statement of `take_simple`.
    /// `first` is the first of its tokens, and the current one ends it.
    fn simple(&mut self, first: Tok, at: usize, what: What) -> R<()> {
        let v = self.var(first.v);
        let extra = self.ahead.part.extra;
        let moved = |off: u32| if off & EXTRA != 0 { off + extra } else { off };
        match what {
            What::Number(mut n) => {
                n.a = moved(n.a);
                let (root, v0) = (self.nodes.len() as u32, self.fvars.len() as u32);
                self.nodes.push(n);
                let val = Str { off: n.a, len: n.b };
                self.set_formula(v, Formula { root, kind: FK::Number, neg: n.neg, val, v0, v1: v0, ..EMPTY })
            }
            What::Sbo(n) => {
                self.vars[v as usize].sbo = n;
                Ok(())
            }
            What::Name => {
                let end = self.tk;
                self.tk = self.ahead.part.tokens[at + 2];
                self.tk.s.off = moved(self.tk.s.off);
                self.called(v)?;
                self.tk = end;
                Ok(())
            }
            What::Unit => {
                let u = self.ahead.part.tokens[at + 2].v;
                let u = self.var(self.ahead.part.syms[u as usize].0);
                self.fvars.push(u);
                self.set_type(u, Ty::Unit)?;
                self.vars[v as usize].unit = u;
                Ok(())
            }
            What::Texts(from, count) => {
                let q = self.ahead.part.tokens[at + 1].v;
                let q = self.qualifier(self.ahead.part.syms[q as usize].0);
                let ann = self.annotated(self.vars[v as usize].ann);
                self.vars[v as usize].ann = ann;
                let r0 = self.res.len() as u32;
                self.res.extend_from_slice(&self.ahead.part.texts[from as usize..][..count as usize]);
                self.qualified(ann as usize, q, r0, count)
            }
        }
    }

    /// `x is "..."`, with the text as the current token.
    fn called(&mut self, v: u32) -> R<()> {
        let id = self.syms[self.vars[v as usize].sym as usize].name;
        self.vars[v as usize].disp = self.display_name(self.tk.s, id, self.vars[v as usize].disp)?;
        Ok(())
    }

    fn about_variable(&mut self) -> R<()> {
        if self.tk.k == T_WORD {
            let (first, at) = (self.tk, self.ahead.at);
            if let Some(what) = self.take_simple() {
                return self.simple(first, at - 1, what);
            }
        }
        let old = self.vars.len();
        let plain = self.tk.k == T_WORD;
        let (v, placed) = self.var_maybe_in()?;
        if self.setting(v)? {
            return Ok(());
        }
        match self.tk.k {
            b':' => {
                self.next()?;
                if self.tk.k == T_KW {
                    return match self.tk.v {
                        K_AT => self.event(v),
                        K_MAXIMIZE | K_MINIMIZE => self.objective(v),
                        _ => bail!(),
                    };
                }
                self.reaction(v, NONE)
            }
            T_KW if self.tk.v == K_IS => {
                self.next()?;
                if self.tk.k != T_TEXT {
                    bail!();
                }
                self.called(v)?;
                self.next()
            }
            _ if placed => {
                if self.at_end() {
                    Ok(())
                } else {
                    bail!()
                }
            }
            b'.' => {
                self.next()?;
                if self.tk.k == T_WORD && self.b(self.tk.s).eq_ignore_ascii_case(b"kineticlaw") {
                    self.next()?;
                    if self.tk.k != b'.' || self.vars[v as usize].ty != Ty::Rxn {
                        bail!();
                    }
                    self.next()?;
                    if self.tk.k != T_WORD || !self.b(self.tk.s).eq_ignore_ascii_case(b"sboterm") {
                        bail!();
                    }
                    self.next()?;
                    let n = self.sbo_value()?;
                    let r = self.vars[v as usize].px;
                    if r == NONE {
                        bail!();
                    }
                    self.rxns[r as usize].sbo = n;
                    return Ok(());
                }
                let field = match self.tk.k {
                    T_KW if self.tk.v == K_FORMULA => Q_FORMULA,
                    T_WORD => self.qualifier(self.tk.v),
                    _ => bail!(),
                };
                self.next()?;
                match field {
                    Q_SBO => self.vars[v as usize].sbo = self.sbo_value()?,
                    Q_GPA => self.gene_association(v)?,
                    Q_SPECIES => {
                        self.set_type(v, Ty::Gene)?;
                        if self.tk.k != b'=' || !self.setting(v)? {
                            bail!();
                        }
                    }
                    Q_CHARGE => self.chemistry(v, true)?,
                    Q_FORMULA => self.chemistry(v, false)?,
                    _ => bail!(),
                }
                Ok(())
            }
            T_WORD => {
                let after = self.peek()?;
                if after.k == T_TEXT || after.k == b'.' {
                    let mut ann = self.vars[v as usize].ann;
                    self.annotation(&mut ann)?;
                    self.vars[v as usize].ann = ann;
                    return Ok(());
                }
                self.reaction(NONE, v)
            }
            b'+' | b'-' | T_REV | T_IRR | T_INHIBITS | T_ACTIVATES => self.reaction(NONE, v),
            // Without `constraint` there is no `==`, and a new variable comes
            // after those in the rest.
            k if plain && k != T_EQ && crate::fbc::compares(k) && self.vars.len() == old => self.constraint(v),
            _ => bail!(),
        }
    }

    /// `s` is the current token.
    fn display_name(&self, s: Str, id: Str, old: Str) -> R<Str> {
        let b = self.b(s);
        if b == self.b(id) {
            // Antimony ignores a name that repeats the id.
            return Ok(old);
        }
        if self.tk.v == 1 && b.iter().any(|c| *c < b' ') {
            bail!();
        }
        Ok(s)
    }

    fn sbo_value(&mut self) -> R<u32> {
        if self.tk.k != b'=' {
            bail!();
        }
        self.next()?;
        if self.tk.k != T_NUM {
            bail!();
        }
        let n = self.sbo_number(self.tk.s)?;
        self.next()?;
        Ok(n)
    }

    pub fn sbo_number(&self, s: Str) -> R<u32> {
        let b = self.b(s);
        if b.len() > 9 || !b.iter().all(u8::is_ascii_digit) {
            bail!();
        }
        let n = b.iter().fold(0, |n, c| n * 10 + (c - b'0') as u32);
        if n > 9_999_999 {
            bail!();
        }
        Ok(n)
    }

    fn declaration(&mut self) -> R<()> {
        let mut d = Decl { cn: Cn::Default, subst: false, ty: Ty::Undef };
        if self.tk.k == T_KW && matches!(self.tk.v, K_VAR | K_CONST) {
            d.cn = if self.tk.v == K_VAR { Cn::Var } else { Cn::Const };
            self.next()?;
        }
        if self.tk.k == T_KW && self.tk.v == K_SUBST {
            d.subst = true;
            d.ty = Ty::Spec;
            self.next()?;
            if d.cn != Cn::Default && !(self.tk.k == T_KW && self.tk.v == K_SPECIES) {
                bail!();
            }
        }
        if self.tk.k == T_KW {
            let ty = match self.tk.v {
                K_SPECIES => Ty::Spec,
                K_COMPARTMENT => Ty::Comp,
                K_FORMULA => Ty::Form,
                K_REACTION => Ty::Rxn,
                _ => bail!(),
            };
            if d.subst && ty != Ty::Spec || ty == Ty::Rxn && d.cn == Cn::Const {
                bail!();
            }
            d.ty = ty;
            self.next()?;
        }
        loop {
            let (v, _) = self.var_maybe_in()?;
            self.setting(v)?;
            if d.cn != Cn::Default {
                self.set_const(v, d.cn)?;
            }
            if d.ty == Ty::Spec {
                self.vars[v as usize].subst = d.subst;
            }
            self.set_type(v, d.ty)?;
            if self.tk.k != b',' {
                return Ok(());
            }
            self.next()?;
        }
    }

    fn unit(&mut self) -> R<()> {
        self.next()?;
        let v = self.variable()?;
        self.set_type(v, Ty::Unit)?;
        if self.tk.k != b'=' {
            return Ok(());
        }
        self.next()?;
        let f = self.formula()?;
        if f.kind == FK::Empty {
            bail!();
        }
        for i in f.v0..f.v1 {
            let u = self.fvars[i as usize];
            self.set_type(u, Ty::Unit)?;
        }
        let el = match self.unit_from(f.root)? {
            Some(u) => u.el,
            None => bail!(),
        };
        let def = self.unit_index(v);
        self.units[def].el = el;
        Ok(())
    }

    /// A reaction from its first reactant on. `first` is one already read.
    fn reaction(&mut self, name: u32, first: u32) -> R<()> {
        let p0 = self.parts.len() as u32;
        if !matches!(self.tk.k, T_REV | T_IRR | T_INHIBITS | T_ACTIVATES | b'-') || first != NONE {
            self.side(first)?;
        }
        let arrow = match self.tk.k {
            T_REV => Arrow::Reversible,
            T_IRR => Arrow::Irreversible,
            T_INHIBITS => Arrow::Inhibits,
            T_ACTIVATES => Arrow::Activates,
            b'-' => {
                self.next()?;
                if self.tk.k != b'(' {
                    bail!();
                }
                Arrow::Influences
            }
            _ => bail!(),
        };
        let acts = !matches!(arrow, Arrow::Reversible | Arrow::Irreversible);
        self.next()?;
        let left = self.parts.len() as u32;
        if self.tk.k != b';' {
            self.side(NONE)?;
        }
        let right = self.parts.len() as u32;
        if self.tk.k != b';' {
            bail!();
        }
        self.next()?;
        let kl = self.formula()?;
        if kl.units {
            // Antimony leaves these variables without a type.
            bail!();
        }
        let mut comp = NONE;
        if self.tk.k == T_KW && self.tk.v == K_IN {
            self.next()?;
            comp = self.variable()?;
        }
        if acts && (kl.kind != FK::Empty || comp != NONE || left == right) {
            bail!();
        }
        let v = if name == NONE { self.numbered(b"_J", 0) } else { name };
        for i in p0..left {
            if acts && self.parts[i as usize].sv != NONE {
                bail!();
            }
            self.set_type(self.parts[i as usize].sp, Ty::Spec)?;
        }
        let x = self.vars[v as usize];
        if x.px != NONE || x.val.kind != FK::Empty || x.ft != FT::Initial {
            bail!();
        }
        self.set_type(v, if acts { Ty::Int } else { Ty::Rxn })?;
        for i in left..right {
            if acts && (self.parts[i as usize].sv != NONE || matches!(self.vars[self.parts[i as usize].sp as usize].ty, Ty::Stoi | Ty::Comp | Ty::Evt | Ty::Unit)) {
                bail!();
            }
            self.set_type(self.parts[i as usize].sp, if acts { Ty::Form } else { Ty::Spec })?;
        }
        self.vars[v as usize].px = self.rxns.len() as u32;
        self.rxns.push(Rxn { var: v, arrow, sbo: 0, kl, p0, left, right, bounds: [NONE; 2], genes: NONE });
        if comp != NONE {
            self.set_comp(v, comp)?;
        }
        Ok(())
    }

    pub fn numbered(&mut self, prefix: &[u8], kind: usize) -> u32 {
        loop {
            let n = &mut self.next_number[kind];
            let mut name = prefix.to_vec();
            name.extend_from_slice(n.to_string().as_bytes());
            *n += 1;
            let s = self.intern_new(&name);
            if self.syms[s as usize].var == NONE {
                return self.var(s);
            }
        }
    }

    /// Reactants or products: `2 A + n B + C`.
    fn side(&mut self, mut first: u32) -> R<()> {
        loop {
            let mut num = Str { off: 0, len: 0 };
            let mut sv = NONE;
            let sp;
            if self.tk.k == T_NUM && first == NONE {
                num = self.number_text(self.tk.s)?.1;
                self.next()?;
                sp = self.variable()?;
            } else {
                let v = if first != NONE { first } else { self.variable()? };
                first = NONE;
                if matches!(self.tk.k, T_WORD | b'$') {
                    sv = v;
                    sp = self.variable()?;
                } else {
                    sp = v;
                }
            }
            if sv != NONE {
                if !matches!(self.vars[sv as usize].ty, Ty::Undef | Ty::Form | Ty::Stoi) {
                    bail!();
                }
                self.set_type(sv, Ty::Stoi)?;
            }
            self.parts.push(Part { sp, num, neg: false, sv });
            if self.tk.k != b'+' {
                return Ok(());
            }
            self.next()?;
        }
    }

    fn event(&mut self, name: u32) -> R<()> {
        self.next()?;
        let mut trig = self.formula()?;
        let mut delay = EMPTY;
        if self.tk.k == T_KW && self.tk.v == K_AFTER {
            self.next()?;
            delay = trig;
            if delay.kind == FK::Empty {
                bail!();
            }
            trig = self.formula()?;
        }
        if trig.kind == FK::Empty || trig.units || delay.units {
            bail!();
        }
        let v = if name == NONE { self.numbered(b"_E", 1) } else { name };
        let x = self.vars[v as usize];
        if x.px != NONE || x.val.kind != FK::Empty || x.ft != FT::Initial {
            bail!();
        }
        self.set_type(v, Ty::Evt)?;
        let mut e = Event { trig, delay, prio: EMPTY, from_trig: true, persist: true, init: true, a0: 0, a1: 0 };
        while self.tk.k == b',' {
            self.next()?;
            if self.tk.k != T_WORD {
                bail!();
            }
            let word = self.b(self.tk.s).to_ascii_lowercase();
            self.next()?;
            if self.tk.k != b'=' {
                bail!();
            }
            self.next()?;
            let first = self.ntok;
            let f = self.formula()?;
            let single = self.ntok - first == 1;
            if f.kind == FK::Empty || f.units {
                bail!();
            }
            if word == b"priority" {
                if e.prio.kind != FK::Empty {
                    bail!();
                }
                e.prio = f;
                continue;
            }
            let on = match self.nodes[f.root as usize].op {
                N_TRUE if single => true,
                N_FALSE if single => false,
                _ => bail!(),
            };
            match &word[..] {
                b"t0" => e.init = on,
                b"fromtrigger" => e.from_trig = on,
                b"persistent" => e.persist = on,
                _ => bail!(),
            }
        }
        if self.tk.k != b':' {
            bail!();
        }
        e.a0 = self.asgs.len() as u32;
        while self.tk.k == b':' {
            self.next()?;
            while self.tk.k == b'\n' {
                self.next()?;
            }
            loop {
                if matches!(self.tk.k, T_WORD | b'$') {
                    let t = self.variable()?;
                    if self.tk.k != b'=' {
                        bail!();
                    }
                    self.next()?;
                    let f = self.formula()?;
                    if f.kind == FK::Empty || f.units {
                        bail!();
                    }
                    if matches!(self.vars[t as usize].ty, Ty::Evt | Ty::Unit | Ty::Rxn | Ty::Int) {
                        bail!();
                    }
                    self.asgs.push((t, f));
                    self.set_type(t, Ty::Form)?;
                    if self.vars[t as usize].ty != Ty::Spec {
                        self.vars[t as usize].cn = Cn::Var;
                    }
                }
                if self.tk.k != b',' {
                    break;
                }
                self.next()?;
                if self.tk.k == b'\n' {
                    self.next()?;
                }
            }
        }
        e.a1 = self.asgs.len() as u32;
        self.vars[v as usize].px = self.events.len() as u32;
        self.events.push(e);
        Ok(())
    }

    // ---- annotations ----

    /// `model qual "..."`, `model creator1.email "..."`, `model.sboTerm = 1`.
    fn model_annotation(&mut self) -> R<()> {
        if self.tk.k == b'.' {
            self.next()?;
            if self.tk.k != T_WORD || !self.b(self.tk.s).eq_ignore_ascii_case(b"sboterm") {
                bail!();
            }
            self.next()?;
            self.sbo = self.sbo_value()?;
            return Ok(());
        }
        if self.tk.k != T_WORD {
            bail!();
        }
        let mut ann = self.ann;
        self.annotation(&mut ann)?;
        self.ann = ann;
        Ok(())
    }

    /// From the qualifier on.
    fn annotation(&mut self, ann: &mut u32) -> R<()> {
        let word = self.tk;
        self.next()?;
        *ann = self.annotated(*ann);
        let ann = *ann as usize;
        if self.tk.k == b'.' {
            self.next()?;
            if self.tk.k != T_WORD {
                bail!();
            }
            let field = self.tk.s;
            self.next()?;
            if self.tk.k != T_TEXT {
                bail!();
            }
            let s = self.tk.s;
            self.next()?;
            return self.creator(ann, word.s, field, s);
        }
        let q = self.qualifier(word.v);
        let r0 = self.res.len() as u32;
        loop {
            if self.tk.k != T_TEXT {
                bail!();
            }
            if self.tk.s.len > 0 {
                self.res.push(self.tk.s);
            }
            self.next()?;
            if self.tk.k != b',' {
                break;
            }
            self.next()?;
            if self.tk.k == b'\n' {
                self.next()?;
            }
        }
        self.qualified(ann, q, r0, self.res.len() as u32 - r0)
    }

    /// The annotation `ann`, or a new one if it is NONE.
    fn annotated(&mut self, ann: u32) -> u32 {
        if ann != NONE {
            return ann;
        }
        self.anns.push(Ann { model: (NONE, NONE), biol: (NONE, NONE), hist: NONE, part: 0, html: Str::default() });
        self.anns.len() as u32 - 1
    }

    /// Adds the last `rn` resources, those from `r0` on, with a qualifier.
    fn qualified(&mut self, ann: usize, q: u8, r0: u32, rn: u32) -> R<()> {
        match q {
            Q_NOTES => {
                for i in r0..r0 + rn {
                    self.notes.push((ann as u32, self.res[i as usize]));
                }
            }
            Q_CREATED | Q_MODIFIED => {
                if rn == 0 || (q == Q_CREATED && rn != 1) {
                    bail!();
                }
                let h = self.history(ann);
                for i in r0..r0 + rn {
                    let s = self.res[i as usize];
                    if !good_date(self.b(s)) {
                        bail!();
                    }
                    if q == Q_CREATED {
                        self.hists[h].created = s;
                    } else {
                        self.hists[h].modified.push(s);
                    }
                }
            }
            Q_NONE.. => bail!(),
            _ => {
                if rn == 0 {
                    return Ok(());
                }
                let id = self.cvs.len() as u32;
                self.cvs.push(Cv { qual: q, r0, rn, next: NONE });
                let a = &mut self.anns[ann];
                let list = if q >= Q_BIOL { &mut a.biol } else { &mut a.model };
                if list.0 == NONE {
                    list.0 = id;
                } else {
                    self.cvs[list.1 as usize].next = id;
                }
                list.1 = id;
            }
        }
        Ok(())
    }

    /// What a name says as a qualifier.
    fn qualifier(&mut self, sym: u32) -> u8 {
        let mut q = self.syms[sym as usize].qual;
        if q == 0xff {
            q = qualifier(self.sym_name(sym));
            self.syms[sym as usize].qual = q;
        }
        q
    }

    pub fn is_sbo(&mut self, sym: u32) -> bool {
        self.qualifier(sym) == Q_SBO
    }

    pub fn is_notes(&mut self, sym: u32) -> bool {
        self.qualifier(sym) == Q_NOTES
    }

    fn history(&mut self, ann: usize) -> usize {
        if self.anns[ann].hist == NONE {
            self.anns[ann].hist = self.hists.len() as u32;
            self.hists.push(Hist::default());
        }
        self.anns[ann].hist as usize
    }

    fn creator(&mut self, ann: usize, word: Str, field: Str, s: Str) -> R<()> {
        let w = self.b(word);
        if w.len() < 7 || &w[..7] != b"creator" || w.len() > 11 || !w[7..].iter().all(u8::is_ascii_digit) {
            bail!();
        }
        let n = if w.len() == 7 { 1 } else { w[7..].iter().fold(0, |n, c| n * 10 + (c - b'0') as usize) };
        let field = self.b(field).to_ascii_lowercase();
        if self.b(s).iter().any(|c| *c < b' ') {
            bail!();
        }
        let blank = self.keep(b" ");
        let h = self.history(ann);
        let have = self.hists[h].creators.len();
        if n == 0 || n > have + 1 {
            bail!();
        }
        if n == have + 1 {
            let none = Str::default();
            self.hists[h].creators.push(Creator { single: true, family: blank, given: blank, email: none, org: none });
        }
        let mut c = self.hists[h].creators[n - 1];
        // The placeholder name gives way to a given or family name.
        let named = c.single && self.b(c.family) != b" ";
        if s.len == 0 {
            bail!();
        }
        match &field[..] {
            b"name" if !c.single => bail!(),
            b"name" => {
                c.family = s;
                c.given = s;
                c.single = true;
            }
            // Who has a name of one kind gets no name of the other.
            b"givenname" | b"familyname" if named => bail!(),
            b"givenname" => {
                c.given = s;
                c.single = false;
            }
            // A family name that comes first gets lost.
            b"familyname" if self.b(c.given) == b" " => bail!(),
            b"familyname" => {
                c.family = s;
                c.single = false;
            }
            b"organization" | b"organisation" | b"org" => c.org = s,
            b"email" => c.email = s,
            _ => bail!(),
        }
        self.hists[h].creators[n - 1] = c;
        Ok(())
    }
}
