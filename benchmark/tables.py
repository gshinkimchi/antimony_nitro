"""Every name, number type, unit and SBO term everywhere it can stand, about 63,000 tiny models: hashes of
what a build returns for them, to compare with 'diff':

    PYTHONPATH=PKG python tables.py > OUT
"""
import antimony as A,hashlib

# SBO terms
T='''<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"><model id="m"%s><listOfFunctionDefinitions><functionDefinition id="f"%s><math xmlns="http://www.w3.org/1998/Math/MathML"><lambda><bvar><ci>x</ci></bvar><ci>x</ci></lambda></math></functionDefinition></listOfFunctionDefinitions><listOfCompartments><compartment id="c" size="1" spatialDimensions="3" constant="true"%s/></listOfCompartments><listOfSpecies><species id="A" compartment="c" initialConcentration="1" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"%s/><species id="B" compartment="c" initialConcentration="1" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies><listOfParameters><parameter id="k" value="1" constant="true"%s/></listOfParameters><listOfReactions><reaction id="r" reversible="false" fast="false"%s><listOfReactants><speciesReference species="A" stoichiometry="1" constant="true"%s/></listOfReactants><listOfModifiers><modifierSpeciesReference species="B"%s/></listOfModifiers><kineticLaw%s><math xmlns="http://www.w3.org/1998/Math/MathML"><apply><times/><ci>k</ci><ci>A</ci><ci>B</ci></apply></math></kineticLaw></reaction></listOfReactions></model></sbml>'''
n=T.count('%s')
for sbo in range(0,1100):
    for at in range(n):
        A.clearPreviousLoads(); r=A.loadSBMLString(T%tuple(f' sboTerm="SBO:{sbo:07d}"' if i==at else '' for i in range(n)))
        t=A.getAntimonyString(None) if r>=0 else A.getLastError()
        print(sbo,at,r>=0,hashlib.md5(t.encode()).hexdigest())

# Names, numbers and units in formulas
H=lambda s:hashlib.md5((s or 'NULL').encode()).hexdigest()[:12]
def X(tag,s):
    A.clearPreviousLoads(); r=A.loadSBMLString(s); print('X',tag,r>=0,H(A.getAntimonyString(None) if r>=0 else A.getLastError()))
def T(tag,s):
    A.clearPreviousLoads(); r=A.loadAntimonyString(s); print('A',repr(tag),r>=0,*((H(A.getSBMLString(None)),H(A.getAntimonyString(None))) if r>=0 else (H(A.getLastError()),)))
M='xmlns="http://www.w3.org/1998/Math/MathML"'
def doc(lv,math,where=0,extra=''):
    l,v=lv; ns=f'http://www.sbml.org/sbml/level{l}/version{v}'+('/core' if l==3 else '') 
    if lv==(2,1): ns='http://www.sbml.org/sbml/level2'
    p=''.join(f'<parameter id="{i}" value="{n}" constant="{"false" if i=="y" else "true"}"/>' for n,i in enumerate('abxy',1))
    body={0:f'<listOfRules><assignmentRule variable="y"><math {M}>{math}</math></assignmentRule></listOfRules>',1:f'<listOfInitialAssignments><initialAssignment symbol="x"><math {M}>{math}</math></initialAssignment></listOfInitialAssignments>'}[where]
    f=f'<listOfFunctionDefinitions><functionDefinition id="f"><math {M}><lambda><bvar><ci>p</ci></bvar><bvar><ci>q</ci></bvar><apply><plus/><ci>p</ci><ci>q</ci></apply></lambda></math></functionDefinition></listOfFunctionDefinitions>'
    return f'<?xml version="1.0" encoding="UTF-8"?>\n<sbml xmlns="{ns}" level="{l}" version="{v}"><model id="m">{f}{extra}<listOfParameters>{p}</listOfParameters>{body}</model></sbml>'
ops='plus minus times divide power root abs exp ln log floor ceiling factorial sin cos tan sec csc cot sinh cosh tanh sech csch coth arcsin arccos arctan arcsec arccsc arccot arcsinh arccosh arctanh arcsech arccsch arccoth and or xor not implies eq neq gt lt geq leq max min quotient rem piecewise lambda ci cn true false pi exponentiale notanumber infinity mean median'.split()
args=['<ci>a</ci>','<ci>b</ci>','<cn>2</cn>','<true/>','<cn type="integer">-3</cn>','<cn type="rational">1<sep/>2</cn>','<apply><gt/><ci>a</ci><ci>b</ci></apply>','<apply><minus/><ci>a</ci></apply>','<cn type="e-notation">1<sep/>-2</cn>']
for lv in ((2,1),(2,4),(3,1),(3,2)):
    for o in ops:
        X((lv,o,'bare'),doc(lv,f'<{o}/>'))
        for n in range(5):
            for w in ((0,) if n else (0,1)): X((lv,o,n,w),doc(lv,f'<apply><{o}/>{"".join(args[:n])}</apply>',w))
        for a in args: X((lv,o,a),doc(lv,f'<apply><{o}/>{a}</apply>')); X((lv,o,a,2),doc(lv,f'<apply><{o}/>{a}{args[0]}</apply>')); X((lv,o,2,a),doc(lv,f'<apply><{o}/>{args[0]}{a}</apply>'))
        for q in ('<degree>','<logbase>','<bvar>'): 
            for a in args: X((lv,o,q,a),doc(lv,f'<apply><{o}/>{q}{a}{q.replace("<","</")}<ci>b</ci></apply>'))
        for p in ops[:50]: X((lv,o,'in',p),doc(lv,f'<apply><{o}/><apply><{p}/><ci>a</ci><ci>b</ci></apply><ci>x</ci></apply>')); X((lv,o,'in2',p),doc(lv,f'<apply><{o}/><ci>x</ci><apply><{p}/><ci>a</ci><ci>b</ci></apply></apply>'))
    for ur in 'time delay avogadro rateOf nonsense distrib/normal'.split():
        for txt in ('time','a','','foo'):
            c=f'<csymbol encoding="text" definitionURL="http://www.sbml.org/sbml/symbols/{ur}">{txt}</csymbol>'
            X((lv,ur,txt),doc(lv,c)); X((lv,ur,txt,1),doc(lv,f'<apply>{c}<ci>a</ci></apply>')); X((lv,ur,txt,2),doc(lv,f'<apply>{c}<ci>a</ci><ci>b</ci></apply>'))
    for t in ('integer','real','e-notation','rational','double','complex-cartesian',''):
        for v in ('1','-1','0','-0','1.5','1e5','1<sep/>2','-1<sep/>2','1<sep/>0','0<sep/>3','1.5<sep/>300','1<sep/>-400','99999999999','2147483648','-2147483649','INF','NaN','.5','5.','+3','',' 7 '):
            X((lv,'cn',t,v),doc(lv,f'<cn type="{t}">{v}</cn>')); X((lv,'cnu',t,v),doc(lv,f'<cn type="{t}" sbml:units="mole" xmlns:sbml="http://www.sbml.org/sbml/level{lv[0]}/version{lv[1]}{"/core" if lv[0]==3 else ""}">{v}</cn>'))
units='ampere avogadro becquerel candela Celsius coulomb dimensionless farad gram gray henry hertz item joule katal kelvin kilogram liter litre lumen lux meter metre mole newton ohm pascal radian second siemens sievert steradian tesla volt watt weber nonsense substance volume area length time'.split()
for lv in ((2,1),(2,4),(3,1),(3,2)):
    for u in units:
        for e in ('1','-1','2','0.5'):
            for s in ('0','-3'):
                for m in ('1','60','0.1'): X((lv,'unit',u,e,s,m),doc(lv,'<ci>a</ci>',0,f'<listOfUnitDefinitions><unitDefinition id="u1"><listOfUnits><unit kind="{u}" exponent="{e}" scale="{s}" multiplier="{m}"/></listOfUnits></unitDefinition></listOfUnitDefinitions>'))
fn='abs acos arccos acosh arccosh acot arccot acoth arccoth acsc arccsc acsch arccsch asec arcsec asech arcsech asin arcsin asinh arcsinh atan arctan atanh arctanh ceil ceiling cos cosh cot coth csc csch delay exp factorial floor ln log log10 log2 max min piecewise pow power quotient rateOf rate rem root sec sech sin sinh sqr sqrt tan tanh and or not xor implies eq neq gt lt geq leq plus minus times divide normal uniform poisson exponential gamma binomial bernoulli cauchy chisquare laplace lognormal rayleigh truncatedNormal truncatedPoisson time avogadro pi exponentiale e true false infinity inf INF nan NaN notanumber select mod hill MM frac modulo asymptote sign fact random'.split()
kw='model module end function at after priority t0 persistent fromTrigger gene DNA operator species compartment const var formula reaction event unit in is has import ext delete assert maximize minimize substanceOnly notes identity identical description created publication version property isPropertyOf taxon hypernym instance encoder encodement homolog part parthood creator modified biologicalProcess model_source conversionFactor chargeOf extentConversionFactor timeConversionFactor interaction constraint SBO sboTerm SBML mean stdev default_compartment'.split()
av=['','a','a,b','a,b,c','2','a>b','a>b,b','a>b,b,x','b,a>b,x','-a','1/2','a,b,x,2','true','time','k1*a,2']
for f in fn+kw:
    for a in av:
        T((f,a),f'a=1;b=2;x=3; y:={f}({a}); A->B; a*A;'); T((f,a,'init'),f'a=1;b=2;x=3; y={f}({a}); A->B; a*A;')
    for t in (f'y:={f}; {f}2=1',f'{f}=3; A->B; {f}*A',f'species {f}; {f}->B; k*{f}; k=1',f'{f}: A->B; k*A; k=1;',f'compartment {f}=1; species A in {f}; A->B; k*A; k=1',f'function {f}(x) x+1 end; y:={f}(2)',f'function g({f}) {f}+1 end; y:=g(2)',f'model {f}() A->B; k*A; k=1; end',f'unit {f}=mole; k=1 {f}',f'E: at {f}>1: x=2; x=1; {f}=0',f'at E1: x>1, {f}=1: x=2',f'k = 3 {f}',f'A {f} "x"; A=1',f'{f} is "nm"; {f}=2'): T((f,t),t)

# Units of elements, with a function in the model
U='ampere avogadro becquerel candela Celsius coulomb dimensionless farad gram gray henry hertz item joule katal kelvin kilogram liter litre lumen lux meter metre mole newton ohm pascal radian second siemens sievert steradian tesla volt watt weber substance volume area length time nonsense false u1 u2 u3 u4 u5 u6 u7'.split()
D={'u1':[('litre',1)],'u2':[('metre',3)],'u3':[('metre',2)],'u4':[('mole',1),('litre',-1)],'u5':[('dimensionless',1)],'u6':[('mole',1),('second',1),('second',-1)],'u7':[('gram',2)]}
uds=''.join(f'<unitDefinition id="{k}"><listOfUnits>'+''.join(f'<unit kind="{a}" exponent="{b}"%s/>' for a,b in v)+'</listOfUnits></unitDefinition>' for k,v in D.items())
def doc(l,v,comp='',sp='',pa='',lo='',dim=3,over=''):
    ns='http://www.sbml.org/sbml/level2' if (l,v)==(2,1) else f'http://www.sbml.org/sbml/level{l}/version{v}'+('/core' if l==3 else '')
    q=lambda n,x:f' {n}="{x}"' if x else ''; t=l==3
    ud=uds.replace('%s',' scale="0" multiplier="1"')+(f'<unitDefinition id="{over}"><listOfUnits><unit kind="item" exponent="1" scale="0" multiplier="1"/></listOfUnits></unitDefinition>' if over else '')
    c3=' constant="true"' if t else ''; s3=' hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"' if t else ''
    pl=('localParameter','listOfLocalParameters') if t else ('parameter','listOfParameters')
    size='' if dim==0 else ' size="1"'
    return f'''<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="{ns}" level="{l}" version="{v}"><model id="m"><listOfFunctionDefinitions><functionDefinition id="f"><math {M}><lambda><bvar><ci>x</ci></bvar><bvar><ci>y</ci></bvar><apply><times/><ci>x</ci><ci>y</ci></apply></lambda></math></functionDefinition></listOfFunctionDefinitions><listOfUnitDefinitions>{ud}</listOfUnitDefinitions><listOfCompartments><compartment id="c"{size} spatialDimensions="{dim}"{q("units",comp)}{c3}/></listOfCompartments><listOfSpecies><species id="S" compartment="c" {"initialAmount" if dim==0 else "initialConcentration"}="1"{q("substanceUnits",sp)}{s3}/></listOfSpecies><listOfParameters><parameter id="k" value="1"{q("units",pa)}{c3}/></listOfParameters><listOfReactions><reaction id="r" reversible="false"{" fast=" + chr(34)+"false"+chr(34) if (l,v)==(3,1) else ""}><listOfReactants><speciesReference species="S"{" stoichiometry=" +chr(34)+"1"+chr(34)+c3 if t else ""}/></listOfReactants><kineticLaw><math {M}><apply><ci>f</ci><ci>j</ci><ci>S</ci></apply></math><{pl[1]}><{pl[0]} id="j" value="2"{q("units",lo)}/></{pl[1]}></kineticLaw></reaction></listOfReactions></model></sbml>'''
def go(tag,s):
    A.clearPreviousLoads(); r=A.loadSBMLString(s); print(tag,r>=0,*((H(A.getAntimonyString(None)),H(A.getSBMLString(None))) if r>=0 else (H(A.getLastError()),)))
for l,v in ((2,1),(2,2),(2,3),(2,4),(2,5),(3,1),(3,2)):
    for d in (0,1,2,3): go((l,v,d),doc(l,v,dim=d))
    for u in U:
        for d in (0,1,2,3): go((l,v,'comp',d,u),doc(l,v,comp=u,dim=d))
        for w in ('sp','pa','lo'): go((l,v,w,u),doc(l,v,**{w:u}))
    for o in ('substance','volume','area','length','time'):
        for w in ('comp','sp','pa'): go((l,v,'over',o,w),doc(l,v,over=o,**{w:o}))

# Namespaces in annotations
D=' xmlns:j="http://j.org/ns"'
for (l,v) in ((2,1),(2,3),(2,4),(2,5),(3,1),(3,2)):
    ns='http://www.sbml.org/sbml/level2' if (l,v)==(2,1) else f'http://www.sbml.org/sbml/level{l}/version{v}'+('/core' if l==3 else '')
    t=l==3; cst=' constant="true"' if t else ''
    for at in ('model','list','comp','param','rxn','ref','law'):
      for n in range(0,33):
        w=[D if n>>i&1 else '' for i in range(5)]
        for elem in ('<j:x j:a="1"/>','<j:x xmlns:k="http://k.org"/>','<x xmlns="http://x.org"/>','<j:x xmlns:j="http://other.org"/>','<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"/><j:x/>','<x/>'):
          if n==32:
              if elem!='<j:x j:a="1"/>': continue
              elem='<j:x'+D+'/>'
          an=f'<annotation{w[0]}>{elem}</annotation>'; g=lambda p:an if at==p else ''
          s=f'''<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="{ns}"{w[1]} level="{l}" version="{v}"><model id="m"{w[2]}>{g('model')}<listOfCompartments{w[3]}>{g('list')}<compartment id="c" size="1"{' spatialDimensions="3"' if t else ''}{cst}{w[4]}>{g('comp')}</compartment></listOfCompartments><listOfSpecies{w[3]}><species id="S" compartment="c" initialAmount="1"{' hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"' if t else ''}/></listOfSpecies><listOfParameters{w[3]}><parameter id="k" value="1"{cst}{w[4]}>{g('param')}</parameter></listOfParameters><listOfReactions{w[3]}><reaction id="r" reversible="false"{' fast="false"' if (l,v)==(3,1) else ''}{w[4]}>{g('rxn')}<listOfReactants><speciesReference species="S"{' stoichiometry="1"'+cst if t else ''}{w[4]}>{g('ref')}</speciesReference></listOfReactants><kineticLaw{w[4]}>{g('law')}<math xmlns="http://www.w3.org/1998/Math/MathML"><ci>k</ci></math></kineticLaw></reaction></listOfReactions></model></sbml>'''
          A.clearPreviousLoads(); r=A.loadSBMLString(s); print(l,v,at,f'{n:06b}',elem.replace(' ','_'),r>=0,hashlib.md5((A.getAntimonyString(None) if r>=0 else A.getLastError()).encode()).hexdigest()[:10])
