//! SBML into records, checking on the way what libSBML checks. `replay` then
//! makes an Antimony model of them.
//!
//! A model that breaks a rule of SBML has to end up with the C++ code, which
//! words the error. So every rule whose violation is an error is either
//! checked here, or cannot be broken because what it is about is declined.

use crate::bail;
use crate::lex::*;
use crate::mathml::Lambda;
use crate::model::*;
use crate::names::*;
use crate::split::Shift;
use crate::units::is_kind;

/// What all elements have in common.
#[derive(Clone, Copy)]
pub struct Obj {
    /// Its id as a symbol, or NONE.
    pub id: u32,
    pub meta: Str,
    pub name: Str,
    /// Zero if there is none: `SBO:0000000` is declined.
    pub sbo: u32,
    /// Index of `infos`, or NONE.
    pub info: u32,
}

const OBJ: Obj = Obj { id: NONE, meta: Str { off: 0, len: 0 }, name: Str { off: 0, len: 0 }, sbo: 0, info: NONE };

/// The notes and annotation of an element.
#[derive(Clone, Copy, Default)]
pub struct Info {
    /// Range of `terms`.
    pub t0: u32,
    pub t1: u32,
    /// Range of `Model::html`.
    pub html: Str,
}

/// A qualifier and a range of `Model::res`.
#[derive(Clone, Copy)]
pub struct Term {
    pub qual: u8,
    pub r0: u32,
    pub r1: u32,
}

/// A number, if there is one.
#[derive(Clone, Copy, Default)]
pub struct Num {
    pub set: bool,
    pub neg: bool,
    pub s: Str,
}

#[derive(Clone, Copy)]
pub struct Quantity {
    pub o: Obj,
    pub size: Num,
    pub units: u32,
    pub constant: bool,
}

#[derive(Clone, Copy)]
pub struct Species {
    pub o: Obj,
    pub comp: u32,
    pub amount: Num,
    pub conc: Num,
    pub units: u32,
    pub subst: bool,
    pub boundary: bool,
    pub constant: bool,
    pub charge: Num,
    pub formula: Str,
}

#[derive(Clone, Copy)]
pub struct Ref {
    pub id: u32,
    pub sp: u32,
    pub num: Num,
}

#[derive(Clone, Copy)]
pub struct ModRef {
    pub o: Obj,
    pub sp: u32,
}

#[derive(Clone, Copy)]
pub struct Reaction {
    pub o: Obj,
    pub reversible: bool,
    pub comp: u32,
    /// Ranges of `refs`.
    pub r0: u32,
    pub r1: u32,
    pub r2: u32,
    /// Range of `mods`.
    pub m0: u32,
    pub m1: u32,
    pub kl: u32,
    pub klo: Obj,
    /// Range of `nodes` that the kinetic law was read into.
    pub n0: u32,
    pub n1: u32,
    /// Range of `locals`.
    pub l0: u32,
    pub l1: u32,
    pub bounds: [u32; 2],
    /// Index of `genes`, or NONE.
    pub gpa: u32,
}

#[derive(Clone, Copy)]
pub struct Ev {
    pub o: Obj,
    pub trig: u32,
    pub delay: u32,
    pub prio: u32,
    pub from_trig: bool,
    pub persist: bool,
    pub init: bool,
    /// Range of `asgs`.
    pub a0: u32,
    pub a1: u32,
}

#[derive(Clone, Copy)]
pub struct Rule {
    pub sym: u32,
    pub root: u32,
    pub rate: bool,
}

#[derive(Clone, Copy)]
pub struct Product {
    pub o: Obj,
    pub label: Str,
    pub sp: u32,
}

#[derive(Default)]
pub struct Sbml {
    pub level: u8,
    pub version: u8,
    /// Compartments of Level 2 and those around them.
    pub outside: Vec<(u32, u32)>,
    /// Lengths and areas with a unit, and whether they are areas.
    flat: Vec<(u32, bool)>,
    /// What the members of groups are.
    members: Vec<u32>,
    /// How many events have neither an id nor a name. NONE in a worker.
    pub unnamed: u32,
    fbc: bool,
    groups: bool,
    /// Whether any formula has a truth value where a number should be, or a
    /// number where a truth value should be.
    pub mixed: bool,
    /// What stands in csymbols.
    pub csymbols: Vec<u32>,
    pub has_history: bool,

    pub infos: Vec<Info>,
    pub terms: Vec<Term>,
    /// Hashes of metaids, open addressing.
    metas: Vec<u64>,
    nmetas: usize,

    pub bvars: Vec<u32>,
    pub lambdas: Vec<Lambda>,
    pub saved: Vec<(u8, u32)>,

    pub units: Vec<(Obj, u32, u32)>,
    pub elems: Vec<Elem>,
    /// Units of the whole model, in the order in which Antimony looks at them.
    pub whole: [u32; 6],
    pub comps: Vec<Quantity>,
    pub species: Vec<Species>,
    pub params: Vec<Quantity>,
    pub inits: Vec<Rule>,
    pub rules: Vec<Rule>,
    pub refs: Vec<Ref>,
    pub mods: Vec<ModRef>,
    pub locals: Vec<Quantity>,
    pub reactions: Vec<Reaction>,
    pub asgs: Vec<Rule>,
    pub events: Vec<Ev>,
    pub gpas: Vec<(Obj, u32)>,
    pub products: Vec<Product>,
    pub objective: Option<(Obj, bool)>,
    pub fluxes: Vec<(u32, Num)>,
    pub model: Option<Obj>,
    /// Per symbol, if there are any: indices of `inits` and `rules`.
    pub ruled: Vec<[u32; 2]>,
    /// Per variable: index of `infos`.
    pub info_of: Vec<u32>,
    /// Species, reaction and arrow of the interactions.
    pub inters: Vec<(u32, u32, Arrow)>,
    /// Species and reaction of those that Antimony warns about.
    pub claims: Vec<(u32, u32)>,
}

impl Sbml {
    pub fn clear(&mut self) {
        self.fbc = false;
        self.groups = false;
        self.mixed = false;
        self.csymbols.clear();
        self.has_history = false;
        self.infos.clear();
        self.terms.clear();
        self.metas.clear();
        self.nmetas = 0;
        self.bvars.clear();
        self.lambdas.clear();
        self.saved.clear();
        self.units.clear();
        self.elems.clear();
        self.whole = [NONE; 6];
        self.comps.clear();
        self.species.clear();
        self.params.clear();
        self.inits.clear();
        self.rules.clear();
        self.refs.clear();
        self.mods.clear();
        self.locals.clear();
        self.reactions.clear();
        self.asgs.clear();
        self.events.clear();
        self.gpas.clear();
        self.products.clear();
        self.objective = None;
        self.fluxes.clear();
        self.outside.clear();
        self.flat.clear();
        self.members.clear();
        self.unnamed = 0;
        self.model = None;
        self.ruled.clear();
        self.info_of.clear();
        self.inters.clear();
        self.claims.clear();
    }
}

impl Sbml {
    pub fn add_meta(&mut self, h: u64) -> R<()> {
        if self.nmetas * 2 >= self.metas.len() {
            let old = std::mem::take(&mut self.metas);
            self.metas = vec![0; (old.len() * 4).max(256)];
            for h in old {
                if h != 0 {
                    let i = self.meta_slot(h);
                    self.metas[i] = h;
                }
            }
        }
        let i = self.meta_slot(h);
        if self.metas[i] == h {
            bail!();
        }
        self.metas[i] = h;
        self.nmetas += 1;
        Ok(())
    }

    pub fn has_meta(&self, h: u64) -> bool {
        self.nmetas > 0 && self.metas[self.meta_slot(h)] == h
    }

    fn meta_slot(&self, h: u64) -> usize {
        let mask = self.metas.len() - 1;
        let mut i = (h >> 32) as usize & mask;
        while self.metas[i] != 0 && self.metas[i] != h {
            i = (i + 1) & mask;
        }
        i
    }

    /// Makes this the start of a worker, see `split`.
    pub fn fork(&mut self, main: &Sbml) {
        self.clear();
        self.level = main.level;
        self.version = main.version;
        self.fbc = main.fbc;
        self.groups = main.groups;
        self.model = main.model;
        self.unnamed = NONE;
        self.bvars.extend_from_slice(&main.bvars);
        self.lambdas.extend_from_slice(&main.lambdas);
    }

    /// Adds what a worker found, beyond the `bvars` and `lambdas` it began with.
    pub fn join(&mut self, w: &Sbml, s: &Shift, bvars: usize, lambdas: usize) -> R<()> {
        for h in w.metas.iter().filter(|h| **h != 0) {
            self.add_meta(*h)?;
        }
        self.mixed |= w.mixed;
        self.csymbols.extend(w.csymbols.iter().map(|x| s.sym(*x)));
        let bvar = (self.bvars.len() - bvars) as u32;
        self.bvars.extend(w.bvars[bvars..].iter().map(|x| s.sym(*x)));
        self.lambdas.extend(w.lambdas[lambdas..].iter().map(|l| Lambda {
            b0: l.b0 + bvar,
            b1: l.b1 + bvar,
            body: s.root(l.body),
        }));
        let refs = self.refs.len() as u32;
        let mods = self.mods.len() as u32;
        let locals = self.locals.len() as u32;
        let asgs = self.asgs.len() as u32;
        let gpas = self.gpas.len() as u32;
        self.infos.extend(w.infos.iter().map(|x| s.info(*x)));
        self.terms.extend(w.terms.iter().map(|x| s.term(*x)));
        self.species.extend(w.species.iter().map(|x| Species {
            o: s.obj(x.o),
            comp: s.sym(x.comp),
            amount: s.num(x.amount),
            conc: s.num(x.conc),
            units: s.sym(x.units),
            charge: s.num(x.charge),
            formula: s.text(x.formula),
            ..*x
        }));
        self.params.extend(w.params.iter().map(|x| s.quantity(*x)));
        self.inits.extend(w.inits.iter().map(|x| s.rule(*x)));
        self.rules.extend(w.rules.iter().map(|x| s.rule(*x)));
        self.refs.extend(w.refs.iter().map(|x| Ref { id: s.sym(x.id), sp: s.sym(x.sp), num: s.num(x.num) }));
        self.mods.extend(w.mods.iter().map(|x| ModRef { o: s.obj(x.o), sp: s.sym(x.sp) }));
        self.locals.extend(w.locals.iter().map(|x| s.quantity(*x)));
        self.reactions.extend(w.reactions.iter().map(|x| Reaction {
            o: s.obj(x.o),
            comp: s.sym(x.comp),
            r0: x.r0 + refs,
            r1: x.r1 + refs,
            r2: x.r2 + refs,
            m0: x.m0 + mods,
            m1: x.m1 + mods,
            kl: s.root(x.kl),
            klo: s.obj(x.klo),
            n0: s.root(x.n0),
            n1: s.root(x.n1),
            l0: x.l0 + locals,
            l1: x.l1 + locals,
            bounds: x.bounds.map(|b| s.sym(b)),
            gpa: if x.gpa == NONE { NONE } else { x.gpa + gpas },
            ..*x
        }));
        self.asgs.extend(w.asgs.iter().map(|x| s.rule(*x)));
        self.events.extend(w.events.iter().map(|x| Ev {
            o: s.obj(x.o),
            trig: s.root(x.trig),
            delay: s.root(x.delay),
            prio: s.root(x.prio),
            a0: x.a0 + asgs,
            a1: x.a1 + asgs,
            ..*x
        }));
        self.gpas.extend(w.gpas.iter().map(|x| (s.obj(x.0), s.root(x.1))));
        self.products.extend(w.products.iter().map(|x| Product { o: s.obj(x.o), label: s.text(x.label), sp: s.sym(x.sp) }));
        Ok(())
    }
}

const FBC: &[u8] = b"http://www.sbml.org/sbml/level3/version1/fbc/version2";
const LAYOUT: &[u8] = b"http://www.sbml.org/sbml/level3/version1/layout/version1";
const RENDER: &[u8] = b"http://www.sbml.org/sbml/level3/version1/render/version1";
const GROUPS: &[u8] = b"http://www.sbml.org/sbml/level3/version1/groups/version1";

const LISTS: [&[u8]; 11] = [
    b"listOfFunctionDefinitions",
    b"listOfUnitDefinitions",
    b"listOfCompartments",
    b"listOfSpecies",
    b"listOfParameters",
    b"listOfInitialAssignments",
    b"listOfRules",
    b"listOfReactions",
    b"listOfEvents",
    b"fbc:listOfObjectives",
    b"fbc:listOfGeneProducts",
];

/// What is in those that may be long.
pub const ITEMS: [&[&[u8]]; 11] = [
    &[b"functionDefinition"],
    &[],
    &[],
    &[b"species"],
    &[b"parameter"],
    &[b"initialAssignment"],
    &[b"assignmentRule", b"rateRule"],
    &[b"reaction"],
    &[b"event"],
    &[],
    &[b"fbc:geneProduct"],
];

impl Model {
    // ---- attributes ----

    fn bool(&self, s: Str) -> R<bool> {
        match self.b(s) {
            b"true" | b"1" => Ok(true),
            b"false" | b"0" => Ok(false),
            _ => bail!(),
        }
    }

    fn num(&mut self, s: Str) -> R<Num> {
        if matches!(self.b(s), b"INF" | b"-INF") {
            let neg = s.len == 4;
            return Ok(Num { set: true, neg, s: self.keep(b"inf") });
        }
        let (neg, s) = self.decimal(s)?;
        Ok(Num { set: true, neg, s })
    }

    fn integer(&self, s: Str) -> R<i64> {
        let b = self.b(s);
        let d = b.strip_prefix(b"-").unwrap_or(b);
        if d.is_empty() || d.len() > 6 || !d.iter().all(|c| c.is_ascii_digit()) || b == b"-0" {
            bail!();
        }
        Ok(std::str::from_utf8(b).unwrap().parse().unwrap())
    }

    /// An id or a reference to one, as a symbol.
    fn sid(&mut self, s: Str) -> R<u32> {
        let b = self.b(s);
        if b.is_empty() || CLS[b[0] as usize] != 1 || b.iter().any(|c| CLS[*c as usize] == 0) {
            bail!();
        }
        Ok(self.intern(s))
    }

    /// The attributes that every element may have.
    fn common(&mut self, a: crate::xml::Attr, o: &mut Obj) -> R<()> {
        match self.b(a.name) {
            b"metaid" => {
                self.metaid(a.val)?;
                o.meta = a.val;
            }
            b"sboTerm" => {
                let b = self.b(a.val);
                if b.len() != 11 || !b.starts_with(b"SBO:") || !b[4..].iter().all(|c| c.is_ascii_digit()) {
                    bail!();
                }
                o.sbo = b[4..].iter().fold(0, |n, c| n * 10 + (c - b'0') as u32);
                if o.sbo == 0 || (self.sb.level == 2 && self.sb.version < 3) {
                    bail!();
                }
            }
            _ => bail!(),
        }
        Ok(())
    }

    /// As `common`, for elements that also have an id and a name.
    fn named(&mut self, a: crate::xml::Attr, o: &mut Obj) -> R<()> {
        match self.b(a.name) {
            b"id" => o.id = self.sid(a.val)?,
            b"name" => {
                if a.val.len == 0 || self.b(a.val).contains(&b'\n') {
                    bail!();
                }
                o.name = a.val;
            }
            _ => self.common(a, o)?,
        }
        Ok(())
    }

    /// For elements that have nothing but `common` attributes.
    fn plain(&mut self) -> R<Obj> {
        let mut o = OBJ;
        for i in 0..self.x.attrs.len() {
            self.common(self.x.attrs[i], &mut o)?;
        }
        Ok(o)
    }

    // ---- notes and annotations ----

    /// Reads the notes and the annotation that come first in an element whose
    /// start tag was read last. True if another child comes after them, whose
    /// start tag then has been read.
    fn info(&mut self, o: &mut Obj) -> R<bool> {
        if self.x.empty {
            return Ok(false);
        }
        let mut more = self.child()?;
        if !more {
            return Ok(false);
        }
        let mut info = Info::default();
        let mut some = false;
        if self.tag() == b"notes" {
            info.html = self.read_notes()?;
            some = true;
            more = self.child()?;
        }
        if more && self.tag() == b"annotation" {
            info.t0 = self.sb.terms.len() as u32;
            self.read_annotation(o.meta)?;
            info.t1 = self.sb.terms.len() as u32;
            some |= info.t1 > info.t0;
            more = self.child()?;
        }
        if some {
            self.sb.infos.push(info);
            o.info = self.sb.infos.len() as u32 - 1;
        }
        Ok(more)
    }

    /// As `info`, for elements whose notes and annotation Antimony loses.
    pub fn lost_info(&mut self, o: &mut Obj) -> R<bool> {
        let (infos, terms) = (self.sb.infos.len(), self.sb.terms.len());
        let more = self.info(o)?;
        self.sb.infos.truncate(infos);
        self.sb.terms.truncate(terms);
        o.info = NONE;
        Ok(more)
    }

    /// For an element `name` with nothing in it but notes and an annotation.
    fn only_info(&mut self, name: &[u8], o: &mut Obj) -> R<()> {
        if self.x.empty {
            return Ok(());
        }
        if self.info(o)? {
            bail!();
        }
        self.end_of(name)
    }

    /// The same if Antimony loses them.
    fn only_lost_info(&mut self, name: &[u8], o: &mut Obj) -> R<()> {
        if self.x.empty {
            return Ok(());
        }
        if self.lost_info(o)? {
            bail!();
        }
        self.end_of(name)
    }

    /// The same if it is not known here what Antimony does with them.
    fn no_info(&mut self, name: &[u8]) -> R<()> {
        if self.x.empty {
            return Ok(());
        }
        self.end_of(name)
    }

    // ---- the document ----

    pub fn read_sbml(&mut self) -> R<()> {
        self.sb.clear();
        // Notes that start at 0 are none.
        self.html.push(b' ');
        self.x.ns.clear();
        self.xml_start()?;
        self.expect(b"sbml")?;
        if self.x.empty {
            bail!();
        }
        self.prefixes()?;
        let mut uri = Str::default();
        let (mut level, mut version) = (0, 0);
        for a in &self.x.attrs {
            match self.b(a.name) {
                b"xmlns" => uri = a.val,
                b"level" => level = self.integer(a.val)?,
                b"version" => version = self.integer(a.val)?,
                _ => {}
            }
        }
        let core = self.b(uri);
        let known = match (level, version) {
            (2, 1) => core == b"http://www.sbml.org/sbml/level2",
            (2, 2) => core == b"http://www.sbml.org/sbml/level2/version2",
            (2, 3) => core == b"http://www.sbml.org/sbml/level2/version3",
            (2, 4) => core == b"http://www.sbml.org/sbml/level2/version4",
            (2, 5) => core == b"http://www.sbml.org/sbml/level2/version5",
            (3, 1) => core == b"http://www.sbml.org/sbml/level3/version1/core",
            (3, 2) => core == b"http://www.sbml.org/sbml/level3/version2/core",
            _ => false,
        };
        if !known {
            bail!();
        }
        self.sb.level = level as u8;
        self.sb.version = version as u8;
        let mut o = OBJ;
        // Which packages are declared, and for which it says that they are
        // not needed to understand the model.
        let (mut has, mut required) = (0u8, 0u8);
        for i in 0..self.x.attrs.len() {
            let a = self.x.attrs[i];
            match self.b(a.name) {
                b"xmlns" | b"level" | b"version" => {}
                b"fbc:required" if self.b(a.val) == b"false" => required |= 1,
                b"groups:required" if self.b(a.val) == b"false" => required |= 2,
                // How a model is drawn. Nothing in a model may use them here.
                b"layout:required" if self.b(a.val) == b"false" => required |= 4,
                b"render:required" if self.b(a.val) == b"false" => required |= 8,
                n if n.starts_with(b"xmlns:") => {
                    let (p, u) = (&n[6..], self.b(a.val));
                    if u.starts_with(b"http://www.sbml.org/sbml/level") {
                        match p {
                            b"fbc" if u == FBC && level == 3 => has |= 1,
                            b"groups" if u == GROUPS && level == 3 => has |= 2,
                            b"layout" if u == LAYOUT && level == 3 => has |= 4,
                            b"render" if u == RENDER && level == 3 => has |= 8,
                            // Another name for what all is in anyway.
                            b"sbml" if u == self.b(uri) => {}
                            _ => bail!(),
                        }
                    }
                }
                _ => self.common(a, &mut o)?,
            }
        }
        if required != has {
            bail!();
        }
        self.sb.fbc = has & 1 != 0;
        self.sb.groups = has & 2 != 0;
        if !self.info(&mut o)? || o.info != NONE || self.tag() != b"model" {
            bail!();
        }
        self.model()?;
        self.end_of(b"sbml")?;
        self.xml_end()
    }

    fn model(&mut self) -> R<()> {
        let l3 = self.sb.level == 3;
        let mut o = OBJ;
        let mut strict = !self.sb.fbc;
        for i in 0..self.x.attrs.len() {
            let a = self.x.attrs[i];
            let whole = match self.b(a.name) {
                b"lengthUnits" => 0,
                b"areaUnits" => 1,
                b"volumeUnits" => 2,
                b"substanceUnits" => 3,
                b"extentUnits" => 4,
                b"timeUnits" => 5,
                b"fbc:strict" if self.sb.fbc => {
                    self.bool(a.val)?;
                    strict = true;
                    continue;
                }
                _ => {
                    self.named(a, &mut o)?;
                    continue;
                }
            };
            if !l3 {
                bail!();
            }
            self.sb.whole[whole] = self.sid(a.val)?;
        }
        if o.id == NONE && o.name.len > 0 {
            let id = self.id_of(o.name);
            o.id = self.intern_new(&id);
        }
        if !strict || o.id == NONE || self.x.empty {
            bail!();
        }
        // Antimony gives the model the name, whatever else has it.
        self.declare(o.id, D_OTHER)?;
        self.id = self.syms[o.id as usize].name;
        let mut more = self.info(&mut o)?;
        self.sb.model = Some(o);
        // The first list that may come next, and which ones of the packages
        // were read: those may be anywhere.
        let (mut next, mut fbc, mut groups) = (0, [false; 2], self.sb.groups);
        while more {
            let at = match LISTS.iter().position(|l| *l == self.tag()) {
                Some(i) if i >= 9 && self.sb.fbc && !std::mem::replace(&mut fbc[i - 9], true) => i,
                Some(i) if i < 9 && i >= next => {
                    next = i + 1;
                    i
                }
                None if self.tag() == b"groups:listOfGroups" && std::mem::take(&mut groups) => {
                    self.package_again();
                    self.groups()?;
                    more = self.child()?;
                    continue;
                }
                _ => bail!(),
            };
            self.package_again();
            if at != 9 {
                // Notes on lists are lost; leave them to the C++ code.
                if self.x.empty || !self.x.attrs.is_empty() {
                    bail!();
                }
                let mut some = !ITEMS[at].is_empty() && self.read_split(at)?;
                while self.child()? {
                    self.item(at)?;
                    some = true;
                }
                if !some {
                    bail!();
                }
                self.end_of(LISTS[at])?;
            } else {
                self.objectives()?;
            }
            more = self.child()?;
        }
        if self.sb.fluxes.iter().any(|f| self.syms[f.0 as usize].qual != D_RXN) {
            bail!();
        }
        self.end_of(b"model")
    }

    /// Reads an item of the list number `at`, whose start tag was read last.
    #[inline(always)]
    pub fn item(&mut self, at: usize) -> R<()> {
        match at {
            0 => self.read_function(),
            1 => self.unit_definition(),
            2 => self.compartment(),
            3 => self.one_species(),
            4 => self.parameter(),
            5 => self.initial_assignment(),
            6 => self.rule(),
            7 => self.read_reaction(),
            8 => self.read_event(),
            _ => self.gene_product(),
        }
    }

    fn read_function(&mut self) -> R<()> {
        if self.tag() != b"functionDefinition" {
            bail!();
        }
        let mut o = OBJ;
        for i in 0..self.x.attrs.len() {
            self.named(self.x.attrs[i], &mut o)?;
        }
        if o.id == NONE || !self.info(&mut o)? {
            bail!();
        }
        let from = self.nodes.len();
        let l = self.lambda()?;
        self.end_of(b"functionDefinition")?;
        for n in &self.nodes[from..] {
            let known = n.op != N_NAME || self.sb.bvars[l.b0 as usize..l.b1 as usize].contains(&n.a);
            if !known || matches!(n.op, N_TIME | N_DELAY) {
                bail!();
            }
        }
        self.declare(o.id, D_FUNC)?;
        self.syms[o.id as usize].var = self.sb.lambdas.len() as u32;
        self.sb.lambdas.push(l);
        Ok(())
    }

    fn unit_definition(&mut self) -> R<()> {
        if self.tag() != b"unitDefinition" {
            bail!();
        }
        let mut o = OBJ;
        for i in 0..self.x.attrs.len() {
            self.named(self.x.attrs[i], &mut o)?;
        }
        if o.id == NONE {
            bail!();
        }
        self.declare(o.id, D_UNIT)?;
        if !self.info(&mut o)? || self.tag() != b"listOfUnits" || self.x.empty || !self.x.attrs.is_empty() {
            bail!();
        }
        let from = self.sb.elems.len() as u32;
        while self.child()? {
            self.read_unit()?;
        }
        let to = self.sb.elems.len() as u32;
        if from == to {
            bail!();
        }
        self.end_of(b"listOfUnits")?;
        self.end_of(b"unitDefinition")?;
        // Such as `per_m` and `per_ms`, which would get the same name, or a `seconds` that would become `second`.
        let name = crate::units::fixed_name(self.sym_name(o.id));
        if crate::units::is_kind(&name) || self.sb.units.iter().any(|u| crate::units::fixed_name(self.sym_name(u.0.id)) == name) {
            bail!();
        }
        self.sb.units.push((o, from, to));
        self.check_unit(o.id, from, to)
    }

    fn read_unit(&mut self) -> R<()> {
        if self.tag() != b"unit" {
            bail!();
        }
        let mut e = Elem { kind: NONE, exp: 1.0, mult: 1.0, scale: 0 };
        let mut o = OBJ;
        let mut seen = 0;
        for i in 0..self.x.attrs.len() {
            let a = self.x.attrs[i];
            match self.b(a.name) {
                b"kind" => {
                    e.kind = self.sid(a.val)?;
                    let k = self.sym_name(e.kind);
                    if !is_kind(k) || (k == b"avogadro" && self.sb.level == 2) {
                        bail!();
                    }
                }
                b"exponent" => {
                    e.exp = if self.sb.level == 2 { self.integer(a.val)? as f64 } else { self.double(a.val)? + 0.0 };
                }
                b"scale" => e.scale = self.integer(a.val)?,
                b"offset" if self.sb.level == 2 && self.sb.version == 1 && self.b(a.val) == b"0" => {}
                b"multiplier" => e.mult = self.double(a.val)?,
                _ => {
                    self.common(a, &mut o)?;
                    continue;
                }
            }
            seen += 1;
        }
        if e.kind == NONE || (self.sb.level == 3 && seen != 4) {
            bail!();
        }
        self.only_lost_info(b"unit", &mut o)?;
        self.sb.elems.push(e);
        Ok(())
    }

    fn double(&mut self, s: Str) -> R<f64> {
        let n = self.num(s)?;
        let v: f64 = std::str::from_utf8(self.b(n.s)).unwrap().parse().unwrap();
        if v.is_infinite() {
            bail!();
        }
        Ok(if n.neg { -v } else { v })
    }

    /// Level 2 says what its own units may be redefined as.
    fn check_unit(&self, id: u32, from: u32, to: u32) -> R<()> {
        if self.sb.level == 3 {
            return Ok(());
        }
        let like: &[(&[u8], f64)] = match self.sym_name(id) {
            b"substance" => &[(b"mole", 1.0), (b"item", 1.0), (b"gram", 1.0), (b"kilogram", 1.0), (b"dimensionless", 1.0)],
            b"volume" => &[(b"litre", 1.0), (b"metre", 3.0), (b"dimensionless", 1.0)],
            b"area" => &[(b"metre", 2.0), (b"dimensionless", 1.0)],
            b"length" => &[(b"metre", 1.0), (b"dimensionless", 1.0)],
            b"time" => &[(b"second", 1.0), (b"dimensionless", 1.0)],
            _ => return Ok(()),
        };
        if to - from != 1 || !self.is_like(self.sb.elems[from as usize], like) {
            bail!();
        }
        Ok(())
    }

    fn is_like(&self, e: Elem, like: &[(&[u8], f64)]) -> bool {
        // Level 2 Version 1 has fewer of them.
        if self.sb.level == 2 && self.sb.version == 1 && matches!(self.sym_name(e.kind), b"gram" | b"kilogram" | b"dimensionless") {
            return false;
        }
        like.iter().any(|(k, x)| self.sym_name(e.kind) == *k && (e.exp == *x || *k == b"dimensionless"))
    }

    /// The unit `s` must be there, and be one of `like` if that is not empty.
    fn unit_ref(&self, s: u32, like: &[(&[u8], f64)]) -> R<()> {
        if s == NONE {
            return Ok(());
        }
        let b = self.sym_name(s);
        if self.syms[s as usize].qual == D_UNIT {
            if like.is_empty() {
                return Ok(());
            }
            let u = self.sb.units.iter().find(|u| u.0.id == s).unwrap();
            if u.2 - u.1 != 1 || !self.is_like(self.sb.elems[u.1 as usize], like) {
                bail!();
            }
            return Ok(());
        }
        let builtin = self.sb.level == 2 && matches!(b, b"substance" | b"volume" | b"area" | b"length");
        let builtin = builtin || (self.sb.level == 2 && b == b"avogadro");
        if self.syms[s as usize].qual != D_NONE || !is_kind(b) || builtin || crate::units::fixed_name(b) != b {
            bail!();
        }
        if !like.is_empty() && !self.is_like(Elem { kind: s, exp: 1.0, mult: 1.0, scale: 0 }, like) {
            bail!();
        }
        Ok(())
    }

    fn compartment(&mut self) -> R<()> {
        if self.tag() != b"compartment" {
            bail!();
        }
        let l3 = self.sb.level == 3;
        let mut q = Quantity { o: OBJ, size: Num::default(), units: NONE, constant: !l3 };
        let mut outside = NONE;
        let mut constant = !l3;
        let mut dims = 3;
        for i in 0..self.x.attrs.len() {
            let a = self.x.attrs[i];
            match self.b(a.name) {
                b"size" => q.size = self.num(a.val)?,
                b"units" => q.units = self.sid(a.val)?,
                b"constant" => {
                    q.constant = self.bool(a.val)?;
                    constant = true;
                }
                b"spatialDimensions" if matches!(self.b(a.val), b"1" | b"2" | b"3") => dims = self.b(a.val)[0] - b'0',
                b"outside" if !l3 => {
                    outside = self.sid(a.val)?;
                }
                _ => self.named(a, &mut q.o)?,
            }
        }
        if !constant || q.o.id == NONE {
            bail!();
        }
        self.declare(q.o.id, D_COMP)?;
        self.only_info(b"compartment", &mut q.o)?;
        if outside != NONE {
            self.sb.outside.push((q.o.id, outside));
        }
        if dims < 3 && q.units != NONE {
            self.sb.flat.push((q.o.id, dims == 2));
        }
        self.sb.comps.push(q);
        Ok(())
    }

    fn one_species(&mut self) -> R<()> {
        if self.tag() != b"species" {
            bail!();
        }
        let l3 = self.sb.level == 3;
        let mut s = Species {
            o: OBJ,
            comp: NONE,
            amount: Num::default(),
            conc: Num::default(),
            units: NONE,
            subst: false,
            boundary: false,
            constant: false,
            charge: Num::default(),
            formula: Str::default(),
        };
        let mut seen = 0;
        for i in 0..self.x.attrs.len() {
            let a = self.x.attrs[i];
            match self.b(a.name) {
                b"compartment" => s.comp = self.sid(a.val)?,
                b"initialConcentration" => s.conc = self.num(a.val)?,
                b"initialAmount" => s.amount = self.num(a.val)?,
                b"substanceUnits" => s.units = self.sid(a.val)?,
                b"hasOnlySubstanceUnits" => {
                    s.subst = self.bool(a.val)?;
                    seen += 1;
                }
                b"boundaryCondition" => {
                    s.boundary = self.bool(a.val)?;
                    seen += 1;
                }
                b"constant" => {
                    s.constant = self.bool(a.val)?;
                    seen += 1;
                }
                // Antimony has no use for these.
                b"charge" if !l3 => {
                    self.integer(a.val)?;
                }
                b"fbc:charge" if self.sb.fbc => {
                    self.integer(a.val)?;
                    s.charge = self.num(a.val)?;
                }
                b"fbc:chemicalFormula" if self.sb.fbc => {
                    let b = self.b(a.val);
                    if b.is_empty() || !b[0].is_ascii_uppercase() || !b.iter().all(|c| c.is_ascii_alphanumeric()) {
                        bail!();
                    }
                    s.formula = a.val;
                }
                _ => self.named(a, &mut s.o)?,
            }
        }
        if (l3 && seen != 3) || s.o.id == NONE || s.comp == NONE || (s.amount.set && s.conc.set) {
            bail!();
        }
        if self.syms[s.comp as usize].qual != D_COMP {
            bail!();
        }
        self.declare(s.o.id, D_SPEC)?;
        self.only_info(b"species", &mut s.o)?;
        self.sb.species.push(s);
        Ok(())
    }

    fn parameter(&mut self) -> R<()> {
        if self.tag() != b"parameter" {
            bail!();
        }
        let q = self.quantity(b"parameter", self.sb.level == 3)?;
        self.declare(q.o.id, D_PARAM)?;
        self.sb.params.push(q);
        Ok(())
    }

    fn quantity(&mut self, name: &[u8], explicit: bool) -> R<Quantity> {
        let mut q = Quantity { o: OBJ, size: Num::default(), units: NONE, constant: true };
        let mut constant = !explicit;
        for i in 0..self.x.attrs.len() {
            let a = self.x.attrs[i];
            match self.b(a.name) {
                b"value" => q.size = self.num(a.val)?,
                b"units" => q.units = self.sid(a.val)?,
                b"constant" if name == b"parameter" => {
                    q.constant = self.bool(a.val)?;
                    constant = true;
                }
                _ => self.named(a, &mut q.o)?,
            }
        }
        if q.o.id == NONE || !constant {
            bail!();
        }
        self.only_info(name, &mut q.o)?;
        Ok(q)
    }

    /// Something that has a value, and may get it from a formula.
    fn target(&self, s: u32) -> R<()> {
        if !matches!(self.syms[s as usize].qual, D_COMP | D_SPEC | D_PARAM) {
            bail!();
        }
        Ok(())
    }

    fn initial_assignment(&mut self) -> R<()> {
        if self.tag() != b"initialAssignment" || self.sb.level == 2 && self.sb.version == 1 {
            bail!();
        }
        let r = self.assigned(b"initialAssignment", b"symbol")?;
        self.target(r.sym)?;
        self.sb.inits.push(r);
        Ok(())
    }

    /// An element with an attribute that names a variable, and its formula.
    fn assigned(&mut self, name: &[u8], what: &[u8]) -> R<Rule> {
        let mut o = OBJ;
        let mut r = Rule { sym: NONE, root: NONE, rate: false };
        for i in 0..self.x.attrs.len() {
            let a = self.x.attrs[i];
            if self.b(a.name) == what {
                r.sym = self.sid(a.val)?;
            } else {
                self.common(a, &mut o)?;
            }
        }
        if r.sym == NONE || self.x.empty {
            bail!();
        }
        r.root = self.math_in(name, &mut o)?;
        Ok(r)
    }

    fn rule(&mut self) -> R<()> {
        let rate = match self.tag() {
            b"assignmentRule" => false,
            b"rateRule" => true,
            _ => bail!(),
        };
        let mut r = self.assigned(if rate { b"rateRule" } else { b"assignmentRule" }, b"variable")?;
        r.rate = rate;
        self.target(r.sym)?;
        self.sb.rules.push(r);
        Ok(())
    }

    fn read_reaction(&mut self) -> R<()> {
        if self.tag() != b"reaction" {
            bail!();
        }
        let l3 = self.sb.level == 3;
        let mut r = Reaction {
            o: OBJ,
            reversible: true,
            comp: NONE,
            r0: self.sb.refs.len() as u32,
            r1: 0,
            r2: 0,
            m0: self.sb.mods.len() as u32,
            m1: 0,
            kl: NONE,
            klo: OBJ,
            n0: 0,
            n1: 0,
            l0: self.sb.locals.len() as u32,
            l1: 0,
            bounds: [NONE; 2],
            gpa: NONE,
        };
        let mut seen = 0;
        for i in 0..self.x.attrs.len() {
            let a = self.x.attrs[i];
            match self.b(a.name) {
                b"reversible" => {
                    r.reversible = self.bool(a.val)?;
                    seen |= 1;
                }
                // Antimony has no use for this.
                b"fast" if !l3 || self.sb.version == 1 => {
                    self.bool(a.val)?;
                    seen |= 2;
                }
                b"compartment" if l3 => {
                    r.comp = self.sid(a.val)?;
                    if self.syms[r.comp as usize].qual != D_COMP {
                        bail!();
                    }
                }
                b"fbc:lowerFluxBound" if self.sb.fbc => r.bounds[0] = self.sid(a.val)?,
                b"fbc:upperFluxBound" if self.sb.fbc => r.bounds[1] = self.sid(a.val)?,
                _ => self.named(a, &mut r.o)?,
            }
        }
        let needs = if !l3 {
            0
        } else if self.sb.version == 1 {
            3
        } else {
            1
        };
        if seen & needs != needs || r.o.id == NONE || (r.bounds[0] == NONE) != (r.bounds[1] == NONE) {
            bail!();
        }
        self.declare(r.o.id, D_RXN)?;
        let mut more = self.info(&mut r.o)?;
        more = self.genes_of(&mut r, more)?;
        for (i, list) in [&b"listOfReactants"[..], b"listOfProducts", b"listOfModifiers"].iter().enumerate() {
            if more && self.tag() == *list {
                if self.x.empty || !self.x.attrs.is_empty() {
                    bail!();
                }
                let mut n = 0;
                while self.child()? {
                    if i < 2 {
                        self.species_reference()?;
                    } else {
                        self.modifier_reference()?;
                    }
                    n += 1;
                }
                if n == 0 {
                    bail!();
                }
                self.end_of(list)?;
                more = self.child()?;
            }
            match i {
                0 => r.r1 = self.sb.refs.len() as u32,
                1 => r.r2 = self.sb.refs.len() as u32,
                _ => r.m1 = self.sb.mods.len() as u32,
            }
        }
        if r.r2 == r.r0 {
            bail!();
        }
        if more && self.tag() == b"kineticLaw" {
            self.kinetic_law(&mut r)?;
            more = self.child()?;
        }
        r.l1 = self.sb.locals.len() as u32;
        more = self.genes_of(&mut r, more)?;
        if more {
            bail!();
        }
        self.end_of(b"reaction")?;
        self.sb.reactions.push(r);
        Ok(())
    }

    /// This may come before or after what is in SBML itself.
    fn genes_of(&mut self, r: &mut Reaction, more: bool) -> R<bool> {
        if more && self.sb.fbc && r.gpa == NONE && self.tag() == b"fbc:geneProductAssociation" {
            self.package_again();
            let mut o = OBJ;
            for i in 0..self.x.attrs.len() {
                self.common(self.x.attrs[i], &mut o)?;
            }
            if !self.info(&mut o)? {
                bail!();
            }
            let root = self.association(0)?;
            self.end_of(b"fbc:geneProductAssociation")?;
            r.gpa = self.sb.gpas.len() as u32;
            self.sb.gpas.push((o, root));
            return self.child();
        }
        Ok(more)
    }

    fn species_reference(&mut self) -> R<()> {
        if self.tag() != b"speciesReference" {
            bail!();
        }
        let l3 = self.sb.level == 3;
        let mut o = OBJ;
        let mut r = Ref { id: NONE, sp: NONE, num: Num::default() };
        let mut constant = !l3;
        for i in 0..self.x.attrs.len() {
            let a = self.x.attrs[i];
            match self.b(a.name) {
                b"species" => r.sp = self.sid(a.val)?,
                b"stoichiometry" => r.num = self.num(a.val)?,
                b"constant" if l3 => {
                    if !self.bool(a.val)? {
                        bail!();
                    }
                    constant = true;
                }
                _ => self.common(a, &mut o)?,
            }
        }
        if r.sp == NONE || !constant || (l3 && !r.num.set) || r.num.neg {
            bail!();
        }
        if self.syms[r.sp as usize].qual != D_SPEC {
            bail!();
        }
        self.only_lost_info(b"speciesReference", &mut o)?;
        self.sb.refs.push(r);
        Ok(())
    }

    fn modifier_reference(&mut self) -> R<()> {
        if self.tag() != b"modifierSpeciesReference" {
            bail!();
        }
        let mut m = ModRef { o: OBJ, sp: NONE };
        for i in 0..self.x.attrs.len() {
            let a = self.x.attrs[i];
            if self.b(a.name) == b"species" {
                m.sp = self.sid(a.val)?;
            } else {
                self.named(a, &mut m.o)?;
            }
        }
        if m.sp == NONE || self.syms[m.sp as usize].qual != D_SPEC || m.o.id != NONE {
            bail!();
        }
        // Antimony makes an id of the name.
        if m.o.name.len > 0 {
            bail!();
        }
        self.only_info(b"modifierSpeciesReference", &mut m.o)?;
        if m.o.info != NONE {
            bail!();
        }
        self.sb.mods.push(m);
        Ok(())
    }

    fn kinetic_law(&mut self, r: &mut Reaction) -> R<()> {
        r.klo = self.plain()?;
        if !self.info(&mut r.klo)? {
            bail!();
        }
        r.n0 = self.nodes.len() as u32;
        r.kl = self.math()?;
        self.sb.mixed |= self.is_truth(r.kl);
        r.n1 = self.nodes.len() as u32;
        if self.child()? {
            let (list, item): (&[u8], &[u8]) = if self.sb.level == 3 {
                (b"listOfLocalParameters", b"localParameter")
            } else {
                (b"listOfParameters", b"parameter")
            };
            if self.tag() != list || self.x.empty || !self.x.attrs.is_empty() {
                bail!();
            }
            if self.taken(r.o.id, D_RXN)? {
                bail!();
            }
            let rxn = self.syms[r.o.id as usize].name;
            let mut name = std::mem::take(&mut self.scratch);
            name.clear();
            name.extend_from_slice(self.b(rxn));
            name.push(b'_');
            let stem = name.len();
            let from = self.sb.locals.len();
            while self.child()? {
                if self.tag() != item {
                    bail!();
                }
                let mut q = self.quantity(item, false)?;
                let s = q.o.id;
                let taken = self.taken(s, D_LOCAL)?;
                let used = self.sb.refs[r.r0 as usize..].iter().any(|x| x.sp == s) || self.sb.mods[r.m0 as usize..].iter().any(|x| x.sp == s);
                if used && self.sb.level == 3 && self.sb.version > 1 || self.sb.csymbols.contains(&s) {
                    bail!();
                }
                q.o.id = self.declare_local(s, taken, &mut name, stem)?;
                // Two of the same name would have hit the same new symbol.
                self.sb.saved.push((s as u8, s));
                self.sb.locals.push(q);
            }
            self.scratch = name;
            if self.sb.locals.len() == from {
                bail!();
            }
            self.end_of(list)?;
            // The formula means these, whatever else has the same name.
            for n in &mut self.nodes[r.n0 as usize..r.n1 as usize] {
                if n.op == N_NAME {
                    if let Some(i) = self.sb.saved.iter().position(|s| s.1 == n.a) {
                        n.a = self.sb.locals[from + i].o.id;
                    }
                }
            }
            self.sb.saved.clear();
        }
        self.end_of(b"kineticLaw")
    }

    fn read_event(&mut self) -> R<()> {
        if self.tag() != b"event" {
            bail!();
        }
        let l3 = self.sb.level == 3;
        let mut e = Ev {
            o: OBJ,
            trig: NONE,
            delay: NONE,
            prio: NONE,
            from_trig: true,
            persist: true,
            init: true,
            a0: self.sb.asgs.len() as u32,
            a1: 0,
        };
        let mut seen = !l3;
        for i in 0..self.x.attrs.len() {
            let a = self.x.attrs[i];
            if self.b(a.name) == b"useValuesFromTriggerTime" && (l3 || self.sb.version >= 4) {
                e.from_trig = self.bool(a.val)?;
                seen = true;
            } else {
                self.named(a, &mut e.o)?;
            }
        }
        if !seen {
            bail!();
        }
        if e.o.id == NONE {
            e.o.id = self.event_id(e.o.name)?;
        }
        self.declare(e.o.id, D_EVENT)?;
        if !self.info(&mut e.o)? || self.tag() != b"trigger" || self.x.empty {
            bail!();
        }
        let mut o = OBJ;
        let mut seen = 0;
        for i in 0..self.x.attrs.len() {
            let a = self.x.attrs[i];
            match self.b(a.name) {
                b"initialValue" if l3 => {
                    e.init = self.bool(a.val)?;
                    seen += 1;
                }
                b"persistent" if l3 => {
                    e.persist = self.bool(a.val)?;
                    seen += 1;
                }
                _ => self.common(a, &mut o)?,
            }
        }
        if l3 && seen != 2 {
            bail!();
        }
        e.trig = self.math_in(b"trigger", &mut o)?;
        let mut more = self.child()?;
        for (name, delay) in [(&b"delay"[..], true), (b"priority", false)] {
            if more && self.tag() == name && (delay || l3) {
                let mut o = self.plain()?;
                if self.x.empty {
                    bail!();
                }
                let n = self.math_in(name, &mut o)?;
                *(if delay { &mut e.delay } else { &mut e.prio }) = n;
                more = self.child()?;
            }
        }
        if !l3 && !e.from_trig && e.delay == NONE {
            bail!();
        }
        if !more || self.tag() != b"listOfEventAssignments" || self.x.empty || !self.x.attrs.is_empty() {
            bail!();
        }
        while self.child()? {
            if self.tag() != b"eventAssignment" {
                bail!();
            }
            let r = self.assigned(b"eventAssignment", b"variable")?;
            self.target(r.sym)?;
            if self.sb.asgs[e.a0 as usize..].iter().any(|a| a.sym == r.sym) {
                bail!();
            }
            self.sb.asgs.push(r);
        }
        e.a1 = self.sb.asgs.len() as u32;
        if e.a0 == e.a1 {
            bail!();
        }
        self.end_of(b"listOfEventAssignments")?;
        self.end_of(b"event")?;
        self.sb.events.push(e);
        Ok(())
    }

    // ---- flux balance constraints and groups ----

    /// `and`, `or` and names of gene products, as nodes.
    fn association(&mut self, depth: u32) -> R<u32> {
        let op = match self.tag() {
            b"fbc:geneProductRef" => {
                let mut s = NONE;
                for i in 0..self.x.attrs.len() {
                    let a = self.x.attrs[i];
                    if self.b(a.name) == b"fbc:geneProduct" {
                        s = self.sid(a.val)?;
                    } else {
                        self.common(a, &mut OBJ.clone())?;
                    }
                }
                if s == NONE {
                    bail!();
                }
                self.no_info(b"fbc:geneProductRef")?;
                return Ok(self.push(N_NAME, false, 0, s, 0));
            }
            b"fbc:and" => N_AND,
            b"fbc:or" => N_OR,
            _ => bail!(),
        };
        for i in 0..self.x.attrs.len() {
            self.common(self.x.attrs[i], &mut OBJ.clone())?;
        }
        if depth > 100 || self.x.empty {
            bail!();
        }
        let (mut n, mut first, mut last) = (0u16, NONE, NONE);
        while self.child()? {
            let k = self.association(depth + 1)?;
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
        if n < 2 {
            bail!();
        }
        self.end_of(if op == N_AND { b"fbc:and" } else { b"fbc:or" })?;
        Ok(self.push(op, false, n, first, last))
    }

    fn fbc_attrs(&mut self, mut other: impl FnMut(&mut Self, crate::xml::Attr) -> R<bool>) -> R<Obj> {
        let mut o = OBJ;
        for i in 0..self.x.attrs.len() {
            let a = self.x.attrs[i];
            match self.b(a.name) {
                b"fbc:id" => o.id = self.sid(a.val)?,
                b"fbc:name" => {
                    if a.val.len == 0 || self.b(a.val).contains(&b'\n') {
                        bail!();
                    }
                    o.name = a.val;
                }
                _ => {
                    if !other(self, a)? {
                        self.common(a, &mut o)?;
                    }
                }
            }
        }
        Ok(o)
    }

    fn gene_product(&mut self) -> R<()> {
        if self.tag() != b"fbc:geneProduct" {
            bail!();
        }
        let mut p = Product { o: OBJ, label: Str::default(), sp: NONE };
        let (mut label, mut sp) = (Str::default(), NONE);
        p.o = self.fbc_attrs(|m, a| {
            match m.b(a.name) {
                b"fbc:label" => label = a.val,
                b"fbc:associatedSpecies" => sp = m.sid(a.val)?,
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        p.label = label;
        p.sp = sp;
        if p.o.id == NONE || label.len == 0 || self.b(label).contains(&b'\n') {
            bail!();
        }
        if sp != NONE && self.syms[sp as usize].qual != D_SPEC {
            bail!();
        }
        self.declare(p.o.id, D_OTHER)?;
        self.only_info(b"fbc:geneProduct", &mut p.o)?;
        // Marks it as something that an association may name.
        self.syms[p.o.id as usize].qual = D_GENE;
        self.sb.products.push(p);
        Ok(())
    }

    /// Many programs declare the namespace of a package at each of its elements.
    fn package_again(&mut self) {
        let mut attrs = std::mem::take(&mut self.x.attrs);
        attrs.retain(|a| match self.b(a.name) {
            b"xmlns:fbc" => self.b(a.val) != FBC,
            b"xmlns:groups" => self.b(a.val) != GROUPS,
            _ => true,
        });
        self.x.attrs = attrs;
    }

    fn objectives(&mut self) -> R<()> {
        let active = self.sole_attr(b"fbc:activeObjective")?;
        let active = self.sid(active)?;
        if self.x.empty {
            bail!();
        }
        self.expect(b"fbc:objective")?;
        let mut max = None;
        let mut o = self.fbc_attrs(|m, a| {
            if m.b(a.name) != b"fbc:type" {
                return Ok(false);
            }
            max = match m.b(a.val) {
                b"maximize" => Some(true),
                b"minimize" => Some(false),
                _ => bail!(),
            };
            Ok(true)
        })?;
        let max = match max {
            Some(m) if o.id == active => m,
            _ => bail!(),
        };
        self.declare(o.id, D_OTHER)?;
        if !self.info(&mut o)? || o.info != NONE || o.sbo != 0 || o.name.len > 0 {
            bail!();
        }
        if self.tag() != b"fbc:listOfFluxObjectives" || self.x.empty || !self.x.attrs.is_empty() {
            bail!();
        }
        while self.child()? {
            if self.tag() != b"fbc:fluxObjective" {
                bail!();
            }
            let (mut rxn, mut c) = (NONE, Num::default());
            let f = self.fbc_attrs(|m, a| {
                match m.b(a.name) {
                    b"fbc:reaction" => rxn = m.sid(a.val)?,
                    b"fbc:coefficient" => c = m.num(a.val)?,
                    _ => return Ok(false),
                }
                Ok(true)
            })?;
            if rxn == NONE || !c.set || f.id != NONE {
                bail!();
            }
            self.no_info(b"fbc:fluxObjective")?;
            self.sb.fluxes.push((rxn, c));
        }
        if self.sb.fluxes.is_empty() {
            bail!();
        }
        self.end_of(b"fbc:listOfFluxObjectives")?;
        self.end_of(b"fbc:objective")?;
        // Just one.
        self.end_of(b"fbc:listOfObjectives")?;
        self.sb.objective = Some((o, max));
        Ok(())
    }

    /// Antimony does not keep groups.
    fn groups(&mut self) -> R<()> {
        if self.x.empty || !self.x.attrs.is_empty() {
            bail!();
        }
        let mut n = 0;
        while self.child()? {
            let mut o = OBJ;
            let mut kind = false;
            if self.tag() != b"groups:group" {
                bail!();
            }
            for i in 0..self.x.attrs.len() {
                let a = self.x.attrs[i];
                match self.b(a.name) {
                    b"groups:id" => {
                        let s = self.sid(a.val)?;
                        self.declare(s, D_OTHER)?;
                    }
                    b"groups:kind" => {
                        kind = matches!(self.b(a.val), b"classification" | b"partonomy" | b"collection");
                    }
                    b"groups:name" if a.val.len > 0 => {}
                    _ => self.common(a, &mut o)?,
                }
            }
            if !kind {
                bail!();
            }
            n += 1;
            if self.x.empty || !self.info(&mut o)? {
                if o.info != NONE {
                    bail!();
                }
                if !self.x.empty {
                    self.end_of(b"groups:group")?;
                }
                continue;
            }
            if self.tag() != b"groups:listOfMembers" || self.x.empty || !self.x.attrs.is_empty() || o.info != NONE {
                bail!();
            }
            let before = self.sb.members.len();
            while self.child()? {
                // Those without an id of their own cannot go round in circles.
                let mut of = NONE;
                if self.tag() != b"groups:member" || !self.x.empty {
                    bail!();
                }
                for i in 0..self.x.attrs.len() {
                    let a = self.x.attrs[i];
                    match self.b(a.name) {
                        b"groups:idRef" => of = self.sid(a.val)?,
                        b"groups:name" if a.val.len > 0 => {}
                        _ => bail!(),
                    }
                }
                if of == NONE {
                    bail!();
                }
                self.sb.members.push(of);
            }
            if self.sb.members.len() == before {
                bail!();
            }
            self.end_of(b"groups:listOfMembers")?;
            self.end_of(b"groups:group")?;
        }
        if n == 0 {
            bail!();
        }
        self.end_of(b"groups:listOfGroups")
    }

    // ---- what needs the whole document ----

    /// Checks references and what may change what.
    pub fn check_sbml(&mut self) -> R<()> {
        let l2 = self.sb.level == 2;
        if self.sb.csymbols.iter().any(|s| !matches!(self.syms[*s as usize].qual, D_NONE | D_UNIT)) {
            bail!();
        }
        if self.sb.members.iter().any(|s| !matches!(self.syms[*s as usize].qual, D_COMP | D_SPEC | D_PARAM | D_RXN)) {
            bail!();
        }
        // Antimony gives the model its id as metaid, so nothing else may have that.
        if self.b(self.sb.model.unwrap().meta) != self.b(self.id) && self.sb.has_meta(hash64(self.b(self.id)).max(1)) {
            bail!();
        }
        // Antimony puts the model's functions in the formulas that use them,
        // unless libSBML has anything against the document. That includes
        // what Antimony itself forgives: mixing truth values and numbers,
        // and before Level 2 Version 4 also units and terms of SBO.
        if !self.sb.lambdas.is_empty() && (self.sb.mixed || (l2 && self.sb.version < 4)) {
            bail!();
        }
        for &(c, mut o) in &self.sb.outside {
            // They must be there, and not go round in circles.
            let mut steps = 0;
            while let Some(next) = self.sb.outside.iter().find(|x| x.0 == o) {
                o = next.1;
                steps += 1;
                if o == c || steps > self.sb.outside.len() {
                    bail!();
                }
            }
            if o == c || self.syms[o as usize].qual != D_COMP {
                bail!();
            }
        }
        // Such an id may not be the unit of anything.
        if self.sb.elems.iter().any(|e| self.syms[e.kind as usize].qual != D_NONE) {
            bail!();
        }
        const LENGTH: &[(&[u8], f64)] = &[(b"metre", 1.0), (b"dimensionless", 1.0)];
        const AREA: &[(&[u8], f64)] = &[(b"metre", 2.0), (b"dimensionless", 1.0)];
        const VOLUME: &[(&[u8], f64)] = &[(b"litre", 1.0), (b"metre", 3.0), (b"dimensionless", 1.0)];
        const SUBSTANCE: &[(&[u8], f64)] = &[
            (b"mole", 1.0),
            (b"item", 1.0),
            (b"gram", 1.0),
            (b"kilogram", 1.0),
            (b"dimensionless", 1.0),
            (b"avogadro", 1.0),
        ];
        for c in &self.sb.comps {
            let like = match self.sb.flat.iter().find(|f| f.0 == c.o.id) {
                Some((_, area)) => if *area { AREA } else { LENGTH },
                None => VOLUME,
            };
            self.unit_ref(c.units, like)?;
        }
        for s in &self.sb.species {
            self.unit_ref(s.units, SUBSTANCE)?;
        }
        for p in self.sb.params.iter().chain(&self.sb.locals) {
            self.unit_ref(p.units, &[])?;
        }
        const WHOLE: [&[(&[u8], f64)]; 6] = [
            LENGTH,
            AREA,
            VOLUME,
            SUBSTANCE,
            SUBSTANCE,
            &[(b"second", 1.0), (b"dimensionless", 1.0)],
        ];
        for (u, like) in self.sb.whole.iter().zip(WHOLE) {
            self.unit_ref(*u, like)?;
        }
        // Names in formulas. Those of functions have been looked at.
        let from = self.sb.lambdas.last().map_or(0, |l| l.body as usize + 1);
        for n in &self.nodes[from..] {
            if n.op == N_NAME {
                match self.syms[n.a as usize].qual {
                    D_COMP..=D_LOCAL | D_GENE => {}
                    _ => bail!(),
                }
            }
        }
        if !self.sb.inits.is_empty() || !self.sb.rules.is_empty() {
            self.sb.ruled.resize(self.syms.len(), [NONE; 2]);
            for (k, list) in [&self.sb.inits, &self.sb.rules].into_iter().enumerate() {
                for (i, r) in list.iter().enumerate() {
                    let x = &mut self.sb.ruled[r.sym as usize];
                    if x[k] != NONE || (k == 1 && !r.rate && x[0] != NONE) {
                        bail!();
                    }
                    x[k] = i as u32;
                }
            }
        }
        // Nothing constant may change, nor anything in two ways. The marks
        // are bits: constant, no reaction may change it, and the same with
        // a rule.
        let mut marks = vec![0u8; self.syms.len()];
        for q in self.sb.comps.iter().chain(&self.sb.params) {
            marks[q.o.id as usize] = q.constant as u8;
        }
        for s in &self.sb.species {
            let ruled = self.sb.ruled.get(s.o.id as usize).is_some_and(|r| r[1] != NONE);
            marks[s.o.id as usize] = s.constant as u8 | (!s.boundary && (s.constant || ruled)) as u8 * 2;
        }
        let mut from = 0;
        for r in &self.sb.rules {
            let m = marks[r.sym as usize];
            if m & 1 != 0 || (!r.rate && m & 4 != 0) {
                bail!();
            }
            // In Level 2 Version 1 a formula may not use what a later rule
            // sets. No functions here: the root is the last node of a formula.
            if l2 && self.sb.version == 1 && !r.rate {
                for n in self.nodes[from..=r.root as usize].iter().filter(|n| n.op == N_NAME) {
                    marks[n.a as usize] |= 4;
                }
            }
            from = r.root as usize + 1;
        }
        for a in &self.sb.asgs {
            let assigned = self.sb.ruled.get(a.sym as usize).is_some_and(|r| r[1] != NONE && !self.sb.rules[r[1] as usize].rate);
            if marks[a.sym as usize] & 1 != 0 || assigned {
                bail!();
            }
        }
        for r in &self.sb.refs {
            if marks[r.sp as usize] & 2 != 0 {
                bail!();
            }
        }
        for r in &self.sb.reactions {
            let refs = &self.sb.refs[r.r0 as usize..r.r2 as usize];
            let mods = &self.sb.mods[r.m0 as usize..r.m1 as usize];
            for n in &self.nodes[r.n0 as usize..r.n1 as usize] {
                let q = self.syms[n.a.min(self.syms.len() as u32 - 1) as usize].qual;
                if n.op != N_NAME || q != D_SPEC {
                    if n.op == N_NAME && q == D_GENE {
                        bail!();
                    }
                    continue;
                }
                if !refs.iter().any(|x| x.sp == n.a) && !mods.iter().any(|x| x.sp == n.a) {
                    bail!();
                }
            }
        }
        if self.sb.fbc {
            self.check_fbc()?;
        }
        if l2 && self.sb.whole != [NONE; 6] {
            bail!();
        }
        Ok(())
    }

    fn check_fbc(&mut self) -> R<()> {
        let mut last = ([NONE; 2], false);
        for r in &self.sb.reactions {
            if r.bounds[0] == NONE {
                // Strict models must have them.
                bail!();
            }
            if r.bounds != last.0 {
                let mut v = [0.0; 2];
                for (b, v) in r.bounds.iter().zip(&mut v) {
                    let p = match self.sb.params.iter().find(|p| p.o.id == *b) {
                        Some(p) if p.constant && p.size.set => p,
                        _ => bail!(),
                    };
                    if self.sb.ruled.get(*b as usize).is_some_and(|r| *r != [NONE; 2]) {
                        bail!();
                    }
                    *v = std::str::from_utf8(self.b(p.size.s)).unwrap().parse::<f64>().unwrap();
                    if p.size.neg {
                        *v = -*v;
                    }
                }
                if v[0] > v[1] {
                    bail!();
                }
                last = (r.bounds, true);
            }
        }
        // Kinds of names in associations; formulas never have those.
        for g in &self.sb.gpas {
            self.gene_names(g.1)?;
        }
        Ok(())
    }

    fn gene_names(&self, n: u32) -> R<()> {
        let d = self.nodes[n as usize];
        if d.op == N_NAME {
            if self.syms[d.a as usize].qual != D_GENE {
                bail!();
            }
            return Ok(());
        }
        let mut c = d.a;
        for _ in 0..d.n {
            self.gene_names(c)?;
            c = self.nodes[c as usize].next;
        }
        Ok(())
    }
}

