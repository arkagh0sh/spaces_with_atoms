"""[fpmix] Example 2.1 tensored with a fixed deep blue part (a = 2, b = 2, one marker): the red-phase order still matters
when b >= 1. Blue part: two blue leaves with the blue split -80 and the words {-100}, {-90} (deep kind, below all red data),
the same in both terms. Usage: python3 ex21_blue.py   (run from this directory; it imports mixedgen)"""
import random
import mixedgen as mg

blue = ((frozenset(), -80, frozenset([-100])), (frozenset([-80]), -80, frozenset([-90])))
sw = (((frozenset(), 0, frozenset([18])), (frozenset([0]), 0, frozenset([4, 6, 12, 14]))), blue, (18,))
idt = (((frozenset([0]), 0, frozenset([6, 16])), (frozenset(), 0, frozenset([2]))), blue, (16,))
u = {sw: 2, idt: -2}
beta = mg.typ(sw)
assert mg.typ(idt) == beta
for order in ('BR', 'RB', 'BRfixR', 'BRfixrev', 'BRfixB'):
    ops, target, s0, status = mg.isolate(u, beta, order, random.Random(0))
    uex, uexs = mg.exact_parts(u, target, s0)
    rest = {s: c for s, c in u.items() if s not in uex}
    r1 = mg.apply_ops(ops, rest, beta)
    r3 = mg.apply_ops(ops, uexs, beta)
    print(order, status, 'red ops', [(str(o[1]), sorted(o[2])) for o in ops if o[0] == 'r'])
    print('   P(u - u_ex) =', {(tuple(tuple(sorted(E)) for (_, _, E) in s[0]), s[2]): c for s, c in r1.items()})
    print('   P(u_ex*) != 0:', bool(r3))
