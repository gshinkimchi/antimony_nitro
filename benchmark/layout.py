"""Time a random model with an automatic layout: layout.py REACTIONS"""
import random, sys, time
import antimony

n, rng = int(sys.argv[1]), random.Random(1)
text = 'model big()\n  model.layout = on\n'
for i in range(n):
    a, b = rng.sample(range(n * 3 // 4), 2)
    text += f'  J{i}: S{a} -> S{b}; k{i}*S{a}; k{i} = {rng.random():.3f};\n'
text += ''.join(f'  S{i} = {i % 7};\n' for i in range(n * 3 // 4)) + 'end\n'
start = time.perf_counter()
assert antimony.loadAntimonyString(text) != -1, antimony.getLastError()
loaded = time.perf_counter()
sbml = antimony.getSBMLString('big')
print(f'{n} reactions: load {loaded - start:.2f} s, export {time.perf_counter() - loaded:.2f} s, {len(sbml)} characters')
