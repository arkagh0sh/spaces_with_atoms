"""Finite pieces T_S of the BHK structure T, embeddings, standard embeddings.

Positions (levels) are integers; their natural order is the order of Q.
A word is a bitmask: bit p set means position p is in the word.
A leaf is a pair (colour, mask) with colour 'r' or 'b'.
Red split  = min of the symmetric difference.
Blue split = max of the symmetric difference.
Pure Python 3, no packages.
"""
from itertools import combinations, product


def red_split(x, y):
    z = x ^ y
    return (z & -z).bit_length() - 1


def blue_split(x, y):
    return (x ^ y).bit_length() - 1


def split(c, x, y):
    return red_split(x, y) if c == 'r' else blue_split(x, y)


def words(S):
    """All words (bitmasks) with letters in the set S of positions."""
    S = sorted(S)
    out = []
    for bits in range(1 << len(S)):
        m = 0
        for i, p in enumerate(S):
            if bits >> i & 1:
                m |= 1 << p
        out.append(m)
    return out


def leaves(S):
    W = words(S)
    return [('r', w) for w in W] + [('b', w) for w in W]


def pairs_of(L):
    """Unordered pairs of distinct same-colour leaves."""
    out = []
    for i in range(len(L)):
        for j in range(i + 1, len(L)):
            if L[i][0] == L[j][0]:
                out.append((L[i], L[j]))
    return out


def lam(p):
    (c, x), (_, y) = p
    return split(c, x, y)


# ---------------------------------------------------------------------
# Brute-force embeddings T_A -> T_B (A, B finite position sets), by the
# definition: injective, colour preserving, and R preserved both ways,
# i.e. lam(p) <= lam(p')  <=>  lam(f p) <= lam(f p') for all pairs p, p'.
# ---------------------------------------------------------------------
def all_embeddings(A, B):
    LA = leaves(A)
    LB_r = [l for l in leaves(B) if l[0] == 'r']
    LB_b = [l for l in leaves(B) if l[0] == 'b']
    order = LA  # red first, then blue
    res = []
    img = {}

    def ok_new(a):
        # check all pair-comparisons that involve a and already mapped leaves
        mapped = [l for l in order if l in img]
        prs = pairs_of(mapped)
        newprs = [p for p in prs if a in p]
        for p in newprs:
            lp = lam(p)
            lfp = lam((img[p[0]], img[p[1]]))
            for q in prs:
                lq = lam(q)
                lfq = lam((img[q[0]], img[q[1]]))
                if (lp <= lq) != (lfp <= lfq):
                    return False
                if (lq <= lp) != (lfq <= lfp):
                    return False
        return True

    def rec(i, used):
        if i == len(order):
            res.append(dict(img))
            return
        a = order[i]
        cands = LB_r if a[0] == 'r' else LB_b
        for b in cands:
            if b in used:
                continue
            img[a] = b
            if ok_new(a):
                used.add(b)
                rec(i + 1, used)
                used.discard(b)
            del img[a]

    rec(0, set())
    return res


# ---------------------------------------------------------------------
# Standard embeddings T_A -> T_B with level map v (order embedding A->B):
#   e(x)(v(s)) = x(s);
#   red: e(x)(p) for p not in v(A) depends only on {s in x : v(s) < p};
#   blue: e(y)(p) for p not in v(A) depends only on {s in y : v(s) > p}.
# ---------------------------------------------------------------------
def order_embeddings(A, B):
    A = sorted(A)
    B = sorted(B)
    for img in combinations(B, len(A)):
        yield dict(zip(A, img))


def standard_embeddings(A, B, vfilter=None):
    """Yield (v, emap) with emap a dict leaf -> leaf."""
    A = sorted(A)
    B = sorted(B)
    for v in order_embeddings(A, B):
        if vfilter is not None and not vfilter(v):
            continue
        vimg = set(v.values())
        free = [p for p in B if p not in vimg]
        # for each free p: red nodes = subsets of A_below, blue = subsets of A_above
        slots = []
        for p in free:
            below = [s for s in A if v[s] < p]
            above = [s for s in A if v[s] > p]
            for sub in range(1 << len(below)):
                slots.append(('r', p, sub))
            for sub in range(1 << len(above)):
                slots.append(('b', p, sub))
        for bits in product((0, 1), repeat=len(slots)):
            seg = dict(zip(slots, bits))
            emap = {}
            for c in 'rb':
                for x in words(A):
                    m = 0
                    for s in A:
                        if x >> s & 1:
                            m |= 1 << v[s]
                    for p in free:
                        if c == 'r':
                            sub_list = [s for s in A if v[s] < p]
                        else:
                            sub_list = [s for s in A if v[s] > p]
                        key = 0
                        for i, s in enumerate(sub_list):
                            if x >> s & 1:
                                key |= 1 << i
                        if seg[(c, p, key)]:
                            m |= 1 << p
                    emap[(c, x)] = (c, m)
            yield v, emap


def lex_less(c, x, y):
    """Red lex: first difference (min) lies in y.  Blue lex: last difference (max) lies in y."""
    if x == y:
        return False
    s = split(c, x, y)
    return bool(y >> s & 1)


def is_lex_preserving(emap):
    ks = list(emap)
    for a in ks:
        for b in ks:
            if a[0] == b[0] and a != b:
                if lex_less(a[0], a[1], b[1]) != lex_less(a[0], emap[a][1], emap[b][1]):
                    return False
    return True


def automorphisms(A):
    return all_embeddings(A, A)


def compose(e2, e1):
    return {a: e2[e1[a]] for a in e1}


def freeze(emap):
    return tuple(sorted(emap.items()))
