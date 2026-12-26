"""Random calls of every function of the library, in random order, with models of all kinds: one line per
sequence, to compare two builds with 'diff':

    PYTHONPATH=PKG python sequences.py OUT SEED COUNT [DETAILS_OF_ONE]

DETAILS_OF_ONE prints the calls and results of that sequence.  'dead' is a crash or a time out.  Not called:
getInteractionDividers, which returns the address of its result, and what docs/fixes.md lists as different."""
import hashlib, inspect, os, random, signal, subprocess, sys, tempfile
import mutate

SMALL = ['a = 1', 'a := 3; a = 4', 'model foo()\n a = 3\n', 'model f() a = 1; end\nmodel g() X: f(); X.a = 5; end', 'S1 -> S2; k*S1; k = 1; S1 = 2',
    'function f(x) x + 1 end; a = f(1, 2)', 'function f(x, y) x + y end; a = f(1, 2); b := f(a, 3)', 'model *g(k) J: S1 -> S2; k*S1; k = 1; S1 = 2; at (time > 1): S1 = 5, k = 2; end',
    'model f(a) a = 1; b = a; end\nmodel g() X: f(q); Y: f(q); q = 3; end', '', '<sbml', '!!', 'compartment c = 2; S in c; S = 1/c; S has mole; unit u = mole/litre; k = 1 u',
    'E: at (x > 1) after 2, priority = 3, persistent = false: x = 0; x\' = 1; x = 0', 'J: A -> B; k*A; k = 1; A = 1; I: C -| J; C = 2; D -( J', 'gene G; G: A--B; A = 1',
    'model a() x = 1; end; a is "disp"', 'x identity "http://identifiers.org/a/b"; x = 1', 'x = 1; x notes "hi"', 'J0: S1 -> S2; 1; J0 < 3; maximize J0']
MODES = {'loadAntimonyString': 0, 'loadSBMLString': 1, 'loadString': 2, 'loadAntimonyFile': 0, 'loadSBMLFile': 1, 'loadFile': 2}

FOLDER = tempfile.TemporaryDirectory()


def sequence(A, seed, models, show):
    rng = random.Random(seed)
    A.clearPreviousLoads(); A.freeAll(); A.clearDirectories(); A.setRemoveFunctionDefinitions(True)
    handles, names, total, folder = [1], [None, '__main', 'f', 'g', 'nosuch'], hashlib.md5(), FOLDER.name
    # The original has no CellML.
    getters = [n for n in dir(A) if n.startswith(('get', 'check', 'print')) and callable(getattr(A, n)) and 'CellML' not in n and n not in ('getInteractionDividers', 'getVersionStr')]
    # The original loses the last line in two ways if it has no end; those are fixed, and would hide the rest.
    pool = [t if t.endswith('\n') else t + '\n' for t in [rng.choice(models) for _ in range(3)] + rng.sample(SMALL, 4)]
    for step in range(rng.randrange(4, 30)):
        k = rng.random()
        if k < .25:
            name = rng.choice(list(MODES)); text = rng.choice(pool)
            if rng.random() < .9:
                xml = text.lstrip().startswith('<'); name = rng.choice([n for n, m in MODES.items() if m in (2, int(xml))])
            args = [text]
            if name.endswith('File'):
                path = f'{folder}/sequence.tmp'; open(path, 'w', newline='', encoding='utf-8').write(text); args = [path]
        elif k < .32: name, args = 'revertTo', [rng.choice(handles + [99])]
        elif k < .38: name, args = 'clearPreviousLoads', []
        elif k < .42: name, args = 'freeAll', []
        elif k < .45: name, args = 'setRemoveFunctionDefinitions', [rng.random() < .5]
        elif k < .47: name, args = rng.choice([('addDirectory', [folder]), ('clearDirectories', [])])
        elif k < .52: name, args = rng.choice(['writeAntimonyFile', 'writeSBMLFile', 'writeCompSBMLFile']), [f'{folder}/sequence.tmp', rng.choice(names)]
        elif k < .75: name, args = rng.choice(['getAntimonyString', 'getSBMLString', 'getCompSBMLString', 'getSBMLWarnings', 'getSBMLInfoMessages']), [rng.choice(names[:2])]
        elif k < .82: name, args = rng.choice(['getLastError', 'getWarnings', 'getNumFiles', 'getMainModuleName', 'getModuleNames']), []
        else:
            name = rng.choice(getters); args = []
            for p in inspect.signature(getattr(A, name)).parameters:
                if 'odule' in p or 'former' in p.lower() or 'replacement' in p.lower(): args.append(rng.choice(names[1:]) if rng.random() < .3 else A.getMainModuleName())
                elif 'type' in p.lower(): args.append(rng.randrange(17))
                elif 'ymbol' in p and p != 'n': args.append(rng.choice(['a', 'x', 'S1', 'k', 'X.a', 'nosuch']))
                else: args.append(rng.randrange(3))
        if name.startswith('write') and os.path.exists(args[0]): os.remove(args[0])
        try: r = getattr(A, name)(*args)
        except Exception as e: r = type(e).__name__
        if name in MODES or name == 'revertTo':
            if isinstance(r, int) and r > 0: handles.append(r)
        r = repr(r).replace(folder, 'FOLDER')
        if name.startswith('write'):
            try: r += repr(open(args[0], encoding='utf-8', errors='replace').read()); os.remove(args[0])
            except OSError: r += 'no file'
        total.update(f'{name}{r}'.encode())
        if show: print(step, name, [str(a).replace(folder, 'FOLDER')[:70] for a in args], r if show > 1 else hashlib.md5(r.encode()).hexdigest()[:8] + ' ' + r[:110], flush=True)
    return total.hexdigest()


def main():
    out, seed, count = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    one = int(sys.argv[4]) if len(sys.argv) > 4 else None
    models = []
    for f in mutate.files('.txt', '.xml'):
        if os.path.getsize(f) < 20000:
            try: models.append(open(f, newline='', encoding='utf-8').read())
            except UnicodeDecodeError: pass
    models = [m for m in models if '\0' not in m]
    if one is not None or os.environ.get('SEQUENCES_FROM'):
        import antimony
        if one is not None: return print(sequence(antimony, seed * 10**7 + one, models, 1 + ('FULL' in os.environ)))
        with open(out, 'a') as o:
            for i in range(int(os.environ['SEQUENCES_FROM']), count):
                signal.alarm(20)
                print(i, sequence(antimony, seed * 10**7 + i, models, 0), file=o, flush=True)
        return
    open(out, 'w').close(); done = 0
    while done < count:
        subprocess.run([sys.executable, *sys.argv], env={**os.environ, 'SEQUENCES_FROM': str(done)}, stderr=subprocess.DEVNULL)
        done = sum(1 for _ in open(out))
        if done < count: print(done, 'dead', file=open(out, 'a')); done += 1


if __name__ == '__main__': main()
