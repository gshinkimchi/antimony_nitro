"""Strings must arrive and come back whole, also when nothing else holds them.

Run it where 'import antimony' finds the package."""
import gc
import antimony as a

for n in range(200):
    size = 1 + 40 * n
    text = lambda: "model m%d\n%s\nend\n" % (n, "\n".join("S%d is \"\u00e9 \u6f22 %d\"" % (i, i * n) for i in range(size)))
    # The argument is a temporary: only the binding can keep it alive.
    assert a.loadAntimonyString(text()) >= 0, a.getLastError()
    assert a.getMainModuleName() == "m%d" % n
    sbml = a.getSBMLString("".join(["m", str(n)]))
    assert sbml.count("\u00e9 \u6f22") == size
    gc.collect(0)
    a.clearPreviousLoads()
    assert a.loadSBMLString(sbml + " ") >= 0, a.getLastError()
    assert a.getAntimonyString(None).count("\u00e9 \u6f22") == size
    a.clearPreviousLoads()
assert a.loadAntimonyString(b"x = 1") >= 0
assert a.loadAntimonyString("x = (") == -1 and "syntax error" in a.getLastError()
assert a.getSBMLString("no such module") is None
try:
    a.loadAntimonyString("\ud800")
    assert False
except UnicodeEncodeError:
    pass
print("ok")
