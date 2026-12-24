# 19a-check. Referee check of `proof/19a-branching-main-step.md`

**Status of this file.** Finished (one run).

**Checked report.** [19a] = `proof/19a-branching-main-step.md`. Other sources: [11a], [11b], [11c] = `proof/11a-imaginaries-d1.md`, `proof/11b-imaginaries-main-step.md`, `proof/11c-imaginaries-reconstruction.md`; [12] = `proof/12-sorts.md`; [12d] = `proof/12d-sorts-refuter.md`; [14b-c] = `proof/14b-acl-computations-check.md`; [18a] = `proof/18a-crel-main-step.md`; [18a-c] = `proof/18a-crel-main-step-check.md`; [Lee] = arXiv:2610.18402v1; the note `experiment.tex` (`thm:criterion`, `rmk:conj-false`). Case (K) is a finite number k ≥ 2 of branches. Case (∞) is infinite branching.

**Verdict marks.** *correct*; *correct after repair* (the repair is in this file); *gap* (a step is missing); *wrong* (a false step or a counterexample); *not checked*.

**Method.** I read [19a] completely. I assumed that each claim is wrong, and I looked for the error. I compared each definition and each citation with its source. I computed every family of Section 3 again by hand. I applied the argument to six structures. I did two examples at d = 3 by hand, one for k = 3 and one for case (∞). I wrote one program, `experiments/local-coefficients/examples/crel19a_referee.py`, from the statements and not from `crel19a_check.py`. I did not read `proof/19b-*` or the programs `crel19b_*`. I did not edit [19a].

---

## 0. Result

**Case (K), every finite k ≥ 2: Theorem A (6.3), Theorem 5.1 and Theorem B (6.4) are correct.**

**Case (∞): Theorem A (6.3), Theorem 5.1 and Theorem B (6.4) are correct.**

I found no error and no gap in the chain of proofs from Section 1 to Theorem 6.4. No step uses the Ramsey property. So row 62 of [12] is settled for every k ≥ 3, at every d and over every field. For d = 2 the orbit of the nodes is one of the 8 orbits of [19a] Section 7.3.

I found one false statement (E1) and three small gaps (G1 to G3). All four are in Section 9, which compares the result with other results. No proof uses them.

| # | claim of [19a] | verdict | where in this file |
|---|---|---|---|
| 1 | Lemma 1.1 (model, homogeneity, age, Setting 1.1 of [11c]) | correct | §1.1 |
| 2 | Lemma 1.2 (the age in case (∞)) | correct | §1.2 |
| 3 | Remark 1.3 | correct | §1.1 |
| 4 | Section 1.2, facts (T1) to (T4) | correct | §1.3 |
| 5 | Section 1.3, closed sets, closure, trees | correct (N2) | §1.4 |
| 6 | Lemma 1.4 and (H) | correct | §1.5 |
| 7 | Lemma 1.5 (E), insertions | correct | §1.5 |
| 8 | Lemma 1.6 (rigidity, a closed set defines only its elements) | correct | §1.6 |
| 9 | Lemma 1.7 ((EI_d) gives (D1) and equivariant codes) | correct | §1.6 |
| 10 | Lemmas 2.1, 2.2, Corollary 2.3 | correct | §2 |
| 11 | Positions, parents, Lemmas 2.4, 2.6 | correct | §2 |
| 12 | Lemma 3.2 (shifts) | correct | §3.1 |
| 13 | Families (F1) to (F5), Lemmas 3.3, 3.4, 3.5 | correct | §3.2, §3.3 |
| 14 | Proposition 3.6 (the cogs are extractable) | correct | §3.4 |
| 15 | Lemma 4.1, Proposition 4.2 (spanning identity) | correct | §4 |
| 16 | Theorem 5.1, Remark 5.2 | correct (N3) | §5 |
| 17 | Lemmas 6.1, 6.2 | correct | §6 |
| 18 | Theorem 6.3 = Theorem A | correct | §6 |
| 19 | Theorem 6.4 = Theorem B | correct | §5, §6 |
| 20 | Section 7 (lists and numbers of orbits) | correct | §7.1 |
| 21 | Section 8 (two examples at d = 2) | correct | §7.1 |
| 22 | Section 9.1, Proposition 9.1 | correct; the name of the failing step is not exact (G1) | §8.1 |
| 23 | Section 9.2 | correct after repair (G2) | §8.3 |
| 24 | Section 9.3 | correct (N4) | §8.4 |
| 25 | Section 9.4 | correct after repair (G3) | §8.5 |
| 26 | Section 9.5, the citations of [Lee] | correct | §1.2 |
| 27 | Section 9.6, third item ([12d] Lemma 4.3) | **wrong in case (∞)** (E1); correct in case (K) | §8.6 |
| 28 | Section 11 (computations) | all printed numbers reproduced (N1) | §10 |

---

## 1. Section 1 of [19a]

### 1.1 Lemma 1.1 and Remark 1.3 — correct

*The language.* It is finite: C, < and, in case (K), the k(k − 1) relations P_ij. L is countable and infinite. The order is lexicographic, so it is linear. So [11c] Setting 1.1 holds if A is homogeneous.

*The place q\*.* C(y'; y'', y) means y' ≠ y'', y' ≠ y and (y'' = y or δ(y'', y) > δ(y', y'')). For y', y'' ≠ y this is δ(y', y) < δ(y'', y). So φ gives an increasing bijection of the finite sets of numbers δ(·, y) and δ(·, y*). If q is not such a number, all elements of M have the value y(q) at q. The new number q* must satisfy y*(q*) = y(q) in case (K). The set of these places is dense, since y* differs from e at finitely many places. Correct.

*The values at q\*.* I checked the three cases: both values are different from y(q); one value is equal to y(q); all values are equal to y(q). In the third case q is not a number δ(y', y), and the choice of q* gives y*(q*) = y(q). In the first two cases P_ij gives the values in case (K). The value x(q) is not a value of M at q by the maximality of q. So in case (K) the value c = x(q) is also new at q*. This is the only place where the finite number of branches could cause a conflict, and there is none.

*The relation C.* I checked the four types of triples (x with y', y'' both in M; one in M; none in M; y' = y''). Correct.

*Is the labelled structure determined by the relations?* Yes. C gives the tree. For an inner node of the tree of a finite substructure, two leaves in different children give the numbers of both children by P_ij. So the full tree with its numbers and the leaf structure determine each other.

*Remark 1.3.* (a) and (b) are correct. For k ≥ 3 the structure (L; C, <) is not homogeneous, and A_k is. The two groups are equal.

### 1.2 Lemma 1.2 and the citations of [Lee] — correct

I read [Lee] Definitions 6.1 to 6.4, Theorem 6.7, Definition 7.2 and Fact 7.3. The axioms (1), (2), (3), (4), (6) are those of [Lee]. The axiom (5) of [Lee] is "binary branching", and [19a] omits it correctly. C^< is the class of [Lee] Definition 6.4 (2). Theorem 6.7 says that C^< is a Ramsey class. The description of Fact 7.3 is correct: the class has labels for the successors, no linear order and no predicate for leaves.

I did each step of the proof again: (i) and (ii) of the transitivity, the inclusion K(x, y) ∪ {z} ⊆ K(x, z), the relation C between classes, and the intervals. All steps are correct. The proof uses |M| ≥ 2 for "≈ is reflexive".

### 1.3 Facts (T1) to (T4) — correct

N(x, q) ⊋ B(x, q) ⊋ N(x, q') ⊋ {x} holds for q < q', and the inclusions are proper since every value occurs at every place. For y, z ∈ T that are disjoint, x ∈ y and x' ∈ z, both y and z lie in a branch of N(x, δ(x, x')). (T4) shows that G acts on T. G preserves the order of the branches, since each branch is convex. In case (K), G preserves the numbers, since it preserves P_ij.

### 1.4 Closed sets — correct

*Closure.* cl(S) adds the nodes in N(S) and branches only. I checked (c3) in the three cases (t is a branch of n and t' ≺ n; t is a branch of n and t' ⊀ n; both are leaves or nodes). cl(S) is closed and it is the least closed set above S. The consequence (cl) is correct. In case (K) condition (c2) holds since all k branches are present. The text gives a reason for (c2) that covers leaves, nodes and, in case (∞), branches. One word on branches in case (K) is missing (N2).

*G_{cl(S)} = G_S.* A node that G_S fixes has fixed branches in case (K), by the numbers. In case (∞) a branch in cl(S) contains an element of S. So G_S fixes it. Correct. This step uses the order of the branches (§8.1).

*A closed set is a tree.* If y ∈ X is a branch, its X-parent is its node by (c1). If y ∈ X has the X-parent n, a node, then y is a branch of n by (c2). Two children of a branch b have their meet inside b. So a branch has at most one child. Correct, also for nodes with no branch in X, for D = ∅ and for D = {leaf}.

### 1.5 Lemma 1.4, (H), Lemma 1.5 (E) — correct

*Lemma 1.4.* The conditions (m1) to (m3) say nothing about the greatest element. So f can send the greatest element anywhere. This is correct, since T has no greatest element and ⊤ is not in T. Injectivity, (c1) to (c4) and the isomorphism follow as stated.

*Nodes with empty branches.* The extension D⁺ adds a leaf inside every branch without a child. In case (∞) it first adds branches until each node has two. So every node of D is the meet of two leaves of Λ, and each branch of D contains a leaf of Λ. So g agrees with f on D. For D = ∅ the statement is trivial.

*(E).* The proof embeds D̂⁺ by Lemma 1.1 and moves the image with (H). It does not need the tree of a special set Λ over D. So gap G1 of [18a-c] does not occur. The case "D̂ has new elements above the greatest element of D" is included, since θ_0 is defined on all of D̂. The condition that D has the relations of D̂ gives (m1) to (m3) for θ_0 restricted to D. The three insertions satisfy this condition.

*Comparison with [14b-c] Lemma 3.1.* That lemma gives (H) for binary trees. [19a] does not cite it. It gives its own proof for both cases, and this proof is complete.

### 1.6 Lemmas 1.6 and 1.7 — correct

*Lemma 1.6 (1), t a node.* E contains no branch of t and has elements in at most one branch of t. So D = cl(E ∪ {t}) has at most one branch of t with an element inside. In case (∞), D has no other branch of t. The new node t* is above t, and t is in the branch of t* with the correct number. If b is the occupied branch of t with child y, then y ≺ b ≺ t ≺ f(b). Correct.

*Lemma 1.6 (1), t a branch.* If its node n is in E, this is case (∞), and E has nothing inside t by (c2). So t moves to a neighbour branch. Correct.

*Lemma 1.6 (3).* G preserves the order of the branches. So g is an automorphism of the tree X, and it is the identity.

*Lemma 1.7.* The proof of [18a] Lemma 1.4 uses the stabiliser of a conjugate, the sizes of X_e and g(X_e), and [18a] Lemma 1.3 (1) to (3). Lemma 1.6 of [19a] gives the same three statements. So the proof carries over. I did this again for each of the three parts.

---

## 2. Section 2 of [19a] — correct

*Lemma 2.1.* The only elements that (c1) to (c4) can ask for are the node n and its branches. After the removal, no branch of n remains, and the remaining elements below n are inside one branch. Correct.

*Lemma 2.2.* This lemma is the core. I did each case again.

- *(∗)* follows from (c1) and (c3).
- *Case (K).* X \ Y contains a leaf or a node: if a branch b is in X \ Y, its node is in X, and it is not in Y by (c4). A minimal node y ∉ Y has its lower leaves and nodes in Y, so they are inside one branch. If this branch is b, X has an element inside b, and it is in Y. So all of Y below y is inside b. This is (c).
- *Case (∞), y = b a branch of n.* If Y has an element inside b, then n ∉ Y by (c2). If b is the only branch of n in X, we get (c) or (e). If X has another branch c of n, Y has nothing in c. A minimal element z of X with z ≼ c gives (a), (b) or (d). A minimal element z that is a branch is empty in X. A minimal element z that is a node has no branch in X. So z gives a generator in each case.
- In (d) the condition "Y has no element inside b" is stated for Y, not only for X. The families need this.

*Which sets can be removed.* A block {n, b} with b occupied has the only branch b of n. If n has a second branch in X, and this branch is empty, then this branch is the generator and n is not removable. So "a node with an empty branch has no node generator" is correct.

*Corollary 2.3.* In case (e) with Y ⊆ X, b is empty in X, so Y has nothing inside b. Then (d) holds. Correct.

*Lemma 2.4.* The parent of a leaf or node generator is a branch with a child in X, or ⊤. So it is not an empty branch, and it is never in a branch generator. The parent of a branch generator is a node, or the branch directly before it. A node with an empty branch in X is in no generator. A parent of a branch generator that is a branch can be empty, or occupied. If it is occupied, then it is in no generator, since a bound block has only one branch. So the choice "last branch generator at n" is correct, also with occupied branches between the empty ones.

*Lemma 2.6.* The relation is invariant and is not equality by Lemma 1.6 (1) and (3). Correct.

---

## 3. Section 3 of [19a]

### 3.1 Lemma 3.2 — correct

(1) I checked (m1) for a branch b that moves: b is the occupied branch of a bound generator, and y_U ≺ b ≺ n ≺ b_U. I checked (m3) for a node with several empty branches b_1 < b_2 < b_3 that all move: b_{i−1} < b_i' < b_i, so every choice keeps the order. (2) The type of a shift over X is unique. In case (K) this needs both numbers 1 and 2 at meet(x, x'), and [19a] fixes both. In case (∞) the branch of n' that contains n has no further invariant. So one type is correct.

### 3.2 The families: the marginals by hand — correct

Let n be a node of D with branches c_1 < … < c_m in D, and let E_i be the content of c_i.

**(F3), free node.** A closed Y that misses n meets mov(γ) in a subset of one E_i, or in ∅. Such a Y contains no branch of n by (c1). So the columns n and E_1, …, E_m and the empty column are enough.

| m | column of n (and its branches) | column of E_1 | column of E_i, i ≥ 2 | empty column |
|---|---|---|---|---|
| 0 (case (∞)) | n − q | – | – | 1 − 1 |
| 1 (case (∞)) | n − q | E_1 − E_1 | – | 1 − 1 |
| 2 | n − q − w_2 + w_2 | E_1 − E_1 − F²_1 + F²_1 | E_2 − E_2' − E_2 + E_2' | 1 − 1 − 1 + 1 |
| 3 | n − q − w_2 + w_2 − w_3 + w_3 | E_1 − E_1 − F²_1 + F²_1 − F³_1 + F³_1 | i = 2: E_2 − E_2' − E_2 + E_2' − F³_2 + F³_2; i = 3: E_3 − E_3' − F²_3 + F²_3 − E_3 + E_3' | 0 |
| m | n − q − Σ_{l ≥ 2} (w_l − w_l) = n − q | 0 | E_i − E_i' − E_i + E_i' − Σ_{l ≥ 2, l ≠ i} (F^l_i − F^l_i) = 0 | 1 − 1 − (m − 1) + (m − 1) = 0 |

In case (K), m = k always, and some E_i are empty. The columns do not change. So the number of occupied branches in D (0, 1, 2, 3 or more) has no influence.

*Each row is a copy.* Index 1: E_1 is in c_1 ≺ n, and n is in d_1. The other E_i' are in d_i. Index (i, 0): E_i ≺ n ≺ q ≺ w_i, and q is in branch i of w_i. Index (i, 1): E_i' ≺ q, and q is in branch i of w_i. The other contents are copies in the correct branches. The order q ≺ w_2 ≺ … ≺ w_m is possible, since w_l is in branch i of w_i for l < i. Correct.

**(F2), bound node with occupied branch c_s.** Column of n: n − n'. A closed Y as in (c) does not meet mov(γ). The elements of E_s do not move, and they stay in branch s of n' ≻ n. In case (∞), D can have more branches of n than X. They move with n. Correct.

**(F4), multiple empty branch.** b − b' with the copy of E_s. n does not move. Correct.

**(F5), single empty branch b = c_s.**

| content of Y in mov(γ) | rows 0, 1, 2, 3 with signs +, −, −, + | sum |
|---|---|---|
| X-part {n, b} | (n, b) − (n, b') − (w, d_s) + (w, d_s) | (n, b) − (n, b') |
| in E_s only (case (e)) | E_s − E_s' − E_s + E_s' | 0 |
| in n, c_i, E_i with i ≠ s (case (d)) | V − V − V° + V° | 0 |
| nothing | 1 − 1 − 1 + 1 | 0 |

In the rows 2 and 3 the sets E_s and E_s' are inside n ≺ d_s. So both rows are copies of D.

### 3.3 Lemmas 3.3, 3.4, 3.5: all families together — correct

*Disjoint moved sets.* α(y) is the least element of X ∪ {⊤} that contains y. For (F2), (F3) and (F5) it is n or a branch of n. For (F4) it is b. For (F1) it is x. Two node or branch generators with a common moved element belong to the same node. A node cannot have two generators of the types (F2), (F3), (F5), and it cannot have one of them together with (F4). Correct.

*Nested generators and chains.* Let z be the D-parent of y, and let the two elements belong to different moved sets, or only one of them move. I checked that z is then the occupied branch c_s of an (F2) generator, or y is the branch b of (F4) and z = n is fixed. In the first case z_λ is z or the branch of n' that contains n. So y_λ ≺ z ≼ z_λ. This covers: a leaf, a free node, a block or a node with a single empty branch directly below a block; chains of blocks; and generators inside E_s of an (F2) generator. In (F3), (F4) and (F5) the moved contents contain no element of X. So no generator is nested there.

*The case that (F5) moves n although n is not in the generator.* X contains n, and n is in mov(γ) only for the generator at n. The D-parent of n is a branch or ⊤. So the images n and w of n fit with (F2) above n. My example in §7.3 is exactly this case.

*Different places of the insertions.* The D-edges above different tops are different. "Directly before b" is a place at the node n, and different empty branches have different places. Correct.

*Killing.* The involution τ of Lemma 3.5 has no fixed point and changes the sign, in all five cases. It does not change y_λ for y ∈ Y. Since the moved sets are disjoint, the other factors do not matter. So every closed Y ⊆ D with X ⊄ Y is killed.

### 3.4 Proposition 3.6 — correct

*P(X).* The terms with a coordinate outside {0, 1} cancel, since (i, 0) and (i, 1), and 2 and 3, agree on X ∩ mov(γ). The remaining family is a shift: for a branch generator, b' is directly before b in D, so it is after π(γ) ∈ D. For a node generator the number of the branch of q (or n') that contains n is the number of Definition 3.1. Correct.

*(2).* [11c] Definition 3.1 asks for one vector for all finite Y ⊆ 𝔖_d. Lemma 3.2 (2) gives this. "y does not define e" is X_e ⊄ X_y by Lemma 1.7 (1). The map y ↦ X_y is an injective G-map on each orbit, so P(X_y) = 0 gives P(y) = 0. So the proof of [18a] Proposition 3.5 (2) carries over. The report identifies e with X_e, so N1 of [18a-c] does not occur again.

---

## 4. Section 4 of [19a] — correct

*Lemma 4.1.* The new element depends only on the parent a, on the type of the generator and on the number s of the position. I checked that it is a shift of each X ∈ S. For a leaf or node generator with top g, g ≼ r(a), and the new node is between r(a) and a. So g and r(a) are in the same branch of it. For a branch generator {b}, let a be the branch directly before b in X. The branches of Y between a and b do not matter: β(a) is before all of them and after a. If b is the first branch of n in X, then β(n) is before all branches of n in Y.

*Several empty branches with occupied branches between them.* Let X have the branches b_1 < b_2 < b_3 of n, with b_1 and b_3 empty and a leaf x in b_2. The parents are π(b_1) = n, π(x) = b_2 and π(b_3) = b_2. The generators x and b_3 have the same parent, but their new elements are a leaf in b_2 and a branch after b_2. So there is no conflict.

*Proposition 4.2.* Let j be the generator of Lemma 2.4, and let X_1, X_2 be j-equivalent. By rigidity they agree at each position outside j. No parent of a generator in U is in j, and the parent of j is not in j. So all new elements agree, and j itself is replaced. So (X_1)_U = (X_2)_U. The sum of u over a j-class is a sum over its elements in S. Correct.

*X_U is in I.* This is Lemma 3.2 (1) for one X and one shift. It does not matter that many X share the new elements.

*The choice of j is necessary.* In §7.4 a wrong j gives a sum that is not 0.

---

## 5. Section 5 and the use of [11c] — correct

- *(D1).* [11c] Convention 1.4 states it for all relevant imaginary orbits. Lemma 1.7 (2) proves this form.
- *Transport.* BLin^eq and Cog^ex are defined by the action of G and by "defines". The bijection e ↦ X_e commutes with F[G]. So the four inclusions of Theorem 5.1 hold on the orbit of codes and on I.
- *Lemma 2.6 uses the definition of BLin^eq with all invariant relations other than equality.* This is [11c] Section 2 and [11a] Definition 1.9.
- *Corollary 3.6.* I read the proofs of [11c] Lemmas 1.5, 2.1, 3.2, 3.3, Theorem 3.4 and Corollary 3.6. The hypotheses are Setting 1.1, (D1), and BLin^eq = Cog^ex on every relevant orbit with at least two elements. They do not contain the Ramsey property, no algebraicity or least supports. The case d = 0 is trivial.
- *The orbits of real tuples.* Theorem 5.1 (1) covers them, so [11c] Theorem 4.4 (a) is not needed.
- *Remark 5.2* is correct. It must say "at least two occupied branches" (N3).

---

## 6. Section 6 of [19a] — correct

*Lemma 6.1.* By (cl), a node enters a closure only through one of its branches or through two of its branches with elements. I checked (a) to (d) and (2). In (b), X has no element inside a branch of n, so only Y can contribute, and Y contributes one branch. In (2), n and b are both removed, so the only elements below n are those of Y inside b. So n ∉ cl(S).

*Lemma 6.2 (1), leaves for k ≥ 3.* The increasing pairs form k(k − 1)/2 orbits. The proof does not use one orbit. It takes a pair w ≡ w' with the branch numbers i, j at the meet. For given u_1, u_2 it takes a node m above both, with u_1, u_2 in branch i, and e in branch j. So (u_1, e) and (u_2, e) are in the orbit of (w, w'), and u_1 ≡ e ≡ u_2. This works if u_1 and u_2 are comparable or equal, and for i > j. Z has no element inside a, so the closures add only one node and its branches. Correct.

*Free nodes.* The pairs are incomparable (the same argument) or comparable. In the second case e is above u_1 and u_2, with both in the branch with the given number. Correct.

*Blocks.* Ω is a chain, and all pairs w ≺ w' form one orbit. In case (K) the number of the branch is s, since y is in branch s of each element of Ω. Correct.

*Branches.* Ω is an open interval of (ℚ, <) with one orbit of increasing pairs. Correct. This step uses that the branches carry only the order (§8.2).

*Lemma 6.2 (2).* If (w, c) ≡ (w_1, c_1) with w_1 not above w, then no element of {w, c} is inside c_1. So c_1 moves alone. So ≡ contains "same node". The quotient is the set of the nodes inside a. {n} is a free node generator of X \ {b}, so (1) applies. So there are exactly three relations.

*Theorem 6.3.* The minimal X, the choice Y = k(X), and G_Y ⊆ K are correct. In the first case K ∩ G_Z contains G_X and an element that moves γ. So its orbit of γ is a class with at least two elements, and by primitivity it is Ω. In the second case the class contains two pairs with different nodes. By Lemma 6.2 (2) it is Ω. In both cases G_Z ⊆ K and |Z| < |X|.

*Search for another open subgroup.* I looked for a subgroup that is not G_X at the places where it could exist:
- the setwise stabiliser of a finite set of leaves, nodes or branches: it is the pointwise stabiliser, by the order;
- the stabiliser of a convex set of branches, for example "the branches before b": it is G_b, and it fixes n;
- the stabiliser of a half-open edge above n, or of the path from n to ⊤: it is G_n;
- the stabiliser of "the branch of n that contains b_1", for b_1 inside n: this branch is in T;
- the stabiliser of a gap between two chosen branches b < b' of n: it fixes b and b', so it is G_{n, b, b'};
- in case (K), the group between G_{(n, i)} and G_n: they are equal by the numbers.
None gives a new group. The program finds none at d = 2 (§9), and the program of [19a] finds none at d = 3 for k = 2, k = 3 and case (∞).

---

## 7. Sections 7 and 8, and two new examples at d = 3

### 7.1 Sections 7 and 8 of [19a] — correct

*k = 2.* With σ = left, the four terms of (F3) are the terms of [18a] Section 3.2 for V = ∅, {ρ_n}, {λ_n}, {λ_n, ρ_n}. Correct.

*Numbers.* I computed the table of Section 7.2 by hand. Let a_l be the number of types of level l. For k = 3: a_2 = 1 + 3 + 3 = 7; a_3 = 21 + 42 + 1 = 64; a_4 = 3·64 + 3·(64 + 49 + 64) + 3·7 = 744. For (∞): a_2 = 1 + 2 + 4 = 7; a_3 = 7 + 28 + 8 = 43; a_4 = 43 + (2·2·43 + 49) + 3·(2·2·7) + 16 = 364. For k = 2: 4, 16, 80. The sums in the last column are correct.

*Lists.* I checked the 8 orbits for k = 3, d = 2; the 19 orbits of triples with 12 or 22 closed subsets; the 12 closed subsets and 8 orbits for (∞), d = 2; and the 8 rows of the table of Section 7.4. All are correct.

*Examples.* The six rows of Section 8.1 and the four rows of Section 8.2 are correct. The argument "the node n must move" is correct: the branch of n that contains x is the image of x under a G_n-map.

### 7.2 New example, k = 3, d = 3: a free node in the middle branch of a node

Let X consist of a node n in branch 2 of a node m, with the three branches of n and of m. X is the image of a triple x_1 < x_2 < o_3 with x_1, x_2 below n. So it is relevant at d = 3. We write (n, m). The generator at n is free. The generator at m is bound with s = 2.

**Extraction.** Let D contain m, n and five leaves: o_1 and o_3 in the branches 1 and 3 of m, and x_1, x_2, x_3 in the branches 1, 2, 3 of n.

*New elements between n and branch 2 of m:* n ≺ q ≺ w_2 ≺ w_3. n is in branch 1 of q. q is in branch 2 of w_2. w_2 is in branch 3 of w_3. The new leaves are x_2', x_3' in the branches 2, 3 of q; f_1, f_3 in the branches 1, 3 of w_2; h_1, h_2 in the branches 1, 2 of w_3. *New elements above m:* a node m' with m in branch 2, and leaves o_1', o_3' in the branches 1, 3 of m'.

| index at n | sign | n | x_1 | x_2 | x_3 | reason |
|---|---|---|---|---|---|---|
| 0 | + | n | x_1 | x_2 | x_3 | – |
| 1 | − | q | x_1 | x_2' | x_3' | x_1 ≺ n, in branch 1 of q |
| (2, 0) | − | w_2 | f_1 | x_2 | f_3 | x_2 ≺ n ≺ q, in branch 2 of w_2 |
| (2, 1) | + | w_2 | f_1 | x_2' | f_3 | x_2' ≺ q, in branch 2 of w_2 |
| (3, 0) | − | w_3 | h_1 | h_2 | x_3 | x_3 ≺ w_2, in branch 3 of w_3 |
| (3, 1) | + | w_3 | h_1 | h_2 | x_3' | x_3' ≺ w_2, in branch 3 of w_3 |

| index at m | sign | m | o_1 | o_3 |
|---|---|---|---|---|
| 0 | + | m | o_1 | o_3 |
| 1 | − | m' | o_1' | o_3' |

All images of n, x_1, x_2, x_3 are in branch 2 of m. m is in branch 2 of m'. So all 12 products are copies of D.

*P(X).* The images of n give n − q − w_2 + w_2 − w_3 + w_3 = n − q. The images of m give m − m'. So P(X) = (n, m) − (q, m) − (n, m') + (q, m'). n is in branch 1 of q, q is below branch 2 of m, and m is in branch 2 of m'. This is the cog of a shift.

*P kills Y.* D has 14 + 48 = 62 closed subsets: 12 inside branch 2 of m, {o_1}, {o_3}, and 12·2·2 that contain m. 8·4 = 32 of them contain X. The other 30 are the following.
- n ∈ Y, m ∉ Y (8 sets). Then o_1, o_3 ∉ Y. The index at m does not change Y. The two signs cancel.
- n ∉ Y (6 sets without m, 16 with m). Then Y contains at most one x_i. The columns are x_1 − x_1 − f_1 + f_1 − h_1 + h_1 = 0, x_2 − x_2' − x_2 + x_2' − h_2 + h_2 = 0, x_3 − x_3' − f_3 + f_3 − x_3 + x_3' = 0, and 1 − 1 − 1 + 1 − 1 + 1 = 0.

**Spanning.** Let Y have the nodes m_1, m_2, f, n_1, n_2: m_1 is in branch 2 of m_2, f is in branch 2 of m_1, n_1 is in branch 1 of f, and n_2 is in branch 3 of f. So n_1 and n_2 are incomparable, and both are in branch 2 of m_1 and of m_2. Let

  u = (n_1, m_1) − (n_2, m_1) − (n_1, m_2) + (n_2, m_2).

The sums for fixed n and for fixed m are 0, so u ∈ B(I). u is not the cog of a shift, since in a cog the two nodes n are comparable. The parent of m_i is ⊤, with greatest element r(⊤) = m_2. The parent of n in (n, m_i) is a_i, branch 2 of m_i, with r(a_1) = f and r(a_2) = m_1. Choose m* above m_2 with m_2 in branch 2. Choose N_1 between f and a_1 with f in branch 1. Choose N_2 between m_1 and a_2 with m_1 in branch 1. Then c(n, m_i) = (n, m_i) − (N_i, m_i) − (n, m*) + (N_i, m*).

| U | sum of u(X) X_U | j |
|---|---|---|
| {n} | (N_1, m_1) − (N_1, m_1) − (N_2, m_2) + (N_2, m_2) = 0 | n |
| {m} | (n_1, m*) − (n_2, m*) − (n_1, m*) + (n_2, m*) = 0 | m |
| {n, m} | (N_1, m*) − (N_1, m*) − (N_2, m*) + (N_2, m*) = 0 | n |

So u = Σ u(X) c(X). In the last row j = m is not allowed: the parent of n is a branch of m. For fixed n_1 the terms are (N_1, m*) − (N_2, m*) ≠ 0.

### 7.3 New example, case (∞), d = 3: a single empty branch below a block

Let X = {m, c, n, b}: c is the only branch of m in X, n is the child of c, b is the only branch of n in X, and b is empty. The level is 1 + 1 + 1 = 3. The generators are {b} (single) and {m, c} (bound). n is not in a generator, but (F5) moves it, and its parent c moves by (F2). So this is the case that I trust least.

**Extraction.** Let D = {m, a, o, c, n, a_1, y, b, x}: a < c are branches of m, o is a leaf in a, a_1 < b are branches of n, y is a leaf in a_1, and x is a leaf in b.

*New elements.* A branch b' of n with a_1 < b' < b and a leaf x' in b'. A node w with n ≺ w ≺ c and branches d_1 < d_2, n in d_2, and a leaf y° in d_1. A node m' above m with branches a° < c°, m in c°, and a leaf o° in a°.

| index at b | sign | n | a_1 | y | b | x |
|---|---|---|---|---|---|---|
| 0 | + | n | a_1 | y | b | x |
| 1 | − | n | a_1 | y | b' | x' |
| 2 | − | w | d_1 | y° | d_2 | x |
| 3 | + | w | d_1 | y° | d_2 | x' |

| index at m | sign | m | a | o | c |
|---|---|---|---|---|---|
| 0 | + | m | a | o | c |
| 1 | − | m' | a° | o° | c° |

In the rows 2 and 3, x ≺ b ≺ n ≺ d_2 and x' ≺ b' ≺ n ≺ d_2. The images n and w of n are inside c, and c ≺ m ≺ c°. So the 8 products are copies of D.

*P(X).* The rows 2 and 3 agree on {n, b}. So P(X) = (m, c, n, b) − (m, c, n, b') − (m', c°, n, b) + (m', c°, n, b'). This is a cog of a shift with the parents π(b) = n and π(m) = ⊤. The node n does not move in it.

*P kills Y.* D has 13 + 39 = 52 closed subsets, and 6·3 = 18 of them contain X. Let Y be one of the other 34.
- n, b ∈ Y (6 sets). If m ∈ Y, then c ∈ Y by (c2) and X ⊆ Y. So m ∉ Y. Then a, o, c ∉ Y. The index at m does not change Y, and the two signs cancel.
- Not both n, b ∈ Y (28 sets). The part of Y in {n, a_1, y, b, x} is ∅, {y}, {x}, {n}, {n, a_1} or {n, a_1, y}. For {x}: x − x' − x + x' = 0. For the other five, the rows 0 and 1 agree, and the rows 2 and 3 agree.

The rows 2 and 3 are necessary in this family. For Y = {m, c, x}, the rows 0 and 1 alone give the four different terms (m, c, x) − (m, c, x') − (m', c°, x) + (m', c°, x').

**Theorem 6.3 for this X.** Let G_X ⊆ K, k ∈ K and k(X) = Y = {m_1, c_1, n_1, b_1} with m_1 inside b. Then X ∩ Y = ∅, and the minimal element b of X \ Y has elements of Y inside. So (e) holds. Z = {m, c}. The elements of Y ∪ Z below n are inside b. So some π ∈ G_{Y ∪ Z} moves n, and it moves (n, b) to a pair with another node inside c. By Lemma 6.2 (2), G_{m, c} ⊆ K. If one keeps n in Z, then every element of G_{Y ∪ Z} fixes b, and the argument stops. The repair in [19a] is necessary, and it works.

### 7.4 New example, case (∞), d = 3: several empty branches at one node

Let X = {n, b_1, b_2, b_3} with three empty branches b_1 < b_2 < b_3. The level is 3. The parents are π(b_1) = n, π(b_2) = b_1, π(b_3) = b_2. Let Y be a node n with the branches p_1 < … < p_8. We omit n. Let

  v = (p_1, p_4) − (p_1, p_5) + (p_2, p_5) − (p_2, p_6) + (p_3, p_6) − (p_3, p_4),

and let u = Σ v(b_1, b_2) [(b_1, b_2, p_7) − (b_1, b_2, p_8)]. The sums over each coordinate are 0. So u ∈ B(I). It has 12 terms and is not the cog of a shift. Let β_0 < p_1, and let β_i be a branch between p_i and p_{i+1}. Write β(p_i) = β_i. The shift of (b_1, b_2, b_3) is (β_0, β(b_1), β(b_2)).

| U | X_U | j | condition on u |
|---|---|---|---|
| {1} | (β_0, b_2, b_3) | 1 | sum over b_1 |
| {2} | (b_1, β(b_1), b_3) | 2 | sum over b_2 |
| {3} | (b_1, b_2, β(b_2)) | 3 | sum over b_3 |
| {1, 2} | (β_0, β(b_1), b_3) | 2 | sum over b_2 |
| {1, 3} | (β_0, b_2, β(b_2)) | 3 | sum over b_3 |
| {2, 3} | (b_1, β(b_1), β(b_2)) | 3 | sum over b_3 |
| {1, 2, 3} | (β_0, β(b_1), β(b_2)) | 3 | sum over b_3 |

All seven sums are 0. For U = {1, 2} the choice j = 1 does not work: for fixed b_2 = p_4 and b_3 = p_7 the terms are (β_0, β_1, p_7) − (β_0, β_3, p_7) ≠ 0. So the choice "last branch generator" in Lemma 2.4 is necessary. If b_2 contains a leaf x that is also a generator, then π(x) = b_2 and π(b_3) = b_2, and b_1 has the parent n. No parent is in a generator, so each j ∈ U works.

The program confirms the examples of §7.2, §7.3 and §7.4.

---

## 8. Does the argument prove too much?

I apply the argument literally. In each case a step fails, and I name it.

### 8.1 Trees without an order — gap G1

*The conclusion is false.* I checked the proof of [19a] Proposition 9.1. The map φ({x, y}) = (x, n) + (y, n) kills Cog^ex. The vector {x, y} − {x', y} is in BLin^eq, since the group is transitive on the triples with C(y; x, x'). For this the group must exchange two branches of a node and fix all leaves outside. This is correct, since the leaves inside a branch form a copy of A. Proposition 9.1 is correct for each k ≥ 2, for (∞) and for every field.

*The step that fails.* [19a] says that Lemma 1.4 has no analogue with (m3). This is not the exact step.
- *Case (∞).* Replace (m3) by "different children of n go to different branches of f(n)". Then Lemma 1.4, (H), (E), the closure operator and Lemma 1.6 (1), (2) stay true for isomorphisms of trees without an order. The step that fails is Lemma 1.6 (3): the closed set {n, b, c} has an automorphism that exchanges b and c. So (EI_2) fails at {x, y}, and Theorem 6.3 fails at "k(X) = X, so K ⊆ G_X".
- *Case (K).* One more step fails: G_{cl(S)} = G_S in Section 1.3. A node does not define its k branches, but (c4) puts them into cl({n}).

### 8.2 Trees whose branches at a node have a finite invariant quotient

[19a] does not study this case. Let A' be A_∞ with one more relation R: for x ≠ y with n = meet(x, y), R(x, y) says that the branches of n that contain x and y are in the same class of an equivalence relation E_n. E_n has exactly two classes, and both are dense in the order of the branches. *A' is homogeneous:* use the model of Lemma 1.1 with a map χ : ℚ → {0, 1} with dense fibres, and let R(x, y) mean that x and y have values with the same χ at δ(x, y). In the proof of Lemma 1.1 the map of the values at q* is increasing and preserves "same χ", so the new value c exists. So A' satisfies [11c] Setting 1.1.

*Theorem 6.3 is false for A'.* Let C be a class of E_n. G_C has index 2 in G_n. G_C fixes no element of T other than n. So G_C is not G_X for a closed X. Also (D1) fails at level 2: C and the other class are in one orbit, and they define each other.

*The steps that fail.* With the tree relations of [19a], (H) fails at once, since an isomorphism of trees does not have to preserve E_n. So add "same class of E" to the relations of a tree and to (m3). Then (H), (E) and Lemma 1.6 are true. A shift of a branch generator must satisfy b' E_n b. Otherwise (F4) and (F5) do not give copies of D if D has other branches of n. Then two steps fail, both at a **single empty branch**.
- *Lemma 6.2 (1), item "Branch generator".* Let K = G_C and X = {n, b} with b ∈ C. This X is minimal with G_X ⊆ K. For k(X) = {n, b''} with b'' ∈ C, position (d) holds, and Lemma 6.1 gives π. But the pairs b_1 < b_2 of branches of n form two orbits, and E_n is an invariant relation on Ω. So the action is not primitive.
- *Lemma 4.1.* The parent of {b} is n. The new branch β(n) must be in the class of b, and the class of b is not a function of n. So no common shift exists for (n, b_1) and (n, b_2) with b_1, b_2 in different classes. This is necessary: (n, b_1) − (n, b_2) is in B(I), but it is not in BLin^eq_F(I), since its sums over the classes of E_n are not 0.

In [19a] the branches of a node carry only the order (ℚ, <). So Ω has one orbit of increasing pairs, and β(n) serves every b. These are the two places where the proof uses this.

If the classes of E_n have names (a colour of each branch), then G_C = G_n, and there is no counterexample. The literal proof fails at Lemma 3.2 (2): for a free node in case (∞), the branch of q that contains n can have two colours. Definition 3.1 must fix one colour, and D must get a branch of n with this colour. I did not write this proof.

### 8.3 (ℚ, E, <) — gap G2

*Finitely many dense classes (n of them, 3 ≤ n < ω), d = 1.* The set of points and classes is a tree with one node, and the classes are its branches. They are not ordered by G. There are two literal versions.
- *Case (K), with (c4).* A closed set that is not empty contains all classes. Then G_{cl(S)} = G_S fails for S = {C}, since G_C moves the other classes for n ≥ 3.
- *Case (∞), without (c4).* The insertion "new branch" fails if D contains all classes. So (F4) fails, and Lemma 1.6 (1) fails: n − 1 classes define the last class. Theorem 6.3 fails for the group of the even permutations of the classes ([18a-c] §9.2).

[19a] Section 9.2 says that no new class exists over D. This is correct. But an earlier statement is already false: Lemma 1.6 (1), or G_{cl(S)} = G_S.

*Infinitely many dense classes, d = 2.* Lemma 1.6 (1) and Sections 3 and 4 hold for finite sets of classes. Lemma 1.6 (3) fails, since an automorphism exchanges two classes. So (EI_2) fails at {C, D}. [19a] is correct.

### 8.4 The structure A_1 of the note

Closed sets are finite sets of points. If a shift is only "all X_U are in I", then Lemma 3.2 (2) fails: two shifts can have different types over X. If a shift comes from a switch, then Lemma 4.1 fails ([18a-c] §9.4). In [19a] a shift has one type (Lemma 3.2 (2)) and a common choice exists (Lemma 4.1). So both steps use the tree. The text of [19a] says only that no common partner for all pairs exists. [18a-c] G3 says why this reason is not complete (N4).

### 8.5 The cherry vector — gap G3

The vector v of [19a] Section 9.4 is not in B(Q), as stated. The text says "W ≠ Ŵ can hold here" without a reason for k ≥ 3 and (∞). *Repair.* The proof of Lemma 1.6 (1) gives infinitely many images t* for a leaf t outside a closed set E. So A has no algebraicity. With Theorem 6.3 we also get (ADpt) of [11c]. So Cog_F(Q) ⊆ BLin^eq_F(Q) ⊆ B(Q) by [11c] Proposition 4.1 and Lemma 2.6. v is in BLin_F(Q) and not in B(Q). So BLin_F(Q) ≠ Cog_F(Q), and by `thm:criterion` some W at a level d ≤ 2 has W ≠ Ŵ. This holds for each k ≥ 2, for (∞) and for every field. ∎

### 8.6 [12d] Lemma 4.3 — error E1

[19a] Section 9.6 says: "[12d] Lemma 4.3 says that the 'special corner' of [12d] never applies to a node n and a set D with leaves in two branches of n." [12d] proves this only if every node has the same **finite** number of branches (example (3) after Lemma 4.3). The proof uses that G_n fixes each branch of n. In case (∞) this is false, and the statement is false.

*Counterexample in case (∞).* Let D = {n, c_1, c_2, y_1, y_2} with leaves y_1 ∈ c_1, y_2 ∈ c_2 and c_1 < c_2. Take a branch d of n with c_1 < d < c_2, and leaves y_1' < y_2' inside d. Let n' = meet(y_1', y_2'). So n' ≺ d.

| copy | sign | n | y_1 | y_2 |
|---|---|---|---|---|
| ∅ | + | n | y_1 | y_2 |
| {1} | − | n | y_1' | y_2 |
| {2} | − | n | y_1 | y_2' |
| corner | + | n' | y_1' | y_2' |

The branches c_1 and c_2 go to the branches that contain the images of y_1 and y_2. All four rows are copies of D. The columns of y_1 and y_2 are 0, and n goes to n' − n ≠ 0. This is a family as in [12d] Proposition 2.2: the faces fix n, and the corner moves it. So the special corner applies to a node with infinite branching. The program confirms it. There is no conflict with Theorem B: n is above n', so n' − n is the cog of a shift of {n'}. ∎

In case (K) the item is correct. No proof of [19a] uses it.

### 8.7 Result

In each case a step fails. The proof uses four facts: G preserves the order of the branches (rigidity); the branches of a node have no other invariant relation (primitivity and common shifts); a new node exists on each edge and, in case (∞), a new branch exists at each place; and one new element next to the parent serves all elements of Y. The first fails in §8.1 and §8.3, the second in §8.2, the third in §8.3, the fourth in §8.4.

---

## 9. The new program (COMPUTED)

`experiments/local-coefficients/examples/crel19a_referee.py` (Python 3, no packages). It works in the model of Lemma 1.1 with dyadic places. The elements of T are sets of leaves, given by a finite prefix. The program computes ≺, meets, branches and closures from this model. It checks "is a copy" with all relations of T, not with (m1) to (m3). So it also tests Lemma 1.4 and (E).

| command | what it checks | result |
|---|---|---|
| `model 1 300` | the leaf x* of the proof of Lemma 1.1, for k = 2, 3, 4, (∞) | 300 extensions for each, no failure |
| `cube 3 400`, part 1 | Lemmas 3.3 to 3.5 and Proposition 3.6 (1) for **all** D with at most 4 leaves and nodes (k = 2, 3), at most 3 (k = 4), at most 6 elements (∞), and all closed X ≠ ∅ in D. The kill condition is checked for all closed Y ⊆ D with X ⊄ Y | 630, 2448, 394 and 1024 pairs (D, X), no failure |
| `cube 3 400`, part 2 | the same for 400 random larger D for each of k = 3, 4, (∞) | no failure; 143 108 sets Y; 645 pairs with nested generators |
| `control 2 60` | w_2, …, w_m below q in (F3), or the indices 0 and 1 only | the first gives a map that is not a copy, the second does not kill all Y, for each of k = 3, 4, (∞) |
| `span 1 150` | (4.1) for vectors of a basis of B(I) on a random Y, over F_2, F_3, F_5, with the shifts of Lemma 4.1 | 3482 vectors, no failure. For 15 225 random vectors on the same sets, (4.1) holds exactly if u ∈ B(I) |
| `span2 7 40` | the same for codes with 2 to 4 generators and many copies in Y | 480 vectors, no failure; 168 with 3 generators and 48 with 4 |
| `relations` | Theorem 6.3 for all groups that contain the stabiliser of a 2-set of leaves. For each orbit of pairs (a, b) it finds the generated relation, and compares it with "same subset on the positions where a and b agree" | 43 (k = 2), 141 (k = 3, all three types), 345 (k = 4, two of the six types), 85 (∞) orbits of pairs; no exception. The numbers agree with [19a] Section 11 |
| `example` | the examples of §7.2 to §7.4 and the special corner of §8.6 | as stated |

These are finite tests. No verdict of this file depends on them.

---

## 10. The computations of [19a]

I ran `crel19a_check.py` on a copy. `count`, `example`, `cube 2 4000` (58 048 sets Y; 3095, 1353, 1191, 363, 545 generators), `control 1 500` (122 of 190, 93 of 157, 153 of 153) and `span 2 1200` (234, 48, 873) give the printed numbers. `relations` gives the printed numbers for k = 2 (D = 2, 3), k = 3 (D = 2, 3), k = 4 (D = 2) and (∞) (D = 2, 3), with no exception. The docstring of the program uses old numbers of the lemmas (N1).

---

## 11. Repairs for [19a]

**Errors.**
1. **E1**, Section 9.6, third item. The statement on [12d] Lemma 4.3 is false in case (∞) (§8.6). Replace the first sentence by: "In case (K), [12d] Lemma 4.3 (example (3)) says that the 'special corner' of [12d] never applies to a node n and a set D with leaves in two branches of n. In case (∞) the lemma does not apply, since G_n moves the branches of n, and a special corner exists."

**Gaps.** None of them is in the chain of proofs from Section 1 to Theorem 6.4.
1. **G1**, Section 9.1, "The step that fails". Name the exact step. In case (∞): Lemma 1.6 (3), since (H), (E) and Lemma 1.6 (1), (2) stay true without an order. In case (K): also G_{cl(S)} = G_S in Section 1.3.
2. **G2**, Section 9.2, first item. Name the first false statement: Lemma 1.6 (1) (n − 1 classes define the last class), or G_{cl(S)} = G_S if one keeps (c4). It is also useful to add the example of §8.2, since it shows where the proof uses that the branches carry only a linear order: Lemma 4.1 and Lemma 6.2 (1), both for a single empty branch.
3. **G3**, Section 9.4. "W ≠ Ŵ can hold here" has no proof for k ≥ 3 and for (∞). Add the argument of §8.5.

**Nits.**
1. **N1**, Section 11 and the program. The docstring says "Lemmas 3.3 to 3.6, Proposition 3.7" and "Theorem 6.1". The report has Lemmas 3.3 to 3.5, Proposition 3.6 and Theorem 6.3. Say in Section 11 that K = 0 is case (∞) in the command `relations K D`.
2. **N2**, Section 1.3, the proof that cl(S) is closed. The reason for (c2) does not cover a branch in case (K) that contains no element of S. Add: "In case (K), (c2) follows from (c4)."
3. **N3**, Remark 5.2. Say "at least two occupied branches".
4. **N4**, Section 9.3. "A common partner for all pairs does not exist" is not the complete reason ([18a-c] G3). Say: "no choice of partners satisfies the claim of Proposition 4.2 ([18a-c] §9.4)".

**Remark that makes the results stronger.** For the reason of [18a-c] R1, Theorem 6.3 gives the complete list of the imaginaries of A_k and A_∞ up to interdefinability: they are the finite closed sets.

---

## 12. What I did not check

- `proof/19b-*` and the programs `crel19b_*`. I did not read them.
- The code of `crel19a_check.py` line by line. I ran it and read its head.
- The Ramsey property of the age of A_k and of A_∞. I read the statements of [Lee], not the proofs. No verdict uses them. I did not look at the paper of M. Sokić.
- The earlier results of [11a], beyond the lemmas that [11c] Corollary 3.6 uses. They have their own check.
- The product of three moves in [12d] Remark 4.4. [19a] does not use it.
- Section 9.1, last item (a generic linear order that is not convex) for k ≥ 3. [19a] makes no claim there.
- The items that [19a] lists as "not treated": parameters, the tree T as a structure, blow-ups.
- A finite instance of W = W^eq. The program tests the main step and the codes, not the reconstruction.
- The coloured version of §8.2. I did not write a complete proof.
