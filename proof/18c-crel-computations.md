# 18c. The C-relation at level 3: adversarial computations

This report belongs to the work on `experiment.tex` ("the note"). It tests three claims about the convexly ordered binary branching C-relation A = (L; C, <) at level d = 3 with exact finite computations. The aim is to refute the claims. References: [11c] is `proof/11c-imaginaries-reconstruction.md`, [12b] is `proof/12b-sorts-group.md`, [12d] is `proof/12d-sorts-refuter.md`. [Ev] is D. M. Evans, *Permutation modules for Ramsey structures*, arXiv:2603.29606, cited through [12b] and [12d]. I did not read [Ev] again.

**Status marks.** COMPUTED: a program checks a finite statement exactly; the scope is given. "Random" means a random sample; a random test is not a proof. PROVED: this file gives a short complete proof. CITED: the statement is at the place given. REFUTED, NOT DECIDED: as usual.

**Status of this file.** Finished (one run). Nobody has checked it. The reports 18a and 18b are not used here.

**Programs.** `experiments/local-coefficients/examples/crel18c_tests.rs` (main program) and `experiments/local-coefficients/examples/crel18c_crosscheck.rs` (second implementation; it shares no code with the first program).

---

## 0. Result

**Answer.** I find no counterexample. Claim (C1) is decided at level 3: it is true. Claims (C2) and (C3) hold in every instance that I test. The tests detect every negative control.

| # | claim | status | scope |
|---|---|---|---|
| 1 | (C1) At d = 3, each of the two types of triples has exactly 22 G-invariant equivalence relations. They are the relations "same X'" for the 22 closed subsets X' | COMPUTED (exact, complete) | both types; 363 orbitals for each type; all compositions. Section 2 |
| 2 | (C1) at d = 2: exactly seven relations, 43 orbitals | COMPUTED (exact, complete) | agrees with [12b] Lemma 5.2 and [12b] Section 7 |
| 3 | (C1) at d = 4 (not in the task): each invariant equivalence relation is "same X'". There are 62 relations for ((x,y),(z,w)) and 67 for each of the other four types | COMPUTED (exact, complete) | all five types. Section 2 |
| 4 | (C2) Some P in F[G] kills every closed Y ⊆ D with X ⊄ Y, and P(X) = c(X, X') | COMPUTED (exact, for every field) | explicit products: all full trees D with at most 7 leaves, all X with at most 5 elements, all choices of the sides (344 250 products, no failure); 192 000 random products with 7 to 15 leaves (no failure). Linear algebra: all D with at most 4 leaves and all X; all D with 5 leaves and all X with at most 3 elements. Section 3 |
| 5 | (C2) for every finite family of sets Y | NOT DECIDED by computation | the family is not bounded. The finite tests give no failure |
| 6 | (C3) dim A = dim B: the G_Y-invariant functions that vanish on the vectors c(X, X') are the sums of functions that depend only on X \ {g} | COMPUTED (exact) | all 22 types X at level 3, every fixed choice of the sides, all 11 419 types of closed Y with at most 8 elements. For \|Y\| ≤ 7 the equality holds over every field. For \|Y\| = 8 it holds over F_2, F_3 and F_p with p = 2^31 − 1, and over every field in all but 498 of 623 712 instances. Section 4 |
| 7 | (C3) for larger Y | COMPUTED over F_2, F_3, F_p with p = 2^31 − 1, on random samples | level 3: 120 random Y with 9 elements, 120 with 10, 60 with 11; one random choice of the sides for each pair (X, Y). No failure |
| 8 | (C3) for every finite closed Y | NOT DECIDED by computation | no failure |
| 9 | (C3), easy inclusion B ⊆ A | PROVED (Lemma 4.1); COMPUTED on all equations | the computation: level 3, all Y with at most 5 elements; level 4, all Y with at most 4 elements |
| 10 | (C4) The controls fail | COMPUTED | Section 5 |
| 11 | Not in the task: W = W^eq at level 3 on random finite instances | COMPUTED on random samples | 2 600 instances at d = 3 (208 with W^eq ≠ Ŵ), no failure. Section 6 |

**Discrepancies.** They are small. None of them refutes a claim.
1. *The side of g'.* The side is not a free choice for a node g with exactly one empty side. The elements of X below g must stay on the same side of g'. Otherwise X_{g} is not in the orbit of X. The side is free for a leaf g, and for a node g with two empty sides. In the second case the two choices give two different orbits of pairs (X, X'). I test both.
2. *Two moves for one node.* A node g with two empty sides in X needs two factors (1 − π). The first factor moves one side of g to a node g_1. The second factor moves the other side to a node g' between g and g_1. If g' is above g_1, then the second map is not an isomorphism of finite trees (Section 5, item 6). [12b] Section 6.1 notes this for X = {g}.
3. *The old program.* I did not run `imaginaries_tests sorts crel 3` again. The new program needs 0.1 seconds for each type at d = 3.

---

## 1. Finite trees and joint types

**Conventions.** A *closed set* is a finite subset of T that contains the meet of any two incomparable elements. A closed set is a finite tree. Each vertex is a leaf or a node. A node has at most one left child and at most one right child in the closed set. A leaf has no child.

**Fact 1.1 (orbits).** Let X_1, …, X_k and X_1', …, X_k' be closed sets. Some g ∈ G maps X_i to X_i' for all i if and only if the closures of the two unions are isomorphic as finite trees with kinds and sides, by a map that sends X_i to X_i'. PROVED: extend each finite tree by one leaf in each empty side of a node. The result is the closure of a finite set of leaves, by (T0) and (F1) of [12b] Section 5.1. Then homogeneity applies ([12b], (T0)).

A finite closed set has no automorphism other than the identity, since the tree has sides. So the set X and the tuple of its elements carry the same information.

**Fact 1.2 (the list of joint types).** Let S and T' be two closed sets with largest elements s and t. Exactly one of these cases holds: (a) s = t; (b) s is below t, and then S lies on one side of t; (c) t is below s, and then T' lies on one side of s; (d) s and t are incomparable, and then their meet is the largest element of the closure of the union. The function `merge` follows these cases by recursion. So it lists each joint type of S and T' exactly once.

*Check (COMPUTED).* The second program counts the joint types of two d-sets by brute force over all full binary trees with at most 2d leaves. It finds 43 for d = 2, and 363 for each type at d = 3. The function `merge` gives the same numbers.

The arithmetic is exact. The program uses elimination over F_2, F_3 and F_p with p = 2^31 − 1. It also uses elimination over the integers in which every pivot is 1 or −1 (*unit pivots*).

**Fact 1.3 (every field).** Suppose that elimination over the integers with unit pivots gives r pivots for an integer matrix. Then the rank of the matrix is at least r over every field, because some r × r minor is 1 or −1. If an integer vector reduces to 0 with such pivots, then it is an integer combination of the rows.

---

## 2. Claim (C1): the invariant equivalence relations

**Method.** Let O be the orbit of a type of d-sets. An *orbital* is a G-orbit on O × O. It is a joint type of two copies of the tree. For every orbital i, the program lists all joint types of three copies (a, b, c) with (a, b) ∈ i. This gives all triples (i, k, m) with (a, b) ∈ i, (b, c) ∈ k and (a, c) ∈ m. The program starts with the identity orbital and composes with i and with the converse of i until nothing changes.

**Why the method is exact.** An invariant equivalence relation is a union of orbitals. The relation ⟨i⟩ that i generates is the set of the pairs (a, c) that a finite chain of steps in i or in the converse of i connects. Suppose that (a, c) lies in ⟨i⟩ and that (c, c') is a step. Then the orbital of (a, c') occurs in the list for (a, c, c'), and the list contains every joint type (Fact 1.2). So the search finds all of ⟨i⟩ and nothing else. This is the exact relation, not a bound. Every invariant equivalence relation is the join of the relations ⟨i⟩ of its orbitals. The program closes the set of the relations ⟨i⟩ under joins of two relations.

**Result.**

| d | type | orbitals | triples (i, k, m) | relations ⟨i⟩ | all relations | closed subsets | all are "same X'" |
|---|---|---|---|---|---|---|---|
| 1 | leaf | 3 | 13 | 2 | 2 | 2 | yes |
| 2 | (x,y) | 43 | 5 713 | 7 | 7 | 7 | yes |
| 3 | (x,(y,z)) | 363 | 667 945 | 22 | 22 | 22 | yes |
| 3 | ((x,y),z) | 363 | 667 945 | 22 | 22 | 22 | yes |
| 4 | (x,(y,(z,w))) | 2 913 | 72 798 847 | 67 | 67 | 67 | yes |
| 4 | (x,((y,z),w)) | 2 503 | 50 839 249 | 67 | 67 | 67 | yes |
| 4 | ((x,y),(z,w)) | 2 603 | 56 998 129 | 62 | 62 | 62 | yes |
| 4 | ((x,(y,z)),w) | 2 503 | 50 839 249 | 67 | 67 | 67 | yes |
| 4 | (((x,y),z),w) | 2 913 | 72 798 847 | 67 | 67 | 67 | yes |

For every orbital i, the program also confirms ⟨i⟩ = "same X'", where X' is the set of the elements on which the two copies agree.

**Second implementation (d = 2, 3).** The second program takes random finite trees and all d-sets in them. It connects two d-sets if their orbital is in a set R_i, which starts as {i}. It adds to R_i every orbital that occurs inside a connected component, and it repeats this. So R_i ⊆ ⟨i⟩ at every time. Also ⟨i⟩ ⊆ "same X'", because "same X'" is an invariant equivalence relation that contains i. For d = 2 (20 trees with 10 leaves) and for both types at d = 3 (12 trees with 14 leaves), all orbitals occur (43, 363, 363), and R_i = "same X'" for every i. The random trees only supply certificates. The conclusion is exact.

---

## 3. Claim (C2): extraction

**Reduction 3.1.** Let D be the closure of a finite set of leaves, with X ⊆ D and with all the sets Y inside D. If Y is closed and X ⊄ Y, then Y misses a generator g of X. PROVED: let x ∈ X \ Y. If x is not a generator, then X has elements on both sides of x. The set Y is closed and misses x, so Y misses one side of x. A minimal element of X on this side is a generator. If g is a leaf, then Y ⊆ D \ {g}. If g is a node, then Y also misses one side of g. So the maximal sets Y are D \ {g} for a leaf g, and D \ ({g} ∪ one side of g) for a node g. If P kills these sets, then P kills every closed Y ⊆ D with X ⊄ Y, because Y is the image of a maximal set under a G-map.

**Test A: explicit products (`moves`).** Let D be a full binary tree. For each generator g of X, the program adds new vertices directly above g.
- *Leaf g.* The map π moves g to a new leaf g' at a new node directly above g. It fixes all other vertices.
- *Node g with one empty side in X.* The map π moves this side of g, with all its elements in D, to a new node g' directly above g. It maps g to g'.
- *Node g with two empty sides in X.* The program uses two maps of the second kind. The second new node lies between g and the first new node.

Each map is defined on all vertices that exist at that time. The program checks that each map is an isomorphism of labelled finite trees. So it is the restriction of an element of G (Fact 1.1). Then the program computes P = Π (1 − π) as a formal sum. It checks P(X) = c(X, X') term by term, the type of the pair (X, X'), and P(Y) = 0. All coefficients are integers. So a success is a proof for this pair (D, X) and for every field. It does not use the Ramsey property. For fixed sides, the pairs (X, X') form one orbit under G. So the operators gP with g ∈ G_X give the vectors c(X, X') for every X'.

| D | X | sides | products | sets Y killed | failures |
|---|---|---|---|---|---|
| all full trees with 1 to 5 leaves | all closed X with 1 to 5 elements | all | 8 630 | 1 324 222 | 0 |
| all full trees with 6 leaves | the same | all | 48 268 | 24 183 988 | 0 |
| all full trees with 7 leaves | the same | all | 287 352 | 421 387 816 | 0 |
| random full trees with 7 to 15 leaves (seed 7) | random closed X with 1 to 5 elements | random | 192 000 | 534 606 | 0 |

In the systematic runs, the program tests every closed Y ⊆ D with X ⊄ Y, not only the maximal sets. It also confirms P(Y) ≠ 0 for every closed Y ⊇ X. In the random run it tests the maximal sets.

**Test B: linear algebra (`extract`).** This test does not use the construction of Test A. Let Z be the closure of X ∪ X'. The rows of a matrix are the joint types of D and Z. The columns are the types over Z of the copies of X and of the copies of each maximal set Y. The row of a copy g(D) has an entry 1 at the type of g(X) and at the type of g(Y) for each Y. By [12d] Lemma 1.3 and Proposition 1.4, some P kills all Y and maps X to c(X, X') if and only if the vector (c(X, X'), 0) lies in the span of the rows. The direction "if" uses the Ramsey property and [Ev] Corollary 1.5 (CITED). If the vector is not in the span, the program computes a certificate and checks it on all rows.

Result: the vector is in the span over the integers, with unit pivots, in every instance. So P exists over every field.

| D | X | instances (D, X, sides) | largest system | failures |
|---|---|---|---|---|
| all full trees with 1 to 4 leaves | all closed X ≠ ∅ | 1 410 | 42 108 rows, 120 552 columns | 0 |
| all full trees with 5 leaves | all closed X with 1 to 3 elements | 2 204 | 13 462 rows, 21 294 columns | 0 |

---

## 4. Claim (C3): spanning

**Notation.** Let I be the orbit of X and let Y be a closed set. Let N be the number of the types of copies of X over Y. The space F^N is the space of the G_Y-invariant functions on I. Let A be the space of the f ∈ F^N that vanish on all vectors c(X_1, X_1') with X_1 ∈ I, for one fixed choice of the sides. Let B be the span of the functions in F^N that depend only on X \ {g}, for a generator g.

**Lemma 4.1 (easy inclusion).** B ⊆ A over every field. *Proof.* Let f depend only on X \ {g}. Pair the set U with U ∪ {g}, for g ∉ U. The sets X_U and X_{U ∪ {g}} have the same image when we forget the element at the place of g. So f has the same value on both, and the signs are opposite. ∎

**Method.** The program lists the N types of X over Y. It lists all joint types of the closure of X ∪ X' and Y. Each joint type gives one equation Σ_U (−1)^{|U|} f(X_U) = 0. The list is complete (Fact 1.2), and the pairs (X, X') form one orbit for a fixed choice of the sides. So the equations define A exactly. The indicator functions of the types of X \ {g} over Y span B. The program compares N − rank(equations) with rank(B). By Lemma 4.1, rank(equations) + rank(B) ≤ N. So the program can stop when the sum is N; this does not change the result. If unit pivots give rank bounds r and s with r + s = N, then dim A = dim B over every field (Fact 1.3 and Lemma 4.1).

The types X at level 3 are the 22 types of closed subsets of the closures of three leaves. Their numbers by size 0, 1, …, 5 are 1, 2, 4, 7, 6, 2. For each X, the program tests every choice of the sides separately: 73 pairs (X, sides). So the result is stronger than the claim for all vectors c(X, X').

| types X | Y | instances (X, sides, Y) | largest N | largest number of equations | dim A < N | equality over every field | failures |
|---|---|---|---|---|---|---|---|
| level 3 (22 types, 73 choices) | all 19 types with 0 to 3 elements | 1 387 | 190 | 1 096 | 331 | all | 0 |
| level 3 | all 40 types with 4 elements | 2 920 | 373 | 3 679 | 1 320 | all | 0 |
| level 3 | all 144 types with 5 elements | 10 512 | 646 | 10 231 | 5 904 | all | 0 |
| level 3 | all 544 types with 6 elements | 39 712 | 1 036 | 24 736 | 26 144 | all | 0 |
| level 3 | all 2 128 types with 7 elements | 155 344 | 1 570 | 53 698 | 114 384 | all | 0 |
| level 3 | all 8 544 types with 8 elements | 623 712 | 2 266 | 107 053 | 497 248 | all but 498 | 0 |
| level 3 | 120 random types of 35 008 with 9 elements (seed 1) | 2 640 | 3 097 | 128 008 | 2 493 | 2 631 | 0 |
| level 3 | 120 random types of 145 792 with 10 elements (seed 1) | 2 640 | 4 036 | 199 276 | 2 486 | 2 576 | 0 |
| level 3 | 60 random types of 615 296 with 11 elements (seed 2) | 1 320 | 5 227 | 348 586 | 1 281 | 1 283 | 0 |
| level 4 (102 types, 533 choices) | all 59 types with 0 to 4 elements | 31 447 | 1 003 | 10 603 | 2 787 | all | 0 |
| level 4 | all 144 types with 5 elements | 76 752 | 2 041 | 37 447 | 14 032 | all | 0 |

The column "dim A < N" counts the instances in which the equations are not trivial. The program uses all equations for |Y| ≤ 5 at level 3 and for |Y| ≤ 4 at level 4. In these runs it also checks B ⊆ A on every equation. In the other runs it stops when rank(equations) + rank(B) = N. In the random runs, the program takes one random choice of the sides for each pair (X, Y). The column "equality over every field" counts the instances that the unit pivots decide. In the other instances the equality holds over F_2, F_3 and F_p with p = 2^31 − 1. I do not know a prime at which it fails.

**Test without the duality (`direct`, second program).** The claim that corresponds to (C3) on vectors is: each vector with zero sums over all classes "same X \ {g}" is a combination of vectors c(X, X'). The second program tests this statement directly. It takes a finite closed set M and a refinement M' of M: above each vertex of M it adds two nodes, each with a new leaf, on alternating sides. It computes a basis of the balanced vectors on the copies of X inside M. It reduces each basis vector modulo the vectors c(X, X') inside M', with g on the left side of g' if the side is free. A success is a proof for the vectors with support in M. It uses neither [Ev] nor joint types. The result:

| windows M | X | instances (M, X, p), p ∈ {2, 3, 1 000 003} | with a non-zero balanced vector | balanced vectors outside the span |
|---|---|---|---|---|
| the 5 full trees with 4 leaves; 100 random closed sets with 3 to 9 elements (seed 1) | the 21 non-empty types | 6 615 | 639 | 0 |
| the 14 full trees with 5 leaves; 20 random closed sets with 3 to 9 elements (seed 2) | the same | 2 142 | 291 | 0 |

The balanced spaces are small here: the dimension is at most 7.

---

## 5. Negative controls (C4)

All controls fail, as they must.

1. *Balance conditions at sets of leaves only.* Replace B by the span B_0 of the functions that depend only on a proper subset of the leaves of X. For X = (x,y) and the two types of triples, and for all five trees Y with four leaves, dim A ≠ dim B_0 over F_2, F_3 and F_p. For the pair, N = 188, dim B_0 = 35, and dim A = 131 for Y = ((l,l),(l,l)) and dim A = 146 for the other four trees. For the triples, dim A lies between 623 and 849, and dim B_0 lies between 433 and 448.
2. *The cherry vector.* Let Y be the closure of x < x' < y < y' with tree ((x,(x',y)),y'). The vector v = (x,y) − (x',y) − (x,y') + (x',y') has sum 0 over every class "same x", "same y" and over the full relation. Its sums over the classes "same y and same node" are not all 0. Over F_2, F_3 and F_p, the program finds an invariant function f that vanishes on all 1978 equations, with f(v) ≠ 0. So v is not in the span of the vectors c(X, X').
3. *The direct test with leaves only.* The second program finds balanced vectors outside the span inside M' in 12 of 300 instances. The eight instances that it prints have X = (x,y). (Outside the span inside M' is not a proof for the whole structure. Control 2 gives the proof.)
4. *Wrong edge, pair of leaves.* Attach x' above meet(x,y), and take X_U as the closure of its two leaves. The easy inclusion fails for all six sets Y that I test. In the exact decision of (C2), no P exists for the two trees D with three leaves. The certificates are checked over F_2, F_3 and F_p.
5. *Wrong edge, two nodes h < g.* Take the new nodes in the order h < g' < h' < g. The easy inclusion fails for all six sets Y, and no P exists. The certificates are checked.
6. *Wrong moves in the products.* If the second new node of a node with two empty sides is above the first new node, 230 of 1030 products for D with four leaves fail: some map is not an isomorphism of finite trees. If the new leaf is attached above the parent of the leaf, 960 of 1030 products fail: some map is not an isomorphism, or the pair (X, X') has a wrong type. The formal products still kill the sets Y in both controls. So the test of the isomorphism is necessary.
7. *Partial cogs.* Take the vector c(X, X') in which one generator g does not move. This vector is not balanced for "same X \ {g}". For all D with two, three and four leaves and all X with at least two generators and at most five elements, no P exists: 12, 152 and 1444 instances over F_2 and F_3, all certificates checked.

---

## 6. Additional test: W = W^eq at level 3

The claims (C1), (C2), (C3) at level 3 give W = W^eq at level 3 by [11c] Corollary 3.6. I test this consequence directly (`level`). W is generated by one or two random vectors on the d-sets of a random tree. S is a tree of leaves. The program computes dim(W ∩ V_S) with [Ev] Theorem 2.8 (CITED; it uses the Ramsey property). It computes dim(W^eq ∩ V_S) from the coefficients at all closed sets, and dim(Ŵ ∩ V_S) from the closures of sets of leaves only.

| d | generators | S | instances | 0 ≠ W ∩ V_S ≠ V_S | W^eq ≠ Ŵ on V_S | W ≠ W^eq on V_S |
|---|---|---|---|---|---|---|
| 2 | trees with 3 to 5 leaves | 5 leaves | 2 000 (seed 1) | 605 | 144 | 0 |
| 3 | trees with 4 or 5 leaves | 5 leaves | 2 000 (seed 1) | 1 244 | 139 | 0 |
| 3 | trees with 4 to 6 leaves | 6 leaves | 600 (seed 2) | 439 | 69 | 0 |
| 4 | trees with 5 leaves | 5 leaves | 1 000 (seed 3) | 236 | 2 | 0 |

The fields are F_2 and F_3, chosen at random. This is a random test, not a proof.

The instances with W^eq ≠ Ŵ show that the closed sets with nodes matter in this test.

---

## 7. Commands and run times

Build in `experiments/local-coefficients`: `cargo build --release --example crel18c_tests --example crel18c_crosscheck` (cargo 1.100.1). I used `CARGO_TARGET_DIR` outside the repository. The main program uses six threads. The times are wall-clock times on a machine with 12 cores. A run with the same arguments gives the same numbers.

| command | purpose | time |
|---|---|---|
| `crel18c_tests relations D` for D = 1, 2, 3 | Section 2 | at most 0.1 s for each type |
| `crel18c_tests relations 4` | Section 2 | 39 s |
| `crel18c_crosscheck count 2`, `count 3` | Fact 1.2 | less than 0.1 s |
| `crel18c_crosscheck classes 2 10 20 1` | Section 2 | 0.1 s |
| `crel18c_crosscheck classes 3 14 12 1` | Section 2 | 20 s |
| `crel18c_tests moves 6 192000 15 5 7` | Section 3, Test A, up to 6 leaves and random | 10 s |
| `crel18c_tests moves 7 0 7 5 1` | Section 3, Test A, up to 7 leaves | 180 s |
| `crel18c_tests extract 1 4 7` | Section 3, Test B | 4.5 s |
| `crel18c_tests extract 5 5 3` | Section 3, Test B | 3.2 s |
| `crel18c_tests span 3 0 3 0 1 1000000 1` | Section 4, all equations | 0.2 s |
| `crel18c_tests span 3 4 5 0 1 1000000 1` | Section 4, all equations | 9.5 s |
| `crel18c_tests span 3 6 6` | Section 4 | 14 s |
| `crel18c_tests span 3 7 7` | Section 4 | 113 s |
| `crel18c_tests span 3 8 8` | Section 4 | 1 050 s |
| `crel18c_tests span 3 9 10 120 1` | Section 4, random | 58 s |
| `crel18c_tests span 3 11 11 60 2` | Section 4, random | 66 s |
| `crel18c_tests span 4 0 4 0 1 1000000 1` | Section 4, level 4, all equations | 36 s |
| `crel18c_tests span 4 5 5` | Section 4, level 4 | 34 s |
| `crel18c_crosscheck direct 2 9 1 100 4` | Section 4, direct test | 1.9 s |
| `crel18c_crosscheck direct 2 9 2 20 5` | Section 4, direct test | 0.9 s |
| `crel18c_tests controls` | Section 5, items 1, 2, 4 to 7 | 3 s |
| `crel18c_crosscheck direct 2 7 2 20 4 1` | Section 5, item 3 | 0.2 s |
| `crel18c_tests level 2 5 5 2000 1` | Section 6 | 2.1 s |
| `crel18c_tests level 3 5 5 2000 1` | Section 6 | 2.6 s |
| `crel18c_tests level 3 6 6 600 2` | Section 6 | 4.6 s |
| `crel18c_tests level 4 5 5 1000 3` | Section 6 | 2.0 s |

Each command in the table finishes. There is no timeout. During the development, one early version of `classes` used a single round of components. It confirmed only a part of the orbitals (for example, 157 and 151 of 363 with 40 trees with 16 leaves). That version gave no contradiction: it found no orbital outside "same X'". The version with repeated rounds confirms all orbitals.

---

## 8. What is not covered

- (C1) at levels d ≥ 5.
- (C2) for trees D with more leaves than in Section 3, except for the random sample. The construction of Test A does not depend on the size of D, but the program does not prove this.
- (C2) for sets X with more than five elements, except for D with at most four leaves (Test B).
- (C3) for closed sets Y with more elements than in Section 4, except for the random samples. At level 3, a failure over F_2, F_3 or F_p with p = 2^31 − 1 needs a set Y with at least 9 elements. A failure over any other field needs at least 8 elements.
- (C3) for types X that do not occur at level 4 (Section 4 also treats all 102 types at level 4 for small Y).
- The Ramsey property of the age, [Ev] and the reconstruction theorem [11c] Corollary 3.6 are CITED. The computations do not test them. Test A, the direct test and Section 2 do not use them.
- The two programs share the author and the reading of the claims. Nobody has reviewed them.
