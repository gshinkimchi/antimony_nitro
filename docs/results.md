# Results

Measured on 2026-12-25 and 2026-12-26 on an Apple M5 Pro with macOS 26. "Original" is the official package `antimony` 3.3.0 from PyPI. Both packages ran in the same Python, one after the other.

## Antimony's own benchmark

`src/test/runtime_evaluation/evaluation.py`, unchanged: ten large BioModels, the average of ten rounds. The fork ran three times and the original twice, in turn, and the runs are averaged.

| BioModel | SBML to Antimony | | | Antimony to SBML | | |
|---|---:|---:|---:|---:|---:|---:|
| | original | fork | | original | fork | |
| 235 | 0.75 s | 1.17 ms | 640× | 0.69 s | 0.85 ms | 818× |
| 469 | 2.08 s | 1.34 ms | 1,558× | 0.98 s | 0.85 ms | 1,153× |
| 470 | 1.98 s | 1.72 ms | 1,149× | 0.77 s | 0.96 ms | 802× |
| 472 | 1.44 s | 1.14 ms | 1,256× | 0.54 s | 0.80 ms | 673× |
| 473 | 1.52 s | 1.20 ms | 1,272× | 0.58 s | 0.81 ms | 724× |
| 496 | 1.44 s | 1.53 ms | 941× | 0.60 s | 0.73 ms | 820× |
| 497 | 1.44 s | 1.59 ms | 908× | 0.61 s | 0.75 ms | 809× |
| 1061 | 1.31 s | 1.47 ms | 896× | 1.15 s | 1.18 ms | 975× |
| 1062 | 4.00 s | 3.31 ms | 1,210× | 3.54 s | 2.78 ms | 1,271× |
| 1063 | 4.86 s | 4.48 ms | 1,085× | 4.90 s | 3.20 ms | 1,532× |
| **All ten** | **20.83 s** | **18.95 ms** | **1,099×** | **14.36 s** | **12.91 ms** | **1,113×** |

In both directions together, that is 35.19 s against 31.9 ms: **1,105 times faster**.

So both directions are more than 1,000 times faster for these models as a whole, but not for each of them. The time of the original varies by a few percent. In its fastest run it took 19.48 s and 13.30 s, and compared with that, the fork is 1,028 and 1,031 times faster.

**One core.** The fast path uses up to 10 threads for these models, and the original uses one. With a build that is limited to one core, the totals are 46.4 ms and 29.4 ms: 420 and 453 times faster than 19.48 s and 13.30 s. This was measured with the first published version of this fork, and the time on one core has changed by less than 2% since.

**Memory.** The whole benchmark needs up to 0.8 GB with the fork and 2.5 GB with the original.

## All of BioModels, SBML to Antimony

The ten files of the benchmark use few of SBML's features. An earlier version of the fast path accepted those ten, but only 7 of the 1,075 SBML files of BioModels that were tried later. The others have notes, functions, units, older versions of SBML and so on, and got almost no faster. Now it accepts 988 of them, 111 more than the first published version of this fork. The best of up to five runs for each file:

| Files | Number | Original | Fork | All together | Median file |
|---|---:|---:|---:|---:|---:|
| Taken by the fast path | 988 | 54.4 s | 0.17 s | 326× | 118× |
| Left to the C++ code | 82 | 4.3 s | 2.4 s | 1.8× | 1.5× |
| All that can be read | 1,070 | 58.7 s | 2.6 s | 23× | 113× |

libSBML reports errors in the other five.

The files that are left to the C++ code have, for example, errors that libSBML reports, or features that the fast path does not know, such as layouts. They are few, but take 94% of the time that is left. So the next large gain for a whole collection is not in the fast path itself, but in accepting more files or in the C++ code.

## The models in this repository

The best of up to five runs (`benchmark/small.py`):

| Models | Number | Original | Fork | All together | Median model |
|---|---:|---:|---:|---:|---:|
| BioModels, Antimony to SBML | 1,182 | 56.4 s | 3.3 s | 17× | 281× |
| — taken by the fast path | 1,129 | 31.3 s | 0.07 s | 458× | 284× |
| — left to the C++ code | 53 | 25.1 s | 3.3 s | 7.7× | 1.2× |
| All, Antimony to SBML | 1,799 | 57.3 s | 3.8 s | 15× | 261× |
| All, SBML to Antimony | 512 | 1.02 s | 0.64 s | 1.6× | 1.5× |

One model, BioModel 1065, takes 22.3 s of the original's time and 1.5 s of the fork's. 3 of the 2,311 models took longer than with the original, by less than 2%.

The last row consists mostly of short test files for rare features, such as submodels, layouts and uncertainties. The fast path took 146 of them, which were 230 times faster. The other 366 went through the C++ code and were 1.2 times faster.

## Layouts

A random model with an automatic layout (`benchmark/layout.py`). This was upstream issue 191:

| Reactions | Original | Fork | |
|---|---:|---:|---:|
| 100 | 0.73 s | 0.06 s | 12× |
| 300 | 6.4 s | 0.25 s | 26× |
| 1,000 | 91 s | 1.2 s | 76× |

The layout is placed with a fixed random seed, so the same model always gives the same result. The original takes its seed from the clock. With the same random numbers, both gave the same layouts for 250 test models.

## Is the output the same?

Yes, for everything that was tested, except for the errors of the original that are fixed here. The page [Differences](fixes.md) lists those. This was checked in two steps.

**The whole library against the original package.** For each model, all of these were compared: the SBML, the hierarchical SBML, the Antimony text, errors, warnings, libSBML's messages, and about 60 functions that return symbols, reactions, events and so on. They were called in a different order from model to model.

| Models | Number | Differences that are not a listed fix |
|---|---:|---:|
| Test files, examples and BioModels of this repository | about 2,800 | 0 |
| SBML files of BioModels | 1,072 of 1,075 | 0 |
| SBML Test Suite, all versions of each case | about 33,000 | 0 |
| Random models and random edits, both directions | about 339,000 | 0 |
| The SBML files of BioModels and the Test Suite, with a prefix for SBML itself (`<sbml:model>`) | 2,767 | 0 |
| Every SBO term, unit, type of number and kind of name, in every place (`benchmark/tables.py`) | about 52,000 | 0 |
| Random sequences of calls: loads, errors, `revertTo`, `clearPreviousLoads`, settings and all other functions (`benchmark/sequences.py`) | 49,000 | 0 |

For `revertTo`, about 2,300 models were also compared with what the original gives directly after loading them: no differences.

Two things could not be compared. The original crashed on some inputs (in 1 or 2 of each 8,000 sequences, and for 117 of the files with a prefix, for example). And it starts automatic layouts at random positions, so its positions differ from run to run.

The first four rows were compared again on 2026-12-26, shortly before the last change to the code, which only concerns the functions of the `distrib` package. The 17,194 files that mention `distrib` were checked again after it. For the sequences, 8,000 were repeated. The other rows, and the numbers for the fast path below, are sums over several versions; the fast path itself has not changed since.

In that last run, the original gave no answer for 878 of the 371,679 random files and files of the Test Suite, because it crashed, or needed more than 4 seconds or 1 GB of memory. These are not compared. BioModels 1062 and 1063 were compared only without their annotations, 1063 in four parts. BioModels 1093 and the example texts of 1062 and 1063 are not compared at all, because the original needs more than 1 GB for each.

With two small files with random edits, the original never finishes, and one of them fills the memory. That comes from two errors in libSBML. Both are fixed here: the files now give an error message at once.

**The order must not matter.** About 342,000 of these files were loaded one after the other, up to 1,000 in the same process, and then again in reverse order. This found one more error, which the original has too: after a file with the `distrib` package, libSBML accepted the functions of that package in files without it. That is fixed. In the original, a few models give another result after certain other models than they do alone.

One thing that both have in common: in a few models with submodels or drawings, `getAntimonyString` gives slightly more after `getSBMLString` was called, such as a unit definition that nothing uses (`unit submod1_mole = mole`), or one more warning. No values change.

For another 1,538 models, the ways to load and save were compared too: files with other line ends, encodings or no final line end, and each of the settings.

**The fast path against the C++ code of this fork.** The fast path must write the same bytes, or leave the model alone. More than 4 million models were tried, among them 800,000 with one systematic change to a real SBML file: an element moved, renamed or repeated, a namespace moved, an attribute with another value. More than 600,000 others have each word in the source code of Antimony, and of the mathematics of libSBML, as the name of everything that can have one (`benchmark/names.py`), and 90,000 are random models with rarer features of SBML (`benchmark/random_sbml.py`); for these, the text was compared with that of the original package. The 49,000 sequences of calls are the same too. Another 300,000 random models gave the same on several cores as on one.

These tests did find errors of this fork, and they are fixed. The most important ones: the fast path chose the wrong arrow for two SBO terms, accepted a model with an annotation that libSBML rejects, the C++ code dropped the functions of some Level 2 models with wrong units, and `clearPreviousLoads` kept a model that the C++ code had loaded since the previous call. Each has a test now, or a row in the tables.

Three more were found later, by comparing long runs of many models. A model with a character reference such as `&#x3b1;` in its notes could change the error messages of the models after it. The warnings of libSBML could lack a line for flux balance models with a layout, and for models with submodels and an automatic layout. The models themselves were right in all three cases.

The first published version of this fork (commit dee52fdc) still had these errors, which are fixed since:

- It accepted Level 2 notes with an `<html>` that has no head, title or body, and a unit named like a unit of SBML in other letters, such as `celsius` or `Mole`. The original gives an error for these.
- It accepted the unit `avogadros` and names that contain `truncatedNormal`, `truncatedPoisson`, `truncatedExponential` or `truncatedGamma`, which the original cannot read. It also accepted the name `__main`, and functions called `asinh`, `lambda`, `vector` or `selector`, which are names that Antimony or libSBML use themselves.
- Lists with code blocks inside `<pre>` in notes had other line breaks.
- After `revertTo`, the warnings of the last model that was loaded were lost.

More errors may still be found with models that are unlike all of these. In that case, please report them.

**The values.** A comparison with the original cannot find an error that the original has, too. So values were compared as well:

- *Formulas* (`benchmark/formulas.py`): about 90,000 random formulas went from SBML to Antimony and back, and were calculated before and after. All gave the same value. With the original, 208 of 2,156 did not.
- *Simulations* (`benchmark/simulate.py`): libRoadRunner simulated 2,767 models, the SBML Test Suite and BioModels, once from the SBML file itself and once after it went to Antimony and back. Besides the results over time, all values and rates were compared at the start, and with both models in the same state.

| Simulated models | Number |
|---|---:|
| The same | 2,529 |
| The same in each state, but the solver took other steps, so the results over time differ slightly (BioModels 248, 339 and 578) | 3 |
| Different | 0 |
| Refused, because libSBML reports errors in the file (BioModels 546, 956, 1065, 1096 and 1098) | 5 |
| Could not be simulated, mostly because of algebraic rules, delays or flux balance models without rates | 230 |

This found several errors that the original has too, such as lost parentheses and stoichiometries that were cut to six digits. They are fixed here. The models of the last row were only checked by comparing the text.

**Antimony's own tests** all pass, with and without the fast path.

## Repeating it

See [benchmark/README.md](../benchmark/README.md).
