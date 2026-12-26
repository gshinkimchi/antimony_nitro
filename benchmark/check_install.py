import antimony, glob, sys, time, os
print(antimony.__file__, antimony.LIBANTIMONY_VERSION_STRING if hasattr(antimony,'LIBANTIMONY_VERSION_STRING') else antimony.__version__ if hasattr(antimony,'__version__') else '')
assert antimony.loadAntimonyString('model m; S1 -> S2; k1*S1; S1 = 10; k1 = 0.1; end') > 0
s = antimony.getSBMLString('m'); assert '<sbml' in s
assert antimony.loadSBMLString(s) > 0; print(antimony.getAntimonyString('m'))
# One that needs the C++ code:  a submodel.
assert antimony.loadAntimonyString('model a; S1 -> S2; k*S1; k = 1; S1 = 2; end\nmodel b; A: a(); end') > 0, antimony.getLastError()
assert 'comp:submodel' in antimony.getCompSBMLString('b'); assert antimony.getSBMLString('b')
assert antimony.loadAntimonyString('model x; S1 -> ; end end') < 0; print('error text:', antimony.getLastError().strip()[:90])
