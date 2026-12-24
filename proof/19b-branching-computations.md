# 19b. Trees with three or more branches: adversarial computations

This report belongs to the work on `experiment.tex` ("the note"). It tests three claims about C-relations with more than two branches at a node. The computations are exact and finite. The aim is to refute the claims. References: [11c] is `proof/11c-imaginaries-reconstruction.md`, [12d] is `proof/12d-sorts-refuter.md`, [18a] is `proof/18a-crel-main-step.md`, [18c] is `proof/18c-crel-computations.md`. [Ev] is D. M. Evans, *Permutation modules for Ramsey structures*, arXiv:2603.29606, cited through [12d]. I did not read [Ev] again.

**Status marks.** COMPUTED: a program checks a finite statement exactly; the scope is given. "Random" means a random sample; a random test is not a proof. PROVED: this file gives a short complete proof. CITED: the statement is at the place given. REFUTED, NOT DECIDED: as usual.

**Status of this file.** Finished (one run). Nobody has checked it. I did not read `19a-branching-main-step.md`.

**Programs.** `experiments/local-coefficients/examples/crel19b_tests.rs` (main program) and `experiments/local-coefficients/examples/crel19b_crosscheck.rs` (second implementation; it shares no code with the first program).

**Structures.**
- *K_k* (modes `k3`, `k4`): the leaves of the dense tree in which every node has exactly k branches. The group G preserves the index 1, …, k of each branch. A *closed set* is a finite set of leaves and nodes that is closed under meets.
- *INF* (mode `inf`): the generic convexly ordered C-relation. Every node has infinitely many branches, ordered like the rationals. A branch is an element of its own. The *closed sets* are as in the task. An *empty* branch of a closed set X is a branch b ∈ X with no element of X inside b.

---

## 0. Result

**Answer.** I find no counterexample. Claim (C1) is decided in the scope of the task: it is true. Claims (C2) and (C3) hold in every instance that I test. The tests detect all negative controls.

| # | claim | status | scope |
|---|---|---|---|
| 1 | (C1) The G-invariant equivalence relations on an orbit of d-sets are exactly the relations "same X'" | COMPUTED (exact, complete) | K_3: d = 2 (3 orbits) and d = 3 (19 orbits). INF: d = 2 (1 orbit) and d = 3 (3 orbits). K_4: d = 2 (6 orbits). Section 2 |
| 2 | (C1) The two formulas for the number of closed subsets | COMPUTED | they agree with the axioms for K_3 and INF at d ≤ 4 and for K_4 at d ≤ 3. The numbers of the task are correct. Section 2 |
| 3 | (C2) Some P in F[G] kills every closed Y ⊆ D with X ⊄ Y and maps X to the alternating sum | COMPUTED (exact, for every field) | explicit products, no failure. INF: all full D with at most 5 leaves, all X, all sides. K_3: the same with at most 4 leaves. K_4: the same with at most 3 leaves. Larger cases in Section 3 |
| 4 | (C2) without a special form of P | COMPUTED | the exact linear systems of [12d] Lemma 1.3 and Lemma 1.2; no failure. For X = {n}: all D with at most 6 leaves (K_3), 5 (K_4), 7 (INF). For X = {n, b} in INF: all D with at most 7 leaves. Section 3 |
| 5 | (C2) for every finite closed D | NOT DECIDED by computation | the family is not bounded |
| 6 | (C3) dim A = dim B | COMPUTED (exact, for every field) | K_3: all 73 types X at d ≤ 3 and every Y with at most 6 elements. INF: all 52 types X at d ≤ 3 and every Y with at most 10 elements. K_4: all 13 types X at d ≤ 2 and every Y with at most 4 elements; all 193 types X at d ≤ 3 and every Y with at most 3 elements. For smaller Y, the equality holds for each choice of the sides (Section 4) |
| 6a | (C3) for larger Y | COMPUTED over F_2, F_3 and F_p with p = 2^31 − 1, on random samples | K_3: 60 sets Y with 7 elements. INF: Y with 11 to 14 elements, and 100 closures of 6 leaves. Section 4 |
| 7 | (C3) for every finite closed Y | NOT DECIDED by computation | no failure |
| 8 | (C4) The controls fail | COMPUTED; for two factors and X = {n} in K_k also PROVED (Lemma 5.1) | Section 5 |

**Discrepancies.** None of them refutes a claim.
1. *X = {n, b} in INF.* The set {n, b} has one generator, the branch b. The node n is not a generator, and n does not move in the alternating sum {n, b} − {n, b'}. But the operator P needs a second factor that moves n. Without this factor, P does not kill the set Y that consists of the content of b (Section 5, item 5).
2. *Pieces with two elements.* In INF, a generator is not always one element. Suppose that a node n of X has exactly one branch b in X, and b is not empty. Then the minimal piece is {n, b}.
3. *The sides.* "Nearby" has several meanings. They give different orbits of pairs (X, X'). A leaf has k(k − 1) choices in K_k and 2 choices in INF. A node without a branch in X has k choices in K_k and one choice in INF. An empty branch in INF has 2 choices (left or right). All other pieces have one choice. The claims hold for each choice separately, in the scope above.
4. *A trap for the proof of (C3) in INF.* Let b_1 < b_2 be neighbouring empty branches of X at one node. Suppose that b_1' is on the right of b_1 and b_2' is on the left of b_2. Then no common choice of the new branches exists (Lemma 4.2). So the argument of [18a] Proposition 4.2 does not work for these sides. The dimensions agree also for these sides. The choice "right" for all empty branches avoids this problem: b' is directly before the next branch of X at the node, so b' does not depend on b.
5. *Factors for X = {n}.* If n has m ≥ 3 occupied branches in D, then one factor for each occupied branch is sufficient (the program uses k factors in K_k). In K_k, no product of two factors (1 − π)(1 − ρ) works, for any π, ρ ∈ G and any field (Lemma 5.1).

---

## 1. Trees and joint types

**Fact 1.1 (orbits).** Let X_1, …, X_r and X_1', …, X_r' be closed sets. Some g ∈ G maps X_i to X_i' for all i if and only if the closures of the two unions are isomorphic by a map that sends X_i to X_i'. An isomorphism preserves "below", the kind of an element, and the indices (K_k) or the order of the branches at each node (INF). PROVED: add leaves to the finite tree until each node has two occupied branches and each branch in the set is occupied. The result is the closure of a finite set of leaves. Then homogeneity applies. ∎

A finite closed set has no automorphism except the identity, because the branches at a node have an index or an order. So the set X and the tuple of its elements carry the same information. If g(Y) = h(Y) and Y' ⊆ Y is closed, then g(Y') = h(Y'). So an operator that kills Y also kills Y'.

**Fact 1.2 (the list of joint types).** Let S and T be closed sets with largest elements s and t. Exactly one of these cases holds.
- s = t. In K_k, the program combines the contents of each branch. In INF, the program lists all interleavings of the two lists of branches. Two branches can be equal; then the program combines their contents.
- s is below t. In K_k, S lies in one of the k branches of t. In INF, S lies in a branch of T at t, or in a new branch in one of the gaps between these branches.
- t is below s. This case is symmetric.
- s and t are incomparable. Then their meet is the largest element of the closure, and S and T lie in different branches of it.

The function `merge` follows these cases by recursion. So it lists each joint type exactly once.

*Checks (COMPUTED).*
- The mode `k2` gives the numbers of [18c]: 43 and 363 orbitals, 5 713 and 667 945 triples, 7 and 22 relations, 22 types at level 3 with 73 choices of the sides.
- The second program counts the joint types of two d-sets by brute force over all trees with at most 2d leaves. It agrees with `merge`: K_3 141 (d = 2) and 511, 1 559, 1 587, 1 839 (d = 3); K_4 345 (d = 2); INF 85 (d = 2) and 345, 951, 951 (d = 3).

**Fact 1.3 (every field).** The elimination is exact. It uses F_2, F_3, F_p with p = 2^31 − 1, and the integers with pivots 1 and −1 only (*unit pivots*). A solution with unit pivots is a solution over every field ([18c] Fact 1.3).

**Fact 1.4 (permutations of the indices).** A permutation of the k indices normalises G. So a test for one tree decides the test for the permuted trees. In the modes `k3` and `k4`, the programs take one D, one Y or one type of d-sets for each class under Sym(k). The set X and the sides are not reduced.

**Fact 1.5 (full trees).** Each closed set is contained in the closure of a finite set of leaves. So for (C2) it is sufficient to test these closures D. I call them *full*.

---

## 2. Claim (C1)

**Number of closed subsets.** For each full tree with d leaves, the program tests all subsets of the closure with the axioms of the task, word for word. It compares the number with the formula of the task and with a recursive list. All three agree.

| structure | d = 2 | d = 3 | d = 4 (number of orbits) |
|---|---|---|---|
| K_3 | 7 (all 3 orbits) | 12 for the node with three leaves; 22 for the other 18 orbits | 37 (15), 62 (27), 67 (108) |
| K_4 | 7 (all 6 orbits) | 12 (4 orbits), 22 (72 orbits) | not computed |
| INF | 12 | 31 for (x,y,z); 52 for (x,(y,z)); 52 for ((x,y),z) | 86 (1), 128 (2), 131 (3), 192 (1), 212 (4) |

The program also confirms the description of the generators. For every closed subset X of these trees, the complements of the maximal proper closed subsets of X are exactly these pieces: a leaf; a node without a branch in X (K_k: with no occupied branch); an empty branch (INF); a node with exactly one occupied branch (K_k); a node together with its only branch if this branch is not empty (INF).

**Relations.** The method is the method of [18c] Section 2. An orbital is a joint type of two copies of the d-set. For every orbital i, the program lists all joint types of three copies (a, b, c) with (a, b) in i. This gives the full composition table. The relation ⟨i⟩ that i generates is the closure of the identity under composition with i and with the converse of i. Every invariant equivalence relation is a join of relations ⟨i⟩. The program closes the set of the relations ⟨i⟩ under joins. So the result is the exact list of all invariant equivalence relations.

| structure | d | type | orbitals | triples | all relations | closed subsets | all are "same X'" |
|---|---|---|---|---|---|---|---|
| K_3 | 2 | 1 class (3 orbits) | 141 | 82 711 | 7 | 7 | yes |
| K_3 | 3 | (1:x, 2:y, 3:z) | 511 | 2 237 677 | 12 | 12 | yes |
| K_3 | 3 | (1:x, 2:(1:y, 2:z)) (6 orbits) | 1 839 | 27 736 483 | 22 | 22 | yes |
| K_3 | 3 | (1:x, 2:(1:y, 3:z)) (6 orbits) | 1 559 | 18 522 451 | 22 | 22 | yes |
| K_3 | 3 | (1:x, 2:(2:y, 3:z)) (6 orbits) | 1 587 | 19 167 115 | 22 | 22 | yes |
| K_4 | 2 | 1 class (6 orbits) | 345 | 608 539 | 7 | 7 | yes |
| INF | 2 | (x, y) | 85 | 22 207 | 12 | 12 | yes |
| INF | 3 | (x, y, z) | 345 | 487 993 | 31 | 31 | yes |
| INF | 3 | (x, (y, z)) | 951 | 4 605 601 | 52 | 52 | yes |
| INF | 3 | ((x, y), z) | 951 | 4 605 601 | 52 | 52 | yes |

For every orbital i, the program also confirms ⟨i⟩ = "same X'", where X' is the set of the elements on which the two copies agree.

**Second implementation.** The program `classes` takes random finite trees and all d-sets in them. It connects two d-sets if their orbital is in a set R_i, which starts as {i}. It adds every orbital that occurs inside a connected component. So R_i ⊆ ⟨i⟩ ⊆ "same X'". If R_i = "same X'", then ⟨i⟩ is confirmed exactly.

At d = 2, all orbitals are confirmed: 85 of 85 in INF, and 141 of 141 for each of the three orbits in K_3. At d = 3, the confirmation is only partial. The last column is the number of orbitals with R_i = "same X'" in one run.

| structure | trees | type | orbitals | orbitals that occur | confirmed |
|---|---|---|---|---|---|
| INF | 400 with 13 leaves (seed 3) | (x, y, z) | 345 | 345 | 345 |
| INF | the same | (x, (y, z)) | 951 | 951 | 947 |
| INF | the same | ((x, y), z) | 951 | 943 | 919 |
| K_3 | 800 with 14 leaves (seed 3) | (1:x, 2:y, 3:z) | 511 | 511 | 511 |
| K_3 | the same | (1:x, 2:(1:y, 2:z)) | 1 839 | 1 823 | 1 779 |
| K_3 | the same | (1:x, 2:(1:y, 3:z)) | 1 559 | 1 545 | 1 421 |
| K_3 | the same | (1:x, 2:(2:y, 3:z)) | 1 587 | 1 575 | 1 469 |

A run with 600 trees with 14 leaves (INF, seed 3) confirms 345, 939 and 931 orbitals. An orbital that is not confirmed is not a counterexample: the finite trees are too small to connect the d-sets. The program always checks R_i ⊆ "same X'", and this check never fails. So the exact result at d = 3 rests on the main program.

---

## 3. Claim (C2): extraction

The generators, the sides and the vector c(X, X') = Σ_U (−1)^{|U|} X_U are as in Section 0. The new elements are:
- *Leaf g.* The leaf g' is at a new node directly above g.
- *Node g* (in INF: with its only branch if this branch is not empty). The node g' is directly above g. In INF, the new branch is the branch of g' that contains g.
- *Empty branch b at n* (INF). The branch b' is a branch at n next to b.

**The killed sets.** A closed Y ⊆ D with X ⊄ Y misses some g ∈ X. If g is a node, then all elements of Y below g lie in one branch of g. If g is a branch and Y contains the node of g, then Y contains nothing inside g. If g is a branch and Y does not contain the node of g, then Y misses this node, which is in X. This gives a short list of maximal sets Y. For all D with at most 4 leaves, the program compares this list with the list of all closed subsets. They agree. By Fact 1.1 it is sufficient to kill the maximal sets.

**Test A: explicit products (`moves`, `rmoves`).** The program builds P as a product of factors (1 − π). Each π is an explicit map on all elements that exist at this time.
- *Leaf:* one factor.
- *Node g with an occupied branch in X:* one factor. The map π keeps the content of this branch. It moves g and all other branches of g to a new node directly above g.
- *Node g without a branch in X:* one factor for each branch of g in D (in K_k: for each of the k indices). The factor for the branch j keeps the content of j, and it moves g and the other branches to a new node directly above g. In K_k, the last factor belongs to the index of the side.
- *Empty branch b of X at n:* the last factor moves b with its content to a new branch b' next to b. It fixes everything else. If b is the only branch of n in X, another factor comes before it. That factor keeps the content of b, and it moves n with all other branches to a new node above n.

The order of the generators is random. The program checks that each π is an isomorphism of closed sets, so π is the restriction of an element of G. It checks P(X) = c(X, X') term by term, the type of the pair (X, X'), and P(Y) = 0. In the systematic runs it checks every closed Y ⊆ D with X ⊄ Y. All coefficients are integers. So a success is a proof for this pair (D, X) and for every field. It does not use the Ramsey property.

| structure | D | X | sides | products | sets Y killed | failures |
|---|---|---|---|---|---|---|
| INF | all full trees with 1 to 5 leaves | all | all | 247 202 | 137 461 311 | 0 |
| INF | all full trees with 6 leaves | at most 5 elements | all | 96 772 | 138 593 436 | 0 |
| K_3 | all full trees with 1 to 4 leaves | all | all | 111 684 | 6 594 672 | 0 |
| K_3 | all full trees with 5 leaves | all | at most 6, random | 233 331 | 38 367 702 | 0 |
| K_4 | all full trees with 1 to 3 leaves | all | all | 13 532 | 248 940 | 0 |
| K_4 | all full trees with 4 leaves | all | at most 12, random | 40 052 | 2 122 600 | 0 |
| INF | random, 5 to 12 leaves | random, at most 8 elements | random | 640 000 | 1 840 692 | 0 |
| K_3 | random, 5 to 16 leaves | random, at most 8 elements | random | 640 000 | 2 411 824 | 0 |
| K_4 | random, 5 to 16 leaves | random, at most 8 elements | random | 640 000 | 2 412 526 | 0 |

In the random runs, the program tests only the maximal sets Y.

**Test B: the dual system (`extract`).** This test assumes no form of P. Let Z be the closure of X ∪ X'. The rows are the joint types of D and Z. The columns are the types over Z of the copies of X and of the copies of each maximal set Y. By [12d] Lemma 1.3, if P exists, then the vector (c(X, X'), 0) lies in the span of the rows. By [12d] Proposition 1.4, the converse holds if the age is a Ramsey class (CITED; I did not check the Ramsey property for K_k or INF). If the vector is not in the span, the program computes a certificate and checks it on all rows. This refutes the existence of P without the Ramsey property.

| structure | D | X | sides | instances | solved with unit pivots | largest system (rows, columns) | failures |
|---|---|---|---|---|---|---|---|
| INF | all full, 1 to 3 leaves | all | all | 544 | 544 | 9 095, 22 638 | 0 |
| INF | all full, 4 leaves | at most 5 elements | all | 2 144 | 2 144 | 9 449, 14 079 | 0 |
| K_3 | all full, 1 and 2 leaves | all | all | 69 | 69 | 829, 1 255 | 0 |
| K_3 | all full, 3 leaves | all | at most 12, random | 582 | 582 | 24 439, 43 618 | 0 |
| K_3 | all full, 4 leaves | at most 3 elements | at most 6, random | 4 965 | 4 953 | 23 205, 24 291 | 0 |
| K_4 | all full, 1 and 2 leaves | all | all | 208 | 208 | 2 494, 3 300 | 0 |
| K_4 | all full, 3 leaves | at most 3 elements | at most 6, random | 442 | 441 | 17 722, 14 862 | 0 |
| INF | all full, 3 to 7 leaves | {n} with at least 3 branches of n in D; {n, b} | all | 24 444 | 24 444 | 435, 824 | 0 |
| K_3 | all full, 3 to 6 leaves | {n} with 3 branches of n in D | all | 1 353 | 1 353 | 585, 1 012 | 0 |
| K_4 | all full, 3 to 5 leaves | {n} with at least 3 branches of n in D | all | 620 | 620 | 691, 1 034 | 0 |

The other 13 instances have a solution over F_2, F_3 and F_p. Test A gives a solution over every field for these pairs (D, X).

**Test C: windows (`window`).** This test assumes no form of P, and it does not use the Ramsey property. It uses [12d] Lemma 1.2. Let n be the root of D. The window M is a chain of new nodes above n (and for X = {n, b} a new branch next to b) with copies of the branches of D at n. The unknowns are the weights of all copies of D in M. The equations are Σ w_i g_i(Y) = 0 for each maximal killed Y and Σ w_i g_i(X) = c(X, X'). A solution is a proof that P exists.

| structure | D | instances | solved with unit pivots | largest number of copies |
|---|---|---|---|---|
| INF | all full, 3 to 6 leaves | 980 | 980 | 903 |
| K_3 | all full, 3 to 6 leaves | 480 | 480 | 149 |
| K_4 | all full, 3 to 5 leaves | 213 | 213 | 63 |

**Check by hand: X = {n} in K_3.** Let D = {n, x_1, x_2, x_3} with x_i in the branch i of n. Let n ≺ n_1 ≺ n_2 ≺ n_3 be nodes on the edge above n, with n in the branch i of n_i. Let π_3 fix x_3, and let it map n, x_1, x_2 to n_3, a_1, a_2. Let π_2 fix x_2, n_3, a_1, a_2, and let it map n, x_1, x_3 to n_2, b_1, b_3. Let π_1 fix x_1, all b_i, all a_i, n_2 and n_3, and let it map n, x_2, x_3 to n_1, c_2, c_3. Each map is an isomorphism of closed sets. Put P = (1 − π_1)(1 − π_2)(1 − π_3). Then:
- P(x_3) = 0, since π_3 fixes x_3.
- (1 − π_3)x_2 = x_2 − a_2, and π_2 fixes both. So P(x_2) = 0.
- (1 − π_2)(1 − π_3)x_1 = x_1 − a_1 − b_1 + a_1 = x_1 − b_1, and π_1 fixes both. So P(x_1) = 0.
- P(n) = (1 − π_1)(n − n_3 − n_2 + n_3) = n − n_2 − n_1 + n_2 = n − n_1.

**Check by hand: X = {n, b} in INF.** Let D be the closure of x and y, with node n, x in the branch b, and y in the branch b*. The maximal killed sets are {x} and {n, b*, y}. Let π fix x, and let it map n, b, b*, y to n_2, b_2, b_2*, y_2, where n_2 is above n and b_2 is its branch that contains n. Let ρ fix n, b*, y, n_2, b_2, b_2*, y_2, and let it map b, x to b', x', where b' is next to b at n. Put P = (1 − ρ)(1 − π). Then P(x) = 0, since π fixes x. The map ρ fixes {n, b*, y} and its image under π, so P kills {n, b*, y}. Finally P({n, b}) = (1 − ρ)({n, b} − {n_2, b_2}) = {n, b} − {n, b'}.

---

## 4. Claim (C3): spanning

**Notation and method.** They are as in [18c] Section 4. Let N be the number of the types of copies of X over Y. The space A consists of the f ∈ F^N that vanish on all vectors c(X_1, X_1'), for one fixed choice of the sides. The space B is the span of the functions that forget one generator (in INF: one piece, which can have two elements). The program lists all types of X over Y and all joint types of cl(X ∪ X') and Y. So the equations define A exactly. The inclusion B ⊆ A holds over every field ([18c] Lemma 4.1; the proof does not use the number of branches). So dim A = dim B holds if and only if rank(equations) + rank(B) = N. The program can stop when the sum is N.

The test uses one fixed choice of the sides. Let A_all be the space of the functions that vanish on the vectors c(X, X') for all sides. Then B ⊆ A_all ⊆ A. So dim A = dim B for one choice of the sides gives A_all = B, and this is the claim for this pair (X, Y).

The types X at level d are the types of the closed subsets of closures of d leaves. For d = 2, 3 there are 9, 73 types in K_3 (136, 5 383 pairs (X, sides)), 9, 52 types in INF (24, 277 pairs), and 13, 193 types in K_4 (929, 143 409 pairs). INF has 416 types at level 4.

**Systematic runs.** They use every closed Y of the given size (K_k: one Y for each class under Sym(k)). "Sides" is the number of choices of the sides for each pair (X, Y). A number means that the program takes at most this number of random choices.

| structure | types X | Y | sides | instances (X, sides, Y) | largest N | largest number of equations | dim A < N | every field | failures |
|---|---|---|---|---|---|---|---|---|---|
| K_3 | d = 2 | 0 to 5 elements (229 types) | all | 31 144 | 541 | 8 253 | 15 205 | 31 144 | 0 |
| K_3 | d = 3 | 0 to 3 elements (12 types) | all | 64 596 | 589 | 3 805 | 786 | 64 596 | 0 |
| K_3 | d = 3 | 4 elements (33 types) | all | 177 639 | 1 341 | 25 409 | 7 935 | 177 639 | 0 |
| K_3 | d = 3 | 5 elements (184 types) | 2 | 26 680 | 3 001 | 69 809 | 9 378 | 26 680 | 0 |
| K_3 | d = 3 | 6 elements (1 160 types) | 1 | 84 680 | 5 249 | 192 609 | 34 192 | 84 680 | 0 |
| INF | d = 2 | 0 to 8 elements (475 types) | all | 11 400 | 185 | 2 267 | 9 943 | 11 400 | 0 |
| INF | d = 3 | 0 to 7 elements (178 types) | all | 49 306 | 543 | 9 017 | 10 440 | 49 306 | 0 |
| INF | d = 3 | 8 elements (297 types) | all | 82 269 | 757 | 19 855 | 25 374 | 82 269 | 0 |
| INF | d = 3 | 9 elements (836 types) | 4 | 151 316 | 1 019 | 40 113 | 65 685 | 151 316 | 0 |
| INF | d = 3 | 10 elements (2 377 types) | 1 | 123 604 | 1 321 | 75 551 | 67 818 | 123 604 | 0 |
| INF | d = 3 | closures of 4 and 5 leaves (56 types) | all | 15 512 | 5 515 | 221 219 | 12 532 | 15 512 | 0 |
| INF | d = 4 | 0 to 5 elements (29 types) | all | 123 511 | 561 | 3 677 | 893 | 123 511 | 0 |
| K_4 | d = 2 | 0 to 4 elements (45 types) | all | 41 805 | 831 | 9 726 | 7 661 | 41 805 | 0 |
| K_4 | d = 3 | 0 to 3 elements (12 types) | 4 | 9 228 | 1 516 | 10 346 | 680 | 9 228 | 0 |

**Random samples of Y.** These runs are not proofs for the other sets Y.

| structure | types X | Y | sides | instances | largest N | dim A < N | every field | failures |
|---|---|---|---|---|---|---|---|---|
| K_3 | d = 3 | 60 of 1 160 types with 6 elements (seed 1) | 1 | 4 380 | 4 309 | 1 771 | 4 380 | 0 |
| K_3 | d = 3 | 60 of 7 779 types with 7 elements (seed 1) | 1 | 4 380 | 8 141 | 1 938 | 4 379 | 0 |
| INF | d = 2 | 100 types for each size 9, …, 14 (seed 1) | all | 14 400 | 491 | 14 018 | 14 400 | 0 |
| INF | d = 3 | 60 types for each size 9, …, 13 (seed 1) | 1 | 15 600 | 2 635 | 9 299 | 15 598 | 0 |
| INF | d = 3 | 300 types for each size 11, …, 14 (seed 2) | 1 | 62 400 | 3 221 | 41 096 | 62 365 | 0 |
| INF | d = 3 | 100 of 197 closures of 6 leaves (seed 1) | 2 | 10 100 | 10 119 | 9 448 | 10 082 | 0 |

In all these instances dim A = dim B over F_2, F_3 and F_p. The column "every field" counts the instances that the unit pivots decide. So in all systematic runs the equality holds over every field. In 56 instances of the random runs, the unit pivots do not decide every field. The column "dim A < N" counts the instances in which the equations are not trivial.

In some runs the program uses all equations, and it checks B ⊆ A on each of them. These runs are: all runs with d = 2; K_3 at d = 3 for Y with at most 3 elements; INF at d = 3 for Y with at most 7 elements; INF at d = 4. The other runs stop when rank(equations) + rank(B) = N.

**Test without the duality (`direct`, second program).** Let M be a finite full tree. A vector u on the copies of X in M is *balanced* if its sum over every class "same X minus one piece" is 0. The program adds new nodes, new leaves and (INF) new branches to M. It tests whether every balanced u is a combination of vectors c(X, X') with X in M and X' in the larger tree. The new elements are as high as possible, as in [18a] Section 4. The program checks the type of every X_U. A success is a proof for the vectors with support in M. It uses neither the duality nor the Ramsey property. The primes are 2, 3 and 1 000 003.

| structure | types X | windows M | sides | tests (M, X, sides, p) | tests with a non-zero balanced vector | balanced basis vectors | largest balanced space | outside the span |
|---|---|---|---|---|---|---|---|---|
| INF | d = 2 | all 14 full trees with 3 and 4 leaves | all | 966 | 276 | 591 | 3 | 0 |
| INF | d = 3 | all 253 full trees with 4 to 6 leaves | all | 183 471 | 15 450 | 39 306 | 6 | 0 |
| INF | d = 3 | 60 random trees for each of 7, 8, 9 leaves (seed 2) | all | 127 677 | 24 222 | 97 218 | 21 | 0 |
| K_3 | d = 3 | all 1 476 full trees with 4 and 5 leaves | at most 40 | 3 096 036 | 134 028 | 276 696 | 4 | 0 |
| K_3 | d = 3 | 100 random trees for each of 6, 7, 8 leaves (seed 2) | at most 40 | 1 057 599 | 88 137 | 259 764 | 10 | 0 |
| K_4 | d = 2 | all 1 277 full trees with 3 and 4 leaves | all | 1 646 448 | 162 324 | 264 492 | 3 | 0 |
| K_4 | d = 3 | all 1 201 full trees with 4 leaves | at most 10 | 862 770 | 63 390 | 148 410 | 3 | 0 |

**Lemma 4.2 (the sides matter for a common choice).** In INF, let X = {n, b_1 < b_2} with two empty branches, and let the sides give b_1 < b_1' < b_2' < b_2. Let c_1 < c_2 < c_3 be branches at one node n. There are no functions φ and ψ such that, for each copy {n, c_i < c_j} of X, the choice b_1' = φ(c_j), b_2' = ψ(c_i) has the correct order. *Proof.* The copy with c_1, c_2 gives ψ(c_1) < c_2. The copy with c_2, c_3 gives c_2 < φ(c_3). The copy with c_1, c_3 gives φ(c_3) < ψ(c_1). This is a contradiction. ∎

I found this in the first version of the second program. That version used the common choice for all sides, and three balanced vectors were outside the span. The reason was the wrong order b_2' < b_1' in the program. It was not a counterexample. Now the program uses all correct pairs (b_1', b_2') in this case, and it finds no failure.

---

## 5. Negative controls (C4)

All controls fail, as they must.

1. *Closed sets without the branches (INF).* (a) For (C1), the sets of leaves and nodes give only 7 relations at d = 2, and 12, 22, 22 at d = 3. The exact numbers are 12, and 31, 52, 52. (b) For (C3), I replace each function that forgets a leaf by a function that also forgets the branch of this leaf. For the pair and all three trees Y with three leaves, dim A ≠ dim B over all three primes. Example: N = 145, dim A = 133, dim B = 97 over F_2. For the three types of triples and the 11 trees Y with four leaves, the control fails as it must in 20 of 33 cases. In the other 13 cases dim A = dim B = N. There the equations are trivial, so the control cannot detect the mistake with this small Y. Each type of triple has cases with dim A ≠ dim B. (c) For (C2), let the new leaf x' be in a new branch of the node of X. Then no P exists for X = D = cl(x, y). The certificates are checked over F_2, F_3 and F_p.
2. *Leaves only.* The functions of B see only the leaves of X and forget one leaf. For all pairs X and all trees Y with three leaves, dim A ≠ dim B: 3 of 3 cases in INF, 12 of 12 in K_3, 30 of 30 in K_4. In the second program, most vectors that are balanced for the leaves only are outside the span: 4 902 of 5 112 basis vectors in INF (windows with 4 leaves) and 38 754 of 48 474 in K_3.
3. *Wrong edge.* (a) Attach x' above the node of X = cl(x, y). No P maps X to X − cl(x', y). (b) In K_3 and K_4, take X = {g, h} with h below g, and the order h ≺ g' ≺ h' ≺ g of the new nodes. No P exists in all 54 and 216 instances (D with three leaves). (c) Let one generator not move. No P exists in all 150 (INF), 116 (K_3) and 148 (K_4) instances over F_2 and F_3. All certificates are checked.
4. *Two factors for X = {n}.* (a) Let each factor move n and one branch of n only, and fix the other branches. If n has at least three occupied branches in D, then no such factor is an isomorphism of closed sets: it fixes elements in two branches of n, so it must fix n. This happens for all 48 factors in K_3, 120 in K_4 and 96 in INF. But the formal product kills all sets Y, and its value at X is not 0. So a check of the formal product alone does not find the mistake. (b) Leave out one of the three correct factors. Then some set Y survives. (c) Lemma 5.1 excludes all products of two factors.
5. *One factor for X = {n, b} in INF.* Leave out the factor that moves n. There are two maximal sets Y: the set D without b and its content, and the set that consists of the content of b and the elements of D that are neither n nor below n. The last factor kills the first set. It does not kill the second set, since it moves the content of b. The program finds this failure for all D with 3 and 4 leaves.

**Lemma 5.1.** Let k ≥ 3, let n be a node in K_k, and let x_1, x_2, x_3 be leaves in three different branches of n. Let F be a field and π, ρ ∈ G. Put P = (1 − π)(1 − ρ). If P(x_i) = 0 for i = 1, 2, 3, then P(n) = 0.

*Proof.* Let the indices of the three branches be 1, 2, 3. Consider the four copies D_0 = D, D_1 = π(D), D_2 = ρ(D), D_3 = πρ(D) of D = {n, x_1, x_2, x_3}. For an element y of D let y^0, …, y^3 be its copies. Then P(y) = y^0 − y^1 − y^2 + y^3. If P(y) = 0, then one of these cases holds: (a) y^0 = y^1 and y^2 = y^3; (b) y^0 = y^2 and y^1 = y^3; (c) char F = 2, y^0 = y^3 and y^1 = y^2. In each case, equality in the same pairs for another element z gives P(z) = 0. Suppose that two of the leaves x_i have the same case. The node n is the meet of these two leaves, so n^0, …, n^3 are equal in the same pairs, and P(n) = 0.

Now suppose that the three leaves have three different cases. Then char F = 2, and any two of the four copies have a common leaf at some position i ∈ {1, 2, 3}. So the four nodes n^0, …, n^3 are pairwise comparable. Let N be the largest one, and let D_r be a copy with node N. Suppose that another copy D_s has a node below N. Let i be the position of the common leaf of D_r and D_s. All leaves of D_s lie in the branch i of N. Let D_t be a third copy. It has a common leaf with D_r at a position j and a common leaf with D_s at a position l, and i, j, l are different. The first leaf lies in the branch j of N, and the second leaf lies in the branch i of N. So the node of D_t is N. Hence the leaf at position l lies in the branch l of N. This is a contradiction, since l ≠ i. So all four nodes are equal to N, and P(n) = 4N = 0. ∎

(The three pairings of the four copies are different. So for r, s, t different, the positions of the common leaves of D_r and D_s, of D_r and D_t, and of D_s and D_t are different.)

---

## 6. Commands and run times

Build in `experiments/local-coefficients`: `cargo build --release --example crel19b_tests --example crel19b_crosscheck` (cargo 1.100.1). I used `CARGO_TARGET_DIR` outside the repository. The variable THREADS sets the number of threads (default 4). The times are wall-clock times on a machine with 12 cores. I used six threads, and four threads for the commands with the mark (4). Other programs used the same machine, so the times are not exact. After the last change of the main program, I ran 25 of the short commands again with four threads. The output was the same. The random numbers depend only on the seed. The arguments are explained at the top of each program.

In the tables, T is `crel19b_tests` and C is `crel19b_crosscheck`. The column "short" marks the commands that finish in less than one minute.

| command | purpose | time | short |
|---|---|---|---|
| `T k2 counts 4`, `T k2 relations 2`, `T k2 relations 3`, `T k2 span 3 0 4 0 0 1 1000000 1` | Section 1, comparison with [18c] | at most 3 s each | yes |
| `T inf counts 4`, `T k3 counts 4`, `T k4 counts 3` | Section 2, number of closed subsets | less than 1 s each | yes |
| `T inf relations 2`, `T k3 relations 2`, `T k4 relations 2` | Section 2 | less than 1 s each | yes |
| `T inf relations 3` | Section 2 | 4 s | yes |
| `T k3 relations 3` | Section 2 | 32 s | yes |
| `C inf count 2`, `C inf count 3`, `C k3 count 2`, `C k3 count 3`, `C k4 count 2` | Fact 1.2 | at most 1 s each | yes |
| `C inf classes 2 10 20 1`, `C k3 classes 2 12 150 1` | Section 2, second implementation | at most 1 s each (4) | yes |
| `C inf classes 3 13 400 3` | the same | 18 s (4) | yes |
| `C inf classes 3 14 600 3` | the same | 42 s (4) | yes |
| `C k3 classes 3 14 800 3 'N0[s0:L1;s1:'` | the same | 10 s (4) | yes |
| `T inf moves 1 5 99 0 1` | Section 3, Test A | 34 s | yes |
| `T inf moves 6 6 5 0 1` | Section 3, Test A | 34 s | yes |
| `T k3 moves 1 4 99 0 1`, `T k3 moves 5 5 99 6 1` | Section 3, Test A | 2 s, 10 s | yes |
| `T k4 moves 1 3 99 0 1`, `T k4 moves 4 4 99 12 1` | Section 3, Test A | at most 1 s each | yes |
| `T inf rmoves 640000 5 12 8 1`, `T k3 rmoves 640000 5 16 8 1`, `T k4 rmoves 640000 5 16 8 1` | Section 3, Test A, random | 7 s, 11 s, 12 s | yes |
| `T inf extract 1 3 99 0 1000000 1`, `T inf extract 4 4 5 0 1000000 1` | Section 3, Test B | 1 s, 2 s | yes |
| `T k3 extract 1 2 99 0 1000000 1`, `T k3 extract 3 3 99 12 1000000 1` | Section 3, Test B | at most 2 s each | yes |
| `T k3 extract 4 4 3 6 1000000 1` | Section 3, Test B | 21 s | yes |
| `T k4 extract 1 2 99 0 1000000 1`, `T k4 extract 3 3 3 6 1000000 1` | Section 3, Test B | at most 1 s each | yes |
| `T inf extract 3 7 99 0 1000000 1 1`, `T k3 extract 3 6 99 0 1000000 1 1`, `T k4 extract 3 5 99 0 1000000 1 1` | Section 3, Test B, X = {n} and X = {n, b} | at most 3 s each | yes |
| `T inf window 3 6`, `T k3 window 3 6`, `T k4 window 3 5` | Section 3, Test C | less than 1 s each | yes |
| `T k3 span 2 0 5 0 0 1 1000000 1` | Section 4 | 53 s | yes |
| `T k3 span 3 0 2 0 0 1 1000000 1` | Section 4 | 7 s | yes |
| `T k3 span 3 3 3 0 0 1 1000000 1` | Section 4 | 62 s | no |
| `T k3 span 3 4 4 0 0 1 1000000 0` | Section 4 | 140 s | no |
| `T k3 span 3 5 5 2 0 1 1000000 0` | Section 4 | 58 s | yes |
| `T k3 span 3 6 6 1 0 1 1000000 0` | Section 4 | 906 s (overloaded machine) | no |
| `T k3 span 3 6 7 1 60 1 1000000 0` | Section 4, random | 137 s | no |
| `T inf span 2 0 8 0 0 1 1000000 1` | Section 4 | 3 s | yes |
| `T inf span 2 9 14 0 100 1 1000000 1` | Section 4, random | 15 s | yes |
| `T inf span 3 0 4 0 0 1 1000000 1`, `T inf span 3 5 7 0 0 1 1000000 1` | Section 4 | 1 s, 46 s | yes |
| `T inf span 3 8 8 0 0 1 1000000 0` | Section 4 | 30 s | yes |
| `T inf span 3 9 9 4 0 1 1000000 0` | Section 4 | 74 s | no |
| `T inf span 3 10 10 1 0 1 1000000 0` | Section 4 | 89 s | no |
| `T inf span 3 9 13 1 60 1 1000000 0` | Section 4, random | 19 s | yes |
| `T inf span 3 11 14 1 300 2 1000000 0` | Section 4, random | 114 s | no |
| `T inf span 3 4 5 0 0 1 1000000 0 1` | Section 4, closures of 4 and 5 leaves | 105 s | no |
| `T inf span 3 6 6 2 100 1 1000000 0 1` | Section 4, closures of 6 leaves, random (see below) | 284 s | no |
| `T inf span 4 0 5 0 0 1 1000000 1` | Section 4 | 124 s | no |
| `T k4 span 2 0 4 0 0 1 1000000 1` | Section 4 | 62 s | no |
| `T k4 span 3 0 3 4 0 1 1000000 0` | Section 4 | 3 s | yes |
| `C inf direct 2 3 4 0 0 1`, `C inf direct 3 4 6 0 0 1`, `C inf direct 3 7 9 60 0 2` | Section 4, direct test | at most 3 s each (4) | yes |
| `C k3 direct 3 4 5 0 40 1`, `C k3 direct 3 6 8 100 40 2` | Section 4, direct test | at most 3 s each | yes |
| `C k4 direct 2 3 4 0 0 1`, `C k4 direct 3 4 4 0 10 1` | Section 4, direct test | at most 1 s each | yes |
| `T inf controls`, `T k3 controls`, `T k4 controls` | Section 5 | 5 s, 1 s, 7 s | yes |
| `C inf direct 3 4 5 0 0 1 1`, `C k3 direct 3 4 4 0 20 1 1` | Section 5, item 2 | at most 1 s each (4) | yes |

**Timeout.** I ran the command `T inf span 3 6 7 2 100 1 1000000 0 1`. Its first part (closures of 6 leaves) finished in 284 s; the result is in Section 4. The command in the table repeats only this part; I did not run it by itself. The second part (100 closures of 7 leaves) did not finish. I stopped it after 1 200 s for the whole command. It gives no result.

**Runs that did not start.** The machine was overloaded, so I stopped the queue. These planned runs give no result: `T k3 span 3 4 4 4 0 1 1000000 0 1`, `T k3 span 3 7 8 1 60 3 1000000 0`, `T k3 span 3 5 6 1 40 1 1000000 0 1`, `T k4 span 3 4 4 2 0 1 1000000 0`, `T k4 span 2 5 5 0 60 1 1000000 0`, `T inf span 4 6 9 1 40 1 1000000 0`, `T inf relations 4`, `T k4 relations 3`.

**Failure during the development.** The first version of `direct` gave three balanced vectors outside the span. The reason was a mistake in the program (see the end of Section 4).

---

## 7. What is not covered

- (C1) for K_3 and INF at d ≥ 4, for K_4 at d ≥ 3, and for K_k with k ≥ 5. At d = 3, the second implementation confirms only a part of the orbitals.
- (C2) for larger sets D, except for the random products. For full D with 5 leaves in K_3 and 4 leaves in K_4, the program tests only some choices of the sides.
- (C2), Test B: a solution of the dual system gives an operator P only with the Ramsey property and [Ev] (CITED). Tests A and C do not need them.
- (C3) for closed sets Y with more elements than in Section 4, except for the random samples. For K_3 at d = 3, the closures of 4 leaves with 7 elements are not tested systematically. For Y with 5 and 6 elements in K_3, and with 9 and 10 elements in INF, the program tests only some choices of the sides. This is sufficient for the claim, but not for each choice of the sides.
- (C3) for K_4 at d = 3 and Y with 4 or more elements.
- (C3) for INF at d = 4 and Y with more than 5 elements. For these small sets Y, the equations are trivial in all but 893 of the 123 511 instances.
- The consequence W = W^eq. I did not test it directly, in contrast to [18c] Section 6.
- The homogeneity of K_k and INF, the Ramsey property, [Ev] and the results of [11c] and [12d]. I cite them and do not test them.
- The two programs have the same author and the same reading of the claims. Nobody has reviewed them.
