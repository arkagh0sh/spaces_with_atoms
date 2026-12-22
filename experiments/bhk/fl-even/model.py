#!/usr/bin/env python3
"""Window model of Pi_r (x) Pi_b for a <= 2 red leaves, b <= 2 blue leaves,
markers, with ball coordinates (closed red/blue balls at a level).

Window of levels {0, ..., N-1}. Words are frozensets of levels.
Red flip (j, pi): x -> x ^ {j} if x & [0, j) == pi.     (all prefixes pi)
Blue flip (j, sg): y -> y ^ {j} if y & (j, N) == sg.    (all suffixes sg)

Red coordinates (pieces basis of abeven.md section 1):
  a = 1: skeleton None; coordinate = absolute h-word D (h_D = sum_{S<=D}
         (-1)^|S| [S]); key max D.
  a = 2: skeleton (p, pre, bit), pre <= [0, p); leaf 1 has the prefix
         pre + {p if bit}, leaf 2 the prefix pre + {p if not bit};
         coordinate = relative h-word E <= (p, N); key max E.
  A coordinate can be a closed ball ('B', lam, E): the closed red ball at
  level lam inside the fibre ball, with relative h-word E <= (m, lam).
Blue coordinates are the mirror (split q = max of the symmetric difference,
suffix suf <= (q, N), relative words <= [0, q), key min E; ball
('B', lam, E) with E <= (lam, q)).

All flips are computed on words (standard basis) and converted back to the
pieces basis. Coefficients are reduced mod P.
"""
from itertools import combinations
from functools import lru_cache

N = 6
P = 2


def setup(n, p):
    global N, P
    N = n
    P = p
    img_red.cache_clear()
    img_blue.cache_clear()


def subsets(S):
    S = sorted(S)
    for k in range(len(S) + 1):
        for T in combinations(S, k):
            yield frozenset(T)


def red_flips():
    out = []
    for j in range(N):
        for pi in subsets(range(j)):
            out.append((j, pi))
    return out


def blue_flips():
    out = []
    for j in range(N):
        for sg in subsets(range(j + 1, N)):
            out.append((j, sg))
    return out


def rflip(fl, x):
    j, pi = fl
    return x ^ {j} if frozenset(a for a in x if a < j) == pi else x


def bflip(fl, y):
    j, sg = fl
    return y ^ {j} if frozenset(a for a in y if a > j) == sg else y


def to_h(rel):
    """standard relative word -> dict h-word -> coef (Moebius)."""
    out = {}
    for T in subsets(rel):
        out[T] = (out.get(T, 0) + (-1) ** len(T)) % P
    return out


# ---------------------------------------------------------------- red side
def red_words(skel, idx):
    """prefix word of red coordinate idx for the skeleton."""
    if skel is None:
        return frozenset()
    p, pre, bit = skel
    b = bit if idx == 0 else 1 - bit
    return pre | ({p} if b else frozenset())


@lru_cache(maxsize=None)
def img_red(fl, skel, idx, coord):
    """image of one red coordinate under the red flip fl.
    Returns dict (prefix word of the image, coordinate) -> coef.
    coord = ('W', E) relative word, or ('B', lam, E) closed ball."""
    pref = red_words(skel, idx)
    out = {}
    if coord[0] == 'W':
        E = coord[1]
        for S in subsets(E):
            w = rflip(fl, pref | S)
            if skel is None:
                newpref, rel = frozenset(), w
            else:
                p = skel[0]
                newpref = frozenset(a for a in w if a <= p)
                rel = frozenset(a for a in w if a > p)
            c = (-1) ** len(S)
            for T, v in to_h(rel).items():
                key = (newpref, ('W', T))
                out[key] = (out.get(key, 0) + c * v) % P
    else:
        _, lam, E = coord
        for S in subsets(E):
            w = rflip(fl, pref | S)
            w = frozenset(a for a in w if a < lam)   # closed ball at lam
            if skel is None:
                newpref, rel = frozenset(), w
            else:
                p = skel[0]
                newpref = frozenset(a for a in w if a <= p)
                rel = frozenset(a for a in w if a > p)
            c = (-1) ** len(S)
            for T, v in to_h(rel).items():
                key = (newpref, ('B', lam, T))
                out[key] = (out.get(key, 0) + c * v) % P
    return {k: v for k, v in out.items() if v}


def skel_from_prefixes(skel, prefs):
    if skel is None:
        return None
    p = skel[0]
    w1, w2 = prefs
    pre1 = frozenset(a for a in w1 if a < p)
    pre2 = frozenset(a for a in w2 if a < p)
    assert pre1 == pre2, 'split changed'
    b1 = 1 if p in w1 else 0
    b2 = 1 if p in w2 else 0
    assert b1 + b2 == 1, 'split changed'
    return (p, pre1, b1)


def act_red(fl, state):
    """state = (rskel, rcoords, bskel, bcoords, markers); returns dict."""
    rskel, rco, bskel, bco, mk = state
    parts = [img_red(fl, rskel, i, c) for i, c in enumerate(rco)]
    out = {}

    def rec(i, prefs, coords, coef):
        if i == len(parts):
            sk = skel_from_prefixes(rskel, prefs) if rskel is not None else None
            st = (sk, tuple(coords), bskel, bco, mk)
            out[st] = (out.get(st, 0) + coef) % P
            return
        for (pf, c), v in parts[i].items():
            rec(i + 1, prefs + [pf], coords + [c], coef * v)
    rec(0, [], [], 1)
    return {k: v for k, v in out.items() if v}


# ---------------------------------------------------------------- blue side
def blue_words(skel, idx):
    if skel is None:
        return frozenset()
    q, suf, bit = skel
    b = bit if idx == 0 else 1 - bit
    return suf | ({q} if b else frozenset())


@lru_cache(maxsize=None)
def img_blue(fl, skel, idx, coord):
    suff = blue_words(skel, idx)
    out = {}
    if coord[0] == 'W':
        E = coord[1]
        for S in subsets(E):
            w = bflip(fl, suff | S)
            if skel is None:
                newsuf, rel = frozenset(), w
            else:
                q = skel[0]
                newsuf = frozenset(a for a in w if a >= q)
                rel = frozenset(a for a in w if a < q)
            c = (-1) ** len(S)
            for T, v in to_h(rel).items():
                key = (newsuf, ('W', T))
                out[key] = (out.get(key, 0) + c * v) % P
    else:
        _, lam, E = coord
        for S in subsets(E):
            w = bflip(fl, suff | S)
            w = frozenset(a for a in w if a > lam)
            if skel is None:
                newsuf, rel = frozenset(), w
            else:
                q = skel[0]
                newsuf = frozenset(a for a in w if a >= q)
                rel = frozenset(a for a in w if a < q)
            c = (-1) ** len(S)
            for T, v in to_h(rel).items():
                key = (newsuf, ('B', lam, T))
                out[key] = (out.get(key, 0) + c * v) % P
    return {k: v for k, v in out.items() if v}


def bskel_from_suffixes(skel, sufs):
    if skel is None:
        return None
    q = skel[0]
    w1, w2 = sufs
    s1 = frozenset(a for a in w1 if a > q)
    s2 = frozenset(a for a in w2 if a > q)
    assert s1 == s2, 'blue split changed'
    b1 = 1 if q in w1 else 0
    b2 = 1 if q in w2 else 0
    assert b1 + b2 == 1, 'blue split changed'
    return (q, s1, b1)


def act_blue(fl, state):
    rskel, rco, bskel, bco, mk = state
    parts = [img_blue(fl, bskel, i, c) for i, c in enumerate(bco)]
    out = {}

    def rec(i, sufs, coords, coef):
        if i == len(parts):
            sk = bskel_from_suffixes(bskel, sufs) if bskel is not None else None
            st = (rskel, rco, sk, tuple(coords), mk)
            out[st] = (out.get(st, 0) + coef) % P
            return
        for (sf, c), v in parts[i].items():
            rec(i + 1, sufs + [sf], coords + [c], coef * v)
    rec(0, [], [], 1)
    return {k: v for k, v in out.items() if v}


# ---------------------------------------------------------------- data
def rel(x, y):
    return (x > y) - (x < y)


def levels(state):
    rskel, rco, bskel, bco, mk = state
    lv = []
    if rskel is not None:
        lv.append(('p', rskel[0]))
    if bskel is not None:
        lv.append(('q', bskel[0]))
    for i, l in enumerate(mk):
        lv.append(('l%d' % i, l))
    return lv


def keys(state):
    """red keys (index, value) of word coordinates, blue keys likewise."""
    rskel, rco, bskel, bco, mk = state
    rk = [(i, max(c[1])) for i, c in enumerate(rco) if c[0] == 'W' and c[1]]
    bk = [(i, min(c[1])) for i, c in enumerate(bco) if c[0] == 'W' and c[1]]
    return rk, bk


def data(state, skip_red=(), skip_blue=()):
    """full layer data: order of the levels, relation of every key to every
    level, relation of every red key to every blue key. Keys of the
    coordinates in skip_red / skip_blue are left out. Empty words and balls
    are recorded as such."""
    rskel, rco, bskel, bco, mk = state
    lv = levels(state)
    om = tuple(rel(x[1], y[1]) for x in lv for y in lv)
    rk, bk = keys(state)
    rk = [(i, v) for i, v in rk if i not in skip_red]
    bk = [(i, v) for i, v in bk if i not in skip_blue]
    shape = (tuple(c[0] + ('' if c[0] == 'B' else ('e' if not c[1] else 'n'))
                   for i, c in enumerate(rco) if i not in skip_red),
             tuple(c[0] + ('' if c[0] == 'B' else ('e' if not c[1] else 'n'))
                   for i, c in enumerate(bco) if i not in skip_blue))
    r = tuple((i, tuple(rel(v, l[1]) for l in lv)) for i, v in rk)
    b = tuple((i, tuple(rel(v, l[1]) for l in lv)) for i, v in bk)
    rb = tuple((i, k, rel(v, w)) for i, v in rk for k, w in bk)
    return (om, shape, r, b, rb)


def geq(d_new, d_old):
    """monotonicity: every entry of the new data is >= the old entry
    (red keys rise, blue keys fall), same order type and shape."""
    om1, sh1, r1, b1, rb1 = d_new
    om0, sh0, r0, b0, rb0 = d_old
    if om1 != om0 or sh1 != sh0:
        return False
    for (i, t1), (i0, t0) in zip(r1, r0):
        if any(x < y for x, y in zip(t1, t0)):
            return False
    for (i, t1), (i0, t0) in zip(b1, b0):
        if any(x > y for x, y in zip(t1, t0)):
            return False
    for (i, k, x), (i0, k0, y) in zip(rb1, rb0):
        if x < y:
            return False
    return True


# ---------------------------------------------------------------- states
def red_states(a, nonempty=True):
    """all red states (skeleton, coords) with word coordinates."""
    out = []
    if a == 1:
        for D in subsets(range(N)):
            if nonempty and not D:
                continue
            out.append((None, (('W', D),)))
    elif a == 2:
        for p in range(N):
            for pre in subsets(range(p)):
                for bit in (0, 1):
                    for E1 in subsets(range(p + 1, N)):
                        for E2 in subsets(range(p + 1, N)):
                            if nonempty and (not E1 or not E2):
                                continue
                            out.append(((p, pre, bit), (('W', E1), ('W', E2))))
    else:
        out.append((None, ()))
    return out


def blue_states(b, nonempty=True):
    out = []
    if b == 1:
        for E in subsets(range(N)):
            if nonempty and not E:
                continue
            out.append((None, (('W', E),)))
    elif b == 2:
        for q in range(N):
            for suf in subsets(range(q + 1, N)):
                for bit in (0, 1):
                    for E1 in subsets(range(q)):
                        for E2 in subsets(range(q)):
                            if nonempty and (not E1 or not E2):
                                continue
                            out.append(((q, suf, bit), (('W', E1), ('W', E2))))
    else:
        out.append((None, ()))
    return out
