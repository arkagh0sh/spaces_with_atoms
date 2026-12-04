# Check of `proof/11c-imaginaries-reconstruction.md`

This file is a referee check of the report `proof/11c-imaginaries-reconstruction.md` ("the report", [11c]). I assumed that each claim with status PROVED has an error, and I looked for it. I checked the proofs line by line against `experiment.tex` ("the note"), the working definitions of the task and [11a] = `proof/11a-imaginaries-d1.md` (whose check is `proof/11a-imaginaries-d1-check.md`). Labels such as `lem:extraction` are labels of the note. Numbers such as "Lemma 3.3" refer to the report. [KPT], [Ev] and [11d] are as in the report and in `proof/11d-imaginaries-tests.md`. Here `scratchpad` is `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad`; the outputs of my runs are in `scratchpad/check11c/`.

**Status of this file.** Finished. All sections of the report are checked, and all its computations are reproduced.

---

## 0. Result

**Verdict.** I found no error in the main results. Every claim with status PROVED is true, and the two counterexamples are correct. Every proof is correct, except that one step of the proof of Proposition 8.6 (2) covers only the field F_2; a one-line repair (N1) covers every field of characteristic 2. The other findings are nits. I recomputed both counterexamples by hand, I reproduced the computations of Section 9 (Runs 1, 2 and 3, and the counterexample checks), and I confirmed the lists of invariant equivalence relations, the sets J_2(I), the groups H_k and the order on the types by an independent Rust program.

In more detail:

- **Sections 1 to 3 (the reconstruction theorem) are correct.** The order on the types (Lemma 1.3), the balance lemma (Lemma 2.1), the extraction lemma (Lemma 3.2), lifting (Lemma 3.3), Theorem 3.4 and Corollary 3.6 hold as stated. The symmetrisation over H_k in Lemma 3.3 and the factor |H_k|^(-1) in Theorem 3.4 are handled correctly. Nothing in these sections uses no algebraicity or the Ramsey property.
- **Section 4 is correct.** Lemma 4.2 and Proposition 4.1 (cogs of the note are intrinsically extractable under (ADpt), without least supports), Proposition 4.3 (the converse on real orbits) and Theorem B (Theorem 4.4) hold.
- **Section 5 is correct** (Proposition 5.3 and Example 5.2), with two nits (N4, N5).
- **Section 6 is correct** (Proposition 6.1; part (3) is a formal consequence of (O2) and [11a], Corollary 5.3).
- **Section 7 is correct.** For (Q^2, E, <_lex) and d = 2: eight types (confirmed independently), Lemma 7.2, the main step on every type, W = W^eq for every W, and W_0 ≠ Ŵ_0.
- **Section 8 is correct.** For (Q, E, <) with n = ω: d = 1 (W = W^eq); d = 2 in characteristic 2: W ≠ W^eq for W_Φ, W_Ψ and the cyclic W_3 (Proposition 8.6); d = 2 in characteristic ≠ 2: W = W^eq for every W (Proposition 8.7, via Theorem 3.4 with the list L). The counterexample W_Φ (part (3)) does not even depend on the list of types: part (2) works for every relevant imaginary.
- **Global checks (Section 9 below).** No argument of the report, unchanged, proves a known false statement. For A_1, …, A_4, hypothesis (a) of Theorem B and the hypothesis of Corollary 3.6 fail; for (Q, E, <) with 3 classes, Cog^ex_F(X) = Cog^L_F(X) = 0 on the sort of classes; for (Q, E, <) with n = ω in characteristic 2, (i) of Theorem 3.4 fails for every list, (D1) and (AD) fail. The counterexample is for a structure that is not Ramsey, as (O3) and (AD) predict.

**Findings.**

- **N1 (gap with a one-line repair; Proposition 8.6 (2)).** The proof treats only Φ(w) = 1 ("then w + w'' ∈ W_Φ"). For a field of characteristic 2 other than F_2, Φ(w) can be any scalar c. Repair: w − Φ(w) w'' ∈ W_Φ (and w − Ψ(w) w'' ∈ W_Ψ) has the same coefficient at e as w, since w'' has coefficient 0 at e. With this change, (2), (3) and the claim "over every field of characteristic 2" hold.
- **N2 (Section 0, answer 4 of the report).** "For real orbits the imaginary main step *is* (MS^eq) (Proposition 4.1)" needs Cog^ex_F(Q) ⊆ Cog_F(Q), which the report does not prove. It is true under no algebraicity (proof in Section 3 below, as in `lem:minimality`), so the sentence is correct after adding this inclusion.
- **N3 (Remark 3.7).** The last sentence refers to Example 5.2 (b), which assumes (AD), while [11a], Theorem 3.3, assumes (D1) and (D2). The rest of the remark is correct.
- **N4 (Proposition 5.3, statement).** The description of the free coordinates of e_K holds after a re-indexing of the sets K by the permutation of M(e) that the element g ∈ G_e of Step 5 induces; u does not change. Under (AD) no re-indexing is needed.
- **N5 (Definition 5.1).** The finiteness of co(y) needs that 𝒞 has finitely many G-orbits. This follows from (C3) and the finiteness of the types, but the report does not say so.
- **N6 (Definition 3.1).** Intrinsic extractability is defined for orbits inside 𝔖_d but used for real orbits of length m < d (Proposition 4.1). The definition applies verbatim and is transported by bijective G-maps; presentation only.
- **N7 (Remark 4.5).** "If A has no algebraicity, hypothesis (a) is necessary, by Proposition 4.3." Proposition 4.3 gives (MS^eq) on the orbits of length m from W = W^eq at level m. So (a) is necessary for the conclusion of Theorem B at all levels 1, …, d together, as in `thm:criterion`; the report does not show that the conclusion at level d alone implies (a) for m < d. The sentence should say so.
- **R1 (remark, not an error; Section 9.4 and open problem 5 of the report).** The age of the expansion (Q, E, <, <') is a Ramsey class by Bodirsky, *New Ramsey classes from old* (2014), Theorem 1.3 (statement read), as [11d] also noted. So the Evans bounds of Section 9.4 are exact, and the 36 instances in odd characteristic of Runs 2 and 3 without window certificate are decided: W ∩ V_S = W^eq ∩ V_S. The same holds for the 21 such instances of my extra run with S of four points (Section 7.1). Open problem 5 of the report is settled.
- **R2 (remark).** Remark 5.6 asserts without proof that no coordinate set contains the points for a spread-out relation on pairs. A proof: let (x, y) be a member of a class e, and suppose that every element that e defines and that is not fixed by G is defined by neither x nor y (this is what "spread out" should mean). By (C1), co(e) contains such an element w. For Z = {x, y}, no element of Z defines w, but G_(Z) ⊆ G_e ⊆ G_w, so the orbit of w under G_(Z) is finite, and (C2) fails. The remark has no status mark, so this is not an error.

### Verdicts

| # | claim of the report | status in report | verdict |
|---|---|---|---|
| 1 | Lemma 1.3 (types, the order ≻, the list) | PROVED | correct |
| 2 | Lemma 1.5 and the groups H_k | PROVED | correct |
| 3 | Lemma 2.1 (balance) | PROVED | correct |
| 4 | Definition 3.1, Lemma 3.2 (extractable vectors; Cog^ex ⊆ BLin^eq) | PROVED | correct (N6) |
| 5 | Lemma 3.3 (lifting) | PROVED | correct |
| 6 | Theorem 3.4 (reconstruction relative to a list) | PROVED | correct |
| 7 | Corollary 3.6 (intrinsic form) | PROVED | correct |
| 8 | Remark 3.7 ([11a], Theorem 3.3 as a special case) | (remark) | correct (N3) |
| 9 | Lemma 4.2, Proposition 4.1 (real cogs are intrinsically extractable under (ADpt)) | PROVED | correct |
| 10 | Proposition 4.3 (converse on real orbits) | PROVED | correct |
| 11 | Theorem 4.4 (Theorem B); Remark 4.5 | PROVED | correct (N7 on the word "necessary" in Remark 4.5) |
| 12 | Example 5.2, Proposition 5.3 (coordinate cogs) | PROVED | correct (N4, N5) |
| 13 | Proposition 6.1 (real orbits are not enough) | PROVED | correct |
| 14 | Lemma 7.2 (rectangles) | PROVED | correct |
| 15 | Proposition 7.1 ((Q^2, E, <_lex), d = 2: W = W^eq for all W; W_0 ≠ Ŵ_0) | PROVED (Ramsey CITED, quotients COMPUTED) | correct; quotients confirmed independently; citation checked |
| 16 | Section 8.1 ((Q, E, <), n = ω, d = 1) | PROVED | correct |
| 17 | Lemma 8.1 (types, J-sets, H, (AD) fails) | PROVED (COMPUTED) | correct; confirmed independently |
| 18 | Lemma 8.2 (four-cycles) | PROVED | correct; table reproduced |
| 19 | Lemma 8.3 (real orbits of (Q, E, <)) | PROVED | correct |
| 20 | Remark 8.4 (Cog^ex_F(X) = 0 in characteristic ≠ 2) | PROVED | correct |
| 21 | Proposition 8.6 (characteristic 2: W ≠ W^eq for W_Φ, W_Ψ, W_3) | PROVED, COMPUTED | correct after repair N1 (one line); both counterexamples recomputed by hand |
| 22 | Remark 8.6' (second cyclic example) | (remark), COMPUTED | correct (verified by hand) |
| 23 | Proposition 8.7 (characteristic ≠ 2: W = W^eq for all W) | PROVED | correct |
| 24 | Remark 8.8 | (remark) | correct |
| 25 | Section 9 (computations) | COMPUTED | reproduced exactly (Runs 1, 2, 3 and the counterexamples) |

---

## 1. Sections 1 and 2 of the report (order on types, balance)

- **Lemma 1.3 (order on types). Correct.** The proof is the proof of [11a], Lemma 3.4, with relevant imaginary orbits in place of sorts. It needs: finitely many types (Remark 1.2' (a): 𝔖_d is a finite union of G-orbits O/~), and [11a], Lemma 2.6, which uses only oligomorphy. The G-orbits O/~ that make up 𝔖_d are pairwise disjoint: two invariant relations on one orbit O with a common class coincide, since G is transitive on O; classes on different orbits are subsets of disjoint sets. So "one orbit of each type, each a G-orbit in 𝔖_d" makes sense, and distinct I_k are disjoint sets (this is used in Lemma 3.3).
- **Convention 1.4, the group H_k. Correct.** h ∈ H_k is determined by h(e), and h(e) is a fixed point of G_e ⊇ G_(T) in I_k; there are finitely many. ρ is an action: (ρ(h)ρ(h')λ)_p = λ_{h'^(-1) h^(-1) p}.
- **Lemma 1.5. Correct.** The p-component of c_k(v)(h(e)) is the sum of v(a) over p(a) = h(e), i.e. over (h^(-1) ∘ p)(a) = e; and (O, h^(-1) ∘ p) ∈ J_k.
- **Lemma 2.1 (balance). Correct.** I_k/≈ is isomorphic to O'/~'' for the preimage ~'' of ≈, so it is relevant; ψ ∘ s is not injective, so l > k by Lemma 1.3 (2); the class sums are (s ∘ p)_*(v|_O), and ψ_* maps them to a component of c_l(v) = 0.
- **Remark 2.2. Correct.** For (Q, E, <), n = ω, d = 2: Sym(ω) acts primitively on the 2-subsets, so BLin^eq_F(Z) is the space of vectors with sum 0; the components of c_Z(v), v ∈ N_7, lie in ker ∂ (Section 8.4, case Z), and in characteristic ≠ 2, ker ∂ ⊆ ker Σ (since Σ_V (∂u)(V) = 2Σ(u)); the inclusion is strict.

## 2. Section 3 of the report (extraction, lifting, reconstruction)

- **Definition 3.1.** Consistent. Note that intrinsic extractability is applied in Section 4 to real orbits Q of length m < d, which are not subsets of 𝔖_d; the definition makes sense verbatim for them (Y ⊆ 𝔖_d, "defines" is G_y ⊆ G_e), and a bijective G-map transports it (Theorem 4.4). Presentation only.
- **Lemma 3.2 (1). Correct.** If y ∈ I_l (l ≥ k), y ≠ e, defines e, then g(y) ↦ g(e) is a G-map I_l → I_k; different types would give l < k; so I_l = I_k, G_y = G_e by [11a], Lemma 2.4, and the inverse of g(e) ↦ g(y) is a non-trivial element of H_k.
- **Lemma 3.2 (2). Correct.** If ψ(s(e)) defined e, then G_{s(e)} = G_e and s would be injective. With Y = {ψ(s(e))}, ψ_* s_* (u) = g P(ψ(s(e))) = 0, and ψ_* is injective.
- **Lemma 3.3 (lifting). Correct.** For l > k the supports of c_l(w) lie in I_l, which is disjoint from I_k, so P kills them. For l = k, h ↦ h(e) is a bijection H_k → H_k e, and Σ_h c_k(w)(h(e)) ⊗ P(h(e)) = Σ_h ρ(h)λ ⊗ h(P(e)) = S_k(λ ⊗ P(e)); S_k commutes with g because every h ∈ H_k is a G-map.
- **Theorem 3.4 (reconstruction). Correct.** I checked the induction: N_1 = {0} (each orbit O of d-tuples is isomorphic to some I_l, and the (O, ψ)-component of c_l(v) is ψ_*(v|_O)); the u_i are combinations of components since the basis vectors e_i of E_k are linearly independent; Σ_{i,r} μ_{ir} c_k(w_{ir}) = S_k(c_k(v)) = |H_k| c_k(v) by Lemma 1.5; v − w ∈ W^eq ∩ N_k.
- **Corollary 3.6. Correct.** Under (D1), every h ∈ H_k satisfies G_e ⊆ G_{h(e)}, so h(e) = e and h = 1. The orbits with one element form one type, so I_k has two elements for k < N. Lemma 2.1, the hypothesis and Lemma 3.2 (1) give (ii).
- **Remark 3.7. Correct**, with one nit (N3 below): the last sentence refers to Example 5.2 (b), which assumes (AD); [11a], Theorem 3.3, assumes only (D1) and (D2). The claim that x − x' is intrinsically extractable for a twin pair (x, x') and that [11a], Lemma 3.8 (3), then gives the hypothesis of Corollary 3.6 is correct.

## 3. Section 4 of the report (real orbits, Theorem B)

- **(ADpt)** is (AD) of [11a] for Y = {y} and x = b. Correct.
- **Lemma 4.2. Correct.** If y does not define a, then G_y moves some entry a_j; by (ADpt) the orbit {h^(-1)(a_j) : h ∈ G_y} is infinite, so some h ∈ G_y has h^(-1)(a_j) outside the entries of c; then a_j ∉ T = h(c) and G_(T) = h G_c h^(-1) ⊆ h G_y h^(-1) = G_y.
- **Proposition 4.1. Correct.** I checked (b) in detail. For K ∌ k, the entries of t^K are points of D other than a_k and points b''_l with l ≠ k, so π_k(t^K) = t^{K ∪ {k}} by (sw1)–(sw3), whether or not a_k is an entry of t (if it is not, t^{K ∪ {k}} = t^K). Hence π_(K)(t) = t^K, π_(K)(y) = f(t^K), and the terms of P(y) cancel in pairs K, K ∪ {j_y}, because a_{j_y} is not an entry of t. Part (a) is `lem:switch` (3), part (c) is `lem:cogs` (3). The entries of a other than a_{j_y} may lie in T_y; this does no harm. No least supports are used.
- **Proposition 4.3 (converse). Correct.** The three cases of a component (O, p) are complete. Under no algebraicity a bijective G-map h : Q → Q fixes every tuple (the entries of h(b) are fixed by G_b, so they are entries of b), so there is at most one injective component. If there is none, the coefficient of v at e is 0.
- **Theorem 4.4 (Theorem B). Correct.** (AD) gives (ADpt) and, by [11a], Lemma 2.5, (D1); Ramsey gives (AD) by [11a], Lemma 2.3 (checked in the check of [11a]). For an orbit I ≅ Q, Proposition 4.1 and (a) give BLin^eq_F(Q) = Cog_F(Q) ⊆ Cog^ex_F(Q) ⊆ BLin^eq_F(Q), and a bijective G-map preserves "defines". Then Corollary 3.6 applies. The implication is formal once Sections 3 and 4.1 are correct; it does not use no algebraicity.
- **Remark 4.4'. Correct** (the entries of a tuple defined by a d-tuple are entries of the d-tuple, by no algebraicity).
- **Remark 4.5. Correct**, with nit N7 (Section 0): the necessity of (a) holds for the conclusion at all levels 1, …, d together. The example for (b) uses Proposition 8.7 and Remark 8.4, checked in Section 6 below.

**Nit N2 (Section 0, answer 4: "for real orbits the imaginary main step *is* (MS^eq) (Proposition 4.1)").** Proposition 4.1 gives only Cog_F(Q) ⊆ Cog^ex_F(Q) ⊆ BLin^eq_F(Q). So (MS^eq) implies BLin^eq_F(Q) = Cog^ex_F(Q), but the converse needs Cog^ex_F(Q) ⊆ Cog_F(Q), which the report does not prove. The inclusion is true under no algebraicity, by the argument of `lem:minimality`: let u be intrinsically extractable at a ∈ Q, and let V = Cog_F(Q), which is a non-zero equivariant subspace (`lem:switches-exist`). Take v ∈ V with v(a) ≠ 0 and let Y be the set of the other tuples in the support of v. A tuple y ≠ a of Q does not define a (no algebraicity). So some P and g satisfy P(y) = 0 for y ∈ Y and g(P(a)) = u, and then g(P(v)) = v(a) u ∈ V. Hence Cog^ex_F(Q) = Cog_F(Q) under no algebraicity and (ADpt), and the sentence is correct with this addition.

## 4. Section 5 of the report (coordinates)

- **Definition 5.1.** Nit N5: the parenthetical "co(y) is finite: its elements are fixed points of G_y in finitely many orbits" needs that 𝒞 is a union of finitely many G-orbits. This follows from (C3): if two different G-orbits of 𝒞 were isomorphic by ψ, then x and ψ(x) would be distinct elements that define each other. Since there are finitely many types, 𝒞 has finitely many orbits.
- **Example 5.2. Correct.** (a): the least support of a class y is fixed pointwise by G_y (proof of `lem:least-supports-coordinates` (1) (b)), so it lies in co(y). (b): (C2) is (D2) followed by (AD) (a finite G_(Z)-orbit would give G_(Z) ⊆ G_x). (c): see Section 6.1 below. (d): if 𝒞 contains the points and the classes, then (C1) forces co({C, D}) to contain an element z interdefinable with {C, D}, since the only elements of relevant orbits that G_{{C,D}} fixes are the copies of {C, D} and of ⋆; for Z = {z, D} no element defines C, but G_(Z) fixes C, so (C2) fails.
- **Proposition 5.3. Correct**, with nit N4. I checked Steps 1 to 5. Step 2: x_i ∈ Z_0 ⊆ Z'_{k−1} and x_i does not define x_k; π_i(x_i) ∈ π_{{i}}(Z_0) ⊆ Z'_{k−1} for k > i, and it does not define x_k since π_i fixes x_k. Step 3: co(π_(K_<)(y)) ⊆ Z'_{j−1}, and its elements do not define x_j because π_(K_<) fixes x_j; so they lie in Z*_j and π_j fixes π_(K_<)(y) by (C1). Step 4: x'_i ∉ Z'_{i−1} ∪ M(e), and x'_i ∈ Z'_{k−1} for i < k, so the x'_i are distinct and M(e_K) ∩ M(e) = {x_i : i ∉ K} determines K. Step 5 is a correct compactness argument over the finitely many G-orbits on (Ge)^{2^r}.
  - **N4.** In Step 5 the fixed tuple (e_K) is g applied to some tuple (π_(K)(e)) with g ∈ G_e. The element g permutes M(e), but need not fix each x_i. So the description "the free coordinates of e_K are the x_i with i ∉ K and new elements x'_i for i ∈ K" holds after a re-indexing K ↦ σ(K) by the permutation σ that g induces on M(e). The re-indexing does not change u (|σ(K)| = |K|). Under (AD), G_e fixes every free coordinate and no re-indexing is needed.
- **Remarks 5.4–5.6.** Interpretive remarks; I found nothing false. Remark 5.6 is informal (see R2).

## 5. Section 6 of the report (real orbits are not enough)

- **Proposition 6.1 (1). Correct** ([11a], Remark 3.13 and Proposition 4.4, checked in the check of [11a]).
- **Proposition 6.1 (2). Correct**, given Lemma 8.3, Section 8.1 and Proposition 8.6 (checked in Section 6 below).
- **Proposition 6.1 (3). Correct.** Under no algebraicity, (MS^eq) holds on every real orbit of length 1 by (O2) ([11a], Lemma 2.2). So the assumed implication is statement (a) of [11a], Corollary 5.3, which is equivalent to (b) there; and (b), with [11a], Proposition 1.8 (3), gives `conj:ramsey`. The proposition is a correct but formal observation.

## 6. Sections 7 and 8 of the report (the two test structures)

### 6.1 The convexly ordered equivalence relation (Q^2, E, <_lex), d = 2

- **Ramsey property (CITED).** [KPT], Theorem 6.6 and Corollary 6.8. I read both statements and the proof of Theorem 6.6 again in `scratchpad/dl/kpt/kpt.txt`, lines 1324–1386 (Section 10 below). Correct.
- **Proposition 7.1 (1) (the eight types).** Confirmed by an independent program (Section 7 below): 5, 33 and 15 orbitals and 3, 9 and 5 invariant equivalence relations on the points, O_N and O_E; 14 quotients of the orbits of pairs, in 8 isomorphism types, with |J| = 1, 1, 1, 4, 1, 3, 2, 1 for O_N, Y_1, Y_2, A, X2, X, {⋆}, O_E, and all groups H_k trivial. This agrees with [11d], Lemmas 2.3 and 2.5 (proved there by hand).
- **Proposition 7.1 (2). Correct.** The listed sets define the imaginaries, and a point or class outside the list is moved by a second-coordinate move or by a first-coordinate move that fixes the finitely many coordinates of the list. This gives (C1), (C3), and (C2): the coordinates that define a point b are b only, and those that define a class C are C and its points.
- **Lemma 7.2 (rectangles). Correct.** x* < y_2 gives (x', y_2) ∈ B; adding u(x*, y_1) r(x', x*; y_1, y_2) kills (x*, y_1), changes only (x*, y_2), (x', y_1), (x', y_2), and keeps the row and column sums; a row with zero sum has 0 or at least 2 non-zero entries; the lexicographic induction on (x*, number of non-zero entries of row x*) terminates.
- **Proposition 7.1 (3). Correct.** Real orbits: BLin^eq_F(O_E) and BLin^eq_F(O_N) are the vectors with zero row and column sums (all other non-trivial relations are coarser than "same a1"/"same a2", resp. "(a1, [a2])"/"([a1], a2)"); each r(x, x'; y, y') of Lemma 7.2 is the cog of ((x, y), (x', y')), and the orbit of this pair is a duo orbit, since x'' just above x and y'' just above or just below y (in their classes) give a switch of the same order type (`lem:duo-orbit-one-pair`). X: 1 − π kills every y that does not define C, because no coordinate of y has first coordinate r, and (C1). X2: I checked the three cases (y does not define C; y defines C but not D; y defines e). Y_1: the two fibre conditions are the only ones needed (the six invariant relations on Y_1 are equality, "same b", "same ([b], D)", "same [b]", "same D", everything), and the displayed decomposition is correct; each bracket is ± a translate of P(e), since G is transitive on the configurations b < b' in one class and [b] < D < D'.
- **Proposition 7.1 (4), (5). Correct.** (5): E_{O_N} = 0, E_{O_E} = F, E_A = 0 × 0 × F × F (use (b, y) − (b', y) and (x, b) − (x, b') inside one class), E_{()} = 0 × 0; so (x, y) − (x', y') with the two pairs in different classes lies in Ŵ_0 but not in W_0.

### 6.2 (Q, E, <) with n = ω

- **Section 8.1 (d = 1). Correct.** (ADpt) holds for the three sorts; Proposition 4.1 and (O2) give the real orbit; C − C' is intrinsically extractable (a transposition of C and a fresh class that fixes the points of Y outside C, by [11a], Lemma 4.2 (1)).
- **Lemma 8.1. Correct.** (1) and (2) are confirmed by the independent program: 5, 55 and 19 orbitals and 3, 10 and 5 relations, all named as in the report; 15 quotients in 8 types. (3) The program computes the G-maps from O_N and O_E to each quotient (graphs ~ ∘ ρ with ρ ρ^(-1) ⊆ ~): |J| = 1 (O_N), 2 (Y, both from O_N), 2 (X^(2)), 1 (Z), 4 (A), 3 (X), 2 ({⋆}), 1 (O_E). This agrees with the report. (4) The program finds |H| = 2 for X^(2) and |H| = 1 for the other seven types. (5) is clear. The program also computes the order on the types: O_N maps onto all; Y onto X^(2), A, Z, X, {⋆}; X^(2) onto Z, X, {⋆}; A onto X, {⋆}; O_E onto A, X, {⋆}; Z and X onto {⋆}. So the list L of Proposition 8.7 is a linear extension, as claimed.
- **Lemma 8.2. Correct.** I redid the three computations. (1): r = Σ_V α_V ({V, P} − {V, P'}) − s{P, P'}, (∂r)(P') = −2s, and r = Σ_{V ≠ V_0} α_V q(V, P, V_0, P') when s = 0. (2): the same with all signs +; s = Σ(u). (3): −r = Σ_V α_V t(V) uses β_V = α_V (zero row sums); t(V) − t(V_0) = δ(V, P, V_0, P'); and δ(a, b, c, q) − δ(a, b, q, c) − δ(a, c, b, q) = 2(arc(b, c) + arc(c, q) + arc(q, b)). The finite table of Section 9.2 reproduces exactly.
- **Lemma 8.3. Correct.** For O_N, the fibres of (a1, [a2]) and ([a1], a2) are the rows and columns of the blocks B_{C,D} = {(x, y) : x ∈ C, y ∈ D, x < y}, which are the sets B of Lemma 7.2; the duo orbit argument works with switches inside the classes (x'' close to x, y'' close to y, and x'' < y'').
- **Remark 8.4. Correct.** P commutes with the equivariant map ∂, so P(C) + P(D) = P(C) + P(E) = P(D) + P(E) = 0, and 2P(C) = 0.
- **Proposition 8.6 (counterexample in characteristic 2). Correct**, with nit N1. I checked each step.
  - (1): γ_{π(v)}(C, D) = γ_v(π^(-1)(C), π^(-1)(D)), so Φ is G-invariant on K; σ_E is G-invariant.
  - (2): the partial map that fixes T and sends x ↦ y', y ↦ x' is an isomorphism (x, y' have the same cut over T, so have y, x'; C and D contain no point of T; x < y and y' < x'; both pairs are in O_N), so it extends to h ∈ G_(T) ⊆ G_e, and every component of the coefficient of w'' at e is 0 or 1 + 1 = 0. Note that (2) holds for every relevant imaginary orbit I, so (3) does not depend on the list of types of Lemma 8.1.
  - **N1.** The proof says "If Φ(w) = 1, then w + w'' ∈ W_Φ". The proposition is stated for every field of characteristic 2, so Φ(w) can be any c ∈ F. Repair: w − Φ(w) w'' ∈ W_Φ has the same coefficient at e as w (and w − Ψ(w) w'' ∈ W_Ψ).
  - (3): v_0 is w'' for T = ∅; it lies in K with Φ(v_0) = Ψ(v_0) = 1, and its coefficients lie in E^eq_I(K) = E^eq_I(W_Φ) = E^eq_I(W_Ψ).
  - (4): I recomputed the whole table by hand (Section 8.2 below): Φ(g_3) = σ_E(g_3) = 1, Ψ(g_3) = 0, Ψ(u_3) = 1, and every coefficient of u_3 lies in the span of the coefficients of g_3. The table uses the complete list of types and maps of Lemma 8.1, which the independent program confirms. So u_3 ∈ W_3^eq and u_3 ∉ W_Ψ ⊇ W_3.
- **Remark 8.6' (second cyclic example).** I verified it by hand: g ∈ K, Φ(g) = 0, so the subspace generated by g lies in W_Φ; v_1 = (q_1, q_2) + (q_0, q_1) has Φ(v_1) = 1; the coefficients of g span F at O_N, 0 at O_E, Z and {⋆}, F·(1, 1) at X^(2), F·(1, 1, 0) at X, F × F × 0 × 0 at A and F^2 at Y; the coefficients of v_1 lie in these spaces. [11d] (run R5, `oe-instance`) confirms v_1 ∈ W^eq ∩ V_S with its own list of sorts.
- **Proposition 8.7 (characteristic ≠ 2). Correct.** I checked every step of (ii).
  - X: components have sum 0 (Lemma 2.1 with the full relation); 1 − (transposition with a fresh class) kills {⋆} and the other classes.
  - Z: ∂ ζ_*(v) = ([a1]- and [a2]-components of c_X(v)) = 0; P = (1 − π_2)(1 − π_1) kills C, D, the other classes, the other elements of Z and ⋆, and P(e) = q(C, D, C_1, D_1); Lemma 8.2 (1).
  - A: zero class sums ([a1]-component of c_X); π fixes one point in each class involved, so it fixes these classes.
  - X^(2): c_Z(v) = 0 and c_X(v) = 0 give γ_v ∈ Alt_0, and the second component is τ(γ_v) = −γ_v; P kills all points, classes and elements of X^(2) involved other than e, τ(e), and all elements of Z other than {C, D}; σ(Γ) = Γ, so P' = (1 − σ)P also kills {C, D}; σ ∘ P(e) = τ(P(e)) gives P'(e) = δ(C, D, C_1, D_1). The element σ need not fix anything else, since 1 − σ is applied after P. The symmetrisation S_k of Lemma 3.3 and the factor |H|^(-1) = 1/2 of Theorem 3.4 handle the two components.
  - Y: BLin^eq_F(Y) is given by the fibres of b and of ([b], D) (the seven invariant relations on Y are equality, "same b", "same ([b], D)", "same {[b], D}", "same [b]", "same D" and everything); the extraction and the decomposition of Proposition 7.1 (3) work, with D_C any class other than C.
  - O_E, O_N: (ADpt) holds for all eight sorts (for {C, D}: fix one point other than b in C and in D); Lemma 3.2 (1), Proposition 4.1, Lemma 2.1 and Lemma 8.3.
- **Remark 8.8. Correct.** In characteristic 2, (ii) holds at Z because c_⋆(v) = 0 gives Σ ζ_*(v) = 0 (Lemma 8.2 (2)), and (i) fails at X^(2).

## 7. Computations

### 7.1 Reproduction of the program of the report

I ran `experiments/local-coefficients/examples/imaginaries_reconstruction.rs` again (same seeds).

| part of Section 9 | command | result |
|---|---|---|
| 9.1, 9.2, 9.3 and Run 1 | `ATTEMPTS=8 LARGEST=10 ... imaginaries_reconstruction 8` (4.3 seconds) | identical to the report: the relation lists, the table of Lemma 8.2, both counterexamples, and the Run 1 table (396/93/317/79, 396/47/317/79, 396/15/384/12, 252/22/252/0, 252/25/252/0) |
| 9.3 alone | `COUNTEREXAMPLE=1 ...` | identical: Φ(g_3) = 1, Ψ(g_3) = 0, Ψ(u_3) = 1, u_3 ∈ W^eq ∩ V_S of dimension 1, expanded bound of dimension 0; five-point example as stated |
| Run 2 | `ONLY=eq2/eq3/eq5 MAXK=3 MAXS=3 EXPANDED=1 ... 40` | identical: F_2: 154 instances, 3 without certificate, all 3 with expanded bound of dimension 0 < 1 (proved W ≠ W^eq; all three have the generator g_3); F_3: 294, 2, bound = W^eq ∩ V_S; F_5: 294, 4, bound = W^eq ∩ V_S |
| Run 3 | `ONLY=eq3 MAXK=4 MAXS=3 EXPANDED=1 ... 12` (about 15 minutes here) | identical: 182 instances, 9 with W^eq ∩ V_S < Ŵ ∩ V_S, 152 certified, 30 not certified (from 9 different generators); for all 30 the complete expanded bound equals W^eq ∩ V_S |
| extra run (mine), S with up to 4 points | `ONLY=eq3` and `ONLY=eq5`, `MAXK=3 MAXS=4 EXPANDED=1 ATTEMPTS=8 LARGEST=10 ... 10` | F_3: 264 instances, 3 with W^eq ∩ V_S < Ŵ ∩ V_S, 250 certified by windows, 14 not certified; F_5: 264, 10, 257, 7. For all 21 instances without certificate the complete expanded bound equals W^eq ∩ V_S. With Section 7.3, these instances are decided: W ∩ V_S = W^eq ∩ V_S, as Proposition 8.7 predicts |
| extra run (mine), characteristic 2 | `ONLY=eq2 MAXK=3 MAXS=4 EXPANDED=1 ATTEMPTS=8 LARGEST=10 ... 10` | F_2: 264 instances, 13 with W^eq ∩ V_S < Ŵ ∩ V_S, all 264 certified by windows (the random sample does not contain g_3). This is consistent with Proposition 8.6, which claims W ≠ W^eq only for some W |

### 7.2 An independent program

I wrote `experiments/local-coefficients/examples/check11c_relations.rs`. It does not use the library of the crate. A structure on labelled points is a weak order on the labels (equal rank means equal point) with an equivalence relation on the ranks; the convex variant requires the classes to be intervals of the ranks. An orbital is the type of a concatenated pair of tuples, its inverse swaps the two tuples, and the composition of two orbitals is read off from all structures on three tuples (with all identifications). The relations are the closures of single orbitals and all joins. Commands (in `experiments/local-coefficients`): `cargo run --release --example check11c_relations` for the relations, and `PART2=1 cargo run --release --example check11c_relations` for the G-maps (a few seconds each).

Results.

- Sanity: the numbers of structures with k distinct labelled points are k! Bell(k) (1, 4, 30, 360, 6240) and, for convex classes, k! 2^(k−1) (1, 4, 24, 192, 1920).
- (Q, E, <), n = ω: 5, 55, 19 orbitals and 3, 10, 5 invariant equivalence relations on the points, O_N and O_E. Every relation equals one of the named relations of Lemma 8.1 (1); on O_E, "[a1]" and "class" coincide, and "(a1, [a2])" = "a1".
- (Q^2, E, <_lex): 5, 33, 15 orbitals and 3, 9, 5 relations, all named; on O_N, ([a1], [a2]) = {[a1], [a2]}.
- Part 2 computes, for each quotient O/~ of O ∈ {O_N, O_E}, the G-maps from O_N and from O_E to it (graphs ~ ∘ ρ with ρ ∘ ρ^(-1) ⊆ ~; kernel ρ^(-1) ∘ ~ ∘ ρ), the bijective G-maps between quotients, and the G-maps between types. For (Q, E, <): 15 quotients in 8 types, |J| = 1, 2, 4, 2, 3, 1, 2, 1 for O_N, Y, A, X^(2), X, Z, {⋆}, O_E, |H| = 2 for X^(2) and 1 otherwise, and the order of Section 6.2 above. For (Q^2, E, <_lex): 14 quotients in 8 types, |J| = 1, 1, 1, 4, 1, 3, 2, 1 for O_N, Y_1, Y_2, A, X2, X, {⋆}, O_E, and all H trivial.

This confirms Lemma 8.1 (1)–(4), Proposition 7.1 (1) and the list L of Proposition 8.7 independently of the program of the report.

### 7.3 Remark on Section 9.4 of the report

The report says that it did not verify that the age of the expansion (Q, E, <, <') is a Ramsey class (also its open problem 5). This follows from M. Bodirsky, *New Ramsey classes from old*, Electron. J. Combin. 21(2) (2014), #P2.22, Theorem 1.3: if C_1 and C_2 are strong amalgamation classes with the Ramsey property and disjoint finite signatures, then C_1 ∧ C_2 (the finite structures whose reducts lie in C_1 and C_2) has the Ramsey property. Take C_1 = the convexly ordered finite equivalence relations in the signature {E, <'} ([KPT], Corollary 6.8; strong amalgamation since (Q^2, E, <_lex) has no algebraicity) and C_2 = the finite linear orders in {<}. I read the statement and Definition 1.2 in the downloaded text (`scratchpad/agents/dl-bodirsky/bodirsky.txt`, lines 118–131); [11d], Section 3.3, made the same observation. So the bounds of Section 9.4 are exact by [Ev], Theorem 2.8 (read in `scratchpad/dl/evans/evans.txt`, line 508; Remark 2.10 is the statement used for the generators), and in Runs 2 and 3 the instances in odd characteristic without a window certificate are decided: W ∩ V_S = W^eq ∩ V_S. This strengthens the evidence of Section 9.5 for Proposition 8.7; it does not change any status of the report.

## 8. The counterexamples recomputed by hand

### 8.1 W_Φ and v_0 (Proposition 8.6 (3))

Let F be any field of characteristic 2. For v ∈ K = ker c_Z, γ_v is symmetric, and Φ(v) = Σ_{{C,D}} γ_v(C, D) is well defined and G-invariant. The vector v_0 = (x, y) + (y', x') (x, x' ∈ C, y, y' ∈ D, x < y, y' < x') has γ_{v_0}(C, D) = γ_{v_0}(D, C) = 1, so v_0 ∈ K and Φ(v_0) = 1. For every relevant imaginary e with support T, a vector w'' of the same shape far from T has Φ(w'') = 1 and coefficient 0 at e (the automorphism h ∈ G_(T) with h(x, y) = (y', x') pairs the two terms). So for w ∈ K, w − Φ(w) w'' ∈ W_Φ has the coefficient of w at e. Hence E^eq_I(W_Φ) = E^eq_I(K) for every I, and v_0 ∈ K ⊆ W_Φ^eq, v_0 ∉ W_Φ. This argument does not use the list of types.

### 8.2 W_3 and u_3 (Proposition 8.6 (4))

Let P = [p_0] = [p_2], Q = [p_1], R = [s_0], U = [s_1] = [s_2]. The pairs of g_3 are (p_0, p_1) ∈ O_N (P → Q), (p_1, p_2) ∈ O_N (Q → P), (p_0, p_2) ∈ O_E. The pairs of u_3 are (s_0, s_1), (s_0, s_2) ∈ O_N (R → U) and (s_1, s_2) ∈ O_E. Components as in Lemma 8.1 (3); computations over F with 2 = 0.

| type | coefficients of g_3 (all non-zero ones) | span = E^eq(W_3) | coefficients of u_3 | in E? |
|---|---|---|---|---|
| O_N | 1, 1 | F | 1, 1 | yes |
| O_E | 1 | F | 1 | yes |
| {⋆} (Σ O_N, Σ O_E) | (2, 1) = (0, 1) | F (0, 1) | (2, 1) = (0, 1) | yes |
| Z | γ(P,Q) + γ(Q,P) = 0 | 0 | γ(R,U) + γ(U,R) = 2 = 0 | yes |
| X^(2) (γ, τγ) | (1, 1) at (P, Q) and at (Q, P) | F (1, 1) | (2, 0) = 0 at (R, U); 0 at (U, R) | yes |
| X ([a1], [a2] on O_N; O_E) | (1, 1, 1) at P; (1, 1, 0) at Q | ⟨(1, 1, 0), (0, 0, 1)⟩ | (2, 0, 0) = 0 at R; (0, 2, 1) = (0, 0, 1) at U | yes |
| A (a1, a2 on O_N; a1, a2 on O_E) | (1,0,1,0) at p_0; (1,1,0,0) at p_1; (0,1,0,1) at p_2 | rank 3, all of even weight: {x_1 + x_2 + x_3 + x_4 = 0} | (2,0,0,0) = 0 at s_0; (0,1,1,0) at s_1; (0,1,0,1) at s_2 | yes |
| Y (α, β) | (1, 0) at (p_0, Q); (1, 1) at (p_1, P); (0, 1) at (p_2, Q) | F^2 | anything | yes |

So u_3 ∈ W_3^eq. Further, g_3 ∈ K, Φ(g_3) = 1, σ_E(g_3) = 1, so Ψ(g_3) = 0 and W_3 ⊆ W_Ψ; u_3 ∈ K, Φ(u_3) = 0, σ_E(u_3) = 1, so Ψ(u_3) = 1 and u_3 ∉ W_3. This is the table of the report, entry by entry.

## 9. Global checks

I asked whether an argument of the report, unchanged, proves something known to be false.

1. **The non-Ramsey counterexamples A_1, …, A_4** ([04], [02]; no algebraicity, least supports up to length 2, W ≠ Ŵ = W^eq for some W at d = 2). The relevant imaginary orbits are real orbits ([11a], Proposition 1.8 (3)), so (D1) holds. Corollary 3.6 would need BLin^eq_F(Q) = Cog^ex_F(Q) on the real orbits of length ≤ 2. Under no algebraicity Cog^ex_F(Q) ⊆ Cog_F(Q) (Nit N2 above), and BLin^eq_F(Q) = BLin_F(Q) ([11a], Lemma 1.10 (3)); by `thm:criterion`, BLin_F(Q) ≠ Cog_F(Q) for some such Q. So the hypothesis of Corollary 3.6 fails, and so does hypothesis (a) of Theorem B. For Theorem 3.4 with any list, (i) holds (all H_k are trivial), so (ii) must fail at some k; this agrees with the fact that an L-extractable vector of a real orbit lies in every non-zero equivariant subspace of Lin_F Q (the argument of N2), so Cog^L_F(Q) ⊆ Cog_F(Q). No contradiction.
2. **(Q, E, <) with 3 dense classes** (W_T ≠ W_T^eq at d = 1). (D1) holds, but Cog^ex_F(X) = Cog^L_F(X) = 0 for the sort X of the three classes: if P kills C_2, C_3 and ⋆, then P(⋆) = ε(P)⋆ gives ε(P) = 0 for the augmentation ε, and P(C_1) = ε(P)(C_1 + C_2 + C_3) − P(C_2) − P(C_3) = 0. So Corollary 3.6 and Theorem 3.4 (with any list) do not apply; (AD) fails, so Theorem B does not apply; the moves of Proposition 8.7 need fresh classes, which do not exist. The same holds at d = 2.
3. **(Q, E, <) with n = ω, d = 2, characteristic 2** (Proposition 8.6). Every list contains the type X^(2), with |H| = 2, so (i) of Theorem 3.4 fails for every list; (D1) fails, so Corollary 3.6 does not apply; (AD) fails, so Theorem B does not apply; Lemma 8.2 (1) and (3) need characteristic ≠ 2 (the triangle, and the functional "number of edges modulo 2" on Alt_0, which is Φ). So the positive results of the report and its counterexample are consistent.
4. **(Q, E, <) with n = 2, d = 1** ([11a]: W = W^eq for all W and every field; (D1) fails). Theorem 3.4 with the list (A, X, {⋆}) applies when the characteristic is not 2 (|H_X| = 2; C − C' is L-extractable with the swap of the two classes) and gives the known result; in characteristic 2 it does not apply. Consistent.
5. **(Q^2, E, <_lex), d = 2.** The mechanism of Proposition 8.6 does not exist there: every pair of O_N has [a1] < [a2], so c_{X2}(v) = γ_v and "Φ" vanishes on its kernel. This agrees with Proposition 7.1 (4) and with [11d], Theorem 2.9 (a different proof of the same statement).
6. **Ramsey structures with least supports** (Chapter 4 of the note). There every relevant imaginary orbit is a real orbit, so (b) of Theorem B is empty, and (a) is the main step of Chapter 4 over S = ∅ ([11a], Lemma 1.10 (3)). Theorem B then gives W = W^eq = Ŵ, which is `cor:ramsey-main`. Consistent.
7. **[11a], Corollary 5.3.** Proposition 6.1 (3) and Theorem B agree with it: at d = 1 under Ramsey and no algebraicity, (a) of Theorem B always holds by (O2), so the open question (a) of [11a], Corollary 5.3, is reduced to hypothesis (b) on the sorts.

No argument of the report proves a known false statement.

## 10. Citations

- [KPT], Theorem 6.4 (the age of (Q, E, <) with infinitely many dense classes is not a Ramsey class), Theorem 6.6 and its proof (Aut(Q^2, E, <_lex) ≅ Aut(Q, <) ⋉ Aut(Q, <)^Q, extremely amenable) and Corollary 6.8 (Ramsey property of the convexly ordered equivalence relations): read in `scratchpad/dl/kpt/kpt.txt`, lines 1302–1386. Correct.
- [Ev], Theorem 2.8 and Remark 2.10: read in `scratchpad/dl/evans/evans.txt`, lines 508–600. The report uses them only in its Section 9 (COMPUTED). Correct.
- [11a], Lemmas 1.6, 1.7, 2.2, 2.3, 2.4, 2.5, 2.6, 3.4, 3.8, 4.2, Propositions 1.8, 4.4, Corollary 5.3, Remark 3.13: used as stated. These places were checked in `proof/11a-imaginaries-d1-check.md`. Its error E1 concerns the first sentence of [11a], Proposition 4.3 (the final list of subspaces there is correct), and its error E2 a sentence after [11a], Lemma 2.3; the report depends on neither.
- The note: `defn:switch`, `lem:switch`, `defn:duo-orbit`, `lem:duo-orbit-one-pair`, `lem:cogs`, `lem:extraction`, `lem:switches-exist`, `lem:least-supports-coordinates`: used as stated.
