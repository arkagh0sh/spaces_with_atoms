# 18. The C-relation at every level: synthesis

A = (L; C, <) is the convexly ordered binary branching C-relation, G = Aut(A), and T is the set of its leaves and nodes. A finite set X ⊆ T is *closed* if the meet of any two incomparable elements of X is in X. This file summarises the work that settles rows 60 and 64 of `12-sorts.md` and Section 5, item 2 of `14-acl.md`.

**Sources.**
- [18a] `18a-crel-main-step.md`: the main step. Check [18a-c] = `18a-crel-main-step-check.md`: no error; three gaps, closed; seven nits. The repairs are in [18a].
- [18b] `18b-crel-coding.md`: the coding by leaves and nodes, and the relevant orbits at level 3. It has no check file.
- [18c] `18c-crel-computations.md`: finite tests. Nobody has reviewed the programs. The commands `relations 2`, `relations 3`, `relations 4`, `span 3 6 6` and `controls` were run again. `moves` and `level 3` were run again with new seeds. There was no failure.

## Results

| # | claim | status | where |
|---|---|---|---|
| 1 | W = W^eq for every d, every field F and every equivariant W ⊆ Lin_F binom(A, d) | PROVED and checked | [18a] Thm. 6.2 |
| 2 | BLin^eq_F(I) = Cog^ex_F(I) for every relevant orbit I with at least two elements. The alternating sums of shifts span this space | PROVED and checked | [18a] Thm. 5.1, 6.2 |
| 3 | Every open subgroup of G is G_X for a unique finite closed X ⊆ T | PROVED and checked; two proofs | [18a] Thm. 6.1; [18b] Thm. 5.2 |
| 4 | The G-invariant equivalence relations on the orbit of a closed X are the relations "same X'", X' ⊆ X closed | PROVED; COMPUTED for sets of d ≤ 4 leaves | [18b] Thm. 6.1; [18c] §2 |
| 5 | G_{X_1} and G_{X_2} generate G_{X_1 ∩ X_2} for finite closed X_1, X_2 | PROVED | [18b] Thm. 4.1 |
| 6 | At level 3 there are 22 closed subsets for each type of triple, and 22 isomorphism types of relevant orbits; 16 of them are new | PROVED; COMPUTED | [18b] Prop. 7.1; [18c] §2 |
| 7 | T as a structure has EI, and W = W^eq = Ŵ^cl at every d | PROVED; the part W = W^eq is R3 of [18a-c] | [18a] Rem. 6.4 |
| 8 | Problem 5.2 of `11-imaginaries.md` for the blow-ups C_d[Q], d ≥ 1 | PROVED with the claim of [11] Rem. 3.8, which [18a-c] §7 reads and finds correct | [18a] Cor. 6.3 |

No proof uses the Ramsey property. The proofs use the convex order, since G must preserve the two sides of a node. For the C-relation with a generic order in place of the convex order, [18a-c] §9.1 proves W ≠ W^eq for some W at d = 2 in characteristic 2. This counterexample has no second check.

## Open

1. Nodes with three or more branches (row 62 of `12-sorts.md`). The two moves at an empty node use that a node has exactly two sides.
2. Conjecture 5.1 and Problem 5.2 of `11-imaginaries.md` in general.
3. A general form of the common choice of [18a] Lemma 4.1: one new element that has the same relation to all given elements on one side of its parent.
