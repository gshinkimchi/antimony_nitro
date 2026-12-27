# Changed files of libSBML

## AssignmentCycles: faster validation

`AssignmentCycles` is a copy of the validation rule with that name in
[libSBML](https://github.com/sbmlteam/libsbml) (revision `b11dd8468`, LGPL
2.1; see `COPYING.txt` and `LICENSE.txt`), changed to run faster. When Antimony
is linked with a static libSBML, the linker uses it in place of the one there
(`useThisAssignmentCycles` makes sure of that).
With a shared libSBML it has no effect: everything works, but slower.

The rule looks for reactions, rules and initial assignments that depend on each
other in a circle. For every name in every formula, the original searched the
list of all reactions. This version puts their ids in a set first. It reports
the same errors in the same order. For a model with 17,516 reactions, the
original rule took about two thirds of the time needed to load the model.

The class must keep the same members as in libSBML, because libSBML creates the
objects. If a new version of libSBML changes these files, copy the changes here.
If libSBML adopts this change, delete this directory and its entry in
`CMakeLists.txt`.

## Polygon: no endless loop

`Polygon.cpp` is a copy of the file with that name, from the same revision and
under the same license. The original never finished reading an old
`<curveSegment>` without a `<start>` or an `<end>`, and used more and more
memory. This version skips the segment. `useThisPolygon` makes the linker use it.
The same rules apply: keep the members, copy later changes, and delete the file
when libSBML has fixed this.
