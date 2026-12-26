"""Every word in the source code of Antimony (and libSBML), also with something before or after it, as the name of
everything that can have one.

python names.py DIR SEED .ant|.xml [LIBSBML_SOURCE]
MODELS=DIR python mutate.py OUTDIR 0 SEED     # or mutate_sbml.py: what the reference makes of them"""
import sys,os,re,glob,random
o,seed,sb=sys.argv[1],int(sys.argv[2]),sys.argv[3]=='.xml'; os.makedirs(o,exist_ok=True); n=0; r=random.Random(seed)
src=os.path.dirname(os.path.abspath(__file__))+'/../src/'; fs=[f for x in ('*.cpp','*.h','*.ypp') for f in glob.glob(src+x)]
if len(sys.argv)>4: fs+=[f for x in ('math/*.cpp','UnitKind.cpp','SyntaxChecker.cpp','packages/*/extension/*AST*.cpp') for f in glob.glob(sys.argv[4]+'/src/sbml/'+x)]
L=set('ampere avogadro becquerel candela celsius coulomb dimensionless farad gram gray henry hertz item joule katal kelvin kilogram liter litre lumen lux meter metre mole newton ohm pascal radian second siemens sievert steradian tesla volt watt weber substance volume area length time extent'.split())
for f in fs:
    for x in re.findall(r'"((?:[^"\\\n]|\\.)*)"',open(f,errors='replace').read()):
        x=x.strip(' -.:#')
        if re.fullmatch('[A-Za-z_][A-Za-z0-9_]{0,40}',x): L.add(x)
W=[]
for w in sorted(L): W+=[w,r.choice([w+'_x','x_'+w,'x'+w,w+'x','x_'+w+'_x']),r.choice(['_'+w,w+'_',w+'2',w+'s',w.upper(),w.capitalize(),w.lower(),'_'+w+'_',w+'_1'])]
M='<math xmlns="http://www.w3.org/1998/Math/MathML">%s</math>'
def w(b):
    global n; open(f'{o}/{n:06d}.'+('xml' if sb else 'ant'),'w').write(b); n+=1
if not sb:
    for x in W:
        for b in (f'{x} = 3',f'{x} = 3; y := {x}*2',f'{x} = 3; y := 2*{x}',f'{x} = 3; y := {x}',f'{x} = 3; y := -{x}',f'{x} = 3; y := 2-{x} ',f'{x} = 3; y := {x}^2 + sin({x})',f'{x}: S1 -> S2; k*S1; S1=1; k=1',f'{x}: S1 -> S2; k*S1; S1=1; k=1; y := {x}+1',f'{x} -> S2; k*{x}; {x}=1; k=1',f'function {x}(a) a+1 end; y := {x}(2)',f'function f({x}) {x}+1 end; y := f(2)',f'function f({x}) {x} + 1 end; y := f(2)',f'compartment {x}; {x} = 1; species S in {x}; S = 1; y := S*{x}',f'unit {x} = 5 item; k = 1 {x}',f'unit {x} = 5 item; y := 3 {x} + 2 {x}',f'model {x}() a = 1; end',f"{x}' = {x} + 1; {x} = 1",f'{x} = 1; at ({x} > 2): {x} = {x} + 1',f'{x}: at (k > 2): k = 1; k = 1',f'a = 1; {x} := a; b := {x} > 2 && {x} < 3',f'{x} = 1; y := {x} && not {x}',f'{x} = 1; y = {x} * 2; z = 2 / {x}',f'{x}->S; {x}',f'k has {x}; k = 1',f'{x} is "a"; {x} = 1',f'unit u = {x}',f'unit u = 3 {x}/{x}',f'unit {x} = second',f'k = 1; k has {x}',f'k = 1 {x}',f'y := 3 {x}',f'y := {x}(2)',f'y := {x}(1,2)',f'a = 1; y = {x}(a) + {x}()',f'E1: at (time > 2): {x} = 3',f'S1 -> S2; {x} S1; S1 = 1',f'{x} S1 -> 2 S2; 1; {x} = 2',f'J: S1 -> S2; {x}*S1; S1 = 1; {x} := J',f'model *{x}(k) k = 1; {x}2 = k; end',f'unit {x} = 5 item; k = 1; k has {x}'): w(b+'\n')
else:
    for (l,v),ns in {(2,4):'2/version4',(3,1):'3/version1/core',(3,2):'3/version2/core'}.items():
        c=' constant="true"' if l==3 else ''; c0=' constant="false"'; sp=' hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"' if l==3 else ''; rx=' fast="false"' if (l,v)==(3,1) else ''; lp=('listOfLocalParameters','localParameter') if l==3 else ('listOfParameters','parameter')
        for x in W:
            P=lambda *i:'<listOfParameters>'+''.join(f'<parameter id="{j}" value="1"{c0}/>' for j in i)+'</listOfParameters>'
            R=lambda m,t='y':f'<listOfRules><assignmentRule variable="{t}">{M%m}</assignmentRule></listOfRules>'
            A=lambda op,*a:f'<apply><{op}/>'+''.join(a)+'</apply>'; ci=lambda z:f'<ci>{z}</ci>'; k='<cn>2</cn>'
            ev=' useValuesFromTriggerTime="true"' if l==3 else ''; tr=' initialValue="true" persistent="true"' if l==3 else ''
            CS=lambda s:f'<listOfCompartments><compartment id="c" size="1" spatialDimensions="3"{c}/></listOfCompartments><listOfSpecies><species id="{s}" compartment="c" initialConcentration="1"{sp}/></listOfSpecies>'
            RX=lambda s,i,m:f'<listOfReactions><reaction id="J" reversible="false"{rx}><listOfReactants><speciesReference{i} species="{s}" stoichiometry="1"{c}/></listOfReactants><kineticLaw>{M%m}</kineticLaw></reaction></listOfReactions>'
            for b in (P(x),P(x,'y')+R(ci(x)),P(x,'y')+R(A('times',ci(x),k)),P(x,'y')+R(A('times',k,ci(x))),P(x,'y')+R(A('minus',ci(x))),P(x,'y')+R(A('minus',k,ci(x))),P(x,'y')+R(A('sin',ci(x))),P(x,'y')+R(A('plus',A('power',ci(x),k),ci(x))),
              f'<listOfUnitDefinitions><unitDefinition id="u"><listOfUnits><unit kind="{x}" exponent="1" scale="0" multiplier="1"/></listOfUnits></unitDefinition></listOfUnitDefinitions>',f'<listOfParameters><parameter id="p" value="1" units="{x}"{c}/></listOfParameters>',f'<listOfFunctionDefinitions><functionDefinition id="{x}">{M%"<lambda><bvar><ci>a</ci></bvar><ci>a</ci></lambda>"}</functionDefinition></listOfFunctionDefinitions>'+P('y')+R(f'<apply><ci>{x}</ci>{k}</apply>'),
              f'<listOfFunctionDefinitions><functionDefinition id="f">{M%f"<lambda><bvar><ci>{x}</ci></bvar><apply><plus/><ci>{x}</ci><cn>1</cn></apply></lambda>"}</functionDefinition></listOfFunctionDefinitions>'+P('y')+R(f'<apply><ci>f</ci>{k}</apply>'),
              CS(x),CS(x)+P('y')+R(A('times',ci(x),k)),CS(x)+RX(x,'',A('times',ci(x),k)),CS('S')+RX('S',f' id="{x}"',ci('S')),
              CS('S')+P('k')+f'<listOfEvents><event id="{x}"{ev}><trigger{tr}>{M%A("gt",ci("k"),k)}</trigger><listOfEventAssignments><eventAssignment variable="k">{M%k}</eventAssignment></listOfEventAssignments></event></listOfEvents>',
              P(x)+f'<listOfEvents><event id="E"{ev}><trigger{tr}>{M%A("gt",ci(x),k)}</trigger><listOfEventAssignments><eventAssignment variable="{x}">{M%k}</eventAssignment></listOfEventAssignments></event></listOfEvents>',
              (x,P('k')),(x,P(x)),
              f'<listOfUnitDefinitions><unitDefinition id="{x}"><listOfUnits><unit kind="item" exponent="1" scale="0" multiplier="5"/></listOfUnits></unitDefinition></listOfUnitDefinitions>'+P('y'),
              f'<listOfCompartments><compartment id="{x}" size="1" spatialDimensions="3"{c}/></listOfCompartments><listOfSpecies><species id="S" compartment="{x}" initialConcentration="1"{sp}/></listOfSpecies>',
              f'<listOfCompartments><compartment id="c" size="1" spatialDimensions="3"{c}/></listOfCompartments><listOfSpecies><species id="S" compartment="c" initialConcentration="1"{sp}/></listOfSpecies><listOfReactions><reaction id="{x}" reversible="false"{rx}><listOfReactants><speciesReference species="S" stoichiometry="1"{c}/></listOfReactants><kineticLaw>{M%ci("S")}</kineticLaw></reaction></listOfReactions>',
              f'<listOfCompartments><compartment id="c" size="1" spatialDimensions="3"{c}/></listOfCompartments><listOfSpecies><species id="S" compartment="c" initialConcentration="1"{sp}/></listOfSpecies><listOfReactions><reaction id="J" reversible="false"{rx}><listOfReactants><speciesReference species="S" stoichiometry="1"{c}/></listOfReactants><kineticLaw>{M%A("times",ci("S"),ci(x),k)}<{lp[0]}><{lp[1]} id="{x}" value="2"/></{lp[0]}></kineticLaw></reaction></listOfReactions>'):
                i,b=b if type(b)==tuple else ('m',b)
                w(f'<?xml version="1.0" encoding="UTF-8"?>\n<sbml xmlns="http://www.sbml.org/sbml/level{ns}" level="{l}" version="{v}"><model id="{i}">{b}</model></sbml>')
print(n)
