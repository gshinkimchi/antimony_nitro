# Benchmark and comparison scripts

All of them need a Python with the official package (`pip install antimony==3.3.0`), which serves as the reference. Below, `PKG` is a folder with this fork's Python package.

## Speed

```bash
./official.sh OUTDIR python            # the official package
./official.sh OUTDIR python PKG        # this fork
```

This runs Antimony's own benchmark, `src/test/runtime_evaluation/evaluation.py`, without any change: ten large BioModels, ten rounds, both directions. It needs `pandas` and `matplotlib`, and about 2.5 GB of memory with the official package. Results are in [docs/results.md](../docs/results.md).

The other models of this repository, and a model with an automatic layout:

```bash
python small.py original.json
PYTHONPATH=PKG python small.py fork.json
python small.py --compare original.json fork.json
python layout.py 300
```

## Same output

Random edits of the models in this repository, random new models, random edits of SBML files, and every word of the source code as a name:

```bash
python mutate.py OUTDIR COUNT SEED
python generate.py OUTDIR COUNT SEED
python mutate_sbml.py OUTDIR COUNT SEED
python random_sbml.py SEED COUNT DIR && MODELS=DIR python mutate_sbml.py OUTDIR 0 SEED
python names.py DIR SEED .ant && MODELS=DIR python mutate.py OUTDIR 0 SEED
python names.py DIR SEED .xml && MODELS=DIR python mutate_sbml.py OUTDIR 0 SEED
```

Each writes the models and what the reference makes of them. The Rust tool then compares:

```bash
cd ../fast && cargo build --release
./target/release/antimony-fast --check OUTDIR/list.tsv
./target/release/antimony-fast --from-sbml --check OUTDIR/list.tsv   # for SBML files
```

With `SPLIT=40` in its environment, the Rust tool also cuts these small files into parts for several cores.

`N wrong` must be 0. For SBML, use this fork built with `-DWITH_RUST_FAST_PATH=OFF` as the reference, because the C++ code of the fork fixes a few errors of the original.

To compare everything that two builds of the library return, for every test model (all texts, errors, warnings, symbols, files and `revertTo`):

```bash
python snapshot.py /path/to/first/libantimony.dylib A
python snapshot.py /path/to/second/libantimony.dylib B
python compare.py A B
```

`WORKERS=8` makes the first three use more processes. The default is 4, to keep memory use low.

Comparing with the original cannot find an error that the original has, too. These compare values instead:

```bash
PYTHONPATH=PKG python formulas.py COUNT SEED     # random formulas, from SBML to Antimony and back
PYTHONPATH=PKG python simulate.py MODEL...       # from SBML to Antimony and back, simulated with libroadrunner
PYTHONPATH=PKG python cellml.py MODEL...         # to CellML and back, simulated with libroadrunner
PYTHONPATH=PKG python matlab.py MODEL...         # to Matlab, run with Octave, compared with libroadrunner
```

Two builds, or a build and the official package, can also be compared without keeping their output. These scripts print a hash of everything that is returned for each model:

```bash
python every_change.py OUTDIR SEED MAX > LIST    # every single change to a few SBML files
PYTHONPATH=PKG python everything.py OUT x < LIST # all outputs, warnings, errors and symbols; x: SBML, a: Antimony
PYTHONPATH=PKG python tables.py > OUT            # every unit, number type, name and SBO term in every place
PYTHONPATH=PKG python sequences.py OUT SEED 8000 # random sequences of calls of all functions
```

Run the last three with each package, and compare with `diff`.

## An installation

`python check_install.py` loads and converts a few models with the installed package, among them one for the C++ code and one with an error.

## Other models

With `MODELS=FOLDER` in the environment, `small.py`, `mutate.py`, `mutate_sbml.py` and `every_change.py` use the models in that folder instead of those in this repository. Two good sources are the SBML files of BioModels and the examples for each validation rule in the source code of libSBML (`src/sbml/**/test-data`).
