"""Check 4 (Lemma 2.7 of the report: finite generation).

Independent of tstruct.py.  Positions are 0..m-1 with the natural order.
A word is a frozenset of positions.  For a random d-tuple t of red and
blue words with letters in [m], let Lam be the set of splits of the pairs of
distinct entries of one colour.  The proof of Lemma 2.7 builds a standard
embedding e : T_Lam -> T_m with e(t_0) = t, where t_0 is the tuple of the
traces t_i & Lam.  This script builds e exactly as in the proof and checks,
by the definition of R, that e is an embedding (colour preserving, injective,
and every comparison of two splits is preserved and reflected), and that
e(t_0) = t.
"""
import random
import sys
from itertools import combinations


def red_split(x, y):
    return min(x ^ y)


def blue_split(x, y):
    return max(x ^ y)


def split(c, x, y):
    return red_split(x, y) if c == 'r' else blue_split(x, y)


def all_words(P):
    P = sorted(P)
    out = []
    for r in range(len(P) + 1):
        for c in combinations(P, r):
            out.append(frozenset(c))
    return out


def build_e(t, m):
    """t: list of (colour, frozenset).  Returns (Lam, e) with e a dict on
    the leaves of T_Lam, built as in the proof of Lemma 2.7."""
    Lam = set()
    for (c1, w1), (c2, w2) in combinations(t, 2):
        if c1 == c2 and w1 != w2:
            Lam.add(split(c1, w1, w2))
    Lam = sorted(Lam)
    free = [p for p in range(m) if p not in Lam]
    e = {}
    for c in 'rb':
        ents = [w for (cc, w) in t if cc == c]
        for z in all_words(Lam):
            img = set(z)
            for p in free:
                if c == 'r':
                    node = frozenset(s for s in z if s < p)
                    match = [w for w in ents if frozenset(s for s in w if s in Lam and s < p) == node]
                else:
                    node = frozenset(s for s in z if s > p)
                    match = [w for w in ents if frozenset(s for s in w if s in Lam and s > p) == node]
                if match:
                    bits = set(p in w for w in match)
                    assert len(bits) == 1, "inconsistent column"  # the consistency step of the proof
                    if bits.pop():
                        img.add(p)
            e[(c, z)] = (c, frozenset(img))
    return Lam, e


def is_embedding(e):
    L = list(e)
    if len(set(e.values())) != len(L):
        return False
    prs = [(a, b) for a, b in combinations(L, 2) if a[0] == b[0]]
    lam = {pq: split(pq[0][0], pq[0][1], pq[1][1]) for pq in prs}
    lamf = {pq: split(pq[0][0], e[pq[0]][1], e[pq[1]][1]) for pq in prs}
    for p in prs:
        for q in prs:
            if (lam[p] <= lam[q]) != (lamf[p] <= lamf[q]):
                return False
    return True


def main():
    seed = int(sys.argv[1]) if len(sys.argv) > 1 else 1
    trials = int(sys.argv[2]) if len(sys.argv) > 2 else 400
    rng = random.Random(seed)
    ok = True
    maxlam = 0
    for _ in range(trials):
        m = rng.randint(1, 8)
        d = rng.randint(1, 6)
        t = []
        for _ in range(d):
            c = rng.choice('rb')
            w = frozenset(p for p in range(m) if rng.random() < 0.5)
            t.append((c, w))
        Lam, e = build_e(t, m)
        maxlam = max(maxlam, len(Lam))
        if len(Lam) > d - 1:
            ok = False
            print("bound fails", t)
        if not is_embedding(e):
            ok = False
            print("not an embedding", t)
        t0 = [(c, frozenset(s for s in w if s in Lam)) for (c, w) in t]
        if [e[x] for x in t0] != t:
            ok = False
            print("e(t0) != t", t)
    print(f"seed={seed} trials={trials} max|Lam|={maxlam} ->", "ALL OK" if ok else "FAILURE")


main()
