//! The model that the parser fills in and the writer reads.
//!
//! Text is never copied while parsing. A `Str` is a range of the source, or,
//! with the high bit of `off` set, a range of `extra` (names that Antimony
//! makes up, strings with escapes, numbers that are not in their final form).

/// Why the fast path gave up: the place in this crate that did. The caller
/// then uses the C++ implementation, which also words any error message.
pub type R<T> = Result<T, &'static str>;

#[macro_export]
macro_rules! bail {
    () => {
        return Err(concat!(file!(), ":", line!()))
    };
}

use crate::split::{Feed, Written};
use std::sync::Arc;

pub const NONE: u32 = u32::MAX;
pub const EXTRA: u32 = 1 << 31;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Str {
    pub off: u32,
    pub len: u32,
}

/// Token kinds. Punctuation is its own ASCII code.
pub const T_EOF: u8 = 0;
pub const T_WORD: u8 = 128;
pub const T_KW: u8 = 129;
pub const T_FUNC: u8 = 130;
pub const T_CONST: u8 = 131;
pub const T_UFUNC: u8 = 132;
pub const T_MOD: u8 = 133;
pub const T_NUM: u8 = 134;
pub const T_TEXT: u8 = 135;
pub const T_LE: u8 = 136;
pub const T_GE: u8 = 137;
pub const T_NE: u8 = 138;
pub const T_EQ: u8 = 139;
pub const T_AND: u8 = 140;
pub const T_OR: u8 = 141;
pub const T_REV: u8 = 142;
pub const T_IRR: u8 = 143;
pub const T_INHIBITS: u8 = 144;
pub const T_ACTIVATES: u8 = 145;

#[derive(Clone, Copy, Default, Debug)]
pub struct Tok {
    pub k: u8,
    /// Symbol for words, keyword code for keywords.
    pub v: u32,
    pub s: Str,
}

#[derive(Clone, Copy)]
pub struct Sym {
    pub name: Str,
    pub hash: u32,
    pub kind: u8,
    /// Keyword, function or constant code.
    pub arg: u8,
    /// Cached annotation qualifier, see `parse::qualifier`.
    pub qual: u8,
    pub var: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ty {
    Undef,
    Form,
    Spec,
    Rxn,
    Comp,
    Evt,
    Unit,
    Stoi,
    /// An interaction: a reaction-like arrow that points at a reaction.
    Int,
    /// A constraint.
    Con,
    Gene,
    /// These three only occur in models read from SBML. They share the symbol
    /// of the species or reaction that they belong to.
    Charge,
    Chemical,
    /// A gene product association.
    Genes,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FT {
    Initial,
    Assign,
    Rate,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cn {
    Default,
    Var,
    Const,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FK {
    Empty,
    /// Nothing but a number, `val`, possibly negated.
    Number,
    /// `number / variable`, which Antimony reads as an amount in a compartment.
    Over,
    /// `number * variable`, the same for a concentration.
    Times,
    General,
}

#[derive(Clone, Copy, Debug)]
pub struct Formula {
    pub root: u32,
    pub kind: FK,
    pub neg: bool,
    /// Has a number with units in it.
    pub units: bool,
    pub val: Str,
    /// The variable of `Over` and `Times`.
    pub over: u32,
    /// Range of `fvars`: the variables in it, in order, with repeats.
    pub v0: u32,
    pub v1: u32,
}

pub const EMPTY: Formula = Formula {
    root: NONE,
    kind: FK::Empty,
    neg: false,
    units: false,
    val: Str { off: 0, len: 0 },
    over: NONE,
    v0: 0,
    v1: 0,
};

#[derive(Clone, Copy)]
pub struct Node {
    pub op: u8,
    pub neg: bool,
    pub n: u16,
    /// First child, symbol, or offset of a number's text.
    pub a: u32,
    /// Last child or length of a number's text.
    pub b: u32,
    pub next: u32,
}

#[derive(Clone, Copy)]
pub struct Var {
    pub sym: u32,
    pub ty: Ty,
    pub ft: FT,
    pub cn: Cn,
    pub subst: bool,
    /// Filled in by `finish`.
    pub is_const: bool,
    pub mark: u8,
    pub sbo: u32,
    pub unit: u32,
    pub comp: u32,
    pub sup: u32,
    pub disp: Str,
    pub ann: u32,
    /// Index of its reaction, event, unit definition or chemistry.
    pub px: u32,
    pub rate: u32,
    pub val: Formula,
}

#[derive(Clone, Copy)]
pub struct Part {
    pub sp: u32,
    pub num: Str,
    pub neg: bool,
    /// Named stoichiometry.
    pub sv: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Arrow {
    Reversible,
    Irreversible,
    Activates,
    Inhibits,
    Influences,
}

/// A species that an interaction declares to modify a reaction.
#[derive(Clone, Copy)]
pub struct Modifier {
    pub rxn: u32,
    pub sp: u32,
    pub by: u32,
    pub sbo: u32,
}

#[derive(Clone, Copy)]
pub struct Rxn {
    pub var: u32,
    pub arrow: Arrow,
    /// SBO term of the kinetic law.
    pub sbo: u32,
    pub kl: Formula,
    pub p0: u32,
    pub left: u32,
    pub right: u32,
    /// Symbols of the parameters that bound its flux, from below and above.
    pub bounds: [u32; 2],
    /// Root of its gene product association.
    pub genes: u32,
}

#[derive(Clone, Copy)]
pub struct Event {
    pub trig: Formula,
    pub delay: Formula,
    pub prio: Formula,
    pub from_trig: bool,
    pub persist: bool,
    pub init: bool,
    pub a0: u32,
    pub a1: u32,
}

#[derive(Clone, Copy)]
pub struct Cv {
    pub qual: u8,
    pub r0: u32,
    pub rn: u32,
    pub next: u32,
}

#[derive(Clone, Copy)]
pub struct Ann {
    pub model: (u32, u32),
    pub biol: (u32, u32),
    pub hist: u32,
    /// Number and range of `written`, set by `finish`.
    pub part: u32,
    pub html: Str,
}

#[derive(Clone, Copy, Default)]
pub struct Creator {
    pub single: bool,
    pub family: Str,
    pub given: Str,
    pub email: Str,
    pub org: Str,
}

#[derive(Clone, Default)]
pub struct Hist {
    pub creators: Vec<Creator>,
    pub created: Str,
    pub modified: Vec<Str>,
}

pub struct Func {
    pub sym: u32,
    pub args: Vec<u32>,
    pub body: Formula,
    pub disp: Str,
    pub sbo: u32,
    pub ann: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Elem {
    pub kind: u32,
    pub exp: f64,
    pub mult: f64,
    pub scale: i64,
}

#[derive(Clone, Debug)]
pub struct UnitDef {
    pub name: Vec<u8>,
    pub auto: bool,
    pub el: Vec<Elem>,
}

/// The text of a model, which the workers of `split` look at too.
pub struct Text {
    at: *const u8,
    n: usize,
    /// Empty if another `Text` owns it.
    own: Vec<u8>,
}

// SAFETY: nothing writes to the text while it is shared.
unsafe impl Send for Text {}
unsafe impl Sync for Text {}

impl Default for Text {
    fn default() -> Text {
        Text { at: std::ptr::NonNull::dangling().as_ptr(), n: 0, own: Vec::new() }
    }
}

impl std::ops::Deref for Text {
    type Target = [u8];

    #[inline(always)]
    fn deref(&self) -> &[u8] {
        // SAFETY: `at` and `n` are those of `own`, or of the owner that
        // whoever called `share` keeps alive.
        unsafe { std::slice::from_raw_parts(self.at, self.n) }
    }
}

impl Text {
    /// Takes a copy of `text`, followed by zeros. Gives whether it has other
    /// characters than those of ASCII, and carriage returns.
    fn set(&mut self, text: &[u8]) -> (bool, bool) {
        self.own.clear();
        self.own.reserve(text.len() + 64);
        let (mut all, mut cr) = (0, false);
        // Each piece is looked at while it is in the cache.
        for t in text.chunks(4096) {
            self.own.extend_from_slice(t);
            all |= t.iter().fold(0, |a, c| a | c);
            cr |= t.iter().fold(false, |r, c| r | (*c == b'\r'));
        }
        self.own.extend_from_slice(&[0; 64]);
        self.at = self.own.as_ptr();
        self.n = self.own.len();
        (all > 127, cr)
    }

    /// # Safety
    /// The result must not be used once this one is changed or dropped.
    pub unsafe fn share(&self) -> Text {
        Text { at: self.at, n: self.n, own: Vec::new() }
    }
}

/// Tokens of a part of the text.
#[derive(Default)]
pub struct Lexed {
    pub tokens: Vec<Tok>,
    /// The symbols that its tokens name.
    pub syms: Vec<(u32, u8)>,
    /// Where its texts begin in `Model::extra`.
    pub extra: u32,
    /// What some of the tokens say, in their order, and the texts for it.
    pub simple: Vec<Simple>,
    pub texts: Vec<Str>,
    /// The next of `simple`.
    pub now: usize,
}

/// A whole statement of a simple kind. Its tokens are there as well, for when
/// the parser is not where such a statement can be.
#[derive(Clone, Copy)]
pub struct Simple {
    /// The numbers of its first token and of the last one that ends it.
    pub first: u32,
    pub end: u32,
    pub what: What,
}

/// What it says about the variable that is its first token.
#[derive(Clone, Copy)]
pub enum What {
    /// `x = 1`
    Number(Node),
    /// `x.sboTerm = 1`
    Sbo(u32),
    /// `x is "..."`
    Name,
    /// `x has u`
    Unit,
    /// `x q "...", "..."`: which of the texts, without empty ones.
    Texts(u32, u32),
}

/// Tokens that other cores have found.
#[derive(Default)]
pub struct Ahead {
    pub feed: Option<Arc<Feed>>,
    /// The part of the feed that comes after `part`.
    pub then: Option<usize>,
    pub part: Lexed,
    /// The number of the next token in `part`.
    pub at: usize,
    /// Where `part` ends in the text.
    pub end: usize,
}

#[derive(Default)]
pub struct Model {
    pub src: Text,
    pub n: usize,
    /// Whether the text has other characters.
    pub not_ascii: bool,
    pub extra: Vec<u8>,
    pub html: Vec<u8>,
    /// The notes for SBML, in several buffers.
    pub written: Vec<Vec<u8>>,
    /// Those that were written while the text was parsed, in its order.
    pub early_notes: Vec<Written>,
    /// The name of the model, for C.
    pub c_name: Vec<u8>,
    pub pos: usize,
    pub tk: Tok,
    pub ntok: u32,
    pub depth: u32,

    pub table: Vec<u32>,
    pub syms: Vec<Sym>,

    pub nodes: Vec<Node>,
    pub fvars: Vec<u32>,
    pub unit_syms: Vec<u32>,
    /// The formula being read names infinity or not-a-number.
    pub not_finite: bool,
    /// Index of the function being defined, or NONE.
    pub in_func: Option<Vec<u32>>,

    pub vars: Vec<Var>,
    pub rates: Vec<Formula>,
    pub parts: Vec<Part>,
    pub rxns: Vec<Rxn>,
    pub events: Vec<Event>,
    pub asgs: Vec<(u32, Formula)>,
    pub units: Vec<UnitDef>,
    pub funcs: Vec<Func>,

    pub anns: Vec<Ann>,
    pub cvs: Vec<Cv>,
    pub res: Vec<Str>,
    pub notes: Vec<(u32, Str)>,
    pub hists: Vec<Hist>,

    pub id: Str,
    pub disp: Str,
    pub sbo: u32,
    pub ann: u32,
    /// Where to go on with the numbers of `_J0`, `_E0`, `_con0`, `_objective0`.
    pub next_number: [u32; 4],
    /// The variable `default_compartment` if there is one, or NONE.
    pub explicit_default: u32,
    /// Something has the name of a unit that Antimony added: not for us.
    pub unit_clash: bool,

    pub by_type: [Vec<u32>; 11],
    pub need_default: bool,
    /// Sorted by reaction.
    pub modifiers: Vec<Modifier>,
    /// Per species: symbol of its substance units, or NONE.
    pub subst_units: Vec<u32>,
    pub redirects: Vec<(u32, u32)>,
    pub canon: Vec<Option<UnitDef>>,
    pub fbc: crate::fbc::Fbc,

    // Only for models read from SBML.
    pub x: crate::xml::Xml,
    pub sb: crate::sbml::Sbml,
    pub scratch: Vec<u8>,
    pub md: Vec<u8>,
    /// Workers of `split`, kept for their buffers.
    pub pool: Vec<Model>,
    /// Not to have workers, as what they found did not fit together.
    pub alone: bool,
    pub ahead: Ahead,
}

impl Model {
    /// Empties the model but keeps its buffers. Gives whether the text has
    /// carriage returns.
    pub fn reset(&mut self, text: &[u8]) -> R<bool> {
        if text.len() > 1 << 30 {
            bail!();
        }
        let (other, cr) = self.src.set(text);
        self.not_ascii = other;
        if other && std::str::from_utf8(text).is_err() {
            bail!();
        }
        self.n = text.len();
        self.extra.clear();
        self.html.clear();
        self.written.clear();
        self.early_notes.clear();
        self.pos = 0;
        self.ntok = 0;
        self.depth = 0;
        self.clear_symbols();
        self.ahead = Ahead::default();
        self.nodes.clear();
        self.fvars.clear();
        self.unit_syms.clear();
        self.in_func = None;
        self.vars.clear();
        self.rates.clear();
        self.parts.clear();
        self.rxns.clear();
        self.events.clear();
        self.asgs.clear();
        self.units.clear();
        self.funcs.clear();
        self.anns.clear();
        self.cvs.clear();
        self.res.clear();
        self.notes.clear();
        self.hists.clear();
        self.id = Str::default();
        self.disp = Str::default();
        self.sbo = 0;
        self.ann = NONE;
        self.next_number = [0; 4];
        self.fbc.clear();
        self.explicit_default = NONE;
        self.unit_clash = false;
        for l in &mut self.by_type {
            l.clear();
        }
        self.need_default = false;
        self.modifiers.clear();
        self.subst_units.clear();
        self.redirects.clear();
        self.canon.clear();
        Ok(cr)
    }

    pub fn clear_symbols(&mut self) {
        if self.table.len() > 1024 || self.table.is_empty() {
            self.table = vec![0; 256];
        } else {
            self.table.fill(0);
        }
        self.syms.clear();
    }

    #[inline(always)]
    pub fn b(&self, s: Str) -> &[u8] {
        let o = (s.off & !EXTRA) as usize;
        let from: &[u8] = if s.off & EXTRA != 0 { &self.extra } else { &self.src };
        &from[o..o + s.len as usize]
    }

    /// Keeps `t` for as long as the model lives.
    pub fn keep(&mut self, t: &[u8]) -> Str {
        let off = self.extra.len() as u32 | EXTRA;
        self.extra.extend_from_slice(t);
        Str { off, len: t.len() as u32 }
    }

    #[inline(always)]
    pub fn sym_name(&self, s: u32) -> &[u8] {
        self.b(self.syms[s as usize].name)
    }

    #[inline(always)]
    pub fn var_name(&self, v: u32) -> &[u8] {
        self.sym_name(self.vars[v as usize].sym)
    }

    /// The symbol for a name, added if it is new.
    pub fn intern(&mut self, name: Str) -> u32 {
        // The kind is found out only if the name is new.
        self.intern_known(Sym { name, hash: hash(self.b(name)), kind: 0, arg: 0, qual: 0xff, var: NONE })
    }

    /// The same for a symbol of another model, whose hash and kind are known.
    #[inline(always)]
    pub fn intern_known(&mut self, new: Sym) -> u32 {
        let Sym { name, hash, .. } = new;
        let mut mask = self.table.len() - 1;
        let mut i = hash as usize & mask;
        loop {
            let e = self.table[i];
            if e == 0 {
                break;
            }
            let s = &self.syms[e as usize - 1];
            if s.hash == hash && same(self.b(s.name), self.b(name)) {
                return e - 1;
            }
            i = (i + 1) & mask;
        }
        if self.syms.len() * 2 >= self.table.len() {
            let mut t = vec![0u32; self.table.len() * 4];
            mask = t.len() - 1;
            for (k, s) in self.syms.iter().enumerate() {
                let mut j = s.hash as usize & mask;
                while t[j] != 0 {
                    j = (j + 1) & mask;
                }
                t[j] = k as u32 + 1;
            }
            self.table = t;
            i = hash as usize & mask;
            while self.table[i] != 0 {
                i = (i + 1) & mask;
            }
        }
        let mut new = new;
        if new.kind == 0 {
            (new.kind, new.arg) = crate::lex::classify(self.b(name));
        }
        self.syms.push(new);
        self.table[i] = self.syms.len() as u32;
        self.syms.len() as u32 - 1
    }

    pub fn intern_new(&mut self, name: &[u8]) -> u32 {
        // A name that exists already must not leave a copy behind.
        let keep = self.extra.len();
        let s = self.keep(name);
        let count = self.syms.len();
        let id = self.intern(s);
        if self.syms.len() == count {
            self.extra.truncate(keep);
        }
        id
    }

    /// Gives a symbol a name that none has yet. The old one is free again.
    pub fn rename(&mut self, s: u32, name: &[u8]) -> R<()> {
        let new = self.syms.len() as u32;
        if self.intern_new(name) != new || self.syms[new as usize].kind != T_WORD {
            bail!();
        }
        let x = self.syms.pop().unwrap();
        let mask = self.table.len() - 1;
        let mut i = x.hash as usize & mask;
        while self.table[i] != new + 1 {
            i = (i + 1) & mask;
        }
        self.table[i] = s + 1;
        self.syms[s as usize] = Sym { qual: self.syms[s as usize].qual, var: self.syms[s as usize].var, ..x };
        Ok(())
    }
}

/// Where the first byte from `i` on is for which `f` holds, or the length. `f`
/// has no branches, so that many are looked at at once.
#[inline(always)]
pub fn find(b: &[u8], mut i: usize, f: impl Fn(u8) -> bool) -> usize {
    while let Some(c) = b.get(i..i + 16) {
        if c.iter().fold(false, |o, c| o | f(*c)) {
            break;
        }
        i += 16;
    }
    while i < b.len() && !f(b[i]) {
        i += 1;
    }
    i
}

/// `a == b` without a call, for the short texts that are compared all the time.
#[inline(always)]
pub fn same(a: &[u8], b: &[u8]) -> bool {
    let n = a.len();
    if n != b.len() {
        return false;
    }
    if n < 8 {
        return a.iter().zip(b).all(|(x, y)| x == y);
    }
    let word = |t: &[u8], i: usize| u64::from_le_bytes(t[i..i + 8].try_into().unwrap());
    let mut i = 0;
    while i + 8 < n {
        if word(a, i) != word(b, i) {
            return false;
        }
        i += 8;
    }
    word(a, n - 8) == word(b, n - 8)
}

#[inline(always)]
pub fn hash(b: &[u8]) -> u32 {
    (hash64(b) >> 32) as u32
}

#[inline(always)]
pub fn hash64(b: &[u8]) -> u64 {
    let mut h = b.len() as u64;
    let mut c = b.chunks_exact(8);
    for w in &mut c {
        h = (h ^ u64::from_le_bytes(w.try_into().unwrap())).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        h ^= h >> 29;
    }
    let r = c.remainder();
    let mut w = 0u64;
    for (i, x) in r.iter().enumerate() {
        w |= (*x as u64) << (8 * i);
    }
    (h ^ w).wrapping_mul(0x9e37_79b9_7f4a_7c15)
}
