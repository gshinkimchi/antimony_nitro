"""Random edits of models that the fast path accepts, compared with the reference wheel.

mutate.py OUTDIR COUNT SEED [LIMIT]     (run with a Python that has the official antimony)
antimony-fast --check OUTDIR/list.tsv

The reference may crash or hang on an odd model, so workers are separate
processes (WORKERS of them) that are restarted after the model that broke them."""
import glob, os, random, re, subprocess, sys

TOKEN = re.compile(r'"[^"\n]*"|```.*?```|//[^\n]*|[A-Za-z_]\w*|[0-9.]+(?:[eE][-+]?\d+)?|->|=>|:=|[<>=!]=|&&|\|\||\n| +|.', re.S)
EXTRA = '''; ; , ( ) = := ' : -> => + - * / ^ < > <= == != && || ! $ . % in is has at after end model function species
compartment const var formula reaction unit substanceOnly 0 1 2 -1 1e3 0.5 1e-12 1/2 (1/2) (-1) 1.50 1e400 time pi inf nan true false avogadro
sin( log( pow( piecewise( and( x S1 S2 _J0 _E0 k1 comp volume substance time_unit extent litre mole second item metre meter
default_compartment sboTerm "abc" "a&b" mM = := \n S1->S2; x=1; x:=time; at time>1: x=2; unit u=1e-3mole/litre; S1in c;
species S1 in c; x'=1; const x; var x; x has u; x is "name"; x identity "urn:a"; x notes "text"; compartment c=1; 1mM 3litre -o -| -('''.replace(' ', '\0').replace('\n', '\0').split('\0') + ['\n', '\n', ' ']

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# Texts to start from, if not the models in this repository.
SEEDS = []


def mutate(rng, text):
    t = TOKEN.findall(text)
    solid = [i for i, x in enumerate(t) if not x.isspace() and not x.startswith('//')]
    words = [t[i] for i in solid]
    for _ in range(rng.choice([1, 1, 1, 2, 3])):
        if len(t) < 3: break
        i = rng.choice(solid) if solid else 0
        i = min(i, len(t) - 1)
        k = rng.randrange(8)
        if k == 0: del t[i]
        elif k == 1: t.insert(i, ' ' + t[i] + ' ')
        elif k == 2: t[i] = rng.choice(words)
        elif k == 3: t[i] = rng.choice(EXTRA)
        elif k == 4: t.insert(i, ' ' + rng.choice(EXTRA) + ' ')
        elif k == 5: t.insert(i, ' ' + rng.choice(words) + ' ')
        else:
            lines = ''.join(t).split('\n')
            a, b = rng.randrange(len(lines)), rng.randrange(len(lines))
            if k == 6: lines[a], lines[b] = lines[b], lines[a]
            elif rng.random() < .5: lines.insert(a, lines[b])
            else: del lines[a]
            t = TOKEN.findall('\n'.join(lines))
        solid = [i for i, x in enumerate(t) if not x.isspace() and not x.startswith('//')]
    return ''.join(t)


def work(out, ids):
    import antimony, signal
    signal.signal(signal.SIGALRM, signal.SIG_DFL)
    log = open(f'{out}/log{ids[0]}.{os.getpid()}', 'w', buffering=1)
    for i in ids:
        text = open(f'{out}/{i}.txt', newline='').read()
        print('start', i, file=log)
        signal.alarm(20)
        antimony.clearPreviousLoads()
        r = antimony.loadAntimonyString(text)
        x = antimony.getSBMLString(antimony.getMainModuleName()) if r != -1 else None
        signal.alarm(0)
        if x: open(f'{out}/{i}.xml', 'w', newline='').write(x)
        print('done', i, int(bool(x)), file=log)
        antimony.freeAll()


def files(*endings):
    """The models of this repository, or those in the folder MODELS."""
    folders = [os.environ['MODELS']] if 'MODELS' in os.environ else [f'{ROOT}/{d}' for d in ('src/test/test-data', 'doc/examples', 'testdir', 'testmodels')]
    return sorted(f for d in folders for f in glob.glob(f'{d}/**/*', recursive=True) if f.endswith(endings))


def main(me):
    if sys.argv[1] == '--work':
        work(sys.argv[2], [int(x) for x in sys.stdin.read().split()])
        sys.exit()
    out, count = sys.argv[1], int(sys.argv[2])
    rng = random.Random(int(sys.argv[3]))
    seeds = SEEDS
    if not seeds:
        limit = int(sys.argv[4]) if len(sys.argv) > 4 else 3000
        seeds = []
        for f in files('.txt', '.ant'):
            if os.path.getsize(f) < limit:
                try: seeds.append(open(f, newline='', encoding='utf-8').read())
                except UnicodeDecodeError: pass
        seeds = [s for s in seeds if len(re.findall(r'^\s*model\b', s, re.M)) < 2]
    os.makedirs(out, exist_ok=True)
    for i in range(count):
        open(f'{out}/{i}.txt', 'w', newline='').write(mutate(rng, rng.choice(seeds)))
    n = int(os.environ.get('WORKERS', 4))
    todo = [list(range(k, count, n)) for k in range(n)]
    running = {}
    bad = set()
    while any(todo) or running:
        for k in range(n):
            if k not in running and todo[k]:
                p = subprocess.Popen([sys.executable, me, '--work', out], stdin=subprocess.PIPE, text=True, stderr=subprocess.DEVNULL)
                p.stdin.write(' '.join(map(str, todo[k]))); p.stdin.close()
                running[k] = p
        for k, p in list(running.items()):
            try: p.wait(.05)
            except subprocess.TimeoutExpired: continue
            del running[k]
            name = f'{out}/log{todo[k][0]}.{p.pid}'
            last = open(name).read().split('\n') if os.path.exists(name) else []
            seen = [int(l.split()[1]) for l in last if l.startswith('start')]
            if not seen: raise SystemExit('a worker cannot start')
            if p.returncode: bad.add(seen[-1])
            todo[k] = todo[k][todo[k].index(seen[-1]) + 1:]
    ok = 0
    with open(f'{out}/list.tsv', 'w') as f:
        for i in range(count):
            if i in bad: continue
            x = f'{out}/{i}.xml'
            good = os.path.exists(x)
            ok += good
            f.write(f"{out}/{i}.txt\t{x if good else '-'}\n")
    print(count, 'models,', ok, 'accepted by the reference,', len(bad), 'made it crash or hang')


if __name__ == '__main__':
    main(__file__)
