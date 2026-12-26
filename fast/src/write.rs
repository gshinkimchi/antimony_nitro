//! The SBML document, laid out exactly as libSBML writes it.

use crate::lex::*;
use crate::model::*;
use crate::notes::escape;
use crate::num::fmt_g;
use crate::parse::Q_BIOL;
use crate::split::{self, Pieces};
use std::ops::Range;

const MODEL_QUALIFIERS: [&str; 5] = ["is", "isDescribedBy", "isDerivedFrom", "isInstanceOf", "hasInstance"];
const BIOL_QUALIFIERS: [&str; 13] = [
    "is", "hasPart", "isPartOf", "isVersionOf", "hasVersion", "isHomologTo", "isDescribedBy", "isEncodedBy",
    "encodes", "occursIn", "hasProperty", "isPropertyOf", "hasTaxon",
];

/// Elements for the operations from `N_PLUS` on.
const TAGS: [&[u8]; 47] = [
    b"<plus/>", b"<times/>", b"<minus/>", b"<divide/>", b"<power/>", b"<and/>", b"<or/>", b"<xor/>", b"<not/>",
    b"<eq/>", b"<neq/>", b"<lt/>", b"<leq/>", b"<gt/>", b"<geq/>", b"<abs/>", b"<arccos/>", b"<arccosh/>",
    b"<arccot/>", b"<arccoth/>", b"<arccsc/>", b"<arccsch/>", b"<arcsec/>", b"<arcsech/>", b"<arcsin/>",
    b"<arcsinh/>", b"<arctan/>", b"<arctanh/>", b"<ceiling/>", b"<cos/>", b"<cosh/>", b"<cot/>", b"<coth/>",
    b"<csc/>", b"<csch/>", b"<exp/>", b"<factorial/>", b"<floor/>", b"<sec/>", b"<sech/>", b"<sin/>",
    b"<sinh/>", b"<tan/>", b"<tanh/>", b"<ln/>", b"<max/>", b"<min/>",
];

struct Writer<'a> {
    m: &'a Model,
    o: Vec<u8>,
    /// What comes before `o`.
    done: Pieces,
}

macro_rules! put {
    ($w:expr, $($part:expr),*) => {{ $( $w.o.extend_from_slice($part.as_ref()); )* }};
}

fn yes(b: bool) -> &'static str {
    if b {
        "true"
    } else {
        "false"
    }
}

/// Writes some of the items of a section, and what is around them all with the
/// first and the last.
type Section<'a> = fn(&mut Writer<'a>, Range<usize>) -> R<()>;

/// Writes the model. `header` names the versions of the libraries.
pub fn write(m: &Model, header: &[u8], o: Vec<u8>) -> R<Pieces> {
    let mut w = Writer { m, o, done: Pieces::default() };
    w.document(header)?;
    w.done.push(w.o, 0..0);
    Ok(w.done)
}

impl<'a> Writer<'a> {
    #[inline(always)]
    fn line(&mut self, depth: usize) {
        const PAD: [u8; 65] = {
            let mut p = [b' '; 65];
            p[0] = b'\n';
            p
        };
        let n = 1 + 2 * depth;
        if n <= 65 {
            self.o.extend_from_slice(&PAD[..n]);
        } else {
            self.o.push(b'\n');
            self.o.resize(self.o.len() + n - 1, b' ');
        }
    }

    fn document(&mut self, header: &[u8]) -> R<()> {
        let m = self.m;
        put!(self, b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n", header, b"\n<sbml xmlns=\"http://www.sbml.org/sbml/level3/version2/core\"");
        if m.fbc.used {
            put!(self, b" xmlns:fbc=\"http://www.sbml.org/sbml/level3/version1/fbc/version3\" level=\"3\" version=\"2\" fbc:required=\"false\"");
        } else {
            put!(self, b" level=\"3\" version=\"2\"");
        }
        put!(self, b">\n  <model metaid=\"", m.b(m.id), b"\"");
        self.sbo(m.sbo);
        put!(self, b" id=\"", m.b(m.id), b"\"");
        self.display(m.disp);
        self.model_units();
        if m.fbc.used {
            put!(self, b" fbc:strict=\"", yes(m.fbc.strict), b"\"");
        }
        let from = self.o.len();
        self.o.push(b'>');
        self.about(m.ann, None, 2)?;
        let count = |t: Ty| m.by_type[t as usize].len();
        let sections: [(usize, Section); 11] = [
            (m.funcs.len(), Self::functions),
            (0, Self::unit_definitions),
            (0, Self::compartments),
            (count(Ty::Spec), Self::species),
            (count(Ty::Form) + count(Ty::Undef), Self::parameters),
            (0, Self::initial_assignments),
            (0, Self::rules),
            (count(Ty::Rxn), Self::reactions),
            (0, Self::events),
            (0, Self::objectives),
            (0, Self::gene_products),
        ];
        match split::sections(m.n, 96, sections.iter().map(|s| s.0)) {
            None => {
                for (n, write) in sections {
                    write(self, 0..n)?;
                }
            }
            Some(parts) => {
                let texts = split::each(m.n, parts.len(), |i| {
                    let (section, items) = parts[i].clone();
                    let mut w = Writer { m, o: Vec::new(), done: Pieces::default() };
                    sections[section].1(&mut w, items).map(|_| w.o)
                });
                let texts = texts.into_iter().collect::<R<Vec<_>>>()?;
                if texts.iter().any(|t| !t.is_empty()) {
                    self.done.push(std::mem::take(&mut self.o), 0..0);
                    texts.into_iter().for_each(|t| self.done.push(t, 0..0));
                }
            }
        }
        if self.o.len() == from + 1 {
            self.o.truncate(from);
            put!(self, b"/>\n</sbml>\n");
        } else {
            put!(self, b"\n  </model>\n</sbml>\n");
        }
        Ok(())
    }

    // ---- attributes ----

    fn has_annotation(&self, ann: u32) -> bool {
        if ann == NONE {
            return false;
        }
        let a = &self.m.anns[ann as usize];
        a.model.0 != NONE || a.biol.0 != NONE || a.hist != NONE || a.html.len > 0
    }

    /// `metaid` and `sboTerm`
    #[inline]
    fn meta(&mut self, name: &[u8], ann: u32, sbo: u32) {
        if self.has_annotation(ann) {
            put!(self, b" metaid=\"", self.m.b(self.m.id), b".", name, b"\"");
        }
        self.sbo(sbo);
    }

    fn sbo(&mut self, n: u32) {
        if n != 0 {
            let mut d = *b" sboTerm=\"SBO:0000000\"";
            let mut n = n;
            let mut i = 20;
            while n > 0 {
                d[i] = b'0' + (n % 10) as u8;
                n /= 10;
                i -= 1;
            }
            put!(self, d);
        }
    }

    #[inline]
    fn display(&mut self, s: Str) {
        if s.len > 0 {
            put!(self, b" name=\"");
            escape(self.m.b(s), &mut self.o);
            self.o.push(b'"');
        }
    }

    #[inline]
    fn value(&mut self, name: &[u8], f: &Formula) {
        put!(self, name);
        if f.neg {
            self.o.push(b'-');
        }
        put!(self, self.m.b(f.val), b"\"");
    }

    fn model_units(&mut self) {
        const ATTRIBUTES: [(&[u8], &[u8]); 6] = [
            (b"substance", b" substanceUnits=\""),
            (b"time_unit", b" timeUnits=\""),
            (b"volume", b" volumeUnits=\""),
            (b"area", b" areaUnits=\""),
            (b"length", b" lengthUnits=\""),
            (b"extent", b" extentUnits=\""),
        ];
        for (name, attribute) in ATTRIBUTES {
            for v in &self.m.by_type[Ty::Unit as usize] {
                if self.m.var_name(*v) == name {
                    put!(self, attribute, self.m.unit_name(*v), b"\"");
                }
            }
        }
    }

    #[inline]
    fn units(&mut self, v: u32) {
        if v != NONE {
            put!(self, b" units=\"", self.m.unit_name(v), b"\"");
        }
    }

    #[inline]
    fn constant(&mut self, c: bool) {
        if c {
            put!(self, b" constant=\"true\"");
        } else {
            put!(self, b" constant=\"false\"");
        }
    }

    // ---- notes and annotations ----

    /// The notes and annotation of an element. `name` is None for the model.
    fn about(&mut self, ann: u32, name: Option<&[u8]>, d: usize) -> R<()> {
        if !self.has_annotation(ann) {
            return Ok(());
        }
        let m = self.m;
        let a = m.anns[ann as usize];
        if a.html.len > 0 {
            put!(self, &m.written[a.part as usize][a.html.off as usize..(a.html.off + a.html.len) as usize]);
        }
        if a.model.0 == NONE && a.biol.0 == NONE && a.hist == NONE {
            return Ok(());
        }
        self.line(d);
        put!(self, b"<annotation>");
        self.line(d + 1);
        put!(self, b"<rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\" xmlns:dcterms=\"http://purl.org/dc/terms/\" xmlns:vCard=\"http://www.w3.org/2001/vcard-rdf/3.0#\" xmlns:vCard4=\"http://www.w3.org/2006/vcard/ns#\" xmlns:bqbiol=\"http://biomodels.net/biology-qualifiers/\" xmlns:bqmodel=\"http://biomodels.net/model-qualifiers/\">");
        self.line(d + 2);
        put!(self, b"<rdf:Description rdf:about=\"#", m.b(m.id));
        if let Some(n) = name {
            put!(self, b".", n);
        }
        put!(self, b"\">");
        if a.hist != NONE {
            self.history(&m.hists[a.hist as usize], d + 3);
        }
        self.terms(a.model.0, d + 3);
        self.terms(a.biol.0, d + 3);
        self.line(d + 2);
        put!(self, b"</rdf:Description>");
        self.line(d + 1);
        put!(self, b"</rdf:RDF>");
        self.line(d);
        put!(self, b"</annotation>");
        Ok(())
    }

    fn element(&mut self, d: usize, tag: &str, text: &[u8]) {
        self.line(d);
        put!(self, b"<", tag, b">");
        escape(text, &mut self.o);
        put!(self, b"</", tag, b">");
    }

    fn history(&mut self, h: &Hist, d: usize) {
        let m = self.m;
        if !h.creators.is_empty() {
            self.line(d);
            put!(self, b"<dcterms:creator>");
            self.line(d + 1);
            put!(self, b"<rdf:Bag>");
            for c in &h.creators {
                let (family, given) = (m.b(c.family), m.b(c.given));
                self.line(d + 2);
                put!(self, b"<rdf:li rdf:parseType=\"Resource\">");
                if c.single {
                    self.line(d + 3);
                    put!(self, b"<vCard4:fn>");
                    let name = if family == given { family.to_vec() } else { [given, b" ", family].concat() };
                    self.element(d + 4, "vCard4:text", &name);
                    self.line(d + 3);
                    put!(self, b"</vCard4:fn>");
                } else {
                    // libSBML takes two equal names for one that it has to split.
                    let (family, given) = match given.iter().position(|c| *c == b' ') {
                        Some(i) if family == given => (&given[i + 1..], &given[..i]),
                        _ => (family, given),
                    };
                    self.line(d + 3);
                    put!(self, b"<vCard4:hasName rdf:parseType=\"Resource\">");
                    self.element(d + 4, "vCard4:family-name", family);
                    self.element(d + 4, "vCard4:given-name", given);
                    self.line(d + 3);
                    put!(self, b"</vCard4:hasName>");
                }
                if c.email.len > 0 {
                    self.element(d + 3, "vCard4:hasEmail", m.b(c.email));
                }
                if c.org.len > 0 {
                    self.element(d + 3, "vCard4:organization-name", m.b(c.org));
                }
                self.line(d + 2);
                put!(self, b"</rdf:li>");
            }
            self.line(d + 1);
            put!(self, b"</rdf:Bag>");
            self.line(d);
            put!(self, b"</dcterms:creator>");
        }
        if h.created.len > 0 {
            self.date("dcterms:created", m.b(h.created), d);
        }
        for s in &h.modified {
            self.date("dcterms:modified", m.b(*s), d);
        }
    }

    fn date(&mut self, tag: &str, s: &[u8], d: usize) {
        self.line(d);
        put!(self, b"<", tag, b" rdf:parseType=\"Resource\">");
        self.element(d + 1, "dcterms:W3CDTF", s);
        self.line(d);
        put!(self, b"</", tag, b">");
    }

    /// A list of qualifiers of one kind. A resource is written only once.
    fn terms(&mut self, first: u32, d: usize) {
        let m = self.m;
        let list = |c: &Cv| &m.res[c.r0 as usize..(c.r0 + c.rn) as usize];
        let mut id = first;
        while id != NONE {
            let c = &m.cvs[id as usize];
            let (prefix, tag) = if c.qual >= Q_BIOL {
                ("bqbiol:", BIOL_QUALIFIERS[(c.qual - Q_BIOL) as usize])
            } else {
                ("bqmodel:", MODEL_QUALIFIERS[c.qual as usize])
            };
            let mut open = false;
            for r in list(c) {
                let text = m.b(*r);
                let mut e = first;
                let mut seen = false;
                while e != id && !seen {
                    let c = &m.cvs[e as usize];
                    seen = list(c).iter().any(|s| s.len == r.len && m.b(*s) == text);
                    e = c.next;
                }
                if seen {
                    continue;
                }
                if !open {
                    open = true;
                    self.line(d);
                    put!(self, b"<", prefix, tag, b">");
                    self.line(d + 1);
                    put!(self, b"<rdf:Bag>");
                }
                self.line(d + 2);
                put!(self, b"<rdf:li rdf:resource=\"");
                escape(text, &mut self.o);
                put!(self, b"\"/>");
            }
            if open {
                self.line(d + 1);
                put!(self, b"</rdf:Bag>");
                self.line(d);
                put!(self, b"</", prefix, tag, b">");
            }
            id = c.next;
        }
    }

    /// Ends an element that has nothing in it but notes and an annotation.
    fn close(&mut self, tag: &[u8], ann: u32, name: &[u8]) -> R<()> {
        if self.has_annotation(ann) {
            self.o.push(b'>');
            self.about(ann, Some(name), 4)?;
            self.line(3);
            put!(self, b"</", tag, b">");
        } else {
            put!(self, b"/>");
        }
        Ok(())
    }

    // ---- lists ----

    fn functions(&mut self, items: Range<usize>) -> R<()> {
        let m = self.m;
        if m.funcs.is_empty() {
            return Ok(());
        }
        if items.start == 0 {
            put!(self, b"\n    <listOfFunctionDefinitions>");
        }
        for f in &m.funcs[items.clone()] {
            let name = m.sym_name(f.sym);
            put!(self, b"\n      <functionDefinition");
            self.meta(name, f.ann, f.sbo);
            put!(self, b" id=\"", name, b"\"");
            self.display(f.disp);
            self.o.push(b'>');
            self.about(f.ann, Some(name), 4)?;
            self.line(4);
            put!(self, b"<math xmlns=\"http://www.w3.org/1998/Math/MathML\">");
            self.line(5);
            put!(self, b"<lambda>");
            for a in &f.args {
                self.line(6);
                put!(self, b"<bvar>");
                self.line(7);
                put!(self, b"<ci> ", m.sym_name(*a), b" </ci>");
                self.line(6);
                put!(self, b"</bvar>");
            }
            self.node(f.body.root, 6);
            self.line(5);
            put!(self, b"</lambda>");
            self.line(4);
            put!(self, b"</math>\n      </functionDefinition>");
        }
        if items.end == m.funcs.len() {
            put!(self, b"\n    </listOfFunctionDefinitions>");
        }
        Ok(())
    }

    fn unit_definitions(&mut self, _: Range<usize>) -> R<()> {
        let m = self.m;
        if !m.canon.iter().any(Option::is_some) {
            return Ok(());
        }
        put!(self, b"\n    <listOfUnitDefinitions>");
        for (v, u) in m.by_type[Ty::Unit as usize].iter().zip(&m.canon) {
            let Some(u) = u else { continue };
            let x = &m.vars[*v as usize];
            let name = m.var_name(*v);
            put!(self, b"\n      <unitDefinition");
            self.meta(name, x.ann, x.sbo);
            put!(self, b" id=\"", name, b"\"");
            self.display(x.disp);
            self.o.push(b'>');
            self.about(x.ann, Some(name), 4)?;
            put!(self, b"\n        <listOfUnits>");
            for e in &u.el {
                put!(self, b"\n          <unit kind=\"", m.sym_name(e.kind), b"\" exponent=\"", fmt_g(e.exp, 15),
                    b"\" scale=\"", e.scale.to_string(), b"\" multiplier=\"", fmt_g(e.mult, 15), b"\"/>");
            }
            put!(self, b"\n        </listOfUnits>\n      </unitDefinition>");
        }
        put!(self, b"\n    </listOfUnitDefinitions>");
        Ok(())
    }

    fn compartments(&mut self, _: Range<usize>) -> R<()> {
        let m = self.m;
        let list = &m.by_type[Ty::Comp as usize];
        if list.is_empty() && !m.need_default {
            return Ok(());
        }
        put!(self, b"\n    <listOfCompartments>");
        if m.need_default {
            put!(self, b"\n      <compartment sboTerm=\"SBO:0000410\" id=\"default_compartment\" spatialDimensions=\"3\" size=\"1\" constant=\"true\"/>");
        }
        for v in list {
            let x = &m.vars[*v as usize];
            let name = m.var_name(*v);
            put!(self, b"\n      <compartment");
            self.meta(name, x.ann, x.sbo);
            put!(self, b" id=\"", name, b"\"");
            self.display(x.disp);
            put!(self, b" spatialDimensions=\"3\"");
            if x.val.kind == FK::Number {
                self.value(b" size=\"", &x.val);
            }
            self.units(x.unit);
            self.constant(x.is_const && x.ft == FT::Initial);
            self.close(b"compartment", x.ann, name)?;
        }
        put!(self, b"\n    </listOfCompartments>");
        Ok(())
    }

    fn species(&mut self, items: Range<usize>) -> R<()> {
        let m = self.m;
        let list = &m.by_type[Ty::Spec as usize];
        if list.is_empty() {
            return Ok(());
        }
        if items.start == 0 {
            put!(self, b"\n    <listOfSpecies>");
        }
        for i in items.clone() {
            let v = &list[i];
            let x = &m.vars[*v as usize];
            let name = m.var_name(*v);
            put!(self, b"\n      <species");
            self.meta(name, x.ann, x.sbo);
            put!(self, b" id=\"", name, b"\"");
            self.display(x.disp);
            let c = m.place(*v);
            if c == NONE {
                put!(self, b" compartment=\"default_compartment\"");
            } else {
                put!(self, b" compartment=\"", m.var_name(c), b"\"");
            }
            if x.val.kind == FK::Number || self.in_place(*v) {
                // The number itself is in the units that the species has,
                // the one with a compartment in the others.
                if (x.val.kind == FK::Number) == x.subst {
                    self.value(b" initialAmount=\"", &x.val);
                } else {
                    self.value(b" initialConcentration=\"", &x.val);
                }
            }
            if x.unit != NONE {
                put!(self, b" substanceUnits=\"", m.unit_name(m.subst_units[i]), b"\"");
            }
            if x.subst {
                put!(self, b" hasOnlySubstanceUnits=\"true\"");
            } else {
                put!(self, b" hasOnlySubstanceUnits=\"false\"");
            }
            if x.is_const {
                put!(self, b" boundaryCondition=\"true\" constant=\"false\"");
            } else {
                put!(self, b" boundaryCondition=\"false\" constant=\"false\"");
            }
            if x.px != NONE {
                let c = &m.fbc.species[x.px as usize];
                if c.charge.len > 0 {
                    put!(self, b" fbc:charge=\"", if c.negative { "-" } else { "" }, m.b(c.charge), b"\"");
                }
                if c.formula.len > 0 {
                    put!(self, b" fbc:chemicalFormula=\"", m.b(c.formula), b"\"");
                }
            }
            self.close(b"species", x.ann, name)?;
        }
        if items.end == list.len() {
            put!(self, b"\n    </listOfSpecies>");
        }
        Ok(())
    }

    /// Whether the value is an amount given as `n / compartment`, or a
    /// concentration given as `n * compartment`.
    fn in_place(&self, v: u32) -> bool {
        let x = &self.m.vars[v as usize];
        x.ty == Ty::Spec
            && x.val.kind == if x.subst { FK::Times } else { FK::Over }
            && x.val.over == self.m.place(v)
    }

    fn parameters(&mut self, items: Range<usize>) -> R<()> {
        let m = self.m;
        let (known, unknown) = (&m.by_type[Ty::Form as usize], &m.by_type[Ty::Undef as usize]);
        if known.is_empty() && unknown.is_empty() && m.fbc.params.is_empty() {
            return Ok(());
        }
        if items.start == 0 {
            put!(self, b"\n    <listOfParameters>");
        }
        for i in items.clone() {
            let v = if i < known.len() { &known[i] } else { &unknown[i - known.len()] };
            if i == known.len() {
                self.flux_parameters();
            }
            let x = &m.vars[*v as usize];
            let name = m.var_name(*v);
            put!(self, b"\n      <parameter");
            self.meta(name, x.ann, x.sbo);
            put!(self, b" id=\"", name, b"\"");
            self.display(x.disp);
            if x.val.kind == FK::Number {
                self.value(b" value=\"", &x.val);
            }
            self.units(x.unit);
            self.constant(x.is_const && x.ft == FT::Initial);
            self.close(b"parameter", x.ann, name)?;
        }
        if items.end == known.len() + unknown.len() {
            if unknown.is_empty() {
                self.flux_parameters();
            }
            put!(self, b"\n    </listOfParameters>");
        }
        Ok(())
    }

    /// Runs `f` over the variables in the order in which Antimony looks at
    /// their rules.
    fn each_ruled(&mut self, mut f: impl FnMut(&mut Self, u32)) {
        let m = self.m;
        for t in [Ty::Spec, Ty::Comp, Ty::Form] {
            for v in &m.by_type[t as usize] {
                f(self, *v);
            }
        }
        for p in &m.parts {
            if p.sv != NONE {
                f(self, p.sv);
            }
        }
    }

    fn initial_assignments(&mut self, _: Range<usize>) -> R<()> {
        let mut open = false;
        self.each_ruled(|w, v| {
            let x = &w.m.vars[v as usize];
            if x.ft == FT::Assign || matches!(x.val.kind, FK::Empty | FK::Number) || w.in_place(v) {
                return;
            }
            if !open {
                open = true;
                put!(w, b"\n    <listOfInitialAssignments>");
            }
            put!(w, b"\n      <initialAssignment symbol=\"", w.m.var_name(v), b"\">");
            w.math(&x.val, 4);
            put!(w, b"\n      </initialAssignment>");
        });
        if open {
            put!(self, b"\n    </listOfInitialAssignments>");
        }
        Ok(())
    }

    fn rules(&mut self, _: Range<usize>) -> R<()> {
        let mut open = false;
        self.each_ruled(|w, v| {
            let x = &w.m.vars[v as usize];
            let (tag, f): (&[u8], &Formula) = match x.ft {
                FT::Initial => return,
                FT::Assign => (b"assignmentRule", &x.val),
                FT::Rate => (b"rateRule", &w.m.rates[x.rate as usize]),
            };
            if !open {
                open = true;
                put!(w, b"\n    <listOfRules>");
            }
            put!(w, b"\n      <", tag, b" variable=\"", w.m.var_name(v), b"\">");
            w.math(f, 4);
            put!(w, b"\n      </", tag, b">");
        });
        if open {
            put!(self, b"\n    </listOfRules>");
        }
        Ok(())
    }

    fn reactions(&mut self, items: Range<usize>) -> R<()> {
        let m = self.m;
        let list = &m.by_type[Ty::Rxn as usize];
        if list.is_empty() {
            return Ok(());
        }
        if items.start == 0 {
            put!(self, b"\n    <listOfReactions>");
        }
        for v in &list[items.clone()] {
            let x = &m.vars[*v as usize];
            let r = &m.rxns[x.px as usize];
            let name = m.var_name(*v);
            put!(self, b"\n      <reaction");
            self.meta(name, x.ann, x.sbo);
            put!(self, b" id=\"", name, b"\"");
            self.display(x.disp);
            if r.arrow == Arrow::Reversible {
                put!(self, b" reversible=\"true\"");
            } else {
                put!(self, b" reversible=\"false\"");
            }
            if x.comp != NONE {
                put!(self, b" compartment=\"", m.var_name(x.comp), b"\"");
            }
            for (b, attribute) in r.bounds.iter().zip([" fbc:lowerFluxBound=\"", " fbc:upperFluxBound=\""]) {
                if *b != NONE {
                    put!(self, attribute, m.sym_name(*b), b"\"");
                }
            }
            let from = self.o.len();
            self.o.push(b'>');
            self.about(x.ann, Some(name), 4)?;
            for (tag, a, b) in [(&b"listOfReactants>"[..], r.p0, r.left), (b"listOfProducts>", r.left, r.right)] {
                if a == b {
                    continue;
                }
                put!(self, b"\n        <", tag);
                for p in &m.parts[a as usize..b as usize] {
                    self.participant(p);
                }
                put!(self, b"\n        </", tag);
            }
            self.modifiers(x.px, r);
            if r.kl.kind != FK::Empty {
                put!(self, b"\n        <kineticLaw");
                self.sbo(r.sbo);
                self.o.push(b'>');
                self.math(&r.kl, 5);
                put!(self, b"\n        </kineticLaw>");
            }
            if r.genes != NONE {
                put!(self, b"\n        <fbc:geneProductAssociation>");
                self.genes(r.genes, 5);
                put!(self, b"\n        </fbc:geneProductAssociation>");
            }
            if self.o.len() == from + 1 {
                self.o.truncate(from);
                put!(self, b"/>");
            } else {
                put!(self, b"\n      </reaction>");
            }
        }
        if items.end == list.len() {
            put!(self, b"\n    </listOfReactions>");
        }
        Ok(())
    }

    fn participant(&mut self, p: &Part) {
        let m = self.m;
        put!(self, b"\n          <speciesReference");
        if p.sv == NONE {
            put!(self, b" species=\"", m.var_name(p.sp), b"\" stoichiometry=\"");
            if p.num.len == 0 {
                self.o.push(b'1');
            } else {
                put!(self, m.b(p.num));
            }
            put!(self, b"\" constant=\"true\"/>");
            return;
        }
        let x = &m.vars[p.sv as usize];
        put!(self, b" id=\"", m.var_name(p.sv), b"\" species=\"", m.var_name(p.sp), b"\"");
        if x.val.kind == FK::Number {
            self.value(b" stoichiometry=\"", &x.val);
        }
        self.constant(x.is_const && x.ft == FT::Initial);
        put!(self, b"/>");
    }

    /// The species of a rate that are not reactants or products, and those
    /// that an interaction declares.
    fn modifiers(&mut self, id: u32, r: &Rxn) {
        let m = self.m;
        let vars = &m.fvars[r.kl.v0 as usize..r.kl.v1 as usize];
        let parts = &m.parts[r.p0 as usize..r.right as usize];
        let from = m.modifiers.partition_point(|d| d.rxn < id);
        let to = from + m.modifiers[from..].partition_point(|d| d.rxn == id);
        let declared = &m.modifiers[from..to];
        let mut open = false;
        for (i, v) in vars.iter().enumerate() {
            if m.vars[*v as usize].ty != Ty::Spec || parts.iter().any(|p| p.sp == *v) || vars[..i].contains(v) {
                continue;
            }
            self.modifier(&mut open, *v, declared);
        }
        for (i, d) in declared.iter().enumerate() {
            let written = vars.contains(&d.sp) && !parts.iter().any(|p| p.sp == d.sp);
            if !written && !declared[..i].iter().any(|e| e.sp == d.sp) {
                self.modifier(&mut open, d.sp, declared);
            }
        }
        if open {
            put!(self, b"\n        </listOfModifiers>");
        }
    }

    fn modifier(&mut self, open: &mut bool, sp: u32, declared: &[Modifier]) {
        let m = self.m;
        if !*open {
            *open = true;
            put!(self, b"\n        <listOfModifiers>");
        }
        put!(self, b"\n          <modifierSpeciesReference");
        if let Some(d) = declared.iter().rev().find(|d| d.sp == sp) {
            self.sbo(d.sbo);
            put!(self, b" name=\"", m.var_name(d.by), b"\"");
        }
        put!(self, b" species=\"", m.var_name(sp), b"\"/>");
    }

    fn events(&mut self, _: Range<usize>) -> R<()> {
        let m = self.m;
        let list = &m.by_type[Ty::Evt as usize];
        if list.is_empty() {
            return Ok(());
        }
        put!(self, b"\n    <listOfEvents>");
        for v in list {
            let x = &m.vars[*v as usize];
            let e = &m.events[x.px as usize];
            let name = m.var_name(*v);
            put!(self, b"\n      <event");
            self.meta(name, x.ann, x.sbo);
            put!(self, b" id=\"", name, b"\"");
            self.display(x.disp);
            put!(self, b" useValuesFromTriggerTime=\"", yes(e.from_trig), b"\">");
            self.about(x.ann, Some(name), 4)?;
            put!(self, b"\n        <trigger initialValue=\"", yes(e.init), b"\" persistent=\"", yes(e.persist), b"\">");
            self.math(&e.trig, 5);
            put!(self, b"\n        </trigger>");
            if e.delay.kind != FK::Empty {
                put!(self, b"\n        <delay>");
                self.math(&e.delay, 5);
                put!(self, b"\n        </delay>");
            }
            if e.prio.kind != FK::Empty {
                put!(self, b"\n        <priority>");
                self.math(&e.prio, 5);
                put!(self, b"\n        </priority>");
            }
            if e.a0 != e.a1 {
                put!(self, b"\n        <listOfEventAssignments>");
                for (v, f) in &m.asgs[e.a0 as usize..e.a1 as usize] {
                    put!(self, b"\n          <eventAssignment variable=\"", m.var_name(*v), b"\">");
                    self.math(f, 6);
                    put!(self, b"\n          </eventAssignment>");
                }
                put!(self, b"\n        </listOfEventAssignments>");
            }
            put!(self, b"\n      </event>");
        }
        put!(self, b"\n    </listOfEvents>");
        Ok(())
    }

    // ---- the fbc package ----

    fn flux_parameters(&mut self) {
        let m = self.m;
        for (s, t, neg) in &m.fbc.params {
            put!(self, b"\n      <parameter id=\"", m.sym_name(*s), b"\" value=\"", if *neg { "-" } else { "" }, m.b(*t), b"\" constant=\"true\"/>");
        }
    }

    fn genes(&mut self, n: u32, d: usize) {
        let k = &self.m.nodes[n as usize];
        self.line(d);
        if k.op == N_NAME {
            put!(self, b"<fbc:geneProductRef fbc:geneProduct=\"", self.m.sym_name(k.a), b"\"/>");
            return;
        }
        let tag = if k.op == N_AND { "fbc:and>" } else { "fbc:or>" };
        put!(self, b"<", tag);
        let mut c = k.a;
        for _ in 0..k.n {
            self.genes(c, d + 1);
            c = self.m.nodes[c as usize].next;
        }
        self.line(d);
        put!(self, b"</", tag);
    }

    fn objectives(&mut self, _: Range<usize>) -> R<()> {
        let m = self.m;
        if m.fbc.objective == NONE {
            return Ok(());
        }
        let id = m.var_name(m.fbc.objective);
        put!(self, b"\n    <fbc:listOfObjectives fbc:activeObjective=\"", id, b"\">\n      <fbc:objective fbc:id=\"", id,
            b"\" fbc:type=\"", if m.fbc.maximize { "maximize" } else { "minimize" }, b"\">\n        <fbc:listOfFluxObjectives>");
        for f in &m.fbc.fluxes {
            put!(self, b"\n          <fbc:fluxObjective fbc:reaction=\"", m.sym_name(f.first), b"\" fbc:coefficient=\"", fmt_g(f.coefficient, 15));
            if f.second == NONE {
                put!(self, b"\" fbc:variableType=\"linear\"/>");
            } else {
                put!(self, b"\" fbc:variableType=\"quadratic\" fbc:reaction2=\"", m.sym_name(f.second), b"\"/>");
            }
        }
        put!(self, b"\n        </fbc:listOfFluxObjectives>\n      </fbc:objective>\n    </fbc:listOfObjectives>");
        Ok(())
    }

    fn gene_products(&mut self, _: Range<usize>) -> R<()> {
        let m = self.m;
        let list = &m.by_type[Ty::Gene as usize];
        if list.is_empty() {
            return Ok(());
        }
        put!(self, b"\n    <fbc:listOfGeneProducts>");
        for v in list {
            let x = &m.vars[*v as usize];
            put!(self, b"\n      <fbc:geneProduct fbc:id=\"", m.var_name(*v), b"\"");
            if x.disp.len > 0 {
                put!(self, b" fbc:name=\"");
                escape(m.b(x.disp), &mut self.o);
                put!(self, b"\" fbc:label=\"");
                escape(m.b(x.disp), &mut self.o);
            } else {
                put!(self, b" fbc:label=\"", m.var_name(*v));
            }
            self.o.push(b'"');
            if x.val.v1 > x.val.v0 {
                put!(self, b" fbc:associatedSpecies=\"", m.var_name(m.fvars[x.val.v0 as usize]), b"\"");
            }
            put!(self, b"/>");
        }
        put!(self, b"\n    </fbc:listOfGeneProducts>");
        Ok(())
    }

    // ---- MathML ----

    fn math(&mut self, f: &Formula, d: usize) {
        self.line(d);
        if f.units {
            put!(self, b"<math xmlns=\"http://www.w3.org/1998/Math/MathML\" xmlns:sbml=\"http://www.sbml.org/sbml/level3/version2/core\">");
        } else {
            put!(self, b"<math xmlns=\"http://www.w3.org/1998/Math/MathML\">");
        }
        self.node(f.root, d + 1);
        self.line(d);
        put!(self, b"</math>");
    }

    fn number(&mut self, n: &Node, units: Option<u32>) {
        let m = self.m;
        put!(self, b"<cn");
        if let Some(u) = units {
            put!(self, b" sbml:units=\"", m.sym_name(u), b"\"");
        }
        let t = m.b(Str { off: n.a, len: n.b });
        match n.op {
            N_INT => {
                put!(self, b" type=\"integer\"> ");
                if n.neg && t != b"0" {
                    self.o.push(b'-');
                }
                put!(self, t);
            }
            N_REAL => {
                put!(self, b"> ");
                if n.neg {
                    self.o.push(b'-');
                }
                put!(self, t);
            }
            _ => {
                let e = t.iter().position(|c| *c == b'e').unwrap();
                put!(self, b" type=\"e-notation\"> ");
                if n.neg {
                    self.o.push(b'-');
                }
                put!(self, &t[..e], b" <sep/> ");
                let x: i32 = std::str::from_utf8(&t[e + 1..]).unwrap().parse().unwrap();
                put!(self, x.to_string());
            }
        }
        put!(self, b" </cn>");
    }

    fn node(&mut self, id: u32, d: usize) {
        let m = self.m;
        let n = &m.nodes[id as usize];
        self.line(d);
        match n.op {
            N_NAME => put!(self, b"<ci> ", m.sym_name(n.a), b" </ci>"),
            N_INT | N_REAL | N_E => self.number(n, None),
            N_UNITS => self.number(&m.nodes[n.a as usize], Some(n.b)),
            N_RAT => {
                put!(self, b"<cn type=\"rational\"> ");
                let (a, b) = (&m.nodes[n.a as usize], &m.nodes[n.b as usize]);
                // The sign of the whole goes to the numerator.
                if (a.neg != n.neg) && m.b(Str { off: a.a, len: a.b }) != b"0" {
                    self.o.push(b'-');
                }
                put!(self, m.b(Str { off: a.a, len: a.b }), b" <sep/> ");
                if b.neg {
                    self.o.push(b'-');
                }
                put!(self, m.b(Str { off: b.a, len: b.b }), b" </cn>");
            }
            N_TRUE => put!(self, b"<true/>"),
            N_FALSE => put!(self, b"<false/>"),
            N_PI => put!(self, b"<pi/>"),
            N_EXPO => put!(self, b"<exponentiale/>"),
            N_INF if n.neg => {
                // libSBML keeps this one on a single line.
                put!(self, b"<apply> <minus/> <infinity/> </apply>");
            }
            N_INF => put!(self, b"<infinity/>"),
            N_NAN => put!(self, b"<notanumber/>"),
            N_TIME => put!(self, b"<csymbol encoding=\"text\" definitionURL=\"http://www.sbml.org/sbml/symbols/time\"> time </csymbol>"),
            N_AVO => put!(self, b"<csymbol encoding=\"text\" definitionURL=\"http://www.sbml.org/sbml/symbols/avogadro\"> avogadro </csymbol>"),
            N_PIECEWISE => {
                put!(self, b"<piecewise>");
                let mut c = n.a;
                let mut left = n.n;
                while left >= 2 {
                    self.line(d + 1);
                    put!(self, b"<piece>");
                    self.node(c, d + 2);
                    c = m.nodes[c as usize].next;
                    self.node(c, d + 2);
                    c = m.nodes[c as usize].next;
                    self.line(d + 1);
                    put!(self, b"</piece>");
                    left -= 2;
                }
                if left == 1 {
                    self.line(d + 1);
                    put!(self, b"<otherwise>");
                    self.node(c, d + 2);
                    self.line(d + 1);
                    put!(self, b"</otherwise>");
                }
                self.line(d);
                put!(self, b"</piecewise>");
            }
            _ => {
                put!(self, b"<apply>");
                let mut c = n.a;
                let mut left = n.n;
                match n.op {
                    N_UFUNC => {}
                    N_LOG | N_ROOT => {
                        let (op, tag) = if n.op == N_LOG { ("<log/>", "logbase>") } else { ("<root/>", "degree>") };
                        self.line(d + 1);
                        put!(self, op);
                        self.line(d + 1);
                        put!(self, b"<", tag);
                        self.node(c, d + 2);
                        self.line(d + 1);
                        put!(self, b"</", tag);
                        c = m.nodes[c as usize].next;
                        left -= 1;
                    }
                    N_DELAY => {
                        self.line(d + 1);
                        put!(self, b"<csymbol encoding=\"text\" definitionURL=\"http://www.sbml.org/sbml/symbols/delay\"> delay </csymbol>");
                    }
                    op => {
                        self.line(d + 1);
                        put!(self, TAGS[(op - N_PLUS) as usize]);
                    }
                }
                if matches!(n.op, N_PLUS | N_TIMES) && n.n == 2 {
                    self.unrolled(n.op, n, d + 1);
                } else {
                    if n.op == N_UFUNC {
                        left += 1;
                    }
                    while left > 0 {
                        self.node(c, d + 1);
                        c = m.nodes[c as usize].next;
                        left -= 1;
                    }
                }
                self.line(d);
                put!(self, b"</apply>");
            }
        }
    }

    /// libSBML writes a sum of two whose parts are sums of two as one.
    fn unrolled(&mut self, op: u8, n: &Node, d: usize) {
        for c in [n.a, n.b] {
            let k = &self.m.nodes[c as usize];
            if k.op == op && k.n <= 2 {
                self.unrolled(op, k, d);
            } else if k.op == op {
                let mut c = k.a;
                for _ in 0..k.n {
                    self.node(c, d);
                    c = self.m.nodes[c as usize].next;
                }
            } else {
                self.node(c, d);
            }
        }
    }
}
