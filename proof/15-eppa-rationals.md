# 15. EPPA in place of Ramsey over the rationals: synthesis of the reports 15a to 15c

Status of this file: run 1, complete.

**Question (Q1 over Q).** "If we replace Ramsey with EPPA, does a similar proof structure work?", with the field F = Q (more generally, char F = 0). In characteristic p > 0 the answer is negative in both readings ([13b], Theorem 4.1; [13], Proposition J1).

**Inputs.** All six files exist: [15a] `proof/15a-eppa-rationals-ordered.md` with `proof/15a-eppa-rationals-ordered-check.md`; [15b] `proof/15b-eppa-rationals-unordered.md` with `proof/15b-eppa-rationals-unordered-check.md`; [15c] `proof/15c-eppa-rationals-computations.md` with `proof/15c-eppa-rationals-computations-check.md`. I also read the final [13a] `proof/13a-eppa-method.md`, [13b] `proof/13b-eppa-counterexamples.md`, their checks (no claim wrong in either), and the synthesis [13] `proof/13-eppa.md` (not checked). No file is missing. I did not edit the reports or `experiment.tex`, and I ran no git command that changes the repository. I wrote no new program.

**Notation.** G = Aut(A), G_X = Aut(A/X). (H1) = no algebraicity, (LS) = least supports for every length, EA = extremely amenable, (MFC) = the conclusion of `lem:fixed-classes` for finite unions of G_X-orbits ([15a], Definition 2.2). Reading (R1): A = A⁻ with an independent generic linear order, Age(A⁻) has EPPA, Ŵ as in the note. Reading (R2): A has no order, Age(A) has EPPA, Ŵ^r is the refined and Ŵ^c the coarse local closure ([13a], Definition 5.2 and Section 1.3). T_Γ is the generic Γ-two-graph (Γ finite abelian), T_Γ^< its generic ordering, A_3 = T_(Z/2)^<. A_Q and A_P are the "relative orientation" and "relative pointing" structures of [15b], Sections 2.3 and 2.4. A_1 is the circular order with an independent linear order (`rmk:conj-false`).

---

## 0. Answer and claims

### 0.1 Answer to Q1 over Q

1. **(R1): yes, if the point stabilisers are EA.** EPPA of A⁻, (H1), (LS) and EA of G_X for every finite X ≠ ∅ give W = Ŵ for every d ([15a], Cor. 4.2). This covers every T_Γ^<, so A_3. Step 4 becomes a descent with type averages from EPPA; the twin rules of Step 2 come from EA.
2. Without such a hypothesis (R1) is OPEN. No counterexample is known, the cocycle mechanism gives none ([13b], Thm. 5.1), and EPPA cannot be dropped (A_1, Section 1.3).
3. **(R2): yes with refined coefficients,** if twin rules exist over sets of size at most d − 2 ([15b], Thm. 4.1), or if the generic ordering satisfies the conclusion of (R1) ([15a], Thm. 7.3, Cor. 7.4). The twin-rule hypothesis is not necessary for the conclusion (A_Q, A_P; Section 3). With coarse coefficients the answer is no, already over Q (random graph, d = 3).
4. (R2) for every EPPA structure with (H1) and (LS) is OPEN; every example of [15b], Table 2.5, with (H1) and (LS) satisfies the conclusion (S20, S24).

### 0.2 Claims

"Place" is the place of the complete argument or computation; "a", "b", "c" mean [15a], [15b], [15c], and the original claim ids follow in brackets. "Check" is the verdict of the check file: "ok" = correct, "ok+R" = correct after the repair of Section 2 that is named. The statements below already use the repaired forms.

**General tools**

| id | claim | status | place | check |
|---|---|---|---|---|
| S1 | (MFC) has a functional form (no non-zero invariant functional on an invariant space of sum-zero vectors); EA of G_X gives (MFC) over every field. | PROVED | a L. 2.3, 2.4 (C2) | ok |
| S2 | EPPA gives, for finitely many partial isomorphisms that fix X, extensions in G_X that generate a group with finite orbits. | PROVED | a L. 2.5; b L. 1.8; 13a L. 2.2 (a C3, b B8) | ok |
| S3 | Without order: EPPA and char F = 0 give the conclusion of `lem:fixed-classes` for every G_X and every G_X-orbit (average over the finite group induced on one finite orbit). | PROVED | b L. 1.9; 13a Cor. 3.4 (b B8) | ok |
| S4 | Type averages (AV_F)(X, P): EPPA of A⁻ and (H1) give them in characteristic 0; for T_Γ they exist whenever char F ∤ \|Γ\|. | PROVED | a L. 2.7 (C4) | ok+R (a1) |
| S5 | **Descent.** In (R1), (MFC) for G_(X∪{q}) and (AV_F)(X, G_X q) imply (MFC) for G_X. | PROVED | a Thm. 3.1 (C5) | ok; re-derived (1.2) |
| S6 | Char 0, EPPA of A⁻ and (H1): if G_Y has (MFC) for every \|Y\| ≥ k (for example, G_Y is EA for \|Y\| = k), then every G_X has (MFC). | PROVED | a Cor. 3.2 (C6) | ok+R (a1) |
| S7 | Ascent: in char 0, (MFC) for Aut(A^</X) gives (MFC) for Aut(A⁻/X) on orbits of injective tuples. | PROVED | a L. 7.1 (C17) | ok (nit a7) |

**Reading (R1) over Q**

| id | claim | status | place | check |
|---|---|---|---|---|
| S8 | EPPA of A⁻, (H1), (LS), twin rules for all (S, z), and EA of G_Y for all \|Y\| ≥ k give BLin_F(Q) = Cog_F(Q) for all S-orbits Q and W = Ŵ for every d, char F = 0. | PROVED | a Thm. 4.1 (C7) | ok |
| S9 | **Main corollary.** EPPA of A⁻, (H1), (LS) and EA of G_X for every finite X ≠ ∅ give W = Ŵ for every d, char F = 0. | PROVED | a Cor. 4.2 (C8) | ok |
| S10 | Steps of `thm:ramsey-main` in (R1) over Q: Steps 1 and 3 hold; Step 2 holds if twin rules exist (EA of G_(S∪{z}), A⁻ binary, or free twins); whether Step 2 needs twin rules is not decided; Step 4 holds under S6; otherwise Steps 2 and 4 are OPEN. | PROVED / OPEN | a 4.2 (C9) | ok+R (a2) |
| S11 | Aut(T_Γ^< / X) is EA for every finite X ≠ ∅ and every finite abelian Γ. | PROVED | a Prop. 5.1 (C10) | ok |
| S12 | **T_Γ^<:** W = Ŵ for every d and every W if and only if char F ∤ \|Γ\|. So A_3 and every T_p^< satisfy W = Ŵ over Q for every d (the case T_p^< of [13b] C12). | PROVED; COMPUTED | a Thm. 5.3 (C11, C12, C21); a-check 3.3, 3.5 (Z/2×Z/2, Z/5, Z/6); c E8, E10 | ok; C12 ok+R (a3) |
| S13 | Amenability descends from G_(X∪{q}) to G_X (EPPA, (H1)); Aut(T_Γ^<) is amenable and not EA; every structure of S9 has an amenable automorphism group (which can be EA). | PROVED | a Prop. 6.1, Cor. 6.2 (C13) | ok+R (a4) |
| S14 | A_1: (AV_F)(∅, A_1) fails over every field; Aut(A_1/X) is EA for every finite X ≠ ∅; A_1 has (H1), (LS) and W ≠ Ŵ at d = 2. So EPPA (or (AV)) cannot be dropped from S9. | PROVED | a Rmk. 3.3 (2) (C22); a-check 4 | ok; re-derived (1.3) |
| S15 | In char 0, every invariant cocycle of the generic ordering of an EPPA structure is an invariant coboundary; the cocycle mechanism of [13b] gives no counterexample over Q. | PROVED | 13b Thm. 5.1 | ok+R (13b-check, Repair 2) |

**C40 and the passage from (R1) to (R2)**

| id | claim | status | place | check |
|---|---|---|---|---|
| S16 | **C40 over Q.** For every A⁻ with (H1), every field of characteristic 0 and every Aut(A⁻)-invariant W: Ŵ^< = Ŵ^r. | PROVED; COMPUTED | a Thm. 7.3 (C18); a-check 3.4; rerun 1.4 | ok; re-derived (1.4) |
| S17 | In char 0, W' = Ŵ'^< for all Aut(A^<)-invariant W' implies W = Ŵ^r for all Aut(A⁻)-invariant W. This applies to Ramsey generic orderings with (LS) and to EPPA structures whose generic ordering satisfies S9. | PROVED | a Cor. 7.4 (C19) | ok |
| S18 | C40 fails in characteristic 2: the random graph, d = 3. | PROVED; COMPUTED | a Prop. 7.5 (C20) | ok+R (a5) |

**Reading (R2) over Q**

| id | claim | status | place | check |
|---|---|---|---|---|
| S19 | [13a], Sections 5.4 to 5.6 (Props. 5.8, 5.10, Thm. 5.11, Cor. 5.12) are correct in char 0; five presentation gaps G1 to G5, none mathematical. | PROVED | b 1 (B1 to B11) | ok; B11 ok+R (b1) |
| S20 | **Main theorem (R2).** EPPA, (H1), (LS) and twin rules over all S with \|S\| ≤ d − 2 give W = Ŵ^r and W' = Ŵ'^inj for every W, char F = 0. | PROVED | b Thm. 4.1 (1) (B26) | ok |
| S21 | For d ≤ 1, (H1) and (LS) suffice, over every field. | PROVED | b Thm. 4.1 (2) (B27) | ok |
| S22 | Examples of S20: pure set, random graph, free amalgamation and Forb_h classes, generic two-graph, T_Γ, binary EPPA structures with (H1) and (LS). | PROVED from CITED EPPA results | b 4.2 (B28) | ok+R (b3) |
| S23 | Twin rules are the invariant one-point twin extensions; a failure is witnessed by one finite set, and under EPPA by a finite group without an invariant twin structure; (H1) and (LS) exclude proper open subgroups of finite index in G_X. | PROVED | b L. 2.1, Props. 2.2, 2.3, L. 2.4 (B12 to B15) | ok |
| S24 | Every class of [15b], Table 2.5, with (H1) and (LS) has twin rules (free twins or binary). | PROVED per class; EPPA CITED | b 2.2 (B16) | ok+R (b4) |
| S25 | A_Q has (H1), (LS), no twin rule over ∅, twin rules over every S ≠ ∅, and no EPPA. So (H1) and (LS) do not imply twin rules. | PROVED; COMPUTED | b Props. 2.6, 2.7 (B17 to B19) | ok |
| S26 | A_P has (H1), (LS), no twin rule over ∅, and twin rules over every S ≠ ∅. | PROVED; COMPUTED | b Prop. 2.8 (B20) | ok |
| S27 | A finite orbit on L(S, z) gives a twin rule (under (H1), (LS)); general invariant measures do not give Step 2 by the arguments of b 3.3. | PROVED | b Prop. 3.2, 3.3 (B23, B24) | ok; B24 ok+R (b2) |
| S28 | The lifting property (LP) suffices for Step 2; (LP_1) is strictly weaker than a twin rule; in A_Q no point z' ≠ z satisfies the conditions of b L. 3.1 for the pairs P_1, P_2, P_3, and (LP_2) fails at (∅, z). | PROVED; COMPUTED | b L. 3.1, 3.4, Ex. 3.1, Prop. 3.5 (B29 to B32) | ok; B30 ok+R (b5), B32 (b6) |
| S29 | **New.** A_Q and A_P satisfy W = Ŵ^r for every d, every field of characteristic 0 and every W, although they have no twin rule over ∅. | PROVED | Section 3 | not checked |
| S30 | The coarse closure fails over Q: the random graph at d = 3 and d = 4, T_3 at d = 3. | PROVED; COMPUTED | 13a Prop. 5.1, 13b Props. 6.5, 6.6 (checked); c E16 | ok |
| S31 | Ŵ^c = Ŵ^r if Aut(A\|a) induces Sym(a) on every d-set a. | PROVED | c L. 3.0 (E14) | ok |

**Computations of [15c]**

| id | claim | status | place | check |
|---|---|---|---|---|
| S32 | Method: versions, the two sides, T_3^< and T_3 as reducts of the generic ordered oriented graph, `cor:ramsey-main` for the structures B, twin duo orbits, cog tests. | PROVED; CITED (09-check-judgement 0.2) | c L. 1.1 to 1.6 (E1 to E6) | ok (nits c5, c6) |
| S33 | (R1) over Q: no failure for A_3 and T_3^< at d = 1, 2, 3 (for example 6259194 instances for T_3^< at d = 2). | COMPUTED | c 2.2, 2.3 (E7, E8, E10, E13) | ok+R (c1) |
| S34 | Controls: A_3 over F_2 and T_3^< over F_3 fail, always separated at c = ∅; for all cog tests for pairs with S of 5 or 6 points the obstruction is exactly φ_T of [13b], Thm. 2.5. | COMPUTED; PROVED for two printed instances | c E9, E11, E12; c-check 3.2 | ok; E12 ok+R (c2 to c4) |
| S35 | (R2) over Q with refined coefficients: no failure in 776716 instances (pure set, T, T_3, random graph). | COMPUTED | c E15 | ok |

**OPEN** (details in Section 4): (R1) over Q without EA stabilisers (a C16; [13b] C12 in general; c E18); twin rules from EPPA, (H1), (LS) ([13a] C36; b B22), EPPA of Age(A_P) (b B21), Step 2 without twin rules (b B25); (MFC) from amenability alone (a C14; [13a] C23), amenability in general (a C15); C40 in odd characteristic (a C23); BLin = Cog for triples of A_3 over F_2 and of T_3^< over F_3 (c E13).

---

## 1. Disagreements and own verification

### 1.1 Disputed points

No check refutes a main result. Each dispute below is between an author and a check, and in each case I side with the check.

| point | author | check | my verdict and evidence |
|---|---|---|---|
| a C9 | Step 2 holds "if and only if" twin rules exist | only "if" is proved | Check. BLin_F(Q) = Cog_F(Q) could hold without twin rules; Section 3 shows that the conclusion of (R2) can hold without them. |
| a Cor. 6.2 | "The same holds for every structure of Cor. 4.2" (amenable, not EA) | false for "not EA" | Check. The random ordered graph satisfies S9 (EPPA of the random graph; (H1), (LS): 09-check-judgement 0.2, item 3), and its automorphism group is EA. |
| a Prop. 7.5, proof | three orbits O; "by homogeneity of R" | one orbit; reason [13d] Rmk. 5.2 | Check. The increasing triples whose only edge joins the first and the last point form one H-orbit. Ŵ^< is only H-invariant, so the order of S needs an argument. Rerun: `check15a_checks member 2` gives "u in W^r: 720, u in W^<: 0" for all 720 orders of S. |
| b Ex. 3.1 | no point z' satisfies the conditions | false for z' = z | Check. Rerun `check15b_independent`: "2d. ... with z' = z: Some(174.0)" (satisfiable), "2b. ... with new z': None". Prop. 3.5 is not affected, since there z' ∉ D_0. |
| b Rmk. 2.9, open question 3 | W = Ŵ^r for A_P is open for d ≥ 2 | contradicts b 3.4 for d = 2 (repair b7) | Check; and now superseded: Section 3 proves W = Ŵ^r for A_P for every d in char 0. |
| c Rmk. 2.3, c 2.1 | every failure is the obstruction φ_T | proved for two instances; φ_T is not defined at d = 3 | Check. The check computes W ∩ V_S = Ŵ^A ∩ V_S ∩ ker φ_T for all cog tests for pairs with 5 or 6 points (3.25 million instances); the general sentence is restricted (c2, c3). |
| c, option `cogside` | tables omit `cogside=both` | default is `cogside=above` | Check. Rerun: `run a3 0 3 0 6 coef=cog` gives "generator sets 16 ... instances 16384", and with `cogside=both` "generator sets 32 ... instances 32768"; all exact in both runs. |
| [13], Section 5, items 1 and 5 | (R1) in char 0 and C40 open | — | Outdated: C40 is PROVED in char 0 (S16) and FALSE in char 2 (S18); (R1) in char 0 is PROVED under S9 and OPEN in general. |

No computation is disputed otherwise: the three checks reran every command of the reports with identical output, and the independent programs agree with the authors. My reruns used the binaries built from the current sources, with `RAYON_NUM_THREADS=2`, in `experiments/local-coefficients`; the logs are in `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/15judge/`.

### 1.2 The descent (S5)

I re-derived [15a], Theorem 3.1, and Lemma 2.7 (1) step by step. The proof shows that an invariant functional ψ is a "cone over q" and then averages the apex. The points that carry the argument are these.
1. (MFC) for G_(X∪{q}) gives ψ = 0 on the vectors that avoid q and have sum 0 on each (X ∪ {q})-orbit. So ψ(v) = Σ_a v(a) Θ(tp(x̄, q, a)) for every v with q ∉ atoms(v), and the same formula holds for every apex q' ∈ P = G_X q.
2. The A-type of a point over X is its A⁻-type over X together with its cut of X. Since the order is independent and generic, a point q'_i with the A⁻-type of q_i over X ∪ atoms(v) exists in the cut of q, below every atom in this cut, and it lies in P.
3. With q'_i in this position, the order pattern of (x̄, q'_i, a) depends only on the X-orbit of a. So only the A⁻-type of (x̄, q_i, a) varies, and the type-average property (∗), applied through the linear extension of Θ, makes the averaged coefficient constant on each orbit. Then ψ(v) = Σ_k β_k Σ_(a ∈ Q_k) v(a) = 0.
4. In Lemma 2.7 (1), the family is one finite orbit O of the group H of S2, chosen outside the H-orbits of the atoms; (H1) makes this choice possible. The only division is by |O|, and this is where char F = 0 enters.

No compact subgroup of G is used; this is why the argument avoids [13a], Lemma 1.3.

### 1.3 A_1 (S14)

I re-derived the proposition of the check of [15a], Section 4. Name a point q. Then x <_q y :⟺ C(q, x, y) is a linear order on A ∖ {q}, and C on A ∖ {q} is the circular order of <_q. So G_({q}) ≅ Aut(A ∖ {q}; <, <_q, U) with U = {x < q}, a homogeneous structure whose age is the class of all finite sets with two linear orders and an initial segment of the first. This class is a Ramsey class: the generic permutation has a Ramsey age ([BF13], Theorem 1.2), naming a point keeps EA ([BPT13], Lemma 13) and gives two initial segments ([KPT], Theorem 4.8), and the second segment can be forgotten by the argument of [15a], Proposition 5.1 (5). By [KPT], Theorem 4.8, G_({q}) is EA, and so is G_X for X ∋ q. With [09], Proposition 4.1 ((LS) for A_1, judged correct) and `rmk:conj-false` (W ≠ Ŵ at d = 2 over every field), A_1 satisfies every hypothesis of S9 except EPPA, and fails the conclusion. This agrees with S5: (MFC) holds for G_({q}) and fails for G (`eg:fixed-classes-fails`), so (AV) must fail, as [15a], Remark 3.3 (2), computes.

### 1.4 C40 over Q (S16)

I re-derived [15a], Lemma 7.2 and Theorem 7.3. The local coefficient λ(v) at b depends on the positions of the atoms of v; its Hoeffding components F^v_T (T ⊆ atoms(v) ∖ b) depend on v only through the refined coefficient of v at b ⌢ T̄ (Lemma 7.2 (2)), and each component of an element of W lies in E^<_Q, because it is a rational combination of local coefficients of elements g_L(w) ∈ W (Lemma 7.2 (1)). For v ∈ Ŵ^r, choose w_T ∈ W with the same refined coefficient at b ⌢ T̄; then λ(v) = Σ_T F^(w_T)_T ∈ E^<_Q. The rational probabilities of the orders are the only denominators. Rerun: `check15a_checks closures graph matching q 3 6` gives "instances 32768 | refined side not zero 20020 | dim W^r != dim W^<: 0", as in the check.

---

## 2. Repairs required by the checks (applied in this file)

The statements of Section 0.2 use the repaired forms. The full replacement texts are in the check files; here is their content.

**[15a] (check, Section 2).**
- a1 (C4, C6): add (H1) to the claims of rows C4 and C6 ("EPPA of A⁻ and (H1) give them in characteristic 0").
- a2 (C9): "Step 2 holds if twin rules exist ...; whether Step 2 needs twin rules is not decided".
- a3 (C12): it is the case T_p^< of [13b] C12; [13b] C12 itself stays OPEN.
- a4 (C13): in Cor. 6.2 replace "The same holds for every structure of Corollary 4.2" by "Every structure of Corollary 4.2 has an amenable automorphism group (this group can be EA, for example for the random ordered graph)". In Section 6.1 add the existence of a generic e_0 by the theorem of Baire (open dense conditions on f ∈ Γ^A, by [13b], Lemma 3.2 (3), and (H1)).
- a5 (C20): in the proof of Prop. 7.5, h is the coordinate at the single orbit O of increasing triples (x, y, z) whose only edge is {x, z}; the order of S does not matter because u lies in the space Z_K of [13d], Remark 5.2, on which f does not depend on the order.
- a6 (optional): replace the last sentence of Remark 3.3 (2) and open question 5 by the result of S14.
- a7 (nit): after Lemma 7.1, "when A^< is Ramsey (then EPPA of A⁻ is not needed), or when A⁻ and A^< satisfy the hypotheses of Corollary 3.2".

**[15b] (check, Section 1).**
- b1 (B11): the re-check covers [13a], Sections 5.4 to 5.6 only.
- b2 (B24): the averaged proof needs ν to be supported on functions with (t4) for the switch automorphisms and the elements g of part (c); whether these are twin rules is not known. The set 𝒦 is not a group, because a finitely supported probability measure that is not a point mass has no convolution inverse.
- b3 (B28): a class Forb_h(F) with amalgamation is closed under free amalgams (an amalgam D gives a homomorphism from the free amalgam C to D), so [13a], Lemma 4.6, applies.
- b4 (B16): EPPA for equivalence relations on points: witnesses with N ≥ b classes of size b; [BHK], Section 5.2, concerns r-subsets with r ≥ 2.
- b5 (B30): Example 3.1 is about points z' ≠ z; such a point is not in {x, y, w}, so each X_pq has four points.
- b6 (B32, optional): "(LP_1) is strictly weaker than a twin rule".
- b7 (B33): Theorem 4.1 (3) applies to A_P at d = 2 if Age(A_P) has EPPA. (Superseded by Section 3: in char 0 the conclusion holds for A_P at every d without EPPA.)

**[15c] (check, Section 5).**
- c1: every `coef=cog` command of the tables needs `cogside=both`.
- c2, c3 (E12): the failures are the obstruction φ_T for the two hand-checked instances and, by the computation of the check, for all cog tests for pairs with S of 5 or 6 points (A_3, T_3^<); for the generic families this is not checked, and at d = 3 the functional φ_T is not defined.
- c4 (optional, E12 row): add the computation of the check, Section 3.2.
- c5, c6, c7 (nits): after Lemma 1.6, "exact cog tests on all finite S would decide the conclusion for all W at once"; add "if A has no algebraicity" to row E6; the absence of key 99 holds by construction.

**[13] (this synthesis supersedes).** Section 5, item 5 (C40): PROVED in char 0 (S16), FALSE in char 2 (S18), OPEN in odd characteristic. Section 5, item 1: (R1) in char 0 is PROVED under S9 and OPEN in general.

---

## 3. New: twin rules are not necessary for (R2) over Q

The reports leave open whether the conclusion of (R2) needs twin rules ([15b], B25, open question 3). The answer is no. The idea: for A_Q and A_P the generic ordering is a relabelled generic ordering of a free amalgamation class, so `cor:ramsey-main` applies to it, and C40 over Q (S16) transfers the conclusion to the unordered structure.

**Lemma 3.1.** Let K be K_Q (put k = 4) or K_P (put k = 5) of [15b]. There are a finite relational language L, a class F of finite L-structures with free amalgamation in the sense of Setting 2.4a of [09], and, for every finite linear order (B, <), a bijection β_(B,<) from the members of K on B onto the members of F on B, such that β commutes with restriction to subsets and with order isomorphisms.

*Proof.* Let U = {u_1 < ... < u_k} be a k-set of B. The slots (e, f) of [15b] with e ∪ f = U correspond to the 2-sets e of positions in {1, ..., k}. For K_Q the value of a slot is an orientation of f; record 1 if it is increasing and 0 otherwise. For K_P the value is a point of f; record its position 1, 2 or 3 in f. So U receives a word c(U) in a finite set Σ ({0, 1}^6 for K_Q, {1, 2, 3}^10 for K_P). Every slot lies in exactly one k-set, and [15b] states that all choices are independent. So a member of K on B is the same as an arbitrary function c from the k-subsets of B to Σ. Fix w_0 ∈ Σ. Let L = {H_w : w ∈ Σ ∖ {w_0}}, all of arity k. Let F be the class of finite L-structures in which every H_w consists of injective tuples, is closed under permutations of the entries, and every k-set carries at most one H_w. Put β(M) = the L-structure in which H_w holds on the enumerations of U if and only if c(U) = w. This is a bijection, and it commutes with restrictions and with order isomorphisms, because c(U) is defined from positions. F is closed under substructures. F has free amalgamation: in a free amalgam of B_1 and B_2 over B_0, a k-set U carries only tuples of B_1 (if U ⊆ B_1) or of B_2 (if U ⊆ B_2); if U ⊆ B_1 ∩ B_2 = B_0, both parts induce the same structure on U. So U carries at most one H_w. ∎

**Lemma 3.2.** Let A⁻ be A_Q or A_P, and let A^< be A⁻ with an independent generic linear order. Then A^< satisfies the hypotheses of `cor:ramsey-main`, so W' = Ŵ'^< for every d, every field F and every Aut(A^<)-invariant W' ⊆ Lin_F binom(A, d).

*Proof.* A^< exists, since K has strong amalgamation ([15b], Props. 2.6, 2.8). Its age is the class K^< of all orderings of members of K. By Lemma 3.1, β turns K^< into F^<, the class of all orderings of members of F, and it preserves embeddings. Apply β on each finite subset of A^<: this defines an L-structure A' on A such that (A', <) has age F^<. Each H_w is quantifier-free definable from (Q or P, <), and conversely, so (A', <) and A^< have the same automorphism group and the same order, and (A', <) is homogeneous. So (A', <) is a structure of Setting 2.4a of [09], and `cor:ramsey-main` applies to it (`proof/09-check-judgement.md`, Section 0.2, item 4: [EHN], Theorem 1.2, for the Ramsey property and [09], Theorem 2.4 with its repair for (H1) and (LS); checked). The hypotheses and the conclusion of `cor:ramsey-main` depend only on the automorphism group and the order, so they hold for A^<. ∎

**Proposition 3.3. PROVED.** Let A⁻ be A_Q or A_P, and let char F = 0. Then W = Ŵ^r for every d and every Aut(A⁻)-invariant W ⊆ Lin_F binom(A⁻, d).

*Proof.* A⁻ has (H1) ([15b], Props. 2.6, 2.8; checked). By Lemma 3.2 the hypothesis of [15a], Corollary 7.4, holds, and [15a], Theorem 7.3 (checked), gives W = Ŵ^< = Ŵ^r. ∎

**Consequences.**
1. A_Q and A_P have no twin rule over ∅, and A_Q fails (LP_2) at (∅, z) (S25, S26, S28). So the hypotheses of [15b], Theorem 4.1, are sufficient but not necessary for the conclusion; the obstruction of [15b], Sections 2 and 3, is an obstruction to the proof method of Step 2, not to the conclusion.
2. If Age(A_P) has EPPA, then A_P refutes [13a] C36 but not the conclusion of (R2). So C36 matters for the proof structure, and not for the answer to Q1.
3. The proposition does not use EPPA. Over Q, the conclusion of (R2) for A⁻ follows from the conclusion of (R1) for its generic ordering (S17).
4. Proposition 3.3 is consistent with S28: (LP_2) concerns orbits of injective tuples and one choice of z', and Proposition 3.3 concerns d-sets.

---

## 4. What remains OPEN

1. **(R1) over Q in general** (a C16; [13b] C12; c E18): EPPA of A⁻, (H1) and (LS) without EA of any stabiliser G_Y. In every example of [15a], Section 4.3, some G_Y with |Y| ≤ 1 is EA. A counterexample would need to avoid the cocycle mechanism (S15) and every finite base for the descent (S5).
2. **(R2) over Q in general.** It follows from (R1) for the generic ordering (S17) or from twin rules (S20). Whether EPPA, (H1) and (LS) imply twin rules ([13a] C36) is OPEN; the test case is EPPA of Age(A_P) (b B21). Whether Step 2 holds without twin rules (b B25) is OPEN.
3. **Amenability**: whether amenability of G alone gives (MFC) in char 0 (a C14; [13a] C23); whether G is amenable for every structure of (R1) (a C15); whether the switching-class flow is the universal minimal flow of Aut(T_Γ^<), and unique ergodicity.
4. **C40 in odd characteristic** (a C23); (R2) in characteristic p with d < p ([13], Section 5, item 3).
5. BLin_F(Q) = Cog_F(Q) for the orbits of triples of A_3 over F_2 and of T_3^< over F_3 (c E13).

## 5. Next steps

1. **Referee check of Section 3** (Lemmas 3.1, 3.2, Proposition 3.3), and a computational test of Proposition 3.3 for A_Q at d = 2, 3 with the method of [15c] (versions through the ordered free amalgamation class of Lemma 3.1).
2. **(R1) in general.** Look for an EPPA structure with (H1) whose generic ordering has (LS) but no stabiliser G_Y with Y finite is EA; candidates come from [HKN-E], Section 12, and the switching reducts of hypergraphs ([BHK], Section 5.3). If none exists among the known classes, try to prove a descent from "G_Y has (MFC) for large Y" without EA.
3. **Generalise Section 3.** Find the general form of Lemma 3.1: a strong amalgamation class whose generic ordering is interdefinable with the generic ordering of a free amalgamation class. Every such A⁻ with (H1) satisfies (R2) over Q.
4. **For the note**, if the authors wish: a remark after `rmk:chap-ramsey` that, over Q, (i) Step 4 survives by averaging (without order) or by the descent S5 (with a generic order), (ii) Step 2 needs twin rules, which EA supplies, (iii) A_3 and every T_Γ^< satisfy W = Ŵ over Q (S12), (iv) Ŵ^< = Ŵ^r over Q (S16), and (v) both readings fail in every positive characteristic.
5. Referee check of [13], Proposition J1 ((R2) fails at d = p in characteristic p), which is still unchecked.
