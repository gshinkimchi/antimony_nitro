"""Hashes of everything a build returns for many models, one line per model, to compare with 'diff':

    PYTHONPATH=PKG python everything.py OUT a|x < LIST

LIST has one file per line: Antimony text (a) or SBML (x).  Every model gets the functions in another order,
because what one returns may depend on what was called before.  Models that crash the library are 'dead'.
Left out are the line numbers in errors, and 'getInteractionDividers', which returns the address of its result."""
import sys,os,subprocess
out,kind=sys.argv[1:3]; fs=[f.strip() for f in sys.stdin]; open(out+'.files','w').write('\n'.join(fs)); open(out,'w').close()
W='''import sys,antimony as A,signal,hashlib,re
out,kind,a=sys.argv[1],sys.argv[2],int(sys.argv[3]); fs=open(out+'.files').read().split('\\n'); o=open(out,'a')
def G(_):
    o=[]
    def q(f,*a):
        try: v=getattr(A,f)(*a)
        except Exception as e: v=type(e).__name__
        o.append((f,a,v)); return v if isinstance(v,(int,tuple,list)) else 0
    m=A.getMainModuleName(); q('getModuleNames'); o.append(m)
    n=lambda f,*a:min(q(f,*a) or 0,4)
    for r in range(A.getNumSymbolsOfType.__code__.co_argcount*0+16):
        for f in ('getNumSymbolsOfType','getSymbolNamesOfType','getSymbolEquationsOfType','getSymbolAssignmentRulesOfType','getSymbolCompartmentsOfType','getSymbolDisplayNamesOfType','getSymbolInitialAssignmentsOfType','getSymbolRateRulesOfType'): q(f,m,r)
    for y in (A.getSymbolNamesOfType(m,0) or ())[:12]:
        for f in ('getCompartmentForSymbol','getSymbolHasValue','getSymbolSubstanceOnly','getTypeOfEquationForSymbol','getTypeOfSymbol'): q(f,m,y)
    for f in ('getAllReplacementSymbolPairs','getInteracteeNames','getInteractorNames','getProductNames','getProductStoichiometries','getReactantNames','getReactantStoichiometries','getReactionNames','getReactionRates','getSymbolNamesInInterfaceOf','getEventNames','getNumReplacedSymbolNames','getNumInteractions'): q(f,m)
    for e in range(n('getNumEvents',m)):
        for f in ('getDelayForEvent','getEventHasDelay','getEventHasPriority','getFromTriggerForEvent','getPersistenceForEvent','getPriorityForEvent','getTriggerForEvent','getNthEventName','getNumAssignmentsForEvent'): q(f,m,e)
        for k in range(n('getNumAssignmentsForEvent',m,e)): q('getNthAssignmentEquationForEvent',m,e,k); q('getNthAssignmentVariableForEvent',m,e,k)
    for k in range(n('getNumUserFunctions')): q('getNthUserFunctionName',k); q('getNthUserFunctionArguments',k); q('getNthUserFunctionBody',k)
    return repr(o)
W3=lambda _:'|'.join(f'{x or ""}' for x in (A.getWarnings(),A.getSBMLWarnings(None),A.getSBMLInfoMessages(None)))
H=lambda s:hashlib.md5((s or 'NULL').encode()).hexdigest()[:12]
for i in range(a,len(fs)):
    print(i,file=open(out+'.at','w')); A.clearPreviousLoads(); signal.alarm(4)
    try: s=open(fs[i],'rb').read().decode()
    except UnicodeDecodeError: o.write(f'{i} skip\\n'); continue
    if '\\0' in s: o.write(f'{i} skip\\n'); continue
    r=(A.loadAntimonyString if kind=='a' else A.loadSBMLString)(s)
    if r<0: o.write(f'{i} err e{H(re.sub(r'line [0-9]+','',A.getLastError()))}\\n'); continue
    fn={'p':A.getSBMLString,'c':A.getCompSBMLString,'a':A.getAntimonyString,'w':W3,'g':G}
    o.write(f'{i} ok '+' '.join(k+H(fn[k](None)) for k in ('pcawg','cpagw','apcgw','gwapc','wpgca')[i%5])+'\\n'); o.flush()
'''
a=0
while a<len(fs):
    r=subprocess.run([sys.executable,'-c',W,out,kind,str(a)],stderr=subprocess.DEVNULL)
    if r.returncode==0: break
    if r.returncode>0: sys.exit('worker error at '+open(out+'.at').read())
    a=int(open(out+'.at').read()); done={l.split()[0] for l in open(out)}
    if str(a) not in done: open(out,'a').write(f'{a} dead\n')
    a+=1
