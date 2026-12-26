//! Unit definitions. Follows `unitdef.cpp`, including how it makes up names.

use crate::bail;
use crate::lex::*;
use crate::model::*;
use crate::num::fmt_g;

/// The unit kinds of SBML Level 3, without the aliases that Antimony renames.
const KINDS: &[&[u8]] = &[
    b"ampere", b"avogadro", b"becquerel", b"candela", b"coulomb", b"dimensionless", b"farad", b"gram", b"gray",
    b"henry", b"hertz", b"item", b"joule", b"katal", b"kelvin", b"kilogram", b"litre", b"lumen", b"lux",
    b"metre", b"mole", b"newton", b"ohm", b"pascal", b"radian", b"second", b"siemens", b"sievert",
    b"steradian", b"tesla", b"volt", b"watt", b"weber",
];

pub fn is_kind(b: &[u8]) -> bool {
    KINDS.contains(&b)
}

/// Whether libSBML does not allow it as the id of a unit, or may not: it takes
/// `Mole` for `mole` there.
pub fn like_kind(b: &[u8]) -> bool {
    let more: [&[u8]; 3] = [b"meter", b"liter", b"celsius"];
    KINDS.iter().chain(&more).any(|k| k.eq_ignore_ascii_case(b))
}

/// The unit names that Antimony never writes as a definition.
pub fn is_builtin(b: &[u8]) -> bool {
    matches!(b, b"litre" | b"mole" | b"second" | b"item" | b"meter")
}

pub const MODEL_UNITS: [&[u8]; 6] = [b"substance", b"volume", b"area", b"length", b"time_unit", b"extent"];

pub fn fixed_name(b: &[u8]) -> Vec<u8> {
    let has = |w: &[u8]| b.windows(w.len()).any(|x| x == w);
    let mut n = b.len();
    if n > 2 && b[n - 1] == b's' && b[n - 2] != b'_' && b != b"dimensionless" && !has(b"siemens") && !has(b"per_nM") {
        n -= 1;
    }
    match &b[..n] {
        b"meter" => b"metre".to_vec(),
        b"liter" => b"litre".to_vec(),
        b"time" => b"time_unit".to_vec(),
        x => x.to_vec(),
    }
}

/// Written the way C++ streams write a double.
fn short(v: f64) -> String {
    fmt_g(v, 6)
}

impl UnitDef {
    fn times(&mut self, o: &UnitDef) {
        self.name.push(b'_');
        self.name.extend_from_slice(&o.name);
        self.auto = true;
        self.el.extend_from_slice(&o.el);
    }

    pub fn per(&mut self, o: &UnitDef) {
        self.name.extend_from_slice(b"_per_");
        self.name.extend_from_slice(&o.name);
        self.auto = true;
        self.el.extend(o.el.iter().map(|e| Elem { exp: -e.exp, ..*e }));
    }

    fn raise(&mut self, p: f64) {
        self.name.extend_from_slice(short(p).as_bytes());
        self.auto = true;
        for e in &mut self.el {
            e.exp *= p;
        }
    }

    fn scale(&mut self, by: f64) -> R<()> {
        let mut name = format!("_{}_", short(by)).into_bytes();
        name.extend_from_slice(&self.name);
        self.name = name;
        self.auto = true;
        let e = &mut self.el[0];
        let m = by.powf(1.0 / e.exp) * e.mult * 10f64.powf(e.scale as f64);
        if !(m > 0.0 && m.is_finite()) {
            bail!();
        }
        e.scale = m.log10().floor() as i64;
        e.mult = m / 10f64.powf(e.scale as f64);
        Ok(())
    }

    fn invert(&mut self) {
        let mut name = b"inv_".to_vec();
        name.extend_from_slice(&self.name);
        self.name = name;
        for e in &mut self.el {
            e.exp = -e.exp;
        }
    }

    pub fn reduce(&mut self) {
        let el = &mut self.el;
        if el.len() <= 2 {
            return;
        }
        let mut i = 0;
        while i < el.len() {
            let a = el[i];
            let twin = (i + 1..el.len()).find(|j| el[*j] == Elem { exp: -a.exp, ..a });
            if let Some(j) = twin {
                el.remove(j);
                el.remove(i);
                // As in C++, the search goes on from the second element.
                i = 0;
            }
            i += 1;
        }
    }

    pub fn same_elements(&self, o: &UnitDef) -> bool {
        self.el.iter().all(|e| o.el.contains(e)) && o.el.iter().all(|e| self.el.contains(e))
    }

    /// Just one plain unit kind, which is then given.
    pub fn sole(&self) -> Option<u32> {
        match self.el[..] {
            [Elem { kind, exp, mult, scale }] if exp == 1.0 && mult == 1.0 && scale == 0 => Some(kind),
            _ => None,
        }
    }
}

impl Model {
    pub fn fixed_unit(&mut self, sym: u32) -> u32 {
        let name = fixed_name(self.sym_name(sym));
        if name == self.sym_name(sym) {
            return sym;
        }
        self.intern_new(&name)
    }

    fn named_unit(&mut self, sym: u32) -> UnitDef {
        let kind = self.fixed_unit(sym);
        UnitDef {
            name: self.sym_name(kind).to_vec(),
            auto: false,
            el: vec![Elem { kind, exp: 1.0, mult: 1.0, scale: 0 }],
        }
    }

    /// The index in `units` of the definition of a unit variable.
    pub fn unit_index(&mut self, v: u32) -> usize {
        if self.vars[v as usize].px == NONE {
            let u = self.named_unit(self.vars[v as usize].sym);
            self.units.push(u);
            self.vars[v as usize].px = self.units.len() as u32 - 1;
        }
        self.vars[v as usize].px as usize
    }

    fn unit_number(&self, n: u32) -> R<Option<f64>> {
        let d = self.nodes[n as usize];
        match d.op {
            N_INT | N_REAL | N_E => {
                let t = std::str::from_utf8(self.b(Str { off: d.a, len: d.b })).unwrap();
                // libSBML keeps the two parts of `46e-25` and multiplies them.
                let v: f64 = match t.split_once(['e', 'E']) {
                    Some((m, e)) => m.parse::<f64>().unwrap() * 10f64.powf(e.parse().unwrap()),
                    None => t.parse().unwrap(),
                };
                // An integer has no negative zero.
                Ok(Some(if d.neg && (v != 0.0 || d.op != N_INT) { -v } else { v }))
            }
            N_RAT | N_INF | N_NAN => bail!(),
            _ => Ok(None),
        }
    }

    /// The units that a formula of units stands for. None for a bare number.
    pub fn unit_from(&mut self, n: u32) -> R<Option<UnitDef>> {
        if self.unit_number(n)?.is_some() {
            return Ok(None);
        }
        let d = self.nodes[n as usize];
        match d.op {
            N_NAME => Ok(Some(self.named_unit(d.a))),
            N_UNITS => {
                let v = match self.unit_number(d.a)? {
                    Some(v) => v,
                    None => bail!(),
                };
                let mut u = self.named_unit(d.b);
                u.scale(v)?;
                Ok(Some(u))
            }
            N_TIMES => {
                let mut kids = Vec::new();
                let mut c = d.a;
                for _ in 0..d.n {
                    kids.push(c);
                    c = self.nodes[c as usize].next;
                }
                self.unit_product(&kids)
            }
            N_DIV => {
                let (a, b) = (self.unit_from(d.a)?, self.unit_from(d.b)?);
                match (a, b) {
                    (Some(mut a), Some(b)) => {
                        a.per(&b);
                        Ok(Some(a))
                    }
                    (Some(mut a), None) => {
                        a.scale(1.0 / self.unit_number(d.b)?.unwrap())?;
                        Ok(Some(a))
                    }
                    (None, Some(mut b)) => {
                        b.invert();
                        b.scale(self.unit_number(d.a)?.unwrap())?;
                        Ok(Some(b))
                    }
                    _ => bail!(),
                }
            }
            N_POW => {
                let u = self.unit_from(d.a)?;
                match (u, self.unit_number(d.b)?) {
                    (Some(mut u), Some(p)) => {
                        u.raise(p);
                        Ok(Some(u))
                    }
                    _ => bail!(),
                }
            }
            _ => bail!(),
        }
    }

    fn unit_product(&mut self, kids: &[u32]) -> R<Option<UnitDef>> {
        if kids.len() == 1 {
            return self.unit_from(kids[0]);
        }
        let (a, b) = (self.unit_from(kids[0])?, self.unit_from(kids[1])?);
        let mut u = match (a, b) {
            (Some(mut a), Some(b)) => {
                a.times(&b);
                a
            }
            (Some(mut a), None) => {
                a.scale(self.unit_number(kids[1])?.unwrap())?;
                a
            }
            (None, Some(mut b)) => {
                b.scale(self.unit_number(kids[0])?.unwrap())?;
                b
            }
            (None, None) => {
                let s = self.intern_new(b"dimensionless");
                let mut u = self.named_unit(s);
                u.scale(self.unit_number(kids[0])?.unwrap())?;
                u.scale(self.unit_number(kids[1])?.unwrap())?;
                u
            }
        };
        if kids.len() > 2 {
            if let Some(rest) = self.unit_product(&kids[2..])? {
                u.times(&rest);
            }
        }
        Ok(Some(u))
    }

    /// `Module::AddOrFindUnitDef`
    pub fn find_unit(&mut self, u: UnitDef) -> R<u32> {
        let matches = |m: &UnitDef| {
            (u.auto || u.name == m.name) && u.same_elements(m) || (!m.auto && u.auto && u.same_elements(m))
        };
        let sym = self.intern_new(&u.name);
        let v = self.syms[sym as usize].var;
        if v != NONE && self.vars[v as usize].ty == Ty::Unit {
            let i = self.unit_index(v);
            if matches(&self.units[i]) {
                return Ok(v);
            }
        }
        for v in 0..self.vars.len() as u32 {
            if self.vars[v as usize].ty == Ty::Unit {
                let i = self.unit_index(v);
                if matches(&self.units[i]) {
                    return Ok(v);
                }
            }
        }
        const DEFAULTS: [(&[u8], &[u8], f64); 6] = [
            (b"substance", b"mole", 1.0),
            (b"volume", b"litre", 1.0),
            (b"area", b"metre", 2.0),
            (b"length", b"metre", 1.0),
            (b"time_unit", b"second", 1.0),
            (b"extent", b"item", 1.0),
        ];
        if let [Elem { kind, exp, mult, scale }] = u.el[..] {
            if mult == 1.0 && scale == 0 {
                for (name, k, e) in DEFAULTS {
                    let known = self.sym_name(kind) == k && e == exp;
                    if known && (u.auto || u.name == name) {
                        let s = self.intern_new(name);
                        if self.syms[s as usize].var != NONE {
                            bail!();
                        }
                        return Ok(self.push_default_unit(s, kind, exp));
                    }
                }
            }
        }
        // A factor such as 0.5 makes for a name that SBML does not allow, and
        // Antimony takes the last `s` off one.
        if fixed_name(&u.name) != u.name || self.syms[sym as usize].kind != T_WORD || !u.name.iter().all(|c| CLS[*c as usize] != 0) {
            bail!();
        }
        let v = self.var(sym);
        self.set_type(v, Ty::Unit)?;
        let i = self.unit_index(v);
        self.units[i] = UnitDef { name: u.name.clone(), auto: false, el: u.el.clone() };
        for e in &u.el {
            let k = self.var(e.kind);
            self.set_type(k, Ty::Unit)?;
        }
        Ok(v)
    }

    /// The definition in terms of SBML's unit kinds alone.
    pub fn canonical_unit(&mut self, v: u32, used: &mut Vec<u32>) -> R<UnitDef> {
        let i = self.unit_index(v);
        let u = self.units[i].clone();
        if u.el.iter().all(|e| is_kind(self.sym_name(e.kind))) {
            return Ok(u);
        }
        let mut out = UnitDef { name: u.name.clone(), auto: false, el: Vec::new() };
        for e in &u.el {
            if is_kind(self.sym_name(e.kind)) {
                out.el.push(*e);
                continue;
            }
            // C++ takes a unit that it meets twice for a loop.
            let w = self.syms[e.kind as usize].var;
            if used.contains(&w) || w == NONE || w == v || self.vars[w as usize].ty != Ty::Unit {
                bail!();
            }
            used.push(w);
            let mut c = self.canonical_unit(w, used)?;
            c.scale(e.mult)?;
            c.scale(10f64.powf(e.scale as f64))?;
            c.raise(e.exp);
            out.times(&c);
        }
        Ok(out)
    }
}
