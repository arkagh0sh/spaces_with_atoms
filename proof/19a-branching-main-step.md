# 19a. Trees with more branches: the main step at every level

This report belongs to the work on `experiment.tex` ("the note"). It extends `proof/18a-crel-main-step.md` ([18a]) from binary trees to trees with more branches. It studies row 62 of `proof/12-sorts.md` ([12]) and [12d] Remark 4.4. [11], [11a], [11b], [11c], [12d] are the reports `proof/11-imaginaries.md`, `proof/11a-...`, `proof/11b-...`, `proof/11c-...`, `proof/12d-...`. [18a-c] is `proof/18a-crel-main-step-check.md`. [Lee] is H. Lee, *Ramsey properties of trees and C-relations via the partite construction*, arXiv:2610.18402v1. Another agent writes `proof/19b-branching-computations.md` in parallel. I did not use it.

**Status marks.** PROVED: this report gives a complete proof (checked in [19a-c], see the status below). CITED: the statement is at the place given. COMPUTED: a program checked a finite statement. OPEN: not known.

**Status of this file.** Finished. One independent check: `proof/19a-branching-main-step-check.md` ([19a-c]). It finds no error and no gap in the proofs of Theorems A and B. In Section 9 it finds one false statement (E1) and three gaps (G1 to G3). It also finds four nits (N1 to N4). The repairs are in this text.

---

## 0. Result

There are two families of structures (Section 1.1).

- **Case (K).** For a finite k ≥ 2, A_k = (L; C, <, (P_ij)_{i≠j}) is the set of leaves of the dense tree in which every node has exactly k branches. P_ij(x, y) says that x is in branch number i and y is in branch number j of the meet of x and y.
- **Case (∞).** A_∞ = (L; C, <) is the generic convexly ordered C-relation. Every node has infinitely many branches. Their order is isomorphic to (ℚ, <).

A is one of these structures, and G = Aut(A). T is the set of the leaves, the nodes and the branches of the tree. *Closed* finite subsets of T are defined in Section 1.3. In case (K), a closed set is the same as a finite set of leaves and nodes that is closed under meets, as in [18a].

> **Theorem A (Theorem 6.3).** Every open subgroup of G is G_X for a unique finite closed X ⊆ T.
>
> **Theorem B (Theorem 6.4).** Let d ≥ 0, and let F be a field. Then BLin^eq_F(I) = Cog^ex_F(I) for every relevant imaginary orbit I at level d with at least two elements. Moreover W = W^eq for every equivariant subspace W ⊆ Lin_F binom(A, d).

Both theorems hold for every k ≥ 2 and for A_∞, without a further hypothesis. So the target is reached completely. The proof does not use the Ramsey property. For k = 2, Theorem B is Theorem B of [18a], and the vectors and copies are the same (Section 7.1).

One common proof covers both cases. T contains the branches in both cases. In case (K) a closed set contains all k branches of each of its nodes. In case (∞) it contains some of them. The cases differ only in the list of generators (Section 2).

There are two new ideas.
1. *A family of 2m copies at an empty node with m branches* (family (F3) in Section 3.2). A closed set that misses the node meets at most one branch. In the family, the content of each single branch cancels, but the node does not.
2. *The single empty branch* (case (∞)). Let b be a branch of n, and let X contain nothing in b and no other branch of n. Then a closed set can lie inside b and miss n. A family of 4 copies moves b to a neighbour, and it moves the node n away and back (family (F5)). In the proof of Theorem A, the removal of b alone does not work. We remove n and b together (Lemma 6.2 (2)).

| # | statement | status | where |
|---|---|---|---|
| 1 | A concrete model of A_k and A_∞; both are homogeneous in a finite relational language with a linear order | PROVED | Lemma 1.1 |
| 2 | The age of A_∞ is the class C^< of all finite convexly ordered C-relations | PROVED | Lemma 1.2 |
| 3 | Isomorphisms of finite closed sets extend to G; finite trees are realised over closed sets | PROVED | Lemmas 1.4, 1.5 |
| 4 | Closed sets are rigid, and a closed set defines only its own elements | PROVED | Lemma 1.6 |
| 5 | (EI_d) gives (D1) at level d, and codes that move with G | PROVED | Lemma 1.7 |
| 6 | If X ⊄ Y, there is a generator of X in one of five positions relative to Y | PROVED | Lemma 2.2 |
| 7 | The alternating sum of a shift is intrinsically extractable, under (EI_d) | PROVED | Proposition 3.6 |
| 8 | Every balanced u is an explicit combination of alternating sums of shifts | PROVED | Proposition 4.2 |
| 9 | Theorem B under the hypothesis (EI_d) | PROVED (uses [11c] Cor. 3.6, checked) | Theorem 5.1 |
| 10 | Theorem A | PROVED | Theorem 6.3 |
| 11 | Theorem B; row 62 of [12] is the case d = 2, k ≥ 3 | PROVED | Theorem 6.4 |
| 12 | Lists of closed sets and orbits at d = 2, and for k = 3 at d = 3 | PROVED; COMPUTED | Section 7 |
| 13 | Without an order, the main step is false for the 2-sets at d = 2 | PROVED | Section 9.1 |
| 14 | The age of A_∞ is a Ramsey class | CITED: [Lee] Thm. 6.7, with row 2. Not used | Section 9.5 |
| 15 | The Ramsey property of the age of A_k, k ≥ 3 | not checked. Not used | Section 9.5 |
| 16 | Finite tests of rows 4, 6, 7, 8, 10 | COMPUTED | Section 11 |

---

## 1. Setting

### 1.1 The structures

*Finite trees.* A *full tree* is a finite rooted tree in which every inner node has at least two children, and the children of every inner node are linearly ordered. In case (K), the children of an inner node also carry different numbers from {1, …, k}, and the numbers increase. The *leaf structure* of a full tree has the leaves as elements and the following relations. For x ≠ y, let n be the youngest common ancestor of x and y.
- x < y if the child of n above x is before the child of n above y.
- C(x; y, z) if x ≠ y, x ≠ z, and the youngest common ancestor of y and z is strictly below that of x and y. So C(x; y, y) holds for x ≠ y. This is the convention of [11b] Section 4.2.
- In case (K), P_ij(x, y) if the children of n above x and y have the numbers i and j.

Let 𝒦 be the class of the leaf structures of the full trees. So there is one class for each k ≥ 2, and one class for case (∞).

*The model.* Let Δ = {1, …, k} in case (K) and Δ = ℚ in case (∞). In case (K), fix a map e : ℚ → Δ such that e^(-1)(i) is dense in ℚ for every i. In case (∞), let e be the constant map 0. Let L be the set of all maps x : ℚ → Δ that differ from e at finitely many places. L is countable. For x ≠ y in L let δ(x, y) be the least q with x(q) ≠ y(q). It exists, since there are finitely many such q. We define:
- x < y if x(q) < y(q) for q = δ(x, y);
- C(x; y, z) if x ≠ y, x ≠ z, and y = z or δ(y, z) > δ(x, y);
- P_ij(x, y) if x(q) = i and y(q) = j for q = δ(x, y) (case (K) only).

A is the structure on L with these relations. The language is finite and relational, and < is a linear order (it is lexicographic).

**Lemma 1.1.** A is homogeneous, and its age is 𝒦. So A is the Fraïssé limit of 𝒦, and 𝒦 has the amalgamation property. A satisfies [11c] Setting 1.1.

*Proof. We extend a finite isomorphism by one leaf; the new leaf splits from a given leaf at one place.*

*Extension.* Let φ : Y → Y* be an isomorphism of finite substructures, and x ∈ L \ Y. We find x* ∈ L such that φ ∪ {(x, x*)} is an isomorphism. If Y = ∅, every x* works. Let Y ≠ ∅. Choose y ∈ Y such that q = δ(x, y) is as large as possible, and let y* = φ(y).

*The place q\*.* For different y', y'' ∈ Y \ {y}, we have δ(y', y) < δ(y'', y) if and only if C(y'; y'', y). So φ preserves the order of the numbers δ(y', y). If q = δ(y', y) for some y' ∈ Y, let q* = δ(φ(y'), y*). If not, choose q* in the corresponding open interval between the numbers δ(φ(y'), y*). In case (K) choose it such that y*(q*) = y(q). This is possible, since y* differs from e at finitely many places and the set e^(-1)(y(q)) is dense. So for every y' ∈ Y \ {y}, δ(y', y) is less than, equal to, or greater than q if and only if δ(φ(y'), y*) has the same relation to q*.

*The value at q\*.* Let M be the set of the y' ∈ Y that agree with y before q. So M contains y and the y' with δ(y', y) ≥ q. The set φ(M) contains the elements of Y* that agree with y* before q*. *Claim: y'(q) ↦ φ(y')(q*), for y' ∈ M, is a well-defined strictly increasing map, and it is the identity in case (K).* Let y', y'' ∈ M have different values at q. Then δ(y', y'') = q. At least one of them has a value other than y(q); let δ(y', y) = q. Then δ(φ(y'), y*) = q*. If y''(q) = y(q), then φ(y'')(q*) = y*(q*) ≠ φ(y')(q*). If y''(q) ≠ y(q), then δ(y'', y) = q = δ(y', y''). So C(y; y', y'') is false, and C(y*; φ(y'), φ(y'')) is false. Hence δ(φ(y'), φ(y'')) = q*. In both cases φ(y') and φ(y'') have different values at q*. The same argument for φ^(-1) gives the converse. So the map is well defined and injective. It is increasing since φ preserves <. In case (K), let the set of values contain at least two elements. Then the relations P_ij show that the map is the identity. If y(q) is the only value, then q is not a number δ(y', y), and y*(q*) = y(q) by the choice of q*.

*The leaf x\*.* By the choice of y, x(q) is not a value y'(q) with y' ∈ M. In case (K) let c = x(q). In case (∞) choose c ∈ ℚ that has the same position relative to the numbers φ(y')(q*) as x(q) has relative to the numbers y'(q). Let x* agree with y* before q*, let x*(q*) = c, and let x* agree with e after q*. Then x* ∈ L. For y' ∈ M, δ(x, y') = q and δ(x*, φ(y')) = q*, and the relations < and P_ij agree. For y' ∈ Y \ M, y' has the same relations to x as to y, since δ(y', x) = δ(y', y) < q. The same holds for φ(y'), x* and y*. So < and P_ij agree. For C, consider x and y', y'' ∈ Y. If y', y'' ∈ M, then C(x; y', y'') holds if and only if y' = y'' or δ(y', y'') > q, and C(y'; x, y'') is false for y' ≠ y'', since δ(x, y'') = q ≤ δ(y', x). If y' ∈ M and y'' ∉ M, then C(y''; x, y') is true and the other two relations are false. If y', y'' ∉ M, then x and y have the same relations to y' and y''. The same holds for the images. So φ ∪ {(x, x*)} is an isomorphism.

*Homogeneity.* L is countable, so a back-and-forth argument extends φ to an automorphism.

*Age.* Let Y ⊆ L be finite. The sets {y' ∈ Y : y' agrees with y before q}, for y ∈ Y and a number q = δ(y, y'') with y'' ∈ Y, are the inner nodes of a full tree with the leaves Y. The children of such a node are ordered by the values at q, and in case (K) these values are the numbers. Y is the leaf structure of this tree. Conversely, let S be a full tree. Choose different rational numbers q_v for the inner nodes v such that q_v < q_w if w is below v. Choose the values c_{v,1} < c_{v,2} < … in Δ for the children of v. In case (K) they are the numbers of the children. For a leaf x of S, let x° have the value c_{v,i} at q_v if v is above x and x is below child i of v. Let x° agree with e at all other places. For different leaves x, z with youngest common ancestor v, the first place where x° and z° differ is q_v. So x ↦ x° is an embedding of the leaf structure of S.

*Setting 1.1.* The language is finite, A is homogeneous, and < is a linear order. So G is oligomorphic. ∎

**Lemma 1.2 (the age in case (∞)).** 𝒦 is the class C^< of all finite convexly ordered C-relations of [Lee] Definitions 6.1, 6.2 and 6.4. That is: a finite structure (M; C, <) with a linear order < is in 𝒦 if and only if, for all a, b, c, d ∈ M,
(1) C(a; b, c) → C(a; c, b); (2) C(a; b, c) → ¬C(b; a, c); (3) C(a; b, c) → C(a; d, c) ∨ C(d; b, c); (4) a ≠ b → C(a; b, b); (6) C(a; b, c) → (a < b ∧ a < c) ∨ (b < a ∧ c < a).

*Proof. The classes of the relation "some z separates itself from x and y" are the branches of the root.* A leaf structure satisfies the axioms; this is a direct check. For the converse, use induction on |M|. Let |M| ≥ 2. By (2), C(a; b, c) implies a ≠ b, and by (1) also a ≠ c. Let x ≈ y mean that C(z; x, y) holds for some z ∈ M.
- *≈ is an equivalence relation.* It is reflexive by (4) and symmetric by (1). (i) C(z; x, y) and C(z; y, u) give C(z; x, u). Indeed, if this is false, then (3) for C(z; y, x) and d = u gives C(u; y, x), and (3) for C(z; y, u) and d = x gives C(x; y, u). These two contradict (2). (ii) Let C(z; x, y) and C(w; y, u). By (3), C(z; u, y) or C(u; x, y). In the first case (i) gives C(z; x, u). In the second case, (3) for C(w; y, u) and d = x gives C(w; x, u) or C(x; y, u). The last one contradicts C(u; x, y) by (2). So x ≈ u.
- *There are at least two classes.* For x ≠ y let K(x, y) = {v : ¬C(v; x, y)}. If C(z; x, y), then K(x, y) ∪ {z} ⊆ K(x, z), and z ∉ K(x, y). To see the inclusion, let C(v; x, z). By (1) and (3) for C(v; z, x) and d = y, we have C(v; y, x) or C(y; z, x). The second contradicts C(z; y, x) by (2). So C(v; x, y). Hence a pair with K(x, y) of maximal size is not in ≈.
- *C between classes.* Let x ≈ y and z ≉ x. By definition C(w; x, y) for some w. By (3), C(w; z, y) or C(z; x, y). The first gives z ≈ y, and this is false. So C(z; x, y). If x ≉ y, then C(z; x, y) is false for every z. So C is determined by the classes and by the restrictions of C to the classes.
- *The classes are intervals.* Let x < z < y with x ≈ y and z ≉ x. Then C(z; x, y) contradicts (6).

The restriction of (M; C, <) to a class satisfies the axioms. By induction it is the leaf structure of a full tree. Put these trees below one root, in the order of the classes. ∎

**Remark 1.3.** (a) In case (K), Aut(L; C, <) = Aut(A_k). An automorphism of (L; C, <) preserves the order of the k branches at a node, so it preserves their numbers. But (L; C, <) is not homogeneous for k ≥ 3: the increasing pairs form k(k − 1)/2 orbits. The relations P_ij repair this. For finite k they are finitely many. (b) For k = 2, P_12(x, y) means x < y. So A_2 is the structure of [18a] with two names for the order, since the two structures have the same age.

### 1.2 The tree T

We define nodes and branches as sets of leaves of the model. For x ∈ L and q ∈ ℚ, let
- N(x, q) be the set of the z ∈ L that agree with x at all places before q;
- B(x, q) be the set of the z ∈ L that agree with x at all places before q and at q.

A *node* is a set N(x, q). A *branch* is a set B(x, q). A leaf x is identified with the set {x}. T is the set of the leaves, the nodes and the branches. For y, z ∈ T, let y ≺ z mean that y is a proper subset of z. Then we say that y is *below* z and that z is *above* y. For a branch b and y ≺ b we also say that y is *inside* b. The symbol < is used for the order on L and for the order of branches.

*Facts.* All of them follow directly from the definition.
- (T1) The sets that contain a fixed leaf x form a chain: N(x, q) ⊋ B(x, q) ⊋ N(x, q') ⊋ {x} for q < q'. Two elements of T that have a common leaf x are both in this chain. So two elements of T are comparable or disjoint, and the elements above a given one form a chain. Leaves, nodes and branches are different subsets of L.
- (T2) The sets B(z, q) with z ∈ n are the *branches of the node* n = N(x, q). They form a partition of n. They are ordered by the value z(q). This order is isomorphic to Δ. In case (K), the branch with value i is *branch number i*. Every branch b is a branch of exactly one node. This node is the least element of T above b. If y ≺ n, then exactly one branch b of n satisfies y ≼ b.
- (T3) Let y, z ∈ T be incomparable. Choose leaves x ∈ y and x' ∈ z, and let q = δ(x, x'). Then n = N(x, q) is the least node above y and z, and y and z lie in different branches of n. We write n = meet(y, z).
- (T4) For x ≠ y with q = δ(x, y): N(x, q) = {z : not C(z; x, y)} and B(x, q) = {z : z = x or C(y; x, z)}. Every node has this form for some x, y, and so does every branch.

By (T4), G acts on T. It preserves ≺, the three kinds, the relation "b is a branch of n", and the order of the branches of a node. In case (K) it preserves the number of a branch, since it preserves P_ij. A branch determines its node. Two incomparable elements y, z determine n = meet(y, z) and the two branches of n that contain y and z.

We add a symbol ⊤ above every element of T. We treat ⊤ as a branch that contains everything.

### 1.3 Closed sets and finite trees

A finite set X ⊆ T is *closed* if:
- (c1) if a branch b is in X, then its node is in X;
- (c2) if y, n ∈ X, n is a node, y ≺ n, then the branch b of n with y ≼ b is in X;
- (c3) if y, z ∈ X are incomparable, then meet(y, z) ∈ X;
- (c4) in case (K): if a node is in X, then its k branches are in X.

*Case (K).* X is determined by its leaves and nodes. A finite set of leaves and nodes is closed under meets if and only if it is the set of the leaves and nodes of a closed X. So the closed sets of [18a] are the closed sets for k = 2.

*Closure.* Let S ⊆ T be finite. Let N(S) be the set of the nodes n with n ∈ S, or with a branch in S, or with elements of S in two different branches of n. Let cl(S) consist of the leaves of S, the nodes in N(S), and the following branches of the nodes n ∈ N(S): all k branches in case (K), and the branches b with s ≼ b for some s ∈ S in case (∞). Then cl(S) is the least closed set that contains S. *Proof.* Every closed set that contains S contains cl(S). We show that cl(S) is closed. (c1) and (c4) hold. For every leaf, every node, and in case (∞) every branch t in cl(S), some s ∈ S satisfies s ≼ t. So (c2) holds in case (∞). In case (K), (c2) follows from (c4). For (c3), let t, t' ∈ cl(S) be incomparable. If t is a branch of a node n and t' ≺ n, then meet(t, t') = n ∈ N(S). If t is a branch of n and t' ⊀ n, then n and t' are incomparable with the same meet, and we replace t by n. We do the same for t'. So we may assume s ≼ t and s' ≼ t' with s, s' ∈ S. Then s and s' lie in different branches of meet(t, t'), and this node is in N(S). ∎ We use the following consequence.

- (cl) *cl(S) contains a leaf only if S does. It contains a node n ∉ S only if S contains a branch of n or elements in two different branches of n. In case (∞), it contains a branch b ∉ S only if S contains an element inside b.*

The elements of S determine every element of cl(S). So G_{cl(S)} = G_S (pointwise stabilisers).

*Trees.* A *tree* is a finite rooted tree with elements of three kinds, leaves, nodes and branches, such that the root is a leaf or a node; a leaf has no child; the children of a node are branches, and they are linearly ordered; a branch has at most one child, and this child is a leaf or a node. In case (K) every node has exactly k children. In case (∞) a node has any finite number of children, also 0 or 1. The empty set is also a tree. We write y ≺ z if z is a proper ancestor of y. Two incomparable elements have a youngest common ancestor. It is a node, since a branch has at most one child, and the two elements are below or equal to two different children of it. A tree has no automorphism except the identity: the root is fixed, and then its children, and so on.

*A closed set is a tree.* Let X ≠ ∅ be closed. By (c3), X has a greatest element. By (c1) it is not a branch. Let y ∈ X be another element. Its *X-parent* is the least element of X above y. Let it be a node n. By (c2), y is a branch of n. Let it be a branch b. If y is a branch, then its node is above y and below b, and it is in X; this is false. So y is a leaf or a node. Two children y, y' of b are incomparable, so meet(y, y') ∈ X, and this node is above y and below b; this is false. So X is a tree with the relations of T. The X-parent of the greatest element is ⊤ by convention. So every branch in X, and also ⊤, is the X-parent of at most one element. If b has the child r in X, then r is the greatest element of X inside b.

**Lemma 1.4 (maps).** Let D be a tree, and let f : D → T preserve the three kinds. Suppose:
- (m1) if y is the child of a branch b, then f(y) ≺ f(b);
- (m2) if c is a child of a node n, then f(c) is a branch of f(n);
- (m3) for every node n, f is strictly increasing on the children of n.

Then f(D) is closed, and f is an isomorphism of trees from D to f(D). If D is a closed subset of T, then f extends to an element of G.

*Proof. (m1) to (m3) are the relations between a point and its parent; the other relations follow.* By transitivity, y ≺ z implies f(y) ≺ f(z). Let y, z ∈ D be incomparable with youngest common ancestor n, y ≼ c and z ≼ c' for children c ≠ c' of n. Then f(c) and f(c') are different branches of f(n). So f(y) and f(z) are incomparable, and their meet is f(n). Hence f is injective, and y ≺ z if and only if f(y) ≺ f(z). (c1) holds by (m2). (c3) holds as shown. For (c2) let f(y) ≺ f(n). Then y ≺ n, so y ≼ c for a child c of n, and f(c) is the branch of f(n) with f(y) ≼ f(c). In case (K), f maps the k children of n to k different branches of f(n), so (c4) holds. By (m3), f preserves the order of the children. So f is an isomorphism.

*The extension.* Let D ⊆ T be closed, and let φ = f : D → D* = f(D). We extend D to a closed set D⁺. In case (∞), we add to every node with fewer than two children new branches after its children, until it has two. The order of the branches of a node is isomorphic to ℚ, so this is possible. Then in both cases we add one leaf inside every branch without a child. The result D⁺ is a tree, and the inclusion into T satisfies (m1) to (m3). So D⁺ is closed. We do the same for D*. So φ extends to an isomorphism φ⁺ : D⁺ → D*⁺ of trees. Let Λ be the set of the leaves of D⁺. The relations of A on Λ are determined by the tree D⁺: the meet of two leaves is their youngest common ancestor, and in case (K) the number of a branch is its position among the k children. So φ⁺ restricts to an isomorphism of finite substructures of A. By Lemma 1.1 it extends to some g ∈ G. Let n be a node of D⁺. It has two children, and each of them has a leaf of Λ inside it, since every branch of D⁺ has a child and every node of D⁺ has children. So n is the meet of two leaves of Λ, and g(n) = φ⁺(n). A child b of n contains a leaf of Λ, so g(b) = φ⁺(b). Hence g extends φ. ∎

The last part of Lemma 1.4 is called **(H)**: *an isomorphism of trees between finite closed sets extends to G.* The proof covers it, since such an isomorphism satisfies (m1) to (m3).

**Lemma 1.5 (E).** Let D ⊆ T be finite and closed. Let D̂ be a tree that contains D, such that D has the relations of D̂: the kinds, ≺, "c is a branch of n", and the order of the branches of a node (in case (K): their numbers). Then some map θ : D̂ → T fixes D, has a closed image, and is an isomorphism of trees onto its image.

*Proof. We embed D̂ anywhere, and then we move the image with (H).* As in Lemma 1.4, extend D̂ to a tree D̂⁺ in which every node has at least two children and every branch has a child. Remove the branches of D̂⁺, and join every node to the children of its branches. This gives a full tree. By Lemma 1.1, its leaf structure embeds into A. We map every node of D̂⁺ to the meet of the images of the leaves below it, and every branch to the branch that contains the images of the leaves inside it. This map satisfies (m1) to (m3). So D̂ has an isomorphism θ_0 onto a closed set. The restriction of θ_0 to D also satisfies (m1) to (m3), since the relations between a point of D and its D-parent hold in D̂. By Lemma 1.4, θ_0(D) is closed, and θ_0 : D → θ_0(D) is an isomorphism. By (H) some g ∈ G satisfies g(θ_0(y)) = y for y ∈ D. Let θ = g ∘ θ_0. ∎

*Insertions.* We use (E) for three operations on a closed set D. Let y ∈ D be a leaf or a node with D-parent b (a branch or ⊤).
- *New nodes directly above y.* Put a chain of new nodes between y and b. The new nodes have new branches, and the new branches that do not contain y have arbitrary trees inside.
- *New branch* (case (∞)). Add a new branch to a node of D, at any place in the order, with an arbitrary tree inside.
- *New content.* Put a tree inside a branch without a child.

The result contains D as in (E). We say that a new node of the first kind is on the *D-edge above* y.

**Lemma 1.6.**
1. Let E be finite and closed, and t ∈ T \ E. Then some π ∈ G_E moves t.
2. For finite closed X and Y: G_Y ⊆ G_X if and only if X ⊆ Y. So G_X determines X.
3. If g ∈ G and g(X) = X for a finite closed X, then g ∈ G_X.

*Proof.* (1) Let D = cl(E ∪ {t}). *Let t be a leaf.* By (E) there is a leaf t* ≠ t such that meet(t, t*) is on the D-edge above t. The map that sends t to t* and fixes D \ {t} satisfies (m1) to (m3). *Let t be a node.* E contains no branch of t by (c1), and it has elements in at most one branch of t by (c3). So D has at most one branch of t with an element inside. By (E) there is a node t* on the D-edge above t. In case (K), t lies in branch number s of t*. Here s is the number of the branch of t with an element of D inside, and s = 1 if there is none. Let f send t to t*. In case (K), f sends branch number i of t to branch number i of t*. In case (∞), f sends the only branch of t in D, if there is one, to the branch of t* that contains t. All other elements are fixed. If b is a branch of t with a child y in D, then y ≺ b ≺ t ≺ f(b). So (m1) to (m3) hold. *Let t be a branch* of the node n. If n ∉ E, then some π ∈ G_E moves n, and so it moves t. Let n ∈ E. By (c4) this is case (∞), and E has no element inside t by (c2). So D = E ∪ {t}, and t has no child in D. Send t to a new branch of n directly after t, and fix E. In all cases (H) gives π. (2) If X ⊆ Y, then G_Y ⊆ G_X. If t ∈ X \ Y, then (1) gives π ∈ G_Y \ G_X. (3) A tree is rigid. ∎

### 1.4 The hypothesis (EI_d)

𝔖_d is the set of the relevant imaginaries at level d ([11c] Def. 1.2). As in [18a], let

- **(EI_d)**: for every e ∈ 𝔖_d there is a finite closed X ⊆ T with G_e = G_X.

Theorem 6.3 proves it. By Lemma 1.6 (2), X is unique. It is the *code* X_e of e.

**Lemma 1.7.** Assume (EI_d).
1. X_{g(e)} = g(X_e) for g ∈ G and e ∈ 𝔖_d. Moreover y defines e if and only if X_e ⊆ X_y.
2. (D1) holds at level d: if y and e lie in one G-orbit of 𝔖_d and y defines e, then y = e.
3. Let I ⊆ 𝔖_d be a G-orbit. The map e ↦ X_e is a bijective G-map from I onto a G-orbit of closed sets. I has at least two elements if and only if X_e ≠ ∅.

*Proof.* The proof of [18a] Lemma 1.4 applies word by word. It uses only Lemma 1.3 of [18a], and Lemma 1.6 is the same statement. ∎

---

## 2. Generators

Let X be a non-empty finite closed set. A branch b ∈ X is *occupied* in X if X has an element inside b, and *empty* in X otherwise. A *generator* of X is a set γ ⊆ X of one of the following forms.

- *Leaf generator*: γ = {x} for a leaf x ∈ X.
- *Node generator*: γ consists of a node n ∈ X and all branches of n in X. The condition is: at most one branch of n is occupied in X, and in case (∞) no branch of n is empty in X. The generator is *free* if no branch of n is occupied in X, and *bound* if one is.
- *Branch generator* (case (∞) only): γ = {b} for a branch b that is empty in X. It is *single* if b is the only branch of its node in X, and *multiple* otherwise.

So in case (K) a node generator has 1 + k elements. In case (∞) a free node generator is {n}, and a bound one is a block {n, b}, where b is the only branch of n in X and b is occupied. The *top* of a leaf or node generator is x or n. Γ(X) is the set of the generators of X. Different generators are disjoint: in case (∞), a node with an empty branch in X has no node generator.

**Lemma 2.1.** For γ ∈ Γ(X), the set X \ γ is closed.

*Proof.* For a leaf this is clear. For a node generator, the remaining elements below n lie inside one branch of n, and no branch of n remains. So no condition (c1) to (c4) for the remaining elements asks for an element of γ. For a branch generator {b}, no element of X lies inside b. So no condition asks for b. ∎

The following lemma is the core of the proof. The proofs of extraction (Section 3) and of Theorem A (Section 6) both use it.

**Lemma 2.2 (choice of a generator).** Let X and Y be finite closed sets with X ⊄ Y. Then at least one of the following holds.
- (a) Some leaf generator {x} of X satisfies x ∉ Y.
- (b) Some free node generator of X has a node n ∉ Y.
- (c) Some bound node generator of X, with the node n and the occupied branch b, satisfies n ∉ Y, and all elements of Y below n lie inside b.
- (d) Some branch generator {b} of X satisfies b ∉ Y, and Y has no element inside b.
- (e) Some single branch generator {b} of X, with the node n, satisfies n, b ∉ Y, and all elements of Y below n lie inside b.

In case (K) one of (a), (b), (c) holds.

*Proof. We take a minimal element of X \ Y. In one case we go to a neighbour branch.* We often use: *(∗) if n ∉ Y is a node, then Y contains no branch of n, and the elements of Y below n lie inside one branch of n.* This follows from (c1) and (c3).

*Case (K).* X \ Y contains a leaf or a node by (c4). Let y be ≺-minimal among the leaves and nodes of X \ Y. If y is a leaf, (a) holds. Let y be a node. The leaves and nodes of X below y are in Y. By (∗) they lie inside one branch of y. So y gives a node generator. If it is free, (b) holds. If it is bound with the occupied branch b, then Y has an element inside b. By (∗) all elements of Y below y lie inside b, and (c) holds.

*Case (∞).* Let y be ≺-minimal in X \ Y. If y is a leaf, (a) holds. Let y be a node. If X contains a branch of y, then this branch is in Y by minimality, and y ∈ Y by (c1). This is false. So X contains no branch of y. Then y is a free node generator, and (b) holds. Let y = b be a branch of the node n. The elements of X inside b are in Y. If Y has no element inside b, then b is empty in X, and (d) holds. Suppose that Y has an element inside b. Then n ∉ Y, since otherwise b ∈ Y by (c2). By (∗) all elements of Y below n lie inside b.
- *b is the only branch of n in X.* If b is occupied in X, (c) holds. If b is empty in X, (e) holds.
- *X contains another branch c of n.* Y does not contain c, and it has no element inside c. Let z be ≺-minimal among the elements t of X with t ≼ c. Then z is ≺-minimal in X, and z ∉ Y. If z is a leaf, (a) holds. If z is a node, X has no element below z, and (b) holds. If z is a branch, it is empty in X, and Y has no element inside z, since z ≼ c. So (d) holds. ∎

**Corollary 2.3.** Every closed Y ⊊ X is contained in X \ γ for some γ ∈ Γ(X). In particular Γ(X) ≠ ∅ for X ≠ ∅.

*Proof.* In (a) to (d), Y ∩ γ = ∅; in (c) and (b) use (c1). In (e), b is empty in X and Y ⊆ X, so Y has no element inside b, and (d) holds too. ∎

*Positions.* Let I be a G-orbit of non-empty closed sets, and fix X_0 ∈ I. For X ∈ I there is a unique isomorphism θ_X : X_0 → X. For p ∈ X_0, let p(X) = θ_X(p). So p(g(X)) = g(p(X)). For γ ∈ Γ(X_0) let γ(X) = θ_X(γ). These are the generators of X. We write Γ = Γ(X_0).

*The parent of a generator.* For a leaf or node generator γ of X with top g, the *parent* π(γ) is the X-parent of g. It is a branch in X or ⊤. For a branch generator {b} with node n, the parent π(γ) is the branch of n in X directly before b. If b is the first branch of n in X, the parent is n. The parent is ⊤ or an element of X outside γ. For γ ∈ Γ, the position of π(γ(X)) does not depend on X ∈ I.

**Lemma 2.4.** Every non-empty U ⊆ Γ(X) contains some j such that no γ ∈ U has its parent in j.

*Proof.* *Suppose that U contains a branch generator at a node n.* Let j = {b} be the one of them that is last in the order of the branches of n. Suppose that π(γ) = b for some γ ∈ U. The branch b is empty in X, so γ is not a leaf or node generator. So γ = {b_1}, and b is directly before b_1 at n. This contradicts the choice of b. *Suppose that U contains no branch generator.* Let j ∈ U have a ≺-minimal top g. Suppose that π(γ) ∈ j for some γ ∈ U. Since π(γ) is a branch, j is a node generator, and π(γ) is a branch of its node g. So the top of γ is below g. This contradicts the choice of j. ∎

**Definition 2.5.** For γ ∈ Γ, two elements X, X' of I are *γ-equivalent* if X \ γ(X) = X' \ γ(X'). B(I) is the set of all u ∈ Lin_F I such that the sum of u over every γ-class is 0, for every γ ∈ Γ.

**Lemma 2.6.** BLin^eq_F(I) ⊆ B(I).

*Proof.* The relation of γ-equivalence is G-invariant. X \ γ(X) is closed. By Lemma 1.6 (1), some π ∈ G fixes it and moves an element of γ(X). By Lemma 1.6 (3), π(X) ≠ X. So γ-equivalence is not equality, and the class sums of every u ∈ BLin^eq_F(I) vanish for it. ∎

---

## 3. Extraction

### 3.1 Shifts

**Definition 3.1.** Let X be a non-empty closed set. A *shift* of X is a family (γ')_{γ ∈ Γ(X)}. Each γ' is a set of elements of T with a bijection γ → γ', y ↦ y', of the following form.
- *Leaf generator {x}.* x' is a leaf, and m = meet(x, x') satisfies m ≺ π(γ). The branch of m that contains x is before the branch that contains x'. In case (K) these are the branches number 1 and number 2 of m.
- *Node generator γ with node n.* n' is a node with n ≺ n' ≺ π(γ). In case (K), n lies in branch number s of n'. Here s is the number of the occupied branch if γ is bound, and s = 1 if γ is free. The bijection sends branch number i of n to branch number i of n'. In case (∞), if γ = {n, b} is bound, then b' is the branch of n' that contains n.
- *Branch generator {b} with node n.* b' is a branch of n with b' < b. If π(γ) is a branch, then π(γ) < b'.

For U ⊆ Γ(X), let X_U = (X \ ⋃U) ∪ ⋃{γ' : γ ∈ U}. The *cog* of the shift is c = Σ_{U ⊆ Γ(X)} (−1)^{|U|} X_U.

**Lemma 3.2.**
1. The set X_U is closed and lies in the orbit of X. The unique isomorphism X → X_U sends y ∈ ⋃U to y' and fixes the other elements.
2. If (γ') and (γ'') are shifts of X, some π ∈ G_X maps y' to y'' for every γ and every y ∈ γ. If (γ') is a shift of X and π ∈ G, then (π(γ')) is a shift of π(X).

*Proof.* (1) For y ∈ X let y_U be y or y'. We check (m1) to (m3) of Lemma 1.4. *(m1)* Let y be the child of a branch b in X. Then y_U ≺ b by Definition 3.1. If b_U ≠ b, then b is occupied, so b belongs to a bound node generator with a node n. The branch b_U is the branch of n' that contains n. So y_U ≺ b ≺ n ≺ b_U. *(m2) and (m3)* Let n ∈ X be a node. If n_U ≠ n, then all branches of n in X move with n, and the bijection preserves their order. If n_U = n, then a branch b of n moves only if {b} ∈ U is a branch generator. Then b' is a branch of n. It is before b and after the branch of n in X directly before b. So the order is preserved. By Lemma 1.4, X_U is closed, and y ↦ y_U is an isomorphism that extends to G.

(2) Insert the following elements into the tree X. For a leaf generator {x}: a new node directly above x, with x in its first branch and a new leaf in its second branch. For a node generator: a new node directly above n, such that n is in the branch required in Definition 3.1. For a branch generator {b}: a new branch directly before b. In case (K) every new node has k branches. In case (∞) it has only the branches that we named. Different generators use different places: a branch of X and ⊤ have at most one child, and only one place is directly before b. So this gives a tree X̂, and it depends only on X. A shift gives a map f : X̂ → T that fixes X and sends the new elements to the elements of Definition 3.1. It satisfies (m1) to (m3). For a second shift let f* be this map. By Lemma 1.4, f* ∘ f^(-1) is an isomorphism of closed sets that fixes X. (H) gives π. The second claim is clear, since Definition 3.1 is invariant under G. ∎

### 3.2 Families of copies

Let X ⊆ D be finite closed sets, X ≠ ∅. For every γ ∈ Γ(X) we define a *moved set* mov(γ) ⊆ D, a finite index set Λ_γ with signs ε : Λ_γ → {1, −1}, and for every λ ∈ Λ_γ a map y ↦ y_λ from mov(γ) to T. One index 0 ∈ Λ_γ has the sign + and the identity map.

*Notation.* For a node n ∈ D let c_1 < … < c_m be the branches of n in D, and let E_i be the set of the elements of D inside c_i. In case (K), m = k. In case (∞), m ≥ 0. The set E_i can be empty. All new elements come from insertions into D (Section 1.3). A *copy* of E_i in a new branch d is a new tree inside d that is isomorphic to E_i. The new nodes "directly above n" are on the D-edge above n.

**(F1) Leaf generator {x}.** mov = {x}. Insert a new node directly above x, with x in its first branch and a new leaf x' in its second branch. Λ = {0, 1}, with signs +, −. The index 1 sends x to x'.

**(F2) Bound node generator with node n and occupied branch b = c_s.** mov consists of n, all branches c_i, and all sets E_i with i ≠ s. The elements of E_s are not in mov. Insert a new node n' directly above n with branches d_1 < … < d_m, such that n lies in d_s. Put a copy of E_i in d_i for i ≠ s. Λ = {0, 1}, with signs +, −. The index 1 sends n to n', c_i to d_i, and E_i to its copy in d_i for i ≠ s.

**(F3) Free node generator with node n.** mov consists of n and all elements of D below n. Insert new nodes n ≺ q ≺ w_2 ≺ … ≺ w_m directly above n. If m ≤ 1, there is only the node q, and if m = 0, q has one branch, which contains n.
- For m ≥ 1, q has the branches d_1 < … < d_m, and n lies in d_1. Put a copy E_i' of E_i in d_i for i ≥ 2.
- For 2 ≤ i ≤ m, w_i has m branches, and q lies in the i-th branch of w_i. So do n and w_2, …, w_{i−1}. For l ≠ i put a copy F^i_l of E_l in the l-th branch of w_i.

The indices, the signs and the maps are the following. In every row, c_l goes to the l-th branch of the image of n.

| index | sign | n | E_1 | E_i (i ≥ 2) |
|---|---|---|---|---|
| 0 | + | n | E_1 | E_i |
| 1 | − | q | E_1 | E_i' |
| (i, 0), 2 ≤ i ≤ m | − | w_i | F^i_1 | E_i; and E_l goes to F^i_l for l ≠ i |
| (i, 1), 2 ≤ i ≤ m | + | w_i | F^i_1 | E_i'; and E_l goes to F^i_l for l ≠ i |

So Λ has 2m elements for m ≥ 1, and 2 elements for m = 0.

**(F4) Multiple branch generator {b}, b = c_s a branch of n.** mov = {b} ∪ E_s. Insert a new branch b' of n directly before b, with a copy E_s' of E_s inside. Λ = {0, 1}, with signs +, −. The index 1 sends b to b' and E_s to E_s'.

**(F5) Single branch generator {b}, b = c_s a branch of n.** mov consists of n and all elements of D below n. Insert a new branch b' of n directly before b, with a copy E_s' of E_s inside. Insert a new node w directly above n with branches d_1 < … < d_m, such that n lies in d_s. For i ≠ s put a copy E_i° of E_i in d_i.

| index | sign | n | b | E_s | c_i, i ≠ s | E_i, i ≠ s |
|---|---|---|---|---|---|---|
| 0 | + | n | b | E_s | c_i | E_i |
| 1 | − | n | b' | E_s' | c_i | E_i |
| 2 | − | w | d_s | E_s | d_i | E_i° |
| 3 | + | w | d_s | E_s' | d_i | E_i° |

(F1) and (F3) occur in both cases, and so does (F2). (F4) and (F5) occur only in case (∞).

**Lemma 3.3.**
1. If γ ≠ δ are generators of X, then mov(γ) ∩ mov(δ) = ∅.
2. All insertions for all generators together give one tree D̂ ⊇ D. By (E) it is realised over D.

*Proof.* (1) For y ∈ D let α(y) be the least element t of X ∪ {⊤} with y ≼ t. We compute α on mov(γ). For (F1), α(x) = x. For (F4), b is empty in X, so α(y) = b for all y ∈ mov(γ). For (F2), (F3), (F5), let n be the node. All elements of mov(γ) are n, branches of n, or elements of sets E_i that contain no element of X. So for y ∈ mov(γ), α(y) is n or a branch of n. Suppose that y ∈ mov(γ) ∩ mov(δ) and γ ≠ δ. If α(y) is a leaf, then γ and δ are leaf generators with the same leaf, and this is false. So γ and δ belong to the same node n: it is α(y), or α(y) is a branch of it. A node has at most one node generator. In case (∞), a node with a node generator has no empty branch in X. So γ and δ are different branch generators at n. Then both are multiple, and by (F4) α(y) is the branch of γ and also the branch of δ. This is false. (2) The places of the insertions are the D-edge above the top of a leaf or node generator, the D-edge above n for (F5), and the place directly before b for (F4) and (F5). A node with a single branch generator has no node generator. So different generators use different places. ∎

*The copies D_λ.* Let Λ(X) be the product of the sets Λ_γ, γ ∈ Γ(X). Let λ = (λ_γ) ∈ Λ(X), and ε(λ) = Π_γ ε(λ_γ). For y ∈ mov(γ) let y_λ be the image of y for the index λ_γ. For y in no moved set let y_λ = y.

**Lemma 3.4.** For every λ ∈ Λ(X), some g_λ ∈ G satisfies g_λ(y) = y_λ for every y ∈ D.

*Proof. We check (m1) to (m3) for y ↦ y_λ on the tree D.* Let y ∈ D have the D-parent z.

*(i) y and z are in one moved set mov(γ).* The index 0 is clear. If z is a node and y a branch of it, the definitions say that y_λ is a branch of z_λ. In (F2) and (F3), the branches keep their order, and in case (K) their number. In (F5) this also holds: for the index 1, b' is directly before b, and for the indices 2 and 3 it is clear. Let z be a branch c_i, and let y be the greatest element of E_i. We must show y_λ ≺ z_λ. If neither c_i nor E_i moves, or if E_i goes to a copy inside the image of c_i, this is clear. The other cases are:
- (F3), index 1, i = 1: E_1 is inside c_1 ≺ n ≺ d_1.
- (F3), index (i, 0): E_i is inside c_i ≺ n, and n lies in the i-th branch of w_i.
- (F3), index (i, 1): E_i' is inside d_i ≺ q, and q lies in the i-th branch of w_i.
- (F5), index 2: E_s is inside b ≺ n ≺ d_s.
- (F5), index 3: E_s' is inside b' ≺ n ≺ d_s.

If y and z are both in E_i, the relation holds, since E_i goes to itself or to a copy.

*(ii) y ∈ mov(γ) and z ∉ mov(γ).* Then y is the top of a leaf or node generator, or y is the node n in (F5), or y is the branch b in (F4). In the first two cases z is a branch or ⊤, and y_λ is y, or a new node on the D-edge above y, or a new leaf in a branch of such a node. So y_λ ≺ z. If z is also in a moved set mov(δ), then z is the occupied branch of a generator δ in (F2), since in all other moved sets a branch lies together with all elements of D inside it. Let n_δ be its node. Then z_λ is z or the branch of n_δ' that contains n_δ. In both cases y_λ ≺ z ≼ z_λ. In the last case (F4), z = n. The node n is in no moved set: the only moved sets that contain n are those of the generators of (F2), (F3), (F5) at n, since n ∈ X, and X contains an empty branch of n and another branch of n. So z_λ = n, and y_λ is b or b'.

*(iii) y is in no moved set and z ∈ mov(δ).* As in (ii), z is the occupied branch of δ in (F2), and y_λ = y ≺ z ≼ z_λ.

*(iv) y and z are in no moved set.* Then nothing moves.

*(m3) at a node n that is in no moved set.* The branches of n in D that move are the branches b of (F4). Each goes to itself or to the new branch directly before it. So the order is preserved.

By Lemma 1.4 the map extends to some g_λ ∈ G. ∎

**Lemma 3.5 (killing).** Let Y ⊆ D be closed with X ⊄ Y. Then there are γ ∈ Γ(X) and a fixed-point-free involution τ of Λ_γ such that ε(τ(λ)) = −ε(λ), and y_{τ(λ)} = y_λ for all λ ∈ Λ_γ and all y ∈ Y ∩ mov(γ).

*Proof. We take the generator of Lemma 2.2.*
- *(a).* Use (F1). Y ∩ mov(γ) = ∅, and τ exchanges 0 and 1.
- *(c).* Use (F2). Y contains neither n nor a branch of n, and it has no element inside c_i for i ≠ s. So Y ∩ mov(γ) = ∅, and τ exchanges 0 and 1.
- *(b).* Use (F3). By (∗) in the proof of Lemma 2.2, Y contains neither n nor a branch of n, and Y ∩ mov(γ) ⊆ E_i for one i, or it is empty. If m ≤ 1, or if i = 1, or if Y ∩ mov(γ) = ∅, let τ exchange 0 and 1, and (l, 0) and (l, 1) for every l ≥ 2. The indices 0 and 1 are the identity on E_1. The indices (l, 0) and (l, 1) both send E_1 to F^l_1. Let i ≥ 2. Let τ exchange 0 and (i, 0), 1 and (i, 1), and (l, 0) and (l, 1) for l ≥ 2, l ≠ i. On E_i, the indices 0 and (i, 0) are the identity, the indices 1 and (i, 1) are the map to E_i', and (l, 0) and (l, 1) are the map to F^l_i. The signs are opposite in each pair.
- *(d), {b} is multiple.* Use (F4). Y ∩ mov(γ) = ∅.
- *(d), {b} is single.* Use (F5). Y ∩ mov(γ) contains neither b nor an element of E_s. Let τ exchange 0 and 1, and 2 and 3. The two indices of a pair differ only on {b} ∪ E_s.
- *(e).* Use (F5). Y ∩ mov(γ) ⊆ E_s. Let τ exchange 0 and 2, and 1 and 3. On E_s, the indices 0 and 2 are the identity, and 1 and 3 are the map to E_s'. The signs are opposite in each pair. ∎

**Proposition 3.6.** Let I be a G-orbit of non-empty finite closed sets, X ∈ I, and let c be the cog of a shift of X.
1. For every finite set 𝒴 of finite closed sets, there are P ∈ F[G] and h ∈ G_X with h(P(X)) = c and P(Y) = 0 for every Y ∈ 𝒴 with X ⊄ Y.
2. Assume (EI_d), and let I be the orbit of the codes of a relevant orbit at level d. Then c is intrinsically extractable at X. (We identify an element e of the relevant orbit with its code X_e.)

*Proof.* (1) Let D be the closure of the union of X and the sets Y ∈ 𝒴. Let P = Σ_{λ ∈ Λ(X)} ε(λ) g_λ.

*P kills Y.* Let X ⊄ Y, and take γ and τ from Lemma 3.5. Apply τ to the coordinate λ_γ. This is a fixed-point-free involution of Λ(X) that changes the sign. By Lemma 3.3 (1), y_λ depends on λ_γ only for y ∈ mov(γ). So g_λ(Y) does not change. The terms of P(Y) cancel in pairs.

*P(X).* We compute X ∩ mov(γ). It is γ in (F1) to (F4), since b is empty in X in (F4), and in (F2) and (F3) the sets E_i in mov(γ) contain no element of X. In (F5) it is {n, b}. In (F3), the indices (i, 0) and (i, 1) agree on X ∩ mov(γ), since they send n to w_i and c_l to the l-th branch of w_i. In (F5), the indices 2 and 3 agree on {n, b}. So the terms of P(X) cancel for all λ with some coordinate λ_γ ∉ {0, 1}: take the first such γ in a fixed order, and exchange the two indices. There remain the λ with λ_γ ∈ {0, 1} for all γ. They correspond to the sets U = {γ : λ_γ = 1}, and ε(λ) = (−1)^{|U|}. The index 1 sends γ to a set γ', and in (F5) it fixes n. The family (γ') is a shift of X: the D-edge above the top of γ is contained in the part of T between the top and π(γ); the new branch directly before b in D is after the branch of n in X directly before b; and the numbers of the branches are those of Definition 3.1. So P(X) = Σ_U (−1)^{|U|} X_U is the cog of this shift. By Lemma 3.2 (2), some h ∈ G_X maps it to c.

(2) The proof of [18a] Proposition 3.5 (2) applies word by word, with Lemma 1.7 in place of [18a] Lemma 1.4. ∎

The coefficients of P are 1 and −1. So the characteristic of F has no influence, and characteristic 2 is included. All moves are defined together over one finite set D. So there is no order of moves to check.

*Special cases that the construction includes.*
- *Content in no branch or in one branch of a free node.* In case (K) some of the sets E_i are empty, and nothing changes. In case (∞) m can be 0 or 1. Then (F3) has the two terms n and q.
- *Chains of blocks.* Let n_1 ≺ b_2 ≺ n_2 with blocks {n_1, b_1} and {n_2, b_2}, and let n_1 be the child of b_2 in D. Then n_1' is between n_1 and b_2, and n_2' is above n_2, with n_2 in b_2'. So n_1' ≺ b_2 ≺ n_2 ≺ b_2'. This is (ii) in the proof of Lemma 3.4.
- *The greatest element of X.* Its X-parent is ⊤. The D-edge above it ends at a branch of D or at ⊤. Nothing changes.
- *Elements of D between two elements of X.* They are in no moved set, and nothing below them moves above them.

---

## 4. Spanning

**Lemma 4.1 (common shifts).** Let S ⊆ I be a finite set, and let Y be a finite closed set that contains every X ∈ S. There are shifts (γ'_X)_{γ ∈ Γ(X)}, one for each X ∈ S, with the following property. For γ ∈ Γ and X_1, X_2 ∈ S such that γ(X_1) and γ(X_2) have the same parent, γ(X_1)' = γ(X_2)', and the bijections send p(X_1) and p(X_2) to the same element for every p ∈ γ.

*Proof. We put the new element directly next to the parent, above or before all other elements of Y.* We choose the following elements with (E).
- Let a be a branch in Y or ⊤, with a child r(a) in Y. Choose a leaf ℓ(a) such that meet(r(a), ℓ(a)) ≺ a, r(a) is in the first branch and ℓ(a) is in the second branch of this meet. In case (K) these are the branches number 1 and 2. For s ∈ {1, …, k} in case (K), choose a node q_s(a) such that r(a) ≺ q_s(a) ≺ a, and r(a) is in branch number s of q_s(a). In case (∞), choose one node q(a) with r(a) ≺ q(a) ≺ a.
- In case (∞), let a be a node in Y, or a branch in Y of a node n. If a is a node, let β(a) be a branch of a before all branches of a in Y. If a is a branch, let β(a) be a branch of n after a and before all branches of n in Y that are after a.

Let X ∈ S and γ ∈ Γ(X) with a = π(γ). *Let γ be a leaf or node generator with top g.* Then g ∈ Y and g ≺ a, so g ≼ r(a). A leaf x goes to ℓ(a). A node n goes to q_s(a) with the number s of Definition 3.1 in case (K), and to q(a) in case (∞). The branches go as in Definition 3.1. The conditions hold: g and r(a) are in one branch of the new node, since g ≼ r(a), and the new node is below a. *Let γ = {b} be a branch generator.* Then b goes to β(a). Since b ∈ Y, β(a) is before b, and it is after a if a is a branch. So we have a shift of X. The image of p(X) for p ∈ γ depends only on p and on π(γ(X)). ∎

**Proposition 4.2 (spanning).** Let u ∈ B(I) with support S. Take shifts as in Lemma 4.1, and let c(X) be the cog of the shift of X ∈ S. Then

  u = Σ_{X ∈ S} u(X) c(X).   (4.1)

*Proof. For every U ≠ ∅, some j ∈ U is not a parent, and X_U does not depend on j(X).* For U ⊆ Γ and X ∈ S, let X_U be the set of Definition 3.1 for the generators γ(X), γ ∈ U. Then

  Σ_X u(X) c(X) − u = Σ_{∅ ≠ U ⊆ Γ} (−1)^{|U|} Σ_{X ∈ S} u(X) X_U.

Fix U ≠ ∅, and take j ∈ U as in Lemma 2.4. *Claim: if X_1, X_2 ∈ S are j-equivalent, then (X_1)_U = (X_2)_U.* Let Z = X_1 \ j(X_1) = X_2 \ j(X_2). The isomorphisms X_0 → X_i restrict to isomorphisms X_0 \ j → Z of closed sets. A tree is rigid, so the two restrictions are equal. So p(X_1) = p(X_2) for every p ∈ X_0 \ j. In particular X_1 and X_2 agree at the positions outside ⋃U. Let γ ∈ U. The parent of γ is ⊤ or an element of X_0 \ j. So γ(X_1) and γ(X_2) have the same parent. By Lemma 4.1, γ(X_1)' = γ(X_2)'. This includes γ = j. The claim follows.

Hence X ↦ X_U is constant on the intersection of S with every j-class. The sum of u over every j-class is 0. So Σ_{X ∈ S} u(X) X_U = 0. ∎

By Lemma 3.2 (1), all sets X_U lie in I. So (4.1) is an identity in Lin_F I.

---

## 5. The theorem under (EI_d)

**Theorem 5.1.** Let d ≥ 0, let F be a field, and assume (EI_d).
1. BLin^eq_F(I) = Cog^ex_F(I) for every relevant imaginary orbit I at level d with at least two elements. This space is the span of the cogs of the shifts of the codes of the elements of I.
2. W = W^eq for every equivariant subspace W ⊆ Lin_F binom(A, d).

*Proof.* (1) By Lemma 1.7 (3), we may assume that I is a G-orbit of non-empty finite closed sets. Let C(I) be the span of the cogs of all shifts of all X ∈ I. Then

  C(I) ⊆ Cog^ex_F(I) ⊆ BLin^eq_F(I) ⊆ B(I) ⊆ C(I).

The four inclusions are Proposition 3.6 (2), [11c] Lemma 3.2 (2), Lemma 2.6 and Proposition 4.2. (2) We use [11c] Corollary 3.6. Its setting is [11c] Setting 1.1, which holds by Lemma 1.1. Its first hypothesis is (D1) for all relevant imaginary orbits; this is Lemma 1.7 (2). Its second hypothesis is (1). It does not assume the Ramsey property ([11c] Rem. 3.8; [18a-c] §5.1). ∎

**Remark 5.2 (real orbits).** Let X = cl(a) for a tuple a of leaves. Every node of X has at least two occupied branches, and in case (∞) every branch in X is occupied. So the generators are the leaves of a. The cog of a shift is Σ_K (−1)^{|K|} (a|b)_K, as in [18a] Remark 5.2.

---

## 6. Open subgroups

**Lemma 6.1.** Let X and Y be finite closed sets with X ⊄ Y.
1. If (a), (b), (c) or (d) of Lemma 2.2 holds with the generator γ, then γ ⊄ cl(Y ∪ (X \ γ)).
2. If (e) holds with the node n and the branch b, then X \ {n, b} is closed, and n ∉ cl(Y ∪ (X \ {n, b})).

*Proof.* We use (cl) of Section 1.3. (1) Let S = Y ∪ (X \ γ). (a) x ∉ S, so x ∉ cl(S). (b), (c) n ∉ S. By (c1), Y contains no branch of n, and X \ γ contains no branch of n. The elements of S below n lie inside one branch of n: for (b), X has no leaf and no node below n, so they are elements of Y, and we use (c3); for (c), all of them lie inside b. So n ∉ cl(S). (d) b ∉ S, and S has no element inside b. This is case (∞), so b ∉ cl(S). (2) X \ {b} is closed, and {n} is a free node generator of it. So X \ {n, b} is closed. It has no element below n. The elements of Y below n lie inside b, and Y contains neither n nor a branch of n. So n ∉ cl(S). ∎

**Lemma 6.2 (invariant relations).** Let X be a non-empty finite closed set.
1. Let γ ∈ Γ(X), Z = X \ γ, and let Ω be the G_Z-orbit of γ. Then G_Z acts primitively on Ω: the only G_Z-invariant equivalence relations on Ω are equality and Ω × Ω.
2. Let {b} be a single branch generator of X with node n, Z = X \ {n, b}, and let Ω be the G_Z-orbit of (n, b). The G_Z-invariant equivalence relations on Ω are equality, "same node", and Ω × Ω.

*Proof. We use (H) to find the orbits, and (E) to find a third element.* Let ≡ be a G_Z-invariant equivalence relation on Ω other than equality.

(1) *Leaf generator or free node generator.* Let a be the parent of γ. Z has no element inside a, since the top of γ is the only child of a in X, and X has no leaf or node below it. By (H), Ω corresponds to the set of all leaves inside a, or of all nodes inside a. Let w ≡ w' with w ≠ w', and let u_1, u_2 ∈ Ω. *We find e ∈ Ω such that (u_1, e) and (u_2, e) are in the G_Z-orbit of (w, w') or both in the orbit of (w', w).* Then u_1 ≡ e ≡ u_2.
- *w and w' are incomparable.* Let c and c' be the branches of meet(w, w') that contain w and w'. By (E) there is a node m inside a and above u_1 and u_2, with u_1 and u_2 in one branch d of m, and there is an element e of the same kind as w' in another branch d' of m. In case (K) we give d and d' the numbers of c and c'. In case (∞) we choose d < d' if and only if c < c'. The closure of Z ∪ {w, w'} adds only meet(w, w') and branches of the nodes. So by (H), (u_i, e) is in the orbit of (w, w').
- *w and w' are nodes, and one is above the other.* We may assume w ≺ w'. By (E) there is a node e inside a, above u_1 and u_2, such that u_1 and u_2 lie in one branch d of e. In case (K), d has the number of the branch of w' that contains w. By (H), (u_i, e) is in the orbit of (w, w').

*Bound node generator with occupied branch b.* Let y be the child of b in X, and let a be the parent of γ. By (H), Ω corresponds to the set of the nodes w with y ≺ w ≺ a. In case (K), y also lies in branch number s of w, where s is the number of b. Ω is a chain. Let w ≺ w' in Ω. The branch of w' that contains w also contains y. So in case (K) it has the number s. Hence by (H) the pairs w ≺ w' in Ω form one orbit, and ≡ is Ω × Ω.

*Branch generator.* By (H), Ω is the set of the branches of n that lie strictly between the two neighbours of b in the order of the branches of n in X (or on the given side, if there is only one neighbour or none). The pairs b_1 < b_2 in Ω form one orbit by (H). So ≡ is Ω × Ω.

(2) Let a be the X-parent of n. By (H), Ω is the set of the pairs (w, c) of a node w inside a and a branch c of w. If ≡ is contained in "same node", then ≡ contains a pair (w, c) ≡ (w, c') with c < c'. By (H) such pairs form one G_Z-orbit. So ≡ is "same node". Otherwise let (w, c) ≡ (w_1, c_1) with w ≠ w_1. By symmetry we may assume that w_1 is not above w. Then the closure of Z ∪ {w, c, w_1, c_1} has no element inside c_1, and no element below w_1 except c_1. Let c_2 be another branch of w_1. By (H), some element of G_Z fixes w, c and w_1 and sends c_1 to c_2. So (w_1, c_2) ≡ (w, c) ≡ (w_1, c_1). As before, ≡ contains "same node". So ≡ comes from an invariant equivalence relation on the set of the nodes inside a. It is not equality on this set. By (1) for the free node generator {n} of X \ {b}, it is the full relation. So ≡ is Ω × Ω. ∎

**Theorem 6.3 (Theorem A).** Let K be an open subgroup of G. Then K = G_X for a unique finite closed X ⊆ T.

*Proof. We take a smallest closed X with G_X ⊆ K, and we show that K fixes X.* K contains G_Λ for a finite set Λ of leaves, and G_Λ = G_{cl(Λ)}. So there is a finite closed X with G_X ⊆ K. Choose one with |X| minimal. We show that k(X) = X for every k ∈ K. Then K ⊆ G_X by Lemma 1.6 (3), and K = G_X. Uniqueness is Lemma 1.6 (2).

Suppose that k ∈ K and Y = k(X) ≠ X. Then G_Y = k G_X k^(-1) ⊆ K. Since |Y| = |X|, X ⊄ Y. So X ≠ ∅, and Lemma 2.2 applies to X and Y.

*First case: (a), (b), (c) or (d) holds with the generator γ.* Let Z = X \ γ. By Lemma 6.1 (1) and Lemma 1.6 (1), some π ∈ G_{Y ∪ Z} moves an element of γ. By rigidity, π(γ) ≠ γ. Moreover π ∈ G_Y ⊆ K, and π ∈ G_Z. The stabiliser of γ in G_Z is G_X, and G_X ⊆ K ∩ G_Z. So the orbit of γ under K ∩ G_Z is a class of a G_Z-invariant equivalence relation on Ω = G_Z·γ. It contains γ and π(γ). By Lemma 6.2 (1) it is Ω. So K ∩ G_Z is transitive on Ω, and it contains the stabiliser of γ in G_Z. Hence K ∩ G_Z = G_Z, and G_Z ⊆ K. But Z is closed and |Z| < |X|. This contradicts the choice of X.

*Second case: (e) holds with n and b.* Let Z = X \ {n, b}. By Lemma 6.1 (2) and Lemma 1.6 (1), some π ∈ G_{Y ∪ Z} moves n. As before, π ∈ K ∩ G_Z. The orbit of (n, b) under K ∩ G_Z is a class of a G_Z-invariant equivalence relation on Ω = G_Z·(n, b). It contains two pairs with different nodes. By Lemma 6.2 (2) it is Ω. So G_Z ⊆ K as before. This is the same contradiction. ∎

**Theorem 6.4 (Theorem B).** (EI_d) holds for every d. Hence, for every d ≥ 0 and every field F, BLin^eq_F(I) = Cog^ex_F(I) for every relevant imaginary orbit I at level d with at least two elements, and W = W^eq for every equivariant subspace W ⊆ Lin_F binom(A, d).

*Proof.* For e ∈ 𝔖_d, the group G_e contains the stabiliser of a d-tuple of leaves, so it is open. Theorem 6.3 gives (EI_d). Apply Theorem 5.1. ∎

**Remark 6.5 (all imaginaries).** The stabiliser of an imaginary of A is an open subgroup of G. By Theorem 6.3, every imaginary of A_k and of A_∞ is interdefinable with a unique finite closed set. This is the analogue of [18a-c] R1.

---

## 7. Lists for small d

### 7.1 The case k = 2

A_2 is the structure of [18a] (Remark 1.3 (b)). A closed set in the sense of this report is a closed set of [18a] together with the two branches of each of its nodes. The generators agree: "one-sided" is "bound", and "empty" is "free". [18a] has a free map σ for the leaves and the empty nodes. This report uses σ = left. (F3) with m = 2 has the four terms

  [n; E_1, E_2] − [q; E_1, E_2'] − [w_2; F_1, E_2] + [w_2; F_1, E_2'].

Here [w; A_1, A_2] is the copy with n at w and A_i in branch i. In [18a] Section 3.2, these are the terms for V = ∅, {ρ_n}, {λ_n}, {λ_n, ρ_n}, with q = q_n and w_2 = r_n. So the proof of Section 3 is the proof of [18a] for k = 2. The proof of Lemma 6.2 (1) is shorter than Step 2 of [18a] Theorem 6.1. It needs no list of the orbits of pairs.

### 7.2 The number of orbits

Let the *level* of an orbit of closed sets be the least number of leaves of a set Λ with X ⊆ cl(Λ). An orbit is relevant at level d if and only if its level is at most d. (Every tuple of at most d leaves extends to a d-tuple.) The level of a tree is computed from the root: a leaf has level 1; a node has the sum of the levels of its branches, plus the number of the missing branches up to two. An occupied branch has the level of its content. An empty branch has level 0 in case (K), and it counts as missing. In case (∞) an empty branch has level 1. So the numbers are (COMPUTED by `count`, and by hand for level ≤ 3):

| | level 1 | level 2 | level 3 | level 4 | relevant orbits with at least 2 elements at d = 1, 2, 3, 4 |
|---|---|---|---|---|---|
| k = 2 | 1 | 4 | 16 | 80 | 1, 5, 21, 101 |
| k = 3 | 1 | 7 | 64 | 744 | 1, 8, 72, 816 |
| (∞) | 1 | 7 | 43 | 364 | 1, 8, 51, 415 |

The numbers for k = 2 agree with [18a-c] §6.5. *By hand for k = 3, level 3:* one occupied branch with content of level 2 gives 3·7 = 21; two occupied branches with levels 1 and 2 give 3·2·7 = 42; three occupied branches give 1. The sum is 64. *By hand for (∞), level 3:* a branch of level 1 is empty or contains a leaf (2 types), and a branch of level 2 has 7 types. One branch gives 7, two branches give 2·2·7 = 28, three branches give 2·2·2 = 8. The sum is 43.

### 7.3 Case (K), k = 3, d = 2 and d = 3

We list the leaves and nodes only.

*d = 2.* There are 3 orbits of increasing pairs x < y, one for each pair of numbers i < j. Let n = meet(x, y). Each cl({x, y}) has 7 closed subsets: ∅, {x}, {y}, {n}, {x, n}, {y, n}, {x, y, n}. The 8 orbits with at least two elements are: the leaves; the nodes; (x, n) with x in branch i of n (i = 1, 2, 3); the pairs with numbers (i, j) (3 orbits).

*d = 3.* There are 19 orbits of increasing triples.
- *One node.* x, y, z are in the branches 1, 2, 3 of one node n. This is 1 orbit. There are 12 closed subsets: ∅, {x}, {y}, {z}, and {n} ∪ S for S ⊆ {x, y, z}.
- *Two nodes.* Two leaves have the meet n, with numbers i < j (3 choices). The third leaf z is outside, and m = meet(n, z). The branches of m that contain n and z are different (6 choices). This gives 18 orbits. Let x, y be the leaves below n. There are 22 closed subsets: 8 without m, namely the 7 closed subsets of {x, y, n}, and {z}; and 14 with m, namely {m} ∪ S ∪ S' with S a closed subset of {x, y, n} and S' ⊆ {z}.

### 7.4 Case (∞), d = 2

There is one orbit of increasing pairs x < y. Let n = meet(x, y), and let b < c be the branches of n that contain x and y. cl({x, y}) = {x, y, n, b, c} has 12 closed subsets: ∅, {x}, {y}, {n}, {n, b}, {n, c}, {n, b, c}, {n, b, x}, {n, c, y}, {n, b, c, x}, {n, b, c, y}, {n, b, c, x, y}. The sets {x} and {y} are in one orbit, and so are {n, b} and {n, c}, and {n, b, x} and {n, c, y}. So there are 8 orbits with at least two elements. In the table, a prime is the new element of a shift.

| X | generators | family | cog |
|---|---|---|---|
| {x} | leaf x | (F1) | x − x' |
| {n} | free node n | (F3) | n − n' |
| {n, b} | single branch b | (F5) | (n, b) − (n, b') |
| {n, b, c}, both empty | multiple branches b, c | (F4), (F4) | (b, c) − (b', c) − (b, c') + (b', c') |
| {n, b, x} | leaf x; block {n, b} | (F1), (F2) | (x, n) − (x', n) − (x, n') + (x', n') |
| {n, b, c, x}, c empty | leaf x; multiple branch c | (F1), (F4) | (x, c) − (x', c) − (x, c') + (x', c') |
| {n, b, c, y}, b empty | leaf y; multiple branch b | (F1), (F4) | (b, y) − (b', y) − (b, y') + (b', y') |
| {n, b, c, x, y} | leaves x, y | (F1), (F1) | (x, y) − (x', y) − (x, y') + (x', y') |

In the fourth row b' < b < c' < c. In the fifth row (x, n) is a name for {n, b, x}, since x and n determine b.

---

## 8. Two examples by hand

### 8.1 k = 3, d = 2: the nodes

This is the case that row 62 of [12] and [12d] Remark 4.4 leave open. X consists of a node n and its three branches. We write n for X. The only generator is free. B(I) is the set of all u with sum 0. The cog is n − q, where n lies in branch 1 of q.

*Extraction.* Let D contain n and three leaves x_1, x_2, x_3 in the branches 1, 2, 3 of n. The new nodes are n ≺ q ≺ w_2 ≺ w_3, with n in branch 1 of q, q in branch 2 of w_2, and w_2 in branch 3 of w_3. The new leaves are x_2', x_3' in the branches 2, 3 of q; f_1, f_3 in the branches 1, 3 of w_2; h_1, h_2 in the branches 1, 2 of w_3. The six copies of D are the rows of this table.

| index | sign | n | x_1 | x_2 | x_3 |
|---|---|---|---|---|---|
| 0 | + | n | x_1 | x_2 | x_3 |
| 1 | − | q | x_1 | x_2' | x_3' |
| (2, 0) | − | w_2 | f_1 | x_2 | f_3 |
| (2, 1) | + | w_2 | f_1 | x_2' | f_3 |
| (3, 0) | − | w_3 | h_1 | h_2 | x_3 |
| (3, 1) | + | w_3 | h_1 | h_2 | x_3' |

Every row has the correct tree. For example, in the row (3, 1), x_3' is below q ≺ w_2, so it is in branch 3 of w_3. The signed sums of the columns are: n − q; x_1 − x_1 − f_1 + f_1 − h_1 + h_1 = 0; x_2 − x_2' − x_2 + x_2' − h_2 + h_2 = 0; x_3 − x_3' − f_3 + f_3 − x_3 + x_3' = 0. The only other closed subset of D without n is ∅. Its signed sum is 0. Two leaves together define n, so P need not kill a set that contains two of the x_i. So P(n) = n − q, and P kills x_1, x_2 and x_3.

*A larger D.* A leaf o of D outside n does not move. A closed Y ⊆ D without n, for example {x_2, o, m} with m = meet(n, o) and its branches, meets mov(γ) in {x_2}. So P kills it by the third column.

*Spanning.* Let u have the support S and sum 0. Choose one node q* above a closed set Y that contains all n ∈ S, with the greatest element of Y in branch 1 of q*. Then every n − q* is a cog, and u = Σ u(n)(n − q*).

*Comparison.* The sketch in [12d] Remark 4.4 uses a product of three moves and gives n − n_3. I did not check it. The family here has 2k terms.

### 8.2 Case (∞), d = 2: the branches

X = {n, b}, where b is a branch of n. Its generator is the single branch {b}. B(I) is the set of all u such that Σ_b u(n, b) = 0 for every node n. The cog is (n, b) − (n, b') with b' < b.

*Extraction.* Let D = {n, b, c, x, y} with leaves x ∈ b and y ∈ c, and b < c. The new elements are: a branch b' < b of n with a leaf x' inside; a node w above n; the branch d of w that contains n; and a branch c° > d of w with a leaf y° inside. The four copies of D are the rows of this table.

| index | sign | n | b | x | c | y |
|---|---|---|---|---|---|---|
| 0 | + | n | b | x | c | y |
| 1 | − | n | b' | x' | c | y |
| 2 | − | w | d | x | c° | y° |
| 3 | + | w | d | x' | c° | y° |

In the rows 2 and 3, x and x' are inside d, since n is inside d. The closed subsets of D that do not contain X are ∅, {x}, {y}, {n}, {n, c} and {n, c, y}. The signed sums are 0 for each of them. For {x}: x − x' − x + x' = 0. For {n, c, y}: the rows 0 and 1 agree, and the rows 2 and 3 agree. For X: (n, b) − (n, b') − (w, d) + (w, d) = (n, b) − (n, b').

*The node n must move.* Let P = Σ_g a_g g be an operator in which every g fixes n. Suppose that P(x) = 0. The map from the leaves below n to the branches of n is a G_n-map. It sends x to b. So P(b) = 0, and P(n, b) = 0. So no operator over G_n can extract (n, b) − (n, b') and kill x. The rows 2 and 3 are necessary in this sense.

*Spanning.* Let u ∈ B(I) have the support S, and let Y be the closure of ⋃S. For every node n in Y let β(n) be a branch of n before all branches of n in Y. Then u = Σ u(n, b) ((n, b) − (n, β(n))), since Σ_b u(n, b) = 0 for every n.

*Theorem 6.3 for K ⊇ G_X.* Suppose that K contains an element k with k(X) = {n_1, b_1} and n_1 inside b. Then n ∉ k(X), and k(X) ∪ {n} defines b by (c2). So the argument of [18a], which fixes k(X) and Z = {n} and moves b, does not work. This is (e) of Lemma 2.2. The proof removes n and b together. Some π ∈ G_{k(X)} moves n. By Lemma 6.2 (2), K = G.

---

## 9. Does it prove too much?

### 9.1 No order

Let k ≥ 2 or (∞), and let G⁻ = Aut(L; C) be the group without an order. For this section, let 𝔖_2 be the set of the imaginaries of the injective pairs of leaves.

**Proposition 9.1.** Let I be the orbit of the 2-sets of leaves. Then Cog^ex_F(I) ≠ BLin^eq_F(I) for G⁻ over every field F.

*Proof. This is the argument of [18a-c] §9.1, version 1.* Let J be the orbit of the pairs (x, n) with a leaf x and a node n above x. J and I are relevant at level 2. Let φ({x, y}) = (x, n) + (y, n) with n = meet(x, y). This defines a G⁻-map Lin_F I → Lin_F J. Neither (x, n) nor (y, n) defines {x, y}. If P kills both, then φ(P({x, y})) = 0. So φ is 0 on Cog^ex_F(I). Let x' ≠ x be a leaf in the branch of n that contains x, and u = {x, y} − {x', y}. Then φ(u) = (x, n) − (x', n) ≠ 0. So u ∉ Cog^ex_F(I). *We show u ∈ BLin^eq_F(I).* Let ≈ be a G⁻-invariant equivalence relation on I other than equality. Let e_1 ≈ e_2 with e_1 = {x_1, y_1} ≠ e_2 and x_1 ∉ e_2. Apply Lemma 1.6 (1) to the ordered structure, with E = cl({y_1} ∪ e_2) and t = x_1. Its proof gives an automorphism that fixes y_1 and e_2 and sends x_1 to a leaf x_1* ≠ x_1 in the same branch of meet(x_1, y_1). So {x_1*, y_1} ≈ e_2 ≈ {x_1, y_1}. *Claim: G⁻ is transitive on the triples (x, x', y) of different leaves with C(y; x, x').* Such a triple has a closure with two nodes meet(x, x') ≺ meet(x, y). In case (∞), all such triples with the same order of the branches at both nodes are in one G-orbit by (H). In case (K), the same holds for triples with the same numbers of the branches. The leaves inside a branch, with the induced relations, form a structure isomorphic to A, by the proof of Lemma 1.1 inside the branch. So for two branches of a node some element of G⁻ exchanges them and fixes all leaves outside them. This changes the order or the numbers in every possible way. The claim follows. So {x, y} ≈ {x', y}, and the class sums of u for ≈ are 0. ∎

*The step that fails* ([19a-c] §8.1). G⁻ does not preserve the order of the branches of a node. Replace (m3) by "different branches of n go to different branches of the image of n".
- *Case (∞).* (H), (E) and Lemma 1.6 (1), (2) stay true. Lemma 1.6 (3) is the first statement that fails: some g ∈ G⁻ fixes a node n and exchanges two of its branches. So the closed set of n and these two branches has an automorphism.
- *Case (K).* Lemma 1.6 (3) fails for the same reason. Also G_{cl(S)} = G_S of Section 1.3 fails, since a node does not define its branches, but (c4) puts them into cl({n}).

Hence (EI_2) fails at e = {x, y}. Let n = meet(x, y). An element of T that G⁻_e fixes is n, or for k = 3 the branch of n that contains neither x nor y. These elements do not define e. The structure (L; C) is also outside [11c] Setting 1.1, since it has no invariant linear order.

*A generic linear order that is not convex.* Then an automorphism can exchange two branches of a node, and the same steps fail. [18a-c] §9.1, version 2, proves W ≠ W^eq in characteristic 2 for k = 2. I did not study this for k ≥ 3.

### 9.2 (ℚ, E, <)

- *Finitely many dense classes, 3 ≤ n < ω, d = 1.* We regard the classes as the branches of one node. If we keep (c4), then the first false statement is G_{cl(S)} = G_S of Section 1.3: the stabiliser of one class moves the other classes. If we omit (c4), then the first false statement is Lemma 1.6 (1): n − 1 classes define the last class. Later steps fail also. All classes can be in D, so no new class exists. So a move C ↦ C' of one class does not exist. In case (K) of this report the situation at one node is the same: there are k branches, and no new branch exists. The proof never moves a branch inside its node in case (K). There, (c4) makes the branches a part of the node, and the node has a place to move to, namely the edge above it. In (ℚ, E, <) there is no such edge. If we define closed sets in case (K) without (c4), then {b} becomes a branch generator, and (F4) and (F5) fail, since b' does not exist.
- *Infinitely many dense classes, d = 2.* An automorphism can exchange two classes. So closed sets are not rigid, and (EI_2) fails ([18a] Section 9.3). In case (∞) the branches of one node are ordered invariantly. This order makes them rigid.
- *Branches with more structure* ([19a-c] §8.2). Add to A_∞ an invariant equivalence relation E_n on the branches of each node n. Let E_n have exactly two classes, both dense, without names. This structure is homogeneous. Theorem 6.3 is false for it: the stabiliser of one class C of E_n has index 2 in G_n, and it fixes no element of T other than n. The proof fails at a single empty branch, in two places. In Lemma 6.2 (1), the action on the branches of n is not primitive. In Lemma 4.1, no common new branch exists for two branches of n in different classes. So the proof uses that the branches of a node have no invariant structure other than their order.

### 9.3 The structure A_1 of `rmk:conj-false`

The proof stops at Lemma 4.1, as in [18a] Section 9.3 and [18a-c] §9.4. No choice of partners satisfies the claim of Proposition 4.2 there ([18a-c] §9.4). In T a common choice exists, since the new element next to the parent a has the same relation to every element of Y inside a (or after a, for a branch generator).

### 9.4 The cherry vector

The proof must not give BLin_F(Q) = Cog_F(Q) on an orbit Q of pairs, since these spaces are different. Let x, x', y, y' be leaves with the tree (x, ((x', y), y')), and let v = (x, y) − (x', y) − (x, y') + (x', y'). The sums over "same first entry" and "same second entry" are 0. In case (K), let x, x' be in branch 1 and let y, y' be in branch 2 of the three nodes. Then all four pairs are in one orbit. The code of (x, y) without the leaf x contains y and the node meet(x, y). No other pair in v has the same y and the same meet. So the class sum is 1, and v ∉ B(Q). The step that fails is the hypothesis of Proposition 4.2. This is the same as in [18a] Section 9.2.

*Consequence: W ≠ Ŵ for some W at a level d ≤ 2, for each k ≥ 2, for (∞), and for every field* ([19a-c] §8.5). The proof of Lemma 1.6 (1) gives infinitely many images of a leaf outside a closed set. So A has no algebraicity. By this and Theorem 6.3, the hypothesis (ADpt) of [11c] holds. So Cog_F(Q) ⊆ BLin^eq_F(Q) ⊆ B(Q) by [11c] Proposition 4.1 and by Lemma 2.6 above. The vector v is in BLin_F(Q) and not in B(Q). So BLin_F(Q) ≠ Cog_F(Q), and `thm:criterion` gives W. ∎

### 9.5 Where the hypotheses are used

- *The order.* G preserves the order of the branches of a node. This gives (H), the rigidity of trees, the positions p(X), and (D1). All later sections use it.
- *k is finite.* In case (K) the language has the k(k − 1) relations P_ij, so [11c] Setting 1.1 needs k < ω. Also closed sets are finite with (c4), and (F3) has 2k terms. In case (∞) the number of terms in (F3) is 2m for the number m of the branches of n in D. So it is finite for every D, but it has no common bound.
- *The order (ℚ, <) of the branches in case (∞).* (F4), (F5) and Lemma 4.1 need a new branch directly before a given branch and directly after a given branch. The proof of Lemma 1.4 adds branches after the given ones. The order (ℚ, <) is dense and has no endpoints. So these branches exist.
- *Density of the tree.* (F1), (F2), (F3), (F5) need new nodes on every edge, and above the greatest element.
- *The Ramsey property.* No step uses it. For information: by Lemma 1.2 the age of A_∞ is the class C^<, and this class is a Ramsey class by [Lee] Theorem 6.7 (CITED; I read the statement and the definitions in an extracted text of the paper). For A_k with k ≥ 3, I did not check the Ramsey property of the age. [Lee] Fact 7.3 quotes a theorem of M. Sokić (*Semilattices and the Ramsey property*, J. Symbolic Logic 80 (2015), Section 6) on finite meet trees with at most m labelled successors at each vertex. That class has no predicate for leaves and no linear order. It is not the age of A_k, and I do not prove a transfer.

### 9.6 Consistency

- d = 1: the only relevant orbit with at least two elements is the set of the leaves (Section 7.2). The theorem gives the vectors with sum 0.
- k = 2: Section 7.1.
- In case (K), [12d] Lemma 4.3 (example (3)) says that the "special corner" of [12d] never applies to a node n and a set D with leaves in two branches of n. In case (∞) the lemma does not apply, since G_n moves the branches of n, and a special corner exists ([19a-c] §8.6). There is no conflict in either case. In the family (F3) no corner of this form occurs: in every copy other than the first, n moves, and at most one of the sets E_i stays.

---

## 10. Changes to the sketch, and what remains

**Changes.** The strategy of the task is correct in its main lines. These steps change.
1. *Theorem A at a single empty branch.* This is the only step of the sketch that is false as stated. Let b be the only branch of n in X, and let b be empty. Let k(X) have elements inside b but not contain n. Then every element of G that fixes k(X) and X \ {b} fixes b. So "remove one generator and use primitivity" fails. The repair is Lemma 6.1 (2) and Lemma 6.2 (2): remove n and b together. The action is then not primitive. It has exactly one intermediate relation, "same node", and the element π does not preserve the node.
2. *Killing in case (∞).* The last case of the sketch ("otherwise use the block {n, b}") holds only if b is occupied in X. If b is empty in X, one uses (F5). Also, the generator found inside another branch c can be an empty branch deeper inside c, not only a leaf, an empty node, or c. Lemma 2.2 lists all cases.
3. *(F5) moves the node n, which is not in the generator.* So a moved set can contain an element of X outside its generator. The disjointness of the moved sets needs the argument of Lemma 3.3. All families are simultaneous. No sequential version is necessary.
4. *Shifts of leaves for k ≥ 3.* The numbers of both branches of meet(x, x') must be fixed. If only the branch of x is fixed, two shifts can have different types over X, and Lemma 3.2 (2) fails. This does not occur for k = 2.
5. *Fact (E).* The proof is different from [18a] Facts 1.2 (E). We embed the larger tree anywhere, and we move it with (H). So the gap G1 of [18a-c] does not occur.
6. *Primitivity.* One short argument with a third element e covers leaves and free nodes. For leaves with k ≥ 3 the argument of [18a] ("the increasing pairs form one orbit") is false, since there are k(k − 1)/2 orbits.
7. *The formula for (K) is correct as it stands.* In case (∞) the same formula holds with the m branches of n in D. The cases m = 0 and m = 1 have two terms.

**Points that a check should examine first.** Lemma 2.2 in case (∞), the pairs of indices in Lemma 3.5 for (F3) and (F5), part (ii) in the proof of Lemma 3.4, Lemma 2.4, and the second case of Theorem 6.3. Also Lemma 1.1, since every section uses it. [19a-c] finds all of them correct.

**Gaps.** I know of no gap in the proofs of Theorems A and B.

**Not treated.**
- Orbits over a finite set of parameters (the analogue of [18a] Remark 5.3), the tree T as a structure ([18a] Remark 6.4), and blow-ups ([18a] Corollary 6.3).
- Trees in which the number of branches depends on the node, or in which the branches of a node carry more structure than a linear order (Section 9.2 gives an example in which Theorem 6.3 is false).
- The Ramsey property of the age of A_k for k ≥ 3.

---

## 11. Computations

Program: `crel19a_check.py` in `experiments/local-coefficients/examples/` (Python 3, no packages). No proof uses it. [19a-c] ran it again and did not review the code line by line. [19a-c] also has an independent program, `crel19a_referee.py`, with no failure. In the table, "generic" is case (∞). In the command `relations K D`, K = 0 is case (∞). Further arguments select some of the types of D-sets by number.

| command | what it checks | result |
|---|---|---|
| `count` | the table of Section 7.2 | COMPUTED: the numbers in the table |
| `example` | the families of Sections 8.1 and 8.2 | COMPUTED: the killed closed subsets of D are exactly those that do not contain X |
| `cube 2 4000` | Section 3 for random D and random closed X ⊆ D, k ∈ {2, 3, 4} and generic. The program builds D̂. For every λ it checks that the copy D_λ is closed and isomorphic to D by y ↦ y_λ. It checks that the moved sets are disjoint, that P(Y) = 0 for all closed Y ⊆ D with X ⊄ Y, that the elements γ' form a shift, and that P(X) is its cog. | no failure in 4000 trials (1548 generic); 58 048 sets Y; 3095 leaf, 1353 free, 1191 bound, 363 single and 545 multiple generators |
| `control 1 500` | (F3) and (F5) with the indices 0 and 1 only, for one generator, k = 3 and generic | the short family does not kill all Y in 122 of 190 trials with a single branch and in 93 of 157 trials with a free node with m ≥ 2. So the other indices are necessary in general. With m ≤ 1, two terms are enough (153 of 153) |
| `span 2 1200` | (4.1) with the elements of Lemma 4.1, for random Y, a random type of X and a random u ∈ B(I) on the copies of X in Y, over F_2, F_3, F_5 | no failure in 1200 trials; u ≠ 0 in 234 of them; 48 of these have at least 2 elements in X. Control: for a random u without a condition, (4.1) fails exactly if u ∉ B(I) (873 trials) |
| `relations K D` | Theorem 6.3 for all groups that contain the stabiliser of a set of D leaves. The program lists all orbits of pairs of D-sets. It computes the equivalence relation that each orbit of pairs generates, and the joins. The theorem says that these are the relations "same Y" for the closed sets Y of positions. | exact; no exception; see the next table |

| K, D | types of D-sets | orbits of pairs, for each type | closed sets of positions, for each type |
|---|---|---|---|
| 2, D = 2 | 1 | 43 | 7 |
| 2, D = 3 | 2 | 363 | 22 |
| 3, D = 2 | 3 | 141 | 7 |
| 3, D = 3 | 19 | 1839, 1587 or 1559 for two nodes; 511 for one node | 22 for two nodes; 12 for one node |
| 4, D = 2 | 6 | 345 | 7 |
| generic, D = 2 | 1 | 85 | 12 |
| generic, D = 3 | 3 | 951, 951, 345 | 52, 52, 31 |

For case (∞) at D = 3, the 31 closed sets of the tree with one node are ∅, the three leaves, and 3³ = 27 sets with the node: each branch is absent, empty or occupied. The 52 closed sets of a tree with two nodes n ≺ m are 13 without m (the 12 closed subsets for the pair below n, and {z}), and 13·3 = 39 with m: the branch of m that contains n is absent, empty, or has one of 11 non-empty contents, and the other branch has 3 states. These counts by hand agree with the program. The numbers for k = 2 agree with [18a-c] §6.5.
