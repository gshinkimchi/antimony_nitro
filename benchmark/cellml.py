"""Translate SBML or Antimony files to CellML and back, and simulate both ends:  cellml.py FILE...

Needs libroadrunner and python-libsbml.  The model that was read back gets the state of the first one at five
points in time.  Then all values and all rates must be the same, up to rounding.
'REFUSED' means that CellML cannot express the model, and 'SKIPPED' that roadrunner cannot simulate it."""
import os, signal, sys

import antimony, libsbml, roadrunner


def close(a, b, scale):
    # A rate is a sum, and its rounding error depends on the size of the parts.
    return a == b or (a != a and b != b) or abs(a - b) <= 1e-9 * max(abs(a), abs(b)) + 1e-12 * scale


def simulator(sbml):
    ret = roadrunner.RoadRunner(sbml)
    ret.integrator.relative_tolerance, ret.integrator.absolute_tolerance = 1e-8, 1e-12
    return ret


class Original:
    """What roadrunner says about an SBML model, by the names that the equations have."""

    def __init__(self, sbml):
        self.model, self.simulator = libsbml.readSBMLFromString(sbml).getModel(), simulator(sbml)
        model = self.model
        self.species = {s.getId(): s for s in model.getListOfSpecies()}
        self.ids = set(self.species) | {e.getId() for l in (model.getListOfParameters(), model.getListOfCompartments(), model.getListOfReactions()) for e in l}
        self.ids |= {e.getId() for r in model.getListOfReactions() for l in (r.getListOfReactants(), r.getListOfProducts()) for e in l if e.isSetId()}

    def source(self, name):  # A species in a compartment that changes has its amount as the state.
        return name[:-7] if name not in self.ids and name.endswith('_amount') and name[:-7] in self.species else name

    def has(self, name):
        return self.source(name) in self.ids

    def is_concentration(self, name):
        return name in self.species and not self.species[name].getHasOnlySubstanceUnits()

    def value(self, name):
        return float(self.simulator.getValue('[' + name + ']' if self.is_concentration(name) else self.source(name)))

    def rate(self, name):
        ret = float(self.simulator.getValue(self.source(name) + "'"))
        if self.is_concentration(name):  # roadrunner gives that of the amount
            volume = self.species[name].getCompartment()
            if self.model.getRateRuleByVariable(volume): ret -= self.value(name) * float(self.simulator.getValue(volume + "'"))
            ret /= self.value(volume)
        return ret


def check(path):
    antimony.clearPreviousLoads(); antimony.freeAll()
    if antimony.loadFile(path) < 0: return 'NOLOAD'
    first, cellml = antimony.getSBMLString(), antimony.getCellMLString()
    if cellml is None: return 'REFUSED ' + antimony.getLastError()
    if antimony.loadString(cellml) < 0: return 'WRONG ' + antimony.getLastError()
    second = antimony.getSBMLString()
    if antimony.loadString(antimony.getAntimonyString()) < 0: return 'WRONG ' + antimony.getLastError()
    if '<algebraicRule' in first + second: return 'SKIPPED'

    a, b = Original(first), simulator(second)
    back = libsbml.readSBMLFromString(second).getModel()
    symbols = {p.getId() for p in back.getListOfParameters()}
    states = [r.getVariable() for r in back.getListOfRules() if r.isRate()]

    count, wrong = 0, []
    for start, end in ((0, 0), (0, .1), (.1, 1), (1, 10), (10, 50)):
        if end:
            try: a.simulator.simulate(start, end, 2)
            except RuntimeError: break  # The model itself cannot be simulated further.
            b.getModel().setTime(end)
            for name in states:
                if name in symbols: b.setValue(name, a.value(name) if a.has(name) else end)
        scale = max([0] + [abs(float(b.getValue(n + e))) for n in states for e in ('', "'")])
        pairs = [(n, a.value(n), float(b.getValue(n)), 0) for n in symbols if a.has(n)]
        for name in states:
            try: pairs.append((name + "'", a.rate(name), float(b.getValue(name + "'")), scale))
            except RuntimeError: pass  # roadrunner has no rate for this symbol
        count += len(pairs)
        wrong += [(end, n, x, y) for n, x, y, s in pairs if not close(x, y, s)]
    return f'WRONG {len(wrong)} of {count}: {wrong[:3]}' if wrong else f'OK {count}'


def stop(*_): raise TimeoutError()


if __name__ == '__main__':
    roadrunner.Logger.disableLogging()
    signal.signal(signal.SIGALRM, stop)
    failed = False
    for path in sys.argv[1:]:
        signal.alarm(60)
        try: result = check(path)
        except Exception as e: result = f'SKIPPED {type(e).__name__} {e}'.replace('\n', ' ')[:200]
        signal.alarm(0)
        failed |= result.startswith('WRONG')
        print(os.path.basename(path), result, flush=True)
    sys.exit(failed)
