# Matlab

antimony_nitro writes a model as a Matlab function. This was upstream issue [26](https://github.com/sys-bio/antimony/issues/26).

```python
import antimony
antimony.loadAntimonyString("model decay\n  S1 -> S2; k1*S1; S1 = 10; S2 = 0; k1 = 0.1\nend")
antimony.writeMatlabFile("decay.m")
```

```matlab
[time, values, names] = decay([0 50]);
plot(time, values); legend(names);
```

`getMatlabString` returns the text. On the command line, use `sbtranslate -o matlab`. The editor QTAntimony shows it in a tab: choose *View*, *Matlab tab*. That tab cannot be edited, because nothing reads Matlab code back.

The function needs no toolbox. It uses the solver `ode15s`, and also works in [Octave](https://octave.org/) if that has `ode15s`. The Octave of Ubuntu does not, but the one of conda-forge does. `values` has a column for each species, parameter, compartment and reaction, and a row for each time. A second argument takes solver options from `odeset`.

A name that Matlab cannot have is changed in the code: `_J0` becomes `v_J0`, and `global` becomes `global_1`. `names` has the names of the model.

## What is refused

The code is made from the [CellML](cellml.md) of the model, so [what CellML cannot express](cellml.md#what-is-refused) is an error: events, delays, fast reactions, random numbers and a few functions. Algebraic rules are an error, too, because `ode15s` would need more than the equations to solve them. In these cases nothing is written.

If a symbol has no value, there is a warning, and its value in Matlab is `NaN`.

## How it was checked

- **All equations.** For each model, the start values were compared with those of libRoadRunner, and all values and rates at five points in time. For this, a small program ran the Matlab code in Python.
- **In Octave.** Each build of this project runs the functions with Octave, simulates them, and compares the results in the same way (`benchmark/matlab.py`). The values after ten units of time are compared, too.

It was not run in Matlab itself.

| Models, in Octave | Number | Equations the same | And simulated to the same end | Refused | Cannot be compared | Different |
|---|---:|---:|---:|---:|---:|---:|
| SBML Test Suite | 1,823 | 1,131 | 1,128 | 648 | 44 | 0 |
| BioModels up to 3 MB | 702 | 581 | 575 | 116 | 3 | 2 |

These models have the same equations, but not the same end:

- Test Suite 01148 and BioModels 234, 288 and 451: the solver of Octave gives up, with each setting that was tried. libRoadRunner can simulate them.
- Test Suite 00196 and 00197: the rates jump. The function gives the exact result, and libRoadRunner does not.
- BioModels 44 and 162: the results differ by less than 0.4%, which is the error of the solvers.
- BioModels 206: libRoadRunner did not simulate it for this check.

| Models, with Python | Number | Same | Refused | Cannot be compared | Different |
|---|---:|---:|---:|---:|---:|
| SBML Test Suite | 1,692 | 1,044 | 614 | 34 | 0 |
| BioModels | 1,075 | 881 | 173 | 18 | 3 |

In the check with Python, "Cannot be compared" are models in which symbols have no value (42), files that no version of Antimony loads, because of errors in the SBML (5), and five very large models for flux balance, which are not meant to be simulated.

The differences are in BioModels 635, 636 and 712. A few of their rates are almost zero, because large terms cancel each other, so the rounding depends on the order of the terms.
