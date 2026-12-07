# 15a. Reading R1 over the rationals: an EPPA reduct with a generic order

Status of this file: run 1, in progress. Sections 0 to 7 written; Section 8 (computations) in progress. Nobody has checked it.

**Question.** Let A⁻ be a countable homogeneous structure with finitely many relations, no algebraicity and an EPPA age. Let A be A⁻ with an independent generic linear order, and suppose that A has least supports. Over F = Q, is W = Ŵ for every d and every equivariant W ⊆ Lin_F binom(A, d)?

**Short answer.** Yes, if the point stabilisers of A are extremely amenable (Corollary 4.2). This covers the whole test family T_Γ^< (Γ a finite abelian group), including A_3 = T_(Z/2)^<. For T_Γ^< the answer is: W = Ŵ for every d over F if and only if char F does not divide |Γ| (Theorem 5.3). The new tool is a *descent* of the fixed-class property from Aut(A/X ∪ {q}) to Aut(A/X) (Theorem 3.1). It averages over the types of a point q, not over automorphisms; the EPPA of A⁻ and the independence of the order make the type distribution uniform. Without extreme amenability of some stabilisers, Step 4 and the twin rules remain OPEN.

**References.** The note is `experiment.tex`. [13a] = `proof/13a-eppa-method.md` (a check file `proof/13a-eppa-method-check.md` is in progress; I cite only results whose proofs I re-read). [13b] = `proof/13b-eppa-counterexamples.md`, checked in `proof/13b-eppa-counterexamples-check.md` (all claims correct, some after small repairs). [09] = `proof/09-least-supports.md` with `proof/09-check-judgement.md`. [02] = `proof/02-gaps.md`. Downloaded texts in `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/dl/`: [EHN] `ehn/ehn.txt` (Theorem 1.2 at line 156: the class of all orderings of a free amalgamation class is a Ramsey class); [BPT13] `bpt/` (Lemma 13 at line 381: an open subgroup of an extremely amenable group is extremely amenable); [KPT] `kpt/kpt.txt`; [AKL] `13c-akl/akl.txt`.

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
| C6 | In characteristic 0 with EPPA: if G_Y has (MFC) for every Y with \|Y\| = k, then every G_X has (MFC). | PROVED | Corollary 3.2 |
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
| C18 | ([13a] C40) Ŵ^< = Ŵ^r holds for every Aut(A⁻)-equivariant W with W = Ŵ^r; so it holds over Q for every structure covered by [13a] Corollary 5.12 (pure set, random graph, free amalgamation classes, T_Γ). | PROVED, with [13a] Corollary 5.12 CITED (not checked) | Proposition 7.2 |
| C19 | R(E^r) ⊆ E^< (the order-averaged refined coefficients are achieved by W). | PROVED | Lemma 7.3 |
| C20 | ([13a] C40) Ŵ^< = Ŵ^r for every A⁻ and every Aut(A⁻)-equivariant W over Q. | OPEN (reduced to a statement on order patterns) | Section 7.3 |
| C21 | In small windows, the main step for pairs and triples of A_3 holds over Q. | COMPUTED | Section 8 |

---

## 1. Summary

1. **The obstruction in Step 4 is a type function.** Let ψ be a G_X-invariant linear function on a G_X-invariant space V of vectors with coefficient sum zero on each orbit. If G_(X ∪ {q}) has the fixed-class property, then on the vectors whose atoms avoid q, ψ(v) = Σ_a v(a) Θ(tp(x̄, q, a)) for one function Θ of types (Step 1 of Theorem 3.1). So ψ is a "cone over q".
2. **Averaging the apex.** The value ψ(v) does not depend on q. We put q below the atoms of v (the order is generic), and we average over a family of A⁻-types of q over atoms(v) whose distribution over each tuple a depends only on the type of a. EPPA gives such a family: an orbit of a group with finite orbits (Lemma 2.5). The average of Σ_a v(a) Θ(...) is then Σ_a v(a) times a constant, which is 0. We divide by the size of the family, so the characteristic enters here (Theorem 3.1).
3. **The answer.** With extreme amenability of the point stabilisers (as for T_Γ^<), all four steps of `thm:ramsey-main` work over Q (Corollary 4.2). For T_Γ^< the family of all types over a finite set C has |Γ|^(|C|−1) elements, and the descent works in every characteristic prime to |Γ| (Theorem 5.3). In characteristic p dividing |Γ| it fails, in agreement with [13b], Theorem 4.1 and Corollary 3.10.
4. **Amenability.** The same averaging, with invariant measures instead of fixed points, shows that amenability descends from G_(X∪{q}) to G_X (Proposition 6.1). So Aut(T_Γ^<) is amenable. Amenability of G alone is not used and its sufficiency stays OPEN.
5. **C40.** In characteristic 0 a random order transfers the fixed-class property from Aut(A^<) to Aut(A⁻) (Lemma 7.1). C40 holds whenever W = Ŵ^r, for example for the structures of [13a] Corollary 5.12; in general it is OPEN.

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

**Corollary 3.2. PROVED.** Assume Setting 2.0, (H1), EPPA of Age(A⁻), and char F = 0. Let k ≥ 0, and suppose that G_Y has (MFC_F) for every Y with |Y| = k (for example, G_Y is EA for every such Y, Lemma 2.4). Then G_X has (MFC_F) for every finite X.

*Proof.* If |X| ≥ k, choose Y ⊆ X with |Y| = k. G_Y is EA in the example; then G_X is an open subgroup of G_Y, so it is EA ([BPT13], Lemma 13), and Lemma 2.4 applies. (In the general (MFC_F) form, assume (MFC_F) for all |Y| ≥ k.) If |X| < k, induct on k − |X|: choose q ∉ X; G_(X∪{q}) has (MFC_F) by induction, (AV_F)(X, G_X q) holds by Lemma 2.7 (1), and Theorem 3.1 applies. ∎

**Remarks 3.3.**
1. *Where the characteristic enters.* Only in the weights μ_i. In characteristic p, Theorem 3.1 still works if some family with weights summing to 1 satisfies (∗). For T_p^< every family that comes from a group transitive on the relevant pairs has orbit sizes divisible by p ([13b], Lemma 3.9 and Corollary 3.10, checked), and indeed (MFC_F) fails for G = Aut(T_p^<) in characteristic p ([13b], Theorem 4.3, checked). For T_Γ^< and char F ∤ |Γ|, Lemma 2.7 (2) gives a family of size |Γ|^(|C|−1).
2. *Why EPPA (or (AV)) is needed.* For the circular order with a generic linear order (A_1 of `rmk:conj-false`), the type of a point q over a finite set C is the arc of C that contains q. For a = (x, y), the probability that a uniform or orbit-weighted q lies on the arc from x to y is the number of arcs between x and y divided by |C|; it depends on a, not only on tp(a). So (∗) fails, as it must: the conclusion of `lem:fixed-classes` fails for A_1 and X = ∅ in every characteristic (`eg:fixed-classes-fails`), while naming one point turns the circular order into a linear order. (I did not check that Aut(A_1/{q}) is EA; I expect it by the argument of [13b], Proposition 3.8, with two linear orders.)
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

So the example that the task proposes holds: *if Aut(A/X) is extremely amenable for every non-empty finite X, then W = Ŵ over Q.* The hypothesis is the same as "the age of A with one named point is a Ramsey class" (`thm:kpt` and [KPT], Theorem 4.8, applied to the structure with a named point; and [BPT13], Lemma 13, for larger X).

### 4.2 Item 1: which steps hold in reading R1 over Q

| step of `thm:ramsey-main` | what it needs | status in reading R1 over Q |
|---|---|---|
| Step 1 | nothing | holds (formal) |
| Step 2, the twin rule | a twin rule for z over S | exists if G_(S∪{z}) is EA (`lem:twin-rule-exists`); if A⁻ is binary ([13a], Lemma 4.2, applied to A, which is then binary); if A⁻ has free twins (Remark 4.3); for T_Γ^< explicitly ([13b], Lemma 3.7, checked with a repair). OPEN in general (the analogue of [13a] C36) |
| Step 2, `lem:generic-slice-replacement` | a twin rule, (H1), induction | holds once a twin rule is given (proof of Theorem 4.1) |
| Step 3, `lem:support` | (LS) | holds (hypothesis) |
| Step 4, S ≠ ∅ | (MFC_F) for G_S | holds if G_S is EA; holds in characteristic 0 if G_Y has (MFC_F) for all \|Y\| ≥ k (Corollary 3.2); OPEN in general |
| Step 4, S = ∅ | (MFC_F) for G | same; for T_p^< it fails in characteristic p ([13b], Theorem 4.3) and holds in characteristic 0 (Theorem 5.3) |

Averaging inside G_S is impossible ([13a], Lemma 1.3: every compact subgroup of G is trivial). The substitutes that the task lists behave as follows.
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
1. For A_3 in characteristic ≠ 2 and d ≤ 2 this agrees with [02], Proposition 5.3, and [13b], Proposition 4.2 (checked). For d = 3 it agrees with the computations of [02], Section 10 (`cog3` over F_3 and F_5: every instance exact), and with Section 8 over Q.
2. The proof locates the failure in characteristic p exactly as [13b], Theorem 4.3: only Step 4 for S = ∅ can fail, and in Theorem 3.1 it fails only through the weights.
3. A counterexample over Q in the family T_Γ^< does not exist. So the task's suggestion to look for one "avoiding the cocycle mechanism" has a negative answer for this family.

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

For T_Γ^< there is also a direct description. Let 𝒳 be the compact space of Γ-gain graphs e on A with δe = c; G acts on it, and 𝒳 = {e_0 + δf : f ∈ Γ^A}. The image of the Haar measure of Γ^A is G-invariant (g·(e_0 + δf) = e_0 + δ(f_g + f ∘ g⁻¹) for some f_g, by [13b], Lemma 3.2 (3)). The stabiliser of a generic e_0 is Aut(A; e_0, <), the automorphism group of the ordered random Γ-gain graph, which is EA by [EHN], Theorem 1.2, and [KPT], Theorem 4.8; every G-flow receives a G-map from the closure of G·e_0 = 𝒳. I did not check that 𝒳 is the universal minimal flow (it would need the expansion property), nor unique ergodicity.

### 6.2 Random orderings

[AKL] studies G⁻ = Aut(A⁻) acting on the space LO(A) of linear orders, with the uniform random order as invariant measure ([13c], Section 4.4, cites [AKL], Section 9 and Proposition 9.3). Our G is the stabiliser of one order. The proofs here use the random order in a finite form: in Theorem 3.1 the apex is placed at a chosen position in the order, and in Lemma 7.1 the order of a finite set is averaged uniformly. The uniformity of the order (each finite set is ordered independently of A⁻) is what makes the order pattern either constant (Theorem 3.1, Step 4) or uniformly distributed (Lemma 7.1).

### 6.3 What amenability does not give

[13a], Proposition 3.9, shows that amenability gives v in the ℓ¹-closure of J(v) only, and [13a] C23 (amenability alone gives `lem:fixed-classes` in characteristic 0) is still OPEN (C14). Corollary 6.2 shows that G is amenable in all cases where Corollary 4.2 applies, so these cases give no counterexample to C23. Whether G is amenable for every structure of reading R1 is OPEN (C15); Corollary 6.2 reduces it to the amenability of one stabiliser G_Y.

---

## 7. Item 4: [13a] C40

Let A⁻ have (H1), A^< = A⁻ with an independent generic order, H = Aut(A^<) ≤ G⁻ = Aut(A⁻). For a G⁻-invariant W ⊆ Lin_F binom(A⁻, d), Ŵ^< is the local closure of the note for A^<, and Ŵ^r the refined local closure of [13a], Definition 5.2. By [13a], Lemma 5.3 (4) (re-read; the argument is a linear map L from the coefficients of the note to the refined coefficients, with E^r = L(E^<)), W ⊆ Ŵ^< ⊆ Ŵ^r.

### 7.1 Ascent of the fixed-class property

**Lemma 7.1. PROVED.** Let char F = 0 and X finite. Suppose that H_X = Aut(A^< / X) has (MFC_F) for finite unions of H_X-orbits of tuples (increasing or not; an orbit of injective tuples of A^< is a relabelled orbit of increasing tuples). Then G⁻_X has (MFC_F) for finite unions of G⁻_X-orbits of injective tuples of A ∖ X.

*Proof.* We average over the orders of a finite set. Let Q̃_1, ..., Q̃_r be G⁻_X-orbits of injective tuples, V a G⁻_X-invariant space of vectors with coefficient sum 0 on each Q̃_k, and ψ: V → F linear and G⁻_X-invariant. Each Q̃_k is the union of the finitely many H_X-orbits Q_(k,π), where π is the order pattern of (x̄, a). By (MFC_F) for H_X (Lemma 2.3), ψ vanishes on the vectors of V with sum 0 on each Q_(k,π), so ψ(v) = Σ_(k,π) θ_(k,π) Σ_(a ∈ Q_(k,π)) v(a) for some θ_(k,π) ∈ F. Let v ∈ V and C = atoms(v). For every linear order L on X ∪ C that agrees with < on X, the structure (A⁻|(X ∪ C), L) is in Age(A^<), so it embeds into A^< over X; the embedding is a partial isomorphism of A⁻ and extends to g_L ∈ G⁻_X, and the order pattern of (x̄, g_L(a)) is the L-pattern of (x̄, a). So ψ(v) = ψ(g_L(v)) = Σ_k Σ_(a ∈ Q̃_k) v(a) θ_(k, pat_L(x̄, a)). Average over the N linear orders L that extend <|X (N ≠ 0 in F). For a fixed tuple a, a uniformly random such L induces on X ∪ set(a) a uniformly random linear order extending <|X, so the distribution of pat_L(x̄, a) depends only on |X| and the length of a. Hence the average of θ_(k, pat_L(x̄, a)) is a constant β_k, and ψ(v) = Σ_k β_k Σ_(a ∈ Q̃_k) v(a) = 0. ∎

So in [13a], Theorem 5.11 (reading R2 for injective tuples), Step 4 holds in characteristic 0 whenever every H_X has (MFC_F) — for example if A^< is Ramsey, or if A^< satisfies the hypotheses of Corollary 3.2 — without EPPA of A⁻. With EPPA, [13a], Corollary 3.4 already gives it.

### 7.2 C40 when W = Ŵ^r

**Proposition 7.2. PROVED** (given the cited result). If W = Ŵ^r, then Ŵ^< = Ŵ^r. Hence Ŵ^< = Ŵ^r = W for every G⁻-invariant W over every field of characteristic 0 when A⁻ satisfies the hypotheses of [13a], Corollary 5.12 (EPPA, (H1), (LS) for A⁻, twin rules for A⁻; CITED, [13a] not yet checked): the pure set, the random graph, free amalgamation classes in a finite language, and T_Γ (EPPA: [13b], Theorem 3.4; (LS) for T_Γ: [13b], Proposition 3.5; twin rules: [13b], Lemma 3.7 without the order).

*Proof.* W ⊆ Ŵ^< ⊆ Ŵ^r = W. ∎

By Lemma 7.1, the same conclusion holds without EPPA if A⁻ has (H1), (LS) and twin rules, and every H_X has (MFC_F) (for example A^< Ramsey), provided the rest of [13a], Theorem 5.11 and Propositions 5.8, 5.10 is correct.

### 7.3 The general case

Fix an H-orbit Q of increasing m-tuples and b ∈ Q. The coordinates (O, ι) of the note's local coefficient at b fall into fibres over the refined coordinates Ψ (the G⁻-orbit of (set(a), b)); the elements of a fibre are the order patterns of a ∖ b relative to b. Let R be the linear map that sends the refined unit vector e_Ψ to the distribution of the pattern when the points of a ∖ b are ordered uniformly at random relative to b.

**Lemma 7.3. PROVED.** For char F = 0 and G⁻-invariant W: R(E^r_(Q̃)) ⊆ E^<_Q.

*Proof.* Let w ∈ W and C = atoms(w) ∪ b. For every linear order L on C that agrees with < on b, choose g_L ∈ G⁻ that fixes b and realises L on g_L(C) (as in Lemma 7.1). Then g_L(w) ∈ W and (g_L w)|_Q(b) = Σ_(a ⊇ b) w(a) e_(pat_L(a)). The average over L lies in E^<_Q (it is the local coefficient of an average of elements of W), and it equals Σ_(a ⊇ b) w(a) R(e_(Ψ(a))) = R(w|^r(b)). ∎

So Ŵ^r ⊆ Ŵ^< would follow from: *(P) for every fibre Ψ over which W is not zero (some w ∈ W is non-zero on the d-sets of Ψ), all differences e_π − e_π' of patterns in the fibre of Ψ lie in E^<_Q.* Indeed, Ŵ^r and Ŵ^< both force v to vanish on the d-set orbits on which W vanishes, and with (P) and Lemma 7.3 every v ∈ Ŵ^r has v|_Q(b) ∈ (u|_Q(b) + span of the pattern differences) ⊆ E^<_Q for any u ∈ W with the same refined coefficient. For d = m + 1, (P) holds whenever W contains a vector with a single d-set of Ψ through b (two orders of that d-set give the difference); in general a vector of W may have several d-sets through b in one fibre, and the patterns of overlapping sets move together. I did not decide (P) in general, so C40 is OPEN outside Proposition 7.2 (C20).

---

## 8. Computations

(In progress.)
