"""Time every test model in both directions: small.py OUT.json, once per package.
small.py --compare ORIGINAL.json FORK.json"""
import json, os, statistics, sys, time


def best(load, text, export):
    import antimony
    times = []
    for _ in range(5):
        antimony.clearPreviousLoads()
        start = time.perf_counter()
        if load(text) == -1: return None
        out = export(None)
        times.append(time.perf_counter() - start)
        antimony.freeAll()
        if sum(times) > 5: break
    return min(times) if out else None


if sys.argv[1] == '--compare':
    old, new = (json.load(open(f)) for f in sys.argv[2:4])
    for title, ending in (('Antimony to SBML', ('.txt', '.ant')), ('SBML to Antimony', '.xml')):
        both = [f for f in old if f.endswith(ending) and old[f] and new.get(f)]
        ratio = sorted(old[f] / new[f] for f in both)
        a, b = sum(old[f] for f in both), sum(new[f] for f in both)
        print(f'{title}: {len(both)} models, {a:.2f} s to {b:.2f} s ({a / b:.1f}x); one model: median {statistics.median(ratio):.0f}x,'
              f' slowest tenth below {ratio[len(ratio) // 10]:.1f}x, {sum(r >= 1000 for r in ratio)} at least 1000x, {sum(r < 1 for r in ratio)} slower than before')
else:
    import antimony
    from mutate import files
    result = {}
    for f in files('.txt', '.ant', '.xml'):
        if '/runtime_evaluation/' in f: continue
        try: text = open(f, newline='', encoding='utf-8').read()
        except UnicodeDecodeError: continue
        antimony.clearDirectories(); antimony.addDirectory(os.path.dirname(f))
        xml = f.endswith('.xml')
        result[f] = best(antimony.loadSBMLString if xml else antimony.loadAntimonyString, text, antimony.getAntimonyString if xml else antimony.getSBMLString)
    json.dump(result, open(sys.argv[1], 'w'))
