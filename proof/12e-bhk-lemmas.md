# 12e. Lemmas on T that the proofs use

> **Note (2026-12-22).** The proofs in `12b`, `12c` and `12d` use some lemmas of reports that are now only in the archive. This file collects these lemmas with their proofs. The text of the parts is copied without changes from the reports, so each part keeps the numbers of its source. `12a` does not use this file.
>
> Cited from the literature, not proved here: T is homogeneous ([BHK] Theorem 1), and Lin_F(Q^m) has finite length for Aut(Q) for every m and every field ([YBK] Claim D.1). Short names in brackets such as [G] or [fpmix]: see `12-bhk.md` §7. Paths that start with `proof/12-bhk/`, `round1/`, ..., `round5/` or `code/` are paths in the archive `proof/12-bhk-archive.tar.gz`. Paths in a session scratchpad no longer exist.

---

## 1. The structure T, flips and reindexings ([G] §1)

Source: `round1/G-general.md` §1. Check: `round1/V2-modules-check.md`, CONFIRMED. In `12c` and `12d`, "[G] (F1)" is the fact (F1) below. [flrgen] (F1) is the same fact for one colour.

**1.1 The structure.** Let I = (Q, <). A *word* is a finite subset of Q. The red leaves X and the blue leaves Y are two disjoint copies of the set of words. For distinct red leaves x, x', the *red split* is λ_r(x, x') = min(x Δ x'). For distinct blue leaves y, y', the *blue split* is λ_b(y, y') = max(y Δ y'). A *level* is an element of Q. The relation R(a, b, c, d) holds if and only if {a, b} and {c, d} are monochromatic pairs of distinct points and λ(a, b) ≤ λ(c, d); the two pairs can have different colours. The unary predicate U marks the red leaves. CITED: [BHK] §5 (explicit description of the Fraïssé limit T).

**1.2 Cited facts.** (F1) T is homogeneous, and its age K is a finitely bounded strong amalgamation class ([BHK] Thm. 1, Obs. 2, Prop. 4). So the orbit of a tuple is determined by its quantifier-free type. For a tuple of leaves, the quantifier-free type is given by the colours, the equalities, and the order type of the levels of all monochromatic pairs. (F2) [BHK] Prop. 5: for every embedding f of T_{2m−3} into T_N there is a red leaf u of the copy such that χ_m(u, v) = |u ∩ v| mod m takes all m values when v runs over the blue leaves of the copy. (F3) Aut(T) is amenable ([BHK] Obs. 6). (F4) [Ev] Question 1.2 asks for FL for every structure that is homogeneous in a finite relational language; [Ev] Remark 1.3 says that a negative answer over a finite field gives a negative answer to a question of Macpherson and a counterexample to Thomas's conjecture.

**1.3 Notation.** G = Aut(T). F is a field. For a G-set P, Lin_F(P) is the space of finitely supported functions P → F, and I(P) is the kernel of the total sum. M = Lin_F(X × Y) = Lin_F(X) ⊗ Lin_F(Y). I_X = I(X), I_Y = I(Y).

- A *red closed ball at level j* is a set B^r(j, π) = {x : x ∩ (−∞, j) = π} with π a word in (−∞, j). Two distinct red leaves lie in one red closed ball at level j if and only if their split is ≥ j. The two *red open balls* below it are fixed by the bit at j.
- A *blue closed ball at level j* is B^b(j, σ) = {y : y ∩ (j, ∞) = σ} with σ a word in (j, ∞). Two distinct blue leaves lie in one blue closed ball at level j if and only if their split is ≤ j.
- Z is the set of triples z = (j, π, σ): a level, a red closed ball at j and a blue closed ball at j. R_j and B_j are the sets of red and blue closed balls at level j.

**1.4 Flips and reindexings.** For a level j and a word π in (−∞, j), the *red flip* φ = φ^r_{j,π} maps x to x Δ {j} if x ∩ (−∞, j) = π, and fixes x otherwise. It fixes every blue leaf. For a word σ in (j, ∞), the *blue flip* ψ^b_{j,σ} maps y to y Δ {j} if y ∩ (j, ∞) = σ, and fixes y otherwise. For α ∈ Aut(Q), the *reindexing* α̃ maps every word w to α(w).

**Lemma 1.1.** Flips and reindexings are automorphisms of T. A flip preserves every split. A reindexing α̃ maps a split ℓ to α(ℓ). PROVED.

*Proof.* Let φ = φ^r_{j,π}. If x and x' both lie in B^r(j, π), then φ changes both at j, so x Δ x' does not change. If exactly one of them lies in the ball, then they differ below j, so the minimum of x Δ x' is below j and does not change. If neither lies in the ball, nothing changes. φ fixes the blue leaves. So φ preserves all red splits and all blue splits, hence R and U. The blue case is the mirror image. A reindexing maps min(x Δ x') to α(min(x Δ x')) and max to α(max), and it preserves the order of levels. ∎

**Lemma 1.2 (moving pairs and closed balls).** (1) Let (x, x') and (w, w') be two pairs of distinct red leaves with the same split j. Then a product of red flips maps x to w and x' to w'. (2) A product of red flips at levels < j maps any red closed ball at level j to any other one. (3) The mirror statements hold for blue leaves and blue flips. PROVED.

*Proof.* (1) For each position i in x Δ w, apply the red flip at level i whose prefix is the current prefix of the moving word below i. Each step changes the moving word only at i. After these steps x becomes w, and x' becomes some w'' with λ_r(w, w'') = j (Lemma 1.1). Now w'' and w' lie in the open ball at level j that does not contain w. They differ only above j. Apply flips at the positions of w'' Δ w', with the prefix of the moving word. These flips are at levels > j, and their prefixes differ from the prefix of w below these levels, so they fix w. (2) The same procedure with the positions of π Δ π' (all below j) maps the prefix π to π'. (3) Mirror. ∎

---

## 2. The h-basis and the flip formula ([G] §2.1)

Source: `round1/G-general.md` §2.1. Check: `round1/V2-modules-check.md`, CONFIRMED.

**2.1 The basis.** Identify Lin_F(X) with the restricted tensor product ⊗_{i∈Q} F{e_0, e_1}; the word x corresponds to the tensor with e_1 at the positions of x and e_0 elsewhere. Put δ = e_0 − e_1. For a finite set D ⊆ Q, put

 h_D = (δ at the positions of D, e_0 elsewhere) = Σ_{S ⊆ D} (−1)^{|S|} x_S,

where x_S is the red word S. Möbius inversion gives x_S = Σ_{D ⊆ S} (−1)^{|D|} h_D. So {h_D} is a basis of Lin_F(X), and {h_D : D ≠ ∅} is a basis of I_X. The same definitions give a basis h_E of Lin_F(Y).

**Lemma 2.1 (splits in the h-basis).** For every level k:
(1) span{x − x' : λ_r(x, x') ≥ k} = span{h_D : D ≠ ∅, max D ≥ k}, and the same with ">" in both places.
(2) span{y − y' : λ_b(y, y') ≤ k} = span{h_E : E ≠ ∅, min E ≤ k}, and the same with "<".
PROVED; COMPUTED (check C2, §12).

*Proof.* (1) Let m = max D ≥ k and D' = D ∖ {m}. Then h_D = Σ_{S ⊆ D'} (−1)^{|S|} (x_S − x_{S∪{m}}), and each pair x_S, x_{S∪{m}} has split m. Conversely, let λ_r(x, x') = p ≥ k. In x_x − x_{x'} = Σ_{D ⊆ x} (−1)^{|D|} h_D − Σ_{D ⊆ x'} (−1)^{|D|} h_D, the terms with max D < p are the same on both sides, because x and x' agree below p. The other terms have max D ≥ p ≥ k. (2) is the mirror image, since the blue split is a maximum. ∎

**Lemma 2.2 (flip formula, D4).** Let φ = φ^r_{j,π} and D finite. Then

 (φ − 1) h_D = c · (−1)^{|π|} · [π ⊆ D_{<j}] · Σ_{S ⊆ π} (−1)^{|S|} h_{S ∪ {j} ∪ D_{>j}},

with c = −1 if j ∉ D and c = −2 if j ∈ D. Here D_{<j} = D ∩ (−∞, j) and D_{>j} = D ∩ (j, ∞). For a blue flip ψ = ψ^b_{j,σ}, the mirror formula holds: (ψ − 1) h_E = c (−1)^{|σ|} [σ ⊆ E_{>j}] Σ_{S ⊆ σ} (−1)^{|S|} h_{E_{<j} ∪ {j} ∪ S}. PROVED; COMPUTED (check C1, §12).

*Proof.* As an operator, φ − 1 = P_π ⊗ (s_j − 1) ⊗ 1. Here P_π projects the positions below j onto e_π, and s_j swaps e_0 and e_1 at position j. On the positions below j, h_D is a pure tensor with δ at D_{<j} and e_0 elsewhere. The coefficient of e_1 in e_0 is 0, and the coefficient of e_{π(i)} in δ is (−1)^{π(i)}. So P_π maps this part to [π ⊆ D_{<j}] (−1)^{|π|} e_π. Next, (s_j − 1) e_0 = −δ and (s_j − 1) δ = −2δ. Finally, e_π = Σ_{S⊆π} (−1)^{|S|} (δ at S, e_0 elsewhere). ∎

Consequences. A red flip never decreases max D, and a blue flip never increases min E. The image of φ − 1 lies in e_π ⊗ δ_j ⊗ (anything above j). We write r_{j,π} = x_π − x_{π∪{j}} = Σ_{S⊆π} (−1)^{|S|} h_{S∪{j}} (a red pair with split j) and b_{j,σ} = y_σ − y_{σ∪{j}} = Σ_{S⊆σ} (−1)^{|S|} h_{{j}∪S} (a blue pair with split j).

---

## 3. Generators of G ([F] Lemma 1.1)

Source: `round1/F-compute.md` §1.1. Check: `round1/V3-chains-compute-check.md`, CONFIRMED. "D4" is Lemma 2.2 of part 2 above. "D1" is the statement that flips and reindexings generate a dense subgroup of G.

Positions are rationals; a red word or a blue word is a finite set of
positions. For a finite set D of positions, h_D is the tensor product with
delta = e_0 - e_1 at the positions in D and e_0 elsewhere. Then h_D, for D
finite, is a basis of Lin(X), and the vectors h_D (x) h_E (we call them
*states* (D, E)) form a basis of Lin(X x Y). In the standard basis,
h_D = sum over S subset of D of (-1)^|S| e_S. This change of basis is an
involution.

Let r_j be the red node flip at level j with empty prefix, and b_j the blue
node flip at level j with empty suffix. Put U_j = r_j - 1 and V_j = b_j - 1.
By D4 with empty prefix and empty suffix (Section 2):

    U_j h_D = c h_{R_j D},  R_j D = {j} u D_{>j},  c = -1 if j not in D, c = -2 if j in D;
    V_j h_E = c h_{L_j E},  L_j E = E_{<j} u {j},  c = -1 if j not in E, c = -2 if j in E.

So U_j and V_j map each state to a multiple of one state. Over F_2 the
coefficient -2 is 0.

**Lemma 1.1 (generators).** A subspace of Lin_F(T^d) is G-invariant if and
only if it is invariant under all r_j, all b_j and all reindexings
sigma in Aut(Q, <). The G-submodule generated by v is the span of all
products of the operators U_j, V_j, sigma applied to v.

*Proof.* (1) Let pi be a finite set of positions below j, let i = max pi and
pi' = pi \ {i}. Let f_{j,pi} be the red flip at level j with prefix pi. Then
f_{j,pi} = f_{i,pi'} f_{j,pi'} f_{i,pi'}. Indeed, f_{i,pi'} maps the words
with prefix pi below j to the words with prefix pi' below j, and back. It
maps the words with prefix pi' below j to words with prefix pi below j. It
does not change any other word in a way that f_{j,pi'} sees. By induction on
|pi|, the flips with empty prefix generate all red node flips. The blue case
is the mirror image. (`checks2.py` confirms this in T_N for N <= 4: the
flips with empty prefix generate a group of order 2^(2^N - 1), and this
group contains all node flips.)
(2) Let g in G and let A be a finite set of leaves. The map g induces an
order automorphism g_* of the levels. Let sigma be the reindexing by g_*.
Then sigma^{-1} g fixes every level. Let P be a finite set of positions
that contains all positions of the words in A and in sigma^{-1} g(A). By
the argument in the proof of BHK Observation 6 (with BHK Lemma 3 for the
identity map of [n]), the restriction of sigma^{-1} g to A extends to an
automorphism tau of T_P that fixes every level. The automorphism tau is a
pair of tree automorphisms, so tau is a product of node flips at levels in
P with prefixes in P. These node flips of T act on the words with
positions in P as in T_P. So sigma tau agrees with g on A. Thus node flips
and reindexings generate a dense subgroup of G. This proves D1.
(3) A vector with finite support is moved by g as by any element that
agrees with g on its support. So a subspace is G-invariant if and only if
it is invariant under the dense subgroup. The flips are involutions and
r_j = 1 + U_j. So the span of all g v equals the span of all products of
U_j, V_j, sigma applied to v. QED.

---

## 4. Tests for equivariance ([x2yeven] Lemma 1.1, [sigma] Lemma 1.1)

Sources: `round4/x2yeven.md` §1 and `round4/sigma.md` §1. Checks: `round4/V2-char2-check.md` and `round4/V3-sigma-compute-check.md`. Here U_j = φ_{j,∅} − 1 and V_j = ψ_{j,∅} − 1.

**Lemma 1.1 (equivariance test).** Let M, M' be smooth G-modules and θ : M → M' linear. If θ commutes with all φ_{j,∅}, all ψ_{j,∅} and all α̃, then θ is G-equivariant. PROVED.

*Proof.* The subgroup H generated by the empty-prefix flips, the empty-suffix flips and the reindexings contains every node flip. (For i < j, φ_{i,∅} φ_{j,∅} φ_{i,∅}^{−1} is the flip at j with prefix {i}. Induction on the prefix gives every prefix. The same holds for blue.) Node flips and reindexings generate a dense subgroup of G (task context, [G] §1). So H is dense. Let g ∈ G and v ∈ M. Let K be an open subgroup that fixes v and θ(v). The coset gK is open, so it contains some h ∈ H, h = gk with k ∈ K. Then θ(gv) = θ(hk^{−1}v) = θ(hv) = hθ(v) = gkθ(v) = gθ(v). ∎

**Lemma 1.1 (isomorphism test).** Let M = A/B and M' = A'/B' be G-subquotients of smooth G-modules. Let f: M → M' be a linear bijection that commutes with every U_j, every V_j and every reindexing. Then f is an isomorphism of G-modules. PROVED.

*Proof.* f commutes with r_j = 1 + U_j, with b_j = 1 + V_j and with the reindexings, so it commutes with every element of G_0. Let m ∈ M and g ∈ G. The stabilisers of m and of f(m) are open, because the modules are smooth. Let K be their intersection. G_0 is dense, so g = g_0 k with g_0 ∈ G_0 and k ∈ K. Then f(g m) = f(g_0 m) = g_0 f(m) = g_0 k f(m) = g f(m). ∎

---

## 5. Orbits and trees ([flrgen] Proposition 2.1)

Source: `round2/flrgen.md` §2. Check: `round2/V2-one-tree-check.md`.

**Proposition 2.1 (orbits).** The G-orbits on X^(a) (injective a-tuples) correspond to the *leveled binary trees* on the leaf set [a]. Such a tree is a rooted binary tree with leaves [a], together with a weak order on its internal nodes in which every node lies strictly below its children. For a = 3 there are exactly three orbits, one for each choice of the leaf that splits off at the root. Each is the image of O_3 = {(x_1, x_2, x_3) : λ(x_1, x_2) = p > q = λ(x_1, x_3)} under a permutation of coordinates. PROVED.

*Proof.* By (F1), the orbit of y ∈ X^(a) is determined by the weak order of the splits λ(y_i, y_j). The splits of distinct words form an ultrametric. On three leaves the minimum split occurs exactly twice ([BHK] (ii)), so the meets form a binary tree. The splits are the levels of the internal nodes. Conversely, every leveled binary tree is realised by words: this follows from BHK Lemma 3 with A = ∅. For a = 3 the tree has two internal nodes, a root and a cherry. The root lies strictly below the cherry. ∎

---

## 6. Relative length ([fpgen] §2.2)

Source: `round2/fpgen.md` §2.2. Check: `round2/V1-fibre-products-check.md`, CONFIRMED.

**2.2 Relative length.** Let H be one of G, G_r, G_b, Aut(Q), acting on Λ through the level map. For a finite set L ⊆ Q with |L| = n, let H_L be the pointwise stabiliser of L in H.

**Lemma 2.2.** For every smooth H-module M, length_{H_L}(M) ≤ length_H(M ⊗ Lin(Λ^(n))). PROVED.

*Proof.* For an H_L-submodule W of M, let Φ(W) = span{gw ⊗ gL : g ∈ H, w ∈ W}. Write M ⊗ Lin(Λ^(n)) = ⊕_{L'} M ⊗ L'. The component of Φ(W) at L is span{gw : α_g(L) = L} = span{gw : g ∈ H_L} = W, because an increasing map fixes a finite set setwise only if it fixes it pointwise. So Φ is injective and keeps strict inclusions. ∎

---

## 7. The flip formula for a high flip ([fpgen] (F1)) and one leaf with markers ([fpgen] §4)

Source: `round2/fpgen.md` §1 and §4. Check: `round2/V1-fibre-products-check.md`, CONFIRMED. `12b` uses Fact 4.2 and Lemma 4.4 (2). Theorem 4.1 is the case a = 1 of `12b` Theorem 3.6.

- r_{t,π} = x_π − x_{π ∪ {t}} for a word π ⊆ (−∞, t). It is a red pair with split t. For D ⊆ (−∞, t), [G] Lemma 2.2 gives (φ_{t,π} − 1) h_D = −(−1)^{|π|} [π ⊆ D] r_{t,π}. (F1)

**4.1 Statement.**

**Theorem 4.1.** For every field F and every c ≥ 0, the G-module Lin_F(X × Λ^c) has finite length. PROVED (uses [YBK] Claim D.1, CITED: "the ordered atoms (Q, <) … have the finite length property over any field", [YBK] lines 1825–1827; that is, Lin_F(Q^m) has finite length for Aut(Q) for every m).

Λ^c is a finite disjoint union of G-sets isomorphic to Λ^(n), n ≤ c (by the equality and order pattern). So it suffices to treat Lin(X × Λ^(n)).

**Fact 4.2.** For every n and every finite set A ⊆ Q, Lin(Λ^(n)) has finite length as an Aut(Q)_A-module. *Proof.* Lemma 2.2 bounds it by length_{Aut(Q)}(Lin(Λ^(n) × Λ^(|A|))). This is finite by [YBK] Claim D.1. ∎

**4.2 The modules M^k.** For L ∈ Λ^(n) write L = {ℓ_1 < … < ℓ_n}, ℓ_0 = −∞, ℓ_{n+1} = +∞. For 1 ≤ k ≤ n + 1 let Ω_k = {(L, R) : L ∈ Λ^(n), R a red closed ball at level ℓ_k(L)} (for k = n + 1, R is a red word). Let M^k = Lin(Ω_k) = ⊕_L Lin(R_{ℓ_k(L)}) ⊗ L. Then M^{n+1} = Lin(X × Λ^(n)).

A red closed ball at level ℓ is a word in (−∞, ℓ). So Lin(R_ℓ) has the h-basis h_D, D ⊆ (−∞, ℓ). A red flip at a level j < ℓ acts on it by the flip formula, and a red flip at a level j ≥ ℓ acts trivially. So M^k has the basis h_D ⊗ L with D ⊆ (−∞, ℓ_k(L)).

The *position* of (D, L) is ∅ if D = ∅; it is the slot (ℓ_{i−1}, ℓ_i) if ℓ_{i−1} < max D < ℓ_i (1 ≤ i ≤ k); it is the marker ℓ_i if max D = ℓ_i (1 ≤ i ≤ k − 1). Order the positions by the value of max D: ∅ < (ℓ_0, ℓ_1) < ℓ_1 < (ℓ_1, ℓ_2) < … < ℓ_{k−1} < (ℓ_{k−1}, ℓ_k). A red flip never decreases max D ([G] Lemma 2.2), and a reindexing keeps the position. So, for each position c, M^k_{≥c} = span{h_D ⊗ L : position ≥ c} is a G-submodule. The layers are:
- the bottom M^k / M^k_{>∅} ≅ Lin(Λ^(n)) (augmentation on the ball factor);
- the slot layers A_i, with basis the classes of h_D ⊗ L with ℓ_{i−1}(L) < max D < ℓ_i(L);
- the marker layers E_i (i ≤ k − 1), with basis the classes of h_D ⊗ L with max D = ℓ_i(L).

**4.3 The slot lemma.**

**Lemma 4.3 (pure generation in a slot layer).** Let U be a submodule of A_i. For t ∈ Q let N_i(t) = Lin{L : ℓ_{i−1}(L) < t < ℓ_i(L)} and let W_U(t) = {m ∈ N_i(t) : [r ⊗ m] ∈ U}, where r is a red pair with split t. Then: (1) W_U(t) does not depend on r; it is an Aut(Q)_t-submodule of N_i(t); and W_U(β(t)) = β W_U(t) for β ∈ Aut(Q). (2) U = Σ_t [I_t ⊗ W_U(t)], where I_t is the span of the red pairs with split t. (3) So U ↦ W_U(t_0) is injective and keeps strict inclusions, and length(A_i) ≤ length_{Aut(Q)_{t_0}}(N_i(t_0)) < ∞. PROVED.

*Proof.* (1) Red flips move r to every pair with split t and fix every L. The stabiliser of r in G maps onto Aut(Q)_t: for β ∈ Aut(Q)_t, red flips below t map β̃ r back to r ([G] Lemma 1.2). (2) "⊇" is the definition. "⊆": induction on the number of sets D in the h-support. Let u = Σ_D [h_D ⊗ m_D] ∈ U, where m_D is a combination of the L with ℓ_{i−1}(L) < max D < ℓ_i(L). Let M be the largest max D in the support, and let π be maximal for inclusion among the D with max D = M. Let τ = min{ℓ_i(L) : L ∈ supp m_π} > M. Choose t with M < t < τ. Every D of the support satisfies D ⊆ (−∞, t). Let φ = φ_{t,π}. On a summand with t ≥ ℓ_k(L), φ acts trivially. Otherwise, (F1) gives (φ − 1)h_D = −(−1)^{|π|}[π ⊆ D] r_{t,π}. If D ⊇ π, then max D ≥ M, so max D = M, and D = π by maximality. So (φ − 1)u = −(−1)^{|π|}[r_{t,π} ⊗ m_π]. For L ∈ supp m_π, ℓ_{i−1}(L) < M < t < τ ≤ ℓ_i(L). So m_π ∈ W_U(t). No marker of an L ∈ supp m_π lies in [M, t]. So some β ∈ Aut(Q) fixes all these markers and maps t to M. Then β̃ fixes m_π and maps r_{t,π} to a red pair with split M. So m_π ∈ W_U(M). The vector h_π is a combination of red pairs with split M = max π ([G] Lemma 2.1, proof). So [h_π ⊗ m_π] ∈ U, and u − [h_π ⊗ m_π] ∈ U has a smaller support. (3) By (1) and (2), W_U(t_0) determines U. Fact 4.2 gives finiteness, since N_i(t_0) ⊆ Lin(Λ^(n)) is an Aut(Q)_{t_0}-submodule. ∎

The point of the slot lemma: inside a slot, the top red level max D is not a marker. So the fresh level t of the deep twin can be moved back down to max D by a reindexing that fixes all the blue data. §6.2 shows that this move fails when the blue data have positions at the red top level.

**4.4 The marker layers and the proof of Theorem 4.1.**

**Lemma 4.4 (marker layers).** (1) If char F ≠ 2, then E_i has finite length. (2) If char F = 2, then E_i ≅ M^i as G-modules. PROVED.

*Proof.* (1) The classes of r_{ℓ,π} ⊗ L, with ℓ = ℓ_i(L) and π ⊆ (−∞, ℓ), form a basis of E_i (the change from the classes of h_{S∪{ℓ}} ⊗ L is unitriangular). Let u = Σ c_{L,π} [r_{ℓ_i(L),π} ⊗ L] ∈ U ⊆ E_i, let ℓ* be the largest ℓ_i(L) of the support, and let π_0 be a prefix that occurs at ℓ*. The flip φ = φ_{ℓ*,π_0} negates the terms with ℓ_i(L) = ℓ* and π = π_0. It fixes the other terms at ℓ*. On a term with ℓ_i(L) < ℓ*, it adds terms with max D ≥ ℓ*, which lie in a higher position. So (1 − φ)u/2 = [r_{ℓ*,π_0} ⊗ m] with m = Σ_L c_{L,π_0} L. This is the part of u at (ℓ*, π_0). Induction on the support gives U = Σ_{ℓ,π} [r_{ℓ,π} ⊗ W_U(ℓ)], where W_U(ℓ) ⊆ Lin{L : ℓ_i(L) = ℓ} is an Aut(Q)_ℓ-submodule (the stabiliser of a red closed ball at ℓ maps onto Aut(Q)_ℓ, and N_r is transitive on these balls). As in Lemma 4.3 (3), length(E_i) ≤ length_{Aut(Q)_ℓ}(Lin(Λ^(n))) < ∞. (2) Map the class of h_D ⊗ L (max D = ℓ_i(L)) to h_{D ∖ {ℓ_i(L)}} ⊗ L ∈ M^i. A red flip at a level j < ℓ_i acts on both sides by the same flip formula. A red flip at ℓ_i acts trivially on both sides: on the left the coefficient c = −2 of [G] Lemma 2.2 vanishes; on the right it fixes every ball at ℓ_i. A red flip above ℓ_i acts trivially on both sides: on the left its terms lie in a higher position. Reindexings agree. ∎

*Proof of Theorem 4.1.* Induction on k shows that M^k has finite length for 1 ≤ k ≤ n + 1. M^k has a finite filtration whose layers are: the bottom Lin(Λ^(n)) (finite length by [YBK]); the slot layers A_i (Lemma 4.3); and the marker layers E_i with i ≤ k − 1 (Lemma 4.4: finite directly if char F ≠ 2, and isomorphic to M^i with i < k if char F = 2). For k = 1 there are no marker layers. Finally M^{n+1} = Lin(X × Λ^(n)). ∎
