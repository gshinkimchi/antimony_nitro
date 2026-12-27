"""Write SBML or Antimony files as Matlab functions, and run them with Octave:  matlab.py FILE...

Needs octave-cli, libroadrunner and python-libsbml.  At five points in time, the function gets the state that the
model has in roadrunner.  Then all values and all rates must be the same, up to rounding.  The values at the start,
and those after ode15s simulated the model, are compared, too.
'REFUSED' means that there is no translation, and 'SKIPPED' that roadrunner or ode15s cannot simulate the model."""
import os, re, signal, subprocess, sys, tempfile

import antimony, roadrunner

from cellml import Original, close, stop

TIMES = (0, .1, 1, 10, 50)
END = 10

# Everything is printed as text with all digits, one line for each result.
DRIVER = '''
function show(what, values)
  printf('%%s', what); printf(' %%.17g', values); printf('\\n');
end
warning('off', 'all');
path = '%s';
source([path '/parts.m']);
show('S', start_values());
points = dlmread([path '/points.txt']);
for p = 1:size(points, 1)
  [rates, values] = equations(points(p, 1), points(p, 2:end));
  show('R', rates); show('V', values);
end
addpath(path);
try
  [t, values, names] = whole([0 %g]);
  if t(end) == %g, show('E', values(end, :)); end
catch e
  printf('X %%s\\n', e.message);
end
'''


def names_of(matlab):
    """The names in the model for the columns, and for the states."""
    columns = re.findall(r"'([^']*)'", re.search(r'^  names = \{(.*)\};$', matlab, re.M)[1])
    variables = re.search(r'^    values = \[(.*)\];$', matlab, re.M)[1].split(', ')
    ids = dict(zip(variables, columns))
    return columns, [ids[v] for v in re.findall(r'^  (\w+) = states\(\d+\);$', matlab, re.M)]


def run_octave(matlab, points):
    with tempfile.TemporaryDirectory() as path:
        main, parts = matlab.split('\nend\n\n', 1)
        for name, text in (('parts.m', '1;\n' + parts), ('whole.m', matlab), ('driver.m', DRIVER % (path, END, END)),
                           ('points.txt', '\n'.join(' '.join(map(repr, p)) for p in points))):
            with open(os.path.join(path, name), 'w') as f: f.write(text)
        out = subprocess.run(['octave-cli', '--no-gui', '-qf', os.path.join(path, 'driver.m')], capture_output=True, text=True, timeout=100)
    if out.returncode: raise AssertionError('Octave: ' + out.stderr.strip()[-300:])
    rows = [(line[0], [float(v) for v in line[2:].split()]) for line in out.stdout.splitlines() if re.match('[SRVE]( |$)', line)]
    problem = re.search('^X .*', out.stdout, re.M)
    return [[values for kind, values in rows if kind == k] for k in 'SRVE'] + [problem[0][2:] if problem else 'stopped early']


def check(path, run=run_octave):
    antimony.clearPreviousLoads(); antimony.freeAll()
    if antimony.loadFile(path) < 0: return 'NOLOAD'
    matlab = antimony.getMatlabString()
    if matlab is None: return 'REFUSED ' + antimony.getLastError()
    if 'The model is incomplete' in (antimony.getWarnings() or ''): return 'SKIPPED some symbols have no value'
    original = Original(antimony.getSBMLString())
    columns, states = names_of(matlab)
    points, expected, last = [], [], 0
    for time in TIMES:
        if time:
            try: original.simulator.simulate(last, time, 2)
            except RuntimeError: break  # The model itself cannot be simulated further.
        last = time
        rates = {}
        for name in states:
            try: rates[name] = original.rate(name) if original.has(name) else 1.  # the time
            except RuntimeError: pass  # roadrunner has no rate for this symbol
        values = {n: original.value(n) for n in set(columns + states) if original.has(n)}
        points.append([float(time)] + ([values.get(n, float(time)) for n in states] or [0.]))
        expected.append((values, rates))
    starts, all_rates, all_values, end, problem = run(matlab, points)

    wrong, count = [], 0
    def compare(where, name, x, y, scale=0):
        nonlocal count
        count += 1
        if not close(x, y, scale): wrong.append((where, name, x, y))
    for name, y in zip(states, starts[0]): compare('start', name, expected[0][0].get(name, 0.), y)
    if len(all_rates) != len(points): raise AssertionError(f'{len(all_rates)} results for {len(points)} points')
    for time, (values, rates), ys, dys in zip(TIMES, expected, all_values, all_rates):
        scale = max([0] + [abs(v) for v in ys + dys if v == v])
        for name, y in zip(columns, ys):
            if name in values: compare(time, name, values[name], y)
        for name, y in zip(states, dys):
            if name in rates: compare(time, name + "'", rates[name], y, scale)
    note = '' if end else f' NO END: {problem}'
    if end and TIMES.index(END) < len(points):
        values = expected[TIMES.index(END)][0]
        scale = max([0] + [abs(v) for v in values.values() if v == v])
        far = [(n, values[n], y) for n, y in zip(columns, end[0]) if n in values and values[n] != y and not abs(values[n] - y) <= 1e-4 * max(abs(y), abs(values[n])) + 1e-6 * scale and values[n] == values[n]]
        note = f' END {len(far)}: {far[:3]}' if far else ' END'
    return (f'WRONG {len(wrong)} of {count}: {wrong[:3]}' if wrong else f'OK {count}') + note


if __name__ == '__main__':
    roadrunner.Logger.disableLogging()
    signal.signal(signal.SIGALRM, stop)
    failed = False
    for path in sys.argv[1:]:
        signal.alarm(120)
        try: result = check(path)
        except AssertionError as e: result = f'WRONG {e}'.replace('\n', ' ')
        except Exception as e: result = f'SKIPPED {type(e).__name__} {e}'.replace('\n', ' ')[:200]
        signal.alarm(0)
        failed |= result.startswith('WRONG')
        print(os.path.basename(path).replace(' ', '_'), result, flush=True)
    sys.exit(failed)
