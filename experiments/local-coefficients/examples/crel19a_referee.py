#!/usr/bin/env python3
"""Referee program for proof/19a-branching-main-step.md.  Python 3, no packages.
Written from the statements of the report, not from crel19a_check.py.

  python3 crel19a_referee.py model SEED N        Lemma 1.1: extension of finite isomorphisms, in the model
  python3 crel19a_referee.py cube SEED N         Lemmas 3.3 to 3.5, Prop. 3.6 (1): all small D, then N random D
  python3 crel19a_referee.py control SEED N      the same with a wrong order of the new nodes in (F3), and with short families
  python3 crel19a_referee.py span SEED N         Lemma 4.1 and the identity (4.1) for a basis of B(I) on a random Y
  python3 crel19a_referee.py span2 SEED N        the same for codes with 2 to 4 generators and many copies in Y
  python3 crel19a_referee.py relations           Theorem 6.3 at d = 2 for k = 2, 3, 4 and for infinite branching
  python3 crel19a_referee.py example             the examples at d = 3 and the special corner of the check file

Everything happens in the model.  A place is a dyadic rational.  A leaf is a map from the places to the values that
differs from e at finitely many places.  k >= 2: values 1..k, e(a/2^r) = 1 + (r mod k).  k = 0: values in Q, e = 0
(infinitely many branches).  An element of T is one of
    ('L', items)           the leaf with the exceptional pairs `items` = ((place, value), ...)
    ('N', q, items)        the leaves that agree with `items` before q
    ('B', q, items, v)     the same, with the value v at q.
"""
import sys, random, itertools
from fractions import Fraction as Fr
from collections import Counter, defaultdict
from functools import lru_cache

INF = 10**9

def e(k, q):
    if k == 0: return 0
    r, d = 0, q.denominator
    while d > 1: d //= 2; r += 1
    return 1 + r % k

def place(y): return INF if y[0] == 'L' else y[1]
def items(y): return y[1] if y[0] == 'L' else y[2]
def cut(it, q): return tuple(p for p in it if p[0] < q)
@lru_cache(1 << 20)
def value(k, y, q):
    """the value at q of the leaves in y; it must be constant on y"""
    if y[0] == 'B' and q == y[1]: return y[3]
    assert q < place(y)
    for p, v in items(y):
        if p == q: return v
    return e(k, q)
@lru_cache(1 << 20)
def below(k, y, z):
    """y is a proper subset of z"""
    if z[0] == 'L' or y == z: return False
    q = z[1]
    if z[0] == 'N':
        if not (place(y) > q or (y[0] == 'B' and y[1] == q)): return False
        return cut(items(y), q) == z[2]
    return place(y) > q and cut(items(y), q) == z[2] and value(k, y, q) == z[3]
def node_of(b): return ('N', b[1], b[2])
def branch(k, n, y): return ('B', n[1], n[2], value(k, y, n[1]))
@lru_cache(1 << 20)
def meet(k, y, z):
    cand = {p for p, _ in items(y)} | {p for p, _ in items(z)}
    for t in (y, z):
        if t[0] == 'B': cand.add(t[1])
    for q in sorted(cand):
        ok = all(q < place(t) or (t[0] == 'B' and t[1] == q) for t in (y, z))
        assert ok, 'comparable'
        if value(k, y, q) != value(k, z, q): return ('N', q, cut(items(y), q))
    raise AssertionError('comparable')

def closure(k, S):
    """directly from (c1) to (c4)"""
    S = set(S)
    while True:
        new = set()
        for y in S:
            if y[0] == 'B': new.add(node_of(y))
            if y[0] == 'N' and k: new |= {('B', y[1], y[2], i) for i in range(1, k + 1)}
        for y in S:
            for z in S:
                if y == z: continue
                if below(k, y, z):
                    if z[0] == 'N': new.add(branch(k, z, y))
                elif not below(k, z, y): new.add(meet(k, y, z))
        if new <= S: return frozenset(S)
        S |= new
def is_closed(k, S): return closure(k, S) == frozenset(S)

def iso(k, f):
    """f : D -> T (dict).  Is f injective with closed image, and does it preserve all relations of T?"""
    D = list(f)
    if len(set(f.values())) < len(D): return False
    for y in D:
        if f[y][0] != y[0]: return False
        if k and y[0] == 'B' and f[y][3] != y[3]: return False
        for z in D:
            if y == z: continue
            if below(k, y, z) != below(k, f[y], f[z]): return False
            if y[0] == 'B' and z[0] == 'N' and (node_of(y) == z) != (node_of(f[y]) == f[z]): return False
            if y[0] == z[0] == 'B' and node_of(y) == node_of(z):
                if node_of(f[y]) != node_of(f[z]) or (y[3] < z[3]) != (f[y][3] < f[z][3]): return False
    return is_closed(k, f.values())

def parent(k, y, D):
    """least element of D above y; None stands for the top symbol"""
    up = [z for z in D if below(k, y, z)]
    if not up: return None
    m = [z for z in up if all(z == w or below(k, z, w) for w in up)]
    return m[0]

def rand_place(lo, hi, ok):
    """a random dyadic number between lo and hi with ok(q)"""
    lo = Fr(lo) if lo is not None else None
    hi = Fr(hi) if hi != INF else None
    if lo is None and hi is None: lo, hi = Fr(-2), Fr(2)
    elif lo is None: lo = hi - 2
    elif hi is None: hi = lo + 2
    r = 1
    while True:
        for _ in range(4):
            a = int(lo * 2**r) + random.randint(-1, int((hi - lo) * 2**r) + 1)
            q = Fr(a, 2**r)
            if lo < q < hi and ok(q): return q
        r += 1

# ---- abstract shapes: 'L' or ('N', ((value, child or None), ...)) ------------------------------------------------
def realise(k, shape, it, lo):
    """a copy of the shape inside the set of leaves with the items `it` up to the place lo.  List in canonical order."""
    if shape == 'L':
        if random.random() < .5:
            q = rand_place(lo, INF, lambda q: True)
            vals = range(1, k + 1) if k else (-1, 1, 2)
            v = random.choice([v for v in vals if v != e(k, q)])
            it = it + ((q, v),)
        return [('L', it)]
    q = rand_place(lo, INF, lambda q: True)
    out = [('N', q, it)]
    for v, c in shape[1]:
        out.append(('B', q, it, v))
        if c is not None: out += realise(k, c, it + (((q, v),) if v != e(k, q) else ()), q)
    return out
def shape_of(k, X):
    """shape and canonical list of a closed set"""
    if not X: return None, []
    X = list(X)
    kids = defaultdict(list)
    for y in X: kids[parent(k, y, X)].append(y)
    def rec(y):
        if y[0] == 'L': return 'L', [y]
        bs = sorted(kids[y], key=lambda b: b[3])
        sh, li = [], [y]
        for i, b in enumerate(bs):
            assert b[0] == 'B' and node_of(b) == y
            c = kids[b]; assert len(c) <= 1
            li.append(b)
            if c:
                s, l = rec(c[0]); sh.append((b[3] if k else i, s)); li += l
            else: sh.append((b[3] if k else i, None))
        return ('N', tuple(sh)), li
    assert len(kids[None]) == 1
    return rec(kids[None][0])

def shapes(k, n, memo={}):
    """all shapes of size n.  k >= 2: size = leaves + nodes.  k = 0: size = leaves + nodes + branches"""
    if (k, n) in memo: return memo[k, n]
    out = ['L'] if n == 1 else []
    def comps(slots, total):          # k >= 2: each slot empty or a shape
        if slots == 0:
            if total == 0: yield ()
            return
        for a in range(total + 1):
            for c in ([None] if a == 0 else shapes(k, a)):
                for rest in comps(slots - 1, total - a): yield (c,) + rest
    def comps0(total):                # k = 0: a branch costs 1
        if total == 0: yield ()
        for a in range(1, total + 1):
            for c in ([None] if a == 1 else shapes(k, a - 1)):
                for rest in comps0(total - a): yield (c,) + rest
    if n >= 1:
        for cs in (comps(k, n - 1) if k else comps0(n - 1)):
            out.append(('N', tuple((i + 1 if k else i, c) for i, c in enumerate(cs))))
    memo[k, n] = out
    return out
def rand_shape(k, n):
    if n <= 1: return 'L' if random.random() < .5 else ('N', tuple((i + 1, None) for i in range(k)))
    n -= 1
    m = k if k else random.randint(1, 4)
    parts = [0] * m
    for _ in range(n): parts[random.randrange(m)] += 1
    if random.random() < .4: parts = [0] * m; parts[random.randrange(m)] = n
    return ('N', tuple((i + 1 if k else i, rand_shape(k, p) if p else None) for i, p in enumerate(parts)))

def closed_subsets(k, D):
    """all closed subsets of D: closures of the subsets, built one element at a time"""
    seen = {frozenset()}; todo = [frozenset()]
    while todo:
        X = todo.pop()
        for y in D:
            if y not in X:
                Z = closure(k, X | {y})
                if Z not in seen: seen.add(Z); todo.append(Z)
    return seen

# ---- Section 2 ----------------------------------------------------------------------------------------------------
def generators(k, X):
    """list of (kind, frozenset gamma, top)"""
    G = []
    for y in X:
        if y[0] == 'L': G.append(('leaf', frozenset([y]), y))
        if y[0] == 'N':
            bs = sorted((b for b in X if b[0] == 'B' and node_of(b) == y), key=lambda b: b[3])
            occ = [b for b in bs if any(below(k, z, b) for z in X)]
            emp = [b for b in bs if b not in occ]
            if len(occ) <= 1 and (k or not emp): G.append(('bound' if occ else 'free', frozenset([y] + bs), y))
            if not k:
                for b in emp: G.append(('single' if len(bs) == 1 else 'multiple', frozenset([b]), b))
    return G
def par_gen(k, X, g):
    kind, gam, top = g
    if kind in ('single', 'multiple'):
        before = [b for b in X if b[0] == 'B' and node_of(b) == node_of(top) and b[3] < top[3]]
        return max(before, key=lambda b: b[3]) if before else node_of(top)
    return parent(k, top, X)
def shift_ok(k, X, g, f):
    """Definition 3.1 for the generator g and the map f on it"""
    kind, gam, top = g; a = par_gen(k, X, g); t = f[top]
    inside = lambda n: a is None or below(k, n, a)
    if kind == 'leaf':
        if t[0] != 'L' or t == top: return False
        m = meet(k, top, t); u, v = value(k, top, m[1]), value(k, t, m[1])
        return inside(m) and ((u, v) == (1, 2) if k else u < v)
    if kind in ('single', 'multiple'):
        return t[0] == 'B' and node_of(t) == node_of(top) and t[3] < top[3] and (a[0] == 'N' or a[3] < t[3])
    if not (t[0] == 'N' and below(k, top, t) and inside(t)): return False
    occ = [b for b in gam if b[0] == 'B' and any(below(k, z, b) for z in X)]
    if k:
        s = occ[0][3] if occ else 1
        return value(k, top, t[1]) == s and all(f[b] == ('B', t[1], t[2], b[3]) for b in gam if b[0] == 'B')
    return not occ or f[occ[0]] == branch(k, t, top)
def cog(X, G, F):
    c = Counter()
    for r in range(len(G) + 1):
        for U in itertools.combinations(range(len(G)), r):
            m = {}
            for i in U: m.update(F[i])
            c[frozenset(m.get(y, y) for y in X)] += (-1)**r
    return {x: a for x, a in c.items() if a}

# ---- Section 3.2 --------------------------------------------------------------------------------------------------
def nodes_above(k, D, y, nums):
    """new nodes on the D-edge above y, from below to above.  y lies in the branch of the i-th one with number nums[i]"""
    b = parent(k, y, D); lo = None if b is None else b[1]; hi = place(y); out = []
    for s in nums:
        q = rand_place(lo, hi, lambda q: all(p != q for p, _ in items(y)) and (not k or e(k, q) == s))
        out.append(('N', q, cut(items(y), q))); hi = q
    return out
def branches_new(k, w, y, m, s):
    """m branches of the new node w such that y lies in the s-th one (1-based)"""
    v0 = value(k, y, w[1])
    if k: assert v0 == s and m == k; return [('B', w[1], w[2], i) for i in range(1, k + 1)]
    return [('B', w[1], w[2], v0 + i - s) for i in range(1, m + 1)]
def copy_into(k, E, d):
    """a copy of the closed set E inside the branch d, as a dict"""
    if not E: return {}
    sh, li = shape_of(k, E)
    it = d[2] + (((d[1], d[3]),) if d[3] != e(k, d[1]) else ())
    # the shape uses 0, 1, ... for the branches if k = 0; this preserves the order
    return dict(zip(li, realise(k, sh, it, d[1])))
def family(k, D, X, g, wrong=False, short=False):
    """(moved set, list of (sign, map)); index 0 is the identity, index 1 is the shift"""
    kind, gam, top = g
    if kind == 'leaf':
        w, = nodes_above(k, D, top, [1])
        d = branches_new(k, w, top, k or 2, 1)
        return {top}, [(1, {top: top}), (-1, {top: list(copy_into(k, [top], d[1]).values())[0]})]
    n = node_of(top) if top[0] == 'B' else top
    c = sorted((b for b in D if b[0] == 'B' and node_of(b) == n), key=lambda b: b[3])
    E = [[z for z in D if below(k, z, b)] for b in c]; m = len(c)
    ide = lambda S: {y: y for y in S}
    if kind == 'bound':
        occ, = [b for b in gam if b[0] == 'B' and any(below(k, z, b) for z in X)]
        s = c.index(occ)
        w, = nodes_above(k, D, n, [s + 1]); d = branches_new(k, w, n, m, s + 1)
        f = {n: w}; f.update(zip(c, d))
        for i in range(m):
            if i != s: f.update(copy_into(k, E[i], d[i]))
        return set(f), [(1, ide(f)), (-1, f)]
    if kind == 'multiple' or kind == 'single':
        s = c.index(top); b = top
        v = b[3] - 1 if s == 0 else (Fr(c[s - 1][3]) + b[3]) / 2
        b1 = ('B', n[1], n[2], v); Es = copy_into(k, E[s], b1)
        if kind == 'multiple':
            f = {b: b1}; f.update(Es); return set(f), [(1, ide(f)), (-1, f)]
        mov = {n} | set(c) | {z for S in E for z in S}
        w, = nodes_above(k, D, n, [s + 1]); d = branches_new(k, w, n, m, s + 1)
        f1 = ide(mov); f1[b] = b1; f1.update(Es)
        f2 = {n: w}; f2.update(zip(c, d)); f2.update(ide(E[s]))
        for i in range(m):
            if i != s: f2.update(copy_into(k, E[i], d[i]))
        f3 = dict(f2); f3.update(Es)
        fam = [(1, ide(mov)), (-1, f1), (-1, f2), (1, f3)]
        return mov, fam[:2] if short else fam
    # free
    mov = {n} | set(c) | {z for S in E for z in S}
    W = nodes_above(k, D, n, list(range(1, m + 1)) if m else [1])
    if wrong and m >= 2: W = nodes_above(k, D, n, list(range(2, m + 1)) + [1]); W = [W[-1]] + W[:-1]
    q = W[0]; f1 = {n: q}; fam = [(1, ide(mov))]
    Ec = []
    if m:
        d = branches_new(k, q, n, m, 1); f1.update(zip(c, d)); f1.update(ide(E[0]))
        Ec = [None] + [copy_into(k, E[i], d[i]) for i in range(1, m)]
        for i in range(1, m): f1.update(Ec[i])
    fam.append((-1, f1))
    for i in range(1, m):
        w = W[i]; d = branches_new(k, w, n, m, i + 1); f = {n: w}; f.update(zip(c, d))
        for l in range(m):
            if l != i: f.update(copy_into(k, E[l], d[l]))
        g0 = dict(f); g0.update(ide(E[i])); g1 = dict(f); g1.update(Ec[i])
        fam += [(-1, g0), (1, g1)]
    return mov, fam[:2] if short else fam

def check_cube(k, D, X, subs, stat, wrong=False, short=False):
    """None if all statements hold, else a word for the failure"""
    G = generators(k, X); fams = [family(k, D, X, g, wrong, short) for g in G]
    for (a, _), (b, _) in itertools.combinations(fams, 2):
        if a & b: return 'moved sets meet'
    if any(set(f) != a for a, fam in fams for _, f in fam): return 'domain'
    copies = []
    for lam in itertools.product(*[range(len(fam)) for _, fam in fams]):
        f = {y: y for y in D}; s = 1
        for i, l in enumerate(lam): s *= fams[i][1][l][0]; f.update(fams[i][1][l][1])
        if not iso(k, f): return 'copy'
        copies.append((s, f))
    stat['copies'] += len(copies)
    for Y in subs:
        c = Counter()
        for s, f in copies: c[frozenset(f[y] for y in Y)] += s
        c = {x: a for x, a in c.items() if a}
        if not X <= Y:
            stat['Y'] += 1
            if c: return 'not killed'
        if Y == X:
            F = [{y: fams[i][1][1][1][y] for y in G[i][1]} for i in range(len(G))]
            if not all(shift_ok(k, X, G[i], F[i]) for i in range(len(G))): return 'not a shift'
            if c != cog(X, G, F): return 'not the cog'
    for g in G: stat[g[0]] += 1
    stat['chains'] += any(below(k, g[2], h[2]) for g in G for h in G)
    return None

def cube(seed, N, **opt):
    random.seed(seed)
    bad = Counter(); total = 0
    if not opt:
        for k, top in ((2, 4), (3, 4), (4, 3), (0, 6)):
            stat = Counter(); t = 0
            for n in range(1, top + 1):
                for sh in shapes(k, n):
                    D = frozenset(realise(k, sh, (), None)); assert is_closed(k, D)
                    subs = closed_subsets(k, D)
                    for X in subs:
                        if X:
                            r = check_cube(k, D, X, subs, stat); t += 1
                            if r: bad[k, r] += 1
            print(f'all D, k = {k or "inf"}, size <= {top}: {t} pairs (D, X), {dict(stat)}, failures {dict(bad)}', flush=True)
    for k in (3, 4, 0):
        stat = Counter(); t = 0
        while t < N:
            D = frozenset(realise(k, rand_shape(k, random.randint(4, 7 if k else 6)), (), None))
            if len(D) > (24 if k else 16): continue
            subs = closed_subsets(k, D)
            X = random.choice(sorted(subs, key=lambda S: (len(S), sorted(map(repr, S)))))
            if not X: continue
            size = 1
            for g in generators(k, X):
                m = sum(1 for b in D if b[0] == 'B' and node_of(b) == g[2]) if g[0] == 'free' else 1
                size *= {'free': 2 * max(m, 1), 'single': 4}.get(g[0], 2)
            if size > 600: continue
            r = check_cube(k, D, X, subs, stat, **opt); t += 1
            if r: bad[k, r] += 1
        print(f'random D, k = {k or "inf"}: {t} pairs, {dict(stat)}, failures {dict(bad)}', flush=True)

# ---- Section 4 ----------------------------------------------------------------------------------------------------
def common_shift(k, Y, X):
    """the shift of X that Lemma 4.1 gives; the random choices depend on the parent only (memo in Y)"""
    memo = common_shift.memo
    F = []
    for g in generators(k, X):
        kind, gam, top = g; a = par_gen(k, X, g); f = {}
        if kind in ('single', 'multiple'):
            if a not in memo:
                n = node_of(top); vs = sorted(b[3] for b in Y if b[0] == 'B' and node_of(b) == n)
                if a[0] == 'N': v = vs[0] - 1
                else:
                    later = [v for v in vs if v > a[3]]
                    v = (Fr(a[3]) + later[0]) / 2
                memo[a] = ('B', n[1], n[2], v)
            f[top] = memo[a]
        else:
            r, = [z for z in Y if (a is None or below(k, z, a)) and parent(k, z, Y) == a]
            if kind == 'leaf':
                if (a, 'L') not in memo:
                    w, = nodes_above(k, Y, r, [1]); d = branches_new(k, w, r, k or 2, 1)
                    memo[a, 'L'] = realise(k, 'L', d[1][2] + (((d[1][1], d[1][3]),) if d[1][3] != e(k, d[1][1]) else ()), d[1][1])[0]
                f[top] = memo[a, 'L']
            else:
                occ = [b for b in gam if b[0] == 'B' and any(below(k, z, b) for z in X)]
                s = (occ[0][3] if occ else 1) if k else 0
                if (a, s) not in memo: memo[a, s], = nodes_above(k, Y, r, [s])
                w = memo[a, s]; f[top] = w
                for b in gam:
                    if b[0] == 'B': f[b] = ('B', w[1], w[2], b[3]) if k else branch(k, w, top)
        F.append(f)
    return F
def nullspace(rows, n, p):
    rows = [r[:] for r in rows]; piv = []; r = 0
    for c in range(n):
        i = next((i for i in range(r, len(rows)) if rows[i][c] % p), None)
        if i is None: continue
        rows[r], rows[i] = rows[i], rows[r]
        inv = pow(rows[r][c], -1, p); rows[r] = [x * inv % p for x in rows[r]]
        for j in range(len(rows)):
            if j != r and rows[j][c] % p:
                a = rows[j][c]; rows[j] = [(x - a * y) % p for x, y in zip(rows[j], rows[r])]
        piv.append(c); r += 1
    out = []
    for c in range(n):
        if c not in piv:
            v = [0] * n; v[c] = 1
            for i, pc in enumerate(piv): v[pc] = -rows[i][c] % p
            out.append(v)
    return out
def identity(k, Y, u, p):
    """does (4.1) hold for the vector u (dict closed set -> coefficient) with the shifts of Lemma 4.1?"""
    common_shift.memo = {}
    tot = Counter()
    for X, a in u.items():
        G = generators(k, X); F = common_shift(k, Y, X)
        assert all(shift_ok(k, X, g, f) for g, f in zip(G, F)), 'Lemma 4.1: not a shift'
        for Z, c in cog(X, G, F).items():
            assert shape_of(k, Z)[0] == shape_of(k, X)[0] and is_closed(k, Z), 'X_U not in the orbit'
            tot[Z] += a * c
    return all((tot[Z] - u.get(Z, 0)) % p == 0 for Z in set(tot) | set(u))
def class_rows(k, L):
    """the conditions of B(I) on the list L of closed sets of one shape"""
    rows = []
    for i in range(len(generators(k, L[0]))):
        cl = defaultdict(list)
        for j, X in enumerate(L):
            pos = shape_of(k, X)[1]; pos0 = shape_of(k, L[0])[1]
            gam = {pos[pos0.index(y)] for y in generators(k, L[0])[i][1]}
            cl[frozenset(X - gam)].append(j)
        for c in cl.values(): rows.append([1 if j in c else 0 for j in range(len(L))])
    return rows
def span(seed, N):
    random.seed(seed)
    for k in (2, 3, 4, 0):
        good = bad = types = ctrl = cbad = 0; seen = set(); size = Counter(); kinds = Counter()
        for _ in range(N):
            Y = frozenset(realise(k, rand_shape(k, random.randint(5, 7)), (), None))
            if len(Y) > (28 if k else 17): continue
            subs = closed_subsets(k, Y); by = defaultdict(list)
            for X in subs:
                if X and sum(y[0] != 'B' for y in X) <= 4: by[shape_of(k, X)[0]].append(X)
            for sh, L in by.items():
                if len(L) < 2 or len(L) > 40: continue
                p = random.choice((2, 3, 5)); rows = class_rows(k, L); B = nullspace(rows, len(L), p)
                for v in random.sample(B, min(3, len(B))):
                    u = {X: a for X, a in zip(L, v) if a}
                    if identity(k, Y, u, p): good += 1
                    else: bad += 1
                    size[len(generators(k, L[0]))] += 1; seen.add(sh)
                    for g in generators(k, L[0]): kinds[g[0]] += 1
                v = [random.randrange(p) for _ in L]
                if any(v):
                    inB = all(sum(a * b for a, b in zip(r, v)) % p == 0 for r in rows)
                    ctrl += 1; cbad += identity(k, Y, {X: a for X, a in zip(L, v) if a}, p) != inB
        print(f'k = {k or "inf"}: {good} vectors of B(I), {bad} failures; {len(seen)} shapes; by number of generators '
              f'{dict(sorted(size.items()))}; {dict(kinds)}; control: {ctrl} random vectors, (4.1) holds iff u in B(I), '
              f'exceptions {cbad}', flush=True)

def span2(seed, N):
    """the same for codes X with at least two generators.  Y is the closure of X and of its shifts, two rounds, so Y
    contains many copies of X and B(I) on them is large"""
    random.seed(seed)
    for k in (2, 3, 4, 0):
        good = bad = 0; size = Counter(); kinds = Counter(); seen = set(); t = 0; dims = []
        while t < N:
            X = frozenset(realise(k, rand_shape(k, random.randint(2, 5)), (), None))
            if not 2 <= len(generators(k, X)) <= 4: continue
            Y = X
            for _ in range(2):
                common_shift.memo = {}
                Y = closure(k, Y.union(*[f.values() for f in common_shift(k, Y, X)]))
            if len([y for y in Y if k == 0 or y[0] != 'B']) > 14: continue
            sh = shape_of(k, X)[0]
            core = lambda S: [y for y in S if k == 0 or y[0] != 'B']
            L = [Z for Z in (closure(k, c) for c in itertools.combinations(core(Y), len(core(X))))
                 if len(Z) == len(X) and shape_of(k, Z)[0] == sh]
            if len(L) > 150: continue
            p = random.choice((2, 3, 5)); B = nullspace(class_rows(k, L), len(L), p); t += 1; dims.append(len(B))
            for _ in range(3):
                v = [0] * len(L)
                for b in random.sample(B, min(4, len(B))):
                    c = random.randrange(1, p); v = [(x + c * y) % p for x, y in zip(v, b)]
                u = {Z: a for Z, a in zip(L, v) if a}
                if not u: continue
                if identity(k, Y, u, p): good += 1
                else: bad += 1
                size[len(generators(k, X))] += 1; seen.add(sh)
                for g in generators(k, X): kinds[g[0]] += 1
        print(f'k = {k or "inf"}: {good} vectors, {bad} failures; {len(seen)} shapes; by number of generators '
              f'{dict(sorted(size.items()))}; {dict(kinds)}; dim B(I) on Y between {min(dims)} and {max(dims)}', flush=True)

# ---- Lemma 1.1 ----------------------------------------------------------------------------------------------------
def leaf_rel(k, x, y, z):
    """C(x; y, z)"""
    if x == y or x == z: return False
    return y == z or meet(k, y, z)[1] > meet(k, x, y)[1]
def rels(k, t):
    n = len(t)
    out = [leaf_rel(k, t[a], t[b], t[c]) for a in range(n) for b in range(n) for c in range(n)]
    for a in range(n):
        for b in range(n):
            if t[a] == t[b]: out.append(None); continue
            q = meet(k, t[a], t[b])[1]; u, v = value(k, t[a], q), value(k, t[b], q)
            out.append((u, v) if k else u < v)
    return tuple(out)
def model(seed, N):
    """one-point extension: Y ~ Y* and x given; the x* of the proof of Lemma 1.1 is an extension"""
    random.seed(seed)
    for k in (2, 3, 4, 0):
        t = 0
        while t < N:
            sh = rand_shape(k, random.randint(2, 7))
            A, B = [[y for y in realise(k, sh, (), None) if y[0] == 'L'] for _ in range(2)]
            if len(A) < 2: continue
            assert rels(k, A) == rels(k, B)
            i = random.randrange(len(A)); x = A[i]; Y = A[:i] + A[i + 1:]; Ys = B[:i] + B[i + 1:]
            q, y = max((meet(k, x, z)[1], j) for j, z in enumerate(Y)); y0, y1 = Y[y], Ys[y]
            num = {meet(k, z, y0)[1]: meet(k, zs, y1)[1] for z, zs in zip(Y, Ys) if z != y0}
            if q in num: qs = num[q]
            else:
                lo = max([b for a, b in num.items() if a < q], default=None); hi = min([b for a, b in num.items() if a > q], default=INF)
                qs = rand_place(lo, hi, lambda r: not k or value(k, y1, r) == value(k, y0, q))
            old = {value(k, z, q): value(k, zs, qs) for z, zs in zip(Y, Ys) if z == y0 or meet(k, z, y0)[1] >= q}
            v = value(k, x, q); assert v not in old
            if k: vs = v
            else:
                lo = [b for a, b in old.items() if a < v]; hi = [b for a, b in old.items() if a > v]
                vs = (Fr(max(lo)) + min(hi)) / 2 if lo and hi else max(lo) + 1 if lo else min(hi) - 1
            xs = ('L', cut(items(y1), qs) + (((qs, vs),) if vs != e(k, qs) else ()))
            assert rels(k, Y + [x]) == rels(k, Ys + [xs]); t += 1
        print(f'k = {k or "inf"}: {t} extensions, no failure', flush=True)

# ---- Theorem 6.3 at d = 2 -----------------------------------------------------------------------------------------
def relations():
    """The groups K with G_a <= K <= G, a = {x < y}, correspond to the invariant equivalence relations on the orbit of a.
    For each orbit t of pairs (a, b) let E(t) be the set of the positions of cl(a) on which a and b agree.  The relation
    that t generates is contained in "same E(t)".  The program finds witnesses for the equality in finite pools of pairs
    a.  So the answer "0" is exact if the pools contain all orbits of pairs."""
    random.seed(1)
    for k in (2, 3, 4, 0):
        need = {2: 43, 3: 141, 4: 345, 0: 85}[k]; depth = 6
        POOLS, SIZE, LEAVES = (80, 220, 24) if k == 4 else (14, 150, 16)
        for num in ([(1, 2)] if k == 2 else [(1, 2), (1, 3), (2, 3)] if k == 3 else [(1, 2), (2, 4)] if k == 4 else [None]):
            code = {}; agree = {}; pools = []
            for _ in range(POOLS):
                rv = lambda: random.randint(1, k) if k else random.randint(-9, 9)
                W = [tuple(rv() for _ in range(depth))]
                while len(W) < LEAVES:
                    w = random.choice(W); c = random.randrange(depth)
                    w = w[:c] + tuple(rv() for _ in range(depth - c))
                    if w not in W: W.append(w)
                L = [('L', tuple((Fr(i), v) for i, v in enumerate(w) if v != e(k, Fr(i)))) for w in W]
                P = []
                for x, y in itertools.permutations(L, 2):
                    q = meet(k, x, y)[1]; u, v = value(k, x, q), value(k, y, q)
                    if u < v and (num is None or (u, v) == num): P.append((x, y))
                random.shuffle(P); P = P[:SIZE]
                can = {a: shape_of(k, closure(k, a))[1] for a in P}
                ty = [[0] * len(P) for _ in P]; at = defaultdict(list)
                for i, a in enumerate(P):
                    for j, b in enumerate(P):
                        lab = a + b
                        key = rels(k, lab) + tuple(lab.index(z) for z in lab)
                        t = code.setdefault(key, len(code)); ty[i][j] = t; at[t].append((i, j))
                        if t not in agree:
                            agree[t] = frozenset(p for p in range(len(can[a])) if can[a][p] == can[b][p])
                pools.append((ty, at))
            full = max(agree.values(), key=len); Es = set(agree.values()); incomplete = 0
            for t in range(len(code)):
                S = {t} | {s for s in agree if agree[s] == full}
                goal = {s for s in agree if agree[t] <= agree[s]}
                quiet = 0
                while S != goal and quiet < 2:
                    before = len(S)
                    for ty, at in pools:
                        n = len(ty); par = list(range(n))
                        def find(i):
                            while par[i] != i: par[i] = par[par[i]]; i = par[i]
                            return i
                        for s in S:
                            for i, j in at.get(s, ()): par[find(i)] = find(j)
                        comp = defaultdict(list)
                        for i in range(n): comp[find(i)].append(i)
                        for c in comp.values():
                            for i in c:
                                row = ty[i]
                                for j in c: S.add(row[j])
                        if S == goal: break
                    quiet = quiet + 1 if len(S) == before else 0
                assert S <= goal
                incomplete += S != goal
            print(f'k = {k or "inf"}, numbers {num}: {len(code)} orbits of pairs found (the report lists {need}); {len(Es)} sets of '
                  f'agreement; orbits whose relation is not "same E": {incomplete}', flush=True)

# ---- the examples at d = 3 of the check file ----------------------------------------------------------------------
def example():
    random.seed(5)
    def show(k, sh, pick, title):
        D = realise(k, sh, (), None); X = closure(k, [D[i] for i in pick]); subs = closed_subsets(k, D); stat = Counter()
        r = check_cube(k, frozenset(D), X, subs, stat)
        print(title, '| |D| =', len(D), '| closed subsets', len(subs), '| not containing X', stat['Y'], '| copies', stat['copies'],
              '| generators', [g[0] for g in generators(k, X)], '| failure', r)
    e3 = ('N', ((1, None), (2, None), (3, None)))
    n = ('N', ((1, 'L'), (2, 'L'), (3, 'L')))
    m = ('N', ((1, 'L'), (2, n), (3, 'L')))
    lst = realise(3, m, (), None); im = 0; i_n = next(i for i, y in enumerate(lst) if y[0] == 'N' and i)
    show(3, m, [im, i_n], 'k = 3: X = {n, m}')
    n0 = ('N', ((0, 'L'), (1, 'L'))); m0 = ('N', ((0, 'L'), (1, n0)))
    lst = realise(0, m0, (), None); i_n = next(i for i, y in enumerate(lst) if y[0] == 'N' and i)
    show(0, m0, [0, i_n, i_n + 3], 'inf: X = {m, c, n, b}, b = second branch of n')
    # spanning, k = 3: f in branch 2 of m1, m1 in branch 2 of m2; f has n1 in branch 1 and n2 in branch 3
    f = ('N', ((1, e3), (2, None), (3, e3)))
    Y = realise(3, ('N', ((1, None), (2, ('N', ((1, None), (2, f), (3, None)))), (3, None))), (), None)
    m2, m1, _, n1, n2 = [y for y in Y if y[0] == 'N']; cl = lambda *S: closure(3, S)
    u = {cl(n1, m1): 1, cl(n2, m1): -1, cl(n1, m2): -1, cl(n2, m2): 1}
    print('k = 3, u = (n1,m1) - (n2,m1) - (n1,m2) + (n2,m2): (4.1) holds:', identity(3, frozenset(Y), u, 10**9 + 7))
    # spanning, infinite branching: one node with the branches p1 < ... < p8, X = {n, b1, b2, b3}, all empty
    Y = realise(0, ('N', tuple((i, None) for i in range(1, 9))), (), None); N, p = Y[0], [None] + Y[1:]
    u = {}
    for i, j, a in ((1, 4, 1), (1, 5, -1), (2, 5, 1), (2, 6, -1), (3, 6, 1), (3, 4, -1)):
        for l, b in ((7, 1), (8, -1)): u[frozenset([N, p[i], p[j], p[l]])] = a * b
    print('inf, 12 terms, X = {n, b1, b2, b3}: (4.1) holds:', identity(0, frozenset(Y), u, 10**9 + 7))
    u.pop(next(iter(u)))
    print('   the same without one term: (4.1) holds:', identity(0, frozenset(Y), u, 10**9 + 7))
    # Section 9.6: a special corner at a node with infinite branching
    c1, c2 = ('B', Fr(0), (), 1), ('B', Fr(0), (), 3); y1, y2 = ('L', ((Fr(0), 1),)), ('L', ((Fr(0), 3),)); n = ('N', Fr(0), ())
    d = ('B', Fr(0), (), 2); it = ((Fr(0), 2),); z1, z2 = ('L', it + ((Fr(1), 1),)), ('L', it + ((Fr(1), 2),))
    n1 = ('N', Fr(1), it); f0 = {n: n, c1: c1, c2: c2, y1: y1, y2: y2}
    fam = [(1, f0), (-1, {**f0, c1: d, y1: z1}), (-1, {**f0, c2: d, y2: z2}),
           (1, {n: n1, c1: ('B', Fr(1), it, 1), c2: ('B', Fr(1), it, 2), y1: z1, y2: z2})]
    tot = {}
    for name, S in (('empty', []), ('y1', [y1]), ('y2', [y2]), ('n', [n])):
        c = Counter()
        for s, g in fam: c[tuple(g[y] for y in S)] += s
        tot[name] = {('n' if a == (n,) else "n'" if a == (n1,) else a): b for a, b in c.items() if b}
    print('special corner at a node, infinite branching: copies of D:', all(iso(0, g) for _, g in fam), '| P:', tot)

if __name__ == '__main__':
    a = sys.argv[1:]
    if a[0] == 'cube': cube(int(a[1]), int(a[2]))
    elif a[0] == 'control':
        print('wrong order of the new nodes in (F3):'); cube(int(a[1]), int(a[2]), wrong=True)
        print('only the indices 0 and 1:'); cube(int(a[1]), int(a[2]), short=True)
    elif a[0] == 'span': span(int(a[1]), int(a[2]))
    elif a[0] == 'span2': span2(int(a[1]), int(a[2]))
    elif a[0] == 'model': model(int(a[1]), int(a[2]))
    elif a[0] == 'relations': relations()
    elif a[0] == 'example': example()
