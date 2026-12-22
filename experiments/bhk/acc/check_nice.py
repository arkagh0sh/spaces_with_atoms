"""Check 3 (Section 5 of the report: the nice order of T^d).

Positions 0..N-1 with their natural order play the role of (Q,<).
An enumeration q = (q_0, q_1, ...) of the positions is fixed; S_n = {q_0,...,q_{n-1}}.
Stage of a tuple t: 1 + max{i : q_i is a letter of an entry of t} (0 if none).
Order inside a stage: key(t) = (colour pattern,
                                red columns read from the bottom,
                                blue columns read from the top).
(A) every standard embedding T_S -> T_S' preserves the order key on T_S^d;
(B) for stage-n tuples t and stage-n' tuples t':
      [exists standard e: T_{S_n} -> T_{S_n'} with v(q_{n-1}) = q_{n'-1} and e(t) = t']
    iff
      [same colour pattern, and enc(t) embeds in enc(t') as a scattered subword with
       equal letters (column, split flag, marker) that hits every flagged position of t'].
The right side is tested in the form used in the proof: the flagged letters match
one to one, and the unflagged blocks between them are Higman-comparable.
"""
import random
import sys
import time
from itertools import product
from tstruct import standard_embeddings, words, split

N = 5
seed = int(sys.argv[1]) if len(sys.argv) > 1 else 1
rng = random.Random(seed)
q = list(range(N))
rng.shuffle(q)


def S(n):
    return set(q[:n])


def stage(t):
    L = 0
    for c, m in t:
        L |= m
    st = 0
    for i in range(N):
        if L >> q[i] & 1:
            st = i + 1
    return st


def col(t, p, cols):
    return tuple(t[i][1] >> p & 1 for i in cols)


def key(t):
    pat = tuple(c for c, m in t)
    R = [i for i, (c, m) in enumerate(t) if c == 'r']
    B = [i for i, (c, m) in enumerate(t) if c == 'b']
    red = tuple(col(t, p, R) for p in range(N))
    blue = tuple(col(t, p, B) for p in reversed(range(N)))
    return (pat, red, blue)


def splits(t):
    out = set()
    for i in range(len(t)):
        for j in range(i + 1, len(t)):
            if t[i][0] == t[j][0] and t[i][1] != t[j][1]:
                out.add(split(t[i][0], t[i][1], t[j][1]))
    return out


def enc(t, n):
    Sn = sorted(S(n))
    Lam = splits(t)
    mark = q[n - 1]
    return [(tuple(e[1] >> p & 1 for e in t), p in Lam, p == mark) for p in Sn]


def higman(s, t):
    it = iter(t)
    return all(any(a == b for b in it) for a in s)


def criterion(t, n, t2, n2):
    if tuple(c for c, m in t) != tuple(c for c, m in t2):
        return False
    a, b = enc(t, n), enc(t2, n2)
    fa = [i for i, l in enumerate(a) if l[1]]
    fb = [i for i, l in enumerate(b) if l[1]]
    if len(fa) != len(fb):
        return False
    if any(a[i] != b[j] for i, j in zip(fa, fb)):
        return False
    ca = [-1] + fa + [len(a)]
    cb = [-1] + fb + [len(b)]
    for r in range(len(ca) - 1):
        if not higman(a[ca[r] + 1:ca[r + 1]], b[cb[r] + 1:cb[r + 1]]):
            return False
    return True


def tuples_of_stage(n, pat):
    W = words(S(n))
    out = []
    for ms in product(W, repeat=len(pat)):
        t = tuple(zip(pat, ms))
        if stage(t) == n:
            out.append(t)
    return out


def all_tuples(Sset, pat):
    W = words(Sset)
    return [tuple(zip(pat, ms)) for ms in product(W, repeat=len(pat))]


ok_all = True
t0 = time.time()
pats = [('r', 'r'), ('r', 'b'), ('b', 'r'), ('b', 'b'), ('r', 'r', 'b'), ('b', 'r', 'b'), ('r', 'r', 'r')]
# (A)
nA = 0
for (n, n2) in [(2, 3), (2, 4), (3, 4)]:
    for v, e in standard_embeddings(sorted(S(n)), sorted(S(n2))):
        for pat in pats[:4]:
            T = all_tuples(S(n), pat)
            imgs = [tuple(e[x] for x in t) for t in T]
            for i in range(len(T)):
                for j in range(len(T)):
                    if i != j:
                        nA += 1
                        if (key(T[i]) < key(T[j])) != (key(imgs[i]) < key(imgs[j])):
                            ok_all = False
print(f"(A) order preserved by standard embeddings: {ok_all} ({nA} comparisons, {time.time()-t0:.1f}s)")
# (B)
t0 = time.time()
okB = True
nB = 0
npos = 0
for (n, n2) in [(1, 2), (1, 3), (2, 3), (2, 4), (3, 4), (3, 5)]:
    marker = lambda v, n=n, n2=n2: v[q[n - 1]] == q[n2 - 1]
    E = [e for v, e in standard_embeddings(sorted(S(n)), sorted(S(n2)), vfilter=marker)]
    for pat in pats:
        if len(pat) == 3 and n2 >= 5:
            continue
        T1 = tuples_of_stage(n, pat)
        T2 = tuples_of_stage(n2, pat)
        for t in T1:
            reach = set(tuple(e[x] for x in t) for e in E)
            for t2 in T2:
                lhs = t2 in reach
                rhs = criterion(t, n, t2, n2)
                nB += 1
                npos += lhs
                if lhs != rhs:
                    okB = False
print(f"(B) quasi-order == block-Higman criterion: {okB} ({nB} pairs, {npos} related, {time.time()-t0:.1f}s)")
print("enumeration q =", q)
print("ALL OK" if (ok_all and okB) else "FAILURE")
