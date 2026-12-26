//! What happens once a model is complete: compartments of reactants, units of
//! species (`Module::Finalize`), and the rules of SBML whose violation makes
//! Antimony reject a model. Warnings are left to the C++ implementation.

use crate::bail;
use crate::lex::*;
use crate::model::*;
use crate::split;
use crate::units::{fixed_name, is_builtin, is_kind, like_kind, MODEL_UNITS};

/// The volume of a species that is in no compartment.
const NOWHERE: u32 = NONE - 1;

impl Model {
    pub fn finish(&mut self) -> R<()> {
        if self.unit_clash {
            bail!();
        }
        for x in &self.vars {
            if x.px == NONE && matches!(x.ty, Ty::Rxn | Ty::Int | Ty::Evt) {
                bail!();
            }
        }
        for c in self.hists.iter().flat_map(|h| &h.creators) {
            // Without a whole name only part of a creator is written.
            if self.b(c.family) == b" " || self.b(c.given) == b" " {
                bail!();
            }
        }
        self.place_reactants()?;
        let units = self.vars.iter().any(|x| x.ty == Ty::Unit);
        if units {
            self.substance_units()?;
        }
        for (v, x) in self.vars.iter().enumerate() {
            self.by_type[x.ty as usize].push(v as u32);
        }
        self.order()?;
        if units {
            self.unit_names()?;
        }
        self.check_formulas()?;
        self.check_reactions()?;
        self.check_events()?;
        self.finish_fbc()?;
        self.need_default = self.explicit_default == NONE
            && self.by_type[Ty::Spec as usize].iter().any(|v| self.place(*v) == NONE);
        self.declared_modifiers();
        self.write_notes()
    }

    /// The compartment a variable is in, or NONE.
    #[inline(always)]
    pub fn place(&self, v: u32) -> u32 {
        let x = &self.vars[v as usize];
        if x.comp != NONE {
            x.comp
        } else {
            x.sup
        }
    }

    /// Reactants without a compartment take the one of the last reaction.
    fn place_reactants(&mut self) -> R<()> {
        for v in 0..self.vars.len() {
            let x = self.vars[v];
            if !matches!(x.ty, Ty::Rxn | Ty::Int) || x.comp == NONE {
                continue;
            }
            if x.ty == Ty::Int {
                bail!();
            }
            let r = self.rxns[x.px as usize];
            for p in r.p0..r.right {
                let s = self.parts[p as usize].sp as usize;
                if self.vars[s].comp != NONE {
                    continue;
                }
                self.vars[s].sup = x.comp;
            }
        }
        Ok(())
    }

    fn declared_modifiers(&mut self) {
        for v in &self.by_type[Ty::Int as usize] {
            let r = &self.rxns[self.vars[*v as usize].px as usize];
            let target = &self.vars[self.parts[r.left as usize].sp as usize];
            if target.ty != Ty::Rxn {
                continue;
            }
            let sbo = match r.arrow {
                Arrow::Activates => 459,
                Arrow::Inhibits => 20,
                _ => 19,
            };
            for p in &self.parts[r.p0 as usize..r.left as usize] {
                self.modifiers.push(Modifier { rxn: target.px, sp: p.sp, by: *v, sbo });
            }
        }
        self.modifiers.sort_by_key(|m| m.rxn);
    }

    /// Finds or makes the unit of each species times that of its volume.
    pub fn species_units(&mut self) -> R<()> {
        let mut known: Vec<(u32, u32, u32)> = Vec::new();
        let mut v = 0;
        while v < self.vars.len() {
            let x = self.vars[v];
            if x.ty == Ty::Spec && x.unit != NONE {
                let c = self.place(v as u32);
                let by = if c == NONE { NOWHERE } else { self.vars[c as usize].unit };
                if !known.iter().any(|k| k.0 == x.unit && k.1 == by) {
                    let r = self.product(x.unit, by, NOWHERE)?;
                    known.push((x.unit, by, r));
                }
            }
            v += 1;
        }
        Ok(())
    }

    fn substance_units(&mut self) -> R<()> {
        self.species_units()?;
        // The export does it again, now with a unit for every volume.
        let before = self.vars.len();
        let mut known: Vec<(u32, u32, u32)> = Vec::new();
        for v in 0..before {
            let x = self.vars[v];
            if x.ty != Ty::Spec {
                continue;
            }
            let mut unit = NONE;
            if x.unit != NONE {
                let c = self.place(v as u32);
                let by = if x.subst {
                    NONE
                } else if c == NONE {
                    NOWHERE
                } else if self.vars[c as usize].unit != NONE {
                    self.vars[c as usize].unit
                } else {
                    let s = self.intern_new(b"volume");
                    if self.syms[s as usize].var == NONE {
                        // The default volume is a litre as well.
                        NOWHERE
                    } else if self.vars[self.syms[s as usize].var as usize].ty == Ty::Unit {
                        self.syms[s as usize].var
                    } else {
                        bail!();
                    }
                };
                unit = match known.iter().find(|k| k.0 == x.unit && k.1 == by) {
                    Some(k) => k.2,
                    None => {
                        let r = self.product(x.unit, by, NOWHERE)?;
                        known.push((x.unit, by, r));
                        r
                    }
                };
                if unit as usize >= before && !is_builtin(self.var_name(unit)) {
                    bail!();
                }
            }
            self.subst_units.push(unit);
        }
        self.vars.truncate(before);
        Ok(())
    }

    fn product(&mut self, unit: u32, by: u32, nowhere: u32) -> R<u32> {
        let i = self.unit_index(unit);
        let mut u = self.units[i].clone();
        if by == nowhere {
            let kind = self.intern_new(b"litre");
            let litre = UnitDef {
                name: b"litre".to_vec(),
                auto: false,
                el: vec![Elem { kind, exp: 1.0, mult: 1.0, scale: 0 }],
            };
            u = self.joined(u, &litre);
        } else if by != NONE {
            let i = self.unit_index(by);
            let o = self.units[i].clone();
            u = self.joined(u, &o);
        }
        self.find_unit(u)
    }

    fn joined(&self, mut u: UnitDef, o: &UnitDef) -> UnitDef {
        u.name.push(b'_');
        u.name.extend_from_slice(&o.name);
        u.auto = true;
        u.el.extend_from_slice(&o.el);
        u.reduce();
        u
    }

    /// Rejects loops, and finds out what is constant on the way.
    pub fn order(&mut self) -> R<()> {
        let mut stack: Vec<(u32, u32)> = Vec::new();
        for start in 0..self.vars.len() as u32 {
            if self.vars[start as usize].mark != 0 {
                continue;
            }
            stack.push((start, 0));
            while let Some((v, i)) = stack.pop() {
                let x = self.vars[v as usize];
                if i == 0 {
                    self.vars[v as usize].mark = 1;
                }
                let f = if x.ty == Ty::Rxn { self.rxns[x.px as usize].kl } else { x.val };
                let n = f.v1 - f.v0;
                let next = if i < n {
                    self.fvars[(f.v0 + i) as usize]
                } else if i == n && x.ty != Ty::Rxn {
                    match self.place(v) {
                        NONE if x.ty == Ty::Spec => self.explicit_default,
                        c => c,
                    }
                } else {
                    NONE
                };
                if i <= n {
                    if next != NONE {
                        match self.vars[next as usize].mark {
                            0 => {
                                stack.push((v, i + 1));
                                stack.push((next, 0));
                                continue;
                            }
                            1 => bail!(),
                            _ => {}
                        }
                    }
                    stack.push((v, i + 1));
                    continue;
                }
                let c = match x.ty {
                    Ty::Undef => x.cn != Cn::Var,
                    Ty::Spec => x.cn == Cn::Const,
                    Ty::Rxn | Ty::Int | Ty::Evt | Ty::Gene | Ty::Con => false,
                    Ty::Unit => true,
                    _ => match x.cn {
                        Cn::Const => true,
                        Cn::Var => false,
                        Cn::Default => {
                            x.ft == FT::Initial
                                && self.fvars[f.v0 as usize..f.v1 as usize]
                                    .iter()
                                    .all(|w| self.vars[*w as usize].is_const)
                        }
                    },
                };
                self.vars[v as usize].is_const = c;
                self.vars[v as usize].mark = 2;
            }
        }
        Ok(())
    }

    /// A name in a formula must be something with a value.
    fn check_formula(&self, f: &Formula) -> R<()> {
        for v in &self.fvars[f.v0 as usize..f.v1 as usize] {
            match self.vars[*v as usize].ty {
                Ty::Evt | Ty::Int | Ty::Gene | Ty::Con => bail!(),
                Ty::Unit if !f.units => bail!(),
                _ => {}
            }
        }
        if f.units {
            self.check_names(f.root)?;
        }
        Ok(())
    }

    fn check_names(&self, n: u32) -> R<()> {
        let d = self.nodes[n as usize];
        match d.op {
            N_NAME => {
                let v = self.syms[d.a as usize].var;
                if self.vars[v as usize].ty == Ty::Unit {
                    bail!();
                }
            }
            N_UNITS => self.known_unit(self.sym_name(d.b))?,
            _ if d.n > 0 => {
                let mut c = d.a;
                if d.op == N_UFUNC {
                    c = self.nodes[c as usize].next;
                }
                let kids = d.n;
                for _ in 0..kids {
                    if c == NONE {
                        break;
                    }
                    self.check_names(c)?;
                    if c == d.b {
                        break;
                    }
                    c = self.nodes[c as usize].next;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn check_formulas(&self) -> R<()> {
        for x in &self.vars {
            if x.ty != Ty::Unit {
                self.check_formula(&x.val)?;
            }
            if x.rate != NONE && x.ft == FT::Rate {
                self.check_formula(&self.rates[x.rate as usize])?;
            }
        }
        Ok(())
    }

    fn check_reactions(&self) -> R<()> {
        for r in &self.rxns {
            self.check_formula(&r.kl)?;
            if r.sbo != 0 && r.kl.kind == FK::Empty {
                bail!();
            }
        }
        // A second use of a named stoichiometry needs an id of its own.
        if !self.by_type[Ty::Stoi as usize].is_empty() {
            let named: Vec<u32> = self.parts.iter().map(|p| p.sv).filter(|v| *v != NONE).collect();
            if named.iter().enumerate().any(|(i, v)| named[..i].contains(v)) {
                bail!();
            }
        }
        // A species cannot be changed by a rule and by a reaction.
        let ruled = |v: u32| {
            let x = &self.vars[v as usize];
            x.ft != FT::Initial && !x.is_const
        };
        if self.by_type[Ty::Spec as usize].iter().any(|v| ruled(*v)) && self.parts.iter().any(|p| ruled(p.sp)) {
            bail!();
        }
        Ok(())
    }

    fn check_events(&self) -> R<()> {
        for e in &self.events {
            self.check_formula(&e.trig)?;
            self.check_formula(&e.delay)?;
            self.check_formula(&e.prio)?;
            let list = &self.asgs[e.a0 as usize..e.a1 as usize];
            for (i, (v, f)) in list.iter().enumerate() {
                self.check_formula(f)?;
                let x = &self.vars[*v as usize];
                if x.ft == FT::Assign || (x.ty != Ty::Spec && x.is_const) || list[..i].iter().any(|a| a.0 == *v) {
                    bail!();
                }
                if !matches!(x.ty, Ty::Spec | Ty::Comp | Ty::Form | Ty::Stoi) {
                    bail!();
                }
            }
        }
        Ok(())
    }

    fn model_unit(&self, v: u32) -> bool {
        MODEL_UNITS.contains(&self.var_name(v))
    }

    /// What each unit variable is called in the output, and which are written.
    fn unit_names(&mut self) -> R<()> {
        let list = self.by_type[Ty::Unit as usize].clone();
        let mut canon = Vec::with_capacity(list.len());
        for v in &list {
            canon.push(self.canonical_unit(*v, &mut vec![*v])?);
        }
        for (i, v) in list.iter().enumerate() {
            if !self.model_unit(*v) {
                continue;
            }
            let kind = canon[i].sole();
            if let Some(k) = kind {
                self.redirects.push((*v, k));
                continue;
            }
            for (j, w) in list.iter().enumerate() {
                if i != j && !self.model_unit(*w) && canon[i].same_elements(&canon[j]) {
                    let s = self.vars[*w as usize].sym;
                    if fixed_name(self.sym_name(s)) != self.sym_name(s) {
                        bail!();
                    }
                    self.redirects.push((*v, s));
                    break;
                }
            }
        }
        for (i, v) in list.iter().enumerate() {
            let name = self.var_name(*v);
            let plain = canon[i].sole().is_some_and(|k| self.sym_name(k) == canon[i].name);
            let written = !is_builtin(name) && !plain && !self.redirects.iter().any(|r| r.0 == *v);
            if written && (like_kind(name) || fixed_name(name) != name) {
                bail!();
            }
            // `mark` 3: has a definition of its own.
            self.vars[*v as usize].mark = if written { 3 } else { 2 };
            self.canon.push(if written { Some(canon[i].clone()) } else { None });
        }
        let mut known = Vec::new();
        for x in &self.vars {
            if x.unit != NONE && !known.contains(&x.unit) {
                self.known_unit(self.unit_name(x.unit))?;
                known.push(x.unit);
            }
        }
        for u in &self.subst_units {
            if *u != NONE {
                self.known_unit(self.unit_name(*u))?;
            }
        }
        Ok(())
    }

    fn known_unit(&self, name: &[u8]) -> R<()> {
        if is_kind(name) {
            return Ok(());
        }
        for v in &self.by_type[Ty::Unit as usize] {
            if self.vars[*v as usize].mark == 3 && self.var_name(*v) == name {
                return Ok(());
            }
        }
        bail!()
    }

    pub fn unit_name(&self, v: u32) -> &[u8] {
        match self.redirects.iter().find(|r| r.0 == v) {
            Some(r) => self.sym_name(r.1),
            None => self.var_name(v),
        }
    }

    fn write_notes(&mut self) -> R<()> {
        if self.notes.is_empty() {
            return Ok(());
        }
        let mut notes = std::mem::take(&mut self.notes);
        notes.sort_by_key(|n| n.0);
        let mut groups: Vec<_> = notes.chunk_by(|a, b| a.0 == b.0).collect();
        groups.retain(|group| {
            let [(ann, s)] = group else { return true };
            let early = self.early_notes.binary_search_by_key(&s.off, |n| n.0.off);
            let (Ok(i), true) = (early, *ann != self.ann) else { return true };
            let (text, part, html) = self.early_notes[i];
            if text.len != s.len {
                return true;
            }
            (self.anns[*ann as usize].part, self.anns[*ann as usize].html) = (part, html);
            false
        });
        let write = |groups: &[&[(u32, Str)]]| {
            let (mut html, mut ends) = (Vec::with_capacity(groups.len() * 160), Vec::with_capacity(groups.len()));
            for group in groups {
                let pieces: Vec<&[u8]> = group.iter().map(|n| self.b(n.1)).collect();
                let depth = if group[0].0 == self.ann { 2 } else { 4 };
                crate::notes::write(&pieces, depth, &mut html)?;
                ends.push(html.len());
            }
            Ok((html, ends))
        };
        let written = match split::ranges(self.n, groups.len()) {
            None => vec![write(&groups)],
            Some(parts) => split::each(self.n, parts.len(), |i| write(&groups[parts[i].clone()])),
        };
        let mut groups = groups.iter();
        for part in written {
            let (html, ends) = part?;
            let mut from = 0;
            for to in ends {
                let ann = groups.next().unwrap()[0].0 as usize;
                self.anns[ann].part = self.written.len() as u32;
                self.anns[ann].html = Str { off: from as u32, len: (to - from) as u32 };
                from = to;
            }
            self.written.push(html);
        }
        self.notes = notes;
        Ok(())
    }
}
