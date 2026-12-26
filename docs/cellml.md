# CellML

antimony_nitro reads and writes [CellML 2.0](https://www.cellml.org/specifications/cellml_2.0/). It also reads CellML 1.0 and 1.1. This was upstream issue [86](https://github.com/sys-bio/antimony/issues/86).

```python
import antimony
antimony.loadAntimonyString("S1 -> S2; k1*S1; S1 = 10; k1 = 0.1")
print(antimony.getCellMLString())

antimony.loadCellMLFile("model.cellml")
print(antimony.getAntimonyString())
```

There is also `writeCellMLFile` and `loadCellMLString`, and `loadFile` and `loadString` recognize CellML. On the command line, use `antimony2cellml`, `cellml2antimony` or `sbtranslate -o cellml`.

## No new dependency

Upstream planned to do this with [libCellML](https://github.com/cellml/libcellml). This doesn't: `src/cellml.cpp` translates between CellML and SBML with the XML and math classes of libSBML, which is in the library already. So there is nothing more to install, and nothing in Antimony had to learn about CellML. libCellML was only used to check the results.

## What becomes what

CellML describes a model with equations. It has no reactions, species or compartments. So the translation keeps what a model computes, not how it is written:

| Antimony | CellML |
|---|---|
| Species | A differential equation with the rates of its reactions |
| Reaction | A variable with the rate |
| Assignment rule, rate rule, algebraic rule | An equation |
| Initial assignment | An initial value, computed if possible, or an equation if it is constant |
| Function, submodel | Written out where it is used |
| Unit | A unit |

In the other direction, all components become one model. Variables that are connected become one symbol, with a conversion factor if their units differ. Differential equations become rate rules, and equations that have to be solved together become algebraic rules.

After a model went to CellML and back, it has rate rules instead of reactions, and gives the same simulation.

## What is refused

A model that would give other results is an error, and nothing is written:

- To CellML: events, delays, fast reactions, random numbers, and functions that CellML doesn't have, such as `factorial` and `quotient`. Also a model in which something is missing that the equations need: a stoichiometry, the size of a compartment, the definition of a function, or a value on which an initial value depends.
- From CellML: resets, `reaction` elements of CellML 1, derivatives other than first ones, units with an offset, such as degrees Fahrenheit, imports from the internet, and models with fewer or more equations than unknown variables.

Left out are annotations, notes, layouts, flux balance information and constraints. For what may be missed, such as constraints and symbols without a value, there is a warning.

## How it was checked

- **Against libCellML.** Models were written as CellML and turned into a program by libCellML 0.7.2. Its rates and values were compared with those of libRoadRunner for the original SBML.
- **There and back.** Models were written as CellML, read again, and simulated at both ends with libRoadRunner (`benchmark/cellml.py`).
- **Reading.** The CellML files among the tests of libCellML were read, and compared with the program that libCellML makes of them.
- **Damaged files.** 12,000 files with random damage gave an error or a model, and no crash.

| Models | Number | Same | Refused | Cannot be compared | Different |
|---|---:|---:|---:|---:|---:|
| SBML Test Suite, against libCellML | 1,692 | 1,121 | 532 | 39 | 0 |
| BioModels, against libCellML | 1,075 | 867 | 173 | 31 | 4 |
| SBML Test Suite, there and back | 1,692 | 1,043 | 532 | 117 | 0 |
| BioModels, there and back | 1,075 | 880 | 173 | 18 | 4 |

"Refused" are models with events, delays and the other things above. "Cannot be compared" are:

- models without rates, such as those for flux balance, which have fewer equations than unknown variables;
- algebraic rules, which libRoadRunner cannot simulate. The 83 of the Test Suite were compared with libCellML instead, and are the same;
- files with errors in the SBML;
- 14 models for which the Python code of libCellML stops with an error, such as an overflow or a division by zero, or is not valid Python. Thirteen of them are the same there and back; for BioModel 636, see below.

The differences are not errors of the translation:

- BioModels 162, 490, 550, 633, 635 and 636: rates that are almost zero, because large terms cancel each other. The order of the terms changes the rounding.
- BioModel 801: the Python code that libCellML writes lacks a pair of brackets. Its equations are right.
