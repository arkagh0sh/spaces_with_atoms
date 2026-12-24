# 20. Trees whose nodes have two dense unnamed classes of branches

This report belongs to the work on `experiment.tex` ("the note"). It studies item 1 of "Open" in `proof/19-branching.md`. [11], [11a], [11c] are `proof/11-imaginaries.md`, `proof/11a-imaginaries-d1.md`, `proof/11c-imaginaries-reconstruction.md`. [19a] is `proof/19a-branching-main-step.md`, and [19a-c] is its check file. [20-c] is `proof/20-two-classes-check.md`, the check file of this report.

**Status marks.** PROVED: this report gives a complete proof. CITED: the statement is at the place given. COMPUTED: a program checked a finite statement. OPEN: not known.

**Status of this file.** Finished. [20-c] checks it: no error, no gap, seven nits. The repairs are in the text.

---

## 0. Result

Let A_∞ be the generic convexly ordered C-relation of [19a], case (∞). A_2cl is A_∞ with one more relation. At every node n, the branches of n are divided into two classes. Both classes are dense in the order of the branches. The relation says when two branches of n are in the same class. It does not name the classes. G = Aut(A_2cl).

> **Theorem A (Corollary 2.4, Theorem 5.4).** Let F be a field and d ≥ 0. The following are equivalent.
> 1. W = W^eq for every equivariant subspace W ⊆ Lin_F binom(A_2cl, d).
> 2. d ≤ 1, or char F ≠ 2.

So the answer depends on the characteristic. The counterexample in characteristic 2 comes from a general fact.

> **Proposition B (Proposition 2.2).** Let A satisfy [11c] Setting 1.1, and suppose that G = Aut(A) has no proper open subgroup of finite index. Let char F = p > 0, and let I be a relevant imaginary orbit at level d such that p divides |Aut_G(I)|. Then W ≠ W^eq for some equivariant W ⊆ Lin_F binom(A, d).

(D1) says in particular that every group Aut_G(I) is trivial. So Proposition B is a partial converse to the use of (D1). For d = 1 we get an answer to row 79 of [11].

> **Theorem C (Theorem 6.1, Example 6.2).** Let d = 1, and assume (D2) of [11a].
> 1. If char F does not divide |Aut_G(X)| for every sort X, then W = W^eq for every equivariant W ⊆ Lin_F A. So (D1) is not necessary if char F = 0.
> 2. For every prime p there is a homogeneous structure with (D2) and a W with W ≠ W^eq over every field of characteristic p. So (D1) cannot be dropped from [11a] Theorem 3.3.

| # | statement | status | where |
|---|---|---|---|
| 1 | A_2cl is homogeneous; extension of maps, with a free choice of the classes at the nodes without a branch | PROVED | Lemmas 1.1, 1.2 |
| 2 | Proposition B | PROVED | Proposition 2.2 |
| 3 | In characteristic 2, W ≠ W^eq for some W, at every d ≥ 2 | PROVED | Corollary 2.4 |
| 4 | Signed coefficients: W ⊆ W^eq ⊆ W^±, over every field | PROVED | Lemma 3.3 |
| 5 | Extraction of signed cogs if char F ≠ 2 | PROVED | Proposition 4.3 |
| 6 | Spanning by signed cogs | PROVED | Lemma 5.3 |
| 7 | If char F ≠ 2, then W = W^eq = W^± for every d | PROVED | Theorem 5.4 |
| 8 | Theorem C | PROVED | Section 6 |
| 9 | Finite tests of rows 3, 5, 7, 8 | COMPUTED | Section 7 |

No proof uses the Ramsey property. The age of A_2cl is not a Ramsey class, since (D1) fails.

**The idea for char F ≠ 2.** Let n be a node of X without a branch in X. The two classes at n are the elements of an orbit, and each of them defines the other. We split the span of the two classes C, C' into the span of C + C' and the span of C − C'. The first part is the span of the node n. The second part is a sign at n. A sign at n vanishes in every quotient that forgets n. So there is no balance condition for n, and the cog must not move n. The new step is to extract such a sign: two versions of the family (F3) of [19a] move n to the same new node with opposite signs, and their mean value fixes the sign (Section 4.2).

---

## 1. The structure

### 1.1 The model

Let χ : ℚ → {0, 1} be a map such that χ^(-1)(0) and χ^(-1)(1) are dense in ℚ. Let L be the set of the maps x : ℚ → ℚ with x(q) = 0 for all but finitely many q. δ(x, y), < and C are as in [19a] Section 1.1, case (∞). For x ≠ y with q = δ(x, y), let

  R(x, y) if χ(x(q)) = χ(y(q)).

A_2cl = (L; C, <, R). As in [19a] Section 1.2, T is the set of the leaves, the nodes and the branches. Let b = B(x, q) and b' = B(y, q) be branches of the node n = N(x, q). We write b ~ b' if χ(x(q)) = χ(y(q)). So for b ≠ b', b ~ b' if and only if R(x, y) for one (or every) x ∈ b and y ∈ b'. The relation ~ is an equivalence relation on the branches of n. It has two classes, and both are dense in the order of the branches. These are the *classes of n*. G acts on T and preserves ~.

A *tree with classes* is a tree as in [19a] Section 1.3, case (∞), with an equivalence relation with at most two classes on the children of every node.

**Lemma 1.1.** A_2cl is homogeneous. Its age is the class of the leaf structures of the finite full trees with classes. A_2cl satisfies [11c] Setting 1.1.

*Proof. We add the relation R to the proof of [19a] Lemma 1.1.* Use the notation of that proof. The map y'(q) ↦ φ(y')(q*), for y' ∈ M, is well defined and strictly increasing. Let y', y'' ∈ M have different values at q. Then δ(y', y'') = q and δ(φ(y'), φ(y'')) = q*. So φ preserves the statement "the two values have the same χ". The set M is not empty. Since χ has two values, there is exactly one i ∈ {0, 1} with the following property: for every y' ∈ M, χ(φ(y')(q*)) = i if and only if χ(y'(q)) = χ(x(q)). Choose the new value c at the position required there, with χ(c) = i. This is possible, since χ^(-1)(i) is dense. Then R(x, y') if and only if R(x*, φ(y')) for y' ∈ M. For y' ∈ Y \ M, y' has the same relation R to x as to y, and the same holds for the images. So the extension works. The proof of the statement on the age is the same: for an inner node v of a full tree with classes, choose the values c_{v,1} < c_{v,2} < … such that χ(c_{v,i}) = χ(c_{v,j}) if and only if the children i and j are in one class. The language is finite and < is a linear order. ∎

### 1.2 Closed sets and maps

Closed sets, the closure cl(S) and generators are those of [19a] Sections 1.3 and 2, case (∞). They use only ≺, meets and branches. Every closed set is a tree with classes. All statements of [19a] Sections 1.3 and 2 that concern only the tree stay true. These are (cl), Lemma 2.1, Lemma 2.2, Lemma 2.4 and the description of a closed set as a tree. A tree has no automorphism other than the identity.

A node n ∈ X is *bare in X* if X contains no branch of n. Let bare(X) be the set of these nodes. By the definition of the generators, n ∈ bare(X) if and only if {n} is a free node generator of X.

**Lemma 1.2.**
1. Let D ⊆ T be finite and closed, and let f : D → T satisfy (m1), (m2), (m3) of [19a] Lemma 1.4 and
   - (m4) for children c, c' of a node of D: c ~ c' if and only if f(c) ~ f(c').

   For every n ∈ bare(D), let f_n be a bijection from the set of the two classes of n to the set of the two classes of f(n). Then some g ∈ G extends f and induces f_n for every n ∈ bare(D).
2. (E) of [19a] Lemma 1.5 holds for trees with classes: if D̂ is a tree with classes that contains D and D has the relations of D̂, then some map θ : D̂ → T fixes D, has a closed image, and is an isomorphism of trees with classes onto its image.

*Proof.* (1) By [19a] Lemma 1.4, f is an isomorphism of trees from D to D* = f(D), and D* is closed. We extend D and D* to closed sets D⁺ and D*⁺. *Let n ∈ bare(D).* Let C, C' be the classes of n. Add branches c < c' of n with c ∈ C, c' ∈ C', and add branches c* < c'* of f(n) with c* ∈ f_n(C), c'* ∈ f_n(C'). *Let n ∈ D have exactly one branch b in D.* Add a branch of n after b in the class of b, and add a branch of f(n) after f(b) in the class of f(b). Then add a leaf inside every branch without a child, on both sides. The classes are dense, so all this is possible. Now f extends to an isomorphism f⁺ : D⁺ → D*⁺ of trees with classes. Every node of D⁺ has two branches in D⁺, and every branch of D⁺ contains a leaf of D⁺. The relations C, <, R on the leaves of D⁺ are determined by the tree with classes. By Lemma 1.1, the restriction of f⁺ to the leaves extends to some g ∈ G. As in [19a] Lemma 1.4, g extends f⁺. For n ∈ bare(D), g(c) = c* and g(c') = c'*, so g induces f_n. (2) The proof of [19a] Lemma 1.5 applies, with Lemma 1.1 for the embedding and (1) in place of (H). ∎

Part (1) for f = id_X gives:

- **(S)** *For a finite closed X and a set R ⊆ bare(X), some g ∈ G_X exchanges the two classes of n for n ∈ R and fixes the two classes of n for n ∈ bare(X) \ R.*

*Insertions* are as in [19a] Section 1.3. We can choose the classes of the new branches of a new node freely. A new branch of an old node can be in each of the two classes.

---

## 2. Characteristic 2

### 2.1 A general counterexample

**(FI)** is the following condition on G: every open subgroup of G of finite index is G.

**Lemma 2.1.** G = Aut(A_2cl) satisfies (FI).

*Proof. A normal open subgroup is transitive on the copies of a tuple, since two copies look the same from a third copy that is far away.* Let K be an open subgroup of finite index. It has finitely many conjugates, and their intersection N is a normal open subgroup. So G_t ⊆ N for some non-empty tuple t of leaves. Since N is normal, G_{t'} ⊆ N for every t' ∈ G·t. Let t', t'' ∈ G·t. By Lemma 1.2 (2) there is a node r above all entries of t' and t'' such that they all are in one branch β of r. Let β' ≠ β be another branch of r. The leaves inside β', with the induced relations, form a structure whose age is the age of A_2cl. So there is a tuple t* ∈ G·t with all entries inside β'. The map that fixes t* and sends t' to t'' is an isomorphism of finite substructures, since every entry of t* has the same relations to all leaves of β. By homogeneity it extends to some g ∈ G_{t*} ⊆ N. So N is transitive on G·t. Since G_t ⊆ N, we get N = G. ∎

For an imaginary orbit I, let Aut_G(I) be the group of the bijective G-maps from I to I. It is finite, and an element of it that fixes some e ∈ I is the identity ([11c] Convention 1.4).

**Proposition 2.2.** Let A satisfy [11c] Setting 1.1, and let G = Aut(A) satisfy (FI). Let F be a field of characteristic p > 0. Let I be a relevant imaginary orbit at level d such that p divides |Aut_G(I)|. Then there is an equivariant subspace W ⊆ Lin_F binom(A, d) with W ≠ W^eq.

*Proof. The norm of e is 0 in every quotient that forgets the action of an element of order p, and the number of the norms modulo p is a hidden invariant.*

*The space W_0.* Let h ∈ Aut_G(I) have order p. For e ∈ I let ν_e = Σ_{0 ≤ i < p} h^i(e) ∈ Lin_F I. Then g(ν_e) = ν_{g(e)} for g ∈ G. The group ⟨h⟩ acts freely on I. So the vectors ν_e, one for each ⟨h⟩-orbit on I, are linearly independent. Let W_0 be the span of all ν_e − ν_{e'} with e, e' ∈ I. In W_0 the sum of the coefficients of the norms is 0. So ν_e ∉ W_0.

*The space W.* I is relevant, so there is a G-map p : O → I with an orbit O on binom(A, d) (we write p also for this map; the prime occurs only as the number of terms). It is surjective. Let W be the set of all w ∈ Lin_F binom(A, d) with p_*(w|_O) ∈ W_0. This is an equivariant subspace. Fix e ∈ I. Choose a_i ∈ O with p(a_i) = h^i(e) for 0 ≤ i < p, and let v = Σ_i a_i. Then p_*(v) = ν_e, so v ∉ W.

*v ∈ W^eq.* Let Z be a relevant imaginary orbit and z ∈ Z. We find w ∈ W with the same local coefficient at z as v. *Let Z have one element.* The coefficient of v at z has the entries Σ_{a ∈ O'} v(a) for the orbits O' on binom(A, d). For O' = O this is p·1 = 0, and for the other orbits it is 0. Take w = 0. *Let Z have at least two elements.* The group G_z is a proper open subgroup of G. By (FI) it has infinite index, so Z is infinite. Let K ⊆ Z be the union of the supports of f_*(v) for all G-maps f : O → Z. There are finitely many such maps ([11a] Lemma 1.7 (1)), so K is finite. Choose z' ∈ Z \ K and g ∈ G with g(z') = z. Then f_*(g(v))(z) = f_*(v)(z') = 0 for every f. Let w = v − g(v). Then p_*(w) = ν_e − ν_{g(e)} ∈ W_0, so w ∈ W. Moreover f_*(w)(z) = f_*(v)(z) for every f. Both w and v are supported in O. So they have the same local coefficient at z. ∎

**Remark 2.3.** (a) The structure (ℚ, E, <) with infinitely many dense classes satisfies (FI). To see this, use the proof of Lemma 2.1 with a tuple t* after all entries of t' and t'', in new classes. For I take the ordered pairs of different classes. The exchange of the two entries is in Aut_G(I). So the statement "W ≠ W^eq for some W at d = 2 in characteristic 2" of [11c] Proposition 8.6 is an instance of Proposition 2.2. The subspace W_Φ there is the subspace W of our proof. The other two subspaces there are different. (b) (ℚ, E, <) with two dense classes does not satisfy (FI): the stabiliser of a class has index 2. There the sort of the classes has two elements, W_0 = 0, and W = W^eq holds for d = 1 ([11a] Proposition 4.4). (c) If the age of A is a Ramsey class, then all groups Aut_G(I) are trivial, by (AD) and [11a] Lemma 2.5. So Proposition 2.2 says nothing about Conjecture 5.1 of [11].

### 2.2 The tree with two classes

**Corollary 2.4.** Let char F = 2 and d ≥ 2. Then W ≠ W^eq for some equivariant W ⊆ Lin_F binom(A_2cl, d).

*Proof.* Let I be the set of the pairs (n, C) with a node n and a class C of n. By (S), I is one G-orbit. Let O be an orbit of increasing d-tuples of leaves. For a = (x_1, …, x_d) ∈ O let p(a) = (n, C), where n = meet(x_1, x_2) and C is the class of the branch of n that contains x_1. This is a G-map. So I is a relevant imaginary orbit. The map h(n, C) = (n, C') with C' ≠ C is a G-map of order 2. Use Lemma 2.1 and Proposition 2.2. ∎

*The vector for d = 2.* Let n be a node with the classes C, C'. Let x_1 < y_1 and y_2 < x_2 be leaves with the meet n, x_1 and x_2 in branches of C, and y_1 and y_2 in branches of C'. The two pairs are in one orbit O. Let v = (x_1, y_1) + (y_2, x_2). For a node m and a class D of m, let s_D(w) be the sum of w(x, y) over the pairs (x, y) ∈ O with the meet m and with x in a branch of D. W is the set of all w with s_D(w) = s_{D'}(w) =: s_m(w) for the two classes D, D' of every node m, and Σ_m s_m(w) = 0. For v we have s_n(v) = 1 and s_m(v) = 0 for m ≠ n. So v ∉ W. In characteristic 2, no local coefficient of v sees this.

---

## 3. Signed coefficients

### 3.1 Signed closed sets

A *signed closed set* is a pair σ = (X, S) with a finite closed X ⊆ T and S ⊆ bare(X). An *orientation* ε of S chooses a class ε(n) of n for every n ∈ S. Let M be the F-space that is spanned by the symbols [X, S; ε], with the relations

  [X, S; ε'] = −[X, S; ε] if ε and ε' differ at exactly one node.

G acts on M by g[X, S; ε] = [g(X), g(S); g(ε)]. Fix a class o(n) for every node n of T, and write [X, S] = [X, S; o|_S]. The symbols [X, S] are a basis of M. For g ∈ G, g[X, S] = ±[g(X), g(S)].

A *type* is a G-orbit τ of signed closed sets. M_τ is the span of the [σ] with σ ∈ τ. Let |τ| = |X| for (X, S) ∈ τ. If (X, S) and (X, S') have the same type, then S = S', since g(X) = X implies g ∈ G_X.

### 3.2 The coefficients

We identify an element a of binom(A, d) with a d-set of leaves. Let n be a node of cl(a). Then n is the meet of two leaves of a, by the description of cl. So cl(a) contains at least two branches of n. Let ε_a(n) be the class of the first branch of n in cl(a). Then ε_{g(a)} = g(ε_a).

Let τ be a type. J_τ is the set of the pairs (O, p) with an orbit O on binom(A, d) and a G-map p : O → τ such that X ⊆ cl(a) for p(a) = (X, S). J_τ is finite, since p is determined by p(a_0) for one a_0 ∈ O, and cl(a_0) is finite. For v ∈ Lin_F binom(A, d) and (O, p) ∈ J_τ let

  c_{(O,p)}(v) = Σ_{a ∈ O} v(a) [p(a); ε_a] ∈ M_τ.

This map commutes with F[G]. Let c_τ(v) ∈ F^{J_τ} ⊗ M_τ be the vector with these components. For σ ∈ τ, let c_τ(v)(σ) ∈ F^{J_τ} be the coefficient at [σ].

**Definition 3.1.** Let W ⊆ Lin_F binom(A, d) be an equivariant subspace. E_τ = {c_τ(w)(σ) : w ∈ W}. This is a linear subspace of F^{J_τ}. It does not depend on σ ∈ τ, since c_τ(g(w))(g(σ)) = ±c_τ(w)(σ). W^± is the set of all v with c_τ(v)(σ) ∈ E_τ for every type τ and every σ ∈ τ.

**Example 3.2.** Let d = 2, a = (x, y), n = meet(x, y). The set cl(a) = {x, y, n, b, c} has 12 closed subsets, and {n} is the only one with a bare node. So there are 13 signed closed sets with X ⊆ cl(a). The new one is ({n}, {n}). Its symbol [{n}, {n}; C] stands for C − C'.

**Lemma 3.3.** W ⊆ W^eq ⊆ W^±, for every field F.

*Proof. A signed coefficient is a linear function of the imaginary local coefficient at a closed set with a name for one class of each node of S.* The first inclusion is [11a] Proposition 1.8 (1). Let τ be a type with J_τ ≠ ∅. Let Î be the set of all (X, S, ε) with (X, S) ∈ τ and an orientation ε of S. By (S) it is one G-orbit. Let (O, p) ∈ J_τ and a_0 ∈ O, and let R_0 be a subset of the second entry S_0 of p(a_0). For a = g(a_0), let R(a) = g(R_0). This is well defined, since an element of G that fixes a_0 fixes cl(a_0). Let p^{R_0}(a) = (X, S, ε), where (X, S) = p(a), and ε differs from ε_a|_S exactly at the nodes of R(a). This is a G-map from O to Î. So Î is isomorphic to a quotient of O. It is a relevant imaginary orbit, and (O, p^{R_0}) ∈ J_d(Î). Let e = (X, S, ε) ∈ Î. An element a ∈ O with p(a) = (X, S) satisfies p^{R_0}(a) = e for exactly one R_0, and then [p(a); ε_a] = (−1)^{|R_0|}[X, S; ε]. So the coefficient of c_{(O,p)}(v) at [X, S; ε] is

  Σ_{R_0} (−1)^{|R_0|} (v|^eq_Î(e))_{(O, p^{R_0})}.

Hence c_τ(v)(X, S) = ±ℓ(v|^eq_Î(e)) with a linear map ℓ that does not depend on v. Let v ∈ W^eq. Then some w ∈ W satisfies w|^eq_Î(e) = v|^eq_Î(e). So c_τ(v)(X, S) = c_τ(w)(X, S) ∈ E_τ. ∎

We do not need a list of all relevant imaginaries. The orbits Î are sufficient.

---

## 4. Extraction for char F ≠ 2

### 4.1 Signed shifts

Let (X, S) be a signed closed set. For n ∈ S, {n} is a free node generator of X. Let

  Γ(X, S) = Γ(X) \ {{n} : n ∈ S}.

**Definition 4.1.** A *shift* of (X, S) is a family (γ')_{γ ∈ Γ(X, S)} as in [19a] Definition 3.1, case (∞), with two more conditions.
- For a leaf generator {x}: the branches of meet(x, x') that contain x and x' are in one class.
- For a branch generator {b}: b' ~ b.

For U ⊆ Γ(X, S) let X_U be as in [19a] Definition 3.1. The *cog* of the shift for the orientation ε of S is c = Σ_{U ⊆ Γ(X, S)} (−1)^{|U|} [X_U, S; ε].

For X = ∅ we set Γ(∅, ∅) = ∅. The only cog for (∅, ∅) is [∅, ∅].

**Lemma 4.2.**
1. S ⊆ bare(X_U), and (X_U, S) has the type of (X, S).
2. If (γ') and (γ'') are shifts of (X, S), some π ∈ G maps y' to y'' for every γ ∈ Γ(X, S) and every y ∈ γ, fixes X, and fixes the classes of every n ∈ S. So π maps the cog of the first shift for ε to the cog of the second shift for ε.

*Proof.* (1) By the proof of [19a] Lemma 3.2 (1), the map y ↦ y_U satisfies (m1) to (m3). *(m4)* A node generator contains at most one branch. A branch generator {b} goes to b' with b' ~ b, and the other branches of its node do not move. So (m4) holds. The map fixes S, since no γ ∈ Γ(X, S) meets S. It is an isomorphism, so the nodes of S are bare in X_U. By Lemma 1.2 (1) it extends to an element of G. (2) As in the proof of [19a] Lemma 3.2 (2), a shift gives an isomorphism from a tree X̂ ⊇ X onto a closed set. X̂ is a tree with classes: the two branches of the new node above a leaf x are in one class; a new node above a node has one branch; the new branch before b is in the class of b. So X̂ depends only on (X, S). The nodes of S are bare in X̂. Lemma 1.2 (1) gives π, with the identity on the classes of n ∈ S. ∎

### 4.2 The proposition

**Proposition 4.3.** Let char F ≠ 2. Let σ = (X, S) be a signed closed set with an orientation ε, and let 𝒴 be a finite set of signed closed sets (Y, T') ≠ σ with |Y| ≤ |X|. Then there is P ∈ F[G] such that P[X, S; ε] is the cog of a shift of (X, S) for ε, and P[Y, T'] = 0 for every (Y, T') ∈ 𝒴.

*Proof.* If X = ∅, then 𝒴 = ∅, and P = 1 is correct. Let X ≠ ∅. We have X ⊄ Y or Y = X for every (Y, T') ∈ 𝒴. We define P = 2^{−|S|} P_1 Q. The element Q treats the case Y = X, and P_1 treats the case X ⊄ Y.

**Step 1: signs on X.** For n ∈ bare(X), let σ_n ∈ G_X exchange the classes of n and fix the classes of the other nodes of bare(X). It exists by (S). Let s_n = −1 if n ∈ S, and s_n = 1 otherwise. Let Q be the product of the elements ½(1 + s_n σ_n), n ∈ bare(X), in some order. For T' ⊆ bare(X), σ_n multiplies [X, T'] by −1 if n ∈ T', and by 1 otherwise. So Q[X, S; ε] = [X, S; ε], and Q[X, T'] = 0 for T' ≠ S. If X ⊄ Y, then Q[Y, T'] is a combination of symbols [g(Y), g(T')] with g ∈ G_X, and X ⊄ g(Y). So it is sufficient to find P_1 for a finite set 𝒴_1 of signed closed sets (Y, T') with X ⊄ Y, such that P_1 kills them and P_1[X, S; ε] is 2^{|S|} times the cog of a shift.

**Step 2: the set D.** Let D be a finite closed set that contains X and all Y with (Y, T') ∈ 𝒴_1. We add branches to D such that every node of D has at least one branch in D, and every n ∈ S has branches of both classes in D. The result is closed.

**Step 3: the families for γ ∈ Γ(X, S).** We use (F1) to (F5) of [19a] Section 3.2, with these choices of the classes. "Copy" means a copy of a tree with classes.
- (F1): the two branches of the new node are in one class.
- (F2), (F3), (F5): let c_1 < … < c_m be the branches of n in D. A new node in the family has m branches in the order of the c_l. The l-th and the k-th of them are in one class if and only if c_l ~ c_k.
- (F4), (F5): b' ~ b.

**Step 4: a new family (F6) for n ∈ S.** Let c_1 < … < c_m be the branches of n in D, and let E_l be the set of the elements of D inside c_l. mov consists of n and all elements of D below n, as in (F3). Choose i_0 and i_1 such that c_{i_0} and c_{i_1} are in different classes. We use (F3) two times, with the *base* j = i_0 and with the base j = i_1. In (F3) of [19a] the base is 1. Both versions use the same node q.

Insert a chain of new nodes directly above n. The least of them is q. The others are w^j_i for j ∈ {i_0, i_1} and i ∈ {1, …, m} \ {j}, in any order.
- *Branches of q.* n lies in the branch d* of q. For each base j, q has branches d^j_1 < … < d^j_m with d^j_j = d*, such that d^j_l ~ d^j_k if and only if c_l ~ c_k. The branches d^{i_0}_l (l ≠ i_0) and d^{i_1}_k (k ≠ i_1) are different. Put a copy E^j_l of E_l in d^j_l for l ≠ j.
- *Branches of w^j_i.* w^j_i has m branches with the order and the classes of the c_l. The next lower node of the chain lies in the i-th branch. So n and q lie in the i-th branch. Put a copy F^{j,i}_l of E_l in the l-th branch for l ≠ i.

The index set Λ is the disjoint union of the index sets of the two versions. For the base j, the indices are:

| index | sign | n | c_l | E_j | E_i (i ≠ j) |
|---|---|---|---|---|---|
| (j, 0) | + | n | c_l | E_j | E_i |
| (j, 1) | − | q | d^j_l | E_j | E^j_i |
| (j, i, 0), i ≠ j | − | w^j_i | l-th branch | F^{j,i}_j | E_i; and E_l goes to F^{j,i}_l for l ≠ i |
| (j, i, 1), i ≠ j | + | w^j_i | l-th branch | F^{j,i}_j | E^j_i; and E_l goes to F^{j,i}_l for l ≠ i |

**Step 5: copies.** The insertions of all families use different places, as in [19a] Lemma 3.3 (2). For (F6) the place is the D-edge above n, as for (F3). Lemma 1.2 (2) realises all of them together over D. For λ in the product Λ(X) of the index sets, let y_λ be as in [19a] Section 3.2. *Claim: some g_λ ∈ G satisfies g_λ(y) = y_λ for all y ∈ D.* (m1) to (m3) hold by the proof of [19a] Lemma 3.4. For (F6) only its part (i) changes. We check the pairs where a set E_i does not go to a copy inside the image of c_i:
- index (j, 1): E_j is inside c_j ≺ n ≺ d* = d^j_j;
- index (j, i, 0): E_i is inside c_i ≺ n, and n lies in the i-th branch of w^j_i;
- index (j, i, 1): E^j_i is inside d^j_i ≺ q, and q lies in the i-th branch of w^j_i.

(m4) holds by the choice of the classes in Steps 3 and 4. For a node in no moved set, only branches b of (F4) can move, and b' ~ b. Lemma 1.2 (1) gives g_λ. Let P_1 = Σ_{λ ∈ Λ(X)} ε(λ) g_λ, where ε(λ) is the product of the signs.

**Step 6: P_1 kills [Y, T'] for (Y, T') ∈ 𝒴_1.** By [19a] Lemma 2.2 for X ⊄ Y, some generator γ of X is in one of the positions (a) to (e). As in [19a] Lemma 3.5, there is a fixed-point-free involution τ of Λ_γ that changes the sign, such that y_{τ(λ)} = y_λ for all y ∈ Y ∩ mov(γ). For γ ∈ Γ(X, S) this is the involution of [19a]. For γ = {n} with n ∈ S, we are in position (b), so n ∉ Y, and Y ∩ mov(γ) ⊆ E_i for one i, or it is empty. We define τ on the indices of each base j.
- If i = j, or if Y ∩ mov(γ) = ∅: τ exchanges (j, 0) and (j, 1), and (j, l, 0) and (j, l, 1) for every l ≠ j. On E_j, the first two indices are the identity, and the other two are the map to F^{j,l}_j.
- If i ≠ j: τ exchanges (j, 0) and (j, i, 0), (j, 1) and (j, i, 1), and (j, l, 0) and (j, l, 1) for l ∉ {i, j}. On E_i, the first two indices are the identity, the next two are the map to E^j_i, and the last two are the map to F^{j,l}_i.

The signs are opposite in each pair. So g_λ(Y) = g_{τ(λ)}(Y), where τ acts on the coordinate λ_γ. We must also compare the orientations. *Claim: for t ∈ T' and a branch c ∈ D of t, the branches c_λ and c_{τ(λ)} of t_λ = t_{τ(λ)} are in one class.*
- *t ∉ mov(γ).* By part (ii) in the proof of [19a] Lemma 3.4, c ∉ mov(γ), or γ = {b} is a multiple branch generator and c = b. In the first case c does not depend on λ_γ. In the second case c_λ and c_{τ(λ)} are b and b', and b' ~ b.
- *t ∈ mov(γ).* Then t ∈ Y ∩ mov(γ). In position (a) and in the positions (c) and (d) for a multiple generator, Y ∩ mov(γ) = ∅. In position (b), t ∈ E_i. In position (e), t ∈ E_s. In both cases c is in the same set E_i or E_s, and the two indices of a pair agree on this set. In position (d) for a single generator {b}, the two indices of a pair differ only on {b} ∪ E_s, and t ∉ E_s. So c_λ = c_{τ(λ)}, or c = b and the two images are b and b' with b' ~ b.

D contains a branch of t, by Step 2. So g_λ and g_{τ(λ)} induce the same map on the classes of t, for every t ∈ T'. Hence g_λ[Y, T'] = g_{τ(λ)}[Y, T'], and the terms of P_1[Y, T'] cancel in pairs.

**Step 7: P_1[X, S; ε].** By [19a] Lemma 3.3 (1), the sets mov(γ) for γ ∈ Γ(X) are disjoint. For n ∈ S, all branches of n in D are in mov({n}). So the image of n and of its classes depends only on the coordinate λ_{{n}}. The image of γ ∈ Γ(X, S) depends only on λ_γ.
- *Let γ ∈ Γ(X, S).* As in the proof of [19a] Proposition 3.6, the terms with λ_γ ∉ {0, 1} cancel in pairs.
- *Let n ∈ S.* The indices (j, i, 0) and (j, i, 1) agree on n and on the branches c_l. Their signs are opposite, so these terms cancel. The indices (i_0, 1) and (i_1, 1) both send n to q. The index (j, 1) sends the class of c_j to the class of d*. The classes of c_{i_0} and c_{i_1} are the two classes of n. So the two indices send ε(n) to different classes of q. Hence the two symbols are the negatives of each other. Both signs are −. So these terms cancel. There remain the indices (i_0, 0) and (i_1, 0). Both are the identity with the sign +.

So P_1[X, S; ε] = 2^{|S|} Σ_{U ⊆ Γ(X, S)} (−1)^{|U|} [X_U, S; ε], where γ' is the image of γ for the index 1. As in [19a] Proposition 3.6, (γ') satisfies [19a] Definition 3.1. By Step 3 it is a shift of (X, S). ∎

The element ½ in Q and the factor 2^{−|S|} are the only places in this section that use char F ≠ 2. If bare(X) = ∅, they do not occur.

**Example 4.4 (one signed node).** Let D = {n, c_1, c_2, x_1, x_2} with leaves x_1 ∈ c_1, x_2 ∈ c_2 in different classes C_1, C_2 of n. Let X = S = {n}. The base 1 gives n ↦ n − q for the node. For the symbol it gives [n; C_1] − [q; κ], where κ is the class of d*. The base 2 gives [n; C_2] − [q; κ] for C_2, that is, [n; C_1] + [q; κ] for C_1. The sum is 2[n; C_1]. Both versions kill x_1 and x_2.

---

## 5. Spanning and the theorem

Let F be a field and d ≥ 0. Let τ_1, …, τ_N be the types τ with J_τ ≠ ∅, in an order such that |τ_k| ≥ |τ_{k+1}|. Then τ_N = {(∅, ∅)}. For 1 ≤ k ≤ N + 1, let N_k be the set of all v ∈ Lin_F binom(A, d) with c_{τ_l}(v) = 0 for every l ≥ k. So N_{N+1} is the whole space. N_1 = 0, since a ↦ (cl(a), ∅) is an injective G-map on every orbit O.

*Positions* are as in [19a] Section 2. For σ_0 = (X_0, S_0) ∈ τ and (X, S) ∈ τ, the isomorphism X_0 → X sends S_0 to S. So we have a set Γ(τ) of positions of generators, with γ(X) ∈ Γ(X, S) for γ ∈ Γ(τ).

**Definition 5.1.** Let γ ∈ Γ(τ). Two elements (X_1, S_1), (X_2, S_2) of τ are *γ-equivalent* if X_1 \ γ(X_1) = X_2 \ γ(X_2) and, for a single branch generator γ, the branches in γ(X_1) and γ(X_2) are in one class of their node. (The node is in X_1 \ γ(X_1). So it is the same node.) B(τ) is the set of all u = Σ_σ u(σ)[σ] ∈ M_τ such that the sum of the u(σ) over every γ-class is 0, for every γ ∈ Γ(τ).

If (X_1, S_1) and (X_2, S_2) are γ-equivalent with Z = X_1 \ γ(X_1), then the two isomorphisms X_0 \ γ → Z are equal, since a tree is rigid. S_1 and S_2 are contained in Z, so S_1 = S_2. Hence [X_1, S_1] and [X_2, S_2] have the same orientation o|_{S_1}.

**Lemma 5.2 (balance).** Let char F ≠ 2, k ≤ N, τ = τ_k and v ∈ N_{k+1}. Then c_{(O,p)}(v) ∈ B(τ) for every (O, p) ∈ J_τ.

*Proof. The sums are coefficients of c_{(O,p')}(v) for types with a smaller set.* Let u = c_{(O,p)}(v), γ ∈ Γ(τ). For (X, S) ∈ τ, S ⊆ bare(X \ γ(X)). Let φ : [X, S; ε] ↦ [X \ γ(X), S; ε]. This is a G-map from M_τ to M_{τ'} with |τ'| < |τ|. Let p'(a) = (X \ γ(X), S) for p(a) = (X, S). Then (O, p') ∈ J_{τ'} and φ(u) = c_{(O,p')}(v). This is 0, since τ' = τ_l for some l > k. So for every Z the sum of u(σ) over all σ = (X, S) ∈ τ with X \ γ(X) = Z is 0. If γ is not a single branch generator, this is the claim. *Let γ(X) = {b(X)} be a single branch generator* with the node n = n(X). Then n is bare in X \ {b}, and n ∉ S. Let φ_1 : [X, S; ε] ↦ [X \ {b}, S ∪ {n}; ε_1], where ε_1 extends ε and ε_1(n) is the class of b. This is a G-map from M_τ to M_{τ''} with |τ''| < |τ|. For a ∈ O with p(a) = (X, S), the statement "the class of b(X) is ε_a(n)" is true for all a ∈ O or for no a ∈ O, since G is transitive on O. So φ_1(u) = ±c_{(O,p'')}(v) with p''(a) = (X \ {b}, S ∪ {n}), and φ_1(u) = 0. So for every Z, let s_1 be the sum of the u(σ) with X \ {b} = Z and b in the class o(n), and let s_2 be the same sum for the other class. Then s_1 + s_2 = 0 and s_1 − s_2 = 0. Since 2 ≠ 0 in F, s_1 = s_2 = 0. ∎

**Lemma 5.3 (spanning).** Every u ∈ B(τ) is a linear combination of cogs of shifts of elements (X, S) ∈ τ for the orientations o|_S. (This holds for every field.)

*Proof. This is the proof of [19a] Lemma 4.1 and Proposition 4.2 for the generators in Γ(τ).* Let Σ_u ⊆ τ be the support of u, and let Y be a finite closed set that contains X for all (X, S) ∈ Σ_u.

*Common shifts.* We choose ℓ(a) and q(a) as in the proof of [19a] Lemma 4.1, with r(a) and ℓ(a) in branches of one class of their meet. We replace β(a) by two elements. Let a be a node of Y, or a branch in Y of a node n. For each class C of the node (a or n), let β(a, C) be a branch in C at the place of β(a): before all branches of the node in Y if a is a node, and after a and before all later branches in Y if a is a branch. Both classes are dense, so β(a, C) exists. For (X, S) ∈ Σ_u and γ ∈ Γ(X, S) with the parent a, let γ' be as in [19a] Lemma 4.1, with b' = β(a, class of b) for γ = {b}. This is a shift of (X, S). The images of the elements of γ depend only on their positions, on a, and, for a branch generator {b}, on the class of b.

*The identity.* Let c(σ) be the cog of this shift of σ = (X, S) for o|_S. Then

  Σ_{σ ∈ Σ_u} u(σ) c(σ) − u = Σ_{∅ ≠ U ⊆ Γ(τ)} (−1)^{|U|} Σ_σ u(σ) [X_U, S].

Fix U ≠ ∅. By [19a] Lemma 2.4, which holds for every non-empty set of generators, some j ∈ U is such that no γ ∈ U has its parent in j. *Claim: if σ_1 = (X_1, S_1) and σ_2 = (X_2, S_2) in Σ_u are j-equivalent, then [(X_1)_U, S_1] = [(X_2)_U, S_2].* We know S_1 = S_2, and that X_1 and X_2 agree at all positions outside j. So for γ ∈ U, γ(X_1) and γ(X_2) have the same parent. Let γ = {b} be a branch generator. We show that b(X_1) and b(X_2) are in one class of the same node. For γ ≠ j they are equal. For γ = j and j single, this is the definition of j-equivalence. For γ = j and j multiple, X_1 \ j(X_1) contains another branch c of the node, and c is at the same position in X_1 and X_2. By the type τ, b(X_1) ~ c if and only if b(X_2) ~ c. There are two classes, so b(X_1) ~ b(X_2). So γ(X_1)' = γ(X_2)' for all γ ∈ U, and the claim follows. The sum of u over every j-class is 0. So the sum over σ is 0 for every U ≠ ∅, and u = Σ_σ u(σ)c(σ). ∎

**Theorem 5.4.** Let char F ≠ 2 and d ≥ 0. Then W = W^eq = W^± for every equivariant subspace W ⊆ Lin_F binom(A_2cl, d). For d ≤ 1 this holds for every field.

*Proof. We remove the signed coefficients of a vector of W^± one type at a time, from τ_N to τ_1.* By Lemma 3.3, it is sufficient to show W^± ⊆ W. We show W^± ∩ N_k ⊆ W by induction on k. For k = 1 this is clear, since N_1 = 0. Let k ≤ N, suppose W^± ∩ N_k ⊆ W, and let v ∈ W^± ∩ N_{k+1}. Let τ = τ_k. We find w ∈ W ∩ N_{k+1} with c_τ(w) = c_τ(v). Then v − w ∈ W^± ∩ N_k ⊆ W, and v ∈ W.

Let λ_1, …, λ_r be a basis of E_τ. Since v ∈ W^±, c_τ(v) = Σ_i λ_i ⊗ u_i with unique u_i ∈ M_τ. The λ_i are linearly independent, so every u_i is a linear combination of the components c_{(O,p)}(v). By Lemma 5.2, u_i ∈ B(τ). By Lemma 5.3, u_i is a linear combination of cogs c of shifts of elements σ = (X, S) ∈ τ for o|_S. So it is sufficient to show: *for λ ∈ E_τ and such a cog c, there is w ∈ W ∩ N_{k+1} with c_τ(w) = λ ⊗ c.*

Choose w_0 ∈ W with c_τ(w_0)(σ) = λ. Let 𝒴 be the set of all signed closed sets (Y, T') ≠ σ such that [Y, T'] has a non-zero coefficient in c_{τ_l}(w_0) for some l ≥ k. It is finite, and |Y| ≤ |X| by the order of the types. Take P from Proposition 4.3 for σ, o|_S and 𝒴. Since the coefficients commute with F[G], c_{τ_l}(P(w_0)) = P(c_{τ_l}(w_0)) = 0 for l > k, and c_τ(P(w_0)) = λ ⊗ P[σ]. By Proposition 4.3 and Lemma 4.2 (2), some π ∈ G maps P[σ] to c. Let w = π(P(w_0)).

*The case d ≤ 1.* Then cl(a) has at most one element, a leaf. So no closed set in the proof has a bare node or a branch generator. The proofs of Proposition 4.3 and Lemma 5.2 use 2 ≠ 0 only for such sets. ∎

---

## 6. The case d = 1: is (D1) necessary?

[11a] Theorem 3.3 proves W = W^eq for d = 1 from (D1) and (D2). Row 79 of [11] asks if (D1) can be dropped. For d = 1, the relevant imaginary orbits are the sorts, up to isomorphism.

**Theorem 6.1.** Let A satisfy [11c] Setting 1.1 and (D2). Let F be a field such that char F does not divide |Aut_G(X)| for every sort X. Then W = W^eq for every equivariant subspace W ⊆ Lin_F binom(A, 1).

*Proof. We use [11c] Theorem 3.4.* Fix a list I_1, …, I_N as in [11c] Lemma 1.3 (3). Let k < N, X = I_k and H = Aut_G(X). Condition (i) of [11c] Theorem 3.4 holds by hypothesis. By [11c] Lemma 2.1, condition (ii) follows from BLin^eq_F(X) ⊆ Cog^L_F(X). X has at least two elements. Fix x ∈ X.

*(1) Let y ∈ I_l with l ≥ k define x. Then y ∈ Hx.* This is shown in the proof of [11c] Lemma 3.2 (1).

*(2) The case H = 1.* If y ∈ X defines x, then y = x by (1). So X satisfies the condition of (D1). The proof of [11a] Lemma 3.7 uses only (D2). The proof of [11a] Lemma 3.8 uses (D1) only for elements of X. So BLin^eq_F(X) is spanned by the vectors y − y' with twin pairs (y, y') of X. We show that x − x' is L-extractable at x for a twin pair (x, x'). Let Y ⊆ I_k ∪ … ∪ I_N be finite. By (1), the elements of Y other than x do not define x. The definition of a twin pair gives π ∈ G that fixes them, with g(x) = x and g(π(x)) = x' for some g ∈ G. Take P = 1 − π.

*(3) The case H ≠ 1.* Let H_0 ⊆ H be a subgroup of prime order ℓ. Let x̄ = H_0 x, an element of the sort X/H_0. *x̄ does not define x:* for 1 ≠ h ∈ H_0 some g ∈ G satisfies g(x) = h(x), and g fixes x̄ and moves x. Let Y ⊆ I_k ∪ … ∪ I_N be finite, and let Y' be the set of the elements of Y outside Hx. By (1), no element of Y' defines x. G moves x. So by (D2), Y' ∪ {x̄} does not define x (if x̄ is not in the set of point-imaginaries as a set, use an isomorphic sort). Hence some π ∈ G fixes Y' and x̄, and π(x) ≠ x. So π(x) = h(x) with 1 ≠ h ∈ H_0. The element P = 1 − π kills Y', and P(x) = x − h(x). H_0 is finite. Take an increasing sequence of finite sets Y with the union I_k ∪ … ∪ I_N. Some h ∈ H_0 \ {1} occurs for infinitely many of them. So for this h, x − h(x) is L-extractable at x. For g ∈ G, g(x) − h(g(x)) is L-extractable at g(x). G is transitive on X, so Cog^L_F(X) contains y − h(y) for every y ∈ X. Since h generates H_0, Cog^L_F(X) contains y − y' for all y, y' in one H_0-orbit. These vectors span the kernel of Lin_F X → Lin_F(X/H_0). The relation "same H_0-orbit" is G-invariant and it is not equality. So BLin^eq_F(X) is contained in this kernel. ∎

If (D1) holds, all groups Aut_G(X) are trivial. So Theorem 6.1 contains the first statement of [11a] Theorem 3.3.

**Example 6.2.** Let p be a prime. Let χ : ℚ → ℤ/p be a map with dense fibres. Let B_p be the structure on ℚ × ℚ with the lexicographic order < and the relations

  R_i((r, s), (r', s')) if r = r' and χ(s') − χ(s) = i, for i ∈ ℤ/p.

The *blocks* are the sets {r} × ℚ. Each block has p *classes*, which are dense in it. G = Aut(B_p) preserves the cyclic structure of the classes of a block, but it does not name them.

*B_p is homogeneous and satisfies [11c] Setting 1.1.* Let φ be an isomorphism between finite substructures, and let a be a new point. If the block of a contains no point of the domain, choose a* in a new block at the corresponding position. If the block of a contains a point c of the domain, choose a* in the block of φ(c), at the corresponding position and in the class χ(φ(c)) + χ(a) − χ(c). This class does not depend on c, since φ preserves the relations R_i.

*The sorts.* G is transitive on the points. For a ≠ b, the orbit of (a, b) under G is determined by the order of a and b, and by i if R_i(a, b), or by "different blocks". Let ≈ be a G-invariant equivalence relation on the points. If a ≈ b for some a, b in different blocks, then ≈ is the full relation: a' ≈ b for all a' in the blocks before that of b (or after it), and by symmetry and transitivity all points are equivalent. Let a ≈ b for some a < b in one block with R_i(a, b), i ≠ 0. Then ≈ contains all pairs a < b with R_i(a, b). It also contains the pairs b < a with R_i(a, b). To see this, choose a' < b in the class of a, and choose c > a in the class of b. Then a' ≈ b, a' ≈ c and a ≈ c, so a ≈ b. Hence R_i ⊆ ≈. Since p is prime, i generates ℤ/p. So ≈ contains "same block". If a ≈ b for some a ≠ b in one class, then ≈ contains "same class". So the sorts are the points, the classes, the blocks and the sort with one element. For the sort X_cl of the classes, Aut_G(X_cl) ≅ ℤ/p: the maps "class + i" are G-maps, and G_C fixes only the classes of the block of C.

*(D2) holds.* Let Y be a finite set of points, classes, blocks and ⋆. *Let x be a point,* x ∉ Y. Move x inside its class and fix Y. *Let x be a class of the block r,* and suppose that Y contains no point and no class of r. Let i ≠ 0. The fibres of χ are dense. So a back-and-forth argument gives an increasing bijection ψ of ℚ with χ(ψ(s)) = χ(s) + i for all s. The map g with g(r, s) = (r, ψ(s)) that fixes all points outside r is in G. It fixes Y and moves x. *Let x be a block,* and suppose that Y contains neither x nor an element of x. Some g ∈ G fixes the points of the finitely many blocks that Y meets, and moves x. So Y defines x only if an element of Y defines x.

*W ≠ W^eq over every field F of characteristic p.* For a class C let s_C(w) be the sum of w over C. Let W be the set of all w such that s_C(w) has the same value s_r(w) for all classes C of a block r, for every r, and Σ_r s_r(w) = 0. Let v be the sum of p points, one from each class of a block r_0. Then s_{r_0}(v) = 1 and the other s_r(v) are 0. So v ∉ W. *v ∈ W^eq.* At the points: W contains a − a' for a, a' in one class, so E^eq is F. At a class C of a block r, the coefficient of v is the vector (s_{C+i}(v))_{i ∈ ℤ/p}. It is (1, …, 1) for r = r_0, and 0 otherwise. The vector v − g(v) ∈ W, for some g with g(r_0) ≠ r_0, has the coefficient (1, …, 1) at C if r = r_0. At a block, the coefficient of v is p·1 = 0 or 0. At ⋆ it is p·1 = 0. ∎

(D1) fails in B_p, since a class defines the other classes of its block. This agrees with Proposition 2.2.

---

## 7. Computations

Program: `crel20_check.py` in `experiments/local-coefficients/examples/` (Python 3, no packages; it imports `crel19a_check.py`). No proof uses it. [20-c] Section 4.4 reviews it and runs it again. [20-c] also contains independent tests: the counterexample of Section 2.2 with all quotients and all G-maps, the complete operator P with Q, and random instances of Theorem 5.4.

| command | what it checks | result |
|---|---|---|
| `extract 41 1500`, `extract 42 1500` | Section 4.2, for random D, X, S: every g_λ is an isomorphism onto a closed set that preserves ~; P_1 kills all [Y, T'] with X ⊄ Y; P_1[X, S; ε] is 2^{|S|} times the cog of a shift. It does not test Q | 34 336 killed symbols, 322 signed nodes, no failure. Only one trial has two signed nodes. Control: with one base at a signed node, the last statement fails in 300 of 300 trials, as it must |
| `example` | the vector v of Section 2.2, and a second vector on four leaves | F_2: v is in the closure (see below) and not in W. F_3: v is not in the closure. The second example agrees: over F_2 the closure has dimension 5 and W has dimension 4, over F_3 and F_5 both have dimension 5 |
| `level 2 3 31 50` | Theorem 5.4, d = 2, F_3 | 1212 instances. The program proves W = W^eq in 1209 of them, and 3 are not decided |
| `level 2 5 32 50` | Theorem 5.4, d = 2, F_5 | 1015 instances, 2 are not decided |
| `level 3 3 34 50` | Theorem 5.4, d = 3, F_3 | 359 instances, 7 are not decided |
| `level 2 2 33 50` | random instances, d = 2, F_2 | 1985 instances, 1 is not decided. In characteristic 2, this instance can be a failure |
| `dim1 43 600` | Section 6, blocks with c cyclically permuted classes, c = 1, 2, 3, over F_2 and F_3 | W^eq ≠ W occurs for c = 2 over F_2 (48 instances) and for c = 3 over F_3 (30 instances), and in no other case. "W^eq = W" is proved on the given points. For "W^eq ≠ W" the program uses only finitely many translates, so this is not a proof |

*Method of `level`.* W is spanned by the orbit of one random vector g on at most d + 2 leaves. The spaces E at all closed sets with named classes are computed exactly: a translate of g has the same coefficients as g at the translated elements, so E is spanned by the coefficients of g. So the set of the v ∈ W^eq on the d-sets of a window is contained in an exact finite space, the *closure*. (The program uses only the orbits Î of Lemma 3.3 for S = bare(X).) Then the program searches vectors of W on the same d-sets. It takes the span of translates in larger random windows. Every vector that it finds is in W. If the two spaces are equal, W = W^eq is proved for the vectors on this window. If they are not equal, nothing is decided. The numbers depend on the speed of the computer, since the last argument is a time in seconds.

*The instances that are not decided, d = 2, char F ≠ 2.* A longer search in larger windows proves W = W^eq for four of the five. The fifth is over F_3. The leaves are 0 < 1 < 2 < 3 < 4. The meet of {0, 1} and {2, 3, 4} is r, the meet of 4 and {2, 3} is m, and the meet of 2 and 3 is k. The two branches of m are in one class. The two branches of r, and those of k, are in different classes. The generator is g = (1, 2) − (2, 3) − (3, 4) − (1, 4). A calculation by hand settles it ([20-c] Section 3 gives the proof). Let φ be a function on the pairs x < y that vanishes on the orbit of g. Then there is a function α on the leaves such that φ(x, y) = α(x) + α(y) if ¬R(x, y), and φ(x, y) = −α(x) − α(y) if R(x, y). So W has codimension 5 on the 10 pairs of five leaves. The closure has the same dimension 5. The longer search and this calculation are not part of the program.

The seven instances for d = 3 stay not decided. This is no evidence against Theorem 5.4, since the search is not complete.

---

## 8. Consequences for other files, and what remains

- `proof/19-branching.md`, "Open", item 1: settled by Theorem A.
- [11] row 79: settled by Theorem C. Theorem 6.1 is false without its hypothesis on the characteristic (Example 6.2). But this hypothesis is not necessary for W = W^eq: (ℚ, E, <) with two dense classes has Aut_G(X) of order 2 and satisfies W = W^eq at d = 1 in characteristic 2 ([11a] Proposition 4.4). There (FI) fails.

**Open.**
1. The same tree with r ≥ 3 dense unnamed classes at each node. For finite r, and for infinitely many classes, Proposition 2.2 applies at d = 2 in characteristic 2: take the ordered pairs of different classes at one node, and the exchange of the two entries. The other characteristics are not studied. For one node and finite r ≥ 3, W ≠ W^eq over every field at d = 1 ([11a] Proposition 4.4).
2. A version of Theorem 5.4 for general structures: under which conditions does "char F does not divide the orders of the groups Aut_G(I)" replace (D1) in [11c] Corollary 3.6?
3. A description of W^eq/W in characteristic 2.
