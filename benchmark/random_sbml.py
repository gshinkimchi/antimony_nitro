"""Random small SBML models with what real ones have less often: events without ids, reserved names, creators,
modulo written out, units, groups.  Most are valid.

python random_sbml.py SEED COUNT DIR
MODELS=DIR python mutate_sbml.py OUTDIR 0 SEED     # what the reference makes of them"""
import random,sys,os
seed,count,out=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3]; os.makedirs(out,exist_ok=True); r=random.Random(seed)
p=lambda x: r.random()<x
NS={(2,1):'2',(2,2):'2/version2',(2,3):'2/version3',(2,4):'2/version4',(2,5):'2/version5',(3,1):'3/version1/core',(3,2):'3/version2/core'}
ODD='event lumen gamma normal time avogadro species model at in has is min max length volume substance area extent time_unit hertz mole second metre liter meter seconds moles molecules pi delay import function end unit compartment reaction exponentialE inf nan e E0 _E0 _E1 _E2 o rateOf litre item'.split()
ODD2=[x for x in ODD if x not in 'mole second metre liter meter litre item _E0 _E1'.split()]
KINDS='mole litre second metre item gram kilogram dimensionless volt hertz lumen siemens avogadro'.split()
M='<math xmlns="http://www.w3.org/1998/Math/MathML">%s</math>'
def esc(s): return s.replace('&','&amp;').replace('<','&lt;').replace('"','&quot;')
def info(meta,qual=.5):
    s=''
    if p(.35): s+='<notes><p xmlns="http://www.w3.org/1999/xhtml">%s</p></notes>'%r.choice(['hello','a <b>b</b> c',''])
    if p(.45):
        k=r.randrange(10)
        if k==0 and p(.2): s+='<annotation></annotation>'
        elif k==1: s+='<annotation><x:y xmlns:x="urn:u">t</x:y></annotation>'
        else:
            d=''
            if k<8:
                for _ in range(r.choice([0,1,1,2,3])):
                    q=r.choice(['bqbiol:is','bqbiol:occursIn','bqbiol:isRelatedTo','bqbiol:hasPart','bqmodel:is','bqmodel:isDerivedFrom','bqmodel:hasPart','bqmodel:isVersionOf','bqmodel:unknown','bqbiol:foo','bqbiol:hasTaxon','bqmodel:isDescribedBy'])
                    d+='<%s><rdf:Bag>%s</rdf:Bag></%s>'%(q,''.join('<rdf:li rdf:resource="urn:x%d"/>'%r.randrange(9) for _ in range(r.choice([1,1,1,1,2,2,3,3,0] if p(.2) else [1,2]))),q)
            about=meta if p(.985) else 'nope'
            s+='<annotation><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#" xmlns:bqbiol="http://biomodels.net/biology-qualifiers/" xmlns:bqmodel="http://biomodels.net/model-qualifiers/">%s</rdf:RDF></annotation>'%('' if k==9 else '<rdf:Description rdf:about="#%s">%s</rdf:Description>'%(about,d))
    return s
def history():
    if p(.7): return ''
    name=lambda: r.choice(['Ann','Bo ',' Cy','','D "E" F','a\\b','x\ny','Zo&amp;','Émile','  ','Kim','Lee','Doe','Roe','Poe'])
    def cr():
        n=[x for x in ['<vCard:Family>%s</vCard:Family>'%name(),'<vCard:Given>%s</vCard:Given>'%name()] if p(.95)]
        if p(.4): n.reverse()
        f=['<vCard:N rdf:parseType="Resource">%s</vCard:N>'%''.join(n)]
        if p(.7): f.append('<vCard:EMAIL>%s</vCard:EMAIL>'%name())
        if p(.7): f.append('<vCard:ORG rdf:parseType="Resource"><vCard:Orgname>%s</vCard:Orgname></vCard:ORG>'%name())
        if p(.35): r.shuffle(f)
        if p(.02): f.append(f[0])
        return '<rdf:li rdf:parseType="Resource">%s</rdf:li>'%''.join(f)
    d='<dcterms:%s rdf:parseType="Resource"><dcterms:W3CDTF>2015-12-10T13:40:40Z</dcterms:W3CDTF></dcterms:%s>'
    return '<annotation><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:vCard="http://www.w3.org/2001/vcard-rdf/3.0#" xmlns:bqbiol="http://biomodels.net/biology-qualifiers/" xmlns:bqmodel="http://biomodels.net/model-qualifiers/"><rdf:Description rdf:about="#mm"><dc:creator%s><rdf:Bag>%s</rdf:Bag></dc:creator>%s%s</rdf:Description></rdf:RDF></annotation>'%(r.choice(['',' rdf:parseType="Resource"']),''.join(cr() for _ in range(r.choice([1,1,2,3]))),d%('created','created') if p(.985) else '',d%('modified','modified') if p(.985) else '')
def doc():
    l,v=r.choice(list(NS)); bad=p(.12); l3=l==3; ids=[]; used=set(); mc=[0]
    def new(stem,odd=.18):
        for _ in range(20):
            i=r.choice(ODD if p(.1) else ODD2) if p(odd) else stem+str(len(used))
            if i not in used or p(.004): used.add(i); return i
        used.add(stem+str(len(used))); return stem+str(len(used)+100)
    def common(notes=True):
        mc[0]+=1; m='a%d'%mc[0]; a=''
        hm=p(.7)
        if hm: a+=' metaid="%s"'%m
        if p(.15) and (l,v)>=(2,3): a+=' sboTerm="SBO:%07d"'%r.choice([1,2,290,252,9,20,185,64])
        return a,(info(m) if notes and hm and p(.35) else '')
    def el(t,attrs,inner='',noinfo=False):
        a,i=common(not noinfo); return '<%s%s%s>%s%s</%s>'%(t,attrs,a,i,inner,t)
    cn=lambda x:'<cn type="integer">%s</cn>'%x if '.' not in x and p(.5) else '<cn>%s</cn>'%x
    def ap(o,*a): return '<apply><%s/>%s</apply>'%(o,''.join(a))
    def cst():
        k=r.randrange(5)
        if k==0: return '<cn type="e-notation">%s<sep/>%s</cn>'%(r.choice(['1','2.5','-3','2','10',' 1 ','4'] if p(.97) else ['0','1.0']),r.choice(['0','00','05','-05','3','-3','-0','-15',' 7 ','10']))
        return cn(r.choice(['1','2','0','3.5','-1','120']))
    def mod(e,d):
        x,y=e(d+2),r.choice([cst(),'<ci>%s</ci>'%r.choice(names) if names else cst(),e(d+3)]); X=lambda: x if not bad or p(.98) else e(d+2); Y=lambda: y if not bad or p(.98) else e(d+2); z=lambda: '<cn type="integer">0</cn>' if not bad else r.choice(['<cn type="integer">0</cn>','<cn>0</cn>','<cn>1</cn>'])
        xr='xor' if not bad or p(.9) else 'or'
        return '<piecewise><piece>%s%s</piece><otherwise>%s</otherwise></piecewise>'%(ap('minus',X(),ap('times',Y(),ap('ceiling' if not bad or p(.9) else 'floor',ap('divide',X(),Y())))),ap(xr,ap('lt',X(),z()),ap('lt',Y(),z())),ap('minus',X(),ap('times',Y(),ap('floor',ap('divide',X(),Y())))))
    names=[]
    def E(loc=()):
        def e(d=0):
            k=r.random()
            if d>3 or k<.3: return '<ci>%s</ci>'%r.choice(list(loc)+names) if (names or loc) and p(.8) else cst()
            if k<.36: return '<csymbol encoding="text" definitionURL="http://www.sbml.org/sbml/symbols/time">t</csymbol>'
            if k<.52: return mod(e,d)
            if k<.6 and (l,v)==(3,2): return ap(r.choice(['max','min']),*[e(d+1) for _ in range(r.choice([2,2,2,3]))])
            if k<.65: return '<piecewise><piece>%s%s</piece><otherwise>%s</otherwise></piecewise>'%(e(d+1),B(e,d+1),e(d+1))
            if k<.72: return ap('minus',e(d+1))
            o=r.choice(['plus','times','minus','divide','power','plus','times']); return ap(o,e(d+1),e(d+1))
        return e
    def B(e,d=0):
        k=r.random()
        if k<.75 or d>3: return ap(r.choice(['lt','gt','leq','geq','eq','neq']),e(d+1),e(d+1))
        if k<.85: return ap('not',B(e,d+1))
        return ap(r.choice(['and','or','xor']),B(e,d+1),B(e,d+1))
    def math(loc=(),b=False):
        e=E(loc); return M%(B(e) if b else e())
    H=lambda: ' xmlns="http://www.w3.org/1998/Math/MathML"'
    uids=[]; units=''
    if p(.7):
        for _ in range(r.choice([1,2,3,4])):
            i=r.choice(['molecules','mM','nMs','uM_s','per_nMs','seconds','minutes','minute','picosiemens','ss','abs','time','volume','substance','length','area','x_per_ys','hours','liters','mins','mole_per_litres','dimensionlesss','u%d'%len(uids)])
            if i in uids and p(.97): continue
            uids.append(i); us=''
            for _ in range(r.choice([1,1,2])):
                k=r.choice(KINDS);
                if i=='volume': k=r.choice(['litre','litre','metre'])
                if i=='substance': k=r.choice(['mole','item'])
                if i=='time': k='second'
                if i in('length','area'): k='metre'
                ex={'metre':3 if i=='volume' else 2 if i=='area' else 1}.get(k,r.choice([1,1,1,-1,2]))
                us+=el('unit',' kind="%s" exponent="%s" scale="%s" multiplier="%s"'%(k,ex,r.choice([0,-3,0]),r.choice(['1','60','1e3'])))
                if i in('volume','substance','time','length','area'): break
            units+=el('unitDefinition',' id="%s"%s'%(i,' name="n"' if p(.3) else ''),'<listOfUnits>%s</listOfUnits>'%us)
    U=lambda: r.choice(uids+KINDS[:5]) if uids and p(.7) else r.choice(KINDS[:5])
    comps=[]; C=''
    for _ in range(r.choice([1,1,2])):
        i=new('c'); comps.append(i); d=r.choice([3,3,3,2,1]); a=' id="%s" size="%s" constant="true" spatialDimensions="%d"'%(i,r.choice('123'),d)
        if p(.35): a+=' units="%s"'%(r.choice({3:['litre','dimensionless'],2:['dimensionless']+['area']*(not l3),1:['metre','length' if not l3 else 'metre','dimensionless']}[d]) if p(.95) else U())
        C+=el('compartment',a)
    sp=[]; T=''
    for _ in range(r.choice([1,2,3])):
        i=new('s'); sp.append(i); a=' id="%s" compartment="%s" %s="%s" hasOnlySubstanceUnits="%s" boundaryCondition="%s" constant="false"'%(i,r.choice(comps),r.choice(['initialAmount','initialConcentration']),r.choice(['1','2.5','0']),r.choice(['true','false','false']),r.choice(['true','false','false']))
        if p(.3): a+=' substanceUnits="%s"'%r.choice(['mole','item','dimensionless'])
        T+=el('species',a)
    pa=[]; P=''
    for _ in range(r.choice([2,3,4])):
        i=new('k'); pa.append(i); a=' id="%s" value="%s" constant="false"'%(i,r.choice(['1','0.5','1e-3']))
        if p(.4): a+=' units="%s"'%U()
        if p(.2): a+=' name="%s"'%r.choice(['a b','x'])
        P+=el('parameter',a)
    names+=comps+sp+pa; free=pa[:]; r.shuffle(free); I=R=''
    if (l,v)>=(2,2) and p(.4): I=el('initialAssignment',' symbol="%s"'%r.choice(pa),math())
    names0=names[:]
    if p(.5) and free:
        x=free.pop(); names.remove(x); R+=el(r.choice(['assignmentRule','rateRule']),' variable="%s"'%x,math()); names.append(x)
    X=''; rx=[]
    for _ in range(r.choice([0,1,1,2])):
        i=new('J'); rx.append(i); ref=lambda: el('speciesReference',' species="%s" stoichiometry="%s"%s'%(r.choice(sp),r.choice('112'),' constant="true"' if l3 else ''))
        a=' id="%s" reversible="%s"'%(i,r.choice(['true','false']))
        if (l3 and v==1) or p(.3): a+=' fast="%s"'%r.choice(['true','false','false'])
        loc=[]; L=''
        for _ in range(r.choice([0,1,2])):
            q=r.choice(ODD) if p(.4) else 'q%d'%len(loc)
            if q in loc: continue
            loc.append(q); L+=el('localParameter' if l3 else 'parameter',' id="%s" value="2"%s'%(q,' units="%s"'%U() if p(.3) else ''))
        n='LocalParameters' if l3 else 'Parameters'
        lp='<listOf%s>%s</listOf%s>'%(n,L,n) if L else ''
        old=names[:]; names[:]=pa+comps+(loc*3)
        K=el('kineticLaw','',math(loc)+lp); names[:]=old
        X+=el('reaction',a,('<listOfReactants>%s</listOfReactants>'%ref() if p(.9) else '')+'<listOfProducts>%s</listOfProducts>'%ref()+(K if p(.85) else ''))
    V=''
    for _ in range(r.choice([0,1,1,2,3])):
        a=' id="%s"'%new('ev',.35) if p(.4) else ''
        if p(.4): a+=' name="%s"'%r.choice(['a b','ev1','1x','E','é','_E0','at','a-b','dose','dose','x.y','%'])
        if l3 or (l,v)>=(2,4): a+=' useValuesFromTriggerTime="%s"'%r.choice(['true','false'])
        V+=el('event',a,el('trigger',' initialValue="%s" persistent="%s"'%(r.choice(['true','false']),r.choice(['true','false'])) if l3 else '',math(b=True))+(el('delay','',math()) if p(.4) else '')+(el('priority','',math()) if l3 and p(.3) else '')+'<listOfEventAssignments>%s</listOfEventAssignments>'%el('eventAssignment',' variable="%s"'%(r.choice(free) if free else 'k0'),math()))
    g=''; gn=''
    if l3 and p(.3):
        gn=' xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1" groups:required="false"'
        mem=lambda: '<groups:member groups:idRef="%s"%s/>'%(r.choice(names+rx) if p(.96) else r.choice(['zz','g0','u0']),r.choice(['',' groups:name="n"',' groups:name=""' if p(.1) else '']))
        g='<groups:listOfGroups>%s</groups:listOfGroups>'%''.join('<groups:group groups:id="g%d" groups:kind="%s"%s>%s</groups:group>'%(i,r.choice(['partonomy','classification','collection']),' groups:name="%s"'%r.choice(['x','x','x','']) if p(.5) else '','<groups:listOfMembers>%s</groups:listOfMembers>'%''.join(mem() for _ in range(r.choice([1,2,2,3]))) if p(.8) else '') for i in range(r.choice([1,2])))
    lst=lambda n,x: '<listOf%s>%s</listOf%s>'%(n,x,n) if x else ''
    return '<?xml version="1.0" encoding="UTF-8"?>\n<sbml xmlns="http://www.sbml.org/sbml/level%s" level="%d" version="%d"%s><model id="m" metaid="mm">%s%s%s%s%s%s%s%s%s%s</model></sbml>\n'%(NS[l,v],l,v,gn,history(),lst('UnitDefinitions',units),lst('Compartments',C),lst('Species',T),lst('Parameters',P),lst('InitialAssignments',I),lst('Rules',R),lst('Reactions',X),lst('Events',V),g)
for i in range(count): open(f'{out}/{i:06}.xml','w').write(doc())
