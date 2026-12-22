"""A blue polluter with a red key as the label: the mirror of [fpmix] Example 2.1 (round 5, thm51).
One red leaf (a = 1, its key is the label), two blue leaves with the blue split 0 (ball A' = blue words containing 0,
ball B' = the others; blue letters < 0). Blue coordinate 1 has its key equal to the red key (signed kind); blue coordinate 2
has a key above the red key (deep kind). Gamma_b = Z/2.
u = 2 [sw: B' has blue coordinate 1 with {-18}, A' has blue coordinate 2 with {-14,-12,-6,-4}, red key -18]
  - 2 [id: A' has blue coordinate 1 with {-16,-6}, B' has blue coordinate 2 with {-2}, red key -16].
Usage (from this directory; it imports mixedgen): python3 ex_blue.py"""
import random
import mixedgen as mg

NEG = -mg.INF
A = (frozenset([0]), 0)
B = (frozenset(), 0)
sw = (((frozenset(), NEG, frozenset([-18])),),
      ((frozenset(), 0, frozenset([-18])), (frozenset([0]), 0, frozenset([-14, -12, -6, -4]))), ())
idt = (((frozenset(), NEG, frozenset([-16])),),
       ((frozenset([0]), 0, frozenset([-16, -6])), (frozenset(), 0, frozenset([-2]))), ())
u = {sw: 2, idt: -2}
beta = mg.typ(sw)
assert mg.typ(idt) == beta
print('blue kinds sw:', [mg.blue_signed(sw, i) for i in range(2)], ' id:', [mg.blue_signed(idt, i) for i in range(2)])
for order in ('BR', 'BRfix', 'BRfixrev'):
    ops, target, s0, status = mg.isolate(u, beta, order, random.Random(0))
    uex, uexs = mg.exact_parts(u, target, s0)
    rest = {s: c for s, c in u.items() if s not in uex}
    r1 = mg.apply_ops(ops, rest, beta)
    r3 = mg.apply_ops(ops, uexs, beta)
    print(order, status, 'ops', [(o[0], str(o[1]), sorted(o[2])) for o in ops])
    print('   P(u - u_ex) =', {(tuple(tuple(sorted(F)) for (_, _, F) in s[1]), max(s[0][0][2])): c for s, c in r1.items()})
    print('   P(u_ex*) != 0:', bool(r3))
