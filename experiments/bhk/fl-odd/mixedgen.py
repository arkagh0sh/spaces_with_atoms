"""Exact raw-word test of the two-colour isolation of [fpmix] Steps 5.2-5.4 (round 5, key thm51).

Extends round4/verify-V1-mixed-odd/mixed22.py (V1) to general shapes. Pure Python 3, exact over Q.

Model.
- A red state is a tuple over the red coordinates j of (base_j, split_j, E_j): the fibre ball of coordinate j is the
  red open ball at split_j with prefix base_j (letters <= split_j), and E_j (letters > split_j) is the h-word
  h_E = sum_{S subset E} (-1)^{|S|} [base_j u S]. The red key is max E_j.
- A blue state is the mirror: (base_i, split_i, F_i), base_i = letters >= split_i, F_i letters < split_i, key min F_i.
  With one blue leaf the ball is all of Y (split = +inf, base empty).
- A state is (red tuple, blue tuple, L) with L a tuple of markers (levels).
- The coarse skeleton is recomputed from raw words after every flip (split_j = max_{j' != j} lambda(x_j, x_j'),
  base_j = x_j cap (-inf, split_j]); so no assumption on where a flip acts is built in.
- Type beta: all relations rel(M_j, lambda) (lambda = red split by role, marker, blue split by role), rel(M_j, n_i),
  rel(n_i, lambda), and all level-level relations. Red keys only rise and blue keys only fall, so a state of another
  type that appears after a flip must have a higher type; this is checked (AssertionError otherwise) and the state is
  dropped (it is 0 in the layer M_beta, which is a subquotient). Components with an empty word must vanish (checked).
- Kinds: a red coordinate is signed iff its key equals a red split, a marker, a blue split or a blue key of the state;
  a blue coordinate is signed iff its key equals a blue split, a red split, a marker or a red key of the state.
- Isolation (order 'BR' = [fpmix] Step 5.2 then 5.3): blue phase minfirst, then red phase maxfirst. In each phase the
  base skeleton s0 is the skeleton (set of balls, this colour) of a state of the current vector; the maxima are taken
  over the states whose set of balls of this colour is that of s0 (the terms); every flip is applied to the whole
  vector (foreign states must die; checked at the end of each phase). Deep wins ties. Twin levels: M + 1/2 (red),
  N - 1/4 (blue); equal keys get equal twin levels.
- Controls: 'BRfix', 'RBfix' (fixed ball order inside each colour), 'BRall' (maxima over all states, also foreign ones),
  'BRu' (red base skeleton taken from u instead of from the blue-isolated vector). 'RB' = red phase first.
  'BRfixrev': reversed fixed order in both phases; 'BRfixB' / 'BRfixR': reversed fixed order in the blue / red phase only.
- Test: let u_ex be the part of u on the two base skeleta with the chosen words at all balls, and u_ex* the part of
  u_ex whose kinds match the step kinds at every ball (the set Gamma* of the report). Check P(u - u_ex) = 0,
  P(u_ex - u_ex*) = 0 and P(u_ex*) != 0. Also check the single level map of Step 5.4 (Remark 5.2): the partial map
  (red twin level -> red key, blue twin level -> blue key, identity on all splits, markers of the support and sign
  keys) is a strictly increasing injection.
Usage: python3 -I mixedgen.py SHAPE ORDER TRIALS SEED [MAXEXTRA [bias|nobias]]  (default 1, bias)
SHAPE in: r3b1 (a=3 cherry+1, two markers, one blue leaf), r2b3 (a=2, two markers, b=3 cherry+1),
          r2b2 (a=2, b=2, two markers), r3b2 (a=3, b=2, one marker),
          r4b1 / r4b0 (a=4, two cherries with one split, Gamma = D_4 on four balls, two markers, b = 1 / 0),
          r2b0, r3b0, r2b1 (red only / one blue leaf).
"""
import random
import sys
from fractions import Fraction
from itertools import combinations

INF = 10 ** 9
HALF = Fraction(1, 2)
QTR = Fraction(1, 4)


def rel(x, y):
    return '<' if x < y else ('=' if x == y else '>')


def subsets(s):
    s = sorted(s)
    for k in range(len(s) + 1):
        for c in combinations(s, k):
            yield frozenset(c)


def add(d, k, c):
    v = d.get(k, 0) + c
    if v:
        d[k] = v
    else:
        d.pop(k, None)


def red_split(x, y):
    return min(x ^ y)


def blue_split(x, y):
    return max(x ^ y)


def red_skeleton(words):
    a = len(words)
    if a == 1:
        return [(frozenset(), -INF)]
    out = []
    for j in range(a):
        m = max(red_split(words[j], words[k]) for k in range(a) if k != j)
        out.append((frozenset(z for z in words[j] if z <= m), m))
    return out


def blue_skeleton(words):
    b = len(words)
    if b == 1:
        return [(frozenset(), INF)]
    out = []
    for i in range(b):
        m = min(blue_split(words[i], words[k]) for k in range(b) if k != i)
        out.append((frozenset(z for z in words[i] if z >= m), m))
    return out


def split_roles(words, colour):
    """Distinct pairwise split values, sorted (the roles of the shapes used here are determined by the order)."""
    n = len(words)
    f = red_split if colour == 'r' else blue_split
    return tuple(sorted({f(words[i], words[k]) for i in range(n) for k in range(i + 1, n)}))


# ---------------------------------------------------------------- states, types, kinds

def state_words(st):
    R, B, L = st
    return R, B, L


def red_keys(st):
    return [max(E) for (_, _, E) in st[0]]


def blue_keys(st):
    return [min(F) for (_, _, F) in st[1]]


def red_split_values(st):
    bases = [base for (base, _, _) in st[0]]
    a = len(bases)
    return tuple(sorted({red_split(bases[i], bases[k]) for i in range(a) for k in range(i + 1, a)}))


def blue_split_values(st):
    bases = [base for (base, _, _) in st[1]]
    b = len(bases)
    return tuple(sorted({blue_split(bases[i], bases[k]) for i in range(b) for k in range(i + 1, b)}))


def typ(st):
    M = red_keys(st)
    n = blue_keys(st)
    rs = red_split_values(st)
    bs = blue_split_values(st)
    L = st[2]
    lev = list(rs) + list(L) + list(bs)
    up = []
    for Mj in M:
        up.extend(rel(Mj, x) for x in lev)
        up.extend(rel(Mj, ni) for ni in n)
    down = []
    for ni in n:
        down.extend(rel(ni, x) for x in lev)
    fixed = tuple(rel(x, y) for x in lev for y in lev)
    return (tuple(up), tuple(down), fixed, len(rs), len(bs))


UPO = {'<': 0, '=': 1, '>': 2}
DOWNO = {'>': 0, '=': 1, '<': 2}


def higher_or_equal(t, beta):
    if t[2] != beta[2] or t[3:] != beta[3:]:
        return False
    for x, y in zip(t[0], beta[0]):
        if UPO[x] < UPO[y]:
            return False
    for x, y in zip(t[1], beta[1]):
        if DOWNO[x] < DOWNO[y]:
            return False
    return True


def red_signed(st, j):
    M = red_keys(st)
    labels = set(red_split_values(st)) | set(st[2]) | set(blue_split_values(st)) | set(blue_keys(st))
    return M[j] in labels


def blue_signed(st, i):
    n = blue_keys(st)
    labels = set(blue_split_values(st)) | set(red_split_values(st)) | set(st[2]) | set(red_keys(st))
    return n[i] in labels


def balls(st, colour):
    part = st[0] if colour == 'r' else st[1]
    return frozenset((base, sp) for (base, sp, _) in part)


def coord_at(st, colour, ball):
    part = st[0] if colour == 'r' else st[1]
    for j, (base, sp, W) in enumerate(part):
        if (base, sp) == ball:
            return j, W
    return None, None


# ---------------------------------------------------------------- words <-> states, flips

def to_words(vec):
    out = {}
    for (R, B, L), c in vec.items():
        rlists = []
        for (base, sp, E) in R:
            rlists.append([(base | S, (-1) ** len(S)) for S in subsets(E)])
        blists = []
        for (base, sp, F) in B:
            blists.append([(base | S, (-1) ** len(S)) for S in subsets(F)])
        combos = [((), (), c)]
        for lst in rlists:
            combos = [(xs + (w,), ys, cc * s) for (xs, ys, cc) in combos for (w, s) in lst]
        for lst in blists:
            combos = [(xs, ys + (w,), cc * s) for (xs, ys, cc) in combos for (w, s) in lst]
        for xs, ys, cc in combos:
            add(out, (xs, ys, L), cc)
    return out


def to_states(wv, beta):
    cur = {}
    for (xs, ys, L), c in wv.items():
        rsk = red_skeleton(xs)
        bsk = blue_skeleton(ys)
        R = tuple((base, sp, xs[j] - base) for j, (base, sp) in enumerate(rsk))
        B = tuple((base, sp, ys[i] - base) for i, (base, sp) in enumerate(bsk))
        add(cur, (R, B, L), c)
    a = len(next(iter(cur))[0]) if cur else 0
    b = len(next(iter(cur))[1]) if cur else 0
    for j in range(a):
        nxt = {}
        for (R, B, L), c in cur.items():
            base, sp, S = R[j]
            for E in subsets(S):
                RR = R[:j] + ((base, sp, E),) + R[j + 1:]
                add(nxt, (RR, B, L), c * (-1) ** len(E))
        cur = nxt
    for i in range(b):
        nxt = {}
        for (R, B, L), c in cur.items():
            base, sp, S = B[i]
            for F in subsets(S):
                BB = B[:i] + ((base, sp, F),) + B[i + 1:]
                add(nxt, (R, BB, L), c * (-1) ** len(F))
        cur = nxt
    out = {}
    empty = 0
    for st, c in cur.items():
        R, B, L = st
        if any(not E for (_, _, E) in R) or any(not F for (_, _, F) in B):
            empty += 1
            continue
        t = typ(st)
        if t == beta:
            add(out, st, c)
        elif not higher_or_equal(t, beta):
            raise AssertionError('type went down: %s -> %s' % (beta, t))
    if empty:
        raise AssertionError('component with an empty word')
    return out


def red_flip(wv, t, pref):
    out = {}
    for (xs, ys, L), c in wv.items():
        nx = tuple(x ^ frozenset([t]) if frozenset(z for z in x if z < t) == pref else x for x in xs)
        add(out, (nx, ys, L), c)
    return out


def blue_flip(wv, t, suf):
    out = {}
    for (xs, ys, L), c in wv.items():
        ny = tuple(y ^ frozenset([t]) if frozenset(z for z in y if z > t) == suf else y for y in ys)
        add(out, (xs, ny, L), c)
    return out


def apply_op(op, vec, beta):
    if not vec:
        return {}
    colour, t, p = op
    wv = to_words(vec)
    g = red_flip(wv, t, p) if colour == 'r' else blue_flip(wv, t, p)
    for k, c in wv.items():
        add(g, k, -c)
    return to_states(g, beta)


def apply_ops(ops, vec, beta):
    for op in ops:
        vec = apply_op(op, vec, beta)
        if not vec:
            return {}
    return vec


def maximal(words):
    pi = max(words, key=lambda w: (len(w), sorted(w)))
    while any(pi < w for w in words):
        pi = next(w for w in words if pi < w)
    return pi


# ---------------------------------------------------------------- isolation

def isolate(u, beta, order, rng):
    """Return (ops, target, s0, status). target[(colour, ball)] = (word, kind, key, twinlevel)."""
    cur = dict(u)
    ops = []
    target = {}
    s0 = {}
    phases = ('b', 'r') if order.startswith('BR') else ('r', 'b')
    fixed = order.endswith('fix') or order.endswith('fixrev')
    rev = order.endswith('fixrev')
    # 'BRfixB' / 'BRfixR': reversed fixed order in the blue phase only / in the red phase only (the other phase extreme-first)
    only = order[-1] if order in ('BRfixB', 'BRfixR') else None
    if only:
        fixed, rev = True, True
    allterms = order == 'BRall'
    from_u = order == 'BRu'
    for ph in phases:
        if not cur:
            return ops, target, s0, 'zero'
        src = u if (from_u and ph == 'r') else cur
        st0 = rng.choice(sorted(src, key=repr))
        b0 = balls(st0, ph)
        s0[ph] = b0
        remaining = sorted(b0, key=repr, reverse=rev)
        while remaining:
            terms = [s for s in cur if allterms or balls(s, ph) == b0]
            if not terms:
                return ops, target, s0, 'noterms'

            def ext(bl):
                best = None
                for s in terms:
                    j, W = coord_at(s, ph, bl)
                    if j is None:
                        continue
                    if ph == 'r':
                        v = max(W)
                        cand = (v, 0 if red_signed(s, j) else 1)
                    else:
                        v = min(W)
                        cand = (-v, 0 if blue_signed(s, j) else 1)
                    if best is None or cand > best:
                        best = cand
                return best if best is not None else (-INF, 0)

            use_fixed = fixed and (only is None or only.lower() == ph)
            bl = remaining[0] if use_fixed else max(remaining, key=ext)
            remaining.remove(bl)
            val, deep = ext(bl)
            if val == -INF:
                return ops, target, s0, 'zero'
            base = bl[0]
            if ph == 'r':
                M = val
                if deep:
                    words = []
                    for s in terms:
                        j, W = coord_at(s, ph, bl)
                        if j is not None and max(W) == M and not red_signed(s, j):
                            words.append(W)
                    pi = maximal(words)
                    t = M + HALF
                    op = ('r', t, base | pi)
                    target[(ph, bl)] = (pi, 'deep', M, t)
                else:
                    words = [coord_at(s, ph, bl)[1] for s in terms
                             if coord_at(s, ph, bl)[0] is not None and max(coord_at(s, ph, bl)[1]) == M]
                    pi = maximal(words)
                    op = ('r', M, base | (pi - frozenset([M])))
                    target[(ph, bl)] = (pi, 'signed', M, None)
            else:
                N = -val
                if deep:
                    words = []
                    for s in terms:
                        j, W = coord_at(s, ph, bl)
                        if j is not None and min(W) == N and not blue_signed(s, j):
                            words.append(W)
                    pi = maximal(words)
                    t = N - QTR
                    op = ('b', t, base | pi)
                    target[(ph, bl)] = (pi, 'deep', N, t)
                else:
                    words = [coord_at(s, ph, bl)[1] for s in terms
                             if coord_at(s, ph, bl)[0] is not None and min(coord_at(s, ph, bl)[1]) == N]
                    pi = maximal(words)
                    op = ('b', N, base | (pi - frozenset([N])))
                    target[(ph, bl)] = (pi, 'signed', N, None)
            ops.append(op)
            cur = apply_op(op, cur, beta)
        # foreign states of this colour must be dead now
        for s in cur:
            if balls(s, ph) != b0:
                return ops, target, s0, 'foreign_survived'
    return ops, target, s0, 'done'


def exact_parts(u, target, s0):
    uex, uexs = {}, {}
    for s, c in u.items():
        if balls(s, 'r') != s0.get('r') or balls(s, 'b') != s0.get('b'):
            continue
        ok, kinds_ok = True, True
        for (ph, bl), (pi, kind, key, t) in target.items():
            j, W = coord_at(s, ph, bl)
            if W != pi:
                ok = False
                break
            sg = red_signed(s, j) if ph == 'r' else blue_signed(s, j)
            if (kind == 'signed') != sg:
                kinds_ok = False
        if ok:
            uex[s] = c
            if kinds_ok:
                uexs[s] = c
    return uex, uexs


def level_map_ok(uexs, target):
    """Remark 5.2: twin level -> key, identity on splits, markers of the support and sign keys."""
    fixedpts = set()
    for s in uexs:
        fixedpts |= set(red_split_values(s)) | set(blue_split_values(s)) | set(s[2])
    pairs = {}
    for (ph, bl), (pi, kind, key, t) in target.items():
        if kind == 'signed':
            fixedpts.add(key)
        else:
            if t in pairs and pairs[t] != key:
                return False
            pairs[t] = key
    f = {x: x for x in fixedpts}
    for t, k in pairs.items():
        if t in f and f[t] != k:
            return False
        f[t] = k
    dom = sorted(f)
    img = [f[x] for x in dom]
    return all(img[i] < img[i + 1] for i in range(len(img) - 1))


# ---------------------------------------------------------------- shapes and random states

def red_variants(kind):
    out = []
    if kind == 'r2':
        for q0 in (0, 2):
            for pi in (frozenset(), frozenset([-3])):
                out.append(([(pi | {q0}, q0), (pi, q0)], [(0, 1), (1, 0)]))
    elif kind == 'r3':
        p = 0
        for q in (8, 10):
            for pi in (frozenset(), frozenset([-3])):
                for rho in (frozenset(), frozenset([5])):
                    out.append(([(pi | {p} | rho | {q}, q), (pi | {p} | rho, q), (pi, p)], [(0, 1, 2), (1, 0, 2)]))
    elif kind == 'r4':
        # two cherries with the same split q, cross split 0: Gamma = D_4 (order 8) on the four balls
        p = 0
        g = [(0, 1, 2, 3), (1, 0, 2, 3), (0, 1, 3, 2), (1, 0, 3, 2),
             (2, 3, 0, 1), (3, 2, 0, 1), (2, 3, 1, 0), (3, 2, 1, 0)]
        for q in (8, 10):
            for pi in (frozenset(), frozenset([-3])):
                for rho in (frozenset(), frozenset([5])):
                    out.append(([(pi | {p} | rho | {q}, q), (pi | {p} | rho, q), (pi | rho | {q}, q), (pi | rho, q)], g))
    return out


def blue_variants(kind):
    out = []
    if kind == 'b0':
        out.append(([], [()]))
    elif kind == 'b1':
        out.append(([(frozenset(), INF)], [(0,)]))
    elif kind == 'b2':
        for qb in (12, 14):
            for pi in (frozenset(), frozenset([25])):
                out.append(([(pi | {qb}, qb), (pi, qb)], [(0, 1), (1, 0)]))
    elif kind == 'b3':
        for pb in (6, 8):
            for qb in (14, 16):
                for pi in (frozenset(), frozenset([25])):
                    for rho in (frozenset(), frozenset([11])):
                        out.append(([(pi | {qb} | rho | {pb}, pb), (pi | {qb} | rho, pb), (pi, qb)],
                                    [(0, 1, 2), (1, 0, 2)]))
    return out


SHAPES = {
    'r3b1': ('r3', 'b1', 2),
    'r2b3': ('r2', 'b3', 2),
    'r2b2': ('r2', 'b2', 2),
    'r3b2': ('r3', 'b2', 1),
    'r2b0': ('r2', 'b0', 1),
    'r3b0': ('r3', 'b0', 2),
    'r2b1': ('r2', 'b1', 1),
    'r4b1': ('r4', 'b1', 2),
    'r4b0': ('r4', 'b0', 2),
}
RKEYS = list(range(2, 21, 2))
BKEYS = list(range(-4, 19, 2))
MARKS = list(range(2, 19, 2))


def coord_splits(shape, rv, bv, rl, bl):
    rk, bk, c = SHAPES[shape]
    rballs, rlabs = red_variants(rk)[rv]
    bballs, blabs = blue_variants(bk)[bv]
    return [rballs[bi][1] for bi in rlabs[rl]], [bballs[bi][1] for bi in blabs[bl]]


def rand_key_red(rng, sp):
    return rng.choice([x for x in RKEYS if x > sp])


def rand_key_blue(rng, sp):
    return rng.choice([x for x in BKEYS if x < sp])


def rand_params(rng, shape):
    rk, bk, c = SHAPES[shape]
    rv = rng.randrange(len(red_variants(rk)))
    bv = rng.randrange(len(blue_variants(bk)))
    rl = rng.randrange(len(red_variants(rk)[rv][1]))
    bl = rng.randrange(len(blue_variants(bk)[bv][1]))
    rsp, bsp = coord_splits(shape, rv, bv, rl, bl)
    return {
        'rv': rv, 'bv': bv, 'rl': rl, 'bl': bl,
        'M': [rand_key_red(rng, sp) for sp in rsp],
        'n': [rand_key_blue(rng, sp) for sp in bsp],
        'L': tuple(rng.choice(MARKS) for _ in range(c)),
    }


def perturb(rng, shape, par, pkeep=0.85, pval=0.3):
    rk, bk, c = SHAPES[shape]
    out = dict(par)
    if rng.random() > pkeep:
        out['rv'] = rng.randrange(len(red_variants(rk)))
    if rng.random() > pkeep:
        out['bv'] = rng.randrange(len(blue_variants(bk)))
    out['rl'] = rng.randrange(len(red_variants(rk)[out['rv']][1]))
    out['bl'] = rng.randrange(len(blue_variants(bk)[out['bv']][1]))
    rsp, bsp = coord_splits(shape, out['rv'], out['bv'], out['rl'], out['bl'])
    out['M'] = [rand_key_red(rng, sp) if rng.random() < pval else x for x, sp in zip(par['M'], rsp)]
    out['n'] = [rand_key_blue(rng, sp) if rng.random() < pval else x for x, sp in zip(par['n'], bsp)]
    out['L'] = tuple(rng.choice(MARKS) if rng.random() < pval else x for x in par['L'])
    return out


def bias_template(rng, shape, par):
    """Make the two coordinates of a Gamma-orbit of balls (coordinates 0 and 1) of different kinds: one key equal to
    a label (signed kind), the other key in the gap just below (red) or above (blue) that label (deep kind)."""
    par = dict(par)
    par['M'] = list(par['M'])
    par['n'] = list(par['n'])
    rsp, bsp = coord_splits(shape, par['rv'], par['bv'], par['rl'], par['bl'])
    rs, bs = split_values_of(shape, par['rv'], par['bv'])
    if len(rsp) >= 2 and rng.random() < 0.5:
        sp = rsp[0]
        labels = [x for x in list(par['L']) + par['n'] + bs if x > sp]
        if labels:
            v = rng.choice(labels)
            gap = [x for x in POOL if sp < x < v]
            if gap:
                j = rng.randrange(2)
                par['M'][j] = v
                par['M'][1 - j] = rng.choice(gap)
    if len(bsp) >= 2 and rng.random() < 0.5:
        sp = bsp[0]
        labels = [x for x in list(par['L']) + par['M'] + rs if x < sp]
        if labels:
            v = rng.choice(labels)
            gap = [x for x in POOL if v < x < sp]
            if gap:
                i = rng.randrange(2)
                par['n'][i] = v
                par['n'][1 - i] = rng.choice(gap)
    return par


POOL = list(range(-8, 31, 2))


def split_values_of(shape, rv, bv):
    rk, bk, c = SHAPES[shape]
    rballs, _ = red_variants(rk)[rv]
    bballs, _ = blue_variants(bk)[bv]
    rs = sorted({sp for (_, sp) in rballs})
    bs = sorted({sp for (_, sp) in bballs if sp != INF})
    return rs, bs


def monotone_resample(rng, shape, par, pkeep=0.8):
    """New parameters: same skeleton shape, random labellings, and the values (keys, markers) moved by a random
    order-preserving map that fixes the split roles (the split values of the new variant). So the type is kept,
    while the relations between values of different states vary."""
    rk, bk, c = SHAPES[shape]
    out = dict(par)
    if rng.random() > pkeep:
        out['rv'] = rng.randrange(len(red_variants(rk)))
    if rng.random() > pkeep:
        out['bv'] = rng.randrange(len(blue_variants(bk)))
    out['rl'] = rng.randrange(len(red_variants(rk)[out['rv']][1]))
    out['bl'] = rng.randrange(len(blue_variants(bk)[out['bv']][1]))
    rs0, bs0 = split_values_of(shape, par['rv'], par['bv'])
    rs1, bs1 = split_values_of(shape, out['rv'], out['bv'])
    fixed = {}
    for x, y in list(zip(rs0, rs1)) + list(zip(bs0, bs1)):
        if x in fixed and fixed[x] != y:
            return None
        fixed[x] = y
    vals = sorted(set(par['M']) | set(par['n']) | set(par['L']) | set(fixed))
    # check that the fixed map is increasing
    fx = [fixed[v] for v in vals if v in fixed]
    if any(fx[i] >= fx[i + 1] for i in range(len(fx) - 1)):
        return None
    f = {}
    lo = -INF
    i = 0
    while i < len(vals):
        if vals[i] in fixed:
            f[vals[i]] = fixed[vals[i]]
            lo = fixed[vals[i]]
            i += 1
            continue
        k = i
        while k < len(vals) and vals[k] not in fixed:
            k += 1
        hi = fixed[vals[k]] if k < len(vals) else INF
        cand = [x for x in POOL if lo < x < hi]
        need = k - i
        if len(cand) < need:
            return None
        pick = sorted(rng.sample(cand, need))
        for v, w in zip(vals[i:k], pick):
            f[v] = w
        i = k
    out['M'] = [f[x] for x in par['M']]
    out['n'] = [f[x] for x in par['n']]
    out['L'] = tuple(f[x] for x in par['L'])
    return out


def make_state(rng, shape, par, maxextra):
    """Return a state or None if a key does not fit its ball."""
    rk, bk, c = SHAPES[shape]
    rballs, rlabs = red_variants(rk)[par['rv']]
    bballs, blabs = blue_variants(bk)[par['bv']]
    R = []
    for j, bi in enumerate(rlabs[par['rl']]):
        base, sp = rballs[bi]
        key = par['M'][j]
        if key <= sp:
            return None
        cand = [x for x in range(sp + 1, key) if x % 2 == 0]
        k = rng.randint(0, min(maxextra, len(cand)))
        R.append((base, sp, frozenset(rng.sample(cand, k)) | {key}))
    B = []
    for i, bi in enumerate(blabs[par['bl']]):
        base, sp = bballs[bi]
        key = par['n'][i]
        if key >= sp:
            return None
        top = min(sp, key + 9)
        cand = [x for x in range(key + 1, top) if x % 2 == 0]
        k = rng.randint(0, min(maxextra, len(cand)))
        B.append((base, sp, frozenset(rng.sample(cand, k)) | {key}))
    return (tuple(R), tuple(B), par['L'])


def main():
    shape, order, trials, seed = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
    maxextra = int(sys.argv[5]) if len(sys.argv) > 5 else 1
    bias = (sys.argv[6] == 'bias') if len(sys.argv) > 6 else True
    rng = random.Random(seed)
    stats = {'ok': 0, 'bad': 0, 'zero': 0, 'skip': 0, 'foreign_survived': 0, 'noterms': 0,
             'levelmap_fail': 0, 'mismatch_kind_terms': 0, 'coinc': 0, 'redsign': 0, 'bluesign': 0,
             'mixedkinds': 0, 'foreign_in_u': 0}
    first_bad = None
    for _ in range(trials):
        par = rand_params(rng, shape)
        if bias:
            par = bias_template(rng, shape, par)
        st = make_state(rng, shape, par, 0)
        if st is None:
            stats['skip'] += 1
            continue
        beta = typ(st)
        u = {}
        k = rng.randint(3, 8)
        tries = 0
        while len(u) < k and tries < 3000:
            tries += 1
            p2 = monotone_resample(rng, shape, par) if rng.random() < 0.8 else perturb(rng, shape, par)
            if p2 is None:
                continue
            s = make_state(rng, shape, p2, maxextra)
            if s is None or typ(s) != beta:
                continue
            add(u, s, rng.choice([-2, -1, 1, 2, 3]))
        if len(u) < 2:
            stats['skip'] += 1
            continue
        if '=' in beta[0] or '=' in beta[1]:
            stats['coinc'] += 1
        ops, target, s0, status = isolate(u, beta, order, rng)
        if status != 'done':
            stats[status] += 1
            continue
        if len({balls(s, 'r') for s in u}) > 1 or len({balls(s, 'b') for s in u}) > 1:
            stats['foreign_in_u'] += 1
        kinds = {kind for (_, kind, _, _) in target.values()}
        if any(kind == 'signed' for (ph, _), (_, kind, _, _) in target.items() if ph == 'r'):
            stats['redsign'] += 1
        if any(kind == 'signed' for (ph, _), (_, kind, _, _) in target.items() if ph == 'b'):
            stats['bluesign'] += 1
        # different kinds among the coordinates that share a Gamma-orbit of balls
        st_any = next(iter(u))
        kr = [red_signed(st_any, j) for j in range(len(st_any[0]))]
        kb = [blue_signed(st_any, i) for i in range(len(st_any[1]))]
        if kr[0] != kr[1] or kb[0] != kb[1] if len(kb) > 1 else kr[0] != kr[1]:
            stats['mixedkinds'] += 1
        uex, uexs = exact_parts(u, target, s0)
        rest = {s: c for s, c in u.items() if s not in uex}
        mis = {s: c for s, c in uex.items() if s not in uexs}
        if mis:
            stats['mismatch_kind_terms'] += 1
        r1 = apply_ops(ops, rest, beta)
        r2 = apply_ops(ops, mis, beta)
        r3 = apply_ops(ops, uexs, beta)
        if r1 or r2:
            stats['bad'] += 1
            if first_bad is None:
                first_bad = (beta, u, ops, target)
        elif not r3:
            stats['zero'] += 1
        else:
            stats['ok'] += 1
            if not level_map_ok(uexs, target):
                stats['levelmap_fail'] += 1
    print(shape, order, 'trials', trials, 'seed', seed, 'maxextra', maxextra, 'bias', bias)
    print(stats)
    if first_bad is not None:
        beta, u, ops, target = first_bad
        print('first bad vector:')
        for s, c in u.items():
            print('   ', c, [(sorted(b), sp, sorted(E)) for (b, sp, E) in s[0]],
                  [(sorted(b), sp, sorted(F)) for (b, sp, F) in s[1]], s[2])
        print('   ops', [(o[0], str(o[1]), sorted(o[2])) for o in ops])


if __name__ == '__main__':
    main()
