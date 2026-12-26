# How to build antimony_nitro

This page tells you how to make the library from its source code. Most people do not need this. They can use a [file that is ready](../README.md#how-to-install-it).

If a step on this page does not work, look at the [build file](../.github/workflows/main.yml). GitHub uses that file for each version, so it is always correct.

## 1. Install the tools

1. Install [CMake](https://cmake.org/).
2. On Windows, install Visual Studio with the workload "Desktop development with C++". Use its x64 command window for all the commands on this page.
3. Install [Rust](https://rustup.rs). Rust makes the fast part of the library.
4. If you want the Python package, install Python. Make sure that CMake can find it.
5. If you want the editor QtAntimony, install Qt 5.15 or a later version of Qt 5. Make sure that CMake can find it.
6. If you want to change the grammar in [src/antimony.ypp](../src/antimony.ypp), install [Bison](https://www.gnu.org/software/bison/). Bison makes [src/antimony.tab.cpp](../src/antimony.tab.cpp) from that file.

The build also works without Rust, but then the library is much slower. To make the build stop if there is no Rust, add `-DWITH_RUST_FAST_PATH=ON` in step 4.

## 2. Get the libraries

antimony_nitro contains two other libraries: libSBML and SBMLNetwork. The build puts them into the same file, so you need them only for the build.

1. Open the [download page](https://github.com/sys-bio/libroadrunner-deps/releases) of the libroadrunner-deps project.
2. Download the file for your operating system. For a release build, get the "release" version.
3. Unpack the file.

If there is no file for your system, build these libraries from [their source code](https://github.com/sys-bio/libroadrunner-deps/). libSBML must have the packages `comp`, `fbc` and `distrib`. It also needs an XML library, and we recommend expat.

## 3. Get the source code

```bash
git clone https://github.com/gshinkimchi/antimony_nitro.git
```

```bash
cd antimony_nitro
```

## 4. Prepare the build

Replace `/path/to/libroadrunner-deps-install` with the folder from step 2.

On macOS and Linux:

```bash
cmake -S . -B build-antimony \
  -DCMAKE_INSTALL_PREFIX="./install-antimony" \
  -DANT_DEPENDENCIES_INSTALL_PREFIX="/path/to/libroadrunner-deps-install" \
  -DCMAKE_BUILD_TYPE=Release \
  -DWITH_PYTHON=ON \
  -DWITH_QTANTIMONY=OFF \
  -DWITH_GTEST=OFF
```

On Windows:

```powershell
cmake -S . -B build-antimony `
  -DCMAKE_INSTALL_PREFIX="./install-antimony" `
  -DANT_DEPENDENCIES_INSTALL_PREFIX="C:/path/to/libroadrunner-deps-install" `
  -DCMAKE_BUILD_TYPE=Release `
  -DWITH_PYTHON=ON `
  -DWITH_QTANTIMONY=OFF `
  -DWITH_GTEST=OFF
```

You can change these options:

| Option | Effect |
|---|---|
| `-DWITH_PYTHON=OFF` | Does not make the Python package |
| `-DWITH_JULIA=ON` | Makes the Julia package |
| `-DWITH_QTANTIMONY=ON` | Makes the editor. Set `QT5_DIR` to the folder with the CMake files of Qt, for example `Qt5.15.16/5.15.16/msvc2019_64/lib/cmake/Qt5` |
| `-DWITH_GTEST=ON` | Makes the tests |
| `-A x86` (Windows) or `-DCMAKE_OSX_ARCHITECTURES=...` (macOS) | Builds for a different type of processor |

## 5. Build and install

On macOS and Linux:

```bash
cmake --build build-antimony --target install --parallel
```

On Windows:

```powershell
cmake --build build-antimony --config Release --target install --parallel
```

The result is in the folder `install-antimony`:

- `lib` contains the library.
- `include` contains the header files for C and C++.
- `bindings/python` contains the Python package.
- `bindings/julia/Antimony` contains the Julia package, with a copy of the library.
- `bin` contains the editor.

The last three are there only if you set their options to `ON`.

## 6. Make a Python wheel

A wheel is a file that `pip` can install. Do these steps in the folder `install-antimony/bindings/python`:

1. Install the tools:

   ```bash
   pip install build setuptools wheel
   ```

2. Make the wheel:

   ```bash
   python -m build --wheel --no-isolation
   ```
