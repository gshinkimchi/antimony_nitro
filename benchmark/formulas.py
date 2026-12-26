"""Check formulas by their value:  formulas.py COUNT SEED

Writes random SBML formulas, lets Antimony translate them to its own language and back to SBML, and computes both.
Comparing with the original package cannot find an error that the original has too; this can."""
import math, random, sys
import xml.etree.ElementTree as ET

import antimony

MATH = '{http://www.w3.org/1998/Math/MathML}'
VALUES = {'a': 2.0, 'b': -3.0, 'c': 0.5, 'd': 0.0}
ONE = {'abs': abs, 'exp': math.exp, 'ln': math.log, 'floor': math.floor, 'ceiling': math.ceil, 'sin': math.sin, 'cos': math.cos, 'tan': math.tan,
       'arctan': math.atan, 'sinh': math.sinh, 'tanh': math.tanh, 'factorial': lambda x: math.gamma(x + 1), 'sec': lambda x: 1 / math.cos(x),
       'csc': lambda x: 1 / math.sin(x), 'cot': lambda x: 1 / math.tan(x), 'arcsinh': math.asinh}
COMPARE = {'eq': lambda x, y: x == y, 'neq': lambda x, y: x != y, 'lt': lambda x, y: x < y, 'leq': lambda x, y: x <= y,
           'gt': lambda x, y: x > y, 'geq': lambda x, y: x >= y}


def number(rng):
    kind = rng.randrange(5)
    if kind == 0: return f'<cn type="integer">{rng.randint(-4, 4)}</cn>'
    if kind == 1: return f'<cn>{rng.choice((-2.5, -1, 0.1, 1.5, 3, -0.25))}</cn>'
    if kind == 2: return f'<cn type="e-notation">{rng.choice((-2, 1.5, 3))}<sep/>{rng.randint(-2, 2)}</cn>'
    if kind == 3: return f'<cn type="rational">{rng.choice((-3, -1, 1, 2))}<sep/>{rng.randint(2, 5)}</cn>'
    return f'<ci>{rng.choice("abcd")}</ci>'


def apply(op, *args): return f'<apply><{op}/>{"".join(args)}</apply>'


def formula(rng, depth):
    if depth == 0 or rng.random() < .1: return number(rng)
    sub = lambda: formula(rng, depth - 1)
    kind = rng.randrange(20)
    if kind < 4: return apply('minus', sub(), *([sub()] if kind < 2 else []))
    if kind < 8: return apply(rng.choice(('plus', 'times')), *[sub() for _ in range(rng.choice((0, 1, 2, 2, 2, 3, 4)))])
    if kind < 10: return apply('divide', sub(), sub())
    if kind < 13: return apply('power', sub(), sub())
    if kind == 13: return '<apply><root/>' + rng.choice(('', f'<degree>{sub()}</degree>')) + sub() + '</apply>'
    if kind == 14: return '<apply><log/>' + rng.choice(('', f'<logbase>{sub()}</logbase>')) + sub() + '</apply>'
    if kind == 15: return apply(rng.choice(('max', 'min')), *[sub() for _ in range(rng.randint(1, 3))])
    if kind == 16: return apply(rng.choice(('quotient', 'rem')), sub(), sub())
    if kind == 17:
        parts = ''.join(f'<piece>{sub()}{truth(rng, depth - 1)}</piece>' for _ in range(rng.randint(1, 2)))
        return f'<piecewise>{parts}<otherwise>{sub()}</otherwise></piecewise>'
    return apply(rng.choice(list(ONE)), sub())


def truth(rng, depth):
    if depth <= 0: return rng.choice(('<true/>', '<false/>', apply('lt', number(rng), number(rng))))
    kind = rng.randrange(4)
    if kind == 0: return apply('not', truth(rng, depth - 1))
    if kind == 1: return apply('implies', truth(rng, depth - 1), truth(rng, depth - 1))
    if kind == 2: return apply(rng.choice(('and', 'or', 'xor')), *[truth(rng, depth - 1) for _ in range(rng.randint(0, 3))])
    op = rng.choice(list(COMPARE))
    return apply(op, *[formula(rng, depth - 1) for _ in range(2 if op == 'neq' else rng.randint(2, 3))])


def value(e):
    tag = e.tag.replace(MATH, '')
    if tag == 'math': return value(e[0])
    if tag == 'ci': return VALUES[e.text.strip()]
    if tag in ('true', 'false'): return tag == 'true'
    if tag in ('infinity', 'notanumber', 'pi', 'exponentiale'): return {'infinity': math.inf, 'notanumber': math.nan, 'pi': math.pi, 'exponentiale': math.e}[tag]
    if tag == 'cn':
        first, kind = float(e.text), e.get('type')
        second = float(e[0].tail) if len(e) else 0
        return first / second if kind == 'rational' else float(f'{e.text.strip()}e{int(second)}') if kind == 'e-notation' else first
    if tag == 'piecewise':
        for piece in e:
            if piece.tag == MATH + 'otherwise' or value(piece[1]): return value(piece[0])
        return math.nan
    op, args = e[0].tag.replace(MATH, ''), [value(x) if x.tag not in (MATH + 'degree', MATH + 'logbase') else value(x[0]) for x in e[1:]]
    if op == 'plus': return math.fsum(args)
    if op == 'times': return math.prod(args)
    if op == 'minus': return -args[0] if len(args) == 1 else args[0] - args[1]
    if op == 'divide': return args[0] / args[1]
    if op == 'power': return math.pow(*args)
    if op == 'root': return math.pow(args[1], 1 / args[0]) if len(args) == 2 else math.sqrt(args[0])
    if op == 'log': return math.log(args[1]) / math.log(args[0]) if len(args) == 2 else math.log(args[0]) / math.log(10)
    if op in ('max', 'min'): return {'max': max, 'min': min}[op](args)
    if op == 'quotient': return math.trunc(args[0] / args[1])
    if op == 'rem': return math.fmod(*args)
    if op == 'and': return all(args)
    if op == 'or': return any(args)
    if op == 'xor': return sum(args) % 2 == 1
    if op == 'not': return not args[0]
    if op == 'implies': return not args[0] or args[1]
    if op in COMPARE: return all(COMPARE[op](x, y) for x, y in zip(args, args[1:]))
    return ONE[op](*args)


def close(x, y): return x == y or (x != x and y != y) or abs(x - y) <= 1e-9 * max(abs(x), abs(y))


if __name__ == '__main__':
    count, rng, wrong, done = int(sys.argv[1]), random.Random(int(sys.argv[2])), 0, 0
    for _ in range(count):
        text = f'<math xmlns="{MATH[1:-1]}">{formula(rng, rng.randint(1, 4))}</math>'
        try: before = value(ET.fromstring(text))
        except (ArithmeticError, ValueError): continue  # It has no value.
        parameters = ''.join(f'<parameter id="{n}" value="{v}" constant="true"/>' for n, v in VALUES.items())
        sbml = ('<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"><model id="m"><listOfParameters><parameter id="x" constant="false"/>'
                f'{parameters}</listOfParameters><listOfRules><assignmentRule variable="x">{text}</assignmentRule></listOfRules></model></sbml>')
        antimony.clearPreviousLoads(); antimony.freeAll()
        done += 1
        line = ''
        try:
            if antimony.loadSBMLString(sbml) < 0: raise RuntimeError(antimony.getLastError())
            line = next(l for l in antimony.getAntimonyString().split('\n') if ' x := ' in l)
            for step in ('direct', 'text'):
                if step == 'text' and antimony.loadAntimonyString(antimony.getAntimonyString()) < 0: raise RuntimeError(antimony.getLastError())
                after = value(next(ET.fromstring(antimony.getSBMLString()).iter(MATH + 'math')))
                if not close(before, after): raise RuntimeError(f'{step}: {before} became {after}')
        except Exception as e:
            wrong += 1
            print(f'{e!r:.300}\n  {line.strip()}\n  {text[49:-7]}')
    print(f'{done} formulas, {wrong} wrong')
    sys.exit(wrong > 0)
