"""Check 2 (Lemma 3.4 and Lemma 3.5 of the report).

C' = lex-ordered T_n with standard (= lex-preserving) embeddings.
For f in Std(T_k, T_n) define the code word enc(f) of length n:
  position u(j)        -> marker ('m', j)
  free position p      -> ('g', j, red column, blue column), where j = gap index,
                          red column  = bits of the 2^j red nodes (prefixes),
                          blue column = bits of the 2^(k-j) blue nodes (suffixes).
(a) enc is injective on Std(T_k, T_n).
(b) f <= f' in |C'_x| (f' = h o f for some h in Std(T_n, T_m))
    iff enc(f) is a scattered subword of enc(f') (equal letters).
(c) The order  key(f) = (red code read from the bottom, blue code read from the top)
    is compatible with post-composition: f < f' => g f < g f'.
(d) The naive order (combined columns read from the bottom) is NOT compatible.
"""
import time
from tstruct import standard_embeddings, words, compose, freeze


def data(k, n):
    """List of (v, emap) for Std(T_k, T_n) with k levels 0..k-1, n levels 0..n-1."""
    return list(standard_embeddings(list(range(k)), list(range(n))))


def enc(k, n, v, e):
    u = [v[s] for s in range(k)]
    out = []
    for p in range(n):
        if p in u:
            out.append(('m', u.index(p)))
            continue
        j = sum(1 for q in u if q < p)
        red = []
        for pre in range(1 << j):
            x = pre  # any red word with this prefix on levels 0..j-1
            red.append(e[('r', x)][1] >> p & 1)
        blue = []
        for suf in range(1 << (k - j)):
            y = suf << j  # blue word with this suffix on levels j..k-1
            blue.append(e[('b', y)][1] >> p & 1)
        out.append(('g', j, tuple(red), tuple(blue)))
    return tuple(out)


def red_code(k, n, v, e):
    c = enc(k, n, v, e)
    return tuple(l if l[0] == 'm' else (l[0], l[1], l[2]) for l in c)


def blue_code(k, n, v, e):
    c = enc(k, n, v, e)
    return tuple(l if l[0] == 'm' else (l[0], l[1], l[3]) for l in c)


def key(k, n, v, e):
    return (red_code(k, n, v, e), tuple(reversed(blue_code(k, n, v, e))))


def naive_key(k, n, v, e):
    return enc(k, n, v, e)


def is_subword(s, t):
    it = iter(t)
    return all(any(a == b for b in it) for a in s)


def level_map_of(k, emap):
    # recover the level map from images of red words 0 and {s}
    v = {}
    for s in range(k):
        a = emap[('r', 0)][1]
        b = emap[('r', 1 << s)][1]
        z = a ^ b
        v[s] = (z & -z).bit_length() - 1
    return v


ok_all = True
for (k, n, m) in [(0, 1, 2), (0, 2, 3), (1, 1, 3), (1, 2, 3), (1, 2, 4), (2, 2, 3), (2, 3, 4), (0, 2, 4)]:
    t0 = time.time()
    Dkn = data(k, n)
    Dkm = data(k, m)
    Dnm = data(n, m)
    # (a) injectivity
    encs = [enc(k, n, v, e) for v, e in Dkn]
    ok_a = len(set(encs)) == len(encs)
    encs_m = {freeze(e): enc(k, m, v, e) for v, e in Dkm}
    ok_a &= len(set(encs_m.values())) == len(encs_m)
    # (b) poset
    ok_b = True
    nb = 0
    for v, e in Dkn:
        reach = set()
        for w, h in Dnm:
            reach.add(freeze(compose(h, e)))
        ce = enc(k, n, v, e)
        for v2, e2 in Dkm:
            lhs = freeze(e2) in reach
            rhs = is_subword(ce, enc(k, m, v2, e2))
            nb += 1
            if lhs != rhs:
                ok_b = False
    # (c) admissible order, (d) naive order
    ok_c = True
    naive_viol = 0
    keys = {freeze(e): key(k, n, v, e) for v, e in Dkn}
    ok_c &= len(set(keys.values())) == len(keys)
    for v1, f1 in Dkn:
        for v2, f2 in Dkn:
            if f1 == f2:
                continue
            k1, k2 = key(k, n, v1, f1), key(k, n, v2, f2)
            nk1, nk2 = naive_key(k, n, v1, f1), naive_key(k, n, v2, f2)
            for w, g in Dnm:
                g1, g2 = compose(g, f1), compose(g, f2)
                vg1, vg2 = level_map_of(k, g1), level_map_of(k, g2)
                K1, K2 = key(k, m, vg1, g1), key(k, m, vg2, g2)
                if (k1 < k2) != (K1 < K2):
                    ok_c = False
                NK1, NK2 = naive_key(k, m, vg1, g1), naive_key(k, m, vg2, g2)
                if (nk1 < nk2) != (NK1 < NK2):
                    naive_viol += 1
    ok = ok_a and ok_b and ok_c
    ok_all &= ok
    print(f"k={k} n={n} m={m}: |Std(k,n)|={len(Dkn)} |Std(k,m)|={len(Dkm)} |Std(n,m)|={len(Dnm)} "
          f"enc_injective={ok_a} poset==subword={ok_b} ({nb} pairs) admissible={ok_c} "
          f"naive_violations={naive_viol}  ({time.time()-t0:.1f}s)")
print("ALL OK" if ok_all else "FAILURE")
