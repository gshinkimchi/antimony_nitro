"""Compare two snapshot.py directories. The only difference tolerated is a repeated libSBML
warning (the original reports each one twice, plus a 'line numbers unreliable' note)."""
import pathlib, re, sys
a, b = map(pathlib.Path, sys.argv[1:3])
def norm(t):
    def dedupe(m):
        msgs = [x.strip() for x in re.split(r"\n(?=\S)", m[2])]
        return m[1] + "\n".join(sorted({x for x in msgs if x and x != "NULL" and "line number" not in x.lower()})) + "\n"
    return re.sub(r"(# getSBML(?:Warnings|InfoMessages)\n)(.*?)(?=^# |^## |^exit=|\Z)", dedupe, t, flags=re.S | re.M)
exact = tolerated = 0; bad = []
names = {p.name for p in a.iterdir()} | {p.name for p in b.iterdir()}
for n in sorted(names):
    x, y = ((d/n).read_text(errors="replace") if (d/n).exists() else "" for d in (a, b))
    if x == y: exact += 1
    elif norm(x) == norm(y): tolerated += 1
    else: bad.append(n)
print(f"{len(names)} outputs: {exact} identical, {tolerated} identical except repeated warnings, {len(bad)} different"); print(*bad[:40], sep="\n")
sys.exit(bool(bad))
