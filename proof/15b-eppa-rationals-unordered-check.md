# Check of 15b (EPPA over the rationals, reading (R2): structures without order)

Status: run 1, finished. This is an adversarial referee report on `proof/15b-eppa-rationals-unordered.md`, cited below as [15b]. I did not edit [15b] or `experiment.tex`, and I ran no git command that changes the repository.

**Method.** I checked every proof of [15b] step by step against the note (`experiment.tex`, Chapters 3 and 4: `defn:balanced`, `lem:projections`, `defn:switch`, `lem:switch`, `defn:duo-orbit`, `lem:duo-orbit-one-pair`, `lem:switches-exist`, `lem:extraction`, `lem:lifting`, `prop:reconstruction`, `defn:twin-pair`, `defn:slice`, `lem:slice`, `lem:support`, `defn:twin-rule`, `lem:twin-rule-exists`, `lem:twin-rule-pairs`, `lem:twin-rule-cogs`, `lem:generic-slice-replacement`, `thm:ramsey-main`), against [13a] (`proof/13a-eppa-method.md`) and its check (`proof/13a-eppa-method-check.md`), against [09] (`proof/09-least-supports.md`, Lemmas 1.2, 1.3, 1.7), and against the downloaded sources ([SS], [HK26], [HKN-E], [BHK]). I reran the author's program. I wrote an independent program, `experiments/local-coefficients/examples/check15b_independent.rs` (Section 3).

**Summary.** No mathematical claim of [15b] is refuted. The verification of [13a], Sections 5.4 to 5.6 (B1 to B10), is correct, and so are the new results on twin rules (B12 to B15), the two new structures A_Q and A_P (B17 to B20), Proposition 3.2 (B23), the lifting property (B31, B32) and the final theorem (B26, B27). I found one literally false statement and five places that need a repair:
- Example 3.1 (B30) is false as stated for the point z' = z: then the conditions of Lemma 3.1 hold. The intended statement, with z' ≠ z, is correct, and the application in Proposition 3.5 is not affected (there z' ∉ D_0).
- B11 claims "no mathematical error in [13a], Section 5", but [15b] checks only Sections 5.4 to 5.6 of [13a].
- Section 3.3 (B24) says more than it proves ("works only if ν is supported on twin rules"; "not under inversion").
- Table 2.5 (part of B16) cites [BHK], Section 5.2, for EPPA of equivalence relations on points; that section concerns equivalence relations on r-subsets, r ≥ 2, and proves that they do not have EPPA.
- Section 4.2 (B28) applies [13a], Lemma 4.6 (free amalgamation classes) to Forb_h(F) classes without saying why such a class is a free amalgamation class.
- Remark 2.9 and Open question 3 contradict Section 3.4 (B33) about A_P at d = 2.

Paths `dl/...` are relative to `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/`.

## 0. Verdicts

| id | verdict | reason |
|---|---|---|
| B1 | correct | Lemma 1.1 checked against each listed proof. Balance with all injections: an injection ι: [m−1] → [m] misses one j, and ι = δ_j∘ι'' with ι'' a bijection, so v_ι is a relabelling of v_(δ_j). `lem:switches-exist` uses only distinctness of the entries (Step 1) and the order of {1..N} (`lem:product-ramsey`). In `lem:twin-rule-cogs` (b), π''_j(D_2) = D_1 holds. In `lem:generic-slice-replacement`, extreme amenability and no algebraicity (NA) enter only through `lem:twin-rule-exists`, so the replacement by "a twin rule exists" is valid. |
| B2 | correct | v_(O,ι∘σ)(b∘σ) = v_(O,ι)(b), since σ is a bijection. I checked R_τ R_σ = R_(στ). |
| B3 | correct | The induction of `lem:extraction` uses only (sw1) to (sw3) and `lem:switch` (2). For c ∈ Q' with set(c) ⊇ set(a) and m' ≤ m, c = a∘σ for a unique σ, and c^K is the mixed tuple of (a∘σ, b∘σ) for σ^(−1)(K). |
| B4 | correct | Lemma 1.4: the duo orbits Δ∘σ (switch b∘σ with π_(σ(1)), ..., π_(σ(m))), w|_Q(a∘σ) = R_σ(λ) for σ ∈ Σ_Q, and g(c∘σ) = g(c)∘σ checked. |
| B5 | correct | T_σT_τ = T_(τσ); x is symmetric if and only if T_σx = x for all σ; T_σ(λ·cog(a,b)) = R_σ(λ)·cog(a∘σ, b∘σ) by Fact (ii). The averaging needs only that each T_σ fixes u. |
| B6 | correct | Proposition 1.6: with non-increasing lengths, every class of length m − 1 has a larger index than Q_i; N_1 = {0} by the component (O, id); every Q_(i') with i' > i has length at most m and lies outside [Q], so w_r ∈ N_(i+1). |
| B7 | correct | Proposition 1.7: the enumerations of a in Õ are π∘ā_0, π ∈ Aut(A\|a) (homogeneity); the multiplicity is the order of the pointwise stabiliser of set(c̄) in Aut(A\|a); it depends only on Ψ (conjugate stabilisers); M is injective since every Ψ occurs. |
| B8 | correct | Lemma 1.8 is the construction of [13a], Lemma 2.2. Lemma 1.9: f_j(a_0) = g_j(a_0) = a_j, O = H·a_0 ⊆ Q is finite, P is transitive on O, and \|P\|·v = Σ_x (v − h_x(v)) ∈ U. Compactness is indeed not used. |
| B9 | correct | Theorem 1.10: the twin-rule hypothesis for S ∪ {z} and m − 1 is contained in that for S and m; Step 2 for m = 1 uses [09], Lemma 1.7 (2) (checked in `09-check-judgement.md`) and h(v) − v = −v(z)·cog(z, h(z)). Remark (a): a twin rule τ for z over S gives, for every finite D ⊇ S ∪ {z}, a point of τ(D) outside D in the (D ∖ {z})-orbit of z, so NA follows. Remark (b): at base S' with \|S'\| = k the twin rule is used at length m − k ≥ 2, so \|S'\| ≤ d − 2. |
| B10 | correct | Corollary 1.11 = Theorem 1.10 (S = ∅, m ≤ d) + Proposition 1.6 + Proposition 1.7. |
| B11 | correct after repair | The five gaps G1 to G5 are real presentation gaps, and none is a mathematical error. But [15b] checked only [13a], Sections 5.4 to 5.6 (Lemmas 5.4 to 5.7, Propositions 5.8, 5.10, Theorem 5.11, Corollary 5.12), not Proposition 5.1, Lemma 5.3, Examples 5.9 and 5.13. (Those are confirmed by `13a-eppa-method-check.md`, C38, C39, C46, C50.) Repair R1. Nit: [13a] does not write Inj(m − 1, m) itself (G2); it imports `defn:balanced` verbatim through its Lemma 5.4. |
| B12 | correct | Lemma 2.1 checked in both directions: (t1) from (e3) and `lem:extension` (1); (t2) as a composite of (e2) and the defining isomorphism; (t3), (t4) from restriction and invariance. Conversely, well-definedness by (t1), (t3); τ' = τ because τ(D) is a whole G_D-orbit. NA is not used. |
| B13 | correct | Proposition 2.2: finitely many Γ-orbits of tuples containing z and ∗ for each arity (`lem:finitely-many-orbits`); a Γ-coherent twin structure on D = S ∪ {z} ∪ ⋃ D_c equals A^+_c restricted to D ∪ {∗} for a suitable c. |
| B14 | correct | Proposition 2.3: finitely many pairs (t, t'); density gives elements of one H_n agreeing with the chosen γ on the entries of t; C = H_n·D is finite. The chain exists by [13a], Corollary 2.3 (checked in 13a-check, C10). |
| B15 | correct | Lemma 2.4: (ST) from [09], Lemma 1.2; the least set Y is a finite intersection of subsets of Z; finitely many conjugates of H give a finite G_X-orbit of each point of Y; NA gives Y ⊆ X. |
| B16 | correct after repair (survey claim) | For each class of Table 2.5 with NA and LS, the twin rules follow from free twins ([13a], Lemmas 4.4, 4.5, checked in 13a-check, C26, C27) or from binarity ([13a], Lemma 4.2, C25). Lemma 2.5 (a), (b) checked by hand and by my program (Part 4). I compared the list with [HK26], Section 7.1 (`dl/13c-hk26/hk26.txt` lines 2076 to 2340), [HKN-E], Sections 1.3 and 12, and [BHK], Section 5, and found no further class in a finite relational language with NA. "Every known class" cannot be verified exhaustively; [HKN-E], Theorem 1.6, gives a large family of classes of irreducible structures that the table covers only through its named examples. One citation is wrong (repair R4). Nit: [HKN-E], Theorem 1.6, concerns subclasses of any class E with EPPA, not of free amalgamation classes. |
| B17 | correct | Proposition 2.6: strong amalgamation (free choice of slots), NA; the twin-pair construction for LS (the two copy rules concern disjoint sets of slots; on X ∪ {p∗} they agree because y and p have the same type over X); no twin rule over ∅ by [13a], Lemma 4.1 with σ = (a b) on D = {z, a, b}; the explicit invariant twin extension over S ∋ s covers all five cases. My program confirms the twin-pair construction (Part 3a) and the naturality and (e2) of the twin extension (Part 3d). |
| B18 | correct | Proposition 2.7: an involution of C (\|C\| ≥ 4) has a 2-cycle (u w) and a g-stable 2-set e disjoint from {u, w}, and reverses o(e, {u, w}). The partial isomorphism a ↔ b then has no extension of odd order. Rerun of check B for n = 4 to 7, and my independent solver (Part 1) gives the same cycle types (orders 1, 3, 5, 7 only). Nit: Section 0 says "COMPUTED for 4 and 5 points", but check B covers n = 4 to 7. |
| B19 | correct | By B17. |
| B20 | correct | Proposition 2.8: as B17 with slots ({2-set}, {3-set}); σ = (a b c) on D = {z, a, b, c}; the twin extension over S ∋ s is invariant (the slots with z or ∗ in f get the value z or ∗, which every σ ∈ G_(S∪{z}) fixes). The last claim follows since such an automorphism stabilises the slot ({x, y}, f) and moves o. Program Parts 3a, 3d. |
| B21 | correct (OPEN) | I found no obstruction. For an automorphism g of a member of K_P, a power of g must never act as a 3-cycle on a 3-set f while it stabilises a 2-set disjoint from f. An extension of (a b c) that fixes x must therefore have all other cycles of length 3t with 3 ∤ t; an extension of the swap (x y) must have no cycle of length divisible by 3. These constraints concern different automorphisms and do not contradict each other. The parenthesis "a positive answer refutes C36" is correct. Remark 2.9 contradicts Section 3.4; see B33. |
| B22 | correct (OPEN) | "Any proof must use EPPA" is the logical consequence of B19 (A_Q has NA and LS, no EPPA, no twin rule). |
| B23 | correct | Proposition 3.2: the stabiliser of a point of a finite orbit is closed of finite index, hence open, hence all of G_(S∪{z}) by Lemma 2.4. |
| B24 | correct after repair | The two obstacles are correctly located: part (b) of `lem:twin-rule-cogs` needs π''_j(z'') to lie in the G_(D_1)-orbit τ(D_1) of z'', and invariance of ν gives only an equality of distributions; and the set 𝒦 is closed under convolution. Two sentences say more than is proved: "the averaged proof works only if ν is supported on twin rules" (the switch automorphisms are not shown to give all of (t4)), and "not under inversion" (no example is given; the correct reason is that a probability measure that is not a point mass has no convolution inverse). Repair R2. |
| B25 | correct (OPEN) | Nothing in [15b] or the sources decides it. |
| B26 | correct | Theorem 4.1 (1) = Corollary 1.11; (3) = Lemma 3.4 (b). |
| B27 | correct | For d ≤ 1, Σ_Q = {1} and \|Aut(A\|c)\| = 1; BLin_F(Q) = Cog_F(Q) for S-orbits of points by [09], Lemma 1.3 (1) and Lemma 1.7 (3) (chains of twin pairs). No order is used. |
| B28 | correct after repair | EPPA: [SS], Corollary 4.6 and Corollary 1.9 (`dl/13a-ss/ss.txt` lines 166 and 1070) for free amalgamation classes; Herwig–Lascar ([HK26], Theorem 7.2, line 2108) for Forb_h(F), F finite; [EHKN] for two-graphs; [13b], Theorem 3.4 (checked) for T_Γ. NA and LS for Forb_h(F) need that a Forb_h(F) class with amalgamation is closed under free amalgams; [15b] does not say this. It is true (repair R3). Nit: the non-Ramsey property of the generic ordering of T_Γ is [13b], Proposition 3.6 (checked: 13b-check, C4), not [13c], C1, C6. |
| B29 | correct | Lemma 3.1: the switch b̂'' = I_(z'')(b'') of â over D' in the duo orbit, its automorphism at the position of a_j, and transport by an element of G_S that fixes â. |
| B30 | correct after repair | As stated ("no point z'"), Example 3.1 is false for z' = z: then the conditions of Lemma 3.1 for P_1, P_2, P_3 are exactly the six duo conditions, and they hold. My program confirms this (Part 2d: satisfiable). For z' ≠ z the claim is correct: z' ∉ {x, y, w}, since I_(z')(b) ∈ Q for the three pairs, so X_pq has four points and the composite (x y) contradicts (Q3). Program Parts 2b, 2e (unsatisfiable), 2c (control, satisfiable), 2a (the configuration exists), 3b (the duo criterion construction). Repair R5. |
| B31 | correct | Lemma 3.4: (a) z' ∈ τ(D_0) and `lem:twin-rule-cogs`; (b) the proof of `lem:generic-slice-replacement` uses τ only to choose z' and h and to apply `lem:twin-rule-cogs`; formula (eq:twin-rule-cog) holds for any lifted pair in a duo orbit. The index bookkeeping (LP_(m−1−\|S'∖S\|)), \|S'\| + j ≤ d − 1, is right. |
| B32 | correct | Proposition 3.5: the switch construction for (LP_1) has no conflicting prescriptions (my program, Part 3c, K_Q and K_P); (LP_2) fails at (∅, z) in A_Q by Example 3.1 with z' ∉ D_0. Precision: the proof shows that (LP_1) does not imply a twin rule; the sentence "(LP) is strictly weaker than twin rules" should name (LP_1) (repair R6, optional). |
| B33 | correct after repair | If K_P has EPPA, then A_P satisfies the hypotheses of Theorem 4.1 (3) for d = 2 (NA, LS, (LP_1) at (∅, z)), so W = Ŵ^r for d = 2. But Remark 2.9 says "Theorem 4.1 would not apply to it for d ≥ 2" and "Whether the conclusion W = Ŵ^r holds for A_P is also OPEN", and Open question 3 asks about d ≥ 2. Repair R7. |

## 1. Repairs (exact new text)

**R1 (B11).** In Section 0, row B11, replace "gaps in [13a], Section 5: none mathematical; five presentation gaps, each with a repair" by:

> gaps in [13a], Sections 5.4 to 5.6: none mathematical; five presentation gaps, each with a repair (Proposition 5.1, Lemma 5.3 and Examples 5.9, 5.13 of [13a] are not checked here; `13a-eppa-method-check.md` confirms them)

In Section 1.11, replace "**Gaps in [13a], Section 5, with repairs.** I found no mathematical error." by:

> **Gaps in [13a], Sections 5.4 to 5.6, with repairs.** I found no mathematical error in these sections.

**R2 (B24).** In Section 3.3, item 1, replace "So the averaged proof works only if ν is supported on twin rules." by:

> So this averaged proof needs ν to be supported on functions τ that satisfy (t4) for all switch automorphisms π''_j and all elements g of part (c). I do not know whether such functions are twin rules.

In item 2, replace "is closed under convolution ((1 − μν) = (1 − μ) + μ(1 − ν)), but not under inversion." by:

> is closed under convolution ((1 − μν) = (1 − μ) + μ(1 − ν)). It is not a group: a finitely supported probability measure that is not a point mass has no inverse under convolution.

**R3 (B28).** In Section 4.2, replace "NA and LS: [13a], Lemma 4.6; I checked its proof" by:

> NA and LS: [13a], Lemma 4.6, which applies because a class Forb_h(F) with the amalgamation property is closed under free amalgams (if B_1, B_2 ∈ Forb_h(F) meet in B_0, an amalgam D ∈ Forb_h(F) gives a homomorphism from the free amalgam C into D, so a homomorphism F → C would give F → D); I checked its proof

**R4 (B16).** In Table 2.5, replace "[13a], Ex. 3.8; [BHK], Section 5.2" by:

> [13a], Ex. 3.8 (two classes); for B with b points, the structure with N ≥ b classes of size b (or n classes of size b) is an EPPA-witness. ([BHK], Section 5.2, concerns equivalence relations on r-subsets with r ≥ 2.)

**R5 (B30).** In Section 0, row B30, and in the statement of Example 3.1, replace "no single z' satisfies" (row) and "no point z' satisfies the conditions of Lemma 3.1 for P_1, P_2 and P_3 at once" (statement) by "no single z' ≠ z satisfies" and:

> no point z' ≠ z satisfies the conditions of Lemma 3.1 for P_1, P_2 and P_3 at once. (For z' = z these conditions are the six duo conditions, so they hold; but (I_z(a), I_z(b)) never lies in a duo orbit, since its entries are not pairwise distinct, `lem:cogs` (1).)

In the proof, replace "*No common z'.* Write X_pq = {z, z', p, q}." by:

> *No common z'.* Let z' ≠ z satisfy the conditions. Then z' ∉ {x, y, w}, since I_(z')(b) ∈ Q for the three pairs: for z' = y, z' = w and z' = x, the tuples I_(z')((y, w_1)), I_(z')((w, x_1)) and I_(z')((x, y_1)) are not injective. Write X_pq = {z, z', p, q}; it has four points.

**R6 (B32, optional).** In Section 3.4, replace "So (LP) is strictly weaker than twin rules: A_Q and A_P have (LP_1) at (∅, z) but no twin rule over ∅." by:

> So (LP_1) is strictly weaker than a twin rule: A_Q and A_P have (LP_1) at (∅, z) but no twin rule over ∅. In particular, for d = 2 the hypothesis of Theorem 4.1 (3) is strictly weaker than that of Theorem 4.1 (1).

**R7 (B33, B21).** In Remark 2.9, replace "and Theorem 4.1 would not apply to it for d ≥ 2. Whether the conclusion W = Ŵ^r holds for A_P is also OPEN." by:

> and Theorem 4.1 (1) would not apply to it for d ≥ 2. Theorem 4.1 (3) would apply to it for d = 2, by (LP_1) (Section 3.4). Whether W = Ŵ^r holds for A_P and d ≥ 3 is OPEN.

In Section 6, item 3, replace "Does W = Ŵ^r hold for A_P (d ≥ 2)?" by:

> Does W = Ŵ^r hold for A_P for d ≥ 3, and for d = 2 if K_P has no EPPA?

## 2. Notes on the verification

**2.1 Section 1 of [15b].** The re-derivation is complete and agrees with [13a] and with `13a-eppa-method-check.md` (C41 to C49). The gaps G1 (the transferred `lem:generic-slice-replacement` must take a twin rule as hypothesis), G3 (anti-homomorphism T_σT_τ = T_(τσ)), G4 (compactness unused) and G5 (only |S| ≤ d − 2) are accurate. G4 overlaps with repair 3 of `13a-eppa-method-check.md` (C16).

**2.2 Example 3.1 and the exceptional point z' = z.** Lemma 3.1 gives necessary conditions in terms of types. For z' = z these types are over S ∪ {z} ∪ (rest), and for pairs in duo orbits of Θ they are exactly the duo conditions of the criterion used in Example 3.1. So the conditions hold for z' = z, while the hypothesis "lies in a duo orbit" fails for trivial reasons. The proof of Example 3.1 tacitly assumes that X_pq has four points. Only z' = z is exceptional: the points x, y, w, w_1, x_1, y_1 make some I_(z')(b) non-injective.

**2.3 Twin extensions in A_Q and A_P over S = {s}.** I checked the five cases of Proposition 2.6 by hand: they cover every slot that contains z and ∗, and each value is fixed by every σ ∈ G_(S∪{z}). The program (Part 3d) confirms naturality: for random A on 6 (K_Q) or 7 (K_P) points and random permutations g fixing s and z, g is an isomorphism from A^+ onto (gA)^+, and (e2) holds.

**2.4 Free twins for Γ-two-graphs and switching hypergraphs.** For Γ = Z/3, Z/4, Z/2 × Z/2, random Γ-two-graphs on 6 points (coboundaries of random gain graphs) and their free twin extensions satisfy alternation and the cocycle identity on all ordered 4-tuples (Part 4). For r = 2, 3, random switching hypergraphs on 7 points and their free twin extensions have only even (r + 2)-sets.

## 3. Computations

**3.1 Rerun of the author's program.** Command, in `experiments/local-coefficients`:

```
RAYON_NUM_THREADS=2 timeout 1200 cargo build --release --example eppaq15b_checks
RAYON_NUM_THREADS=2 timeout 1200 ./target/release/examples/eppaq15b_checks
```

The output is identical, line by line, to [15b], Section 5 (checks A to E, "ALL: PASS"; 1.3 s).

**3.2 Independent program.** `experiments/local-coefficients/examples/check15b_independent.rs` (new, standard library only). It represents a member of K_Q (k = 2) or K_P (k = 3) as a function from slots (e, f) to points of f, and it decides existence questions with a generic solver for constraints val(t) = φ(val(s)), φ a bijection f_s → f_t. It does not use Lemma 5.1 of [15b]. Command:

```
RAYON_NUM_THREADS=2 timeout 1200 cargo build --release --example check15b_independent
RAYON_NUM_THREADS=2 timeout 600 ./target/release/examples/check15b_independent
```

Output (1.8 s):

```
1. K_Q, n = 4: cycle types {[1, 1, 1, 1], [3, 1]}
1. K_Q, n = 4: orders {1, 3}
1. K_Q, n = 5: cycle types {[1, 1, 1, 1, 1], [3, 1, 1], [5]}
1. K_Q, n = 5: orders {1, 3, 5}
1. K_Q, n = 6: cycle types {[1, 1, 1, 1, 1, 1], [3, 1, 1, 1], [3, 3], [5, 1]}
1. K_Q, n = 6: orders {1, 3, 5}
1. K_Q, n = 7: cycle types {[1, 1, 1, 1, 1, 1, 1], [3, 1, 1, 1, 1], [3, 3, 1], [5, 1, 1], [7]}
1. K_Q, n = 7: orders {1, 3, 5, 7}
1. K_P, n = 5: cycle types {[1, 1, 1, 1, 1], [2, 1, 1, 1], [2, 2, 1], [4, 1], [5]}
1. K_P, n = 5: orders {1, 2, 4, 5}
1. K_P, n = 6: cycle types {[1, 1, 1, 1, 1, 1], [2, 1, 1, 1, 1], [2, 2, 1, 1], [2, 2, 2], [3, 3], [4, 1, 1], [4, 2], [5, 1], [6]}
1. K_P, n = 6: orders {1, 2, 3, 4, 5, 6}
1. K_P, n = 7: cycle types {[1, 1, 1, 1, 1, 1, 1], [2, 1, 1, 1, 1, 1], [2, 2, 1, 1, 1], [2, 2, 2, 1], [3, 3, 1], [4, 1, 1, 1], [4, 2, 1], [5, 1, 1], [5, 2], [6, 1], [7]}
1. K_P, n = 7: orders {1, 2, 3, 4, 5, 6, 7, 10}
1. PASS
2a. duo conditions on 7 points: log2(#solutions) = Some(174.0)
2b. duo + Lemma 3.1 (P1, P2, P3) with new z': None
2c. control, duo + Lemma 3.1 (P1, P2 only): Some(324.0)
2d. duo + Lemma 3.1 (P1, P2, P3) with z' = z: Some(174.0)
2e. j = 1 conditions on X_xy, X_yw, X_xw only: None
2. PASS
3a. LS twin-pair construction, k = 2: 200 trials, all isomorphisms hold: true
3a. LS twin-pair construction, k = 3: 200 trials, all isomorphisms hold: true
3b. duo criterion switch (Example 3.1): 200 trials, all isomorphisms hold: true
3b. control without the two type conditions: 200 of 200 trials fail
3c. LP_1 switch, k = 2: 200 trials, all isomorphisms hold: true
3c. LP_1 switch, k = 3: 200 trials, all isomorphisms hold: true
3d. twin extension over {s}, k = 2: 200 trials, natural and (e2): true
3d. twin extension over {s}, k = 3: 200 trials, natural and (e2): true
3. PASS
4. Lemma 2.5 (a), Gamma = [3]: free twin extension is a Gamma-two-graph: true
4. Lemma 2.5 (a), Gamma = [4]: free twin extension is a Gamma-two-graph: true
4. Lemma 2.5 (a), Gamma = [2, 2]: free twin extension is a Gamma-two-graph: true
4. Lemma 2.5 (b), r = 2: free twin extension has even (r+2)-sets: true
4. Lemma 2.5 (b), r = 3: free twin extension has even (r+2)-sets: true
4. PASS
ALL: PASS
```

Reading of the output.
- Part 1 agrees with the author's checks B and D (same cycle types and orders), by a method that does not use Lemma 5.1.
- Part 2: (a) the six duo conditions of Example 3.1 are realisable (210 slots on 7 points, 36 of them determined); (b) with a new point z', the twelve conditions of Lemma 3.1 (j = 1, 2, over the full parameter sets) together with the duo conditions are not realisable; (c) without the conditions of P_3 they are; (d) with z' = z they are realisable (the exception of repair R5); (e) the three j = 1 conditions on the 4-sets {z, z', p, q} alone are not realisable (the author's check E).
- Part 3 simulates the constructions of [15b] on random finite data and checks that every map that [15b] calls an isomorphism is one: the twin-pair construction for LS (Propositions 2.6, 2.8), the switch in the duo criterion of Example 3.1 (with a negative control: without the two type conditions, every trial fails), the switch in the proof of (LP_1) (Proposition 3.5), and the twin extensions over S = {s}.
