# 12. The main step on sorts: synthesis

This file is the synthesis of four research lines on Problem 5.2 of `proof/11-imaginaries.md` ([11]): *let A be a countable homogeneous relational structure with finitely many relations, one of them a linear order, whose age is a Ramsey class and which has no algebraicity, and let X be a sort of A with at least two elements; is BLin^eq_F(X) = Cog^ex_F(X) for every field F?* By [11] Corollary 3.7, a positive answer gives Conjecture 5.1 of [11] (W = W^eq for every Ramsey structure at every level d).

**Sources.**
- [12a] `proof/12a-sorts-coordinates.md` (switches, coordinates, sides). Check [12a-c] = `proof/12a-sorts-coordinates-check1.md`: no wrong claim; one repair of a proof step (R1, Lemma 3.8), one false sentence in a remark (E1), five nits.
- [12b] `proof/12b-sorts-group.md` (the group method of Chapter 4 in A^eq). Check [12b-c] = `proof/12b-sorts-group-check1.md`: no wrong claim; one error in a consistency check that is not a claim (E1), six nits.
- [12c] `proof/12c-sorts-closures.md` (closures and unary coding sets). Check [12c-c] = `proof/12c-sorts-closures-check1.md`: no wrong claim; three wording repairs (W1 to W3), five nits.
- [12d] `proof/12d-sorts-refuter.md` (refutation attempts, certificates, special corner). Check [12d-c] = `proof/12d-sorts-refuter-check1.md`: no wrong claim; one error of identification (E1) that narrows the scope of a result, one small gap (G1), six nits.

Each report has exactly one check; no file with the suffix `-check2` exists. References [11a] to [11d], [11b-c], [11c-c] are as in [11]. Labels such as `lem:support` are labels of `experiment.tex` ("the note"). "Row n of [11]" refers to the table of [11], Section 1.

**Status marks.** *PROVED and checked*: a report gives a complete proof, and its check says "correct" or "correct after repair". *PROVED, conditional*: as before, but the proof uses the claim of [11] Remark 3.8, which nobody has checked. *PROVED here, unchecked*: this file gives a complete proof, and nobody has checked it. *PROVED in a check, unchecked*: a check gives the proof, and nobody has checked it. *FALSE*: refuted by a checked counterexample. *COMPUTED*: a program checked a finite statement. *CITED*: the statement is at the place given in the literature. *OPEN*: not known. A star * marks a formal consequence of checked results that this file writes out.

**Method.** I read [11] and the four reports and their checks completely. I kept as "PROVED and checked" only the results that the check calls correct or correct after repair. I compared the overlapping results of the four lines (Section 4). I wrote out three formal consequences of checked results (Corollaries 3.2 to 3.4) and two short new proofs (Remark 3.5, Proposition 3.6). I reran four quick commands of the programs (row 57); the results agree with the checks. One new command, on the first open case, did not finish.

**Status of this file.** Finished (one synthesis run). Nobody has checked this file.

---

## 0. Result

1. **Status.** Problem 5.2 and Conjecture 5.1 of [11] remain OPEN. No counterexample was found, and no claim of [11] was refuted.
2. **Main theorem** ([12c] Thm. 5.3, checked). If the age of A is a Ramsey class and A has a *unary coding set* (Definition 2.1), then BLin^eq_F(I) = Cog^ex_F(I) on every relevant imaginary orbit I with at least two elements, at every level, and W = W^eq for every d, F and W. It does not assume that A has no algebraicity.
3. **Classes covered by it.** Ramsey structures with no algebraicity and least supports (an independent proof of `cor:ramsey-main`), and all their iterated blow-ups: (Q², E, <_lex) at every level (new for d ≥ 3), the nested relations N_k, k ≥ 2, at every level (new for d ≥ 2), Ord_2[Q] and CE_2[Q].
4. **Further decided cases** (checked). The convexly ordered C-relation at d = 2 (two independent proofs), so C_2[Q] at d = 1, and a generic partial equivalence relation 𝔹 on 2-sets at d ≤ 2; both have W = W^eq ≠ Ŵ for some W and no unary coding set (for 𝔹: Prop. 3.6, unchecked). Also two independent generic equivalence relations at d = 1. Problem 5.2 for C_2[Q] and 𝔹_2[Q] needs the unchecked claim of [11] Rem. 3.8.
5. **New tools** (checked). A lifting criterion, a difference lemma, two-sided switches, a special-corner criterion, and certificates: for a Ramsey age, Problem 5.2 fails at X exactly when some finite invariant "decomposable" function does not vanish on BLin^eq_F(X).
6. **Negative results** (checked). Coordinate sets, coding by point-imaginaries (EI_pt) and unary coding sets all fail in the C-relation family. Cog^ex = 0 on the classes of (Q, E, <) with infinitely many classes at d = 2, in every characteristic.
7. **Main obstacle.** An imaginary that several coordinates define together but no single one (a meet in a tree): every twin move of one atom fixes it, and the moves built by hand for C_2[Q] have no general form. The first undecided case is the C-relation at d = 3. Also, Problem 5.2 contains (MS^eq) with S = ∅ for every Ramsey structure with no algebraicity, which is open without the pivot property.

---

## 1. Table of the new claims

"§" refers to a section of the check named in the last column. Numbers such as "Prop. 3.6" refer to the report named in the same cell.

### 1.1 General tools for extraction

| # | claim | status | proof | check |
|---|---|---|---|---|
| 1 | The vectors intrinsically extractable at one element e ∈ I form a G-invariant subspace Ext(e) = Cog^ex_F(I). It is the intersection of the spaces φ_{t*}(B_t) over the tuples t of points that support e (lifting criterion), and also of the spaces U_Y(e) over the finite sets Y | PROVED and checked | [12a] Lemma 1.2, Cor. 1.2'; [12d] Lemma 1.1 | [12a-c] §1; [12d-c] §2 |
| 2 | BLin^eq_F(I) = Cog^ex_F(I) if and only if every balanced u lifts along φ_t to a vector killed by the G-maps from Q_t whose kernel is incomparable with ker φ_t | PROVED and checked | [12a] Cor. 1.2'' | [12a-c] §1 |
| 3 | Push-forward: an extractable vector pushes forward along a G-map to an extractable vector | PROVED and checked | [12a] Lemma 1.3; [12b] Lemma 2.5 | [12a-c] §1; [12b-c] §2.5 |
| 4 | Difference lemma: if x − x' ∈ Cog^ex_F(I) for some x ≠ x' in I, then BLin^eq_F(I) = Cog^ex_F(I). If the invariant relations other than equality have a least element, the converse also holds | PROVED and checked | [12a] Lemma 1.4; [12b] Lemma 2.6 | [12a-c] §1; [12b-c] §2.6 |
| 5 | Switches of point-imaginaries. Switches of bounded length over every finite set give a non-zero extractable vector (compactness). Switches of length 1 over every finite set exist at e if and only if (D2) holds at e | PROVED and checked | [12a] Def. 1.5, Lemma 1.6 | [12a-c] §1 |
| 6 | Under (AD), every non-definer of e has a support that does not define e | PROVED and checked | [12a] Lemma 1.7 | [12a-c] §1 |
| 7 | Two sides: (AD) and nested sides U(e), V(e) (Definition 2.3) give an extractable difference and BLin^eq_F(I) = Cog^ex_F(I), over every field | PROVED and checked | [12a] Prop. 1.9 | [12a-c] §1 |
| 8 | Spanning in rank two: under (P2), even under the weaker (P2') of the check, a vector with zero row and column sums is a combination of rectangles | PROVED and checked | [12a] Lemma 1.10 | [12a-c] §1 |
| 9 | Fixed-point step on sorts (Ramsey age, \|X\| ≥ 2): K_v = {g : g(v) − v ∈ Cog^ex_F(X)} is open, K_v = G_c for an imaginary c that the atoms of v define, and K_v = G gives v ∈ Cog^ex_F(X) | PROVED and checked | [12b] Lemmas 2.1, 2.2 | [12b-c] §2 |
| 10 | Evans form (Ramsey age): v ∈ Cog^ex_F(X) if and only if v sums to 0 over every K_v-orbit; a dual form | PROVED and checked; [Ev] Cor. 1.5 CITED | [12b] Lemma 2.3, Rem. 2.4 | [12b-c] §2.3, §2.4 |
| 11 | Support lemma in A^eq: if G_c = G_{Y_0} for a finite Y_0 in a G-invariant family 𝒴, and K_v moves every element of 𝒴 that the atoms define and G moves, then v ∈ Cog^ex_F(X) | PROVED and checked | [12b] Lemma 4.1 | [12b-c] §4.1 |
| 12 | Movers: under (D2), every atom has movers in K_v that fix a given finite set of non-definers. Without (D2), an atom can be defined by the other atoms (a cog of (Q, <) at level 2) | PROVED and checked | [12b] Lemma 4.3, Ex. 4.4 | [12b-c] §4.2 |
| 13 | Certificates: if f_0(g(e)) = Σ_y f_y(g(y)) for all g, over finitely many non-definers y of e, then f_0 vanishes on Cog^ex_F(X). For a Ramsey age, u ∉ Cog^ex_F(X) if and only if such a certificate, invariant under the pointwise stabiliser of the support of u, has f_0(u) ≠ 0 | PROVED and checked; [Ev] Cor. 1.5 CITED | [12d] Lemma 1.3, Prop. 1.4 | [12d-c] §2 |
| 14 | Special-corner lemma (Möbius inversion, every field) and the special-corner criterion for extractable differences (Definition 2.3) | PROVED and checked; COMPUTED (a consequence) | [12d] Lemma 2.1, Prop. 2.2 | [12d-c] §3 |
| 15 | Rigidity of the killed coordinates blocks the special corner. This happens for real tuples and for the nodes of convexly ordered C-relations with finite branching | PROVED and checked | [12d] Lemma 4.3 | [12d-c] §5 |

### 1.2 Coding, coordinates and closures

| # | claim | status | proof | check |
|---|---|---|---|---|
| 16 | Least supports in A^eq: for inclusion they fail whenever a sort with at least two elements is a proper quotient; under (AD), least supports up to definability are equivalent to (EI_pt) | PROVED and checked | [12b] Lemmas 3.2, 3.3 | [12b-c] §3.1, §3.2 |
| 17 | (EI_pt) holds for (Q², E, <_lex) and for Ramsey structures with least supports | PROVED and checked | [12b] Prop. 3.5, Rem. 3.6 | [12b-c] §3.4, §3.5 |
| 18 | "Every Ramsey structure with no algebraicity has least supports in A^eq": FALSE for supports among point-imaginaries. In the C-relation, the stabiliser of a node is not G_Y for a finite set Y of point-imaginaries; it is the group K' of [11] §4.5 | FALSE (C-relation); PROVED and checked | [12b] Prop. 3.4 | [12b-c] §3.3 (N6: by row 16 this is equivalent to [11] row 58) |
| 19 | For a Ramsey age, the point-imaginaries form a homogeneous structure M (canonical language) with an invariant order and a Ramsey age; acl = dcl and closures are finite; Problem 5.2 for A is the main step on the orbits of points of M; (D2) at x is unary closure at x | PROVED and checked after repair (W3: one line on topologies); [KPT] CITED | [12c] Prop. 1.2, Rem. 1.3 (d) | [12c-c] §1 |
| 20 | If a sort with at least two elements is a proper quotient, then M has algebraicity and least supports for inclusion fail in M. A natural finite language need not make M homogeneous | PROVED and checked (N1: the condition is needed) | [12c] Rem. 1.3 (a) to (c) | [12c-c] §1 |
| 21 | Closure support lemma: under (UC1), a group K with G_{S∪T} ⊆ K ⊆ G_S that moves every element of co(S ∪ T) \ co(S) equals G_S | PROVED and checked (W2: it contains `lem:support` only under no algebraicity) | [12c] Lemma 2.7 | [12c-c] §2 |
| 22 | Closed sets, maximal positions, BLin_S; sequential switches and their cogs, which are balanced; ĉ_* embeds BLin^eq_F(I) in BLin_∅(Q_I); closed cogs are intrinsically extractable | PROVED and checked | [12c] Defs. 2.4, 3.1, 3.3, Lemmas 2.6, 3.2, 3.4, 3.5 | [12c-c] §2, §3 |
| 23 | Twin rules with closures exist; slices; transfer at non-maximal positions; twin-rule cogs with the move of the atom last; moving one atom | PROVED and checked | [12c] Lemmas 4.2, 4.4 to 4.7 | [12c-c] §4 |
| 24 | Main step for closed sets: a Ramsey age and a unary coding set 𝒞 give BLin_S(Q) = Cog_S(Q) for every finite S ⊆ 𝒞, every S-orbit Q of closed sets and every field | PROVED and checked | [12c] Thm. 5.2 | [12c-c] §5 |
| 25 | **Theorem 3.1.** A Ramsey age and a unary coding set give BLin^eq_F(I) = Cog^ex_F(I) on every relevant imaginary orbit with at least two elements at every level, W = W^eq for every d, F and W, and Problem 5.2. The hypothesis of no algebraicity is not used | PROVED and checked (N2: say "for every d and every orbit relevant at level d") | [12c] Thm. 5.3 | [12c-c] §5 |
| 26 | Under no algebraicity, least supports are equivalent to "A is a unary coding set". So Theorem 3.1 and [11] row 6 give `cor:ramsey-main` again | PROVED and checked after repair (W1: the words "under no algebraicity" are needed) | [12c] Prop. 6.1 and the remark after it | [12c-c] §6.1 |
| 27 | Unary coding sets pass to blow-ups: 𝒞_B ∪ A is a unary coding set for A = B_d[Q] | PROVED and checked | [12c] Prop. 6.2 | [12c-c] §6.2 |
| 28 | **Corollary 3.2.** Iterated blow-ups of Ramsey structures with least supports and no algebraicity satisfy W = W^eq at every level and over every field, and Problem 5.2. In particular (Q², E, <_lex) at every d (new for d ≥ 3) and N_k, k ≥ 2, at every d (new for d ≥ 2) | PROVED and checked | [12c] Cor. 6.3, Rem. 6.4 | [12c-c] §6.3 |
| 29 | * Ord_2[Q] and CE_2[Q] satisfy W = W^eq for every W at every level | PROVED and checked * | Corollary 3.2 below | instance of row 28 |
| 30 | * A Ramsey age, no algebraicity and a unary coding set give (MS^eq) with S = ∅ on every real orbit, without the pivot property | PROVED and checked * | Corollary 3.3 below | rows 25 and [11] row 34 |
| 31 | A Ramsey age, (EI_pt) and (D2) give a unary coding set inside the point-imaginaries; so W = W^eq at every level | PROVED here, unchecked | Remark 3.5 below | none |
| 32 | The C-relation and all its blow-ups (A_C)_d[Q] have no unary coding set. So "every Ramsey structure with acl = dcl has a unary coding set" is FALSE | FALSE; PROVED and checked | [12c] Prop. 7.1, Rem. 7.3 | [12c-c] §7 |
| 33 | 𝔹 and its blow-ups have no unary coding set; so Theorem 3.8 lies outside Theorem 3.1 | PROVED here, unchecked | Proposition 3.6 below | none |
| 34 | "Every Ramsey structure with no algebraicity has a coordinate set at d = 1" ([11c] Def. 5.1) | FALSE (C_2[Q]); PROVED and checked. Also 𝔹_2[Q] has none (a remark of [12d-c] §4.10, unchecked) | [12a] Prop. 2.1 | [12a-c] §2 (nit N1) |
| 35 | Push-forwards of the cogs of a representing orbit vanish. In the spread-out case, switches that move single entries of a representative give 0; the right moves move a side | PROVED and checked after repair (E1: one false sentence) | [12a] Rem. 2.2 | [12a-c] §2 |

### 1.3 The convexly ordered C-relation at level 2

Notation: N is the set of nodes (classes of "same meet"); F_L = O/R_2 and F_R = O/R_1 are the flags. [12a] writes Z = N, Y_1 = F_R and Y_2 = F_L.

| # | claim | status | proof | check |
|---|---|---|---|---|
| 36 | G is primitive on the leaves and on the nodes. The invariant equivalence relations on the increasing pairs are exactly seven. The relevant orbits at d = 2 are O, L, N, F_L, F_R and the point | PROVED and checked (two independent proofs); COMPUTED | [12a] Lemmas 3.2 to 3.5; [12b] Facts 5.1, Lemma 5.2 | [12a-c] §3.1; [12b-c] §5.1, §5.2 |
| 37 | Nodes: a difference of two comparable nodes is extractable, and BLin^eq_F(N) = Cog^ex_F(N) (the vectors with sum 0) | PROVED and checked (two proofs: sides; re-attached branches) | [12a] Prop. 3.6; [12b] Lemmas 5.3, 5.4, Prop. 5.5 | [12a-c] §3.2; [12b-c] §5.3 to §5.5 |
| 38 | Flags: rectangles (4-cycles) are extractable and span BLin^eq on F_L and F_R | PROVED and checked; [12a] after repair R1 | [12a] Prop. 3.7, Lemma 3.8; [12b] Prop. 5.6 | [12a-c] §3.3; [12b-c] §5.6 |
| 39 | **Theorem 3.7.** C-relation at d = 2: W = W^eq for every W and every field, while W ≠ Ŵ for some W ([11] row 58) | PROVED and checked (two proofs); Ramsey property CITED ([Bod12] Ex. 8.1.8) | [12a] Thm. 3.9; [12b] Thm. 5.7 | [12a-c] §3.4; [12b-c] §5.7 |
| 40 | C_2[Q]: W = W^eq for every W at d = 1; (D2) fails | PROVED and checked (the failure of (D2) is one line in [12a-c] N4) | [12a] Cor. 3.10 | [12a-c] §3.4 |
| 41 | Problem 5.2 for C_2[Q] (every sort with at least two elements) | PROVED, conditional on [11] Rem. 3.8 | [12a] Cor. 3.10; [12b] Cor. 5.8 | [12a-c] §3.4; [12b-c] §5.8 |
| 42 | Ord_2[Q] at d = 1 by switches of length 2, without the citation of [YBK] | PROVED and checked | [12a] Ex. 4.1 | [12a-c] §4 |

### 1.4 Free amalgamation test cases

| # | claim | status | proof | check |
|---|---|---|---|---|
| 43 | 𝔹 (Definition 2.4) is homogeneous with five relations, has a Ramsey age and no algebraicity; free moves; a chain lemma | PROVED and checked after repair (E1: 𝔹 is a *partial* equivalence relation on 2-sets, not the structure of [12a] Rem. 4.4); [EHN] Thm. 1.3 CITED | [12d] Lemmas 3.2, 3.3 | [12d-c] §4.1 to §4.3 |
| 44 | 𝔹: the subgroups above the stabiliser of a point (two) and of a 2-set (four or seven); the relevant orbits at d = 2 (P, K, J_<, J_>, Q_0, Q_low, Q_mid, Q_high) and their invariant relations | PROVED and checked after repair (G1: two lines for K and the flags) | [12d] Lemma 3.4, Cor. 3.5 | [12d-c] §4.4, §4.5 |
| 45 | 𝔹: BLin^eq_F = Cog^ex_F on the classes (special corner), on the flags (alternation and special corner), on the points and on the four orbits of 2-sets (switches), over every field | PROVED and checked; COMPUTED (two programs) | [12d] Props. 3.6 to 3.8 | [12d-c] §4.7 to §4.9, §7 |
| 46 | **Theorem 3.8.** 𝔹: W = W^eq for every W at d ≤ 2 and every field; W = W^eq ≠ Ŵ for some W at d = 2 | PROVED and checked | [12d] Thm. 3.9, Cor. 3.10 (1) | [12d-c] §4.10 |
| 47 | Problem 5.2 for 𝔹_2[Q] | PROVED, conditional on [11] Rem. 3.8 | [12d] Cor. 3.10 (2) | [12d-c] §4.10 |
| 48 | 𝔸_2 (two independent generic equivalence relations): coordinates exist; Problem 5.2 and W = W^eq at d = 1 | PROVED and checked; [EHN] Thm. 1.3 CITED | [12d] Prop. 4.1 | [12d-c] §5 |
| 49 | Two invariant equivalence relations with trivial intersection give algebraicity | PROVED and checked | [12d] Rem. 4.2 | [12d-c] §5 |

### 1.5 Counterexample mechanisms and limits of the problem

| # | claim | status | proof | check |
|---|---|---|---|---|
| 50 | The known counterexamples have certificates. For (Q, E, <) with n = ω at d = 2, Cog^ex_F(X) = 0 on the sort X of classes over every field (this strengthens [11] row 61 to characteristic 2) | PROVED and checked | [12d] Ex. 1.5 | [12d-c] §2 |
| 51 | Without the Ramsey property the Evans form (row 10) fails: (Q, E, <) with 3 ≤ n < ω classes, char F = 2, v = C_1 + C_2 | PROVED in a check, unchecked | [12b-c] §0, E1 | none |
| 52 | If Problem 5.2 holds for B_d[Q], then BLin^eq_F(Q) = Cog_F(Q) on every orbit Q of d-sets of B (B with a Ramsey age and no algebraicity). So Problem 5.2 contains (MS^eq) with S = ∅ for every such B | PROVED and checked (the route of [12a-c] §6 uses checked results only) | [12a] Rem. 6.1; [12a-c] §6 | [12a-c] §6 |

### 1.6 Computations

| # | claim | status | where |
|---|---|---|---|
| 53 | C-relation, d = 2: 10 372 instances over F_2, F_3, F_5 ([12a]) and 4708 more over F_2 ([12b]): W = W^eq in all; `sorts crel 2` lists exactly the seven relations | COMPUTED (reproduced in both checks) | [12a] §7; [12b] §7; [12a-c] §7; [12b-c] §7 |
| 54 | The moves of [12b] Props. 5.5 and 5.6 on about 10 000 random finite trees: no failure; the negative control (q_1 above n_1) fails every time | COMPUTED (program of the check) | `examples/check12b_crel_moves.rs`; [12b-c] §7 |
| 55 | N_3 at d = 2 (36 288 instances over F_2, F_3) and CE at d = 3 over F_3 (48 instances): no W ≠ W^eq. The numbers of invariant relations on the orbits (25, 17, 11, 7 for N_3 at d = 2; 27, 15, 15, 9 for CE at d = 3) agree with the prediction of (UC1) to (UC3) | COMPUTED (reproduced; the counts are new in the check) | [12c] §9; [12c-c] §9 |
| 56 | Special-corner lemma on all graphs with at most 6 vertices and on random complexes; the grids of 𝔹 at level 2 over F_2, F_3, Q, with negative controls; (Q, E, <) with three classes as a control | COMPUTED (reproduced; an independent program agrees) | `examples/refute12d.rs`, [12d] §6; `examples/check12d_grids.rs`, [12d-c] §7 |
| 57 | Reruns for this file: `imaginaries_tests sorts crel 2` (43 orbitals; seven relations, which keep {x1, x2, meet}, {x2, meet}, {x1, meet}, {x2}, {x1}, {meet}, {}); `check12b_crel_moves 300 10 1` (no failure in 300 node and 268 flag trials; control fails in 300 of 300); `check12d_grids 200 7 5` (all corners copies, expected vector in the image in every case over F_2, F_3, Q; both controls behave as expected in 161 of 161); `refute12d mobius 5` (1023 graphs, no failure). Also `imaginaries_tests sorts crel 3` (the C-relation at level 3): no result, stopped after 25 minutes | COMPUTED | outputs in the scratchpad directory, folder `12-synthesis` |

In total the four lines add about 51 000 finite instances on three Ramsey structures (the C-relation at d = 2, N_3 at d = 2, CE at d = 3), all with W = W^eq. No proof uses these programs, and the program of [11d] has not been reviewed.

### 1.7 Open problems

| # | claim | status | where |
|---|---|---|---|
| 58 | Problem 5.2 in general | OPEN | Section 7 |
| 59 | Conjecture 5.1 of [11] in general | OPEN | Section 7 |
| 60 | The C-relation at d ≥ 3, and Problem 5.2 for C_d[Q] with d ≥ 3 (the first case without a unary coding set that is not decided) | SETTLED later: W = W^eq for the C-relation at every d and over every field, PROVED and checked; Problem 5.2 for C_d[Q] with [11] Rem. 3.8 | `18-crel.md`; before: [12c] §7; [12c-c] §7 |
| 61 | The generic equivalence relation on all increasing pairs ([12a] Rem. 4.4): a Ramsey expansion with finitely many relations is not known; there are no sides; a transversal-design heuristic gives extraction over one clique only | OPEN | [12a] Rem. 4.4; [12d-c] E1 |
| 62 | Nodes of trees with three or more branches at d = 2 (switches with one move for each side; the Ramsey property of these trees is not checked) | SETTLED later: W = W^eq at every d and over every field, for k ≥ 3 branches at each node and for infinitely many branches, PROVED and checked; the Ramsey property is not needed | `19-branching.md`; before: [12d] Rem. 4.4; [12a] §6, problem 2 |
| 63 | A sort with a total invariant quasigroup operation and an invariant affine quotient, in a Ramsey structure with finitely many relations and no algebraicity | OPEN | [12d] Rem. 4.5 |
| 64 | Coding of the C-relation by leaves and nodes, (EI_𝒴) with 𝒴 = L ∪ N | SETTLED later: it holds, PROVED and checked | `18-crel.md`; before: [12b] §3, §6.3 |
| 65 | A finite relational language with an invariant order in which M is homogeneous | OPEN | [12c] Rem. 1.3 (c) |
| 66 | 𝔹 at d ≥ 3; ordered free amalgamation classes with set-valued functions in general | OPEN | [12d] §7, item 5 |
| 67 | Least supports up to length d only (row 82 of [11]); a version of Theorem 3.1 with (UC1) only for the groups K that occur | OPEN | [12c] §7, problem 3 |

### 1.8 Changes to the rows of [11]

- Rows 74 and 75 (Conjecture 5.1, Problem 5.2): still OPEN. Both conclusions now hold for every Ramsey structure with a unary coding set (row 25). The conclusion of Conjecture 5.1 also holds at d ≤ 2 for the C-relation and for 𝔹 (rows 39, 46).
- Row 77: its three named examples are settled: (Q², E, <_lex) at d = 3 and two nested relations at d = 2 (row 28), the C-relation at d = 2 (row 39). The general question stays OPEN; the C-relation at d ≥ 3 is the first open case (row 60).
- Row 48: Ord_2[Q] now has a proof at d = 1 without [YBK] (row 42), and W = W^eq at every level (row 29). Row 50: CE_2[Q] is now checked, at every level (row 29); Grid_d[Q] stays unchecked.
- Row 61: Cog^ex_F(X) = 0 on the classes holds in every characteristic (row 50).
- Row 76: Problem 5.2 contains its case S = ∅ (row 52); Corollary 3.3 gives this case for the structures of Theorem 3.1 with no algebraicity.
- Row 80: every new result holds over every field. No dependence on the characteristic was found for a Ramsey structure.
- Row 81: imaginaries without coordinates are now decided in C_2[Q] and 𝔹_2[Q] (conditional on [11] Rem. 3.8); the question on quasigroups stays OPEN (row 63).

---

## 2. Definitions

Setting 2.1 and Definitions 2.2 to 2.6 of [11] are used without change. An *imaginary* is an element of an imaginary orbit over ∅; a finite set Y of imaginaries *defines* x if G_Y ⊆ G_x. For a set 𝒞 of imaginaries and a finite set Z of imaginaries, co(Z) is the set of the elements of 𝒞 that Z defines.

**Definition 2.1 (unary coding set; [12c] Def. 2.2).** A *unary coding set* for A is a G-invariant set 𝒞 of imaginaries, a union of finitely many G-orbits, with:
- (UC1) every open subgroup of G is G_Y for a finite Y ⊆ 𝒞;
- (UC2) if a finite Z ⊆ 𝒞 defines x ∈ 𝒞, then G fixes x or some z ∈ Z defines x;
- (UC3) two distinct elements of 𝒞 do not define each other.

(UC1) is elimination of imaginaries to finite subsets of 𝒞. (UC2) says that definable closure on 𝒞 is unary in the sense of [EHN] §2. Under (AD), a unary coding set is a coordinate set in the sense of [11c] Definition 5.1 with the extra property (UC1). Under no algebraicity, 𝒞 = A is a unary coding set if and only if A has least supports (row 26).

**Definition 2.2 ((EI_pt); [12b] Def. 3.1).** A satisfies (EI_pt) if G_c = G_{Y_0} for every imaginary c and some finite set Y_0 of point-imaginaries. Equivalently, every open subgroup of G is G_Y for a finite set Y of point-imaginaries ([12b] Fact 1.1 (a)).

**Definition 2.3 (three mechanisms for extractable vectors).**
- *Switches of coordinates* ([11c] Prop. 5.3; sequential switches of closed sets, [12c] Def. 3.1): move the maximal coordinates of e one after the other, each move fixing everything produced so far that is not above the moved coordinate.
- *Sides* ([12a] Prop. 1.9): maps U, V from I to sets of points such that (a) U(ge) = gU(e), V(ge) = gV(e), and U(e), V(e) are disjoint and not empty; (b) a finite set T of points defines e if and only if T meets U(e) and V(e); (c) if e ≠ e' and V(e) ∩ V(e') ≠ ∅, then U(e) ∪ V(e) ⊆ V(e') or U(e') ∪ V(e') ⊆ V(e). The first move fixes one point of V(e) and the supports that miss U(e); the second move fixes one point of U(e) and the supports that miss V(e), together with their images.
- *Special corner* ([12d] Prop. 2.2): a family of copies g_U(e, D), indexed by the sets U of a downward closed family ↓𝒯 and one more set M ∉ ↓𝒯, such that every g_U with U ∈ ↓𝒯 maps e to one element e*, g_M maps e to e** ≠ e*, and the value of each killed coordinate y at the copy U depends only on U ∩ T_y for some T_y ∈ 𝒯 (𝒯 not empty). Then e** − e* lies in U_Y(e).

**Definition 2.4 (the structure 𝔹; [12d] Def. 3.1, renamed as in [12d-c] E1).** Let M be the Fraïssé limit of the ordered free amalgamation class of finite structures with points and classes and a symmetric partial function F from the 2-sets of points to the classes (at most one value). 𝔹 is the structure on the points with the order and four relations that describe F and the order of the classes. So 𝔹 is *a generic equivalence relation on a generic set of 2-sets*. Its 2-sets form four orbits: Q_0 (F = ∅) and Q_low, Q_mid, Q_high (by the place of the class). It is not the generic equivalence relation on all increasing pairs of [12a] Remark 4.4 (row 61).

**Definition 2.5 (certificates; [12d] Lemma 1.3).** A *certificate* at e is a finite set Y of non-definers of e and functions f_0 on the orbit of e and f_y on the orbit of y with f_0(g(e)) = Σ_{y ∈ Y} f_y(g(y)) for every g ∈ G.

---

## 3. The main statements

**Theorem 3.1 (unary coding sets; [12c] Thm. 5.3; checked).** Let A be as in Setting 2.1 of [11], with a Ramsey age, and suppose that A has a unary coding set. Then:
1. BLin^eq_F(I) = Cog^ex_F(I) for every d, every relevant imaginary orbit I at level d with at least two elements, and every field F;
2. W = W^eq for every d ≥ 0 and every equivariant subspace W ⊆ Lin_F binom(A, d);
3. in particular, the conclusion of Problem 5.2 holds for A, also if A has algebraicity.

*Main steps of the proof.* Chapter 4 of the note runs on closed sets of coordinates, with three changes ([12c] §0, item 2). First, a move of a coordinate x fixes only the elements that are not above x; such moves exist by (UC2) and (AD) ([12c] Lemma 2.3 (5)), and they give twin rules by extreme amenability ([12c] Lemma 4.2). Second, the moves of a switch are chosen one after the other, and each move fixes the images under the earlier moves; this makes closed cogs intrinsically extractable ([12c] Lemma 3.5). Third, `lem:support` is replaced by the closure support lemma (row 21), which needs only (UC1); by (UC2) and the closedness of the sets in the support, co(S ∪ T) \ co(S) = T for the atoms T, so the movers of the atoms suffice. The fixed-point step is `lem:fixed-classes` for the open, hence extremely amenable, group G_S. Then [11c] Corollary 3.6 (checked) gives part 2.

**Corollary 3.2 (iterated blow-ups; [12c] Cor. 6.3; checked).** Let B have a Ramsey age, no algebraicity and least supports. Let A_0 = B and A_{i+1} = (A_i)_{d_i}[Q] with d_i ≥ 1. Then every A_n satisfies the conclusions of Theorem 3.1. This covers (Q², E, <_lex) and N_k for every k ≥ 1, Ord_2[Q] and CE_2[Q] (row 29).

*Proof of the instances.* Ord has a Ramsey age, no algebraicity and least supports (`eg:ramsey-class` (1), `eg:least-supports` (1)). Ord_2[Q] is A_1 for B = Ord and d_0 = 2. By the proof of [12c] Corollary 6.3 (checked in [12c-c] §6.3), (Q², E, <_lex) and Ord_1[Q] have the same automorphism group, after an identification of their universes; by [11a] Proposition 5.2 (2) the automorphism group of a blow-up B_d[Q] depends only on Aut(B); and all notions of Theorem 3.1 depend only on the permutation group. So CE_2[Q] is A_2 for B = Ord, d_0 = 1, d_1 = 2. ∎

**Corollary 3.3 (the real main step for S = ∅).** Let A have a Ramsey age, no algebraicity and a unary coding set. Then BLin^eq_F(Q) = Cog_F(Q) for every m ≥ 1, every orbit Q of m-sets of A (S = ∅) and every field F.

*Proof. We combine Theorem 3.1 with the converse direction of the reconstruction theorem.* By Theorem 3.1 (2), W = W^eq for every equivariant W at every level m. Since A has no algebraicity, [11c] Proposition 4.3 ([11] row 34, checked) gives BLin^eq_F(Q) = Cog_F(Q) for every orbit Q of m-sets. ∎

This covers all iterated blow-ups of Corollary 3.2. The proof does not use the pivot property (P).

**Corollary 3.4 (Problem 5.2 contains the real main step with S = ∅; [12a] Rem. 6.1 and [12a-c] §6).** Let B have a Ramsey age and no algebraicity, and d ≥ 1. If Problem 5.2 holds for B_d[Q], then BLin^eq_F(Q) = Cog_F(Q) for every orbit Q of d-sets of B. The proof in [12a-c] §6 is a chain of checked results: Theorem B at d = 1 for B_d[Q], [11a] Proposition 5.2 (6), and [11c] Proposition 4.3. So every proof of Problem 5.2 proves (MS^eq) with S = ∅ for all Ramsey structures with no algebraicity, which is open without (P) ([11] row 76).

**Remark 3.5 ((EI_pt) and (D2) give a unary coding set; PROVED here, unchecked).** Let A have a Ramsey age, (EI_pt) and (D2). Then A has a unary coding set, so the conclusions of Theorem 3.1 hold.

*Proof. The point-imaginaries satisfy (UC1) and (UC2), and one deletion gives (UC3).* Let 𝒫 be the set of point-imaginaries. It is the union of finitely many G-orbits: A has finitely many orbits of points, and each carries finitely many invariant equivalence relations. (UC1) for 𝒫 is (EI_pt) in the form of Definition 2.2. (UC2) for 𝒫 is (D2) of [11] Definition 2.6, word for word. A Ramsey age gives (AD) and hence (D1) ([11] rows 11, 12), so two distinct elements of one G-orbit do not define each other. If x and y in different orbits define each other, then G_x = G_y, so gx ↦ gy is a bijective G-map between their orbits. By (D1), an element of one orbit has at most one partner in another orbit, and this correspondence of orbits is an equivalence relation. Keep one orbit from each class. This keeps (UC1), since an element can be replaced by its partner, and it keeps (UC2), which is a condition on subsets; (UC3) now holds. ∎

For a Ramsey age, (D2) alone gave Problem 5.2 ([11] Remark 3.8); Remark 3.5 adds all levels under (EI_pt). (Q², E, <_lex) satisfies both conditions ([11] row 55; row 17 above), but Corollary 3.2 already covers it.

**Proposition 3.6 (𝔹 has no unary coding set; PROVED here, unchecked).** Neither 𝔹 nor any blow-up 𝔹_d[Q] has a unary coding set. So Theorem 3.8 below is not a case of Theorem 3.1.

*Proof. The argument of [12c] Proposition 7.1 applies: a class is defined by two points, by neither of them, and the stabiliser of a point is a maximal subgroup.* We use four facts of [12d], all checked. (i) Every class k is F(x, y) for points x < y, and G_{xy} ⊆ G_k ([12d] Lemma 3.2 (3)). (ii) k defines neither x nor y: {k} is a substructure, so the G_k-orbit of x is infinite ([12d] Lemma 3.3 (1)). (iii) G moves k (the same lemma with the empty substructure). (iv) G_x and G_y are maximal subgroups of G ([12d] Lemma 3.4 (1)). Suppose that 𝒞 is a unary coding set. By (UC1), G_x = G_{Y_x}, G_y = G_{Y_y} and G_k = G_{Y_k} with finite Y_x, Y_y, Y_k ⊆ 𝒞. Since G_x fixes Y_x, x defines every element of Y_x; the same holds for y. Let u ∈ Y_k. Then G_{Y_x ∪ Y_y} = G_{xy} ⊆ G_k ⊆ G_u, so Y_x ∪ Y_y defines u. By (UC2), G fixes u, or some z ∈ Y_x ∪ Y_y defines u. If z ∈ Y_x, then G_x ⊆ G_z ⊆ G_u, so G_u = G_x or G_u = G by (iv). If G_u = G_x, then G_k ⊆ G_u = G_x, and k defines x, against (ii). So G fixes u. The case z ∈ Y_y is the same. Hence G fixes Y_k, and G_k = G, against (iii). For 𝔹_d[Q], the stabilisers of x, y and k are the preimages of their stabilisers in G under the onto map ρ of [11a] Proposition 5.2 (2). So (i) to (iv) hold there, and the same argument applies, as in the last paragraph of the proof of [12c] Proposition 7.1. ∎

**Theorem 3.7 (the C-relation at level 2; [12a] Thm. 3.9, [12b] Thm. 5.7; checked).** Let A be the convexly ordered binary branching C-relation and F a field. Then BLin^eq_F(I) = Cog^ex_F(I) for every relevant imaginary orbit I at d = 2 with at least two elements, and W = W^eq for every equivariant W ⊆ Lin_F binom(A, 2). Since W ≠ Ŵ for some W ([11] row 58), this is not a case of the note. Consequently W = W^eq for every W at d = 1 for C_2[Q] ([12a] Cor. 3.10, checked), and Problem 5.2 holds for C_2[Q] if the claim of [11] Remark 3.8 holds.

*Main steps of the proof.* The relevant orbits at d = 2 are O, L, N, F_L, F_R and the point (row 36). On O and L the real main step is known ([11b] Cor. 4.8 and Prop. 2.7). On N, both proofs find the difference of a node and a comparable node: [12a] by the sides L_n, R_n and Proposition 1.9; [12b] by two moves that re-attach the left and then the right branch of n higher in the tree. On F_L and F_R, both find rectangles (4-cycles) by a move of a leaf and a move of a branch, and a pivot argument shows that they span. Theorem B ([11c] Thm. 4.4) concludes.

**Theorem 3.8 (the structure 𝔹; [12d] Thm. 3.9, Cor. 3.10; checked).** For 𝔹, every field F and every relevant imaginary orbit I at level d ≤ 2 with at least two elements, BLin^eq_F(I) = Cog^ex_F(I). Hence W = W^eq for every equivariant W ⊆ Lin_F binom(𝔹, d), d ≤ 2, and W = W^eq ≠ Ŵ for some W at d = 2.

*Main steps of the proof.* Lemma 3.4 of [12d] lists the subgroups above the stabilisers, by a chain lemma and a matching argument; this gives the eight relevant orbits with at least two elements. On the classes, a grid gives every point of D a twin; a pair of D in the class k goes into a new class c' exactly when both of its points move, and the special corner gives c' − k. On the flags, an alternation over a twin of the point is combined with the special corner. On the points and the 2-sets, twins that keep all F-values give differences and rectangles. Pivot arguments give the spanning, and [11c] Corollary 3.6 concludes. The constructions use only free amalgamation; the Ramsey property enters through (D1), which even holds directly for 𝔹 ([12d-c] §4.10).

**Proposition 3.9 (certificates; [12d] Prop. 1.4; checked).** Let the age of A be a Ramsey class and u ∈ Lin_F X \ Cog^ex_F(X), with support S. Then some e ∈ X has a certificate (Definition 2.5) with G_S-invariant functions and f_0(u) ≠ 0. Conversely, every certificate makes f_0 vanish on Cog^ex_F(X) ([12d] Lemma 1.3, no hypothesis on A). So a counterexample to Problem 5.2 is a finite invariant decomposable function. The two known mechanisms of [11] §4 have certificates, and (AD) excludes both: a finite sort, and a class that is algebraic but not definable over an unordered pair of classes.

---

## 4. Comparison of the four lines

1. **The C-relation at level 2 has two independent checked proofs** (rows 36 to 39). They agree on the seven invariant relations and on the relevant orbits. [12a] Lemma 3.5 proves the list of relations with extractable vectors, so it uses the CITED Ramsey property ([12a-c] N3); [12b] Lemma 5.2 proves it with the key lemma of [11b] and orbit arguments only. Both find differences of comparable nodes on N and 4-cycles on the flags. The program of [11d] lists the same seven relations (row 53).
2. **Three forms of "coordinates", one obstruction.** A coordinate set ([11c] Def. 5.1), (EI_pt) ([12b]) and a unary coding set ([12c]) all fail in the C-relation family (rows 18, 32, 34). In each proof, a node is defined by two leaves (or by two points of C_2[Q]) but by neither of them, and a primitivity property (on the leaves or on the nodes) finishes the argument. Proposition 3.6 shows that 𝔹 has the same obstruction. The two cases were decided by mechanisms that need no coordinates: sides and re-attached branches for the C-relation, the special corner for 𝔹 (Definition 2.3).
3. **The group view and the closure view are the same.** The support lemma in A^eq ([12b] Lemma 4.1) and the closure support lemma ([12c] Lemma 2.7) have the same content: if the group K is coded by finitely many elements of a family, and K moves every element of the family that the atoms define, then K is everything. Under (UC2), the elements of 𝒞 that S ∪ T defines and S does not define are the atoms T, so the movers of the atoms suffice ([12c] Thm. 5.2, Step 3). Without (UC2), the node meet(z_1, z_3) of [11] §4.5 is defined by the two atoms together and fixed by every twin move of one atom ([12b] Example 4.5, [12c] Remark 7.2). Both lines locate the obstruction of [11] §4.5 there.
4. **Where each mechanism fails.** Switches of coordinates need coordinates. Sides need a two-sided description of the defining sets, and they fail for the generic equivalence relation on all pairs ([12a] Rem. 4.4). The special corner needs freedom, and it fails when the killed coordinates pin e, for example at tree nodes ([12d] Lemma 4.3). No line has a mechanism for a configuration that mixes a rigid part and a free part ([12d] §7, item 2).
5. **Two dual forms through [Ev] Cor. 1.5.** [12b] Remark 2.4 applies it to the module Cog^ex_F(X), which is not known to be finitely generated, so the result is not a finite problem. [12d] Proposition 1.4 applies it to the cyclic module generated by e and finitely many killed coordinates, and this gives a finite object, the certificate. The second form is the one to use for a computer search (Section 7, step 8).
6. **Consistency of the statements on the first open case.** [12c] names C_3[Q] as the first open case; this agrees with the checked state: C_2[Q] is decided at d = 1 (row 40), and the C-relation has no unary coding set (row 32).

---

## 5. Global check against the counterexamples

I checked each established result against the examples of [11] §4 ("does it prove too much?"). The checks did the same for each report ([12a-c] §5, [12b-c] §6, [12c-c] §8, [12d-c] §6); I found no conflict.
- *(Q, E, <) with 3 ≤ n < ω classes, d = 1.* (AD) fails. Theorem 3.1 does not apply: for 𝒞 = points ∪ classes, (UC2) fails. The certificate of [12d] Example 1.5 (1) gives Cog^ex = 0 directly. In characteristic 2 the Evans form fails there (row 51), as it must without extreme amenability.
- *(Q, E, <) with n = ω, d = 2.* (AD) fails at the unordered pairs of classes; (UC1) fails for 𝒞 = points ∪ classes; the certificate of [12d] Example 1.5 (2) shows Cog^ex = 0 on the classes in every characteristic. No construction of extractable vectors applies.
- *A_1.* It has no algebraicity and least supports ([11b] §6.2, from `proof/09-least-supports.md`), hence the unary coding set A (row 26), and twin rules; but its age is not a Ramsey class. The proof of Theorem 3.1 stops at the fixed-point step (`eg:fixed-classes-fails`), exactly as Chapter 4 does.
- *The C-relation, [11] §4.5.* Theorem 3.1 does not apply (row 32). Theorem 3.7 does not use the group K or least supports; it uses explicit moves.
- *Where the Ramsey property enters.* Through (AD) (rows 6, 7, 16, 19, Theorem 3.1), through the extreme amenability of open subgroups (rows 9, 10, twin rules and the fixed point in Theorem 3.1), through [Ev] Cor. 1.5 (rows 10, 13), and through (D1) in [11c] Corollary 3.6. The positive results on 𝔹 and 𝔸_2 use free amalgamation and (D1) only.
- *My own statements.* Corollaries 3.2 to 3.4 are formal chains of checked results. Remark 3.5 needs a Ramsey age, (EI_pt) and (D2): in [11] §4.1, (AD) and (D2) fail; in [11] §4.2, (AD) and (EI_pt) fail ([12b] §6.2); A_1 satisfies (EI_pt) and (D2), by least supports and no algebraicity, but it is not Ramsey. Proposition 3.6 is a negative statement about 𝔹.

---

## 6. Repairs that the checks require in the reports

- [12a] (from [12a-c] §8): R1, in Lemma 3.8 use the order n ≺ n' if D_n ⊆ R_{n'}, or weaken (P2) to (P2') in Lemma 1.10; E1, in Remark 2.2 replace "π_1 fixes the side V(n) = R_n and everything outside" by "π_1 fixes one point of R_n and the finitely many points of the supports that miss L_n; it moves n"; N1 to N5 (Prop. 2.1 (1), Rem. 2.2, Lemma 3.5, Cor. 3.10, Rem. 4.4); upgrade of Remark 6.1 to checked ingredients.
- [12b] (from [12b-c] §8): E1, in §6.2 treat char F = 2 separately (K_v is the setwise stabiliser of {C_1, C_2}, all orbit sums vanish, v ∉ U); N1 to N6 (wording; in particular N1, "second structure" means among the checked results, and N5, the a priori form (EI_pt) fails for the C-relation, while K_v = G at d = 1).
- [12c] (from [12c-c] §10): W1, "under no algebraicity" in the statement on least supports; W2, Lemma 2.7 contains `lem:support` only under no algebraicity; W3, the topologies of Sym(M) and Aut(A) on G agree; N1 to N5.
- [12d] (from [12d-c] §8): E1, rename 𝔹 "a generic equivalence relation on a generic set of 2-sets" and drop the claim that it settles [12a] Remark 4.4; G1, subgroups above G_k and G_{ak} in Corollary 3.5; N1 to N5, N7 (in particular N5: "group-like certificates are excluded by finite homogeneity" is a heuristic, since it rests on the unchecked [11d] Cor. 4.3).

---

## 7. Next steps

1. **A second check of the main theorem.** Theorem 3.1 and Proposition 6.2 of [12c] carry the main new class, and they have one check. A second, independent check should come first. The same holds for [12d] Lemma 3.4 (the subgroups above the stabilisers in 𝔹).
2. **A check of the claim of [11] Remark 3.8.** It is short ([12a-c] §3.4 read it and found no error). A check would upgrade rows 41 and 47, and [12b] Corollary 5.8, to "PROVED and checked".
3. **Meets: the first non-unary case.** Combine the closed-set method of [12c] with the two-sided moves of [12a] Proposition 1.9 and [12b] Lemma 5.3: a move of a meet must move it together with the atoms on one side ([12c] §7, problem 2). Target: the C-relation at d = 3. Its relevant orbits at level 3 are not known. The command `imaginaries_tests sorts crel 3` did not finish within 25 minutes (row 57), so they need a hand classification, as in [12b] Lemma 5.2, or a faster program; then W = W^eq can be tested on small instances.
4. **More than two sides.** Prove the r-sided version of Proposition 1.9 sketched in [12d] Remark 4.4, for convexly ordered C-relations with k ≥ 3 branches; first find a citation for their Ramsey property.
5. **Free amalgamation with functions, and mixed structures.** Extend [12d] Section 3 to 𝔹 at every level and to ordered free amalgamation classes with set-valued functions ([12d] §7, item 5). Their closures are not unary, so this tests a method that mixes the special corner with closed sets. Then test a structure that combines a tree with free structure, for example a generic equivalence relation on the 2-sets of a C-relation ([12d] §7, item 3 (b)).
6. **The total equivalence relation on pairs** ([12a] Rem. 4.4): decide whether it has a Ramsey expansion with finitely many relations; if it has one, test Problem 5.2 there.
7. **Unary coding sets with algebraicity.** Write out the unary coding set "rows ∪ columns" of the grid ([12c-c] §8), and look for one in `paired` and in the doubled convex relation. By Theorem 3.1 and Proposition 6.2 of [12c], this would give checked proofs of [11] rows 64, 50 (Grid_d[Q]) and 44, and W = W^eq at every level for these structures and their blow-ups.
8. **A systematic search for certificates** (Proposition 3.9; [12d] §7, item 6): for given S and Y, an invariant certificate is a finite linear-algebra problem on joint orbits. A program could search the structures of the crate for counterexamples, in particular sorts with invariant operations (row 63).
9. **Least supports up to length d only** (row 67): a version of Theorem 3.1 that needs (UC1) only for the groups K of the proof would cover cases of row 82 of [11].
10. **Repairs.** Apply the repairs of Section 6 to the four reports.
