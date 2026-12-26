# Results

Measured on 2026-12-25 on an Apple M5 Pro with macOS 26. "Original" is the official package `antimony` 3.3.0 from PyPI. Both packages ran in the same Python, one after the other.

## Antimony's own benchmark

`src/test/runtime_evaluation/evaluation.py`, unchanged: ten large BioModels, the average of ten rounds. This fork ran before and after the original, and its two runs are averaged.

| BioModel | SBML to Antimony | | | Antimony to SBML | | |
|---|---:|---:|---:|---:|---:|---:|
| | original | fork | | original | fork | |
| 235 | 0.72 s | 1.11 ms | 644× | 0.66 s | 0.90 ms | 740× |
| 469 | 1.94 s | 1.36 ms | 1,425× | 0.90 s | 1.23 ms | 725× |
| 470 | 1.90 s | 1.67 ms | 1,142× | 0.74 s | 1.46 ms | 505× |
| 472 | 1.32 s | 1.08 ms | 1,217× | 0.49 s | 1.09 ms | 450× |
| 473 | 1.40 s | 1.17 ms | 1,204× | 0.53 s | 1.17 ms | 452× |
| 496 | 1.37 s | 1.47 ms | 930× | 0.56 s | 0.97 ms | 576× |
| 497 | 1.37 s | 1.51 ms | 912× | 0.56 s | 0.99 ms | 569× |
| 1061 | 1.24 s | 1.42 ms | 874× | 1.09 s | 1.41 ms | 770× |
| 1062 | 3.65 s | 3.38 ms | 1,081× | 3.20 s | 3.53 ms | 905× |
| 1063 | 4.57 s | 4.25 ms | 1,074× | 4.58 s | 4.09 ms | 1,120× |
| **All ten** | **19.48 s** | **18.41 ms** | **1,058×** | **13.30 s** | **16.84 ms** | **790×** |

In both directions together, that is 32.78 s against 35.3 ms: **930 times faster**. This was measured with the first published version of this fork. The current one gives the same within 2%.

So SBML to Antimony is more than 1,000 times faster for these models as a whole, and Antimony to SBML is not.

**One core.** The fast path uses up to 10 threads for these models, and the original uses one. With a build that is limited to one core, the totals are 46.4 ms and 29.4 ms: 420 and 453 times faster.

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
| Random sequences of calls: loads, errors, `revertTo`, `clearPreviousLoads`, settings and all other functions (`benchmark/sequences.py`) | 41,000 | 0 |

For `revertTo`, about 2,300 models were also compared with what the original gives directly after loading them: no differences.

Two things could not be compared. The original crashed on some inputs (in 1 or 2 of each 8,000 sequences, for example). And it starts automatic layouts at random positions, so its positions differ from run to run.

One group was left out of the last column: for about 60 models, an output differed or a time limit was reached in the long run, but both packages gave the same when the model was loaded by itself.

For another 1,538 models, the ways to load and save were compared too: files with other line ends, encodings or no final line end, and each of the settings.

**The fast path against the C++ code of this fork.** The fast path must write the same bytes, or leave the model alone. More than 4 million models were tried, among them 800,000 with one systematic change to a real SBML file: an element moved, renamed or repeated, a namespace moved, an attribute with another value. More than 600,000 others have each word in the source code of Antimony, and of the mathematics of libSBML, as the name of everything that can have one (`benchmark/names.py`), and 90,000 are random models with rarer features of SBML (`benchmark/random_sbml.py`); for these, the text was compared with that of the original package. The 41,000 sequences of calls are the same too.

These tests did find errors of this fork, and they are fixed. The most important ones: the fast path chose the wrong arrow for two SBO terms, accepted a model with an annotation that libSBML rejects, the C++ code dropped the functions of some Level 2 models with wrong units, and `clearPreviousLoads` kept a model that the C++ code had loaded since the previous call. Each has a test now, or a row in the tables.

The first published version of this fork (commit dee52fdc) still had these errors, which are fixed since:

- It accepted Level 2 notes with an `<html>` that has no head, title or body, and a unit named like a unit of SBML in other letters, such as `celsius` or `Mole`. The original gives an error for these.
- It accepted the unit `avogadros` and names that contain `truncatedNormal`, `truncatedPoisson`, `truncatedExponential` or `truncatedGamma`, which the original cannot read. It also accepted the name `__main`, and functions called `asinh`, `lambda`, `vector` or `selector`, which are names that Antimony or libSBML use themselves.
- Lists with code blocks inside `<pre>` in notes had other line breaks.
- After `revertTo`, the warnings of the last model that was loaded were lost.

More errors may still be found with models that are unlike all of these. In that case, please report them.

**Antimony's own tests** all pass, with and without the fast path.

## Repeating it

See [benchmark/README.md](../benchmark/README.md).
