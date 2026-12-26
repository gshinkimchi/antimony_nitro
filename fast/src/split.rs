//! Uses several cores for large models, with the same result as with one.
//!
//! `each` runs numbered parts of the work; the writers and the notes use it.
//! `parse_split` finds the tokens of Antimony while the first are parsed.
//! `read_split` reads the long lists of an SBML file. A list is cut where one of
//! its items begins. Each part is read by a worker, a `Model` that starts with
//! what is known before the list, and `join` adds what the workers found in the
//! order of the file. From the first part on that a worker cannot read, such as
//! one that needs a function of another part, the list is read the usual way.

use crate::bail;
use crate::lex::*;
use crate::model::*;
use crate::names::*;
use crate::sbml::*;
use std::mem::MaybeUninit;
use std::ops::Range;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// Less than this is not worth a thread. Tests set it lower.
pub static PART: AtomicUsize = AtomicUsize::new(48 << 10);

fn part() -> usize {
    PART.load(Ordering::Relaxed)
}

fn cores() -> usize {
    static CORES: OnceLock<usize> = OnceLock::new();
    *CORES.get_or_init(|| std::thread::available_parallelism().map_or(1, |c| c.get()))
}

/// How many cores to use for a text of `size` bytes. To start more threads
/// takes longer than they save.
fn team(size: usize) -> usize {
    cores().min(if size < 2 << 20 { 6 } else { 10 })
}

/// Whether a text of `size` bytes is worth more than one core.
fn large(size: usize) -> bool {
    size >= 2 * part() && cores() > 1
}

/// Runs `work` for the numbers below `n` on several cores, for a text of `size`
/// bytes. What it gives is in the order of the numbers.
pub fn each<T: Send>(size: usize, n: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let some = || {
        let mut done = Vec::new();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= n {
                return done;
            }
            done.push((i, work(i)));
        }
    };
    let mut done = std::thread::scope(|s| {
        // If there is no thread to be had, this one does the work.
        let threads: Vec<_> =
            (1..n.min(team(size))).filter_map(|_| std::thread::Builder::new().spawn_scoped(s, some).ok()).collect();
        let mut done = some();
        for t in threads {
            done.extend(t.join().unwrap_or_else(|e| std::panic::resume_unwind(e)));
        }
        done
    });
    done.sort_unstable_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

/// A text in the pieces that the cores wrote, each with a range to leave out.
#[derive(Default)]
pub struct Pieces(Vec<(Vec<u8>, Range<usize>)>);

impl Pieces {
    pub fn push(&mut self, text: Vec<u8>, hide: Range<usize>) {
        self.0.push((text, hide));
    }

    pub fn size(&self) -> usize {
        self.0.iter().map(|(text, hide)| text.len() - hide.len()).sum()
    }

    /// Fills `place`, which has the right size. Gives whether all is ASCII.
    pub fn copy_to(&self, place: &mut [MaybeUninit<u8>]) -> bool {
        let size = place.len();
        let mut rest = place;
        let mut jobs = Vec::new();
        for (text, hide) in &self.0 {
            for from in [&text[..hide.start], &text[hide.end..]] {
                let (to, more) = rest.split_at_mut(from.len());
                jobs.push(Mutex::new((from, to)));
                rest = more;
            }
        }
        let copy = |i: usize| {
            let (from, to) = &mut *jobs[i].lock().unwrap();
            let mut all = 0;
            // Each piece is looked at while it is in the cache.
            for (from, to) in from.chunks(4096).zip(to.chunks_mut(4096)) {
                // SAFETY: a `u8` is also a `MaybeUninit<u8>`.
                to.copy_from_slice(unsafe { &*(from as *const [u8] as *const [MaybeUninit<u8>]) });
                all |= from.iter().fold(0, |a, c| a | c);
            }
            all < 128
        };
        if size < 4 << 20 {
            // To start threads takes longer.
            (0..jobs.len()).map(copy).fold(true, |a, b| a & b)
        } else {
            each(size, jobs.len(), copy).into_iter().all(|a| a)
        }
    }

    /// The text, with a zero after it.
    pub fn join(mut self) -> Vec<u8> {
        if self.0.len() == 1 && self.0[0].1.is_empty() {
            let mut text = self.0.pop().unwrap().0;
            text.push(0);
            return text;
        }
        let size = self.size();
        let mut text = Vec::with_capacity(size + 1);
        self.copy_to(&mut text.spare_capacity_mut()[..size]);
        // SAFETY: all of it was filled.
        unsafe { text.set_len(size) };
        text.push(0);
        text
    }
}

/// Parts of a text in which other cores find the tokens.
pub struct Feed {
    starts: Vec<usize>,
    next: AtomicUsize,
    done: Vec<AtomicBool>,
    workers: Vec<Mutex<Model>>,
}

impl Feed {
    /// Does the next part. False if there is none left.
    fn work(&self) -> bool {
        let i = self.next.fetch_add(1, Ordering::Relaxed);
        if i >= self.starts.len() {
            return false;
        }
        // Also after a panic: the lock is then poisoned, which ends `next_part`.
        struct Done<'a>(&'a AtomicBool);
        impl Drop for Done<'_> {
            fn drop(&mut self) {
                self.0.store(true, Ordering::Release);
            }
        }
        let _done = Done(&self.done[i]);
        self.workers[i].lock().unwrap().read_tokens(&self.starts[i + 1..]);
        true
    }
}

/// Runs `work` with `n` other models, each on its own core, and gives them
/// back with what it returned.
fn workers(
    mut pool: Vec<Model>,
    size: usize,
    n: usize,
    work: impl Fn(usize, &mut Model) -> bool + Sync,
) -> (Vec<Model>, Vec<bool>) {
    if pool.len() < n {
        pool.resize_with(n, Model::default);
    }
    let slots: Vec<_> = pool[..n].iter_mut().map(Mutex::new).collect();
    let good = each(size, n, |i| work(i, &mut slots[i].lock().unwrap()));
    for w in &mut pool {
        // It must not outlive the text.
        w.src = Text::default();
    }
    (pool, good)
}

/// Parts of `n` things that take long.
pub fn ranges(size: usize, n: usize) -> Option<Vec<Range<usize>>> {
    let count = (n / (part() / 4096).max(1)).min(24);
    (large(size) && count > 1).then(|| (0..count).map(|i| n * i / count..n * (i + 1) / count).collect())
}

/// The parts of sections that have so many items each: section, first item,
/// and the one after the last. None if a file of `size` bytes is too small.
pub fn sections(size: usize, items: impl Iterator<Item = usize>) -> Option<Vec<(usize, Range<usize>)>> {
    if !large(size) {
        return None;
    }
    let some = (part() / 256).max(1);
    let mut parts = Vec::new();
    for (s, n) in items.enumerate() {
        let count = (n / some).clamp(1, 32);
        parts.extend((0..count).map(|i| (s, n * i / count..n * (i + 1) / count)));
    }
    Some(parts)
}

impl Model {
    /// Reads as many items of the list number `at`, whose start tag was read
    /// last, as it can. The caller goes on from there. False if it read none.
    pub fn read_split(&mut self, at: usize) -> R<bool> {
        if self.alone || !large(self.n - self.pos) {
            return Ok(false);
        }
        let starts = self.parts(at);
        if starts.len() < 2 {
            return Ok(false);
        }
        let pool = std::mem::take(&mut self.pool);
        let main = &*self;
        let (pool, good) = workers(pool, self.n, starts.len(), |i, w| {
            w.fork(main, starts[i]);
            w.read_part(at, starts.get(i + 1).copied()).is_ok()
        });
        let good = good.iter().take_while(|g| **g).count();
        // What `join` has added stays, so if it fails all has to be read again.
        let joined = self.join(&pool[..good]);
        self.alone = joined.is_err();
        self.pool = pool;
        joined.map(|_| good > 0)
    }

    /// `parse`, with other cores that find the tokens for it.
    pub fn parse_split(&mut self) -> R<()> {
        let count = (self.n / part() * 2).min(24);
        if count < 4 || cores() < 2 {
            return self.parse();
        }
        let mut starts = vec![0];
        let size = self.n / count;
        // The first parts are short, as the parser waits for them.
        for at in [size / 8, size / 4, size / 2].into_iter().chain((1..count).map(|i| size * i)) {
            let p = line_after(&self.src[..self.n], at);
            if p > starts[starts.len() - 1] && p < self.n {
                starts.push(p);
            }
        }
        let mut pool = std::mem::take(&mut self.pool);
        if pool.len() < starts.len() {
            pool.resize_with(starts.len(), Model::default);
        }
        for (w, start) in pool.iter_mut().zip(&starts) {
            // SAFETY: it is taken away again below, and by `reset` after a panic.
            w.src = unsafe { self.src.share() };
            w.n = self.n;
            w.pos = *start;
        }
        let feed = Arc::new(Feed {
            done: starts.iter().map(|_| AtomicBool::new(false)).collect(),
            starts,
            next: AtomicUsize::new(0),
            workers: pool.into_iter().map(Mutex::new).collect(),
        });
        self.ahead = Ahead { feed: Some(feed.clone()), then: Some(0), ..Ahead::default() };
        let parsed = std::thread::scope(|s| {
            for _ in 1..team(self.n) {
                // If there is no thread to be had, this one does the work.
                let _ = std::thread::Builder::new().spawn_scoped(s, || while feed.work() {});
            }
            let parsed = self.parse();
            feed.next.store(usize::MAX / 2, Ordering::Relaxed);
            parsed
        });
        self.ahead = Ahead::default();
        for w in Arc::into_inner(feed).into_iter().flat_map(|f| f.workers) {
            let mut w = w.into_inner().unwrap();
            w.src = Text::default();
            self.pool.push(w);
        }
        parsed
    }

    /// Goes on to the next part of the feed, or to the text after it.
    pub fn next_part(&mut self) {
        let Some(feed) = self.ahead.feed.clone() else { return };
        let Some(i) = self.ahead.then else {
            self.pos = self.ahead.end;
            self.ahead.feed = None;
            return;
        };
        while !feed.done[i].load(Ordering::Acquire) {
            if !feed.work() {
                std::thread::yield_now();
            }
        }
        let mut w = feed.workers[i].lock().unwrap();
        let extra = self.extra.len() as u32;
        self.extra.extend_from_slice(&w.extra);
        self.ahead.part.syms.clear();
        for s in &w.syms {
            let known = self.intern_known(*s);
            self.ahead.part.syms.push(known);
        }
        self.ahead.part.extra = extra;
        std::mem::swap(&mut self.ahead.part.tokens, &mut w.ahead.part.tokens);
        self.ahead.at = 0;
        self.ahead.end = w.pos;
        // A part that began inside of a text is skipped by the one before it.
        self.ahead.then = feed.starts.binary_search(&w.pos).ok().filter(|k| *k > i);
    }

    /// Finds the tokens from `pos` on until one of the other parts begins.
    fn read_tokens(&mut self, mut ends: &[usize]) {
        self.extra.clear();
        self.clear_symbols();
        let mut tokens = std::mem::take(&mut self.ahead.part.tokens);
        tokens.clear();
        // Whatever stops it, the tokens up to `pos` are right.
        while self.next().is_ok() && self.tk.k != T_EOF {
            tokens.push(self.tk);
            if self.tk.k == b'\n' {
                while ends.first().is_some_and(|e| *e < self.pos) {
                    ends = &ends[1..];
                }
                if ends.first() == Some(&self.pos) {
                    break;
                }
            }
        }
        self.ahead.part.tokens = tokens;
    }

    /// Where the parts of the list begin.
    fn parts(&self, at: usize) -> Vec<usize> {
        let mut starts = Vec::new();
        let src = &self.src[..self.n];
        let first = match src[self.pos..].iter().position(|c| !matches!(c, b' ' | b'\n' | b'\t')) {
            Some(i) => self.pos + i,
            None => return starts,
        };
        let line = match src[self.pos..first].iter().rposition(|c| *c == b'\n') {
            Some(i) => self.pos + i + 1,
            None => return starts,
        };
        let indent = &src[line..first];
        let (mut lo, mut hi) = (first, self.n);
        while hi - lo > part() / 2 {
            let mid = lo + (hi - lo) / 2;
            match item_after(src, mid, indent, at) {
                Some(_) => lo = mid,
                None => hi = mid,
            }
        }
        let count = ((hi - first) / part()).min(16);
        if count < 2 {
            return starts;
        }
        starts.push(first);
        for i in 1..count {
            if let Some(p) = item_after(src, first + (hi - first) / count * i, indent, at) {
                if p > starts[starts.len() - 1] {
                    starts.push(p);
                }
            }
        }
        starts
    }

    /// Makes this a worker that goes on from `main` at `pos`.
    fn fork(&mut self, main: &Model, pos: usize) {
        // SAFETY: `read_split` takes it away again before it returns.
        self.src = unsafe { main.src.share() };
        self.n = main.n;
        self.pos = pos;
        self.extra.clone_from(&main.extra);
        self.html.clear();
        // Notes that start at 0 are none.
        self.html.push(b' ');
        self.table.clone_from(&main.table);
        self.syms.clone_from(&main.syms);
        // Only the bodies of functions are looked at again.
        self.nodes.clear();
        if !main.sb.lambdas.is_empty() {
            self.nodes.extend_from_slice(&main.nodes);
        }
        self.res.clear();
        self.hists.clear();
        self.x.ns.clone_from(&main.x.ns);
        self.sb.fork(&main.sb);
    }

    fn read_part(&mut self, at: usize, end: Option<usize>) -> R<()> {
        let end = match end {
            Some(e) => e,
            None => {
                while self.child()? {
                    self.item(at)?;
                }
                return Ok(());
            }
        };
        while self.pos != end {
            if !self.child()? || self.x.name.off as usize > end {
                bail!();
            }
            self.item(at)?;
            self.space();
        }
        Ok(())
    }

    fn join(&mut self, workers: &[Model]) -> R<()> {
        let n = self.syms.len();
        let before: Vec<u8> = self.syms.iter().map(|s| s.qual).collect();
        let extra = self.extra.len() as u32;
        let nodes = if self.sb.lambdas.is_empty() { 0 } else { self.nodes.len() as u32 };
        let bvars = self.sb.bvars.len();
        let lambdas = self.sb.lambdas.len();
        let mut syms: Vec<u32> = Vec::new();
        for w in workers {
            let lambda = (self.sb.lambdas.len() - lambdas) as u32;
            let mut shift = Shift {
                n: n as u32,
                syms: &[],
                extra,
                by: self.extra.len() as u32 - extra,
                html: self.html.len() as u32 - 1,
                nodes,
                node: self.nodes.len() as u32 - nodes,
                res: self.res.len() as u32,
                info: self.sb.infos.len() as u32,
                term: self.sb.terms.len() as u32,
            };
            self.extra.extend_from_slice(&w.extra[extra as usize..]);
            self.html.extend_from_slice(&w.html[1..]);
            for (i, s) in w.syms[..n].iter().enumerate() {
                if s.qual != before[i] {
                    let x = &mut self.syms[i];
                    if x.qual != before[i] {
                        bail!();
                    }
                    x.qual = s.qual;
                    x.var = if s.qual == D_FUNC { s.var + lambda } else { s.var };
                }
            }
            syms.clear();
            for s in &w.syms[n..] {
                let known = self.syms.len();
                let i = self.intern_known(Sym { name: shift.text(s.name), qual: 0xff, var: NONE, ..*s });
                let x = &mut self.syms[i as usize];
                if s.qual != 0xff {
                    if x.qual != 0xff || (s.qual == D_LOCAL && i as usize != known) {
                        bail!();
                    }
                    x.qual = s.qual;
                    x.var = if s.qual == D_FUNC { s.var + lambda } else { s.var };
                }
                syms.push(i);
            }
            shift.syms = &syms;
            self.nodes.extend(w.nodes[nodes as usize..].iter().map(|x| shift.node(*x)));
            self.res.extend(w.res.iter().map(|x| shift.text(*x)));
            self.sb.join(&w.sb, &shift, bvars, lambdas)?;
        }
        if let Some(w) = workers.last() {
            self.pos = w.pos;
        }
        Ok(())
    }
}

/// What to add to the indices of a worker.
pub struct Shift<'a> {
    /// The symbols of the worker from `n` on.
    n: u32,
    syms: &'a [u32],
    /// Text in `Model::extra` from `extra` on moves by `by`.
    extra: u32,
    by: u32,
    html: u32,
    /// Nodes from `nodes` on move by `node`.
    nodes: u32,
    node: u32,
    res: u32,
    pub info: u32,
    pub term: u32,
}

impl Shift<'_> {
    #[inline(always)]
    pub fn sym(&self, s: u32) -> u32 {
        if s < self.n || s == NONE {
            s
        } else {
            self.syms[(s - self.n) as usize]
        }
    }

    #[inline(always)]
    pub fn text(&self, s: Str) -> Str {
        let moves = s.off & EXTRA != 0 && s.off & !EXTRA >= self.extra;
        Str { off: s.off + if moves { self.by } else { 0 }, len: s.len }
    }

    #[inline(always)]
    pub fn root(&self, n: u32) -> u32 {
        if n == NONE || n < self.nodes {
            n
        } else {
            n + self.node
        }
    }

    #[inline(always)]
    fn node(&self, mut x: Node) -> Node {
        match x.op {
            N_NAME => x.a = self.sym(x.a),
            N_INT | N_REAL => x.a = self.text(Str { off: x.a, len: x.b }).off,
            _ if x.n > 0 => {
                x.a = self.root(x.a);
                x.b = self.root(x.b);
            }
            _ => {}
        }
        x.next = self.root(x.next);
        x
    }

    pub fn obj(&self, o: Obj) -> Obj {
        Obj {
            id: self.sym(o.id),
            meta: self.text(o.meta),
            name: self.text(o.name),
            sbo: o.sbo,
            info: if o.info == NONE { NONE } else { o.info + self.info },
        }
    }

    pub fn info(&self, i: Info) -> Info {
        let html = Str { off: if i.html.off == 0 { 0 } else { i.html.off + self.html }, len: i.html.len };
        Info { t0: i.t0 + self.term, t1: i.t1 + self.term, html }
    }

    pub fn term(&self, t: Term) -> Term {
        Term { qual: t.qual, r0: t.r0 + self.res, r1: t.r1 + self.res }
    }

    pub fn num(&self, n: Num) -> Num {
        Num { s: self.text(n.s), ..n }
    }

    pub fn quantity(&self, q: Quantity) -> Quantity {
        Quantity { o: self.obj(q.o), size: self.num(q.size), units: self.sym(q.units), ..q }
    }

    pub fn rule(&self, r: Rule) -> Rule {
        Rule { sym: self.sym(r.sym), root: self.root(r.root), rate: r.rate }
    }
}

/// The start of a line after `from` that is not in a text, as far as the next
/// quotes tell: `x notes ```` opens one, and a line of its own closes it.
fn line_after(src: &[u8], from: usize) -> usize {
    let near = &src[..src.len().min(from + part() / 2)];
    let mut i = from;
    loop {
        i = find(near, i, |c| c == b'`');
        if i == near.len() || src[i..].starts_with(b"```") {
            break;
        }
        i += 1;
    }
    let inside = i < near.len() && i > 0 && src[i - 1] == b'\n';
    let line = find(src, if inside { i } else { from }, |c| c == b'\n');
    (line + 1).min(src.len())
}

/// The first item of the list number `at` that begins a line after `from`, as
/// far as the indentation tells.
fn item_after(src: &[u8], from: usize, indent: &[u8], at: usize) -> Option<usize> {
    let mut i = from;
    loop {
        i += src[i..].iter().position(|c| *c == b'\n')? + 1;
        let line = &src[i..];
        if line.starts_with(indent) && line.get(indent.len()) == Some(&b'<') {
            let tag = &line[indent.len() + 1..];
            if ITEMS[at].iter().any(|t| tag.starts_with(t) && tag.get(t.len()).is_some_and(|c| matches!(c, b' ' | b'\n' | b'\t' | b'>'))) {
                return Some(i + indent.len());
            }
            if tag[0] != b'/' && tag[0] != b'!' {
                return None;
            }
        } else {
            let k = line.iter().take_while(|c| matches!(c, b' ' | b'\t')).count();
            if k < indent.len() && (line[k..].starts_with(b"</listOf") || line[k..].starts_with(b"</fbc:listOf") || line[k..].starts_with(b"</model")) {
                return None;
            }
        }
    }
}
