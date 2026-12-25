"""Every single change to a few SBML files that together use much of SBML, 470,000 for
the models of this repository:
elements moved, renamed, unwrapped, dropped or repeated, namespaces moved, dropped or added, text and comments
put everywhere, and every attribute dropped, added or given any of 40 values.  Writes a random MAX of them and
prints their names, to compare what two builds return for them:

    python every_change.py OUTDIR SEED MAX > LIST
    PYTHONPATH=PKG python everything.py OUT x < LIST
"""
import re,os,sys,random
import mutate
out=sys.argv[1]+'/'; os.makedirs(out,exist_ok=True); R=random.Random(int(sys.argv[2])); N=int(sys.argv[3])
TOK=re.compile(r'<!--.*?-->|<\?.*?\?>|<(/?)([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*(?:"[^"]*"|\'[^\']*\'))*)\s*(/?)>',re.S)
def tree(d):
    st=[]; els=[]
    for m in TOK.finditer(d):
        if not m[2]: continue
        if m[1]: e=st.pop(); assert e['n']==m[2]; e['b']=m.end(); e['ce']=m.start()
        else:
            e=dict(n=m[2],a=m.start(),h=m.end(),empty=bool(m[4]),kids=[],par=st[-1] if st else None,ns=[(x.start()+m.start(3),x.end()+m.start(3),x[0]) for x in re.finditer(r'\s+xmlns[\w:]*\s*=\s*"[^"]*"',m[3])]); els.append(e)
            if st: st[-1]['kids'].append(e)
            if m[4]: e['b']=e['ce']=m.end()
            else: st.append(e)
    return els
fs=[]
for f in mutate.files('.xml'):
    try: d=open(f,encoding='utf-8').read()
    except UnicodeDecodeError: continue
    if len(d)<60000: fs.append(d)
R.shuffle(fs); have=set(); docs=[]
for d in sorted(fs,key=len):
    v=re.search(r'<sbml[^>]*>',d); v=v and [re.search(rf'\s{x}="(\d)"',v[0]) for x in ('level','version')]
    if not v or not all(v): continue
    v=(v[0][1],v[1][1]); pairs=set(re.findall(r'<([\w:]+)',d)); new={(v,x) for x in pairs}-have
    if len(new)>1 and R.random()<.7:
        try: docs.append((d,tree(d))); have|=new
        except (AssertionError,IndexError,KeyError): pass
names=sorted({e['n'] for _,t in docs for e in t})
NS=[' xmlns:q="http://q.org"',' xmlns="http://q.org"',' xmlns=""',' xmlns="http://www.w3.org/1999/xhtml"',' xmlns="http://www.w3.org/1998/Math/MathML"',' xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"',' xmlns:q="http://www.sbml.org/sbml/level3/version1/core"',' xmlns:q="http://www.sbml.org/sbml/level2/version4"',' xmlns:sbml="http://www.sbml.org/sbml/level2"',' xmlns:html="http://www.w3.org/1999/xhtml"']
INS=['text','&amp;','<!-- c -->','<!---->','<?pi x?>','<![CDATA[x]]>',' ','\n\t','<notes><p xmlns="http://www.w3.org/1999/xhtml">n</p></notes>','<notes xmlns="http://www.w3.org/1999/xhtml">n</notes>','<annotation><x xmlns="http://x.org"/></annotation>','<annotation/>','<notes/>','<unknown/>','<q:u xmlns:q="http://q.org"/>','<message/>']
todo=[]
def add(d,*edits): todo.append((d,edits))
for d,t in docs:
    sb=t[0]['a']+5
    for e in t:
        tag=e['a']+1+len(e['n'])
        for x in NS: add(d,(tag,tag,x))
        for a,b,x in e['ns']:
            add(d,(a,b,''))
            if e['par']: q=e['par']; p=q['a']+1+len(q['n']); add(d,(p,p,x),(a,b,'')); add(d,(p,p,x)); add(d,(sb,sb,x),(a,b,'')); add(d,(sb,sb,x))
            for k in e['kids'][:2]: p=k['a']+1+len(k['n']); add(d,(a,b,''),(p,p,x)); add(d,(p,p,x))
        for x in INS:
            add(d,(e['a'],e['a'],x)); add(d,(e['b'],e['b'],x))
            if not e['empty']: add(d,(e['h'],e['h'],x)); add(d,(e['ce'],e['ce'],x))
        if not e['par']: continue
        s=d[e['a']:e['b']]; ks=e['par']['kids']; i=ks.index(e)
        for j in {0,i+1,len(ks)-1}:
            if j<len(ks) and j!=i: k=ks[j]; add(d,(k['a'],k['b'],s),(e['a'],e['b'],d[k['a']:k['b']]))
        for q in (e['par']['par'],t[1],(ks[i-1] if i else None)):
            if q and not q['empty'] and q is not e and not(e['a']<=q['a']<e['b']): add(d,(q['ce'],q['ce'],s),(e['a'],e['b'],''))
        for x in R.sample(names,8)+[e['n']+'x',e['n'].capitalize(),e['n'].lower(),'sbml:'+e['n']]:
            ed=[(e['a']+1,tag,x)]
            if not e['empty']: ed.append((e['b']-1-len(e['n']),e['b']-1,x)) if d[e['b']-1-len(e['n']):e['b']-1]==e['n'] else None
            add(d,*ed)
        if e['empty']: add(d,(e['b']-2,e['b'],'></'+e['n']+'>'))
        elif not d[e['h']:e['ce']].strip(): add(d,(e['h']-1,e['b'],'/>'))
        if not e['empty'] and e['kids']: add(d,(e['a'],e['b'],d[e['h']:e['ce']])); add(d,(e['h'],e['ce'],''))

# Attributes and texts
ATT=re.compile(r' ([\w:]+)="([^"<]*)"')
V=['','0','1','-1','2','1.5','1e-6','1E3','.5','5.','+1','INF','-INF','NaN','nan','true','false','True','time','a b',' x','x ','1 ','_x','x','species','&lt;','é','dimensionless','mole','item','gram','second','metre','litre','avogadro','celsius','substance','volume','area','length','extent','-0','00','1e400','SBO:0000000','SBO:0000290','sin','at']
A={}
for d in fs:
    for m in ATT.finditer(d): A.setdefault(m[1],set()).add(m[2])
for d,_ in docs:
    ms=list(ATT.finditer(d)); ids=sorted({m[2] for m in ms if m[1]=='id'})
    for m in ms:
        add(d,(m.start(),m.end(),''))
        for v in V+ids: add(d,(m.start(1),m.end(),f'{m[1]}="{v}"'))
    for m in re.finditer(r'<[a-zA-Z][\w:]*[^>]*',d):
        at=m.start()+len(re.match(r'<[\w:]*',m[0])[0])
        for x in A:
            if f' {x}="' not in m[0]: add(d,(at,at,f' {x}="{R.choice(sorted(A[x]))}"'))
    for m in re.finditer(r'>([^<>]*[^\s<>][^<>]*)<',d):
        for v in V+ids: add(d,(m.start(1),m.end(1),v)); add(d,(m.start(1),m.end(1),' '+v+' '))
print(len(docs),'files,',len(todo),'changes',file=sys.stderr)
if len(todo)>N: todo=R.sample(todo,N)
for i,(d,ed) in enumerate(todo):
    for a,b,x in sorted(ed,reverse=True): d=d[:a]+x+d[b:]
    p=f'{out}{i}.xml'; open(p,'w').write(d); print(p)
