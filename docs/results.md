# Results

Measured on 2026-12-25 on an Apple M5 Pro with macOS 26. "Original" is the official package `antimony` 3.3.0 from PyPI. Both packages ran in the same Python, one after the other.

## Antimony's own benchmark

`src/test/runtime_evaluation/evaluation.py`, unchanged: ten large BioModels, the average of ten rounds. This fork ran before and after the original, and its two runs are averaged.

| BioModel | SBML to Antimony | | | Antimony to SBML | | |
|---|---:|---:|---:|---:|---:|---:|
| | original | fork | | original | fork | |
| 235 | 0.74 s | 1.15 ms | 646× | 0.70 s | 0.94 ms | 744× |
| 469 | 1.97 s | 1.37 ms | 1,442× | 0.92 s | 1.25 ms | 740× |
| 470 | 2.03 s | 1.77 ms | 1,149× | 0.79 s | 1.51 ms | 527× |
| 472 | 1.35 s | 1.13 ms | 1,197× | 0.50 s | 1.13 ms | 446× |
| 473 | 1.43 s | 1.19 ms | 1,202× | 0.54 s | 1.22 ms | 443× |
| 496 | 1.41 s | 1.51 ms | 929× | 0.59 s | 1.03 ms | 573× |
| 497 | 1.42 s | 1.57 ms | 900× | 0.59 s | 1.03 ms | 574× |
| 1061 | 1.28 s | 1.47 ms | 867× | 1.11 s | 1.47 ms | 756× |
| 1062 | 3.76 s | 3.27 ms | 1,149× | 3.28 s | 3.63 ms | 903× |
| 1063 | 4.66 s | 4.37 ms | 1,068× | 4.67 s | 4.29 ms | 1,090× |
| **All ten** | **20.05 s** | **18.81 ms** | **1,066×** | **13.70 s** | **17.49 ms** | **783×** |

In both directions together, that is 33.75 s against 36.3 ms: **930 times faster**. The two runs of the fork gave 888 and 976 times. In another round, while other programs were using the computer, they gave 920 and 959 times.

So SBML to Antimony is more than 1,000 times faster for these models as a whole, and Antimony to SBML is not.

**One core.** The fast path uses up to 10 threads for these models, and the original uses one. With a build that is limited to one core, the totals are 48.8 ms and 32.6 ms: 411 and 420 times faster.

**Memory.** The whole benchmark needs up to 0.8 GB with the fork and 2.5 GB with the original.

## Smaller models

The best of up to five runs, for the models in this repository (`benchmark/small.py`):

| Models | Number | Original | Fork | All together | Median model |
|---|---:|---:|---:|---:|---:|
| BioModels, Antimony to SBML | 1,183 | 58.3 s | 2.4 s | 25× | 283× |
| — taken by the fast path | 1,129 | 32.4 s | 0.07 s | 437× | 285× |
| — left to the C++ code | 54 | 25.8 s | 2.3 s | 11× | 1.6× |
| All, Antimony to SBML | 1,799 | 59.2 s | 2.9 s | 20× | 266× |
| All, SBML to Antimony | 512 | 1.07 s | 0.67 s | 1.6× | 1.3× |

No model was slower than with the original.

The last row consists mostly of short test files for rare features, such as submodels, layouts and uncertainties. The fast path took 147 of them, which were 228 times faster. The other 365 went through the C++ code and were 1.2 times faster.

## Layouts

A random model with an automatic layout (`benchmark/layout.py`). This was upstream issue 191:

| Reactions | Original | Fork | |
|---|---:|---:|---:|
| 100 | 0.73 s | 0.06 s | 12× |
| 300 | 6.4 s | 0.25 s | 26× |
| 1,000 | 91 s | 1.2 s | 76× |

The layout is placed with a fixed random seed, so the same model always gives the same result. The original gives another one each time.

## Is the output the same?

The fast path must write the same bytes as the original, or leave the model to the C++ code. These checks found no difference that is not listed below:

- **Random models.** About 2.6 million: random edits of real models, random new models, and random edits of SBML files. For SBML files the reference is the C++ code of this fork, because it fixes a few errors of the original. The last check of a new batch found one model that the fast path accepted and the original rejects as circular. That was fixed. After it, 580,000 more models had no error.
- **SBML Test Suite.** All 9,619 files, to Antimony and back. 65 files differ, only in the charges of species, which the original reads as 0.
- **Everything else the library returns.** Symbols, errors, warnings, files and `revertTo` for 1,674 test models. The fast path and the C++ code of this fork agree on all of them. Compared with the original, 36 differ: `revertTo` works for 28 where it did not, and 8 are a crash that is gone or the new warnings of upstream issue 63.
- **Antimony's own tests.** All pass, with and without the fast path.

What is different on purpose is listed in the [README](../README.md#what-else-is-different). The most visible change is that libSBML's warnings are given once and not twice.

## Repeating it

See [benchmark/README.md](../benchmark/README.md).
