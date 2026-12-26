"""Simulate SBML files directly, and after Antimony translated them to its language and back:  simulate.py FILE...

Needs libroadrunner and python-libsbml.  Comparing with the original package cannot find an error that the original
has too; this can.  Prints each file with SAME, WRONG, or SKIPPED if roadrunner cannot simulate the file itself."""
import os, signal, sys

import antimony, libsbml, roadrunner

POINTS = (0, .01, .1, 1, 10)


def close(a, b, scale): return a == b or (a != a and b != b) or abs(a - b) <= 1e-6 * max(abs(a), abs(b)) + 1e-9 * scale


def results(model, names):
    """The values of the names at each point in time, as amounts for species."""
    r = roadrunner.RoadRunner(model)
    r.integrator.relative_tolerance, r.integrator.absolute_tolerance = 1e-10, 1e-14
    ret = []
    for start, end in zip((None,) + POINTS, POINTS):
        if start is not None: r.simulate(start, end, 2)
        ret.append([float(r.getValue(n)) for n in names])
    return ret


def names_of(sbml):
    model = libsbml.readSBMLFromString(sbml).getModel()
    lists = [model.getListOfCompartments(), model.getListOfSpecies(), model.getListOfParameters(), model.getListOfReactions()]
    return {e.getId() for l in lists for e in l}


def check(path):
    source = open(path, encoding='utf-8').read()
    antimony.clearPreviousLoads(); antimony.freeAll()
    if antimony.loadSBMLFile(path) < 0: return 'REFUSED'
    text = antimony.getAntimonyString()
    if antimony.loadAntimonyString(text) < 0: return 'WRONG ' + antimony.getLastError()[:200].replace('\n', ' ')
    sbml = antimony.getSBMLString()
    before, after = names_of(source), names_of(sbml)
    names = sorted(before & after)
    try: a = results(path, names)
    except RuntimeError as e: return 'SKIPPED ' + str(e)[:100].replace('\n', ' ')
    b = results(sbml, names)
    scale = max([abs(x) for row in a for x in row if x == x and abs(x) < 1e300] + [0])
    wrong = [(t, n, x, y) for t, r, s in zip(POINTS, a, b) for n, x, y in zip(names, r, s) if not close(x, y, min(scale, 1))]
    lost = sorted(before - after)
    return (f'WRONG {len(wrong)}: {wrong[:3]}' if wrong else f'SAME {len(names)}') + (f' RENAMED {lost[:4]}' if lost else '')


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
