"""Check 1 (Lemma 3.2 and Lemma 3.3 of the report).

For small k <= n:
 (a) every embedding T_k -> T_n (brute force, by the definition of R)
     factors uniquely as (standard embedding) o (automorphism of T_k);
 (b) the standard embeddings are exactly the lex-preserving embeddings;
 (c) |Aut(T_k)| = 2^(2(2^k - 1)).
"""
import sys
import time
from tstruct import (all_embeddings, standard_embeddings, automorphisms,
                     compose, freeze, is_lex_preserving)

cases = [(0, 0), (0, 1), (0, 2), (1, 1), (1, 2), (1, 3), (2, 2), (2, 3)]
if len(sys.argv) > 1 and sys.argv[1] == 'big':
    cases += [(3, 3), (1, 4)]

allok = True
for k, n in cases:
    t0 = time.time()
    A = list(range(k))
    B = list(range(n))
    emb = all_embeddings(A, B)
    std = [e for (v, e) in standard_embeddings(A, B)]
    aut = automorphisms(A)
    embset = set(freeze(e) for e in emb)
    stdset = set(freeze(e) for e in std)
    ok_aut = (len(aut) == 2 ** (2 * (2 ** k - 1)))
    ok_std_in = stdset <= embset and len(stdset) == len(std)
    lexset = set(freeze(e) for e in emb if is_lex_preserving(e))
    ok_lex = (lexset == stdset)
    # unique factorisation
    prods = {}
    for s in std:
        for a in aut:
            prods.setdefault(freeze(compose(s, a)), 0)
            prods[freeze(compose(s, a))] += 1
    ok_fac = (set(prods) == embset) and all(c == 1 for c in prods.values())
    ok_count = (len(emb) == len(aut) * len(std))
    ok = ok_aut and ok_std_in and ok_lex and ok_fac and ok_count
    allok &= ok
    print(f"k={k} n={n}: |Emb|={len(emb)} |Aut(T_k)|={len(aut)} |Std|={len(std)} "
          f"aut_ok={ok_aut} std_subset={ok_std_in} std==lex={ok_lex} "
          f"unique_factorisation={ok_fac} count={ok_count}  ({time.time()-t0:.1f}s)")
print("ALL OK" if allok else "FAILURE")
