"""Check of the isolation identity (*) in Theorem 3.5 of flrall.md (Steps 1-2).

Pure Python 3, exact integers.  Usage: python3 -I fdm_check.py [seed] [trials]

Atoms are words (frozensets of integer positions).  A gap ball at a level l is
represented by a word below l (Step 0 precision).  A vector is a dict
{(word_1, ..., word_a, markers): coefficient}.

Case A (Gamma = 1): a = 2, leaves y1, y2 with split q = 10, one marker l.
  leaf 1 is a deep leaf ("top"): its E_1 lies above max(q, l);
  leaf 2 is a gap ball below the marker l: E_2 lies in (q, l), word read below l.
  Different terms use different markers l in (q+?, ...) with the same pattern.
Case B (Gamma = Z/2): a = 2, cherry y1, y2 with split q = 10, marker l < q;
  both leaves are deep leaves; terms on both skeleta s_0 and s_0.sigma.

For random u, the program runs the procedure of Step 2 and compares P u with
+- sum_sigma (C.sigma) tensor m_sigma, where m_sigma is read off from u.
"""
import random
import sys
from itertools import combinations


def subsets(s):
    s = sorted(s)
    for k in range(len(s) + 1):
        for c in combinations(s, k):
            yield frozenset(c)


def h_vec(prefix, E):
    """h_E relative to prefix: sum_{S subset E} (-1)^|S| [prefix u S]."""
    return {prefix | S: (-1) ** len(S) for S in subsets(E)}


def flip_word(w, j, pi):
    if frozenset(x for x in w if x < j) == pi:
        return w ^ frozenset([j])
    return w


def add(d, k, c):
    v = d.get(k, 0) + c
    if v:
        d[k] = v
    elif k in d:
        del d[k]


def apply_flip(u, j, pi, kinds):
    """Flip at level j with prefix pi on every atom; kinds[i] = ('leaf',) or
    ('ball', marker_index): a ball at level l is fixed by flips at j >= l."""
    out = {}
    for key, c in u.items():
        words, L = key[:-1], key[-1]
        new = []
        for i, w in enumerate(words):
            if kinds[i][0] == 'ball' and j >= L[kinds[i][1]]:
                new.append(w)
            else:
                new.append(flip_word(w, j, pi))
        add(out, tuple(new) + (L,), c)
    return out


def minus(u, v):
    out = dict(u)
    for k, c in v.items():
        add(out, k, -c)
    return out


def tensor_terms(prefixes, Es, L, coeff):
    out = {}
    vecs = [h_vec(p, E) for p, E in zip(prefixes, Es)]

    def rec(i, words, c):
        if i == len(vecs):
            add(out, tuple(words) + (L,), coeff * c)
            return
        for w, cw in vecs[i].items():
            rec(i + 1, words + [w], c * cw)
    rec(0, [], 1)
    return out


def isolate(terms, prefixes, kinds, upper_of):
    """terms: list of (perm, Es, L, coeff), perm in {(0,1),(1,0)} gives the
    position of ball k.  Returns (P u, expected)."""
    u = {}
    for perm, Es, L, cf in terms:
        pre = [prefixes[perm[i]] for i in range(len(perm))]
        for k, c in tensor_terms(pre, Es, L, cf).items():
            add(u, k, c)
    cur = list(terms)
    v = u
    a = len(prefixes)
    ts, pis = [], []
    for b in range(a):  # ball b
        def E_at(t):
            perm, Es = t[0], t[1]
            return Es[perm.index(b)]
        Mb = max(max(E_at(t)) for t in cur)
        cands = [E_at(t) for t in cur if max(E_at(t)) == Mb]
        pib = max(cands, key=len)
        while any(c > pib for c in cands):
            pib = [c for c in cands if c > pib][0]
        if NEGATIVE:  # control: take a minimal set instead of a maximal one
            pib = min(cands, key=len)
        tb = Mb + 1
        lim = min(upper_of(b, t[2], Mb) for t in cur)
        assert tb < lim
        phi_pi = prefixes[b] | pib
        v = minus(apply_flip(v, tb, phi_pi, kinds), v)
        cur = [t for t in cur if E_at(t) == pib]
        ts.append(tb)
        pis.append(pib)
    # expected: sign * sum_sigma (C.sigma) tensor m_sigma
    sign = 1
    for b in range(a):
        sign *= -((-1) ** len(pis[b]))
    exp = {}
    for perm, Es, L, cf in cur:
        r = []
        for i in range(a):
            b = perm[i]
            base = prefixes[b] | pis[b]
            r.append({base: 1, base | frozenset([ts[b]]): -1})
        for w0, c0 in r[0].items():
            for w1, c1 in r[1].items():
                add(exp, (w0, w1, L), sign * cf * c0 * c1)
    return v, exp


def rand_E(rng, lo, hi, k):
    # even positions strictly between lo and hi; fresh twin levels are odd
    pool = [x for x in range(lo + 1, hi) if x % 2 == 0]
    n = rng.randint(1, min(k, len(pool)))
    return frozenset(rng.sample(pool, n))


def case_A(rng):
    # y1 = {10} u ..., y2 = {} u ...: split q = 10.  marker l in {40, 50, 60}.
    q = 10
    prefixes = [frozenset([4, 10]), frozenset([4])]
    kinds = [('leaf',), ('ball', 0)]
    terms = []
    for _ in range(rng.randint(1, 6)):
        l = rng.choice([40, 50, 60])
        E1 = rand_E(rng, l, l + 40, 3)        # leaf 1 top: above l (l = max)
        E2 = rand_E(rng, q, l, 3)             # gap ball below l, above q
        terms.append(((0, 1), (E1, E2), (l,), rng.randint(-3, 3) or 1))

    def upper(b, L, M):
        # next relevant level above M for this term (relevant: q, l)
        above = [x for x in (q, L[0]) if x > M]
        return min(above) if above else 10 ** 6
    return terms, prefixes, kinds, upper


def case_B(rng):
    # cherry: y1, y2 split q = 10, marker l = 5 < q; both leaves deep (top).
    prefixes = [frozenset([4]), frozenset([4, 10])]
    kinds = [('leaf',), ('leaf',)]
    terms = []
    for _ in range(rng.randint(1, 6)):
        perm = rng.choice([(0, 1), (1, 0)])
        E1 = rand_E(rng, 10, 40, 3)
        E2 = rand_E(rng, 10, 40, 3)
        terms.append((perm, (E1, E2), (5,), rng.randint(-3, 3) or 1))

    def upper(b, L, M):
        return 10 ** 6
    return terms, prefixes, kinds, upper


def merge(terms):
    d = {}
    for perm, Es, L, cf in terms:
        k = (perm, Es, L)
        d[k] = d.get(k, 0) + cf
    return [(k[0], k[1], k[2], c) for k, c in d.items() if c]


NEGATIVE = False


def main():
    global NEGATIVE
    if '--negative' in sys.argv:
        NEGATIVE = True
        sys.argv.remove('--negative')
    seed = int(sys.argv[1]) if len(sys.argv) > 1 else 1
    trials = int(sys.argv[2]) if len(sys.argv) > 2 else 300
    rng = random.Random(seed)
    for name, maker in (('A (gap ball below a marker, Gamma = 1)', case_A),
                        ('B (cherry, Gamma = Z/2)', case_B)):
        bad = 0
        done = 0
        for _ in range(trials):
            terms, prefixes, kinds, upper = maker(rng)
            terms = merge(terms)
            if not terms:
                continue
            v, exp = isolate(terms, prefixes, kinds, upper)
            done += 1
            if v != exp or not v:
                bad += 1
        print(name, 'trials', done, 'mismatches', bad)


if __name__ == '__main__':
    main()


# ---------------------------------------------------------------------------
# Case C: signed ball at a marker level (char != 2), computed in the piece.
# Leaves y1, y2 with split q = 10, prefixes {4, 10} and {4}; one marker l.
# Leaf 1 is a deep leaf (max E_1 > l); leaf 2 is a signed ball at l
# (max E_2 = l).  Vectors are kept in the h-basis; after each flip the
# result is projected to the piece (terms of other positions are 0).

PRE = (frozenset([4, 10]), frozenset([4]))


def word_to_h(prefix, w):
    S = w - prefix
    return {T: (-1) ** len(T) for T in subsets(S)}


def h_to_words(prefix, E):
    return h_vec(prefix, E)


def in_piece(E1, E2, l):
    return bool(E1) and bool(E2) and max(E1) > l and max(E2) == l


def to_piece(wordvec):
    """word tensors -> h-basis tensors in the piece."""
    out = {}
    for (w1, w2, L), c in wordvec.items():
        for T1, c1 in word_to_h(PRE[0], w1).items():
            for T2, c2 in word_to_h(PRE[1], w2).items():
                if in_piece(T1, T2, L[0]):
                    add(out, (T1, T2, L), c * c1 * c2)
    return out


def to_words(hvec):
    out = {}
    for (E1, E2, L), c in hvec.items():
        for w1, c1 in h_to_words(PRE[0], E1).items():
            for w2, c2 in h_to_words(PRE[1], E2).items():
                add(out, (w1, w2, L), c * c1 * c2)
    return out


def flip_vec(wordvec, j, pi):
    out = {}
    for (w1, w2, L), c in wordvec.items():
        add(out, (flip_word(w1, j, pi), flip_word(w2, j, pi), L), c)
    return out


def case_C(rng, negative=False):
    u = {}
    for _ in range(rng.randint(1, 6)):
        l = rng.choice([40, 50, 60])
        E1 = rand_E(rng, l, l + 40, 3)
        if negative:  # small pool, so that nested candidates are common
            E2 = frozenset(rng.sample([12, 14], rng.randint(0, 2))) | frozenset([l])
        else:
            E2 = rand_E(rng, 10, l, 2) | frozenset([l])
        add(u, (E1, E2, (l,)), rng.randint(-3, 3) or 1)
    if not u:
        return None
    v = u
    # ball 0: deep leaf, fresh level above everything
    M0 = max(max(k[0]) for k in v)
    c0 = [k[0] for k in v if max(k[0]) == M0]
    p0 = max(c0, key=len)
    while any(c > p0 for c in c0):
        p0 = [c for c in c0 if c > p0][0]
    t0 = M0 + 1
    v = to_piece(minus(flip_vec(to_words(v), t0, PRE[0] | p0), to_words(v)))
    # ball 1: signed ball; flip at the level M1 itself
    M1 = max(max(k[1]) for k in u if k[0] == p0)
    c1 = [k[1] for k in u if k[0] == p0 and max(k[1]) == M1]
    p1 = max(c1, key=len)
    while any(c > p1 for c in c1):
        p1 = [c for c in c1 if c > p1][0]
    if negative:
        p1 = min(c1, key=len)
    P1 = PRE[1] | (p1 - frozenset([M1]))
    w = to_words(v)
    v = to_piece(minus(flip_vec(w, M1, P1), w))
    # expected
    sign = -((-1) ** len(p0)) * (-2) * ((-1) ** (len(p1) - 1))
    exp_words = {}
    b0 = PRE[0] | p0
    for (E1, E2, L), c in u.items():
        if E1 == p0 and E2 == p1:
            for x0, s0 in ((b0, 1), (b0 | frozenset([t0]), -1)):
                for x1, s1 in ((P1, 1), (P1 | frozenset([M1]), -1)):
                    add(exp_words, (x0, x1, L), sign * c * s0 * s1)
    return v, to_piece(exp_words)


def main_C():
    seed = int(sys.argv[1]) if len(sys.argv) > 1 else 1
    trials = int(sys.argv[2]) if len(sys.argv) > 2 else 300
    rng = random.Random(seed + 1000)
    bad = done = 0
    for _ in range(trials):
        r = case_C(rng, NEGATIVE)
        if r is None:
            continue
        v, exp = r
        done += 1
        if v != exp or not v:
            bad += 1
    print('C (signed ball at a marker, in the piece)', 'trials', done,
          'mismatches', bad)


if __name__ == '__main__':
    main_C()
