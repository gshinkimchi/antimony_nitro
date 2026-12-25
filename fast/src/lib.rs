//! From Antimony text to SBML without going through libSBML.
//!
//! `Model::load` reads a model and `Model::sbml` writes it. Both give up on
//! anything that they are not sure to treat exactly as libAntimony does, and
//! the caller then falls back to the C++ implementation.

pub mod antimony;
pub mod fbc;
pub mod finish;
pub mod formula;
pub mod lex;
pub mod markdown;
pub mod mathml;
pub mod model;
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

impl Model {
    pub fn load(&mut self, text: &[u8]) -> R<()> {
        self.reset(text)?;
        self.read_ahead();
        self.parse()?;
        self.finish()?;
        self.c_name = [self.b(self.id), b"\0"].concat();
        Ok(())
    }

    /// Reads SBML, for `antimony`.
    pub fn load_sbml(&mut self, text: &[u8]) -> R<()> {
        // XML has only one kind of line end.
        if self.reset(text)? {
            let mut t = Vec::with_capacity(text.len());
            for (i, c) in text.iter().enumerate() {
                match c {
                    b'\r' if text.get(i + 1) == Some(&b'\n') => {}
                    b'\r' => t.push(b'\n'),
                    c => t.push(*c),
                }
            }
            self.reset(&t)?;
        }
        self.read_sbml()?;
        self.check_sbml()?;
        self.replay()?;
        self.c_name = [self.b(self.id), b"\0"].concat();
        Ok(())
    }

    /// The Antimony of a model that `load_sbml` read.
    pub fn antimony(&self, header: &[u8], mut buffer: Vec<u8>) -> Vec<u8> {
        buffer.clear();
        buffer.extend_from_slice(header);
        antimony::write(self, buffer)
    }

    pub fn sbml(&self, header: &[u8], buffer: Vec<u8>) -> R<Vec<u8>> {
        write::write(self, header, buffer)
    }
}

/// The interface that `src/fastpath.cpp` uses.
mod ffi {
    use crate::{Model, R};
    use std::alloc::{GlobalAlloc, Layout};
    use std::ffi::c_void;
    use std::slice::from_raw_parts;

    extern "C" {
        fn malloc(n: usize) -> *mut c_void;
        fn realloc(p: *mut c_void, n: usize) -> *mut c_void;
        fn free(p: *mut c_void);
    }

    /// The allocator of C, so that C can free what `antimony_fast_sbml` gives.
    struct Malloc;

    #[global_allocator]
    static MALLOC: Malloc = Malloc;

    // SAFETY: nothing in this crate needs more than the 16 bytes of alignment
    // (8 on 32-bit systems) that `malloc` promises; null is given otherwise.
    unsafe impl GlobalAlloc for Malloc {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            if l.align() > 2 * size_of::<usize>() {
                return std::ptr::null_mut();
            }
            malloc(l.size()).cast()
        }

        unsafe fn dealloc(&self, p: *mut u8, _: Layout) {
            free(p.cast())
        }

        unsafe fn realloc(&self, p: *mut u8, _: Layout, n: usize) -> *mut u8 {
            realloc(p.cast(), n).cast()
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

    fn given(text: R<Vec<u8>>) -> *mut u8 {
        match text {
            Ok(mut out) => {
                out.push(0);
                std::mem::ManuallyDrop::new(out).as_mut_ptr()
            }
            Err(_) => std::ptr::null_mut(),
        }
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

    /// The SBML of the model, which the caller must `free`; null if only the
    /// C++ code can write it.
    ///
    /// # Safety
    /// As in C.
    #[no_mangle]
    pub unsafe extern "C" fn antimony_fast_sbml(model: *const Model, header: *const u8, n: usize) -> *mut u8 {
        let m = &*model;
        given(safely(|| m.sbml(from_raw_parts(header, n), Vec::with_capacity(4 * m.n + 4096))))
    }

    /// The Antimony of a model that was loaded from SBML, which the caller
    /// must `free`; null if only the C++ code can write it.
    ///
    /// # Safety
    /// As in C.
    #[no_mangle]
    pub unsafe extern "C" fn antimony_fast_antimony(model: *const Model, header: *const u8, n: usize) -> *mut u8 {
        let m = &*model;
        given(safely(|| Ok(m.antimony(from_raw_parts(header, n), Vec::with_capacity(m.n + 4096)))))
    }
}
