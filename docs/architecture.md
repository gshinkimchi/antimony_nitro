# How Antimony is built, and where the time went

Antimony is a C++ library that converts between the Antimony language and SBML. This describes how it is put together, what this fork changed, and what still makes the code hard to work on.

The words module, interface, depth, seam and locality are used as in Matt Pocock's `codebase-design` skill. The "improve codebase architecture" skill was not installed, so this review used that one. "`Module`" in code style is Antimony's class.

## Structure

| Part | Files | Job |
|---|---|---|
| Public interface | `antimony_api.{h,cpp}` | C functions such as `loadAntimonyString` and `getSBMLString` |
| Fast path (new) | `fastpath.{h,cpp}`, `fast/` | Answers those functions in Rust when it can |
| Parser | `antimony.ypp` (and the generated `antimony.tab.cpp`) | Bison grammar and a hand-written lexer |
| Registry | `registry.cpp` | One global object, `g_registry`: files, models, errors, warnings |
| Model | `module.cpp`, `variable.cpp`, `formula.cpp`, `reactantlist.cpp` | The model in memory |
| SBML | `module-sbml.cpp`, `sbmlx.cpp` | Converts the model to and from libSBML objects |
| Layout | `layoutWrapper.cpp`, `autolayout/` | Diagram settings and automatic node placement |

Loading Antimony used to work like this:

1. Parse the text into `Module` and `Variable` objects.
2. Build hierarchical SBML from them, including the automatic layout.
3. Write that SBML as XML, read it back, flatten it and validate it.
4. When `getSBMLString` is called, build the plain SBML from scratch, automatic layout included.

Nearly all the time went into steps 2 to 4, and very little into parsing.

## What changed

- **Validate once.** A model without submodels or ports is validated as plain SBML, and that document is kept for export. If there are errors, the hierarchical version is checked as well, so error messages stay as complete as before.
- **Warnings only when asked.** libSBML words some warnings differently for hierarchical SBML, and repeats most of them. `CompleteSBMLMessages` makes that list when `getSBMLWarnings` or `getSBMLInfoMessages` is called, so it is the same as before, and loading does not wait for it.
- **Lay out only when exporting.** Validation doesn't depend on where nodes are, so loading skips the automatic layout.
- **Fast layout behind the same interface.** `autolayout/` replaces three SBMLNetwork files at link time. No caller changed. This is a real seam: two implementations satisfy it.
- **One function to validate.** `checkConsistencyExceptUnits` holds the workaround for libSBML's slow text-glyph rule. It has several callers and one place to fix.
- **Lookups by hash.** Symbols are indexed while SBML is being created, and layout nodes by id.

## The Rust fast path

The changes above removed repeated work, and made large models 2 to 3 times faster to load. What was left was the work of libSBML itself: building a tree of objects for a document, checking it, and writing it out again. Most callers never look at those objects. They load a model only to get it in the other format.

So the fork has a second implementation of that one job, in Rust, in `fast/`.

```
             antimony_api.cpp   (the C functions, unchanged for callers)
                    |
              FastPath (seam)
               /         \
   fast/ (Rust)           Modules + libSBML (C++)
   sure of the result     everything else
```

**The seam.** `FastPath` in `src/fastpath.h` is the interface. It either answers or says that it cannot, and then the C++ code does what it always did. Two implementations meet there, so it is a real seam.

**The interface stays small.** The rest of the library knows two things about the fast path: a load may have been taken by it, and `RegistryWithModules()` must be used to reach the registry. That function builds the C++ `Module`s from the loaded text if nothing has needed them yet. In `antimony_api.cpp` the name `g_registry` stands for it, so no function can forget it.

**One rule decides what it accepts.** It must be sure to write the same bytes as the C++ code. If not, it declines. This gives the module depth: callers get the speed without a new option, a new error or a new difference to learn. It also makes testing simple, because the C++ code is the expected result for any input.

**Several cores.** `fast/src/split.rs` holds all of it. The parts of a file are read by separate models and joined in the order of the file, so the result cannot depend on timing.

The files of the crate are listed in [fast/README.md](../fast/README.md).

## Where the design still makes work hard

These were not changed. Each would touch much of the code and make it hard to take updates from upstream.

1. **Global state.** `g_registry` is used more than 1,300 times. Two models cannot load at the same time, and no part can be tested alone. Passing the registry in as an argument would fix both.
2. **One class for everything.** `Variable` stands for species, reactions, events, colours and more, told apart by a type value. Adding a type means visiting about 42 `switch` cases.
3. **Repeated branches for layout groups.** `layoutWrapper.cpp` tests `group == "reaction"` 18 times. A table from property and group to setter would make this module deeper and most of those branches unnecessary.
4. **The model is only checked as SBML.** Errors come from libSBML after conversion, so they often lack the line in the user's file. Checks in `Module::Finalize` are the place to improve this, as done for issue 189.
5. **SBMLNetwork looks everything up by id.** Each property of each glyph is a new linear search. This is now the main cost for large models with a layout. The fix belongs in SBMLNetwork: accept the object, not its id.
