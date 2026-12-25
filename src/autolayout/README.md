# Faster automatic layout

These three files are copies of the ones in
[SBMLNetwork](https://github.com/sys-bio/SBMLNetwork) (revision `e4818e63`, MIT
license, copyright 2024 Sauro Lab, UW Bioengineering; see `LICENSE`), changed to
run faster. They define the same functions, so the linker uses them in place of
the ones in the SBMLNetwork library. The call of `useThisAutolayout` in
`module-sbml.cpp` makes sure of that when Antimony is a static library.

What is different from the original:

* The main loop keeps coordinates in arrays instead of going through several
  virtual calls to libSBML objects for every pair of nodes. It does the same
  arithmetic in the same order, so given the same random numbers it produces
  the same layout, bit for bit.
* Layouts with 400 or more nodes are computed on up to 8 processor cores. Each
  node's forces are still added up in the original order, so the number of cores
  doesn't change the result.
* Nodes are looked up by id in a hash map, not by a linear search.
* Random numbers come from a private generator with a fixed seed. The original
  called `srand(time(0))`, which gave a different layout on every run and also
  reset the random numbers of whatever program was using Antimony.

If SBMLNetwork adopts these changes, delete this directory and its entry in
`CMakeLists.txt`. If a new SBMLNetwork version changes these files, copy the
changes here: a mismatch shows up as duplicate or missing symbols at link time.
