# 12a. Switches for point-imaginaries (Strategy A for Problem 5.2)

This report belongs to the work on `experiment.tex` ("the note"). It attacks Problem 5.2 of `proof/11-imaginaries.md` ([11]) with Strategy A: "switches" for point-imaginaries. References: [11a], [11b], [11c], [11d] are the reports `proof/11a-...` to `proof/11d-...`; [11b-c], [11c-c] are their checks. Labels such as `lem:twin-rule-exists` are labels of the note. [Bod12] is as in [11b]. Definitions 2.4 (BLin^eq), 2.5 (intrinsically extractable vectors, Cog^ex) and Setting 2.1 ("defines") of [11] are used without change.

**Status marks.** PROVED: this report gives a complete proof (nobody has checked it). CITED: the statement is at the place given. COMPUTED: a program checked a finite statement. OPEN: not known. FALSE: refuted by an example in this report.

**Status of this file.** Finished (first run). Nobody has checked it. I wrote no new program; Section 7 lists the runs of the existing program of [11d].

---

## 0. Result

**Answer to Problem 5.2.** OPEN in general. Problem 5.2 contains the real main step (MS^eq) with S = ∅ for every Ramsey structure with no algebraicity (Remark 6.1), and that step is open without the pivot property (row 26 of [11]). This report gives four partial results.

1. **General tools (PROVED, Section 1).** (a) A *lifting criterion*: a vector u is intrinsically extractable at e if and only if, for every tuple t of points that supports e, u is the image of a vector on the orbit of t that every G-map to a non-definer of e kills (Lemma 1.2). Consequently Cog^ex_F(I) is the set of vectors that are extractable at one fixed element e. (b) Push-forward and a *difference lemma*: one extractable difference x − x' (x ≠ x') gives BLin^eq_F(I) = Cog^ex_F(I) (Lemmas 1.3, 1.4). (c) *Switches* of point-imaginaries and a compactness lemma (Definition 1.5, Lemma 1.6). (d) Under (AD), every non-definer of e has a support that does not define e (Lemma 1.7). (e) A *two-sided proposition*: if a finite set of points defines e exactly when it meets two equivariant "sides" U(e), V(e), and the sides of different elements are nested, then BLin^eq_F(I) = Cog^ex_F(I) (Proposition 1.9). This covers imaginaries with no coordinates.
2. **Coordinates cannot always be chosen (FALSE that they can; PROVED, Proposition 2.1).** The blow-up C_2[Q] of the convexly ordered binary branching C-relation is a Ramsey structure with no algebraicity and no coordinate set in the sense of [11c], Definition 5.1 (d = 1). Its nodes are "spread out": a node is defined by two leaves of the base, but by neither, and every element that it defines and that G moves is interdefinable with the node (Lemma 3.4), so no single leaf defines it. What survives in general is Lemma 1.7 and the sides of Proposition 1.9; the moves of a switch move a *side* of the support, not an entry of a representative.
3. **The C-relation at level 2 (PROVED, Theorem 3.9).** For the convexly ordered binary branching C-relation (Ramsey, no algebraicity, no least supports), BLin^eq_F(I) = Cog^ex_F(I) on every relevant imaginary orbit I at d = 2, over every field. With Theorem B, W = W^eq for every equivariant W ⊆ Lin_F binom(A, 2). This settles the C-relation case of row 77 of [11]. Consequently W = W^eq at d = 1 for C_2[Q], and Problem 5.2 holds for C_2[Q] (Corollary 3.10; the last step uses the unchecked claim of [11], Remark 3.8). So Problem 5.2 holds for a Ramsey structure without coordinates.
4. **Tests (Section 4).** Ord_2[Q]: switches of length 2 give rectangles, and Problem 5.2 follows directly, without [YBK] (Example 4.1). (Q², E, <_lex) and blow-ups of structures with least supports: consistent with [11c] §7 and [11] Remark 3.8. A test structure where the sides fail is described (Remark 4.4, OPEN).

| # | statement | status | where |
|---|---|---|---|
| 1 | Extractability at e is a property of u alone: the set of vectors extractable at e is a G-invariant subspace, the same for all e ∈ I, and equal to Cog^ex_F(I) | PROVED | Lemma 1.1, Corollary 1.2' |
| 2 | Lifting criterion: u extractable at e ⟺ u ∈ φ_{t*}(B_t) for every supporting tuple t | PROVED | Lemma 1.2 |
| 3 | Main step ⟺ every balanced u lifts, for every t, to a vector killed by the G-maps whose kernel is incomparable with ker φ_t | PROVED | Corollary 1.2'' |
| 4 | Push-forward of extractable vectors along G-maps | PROVED | Lemma 1.3 |
| 5 | Difference lemma | PROVED | Lemma 1.4 |
| 6 | Switches of bounded length give a non-zero extractable vector | PROVED | Lemma 1.6 |
| 7 | (AD): a non-definer of e has a support that does not define e | PROVED | Lemma 1.7 |
| 8 | Two-sided point-imaginaries satisfy BLin^eq = Cog^ex | PROVED | Proposition 1.9 |
| 8' | Spanning in rank two: under a pivot condition (P2), vectors with zero row and column sums are combinations of rectangles | PROVED | Lemma 1.10 |
| 9 | "Every Ramsey structure with no algebraicity has a coordinate set (d = 1)" | FALSE (C_2[Q]) | Proposition 2.1 |
| 10 | Push-forwards of the cogs of a representing orbit vanish; moves of single entries of a representative do not give switches in the spread-out case | PROVED | Remark 2.2 |
| 11 | C-relation: the seven invariant equivalence relations on the increasing pairs; the relevant orbits at d = 2 | PROVED; COMPUTED | Lemma 3.5 |
| 12 | C-relation: nodes, BLin^eq = Cog^ex (an extractable difference) | PROVED | Proposition 3.6 |
| 13 | C-relation: the orbits Y_1, Y_2, BLin^eq = Cog^ex (extractable rectangles) | PROVED | Proposition 3.7, Lemma 3.8 |
| 14 | C-relation, d = 2: W = W^eq for every W and every field | PROVED (Ramsey CITED) | Theorem 3.9 |
| 15 | C_2[Q]: W = W^eq at d = 1; Problem 5.2 holds; no coordinate set | PROVED (one step uses the unchecked claim of [11] Rem. 3.8) | Corollary 3.10 |
| 16 | Ord_2[Q]: Problem 5.2 by switches of length 2, without [YBK] | PROVED | Example 4.1 |
| 17 | Problem 5.2 contains (MS^eq) with S = ∅ for all Ramsey structures with no algebraicity | PROVED (from [11] Rem. 3.8, unchecked, and [11c-c] N2, unchecked) | Remark 6.1 |
| 18 | Problem 5.2 in general | OPEN | Section 6 |
| 19 | Finite instances, C-relation at d = 2, fields F_2, F_3, F_5 | COMPUTED | Section 7 |

**The obstacle.** Two problems remain, and they are different. (i) *Existence*: for a general sort, are there switches of bounded length (or, by Lemma 1.2, lifts with the required balance)? The sides of Proposition 1.9 exist in all decided cases, but not in general (Remark 4.4). (ii) *Spanning*: even when extractable vectors exist, BLin^eq = Cog^ex needs a combinatorial argument (Lemma 3.8, [11c] Lemma 7.2). For a real orbit of B this argument is the real main step, which is open without (P).

---

## 1. General tools

**Setting 1.0.** A, G, F, d are as in [11], Setting 2.1. 𝔖_d is the set of relevant imaginaries ([11c], Definition 1.2); for d = 1 it is the set of point-imaginaries. A *support* of y ∈ 𝔖_d is a finite set T ⊆ A of points with G_(T) ⊆ G_y; every y ∈ 𝔖_d has one ([11c], Remark 1.2' (d)). G is oligomorphic, 𝔖_d is a finite union of G-orbits, and for a finite T ⊆ A the group G_(T) has finitely many orbits on 𝔖_d; so G_(T) fixes finitely many elements of 𝔖_d. "Extractable" means "intrinsically extractable" ([11], Definition 2.5).

**Lemma 1.1 (translation).** Let I ⊆ 𝔖_d be a G-orbit, e ∈ I, u ∈ Lin_F I and h ∈ G. If u is extractable at e, then hu is extractable at e, and u is extractable at h(e).

*Proof. We conjugate the operators.* The first claim: replace g by hg in Definition 2.5. For the second, let Y be finite. Apply the definition at e to h^(-1)(Y): there are P and g with g(P(e)) = u and P(h^(-1)(y)) = 0 for every y ∈ Y such that h^(-1)(y) does not define e. Put P' = hPh^(-1) ∈ F[G]. An element y defines h(e) if and only if h^(-1)(y) defines e. So P'(y) = h(P(h^(-1)(y))) = 0 for every y ∈ Y that does not define h(e), and (gh^(-1))(P'(h(e))) = g(P(e)) = u. ∎

**Lemma 1.2 (lifting criterion).** Let I ⊆ 𝔖_d be a G-orbit and e ∈ I. Let t be a tuple of points whose entries contain a support of e. Let Q_t be the G-orbit of t, and φ_t : Q_t → I the G-map with φ_t(t) = e. Let Ψ_t be the set of the G-maps ψ from Q_t onto G-orbits contained in 𝔖_d such that ψ(t) does not define e, and

  B_t = {w ∈ Lin_F Q_t : ψ_*(w) = 0 for every ψ ∈ Ψ_t}.

Then B_t is a G-invariant subspace, and a vector u ∈ Lin_F I is extractable at e if and only if u ∈ φ_{t*}(B_t) for every such tuple t.

*Proof. An operator P is determined on the orbit of t by the vector P(t), and every vector of Lin_F Q_t is of this form.* The map φ_t is well defined since G_(t) ⊆ G_e. A G-map ψ ∈ Ψ_t satisfies "ψ(gt) does not define φ_t(gt)" for every g ∈ G, so the set Ψ_t and the conditions of B_t are G-invariant; each ker ψ_* is a G-invariant subspace. Hence B_t is a G-invariant subspace. The maps ψ_* and φ_{t*} commute with F[G].

(⇒) Let u be extractable at e and fix t. Let Y be the set of the elements of 𝔖_d that t defines; it is finite (Setting 1.0). Take P and g as in Definition 2.5 for Y, and put w = g(P(t)). Then φ_{t*}(w) = g(P(e)) = u. Let ψ ∈ Ψ_t. Then ψ(t) ∈ Y does not define e, so ψ_*(w) = g(P(ψ(t))) = 0. So w ∈ B_t.

(⇐) Let Y be finite. Choose a tuple t whose entries contain a support of e and a support of every y ∈ Y. For y ∈ Y, the map ψ_y(gt) = g(y) is a well-defined G-map, since G_(t) ⊆ G_y. Take w ∈ B_t with φ_{t*}(w) = u. Since Q_t is one orbit, w = Σ_s c_s s with s = g_s(t), and P = Σ_s c_s g_s satisfies P(t) = w. Then P(e) = φ_{t*}(w) = u. If y ∈ Y does not define e, then ψ_y ∈ Ψ_t, and P(y) = ψ_{y*}(P(t)) = 0. Take g = 1. ∎

**Corollary 1.2'.** The set Ext(e) of the vectors that are extractable at e is a G-invariant subspace of Lin_F I. It does not depend on e ∈ I, and Ext(e) = Cog^ex_F(I).

*Proof.* By Lemma 1.2, Ext(e) is an intersection of G-invariant subspaces. For e' = h(e), the tuples for e' are the tuples h(t), with Q_{h(t)} = Q_t, φ_{h(t)} = φ_t and B_{h(t)} = B_t; so Ext(e') = Ext(e). Cog^ex_F(I) is the span of the union of the sets Ext(e'), e' ∈ I, which is Ext(e). ∎

**Corollary 1.2'' (the main step as a lifting problem).** BLin^eq_F(I) = Cog^ex_F(I) holds if and only if, for every u ∈ BLin^eq_F(I) and every tuple t as in Lemma 1.2, there is w ∈ Lin_F Q_t with φ_{t*}(w) = u and ψ_*(w) = 0 for every ψ ∈ Ψ_t such that ker ψ and ker φ_t are incomparable (neither contains the other).

*Proof.* For a G-map ψ from Q_t, ψ(t) defines e if and only if ker ψ ⊆ ker φ_t (as equivalence relations on Q_t). So ψ ∈ Ψ_t if and only if ker ψ ⊄ ker φ_t. If ker ψ ⊋ ker φ_t, then ψ = ψ' ∘ φ_t for a G-map ψ' from I that is not injective, and ψ_*(w) = ψ'_*(u), which is 0 for u ∈ BLin^eq_F(I) (the class sums of u for ker ψ' vanish, and ψ' is the quotient map followed by a bijection). So for a lift w of u ∈ BLin^eq_F(I), w ∈ B_t if and only if the conditions in the statement hold. Apply Lemma 1.2 and Corollary 1.2'; the inclusion Cog^ex ⊆ BLin^eq is [11c], Lemma 3.2 (2). ∎

**Remark 1.2''' (the finite sorts).** Lemma 1.2 explains why the sort X of the three classes of (Q, E, <) with n = 3 has Cog^ex_F(X) = 0 ([11], §4.1). Let t = (a, b, c) with one point in each class and e = [a]. The maps t ↦ b, t ↦ c, t ↦ [b], t ↦ [c] lie in Ψ_t. For w ∈ B_t, let W_σ be the sum of w over the tuples whose classes are (σ_1, σ_2, σ_3), for the six orders σ of the three classes. The conditions say that the sums of W_σ over σ_2 = D and over σ_3 = D vanish for each class D. Then φ_{t*}(w)(D) = Σ_{σ_1 = D} W_σ = Σ_σ W_σ − Σ_{σ_2 = D} W_σ − Σ_{σ_3 = D} W_σ = 0, since Σ_σ W_σ = Σ_D Σ_{σ_2 = D} W_σ = 0. So φ_{t*}(B_t) = 0. The two classes [b], [c] define [a] by elimination; (AD) fails there.

**Lemma 1.3 (push-forward).** Let p : I → I' be a G-map between G-orbits in 𝔖_d. If u is extractable at e, then p_*(u) is extractable at p(e).

*Proof.* If y does not define p(e), then y does not define e, since G_e ⊆ G_{p(e)}. So P and g that work for e and a finite set Y also work for p(e): g(P(p(e))) = p_*(g(P(e))) = p_*(u). ∎

**Lemma 1.4 (difference lemma).** Let I ⊆ 𝔖_d be a G-orbit, and let x ≠ x' in I be such that x − x' ∈ Cog^ex_F(I). Then BLin^eq_F(I) = Cog^ex_F(I).

*Proof. A balanced vector has zero sums over the classes of the relation that the orbit of (x, x') generates.* Let ~ be the equivalence relation on I generated by the G-orbit of the pair (x, x'). It is G-invariant and not equality. Let u ∈ BLin^eq_F(I). Its class sums for ~ vanish. In each class C that meets the support of u, fix c_C ∈ C; then u|_C = Σ_{y ∈ C} u(y)(y − c_C). For y ∈ C there is a chain y = y_0, …, y_k = c_C in which each pair (y_{l−1}, y_l) or (y_l, y_{l−1}) is g(x, x') for some g ∈ G. So y − c_C is a sum of vectors ±g(x − x'), which lie in Cog^ex_F(I) (Lemma 1.1). So u ∈ Cog^ex_F(I). The converse inclusion is [11c], Lemma 3.2 (2). ∎

**Definition 1.5 (switches).** Let e ∈ 𝔖_d and let Y ⊆ 𝔖_d be finite. A *switch of e of length r over Y* is a tuple (π_1, …, π_r) ∈ G^r such that P = (1 − π_r) ∘ ⋯ ∘ (1 − π_1) satisfies P(y) = 0 for every y ∈ Y that does not define e, and P(e) ≠ 0. For K ⊆ {1, …, r}, π_(K) is the composition of the π_k with k ∈ K, the smallest k applied first; so P(e) = Σ_K (−1)^{|K|} π_(K)(e).

The cogs of the note are switches in this sense ([11c], Prop. 4.1), and so are the coordinate cogs of [11c], Prop. 5.3 (length |M(e)|). A switch of length 1 over Y exists if and only if the elements of Y that do not define e do not define e together (take π_1 in their pointwise stabiliser with π_1(e) ≠ e). So, for d = 1 and e not fixed by G, switches of length 1 over every Y exist at e exactly when (D2) of [11a] holds at e.

**Lemma 1.6 (compactness).** Let e ∈ I ⊆ 𝔖_d. Suppose that there is a finite set Σ of G-orbits of vectors of Lin_F I such that, for every finite Y ⊆ 𝔖_d, some P ∈ F[G] satisfies P(y) = 0 for every y ∈ Y that does not define e, and P(e) lies in an orbit of Σ and is not 0. Then Cog^ex_F(I) contains a non-zero vector of an orbit of Σ. This applies when e has switches of length at most r over every Y, with Σ the orbits of the non-zero vectors with at most 2^r terms and integer coefficients of absolute value at most 2^r.

*Proof. The admissible orbits form a decreasing family of non-empty subsets of a finite set.* For finite Y, let T(Y) ⊆ Σ be the set of the orbits Ω such that some P as in the statement has P(e) ∈ Ω. It is not empty, and T(Y') ⊆ T(Y) for Y ⊆ Y'. If no Ω lay in every T(Y), choose Y_Ω with Ω ∉ T(Y_Ω) for each Ω ∈ Σ; then T(∪_Ω Y_Ω) = ∅, a contradiction. Fix Ω in every T(Y) and u ∈ Ω. For every Y there is P with P(e) ∈ Ω, so some g maps P(e) to u. So u is extractable at e. For switches of length at most r, P(e) has at most 2^r terms with such coefficients, and G has finitely many orbits on I^{2^r}; so these vectors form finitely many orbits. ∎

**Lemma 1.7 (non-defining supports).** Assume (AD) for sets with one element. Let e, y ∈ 𝔖_d, and suppose that y does not define e. Then y has a support that does not define e.

*Proof. If all translates of one support defined e, this support would define infinitely many conjugates of e.* Let T be a support of y. By (AD), the orbit of e under G_y is infinite. For g ∈ G_y, the set g(T) is a support of y, since G_(g(T)) = gG_(T)g^(-1) ⊆ G_y. Suppose that every g(T) defines e. Then T defines g^(-1)(e) for every g ∈ G_y. So G_(T) fixes infinitely many elements of the orbit of e. This contradicts Setting 1.0. ∎

**Remark 1.8 (where the Ramsey property enters).** In Sections 1 and 2 the Ramsey property enters only through (AD), in Lemma 1.7. In Section 3 it enters through (AD), through Theorem B, and through [11b], Corollary 4.8 (the real main step on the increasing pairs of the C-relation, proved there with twin rules and the pivot property). The facts of [11b] on the C-relation that Section 3 uses besides ((F1) to (F6), Lemmas 2.5, 4.5, 4.6) do not use the Ramsey property.

**Proposition 1.9 (two-sided point-imaginaries).** Assume (AD). Let I ⊆ 𝔖_d be a G-orbit. Suppose that there are maps U, V from I to the set of subsets of A such that, for all e, e' ∈ I and g ∈ G:
- (a) U(ge) = gU(e) and V(ge) = gV(e); the sets U(e) and V(e) are disjoint and not empty;
- (b) a finite set T ⊆ A defines e if and only if T meets U(e) and T meets V(e);
- (c) if e ≠ e' and V(e) ∩ V(e') ≠ ∅, then U(e) ∪ V(e) ⊆ V(e') or U(e') ∪ V(e') ⊆ V(e).

Then Cog^ex_F(I) contains a vector a − b with a ≠ b in I, and BLin^eq_F(I) = Cog^ex_F(I), for every field F.

*Proof. The first move fixes the supports that miss U(e) and moves e; the second fixes the supports that miss V(e) and their images, and moves e or its first image; the nesting (c) makes one of the two possible.* Fix e ∈ I and a finite Y ⊆ 𝔖_d; let Y' be the set of the elements of Y that do not define e. By Lemma 1.7, each y ∈ Y' has a support T_y that does not define e; by (b), T_y misses U(e) or misses V(e). Let Y'_1 be the set of the y ∈ Y' with T_y ∩ U(e) = ∅, and Y'_2 = Y' \ Y'_1; then T_y ∩ V(e) = ∅ for y ∈ Y'_2. Choose v ∈ V(e) and u ∈ U(e), and put

  T_1 = {v} ∪ ∪_{y ∈ Y'_1} T_y,   T_2 = {u} ∪ ∪_{y ∈ Y'_2} T_y.

By (a), T_1 ∩ U(e) = ∅ and T_2 ∩ V(e) = ∅.

*Step 1.* By (b), T_1 does not define e. Choose π_1 ∈ G_(T_1) with e_1 = π_1(e) ≠ e. Then v = π_1(v) ∈ V(e_1) by (a), so V(e) ∩ V(e_1) ≠ ∅, and (c) applies to e and e_1. Let M = T_2 ∪ π_1(T_2). Note that π_1(T_2) ∩ V(e_1) = π_1(T_2 ∩ V(e)) = ∅, and that π_1(u) ∈ U(e_1).

*Step 2, case U(e) ∪ V(e) ⊆ V(e_1).* Then π_1(T_2) ∩ V(e) = ∅, so M ∩ V(e) = ∅, and M does not define e. Choose π_2 ∈ G_(M) with π_2(e) ≠ e. Since u ∈ U(e) ⊆ V(e_1) and π_1(u) ∈ U(e_1), the set {u, π_1(u)} ⊆ M defines e_1 by (b); so π_2(e_1) = e_1.

*Step 2, case U(e_1) ∪ V(e_1) ⊆ V(e).* Then T_2 ∩ V(e_1) ⊆ T_2 ∩ V(e) = ∅, so M ∩ V(e_1) = ∅, and M does not define e_1. Choose π_2 ∈ G_(M) with π_2(e_1) ≠ e_1. Since u ∈ U(e) and π_1(u) ∈ U(e_1) ⊆ V(e), the set {u, π_1(u)} defines e; so π_2(e) = e.

*Step 3: the switch.* Let P = (1 − π_2) ∘ (1 − π_1), so P(z) = z − π_1(z) − π_2(z) + π_2π_1(z). In the first case P(e) = e − π_2(e); in the second case P(e) = π_2(e_1) − e_1. In both cases P(e) = a − b with a ≠ b. Let y ∈ Y'_1. Then π_1 fixes T_y, so π_1(y) = y and P(y) = 0. Let y ∈ Y'_2. Then π_2 fixes T_y ∪ π_1(T_y) ⊆ M, so π_2(y) = y and π_2(π_1(y)) = π_1(y), and P(y) = (1 − π_2)(y − π_1(y)) = 0.

*Step 4.* G has finitely many orbits on pairs of distinct elements of I. By Lemma 1.6 (with Σ the orbits of the vectors a − b, a ≠ b), some a_0 − b_0 with a_0 ≠ b_0 is extractable. Lemma 1.4 gives BLin^eq_F(I) = Cog^ex_F(I). ∎

**Lemma 1.10 (spanning in rank two).** Let X ⊆ S × T, and let ≺ be a strict partial order on S. Suppose:
- (P2) if s ≠ s' and (s, t), (s', t) ∈ X for some t, then s ≺ s' or s' ≺ s; and if s ≺ s', then (s, t'') ∈ X implies (s', t'') ∈ X for every t''.

Let u : X → F have finite support, and zero sums over each row {(s, t) ∈ X} (s fixed) and each column {(s, t) ∈ X} (t fixed). Then u is a linear combination of the *rectangles* q(s, s'; t, t') = (s, t) − (s', t) − (s, t') + (s', t'), where s ≺ s', t ≠ t', and (s, t), (s, t'), (s', t) ∈ X (then also (s', t') ∈ X).

*Proof. We remove the entries of a ≺-minimal row one at a time.* Let N_u be the finite set of the s with a non-zero entry in row s. If N_u = ∅, then u = 0. Otherwise let s* be a ≺-minimal element of N_u. Its row has zero sum and a non-zero entry, so it has non-zero entries at (s*, t_1) and (s*, t_2), t_1 ≠ t_2. The column t_1 has zero sum, so u(s', t_1) ≠ 0 for some s' ≠ s*. By (P2), s* and s' are comparable, and s' ⊀ s* since s' ∈ N_u and s* is minimal; so s* ≺ s', and (s', t_2) ∈ X by (P2). Replace u by u − u(s*, t_1) q(s*, s'; t_1, t_2). The new vector has zero row and column sums, its entry at (s*, t_1) is 0, and it differs from u only at (s*, t_2), (s', t_1), (s', t_2). So N_u does not grow, s* stays minimal while its row is not zero, and the number of non-zero entries in the row s* decreases. Induction on |N_u| and on this number ends with u = 0. ∎

[11c], Lemma 7.2, is the case X = {(x, y) ∈ R × K : x < y} with s ≺ s' if and only if s > s'. Lemma 1.10 is the spanning half of the main step for a sort with two "coordinates" p, q; with extractable rectangles it gives BLin^eq = Cog^ex (Lemma 3.8, Example 4.1).

*Check of Proposition 1.9 against the counterexamples (does it prove too much?).* For the sort of the three classes of (Q, E, <), n = 3, a set of points defines the class C if it meets C or meets both other classes; this is not of the form (b). For the ordered pairs (C, D) of classes of (Q, E, <), n = ω, d = 2, (a) and (b) hold with U = C and V = D, but (c) fails: for e = (C, D) and e' = (C', D), neither C ∪ D ⊆ D nor C' ∪ D ⊆ D. For real tuples (a, b), (b) holds with U = {a}, V = {b}, and (c) fails in the same way. So Proposition 1.9 says nothing about these orbits, as it must: there differences are not balanced.

---

## 2. Coordinates

**Proposition 2.1 (no coordinate set).** Let B be the convexly ordered binary branching C-relation (Section 3) and A = B_2[Q] its blow-up at level 2 ([11a], Definition 5.1). Then A is homogeneous, has no algebraicity, its age is a Ramsey class, and A has no coordinate set for d = 1 in the sense of [11c], Definition 5.1. FALSE is therefore the statement "every Ramsey structure with no algebraicity has a coordinate set".

*Proof. All points of A must be coordinates; a node needs a coordinate that it defines; and two points that define the node, but neither of which defines this coordinate, violate (C2).* The first sentence is [11a], Proposition 5.2 (1), (3), with the Ramsey property of B ([Bod12], Example 8.1.8, CITED in [11b] §4.2). Let ρ : G → Aut(B) and N = ker ρ be as there. By [11a], Prop. 5.2 (4), (6), every point-imaginary of A is a point of A or an imaginary of B on which G acts through ρ; N fixes the latter and is transitive on each fibre. Suppose that 𝒞 is a coordinate set.

(1) *Every point a of A lies in 𝒞.* By (C1), co(a) defines a. An element of co(a) is defined by a. A point defined by a is a, since A has no algebraicity. If a ∉ 𝒞, then co(a) consists of imaginaries of B; N fixes them and moves a; so co(a) does not define a, a contradiction.

(2) Let n be a node of B (an element of the sort Z of Section 3). By (C1), co(n) defines n. G moves n, so some w ∈ co(n) is not fixed by G; and w is defined by n.

(3) Choose leaves u_1 < x_1 < x_2 < u_2 with x_1 ∈ L_n and x_2 ∈ R_n, and points a_1 = ((u_1, x_1), r_1), a_2 = ((x_2, u_2), r_2) of A. By (1), a_1, a_2 ∈ 𝒞. The group G_(a_1, a_2) fixes x_1 and x_2 through ρ, hence fixes n (Lemma 3.2 (2)), hence w. So the orbit of w under G_(a_1, a_2) is finite. By (C2), a_1 or a_2 defines w; say a_1 (the other case is the same).

(4) Then G_w contains the subgroup H generated by G_{a_1} and G_n. It contains N, and ρ(H) is generated by Aut(B)_{(u_1, x_1)} and Aut(B)_n. The pair (u_1, x_1) does not define n, since u_1, x_1 ∉ R_n (Lemma 3.2 (2)). Aut(B) is primitive on the nodes (Lemma 3.4), so Aut(B)_n is a maximal subgroup, and ρ(H) = Aut(B). Since N ⊆ H, H = G. So G fixes w, contrary to (2). ∎

In terms of [11c-c], R2: the nodes are "spread out", and the argument of R2 applies with the points a_1, a_2 in place of the leaves.

**Remark 2.2 (the two suggestions of Strategy A for the spread-out case).** Let e = p(a) for a G-map p : Q → I from the orbit Q of a tuple a, with ker p ≠ equality.
- *Push-forwards of cogs.* By [11b], Lemma 2.3 and Corollary 2.4, every cog of Q has zero sums over the classes of ker p, so p_*(Cog_F(Q)) = 0. Push-forwards of extractable vectors are extractable (Lemma 1.3), but the cogs of a representing orbit give nothing.
- *Moves of one entry of a representative.* Let P = Π_j (1 − π_j) for a switch of a over a set D. If D contains a member a' ≠ a of e and a_j ∉ a', then π_j fixes e, and P(e) = 0 ([11b], Lemma 2.3). In the C-relation this happens for every representative (x_1, x_2) of e = n once Y' = {u, u', w} with u ≠ u' in L_n and w ∈ R_n: one of u, u', say u, differs from x_1, and a' = (u, w) is a member of n that does not contain x_1. The switch of Proposition 1.9 instead moves all points of the support on one side of n at once: π_1 fixes the side V(n) = R_n and everything outside, and moves the side L_n. So the right analogue of "one entry" is "one side relative to the support".

**Remark 2.3 (what the Ramsey property gives for coordinates).** (i) A G-equivariant choice of a minimal defining set of points is impossible for a node: it would be a G-map from Z to finite sets of leaves, so a node would define a leaf. (ii) What the Ramsey property does give is (AD), used through Lemma 1.7: the non-defining finite sets of points are the right replacement for "coordinates that do not define x". (iii) Extreme amenability of G_e gives G_e-equivariant choices relative to a finite set D, as twin rules do (`lem:twin-rule-exists`); none of the proofs of this report needs them.

**Remark 2.4 (sorts with coordinates; [11c], Remark 5.5).** Under (C1) to (C3) and a G-invariant linear order on each sort ([11d], Lemma 4.1, unchecked), e is interdefinable with the tuple of its free coordinates, so the sort is isomorphic to an orbit of tuples of coordinates. The arguments of [11b], Section 2, carry over to such orbits with "fix D \ {a_j}" replaced by "fix the elements of D that do not define a_j", which is what (C2) provides. I have not written this out. Even then the main step on such an orbit is a real main step for tuples of coordinates. The case 𝒞 = A is the case of a structure with least supports up to length d ([11c], Example 5.2 (a)), and there it is the real main step BLin = Cog on the orbits of length at most d; with least supports only up to length d this is open (row 82 of [11]; Chapter 4 needs least supports for all lengths). So the reduction of Strategy A step (3) to an auxiliary structure does not avoid an open real main step. OPEN.

---

## 3. The C-relation at level 2

### 3.1 The structure and its nodes

Let A = (L; C, <) be the convexly ordered binary branching C-relation of [11b], §4.2, with the facts (F1) to (F6) there (checked in [11b-c], §3.4). Its age is a Ramsey class ([Bod12], Example 8.1.8; CITED), it has no algebraicity, and G = Aut(A) is transitive on the set O of increasing pairs (F6). In this section "points" are leaves. For x ∈ L and X ⊆ L finite, K_X(x) and ~_x are as in (F2), (F3).

**Definition 3.1.** On O let R_1, R_2 be the relations of [11b], Definition 1.2 (S = ∅), and Ξ = R_1 ∨ R_2. By [11b], Lemma 4.6 (m = 2, S = ∅) and Lemma 4.5, the Ξ-class of (x, y) ∈ O is L_n × R_n with L_n = K_{{y}}(x) and R_n = K_{{x}}(y) disjoint, the R_1-class of (x, y) is L_n × {y}, and the R_2-class is {x} × R_n. A *node* is a Ξ-class n; we put D_n = L_n ∪ R_n and write n = n(x, y). Let Z = O/Ξ be the set of nodes, Y_1 = O/R_1, identified with the set of pairs (n, y) with y ∈ R_n, and Y_2 = O/R_2 = {(x, n) : x ∈ L_n}. For nodes n ≠ m write n < m if D_n ⊆ D_m.

**Lemma 3.2 (standard facts).**
1. L_n < R_n (every element of L_n is smaller than every element of R_n), and D_n is an interval of (L, <). For g ∈ G, g(L_n) = L_{g(n)} and g(R_n) = R_{g(n)}.
2. A finite set T ⊆ L defines a leaf z if and only if z ∈ T. It defines a node n if and only if T ∩ L_n ≠ ∅ and T ∩ R_n ≠ ∅.
3. Let n ≠ m be nodes. If D_n ∩ D_m ≠ ∅, then n < m or m < n. If n < m, then D_n ⊆ L_m or D_n ⊆ R_m.
4. Two tuples of leaves with the same order and the same C-relations lie in one G-orbit.
5. There is a bijection μ of L that preserves C and reverses <. Then μGμ^(-1) = G, and μ maps the node n(x, y) to n(μ(y), μ(x)), L_n onto R_{μ(n)} and R_n onto L_{μ(n)}.

*Proof. Parts 1 and 3 hold in the finite tree spanned by the leaves involved; part 2 inserts new leaves into a finite tree; parts 4 and 5 are homogeneity and the uniqueness of Fraïssé limits.* For a finite F ⊆ L, the structure on F is the leaf set of a finite binary tree with a convex order ([11b], §4.2). If x, y ∈ F with x < y, then for s ∈ F: s ∈ L_n if and only if s = x or C(y; s, x), that is, s lies below the child of the node ν = yca(x, y) of this tree that contains x; and s ∈ R_n if and only if s lies below the other child. So D_n ∩ F is the set of the leaves of F below ν.

(1) The class L_n × R_n consists of increasing pairs, so L_n < R_n. D_n ∩ F is the set of leaves below one node, an interval of F by convexity; F is arbitrary, so D_n is an interval. An automorphism maps the class n = L_n × R_n onto the class g(n), and the first and second entries of the pairs of a class are its two factors.

(2) Leaves: no algebraicity. If u ∈ T ∩ L_n and w ∈ T ∩ R_n, then (u, w) ∈ n, so G_(T) ⊆ G_n. Conversely, suppose that T ∩ L_n = ∅ (the case T ∩ R_n = ∅ follows by part 5). Choose x ∈ L_n, and y ∈ R_n with y ∈ T if T ∩ R_n ≠ ∅. Let X = T ∪ {y} and F = X ∪ {x}. In the tree of F, the leaf x is the only leaf of F in L_n, so it is a child of ν = yca(x, y). For k ≥ 1, let F_k be the finite tree obtained from the tree of F by replacing ν with a chain ν_k > ⋯ > ν_1, where ν_1 has the children x_1 and the old right child of ν, ν_i has the children x_i and ν_{i−1} (i ≥ 2), and ν_k takes the place of ν; the order puts x_k < ⋯ < x_1 directly before the leaves of the old right subtree. This is a convexly ordered binary tree, and deleting all x_j with j ≠ i gives the tree of F with x_i in place of x. By the extension property (F1), F_k embeds into A over X. By part 4, the map that fixes X and sends x to x_i extends to π_i ∈ G_(X), and π_i(n) = n(x_i, y) is the node ν_i. These k nodes are distinct. So the orbit of n under G_(X) ⊆ G_(T) is infinite, and T does not define n.

(3) Let x ∈ L_n, y ∈ R_n, u ∈ L_m, w ∈ R_m, and z ∈ D_n ∩ D_m. In the tree of F = {x, y, u, w, z}, the nodes ν = yca(x, y) and ν' = yca(u, w) lie above z, so they are comparable. They differ: if ν = ν', then u and x lie below one child of ν and y and w below the other, so (u, w) ∈ L_n × R_n and m = n. Say ν lies strictly below ν' (otherwise exchange n and m). For a finite F' ⊇ F, the tree of F is the subtree of the tree of F' spanned by F, so ν stays strictly below ν' in the tree of F'. Let s ∈ D_n and F' = F ∪ {s}. Then s lies below ν, hence below ν', so s ∈ D_m; and s lies below the child of ν' that contains ν, which is determined by F. So D_n ⊆ D_m, and D_n ⊆ L_m or D_n ⊆ R_m. Also D_n ≠ D_m: one of u, w lies below the child of ν' that does not contain ν, so it lies in D_m \ D_n. Hence D_n ∩ D_m ≠ ∅ implies D_n ⊊ D_m or D_m ⊊ D_n; < is a strict partial order; and if n < m, then ν lies below ν' in the tree of F, and D_n lies in one factor of m.

(4) A is homogeneous ([11b], (F1)).

(5) The structure (L; C, >) is countable and homogeneous, and its age is the class of mirror images of the structures in the age of A, which is the same class. By Fraïssé's theorem it is isomorphic to A; an isomorphism μ : (L; C, >) → (L; C, <) is the required bijection. Conjugation by μ maps automorphisms to automorphisms. The pair (μ(y), μ(x)) is increasing, and μ maps K_{{y}}(x) onto K_{{μ(y)}}(μ(x)), which is the right factor of n(μ(y), μ(x)). ∎

**Lemma 3.3 (orbits of configurations).** Each of the following sets is one G-orbit: (i) the triples (n, m, y) of two nodes n < m and a leaf y with y ∈ R_n ∩ R_m; (ii) the triples (n, y, y') with y < y' in R_n; (iii) for each of the six types below, the pairs (a, b) of distinct nodes of this type: a < b with D_a ⊆ L_b; a < b with D_a ⊆ R_b; the two converse types; D_a ∩ D_b = ∅ with D_a < D_b; and its converse. Every pair of distinct nodes has one of the six types. (iv) The quadruples (ℓ, υ, y, y') of nodes ℓ < υ and leaves y < y' with y, y' ∈ R_ℓ ∩ R_υ.

*Proof. Each configuration is given by a tuple of leaves of one order and tree type, and conversely.* (i) Take x ∈ L_n and x' ∈ L_m. By Lemma 3.2 (3), D_n ⊆ R_m. So x' < x < y, n = n(x, y), m = n(x', y), and C(x'; x, y). Every triple of leaves x' < x < y with C(x'; x, y) arises in this way from a triple (n, m, y) of (i). By Lemma 3.2 (4) these leaf triples form one orbit; so the triples of (i) do. (ii) Take x ∈ L_n: x < y < y' with C(x; y, y'), one type. (iii) By Lemma 3.2 (1), (3), two distinct nodes are comparable, or their sets D are disjoint intervals; this gives the six types. For a < b with D_a ⊆ L_b: leaves u ∈ L_a, v ∈ R_a and w ∈ R_b give a = n(u, v), b = n(u, w), u < v < w and C(w; u, v); one type; conversely, every leaf triple u < v < w with C(w; u, v) gives a pair (n(u, v), n(u, w)) of this type. The other types are similar (for disjoint D_a < D_b: u < v < u' < v' with C(u; u', v'), C(v; u', v'), C(u'; u, v), C(v'; u, v)). (iv) Take x_υ ∈ L_υ, x_ℓ ∈ L_ℓ: x_υ < x_ℓ < y < y', with the tree in which yca(y, y') lies below ℓ = yca(x_ℓ, y), which lies below υ = yca(x_υ, x_ℓ); one type. ∎

**Lemma 3.4 (primitivity).** G is primitive on L and on Z.

*Proof.* On L: (F6). On Z: by Lemma 3.3 (iii), it suffices that each of the six orbital graphs on Z is connected. Let a ≠ c be nodes. We first find a node q with D_a ∪ D_c ⊆ D_q. If D_a ∩ D_c ≠ ∅, then a and c are comparable (Lemma 3.2 (3)); let q be the larger one. Otherwise choose s ∈ D_a and s' ∈ D_c, and let q be the node of the increasing pair with entries s, s'. Then s ∈ D_q ∩ D_a, so q and a are comparable or equal; s' ∈ D_q \ D_a, so a < q. In the same way c < q. Let q = n(x, y). By (F1) (homogeneity and the age 𝒞 give the extension property over {x, y}) there is a leaf w > y with C(w; x, y). Let b = n(x, w). The sets D_q and D_b contain x, so q and b are comparable (Lemma 3.2 (3)); w ∈ D_b \ D_q, so q < b; and x ∈ L_b, so D_q ⊆ L_b. So a < b and c < b with D_a, D_c ⊆ L_b: a and c are joined by two steps of the first type. For the second type use a leaf w < x with C(w; x, y) and b = n(w, x). For the disjoint types use two leaves y < w < w' such that the tree of {x, y, w, w'} has the shape ((x, y), (w, w')) (that is, C(w; x, y) and C(x; w, w')), and b = n(w, w'); then D_b ∩ D_q = ∅ and D_q < D_b, so D_a < D_b and D_c < D_b. ∎

**Lemma 3.5 (the relevant orbits at d = 2).** The G-invariant equivalence relations on O are the seven relations: equality, R_1, R_2, Ξ, a_1 ("same first entry"), a_2 ("same second entry"), and O × O. So the relevant G-orbits at d = 2 are, up to isomorphism, O, Y_1, Y_2, Z, L (twice: the quotients by a_1 and a_2) and the orbit with one element.

The proof uses the extractable vectors of Propositions 3.6 and 3.7 over F = Q; those proofs do not use Lemma 3.5. (COMPUTED also: `imaginaries_tests sorts crel 2` lists exactly these seven relations; [11d], R1, and [11], §8; rerun in Section 7.)

*Proof. An extractable vector has zero sums over the classes of every invariant relation; this forces the relation to contain one of the two fibrations.* Let ~ be an invariant equivalence relation on O other than equality. By [11b], Lemma 2.5, ~ contains R_1 or R_2; by Lemma 3.2 (5), we may assume that ~ ⊇ R_1. Then ~ is the preimage of an invariant relation ≈ on Y_1. Suppose ≈ is not equality. Let F = Q. By Proposition 3.7 and Lemma 1.1, Cog^ex_Q(Y_1) contains a vector r = (n, y) − (n_1, y) − (n, y') + (n_1, y') with n ≠ n_1 comparable, y ≠ y' and y, y' ∈ R_n ∩ R_{n_1}, and these four elements are distinct. By [11c], Lemma 3.2 (2), the sum of r over the ≈-class of (n, y) is 0. Over Q this sum is 1 + ε_1 − ε_2 − ε_3 with ε_i ∈ {0, 1}, so the class contains (n_1, y) or (n, y').

In the first case, ≈ contains the orbit of ((n, y), (n_1, y)), which by Lemma 3.3 (i) consists of all pairs ((m, z), (m', z)) with m < m' and z ∈ R_m ∩ R_{m'} (or all converse pairs). For a fixed z, the nodes m with z ∈ R_m are pairwise comparable (Lemma 3.2 (3)). So ≈ contains "same y". Then ≈ is the preimage of an invariant relation on L under (m, z) ↦ z; by Lemma 3.4 it is "same y" or everything.

In the second case, ≈ contains, by Lemma 3.3 (ii), all pairs ((m, z), (m, z')) with z < z' in R_m (or all converse pairs). So ≈ contains "same n", and it is the preimage of an invariant relation on Z under (m, z) ↦ m; by Lemma 3.4 it is "same n" or everything.

So ≈ is equality, "same n", "same y" or everything, and ~ is R_1, Ξ, a_2 or O × O. With R_2 we get R_2, Ξ, a_1 or O × O. The quotients are O, Y_1, Y_2, Z, L and the orbit with one element; O/a_1 and O/a_2 are isomorphic to L by (x, y) ↦ x and (x, y) ↦ y. ∎

### 3.2 The nodes

**Proposition 3.6.** Let F be a field. Some difference a − b of distinct nodes is intrinsically extractable, and BLin^eq_F(Z) = Cog^ex_F(Z).

*Proof.* We apply Proposition 1.9 to I = Z with U(n) = L_n and V(n) = R_n. (AD) holds since the age is a Ramsey class ([11a], Lemma 2.3). Condition (a) is Lemma 3.2 (1) and Definition 3.1; (b) is Lemma 3.2 (2). For (c), let n ≠ m with R_n ∩ R_m ≠ ∅. By Lemma 3.2 (3), say n < m (the other case is symmetric); then D_n ⊆ L_m or D_n ⊆ R_m, and D_n meets R_m, so U(n) ∪ V(n) = D_n ⊆ R_m = V(m). ∎

In the proof of Proposition 1.9 for a node n: π_1 fixes the leaves of the supports that miss L_n and one leaf of R_n, and moves n along the path above that leaf; π_2 then moves the other side. If π_1(n) lies above n, then P(n) = n − π_2(n); if it lies below, then P(n) = π_2(n_1) − n_1. No single entry of a representative is moved alone.

### 3.3 The orbits Y_1 and Y_2

**Proposition 3.7.** Let F be a field. Some vector

  r = (n, y) − (n_1, y) − (n, y') + (n_1, y')

with n ≠ n_1 comparable nodes, y ≠ y' leaves and y, y' ∈ R_n ∩ R_{n_1} is intrinsically extractable in Y_1.

*Proof. The first move fixes y and the supports that miss L_n, and moves n; the second fixes n, n_1 and the supports that do not contain y, and moves y.* Let e = (n, y) ∈ Y_1.

*Definability.* A finite set T ⊆ L defines e if and only if y ∈ T and T ∩ L_n ≠ ∅. Indeed, e defines y and n (through the G-maps (m, z) ↦ z and (m, z) ↦ m), so if T defines e, then y ∈ T and T meets L_n and R_n (Lemma 3.2 (2)). Conversely, if y ∈ T and u ∈ T ∩ L_n, then (u, y) ∈ L_n × {y} = e, so G_(T) ⊆ G_e.

Let Y be finite and Y' the set of its elements that do not define e. By Lemma 1.7, each z ∈ Y' has a support T_z that does not define e; so y ∉ T_z (type A) or y ∈ T_z and T_z ∩ L_n = ∅ (type B). Choose x ∈ L_n and y_0 ∈ R_n \ {y}, and put

  T_B = {y} ∪ ∪_{z of type B} T_z,   T_A = {x, y_0} ∪ ∪_{z of type A} T_z.

Then T_B ∩ L_n = ∅ and y ∉ T_A.

*Step 1.* T_B does not define n (Lemma 3.2 (2)). Choose π_1 ∈ G_(T_B) with n_1 = π_1(n) ≠ n. Then π_1(e) = (n_1, y), and y ∈ R_n ∩ R_{n_1} by Lemma 3.2 (1).

*Step 2.* Let M = T_A ∪ π_1(T_A). Since π_1 fixes y and y ∉ T_A, y ∉ M. So M does not define y (Lemma 3.2 (2)); choose π_2 ∈ G_(M) with y' = π_2(y) ≠ y. The set {x, y_0} meets L_n and R_n, and {π_1(x), π_1(y_0)} meets L_{n_1} and R_{n_1}; so π_2 fixes n and n_1, and y' ∈ R_n ∩ R_{n_1}.

*Step 3.* With P = (1 − π_2) ∘ (1 − π_1), P(e) = (n, y) − (n_1, y) − (n, y') + (n_1, y') = r, a vector with four distinct terms. If z ∈ Y' is of type B, then π_1 fixes T_z, so P(z) = 0. If z is of type A, then π_2 fixes T_z ∪ π_1(T_z) ⊆ M, so P(z) = (1 − π_2)(z − π_1(z)) = 0. So (π_1, π_2) is a switch of e of length 2 over Y. The nodes n, n_1 contain y in their right factors, so they are comparable (Lemma 3.2 (3)). Lemma 1.6 gives an extractable vector of this form. ∎

**Lemma 3.8 (rectangles).** Let u ∈ Lin_F Y_1 have zero sums over each set {(n, z) : z ∈ R_n} (n fixed) and over each set {(m, y) : y ∈ R_m} (y fixed). Then u is a linear combination of the vectors

  q(n, n'; y, y') = (n, y) − (n', y) − (n, y') + (n', y')

with nodes n < n', D_n ⊆ R_{n'}, and leaves y ≠ y' in R_n.

*Proof.* Apply Lemma 1.10 with S = Z, T = L, X = Y_1 and ≺ = <. (P2): if (n, t), (n', t) ∈ Y_1 with n ≠ n', then t ∈ D_n ∩ D_{n'}, so n < n' or n' < n (Lemma 3.2 (3)); if n < n', then D_n meets R_{n'} (at t), so D_n ⊆ R_{n'}, and t'' ∈ R_n implies t'' ∈ R_{n'}. The rectangles of Lemma 1.10 are the vectors q of the statement, since n < n' and R_n ∩ R_{n'} ≠ ∅ give D_n ⊆ R_{n'}. ∎

**Proof that BLin^eq_F(Y_1) = Cog^ex_F(Y_1) and BLin^eq_F(Y_2) = Cog^ex_F(Y_2).** The relations "same n" and "same y" on Y_1 are G-invariant and not equality; so every u ∈ BLin^eq_F(Y_1) satisfies the hypothesis of Lemma 3.8. By Lemma 3.3 (iv), the configurations (ℓ, υ, y, y') of Lemma 3.8 form two G-orbits, exchanged by exchanging y and y', and q(ℓ, υ; y', y) = −q(ℓ, υ; y, y'). The vector r of Proposition 3.7 is ±q(ℓ, υ; y, y') for ℓ = min(n, n_1), υ = max(n, n_1) (and D_ℓ ⊆ R_υ by Lemma 3.2 (3)). So every vector q of Lemma 3.8 is ± a translate of r, and lies in Cog^ex_F(Y_1) (Lemma 1.1). So BLin^eq_F(Y_1) ⊆ Cog^ex_F(Y_1), and the converse is [11c], Lemma 3.2 (2). The bijection μ of Lemma 3.2 (5) conjugates G to G, maps Y_1 onto Y_2 (by (n, y) ↦ (μ(y), μ(n))), and preserves "defines", BLin^eq and Cog^ex; this gives the claim for Y_2. ∎

### 3.4 The theorem

**Theorem 3.9.** Let A be the convexly ordered binary branching C-relation and F a field. Then BLin^eq_F(I) = Cog^ex_F(I) for every relevant G-orbit I at d = 2 with at least two elements, and W = W^eq for every equivariant subspace W ⊆ Lin_F binom(A, 2).

*Proof. We check the hypotheses of Theorem B ([11c], Theorem 4.4) orbit by orbit.* (AD) holds since the age is a Ramsey class. By Lemma 3.5, the relevant orbits with at least two elements are, up to isomorphism, L, O, Y_1, Y_2 and Z. Hypothesis (a) of Theorem B: for L this is (O2) ([11b], Proposition 2.7, S = ∅); for O it is [11b], Corollary 4.8 (checked). Hypothesis (b): Propositions 3.6 and 3.7 with Lemma 3.8. Theorem B gives W = W^eq. For L and O, Cog_F ⊆ Cog^ex_F ⊆ BLin^eq_F by [11c], Proposition 4.1 and Lemma 3.2, so equality holds there too. ∎

By [11b], after Corollary 4.8 (row 58 of [11]), W ≠ Ŵ for some W at d = 2. So the C-relation is a second Ramsey structure, after (Q², E, <_lex), where W = W^eq at d = 2 although W ≠ Ŵ.

**Corollary 3.10.** Let A' = C_2[Q] be the blow-up of the C-relation at level 2. Then W = W^eq for every equivariant W ⊆ Lin_F binom(A', 1), A' has no coordinate set (Proposition 2.1), and BLin^eq_F(X) = Cog^ex_F(X) for every sort X of A' with at least two elements.

*Proof.* For W = 0, W^eq = 0, since the coefficient of v at the orbit of points of A' contains v itself. The C-relation has one orbit of increasing pairs. So a non-zero equivariant W ⊆ Lin_F A' contains ker q ([11a], Prop. 5.2 (5)), W = q^(-1)(q(W)), and W = W^eq if and only if q(W) = q(W)^eq ([11a], Prop. 5.2 (6)); Theorem 3.9 gives the latter. For the sorts: by [11a], Prop. 5.2 (4), (6), the sorts of A' are the orbit of points of A' and, up to isomorphism, the relevant orbits of the C-relation at level 2. For the orbit of points, BLin^eq_F = Cog_F ⊆ Cog^ex_F by (O2) and [11c], Prop. 4.1. For the others, the claim of [11], Remark 3.8 (PROVED there, unchecked) says that BLin^eq_F and Cog^ex_F are the same in A' and in the C-relation; Theorem 3.9 applies. ∎

So Problem 5.2 holds for a Ramsey structure with no algebraicity that has no coordinate set, and in which (D2) fails.

---

## 4. Tests

**Example 4.1 (Ord_2[Q]).** Let A = Ord_2[Q]. Its sorts with at least two elements are the orbit of points, the sort Z ≅ binom(Q, 2) of the fibres, and the sort Q of first (or second) entries ([11a], Prop. 5.2 (4), (6), and Ex. 5.5). On Q, (D2) holds at every element: a finite set of point-imaginaries defines q ∈ Q only if one of them has q as an entry; so twin differences are extractable ([11c], Rem. 3.7), and BLin^eq = Cog^ex by Lemma 1.4. On Z, let e = (a, b). A finite set of points of A defines e if and only if the entries of its fibres contain a and b. Proposition 1.9 does not apply ((c) fails, as for real pairs), but its proof with two moves does: let T_1 (resp. T_2) be the union of the non-defining supports whose fibres miss a (resp. contain a but miss b), together with a point whose fibre contains b but not a (resp. a but not b). Choose π_1 ∈ G_(T_1) with ρ(π_1)(a) = a' ≠ a, and π_2 ∈ G_(T_2 ∪ π_1(T_2)) with ρ(π_2)(b) = b' ≠ b. This is possible: the fibre entries of T_1 do not contain a, and those of T_2 ∪ π_1(T_2) do not contain b (ρ(π_1) fixes b); Ord has no algebraicity; and for h ∈ Aut(Q, <) that fixes the fibre entries of a finite set T of points, σ(h) ∈ G_(T) ([11a], Prop. 5.2 (2)). Then P(e) = (a, b) − (a', b) − (a, b') + (a', b'), with a, a' < b, b', and P kills the non-definers as in Step 3 of Proposition 1.9. By Lemma 1.6 a rectangle of this form is extractable; its orbit and its negative contain all rectangles of [11c], Lemma 7.2, for K = R ⊆ Q. The invariant relations on Z are the coordinate equivalences (Ord has least supports), so BLin^eq_F(Z) is the set of vectors with zero row and column sums, and [11c], Lemma 7.2 (the case of Lemma 1.10 noted after it), gives BLin^eq_F(Z) = Cog^ex_F(Z). With Theorem B at d = 1 this gives W = W^eq at d = 1 for Ord_2[Q], without the citation of [YBK], Theorem 8.14, used in [11a], Ex. 5.5. (PROVED; this is the main step for Ord on pairs in another form, so it is a consistency test, not a new result.)

**Example 4.2 ((Q², E, <_lex)).** At d = 2 the points and classes form a coordinate set ([11c], Prop. 7.1), the coordinate cogs are switches of length 1 or 2 (Definition 1.5), and the spanning arguments of [11c], §7, are Lemma 7.2 there. At d = 1 (D2) holds, and switches of length 1 suffice. Nothing new; consistent.

**Example 4.3 (blow-ups of structures with least supports).** Let B have no algebraicity and least supports, and A = B_d[Q]. Every relevant imaginary of B at level d is interdefinable with the increasing tuple of its least support ([11c], Example 5.2 (a), and the linear order). So every sort of A is isomorphic to an orbit of tuples of B, the points of B form a coordinate set for B at level d, and the switches are the switches of the note. Problem 5.2 for A is the real main step of B (BLin = Cog), which Chapter 4 proves when the age of B is a Ramsey class (and Chapter 3 for the structures there). This is [11], Remark 3.8; consistent.

**Remark 4.4 (a test case without sides; OPEN).** Let B be a homogeneous structure with a linear order and a generic equivalence relation ≈ on increasing pairs, expanded so that its age is a Ramsey class with no algebraicity (for example by a linear order on the ≈-classes; I have not checked that such an expansion exists). For a class e, a finite set T of points defines e as soon as T contains a member of e; a "clique" T = {x_1, …, x_k} with all pairs in e defines e, while no point does. Here e has no sides in the sense of Proposition 1.9: two points of the same G_e-orbit can define e together while one does not, so no finite family of G_e-invariant sets of points describes the defining sets. The switch construction of Proposition 1.9 would need a proper colouring of the members on the support, with unboundedly many colours. *Heuristic (not proved).* For the pure structure (order and ≈ only), and for Y the set of the points of one clique t = (x_1, …, x_k), the maps in Ψ_t of Lemma 1.2 are the k projections to points (a pair of the clique already defines e). Realise a transversal design TD(k, q) (q ≥ k a prime power; k groups of q points, q² blocks, any two blocks share at most one point) by increasing k-cliques, the groups in increasing order, one block B_0 in the class e_0 and all other blocks in one class e_1. The signed combinations w = Σ λ_B B with zero sum at every point form a space of dimension at least q² − (kq − k + 1) > 0, and for such w with λ_{B_0} ≠ 0, φ_*(w) = λ_{B_0}(e_0 − e_1), since Σ_B λ_B = 0. So by the proof of Lemma 1.2, a difference is extractable *over the points of one clique*. Whether this extends to all finite sets Y (and survives the Ramsey expansion) is OPEN. This structure is the natural next test for Problem 5.2.

---

## 5. Global check against the counterexamples

Each result of this report was tested against the examples of [11], Section 4.
- *(Q, E, <), 3 ≤ n < ω, d = 1.* The general lemmas of Section 1 (except Lemma 1.7 and Proposition 1.9) hold without (AD); they give no extractable vector there, in agreement with Cog^ex_F(X) = 0 (Remark 1.2''' recomputes this from Lemma 1.2). Proposition 1.9 does not apply (Section 1, check after the proof).
- *(Q, E, <), n = ω, d = 2.* (AD) fails at the unordered pairs of classes; there no equivariant choice of sides exists (an element of G fixes {C, D} and exchanges C and D), and at the ordered pairs (c) fails. So nothing in this report produces extractable vectors that the counterexample of [11c], Prop. 8.6, forbids.
- *A_1.* The real main step fails at pairs. My results on real orbits are only the citations of [11b] for the C-relation; Proposition 1.9 does not apply to real tuples ((c) fails).
- *The C-relation, v = z_1 − z_3 ([11], §4.5).* That obstruction concerns the group K of Chapter 4. The proofs of Section 3 do not use K, lem:support or least supports. They use twin rules only through [11b], Corollary 4.8, which uses the pivot property, proved for the C-relation in [11b], Prop. 4.7.
- *Where the Ramsey property is used.* Through (AD) in Lemma 1.7 (hence in Propositions 1.9, 3.6, 3.7) and in Theorem B; through [11b], Corollary 4.8, on the real orbit O. Without (AD), Lemma 1.7 can fail: then a non-definer may have only defining supports, and the moves of Proposition 1.9 need not exist.

---

## 6. The obstacle and open problems

**Remark 6.1 (Problem 5.2 contains the real main step with S = ∅).** Let B have a Ramsey age and no algebraicity, and Q an orbit of d-tuples of B. Then Q is a sort of A = B_d[Q], and A has a Ramsey age and no algebraicity. By the claim of [11], Remark 3.8 (unchecked), BLin^eq_F(Q) and Cog^ex_F(Q) are the same in A and in B; and Cog^ex_F(Q) = Cog_F(Q) under no algebraicity ([11c-c], N2, unchecked). So Problem 5.2 for A gives BLin^eq_F(Q) = Cog_F(Q) for every orbit of tuples of every Ramsey structure with no algebraicity: this is (MS^eq) with S = ∅, which is open without the pivot property (rows 24, 26 of [11]). So a proof of Problem 5.2 by an induction "in the style of the main step" must in particular prove the real main step without (P).

**What this report reduces the problem to.** By Corollary 1.2'', Problem 5.2 for a sort X is the statement: every u ∈ BLin^eq_F(X) lifts, along φ_t : Q_t → X, to a vector on the orbit of every supporting tuple t that every G-map from Q_t whose kernel is incomparable with ker φ_t kills. This is a "relative balanced vector" problem on real orbits, but with only some of the invariant relations of Q_t.

**Open problems.**
1. Does every point-imaginary of a Ramsey structure with no algebraicity have switches of bounded length over every finite set (or at least a non-zero extractable vector)? Test case: Remark 4.4.
2. A version of Proposition 1.9 with r sides (for example k-branching C-relations, where a node is defined by leaves in two of its k cones; the sides are then the unions of k − 1 cones).
3. The spanning step: for sorts whose extractable vectors are boxes (Y_1 here, the rectangles of (Q², E, <_lex)), a general combinatorial argument in the style of the pivot lemma ([11b], Lemma 3.4).
4. The C-relation with a generic order or a generic graph at d = 2, and the nested convex relations at d = 2 (row 77 of [11]).

---

## 7. Computations

All commands run in `experiments/local-coefficients` with the existing program `examples/imaginaries_tests.rs` (written for [11d]); I wrote no new program. Outputs are in the scratchpad directory `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/12a/`.

- `target/release/examples/imaginaries_tests sorts crel 2` (0.24 s): one orbit of 2-sets, 43 orbitals, and exactly seven invariant equivalence relations, which keep {x1, x2, meet} (equality), {x2, meet} (R_1), {x1, meet} (R_2), {x2} (a_2), {x1} (a_1), {meet} (Ξ), {} (everything), with |J| = 1, 1, 1, 2, 2, 1, 1. COMPUTED; this agrees with Lemma 3.5.
- W = W^eq tests at d = 2 for the C-relation (exact by the criterion of Evans, since the age is a Ramsey class; see [11d], §1, for the method). COMPUTED. Every instance satisfies W = W^eq, in agreement with Theorem 3.9; the column "W^eq < Ŵ" counts the instances where the imaginary closure is strictly smaller than the closure of the note (so W ≠ Ŵ there).

| arguments | field | generators; S | instances | W^eq < Ŵ | W = W^eq | seconds |
|---|---|---|---|---|---|---|
| `run crel 2 2 3 5 21` | F_2 | all, ≤ 3 points; S ≤ 5 | 198 | 36 | 198 | 0.3 |
| `run crel 2 2 3 6 31` | F_2 | all, ≤ 3 points; S ≤ 6 | 576 | 118 | 576 | 1.5 |
| `run crel 2 2 4 4 32` | F_2 | all, ≤ 4 points; S ≤ 4 | 1712 | 92 | 1712 | 46.8 |
| `sample crel 2 2 4 4 300 17` | F_2 | 300 random, 4 points; S ≤ 4 | 2400 | 87 | 2400 | 45.8 |
| `run crel 2 3 3 4 11` | F_3 | all, ≤ 3 points; S ≤ 4 | 168 | 10 | 168 | 0.4 |
| `run crel 2 3 3 5 22` | F_3 | all, ≤ 3 points; S ≤ 5 | 462 | 36 | 462 | 1.3 |
| `sample crel 2 3 4 5 200 23` | F_3 | 200 random, 4 points; S ≤ 5 | 4400 | 96 | 4400 | 330.5 |
| `run crel 2 5 3 4 13` | F_5 | all, ≤ 3 points; S ≤ 4 | 456 | 10 | 456 | 0.8 |

In total 10 372 instances, all with W = W^eq; [11d], R7, had 72 instances. The program is the unchecked program of [11d]; these runs test Theorem 3.9, they are not part of its proof.
