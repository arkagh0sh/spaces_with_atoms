# 12c. Sorts as structures with closures (Strategy C for Problem 5.2)

This report belongs to the work on `experiment.tex` ("the note"). It attacks Problem 5.2 of `proof/11-imaginaries.md` ([11]) with Strategy C: view the point-imaginaries as a structure in which a point can define other points, and run the method of Chapter 4 of the note in that structure. References: [11a], [11b], [11c], [11d] are the reports `proof/11a-...` to `proof/11d-...`; [11b-c], [11c-c] are their checks; [12a], [12b] are the reports `proof/12a-sorts-coordinates.md` and `proof/12b-sorts-group.md` (Strategies A and B, unchecked). Labels such as `lem:support` are labels of the note. [KPT] is Kechris, Pestov, Todorcevic (2005); [BPT] is Bodirsky, Pinsker, Tsankov (2013), as in the note. [EHN] is Evans, Hubička, Nešetřil, *Ramsey properties and extending partial automorphisms for classes of finite structures*, arXiv:1705.02379v3 (text in the scratchpad, `dl/ehn/ehn.txt`). Setting 2.1, Definitions 2.2 to 2.6 of [11] (imaginary orbits, BLin^eq, Cog^ex, (AD), (D1), (D2)) are used without change.

**Status marks.** PROVED: this report gives a complete proof (nobody has checked it). CITED: the statement is at the place given; I read it there. COMPUTED: a program checked a finite statement. OPEN: not known. FALSE: refuted by an example.

**Status of this file.** Finished (first run). Nobody has checked it. I wrote no new program; Section 9 lists runs of the existing program of [11d].

---

## 0. Result

**Answer to Problem 5.2.** OPEN in general. Strategy C proves it for a large class of structures, and it locates the remaining obstacle precisely.

1. **Reduction (Section 1; PROVED, one step CITED).** Let A have a Ramsey age. The set M of all point-imaginaries, with G = Aut(A) acting on it, is a homogeneous structure (in the canonical language of [KPT]) with a G-invariant linear order and a Ramsey age; in M, acl = dcl and the closure of a finite set is finite; and M is closed under point-imaginaries. Problem 5.2 for A is exactly the statement "BLin^eq_F(X) = Cog^ex_F(X) for every orbit X of points of M with at least two elements" (Proposition 1.2). In M, (D2) at x says that the closure is *unary* at x in the sense of [EHN], Section 2. So the hard case of Problem 5.2 is a non-unary closure.

2. **The main step for unary closures (Sections 2 to 5; PROVED).** Call a G-invariant set 𝒞 of imaginaries a *unary coding set* if every open subgroup of G is the pointwise stabiliser of a finite subset of 𝒞 (elimination of imaginaries to 𝒞), and definable closure on 𝒞 is unary (Definition 2.2). If the age of A is a Ramsey class and A has a unary coding set, then BLin^eq_F(I) = Cog^ex_F(I) for every imaginary orbit I with at least two elements, at every level, over every field (Theorem 5.3). Consequently W = W^eq for every d and every equivariant W, and Problem 5.2 holds for A. No algebraicity is not assumed. The proof is Chapter 4 of the note with three changes: a move of a coordinate fixes only the elements that are not above it; the moves of a switch are chosen one after the other, each fixing the images of the earlier ones; and `lem:support` is replaced by elimination of imaginaries to 𝒞 (Lemma 2.7), which needs no "fix the other atoms" condition.

3. **Examples (Section 6; PROVED, Ramsey properties CITED or from checked reports).** A structure with no algebraicity and least supports has the unary coding set A, and for 𝒞 = A this is equivalent to least supports (Proposition 6.1); so Theorem 5.3 contains `cor:ramsey-main`. Unary coding sets pass to blow-ups B_d[Q] (Proposition 6.2). Hence every iterated blow-up of a Ramsey structure with least supports and no algebraicity satisfies W = W^eq at every level (Corollary 6.3). This includes (Q², E, <_lex) and the structures N_k with k nested convex equivalence relations. **New decided cases:** (Q², E, <_lex) at every level d ≥ 3, and N_k (k ≥ 2) at every level d ≥ 2. Row 77 of [11] listed (Q², E, <_lex) at d = 3 and two nested relations at d = 2 as open.

4. **Limits (Section 7; PROVED).** The convexly ordered binary branching C-relation and all its blow-ups have no unary coding set (Proposition 7.1). So the closure version of least supports (Definition 2.2) fails for some Ramsey structures with acl = dcl, and Theorem 5.3 does not decide Problem 5.2 for the blow-ups C_d[Q], d ≥ 3. The closure version of `lem:support` itself holds whenever imaginaries are coded (Lemma 2.7); what fails without a unary closure is the supply of movers: the slice method moves an atom together with what it defines, but a point of the closure that only several atoms define together (a meet) is fixed by every such move (Remark 7.2). This is the obstruction of [11], Section 4.5, seen from the closure side.

| # | statement | status | where | new |
|---|---|---|---|---|
| 1 | M (point-imaginaries) is homogeneous in the canonical language, with an invariant order and a Ramsey age; acl = dcl, finite closures; closed under point-imaginaries | PROVED; Ramsey part CITED ([KPT] Thm. 4.7, proof, and Thm. 4.8) | Prop. 1.2 | yes |
| 2 | Problem 5.2 for A ⟺ BLin^eq = Cog^ex on the orbits of points of M | PROVED | Prop. 1.2 (5) | yes (formal) |
| 3 | A natural finite language need not make M homogeneous; M has algebraicity; least supports for inclusion fail in M | PROVED (example) | Rem. 1.3 | partly ([12b] Lemma 3.2) |
| 4 | Closed sets, switches, duo orbits, cogs for closed configurations; cogs are balanced | PROVED | Defs. 2.4, 3.1, 3.3; Lemmas 3.2, 3.4 | yes |
| 5 | Balanced vectors of an imaginary orbit are balanced vectors of an orbit of closed sets | PROVED | Lemma 2.6 | yes |
| 6 | Closure version of `lem:support`: under elimination of imaginaries to 𝒞, a group that moves every element of co(S ∪ T) \ co(S) contains G_S | PROVED | Lemma 2.7 | yes |
| 7 | Closed cogs are intrinsically extractable | PROVED | Lemma 3.5 | yes |
| 8 | Twin rules with closures exist (Ramsey, unary closure) | PROVED | Lemma 4.2 | yes |
| 9 | Slices, transfer at non-maximal positions, twin-rule cogs at maximal positions, moving one atom | PROVED | Lemmas 4.4 to 4.7 | yes |
| 10 | Main step for closed sets: BLin_S(Q) = Cog_S(Q) for every finite S ⊆ 𝒞 and every S-orbit of closed sets | PROVED | Thm. 5.2 | yes |
| 11 | Ramsey age and a unary coding set give BLin^eq = Cog^ex on every imaginary orbit, W = W^eq at every level, and Problem 5.2 | PROVED (uses checked results of [11c]) | Thm. 5.3 | yes |
| 12 | No algebraicity and least supports give a unary coding set (𝒞 = A) | PROVED | Prop. 6.1 | yes |
| 13 | Unary coding sets pass to blow-ups B_d[Q] | PROVED | Prop. 6.2 | yes |
| 14 | Iterated blow-ups of Ramsey structures with least supports, in particular (Q², E, <_lex) and N_k: W = W^eq at every level d, every field | PROVED | Cor. 6.3 | yes for CE at d ≥ 3 and N_k at d ≥ 2 |
| 15 | The C-relation and its blow-ups have no unary coding set | PROVED (from checked facts of [11b]) | Prop. 7.1 | yes |
| 16 | "Every Ramsey structure with acl = dcl has the closure version of least supports (a unary coding set)" | FALSE (row 15) | Rem. 7.3 | yes |
| 17 | Problem 5.2 for structures without a unary coding set, for example C_d[Q] with d ≥ 3 | OPEN | Section 7 | |
| 18 | N_3 at d = 2 (F_2, F_3) and CE at d = 3 (F_3): no instance with W ≠ W^eq | COMPUTED | Section 9 | yes (runs) |

**The four items of the task.** (1) Notions: closed sets over S, their orbits and maximal positions, BLin_S (Definition 2.4); switches, duo orbits and cogs of closed sets (Definitions 3.1, 3.3); BLin^eq of an imaginary orbit lies in BLin_∅ of its orbit of codes (Lemma 2.6); cogs are intrinsically extractable (Lemma 3.5). (2) Twin rules with closures exist (Lemma 4.2), twin-rule cogs (Lemma 4.6), the closure version of `lem:support` (Lemma 2.7); the closure version of least supports fails for the C-relation (Proposition 7.1, Remark 7.3). (3) BLin^eq = Cog^ex on every orbit, under a unary coding set (Theorem 5.3); the general case is OPEN. (4) The reduction (Proposition 1.2): M is homogeneous with a Ramsey age in the canonical language; in a natural finite language homogeneity can fail (Remark 1.3 (c)); M has algebraicity, so the right object is a unary coding set, not M itself.

**The obstacle.** The method needs, for every atom y of a balanced vector, a move of y that changes the vector by cogs, and it needs these moves to reach every element of the closure of the atoms. With a unary closure every element of the closure lies below one atom, and the slice of the vector at that element controls the move (Lemma 4.7). With a non-unary closure (a node that two leaves define together) there is no slice at the node, and every move of an atom that a twin rule provides fixes the node ([11b], Proposition 5.2). A proof of Problem 5.2 in general must move such "joint" elements of the closure; this is the content of the ad hoc arguments of [12a] and [12b] for the C-relation at level 2.

---

## 1. Point-imaginaries as a structure with closures

**Setting 1.1.** A, G = Aut(A) and F are as in [11], Setting 2.1, and the age of A is a Ramsey class. An *imaginary* is an element of a transitive G-set whose point stabilisers are open (in the topology of `conv:topology`). Such a G-set is isomorphic to an imaginary orbit over ∅ in the sense of [11], Definition 2.2: if G_e ⊇ G_D with D ⊆ A finite, Steps 1 and 2 of the proof of `lem:support` give an invariant equivalence relation on the orbit of an enumeration of D with a class of stabiliser G_e ([12b], Fact 1.1 (a)). For a finite set Z of imaginaries, G_Z is its pointwise stabiliser, and Z *defines* x if G_Z ⊆ G_x. By [11a], Lemma 2.3 (checked), A satisfies (AD): if the G_Z-orbit of an imaginary x is finite, then Z defines x. G and every open subgroup of G are extremely amenable (`thm:kpt`; [BPT], Lemma 13).

**Proposition 1.2 (the structure of point-imaginaries).** Let M be the union of all sorts of A ([11], Definition 2.2, d = 1); its elements are the point-imaginaries.
1. M is the union of finitely many G-orbits, it contains A (the sorts O/= for the orbits O of points), and G acts faithfully on M. Let M_G be the induced structure of [KPT], Section 2 (one n-ary relation for each G-orbit on M^n, n ≥ 1). Then Aut(M_G) = G.
2. There is a G-invariant linear order ≺ on M. The structure (M_G, ≺) is homogeneous, and its age is a Fraïssé order class with the Ramsey property in the sense of [KPT] (CITED: [KPT], proof of Theorem 4.7, (i) ⇒ (ii), and Theorem 4.8).
3. For a finite Z ⊆ M let cl(Z) be the set of the x ∈ M that Z defines. Then cl(Z) is finite, cl(cl(Z)) = cl(Z), and an element of M with a finite G_Z-orbit lies in cl(Z) (acl = dcl).
4. Let X ⊆ M be a G-orbit and ≈ a G-invariant equivalence relation on X. Then there is a bijective G-map from X/≈ onto a G-orbit contained in M.
5. Let X be a sort of A with at least two elements. Then BLin^eq_F(X) and Cog^ex_F(X) are the same whether they are computed for A (with d = 1) or for M (with X as an orbit of points of M and d = 1).

So Problem 5.2 for A is the statement: *BLin^eq_F(X) = Cog^ex_F(X) for every G-orbit X ⊆ M with at least two elements*. This is a main step "of length one" for a structure in which acl = dcl and closures are finite.

*Proof. Everything is a statement about the permutation group G on M; the Ramsey property comes from extreme amenability through [KPT].*
(1) A has finitely many orbits of points (`thm:homogeneous-oligomorphic`), and an orbit O carries finitely many G-invariant equivalence relations, since each is a union of some of the finitely many G-orbits on O × O. Since A ⊆ M, G acts faithfully. Clearly G ⊆ Aut(M_G). Let σ ∈ Aut(M_G). It preserves every G-orbit on M^n, so it maps A onto A and preserves every G-orbit on A^n. The relations of A are unions of such orbits, so σ|_A ∈ Aut(A) = G. Put g = σ|_A and τ = g^(-1)σ. Then τ fixes A pointwise. Let x = [a] be a class in a sort O/~. The pair (a, x) lies in the G-orbit R of pairs (b, [b]), and (a, y) ∈ R implies y = [a]. Since τ preserves R and fixes a, τ(x) = x. So σ = g ∈ G.
(2) The set of linear orders of M is a non-empty closed subset of {0, 1}^{M × M}, G acts on it continuously (stabilisers are open), and G is extremely amenable; a fixed point is a G-invariant order ≺. Every partial isomorphism between finite substructures of (M_G, ≺) maps a tuple to a tuple in the same G-orbit, so it extends to an element of G: (M_G, ≺) is homogeneous with automorphism group G. The rest is the cited argument of [KPT]: there G is a closed subgroup of S_∞ that preserves ≺, and the age of the expansion of the induced structure by ≺ has the Ramsey property; I read this in `dl/kpt/kpt.txt`, lines 1088 to 1114.
(3) Z is defined by a finite set D ⊆ A of points (the union of representatives). G_D has finitely many orbits on each G-orbit of M (`lem:finitely-many-orbits`, applied to an orbit of tuples and its quotient). Elements of cl(Z) are fixed points of G_D, so there are finitely many. If Z defines every element of cl(Z), then G_Z ⊆ G_{cl(Z)}, so cl(cl(Z)) ⊆ cl(Z). The last claim is (AD).
(4) X = O/~ for an orbit O of points. Let ~' be the preimage of ≈ on O. It is a G-invariant equivalence relation, and [b]_~ ↦ [b]_{~'} induces a bijective G-map X/≈ → O/~' ⊆ M.
(5) Definitions 2.4 and 2.5 of [11] use the G-set X, its G-invariant equivalence relations, the group algebra F[G], and "defines" between X and the relevant imaginaries for d = 1. By (4), every relevant imaginary of M for d = 1 is interdefinable with an element of M, and the elements of M are the relevant imaginaries of A for d = 1. If ψ is a bijective G-map with ψ(y) = y', then P(y') = ψ_*(P(y)), so P(y) = 0 if and only if P(y') = 0, and y defines e if and only if y' does. ∎

**Remark 1.3 (what fails in M).**
- (a) *Algebraicity.* If some sort X = O/~ with at least two elements is not an orbit of points (~ is not equality), then a point a defines its class [a] ≠ a. So M has algebraicity, and Chapter 4 of the note does not apply to M as it stands: `lem:twin-rule-exists` moves an atom while it fixes all other atoms, which is impossible when the other atoms define it.
- (b) *Least supports.* In the same case, least supports for inclusion fail in M: {a} and {[a]} are disjoint supports of [a] ([12b], Lemma 3.2).
- (c) *Finite language.* A natural finite language need not make M homogeneous. Take A = (Q², E, <_lex), M = points ∪ classes ∪ {⋆}, and the language with the order and E of A on the points, a unary predicate for the classes, the membership relation, and an invariant order ≺ that puts all points before all classes and orders the classes by the induced order. A point a and a class C with a ∉ C satisfy the same atomic formulas whether the class of a lies before or after C, but these two pairs lie in different G-orbits. (An order that puts every class just before its points repairs this example; I did not check homogeneity there.) Whether some finite relational language with an invariant order always makes M homogeneous is OPEN. Nothing below needs it: all notions and proofs use only the permutation group G on the imaginaries.
- (d) *(D2) is unary closure.* For x ∈ M not fixed by G, condition (D2) at x says: if x ∈ cl(Z) for a finite Z ⊆ M, then x ∈ cl({z}) for some z ∈ Z. This is the condition that the closure is *unary* at x ([EHN], Section 2: "Closure in A is unary if Cl_A(B) = ⋃_{v ∈ B} Cl_A(v)"; CITED, `dl/ehn/ehn.txt`, lines 327 to 329). Under (D2), Problem 5.2 is known ([11], Remark 3.8). So the literal plan of Strategy C (Chapter 4 for M, with tuples replaced by closed sets) meets exactly the non-unary part of the closure of M. Sections 2 to 6 show that it suffices to find *some* set of imaginaries with a unary closure that codes all imaginaries; it need not be M. For example, for Ord_2[Q] the closure of M is not unary ((D2) fails, [11a], Example 5.5), but the points of Ord_2[Q] together with the points of Ord form a unary coding set (Proposition 6.2).

---

## 2. Unary coding sets and closed sets

Throughout Sections 2 to 5, A, G and F are as in Setting 1.1.

**Definition 2.1.** Let 𝒞 be a G-invariant set of imaginaries. For a finite set Z of imaginaries, co(Z) is the set of the x ∈ 𝒞 that Z defines; co(z) = co({z}). On 𝒞 we write x ≤ y if y defines x.

**Definition 2.2 (unary coding set).** A *unary coding set* for A is a G-invariant set 𝒞 of imaginaries that is the union of finitely many G-orbits and satisfies:
- (UC1) (codes) every open subgroup of G equals G_Y for some finite Y ⊆ 𝒞;
- (UC2) (unary closure) if a finite set Z ⊆ 𝒞 defines x ∈ 𝒞, then G fixes x or some z ∈ Z defines x;
- (UC3) two distinct elements of 𝒞 do not define each other.

(UC1) is elimination of imaginaries to 𝒞, with codes that are finite sets: every imaginary e is interdefinable with a finite subset of 𝒞 (take H = G_e). (UC2) says that definable closure on 𝒞 is unary in the sense of [EHN]. (UC3) can always be arranged: under (AD), two distinct elements of one G-orbit do not define each other ([11a], Lemma 2.5, checked); and if (UC1) and (UC2) hold and two orbits of 𝒞 are interdefinable element by element, deleting one of them keeps (UC1) and (UC2). Under (AD), (UC2) and (UC3) are conditions (C2) and (C3) of [11c], Definition 5.1, for the whole set 𝒞, and (UC1) implies (C1) for all imaginaries (Lemma 2.3 (4)). So a unary coding set is a coordinate set in the sense of [11c] with the extra property (UC1). [11c], Remark 5.5, [12a], Remark 2.4, and the obstacle of [12b] ask for the main step on "tuples of coordinates"; Theorem 5.2 below provides it under (UC1).

**Lemma 2.3 (basic facts).** Let 𝒞 be a unary coding set.
1. co(Z) is finite for every finite set Z of imaginaries.
2. For a finite Z ⊆ 𝒞, co(Z) = co(∅) ∪ ⋃_{z ∈ Z} co(z). For every imaginary e, co(co(e)) = co(e).
3. ≤ is a partial order on 𝒞, co(z) = {x ∈ 𝒞 : x ≤ z}, and co(∅) is the set of the elements of 𝒞 that G fixes.
4. G_e = G_{co(e)} for every imaginary e.
5. Let S, Z ⊆ 𝒞 be finite and x ∈ 𝒞 \ co(S), and suppose that no element of Z is ≥ x. Then the G_{S ∪ Z}-orbit of x is infinite.
6. There is a G-invariant linear order ◁ on 𝒞.

*Proof. Parts 1 to 3 are bookkeeping; part 4 is (UC1); part 5 is (UC2) with (AD).*
(1) As in Proposition 1.2 (3); 𝒞 has finitely many G-orbits.
(2) "⊇" holds since a superset of a defining set defines. "⊆" is (UC2). If Z defines every element of co(Z), then G_Z ⊆ G_{co(Z)}; with Z = {e} this gives co(co(e)) ⊆ co(e), and "⊇" is clear.
(3) "Defines" is reflexive and transitive; (UC3) gives antisymmetry. The other claims are the definitions.
(4) By (UC1), G_e = G_Y for a finite Y ⊆ 𝒞. Every y ∈ Y is fixed by G_e, so Y ⊆ co(e), and G_{co(e)} ⊆ G_Y = G_e. Conversely G_e fixes co(e) pointwise.
(5) By (2), co(S ∪ Z) = co(S) ∪ ⋃_{z ∈ Z} co(z). It does not contain x: x ∉ co(S), and x ∉ co(z) since z ≱ x. So S ∪ Z does not define x, and by (AD) the orbit is infinite.
(6) As in Proposition 1.2 (2). ∎

Fix ◁. Part 5 is the replacement of "no algebraicity": a coordinate x can be moved while all elements that are not above x stay fixed.

**Definition 2.4 (closed sets, orbits, balanced vectors).** Let S ⊆ 𝒞 be finite.
1. A finite set c ⊆ 𝒞 is *closed over S* if c ∩ co(S) = ∅ and co(S ∪ c) = co(S) ∪ c. By Lemma 2.3 (2), the second condition says: if x ≤ y ∈ c and x ∉ co(S), then x ∈ c.
2. G_S maps closed sets over S to closed sets over S. An *S-orbit of closed sets* is a G_S-orbit Q of closed sets over S; its *length* is m = |c| for c ∈ Q. We list c ∈ Q as c_1 ◁ ⋯ ◁ c_m and identify c with the tuple (c_1, …, c_m); so Lin_F Q, atoms and supports are as in `conv:parameters`. Since G_S preserves ◁, g(c)_j = g(c_j) for g ∈ G_S.
3. A position j is *maximal* in Q if c_j is a maximal element of (c, ≤) for one c ∈ Q; then this holds for every c ∈ Q. M(Q) is the set of maximal positions. It is not empty if m ≥ 1, and every element of c lies below some c_j with j ∈ M(Q).
4. For j ∈ M(Q), let p_j(c) = c \ {c_j}. The set c \ {c_j} is closed over S (an element below another element of c is not c_j, by maximality and Lemma 2.3 (3)). So p_j is a G_S-map from Q onto an S-orbit of closed sets of length m − 1. For v ∈ Lin_F Q, (p_j)_*(v)(b) = Σ_{p_j(c) = b} v(c).
5. BLin_S(Q) is the set of the v ∈ Lin_F Q with (p_j)_*(v) = 0 for every j ∈ M(Q), if m ≥ 1; and BLin_S(Q) = Lin_F Q if m = 0 (then Q = {∅}).

If v ∈ BLin_S(Q) and m ≥ 1, the coefficients of v sum to 0: the map from Q to the one-point set factors through p_j.

**Example 2.5.** (a) Let A have no algebraicity and 𝒞 = A (Proposition 6.1). Then ≤ is equality, the closed sets over S are the finite subsets of A \ S, every position is maximal, p_j deletes the j-th entry, and BLin_S(Q) is BLin_F(Q) of `defn:balanced`. (b) Let A = (Q², E, <_lex) and 𝒞 = points ∪ classes (Corollary 6.3). A class lies below each of its points. The set {[a], a} is closed over ∅; its orbit is a copy of the orbit of points; the only maximal position is that of a, and BLin_∅ is the set of vectors with sum 0 on every class, which is BLin^eq_F of the orbit of points. For c = {C, a, b} with a ◁ b in the class C, the maximal positions are those of a and b, and BLin_∅ is the set of vectors on the pairs inside one class whose sums over each "row" {(a', b) : a' ∈ C, a' < b} and each "column" {(a, b') : b' ∈ C, a < b'} vanish.

**Lemma 2.6 (balanced vectors of an imaginary orbit).** Let 𝒞 be a unary coding set, let I be an imaginary orbit with at least two elements, and put ĉ(e) = co(e) \ co(∅) for e ∈ I. Then ĉ is a bijective G-map from I onto an ∅-orbit Q_I of closed sets of length at least 1, and ĉ_* maps BLin^eq_F(I) into BLin_∅(Q_I).

*Proof. The code co(e) defines e; deleting a maximal element gives a non-injective G-map, whose kernel is an invariant relation.* Since co(g(e)) = g(co(e)), ĉ is a G-map. If ĉ(e) = ĉ(g(e)), then g fixes the finite set ĉ(e) setwise; it preserves ◁, so it fixes it pointwise, and it fixes co(∅). So g ∈ G_{co(e)} = G_e (Lemma 2.3 (4)), and g(e) = e. The set ĉ(e) is closed over ∅ by Lemma 2.3 (2). If ĉ(e) were empty, then G_e = G_{co(∅)} = G, and I would have one element. Let j ∈ M(Q_I), c = ĉ(e) and x = c_j. No element of c \ {x} is ≥ x, so by Lemma 2.3 (5) some g ∈ G_{c \ {x}} moves x; then g(c) ≠ c and p_j(g(c)) = p_j(c). So p_j ∘ ĉ is a non-injective G-map on I. Its kernel is a G-invariant equivalence relation on I other than equality, and its class sums of u ∈ Lin_F I are the values of (p_j)_*(ĉ_*(u)). So u ∈ BLin^eq_F(I) gives ĉ_*(u) ∈ BLin_∅(Q_I). ∎

The converse inclusion also holds under (UC1) (every invariant relation on Q_I is "equal on a closed subset of positions", as in `lem:least-supports-coordinates` (1)); it follows from Theorem 5.3 below, so I do not prove it separately.

**Lemma 2.7 (support lemma with closures).** Let 𝒞 satisfy (UC1) (no other hypothesis). Let S, T ⊆ 𝒞 be finite and K a subgroup of G with G_{S ∪ T} ⊆ K ⊆ G_S. Suppose that for every u ∈ co(S ∪ T) \ co(S) some h ∈ K satisfies h(u) ≠ u. Then K = G_S.

*Proof. K is the stabiliser of a finite subset of co(S ∪ T), and no element outside co(S) can lie in it.* K is open, since it contains G_{S ∪ T}. By (UC1), K = G_Y for a finite Y ⊆ 𝒞. Since G_{S ∪ T} ⊆ G_Y, Y ⊆ co(S ∪ T). Every element of Y is fixed by K. So, by the hypothesis, Y ⊆ co(S). Then G_S fixes Y pointwise, and G_S ⊆ G_Y = K. ∎

Compare `lem:support`. There, A has least supports and no algebraicity; with 𝒞 = A, (UC1) holds (Proposition 6.1) and co(S ∪ T) \ co(S) = T, so Lemma 2.7 contains `lem:support`. Lemma 2.7 does not ask the movers to fix the other atoms: the uniqueness of least supports is replaced by the coding (UC1). The hypothesis "K moves every element of co(S ∪ T) \ co(S)" is the place where unary closure will matter (Remark 7.2).

---

## 3. Switches and cogs for closed sets

Let 𝒞 be a unary coding set, S ⊆ 𝒞 finite and Q an S-orbit of closed sets of length m ≥ 1.

**Definition 3.1 (switches).** Let c ∈ Q, let D ⊆ 𝒞 be finite with S ∪ c ⊆ D, and let j_1, …, j_r be the maximal positions of Q in some order. A *switch of c over D* is a tuple (π_1, …, π_r) ∈ G^r such that, with Z_0 = D and Z_l = Z_{l−1} ∪ π_l(Z_{l−1}), for every l:
- (sw1) π_l(x) = x for every x ∈ Z_{l−1} with x ≱ c_{j_l};
- (sw2) b_{j_l} := π_l(c_{j_l}) ∉ Z_{l−1}.

For K ⊆ M(Q), the *mixed set* (c|b)_K is (c \ {c_j : j ∈ K}) ∪ {b_j : j ∈ K}. The *final set* is c⁺ = (c|b)_{M(Q)}. For K = {j_{l_1}, …, j_{l_s}} with l_1 < ⋯ < l_s, put π_(K) = π_{l_s} ∘ ⋯ ∘ π_{l_1}.

So Z_l is the union of the sets π_(K)(D) with K ⊆ {j_1, …, j_l}. Each move fixes everything produced so far that is not above the coordinate it moves; this is the condition of Step 1 of [11c], Proposition 5.3. For 𝒞 = A with no algebraicity, (sw1) says that π_l fixes Z_{l−1} \ {c_{j_l}}. This is stronger than (sw1) of `defn:switch`, and the note's (sw3) is replaced by the order of composition.

**Lemma 3.2 (switches).** Let (π_1, …, π_r) be a switch of c over D.
1. Every π_l lies in G_S.
2. π_l fixes c_i for every i ≠ j_l, and it fixes b_{j_k} for every k < l.
3. π_(K)(c) = (c|b)_K for every K ⊆ M(Q). In particular (c|b)_K ∈ Q, and the tuple π_(K)(c) is the mixed set listed in the order ◁.
4. The 2^r mixed sets are pairwise distinct.
5. For σ ∈ G_S, (σπ_1σ^(-1), …, σπ_rσ^(-1)) is a switch of σ(c) over σ(D) with final set σ(c⁺).

*Proof. We use maximality of c_{j_l} and the fact that automorphisms preserve ≤.* (1) S ⊆ D, and no element of S is ≥ c_{j_l}, since c_{j_l} ∉ co(S). (2) c_i ∈ D. If c_i ≥ c_{j_l}, then c_i = c_{j_l} by maximality and Lemma 2.3 (3). So c_i ≱ c_{j_l}. For k < l, b_{j_k} ∈ π_k(Z_{k−1}) ⊆ Z_{l−1}. If b_{j_k} ≥ c_{j_l}, then, applying π_k^(-1), c_{j_k} ≥ π_k^(-1)(c_{j_l}) = c_{j_l} (π_k fixes c_{j_l} by the first part), which is false. So π_l fixes b_{j_k}. (3) Induction on s, with (2). Since G preserves ◁, π_(K)(c) is ◁-increasing. (4) By (sw2), b_{j_l} ∉ Z_{l−1} ⊇ D ∪ {b_{j_k} : k < l}. So the b_j are pairwise distinct and not in c, and two mixed sets with different K differ at a position of their symmetric difference. (5) Conjugation maps Z_l to σ(Z_l), and σ preserves ≤ and fixes S. ∎

**Definition 3.3 (duo orbits and cogs).** A *duo orbit* of Q is a G_S-orbit Δ of pairs (c, c') ∈ Q × Q such that for every (c, c') ∈ Δ and every finite D ⊆ 𝒞 with S ∪ c ⊆ D, some switch of c over D has a final set c⁺ with (c, c⁺) ∈ Δ. For (c, c') ∈ Δ and K ⊆ M(Q), (c|c')_K is the set obtained from c by replacing c_j by c'_j for j ∈ K, and

  cog(c, c') = Σ_{K ⊆ M(Q)} (−1)^{|K|} (c|c')_K.

Cog_S(Q) is the span of all cogs of all duo orbits of Q. For m = 0 we put Δ = {(∅, ∅)}, cog(∅, ∅) = ∅ and Cog_S(Q) = Lin_F Q.

**Lemma 3.4 (cogs).**
1. Let Δ be the G_S-orbit of a pair (c, c'). If for every finite D ⊇ S ∪ c some switch of c over D has a final set c⁺ with (c, c⁺) ∈ Δ, then Δ is a duo orbit.
2. If (c, c') lies in a duo orbit, then the 2^{|M(Q)|} sets (c|c')_K lie in Q and are pairwise distinct; the coefficient of c in cog(c, c') is 1.
3. g(cog(c, c')) = cog(g(c), g(c')) for g ∈ G_S.
4. cog(c, c') ∈ BLin_S(Q). So Cog_S(Q) is a G_S-invariant subspace of BLin_S(Q).

*Proof. As `lem:duo-orbit-one-pair` and `lem:cogs`, with Lemma 3.2 in place of `lem:switch`.* (1) Move switches with Lemma 3.2 (5). (2) Take a switch of c over S ∪ c with (c, c⁺) ∈ Δ, and σ ∈ G_S with σ(c, c⁺) = (c, c'). Then σ fixes c and maps (c|c⁺)_K to (c|c')_K; apply Lemma 3.2 (3), (4). (3) Clear. (4) For j ∈ M(Q), the subsets of M(Q) fall into pairs K, K ∪ {j} with j ∉ K; the two mixed sets differ only at position j, so they have the same image under p_j, and their coefficients are opposite. ∎

**Lemma 3.5 (cogs are extractable).** Let I be an imaginary orbit with at least two elements, Q_I and ĉ as in Lemma 2.6, and (c, c') in a duo orbit of Q_I (S = ∅). Let e = ĉ^(-1)(c). Then ĉ^(-1)_*(cog(c, c')) is intrinsically extractable at e ([11], Definition 2.5). Hence ĉ^(-1)_*(Cog_∅(Q_I)) ⊆ Cog^ex_F(I).

*Proof. We take a switch over a set that contains the codes of all imaginaries to be killed; for each of them, the move of a maximal coordinate outside its code cancels the terms in pairs.* Let Y be a finite set of imaginaries. Let D = c ∪ ⋃_{y ∈ Y} co(y); it is finite (Lemma 2.3 (1)). Take a switch (π_1, …, π_r) of c over D with final set c⁺ and (c, c⁺) in the duo orbit of (c, c'). Put P = (1 − π_r) ∘ ⋯ ∘ (1 − π_1) = Σ_K (−1)^{|K|} π_(K). By Lemma 3.2 (3), P(c) = cog(c, c⁺), and P(e) = ĉ^(-1)_*(P(c)), since P commutes with ĉ.

Let y ∈ Y not define e. Some maximal element c_{j_l} of c is not in co(y). Otherwise, since co(y) is closed under ≤ downwards and every element of c lies below a maximal one, c ⊆ co(y); then G_y ⊆ G_{co(e)} = G_e (Lemma 2.3 (4)), and y defines e. Let K ⊆ M(Q_I) with j_l ∉ K. Write K = K_< ∪ K_>, where K_< contains the j_k with k < l and K_> those with k > l. Put y' = π_(K_<)(y). Then co(y') = π_(K_<)(co(y)) ⊆ Z_{l−1}. An element x' = π_(K_<)(x) of co(y') (x ∈ co(y)) is not ≥ c_{j_l}: otherwise x ≥ π_(K_<)^(-1)(c_{j_l}) = c_{j_l} (Lemma 3.2 (2)), and c_{j_l} ∈ co(y). So π_l fixes co(y') pointwise by (sw1), hence fixes y' (Lemma 2.3 (4)). Thus π_(K ∪ {j_l})(y) = π_(K_>)(π_l(y')) = π_(K_>)(y') = π_(K)(y). The terms of P(y) cancel in pairs, and P(y) = 0.

Finally some g ∈ G maps (c, c⁺) to (c, c'), and g(P(e)) = ĉ^(-1)_*(cog(c, c')) by Lemma 3.4 (3). ∎

---

## 4. Twin rules with closures

Let 𝒞 be a unary coding set and S ⊆ 𝒞 finite. For y ∈ 𝒞 \ co(S), put F_S(y) = co(y) \ co(S); it contains y.

**Definition 4.1 (twin rule with closures).** Let z ∈ 𝒞 \ co(S). A *twin rule for z over S* is a map τ that sends every finite D ⊆ 𝒞 with S ∪ {z} ⊆ D to a set τ(D) ⊆ G(z) \ D such that, for all such D and D':
- (t1) τ(D) is an orbit of G_D;
- (t2) for every z' ∈ τ(D) there is π ∈ G with π(z) = z' and π(x) = x for every x ∈ D with x ≱ z;
- (t3) if D ⊆ D', then τ(D') ⊆ τ(D);
- (t4) τ(σ(D)) = σ(τ(D)) for every σ ∈ G_{S ∪ {z}}.

This is `defn:twin-rule` with "π fixes D \ {z}" replaced by "π fixes the elements of D that are not above z". For 𝒞 = A with no algebraicity the two coincide.

**Lemma 4.2 (twin rules exist).** For every z ∈ 𝒞 \ co(S) there is a twin rule for z over S.

*Proof. The proof of `lem:twin-rule-exists`, with Lemma 2.3 (5) in place of no algebraicity.* Let Γ = G_{S ∪ {z}}; it is open, hence extremely amenable. Let 𝒟 be the set of the finite D ⊆ 𝒞 with S ∪ {z} ⊆ D; it is countable. For D ∈ 𝒟, let Ω_D be the set of the G_D-orbits contained in G(z) \ D; it is finite (as in Lemma 2.3 (1), by `lem:finitely-many-orbits`) and not empty (G(z) is infinite by Lemma 2.3 (5) with Z = ∅). Let Y = ∏_{D ∈ 𝒟} Ω_D, a compact Hausdorff space, and Y_0 the set of the τ ∈ Y with (t2) and (t3). Each condition involves at most two coordinates, so Y_0 is closed.

*Y_0 is not empty.* Let D_1, …, D_r ∈ 𝒟 and D* = D_1 ∪ ⋯ ∪ D_r. Let Z* be the set of the x ∈ D* with x ≱ z. By Lemma 2.3 (5) (with Z = Z*), the G_{Z*}-orbit of z is infinite; choose π* ∈ G_{Z*} with z* = π*(z) ∉ D*. Let τ(D_k) be the G_{D_k}-orbit of z*; it lies in G(z) \ D_k. (t2) for D_k: if z' = ρ(z*) with ρ ∈ G_{D_k}, then ρπ* maps z to z' and fixes every x ∈ D_k with x ≱ z, since such x lie in Z* and in D_k. (t3) for D_k ⊆ D_l: G_{D_l} ⊆ G_{D_k}. By compactness, Y_0 ≠ ∅.

*The action.* For σ ∈ Γ put (σ·τ)(D) = σ(τ(σ^(-1)(D))). Since σ fixes S ∪ {z} and preserves ≤, σ·τ ∈ Y_0 for τ ∈ Y_0 (for (t2): if π maps z to z'' and fixes the x ∈ σ^(-1)(D) with x ≱ z, then σπσ^(-1) maps z to σ(z'') and fixes the x ∈ D with x ≱ z). The action is continuous by the argument of Step 3 of the proof of `lem:twin-rule-exists`: if σ' ∈ σG_{σ^(-1)(D)}, then (σ'·τ')(D) = σ(τ'(σ^(-1)(D))) for every τ', and σG_{σ^(-1)(D)} is open. A fixed point τ satisfies (t4). ∎

**Definition 4.3 (slices).** Let Q be an S-orbit of closed sets of length m ≥ 1, i a position, and y ∈ 𝒞 with y = c_i for some c ∈ Q. Put

  Θ = Θ_{i,y} = {c \ F_S(y) : c ∈ Q, c_i = y},  I_y(t) = t ∪ F_S(y) for t ∈ Θ.

For v ∈ Lin_F Q, the *slice* of v at (i, y) is w ∈ Lin_F Θ with w(t) = v(I_y(t)). For y' ∈ 𝒞 we also write I_{y'}(t) = t ∪ (F_S(y) \ {y}) ∪ {y'}. We extend I_y and I_{y'} linearly to formal linear combinations of finite subsets of 𝒞; in the cases used below their values lie in Lin_F Q.

**Lemma 4.4 (slices).** In Definition 4.3:
1. Θ is an (S ∪ {y})-orbit of closed sets of length m − |F_S(y)| < m, and I_y is a bijection from Θ onto the set of the c ∈ Q with c_i = y.
2. For t ∈ Θ, the maximal elements of t are the maximal elements of I_y(t) other than y. So, if i ∈ M(Q), the maximal positions of Θ correspond to M(Q) \ {i}; otherwise they correspond to M(Q).
3. If v ∈ BLin_S(Q), then its slice w lies in BLin_{S ∪ {y}}(Θ).

*Proof. We compare closures over S and over S ∪ {y}, and positions as in `lem:slice`.* (1) Let c ∈ Q with c_i = y. Since c is closed over S, F_S(y) ⊆ c. By Lemma 2.3 (2), co(S ∪ {y}) = co(S) ∪ co(y), so t := c \ F_S(y) = c \ co(S ∪ {y}). The set t is closed over S ∪ {y}: it misses co(S ∪ {y}), and co(S ∪ {y} ∪ t) = co(S ∪ c) = co(S) ∪ c = co(S ∪ {y}) ∪ t. An element g ∈ G_S that maps c to c' ∈ Q with c'_i = y fixes y, so the sets t form one G_{S ∪ {y}}-orbit; conversely G_{S ∪ {y}} maps c to sets of Q with y at position i. I_y(t) = c, so I_y is a bijection. The length drops by |F_S(y)| ≥ 1.
(2) Let c = I_y(t) and x ∈ t. If x < z ∈ c with z ∈ F_S(y), then x < y, so x ∈ co(y) \ co(S) = F_S(y), which is false. So x is maximal in t if and only if it is maximal in c. A maximal element of c in F_S(y) is ≤ y, hence equals y.
(3) Let k be a maximal position of Θ, and let k' ∈ M(Q) \ {i} be the corresponding position of Q (so c_{k'} is the k-th element of t, for c = I_y(t)). Let t_0 ∈ Θ and c = I_y(t_0). Two sets a, c ∈ Q with p_{k'}(a) = p_{k'}(c) agree at every position other than k'; in particular a_i = y. Neither a_{k'} nor c_{k'} lies in F_S(y) (both are maximal and differ from y), so a \ F_S(y) and t_0 agree outside the position k. Hence I_y is a bijection from the p_k-fibre of t_0 in Θ onto the p_{k'}-fibre of c in Q, and (p_k)_*(w)(p_k(t_0)) = (p_{k'})_*(v)(p_{k'}(c)) = 0. ∎

**Lemma 4.5 (transfer at a position that is not maximal).** In Definition 4.3, suppose that i ∉ M(Q). Let (a, a') lie in a duo orbit Δ of Θ (over S ∪ {y}). Then (I_y(a), I_y(a')) lies in a duo orbit of Q, and I_y(cog(a, a')) = cog(I_y(a), I_y(a')). Hence I_y maps Cog_{S ∪ {y}}(Θ) into Cog_S(Q).

*Proof. A switch of a over S ∪ {y} is a switch of I_y(a) over S.* By Lemma 4.4 (2), M(Θ) and M(Q) correspond, and the maximal elements of a are those of I_y(a). Let D ⊇ S ∪ I_y(a) be finite. Then D ⊇ S ∪ {y} ∪ a; take a switch of a over D (over S ∪ {y}) with final set a⁺ and (a, a⁺) ∈ Δ. Conditions (sw1) and (sw2) for I_y(a) over D are the same statements, since the sets Z_l depend only on D and the moves. The moves lie in G_{S ∪ {y}}, so they fix F_S(y) ⊆ co(S ∪ {y}), and the final set is I_y(a⁺). Some g ∈ G_{S ∪ {y}} maps (a, a⁺) to (a, a'); it fixes F_S(y), so it maps (I_y(a), I_y(a⁺)) to (I_y(a), I_y(a')). Lemma 3.4 (1) gives the duo orbit. For the formula: the mixed sets of the switch satisfy π_(K)(I_y(a)) = I_y(π_(K)(a)) = I_y((a|a⁺)_K); applying g gives (I_y(a)|I_y(a'))_K = I_y((a|a')_K) for every K. ∎

**Lemma 4.6 (twin-rule cogs at a maximal position).** In Definition 4.3, suppose that i ∈ M(Q). Let τ be a twin rule for y over S, let (a, a') lie in a duo orbit Δ of Θ, let D_0 ⊆ 𝒞 be finite with S ∪ F_S(y) ∪ a ∪ a' ⊆ D_0, and let y' ∈ τ(D_0). Then (I_y(a), I_{y'}(a')) lies in a duo orbit of Q, and

  cog(I_y(a), I_{y'}(a')) = I_y(cog(a, a')) − I_{y'}(cog(a, a')).

*Proof. As `lem:twin-rule-cogs`, but the move of y comes last, so that it can fix everything that the other moves produced.* Put â = I_y(a), b̂ = I_{y'}(a'), and let Δ̂ be the G_S-orbit of (â, b̂). By Lemma 4.4 (2), M(Q) consists of i and the positions that correspond to M(Θ). No element of a, a' or F_S(y) \ {y} is ≥ y: these elements lie in sets c ∈ Q with c_i = y and differ from y, and y is maximal in every such c.

(a) *b̂ ∈ Q.* By (t2), some π ∈ G maps y to y' and fixes every x ∈ D_0 with x ≱ y; so π ∈ G_S, π fixes a' and F_S(y) \ {y}, and π(I_y(a')) = b̂. Also I_y(a') ∈ Q.

(b) *A switch of â.* Let D ⊇ S ∪ â be finite. Then D ⊇ S ∪ {y} ∪ a. Take a switch (π''_1, …, π''_r) of a over D (over S ∪ {y}) with final set a'' and (a, a'') ∈ Δ, and let Z''_r be its last set Z_r. Choose y'' ∈ τ(Z''_r), and by (t2) a ρ ∈ G with ρ(y) = y'' that fixes every x ∈ Z''_r with x ≱ y. Then (π''_1, …, π''_r, ρ) is a switch of â over D (over S), with the position i last: for the first r moves, the sets Z_l and conditions (sw1), (sw2) are those of the switch of a; for ρ, (sw1) holds by the choice of ρ, and (sw2) holds since τ(Z''_r) misses Z''_r. Its final set is ρ(I_y(a'')) = I_{y''}(a''), since ρ fixes a'' and F_S(y) \ {y} (they lie in Z''_r and are not ≥ y).

(c) *The pair lies in Δ̂.* Some g ∈ G_{S ∪ {y}} maps (a, a'') to (a, a'). Let D_3 = S ∪ {y} ∪ a ∪ a'. Then D_3 ⊆ g(Z''_r) and D_3 ⊆ D_0. By (t4) and (t3), g(y'') ∈ τ(g(Z''_r)) ⊆ τ(D_3), and y' ∈ τ(D_0) ⊆ τ(D_3). By (t1), some κ ∈ G_{D_3} maps g(y'') to y'. Then κg ∈ G_S fixes y, a and F_S(y) ⊆ co(S ∪ {y}), so it fixes â; it maps a'' to a' and y'' to y', so it maps I_{y''}(a'') to b̂.

By (a), (b), (c) and Lemma 3.4 (1), Δ̂ is a duo orbit. *The formula.* For K ⊆ M(Q), let K' be the corresponding set of positions of Θ. In the switch of (b), π_(K)(â) = I_y(π''_(K')(a)) = I_y((a|a'')_{K'}) if i ∉ K, and π_(K)(â) = ρ(I_y((a|a'')_{K'})) = I_{y''}((a|a'')_{K'}) if i ∈ K (ρ fixes the elements of (a|a'')_{K'}, which lie in Z''_r and are not ≥ y). The element κg ∈ G_S maps (â, I_{y''}(a'')) to (â, b̂), fixes F_S(y) \ {y}, maps y'' to y', and maps (a|a'')_{K'} to (a|a')_{K'}. Applying κg gives (â|b̂)_K = I_y((a|a')_{K'}) if i ∉ K, and (â|b̂)_K = I_{y'}((a|a')_{K'}) with |K| = |K'| + 1 if i ∈ K. This gives the formula. ∎

For m = |F_S(y)|, Θ = {∅} and the lemma says that (I_y(∅), I_{y'}(∅)) = (F_S(y), (F_S(y) \ {y}) ∪ {y'}) is a duo pair with cog F_S(y) − ((F_S(y) \ {y}) ∪ {y'}); this is `lem:twin-rule-pairs`.

**Lemma 4.7 (moving one atom).** Let Q be an S-orbit of closed sets of length m ≥ 1, v ∈ BLin_S(Q), T the set of atoms of v, and y ∈ T. Suppose that BLin_{S ∪ {y}}(Θ) = Cog_{S ∪ {y}}(Θ) for every (S ∪ {y})-orbit Θ of closed sets of length less than m. Then there is h ∈ G_S with h(y) ≠ y and h(v) − v ∈ Cog_S(Q).

*Proof. We move y by a twin rule; the slices at maximal positions give twin-rule cogs, and the slices at the other positions are cogs already.* Let J be the set of the positions of y in v. For i ∈ J let Θ_i, I^i_y and w_i be as in Definition 4.3. By Lemma 4.4 and the hypothesis, w_i = Σ_r α_{i,r} cog(a^{i,r}, a'^{i,r}) with pairs in duo orbits of Θ_i. Let D_0 be the union of S, T and the entries of all a^{i,r}, a'^{i,r}. Note F_S(y) ⊆ T, since every c ∈ Q that contains y contains F_S(y). Let τ be a twin rule for y over S (Lemma 4.2), y' ∈ τ(D_0), and h as in (t2): h(y) = y', and h fixes every x ∈ D_0 with x ≱ y. So h ∈ G_S and h(y) ≠ y.

A set c in the support of v with y ∉ c has no element ≥ y (c ∪ co(S) is closed under ≤ downwards), so h(c) = c. A set c with y ∈ c contains y at exactly one position i ∈ J, and c = I^i_y(t) with t in the support of w_i. Hence

  h(v) − v = Σ_{i ∈ J} (h(I^i_y(w_i)) − I^i_y(w_i)).

If i ∈ M(Q), the elements of t and of F_S(y) \ {y} lie in D_0 and are not ≥ y, so h(I^i_y(t)) = I^i_{y'}(t); by Lemma 4.6, I^i_y(w_i) − I^i_{y'}(w_i) = Σ_r α_{i,r} cog(I^i_y(a^{i,r}), I^i_{y'}(a'^{i,r})) ∈ Cog_S(Q). If i ∉ M(Q), then I^i_y(w_i) ∈ Cog_S(Q) by Lemma 4.5, and so is its image under h ∈ G_S (Lemma 3.4). So h(v) − v ∈ Cog_S(Q). ∎

Unlike `lem:generic-slice-replacement`, h need not fix the other atoms: the atoms above y move with y.

---

## 5. The main theorem

**Lemma 5.1 (fixed point).** Let S ⊆ 𝒞 be finite, Q a G_S-orbit of finite tuples of imaginaries, U ⊆ Lin_F Q a G_S-invariant subspace, and v ∈ Lin_F Q with Σ_c v(c) = 0 and π(v) − v ∈ U for every π ∈ G_S. Then v ∈ U.

*Proof.* G_S is open, hence extremely amenable. The proof of `lem:fixed-classes` applies with Γ = G_S. The only point to check is the continuity in Step 3: for u ∈ Lin_F Q and π ∈ Γ, let E be the finite set of the entries of the tuples in the support of π^(-1)(u); for π' ∈ πG_E ∩ Γ, which is open in Γ, π'^(-1)(u) = π^(-1)(u). Step 4 uses that Γ is transitive on Q. ([11b], Lemma 5.0, checked, and [12b], Lemma 2.2, make the same observation.) ∎

**Theorem 5.2 (the main step for closed sets).** Let the age of A be a Ramsey class, and let 𝒞 be a unary coding set for A. Then BLin_S(Q) = Cog_S(Q) for every finite S ⊆ 𝒞, every S-orbit Q of closed sets and every field F.

*Proof. Induction on the length m, as in `thm:ramsey-main`: every atom has a mover in K (Lemma 4.7); Lemma 2.7 gives K = G_S; Lemma 5.1 concludes.* For m = 0 both sides are Lin_F Q. Let m ≥ 1 and assume the claim for all finite subsets of 𝒞 and all lengths less than m. By Lemma 3.4, Cog_S(Q) ⊆ BLin_S(Q). Let v ∈ BLin_S(Q), T its set of atoms, and K = {π ∈ G_S : π(v) − v ∈ Cog_S(Q)}.

*Step 1.* K is a group, since Cog_S(Q) is G_S-invariant (as Step 1 of `thm:ramsey-main`). It contains G_{S ∪ T}, which fixes every set in the support of v.

*Step 2.* For every y ∈ T, Lemma 4.7 and the induction hypothesis (for S ∪ {y}) give h ∈ K with h(y) ≠ y.

*Step 3.* co(S ∪ T) = co(S) ∪ ⋃_{t ∈ T} co(t) (Lemma 2.3 (2)), and co(t) ⊆ co(S) ∪ c ⊆ co(S) ∪ T for t ∈ c in the support of v. So co(S ∪ T) \ co(S) = T. By Step 2 and Lemma 2.7, K = G_S.

*Step 4.* The coefficients of v sum to 0 (Definition 2.4), and π(v) − v ∈ Cog_S(Q) for every π ∈ G_S. Lemma 5.1 with U = Cog_S(Q) gives v ∈ Cog_S(Q). ∎

**Theorem 5.3 (unary coding sets solve the imaginary main step).** Let A be as in [11], Setting 2.1, with a Ramsey age, and suppose that A has a unary coding set. Then:
1. BLin^eq_F(I) = Cog^ex_F(I) for every imaginary orbit I with at least two elements (of any level) and every field F;
2. W = W^eq for every d ≥ 0 and every equivariant subspace W ⊆ Lin_F binom(A, d);
3. in particular, the conclusion of Problem 5.2 holds for A (also if A has algebraicity).

*Proof. Chain the inclusions of Lemmas 2.6, 3.5 and Theorem 5.2, and apply the reconstruction theorem of [11c].* (1) By Lemma 2.6, Theorem 5.2 (S = ∅) and Lemma 3.5,

  ĉ_*(BLin^eq_F(I)) ⊆ BLin_∅(Q_I) = Cog_∅(Q_I) ⊆ ĉ_*(Cog^ex_F(I)).

So BLin^eq_F(I) ⊆ Cog^ex_F(I). The other inclusion is [11c], Lemma 3.2 (2) (checked). (2) A Ramsey age gives (D1) ([11], row 12). The relevant imaginary orbits for d are imaginary orbits, so (1) gives the hypothesis of [11c], Corollary 3.6 (checked, [11], Theorem 3.2 (1)), which gives W = W^eq. (3) The sorts are imaginary orbits; apply (1). ∎

**Remark 5.4 (where the hypotheses enter).**
- *Ramsey property.* Through (AD) in Lemma 2.3 (5) (moves of a coordinate exist), through extreme amenability of G_{S ∪ {z}} in Lemma 4.2 (twin rules), through extreme amenability of G_S in Lemma 5.1, and through (D1) in [11c], Corollary 3.6.
- *(UC1).* In Lemma 2.3 (4) (codes), hence in Lemma 2.6 (orbits of closed sets) and Lemma 3.5 (extraction), and in Lemma 2.7 (K = G_S).
- *(UC2).* In Lemma 2.3 (2), (5): the closure of a set is the union of the closures of its elements, so the atoms T contain co(S ∪ T) \ co(S) (Step 3), and every element of the closure is moved by the slice method.
- *(UC3).* Antisymmetry of ≤ (maximal elements, Lemma 3.2 (2)).
- *Sequential switches.* Needed only in Lemma 3.5. A move π_l must fix the images of the codes under the earlier moves; with the switches of `defn:switch` the images of elements above an earlier coordinate are not controlled.

---

## 6. Examples: least supports and blow-ups

**Proposition 6.1 (least supports).** Let A be as in Setting 2.1, with no algebraicity and least supports. Then 𝒞 = A is a unary coding set. For S ⊆ A, the S-orbits of closed sets are the S-orbits of `conv:parameters` and BLin_S(Q) = BLin_F(Q). So, with a Ramsey age, Theorem 5.2 is `thm:ramsey-main` with the cogs of Definition 3.3 in place of those of `defn:duo-orbit`.

*Proof. The coding is Steps 1 and 2 of the proof of `lem:support` with the least support of the class.* (UC2) and (UC3): a finite set of points defines a point only if it contains it (no algebraicity). (UC1): let H be open, H ⊇ G_D with D ⊆ A finite. By Steps 1 and 2 of the proof of `lem:support`, there is an invariant equivalence relation on the orbit of an enumeration of D with a class C such that π ∈ H if and only if π(C) = C. Let Y be the least support of C. Then G_Y ⊆ H, since Y supports C. If π ∈ H, then π(Y) supports π(C) = C (`rmk:supports` (3)), so Y ⊆ π(Y), hence π(Y) = Y; π preserves <, so it fixes Y pointwise. So H = G_Y. The other claims are Example 2.5 (a). ∎

Conversely, if A has no algebraicity and 𝒞 = A satisfies (UC1), then A has least supports: for a class C with stabiliser H = G_Y, a finite set T supports C if and only if G_T ⊆ G_Y, that is, if and only if Y ⊆ T (no algebraicity); so Y is the least support. So, for 𝒞 = A, "unary coding set" is exactly "least supports". Theorem 5.2 uses its own switches (Definition 3.1), and I do not claim that its cogs are those of `defn:duo-orbit`; so Theorem 5.2 contains `thm:ramsey-main` only up to the choice of cogs. But Theorem 5.3 (2) with [11a], Proposition 1.8 (3) (W^eq = Ŵ under no algebraicity and least supports, checked) gives W = Ŵ, which is `cor:ramsey-main`, by a proof that follows the same three steps.

**Proposition 6.2 (blow-ups).** Let B be as in Setting 2.1 with a Ramsey age, and let 𝒞_B be a unary coding set for B. Let d ≥ 1, A = B_d[Q] ([11a], Definition 5.1), G = Aut(A), and ρ : G → Aut(B), N = ker ρ as in [11a], Proposition 5.2 (2) (checked). Let 𝒞 = 𝒞_B ∪ A, where G acts on 𝒞_B through ρ. Then 𝒞 is a unary coding set for A.

*Proof. G is the wreath product of Aut(Q, <) over the fibres with Aut(B); the coding argument of [12b], Proposition 3.5, for (Q², E, <_lex) works for every base with a unary coding set.* By [11a], Proposition 5.2 (2), every π ∈ G has the form π(x, r) = (ρ(π)(x), φ_x(r)) with φ_x ∈ Aut(Q, <); N is the product of the groups Aut(Q, <) over all fibres x ∈ X = binom(B, d); σ(h)(x, r) = (h(x), r) defines σ : Aut(B) → G with ρσ = id. For x ∈ X and α ∈ Aut(Q, <), let n^(x,α) ∈ N act by α on the fibre of x and trivially elsewhere. A direct computation gives

  π n^(x,α) π^(-1) = n^(ρ(π)(x), φ_x α φ_x^(-1)).   (6.1)

Stabilisers of elements of 𝒞_B are preimages under ρ (ρ is continuous and onto), so 𝒞 is a G-invariant set of imaginaries with finitely many orbits. We use *Fact F*: every subgroup of Aut(Q, <) that contains Aut(Q/E), E finite, is Aut(Q/E') for some E' ⊆ E; and Aut(Q/E) has exactly the fixed points E. (By Proposition 6.1 for Ord, which has least supports (`eg:least-supports` (1), [BKL14] Cor. 9.5), the subgroup is Aut(Q/E') for a finite E'; E defines E', so E' ⊆ E by no algebraicity.)

*(UC1).* Let H ⊆ G be open, H ⊇ G_D with D ⊆ A finite. Let C ⊆ X be the set of the fibres of the points of D, and D_x = {r : (x, r) ∈ D}.
1. *The top.* Let E be the set of the entries of the d-sets in C. Then σ(Aut(B)_E) ⊆ G_D ⊆ H, so H_0 = ρ(H) contains ρσ(Aut(B)_E) = Aut(B)_E; so H_0 is open, and H_0 = Aut(B)_{Y_B} for a finite Y_B ⊆ 𝒞_B by (UC1) for B.
2. *The base.* For x ∈ C let H_x = {α : n^(x,α) ∈ H} and p_x(H ∩ N) = {m_x : m ∈ H ∩ N}. Both contain Aut(Q/D_x), H_x ⊆ p_x(H ∩ N), and H_x is normal in p_x(H ∩ N) by (6.1). By Fact F, H_x = Aut(Q/D'_x) and p_x(H ∩ N) = Aut(Q/D''_x), and D''_x ⊆ D'_x by comparing fixed points. Every β ∈ Aut(Q/D''_x) satisfies Aut(Q/β(D'_x)) = Aut(Q/D'_x), so β(D'_x) = D'_x and β fixes D'_x pointwise; since Aut(Q/D''_x) fixes only D''_x, D'_x = D''_x. Since an element of N that is trivial on the fibres in C fixes D, we get H ∩ N = {n ∈ N : n_x ∈ H_x for every x ∈ C}.
3. *Fibres moved by the top.* Let x ∈ C not be fixed by H_0. By (AD) for B, its H_0-orbit is infinite, so some h ∈ H has ρ(h)(x) = x' ∉ C. For every γ, n^(x',γ) fixes D, so it lies in H, and by (6.1) so does h^(-1) n^(x',γ) h = n^(x, ψγψ^(-1)) for a fixed ψ ∈ Aut(Q, <). So H_x = Aut(Q, <), D'_x = ∅.
4. *Conclusion.* Let Y = Y_B ∪ {(x, t) : x ∈ C fixed by H_0, t ∈ D'_x}. Let h ∈ H. Then ρ(h) fixes Y_B. For x ∈ C fixed by H_0, h maps the fibre of x to itself, and (6.1) gives φ_x H_x φ_x^(-1) ⊆ H_x, so D'_x ⊆ φ_x(D'_x), so φ_x fixes D'_x pointwise. So H ⊆ G_Y. Conversely let g ∈ G_Y. Then ρ(g) ∈ Aut(B)_{Y_B} = H_0; choose h ∈ H with ρ(h) = ρ(g), and put m = h^(-1)g ∈ N ∩ G_Y. For x ∈ C fixed by H_0, m_x fixes D'_x, so m_x ∈ H_x; for the other x ∈ C, H_x = Aut(Q, <). By 2, m ∈ H, and g = hm ∈ H. So H = G_Y with Y ⊆ 𝒞 finite.

*(UC2).* Let Z ⊆ 𝒞 be finite and suppose Z defines x ∈ 𝒞. If x = (b, r) ∈ A and x ∉ Z, choose γ ∈ Aut(Q, <) that fixes the second coordinates of the points of Z in the fibre of b and moves r; then n^(b,γ) fixes Z (N acts trivially on 𝒞_B) and moves x, a contradiction. So x ∈ Z. If x ∈ 𝒞_B, let Z_B be the union of Z ∩ 𝒞_B and the sets co_B(b) for (b, t) ∈ Z (computed in B). By Lemma 2.3 (4) for B, Aut(B)_b = Aut(B)_{co_B(b)}. Then ρ(G_Z) = Aut(B)_{Z_B}: "⊆" is clear, and for h ∈ Aut(B)_{Z_B}, σ(h) fixes Z. Since G_x = ρ^(-1)(Aut(B)_x), Z_B defines x in B. By (UC2) for B, Aut(B) fixes x (so G does), or some z ∈ Z_B defines x; if z ∈ co_B(b) with (b, t) ∈ Z, then (b, t) defines b, hence z, hence x.

*(UC3).* An element of 𝒞_B does not define a point of A (N fixes the former and moves the latter); a point of A defines no other point (A has no algebraicity, [11a], Proposition 5.2 (1)); and for y, y' ∈ 𝒞_B, y defines y' in A if and only if in B, so (UC3) for B applies. ∎

**Corollary 6.3 (iterated blow-ups; (Q², E, <_lex) and N_k).** Let B be as in Setting 2.1 with a Ramsey age, no algebraicity and least supports. Let A_0 = B and A_{i+1} = (A_i)_{d_i}[Q] with d_i ≥ 1. Then every A_n has a Ramsey age and a unary coding set, so W = W^eq for every level d, every field and every equivariant W ⊆ Lin_F binom(A_n, d), and Problem 5.2 holds for A_n. In particular this holds for (Q², E, <_lex) and for N_k = (Q^{k+1}, <_lex, E_1, …, E_k) ([11b], Proposition 4.9) for every k ≥ 1.

*Proof.* Induction on n: Proposition 6.1 for A_0; [11a], Definition 5.1 and Proposition 5.2 (1), (3) (checked) for Setting 2.1, no algebraicity and the Ramsey property of A_{i+1}; Proposition 6.2 for the coding set; then Theorem 5.3. For the examples, all notions depend only on the permutation group of the structure on its universe. The automorphisms of N_k are the maps that preserve the partition into E_1-classes, induce an automorphism of N_k/E_1 (which, with the induced order and the relations induced by E_2, …, E_k, is N_{k−1}; for k = 1 it is (Q, <)), and preserve the order inside each E_1-class; conversely every such map is an automorphism, because the relations between points of different E_1-classes depend only on the classes (the classes are convex and E_1 ⊆ E_i). By [11a], Proposition 5.2 (2), the automorphisms of (N_{k−1})_1[Q] are described in the same way, with the fibres as E_1-classes. So N_k and (N_{k−1})_1[Q] have the same automorphism group, with N_0 = Ord and N_1 = (Q², E, <_lex) ([11d], Section 3.1, and [11a-c], Sections 4 and 5.1, confirm this identification for k = 2). Ord has least supports and no algebraicity, and its age is a Ramsey class (`eg:ramsey-class` (1)). ∎

**Remark 6.4 (what is new).** For (Q², E, <_lex), W = W^eq was known at d ≤ 2 ([11c], Proposition 7.1, checked); for N_2 at d = 1 ([11a], Example 4.8, checked). [11b] proved (MS^eq) on the real S-orbits of N_k (checked). Corollary 6.3 decides all levels; the cases (Q², E, <_lex) at d ≥ 3 and N_k at d ≥ 2 are new, and they settle the first two items of row 77 of [11]. For blow-ups B_d[Q] of structures with least supports, Problem 5.2 itself was known ([11], Remark 3.8, with Chapter 4); Corollary 6.3 adds all higher levels of these blow-ups and of their iterates. Section 9 adds finite tests.

---

## 7. Limits: non-unary closures

**Proposition 7.1 (the C-relation has no unary coding set).** Let A_C = (L; C, <) be the convexly ordered binary branching C-relation ([11b], Section 4.2), and let A be A_C or one of its blow-ups (A_C)_d[Q], d ≥ 1. Then A has no unary coding set.

*Proof. A unary coding set would make the class of the meet of two leaves definable from one of the leaves.* First let A = A_C and G = Aut(A_C). We use the facts of [11b], Section 4.2, checked in [11b-c], Section 3.4: (F3) the cones K_X(z) are infinite; (F6) G is transitive on increasing pairs and primitive on L; no algebraicity; and [11b], Lemma 4.6 for m = 2, S = ∅: the Ξ-class of an increasing pair (x, y) is L_n × R_n with L_n = K_{{y}}(x) and R_n = K_{{x}}(y) disjoint. Let x < y be leaves and e the Ξ-class of (x, y), an imaginary.
- (i) {x, y} defines e.
- (ii) e defines neither x nor y. Choose x' ∈ L_n \ {x} by (F3). Then (x', y) ∈ e. By (F6), some g ∈ G maps (x, y) to (x', y); it maps the class e of (x, y) to the class of (x', y), which is e. So g ∈ G_e and g(x) ≠ x. The same argument works for y.
- (iii) G moves e. Take leaves a < b < c. If (a, b) and (b, c) were in one class L × R, then b ∈ R and b ∈ L, but L ∩ R = ∅. So Ξ has at least two classes. G is transitive on increasing pairs (F6), hence on the classes of Ξ, so G moves e.

Suppose 𝒞 is a unary coding set. By (UC1), G_x = G_{Y_x}, G_y = G_{Y_y} and G_e = G_{Y_e} with finite Y_x ⊆ co(x), Y_y ⊆ co(y), Y_e ⊆ co(e). Since G_{Y_x ∪ Y_y} = G_{x, y} ⊆ G_e, every u ∈ Y_e is defined by Y_x ∪ Y_y. By (UC2), u is fixed by G or defined by some z ∈ Y_x ∪ Y_y. If z ∈ Y_x, then G_x ⊆ G_z ⊆ G_u. Since G is primitive on L, G_x is a maximal subgroup, so G_u = G_x or G_u = G. If G_u = G_x, then G_e ⊆ G_u = G_x (u ∈ co(e)), so e defines x, against (ii). So G fixes u. The case z ∈ Y_y is the same. Hence G fixes Y_e, and G_e = G, against (iii).

For A = (A_C)_d[Q], let G' = Aut(A) and ρ : G' → G as in [11a], Proposition 5.2 (2). The leaves and e are imaginaries of A (G' acts through ρ), and their stabilisers in G' are the preimages of those in G. So (i), (ii), (iii) and the maximality of G'_x hold in G', and the same argument applies. ∎

**Remark 7.2 (where the method stops without unary closure).** Let A_C be as above and 𝒞 = L ∪ (the nodes), with the node of (x, y) identified with e. Whether 𝒞 satisfies (UC1) is not needed here; (UC3) holds, and (UC2) fails: two leaves u ∈ L_n, w ∈ R_n define the node n, and neither does. Take v = z_1 − z_3 on the orbit of leaves ([11b], Proposition 5.2), S = ∅ and T = {z_1, z_3}. Then co(T) contains the node n of (z_1, z_3), which is not below any single atom. Lemma 2.7 would give K = G if K moved n. But a mover that a twin rule gives for z_1 fixes z_3 and maps z_1 into its minimal block over {z_3} ([11b], Section 3.0, checked), which is K_{{z_3}}(z_1) = L_n ([11b], Lemma 4.5); so it maps the class L_n × R_n of (z_1, z_3) to the class of (h(z_1), z_3), which is the same class. So it fixes n; the same holds for z_3 ([11b], Proposition 5.2 (2), checked). And there is no slice of v "at n", since no atom has n in its closure. So Step 2 of Theorem 5.2 has no analogue for n. In this example v is a cog anyway; but [11b], Proposition 5.2, shows that every subgroup of the stabiliser of n has an orbit on which the sum of v is not 0, so the movers of the atoms alone cannot finish the proof. With a unary closure this cannot happen: co(S ∪ T) \ co(S) = T (Step 3 of Theorem 5.2).

**Remark 7.3 (answer to item (2) of the task).** The closure version of `lem:support` is Lemma 2.7; it holds whenever imaginaries are coded by finite subsets of 𝒞, with no hypothesis on the closure. The closure version of *least supports* is the existence of a unary coding set (Definition 2.2): with 𝒞 = A and no algebraicity it is exactly least supports (Proposition 6.1 and the remark after it). It does not hold for every Ramsey structure with acl = dcl: the C-relation is a counterexample (Proposition 7.1). Two weaker forms also fail there: (EI_pt) of [12b] (coding by point-imaginaries) fails ([12b], Proposition 3.4), and for C_2[Q] there is no coordinate set in the sense of [11c] ([12a], Proposition 2.1).

**Open problems.**
1. Problem 5.2 for structures without a unary coding set. The first open case is C_3[Q] (the C-relation at level 3); [12a] and [12b] treat C_2[Q] by hand.
2. A main step for closures generated by binary "meets" (trees with meets, as in the Ramsey classes with closures of [EHN] and Milliken's theorem): the movers must move a meet together with the atoms on one side of it, as the switches of [12a], Proposition 1.9, do.
3. Which Ramsey structures with least supports up to length d only have a unary coding set "up to level d"? A version of Theorem 5.2 with (UC1) only for the open subgroups that occur as K would cover row 82 of [11] in some cases. I did not pursue this.

---

## 8. Global check against the counterexamples

Each result was tested against the examples of [11], Section 4 ("does it prove too much?").
- *(Q, E, <) with 3 ≤ n < ω classes, d = 1* (W ≠ W^eq). Not Ramsey. With 𝒞 = points ∪ classes, (UC2) fails: the other n − 1 classes define the last class by elimination, and no single one of them defines it. (AD) fails as well (the classes form a finite orbit that G does not fix), so Lemma 2.3 (5) and the twin rules of Lemma 4.2 fail for a class. Theorem 5.3 does not apply.
- *(Q, E, <) with n = ω, d = 2, char F = 2* (W ≠ W^eq). Not Ramsey. With 𝒞 = points ∪ classes, (UC2) and (UC3) hold (a finite set Z of points and classes defines a point only if it contains it, and a class only if it contains the class or one of its points: otherwise, by homogeneity over Z ∩ A and one point of each class in Z, a point of the class can be sent into a new class), but (UC1) fails: the setwise stabiliser of an unordered pair {C, D} of classes is open, and it is not G_Y for a finite Y ⊆ 𝒞 (Y would consist of elements defined by {C, D}, which are only fixed elements, since an automorphism can exchange C and D). (AD) also fails there. So nothing here contradicts [11c], Proposition 8.6.
- *A_1* (`rmk:conj-false`; the real main step fails at pairs). A_1 has no algebraicity and least supports, so 𝒞 = A is a unary coding set (Proposition 6.1), and A_1 has twin rules ([11b-c], Section 4.2). Its age is not a Ramsey class. In the proof of Theorem 5.2 the only remaining use of the Ramsey property is Lemma 5.1, and that lemma fails for A_1 (`eg:fixed-classes-fails`). This is consistent.
- *The C-relation, v = z_1 − z_3* ([11], Section 4.5). There is no unary coding set (Proposition 7.1), and Remark 7.2 shows where the proof would stop.
- *Known decided cases.* (Q², E, <_lex) at d ≤ 2 ([11c], Proposition 7.1), the C-relation at d = 2 ([12a], [12b]; not covered by Theorem 5.3), Ord_2[Q] at d = 1 ([11a], Example 5.5), blow-ups of structures with least supports ([11], Remark 3.8). Theorem 5.3 agrees with all of them where it applies, and it implies W ≠ Ŵ nowhere (it says nothing about Ŵ).

---

## 9. Computations

All commands run in `experiments/local-coefficients` with the existing program `examples/imaginaries_tests.rs` of [11d] (unchecked; see [11], Section 8, for what supports it). The method decides W ∩ V_S = W^eq ∩ V_S exactly for Ramsey structures (criterion of Evans, [11d], Section 1). Outputs are in the scratchpad directory `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/12c/`. These runs test Corollary 6.3; they are not part of its proof. N_3 = `nested3` (three nested convex relations) at d = 2 had not been tested before; [11d] tested CE at d = 3 over F_2 (R9, 1104 instances) and N_2 at d = 2 (R4).

| arguments | structure | d, field | generators; S | instances | W^eq < Ŵ | W = W^eq | W ≠ W^eq | seconds |
|---|---|---|---|---|---|---|---|---|
| `run nested3 2 2 3 4 101` | N_3 | 2, F_2 | all, ≤ 3 points; ≤ 4 | 5712 | 266 | 5712 | 0 | 46.6 |
| `run nested3 2 3 3 4 102` | N_3 | 2, F_3 | all, ≤ 3 points; ≤ 4 | 13 776 | 342 | 13 776 | 0 | 52.1 |
| `sample nested3 2 2 4 4 200 104` | N_3 | 2, F_2 | 200 random, 4 points; ≤ 4 | 16 800 | 2584 | 16 800 | 0 | 116.4 |
| `run ce 3 3 3 4 103` | (Q², E, <_lex) | 3, F_3 | all, ≤ 3 points; ≤ 4 | 48 | 0 | 48 | 0 | 408.7 |

COMPUTED. In total 36 288 instances on N_3 at d = 2, all with W ∩ V_S = W^eq ∩ V_S, in agreement with Corollary 6.3; the column "W^eq < Ŵ" counts instances where W ≠ Ŵ (the program proves W ≠ Ŵ in each of them), so these instances are not covered by the note. (`nested3` is `NestedConvex(3)` in the program, three nested convex relations.) The run of (Q², E, <_lex) at d = 3 over F_3 is small (most of its time is the computation of the sorts, as in [11d], R9); it agrees with Corollary 6.3. A larger run, `run ce 3 3 4 5 105`, did not finish within this session; it is not reported.

---

## 10. Self-check (referee pass on my own proofs)

I reread each proof with the following questions.
1. *Is every move that is claimed to exist really available?* Moves of a coordinate x that fix the elements not above x: Lemma 2.3 (5), which needs (UC2) and (AD); used in Lemma 2.6, Lemma 4.2 and through the twin rules. Moves in switches are not claimed to exist in general: duo orbits are only produced by Lemmas 4.5 and 4.6, from twin rules and induction, as in the note.
2. *Positions.* Closed sets are identified with ◁-increasing tuples. G_S preserves ◁, so positions are G_S-invariant, mixed sets are well defined (Lemma 3.2 (3)), and the fibres of p_j are the tuples that agree outside position j (Lemma 4.4 (3)).
3. *Parameters.* Over S ∪ {y}, the order ≤ on 𝒞 \ co(S ∪ {y}) is the restriction of ≤, by (UC2) (Lemma 2.3 (2)); so Lemmas 4.4 to 4.6 compare the same order.
4. *The atoms above y.* In Lemma 4.7, h moves y and may move atoms above y; these lie in tuples where y is not maximal, and Lemma 4.5 shows that those slices give cogs of Q before the move. The atoms that are not above y are fixed. Atoms below y lie in F_S(y) and are fixed.
5. *Step 3 of Theorem 5.2.* co(S ∪ T) \ co(S) = T uses (UC2) and the closedness of the sets in the support. This is the step that fails for non-unary closures (Remark 7.2).
6. *Extraction.* The cancellation in Lemma 3.5 needs that π_l fixes the images co(y') of the codes under the earlier moves; this is why Definition 3.1 asks (sw1) on Z_{l−1}, and why the move of y comes last in Lemma 4.6 (b).
7. *Blow-ups.* In Proposition 6.2, H_x is normal in p_x(H ∩ N) by (6.1) inside N; the step "fibres moved by the top" uses (AD) for B; the coding of a d-set by co_B(b) uses (UC1) for B.
8. *Global check* (Section 8): every known counterexample fails a hypothesis that the proof uses at an identified step.

I found no gap. The weakest points, which a referee should check first, are Lemma 4.4 (3) (positions in the fibres), Lemma 4.6 (b) (the order of the moves) and step 2 of the proof of (UC1) in Proposition 6.2.
