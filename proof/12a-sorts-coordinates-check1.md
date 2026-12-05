# 12a-check1. Referee check of `proof/12a-sorts-coordinates.md` (line-by-line lens)

This file checks the report [12a] = `proof/12a-sorts-coordinates.md`. The lens is line-by-line correctness: each step against the exact definitions, the order of quantifiers, what each object depends on, each use of an earlier result against its exact hypotheses, and degenerate cases. References [11], [11a], [11b], [11c], [11c-c] are as in [12a].

**Verdicts.** *correct*: I found no error. *correct after repair*: the claim is true, and the proof is complete after a repair that I give here. *gap*: a step is missing and I could not close it. *wrong*: the claim is false. *not checked*: outside the lens.

**Method.** I read [12a] completely (Sections 0 to 7), and the parts of the earlier reports that it uses: [11] Sections 2 to 4; [11a] Lemmas 2.3 to 2.6, Definition 3.6, Lemma 3.7, Definition 5.1, Proposition 5.2, Example 5.5; [11b] Sections 2 and 4.2 (facts (F1) to (F6), Lemmas 2.3, 2.5, 4.5, 4.6, Corollary 4.8); [11c] Sections 1 to 5 and Lemma 7.2; [11c-c] R2. I reran all nine commands of [12a] Section 7 with the existing program (Section 7 below). I wrote no new program.

**Status of this file.** Finished (first run).

---

## 0. Result

No claim of [12a] marked PROVED or FALSE is wrong. One step needs a repair that changes a proof: in Lemma 3.8, the hypothesis (P2) of Lemma 1.10 is not true as stated for the order ≺ = < on the nodes; a different strict order repairs it (Section 3.3 below). With this repair, Theorem 3.9 (the C-relation at level 2) is correct. One sentence of Remark 2.2 is false (it has no status mark of its own). The other points are nits. Remark 6.1 holds with checked ingredients only, so its dependence on two unchecked claims can be removed (Section 6 below).

| [12a] claim | where | verdict |
|---|---|---|
| Lemma 1.1, lifting criterion, Ext(e) = Cog^ex_F(I), main step as a lifting problem | Lemma 1.1, Lemma 1.2, Cor. 1.2', 1.2'' | correct |
| Cog^ex_F(X) = 0 for the three classes, by Lemma 1.2 | Remark 1.2''' | correct |
| Push-forward; difference lemma | Lemmas 1.3, 1.4 | correct |
| Switches; length 1 over every Y if and only if (D2) at e; compactness | Def. 1.5, Lemma 1.6 | correct |
| (AD): a non-definer has a non-defining support | Lemma 1.7 | correct |
| Two-sided point-imaginaries | Prop. 1.9 | correct |
| Spanning in rank two | Lemma 1.10 | correct (as stated); see Lemma 3.8 |
| "Every Ramsey structure with no algebraicity has a coordinate set" is FALSE (C_2[Q]) | Prop. 2.1 | correct (nit N1) |
| Push-forwards of cogs vanish; moves of one entry fail | Remark 2.2 | correct after repair (one false sentence, E1; nit N2) |
| Standard facts and orbits of configurations | Lemmas 3.2, 3.3 | correct |
| G is primitive on L and on Z | Lemma 3.4 | correct |
| The seven invariant relations on O; the relevant orbits at d = 2 | Lemma 3.5 | correct (nit N3); COMPUTED part reproduced |
| Nodes: an extractable difference, BLin^eq = Cog^ex | Prop. 3.6 | correct |
| Y_1: an extractable rectangle | Prop. 3.7 | correct |
| Rectangles span | Lemma 3.8 | correct after repair (R1) |
| BLin^eq = Cog^ex on Y_1, Y_2; C-relation, d = 2: W = W^eq for every W and every field | proof after Lemma 3.8, Thm. 3.9 | correct after repair (R1) |
| C_2[Q]: W = W^eq at d = 1; Problem 5.2 for C_2[Q] | Cor. 3.10 | correct; the sort statement rests on the unchecked claim of [11] Rem. 3.8, as [12a] says (nit N4) |
| Ord_2[Q] by switches of length 2, without [YBK] | Ex. 4.1 | correct |
| Problem 5.2 contains (MS^eq) with S = ∅ | Remark 6.1 | correct; provable from checked results only (Section 6) |
| Finite instances, C-relation, d = 2 | Section 7 | COMPUTED; the nine commands reproduced (Section 7) |
| Problem 5.2 in general | Section 6 | OPEN, agreed |
| Generic relation on pairs: no sides; transversal designs | Remark 4.4 | OPEN and heuristic, as stated; no false claim found (nit N5) |

---

## 1. General tools ([12a] Section 1)

**Setting 1.0.** Correct. The finiteness of the set of fixed points of G_(T) in 𝔖_d follows from oligomorphy and [11c] Remark 1.2' (a). This fact is used in Lemma 1.2 (⇒) and in Lemma 1.7.

**Lemma 1.1.** Correct. For the second claim: P' = hPh^(-1) satisfies P'(y) = h(P(h^(-1)(y))), and y defines h(e) if and only if h^(-1)(y) defines e, since G_{h(x)} = hG_xh^(-1). Then (gh^(-1))(P'(h(e))) = g(P(e)) = u.

**Lemma 1.2.** Correct. I checked both directions.
- (⇒). The set Y of the elements of 𝔖_d that t defines is finite (Setting 1.0). For ψ ∈ Ψ_t, the element ψ(t) lies in 𝔖_d and is defined by t, since G_(t) ⊆ G_{ψ(t)}; so ψ(t) ∈ Y, ψ(t) does not define e, and P(ψ(t)) = 0. The identity ψ_*(g(P(t))) = g(P(ψ(t))) holds since ψ_* commutes with F[G].
- (⇐). The tuple t depends on Y. This is allowed: the hypothesis is "for every such tuple t". The map ψ_y is well defined since t contains a support of y, and its image is the G-orbit of y, which lies in 𝔖_d. The identities P(e) = φ_{t*}(P(t)) and P(y) = ψ_{y*}(P(t)) hold because both maps are G-maps on the single orbit Q_t.
- Degenerate cases. If u = 0, then w = 0 works. The tuple t need not lie in binom(A, d); nothing in the proof needs this.

**Corollary 1.2'.** Correct. The tuples for h(e) are the tuples h(t); Q_{h(t)} = Q_t, φ_{h(t)} = φ_t (both map h(t) to h(e)), and Ψ_{h(t)} = Ψ_t, since h(ψ(t)) defines h(e) if and only if ψ(t) defines e. (Closure of Ext(e) under sums is also immediate from Definition 2.5: P = g_1P_1 + g_2P_2 and g = 1.)

**Corollary 1.2''.** Correct. I checked the equivalence "ψ(t) defines e if and only if ker ψ ⊆ ker φ_t": if G_{ψ(t)} ⊆ G_e and ψ(gt) = ψ(ht), then h^(-1)g ∈ G_{ψ(t)} ⊆ G_e; conversely, k ∈ G_{ψ(t)} gives (kt, t) ∈ ker ψ ⊆ ker φ_t. So ψ ∈ Ψ_t exactly when ker ψ ⊋ ker φ_t or the kernels are incomparable. In the first case ψ = ψ' ∘ φ_t with ψ' not injective; ker ψ' is a G-invariant equivalence relation on I other than equality, so ψ'_*(u) = 0 for u ∈ BLin^eq_F(I) (Definition 2.4 with S = ∅).

**Remark 1.2'''.** Correct. I checked three points. (i) Q_t contains tuples with all six orders of the classes, since G acts on the three classes as the full symmetric group. (ii) The point b and the class [b] do not define [a]: by homogeneity and density, some element of G_b maps a into the third class. (iii) The sets {σ : σ_2 = D} and {σ : σ_3 = D} are disjoint, and σ_1 = D if and only if σ_2 ≠ D and σ_3 ≠ D. The conditions from t ↦ b and t ↦ c are stronger than the class conditions, and only the class conditions are used. So φ_{t*}(B_t) = 0, and Ext(e) ⊆ φ_{t*}(B_t) = 0.

**Lemma 1.3.** Correct. G_e ⊆ G_{p(e)} gives: if y defines e, then y defines p(e). So the P that works for e kills every y ∈ Y that does not define p(e).

**Lemma 1.4.** Correct. The relation ~ is the equivalence relation generated by the orbit of (x, x'), so the chains may use pairs in both directions; the proof allows this. Cog^ex_F(I) is a G-invariant subspace (Corollary 1.2').

**Definition 1.5 and the claim on length 1.** Correct. P = 1 − π_1 kills y if and only if π_1(y) = y, and P(e) ≠ 0 if and only if π_1(e) ≠ e. So a switch of length 1 over Y exists if and only if the set Y' of the non-definers in Y does not define e. If (D2) holds at e and Y' defined e, some element of Y' would define e. Conversely, if a finite Z defines e and no element of Z does, then for Y = Z no switch of length 1 exists. This is (D2) at e, as in [11a] (D2), localised at e. The expansion P(e) = Σ_K (−1)^{|K|} π_(K)(e) with the smallest k applied first is correct.

**Lemma 1.6.** Correct. The sets T(Y) decrease as Y grows, and Σ is finite; so the argument with the union of finitely many sets Y_Ω is valid. The orbit Ω found contains a non-zero vector, because T(Y) only contains orbits of non-zero values P(e); so u ≠ 0. For switches of length at most r, P(e) has at most 2^r terms, with coefficients in the image of {−2^r, …, 2^r} in F; G has finitely many orbits on I^{2^r}, so Σ is finite.

**Lemma 1.7.** Correct. (AD) for Y = {y} gives an infinite G_y-orbit of e. If every g(T), g ∈ G_y, defined e, then G_(T) = g^(-1)G_(g(T))g ⊆ G_{g^(-1)(e)}, so G_(T) would fix every element of this infinite orbit, against Setting 1.0.

**Proposition 1.9.** Correct. I checked each step.
- T_1 ∩ U(e) = ∅ and T_2 ∩ V(e) = ∅ use the disjointness in (a). Both sets are finite, so (b) applies.
- Step 1: v = π_1(v) ∈ π_1(V(e)) = V(e_1), so (c) applies to e ≠ e_1. Also π_1(T_2) ∩ V(e_1) = π_1(T_2 ∩ V(e)) = ∅.
- Step 2, first case: V(e) ⊆ V(e_1) gives π_1(T_2) ∩ V(e) = ∅, so M misses V(e). The set {u, π_1(u)} ⊆ M meets V(e_1) (u ∈ U(e) ⊆ V(e_1)) and U(e_1), so π_2 fixes e_1. Second case: symmetric, and {u, π_1(u)} meets U(e) and V(e) (π_1(u) ∈ U(e_1) ⊆ V(e)), so π_2 fixes e. The two cases exclude each other (otherwise U(e) ⊆ V(e_1) ⊆ V(e)), but this is not needed.
- Step 3: P(e) = e − π_2(e) in the first case and π_2(e_1) − e_1 in the second case, with distinct terms. For y ∈ Y'_2, π_1(T_y) is a support of π_1(y) and lies in M, so π_2 fixes π_1(y).
- Step 4: Lemma 1.6 with Σ the finitely many orbits of differences a − b, a ≠ b, and then Lemma 1.4.
- Degenerate case: (b) with T = ∅ shows that G moves e, so I has at least two elements.

The check against the counterexamples after Lemma 1.10 is correct. I add one remark: for the three classes, a single point c ∈ C defines C, so (b) would force c ∈ U(C) ∩ V(C), against (a).

**Lemma 1.10.** Correct as stated. I checked the induction. The row of s* has a non-zero entry and sum 0, so it has two non-zero entries. The column t_1 gives s' ∈ N_u with s' ≠ s*; s' and s* are comparable by the first clause of (P2), and s' ⊀ s* by minimality. The correction q(s*, s'; t_1, t_2) is supported in the rows s*, s' ∈ N_u, so N_u does not grow. In the row s*, the entry at t_1 becomes 0, the entry at t_2 changes, and no other entry changes; so the number of non-zero entries in this row decreases by at least one. When the row becomes zero, |N_u| decreases.

*Remark on the hypothesis.* The proof uses the second clause of (P2) only for a pair s ≺ s' that shares a column (the column t_1). As stated, the second clause asks more: "if s ≺ s', then (s, t'') ∈ X implies (s', t'') ∈ X", for every pair s ≺ s'. The lemma is true with the weaker hypothesis
- (P2') if s ≠ s' and (s, t), (s', t) ∈ X for some t, then s ≺ s' or s' ≺ s; and if moreover s ≺ s', then (s, t'') ∈ X implies (s', t'') ∈ X for every t''.

This matters for Lemma 3.8 (Section 3.3 below). The case of [11c] Lemma 7.2 (X = {(x, y) ∈ R × K : x < y}, s ≺ s' if s > s') satisfies (P2) as stated.

---

## 2. Coordinates ([12a] Section 2)

**Proposition 2.1.** Correct, with nit N1. I checked the four steps.
- The first sentence: [11a] Prop. 5.2 (1), (3) and the CITED Ramsey property of the C-relation. Since the C-relation has one orbit O of increasing pairs (F6), A = O × Q is one orbit of points.
- (1) N fixes every element of an imaginary orbit of B (on which G acts through ρ), and N moves every point of A. So a set of such elements does not define a point. *Nit N1.* The elements of 𝒞 lie in relevant imaginary orbits, which [11c] Definition 1.2 only requires to be *isomorphic* to G-orbits in 𝔖_1. An orbit isomorphic to O × Q has elements that are interdefinable with points but are not points. So step (1) proves "every point a is interdefinable with an element c_a of 𝒞" (c_a is defined by a, hence equals a under the isomorphism, by no algebraicity). Step (3) then uses c_{a_1}, c_{a_2} in place of a_1, a_2, and (C2) gives that c_{a_1} or c_{a_2}, hence a_1 or a_2, defines w. The conclusion is unchanged.
- (2) If every element of co(n) were fixed by G, then (C1) would give G ⊆ G_n.
- (3) ρ(G_(a_1, a_2)) fixes x_1 ∈ L_n and x_2 ∈ R_n, so G_(a_1, a_2) ⊆ G_n ⊆ G_w. (C2) applies to w ∈ 𝒞, which G moves.
- (4) N ⊆ G_n ⊆ H, which is what the proof needs (G_{a_1} does not contain N). ρ(G_{a_1}) = Aut(B)_{(u_1, x_1)}, since σ(h) fixes a_1 when h fixes u_1 and x_1. The pair (u_1, x_1) does not define n: u_1 < x_1 < R_n, so neither point lies in R_n (Lemma 3.2 (2)). For the other case, x_2 < u_2 and L_n < x_2, so neither x_2 nor u_2 lies in L_n. Primitivity on Z (Lemma 3.4) makes Aut(B)_n a maximal subgroup. Since N ⊆ H, H = ρ^(-1)(ρ(H)) = G.

The argument is the argument of [11c-c] R2, with the "spread-out" property derived from primitivity: an element w that n defines and that G moves has G_n ⊆ G_w ⊊ G, so G_w = G_n.

**Remark 2.2.** Correct after repair.
- First bullet: correct. [11b] Corollary 2.4 (1) applies to the invariant relation ker p ≠ equality.
- Second bullet: correct, with nit N2. π_j fixes D \ {a_j} ⊇ a', so it fixes p(a') = e; then P(e) = p_*(cog(a, b)) = 0 by [11b] Lemma 2.3. *Nit N2.* The application to the C-relation assumes that D contains Y' = {u, u', w} (this is how a switch over D kills non-definers in the note). The remark should say so.
- *Error E1 (a false sentence).* "π_1 fixes the side V(n) = R_n and everything outside, and moves the side L_n." This is false. In Proposition 1.9, π_1 fixes only the finite set T_1. It cannot fix R_n even setwise: R_n determines n (if R_n = R_m with n ≠ m, then n and m are comparable by Lemma 3.2 (3), say n < m, and D_n ⊆ R_m = R_n ⊊ D_n, a contradiction). In the first case of Step 2, R_n ⊆ D_n ⊆ R_{π_1(n)} = π_1(R_n), so π_1 moves R_n onto a larger cone. *Repair:* "π_1 fixes one point of R_n and the finitely many points of the supports that miss L_n; it moves n". The remark after Proposition 3.6 already describes π_1 correctly. The informal conclusion ("one side relative to the support") does not depend on the false sentence.

**Remark 2.3.** Informal; no false claim found. Part (i) needs that no node defines a leaf. This holds: if n defined z, then every member (x, y) of n would define z, so z ∈ {x, y} for all x ∈ L_n, y ∈ R_n (no algebraicity), which is impossible since L_n and R_n are infinite.

**Remark 2.4.** Marked OPEN; the reasoning is consistent. I checked one claim: if the points form a coordinate set, then co(y) is the least support of y (any support T defines each point of co(y), so co(y) ⊆ T by no algebraicity, which follows from (C2)); so "𝒞 = A" is the case of least supports up to length d, as [12a] says.

---

## 3. The C-relation at level 2 ([12a] Section 3)

### 3.1 Definitions and Lemmas 3.2 to 3.5

**Definition 3.1.** Correct. By [11b] Lemma 4.6 (m = 2, S = ∅), C_1(x, y) = [x]_{{y}} = K_{{y}}(x) and C_2(x, y) = K_{{x}}(y), and the Ξ-class is their product; the R_1-class is K_{{y}}(x) × {y}. The identification of Y_1 with {(n, y) : y ∈ R_n} is a bijection.

**Lemma 3.2.** Correct.
- (1) From the definition, s ∈ K_{{y}}(x) if and only if s = x or C(y; s, x); in the tree of a finite F, this means that s lies below the child of yca(x, y) that contains x. So D_n ∩ F is the set of leaves below yca(x, y), an interval of F; taking F = {x, y, s, s', s''} shows that D_n is convex.
- (2) I checked the construction of F_k. The leaf x is the only leaf of F in L_n, so it is a child of ν. The leaves below ν_i are x_i, …, x_1 and the old right subtree, an interval; so F_k is convexly ordered. The substructure of F_k on X ∪ {x_i} is the substructure on F with x_i in place of x. The nodes n(x_i, y) are distinct: for i < j, yca(x_i, x_j) = ν_j = yca(y, x_j), so C(y; x_j, x_i) fails. The case T ∩ R_n = ∅ follows by μ.
- (3) Correct. The step "ν = ν' implies m = n" uses that the two children of a node carry an initial and a final interval of its leaves, so x and u lie below the left child.
- (5) Correct. μ maps R_2-classes to R_1-classes: μ({x} × R_n) = μ(R_n) × {μ(x)} = L_{μ(n)} × {μ(x)}.

**Lemma 3.3.** Correct. I checked (i) to (iv). In each case the configuration is the image of a single orbit of leaf tuples (Lemma 3.2 (4)) under a G-map, and every configuration arises. For (i), D_n ⊆ R_m because D_n meets R_m at y. For (iv), D_ℓ ⊆ R_υ because D_ℓ meets R_υ at y, and υ = yca(x_υ, x_ℓ) = yca(x_υ, y).

**Lemma 3.4.** Correct. The criterion "every non-diagonal orbital graph, taken as an undirected graph, is connected" implies primitivity for any transitive action (an invariant equivalence relation that contains one non-diagonal orbital contains its connected components). By Lemma 3.3 (iii) there are exactly six non-diagonal orbitals. I checked the construction of q and of b for each type; in the disjoint case, D_b ∩ D_q = ∅ because neither {x, y} ⊆ D_b nor {w, w'} ⊆ D_q.

**Lemma 3.5.** Correct, with nit N3.
- The reduction to ~ ⊇ R_1 by μ is valid (μ exchanges R_1 and R_2 and normalises G).
- The class sum of r over the ≈-class of (n, y) is 1 − ε − ε' + ε'' (ε, ε', ε'' ∈ {0, 1} for (n_1, y), (n, y'), (n_1, y')); over Q it vanishes only if ε = 1 or ε' = 1. The use of Q is needed: in characteristic 2, 1 + ε'' can vanish.
- In both cases the orbit of the pair contains all pairs of the given kind, by Lemma 3.3 (i), (ii), and ≈ is symmetric.
- The quotient maps (m, z) ↦ z and (m, z) ↦ m are G-maps onto L and Z; Lemma 3.4 gives the two possibilities.
- *Nit N3.* The proof uses Proposition 3.7 only (not 3.6). Through Proposition 3.7 and Lemma 1.7 it uses (AD), hence the CITED Ramsey property. So Lemma 3.5, a statement about the structure alone, depends on the citation; [12a] should say so. (The program confirms the seven relations independently of this citation; Section 7.)

### 3.2 The nodes

**Proposition 3.6.** Correct. Condition (c): if R_n ∩ R_m ≠ ∅ and n < m, then D_n meets R_m, so D_n ⊆ R_m (Lemma 3.2 (3)). The remark after the proof is accurate: the first case of Proposition 1.9 is n < π_1(n).

### 3.3 The orbits Y_1 and Y_2

**Proposition 3.7.** Correct. I checked each step. The definability claim: e defines y and n through G-maps; conversely (u, y) ∈ e for u ∈ T ∩ L_n. The sets T_z of type A miss y, and those of type B contain y and miss L_n. Step 2: y ∉ π_1(T_A) since π_1^(-1)(y) = y ∉ T_A. The sets {x, y_0} and {π_1(x), π_1(y_0)} define n and n_1, so π_2 fixes n and n_1, and π_2π_1(e) = (n_1, y'). Lemma 1.6 applies with Σ the finitely many orbits of vectors of this form.

**Lemma 3.8.** Correct after repair R1.

*The error.* The proof applies Lemma 1.10 with ≺ = <. The second clause of (P2) is then false. Take nodes n < n' with D_n ⊆ L_{n'} (one of the six types of Lemma 3.3 (iii)) and t'' ∈ R_n. Then (n, t'') ∈ Y_1, but t'' ∈ D_n ⊆ L_{n'}, so t'' ∉ R_{n'} and (n', t'') ∉ Y_1. The proof of Lemma 3.8 checks the second clause only under the extra assumption that n and n' share a column t, that is, it checks (P2') of Section 1, not (P2).

*Repair R1.* Use the strict order n ≺ n' if D_n ⊆ R_{n'}. It is irreflexive (L_n ≠ ∅ and L_n ∩ R_n = ∅) and transitive (D_n ⊆ R_{n'} ⊆ D_{n'} ⊆ R_{n''}). (P2) holds as stated. First clause: if (n, t), (n', t) ∈ Y_1 with n ≠ n', then n and n' are comparable for <, say n < n', and D_n meets R_{n'} at t, so D_n ⊆ R_{n'}, that is n ≺ n'. Second clause: if n ≺ n' and t'' ∈ R_n, then t'' ∈ D_n ⊆ R_{n'}. The rectangles for ≺ are exactly the vectors q of the statement of Lemma 3.8. Alternatively, keep ≺ = < and replace (P2) by (P2') in Lemma 1.10; its proof is unchanged.

**The proof that BLin^eq = Cog^ex on Y_1 and Y_2.** Correct (after R1). The configurations (n, n', y, y') of Lemma 3.8 are the quadruples of Lemma 3.3 (iv) with y < y' or with y > y'; exchanging y and y' negates q. So each q is ± a translate of r, whichever of n < n_1 or n_1 < n holds in r. The transfer to Y_2 by μ is valid: μ normalises G, so it permutes 𝔖_2 and preserves "defines", the invariant relations, and extractability.

### 3.4 Theorem 3.9 and Corollary 3.10

**Theorem 3.9.** Correct after repair R1. The hypotheses of Theorem B ([11c] Thm. 4.4) are: (AD) (Ramsey, CITED); (a) for the orbits of 1-sets and 2-sets, that is L ([11b] Prop. 2.7, S = ∅) and O ([11b] Cor. 4.8, checked); (b) for the other G-orbits in 𝔖_2 with at least two elements, which by Lemma 3.5 are Y_1, Y_2, Z and the two copies of L (the copies of L are covered by (a), since BLin^eq and Cog^ex move along bijective G-maps). The final sentence (equality also on L and O) uses [11c] Prop. 4.1, which needs (ADpt); it holds.

The claim "W ≠ Ŵ for some W at d = 2" is row 58 of [11] (checked). The claim "this settles the C-relation case of row 77" is correct for d = 2.

**Corollary 3.10.** Correct, with nit N4.
- W = W^eq: for W = 0, the coefficient at the orbit of points contains v; for W ≠ 0, [11a] Prop. 5.2 (5) applies since A' is one orbit of points, and then Prop. 5.2 (6) and Theorem 3.9. All ingredients are checked.
- The sort statement uses the claim of [11] Remark 3.8, which is unchecked; [12a] says so. I read that claim and its proof and found no error, but this is not a referee check of it.
- *Nit N4.* [12a] says that (D2) fails in C_2[Q], but does not prove it. A proof in one line: the points a_1, a_2 of Proposition 2.1 (3) define the node n, and neither defines n (step (4) shows that (u_1, x_1) does not define n, and ρ(G_{a_1}) = Aut(B)_{(u_1, x_1)}); G moves n.

---

## 4. Tests ([12a] Section 4)

**Example 4.1 (Ord_2[Q]).** Correct. I checked the following points.
- The sorts with at least two elements are the points, Z ≅ binom(Q, 2), and two copies of Q ([11a] Prop. 5.2 (4), (6); Ord has least supports, so the invariant relations on binom(Q, 2) are the coordinate equivalences).
- (D2) at q ∈ Q: a finite set Y defines q if and only if ρ(G_(Y)) ⊆ Aut(Q)_q; since σ(Aut(Q/E_Y)) ⊆ G_(Y) for the set E_Y of all entries of Y, this holds if and only if q ∈ E_Y. [11a] Lemma 3.7 uses (D2) only at the element x, so twin pairs exist at q, and [11c] Rem. 3.7 and Lemma 1.4 give BLin^eq = Cog^ex on Q.
- On Z: ρ(π_1) fixes b because π_1 fixes the point of T_1 whose fibre contains b; ρ(π_2) fixes a and a' because π_2 fixes the point of T_2 whose fibre contains a and its image under π_1. So P(e) = (a, b) − (a', b) − (a, b') + (a', b'), and a, a' < b, b' since the maps preserve the order. The four order types of (a, a', b, b') give r and −r up to translation.
- The final step uses [11c] Lemma 7.2 directly, so repair R1 does not concern it.

**Examples 4.2 and 4.3.** Consistency statements; I found no false claim. In Example 4.3, "BLin = Cog" is the same as "BLin^eq = Cog" there, since with least supports every invariant relation is a coordinate equivalence ([11] row 7).

**Remark 4.4.** OPEN and heuristic, as stated. I checked the linear algebra. The kq point conditions have the k − 1 dependencies "the sums over the groups are equal", so the space of w has dimension at least q² − kq + k − 1 = (q − 1)(q + 1 − k) > 0 for q ≥ k ≥ 2. Σ_B λ_B = 0 follows from the conditions on one group. *Nit N5.* The existence of a w with λ_{B_0} ≠ 0 is not argued. For the affine design (q prime, blocks {(i, ai + b) : i < k}) it holds: w = (sum of the blocks of slope a_0) − (sum of the blocks of slope a_1), with B_0 of slope a_0, has zero sum at every point.

---

## 5. Global check against the counterexamples

I checked whether any claim of [12a] proves too much.
- *(Q, E, <), 3 ≤ n < ω, d = 1.* Lemmas 1.1 to 1.6 and 1.10 hold there; Remark 1.2''' shows, with Lemma 1.2, that Cog^ex_F(X) = 0 for the sort of classes. This agrees with [11] §4.1. Proposition 1.9 needs (AD), which fails, and its condition (b) fails for the classes.
- *(Q, E, <), n = ω, d = 2.* (AD) fails. At the ordered pairs of classes, condition (c) fails; at the unordered pairs no equivariant pair of sides exists. So Proposition 1.9 gives no extractable difference there, in agreement with [11c] Prop. 8.6 and Remark 8.4.
- *A_1.* Its relevant orbits at d = 2 are real; for real pairs, (c) fails. Theorem 3.9 uses (MS^eq) on O from [11b] Cor. 4.8, which uses (P); A_1 fails (P). Nothing in [12a] gives (MS^eq) for A_1.
- *[11] §4.5 (v = z_1 − z_3).* [12a] Section 3 does not use the group K or least supports.
- *Where the Ramsey property enters.* Through (AD) in Lemma 1.7 (hence in Propositions 1.9, 3.6, 3.7 and in Lemma 3.5) and in Theorem B; through [11b] Cor. 4.8 on O. This agrees with [12a] Remark 1.8 and Section 5, except that [12a] does not list Lemma 3.5 (nit N3).

I found no claim that proves too much.

---

## 6. Remark 6.1: a route through checked results

[12a] Remark 6.1 deduces "Problem 5.2 for A = B_d[Q] gives (MS^eq) with S = ∅ on the orbits of d-sets of B" from the unchecked claim of [11] Remark 3.8 and the unchecked [11c-c] N2. The same conclusion follows from checked results only.

*Claim.* Let B have a Ramsey age and no algebraicity, d ≥ 1, and A = B_d[Q]. If Problem 5.2 holds for A, then BLin^eq_F(Q) = Cog_F(Q) for every orbit Q of d-sets of B.

*Proof. We pass through W = W^eq.* A has a Ramsey age and no algebraicity ([11a] Prop. 5.2 (1), (3)), hence (AD). On the orbits of points of A, BLin^eq = Cog by (O2). With Problem 5.2 for A, Theorem B at d = 1 ([11c] Thm. 4.4) gives W = W^eq for every equivariant W ⊆ Lin_F A. By [11a] Prop. 5.2 (6), W_1 = W_1^eq for every equivariant W_1 ⊆ Lin_F binom(B, d). By [11c] Prop. 4.3 (B has no algebraicity), BLin^eq_F(Q) = Cog_F(Q) for every orbit Q of d-sets of B. ∎

All four ingredients are checked ([11] rows 11, 9, 36, 45, 34). So the status of [12a] row 17 can be "PROVED" without the two unchecked claims. The conclusion of Remark 6.1 ("a proof of Problem 5.2 must in particular prove the real main step without (P)") stands.

---

## 7. Computations

I reran the commands of [12a] Section 7 with the existing binary `experiments/local-coefficients/target/release/examples/imaginaries_tests` (built from the committed source of `examples/imaginaries_tests.rs`, last changed in commit e37c656). Outputs are in `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/12a-check1/`. **COMPUTED.**

| arguments | [12a] instances / W^eq < Ŵ / W = W^eq | rerun |
|---|---|---|
| `sorts crel 2` | 43 orbitals; seven relations; \|J\| = 1, 1, 1, 2, 2, 1, 1 | same |
| `run crel 2 2 3 5 21` | 198 / 36 / 198 | same |
| `run crel 2 2 3 6 31` | 576 / 118 / 576 | same |
| `run crel 2 2 4 4 32` | 1712 / 92 / 1712 | same |
| `sample crel 2 2 4 4 300 17` | 2400 / 87 / 2400 | same |
| `run crel 2 3 3 4 11` | 168 / 10 / 168 | same |
| `run crel 2 3 3 5 22` | 462 / 36 / 462 | same |
| `run crel 2 5 3 4 13` | 456 / 10 / 456 | same |
| `sample crel 2 3 4 5 200 23` | 4400 / 96 / 4400 | same (358 s) |

The relation counts of `sorts crel 2` also agree with Definition 3.1: R_1 has 3 orbitals (x varies in L_n, y fixed), and Ξ has 3 × 3 = 9. A rerun shows only that the program prints the numbers of [12a]; the program of [11d] is unchecked, and [12a] correctly does not use these runs in any proof.

---

## 8. Repairs and nits for [12a]

- **R1 (repair of a proof step).** Lemma 3.8: (P2) fails for ≺ = <. Use n ≺ n' if D_n ⊆ R_{n'}, or weaken (P2) to (P2') in Lemma 1.10. This affects table rows 13 and 14 ("correct after repair").
- **E1 (false sentence in a remark).** Remark 2.2: "π_1 fixes the side V(n) = R_n and everything outside" is false; π_1 fixes a finite set and moves the cone R_n. Replace as in Section 2 above.
- **N1.** Proposition 2.1 (1): "every point a lies in 𝒞" should be "every point a is interdefinable with an element of 𝒞"; the rest is unchanged.
- **N2.** Remark 2.2, second bullet: state that D contains Y'.
- **N3.** Lemma 3.5 uses Proposition 3.7 only, and through it (AD); list Lemma 3.5 among the places where the Ramsey property enters.
- **N4.** Corollary 3.10: add the one-line proof that (D2) fails in C_2[Q].
- **N5.** Remark 4.4: the existence of w with λ_{B_0} ≠ 0 needs an argument (the affine design gives one).
- **Upgrade.** Remark 6.1 and table row 17 hold with checked ingredients only (Section 6).
