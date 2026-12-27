# What is different from the original

The output is the same as that of Antimony 3.3.0, byte for byte, except for the changes on this page. [How this was checked](results.md#is-the-output-the-same).

The numbers in brackets are reports of users in the original project.

- [CellML](cellml.md) can be read and written, without another library ([86](https://github.com/sys-bio/antimony/issues/86)).
- Models can be written as [Matlab functions](matlab.md) ([26](https://github.com/sys-bio/antimony/issues/26)).
- The editor QTAntimony has a tab for CellML and one for Matlab. The menu *View* shows and hides them.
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
- Models that use a value of a submodel in a formula, such as `y := A.x`, were rejected. Only the rates of reactions could do that. A reaction that used a value four levels down (`A.B.C.x`) crashed. If a model replaced something four levels down, nested SBML named the wrong element.
- An SBML model that uses models from other files could not be loaded with a relative path that has a folder, such as `models/main.xml`.
- Crashes, also found while testing: bare numbers together with a layout, constraints that are not flux bounds, replaced uncertainties, deleted reactions in submodels of submodels, submodels in a file that has a prefix for SBML itself (`<sbml:model>`), and SBML with the wrong namespace. Some layouts never finished loading, and neither did two damaged SBML files. Those two are an error now.
- The same model always gets the same automatic layout, and the same result whatever was loaded before it.

## Still the same as in the original

**Nested SBML loses changes to submodels.** `getCompSBMLString` and `writeCompSBMLFile` keep the submodels apart. If a model changes a value of a submodel (`A.k = 7`), or connects two submodels (`A.x is B.x`), their output does not have that change, and there is no warning. `getSBMLString` and `writeSBMLFile` are right. To keep the change in nested SBML, connect the value to one of the model itself: `k2 = 7; A.k is k2`.
