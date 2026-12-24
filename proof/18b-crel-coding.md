# 18b. Coding of the C-relation by leaves and nodes

This report studies the convexly ordered binary branching C-relation A = (L; C, <). It answers row 64 of `proof/12-sorts.md` and Section 5, item 2, of `proof/14-acl.md`. Sources: [11b] = `11b-imaginaries-main-step.md`; [11c] = `11c-imaginaries-reconstruction.md`; [12b] = `12b-sorts-group.md`; [14b] = `14b-acl-computations.md`; [14b-c] = `14b-acl-computations-check.md`; [14] = `14-acl.md`; [11], [12] = the syntheses `11-imaginaries.md`, `12-sorts.md`.

**Status marks.** PROVED: this report gives a complete proof from the cited facts (nobody has checked it). CITED: the statement is at the place given, and I read it there. COMPUTED: a program checked a finite statement. OPEN: not known.

**Status of this file.** Finished (first run). Nobody has checked it.

---

## 0. Result

**Short answer.** All five statements are true. Every open subgroup of G = Aut(A) is the pointwise stabiliser G_X of exactly one finite closed set X of leaves and nodes. So the tree T = L ∪ N has elimination of imaginaries (EI) at every level. The proof does not use the Ramsey property. It uses the linear order, and the statements (2) and (3) are false without it (Proposition 8.1).

The proof has one main point. Let t be an element of a finite closed set X such that X \ {t} is closed. Then G_X is a *maximal* subgroup of G_{X \ {t}} (Corollary 2.2). Statement (2) follows by the removal of one element at a time. No chain of copies is necessary.

| # | claim | status | where |
|---|---|---|---|
| 1 | One-point extensions of a finite closed set Y: the G_Y-orbit P of a new element t with Y ∪ {t} closed is infinite, and G_Y is primitive on P | PROVED | Lemma 2.1 |
| 2 | If X and X \ {t} are closed, then G_X is a maximal subgroup of G_{X \ {t}} | PROVED | Corollary 2.2 |
| 3 | Statement (1): dcl_T(X) = ⟨X⟩ for finite X ⊆ T, and every element of T outside ⟨X⟩ has an infinite G_X-orbit | PROVED | Theorem 3.1 |
| 4 | Statement (2): for finite closed X_1, X_2, the groups G_{X_1} and G_{X_2} generate G_{X_1 ∩ X_2} | PROVED | Theorem 4.1 |
| 5 | The setwise and the pointwise stabiliser of a finite X ⊆ T are equal | PROVED | Lemma 5.1 |
| 6 | Statement (3): every open subgroup of G is G_X for a unique finite closed X ⊆ T | PROVED | Theorem 5.2 |
| 7 | T has EI (row 64 of [12]; [14] §5 item 2) | PROVED | Corollary 5.4 |
| 8 | Statement (4): the invariant equivalence relations on the orbit I_X of X correspond to the closed subsets X' ⊆ X | PROVED | Theorem 6.1 |
| 9 | Every relevant imaginary at level d is interdefinable with a unique closed subset of T, and this set lies in the closure of d leaves | PROVED | Corollary 6.2 |
| 10 | I_X and I_{X'} are isomorphic G-sets if and only if I_X = I_{X'}; the G-maps I_X → I_{X'} correspond to the closed subsets of X that lie in I_{X'} | PROVED | Corollary 6.3 |
| 11 | The minimal invariant relations on I_X are the relations R_t, "same subset at the positions of X \ {t}", for the removable t ∈ X. This extends the key lemma [11b] Lemma 2.5 to every relevant orbit of A | PROVED | Corollary 6.4 |
| 12 | Statement (5): 22 closed subsets for each of the two types of triples (4 + 4 + 6 + 8); 44 sorts; 22 isomorphism types of relevant orbits at level 3 (6 from level 2 and 16 new) | PROVED; the relations also COMPUTED | Section 7, Section 10 |
| 13 | At level d ≥ 1 there are 2 + Σ_{k=2}^{d} 2^k · Cat(k−1) isomorphism types of relevant orbits, where Cat is the Catalan number: 2, 6, 22, 102, … | PROVED | Proposition 7.2 |
| 14 | Without the order, statements (2) and (3) are false | PROVED | Proposition 8.1 |
| 15 | At d = 1, 2, 3 the invariant equivalence relations on the orbits of d-sets of leaves are exactly those of claim 8 | COMPUTED (exact) | Section 10 |

---

## 1. Setting and cited facts

**Notation.** A = (L; C, <) is the structure of [11b], Section 4.2, and G = Aut(A). N is its set of nodes, and T = L ∪ N. For u, w ∈ T we write u ⊏ w if u is a proper ancestor of w, and u ⊑ w if u ⊏ w or u = w. A node u has a left cone C_0(u) and a right cone C_1(u); these are sets of leaves and nodes. A leaf has no cones. Two elements are *incomparable* if neither u ⊑ w nor w ⊑ u. The *meet* of a and b is their ⊑-greatest common lower bound; so meet(a, b) = a if a ⊑ b. The *sort* of an element is "leaf" or "node". The *side* of w at u, for u ⊏ w, is the number s with w ∈ C_s(u). For a finite X ⊆ T, G_X is the pointwise stabiliser. It is open: every node is the meet of two leaves, so G_X contains G_D for a finite set D of leaves.

**Facts 1.1 (CITED).**
- (A) *The tree* ([14b-c] §3, (T1) and (T3)). The lower bounds of an element form a chain. Two elements in one cone C_s(u) have their meet in C_s(u). Two elements in different cones of u have the meet u.
- (B) *The order* ([14b] §2.3 (f); [14b-c] §3, (T2)). The in-order on T is a linear order that extends < on L; we also write < for it. It satisfies C_0(u) < u < C_1(u). Every g ∈ G acts on T and preserves the sorts, ⊑, the sides and <.
- (C) *Extension* ([12b] Facts 5.1 (T0)). Every finite binary tree with sides that contains the tree of a finite set D of leaves is realised over D by new leaves.
- (D) *Leaves and nodes.* G is transitive on L and on the pairs x < y of leaves ([11b] (F6)). G is transitive on N ([12b] (T1) with (F6)), and the only G-invariant equivalence relations on N are equality and N × N ([12b] Lemma 5.2 (1)).

The proofs of these facts use the homogeneity of A. They do not use the Ramsey property. ([12b] Section 5 assumes it in general, but the proof of its Lemma 5.2 (1) uses only finite trees and homogeneity.)

Fact (C) has two consequences.
- (C1) Every cone C_s(u) contains, for every finite binary tree with sides, a set of leaves with this tree. In particular it contains infinitely many leaves and infinitely many nodes.
- (C2) Let w ∈ T and s ∈ {0, 1}, and let u ⊏ w or let u be absent. Then there are infinitely many nodes t with t ⊏ w, w ∈ C_s(t), and u ⊏ t if u is present. To see this, add a new leaf on the side 1 − s of the edge directly above w in a finite tree that contains w and u. This gives a node t_1. Repeat this step on the edge directly above t_1, and so on.

**Definition 1.2.** A set X ⊆ T is *closed* if the meet of any two incomparable elements of X is in X. For a finite X ⊆ T, the *closure* is ⟨X⟩ = {meet(a, b) : a, b ∈ X}.

The set ⟨X⟩ is finite. It is closed ([14b-c] Lemma 3.1, Step 1), and it is the least closed set that contains X. Every g ∈ G preserves meets, so G_X = G_{⟨X⟩}. The empty set, the one-element sets and the chains of nodes are closed. The intersection of two closed sets is closed: if a and b are incomparable elements of X_1 ∩ X_2, then meet(a, b) is in X_1 and in X_2.

**Lemma 1.3 (homogeneity for closed sets; CITED in another form).** Let X and X' be finite closed sets. Let φ : X → X' be a bijection that preserves the sorts, ⊑ (in both directions) and the sides. Then φ extends to an element of G.

*Proof. The relations of [14b-c] are determined by the sorts, ⊑ and the sides.* By [14b-c] Lemma 3.1, it is enough that φ preserves the relations U_N, R and < of T. Let a, b, c ∈ X. If a and b are comparable, meet(a, b) is the smaller one. If they are incomparable, meet(a, b) is in X, and it is the ⊑-greatest common lower bound of a and b in X. So φ preserves meets. The relation R(a, b, c) means meet(a, b) ⊑ c, so φ preserves R. If a ⊏ b, the order between a and b is given by the side of b at a. If a and b are incomparable, it is given by their sides at meet(a, b). So φ preserves <. ∎

We call such a bijection an *isomorphism of closed sets*, and we write X ≅ X' if one exists. An isomorphism preserves <, so there is at most one from X to X'.

---

## 2. One-point extensions

**Lemma 2.1.** Let Y ⊆ T be finite and closed. Let t ∈ T \ Y be such that Y ∪ {t} is closed. Let P be the G_Y-orbit of t. Then P is infinite, and the only G_Y-invariant equivalence relations on P are equality and P × P. Moreover, P is the following set.
- (K0) If Y = ∅, then P is L or N, namely the set of all elements with the sort of t.
- (K1) Let Y ≠ ∅, and let t be no ancestor of an element of Y. Let p be the ⊑-greatest element of Y with p ⊏ t, and let C be the cone of p that contains t. Then p exists, C ∩ Y = ∅, and P is the set of all elements of C with the sort of t.
- (K2) Let t ⊏ y for some y ∈ Y. Then t is a node. Let x_1 be the ⊑-least element of {y ∈ Y : t ⊏ y}, and let x_1 ∈ C_s(t). If the set {y ∈ Y : y ⊏ t} is not empty, let x_0 be its ⊑-greatest element. Then x_1 exists, and P is the set J of all nodes t' with t' ⊏ x_1, x_1 ∈ C_s(t') and, if x_0 exists, x_0 ⊏ t'.

*Proof. In each case we show that G_Y acts on the given set, and that it has very few orbits on the pairs of this set.*

*Case (K0).* This is Fact (D). For P = L, an invariant equivalence relation other than equality contains a pair x < y, by symmetry. So it contains every such pair, and it is L × L.

*Case (K1), the cone.* Let y ∈ Y. Then t is not an ancestor of y, and t ≠ y. So meet(t, y) ≠ t. The set Y ∪ {t} is closed, so meet(t, y) ∈ Y, and meet(t, y) ⊏ t. So {y ∈ Y : y ⊏ t} is not empty. It is a finite chain by (A), so p exists. Suppose that y ∈ C ∩ Y. By (A), meet(t, y) ∈ C. So p ⊏ meet(t, y) ⊏ t with meet(t, y) ∈ Y. This contradicts the choice of p. So C ∩ Y = ∅.

*Case (K1), extension from the cone.* We claim:

  (2.1) Let Z, Z' ⊆ C be finite closed sets, and let φ : Z → Z' be an isomorphism. Then some g ∈ G_Y extends φ.

Let y ∈ Y and z ∈ C. We describe the position of y and z.
- z is no ancestor of y and z ≠ y, since y ∉ C.
- If y ⊑ p, then y ⊏ z. The side of z at y is the side of p at y if y ⊏ p. It is the side of C if y = p.
- If y is not ⊑ p, then y is not an ancestor of z. Indeed, otherwise y and p are comparable by (A), so p ⊏ y ⊏ z. Then y and z lie in the same cone of p, so y ∈ C, a contradiction. So y and z are incomparable. Let m = meet(y, z). Then m ∉ C, since y ∉ C. Both m and p are lower bounds of z, so they are comparable, and m ⊑ p. If p ⊏ y, then p is a common lower bound of y and z, so m = p ∈ Y. If y and p are incomparable, then m is a common lower bound of y and p, and meet(y, p) is a common lower bound of y and z. So m = meet(y, p) ∈ Y.

So Y ∪ Z and Y ∪ Z' are closed. The position of y and z depends only on y and C. So id_Y ∪ φ is an isomorphism of closed sets. Lemma 1.3 gives (2.1).

*Case (K1), the orbit and the relations.* The group G_Y fixes p and preserves the sides. So it maps C onto C. By (2.1) for one-element sets, G_Y is transitive on C ∩ L and on C ∩ N. These sets are infinite by (C1). So P is as claimed. Let t be a leaf. For leaves u < u' in C, the set {u, meet(u, u'), u'} is closed and lies in C by (A). By (2.1), G_Y is transitive on these pairs. So P × P is the only invariant equivalence relation other than equality, as in (K0). Let t be a node. The proof of [12b] Lemma 5.2 (1) works for the group G_Y and the set C ∩ N, with two changes. First, the three orbits O_L, O_R, O_I of pairs of nodes are replaced by their intersections with C × C; each intersection is one G_Y-orbit by (2.1), since the closure of the pair lies in C. Second, the auxiliary nodes of that proof are chosen in C. The nodes a, b, c, e come from finite trees in C (C1). The proper ancestor k of n_2 is chosen with p ⊏ k ⊏ n_2 (C2), so k ∈ C. The youngest common ancestor j lies in C by (A).

*Case (K2), the interval.* Leaves have no proper descendants, so t is a node. Let y, y' ∈ Y be proper descendants of t. If they are incomparable, then meet(y, y') ∈ Y and t ⊑ meet(y, y'). Also t ≠ meet(y, y'), since t ∉ Y. So the finite set {y ∈ Y : t ⊏ y} is closed under meets, and it has a least element x_1. We claim:

  (2.2) If y ∈ Y and y ⊏ x_1, then x_0 exists and y ⊑ x_0.

Indeed, y and t are comparable by (A). If t ⊏ y, then x_1 ⊑ y, a contradiction. So y ⊏ t, and y ⊑ x_0.

Let t' ∈ J and y ∈ Y. We describe the position of y and t'.
- *y ⊏ t' if and only if y ⊏ x_1.* If y ⊏ t', then y ⊏ x_1. If y ⊏ x_1, then y ⊑ x_0 ⊏ t' by (2.2). In this case t' and x_1 lie on the same side of y. So t' ∉ Y, since t' ⊏ x_1 and t' is not ⊏ t'.
- *t' ⊏ y if and only if x_1 ⊑ y.* If x_1 ⊑ y, then t' ⊏ y, and y ∈ C_s(t'). Conversely let t' ⊏ y. If y ⊏ x_1, then y ⊏ t' by the first item, a contradiction. If y and x_1 are incomparable, let m = meet(y, x_1) ∈ Y. Then m ⊏ x_1, so m ⊏ t' by the first item. But t' is a common lower bound of y and x_1, so t' ⊑ m, a contradiction. So x_1 ⊑ y.
- *If y and t' are incomparable, then meet(y, t') = meet(y, x_1) ∈ Y.* By the first two items, y and x_1 are incomparable. So m = meet(y, x_1) ∈ Y and m ⊏ x_1. By the first item, m ⊏ t'. So m is a common lower bound of y and t'. Also meet(y, t') is a common lower bound of y and x_1. So the two meets are equal.

The set J is a chain, since its elements are lower bounds of x_1. Let t_1 ⊏ t_2 and t'_1 ⊏ t'_2 be in J. Then t_2 ∈ C_s(t_1), since t_2 ⊏ x_1 and x_1 ∈ C_s(t_1). In the same way t'_2 ∈ C_s(t'_1). By the three items, the sets Y ∪ {t_1, t_2} and Y ∪ {t'_1, t'_2} are closed, and the position of y and t' does not depend on t' ∈ J. So the map that fixes Y and maps t_i to t'_i is an isomorphism of closed sets. By Lemma 1.3, some g ∈ G_Y extends it.

So G_Y is transitive on the pairs t_1 ⊏ t_2 of J. By (C2), J is infinite, and every element of J is the first element of such a pair. So G_Y is transitive on J. The set J is defined from Y and s, so G_Y maps J onto J. Since t ∈ J, P = J. An invariant equivalence relation other than equality contains one pair t_1 ⊏ t_2, so it contains all of them. So it is J × J. ∎

Case (K2) includes the elements above the root of Y: these are the t for which x_0 does not exist and x_1 is the least element of Y.

**Corollary 2.2 (maximality).** Let X be finite and closed, and let t ∈ X be such that X \ {t} is closed. Then G_X ≠ G_{X \ {t}}, and no group lies strictly between G_X and G_{X \ {t}}.

*Proof. Groups between correspond to invariant equivalence relations.* Let Y = X \ {t}, and let P be the G_Y-orbit of t. The stabiliser of t in G_Y is G_X. Since P has more than one element, G_X ≠ G_Y. Let G_X ⊆ M ⊆ G_Y be a group. For g, h ∈ G_Y put g(t) ~ h(t) if h^(-1)g ∈ M. This is well defined, since G_X ⊆ M. It is a G_Y-invariant equivalence relation on P, and the class of t is the M-orbit of t. By Lemma 2.1, this class is {t} or P. In the first case M = G_X. In the second case M is transitive on P and contains the stabiliser G_X of t, so M = G_Y. ∎

---

## 3. Definable closure (statement (1))

**Theorem 3.1.** Let X ⊆ T be finite and let t ∈ T. If t ∈ ⟨X⟩, then G_X fixes t. If t ∉ ⟨X⟩, then the G_X-orbit of t is infinite. So ⟨X⟩ is the definable closure and the algebraic closure of X in T.

*Proof. If t needs a new meet p, we apply Lemma 2.1 to p.* We have G_X = G_{⟨X⟩}. So the first claim holds, and for the second claim we may assume that X is closed and t ∉ X.

*Case 1: X ∪ {t} is closed.* Lemma 2.1 gives the claim.

*Case 2: X ∪ {t} is not closed.* Then there is x* ∈ X such that t and x* are incomparable and p = meet(t, x*) ∉ X. We show that X ∪ {p} is closed. Let x ∈ X be incomparable with p. If x* ⊑ x, then p ⊏ x, a contradiction. If x ⊏ x*, then x and p are comparable by (A), a contradiction. So x and x* are incomparable, and m = meet(x, x*) ∈ X. Both m and p are lower bounds of x*, so they are comparable. If p ⊑ m, then p ⊑ x, a contradiction. So m ⊏ p. Hence m is a common lower bound of x and p. Conversely, meet(x, p) is a common lower bound of x and x*. So meet(x, p) = m ∈ X. So X ∪ {p} is closed. By Lemma 2.1, the G_X-orbit of p is infinite. For g ∈ G_X we have g(p) = meet(g(t), x*). So the G_X-orbit of t is infinite. ∎

**Corollary 3.2.** For finite X, X' ⊆ T: G_X ⊆ G_{X'} if and only if X' ⊆ ⟨X⟩. If X and X' are closed, then G_X = G_{X'} if and only if X = X'. ∎

---

## 4. Generation (statement (2))

**Theorem 4.1.** Let X_1, X_2 ⊆ T be finite and closed. Then X_1 ∩ X_2 is closed, and the group generated by G_{X_1} and G_{X_2} is G_{X_1 ∩ X_2}.

*Proof. We remove from X_1 a ⊑-maximal element of X_1 \ X_2, and we use maximality.* Section 1 shows that X_1 ∩ X_2 is closed. The generated group lies in G_{X_1 ∩ X_2}. So it is enough to show the following claim, by induction on |X_1 \ X_2|: every subgroup H of G that contains G_{X_1} and G_{X_2} contains G_{X_1 ∩ X_2}. If X_1 ⊆ X_2, then X_1 ∩ X_2 = X_1, and the claim holds.

Let X_1 ⊄ X_2. Let t be a ⊑-maximal element of X_1 \ X_2, and let Y = X_1 \ {t}. By the choice of t:

  (4.1) every element of X_1 that is a proper descendant of t lies in X_2.

*Step 1: t ∉ ⟨Y ∪ X_2⟩.* Suppose that t = meet(a, b) with a, b ∈ Y ∪ X_2. We have t ∉ Y ∪ X_2. So a and b are different from t, and they are proper descendants of t. They are incomparable, since otherwise their meet is a or b. An element of Y that is a proper descendant of t lies in X_2 by (4.1). So a, b ∈ X_2. Since X_2 is closed, t ∈ X_2, a contradiction.

*Step 2: Y is closed.* Let a, b ∈ Y be incomparable. Then meet(a, b) ∈ X_1, since X_1 is closed. By Step 1, meet(a, b) ≠ t. So meet(a, b) ∈ Y.

*Step 3: H contains G_Y.* By Step 1 and Theorem 3.1, some g ∈ G_{Y ∪ X_2} moves t. This g is in G_{X_2} ⊆ H, it is in G_Y, and it is not in G_{X_1}. So H ∩ G_Y is a group between G_{X_1} and G_Y, and it is not G_{X_1}. By Step 2 and Corollary 2.2, H ∩ G_Y = G_Y.

*Step 4: induction.* Y is closed, H contains G_Y and G_{X_2}, and |Y \ X_2| < |X_1 \ X_2|. Also Y ∩ X_2 = X_1 ∩ X_2, since t ∉ X_2. The induction gives G_{X_1 ∩ X_2} ⊆ H. ∎

**Remark 4.2 (special cases).** The proof has no exceptional case. If X_1 ∩ X_2 = ∅, the generated group is G_∅ = G. The last removed element is then a leaf or a node with Y = ∅, and Corollary 2.2 says that G_{{t}} is a maximal subgroup of G. If X_1 is a chain of nodes, the proof removes the youngest node that is not in X_2, then the next one, and so on. If t is a node and X_2 meets both cones of t, then t ∈ X_2, so this t does not occur. Step 1 covers the mixed case, in which one cone meets Y and the other cone meets X_2: by (4.1), the elements of Y that are proper descendants of t are already in X_2.

**Remark 4.3 (closed sets are necessary).** Let n be a node, x, x' ∈ C_0(n) different leaves, and y, y' ∈ C_1(n) different leaves. The sets {x, y} and {x', y'} are disjoint and not closed. Their closures {x, n, y} and {x', n, y'} have the intersection {n}. So G_{{x, y}} and G_{{x', y'}} generate G_{{n}}, not G. This agrees with [11b] Proposition 5.2 and with the failure of least supports at length 2.

---

## 5. Elimination of imaginaries (statement (3))

**Lemma 5.1 (setwise and pointwise).** Let X ⊆ T be finite, and let g ∈ G with g(X) = X. Then g ∈ G_X.

*Proof.* By Fact (B), g preserves the linear order < of T. So g restricts to an order-preserving bijection of the finite linear order (X, <). This is the identity. ∎

**Theorem 5.2.** Let H be an open subgroup of G. Then there is exactly one finite closed X ⊆ T with H = G_X.

*Proof. We take the least closed X with G_X ⊆ H, and H preserves it.* Uniqueness is Corollary 3.2. Let 𝓕 be the set of all finite closed X ⊆ T with G_X ⊆ H. Since H is open, it contains G_D for a finite set D of leaves. So ⟨D⟩ ∈ 𝓕. If X_1, X_2 ∈ 𝓕, then H contains the group generated by G_{X_1} and G_{X_2}. So X_1 ∩ X_2 ∈ 𝓕 by Theorem 4.1. Let X ∈ 𝓕 have the least number of elements. For every X' ∈ 𝓕, X ∩ X' ∈ 𝓕, so |X ∩ X'| ≥ |X| and X ⊆ X'. Let h ∈ H. The set h(X) is finite and closed, and G_{h(X)} = h G_X h^(-1) ⊆ H. So h(X) ∈ 𝓕, and X ⊆ h(X). The two sets have the same size, so h(X) = X. By Lemma 5.1, h ∈ G_X. So H ⊆ G_X ⊆ H. ∎

**Corollary 5.3 (the lattice of open subgroups).** The map X ↦ G_X is a bijection from the finite closed subsets of T onto the open subgroups of G. It reverses inclusion. It maps ⟨X_1 ∪ X_2⟩ to G_{X_1} ∩ G_{X_2}, and X_1 ∩ X_2 to the group generated by G_{X_1} and G_{X_2}. Every open subgroup of G is its own normaliser.

*Proof.* The first claims are Theorems 5.2 and 4.1 and Corollary 3.2. If g G_X g^(-1) = G_X, then G_{g(X)} = G_X, so g(X) = X by Corollary 3.2. Then g ∈ G_X by Lemma 5.1. ∎

**Corollary 5.4 (EI for the tree).** The homogeneous structure T of [14] row 35 has EI. So W^eq = Ŵ^cl for every level d and every equivariant W ⊆ Lin_F binom(T, d), and T is in the open class of Problem 8.1 ([14] row 38).

*Proof.* Aut(T) = G as a topological group ([14b-c] after Lemma 3.1). By [14] row 17, EI means that every open subgroup is G_Y for a finite Y ⊆ T. This is Theorem 5.2. Then [14] row 18 applies. For the open class: T has a Ramsey age and no unary coding set ([14] row 35). ∎

---

## 6. Invariant equivalence relations (statement (4))

Let X = {x_1 < … < x_k} ⊆ T be finite and closed, and let I_X = {g(X) : g ∈ G}. By Lemma 5.1, the stabiliser of the element X of I_X is G_X. By (B), g(X) = {g(x_1) < … < g(x_k)}. So the element at position j of g(X) is g(x_j). For X' ⊆ X, the *subset of g(X) at the positions of X'* is g(X'). It depends only on the set g(X) and on X'. Let E_{X'} be the relation "same subset at the positions of X'" on I_X: g(X) E_{X'} h(X) if and only if g(X') = h(X').

**Theorem 6.1.** The map X' ↦ E_{X'} is a bijection from the closed subsets X' ⊆ X onto the G-invariant equivalence relations on I_X. It reverses inclusion. E_X is equality, and E_∅ is I_X × I_X.

*Proof. We code the stabiliser of the class of X.* Each E_{X'} is an invariant equivalence relation. Let ~ be any invariant equivalence relation on I_X, and let H = {g ∈ G : g(X) ~ X}. This is the stabiliser of the class of X, so it is a group. It contains G_X, so it is open. By Theorem 5.2, H = G_{X'} for a unique finite closed X' ⊆ T. Since G_X ⊆ G_{X'}, Corollary 3.2 gives X' ⊆ X. For g, h ∈ G: g(X) ~ h(X) if and only if h^(-1)g ∈ H = G_{X'}. By Lemma 5.1, this holds if and only if g(X') = h(X'). So ~ is E_{X'}. The relation ~ determines H, and H determines X'. So X' is unique. For closed X', X'' ⊆ X: X' ⊆ X'' implies E_{X''} ⊆ E_{X'}. Conversely, if E_{X''} ⊆ E_{X'}, then G_{X''} ⊆ G_{X'}, and X' ⊆ X'' by Corollary 3.2. ∎

For a subset P ⊆ X that is not closed, "same subset at the positions of P" is the relation E_{⟨P⟩}, since G_P = G_{⟨P⟩}.

**Corollary 6.2 (relevant imaginaries).** Let d ≥ 0, let O be an orbit of d-sets of leaves, and let D ∈ O. The map g(D) ↦ g(⟨D⟩) is a bijective G-map O → I_{⟨D⟩}. So the G-invariant equivalence relations on O correspond to the closed subsets of ⟨D⟩. Every relevant imaginary e at level d ([11c] Definition 1.2) satisfies G_e = G_X for a unique finite closed X ⊆ T, and X ⊆ ⟨D⟩ for every d-set D whose class is e. Conversely, for every closed X ⊆ ⟨D⟩, the orbit I_X is a relevant imaginary orbit.

*Proof.* The leaves of ⟨D⟩ are the elements of D, since the meet of two different leaves is a node. So the map is injective. The other claims follow from Theorem 6.1. The orbit I_X is isomorphic to I_{⟨D⟩}/E_X, by g(⟨D⟩) ↦ g(X). ∎

**Corollary 6.3 (G-maps and isomorphisms).** Let X, X' ⊆ T be finite and closed.
1. The G-maps f : I_X → I_{X'} correspond to the closed subsets Z ⊆ X with Z ≅ X', by f(g(X)) = g(Z).
2. I_X and I_{X'} are isomorphic G-sets if and only if X ≅ X', that is, if and only if I_X = I_{X'}. The only G-map I_X → I_X is the identity.

*Proof.* (1) Let f be a G-map and Z = f(X) ∈ I_{X'}. Then Z ≅ X', and G_X ⊆ G_Z, so Z ⊆ X by Corollary 3.2. Also f is determined by Z. Conversely, let Z ⊆ X be closed with Z ≅ X'. By Lemma 1.3, Z ∈ I_{X'}, and g(X) ↦ g(Z) is a G-map. (2) If f is bijective, then G_X = G_Z, so X = Z ∈ I_{X'}. If I_X = I_{X'}, then X' = g(X) for some g ∈ G, so X ≅ X'. If X ≅ X', then X' ∈ I_X by Lemma 1.3. For X' = X, (1) gives Z ⊆ X with |Z| = |X|, so Z = X. ∎

So J_d(I_X) ([11] Definition 2.3) is the set of pairs (O, Z), where O is an orbit of d-sets of leaves and Z is a closed subset of ⟨D⟩ with Z ≅ X, for a fixed D ∈ O. Condition (D1) of [11] holds without the Ramsey property: if X defines X' and X' ∈ I_X, then X' ⊆ X, so X' = X.

**Corollary 6.4 (the minimal relations).** Let X ⊆ T be finite, closed and not empty. Call t ∈ X *removable* if X \ {t} is closed. This holds if and only if t is a leaf, or t is a node and at most one cone of t meets X. For a removable t let R_t = E_{X \ {t}}.
1. Every invariant equivalence relation on I_X other than equality contains R_t for some removable t ∈ X.
2. The relations R_t are pairwise different, and they are exactly the minimal ones among the invariant equivalence relations on I_X other than equality.
3. The R_t-class of X is the set of all (X \ {t}) ∪ {t'} with t' ∈ P, where P is the set of Lemma 2.1 for Y = X \ {t}.
4. BLin^eq_F(I_X) is the set of all u ∈ Lin_F I_X whose sums over all R_t-classes vanish, for all removable t.

*Proof.* The set X \ {t} is not closed if and only if t = meet(a, b) for incomparable a, b ∈ X. This holds if and only if t is a node and both cones of t meet X. (1) By Theorem 6.1 the relation is E_{X'} with X' closed and X' ≠ X. Let t be a ⊑-maximal element of X \ X'. Steps 1 and 2 of the proof of Theorem 4.1, for X_1 = X and X_2 = X', show that X \ {t} is closed. Since X' ⊆ X \ {t}, R_t ⊆ E_{X'}. (2) The sets X \ {t} are different closed sets, so the relations R_t are different. No closed set lies strictly between X \ {t} and X. So R_t is minimal by Theorem 6.1. By (1) there are no other minimal relations. (3) g(X) R_t X if and only if g ∈ G_{X \ {t}}, and then g(X) = (X \ {t}) ∪ {g(t)}. (4) Each class of a relation that contains R_t is a union of R_t-classes. Use (1). ∎

Corollary 6.4 (1) is the key lemma [11b] Lemma 2.5 for all relevant orbits of A. For X = ⟨D⟩ with a set D of leaves, both cones of every node of X meet X. So the removable elements are the leaves of D, as in [11b].

---

## 7. The relevant orbits at level 3 (statement (5))

There are two orbits of triples x < y < z of leaves. Type I has the tree ((x, y), z). Type II has the tree (x, (y, z)). Let m be the root in both types. Let n = meet(x, y) in type I, and let k = meet(y, z) in type II. The closures are {x, n, y, m, z} and {x, m, y, k, z}, in the order <.

**Proposition 7.1.** Each of the two closures has exactly 22 closed subsets. So there are 44 pairs (O, ~) at level 3, where O is an orbit of 3-sets and ~ is an invariant equivalence relation on O. The table lists them. Two entries are isomorphic orbits if and only if they are in the same row. There are 22 isomorphism types of relevant orbits at level 3.

| orbit | closed subsets, type I | closed subsets, type II | number |
|---|---|---|---|
| one point | ∅ | ∅ | 2 |
| L | {x}, {y}, {z} | {x}, {y}, {z} | 6 |
| N | {n}, {m} | {k}, {m} | 4 |
| F_L | {x, n}, {x, m}, {y, m} | {y, k}, {x, m} | 5 |
| F_R | {n, y}, {m, z} | {k, z}, {m, y}, {m, z} | 5 |
| Q (pairs of leaves) | {x, n, y}, {x, m, z}, {y, m, z} | {y, k, z}, {x, m, y}, {x, m, z} | 6 |
| I.1 | {n, m} | | 1 |
| I.2 | {x, n, m} | | 1 |
| I.3 | {n, y, m} | | 1 |
| I.4 | {n, m, z} | | 1 |
| I.5 | {x, n, y, m} | | 1 |
| I.6 | {x, n, m, z} | | 1 |
| I.7 | {n, y, m, z} | | 1 |
| I.8 | {x, n, y, m, z} | | 1 |
| II.1 | | {m, k} | 1 |
| II.2 | | {m, k, z} | 1 |
| II.3 | | {m, y, k} | 1 |
| II.4 | | {x, m, k} | 1 |
| II.5 | | {m, y, k, z} | 1 |
| II.6 | | {x, m, k, z} | 1 |
| II.7 | | {x, m, y, k} | 1 |
| II.8 | | {x, m, y, k, z} | 1 |

*Proof. We count by the nodes in the subset.* In type I, the incomparable pairs are {x, y} with meet n, and {x, z}, {y, z}, {n, z} with meet m. All other pairs are comparable. Let X' be a subset.
- *Without n and m.* X' is closed if and only if it has at most one leaf: 4 sets.
- *With n, without m.* X' is closed if and only if z ∉ X': 4 sets.
- *With m, without n.* X' is closed if and only if {x, y} ⊄ X': 2 · 3 = 6 sets.
- *With n and m.* X' is always closed: 8 sets.

The sum is 22. Type II is the mirror image: exchange left and right, x and z, and n and k. So it also has 22 closed subsets. By Corollary 6.3 (2), two orbits are isomorphic if and only if the closed sets are isomorphic. The first six rows contain the closed sets with at most one node; the sort, the number of leaves and their sides decide the row. The sets in the last 16 rows have two nodes, and one node is a proper ancestor of the other. In type I the younger node lies in the left cone of the older one. In type II it lies in the right cone. So no set of type I is isomorphic to a set of type II. An isomorphism between two sets of type I with two nodes maps n to n and m to m. It preserves the sides, and x, y, z lie in C_0(n), C_1(n), C_1(m). So it maps each leaf to the leaf with the same name, and the two sets are equal. Type II is the mirror case. ∎

In each type, the quotients of the orbit have 6 + 8 = 14 isomorphism types. The six types with at most one node are the types of level 2 ([12b] Lemma 5.2 (3)). The 16 new types are the possible new cases of the main step at level 3. The two numbers 22 (closed subsets of one closure, and isomorphism types) are equal by accident: at level 2 they are 7 and 6.

**Proposition 7.2 (all levels).** For a finite closed X let ℓ(X) be the number of leaves of X plus the number of pairs (y, s) with y ∈ X a node and C_s(y) ∩ X = ∅.
1. Let X be finite and closed. The orbit I_X is relevant at level d if and only if ℓ(X) ≤ d.
2. Up to isomorphism there is one closed X with ℓ(X) = 0, one with ℓ(X) = 1, and 2^k · Cat(k − 1) with ℓ(X) = k for k ≥ 2. Here Cat(j) is the number of binary trees with sides that have j + 1 leaves.
3. The closure of d leaves with tree τ has c(τ) closed subsets, where c(leaf) = 2 and c((σ, ρ)) = (c(σ) + 1)(c(ρ) + 1) − 2.

*Proof.* (1) By Corollaries 6.2 and 6.3, I_X is relevant at level d if and only if some set in I_X lies in ⟨D⟩ for a set D of d leaves. We may assume X ⊆ ⟨D⟩. The leaves of X are in D. Let (y, s) be a pair as in the definition of ℓ(X). The node y is the meet of two elements of D in different cones, so D meets C_s(y). The sets C_s(y) of these pairs are pairwise disjoint and contain no element of X ([14b-c] Lemma 3.1, Step 4). So d ≥ ℓ(X). Conversely, the same Step 4 gives a set Λ of ℓ(X) leaves with X ⊆ ⟨Λ⟩: the leaves of X, and one leaf in C_s(y) for each pair (y, s). If ℓ(X) ≤ d, add d − ℓ(X) leaves to Λ. (2) ℓ(X) = 0 only for X = ∅: a ⊑-maximal element of X is a leaf, or a node that gives two pairs. In the same way ℓ(X) = 1 holds only for one leaf: if X contains a node y, each cone of y contributes at least 1. Let k = ℓ(X) ≥ 2. By Step 4 of the cited proof, X ∪ Λ is closed, and it has no nodes outside X. So X consists of all k − 1 nodes of a binary tree with sides and k leaves, and of some of its leaves. Conversely, let X consist of all nodes of such a tree and of some of its leaves. Then X is closed, and the pairs (y, s) correspond to the absent leaves. So ℓ(X) = k. X determines the tree and the subset of present leaves. There are Cat(k − 1) trees and 2^k subsets. (3) Let r be the root of τ = (σ, ρ). The closed subsets that contain r are the unions of {r}, a closed subset of the left part and a closed subset of the right part: c(σ)c(ρ). A closed subset without r does not meet both parts: c(σ) + c(ρ) − 1. The sum is (c(σ) + 1)(c(ρ) + 1) − 2. ∎

So the numbers of isomorphism types at the levels 1, 2, 3, 4 are 2, 6, 22, 102. The formula in (3) gives 7 for (leaf, leaf) and 8 · 3 − 2 = 22 for both trees with three leaves. For four leaves it gives 67 for the four trees with a leaf at the root, and 62 for the tree ((·,·),(·,·)).

---

## 8. Where the hypotheses are used

- *The Ramsey property* is not used. All cited facts are consequences of the homogeneity of A.
- *The linear order* is used through the sides. It is used in Lemma 5.1, and also in Lemma 2.1: in case (K1) the group G_Y preserves each cone of p, and in case (K2) it preserves the side s. Proposition 8.1 shows that the order is necessary for (2) and (3).
- *Binary branching* is used in Lemma 1.3 (the homogeneity proof of [14b-c] puts one leaf on each of the two sides of a node) and in Fact (D) (the three orbits of pairs of nodes). I did not examine trees with more branches.
- *Finiteness* of X is used in the choice of the greatest, least and maximal elements, and in h(X) = X in the proof of Theorem 5.2.

**Proposition 8.1 (the order is necessary).** Let G_0 = Aut(L; C), acting on T. Let n be a node with cones C_0(n) and C_1(n) in A, let x ∈ C_0(n) and y ∈ C_1(n) be leaves, and let H be the group of all g ∈ G_0 with g(C_0(n)) = C_0(n). Then H is an open subgroup of G_0, it contains (G_0)_{{x, n}} and (G_0)_{{n, y}}, and it does not contain (G_0)_{{n}}. So statement (2) fails for G_0 and the closed sets {x, n}, {n, y}. Moreover H ≠ (G_0)_X for every finite X ⊆ T, so (3) fails for G_0.

*Proof. An automorphism of (L; C) can exchange the two cones of n.* An element of G_0 preserves ⊑. If it fixes n, it permutes the two cones of n. If it also fixes x or y, it preserves each cone. So H contains the two groups, and H is open.

*An element that exchanges the cones.* By (2.1) for Y = {n}, every isomorphism between finite substructures of the ordered C-structure on C_0(n) ∩ L extends to an element of G_{{n}}, and this element maps C_0(n) onto C_0(n). (An isomorphism of finite sets of leaves induces an isomorphism of their closures.) So this structure is homogeneous. By (C1), its age is the age 𝒞 of A. The same holds for C_1(n) ∩ L. By the uniqueness of Fraïssé limits, there is an isomorphism α : C_0(n) ∩ L → C_1(n) ∩ L. Let g be α on C_0(n) ∩ L, α^(-1) on C_1(n) ∩ L, and the identity on the other leaves. Then g preserves C. Indeed, for three leaves in one cone of n this holds since α is an isomorphism. For two leaves u, v in one cone and w in the other, meet(u, v) is a proper descendant of n = meet(u, w) = meet(v, w), before and after the exchange. For a leaf w outside both cones, the relations of w to the leaves of the two cones depend only on n and w. So g ∈ G_0, g fixes n, and g ∉ H.

*The group H has no code.* Suppose that H = (G_0)_X. An automorphism in G that fixes n preserves C_0(n). So G_{{n}} ⊆ H, and G_{{n}} fixes every element of X. By Theorem 3.1, X ⊆ {n}. So (G_0)_{{n}} ⊆ (G_0)_X = H, a contradiction. ∎

---

## 9. Checks against known facts

1. *[12b] Lemma 5.2 (d = 2).* The closure of x < y is {x, n, y}, with one incomparable pair {x, y}. Its closed subsets are the 8 subsets without {x, y}: 7 sets. By Theorem 6.1 there are seven relations. The set {x, n, y} gives equality; {n, y} gives R_1 (same y and same meet); {x, n} gives R_2; {x}, {y} and {n} give "same x", "same y" and "same meet"; ∅ gives Q × Q. The orbits are Q, F_R, F_L, L (twice), N and a point. This is the list of [12b]. The check is not fully independent, since Lemma 2.1 uses part (1) of that lemma (the primitivity on N). The computation of Section 10 is independent.
2. *Least supports.* A *support* of an imaginary e is a finite set D of leaves with G_D ⊆ G_e. Let G_e = G_X with X closed. **Claim (PROVED):** e has a least support if and only if X = ⟨X ∩ L⟩. *Proof.* By Corollary 3.2, D is a support if and only if X ⊆ ⟨D⟩. If X = ⟨D_0⟩ with D_0 = X ∩ L, and X ⊆ ⟨D⟩, then D_0 ⊆ ⟨D⟩ ∩ L = D. So D_0 is the least support. Conversely let D_0 be the least support, and suppose that u ∈ D_0 \ X. By Theorem 3.1 the G_X-orbit of u is infinite, so some g ∈ G_X has g^(-1)(u) ∉ D_0. Then g(D_0) is a support and u ∉ g(D_0), a contradiction. So D_0 ⊆ X, and X ⊆ ⟨D_0⟩ ⊆ ⟨X ∩ L⟩ ⊆ X. ∎ At length 1, X is ∅ or one leaf, and least supports exist. At length 2, they exist for ∅, {x}, {y}, {x, n, y}, and they do not exist for {n}, {x, n}, {n, y}. This agrees with [11b] after Corollary 4.8 (least supports up to length 1 but not 2).
3. *[12b] Proposition 3.4.* The only point-imaginaries are the leaves and ⋆. If G_{{n}} = G_Y with a finite set Y of leaves, then ⟨Y⟩ = {n} by Corollary 3.2. This is impossible, since Y ⊆ ⟨Y⟩ and {n} contains no leaf. So (EI_pt) fails, as in [12b].
4. *Row 36 of [14] (4 and 44 sorts of T).* A sort is a pair (O, ~), where O is an orbit of d-sets of T. As in Corollary 6.2, O → I_{⟨D⟩} is a bijective G-map: D is the set of the elements at fixed positions of ⟨D⟩. So the number of sorts on O is the number of closed subsets of ⟨D⟩. At level 1 there are two orbits, L and N, with two closed subsets each: 4. At level 2 there are 8 orbits. A comparable pair is closed and has 4 closed subsets; there are 4 such orbits (a node with a leaf or a node in its left or right cone): 16. An incomparable pair {a, b} has the closure {a, meet(a, b), b} with 7 closed subsets; there are 4 such orbits (leaf-leaf, leaf-node, node-leaf, node-node): 28. The sum is 44, on 8 orbits. Both numbers agree with [14b] §3.5.
5. *[11b] Section 5.* The group K' of Proposition 5.2 there is G_{{n}}. It contains G_{{x, y}} = G_{{x, n, y}}, as Corollary 3.2 says.

---

## 10. Computation (COMPUTED, exact)

The program tests Theorem 6.1 for X = ⟨D⟩ without any lemma of this report. A G-orbit on pairs (a, b) of d-sets of leaves of a fixed type is a binary tree with sides whose leaves have labels {a}, {b} or {a, b}. An invariant equivalence relation is a union of such orbits. The composition of two orbits is read off from the trees with labels in {a, b, c}. The program computes the least invariant equivalence relation that contains each orbit, and then all joins of these relations. Every invariant equivalence relation is such a join. So the result is exact. The program also computes, for each orbit, the set of positions at which ⟨a⟩ and ⟨b⟩ agree. Theorem 6.1 predicts two things. These agreement sets are the closed subsets. The least relation that contains (a, b) consists of all pairs whose agreement set contains the agreement set of (a, b).

| d | tree | orbits of pairs | invariant equivalence relations | closed subsets | predictions of Theorem 6.1 |
|---|---|---|---|---|---|
| 1 | leaf | 3 | 2 | 2 | true |
| 2 | (·,·) | 43 | 7 | 7 | true |
| 3 | (·,(·,·)) | 363 | 22 | 22 | true |
| 3 | ((·,·),·) | 363 | 22 | 22 | true |

The numbers 43 and 7 agree with `sorts crel 2` ([12] row 57). The run for d = 3 takes about one minute (Python 3). A second short program, which I do not reproduce here, lists canonical forms of closed subsets. It gives 2, 7, 22 and 62 or 67 closed subsets and 2, 6, 22, 102, 550 isomorphism types for d = 1, …, 5. This agrees with Proposition 7.2.

---

## 11. Self-check and open points

- *Dependencies.* The proofs depend on [14b-c] Lemma 3.1 (homogeneity of T; the judge of [14] read it) and on [12b] Lemma 5.2 (1) (checked in `12b-sorts-group-check1.md`). In case (K1) for nodes I do not repeat the proof of the latter lemma; I state the two changes. A referee should read this step first.
- *What this report does not prove.* It does not prove W = W^eq for the C-relation at d ≥ 3 (row 60 of [12]) or for T. It gives the list of the orbits and of the minimal relations for that problem.
- *Changes to earlier rows.* Row 64 of [12] and item 2 of [14] §5 change from OPEN to PROVED here (not checked). So the EI statement of row 36 of [14] holds at every level, not only at levels 1 and 2.

---

## Appendix. The program of Section 10

Usage: `python3 FILE d` with d = 1, 2 or 3.

```python
import sys
from functools import lru_cache
from itertools import combinations, product
d = int(sys.argv[1])
# A shape is None (empty), 1 (a leaf) or a pair (left, right). A labelled tree has labels 1, 2, 3 = {a}, {b}, {a,b}.
def join(l, r): return r if l is None else l if r is None else (l, r)
def shapes(k): return [1] if k == 1 else [(l, r) for i in range(1, k) for l in shapes(i) for r in shapes(k - i)]
def subs(s): return {None, 1} if s == 1 else {join(l, r) for l in subs(s[0]) for r in subs(s[1])}
def configs(shape, k):
    """All trees whose leaves carry non-empty subsets of k letters, where every letter spans `shape`;
    each tree is returned as the tuple of its restrictions to the pairs of letters."""
    S, pairs = subs(shape), list(combinations(range(k), 2))
    split = lru_cache(None)(lambda s: [(l, r) for l in S for r in S if join(l, r) == s])
    @lru_cache(None)
    def gen(ss):
        out = set()
        if set(ss) <= {None, 1}:
            out.add(tuple(((ss[i] == 1) + 2 * (ss[j] == 1)) or None for i, j in pairs))
        for ch in product(*[split(s) for s in ss]):
            L, R = tuple(c[0] for c in ch), tuple(c[1] for c in ch)
            if any(L) and any(R):
                out |= {tuple(map(join, u, v)) for u in gen(L) for v in gen(R)}
        return out
    return gen((shape,) * k)
def closure(t, bit):
    """The closure of the letter `bit`, in the in-order; an element is its path from the root of t."""
    out = []
    def go(t, path):
        if isinstance(t, int):
            if t & bit: out.append(path)
            return bool(t & bit)
        l = go(t[0], path + 'l'); k = len(out); r = go(t[1], path + 'r')
        if l and r: out.insert(k, path)
        return l or r
    go(t, ''); return out
def agree(t): return frozenset(i for i, (p, q) in enumerate(zip(closure(t, 1), closure(t, 2))) if p == q)
def swap(t): return {1: 2, 2: 1, 3: 3}[t] if isinstance(t, int) else (swap(t[0]), swap(t[1]))
def meet(u, v):
    k = 0
    while k < min(len(u), len(v)) and u[k] == v[k]: k += 1
    return u[:k]
def closed_subsets(s):
    P = closure(s, 1); out = set()
    for m in range(1 << len(P)):
        X = {p for i, p in enumerate(P) if m >> i & 1}
        if all(meet(u, v) in X for u in X for v in X): out.add(frozenset(i for i, p in enumerate(P) if p in X))
    return out
for s in shapes(d):
    orb = sorted((x[0] for x in configs(s, 2)), key=repr); idx = {t: i for i, t in enumerate(orb)}
    comp, inv, ag = {}, [idx[swap(t)] for t in orb], [agree(t) for t in orb]
    for ab, ac, bc in configs(s, 3): comp.setdefault((idx[ab], idx[bc]), set()).add(idx[ac])
    diag = max(range(len(orb)), key=lambda i: len(ag[i]))
    def least(gen):   # the least invariant equivalence relation that contains the orbitals in gen
        E = {diag} | set(gen) | {inv[g] for g in gen}; todo = list(E)
        while todo:
            r = todo.pop()
            for q in list(E):
                for t in comp.get((r, q), set()) | comp.get((q, r), set()):
                    if t not in E: E |= {t, inv[t]}; todo += [t, inv[t]]
        return frozenset(E)
    princ = [least({i}) for i in range(len(orb))]
    ok = all(princ[i] == {j for j in range(len(orb)) if ag[j] >= ag[i]} for i in range(len(orb)))
    rels = set(princ)
    while True:
        new = {least(E | F) for E, F in combinations(rels, 2)} - rels
        if not new: break
        rels |= new
    print(s, len(orb), 'orbitals;', len(rels), 'relations;', len(closed_subsets(s)), 'closed subsets;',
          'least relations as in Theorem 6.1:', ok, '; agreement sets = closed subsets:', set(ag) == closed_subsets(s))
```
