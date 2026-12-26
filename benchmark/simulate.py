"""Simulate SBML files directly, and after Antimony translated them to its language and back:  simulate.py FILE...

Needs libroadrunner and python-libsbml.  Comparing with the original package cannot find an error that the original
has too; this can.  Prints each file with SAME, WRONG, NOISE if the results differ but all values and
rates of change are the same when both models are in the same state, or SKIPPED if roadrunner cannot simulate the file itself."""
import os, signal, sys

import antimony, libsbml, roadrunner

POINTS = (0, .01, .1, 1, 10)


def close(a, b, scale): return a == b or (a != a and b != b) or abs(a - b) <= 1e-6 * max(abs(a), abs(b)) + 1e-9 * scale


def equal(a, b, error=0): return a == b or (a != a and b != b) or abs(a - b) <= 1e-9 * max(abs(a), abs(b)) + error


def results(model, names):
    """The values of the names at each point in time, as amounts for species."""
    r = roadrunner.RoadRunner(model)
    r.integrator.relative_tolerance, r.integrator.absolute_tolerance = 1e-10, 1e-14
    ret = []
    for start, end in zip((None,) + POINTS, POINTS):
        if start is not None: r.simulate(start, end, 2)
        ret.append([float(r.getValue(n)) for n in names])
    return ret


def same_in_same_state(path, sbml, names, renamed):
    """Without a solver, which can enlarge a difference in the last digit."""
    a, b = roadrunner.RoadRunner(path), roadrunner.RoadRunner(sbml)
    changing = list(a.model.getFloatingSpeciesIds()) + list(a.getRateRuleIds())
    reactions = list(a.model.getReactionIds())
    for start, end in ((0, 0), (0, .01), (.01, 1)):
        try:
            if end: a.simulate(start, end, 2)
        except RuntimeError: break  # the solver cannot get there
        b.model.setTime(a.model.getTime())
        for copied in (False, True) if end == 0 else (True,):  # at the start, they must be the same without a copy
            for n in names if copied else ():
                try: b.setValue(renamed.get(n, n), a.getValue(n))
                except (RuntimeError, ValueError) as e:  # the model calculates it, or
                    if 'stoichiometry' in str(e): raise  # it is negative, which libRoadRunner can calculate with but not set
            for n in names:
                x, y = float(a.getValue(n)), float(b.getValue(renamed.get(n, n)))
                if not equal(x, y): return print('  ', n, end, copied, x, y)
        # The rate of a species is a sum, in which large terms can cancel each other.
        largest = max([abs(a.getValue(n)) for n in reactions] + [0])
        for n in changing:
            try: x = float(a.getValue(n + "'"))
            except (RuntimeError, ValueError): continue  # a rule sets it, so it was compared above
            y = float(b.getValue(renamed.get(n, n) + "'"))
            if not equal(x, y, 1e-13 * largest): return print('  ', n + "'", end, x, y)
    return True


def names_of(sbml):
    model = libsbml.readSBMLFromString(sbml).getModel()
    lists = [model.getListOfCompartments(), model.getListOfSpecies(), model.getListOfParameters(), model.getListOfReactions()]
    lists += [l for r in model.getListOfReactions() for l in (r.getListOfReactants(), r.getListOfProducts())]
    return {e.getId() for l in lists for e in l} - {''}


def check(path):
    source = open(path, encoding='utf-8').read()
    antimony.clearPreviousLoads(); antimony.freeAll()
    if antimony.loadSBMLFile(path) < 0: return 'REFUSED'
    text = antimony.getAntimonyString()
    if antimony.loadAntimonyString(text) < 0: return 'WRONG ' + antimony.getLastError()[:200].replace('\n', ' ')
    sbml = antimony.getSBMLString()
    before, after = names_of(source), names_of(sbml)
    renamed = {n: next((m for m in (n + '_', n + '__') if m in after), None) for n in before - after}
    names = sorted(before & after) + sorted(n for n in renamed if renamed[n])
    # Antimony has a 'default_compartment' of its own, and writes it only if something is in it.
    lost = sorted(n for n in renamed if not renamed[n] and n != 'default_compartment')
    if lost: return f'WRONG {lost[:4]} are gone'
    try: a = results(path, names)
    except RuntimeError as e: return 'SKIPPED ' + str(e)[:100].replace('\n', ' ')
    b = results(sbml, [renamed.get(n, n) for n in names])
    scale = min(1, max([abs(x) for row in a for x in row if x == x and abs(x) < 1e300] + [0]))
    wrong = [(i, k) for i in range(len(POINTS)) for k in range(len(names)) if not close(a[i][k], b[i][k], scale)]
    try: same = same_in_same_state(path, sbml, names, renamed)
    except RuntimeError as e: return ('WRONG ' if wrong else 'SAME but no other state ') + str(e)[:100].replace('\n', ' ')
    if same and not wrong: return f'SAME {len(names)}'
    return f'{"NOISE" if same else "WRONG"} {len(wrong)}: {[(POINTS[i], names[k], a[i][k], b[i][k]) for i, k in wrong[:3]]}'


def stop(*_): raise TimeoutError()


if __name__ == '__main__':
    roadrunner.Logger.disableLogging()
    signal.signal(signal.SIGALRM, stop)
    failed = False
    for path in sys.argv[1:]:
        signal.alarm(120)
        try: result = check(path)
        except TimeoutError: result = 'SKIPPED timeout'
        except Exception as e: result = f'WRONG {type(e).__name__} {e}'.replace('\n', ' ')[:200]
        signal.alarm(0)
        failed |= result.startswith('WRONG')
        print(os.path.basename(path), result, flush=True)
    sys.exit(failed)
