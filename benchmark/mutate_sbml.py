"""Random edits of SBML files, and what the reference wheel makes of them as Antimony text.

Same arguments as mutate.py, and `antimony-fast --from-sbml --check OUTDIR/list.tsv` compares.
COUNT 0 takes the files as they are."""
import os, random, re, sys
import mutate

TAG = re.compile(r'<!--.*?-->|<\?.*?\?>|<[^>]*>|[^<]+', re.S)
ATTRIBUTE = re.compile(r'\s+([\w:]+)\s*=\s*("[^"]*"|\'[^\']*\')')
VALUES = '''"" "0" "1" "-1" "2" "1.5" "1e3" "INF" "-INF" "NaN" "abc" "1 " " 1" "true" "false" "yes" "SBO:0000290" "SBO:0000020" "SBO:29" "S1" "k1"
"mole" "litre" "dimensionless" "item" "second" "metre" "meter" "volume" "substance" "time" "1S" "a b" "a&amp;b" "a&quot;b" "é" "at" "species" "sin" "time" "SBML:0000001" "3" "01" "1e400" "+1" "1." ".5" "default_compartment"'''.split(' ')
VALUES = [v for x in VALUES for v in x.split('\n')]
TEXTS = ['x', '', ' ', '\n', '1', '1.5', '-2', '1e5', 'S1', 'k1', '&amp;', '&lt;', 'é', '*', '`', '  a  b ', 'a\\b', 'cat', '. ', ' , ', '&quot;', '&nbsp;', '&#945;', '"""', '```', 'true', '0.1', '123456789012', '1e-20', 'NaN', '-0', '&#38;amp;']
TAGS = '''<br/> <p>a</p> <b>x</b> <i>x</i> <a href="u">t</a> <ul><li>x</li></ul> <notes><p xmlns="http://www.w3.org/1999/xhtml">n</p></notes> <notes><body xmlns="http://www.w3.org/1999/xhtml"><p>n</p>m</body></notes>
<annotation><x:y xmlns:x="u"/></annotation> <cn>1</cn> <cn type="integer">2</cn> <cn type="rational">1<sep/>2</cn> <cn type="e-notation">1<sep/>2</cn> <ci>S1</ci> <times/> <plus/> <minus/> <power/> <pi/> <true/> <exp/> <root/> <log/> <lt/> <and/> <not/>
<apply><exp/><ci>S1</ci></apply> <apply><minus/><cn>1</cn></apply> <apply><and/><true/><false/></apply> <!--c--> <![CDATA[x]]> <listOfModifiers/> <annotation/> <notes/>'''.replace('\n', ' ')
TAGS = re.findall(r'(?:<[^>]*>[^<\s]*)+', TAGS)


# Many rules hold for some versions of SBML only.
VERSIONS = {'2.1': 'level2', '2.2': 'level2/version2', '2.3': 'level2/version3', '2.4': 'level2/version4', '2.5': 'level2/version5',
            '3.1': 'level3/version1/core', '3.2': 'level3/version2/core'}


def other_version(rng, text):
    root = re.search(r'<sbml\b[^>]*>', text)
    level, version = (re.search(rf'\s{a}="(\d)"', root[0] if root else '') for a in ('level', 'version'))
    if not level or not version or f'{level[1]}.{version[1]}' not in VERSIONS: return text
    old, new = f'{level[1]}.{version[1]}', rng.choice(list(VERSIONS))
    if new[0] != old[0] and rng.random() < .9: return text
    changed = root[0].replace(level[0], f' level="{new[0]}"').replace(version[0], f' version="{new[2]}"')
    return text.replace(root[0], changed.replace(f'/sbml/{VERSIONS[old]}"', f'/sbml/{VERSIONS[new]}"'))


def edit(rng, text):
    if rng.random() < .1: text = other_version(rng, text)
    # Models without an id are left to the C++ code.
    if rng.random() < .5: text = re.sub(r'<model\b(?![^>]*\s(id|name)\s*=)', '<model id="m0"', text)
    t = TAG.findall(text)
    for _ in range(rng.choice([1, 1, 1, 2, 3])):
        i = rng.randrange(len(t))
        k = rng.randrange(14)
        if k < 6:
            i = next((j for j in [*range(i, len(t)), *range(i)] if t[j][:1] == '<' and ATTRIBUTE.search(t[j])), i)
            a = list(ATTRIBUTE.finditer(t[i]))
            if not a: continue
            m = rng.choice(a)
            if k == 0: new = ''
            elif k == 1: new = f' {m[1]}={rng.choice(VALUES)}'
            elif k == 2:
                other = ATTRIBUTE.findall(rng.choice(t)) or [(m[1], m[2])]
                new = f' {m[1]}={rng.choice(other)[1]}'
            elif k == 3:
                same = re.findall(rf'\s{m[1]}=("[^"]*")', text) or ['""']
                new = f' {m[1]}={rng.choice(same)}'
            elif k == 4:
                other = [x for x in re.findall(r'\s([\w:]+)=', text)]
                new = m[0] + f' {rng.choice(other)}={rng.choice(VALUES)}'
            else: new = f' {rng.choice([m[1], "name", "id", "units", "sboTerm", "value", "constant", "metaid", "stoichiometry"])}={rng.choice(VALUES)}'
            t[i] = t[i][:m.start()] + new + t[i][m.end():]
            continue
        if k == 6: del t[i]
        elif k == 7: t.insert(i, rng.choice(TAGS))
        elif k == 8: t[i] = rng.choice(TEXTS) if t[i][:1] != '<' else rng.choice([t[i], '', rng.choice(t)])
        else:
            # A whole element: remove, repeat, or move.
            i = next((j for j in [*range(i, len(t)), *range(i)] if re.match(r'<\w', t[j])), None)
            if i is None: continue
            end, depth = i, 0
            while end < len(t):
                x = t[end]
                depth += bool(re.match(r'<[\w]', x)) and not x.endswith('/>')
                depth -= x.startswith('</')
                end += 1
                if depth <= 0: break
            part = t[i:end]
            if k in (9, 10): del t[i:end]
            elif k == 11: t[i:i] = part
            elif k == 12:
                del t[i:end]
                j = rng.randrange(len(t) + 1); t[j:j] = part
            else:
                inner = [j for j in range(i, end) if t[j][:1] != '<']
                if inner: t[rng.choice(inner)] = rng.choice(TEXTS)
        if not t: break
    return ''.join(t)


def work(out, ids):
    import antimony, signal
    signal.signal(signal.SIGALRM, signal.SIG_DFL)
    log = open(f'{out}/log{ids[0]}.{os.getpid()}', 'w', buffering=1)
    for i in ids:
        text = open(f'{out}/{i}.txt', newline='').read()
        print('start', i, file=log)
        signal.alarm(60)
        antimony.clearPreviousLoads()
        r = antimony.loadSBMLString(text)
        x = antimony.getAntimonyString(None) if r != -1 else None
        signal.alarm(0)
        if x: open(f'{out}/{i}.xml', 'w', newline='').write(x)
        print('done', i, int(bool(x)), file=log)
        antimony.freeAll()


if __name__ == '__main__':
    mutate.work = work
    mutate.mutate = edit
    if len(sys.argv) > 1 and sys.argv[1] != '--work':
        limit = int(sys.argv[4]) if len(sys.argv) > 4 else (10**9 if sys.argv[2] == '0' else 20000)
        seeds = []
        for f in mutate.files('.xml'):
            if os.path.getsize(f) < limit:
                try: seeds.append((f, open(f, newline='', encoding='utf-8').read()))
                except UnicodeDecodeError: pass
        if sys.argv[2] == '0':
            order = iter(seeds)
            sys.argv[2] = str(len(seeds))
            mutate.mutate = lambda rng, text: next(order)[1]
        mutate.SEEDS = [s for f, s in seeds]
    mutate.main(os.path.abspath(__file__))
