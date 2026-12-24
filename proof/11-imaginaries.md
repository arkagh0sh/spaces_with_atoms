# 11. Local coefficients with imaginaries: synthesis

This file is the synthesis of the work on the following question of the author of `experiment.tex` ("the note"): *without least supports, is there a way to take local coefficients with imaginaries, so that the conclusion W = Ŵ holds again (for Ramsey structures with no algebraicity)?*

**Sources.**
- [11a] `proof/11a-imaginaries-d1.md`: definitions, the case d = 1, blow-ups. Check [11a-c] = `proof/11a-imaginaries-d1-check.md`: no error in the main results; two small errors, one gap and three nits, all repaired in the check.
- [11b] `proof/11b-imaginaries-main-step.md`: the main step on real orbits. Check [11b-c] = `proof/11b-imaginaries-main-step-check.md`: no error in any claim marked PROVED or FALSE; some wording must change.
- [11c] `proof/11c-imaginaries-reconstruction.md`: the reconstruction step. Check [11c-c] = `proof/11c-imaginaries-reconstruction-check.md`: no error in the main results; one proof step needs a one-line repair.
- [11d] `proof/11d-imaginaries-tests.md`: tests and refutation attempts. **Nobody has checked [11d].** Its claims are marked "unchecked", except where the check of another report confirms them. Section 8 reruns part of its computations.

Labels such as `conj:ramsey` are labels of the note. "Chapter 4" is the chapter of the note on Ramsey structures with least supports; other agents are checking it now. Section 7 lists the repairs that the checks require in the reports.

**Status marks.** *PROVED and checked*: a report gives a complete proof, and its check says "correct" or "correct after repair". *PROVED but unchecked*: a report or a check gives a complete proof, and nobody has checked this proof. *COMPUTED*: a program checked a finite statement. *OPEN*: not known. *FALSE*: the statement is refuted by a checked counterexample. *CITED*: the statement is at the place given in the literature.

**Method.** I read the four reports and the three checks. I kept as "PROVED and checked" only the results that a check calls correct or correct after repair. I wrote out two formal consequences of checked results (Corollary 3.7 and Remark 3.9) and one short new argument (the claim in Remark 3.8). I reran part of the computations of [11d] (Section 8).

**Status of this file.** Finished (one synthesis run). Nobody has checked this file.

---

## 0. Result

1. **Answer.** Yes, in every Ramsey case decided so far, also without least supports, where W ≠ Ŵ can occur. In general the question is OPEN.
2. **Definition** ([11a], Def. 1.4). Let I be an imaginary orbit: the set of classes of a G-invariant equivalence relation on an orbit of tuples. For e ∈ I, the vector v|^eq_I(e) ∈ F^{J_d(I)} lists the sums Σ_{p(a) = e} v(a), one for each G-map p from an orbit of d-sets to I. W^eq is the set of all v with v|^eq_I(e) ∈ {w|^eq_I(e) : w ∈ W} for all I and e. Then W ⊆ W^eq ⊆ Ŵ, and W^eq = Ŵ under no algebraicity and least supports up to length d.
3. **Proved and checked** ([11c], Thm. 4.4). Assume acl^eq = dcl^eq (true for a Ramsey age). Then W = W^eq at level d follows from the imaginary main step: BLin^eq = Cog on the real orbits of length at most d, and BLin^eq = Cog^ex (extractable vectors) on the other relevant imaginary orbits.
4. **Also proved and checked.** W = W^eq at d = 1 under Ramsey and (D2) ([11a], Cor. 3.11). BLin^eq = Cog on all real S-orbits under no algebraicity, twin rules and a pivot property ([11b], Thm. 3.6). For (Q², E, <_lex), W = W^eq for every W at d = 1 and d = 2, while W ≠ Ŵ for some W.
5. **Conjecture.** A Ramsey age gives W = W^eq for every d. This is equivalent to its case d = 1 with no algebraicity ([11a], Cor. 5.3), and it implies `conj:ramsey` in full. More than 380 000 finite instances agree with it (most of them in [11d], unchecked).
6. **Counterexamples** (no algebraicity, not Ramsey, acl^eq ≠ dcl^eq): (Q, E, <) with 3 ≤ n < ω dense classes at d = 1, and with n = ω at d = 2 in characteristic 2. There BLin^eq = Cog on the real orbits of length at most d, but W ≠ W^eq; so the main step must include the imaginary orbits. In A_1 (`rmk:conj-false`) the real main step fails; it needs the Ramsey hypothesis or a substitute.
7. **Main open step.** For Ramsey structures with no algebraicity: BLin^eq_F(X) = Cog^ex_F(X) for every sort X of point-imaginaries. This alone implies the conjecture (Corollary 3.7). The hard case is a point-imaginary that several others define together, but no single one.

---

## 1. Table of claims

Numbers such as "Thm. 3.3" refer to the report named in the same cell. "§" refers to a section of the check named in the last column. The rows marked * are formal consequences of checked results; this file writes them out (Corollary 3.7, Remark 3.9).

### 1.1 Definitions and general facts

| # | claim | status | proof | check |
|---|---|---|---|---|
| 1 | Imaginary orbits over S, G-maps, J_d(I), imaginary local coefficients v\|^eq_I, E^eq_I, W^eq, BLin^eq, (MS^eq) | definitions | [11a] Def. 1.2, 1.4, 1.9 | [11a-c] §1.1: consistent with the working definitions |
| 2 | W^eq is an equivariant subspace; W ⊆ W^eq; (W^eq)^eq = W^eq | PROVED and checked | [11a] Lemma 1.6 | [11a-c] §1.2 |
| 3 | J_d(I) is finite; up to isomorphism finitely many imaginary orbits carry conditions; conditions move along bijective G-maps | PROVED and checked | [11a] Lemma 1.7 | [11a-c] §1.2 |
| 4 | W ⊆ W^eq ⊆ Ŵ for every A and every d | PROVED and checked | [11a] Prop. 1.8 (1) | [11a-c] §1.3 |
| 5 | No algebraicity: J_d(Q) = I_d(Q) for every real orbit Q of length at most d | PROVED and checked | [11a] Prop. 1.8 (2) | [11a-c] §1.3 |
| 6 | No algebraicity and least supports up to length d: W^eq = Ŵ | PROVED and checked | [11a] Prop. 1.8 (3) | [11a-c] §1.3 |
| 7 | No algebraicity: BLin^eq_E(Q) ⊆ BLin_E(Q), with equality if every invariant relation on Q is a coordinate equivalence; with algebraicity the inclusion can fail (`paired`) | PROVED and checked | [11a] Lemma 1.10; [11a-c] Lemma 1.1 | [11a-c] §1.4 (gap G1 repaired) |
| 8 | (O1): Cog_E(Q) ⊆ BLin^eq_E(Q) for every S-orbit Q, with no hypothesis on A; sharp form: for each duo pair (a, b) and each invariant relation ~ other than equality, some j has [a, b]_K ~ [a, b]_{K ∪ {j}} for all K ∌ j | PROVED and checked | [11a] Lemma 2.1; [11b] Lemma 2.3, Cor. 2.4 | [11a-c] §2.1; [11b-c] §3.2 |
| 9 | (O2): no algebraicity, length 1: the duo pairs generate the finest invariant relation ≈ other than equality, and Cog_E(Q) = BLin^eq_E(Q) = ker σ_≈ | PROVED and checked | [11a] Lemma 2.2; [11b] Lemma 2.2, Prop. 2.7 | [11a-c] §2.2; [11b-c] §3.2 |
| 10 | Key lemma (no algebraicity): every G_S-invariant equivalence relation other than equality on an S-orbit contains one of R_1, …, R_m; hence BLin^eq_F(Q) = BLin^loc_F(Q) ⊆ BLin_F(Q) | PROVED and checked | [11b] Lemma 2.5, Cor. 2.6 | [11b-c] §3.2; exact test in §5.2 |
| 11 | (O3): a Ramsey age gives (AD), that is, acl^eq = dcl^eq over finite sets of imaginaries | PROVED and checked | [11a] Lemma 2.3; [11b] Rem. 2.10 | [11a-c] §2.3 (error E2 in the next sentence) |
| 12 | (AD) for one-element sets gives (D1) and the uniqueness of bijective G-maps; every G-map from an imaginary orbit to itself is bijective | PROVED and checked | [11a] Lemmas 2.4–2.6 | [11a-c] §2.4 |
| 13 | A Ramsey age gives: every imaginary orbit has a G-invariant linear order; a finite imaginary orbit has one element; an invariant equivalence relation with finite classes is equality | PROVED but unchecked | [11d] Lemma 4.1 | none |
| 14 | No infinite finite union of imaginary orbits over a finite S carries an Aut(A/S)-invariant group structure | PROVED but unchecked; it uses Macpherson (1991), read in the abstract only | [11d] Fact 4.2, Cor. 4.3 | none |

### 1.2 The main step on real orbits

| # | claim | status | proof | check |
|---|---|---|---|---|
| 15 | Slices of a vector of BLin^eq (or BLin^loc) over S lie in BLin^eq (or BLin^loc) over S ∪ {z}; BLin^loc and Cog split along the classes of Ξ = R_1 ∨ … ∨ R_m | PROVED and checked | [11b] Lemmas 2.8, 2.9 | [11b-c] §3.2 |
| 16 | Analogue of `lem:fixed-classes`: if an extremely amenable subgroup Γ of Aut(A/S) fixes v modulo a Γ-invariant subspace U, and the sum of v over every Γ-orbit is 0, then v ∈ U | PROVED and checked | [11b] Lemma 5.0 | [11b-c] §3.5 |
| 17 | Let K = {π ∈ Aut(A/S) : π(v) − v ∈ Cog_F(Q)}, T the set of atoms of v, z ∈ T and H = Aut(A/S ∪ (T \ {z})). If some element of K ∩ H moves z, then K contains every element of H that maps the minimal block β_z of z over S ∪ (T \ {z}) onto itself | PROVED and checked | [11b] Lemma 5.1 | [11b-c] §3.5 |
| 18 | "If K contains Aut(A/S ∪ T) and the twin moves of every atom, then the orbit sums of some extremely amenable subgroup of K vanish" (the crux of (O5)) | FALSE (C-relation, v = z_1 − z_3; also with all moves that fix every other atom, six atoms) | [11b] Prop. 5.2, Rem. 5.3 | [11b-c] §3.5 |
| 19 | Transport lemma and pivot lemma; they use only no algebraicity and twin rules ((t1) to (t4)) | PROVED and checked | [11b] Lemmas 3.1, 3.2, 3.4 | [11b-c] §3.3 |
| 20 | No algebraicity, twin rules for every point over every finite set (true for a Ramsey age) and the pivot property (P) give BLin^eq_F(Q) = Cog_F(Q) for every finite S, every S-orbit Q and every field | PROVED and checked | [11b] Thm. 3.6, with the remark of [11b-c] §3.3 | [11b-c] §3.3 |
| 21 | (P), hence (MS^eq) for every S, m and F: for (Q², E, <_lex), for k nested convex equivalence relations, and for the convexly ordered binary branching C-relation (Ramsey CITED: [KPT] Thm. 6.6, Cor. 6.8; [Bod12] Ex. 8.1.8) | PROVED and checked | [11b] Prop. 4.2, Cor. 4.3, Prop. 4.9, Prop. 4.7, Cor. 4.8 | [11b-c] §3.4 |
| 22 | (Q, E, <) with n dense classes (not Ramsey) has twin rules and (P); so (MS^eq) holds for every S, m and F | PROVED but unchecked | [11b-c] §4.1 Claim 2, §4.3 Claim 3 | none |
| 23 | "No algebraicity and least supports up to length 2 give (MS^eq) on the orbits of pairs" | FALSE (A_1 of `rmk:conj-false`, not Ramsey; it has twin rules, and (P) fails exactly where Cog fails) | [11b] §6.2; [11b-c] §4.2 | [11b-c] §3.6 |
| 24 | (P) is not necessary: it fails in the universal permutation (a hand example) and in (Q², E, <_lex) with two generic orders, where window certificates still hold | COMPUTED, and a hand example | [11b] §7, Rem. 3.8; [11b-c] §5.3 | [11b-c] §5.1 (reproduced) |
| 25 | Dual form of (MS^eq) by [Ev] Cor. 1.5 | CITED, correct after repair (use the canonical structure of G_S, [Ev] §1.3) | [11b] §6.3 | [11b-c] §3.6 |
| 26 | (MS^eq) for every structure with a Ramsey age and no algebraicity | OPEN | [11b] §6, §8 | agreed in [11b-c] §2 |

### 1.3 Reconstruction at every level d

| # | claim | status | proof | check |
|---|---|---|---|---|
| 27 | The types of relevant imaginary orbits are finitely many and strictly partially ordered by "has a G-map onto"; a proper quotient comes later; the one-element type is last | PROVED and checked | [11c] Lemma 1.3 ([11a] Lemma 3.4 for d = 1) | [11c-c] §1 |
| 28 | Balance: if all coefficients at later types vanish, every component of the coefficient at I_k lies in BLin^eq_F(I_k) | PROVED and checked | [11c] Lemma 2.1 ([11a] Lemma 3.9) | [11c-c] §1 |
| 29 | Intrinsically extractable vectors lie in BLin^eq; lifting: λ ⊗ u, symmetrised over the group of bijective G-maps of I_k, is the coefficient of a vector of W whose later coefficients vanish | PROVED and checked | [11c] Def. 3.1, Lemmas 3.2, 3.3 | [11c-c] §2 |
| 30 | Reconstruction relative to a list: if each such group has order invertible in F and the coefficients lie in the span of the list-extractable vectors, then W = W^eq | PROVED and checked | [11c] Thm. 3.4 | [11c-c] §2 |
| 31 | Intrinsic form: (D1) and BLin^eq_F(I) = Cog^ex_F(I) for every relevant imaginary orbit I with at least two elements give W = W^eq | PROVED and checked | [11c] Cor. 3.6 | [11c-c] §2 |
| 32 | (ADpt) makes the cogs of the note intrinsically extractable, without least supports: Cog_F(Q) ⊆ Cog^ex_F(Q) ⊆ BLin^eq_F(Q) | PROVED and checked | [11c] Prop. 4.1, Lemma 4.2 | [11c-c] §3 |
| 33 | No algebraicity: Cog^ex_F(Q) ⊆ Cog_F(Q) for every real orbit Q (so equality under (ADpt)) | PROVED but unchecked | [11c-c] §3, nit N2 | none |
| 34 | Converse on real orbits: no algebraicity and W = W^eq for every W at level m give (MS^eq) for every orbit of length m (S = ∅) | PROVED and checked | [11c] Prop. 4.3 | [11c-c] §3 |
| 35 | No algebraicity: (MS^eq) holds for an orbit Q if and only if W = W^eq for W = Cog_F(Q) | PROVED but unchecked (one direction is row 34) | [11d] Lemma 4.4 | none |
| 36 | **Theorem B**: (AD) (for example a Ramsey age), (MS^eq) on the real orbits of length 1 to d, and BLin^eq_F(I) = Cog^ex_F(I) on the other relevant imaginary orbits with at least two elements give W = W^eq at level d; no algebraicity is not used | PROVED and checked | [11c] Thm. 4.4 | [11c-c] §3 |
| 37 | Coordinate cogs: under (C1) to (C3), moving the free coordinates of e one at a time gives a non-zero intrinsically extractable vector | PROVED and checked | [11c] Prop. 5.3 | [11c-c] §4 (nits N4, N5) |
| 38 | "(MS^eq) on the real orbits of length at most d gives W = W^eq at level d" | FALSE | [11a] Rem. 3.13; [11c] Prop. 6.1 (1), (2) | [11a-c] §3.9; [11c-c] §5 |
| 39 | At d = 1, under Ramsey and no algebraicity, a reconstruction from the real main step alone would prove row 74 | PROVED and checked | [11c] Prop. 6.1 (3) | [11c-c] §5 |
| 40 | * The main step on the sorts at d = 1, for all Ramsey structures with no algebraicity, implies row 74 and `conj:ramsey` in full | PROVED and checked * | Corollary 3.7 below | observed in [11c-c] §9, item 7 |

### 1.4 The case d = 1 and blow-ups

| # | claim | status | proof | check |
|---|---|---|---|---|
| 41 | (D1) and (D2) give W = W^eq for every equivariant W ⊆ Lin_F binom(A, 1), and BLin^eq_E(X) = Cog_E(X) (twin pairs) on every sort X with at least two elements; neither no algebraicity nor the Ramsey property is used | PROVED and checked | [11a] Thm. 3.3 | [11a-c] §3, §11.3 (nit N1) |
| 42 | A Ramsey age and (D2) give W = W^eq at d = 1 | PROVED and checked | [11a] Cor. 3.11 | [11a-c] §3.9 |
| 43 | `paired` (Ramsey, algebraicity) satisfies (D1) and (D2); so W = W^eq at d = 1, while W ≠ Ŵ for some W | PROVED and checked; COMPUTED | [11a] Rem. 3.12 (c) | [11a-c] §3.9, §8 |
| 44 | The doubled convex equivalence relation (Ramsey, algebraicity, no least supports) satisfies (D1) and (D2); so W = W^eq at d = 1 | PROVED but unchecked; COMPUTED | [11a-c] Lemma 8.1 (written by the checker) | none |
| 45 | Blow-ups B_d[Q]: homogeneous, no algebraicity, Ramsey if B is; (q^(-1) W_1)^eq = q^(-1)(W_1^eq), so level d of B becomes level 1 of B_d[Q] | PROVED and checked | [11a] Prop. 5.2 | [11a-c] §5.1 |
| 46 | Reduction: "Ramsey and no algebraicity give W = W^eq at d = 1" is equivalent to "Ramsey gives W = W^eq at every d, with or without algebraicity"; the latter implies `conj:ramsey` in full | PROVED and checked | [11a] Cor. 5.3, Rem. 5.4 | [11a-c] §5.2 |
| 47 | Transfer to blow-ups for every equivariant W, also for W that vanish on some orbits | PROVED but unchecked | [11d] Lemma 3.5 | none |
| 48 | Ord_2[Q] (Ramsey, no algebraicity) fails (D2), and W = W^eq at d = 1 (one step CITED: [YBK] Thm. 8.14) | PROVED and checked | [11a] Ex. 5.5 | [11a-c] §5.3 |
| 49 | "A Ramsey age gives (D2)"; "(D2) is necessary for W = W^eq at d = 1" | FALSE (row 48) | [11a] Ex. 5.5 | [11a-c] §5.3 |
| 50 | CE_2[Q] and Grid_d[Q] (Ramsey, no algebraicity, (D2) fails): W = W^eq at d = 1 | PROVED but unchecked (from rows 47, 57 and 64) | [11d] Rem. 3.7 | none |

### 1.5 Examples and counterexamples

| # | claim | status | proof | check |
|---|---|---|---|---|
| 51 | (Q, E, <) with n dense classes, d = 1: the equivariant subspaces are 0, Cog = ker σ, BLin, Lin and, for finite n, W_T = {all class sums are equal} | PROVED and checked (after repair E1) | [11a] Prop. 4.3 | [11a-c] §4.3 |
| 52 | n = 2 and n = ω, d = 1: W = W^eq for every W | PROVED and checked | [11a] Prop. 4.4 (2) | [11a-c] §4.4 |
| 53 | "No algebraicity gives W = W^eq at d = 1": for 3 ≤ n < ω, W_T ≠ W_T^eq over every field | FALSE | [11a] Prop. 4.4 (3) | [11a-c] §4.4 (recomputed by hand) |
| 54 | (D1) and (D2) hold for n = ω; n = 2 fails (D1) only; 3 ≤ n < ω fails (D2) only | PROVED and checked | [11a] Prop. 4.4 (5) | [11a-c] §4.4 |
| 55 | (Q², E, <_lex): Ramsey (CITED: [KPT] Thm. 6.6, Cor. 6.8), no algebraicity, no least supports up to length 1, (D1), (D2); W = W^eq for every W at d = 1; Cog ≠ Ĉog | PROVED and checked | [11a] Prop. 4.7 | [11a-c] §4.5 |
| 56 | Two nested convex equivalence relations: Ramsey; W = W^eq at d = 1 | PROVED and checked | [11a] Ex. 4.8 | [11a-c] §4.6 |
| 57 | (Q², E, <_lex), d = 2: eight types of relevant imaginary orbits; W = W^eq for every W and every field; W_0 ≠ Ŵ_0 | PROVED and checked | [11c] Prop. 7.1; another proof: [11d] Thm. 2.9 (unchecked) | [11c-c] §6.1 (types confirmed by an independent program) |
| 58 | Convexly ordered C-relation: least supports up to length 1 but not 2; BLin ≠ Cog on the pairs, so W ≠ Ŵ for some W at d = 2 | PROVED and checked | [11b] §4.2, after Cor. 4.8 | [11b-c] §3.4 |
| 59 | * Convexly ordered C-relation, d = 1: W = W^eq for every W | PROVED and checked * | [11d] §3.2; Remark 3.9 below | ingredients in [11b-c] §3.4 |
| 60 | (Q, E, <), n = ω, d = 1: the hypotheses of row 31 hold | PROVED and checked | [11c] §8.1 | [11c-c] §6.2 |
| 61 | (Q, E, <), n = ω, d = 2: eight types; (D1) fails at the ordered pairs of classes; (AD) fails at the unordered pairs of classes; Cog^ex_F(X) = 0 for the sort X of classes if char F ≠ 2 | PROVED and checked | [11c] Lemma 8.1, Rem. 8.4 | [11c-c] §6.2 (types confirmed independently) |
| 62 | "(Q, E, <) with n = ω satisfies W = W^eq at every level": false at d = 2 over every field of characteristic 2 (W_Φ, W_Ψ and the cyclic W_3) | FALSE | [11c] Prop. 8.6 | [11c-c] §6.2, §8 (repair N1) |
| 63 | (Q, E, <), n = ω, d = 2, char F ≠ 2: W = W^eq for every W | PROVED and checked | [11c] Prop. 8.7 | [11c-c] §6.2 |
| 64 | The grid (Ramsey, algebraicity): every imaginary orbit is a product of two orbits of Ord; W = W^eq at every d (uses [YBK] Thm. 8.14); W ≠ Ŵ for some W at d = 1 | PROVED but unchecked | [11d] Lemmas 3.2, 3.3, Thm. 3.4 | none |
| 65 | Products A ⊠ B of Ramsey structures with no algebraicity and least supports satisfy W = W^eq at every d (uses Chapter 4) | PROVED but unchecked | [11d] Rem. 3.6 | none |
| 66 | "If W = W^eq for every W at level d, then BLin^eq = Cog^ex on every relevant imaginary orbit with at least two elements" (necessity of hypothesis (b) of Theorem B), without the Ramsey property | FALSE (rows 61, 63) | [11c] Rem. 4.5 | [11c-c] §3 |

### 1.6 Computations

| # | claim | status | proof | check |
|---|---|---|---|---|
| 67 | d = 1, (Q², E, <_lex) and (Q, E, <) with n = 2, 3, ω: 16 runs; they agree with rows 52, 53, 55 | COMPUTED | [11a] §7 | reproduced in [11a-c] §7, §11.4 |
| 68 | d = 1, `paired` (4848 instances) and the doubled convex relation (1581): no W ≠ W^eq; controls show that the coupled components of W^eq are needed | COMPUTED | [11a-c] §8 | by the checker |
| 69 | Window certificates for (MS^eq) (S = ∅, m ≤ 4): in (Q², E, <_lex) alone and with one or two generic orders, and in the C-relation alone and with a generic graph; vectors that violate (P) included | COMPUTED | [11b] §7 | reproduced in [11b-c] §5.1 |
| 70 | A_1: the invariant φ vanishes on every balanced vector with a pivot (129 150 vectors); (Q, E, <) window certificates; exact test of the key lemma | COMPUTED | [11b-c] §5.2 | by the checker |
| 71 | d = 2: exact lists of quotients; the four-cycle lemma on complete graphs; both counterexamples of row 62; (Q², E, <_lex): 504 of 504 instances exact | COMPUTED | [11c] §9 | reproduced in [11c-c] §7 |
| 72 | The age of the expansion (Q, E, <, <') is a Ramsey class ([B14] Thm. 1.3); so the Evans bounds of [11c] §9.4 are exact, and the 57 instances in odd characteristic without a window certificate satisfy W ∩ V_S = W^eq ∩ V_S | CITED; COMPUTED | [11c-c] R1, §7.3; [11d] §3.3 | [11c-c] §7 |
| 73 | 379 358 instances on ten Ramsey structures ((Q², E, <_lex) up to d = 3, two nested relations, the C-relation, both with a generic order, `paired`, the grid, three blow-ups): no W ≠ W^eq | COMPUTED | [11d] §6 | not checked; part reproduced in Section 8 below |

### 1.7 Open problems

| # | claim | status | where |
|---|---|---|---|
| 74 | **Conjecture**: a Ramsey age gives W = W^eq for every d and every W (with or without algebraicity); equivalently, its case d = 1 with no algebraicity | OPEN | Conjecture 5.1 |
| 75 | The main step on sorts: Ramsey and no algebraicity give BLin^eq_F(X) = Cog^ex_F(X) for every sort X (d = 1); it implies row 74 | OPEN | Problem 5.2 |
| 76 | (MS^eq) on real S-orbits without the pivot property | OPEN | [11b] §8 |
| 77 | BLin^eq = Cog^ex on the relevant imaginary orbits that are not real, at level d ≥ 2: for example (Q², E, <_lex) at d = 3, two nested relations and the C-relation at d = 2 | OPEN; [11d] R4, R7, R9 test W = W^eq there (COMPUTED) | [11c] §10; [11d] §5 |
| 78 | Is hypothesis (b) of Theorem B necessary for Ramsey structures? | OPEN | [11c] Rem. 4.5 |
| 79 | Can (D1) be dropped from row 41? | SETTLED later (PROVED and checked): yes if char F divides no order \|Aut_G(X)\| of a sort X, in particular if char F = 0; no in general, with a counterexample for every char F = p > 0 | `20-two-classes.md`, Theorem 6.1, Example 6.2; before: [11a] §6.1 (2) |
| 80 | Is there a Ramsey structure with no algebraicity for which W = W^eq depends on the characteristic? | OPEN | [11c] §10 (4) |
| 81 | Imaginaries without coordinates; a sort with an invariant binary operation that is not a group operation (for example a Steiner quasigroup) in a Ramsey structure with finitely many relations and no algebraicity | OPEN | [11c] Rem. 5.6; [11d] §5 (4) |
| 82 | Least supports up to length d only (the open case of `conj:ramsey`, `rmk:ramsey-main` (1)); contained in row 74 by rows 6 and 46 | OPEN | [11a] Rem. 5.4 |

---

## 2. Definitions

**Setting 2.1.** A is a countable homogeneous relational structure with finitely many relations, one of them a linear order <. G = Aut(A), F is a field and d ≥ 0. For a set Y of elements of sets on which G acts, G_Y is its pointwise stabiliser; Y *defines* x if G_Y ⊆ G_x. S-orbits, Lin_F, BLin_F(Q), duo orbits, cogs, Cog_F(Q) and Ŵ are as in Chapters 2 and 3 of the note.

**Definition 2.2 (imaginary orbits; [11a] Def. 1.2, [11c] Def. 1.2).** Let S ⊆ A be finite. An *imaginary orbit over S* is the set I = Q/~ of classes, where Q is an S-orbit and ~ is an Aut(A/S)-invariant equivalence relation on Q. For S = ∅ its elements are *imaginaries*. A *G-map* is a G-equivariant map between imaginary orbits; it is onto. An imaginary orbit is *relevant* (for d) if some G-map maps an orbit of d-sets onto it. For d = 1 the relevant imaginary orbits are the *sorts*, and their elements are the *point-imaginaries*.

**Definition 2.3 (the imaginary local closure; [11a] Def. 1.4).** Let I be an imaginary orbit. J_d(I) is the set of pairs (O, p), where O is an orbit of d-sets and p : O → I is a G-map; it is finite. For v ∈ Lin_F binom(A, d) and e ∈ I,

  v|^eq_I(e) = ( Σ { v(a) : a ∈ O, p(a) = e } )_{(O, p) ∈ J_d(I)} ∈ F^{J_d(I)}.

For an equivariant subspace W, let E^eq_I = {w|^eq_I(e) : w ∈ W, e ∈ I}. The *imaginary local closure* W^eq is the set of all v with v|^eq_I(e) ∈ E^eq_I for every imaginary orbit I and every e ∈ I.

Four remarks explain why this version works best.
- (a) Finitely many conditions. Up to isomorphism, finitely many imaginary orbits have J_d(I) ≠ ∅, and the conditions move along bijective G-maps (row 3).
- (b) One vector for each imaginary orbit. The components of all maps to one imaginary orbit form one vector, as the note collects all pairs (O, ι) for one orbit Q. This coupling matters. With uncoupled components the closure is strictly larger than W in some instances of `paired` and of the doubled convex relation, which are Ramsey structures with algebraicity ([11a-c] §8, controls). It also matters for (Q, E, <) with n = 2 classes in characteristic other than 2: two maps go from the points to the classes, and the coupled pair of class sums is what gives W_T = W_T^eq there ([11a] Prop. 4.4 (2)); each class sum alone gives no condition.
- (c) All G-maps. J_d(I) contains every G-map, also a map such as "a point ↦ its partner" in a structure with algebraicity ([11a] Ex. 1.5 (b)). Under no algebraicity, the components at a real orbit are those of the note (row 5).
- (d) Consistency with the note. W ⊆ W^eq ⊆ Ŵ always, and W^eq = Ŵ under no algebraicity and least supports up to length d (rows 4, 6). So `cor:ramsey-main` (if Chapter 4 is correct) proves the conjecture of Section 5 for the structures with no algebraicity and least supports.

**Definition 2.4 (balanced vectors).** Let I be an imaginary orbit over S, and E ⊆ F^J a subspace. BLin^eq_E(I) is the set of u ∈ Lin_E I whose class sums vanish for every Aut(A/S)-invariant equivalence relation on I other than equality ([11a] Def. 1.9). For an S-orbit Q, (MS^eq) is the statement BLin^eq_F(Q) = Cog_F(Q). Under no algebraicity, m relations suffice ([11b] Lemma 2.5): a R_j b if a and b agree outside position j and b_j lies in the minimal block of a_j over S and the other entries of a. The *minimal block* [z]_X is the class of z for the equivalence relation on the Aut(A/X)-orbit of z that the twin pairs over X generate ([11b] Def. 1.1).

**Definition 2.5 (extractable vectors; [11c] Def. 3.1 (2)).** Let I be a relevant imaginary orbit, e ∈ I and u ∈ Lin_F I. The vector u is *intrinsically extractable at e* if for every finite set Y of relevant imaginaries there are P ∈ F[G] and g ∈ G with g(P(e)) = u and P(y) = 0 for every y ∈ Y that does not define e. Cog^ex_F(I) is the span of these vectors. Always Cog^ex_F(I) ⊆ BLin^eq_F(I) (row 29). Examples: the cogs of the note under (ADpt) (row 32); x − x' for a twin pair of a sort in the sense of [11a] Def. 3.6 ([11c] Rem. 3.7); products of moves of free coordinates (row 37). The members of a class define the class (O6). So P moves the members with the class, and P must kill only the imaginaries that do not define e.

**Definition 2.6 (conditions).**
- (AD) For every finite set Y of imaginaries and every imaginary x: if the G_Y-orbit of x is finite, then G_Y ⊆ G_x. This is acl^eq = dcl^eq. (ADpt) is the case Y = {y} with x a point.
- (D1) No element of a relevant imaginary orbit defines another element of the same orbit.
- (D2) (for d = 1) If a finite set of point-imaginaries defines a point-imaginary x that G moves, then one element of the set defines x.
- *Twin rule*: `defn:twin-rule`. Under no algebraicity, z has a twin rule over S if Aut(A/S ∪ {z}) is extremely amenable (`lem:twin-rule-exists`), in particular if the age is a Ramsey class (`thm:kpt`). No least supports are needed.
- (P) *Pivot property* ([11b] Def. 3.5). For every finite S, every S-orbit Q of length m ≥ 2, every class c of Ξ = R_1 ∨ … ∨ R_m and every finite set F of tuples of c, there are a position i and a point y such that y lies in [z]_{S ∪ P(z)} for every i-th entry z of a tuple of F; here P(z) is the set of the other entries of the tuples of F with z at position i.

---

## 3. The main statements

**Theorem 3.1 (comparison; [11a] Prop. 1.8).** For every A and d, W ⊆ W^eq ⊆ Ŵ. If A has no algebraicity and least supports up to length d, then W^eq = Ŵ.

**Theorem 3.2 (reconstruction; [11c] Cor. 3.6, Thm. 4.4, Prop. 4.3).**
1. Suppose (D1), and BLin^eq_F(I) = Cog^ex_F(I) for every relevant imaginary orbit I with at least two elements. Then W = W^eq for every equivariant W ⊆ Lin_F binom(A, d).
2. (Theorem B) Suppose (AD), for example that the age of A is a Ramsey class. Suppose that BLin^eq_F(Q) = Cog_F(Q) for every orbit Q of a tuple in binom(A, m), 1 ≤ m ≤ d, and that BLin^eq_F(I) = Cog^ex_F(I) for every other relevant imaginary orbit I with at least two elements. Then W = W^eq for every equivariant W ⊆ Lin_F binom(A, d).
3. Conversely, if A has no algebraicity and W = W^eq for every equivariant W at level m, then BLin^eq_F(Q) = Cog_F(Q) for every orbit Q of length m.

*Main steps of the proof.* The proof of `prop:reconstruction` is repeated over the types of relevant imaginary orbits, from the coarsest to the finest. The balance lemma puts the next coefficient into BLin^eq. An extractable vector lifts to a vector of W whose later coefficients vanish. Under (ADpt), the cogs of the note are extractable: a switch over a set that contains, for each imaginary that does not define a, a support that misses one entry of a, kills these imaginaries. Parts 1 and 2 do not use no algebraicity.

**Theorem 3.3 (the real main step; [11b] Thm. 3.6 and [11b-c] §3.3).** Suppose that A has no algebraicity, that every point z ∉ S has a twin rule over every finite set S (true for a Ramsey age), and that A has the pivot property (P). Then BLin^eq_F(Q) = Cog_F(Q) for every finite S, every S-orbit Q and every field F.

*Main steps of the proof.* Induction on the length m. The key lemma gives BLin^eq = BLin^loc, and the problem splits along the classes of Ξ (rows 10, 15). A vector supported in one class has a pivot position. Its slices there lie in BLin^loc over S ∪ {z} (row 15), hence in Cog by induction. The transport lemma moves each slice to the pivot point inside a minimal block, by twin rules and `lem:twin-rule-cogs`; the result has one atom at that position and is balanced, so it is 0. The proof uses `lem:twin-rule-pairs` and `lem:twin-rule-cogs` of Chapter 4; [11b] §3.0 and [11b-c] §3.3 checked their proofs line by line.

**Theorem 3.4 (the case d = 1; [11a] Thm. 3.3, Cor. 3.11).** Suppose (D1) and (D2). Then W = W^eq for every equivariant W ⊆ Lin_F binom(A, 1). A Ramsey age gives (D1) through (AD). So a Ramsey age and (D2) give W = W^eq at d = 1. No algebraicity is not used.

**Theorem 3.5 (reduction to d = 1; [11a] Prop. 5.2, Cor. 5.3).** The blow-up B_d[Q] replaces each d-set of B by a dense convex fibre. It has no algebraicity, its age is a Ramsey class if the age of B is, and level d of B becomes level 1 of B_d[Q]. Hence the following are equivalent:
- (a) every structure with a Ramsey age and no algebraicity satisfies W = W^eq at d = 1;
- (b) every structure with a Ramsey age, with or without algebraicity, satisfies W = W^eq at every level d.
Statement (b) implies the conclusion of `conj:ramsey` for every d (Theorem 3.1).

**Theorem 3.6 (structures without least supports; checked).**
1. (Q², E, <_lex): W = W^eq for every W at d = 1 and at d = 2, over every field; W ≠ Ŵ for some W at d = 1 and at d = 2; (MS^eq) for every S-orbit (rows 55, 57, 21).
2. Two nested convex equivalence relations: W = W^eq at d = 1; k nested convex equivalence relations: (MS^eq) for every S-orbit (rows 56, 21).
3. The convexly ordered binary branching C-relation: (MS^eq) for every S-orbit; W = W^eq at d = 1; W ≠ Ŵ for some W at d = 2 (rows 21, 58, 59).
4. Ord_2[Q]: (D2) fails, and W = W^eq at d = 1 (row 48).

**Corollary 3.7 (the main step on sorts suffices).** Suppose that the following statement (MS-sort) holds: *for every structure A as in Setting 2.1 whose age is a Ramsey class and which has no algebraicity, and for every sort X of A with at least two elements that is not isomorphic to an orbit of points, BLin^eq_F(X) = Cog^ex_F(X) (Definition 2.5 with d = 1).* Then every structure B as in Setting 2.1 whose age is a Ramsey class satisfies W = W^eq for every d and every equivariant W ⊆ Lin_F binom(B, d). In particular the conclusion of `conj:ramsey` holds for every d.

*Proof. We apply Theorem B at d = 1, and then the reduction of Theorem 3.5.* Let A be a structure with a Ramsey age and no algebraicity. By row 11, A satisfies (AD). For every orbit Q of points, BLin^eq_F(Q) = Cog_F(Q) by (O2) (row 9, with S = ∅ and E = F); this is the first hypothesis of Theorem B for d = 1. The relevant imaginary orbits for d = 1 are the sorts. So (MS-sort) is the second hypothesis of Theorem B. Theorem B gives W = W^eq for every equivariant W ⊆ Lin_F binom(A, 1). This is statement (a) of Theorem 3.5. So (b) holds, and with Theorem 3.1 it gives the conclusion of `conj:ramsey`. ∎

**Remark 3.8 (what (MS-sort) contains).** If A also satisfies (D2), then the conclusion of (MS-sort) holds for A. Indeed, a Ramsey age gives (D1); then BLin^eq = Cog on every sort with at least two elements, for the twin pairs of [11a] (row 41); and twin-pair differences are extractable ([11c] Rem. 3.7), so Cog ⊆ Cog^ex ⊆ BLin^eq. But (MS-sort) is not a simplification of the problem. Let B have a Ramsey age, and let A = B_d[Q] with the maps ρ : Aut(A) → Aut(B) and σ : Aut(B) → Aut(A) of [11a] Prop. 5.2 (2), and the fibre group N = ker ρ.

*Claim (proved here, unchecked).* Let I be a relevant imaginary orbit of B at level d with at least two elements. Then I is a sort of A that is not isomorphic to an orbit of points, and BLin^eq_F(I) and Cog^ex_F(I) are the same in A (for d = 1) and in B (for level d). So (MS-sort) for A contains the imaginary main step of B at level d, also on the real orbits of B.

*Proof. The group Aut(A) acts on I through ρ, and σ and ρ carry the operators of Definition 2.5 between A and B.* By [11a] Prop. 5.2 (4) and (6), the sorts of A are, up to isomorphism, the orbits of points O × Q and the relevant imaginary orbits of B at level d, on which Aut(A) acts through ρ; N moves points and fixes every element of I, so I is not isomorphic to an orbit of points. The invariant equivalence relations on I are the same for Aut(A) and for Aut(B), since ρ is onto; so BLin^eq_F(I) is the same. For "defines": an element y of a relevant imaginary orbit of B defines e in A if and only if it does in B, since the stabilisers in Aut(A) are the preimages under ρ. A point (x, r) of A defines e if and only if the d-set x defines e in B, since ρ maps the stabiliser of (x, r) onto the stabiliser of x. Now let u be extractable at e in B, and let Y be a finite set of point-imaginaries of A. Apply the definition in B to the set of the elements of Y that are imaginaries of B and the d-sets x with (x, r) ∈ Y; this gives P and g. Then σ(P) and σ(g) work in A: on I they act as P and g, and σ(P) maps (x, r) to the image of P(x) under the injective linear map x' ↦ (x', r), which is 0 if P(x) = 0. Conversely, if P and g work in A for a finite set Y of imaginaries of B, then ρ(P) and ρ(g) work in B. ∎

So (MS-sort) is the most compact form of the problem, not an easier one. Whether it is also necessary for Conjecture 5.1 is OPEN (row 78).

**Remark 3.9 (the C-relation at d = 1, row 59).** The convexly ordered binary branching C-relation has no algebraicity, and its automorphism group is transitive on the increasing pairs, hence primitive on the points ([11b] §4.2, facts (F1) to (F6), checked in [11b-c] §3.4). So BLin_F = Cog_F on the orbit of points (`lem:degree-one`), and W = Ŵ for every W at d ≤ 1 (`cor:degree-one`). Since W ⊆ W^eq ⊆ Ŵ (row 4), W = W^eq.

---

## 4. Counterexamples: which hypotheses are needed

**4.1 Finite sorts: (Q, E, <) with 3 ≤ n < ω dense classes, d = 1** ([11a] Prop. 4.4 (3), row 53). Let W_T be the set of vectors whose class sums are all equal. If char F does not divide n, then W_T^eq = Lin_F A, and a single point lies in W_T^eq but not in W_T. If char F divides n, then W_T^eq = BLin(A), and a − b with [a] ≠ [b] lies in W_T^eq but not in W_T. The structure has no algebraicity and satisfies (D1) and (MS^eq) on every real S-orbit of length 1 (by row 22, unchecked, even on every real S-orbit of every length). It fails the Ramsey property, (D2) and (AD): G acts on the n classes as the full symmetric group. The proof of Theorem 3.4 stops at the sort X of classes: Cog^ex_F(X) = 0 ([11c-c] §9, item 2), while BLin^eq_F(X) ≠ 0.

**4.2 Symmetric sorts: (Q, E, <) with n = ω, d = 2, char F = 2** ([11c] Prop. 8.6, row 62). Let p_0 < p_1 < p_2 with p_0 E p_2 and p_1 in another class, g_3 = (p_0, p_1) + (p_0, p_2) + (p_1, p_2), and W_3 the equivariant subspace that g_3 generates. Let s_0 < s_1 < s_2 with s_1 E s_2 and s_0 in another class, and u_3 = (s_0, s_1) + (s_0, s_2) + (s_1, s_2). Then u_3 ∈ W_3^eq and u_3 ∉ W_3. The hidden invariant is Ψ = Φ + σ_E on the kernel K of the coefficient at the unordered pairs of classes. Here γ_v(C, D) is the sum of v(x, y) over the pairs with x ∈ C and y ∈ D, for distinct classes C and D; on K, γ_v is symmetric, and Φ(v) is the sum of γ_v(C, D) with one term for each unordered pair {C, D}. σ_E is the sum of v over the pairs inside one class. Ψ vanishes on W_3, and Ψ(u_3) = 1. The structure has no algebraicity, (MS^eq) holds on its real orbits of length at most 2 ([11c] Lemma 8.3), and W = W^eq at d = 1. It fails (D1) (the ordered pairs of classes have the automorphism (C, D) ↦ (D, C)) and (AD) (a class has two conjugates over an unordered pair of classes). In characteristic other than 2, W = W^eq for every W at d = 2 (row 63).

**4.3 What 4.1 and 4.2 show.** No algebraicity does not suffice, also at d = 1. The main step on real orbits does not suffice (row 38); a proof must use the imaginary orbits. The Ramsey property excludes both mechanisms. A Ramsey age gives (AD) (row 11). By (AD) for Y = ∅, every finite imaginary orbit has one element; this excludes 4.1. By (AD) for one-element sets, (D1) holds, so no relevant imaginary orbit has a non-trivial bijective G-map to itself (row 12); this excludes the ordered pairs of classes of 4.2, and (AD) itself fails at the unordered pairs of classes there. Row 13 (unchecked) adds a G-invariant linear order on every imaginary orbit.

**4.4 The real main step needs the Ramsey property (or a substitute): A_1** (`rmk:conj-false`, row 23). A_1 has no algebraicity and least supports up to length 2, and its age is not a Ramsey class. At d = 2 every relevant imaginary orbit is real, so W^eq = Ŵ (row 6), and W ≠ Ŵ for some W. So BLin^eq_F(Q) = BLin_F(Q) ≠ Cog_F(Q) for some orbit Q of pairs ([11b] §6.2). A_1 has twin rules, and (P) fails exactly where Cog fails ([11b-c] §4.2). The blow-up of A_1 at level 2 is a counterexample at d = 1 with no algebraicity ([11a-c] §9, item 3).

**4.5 The group argument of Chapter 4 does not extend** ([11b] Prop. 5.2, Rem. 5.3, row 18). In the convexly ordered C-relation, v = z_1 − z_3 is a cog. The subgroup K' of the automorphisms that map the cone of z_1 at the meet of z_1 and z_3 onto itself contains Aut(A/{z_1, z_3}) and all twin moves of both atoms. Every subgroup of K' has an orbit on which the sum of v is 1. So the facts on K that Chapter 4 uses do not force vanishing orbit sums without least supports. The obstruction is the meet of z_1 and z_3, an imaginary that every twin move fixes. With least supports these facts give K = Aut(A/S) (`lem:support`).

**4.6 Further negative facts.** A Ramsey age does not give (D2), and (D2) is not necessary (Ord_2[Q], row 48). Without the Ramsey property, hypothesis (b) of Theorem B is not necessary (row 66). For a structure that is not Ramsey, the answer can depend on the characteristic (rows 62, 63).

---

## 5. Conjectures and open problems

**Conjecture 5.1 (row 74).** Let A be as in Setting 2.1, and suppose that the age of A is a Ramsey class. Then W = W^eq for every d ≥ 0 and every equivariant subspace W ⊆ Lin_F binom(A, d).

By Theorem 3.5 it is equivalent to its case d = 1 for structures with no algebraicity. By Theorem 3.1 it implies the conclusion of `conj:ramsey` for every d, including the case of least supports up to length d only, which `rmk:ramsey-main` (1) lists as open. The evidence:
- proofs: Theorem 3.4 (d = 1 under (D2)); Theorem 3.6; Chapter 4 with Theorem 3.1 (least supports; under check); and, unchecked, the grid at every d, its blow-ups and CE_2[Q] at d = 1 (rows 64, 50);
- computations: no instance with W ≠ W^eq on eleven Ramsey structures, about 9300 instances in checked runs (rows 67, 68, 71) and 379 358 in [11d] (row 73).

**Problem 5.2 (the main open step, row 75).** Let A have a Ramsey age and no algebraicity, and let X be a sort of A with at least two elements. Is BLin^eq_F(X) = Cog^ex_F(X)?

A positive answer implies Conjecture 5.1 (Corollary 3.7). Under (D2) the answer is yes (Remark 3.8). The difficulty is a point-imaginary x that a finite set of point-imaginaries defines, while no single element of the set defines x. Then the twin pairs of [11a] do not exist at x, and a cog must move several "coordinates" of x, as a switch moves the entries of a tuple. Three partial tools exist.
- Coordinates ([11c] Prop. 5.3): under (C1) to (C3), the free coordinates can be moved one at a time. In all decided Ramsey cases such coordinates exist: points, classes, meets, rows and columns ([11d] §4.5). But some imaginaries have no coordinates ([11c] Rem. 5.6, [11c-c] R2).
- The main step on "tuples of coordinates" ([11c] Rem. 5.5): it is the main step of the note for a structure in which a point defines its class. Chapter 4 does not cover this kind of algebraicity as it stands.
- Transport and pivots ([11b] §3): they prove the real main step under (P), and (P) fails in some Ramsey structures where computations still give (MS^eq) (row 24).

**Further open problems.** Rows 76 to 82: (MS^eq) without (P); the imaginary main step at d ≥ 2 for the test structures; the necessity of hypothesis (b) of Theorem B for Ramsey structures; (D1) in Theorem 3.4 (settled later, row 79); the dependence on the characteristic; imaginaries without coordinates and sorts with a non-group binary operation; least supports up to length d only.

---

## 6. The observations (O1) to (O6) of the task

- **(O1)** Correct: Cog_F(Q) ⊆ BLin^eq_F(Q) for every S-orbit Q, with no hypothesis on A (row 8).
- **(O2)** Correct under no algebraicity alone (row 9). The finest invariant relation other than equality is generated by the duo pairs.
- **(O3)** Correct (row 11). [11d] Lemma 4.1 (unchecked) strengthens it: a Ramsey age gives a G-invariant linear order on every imaginary orbit (row 13).
- **(O4)** Correct and sharpened. For d = 1: all equivariant W satisfy W = W^eq for n = ω and n = 2; for 3 ≤ n < ω, W_T ≠ W_T^eq over every field (rows 52, 53). The claim "imaginaries repair n = ω" holds for d = 1 only: at d = 2 it fails in characteristic 2 (row 62).
- **(O5)** The slice statement is correct (row 15). The analogue of `lem:fixed-classes` for an extremely amenable subgroup is correct (row 16). K contains the stabiliser of the minimal block β_z (row 17). The crux is FALSE as an implication (row 18). The replacement is the transport and pivot method (rows 19, 20).
- **(O6)** Correct. Switches do not apply to imaginary orbits. The replacement is the extractable vector (Definition 2.5): P must kill only the imaginaries that do not define e, and a move of a class moves its members with it ([11c] Rem. 5.4).

The working definitions need no change. Three precisions: J_d(I) contains all G-maps (Definition 2.3 (c)); only relevant imaginary orbits matter (Definition 2.2); the cogs of an imaginary orbit are the extractable vectors (Definition 2.5), not twin-pair differences, which can be 0 when (D2) fails.

---

## 7. Repairs that the checks require in the reports

- [11a] (from [11a-c] §0): E1, the first sentence of Prop. 4.3 must allow U = 0 (it misses Cog = σ^(-1)(0)); E2, the sentence after Lemma 2.3 must say "(AD) for sets Y with one element"; G1, the remark after Lemma 1.10 needs an example, given in [11a-c] Lemma 1.1; N1, "the main step holds on every sort" must say "on every sort with at least two elements"; N2, loose wording in Prop. 5.2 (6); N3, the suggestion for the note after `eg:counterexample` must say "for d = 1".
- [11b] (from [11b-c] §0): "never gives vanishing orbit sums" must read "does not give them in general"; the heading of §6.2 "The Ramsey hypothesis is needed" is misleading (twin rules suffice for §3; A_1 fails (P)); §6.3 must justify the Ramsey property of A with constants by the canonical structure of G_S ([Ev] §1.3, Thm. 1.7); Rem. 5.3 must say "every automorphism in G_S that fixes T \ {z}"; the numbers of Chapter 4 changed (now `lem:support` = Lemma 4.8, the twin-rule lemmas = Lemmas 4.13 to 4.15, `thm:ramsey-main` = Theorem 4.18).
- [11c] (from [11c-c] §0): N1, in the proof of Prop. 8.6 (2) use w − Φ(w) w'' (and w − Ψ(w) w'') to cover every field of characteristic 2; N2, the sentence "for real orbits the imaginary main step is (MS^eq)" needs Cog^ex ⊆ Cog, true under no algebraicity (row 33); N3 to N7 are presentation points (Rem. 3.7, Prop. 5.3, Def. 5.1, Def. 3.1, Rem. 4.5); R1, open problem 5 of [11c] is settled by [B14] Thm. 1.3 (row 72).
- [11d]: no check exists. Section 8 reruns part of its computations.

---

## 8. A partial rerun of the computations of [11d]

[11d] has no check. I reran 14 of its commands with its program `experiments/local-coefficients/examples/imaginaries_tests.rs` (the binary built from the current source; the same arguments and seeds as in [11d] §6). The commands run in `experiments/local-coefficients` as `target/release/examples/imaginaries_tests ARGUMENTS`; together they take about four minutes. **COMPUTED.** Every number agrees with the tables of [11d].

| arguments | structure | d, field | instances | W^eq < Ŵ | W = W^eq | W ≠ W^eq proved | [11d] |
|---|---|---|---|---|---|---|---|
| `sorts ce 2` | (Q², E, <_lex) | 2 | 33 and 15 orbitals; 14 sorts; the values of \|J\| of [11d] R1 | | | | R1 |
| `sorts crel 2` | C-relation | 2 | 43 orbitals; 7 relations; \|J\| = 1, 1, 1, 2, 2, 1, 1 | | | | R1 |
| `run fc3 1 3 3 5 1` | (Q, E, <), 3 classes (control, not Ramsey) | 1, F_3 | 1575 | 116 | 1517 | 58 | R2 |
| `run ce 1 2 3 5 1` | (Q², E, <_lex) | 1, F_2 | 217 | 26 | 217 | 0 | R2 |
| `run ce 2 3 3 5 2` | (Q², E, <_lex) | 2, F_3 | 1260 | 84 | 1260 | 0 | R3 |
| `run ce 2 2 4 5 3` | (Q², E, <_lex) | 2, F_2 | 10 380 | 1808 | 10 380 | 0 | R3 |
| `run nested 2 2 4 3 14` | two nested convex relations | 2, F_2 | 13 752 | 730 | 13 752 | 0 | R4 |
| `run paired 2 2 4 4 12` | `paired` (algebraicity) | 2, F_2 | 57 132 | 3800 | 57 132 | 0 | R6 |
| `run crel 2 2 3 4 7` | C-relation | 2, F_2 | 72 | 10 | 72 | 0 | R7 |
| `run ceo 2 2 3 3 21` | (Q², E, <_lex) with a generic order | 2, F_2 | 2800 | 40 | 2800 | 0 | R8 |
| `run pairedq 2 2 3 4 42` | blow-up of `paired` at level 1 | 2, F_2 | 11 639 | 290 | 11 639 | 0 | R10 |
| `run crelq 2 2 3 4 43` | blow-up of the C-relation at level 1 | 2, F_2 | 484 | 57 | 484 | 0 | R10 |
| `run grid 2 2 3 3 54` | the grid (algebraicity) | 2, F_2 | 2800 | 104 | 2800 | 0 | R12 |
| `oe-instance` | (Q, E, <), n = ω | 2, F_2 | the vector of [11c] Prop. 8.6 lies in W^eq ∩ V_S | | | | R5 |

So 100 536 instances on eight Ramsey structures are reproduced, and the control finds the 58 proved counterexamples of [11a] §7. A rerun with the same program shows only that the program prints the numbers of [11d]; it does not check the program. Three facts support the program. At d = 1 it reproduces the tables of [11a] §7, which another program computed, and that program was reviewed in [11a-c] §7 (see [11a-c] §9, item 6, and the rows `fc3` and `ce` above). For (Q², E, <_lex) at d = 2, its sorts and sets J agree with the independent program of [11c-c] §7.2. It detects the known failures for three classes. I also re-read the short proofs of [11d] Lemma 4.1 (row 13) and Lemma 3.5 (row 47) and found no error; this is not a referee check, and their status stays "PROVED but unchecked".
