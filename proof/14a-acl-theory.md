# 14a. Algebraically closed tuples and local coefficients: theory

This report studies a question of the author of `experiment.tex` ("the note"): *for atoms with algebraicity, should we always work with algebraically closed tuples and take local coefficients that way?* The atoms are the points of the structure A.

**Sources.** Labels such as `defn:local-coefficients` are labels of the note. [11a] = `proof/11a-imaginaries-d1.md`: Definition 1.4 (the imaginary local closure W^eq), Lemmas 1.6 and 1.7, Proposition 1.8; checked in `proof/11a-imaginaries-d1-check.md`. [11c] = `proof/11c-imaginaries-reconstruction.md`. [12c] = `proof/12c-sorts-closures.md`: Definition 2.2 (unary coding set), Theorem 5.3, Propositions 6.1, 6.2, 7.1; checked in [12c-c] = `proof/12c-sorts-closures-check1.md`. [KPT] = A. S. Kechris, V. G. Pestov, S. Todorcevic, *Fraïssé limits, Ramsey theory, and topological dynamics of automorphism groups*, GAFA 2005; text in the scratchpad, `dl/kpt/kpt.txt`.

**Status words.** PROVED: a complete argument is in this file. CITED: the statement is at the given place of a source or of a checked report, and I read it there. COMPUTED: a program checked a finite statement (command and output in Section 9). FALSE: refuted, with the counterexample. OPEN: not known.

**Status of this file.** Work in progress (first run). Nobody has checked this file.

---

## 0. Claims

(The table is completed at the end of the run.)

---

## 1. Setting, closures and maps between orbits

**Setting 1.1.** A is a countable homogeneous relational structure with finitely many relations, and one relation is a linear order < (`conv:linear-order`). G = Aut(A). F is a field, and d ≥ 0. For a finite set X ⊆ A, G_X = Aut(A/X) (`conv:parameters`). We identify a finite set X ⊆ A with its increasing enumeration, a tuple in binom(A, |X|), and a tuple with the set of its entries (`conv:parameters` (6)). An *orbit of length m* is the orbit of a tuple in binom(A, m). Let G act on sets I and J. A *G-map* p : I → J is a map with p(g(x)) = g(p(x)) for all g ∈ G and x ∈ I. An element x *defines* y if G_x ⊆ G_y, and a set Y defines y if G_Y ⊆ G_y. We use the local closure Ŵ of the note (`conv:local-coefficients` (3)) and the imaginary local closure W^eq of [11a], Definition 1.4: for an imaginary orbit I ([11a], Definition 1.2), J_d(I) is the set of the pairs (O, p) of an orbit O of length d and a G-map p : O → I, and

  v|^eq_I(e) = ( Σ { v(a) : a ∈ O, p(a) = e } )_{(O, p) ∈ J_d(I)} ∈ F^{J_d(I)}.

**Definition 1.2 (closures).** Let X ⊆ A be finite.
1. dcl(X) is the set of the points a with g(a) = a for every g ∈ G_X. acl(X) is the set of the points a such that the set {g(a) : g ∈ G_X} is finite.
2. X is *closed* if dcl(X) = X. A tuple or an orbit is *closed* if the entries of its tuples form closed sets.
3. K = dcl(∅). It is the set of the points that G fixes.
4. A has *essential algebraicity* if dcl(X) ≠ X ∪ K for some finite X.

By `defn:no-algebraicity`, A has no algebraicity if and only if acl(X) = X for every finite X. Then K = ∅, and A has no essential algebraicity.

**Example 1.3.** The structures are those of Definition 1.6.
- (a) In `paired`, dcl({(q, 0)}) = {(q, 0), (q, 1)} and K = ∅. So `paired` has essential algebraicity, and {(q, 0)} is not closed.
- (b) In Ord^c, dcl(X) = X ∪ {c}. So Ord^c has algebraicity, but no essential algebraicity.
- (c) In the grid G2, dcl({x}) = {x} for every point x, and dcl({x, y}) = {r(x), r(y)} × {s(x), s(y)}, where r and s are the two coordinates. So {x, y} is closed if and only if x and y lie in one row or in one column.

**Lemma 1.4 (H1).** Let X, Y ⊆ A be finite, and let g ∈ G.
1. acl(X) = dcl(X).
2. dcl(X) is finite.
3. X ⊆ dcl(X); dcl(X) ⊆ dcl(Y) if X ⊆ Y; dcl(g(X)) = g(dcl(X)); G_{dcl(X)} = G_X; dcl(dcl(X)) = dcl(X).

So a finite set is algebraically closed if and only if it is closed, and the closed sets are the sets dcl(X).

*Proof. The order makes finite orbits trivial, and there are finitely many orbits over a finite set.* (1) Clearly dcl(X) ⊆ acl(X). Let a ∈ acl(X), and let Ω = {g(a) : g ∈ G_X}. Each g ∈ G_X maps the finite set Ω onto Ω and preserves <. An order-preserving bijection of a finite linearly ordered set is the identity. So g(a) = a, and a ∈ dcl(X). (2) By `lem:finitely-many-orbits` with k = 1, the group G_X has finitely many orbits on A. Each point of dcl(X) is an orbit of G_X by itself. (3) The first three claims follow from the definition, since G_Y ⊆ G_X for X ⊆ Y, and G_{g(X)} = g G_X g^(-1). The group G_X fixes every point of dcl(X), so G_X ⊆ G_{dcl(X)}. Also G_{dcl(X)} ⊆ G_X, since X ⊆ dcl(X). So G_{dcl(X)} = G_X, and then dcl(dcl(X)) = dcl(X). ∎

The structure A is ω-categorical, and acl and dcl of Definition 1.2 are the usual model-theoretic closures. We do not use this.

**Lemma 1.5 (G-maps between orbits).** Let O and Q be orbits of lengths d and m, and let a ∈ O.
1. If p : O → Q is a G-map, then p(a) ⊆ dcl(a). Conversely, for every b ∈ Q with b ⊆ dcl(a), there is exactly one G-map p : O → Q with p(a) = b.
2. The map g(a) ↦ dcl(g(a)) is a bijective G-map from O onto the closed orbit Q̄_O of dcl(a). There is ι_O ∈ Inj(d, |dcl(a)|) with a' = dcl(a') ∘ ι_O for every a' ∈ O.
3. Every G-map from O to O is the identity. In particular, if b ⊆ dcl(a) is an increasing tuple of length d and b ≠ a, then b ∉ O.

*Proof. Parts 1 and 2 use that G_a fixes dcl(a) pointwise. Part 3 iterates a map and uses that dcl(a) is finite.* (1) Let g ∈ G_a. Then g(p(a)) = p(g(a)) = p(a). So every entry of p(a) is in dcl(a). Conversely, put p(g(a)) = g(b) for g ∈ G. If g(a) = g'(a), then g^(-1) g' ∈ G_a, and G_a fixes b since b ⊆ dcl(a). So g(b) = g'(b). Hence p is well defined, and it is a G-map. A G-map is determined by its value at a. (2) By Lemma 1.4 (3), dcl(g(a)) = g(dcl(a)). So the map is the G-map of part 1 for b = dcl(a). It is injective: let g(a) ∈ O with dcl(g(a)) = dcl(a). Then g maps the finite set dcl(a) onto itself and preserves <. So g fixes dcl(a) pointwise, and g(a) = a. The positions of the entries of g(a) in g(dcl(a)) are the positions of the entries of a in dcl(a), since g preserves <. (3) Let p : O → O be a G-map, and let h ∈ G with p(a) = h(a). Then p(h^k(a)) = h^k(p(a)) = h^(k+1)(a). So p^k(a) = h^k(a) for k ≥ 0. By part 1, G_a ⊆ G_{p(a)}, and by induction G_a ⊆ G_{h^k(a)} for every k. So every h^k(a) is an increasing tuple of length d with entries in the finite set dcl(a). Suppose that h(a) ≠ a. Let <_lex be the lexicographic order on binom(A, d). Every element of G preserves <_lex. If a <_lex h(a), then h^k(a) <_lex h^(k+1)(a) for every k, so the tuples h^k(a) are pairwise distinct. This contradicts the finiteness of dcl(a). The case h(a) <_lex a is the same. So p(a) = a, and p is the identity. For the last claim, suppose that b ∈ O. By part 1, there is a G-map p : O → O with p(a) = b ≠ a. This contradicts the first claim. ∎

**Definition 1.6 (example structures).** In each item, we give the universe, the relations, the group G and the closure. Lemma 7.1 proves that each structure satisfies Setting 1.1 with this group and this closure, and that its age is a Ramsey class (except for B[k], where this needs the same property of B). We write [k] = {0, 1, …, k − 1} and π(x) for the first coordinate of a pair x.
- (a) **B[k]** (lexicographic product). Let B be as in Setting 1.1, with no algebraicity, and let k ≥ 2. The universe is B × [k]. For each relation R of B of arity r, the relation R' is the set of the tuples ((b_1, i_1), …, (b_r, i_r)) with (b_1, …, b_r) ∈ R. Further relations: the unary relations P_i = B × {i} for i ∈ [k]; the relation E "same first coordinate"; the lexicographic order. G is the group of the maps (b, i) ↦ (g(b), i) with g ∈ Aut(B). dcl(X) = π(X) × [k].
- (b) **Q[k]** = Ord[k], with Ord = (Q, <). Its group is Aut(Q, <), acting on the first coordinate. The structure `paired` of the crate `experiments/local-coefficients` (`src/theories.rs`, `PairedOrder`) is Q[2], with P = P_0 and E restricted to distinct points.
- (c) **Ord^c**. The universe is {c} ∪ Q for a new point c. Relations: the unary relation {c}, and the order with c < q for every q ∈ Q. G is Aut(Q, <), acting on Q and fixing c. dcl(X) = X ∪ {c}.
- (d) **CE** = (Q², E, <_lex), where E is "same first coordinate" ([11a], Proposition 4.7). G is the group of the maps (r, s) ↦ (f(r), g_r(s)) with f, g_r ∈ Aut(Q, <). CE has no algebraicity. **CE⁺** adds the classes as points. Its universe is Q ⊔ Q². We write [r] for the point r ∈ Q (a *class point*) and (r, s) for a point of Q² (a *member*). Relations: the unary relation of the class points; M = {([r], (r, s))} (membership); E on the members ("same first coordinate"); the linear order in which [r] < (r, s) < (r, s') < [r'] for s < s' and r < r'. G is the group of CE, acting on the class points by [r] ↦ [f(r)]. dcl(X) = X ∪ {[r] : (r, s) ∈ X}.
- (e) **G2** (the ordered grid). The universe is Q × Q. Relations: R (same first coordinate, the rows), C (same second coordinate, the columns), the row order (r, s) <_1 (r', s') if r < r', the column order (r, s) <_2 (r', s') if s < s', and the lexicographic order. G is Aut(Q, <) × Aut(Q, <), acting coordinatewise. dcl(X) = π_1(X) × π_2(X), the product of the sets of rows and of columns of X.
- (f) **Ord_2** and **Ord_2⁺**. The universe of Ord_2 is the set of the 2-sets {r < s} of rationals; the universe of Ord_2⁺ is Q ⊔ (the 2-sets). In both, the relations are one binary relation for each orbit of Aut(Q, <) on pairs of distinct points (finitely many), and the linear order in which we compare r as the sequence (r) and {r < s} as the sequence (r, s), lexicographically, a proper prefix first. G is Aut(Q, <) in both cases. For a finite set X, let Y_X be the set of the rationals that are points of X or entries of 2-sets in X. In Ord_2, dcl(X) is the set of the 2-subsets of Y_X. In Ord_2⁺, dcl(X) = Y_X ∪ (the 2-subsets of Y_X).

---

## 2. Local coefficients at closed tuples (H2)

**Definition 2.1 (closed local coefficients).** Let v ∈ Lin_F binom(A, d), and let Q be a closed orbit of some length m (m can be larger than d).
1. J^cl_d(Q) is the set of the G-orbits O' of pairs (a, b) with a ∈ binom(A, d), b ∈ Q and b ⊆ dcl(a).
2. For O' ∈ J^cl_d(Q) and b ∈ Q, v_{O'}(b) = Σ { v(a) : (a, b) ∈ O' }. The *closed local coefficient* of v at b is v|^cl_Q(b) = (v_{O'}(b))_{O' ∈ J^cl_d(Q)} ∈ F^{J^cl_d(Q)}.
3. Let W ⊆ Lin_F binom(A, d) be an equivariant subspace. E^cl_Q = { w|^cl_Q(c) : w ∈ W, c ∈ Q }. The *closed local closure* Ŵ^cl is the set of all v ∈ Lin_F binom(A, d) such that v|^cl_Q(b) ∈ E^cl_Q for every closed orbit Q and every b ∈ Q.

The sums in (2) are finite, since v has finite support. The set J^cl_d(Q) is finite, and it is empty if m > |dcl(a)| for every a ∈ binom(A, d) (Proposition 2.3 (1) and [11a], Lemma 1.7 (1)). There are finitely many orbits of length d, and the closures of their tuples have bounded size. So only finitely many closed orbits carry a condition.

**Example 2.2 (`paired`, d = 1).** Let L and U be the orbits of the lower points (q, 0) and the upper points (q, 1), and write u_q = ((q, 0), (q, 1)). The closed orbits with J^cl_1(Q) ≠ ∅ are Q_0 = {()} and the orbit Q_P of the tuples u_q. The set J^cl_1(Q_P) has two elements, the orbits of ((q, 0), u_q) and of ((q, 1), u_q), and

  v|^cl_{Q_P}(u_q) = (v(q, 0), v(q, 1)),   v|^cl_{Q_0}() = ( Σ_{a ∈ L} v(a), Σ_{a ∈ U} v(a) ).

The note uses the orbits Q_0, L and U, with v|_L(a) = v(a) and v|_U(a) = v(a) separately. The closed local coefficient couples the two points of a pair.

**Proposition 2.3 (H2 (a): Ŵ^cl is the real part of W^eq).** Let Q be a closed orbit.
1. Every O' ∈ J^cl_d(Q) is the graph of a G-map p_{O'} : O → Q, where O is the orbit of the first entries of the pairs in O'. The map O' ↦ (O, p_{O'}) is a bijection from J^cl_d(Q) onto J_d(Q), and v_{O'}(b) = Σ { v(a) : a ∈ O, p_{O'}(a) = b }. So v|^cl_Q(b) = v|^eq_Q(b) and E^cl_Q = E^eq_Q, if we view Q as the imaginary orbit Q/=.
2. Let Q' be an orbit (closed or not), and let ψ : Q' → Q̄_{Q'} be the bijective G-map b ↦ dcl(b) of Lemma 1.5 (2). Then the condition of W^eq at Q' is the condition of W^eq at Q̄_{Q'}.
3. Let W^re be the set of the v with v|^eq_{Q'}(b) ∈ E^eq_{Q'} for every orbit Q' (of any length) and every b ∈ Q'. Then Ŵ^cl = W^re. The orbits of tuples that are not increasing, or have repeated entries, give no further condition.

*Proof. A pair (a, b) with b ⊆ dcl(a) is determined by a; then we move conditions along bijective G-maps.* (1) Let (a, b) ∈ O'. Let (a, b') ∈ O'. Some g ∈ G maps (a, b) to (a, b'). Then g ∈ G_a, and G_a fixes b, since b ⊆ dcl(a). So b' = b. Hence O' is the graph of a function p_{O'} on O, and this function is a G-map, since O' is G-invariant. Conversely, the graph of a G-map p : O → Q is a G-orbit of pairs (a, p(a)), and p(a) ⊆ dcl(a) by Lemma 1.5 (1). The formula for v_{O'}(b) is the definition. (2) This is [11a], Lemma 1.7 (3) (checked), for the bijective G-map ψ. (3) By (1), the conditions of Ŵ^cl are the conditions of W^eq at the closed orbits. By (2), the condition at any orbit Q' is the condition at a closed orbit. An orbit of arbitrary tuples maps by a bijective G-map onto the orbit of the increasing tuple of the distinct entries (proof of `lem:least-supports-coordinates`), and [11a], Lemma 1.7 (3), applies again. ∎

**Proposition 2.4 (H2 (b)).** For every equivariant subspace W ⊆ Lin_F binom(A, d),

  W ⊆ W^eq ⊆ Ŵ^cl ⊆ Ŵ,

and Ŵ^cl is an equivariant subspace.

*Proof. Each closure uses a subset of the conditions of the one before it.* The first inclusion is [11a], Lemma 1.6 (3) (checked). The second one holds since Ŵ^cl is defined by the conditions of W^eq at the closed orbits (Proposition 2.3 (1)). For the third one, let v ∈ Ŵ^cl, let Q' be an orbit of length m ≤ d, and let b ∈ Q'. By [11a], Example 1.5 (a), I_d(Q') ⊆ J_d(Q'), and the components of v|^eq_{Q'}(b) at the pairs of I_d(Q') form v|_{Q'}(b). Let pr be the projection onto these components. Then pr(E^eq_{Q'}) = E_{Q'}. By Proposition 2.3 (3), v|^eq_{Q'}(b) ∈ E^eq_{Q'}. So v|_{Q'}(b) ∈ E_{Q'}, and v ∈ Ŵ. Finally, Ŵ^cl is defined by linear conditions, and Lemma 1.6 of [11a] shows that these conditions are G-invariant. ∎

**Proposition 2.5 (H2 (c)).** If A has no essential algebraicity, in particular if A has no algebraicity, then Ŵ^cl = Ŵ for every d and every equivariant W ⊆ Lin_F binom(A, d).

*Proof. The closed sets are the sets X ∪ K, and a G-map to a closed orbit is a sub-tuple map followed by "add K".* By hypothesis, dcl(X) = X ∪ K for every finite X, so the closed sets are the finite sets that contain K. Let Q̄ be a closed orbit, let B ∈ Q̄, and let Q be the orbit of the tuple B \ K. The map b ↦ b ∪ K is a bijective G-map from Q onto Q̄, since G fixes K pointwise. Let O be an orbit of length d, and let p : O → Q̄ be a G-map. By Lemma 1.5 (1), p(a) ⊆ dcl(a) = a ∪ K. So p(a) \ K is a set of entries of a, that is, p(a) \ K = a ∘ ι for a unique ι, and ι does not depend on a ∈ O, since G preserves <. Conversely, every (O, ι) ∈ I_d(Q) gives the G-map a ↦ (a ∘ ι) ∪ K. So J^cl_d(Q̄) corresponds to I_d(Q), and v|^cl_{Q̄}(b ∪ K) = v|_Q(b). Hence the conditions of Ŵ^cl are the conditions of Ŵ at the orbits Q of tuples that avoid K.

It remains to show that the conditions of Ŵ at an orbit Q_1 of tuples that meet K follow from these. Let b ∈ Q_1, let K_0 = b ∩ K, and let b° = b \ K_0, with orbit Q°. Let (O, ι) ∈ I_d(Q_1). Every a ∈ O contains K_0, at positions that do not depend on a. Let ι° be the restriction of ι to the positions of b°. Then a ∘ ι = b if and only if a ∘ ι° = b°. So the (O, ι)-component of v|_{Q_1}(b) is the (O, ι°)-component of v|_{Q°}(b°), and (O, ι) ↦ (O, ι°) is injective. So v|_{Q_1}(b) is a coordinate projection of v|_{Q°}(b°), and E_{Q_1} is the same projection of E_{Q°}, since b ↦ b° is a bijective G-map. ∎

Theorem 4.1 gives the converse: under essential algebraicity, Ŵ^cl ≠ Ŵ for some W.

**Definition 2.6 (the variant).** For a closed orbit Q, let J^var_d(Q) be the set of the orbits O' ∈ J^cl_d(Q) whose pairs (a, b) satisfy b = dcl(a ∘ ι) for some ι ∈ Inj(m', d) and some m' ≤ d. Define v|^var_Q(b), E^var_Q and Ŵ^var as in Definition 2.1, with J^var_d(Q) in place of J^cl_d(Q).

This variant takes local coefficients only at the closures of the sub-tuples of a. The property "b = dcl(a ∘ ι) for some ι" is G-invariant, so J^var_d(Q) is well defined.

**Example 2.7.** In `paired` at d = 1, the closed subsets of dcl((q, 0)) = {(q, 0), (q, 1)} are ∅ and the pair itself. They are the closures of the sub-tuples () and ((q, 0)). So J^var_1 = J^cl_1 there. In CE⁺ at d = 1, the closed subsets of dcl((r, s)) = {[r], (r, s)} are ∅, {[r]} and {[r], (r, s)}. The set {[r]} is not the closure of a sub-tuple of ((r, s)).

**Proposition 2.8 (the variant is weaker).**
1. Ŵ^cl ⊆ Ŵ^var ⊆ Ŵ.
2. Suppose that for every a ∈ binom(A, d), every closed subset of dcl(a) is dcl(b) for some sub-tuple b of a. Then J^var_d = J^cl_d, and Ŵ^var = Ŵ^cl.
3. In CE⁺ at d = 1, let W be the set of the v that vanish on the class points and have sum 0 on the members of each class. Then W = Ŵ^cl ≠ Ŵ^var = Ŵ.
4. In G2 at d = 2, let O be the orbit of the pairs (x, y) with r(x) < r(y) and s(x) < s(y), and let κ(x, y) = (r(x), s(y)) (a "corner"). Let W be the set of the v that vanish outside O and satisfy κ_*(v) = 0, that is, Σ { v(x, y) : κ(x, y) = z } = 0 for every point z. Then W = Ŵ^cl ≠ Ŵ^var.

So the variant does not give the same closure in general. The correct choice is all closed subsets of dcl(a), that is, all G-maps (Proposition 2.3).

*Proof. (1) and (2) compare index sets; (3) and (4) exhibit a G-map to a closed orbit that is not the closure of a sub-tuple map.* (1) J^var_d(Q) ⊆ J^cl_d(Q). So v|^var_Q(b) is a coordinate projection of v|^cl_Q(b), and E^var_Q is the same projection of E^cl_Q. This gives Ŵ^cl ⊆ Ŵ^var. For Ŵ^var ⊆ Ŵ, repeat the proof of Proposition 2.4: for an orbit Q' of length m ≤ d and (O, ι) ∈ I_d(Q'), the G-map a ↦ dcl(a ∘ ι) = ψ(a ∘ ι) lies in J^var_d(Q̄_{Q'}). So the components of v|_{Q'}(b) are among the components of v|^var_{Q̄_{Q'}}(ψ(b)). (2) By Proposition 2.3 (1), O' ∈ J^cl_d(Q) is the graph of a G-map p with p(a) ⊆ dcl(a) closed. By hypothesis, p(a) = dcl(a ∘ ι) for some ι. So O' ∈ J^var_d(Q).

(3) Let O_C and O_M be the orbits of the class points and of the members. The closed orbits with conditions at d = 1 are Q_0 = {()}, the orbit O_C of the 1-tuples ([r]), and the orbit Q_M of the closed pairs ([r], (r, s)). By Lemma 1.5 (1), the G-maps into O_C are the identity of O_C and the map μ : (r, s) ↦ [r] on O_M. So v|^cl_{O_C}([r]) = (v([r]), Σ_s v(r, s)). For w ∈ W this vector is 0, so E^cl_{O_C} = 0. Hence every v ∈ Ŵ^cl vanishes on the class points and has class sums 0. So Ŵ^cl ⊆ W, and W = Ŵ^cl by Proposition 2.4. The map μ is not of the form a ↦ dcl(a ∘ ι), since dcl(()) = ∅ and dcl((r, s)) = {[r], (r, s)}. So J^var_1(O_C) = {(O_C, id)}, J^var_1(Q_M) contains only the map (r, s) ↦ ([r], (r, s)), and J^var_1(Q_0) consists of the two maps to (). For W, E^var_{O_C} = 0, E^var_{Q_M} = F (take (r, s) − (r, s') ∈ W) and E^var_{Q_0} = 0. Hence Ŵ^var is the set of the v that vanish on the class points and have sum 0 on all members. It contains (r, s) − (r', s) for r ≠ r', which is not in W. The note's Ŵ uses the orbits Q_0, O_C and O_M (as 1-tuples) with the same index sets, so Ŵ = Ŵ^var.

(4) The closure of (x, y) ∈ O is the set {x, κ(x, y), κ'(x, y), y} with κ'(x, y) = (r(y), s(x)). The single points are closed (Example 1.3 (c)). By Lemma 1.5 (1), κ is a G-map from O onto the closed orbit A of the points. It is not of the form a ↦ dcl(a ∘ ι): the closures of the sub-tuples of (x, y) are ∅, {x}, {y} and the 4-set. Every w ∈ W has κ_*(w) = 0. So the component (O, κ) of E^cl_A is 0, and every v ∈ Ŵ^cl satisfies κ_*(v) = 0. Every v ∈ Ŵ^cl also vanishes outside O: for an orbit O'' ≠ O of length 2, the component (O'', a ↦ dcl(a)) of E^cl at the closed orbit Q̄_{O''} is 0 for W. So Ŵ^cl ⊆ W, and W = Ŵ^cl. Now let x, y, y' be points with (x, y), (x, y') ∈ O and s(y) ≠ s(y'), and let u = (x, y) − (x, y'). Then u ∉ W, since κ_*(u)((r(x), s(y))) = 1. We show u ∈ Ŵ^var. The vector u vanishes outside O, and Σ u = 0. Let a = (x, y). The closed orbits with variant conditions that meet O are Q_0, A (via the two maps a ↦ x and a ↦ y), and the orbit Q_4 of the closures of the tuples of O; the map a ↦ dcl(a) from O to Q_4 is injective (Lemma 1.5 (2)). Only orbits O'' ≠ O map to the other closed orbits, and u vanishes on them. For the components that come from O'' ≠ O, both u and every w ∈ W give 0. So it is enough to show that the components that come from O lie in the projections of E^var. (i) Q_0: the component is Σ u = 0. (ii) Q_4: the component of w at dcl(a') is w(a'). Let a', a'' ∈ O with κ(a') = κ(a'') and a' ≠ a''. Then a' − a'' ∈ W. So E^var_{Q_4} contains the vector with 1 at (O, dcl) and 0 at the other components. (iii) A: the components are the sums Σ_{a' : a'_1 = z} w(a') and Σ_{a' : a'_2 = z} w(a') at a point z. The vector (x_1, y_1) − (x_1, y_2) with (x_1, y_1), (x_1, y_2) ∈ O, κ(x_1, y_1) = κ(x_1, y_2) (so s(y_1) = s(y_2) and r(y_1) ≠ r(y_2)) lies in W. At z = y_1 it gives the components (0, 1), and z = x_1 gives (0, 0). The vector (x_1, y_1) − (x_2, y_1) with r(x_1) = r(x_2), s(x_1) ≠ s(x_2) lies in W and gives (1, 0) at z = x_1. So E^var_A contains every vector that is 0 at the components of the orbits O'' ≠ O. Hence u ∈ Ŵ^var. ∎

---

## 3. The module does not change (H3)

**Proposition 3.1 (H3).** For a closed orbit Q̄ of length n, let P_d(Q̄) be the set of the ι ∈ Inj(d, n) with dcl(b ∘ ι) = b for b ∈ Q̄. This set does not depend on b. The map

  a ↦ e_{ι_O} ⊗ dcl(a)   (a ∈ O, O an orbit of length d)

extends to an isomorphism of G-modules

  Lin_F binom(A, d)  ≅  ⊕_{Q̄} F^{P_d(Q̄)} ⊗ Lin_F Q̄,

where Q̄ ranges over the closed orbits and e_ι is the standard basis vector of F^{P_d(Q̄)}. So "working with closed tuples" changes the local coefficients, not the module.

*Proof. Lemma 1.5 (2) on each orbit.* By Lemma 1.5 (2), a ↦ dcl(a) is a bijective G-map from O onto Q̄_O, and a = dcl(a) ∘ ι_O with ι_O ∈ P_d(Q̄_O). Conversely, for ι ∈ P_d(Q̄), the set Q̄ ∘ ι is an orbit O of length d with Q̄_O = Q̄ and ι_O = ι. So O ↦ (Q̄_O, ι_O) is a bijection from the orbits of length d onto the pairs (Q̄, ι) with ι ∈ P_d(Q̄). The independence of b holds since G preserves < and commutes with dcl. Lin_F binom(A, d) is the direct sum of the spaces Lin_F O, and each Lin_F O is isomorphic to e_{ι_O} ⊗ Lin_F Q̄_O by the bijective G-map. ∎

**Example 3.2.** In `paired` at d = 1, both orbits L and U map onto the orbit Q_P of the pairs u_q, with P_1(Q_P) = {ι_1, ι_2} (the first and the second entry). So Lin_F binom(`paired`, 1) ≅ F² ⊗ Lin_F Q_P, and v ↦ (q ↦ (v(q, 0), v(q, 1))). The closed local coefficient at u_q (Example 2.2) is the value of this function at u_q. In the closed-tuple picture, Ŵ^cl is the local closure of the note for the module F^{P} ⊗ Lin_F Q̄, where we keep only the sub-tuples of closed tuples that are closed.

---

## 4. Essential algebraicity breaks the local closure of the note (H9)

**Theorem 4.1 (H9, corrected).** Suppose that A has essential algebraicity. Then there are a point x and a finite set Y with x ∈ dcl(Y) \ (Y ∪ K) such that no proper subset of Y defines x. Let n = |Y|, let y be the increasing tuple of Y, let y_i ∈ Y, and let y' be the increasing tuple of Y' = (Y \ {y_i}) ∪ {x}. Let O and O' be the orbits of y and y', and let W ⊆ Lin_F binom(A, n) be the span of the vectors g(y) − g(y') with g ∈ G.
1. n ≥ 1 and O ≠ O'. There is a G-map φ : O → O' with φ(y) = y', and W = { u − φ_*(u) : u ∈ Lin_F O }, where φ_*(u)(b) = Σ { u(a) : φ(a) = b }.
2. There is g ∈ G_{Y \ {y_i}} with g(x) ∉ Y ∪ {x}. For every such g, the vector v = y − g(y') lies in Ŵ and not in W.
3. W = Ŵ^cl.

So W ≠ Ŵ at the level d = n, and the closed local coefficients repair this subspace.

*Proof. The vector v has, at every sub-tuple, the local coefficient of y − y' or of g(y − y'), because g fixes the common part Y \ {y_i}; but v is not a combination of such vectors, because g moves x.*

*Existence of x and Y.* Let X be finite with dcl(X) ≠ X ∪ K. Since X ∪ K ⊆ dcl(X), there is x ∈ dcl(X) \ (X ∪ K). Choose Y ⊆ X minimal with x ∈ dcl(Y). Then x ∉ Y, and Y ≠ ∅, since x ∉ dcl(∅) = K.

(1) n ≥ 1 since Y ≠ ∅. Y' ⊆ dcl(Y), since x ∈ dcl(Y). By Lemma 1.5 (1), there is a G-map φ : O → O' with φ(y) = y'. The tuples y and y' have the same length n, and y' ≠ y since x ∈ y' \ y. By Lemma 1.5 (3), y' ∉ O, so O ≠ O'. We have g(y) − g(y') = g(y) − φ(g(y)). These vectors span { u − φ_*(u) : u ∈ Lin_F O }, by linearity.

(2) By minimality, Y \ {y_i} does not define x. By Lemma 1.4 (1), the orbit of x under G_{Y \ {y_i}} is infinite. So some g in this group satisfies g(x) ∉ Y ∪ {x}. Fix such a g. Then:
- (i) g(Y') = (Y \ {y_i}) ∪ {g(x)}, and Y ∩ g(Y') = Y \ {y_i}, since g(x) ∉ Y;
- (ii) y_i ∉ Y' and y_i ∉ g(Y'), since x ≠ y_i and g(x) ≠ y_i;
- (iii) g(x) ∉ g(Y), since x ∉ Y.

*v ∉ W.* The restriction of v to O is y. If v ∈ W, then v = y − φ_*(y) = y − y' by (1). So g(y') = y', and g(Y') = Y'. But g(x) ∉ Y ∪ {x} ⊇ Y'. This is a contradiction.

*v ∈ Ŵ.* Let w_1 = y − y' and w_2 = g(w_1) = g(y) − g(y'). Both lie in W. Let Q be an orbit of length m ≤ n, let b ∈ Q, and let (O'', ι) ∈ I_n(Q). The component v_{O'', ι}(b) is [y ∘ ι = b] if O'' = O, it is −[g(y') ∘ ι = b] if O'' = O', and it is 0 otherwise. Here [P] is 1 if P holds and 0 otherwise. Since the tuples are increasing, y ∘ ι = b for some ι if and only if b ⊆ Y, and then ι is unique. We compare v with w_1 or w_2.
- *b ⊆ Y \ {y_i}.* The element g fixes b pointwise. So g(y') ∘ ι = b if and only if y' ∘ ι = g^(-1)(b) = b. Hence v|_Q(b) = w_1|_Q(b).
- *b ⊆ Y and y_i ∈ b.* By (ii), b ⊄ Y' and b ⊄ g(Y'). So the O'-components of v and of w_1 at b are 0, and the O-components agree. Hence v|_Q(b) = w_1|_Q(b).
- *b ⊄ Y and b ⊆ g(Y').* By (i), g(x) ∈ b. By (iii), b ⊄ g(Y). So the O-components of v and of w_2 at b are 0, and the O'-components agree. Hence v|_Q(b) = w_2|_Q(b).
- *b ⊄ Y and b ⊄ g(Y').* Then v|_Q(b) = 0.

In each case v|_Q(b) ∈ E_Q. So v ∈ Ŵ.

(3) By Proposition 2.4, W ⊆ Ŵ^cl. Let v ∈ Ŵ^cl. First, v vanishes outside O ∪ O'. Indeed, let O'' be another orbit of length n, and let ψ'' : O'' → Q̄_{O''} be the bijective G-map a ↦ dcl(a) (Lemma 1.5 (2)). The pair (O'', ψ'') lies in J_n(Q̄_{O''}), and its component is 0 for every w ∈ W. So v(a) = 0 for a ∈ O''. Next, let ψ : O' → Q̄_{O'} be the map b' ↦ dcl(b'). The pairs (O, ψ ∘ φ) and (O', ψ) are two distinct elements of J_n(Q̄_{O'}). For w = u − φ_*(u) ∈ W and b' ∈ O', the first component of w|^eq at ψ(b') is φ_*(u)(b'), and the second one is w(b') = −φ_*(u)(b'). So every vector of E^cl_{Q̄_{O'}} has opposite components at these two pairs. Hence v(b') = −φ_*(v|_O)(b') for every b' ∈ O', and v = v|_O − φ_*(v|_O) ∈ W. ∎

**Remark 4.2 (the limits of H9).**
- (a) *Algebraicity alone is not enough.* The hypothesis (H9) as stated by the main session, "if A has algebraicity, then W ≠ Ŵ for some d and W", is FALSE. The structure Ord^c has algebraicity, and W = Ŵ for every d and W: by Corollary 6.4 (Ord^c has a Ramsey age, EI and unary closure, Lemma 7.1) W = Ŵ^cl, and Ŵ^cl = Ŵ by Proposition 2.5, since Ord^c has no essential algebraicity.
- (b) *The case where y and y' lie in one orbit* cannot occur: this is Lemma 1.5 (3).
- (c) *Positions.* Only sets of entries matter in the proof, because all tuples are increasing and an increasing tuple b is a sub-tuple of y for at most one ι.
- (d) *Exact limit.* By Proposition 2.5 and Theorem 4.1 (3), Ŵ^cl = Ŵ for every d and every W if and only if A has no essential algebraicity.

**Example 4.3 (H4).** In `paired`, take x = (q, 1) and Y = {(q, 0)}. Then n = 1, y' = ((q, 1)), φ maps (q', 0) to (q', 1), and

  W = { v ∈ Lin_F binom(A, 1) : v(q', 0) + v(q', 1) = 0 for every q' ∈ Q },

since every point lies in L ∪ U. By Theorem 4.1, W ≠ Ŵ and W = Ŵ^cl. A vector of Ŵ \ W is (q, 0) − (q', 1) with q' ≠ q. This proves (H4). Direct check: E_{Q_0} = {(s, −s)}, E_L = E_U = F, so Ŵ is the set of the vectors with sum 0; and E^cl_{Q_P} = {(s, −s)} (Example 2.2), so Ŵ^cl = W.

**Example 4.4 (the grid).** In G2, take points x_1, x_2 with r(x_1) < r(x_2) and s(x_1) < s(x_2), Y = {x_1, x_2}, x = (r(x_1), s(x_2)) and y_i = x_2. Single points are closed, so Y is minimal and n = 2. Then Y' = {x_1, x} lies in one row. W is spanned by the translates of (x_1, x_2) − (x_1, x), and v = (x_1, x_2) − (x_1, x') with x' in the row of x_1, x' ∉ {x_1, x}, s(x') > s(x_1), lies in Ŵ \ W. Section 9 confirms this by computation.

---

## 5. Elimination of imaginaries (H5, first part)

**Definition 5.1 (coding, EI, least closed supports).**
1. An imaginary e ([11a], Definition 1.2) is *coded* by a finite set Y ⊆ A if G_e = G_Y. A has *elimination of imaginaries* (EI) if every imaginary is coded by a finite set of points. A has *EI up to length d* (EI_d) if this holds for the imaginaries of the imaginary orbits O/~ with O an orbit of tuples of length at most d (in A^m, m ≤ d, as in `defn:least-supports`).
2. Let C be a class of an invariant equivalence relation on an orbit of tuples, as in `defn:least-supports`. A *least closed support* of C is a closed set Y that supports C such that Y ⊆ T for every closed set T that supports C. A has *least closed supports* (up to length d) if every such class (for tuples of length at most d) has a least closed support.

Since G preserves <, the setwise stabiliser of a finite set of points is its pointwise stabiliser. So "coded by a finite set" means "interdefinable with a finite set" and also "interdefinable with a tuple". EI is therefore the usual elimination of imaginaries for the ω-categorical structure A. A finite set T supports C if and only if dcl(T) supports C, since G_T = G_{dcl(T)} (Lemma 1.4 (3)).

**Example 5.2.** Ord has EI: an open subgroup of Aut(Q, <) is Aut(Q/Y) for a finite Y ([12c], proof of Proposition 6.2, "Fact F"). So Q[k], Ord^c, Ord_2⁺ have EI, since their groups are Aut(Q, <) acting on sets that contain a copy of Q. CE has no EI: by `eg:least-supports` (2), a class of E has no least support, and CE has no algebraicity (Proposition 5.3 (2)). G2 has no EI: the stabiliser of a row r is Aut(Q/{r}) × Aut(Q, <), and a finite non-empty set of points has a stabiliser Aut(Q/R_0) × Aut(Q/S_0) with S_0 ≠ ∅.

**Proposition 5.3 (H5: the equivalences).** Let d ≥ 0.
1. EI_d holds if and only if A has least closed supports up to length d. The same holds for EI and least closed supports (all lengths).
2. Suppose that A has no algebraicity. Then every finite set is closed, a least closed support is a least support, and EI_d holds if and only if A has least supports up to length d.
3. EI_d holds if and only if every invariant equivalence relation ~ on every orbit O of increasing tuples of length at most d is the kernel of a G-map from O to an orbit of tuples.
4. EI holds if and only if every open subgroup of G is G_Y for a finite Y ⊆ A.

*Proof. A least closed support and a code are the same thing, because a code can be taken closed and the order makes setwise stabilisers pointwise.* Let C be a class as in Definition 5.1, viewed as an imaginary. Then G_C is the setwise stabiliser of C, and T supports C if and only if G_T ⊆ G_C.

(1) Suppose that G_C = G_Y. Let Y' = dcl(Y). Then G_{Y'} = G_C, so Y' supports C. Let T be a closed set that supports C. Then G_T ⊆ G_C = G_{Y'}, so T defines every point of Y', and Y' ⊆ dcl(T) = T. So Y' is a least closed support. Conversely, let Y be a least closed support of C. Then G_Y ⊆ G_C. Let g ∈ G_C. By `rmk:supports` (3), g(Y) supports g(C) = C, and g(Y) is closed by Lemma 1.4 (3). So Y ⊆ g(Y), hence Y = g(Y), since both sets have the same size. Since g preserves <, it fixes Y pointwise. So G_C ⊆ G_Y, and C is coded by Y. Every imaginary of an imaginary orbit O/~ is such a class C, and an orbit of arbitrary tuples of length m maps by a bijective G-map onto an orbit of increasing tuples of length at most m (proof of `lem:least-supports-coordinates`). This gives both claims.

(2) By `defn:no-algebraicity`, acl(X) = X, and dcl(X) = X by Lemma 1.4 (1). So every finite set is closed. Now apply (1).

(3) Suppose EI_d, and let ~ be an invariant equivalence relation on O. Let a ∈ O, let C be its class, and let Y be a closed code of C (proof of (1)). By `rmk:supports` (2), the entries of a support C, so G_a ⊆ G_C = G_Y, and Y ⊆ dcl(a). By Lemma 1.5 (1), there is a G-map p : O → Q with p(a) = Y, where Q is the orbit of Y. For g ∈ G: g(a) ~ a if and only if g ∈ G_C = G_Y, if and only if p(g(a)) = p(a). By invariance, ~ is the kernel of p. Conversely, if ~ is the kernel of a G-map p : O → Q, then g(C) = C if and only if g(p(a)) = p(a), so G_C = G_{p(a)}.

(4) Every G_e is open, since G_e ⊇ G_a for a tuple a in the class e (`rmk:supports` (2)). Conversely, let H be an open subgroup. By `conv:topology`, H ⊇ G_D for a finite set D. Steps 1 and 2 of the proof of `lem:support` (with K = H, S = ∅ and T = D) give a class C of an invariant equivalence relation on the orbit of an enumeration of D with H = G_C. ∎

Part (3) is the analogue of `lem:least-supports-coordinates` (1): the invariant equivalence relations are "equality of a closed sub-configuration" instead of "J-equality".

**Proposition 5.4 (EI_d gives W^eq = Ŵ^cl).** Suppose EI_d. Then W^eq = Ŵ^cl for every equivariant subspace W ⊆ Lin_F binom(A, d).

*Proof. Every imaginary orbit with a condition is isomorphic to a real orbit.* Let I be an imaginary orbit with J_d(I) ≠ ∅; the conditions at the other imaginary orbits are empty. Let (O, p) ∈ J_d(I). By [11a], Remark 1.3 (a), I is isomorphic to O/ker p. Let e ∈ I. By EI_d, e is coded by a finite set Y. The map g(e) ↦ g(Y) is well defined and injective, since G_e = G_Y. So it is a bijective G-map from I onto the orbit of the tuple Y. By [11a], Lemma 1.7 (3), the condition of W^eq at I is the condition at this orbit, which is a condition of Ŵ^cl (Proposition 2.3 (3)). So Ŵ^cl ⊆ W^eq. Proposition 2.4 gives the other inclusion. ∎

This generalises [11a], Proposition 1.8 (3), which assumes no algebraicity and least supports up to length d.

**Lemma 5.5 (B. H. Neumann).** Let H be a group. If H is the union of finitely many left cosets h_1 K_1, …, h_n K_n of subgroups K_1, …, K_n, then some K_i has finite index in H.

*Proof. Induction on the number of distinct subgroups among K_1, …, K_n.* If all K_i are equal to one subgroup K, then H is a finite union of cosets of K, so K has finite index. Otherwise, let K = K_n, and suppose that K has infinite index. Then some coset hK is not among the cosets h_i K_i with K_i = K. Distinct cosets of K are disjoint, so hK ⊆ ∪ { h_i K_i : K_i ≠ K }. For every j with K_j = K, we get h_j K = h_j h^(-1) (hK) ⊆ ∪ { h_j h^(-1) h_i K_i : K_i ≠ K }. So H is a finite union of cosets of the subgroups K_i ≠ K. By induction, one of them has finite index. ∎

**Theorem 5.6 (converse of Proposition 5.4).** Let d ≥ 0, and suppose that EI_d fails. Then there is an equivariant subspace W ⊆ Lin_F binom(A, d) with W = W^eq ≠ Ŵ^cl.

*Proof. We take the subspace "all class sums vanish" for a class that has no code. The real G-maps that are constant on the classes do not separate two points of different classes; the other real G-maps can be avoided inside a class, by Neumann's lemma.*

*Step 1: a class on an orbit of length d.* The orbit {()} of length 0 has one class, coded by ∅. So some class e of an invariant equivalence relation ~_1 on an orbit O_1 of increasing tuples of length m with 1 ≤ m ≤ d has no code (Proposition 5.3, proof of (1)). Let b ∈ e. Since A is infinite, there are a ∈ binom(A, d) and ι ∈ Inj(m, d) with a ∘ ι = b. Let O be the orbit of a. For a', a'' ∈ O put a' ~ a'' if a' ∘ ι ~_1 a'' ∘ ι. This is an invariant equivalence relation on O, and the class [a] of a satisfies g([a]) = [a] if and only if g(e) = e. So G_{[a]} = G_e, and [a] has no code.

*Step 2: the subspace.* Let W be the set of the w ∈ Lin_F binom(A, d) that vanish outside O and satisfy σ(w)(C) = Σ_{c ∈ C} w(c) = 0 for every class C of ~. It is an equivariant subspace. We show W^eq ⊆ W. Let v ∈ W^eq. For an orbit O'' ≠ O of length d, the pair (O'', id) lies in J_d(O''), and its component vanishes for every w ∈ W. So v vanishes on O''. The quotient map q : O → O/~ gives (O, q) ∈ J_d(O/~), and the (O, q)-component of w|^eq_{O/~}(C) is σ(w)(C) = 0 for w ∈ W. So σ(v) = 0, and v ∈ W. Hence W = W^eq.

*Step 3: two points of different classes.* Let 𝒜 be the set of the G-maps p from O to orbits (of any length) that are constant on every class of ~. By Lemma 1.5 (1), a G-map from O is determined by its value at a, an increasing tuple with entries in the finite set dcl(a). So 𝒜 is finite. Let Y be the union of the sets p(a) with p ∈ 𝒜. For g ∈ G_{[a]}, g(a) ~ a, so p(a) = p(g(a)) = g(p(a)) for every p ∈ 𝒜. So G_{[a]} ⊆ G_Y. Since [a] has no code, there is g ∈ G_Y \ G_{[a]}. Put a_1 = a and a_2 = g(a). Then a_2 ≁ a_1, since g([a]) ≠ [a]. And p(a_2) = g(p(a)) = p(a_1) for every p ∈ 𝒜, since p(a) ⊆ Y.

*Step 4: a local claim.* Let Q be a closed orbit, let b ∈ Q, and let ℬ be the (finite) set of the G-maps p : O → Q that are not in 𝒜. We claim: for every c ∈ O, there is c' ~ c with p(c') ≠ b for every p ∈ ℬ. Let H = G_{[c]}. The group H acts transitively on the class [c]: if c'' ∈ [c] and c'' = h(c) with h ∈ G, then h([c]) = [c''] = [c]. For p ∈ ℬ, let H_p be the set of the h ∈ H with p(h(c)) = b. If H_p contains h_0, then H_p = h_0 K_p with K_p = H ∩ G_{p(c)}, since p(h(c)) = h(p(c)). Suppose that the claim fails for c. Then H is the union of the sets H_p with p ∈ ℬ, a finite union of cosets. By Lemma 5.5, some K_p has finite index in H. Then the H-orbit of the tuple p(c) is finite. Its elements are increasing tuples of one length, and H preserves the lexicographic order. So H fixes p(c), as in the proof of Lemma 1.4 (1). Then p(h(c)) = p(c) for every h ∈ H, so p is constant on [c]. By equivariance, p is constant on every class, and p ∈ 𝒜. This contradicts p ∈ ℬ.

*Step 5: the vector.* Let v = a_1 − a_2. Then v ∉ W, since σ(v)([a_1]) = 1. We show v ∈ Ŵ^cl. Let Q, b and ℬ be as in Step 4. For c ∈ O, choose c' as in Step 4, and put w_c = c − c'. Then w_c ∈ W. The components of w_c|^eq_Q(b) are: 0 at (O, p) with p ∈ 𝒜, since p(c) = p(c'); [p(c) = b] at (O, p) with p ∈ ℬ; and 0 at the pairs (O'', p) with O'' ≠ O. Call this vector ξ_c. The components of v|^eq_Q(b) are: 0 at (O, p) with p ∈ 𝒜, by Step 3; [p(a_1) = b] − [p(a_2) = b] at (O, p) with p ∈ ℬ; and 0 at the other pairs. So v|^eq_Q(b) = ξ_{a_1} − ξ_{a_2} ∈ E^eq_Q. By Proposition 2.3, v ∈ Ŵ^cl. ∎

**Corollary 5.7 (the criterion).** Let d ≥ 0.
1. W^eq = Ŵ^cl for every equivariant W ⊆ Lin_F binom(A, d) if and only if EI_d holds.
2. W = Ŵ^cl for every equivariant W ⊆ Lin_F binom(A, d) if and only if EI_d holds and W = W^eq for every such W.
3. Suppose that A has no algebraicity. If W = Ŵ for every equivariant W ⊆ Lin_F binom(A, d), then A has least supports up to length d.

*Proof.* (1) is Proposition 5.4 and Theorem 5.6. (2) follows from (1) and W ⊆ W^eq ⊆ Ŵ^cl (Proposition 2.4), applied also to W^eq in place of W. (3) By Proposition 2.5, Ŵ = Ŵ^cl. So (2) gives EI_d, and Proposition 5.3 (2) gives least supports up to length d. ∎

Part (3) extends the implication (c) ⇒ (a) of `cor:degree-one` from d ≤ 1 to every d. So the hypothesis on least supports up to length d in `conj:local-coefficients` is necessary for its conclusion at level d. `rmk:criterion` states this only for d ≤ 1.

**Corollary 5.8 (least supports for the four structures).** The four structures of `cor:four-structures` have least supports (for tuples of every length). So they satisfy all hypotheses of `cor:ramsey-main`.

*Proof.* They have no algebraicity (`rmk:four-structures` (3)), and W = Ŵ for every d, every field and every W (`cor:four-structures`). Apply Corollary 5.7 (3) for every d. Their ages are Ramsey classes by `rmk:four-structures` (2). ∎

This answers the question of `rmk:four-structures` (4) ("We know no proof for lengths 2 and more"), with a proof that rests on Chapter 3 of the note.

---

## 6. Ramsey structures with EI (H5, second part)

**Lemma 6.1 (a unary coding set of points).** Suppose that A has EI and that dcl(X) = ∪_{x ∈ X} dcl(x) for every non-empty finite X ⊆ A. Call two orbits O_1, O_2 of points *linked* if G_x = G_y for some x ∈ O_1 and y ∈ O_2. Choose one orbit in each class of linked orbits, and let 𝒞 be the union of the chosen orbits. Then 𝒞 is a unary coding set for A ([12c], Definition 2.2).

*Proof. (UC1) is EI after a replacement of each point by its linked partner, (UC2) is unary closure, and (UC3) is Lemma 1.5 (3) and the choice of one orbit in each class.* If G_x = G_y with x ∈ O_1 and y ∈ O_2, then g(x) ↦ g(y) is a well-defined, injective G-map from O_1 onto O_2, and G_{x'} = G_{ψ(x')} for every x' ∈ O_1, where ψ is this map. Conversely, a bijective G-map ψ : O_1 → O_2 gives G_{x'} = G_{ψ(x')}. So two orbits are linked if and only if there is a bijective G-map between them, and "linked" is an equivalence relation. A point is an imaginary in the sense of [12c], Setting 1.1 (an element of a transitive G-set with open stabilisers). The set 𝒞 is G-invariant, and it is the union of finitely many orbits (`thm:homogeneous-oligomorphic`).
- (UC1) Let H be an open subgroup of G. By Proposition 5.3 (4), H = G_Y for a finite Y ⊆ A. For y ∈ Y, let y* ∈ 𝒞 be its image under the bijective G-map from its orbit onto the chosen linked orbit. Then G_{y*} = G_y, so H = G_{Y*} with Y* = {y* : y ∈ Y} ⊆ 𝒞.
- (UC2) Let Z ⊆ 𝒞 be finite, and let Z define x ∈ 𝒞, that is, x ∈ dcl(Z). If Z = ∅, then G fixes x. Otherwise x ∈ dcl(z) for some z ∈ Z, that is, z defines x.
- (UC3) Let x ≠ y in 𝒞 define each other. Then G_x = G_y, and the orbits of x and y are linked. If they are equal, g(x) ↦ g(y) is a G-map from this orbit to itself that is not the identity, against Lemma 1.5 (3). If they are different, two linked orbits were chosen, against the choice. ∎

**Theorem 6.2 (H5: Ramsey and EI).** Suppose that the age of A is a Ramsey class, that A has EI, and that A has a unary coding set. Then W = Ŵ^cl for every d ≥ 0, every field F and every equivariant subspace W ⊆ Lin_F binom(A, d).

*Proof. Theorem 5.3 of [12c] gives W = W^eq, and EI gives W^eq = Ŵ^cl.* By [12c], Theorem 5.3 (2) (checked in [12c-c], Section 5), W = W^eq. EI gives EI_d for every d, and Proposition 5.4 gives W^eq = Ŵ^cl. ∎

**Corollary 6.3 (Ramsey, EI and unary closure).** Suppose that the age of A is a Ramsey class, that A has EI, and that dcl(X) = ∪_{x ∈ X} dcl(x) for every non-empty finite X ⊆ A. Then W = Ŵ^cl for every d, every field F and every equivariant W ⊆ Lin_F binom(A, d).

*Proof.* Lemma 6.1 and Theorem 6.2. ∎

**Corollary 6.4 (`cor:ramsey-main` is a special case).** Suppose that the age of A is a Ramsey class, that A has no algebraicity and that A has least supports. Then W = Ŵ for every d, F and W.

*Proof.* By Proposition 5.3 (2), A has EI. Since dcl(X) = X, the closure is unary. By Corollary 6.3, W = Ŵ^cl, and Ŵ^cl = Ŵ by Proposition 2.5. ∎

The same argument gives Corollary 6.4 when the only algebraicity comes from points that G fixes: then dcl(X) = X ∪ K is unary for non-empty X, and Ŵ^cl = Ŵ (Proposition 2.5). For example, it applies to Ord^c.

**Remark 6.5 (check of the hypotheses of [12c], Theorem 5.3, for a set 𝒞 of points).** I read the statements and proofs of [12c], Sections 2 to 5, and the parts of [11a] and [11c] that they cite. The results that Theorem 5.3 uses, and their hypotheses, are as follows; each holds for 𝒞 of Lemma 6.1.
- *Setting.* [11], Setting 2.1 is Setting 1.1. A Ramsey age is assumed.
- *[12c], Definition 2.2.* 𝒞 is a G-invariant set of imaginaries, a union of finitely many orbits, with (UC1), (UC2), (UC3): Lemma 6.1.
- *[12c], Lemma 2.3.* Parts (1) to (4) use (UC1) to (UC3) and that 𝒞 has finitely many orbits. Part (5) uses (AD) of [11a], which holds for a Ramsey age by [11a], Lemma 2.3 (checked). Part (6) needs a G-invariant linear order on 𝒞; here < restricted to 𝒞 is one.
- *[12c], Lemmas 2.6, 2.7, 3.2, 3.4, 3.5.* They use Lemma 2.3 and (UC1); no further hypothesis.
- *[12c], Lemma 4.2 (twin rules) and Lemma 5.1 (fixed point).* They use that G_{S ∪ {z}} and G_S are extremely amenable, for finite S ⊆ 𝒞 and z ∈ 𝒞. Here S ∪ {z} ⊆ A, and `thm:kpt` gives this directly.
- *[12c], Lemmas 4.4 to 4.7 and Theorem 5.2.* They use the lemmas above; no further hypothesis.
- *[11c], Lemma 3.2 (2) and Corollary 3.6* (checked). Corollary 3.6 needs (D1), which follows from (AD) by [11a], Lemma 2.5 (checked).

No step uses that the elements of 𝒞 are not points, or that A has no algebraicity; [12c-c], Sections 0 and 5, confirm that no algebraicity is not used. Under EI and an invariant order, (AD) also follows without the Ramsey property: an imaginary with a finite orbit over a finite set Y of points is coded by a closed tuple, whose entries then lie in acl(Y) = dcl(Y).

**Remark 6.6 (which hypotheses are needed).** By Corollary 5.7 (2), EI_d is necessary for "W = Ŵ^cl for every W" at level d, with or without the Ramsey property. The Ramsey property cannot be dropped from Theorem 6.2: B[k] with B = A_1 has algebraicity and EI_2, and W ≠ Ŵ^cl for some W at d = 2 (Proposition 7.4). Whether the unary coding set can be dropped is open (Section 8). Ord_2⁺ shows that a unary closure on points is not needed (Proposition 7.2 (4)).
