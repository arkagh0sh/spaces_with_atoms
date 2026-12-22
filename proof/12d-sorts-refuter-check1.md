# 12d-check1. Referee check of `proof/12d-sorts-refuter.md` (line-by-line correctness)

**Object of the check.** The report [12d] = `proof/12d-sorts-refuter.md` (Strategy D for Problem 5.2 of [11]) and its program `experiments/local-coefficients/examples/refute12d.rs`. Definitions: [11] = `proof/11-imaginaries.md`, Section 2; [11c] = `proof/11c-imaginaries-reconstruction.md`, Definitions 1.2 and 3.1, Corollary 3.6, Definition 5.1, Proposition 5.3; `defn:local-coefficients` of `experiment.tex`. Sources read for the citations: [Ev] (Corollary 1.5, the definition of "support", and the sentence "being a sort in M^eq is the same thing as being a finite union of G-orbits on M^eq") and [EHN] (Definition 1.1, the definition of free amalgamation, Theorem 1.3), both in the scratchpad copies.

**Lens.** Line-by-line correctness: every step against the exact definitions, quantifier order, what each object depends on, every use of an earlier result against its hypotheses, degenerate cases.

**Status marks.** As in [12d]. My verdicts: *correct*; *correct after repair* (a local repair, given here); *gap* (a step is missing and I could not fill it); *wrong*; *not checked*.

**Status of this file.** Finished (one run). Program written for this check: `experiments/local-coefficients/examples/check12d_grids.rs` (Section 7).

---

## 0. Result

**No claim of [12d] marked PROVED is wrong, and I found no fatal error.** All proofs of Sections 1 to 4 of [12d] hold as written, up to one small gap (G1) and some wording. The computations reproduce exactly, and an independent program confirms the grid constructions, including cases that the program of [12d] does not test.

There is one error of identification (E1), which changes the scope of the main new result but not its proof.

- **E1 (scope of Section 3).** The structure 𝔹 of [12d] Definition 3.1 is a generic *partial* equivalence relation on 2-sets: F(x, y) = ∅ is allowed, and the 2-sets with F = ∅ form a fifth orbit Q_0 of 2-sets in no class. The structure of [12a] Remark 4.4 has a generic equivalence relation on *all* increasing pairs. These are different structures. The total version is not a free amalgamation class (a free amalgam leaves the cross pairs in no class), so [EHN] Theorem 1.3 does not give its Ramsey property, and the proofs of [12d] Section 3 use F = ∅ in an essential way (twin pairs with F(x^0, x^1) = ∅, the intermediate points of the spanning arguments, the one-orbit claims for rectangles with F(p, p') = ∅). So the sentences "𝔹 is ... the structure of [12a] Remark 4.4 with a Ramsey expansion" ([12d] §3.1), "a generic equivalence relation on the 2-sets" (§0, item 3) and "I settled the test case named as the natural next candidate in [12a] Rem. 4.4" (summary) are wrong as stated. Repair: call 𝔹 "a generic equivalence relation on a generic set of 2-sets (a free-amalgamation variant of the structure of [12a] Remark 4.4)", and keep the total version of [12a] Remark 4.4 as OPEN. The theorems about 𝔹 itself stay correct.

**Verdicts on the new claims.**

| # | claim of [12d] | [12d] status | verdict |
|---|---|---|---|
| 1 | Lemma 1.1: Ext(e) = ∩_Y U_Y(e) is a G-invariant subspace equal to Cog^ex_F(X) | PROVED (not new) | correct |
| 2 | Lemma 1.2 (lifting from copies) | PROVED | correct |
| 3 | Lemma 1.3: a certificate f_0 vanishes on Cog^ex_F(X) | PROVED | correct |
| 4 | Proposition 1.4: for a Ramsey age, u ∉ Cog^ex_F(X) iff some G_(supp u)-invariant certificate has f_0(u) ≠ 0 | PROVED ([Ev] CITED) | correct; the citation matches [Ev] |
| 5 | Example 1.5: certificates for the known counterexamples; Cog^ex_F = 0 on the classes of (Q, E, <), n = ω, d = 2, in every characteristic | PROVED | correct (strengthens [11c] Rem. 8.4 and [11] row 61) |
| 6 | Lemma 2.1 (special corner) | PROVED; COMPUTED | correct; the computation tests a consequence (N2) |
| 7 | Proposition 2.2 (special-corner criterion) | PROVED | correct |
| 8 | Lemmas 3.2, 3.3: 𝔹 homogeneous, 5 relations, Ramsey age, no algebraicity; free moves and chain lemma | PROVED ([EHN] CITED) | correct after repair (E1: the name and the identification with [12a] Rem. 4.4) |
| 9 | Lemma 3.4, Corollary 3.5: subgroups above G_a, G_{ab}; the level-2 relevant orbits and their invariant relations | PROVED | correct after repair (G1, N3) |
| 10 | Proposition 3.6: BLin^eq = Cog^ex on the classes K | PROVED; COMPUTED | correct |
| 11 | Propositions 3.7, 3.8: flags; points and the four orbits of 2-sets | PROVED; COMPUTED | correct |
| 12 | Theorem 3.9, Corollary 3.10: W = W^eq at d ≤ 2 for 𝔹; W ≠ Ŵ for some W at d = 2; Problem 5.2 for 𝔹_2[Q] (conditional on [11] Rem. 3.8) | PROVED | correct (the last part is correctly stated as conditional) |
| 13 | Proposition 4.1: two independent generic equivalence relations, d = 1 | PROVED ([EHN] CITED) | correct |
| 14 | Remark 4.2: trivial intersection gives algebraicity | PROVED | correct |
| 15 | Lemma 4.3: rigidity blocks the special corner; real 2-sets; tree nodes with leaves in two cones | PROVED | correct |
| 16 | Remark 4.4: tree nodes with three branches | OPEN | agreed OPEN; the computation P(n) = n − n_3 in the sketch is right under the stated fixing properties, which are not proved |
| 17 | Remark 4.5: sort with a total invariant quasigroup and an affine quotient | OPEN | agreed OPEN (discussion only) |
| 18 | Section 6: computations | COMPUTED | reproduced exactly; independently confirmed (Section 7) |
| 19 | Problem 5.2 in general | OPEN | agreed OPEN |

**Global check ("does it prove too much?").** No. The general results (Lemmas 1.1 to 1.3, 2.1, Proposition 2.2) only give inclusions in Cog^ex or obstructions to it, and they agree with the counterexamples of [11] §4 (Example 1.5 even explains them). Proposition 1.4 uses the Ramsey property through [Ev]. The positive results concern two free amalgamation classes with no algebraicity (𝔹 and 𝔸_2), and every construction there creates new classes, rows or columns by free amalgamation; none of this is possible for the finite sort of (Q, E, <) with 3 ≤ n < ω classes, and for n = ω at d = 2 the certificate of Example 1.5 (2) shows directly that no construction can work there (Section 6).

---

## 1. Method

I read [11] completely, [12d] completely, [11c] Sections 1 to 3 and 5, [12a] Remark 4.4, the cited statements in [Ev] and [EHN], and `defn:local-coefficients` of the note. I checked every proof of [12d] line by line (Sections 2 to 5 below). I reran all commands of [12d] Section 6 and wrote an independent program for the grids of [12d] Section 3 (Section 7 below).

---

## 2. Section 1 of [12d]: extraction and certificates

**Lemma 1.1. Correct.** The operators that kill Y_e form a subspace of F[G], stable under left multiplication by G; so U_Y(e) is a G-invariant subspace, and u is intrinsically extractable at e if and only if u ∈ U_Y(e) for every finite Y ⊆ 𝔖_d (Definition 2.5 of [11] asks for P and g with g(P(e)) = u; gP kills Y_e as well). I checked U_Y(h(e)) = U_{h^(-1)Y}(e): if P kills Y_{h(e)} and z ∈ h^(-1)Y does not define e, then hz does not define h(e), so (Ph)(z) = 0, and (Ph)(e) = P(h(e)); the converse is the same with h^(-1). Since X is one G-orbit, Cog^ex_F(X) = Ext(e).

**Lemma 1.2. Correct.** P(y) = Σ_v (Σ_{g_i(y) = v} w_i) v. The hypothesis "D contains a support of every y ∈ Y" is not used in the proof; it only explains why a value is determined by the copy g_i(D).

**Lemma 1.3. Correct.** u ∈ Ext(e) ⊆ U_Y(e) gives u = P(e) with P(y) = 0 for all y ∈ Y (all of Y is killed by hypothesis). Then f_0(u) = Σ_y f_y(P(y)) = 0 with the linear extensions. The set Y must lie in 𝔖_d; this holds in all uses.

**Proposition 1.4. Correct.** The proof applies [Ev] Corollary 1.5 to the cyclic submodule V = F[G]z of FW, z = e + y_1 + … + y_n. I checked the three points where the citation could fail.
- *Support.* In [Ev] the support of x ∈ FW is the finite set {w : α_w ≠ 0} ⊆ W. So S = supp(u) ⊆ X, and G_(S) is the pointwise stabiliser of a finite set of imaginaries, as [12d] says.
- *Sort.* [Ev] §1.3: "Up to interdefinability, M^eq is closed under finite unions of sorts. So being a sort in M^eq is the same thing as being a finite union of G-orbits on M^eq." The disjoint union W of X and of separate copies W_i of the orbits G·y_i is a G-set with finitely many orbits; isomorphic copies of an orbit exist in M^eq (double the tuples). So W is a sort in the sense of [Ev].
- *Ramsey structure.* A is homogeneous with a Ramsey age, so it is an ω-categorical Ramsey structure in the sense of [Ev]; no constants are added, so the repair of [11] row 25 is not needed here.

Then u ∈ V if and only if u ∈ U_Y(e), since the summands of FW are disjoint; f = (f_0, −f_{y_i}) gives the certificate. The proposition does not use no algebraicity. The sentence after it ("Problem 5.2 fails at X if and only if some G_S-invariant certificate does not vanish on BLin^eq_F(X) ∩ Lin_F S") follows with Lemma 1.3. The finiteness remark is right: the identity f_0(g e) = Σ f_y(g y_i) is one linear equation for each G_S-orbit on the G-orbit of (e, y_1, …, y_n), and there are finitely many.

**Example 1.5. Correct.**
1. Three classes, d = 1: G acts on the classes as Sym(3), so C', C'' and ⋆ do not define C; exactly one of g(C), g(C'), g(C'') is C_0, so 1_{C_0}(g C) = 1 − 1_{C_0}(g C') − 1_{C_0}(g C''). Not new ([11c-c] §9, item 2).
2. n = ω, d = 2: D and {C, D} are relevant imaginaries at level 2 (quotients of the orbits of 2-sets in one class and in two classes). D does not define C (infinitely many classes). {C, D} does not define C: an automorphism that maps x < y (x ∈ C, y ∈ D) to x' < y' (x' ∈ D, y' ∈ C) exists by homogeneity and swaps C and D. In operator form the certificate says: the G-map ∂ : {C_1, C_2} ↦ C_1 + C_2 commutes with P, so P({C, D}) = 0 and P(D) = 0 give P(C) = 0. This holds over every field. So Cog^ex_F(X) = 0 in characteristic 2 as well. This is new and correct; it strengthens [11c] Remark 8.4 and [11] row 61 (which kill {C, D}, {C, E}, {D, E} only, and need 2 invertible). It does not conflict with [11c] Proposition 8.6 or 8.7: Corollary 3.6 of [11c] is only a sufficient condition.

---

## 3. Section 2 of [12d]: the special corner

**Lemma 2.1. Correct.** A function on S that depends only on T is g(ε|_T) for a function g on {0, 1}^T, and g is a multilinear polynomial with monomials Π_{v ∈ V} ε_v, V ⊆ T. So a sum h of such functions is Σ_{V ∈ ↓𝒯} d_V Π_{v ∈ V} ε_v. If h = δ_{1_M} on S, then 0 = h(1_U) = Σ_{V ⊆ U} d_V for U ∈ ↓𝒯 (here 1_U ≠ 1_M, since M ∉ ↓𝒯), and induction on |U| gives d_U = 0; so h(1_M) = 0. Degenerate case 𝒯 = ∅: the empty sum is 0 ≠ δ_{1_M}, also true. The duality step is finite-dimensional linear algebra in F^S. No condition on the characteristic is used.

**Proposition 2.2. Correct.** For a killed y, the set of U with g_U(y) = v is a union of sets {U : U ∩ T_y = τ}, and 1_U restricted to T_y is 1_{U ∩ T_y}; so each sum vanishes by the marginal condition at T_y ∈ 𝒯. Then Σ_U w_U = 0, and P(e) = w_M (e** − e*). *Nit N1:* the condition ∅ ∈ 𝒯 is not needed when 𝒯 ≠ ∅, since the marginals at any T ∈ 𝒯 already sum to Σ_U w_U.

*Remark.* For Γ = {one pair {x, y}} and D = {x, y}, the solution is w = (1, −1, −1, 1) on the corners ∅, {x}, {y}, D, and the vector is (1 − π_x)(1 − π_y)(k) = c' − k. So in the smallest case the special corner is a switch of the two points; in general it differs from a switch, since the faces of 𝒯 may contain several points.

---

## 4. Section 3 of [12d]: the structure 𝔹

### 4.1 Definition 3.1 and the identification (error E1)

Definition 3.1 says that F(x, y) has *at most* one element. So 𝔹 is a generic partial equivalence relation on 2-sets, and its 2-sets fall into four orbits: Q_0 (F = ∅) and Q_low, Q_mid, Q_high. [12a] Remark 4.4 (and the README of the crate) speak of a generic equivalence relation on *all* increasing pairs; there every pair has a class. See E1 in Section 0 for the consequences. The free-amalgamation version is the natural one for [EHN], so 𝔹 is a reasonable test case; but it is not the case named in [12a].

### 4.2 Lemma 3.2. Correct after repair (E1 only)

- (1) The free amalgam keeps F on each side and puts F = ∅ on cross pairs; the axioms hold; [EHN] Definition 1.1 asks for hereditary, joint embedding and free amalgams, and the quoted Theorem 1.3 is verbatim. Correct.
- (2) Fraïssé for a locally finite class with set-valued functions (cl(Z) = Z ∪ F(Z × Z) is finite). Correct.
- (3) σ̂ is well defined and injective by E, onto K since every class is F(x, y) (extension property), and order preserving by <, Lt, Pc and ¬Pc ∧ Df (a point is never equal to a class). Correct.
- (4) Homogeneity: p̂ is an isomorphism of closures. Ramsey transfer: a copy A' of A_0 in C_0 has cl(A') ⊆ C_1 because C_1 is closed in M; a copy A'' of A_1 in C_1 is closed and every class of A'' is an F-value of points of A'' (this holds in A_1 = cl(A_0) and is preserved by isomorphism), so A'' = cl(points of A''); inclusion is respected. Correct.

### 4.3 Lemma 3.3. Correct

- (1) The m copies of x are distinct (strong amalgamation) and have the type of x over C (homogeneity). For points Z, G_Z = G_{cl(Z)} and cl(Z) contains no other point. Correct.
- (2) I checked that (y, w) ∈ ρ: cl(C ∪ {y, w}) = C ∪ {y, w, k_1} with the prescribed order and F-values, which is isomorphic to cl(C ∪ {x, x'}) over C; homogeneity gives (y, w) ∈ G_C(x, x'). The prescribed places of k_1 and k_2 are cuts of the subsets C ∪ {y, w} and C ∪ {w, z}; each corresponds to a non-empty interval of the full finite order, so a linear order exists. If ρ prescribes F(x, x') = c ∈ C, then F(y, w) = F(w, z) = c is allowed (a class may contain many pairs). If x is a class, the type of a pair is the order only. Correct.

### 4.4 Lemma 3.4. Correct

I checked every step.
- *Step 0.* For y = h(x), h ∈ H: G_{C' ∪ {y}} = h G_C h^(-1) ⊆ H. The successors of y in ρ form the G_{C' ∪ {y}}-orbit of hh_0(x): if g ∈ G_{C'} and g(x) = y, then h^(-1) g ∈ G_C. The predecessors form the orbit of hh_0^(-1)(x). So H·x is closed under ρ ∪ ρ^(-1), and Lemma 3.3 (2) applies to C' (a substructure in every use: ∅, {a}, {k}, {a, k}, {b, k}, {r}, {c}, {r, c}).
- *Matching.* If h moves a, it moves b (else h ∈ H ∩ G_b, which fixes a). Case h(b) ≠ a: h(b) ∉ cl{a, b, h(a)}, and h^(-1) g h ∈ H ∩ G_a moves b. Case h(b) = a: then h(a) ∉ {a, b} (by the order), and h^(-1) g h ∈ H ∩ G_b moves a. Correct.
- (1), (2): correct.
- (3) Case 1: H ∩ G_a ⊆ G_{ak} since H ⊆ G_k, so Step 0 applies with C' = {a, k}. Correct. Case 2, first claim: h(b) ≠ b since F(a, h(b)) = k' ≠ k; h(b) ∉ {a, b, k, k'}; h^(-1) g h ∈ H ∩ G_{ak} moves b; then two applications of Step 0. Correct. Bullet "H ∩ G_k ⊇ G_{ak}": if k = F(a, h(a)), then F(a, h^(-1)(a)) = h^(-1)(k) ≠ k; C = cl{a, h(a), h(k)} does not contain k; g ∈ h G_{ak} h^(-1) ⊆ H fixes a and moves k. Correct. Bullet "H ∩ G_k = G_{ab}": correct.

### 4.5 Corollary 3.5. Correct after repair (gap G1, nits N3, N7)

The four orbits of 2-sets and the correspondence "relations on G/G_e ↔ subgroups between G_e and G" are right; for 2-sets the setwise and the pointwise stabiliser agree (the order). "y defines y' iff Z_{y'} ⊆ Z_y" is right, since each Z_y is closed and Lemma 3.3 (1) applies.

*Gap G1 (small).* The proof says that Lemma 3.4 lists the subgroups above G_e for every listed orbit. This is true for P (part 1), Q_0 (part 2) and Q_T (part 3). For K it needs Step 0 with C' = ∅, C = {k} (the chain lemma for a class): a subgroup above G_k is G_k or G. For the flags, the subgroups above G_{ak} are the members of the list of part 3 that contain G_{ak}: G_{ak}, G_a, G_k, G. With these two lines the corollary is complete.

*Nit N7.* The list of relations "other than equality" omits the full relation on J_<, J_>, Q_0 and Q_T; the BLin^eq descriptions are right anyway, since the full sums are sums of the finer ones.

### 4.6 Setting of §3.3

"Support in D" must be read as "a finite set of points that defines y" (for a point a ∈ D, a support in the sense of [11c] Remark 1.2' (d) is a 2-set, which need not lie in D). With this reading Y ⊆ Y^+, Y^+ is finite (fixed points of G_D in finitely many orbits), and the killed coordinates are exactly the y with Z_y ⊆ cl(D) and Z_e ⊄ Z_y, since G_D = G_{cl(D)}. The list of the forms of Z_y is complete. The grid contains cl(D) as a substructure (for flags with k ∉ cl(D): cl(D) ∪ {k}, which is closed), so the extension property embeds it over cl(D). For a corner, "x^1 directly after x^0" and "c' directly after k" give the same order type: if x < k then x^1 < k < c', and if x > k then x^1 > x > c'.

### 4.7 Proposition 3.6. Correct

Case Γ = ∅: k − h(k) with h ∈ G_{cl(D)}. Case Γ ≠ ∅: ↓𝒯 = 𝒯 (𝒯 is closed under subsets); for U ∈ 𝒯 no pair of Γ lies in U, so every pair of Γ is in k, and cl(D_U) ≅ cl(D) with k ↦ k; in D_D every pair of Γ is in c', and k ∉ cl(D_D). The killed coordinates are ∅, a point, a class ℓ ≠ k (fixed by every corner map), a flag (x, ℓ) with ℓ ≠ k, or cl{x, y} with {x, y} ∉ Γ (whose class does not change); the sets T_y are in 𝒯, and the value at the special corner D_D equals the value at the face U = M ∩ T_y. Flags (x, k) and 2-sets of Γ define k and are not killed. Spanning: pairs k_1 < k_2 of classes form one orbit (closure {k_1, k_2}). Correct.

### 4.8 Proposition 3.7. Correct

Case k ∉ cl(D): every coordinate defined by D is killed and does not involve k; for each α the two corners have weights summing to 0. Case k ∈ cl(D): I checked the F-values at every corner: in C(α, {r}) the pairs {r, y} ∈ Γ have F(r^1, y^0) = k, and {a, r} ∉ Γ; in C(α, M') every pair of Γ is in c'. Lemma 2.1 applies with N = R ∪ {β}, 𝒯 = {∅} ∪ {{r}}, and M' ∉ ↓𝒯 in both subcases (N_a ≠ ∅, or N_a = ∅ and then Γ ⊆ binom(R, 2), so |R| ≥ 2). Killed coordinates without a cancel in α; those with a are {a}, (a, ℓ) with ℓ ≠ k, or cl{a, r} with r ∈ R, and their weight sums are (−1)^α times Σ z or a marginal of z. The image is z(M') times a rectangle R(a^0, a^1; k, c') up to sign, with a^1 < k (a^1 is directly after a < k). Spanning: the identity v = Σ v(p, q) R(p, p_0; q, q_0) uses the zero row and column sums; the replacement R(p, p_0; q, q_0) = R(p, p''; q, q_0) − R(p_0, p''; q, q_0) is an identity; all 4-tuples p < p' < q < q' with F(p, p') = ∅ form one orbit. For J_> the mirror argument works (p_0 above the support, q_0 below it). Correct.

### 4.9 Proposition 3.8. Correct

A killed coordinate of e = {a, b} cannot contain both a and b, since a substructure that contains a and b contains cl{a, b} = Z_e; so its value depends on at most one of α, β. Spanning: I checked that the auxiliary points b*, a_0, a'', b'' exist by the extension property with the required F-values (k on the cross pairs, ∅ on the rows and on the columns) and in the place required by T; the identity R(p, p'; q, q') = R(p, p'; q, q'') − R(p, p'; q', q'') holds; the final rectangles have max(rows) < min(columns), all cross pairs in k, and the place of k fixed by T, so they form one orbit, the orbit of the switch rectangle. Correct.

### 4.10 Theorem 3.9 and Corollary 3.10. Correct

- Theorem 3.9. The orbits of 𝔖_2 are isomorphic to those of Corollary 3.5, and BLin^eq and Cog^ex are transported by bijective G-maps (they preserve "defines" and the invariant relations). At level 1 the sorts are P and ⋆ (Lemma 3.4 (1)). (D1) holds; it even holds directly, since y defines y' iff Z_{y'} ⊆ Z_y and Z_y determines y inside its orbit. [11c] Corollary 3.6 applies.
- Corollary 3.10 (1). I recomputed every local coefficient with `defn:local-coefficients`. At the orbit of points, I_2 has 8 slots (four orbits O, two positions); v has the entries ±1 at the slots (Q_mid, ι_1) at a, a' and (Q_mid, ι_2) at b, b', and so does w at a, a'', b, b''; at the orbits of 2-sets v and w take the values ±1 on Q_mid; the totals vanish. So v ∈ Ŵ \ W. Correct.
- Corollary 3.10 (2). Correctly stated as conditional on the unchecked claim of [11] Remark 3.8. On the orbits of points of 𝔹_2[Q], (O2) gives BLin^eq = Cog and [11c] Proposition 4.1 (under (ADpt), from the Ramsey age) gives Cog ⊆ Cog^ex. The phrase "whose sort K has no coordinates" is true in a strong form: for 𝔹_2[Q] at d = 1 no coordinate set exists at all, since (C1) forces an element interdefinable with each point x of 𝔹 and with each class k into 𝒞, and then (C2) fails for k and Z = {x, y} with F(x, y) = k.

### 4.11 Remark 3.11

(1) *Nit N3.* "k defines only k and ⋆" should read "k defines only the elements interdefinable with k, and ⋆": 𝔖_2 contains three orbits isomorphic to K (the quotients of Q_low, Q_mid, Q_high). The argument is unchanged. The claim that the sides of [12a] Proposition 1.9 do not exist is taken from [12a] Remark 4.4, which concerns the total version (E1); the reason given there (two points of one G_e-orbit define e together, one does not) holds in 𝔹 as well. Not checked further ([12a] is under separate check).
(2), (3): correct.

---

## 5. Section 4 of [12d]

**Proposition 4.1. Correct.** (1) Unary functions never meet both sides of a free amalgam, so 𝒦_2 is a free amalgamation class; the relations u(x) < v(y) (u, v ∈ {id, ρ, γ}, also with x = y) and E_1, E_2 determine the closure, so 𝔸_2 is homogeneous with finitely many relations. I checked the subgroup argument: in the case "H fixes r and moves c", h^(-1) g h fixes r (all of H does) and c, and moves x, so H ∩ G_{rc} = G_{rc}, and Step 0 with C' = {r}, C = {r, c} gives H = G_r; the last case is the matching argument for rows and columns. (2) Six orbits of points (order types of {x, r, c}); quotients as listed; two cells are conjugate iff their order agrees. (3) (C1) to (C3) hold for 𝒞 = points ∪ rows ∪ columns: the elements of 𝒞 that define a row r are r and the points of r, so if none is in Z then r ∉ cl(Z); only x defines a point x. [11c] Proposition 5.3 gives x − x' with x' in the cell of x and in the orbit of x (π_1 fixes r and c, which do not define x), r − r', c − c', and a rectangle of cells in the orbit of (r, c). In each case the pairs or 4-tuples of the spanning argument form one orbit up to sign: for points, x and x' lie in the same interval of {r, c}; for cells, max(r, r') < min(c, c'). Correct.

**Remark 4.2. Correct.** [x]_{E_1} ∩ [y]_{E_2} has at most one element, so it is {z}, and {x, y} defines z ∉ {x, y}.

**Lemma 4.3. Correct.** Replacing g_U by g_∅^(-1) g_U keeps (a) and (b) (since ∅ ∈ ↓𝒯), and M ∩ T_i ∈ ↓𝒯 gives h_i = g_{M ∩ T_i} ∈ G_e with g_M(y_i) = h_i(y_i). Examples (1) and (3) are right: in (3), G_n preserves the order of the finitely many cones at n, so it fixes each cone, and the meet of leaves in two cones of n is n. The trivial family in the parenthesis (D defines no node n when its leaves lie in one cone) needs only one g ∈ G_D that moves n; (AD) gives it.

**Remark 4.4 (OPEN).** Agreed. Given the stated fixing properties of π_1, π_2, π_3, the computation P(n) = n − n_3 is right: (1 − π_2)(n − n_1) = n − n_2 since π_2 fixes n_1, and (1 − π_3)(n − n_2) = n − n_3 since π_3 fixes n_2. The fixing properties themselves (for example that π_2 fixes n_1 because it fixes leaves of two cones of n_1) and the case of an empty L_i are not proved, as the report says.

**Remark 4.5 (OPEN, discussion).** Agreed. *Nit N5:* the sentence "group-like certificates are excluded by finite homogeneity" (Remark 4.5, §7 item 1) rests on [11d] Corollary 4.3, which is unchecked and uses Macpherson read in the abstract only ([11] row 14); and a certificate with a finite affine quotient is not an invariant group structure on the sort. The sentence should be weakened to a heuristic.

---

## 6. Global check against the counterexamples

- *(Q, E, <), 3 ≤ n < ω, d = 1.* Example 1.5 (1) is a correct certificate. So no family as in Proposition 2.2 exists for the sort of classes: it would give a non-zero extractable vector, against Lemma 1.3. The constructions of [12d] Section 3 need new classes by free amalgamation, which this structure does not have.
- *(Q, E, <), n = ω, d = 2.* Example 1.5 (2) shows Cog^ex_F(X) = 0 on the classes in every characteristic. So, for the same reason, no special-corner family exists there for a set Y that contains D and {C, D}. 𝔹 has no relevant sort of unordered pairs of classes, since its classes are ordered and (D1) holds.
- *A_1.* Not used. Proposition 1.4 needs the Ramsey property; Lemmas 1.3, 2.1 and Proposition 2.2 hold everywhere but give only inclusions.
- *[11] §4.5 (C-relation).* Lemma 4.3 (3) agrees with it.
- *Where the Ramsey property is used.* In Proposition 1.4 ([Ev]). In Theorem 3.9 and Proposition 4.1 it is used only through (D1), which holds directly for 𝔹 and 𝔸_2 (Section 4.10). So the positive results of Section 3 do not depend on the Ramsey property; they depend on free amalgamation. The report says this correctly (§5, last item).

---

## 7. Computations

**Reproduction (COMPUTED).** Built with `cargo build --release --example refute12d` in `experiments/local-coefficients`. Every number of [12d] §6 agrees: `mobius 4/5/6` (63, 1023, 32 767 graphs; no failure over F_2, F_3, and Q for n ≤ 5), `complexes 6 2000 1` (1894 complexes, no failure), `classgrid 1000 7 11` (1000/1000), `sorts 2000 8 7` (class 2000, flag 996, pair 2000, point 2000, all corners copies, all in the image over F_2, F_3, Q), `sorts 2000 7 8` (class 2000, flag 1008, pair 2000, point 2000), `controls 1000 7 3` (1000/1000 and 1000/1000), `control3 300 1` (300/300 and 300/300). Each run takes at most 3 seconds.

I read the program. Its killed coordinates follow Corollary 3.5 (points, 2-sets of D, classes, all flags (x, ℓ) with x ∈ D and ℓ an F-value), and its copy test compares the interleaving of points and classes, the table of F and the place of the class of e. *Nit N2.* (a) `mobius` and `complexes` use as corners all independent sets of Γ (respectively all faces of the complex), a superset of ↓𝒯 ∪ {M}. Lemma 2.1 implies these statements by restriction, but they do not test Lemma 2.1 in its exact form. (b) `sorts` tests only flags with the point below the class, only k ∈ cl(D), and only Γ ≠ ∅.

**Independent program (COMPUTED).** `experiments/local-coefficients/examples/check12d_grids.rs` (written for this check, no code shared with `refute12d.rs`). For a random configuration it builds the grid, and for every corner it builds the map φ from cl(D) (and from the class of e when it is not in cl(D)) to the grid and checks that φ is an isomorphism onto its image (F-values, undefined pairs, order of all elements). The killed coordinates are all sets Z_y ⊆ cl(D) of the forms of Corollary 3.5 with Z_e ⊄ Z_y; the value of y at a corner is φ(Z_y). It solves the system of Lemma 1.2 over F_2, F_3 and Q and tests whether the expected vector lies in the image. Command: `target/release/examples/check12d_grids TRIALS MAXPOINTS SEED`.

| case | runs (seed 5, ≤ 7 points / seed 6, ≤ 8 points) | corners all copies | expected vector in the image (F_2, F_3, Q) |
|---|---|---|---|
| class, k ∈ cl(D), faces and special corner | 756 / 735 | all | all |
| class, k ∈ cl(D), all 2^n corners that are copies | 756 / 735 | (filtered) | all |
| class, k ∉ cl(D) | 244 / 265 | all | all |
| flag, point below class, k ∈ cl(D) | 389 / 392 | all | all |
| flag, point above class, k ∈ cl(D) (J_>, not in [12d]) | 367 / 343 | all | all |
| flag, k ∉ cl(D) (not in [12d]) | 244 / 265 | all | all |
| 2-set with F = ∅ | 349 / 361 | all | all |
| 2-set with F defined | 651 / 639 | all | all |
| point | 1000 / 1000 | all | all |
| control: also kill the 2-sets of Γ and the flags of k | 756 (seed 5) | | not in the image in all 756 cases |
| control: drop the special corner | 756 (seed 5) | | not in the image in all 756 cases |

These computations check the extraction steps on finite configurations. They do not check Lemma 3.4, the spanning steps, or the infinite quantifier "for every Y"; those are checked by hand above.

---

## 8. Repairs required in [12d]

1. **E1.** In §0 item 3, §3.1 (after Definition 3.1), Remark 3.11 and the summary: replace "the generic equivalence relation on the 2-sets" by "a generic equivalence relation on a generic set of 2-sets", delete "which is the structure of [12a] Remark 4.4 with a Ramsey expansion", and say that the total version of [12a] Remark 4.4 (every pair in a class) is not covered: it is not a free amalgamation class, and the proofs use F = ∅. Its status stays OPEN.
2. **G1.** In the proof of Corollary 3.5, add: subgroups above G_k by Step 0 with C' = ∅, C = {k}; subgroups above G_{ak} from Lemma 3.4 (3).
3. **N1.** Proposition 2.2: "∅ ∈ 𝒯" may be dropped if 𝒯 ≠ ∅.
4. **N2.** §2 and §6: say that `mobius` and `complexes` test a consequence of Lemma 2.1 (larger corner sets), and that `sorts` tests flags below the class with k ∈ cl(D) only.
5. **N3.** Remark 3.11 (1): "k defines only the elements interdefinable with k, and ⋆".
6. **N4.** §0 ("Where the problem is hardest") and §7 item 4: "Problem 5.2 contains (MS^eq)". Through [11] Remark 3.8 (unchecked) and [11] row 33 (unchecked) it contains BLin^eq = Cog on the real orbits of a Ramsey structure with no algebraicity for S = ∅. For S ≠ ∅ the structure with constants has algebraicity, and row 33 assumes no algebraicity; this step needs an argument. It is a discussion remark, not a claim with a status.
7. **N5.** §7 item 1 and Remark 4.5: weaken "group-like certificates are excluded by finite homogeneity" to a heuristic (see Section 5).
8. **N7.** Corollary 3.5: the list of relations other than equality should include the full relation for J_<, J_>, Q_0, Q_T.
