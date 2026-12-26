//! Writes a model read from SBML as Antimony, like `Module::GetAntimony`.

use crate::lex::*;
use crate::mathml::NAMES;
use crate::model::*;
use crate::num::fmt_g;
use crate::parse::Q_BIOL;
use crate::sbml::{Info, Term};
use crate::split::{self, Pieces};
use crate::units::is_kind;
use std::ops::Range;

struct Writer<'a> {
    m: &'a Model,
    o: Vec<u8>,
    /// What lines begin with.
    indent: &'static str,
    /// Where the title that was written last is.
    title: Range<usize>,
    /// What comes before `o`.
    done: Pieces,
}

/// Writes some of the items of a section. Its title comes before the first line
/// that needs one.
type Section<'a> = fn(&mut Writer<'a>, Range<usize>);

macro_rules! put {
    ($w:expr, $($part:expr),*) => {{ $( $w.o.extend_from_slice($part.as_ref()); )* }};
}

/// Lines of names that end soon after the 71st character.
struct Columns {
    kind: &'static str,
    /// Where the current line starts, or 0 if there is none.
    line: usize,
}

pub fn write(m: &Model, out: Vec<u8>) -> Pieces {
    // Antimony gives the model this name if it has none, and then no block.
    let indent = if m.b(m.id) == b"__main" { "" } else { "  " };
    let mut w = Writer { m, o: out, indent, title: 0..0, done: Pieces::default() };
    w.model();
    w.done.push(w.o, 0..0);
    w.done
}

/// How tightly an operation binds.
fn precedence(op: u8, n: u16) -> u8 {
    match op {
        N_POW => 7,
        N_NOT => 6,
        N_MINUS if n == 1 => 6,
        N_TIMES | N_DIV | N_MOD => 5,
        N_PLUS | N_MINUS => 4,
        N_EQ..=N_GE => 3,
        N_AND | N_OR => 2,
        _ => 8,
    }
}

/// Six digits if that is all there is, and otherwise as many as a double has.
fn exact(v: f64) -> String {
    let (brief, full) = (fmt_g(v, 6), fmt_g(v, 15));
    if brief.parse::<f64>() == full.parse::<f64>() { brief } else { full }
}

impl<'a> Writer<'a> {
    fn name(&mut self, v: u32) {
        let m = self.m;
        put!(self, m.var_name(v));
    }

    /// The name that annotations use.
    fn full_name(&mut self, v: u32) {
        self.name(v);
        if self.m.vars[v as usize].ty == Ty::Genes {
            put!(self, b"-gpa");
        }
    }

    fn column(&mut self, c: &mut Columns, item: impl FnOnce(&mut Self)) {
        if c.line != 0 && self.o.len() - c.line > 71 {
            put!(self, b";\n");
            c.line = 0;
        }
        if c.line == 0 {
            c.line = self.o.len();
            put!(self, self.indent, c.kind, b" ");
        } else {
            put!(self, b", ");
        }
        item(self);
    }

    fn end_columns(&mut self, c: Columns) {
        if c.line != 0 {
            put!(self, b";\n");
        }
    }

    /// The variables for which `f` holds.
    fn vars(&self, f: impl Fn(&Var) -> bool + 'a) -> impl Iterator<Item = (u32, Var)> + 'a {
        self.some_vars(0..self.m.vars.len(), f)
    }

    fn some_vars(&self, i: Range<usize>, f: impl Fn(&Var) -> bool + 'a) -> impl Iterator<Item = (u32, Var)> + 'a {
        let from = i.start;
        let m: &'a Model = self.m;
        m.vars[i].iter().enumerate().filter(move |(_, x)| f(x)).map(move |(i, x)| ((from + i) as u32, *x))
    }

    fn title(&mut self, open: &mut bool, name: &str) {
        if !*open {
            *open = true;
            let from = self.o.len();
            put!(self, b"\n", self.indent, b"// ", name, b":\n");
            self.title = from..self.o.len();
        }
    }

    fn model(&mut self) {
        let m = self.m;
        if !m.sb.claims.is_empty() {
            put!(self, b"\n// Warnings from automatic translation:\n");
            for (sp, rxn) in &m.sb.claims {
                put!(self, b"//    An interaction was declared that claims ");
                self.name(*sp);
                put!(self, b" modifies ");
                self.name(*rxn);
                put!(self, b", but ");
                self.name(*sp);
                put!(self, b" does not appear in ");
                self.name(*rxn);
                put!(self, b"'s kinetic law.\n");
            }
            put!(self, b"\n");
        }
        let start = self.o.len();
        if !self.indent.is_empty() {
            put!(self, b"model *", m.b(m.id), b"()\n");
        }
        let vars = m.vars.len();
        let sections: [(usize, Section); 18] = [
            (0, Self::places),
            (0, Self::rules),
            (m.rxns.len(), Self::reactions),
            (0, Self::interactions),
            (0, Self::fbc_and_events),
            (vars, Self::values::<0>),
            (vars, Self::values::<1>),
            (vars, Self::values::<2>),
            (vars, Self::values::<3>),
            (vars, Self::values::<4>),
            (vars, Self::values::<5>),
            (0, Self::declarations),
            (0, Self::units),
            (vars, Self::shown_names),
            (vars, Self::sbo_terms),
            (vars, Self::cv_terms),
            (0, Self::about_model),
            (vars, Self::notes),
        ];
        match split::sections(m.n, 192, sections.iter().map(|s| s.0)) {
            None => {
                for (n, write) in sections {
                    write(self, 0..n);
                }
                if self.o.get(start) == Some(&b'\n') {
                    // The line above the first title.
                    self.o.remove(start);
                }
            }
            Some(parts) => {
                let texts = split::each(m.n, parts.len(), |i| {
                    let (section, items) = parts[i].clone();
                    let mut w = Writer { m, o: Vec::new(), indent: self.indent, title: 0..0, done: Pieces::default() };
                    sections[section].1(&mut w, items);
                    (section, w.o, w.title)
                });
                let first = self.o.len() == start;
                self.done.push(std::mem::take(&mut self.o), 0..0);
                let mut texts = texts.into_iter().filter(|t| !t.1.is_empty()).peekable();
                if let Some((_, text, _)) = texts.peek_mut().filter(|t| first && t.1[0] == b'\n') {
                    text.remove(0);
                }
                let mut titled = usize::MAX;
                for (section, text, title) in texts {
                    // Only the first in a section stays.
                    let again = titled == section;
                    if !title.is_empty() {
                        titled = section;
                    }
                    self.done.push(text, if again { title } else { 0..0 });
                }
            }
        }
        if self.indent.is_empty() {
            return;
        }
        put!(self, b"end\n");
        if m.disp.len > 0 {
            put!(self, b"\n", m.b(m.id), b" is \"", m.b(m.disp), b"\"\n");
        }
    }

    fn places(&mut self, _: Range<usize>) {
        let mut open = false;
        for (kind, ty, subst) in [
            ("compartment", Ty::Comp, false),
            ("species", Ty::Spec, false),
            ("substanceOnly species", Ty::Spec, true),
        ] {
            let mut c = Columns { kind, line: 0 };
            for (v, x) in self.vars(|x| x.ty == ty && x.subst == subst) {
                self.title(&mut open, "Compartments and Species");
                self.column(&mut c, |w| {
                    if ty == Ty::Spec && x.cn == Cn::Const {
                        w.o.push(b'$');
                    }
                    w.name(v);
                    if x.comp != NONE {
                        put!(w, b" in ");
                        w.name(x.comp);
                    }
                });
            }
            self.end_columns(c);
        }
    }

    fn rules(&mut self, _: Range<usize>) {
        for (ft, name, sign) in [(FT::Assign, "Assignment Rules", " := "), (FT::Rate, "Rate Rules", "' = ")] {
            let mut open = false;
            for (v, x) in self.vars(|x| x.ft == ft) {
                self.title(&mut open, name);
                put!(self, self.indent);
                self.name(v);
                put!(self, sign);
                let m = self.m;
                self.formula(if ft == FT::Rate { &m.rates[x.rate as usize] } else { &x.val });
                put!(self, b";\n");
            }
        }
    }

    fn reactions(&mut self, items: Range<usize>) {
        let m = self.m;
        let mut open = false;
        for r in &m.rxns[items] {
            self.title(&mut open, "Reactions");
            put!(self, self.indent);
            self.name(r.var);
            let comp = m.vars[r.var as usize].comp;
            if comp != NONE {
                put!(self, b" in ");
                self.name(comp);
            }
            put!(self, b": ");
            self.side(r.p0, r.left);
            put!(self, if r.arrow == Arrow::Reversible { " -> " } else { " => " });
            self.side(r.left, r.right);
            put!(self, b"; ");
            if r.kl.kind != FK::Empty {
                self.node(r.kl.root);
            }
            put!(self, b";\n");
        }
    }

    fn interactions(&mut self, _: Range<usize>) {
        let m = self.m;
        let mut open = false;
        for (v, x) in self.vars(|x| x.ty == Ty::Int) {
            self.title(&mut open, "Interactions");
            let (sp, rxn, arrow) = m.sb.inters[x.px as usize];
            put!(self, self.indent);
            self.name(v);
            put!(self, b": ");
            self.species(m.vars[sp as usize].sym);
            put!(self, match arrow {
                Arrow::Inhibits => " -| ",
                Arrow::Activates => " -o ",
                _ => " -( ",
            });
            self.name(rxn);
            put!(self, b"; ;\n");
        }
    }

    fn species(&mut self, sym: u32) {
        let m = self.m;
        if m.vars[m.syms[sym as usize].var as usize].cn == Cn::Const {
            self.o.push(b'$');
        }
        put!(self, m.sym_name(sym));
    }

    fn side(&mut self, from: u32, to: u32) {
        let m = self.m;
        for (i, r) in m.sb.refs[from as usize..to as usize].iter().enumerate() {
            if i > 0 {
                put!(self, b" + ");
            }
            let t = m.b(r.num.s);
            if r.num.set && t != b"1" {
                if t.len() <= 6 {
                    put!(self, t);
                } else {
                    put!(self, fmt_g(std::str::from_utf8(t).unwrap().parse().unwrap(), 6));
                }
                self.o.push(b' ');
            }
            self.species(r.sp);
        }
    }

    fn fbc_and_events(&mut self, _: Range<usize>) {
        let m = self.m;
        if let Some((o, max)) = m.sb.objective {
            put!(self, b"\n", self.indent, b"// The objective function (for FBC analysis):\n", self.indent, m.sym_name(o.id));
            put!(self, if max { ": maximize " } else { ": minimize " });
            for (i, (rxn, c)) in m.sb.fluxes.iter().enumerate() {
                if i > 0 {
                    put!(self, b" + ");
                }
                if c.neg || m.b(c.s) != b"1" {
                    if c.neg {
                        self.o.push(b'-');
                    }
                    put!(self, m.b(c.s), b"*");
                }
                put!(self, m.sym_name(*rxn));
            }
            put!(self, b";\n");
        }
        let mut open = false;
        for (v, x) in self.vars(|x| x.ty == Ty::Evt) {
            self.title(&mut open, "Events");
            let e = &m.events[x.px as usize];
            put!(self, self.indent);
            self.name(v);
            put!(self, b": at ");
            if e.delay.kind != FK::Empty {
                self.node(e.delay.root);
                put!(self, b" after ");
            }
            self.node(e.trig.root);
            if e.prio.kind != FK::Empty {
                put!(self, b", priority = ");
                self.node(e.prio.root);
            }
            if !e.init {
                put!(self, b", t0=false");
            }
            if !e.persist {
                put!(self, b", persistent=false");
            }
            if !e.from_trig {
                put!(self, b", fromTrigger=false");
            }
            for (i, (t, f)) in m.asgs[e.a0 as usize..e.a1 as usize].iter().enumerate() {
                put!(self, if i == 0 { ": " } else { ", " });
                self.name(*t);
                put!(self, b" = ");
                self.node(f.root);
            }
            put!(self, b";\n");
        }
        let mut open = false;
        for (v, x) in self.vars(|x| x.ty == Ty::Con) {
            self.title(&mut open, "Constraints");
            let r = &m.rxns[x.px as usize];
            put!(self, self.indent, b"constraint ");
            self.name(v);
            put!(self, b"_fluxBounds: ", m.sym_name(r.bounds[0]), b" <= ");
            self.name(v);
            put!(self, b" <= ", m.sym_name(r.bounds[1]), b"\n");
        }
        let mut open = false;
        let mut c = Columns { kind: "geneProduct", line: 0 };
        for (v, _) in self.vars(|x| x.ty == Ty::Gene) {
            self.title(&mut open, "Gene Products");
            self.column(&mut c, |w| w.name(v));
        }
        self.end_columns(c);
    }

    fn values<const LIST: usize>(&mut self, items: Range<usize>) {
        const LISTS: [(&str, &[Ty], &str); 6] = [
            ("Species initializations", &[Ty::Spec], ""),
            ("Compartment initializations", &[Ty::Comp], ""),
            ("Variable initializations", &[Ty::Undef, Ty::Form, Ty::Stoi], ""),
            ("Gene product associations", &[Ty::Genes], ".geneProductAssociation"),
            ("Species charges", &[Ty::Charge], ".charge"),
            ("Gene product associated species", &[Ty::Gene], ".associatedSpecies"),
        ];
        let (title, types, suffix) = LISTS[LIST];
        let mut open = false;
        for (v, x) in self.some_vars(items, |x| types.contains(&x.ty)) {
            if x.ft != FT::Assign && (x.val.kind != FK::Empty || suffix.is_empty()) {
                self.title(&mut open, title);
                put!(self, self.indent);
                self.name(v);
                put!(self, suffix, b" = ");
                self.formula(&x.val);
                put!(self, b";\n");
            }
            if x.unit != NONE {
                put!(self, self.indent);
                self.name(v);
                put!(self, b" has ");
                self.name(x.unit);
                put!(self, b";\n");
            }
        }
    }

    fn declarations(&mut self, _: Range<usize>) {
        let mut open = false;
        for (kind, cn) in [("var", Cn::Var), ("const", Cn::Const)] {
            let mut c = Columns { kind, line: 0 };
            for (v, _) in self.vars(|x| x.cn == cn && !matches!(x.ty, Ty::Spec | Ty::Rxn)) {
                self.title(&mut open, "Other declarations");
                self.column(&mut c, |w| w.name(v));
            }
            self.end_columns(c);
        }
    }

    fn units(&mut self, _: Range<usize>) {
        let m = self.m;
        let mut open = false;
        for (v, x) in self.vars(|x| x.ty == Ty::Unit) {
            if x.px == NONE {
                // Just a kind of unit.
                continue;
            }
            let u = &m.units[x.px as usize];
            let own = m.var_name(v);
            if is_kind(own) && u.sole().is_some_and(|k| m.sym_name(k) == own) {
                continue;
            }
            self.title(&mut open, "Unit definitions");
            put!(self, self.indent, b"unit ", own, b" = ");
            let below = u.el.iter().filter(|e| e.exp <= 0.0).count();
            if below == u.el.len() {
                put!(self, b"1");
            }
            for (i, e) in u.el.iter().filter(|e| e.exp > 0.0).enumerate() {
                if i > 0 {
                    put!(self, b" * ");
                }
                self.unit(e, e.exp);
            }
            for (i, e) in u.el.iter().filter(|e| e.exp <= 0.0).enumerate() {
                put!(self, match (i, below) {
                    (0, 1) => " / ",
                    (0, _) => " / (",
                    _ => " * ",
                });
                self.unit(e, -e.exp);
            }
            put!(self, if below > 1 { ");\n" } else { ";\n" });
        }
    }

    fn unit(&mut self, e: &Elem, exp: f64) {
        let factor = e.mult != 1.0 || e.scale != 0;
        if factor && exp != 1.0 {
            self.o.push(b'(');
        }
        if factor {
            // The multiplier may have an exponent itself, which then includes the scale.
            let mult = exact(e.mult);
            match mult.split_once('e') {
                Some((m, x)) if e.scale != 0 => put!(self, m, format!("e{}", x.parse::<i64>().unwrap() + e.scale)),
                _ if e.scale != 0 => put!(self, mult, format!("e{}", e.scale)),
                _ => put!(self, mult),
            }
            self.o.push(b' ');
        }
        put!(self, self.m.sym_name(e.kind));
        if exp != 1.0 {
            if factor {
                self.o.push(b')');
            }
            put!(self, b"^", exact(exp));
        }
    }

    // ---- what is said about things ----

    fn shown_names(&mut self, items: Range<usize>) {
        let m = self.m;
        let mut open = false;
        for (v, x) in self.some_vars(items, |x| x.disp.len > 0) {
            self.title(&mut open, "Display Names");
            put!(self, self.indent);
            self.name(v);
            put!(self, match x.ty {
                Ty::Chemical => ".formula",
                Ty::Genes => ".geneProductAssociation",
                _ => "",
            });
            put!(self, b" is \"");
            for (i, part) in m.b(x.disp).split(|c| *c == b'"').enumerate() {
                if i > 0 {
                    put!(self, b"&quot;");
                }
                put!(self, part);
            }
            put!(self, b"\";\n");
        }
    }

    fn sbo_terms(&mut self, items: Range<usize>) {
        let m = self.m;
        let mut open = false;
        for v in items.clone() {
            let x = &m.vars[v];
            let kl = if x.ty == Ty::Rxn { m.rxns[x.px as usize].sbo } else { 0 };
            for (sbo, of) in [(x.sbo, ".sboTerm = "), (kl, ".kineticLaw.sboTerm = ")] {
                if sbo != 0 {
                    self.title(&mut open, "SBO terms");
                    put!(self, self.indent);
                    self.full_name(v as u32);
                    put!(self, of, sbo.to_string(), b"\n");
                }
            }
        }
        if m.sbo != 0 && items.end == m.vars.len() {
            put!(self, b"\n", self.indent, b"model.sboTerm = ", m.sbo.to_string(), b"\n");
        }
    }

    fn info(&self, i: u32) -> Info {
        if i == NONE {
            Info::default()
        } else {
            self.m.sb.infos[i as usize]
        }
    }

    fn terms(&mut self, i: Info, open: &mut bool, title: bool, name: impl Fn(&mut Self)) {
        const MODEL: [&str; 6] =
            ["model_source", "publication", "origin", "isInstanceOf", "hasInstance", "unknown_model_qual"];
        const BIOL: [&str; 14] = [
            "identity", "hasPart", "isPartOf", "isVersionOf", "hasVersion", "isHomologTo", "isDescribedBy",
            "isEncodedBy", "encodes", "occursIn", "hasProperty", "isPropertyOf", "hasTaxon", "unknown_biological_qual",
        ];
        let m = self.m;
        let all = &m.sb.terms[i.t0 as usize..i.t1 as usize];
        for biol in [false, true] {
            for t in all.iter().filter(|t| (t.qual >= Q_BIOL) == biol) {
                let Term { qual, r0, r1 } = *t;
                if title {
                    self.title(open, "CV terms");
                } else if !*open {
                    *open = true;
                    put!(self, b"\n");
                }
                let from = self.o.len();
                let term = if biol { BIOL[(qual - Q_BIOL) as usize] } else { MODEL[qual as usize] };
                // Antimony could not read them again.
                let start = if term.starts_with("unknown") { "//" } else { "" };
                put!(self, start, self.indent);
                name(self);
                self.o.push(b' ');
                put!(self, term);
                self.o.push(b' ');
                let column = self.o.len() - from;
                for (k, r) in m.res[r0 as usize..r1 as usize].iter().enumerate() {
                    if k > 0 {
                        put!(self, b",\n", start);
                        self.o.resize(self.o.len() + column - start.len(), b' ');
                    }
                    put!(self, b"\"", m.b(*r), b"\"");
                }
                put!(self, b"\n");
            }
        }
    }

    fn cv_terms(&mut self, items: Range<usize>) {
        let m = self.m;
        let mut open = false;
        for v in items {
            let i = m.sb.info_of[v];
            if i != NONE {
                self.terms(self.info(i), &mut open, true, |w| w.full_name(v as u32));
            }
            if m.vars[v].ty == Ty::Rxn {
                let i = m.sb.reactions[m.vars[v].px as usize].klo.info;
                if i != NONE {
                    self.terms(self.info(i), &mut open, true, |w| {
                        w.name(v as u32);
                        put!(w, b".kineticLaw");
                    });
                }
            }
        }
    }

    fn about_model(&mut self, _: Range<usize>) {
        let m = self.m;
        let mut open = false;
        self.terms(self.info(m.sb.model.unwrap().info), &mut open, false, |w| put!(w, b"model"));
        let h = match m.hists.first() {
            Some(h) => h,
            None => return,
        };
        put!(self, self.indent, b"model created \"", m.b(h.created), b"\"\n");
        for (i, d) in h.modified.iter().enumerate() {
            put!(self, if i == 0 { self.indent } else { ",\n" }, if i == 0 { "model modified \"" } else { "                 \"" });
            put!(self, m.b(*d), b"\"");
        }
        put!(self, b"\n");
        for (i, c) in h.creators.iter().enumerate() {
            for (what, s) in
                [("givenName", c.given), ("familyName", c.family), ("organization", c.org), ("email", c.email)]
            {
                if s.len > 0 {
                    put!(self, self.indent, format!("model creator{}.{what} ", i + 1));
                    self.quoted(m.b(s));
                }
            }
        }
    }

    /// `quoteText`, and the end of the line.
    fn quoted(&mut self, t: &[u8]) {
        if t.contains(&b'\n') {
            put!(self, b"```\n", t, b"\n```\n");
            return;
        }
        self.o.push(b'"');
        for c in t {
            if *c == b'"' {
                self.o.push(b'\\');
            }
            self.o.push(*c);
        }
        put!(self, b"\"\n");
    }

    fn notes(&mut self, items: Range<usize>) {
        let m = self.m;
        let mut open = false;
        let html = self.info(m.sb.model.unwrap().info).html;
        if html.len > 0 && items.start == 0 {
            self.note(html, &mut open, |w| put!(w, b"model"));
        }
        for v in items {
            let i = m.sb.info_of[v];
            if i != NONE {
                self.note(self.info(i).html, &mut open, |w| w.full_name(v as u32));
            }
        }
    }

    fn note(&mut self, s: Str, open: &mut bool, name: impl Fn(&mut Self)) {
        if s.off == 0 {
            return;
        }
        let m = self.m;
        let t = &m.html[s.off as usize..(s.off + s.len) as usize];
        self.title(open, "Notes");
        put!(self, self.indent);
        name(self);
        if t.iter().any(|c| matches!(c, b'\n' | b'"')) {
            put!(self, b" notes ```\n", t, b"\n```\n");
        } else {
            put!(self, b" notes \"", t, b"\"\n");
        }
    }

    // ---- formulas ----

    fn formula(&mut self, f: &Formula) {
        let m = self.m;
        match f.kind {
            FK::Empty => {}
            FK::General => self.node(f.root),
            _ => {
                if f.neg {
                    self.o.push(b'-');
                }
                put!(self, m.b(f.val));
                if f.kind != FK::Number {
                    self.o.push(if f.kind == FK::Over { b'/' } else { b'*' });
                    self.name(f.over);
                }
            }
        }
    }

    fn node(&mut self, id: u32) {
        let m = self.m;
        let n = &m.nodes[id as usize];
        match n.op {
            N_NAME => put!(self, m.sym_name(n.a)),
            N_INT | N_REAL => {
                if n.neg {
                    self.o.push(b'-');
                }
                put!(self, m.b(Str { off: n.a, len: n.b }));
            }
            N_TRUE => put!(self, b"true"),
            N_FALSE => put!(self, b"false"),
            N_PI => put!(self, b"pi"),
            N_EXPO => put!(self, b"exponentiale"),
            N_TIME => put!(self, b"time"),
            N_MINUS if n.n == 1 => {
                self.o.push(b'-');
                let at = self.o.len();
                self.child(n, n.a, true, true);
                // Antimony keeps `-o` for an arrow.
                if self.o.get(at) == Some(&b'o') {
                    self.o.insert(at, b' ');
                }
            }
            N_NOT => {
                self.o.push(b'!');
                self.child(n, n.a, true, true);
            }
            N_PLUS => self.infix(n, b" + "),
            N_TIMES => self.infix(n, b"*"),
            N_MINUS => self.infix(n, b" - "),
            N_DIV => self.infix(n, b"/"),
            N_MOD => self.infix(n, b"%"),
            N_POW => self.infix(n, b"^"),
            N_AND => self.infix(n, b" && "),
            N_OR => self.infix(n, b" || "),
            N_EQ => self.infix(n, b" == "),
            N_NEQ => self.infix(n, b"!= "),
            N_LT => self.infix(n, b" < "),
            N_LE => self.infix(n, b" <= "),
            N_GT => self.infix(n, b" > "),
            N_GE => self.infix(n, b" >= "),
            _ => {
                let mut c = n.a;
                let mut left = n.n;
                match n.op {
                    N_XOR => put!(self, b"xor"),
                    N_PIECEWISE => put!(self, b"piecewise"),
                    N_DELAY => put!(self, b"delay"),
                    N_LOG | N_ROOT => {
                        let k = &m.nodes[c as usize];
                        let usual: &[u8] = if n.op == N_LOG { b"10" } else { b"2" };
                        if k.op == N_INT && !k.neg && m.b(Str { off: k.a, len: k.b }) == usual {
                            put!(self, if n.op == N_LOG { "log10" } else { "sqrt" });
                            c = k.next;
                            left -= 1;
                        } else {
                            put!(self, if n.op == N_LOG { "log" } else { "root" });
                        }
                    }
                    _ => put!(self, NAMES[(n.op - N_ABS) as usize]),
                }
                self.o.push(b'(');
                for i in 0..left {
                    if i > 0 {
                        put!(self, b", ");
                    }
                    if n.op == N_XOR {
                        self.child(n, c, i == 0, i + 1 == left);
                    } else {
                        self.node(c);
                    }
                    c = m.nodes[c as usize].next;
                }
                self.o.push(b')');
            }
        }
    }

    fn infix(&mut self, n: &Node, sign: &[u8]) {
        let mut c = n.a;
        for i in 0..n.n {
            if i > 0 {
                put!(self, sign);
            }
            self.child(n, c, i == 0, i + 1 == n.n);
            c = self.m.nodes[c as usize].next;
        }
    }

    /// Writes a child of `p`, in parentheses where libSBML puts them.
    fn child(&mut self, p: &Node, c: u32, first: bool, last: bool) {
        let k = &self.m.nodes[c as usize];
        let (pp, cp) = (precedence(p.op, p.n), precedence(k.op, k.n));
        let unary = |n: &Node| n.op == N_NOT || (n.op == N_MINUS && n.n == 1);
        let logical = |op: u8| matches!(op, N_AND | N_OR | N_XOR | N_NOT | N_EQ..=N_GE | N_MOD);
        let minus = |n: &Node| n.op == N_MINUS && n.n == 1;
        // libSBML leaves these out, but `-1^2` is -(1^2), `a^b^c` is a^(b^c),
        // and Antimony cannot read `--1`.
        let needed = first && (minus(p) && (minus(k) || k.neg) || p.op == N_POW && (k.op == N_POW || k.neg));
        let grouped = if needed {
            true
        } else if cp == 8 {
            false
        } else if unary(p) && unary(k) && p.op != k.op {
            true
        } else if logical(p.op) {
            !last || (first && p.op != N_NOT) || !unary(k)
        } else if logical(k.op) && !unary(k) {
            true
        } else if pp < cp {
            false
        } else if pp == cp {
            !first || !(p.op == k.op && p.n == k.n || matches!(p.op, N_DIV | N_MINUS) || same_sum(p, k))
        } else if pp == 7 && cp == 6 {
            first
        } else {
            true
        };
        if grouped {
            self.o.push(b'(');
        }
        self.node(c);
        if grouped {
            self.o.push(b')');
        }
    }
}

/// Sums and products may have any number of parts.
fn same_sum(p: &Node, k: &Node) -> bool {
    p.op == k.op && matches!(p.op, N_PLUS | N_TIMES)
}
