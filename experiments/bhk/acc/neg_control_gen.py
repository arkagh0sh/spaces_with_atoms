"""Negative control for check_gen.py: the embedding test must reject a map
that changes the bit of one image word at a split level."""
import random, importlib.util, sys
spec = importlib.util.spec_from_file_location("cg", "check_gen.py")
src = open("check_gen.py").read().replace("\nmain()\n", "\n")
ns = {}
exec(compile(src, "check_gen.py", "exec"), ns)
rng = random.Random(7)
rej = tot = 0
for _ in range(500):
    m = rng.randint(3, 7)
    t = [('r', frozenset(p for p in range(m) if rng.random() < .5)) for _ in range(3)]
    Lam, e = ns['build_e'](t, m)
    if not Lam:
        continue
    keys = [k for k in e if k[0] == 'r']
    k = rng.choice(keys)
    lev = rng.choice(Lam)
    c, w = e[k]
    e2 = dict(e); e2[k] = (c, w ^ {lev})
    tot += 1
    rej += not ns['is_embedding'](e2)
print(f"modified maps: {tot}, rejected: {rej}")
