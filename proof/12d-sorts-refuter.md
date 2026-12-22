# 12d. The main step on sorts: refutation attempts (Strategy D)

This report belongs to the work on `experiment.tex` ("the note"). It attacks Problem 5.2 of `proof/11-imaginaries.md` ([11]) with Strategy D: look for a counterexample, or find where the problem is hardest. References: [11a] to [11d] are the reports `proof/11a-...` to `proof/11d-...`; [11b-c], [11c-c] are the checks of [11b], [11c]; [12a] is `proof/12a-sorts-coordinates.md` and [12b] is `proof/12b-sorts-group.md` (both unchecked). Definitions: Setting 2.1 ("defines"), Definition 2.4 (BLin^eq) and Definition 2.5 (intrinsically extractable vectors, Cog^ex) of [11]. [Ev] is D. M. Evans, *Permutation modules for Ramsey structures*, arXiv:2603.29606. [EHN] is D. M. Evans, J. Hubička, J. Nešetřil, *Ramsey properties and extending partial automorphisms for classes of finite structures*, arXiv:1705.02379. [KPT] is Kechris, Pestov, Todorcevic (2005).

**Status marks.** PROVED: this report gives a complete proof (nobody has checked it). CITED: the statement is at the place given. COMPUTED: a program checked a finite statement. OPEN: not known. FALSE: refuted.

**Status of this file.** Finished (one run). Nobody has checked it. The program is `experiments/local-coefficients/examples/refute12d.rs` (Section 6).

---

## 0. Result

**Answer.** I found no counterexample. Problem 5.2 stays OPEN. The main new results are a decided case of the "spread-out" type, which [12a] Remark 4.4 named as the natural next test, and a precise description of what a counterexample must contain.

1. **Certificates (Section 1, PROVED).** A vector u of Lin_F X is not in Cog^ex_F(X) if there is a *certificate*: a finite set Y of point-imaginaries that do not define e, and functions f_0 on X and f_y on G·y with f_0(g(e)) = Σ_{y ∈ Y} f_y(g(y)) for all g ∈ G, and f_0(u) ≠ 0 (Lemma 1.3). If the age is a Ramsey class, the converse holds, with f_0 and f_y invariant under the pointwise stabiliser of the support of u (Proposition 1.4, from [Ev] Corollary 1.5). So a counterexample to Problem 5.2 is the same as a *decomposable invariant function*: a finite combinatorial object. The two known counterexample mechanisms have certificates (Example 1.5): the finite sort of (Q, E, <) with three classes ("the third class is 1 minus the other two"), and the sort of classes of (Q, E, <) with infinitely many classes at d = 2 ("h(C) = (h(C) + h(D)) − h(D)", through the unordered pair {C, D}). The second certificate works in every characteristic, which extends [11c] Remark 8.4.
2. **The special-corner lemma (Section 2, PROVED; COMPUTED).** A purely combinatorial lemma (Lemma 2.1, Möbius inversion, every field): on the corners 1_U, U in the downward closure of a family 𝒯 of sets, together with one more corner 1_M, the indicator of 1_M is not a sum of functions that each depend on the coordinates of one member of 𝒯. With it, a family of copies of (e, D) in which every "face" keeps e and one "special corner" changes e gives an extractable difference (Proposition 2.2). This is a third mechanism for extractable vectors, after the switches of coordinates ([11c] Proposition 5.3) and the sides ([12a] Proposition 1.9). It needs no coordinates and no sides.
3. **A new decided case (Section 3, PROVED; Ramsey property CITED).** Let 𝔹 be the generic equivalence relation on the 2-sets of points, with a free linear order on the points and the classes (Definition 3.1). Its age is a Ramsey class ([EHN] Theorem 1.3 and a transfer, Lemma 3.2), it is homogeneous with finitely many relations, and it has no algebraicity. Its classes are spread out: a class is defined by a 2-set of points but by neither point, (D2) fails for the classes in the blow-up 𝔹_2[Q], and no coordinate set contains the points. I determine all relevant imaginary orbits at level 2 (Lemma 3.4) and prove BLin^eq_F(I) = Cog^ex_F(I) on each of them, for every field (Theorem 3.9). Hence W = W^eq for every equivariant W ⊆ Lin_F binom(𝔹, d), d ≤ 2, every field, while W ≠ Ŵ for some W at d = 2 (Corollary 3.10). With the unchecked claim of [11] Remark 3.8, Problem 5.2 holds for every sort of the blow-up 𝔹_2[Q].
4. **Other candidates (Section 4).** Two independent generic equivalence relations: coordinates exist, and Problem 5.2 holds at d = 1 (Proposition 4.1, PROVED). If the two relations have trivial intersection, the structure has algebraicity (Remark 4.2). A simple rigidity condition blocks the special corner (Lemma 4.3, PROVED); it holds for real tuples and for the nodes of trees with finite branching. For trees with three branches, a switch with one move for each branch seems to work (Remark 4.4, sketch, OPEN). Sorts with an invariant binary operation: a certificate of the form f_0(y_1 ∘ y_2) = f_1(y_1) + f_2(y_2) needs an invariant "affine" quotient of the operation (Remark 4.5); I know no Ramsey structure with finitely many relations where this happens.

**Where the problem is hardest.** A counterexample must defeat three mechanisms at once: switches of coordinates (they need coordinates), sides (they need a two-sided description of the defining sets), and the special corner (it needs freedom: moving one point at a time must not pin e). Free amalgamation gives the freedom; trees and equivalence relations give coordinates or sides. The candidates that remain are structures where the defining sets of e are constrained like in a tree with many branches *and* carry free structure, and sorts with a total invariant operation. Independently of imaginaries, Problem 5.2 contains the real main step (MS^eq) of every Ramsey structure with no algebraicity, which is open without the pivot property (row 26 of [11]); so the *spanning* part of the problem is at least as hard as (MS^eq).

| # | statement | status | where |
|---|---|---|---|
| 1 | The vectors extractable at e form a G-invariant subspace Ext(e) = Cog^ex_F(X); Ext(e) is the intersection of the spaces U_Y(e) | PROVED (also [12a] Lemma 1.2) | Lemma 1.1 |
| 2 | A vector on the orbit of (e, D) with zero marginals at the non-definers gives an element of U_Y(e) | PROVED | Lemma 1.2 |
| 3 | Certificates vanish on Cog^ex_F(X) | PROVED | Lemma 1.3 |
| 4 | Ramsey age: u ∉ Cog^ex_F(X) iff there is an invariant certificate | PROVED from [Ev] Cor. 1.5 (CITED) | Proposition 1.4 |
| 5 | Certificates for (Q, E, <), n = 3, d = 1, and n = ω, d = 2; Cog^ex_F = 0 on the sort of classes at d = 2 in every characteristic | PROVED | Example 1.5 |
| 6 | Special-corner lemma | PROVED; COMPUTED for all graphs on ≤ 6 vertices | Lemma 2.1 |
| 7 | Special-corner criterion for extractable differences | PROVED | Proposition 2.2 |
| 8 | 𝔹: homogeneous, finitely many relations, Ramsey age, no algebraicity | PROVED; Ramsey from [EHN] Thm. 1.3 (CITED) | Lemmas 3.2, 3.3 |
| 9 | 𝔹: the subgroups above the stabiliser of a point, of a pair; the relevant orbits at level 2 and their invariant equivalence relations | PROVED | Lemma 3.4, Corollary 3.5 |
| 10 | 𝔹: BLin^eq = Cog^ex on the classes (special corner) | PROVED; COMPUTED | Proposition 3.6 |
| 11 | 𝔹: BLin^eq = Cog^ex on the flags (alternation and special corner) | PROVED; COMPUTED | Proposition 3.7 |
| 12 | 𝔹: BLin^eq = Cog^ex on the points and the four orbits of pairs (switches) | PROVED; COMPUTED | Proposition 3.8 |
| 13 | 𝔹: W = W^eq for every W at d ≤ 2, every field; W ≠ Ŵ for some W at d = 2 | PROVED (uses [11c] Cor. 3.6, checked) | Theorem 3.9, Corollary 3.10 |
| 14 | Problem 5.2 for the sorts of 𝔹_2[Q] | PROVED, but uses the unchecked claim of [11] Rem. 3.8 | Corollary 3.10 |
| 15 | Two independent generic equivalence relations: Problem 5.2 and W = W^eq at d = 1 | PROVED (Ramsey from [EHN], CITED) | Proposition 4.1 |
| 16 | Trivial intersection of the two relations gives algebraicity | PROVED | Remark 4.2 |
| 17 | Rigidity of the killed coordinates blocks the special corner; this happens for real tuples and for nodes of convexly ordered C-relations with finite branching | PROVED | Lemma 4.3 |
| 18 | Nodes of a tree with 3 branches at level 2: BLin^eq = Cog^ex | OPEN (sketch of a switch with one move per branch) | Remark 4.4 |
| 19 | A sort with a total invariant quasigroup operation and an invariant affine quotient in a Ramsey structure with finitely many relations | OPEN | Remark 4.5 |
| 20 | Problem 5.2 in general | OPEN | Section 7 |

---

## 1. Extraction as a lifting problem, and certificates

Throughout, A is as in [11] Setting 2.1, G = Aut(A), X is a sort (d = 1) or, more generally, a relevant imaginary orbit at level d, and 𝔖 = 𝔖_d is the set of relevant imaginaries ([11c] Definition 1.2). For e ∈ X and a finite set Y ⊆ 𝔖, let Y_e be the set of the elements of Y that do not define e, and

  U_Y(e) = {P(e) : P ∈ F[G], P(y) = 0 for every y ∈ Y_e}.

**Lemma 1.1 (extraction at one element).** U_Y(e) is a G-invariant subspace of Lin_F X. A vector u is intrinsically extractable at e if and only if u ∈ U_Y(e) for every finite Y ⊆ 𝔖. The set Ext(e) of these vectors is a G-invariant subspace, it does not depend on e ∈ X, and Ext(e) = Cog^ex_F(X).

*Proof. The operators that kill Y_e form a left ideal of F[G], which is stable under left multiplication by G.* If P kills Y_e, then so do gP (g ∈ G) and every linear combination of such operators. So U_Y(e) is a G-invariant subspace. If u = g(P(e)) with P killing Y_e, then u = (gP)(e) and gP kills Y_e; this gives the second claim. Ext(e) is an intersection of G-invariant subspaces. For h ∈ G, an element y defines h(e) if and only if h^(-1)(y) defines e, and P ↦ Ph is a bijection from the operators that kill Y_{h(e)} onto those that kill (h^(-1)Y)_e; so U_Y(h(e)) = U_{h^(-1)Y}(e) and Ext(h(e)) = Ext(e). Cog^ex_F(X) is the span of the union of the sets Ext(e'), e' ∈ X, which is Ext(e). ∎

This is [12a] Lemma 1.2 and Corollary 1.2' in another form. The next lemma is the way I construct extractable vectors.

**Lemma 1.2 (lifting from copies).** Let Y ⊆ 𝔖 be finite, and let D be a finite set of points that contains a support of every y ∈ Y. Let g_1, …, g_r ∈ G and w_1, …, w_r ∈ F. Suppose that for every y ∈ Y_e and every value v,

  Σ { w_i : g_i(y) = v } = 0.

Then Σ_i w_i g_i(e) ∈ U_Y(e).

*Proof.* Put P = Σ_i w_i g_i. Then P(y) = Σ_v (Σ_{g_i(y) = v} w_i) v = 0 for y ∈ Y_e, and P(e) = Σ_i w_i g_i(e). ∎

We call the tuples g_i(e, D) *copies* of (e, D), and the elements of Y_e the *killed coordinates*. Since y has a support in D, the value g_i(y) is determined by the copy g_i(D).

**Lemma 1.3 (certificates).** Let e ∈ X and let Y ⊆ 𝔖 be a finite set of elements that do not define e. Let f_0 : X → F and f_y : G·y → F (y ∈ Y) be functions with

  f_0(g(e)) = Σ_{y ∈ Y} f_y(g(y))  for every g ∈ G.

Extend them linearly. Then f_0 vanishes on Cog^ex_F(X).

*Proof. A certificate is a linear relation that every operator preserves.* Let u ∈ Cog^ex_F(X) = Ext(e) (Lemma 1.1). Then u = P(e) for some P = Σ_g c_g g that kills Y. So f_0(u) = Σ_g c_g f_0(g(e)) = Σ_y Σ_g c_g f_y(g(y)) = Σ_y f_y(P(y)) = 0. ∎

**Proposition 1.4 (certificates are exact for Ramsey structures).** Suppose that the age of A is a Ramsey class. Let u ∈ Lin_F X \ Cog^ex_F(X), and let S ⊆ X be the support of u. Then there are e ∈ X, a finite set Y of elements of 𝔖 that do not define e, and G_S-invariant functions f_0, f_y as in Lemma 1.3 with f_0(u) ≠ 0.

*Proof. We apply the separation property of Evans to the cyclic module generated by e and the killed coordinates.* Fix e ∈ X. By Lemma 1.1 there is a finite Y with u ∉ U_Y(e); replace Y by Y_e = {y_1, …, y_n}. Let W be the disjoint union of X and of copies W_1, …, W_n of the orbits G·y_1, …, G·y_n (one copy for each i, also if two orbits coincide). W is a finite union of sorts of A^eq, which can be coded as one sort. Let z = e + y_1 + … + y_n ∈ F W, with y_i taken in W_i, and V = F[G] z. Then V = {P(e) + Σ_i P(y_i)}, so u (in the summand F X) lies in V if and only if u ∈ U_Y(e). Hence u ∉ V. The support of u is S. By [Ev] Corollary 1.5 (CITED: "Let F be a field, M an ω-categorical Ramsey structure and W a sort in M^eq. Suppose V ⩽ FW is an FG-submodule and x ∈ FW \ V. Let S be the support of x. Then there is a G_(S)-invariant function f : W → F with f(V) = 0 and f(x) ≠ 0"), there is a G_S-invariant f : W → F with f(V) = 0 and f(u) ≠ 0. Let f_0 = f on X and f_{y_i} = −f on W_i. Then f(g(z)) = 0 gives f_0(g(e)) = Σ_i f_{y_i}(g(y_i)) for every g ∈ G. ∎

So, for a Ramsey structure, Problem 5.2 fails at X if and only if, for some finite S ⊆ X, some G_S-invariant certificate f_0 does not vanish on BLin^eq_F(X) ∩ Lin_F S. Such a function takes finitely many values. To decide whether it exists for given S and Y is a finite computation on the joint G_S-orbits of the coordinates ("patterns").

**Example 1.5 (certificates of the known counterexamples).**
1. *(Q, E, <) with three dense classes, d = 1* ([11] §4.1). Let X be the sort of classes, e = C, and Y = {C', C'', ⋆}, where C', C'' are the other two classes and ⋆ is the element of the one-point sort. G acts on the three classes as the symmetric group, so no element of Y defines C. For a class C_0, put f_0 = 1_{C_0} (the indicator function of C_0 on X), f_{C'} = f_{C''} = −1_{C_0}, and f_⋆ = 1. Then f_0(g(C)) = 1 − 1_{C_0}(g(C')) − 1_{C_0}(g(C'')) for every g, since exactly one of g(C), g(C'), g(C'') is C_0. By Lemma 1.3 every vector of Cog^ex_F(X) has coordinate 0 at C_0. So Cog^ex_F(X) = 0, while BLin^eq_F(X) ≠ 0. This is [12a] Remark 1.2''' in dual form.
2. *(Q, E, <) with infinitely many classes, d = 2* ([11] §4.2). Let X be the sort of classes and Z the sort of unordered pairs of classes. Let e = C, D another class, and Y = {D, {C, D}}. The class D does not define C, and {C, D} does not define C, since G_{{C, D}} swaps C and D. For every function h on X, put f_0 = h, f_D = −h and f_{{C,D}}({C_1, C_2}) = h(C_1) + h(C_2). Then f_0(g(C)) = f_{{C,D}}(g({C, D})) + f_D(g(D)). So every h vanishes on Cog^ex_F(X), and Cog^ex_F(X) = 0 over every field. [11c] Remark 8.4 proves this for char F ≠ 2 only.

In both examples (AD) fails at the certificate: three classes are a finite sort, and C is algebraic, not definable, over {C, D}. Under (AD) these two certificates are impossible. This is the content of [11] §4.3, seen through Lemma 1.3.

---

## 2. The special-corner lemma

For a set U ⊆ N = {1, …, n}, let 1_U ∈ {0, 1}^N be its indicator vector. For a family 𝒯 of subsets of N, let ↓𝒯 be the set of all subsets of members of 𝒯. A function h on a set S ⊆ {0, 1}^N *depends only on T* if h(ε) = h(ε') whenever ε and ε' agree on T.

**Lemma 2.1 (special corner).** Let 𝒯 be a family of subsets of N, and let M ⊆ N with M ∉ ↓𝒯. Let S = {1_U : U ∈ ↓𝒯} ∪ {1_M}. Let F be a field. Then the indicator function of the point 1_M is not a sum of functions on S that each depend only on one member of 𝒯. Equivalently, there is w : S → F with w(1_M) ≠ 0 and, for every T ∈ 𝒯 and every τ ∈ {0, 1}^T,

  Σ { w(ε) : ε ∈ S, ε|_T = τ } = 0.

*Proof. We expand a sum of such functions in monomials and use Möbius inversion on ↓𝒯.* Every function g on {0, 1}^T can be written uniquely as g(ε) = Σ_{V ⊆ T} c_V Π_{v ∈ V} ε_v over F (Möbius inversion: c_V = Σ_{V' ⊆ V} (−1)^{|V \ V'|} g(1_{V'})). So a sum h of functions that depend only on members of 𝒯 has the form h(ε) = Σ_{V ∈ ↓𝒯} d_V Π_{v ∈ V} ε_v, as a function on all of {0, 1}^N. Suppose that h equals the indicator of 1_M on S. Then h(1_U) = 0 for every U ∈ ↓𝒯, and h(1_U) = Σ_{V ⊆ U, V ∈ ↓𝒯} d_V. By induction on |U| over U ∈ ↓𝒯, this gives d_U = 0 for all U ∈ ↓𝒯. So h = 0, and h(1_M) = 0 ≠ 1. The equivalence is linear duality in the finite-dimensional space F^S: the indicator of 1_M lies in the span of the functionals "sum over ε|_T = τ" if and only if every w that these functionals kill has w(1_M) = 0. ∎

Note that 1_M ∉ {1_U : U ∈ ↓𝒯}. The lemma needs no condition on the characteristic.

**Proposition 2.2 (special-corner criterion).** Let e ∈ X, let Y ⊆ 𝔖 be finite, and let D be a finite set of points that contains a support of every element of Y. Suppose that there are a finite set N, a family 𝒯 of subsets of N, a set M ⊆ N with M ∉ ↓𝒯, and elements g_U ∈ G for U ∈ ↓𝒯 ∪ {M}, such that:
- (a) g_U(e) = e* for all U ∈ ↓𝒯, and g_M(e) = e** ≠ e*;
- (b) for every killed coordinate y ∈ Y_e there is T_y ∈ 𝒯 such that g_U(y) depends only on U ∩ T_y (for U ∈ ↓𝒯 ∪ {M}), and ∅ ∈ 𝒯.

Then e** − e* ∈ U_Y(e).

*Proof. The vector of Lemma 2.1 is a combination of copies that satisfies Lemma 1.2.* Take w as in Lemma 2.1, and put w_U = w(1_U). For a killed y and a value v, condition (b) gives Σ_{g_U(y) = v} w_U = Σ_τ Σ_{U ∩ T_y = τ} w_U, a sum over some τ ⊆ T_y, and each inner sum is 0. By Lemma 1.2, P(e) = Σ_U w_U g_U(e) ∈ U_Y(e). Since ∅ ∈ 𝒯, Σ_U w_U = 0. So P(e) = w_M e** + (Σ_{U ≠ M} w_U) e* = w_M (e** − e*), and w_M ≠ 0. ∎

The "faces" U ∈ ↓𝒯 move some points of D and keep e; the "special corner" M moves more points and changes e. In a structure with coordinates, a face that moves a coordinate of e also moves e, and the switches of [11c] Proposition 5.3 are used instead. Section 3 uses both kinds of moves.

*Check of Lemma 2.1 (COMPUTED).* For every graph Γ on n ≤ 6 vertices with at least one edge, let 𝒯 be the set of the singletons and the non-edges, S the set of indicator vectors of the independent sets of Γ together with 1_N, and M = N. The program confirms that the indicator of 1_N is not in the span (32 767 graphs for n = 6; fields F_2, F_3, and Q for n ≤ 5). It also confirms the lemma for 1894 random complexes on 6 points (Section 6).

---

## 3. A spread-out test case: the generic equivalence relation on 2-sets

### 3.1 The structure

**Definition 3.1.** Let L_0 consist of a unary relation U and a binary set-valued function F, in the sense of [EHN] §1 (F^A : A² → 𝒫(A)). Let 𝒦 be the class of finite L_0-structures A such that, for all x, y ∈ A: F(x, y) = F(y, x); F(x, y) has at most one element; F(x, y) ⊆ U; and F(x, y) = ∅ if x = y or x ∈ U or y ∈ U. The elements of U are *classes*, the others are *points*. Let 𝒦⃗ be the class of all expansions of members of 𝒦 by a linear order of all elements ([EHN] §1.1, "free orderings"). Substructures are as in [EHN]: subsets closed under F, with the induced structure. For a subset Z of a structure, cl(Z) is the smallest substructure that contains Z; for a set of points Z, cl(Z) = Z ∪ F(Z × Z). If F(x, y) = {k}, we write F(x, y) = k and say that {x, y} is a *pair in k*.

Let M be the Fraïssé limit of 𝒦⃗, P its set of points and K its set of classes. Let 𝔹 be the structure with universe P and the relations: the order <; Df(x, y) :⟺ F(x, y) ≠ ∅; E(x, y, z, w) :⟺ F(x, y) = F(z, w) ≠ ∅; Lt(x, y, z, w) :⟺ F(x, y) < F(z, w) (both defined); Pc(x, y, z) :⟺ x < F(y, z) (defined). Five relations, one of them a linear order. E is an equivalence relation on the set of 2-sets {x, y} with Df(x, y); its classes correspond to the elements of K.

So 𝔹 is "a generic equivalence relation on 2-sets, with a linear order on the classes", which is the structure of [12a] Remark 4.4 with a Ramsey expansion.

**Lemma 3.2 (𝔹 is a Ramsey structure).**
1. 𝒦 is a free amalgamation class in the sense of [EHN] Definition 1.1, so 𝒦⃗ is a Ramsey class.
2. M is homogeneous: every isomorphism between finite substructures of M extends to an automorphism. M has the extension property: if C ⊆ C' are in 𝒦⃗ and C is a substructure of M, the inclusion extends to an embedding of C' into M.
3. Every class of M is F(x, y) for some points x, y. Restriction to P is an isomorphism from Aut(M) onto Aut(𝔹). For points a, b with F(a, b) = k, the stabiliser of a and b is the stabiliser of a, b, k.
4. 𝔹 is homogeneous, and its age is a Ramsey class.

*Proof. Part 1 is a direct check; part 4 transfers the Ramsey property from closed sets to their points.*
(1) Substructures of members of 𝒦 satisfy the axioms, so 𝒦 is hereditary. The free amalgam C of B_1, B_2 over A ([EHN] §1.4) has F^C = F^{B_i} on tuples of B_i and F^C = ∅ on tuples that meet both B_1 \ A and B_2 \ A; it satisfies the axioms. The free amalgam over ∅ gives the joint embedding property. [EHN] Theorem 1.3 (CITED: "Let L be a language (involving relational symbols and set-valued functions) and let K be a free amalgamation class of L-structures. Then K⃗ is a Ramsey class.") gives the rest.
(2) 𝒦⃗ is a class of finite structures, closed under substructures, with joint embedding and amalgamation (free amalgam, with any common extension of the two orders), and with countably many isomorphism types. Fraïssé's theorem gives M and both properties.
(3) Let k ∈ K. The structure on {k, x, y} with F(x, y) = k, x, y new points, extends the substructure {k}; by the extension property such x, y exist in M. An automorphism of M preserves the relations of 𝔹, and it is determined by its restriction to P, since k = F(x, y). Conversely, let σ ∈ Aut(𝔹), and put σ̂(F(x, y)) = F(σx, σy). This is well defined and injective by E, onto K, and it preserves F, U and the order (by <, Lt, Pc and ¬Pc ∧ Df). So σ ∪ σ̂ ∈ Aut(M). The last claim follows.
(4) Let p : Z → Z' be an isomorphism between finite substructures of 𝔹. Define p̂ on cl(Z) by p̂(z) = p(z) for points and p̂(F(x, y)) = F(px, py). As in (3), p̂ is an isomorphism from cl(Z) onto cl(Z'). By (2) it extends to an automorphism of M, whose restriction extends p. For the Ramsey property, let A_0 ⊆ B_0 be finite substructures of 𝔹 and r ≥ 2. Let A_1 = cl(A_0) and B_1 = cl(B_0). By (1) there is C_1 ∈ 𝒦⃗ such that every r-colouring of the copies of A_1 in C_1 has a copy of B_1 all of whose copies of A_1 have one colour. Embed C_1 into M and let C_0 be its set of points, with the structure of 𝔹. A copy A' of A_0 in C_0 has cl(A') ⊆ C_1 and cl(A') ≅ A_1 (the map p̂ above); conversely, a copy of A_1 in C_1 is the closure of its points, which form a copy of A_0. This bijection respects inclusion: A' ⊆ B' if and only if cl(A') ⊆ cl(B'), since the points of cl(B') are the points of B'. So colourings of the copies of A_0 in C_0 transfer, and C_0 has the Ramsey property for (A_0, B_0, r). Since C_0 lies in the age of 𝔹, the age is a Ramsey class. ∎

Write G = Aut(M) = Aut(𝔹). For a finite set Z ⊆ M, G_Z is its pointwise stabiliser. Types and orbits over a finite substructure C are described by homogeneity: x and x' lie in one G_C-orbit if and only if some isomorphism cl(C ∪ {x}) → cl(C ∪ {x'}) fixes C and maps x to x'.

**Lemma 3.3 (free moves).** Let C ⊆ M be a finite substructure.
1. For every x ∈ M \ C, the G_C-orbit of x is infinite. In particular 𝔹 has no algebraicity.
2. (Chain lemma.) Let x ∈ M \ C with C ∪ {x} closed, let R = G_C·x, and let ρ be the G_C-orbit of a pair (x, x') with x' ∈ R \ {x}. Then any two elements of R are joined by a path of length at most 2 whose edges lie in ρ ∪ ρ^(-1).

*Proof. Both parts realise a finite configuration by the extension property.*
(1) Let A = cl(C ∪ {x}). For m ≥ 1, the free amalgam of m copies of A over C, with any linear order that extends the orders of the copies, lies in 𝒦⃗. By Lemma 3.2 (2) it embeds into M over A. The copies of x are m distinct elements, and each one has the type of x over C, by homogeneity. For a finite set Z of points and a point x ∉ Z, apply this to C = cl(Z), which contains no other point.
(2) Since C ∪ {x} is closed, an element of R is determined over C by its place in the order of C, and, if it is a point, by its F-values to the points of C, which lie in C or are empty. A pair (y, y') of R² has a G_C-orbit determined by the order of y, y' and, for points, by F(y, y'): empty, a class of C, or a new class with a place in the order. By symmetry of ρ and ρ^(-1) we may assume that ρ puts x before x'. Let y, z ∈ R, say y < z (else exchange the roles). Take a new element w with y < w < z, with the same relations to C as x, with F(y, w) and F(w, z) as ρ prescribes for F(x, x') (a class of C, or two distinct new classes, each placed relative to C ∪ {y, w} or C ∪ {w, z} as ρ prescribes), and with no other new relations. The prescribed places are intervals of the order of cl(C ∪ {y, z}) ∪ {w} that are compatible, since y, w, z lie in one interval of C. So this structure lies in 𝒦⃗ and extends cl(C ∪ {y, z}). By the extension property it is realised in M, and then (y, w), (w, z) ∈ ρ. ∎

### 3.2 The relevant imaginaries at level 2

**Lemma 3.4 (subgroups above stabilisers).** Let a < b be points, and let H be a subgroup of G.
1. If G_a ⊆ H, then H ∈ {G_a, G}.
2. If F(a, b) = ∅ and G_{ab} ⊆ H, then H ∈ {G_{ab}, G_a, G_b, G}.
3. If F(a, b) = k and G_{ab} ⊆ H, then H ∈ {G_{ab}, G_{ak}, G_{bk}, G_a, G_b, G_k, G}.

*Proof. Each element that H moves is moved over the fixed ones by a chain argument, and a "matching" in which one coordinate determines another is impossible by Lemma 3.3 (1).*

*Step 0 (one element).* Let C' ⊆ C be substructures with C = C' ∪ {x}, and G_C ⊆ H ⊆ G_{C'}. If H moves x, then H = G_{C'}. Indeed, take h_0 ∈ H with h_0(x) ≠ x, and let ρ be the G_{C'}-orbit of (x, h_0 x). Let y = h(x) with h ∈ H. Then G_{C' ∪ {y}} = h G_C h^(-1) ⊆ H, and C' ∪ {y} = h(C) is closed. The set of y' with (y, y') ∈ ρ is the G_{C' ∪ {y}}-orbit of hh_0(x), and the set of y' with (y', y) ∈ ρ is the G_{C' ∪ {y}}-orbit of hh_0^(-1)(x). Both lie in H·x. So H·x is closed under the edges of ρ ∪ ρ^(-1), and by Lemma 3.3 (2) it equals G_{C'}·x. For g ∈ G_{C'} choose h ∈ H with h(x) = g(x); then h^(-1) g ∈ G_C ⊆ H, so g ∈ H.

*Matching.* Let a, b be points with G_{ab} ⊆ H, and suppose that H ∩ G_a fixes b and H ∩ G_b fixes a. Then H fixes a and b. Indeed, suppose h ∈ H moves a. Then h moves b. If h(b) ≠ a, let C = cl{a, b, h(a)}; the point h(b) is not in C, so some g ∈ G_C moves h(b) (Lemma 3.3 (1)). Then g ∈ G_{ab} ⊆ H, and h^(-1) g h ∈ H fixes a and moves b, a contradiction. If h(b) = a, then h(a) < a, so h(a) ∉ cl{a, b}, and some g ∈ G_{cl{a, b}} moves h(a). Then h^(-1) g h ∈ H fixes b and moves a, a contradiction.

(1) If H fixes a, H = G_a. Otherwise Step 0 with C' = ∅, C = {a} gives H = G.

(2) Here cl{a, b} = {a, b}. By Step 0, H ∩ G_a ∈ {G_{ab}, G_a} and H ∩ G_b ∈ {G_{ab}, G_b}. If H fixes a or b, H is one of these. Suppose that H moves a and b. If H ∩ G_a = G_a, then H ⊇ G_a, and H = G by (1); similarly for b. Otherwise H ∩ G_a fixes b and H ∩ G_b fixes a, and the matching argument shows that H fixes a and b, a contradiction.

(3) Here cl{a, b} = {a, b, k}. *Case 1: H fixes k.* By Step 0 (C' = {a, k}, C = {a, b, k}), H ∩ G_a ∈ {G_{ab}, G_{ak}}, and similarly H ∩ G_b ∈ {G_{ab}, G_{bk}}. If H fixes a or b, H is one of these. If H moves a and b, the matching argument shows that H ∩ G_a = G_{ak} or H ∩ G_b = G_{bk}, say the first. Then G_{ak} ⊆ H ⊆ G_k and H moves a, so H = G_k by Step 0 (C' = {k}, C = {a, k}).

*Case 2: H moves k.* We show H ⊇ G_a or H ⊇ G_b; then (1) finishes. First, if H ∩ G_a moves k, then H ∩ G_a = G_a. Indeed, take h ∈ H ∩ G_a with h(k) = k' ≠ k. Then h(b) ≠ b, h(b) ≠ a, and h(b) ∉ C = cl{a, b, k'} = {a, b, k, k'}. Some g ∈ G_C moves h(b); g ∈ G_{ab} ⊆ H, and h^(-1) g h ∈ H ∩ G_a ∩ G_k moves b. By Step 0, H ∩ G_k ∩ G_a = G_{ak}; then G_{ak} ⊆ H ∩ G_a ⊆ G_a, and H ∩ G_a moves k, so H ∩ G_a = G_a by Step 0 (C' = {a}, C = {a, k}). Similarly for b. It remains to treat the case where H ∩ G_a and H ∩ G_b both fix k. By Case 1, H ∩ G_k ∈ {G_{ab}, G_{ak}, G_{bk}, G_k}.
- If H ∩ G_k ⊇ G_{ak}: take h ∈ H with h(k) ≠ k. Replacing h by h^(-1) if needed, we may assume k ≠ F(a, h(a)) (if k = F(a, h(a)), then F(a, h^(-1)(a)) = h^(-1)(k) ≠ k). Since H ∩ G_a fixes k, h(a) ≠ a. Let C = cl{a, h(a), h(k)} = {a, h(a), h(k), F(a, h(a))}; it does not contain k. Some g ∈ G_C moves k. Now g ∈ G_{h(a) h(k)} = h G_{ak} h^(-1) ⊆ H, and g fixes a. So H ∩ G_a moves k, a contradiction. The case H ∩ G_k ⊇ G_{bk} is symmetric.
- If H ∩ G_k = G_{ab}: then H ∩ G_a = G_{ab} = H ∩ G_b (they fix k), and the matching argument shows that H fixes a and b, hence k, a contradiction. ∎

**Corollary 3.5 (the level-2 sorts).** The relevant imaginary orbits of 𝔹 for d = 2 with at least two elements are, up to isomorphism: the points P; the classes K; the flags J_< = {(a, k) : a < k} and J_> = {(a, k) : a > k} (a point and a class); the 2-sets Q_0 with F = ∅; and the 2-sets Q_low, Q_mid, Q_high with F(a, b) = k and k < a, a < k < b, b < k respectively. An element y of one of them corresponds to a substructure Z_y (a point, a class, a point and a class, cl of a 2-set), with G_y = G_{Z_y}, and y defines y' if and only if Z_{y'} ⊆ Z_y. The invariant equivalence relations other than equality are: only the full relation on P and K; "same point" and "same class" on J_< and J_>; "same smaller point" and "same larger point" on Q_0; and on Q_T (T = low, mid, high) the relations "same smaller point", "same larger point", "same class", "same smaller point and class", "same larger point and class". Hence:
- BLin^eq_F(P) and BLin^eq_F(K) are the vectors with sum 0;
- BLin^eq_F(J_<) is the set of vectors with zero sums over each fibre {a} × K and P × {k} (zero row and column sums), and similarly for J_>;
- BLin^eq_F(Q_0) is the set of vectors with zero row and column sums (rows: smaller point; columns: larger point);
- BLin^eq_F(Q_T) is the set of vectors v such that, for every class k, the restriction v_k of v to the pairs in k has zero row and column sums.

*Proof.* The orbits of 2-sets are Q_0, Q_low, Q_mid, Q_high (Lemma 3.2 (4): the type of {a < b} is given by F(a, b) and the place of the class). A relevant imaginary is a class of an invariant equivalence relation on one of them; its stabiliser H contains G_{ab}, and Lemma 3.4 lists H. The class k is in K; (a, k) lies in J_< or J_> according to the order; G_k, G_a, G_{ak} give K, P and the flags, and each of these is a single orbit by homogeneity (the closure of {a, k} is {a, k}, and its type is the order). If y defined y' with Z_{y'} ⊄ Z_y, some element of Z_{y'} \ Z_y would be fixed by G_{Z_y}, against Lemma 3.3 (1). The invariant equivalence relations on an orbit I correspond to the subgroups between G_e and G for e ∈ I; Lemma 3.4 lists them. On Q_T, zero sums over "same smaller point and class" and "same larger point and class" imply zero sums over the three coarser relations. ∎

### 3.3 The main step on each sort

In the three propositions below, e is an element of the sort, Y ⊆ 𝔖_2 is finite, and D is a finite set of points that contains a support of every element of Y and the points of Z_e. Let Y^+ be the set of all elements of 𝔖_2 with a support in D. Then U_Y(e) ⊇ U_{Y^+}(e), so it suffices to work with Y^+. By Corollary 3.5, the killed coordinates are the elements y with Z_y ⊆ cl(D) and Z_e ⊄ Z_y, and Z_y is ∅, a point of D, a class of cl(D), a flag {x, ℓ} with x ∈ D and ℓ a class of cl(D), or cl(q) for a 2-set q ⊆ D. (A flag {x, ℓ} has a support in D as soon as x ∈ D and ℓ ∈ cl(D), even if no pair of D through x lies in ℓ.) A *grid* is a structure of 𝒦⃗ that contains cl(D), in which some points x of D have a *twin* x^1, placed directly after x^0 = x in the order (no element of the grid between them), and in which F(x^0, x^1) = ∅. By the extension property we may assume that the grid is a substructure of M. For a *corner*, a choice of x^0 or x^1 for each point of D, we check that its closure is isomorphic to cl(D) by the map x^ε ↦ x; then homogeneity gives g ∈ G that maps D to the corner, and the value of a killed coordinate y at the corner is the image of Z_y.

**Proposition 3.6 (classes: the special corner).** BLin^eq_F(K) = Cog^ex_F(K) for every field F.

*Proof. A grid in which a pair of twins lies in a new class c' exactly when both of its points are moved gives c' − e by Proposition 2.2.* Let e = k ∈ K and let Γ be the set of the 2-sets of D in k.

*Case Γ = ∅.* Then k ∉ cl(D). By Lemma 3.3 (1) some h ∈ G_{cl(D)} moves k. The two copies (k, D) and (h(k), D) have the same values at every killed coordinate, so k − h(k) ∈ U_{Y^+}(k) by Lemma 1.2.

*Case Γ ≠ ∅.* Every point x of D gets a twin. Add one new class c', placed directly after k. For a 2-set {x, y} of D and ε, δ ∈ {0, 1}, put F(x^ε, y^δ) = ∅ if F(x, y) = ∅; = ℓ if F(x, y) = ℓ ≠ k; and, if {x, y} ∈ Γ, = c' when ε = δ = 1 and = k otherwise. This grid lies in 𝒦⃗ (F is any partial symmetric function into the classes). Let N = D, let 𝒯 consist of ∅, the singletons and the 2-sets of D not in Γ, and let M = D. For U ⊆ D, the corner D_U takes x^1 for x ∈ U and x^0 otherwise. If U ∈ ↓𝒯 = 𝒯, no pair of Γ lies in U, so every pair of Γ is in k in D_U, and the other pairs keep their F-values; hence cl(D_U) ≅ cl(D) with k ↦ k. In D_D every pair of Γ is in c' and cl(D_D) ≅ cl(D) with k ↦ c'. The set M = D is not in ↓𝒯, since it contains a pair of Γ. A killed coordinate y has Z_y equal to ∅, a point x, a class ℓ ≠ k, a flag (x, ℓ) with ℓ ≠ k, or cl{x, y} with {x, y} ∉ Γ; its value at D_U depends only on U ∩ T_y with T_y = ∅, {x}, ∅, {x}, {x, y} respectively, and T_y ∈ 𝒯. Proposition 2.2 gives c' − k ∈ U_{Y^+}(k).

In both cases U_Y(k) contains a difference k_1 − k_2 of two distinct classes. All pairs of distinct classes with k_1 < k_2 form one G-orbit (the type of two classes is their order). So the G-invariant subspace U_Y(k) contains all differences of classes, hence all vectors with sum 0. By Lemma 1.1, Cog^ex_F(K) ⊇ BLin^eq_F(K), and the converse inclusion is [11c] Lemma 3.2 (2). ∎

**Proposition 3.7 (flags: alternation and the special corner).** BLin^eq_F(J_<) = Cog^ex_F(J_<) and BLin^eq_F(J_>) = Cog^ex_F(J_>) for every field F.

*Proof. We alternate over a twin of the point of the flag, and use Lemma 2.1 for the class; the result is a rectangle, and rectangles of one type generate BLin^eq.* We treat J_<; J_> is symmetric. Let e = (a, k) with a < k, so a ∈ D. The point a gets a twin a^1, and we put F(a^1, z) = F(a, z) for z ∈ D \ {a}.

*Case k ∉ cl(D).* Let k'' be a new class directly after k. The four corners (a^α, D \ {a}) with the class k or k'' (α ∈ {0, 1}) are copies of (e, D), since k ∉ cl(D). Give them the weights (−1)^α and −(−1)^α. A killed coordinate does not involve k, so its value does not depend on the choice of k or k''; the weights cancel. The image is (a^0, k) − (a^1, k) − (a^0, k'') + (a^1, k'').

*Case k ∈ cl(D).* Let Γ be the set of the 2-sets of D in k, N_a = {t : {a, t} ∈ Γ} and R = D \ ({a} ∪ N_a). Every point of N_a ∪ R gets a twin, and there is a new class c' directly after k. For a 2-set {x, y} of D, F on twins is as in Proposition 3.6 (empty, or ℓ ≠ k, or k and c'), except for the pairs {a, t} ∈ Γ: F(a^α, t^β) = c' if β = 1 and = k if β = 0. The corners are, for α ∈ {0, 1}: C(α, ∅) = (a^α, all others x^0); C(α, {r}) for r ∈ R (only r moved besides a); and C(α, M') = (a^α, all points of N_a ∪ R moved). In C(α, ∅) and C(α, {r}) every pair of Γ is in k; in C(α, M') every pair of Γ is in c'; so all corners are copies of (e, D), with the flag (a^α, k) or (a^α, c'). The set M' = R ∪ {β}, where β stands for "N_a moved", is not in ↓𝒯 for 𝒯 = {∅} ∪ {{r} : r ∈ R}: it contains β if N_a ≠ ∅, and if N_a = ∅ then Γ lies inside R, so |R| ≥ 2. Lemma 2.1 gives z on {∅} ∪ {{r}} ∪ {M'} with z(M') ≠ 0, Σ z = 0, and zero marginal at every r ∈ R. Give the corner C(α, V) the weight (−1)^α z(V).

Let y be a killed coordinate. If a ∉ Z_y, then the value of y does not depend on α (the corners C(0, V), C(1, V) agree outside a), and the weights cancel in α. If a ∈ Z_y, then k ∉ Z_y, so Z_y is {a}, a flag (a, ℓ) with ℓ ≠ k, or cl{a, r} with r ∈ R (for t ∈ N_a, cl{a, t} contains k). Its value depends on α and, in the third case, on whether r is moved. The sum of the weights over a value is (−1)^α times Σ z or times a marginal of z at r, which is 0. By Lemma 1.2 the image

  Σ_{α, V} (−1)^α z(V) (a^α, k_V) = z(M') ((a^0, c') − (a^1, c') − (a^0, k) + (a^1, k))

lies in U_{Y^+}(e); here k_V = k for V ≠ M' and k_{M'} = c', and we used Σ_{V ≠ M'} z(V) = −z(M').

In both cases U_Y(e) contains a rectangle R(p, p'; q, q') = (p, q) − (p', q) − (p, q') + (p', q') with points p < p', F(p, p') = ∅, classes q < q' and p' < q. All such 4-tuples (p, p', q, q') form one G-orbit (their closure is {p, p', q, q'}, and its type is the order). We show that the translates of one such rectangle span BLin^eq_F(J_<). Let v ∈ BLin^eq_F(J_<). Choose a point p_0 below all points and classes of the support of v and a class q_0 above them (they exist in M). Since the row and column sums of v vanish,

  v = Σ_{(p, q)} v(p, q) R(p, p_0; q, q_0),

where every rectangle has its four flags in J_< (p_0 < q, p < q_0). A rectangle R(p, p_0; q, q_0) with F(p, p_0) ≠ ∅ equals R(p, p''; q, q_0) − R(p_0, p''; q, q_0), where p'' is a point with p, p_0 < p'' < q, q_0 and F(p, p'') = F(p_0, p'') = ∅ (extension property). Up to sign and the order of the two points and of the two classes, each rectangle is now of the single type above. So U_Y(e) ⊇ BLin^eq_F(J_<) for every Y, and Lemma 1.1 and [11c] Lemma 3.2 (2) finish the proof. ∎

**Proposition 3.8 (points and pairs: switches).** BLin^eq_F(I) = Cog^ex_F(I) for I = P, Q_0, Q_low, Q_mid, Q_high and every field F.

*Proof. We move the points of e by twins that keep all F-values; the killed coordinates depend on at most one of these moves, and the alternating sum is a difference or a rectangle.* For I = P, let e = a. Give a a twin a^1 with F(a^1, z) = F(a, z) for z ∈ D \ {a}. The two corners are copies of D. A killed coordinate has a ∉ Z_y, so its value is the same at both corners, and a^0 − a^1 ∈ U_{Y^+}(a). The pairs (p, p') with p < p' and F(p, p') = ∅ form one orbit, and every difference x − y is (x − z) − (y − z) with z > x, y and F(x, z) = F(y, z) = ∅. So U_Y(a) ⊇ BLin^eq_F(P).

For I = Q_0 or Q_T, let e = {a < b}. Give a and b twins with F(a^α, z) = F(a, z), F(b^β, z) = F(b, z) for z ∈ D \ {a, b}, and F(a^α, b^β) = F(a, b) for all α, β. The four corners (a^α, b^β, rest) are copies of D. A killed coordinate has Z_y ⊉ cl{a, b}, so Z_y does not contain both a and b (a substructure that contains a and b contains cl{a, b}); its value depends on at most one of α, β. So the alternating sum (a^0, b^0) − (a^1, b^0) − (a^0, b^1) + (a^1, b^1) lies in U_{Y^+}(e). It is a rectangle of 2-sets in one class k (for Q_T), with rows a^0 < a^1, columns b^0 < b^1, F(a^0, a^1) = F(b^0, b^1) = ∅.

Spanning, for Q_T (Q_0 is the same without classes). Let v ∈ BLin^eq_F(Q_T) and fix a class k; v_k has zero row and column sums. Choose a point b^* in the place of a larger point for T, after all points of the support of v_k, with F(a, b^*) = k for every row a of v_k; then a point a_0 in the place of a smaller point for T, before all points of the support, with F(a_0, b) = k for every column b of v_k and for b = b^* (extension property; for T = high choose b^* between the support and k). Then v_k = Σ v_k(a, b) R(a, a_0; b, b^*), where R(a, a_0; b, b^*) = {a, b} − {a_0, b} − {a, b^*} + {a_0, b^*} has its four 2-sets in k and of type T, and both rows are below both columns. As in Proposition 3.7, intermediate points make F of the two rows and of the two columns empty. The resulting rectangles have rows p < p', columns q < q' with p' < q, all four cross pairs in k, F(p, p') = F(q, q') = ∅, and the place of k fixed by T; they form one G-orbit, the orbit of the switch rectangle above. So U_Y(e) ⊇ BLin^eq_F(Q_T). ∎

**Theorem 3.9.** For the structure 𝔹 of Definition 3.1, every field F and every relevant imaginary orbit I at level d ≤ 2 with at least two elements, BLin^eq_F(I) = Cog^ex_F(I). Hence W = W^eq for every equivariant subspace W ⊆ Lin_F binom(𝔹, d), d ∈ {1, 2}.

*Proof.* The relevant orbits at level 1 are P and the one-point sort; at level 2 they are listed in Corollary 3.5. Propositions 3.6, 3.7 and 3.8 give BLin^eq = Cog^ex on each of them. The age of 𝔹 is a Ramsey class (Lemma 3.2), so 𝔹 satisfies (AD) and (D1) ([11] rows 11, 12, checked). [11c] Corollary 3.6 (checked) gives W = W^eq. ∎

**Corollary 3.10.**
1. There is an equivariant W ⊆ Lin_F binom(𝔹, 2) with W = W^eq ≠ Ŵ.
2. Assume the claim of [11] Remark 3.8 (proved there, unchecked). Then every sort X of the blow-up 𝔹_2[Q] with at least two elements satisfies BLin^eq_F(X) = Cog^ex_F(X), for every field. So Problem 5.2 holds for 𝔹_2[Q], a Ramsey structure with no algebraicity whose sort K has no coordinates.

*Proof.* (1) Let W be the set of vectors supported on Q_mid whose sums over the pairs in each class vanish. It is equivariant, and W = W^eq by Theorem 3.9. Let {a, b}, {a', b'} ∈ Q_mid have four distinct points and different classes, and v = {a, b} − {a', b'}. Then v ∉ W. Let w = {a, b} − {a'', b''} ∈ W, where {a'', b''} is a pair in the class of {a, b} with two new points. Every local coefficient of v in the sense of the note (at the orbits of tuples of length 0, 1 and 2) is 0 or a local coefficient of w: at the pairs the values are ±1 (those of w at {a, b} and {a'', b''}); at the points a, b, a', b' the vector is ±1 at the slot "smaller (or larger) point of a pair of Q_mid" and 0 elsewhere (those of w at a, b, a'', b''); the total sums over the orbits vanish. So v ∈ Ŵ. (2) By [11] Remark 3.8, the sorts of 𝔹_2[Q] are the orbits of points of 𝔹_2[Q] (where (O2) and [11c] Proposition 4.1 give BLin^eq = Cog = Cog^ex) and the relevant imaginary orbits of 𝔹 at level 2, with the same BLin^eq and Cog^ex; apply Theorem 3.9. ∎

**Remark 3.11 (what is new, and the check against the counterexamples).**
1. *No coordinates, no (D2).* A class k is defined by a 2-set {x, y} in k but by neither point. A coordinate set ([11c] Definition 5.1) that contains the points cannot exist: if k is a coordinate, (C2) fails for Z = {x, y}; if not, co(k) contains at most the element ⋆ of the one-point sort (k defines only k and ⋆, Corollary 3.5), and (C1) fails. The sides of [12a] Proposition 1.9 do not exist either ([12a] Remark 4.4). The special corner of Proposition 3.6 replaces both: moving one point of D, or the two points of a 2-set outside Γ, keeps the class, but moving all points of D changes it.
2. *Where the hypotheses enter.* The constructions use only free amalgamation (Lemma 3.3 and the grids). The Ramsey property enters through (D1) in [11c] Corollary 3.6 and through the order on the classes, which makes every relevant orbit ordered. The constructions do not apply to the counterexamples of [11] §4: in (Q, E, <) with three classes, the classes are not free (there are three of them), and Example 1.5 (1) is a certificate; in (Q, E, <) with infinitely many classes at d = 2, the unordered pairs of classes give the certificate of Example 1.5 (2), and 𝔹 has no relevant sort of unordered pairs (its classes are ordered). So the argument does not prove too much.
3. *Computations.* For random configurations D (up to 8 points, two or three classes besides k), the program builds the grids of Propositions 3.6, 3.7, 3.8, checks that every corner is a copy of D (same type of the closure), lists the killed coordinates by Corollary 3.5, solves the linear system of Lemma 1.2 over F_2, F_3 and Q, and confirms that the vector c' − k, the rectangle, or the difference lies in the image. Negative controls: if the 2-sets of Γ and the flags of k are treated as killed, or if the special corner is removed, the vector is not in the image (Section 6). COMPUTED.

---

## 4. Other candidates

### 4.1 Two independent equivalence relations

**Proposition 4.1.** Let L_1 consist of two unary relations U_R, U_C and two unary set-valued functions ρ, γ. Let 𝒦_2 be the class of finite L_1-structures in which U_R and U_C are disjoint, ρ(x) is one element of U_R and γ(x) one element of U_C for every x outside U_R ∪ U_C ("points"), and ρ, γ are empty on U_R ∪ U_C ("rows", "columns"). Let M_2 be the Fraïssé limit of 𝒦⃗_2, and 𝔸_2 the structure on its points with the order <, the relations E_1 (same row), E_2 (same column), and the binary relations u(x) < v(y) for u, v ∈ {id, ρ, γ}. Then:
1. 𝔸_2 is homogeneous with finitely many relations, its age is a Ramsey class, and it has no algebraicity; the subgroups above the stabiliser G_x of a point x with row r and column c are G_x, G_{rc}, G_r, G_c and G.
2. The sorts of 𝔸_2 are the orbits of points, the cells X_< = {(r, c) : r < c} and X_> = {(r, c) : r > c} (the classes of E_1 ∧ E_2), the rows, the columns and the one-point sort. (D2) fails on the cells.
3. BLin^eq_F(X) = Cog^ex_F(X) for every sort X with at least two elements and every field. Hence W = W^eq for every equivariant W ⊆ Lin_F binom(𝔸_2, 1).

*Proof. The proofs of Section 3 apply to unary functions; the points, rows and columns form a coordinate set, and [11c] Proposition 5.3 gives the extractable vectors.* (1) 𝒦_2 is a free amalgamation class (unary functions never meet both sides of a free amalgam), so 𝒦⃗_2 is a Ramsey class by [EHN] Theorem 1.3 (CITED). The proofs of Lemmas 3.2 and 3.3 apply word for word (every row and column is ρ or γ of a point, by the extension property; the closure of a set of points Z is Z with the rows and columns of its points). For the subgroups, the closure of x is {x, r, c}, and Step 0 of Lemma 3.4 and Lemma 3.3 (2) apply to C' ∪ {x} for C' = {r, c}, {r}, {c}, ∅. If H ⊇ G_x fixes r and c, Step 0 gives H ∈ {G_x, G_{rc}}. If H fixes r and moves c, take h ∈ H with h(c) ≠ c; the point h(x) is not in cl{x, h(c)} = {x, r, c, h(c)}, so some g ∈ G_{cl{x, h(c)}} moves h(x); then h^(-1) g h ∈ H ∩ G_c moves x, so H ∩ G_c = G_{rc} by Step 0, and H = G_r by Step 0. If H moves r and c, then H ∩ G_r ∈ {G_x, G_{rc}, G_r} by the previous cases. If H ∩ G_r = G_r, then H = G by Step 0; similarly for c. Otherwise H ∩ G_r fixes c and H ∩ G_c fixes r; take h ∈ H with h(r) ≠ r; then h(c) ≠ c, h(c) ∉ cl{x, h(r)} = {x, r, c, h(r)}, some g ∈ G_{cl{x, h(r)}} moves h(c), and h^(-1) g h ∈ H ∩ G_r moves c, a contradiction.
(2) By (1), the quotients of an orbit of points are the points, the cells (G_{rc}), the rows, the columns and the one-point sort. Two cells (r, c), (r', c') lie in one orbit if and only if r, c and r', c' are in the same order, since the closure of {r, c} is {r, c}. A cell is defined by its row and its column together, but by neither (Lemma 3.3 (1)).
(3) Let 𝒞 be the set of points, rows and columns. (C1): a point is defined by {x, r, c} ⊆ co(x); a cell (r, c) by co = {r, c}; rows and columns by themselves; ⋆ by ∅. (C2): if no element of a finite Z ⊆ 𝒞 defines the row r, then Z contains neither r nor a point of r, so r ∉ cl(Z), and its G_Z-orbit is infinite (Lemma 3.3 (1)); similarly for columns and points. (C3) is clear. By [11c] Proposition 5.3 (checked), the vectors x − x' (x' a point of the same cell), r − r', c − c' and, for a cell (r, c), a rectangle (r, c) − (r', c) − (r, c') + (r', c') are intrinsically extractable; the four cells of the rectangle lie in the orbit of (r, c). On an orbit of points, BLin^eq_F is the set of vectors with zero sums over each cell (the finest relation other than equality, by (1)); it is spanned by differences of two points of one cell, and these form one orbit up to sign. Rows and columns: BLin^eq is the set of vectors with sum 0, spanned by the differences, which form one orbit up to sign. On X_<, BLin^eq_F is the set of vectors with zero row and column sums; the pivot argument of Proposition 3.7 (a row below the support and a column above it) shows that it is spanned by rectangles whose four cells lie in X_<, that is, with r, r' < c, c'; all these 4-tuples form one orbit up to sign, the orbit of the extractable rectangle. X_> is symmetric. The last claim is [11c] Corollary 3.6 with (D1) from the Ramsey property. ∎

This candidate has coordinates; it behaves like the grid and (Q², E, <_lex). It was suggested by the task because of the cells; they are handled by switches of rows and columns.

**Remark 4.2 (trivial intersection gives algebraicity; PROVED).** Let E_1, E_2 be invariant equivalence relations on an orbit O of points with E_1 ∧ E_2 = equality. If some points x, y, z ∈ O satisfy z E_1 x, z E_2 y and z ∉ {x, y}, then z is the only point of [x]_{E_1} ∩ [y]_{E_2}, so z is defined by {x, y}, and A has algebraicity. In a generic structure with such E_1, E_2 these configurations occur (by the extension property). So the variant "with trivial intersection" is outside the hypothesis of Problem 5.2. As a structure B for the blow-up construction (algebraicity allowed), it is a "partial grid"; the full grid is row 64 of [11].

### 4.2 Trees: where the special corner fails

The next lemma says when Proposition 2.2 cannot be used.

**Lemma 4.3 (rigidity blocks the special corner).** Let e ∈ X and Y ⊆ 𝔖 finite. Suppose that some killed coordinates y_1, …, y_m ∈ Y_e have the following property: if g ∈ G and h_1, …, h_m ∈ G_e satisfy g(y_i) = h_i(y_i) for every i, then g(e) = e. Then no family as in Proposition 2.2 exists for (e, Y).

*Proof. At the special corner every y_i is moved by an element of G_e.* Suppose that such a family exists. Replacing every g_U by g_∅^(-1) g_U, we may assume g_∅ = 1; then e* = e. Let T_i = T_{y_i}. The value g_M(y_i) equals g_{M ∩ T_i}(y_i), and M ∩ T_i ∈ ↓𝒯, so h_i = g_{M ∩ T_i} fixes e. The hypothesis gives g_M(e) = e = e*, against (a). ∎

*Examples.* (1) For a 2-set e = {a, b} and y_1 = a, y_2 = b (points do not define a pair), the property holds: g(a) = h_1(a) = a and g(b) = b. So for real tuples the special corner is useless, and switches are used instead; this is consistent with Proposition 3.8. (2) For a class k of 𝔹 and the two points of a pair in k, the property fails: the corner D_D of Proposition 3.6 moves each point by an element of G_k, but not both at once. (3) Let A be a convexly ordered C-relation in which every node has the same finite number of branches, e a node n at level 2, and y_1, …, y_m leaves of D in at least two cones of n. If h_i ∈ G_n, then h_i(y_i) lies in the cone of n that contains y_i, since G_n preserves the order of the finite set of cones of n, so it fixes each cone. If g(y_i) = h_i(y_i) for all i, the leaves g(y_i) lie in at least two cones of n, so their meet g(n) is n. So the special corner never applies to a node n and a set D with leaves in two cones of n. **PROVED.** (If D has leaves in one cone only, D does not define n, and the trivial family g_∅ = 1, g_M ∈ G_{cl(D)} moving n applies.) For binary branching, [12a] Proposition 1.9 and [12b] Proposition 5.5 use two "sides" instead.

**Remark 4.4 (trees with three branches; sketch, OPEN).** Consider the node n of a convexly ordered C-relation with three branches at every node (I have not checked that its age is a Ramsey class). Let L_1, L_2, L_3 be the leaves of D in the three cones of n and O the other leaves. Any two of L_1, L_2, L_3 define n, so a move that fixes two sides fixes n, and the two-sided proposition of [12a] does not apply. A switch with one move for each side seems to work: π_1 fixes O ∪ L_1 and moves n up to n_1; π_2 fixes O ∪ L_2 ∪ π_1(L_2), hence n_1, and moves n to n_2 on the path from n towards n_1; π_3 fixes O and the images of L_3 under the products of π_1, π_2, hence n_1 and n_2, and moves n to n_3. For P = (1 − π_3)(1 − π_2)(1 − π_1), a killed coordinate inside L_i ∪ O is fixed by π_i together with its images under the earlier moves, so P kills it. Moreover (1 − π_1)(n) = n − n_1; π_2 fixes n_1, so (1 − π_2)(n − n_1) = n − n_2; π_3 fixes n_2 (the meet of a leaf of L_3 and its image under π_2), so P(n) = n − n_3 ≠ 0. I have not checked every step (in particular the cancellations and the case where some L_i is empty), so this stays OPEN; it is the natural r-sided version of [12a] Proposition 1.9 (open problem 2 of [12a]).

### 4.3 Sorts with an invariant operation

**Remark 4.5 (what a certificate needs; discussion).** Suppose that a sort X carries a G-invariant binary operation ∘ such that e = y_1 ∘ y_2 is defined by {y_1, y_2} but by neither, and that the certificate of Lemma 1.3 uses Y = {y_1, y_2, ⋆}. Then f_0(g(y_1) ∘ g(y_2)) = f_1(g(y_1)) + f_2(g(y_2)) + c for all g. For a Ramsey structure we may take f_0, f_1, f_2 invariant under G_S for a finite S (Proposition 1.4), so they take finitely many values, and the partitions they define form a finite "affine" quotient of ∘ on the orbit of (y_1, y_2): the value class of y_1 ∘ y_2 is the sum of the value classes of y_1 and y_2. For a group this is a character with finite image; in a structure homogeneous in a finite relational language, an infinite sort carries no invariant group structure ([11d] Corollary 4.3, from Macpherson). For free partial operations, as in a free amalgamation class with a binary function on the classes, I expect the special corner to apply as in Section 3 (not checked). I know no Ramsey structure with finitely many relations and no algebraicity with an invariant total quasigroup on an infinite sort; row 81 of [11] stays OPEN, and such a sort with an invariant affine quotient would be the most direct source of a counterexample.

---

## 5. Global check against the counterexamples

- *(Q, E, <) with 3 ≤ n < ω classes, d = 1 (not Ramsey).* Example 1.5 (1) gives a certificate, so Cog^ex = 0 on the sort of classes, as known. The positive results of Sections 3 and 4 use free amalgamation and do not apply. The control `control3` finds image 0 in all 300 random windows for D = one point in each other class.
- *(Q, E, <) with n = ω, d = 2 (not Ramsey).* Example 1.5 (2) gives a certificate through the unordered pairs of classes, in every characteristic. 𝔹 has no unordered relevant sort; its classes are ordered.
- *A_1 (not Ramsey, real orbits).* Nothing in this report concerns A_1. Lemmas 1.3, 2.1 and Proposition 2.2 hold for every structure, but they only give inclusions; Proposition 1.4 (exactness) uses the Ramsey property.
- *[11] §4.5 (C-relation, v = z_1 − z_3).* Lemma 4.3 shows that the special corner does not apply to nodes, so it does not conflict with the failure of the group argument there.
- *Where the Ramsey property is used.* In Proposition 1.4 (through [Ev] Corollary 1.5), in Theorem 3.9 and Proposition 4.1 (through (D1) in [11c] Corollary 3.6), and to make 𝔹 and 𝔸_2 legitimate test cases. The constructions of extractable vectors use free amalgamation only. So these results do not show where the Ramsey property is necessary; they show that the free part of a structure causes no obstruction.

---

## 6. Computations

Program: `experiments/local-coefficients/examples/refute12d.rs` (Rust, exact linear algebra of the crate over F_2, F_3 and Q). Commands, run in `experiments/local-coefficients` after `cargo build --release --example refute12d`; each takes less than one minute.

| command | what it checks | result |
|---|---|---|
| `mobius 3` … `mobius 6` | Lemma 2.1 for every graph Γ with an edge on n vertices: 𝒯 = singletons and non-edges, corners = independent sets and the all-ones vector | 7, 63, 1023, 32 767 graphs; no failure over F_2, F_3 (and Q for n ≤ 5) |
| `complexes 6 2000 1` | Lemma 2.1 for random complexes on 6 points and a random set outside | 1894 complexes; no failure over F_2, F_3 |
| `classgrid 1000 7 11` | the grid of Proposition 3.6 with all independent sets of Γ (not only the faces of 𝒯) as corners | 1000 configurations; all corners are copies; non-zero image over F_2, F_3, Q |
| `sorts 2000 8 7`, `sorts 2000 7 8` | the grids of Propositions 3.6, 3.7, 3.8 on random configurations (up to 8 points); all corners copies; the expected vector (c' − k, rectangle, difference) in the image of the solutions of Lemma 1.2 | class 4000/4000, flag 2004/2004, pair 4000/4000, point 4000/4000, over F_2, F_3 and Q |
| `controls 1000 7 3` | negative controls for the classes: (i) the 2-sets and flags of k treated as killed; (ii) no special corner | expected vector not in the image in 1000/1000 cases for (i) and for (ii) |
| `control3 300 1` | (Q, E, <) with three classes, d = 1, random windows | image 0 for D = one point in each other class (300/300); image non-zero for D = one point (300/300) |

COMPUTED. In `sorts`, the killed coordinates are listed with Corollary 3.5 (points, 2-sets, classes, all flags (x, ℓ) with x ∈ D and ℓ a class of cl(D)), and the types of the corners are compared as finite ordered structures (interleaving of points and classes, table of F, place of the class of e). The program checks the constructions; it does not check Lemma 3.4, which it uses.

---

## 7. The obstacle and open problems

1. **Problem 5.2 in general (OPEN).** No candidate gave a counterexample. By Proposition 1.4, a counterexample to Problem 5.2 for a Ramsey structure is a decomposable G_S-invariant function (a certificate). The known certificates come from finite sorts and symmetric sorts, which (AD) excludes, and group-like certificates are excluded by finite homogeneity.
2. **Three mechanisms.** Extractable vectors come from switches of coordinates ([11c] Prop. 5.3), from sides ([12a] Prop. 1.9) and from the special corner (Proposition 2.2). Lemma 4.3 shows that the special corner cannot work where the killed coordinates pin e; switches and sides are made for that case. A general proof would have to split the killed coordinates of every configuration into a rigid part (switches or sides) and a free part (special corner). I do not know how to do this in general.
3. **Hardest test cases.** (a) Nodes of trees with three or more branches at level 2: rigid (Lemma 4.3), no coordinates, more than two sides; Remark 4.4 sketches a switch with one move per side (OPEN). (b) Structures that combine tree-like constraints with free structure (for example a generic equivalence relation on the 2-sets of a C-relation); there both the rigid and the free parts occur in one configuration. (c) Sorts with a total invariant operation (Remark 4.5).
4. **Spanning.** Even with extractable vectors, BLin^eq = Cog^ex needs a spanning argument (pivots in Propositions 3.7 and 3.8). For real orbits this is (MS^eq), open without the pivot property ([11] row 26); Problem 5.2 contains it ([11] Remark 3.8).
5. **𝔹 at higher levels, and free amalgamation classes with functions (OPEN).** The methods of Section 3 (Lemma 3.4, grids, pivots) should extend to 𝔹 at every level d, and to every ordered free amalgamation class in a finite language with set-valued functions ([EHN]). This would give Problem 5.2 for all their blow-ups. I have not done it.
6. **A finite search for certificates.** For given S and Y, the existence of an invariant certificate is a linear-algebra question on the finitely many joint G_S-orbits of the coordinates of the copies of (e, Y) (Proposition 1.4). A program that enumerates these orbits for structures given by their ages (as the crate does) could search for counterexamples systematically. I did not write it.
