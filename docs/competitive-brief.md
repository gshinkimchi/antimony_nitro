# Competitive brief: Antimony 3.3.0

Date: 2026-12-24, with the outcome added on 2026-12-25. Decision: what this fork of [sys-bio/antimony](https://github.com/sys-bio/antimony) should fix and speed up.

**How to read this.** Facts carry a link. *Inference* marks my own reasoning. Table ratings are my judgement from the linked sources; nothing here was benchmarked by me. For measurements of this fork see [results.md](results.md).

## What the fork did about it

| Problem | Upstream issue | In this fork |
|---|---|---|
| One layout statement makes loading take minutes | [191](https://github.com/sys-bio/antimony/issues/191) | Fixed |
| An `uncertParameter` without a value fails to load, with an error about the wrong element | [190](https://github.com/sys-bio/antimony/issues/190) | Fixed |
| Long expressions need `\` at each line end | [188](https://github.com/sys-bio/antimony/issues/188) | Fixed: lines continue inside parentheses |
| A `const` with a rule goes unnoticed | [189](https://github.com/sys-bio/antimony/issues/189) | Now a warning |
| Unsupported stoichiometry replacements go unnoticed | [63](https://github.com/sys-bio/antimony/issues/63) | Now a warning |
| Arrowhead styling | [121](https://github.com/sys-bio/antimony/issues/121) | Done |
| Large models are slow without a layout, too | None, see [bngsim 1951](https://github.com/lanl/bngsim/issues/1951) | Rust fast path |
| Charges of species are written as 0 for fbc versions 1 and 2 | None, found while testing | Fixed |
| A layout in a submodel is lost, and repeated species nodes cause an endless loop | None, found while testing | Fixed |
| `revertTo` damages models with conversion factors, and several models in one file lose settings | None, found while testing | Fixed |
| Parentheses in formulas from SBML are lost, which changes their value | None, found while testing | Fixed |
| CellML 2 | [86](https://github.com/sys-bio/antimony/issues/86) | [Done](cellml.md), without a new library |
| Matlab tab in the editor | [26](https://github.com/sys-bio/antimony/issues/26) | [Done](matlab.md) |
| Formulas that use a value of a submodel are rejected | None, found while testing | Fixed |

The rest of this document is the analysis from before that work.

## Bottom line

1. Fix the layout slowdown first. One layout statement makes a 200-reaction model take 14 s to load instead of 0.09 s ([#191](https://github.com/sys-bio/antimony/issues/191)).
2. Then profile large models that have no layout. A 17,516-reaction model spends about 78 s in libantimony ([bngsim #1951](https://github.com/lanl/bngsim/issues/1951)), and the layout fix probably will not help it (*inference*).
3. No rival found here covers Antimony's combination of a readable language, two-way SBML conversion and SBML packages. The nearest threat comes from the same lab: a pure-Rust Antimony with better error reporting ([PathwayDesigner-rs](https://github.com/sys-bio/PathwayDesigner-rs/tree/HEAD/crates/antimony)).

## 1. What users complain about

The tracker holds [97 issues, 8 of them open](https://github.com/sys-bio/antimony/issues?q=is%3Aissue). The maintainer filed 76. The other 21 came from 15 people, and each is counted once below.

| Theme (user-filed) | Count | Issues |
|---|---|---|
| Wrong, lossy or failed conversion | 8 | Open: [190](https://github.com/sys-bio/antimony/issues/190). Closed: [159](https://github.com/sys-bio/antimony/issues/159), [133](https://github.com/sys-bio/antimony/issues/133), [122](https://github.com/sys-bio/antimony/issues/122), [99](https://github.com/sys-bio/antimony/issues/99), [98](https://github.com/sys-bio/antimony/issues/98), [76](https://github.com/sys-bio/antimony/issues/76), [59](https://github.com/sys-bio/antimony/issues/59) |
| Speed and crashes | 3 | Open: [191](https://github.com/sys-bio/antimony/issues/191). Closed: [142](https://github.com/sys-bio/antimony/issues/142), [177](https://github.com/sys-bio/antimony/issues/177) |
| Missing language features | 3 | Open: [188](https://github.com/sys-bio/antimony/issues/188), [86](https://github.com/sys-bio/antimony/issues/86). Closed: [68](https://github.com/sys-bio/antimony/issues/68) |
| Wheels and API | 3 | Closed: [182](https://github.com/sys-bio/antimony/issues/182), [92](https://github.com/sys-bio/antimony/issues/92), [149](https://github.com/sys-bio/antimony/issues/149) |
| Confusing error messages | 2 | Closed: [85](https://github.com/sys-bio/antimony/issues/85), [53](https://github.com/sys-bio/antimony/issues/53) |
| Docs; simulator issue | 1 + 1 | Closed: [120](https://github.com/sys-bio/antimony/issues/120); [106](https://github.com/sys-bio/antimony/issues/106) |

The other four open issues are the maintainer's own: [189](https://github.com/sys-bio/antimony/issues/189) (`var` and `const` not enforced), [121](https://github.com/sys-bio/antimony/issues/121) (arrowhead styling), [63](https://github.com/sys-bio/antimony/issues/63) (warn about unsupported stoichiometry replacements) and [26](https://github.com/sys-bio/antimony/issues/26) (Matlab tab).

**What stands out**

- **Layout cost is paid twice.** The reporter traced #191 to a force-directed autolayout that runs once in `loadString` and again in `getSBMLString`. SBML files that contain a layout trigger it too, because Antimony writes the layout into its output. BNGsim [planned to strip layout statements](https://github.com/lanl/bngsim/issues/1951) before calling libantimony.
- **Errors can point at the wrong thing.** In #190 a missing `uncertParameter` value is reported against a sibling `uncertSpan`. The reporter says this cost "an afternoon".
- **Multi-line expressions work, but nobody knows.** A trailing `\` continues a line. The maintainer confirmed in #188 that it was undocumented.
- **Reported fixed:** the #142 crash (model history objects), the #177 Windows failure (UTF-8 and spaces) and the #182 wheel tags. Treat these as regression tests, not fork work.

**Downstream reports I could attribute to Antimony**

- **Tellurium (6):**
  - Name clashes: [349](https://github.com/sys-bio/tellurium/issues/349), [489](https://github.com/sys-bio/tellurium/issues/489) and [557](https://github.com/sys-bio/tellurium/issues/557).
  - Duplicate reaction IDs silently overwrite each other: [129](https://github.com/sys-bio/tellurium/issues/129). The maintainer says this is by design.
  - `piecewise` undocumented: [548](https://github.com/sys-bio/tellurium/issues/548).
  - A "memory leak": [551](https://github.com/sys-bio/tellurium/issues/551). It was really Tellurium not calling `clearPreviousLoads`.
- **MakeSBML (1):** a 1.8 MB model fails to load with an [ambiguous error](https://github.com/sys-bio/makesbml/issues/5).
- **VS Code extension:** [94 issues, 43 open](https://github.com/sys-bio/vscode-antimony/issues?q=is%3Aissue). Its README says [flux balance constraints and submodels are unsupported](https://github.com/sys-bio/vscode-antimony#readme). Users also dislike the [exact Python 3.10 requirement](https://github.com/sys-bio/vscode-antimony/issues/173), though a [recent update](https://github.com/sys-bio/vscode-antimony/pull/174) now installs components automatically.
- **Forums:** a Stack Overflow search for "antimony sbml" returned nothing. The one relevant forum thread I found concerns [model naming when flattening](https://groups.google.com/g/sbml-interoperability/c/fFLyG6qf3uA).

## 2. Alternatives

**Direct** (reads or writes Antimony, or a comparable text form of SBML)

- **[PathwayDesigner-rs](https://github.com/sys-bio/PathwayDesigner-rs/tree/HEAD/crates/antimony)** (Rust, Sauro lab, created October 2026). Parses Antimony and writes SBML, checked against 1,788 test models and 708 BioModels. Its Antimony crate does not read SBML, expand submodels or export fbc.
- **[antimony-rs](https://github.com/robertcprice/antimony-rs)** (Rust, independent, October 2026). Converts both ways for SBML core and simulates. Its README says it is "not full Antimony".
- **[SBML-shorthand](https://github.com/darrenjw/sbml-sh)**. Similar goal, smaller scope; its README warns of likely loss.
- **[libantimonyjs](https://github.com/sys-bio/libantimonyjs)**. The same C++ code compiled to WebAssembly, so fork speedups should carry over (*inference*).

**Indirect** (a different way to write the same models)

- **[BioNetGen](https://github.com/RuleWorld/bionetgen)**, **[PySB](https://pysb.readthedocs.io/en/stable/)** and **[Kappa](https://github.com/Kappa-Dev/KappaTools)**: rule-based. Better when species have many states; the [Antimony 3 paper](https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1014207) lists rule-based modelling as future work.
- **[Catalyst.jl](https://docs.sciml.ai/Catalyst/stable/)**: a Julia reaction language in the ModelingToolkit ecosystem. It imports SBML through [SBMLImporter](https://github.com/sebapersson/SBMLImporter.jl) or [SBMLToolkit](https://github.com/SciML/SBMLToolkit.jl).
- **[sbmlutils](https://github.com/matthiaskoenig/sbmlutils)** and **[libSBML](https://sbml.org/software/libsbml/)**: build SBML from Python code. sbmlutils now has a Rust engine.
- **[basiCO](https://github.com/copasi/basico)/COPASI**, **[iBioSim](https://github.com/MyersResearchGroup/iBioSim)** and **[bioCRNpyler](https://github.com/BuildACell/bioCRNpyler)**: tools that exchange SBML rather than rival languages.

**Low relevance:** [simpleSBML](https://github.com/sys-bio/simplesbml) (last push 2021), [rust_sbml](https://github.com/carrascomj/rust_sbml) (partial SBML core) and [libCellML](https://github.com/cellml/libcellml) (matters only for #86).

## 3. Feature comparison

"Not assessed" means I found no evidence either way.

| Capability | Why it matters | Antimony 3.3.0 | PathwayDesigner-rs | antimony-rs | BioNetGen / PySB | Catalyst + SBMLImporter | sbmlutils / libSBML | SBML-shorthand |
|---|---|---|---|---|---|---|---|---|
| Readability | The reason to use a text language | Strong | Strong | Strong | Strong for rules | Strong | Adequate | Adequate |
| SBML round trip | Models must survive sharing | Strong, with known losses [a] | Weak | Adequate | Weak [b] | Adequate [c] | Strong | Weak |
| comp | Reusable submodels | Strong | Absent | Weak | Not assessed | Absent | Strong | Not assessed |
| fbc | Metabolic models | Strong | Absent | Absent | Not assessed | Absent | Strong | Not assessed |
| Layout / render | Diagrams travel with the model | Adequate [d] | Adequate | Absent | Not assessed | Not assessed | Strong | Not assessed |
| distrib | Uncertainty and data ranges | Adequate (#190) | Not assessed | Absent | Not assessed | Not assessed | Strong | Not assessed |
| Load speed, large models | Repeated loads and scans | Weak | Not assessed | Not assessed | Strong for `.net` [e] | Not assessed | Strong on one model | Not assessed |
| Error messages | Beginners get stuck here | Adequate [f] | Strong [f] | Adequate | Not assessed | Not assessed | Not assessed | Not assessed |
| Multi-line expressions | Long `piecewise` formulas | Weak: `\` only | Not assessed | Not assessed | Not assessed | Strong (Julia) | Strong (Python) | Not assessed |
| Editor support | Daily writing speed | Adequate [g] | Not assessed | Not assessed | Adequate [g] | Strong (Julia) | Strong (Python) | Not assessed |
| Easy install | First five minutes | Strong; Absent on Linux ARM [h] | Weak: unpublished | Weak: source only | Weak: needs Perl | Adequate | Strong | Adequate |
| Maintenance | Will bugs get fixed? | Strong [i] | Strong, new | Weak: one burst | Adequate [j] | Strong | Strong | Weak |

- **[a]** Upstream now round-trips the [SBML Test Suite](https://github.com/sys-bio/antimony/releases/tag/v3.2.0) and curated BioModels. Known losses: [comments](https://github.com/sys-bio/antimony/blob/develop/doc/AntimonyTutorial.md), function definitions on import (since 2.15, same document), and the `constant` flag on [some boundary species](https://github.com/lanl/bngsim-benchmarks/blob/HEAD/docs/core_suites.md), whose values are unaffected.
- **[b]** PySB [exports SBML](https://pysb.readthedocs.io/en/stable/modules/export/sbml.html) but [imports it through BioNetGen's translator](https://pysb.readthedocs.io/en/stable/modules/importers/index.html).
- **[c]** SBMLImporter openly reports [1,266 of 1,821 test-suite cases passing](https://github.com/sebapersson/SBMLImporter.jl/blob/main/docs/src/support.md) and no hierarchical models. I found no equivalent published count for Antimony.
- **[d]** Covers ["the majority of constructs"](https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1014207), but slowly (#191).
- **[e]** BNGsim loads the 17,516-reaction model from `.net` in [0.1 s](https://github.com/lanl/bngsim/issues/1951).
- **[f]** The Antimony errors quoted in [#85](https://github.com/sys-bio/antimony/issues/85) and [#141](https://github.com/sys-bio/antimony/issues/141) give a line but no column. PathwayDesigner-rs reports [every problem at once, with line and column](https://github.com/sys-bio/PathwayDesigner-rs/tree/HEAD/crates/antimony).
- **[g]** Marketplace installs: [Antimony 7,819, last updated 2023-10](https://marketplace.visualstudio.com/items?itemName=stevem.vscode-antimony); [BioNetGen 3,149](https://marketplace.visualstudio.com/items?itemName=als251.bngl). Antimony also has an early [JetBrains plugin](https://github.com/dweindl/intellij-antimony).
- **[h]** [PyPI](https://pypi.org/project/antimony/3.3.0/#files) has four 3.3.0 wheels: macOS arm64 and x86_64, Linux x86_64 and Windows. There is no Linux ARM wheel and no source package. [python-libsbml](https://pypi.org/project/python-libsbml/5.22.0/#files) has both.
- **[i]** v3.3.0 shipped [2026-10-28](https://github.com/sys-bio/antimony/releases/tag/v3.3.0). Two people made at least 214 [commits](https://github.com/sys-bio/antimony/commits/develop) in the past year.
- **[j]** BioNetGen 2 is in [maintenance mode](https://github.com/RuleWorld/bionetgen#readme); PySB [1.17.0](https://github.com/pysb/pysb/releases/tag/v1.17.0) shipped in February 2026.

## 4. Published performance numbers

Hardware differs between rows, so do not compare rows from different sources.

| Tool | What was timed | Result | Setup | Source |
|---|---|---|---|---|
| Antimony 3.3.0 | 200 reactions, no layout | Load 0.09 s, export 0.01 s | Xeon Gold 6152, 1 core | [#191](https://github.com/sys-bio/antimony/issues/191) |
| Antimony 3.3.0 | Same, `model.layout = on` | Load 13.58 s, export 11.71 s | Same | [#191](https://github.com/sys-bio/antimony/issues/191) |
| Antimony 3.3.0 | BIOMD0000001065 (480 reactions) with layout | Load 51 s, export 43 s | Same | [#191](https://github.com/sys-bio/antimony/issues/191) |
| Antimony 3.3.0 | Same model, layout removed | Load 0.28 s, export 0.04 s | Same | [#191](https://github.com/sys-bio/antimony/issues/191) |
| Antimony | Fröhlich 2023, 17,516 reactions, Antimony to SBML | About 78 s | Same node type | [bngsim #1951](https://github.com/lanl/bngsim/issues/1951) |
| Antimony, version not stated | BIOMD0000001063 (12.1 MB), mean of 10 | To Antimony 10.92 s, to SBML 10.52 s | Apple M3, 16 GB | [data](https://github.com/sys-bio/antimony/blob/develop/src/test/runtime_evaluation/evaluation_results.csv), [paper S1](https://journals.plos.org/ploscompbiol/article/file?type=supplementary&id=10.1371/journal.pcbi.1014207.s001) |
| Antimony, version not stated | BIOMD0000000470 (2.7 MB), mean of 10 | To Antimony 3.38 s, to SBML 1.38 s | Same | Same |
| rust_sbml vs libSBML | Reading a large SBML file | 1.59 s vs 6.26 s | Not stated; author calls it "obviously unfair" | [README](https://github.com/carrascomj/rust_sbml/tree/trunk/tests_integration) |
| sbmlutils Rust vs libSBML 5.22.0 | Validating one liver model | 31 ms vs 3,225 ms | Linux x86-64; Rust checks are partial | [docs](https://matthiaskoenig.github.io/sbmlutils/performance/) |
| AMICI 0.23.1 docs | Importing a 1,396-state model (includes code generation) | 874 s | Not stated | [docs](https://amici.readthedocs.io/en/v0.23.1/example_large_models/example_performance_optimization.html) |

**No published load-time numbers found** for PathwayDesigner-rs, antimony-rs, PySB, Catalyst, SBMLImporter, SBMLToolkit, bioCRNpyler, Kappa, iBioSim, libCellML or SBML-shorthand. The [libRoadRunner 2 paper](https://arxiv.org/abs/2203.01175) shows load times only as figures. BNGsim publishes [load + compile + run times](https://github.com/lanl/bngsim-benchmarks/blob/HEAD/published/timing.md) for COPASI and AMICI, which do not isolate loading.

The paper calls Antimony's runtime ["practical even for large curated models"](https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1014207). That holds for its ten test models. BIOMD0000001065 was not among them.

## 5. What the fork should do

**Opportunities, ranked**

1. **Fix the double autolayout (#191).** Build the SBML once and reuse it, and let callers load without running the autolayout. This is the largest measured gain, and the reporter has already located the cause. Keep explicit positions intact.
2. **Profile large models with no layout.** Fröhlich 2023 was converted from a BioNetGen network, so it probably has no layout (*inference*). Upstream sped up [variable lookup](https://github.com/sys-bio/antimony/pull/155) and [name fixing](https://github.com/sys-bio/antimony/pull/157) in July 2026, so measure 3.3.0 before assuming those are still hot.
3. **Fix #190 and its error message.** A valid file fails to load, and the message blames the wrong element. Adding column numbers would also close part of the gap with PathwayDesigner-rs.
4. **Allow line breaks inside parentheses (#188).** The maintainer is wary because an unclosed parenthesis could give a poor error, so report where it was opened. Check line numbers as well: the [current `\` handling](https://github.com/sys-bio/antimony/blob/develop/src/antimony.ypp) skips a run of newlines but adds only one to the line count (*from reading the source, not tested*).
5. **Warn on contradictions (#189) and on accidental redefinition.** Use warnings, not errors, because overriding submodel values is [intended behaviour](https://github.com/sys-bio/tellurium/issues/129).
6. **Build a Linux ARM wheel**, only if you will use one.

**Skip for now:** #86 (CellML needs a whole new library), #121 (styling only), #63 (the maintainer says nobody has needed it) and #26 (a GUI tab from 2015).

**Threats**

- **The original lab may move to Rust.** Besides PathwayDesigner-rs, Herbert Sauro says a browser simulator that [reads Antimony directly](https://github.com/robertcprice/antimony-rs/issues/7) is coming. A long-lived C++ fork could be left behind (*inference*).
- **Downstream tools may bypass libantimony.** BNGsim's lead developer has [asked for a path without SBML](https://github.com/robertcprice/antimony-rs/issues/7).
- **Upstream moves fast.** Three releases since September make a diverging fork costly to maintain (*inference*).

**Strategic implications** (*inference*)

- Compete on speed and correctness, not new syntax. New syntax would create files that other Antimony tools cannot read.
- Keep each fix small and separate so it can be offered upstream.
- Use upstream's own [SBML Test Suite](https://github.com/sys-bio/antimony/blob/develop/src/bindings/python/sbml_test_suite/test_roundtrip.py) and [BioModels](https://github.com/sys-bio/antimony/tree/develop/src/bindings/python/biomodels_roundtrip) round-trip tests as the gate for every speedup.
- Add BIOMD0000001065 and one very large model without layout to the benchmark set. Upstream's ten models miss the worst known case.
