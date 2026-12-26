//! What Antimony keeps of an `<annotation>`: references, creators and dates.
//! `read_annotation` declines those that it would write out differently.

use crate::bail;
use crate::model::*;
use crate::parse::{good_date, Q_BIOL};
use crate::sbml::Term;

const RDF: &[u8] = b"http://www.w3.org/1999/02/22-rdf-syntax-ns#";
const BQBIOL: &[u8] = b"http://biomodels.net/biology-qualifiers/";
const BQMODEL: &[u8] = b"http://biomodels.net/model-qualifiers/";

/// The one after the last known one stands for all others.
fn qualifier(prefix: &[u8], name: &[u8]) -> u8 {
    const BIOL: [&[u8]; 13] = [
        b"is", b"hasPart", b"isPartOf", b"isVersionOf", b"hasVersion", b"isHomologTo", b"isDescribedBy",
        b"isEncodedBy", b"encodes", b"occursIn", b"hasProperty", b"isPropertyOf", b"hasTaxon",
    ];
    const MODEL: [&[u8]; 5] = [b"is", b"isDescribedBy", b"isDerivedFrom", b"isInstanceOf", b"hasInstance"];
    let (first, all) = if prefix == b"bqbiol" { (Q_BIOL, &BIOL[..]) } else { (0, &MODEL[..]) };
    first + all.iter().position(|q| *q == name).unwrap_or(all.len()) as u8
}

impl Model {
    pub fn read_annotation(&mut self, meta: Str) -> R<()> {
        let scope = self.x.ns.len();
        self.prefixes()?;
        if self.x.attrs.iter().any(|a| !self.b(a.name).starts_with(b"xmlns:")) {
            bail!();
        }
        if self.x.empty {
            bail!();
        }
        let mut seen = [Str::default(); 24];
        let mut n = 0;
        while self.child()? {
            let inner = self.x.ns.len();
            self.prefixes()?;
            let name = self.x.name;
            let own = self.x.attrs.iter().find(|a| self.b(a.name) == b"xmlns").map(|a| a.val);
            let uri = match self.b(name).iter().position(|c| *c == b':') {
                Some(i) => {
                    // libSBML does not look at what <annotation> itself declares.
                    let prefix = &self.b(name)[..i];
                    if !self.x.attrs.iter().any(|a| self.b(a.name).starts_with(b"xmlns"))
                        && !self.x.ns[..scope].iter().any(|n| self.b(n.0) == prefix)
                    {
                        bail!();
                    }
                    self.uri(prefix).unwrap()
                }
                // The namespace of SBML may not be used here.
                None => match own {
                    Some(u) if u.len > 0 => u,
                    _ => bail!(),
                },
            };
            let u = self.b(uri);
            let twice = seen[..n].iter().any(|s| self.b(*s) == u);
            // Not even for a prefix that nothing uses.
            let sbml = |a: &crate::xml::Attr| self.b(a.name).starts_with(b"xmlns") && self.b(a.val).starts_with(b"http://www.sbml.org/sbml/level");
            if u.starts_with(b"http://www.sbml.org/sbml/level")
                || self.x.attrs.iter().any(sbml)
                // Layouts of Level 2.
                || u.starts_with(b"http://projects.eml.org/bcb/sbml")
                || (twice && (u == RDF || self.sb.level != 2 || self.sb.version != 1))
            {
                bail!();
            }
            if n == seen.len() {
                bail!();
            }
            if self.b(name) == b"rdf:RDF" {
                if u != RDF || own.is_some() {
                    bail!();
                }
                self.rdf(meta)?;
            } else if u == RDF {
                bail!();
            } else {
                self.skip()?;
            }
            seen[n] = uri;
            n += 1;
            self.x.ns.truncate(inner);
        }
        self.x.ns.truncate(scope);
        self.end_of(b"annotation")
    }

    fn rdf(&mut self, meta: Str) -> R<()> {
        if self.x.empty || self.x.attrs.iter().any(|a| !self.b(a.name).starts_with(b"xmlns:")) {
            bail!();
        }
        if !self.child()? {
            return self.end_of(b"rdf:RDF");
        }
        if self.tag() != b"rdf:Description" {
            bail!();
        }
        let about = self.sole_attr(b"rdf:about")?;
        if self.x.empty || meta.len == 0 || self.b(about).strip_prefix(b"#") != Some(self.b(meta)) {
            bail!();
        }
        let mut history = Hist::default();
        while self.child()? {
            let name = self.x.name;
            let b = self.b(name);
            let (prefix, local) = match b.iter().position(|c| *c == b':') {
                Some(i) => (&b[..i], &b[i + 1..]),
                None => bail!(),
            };
            if self.x.empty {
                bail!();
            }
            match prefix {
                b"bqbiol" | b"bqmodel" => {
                    let q = qualifier(prefix, local);
                    let want = if prefix == b"bqbiol" { BQBIOL } else { BQMODEL };
                    // The prefix may be declared again, as the same.
                    let same = |a: &crate::xml::Attr| {
                        self.b(a.name).strip_prefix(b"xmlns:") == Some(prefix) && self.b(a.val) == want
                    };
                    if self.uri(prefix).map(|u| self.b(u)) != Some(want) || !self.x.attrs.iter().all(same) {
                        bail!();
                    }
                    let r0 = self.res.len() as u32;
                    self.bag()?;
                    let r1 = self.res.len() as u32;
                    if r1 > r0 {
                        self.sb.terms.push(Term { qual: q, r0, r1 });
                    }
                }
                b"dc" | b"dcterms" => {
                    let want: &[u8] = if prefix == b"dc" { b"http://purl.org/dc/elements/1.1/" } else { b"http://purl.org/dc/terms/" };
                    if self.uri(prefix).map(|u| self.b(u)) != Some(want) || self.sb.model.is_some() {
                        bail!();
                    }
                    match (prefix, local) {
                        (b"dc" , b"creator") | (b"dcterms", b"creator") if history.creators.is_empty() => {
                            if !self.x.attrs.is_empty() {
                                self.resource(b"dc:creator")?;
                            }
                            self.creators(&mut history)?;
                        }
                        (b"dcterms", b"created") if history.created.len == 0 => history.created = self.date()?,
                        (b"dcterms", b"modified") => {
                            let d = self.date()?;
                            history.modified.push(d);
                        }
                        _ => bail!(),
                    }
                }
                _ => bail!(),
            }
            self.end_at(name)?;
        }
        self.end_of(b"rdf:Description")?;
        self.end_of(b"rdf:RDF")?;
        if !history.creators.is_empty() || history.created.len > 0 || !history.modified.is_empty() {
            if history.creators.is_empty() || history.created.len == 0 || history.modified.is_empty() {
                bail!();
            }
            self.sb.has_history = true;
            self.hists.push(history);
        }
        Ok(())
    }

    fn bag(&mut self) -> R<()> {
        self.expect(b"rdf:Bag")?;
        if !self.x.attrs.is_empty() {
            bail!();
        }
        if self.x.empty {
            return Ok(());
        }
        while self.child()? {
            let u = self.sole_attr(b"rdf:resource")?;
            let b = self.b(u);
            if self.tag() != b"rdf:li" || b.is_empty() || b.iter().any(|c| matches!(c, b'"' | b'\n' | b'\\')) {
                bail!();
            }
            self.res.push(u);
            if !self.x.empty {
                self.end_of(b"rdf:li")?;
            }
        }
        self.end_of(b"rdf:Bag")
    }

    fn resource(&mut self, name: &[u8]) -> R<()> {
        if self.tag() != name || self.x.empty {
            bail!();
        }
        let v = self.sole_attr(b"rdf:parseType")?;
        if self.b(v) != b"Resource" {
            bail!();
        }
        Ok(())
    }

    fn date(&mut self) -> R<Str> {
        let name = self.x.name;
        if self.b(self.sole_attr(b"rdf:parseType")?) != b"Resource" {
            bail!();
        }
        let _ = name;
        self.expect(b"dcterms:W3CDTF")?;
        let d = self.leaf(b"dcterms:W3CDTF")?;
        if !good_date(self.b(d)) {
            bail!();
        }
        Ok(d)
    }

    /// The text of an element without attributes.
    fn leaf(&mut self, name: &[u8]) -> R<Str> {
        if self.tag() != name || !self.x.attrs.is_empty() {
            bail!();
        }
        if self.x.empty {
            return Ok(Str::default());
        }
        let s = self.text(name)?;
        // libSBML does not keep text that is only space.
        Ok(if self.b(s).iter().all(|c| c.is_ascii_whitespace()) { Str::default() } else { s })
    }

    fn creators(&mut self, h: &mut Hist) -> R<()> {
        self.expect(b"rdf:Bag")?;
        if self.x.empty || !self.x.attrs.is_empty() {
            bail!();
        }
        while self.child()? {
            self.resource(b"rdf:li")?;
            if !self.child()? {
                bail!();
            }
            // Level 3 has a newer way to write them.
            let new = self.tag() == b"vCard4:hasName";
            let [prefix, uri, n, family, given, email, org]: [&[u8]; 7] = if new {
                [
                    b"vCard4",
                    b"http://www.w3.org/2006/vcard/ns#",
                    b"vCard4:hasName",
                    b"vCard4:family-name",
                    b"vCard4:given-name",
                    b"vCard4:hasEmail",
                    b"vCard4:organization-name",
                ]
            } else {
                [
                    b"vCard",
                    b"http://www.w3.org/2001/vcard-rdf/3.0#",
                    b"vCard:N",
                    b"vCard:Family",
                    b"vCard:Given",
                    b"vCard:EMAIL",
                    b"vCard:ORG",
                ]
            };
            if self.uri(prefix).map(|u| self.b(u)) != Some(uri) {
                bail!();
            }
            let mut c = Creator::default();
            let mut seen = [false; 3];
            loop {
                let kind = match [n, email, org].iter().position(|x| *x == self.tag()) {
                    Some(k) if !std::mem::replace(&mut seen[k], true) => k,
                    _ => bail!(),
                };
                if kind == 0 {
                    self.resource(n)?;
                    let mut seen = [false; 2];
                    while self.child()? {
                        let first = self.tag() == family;
                        if std::mem::replace(&mut seen[first as usize], true) {
                            bail!();
                        }
                        if first {
                            c.family = self.leaf(family)?;
                        } else {
                            c.given = self.leaf(given)?;
                        }
                    }
                    self.end_of(n)?;
                } else if kind == 1 {
                    c.email = self.leaf(email)?;
                } else if new {
                    c.org = self.leaf(org)?;
                } else {
                    self.resource(org)?;
                    self.expect(b"vCard:Orgname")?;
                    c.org = self.leaf(b"vCard:Orgname")?;
                    self.end_of(org)?;
                }
                if !self.child()? {
                    break;
                }
            }
            self.end_of(b"rdf:li")?;
            // libSBML leaves out those without both names.
            if c.family.len > 0 && c.given.len > 0 {
                h.creators.push(c);
            }
        }
        if h.creators.is_empty() {
            bail!();
        }
        self.end_of(b"rdf:Bag")
    }
}
