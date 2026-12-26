//! From Antimony text to SBML without going through libSBML.
//!
//! `Model::load` reads a model and `Model::sbml` writes it. Both give up on
//! anything that they are not sure to treat exactly as libAntimony does, and
//! the caller then falls back to the C++ implementation.

pub mod annotation;
pub mod antimony;
pub mod fbc;
pub mod finish;
pub mod formula;
pub mod lex;
pub mod markdown;
pub mod mathml;
pub mod model;
pub mod names;
pub mod notes;
pub mod num;
pub mod parse;
pub mod replay;
pub mod sbml;
pub mod split;
pub mod units;
pub mod write;
pub mod xml;

pub use model::{Model, R};
use split::Pieces;

impl Model {
    pub fn load(&mut self, text: &[u8]) -> R<()> {
        self.reset(text)?;
        // Room for as many names as there usually are.
        let names = (text.len() / 64).next_power_of_two().min(1 << 16);
        if names > self.table.len() {
            self.table = vec![0; names];
        }
        self.parse_split()?;
        self.finish()?;
        self.c_name = [self.b(self.id), b"\0"].concat();
        Ok(())
    }

    /// Reads SBML, for `antimony`.
    pub fn load_sbml(&mut self, text: &[u8]) -> R<()> {
        // XML has only one kind of line end.
        let mut t = Vec::new();
        let mut text = text;
        if self.reset(text)? {
            t.reserve(text.len());
            for (i, c) in text.iter().enumerate() {
                match c {
                    b'\r' if text.get(i + 1) == Some(&b'\n') => {}
                    b'\r' => t.push(b'\n'),
                    c => t.push(*c),
                }
            }
            text = &t;
            self.reset(text)?;
        }
        self.alone = false;
        let mut read = self.read_sbml();
        if read.is_err() && self.alone {
            self.reset(text)?;
            read = self.read_sbml();
        }
        read?;
        self.check_sbml()?;
        self.replay()?;
        self.c_name = [self.b(self.id), b"\0"].concat();
        Ok(())
    }

    /// The Antimony of a model that `load_sbml` read.
    pub fn antimony(&self, header: &[u8], mut buffer: Vec<u8>) -> Pieces {
        buffer.clear();
        buffer.extend_from_slice(header);
        antimony::write(self, buffer)
    }

    pub fn sbml(&self, header: &[u8], buffer: Vec<u8>) -> R<Pieces> {
        write::write(self, header, buffer)
    }
}

/// The interface that `src/fastpath.cpp` uses.
#[cfg_attr(test, allow(dead_code))]
mod ffi {
    use crate::split::Pieces;
    use crate::{Model, R};
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::ffi::c_void;
    use std::mem::ManuallyDrop;
    use std::ptr::null_mut;
    use std::slice::{from_raw_parts, from_raw_parts_mut};

    extern "C" {
        fn malloc(n: usize) -> *mut c_void;
        fn realloc(p: *mut c_void, n: usize) -> *mut c_void;
        fn free(p: *mut c_void);
    }

    /// The allocator of C, so that C can free what `antimony_fast_sbml` gives.
    struct Malloc;

    #[global_allocator]
    static MALLOC: Malloc = Malloc;

    /// Whether `malloc` promises this alignment. Nothing that C gets needs more.
    fn small(l: &Layout) -> bool {
        l.align() <= 2 * size_of::<usize>()
    }

    // SAFETY: the layout decides who allocates, and it is the same in all calls for `p`.
    unsafe impl GlobalAlloc for Malloc {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            if small(&l) { malloc(l.size()).cast() } else { System.alloc(l) }
        }

        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            if small(&l) { free(p.cast()) } else { System.dealloc(p, l) }
        }

        unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
            if small(&l) { realloc(p.cast(), n).cast() } else { System.realloc(p, l, n) }
        }
    }

    #[no_mangle]
    pub extern "C" fn antimony_fast_new() -> *mut Model {
        Box::into_raw(Box::default())
    }

    /// # Safety
    /// `model` comes from `antimony_fast_new` and is not used again.
    #[no_mangle]
    pub unsafe extern "C" fn antimony_fast_free(model: *mut Model) {
        drop(Box::from_raw(model))
    }

    /// A bug in here must not end the program: the C++ code takes over.
    fn safely<T>(work: impl FnOnce() -> R<T>) -> R<T> {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).unwrap_or(Err("panic"))
    }

    /// Gives memory for that many bytes, or null.
    type Place = unsafe extern "C" fn(usize) -> *mut u8;

    /// Runs `write` and gives its text, with a zero after it, in new memory.
    /// Or without the zero in the memory that `place` gives, if all is ASCII.
    /// Null if that cannot be.
    unsafe fn given(m: &Model, place: Option<Place>, write: impl FnOnce(Vec<u8>) -> R<Pieces>) -> *mut u8 {
        // A larger model is written in pieces.
        let buffer = || Vec::with_capacity(4 * m.n.min(1 << 18) + 4096);
        let text = match place {
            None => safely(|| Ok(ManuallyDrop::new(write(buffer())?.join()).as_mut_ptr())),
            Some(_) if m.not_ascii => return null_mut(),
            Some(place) => safely(|| {
                let text = write(buffer())?;
                let size = text.size();
                let to = place(size);
                let filled = !to.is_null() && text.copy_to(from_raw_parts_mut(to.cast(), size));
                Ok(if filled { to } else { null_mut() })
            }),
        };
        text.unwrap_or(null_mut())
    }

    /// # Safety
    /// As in C: valid pointers, and `n` readable bytes at `text`.
    #[no_mangle]
    pub unsafe extern "C" fn antimony_fast_load(model: *mut Model, text: *const u8, n: usize, sbml: bool) -> bool {
        let text = from_raw_parts(text, n);
        let m = &mut *model;
        safely(|| if sbml { m.load_sbml(text) } else { m.load(text) }).is_ok()
    }

    /// # Safety
    /// As in C. What it gives is valid until the next load.
    #[no_mangle]
    pub unsafe extern "C" fn antimony_fast_text(model: *const Model, n: *mut usize) -> *const u8 {
        let m = &*model;
        *n = m.n;
        m.src.as_ptr()
    }

    /// The name of the model, ended by a zero.
    ///
    /// # Safety
    /// As in C. What it gives is valid until the next load.
    #[no_mangle]
    pub unsafe extern "C" fn antimony_fast_name(model: *const Model) -> *const u8 {
        (*model).c_name.as_ptr()
    }

    /// The SBML of the model, which the caller must `free` unless `place` made
    /// room for it. Null if only the C++ code can write it, or if it is not
    /// ASCII and there is a `place`.
    ///
    /// # Safety
    /// As in C.
    #[no_mangle]
    pub unsafe extern "C" fn antimony_fast_sbml(
        model: *const Model,
        header: *const u8,
        n: usize,
        place: Option<Place>,
    ) -> *mut u8 {
        let m = &*model;
        given(m, place, |buffer| m.sbml(from_raw_parts(header, n), buffer))
    }

    /// The Antimony of a model that was loaded from SBML, which the caller
    /// must `free` unless there is a `place`, as above.
    ///
    /// # Safety
    /// As in C.
    #[no_mangle]
    pub unsafe extern "C" fn antimony_fast_antimony(
        model: *const Model,
        header: *const u8,
        n: usize,
        place: Option<Place>,
    ) -> *mut u8 {
        let m = &*model;
        given(m, place, |buffer| Ok(m.antimony(from_raw_parts(header, n), buffer)))
    }
}
