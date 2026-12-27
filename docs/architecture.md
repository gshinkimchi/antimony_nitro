# How Antimony is built, and where the time went

Antimony is a C++ library that converts between the Antimony language and SBML. This describes how it is put together, what this fork changed, and what still makes the code hard to work on.

The words module, interface, depth, seam and locality are used as in Matt Pocock's `codebase-design` skill. The review follows the steps of the "improve codebase architecture" skill from the same collection: look first at what changes most, apply the deletion test, and prefer the change that gives the most locality. Its questions to the user were skipped. "`Module`" in code style is Antimony's class.

## Structure

| Part | Files | Job |
|---|---|---|
| Public interface | `antimony_api.{h,cpp}` | C functions such as `loadAntimonyString` and `getSBMLString` |
| Fast path (new) | `fastpath.{h,cpp}`, `fast/` | Answers those functions in Rust when it can |
| Parser | `antimony.ypp` (and the generated `antimony.tab.cpp`) | Bison grammar and a hand-written lexer |
| Registry | `registry.cpp` | One global object, `g_registry`: files, models, errors, warnings |
| Model | `module.cpp`, `variable.cpp`, `formula.cpp`, `reactantlist.cpp` | The model in memory |
| SBML | `module-sbml.cpp`, `sbmlx.cpp` | Converts the model to and from libSBML objects |
| CellML (new) | `cellml.{h,cpp}` | Translates between CellML and SBML text |
| Matlab (new) | `matlab.{h,cpp}` | Writes CellML text as a Matlab function |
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
- **CellML as a module of its own.** The remains of the old CellML code were spread over `Module`, `Variable`, `Formula` and `Registry`, behind `#ifndef`. Now `cellml.h` has three functions that take and return text, and no other part knows about CellML. Matlab has one function of the same kind, which starts from the CellML text. There, species and reactions are equations already, so it is short.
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

**What it accepts decides the speed.** For the SBML files of BioModels, the Rust code needs a small part of the total time, and the few files that it declines need the rest. So accepting one more kind of file saves more than making the Rust code faster. [results.md](results.md) has the numbers.

**Several cores.** `fast/src/split.rs` holds all of it. If the parts don't fit together, the text is read again on one core. The parts of a file are read by separate models and joined in the order of the file, so the result cannot depend on timing. An Antimony text has to be parsed in order, so there the other cores only prepare the work: they find the tokens, recognize simple statements, and write the HTML of notes. The parser takes what is ready.

**Where the bugs were decides where the modules are.** `sbml.rs` had changed most, had grown to 2,400 lines, and nearly every error that the random tests found came from two concerns inside it. Both are modules now:

- `names.rs` knows what the ids of a file stand for and what Antimony calls them. Its interface is `declare`, `declare_local`, `event_id` and `fix_names`. Which names are reserved, which level renames what, and when a new name could clash was spread over the readers of reactions, events and units before.
- `annotation.rs` knows what Antimony keeps of an annotation: references, creators and dates. Its interface is one function, `read_annotation`.

Both pass the deletion test: without them, their rules would go back to several callers. No interface that C++ sees has changed, and the output was compared again after the move.

The files of the crate are listed in [fast/README.md](../fast/README.md).

## Where the design still makes work hard

These were not changed. Each would touch much of the code and make it hard to take updates from upstream.

1. **Global state.** `g_registry` is used more than 1,300 times. Two models cannot load at the same time, and no part can be tested alone. Passing the registry in as an argument would fix both.
2. **One class for everything.** `Variable` stands for species, reactions, events, colours and more, told apart by a type value. Adding a type means visiting about 42 `switch` cases.
3. **Repeated branches for layout groups.** `layoutWrapper.cpp` tests `group == "reaction"` 18 times. A table from property and group to setter would make this module deeper and most of those branches unnecessary.
4. **The model is only checked as SBML.** Errors come from libSBML after conversion, so they often lack the line in the user's file. Checks in `Module::Finalize` are the place to improve this, as done for issue 189.
5. **Loading checks a second document.** Every model that the C++ code loads from SBML is written as SBML again, read and validated, because some errors show only there. For models with a layout, that is about half of the time. Doing without it needs a proof that no error is lost, for each kind of element.
6. **SBMLNetwork looks everything up by id.** Each property of each glyph is a new linear search. This is now the main cost for large models with a layout. The fix belongs in SBMLNetwork: accept the object, not its id.
