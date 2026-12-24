# 18a. The C-relation at every level: the main step

This report belongs to the work on `experiment.tex` ("the note"). It studies row 60 of `proof/12-sorts.md` ([12]): the convexly ordered binary branching C-relation at level d ≥ 3. [11], [11b], [11c], [12b], [12c], [12d] are the reports `proof/11-imaginaries.md`, `proof/11b-...`, `proof/11c-...`, `proof/12b-...`, `proof/12c-...`, `proof/12d-...`. [14b-c] is `proof/14b-acl-computations-check.md`. [18b] is `proof/18b-crel-coding.md`, which another agent writes in parallel. [Ev] is D. M. Evans, *Permutation modules for Ramsey structures*.

**Status marks.** PROVED: this report gives a complete proof (checked in [18a-c], see the status below). CITED: the statement is at the place given. COMPUTED: a program checked a finite statement. OPEN: not known.

**Status of this file.** Finished. One independent check: `proof/18a-crel-main-step-check.md` ([18a-c]). It finds no error, three gaps (G1 to G3) and seven nits (N1 to N7). The repairs are in this text.

---

## 0. Result

A = (L; C, <) is the convexly ordered binary branching C-relation, G = Aut(A), and T is the set of its leaves and nodes. A finite set X ⊆ T is *closed* if the meet of any two incomparable elements of X is in X. For d ≥ 0, let

- **(EI_d)**: for every relevant imaginary e at level d there is a finite closed X ⊆ T with G_e = G_X.

This is the part of the hypothesis (EI) that the proof uses. [18b] studies (EI). Section 6 gives a separate short proof of it.

> **Theorem A (Theorem 5.1).** Let d ≥ 0, let F be a field, and assume (EI_d). Then BLin^eq_F(I) = Cog^ex_F(I) for every relevant imaginary orbit I at level d with at least two elements. Moreover W = W^eq for every equivariant subspace W ⊆ Lin_F binom(A, d).
>
> **Theorem B (Theorem 6.2).** Every open subgroup of G is G_X for a finite closed X ⊆ T. So (EI_d) holds for every d, and the conclusions of Theorem A hold for every d and every field F without a hypothesis.

The strategy of the task works. Its last step becomes simpler: the dual argument is not necessary, and the proof does not use the Ramsey property. The proof has three parts.

1. *Generators* (Section 2). A generator of a closed X is an element g such that X \ {g} is closed. A closed set that does not contain X misses a generator of X.
2. *Extraction* (Section 3). We replace every generator g by a new element g'. For a node g, g' lies on the edge directly above g. For a leaf g, g' is a leaf next to this edge. The alternating sum c of the 2^m results is extractable, where m is the number of generators.
3. *Spanning* (Section 4). For a balanced vector u with support S, we choose the elements g' for all X ∈ S together, as high as possible. Then g' depends only on the parent of g in X. All terms cancel except u, and u = Σ_X u(X) c(X). This is an identity of vectors, not only a statement modulo Cog^ex.

| # | statement | status | where |
|---|---|---|---|
| 1 | Isomorphisms of finite closed sets extend to G; finite sided trees are realised over closed sets | CITED ([14b-c] Lemma 3.1; [12b] (T0)), with a short proof of the second part | Facts 1.2 |
| 2 | A closed set defines only its own elements; its setwise stabiliser is its pointwise stabiliser | PROVED | Lemma 1.3 |
| 3 | (EI_d) gives (D1) at level d, and codes that move with G | PROVED | Lemma 1.4 |
| 4 | X \ {g} is closed iff g is a generator; every minimal element of X \ Y is a generator of X | PROVED | Lemma 2.1 |
| 5 | The alternating sum of a shift is intrinsically extractable, under (EI_d) | PROVED | Proposition 3.5 |
| 6 | Every u whose sums over the classes of "same X \ {g}" vanish is an explicit combination of alternating sums of shifts | PROVED | Proposition 4.2 |
| 7 | Theorem A | PROVED (uses [11c] Cor. 3.6, checked) | Theorem 5.1 |
| 8 | Imaginary orbits over a finite parameter set S | PROVED | Remark 5.3 |
| 9 | Every open subgroup of G is G_X for a finite closed X | PROVED | Theorem 6.1 |
| 10 | Theorem B: W = W^eq for the C-relation at every d and over every field | PROVED | Theorem 6.2 |
| 11 | Problem 5.2 of [11] for the sorts of the blow-ups C_d[Q], d ≥ 1 | PROVED, uses the claim of [11] Rem. 3.8 (read in [18a-c] §7) | Corollary 6.3 |
| 11a | W = W^eq = Ŵ^cl for the tree T as a structure, at every d and over every field | PROVED | Remark 6.4 |
| 12 | The results of [12b] Section 5 at d = 2 are special cases | PROVED | Section 7 |
| 13 | Two examples at d = 3, by hand | PROVED | Section 8 |
| 14 | Random finite tests of rows 5 and 6 | COMPUTED | Section 11 |

---

## 1. Setting

### 1.1 The tree T

We use the facts (F1) to (F6) of [11b] Section 4.2 and (T0) to (T2) of [12b] Facts 5.1. T is the set of leaves and nodes. For y, z ∈ T we write y ≺ z if z is a proper ancestor of y, and we say that z is *above* y. The symbol < is only used for the linear order. Every node z has two sides, left and right. Every y ≺ z lies on exactly one side of z. For a side s, let s̄ be the other side. Two incomparable elements y, z have a meet; y and z lie on different sides of it. G preserves ≺, the sides, and the property "is a leaf".

For X ⊆ T, a node z and a side s, let X(z, s) be the set of the y ∈ X on side s of z. The side s of z is *occupied* in X if X(z, s) ≠ ∅. We add a symbol ∞ above every element of T. It has one side ∗, and X(∞, ∗) = X.

Let cl(X) = X ∪ {meet(a, b) : a, b ∈ X incomparable}. This set is closed: if meet(a, b) and c are incomparable, their meet is meet(a, c). The elements of X define every element of cl(X), so G_{cl(X)} = G_X.

A finite set with a relation ≺, sides, and a division into leaves and nodes is a *sided tree* if it satisfies the following. The strict upper bounds of every element form a chain. Leaves have nothing below them. Every element below a node z lies on exactly one side of z, and elements below one side stay on this side. If the set is not empty, it has a greatest element. If a side of a node is occupied, the elements on this side have a greatest element. Every finite closed X ⊆ T is a sided tree, since a meet of two elements on one side of z lies on this side. For g ∈ X, the *X-parent* of g is the least element of X above g. If there is none, the X-parent of g is ∞. If a is the X-parent of g and g lies on side t of a, then g is the greatest element of X(a, t). So each pair (a, t) belongs to at most one g.

The *edge directly above g in X* is the set of all nodes w with g ≺ w ≺ a, where a is the X-parent of g.

**Facts 1.2.**
- **(H)** Let φ : X → X* be a bijection of finite closed sets that preserves ≺, the sides and the leaves (in both directions). Then φ extends to an element of G.
- **(E)** Let D ⊆ T be finite and closed, and let D̂ be a sided tree that contains D, such that D has the induced relations. Then D̂ is realised over D: some injection D̂ → T fixes D, has a closed image, and preserves ≺, the sides and the leaves.

*Proof.* (H) is [14b-c] Lemma 3.1 (its Steps 3 to 5). (E) A sided tree has meets: the least common upper bound of two incomparable elements has them on different sides. We add one leaf on every empty side of every node of D̂. The result D̂⁺ is a finite tree in which every node has two occupied sides. Let Λ consist of the leaves of D and, for every side of a node of D that is empty in D, one leaf of D̂⁺ on this side. The proof of [14b-c] Lemma 3.1, Step 4, uses only two facts: the upper bounds of an element form a chain, and two elements on different sides of a node meet in this node. So it applies to D̂⁺, and the tree of Λ in D̂⁺ has exactly the nodes of D. Choose leaves of T on the empty sides of the nodes of D in the same way. By (T0), D̂⁺ is realised over these leaves and the leaves of D. Every node of D is the meet of two elements of Λ, so the realisation fixes D. ∎

A finite sided tree has no automorphism except the identity: the greatest element is fixed, and then the greatest element on each side of it, and so on. So two closed sets in one G-orbit have a unique isomorphism.

**Lemma 1.3.**
1. Let E be finite and closed, and t ∈ T \ E. Then some π ∈ G_E moves t.
2. For finite closed X and Y: G_Y ⊆ G_X if and only if X ⊆ Y. So G_X determines X.
3. If g ∈ G and g(X) = X, then g ∈ G_X.

*Proof.* (1) Let D = cl(E ∪ {t}). The elements of D \ (E ∪ {t}) are meets of t with elements of E, so they are above t. Hence the elements of D below t lie in E. If t is a node, at most one side of t is occupied in D, since t ∉ E and E is closed. By (E) there is a node t* on the edge directly above t in D, with t on this side of t* (on any side if there is none). If t is a leaf, there is a leaf t* that meets t on this edge. The map that fixes D \ {t} and sends t to t* is an isomorphism of closed sets. By (H), it extends to some π ∈ G. This π fixes E and moves t. (2) If X ⊆ Y, then G_Y ⊆ G_X. If t ∈ X \ Y, then (1) gives π ∈ G_Y \ G_X. (3) g restricts to an automorphism of the sided tree X, so it is the identity on X. ∎

### 1.2 The hypothesis

𝔖_d is the set of relevant imaginaries at level d ([11c] Def. 1.2). (EI_d) is the statement of Section 0. By Lemma 1.3 (2), the closed set X with G_e = G_X is unique. We call it the *code* X_e of e.

**Lemma 1.4.** Assume (EI_d).
1. X_{g(e)} = g(X_e) for g ∈ G and e ∈ 𝔖_d. Moreover y defines e if and only if X_e ⊆ X_y.
2. (D1) holds at level d: if y and e lie in one G-orbit of 𝔖_d and y defines e, then y = e.
3. Let I ⊆ 𝔖_d be a G-orbit. The map e ↦ X_e is a bijective G-map from I onto a G-orbit of closed sets. I has at least two elements if and only if X_e ≠ ∅.

*Proof.* (1) G_{g(e)} = g G_e g^(-1) = G_{g(X_e)}. The second claim is Lemma 1.3 (2). (2) Let y = g(e). By (1), X_e ⊆ g(X_e). The two sets have the same size, so g(X_e) = X_e. By Lemma 1.3 (3), g ∈ G_{X_e} = G_e, and y = e. (3) The map is a G-map by (1). If X_{g(e)} = X_e, then g(e) = e as in (2). I has one element if and only if G_e = G, and G_X = G if and only if X = ∅ by Lemma 1.3 (1). ∎

A bijective G-map carries BLin^eq and Cog^ex along ([11c] proof of Thm. 4.4). So we may replace I by an orbit of closed sets.

---

## 2. Generators

Let X be a non-empty finite closed set. An element g ∈ X is a *generator* of X if g is a leaf, or g is a node with at most one side occupied in X. Γ(X) is the set of the generators. A generator is a *leaf*, a *one-sided node* or an *empty node* (no side occupied).

**Lemma 2.1.** Let X and Y be finite closed sets.
1. For g ∈ X, the set X \ {g} is closed if and only if g ∈ Γ(X).
2. Suppose X ⊄ Y, and let g be a ≺-minimal element of X \ Y. Then g ∈ Γ(X). If g is a one-sided node with occupied side s, then Y(g, s̄) = ∅.
3. Every closed proper subset of X is contained in X \ {g} for some g ∈ Γ(X).

*Proof.* (1) X \ {g} is not closed if and only if g = meet(b, b') for some b, b' ∈ X. This holds if and only if g is a node with both sides occupied in X. (2) Let g be a node, and suppose that b ∈ X(g, s). By minimality, b ∈ Y. If Y also contains some b' on side s̄, then g = meet(b, b') ∈ Y, and this is false. So Y(g, s̄) = ∅. In particular X(g, s̄) = ∅, since the elements of X below g lie in Y. Hence at most one side of g is occupied in X. (3) Apply (2) to the closed subset as Y. ∎

Let I be a G-orbit of non-empty finite closed sets. For X ∈ I and X_0 ∈ I, let θ : X_0 → X be the unique isomorphism. Fix X_0. A *position* is an element p of X_0, and p(X) = θ(p) is the element of X at position p. Then p(g(X)) = g(p(X)) for g ∈ G. The set Γ = Γ(X_0) of the generator positions gives Γ(X) for every X ∈ I. For p ∈ Γ, let a_p(X) be the X-parent of p(X). It is ∞ for all X ∈ I, or it is q(X) for one position q that does not depend on X. Let t_p be the side of a_p(X) on which p(X) lies. It also does not depend on X.

**Definition 2.2.** For p ∈ Γ, two elements X, X' of I are *p-equivalent* if X \ {p(X)} = X' \ {p(X')}. B(I) is the set of all u ∈ Lin_F I such that the sum of u over every p-class is 0, for every p ∈ Γ.

**Lemma 2.3.** BLin^eq_F(I) ⊆ B(I).

*Proof.* The relation of p-equivalence is G-invariant. The set X \ {p(X)} is closed and does not contain p(X). By Lemma 1.3 (1), some π ∈ G fixes X \ {p(X)} and moves p(X). So p-equivalence is not equality. By definition, the class sums of every u ∈ BLin^eq_F(I) vanish for it. ∎

Theorem 5.1 shows equality. Lemma 2.1 (3) gives the reason: for a closed X' ⊊ X, a class of the relation "same X'" is a union of p-classes for some p ∈ Γ.

---

## 3. Extraction

### 3.1 Shifts

Let I be a G-orbit of non-empty closed sets. Fix a map σ : Γ → {left, right}. If p is a one-sided node with occupied side s, we require σ(p) = s. For leaves and empty nodes the choice is free. For g = p(X) we also write σ(g) for σ(p).

**Definition 3.1.** Let X ∈ I. A *shift* of X is a family (g')_{g ∈ Γ(X)} of elements of T with the following properties.
- If g is a node, then g' is a node on the edge directly above g in X, and g lies on side σ(g) of g'.
- If g is a leaf, then g' is a leaf, meet(g, g') lies on the edge directly above g in X, and g lies on side σ(g) of meet(g, g').

For U ⊆ Γ(X), let X_U = (X \ U) ∪ {g' : g ∈ U}. The *cog* of the shift is c = Σ_{U ⊆ Γ(X)} (−1)^{|U|} X_U.

**Lemma 3.2.**
1. The set X_U is closed and lies in I. The unique isomorphism X → X_U sends g ∈ U to g' and fixes X \ U.
2. If (g') and (g'') are shifts of X, some π ∈ G_X maps g' to g'' for every g. If (g') is a shift of X and π ∈ G, then (π(g')) is a shift of π(X).

*Proof.* (1) For y ∈ X let y_U be y or y', as described. Let z ∈ X be the X-parent of y, and let y lie on side t of z. Then y_U lies on side t of z, since y' or the node meet(y, y') is on the edge between y and z. If z_U ≠ z, then z is a one-sided node with occupied side t, and σ(z) = t. So z lies on side t of z_U. In both cases y_U lies on side t of z_U. By transitivity, y ↦ y_U preserves "y lies on side t of z" for all y, z ∈ X. Let y, z ∈ X be incomparable with m = meet(y, z) ∈ X. Then y_U and z_U lie on different sides of m_U, so m_U is their meet. Hence X_U is closed and y ↦ y_U is an isomorphism. By (H), X_U ∈ I. (2) The new nodes g', and meet(g, g') for a leaf g, lie on different edges of X. So X, these nodes and the new leaves form a closed set, and its relations are determined by X and σ. By (H), the map that fixes X and sends every g' to g'' extends to G. The second claim holds since σ is defined on positions. ∎

### 3.2 A cube of copies

Let X ∈ I, and let D be a finite closed set with X ⊆ D. We define finitely many *moves*. Each move μ has a *moved set* mov(μ) ⊆ D.
- For a leaf g ∈ Γ(X) there is one move μ_g, with mov(μ_g) = {g}.
- For a one-sided node g with occupied side s = σ(g) there is one move μ_g, with mov(μ_g) = {g} ∪ D(g, s̄).
- For an empty node g with σ = σ(g) there are two moves λ_g and ρ_g, with mov(λ_g) = {g} ∪ D(g, σ) and mov(ρ_g) = {g} ∪ D(g, σ̄).

Let M be the set of all moves. We call the sets D(g, s̄), D(g, σ), D(g, σ̄) above the *hanging branches*. They contain no element of X.

**Lemma 3.3.**
1. If g ≠ h are generators of X, a moved set of g and a moved set of h are disjoint.
2. Let Y ⊆ D be closed with X ⊄ Y. Then mov(μ) ∩ Y = ∅ for some μ ∈ M.

*Proof.* (1) h ∈ X is not in a hanging branch at g, and g is not in a hanging branch at h. If g and h are incomparable, their hanging branches are disjoint. Let h ≺ g. Then the side of g that contains h is occupied in X. So a hanging branch at g lies on the other side of g, and a hanging branch at h lies on the same side as h. (2) Let g be a ≺-minimal element of X \ Y. By Lemma 2.1 (2), g is a generator of X. If g is a leaf, take μ_g. If g is a one-sided node, Lemma 2.1 (2) gives Y(g, s̄) = ∅ for the empty side s̄; take μ_g. Let g be an empty node. Since g ∉ Y and Y is closed, Y does not have elements on both sides of g. So Y misses mov(λ_g) or mov(ρ_g). ∎

*The new elements.* We add new elements to D, for every g ∈ Γ(X), on the edge directly above g in D.
- For a leaf g: a node k_g with g on side σ(g), and a leaf g' on the other side of k_g.
- For a one-sided node g with s = σ(g): a node g' with g on side s, and a copy of D(g, s̄) on side s̄ of g'.
- For an empty node g with σ = σ(g): two nodes q_g ≺ r_g. The node g lies on side σ of q_g, and q_g lies on side σ̄ of r_g. We put a copy of D(g, σ) on side σ of r_g, and a copy of D(g, σ̄) on side σ̄ of q_g.

Different g have different edges, so this gives a sided tree. By (E), it is realised over D.

*The copies D_V.* Let V ⊆ M. For y ∈ D we define y_V ∈ T.
- If y lies in no moved set, y_V = y.
- If g is a leaf or a one-sided node, then g_V = g' if μ_g ∈ V, and g_V = g otherwise.
- If g is an empty node, then g_V = g if λ_g, ρ_g ∉ V; g_V = q_g if ρ_g ∈ V and λ_g ∉ V; and g_V = r_g if λ_g ∈ V.
- If y lies in a hanging branch, let μ be the move with y ∈ mov(μ). Then y_V is the copy of y if μ ∈ V, and y_V = y otherwise.

By Lemma 3.3 (1), y_V is well defined, and it depends only on the moves μ ∈ V with y ∈ mov(μ). Let D_V = {y_V : y ∈ D}.

**Lemma 3.4.** For every V ⊆ M, the set D_V is closed, and y ↦ y_V is an isomorphism of sided trees from D to D_V. So some g_V ∈ G satisfies g_V(y) = y_V for every y ∈ D.

*Proof. We check pairs of a point and its parent.* Let z be the D-parent of y, and let y lie on side t of z. We show that y_V lies on side t of z_V.

*Case 1: y is in a hanging branch H at a generator g.* If z ∈ H, then y and z have the same move, and the copy of H preserves the relations. Otherwise z = g, and y is the greatest element of H. If g is a one-sided node, then y_V and g_V are y and g, or the copy of y and g'. The copy lies on side t = s̄ of g'. Let g be an empty node. If t = σ, then λ_g moves y. If λ_g ∈ V, then y_V is the copy on side σ of r_g = g_V. If λ_g ∉ V, then y_V = y, and g_V is g or q_g; y lies on side σ of both. If t = σ̄, then ρ_g moves y. If ρ_g ∈ V, then y_V is the copy on side σ̄ of q_g, and g_V is q_g or r_g; since q_g lies on side σ̄ of r_g, the copy lies on side σ̄ of both. If ρ_g ∉ V, then y_V = y, and g_V is g or r_g; y lies on side σ̄ of both, since g lies on side σ̄ of r_g.

*Case 2: y is not in a hanging branch.* Then y_V = y, or y is a generator and y_V or meet(y, y_V) lies on the edge directly above y in D. In all cases y_V lies on side t of z. The element z is not in a hanging branch, since hanging branches contain every element of D below their elements. If z_V = z, we are done. Let z_V ≠ z. Then z is a generator and a node. It is not an empty node, since then every element of D below z is in a hanging branch. So z is a one-sided node, t is its occupied side, and z lies on side σ(z) = t of z_V = z'. Hence y_V lies on side t of z_V.

By transitivity, y ↦ y_V preserves "y lies on side t of z" for all y, z ∈ D. As in the proof of Lemma 3.2 (1), it maps meets to meets, so D_V is closed and the map is an isomorphism. (H) gives g_V. ∎

### 3.3 The cogs are extractable

**Proposition 3.5.** Let I be a G-orbit of non-empty finite closed sets, X ∈ I, and let c be the cog of a shift of X.
1. For every finite set 𝒴 of finite closed sets, there are P ∈ F[G] and h ∈ G_X with h(P(X)) = c and P(Y) = 0 for every Y ∈ 𝒴 with X ⊄ Y.
2. Assume (EI_d), and let I be the orbit of the codes of a relevant orbit at level d. Then c is intrinsically extractable at X. (We identify an element e of the relevant orbit with its code X_e.)

*Proof.* (1) Let D be the closure of the union of X and the sets Y ∈ 𝒴. Take g_V as in Lemma 3.4 for V ⊆ M, and P = Σ_{V ⊆ M} (−1)^{|V|} g_V.

*P kills Y.* Let X ⊄ Y. Take μ as in Lemma 3.3 (2). For y ∈ Y, y_V does not depend on whether μ ∈ V. So g_V(Y) = g_{V ∪ {μ}}(Y) for every V that does not contain μ. The terms of P(Y) cancel in pairs.

*P(X).* We have g_V(X) = {x_V : x ∈ X}. Let g be an empty node with λ_g ∈ V. Then g_V = r_g, whether ρ_g ∈ V or not, and ρ_g moves no other element of X. So the terms with λ_g ∈ V cancel in pairs. Hence only the sets V without a move λ_g remain. They correspond to the sets U ⊆ Γ(X), where U is the set of the generators with a move in V, and |V| = |U|. For an empty node g put g' = q_g. The family (g') is a shift of X: the edge directly above g in D is contained in the edge directly above g in X, and g has the required side. So P(X) = Σ_U (−1)^{|U|} X_U is the cog of this shift. By Lemma 3.2 (2), some h ∈ G_X maps it to c.

(2) Let 𝒴' ⊆ 𝔖_d be finite. Apply (1) to the codes X_y, y ∈ 𝒴'. If y does not define X, then X ⊄ X_y by Lemma 1.4 (1), and P(X_y) = 0. By Lemma 1.4 (3), y ↦ X_y is an injective G-map on the orbit of y, so P(y) = 0. ∎

The proof of (1) does not use (EI_d). The coefficients are 1 and −1, so the characteristic of F has no influence.

---

## 4. Spanning

**Lemma 4.1 (common shifts).** Let S ⊆ I be a finite set, and let Y be a finite closed set that contains every X ∈ S. There are shifts (g'_X)_{g ∈ Γ(X)}, one for each X ∈ S, with the following property. For p ∈ Γ and X_1, X_2 ∈ S with a_p(X_1) = a_p(X_2), the elements p(X_1)' and p(X_2)' are equal.

*Proof. We put g' above every element of Y on the given side of the parent.* Consider a pair (a, t), where a ∈ Y ∪ {∞} and t is a side of a, with Y(a, t) ≠ ∅. Let r(a, t) be the greatest element of Y(a, t). For each side s, use (E) to choose a node q_s(a, t) and a leaf ℓ_s(a, t). The node q_s(a, t) satisfies r(a, t) ≺ q_s(a, t) ≺ a, and r(a, t) lies on side s of it. The leaf ℓ_s(a, t) satisfies r(a, t) ≺ k ≺ a for k = meet(r(a, t), ℓ_s(a, t)), and r(a, t) lies on side s of k.

Let X ∈ S, p ∈ Γ, g = p(X), a = a_p(X), t = t_p and s = σ(p). Then g ∈ Y(a, t), so g = r(a, t) or g ≺ r(a, t). Put g' = q_s(a, t) if g is a node, and g' = ℓ_s(a, t) if g is a leaf. Since a is the X-parent of g, the node q_s(a, t), or the node k, lies on the edge directly above g in X. The element g lies on the same side of it as r(a, t), that is, on side s. So (g') is a shift of X. The element p(X)' depends only on p and a_p(X). ∎

**Proposition 4.2 (spanning).** Let u ∈ B(I) with support S. Take shifts as in Lemma 4.1, and let c(X) be the cog of the shift of X ∈ S. Then

  u = Σ_{X ∈ S} u(X) c(X).   (4.1)

*Proof. For every U ≠ ∅, the set X_U does not contain a minimal element of U, and it does not depend on it.* For U ⊆ Γ and X ∈ S, write X_U for the set of Definition 3.1 with the generators at the positions of U. Then

  Σ_X u(X) c(X) − u = Σ_{∅ ≠ U ⊆ Γ} (−1)^{|U|} Σ_{X ∈ S} u(X) X_U.

Fix U ≠ ∅, and let j be a ≺-minimal element of U ⊆ X_0. *Claim: if X_1, X_2 ∈ S are j-equivalent, then (X_1)_U = (X_2)_U.* Let Z = X_1 \ {j(X_1)} = X_2 \ {j(X_2)}. The unique isomorphisms X_0 → X_i restrict to isomorphisms X_0 \ {j} → Z of closed sets. There is only one such isomorphism. So q(X_1) = q(X_2) for every position q ≠ j. In particular X_1 and X_2 have the same elements at the positions outside U. Let p ∈ U. The X_0-parent of p is not j: otherwise p ≺ j, and j is not minimal in U. So a_p(X_1) = a_p(X_2). By Lemma 4.1, p(X_1)' = p(X_2)'. This includes p = j. The claim follows.

Hence X ↦ X_U is constant on the intersection of S with every j-class. The sum of u over every j-class is 0. So Σ_{X ∈ S} u(X) X_U = 0. ∎

**Remark 4.3 (the dual form).** The dual argument of the task is also correct. Let f : I → F be G_Y-invariant and zero on the cogs, with Y as in Lemma 4.1. Then (4.1) gives f(u) = 0. In the dual form one chooses the shift of each X alone, and one uses that f(X_U) depends only on the type of X_U over Y. The direct form replaces "the same type over Y" by "the same set". So it does not need the separation property of [Ev], and it does not need the Ramsey property.

---

## 5. The theorem

**Theorem 5.1 (Theorem A).** Let d ≥ 0, let F be a field, and assume (EI_d).
1. BLin^eq_F(I) = Cog^ex_F(I) for every relevant imaginary orbit I at level d with at least two elements. This space is the span of the cogs of the shifts of the codes of the elements of I.
2. W = W^eq for every equivariant subspace W ⊆ Lin_F binom(A, d).

*Proof.* (1) By Lemma 1.4 (3), we may assume that I is a G-orbit of non-empty finite closed sets. Let C(I) be the span of the cogs of all shifts of all X ∈ I, for the fixed map σ of Section 3.1. The proof shows that C(I) does not depend on σ. Then

  C(I) ⊆ Cog^ex_F(I) ⊆ BLin^eq_F(I) ⊆ B(I) ⊆ C(I).

The four inclusions are Proposition 3.5 (2), [11c] Lemma 3.2 (2), Lemma 2.3 and Proposition 4.2. (2) We use [11c] Corollary 3.6 (checked, [11] Theorem 3.2 (1)). It has two hypotheses. The first is (D1) for the relevant imaginary orbits; this is Lemma 1.4 (2). The second is (1). ∎

[11c] Corollary 3.6 assumes [11c] Setting 1.1 only: A is homogeneous with finitely many relations, one of them a linear order. It does not assume the Ramsey property ([11c] Rem. 3.8). We use Corollary 3.6 and not Theorem B of [11c], because (1) also covers the real orbits.

**Remark 5.2 (real orbits).** Let Q be the orbit of a tuple a of m ≥ 1 leaves. The code of a is cl(a). Its nodes have two occupied sides, so its generators are the m leaves. A shift gives a tuple b, where b_j lies in the cone of a_j over the other entries. The cog of the shift is Σ_K (−1)^{|K|} (a|b)_K. This agrees with [11b] Corollary 4.8 for S = ∅. The present proof does not use the pivot property or the Ramsey property.

**Remark 5.3 (parameters).** [11c] does not need parameters. The proof also works over a finite set S_0 of leaves. Let Z = cl(S_0). Consider an orbit I of G_{S_0} = G_Z on finite closed sets X ⊇ Z with X ≠ Z. Use only the generators in Γ(X) \ Z, and define B(I), shifts and cogs with these. Then B(I) is the span of these cogs. *Proof.* The elements of Z never move. In Proposition 4.2, the position j is outside Z, and nothing else changes. In Section 3, the hanging branches contain no element of X, so they contain no element of Z. Hence g_V ∈ G_Z. In Lemma 3.3 (2), if Z ⊆ Y, a minimal element of X \ Y is a generator outside Z. ∎ So the P of Proposition 3.5 (1) lies in F[G_Z] and kills every closed Y ⊇ Z with X ⊄ Y.

Three points complete the remark ([18a-c] §5.3). (a) *The cogs lie in B(I).* Let p ∈ Γ \ Z and p ∉ U. The sets X_U and X_{U ∪ {p}} are p-equivalent, and they have opposite signs. So every p-class sum of a cog is 0. (b) *B(I) is BLin^eq over G_Z.* By Lemma 1.3 (1), p-equivalence is not equality under G_Z. Conversely, let ≈ be a G_Z-invariant relation on I other than equality. By Theorem 6.1, the stabiliser of the class of X in G_Z is G_{X'} for a closed X', and Z ⊆ X' ⊊ X. A ≺-minimal element g of X \ X' is a generator outside Z, and X' ⊆ X \ {g}. So every class of ≈ is a union of p-classes for the position p of g. (c) *The orbits.* By Theorem 6.1, every open subgroup of G_Z is G_X for a closed X ⊇ Z. So every imaginary orbit over S_0 is isomorphic to an orbit I as above.

---

## 6. A short proof of (EI)

[18b] treats (EI) in detail. Its Theorem 5.2 is the same statement as Theorem 6.1 below, with a proof by maximal subgroups. [18b] has no check file. This section gives a separate proof, so that Theorem B does not depend on [18b].

**Theorem 6.1.** Let K be an open subgroup of G. Then K = G_X for a unique finite closed X ⊆ T.

*Proof. We take a smallest closed X with G_X ⊆ K, and we show that K fixes X.* K contains G_D for a finite set D of leaves, and G_D = G_{cl(D)}. So there is a finite closed X with G_X ⊆ K. Choose one with |X| minimal. We show that k(X) = X for every k ∈ K. Then K ⊆ G_X by Lemma 1.3 (3), and K = G_X. Uniqueness is Lemma 1.3 (2).

Suppose that k ∈ K and X_1 = k(X) ≠ X. Then G_{X_1} = k G_X k^(-1) ⊆ K. Since |X_1| = |X|, X ⊄ X_1. Let g be a ≺-minimal element of X \ X_1. By Lemma 2.1 (2), g ∈ Γ(X). So Z = X \ {g} is closed.

*Step 1: some π ∈ K ∩ G_Z moves g.* We show g ∉ cl(X_1 ∪ Z). Suppose that g ∈ cl(X_1 ∪ Z). Since g ∉ X_1 ∪ Z, g = meet(b, b') with b, b' ∈ X_1 ∪ Z. By minimality of g, every element of Z below g lies in X_1. So b, b' ∈ X_1, and g ∈ X_1 since X_1 is closed. This is false. By Lemma 1.3 (1), some π ∈ G_{X_1 ∪ Z} moves g. It lies in G_{X_1} ⊆ K and in G_Z.

*Step 2: G_Z acts primitively on Ω = G_Z·g.* Let ≡ be a G_Z-invariant equivalence relation on Ω other than equality. Let a be the X-parent of g, and let g lie on side t of a. The other elements of X on side t of a are below g.
- *g is a leaf.* By (H), Ω is the set of all leaves on side t of a, and the pairs u < u' in Ω form one G_Z-orbit. So ≡ is Ω × Ω.
- *g is a one-sided node with occupied side s.* Let b be the greatest element of X(g, s). By (H), Ω is the set of all nodes w with b ≺ w ≺ a and b on side s of w. It is a chain, and the pairs w ≺ w' in Ω form one G_Z-orbit. So ≡ is Ω × Ω.
- *g is an empty node.* By (H), Ω is the set of all nodes on side t of a. The proof of [12b] Lemma 5.2 (1) applies inside this side of a. In detail: by (H), the pairs (w, w') of distinct elements of Ω form three G_Z-orbits up to exchange. In the first, w is on the left side of w'. In the second, w is on the right side of w'. In the third, w and w' are incomparable, with w on the left. The relation ≡ contains at least one of these orbits. *≡ contains the first orbit:* by (E), for each of the three orbits there are b, c, e ∈ Ω such that b is on the left side of c, and (b, e) and (c, e) lie in this orbit. So b ≡ e ≡ c. By symmetry of left and right, ≡ contains the second orbit. For the third orbit, w and w' are equivalent to meet(w, w') ∈ Ω. So ≡ is Ω × Ω.

*Step 3: the contradiction.* The stabiliser of g in G_Z is G_X. The group K ∩ G_Z contains G_X, so its orbit of g is a class of a G_Z-invariant equivalence relation on Ω. By Step 1 this class has more than one element. By Step 2 it is Ω. So K ∩ G_Z = G_Z, and G_Z ⊆ K. Since Z is closed and |Z| < |X|, this contradicts the choice of X. ∎

**Theorem 6.2 (Theorem B).** (EI_d) holds for every d. Hence, for every d ≥ 0 and every field F, BLin^eq_F(I) = Cog^ex_F(I) for every relevant imaginary orbit I at level d with at least two elements, and W = W^eq for every equivariant subspace W ⊆ Lin_F binom(A, d).

*Proof.* For e ∈ 𝔖_d, the group G_e contains the stabiliser of a d-tuple of leaves, so it is open. Theorem 6.1 gives (EI_d). Apply Theorem 5.1. ∎

Every orbit of finite closed sets is relevant at some level d, and Cog^ex_F(I) does not depend on this d: by Theorem 5.1 (1) it is C(I).

**Corollary 6.3.** Let d ≥ 1, and let C_d[Q] be the blow-up of A at level d ([11a] Prop. 5.2). Then BLin^eq_F(X) = Cog^ex_F(X) for every sort X of C_d[Q] with at least two elements. This uses the claim of [11] Remark 3.8.

*Proof.* The proof of [12b] Corollary 5.8 applies, with Theorem 6.2 in place of [12b] Propositions 5.5 and 5.6 and with d in place of 2. For the orbits of points of C_d[Q], that proof uses [11c] Proposition 4.1. Its hypothesis (ADpt) holds for C_d[Q] at level 1 without the Ramsey property ([18a-c] §7). ∎ The check [18a-c] §7 also reads the proof of [11] Remark 3.8 and finds it correct.

**Remark 6.4 (the tree T as a structure; [18a-c] R3).** T is homogeneous in a finite language with a linear order, and Aut(T) = G ([14b-c] Lemma 3.1). By Theorem 6.1, the relevant imaginary orbits of T at every level are orbits of finite closed sets. The proof of Theorem 5.1 does not change. So W = W^eq for every d, every F and every equivariant W ⊆ Lin_F binom(T, d). T has EI by Theorem 6.1, so also W = Ŵ^cl (`14-acl.md` row 20).

---

## 7. The case d = 2

At level 2 the codes are the non-empty closed subsets of {x, y, n}, where x < y are leaves and n = meet(x, y). Theorem 5.1 gives the results of [12b] Section 5.

| orbit in [12b] | code X | generators | cog of a shift | in [12b] |
|---|---|---|---|---|
| L | {x} | leaf x | x − x' | real orbit |
| N | {n} | empty node n | n − q, where n is on side σ(n) of q | Prop. 5.5 (σ = left) |
| F_L | {u, m}, u ∈ L_m | leaf u; one-sided node m | (u, m) − (u', m) − (u, m') + (u', m') | Prop. 5.6 |
| F_R | {u, m}, u ∈ R_m | the same | the mirror image | Prop. 5.6 |
| Q | {x, y, n} | leaves x, y | (x, y) − (x', y) − (x, y') + (x', y'), with x' ∈ L_n and y' ∈ R_n | real orbit |

For N, the two moves λ_n and ρ_n are the two moves π_1 and π_2 of [12b] Prop. 5.5, with r_n = n_1 and q_n = q_1. The condition n ≺ q_n ≺ r_n is the condition n < q_1 < n_1 of [12b] Section 6.1.

---

## 8. Two examples at d = 3

### 8.1 A chain: two nodes and a leaf

Let X = {x, n, m}, where x is a leaf on the left side of n, and n is a node on the left side of m. X is the image of a triple x < y < z of leaves with tree ((x, y), z), where n = meet(x, y) and m = meet(x, z). So its orbit I is relevant at d = 3. We write (x, n, m) for X.

*Generators.* x is a leaf, and n and m are one-sided nodes with occupied side left. So all three elements are generators, and all eight subsets are closed. The map σ is forced to be left at n and m. We put σ(x) = left. The space B(I) is given by three conditions: the sums of u over all (·, n, m), over all (x, ·, m) and over all (x, n, ·) vanish.

*The cog.* Take x' on the left side of n with x on the left side of meet(x, x'). Take n' between n and m with n on the left side of n'. Take m' above m with m on the left side of m'. Then

  c = (x, n, m) − (x', n, m) − (x, n', m) − (x, n, m') + (x', n', m) + (x', n, m') + (x, n', m') − (x', n', m').

For example (x, n', m) is a chain of the right form, since x ≺ n ≺ n' ≺ m.

*Extraction.* Let D ⊇ X be finite and closed. There are three moves. μ_x moves the leaf x to x'. μ_n moves n to n' and the branch D(n, right) to the right side of n'. μ_m moves m to m' and the branch D(m, right) to the right side of m'. The eight copies D_V are isomorphic to D. Let Y ⊆ D be closed with X ⊄ Y.
- If x ∉ Y, then μ_x fixes Y.
- If x ∈ Y and n ∉ Y, then Y has no element on the right side of n, since its meet with x is n. So μ_n fixes Y.
- If x, n ∈ Y and m ∉ Y, then Y has no element on the right side of m. So μ_m fixes Y.

So P = Σ_V (−1)^{|V|} g_V kills Y, and P(X) = c for the chosen x', n', m'.

*Spanning.* Let u ∈ B(I) have support S, and let Y be the closure of ∪S. Choose one node m* above Y, with Y on its left side. For every m, choose one node n*(m) on the left side of m and above every other element of Y on this side, with these elements on its left side. For every n, let r be the greatest element of Y(n, left). Choose one leaf x*(n) on the left side of n such that meet(r, x*(n)) is a node above r with r on its left side. This leaf depends only on n. The shift of (x, n, m) is (x*(n), n*(m), m*). The seven sums for U ≠ ∅ vanish, for the following reasons.

| U | term | minimal j | condition on u |
|---|---|---|---|
| {x} | (x*(n), n, m) | x | sum over x for fixed n, m |
| {n} | (x, n*(m), m) | n | sum over n for fixed x, m |
| {m} | (x, n, m*) | m | sum over m for fixed x, n |
| {x, n} | (x*(n), n*(m), m) | x | sum over x for fixed n, m |
| {x, m} | (x*(n), n, m*) | x | sum over x for fixed n, m |
| {n, m} | (x, n*(m), m*) | n | sum over n for fixed x, m |
| {x, n, m} | (x*(n), n*(m), m*) | x | sum over x for fixed n, m |

So u = Σ u(x, n, m) c(x, n, m). The row {x, n} shows why j must be minimal. The term (x*(n), n*(m), m) depends on n through x*(n), so the sum over n does not cancel it.

### 8.2 A fork: an empty node and a leaf below a node

Let X = {n, m, x}, where n is a node on the left side of m, and x is a leaf on the right side of m. It is the image of a triple with tree ((a, b), x). Both sides of m are occupied, so m is not a generator. {n, x} is not closed, since its closure is X. The generators are the empty node n and the leaf x. So B(I) has two conditions: the sums over all (·, m, x) and over all (n, m, ·) vanish. The cog is

  c = (n, m, x) − (n', m, x) − (n, m, x') + (n', m, x').

There are three moves, λ_n, ρ_n and μ_x, and so eight copies. Let σ(n) = left. The images of n are

| moves at n | ∅ | {ρ_n} | {λ_n} | {λ_n, ρ_n} |
|---|---|---|---|---|
| n_V | n | q_n | r_n | r_n |
| sign | + | − | − | + |

So the sum at n is n − q_n, and P(X) = c with n' = q_n. Let Y be closed with X ⊄ Y. If x ∉ Y, then μ_x fixes Y. If n ∉ Y, then Y misses one side of n, and λ_n or ρ_n fixes Y. If n, x ∈ Y, then m ∈ Y. So P kills Y. In the spanning step, n*(m) and x*(m) depend only on m. The sets {n}, {x} and {n, x} have the minimal elements n, x and n (or x), and the three sums vanish.

---

## 9. Does it prove too much?

### 9.1 Where the hypotheses are used

- *The Ramsey property.* The proof does not use it. The sketch used it through [Ev] Corollary 1.5. Two other uses in earlier reports are (AD) and (D1). Here (D1) follows from (EI_d) and Lemma 1.3. In place of the Ramsey property, Lemma 4.1 uses a special property of T: for a node a, a side t and a finite Y, one new element q_s(a, t) has the same relation to every element of Y(a, t). So one choice serves all X ∈ S.
- *The linear order.* It is convex, so G preserves the two sides of every node. This is used in (H), in the rigidity of closed sets (Lemma 1.3 (3)), in the positions p(X), in the shifts, and in Theorem 6.1. Without a convex order, an automorphism can exchange the two cones of a node n. Then the cone L_n is an imaginary whose stabiliser has index 2 in the stabiliser of n. So (AD) fails, and (EI) fails, since a closed set X ⊋ {n} has a stabiliser of infinite index in G_n, and G_X moves n if n ∉ X. The argument does not apply to the C-relation without an order.
- *Two branches.* The two moves λ_g, ρ_g at an empty node use that a node has exactly two sides. For three or more branches (row 62 of [12]) this step needs a new idea. I did not study it.

### 9.2 The cherry vector

By [11b] after Corollary 4.8, W ≠ Ŵ for some W at d = 2. The proof must not give BLin_F(Q) = Cog_F(Q) on the orbit Q of increasing pairs. Let x, x', y, y' be leaves with tree (x, ((x', y), y')), and n = meet(x, y) = meet(x, y'), k = meet(x', y), m = meet(x', y'). Let v = (x, y) − (x', y) − (x, y') + (x', y'). The sums of v over "same first entry" and "same second entry" vanish, so v ∈ BLin_F(Q). In codes, v = {x, y, n} − {x', y, k} − {x, y', n} + {x', y', m}. The class of "same X \ {first leaf}" with X \ {first leaf} = {y, n} contains only the first term. So the class sum is 1, and v ∉ B(Q). The proof of Proposition 4.2 stops at U = {first leaf}: the sum Σ v(X) X_U is

  {x*(n), y, n} − {x*(k), y, k} − {x*(n), y', n} + {x*(m), y', m} ≠ 0.

The reason is that p(X)' depends on the parent of p(X), and the parent is part of X \ {p(X)} but not of the second leaf. So the proof uses the node, as it must.

### 9.3 The structures of [12] Section 5

- *(Q, E, <) with 3 ≤ n < ω dense classes, d = 1.* The analogue of T is the set of points and classes. Lemma 1.3 (1) fails: all classes except one define the last one. If D contains all classes, there is no new class C' over D, so there are no shifts of {C} over D.
- *(Q, E, <) with infinitely many classes, d = 2.* (EI) fails at the unordered pair {C, D} of classes: its stabiliser exchanges C and D. This is where the proof stops. The operator P = 1 − π with π(C) = C' and π(D) = D kills every closed set that does not contain C, but P({C, D}) = {C, D} − {C', D} ≠ 0. This agrees with Cog^ex_F = 0 on the classes ([12d] Ex. 1.5 (2)). So (EI_d) cannot be omitted in Proposition 3.5 (2). Spanning holds here without difficulty: C_1 − C_2 = (C_1 − C') − (C_2 − C').
- *A_1* (`rmk:conj-false`). Here the elements are points on a circular order and a linear order. (EI_2) holds by least supports up to length 2 and the linear order, and the cogs are extractable since A_1 has no algebraicity ([11c] Prop. 4.1). The proof stops at Lemma 4.1. Let (a, b) be a pair with partners a', b' in a duo orbit. A switch over a set D that contains a and b moves a inside a gap of D \ {a}, and then b inside a gap of (D \ {b}) ∪ {a'}. So {b, b'} does not separate a from a' in the circular order. The proof of Proposition 4.2 needs a common choice: a' depends on b only, b' depends on a only, and one of a', b' is constant on the support. For the set S of the pairs (a_i, b_l), i, l ∈ {1, 2, 3}, with circular order a_1, b_1, a_2, b_2, a_3, b_3, no choice satisfies this condition ([18a-c] §9.4). This agrees with W ≠ W^eq for the W of `rmk:conj-false`. In a tree, the common partner exists.
- *The group K' of [11] Section 4.5.* The proof does not use a group K_v or orbit sums.
- *𝔹 of [12d].* The proof does not apply. 𝔹 is not a tree, and its closed sets have no parents.

### 9.4 Consistency with proved results

- d = 1: the only relevant orbit with at least two elements is L ([11] row 59). The theorem gives the vectors with sum 0.
- d = 2: Section 7 gives the lists and the cogs of [12b].
- Real orbits: Remark 5.2 agrees with [11b] Corollary 4.8.
- [14b] finds no instance with W ≠ Ŵ^cl for T as a structure at d = 1, 2. This agrees with Remark 6.4.
- [12c] Proposition 7.1: the C-relation has no unary coding set. There is no conflict. Theorem 6.1 gives (UC1) for T, but (UC2) fails at meets.

---

## 10. Changes to the sketch, and what remains

**Changes.**
1. *Step 1.* Correct. The proof only needs that p-equivalence is an invariant relation other than equality (Lemma 2.3). The converse follows from the theorem.
2. *Step 2.* The claim is correct. The product of factors (1 − π) is replaced by one cube of copies D_V (Lemma 3.4). All moves are defined together over one finite set D, so there is no order of moves to check. I did not check a sequential version.
3. *The check on one-sided nodes.* If Y misses a one-sided node n and has elements on the empty side of n, then μ_n does not fix Y. The repair is to choose g ≺-minimal in X \ Y (Lemma 2.1 (2)). Then this case does not occur.
4. *The fixed side.* At a one-sided node the side σ(g) is not free. It must be the occupied side. Otherwise X_U is not in the orbit of X.
5. *Step 3.* The dual argument is correct (Remark 4.3), but it is not necessary. The canonical choice of g' gives equal sets, not only equal types. So the identity (4.1) holds, and [Ev] and the Ramsey property are not needed.
6. *Step 4.* We use [11c] Corollary 3.6, not Theorem 4.4. The hypothesis on real orbits is a part of Theorem 5.1.
7. *(EI).* Only the first sentence of (EI) is a hypothesis of Theorem A. The statement on definable subsets is Lemma 1.3 (2). The statement on invariant equivalence relations is not used.

**Points that a check should examine first.** The proof of Lemma 3.4 (the four cases at an empty node), the claim in the proof of Proposition 4.2, and Step 1 of Theorem 6.1. Also [14b-c] Lemma 3.1, since every section uses (H).

**Open.**
- Nodes with three or more branches (row 62 of [12]).
- Problem 5.2 of [11] in general. The proof uses canonical elements above the finite set Y. I do not know a general form of this property.

---

## 11. Computations

Programs: `crel18a_check.py` and `crel18a_hist.py` in `experiments/local-coefficients/examples/` (Python, no packages). No proof uses them.

| run | what it checks | result |
|---|---|---|
| `crel18a_check.py 2 2500`, part 1 | Random closed D with at most 8 elements and random X ⊆ D. It builds the new elements of Section 3.2. It checks for every V that D_V is closed and isomorphic to D, that P(Y) = 0 for every closed Y ⊆ D with X ⊄ Y, and that P(X) is the cog of a shift. | COMPUTED: no failure in 2500 trials; 79 920 sets Y; up to 6 generators and 8 moves |
| `crel18a_check.py 2 2500`, part 2 | Random closed Y with at most 11 elements, a random type of X with at most 5 elements, and a random u ∈ B(I) supported on the copies of X in Y, over F_2, F_3, F_5. It checks the identity (4.1) and that every X_U has the type of X. | COMPUTED: no failure in 2500 trials; u ≠ 0 in 740 of them |
| `crel18a_check.py 2 2500`, control | The same with a random u, without the condition u ∈ B(I). | COMPUTED: (4.1) fails in 2245 of 2500 trials |
| `crel18a_hist.py 7 2500` | Part 2 with |X| ≤ 4 and 7 ≤ |Y| ≤ 12, with a count of the trials with u ≠ 0 by the size of X. | COMPUTED: no failure; 226, 188, 161, 41 trials with u ≠ 0 for \|X\| = 1, 2, 3, 4 |

These programs do not test Theorem 6.1. The program of the check does (`crel18a_referee.py`, [18a-c] §6.5).
