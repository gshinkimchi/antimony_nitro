"""Random models built from the grammar, in the form that mutate.py uses.

Few names are shared by everything, so that they clash and depend on each other."""
import os
import random
import mutate

NAMES = 'S1 S2 S3 A B c c2 k1 k2 V n J0 J1 E1 mM u2 x y default_compartment'.split()
UNITS = 'mole litre second item metre gram mM u2 substance volume time_unit extent area length dimensionless kelvin liter meter grams volt hour'.split()
UNARY = 'sin cos tan exp ln log log10 sqrt sqr abs floor ceil factorial arcsin acosh sech not'.split()
BINARY = 'pow root log max min and or xor plus times minus divide eq lt geq neq delay'.split()

# How many models have flux balance statements.
FBC = float(os.environ.get('FBC', .1))

class Gen:
    def __init__(self, rng):
        self.r = rng
        self.names = rng.sample(NAMES, rng.randrange(4, len(NAMES)))
        self.funcs = {}

    def pick(self, *a): return self.r.choice(a)
    def odds(self, p): return self.r.random() < p
    def name(self): return self.r.choice(self.names)

    def number(self):
        r = self.r
        return self.pick(str(r.randrange(20)), f'{r.random()*10:.{r.randrange(1,20)}g}', f'{r.randrange(1,99)}e{r.randrange(-30,30)}', '0', '1', '-inf', '1.0', '.5', '3.', '0.10', '1E3', '2147483648', '123456789012345678', '1e-320', '0.0001', '0.00001', '1e15', '100000000000000')

    def formula(self, d=3, args=None):
        r, f = self.r, lambda: self.formula(d - 1, args)
        k = r.randrange(12) if d > 0 else r.randrange(3)
        if k < 1: return self.number() + (' ' + r.choice(UNITS) if self.odds(.04) and args is None else '')
        if k < 3: return r.choice(args) if args else self.name()
        if k < 7: return f() + self.pick(' + ', '-', '*', '/', '^', ' * ', ' + ', '*', '/') + f()
        if k == 7: return '(' + f() + ')'
        if k == 8: return self.pick('-', '-', '+', '!', '-') + f()
        if k == 9: return f() + self.pick(' < ', '>', '<=', '>=', '==', '!=', ' && ', ' || ', ' % ') + f()
        if k == 10:
            u = r.randrange(4)
            if u == 0 and self.funcs:
                n = r.choice(list(self.funcs)); return f"{n}({', '.join(f() for _ in range(self.funcs[n]))})"
            if u == 1: return f'{r.choice(BINARY)}({f()}, {f()})'
            if u == 2: return 'piecewise(' + ', '.join(f() for _ in range(r.randrange(1, 6))) + ')'
            return f'{r.choice(UNARY)}({f()})'
        return self.pick('time', 'pi', 'true', 'false', 'avogadro', 'exponentiale', '(1/2)', '(-3/4)', 'inf', '(2/3)')

    def units(self, d=2):
        r = self.r
        k = r.randrange(6) if d else 0
        if k < 2: return self.pick('', '', '', self.number() + ' ', '1e-3 ') + r.choice(UNITS)
        if k == 2: return self.units(d - 1) + '^' + self.pick('2', '-1', '3', '0.5')
        if k == 3: return self.number() + self.pick('*', '/') + self.units(d - 1)
        if k == 4: return '(' + self.units(d - 1) + ')'
        return self.units(d - 1) + self.pick(' / ', ' * ', '/') + self.units(d - 1)

    def side(self):
        return ' + '.join(self.pick('', '', '', '2 ', '1.5', 'n ', '$') + self.name() for _ in range(self.pick(0, 1, 1, 1, 2, 2, 3)))

    def value(self):
        return self.formula(self.pick(0, 0, 0, 1, 2, 3))

    def setting(self):
        return self.pick(f' = {self.value()}', f' = {self.value()}', f' = {self.number()} {self.r.choice(UNITS)}', f' := {self.value()}', f"' = {self.value()}", f' has {self.units()}', f' in {self.name()}', '', f' = {self.number()}/{self.name()}', f' = {self.number()}*{self.name()}', ' =')

    def text(self): return self.pick('"abc"', '"a & b < c"', '"it\'s \\"x\\""', '"urn:miriam:x:1"', '"urn:miriam:x:2"', '"é"', '""', '"a > b"', '"&amp; &#x3b1;"')

    def notes(self):
        w = lambda: self.pick('word', '*it*', '**st**', '__b__', '[t](http://a.b)', '[t](u "ti")', 'a_b_c', '_e_', 'x|y', '1. z', '- q', '# h', '&', "it's", 'a  b', '**', '*', '', '---', '|--|--|', '| a | b |', '**b** c')
        return '```\n' + '\n'.join(' '.join(w() for _ in range(self.pick(0, 1, 1, 2, 4))) for _ in range(self.r.randrange(1, 7))) + '\n```' if self.odds(.6) else self.text()

    def statement(self):
        r, n = self.r, self.name
        if self.fbc and self.odds(.4): return self.flux()
        k = r.randrange(23)
        if k < 5: return n() + self.setting()
        if k < 9: return self.pick('', n() + ': ', n() + ': ', 'J0: ') + self.side() + self.pick(' -> ', ' => ') + self.side() + '; ' + self.pick('', self.formula(), self.formula(2)) + self.pick('', '', '', ' in ' + n())
        if k < 12:
            t = self.pick('species', 'species', 'compartment', 'var', 'const', 'var species', 'const species', 'substanceOnly species', 'const compartment', 'formula', 'const formula', 'reaction', 'var compartment')
            return t + ' ' + ', '.join(self.pick('', '', '', '$') + n() + self.pick('', '', '', self.setting(), ' in ' + n()) for _ in range(r.randrange(1, 4)))
        if k == 12: return f'unit {self.pick(n(), "mM", "u2", "substance", "time_unit", "volume", "extent", "hour")} = {self.units()}'
        if k == 13: return f'{n()} has {self.units()}'
        if k < 16:
            mod = ''.join(self.pick('', f', {self.pick("priority", "t0", "persistent", "fromTrigger")} = {self.pick("true", "false", self.value())}') for _ in range(2))
            return self.pick('', n() + ': ', 'E1: ') + 'at ' + self.formula() + self.pick('', '', ' after ' + self.formula(1)) + mod + ': ' + ', '.join(f'{n()} = {self.value()}' for _ in range(r.randrange(1, 4)))
        if k == 16: return f'{n()} is {self.text()}'
        if k == 17: return f'{n()} {self.pick("identity", "is", "part", "hypernym", "origin", "publication", "description", "isVersionOf", "instance", "hasTaxon")} ' + ', '.join(self.text() for _ in range(r.randrange(1, 4)))
        if k == 18: return self.pick(n(), 'model') + ' notes ' + self.notes()
        if k == 19: return f'{self.pick(n(), "model")}.sboTerm = {self.pick("SBO:0000290", "12", "0", "9999999")}'
        if k == 20: return f'model {self.pick("identity", "publication", "taxon")} {self.text()}'
        if k == 21: return self.pick(f'{self.pick(n(), "model")} created "2019-07-29T10:53:09Z"', f'model modified "2019-07-29T10:53:09+01:00", "2020-02-29T10:53:09Z"', 'model creator1.givenName "A"', 'model creator1.familyName "B"', 'model creator2.name "C D"', 'model creator1.email "e@f"', 'J0.kineticLaw.sboTerm = 101')
        return f'{self.pick("", n() + ": ")}{n()} {self.pick("-o", "-|", "-(")} {self.pick(n(), "J0", "J0", "J1")}; '

    def flux(self):
        r, n = self.r, self.name
        rx = lambda: self.pick('J0', 'J0', 'J1', 'J1', n())
        end = lambda: self.pick('0', '-1', '10', '2.5', '-3.25', '1000', '1234567', '-0', '0.00001', '1e3', 'inf', 'k1', 'k2', 'k1', n())
        up = self.odds(.8)
        op = lambda: self.pick('<', '<=', '<=', '<') if up else self.pick('>', '>=')
        k = r.randrange(13)
        if k < 4: return self.pick('', 'constraint: ', 'constraint c1: ', f'constraint {n()}: ') + self.pick(f'{end()} {op()} {rx()} {op()} {end()}', f'{end()} {op()} {rx()} {op()} {end()}', f'{end()} {op()} {rx()}', f'{rx()} {op()} {end()}', f'{rx()} == {end()}', f'{end()} == {rx()}', f'{rx()} != {end()}', f'{rx()} > {end()} < 3')
        if k < 6:
            term = lambda: self.pick('', '', '2 * ', '-1.5*', '3e5 * ', rx() + '*', '2*' + rx() + '*') + rx()
            f = self.pick(rx(), n(), self.formula(1), ''.join(self.pick('', '-') + term() + self.pick(' + ', ' - ') for _ in range(r.randrange(3))) + term())
            return self.pick('', '', 'obj: ', f'{n()}: ') + self.pick('maximize ', 'minimize ') + f
        gene = lambda: self.pick('g1', 'g2', 'g3', 'g4', 'g1', 'g2', n())
        if k < 8: return 'geneProduct ' + ', '.join(gene() for _ in range(r.randrange(1, 4)))
        if k < 10:
            f = lambda d=2: self.pick(gene(), gene(), f'({f(d - 1)} && {f(d - 1)})', f'{f(d - 1)} || {f(d - 1)}', f'{f(d - 1)} && {f(d - 1)}', f'or({f(d - 1)}, {f(d - 1)}, {gene()})', f'({f(d - 1)} || {f(d - 1)})') if d else gene()
            return f'{rx()}.{self.pick("geneProductAssociation", "gpa")} = {f()}'
        if k == 10: return f'{n()}.charge = {end()}'
        if k == 11: return f'{n()}.{self.pick("formula", "chemicalFormula")} is "{self.pick("H2O", "C6H12O6", "Fe", "h", "X2y", "C(3)", "R", "", "CHO3", "A.b")}"'
        return self.pick(f'{gene()} is "gene {r.randrange(4)}"', f'{gene()} = {n()}', f'{gene()}.associatedSpecies = {n()}', f'{gene()} part "urn:x"')

    def model(self):
        r = self.r
        self.fbc = self.odds(FBC)
        out = []
        for i in range(self.pick(0, 0, 1, 2)):
            a = r.sample('a b c x'.split(), r.randrange(0, 4))
            out.append(f"function f{i}({', '.join(a)})\n  {self.formula(2, a or ['1'])}{self.pick('', ';')}\nend\n")
            self.funcs[f'f{i}'] = len(a)
        lines = [f'J{i}: {self.side()} -> {self.side()};' for i in range(2)] if self.fbc else []
        lines += [self.statement() for _ in range(r.randrange(1, self.pick(4, 8, 14)))]
        body = ''.join('  ' + l + self.pick(';', ';\n', '\n', ';\n') for l in lines)
        if self.odds(.3): return ''.join(out) + body
        return ''.join(out) + f"model {self.pick('', '*')}m{self.pick('', '()', '(' + self.name() + ')')}\n{body}\nend\n" + self.pick('', 'm is "The model"\n', 'm publication "urn:x"\n')


mutate.mutate = lambda rng, text: Gen(rng).model()
if __name__ == '__main__':
    mutate.main(__file__)
