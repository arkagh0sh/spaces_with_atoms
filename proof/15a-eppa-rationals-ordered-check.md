# 15a-check. Referee report on `proof/15a-eppa-rationals-ordered.md`

Status of this file: run 1, complete. I did not edit the author's file.

**Method.** I read the note's `lem:fixed-classes`, `defn:twin-rule`, `lem:twin-rule-exists`, `lem:generic-slice-replacement`, `lem:support`, `thm:ramsey-main`, `prop:reconstruction`, `thm:criterion`, `defn:local-coefficients`, `lem:local-closure`, `rmk:conj-false`, `eg:fixed-classes-fails` and `eg:least-supports`. I checked every proof of the author's file [A] step by step, I checked each citation in the downloaded text or the cited report, I reran every command of [A], Section 8, and I wrote two independent programs, `examples/check15a_checks.rs` and `examples/check15a_gaingroup.rs` (Section 3). Notation as in [A]. [13a], [13b], [13d], [09] as in [A].

**Summary.** No claim of [A] is wrong. The two main results, the descent (Theorem 3.1) and C40 over Q (Theorem 7.3), are correct; I checked them line by line, and my independent program reproduces the C40 computation of [A] exactly and extends it to two-graphs, 3-hypergraphs and d = 4. Five claims need a repair of their wording (C4, C6, C9, C12, C20) and one sentence of Corollary 6.2 is false as written (C13). I also answer the author's open question 5: Aut(A_1/{q}) is extremely amenable, so A_1 shows that EPPA cannot be dropped from Corollary 4.2 (Section 4).

---

## 0. Verdicts

| id | verdict | reason |
|---|---|---|
| C1 | correct | Lemma 2.1 checked. The converse uses that B is in Age(A) (independent order) and that the A-type over X is the A⁻-type plus the cut. |
| C2 | correct | Lemma 2.3 is [13a] Lemma 3.1 (i) ⇔ (iv) for several orbits; both directions checked. Lemma 2.4: Steps 1–3 of `lem:fixed-classes` do not use that Q is one orbit; Step 4 gives χ(v) = Σ_k χ((Σ_(Q_k) v) a_k) = 0. |
| C3 | correct | Lemma 2.5 is the proof of [13a] Lemma 2.2 (checked in [13a]-check) for A⁻. |
| C4 | correct after repair | Lemma 2.7 checked. (1) also needs (H1) (it is in the statement of the lemma, not in the table). (2): E_C is a torsor under Γ^C/Γ, the restriction E_C → E_a is equivariant and surjective, so its fibres have equal size; my program confirms |E_C| = \|Γ\|^(\|C\|−1) and the equal fibres by brute force, also for Z/2 × Z/2, Z/6, Z/5 (Section 3.2). Repair 1. |
| C5 | correct | Theorem 3.1 checked step by step (Section 1.1). |
| C6 | correct after repair | Corollary 3.2 is correct; it uses (H1) through Lemma 2.7 (1). The table omits (H1). Repair 1. |
| C7 | correct | Theorem 4.1 checked. In the note, `lem:generic-slice-replacement` uses extreme amenability only in its first sentence (to get τ from `lem:twin-rule-exists`); `lem:twin-rule-pairs` and `lem:twin-rule-cogs` do not use it (I searched lines 5134–5365 of `experiment.tex`). |
| C8 | correct | Corollary 4.2 = Theorem 4.1 with k = 1 and `lem:twin-rule-exists`. The remark after it ([KPT] Thm 4.8 for A with one point named) is correct, since A with x named is a homogeneous ordered structure with automorphism group G_x. |
| C9 | correct after repair | The positive parts are proved (Remark 4.3 and [13a] Lemma 4.2 checked). "Step 2 holds if and only if twin rules exist" is not proved: the converse is not shown anywhere, and the conclusion of Step 2 follows from BLin_F(Q) = Cog_F(Q), which could hold without twin rules. Repair 2. |
| C10 | correct | Proposition 5.1 checked (Section 1.3). [EHN] Thm 1.2 (`ehn.txt` line 156) is the Nešetřil–Rödl theorem for free amalgamation classes; Γ-gain graphs are one (the forbidden structures have at most 2 points). [BPT13] Lemma 13 (`bpt.txt` line 381) and [KPT] Thm 4.8 (`kpt.txt` line 1109) say what is used. |
| C11 | correct | Theorem 5.3 checked. My independent test for the non-cyclic group Z/2 × Z/2 and for Z/6, Z/5 agrees: equality on every tested window when char F does not divide \|Γ\|, and failure on most windows otherwise (Section 3.3). |
| C12 | correct after repair | Proved (Theorem 5.3). But it is the T_p^< case of [13b] C12, not [13b] C12, which is the statement for all structures of reading R1 and stays OPEN (C16). Repair 3. |
| C13 | correct after repair | Proposition 6.1 and the first two sentences of Corollary 6.2 are correct (Section 1.4). The sentence "The same holds for every structure of Corollary 4.2" is false if "the same" includes "not EA": the random ordered graph satisfies Corollary 4.2 and its automorphism group is EA. The second proof (flow 𝒳) needs one more sentence for the existence of a generic e_0. Repair 4. |
| C14 | correct (OPEN) | Nothing in [A] or here decides it. |
| C15 | correct (OPEN) | As C14. |
| C16 | correct (OPEN) | As C14. Section 4 below shows that EPPA (or (AV)) is needed in Corollary 4.2. |
| C17 | correct | Lemma 7.1 checked. The step "By (MFC_F) for H_X" is Step 1 of Theorem 3.1 (ψ vanishes on the vectors with sum 0 on each H_X-orbit Q_(k,π), so it factors through the sums). Every pattern π occurs in Q̃_k, by genericity of the order. |
| C18 | correct | Theorem 7.3 and Lemma 7.2 checked (Section 1.5). COMPUTED: the author's runs reproduce, and my independent program gives the same numbers (32768 graphs: 0 differences over Q, F_3 and F_1000003; 72 over F_2) and finds no difference over Q or F_3 in 199 320 further instances each (random generators; graphs d = 3, 4; two-graphs d = 2, 3, 4; 3-hypergraphs d = 4). |
| C19 | correct | Corollary 7.4 = hypothesis + Theorem 7.3; (H1) of A^< follows from Lemma 2.1. The examples rest on [09] Theorem 2.4 (judged) and on Corollary 4.2 with Proposition 5.1. Consistent with [15b] B28. |
| C20 | correct after repair | Proposition 7.5 is correct, and my program confirms u ∈ Ŵ^r ∖ Ŵ^< over F_2 for all 720 orders of the six points. Two sentences of the proof are wrong as written: there is one orbit O, not three; and "by homogeneity of R this choice of copy does not matter" is not a reason (Ŵ^< is not known to be G⁻-invariant); the correct reason is [13d] Remark 5.2, which I checked. Repair 5. |
| C21 | correct | COMPUTED: every command of [A] Sections 8.1 and 8.2 reruns with the stated output (Section 3.1). |
| C22 | correct | Remark 3.3 (2) checked by hand (the six arc sets and the linear system); the author's program and my program agree, also for k = 7. The phrase "this is where the descent must fail" is justified only with (MFC) for G_({q}); Section 4 supplies it. |
| C23 | correct (OPEN) | As C14. Open question 5 of [A], Section 9, is answered in Section 4. |

No claim is wrong. No computation disagrees with [A].

---

## 1. Notes on the proofs

### 1.1 Theorem 3.1 (descent)

I checked each step.
- Step 1. V_q is a G_(X∪{q})-invariant subspace. The tuples of Q_k that avoid q lie in finitely many (X∪{q})-orbits Θ_(k,t), and V_q ∩ ker Σ_q is a G_(X∪{q})-invariant subspace of sum-zero vectors on these orbits. Lemma 2.3 for X ∪ {q} gives ψ = 0 there, so ψ = ξ ∘ Σ_q on V_q. The A-type of (x̄, q, a) determines (k, t), so Θ is well defined.
- Step 2. tp(x̄, q, g⁻¹(b)) = tp(x̄, g(q), b) for g ∈ G_X. Correct.
- Step 3. B_i is in Age(A), since the age is the class of all orderings of members of Age(A⁻), and B_i|(X ∪ C) = A|(X ∪ C). The A-type of q'_i over X is its A⁻-type over X together with its cut, so q'_i ∈ P by homogeneity.
- Step 4. The A⁻-type of (x̄, q'_i, a) is tp⁻(x̄, q_i, a), because the A⁻-reduct of B_i is a copy of A⁻|(X ∪ C ∪ {q_i}). The order pattern is constant on Q_k. Correct.
- Step 5. Applying the linear extension of Θ_k to (∗) gives β_k(a) = β_k(a'). Correct.

The characteristic enters only through the weights, as Remark 3.3 (1) says.

### 1.2 Lemma 2.7 and Corollary 3.2

Lemma 2.7 (1): the maps id_X ∪ (a ↦ a') are partial isomorphisms of A⁻ that fix X; O avoids C because q_0 is outside the H-orbits of the points of C; f_(a,a') permutes O and preserves A⁻-types, which gives (∗). The choice of q_0 needs P infinite, that is, (H1). Lemma 2.7 (2): checked in the table (C4).

### 1.3 Proposition 5.1 and Theorem 5.3

Proposition 5.1. (2) The cocycle equation on (z, x, y, w) gives c = δe_z on A ∖ {z}. (3) An isomorphism between finite substructures of (A'; e_z, <, U) extends by z ↦ z to an isomorphism of finite substructures of T_Γ^<, so A' is homogeneous; the gain graph with e(z, ·) = 0 realises one-point extensions. (4) The age of B'' is all finite ordered gain graphs with a down-closed U and a partition (N_g): add w with e(w, x) = g on N_g and put w between U and its complement. (5) The forgetting argument is correct: a copy of B_0 inside N_0 is a copy of the expanded B_0. Nothing in the proof depends on Γ being cyclic.

Theorem 5.3 (1): Steps 2 and 3 as in Theorem 4.1; Step 4 for S ≠ ∅ by Lemma 2.4; for S = ∅ by Theorem 3.1 with Lemma 5.2. (2): T = ρ ∘ c is an invariant cocycle with values 0 and 1, and invariant coboundaries are constant, so [13b] Theorem 2.5 (checked in [13b]-check, C6) applies.

### 1.4 Proposition 6.1 and Corollary 6.2

Proposition 6.1. Step 2 uses that g ↦ f ∘ g is norm-continuous for a continuous action on a compact space (standard). In Step 3: D_j ⊆ X ∪ C and g_j⁻¹(D_j) ⊆ X ∪ C; tp⁻(g_j u'/D_j) = tp⁻(f'_j u/D_j) because f'_j extends g_j on X ∪ g_j⁻¹(D_j); both g_j u' and (f'_j u)' lie in the cut of P below every point of D_j ∖ X in this cut, so they have the same A-type over D_j, and Step 2 applies. Since u ↦ f'_j u permutes O, the two averages agree up to ε. Step 4 (compactness) is correct.

Second proof (flow 𝒳). Correct, with one gap: the existence of e_0 ∈ 𝒳 with (A; e_0, <) isomorphic to the ordered random Γ-gain graph is not shown. It holds: for finite D ⊆ A and a one-point extension τ of (D, e|D, <), every point y outside a finite set F that realises the ordered two-graph δτ over D satisfies e(y, d) − τ(d) = const for d ∈ D ([13b] Lemma 3.2 (3)); so the set of f ∈ Γ^A for which e_0' + δf realises τ is open and dense, and by the theorem of Baire a generic f exists. Repair 4 adds this sentence.

### 1.5 Lemma 7.2 and Theorem 7.3 (C40 over Q)

- (2) of [A]: for a d-set a ⊇ b in the support of u ⊆ b ∪ Y, the tuple g_L(a) carries the A⁻-structure of a and the order L. So λ(g_L u) = Σ u(a) e_(π(a, L)), and this value does not depend on the choice of g_L.
- The probabilities P(L) are volumes of polytopes with rational vertices, so they are rational; this needs char F = 0 (or at least that their denominators are invertible).
- (3) is Möbius inversion with integer coefficients.
- Lemma 7.2 (2). f_a depends only on r_(a∖b). For t ∈ T ∖ a, the terms S and S ∪ {t} cancel. For T ⊆ a ∖ b and (a', b⌢T̄) in the same G⁻-orbit Ψ, an element g ∈ G⁻ that fixes b ∪ T pointwise and maps a to a' gives π(a', L') = π(a, g*L'), and given r_S (S ⊆ T) the law of g*L_r on a equals the law of L_r on a. So (f_a)_T depends only on Ψ. Independence from Y holds since f_a does not depend on other coordinates.
- Theorem 7.3. E^r of the G⁻-orbit of b⌢T̄ equals {w|^r(b⌢T̄) : w ∈ W} by G⁻-invariance, so w_T exists; F^v_T = F^(w_T)_T at the same tuple; Lemma 7.2 (1) puts it in E^<_Q. Only |T| ≤ d − m contributes. Correct.

I tested Theorem 7.3 independently (Section 3.4); no counterexample over Q.

### 1.6 Smaller points (no change of verdict)

- Lemma 7.1, last paragraph: "for example when A^< is Ramsey or satisfies Corollary 3.2, without EPPA of A⁻". Corollary 3.2 assumes EPPA of A⁻, so "without EPPA" applies to the Ramsey case only. Suggested text: "for example when A^< is Ramsey (then EPPA of A⁻ is not needed), or when A⁻ and A^< satisfy the hypotheses of Corollary 3.2."
- Section 8.2, C21: for Γ = Z/2 only F_2 and Q were run in this file; F_3 and F_5 for A_3 are in [02], Section 10. The table entry "(F_2, F_3, F_5, Q tested)" is correct for Z/3 and Z/4 only.
- Remark 3.3 (4) says that [13b] Theorem 5.1 shows that φ_T "vanishes over Q". It shows that T is an invariant coboundary δe. Then, on D, φ_T(v) = Σ v(x, y) e(x, y), since the terms with e(q, ·) cancel (r_z(v) = c_z(v)); so φ_T is a combination of orbit sums and is seen by the local coefficient at the empty tuple. The remark is informal and makes no separate claim.

---

## 2. Repairs (exact new text)

### Repair 1 (C4, C6: the hypothesis (H1))

Row C4 of [A], Section 0, column "claim": replace "Type averages (AV_F): EPPA of A⁻ gives them in characteristic 0; for T_Γ they exist whenever char F ∤ \|Γ\|." by
"Type averages (AV_F): EPPA of A⁻ and (H1) give them in characteristic 0; for T_Γ they exist whenever char F ∤ \|Γ\|."

Row C6, column "claim": replace "In characteristic 0 with EPPA: if G_Y has (MFC) ..." by
"In characteristic 0 with EPPA and (H1): if G_Y has (MFC) ..." (the rest unchanged).

### Repair 2 (C9: Step 2)

Row C9, column "claim": replace "Step 2 holds if and only if twin rules exist (they exist if G_(S∪{z}) is EA, if A⁻ is binary, or if A⁻ has free twins);" by
"Step 2 holds if twin rules exist (they exist if G_(S∪{z}) is EA, if A⁻ is binary, or if A⁻ has free twins); whether Step 2 needs twin rules is not decided;"

### Repair 3 (C12)

Row C12, column "claim": replace "(13b C12) W = Ŵ over Q for T_p^< and every d." by
"The case T_p^< of [13b] C12: W = Ŵ over Q for T_p^< and every d. ([13b] C12 itself, for every structure of reading R1, stays OPEN; see C16.)"

Theorem 5.3, last sentence of the paragraph after the statement: replace "Every T_p^< satisfies W = Ŵ over Q for every d ([13b] C12)." by
"Every T_p^< satisfies W = Ŵ over Q for every d (the case T_p^< of [13b] C12)."

### Repair 4 (C13: Corollary 6.2 and the flow 𝒳)

Corollary 6.2, last sentence of the statement: replace "The same holds for every structure of Corollary 4.2." by
"Every structure of Corollary 4.2 has an amenable automorphism group. (This group can be extremely amenable, for example for the random ordered graph.)"

Section 6.1, after "The stabiliser of a generic e_0 is K_0 = Aut(A; e_0, <), the automorphism group of the ordered random Γ-gain graph, which is EA by [EHN], Theorem 1.2, and [KPT], Theorem 4.8." insert:
"A generic e_0 exists. Fix e_0' ∈ 𝒳. Let D ⊆ A be finite and let τ be a one-point extension of the ordered gain graph (D, e|D, <). If y ∉ D realises the ordered two-graph δτ over D, then e(y, d) − τ(d) does not depend on d ∈ D, by [13b], Lemma 3.2 (3). So, for e = e_0' + δf, the condition "some y realises τ over D" holds on an open dense set of f ∈ Γ^A: on a basic open set that fixes f on a finite set F, choose such a y outside F (by (H1)) and choose f(y). By the theorem of Baire, some f satisfies all these countably many conditions, and then (A; e_0' + δf, <) has the extension property of the ordered random Γ-gain graph."

### Repair 5 (C20: Proposition 7.5)

Proof of Proposition 7.5: replace "Let h be the linear form on F^(I_3(Q_0)) that adds the coordinates of the three orbits O of 3-sets with one edge in which the isolated point lies between the two ends in the order." by
"Let h be the coordinate of F^(I_3(Q_0)) at the orbit O of the increasing triples (x, y, z) whose only edge is {x, z}, that is, the 3-sets with one edge in which the isolated point lies between the two ends."

Replace "(with S ordered 0 < 1 < ... < 5; by homogeneity of R this choice of copy does not matter for membership in Ŵ^<)" by
"(with S ordered 0 < 1 < ... < 5; the order does not matter: u lies in the space Z_K of [13d], Remark 5.2, since α_u(x, y) = α_u(y, x) for every non-edge {x, y} (Step 2 of [13d], Proposition 5.1), and on Z_K the value f(u) does not depend on the order (an exchange of two neighbours p, q in the order changes f by α_u(p, q) + α_u(q, p) = 0); so u ∉ Ŵ^< for every copy of S in A)".

### Repair 6 (optional; Remark 3.3 (2) and Section 9, item 5)

Remark 3.3 (2), replace the last sentence "(I did not check that Aut(A_1/{q}) is EA; I expect it by the argument of [13b], Proposition 3.8, with two linear orders.)" by the text of Section 4 below, and replace Section 9, item 5, by "5. (Answered: Aut(A_1/{q}) is EA; see Remark 3.3 (2). So EPPA, or (AV), cannot be dropped from Corollary 4.2.)"

---

## 3. Computations

All commands run in `experiments/local-coefficients` with `RAYON_NUM_THREADS=2` and a timeout, after `cargo build --release --example eppaq15a_twograph --example eppaq15a_gain --example eppaq15a_c40 --example check15a_checks --example check15a_gaingroup`. Outputs are in `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/check15a/`.

### 3.1 Reruns of [A], Section 8

Every line of [A], Sections 8.1, 8.2 and 8.3, reran with the same numbers (files `twograph.txt`, `gain_c40.txt`). Examples:

    eppaq15a_twograph cog two-graph q 7 4000   Q | 7 points: 4000 of 32768 | largest dimension 10 | exact 4000 | not exact 0
    eppaq15a_twograph cog3 q 8 3000            Q | outside: 464, largest dimension 5, exact 3000 ; in: 464, largest dimension 4, exact 3000
    eppaq15a_gain cog 3 2 3 6 2000             F_3 | 2000 of 59049 | largest dimension 6 | exact 1 | not exact 1999
    eppaq15a_gain cog 4 2 2 5                  F_2 | 4096 of 4096 | exact 512 | not exact 3584
    eppaq15a_gain arcs                         cyclic order 1 3 2 4: weights exist: false; k = 3, 4, 5, 6: 2, 2, 2, 2 orders with weights
    eppaq15a_c40 example 2                     F_2 | dim(Ŵ^r ∩ V_S) = 1 | dim(Ŵ^< ∩ V_S) = 0

    eppaq15a_c40 2 6                           F_2 | 32768 of 32768 | refined side not zero 14742 | different 72 | largest difference 1
    eppaq15a_c40 q 7 3000                      Q | 3000 of 2097152 | refined side not zero 2719 | different 0
    eppaq15a_c40 rand q 5 20 6 60              Q | instances 1200 (refined side not zero 1199) | different 0

All thirteen c40 lines of [A], Section 8.3, agree; my independent program reproduces them (Section 3.4).

I read the three programs. `eppaq15a_twograph.rs` differs from `gapanalysis_reducts.rs` only in the dispatch for Q (checked with `diff`). The `av` mode of `eppaq15a_gain.rs` compares the histograms of e'|a over the family e + δf (f(0) = 0), keyed by c|a, which is (∗). The `arcs` mode solves the system of Remark 3.3 (2) over Q.

### 3.2 Type averages and arcs (`check15a_checks av`, `arcs`)

My program finds E_C by brute force over all gain graphs on C (not through the parametrisation e_0 + δf), checks |E_C| = \|Γ\|^(\|C\|−1), checks that all fibres of E_C → E_a have the same size and that |E_a| = \|Γ\|^(m−1), and checks that the distribution of e|a depends only on c|a, for all injective tuples a of length at most 3.

    av 2 5 5     Γ = Z/2,       |E_C| = 16,  425 tuples: all checks pass
    av 4 5 5     Γ = Z/4,       |E_C| = 256 (of 1048576 gain graphs), 425 tuples: pass
    av 2x2 5 5   Γ = Z/2 × Z/2, |E_C| = 256, 425 tuples: pass
    av 6 4 5     Γ = Z/6,       |E_C| = 216, 200 tuples: pass
    av 2x3 4 3   Γ = Z/2 × Z/3, |E_C| = 216, 120 tuples: pass
    av 5 4 3     Γ = Z/5,       |E_C| = 125, 120 tuples: pass
    arcs         example: weights exist: false; k = 3..7: only the two cyclic orders 0 1 ... k−1 and its reverse admit weights

### 3.3 Theorem 5.3 for non-cyclic Γ (`check15a_gaingroup`)

Independent code for the group, the versions and the test structures (the crate's `local_data` and `local_side` compute the local sides). W is generated by a square on four points, on the trivial two-graph and on a non-trivial one; "equal" means W ∩ V_S equals the local closure on V_S. All test structures with 5 points (4096 for Z/2 × Z/2):

    GROUP FIELD   generator 1 (trivial) / generator 2: equal of 4096
    2x2   F_2     64 / 64        (not equal: 4032 / 4032)
    2x2   F_3     4096 / 4096
    2x2   F_5     4096 / 4096
    2x2   Q       4096 / 4096

Controls: Z/2 over F_2 fails on 56 of 64 windows, over Q on none. Further runs (Z/6, Z/2 × Z/3, Z/5, and Z/2 × Z/2 with 6 points) are in Section 3.5.

### 3.4 Theorem 7.3 (`check15a_checks closures`, `member`)

My program computes both closures from scratch: E^r from the refined coefficients of g at all injective tuples of its support (orbit of (a, c̄) = canonical type of c̄ followed by the rest of a), and E^< from g on every order of its support (orbit of an increasing d-tuple = its type; ι = positions of b). For a test structure S, ordered by its indices, it compares dim(Ŵ^r ∩ V_S) and dim(Ŵ^< ∩ V_S).

    closures graph matching 2 3 6     F_2        | 32768 graphs | refined side not zero 14742 | different 72 (largest difference 1)
    closures graph matching 3 3 6     F_3        | 32768 | 20020 | different 0
    closures graph matching p 3 6     F_1000003  | 32768 | 20020 | different 0
    closures graph matching q 3 6     Q          | 32768 | 20020 | different 0
    closures graph random q 3 6 2000 4 40        | 40 random generators on 4 points, 80000 instances | different 0
    closures graph random 3 3 6 2000 4 40        | F_3: different 0
    closures graph random 2 3 6 2000 4 40        | F_2: different 12
    closures graph random q 3 6 1000 5 20        | 20 generators on 5 points, 20000 instances | Q: 0; F_3: 0; F_2: 2
    closures graph random q 4 6 2000 5 15        | d = 4, 30000 instances | Q: 0; F_3: 0; F_2: 0
    closures graph random q 4 7 300 5 10         | d = 4, 7 points, 3000 instances | Q: 0; F_3: 0; F_2: 0
    closures twograph random q 2 6 1024 4 20     | two-graphs, d = 2, all 1024 two-graphs on 6 points, 20480 instances | Q: 0; F_3: 0; F_2: 0
    closures twograph random q 3 6 1024 4 20     | two-graphs, d = 3, 20480 instances | Q: 0; F_3: 0; F_2: 0
    closures twograph random q 4 6 1024 5 15     | two-graphs, d = 4, 15360 instances | Q: 0; F_3: 0; F_2: 0
    closures hyper3 random q 4 6 1000 5 10       | 3-hypergraphs, d = 4, 10000 instances | Q: 0; F_3: 0; F_2: 0
    member 2   F_2 | u in Ŵ^r for 720 of 720 orders of S | u in Ŵ^< for 0 of 720
    member q   Q   | u in Ŵ^r: 0 (the conditions of Step 1 of [13d], Prop. 5.1, are specific to characteristic 2)

The first four lines agree exactly with [A], Section 8.3. Over F_2 the random generators also find differences, which agrees with C20; [A] found none in its smaller random samples.


### 3.5 Further runs of `check15a_gaingroup` (d = 2, 5 points unless stated)

    GROUP FIELD  windows         equal (generator 1 / generator 2)
    6     F_2    4000 of 46656   534 / 534      (not equal 3466)
    6     F_3    4000            128 / 128      (not equal 3872)
    6     F_5    4000            4000 / 4000
    6     F_7    4000            4000 / 4000
    6     Q      4000            4000 / 4000
    2x3   F_2    2000            248 / 248      (Z/2 × Z/3 ≅ Z/6; run stopped after F_3, as redundant)
    2x3   F_3    2000            63 (generator 1)
    5     F_5    2000 of 15625   12 / 12        (not equal 1988)
    5     F_2    2000            2000 / 2000
    5     Q      2000            2000 / 2000
    2x2   F_2    500 of 1048576 (6 points)   0 / 0   (not equal 500)
    2x2   F_3    500 (6 points)  500 / 500
    2x2   Q      500 (6 points)  500 / 500

For Z/6 both primes 2 and 3 fail and 5, 7 and 0 work; for Z/5 only 5 fails; for Z/2 × Z/2 only 2 fails. This is what Theorem 5.3 predicts. In every run the local side was never smaller than W.

---

## 4. A_1 shows that EPPA cannot be dropped from Corollary 4.2

**Proposition. PROVED (with CITED results).** Let A_1 = (A; C, <) be the structure of `rmk:conj-false` (a generic circular order C with an independent generic linear order). For every non-empty finite X ⊆ A, the group Aut(A_1/X) is extremely amenable.

*Proof.* The proof names a point and reduces to two linear orders.
1. By [BPT13], Lemma 13, it suffices to treat X = {q}.
2. For x, y ∈ A ∖ {q} put x <_q y if C(q, x, y), and let U = {x : x < q}. Since C = C_L for a linear order L in which q is least, <_q is a linear order and C on A ∖ {q} is C_(<_q). So Aut(A_1/{q}) is isomorphic, as a topological group, to Aut(A'), where A' = (A ∖ {q}; <, <_q, U).
3. A' is homogeneous (an isomorphism of finite substructures extends by q ↦ q to one of A_1). Its age K' is the class of all finite structures (Y, <, <_q, U) with two linear orders and an initial segment U of <: put q above U and below Y ∖ U in <, put q first in <_q, and take the circular order of q followed by <_q; this finite structure is in the age of A_1.
4. K' is a Ramsey class. Let P be the generic permutation (two independent linear orders <_0, <_1). Its age is a Ramsey class ([BF13], Theorem 1.2, `13c-bf/bf.txt` line 64: "The age of each countable homogeneous permutation forms a Ramsey class"). By [KPT], Theorem 4.8, and [BPT13], Lemma 13, Aut(P/{w}) is EA for a point w. The structure P with w named is interdefinable with (P ∖ {w}; <_0, <_1, U_0, U_1), U_i = {x <_i w}; it is homogeneous, and by [KPT], Theorem 4.8, its age (two linear orders, an initial segment of each) is a Ramsey class. Identify < with <_0, U with U_0 and <_q with <_1. Forget U_1 by the argument of [A], Proposition 5.1 (5): expand B_0 ⊆ D_0 in K' by U_1 = all points (an initial segment of <_1); a Ramsey witness for the expanded structures gives, after forgetting U_1, a Ramsey witness in K', since a monochromatic copy of the expanded D_0 lies in U_1, so its copies of B_0 are copies of the expanded B_0.
5. By [KPT], Theorem 4.8, Aut(A') is EA. ∎

**Consequence.** A_1 is in Setting 2.0 with A⁻ = (A; C). It has (H1) and (LS) for every length ([09], Proposition 4.1, judged correct in `proof/09-check-judgement.md`). By the Proposition, G_X is EA for every non-empty finite X. But W ≠ Ŵ for d = 2 and every field (`rmk:conj-false`). The age of (A; C) has no EPPA ([13b], Proposition 7.1, checked). So Corollary 4.2 fails without EPPA, and EPPA (or (AV)) is the hypothesis that makes the descent work. This agrees with Theorem 3.1: G_({q}) has (MFC) (Lemma 2.4), (MFC) fails for G (`eg:fixed-classes-fails`), so (AV_F)(∅, A) must fail, as Remark 3.3 (2) computes directly.


