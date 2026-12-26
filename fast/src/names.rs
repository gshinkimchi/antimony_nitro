//! What the ids of an SBML file stand for, and what Antimony calls them.
//!
//! Antimony renames everything whose id means something in its language. All
//! rules for that are here: `declare` gives an id its meaning while the file
//! is read, and `fix_names` gives out the new names once all are known.

use crate::bail;
use crate::lex::*;
use crate::model::*;
use crate::sbml::Obj;
use crate::units::{fixed_name, like_kind, MODEL_UNITS};

/// What an id stands for, kept in `Sym::qual`. 0xff is a name without one.
pub const D_NONE: u8 = 0xff;
pub const D_FUNC: u8 = 1;
/// Only while a function is copied into a formula.
pub const D_BVAR: u8 = 2;
pub const D_COMP: u8 = 3;
pub const D_SPEC: u8 = 4;
pub const D_PARAM: u8 = 5;
pub const D_RXN: u8 = 6;
/// A species reference.
pub const D_REF: u8 = 7;
pub const D_LOCAL: u8 = 8;
/// Something else that is not in formulas: genes, objectives, groups.
pub const D_OTHER: u8 = 9;
pub const D_UNIT: u8 = 10;
pub const D_GENE: u8 = 11;
/// The compartment that Antimony does not mention.
pub const D_DEFAULT: u8 = 12;
pub const D_EVENT: u8 = 13;

impl Model {
    /// Gives the id `s` its meaning. Antimony renames what it has a word for.
    pub fn declare(&mut self, s: u32, what: u8) -> R<()> {
        let x = &mut self.syms[s as usize];
        if x.qual != D_NONE {
            bail!();
        }
        x.qual = what;
        if what == D_FUNC {
            return Ok(());
        }
        let b = self.sym_name(s);
        // Names that Antimony makes up.
        let odd = match b[0] {
            b'_' => matches!(b, [_, b'I' | b'R', b'0'..=b'9', ..]) || b == b"_objective",
            b'd' => b == b"default_compartment" && what != D_COMP,
            _ => false,
        };
        // Models have units of these kinds without saying so.
        let kind = matches!(b, b"litre" | b"liter" | b"mole" | b"second" | b"item" | b"metre" | b"meter" | b"dimensionless");
        if odd || kind || (what == D_UNIT && like_kind(b)) || b.ends_with(b"_fluxBounds") || (what == D_OTHER && self.taken(s, what)?) {
            bail!();
        }
        Ok(())
    }

    /// Whether Antimony has a meaning for the id `s`, and so renames it.
    pub fn taken(&self, s: u32, what: u8) -> R<bool> {
        let x = &self.syms[s as usize];
        match x.kind {
            T_WORD => {
                let b = self.sym_name(s);
                Ok(what != D_UNIT && (MODEL_UNITS.contains(&b) || b == b"exponentialE"))
            }
            // Antimony forgets these, and cannot read its own text again.
            T_KW if matches!(x.arg as u32, K_AFTER | K_UNIT | K_SUBST | K_CONSTRAINT | K_MAXIMIZE | K_MINIMIZE | K_ODD) => bail!(),
            _ => Ok(true),
        }
    }

    /// `Module::FixNames`. All that refers to an id does so by its symbol, so
    /// a new name for that is enough.
    pub fn fix_names(&mut self) -> R<()> {
        for s in 0..self.syms.len() as u32 {
            let what = self.syms[s as usize].qual;
            if !matches!(what, D_COMP | D_SPEC | D_PARAM | D_RXN | D_UNIT | D_EVENT) {
                continue;
            }
            let name = if self.taken(s, what)? {
                let end: &[u8] = if what == D_UNIT { b"_unit" } else { b"_" };
                [self.sym_name(s), end].concat()
            } else if what == D_UNIT {
                // `FixUnitName`
                let fixed = fixed_name(self.sym_name(s));
                if fixed == self.sym_name(s) {
                    continue;
                }
                // Antimony reads its own text again, and takes off one more `s`.
                if like_kind(&fixed) || fixed_name(&fixed) != fixed || MODEL_UNITS.contains(&&fixed[..]) {
                    bail!();
                }
                fixed
            } else {
                continue;
            };
            self.rename(s, &name)?;
        }
        Ok(())
    }

    /// The symbol of the parameter `s` of a reaction. `name` has the start of
    /// all such names, up to `stem`.
    pub fn declare_local(&mut self, s: u32, taken: bool, name: &mut Vec<u8>, stem: usize) -> R<u32> {
        name.truncate(stem);
        name.extend_from_slice(self.sym_name(s));
        if taken {
            // Antimony gives those of Level 2 another name in the whole model
            // first, and all but those of Level 3. So nothing else may have
            // the name.
            let mut t = s as usize;
            if self.sb.level == 2 {
                name.push(b'_');
                t = self.intern_new(&name[stem..]) as usize;
            }
            if !matches!(self.syms[t].qual, D_NONE | D_OTHER) {
                bail!();
            }
            self.syms[t].qual = D_OTHER;
        }
        let known = self.syms.len();
        let new = self.intern_new(name);
        if self.syms.len() == known || self.syms[new as usize].kind != T_WORD {
            bail!();
        }
        self.syms[new as usize].qual = D_LOCAL;
        Ok(new)
    }

    /// A name with `_` for what an id cannot have.
    pub fn id_of(&self, name: Str) -> Vec<u8> {
        let mut id = self.b(name).to_vec();
        for c in &mut id {
            if !c.is_ascii_alphanumeric() {
                *c = b'_';
            }
        }
        if id.first().is_some_and(|c| c.is_ascii_digit()) {
            id.insert(0, b'_');
        }
        id
    }

    /// `getNameFromSBMLObject`: the id that an event gets if it has none.
    pub fn event_id(&mut self, name: Str) -> R<u32> {
        let mut id = self.id_of(name);
        if id.is_empty() {
            // A worker does not know how many came before.
            if self.sb.unnamed == NONE {
                bail!();
            }
            id = format!("_E{}", self.sb.unnamed).into_bytes();
            self.sb.unnamed += 1;
        }
        let count = self.syms.len();
        let s = self.intern_new(&id);
        if (s as usize) < count || self.taken(s, D_EVENT)? {
            bail!();
        }
        Ok(s)
    }

    pub fn metaid(&mut self, s: Str) -> R<()> {
        let b = self.b(s);
        if b.is_empty() || CLS[b[0] as usize] != 1 {
            bail!();
        }
        // Without a way out, so that it is done for many at once.
        let odd = |c: u8| {
            !((c | 32).wrapping_sub(b'a') < 26 || c.wrapping_sub(b'0') < 10) & !matches!(c, b'_' | b'-' | b'.')
        };
        if b.iter().fold(false, |o, c| o | odd(*c)) {
            bail!();
        }
        // Two ids with one hash of 64 bits are taken for the same.
        self.sb.add_meta(hash64(b).max(1))
    }

    /// What has an annotation or notes but no metaid gets one from Antimony.
    pub fn check_made_metaids(&self) -> R<()> {
        let mut name = self.b(self.id).to_vec();
        name.push(b'.');
        let stem = name.len();
        let mut clash = |o: &Obj, end: &[u8]| {
            if o.info == NONE || o.meta.len > 0 {
                return false;
            }
            name.truncate(stem);
            name.extend_from_slice(self.sym_name(o.id));
            name.extend_from_slice(end);
            self.sb.has_meta(hash64(&name).max(1))
        };
        let s = &self.sb;
        if s.units.iter().any(|u| clash(&u.0, b""))
            || s.comps.iter().chain(&s.params).chain(&s.locals).any(|q| clash(&q.o, b""))
            || s.species.iter().any(|x| clash(&x.o, b""))
            || s.reactions.iter().any(|r| clash(&r.o, b"") || clash(&Obj { id: r.o.id, ..r.klo }, b".kineticLaw"))
            || s.events.iter().any(|e| clash(&e.o, b""))
        {
            bail!();
        }
        Ok(())
    }
}
