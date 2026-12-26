# Results

Measured on 2026-12-25 on an Apple M5 Pro with macOS 26. "Original" is the official package `antimony` 3.3.0 from PyPI. Both packages ran in the same Python, one after the other.

## Antimony's own benchmark

`src/test/runtime_evaluation/evaluation.py`, unchanged: ten large BioModels, the average of ten rounds. This fork ran before and after the original, and its two runs are averaged.

| BioModel | SBML to Antimony | | | Antimony to SBML | | |
|---|---:|---:|---:|---:|---:|---:|
| | original | fork | | original | fork | |
| 235 | 0.74 s | 1.12 ms | 657× | 0.69 s | 0.82 ms | 842× |
| 469 | 2.04 s | 1.31 ms | 1,554× | 0.95 s | 0.84 ms | 1,125× |
| 470 | 1.96 s | 1.67 ms | 1,176× | 0.76 s | 0.94 ms | 811× |
| 472 | 1.38 s | 1.10 ms | 1,255× | 0.51 s | 0.78 ms | 653× |
| 473 | 1.48 s | 1.16 ms | 1,275× | 0.55 s | 0.78 ms | 708× |
| 496 | 1.40 s | 1.48 ms | 950× | 0.58 s | 0.71 ms | 814× |
| 497 | 1.41 s | 1.51 ms | 929× | 0.58 s | 0.73 ms | 805× |
| 1061 | 1.30 s | 1.41 ms | 924× | 1.13 s | 1.14 ms | 986× |
| 1062 | 3.78 s | 3.18 ms | 1,191× | 3.31 s | 2.68 ms | 1,236× |
| 1063 | 4.71 s | 4.27 ms | 1,101× | 4.71 s | 3.13 ms | 1,503× |
| **All ten** | **20.19 s** | **18.21 ms** | **1,109×** | **13.76 s** | **12.54 ms** | **1,097×** |

In both directions together, that is 33.96 s against 30.7 ms: **1,104 times faster**.

So both directions are more than 1,000 times faster for these models as a whole, but not for each of them. The time of the original varies by a few percent. In its fastest run it took 19.48 s and 13.30 s, and compared with that, the fork is 1,070 and 1,061 times faster.

**One core.** The fast path uses up to 10 threads for these models, and the original uses one. With a build that is limited to one core, the totals are 46.4 ms and 29.4 ms: 420 and 453 times faster than 19.48 s and 13.30 s. This was measured with the first published version of this fork, and the time on one core has changed by less than 2% since.

**Memory.** The whole benchmark needs up to 0.8 GB with the fork and 2.5 GB with the original.

## All of BioModels, SBML to Antimony

The ten files of the benchmark use few of SBML's features. An earlier version of the fast path accepted those ten, but only 7 of the 1,075 SBML files of BioModels that were tried later. The others have notes, functions, units, older versions of SBML and so on, and got almost no faster. Now it accepts 992 of them, 115 more than the first published version of this fork. The best of up to three runs for each file:

| Files | Number | Original | Fork | All together | Median file |
|---|---:|---:|---:|---:|---:|
| Taken by the fast path | 992 | 53.1 s | 0.17 s | 318× | 117× |
| Left to the C++ code | 83 | 6.1 s | 2.7 s | 2.3× | 1.4× |
| All | 1,075 | 59.2 s | 2.8 s | 21× | 113× |

The first published version needed 6.4 s for all of them. The 115 files that are new in the fast path take 0.02 s there, and 1.6 s with the C++ code of this fork.

The files that are left to the C++ code have, for example, errors that libSBML reports, or features that the fast path does not know, such as layouts. They are few, but take 94% of the time that is left. So the next large gain for a whole collection is not in the fast path itself, but in accepting more files or in the C++ code.

## The models in this repository

The best of up to five runs (`benchmark/small.py`):

| Models | Number | Original | Fork | All together | Median model |
|---|---:|---:|---:|---:|---:|
| BioModels, Antimony to SBML | 1,180 | 54.9 s | 3.3 s | 17× | 276× |
| — taken by the fast path | 1,128 | 30.4 s | 0.07 s | 425× | 279× |
| — left to the C++ code | 52 | 24.6 s | 3.2 s | 7.6× | 1.2× |
| All, Antimony to SBML | 1,799 | 55.8 s | 3.8 s | 15× | 259× |
| All, SBML to Antimony | 512 | 1.00 s | 0.63 s | 1.6× | 1.5× |

One model, BioModel 1065, takes 21.9 s of the original's time and 1.5 s of the fork's. 10 of the 2,311 models took longer than with the original, most by less than 4% and two by about 23%. The three slowest of these were timed again, 30 times each, and then none took longer.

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

Yes, for everything that was tested, except for the errors of the original that are fixed here. The [README](../README.md#what-else-is-different) lists those. This was checked in two steps.

**The whole library against the original package.** For each model, all of these were compared: the SBML, the hierarchical SBML, the Antimony text, errors, warnings, libSBML's messages, and about 60 functions that return symbols, reactions, events and so on. They were called in a different order from model to model.

| Models | Number | Differences that are not a listed fix |
|---|---:|---:|
| Test files, examples and BioModels of this repository | about 2,800 | 0 |
| SBML files of BioModels | 1,075 | 0 |
| SBML Test Suite, all versions of each case | about 33,000 | 0 |
| Random models and random edits, both directions | about 300,000 | 0 |
| Every SBO term, unit, type of number and kind of name, in every place (`benchmark/tables.py`) | about 52,000 | 0 |
| Random sequences of calls: loads, errors, `revertTo`, `clearPreviousLoads`, settings and all other functions (`benchmark/sequences.py`) | 49,000 | 0 |

For `revertTo`, about 2,300 models were also compared with what the original gives directly after loading them: no differences.

Two things could not be compared. The original crashed on some inputs (in 1 or 2 of each 8,000 sequences, for example). And it starts automatic layouts at random positions, so its positions differ from run to run.

One group was left out of the last column: for about 60 models, an output differed or a time limit was reached in the long run, but both packages gave the same when the model was loaded by itself.

For another 1,538 models, the ways to load and save were compared too: files with other line ends, encodings or no final line end, and each of the settings.

**The fast path against the C++ code of this fork.** The fast path must write the same bytes, or leave the model alone. More than 4 million models were tried, among them 800,000 with one systematic change to a real SBML file: an element moved, renamed or repeated, a namespace moved, an attribute with another value. More than 600,000 others have each word in the source code of Antimony, and of the mathematics of libSBML, as the name of everything that can have one (`benchmark/names.py`), and 90,000 are random models with rarer features of SBML (`benchmark/random_sbml.py`); for these, the text was compared with that of the original package. The 49,000 sequences of calls are the same too. Another 300,000 random models gave the same on several cores as on one.

These tests did find errors of this fork, and they are fixed. The most important ones: the fast path chose the wrong arrow for two SBO terms, accepted a model with an annotation that libSBML rejects, the C++ code dropped the functions of some Level 2 models with wrong units, and `clearPreviousLoads` kept a model that the C++ code had loaded since the previous call. Each has a test now, or a row in the tables.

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
