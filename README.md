# antimony_nitro

antimony_nitro reads and writes models of biology and chemistry. It does the same work as [Antimony](https://github.com/sys-bio/antimony), but it is much faster. It also corrects errors that we found in Antimony.

## What is it for?

Scientists use models to calculate how a living cell changes with time. For example, a model can show how fast a cell uses sugar.

Many programs can calculate with such models. These programs use a file format with the name SBML. SBML is good for computers, but it is long and difficult for people to read.

Antimony is a short text language for the same models. This is a full model in Antimony:

```
model decay
  S1 -> S2; k1*S1
  S1 = 10
  k1 = 0.3
end
```

It says that substance `S1` changes into substance `S2`. The speed of this change is `k1*S1`. At the start, the value of `S1` is 10.

The same model in SBML has more than 30 lines. antimony_nitro changes Antimony text into SBML, and SBML into Antimony text. It can also read and write [CellML](docs/cellml.md), a third format for models. And it can write a model as a [Matlab function](docs/matlab.md).

## How fast is it?

The Antimony project has [its own speed test](src/test/runtime_evaluation/evaluation.py). The test uses ten large models. We did not change the test. These are the results on an Apple M5 Pro computer:

| Direction | Antimony 3.3.0 | antimony_nitro | Result |
|---|---:|---:|---:|
| SBML to Antimony | 20.83 seconds | 0.0190 seconds | **1,099 times faster** |
| Antimony to SBML | 14.36 seconds | 0.0129 seconds | **1,113 times faster** |
| The two together | 35.19 seconds | 0.0319 seconds | **1,105 times faster** |

**Not all models become 1,000 times faster.** The gain is different for each model:

- Large models get the largest gain, because the program uses many processor cores at the same time. With only one core, the test is approximately 430 times faster.
- Most models are small. BioModels is a public collection of models. A typical model from BioModels is approximately 115 times faster from SBML to Antimony. It is approximately 280 times faster from Antimony to SBML.
- Some models use rare functions, such as models in other models, or drawings. The fast part of the program does not read these models. The older part reads them, and it is only a little faster than Antimony.
- The full BioModels collection has 1,070 models that can be read. It is 23 times faster, because a small number of slow models use most of the time.

The page [Results](docs/results.md) shows all measurements.

## Are the results correct?

The output is the same as the output of Antimony, byte for byte, except for the errors that we corrected. We compared the two programs with real models and with many random models. We also calculated with the models before and after the change of format, and we compared the numbers.

No test can show that a program has no errors. If you find an error, please [report it here](https://github.com/gshinkimchi/antimony_nitro/issues). Do not report it to the Antimony project.

The page [Results](docs/results.md#is-the-output-the-same) shows what we compared.

## What did we correct?

These are examples. The page [Differences](docs/fixes.md) has the full list.

- **Incorrect formulas.** Antimony changed `(-1)^2` into `-1^2`. The first formula gives 1, but the second gives -1.
- **Lost digits.** Antimony changed `4.33333333 S1` into `4.33333 S1`.
- **Lost data.** Some models lost units, electrical charges or drawings.
- **Correct models that Antimony did not accept**, for example a model with the limit `J0 < 1e6`.
- **Crashes**, and drawings that never became complete.

## How to install it

You need [Python](https://www.python.org/) and a GitHub account. You do not need Antimony, and you do not need other libraries.

1. Sign in to GitHub.
2. Open the [list of builds](https://github.com/gshinkimchi/antimony_nitro/actions/workflows/main.yml?query=branch%3Amain+is%3Asuccess).
3. Click the build at the top of the list.
4. Find "Artifacts" at the bottom of the page.
5. Download the file for your computer:

   | Computer | End of the file name |
   |---|---|
   | Mac with an Apple processor | `macosx_15_0_arm64.whl` |
   | Mac with an Intel processor | `macosx_15_0_x86_64.whl` |
   | Windows | `win_amd64.whl` |
   | Linux | `manylinux_2_28_x86_64.whl` |

6. Unpack the downloaded ZIP file. It contains a file with a name that ends with `.whl`.
7. Install that file. Replace `FILE.whl` with its name:

   ```bash
   pip install --force-reinstall FILE.whl
   ```

**CAUTION: DO NOT USE `pip install antimony`. THAT COMMAND INSTALLS THE ORIGINAL ANTIMONY, WHICH REPLACES ANTIMONY_NITRO.**

The two programs have the same name in Python, `antimony`. Thus your programs do not need a change, but you can install only one of the two at a time.

You can also [build the library from its source code](docs/building.md).

## How to use it

This Python program changes the model from the start of this page into SBML:

```python
import antimony

model = """
model decay
  S1 -> S2; k1*S1
  S1 = 10
  k1 = 0.3
end
"""

if antimony.loadAntimonyString(model) == -1:
    print(antimony.getLastError())
else:
    print(antimony.getSBMLString("decay"))
```

For the opposite direction, use `loadSBMLString` and `getAntimonyString`.

To learn the language, read the [Antimony tutorial](doc/AntimonyTutorial.md). To try it without an installation, open [MakeSBML](https://sys-bio.github.io/makesbml/), a web page of the Antimony project.

You can also use the library from C, C++ and [Julia](src/bindings/julia/README.md). The Julia packages are in the same list of builds, with names that start with `antimony-julia`.

## What is not there

- The program can write Matlab functions, but it cannot read them.
- There is no package on PyPI, the usual source of Python packages.
- CellML cannot contain all that SBML can contain. The page [CellML](docs/cellml.md) shows what the program does not accept.

## How does it work?

The program has two parts:

- **The fast part** is new, and its language is Rust. It accepts a model only if it can give the same output as the older part.
- **The older part** is the C++ code of Antimony, with our corrections. It reads all other models, and it writes the error messages.

The two parts are in one file, together with the libraries libSBML and SBMLNetwork.

## More information

| Page | Contents |
|---|---|
| [Results](docs/results.md) | All measurements, and how we compared the output |
| [Differences](docs/fixes.md) | All corrections |
| [CellML](docs/cellml.md) | What the program reads and writes in CellML |
| [Matlab](docs/matlab.md) | How to get a model as a Matlab function |
| [Build](docs/building.md) | How to make the library from its source code |
| [Architecture](docs/architecture.md) | How the code is organized |
| [Fast part](fast/README.md) | The Rust code |
| [Benchmarks](benchmark/README.md) | How to do the measurements again |
| [Other tools](docs/competitive-brief.md) | Problems of users, and a comparison with other tools |

## Credits

Lucian Smith, Herbert Sauro and others made [Antimony](https://github.com/sys-bio/antimony). antimony_nitro is an independent project that uses the source code of Antimony 3.3.0. The Antimony team did not make it and does not support it.

NIH/NIGMS Grants GM081070 and GM123032, and NIBIB Grant EB028887 supported Antimony. You can use Antimony in all applications without a fee. The [license](LICENSE.txt) and the [notices](NOTICE.txt) apply.

The [Tellurium documentation](https://tellurium.readthedocs.io/en/latest/antimony.html) also describes the Antimony language.
