"""[fpmix] Example 2.1 run through the engine of mixedgen.py (a = 2, b = 0, one marker).
Usage: python3 ex21_engine.py   (run from this directory; it imports mixedgen)"""
import random
import mixedgen as mg

A = (frozenset([0]), 0)
B = (frozenset(), 0)
sw = (((frozenset(), 0, frozenset([18])), (frozenset([0]), 0, frozenset([4, 6, 12, 14]))), (), (18,))
idt = (((frozenset([0]), 0, frozenset([6, 16])), (frozenset(), 0, frozenset([2]))), (), (16,))
u = {sw: 2, idt: -2}
beta = mg.typ(sw)
assert mg.typ(idt) == beta
for order in ('BR', 'BRfix', 'BRfixrev'):
    ops, target, s0, status = mg.isolate(u, beta, order, random.Random(0))
    uex, uexs = mg.exact_parts(u, target, s0)
    rest = {s: c for s, c in u.items() if s not in uex}
    r1 = mg.apply_ops(ops, rest, beta)
    r3 = mg.apply_ops(ops, uexs, beta)
    print(order, status, 'ops', [(o[0], str(o[1]), sorted(o[2])) for o in ops])
    print('   P(u - u_ex) =', {(tuple(tuple(sorted(E)) for (_, _, E) in s[0]), s[2]): c for s, c in r1.items()})
    print('   P(u_ex*) != 0:', bool(r3))
