# 02. Does the technique of YBK and HEX prove the conjecture? Gap analysis

This report belongs to the work on Conjecture 2.14 of `experiment.tex`.
It uses the names of `proof/01-technique.md` (report [T]): steps S1 to S19, YBK, HEX, EV.
Report [R] is `proof/04-refutation-nonfree.md`. Its three checks are [R1], [R2], [R3].

**Status marks.** PROVED: this report gives a complete argument. CITED: the statement is in a paper or in a report, at the place given. COMPUTED: checked with the command given in Section 10. OPEN: not known to me.
A "plan" or "sketch" is not a proof.

**Structures.** T1 is the universal homogeneous permutation (A; <, <_2). T2 is the generic partial order with a linear extension. T3 is the generic partial order with an independent generic linear order. A_1, A_2, A_3 are the counterexamples of [R]. A_4 is the separation relation of the circular order of A_1, with the linear order (Proposition 5.4).

---

## 0. Result

1. **Section 6 of [T] is correct** (Proposition 6.9, Theorem 6.10, Lemma 6.11, Corollary 6.12, and also Lemmas 6.4 to 6.7, 6.13, Corollary 6.14 and Lemma 5.1). I found no error. Section 1 gives the check.
2. **The open point (v) of Lemma 6.11 of [T] is closed.** Lemma 1.1 below: under (H1), every tuple has a switch over every finite set, for every arity. So every orbit has a duo orbit, and Theorem 6.10 of [T] applies to every structure with (H1).
3. **There is no conflict between Theorem 6.10 of [T] and the counterexamples.** The main step S7 is false for A_1 and A_2. Proposition 1.3: if an invariant cocycle is not an invariant coboundary, then for some orbit O of pairs the function phi of [R] is a non-zero invariant linear function on the balanced vectors of O, and it vanishes on all cogs. For A_1 the odd square is a balanced vector that is not a combination of cogs. For A_2 the hexagon of [R] is such a vector.
4. **The step that fails is S7 (the main step).** All other steps hold for every structure with (H1), some with a changed proof (Section 2). Inside S7 the failing parts are: in YBK the common top atom of Claim E.4 (S10) and the removal of conflicts (S9); in HEX the normal form of Lemma 4.3 (S13) and the independence claim of Section 5 (S14). S12 is available only for Ramsey structures (Section 3).
5. **The property of free amalgamation that the papers use at this step** is: a new point can be chosen unrelated to given old points, and a one-point extension exists if its sets of pairwise related points are in the class (Section 3.2). A_1 and A_2 do not have it.
6. **The technique extends to T1, T2 and T3, with new proofs of the main step** (Section 4). Lemma 4.1 (slice replacement) and Lemma 4.3 (merging) hold for every structure with (H1) whose relations have arity at most 2 and whose age is determined by its structures with three points. Theorems 4.4, 4.5, 4.6 prove the main step for T1, T2, T3, for all finite S and all degrees. So the claim of the conjecture holds for T1, T2 and T3, for all d and all fields (Corollary 4.8). These proofs do not use the Ramsey property. T3 is not a Ramsey structure. These proofs are new and nobody checked them; the computations of Section 10 agree with them.
7. **The counterexamples are reducts.** A_1, A_2, A_3 are reducts of T1, of T1 with two colours, and of the random ordered graph. Every invariant subspace for A_i is the local closure of itself with respect to this larger structure (Corollary 4.9). The function phi of [R] is a local coefficient of length 0 of the larger structure. This gives an exact test for A_1, A_2, A_3 by linear algebra (Section 10.6). It agrees with all nine complete searches of [R] and decides their undecided instances.
8. **The claim depends on the field.** Proposition 5.3: for A_3 and d = 2 the claim holds in every characteristic different from 2. It fails in characteristic 2 by [R]. This is the behaviour of H^2(A_3; F).
9. **A fourth counterexample, with H^2 = 0.** Proposition 5.4: A_4 is the separation relation of the circular order of A_1, with the linear order. It satisfies (H1) and (H2) for the lengths 1 and 2, it has H^2(A_4; F) = 0 for every field, and the claim fails for d = 2 and every field. A_4 is not primitive on tuples of length 3. The interrupted agent named this structure; its claim is correct.
10. **Repairs** (Section 5). R3 (the main step as hypothesis) is a theorem: the criterion of Section 1.2. R1 (cohomology): the hypothesis holds for all Ramsey structures and for the structures of the two papers, in all degrees and with named points (Lemma 5.1, Corollary 5.2); for d = 2 it is necessary; it is not sufficient (A_4); the technique cannot reach it. R2: the form "W^ / W is a trivial module" is false (A_4, characteristic not 2); the form with reducts is true and trivial. R4 (Ramsey): the claims of [R1], Sections 10.2 and 10.3, are correct; (H1) and (H2) are still needed; R4 is open in general, and the Ramsey property is not necessary (T3; A_3 in characteristic not 2).
11. **Recommended statement** (Section 7): the criterion as a theorem, and R4 as the conjecture: Ramsey, (H1), (H2). I know no sharp statement. **Gaps** of R4 (Section 8): G1, a normal form that allows merging; G2, slice replacement for arity 3 or ages that are not determined by three points; G3, chains of twin pairs over large parameter sets.

---

## 1. Check of Section 6 of [T]

### 1.1 Line-by-line check

I read every statement and every proof of Section 6 of [T], and Lemma 5.1 of [T]. The table gives the result. "Correct" means: the statement is true and the proof is complete.

| Item of [T] | Result | Remarks |
|---|---|---|
| Definition 6.1 (switch) and the three claims after it | correct | pi_j fixes S because S is in D and a_j is outside S. b_j is outside D because pi_j is injective and fixes D minus {a_j}. The b_j are distinct by (sw3). |
| Definition 6.2 (duo orbit, cog) | correct | "one (equivalently every) pair": conjugate the switch with an element of G_S. |
| Lemma 6.4 (extraction) | correct | The induction on k uses (sw1) for the entries in D and (sw3) for the entries b_j with j < k. |
| Lemma 6.5 (minimality) | correct | |
| Lemma 6.6 (balanced) | correct | |
| Lemma 6.7 (lifting) | correct | The map v -> v|_Q' commutes with G_S because an element of G_S maps every orbit O to itself and commutes with the projections. |
| Proposition 6.9 (reconstruction) | correct | The induction is on the list Q_1, ..., Q_t. The step for Q_i needs Lemma 6.7 only for orbits Q' of length at most the length of Q_i. All orbits after Q_i in the list have this property. W^ is a linear subspace because every E_Q is a linear subspace ([R1], Fact 2.1). |
| Theorem 6.10 | correct | (a) => (b) uses W = Cog_F(Q) inside Lin_F binom(A, m). The theorem is stated for S empty only. |
| Lemma 6.11 (i), (ii), (iii) | correct | (iii) uses arity at most 2 exactly once: a partial map is an isomorphism if it preserves the types of pairs. |
| Lemma 6.11 (v) | was OPEN | Now PROVED: Lemma 1.1 below. |
| Corollary 6.12 (d <= 1) | correct | It agrees with [R], Proposition 10.1. |
| Lemma 6.13 (formal part of S14) | correct | For K = all positions, the projection is to the empty tuple. It is zero because the sum of the coefficients of a balanced vector is zero (m >= 1). |
| Corollary 6.14 (length) | correct | |
| Lemma 5.1 of [T] (primitivity over parameters) | correct | |

**Remarks on the text of [T]. None is an error.**

- Conclusion C2 of [T] says that the conjecture "is equivalent to the main step". This is true in the exact form of Theorem 6.10: the cogs are the cogs of all duo orbits of Definition 6.2, and S is empty. It does not say that the main step holds.
- Theorem 6.10 has the hypothesis "every orbit has a duo orbit". By Lemma 1.1 below and Lemma 6.11 (i) of [T], this hypothesis follows from (H1).
- Section 5.6 of [T] says that the main step "does the work of (H2)". The counterexamples show more: under (H1) and (H2) the main step can fail. So the main step is strictly stronger than (H2).

### 1.2 Switches exist under (H1), in every arity

The setting is that of Section 6 of [T]: A is a countable homogeneous structure with finitely many relations, one of them a linear order; S is finite; G_S is the pointwise stabiliser of S. For a finite set X there are finitely many G_X-orbits of k-tuples, for every k.

**Lemma 1.0 (product Ramsey).** For every m >= 1 and every finite set Gamma there is a number N with the following property. Let [N]^(2) be the set of the 2-subsets of {1, ..., N}. For every function chi from ([N]^(2))^m to Gamma there are 3-subsets H_1, ..., H_m of {1, ..., N} such that chi is constant on [H_1]^(2) x ... x [H_m]^(2).

*Proof. The proof is an induction on m; the case m = 1 is the theorem of Ramsey for pairs and finitely many colours (CITED: F. P. Ramsey, On a problem of formal logic, Proc. London Math. Soc. 30, 1930).* Let m >= 2 and let N' be a number for m - 1 and Gamma. Let Gamma' be the finite set of all functions from ([N']^(2))^(m-1) to Gamma. By Ramsey's theorem there is N >= N' such that every colouring of [N]^(2) with colours in Gamma' has a 3-subset H_1 whose three pairs have the same colour. Given chi, colour a pair e by the function chi(e, .) restricted to ([N']^(2))^(m-1). Take H_1 with constant colour chi'. Apply the induction hypothesis to chi'. ∎

**Lemma 1.1 (existence of switches). PROVED.** Suppose that A has no algebraicity (H1). Let a be an S-increasing m-tuple and let D be a finite set that contains S and a. Then a has a switch over D (Definition 6.1 of [T]). So every orbit of S-increasing tuples has a duo orbit (Lemma 6.11 (i) of [T]).

*Proof. The proof builds a grid of copies of the entries of a, and then takes a homogeneous part of the grid.*
Let D' = D minus {a_1, ..., a_m}. Two tuples are *equivalent over D'* if an automorphism that fixes D' pointwise maps one to the other.

*Step 1: a grid.* Let Gamma be the finite set of the G_D'-orbits of 2m-tuples, and let N be the number of Lemma 1.0 for m and Gamma. We choose points c^k_j, for k = 1, ..., m and j = 1, ..., N, such that
(g1) for each k the points c^k_1, ..., c^k_N are distinct;
(g2) for every function f from {1..m} to {1..N}, the tuple (c^1_f(1), ..., c^m_f(m)) is equivalent to a over D'.
The choice is by induction on k. Suppose that the points c^l_j are chosen for l < k, and that every tuple (c^1_f(1), ..., c^(k-1)_f(k-1), a_k, ..., a_m) is equivalent to a over D'. Let X be the union of D', of all c^l_j with l < k, and of {a_(k+1), ..., a_m}. The point a_k is not in X: it is not in D', it differs from a_l for l > k, and it differs from c^l_j because the tuple (..., c^l_j, ..., a_k, ...) is equivalent to a and so has distinct entries. By (H1) the orbit of a_k under G_X is infinite. Choose N distinct points c^k_1, ..., c^k_N in it, and h_j in G_X with h_j(a_k) = c^k_j. Then (c^1_f(1), ..., c^k_f(k), a_(k+1), ..., a_m) is the image under h_f(k) of (c^1_f(1), ..., c^(k-1)_f(k-1), a_k, ..., a_m). Since h_f(k) fixes D', it is equivalent to a over D'.

*Step 2: a homogeneous part.* For pairs j_1 < j_1', ..., j_m < j_m', let chi({j_1, j_1'}, ..., {j_m, j_m'}) be the G_D'-orbit of the 2m-tuple (c^1_j_1, c^1_j_1', ..., c^m_j_m, c^m_j_m'). By Lemma 1.0 there are sets H_k = {j_k < j_k' < j_k''} on whose product chi is constant. Put alpha_k = c^k_j_k, beta_k = c^k_j_k' and gamma_k = c^k_j_k''.

*Step 3: the switch.* Fix k. Replace the k-th pair of (alpha_1, beta_1, ..., alpha_m, beta_m) by (alpha_k, gamma_k), or by (beta_k, gamma_k). The two tuples have the same colour. So some rho_k in G_D' fixes alpha_l and beta_l for all l different from k, and maps alpha_k to beta_k. By (g1), alpha_k and beta_k are distinct. By (g2) some h in G_D' maps (alpha_1, ..., alpha_m) to a. Put b_k = h(beta_k) and pi_k = h rho_k h^(-1). Then pi_k fixes D' and all a_l, b_l with l different from k, and pi_k(a_k) = b_k, which differs from a_k. These are (sw1), (sw2) and (sw3). ∎

**Consequence. PROVED.** Let A satisfy the setting and (H1). Then Theorem 6.10 of [T] holds without its hypothesis on duo orbits:

> for every d_0: (W = W^ for all equivariant W in Lin_F binom(A, d), for all d <= d_0) if and only if (BLin_F(Q) = Cog_F(Q) for every orbit Q of binom(A, m), 1 <= m <= d_0) if and only if (every such BLin_F(Q) is zero or a simple module).

This is the exact form of "the conjecture is equivalent to the main step". I call it the *criterion*.

### 1.3 The tension between Theorem 6.10 and the counterexamples

There is no contradiction. The main step fails for A_1, A_2 and A_3.

**Proposition 1.3 (the cocycle obstruction lives on the balanced vectors). PROVED, with [R] Theorem 2.5 CITED.**
Let A satisfy the setting, (H1), and (H2) for length 1. Let T be an invariant cocycle that is not delta e for any invariant e ([R], Notation 2.1), and let phi_T be the invariant linear function on D of [R], Lemma 2.4. Then there is an orbit O of pairs such that
(a) the restriction of phi_T to BLin_F(O) is not zero;
(b) phi_T is zero on Cog_F(O).
So BLin_F(O) is different from Cog_F(O): the main step fails for S empty and m = 2.

*Proof. The proof runs the first two stages of the reconstruction of Proposition 6.9 of [T] on a vector of D.*
Let W = W_T be the kernel of phi_T in D. By [R], Theorem 2.5 (checked in [R1], Section 7), W is equivariant, W^ = D, and some v in D has phi_T(v) different from 0.
(a) By Corollary 6.12 of [T] and its proof, BLin_E(Q') = Cog_E(Q') for every orbit Q' of points and every coefficient space E. Apply the induction step of Proposition 6.9 of [T] to v, first for the empty tuple and then for every orbit of points. This gives w in W such that u = v - w has all local coefficients of length 0 and 1 equal to zero. For an orbit O of pairs let u_O be the part of u on O. The local coefficients of length 1 are the row sums and the column sums on each orbit O. So u_O is in BLin_F(O) for every O, and u is the sum of the u_O. Since phi_T(w) = 0, phi_T(u) = phi_T(v) is not 0. So phi_T(u_O) is not 0 for some O.
(b) The kernel K of phi_T in BLin_F(O) is an invariant subspace of codimension at most 1. BLin_F(O) contains a cog c of a duo orbit (Lemma 1.1). By (H1) some automorphism g moves an atom of c to a point that is not an atom of c. Then c and gc are linearly independent. So BLin_F(O) has dimension at least 2, and K is not zero. By Lemma 6.5 of [T], K contains Cog_F(O). ∎

**The balanced vectors that are not combinations of cogs.**

- A_1 (PROVED, with [R] Proposition 8.2 CITED and checked in [R1]): O = binom(A_1, 2) is one orbit. Take a < a' < b < b' such that a, a' and b, b' alternate in the circular order. The *odd square* (a, b) - (a, b') - (a', b) + (a', b') is balanced, and phi_T has the value T(a, a', b') - T(a, a', b), which is 1 or -1. By Proposition 1.3 (b) it is not a combination of cogs. Its four tuples are the four mixed tuples of the pair ((a, b), (a', b')), and all of them lie in O. But this pair is not a switch: an automorphism that fixes b and b' and maps a to a' does not exist, because C(a, b, b') and C(a', b, b') differ.
- A_2 (PROVED, with [R] Proposition 8.3 CITED and checked in [R2], Section 10): O = O_+. The hexagon h of [R] is in BLin_F(O_+) and phi_T(h) = -1.
- A_3, characteristic 2 (PROVED, with [R] Proposition 8.2 CITED and checked in [R3], Proposition 10.1): a square with T(a, a', b) different from T(a, a', b').

So the answer to the question of the task is: Theorem 6.10 of [T] is correct, and the main step fails for A_1 with S empty, Q = binom(A_1, 2), and the odd square.

---

## 2. The steps S1 to S19, for every structure with (H1) and (H2)

"Every structure" means: every structure that satisfies the setting of the conjecture, (H1) and (H2). The orbits are G_S-orbits of S-increasing tuples. The status words are those of the structured result: *extends* (same proof), *extends with changes* (I give or cite the changed proof), *gap* (not proved in general, not refuted), *fails* (false for some structure with (H1) and (H2)).

| Step | Status | Reason |
|---|---|---|
| S1 reduction to ordered orbits | extends | Uses finitely many orbits and the order only. The conjecture does not need it. |
| S2 reduction to balanced vectors | extends | Linear algebra. |
| S3 duos and cogs | extends with changes | Replace O-duos by switches and duo orbits (Definitions 6.1, 6.2 of [T]). D1, D2 hold by definition. D4 is formal. D3 ("one orbit of duos") is false in general: T1 has several duo orbits for pairs (Section 10.1). D3 is not needed: Lemma 6.5 of [T]. |
| S4 the fresh twin | extends with changes | The clause "tau(z) is unrelated to Y and to z" has no meaning without free amalgamation (in A_2 every two points are related). What extends is: z has a twin over every finite set, with the same type. This is (H1). |
| S5 duos over every finite parameter set | extends with changes | Lemma 1.1 above, for every arity. The proof is new (product Ramsey). |
| S6 minimality of the cogs | extends | Lemma 6.5 of [T]. |
| S7 main step | **fails** | False for A_1 and A_2 (Section 1.3). True for T1, T2, T3 with a changed proof (Section 4). |
| S8 slices of a balanced vector | extends | Formal. |
| S9 conflicts (Lemmas E.2, E.3) | fails | E.2 (equational conflicts) extends with (H1). E.3 removes a relational conflict with a twin that is unrelated to given atoms. This does not exist in general. T1 and T2 need other procedures (Section 4: sorting, minimal relations). In A_1 and A_2 no procedure exists (Section 3). |
| S10 common top atom (Claim E.4) | fails | Section 3: in A_1 the demands on the atom contradict each other; in A_2 the atom would complete a forbidden structure on four points. |
| S11 slice replacement (Claims E.5, E.6) | gap | Lemma 4.1 below proves it for relations of arity at most 2 and ages that are determined by three points. For other structures it is not proved (gap G2). |
| S12 separating function (EV) | gap | Holds for Ramsey structures (CITED: EV Corollary 1.5; naming constants keeps the Ramsey property). Not available otherwise: A_1 is not a Ramsey structure ([R1], Section 10.2; checked in Section 5.4). For A_1 and the odd square the function exists by an explicit formula (Proposition 3.2). |
| S13 HEX Lemma 4.1 and Lemma 4.3 | fails | Lemma 4.1 is S11 with a prescribed place of the twin. Lemma 4.3 (normal form) fails for A_1: Proposition 3.2. |
| S14 completion (HEX Section 5) | fails | The formal part is Lemma 6.13 of [T]; it extends. The key claim (the type of a mixed tuple over T depends only on the retained entries) uses twins that are free from T. It fails for A_1: Proposition 3.2. |
| S15 projected orbits, local coefficient maps | extends | Definitions. |
| S16 Claim F.4 | extends | Lemma 6.6 of [T]. |
| S17 Claim F.5 | extends with changes | Lemma 6.7 of [T]: duo orbits replace D3. |
| S18 Lemma F.3, Theorem 8.14 | extends | Proposition 6.9 of [T]. Needs S7 as input. |
| S19 length 2^d | extends | Corollary 6.14 of [T]. The upper bound needs S7. The lower bound needs one switch (Lemma 1.1). |

**The test structures.** "yes" means that the step holds, with the proof named.

| Structure | (H1), (H2) | Ramsey | S5 | S11 (Lemma 4.1) | S9, S10 replaced | S7 | Conclusion of the conjecture |
|---|---|---|---|---|---|---|---|
| T1 universal permutation | yes | yes (CITED: Böttcher, Foniok) | yes | yes | yes: sort the second order, then merge | yes, PROVED: Theorem 4.4 | holds for all d and F |
| T2 partial order with a linear extension | yes | yes (CITED: JLNW, Section 2) | yes | yes | yes: minimal relations, then merge | yes, PROVED: Theorem 4.5 | holds for all d and F |
| T3 partial order with an independent order | yes | no (PROVED: Remark 4.7) | yes | yes | yes: sort, minimal relations, merge | yes, PROVED: Theorem 4.6 | holds for all d and F |
| A_1 circular order with a linear order | yes ([R]) | no ([R1]) | yes | not needed for d = 2 | no | **no** | fails for d = 2 |
| A_2 local order with a linear order | yes ([R]) | no (Corollary 5.2) | yes | not needed for d = 2 | no | **no** | fails for d = 2 |
| A_3 two-graph with a linear order | yes ([R]) | no (Corollary 5.2) | yes | not needed for d = 2 | no | no in characteristic 2; yes for m <= 2 in other characteristics (Proposition 5.3) | for d = 2: fails in characteristic 2, holds otherwise |
| A_4 separation relation with a linear order | yes for the lengths 1, 2 (Proposition 5.4); (H2) fails for length 3 | no | yes | not needed for d = 2 | no | **no** | fails for d = 2 |

(H1) for T1 and T3: facts 4.4 (a) and 4.6 (a). (H1) for T2: the note, Lemma `lem:poset-extension`. (H2) for the lengths 1 and 2 is COMPUTED: for T1 and T2 in `README.md` of the crate, for T3 in Section 10.4. Section 4 does not use (H2).

---

## 3. The step that fails for A_1 and A_2

### 3.1 The failing step

The failing step is **S7**: BLin_F(Q) = Cog_F(Q). It fails for S empty, m = 2 (Section 1.3). The other candidates of the task do not fail:

- *Existence of duos*: holds (Lemma 1.1).
- *All duos lie in one orbit* (D3): false in general, and not needed (Lemma 6.5 of [T]).
- *Reconstruction* (Claims F.4, F.5): formal (Lemmas 6.6, 6.7 of [T]).

Inside the two proofs of S7, the following propositions say where the argument stops.

**Proposition 3.1 (A_1, proof of YBK: the common atom does not exist). PROVED.**
Let v be an odd square of A_1 with the points a < a' < b < b'. The partners of b at position 2 are a and a'. The partners of b' are also a and a'. There is no point z that has the type of b over {a, a'} and the type of b' over {a, a'}. The same holds for a and a' at position 1.

*Proof. The types differ in the relation C.* The square is odd. So exactly one of C(a, a', b) and C(a, a', b') holds. A point z with the type of b over {a, a'} has C(a, a', z) if and only if C(a, a', b). ∎

In YBK the new atom of Claim E.4 must be related to the partners of a "exactly as a is" and to the partners of b "exactly as b is". For relations of arity 2 the two demands agree on a common partner p, because the pairs (p, a) and (p, b) lie in one projection of O. For arity 3 the type of a over two partners is not determined by O.

**Proposition 3.2 (A_1, proof of HEX: the normal form does not exist). PROVED.**
Let v be an odd square of A_1. Let p be any point, and let e_p(x, y) = 1 if x L_p y and 0 otherwise, where L_p is the cut of C at p ([R], Lemma 4.3). Let f be the linear function with f(x, y) = e_p(x, y).
(a) f is invariant under the stabiliser of p, f is zero on Cog_F(O), and f(v) is 1 or -1. So the conclusion of S12 holds for U = Cog_F(O), v and every finite T that contains p.
(b) There are no u in BLin_F(O) and tuples b(a) that satisfy the hypotheses (i) and (ii) of Lemma 6.13 of [T] for U = Cog_F(O), v and a finite set T that contains p and the atoms of v.
(c) In particular: if u - v is in Cog_F(O), then the tuples of u do not all lie in one orbit of the stabiliser of p.

*Proof. The proof identifies f with phi on D.* (a) L_p is determined by C and p, so e_p is invariant under the stabiliser of p. By [R], Lemma 4.2, T = delta e_p. By [R], Lemma 2.4 (c), f(w) = phi_T(w) for every w in D. Cog_F(O) and v are in D. By Proposition 1.3 (b), phi_T is zero on Cog_F(O). By [R], Section 8, phi_T(v) is 1 or -1.
(b) Lemma 6.13 of [T] uses S12 only through one function f that is invariant under G_T, zero on U and not zero on v. With the function f of (a), its proof gives f(u) = 0 and f(u) = f(v), a contradiction.
(c) If all tuples of u lie in one orbit of the stabiliser of p, then f is constant on them. Then f(u) is this constant times the sum of the coefficients of u, which is 0. But f(u) = f(v). ∎

So for A_1 the step S12 is not the obstacle for this vector. The obstacle is the output of S13 and S14. In HEX, Lemma 4.3 moves all atoms above T, and Section 5 chooses twins that are free from T. Then the type of a mixed tuple over T is a function of its retained entries. In A_1 the relation C(p, x, y) between a point p of T and two entries of a tuple cannot be made independent of the tuple.

**Proposition 3.3 (A_2, proof of YBK: the common atom completes a forbidden structure). PROVED, with [R] Proposition 8.3 CITED.**
Let h be the hexagon of [R], Proposition 8.3, with the points a_1 < a_2 < a_3 < b_1 < b_2 < b_3.
(a) In a local order, the set of the points with an arc to a given point z contains no cyclic triangle. The same holds for the set of the points with an arc from z.
(b) The arcs among a_1, a_2, a_3 form a cyclic triangle. The arcs among b_1, b_2, b_3 form a cyclic triangle.
(c) So no point z of A_2 has (a_i, z) in O_+ for i = 1, 2, 3, and no point z has (z, b_j) in O_+ for j = 1, 2, 3. Any two of b_1, b_2, b_3 have the partners a_1, a_2, a_3 together. So no two atoms of h at one position can be replaced by one common atom.

*Proof. The proof uses the presentations of [R], Section 6.* (a) Take the presentation (L, c) with z least in L and c(z) = 0 ([R], Lemma 6.1). A point x has an arc to z if and only if c(x) = 1. By the rule (R) of [R], among points of one colour the arcs go from the lower point to the higher point in L. So these points carry a transitive tournament. The second claim is the same with colour 0.
(b) [R] proves that the arcs among the a_i are (a_1, a_2), (a_2, a_3), (a_3, a_1). For the b_j, use the presentation of [R]: L is a_1, b_3, a_3, b_2, a_2, b_1, and b_2 has colour 1, b_1 and b_3 have colour 0. By (R): b_3 and b_1 have equal colours and b_3 is lower, so the arc is (b_3, b_1). b_3 and b_2 have different colours and b_3 is lower, so the arc is (b_2, b_3). b_2 and b_1 have different colours and b_2 is lower, so the arc is (b_1, b_2). This is a cyclic triangle.
(c) follows from (a) and (b). The partners are read from the six pairs of h. ∎

This is the place of YBK, Claim E.4, step (d) of S10. YBK argue: a forbidden structure F in the new structure has all pairs related; two atoms at one position are unrelated; so F has at most one atom per position, and F embeds in A. In A_2 two atoms at one position are always related, and the forbidden structure has three atoms at one position.

### 3.2 The property of free amalgamation that the papers use at this step

Both proofs use the same two properties.

- **(FA1) Unrelated points.** For a point z and finite sets X, Y there is a twin of z over X that is unrelated to z and to Y (YBK Lemma 8.7; HEX: "free from"). So every relation between two atoms that the orbit O does not prescribe can be removed (YBK Lemma E.3), or does not exist for fresh twins (HEX Section 5).
- **(FA2) Local test for one-point extensions.** The class is Forb(F), and every two points of a member of F are related. So a new point with given relations to old points exists as soon as each set of pairwise related points, together with the new point, is in the class. After (FA1) these sets are small: one atom per position.

A_1 has neither property: every three points are related by C or by its reverse, and the class of circular orders is not determined by the sets of pairwise related points. A_2 has neither property: every two points are related by E, and the class of local orders has forbidden tournaments on four points.

T1 and T2 do not have (FA1) either. They have a weaker property that is enough: the age is determined by its structures with three points, and relations that O does not prescribe can be brought into a normal form by other means (Section 4).

### 3.3 The relation between phi on D and the balanced vectors

D is larger than the space of the balanced vectors: D is the local closure of W_T, and the balanced vectors of an orbit O are the vectors of D on O whose local coefficients of length 0 and 1 are all zero. Proposition 1.3 gives the relation:

- the reconstruction of Proposition 6.9 of [T] works for W_T at the lengths 0 and 1 (these stages need only (H1) and (H2) for length 1);
- it fails at the last stage, length 2, because phi_T is a non-zero invariant linear function on BLin_F(O) for some orbit O of pairs;
- phi_T is zero on Cog_F(O). So Cog_F(O), which is the smallest non-zero invariant subspace of BLin_F(O), is a proper subspace.

So every counterexample of the form of [R], Theorem 2.5 is a failure of S7 for S empty and m = 2, and by the criterion of Section 1.2 every failure of the conjecture is a failure of S7 for some orbit.

---

## 4. What the technique does prove: T1, T2 and T3

This section gives a version of the proof of YBK that does not use free amalgamation. It has three parts: slice replacement (Lemma 4.1, the analogue of YBK Lemma 8.8 with Claims E.5, E.6, and of HEX Lemma 4.1), merging (Lemma 4.3, the analogue of YBK Claim E.4), and a normal form that makes merging possible. The first two parts are general. The third part is different for each structure.
The Ramsey property and the theorem of Evans are not used in this section.

### 4.1 Setting of this section

A is a countable homogeneous structure with finitely many relations, one of them a linear order `<`, and with (H1). In addition:

- **(B) binary.** Every relation has arity at most 2.
- **(D3) determined by three points.** A finite structure X in the language of A is in the age of A if and only if every substructure of X with at most three points is in the age of A.

The *type* of a pair (x, y) of points is the isomorphism type of the structure on (x, y), with x and y marked. By (B), a map between finite subsets of A is an isomorphism if and only if it preserves the types of all pairs. By homogeneity, such a map extends to an automorphism.

S is a finite set, Q is a G_S-orbit of S-increasing m-tuples, and Cog_F(Q) is the span of the cogs of all duo orbits of Q (Definition 6.2 of [T]). A *twin pair over S* is a pair (z, z') that lies in a duo orbit of the G_S-orbit of the 1-tuple z. An *atom* of a vector is an entry of a tuple of its support. For a vector v, a position i and an atom z: the *slice* w is the vector of Lin_F Theta with w(t) = v(I_z(t)), where I_z inserts z at position i and Theta is the set of the tuples del_i(a) with a in Q and a_i = z. Theta is one G_(S u {z})-orbit. The *partners* P_i(z) are the atoms of w.

**MS(S', m')** is the statement: BLin_F(Q') = Cog_F(Q') for every G_S'-orbit Q' of S'-increasing m'-tuples.

### 4.2 Slice replacement

**Lemma 4.1 (slice replacement). PROVED.**
Assume (H1), (B), (D3). Let m >= 2, and assume MS(S u {z}, m - 1) for a point z outside S. Let v be in BLin_F(Q), let z be an atom of v at position i, let w be the slice and P = P_i(z). Let z' be a point such that
(i) z' is not in S u P u {z}, and (z', y) has the type of (z, y) for every y in S u P;
(ii) (z, z') is a twin pair over S.
Put v' = v - I_z(w) + I_z'(w). Then all tuples of v' are in Q, v' is in BLin_F(Q), and v - v' is in Cog_F(Q).

The vector v' is v with z replaced by z' at position i. The point z' can be new, or an atom of v.

*Proof. The proof copies the auxiliary atoms of a cog decomposition of the slice to a place where z and z' are twins over them.*

*Step 1: the slice is a sum of cogs.* For j different from i, del_j(w)(t) is the sum of v(a) over all a in Q with a_i = z and with the other entries, except the j-th, given by t. This is a coefficient of del_j(v), so it is 0. Hence w is in BLin_F(Theta). By MS(S u {z}, m - 1), w is a sum of terms alpha_r cog(a^r, b^r), where (a^r, b^r) lies in a duo orbit of Theta with respect to G_(S u {z}).

*Step 2: a structure Y.* Let C_0 be the union of S, {z}, P and of the entries of all a^r, b^r. Let B = S u {z} u P. Let Y be the structure on C_0 and one new point *, defined as follows: on C_0 it is the structure of A; the structure on the single point * is that of z; for y in C_0 minus {z}, the pair (*, y) has the type of (z, y); the pair (z, *) has the type of (z, z'). By (B) this defines Y.
Claim: Y is in the age of A. By (D3) it is enough to look at subsets X of Y with at most three points. If * is not in X, then X is a subset of A. If * is in X and z is not, then the map that sends * to z and fixes the other points is an isomorphism from X to a subset of C_0. If X = {z, *, y}: by (ii) there is a switch z'' of z over S u {z, y} such that (z, z'') lies in the G_S-orbit of (z, z'). Then (z'', y) has the type of (z, y), and (z, z'') has the type of (z, z'). So X is isomorphic to {z, z'', y}. The case X = {z, *} is contained in this.

*Step 3: the copy.* The map that fixes B and sends * to z' is an isomorphism from the substructure B u {*} of Y to the substructure B u {z'} of A: this is (i) and the definition of Y. Since Y is in the age and A is homogeneous, this map extends to an embedding of Y in A. Its restriction to C_0 fixes B and extends to an automorphism h. So h is in G_B, and for every y in h(C_0) minus {z}, the pair (z', y) has the type of (z, y). Also z' is not in h(C_0).
Since h fixes S, z and P, we have h w = w, and w is the sum of the terms alpha_r cog(h a^r, h b^r). The pairs (h a^r, h b^r) lie in the same duo orbits. From now on a^r, b^r denote h a^r, h b^r.

*Step 4: recognition.* Let (a, b) be one of the pairs (a^r, b^r). Let a^ be a with z inserted at position i, and b^ be b with z' inserted at position i. Claim: (a^, b^) lies in a duo orbit of Q, and cog(a^, b^) = I_z(cog(a, b)) - I_z'(cog(a, b)).
Let D' be a finite set that contains S and a^. There is a switch (b''; pi'') of a over D' with (a, b'') in the G_(S u {z})-orbit of (a, b). By (ii) there is a switch z'' of z over D' u b'', given by an automorphism rho, with (z, z'') in the G_S-orbit of (z, z'). For an entry a_j of a, let sigma_j be the map on D' u b'' u {z''} minus {b''_j} that sends a_j to b''_j and fixes the other points. It preserves the types of pairs: for a point y of D' u b'' this holds by pi''_j; for y = z'', the pair (a_j, z'') has the type of (a_j, z) by rho, the pair (b''_j, z'') has the type of (b''_j, z) by rho, and (a_j, z), (b''_j, z) have the same type by pi''_j. So sigma_j extends to an automorphism. These automorphisms and rho show that b'' with z'' inserted at position i is a switch of a^ over D'.
The map that fixes S u a^, sends b''_j to b_j and z'' to z' preserves the types of pairs: on S, a, z, b'' by the choice of b''; the pair (z'', y) for y in S u a has the type of (z, y), which is the type of (z', y) by Step 3; the pair (z'', b''_j) has the type of (z, b''_j), which is the type of (z, b_j) and of (z', b_j); the pair (z, z'') has the type of (z, z'). So (a^, b^) lies in the G_S-orbit of a switch of a^ over D'. Since D' is arbitrary, this orbit is a duo orbit.
The mixed tuples of (a^, b^) are the tuples I_z(a^K) and I_z'(a^K) for the mixed tuples a^K of (a, b). The sign of I_z'(a^K) is the opposite of the sign of a^K in cog(a, b). This gives the formula.

*Step 5.* By Step 4, v - v' = I_z(w) - I_z'(w) is the sum of the terms alpha_r cog(a^r^, b^r^). So it is in Cog_F(Q). All tuples I_z'(t), for t in the support of w, are mixed tuples of the pairs of Step 4, so they are in Q. Cogs are balanced, so v' is balanced. ∎

**Remark.** (D3) is used only in Step 2. (B) is used in Steps 2 and 4. For A_2 the structure Y of Step 2 can be outside the age: (B) holds and (D3) fails.

### 4.3 Unique positions and merging

**Lemma 4.2 (unique positions). PROVED.** Assume the hypotheses of Lemma 4.1 for every atom z. For every v in BLin_F(Q) there is v_0 in BLin_F(Q) with v - v_0 in Cog_F(Q) such that every atom of v_0 occurs at one position only.

*Proof. The proof is Stage 1 of HEX Lemma 4.3.* Suppose that an atom x occurs at two positions, and i is one of them. Let D be S with all atoms of v. The G_S-orbit of x has a duo orbit (Lemma 1.1), and this orbit contains a pair (x, x') such that x' is a switch of x over D. Then x' is outside D, (x', y) has the type of (x, y) for all y in D minus {x}, and x is not a partner of itself. So (i) and (ii) of Lemma 4.1 hold. Replace x by x' at position i. The sum over all atoms of (number of positions of the atom - 1) drops by one. ∎

**Lemma 4.3 (merging). PROVED.** Assume the hypotheses of Lemma 4.1 for every atom z. Let v be in BLin_F(Q) and let i be a position. Suppose that there is a point z* outside S and outside the atoms of v such that, for every atom z of v at position i:
(i) (z*, y) has the type of (z, y) for every y in S u P_i(z);
(ii) (z, z*) is a twin pair over S.
Then v is in Cog_F(Q).

*Proof. The proof replaces all atoms at position i by z*.* Let z_1, ..., z_n be the atoms at position i. Put v_0 = v, and let v_l be v_(l-1) with z_l replaced by z* at position i (Lemma 4.1). The slice of v_(l-1) at z_l is the slice of v at z_l, because the earlier steps change only the slices at z_1, ..., z_(l-1) and at z*. So the partners are the same, and z* is not among them. By Lemma 4.1, v_(l-1) - v_l is in Cog_F(Q). The vector v_n is balanced and has only the atom z* at position i. So del_i(v_n)(t) = v_n(I_z*(t)) = 0 for every t, and v_n = 0. ∎

### 4.4 T1: the universal homogeneous permutation

T1 is the homogeneous structure (A; <, <_2) whose age is the class of all finite sets with two linear orders. More generally, let T1[c] be the homogeneous structure whose age is the class of all finite sets with two linear orders and a partition into c classes U_1, ..., U_c (unary relations). T1 = T1[1].

**Facts (PROVED).** (a) The age has strong amalgamation: amalgamate each order with [R], Lemma 3.1, and keep the classes. So T1[c] exists and has (H1) ([R], Lemma 3.2). (b) (B) holds. (D3) holds: "linear order" is a condition on at most three points. (c) Two points have the same type over S if and only if they are in the same class and in the same cut of S for both orders. (d) Every pair (z, z') of distinct points in one G_S-orbit is a twin pair over S. Proof of (d): let D be a finite set that contains S and z. Add a new point z'' to D: directly next to z in both orders, on the side of z' in each order, and in the class of z. The result is in the age. So z'' exists in A. The map that fixes D minus {z} and sends z to z'' preserves the types of pairs, so z'' is a switch of z over D. The pairs (z, z'') and (z, z') have the same type over S.

**Theorem 4.4 (main step for T1). PROVED.** Let A = T1[c]. For every finite S, every m >= 1 and every G_S-orbit Q of S-increasing m-tuples: BLin_F(Q) = Cog_F(Q).

*Proof. The proof is an induction on m, for all S at the same time. The step sorts some atoms in the second order and then merges all atoms at the last position.*

*Case m = 1.* BLin_F(Q) is spanned by the differences x - y of distinct points of Q. By (d), (x, y) is a twin pair over S, and x - y is its cog.

*Case m >= 2.* Assume MS(S', m - 1) for all finite S'. So Lemmas 4.1, 4.2, 4.3 apply. Let v be in BLin_F(Q). By Lemma 4.2 we can assume that every atom has one position. For a in Q let sigma be the permutation with a_j <_2 a_k if and only if sigma(j) < sigma(k). Let H be the set of the positions k < m with sigma(k) > sigma(m), and let Lo be the set of the positions k < m with sigma(k) < sigma(m).

*Stage 1: sorting.* Treat the positions of H in the order of decreasing sigma, and the atoms of one position in any order. Call an atom *moved* if it was created in this stage, and *unmoved* otherwise. Invariant: in every cut of S for <_2, every moved atom is above every unmoved atom. Let y be the next atom, at position k, and D the union of S and of all current atoms. Let y'' be a new point with: the class of y; directly above y in the order < (with respect to D); in the order <_2, in the cut of S that contains y, above all unmoved atoms of this cut and below all moved atoms of this cut. Such a place exists by the invariant, and y'' exists by fact (a). Check (i) of Lemma 4.1: the types with respect to S and the order < agree. A partner of y at a position j with sigma(j) > sigma(k) lies in H and was treated before; it is moved and above y in <_2, and y'' is below it. A partner at a position j with sigma(j) < sigma(k) is unmoved and below y in <_2, and y'' is above it. (For partners in other cuts of S nothing changes.) Check (ii): fact (d). Replace y by y''. The invariant holds again, and every atom still has one position.
After Stage 1, every atom at a position of Lo is below every atom at a position of H in the order <_2: in one cut of S by the invariant, in different cuts because the cuts of the positions are ordered as sigma.

*Stage 2: merging at position m.* Let z* be a new point with: the class and the two cuts of S of the entries at position m; in <, above all atoms in its cut of S; in <_2, above all atoms at positions of Lo and below all atoms at positions of H. This place exists by Stage 1. Check (i) of Lemma 4.3 for an atom z at position m and a partner y at position k < m: y < z and y < z*; and y <_2 z if and only if k is in Lo, if and only if y <_2 z*. Check (ii): fact (d). By Lemma 4.3, v is in Cog_F(Q). ∎

### 4.5 T2: the generic partial order with a linear extension

T2 is the homogeneous structure (A; ⊏, <) whose age is the class of all finite sets with a strict partial order ⊏ and a linear order < that extends ⊏. I write x ∥ y if x and y are different and not comparable in ⊏.

**Facts.** (a) T2 has (H1) (CITED: the note, Lemma `lem:poset-extension`). (b) (B) and (D3) hold: the axioms speak about at most three points. (c) (PROVED) Every pair (z, z') of distinct points in one G_S-orbit is a twin pair over S. Proof: let D contain S and z. Add z'' directly next to z in <, on the side of z'; give z'' the relations of z to all points of D minus {z}; relate z and z'' by ⊏ as z and z' are related. Transitivity holds because z'' copies z, and the only new pair is (z, z''). The order < extends ⊏ because z'' is directly next to z. So z'' exists, it is a switch of z over D, and (z, z''), (z, z') have the same type over S.

For a in Q and positions j < k write q(j, k) = ⊏ if a_j ⊏ a_k, and q(j, k) = ∥ otherwise. If q(j, k) = ⊏ and q(k, l) = ⊏ then q(j, l) = ⊏.

**Theorem 4.5 (main step for T2). PROVED.** Let A = T2. For every finite S, every m >= 1 and every G_S-orbit Q of S-increasing m-tuples: BLin_F(Q) = Cog_F(Q).

*Proof. The proof is an induction on m, for all S at the same time. The step gives the atoms below the last position the smallest possible relations, and then merges all atoms at the last position.*

*Case m = 1.* As in Theorem 4.4, with fact (c).

*Case m >= 2.* Assume MS(S', m - 1) for all S'. Let v be in BLin_F(Q). By Lemma 4.2 every atom has one position.

*Stage 1: minimal relations.* Treat the positions k = 1, ..., m - 1 in increasing order, and the atoms of one position in any order. An atom is *processed* if it was created in this stage. Let y be the next atom, at position k, with partners P = P_k(y), and let D be the union of S and of all current atoms. Let
Low(y) = { u in D : u = p or u ⊏ p, for some p in S u P with p ⊏ y },
Up(y) = { w in D : w = p or p ⊏ w, for some p in S u P with y ⊏ p }.
Let y'' be a new point with: directly above y in <; u ⊏ y'' exactly for u in Low(y); y'' ⊏ w exactly for w in Up(y); y'' ∥ all other points of D.
This is in the age: Low(y) is closed downwards and lies below y; Up(y) is closed upwards and lies above y; every element of Low(y) is below every element of Up(y), through y. So ⊏ stays transitive and irreflexive. Every u in Low(y) has u < y < y'', and every w in Up(y) has y'' < w, because y'' is directly above y.
Check (i) of Lemma 4.1: for p in S u P, p ⊏ y gives p in Low(y); y ⊏ p gives p in Up(y); p ∥ y gives that p is in neither set; the order < agrees. Check (ii): fact (c). Replace y by y''.

*Claim (C).* Let y'' be a processed atom at position k. Let u be a point of S, or an atom at the time when y'' is created, or a point that is created later in Stage 1. If u ⊏ y'', then u is in S, or u is an atom at a position j < k with q(j, k) = ⊏.
(The claim says nothing about atoms that were replaced before y'' was created. The proof and Stage 2 do not need them: every atom that is present at a later time was present when y'' was created, or was created later.)
Proof of (C), by induction on the time when y'' is created. All atoms at one position have the relations to S that Q prescribes for this position.
Case 1: u is in D when y'' is created. Then u is in Low(y): u = p or u ⊏ p, with p in S u P and p ⊏ y. If p is in S and u is an atom at position j, then a_j ⊏ p ⊏ a_k for a in Q, so j < k and q(j, k) = ⊏. If p is a partner at position j', then p ⊏ y gives j' < k and q(j', k) = ⊏; so p is processed. If u = p we are done. If u ⊏ p, then by (C) for p, u is in S or at a position j < j' with q(j, j') = ⊏, and then q(j, k) = ⊏.
Case 2: u = x'' is created after y'', replacing an atom x at a position k_x >= k. Then y'' is in Up(x): y'' = p or p ⊏ y'', with p in S u P(x) and x ⊏ p. If p is in S: a_(k_x) ⊏ p ⊏ a_k gives k_x < k, a contradiction. If p is a partner of x, its position j_p is greater than k_x, so it is greater than k, and p is not y''. So p ⊏ y''. If p was in D when y'' was created, Case 1 gives j_p < k, a contradiction. If p was created after y'', we have Case 2 for p, at an earlier time than x''; by induction on this time, this is impossible. So Case 2 does not occur. This proves (C).

*Stage 2: merging at position m.* Let D be the union of S and of all atoms. Let
Low* = { u in D : u = y or u ⊏ y for an atom y at a position k < m with q(k, m) = ⊏, or u = s or u ⊏ s for some s in S with s ⊏ a_m },
Up* = { w in D : w = s or s ⊏ w for some s in S with a_m ⊏ s },
where a is any tuple of Q. Let z* be a new point with: in <, in the cut of S of position m, above all atoms of this cut; u ⊏ z* exactly for u in Low*; z* ⊏ w exactly for w in Up*; z* ∥ all other points of D.
This is in the age. Low* is closed downwards, Up* is closed upwards. Every u in Low* is below every w in Up*: an atom y at position k with q(k, m) = ⊏ has y ⊏ s for every s in S with a_m ⊏ s, because a_k ⊏ a_m ⊏ s; and s' ⊏ a_m ⊏ s gives s' ⊏ s. Every u in Low* is below z* in <: u is below or equal to an atom at a position k < m, which is in the cut of position m or in a lower cut, or u is below or equal to a point of S below this cut. Every w in Up* is above the cut. The relations of z* to S are those of position m: if s' is in Low*, then s' ⊏ a_m (directly, or through an atom y at position k with s' ⊏ a_k ⊏ a_m); if s is in Up*, then a_m ⊏ s.
Check (i) of Lemma 4.3 for an atom z at position m and a partner y at position k < m. The order: y < z and y < z*. If q(k, m) = ⊏: y ⊏ z, and y is in Low*. If q(k, m) = ∥: y ∥ z, and we show that y is in neither set. y in Up* gives a_m ⊏ s ⊏ a_k, which is false. y in Low*: if y = y_2 or y ⊏ y_2 for an atom y_2 at a position k_2 with q(k_2, m) = ⊏, then k = k_2, or by (C) q(k, k_2) = ⊏; both give q(k, m) = ⊏. If y ⊏ s ⊏ a_m, then q(k, m) = ⊏. So y ∥ z*. Check (ii): fact (c).
By Lemma 4.3, v is in Cog_F(Q). ∎

### 4.6 T3: the generic partial order with an independent generic linear order

T3 is the homogeneous structure (A; ⊏, <) whose age is the class of all finite sets with a strict partial order ⊏ and any linear order <.

**Facts (PROVED).** (a) Strong amalgamation: on the union of B_1 and B_2, let ⊏ be the transitive closure of the union of the two partial orders. A chain that changes from B_1 to B_2 does so at a point of the intersection, where the two orders agree; so the closure adds no relation inside B_1 or inside B_2 and no cycle. The linear orders amalgamate by [R], Lemma 3.1. So T3 exists and has (H1). (b) (B) and (D3) hold. (c) Every pair of distinct points in one G_S-orbit is a twin pair over S: as for T2, without the condition on <.

For a in Q write j ⊏_Q k if a_j ⊏ a_k. This is a strict partial order on the positions.

**Theorem 4.6 (main step for T3). PROVED.** Let A = T3. For every finite S, every m >= 1 and every G_S-orbit Q: BLin_F(Q) = Cog_F(Q).

*Proof. The proof is the proof of Theorem 4.5 with three changes.* Let i_0 be a position that is maximal for ⊏_Q. The merging is at position i_0. Assume unique positions (Lemma 4.2).
*Change 1: a sorting stage before Stage 1.* Treat the positions m, m - 1, ..., i_0 + 1 in this order. Replace an atom y by a new point y'' with: the relations of y in ⊏ to all points of D minus {y}, and y'' ∥ y; in <, in the cut of S of y, above all unmoved atoms of this cut and below all moved atoms of this cut. This is in the age, because the two orders are independent. (i) holds as in HEX Lemma 4.3: partners at greater positions are moved and above, partners at smaller positions are unmoved and below. After this stage, in every cut of S, every atom at a position greater than i_0 is above every atom at a position at most i_0.
*Change 2: Stage 1.* Treat the positions different from i_0 in an order in which j comes before k whenever j ⊏_Q k. The point y'' is defined as in Theorem 4.5. Claim (C) becomes: if u ⊏ y'', then u is in S or u is an atom at a position j with j ⊏_Q k. The proof is the same: "j < k and q(j, k) = ⊏" becomes "j ⊏_Q k", and a position j' with j' ⊏_Q k is different from i_0 and is treated before k. The result of the sorting stage is kept, because y'' is directly above y in <.
*Change 3: Stage 2.* z* is placed, in its cut of S, above all atoms at positions smaller than i_0 and below all atoms at positions greater than i_0. This is possible by Change 1. Low* uses the positions k with k ⊏_Q i_0. No atom must be above z* in ⊏, because i_0 is maximal. The checks are the same. ∎

**Remark 4.7 (T3 is not a Ramsey structure). PROVED.** Let Z be in the age of T3 and let ≺ be a linear order on Z that extends ⊏. Colour a pair x < y with x ∥ y by 1 if x ≺ y and by 0 otherwise. Let B_1 be the structure on u < v < w with w ⊏ u, u ∥ v, v ∥ w. In a copy of B_1 the pairs (u, v) and (v, w) do not both have colour 1: u ≺ v ≺ w contradicts w ≺ u. Let B_2 be the structure on u < v < w with u ⊏ w, u ∥ v, v ∥ w. In a copy of B_2 they do not both have colour 0. Let B be the disjoint union of B_1 and B_2, with no relation ⊏ between the parts and any order <. Then no copy of B in Z has one colour. So the age is not a Ramsey class.

### 4.7 Consequences

**Corollary 4.8 (the conjecture for T1, T2, T3). PROVED.** Let A be T1[c], T2 or T3. For every d, every field F and every finite S, every G_S-invariant subspace W of the space of S-increasing d-tuples satisfies W = W^. For S empty this is the claim of Conjecture 2.14. The length of Lin_F O is 2^d for every orbit O of d-tuples.

*Proof.* Theorems 4.4, 4.5, 4.6 give the hypothesis of Proposition 6.9 and of Corollary 6.14 of [T]. ∎

This is new for these structures, as far as I know. I recommend an independent check of Lemma 4.1 and of Theorems 4.4 to 4.6. Section 10 gives computations that agree with them.

**Corollary 4.9 (the counterexamples are reducts). PROVED, with YBK Theorem 8.14 CITED for A_3.**
(a) A_1 is the reduct (A; C_L, <) of T1 = (A; <, L): C_L is the circular order of the second order L.
(b) A_2 is the reduct (A; E, <) of T1[2] = (A; <, L, U_1, U_2): E is the tournament with the presentation (L, c), where c is the colour ([R], rule (R)).
(c) A_3 is the reduct (A; R_e, <) of the random ordered graph (A; e, <): R_e is the set of the triples with an odd number of edges.
(d) Let B_i be the structure of which A_i is a reduct. Every Aut(A_i)-invariant subspace W of Lin_F binom(A, d) is equal to its local closure with respect to B_i: the orbits and the local coefficients are those of Aut(B_i).
(e) Let g be a vector with support in a finite set X, and let W be the Aut(A_i)-invariant subspace generated by g. For every structure b of B_i on the set X whose reduct is the structure of A_i on X, some translate h g with h in Aut(A_i) is such that h is an isomorphism from (X, b) to the structure of B_i on h(X). The structures of B_i on the sets h(X), for h in Aut(A_i), are exactly of this form. So W is the Aut(B_i)-invariant subspace generated by these translates.

*Proof. The proof checks the extension property of the reducts.* The age of each reduct is K_1, K_2, K_3. It remains to show: every one-point extension of a finite substructure X of the reduct, inside K_i, comes from a one-point extension of the structure of B_i on X.
(a) Let C' be a circular order on X u {y} that extends C_L on X. Every cut of C_L on X is the restriction of a cut of C': the cuts of a circular order are its rotations ([R], Lemma 4.3), and the rotation that starts at x restricts to the rotation that starts at x. So C' has a cut that restricts to L.
(b) Let E' be a local order on X u {y} that extends E on X, let X be not empty, and let p be the least point of X in L. If (L', c') is a presentation, then so is (L', 1 - c'), because the rule (R) uses only the equality of colours. So [R], Lemma 6.1 holds for both colours of the base point. By this lemma for X u {y}, E' has a presentation (L', c') in which p is the least point and has the colour c(p). Its restriction to X is a presentation of E in which p is the least point and has the colour c(p). By the uniqueness in the lemma for X, this restriction is (L, c).
(c) Let R' be a two-graph on X u {y} that extends R_e on X, and p in X. Put e'(y, p) = 0 and e'(y, x) = [R'(y, x, p)] + e(x, p) modulo 2. Then R_e' agrees with R' on the triples that contain p or lie in X, and so on all triples, by the condition on four points.
So the reduct is homogeneous with age K_i. By Fraïssé's theorem it is A_i.
(d) Aut(B_i) is a subgroup of Aut(A_i). So W is Aut(B_i)-invariant. For B_1 and B_2 use Corollary 4.8. For B_3 use YBK Theorem 8.14 (the random ordered graph is a structure of YBK Theorem 7.3).
(e) The structure (X, b) is in the age of B_i. So there is an embedding j of (X, b) in B_i. Its reduct is an embedding of the structure of A_i on X in A_i. Since A_i is homogeneous, j extends to some h in Aut(A_i). The second claim holds because an automorphism of A_i preserves the reduct. The last claim follows, since W is spanned by the translates h g and is Aut(B_i)-invariant. ∎

Example: for W = W_T in A_1, the orbits of pairs of B_1 are O_+ (x < y and x L y) and O_- (x < y and y L x). The function phi_T is the sum of the coefficients over O_+ ([R], Lemma 2.4 (c)). This is a local coefficient of length 0 of B_1. So the "hidden" function of A_1 is an ordinary local coefficient of T1.

---

## 5. The repairs R1 to R4

### 5.1 R1: a hypothesis on the cohomology of invariant cochains

**Precise statement.** For a finite set S and n >= 0, let C^n_S be the space of the G_S-invariant functions from the S-increasing (n + 1)-tuples to F, and C^(-1)_S = F. Let (delta e)(x_0, ..., x_n) be the sum over i of (-1)^i e(x_0, ..., x_n without x_i). Let H^n_S(A; F) = (kernel of delta on C^n_S) / delta(C^(n-1)_S).

> **R1.** Assume the setting, (H1), (H2) up to d, and H^n_S(A; F) = 0 for all finite S and all n >= 2 with |S| + n <= d. Then W = W^ for every equivariant subspace W of Lin_F binom(A, d).

For d = 2 the new hypothesis is H^2 of [R], Remark 2.6 (S empty).

**What is known.**
- *Necessary for n = 2, S empty* (CITED: [R], Theorem 2.5).
- For n >= 3, or S not empty, I do not know if the hypothesis is necessary (OPEN; [R], Section 10.3 says the same).
- *Sufficient*: OPEN. I have no general argument and no counterexample. Proposition 5.3 below is a case where the hypothesis is sufficient and no other known hypothesis applies. The technique of the papers does not use cohomology, and Section 4 does not either.
- The hypothesis holds in all degrees for the structures of the two papers, for all Ramsey structures, and for T3. This follows from Lemma 5.1.

An *invariant cone over S* is a map p from the finite subsets X of A minus S to non-empty sets of points such that: (c1) p(X) is one G_(S u X)-orbit of points outside S u X; (c2) if X is a subset of X', then p(X') is a subset of p(X); (c3) p(g X) = g p(X) for g in G_S. (In the language of model theory: a G_S-invariant global type that is not realised.)

**Lemma 5.1 (a cone kills the cohomology). PROVED.** If A has an invariant cone over S, then H^n_S(A; F) = 0 for every n >= 1 and every F.

*Proof. The proof is the cone construction of simplicial cohomology.* For a function T on S-increasing (n + 1)-tuples and distinct points y_0, ..., y_n outside S, let T~(y_0, ..., y_n) be the sign of the sorting permutation times the value of T at the sorted tuple. Then delta T = 0 on increasing tuples if and only if the sum over i of (-1)^i T~(y_0, ..., y_(n+1) without y_i) is 0 for all distinct y_0, ..., y_(n+1). Let T be an invariant cocycle. For an S-increasing n-tuple x choose c in p({x_0, ..., x_(n-1)}) and put e(x) = T~(c, x_0, ..., x_(n-1)). By (c1) and the invariance of T this does not depend on c. By (c3), e is G_S-invariant. Let x be an S-increasing (n + 1)-tuple and c in p({x_0, ..., x_n}). By (c2), c can be used for every face of x. The cocycle equation for (c, x_0, ..., x_n) is T~(x) - sum over i of (-1)^i T~(c, x without x_i) = 0. So (delta e)(x) = T(x). ∎

**Corollary 5.2. PROVED, with EV Theorems 1.7 and 1.8 CITED.**
(a) Every Ramsey structure has an invariant cone over every finite S. So H^n_S = 0 for all n >= 1, S, F.
(b) Every structure of YBK Theorem 7.3 and of HEX Theorem 1.1 has an invariant cone over every finite S, by an explicit formula.
(c) T3 has an invariant cone over every finite S.
(d) A_1, A_2, A_3 have no invariant cone over the empty set.

*Proof.* (a) Let Y be the set of all maps p with (c1) and (c2). It is a closed subset of a product of finite sets (there are finitely many G_(S u X)-orbits of points), so it is compact. It is not empty: for finitely many sets X, a point c outside all of them and outside S gives the orbits of c; use compactness. G_S acts continuously on Y by (g p)(X) = g p(g^(-1) X). G is extremely amenable (EV Theorem 1.7, from Kechris, Pestov, Todorcevic) and so is its open subgroup G_S (EV Theorem 1.8). A fixed point is an invariant cone.
(b) Fix a G_S-orbit P of points. Let p(X) be the set of the points c of P such that c is below all points of X in the cut of S of P, and no relation of the free amalgamation class holds for a tuple that contains c and a point of X. This is one orbit; it is not empty by free amalgamation and the generic order; (c2) and (c3) are clear.
(c) The same with: c is below all points of X in its cut of S, and c is related by ⊏ to a point x of X only if this follows from the relations of c and x to S.
(d) For A_1: a cone gives a value t = [C(c, y, z)] for c in p({y, z}), y < z. By (c1) it does not depend on c, and by (c3) it does not depend on the pair, since all pairs are in one orbit. Let y < z < w and c in p({y, z, w}). By (c2), c is in p of every pair. By the formula of [R], Lemma 4.2, for a cut of C, [C(y, z, w)] = [C(c, z, w)] - [C(c, y, w)] + [C(c, y, z)] = t. But [C(y, z, w)] takes both values.
For A_3: in the same way t = [R(c, y, z)] is constant, and the condition on the four points c, y, z, w gives [R(y, z, w)] = 3t = t modulo 2. But R takes both values.
For A_2: by (c1) and (c3), the direction of the arc between c and y, for c in p({y}), does not depend on y. Take a cyclic triangle X and c in p(X). By (c2), c has arcs to all three points of X, or from all three. This contradicts Proposition 3.3 (a). ∎

**Proposition 5.3 (A_3 in characteristic different from 2). PROVED, with YBK Theorem 8.14 CITED.**
Let F be a field of characteristic different from 2, and Q = binom(A_3, 2). Then BLin_F(Q) = Cog_F(Q). So the claim of the conjecture holds for A_3, for d <= 2 and F. In characteristic 2 it fails ([R], Theorem 7.3).

*Proof. The proof computes the local coefficients of Cog_F(Q) with respect to the random ordered graph B_3 = (A; e, <), of which A_3 is a reduct (Corollary 4.9).*
A_3 has one orbit of points and one orbit Q of pairs ([R], Lemma 7.2). By the criterion of Section 1.2 and Corollary 6.12 of [T], the claim for d <= 2 is equivalent to BLin_F(Q) = Cog_F(Q). Put W = Cog_F(Q) and N = BLin_F(Q). W is not zero (Lemma 1.1). W is invariant under Aut(A_3), so under Aut(B_3). By YBK Theorem 8.14, W is the local closure of W with respect to B_3.
B_3 has one orbit of points and two orbits of pairs: O_e (edges) and O_n (non-edges). For a vector v, the local coefficient at a point x has the entries (r^e, c^e, r^n, c^n): the row sums and the column sums of v at x over O_e and over O_n. The local coefficient of length 0 is (s_e, s_n): the sums over O_e and O_n. A vector v is in N if and only if r^e + r^n = 0 and c^e + c^n = 0 at every point; then s_e + s_n = 0.
*Cogs.* Let a < a' < b < b' be points such that no triple of them is in R. Then sq = (a, b) - (a, b') - (a', b) + (a', b') is in W. Proof: in B_3 there are such points that form a duo of YBK (a' is a twin of a, b' is a twin of b, no edges); its automorphisms are in Aut(B_3), so in Aut(A_3), and so this pair of pairs lies in a duo orbit of A_3. All quadruples with the same order and no triple in R are in one orbit of Aut(A_3).
The condition "no triple in R" says: the edges among the four points are the edges between U and its complement, for a subset U of {a, a', b, b'}. Every such graph occurs in A. Take three cases.
- U = {a}: the edges are aa', ab, ab'. At the point b: (a, b) is an edge with coefficient 1, and (a', b) is a non-edge with coefficient -1. So the local coefficient of sq at b is (0, 1, 0, -1).
- U = {b}: the edges are ba, ba', bb'. At the point a: (a, b) is an edge with coefficient 1, and (a, b') is a non-edge with coefficient -1. So the local coefficient at a is (1, 0, -1, 0).
- U = {a, b}: the edges are aa', ab', ba', bb'. The pairs (a, b') and (a', b) are edges with coefficient -1. So (s_e, s_n) = (-2, 2).
Also sq has a coefficient 1 on an edge and on a non-edge in the first case.
*Conclusion.* The sets E of W with respect to B_3 contain: F for O_e and for O_n; the vectors (0, 1, 0, -1) and (1, 0, -1, 0) for the orbit of points; the vector (-2, 2) for the empty tuple. Let v be in N. Its local coefficient at a point is (r^e, c^e, -r^e, -c^e), a combination of the two vectors. Its local coefficient of length 0 is (s_e, -s_e), a multiple of (-2, 2), because 2 is not 0 in F. So v is in the local closure of W with respect to B_3, which is W. ∎

In characteristic 2 the vector (-2, 2) is zero, and the proof stops at the last line. Indeed the sum s_e over the edges is the function phi_T of [R] ([R], Lemma 2.4 (c)).

**Consequences of Proposition 5.3.**
- For A_3 and d = 2, the claim holds if and only if the characteristic of F is not 2, if and only if H^2(A_3; F) = 0 ([R], Section 9.6: the dimensions of H^2 are 1, 0, 0, 0 over F_2, F_3, F_5, Q).
- So the truth of the claim depends on the field. A hypothesis that does not mention F (as "Ramsey", or "invariant cone") cannot be necessary and sufficient.
- A_3 is not a Ramsey structure and has no invariant cone (Corollary 5.2 (d)). So these two properties are not necessary for the claim.
- COMPUTED (Section 10.6): over F_3 and F_5 the main step for A_3 holds on all structures with at most 6 points (pairs), and on samples with 7 and 8 points (pairs and triples).

**Proposition 5.4 (the separation relation: the hypothesis of R1 is not sufficient). PROVED, with [R] CITED.**
Let A_1 = (A; C, <). Let Sep(x, y, z, w) hold if the four points are distinct and exactly one of C(x, z, y), C(x, w, y) holds: the points x, y separate z, w on the circle. Let A_4 = (A; Sep, <).
(a) A_4 is homogeneous. It satisfies the setting, (H1), and (H2) for the lengths 1 and 2. Aut(A_1) is a subgroup of index 2 of Aut(A_4).
(b) A_4 has one orbit of points, one orbit of pairs and one orbit of triples. So every invariant function on pairs or on triples is constant, and H^1(A_4; F) = H^2(A_4; F) = 0 for every field F.
(c) The claim of the conjecture fails for A_4, d = 2 and every field F. Let s(v) be the sum of the coefficients of v, D_0 = { v in D : s(v) = 0 } and W = { v in D_0 : phi_T(v) = 0 }, with D and phi_T as in [R] for A_1. Then W is an equivariant subspace for A_4, its local closure is D_0, and an odd square is in D_0 and not in W.
(d) If the characteristic of F is not 2, then an automorphism of A_4 that is not an automorphism of A_1 acts on D_0 / W as -1.
(e) A_4 is not primitive on tuples of length 3.

*Proof. The proof uses the reversal of the circular order.*
(a) For a circular order C let C^rev(x, y, z) = C(z, y, x). It is the circular order of the reversed linear order. So K_1 is closed under reversal, and (A; C^rev, <) is a homogeneous structure with age K_1. By the theorem of Fraïssé there is a bijection rho of A that preserves < and maps C to C^rev. C and C^rev have the same relation Sep. So rho is in Aut(A_4) and not in Aut(A_1).
A circular order C' on a set with the relation Sep of C is C or C^rev: on four points the relation Sep fixes the cyclic sequence up to reversal; if C' agrees with C on one triple, it agrees with C on every 4-set that contains this triple, so on every triple that shares two points with it, and so on all triples. Hence every element of Aut(A_4) maps C to C or to C^rev, and Aut(A_4) is the union of Aut(A_1) and Aut(A_1) rho.
Homogeneity: let f be an isomorphism between finite substructures X and X' of A_4. It preserves <. The image of C on X is a circular order on X' with the relation Sep, or X has at most three points. In both cases the image is C or C^rev on X'. In the first case f is an isomorphism for A_1 and extends to an element of Aut(A_1). In the second case f rho^(-1), from rho(X) to X', is an isomorphism for A_1; it extends to g in Aut(A_1), and g rho extends f.
(H1) holds because Aut(A_4) contains Aut(A_1). The orbits of points and of pairs are those of A_1 (one orbit each), and an equivalence relation that is invariant for A_4 is invariant for A_1. So (H2) for the lengths 1 and 2 follows from [R], Lemma 5.2.
(b) rho maps a triple with T = 1 to a triple with T = 0. A constant c on triples is delta of the constant c on pairs. A constant c on pairs is a cocycle only for c = 0.
(c) Let g be in Aut(A_4) and not in Aut(A_1), v in D, and p below the support of v. Then g p is below the support of g v, and T(g p, g x, g y) = 1 - T(p, x, y). So phi_T(g v) = s(v) - phi_T(v). Hence D_0 and W are invariant under g, and under Aut(A_1) by [R].
The sets E of W for A_4: E_O = F, because an even square is in W. For the orbit of points, E is F (1, 1): it is inside F (1, 1) because W is in D; and for two disjoint triples t, t' with T = 0 the vector bd(t) - bd(t') is in W and has the local coefficient (1, 1) at the middle point of t. For the empty tuple E is 0. So the local closure of W is the set of the v in D with s(v) = 0, which is D_0. An odd square u is balanced, so it is in D_0, and phi_T(u) is 1 or -1 ([R], Section 8).
(d) By (c), phi_T(g u) = - phi_T(u) for u in D_0. So g u + u is in W.
(e) By (b) all triples are in one orbit. The relation "T has the same value" on this orbit is invariant, because rho changes both values. It has two classes. So it is not J-equality for any J. ∎

**Consequences of Proposition 5.4.**
- The hypothesis of R1 for d = 2 holds for A_4 and the claim fails. So R1 is false as stated. The obstruction of A_4 is the cocycle T of A_1, which is invariant only up to a sign and a constant: 2T - 1 changes its sign under rho. It is a class with coefficients in the sign character of Aut(A_4) / Aut(A_1). In characteristic 2 this character is trivial, and still H^2(A_4; F) = 0.
- By (e), A_4 is not a counterexample to the variant of R1 with (H2) for all lengths. Lemma 6.1 below shows that (H2) for all lengths excludes every obstruction that comes from a subgroup of finite index. For A_1 the crate finds that (H2) holds for length 3 (COMPUTED, Section 10.6). So (H2) for all lengths does not exclude A_1.
- R2a is false in characteristic different from 2: W^ / W is not a trivial module.
- COMPUTED (Section 10.6): the exact test finds the failure of the main step for A_4 on the alternating structure with 4 points, over F_2 and F_3.
- A_4 is a reduct of A_1, so of T1. Corollary 4.9 (d) and (e) hold for A_4 with B = T1, with the same proofs: (d) needs only that Aut(T1) is a subgroup of Aut(A_4), and (e) needs only that A_4 is homogeneous. So R2b describes its invariant subspaces.

**Assessment of R1.** The hypothesis H^2(A; F) = 0 is necessary for d = 2 ([R], Theorem 2.5). It explains the dependence on the field for A_3 (Proposition 5.3). With (H2) up to d only, it is not sufficient (Proposition 5.4). The variant "(H1), (H2) for all lengths, H^n_S(A; F) = 0 for all n and S" agrees with every case that is decided; I have no evidence for it beyond d = 2, and no argument. R1 is not connected with any step of the proof of the papers: the technique cannot reach a statement of this kind. For Ramsey structures all these obstructions vanish: the hypothesis of R1 holds by Corollary 5.2 (a), and an extremely amenable group has no proper open subgroup of finite index (it has a fixed point on the finite set of cosets).

### 5.2 R2: keep (H1), (H2) and weaken the claim

Two precise forms.

> **R2a.** Assume the setting, (H1), (H2) up to d. For every equivariant subspace W of Lin_F binom(A, d), Aut(A) acts trivially on W^ / W. Equivalently: W is the set of the v in W^ with lambda(v) = 0 for every invariant linear function lambda on W^ that is zero on W.

(The equivalence: if the action is trivial, every linear function on W^ that is zero on W is invariant. If W is the common kernel of invariant functions, then g v - v is in W for all v in W^.)
Status: false in characteristic different from 2 (Proposition 5.4 (d): for A_4 the quotient W^ / W has dimension 1 and an automorphism acts as -1). It holds in the examples of [R] where W^ / W is known: W = W_T has W^ / W = F. COMPUTED (Section 10.6): for A_1, A_2, A_3, A_4 and W = Cog_F(Q) for an orbit Q of pairs, the space of the balanced vectors with support in S and its subspace of the combinations of cogs differ by at most one dimension, for all tested S. So a weaker form ("W^ / W has a filtration with quotients of dimension 1") is not excluded. I have no approach by the technique. I do not recommend R2a.

> **R2b.** Let A be a reduct of a homogeneous structure B with finitely many relations, with the same linear order, such that the claim of the conjecture holds for B. Then every Aut(A)-invariant subspace W is the local closure of W with respect to B.

Status: PROVED (it is trivial, because Aut(B) is a subgroup of Aut(A)). It describes all invariant subspaces of A_1, A_2 and A_3 (Corollary 4.9). It moves the problem to the structure B. For the three counterexamples, B is a Ramsey expansion of A.

### 5.3 R3: the main step as the hypothesis

> **R3 (the criterion).** Assume the setting and (H1). Then: W = W^ for all equivariant W in Lin_F binom(A, d), for all d <= d_0, if and only if BLin_F(Q) = Cog_F(Q) for all orbits Q of binom(A, m), 1 <= m <= d_0.

Status: PROVED (Section 1.2). (H2) is not a hypothesis. The technique reaches R3 completely: it is the formal part of both papers. R3 is exact, but it does not say for which structures the main step holds.

### 5.4 R4: add the hypothesis that A is a Ramsey structure

> **R4.** Assume the setting, (H1), (H2) up to d, and that the age of A is a Ramsey class. Then W = W^ for every equivariant subspace W of Lin_F binom(A, d).

**Check of the claims of [R1].**
- [R1], Section 10.2 (A_1 is not a Ramsey structure): correct. I checked the example: with the cut 0, 2, 1, 3 the triples (0, 1, 2) and (0, 1, 3) have the values 0 and 1, and a copy in which all pairs have one colour c has the value c on all triples ([R], Lemma 4.2).
- [R1], Section 10.3 (the cocycle obstruction vanishes for Ramsey structures): correct. The functions e with values in the finite set V form a compact space, the sets X_S are closed and not empty, and a fixed point is an invariant e with delta e = T. Corollary 5.2 (a) gives the same for all degrees and all S.

**(H1) is still needed in R4.** The structure `paired` of the crate (Q x {0, 1} with the lexicographic order, the pairs and the lower points) is a Ramsey structure: its automorphism group is the group of (Q, <), which is extremely amenable (Pestov; EV Theorem 1.7). It has counterexamples for d = 1 (COMPUTED in `README.md`: 292 counterexamples).

**(H2) is still needed in R4.** Q x Q with the lexicographic order and the equivalence relation of equal first coordinates (the task; a Ramsey structure by KPT), d = 1.

**What HEX uses besides the Ramsey property** (steps S12 to S14):
- (X2), (X3) of [T]: slice replacement into a prescribed cut, and recognition of the new cogs. Lemma 4.1 above replaces both, under (B) and (D3), and without a restriction on the place of the twin other than (i) and (ii). For T1 and T2 this part works.
- (X4) of [T]: twins that are free from T. For T1 and T2 there are no free twins. But the normal forms of Section 4 are stronger than what HEX needs: after sorting, all atoms at one position can be merged, and then no separating function is needed.
- The generic order: HEX moves atoms to the top of a cut, position by position. For T1 the same idea works for each order in turn. For T2 the order is not independent of the other relation; the proof of Theorem 4.5 moves each atom only to the place directly above it.

**Assessment of R4.** For T1 and T2 the claim of R4 is true (Corollary 4.8), and the proof does not use the Ramsey property. For a general Ramsey structure, the technique gives S12, and Corollary 5.2 (a) excludes the cocycle obstruction. It does not give S11, S13, S14 (gaps G1, G2, G3 of Section 8). So R4 is OPEN. T3, and A_3 in characteristic different from 2 (Proposition 5.3), show that the Ramsey property is not necessary for the claim.

### 5.5 Comparison

| Repair | Statement | Known | Can the technique reach it? |
|---|---|---|---|
| R1 | (H1), (H2), H^n_S = 0 | necessary for n = 2, S empty; the hypothesis holds for Ramsey structures and for the structures of the papers; it explains the dependence on the field for A_3 (Proposition 5.3); **not sufficient** with (H2) up to d (Proposition 5.4); open with (H2) for all lengths | no |
| R2a | W^ / W is a trivial module | holds for W_T; **false** for A_4 in characteristic different from 2 (Proposition 5.4) | no |
| R2b | description by a structure B of which A is a reduct | PROVED; for A_1, A_4, A_2, A_3 with B = T1, T1, T1[2], random ordered graph | yes, if the main step is known for B |
| R3 | conjecture <=> main step | PROVED | yes, completely |
| R4 | (H1), (H2), Ramsey | true for free amalgamation with a generic order (YBK, HEX), T1, T2; OPEN in general | only where slice replacement and a normal form are available |

---

## 6. Where (H2) enters

1. **Degree one (PROVED).** Let S be finite and Q a G_S-orbit of points. Under (H1): BLin_F(Q) = Cog_F(Q) if and only if G_S is primitive on Q.
   *Proof.* If G_S is primitive on Q: the equivalence relation generated by the pairs of one duo orbit is invariant and not equality, so it has one class, and every difference x - y is a sum of cogs (Corollary 6.12 of [T], with G_S). If ~ is an invariant equivalence relation on Q that is not equality and has more than one class: the vectors with sum 0 on every class form an invariant subspace of BLin_F(Q); it contains x - y for two equivalent points and not x - y' for two points of different classes. So BLin_F(Q) is not simple, and it is not Cog_F(Q) by Lemma 6.5 of [T]. ∎
2. **Degree one over named points.** The induction of both papers (S8) goes from (S, m) to (S u {z}, m - 1). It starts at (empty, d) and ends at (S, 1) with |S| = d - 1. By Lemma 5.1 of [T], (H2) up to d gives that G_S is primitive on its orbits of points for |S| <= d - 1. So (H2) up to d is exactly the hypothesis that the base case of the induction needs.
3. **In the papers** this base case is proved with a fresh free point (HEX p. 8; YBK Claim E.4 with m = 1). Free amalgamation implies (H2).
4. **Higher degree.** In Section 4, (H2) is not a hypothesis: the facts 4.4 (d), 4.5 (c), 4.6 (c) say that every two points of a G_S-orbit form a twin pair, for every finite S. This is much stronger than primitivity. In a general proof, the hypothesis (ii) of Lemma 4.1 needs chains of twin pairs inside an orbit of G_(S u P), where P is a set of partners of any size. (H2) up to d does not give this (gap G3).
5. **(H2) for all lengths excludes subgroups of finite index.**
   **Lemma 6.1 (PROVED).** Let A satisfy the setting and (H1), and let A be primitive on tuples of every length. Then Aut(A) has no proper open subgroup of finite index.
   *Proof. The proof turns the cosets into an equivalence relation on an orbit of tuples.* Let H be an open subgroup of finite index of G = Aut(A). Then H contains G_S for a finite set S. Let a be the increasing tuple of the points of S, and O its orbit. For b = g a and b' = g' a put b ~ b' if g^(-1) g' is in H. This is well defined, because the stabiliser of a is G_S, which is in H. It is an invariant equivalence relation on O, and its number of classes is the index of H. A J-equality has one class (J empty) or infinitely many classes (J not empty; the projection of O to one position is an infinite orbit of points by (H1)). So the index is 1. ∎
   For A_4 the subgroup Aut(A_1) has index 2, and (H2) fails for length 3 (Proposition 5.4 (e)). So with (H2) up to d only, the claim for d can fail because of an equivalence relation on longer tuples.
6. **Is (H2) for length m >= 2 necessary?** It is necessary in the known examples (the note, Example 2.17 and the generic equivalence relation on pairs). I did not prove that a failure of (H2) for length m always gives a proper invariant subspace of BLin_F(Q). OPEN.

---

## 7. The statement that I recommend

I recommend to replace Conjecture 2.14 by one theorem and one conjecture.

> **Theorem (criterion, PROVED; R3).** Let A satisfy the setting and (H1). For every d_0 the following are equivalent.
> (a) For every d <= d_0, every equivariant subspace W of Lin_F binom(A, d) satisfies W = W^.
> (b) For every m with 1 <= m <= d_0 and every orbit Q of binom(A, m): every balanced vector with support in Q is a linear combination of cogs of Q. Here a cog of Q is the alternating sum of the 2^m mixed tuples of a pair (a, b) that lies in a duo orbit (Definition 6.2 of [T]).
> (c) For every such Q, the space of the balanced vectors of Q has no equivariant subspace other than 0 and itself.

> **Conjecture (R4).** Let A satisfy the setting. Suppose that the age of A is a Ramsey class, that A has no algebraicity (H1), and that A is primitive on tuples up to length d (H2). Then every equivariant subspace W of Lin_F binom(A, d) satisfies W = W^, for every field F.

> **Addition for reducts (R2b, PROVED as an implication).** If A is a reduct of a structure B with the same linear order for which the claim holds, then every equivariant subspace of Lin_F binom(A, d) is the local closure of itself with respect to B.

Reasons.
- The conjecture excludes all known counterexamples: A_1, A_2, A_3 have no invariant cone, and every Ramsey structure has one (Corollary 5.2); the automorphism group of A_4 has an open subgroup of index 2 (it contains the pointwise stabiliser of three points), and the automorphism group of a Ramsey structure has none. So A_1, A_2, A_3, A_4 are not Ramsey structures.
- It is true for the structures of YBK and HEX (CITED) and for T1 and T2 (Corollary 4.8). All experiments of the crate on Ramsey structures agree with it.
- All obstructions that I know vanish for Ramsey structures: the cocycle obstruction of [R] (Corollary 5.2 (a)), and its variant with a sign (Proposition 5.4).
- A proof by the technique has a clear form: S12 is available, and the gaps are G1, G2, G3 of Section 8.
- For a structure that is not a Ramsey structure, the addition gives the description in the four counterexamples A_1 to A_4 (Corollary 4.9, Proposition 5.4): the "hidden" functions are local coefficients of a Ramsey structure B.

The conjecture is not sharp. The claim also holds for T3 (Theorem 4.6) and for A_3 in characteristic different from 2 and d = 2 (Proposition 5.3); these are not Ramsey structures. A sharp statement must depend on the field (A_3). The candidate R1 (vanishing of the cohomology of invariant cochains) is necessary for d = 2, and it is not sufficient with (H2) up to d (Proposition 5.4). The variant "(H1), (H2) for all lengths, H^n_S(A; F) = 0 for all n and S" agrees with all decided cases, but I have evidence only for d = 2 and no argument. I do not recommend it as the main statement.

What the technique reaches: the criterion completely; the conjecture for the structures with (B), (D3) and a normal form that allows merging (Section 4). In these cases the Ramsey property is not used.

---

## 8. Gaps, most important first

A gap is a statement that a proof of the recommended conjecture R4 by the technique of the papers needs and that I cannot prove.

**G1. A normal form that allows merging (replaces S9, S10, S13, S14).**
*Statement.* Let A be a Ramsey structure with (H1) and (H2) up to d. Let |S| + m <= d, m >= 2, Q a G_S-orbit of m-tuples, v in BLin_F(Q), and T a finite set that contains S and the atoms of v. Then there are u in BLin_F(Q) with u - v in Cog_F(Q) and, for every tuple a of u, a pair (a, b(a)) in a duo orbit, such that: if two tuples a, a' of u agree outside a non-empty set K of positions, then the mixed tuples a^K and a'^K lie in one G_T-orbit. (With S12 and Lemma 6.13 of [T] this gives v in Cog_F(Q).)
A stronger form without T, which is what Section 4 proves for T1, T2, T3: there are u with u - v in Cog_F(Q), a position i and a point z* that satisfy the hypotheses of Lemma 4.3.
*Why the papers do not give it.* They get it from free amalgamation: unrelated twins (FA1) and the local test (FA2) in YBK; twins that are free from T in HEX. Without free amalgamation the relations between atoms that O does not prescribe must be normalised by an argument that depends on the structure. For A_1 and A_2 the statement is false (Propositions 3.2, 3.3), so a proof must use the Ramsey property, or an equivalent of (FA1) and (FA2).
*Test cases.* In T1: d = 3, F = F_2 or F_3, Q any of the six orbits of triples, all structures S with 7 points; the statement says that every balanced vector with support in S is a combination of translates of one cog. COMPUTED: exact (Section 10.2). In T2: d = 2, Q = the comparable pairs, S = the crown with six points, the vector is the hexagon. COMPUTED: certificate (Section 10.3). Both are now consequences of Theorems 4.4 and 4.5; they are tests of these proofs. The smallest case that no proof covers: a Ramsey structure with (H1) and (H2) whose age is not determined by three points and has no free amalgamation. I know no such structure in the tables of the note.

**G2. Slice replacement outside (B) and (D3) (S11).**
*Statement.* Let A satisfy the setting and (H1). Assume MS(S u {z}, m - 1). Let v, z, i, w, P be as in Lemma 4.1 and let z' satisfy: z' has the type of z over S u P (as a tuple, not only pair by pair), and (z, z') is a twin pair over S. Then v - v' is in Cog_F(Q).
*Why the papers do not give it.* YBK Lemma 8.8 needs arity at most 2 and an unrelated twin. HEX Lemma 4.1 needs a twin that is free from z. Lemma 4.1 above needs (B) and (D3): Step 2 builds the structure Y from its triples, and Step 4 recognises a duo orbit pair by pair. For arity 3 the statement asks for an amalgam of the auxiliary configuration over three pieces; strong amalgamation does not give it.
*Test case.* A_1 is a test of the statement itself (not of R4): d = 2, S empty, z' with the type of z over P. There the statement holds for a direct reason (the slice is a combination of differences of partners, and a square is a cog if its points do not alternate). A test in T1 or T2 is not possible: Lemma 4.1 covers them. The random ordered 3-uniform hypergraph (`hypergraph`) with d = 3 is the smallest case with arity 3 in the crate; there HEX Lemma 4.1 applies only to twins that are free from z.

**G3. Chains of twin pairs (the use of (H2) over large parameter sets).**
*Statement.* Let A be a Ramsey structure with (H1) and (H2) up to d. Let S and P be finite, and let z, z' be points with the same type over S u P. Then there are points z = z_0, z_1, ..., z_n = z', all with the type of z over S u P, such that every (z_k, z_(k+1)) is a twin pair over S.
*Why the papers do not give it.* In the papers a fresh free point is a twin of every point of its orbit that it is not related to; so n = 2 always. Lemma 5.1 of [T] gives the statement from (H2) only if |S u P| + 1 <= d. In Section 4 the statement holds with n = 1.
*Test case.* The random K_3-free ordered graph (`triangle-free`), d = 2, S empty: z and z' adjacent, with the same neighbours in P. Two adjacent points are not a twin pair. A chain is z, z_1, z' with z_1 a new point that is adjacent to no point of {z, z'} and has the neighbours of z in P. For this structure YBK prove the conclusion in another way. In T1 and T2 the statement holds with n = 1 (facts 4.4 (d), 4.5 (c)).

**G4. The separating function for structures that are not Ramsey structures (S12).**
Not a gap of R4. It is one reason why the Ramsey property is in R4. EV, Remarks 2.12, asks the same question for reducts of Ramsey structures and expects a negative answer in positive characteristic.

**Not gaps, but unchecked new proofs.** Lemma 1.1, Lemma 4.1, Theorems 4.4, 4.5, 4.6, Corollary 4.9 and Proposition 5.3 are new and nobody checked them. The computations of Section 10 test them on small cases: Sections 10.2 to 10.4 test the theorems directly, and Section 10.6 compares Theorem 4.4 and Corollary 4.9 with the complete searches of [R].

**Open questions that are not needed for the conjecture.**
- Is "(H1), (H2), an invariant cone over every finite set" enough for the claim, for every field?
- Does (B), (D3), (H1), (H2) imply the claim? Lemma 4.1 holds; the normal form is the open part.
- Is H^n_S = 0 necessary for n >= 3 or S not empty?
- Does a failure of (H2) for length m >= 2 always give a failure of the claim?
- Is there a sharp statement? It must depend on the field (Proposition 5.3), and the cohomology of invariant cochains with coefficients in F is not enough (Proposition 5.4). A test for any candidate: A_3 over F_3 for d = 3. The exact test of Section 10.6 finds no instance that is not exact there.
- The file `examples/refute_hidden_classes.rs` of the interrupted agent names more candidates for counterexamples. Its claim on the separation relation with a linear order is correct (Proposition 5.4). I did not check its other claims.

---

## 9. Answers to the six points of the task

1. Section 6 of [T]: correct. The tension is resolved in Section 1.3: the main step fails for A_1, for O = binom(A_1, 2), S empty, and the odd square.
2. Steps S1 to S19: Section 2.
3. The failing step: S7; inside it S9, S10 (YBK) and S13, S14 (HEX): Section 3.
4. Repairs: Section 5. Recommended: Section 7. The claims of the news on the Ramsey property are checked in Section 5.4.
5. (H2): Section 6.
6. Gaps: Section 8.

---

## 10. Computations

All commands run in `experiments/local-coefficients`. The two new files are `examples/gapanalysis_mainstep.rs` (Sections 10.1 to 10.5) and `examples/gapanalysis_reducts.rs` (Section 10.6).

    cargo build --release --example gapanalysis_mainstep

The program builds, for an orbit Q of d-tuples, a pair (a, b) with 2d points: b_i is directly above a_i in `<`, and b_i has the relations of a_i to all other points. The generator is the cog of this pair. For a structure S, the instance (cog, S) is exact if and only if every balanced vector of Q with support in S is a combination of translates of the cog. "certificate" needs no assumption. "Evans" uses the theorem of Evans and the Ramsey property. For T3 (`poset-free`, `is_ramsey` = false) the program searches certificates only, in windows with at most two more points.

### 10.1 The pairs (a, b)

    timeout 300 ./target/release/examples/gapanalysis_mainstep twins permutation 2

    Q = 2 points; R0 = [[1, 0]] | twins (first) = 4 points; R0 = [[1, 0], [2, 0], [3, 0], [2, 1], [3, 1], [3, 2]]
    Q = 2 points; R0 = [[1, 0]] | twins (last) = 4 points; R0 = [[2, 0], [3, 0], [0, 1], [2, 1], [3, 1], [2, 3]]
    Q = 2 points; R0 = [[0, 1]] | twins (first) = 4 points; R0 = [[1, 0], [0, 2], [1, 2], [3, 2], [0, 3], [1, 3]]
    Q = 2 points; R0 = [[0, 1]] | twins (last) = 4 points; R0 = [[0, 1], [0, 2], [1, 2], [0, 3], [1, 3], [2, 3]]

The two pairs of one orbit Q are not isomorphic. So T1 has more than one duo orbit for pairs (D3 of S3 fails).

### 10.2 The main step in T1

    RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gapanalysis_mainstep run permutation 3 3 7

    universal permutation | d = 3 | F_3 | S: 5040 of the 5040 structures with 7 points | twins: first
    | orbit Q | instances | balanced space not zero | largest dimension | certificate | Evans | counterexample | undecided | seconds |
    | 3 points; R0 = [[1, 0], [2, 0], [2, 1]] | 5040 | 248 | 4 | 4900 | 140 | 0 | 0 | 6.5 |
    | 3 points; R0 = [[1, 0], [2, 0], [1, 2]] | 5040 | 248 | 3 | 4908 | 132 | 0 | 0 | 4.5 |
    | 3 points; R0 = [[1, 0], [0, 2], [1, 2]] | 5040 | 248 | 3 | 4902 | 138 | 0 | 0 | 4.5 |
    | 3 points; R0 = [[2, 0], [0, 1], [2, 1]] | 5040 | 248 | 3 | 4903 | 137 | 0 | 0 | 5.3 |
    | 3 points; R0 = [[0, 1], [2, 1], [0, 2]] | 5040 | 248 | 3 | 4897 | 143 | 0 | 0 | 6.6 |
    | 3 points; R0 = [[0, 1], [0, 2], [1, 2]] | 5040 | 248 | 4 | 4904 | 136 | 0 | 0 | 6.3 |

Further runs with the same form of output; in all of them the columns "counterexample" and "undecided" are 0.

| Command (after `gapanalysis_mainstep`) | Structures S | Result |
|---|---|---|
| `run permutation 2 3 6` | all 720 with 6 points, d = 2, F_3 | 2 orbits; certificate 612 and 621, Evans 108 and 99 |
| `run permutation 3 3 6` | all 720 with 6 points, d = 3, F_3 | 6 orbits; 8 structures with balanced vectors per orbit; all exact |
| `run permutation 3 2 7 100000 last` | all 5040 with 7 points, d = 3, F_2, the other kind of twins | 6 orbits; 248 structures with balanced vectors per orbit; all exact |
| `run permutation 3 3 8 1500` | 1500 of the 40320 with 8 points, d = 3, F_3 | 6 orbits; 177 to 208 structures with balanced vectors per orbit, largest dimension 8; all exact |

### 10.3 The main step in T2

    RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gapanalysis_mainstep crown q

    partial order with a linear extension | Q | cog on 4 points; R0 = [[0, 2], [1, 2], [0, 3], [1, 3]] | S: the crown | balanced vectors in S: dimension 1 | hexagon balanced: true | dim certified 1 | dim omega None | joint types 0 | status Certificate | 0.0 s
    partial order with a linear extension | Q | cog on 4 points; R0 = [[0, 1], [0, 2], [1, 2], [0, 3], [1, 3], [2, 3]] | S: the crown | balanced vectors in S: dimension 1 | hexagon balanced: true | dim certified 0 | dim omega Some(1) | joint types 340 | status Evans | 0.0 s
    partial order with an independent linear order | Q | cog on 4 points; R0 = [[0, 2], [1, 2], [0, 3], [1, 3]] | S: the crown | balanced vectors in S: dimension 1 | hexagon balanced: true | dim certified 1 | dim omega None | joint types 0 | status Certificate | 0.0 s

The crown has the points a_1 < a_2 < a_3 < b_1 < b_2 < b_3 with a_i ⊏ b_j if and only if i differs from j. The hexagon is the alternating sum of the six comparable pairs. It is not a combination of squares inside the crown. With one more point above a_1, a_2, a_3 it is a sum of three cogs. This is the merging of Lemma 4.3. Compare with the hexagon of A_2, where no such point exists (Proposition 3.3). The same command with `2` in place of `q` gives the same statuses over F_2.

| Command | Structures S | Result |
|---|---|---|
| `run partial-order 2 3 6` | all 4824 with 6 points, d = 2, F_3 | 2 orbits; all exact (certificate 4823 and 4279, Evans 1 and 545) |
| `run partial-order 2 3 7 4000` | 4000 of the 96428 with 7 points, d = 2, F_3 | 2 orbits; all exact |
| `run partial-order 3 3 6` | all 4824 with 6 points, d = 3, F_3 | 7 orbits; all exact |
| `run partial-order 3 2 7 3000` | 3000 of the 96428 with 7 points, d = 3, F_2 | 7 orbits; 24 to 40 structures with balanced vectors per orbit; all exact |

### 10.4 The main step in T3, by certificates only

    RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gapanalysis_mainstep run poset-free 2 3 5 100000 first 2

    partial order with an independent linear order | d = 2 | F_3 | S: 4231 of the 4231 structures with 5 points | twins: first
    | orbit Q | instances | balanced space not zero | largest dimension | certificate | Evans | counterexample | undecided | seconds |
    | 2 points; R0 = [] | 4231 | 775 | 3 | 4231 | 0 | 0 | 0 | 0.2 |
    | 2 points; R0 = [[1, 0]] | 4231 | 542 | 3 | 4231 | 0 | 0 | 0 | 7.5 |
    | 2 points; R0 = [[0, 1]] | 4231 | 542 | 3 | 4231 | 0 | 0 | 0 | 6.2 |

The command `run poset-free 2 3 6 600 first 2` (600 of the 130023 structures with 6 points) gives 600 certificates for each of the three orbits. These results use no theorem: every balanced vector in these sets S is an explicit combination of translates of one cog.
For d = 3 I ran only `run poset-free 3 3 6 300 first 1`, with one more point in the windows. It leaves 2 of 300 instances undecided in two orbits. This says nothing: the certificates of Theorem 4.6 need more points.

The hypothesis (H2) and the age of T3:

    timeout 300 ./target/release/examples/gapanalysis_mainstep primitive poset-free 2

    partial order with an independent linear order
      structures with 0, 1, ... points: [1, 1, 3, 19, 219]
      closed under substructures up to 4 points: true
      one-point amalgamation over bases with at most 3 points: amalgamation true, strong true
      primitive on tuples of length 1: true (1 orbits, at most 7 orbitals, 0.0 s)
      primitive on tuples of length 2: true (3 orbits, at most 229 orbitals, 0.9 s)

### 10.5 A control

    RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gapanalysis_mainstep run graph 2 3 5

    random ordered graph | d = 2 | F_3 | S: 1024 of the 1024 structures with 5 points | twins: first
    | 2 points; R0 = [] | 1024 | 248 | 3 | 1024 | 0 | 0 | 0 | 0.1 |
    | 2 points; R0 = [[1, 0], [0, 1]] | 1024 | 248 | 3 | 925 | 99 | 0 | 0 | 0.6 |

For the random ordered graph the main step is YBK Theorem 8.12. The program agrees. The negative controls are the runs of [R], Section 9 (the odd square of A_1 and the hexagon of A_2 are not combinations of cogs); I did not repeat them.

### 10.6 Exact tests for A_1, A_2, A_3, A_4 as reducts

The second new file is `examples/gapanalysis_reducts.rs`.

    cargo build --release --example gapanalysis_reducts

Method. Let A be one of A_1, A_2, A_3, A_4 and B the structure of Corollary 4.9 (for A_4: B = T1, see Proposition 5.4). For a vector g with support X, the program lists the *versions* of g: the vector g on every structure of B on X whose reduct is the structure of A on X. By Corollary 4.9 (d) and (e), the invariant subspace W of A generated by g is the local closure, with respect to B, of the versions. So the space of the vectors of W with support in S is computed exactly, by the functions `local_data` and `local_side` of the crate. The instance (g, S) is exact for A if and only if this space has the dimension of the local side of g with respect to A. The program checks in every instance of the command `run` that the space does not depend on the structure of B on S, and that it lies in the local side for A.
The results for A_3 use YBK Theorem 8.14 (CITED). The results for A_1, A_2 and A_4 use Theorem 4.4. No search and no Ramsey property is used.

**Comparison with the complete searches of [R].** The command is `run CASE FIELD 3 TEST`: all single generators with three points, up to a scalar, on all structures S with TEST points, d = 2. Example:

    RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gapanalysis_reducts run circular 2 3 4

    circular order, as a reduct of two linear orders | F_2 | generators with 3 points: 8 of 8 | structures S with 4 points: 6 | instances 48 | exact 38 | not exact 10 | largest difference of dimensions 1 | 0.0 s

| CASE FIELD GEN TEST | instances | exact | not exact | [R], Section 9.5: certificate, counterexamples, undecided |
|---|---|---|---|---|
| circular 2 3 3 | 16 | 14 | 2 | 14, 2, 0 |
| circular 3 3 3 | 40 | 38 | 2 | 38, 2, 0 |
| circular 2 3 4 | 48 | 38 | 10 | 37, 10, 1 |
| circular 3 3 4 | 120 | 110 | 10 | 102, 10, 8 |
| circular 5 3 4 | 336 | 326 | 10 | 306, 10, 20 |
| two-graph 2 3 4 | 64 | 50 | 14 | 50, 14, 0 |
| two-graph 3 3 4 | 160 | 160 | 0 | 148, 0, 12 |
| local-order 2 3 4 | 1536 | 1446 | 90 | 939, 90, 507 |
| local-order 3 3 4 | 3840 | 3694 | 146 | 2044, 146, 1650 |

In all nine runs the number of instances that are not exact is the number of counterexamples that [R] found by a complete search, and all undecided instances of [R] are exact. The searches of [R] use no theorem. So this is a test of Theorem 4.4 (for T1 and T1[2], d = 2) and of Corollary 4.9: an error in them would change the numbers.

**More runs** (same form of output).

| Command | Result |
|---|---|
| `run two-graph 3 3 5` | F_3, generators with 3 points, S with 5 points: 1280 instances, all exact |
| `run two-graph 5 3 5` | F_5: 3584 instances, all exact |
| `run two-graph 3 4 4` | F_3, all 2544 generators with 4 points, S with 4 points: 20352 instances, all exact |
| `run two-graph 3 4 5` | F_3, all 2544 generators with 4 points, S with 5 points: 162816 instances, all exact (148 s) |
| `run two-graph 2 4 5` | F_2, all 328 generators with 4 points: 20992 instances, 720 not exact |
| `run circular 3 4 5` | F_3, all 1908 generators with 4 points: 45792 instances, 942 not exact |
| `run circular 2 4 5` | F_2, all 246 generators with 4 points: 5904 instances, 196 not exact |

In every run the largest difference of the two dimensions is 0 or 1.

**The main step for pairs.** The command `cog CASE FIELD TEST [MAX_S]` uses one cog as the generator (a square whose two pairs of points are twins). The instance is exact if and only if every balanced vector with support in S is a combination of cogs.

    RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gapanalysis_reducts cog two-graph 3 6

    two-graph, as a reduct of the random ordered graph | F_3 | generator: one cog on 4 points; R0 = [] | structures S with 6 points: 1024 of 1024 | balanced space not zero: 1024 | largest dimension 6 | exact 1024 | not exact 0 | largest difference of dimensions 0 | 0.2 s

| Command | Structures S | exact | not exact |
|---|---|---|---|
| `cog two-graph 2 5` | all 64 with 5 points, F_2 | 8 | 56 |
| `cog two-graph 2 6` | all 1024 with 6 points, F_2 | 16 | 1008 |
| `cog two-graph 3 5` | all 64 with 5 points, F_3 | 64 | 0 |
| `cog two-graph 3 6` | all 1024 with 6 points, F_3 | 1024 | 0 |
| `cog two-graph 5 6` | all 1024 with 6 points, F_5 | 1024 | 0 |
| `cog two-graph 3 7 3000` | 3000 of the 32768 with 7 points, F_3 | 3000 | 0 |
| `cog circular 2 5` | all 24 with 5 points, F_2 | 8 | 16 |
| `cog circular 3 5` | all 24 with 5 points, F_3 | 8 | 16 |
| `cog circular 3 6` | all 120 with 6 points, F_3 | 16 | 104 |
| `cog local-order 3 5` | all 384 with 5 points, F_3 | 384 | 0 |
| `cog local-order 3 6` | all 3840 with 6 points, F_3 | 3820 | 20 |

In every run the largest difference of the two dimensions is 0 or 1. The results for the two-graph agree with Proposition 5.3: exact in characteristic 3 and 5, not exact in characteristic 2. For the local order the cog lies in O_+; the first structures that are not exact have 6 points, as the hexagon of [R].

**The main step for triples of the two-graph.** The command `cog3 FIELD TEST [MAX_S]` does the same for d = 3 and both orbits of triples of A_3. The generator is a cog with 6 points; it has 32 versions.

    RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gapanalysis_reducts cog3 3 7 4000

    two-graph, d = 3 | F_3 | generator: one cog of the orbit of the triples outside the two-graph, 32 versions | structures S with 7 points: 4000 of 32768 | balanced space not zero: 216 | largest dimension 3 | exact 4000 | not exact 0 | largest difference of dimensions 0 | 5.1 s
    two-graph, d = 3 | F_3 | generator: one cog of the orbit of the triples in the two-graph, 32 versions | structures S with 7 points: 4000 of 32768 | balanced space not zero: 195 | largest dimension 2 | exact 4000 | not exact 0 | largest difference of dimensions 0 | 4.9 s

The commands `cog3 3 6` (all 1024 structures with 6 points), `cog3 5 7 2000`, `cog3 3 8 600` and `cog3 2 7 4000` give no instance that is not exact. So in these samples the main step for triples of A_3 holds over F_2, F_3 and F_5. Over F_2 this does not contradict [R]: there the main step fails for pairs.

**The separation relation A_4.** The case `separation` uses B = T1; the versions are the second orders with the same separation relation (rotations and reversals).

    timeout 300 ./target/release/examples/gapanalysis_reducts fibres separation 3
    timeout 300 ./target/release/examples/gapanalysis_reducts fibres separation 4

    separation relation, as a reduct of two linear orders | 3 points | structures of A: 1 | structures of B: 6 | sizes of the fibres: 6 to 6
    separation relation, as a reduct of two linear orders | 4 points | structures of A: 3 | structures of B: 24 | sizes of the fibres: 8 to 8

So A_4 has one orbit of triples (Proposition 5.4 (b)).

    RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gapanalysis_reducts cog separation 3 4

    separation relation, as a reduct of two linear orders | F_3 | generator: one cog on 4 points; R0 = [[3, 1, 2, 0], [1, 3, 2, 0], [2, 0, 3, 1], [0, 2, 3, 1], [3, 1, 0, 2], [1, 3, 0, 2], [2, 0, 1, 3], [0, 2, 1, 3]] | structures S with 4 points: 3 of 3 | balanced space not zero: 3 | largest dimension 1 | exact 2 | not exact 1 | largest difference of dimensions 1 | 0.0 s

| Command | Result |
|---|---|
| `cog separation 2 4` | F_2, S with 4 points: 2 exact, 1 not exact |
| `cog separation 3 5` | F_3, all 12 S with 5 points: 4 exact, 8 not exact |
| `cog separation 5 6` | F_5, all 60 S with 6 points: 8 exact, 52 not exact |
| `run separation 3 3 4` | F_3, all 10 generators with 3 points, S with 4 points: 30 instances, all exact |
| `run separation 3 4 4` | F_3, all 954 generators with 4 points, S with 4 points: 2862 instances, 28 not exact |
| `run separation 2 4 4` | F_2, all 123 generators with 4 points: 369 instances, 8 not exact |

The structure with 4 points that is not exact is the one in which the two lower points separate the two upper points: the support of an odd square. This agrees with Proposition 5.4 (c). With generators with 3 points every instance is exact: the witness bd(x, y, z) of [R] is not available, because all triples are in one orbit.

**Primitivity of A_1 on triples.** The program of the interrupted agent has an own implementation of A_1 and calls the exact test of `src/primitive.rs`. I did not review this program.

    timeout 300 ./target/release/examples/refute_hidden_classes primitive circular 3

    circular order with a linear order: primitive on tuples of length 3: true (2 orbits, at most 801 orbitals, 74.5 s)

The same command for `separation` and length 3 did not end in 300 seconds. Proposition 5.4 (e) proves that A_4 is not primitive on triples.

---

## 11. What I did not check

- I did not read YBK. I used [T] for YBK. In HEX I read Sections 2 to 5 (pp. 6 to 18) in the text file. In EV I read Sections 1.3 and 2 (the statements of Theorems 1.4, 1.7, 1.8, 2.8, Corollary 1.5, Proposition 2.5, Remarks 2.10, 2.12) in the text file.
- [R] and its checks: I used Theorem 2.5, Lemmas 2.4, 4.2, 4.3, 6.1, 6.3, Propositions 8.2, 8.3 as CITED. I did not check them again, except the points named in Sections 3 and 5.4.
- The Ramsey property of T1 and T2 is CITED from `README.md` of the crate. Section 4 does not use it. The column "Evans" of Sections 10.2 and 10.3 uses it.
- That the structure `paired` and Q x Q with an equivalence relation are Ramsey structures: CITED from the crate and from the task.
- Corollary 4.9 (b): the proof for A_2 is short. It uses [R], Lemma 6.1 for both colours of the base point; [R] states the lemma for colour 0 only, and the other case follows by exchanging the two colours.
- I ran no direct computation for T1[c] with c >= 2 (Section 10.6 uses T1[2] through A_2), and none for d >= 4.
- The command `run` of Section 10.6 uses single generators only. The commands `cog` and `cog3` test the main step, which decides the claim by the criterion; they use structures S with at most 8 points.
- I did not compute H^3 of A_3, and no cohomology group with named points.
- The crate has no test for the statements "twin pair" and "duo orbit". The program builds pairs (a, b) that are switches over their own points; for T1, T2, T3 these lie in duo orbits by the facts of Section 4.
- Section 8 lists the mathematical gaps. The conjecture R4 is open.
- I did not review `examples/refute_hidden_classes.rs`. I used it for one command (Section 10.6).
