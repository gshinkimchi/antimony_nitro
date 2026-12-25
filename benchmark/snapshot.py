"""Record everything one libantimony build outputs over a corpus, for diffing two builds.
usage: snapshot.py LIB OUT_DIR [--big] ; then: compare.py OUT_A OUT_B"""
import ctypes, pathlib, subprocess, sys, tempfile
ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = ROOT/"src"
STR = "getLastError getWarnings getSBMLInfoMessages getSBMLWarnings getSBMLString getCompSBMLString getAntimonyString".split()
def one(libpath, path, order):
    lib = ctypes.CDLL(libpath); C = ctypes.c_char_p
    for f in STR: getattr(lib, f).restype = C
    lib.setWriteSBMLTimestamp(False)
    lib.addDirectory(C(str(pathlib.Path(path).parent).encode()))
    src = open(path, "rb").read()
    def dump(tag, r):
        out = [f"## {tag} ret={r}\n".encode()]
        for f in STR[:4]: out.append(f"# {f}\n".encode() + ((getattr(lib, f)(None) if f.startswith("getSBML") else getattr(lib, f)()) or b"NULL") + b"\n")
        if r >= 0:
            ex = STR[4:6] if order == "flat" else STR[5:3:-1]
            res = {f: getattr(lib, f)(None) or b"NULL" for f in ex}
            for f in STR[4:6]: out.append(f"# {f}\n".encode() + res[f] + b"\n")
            out.append(b"# ant\n" + (lib.getAntimonyString(None) or b"NULL") + b"\n")
            return b"".join(out), res["getSBMLString"], res["getCompSBMLString"]
        return b"".join(out), None, None
    f = lib.loadSBMLString if path.endswith(".xml") else lib.loadAntimonyString
    a, sb, comp = dump("load", f(C(src))); parts = [a]
    if comp and not path.endswith(".xml"):  # round trip
        lib.clearPreviousLoads(); parts.append(dump("reload", lib.loadSBMLString(C(comp)))[0])
    # The other functions: files, earlier loads, and what a model contains.
    N, I = ctypes.c_char_p, ctypes.c_int
    lib.getMainModuleName.restype = N; lib.getSymbolEquationsOfType.restype = lib.getSymbolNamesOfType.restype = ctypes.POINTER(N)
    lib.getNumSymbolsOfType.restype = lib.getNumModules.restype = ctypes.c_ulong
    lib.getNumReactions.restype = ctypes.c_ulong
    say = lambda *a: parts.append(" ".join(map(str, a)).encode())
    def contents(tag):
        m = lib.getMainModuleName(); say("##", tag, m, lib.getNumModules(), lib.getNumReactions(m))
        for t in range(20):
            n = lib.getNumSymbolsOfType(m, I(t))
            names, eqs = (f(m, I(t)) if n else None for f in (lib.getSymbolNamesOfType, lib.getSymbolEquationsOfType))
            say(t, n, *[(names[i], eqs[i]) for i in range(n)])
    load = lib.loadSBMLString if path.endswith(".xml") else lib.loadAntimonyString
    lib.clearPreviousLoads(); first = load(C(src)); say("## again", first)
    if first >= 0:
        contents("contents")
        second = lib.loadAntimonyString(C(b"model other(); S1 -> S2; k*S1; S1 = 3; k = 1; end")); say("## second", second)
        contents("second"); parts.append(lib.getSBMLString(None) or b"NULL")
        say("## revert", lib.revertTo(ctypes.c_long(first))); parts.append(lib.getAntimonyString(None) or b"NULL"); parts.append(lib.getSBMLString(None) or b"NULL")
        with tempfile.TemporaryDirectory() as d:
            for write, read, name in (("writeSBMLFile", "loadSBMLFile", "a.xml"), ("writeAntimonyFile", "loadAntimonyFile", "a.ant")):
                f = pathlib.Path(d)/name
                lib.clearPreviousLoads(); load(C(src))
                say("##", write, getattr(lib, write)(C(bytes(f)), None)); parts.append(f.read_bytes() if f.exists() else b"none")
                for g in (read, "loadFile"):
                    lib.clearPreviousLoads(); say("##", g, getattr(lib, g)(C(bytes(f))) >= 0, (lib.getLastError() or b"").replace(d.encode(), b"DIR"))
                    parts.append(lib.getSBMLString(None) or b"NULL"); parts.append(lib.getAntimonyString(None) or b"NULL")
    sys.stdout.buffer.write(b"\n".join(parts))
if __name__ == "__main__":
    if sys.argv[1] == "--one": one(*sys.argv[2:]); sys.exit()
    from concurrent.futures import ThreadPoolExecutor
    lib, out = sys.argv[1], pathlib.Path(sys.argv[2]); out.mkdir(parents=True, exist_ok=True)
    files = sorted(p for p in (SRC/"test/test-data").rglob("*") if p.suffix in (".txt", ".xml", ".ant"))
    if "--big" in sys.argv: files += sorted((SRC/"test/runtime_evaluation").rglob("*.xml"))
    def run(job):
        p, order = job
        r = subprocess.run([sys.executable, __file__, "--one", lib, str(p), order], capture_output=True, timeout=900)
        rel = p.relative_to(ROOT)
        (out/(str(rel).replace("/", "_")+"."+order)).write_bytes(r.stdout + f"\nexit={r.returncode}\n".encode())
        return r.returncode
    with ThreadPoolExecutor(3) as ex: rc = list(ex.map(run, [(p, o) for p in files for o in ("flat", "comp")]))
    print(len(rc), "runs,", sum(c != 0 for c in rc), "non-zero exits")
