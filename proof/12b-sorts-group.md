# 12b. Problem 5.2 by the group method of Chapter 4 in A^eq (Strategy B)

This report belongs to the work on `experiment.tex` ("the note"). It studies Problem 5.2 of `proof/11-imaginaries.md` ([11]) with the group method of Chapter 4 of the note. Notation and definitions are those of [11], Section 2: Setting 2.1, imaginary orbits (Def. 2.2), BLin^eq (Def. 2.4), intrinsically extractable vectors and Cog^ex (Def. 2.5), (AD), (D1), (D2) (Def. 2.6). [11a], [11b], [11c] are the reports `proof/11a-imaginaries-d1.md`, `proof/11b-imaginaries-main-step.md`, `proof/11c-imaginaries-reconstruction.md`. [Ev] is Evans, *Permutation modules for Ramsey structures* (text in the scratchpad, `dl/evans/evans.txt`).

**Status marks.** PROVED: this report gives a complete proof (nobody has checked it). CITED: the statement is at the place given. COMPUTED: a program checked a finite statement. OPEN: not known. FALSE: refuted here.

**Status of this file.** Finished (one run). Nobody has checked it.

---

## 0. Result

**Short answer.** Strategy B reduces Problem 5.2 to two statements: a coding property of the imaginaries by "coordinates", and movers of all coordinates that the atoms define. With the point-imaginaries as coordinates, the first statement fails in general. The group method does not give Problem 5.2 as it stands. On the way, the test structure of Section 4.5 of [11] gives a new decided case: the convexly ordered C-relation satisfies W = W^eq at level d = 2. This is an instance of the hard case of Problem 5.2.

1. *The fixed-point step works on sorts* (Lemma 2.2). Let v ∈ BLin^eq_F(X) and K = K_v = {g ∈ G : g(v) − v ∈ Cog^ex_F(X)}. If K = G, then v ∈ Cog^ex_F(X). More precisely (Lemma 2.3, from [Ev] Prop. 2.5 and Theorem 2.8): v ∈ Cog^ex_F(X) if and only if the sum of v over every K-orbit of X is 0.
2. *What replaces `lem:support`* (Lemma 4.1). K is the stabiliser G_c of an imaginary c that the atoms T of v define. If c is interdefinable with a finite set of point-imaginaries, and K moves every point-imaginary that T defines and that G moves, then K = G. The movers must move every point-imaginary that T defines, not only the atoms.
3. *Least supports in A^eq* (Section 3). Literally (least for inclusion) the property fails as soon as some sort with two or more elements is not an orbit of points (Lemma 3.2). Up to definability, and under (AD), it is equivalent to (EI_pt): *every imaginary is interdefinable with a finite set of point-imaginaries* (Lemma 3.3). (EI_pt) holds for (Q², E, <_lex), which has no least supports among points (Proposition 3.5). (EI_pt) **fails** for the convexly ordered C-relation, a Ramsey structure with no algebraicity (Proposition 3.4). So the answer to question (2) of the task is **no**. The group K' of [11] Section 4.5 is the stabiliser of a node, which is exactly an imaginary that no finite set of point-imaginaries codes.
4. *What replaces the movers* (Section 4.2). Under (D2), every atom has a mover in K that fixes a given finite set of non-definers (Lemma 4.3). Without (D2), the other atoms can define an atom, and then no automorphism moves this atom alone (Example 4.4, a cog of (Q, <) at level 2). The movers must move "coordinates": a point of Q at level 2, a branch of a tree for the C-relation. Section 5 does this by hand for the C-relation.
5. *A new decided case* (Theorem 5.7). For the convexly ordered binary branching C-relation, W = W^eq for every equivariant W ⊆ Lin_F binom(A, 2) and every field F. The relevant imaginary orbits at level 2 are the pairs, the points, the nodes N and two orbits of flags F_L, F_R (Lemma 5.2). On N, F_L and F_R we prove BLin^eq = Cog^ex with explicit extractable vectors (Propositions 5.5 and 5.6): products of two moves of "coordinates" (a leaf, or a branch of the tree at a node). The node orbit N fails (D2). Row 77 of [11] listed this case as open. Together with row 58 of [11] (W ≠ Ŵ for some W at d = 2), the C-relation is a second structure, after (Q², E, <_lex) ([11] row 57), for which W = W^eq holds at level 2 while W ≠ Ŵ for some W.

| # | statement | status | where |
|---|---|---|---|
| 1 | K_v is an open subgroup of G that contains G_T; K_v = G_c for an imaginary c defined by T | PROVED | Lemma 2.1 |
| 2 | Ramsey age, \|X\| ≥ 2: if K_v = G then v ∈ Cog^ex_F(X) | PROVED | Lemma 2.2 |
| 3 | Ramsey age: v ∈ Cog^ex_F(X) iff v sums to 0 over every K_v-orbit of X | PROVED (uses [11b] Lemma 5.0) | Lemma 2.3 |
| 4 | Dual form of Problem 5.2 at X | PROVED from [Ev] Cor. 1.5 (CITED) | Remark 2.4 |
| 5 | Push-forward: an extractable vector pushes forward along a G-map to an extractable vector | PROVED | Lemma 2.5 |
| 6 | If X has a unique minimal invariant equivalence relation ≈ ≠ equality, then BLin^eq_F(X) = Cog^ex_F(X) iff x − x' ∈ Cog^ex_F(X) for one pair x ≠ x' | PROVED | Lemma 2.6 |
| 7 | Least supports among point-imaginaries, for inclusion, fail whenever a sort with ≥ 2 elements is not an orbit of points | PROVED | Lemma 3.2 |
| 8 | Under (AD): least supports up to definability ⟺ (EI_pt) | PROVED | Lemma 3.3 |
| 9 | (EI_pt) fails for the convexly ordered C-relation; the group K' of [11] §4.5 is the stabiliser of a node | PROVED | Proposition 3.4 |
| 10 | (EI_pt) holds for (Q², E, <_lex) | PROVED | Proposition 3.5 |
| 11 | Support lemma in A^eq: (EI) for the class of K and movers for every element of dcl(T) give K = G | PROVED | Lemma 4.1 |
| 12 | Under (D2): movers of each atom that fix any finite set of non-definers | PROVED | Lemma 4.3 |
| 13 | Without (D2) an atom can be defined by the other atoms, so it has no mover that fixes them (cog of (Q, <) at level 2) | PROVED | Example 4.4 |
| 14 | C-relation, level 2: the invariant equivalence relations on the orbit of pairs are exactly seven; N is primitive | PROVED; agrees with a COMPUTED list | Lemma 5.2 |
| 15 | C-relation, level 2: n − q is extractable for a node n and an ancestor q; BLin^eq = Cog^ex on the nodes N | PROVED | Proposition 5.5 |
| 16 | C-relation, level 2: 4-cycles of flags are extractable; BLin^eq = Cog^ex on the flags F_L and F_R | PROVED | Proposition 5.6 |
| 17 | C-relation: W = W^eq for every W at d = 2, every field | PROVED (uses checked results of [11b], [11c]) | Theorem 5.7 |
| 18 | (MS-sort) for the sorts of the blow-up of the C-relation at level 2 | PROVED, but uses the unchecked claim of [11] Remark 3.8 | Corollary 5.8 |
| 19 | Least supports in A^eq for every Ramsey structure with no algebraicity | FALSE (item 9) | Section 3 |
| 20 | Problem 5.2 in general; Strategy B in general | OPEN | Section 6 |
| 21 | C-relation, d = 2: 4780 instances over F_2 and 168 over F_3, no W ≠ W^eq | COMPUTED | Section 7 |

**The obstacle.** The group method needs, for each balanced vector v, a family 𝒴 of "coordinates" with two properties: the imaginary c_v with G_{c_v} = K_v is coded by a finite subset of 𝒴, and K_v moves every element of 𝒴 that the atoms define. With 𝒴 = the point-imaginaries, the first property fails for the C-relation. With a larger 𝒴 (for example leaves and nodes), the movers must move several atoms at once, and the analogue of `lem:generic-slice-replacement` for such moves is a main step for a structure with algebraicity (a point defines its class), which Chapter 4 does not cover. Section 5 does this by hand at one level for one structure.

---

## 1. Setting

Throughout, A is as in [11] Setting 2.1, its age is a Ramsey class, and A has no algebraicity, unless a statement says otherwise. G = Aut(A) with the topology of `conv:topology`. 𝒫 is the set of point-imaginaries ([11a] Def. 3.1); ⋆ denotes the element of a one-point sort. An *imaginary* is an element of an imaginary orbit over ∅ ([11] Def. 2.2). For a finite set Y of imaginaries, G_Y is its pointwise stabiliser; it is open, since it contains G_D for a finite set D of points. dcl_𝒴(Y) is the set of elements of 𝒴 that Y defines.

**Fact 1.1.** (a) Every open subgroup H of G is G_c for an imaginary c. (b) A Ramsey age gives (AD) ([11] row 11), hence (D1) and (ADpt). (c) Every open subgroup of G is extremely amenable (`thm:kpt` and [BPT] Lemma 13, as in the proof of `thm:kpt`).

*Proof of (a).* H contains G_D for a finite set D of points; let c̄ enumerate D. As in Steps 1 and 2 of the proof of `lem:support`, π(c̄) ~ π'(c̄) :⟺ π^(-1)π' ∈ H is a G-invariant equivalence relation on the orbit of c̄, and H is the stabiliser of the class c of c̄. ∎

Let X be a sort with at least two elements, v ∈ BLin^eq_F(X), T ⊆ X the set of atoms of v, U = Cog^ex_F(X), and

  K = K_v = {g ∈ G : g(v) − v ∈ U}.

U is a G-invariant subspace ([11c] after Def. 3.1), and U ⊆ BLin^eq_F(X) ([11c] Lemma 3.2 (2)).

---

## 2. The fixed-point step and the Evans form

**Lemma 2.1.** K is an open subgroup of G, and G_T ⊆ K. So K = G_c for an imaginary c with G_T ⊆ G_c, that is, T defines c.

*Proof. As Step 1 of the proof of `thm:ramsey-main`.* Since U is G-invariant, gg'(v) − v = g(g'(v) − v) + (g(v) − v) and g^(-1)(v) − v = −g^(-1)(g(v) − v) lie in U for g, g' ∈ K. Every g ∈ G_T fixes v. So K ⊇ G_T, which is open. Fact 1.1 (a) gives c. ∎

**Lemma 2.2 (fixed point).** If K = G, then v ∈ U.

*Proof. We apply the proof of `lem:fixed-classes` to the G-set X.* The full relation X × X is a G-invariant equivalence relation on X other than equality, since |X| ≥ 2. Its only class is X. So the coefficients of v sum to 0. The proof of `lem:fixed-classes` uses three facts about Q: the stabiliser of each element is open (for the continuity in Step 3), Γ = Aut(A/X) is transitive on Q (Step 4), and Γ is extremely amenable. For the G-set X, every stabiliser G_x is open (it contains G_a for a point a in the class x), G is transitive on X, and G is extremely amenable (Fact 1.1 (c)). In Step 3, "π' agrees with π on D'" is replaced by "π^(-1)π' ∈ G_{D'}", an open condition. So the proof gives v ∈ U for the G-invariant subspace U. ∎

**Lemma 2.3 (Evans form).** v ∈ U if and only if the sum of v over every K-orbit of X is 0.

*Proof.* If v ∈ U, then g(v) − v ∈ U for every g, so K = G, and the only K-orbit is X; the sum of v over X is 0 (proof of Lemma 2.2). Conversely, K is open (Lemma 2.1), hence extremely amenable (Fact 1.1 (c)), U is K-invariant, and g(v) − v ∈ U for every g ∈ K by definition. [11b] Lemma 5.0 (checked, [11] row 16), whose proof works for the G-set X as in Lemma 2.2, gives v ∈ U. ∎

So Strategy B may aim at the vanishing of the orbit sums over the K-orbits, which a priori is weaker than K = G. [11] Section 4.5 shows that a subgroup K' with the movers of Chapter 4 can have an orbit with sum 1; Lemma 2.3 concerns only the true group K.

**Remark 2.4 (dual form, from [Ev]).** X is a sort of A^eq, and G is extremely amenable. By [Ev] Cor. 1.5 (CITED; [11] row 25 explains why it applies), v ∈ U if and only if f(v) = 0 for every G_T-invariant function f : X → F with f(U) = 0. Let 𝒦(T) be the span, in F^T, of the restrictions to T of the indicator functions of the classes of the G-invariant equivalence relations on X other than equality. The annihilator of BLin^eq_F(X) ∩ Lin_F T in F^T is 𝒦(T) (finite-dimensional duality). Hence: *Problem 5.2 holds at X if and only if, for every finite T ⊆ X, every G_T-invariant function f : X → F with f(Cog^ex_F(X)) = 0 satisfies f|_T ∈ 𝒦(T).* For one T this is a statement about the finitely many G_T-orbits of X, but Cog^ex_F(X) is not known to be finitely generated, so it is not a finite problem. This is the analogue of [11b] §6.3 for sorts. I did not find a way to use it beyond Lemma 2.3.

**Lemma 2.5 (push-forward).** No hypothesis on A is needed. Let I, I' be relevant imaginary orbits, f : I → I' a G-map, and u intrinsically extractable at e ∈ I. Then f_*(u) is intrinsically extractable at f(e).

*Proof.* Let Y be finite. Take P and g for e and Y. If y ∈ Y does not define f(e), then y does not define e, since G_e ⊆ G_{f(e)}. So P(y) = 0. Since P and g commute with f, g(P(f(e))) = f_*(g(P(e))) = f_*(u). ∎

Lemma 2.5 does not help on the hard orbits: if f is not injective, f_* maps BLin^eq_F(I) to 0 (Def. 2.4), so push-forwards of cogs from real orbits vanish. The extractable vectors of Section 5 are built directly.

**Lemma 2.6 (a unique minimal relation).** No hypothesis on A is needed. Let X be a relevant imaginary orbit at some level d (for example a sort), and suppose that the G-invariant equivalence relations on X other than equality have a least element ≈. Then BLin^eq_F(X) = Cog^ex_F(X) if and only if x − x' ∈ Cog^ex_F(X) for some x ≠ x' in X.

*Proof.* Every relation other than equality contains ≈, and each of its class sums is a sum of ≈-class sums. So BLin^eq_F(X) is the set of vectors whose ≈-class sums vanish. It is spanned by the vectors x − x' with x ≈ x'. If BLin^eq = Cog^ex, then such a difference lies in Cog^ex. Conversely, let x ≡ x' mean x − x' ∈ Cog^ex_F(X). This is a G-invariant equivalence relation (Cog^ex is a G-invariant subspace), and it is not equality by hypothesis. So it contains ≈, and BLin^eq_F(X) ⊆ Cog^ex_F(X). The other inclusion always holds. ∎

---

## 3. Least supports in A^eq

**Definition 3.1.** Let c be an imaginary. A *support* of c is a finite set Y ⊆ 𝒫 with G_Y ⊆ G_c.
- (LS^eq_⊆) c has a support Y_0 with Y_0 ⊆ Y for every support Y.
- (LS^eq_dcl) c has a support Y_0 such that every support Y defines every element of Y_0.
- (EI_pt) for c: G_c = G_{Y_0} for a finite set Y_0 ⊆ 𝒫.

A structure has one of these properties if every imaginary has it. The classes of invariant equivalence relations on orbits of tuples of point-imaginaries have the same stabilisers as the imaginaries: a tuple of point-imaginaries is the image of a tuple of points under a G-map, and a class pulls back along it. So the definition covers the property asked for in the task.

**Lemma 3.2.** No hypothesis on A is needed. If some sort X with at least two elements is not an orbit of points (X = O/~ with ~ not equality), then (LS^eq_⊆) fails.

*Proof.* Let x = [a] ∈ X. Then {a} and {x} are supports of x, and they are disjoint, since a and x lie in different sorts ([11a] Def. 3.1: the sorts are pairwise disjoint). A least support would be ∅. But ∅ is not a support, since G is transitive on X and |X| ≥ 2. ∎

So inclusion is the wrong order in A^eq, and definability is the right one.

**Lemma 3.3.** No hypothesis on A is needed for (1); (2) uses (AD).
1. If c satisfies (EI_pt) with Y_0, then Y_0 satisfies (LS^eq_dcl) for c.
2. Assume (AD). If Y_0 satisfies (LS^eq_dcl) for c, then G_c = G_{Y_0}.

So, under (AD), (LS^eq_dcl) and (EI_pt) are equivalent.

*Proof. Part (2) shows that G_c permutes a finite set that contains Y_0, and applies (AD).* (1) If G_Y ⊆ G_c = G_{Y_0}, then Y defines every element of Y_0. (2) Let D = dcl_𝒫(Y_0). It is finite: G_{Y_0} is open, so it has finitely many orbits on each of the finitely many sorts, and D is a union of one-element orbits. Let g ∈ G_c. Since G_{g(Y)} = g G_Y g^(-1), the property (LS^eq_dcl) is G-invariant; so g(Y_0) satisfies (LS^eq_dcl) for g(c) = c. In particular Y_0 is a support of c, so Y_0 defines every element of g(Y_0), that is, g(Y_0) ⊆ D. Hence the G_c-orbit of every y ∈ Y_0 lies in D and is finite. By (AD) for the one-element set {c}, G_c ⊆ G_y. So G_c ⊆ G_{Y_0}, and G_{Y_0} ⊆ G_c since Y_0 is a support. ∎

By Fact 1.1 (a), (EI_pt) for A says: every open subgroup of G is G_Y for a finite set Y of point-imaginaries.

**Proposition 3.4 (the C-relation fails (EI_pt)).** Let A = (L; C, <) be the convexly ordered binary branching C-relation ([11b] §4.2, facts (F1) to (F6), checked in [11b-c] §3.4). Let x < y be leaves and n = meet(x, y) the node, that is, the class of (x, y) for the relation "same meet" ([11b] after Cor. 4.8). Then G_n is not G_Y for any finite Y ⊆ 𝒫. So A fails (EI_pt), (LS^eq_dcl) and (LS^eq_⊆). Moreover G_n is the group K' of [11b] Prop. 5.2 for z_1 = x and z_3 = y.

*Proof. The point-imaginaries are the leaves and ⋆, and G_n fixes no leaf.* By (F6), G is primitive on L. So the only sorts are L and the one-point sort, and 𝒫 = L ∪ {⋆}. Let u be a leaf. Let L_n = K_{{y}}(x) and R_n = K_{{x}}(y) be the two cones at n; by (F3) they are infinite. Choose x' ∈ L_n and y' ∈ R_n with u ∉ {x', y'}. Then meet(x', y') = n ([11b] after Cor. 4.8: the "same meet" class of (x, y) is L_n × R_n), so G_{{x', y'}} ⊆ G_n. By no algebraicity, G_{{x', y'}} moves u. So G_n moves every leaf. If G_n = G_Y with Y ⊆ L ∪ {⋆}, then Y ⊆ {⋆} and G_n = G. But G moves n: by (F6) G is transitive on increasing pairs, and some increasing pair has a meet other than n. For the last claim: K' is the stabiliser of Lc = L_n. An automorphism that fixes n maps L_n onto L_n, since it preserves the order and L_n < R_n. Conversely, let g(L_n) = L_n. For a ∈ L_n and a leaf b ∉ L_n, meet(a, b) = n if b ∈ R_n, and meet(a, b) is a proper ancestor of n if b lies outside the cone of n (check in a finite tree that contains a, b and the leaves x, y). So n is the least element, for the tree order, of the set of nodes meet(a, b) with a ∈ L_n and b ∉ L_n. Automorphisms preserve the tree order (m lies below m' if and only if the cone of m is contained in the cone of m'). So g(n) = n. ∎

So the obstruction of [11] Section 4.5 is exactly the failure of (EI_pt). The node n is an imaginary that the two atoms z_1, z_3 define together, that neither defines alone, and that no point-imaginary codes.

**Proposition 3.5 ((Q², E, <_lex) satisfies (EI_pt)).** Let A = (Q², E, <_lex). Every open subgroup H of G is G_Y for a finite set Y of points and classes.

*Proof. G is a wreath product; the projection of H to the top group and the intersection of H with the base group are products of point stabilisers of (Q, <).* We identify the class {c} × Q with c ∈ Q. Every g ∈ G has the form g(c, t) = (g_0(c), g_c(t)) with g_0, g_c ∈ Aut(Q, <), and every such map is an automorphism. Let N = {g : g_0 = 1} ≅ ∏_{c ∈ Q} Aut(Q, <). For c ∈ Q and α ∈ Aut(Q, <), let n^(c,α) ∈ N have α at c and 1 elsewhere. A direct computation gives

  h n^(c,α) h^(-1) = n^(h_0(c), h_c α h_c^(-1))   for h ∈ G.   (3.1)

*Fact F (least supports of (Q, <)).* Every subgroup B of Aut(Q, <) that contains Aut(Q/E) for a finite set E is Aut(Q/E') for some E' ⊆ E. Indeed, by Steps 1 and 2 of the proof of `lem:support`, B is the stabiliser of a class 𝒞; (Q, <) has least supports (CITED: `eg:ramsey-main`, [BKL14] Cor. 9.5); the least support E' of 𝒞 lies in E; Aut(Q/E') ⊆ B; and every π ∈ B maps E' to the least support of π(𝒞) = 𝒞, so π fixes E' setwise, hence pointwise. Also, for finite E, the set of fixed points of Aut(Q/E) is E; so Aut(Q/E) determines E.

H contains G_D for a finite set D of points. Let c_1, …, c_k be the classes that meet D, C = {c_1, …, c_k} and D_i = {t : (c_i, t) ∈ D}.

(1) *The top.* Let H_0 = {h_0 : h ∈ H}. For β ∈ Aut(Q/C), the element g with g_0 = β and g_c = 1 for all c fixes D, so H_0 ⊇ Aut(Q/C). By Fact F, H_0 = Aut(Q/C') with C' ⊆ C.

(2) *The base.* H ∩ N contains every n ∈ N with n_{c_i} ∈ Aut(Q/D_i) for all i. Let H_i = {α : n^(c_i, α) ∈ H} and p_i(H ∩ N) = {m_{c_i} : m ∈ H ∩ N}. Both contain Aut(Q/D_i), and H_i ⊆ p_i(H ∩ N). By (3.1), H_i is normal in p_i(H ∩ N). By Fact F, H_i = Aut(Q/D'_i) and p_i(H ∩ N) = Aut(Q/D''_i) with D''_i ⊆ D'_i. Every β ∈ Aut(Q/D''_i) satisfies Aut(Q/β(D'_i)) = Aut(Q/D'_i), so β(D'_i) = D'_i. Aut(Q/D''_i) moves every point outside D''_i, so D'_i ⊆ D''_i. Hence H_i = p_i(H ∩ N), and

  H ∩ N = {n ∈ N : n_{c_i} ∈ H_i for i = 1, …, k}.

Indeed, "⊆" holds since n_{c_i} ∈ p_i(H ∩ N) = H_i. For "⊇", n is the product of the elements n^(c_i, n_{c_i}) ∈ H and of an element of N that is 1 at every c_i, which fixes D.

(3) *Classes outside C'.* Let c_i ∉ C'. The orbit of c_i under H_0 = Aut(Q/C') is infinite, so some h ∈ H has c := h_0(c_i) ∉ C. Then n^(c, γ) fixes D and lies in H for every γ. By (3.1), h^(-1) n^(c,γ) h = n^(c_i, h_{c_i}^(-1) γ h_{c_i}) ∈ H. As γ ranges over Aut(Q, <), so does h_{c_i}^(-1) γ h_{c_i}. So H_i = Aut(Q, <), that is, D'_i = ∅.

(4) *Conclusion.* Let Y be the set of the classes c_i ∈ C' and of the points (c_i, t) with c_i ∈ C' and t ∈ D'_i. Let h ∈ H. Then h_0 fixes C'. For c_i ∈ C', (3.1) gives h_{c_i} H_i h_{c_i}^(-1) ⊆ H_i, so Aut(Q/h_{c_i}(D'_i)) ⊆ Aut(Q/D'_i), hence D'_i ⊆ h_{c_i}(D'_i); both sets are finite of the same size, so h_{c_i} fixes D'_i setwise, hence pointwise. So H ⊆ G_Y. Conversely, let g ∈ G_Y. Then g_0 ∈ Aut(Q/C') = H_0; choose h ∈ H with h_0 = g_0. Then m = h^(-1) g ∈ N ∩ G_Y, since h ∈ G_Y. So m_{c_i} ∈ Aut(Q/D'_i) = H_i for c_i ∈ C', and m_{c_i} ∈ Aut(Q, <) = H_i for c_i ∈ C \ C'. By (2), m ∈ H, and g = hm ∈ H. ∎

(Q², E, <_lex) does not have least supports among points ([11] row 55), but it satisfies (EI_pt). For it, Problem 5.2 is already known ((D2), [11] Remark 3.8).

**Remark 3.6 (least supports give (EI_pt)).** Suppose that A has least supports (`defn:least-supports`) and a Ramsey age. Then every sort with at least two elements is an orbit of points: for x = [a] and a ~ a' with a ≠ a', the least support of the class {x} lies in {a} ∩ {a'} = ∅, so G fixes x. So 𝒫 consists of the points and ⋆, a finite Y ⊆ 𝒫 supports c if and only if Y \ {⋆} does, and the least support Y_0 of c satisfies (LS^eq_dcl). By Lemma 3.3 (2), (EI_pt) holds. In this case Lemma 4.1 below with 𝒴 = 𝒫 is `lem:support`. So (EI_pt) holds for the structures of Chapter 4 and for (Q², E, <_lex), and fails for the C-relation.

**Answer to question (2) of the task.** "Every Ramsey structure with no algebraicity has least supports in A^eq" is FALSE, in each of the three forms of Definition 3.1: the convexly ordered C-relation is a counterexample (Proposition 3.4, Lemma 3.2). The property holds up to definability for (Q², E, <_lex) (Proposition 3.5). Whether the C-relation satisfies the analogue of (EI_pt) with leaves and nodes in place of point-imaginaries is OPEN.

---

## 4. The support step and the movers

### 4.1 The support lemma in A^eq

**Lemma 4.1 (support lemma in A^eq).** Let 𝒴 be a G-invariant set of imaginaries, and let c be as in Lemma 2.1 (so K = G_c). Suppose:
- (i) G_c = G_{Y_0} for a finite set Y_0 ⊆ 𝒴;
- (ii) for every y ∈ dcl_𝒴(T) that G moves, some element of K moves y.

Then K = G, and v ∈ Cog^ex_F(X).

*Proof. Y_0 lies in dcl_𝒴(T), and K fixes Y_0 pointwise; so (ii) forces G to fix Y_0.* By Lemma 2.1, G_T ⊆ G_c = G_{Y_0}, so Y_0 ⊆ dcl_𝒴(T). K = G_{Y_0} fixes every element of Y_0. By (ii), G fixes every element of Y_0. So K = G_{Y_0} = G, and Lemma 2.2 applies. ∎

**Remark 4.2 (comparison with `lem:support`; what is new in A^eq).**
1. In Chapter 4, 𝒴 = A (the points). Least supports give (i): the least support Y_0 of the class C of the proof of `lem:support` satisfies G_c = G_{Y_0}, since G_c fixes Y_0 setwise and (AD) then fixes it pointwise (Lemma 3.3 (2)). No algebraicity gives dcl_A(S ∪ T) = S ∪ T, so (ii) concerns only the atoms, and a twin-rule mover that fixes the other atoms suffices.
2. With 𝒴 = 𝒫, dcl_𝒫(T) contains T, the quotients of single atoms, and the point-imaginaries that several atoms define together. Condition (ii) asks for a mover of each of them. Under (EI_pt) for A, Lemma 4.1 with 𝒴 = 𝒫 is the exact analogue of `lem:support`.
3. Condition (i) holds a posteriori: if v ∈ U, then K = G = G_∅. So (i) can only be used through a structural property of A that covers every imaginary c with G_T ⊆ G_c, such as (EI_pt) or an analogue with a larger set 𝒴. For the C-relation, (EI_pt) fails (Proposition 3.4), and 𝒴 must contain imaginaries that are not point-imaginaries of A (for example the nodes).
4. For Evans' orbit sums (question (4) of the task): if Γ = G_Y ⊆ K for a finite Y ⊆ 𝒫, and v sums to 0 over every Γ-orbit, then v ∈ U ([11b] Lemma 5.0, as in Lemma 2.3). Under (EI_pt) for c, the largest such Γ is K itself, and this is Lemma 2.3. Without (EI_pt) for c, every such Γ is a proper subgroup of K, and its orbits are finer than the K-orbits. This is the situation of [11] Section 4.5, with Γ = K'.

### 4.2 Movers

**Lemma 4.3 (movers under (D2)).** Suppose that X satisfies (D2): no finite subset of P_x defines x, for x ∈ X. Let x ∈ T, and let Z ⊆ P_x be a finite set that contains T \ {x}. Then some h ∈ K ∩ G_Z moves x. (By (D1), T \ {x} ⊆ P_x.)

*Proof. A twin pair of the sort gives the mover.* By [11a] Lemma 3.7 (1), there is a twin pair (x, x') of X ([11a] Def. 3.6). By that definition with Y = Z, some π ∈ G_Z has π(x) ≠ x and (x, π(x)) ∈ G·(x, x'). By [11a] Lemma 3.7 (2), (x, π(x)) is a twin pair, so x − π(x) ∈ U by [11c] Remark 3.7. Since π fixes T \ {x}, π(v) − v = v(x)(π(x) − x) ∈ U. So π ∈ K. ∎

Under (D2), Problem 5.2 needs no group argument: the relation generated by the twin pairs is the least invariant relation other than equality ([11a] Lemma 3.8 (2)), and twin-pair differences lie in U; so Lemma 2.6 applies. This is [11] Remark 3.8.

**Example 4.4 (without (D2), atoms cannot be moved one at a time).** Let B = (Q, <) at level d = 2, or equivalently the sort of 2-sets of its blow-up B_2[Q] ([11] Remark 3.8). Let v = (1, 3) − (2, 3) − (1, 4) + (2, 4) = cog((1, 3), (2, 4)) (`eg:ramsey-main`), with T = {(1, 3), (2, 3), (1, 4), (2, 4)}. For each atom, the three other atoms define it: for example (1, 4) defines 1 and (2, 3) defines 3, so G_{T \ {(1,3)}} = G_{{1,2,3,4}} ⊆ G_{(1,3)}. So no automorphism moves one atom and fixes the others, although v is a cog and K = G. In Step 2 of the proof of `thm:ramsey-main`, the movers move the points 1, 2, 3, 4 of Q. Each of them moves two atoms. In B_2[Q] these points are point-imaginaries (elements of the sort of minima) in dcl_𝒫(T) \ T. So the movers of Strategy B must be moves of "coordinates" that change several atoms at once, as Remark 4.2 (2) says.

**Example 4.5 (the C-relation).** In [11] Section 4.5, K' = G_n (Proposition 3.4). It contains a mover of each atom that fixes the other atom. With 𝒴 = L ∪ N (leaves and nodes), condition (i) of Lemma 4.1 holds for K' (K' = G_{{n}}), and condition (ii) fails for K', since n = meet(z_1, z_3) ∈ dcl_𝒴(T) and K' fixes n. So for the true group K one needs an element of K that moves the node of the two atoms. Section 5 constructs such moves ("move a branch of the tree") at level 2.

**Answer to question (1) of the task.** Under (D2), every atom x has movers in K that fix any given finite set of non-definers of x (Lemma 4.3); these are the twin moves of the sort. Twin rules for points (`lem:twin-rule-exists`) give no more that I can use: a twin move of a point a fixes every atom that has a support without a ([11c] Lemma 4.2), and it changes the atoms that a defines; I see no way to show that the resulting difference lies in U without twin pairs of the sort, that is, without (D2). Without (D2), an atom can be defined by the other atoms (Example 4.4), and then no element of G moves it alone. The replacement must move a coordinate, that is, a point-imaginary (or an imaginary) of dcl(T) that is not an atom, together with all the atoms that depend on it. I have no general construction of such movers in K; Section 5 gives them for one structure at level 2, as extractable vectors.

---

## 5. A decided case: the C-relation at level 2

In this section A = (L; C, <) is the convexly ordered binary branching C-relation of [11b] §4.2, with the facts (F1) to (F6) there (checked in [11b-c] §3.4). Its age is a Ramsey class ([Bod12] Ex. 8.1.8, CITED in [11b] §4.2), and it has no algebraicity. The level is d = 2, and 𝔖_2 is the set of relevant imaginaries at level 2 ([11c] Def. 1.2). By (F6), the 2-sets form one orbit Q, which we write as the set of increasing pairs (x, y). Section 4.5 of [11] uses this structure as the test case for the group method; the two atoms there have the node meet(z_1, z_3) as a joint imaginary.

### 5.1 Trees, nodes and flags

**Facts 5.1.**
- (T0) *Finite trees.* A finite set D of leaves determines a finite rooted binary tree τ(D): its inner nodes are the meets of pairs of distinct leaves of D, with the tree order, and each inner node has a left and a right side. For leaves a < b, a lies on the left side of meet(a, b). Two finite sets of leaves are isomorphic by a bijection if and only if the bijection induces an isomorphism of these trees with their sides ([11b] §4.2, description of the class 𝒞). By homogeneity, every such bijection extends to an automorphism. By (F1), every finite binary tree with sides that contains τ(D) as the tree of the leaves of D is realised over D by new leaves.
- (T1) *Nodes.* A node is the class of an increasing pair for the relation "same meet"; we write n = meet(x, y). Let L_n = K_{{y}}(x) and R_n = K_{{x}}(y) (the left and the right cone) and cone(n) = L_n ∪ R_n. Then L_n < R_n, and for leaves x' < y' we have meet(x', y') = n if and only if x' ∈ L_n and y' ∈ R_n ([11b] after Cor. 4.8). Let N be the set of nodes.
- (T2) For distinct nodes n and m, either cone(n) ⊊ cone(m) (n is a proper descendant of m, and then cone(n) ⊆ L_m or cone(n) ⊆ R_m), or cone(m) ⊊ cone(n), or the two cones are disjoint. If m is a proper ancestor of n, the cone of m that contains cone(n) contains a leaf outside cone(n): in τ({x, y, z}) with x ∈ L_n, y ∈ R_n and z in the other cone of m, attach a new leaf on the edge between n and m, and realise it by (T0).
- (T3) *Orbits.* Each of the following sets is one G-orbit: O_L, the set of pairs of nodes (n, m) with m a proper ancestor of n and cone(n) ⊆ L_m; O_R, the same with cone(n) ⊆ R_m; O_I, the set of pairs (n, m) with disjoint cones and cone(n) < cone(m); Φ, the set of tuples (u, u', m, m') of leaves u < u' in L_m and a node m' that is a proper ancestor of m with cone(m) ⊆ L_{m'}; and the mirror image of Φ. *Proof.* Each element is read off from a tuple of leaves of one fixed isomorphism type, and every such tuple gives an element: for O_L, x < y < z with tree ((x, y), z), n = meet(x, y), m = meet(y, z); for O_R, x < y < z with tree (x, (y, z)); for O_I, x < y < z < w with tree ((x, y), (z, w)); for Φ, u < u' < a < b with tree (((u, u'), a), b), m = meet(u, a), m' = meet(u, b). Homogeneity gives the claim.
- (T4) *Flags.* F_L is the set of pairs (u, m) of a node m and a leaf u ∈ L_m; F_R is the same with u ∈ R_m. The relation R_2 of [11b] Def. 1.2 on Q relates (x, y) and (x, y') with y' ∈ [y]_{{x}} = K_{{x}}(y) = R_{meet(x,y)} ([11b] Lemma 4.5). By (T1), (x, y) ↦ (x, meet(x, y)) is a bijective G-map from Q/R_2 onto F_L. In the same way Q/R_1 is isomorphic to F_R, by (x, y) ↦ (y, meet(x, y)).

**Lemma 5.2 (the invariant equivalence relations).**
1. The only G-invariant equivalence relations on N are equality and N × N.
2. The G-invariant equivalence relations on F_L are equality, "same leaf", "same node" and F_L × F_L. The same holds for F_R.
3. The G-invariant equivalence relations on Q are exactly seven: equality, R_1, R_2, "same x", "same y", "same meet" and Q × Q. So every relevant imaginary orbit at level 2 is isomorphic, by a bijective G-map, to Q, L, N, F_L, F_R or a one-point orbit.

*Proof. (1) uses the three orbits of pairs of nodes; (2) moves one coordinate of a flag; (3) is the key lemma of [11b] with (1) and (2).*

(1) Let ≡ be invariant, and let n_1 ≡ n_2 with n_1 ≠ n_2. By (T2), (n_1, n_2) or (n_2, n_1) lies in O_L, O_R or O_I. *Step 1: ≡ contains O_L.* By (T3) and the symmetry of ≡, ≡ contains the whole orbit of the pair. If this orbit is O_L, we are done. If it is O_R, choose nodes a, b, c with cone(a) ⊆ L_b and cone(b) ⊆ R_c (realise a finite tree by (T0)); then (a, c) and (b, c) lie in O_R, so a ≡ c ≡ b, and (a, b) ∈ O_L. If it is O_I, choose nodes a, b, e with cone(a) ⊆ L_b and cone(b) < cone(e) disjoint; then (a, e) and (b, e) lie in O_I, and (a, b) ∈ O_L. *Step 2: ≡ = N × N.* Let n_1 ≠ n_2. If (n_1, n_2) ∈ O_R, choose a proper ancestor k of n_2 with cone(n_2) ⊆ L_k; then (n_1, k) and (n_2, k) lie in O_L, so n_1 ≡ n_2. If (n_1, n_2) ∈ O_I, let j be the youngest common ancestor of n_1 and n_2 (the meet of a leaf of cone(n_1) and a leaf of cone(n_2)); then (n_1, j) ∈ O_L and (n_2, j) ∈ O_R, so n_1 ≡ j ≡ n_2. The reversed pairs follow by symmetry.

(2) Let ~ be invariant on F_L, other than equality, and let (u, m) ~ (u', m') be distinct. Suppose u ≠ u' and m ≠ m'. Choose leaves t ∈ L_m, w ∈ R_m, t' ∈ L_{m'} and w' ∈ R_{m'}, all different from u, and let Z = {t, w, u', t', w'}. Then G_Z fixes m, u' and m' (T1), and, by no algebraicity, some π ∈ G_Z moves u. Now (π(u), m) = π(u, m) ~ π(u', m') = (u', m') ~ (u, m). So in every case ~ contains two distinct flags with the same leaf or with the same node. Two distinct flags (u, m), (u, m'') with the same leaf, where m'' is a proper ancestor of m, have cone(m) ⊆ L_{m''}; with a ∈ R_m and b ∈ R_{m''} the leaves u < a < b have tree ((u, a), b). So these pairs form one orbit, up to the order of the two flags. Two distinct flags (u, m), (u'', m) with u < u'' are read off from u < u'' < a with a ∈ R_m and tree ((u, u''), a); again one orbit up to order. So ~ contains "same leaf" or "same node". The relations that contain "same leaf" are the pull-backs of the invariant relations on L along (u, m) ↦ u; L is primitive by (F6). The relations that contain "same node" are the pull-backs of the relations on N along (u, m) ↦ m; use (1). For F_R, exchange left and right.

(3) By the key lemma [11b] Lemma 2.5 (checked, [11] row 10), every invariant relation on Q other than equality contains R_1 or R_2. By (T4), the relations that contain R_2 are the pull-backs of the four relations of (2) on F_L: R_2, "same x", "same meet" and Q × Q. The relations that contain R_1 are R_1, "same y", "same meet" and Q × Q. With equality, these are seven relations. Their quotients are Q, F_R, F_L, L (twice), N and a one-point orbit. ∎

The program of [11d] lists the same seven relations, with the kept data {x1, x2, meet}, {x2, meet}, {x1, meet}, {x2}, {x1}, {meet}, {} (Section 7). Lemma 5.2 is an independent proof of this list.

**Lemma 5.3 (re-attaching a branch).** Let D be a finite set of leaves, and n a node with D ∩ L_n ≠ ∅ and D ∩ R_n ≠ ∅. Let q be a proper ancestor of n with cone(n) ⊆ L_q and D ∩ cone(q) ⊆ cone(n). Then some π ∈ G fixes every leaf of D \ R_n and maps D ∩ R_n into R_q. In the mirror form, if cone(n) ⊆ R_q and D ∩ cone(q) ⊆ cone(n), some π ∈ G fixes every leaf of D \ L_n and maps D ∩ L_n into L_q.

*Proof. The tree of D with the right branch at n moved up to q is isomorphic to the tree of D; homogeneity gives π.* Let B = D ∩ R_n. Since R_q ∩ D ⊆ R_q ∩ cone(n) = ∅, we may choose a leaf e ∈ R_q outside D. In τ(D ∪ {e}), the node q = meet(x, e) (x ∈ D ∩ L_n) lies on the edge above n, since no leaf of D lies in cone(q) \ cone(n). Add to this tree a copy of the subtree τ(B), with the same sides, hanging on the left side of a new node on the edge between q and e. By (T0), there is a set B* of new leaves that realises this tree over D ∪ {e}. Every leaf of B* meets e below q, so B* ⊆ R_q. Let ψ fix D \ B and map B onto B* along the copy. In τ(D), the subtree τ(D ∩ L_n) hangs on the left side of n, τ(B) on the right side, and every leaf d ∈ D outside cone(n) meets n in a node above q (since d ∉ cone(q)). In τ((D \ B) ∪ B*), τ(D ∩ L_n) hangs on the left side of q, τ(B*) ≅ τ(B) on the right side, and every such d meets q in the same node. So ψ induces an isomorphism of the trees, with n ↦ q, and it extends to π ∈ G by (T0). The mirror form is the same with left and right exchanged. ∎

**Lemma 5.4 (supports).** A support of y ∈ 𝔖_2 is a finite set Z of leaves with G_Z ⊆ G_y.
1. Let n be a node. Every y ∈ 𝔖_2 that does not define n has a support that is disjoint from L_n or disjoint from R_n.
2. Let (u, m) ∈ F_L. Every y ∈ 𝔖_2 that does not define (u, m) has a support that does not contain u or is disjoint from R_m.

*Proof. We go through the five kinds of elements of 𝔖_2 (Lemma 5.2 (3)).* By Lemma 5.2 (3), y is a pair (a, b), a leaf, a node k, a flag (a, k) ∈ F_L, a flag (b, k) ∈ F_R, or ⋆. They have the supports {a, b}; {a}; every {a', b'} with a' ∈ L_k and b' ∈ R_k; every {a, b'} with b' ∈ R_k; every {a', b} with a' ∈ L_k; and ∅.

(1) A leaf lies in at most one of L_n, R_n. A pair (a, b) with a ∈ L_n and b ∈ R_n has meet n (T1), so it defines n; since a < b and L_n < R_n, every other pair misses L_n or R_n. Let y = k be a node other than n. If cone(k) is disjoint from cone(n) or lies in L_n or in R_n (T2), every support of k lies in cone(k) and works. If k is a proper ancestor of n, (T2) gives a leaf t outside cone(n) in the cone of k that contains cone(n); the support {t, b'} or {a', t}, with the other leaf in the other cone of k, is disjoint from cone(n). Let y = (a, k) ∈ F_L. If k = n, then y defines n. If k is a proper descendant of n or cone(k) is disjoint from cone(n), the supports {a, b'} lie in cone(k) and work. If k is a proper ancestor of n and cone(n) ⊆ L_k, then R_k is disjoint from cone(n), and {a, b'} meets cone(n) at most in a. If cone(n) ⊆ R_k, choose b' ∈ R_k outside cone(n) (T2); then a ∈ L_k is also outside cone(n). Flags in F_R are the mirror case.

(2) G_{(u,m)} = G_u ∩ G_m, so y does not define u or does not define m. *Case 1: y does not define u.* By (ADpt) ([11] row 11), the orbit of u under G_y is infinite. Let Z be a support of y, and choose h ∈ G_y with h^(-1)(u) ∉ Z. Then h(Z) is a support of y, since G_{h(Z)} = h G_Z h^(-1) ⊆ G_y, and u ∉ h(Z) ([11c] Lemma 4.2). *Case 2: y defines u but not m.* A node fixes no leaf (proof of Proposition 3.4). A pair defines u only if u is one of its leaves, by no algebraicity. A flag (a, k) with a ≠ u has a support {a, b'} with b' ≠ u, and then G_{{a,b'}} moves u. So y is u, a pair {u, z}, or a flag with leaf u. The support {u} misses R_m, since u ∈ L_m. A pair {u, z} defines m if z ∈ R_m (T1); so z ∉ R_m, and {u, z} misses R_m. Let y = (u, k) be a flag (in F_L or in F_R) with k ≠ m. Since u lies in cone(k) and in cone(m), the nodes k and m are comparable (T2). If k is a proper descendant of m, then cone(k) ⊆ L_m, and the supports {u, b'} ⊆ cone(k) miss R_m. If k is a proper ancestor of m, the cone of k that does not contain u is disjoint from cone(m) ⊇ R_m; the support {u, b'} with b' in that cone misses R_m. ∎

### 5.2 The node orbit

**Proposition 5.5.** Let (n, q) ∈ O_L, that is, q is a proper ancestor of n and cone(n) ⊆ L_q. Then n − q is intrinsically extractable at n. Hence BLin^eq_F(N) = Cog^ex_F(N) is the space of vectors in Lin_F N whose coefficients sum to 0.

*Proof. We move the left branch of n up to a node n_1 and then the right branch up to a node q_1 between n and n_1; the product of the two moves maps n to n − q_1 and kills all non-definers by Lemma 5.4 (1).* Let Y ⊆ 𝔖_2 be finite. Choose x ∈ L_n and y ∈ R_n. For every z ∈ Y that does not define n, choose a support Z_z as in Lemma 5.4 (1). Let D be the union of {x, y} and these sets.

*The nodes.* In τ(D), attach a new leaf on the left side of a new node on the edge directly above n (above n if n is the root of τ(D)), and realise it by (T0); let n_1 be its meet with x. Then n_1 is a proper ancestor of n, cone(n) ⊆ R_{n_1}, and D ∩ cone(n_1) ⊆ cone(n). In the same way choose a node q_1 strictly between n and n_1 with cone(n) ⊆ L_{q_1} (a new leaf on the right side of a new node on the edge between n and n_1).

*The moves.* By Lemma 5.3 (mirror form) for D, n and n_1, some π_1 ∈ G fixes D \ L_n and maps D ∩ L_n into L_{n_1}. Let D_1 = D ∪ π_1(D ∩ L_n). The set π_1(D ∩ L_n) lies in L_{n_1}, so it is disjoint from R_{n_1}, which contains cone(q_1) and cone(n). So D_1 ∩ L_n = D ∩ L_n, D_1 ∩ R_n = D ∩ R_n, and D_1 ∩ cone(q_1) ⊆ D ∩ cone(n_1) ⊆ cone(n). By Lemma 5.3 for D_1, n and q_1, some π_2 ∈ G fixes D_1 \ R_n and maps D ∩ R_n into R_{q_1}. Let P = (1 − π_2)(1 − π_1) = 1 − π_1 − π_2 + π_2π_1.

*P(n).* By (T1): π_1(n) = meet(π_1(x), y) = n_1, since π_1(x) ∈ L_{n_1} and y ∈ R_{n_1}; π_2(n) = meet(x, π_2(y)) = q_1, since x ∈ L_{q_1} and π_2(y) ∈ R_{q_1}; π_2π_1(n) = meet(π_1(x), π_2(y)) = n_1, since π_2 fixes π_1(x) ∈ D_1 \ R_n, π_1(x) ∈ L_{n_1} and π_2(y) ∈ R_{q_1} ⊆ R_{n_1}. So P(n) = n − n_1 − q_1 + n_1 = n − q_1.

*P kills Y.* Let z ∈ Y not define n, with support Z = Z_z ⊆ D. If Z ∩ L_n = ∅, then π_1 fixes Z pointwise, so π_1(z) = z and P(z) = z − z − π_2(z) + π_2(z) = 0. If Z ∩ R_n = ∅, then Z and π_1(Z) lie in D_1 \ R_n, so π_2 fixes z and π_1(z), and P(z) = z − π_1(z) − z + π_1(z) = 0.

*One vector for all Y.* The pair (n, q_1) lies in O_L. By (T3), some g ∈ G maps (n, q_1) to (n, q). Then g(P(n)) = n − q. So n − q is intrinsically extractable at n.

*Conclusion.* N has at least two elements. By Lemma 5.2 (1), N × N is the least invariant relation on N other than equality. Lemma 2.6 gives BLin^eq_F(N) = Cog^ex_F(N), and BLin^eq_F(N) is the space of vectors with coefficient sum 0. ∎

N is a hard case of Problem 5.2: a node is defined by two leaves, and by neither of them. In the blow-up B_2[Q] these leaves are point-imaginaries, so N fails (D2) there.

### 5.3 The flag orbits

**Proposition 5.6.** Let (u, m) ∈ F_L, let u' ∈ L_m with u < u', and let m' be a proper ancestor of m with cone(m) ⊆ L_{m'}. Then

  c = (u, m) − (u', m) − (u, m') + (u', m')

is intrinsically extractable at (u, m). Hence BLin^eq_F(F_L) = Cog^ex_F(F_L), and this is the space B_0 of the vectors whose sums over every "same leaf" class and every "same node" class vanish. The same holds for F_R, with left and right exchanged.

*Proof. We move the leaf u inside L_m and then the right branch of m up to a node m_1; this gives a 4-cycle, and the 4-cycles span B_0.* Let Y ⊆ 𝔖_2 be finite. Choose t ∈ L_m with t ≠ u and w ∈ R_m. For every z ∈ Y that does not define (u, m), choose a support Z_z as in Lemma 5.4 (2). Let D be the union of {u, t, w} and these sets.

*The move of u.* In τ(D), attach a new leaf u_1 on the right side of a new node on the edge directly above the leaf u, and realise it by (T0). Then u_1 ∉ D, u < u_1, and the bijection that fixes D \ {u} and maps u to u_1 induces an isomorphism of trees (u_1 takes the place of u). So some π_1 ∈ G fixes D \ {u} and maps u to u_1. It fixes t and w, hence m = meet(t, w). Also u_1 ∈ L_m.

*The move of m.* Let D_1 = D ∪ {u_1}. As in Proposition 5.5, choose a proper ancestor m_1 of m with cone(m) ⊆ L_{m_1} and D_1 ∩ cone(m_1) ⊆ cone(m). By Lemma 5.3 for D_1, m and m_1, some π_2 ∈ G fixes D_1 \ R_m and maps D ∩ R_m into R_{m_1}. Then π_2 fixes u, u_1 and t, and π_2(m) = meet(t, π_2(w)) = m_1.

*P(u, m).* Let P = (1 − π_2)(1 − π_1). Then π_1(u, m) = (u_1, m), π_2(u, m) = (u, m_1) and π_2π_1(u, m) = (u_1, m_1). So P(u, m) = (u, m) − (u_1, m) − (u, m_1) + (u_1, m_1).

*P kills Y.* Let z ∈ Y not define (u, m), with support Z = Z_z ⊆ D. If u ∉ Z, then π_1 fixes Z pointwise, and P(z) = 0 as in Proposition 5.5. If Z ∩ R_m = ∅, then Z and π_1(Z) ⊆ (Z \ {u}) ∪ {u_1} lie in D_1 \ R_m, so π_2 fixes z and π_1(z), and P(z) = 0.

*One vector for all Y.* The tuples (u, u_1, m, m_1) and (u, u', m, m') lie in Φ. By (T3), some g ∈ G maps the first to the second, and g(P(u, m)) = c.

*Spanning.* By Lemma 5.2 (2), the invariant relations on F_L other than equality are "same leaf", "same node" and F_L × F_L; so BLin^eq_F(F_L) = B_0. Let U = Cog^ex_F(F_L) and b ∈ B_0, and let M be the finite set of nodes of its support. Choose a node r ∉ M that is a proper ancestor of every m ∈ M with cone(m) ⊆ L_r (a new leaf to the right of a finite tree that contains M, attached above its root). For m ∈ M and u, u'' ∈ L_m, the vector c(u, u'', m, r) = (u, m) − (u'', m) − (u, r) + (u'', r) lies in U: for u < u'' it is a G-translate of c, by (T3); for u'' < u it is −c(u'', u, m, r); for u = u'' it is 0. For every m ∈ M fix u_m ∈ L_m. Since b has sum 0 over the "same node" class of m,

  b = Σ_{m ∈ M} Σ_u b(u, m) ((u, m) − (u_m, m)) ≡ Σ_{m ∈ M} Σ_u b(u, m) ((u, r) − (u_m, r)) =: b'   (mod U).

Since U ⊆ B_0, also b' ∈ B_0. The support of b' lies in the "same node" class of r. So the sum of b' over the "same leaf" class of a leaf u is b'(u, r), and it is 0. Hence b' = 0 and b ∈ U. So B_0 ⊆ U ⊆ BLin^eq_F(F_L) = B_0.

For F_R, every step has a mirror form: (T3) for the mirror image of Φ, the mirror form of Lemma 5.3, and Lemma 5.4 (2) with L_m and R_m exchanged (its proof is symmetric). ∎

### 5.4 The theorem

**Theorem 5.7.** Let A be the convexly ordered binary branching C-relation and F a field. Then W = W^eq for every equivariant subspace W ⊆ Lin_F binom(A, 2).

*Proof. We check the hypotheses of Theorem B.* We use Theorem B ([11c] Thm. 4.4, checked; [11] Theorem 3.2 (2)). The age of A is a Ramsey class, so A satisfies (AD) ([11] row 11). Hypothesis (a): BLin^eq_F(Q') = Cog_F(Q') for every orbit Q' of tuples in binom(A, m), m = 1, 2; this is [11b] Cor. 4.8 with S = ∅ (checked, [11] row 21). Hypothesis (b): by Lemma 5.2 (3), every relevant imaginary orbit at level 2 with at least two elements is isomorphic to Q, L, N, F_L or F_R by a bijective G-map, and BLin^eq and Cog^ex move along bijective G-maps ([11c] proof of Thm. 4.4). Q and L are real orbits. For N, F_L and F_R, Propositions 5.5 and 5.6 give BLin^eq_F = Cog^ex_F. ∎

At d = 1 the conclusion was known ([11] row 59). At d = 2, [11] row 58 gives an equivariant W with W ≠ Ŵ; so for the C-relation at level 2, W = W^eq ⊊ Ŵ for this W. This settles the C-relation part of row 77 of [11].

**Corollary 5.8.** Let A' = B_2[Q] be the blow-up of the C-relation B at level 2 ([11a] Prop. 5.2). Then BLin^eq_F(X) = Cog^ex_F(X) for every sort X of A' with at least two elements, and W = W^eq for every equivariant W ⊆ Lin_F binom(A', 1). This uses the claim of [11] Remark 3.8, which is proved there but not checked.

*Proof.* By the claim of [11] Remark 3.8, the sorts of A' are, up to isomorphism, the orbits of points of A' and the relevant imaginary orbits of B at level 2, with the same BLin^eq and Cog^ex. For an orbit of points of A', BLin^eq_F = Cog_F by (O2) ([11] row 9), and Cog_F ⊆ Cog^ex_F by [11c] Prop. 4.1. For the orbits of B: Q and L by [11b] Cor. 4.8 and [11c] Prop. 4.1; N, F_L and F_R by Propositions 5.5 and 5.6. Theorem B at d = 1 gives the second claim. (The second claim also follows from Theorem 5.7 by the transfer to blow-ups: [11a] Prop. 5.2 (6) and [11d] Lemma 3.5, the latter unchecked.) ∎

---

## 6. Checks, and what remains open

### 6.1 Self-check of the proofs

I reread every proof marked PROVED as a referee. Points that needed care:
- *Lemma 2.2 and Lemma 2.3.* The proof of `lem:fixed-classes` and of [11b] Lemma 5.0 is written for orbits of tuples. It uses only that stabilisers are open, that the acting group is extremely amenable, and (for Lemma 2.2) transitivity. These hold for the sort X and for the open subgroup K. The coefficient sum of v is 0 because X × X is an invariant relation other than equality; this needs |X| ≥ 2.
- *Lemma 3.3 (2).* The finiteness of dcl_𝒫(Y_0) uses that there are finitely many sorts and that an open subgroup has finitely many orbits on each sort (oligomorphy). The set g(Y_0) is again a least support up to definability, because the notion is defined from G.
- *Proposition 3.5.* The step "H_i is normal in p_i(H ∩ N)" uses (3.1) with h ∈ H ∩ N, so h_0 = 1. The step (3) uses an element h ∈ H with h_0(c_i) ∉ C; it exists because Aut(Q/C') has infinite orbits outside C'. The final step uses that an order-preserving map that fixes a finite set setwise fixes it pointwise.
- *Lemma 5.2 (1).* Step 1 needs one orbit for each of O_L, O_R, O_I (T3); Step 2 uses only O_L ⊆ ≡ and the case O_R of Step 2 for the pair (n_2, j).
- *Lemma 5.3.* The hypothesis D ∩ cone(q) ⊆ cone(n) is what makes the leaves of D outside cone(n) meet n and q in the same node. Without it the moved tree is not isomorphic to τ(D).
- *Proposition 5.5.* In the second move, the leaves π_1(D ∩ L_n) must be fixed. They lie in L_{n_1}, outside cone(q_1), so Lemma 5.3 applies to D_1. If the order of the two nodes were reversed (q_1 above n_1), the second move would not be an isomorphism; I checked this case and it fails, so the choice n < q_1 < n_1 matters.
- *Lemma 5.4.* The list of elements of 𝔖_2 comes from Lemma 5.2 (3). Case 1 of (2) uses (ADpt), hence the Ramsey property.
- *Proposition 5.6.* The 4-cycles with a fixed top node r reach every node of the support, because every finite set of nodes has a common proper ancestor r with all of them in L_r.

### 6.2 Does anything prove too much?

- *(Q, E, <) with 3 ≤ n < ω classes, d = 1* ([11] §4.1; not Ramsey). For the sort X of classes, Cog^ex_F(X) = 0 and BLin^eq_F(X) ≠ 0. Lemma 2.6 is consistent: N × N is the least relation on the three classes, and no difference of two classes is extractable. For v = C_1 − C_2, K_v = G_{{C_1, C_2}} (since U = 0), the K_v-orbits on X are the three classes, and the orbit sums 1, −1, 0 do not vanish; so Lemma 2.3 gives no contradiction. Lemma 4.1 does not apply, since K_v fixes C_1.
- *(Q, E, <) with n = ω, d = 2* ([11] §4.2; not Ramsey). The unordered pair {C, D} of classes is an imaginary whose stabiliser exchanges C and D; no finite set of point-imaginaries codes it, so (EI_pt) fails there, as (AD) does. Lemma 3.3 (2) needs (AD), so there is no conflict. Section 5 is about one structure and does not apply.
- *A_1* ([11] §4.4; not Ramsey). Our results do not concern it. Theorem 5.7 uses the Ramsey property through Theorem B ((AD), and twin rules in [11b] Cor. 4.8) and through (ADpt) in Lemma 5.4.
- *[11] §4.5.* Proposition 3.4 explains it: the group K' is G_n, which is not coded by point-imaginaries. With nodes as coordinates, condition (ii) of Lemma 4.1 asks for a mover of n, which K' does not contain.

### 6.3 Open

- Problem 5.2 in general (OPEN). Strategy B needs a family 𝒴 with (EI_𝒴) and movers in K_v for dcl_𝒴(T). I do not know a family that works for all Ramsey structures. Two natural questions:
  - Does every Ramsey structure with no algebraicity have (EI_𝒴) for 𝒴 = 𝔖_d for some d (imaginaries of bounded level)? The class c_v lies at a level that grows with |T|, as in `rmk:ramsey-main` (1), so bounded level seems unlikely; I have no example either way.
  - Does the C-relation satisfy (EI_𝒴) for 𝒴 = leaves and nodes (OPEN)?
- The movers. Section 5 moves "branches" by Lemma 5.3. A general version would need a twin rule for coordinates (for example, nodes over a finite set) and an analogue of `lem:twin-rule-cogs` for moves that change several atoms. The structure on such coordinates has algebraicity (a leaf and a node define a flag; two leaves define a node), which `lem:twin-rule-exists` does not allow. This is the main obstacle.
- The C-relation at d ≥ 3, and (Q², E, <_lex) at d = 3 and two nested relations at d = 2 ([11] row 77): OPEN. The method of Section 5 (explicit moves of coordinates, then a spanning argument) may apply, but each needs the list of relevant imaginary orbits.

---

## 7. Computations

Program: `experiments/local-coefficients/examples/imaginaries_tests.rs` of [11d] (Rust), run as `target/release/examples/imaginaries_tests ARGUMENTS` in `experiments/local-coefficients`. I wrote no new code. The first two runs repeat [11d] R1 and R7; the last two are new instances.

| arguments | result | COMPUTED |
|---|---|---|
| `sorts crel 2` | one orbit of 2-sets, 43 orbitals, 7 relations with kept data {x1, x2, meet}, {x2, meet}, {x1, meet}, {x2}, {x1}, {meet}, {} | agrees with Lemma 5.2 (3) |
| `run crel 2 2 3 4 7` | 72 instances over F_2; W = W^eq in all 72; W^eq < Ŵ in 10 | agrees with Theorem 5.7 |
| `run crel 2 3 3 4 8` | 168 instances over F_3; W = W^eq in all 168; W^eq < Ŵ in 10 | agrees with Theorem 5.7 |
| `run crel 2 2 4 5 11` | 4708 instances over F_2 (generators on at most 4 points, S at most 5 points); W = W^eq in all; W^eq < Ŵ in 320; 350 seconds | agrees with Theorem 5.7 |

These runs test Theorem 5.7 on finite instances. They do not check the program, which nobody has reviewed ([11] §8).
