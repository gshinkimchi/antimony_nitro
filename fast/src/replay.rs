//! From the records of an SBML model to an Antimony model.
//!
//! The order in which things are first mentioned decides the order of the
//! output, so this goes through the records exactly as `Module::LoadSBML`
//! goes through libSBML's model.

use crate::bail;
use crate::lex::*;
use crate::model::*;
use crate::sbml::*;

const VAR: Var = Var {
    sym: 0,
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
    disp: Str { off: 0, len: 0 },
    ann: NONE,
    px: NONE,
    rate: NONE,
    val: EMPTY,
};

impl Model {
    pub fn replay(&mut self) -> R<()> {
        // These are gone now.
        if !self.sb.lambdas.is_empty() {
            for s in &mut self.syms {
                if s.qual == D_FUNC {
                    s.var = NONE;
                }
            }
        }
        self.fix_names()?;
        self.check_made_metaids()?;
        let o = self.sb.model.unwrap();
        self.disp = o.name;
        if self.b(self.disp).contains(&b'"') {
            bail!();
        }
        self.sbo = o.sbo;
        self.replay_units()?;
        let default = self.replay_compartments()?;
        self.replay_species(default)?;
        self.replay_events()?;
        for i in 0..self.sb.params.len() {
            let q = self.sb.params[i];
            let v = self.quantity_var(&q, false)?;
            self.vars[v as usize].cn = if q.constant { Cn::Const } else { Cn::Var };
            self.ruled(v, q.o.id)?;
        }
        self.replay_reactions(default)?;
        self.reorder_reactions();
        self.replay_fbc()?;
        if self.vars.iter().any(|x| x.ty == Ty::Unit) {
            self.species_units()?;
        }
        self.order()?;
        self.claims();
        self.sb.info_of.resize(self.vars.len(), NONE);
        Ok(())
    }

    /// Takes over what Antimony keeps of any element.
    fn describe(&mut self, v: u32, o: &Obj, terms: bool) {
        let same = self.var_name(v) == self.b(o.name);
        let x = &mut self.vars[v as usize];
        x.sbo = o.sbo;
        if !same {
            x.disp = o.name;
        }
        if o.info != NONE {
            if !terms {
                let i = &mut self.sb.infos[o.info as usize];
                i.t1 = i.t0;
            }
            self.sb.info_of.resize(self.vars.len(), NONE);
            self.sb.info_of[v as usize] = o.info;
        }
    }

    /// A variable that shares the symbol of another one.
    fn extra_var(&mut self, sym: u32, ty: Ty) -> u32 {
        self.vars.push(Var { sym, ty, ..VAR });
        self.vars.len() as u32 - 1
    }

    fn constant_formula(&self, n: Num) -> Formula {
        if n.set {
            Formula { kind: FK::Number, neg: n.neg, val: n.s, ..EMPTY }
        } else {
            EMPTY
        }
    }

    /// The formula at `root`, whose variables are made on first mention.
    fn formula_of(&mut self, root: u32, genes: bool) -> R<Formula> {
        let v0 = self.fvars.len() as u32;
        self.mention(root, genes)?;
        Ok(Formula { root, kind: FK::General, v0, v1: self.fvars.len() as u32, ..EMPTY })
    }

    fn mention(&mut self, n: u32, genes: bool) -> R<()> {
        let d = self.nodes[n as usize];
        if d.op == N_NAME {
            let s = &self.syms[d.a as usize];
            if (s.qual == D_GENE) != genes {
                bail!();
            }
            let v = self.var(d.a);
            // The default compartment of the model, which has no variable.
            if s_is_default(self, d.a) {
                bail!();
            }
            self.fvars.push(v);
            return Ok(());
        }
        let mut c = d.a;
        for _ in 0..d.n {
            self.mention(c, genes)?;
            c = self.nodes[c as usize].next;
        }
        Ok(())
    }

    /// `TranslateRulesAndAssignmentsTo`
    fn ruled(&mut self, v: u32, sym: u32) -> R<()> {
        let [init, rule] = match self.sb.ruled.get(sym as usize) {
            Some(r) => *r,
            None => return Ok(()),
        };
        if init != NONE {
            let f = self.formula_of(self.sb.inits[init as usize].root, false)?;
            self.vars[v as usize].val = f;
        }
        if rule != NONE {
            let r = self.sb.rules[rule as usize];
            let f = self.formula_of(r.root, false)?;
            self.rates.push(f);
            let x = &mut self.vars[v as usize];
            if x.ty != Ty::Spec {
                x.cn = Cn::Var;
            }
            if r.rate {
                x.ft = FT::Rate;
                x.rate = self.rates.len() as u32 - 1;
            } else {
                x.ft = FT::Assign;
                x.val = f;
            }
        }
        Ok(())
    }

    fn set_unit(&mut self, v: u32, unit: u32) -> R<()> {
        if unit != NONE {
            let u = self.var(unit);
            self.set_type(u, Ty::Unit)?;
            self.vars[v as usize].unit = u;
        }
        Ok(())
    }

    fn quantity_var(&mut self, q: &Quantity, local: bool) -> R<u32> {
        let v = self.var(q.o.id);
        self.describe(v, &q.o, !local);
        if local {
            self.vars[v as usize].disp = Str::default();
        }
        self.vars[v as usize].val = self.constant_formula(q.size);
        self.set_unit(v, q.units)?;
        Ok(v)
    }

    fn define_unit(&mut self, v: u32, el: &[Elem]) -> R<()> {
        self.set_type(v, Ty::Unit)?;
        let i = self.unit_index(v);
        self.units[i].auto = false;
        self.units[i].el = el.to_vec();
        for e in el {
            let k = self.var(e.kind);
            self.set_type(k, Ty::Unit)?;
        }
        Ok(())
    }

    fn replay_units(&mut self) -> R<()> {
        for i in 0..self.sb.units.len() {
            let (o, from, to) = self.sb.units[i];
            let v = self.var(o.id);
            self.describe(v, &o, false);
            let el = self.sb.elems[from as usize..to as usize].to_vec();
            self.define_unit(v, &el)?;
        }
        const WHOLE: [&[u8]; 6] = [b"length", b"area", b"volume", b"substance", b"extent", b"time_unit"];
        for (i, name) in WHOLE.iter().enumerate() {
            let kind = self.sb.whole[i];
            if kind != NONE && self.sym_name(kind) != *name {
                // `time` is the same unit as `time_unit`.
                let s = match self.sb.units.iter().find(|u| self.sym_name(u.0.id) == *name) {
                    Some(u) => u.0.id,
                    None => self.intern_new(name),
                };
                let v = self.var(s);
                self.define_unit(v, &[Elem { kind, exp: 1.0, mult: 1.0, scale: 0 }])?;
            }
        }
        Ok(())
    }

    /// Gives the symbol of the compartment that Antimony does not mention.
    fn replay_compartments(&mut self) -> R<u32> {
        let mut default = NONE;
        for i in 0..self.sb.comps.len() {
            let q = self.sb.comps[i];
            if q.o.sbo == 410 && q.constant && q.size.set && !q.size.neg && self.b(q.size.s) == b"1" {
                if default != NONE || self.sb.ruled.get(q.o.id as usize).is_some_and(|r| *r != [NONE; 2]) {
                    bail!();
                }
                default = q.o.id;
                self.syms[default as usize].qual = D_DEFAULT;
                continue;
            }
            if self.sym_name(q.o.id) == b"default_compartment" {
                bail!();
            }
            let v = self.quantity_var(&q, false)?;
            self.set_type(v, Ty::Comp)?;
            self.vars[v as usize].cn = if q.constant { Cn::Const } else { Cn::Var };
            self.ruled(v, q.o.id)?;
        }
        Ok(default)
    }

    fn replay_species(&mut self, default: u32) -> R<()> {
        for i in 0..self.sb.species.len() {
            let s = self.sb.species[i];
            let v = self.var(s.o.id);
            self.set_type(v, Ty::Spec)?;
            self.describe(v, &s.o, true);
            let comp = if s.comp == default { NONE } else { self.var(s.comp) };
            let (n, over) = if s.amount.set { (s.amount, !s.subst) } else { (s.conc, s.subst) };
            let mut f = self.constant_formula(n);
            if n.set && over && comp != NONE && self.b(n.s) != b"0" {
                f.kind = if s.amount.set { FK::Over } else { FK::Times };
                f.over = comp;
                f.v0 = self.fvars.len() as u32;
                self.fvars.push(comp);
                f.v1 = f.v0 + 1;
            }
            let x = &mut self.vars[v as usize];
            x.subst = s.subst;
            x.val = f;
            if s.constant || s.boundary {
                x.cn = Cn::Const;
            }
            x.comp = comp;
            if s.units != NONE {
                self.species_unit(v, &s, comp)?;
            }
            self.ruled(v, s.o.id)?;
            if s.charge.set {
                let c = self.extra_var(s.o.id, Ty::Charge);
                self.vars[c as usize].val = self.constant_formula(s.charge);
            }
            if s.formula.len > 0 {
                let c = self.extra_var(s.o.id, Ty::Chemical);
                self.vars[c as usize].disp = s.formula;
            }
        }
        Ok(())
    }

    /// Antimony wants the units of a concentration, SBML has those of an amount.
    fn species_unit(&mut self, v: u32, s: &Species, comp: u32) -> R<()> {
        let u = self.var(s.units);
        self.set_type(u, Ty::Unit)?;
        let i = self.unit_index(u);
        let mut ud = self.units[i].clone();
        if !s.subst {
            let volume = self.intern_new(b"volume");
            let by = if comp == NONE {
                self.var(volume)
            } else if self.vars[comp as usize].unit != NONE {
                self.vars[comp as usize].unit
            } else {
                self.syms[volume as usize].var
            };
            let by = if by == NONE {
                let kind = self.intern_new(b"litre");
                UnitDef { name: b"volume".to_vec(), auto: false, el: vec![Elem { kind, exp: 1.0, mult: 1.0, scale: 0 }] }
            } else {
                if self.vars[by as usize].ty != Ty::Unit {
                    bail!();
                }
                let i = self.unit_index(by);
                self.units[i].clone()
            };
            ud.per(&by);
            ud.reduce();
        }
        self.vars[v as usize].unit = self.find_unit(ud)?;
        Ok(())
    }

    fn replay_events(&mut self) -> R<()> {
        for i in 0..self.sb.events.len() {
            let e = self.sb.events[i];
            let v = self.var(e.o.id);
            self.set_type(v, Ty::Evt)?;
            self.describe(v, &e.o, false);
            let trig = self.formula_of(e.trig, false)?;
            let delay = if e.delay == NONE { EMPTY } else { self.formula_of(e.delay, false)? };
            let prio = if e.prio == NONE { EMPTY } else { self.formula_of(e.prio, false)? };
            let a0 = self.asgs.len() as u32;
            for a in e.a0..e.a1 {
                let a = self.sb.asgs[a as usize];
                let t = self.var(a.sym);
                if s_is_default(self, a.sym) {
                    bail!();
                }
                let f = self.formula_of(a.root, false)?;
                self.asgs.push((t, f));
            }
            self.vars[v as usize].px = self.events.len() as u32;
            self.events.push(Event {
                trig,
                delay,
                prio,
                from_trig: e.from_trig,
                persist: e.persist,
                init: e.init,
                a0,
                a1: self.asgs.len() as u32,
            });
        }
        Ok(())
    }

    fn replay_reactions(&mut self, default: u32) -> R<()> {
        let mut made = 0;
        for i in 0..self.sb.reactions.len() {
            let r = self.sb.reactions[i];
            let v = self.var(r.o.id);
            self.set_type(v, Ty::Rxn)?;
            self.describe(v, &r.o, true);
            if r.gpa != NONE {
                let (o, root) = self.sb.gpas[r.gpa as usize];
                let g = self.extra_var(r.o.id, Ty::Genes);
                self.describe(g, &o, true);
                self.vars[g as usize].val = self.formula_of(root, true)?;
            }
            let mut kl = EMPTY;
            if r.kl != NONE {
                for l in r.l0..r.l1 {
                    let q = self.sb.locals[l as usize];
                    if !q.constant {
                        bail!();
                    }
                    self.quantity_var(&q, true)?;
                }
                kl = self.formula_of(r.kl, false)?;
            }
            for m in r.m0..r.m1 {
                let m = self.sb.mods[m as usize];
                if r.kl != NONE && m.o.sbo == 0 {
                    continue;
                }
                let arrow = match m.o.sbo {
                    20 | 206 | 207 | 597 | 638 | 639 | 640 => Arrow::Inhibits,
                    459 | 13 | 21 | 460 | 461 | 462 | 533..=535 | 636 | 637 | 671 => Arrow::Activates,
                    _ => Arrow::Influences,
                };
                let name = self.keep(format!("_I{made}").as_bytes());
                made += 1;
                // No id looks like this, so it need not be looked up.
                self.syms.push(Sym { name, hash: 0, kind: T_WORD, arg: 0, qual: D_OTHER, var: NONE });
                let t = self.extra_var(self.syms.len() as u32 - 1, Ty::Int);
                self.vars[t as usize].px = self.sb.inters.len() as u32;
                let sp = self.syms[m.sp as usize].var;
                self.sb.inters.push((sp, v, arrow));
            }
            if r.comp != NONE && r.comp != default {
                let c = self.syms[r.comp as usize].var;
                for x in r.r0..r.r2 {
                    let s = self.syms[self.sb.refs[x as usize].sp as usize].var;
                    if self.vars[s as usize].comp == NONE {
                        bail!();
                    }
                }
                self.vars[v as usize].comp = c;
            }
            self.vars[v as usize].px = i as u32;
            self.rxns.push(Rxn {
                var: v,
                arrow: if r.reversible { Arrow::Reversible } else { Arrow::Irreversible },
                sbo: r.klo.sbo,
                kl,
                p0: r.r0,
                left: r.r1,
                right: r.r2,
                bounds: r.bounds,
                genes: NONE,
            });
        }
        Ok(())
    }

    /// Antimony writes reactions in the order of their variables. A formula
    /// further up may have mentioned some of them already.
    fn reorder_reactions(&mut self) {
        if self.rxns.is_sorted_by_key(|r| r.var) {
            return;
        }
        let mut order: Vec<usize> = (0..self.rxns.len()).collect();
        order.sort_by_key(|i| self.rxns[*i].var);
        self.rxns = order.iter().map(|i| self.rxns[*i]).collect();
        self.sb.reactions = order.iter().map(|i| self.sb.reactions[*i]).collect();
        for (i, r) in self.rxns.iter().enumerate() {
            self.vars[r.var as usize].px = i as u32;
        }
    }

    fn replay_fbc(&mut self) -> R<()> {
        for i in 0..self.sb.reactions.len() {
            let r = &self.sb.reactions[i];
            if r.bounds[0] != NONE {
                let v = self.extra_var(r.o.id, Ty::Con);
                self.vars[v as usize].px = i as u32;
            }
        }
        for i in 0..self.sb.products.len() {
            let p = self.sb.products[i];
            let v = self.var(p.o.id);
            self.set_type(v, Ty::Gene)?;
            let shown = Obj { name: p.label, ..p.o };
            self.describe(v, &shown, true);
            if p.sp != NONE {
                let sp = self.var(p.sp);
                let v0 = self.fvars.len() as u32;
                self.fvars.push(sp);
                let root = self.push(N_NAME, false, 0, p.sp, 0);
                self.vars[v as usize].val = Formula { root, kind: FK::General, v0, v1: v0 + 1, ..EMPTY };
            }
        }
        Ok(())
    }

    /// Finds the interactions that Antimony warns about.
    fn claims(&mut self) {
        let mut known: Vec<(u32, u32)> = Vec::new();
        for (sp, rxn, _) in &self.sb.inters {
            let r = &self.rxns[self.vars[*rxn as usize].px as usize];
            if r.kl.kind == FK::Empty || known.contains(&(*sp, *rxn)) {
                continue;
            }
            let sym = self.vars[*sp as usize].sym;
            let taken = self.sb.refs[r.p0 as usize..r.right as usize].iter().any(|p| p.sp == sym);
            if !taken && self.fvars[r.kl.v0 as usize..r.kl.v1 as usize].contains(sp) {
                continue;
            }
            if known.last().is_some_and(|k| k.1 != *rxn) {
                known.clear();
            }
            known.push((*sp, *rxn));
            self.sb.claims.push((*sp, *rxn));
        }
    }
}

fn s_is_default(m: &Model, sym: u32) -> bool {
    m.syms[sym as usize].qual == D_DEFAULT
}
