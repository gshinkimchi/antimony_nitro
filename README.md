# antimony_nitro

A faster [Antimony](https://github.com/sys-bio/antimony), with fixes for problems that its users reported. The functions and their results are the same, so programs that use Antimony don't need to change.

This is an independent fork of Antimony 3.3.0 by Lucian Smith, Herbert Sauro and others. It isn't affiliated with or endorsed by them. Please report problems with this fork here, not to the original project.

## Speed

Antimony comes with [its own benchmark](src/test/runtime_evaluation/evaluation.py): ten large models from BioModels, converted in both directions. Unchanged, it gives these totals on an Apple M5 Pro:

| | Antimony 3.3.0 | antimony_nitro | |
|---|---:|---:|---:|
| SBML to Antimony | 20.19 s | 18.2 ms | **1,109 times faster** |
| Antimony to SBML | 13.76 s | 12.5 ms | **1,097 times faster** |
| Both | 33.96 s | 30.7 ms | **1,104 times faster** |

This isn't the speedup for every model:

- It comes from a new implementation in Rust, the *fast path*, which uses several processor cores for large models. On one core, these totals are about 430 times faster instead.
- The fast path only accepts models that it is sure to convert exactly like the original. For others, such as models with submodels or a layout, the C++ code runs as before. That code got faster too, but by far less.
- Most models are smaller, and less of their time can be saved. Of the 1,075 SBML files of BioModels, 92% take the fast path to Antimony, and the typical one is about 115 times faster. From Antimony to SBML, 96% of the BioModels in this repository take it, and the typical one is about 270 times faster.

[docs/results.md](docs/results.md) has the details.

## What else is different

The output is the same as the original's, byte for byte, except for the fixes below. [How this was checked](docs/results.md#is-the-output-the-same).

- [CellML](docs/cellml.md) can be read and written, without another library ([86](https://github.com/sys-bio/antimony/issues/86)).
- Problems that users reported: slow layouts ([191](https://github.com/sys-bio/antimony/issues/191)), `uncertParameter` without a value ([190](https://github.com/sys-bio/antimony/issues/190)), `const` with a rule ([189](https://github.com/sys-bio/antimony/issues/189)), expressions over several lines ([188](https://github.com/sys-bio/antimony/issues/188)), arrowhead styles ([121](https://github.com/sys-bio/antimony/issues/121)) and replaced stoichiometries ([63](https://github.com/sys-bio/antimony/issues/63)).
- Wrong results, found while testing:
  - Formulas from SBML lost parentheses, and then had another value: `(-1)^2` became `-1^2`, which is -1, and `(a^b)^c` became `a^b^c`, which is `a^(b^c)`.
  - Stoichiometries, the limits of constraints and the multipliers of units were cut to six digits: `4.33333333 S1` became `4.33333 S1`.
  - A species that replaces one of a submodel, but is in another compartment, was put into the compartment of the submodel.
  - Units whose names differ only by an `s` at the end became one unit, and `seconds` always became `second`, even if it was defined as something else.
  - A parameter with the name of a unit, such as `volt`, lost its value if the model also used that unit. If something had to be renamed, the new name could be that of something else.
  - Charges of species were read as 0 from SBML files with version 1 or 2 of the `fbc` package.
  - Fractional exponents of units, such as 1.5, were cut to a whole number.
  - `revertTo` refused models that define functions, damaged models that use conversion factors, lost layout colors, wrote empty rules (`sub1.p80 := ;`), and gave libSBML's warnings twice. Now a model is the same after `revertTo` as after loading it. In files with several models, the earlier ones lost `model.conversionFactor` and layout colors.
  - Layouts of submodels were lost.
  - Settings for the parts of a drawn reaction in a submodel were written with names that Antimony could not read back.
  - The SBML was out of date after `addDefaultInitialValues` or `setBareNumbersAreDimensionless`.
  - A number at the very end of a file, without a line end after it, was read wrong: `x = 1000` became 1000.00000000009, and `x = 1.` became 1.1.
  - After an error on the last line of a file, the next model was empty.
  - Errors gave a wrong line number after a comment or a note of several lines.
  - A reaction with a rate that Antimony cannot read disappeared without a word. Now there is a warning.
- Fractions of whole numbers: libSBML reads `(1/2)` as one number. So `exp(1/2)` and `f(1/2)` were rejected, and an SBML model could even lose the equation that had such a fraction.
- Texts that Antimony wrote but could not read: `--1`, units with a multiplier such as `1e+06e-18`, and notes that quote an SBML file.
- Other valid models that were rejected: flux bounds such as `J0 < 1e6`, formulas with infinity or "not a number" in SBML, files with old Mac line ends, and SBML with functions called within each other many times.
- Crashes, also found while testing: bare numbers together with a layout, constraints that are not flux bounds, replaced uncertainties, deleted reactions in submodels of submodels, submodels in a file that has a prefix for SBML itself (`<sbml:model>`), and SBML with the wrong namespace. Some layouts never finished loading.
- The same model always gets the same automatic layout.

Not done: the editor QTAntimony has no tab for Matlab ([26](https://github.com/sys-bio/antimony/issues/26)) or CellML.

## Installing it

This doesn't need the original Antimony, not to build it and not to run it. It has the same names (`import antimony`, `libantimony`), so it takes the original's place, and only one of the two can be in a Python environment.

There is no package on PyPI: `pip install antimony` installs the original. Instead, either

- download the wheel for your system from the latest successful run on the [Actions page](https://github.com/gshinkimchi/antimony_nitro/actions/workflows/main.yml) (GitHub asks you to sign in for that), unzip it, and run `pip install --force-reinstall` with the name of the `.whl` file, or
- follow [Building from Source](#building-from-source) below.

If [Rust](https://rustup.rs) is installed, the build includes the fast path. Without it, everything still works, but only with the smaller improvements in the C++ code. `-DWITH_RUST_FAST_PATH=ON` makes the build stop if Rust is missing.

`python benchmark/check_install.py` checks an installation.

What it does contain is the code of the original in C++, with changes, and the libraries libSBML and SBMLNetwork, all in one file. They do the work for models that the Rust code doesn't take, and they word the error messages.

## More

- [docs/results.md](docs/results.md): all measurements, and how the results were checked
- [docs/cellml.md](docs/cellml.md): what is translated to and from CellML, and how that was checked
- [docs/architecture.md](docs/architecture.md): how the code is put together
- [docs/competitive-brief.md](docs/competitive-brief.md): what users struggle with, and other tools
- [fast/README.md](fast/README.md): the Rust fast path
- [benchmark/README.md](benchmark/README.md): how to repeat the measurements

---

The rest of this page is from the original project, with its links changed to this repository.

# Summary
Antimony is a human-readable, human-writable modular model definition language, letting you create SBML models with a simple text interface, i.e.

```
   S1 -> S2; k1*S1;
   S2 -> S3; k2*S2;
   S1 = 10
   k1 = 0.3
   k2 = 0.1
```

For a working online example, see [MakeSBML](https://sys-bio.github.io/makesbml/)

Antimony is free to use in any application: a simple API is provided to allow Antimony strings to be converted to and from SBML, so the application's users can interact with their models in an easy-to-comprehend format.  C/C++ applications can use the library directly, Python applications can use the Python bindings, and Julia applications can use the Julia bindings.

Documentation can be found:
* [In the doc/ subdirectory](doc/AntimonyTutorial.md) 
* As part of the [Tellurium Antimony documentation](https://tellurium.readthedocs.io/en/latest/antimony.html)

Since Antimony is used within Tellurium, the general [Tellurium documentation](https://tellurium.readthedocs.io/en/latest/index.html) may also be of interest.

For the Python bindings, see [Installing it](#installing-it) above.

Julia bindings are available as a self-contained package for each platform, named `antimony-julia-<platform>`, on the [Actions page](https://github.com/gshinkimchi/antimony_nitro/actions/workflows/main.yml).  Unzip the one for your system, then in Julia run `using Pkg; Pkg.develop(path="/path/to/Antimony")` and `using Antimony`.  See [the Julia bindings README](src/bindings/julia/README.md) for details.


Antimony depends on the libSBML and SBMLNetwork libraries.  The currently-used versions of each will always be available from https://github.com/sys-bio/libroadrunner-deps/releases/.

Antimony has been supported by NIH/NIGMS Grants GM081070, GM123032, and NIBIB EB028887.


# Building from Source

Here we describe how to build libAntimony from source.  *Note: if these instructions don't work for any reason, look at [the github build instructions](.github/workflows/main.yml), which will always be up-to-date out of necessity.*

## Install Required Build Tools

Install [CMake](https://cmake.org/). On Windows, you also need to install **Visual Studio** with the **Desktop development with C++** workload, which enables you to run CMake from an MSVC x64 development environment.

To build the Python bindings, install Python and ensure that CMake can locate it.

To build the QtAntimony (the standalone Antimony editor), install Qt 5.15 (or a later version of Qt5) and ensure that CMake can locate it.

If you are actually developing Antimony, you will need the [Bison](https://www.gnu.org/software/bison/) parser to re-generate [src/antimony.tab.cpp](src/antimony.tab.cpp) from [src/antimony.ypp](src/antimony.ypp) when the latter changes.

## Download Prebuilt Dependencies

Download the latest version of prebuilt Antimony dependencies that match your operating system, and build type from the [libroadrunner-deps releases page](https://github.com/sys-bio/libroadrunner-deps/releases).  Make sure you get the 'release' version if you are building the release version of Antimony.

If no pre-built dependencies match your operating system, you'll need to find libsbml with the released packages enabled (in particular: comp, fbc, and distrib) and SBMLNetwork.  Libsbml in turn requires an XML library; we recommend using expat.  A CMake system that builds these and a few others is available at [libroadrunner-deps](https://github.com/sys-bio/libroadrunner-deps/); see that repository (and its github build files) for more information.

## Obtain Antimony Source Code

Clone this repository and enter the source directory:

```bash
git clone https://github.com/gshinkimchi/antimony_nitro.git
cd antimony_nitro
```

## Configure with CMake

From the command line (i.e. PowerShell in an MSVC x64 development environment, or a terminal window in MacOS or Linux), enter the following.  Replace `/path/to/libroadrunner-deps-install` with the location of the extracted prebuilt dependencies.

### Windows
```
cmake -S . -B build-antimony `
  -DCMAKE_INSTALL_PREFIX="./install-antimony" `
  -DANT_DEPENDENCIES_INSTALL_PREFIX="C:/path/to/libroadrunner-deps-install" `
  -DCMAKE_BUILD_TYPE=Release `
  -DWITH_PYTHON=ON `
  -DWITH_QTANTIMONY=OFF `
  -DWITH_GTEST=OFF 
```

### MacOS/Linux
```
cmake -S . -B build-antimony \
  -DCMAKE_INSTALL_PREFIX="./install-antimony" \
  -DANT_DEPENDENCIES_INSTALL_PREFIX="/path/to/libroadrunner-deps-install" \
  -DCMAKE_BUILD_TYPE=Release \
  -DWITH_PYTHON=ON \
  -DWITH_QTANTIMONY=OFF \
  -DWITH_GTEST=OFF 
```

### Making changes

The above represents a typical build, but modifications are available:
* If you want to compile for a different architecture than the environment where you're running CMake, use (for example) `-A x86` or `DCMAKE_OSX_ARCHITECTURES="$(uname -m)` 
* If you do want to build QTAntimony, change WITH_QTANTIMONY to ON, and set QT5_DIR to the location of the CMake files where you installed QT5 (i.e. `Qt5.15.16/5.15.16/msvc2019_64/lib/cmake/Qt5`).
* If you don't want the python bindings, change WITH_PYTHON to OFF.
* If you want the Julia bindings, add `-DWITH_JULIA=ON`.
* If you want to build the tests, change WITH_GTEST to ON

## Build and Install

### Windows

```powershell
cmake --build build-antimony --config Release --target install --parallel
```

### macOS and Linux

```bash
cmake --build build-antimony --target install --parallel
```

### Location of files

The compiled files will be installed in the `install-antimony` directory. This directory should now include:

- Antimony libraries in `lib`,
- Public C/C++ header files in `include`,
- If `WITH_PYTHON=ON`, Python bindings in `bindings/python`. To make a wheel of it, run `pip install build setuptools wheel` and then `python -m build --wheel --no-isolation` in that directory,
- If `WITH_JULIA=ON`, the Julia package in `bindings/julia/Antimony`, which includes a copy of the library,
- If `WITH_QTANTIMONY=ON`, the QtAntimony graphical application in `bin`.

