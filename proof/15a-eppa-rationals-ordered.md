# 15a. Reading R1 over the rationals: an EPPA reduct with a generic order

Status of this file: run 1, complete (Sections 0 to 9). Nobody has checked it.

**Question.** Let A⁻ be a countable homogeneous structure with finitely many relations, no algebraicity and an EPPA age. Let A be A⁻ with an independent generic linear order, and suppose that A has least supports. Over F = Q, is W = Ŵ for every d and every equivariant W ⊆ Lin_F binom(A, d)?

**Short answer.** Yes, if the point stabilisers of A are extremely amenable (Corollary 4.2). This covers the whole test family T_Γ^< (Γ a finite abelian group), including A_3 = T_(Z/2)^<. For T_Γ^< the answer is: W = Ŵ for every d over F if and only if char F does not divide |Γ| (Theorem 5.3). The new tool is a *descent* of the fixed-class property from Aut(A/X ∪ {q}) to Aut(A/X) (Theorem 3.1). It averages over the types of a point q, not over automorphisms; the EPPA of A⁻ and the independence of the order make the type distribution uniform. Without extreme amenability of some stabilisers, Step 4 and the twin rules remain OPEN. For item 4 ([13a] C40): over Q, Ŵ^< = Ŵ^r for every A⁻ with no algebraicity and every Aut(A⁻)-equivariant W (Theorem 7.3, by a Hoeffding decomposition over random positions); over F_2 this fails (Proposition 7.5).

**References.** The note is `experiment.tex`. [13a] = `proof/13a-eppa-method.md`, checked in `proof/13a-eppa-method-check.md` (no claim wrong; three small repairs, none in the results used here). [13b] = `proof/13b-eppa-counterexamples.md`, checked in `proof/13b-eppa-counterexamples-check.md` (all claims correct, some after small repairs). [09] = `proof/09-least-supports.md` with `proof/09-check-judgement.md`. [02] = `proof/02-gaps.md`. [13d] = `proof/13d-eppa-computations.md` (not checked). [15b] = `proof/15b-eppa-rationals-unordered.md` (sibling report on reading R2 over Q, not checked); [15c] = `proof/15c-eppa-rationals-computations.md` (sibling computations, in progress). Downloaded texts in `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/dl/`: [EHN] `ehn/ehn.txt` (Theorem 1.2 at line 156: the class of all orderings of a free amalgamation class is a Ramsey class); [BPT13] `bpt/` (Lemma 13 at line 381: an open subgroup of an extremely amenable group is extremely amenable); [KPT] `kpt/kpt.txt`; [AKL] `13c-akl/akl.txt`.

**Status words.** PROVED: complete argument in this file. CITED: exact place in a source or report that I have read; I say whether the report is checked. COMPUTED: exact command and output in Section 8. FALSE: refuted, with a counterexample. OPEN: not known to me.

**Notation.** G = Aut(A) and G⁻ = Aut(A⁻), so G ≤ G⁻. For a finite set X, G_X = Aut(A/X) and G⁻_X = Aut(A⁻/X) (pointwise stabilisers). For a finite set X we fix an enumeration x̄ of X. tp(ā) is the A-type and tp⁻(ā) the A⁻-type of a tuple ā, that is, the isomorphism type of the enumerated finite substructure. An *X-orbit* is a G_X-orbit of increasing tuples of A ∖ X of some length m ≥ 1 (`conv:parameters` (3)). For a vector v, atoms(v) is the set of entries of the tuples in its support. "(H1)" means no algebraicity, "(LS)" means least supports for every length (`defn:least-supports`), "EA" means extremely amenable.

---

## 0. Claims

| id | claim | status | place |
|---|---|---|---|
| C1 | In reading R1, A has (H1) if and only if A⁻ has (H1). | PROVED | Lemma 2.1 |
| C2 | (MFC), the fixed-class property for finite unions of orbits, is equivalent to "no invariant linear function on an invariant subspace of sum-zero vectors"; EA of G_X implies (MFC) for X over every field. | PROVED | Lemmas 2.3, 2.4 |
| C3 | EPPA of A⁻ gives, for finitely many partial isomorphisms that fix X, extensions in G⁻_X that generate a group with finite orbits (this is [13a], Lemma 2.2). | PROVED (re-proved) | Lemma 2.5 |
| C4 | Type averages (AV_F): EPPA of A⁻ gives them in characteristic 0; for T_Γ they exist whenever char F ∤ \|Γ\|. | PROVED | Lemma 2.7 |
| C5 | **Descent.** In reading R1 (generic order), (MFC) for X ∪ {q} and (AV_F) for (X, G_X q) imply (MFC) for X. | PROVED | Theorem 3.1 |
| C6 | In characteristic 0 with EPPA: if G_Y has (MFC) for every Y with \|Y\| ≥ k (for example, G_Y is EA whenever \|Y\| = k), then every G_X has (MFC). | PROVED | Corollary 3.2 |
| C7 | **Main theorem.** EPPA of A⁻, generic order, (H1), (LS), twin rules for all (S, z), and EA of G_Y for all \|Y\| ≥ k imply W = Ŵ for every d over every field of characteristic 0. | PROVED | Theorem 4.1 |
| C8 | **Main corollary.** If moreover G_X is EA for every non-empty finite X, the twin-rule hypothesis is automatic: W = Ŵ for all d over every field of characteristic 0. | PROVED | Corollary 4.2 |
| C9 | Item 1: Steps 1 and 3 hold in general; Step 2 holds if and only if twin rules exist (they exist if G_(S∪{z}) is EA, if A⁻ is binary, or if A⁻ has free twins); Step 4 holds over Q for every S under the hypothesis of C6; in general Steps 2 and 4 are OPEN. | PROVED (the positive parts); OPEN (the general case) | Section 4.2 |
| C10 | 13b Proposition 3.8 holds for every finite abelian Γ: Aut(T_Γ^< / X) is EA for every non-empty finite X. | PROVED (the proof of [13b] with Z/p replaced by Γ; [13b] checked) | Proposition 5.1 |
| C11 | **T_Γ^<.** For every finite abelian Γ ≠ 0 and every field F: W = Ŵ for every d and every equivariant W if and only if char F ∤ \|Γ\|. In particular A_3 satisfies W = Ŵ for every d over Q and over every field of odd characteristic. | PROVED | Theorem 5.3 |
| C12 | (13b C12) W = Ŵ over Q for T_p^< and every d. | PROVED | Theorem 5.3 |
| C13 | If G_(X ∪ {q}) is amenable for one point q ∉ X, then G_X is amenable (reading R1, EPPA). So G is amenable as soon as some G_Y is amenable; Aut(T_Γ^<) is amenable and not EA. | PROVED | Proposition 6.1, Corollary 6.2 |
| C14 | Amenability of G alone gives the conclusion of `lem:fixed-classes` in characteristic 0 ([13a] C23). | OPEN | Section 6.3 |
| C15 | Whether G is amenable for every A in reading R1. | OPEN | Section 6.3 |
| C16 | Reading R1 over Q without extreme amenability of any stabiliser (Steps 2 and 4). | OPEN | Section 4.3 |
| C17 | **Ascent.** In characteristic 0, (MFC) for Aut(A^< / X) implies (MFC) for Aut(A⁻ / X), for orbits of injective tuples (random-order averaging). | PROVED | Lemma 7.1 |
| C18 | **C40 over Q.** For every A⁻ with (H1), every field of characteristic 0 and every Aut(A⁻)-equivariant W: Ŵ^< = Ŵ^r. | PROVED; also COMPUTED (random graph, d = 3) | Theorem 7.3, Section 8.3 |
| C19 | In characteristic 0: if the generic ordering A^< satisfies W' = Ŵ'^< for all Aut(A^<)-equivariant W', then A⁻ satisfies reading R2 with refined coefficients (W = Ŵ^r); this covers Ramsey generic orderings with (LS), and EPPA structures whose generic ordering satisfies Corollary 4.2 (no twin rules for A⁻ needed). | PROVED | Corollary 7.4 |
| C20 | C40 (Ŵ^< = Ŵ^r) over fields of characteristic 2. | FALSE: the random graph, d = 3, the instance of [13d], Proposition 5.1, has u ∈ Ŵ^r ∖ Ŵ^< ([13d] Steps 1–3 re-checked); also COMPUTED | Proposition 7.5, Section 8.3 |
| C21 | In small windows: the main step for pairs and triples of A_3 holds over Q; for pairs of T_Γ^< (Γ = Z/2, Z/3, Z/4) it holds exactly in the characteristics prime to \|Γ\| (F_2, F_3, F_5, Q tested). | COMPUTED | Section 8 |
| C22 | For the circular order with an independent linear order (A_1), (AV_F)(∅, A) fails over every field; this is where the descent must fail, since `lem:fixed-classes` fails for A_1 and X = ∅. | PROVED; COMPUTED | Remark 3.3 (2), Section 8.2 |
| C23 | Odd characteristic for C40; amenability of G in general; unique ergodicity of Aut(T_Γ^<). | OPEN | Section 9 |

---

## 1. Summary

1. **The obstruction in Step 4 is a type function.** Let ψ be a G_X-invariant linear function on a G_X-invariant space V of vectors with coefficient sum zero on each orbit. If G_(X ∪ {q}) has the fixed-class property, then on the vectors whose atoms avoid q, ψ(v) = Σ_a v(a) Θ(tp(x̄, q, a)) for one function Θ of types (Step 1 of Theorem 3.1). So ψ is a "cone over q".
2. **Averaging the apex.** The value ψ(v) does not depend on q. We put q below the atoms of v (the order is generic), and we average over a family of A⁻-types of q over atoms(v) whose distribution over each tuple a depends only on the type of a. EPPA gives such a family: an orbit of a group with finite orbits (Lemma 2.5). The average of Σ_a v(a) Θ(...) is then Σ_a v(a) times a constant, which is 0. We divide by the size of the family, so the characteristic enters here (Theorem 3.1).
3. **The answer.** With extreme amenability of the point stabilisers (as for T_Γ^<), all four steps of `thm:ramsey-main` work over Q (Corollary 4.2). For T_Γ^< the family of all types over a finite set C has |Γ|^(|C|−1) elements, and the descent works in every characteristic prime to |Γ| (Theorem 5.3). In characteristic p dividing |Γ| it fails, in agreement with [13b], Theorem 4.1 and Corollary 3.10.
4. **Amenability.** The same averaging, with invariant measures instead of fixed points, shows that amenability descends from G_(X∪{q}) to G_X (Proposition 6.1). So Aut(T_Γ^<) is amenable. Amenability of G alone is not used and its sufficiency stays OPEN.
5. **C40.** Over Q, Ŵ^< = Ŵ^r for every A⁻ with (H1) (Theorem 7.3). The local coefficient of v at b is a function of the order of the atoms; its Hoeffding components for independent uniform positions are determined by the refined coefficients of v at the tuples b ⌢ T̄, and each component is an average of local coefficients of elements of W. So reading R1 for a generic ordering gives reading R2 (refined) for the unordered reduct over Q (Corollary 7.4). In characteristic 2 C40 fails for the random graph (Proposition 7.5).

---

## 2. Setting and tools

**Setting 2.0 (reading R1).** A⁻ is a countable homogeneous structure with finitely many relations. A = (A⁻, <) is homogeneous, and its age is the class of all linear orderings of the members of Age(A⁻) ("independent generic order"). A⁻ is the reduct of A. F is a field.

**Lemma 2.1. PROVED.** In Setting 2.0, A has (H1) if and only if A⁻ has (H1).

*Proof.* G ≤ G⁻, so every G_X-orbit lies in a G⁻_X-orbit; hence (H1) for A implies (H1) for A⁻. Conversely, let X be finite, y ∉ X, and F ⊇ X ∪ {y} finite. By (H1) for A⁻ and homogeneity, some y' ∉ F has tp⁻(y'/X) = tp⁻(y/X). Let B be the finite structure on F ∪ {∗} whose A⁻-reduct is A⁻|(F ∪ {y'}) with y' renamed ∗, and whose order agrees with A on F and puts ∗ in the same cut of X as y (any position among F that is consistent with this cut). Then B is in Age(A), and B|F = A|F. By the extension property, some y'' ∉ F realises B over F. Then tp(y''/X) = tp(y/X), so the G_X-orbit of y meets the complement of every finite F. ∎

**Definition 2.2.** Let X be finite, and let Q_1, ..., Q_r be pairwise distinct X-orbits (of any lengths m_k ≥ 1). Put M = ⊕_k Lin_F Q_k, and let I ⊆ M be the set of vectors whose coefficients on each Q_k sum to 0. We say that G_X has **(MFC_F)** (multi-orbit fixed classes) if for all such Q_1, ..., Q_r: for every G_X-invariant subspace U ⊆ M and every v ∈ I with π(v) − v ∈ U for all π ∈ G_X, we have v ∈ U.

For r = 1 this is the conclusion of `lem:fixed-classes` for X and Q_1. (MFC_F) is invariant under conjugation: G_X has it if and only if G_(gX) has it, for g ∈ G.

**Lemma 2.3 (functional form). PROVED.** G_X has (MFC_F) if and only if, for all Q_1, ..., Q_r as above, every G_X-invariant linear map ψ: V → F on a G_X-invariant subspace V ⊆ I is zero.

*Proof.* This is [13a], Lemma 3.1, (i) ⇔ (iv), for a finite union of orbits; I repeat it. Suppose (MFC_F), and let ψ, V be as stated, v ∈ V. Put U = ker ψ. For π ∈ G_X, π(v) − v ∈ V and ψ(π(v) − v) = 0, so π(v) − v ∈ U. By (MFC_F), v ∈ U, so ψ(v) = 0. Conversely, suppose the functional form, and let U, v be as in Definition 2.2. Let J be the span of the vectors π(v) − v. It is G_X-invariant, since σ(π(v) − v) = (σπ)(v) − v − (σ(v) − v). Each π(v) − v lies in I, since π maps each Q_k onto itself. Put V = Fv + J ⊆ I; it is G_X-invariant. If v ∉ J, the linear map ψ: V → F with ψ(J) = 0 and ψ(v) = 1 is well defined, and it is G_X-invariant: π(λv + j) = λv + λ(π(v) − v) + π(j). This contradicts the functional form. So v ∈ J ⊆ U. ∎

**Lemma 2.4. PROVED.** If G_X is EA, then G_X has (MFC_F) for every field F.

*Proof.* Repeat the proof of `lem:fixed-classes` with M = ⊕_k Lin_F Q_k and U, v as in Definition 2.2. Steps 1 to 3 do not use that Q is one orbit. In Step 4, a fixed point χ satisfies χ(λ·a) = χ(λ·a_k) for a fixed a_k ∈ Q_k, every a ∈ Q_k and λ ∈ F, because Q_k is a G_X-orbit. So χ(v) = Σ_k χ((Σ_(a ∈ Q_k) v(a)) · a_k) = Σ_k χ(0) = 0, which contradicts χ(v) = θ ≠ 0. ∎

**Lemma 2.5 (finite orbits; [13a], Lemma 2.2). PROVED.** Suppose that Age(A⁻) has EPPA. Let X be finite and p_1, ..., p_s partial isomorphisms of A⁻ with X ⊆ dom(p_i) and p_i(x) = x for x ∈ X. Then there are f_1, ..., f_s ∈ G⁻_X such that f_i extends p_i and every orbit of H = ⟨f_1, ..., f_s⟩ on A is finite.

*Proof.* Enumerate A = {c_0, c_1, ...}. We build finite sets C_0 ⊆ C_1 ⊆ ... ⊆ A with c_n ∈ C_(n+1) and automorphisms φ_i^n of A⁻|C_n such that φ_i^(n+1) extends φ_i^n. Start: let B_0 be X together with the domains and ranges of the p_i. EPPA gives a finite B' ⊇ A⁻|B_0 in the age with automorphisms extending the p_i. By the extension property of the homogeneous structure A⁻, the inclusion B_0 → A extends to an embedding of B'; let C_0 be its image and φ_i^0 the transported automorphisms. Step: apply the same argument to B = C_n ∪ {c_n} and the partial isomorphisms φ_i^n of A⁻|B. Let f_i be the union of the φ_i^n. It is a bijection of A that preserves every relation, it extends p_i, and it fixes X. Every C_n is invariant under all f_i and their inverses, and the C_n cover A. So every H-orbit lies in some C_n. ∎

**Definition 2.6 (type averages).** Let X be finite and P a G_X-orbit of points of A ∖ X. We say that **(AV_F)(X, P)** holds if for every finite C ⊆ A ∖ X there are points q_1, ..., q_r ∈ A ∖ (X ∪ C), each with tp⁻(x̄, q_i) = tp⁻(x̄, q) for q ∈ P, and weights μ_1, ..., μ_r ∈ F with Σ_i μ_i = 1, such that the following holds. For every X-orbit Q and all tuples a, a' ∈ Q with entries in C,

  Σ_i μ_i · [tp⁻(x̄, q_i, a)] = Σ_i μ_i · [tp⁻(x̄, q_i, a')]   (∗)

as elements of the F-vector space with basis the A⁻-types of tuples of length |X| + 1 + m. (Both sides live in this space, since tp⁻(x̄, a) = tp⁻(x̄, a').)

**Lemma 2.7. PROVED.**
1. If Age(A⁻) has EPPA, A has (H1), and char F = 0, then (AV_F)(X, P) holds for every X and P.
2. Let A⁻ = T_Γ be the generic Γ-two-graph of [13b], Definition 3.1 and Lemma 3.3 (Γ a finite abelian group). If char F ∤ |Γ|, then (AV_F)(∅, A) holds (A is one orbit of points).

*Proof.* (1) Let C be finite. For every X-orbit Q and all a, a' ∈ Q with entries in C, the map id_X ∪ (a ↦ a') is a partial isomorphism of A (same A-type), hence of A⁻; there are finitely many such maps. Lemma 2.5 gives H ≤ G⁻_X with finite orbits that contains an extension f_(a,a') of each of them. The union U of the H-orbits of the points of C is finite, and P is infinite by (H1). Choose q_0 ∈ P ∖ U and let O = H·q_0. Then O ∩ C = ∅, O ∩ X = ∅ (H fixes X pointwise and q_0 ∉ X), and every q ∈ O has tp⁻(x̄, q) = tp⁻(x̄, q_0). Take the points of O with weights 1/|O| (char F = 0). For (∗): f = f_(a,a') fixes x̄, maps a to a', permutes O and preserves A⁻-types, so q ↦ f(q) is a bijection of O with tp⁻(x̄, f(q), a') = tp⁻(x̄, q, a).

(2) Let C ≠ ∅ be finite (for C = ∅ there is nothing to show). A gain graph on C is an alternating function e on injective pairs; δe(x, y, z) = e(y, z) − e(x, z) + e(x, y). Let E_C be the set of gain graphs e on C with δe = c|_C. By [13b], Lemma 3.2, E_C = {e_0 + δf : f ∈ Γ^C} for one e_0 ∈ E_C, and δf = δf' if and only if f − f' is constant. So |E_C| = |Γ|^(|C|−1). For e ∈ E_C, the one-point extension of A⁻|C by a point ∗ with c(∗, x, y) = e(x, y) is a Γ-two-graph: the cocycle equation on (∗, x, y, z) reads c(x, y, z) − δe(x, y, z) = 0. By the extension property it is realised by some q_e ∈ A ∖ C. Take the points q_e (e ∈ E_C) with weights |Γ|^(1−|C|), which exist since char F ∤ |Γ|. Let a be an injective m-tuple with entries in C. The A⁻-type of (q_e, a) is determined by c|_a and the restriction e|_a. The restriction map E_C → E_a is a surjection whose fibres are the cosets of the kernel of the group homomorphism Γ^C/Γ → Γ^(set(a))/Γ, so all fibres have the same size. Hence Σ_e |Γ|^(1−|C|) [tp⁻(q_e, a)] = |Γ|^(1−m) Σ_(e' ∈ E_a) [type of (c|_a, e')], which depends only on c|_a, that is, on tp⁻(a). This gives (∗). ∎

---

## 3. Descent of the fixed-class property

**Theorem 3.1 (descent). PROVED.** Assume Setting 2.0. Let X be finite, q ∈ A ∖ X, and P = G_X·q. Suppose that G_(X ∪ {q}) has (MFC_F) and that (AV_F)(X, P) holds. Then G_X has (MFC_F).

*Proof.* The proof shows that an invariant function is a cone over q, and then averages the apex. We use Lemma 2.3. Let Q_1, ..., Q_r be X-orbits, V ⊆ I a G_X-invariant subspace of vectors with coefficient sum 0 on each Q_k, and ψ: V → F a G_X-invariant linear map. We show ψ = 0.

*Step 1: ψ is a cone over q.* Let V_q be the set of v ∈ V with q ∉ atoms(v). It is G_(X∪{q})-invariant. The tuples of Q_k that avoid q form finitely many (X ∪ {q})-orbits Θ_(k,t) (`lem:finitely-many-orbits`); each t corresponds to an A-type of the tuple (x̄, q, a) with a ∈ Q_k. Let Σ_q: V_q → F^T map v to (Σ_(a ∈ Θ_(k,t)) v(a))_(k,t). The space V_q ∩ ker Σ_q consists of vectors with coefficient sum 0 on each Θ_(k,t), and it is G_(X∪{q})-invariant; ψ is G_(X∪{q})-invariant on it. By (MFC_F) for X ∪ {q} (Lemma 2.3), ψ vanishes on V_q ∩ ker Σ_q. So ψ = ξ ∘ Σ_q on V_q for a linear map ξ: F^T → F. Put Θ(tp(x̄, q, a)) = ξ(e_(k,t)) for a ∈ Θ_(k,t). Then

  ψ(v) = Σ_a v(a) Θ(tp(x̄, q, a))   for every v ∈ V_q.   (1)

*Step 2: (1) holds for every apex in P.* Let q' = g(q) with g ∈ G_X, and v ∈ V with q' ∉ atoms(v). Then g⁻¹(v) ∈ V_q, and by invariance and (1),
ψ(v) = ψ(g⁻¹(v)) = Σ_a v(g(a)) Θ(tp(x̄, q, a)) = Σ_b v(b) Θ(tp(x̄, q', b)),
since tp(x̄, q, g⁻¹(b)) = tp(x̄, q', b).

*Step 3: the apex below the atoms.* Let v ∈ V and C = atoms(v); then C ∩ X = ∅. Let J ⊆ A be the open interval of A ∖ X that contains P (the cut of X determined by q). Take q_1, ..., q_r and μ_1, ..., μ_r from (AV_F)(X, P) for C. For each i, let B_i be the finite structure on X ∪ C ∪ {∗} whose A⁻-reduct is A⁻|(X ∪ C ∪ {q_i}) with q_i renamed ∗, and whose order agrees with A on X ∪ C and puts ∗ in J, below every point of C ∩ J. Then B_i ∈ Age(A) (Setting 2.0) and B_i|(X ∪ C) = A|(X ∪ C). By the extension property, some q'_i ∈ A ∖ (X ∪ C) realises B_i over X ∪ C. Its A-type over X is that of q (same A⁻-type over X, same cut), so q'_i ∈ P.

*Step 4: the order pattern is constant on each orbit.* Let a ∈ Q_k. The A-type of (x̄, q'_i, a) consists of its A⁻-type, which is tp⁻(x̄, q_i, a), and of the order of its entries. The order of x̄ and a is fixed by Q_k (it determines which entries of a lie in J). The point q'_i lies in J below all entries of a in J. So the order of (x̄, q'_i, a) is a fixed pattern π_k that depends only on k. Let Θ_k(s) = Θ(the A-type with A⁻-part s and order pattern π_k) (and 0 if no such type exists).

*Step 5: averaging.* By Steps 2 and 4, for each i,
ψ(v) = Σ_k Σ_(a ∈ Q_k) v(a) Θ_k(tp⁻(x̄, q_i, a)).
Multiply by μ_i and sum over i (Σ μ_i = 1):
ψ(v) = Σ_k Σ_(a ∈ Q_k) v(a) β_k(a),  where β_k(a) = Σ_i μ_i Θ_k(tp⁻(x̄, q_i, a)).
Only tuples a with entries in C occur. By (∗), β_k(a) = β_k(a') for all such a, a' ∈ Q_k; call the value β_k. Hence ψ(v) = Σ_k β_k Σ_(a ∈ Q_k) v(a) = 0. ∎

**Corollary 3.2. PROVED.** Assume Setting 2.0, (H1), EPPA of Age(A⁻), and char F = 0. Let k ≥ 0, and suppose that G_Y has (MFC_F) for every finite Y with |Y| ≥ k. (This holds if G_Y is EA for every Y with |Y| = k: then G_Y' is EA for every Y' ⊇ Y, as an open subgroup of G_Y ([BPT13], Lemma 13), and Lemma 2.4 applies.) Then G_X has (MFC_F) for every finite X.

*Proof.* For |X| ≥ k this is the hypothesis. For |X| < k, induct on k − |X|: choose q ∉ X; G_(X∪{q}) has (MFC_F) by induction, (AV_F)(X, G_X q) holds by Lemma 2.7 (1), and Theorem 3.1 applies. ∎

**Remarks 3.3.**
1. *Where the characteristic enters.* Only in the weights μ_i. In characteristic p, Theorem 3.1 still works if some family with weights summing to 1 satisfies (∗). For T_p^< every family that comes from a group transitive on the relevant pairs has orbit sizes divisible by p ([13b], Lemma 3.9 and Corollary 3.10, checked), and indeed (MFC_F) fails for G = Aut(T_p^<) in characteristic p ([13b], Theorem 4.3, checked). For T_Γ^< and char F ∤ |Γ|, Lemma 2.7 (2) gives a family of size |Γ|^(|C|−1).
2. *Why EPPA (or (AV)) is needed. PROVED; also COMPUTED (Section 8.2).* Let A_1 = (A; C, <) be the circular order with an independent linear order (`rmk:conj-false`), A⁻ = (A; C), X = ∅. Then (AV_F)(∅, A) fails for every field F. Take C_0 = {1, 2, 3, 4} ⊆ A with 1 < 2 < 3 < 4 and cyclic order 1 → 3 → 2 → 4 → 1 (it exists by genericity). The A⁻-type of a point q ∉ C_0 over C_0 is the arc of C_0 that contains q: A_1 = (1, 3), A_2 = (3, 2), A_3 = (2, 4), A_4 = (4, 1). All increasing pairs of A_1 form one orbit, and the A⁻-type of (q, x, y) is given by the truth value of C(q, x, y). Reading the cyclic order from q, the arcs with C(q, x, y) are: for (1, 2): A_3, A_4; (1, 3): A_2, A_3, A_4; (1, 4): A_4; (2, 3): A_2; (2, 4): A_1, A_2, A_4; (3, 4): A_1, A_4. Weights μ_1, ..., μ_4 on the arcs satisfy (∗) if and only if these six sums have one common value β. The pairs (1, 4) and (2, 3) give μ_4 = μ_2 = β; then (1, 2) gives μ_3 = 0; (1, 3) gives 2β = β, so β = 0 and μ_2 = μ_4 = 0; (3, 4) gives μ_1 = 0. So Σ μ_i = 0 ≠ 1. This is consistent with the theorem: the conclusion of `lem:fixed-classes` fails for A_1 and X = ∅ in every characteristic (`eg:fixed-classes-fails`), the age of (A; C) has no EPPA ([13b], Proposition 7.1, checked), and naming one point turns C into a linear order. (I did not check that Aut(A_1/{q}) is EA; I expect it by the argument of [13b], Proposition 3.8, with two linear orders.)
3. *No compact subgroup of G_X is used.* The group H of Lemma 2.5 lies in G⁻_X and acts on types; it does not act on the vectors. This is how the theorem avoids [13a], Lemma 1.3 (compact subgroups of G are trivial).
4. *Relation to [13b], Theorem 5.1.* For d = 2, the functional φ_T of [13b], Theorem 2.5, is a cone over q in the sense of (1), with Θ = T. Theorem 5.1 of [13b] shows that it vanishes over Q by averaging the apex over EPPA-witnesses. Theorem 3.1 does the same for every invariant function, at the price of (MFC) for G_(X∪{q}).

---

## 4. The main theorem for reading R1

### 4.1 Statement

**Theorem 4.1. PROVED.** Assume Setting 2.0. Suppose that Age(A⁻) has EPPA, that A has (H1) and (LS), that for every finite S and every z ∈ A ∖ S there is a twin rule for z over S (`defn:twin-rule`, for A), and that there is k ≥ 0 such that G_Y is EA for every finite Y with |Y| ≥ k. Let char F = 0. Then BLin_F(Q) = Cog_F(Q) for every finite S and every S-orbit Q of length m ≥ 1, and W = Ŵ for every d and every equivariant W ⊆ Lin_F binom(A, d).

*Proof.* The proof is the proof of `thm:ramsey-main`, with two replacements. We prove by induction on m that BLin_F(Q) = Cog_F(Q) for every finite S and every S-orbit Q of length m. Let v ∈ BLin_F(Q), T = atoms(v), and K = {π ∈ G_S : π(v) − v ∈ Cog_F(Q)}.
- Step 1 (K is a group containing G_(S∪T)) is formal, as in the note.
- Step 2: for z ∈ T, take the twin rule τ for z over S from the hypothesis. The proof of `lem:generic-slice-replacement` uses extreme amenability only to obtain τ (its first sentence cites `lem:twin-rule-exists`); with τ given, it gives h ∈ K with h(z) ≠ z and h(c) = c for c ∈ (S ∪ T) ∖ {z}. For m ≥ 2 it needs BLin_F(Θ) = Cog_F(Θ) for the (S ∪ {z})-orbits Θ of length m − 1: this is the induction hypothesis (it is stated for every finite set). The lemmas `lem:twin-rule-pairs` and `lem:twin-rule-cogs` use only (t1) to (t4).
- Step 3: K = G_S by `lem:support` and (LS).
- Step 4: v has coefficient sum 0 (`lem:projections` (3)), Cog_F(Q) is G_S-invariant (`lem:cogs`), and π(v) − v ∈ Cog_F(Q) for all π ∈ G_S. By Corollary 3.2, G_S has (MFC_F); with r = 1 and U = Cog_F(Q), v ∈ Cog_F(Q).
For S = ∅, `thm:criterion` (or `prop:reconstruction`) gives W = Ŵ. ∎

**Corollary 4.2 (main corollary). PROVED.** Assume Setting 2.0. Suppose that Age(A⁻) has EPPA, that A has (H1) and (LS), and that G_X is EA for every non-empty finite X. Then W = Ŵ for every d, every field F of characteristic 0 and every equivariant W ⊆ Lin_F binom(A, d).

*Proof.* Theorem 4.1 with k = 1. Twin rules exist: for every S and z ∉ S, the group G_(S∪{z}) is EA, since S ∪ {z} ≠ ∅, and `lem:twin-rule-exists` (which needs (H1)) gives a twin rule. ∎

This is the statement proposed in item 3: *if Aut(A/X) is extremely amenable for every non-empty finite X, then W = Ŵ over Q.* By [BPT13], Lemma 13, it suffices that G_({x}) is EA for every point x. By [KPT], Theorem 4.8, this says that for every point x the structure induced on A ∖ {x}, with the relations to x added as new relations, has a Ramsey age (as in the proof of Proposition 5.1).

### 4.2 Item 1: which steps hold in reading R1 over Q

| step of `thm:ramsey-main` | what it needs | status in reading R1 over Q |
|---|---|---|
| Step 1 | nothing | holds (formal) |
| Step 2, the twin rule | a twin rule for z over S | exists if G_(S∪{z}) is EA (`lem:twin-rule-exists`); if A⁻ is binary ([13a], Lemma 4.2, applied to A, which is then binary); if A⁻ has free twins (Remark 4.3); for T_Γ^< explicitly ([13b], Lemma 3.7, checked with a repair). OPEN in general (the analogue of [13a] C36) |
| Step 2, `lem:generic-slice-replacement` | a twin rule, (H1), induction | holds once a twin rule is given (proof of Theorem 4.1) |
| Step 3, `lem:support` | (LS) | holds (hypothesis) |
| Step 4, S ≠ ∅ | (MFC_F) for G_S | holds if G_S is EA; holds in characteristic 0 if G_Y has (MFC_F) for all \|Y\| ≥ k (Corollary 3.2); OPEN in general |
| Step 4, S = ∅ | (MFC_F) for G | same; for T_p^< it fails in characteristic p ([13b], Theorem 4.3) and holds in characteristic 0 (Theorem 5.3) |

Averaging inside G_S is impossible ([13a], Lemma 1.3: every compact subgroup of G is trivial). The other possible substitutes behave as follows.
- *Amenability of G* (Section 6): G is amenable in all cases covered by Corollary 4.2, but the proofs here do not use it.
- *G⁻ and its compact subgroups:* they enter through Lemma 2.5, acting on types over a finite set (Theorem 3.1, Step 5). They do not act on Lin_F Q.
- *The EA point stabilisers of [13b], Proposition 3.8:* they give (MFC) for G_(X ∪ {q}), the input of the descent.
- *[13b], Theorem 5.1:* it is the special case of the descent for cocycle functionals (Remark 3.3 (4)), and it needs no EA.

**Remark 4.3 (free twins with an order). PROVED.** Suppose A⁻ has free twins ([13a], Definition 4.3: B(D, z) embeds into A⁻ for every finite D ∋ z). For finite D ⊇ S ∪ {z}, let τ(D) be the set of y ∈ A ∖ D such that the map that fixes D and sends ∗ to y embeds B(D, z) into A⁻, and such that z < y with no point of D between z and y. Then τ is a twin rule for z over S, for A. *Proof.* (t1): B(D, z) with ∗ placed directly above z is in Age(A) and restricts to A|D, so τ(D) ≠ ∅; all its points have the same A-type over D, so τ(D) is one G_D-orbit, and G_D preserves it. (t2): the map that fixes D ∖ {z} and sends z to y preserves the A⁻-structure (second clause of [13a], Definition 4.3) and the order (no point of D ∖ {z} lies between z and y), so it extends to an automorphism. (t3): the conditions for D' ⊇ D imply those for D. (t4): σ ∈ G_(S∪{z}) fixes z and preserves the structure and the order. ∎

### 4.3 What remains open in reading R1 over Q

Corollary 4.2 needs extreme amenability of the point stabilisers, and Theorem 4.1 of some stabilisers G_Y. Without such a base, the descent has nothing to start from, and Steps 2 and 4 are OPEN (C16). I know no structure of reading R1 with (LS) whose stabilisers G_Y are never EA: in the examples I know (free amalgamation classes, k = 0; T_Γ and the switching reducts of hypergraphs of [13b], Section 8, k = 1) a Ramsey expansion becomes definable after naming finitely many points. The structures with EPPA whose generic orderings need convex expansions, such as an equivalence relation with n ≥ 2 infinite classes, do not have (LS) (`eg:least-supports` (2)). A counterexample over Q would have to avoid both the cocycle mechanism ([13b], Theorem 5.1) and every finite base for the descent.

---

## 5. The family T_Γ^<

T_Γ is the generic Γ-two-graph and T_Γ^< its generic ordering ([13b], Section 3; Γ a finite abelian group, Γ ≠ 0). By [13b] (checked): T_Γ and T_Γ^< are homogeneous, the age of T_Γ^< is the class of all orderings of finite Γ-two-graphs (Lemma 3.3), both have (H1) (Lemma 3.3) and (LS) for every length (Proposition 3.5), Age(T_Γ) has EPPA (Theorem 3.4), and Age(T_Γ^<) is not a Ramsey class (Proposition 3.6). A_3 = T_(Z/2)^<.

**Proposition 5.1. PROVED** (the proof of [13b], Proposition 3.8, checked in [13b]-check, C5). For every finite abelian group Γ and every non-empty finite X ⊆ T_Γ^<, the group Aut(T_Γ^< / X) is EA.

*Proof.* The proof of [13b], Proposition 3.8, uses p only in the notation. I list the steps for Γ. (1) Let z ∈ X; G_X is open in G_({z}), so by [BPT13], Lemma 13, it suffices to treat G_({z}). (2) Let e_z(x, y) = c(z, x, y) on A' = A ∖ {z} and U = {x : x < z}. The cocycle equation on (z, x, y, w) gives c = δe_z on triples of A'. So G_({z}) is isomorphic, as a topological group, to Aut(A'; e_z, <, U): an automorphism of A' preserves c on triples in A' (δe_z), on triples through z (e_z) and the position of z (U). (3) (A'; e_z, <, U) is homogeneous with age K_cut, the finite ordered Γ-gain graphs with a down-closed unary predicate: a one-point extension of a finite part Y is realised in A over Y ∪ {z} by the extension property of T_Γ^<, since the gain graph extended by e(z, ·) = 0 has a Γ-two-graph δe as coboundary. (4) The finite Γ-gain graphs (binary relations E_g, g ≠ 0, with E_g(x, y) ⟺ E_(−g)(y, x) and at most one g per pair) form a free amalgamation class (put e = 0 across). By [EHN], Theorem 1.2, all their orderings form a Ramsey class; let B be the limit. By `thm:kpt`, Aut(B/{w}) is EA. B with w named is interdefinable with B'' = (B ∖ {w}; e, <, U_w, (N_g)_(g∈Γ)), U_w = {x < w}, N_g = {x : e(w, x) = g}; B'' is homogeneous, and by [KPT], Theorem 4.8, its age (all finite ordered Γ-gain graphs with a down-closed U and an arbitrary partition (N_g)) is a Ramsey class. (5) Forget the partition: for B_0 ⊆ D_0 in K_cut, expand both with N_0 = everything; a Ramsey witness in the age of B'' gives one in K_cut, since a monochromatic copy of the expanded D_0 has all its copies of B_0 expanded with N_0. So K_cut is a Ramsey class. (6) By [KPT], Theorem 4.8, Aut(A'; e_z, <, U) is EA. ∎

**Lemma 5.2. PROVED.** (AV_F)(∅, T_Γ^<) holds whenever char F ∤ |Γ|.

*Proof.* Lemma 2.7 (2); T_Γ^< is transitive on points, so P = A. ∎

**Theorem 5.3. PROVED.** Let Γ ≠ 0 be a finite abelian group, A = T_Γ^<, and F a field.
1. If char F ∤ |Γ| (in particular if char F = 0), then BLin_F(Q) = Cog_F(Q) for every finite S and every S-orbit Q, and W = Ŵ for every d and every equivariant W ⊆ Lin_F binom(A, d).
2. If char F = p divides |Γ|, then some equivariant W ⊆ Lin_F binom(A, 2) has W ≠ Ŵ.

In particular, A_3 satisfies W = Ŵ for every d over Q and over every field of odd characteristic, and fails for d = 2 over every field of characteristic 2. Every T_p^< satisfies W = Ŵ over Q for every d ([13b] C12).

*Proof.* (1) Run the proof of Theorem 4.1 (induction on m, every finite S). Twin rules exist for every (S, z): by Proposition 5.1 and `lem:twin-rule-exists`, or directly by [13b], Lemma 3.7. Step 3 uses (LS) ([13b], Proposition 3.5). In Step 4, for S ≠ ∅ the group G_S is EA (Proposition 5.1), so it has (MFC_F) for every F (Lemma 2.4). For S = ∅, Theorem 3.1 applies with X = ∅ and any q: G_({q}) has (MFC_F) by Proposition 5.1 and Lemma 2.4, and (AV_F)(∅, A) holds by Lemma 5.2. Then `thm:criterion` gives W = Ŵ.
(2) Γ has a surjective homomorphism ρ: Γ → Z/p. Let T = ρ ∘ c, with values in Z/p ⊆ F. It is invariant and satisfies the cocycle equation on increasing 4-tuples. All increasing pairs form one orbit (a 2-point substructure carries only the order), so an invariant e is constant and δe is constant. T is not constant: choose a triple with c(x, y, z) = g, ρ(g) = 1, and a triple with c = 0 (both exist, as one-point extensions of a pair). So [13b], Theorem 2.5 (checked), gives W_T ≠ Ŵ_T for d = 2. ∎

**Remarks 5.4.**
1. For A_3 in characteristic ≠ 2 and d ≤ 2 this agrees with [02], Proposition 5.3, and [13b], Proposition 4.2 (checked). For d = 3 it agrees with the computations of [02], Section 10 (`cog3` over F_3 and F_5: every instance exact), and with Section 8.1 over Q. For Γ = Z/3 and Z/4 and pairs, Section 8.2 finds failures exactly over the fields whose characteristic divides |Γ|.
2. The proof locates the failure in characteristic p exactly as [13b], Theorem 4.3: only Step 4 for S = ∅ can fail, and in Theorem 3.1 it fails only through the weights.
3. A counterexample over Q in the family T_Γ^< does not exist, with or without the cocycle mechanism.

---

## 6. Amenability

### 6.1 Descent of amenability

**Proposition 6.1. PROVED.** Assume Setting 2.0, (H1) and EPPA of Age(A⁻). Let X be finite and q ∉ X. If G_(X ∪ {q}) is amenable, then G_X is amenable.

*Proof.* The proof repeats Theorem 3.1 with invariant measures in place of invariant functions, and it is approximate, so we finish by compactness. Put P = G_X·q and let Y be a compact Hausdorff space with a continuous action of G_X. For a Radon probability measure ν on Y and g ∈ G_X let g_*ν be the image measure, so (g_*ν)(f) = ν(f ∘ g).
1. *Measures indexed by P.* Choose a G_(X∪{q})-invariant probability measure ν_q and put ν_(g q) = g_*ν_q for g ∈ G_X; this is well defined, since h_*ν_q = ν_q for h ∈ G_(X∪{q}). Then g_*ν_(q') = ν_(g q') for all q' ∈ P, g ∈ G_X.
2. *Continuity in the type.* Let f ∈ C(Y) and ε > 0. Since the action is continuous and Y is compact, there is a finite D ⊇ X such that ‖f ∘ k − f‖_∞ ≤ ε for every k ∈ G_D (the map g ↦ f ∘ g into C(Y) with the sup norm is continuous). If q', q'' ∈ P have tp(q''/D) = tp(q'/D), homogeneity gives k ∈ G_D with k(q') = q'', and |ν_(q'')(f) − ν_(q')(f)| = |ν_(q')(f ∘ k − f)| ≤ ε.
3. *Almost invariant averages.* Let f_1, ..., f_n ∈ C(Y), g_1, ..., g_n ∈ G_X and ε > 0. Take D_j for (f_j, ε) as in 2, and let C = ⋃_j (D_j ∪ g_j⁻¹(D_j)) ∖ X. Lemma 2.5 gives H ≤ G⁻_X with finite orbits containing an extension f'_j of the partial isomorphism g_j restricted to X ∪ g_j⁻¹(D_j). Choose q_0 ∈ P outside the H-orbits of the points of C, put O = H·q_0, and for each u ∈ O choose u' ∈ P with tp⁻(u'/X ∪ C) = tp⁻(u/X ∪ C) and u' in the cut of P, below every point of C in this cut (as in Theorem 3.1, Step 3). Let μ = |O|⁻¹ Σ_(u ∈ O) ν_(u'). Then μ(f_j ∘ g_j) = |O|⁻¹ Σ_u ν_(g_j u')(f_j). The point g_j(u') has the A-type over D_j obtained from tp(u'/g_j⁻¹(D_j)) by g_j; its A⁻-part is tp⁻(f'_j(u)/D_j), and it lies below every point of D_j in the cut of P. The point (f'_j u)' has the same A-type over D_j. By 2, |ν_(g_j u')(f_j) − ν_((f'_j u)')(f_j)| ≤ ε. Since f'_j permutes O, |μ(f_j ∘ g_j) − μ(f_j)| ≤ ε.
4. *Compactness.* The Radon probability measures on Y form a weak* compact set, and each set {μ : |μ(f ∘ g) − μ(f)| ≤ ε} is closed. By 3, finitely many of them always meet. So all of them meet, and a measure in the intersection is G_X-invariant. ∎

**Corollary 6.2. PROVED.** In the setting of Proposition 6.1: if G_Y is amenable for some finite Y, then G = Aut(A) is amenable. In particular Aut(T_Γ^<) is amenable (Proposition 5.1), and it is not EA (its age is not a Ramsey class, [13b], Proposition 3.6, and [KPT], Theorem 4.8). The same holds for every structure of Corollary 4.2.

*Proof.* Remove the points of Y one at a time with Proposition 6.1 (each removed point has an infinite orbit over the rest, by (H1)). ∎

For T_Γ^< there is also a direct description. Let 𝒳 be the compact space of Γ-gain graphs e on A with δe = c; G acts on it, and 𝒳 = {e_0 + δf : f ∈ Γ^A}. The image of the Haar measure of Γ^A is G-invariant (g·(e_0 + δf) = e_0 + δ(f_g + f ∘ g⁻¹) for some f_g, by [13b], Lemma 3.2 (3)). The stabiliser of a generic e_0 is K_0 = Aut(A; e_0, <), the automorphism group of the ordered random Γ-gain graph, which is EA by [EHN], Theorem 1.2, and [KPT], Theorem 4.8. The orbit G·e_0 is dense in 𝒳: a finite ordered gain graph (D, e, <) with δe = c|_D embeds into (A; e_0, <), and the embedding is a partial isomorphism of T_Γ^<. Every G-flow Y receives a G-map from 𝒳: K_0 fixes some y_0 ∈ Y, and the map g·e_0 ↦ g·y_0 is uniformly continuous (if g·e_0 and g'·e_0 agree on a finite set D, then g' ∈ G_D g K_0, by homogeneity of (A; e_0, <)), so it extends to 𝒳. This gives a second proof that G is amenable. I did not check that 𝒳 is the universal minimal flow (it would need the expansion property), nor unique ergodicity.

### 6.2 Random orderings

[AKL] studies G⁻ = Aut(A⁻) acting on the space LO(A) of linear orders, with the uniform random order as invariant measure ([13c], Section 4.4, cites [AKL], Section 9 and Proposition 9.3). Our G is the stabiliser of one order. The proofs here use the random order in a finite form: in Theorem 3.1 the apex is placed at a chosen position in the order, and in Lemma 7.1 the order of a finite set is averaged uniformly. The uniformity of the order (each finite set is ordered independently of A⁻) is what makes the order pattern either constant (Theorem 3.1, Step 4) or uniformly distributed (Lemma 7.1).

### 6.3 What amenability does not give

[13a], Proposition 3.9, shows that amenability gives v in the ℓ¹-closure of J(v) only, and [13a] C23 (amenability alone gives `lem:fixed-classes` in characteristic 0) is still OPEN (C14). Corollary 6.2 shows that G is amenable in all cases where Corollary 4.2 applies, so these cases give no counterexample to C23. Whether G is amenable for every structure of reading R1 is OPEN (C15); Corollary 6.2 reduces it to the amenability of one stabiliser G_Y.

---

## 7. Item 4: [13a] C40

**Setting 7.0.** A⁻ is a countable homogeneous structure with finitely many relations and (H1). A^< is A⁻ with an independent generic linear order (it exists by strong amalgamation, [13a], Lemma 5.3 (4)). H = Aut(A^<) ≤ G⁻ = Aut(A⁻). W ⊆ Lin_F binom(A⁻, d) is G⁻-invariant. Ŵ^< is the local closure of the note for A^<, and Ŵ^r is the refined local closure of [13a], Definition 5.2: for an injective m-tuple c̄, the refined coordinates are the G⁻-orbits Ψ of pairs (a, c̄) with a ∈ binom(A, d) and set(c̄) ⊆ a, and u|^r(c̄)_Ψ = Σ {u(a) : (a, c̄) ∈ Ψ}. By [13a], Lemma 5.3 (4) (checked, [13a]-check C39), W ⊆ Ŵ^< ⊆ Ŵ^r.

The answer is: over Q, Ŵ^< = Ŵ^r for every A⁻ with (H1) and every W (Theorem 7.3); over F_2 this fails for the random graph at d = 3 (Proposition 7.5).

### 7.1 Ascent of the fixed-class property

**Lemma 7.1. PROVED.** Let char F = 0 and X finite. If H_X = Aut(A^< / X) has (MFC_F) for finite unions of H_X-orbits of injective tuples (an orbit of injective tuples of A^< is a relabelled orbit of increasing tuples), then G⁻_X has (MFC_F) for finite unions of G⁻_X-orbits of injective tuples of A ∖ X.

*Proof.* We average over the orders of a finite set. Let Q̃_1, ..., Q̃_r be G⁻_X-orbits of injective tuples, V a G⁻_X-invariant space of vectors with coefficient sum 0 on each Q̃_k, and ψ: V → F linear and G⁻_X-invariant. Each Q̃_k is the union of finitely many H_X-orbits Q_(k,π), π the order pattern of (x̄, a). By (MFC_F) for H_X (Lemma 2.3), ψ(v) = Σ_(k,π) θ_(k,π) Σ_(a ∈ Q_(k,π)) v(a) on V. Let v ∈ V and C = atoms(v). For every linear order L on X ∪ C that agrees with < on X, the structure (A⁻|(X ∪ C), L) embeds into A^< over X; the embedding extends to some g_L ∈ G⁻_X, and the pattern of (x̄, g_L(a)) is the L-pattern of (x̄, a). So ψ(v) = ψ(g_L(v)) = Σ_k Σ_(a ∈ Q̃_k) v(a) θ_(k, pat_L(x̄, a)). Average over the N such orders (N ≠ 0 in F). A uniformly random such L induces on X ∪ set(a) a uniformly random order that extends <|X, so the average of θ_(k, pat_L(x̄, a)) is a constant β_k. Hence ψ(v) = Σ_k β_k Σ_(a ∈ Q̃_k) v(a) = 0. ∎

So, in [13a], Theorem 5.11 (reading R2), Step 4 holds in characteristic 0 whenever every H_X has (MFC_F), for example when A^< is Ramsey or satisfies Corollary 3.2, without EPPA of A⁻.

### 7.2 C40 over the rationals

Fix an H-orbit Q of increasing m-tuples (m ≤ d) and b ∈ Q, and write λ(u) = u|_Q(b) ∈ F^(I_d(Q)) for the local coefficient of the note. For a d-set a ⊇ b and a linear order L on a that extends the order of b, let π(a, L) ∈ I_d(Q) be the pair (O, ι) in which O is the H-orbit of the increasing enumeration of a copy of (A⁻|a, L) in A^< and ι gives the positions of b. Then λ(u) = Σ_(a ⊇ b) u(a) e_(π(a, <)).

*Positions.* Put β_i = i/(m + 1) for the entries b_1 < ... < b_m of b. For a finite Y ⊆ A ∖ b, call r ∈ (0, 1)^Y *admissible* if its coordinates are rational, pairwise distinct and different from the β_i. It defines the order L_r on b ∪ Y by positions; L_r extends the order of b. For an order L of b ∪ Y that extends the order of b, the structure (A⁻|(b ∪ Y), L) embeds into A^< over b; the embedding extends to some g_L ∈ G⁻ that fixes b pointwise. For u with atoms(u) ⊆ b ∪ Y, the definition of λ gives

  λ(g_L u) = Σ_(a ⊇ b) u(a) e_(π(a, L)).   (2)

Put F^u(r) = λ(g_(L_r) u). For S ⊆ Y and admissible r_S ∈ (0,1)^S let G^u_S(r_S) be the average of F^u(r_S, s) over s uniform in (0,1)^(Y∖S); it is a finite sum Σ_L P(L) λ(g_L u) over the orders L of b ∪ Y, with rational probabilities P(L) that sum to 1. For T ⊆ Y put F^u_T(r_T) = Σ_(S ⊆ T) (−1)^(|T∖S|) G^u_S(r_S). By Möbius inversion over the subsets of Y (G^u_Y = F^u),

  F^u(r) = Σ_(T ⊆ Y) F^u_T(r_T)   for every admissible r.   (3)

This is the Hoeffding (ANOVA) decomposition of F^u for independent uniform positions.

**Lemma 7.2. PROVED.** Let char F = 0.
1. If u ∈ W, then G^u_S(r_S) ∈ E^<_Q and F^u_T(r_T) ∈ E^<_Q for all S, T ⊆ Y and admissible r.
2. Let T ⊆ Y with an enumeration T̄. Then F^u_T(r_T) = Σ_Ψ u|^r(b ⌢ T̄)_Ψ · Φ_Ψ(r_T), where Ψ runs over the refined coordinates of the G⁻-orbit of the injective tuple b ⌢ T̄, and Φ_Ψ is a function that depends only on Ψ (not on u and not on Y). In particular F^u_T = 0 if |T| > d − m.

*Proof.* (1) By (2), λ(g_L u) is the local coefficient at b of g_L(u) ∈ W, so it lies in E^<_Q (`lem:local-closure` (2)). G^u_S(r_S) is a rational convex combination of such vectors, and F^u_T(r_T) is an integer combination of the G^u_S.
(2) By (2), F^u = Σ_a u(a) f_a with f_a(r) = e_(π(a, L_r)), and f_a depends only on the coordinates r_y with y ∈ a ∖ b. Let (f_a)_S and (f_a)_T be defined like G^u_S and F^u_T. Since the positions are independent, (f_a)_S depends only on r_(S ∩ a). If T ⊄ a ∖ b, choose t ∈ T ∖ a; the terms S and S ∪ {t} of (f_a)_T cancel, so (f_a)_T = 0. Let T ⊆ a ∖ b, and let a' ⊇ b ∪ T be a d-set with (a', b ⌢ T̄) in the G⁻-orbit Ψ of (a, b ⌢ T̄). Choose g ∈ G⁻ that fixes b ∪ T pointwise and maps a to a'. Then π(a', L') = π(a, g*L') for every order L' on a', where x g*L' y if and only if g(x) L' g(y). For S ⊆ T, condition on the positions r_S; the points of a' ∖ (b ∪ S) have independent uniform positions, and g maps the points of a ∖ (b ∪ S) bijectively onto those of a' ∖ (b ∪ S) and fixes b ∪ S. So g*L_r restricted to a has the same law as L_r restricted to a, and (f_(a'))_S = (f_a)_S. Hence (f_a)_T = Φ_Ψ depends only on Ψ, and F^u_T = Σ_(a ⊇ b ∪ T) u(a) Φ_(Ψ(a)) = Σ_Ψ u|^r(b ⌢ T̄)_Ψ Φ_Ψ. Integrating out further independent coordinates does not change (f_a)_T, so Φ_Ψ does not depend on Y. ∎

**Theorem 7.3. PROVED.** In Setting 7.0 with char F = 0: Ŵ^< = Ŵ^r for every G⁻-invariant W ⊆ Lin_F binom(A⁻, d).

*Proof.* The proof writes the local coefficient of v as a sum of Hoeffding components and matches each component with an element of W. By [13a], Lemma 5.3 (4), it suffices to show Ŵ^r ⊆ Ŵ^<. Let v ∈ Ŵ^r, Q and b as above, and Y = atoms(v) ∖ b. Choose admissible r_0 with L_(r_0) equal to the order of A^< on b ∪ Y; then g = id is allowed in (2), and λ(v) = F^v(r_0). By (3), λ(v) = Σ_(T ⊆ Y) F^v_T(r_0|T), and only T with |T| ≤ d − m contribute (Lemma 7.2 (2)). Fix such T and an enumeration T̄. Since v ∈ Ŵ^r, the refined coefficient v|^r(b ⌢ T̄) lies in E^r of the G⁻-orbit of b ⌢ T̄, and E^r = {w|^r(b ⌢ T̄) : w ∈ W} because W is G⁻-invariant. Choose w_T ∈ W with w_T|^r(b ⌢ T̄) = v|^r(b ⌢ T̄). By Lemma 7.2 (2), applied with Y and with Y' = T ∪ (atoms(w_T) ∖ b), F^v_T(r_0|T) = F^(w_T)_T(r_0|T), and by Lemma 7.2 (1) this lies in E^<_Q. So λ(v) ∈ E^<_Q for every Q and b, that is, v ∈ Ŵ^<. ∎

**Corollary 7.4 (reading R1 for A^< gives reading R2 for A⁻ over Q). PROVED.** Let char F = 0 and d ≥ 0. If W' = Ŵ'^< for every H-invariant W' ⊆ Lin_F binom(A, d), then W = Ŵ^r for every G⁻-invariant W ⊆ Lin_F binom(A, d). This applies:
1. if A^< has a Ramsey age and (LS) (`cor:ramsey-main`; with (H1) from Setting 7.0), for example the random graph, the Henson graphs and every free amalgamation class in a finite language ([EHN], Theorem 1.2; [09], Theorem 2.4 with its repair, judged correct);
2. if Age(A⁻) has EPPA, A^< has (LS), and Aut(A^< / X) is EA for every non-empty finite X (Corollary 4.2), for example T_Γ (Theorem 5.3).

*Proof.* W is H-invariant, so W = Ŵ^< = Ŵ^r by the hypothesis and Theorem 7.3. ∎

In case 2 no twin rule for A⁻ is assumed; the twin rules of A^< come from extreme amenability. Compare [15b] (`proof/15b-eppa-rationals-unordered.md`, the sibling report on reading R2 over Q, not checked), whose Theorem 4.1 assumes twin rules for A⁻ over sets of size at most d − 2.

### 7.3 C40 fails in characteristic 2

**Proposition 7.5. PROVED** (using the computation of the refined coefficients in [13d], Proposition 5.1, which I re-checked step by step). Let A⁻ = R be the random graph, d = 3, F a field of characteristic 2, g = ∂{0,1,2,3} on a perfect matching (edges 02 and 13), W the G⁻-invariant subspace generated by g, and u the sum of the ten 3-subsets with exactly one edge of the graph S on {0, ..., 5} that consists of the 5-cycle 0-2-4-1-3-0 and the isolated point 5. Then u ∈ Ŵ^r ∖ Ŵ^<. So C40 is FALSE in characteristic 2.

*Proof.* u ∈ Ŵ^r is Step 2 of [13d], Proposition 5.1 (all refined coefficients of u lie in the spaces E^r of Step 1 there). For u ∉ Ŵ^<: let Q_0 = {()} and λ_0(v) = v|_(Q_0)() ∈ F^(I_3(Q_0)); its coordinates are the sums of v over the H-orbits O of increasing 3-tuples. Let h be the linear form on F^(I_3(Q_0)) that adds the coordinates of the three orbits O of 3-sets with one edge in which the isolated point lies between the two ends in the order. Then h(λ_0(v)) is the function f(v) of Step 3 of [13d], Proposition 5.1. That step shows f(w) = 0 for every w ∈ W (f is H-invariant and vanishes on g with each of the three orders of its support up to isomorphism, and W is spanned by the H-translates of these vectors) and f(u) = 1 (with S ordered 0 < 1 < ... < 5; by homogeneity of R this choice of copy does not matter for membership in Ŵ^<). So h vanishes on E^<_(Q_0) = {λ_0(w) : w ∈ W} and h(λ_0(u)) ≠ 0. Hence λ_0(u) ∉ E^<_(Q_0) and u ∉ Ŵ^<. ∎

The proof of Theorem 7.3 divides by the denominators of the probabilities P(L). In Proposition 7.5 the failure sits at the empty tuple, where the patterns of a 3-set are its orders. Whether C40 holds in odd characteristic is OPEN; the tests of Section 8.3 find no failure over F_3. The computations of [13d], Sections 4.3 and 4.4 (refined reading, random graph and K_3-free graph, d = 3) are also tests of C40, since for these structures W = Ŵ^< by `cor:ramsey-main` for A^<: over F_3, F_5 and Q every tested instance agrees with Theorem 7.3, and over F_2 the failures are Proposition 7.5 and its complement ([13d], D6, D9; CITED, [13d] not checked).

---

## 8. Computations

All commands run in `experiments/local-coefficients` after

    cargo build --release --example eppaq15a_twograph --example eppaq15a_gain --example eppaq15a_c40

with `RAYON_NUM_THREADS=2` and a timeout (prefix `./target/release/examples/`). The three programs are new files of this run.

### 8.1 `examples/eppaq15a_twograph.rs`: A_3 over Q

This is a copy of `gapanalysis_reducts.rs` ([02], Section 10) with the field Q added to the dispatch; the code of the tests is unchanged. The test `cog` (pairs) and `cog3` (triples, both orbits) decides, for each structure S of A_3 with TEST points, whether every balanced vector of the orbit with support in S is a combination of cogs. W is the Aut(A_3)-invariant subspace generated by one cog; it is computed exactly as the local closure of the versions of the cog with respect to the random ordered graph (`cor:ramsey-main` / YBK, Theorem 8.14). "exact" means: equal dimensions.

    ./target/release/examples/eppaq15a_twograph cog two-graph 2 6
    F_2 | structures S with 6 points: 1024 of 1024 | balanced space not zero: 1024 | largest dimension 6 | exact 16 | not exact 1008
    ./target/release/examples/eppaq15a_twograph cog two-graph q 6
    Q   | structures S with 6 points: 1024 of 1024 | balanced space not zero: 1024 | largest dimension 6 | exact 1024 | not exact 0
    ./target/release/examples/eppaq15a_twograph cog two-graph q 7 4000
    Q   | structures S with 7 points: 4000 of 32768 | balanced space not zero: 4000 | largest dimension 10 | exact 4000 | not exact 0
    ./target/release/examples/eppaq15a_twograph cog3 q 6
    Q   | outside the two-graph: 1024 of 1024 | balanced not zero: 8 | exact 1024 ; in the two-graph: 1024 of 1024 | balanced not zero: 8 | exact 1024
    ./target/release/examples/eppaq15a_twograph cog3 q 7 4000
    Q   | outside: 4000 of 32768 | balanced not zero: 216 | largest dimension 3 | exact 4000 ; in: balanced not zero: 195 | largest dimension 2 | exact 4000
    ./target/release/examples/eppaq15a_twograph cog3 q 8 3000
    Q   | outside: 3000 of 2097152 | balanced not zero: 464 | largest dimension 5 | exact 3000 ; in: balanced not zero: 464 | largest dimension 4 | exact 3000

The F_2 line reproduces [02], Section 10. The Q lines agree with Theorem 5.3 (d ≤ 3).

### 8.2 `examples/eppaq15a_gain.rs`: T_Γ^< for Γ = Z/2, Z/3, Z/4; type averages; arcs

*Mode `cog N D FIELD TEST [MAX_S]`.* The same test for T_(Z/N)^<, with B = the generic ordered Z/N-gain graph (a free amalgamation class with all orders: Ramsey by [EHN], Theorem 1.2; (H1) and (LS) by [09], Theorem 2.4). The versions of a cog are all gain graphs e_0 + δf on its support (the program asserts that they have the same two-graph). Each test structure S is given by its unique gain graph with e(0, ·) = 0. For D = 2 the cog is ((0, 2), (1, 3)) on the trivial two-graph; for D = 3 it is ((0, 2, 4), (1, 3, 5)) with c = value on the eight mixed triples and c(a_j, b_j, x) = 0, for each value of Z/N. The last field of each line counts instances where the local side is smaller than W (impossible; 0 in every run).

    cog 2 2 2 6   F_2 | 1024 of 1024 | exact 16   | not exact 1008
    cog 2 2 q 6   Q   | 1024 of 1024 | exact 1024 | not exact 0
    cog 3 2 3 5   F_3 | 729 of 729   | exact 27   | not exact 702
    cog 3 2 2 5   F_2 | 729 of 729   | exact 729  | not exact 0
    cog 3 2 5 5   F_5 | 729 of 729   | exact 729  | not exact 0
    cog 3 2 q 5   Q   | 729 of 729   | exact 729  | not exact 0
    cog 3 2 3 6 2000   F_3 | 2000 of 59049 | largest dimension 6 | exact 1    | not exact 1999
    cog 3 2 2 6 2000   F_2 | 2000 of 59049 | largest dimension 6 | exact 2000 | not exact 0
    cog 3 2 q 6 2000   Q   | 2000 of 59049 | largest dimension 6 | exact 2000 | not exact 0
    cog 4 2 2 5   F_2 | 4096 of 4096 | exact 512  | not exact 3584
    cog 4 2 3 5   F_3 | 4096 of 4096 | exact 4096 | not exact 0
    cog 4 2 5 5   F_5 | 4096 of 4096 | exact 4096 | not exact 0
    cog 4 2 q 5   Q   | 4096 of 4096 | exact 4096 | not exact 0
    cog 3 3 F 7 1000, F = q, 3, 2: for each of the three orbits (c = 0, 1, 2): 1000 of 14348907 | balanced space not zero: 3, 2, 3 | exact 1000 | not exact 0

For pairs, the instances fail exactly when char F divides |Γ|, as Theorem 5.3 says. For triples of T_3^< the windows with 7 points rarely carry a balanced vector, so these runs are weak evidence only.

*Mode `av N SIZE SEEDS`* checks (∗) of Lemma 2.7 (2) directly: for SEEDS random Z/N-two-graphs on SIZE points it lists the |Γ|^(SIZE−1) types of a new point and compares the type distributions over all injective tuples of length at most 3.

    av 2 6 5:  5 random two-graphs on 6 points, family of 32 types each; 780 tuples checked: the distribution depends only on the type of the tuple
    av 3 6 5:  family of 243 types each; 780 tuples checked: same
    av 4 6 5:  family of 1024 types each; 780 tuples checked: same

*Mode `arcs`* checks Remark 3.3 (2): it solves, over Q, the linear system for weights on the arcs of a finite set C with a circular order and the linear order 0 < 1 < ... (one equation Σ μ = 1, one equation per increasing pair).

    cyclic order 1 3 2 4 on 1 < 2 < 3 < 4: weights satisfying (*) exist: false
    k = 3: cyclic orders: 2, with weights satisfying (*): 2
    k = 4: cyclic orders: 6, with weights satisfying (*): 2
    k = 5: cyclic orders: 24, with weights satisfying (*): 2
    k = 6: cyclic orders: 120, with weights satisfying (*): 2

(For k ≥ 4 only the two cyclic orders that come from the linear order and its reverse admit weights.)

---

### 8.3 `examples/eppaq15a_c40.rs`: a direct test of Theorem 7.3

For the random graph and d = 3, the program computes the refined spaces E^r of the subspace W generated by a vector g (from the refined coefficients of g at the enumerated subsets of its support, [13d], Lemma 1.2) and the spaces E^< of the note for the random ordered graph (from the versions of g on all orders of its support, with `local_data` of the crate). For a graph S, ordered by its indices, it compares dim(Ŵ^r ∩ V_S) with dim(Ŵ^< ∩ V_S); the program asserts dim(Ŵ^< ∩ V_S) ≤ dim(Ŵ^r ∩ V_S). Default generator: g = ∂{0,1,2,3} on the perfect matching ([13d], Proposition 5.1).

    eppaq15a_c40 example 2   F_2 | dim(Ŵ^r ∩ V_S) = 1 | dim(Ŵ^< ∩ V_S) = 0
    eppaq15a_c40 example 3   F_3 | dim(Ŵ^r ∩ V_S) = 1 | dim(Ŵ^< ∩ V_S) = 1
    eppaq15a_c40 example q   Q   | dim(Ŵ^r ∩ V_S) = 1 | dim(Ŵ^< ∩ V_S) = 1
    eppaq15a_c40 q 6         Q   | all 32768 graphs S on 6 points | refined side not zero: 20020 | equal: 32768 | different: 0
    eppaq15a_c40 2 6         F_2 | all 32768 | refined side not zero: 14742 | equal: 32696 | different: 72 | largest difference 1
    eppaq15a_c40 3 6         F_3 | all 32768 | refined side not zero: 20020 | equal: 32768 | different: 0
    eppaq15a_c40 q 7 3000    Q   | 3000 of 2097152 | refined side not zero: 2719 | different: 0
    eppaq15a_c40 3 7 3000    F_3 | 3000 of 2097152 | refined side not zero: 2719 | different: 0
    eppaq15a_c40 rand q 4 40 6 100   Q   | random generators on 4 points | instances 3800 (refined side not zero 3679) | different: 0
    eppaq15a_c40 rand 2 4 40 6 100   F_2 | instances 3800 (3403) | different: 0
    eppaq15a_c40 rand 3 4 40 6 100   F_3 | instances 3800 (3658) | different: 0
    eppaq15a_c40 rand q 5 20 6 60    Q   | random generators on 5 points | instances 1200 (1199) | different: 0
    eppaq15a_c40 rand 2 5 20 6 60    F_2 | instances 1200 (1183) | different: 0

Over Q every instance agrees with Theorem 7.3. Over F_2 the matching generator gives 72 graphs S with a difference of 1, in agreement with Proposition 7.5; I did not analyse them one by one. The random generators met no difference in these samples.

---

## 9. Open questions

1. Reading R1 over Q without extreme amenability of any stabiliser G_Y: do Step 4 and twin rules hold (C16)? Is there a structure of reading R1 with (LS) whose stabilisers never become EA?
2. Is G = Aut(A) amenable for every structure of reading R1 (C15)? Does amenability of G alone give the conclusion of `lem:fixed-classes` in characteristic 0 ([13a] C23, here C14)?
3. Is the space 𝒳 of Section 6.1 the universal minimal flow of Aut(T_Γ^<), and is Aut(T_Γ^<) uniquely ergodic?
4. Does C40 hold in odd characteristic?
5. Is Aut(A_1/{q}) extremely amenable? Then A_1 would show that EPPA (or (AV)) cannot be dropped from Corollary 4.2 (Remark 3.3 (2)).
