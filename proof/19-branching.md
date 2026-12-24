# 19. C-relations with more branches: synthesis

This file extends `18-crel.md` from binary trees to trees with more branches. It summarises the work that settles row 62 of `12-sorts.md`. There are two families.

- **A_k**, for a finite k ≥ 2: the leaves of the dense tree in which every node has exactly k branches. G = Aut(A_k) preserves the numbers 1 < … < k of the branches at each node.
- **A_∞**: the generic convexly ordered C-relation. Every node has infinitely many branches, and their order is isomorphic to (ℚ, <).

T is the set of the leaves, the nodes and the branches. In A_k, a branch is defined by its node, and a *closed* set is a finite set of leaves and nodes that is closed under meets. In A_∞, a branch is an element of its own. There, a finite set X ⊆ T is *closed* if it contains the node of each of its branches, the meet of any two incomparable elements, and the branch of n that contains y for all y, n ∈ X with y below n.

**Sources.**
- [19a] `19a-branching-main-step.md`: the proofs. Check [19a-c] = `19a-branching-main-step-check.md`: no error and no gap in the proofs of the main theorems. In the comparison with other results (Section 9) it finds one false statement and three gaps. It also finds four nits. The repairs are in [19a].
- [19b] `19b-branching-computations.md`: finite tests and two short lemmas. It has no check file, and nobody has reviewed the programs. Many of the commands, for each of the three claims and the controls, were run again, with new seeds for most of the random tests. There was no failure. The run for A_3 with all Y of 6 elements (906 s) was not run again.

## Results

| # | claim | status | where |
|---|---|---|---|
| 1 | W = W^eq for A_k and A_∞, for every d, every field F and every equivariant W ⊆ Lin_F binom(A, d) | PROVED and checked | [19a] Thm. 6.4 |
| 2 | BLin^eq_F(I) = Cog^ex_F(I) for every relevant orbit I with at least two elements. The alternating sums of shifts span this space | PROVED and checked | [19a] Thm. 5.1, 6.4 |
| 3 | Every open subgroup of G is G_X for a unique finite closed X ⊆ T. So every imaginary is interdefinable with a unique finite closed set | PROVED and checked | [19a] Thm. 6.3, Rem. 6.5 |
| 3a | The G-invariant equivalence relations on the orbit of the closure X of d leaves are the relations "same X'", X' ⊆ X closed | PROVED (it follows from claim 3); COMPUTED for A_3 and A_∞ at d ≤ 3 and for A_4 at d = 2, by two programs | [19a] §11; [19b] §2 |
| 4 | The number of relevant orbits with at least two elements at d = 1, 2, 3 is 1, 8, 72 for A_3 and 1, 8, 51 for A_∞ | PROVED; COMPUTED | [19a] §7.2 |
| 5 | W ≠ Ŵ for some W at a level d ≤ 2, for every k, for A_∞ and for every field | PROVED and checked | [19a] §9.4 |
| 6 | The age of A_∞ is the class of all finite convexly ordered C-relations. This class is a Ramsey class | PROVED and checked; the second part is CITED: H. Lee, arXiv:2610.18402, Thm. 6.7 | [19a] Lemma 1.2 |
| 7 | Without an order, BLin^eq_F(I) ≠ Cog^ex_F(I) for the 2-sets of leaves, for every k, for A_∞ and for every field | PROVED and checked | [19a] Prop. 9.1 |
| 8 | Let the branches of each node of A_∞ carry an equivalence relation with two dense classes without names. Then claim 3 is false | PROVED in [19a-c]; no second check | [19a-c] §8.2 |

No proof uses the Ramsey property.

## What is new in the proof

1. *A node n with no occupied branch in X.* For k = 2 the proof uses two moves, one for each side. For m ≥ 3 occupied branches in D, no product of two moves works in A_k ([19b] Lemma 5.1). [19a] uses a family of 2m copies, with the nodes n ≺ q ≺ w_2 ≺ … ≺ w_m on one path (family (F3)). [12d] Remark 4.4 sketches a product with one move for each branch. The products of [19b] §3 have this form, and they work in every tested case, but [19a] does not use them.
2. *An empty branch b that is the only branch of its node n in X* (A_∞ only). A closed set can lie inside b and miss n. A family of 4 copies moves b to a neighbour, and it moves n away and back (family (F5)). In the proof of claim 3, n and b are removed together.
3. *Common choice of the shifts.* The new element next to the parent of a generator serves all elements of a finite set at the same time, as in [18a] Lemma 4.1. [19a] puts the new branch on the same side of every empty branch. For mixed sides a common choice does not exist in general ([19b] Lemma 4.2).

## Where the proof uses the hypotheses

G must preserve the order of the branches of a node (row 7), and the branches must have no other invariant structure (row 8). The tree must be dense, so that a new node exists on every edge. In A_∞ a new branch must exist on each side of a given branch.

## Open

1. The structure of row 8: does W = W^eq hold there? The two classes at a node define each other, so (D1) fails at d = 2. SETTLED later: `20-two-classes.md`, Theorem A (PROVED and checked). For d ≥ 2, W = W^eq holds for every W if and only if char F ≠ 2. For d ≤ 1 it holds over every field. Three or more unnamed classes are OPEN.
2. The analogues of [18a] Remarks 5.3, 6.4 and Corollary 6.3 for more branches: finite sets of parameters, T as a structure, and blow-ups.
3. The Ramsey property of the age of A_k for k ≥ 3. No result here needs it.
4. Conjecture 5.1 and Problem 5.2 of `11-imaginaries.md` in general.
