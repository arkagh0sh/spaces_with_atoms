# Check of `proof/11a-imaginaries-d1.md`

This file is a referee check of the report `proof/11a-imaginaries-d1.md` ("the report"), Task F of the work on imaginaries. I assumed that each claim with status PROVED has an error, and I looked for it. I checked every proof line by line against `experiment.tex` ("the note") and the working definitions of the task. I read every cited statement in the source. I recomputed every example by hand, I ran the program of the report again and reviewed its code, and I ran one independent Rust program.

References are as in the report: [KPT] = `scratchpad/dl/kpt/kpt.txt`, [BPT] = `scratchpad/dl/bpt/bpt.txt` (arXiv:1012.2381v4), [Ev] = `scratchpad/dl/evans/evans.txt`, [BKL] = `scratchpad/dl/bkl/bkl.txt`, [09] = `proof/09-least-supports.md`, [04] = `proof/04-refutation-nonfree.md`, [02] = `proof/02-gaps.md`. Here `scratchpad` is `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad`. Numbers such as "Lemma 2.5" refer to the report. Labels such as `lem:extraction` are labels of the note.

**Status of this file.** A first run was interrupted after Section 0. A second run did all checks again and wrote Sections 1 to 10. The verdicts of the first run are confirmed; the nits N1, N2 and N3 are new. A third run (Section 11) re-verifies the places of the note and of the cited papers on which the proofs depend, and reruns the programs. Third run: finished.

---

## 0. Result

**Verdict.** I found no error in the main results. Theorem 3.3 (d = 1: (D1) and (D2) imply W = W^eq), Corollary 3.11, the reduction of Section 5 (Proposition 5.2 and Corollary 5.3), the counterexample (Q, E, <) with 3 ≤ n < ω (Proposition 4.4), and the Ramsey example (Q^2, E, <_ℓ) (Proposition 4.7) are correct. All cited statements are at the places given. The tables of Section 7 reproduce exactly.

I found two small errors, one small gap and three nits. None of them affects a main result.

- **E1 (Proposition 4.3, first sentence of the statement and one sentence of the proof).** The first sentence says that the non-zero equivariant subspaces are the sets σ^(-1)(U) with U ≠ 0. This misses Cog = ker σ = σ^(-1)(0), which is not zero. The proof says "σ(W) is a non-zero subspace", which is false for W = Cog. The final list of subspaces in the proposition is correct, and Proposition 4.4 uses only this list. Repair: let U range over all permutation-invariant subspaces of Lin_F X, including 0 (Section 4.3).
- **E2 (sentence after Lemma 2.3).** "For Y = ∅, (AD) says that every finite imaginary orbit has one element. This is the content of (O3) that is used below." Lemma 2.5 applies (AD) to a set Y = {e} with one element, not to Y = ∅. Repair: in the second sentence, replace "This" by "(AD) for sets Y with one element" (Section 2.3).
- **G1 (remark after Lemma 1.10).** The claim "without no algebraicity, (2) can fail" is not shown: the remark gives no orbit Q with BLin^eq_E(Q) ≠ BLin_E(Q). The claim is true. In the structure `paired`, the orbit Q of the pairs ((q, 0), (q, 1)) has BLin_F(Q) = {0} and BLin^eq_F(Q) = {v : Σ v = 0} ≠ {0} (Lemma 1.1 below).
- **N1 (Section 0, row 10, and the summary).** "The main step holds on every sort." Theorem 3.3 says "on every sort X with at least two elements", and this restriction is needed: for a sort X = {e} with one element, BLin^eq_E(X) = Lin_E X = E · e, while Cog_E(X) = {0}, since a twin pair (x, x') has x' ≠ x (Lemma 3.7 (3)). Repair: add "with at least two elements".
- **N2 (presentation, Proposition 5.2 (6)).** "I is an imaginary orbit of B" identifies the set I of classes of tuples of A with an imaginary orbit O/ker p' of B. The identification is the bijective map O/ker p' → I induced by p', and Lemma 1.7 (3) transports the conditions along it. The argument is correct; only the wording is loose.
- **N3 (wording, Section 6.2 (1) and Remark 4.5).** "With local coefficients over all imaginary orbits, the counterexample disappears for n = ω and for n = 2" is proved for d = 1 only (the d of `eg:counterexample`). [11c], Proposition 8.6 (not checked here), claims W ≠ W^eq for n = ω, d = 2 and characteristic 2. The suggestion for the note should say "for d = 1".

The status OPEN of the question "Ramsey and no algebraicity imply W = W^eq for d = 1" is honest: Corollary 5.3 reduces the general imaginary question to it, and the general question implies the case of `conj:ramsey` that `rmk:ramsey-main` (1) lists as open. The other reports on imaginaries ([11b], [11c], [11d]) report no counterexample for a Ramsey structure with no algebraicity.

**Global checks (Section 9).** The proof of Theorem 3.3 does not prove anything known to be false. For (Q, E, <) with 3 ≤ n < ω, condition (D2) fails, and the proof stops at Lemma 3.7 (1): the sort of the classes has no twin pairs. For n = 2, condition (D1) fails. The blow-ups of the non-Ramsey counterexamples A_1, …, A_4 of [04] and [02] at level 2 are counterexamples to W = W^eq for d = 1 (Proposition 5.2 (6) and Proposition 1.8 (3)), and condition (D2) fails for them by the argument of Example 5.5. So no known counterexample satisfies the hypotheses of Theorem 3.3.

### Verdicts

| # | claim of the report | status in report | verdict |
|---|---|---|---|
| 1 | Definitions 1.2, 1.4, 1.9 (imaginary orbits, J_d(I), v\|^eq_I, E^eq_I, W^eq, BLin^eq) | definitions | consistent with the working definitions and the note (Section 1.1) |
| 2 | Lemma 1.6 (linearity, W ⊆ W^eq, (W^eq)^eq = W^eq) | PROVED | correct |
| 3 | Lemma 1.7 (the data are finite) | PROVED | correct |
| 4 | Prop. 1.8 (1): W ⊆ W^eq ⊆ Ŵ | PROVED | correct |
| 5 | Prop. 1.8 (2): J_d(Q) = I_d(Q) under no algebraicity | PROVED | correct |
| 6 | Prop. 1.8 (3): W^eq = Ŵ under no algebraicity and least supports up to length d | PROVED | correct |
| 7 | Lemma 1.10 (BLin^eq ⊆ BLin under no algebraicity; equality for coordinate equivalences; can fail with algebraicity) | PROVED | (1)–(3) correct; the claim "can fail" has gap G1, correct after repair |
| 8 | Lemma 2.1 (O1): Cog_E(Q) ⊆ BLin^eq_E(Q) | PROVED | correct |
| 9 | Lemma 2.2 (O2): m = 1, no algebraicity: Cog_E(Q) = BLin^eq_E(Q) = ker σ_{≈_Q} | PROVED | correct |
| 10 | Lemma 2.3 (O3): Ramsey implies (AD) | PROVED | correct (citations checked); the sentence after it has error E2 |
| 11 | Lemma 2.4 (open subgroup contained in a conjugate) | PROVED | correct |
| 12 | Lemma 2.5 ((AD) for one-element sets implies (D1); uniqueness of G-isomorphisms) | PROVED | correct |
| 13 | Lemma 2.6 (G-maps X → X are bijective) | PROVED | correct |
| 14 | Lemma 3.4 (types, the order ≻, the list) | PROVED | correct |
| 15 | Lemma 3.7 (twin pairs exist under (D2)) | PROVED | correct |
| 16 | Lemma 3.8 (the main step on a sort) | PROVED | correct |
| 17 | Lemma 3.9 (balanced coefficients) | PROVED | correct |
| 18 | Lemma 3.10 (lifting) | PROVED | correct |
| 19 | Theorem 3.3 ((D1) and (D2) imply W = W^eq for d = 1; (MS^eq) on sorts with two or more elements) | PROVED | correct; Section 0 row 10 has nit N1 |
| 20 | Corollary 3.11 (Ramsey and (D2) imply W = W^eq for d = 1) | PROVED | correct |
| 21 | Remark 3.12 (c): `paired` satisfies (D1) and (D2) | (remark) | correct; tested in Section 8 |
| 22 | Remark 3.13 ((MS^eq) on real orbits does not imply W = W^eq) | PROVED | correct |
| 23 | Lemma 4.2 ((Q, E, <): back and forth; invariant relations) | PROVED | correct |
| 24 | Prop. 4.3 (equivariant subspaces of Lin_F A for (Q, E, <)) | PROVED | correct after repair (error E1) |
| 25 | Prop. 4.4 (imaginary closures for (Q, E, <); W_T ≠ W_T^eq for 3 ≤ n < ω; (D1), (D2)) | PROVED | correct; counterexample recomputed by hand and by the program |
| 26 | Prop. 4.7 ((Q^2, E, <_ℓ): Ramsey, no least supports, (D1), (D2), W = W^eq ≠ Ŵ) | PROVED, Ramsey CITED | correct; citation checked |
| 27 | Example 4.8 (two nested convex equivalence relations) | PROVED | correct |
| 28 | Prop. 5.2 (blow-ups B_d[Q]) | PROVED | correct; (6) has the presentation remark N2 |
| 29 | Corollary 5.3 (the case d = 1 under Ramsey and no algebraicity is equivalent to the general case) | PROVED | correct |
| 30 | Remark 5.4 and question F(3) | OPEN | the status is honest |
| 31 | Example 5.5 (Ramsey does not imply (D2); W = W^eq for Ord_2[Q]) | PROVED, one step CITED | correct; citations checked |
| 32 | Remark 6.1 (consistency with `cor:degree-one`) | (remark) | correct |
| 33 | Section 7 (finite instances) | COMPUTED | reproduced exactly; code reviewed |

---

## 1. Definitions and Section 1 of the report

### 1.1 Comparison with the working definitions

- *Imaginary orbits.* The working definition uses S-orbits of arbitrary tuples. Definition 1.2 uses the S-orbits of the note: orbits of increasing tuples with no entry in S. This loses nothing. An S-orbit of arbitrary tuples is in Aut(A/S)-equivariant bijection with the S-orbit of the increasing tuple of its entries outside S, as in the second step of the proof of `lem:least-supports-coordinates` (2). Invariant equivalence relations correspond under this bijection.
- *Disjointness of the sorts* (Definition 3.1). Classes of two different invariant relations on one orbit are different sets (`rmk:supports` (4)). Classes on different orbits are subsets of disjoint sets. So the sorts are pairwise disjoint.
- *J_d(I), push-forwards, E^eq_I, W^eq* (Definition 1.4) and *BLin^eq* (Definition 1.9) are the working definitions, written in the notation of the note.

### 1.2 Lemmas 1.6 and 1.7

I checked the computation of Lemma 1.6 (1): with b = g^(-1)(a), the condition p(a) = e becomes p(b) = g^(-1)(e), so p_*(g(v)|_O)(e) = p_*(v|_O)(g^(-1)(e)). Parts (2) and (3) are as in `lem:local-closure`. For (W^eq)^eq = W^eq: W ⊆ W^eq gives E^eq_I(W) ⊆ E^eq_I(W^eq), and the definition of W^eq gives the converse.

Lemma 1.7 (1): the value p(a_0) is a class fixed by Aut(A/a_0). Such a class is a non-empty union of orbits of Aut(A/a_0) on Q, and distinct classes are disjoint. So the number of choices is at most the number of these orbits, which is finite (`lem:finitely-many-orbits`). Parts (2) and (3) are correct. If J_d(I) = ∅, the condition at I is empty, since F^∅ = {0}.

### 1.3 Proposition 1.8

(1) The projection pr forgets the components outside I_d(Q). It maps E^eq_Q = {w|^eq_Q(b) : w ∈ W} onto {w|_Q(b) : w ∈ W} = E_Q (`lem:local-closure` (2)). Correct.

(2) Each entry of p(a) is fixed by Aut(A/a), hence is an entry of a (no algebraicity). Since p(a) ∈ Q is increasing, p(a) = a ∘ ι, and equivariance makes ι constant. Correct.

(3) Least supports up to length d give only coordinate equivalences up to length d (`lem:least-supports-coordinates` (1)). So ker p is "J-equal", and p factors through r(a) = a ∘ ι_J. The independence of Q_I and ψ is correct (equal stabilisers and no algebraicity force b' = b), but it is not needed: Lemma 1.7 (3) for one fixed ψ already identifies the condition at I with the condition at Q_I, and (2) identifies the latter with the condition of the note. Correct.

### 1.4 Lemma 1.10 and gap G1

Parts (1) to (3) are correct. In (2), the relation ~_j is not equality: a_j ∉ S ∪ (a minus a_j), so no algebraicity gives π ∈ Aut(A/S ∪ (a minus a_j)) with π(a_j) ≠ a_j. In (3), for j ∉ J every class of "J-equal" is a union of fibres of a ↦ a ∘ δ_j.

The remark after the lemma claims that (2) can fail without no algebraicity, but it does not exhibit a case with BLin^eq_E(Q) ≠ {0}. The following lemma closes the gap.

**Lemma 1.1 (repair of G1). PROVED.** Let A = `paired` (Q × {0, 1} with the lexicographic order, the relation "lower" and the relation "paired"; README of `experiments/local-coefficients`). Let S = ∅, and let Q be the orbit of the pair ((0, 0), (0, 1)). Then BLin_F(Q) = {0} and BLin^eq_F(Q) = {v ∈ Lin_F Q : Σ v = 0} ≠ {0}.

*Proof. We identify Q with (Q, Aut(Q, <)) and use that this G-set has only two invariant equivalence relations.* Every automorphism preserves the pairs, the lower points and the order. So it induces an automorphism of (Q, <) on the first coordinates, and every automorphism of (Q, <) arises once. Hence G ≅ Aut(Q, <), and Q = {((q, 0), (q, 1)) : q ∈ Q}. The first entry of an element of Q determines the second entry, and conversely. So the relations ~_1 and ~_2 of Lemma 1.10 are equality on Q, and v_{δ_j} = 0 means v = 0. So BLin_F(Q) = {0}. The map q ↦ ((q, 0), (q, 1)) is a G-bijection from Q with the action of Aut(Q, <). The only invariant equivalence relations of this action are equality and the full relation (`eg:least-supports` (1)). So BLin^eq_F(Q) is the set of vectors with sum 0. It contains ((0, 0), (0, 1)) − ((1, 0), (1, 1)). ∎

---

## 2. Section 2 of the report: (O1), (O2), (O3)

### 2.1 Lemma 2.1 (O1)

Correct. I checked the four steps.
- Step 1: all classes have the same size, since Aut(A/S) is transitive on Q and maps classes onto classes. Two increasing tuples with the same set of entries are equal, so some a_j is not an entry of a'.
- Step 2: the duo-orbit property (`defn:duo-orbit` (1)) applies to the given pair (a, b) ∈ Δ and to D = S ∪ a ∪ a'. The entries of a' lie in D minus {a_j}, so π_j(a') = a' by (sw1).
- Step 3: the expansion of (1 − π_{k_m}) ∘ … ∘ (1 − π_{k_1}) applied to a is cog(a, b'') by `lem:switch` (3). The class-sum map commutes with each π_k ∈ Aut(A/S), so σ_~(P(a)) = R(σ_~(a − π_j(a))) = R([a] − [π_j(a)]) = 0.
- Step 4: `lem:cogs` (3).

No algebraicity is not used: the duo orbit is given.

### 2.2 Lemma 2.2 (O2)

Correct. (1) is Step 2 of Lemma 2.1 for m = 1: the switch π_1 fixes a' ≠ a, so b'' = π_1(a) ~ a' ~ a. No algebraicity is used only in (2), for the existence of a duo orbit (`lem:switches-exist`). In (3), for u ∈ ker σ_{≈_Q} with values in E, Σ_C Σ_{c ∈ C} u(c) ⊗ (c − c_C) = u − Σ_C (Σ_{c ∈ C} u(c)) ⊗ c_C = u. The reference to [09], Lemma 1.7 (1) and Corollary 1.8 is accurate: [09] proves the case "G_S primitive on Q".

### 2.3 Lemma 2.3 (O3) and error E2

Correct. G_Y contains Aut(A/D), so it is an open subgroup, and it is extremely amenable by [BPT], Lemma 13 (read: "Let G be an extremely amenable group, and let H be an open subgroup of G. Then H is extremely amenable"; this is [Ev], Theorem 1.8). The action on the finite orbit Z is continuous, since the stabiliser in G_Y of each point of Z is open (Remark 1.3 (b)). A fixed point of a transitive action on Z forces |Z| = 1. The model-theoretic paraphrase and the reference to [Ev], Lemma 3.13 (finite-dimensional subquotients carry the trivial action) are accurate.

*Error E2.* The sentence after the lemma says that (AD) for Y = ∅ "is the content of (O3) that is used below". The only later use of (AD) is in Lemma 2.5, with Y = {e}, a set with one element. (AD) for one-element sets implies (AD) for Y = ∅ (take for e the element of a sort with one element, so that G_e = G), but the converse is not clear. For example, in (Q, E, <) with n = ω, the unordered pair e = {C, D} of the classes of an increasing pair from different classes is an imaginary, and the class C has the finite G_e-orbit {C, D}; so (AD) fails for Y = {e} there. The statement of Lemma 2.5 itself is correct ("(AD) for sets Y with one element"). Repair: "(AD) for sets Y with one element is the content of (O3) that is used below."

### 2.4 Lemmas 2.4, 2.5 and 2.6

Lemma 2.4. Correct. The bijection between double cosets Aut(A/D) h Aut(A/D) and orbits of Aut(A/D) on the G-orbit of c̄ is h ↦ h(c̄): h' ∈ k h Aut(A/D) if and only if h'(c̄) = k h(c̄). So finitely many subgroups contain Aut(A/D), and the increasing chain g^i H g^(−i) stops.

Lemma 2.5. Correct. G_y = G_x by Lemma 2.4 applied to H = G_y (open) and g^(-1). Every u in the class e of x for "same stabiliser" is fixed by Aut(A/b̄) ⊆ G_x, so e is finite. The union of the classes in e is a class of an invariant relation on Q, so e is an imaginary, and the G_e-orbit of x lies in e. (AD) for Y = {e} gives G_e ⊆ G_x, and g ∈ G_e since g(e) is the class of y = g(x), which is e.

Lemma 2.6. Correct. G_x ⊆ G_{φ(x)} = h G_x h^(-1) gives equality by Lemma 2.4, hence injectivity; surjectivity holds for every G-map between imaginary orbits.

---

## 3. Section 3 of the report: Theorem 3.3

### 3.1 Definition 3.1, conditions (D1), (D2), Remark 3.2

The paraphrase of (D2) is correct: (D2) holds if and only if every finite set of point-imaginaries that defines a point-imaginary x moved by G contains an element that defines x. Remark 3.2 (b): if b ≠ a lie in one orbit and G_b ⊆ G_a, then Aut(A/b) fixes a, which contradicts no algebraicity. Remark 3.2 (c) is confirmed by Example 5.5 and Proposition 4.4 (5) with [KPT], Theorem 6.4.

### 3.2 Lemma 3.4

Correct. Transitivity: if τ ≻ τ' ≻ τ'' and τ = τ'', then there are G-maps in both directions between sorts of types τ and τ', so they are bijective (Lemma 2.6 (2)) and τ = τ'. (2) follows from Lemma 2.6 (1). (3): a G-map from a sort with one element has a G-fixed image, so its target has one element. So the type τ_N of the sorts with one element is below every other type, and every linear extension puts it last. Hence the sorts I_k with k < N have at least two elements, as the proof of Theorem 3.3 uses.

### 3.3 Convention 3.5

Correct. By Lemma 1.7 (2), every imaginary orbit I with J_1(I) ≠ ∅ is isomorphic to O/ker p for an orbit O = Q_i of points, that is, to a sort. N_1 = {0}: the (Q_i, ψ)-component of c_l(v), for a bijective G-map ψ : Q_i → I_l, is the transport of v|_{Q_i}.

### 3.4 Definition 3.6 and Lemma 3.7

Correct. (1): G has finitely many orbits on X × X, since X × X is the image of Q_i × Q_i ⊆ A^2. The argument is that of `lem:duo-orbit-exists`. (2): P_{g(x)} = g(P_x), since G_{g(y)} = g G_y g^(-1). (3): with Y = ∅, (x, π(x)) = h(x, x') for some h ∈ G, so x' = h^(-1)(π(x)) ≠ h^(-1)(x) = x. (4): the direction from Definition 3.6 to `defn:twin-pair` uses no algebraicity (a point b ≠ a does not define a); the converse direction uses a point c_y ≠ a of each y ∈ Y, which defines y. Parts (2) to (4) do not need (D2); this is harmless.

### 3.5 Lemma 3.8

Correct. (1): an element y ≠ x of X with y ≈ x exists since ≈ is not equality and G is transitive on X; y ∈ P_x by (D1); Definition 3.6 with Y = {y} gives π ∈ G_y, and π(x) ≈ π(y) = y ≈ x; an element g ∈ G_x with g(π(x)) = x' gives x' ≈ x. (3) is the chain argument of Lemma 2.2 (3), with values in E.

### 3.6 Lemma 3.9

Correct. I recomputed the component: for a class C' of ≈, Σ_{e ∈ C'} p_*(v|_Q)(e) = Σ { v(a) : s(p(a)) = C' } = (s ∘ p)_*(v|_Q)(C'). The map ψ ∘ s ∘ p : Q → I_l is a G-map, so (Q, ψ ∘ s ∘ p) ∈ J_1(I_l), and ψ ∘ s is a non-injective G-map from I_k to I_l, so l > k by Lemma 3.4 (2) and (3).

### 3.7 Lemma 3.10

This is the step where an error would most likely hide. I found none.
- Every element y of I_l with c_l(w_0)(y) ≠ 0 has the form p(a) with a ∈ D and (Q, p) ∈ J_1(I_l), since the components of c_l(w_0)(y) are sums of w_0(a) over the a with p(a) = y. So Y is finite (Lemma 1.7 (1)).
- If such a y is not in Y, then y defines x, and r(g(y)) = g(x) is a well-defined G-map from I_l to I_k. If r is not injective, then τ_l ≻ τ_k, so l < k. If r is injective, it is bijective, so τ_l = τ_k and l = k, and then y = x by (D1).
- So π fixes every element in the support of c_l(w_0) for l > k, and every such element other than x for l = k. Since π acts on F^{J_1(I_l)} ⊗ Lin_F I_l by id ⊗ π, π(c_l(w_0)) = c_l(w_0) for l > k, and c_k(w_0) − π(c_k(w_0)) = λ ⊗ (x − π(x)), whether or not π(x) lies in the support.
- π need not fix the atoms of w_0. This is not needed: only the coefficients c_l with l ≥ k matter, and the coefficients c_l with l < k are not controlled, which the induction allows.

### 3.8 Proof of Theorem 3.3

Correct. In the step k < N, v ∈ N_{k+1} gives c_l(v) = 0 for l > k, which is the hypothesis of Lemma 3.9. The vectors w_r of Lemma 3.10 lie in N_{k+1}, so v − w ∈ N_k ∩ W^eq. In the step k = N, c_N(v − w) = 0 since I_N has one element. I checked that no step uses no algebraicity or the Ramsey property: no algebraicity enters only Lemma 3.7 (4) and Remark 3.2 (b), which the proof does not use; oligomorphy enters Lemma 1.7, Lemma 2.4 and Lemma 3.7 (1).

### 3.9 Corollary 3.11, Remarks 3.12 and 3.13, nit N1

Corollary 3.11 is correct: Lemma 2.3 gives (AD), and Lemma 2.5 gives (D1) for every imaginary orbit, in particular for every sort.

Remark 3.12 (c). I checked that `paired` satisfies (D1) and (D2). The sorts are the lower points L, the upper points U and two sorts with one element (L/full and U/full); the orbits L and U have only equality and the full relation (G ≅ Aut(Q, <)). For x = (q, 0), P_x consists of the points (q', i) with q' ≠ q and the two elements of the sorts with one element. For finite Y ⊆ P_x, G_Y = Aut(Q/F) for a finite set F ∌ q, which moves q. So (D2) holds, and (D1) holds since Aut(Q/q) ⊆ Aut(Q/q') only for q = q'. Section 8 tests the conclusion W = W^eq on finite instances.

Remark 3.13. Correct. For n = 3 and Y = {C_2, C_3}: each C_j with j ≥ 2 is in P_{C_1} (a transposition of C_1 and the third class fixes C_j, Lemma 4.2 (1)), and G_Y fixes C_1. So no pair (C_1, x') is a twin pair, Cog_F(X) = {0}, and BLin^eq_F(X) is the plane of the vectors with sum 0 (G acts on X as S_3, so equality and X × X are the only invariant relations).

Nit N1: see Section 0.

---

## 4. Section 4 of the report: examples

### 4.1 Setting 4.1

Entry 30 of `tab:list` is stated for 2 ≤ n ≤ ω and lies in the list of structures with no algebraicity. The citations hold: [KPT], Section 6 (A), the paragraph on the classes of type (iv) EQ_n, says that the limit has exactly n dense classes and that Aut(F) acts continuously and without fixed point on the finite discrete set of classes, so it is not extremely amenable (then the age is not a Ramsey class by `thm:kpt`); [KPT], Theorem 6.4, says that OEQ does not have the Ramsey property.

### 4.2 Lemma 4.2

Correct. A good partial map preserves E because τ is a bijection of the classes. Each class meets every non-empty open interval of (Q, <), also an unbounded one, so the forth and the back steps work. The induced map satisfies g(C) ⊆ τ(C) for every class, and equality holds since g and τ are bijections. In (2), the invariant relation that contains a pair from different classes contains E, by a ~ c ~ b (here n ≥ 2 is used).

### 4.3 Proposition 4.3 and error E1

The classification of the permutation-invariant subspaces U ≠ 0 is correct: if u(C) ≠ u(C'), then u − t(u) = (u(C) − u(C')) · (C − C'), so U contains Aug; otherwise U consists of constant vectors. The use of `lem:minimality` and Lemma 2.2 (2), (3) gives Cog_F(A) = ker σ ⊆ W for every W ≠ 0, so W = σ^(-1)(σ(W)).

*Error E1.* σ(W) can be 0 (for W = Cog). The correct statement: the non-zero equivariant subspaces are the sets σ^(-1)(U), where U is a subspace of Lin_F X invariant under all permutations of X; these U are 0, Aug, Lin_F X, and for n finite also T. This gives exactly the list in the last paragraph of the proposition. For n = 2 and characteristic 2 one has T = Aug, so W_T = BLin(A); this coincidence does not affect any later claim, since Proposition 4.4 (2) treats n = 2 directly.

### 4.4 Proposition 4.4

I recomputed all parts.

(1) For n ≥ 3 (finite or ω), a G-map A → X sends a to a class fixed by all permutations of X that fix [a] (Lemma 4.2 (1) with F_0 = {a}); for C ≠ [a] some such transposition moves C (it exchanges C with a third class). So q is the only G-map. For n = 2, q and q^c are the G-maps, and the (A, q^c)-component at C is s_{C'}(v).

(2), (3) For each subspace I recomputed E^eq_A, E^eq_X and E^eq_⋆. The key case: for 3 ≤ n < ω and W = W_T, the vector w = one point of each class has all class sums 1, and the coefficient at ⋆ of a vector of W_T is n·s. So W_T^eq = Lin_F A if the characteristic does not divide n, and W_T^eq = BLin(A) otherwise. A point a (first case) or a − b with [a] ≠ [b] (second case) lies in W_T^eq and not in W_T; for a − b, the class sums are 1, −1 and 0, and they are not all equal since n ≥ 3.

*The counterexample of the program, by hand.* Let n = 3, let the generator be a + b + c with one point in each class, and let S = {x, y} with x, y in different classes C_1, C_2. The translates of a + b + c span W_T: their differences give all a − a' with a E a', that is, ker σ, and σ(a + b + c) = (1, 1, 1). A vector αx + βy has class sums (α, β, 0), so W_T ∩ V_S = {0}. Over F_2, W_T^eq ∩ V_S = V_S (dimension 2). Over F_3, W_T^eq ∩ V_S is spanned by x − y (dimension 1). This is the first counterexample that the program prints.

(5) I checked the five arguments. At a point a, the map that fixes F_1 and sends a to a' ∈ [a] (same order type over F_1) is a partial isomorphism, and it fixes every class in Y because it fixes a point c_C of each. At a class C with n = ω, the transposition of C with a class C'' that meets neither Y nor the points of Y fixes everything in Y. For n = 2, every point and the other class define C, so P_C ⊆ {⋆}. For 3 ≤ n < ω, Y = {C_2, …, C_n} ⊆ P_{C_1} defines C_1.

### 4.5 Proposition 4.7

Correct. The citations hold: [KPT], Section 6 (A), the paragraph before Theorem 6.6, identifies the Fraïssé limit of the convexly ordered finite equivalence relations with (Q^2, E, <_ℓ); Theorem 6.6 says that its automorphism group is extremely amenable, and its proof gives the isomorphism Θ(π) = (f_π, g_π) with Aut(Q, <) ⋉ Aut(Q, <)^Q; Corollary 6.8 says that the class has the Ramsey property ("By 6.7 and 6.1", where Theorem 6.1 is the equivalence of extreme amenability and the Ramsey property for Fraïssé order classes). I checked (1) to (4): the automorphisms (id, g) give no algebraicity and the supports {a}, {b} of a class; the orbits of pairs of distinct points are determined by the order and E; (D2) at a point uses (id, g) with g_r fixing the finitely many second coordinates of Y in I_r; (D2) at a class uses (r', s') ↦ (f(r'), s') with f fixing the first coordinates of Y. In (4), A_c is one orbit, `lem:minimality` and Lemma 2.2 give Cog_F(A_c) = ker σ, and the Aut(Q, <)-invariant subspaces of Lin_F X are 0, Aug and Lin_F X.

### 4.6 Example 4.8

Correct. I checked that the maps (r, s, t) ↦ (f(r), g_r(s), h_{r,s}(t)) are exactly the automorphisms and that they extend every isomorphism between finite substructures (the induced maps on first coordinates, on second coordinates inside each E_2-class, and on third coordinates inside each E_1-class are well defined and order preserving). I checked the list of invariant relations (equality, E_1, E_2, full): a relation that contains pairs of the type "E_2 but not E_1" or "not E_2" contains, by composition, pairs of the other types below it. I checked the description of definability for the three kinds of point-imaginaries case by case (move the first, the second or the third coordinate). The Ramsey property: the automorphism group equals that of the blow-up of (Q^2, E, <_ℓ) at level 1 (Definition 5.1, the order is the lexicographic order of Q^3), so it is extremely amenable by Proposition 5.2 (3), and [KPT], Theorem 4.8, applies to A_nest, which is homogeneous with a linear order.

### 4.7 Remark 4.9

This remark states its own conditions ("assume…", "if it has no algebraicity", "not verified"). It makes no PROVED claim. Its conclusion for d = 1 is correct under these conditions.

---

## 5. Section 5 of the report: blow-ups

### 5.1 Proposition 5.2

(1) Correct. The relations R_t with k = 2 express "same fibre", so f induces f_X. Since k_0 ≥ 2 and k_0 is at least every arity of B, the types of concatenations of at most k_0 tuples record all equalities between entries and all relations of B among entries. So g is a well-defined injective partial isomorphism of B, and h ∈ Aut(B) extends it. The map (x, r) ↦ (h(x), φ_x(r)) is a bijection that preserves every R_t, P and <, and extends f. No algebraicity: the maps that move only inside the fibre of x.

(2) Correct. Every point of B is an entry of some increasing d-tuple, since B is infinite. Continuity of ρ and σ: fixing finitely many points (x_i, r_i) forces ρ(π) to fix the entries of the x_i; conversely, σ^(-1) of a basic stabiliser contains Aut(B/entries).

(3) Correct. [KPT], Lemma 6.7 (iii) (products) gives N extremely amenable; G/N ≅ Aut(B) as topological groups (the inverse of h ↦ σ(h)N is induced by the continuous map ρ); [KPT], Lemma 6.7 (ii) needs N closed and normal, which holds since N = ker ρ with ρ continuous; [KPT], Theorem 4.8, is an equivalence, and the direction (i) ⇒ (ii) is used here. I read Lemma 6.7 and Theorem 4.8 in `kpt.txt`.

(4) Correct. If (x, r) ~ (y, s) with x ≠ y, then φ ∈ N with φ_x = id and φ_y(s) = s' ≠ s gives (y, s) ~ (y, s'). G is transitive on the increasing pairs inside the fibres over O.

(5) Correct. `lem:extraction` (1) and (2) with m = m' = 1, applied to the restrictions of w to the orbits of points, give P(w) = w(a) · (a − b) ∈ W. The argument of `lem:minimality` then gives all cogs of O × Q, and Lemma 2.2 (3) identifies Cog_F(O × Q) with the vectors of ker q supported in O × Q.

(6) Correct. I checked the two kinds of imaginary orbits. If some (O × Q, p) ∈ J_1(I) is injective, then N acts non-trivially on I, every map in J_1(I) is injective (a non-injective map factors through q by (4) and makes N act trivially), and two bijective G-maps from orbits of points to I differ by a bijective G-map O' × Q → O × Q, which is the identity by no algebraicity. Then E^eq_I = F for q^(-1)(W_1), so the condition is empty. Otherwise every map factors through q, and p_*(v|_{O × Q}) = p'_*(q(v)|_O). Since q is surjective, E^eq_I(q^(-1)(W_1)) = E^eq_I(W_1). Remark N2 concerns only the wording "I is an imaginary orbit of B".

### 5.2 Corollary 5.3 and Remark 5.4

Correct. For d = 0, J_0({()}) = {({()}, id)} and the coefficient is v(()), so W^eq = W. For d ≥ 1, B_d[Q] satisfies the hypotheses of (a) by Proposition 5.2 (1) and (3), and (6) transfers the conclusion. The last claim follows from Proposition 1.8 (3). Remark 5.4 does not overstate: a positive answer to (a) implies `conj:ramsey` for every d, also for structures with least supports up to length d only.

### 5.3 Example 5.5

Correct. (D2) fails: with x, y_1, y_2 the fibres of (2, 3), (1, 2), (3, 4), G_{y_1} = ρ^(-1)(Aut(Q/{1, 2})) moves 3, G_{y_2} moves 2, and G_{y_1, y_2} fixes 1, 2, 3, 4. The proof of W = W^eq is correct: W ≠ 0 contains ker q by (5), (6) reduces to W_1 = W_1^eq, Proposition 1.8 (3) applies since Ord has no algebraicity and least supports ([BKL], Corollary 9.5, read: "The total order symmetry admits least supports"), and Ŵ_1 = W_1 is [YBK], Theorem 8.14, for Ord and d = 2, as recorded in `rmk:conj-known`; binom(Q, 2) is one orbit, the case treated in [YBK], Appendix F.

---

## 6. Section 6 of the report

Remark 6.1 is correct: under no algebraicity and least supports up to length 1, the sorts are the orbits of points and the sorts with one element, (D1) and (D2) reduce to no algebraicity, and Theorem 3.3 with Proposition 1.8 (3) gives W = W^eq = Ŵ for d = 1, as `cor:degree-one` does. The open questions of Section 6.1 are stated as open. The remark in 6.1 (2) on the permutation of J_1(X) induced by a G-automorphism φ of X is correct: (O, p) ↦ (O, φ ∘ p) maps the components of w|^eq_X(e) to those of w|^eq_X(φ(e)). The suggestions of Section 6.2 agree with the results checked above.

---

## 7. Section 7 of the report: the computations reproduced

I ran `cargo run --release --example imaginaries_d1 3 5` and `… 4 4` in `experiments/local-coefficients` (4 s and 9 s). Both tables agree with Section 7 in every entry, and the first counterexample is the one of Section 4.4 above. The counts of structures with k ≤ 5 points are [1, 2, 4, 8, 16] (n = 2 and convex), [1, 2, 5, 14, 41] (n = 3) and [1, 2, 5, 15, 52] (n = ω), as stated.

I reviewed the code of `examples/imaginaries_d1.rs`.
- The local side of the note gives the conditions at the points and at the sort with one element. For these structures there is one orbit of points and no algebraicity, so these are the conditions of W^eq at A and at {⋆} (Proposition 1.8 (2)).
- The class conditions are correct. For n ≠ 2, E^eq_X is F if some class sum of the generator is not 0, and 0 otherwise. For n = 2, E^eq_X is spanned by (s_1, s_2) and (s_2, s_1); the annihilator is invariant under the exchange of the entries, so one family of rows covers the coefficients at both classes, including a class that S does not meet.
- "W ≠ W^eq" is reported only when the complete search of method C gives a space of smaller dimension than W^eq ∩ V_S. Method C contains W ∩ V_S for every structure, so this is a proof. The program asserts that every window translate and the whole bound of method C lie in W^eq ∩ V_S; no assertion failed.
- The explanation of the undecided instances for n = 3 over F_2 (S inside one class C_1) is correct. There W_T ∩ V_S is the set of vectors with sum 0, and W_T^eq ∩ V_S = V_S, so the true answer is W ≠ W^eq. The orbits of Aut(A/S) on points are the points of S, the points of C_1 in each interval of S, and the points of C_2 ∪ C_3 in each interval of S (an automorphism over S can exchange C_2 and C_3, Lemma 4.2 (1)). A linear function of Ω_S that vanishes on ker σ ⊆ W_T is constant on the orbits inside C_1 and constant on the orbits inside C_2 ∪ C_3, so it is α s_{C_1} + γ (s_{C_2} + s_{C_3}). On W_T it equals (α + 2γ) s = α s over F_2. So it vanishes on W_T only if α = 0, and then it vanishes at every x ∈ S. Hence method C cannot separate, and the instance stays undecided. These instances are not claimed as results.

---

## 8. An independent computation: the structure `paired`

Remark 3.12 (c) claims that Theorem 3.3 applies to `paired`, which has algebraicity, and that W = W^eq for d = 1 although W ≠ Ŵ for some W. The program `experiments/local-coefficients/examples/check11a_paired_d1.rs` (written in the first run of this check) tests this. It computes W^eq ∩ V_S from my own description of the imaginary local coefficients of `paired` for d = 1, not from the report:
- up to isomorphism the sorts with J_1 ≠ ∅ are L (lower points; U is isomorphic to L by the partner map) and the sort {⋆} with one element;
- J_1(L) = {(L, id), (U, partner)}, since Aut(Q/q) fixes only (q, 0) in L; J_1({⋆}) = {(L, const), (U, const)};
- so the coefficient at a unit q is (v(q, 0), v(q, 1)) ∈ F^2, and the coefficient at ⋆ is (Σ_L v, Σ_U v).

It computes W ∩ V_S by the complete search of the criterion of Evans, which is exact here: Aut(`paired`) ≅ Aut(Q, <) is extremely amenable, and `paired` is homogeneous with a linear order, so its age is a Ramsey class by [KPT], Theorem 4.8. It computes Ŵ ∩ V_S by the local side of the note.

**Result. COMPUTED.** All generators up to a scalar factor with at most k points, all structures S with at most 4 points:

| field | (k, s) | instances | search incomplete | W = W^eq | W ≠ W^eq | W^eq ⊄ Ŵ | W ≠ Ŵ |
|---|---|---|---|---|---|---|---|
| F_2 | (3, 4) | 912 | 0 | 912 | 0 | 0 | 45 |
| F_3 | (3, 4) | 2880 | 0 | 2880 | 0 | 0 | 90 |
| F_5 | (2, 4) | 1056 | 0 | 1056 | 0 | 0 | 180 |

Control (environment variable `MUTANT`): if the coupling of the two entries of the pair (v(q, 0), v(q, 1)) is removed, the conditions become those of the note at the points, and the program then reports W ≠ "W^eq" in exactly 45, 90 and 180 instances, the instances with W ≠ Ŵ. So the coupled condition at a unit is what restores W = W^eq here. This agrees with Remark 3.12 (c) and Theorem 3.3.

Command: `cargo run --release --example check11a_paired_d1 3 4` (5 s), and the same with `MUTANT=1`.

### 8.2 A new test structure: the doubled convex equivalence relation

To test Theorem 3.3 where algebraicity and a non-trivial imaginary sort occur together, I wrote `experiments/local-coefficients/examples/check11a_paired_convex_d1.rs`. The structure is A = Q × Q × {0, 1} with the lexicographic order, the relation "lower" (third coordinate 0), the relation "paired" (equal first two coordinates) and E (equal first coordinates).

**Lemma 8.1. PROVED.** (1) A is homogeneous, its automorphisms are the maps (r, s, i) ↦ (f(r), g_r(s), i) with (f, g) an automorphism of (Q^2, E, <_ℓ), and its age is a Ramsey class. (2) A has algebraicity and does not have least supports up to length 1. (3) A satisfies (D1) and (D2). (4) For d = 1, the imaginary local coefficients of v are the pairs (v(r, s, 0), v(r, s, 1)) at the units (r, s), the pairs (sum of v over the lower points of class r, sum over the upper points of class r) at the classes r, and the pair (Σ_L v, Σ_U v) at the sort with one element.

*Proof. Everything reduces to (Q^2, E, <_ℓ), whose points are the units.* (1) An automorphism maps pairs to pairs and lower points to lower points, so it acts on the units; this action preserves the lexicographic order and E, and it determines the automorphism. Let f be an isomorphism between finite substructures. Add to its domain the partners of its points, and map them to the partners of the images; partners are adjacent in the order, so the extension is still an isomorphism. The induced map on units is an isomorphism between finite substructures of (Q^2, E, <_ℓ). It extends to an automorphism of (Q^2, E, <_ℓ) (Prop. 4.7, which uses [KPT], Section 6 (A)), and the doubled map extends f. So the automorphism group is topologically isomorphic to Aut(Q^2, E, <_ℓ), which is extremely amenable ([KPT], Theorem 6.6), and [KPT], Theorem 4.8, gives the Ramsey property. (2) The automorphisms that fix (r, s, 0) fix (r, s, 1). Each class has the supports {a} and {b} for two of its points and no least support, as in Prop. 4.7 (1). (3) The orbits L and U of the lower and the upper points are, as G-sets, the points of (Q^2, E, <_ℓ), so their invariant relations are equality, E and the full relation. A point is defined exactly by itself and its partner; the class r (in L/E or in U/E) is defined exactly by the points of class r and by the class r in the other sort. With these sets P_x, the arguments of Prop. 4.7 (3) (move the second coordinate inside one class, or move the first coordinate) give (D1) and (D2). (4) G_{(r,s,0)} = G_{(r,s,1)} fixes, among the lower points, only (r, s, 0), and among the classes only r. So J_1(L) = {(L, id), (U, partner)}, J_1(X) = {(L, class), (U, class)} and J_1({⋆}) = {(L, const), (U, const)}, and these sorts represent all types. ∎

So Theorem 3.3 predicts W = W^eq for every W and d = 1, while W ≠ Ŵ can occur (algebraicity and no least supports). The program computes W^eq ∩ V_S from Lemma 8.1 (4), W ∩ V_S by the complete search of the criterion of Evans (exact by (1)), and Ŵ ∩ V_S by the local side of the note. It checks that the age is hereditary and has amalgamation but not strong amalgamation (algebraicity), and that the numbers of structures with 1, …, 5 points are 2, 9, 40, 178, 792 (the generating function (2x + x^2)/(1 − 4x − 2x^2): convex classes filled with units "lower", "upper" and "pair").

**Result. COMPUTED.** All generators up to a scalar factor with at most k points, all S with at most s points:

| field | (k, s) | instances | search incomplete | W = W^eq | W ≠ W^eq | W^eq ⊄ Ŵ | W ≠ Ŵ |
|---|---|---|---|---|---|---|---|
| F_2 | (2, 3) | 561 | 0 | 561 | 0 | 0 | 138 |
| F_3 | (2, 3) | 1020 | 0 | 1020 | 0 | 0 | 250 |

Controls (environment variable `CONTROL`), each a coarser closure: decoupling the pair at the units gives W ≠ closure in 32 (F_2) and 64 (F_3) instances; decoupling the pair at the classes gives 64 and 128; dropping the conditions at the classes gives 90 and 154. So each part of W^eq is needed here, and the exact W^eq gives no counterexample. This agrees with Theorem 3.3.

Command: `cargo run --release --example check11a_paired_convex_d1 2 3` (13 s); the same with `CONTROL=decouple-units`, `CONTROL=decouple-classes` or `CONTROL=no-classes`.

---

## 9. Global checks

I asked whether an argument of the report, unchanged, proves something known to be false.

1. **Theorem 3.3 and (Q, E, <) with 3 ≤ n < ω.** W_T ≠ W_T^eq there (Section 4.4). The structure has no algebraicity and satisfies (D1), so the proof must break at (D2). It does: in Lemma 3.7 (1), the sort X of the classes has no twin pairs (Remark 3.13), so Lemma 3.8 (3) fails for X (Cog_F(X) = {0} ≠ BLin^eq_F(X)) and Lemma 3.10 has nothing to lift. The type of X comes before the type of {⋆}, so the induction of Theorem 3.3 needs this step. Correct behaviour.
2. **(Q, E, <) with n = 2.** (D1) fails, and the report does not apply Theorem 3.3; it proves W = W^eq directly. No conflict.
3. **Blow-ups of A_1, …, A_4.** By [04] and [02], A_1, …, A_4 have no algebraicity, are primitive on tuples up to length 2 (so they have only coordinate equivalences, hence least supports, up to length 2 by `lem:least-supports-coordinates` (2)), and W ≠ Ŵ for some W at d = 2. By Proposition 1.8 (3), W ≠ W^eq there. By Proposition 5.2 (1) and (6), (A_i)_2[Q] has no algebraicity and a subspace with W ≠ W^eq for d = 1. Condition (D2) fails for (A_i)_2[Q] by the argument of Example 5.5: for a_1 < a_2 < a_3 < a_4, the fibres of (a_1, a_2) and (a_3, a_4) lie in P_x for the fibre x of (a_2, a_3) (no algebraicity of A_i), and together they define x. So Theorem 3.3 does not apply. These structures are not Ramsey ([02]), so Corollary 3.11 does not apply either. No conflict.
4. **Corollary 5.3 for non-Ramsey structures.** Proposition 5.2 (6) does not use the Ramsey property, so it transfers the counterexamples of items 1 and 3 between levels; Proposition 5.2 (3) is the only place where the Ramsey property enters, and it is a correct transfer of extreme amenability. No conflict.
5. **Lemma 2.1 and Lemma 2.2.** For (Q, E, <) with n = 3 and S = ∅, Lemma 2.2 gives Cog = BLin^eq = ker σ_E, the vectors with class sums 0. This is correct: E and the full relation are the invariant relations other than equality, and ker σ_E is contained in the set of vectors with sum 0.
6. **Corollary 3.11 and the other reports.** Corollary 3.11 predicts W = W^eq for d = 1 for the convexly ordered equivalence relation and for two nested convex equivalence relations. The independent program of [11d] (which finds the sorts by itself) reports no instance with W ≠ W^eq for these structures at d = 1, and it reproduces the tables of Section 7.
7. **(Q, E, <) with n = ω at d = 2.** [11c], Proposition 8.6 (not checked here), claims W ≠ W^eq for this structure, d = 2 and characteristic 2. This does not contradict the report. Theorem 3.3 and Proposition 4.4 concern d = 1 only. By Proposition 5.2 (6), the claim of [11c] would give a counterexample for d = 1 in the blow-up B_2[Q] of B = (Q, E, <), and B_2[Q] fails (D2) by the argument of item 3. It also shows (if correct) that (D1) and (D2) for the point-imaginaries do not give W = W^eq for d = 2, which agrees with the report's open question 6.1 (3). One sentence of the report should then name d = 1 explicitly (nit N3, Section 0).

---

## 10. Citations checked

| cited statement | place | read | used in | verdict |
|---|---|---|---|---|
| Aut of a Fraïssé order limit is extremely amenable iff the class has the Ramsey property | [KPT], Theorem 4.8 (and Theorem 6.1) | yes | Lemma 2.3 (via `thm:kpt`), Prop. 5.2 (3), Ex. 4.8 | correct, both directions stated |
| open subgroups of extremely amenable groups are extremely amenable | [BPT], Lemma 13 = [Ev], Theorem 1.8 | yes | Lemma 2.3 | correct |
| finite-dimensional subquotients carry the trivial action | [Ev], Lemma 3.13 | yes | comment after Lemma 2.3 | correct ("related statement") |
| EQ_n, n ≥ 2: Aut acts without fixed point on the n classes | [KPT], Section 6 (A), type (iv) | yes | Setting 4.1 | correct |
| OEQ is not Ramsey | [KPT], Theorem 6.4 | yes | Setting 4.1, Remark 3.2 (c) | correct |
| Aut(Q, <) is extremely amenable | [KPT], Theorem 6.5 | yes | Prop. 5.2 (3), Ex. 4.8 | correct |
| Aut(Q^2, E, <_ℓ) is extremely amenable; Θ is an isomorphism with Aut(Q, <) ⋉ Aut(Q, <)^Q | [KPT], Theorem 6.6 and its proof | yes | Setting 4.6, Prop. 4.7 | correct |
| closure properties (ii) closed normal subgroups, (iii) products | [KPT], Lemma 6.7 | yes | Prop. 5.2 (3), Ex. 4.8 | correct |
| convexly ordered finite equivalence relations are a Ramsey class | [KPT], Corollary 6.8 | yes | Setting 4.6 | correct |
| the total order symmetry admits least supports | [BKL], Corollary 9.5 | yes | Ex. 5.5 | correct |
| the conjecture holds for Ord, every d | [YBK], Theorem 8.14, via `rmk:conj-known` | the note's record | Ex. 5.5 | correctly marked CITED |
| Lemma 2.2 for S = ∅, E = F with primitivity | [09], Lemma 1.7 (1), Corollary 1.8 | yes | comment after Lemma 2.2 | correct |

---

## 11. Third run: re-verification

The third run started from this file. It did not trust the verdicts above. It re-read the places of the note and of the cited papers on which the proofs of the report depend, it re-derived the main proofs, it reran all programs, and it ran one more global check.

### 11.1 Places of the note on which the proofs depend

I read each place in `experiment.tex` and compared it with its use in the report.

| place in the note | what it says (as used) | used in the report | verdict |
|---|---|---|---|
| `defn:no-algebraicity` | for finite S and a ∉ S, the orbit of a under Aut(A/S) is infinite | Prop. 1.8 (2), Lemma 1.10 (2), Prop. 5.2 (1), (6) | used correctly |
| `defn:least-supports`, `lem:least-supports-coordinates` (1) | Aut(A)-invariant relations on orbits of tuples of length at most d; least supports imply coordinate equivalences | Prop. 1.8 (3) | used correctly; only G-invariant relations (S = ∅) are needed there |
| `rmk:supports` (1), (2), (4) | classes move to classes; the entries of a tuple support its class; two relations with a common class are equal | Def. 1.2, Remark 1.3 (b), Def. 3.1 (disjointness of the sorts) | used correctly |
| `defn:local-coefficients`, `defn:instance`, `conv:local-coefficients` | I_d(Q) is the set of pairs (O, ι) with O ∘ ι ⊆ Q, ι increasing; Ŵ uses the orbits (S = ∅) of length at most d | Example 1.5 (a), Prop. 1.8 | used correctly |
| `defn:balanced` (3) | BLin_E(Q) is the set of v with v_ι = 0 for all ι ∈ Inj(m − 1, m) = {δ_1, …, δ_m} | Lemma 1.10 | used correctly |
| `defn:switch`, `lem:switch` (1), (3) | (sw1) π_j fixes D minus {a_j}; a composition of the π_k, k ∈ K, **in any order**, maps a to the mixed tuple (a \| b)_K | Lemma 2.1, Steps 2 and 3 | used correctly; "in any order" is in the statement of `lem:switch` (3) |
| `defn:duo-orbit` (1) | for **every** pair (a', b') of Δ and every finite D ⊇ S ∪ a' there is a switch b'' of a' over D with (a', b'') ∈ Δ | Lemma 2.1, Step 2 (D = S ∪ a ∪ a') | used correctly |
| `lem:cogs` (1), (3) | a ≠ b for a duo pair; π(cog(a, b)) = cog(π(a), π(b)) | Lemma 2.1, Step 4; Lemma 2.2 (2) | used correctly |
| `lem:switches-exist` | under no algebraicity every S-orbit has a duo orbit | Lemma 2.2 (2); Prop. 5.2 (5) | used correctly; this is the only place where no algebraicity enters Lemma 2.2 |
| `defn:twin-pair` | (z, z') is a twin pair over S iff z' is in the S-orbit of z and for every finite D ⊇ S ∪ {z} some π fixes D minus {z}, moves z and has (z, π(z)) in the Aut(A/S)-orbit of (z, z') | Lemma 3.7 (4) | used correctly |
| `lem:extraction` (1), (2), `lem:minimality` | for an orbit Q (S = ∅) and V ⊆ Lin_F Q equivariant and non-zero, Cog_F(Q) ⊆ V; **no hypothesis of no algebraicity** | Prop. 4.3, Prop. 4.7 (4), Prop. 5.2 (5) | used correctly; in Prop. 5.2 (5) the vector w may have atoms on several orbits, and `lem:extraction` (2) with m = m' = 1 kills the other orbits |
| `lem:degree-one`, `cor:degree-one` | under no algebraicity, BLin = Cog on an orbit of points iff it is primitive; least supports up to length 1 iff W = Ŵ for d ≤ 1 | Remark 6.1, Remark 4.9, Section 6.2 (2) | used correctly |
| `rmk:counterexample-general` | one orbit of points, an invariant equivalence relation with at least two classes and a class with two elements give W ≠ Ŵ for W = ker σ | Prop. 4.4 (4), Prop. 4.7 (4) | used correctly |
| `conj:ramsey`, `rmk:ramsey-main` (1) | the conjecture assumes least supports **up to length d** only; the note says: "We do not know whether least supports up to length d are enough for one d" | Corollary 5.3 (last claim), Remark 5.4 | used correctly; the claim of Remark 5.4 about the open case is accurate |
| `thm:kpt` | states only "Ramsey implies Aut(A/X) extremely amenable"; its proof explains that the Ramsey property of [KPT] for the age is equivalent to `defn:ramsey-class` | Lemma 2.3 (direction Ramsey ⇒ EA); Prop. 5.2 (3) and Ex. 4.8 (direction EA ⇒ Ramsey, taken from [KPT], Theorem 4.8, (i) ⇒ (ii), with the translation in the proof of `thm:kpt`) | used correctly |

### 11.2 Citations re-read

I read each cited statement again in the downloaded texts (`scratchpad/dl`).
- [KPT] (`kpt.txt`): Theorem 4.8 (line 1109; for a Fraïssé order class K, Aut(Flim K) is extremely amenable iff K has the Ramsey property); Section 6 (A), the paragraph on type (iv) EQ_n, n ≥ 2 (the limit has exactly n dense classes, and Aut acts continuously and without fixed point on the finite set of classes); Theorem 6.4 (line 1302); Theorem 6.5 (line 1318); Theorem 6.6 (line 1338) and its proof (Θ is a topological isomorphism with Aut(Q, <) ⋉ Aut(Q, <)^Q); Lemma 6.7 (line 1352; (ii) closed normal subgroup N with N and G/N extremely amenable; (iii) arbitrary products); Corollary 6.8 (line 1382). All as cited.
- [BPT] (`bpt.txt`, line 381): Lemma 13, an open subgroup of an extremely amenable group is extremely amenable. [Ev] (`evans.txt`): Theorem 1.8 (line 346) is this lemma; Lemma 3.13 (line 860) is the statement on finite-dimensional subquotients; Section 1.3 has the paragraphs "Permutation groups" (line 194) and "Model theory" (line 229). [BKL] (`bkl.txt`, line 1363): Corollary 9.5, "The total order symmetry admits least supports". All as cited.

### 11.3 Re-derivation of the main proofs

I re-derived the following proofs line by line, without using Sections 1 to 10 above. I found no new error.
- *Theorem 3.3.* Lemma 3.4 (the one-element type is minimal, since a G-map from a one-element sort has a G-fixed image; so it can be put last, and I_k has two or more elements for k < N); Lemma 3.7 (1) (finitely many G-orbits on X × X, and the exhaustion Y_1 ⊆ Y_2 ⊆ … of the countable set P_x); Lemma 3.8 (1) (the element y ≈ x, y ≠ x, lies in P_x by (D1)); Lemma 3.9 (I_k/≈ is isomorphic to the sort Q_i/~', where ~' is the preimage of ≈); Lemma 3.10 (an atom y ∉ Y of c_l(w_0), l ≥ k, defines x; the map g(y) ↦ g(x) is a G-map I_l → I_k; it is bijective since l ≥ k; so l = k, I_l = I_k and y = x by (D1); the group acts on F^{J_1(I_l)} ⊗ Lin_F I_l by id ⊗ π, by the formula of Lemma 1.6 (1)); the induction (N_1 = {0}; the case k = N; the case k < N).
- *Proposition 5.2 and Corollary 5.3.* (1) The map g on the entries is well defined and preserves the relations of B because k_0 ≥ 2 is at least every arity of B; the automorphism is σ(h) composed with an element of N. (3) G/N ≅ Aut(B) as topological groups, since σ is a continuous section of ρ. (4) The element φ ∈ N with φ_x = id and φ_y(s) ≠ s. (6) For an imaginary orbit I of A with J_1(I) ≠ ∅, N acts on I either trivially (then every map in J_1(I) factors through the fibres, the action of G on I factors through ρ, and (O × Q, p' ∘ q_O) ↦ (O, p') is a bijection onto J_d of the corresponding imaginary orbit of B, with equal push-forwards) or not (then every map in J_1(I) is bijective, J_1(I) has one element by no algebraicity of A, and E^eq_I = F for q^(-1)(W_1) ⊇ ker q). This works also when B has algebraicity. Corollary 5.3 follows, and its last claim follows from Prop. 1.8 (3).
- *Lemma 2.5* (with Lemma 2.4) and *Lemma 2.3*; *Prop. 4.4* (the counterexample W_T for 3 ≤ n < ω, recomputed by hand for every field: a point a, respectively a − b with [a] ≠ [b], lies in W_T^eq and not in W_T); *Prop. 4.7* and *Example 4.8* (the lists of invariant relations and the descriptions of definability).

The errors E1, E2, the gap G1 and the nits N1, N2, N3 of Section 0 are confirmed. I add one remark to E2. The sentence after Lemma 2.3 suggests that (AD) for Y = ∅ suffices for what follows. Lemma 2.5 really needs (AD) for a one-element set Y = {e}: the proof uses that the finite class e of x is a G_e-orbit (an element g ∈ G with g(x) = y lies in G_e), and e is not a G-orbit in general.

### 11.4 Programs rerun

All three programs (four runs) give exactly the tables above (same instances, same counts, same first counterexample):
- `cargo run --release --example imaginaries_d1 3 5` (6 s) and `… 4 4` (8 s): the 16 rows of Section 7 of the report;
- `cargo run --release --example check11a_paired_d1 3 4` (6 s): the table of Section 8;
- `cargo run --release --example check11a_paired_convex_d1 2 3` (12 s): the table of Section 8.2, the counts [2, 9, 40, 178, 792], and "amalgamation true, strong amalgamation false".

### 11.5 One more global check: Lemma 3.10 without (D1)

Lemma 3.10 uses (D1) essentially, and without (D1) its conclusion is false. Let A = (Q, E, <) with n = 2, let F have characteristic other than 2, and let W = W_T. The sort X of the two classes C, C' has the twin pair (C, C'): P_C = {⋆}, and an automorphism that exchanges the classes moves C. Its coefficient space is E_X = {(s, s) : s ∈ F} (Prop. 4.4 (1), (2)). Let λ = (1, 1). A vector w with c_X(w) = λ ⊗ (C − C') would have (s_C(w), s_{C'}(w)) = (1, 1) at C and (s_{C'}(w), s_C(w)) = (−1, −1) at C'. This is impossible since 1 ≠ −1. In the proof of Lemma 3.10, the element C' of the support of c_X(w_0) defines C, so π may move it, and w_0 − π(w_0) has the coefficient (λ − λ') ⊗ (C − C'), with λ' the exchanged pair, which is 0 here. So the proof does not extend to n = 2, as Remark 3.12 (a) says. The conclusion W = W^eq for n = 2 holds by the direct computation of Prop. 4.4 (2). In the induction of Theorem 3.3 for n = 2, the coefficient u = c_X(v) of a vector v ∈ W_T^eq ∩ N_{k+1} is 0 anyway: Σ v = 0 and (s_C(v), s_{C'}(v)) ∈ E_X force s_C(v) = s_{C'}(v) = 0. No argument of the report proves a false statement here.

### 11.6 Result of the third run

The verdicts of Section 0 and the table of verdicts stand. Every claim with status PROVED is correct, except the first sentence of Proposition 4.3 and one sentence of its proof (E1, correct after repair), and the claim "can fail" in the remark after Lemma 1.10 (G1, correct after the repair of Lemma 1.1 above). The sentence after Lemma 2.3 (E2) and the nits N1, N2, N3 are presentation issues. The status OPEN of question F(3) for d = 1 under the Ramsey property and no algebraicity is honest. The counterexample (Q, E, <) with 3 ≤ n < ω is correct for every field.
