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

The function needs no toolbox. It uses the solver `ode15s`, and also works in [Octave](https://octave.org/). `values` has a column for each species, parameter, compartment and reaction, and a row for each time. A second argument takes solver options from `odeset`.

A name that Matlab cannot have is changed in the code: `_J0` becomes `v_J0`, and `global` becomes `global_1`. `names` has the names of the model.

## What is refused

The code is made from the [CellML](cellml.md) of the model, so [what CellML cannot express](cellml.md#what-is-refused) is an error: events, delays, fast reactions, random numbers and a few functions. Algebraic rules are an error, too, because `ode15s` would need more than the equations to solve them. In these cases nothing is written.

If a symbol has no value, there is a warning, and its value in Matlab is `NaN`.

## How it was checked

- **All equations.** For each model, the start values were compared with those of libRoadRunner, and all values and rates at five points in time. For this, a small program ran the Matlab code in Python.
- **In Octave.** Each build of this project runs the functions with Octave, simulates them, and compares the results in the same way (`benchmark/matlab.py`).

It was not run in Matlab itself.

| Models, first check | Number | Same | Refused | Cannot be compared | Different |
|---|---:|---:|---:|---:|---:|
| SBML Test Suite | 1,692 | 1,044 | 614 | 34 | 0 |
| BioModels | 1,075 | 881 | 173 | 18 | 3 |

"Cannot be compared" are models in which symbols have no value (42), files that no version of Antimony loads, because of errors in the SBML (5), and five very large models for flux balance, which are not meant to be simulated.

The differences are in BioModels 635, 636 and 712. A few of their rates are almost zero, because large terms cancel each other, so the rounding depends on the order of the terms.
