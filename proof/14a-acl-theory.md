# 14a. Algebraically closed tuples and local coefficients: theory

This report studies a question of the author of `experiment.tex` ("the note"): *for atoms with algebraicity, should we always work with algebraically closed tuples and take local coefficients that way?* The atoms are the points of the structure A.

**Sources.** Labels such as `defn:local-coefficients` are labels of the note. [11] = `proof/11-imaginaries.md` and [12] = `proof/12-sorts.md` (syntheses). [11a] = `proof/11a-imaginaries-d1.md`: Definition 1.4 (the imaginary local closure W^eq), Lemmas 1.6, 1.7, 2.3, 2.5, Propositions 1.8, 4.7; checked in `proof/11a-imaginaries-d1-check.md`. [11b] = `proof/11b-imaginaries-main-step.md` and its check [11b-c]. [11c] = `proof/11c-imaginaries-reconstruction.md` (Lemma 3.2, Corollary 3.6; checked). [12c] = `proof/12c-sorts-closures.md`: Definition 2.2 (unary coding set), Theorem 5.3, Propositions 6.1, 6.2, 7.1, Corollary 6.3; checked in [12c-c] = `proof/12c-sorts-closures-check1.md`. [KPT] = A. S. Kechris, V. G. Pestov, S. Todorcevic, *Fraïssé limits, Ramsey theory, and topological dynamics of automorphism groups*, GAFA 2005; text in the scratchpad, `dl/kpt/kpt.txt`. [Bod12] is as in the note.

**Status words.** PROVED: a complete argument is in this file. CITED: the statement is at the given place of a source or of a checked report, and I read it there. COMPUTED: a program checked a finite statement (command and output in Section 9). FALSE: refuted, with the counterexample. OPEN: not known.

**Status of this file.** Finished (first run). Nobody has checked this file. I wrote one new program, `experiments/local-coefficients/examples/acl14a_h9_grid.rs`, and I edited no other file.

---

## 0. Claims

**Short answer.** Yes, with all closed sub-configurations: take local coefficients at every closed set B ⊆ dcl(a), that is, along all G-maps from orbits of d-tuples to orbits of closed tuples. This closure Ŵ^cl lies between W^eq and Ŵ, equals Ŵ exactly when the algebraicity is not essential, and equals W for every W at level d if and only if A eliminates imaginaries up to length d and W = W^eq. A Ramsey age, EI and a unary coding set give W = Ŵ^cl at every level; this contains `cor:ramsey-main`. Without EI (CE, the grid G2, Ord_2) imaginaries are needed. The open case is a Ramsey age with EI and no unary coding set.

| # | claim | status | place |
|---|---|---|---|
| 1 | (H1) acl(X) = dcl(X) for finite X; dcl(X) is finite; dcl is a closure operator with G_{dcl(X)} = G_X | PROVED | Lemma 1.4 |
| 2 | A G-map p : O → Q between orbits of tuples has p(a) ⊆ dcl(a); a ↦ dcl(a) is a bijective G-map onto a closed orbit; every G-map from an orbit to itself is the identity | PROVED | Lemma 1.5 |
| 3 | (H2 a) J^cl_d(Q) is J_d(Q); Ŵ^cl is the real part W^re of W^eq (orbits of arbitrary tuples give no new condition) | PROVED | Prop. 2.3 |
| 4 | (H2 b) W ⊆ W^eq ⊆ Ŵ^cl ⊆ Ŵ | PROVED | Prop. 2.4 |
| 5 | (H2 c) Ŵ^cl = Ŵ if A has no essential algebraicity, in particular no algebraicity | PROVED | Prop. 2.5 |
| 6 | Variant (closures of sub-tuples only): Ŵ^cl ⊆ Ŵ^var ⊆ Ŵ, with Ŵ^var = Ŵ^cl if every closed subset of dcl(a) is the closure of a sub-tuple of a | PROVED | Prop. 2.8 (1), (2) |
| 7 | "The variant gives the same closure" | FALSE (CE⁺ at d = 1; G2 at d = 2) | Prop. 2.8 (3), (4) |
| 8 | (H3) Lin_F binom(A, d) ≅ ⊕_{Q̄} F^{P_d(Q̄)} ⊗ Lin_F Q̄ over the closed orbits Q̄ | PROVED | Prop. 3.1 |
| 9 | (H9, general form) if Y' ⊆ dcl(Y), \|Y\| = \|Y'\| and some point of Y' \ Y is not in dcl(Y ∩ Y'), then the span W of the orbit of y − y' has W = Ŵ^cl ≠ Ŵ | PROVED; COMPUTED (grid, d = 2) | Thm. 4.1, Sec. 9 |
| 10 | (H9, corrected) essential algebraicity gives W = Ŵ^cl ≠ Ŵ for some W at every level d ≥ n (n = least size of a set X with dcl(X) ≠ X ∪ dcl(∅)) | PROVED | Cor. 4.3 |
| 11 | (H9, as stated) "algebraicity gives W ≠ Ŵ for some W" | FALSE (Ord^c) | Rem. 4.4 (a), Prop. 7.2 (2) |
| 12 | In (H9), y and y' never lie in one orbit; only sets of entries matter | PROVED | Lemma 1.5 (3), Rem. 4.4 |
| 13 | Ŵ^cl = Ŵ for all d and W if and only if A has no essential algebraicity | PROVED | Rem. 4.4 (d) |
| 14 | (H4) in `paired`, W = {v : v(a) + v(a') = 0 for every pair} has W ≠ Ŵ and W = Ŵ^cl | PROVED; COMPUTED | Ex. 4.5, Sec. 9 |
| 15 | (H5) EI_d ⟺ least closed supports up to length d; under no algebraicity ⟺ least supports up to length d; ⟺ every invariant equivalence relation on an orbit of tuples is the kernel of a G-map to an orbit of tuples; EI ⟺ every open subgroup is G_Y, Y ⊆ A finite | PROVED | Prop. 5.3 |
| 16 | (H5) EI_d gives W^eq = Ŵ^cl at level d | PROVED | Prop. 5.4 |
| 17 | Converse: if W^eq = Ŵ^cl for every W at level d, then EI_d (no Ramsey hypothesis) | PROVED (new) | Thm. 5.6 |
| 18 | Criterion: W = Ŵ^cl for every W at level d ⟺ EI_d and W = W^eq for every W at level d | PROVED | Cor. 5.7 (2) |
| 19 | No algebraicity: W = Ŵ for every W at level d implies least supports up to length d (the note proves this for d ≤ 1) | PROVED (new) | Cor. 5.7 (3) |
| 20 | The four structures of `cor:four-structures` have least supports for all lengths | PROVED (rests on `cor:four-structures`) | Cor. 5.8 |
| 21 | EI and unary closure on points give a unary coding set of points (one orbit from each class of linked orbits) | PROVED | Lemma 6.1 |
| 22 | (H5) A Ramsey age, EI and a unary coding set give W = Ŵ^cl for every d, F and W | PROVED (from [12c] Thm. 5.3, checked; hypotheses checked in Rem. 6.5) | Thm. 6.2 |
| 23 | (H5) A Ramsey age, EI and dcl(X) = ∪_{x ∈ X} dcl(x) give W = Ŵ^cl for every d, F, W; this contains `cor:ramsey-main` | PROVED | Cors. 6.3, 6.4 |
| 24 | The example structures (B[k], Q[k], Ord^c, CE, CE⁺, G2, Ord_2, Ord_2⁺) satisfy the setting, with the stated groups, closures, Ramsey ages, EI or not, and unary coding sets | PROVED; Ramsey ages CITED ([KPT] Thm. 4.8, 6.5, 6.6, Lemma 6.7) | Lemma 7.1 |
| 25 | W = Ŵ^cl for all W in Q[k], B[k] (B Ramsey, no algebraicity, least supports), Ord^c, CE⁺, Ord_2⁺; W ≠ Ŵ for some W at every level d ≥ 1 there, except in Ord^c, where W = Ŵ always | PROVED | Prop. 7.2 |
| 26 | (H6) CE: Ŵ^cl = Ŵ ≠ W for some W at d = 1, and W = W^eq for all W | PROVED; W = W^eq CITED ([12c] Cor. 6.3, checked) | Prop. 7.3 (1) |
| 27 | (H7) G2 is homogeneous, has a Ramsey age, essential algebraicity with a non-unary closure, no EI; the row-sum subspace has W ≠ Ŵ^cl at d = 1; W = W^eq for all W at all d (rows and columns form a unary coding set) | PROVED; Ramsey age CITED | Lemma 7.1, Prop. 7.3 (2) |
| 28 | Ord_2: Ramsey age, non-unary closure, no EI; W ≠ Ŵ^cl at d = 1 for some W; W = W^eq for all W | PROVED | Prop. 7.3 (3) |
| 29 | Without the Ramsey property, EI_d is not enough: A_1[k] has algebraicity, EI_2, and W ≠ Ŵ^cl = W^eq for some W at d = 2 | PROVED (rests on `rmk:conj-false`) | Prop. 7.4 |
| 30 | (H8, as stated) "Ramsey + EI + non-unary closure" is the open case | needs a change: Ord_2⁺ is in this class and has W = Ŵ^cl for all W | Sec. 8.1 |
| 31 | Problem 8.1: a Ramsey age and EI give W = Ŵ^cl (open only without a unary coding set; equivalent to Conjecture 5.1 of [11] for EI structures) | OPEN | Sec. 8.1 |
| 32 | The C-relation with its nodes as points is a test case for Problem 8.1 (no unary coding set, non-unary closure; finite homogeneous language and EI not checked) | OPEN | Sec. 8.2 |
| 33 | Computations: grid at d = 2 (224 test sets over three fields, 2240 test sets over F_2 and F_3); `paired` at d = 1 (4848 instances) | COMPUTED | Sec. 9 |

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
- (f) **Ord_2** and **Ord_2⁺**. The universe of Ord_2 is the set of the 2-sets {r < s} of rationals; the universe of Ord_2⁺ is Q ⊔ (the 2-sets). In both, the relations are one binary relation for each orbit of Aut(Q, <) on pairs of distinct points (finitely many), and the linear order in which we compare r as the sequence (r) and {r < s} as the sequence (r, s), lexicographically, a proper prefix first. Ord_2⁺ has one more relation, the unary relation Q of the rationals; without it, a rational and a 2-set would be isomorphic one-point substructures. G is Aut(Q, <) in both cases. For a finite set X, let Y_X be the set of the rationals that are points of X or entries of 2-sets in X. In Ord_2, dcl(X) is the set of the 2-subsets of Y_X. In Ord_2⁺, dcl(X) = Y_X ∪ (the 2-subsets of Y_X).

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

Corollary 4.3 gives the converse: under essential algebraicity, Ŵ^cl ≠ Ŵ for some W.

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

(4) The closure of (x, y) ∈ O is the set {x, κ(x, y), κ'(x, y), y} with κ'(x, y) = (r(y), s(x)). The single points are closed (Example 1.3 (c)). By Lemma 1.5 (1), κ is a G-map from O onto the closed orbit Q_1 of the points (G is transitive on the points). It is not of the form a ↦ dcl(a ∘ ι): the closures of the sub-tuples of (x, y) are ∅, {x}, {y} and the 4-set. Every w ∈ W has κ_*(w) = 0. So the component (O, κ) of E^cl_{Q_1} is 0, and every v ∈ Ŵ^cl satisfies κ_*(v) = 0. Every v ∈ Ŵ^cl also vanishes outside O: for an orbit O'' ≠ O of length 2, the component (O'', a ↦ dcl(a)) of E^cl at the closed orbit Q̄_{O''} is 0 for W. So Ŵ^cl ⊆ W, and W = Ŵ^cl. Now let x, y, y' be points with (x, y), (x, y') ∈ O and s(y) ≠ s(y'), and let u = (x, y) − (x, y'). Then u ∉ W, since κ_*(u)((r(x), s(y))) = 1. We show u ∈ Ŵ^var. The vector u vanishes outside O, and Σ u = 0. Let a = (x, y). The closed orbits with variant conditions that meet O are Q_0, Q_1 (via the two maps a ↦ x and a ↦ y), and the orbit Q_4 of the closures of the tuples of O; the map a ↦ dcl(a) from O to Q_4 is injective (Lemma 1.5 (2)). Only orbits O'' ≠ O map to the other closed orbits, and u vanishes on them. For the components that come from O'' ≠ O, both u and every w ∈ W give 0. So it is enough to show that the components that come from O lie in the projections of E^var. (i) Q_0: the component is Σ u = 0. (ii) Q_4: the component of w at dcl(a') is w(a'). Let a', a'' ∈ O with κ(a') = κ(a'') and a' ≠ a''. Then a' − a'' ∈ W. So E^var_{Q_4} contains the vector with 1 at (O, dcl) and 0 at the other components. (iii) Q_1: the components are the sums Σ_{a' : a'_1 = z} w(a') and Σ_{a' : a'_2 = z} w(a') at a point z. The vector (x_1, y_1) − (x_1, y_2) with (x_1, y_1), (x_1, y_2) ∈ O, κ(x_1, y_1) = κ(x_1, y_2) (so s(y_1) = s(y_2) and r(y_1) ≠ r(y_2)) lies in W. At z = y_1 it gives the components (0, 1), and z = x_1 gives (0, 0). The vector (x_1, y_1) − (x_2, y_1) with r(x_1) = r(x_2), s(x_1) ≠ s(x_2) lies in W and gives (1, 0) at z = x_1. So E^var_{Q_1} contains every vector that is 0 at the components of the orbits O'' ≠ O. Hence u ∈ Ŵ^var. ∎

**Remark 2.9 (closed sub-tuples are not enough either).** Another reading of the question keeps the local coefficients of the note, but only at the sub-tuples a ∘ ι that are closed. These are fewer conditions than those of Ŵ, so the resulting closure contains Ŵ. In `paired` at d = 1, the only closed sub-tuple of a point is (). For W = {0}, the resulting closure is {v : Σ_L v = Σ_U v = 0}, which contains (q, 0) − (q', 0), while Ŵ = {0}. So one must take the closures of the sub-configurations, in fact all closed subsets of dcl(a), and not the closed sub-tuples.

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

**Theorem 4.1 (H9, general form).** Let y and y' be increasing tuples of the same length d, with sets of entries Y and Y'. Suppose that Y' ⊆ dcl(Y) and that some point of Y' \ Y is not in dcl(Y ∩ Y'). Let O and O' be the orbits of y and y', and let W ⊆ Lin_F binom(A, d) be the span of the vectors g(y) − g(y') with g ∈ G.
1. O ≠ O'. There is a G-map φ : O → O' with φ(y) = y', and W = { u − φ_*(u) : u ∈ Lin_F O }, where φ_*(u)(b) = Σ { u(a) : φ(a) = b }.
2. Let Δ be the set of the points of Y' \ Y that are not in dcl(Y ∩ Y'). There is g ∈ G_{Y ∩ Y'} with g(x) ∉ Y ∪ Y' for every x ∈ Δ. For every such g, the vector v = y − g(y') lies in Ŵ and not in W.
3. W = Ŵ^cl.

So W ≠ Ŵ, and the closed local coefficients repair this subspace.

*Proof. The vector v has, at every sub-tuple, the local coefficient of y − y' or of g(y − y'), because g fixes the common part Y ∩ Y'. But v is not a combination of such vectors, because g moves Δ.*

(1) By Lemma 1.5 (1), there is a G-map φ : O → O' with φ(y) = y'. Since Δ ≠ ∅, y' ≠ y. By Lemma 1.5 (3), y' ∉ O, so O ≠ O'. We have g(y) − g(y') = g(y) − φ(g(y)), and these vectors span { u − φ_*(u) : u ∈ Lin_F O }.

(2) *Existence of g.* Let H = G_{Y ∩ Y'}. For x ∈ Δ, the H-orbit of x is infinite (Lemma 1.4 (1)), so the stabiliser H_x of x in H has infinite index. For x ∈ Δ and t ∈ Y ∪ Y', the set of the h ∈ H with h(x) = t is empty or a left coset of H_x. By Lemma 5.5, these finitely many cosets do not cover H. An element g of H outside them has the required property.

*Three facts.* Let Γ = (Y' \ Y) ∩ dcl(Y ∩ Y'). The element g fixes Y ∩ Y' and Γ pointwise, so g(Y') = (Y ∩ Y') ∪ Γ ∪ g(Δ), and g(Y') \ Y = Γ ∪ g(Δ) = g(Y' \ Y).
- (i) Y ∩ g(Y') = Y ∩ Y', since Γ and g(Δ) miss Y.
- (ii) Y \ Y' misses Y' and g(Y'), by (i).
- (iii) g(Y') \ Y = g(Y' \ Y) misses g(Y).
- (iv) g(Y') ≠ Y', since g(x) ∉ Y' for x ∈ Δ ≠ ∅.

*v ∉ W.* The restriction of v to O is y. If v ∈ W, then v = y − φ_*(y) = y − y' by (1), so g(y') = y'. This contradicts (iv).

*v ∈ Ŵ.* Let w_1 = y − y' and w_2 = g(w_1) = g(y) − g(y'). Both lie in W. Let Q be an orbit of length m ≤ d, let b ∈ Q, and let (O'', ι) ∈ I_d(Q). The component v_{O'', ι}(b) is [y ∘ ι = b] if O'' = O, it is −[g(y') ∘ ι = b] if O'' = O', and it is 0 otherwise. Here [P] is 1 if P holds and 0 otherwise. Since the tuples are increasing, y ∘ ι = b for some ι if and only if b ⊆ Y, and then ι is unique; the same holds for y', g(y) and g(y').
- *b ⊆ Y ∩ Y'.* The element g fixes b pointwise. So g(y') ∘ ι = b if and only if y' ∘ ι = g^(-1)(b) = b. Hence v|_Q(b) = w_1|_Q(b).
- *b ⊆ Y and b ⊄ Y'.* Then b meets Y \ Y', so b ⊄ g(Y') by (ii). The O'-components of v and of w_1 at b are 0, and the O-components agree. Hence v|_Q(b) = w_1|_Q(b).
- *b ⊄ Y and b ⊆ g(Y').* Then b meets g(Y') \ Y, so b ⊄ g(Y) by (iii). The O-components of v and of w_2 at b are 0, and the O'-components agree. Hence v|_Q(b) = w_2|_Q(b).
- *b ⊄ Y and b ⊄ g(Y').* Then v|_Q(b) = 0.

In each case v|_Q(b) ∈ E_Q. So v ∈ Ŵ.

(3) By Proposition 2.4, W ⊆ Ŵ^cl. Let v ∈ Ŵ^cl. First, v vanishes outside O ∪ O'. Indeed, let O'' be another orbit of length d, and let ψ'' : O'' → Q̄_{O''} be the bijective G-map a ↦ dcl(a) (Lemma 1.5 (2)). The pair (O'', ψ'') lies in J_d(Q̄_{O''}), and its component is 0 for every w ∈ W. So v(a) = 0 for a ∈ O''. Next, let ψ : O' → Q̄_{O'} be the map b' ↦ dcl(b'). The pairs (O, ψ ∘ φ) and (O', ψ) are two distinct elements of J_d(Q̄_{O'}). For w = u − φ_*(u) ∈ W and b' ∈ O', the first component of w|^eq at ψ(b') is φ_*(u)(b'), and the second one is w(b') = −φ_*(u)(b'). So every vector of E^cl_{Q̄_{O'}} has opposite components at these two pairs. Hence v(b') = −φ_*(v|_O)(b') for every b' ∈ O', and v = v|_O − φ_*(v|_O) ∈ W. ∎

**Lemma 4.2 (adding a point).** Let U ⊆ A be finite, let x ∉ dcl(U), and let F_0 ⊆ A be finite. Then there is a point z ∉ F_0 with x ∉ dcl(U ∪ {z}).

*Proof. Otherwise one closure would contain infinitely many translates of x.* The group G_U has finitely many orbits on the infinite set A (`lem:finitely-many-orbits`), so it has an infinite orbit Ω. For h ∈ G_U, dcl(U ∪ {h(z)}) = h(dcl(U ∪ {z})). So the size N of dcl(U ∪ {z}) does not depend on z ∈ Ω. The G_U-orbit of x is infinite (Lemma 1.4 (1)). Choose h_0, …, h_N ∈ G_U with pairwise distinct points h_j(x). Suppose that x ∈ dcl(U ∪ {z}) for every z ∈ Ω \ F_0. Choose z ∈ Ω outside the finite set ∪_j h_j(F_0). Then h_j^(-1)(z) ∈ Ω \ F_0, so x ∈ dcl(U ∪ {h_j^(-1)(z)}), and h_j(x) ∈ dcl(U ∪ {z}) for every j. So dcl(U ∪ {z}) has more than N points. This is a contradiction. ∎

**Corollary 4.3 (H9, corrected).** Suppose that A has essential algebraicity, and let n be the least size of a finite set X with dcl(X) ≠ X ∪ K. Then n ≥ 1, and for every d ≥ n there is an equivariant subspace W ⊆ Lin_F binom(A, d) with W = Ŵ^cl ≠ Ŵ.

*Proof. We pad the minimal configuration with points that do not define x.* Let |Y_0| = n and x ∈ dcl(Y_0) \ (Y_0 ∪ K). Then n ≥ 1, since dcl(∅) = K. Let y_i ∈ Y_0 and U = Y_0 \ {y_i}. Since |U| < n, dcl(U) = U ∪ K, and x ∉ dcl(U). Apply Lemma 4.2 d − n times: there is a set Z of d − n points, disjoint from Y_0 ∪ {x}, with x ∉ dcl(U ∪ Z). Let Y = Y_0 ∪ Z and Y' = U ∪ {x} ∪ Z. Then |Y| = |Y'| = d, Y' ⊆ dcl(Y), Y ∩ Y' = U ∪ Z and Y' \ Y = {x}, with x ∉ dcl(Y ∩ Y'). Theorem 4.1 applies to the increasing tuples of Y and Y'. ∎

**Remark 4.4 (the limits of H9).**
- (a) *Algebraicity alone is not enough.* The hypothesis (H9) as stated by the main session, "if A has algebraicity, then W ≠ Ŵ for some d and W", is FALSE. The structure Ord^c has algebraicity, and W = Ŵ for every d and W (Proposition 7.2 (2)). The correct hypothesis is essential algebraicity.
- (b) *The case where y and y' lie in one orbit* cannot occur: this is Lemma 1.5 (3).
- (c) *Positions.* Only sets of entries matter in the proof, because all tuples are increasing, and an increasing tuple b is a sub-tuple of y for at most one ι.
- (d) *Exact limit.* By Proposition 2.5 and Corollary 4.3, Ŵ^cl = Ŵ for every d and every W if and only if A has no essential algebraicity. For d < n, Corollary 4.3 says nothing.

**Example 4.5 (H4).** In `paired`, take y = ((q, 0)) and y' = ((q, 1)). Then Y ∩ Y' = ∅ and (q, 1) ∉ dcl(∅) = ∅. The map φ sends (q', 0) to (q', 1), and

  W = { v ∈ Lin_F binom(A, 1) : v(q', 0) + v(q', 1) = 0 for every q' ∈ Q },

since every point lies in L ∪ U. By Theorem 4.1, W ≠ Ŵ and W = Ŵ^cl. A vector of Ŵ \ W is (q, 0) − (q', 1) with q' ≠ q. This proves (H4). Direct check: E_{Q_0} = {(s, −s)} and E_L = E_U = F, so Ŵ is the set of the vectors with sum 0; and E^cl_{Q_P} = {(s, −s)} (Example 2.2), so Ŵ^cl = W.

**Example 4.6 (the grid).** In G2, take points x_1, x_2 with r(x_1) < r(x_2) and s(x_1) < s(x_2), y = (x_1, x_2), x = (r(x_1), s(x_2)) and y' = (x_1, x). Then Y ∩ Y' = {x_1}, Y' \ Y = {x}, and x ∉ dcl({x_1}) = {x_1}. Theorem 4.1 applies at d = 2: W is spanned by the translates of (x_1, x_2) − (x_1, x), and v = (x_1, x_2) − (x_1, x') with x' = (r(x_1), c'), s(x_1) < c' ≠ s(x_2), lies in Ŵ \ W. Section 9 confirms W = Ŵ^cl ≠ Ŵ on all test sets with at most 4 points over F_2, F_3 and F_5, and with at most 5 points over F_2 and F_3.

---

## 5. Elimination of imaginaries (H5, first part)

**Definition 5.1 (coding, EI, least closed supports).**
1. An imaginary e ([11a], Definition 1.2) is *coded* by a finite set Y ⊆ A if G_e = G_Y. A has *elimination of imaginaries* (EI) if every imaginary is coded by a finite set of points. A has *EI up to length d* (EI_d) if this holds for the imaginaries of the imaginary orbits O/~ with O an orbit of tuples of length at most d (in A^m, m ≤ d, as in `defn:least-supports`).
2. Let C be a class of an invariant equivalence relation on an orbit of tuples, as in `defn:least-supports`. A *least closed support* of C is a closed set Y that supports C such that Y ⊆ T for every closed set T that supports C. A has *least closed supports* (up to length d) if every such class (for tuples of length at most d) has a least closed support.

Since G preserves <, the setwise stabiliser of a finite set of points is its pointwise stabiliser. So "coded by a finite set" means "interdefinable with a finite set" and also "interdefinable with a tuple". EI is therefore the usual elimination of imaginaries for the ω-categorical structure A. A finite set T supports C if and only if dcl(T) supports C, since G_T = G_{dcl(T)} (Lemma 1.4 (3)).

**Example 5.2.** Ord has EI: an open subgroup of Aut(Q, <) is Aut(Q/Y) for a finite Y ([12c], proof of Proposition 6.2, "Fact F"). So Q[k], Ord^c, Ord_2⁺ have EI, since their groups are Aut(Q, <) acting on sets that contain a copy of Q. CE has no EI: it has no algebraicity and no least supports up to length 1 ([11a], Proposition 4.7 (1), checked; the argument of `eg:least-supports` (2)), so Proposition 5.3 (2) applies. G2 has no EI: the stabiliser of a row r is Aut(Q/{r}) × Aut(Q, <), and a finite non-empty set of points has a stabiliser Aut(Q/R_0) × Aut(Q/S_0) with S_0 ≠ ∅.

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

*Proof.* (1) is Proposition 5.4 and Theorem 5.6. (2) Suppose that W = Ŵ^cl for every W. Since W ⊆ W^eq ⊆ Ŵ^cl (Proposition 2.4), W = W^eq and W^eq = Ŵ^cl for every W, and (1) gives EI_d. Conversely, EI_d and (1) give W^eq = Ŵ^cl, so W = W^eq = Ŵ^cl. (3) By Proposition 2.5, Ŵ = Ŵ^cl. So (2) gives EI_d, and Proposition 5.3 (2) gives least supports up to length d. ∎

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

*Example.* In `paired`, G_{(q, 0)} = G_{(q, 1)}, so the orbits L and U are linked, and 𝒞 = L is a unary coding set: (UC1) holds since every open subgroup of Aut(Q, <) is Aut(Q/Y) for a finite Y, (UC2) since dcl(Z) = Z ∪ {partners}, and (UC3) since two lower points never define each other. The whole set A = L ∪ U fails (UC3).

**Theorem 6.2 (H5: Ramsey and EI).** Suppose that the age of A is a Ramsey class, that A has EI, and that A has a unary coding set. Then W = Ŵ^cl for every d ≥ 0, every field F and every equivariant subspace W ⊆ Lin_F binom(A, d).

*Proof. Theorem 5.3 of [12c] gives W = W^eq, and EI gives W^eq = Ŵ^cl.* By [12c], Theorem 5.3 (2) (checked in [12c-c], Section 5), W = W^eq. EI gives EI_d for every d, and Proposition 5.4 gives W^eq = Ŵ^cl. ∎

**Corollary 6.3 (Ramsey, EI and unary closure).** Suppose that the age of A is a Ramsey class, that A has EI, and that dcl(X) = ∪_{x ∈ X} dcl(x) for every non-empty finite X ⊆ A. Then W = Ŵ^cl for every d, every field F and every equivariant W ⊆ Lin_F binom(A, d).

*Proof.* Lemma 6.1 and Theorem 6.2. ∎

**Corollary 6.4 (`cor:ramsey-main` is a special case).** Suppose that the age of A is a Ramsey class, that A has no algebraicity and that A has least supports. Then W = Ŵ for every d, F and W.

*Proof.* By Proposition 5.3 (2), A has EI. Since dcl(X) = X, the closure is unary. By Corollary 6.3, W = Ŵ^cl, and Ŵ^cl = Ŵ by Proposition 2.5. ∎

Corollary 6.4 also holds if A has least supports and its only algebraicity comes from points that G fixes (no essential algebraicity). Indeed, then dcl(T) = T ∪ K for every finite T; so for a least support S of a class, S ∪ K is a least closed support, and A has EI (Proposition 5.3 (1)). Also dcl(X) = X ∪ K is unary for non-empty X, and Ŵ^cl = Ŵ (Proposition 2.5). For example, this applies to Ord^c.

**Remark 6.5 (check of the hypotheses of [12c], Theorem 5.3, for a set 𝒞 of points).** I read the statements and proofs of [12c], Sections 2 to 5, and the parts of [11a] and [11c] that they cite. The results that Theorem 5.3 uses, and their hypotheses, are as follows; each holds for 𝒞 of Lemma 6.1.
- *Setting.* [11], Setting 2.1 is Setting 1.1. A Ramsey age is assumed.
- *[12c], Definition 2.2.* 𝒞 is a G-invariant set of imaginaries, a union of finitely many orbits, with (UC1), (UC2), (UC3): Lemma 6.1.
- *[12c], Lemma 2.3.* Parts (1) to (4) use (UC1) to (UC3) and that 𝒞 has finitely many orbits. Part (5) uses (AD) of [11a], which holds for a Ramsey age by [11a], Lemma 2.3 (checked). Part (6) needs a G-invariant linear order on 𝒞; here < restricted to 𝒞 is one.
- *[12c], Lemmas 2.6, 2.7, 3.2, 3.4, 3.5.* They use Lemma 2.3 and (UC1); no further hypothesis.
- *[12c], Lemma 4.2 (twin rules) and Lemma 5.1 (fixed point).* They use that G_{S ∪ {z}} and G_S are extremely amenable, for finite S ⊆ 𝒞 and z ∈ 𝒞. Here S ∪ {z} ⊆ A, and `thm:kpt` gives this directly.
- *[12c], Lemmas 4.4 to 4.7 and Theorem 5.2.* They use the lemmas above; no further hypothesis.
- *[11c], Lemma 3.2 (2) and Corollary 3.6* (checked). Corollary 3.6 needs (D1), which follows from (AD) by [11a], Lemma 2.5 (checked).

No step uses that the elements of 𝒞 are not points, or that A has no algebraicity; [12c-c], Sections 0 and 5, confirm that no algebraicity is not used. Under EI and an invariant order, (AD) also follows without the Ramsey property: a finite set of imaginaries has the stabiliser G_Y of a finite set Y of points, and an imaginary with a finite G_Y-orbit is coded by a tuple whose entries have finite G_Y-orbits, so they lie in acl(Y) = dcl(Y) (Lemma 1.4 (1)).

**Remark 6.6 (which hypotheses are needed).** By Corollary 5.7 (2), EI_d is necessary for "W = Ŵ^cl for every W" at level d, with or without the Ramsey property. The Ramsey property cannot be dropped from Theorem 6.2: B[k] with B = A_1 has algebraicity and EI_2, and W ≠ Ŵ^cl for some W at d = 2 (Proposition 7.4). Whether the unary coding set can be dropped is open (Section 8). Ord_2⁺ shows that a unary closure on points is not needed (Proposition 7.2 (4)).

---

## 7. Examples with algebraicity (H4, H6, H7)

**Lemma 7.1 (the example structures).**
1. Each structure of Definition 1.6 satisfies Setting 1.1, its automorphism group is the group G given there, and its closure dcl is the one given there.
2. The ages of Q[k], Ord^c, CE, CE⁺, G2, Ord_2 and Ord_2⁺ are Ramsey classes. The age of B[k] is a Ramsey class if and only if the age of B is one.
3. Q[k], Ord^c, CE⁺ and Ord_2⁺ have EI. B[k] has EI if and only if B has least supports. CE, G2 and Ord_2 do not have EI.
4. Each structure has a unary coding set ([12c], Definition 2.2): (a) the set 𝒞 of Lemma 6.1 for Q[k], Ord^c, CE⁺, and for B[k] if B has least supports; (b) the rationals Q, as points, for Ord_2⁺; (c) the rationals Q, as imaginaries, for Ord_2; (d) the rows and the columns for G2; (e) the classes and the points for CE ([12c], Corollary 6.3, checked).

*Proof. For each structure we show that G consists of automorphisms, that every automorphism lies in G, and that every isomorphism between finite substructures is the restriction of an element of G. The Ramsey property then follows from extreme amenability by [KPT].*

*Common facts.* In each case the stabiliser in G of a finite set of points contains the stabiliser of a finite set of points of the underlying structure (Q, Q², B or CE), and conversely. So the topology of `conv:topology` on G is the topology of the underlying group. For a homogeneous structure with a linear order among its relations, the age is a Ramsey class if and only if the automorphism group is extremely amenable: this is [KPT], Theorem 4.8 (CITED, `dl/kpt/kpt.txt`, lines 1109 to 1113), with the translation between the Ramsey property of [KPT] and `defn:ramsey-class` that the proof of `thm:kpt` gives. Aut(Q, <) is extremely amenable ([KPT], Theorem 6.5), so is Aut(CE) ([KPT], Theorem 6.6), and so is a finite product of extremely amenable groups ([KPT], Lemma 6.7 (iii)); I read these statements in `dl/kpt/kpt.txt`, lines 1318 to 1375. Finally, dcl(X) is the set of the fixed points of G_X, so the closures follow from the descriptions of G.

*(a) B[k].* Every element of G preserves the relations. Let σ be an automorphism. It preserves E and each P_i, so σ(b, i) = (g(b), i) for a bijection g of B. It preserves each R', so g preserves each relation of B, and g ∈ Aut(B). Let φ : X → X' be an isomorphism between finite substructures. Since φ preserves E in both directions, ψ(π(x)) = π(φ(x)) defines an injective map ψ on π(X). It preserves the relations of B in both directions, since φ preserves the relations R'. By homogeneity of B, ψ extends to some g ∈ Aut(B). Since φ preserves each P_i, the map (b, i) ↦ (g(b), i) extends φ. The fixed points of G_X are the points (b, i) with b ∈ dcl_B(π(X)) = π(X). If the age of B is a Ramsey class, Aut(B) is extremely amenable (`thm:kpt`), hence so is G ≅ Aut(B), and conversely.

*(b) Q[k]* is Ord[k], and Ord has a Ramsey age (`eg:ramsey-class` (1)).

*(c) Ord^c.* An automorphism fixes c and preserves the order on Q. A finite partial isomorphism maps c to c (if c is in its domain) and is order-preserving on the rest; it extends to an element of Aut(Q, <).

*(d) CE and CE⁺.* CE is the Fraïssé limit of the convexly ordered finite equivalence relations, so it is homogeneous ([KPT], Section 6, before Theorem 6.6; CITED, `dl/kpt/kpt.txt`, lines 1328 to 1340). It has no algebraicity ([11a], Proposition 4.7 (1), checked), and its age is a Ramsey class by [KPT], Theorems 6.6 and 4.8. For CE⁺: every element of G preserves the relations. An automorphism σ preserves the class points and the relations M and E, so it induces an order-preserving bijection f of the class points and maps the members of the class r onto the members of the class f(r), preserving their order; so σ ∈ G. Let φ : X → X' be an isomorphism between finite substructures. For a point x let κ(x) = r if x = [r] or x = (r, s). Two points of X have the same κ if and only if they are equal or related by E or by M. So κ(x) ↦ κ(φ(x)) is a well-defined injective map. It preserves the order, since points of different classes are ordered as their classes. Extend it to f ∈ Aut(Q, <). For each class r of X, extend the order-preserving map of the second coordinates of the members of X in the class r to g_r ∈ Aut(Q, <), and put g_r = id for the other classes. Then (r, s) ↦ (f(r), g_r(s)), [r] ↦ [f(r)] extends φ. The group is Aut(CE), with the same topology.

*(e) G2.* An automorphism preserves R and C, so it permutes the rows and the columns; it preserves <_1 and <_2, so it has the form (r, s) ↦ (f(r), h(s)) with f, h ∈ Aut(Q, <). A finite partial isomorphism induces partial maps on the rows and on the columns; they are well defined and injective by R and C, and order-preserving by <_1 and <_2. Extend them to f and h. The group is Aut(Q, <)², which is extremely amenable.

*(f) Ord_2 and Ord_2⁺.* The relations are unions of G-orbits, so G consists of automorphisms. The orbit of a pair of points (x, x') determines the order type of the rationals involved in x and x', and which of them coincide. In Ord_2⁺, an isomorphism between finite substructures maps rationals to rationals, by the unary relation. Let φ : X → X' be an isomorphism between finite substructures. For a rational r involved in a point x of X (as the point r, or as an entry of the 2-set x), let ψ(r) be the corresponding rational of φ(x). This does not depend on x: if r is involved in x and in x'', the orbit of (x, x'') records this coincidence, and φ preserves it. For the same reason ψ is injective and order-preserving. Extend ψ to f ∈ Aut(Q, <). Then f induces an element of G that extends φ. Conversely, let σ be an automorphism. In Ord_2⁺, the orbit of a pair says whether its points are rationals, so σ maps rationals to rationals, and it preserves their order. The orbits record "r is the smaller (or larger) entry of x", so σ({r, s}) = {σ(r), σ(s)}, and σ ∈ G. In Ord_2, define f(r) as the smaller entry of σ({r, s}) for any s > r. The relation "same smaller entry" is an orbit, so f(r) does not depend on s; the relations "the smaller entry of x is the larger entry of x''" and the order relations between entries are orbits too, so f is a well-defined order-preserving bijection of Q, and σ is induced by f. The group is Aut(Q, <) in both cases, with the same topology.

(3) An open subgroup of Aut(Q, <) is Aut(Q/Y) for a finite Y ([12c], proof of Proposition 6.2, "Fact F", from Proposition 6.1 for Ord; checked). In Q[k], Ord^c and Ord_2⁺, Aut(Q/Y) is the stabiliser of the points (y, 0), or y, for y ∈ Y. For CE⁺: by [12c], Proposition 6.2 (checked) for B = Ord and d = 1, every open subgroup of Aut(CE) is G_Y for a finite set Y of classes and points of CE; these are points of CE⁺. For B[k]: G ≅ Aut(B), and the stabiliser of a finite set Z of points is Aut(B)_{π(Z)}. So B[k] has EI if and only if every open subgroup of Aut(B) is Aut(B)_Y for a finite Y ⊆ B, that is, if and only if B has least supports ([12c], Proposition 6.1 and the remark after it, checked; B has no algebraicity). For CE and G2, see Example 5.2. For Ord_2: the left-entry map {r < s} ↦ r is a G-map onto Q, so a rational r is an imaginary of Ord_2 with G_r = Aut(Q/{r}). A finite non-empty set X of 2-sets has G_X = Aut(Q/Y_X) with |Y_X| ≥ 2, and Aut(Q/Y) has exactly the fixed points Y. So r has no code.

(4) (a) These structures have EI by (3), and their closures are unary: dcl(X) = π(X) × [k], X ∪ {c} and X ∪ {[r] : (r, s) ∈ X} are unions of the closures of the points of X, for X ≠ ∅. Apply Lemma 6.1. (b), (c) Let 𝒞 = Q. (UC1) is Fact F. (UC2) and (UC3): a finite set Z of rationals defines a rational x only if x ∈ Z, since Aut(Q/Z) fixes exactly Z. (d) Let H ⊆ Aut(Q, <)² be open. Then H ⊇ Aut(Q/R_0) × Aut(Q/S_0) for finite R_0, S_0 ⊆ Q. Let H_1 = {f : (f, 1) ∈ H}, H_2 = {h : (1, h) ∈ H}, and let P_1, P_2 be the projections of H. By Fact F, H_1 = Aut(Q/E_1) and P_1 = Aut(Q/E'_1) for finite sets E_1, E'_1. The group H_1 is normal in P_1. So every f ∈ P_1 satisfies Aut(Q/f(E_1)) = f Aut(Q/E_1) f^(-1) = Aut(Q/E_1), hence f(E_1) = E_1, and f fixes E_1 pointwise since it preserves <. So P_1 ⊆ H_1, and P_1 = H_1. In the same way P_2 = H_2. Hence H ⊆ P_1 × P_2 = H_1 × H_2 ⊆ H, and H = Aut(Q/E_1) × Aut(Q/E_2) is the stabiliser of the rows E_1 and the columns E_2. So (UC1) holds. A finite set of rows and columns defines a row r (or a column) only if it contains r, and G fixes no row and no column; this gives (UC2) and (UC3). (e) is [12c], Corollary 6.3, for CE = Ord_1[Q]. ∎

**Proposition 7.2 (structures with EI).**
1. In Q[k], in B[k] (for B with a Ramsey age, no algebraicity and least supports), in Ord^c, in CE⁺ and in Ord_2⁺, every equivariant W at every level d and over every field satisfies W = Ŵ^cl.
2. In Q[k], B[k], CE⁺ and Ord_2⁺, for every d ≥ 1 there is an equivariant W ⊆ Lin_F binom(A, d) with W ≠ Ŵ. In Ord^c, W = Ŵ for every d and W.
3. In `paired` = Q[2], W = Ŵ^cl for every W at every level; this contains (H4).
4. Ord_2⁺ has a Ramsey age, EI and a closure that is not unary: the 2-set {r < s} lies in dcl({r, s}), but not in dcl({r}) ∪ dcl({s}) = {r, s}. So it satisfies the hypotheses of Theorem 6.2, but not those of Corollary 6.3.
5. By Corollary 5.8, (1) applies to B[k] for each of the four structures B of `cor:four-structures`.

*Proof.* (1) Lemma 7.1 and Theorem 6.2. (2) These structures have essential algebraicity: (b, 1) ∈ dcl({(b, 0)}) in B[k] and Q[k]; [r] ∈ dcl({(r, s)}) in CE⁺; in Ord_2⁺, the rational r lies in dcl({{r, s}}). In all four structures K = ∅, so n = 1 in Corollary 4.3, which gives W at every level d ≥ 1. For Ord^c, use (1) and Proposition 2.5. (3) is (1) and Example 4.5. (4) Lemma 7.1. (5) is clear. ∎

**Proposition 7.3 (structures without EI: H6, H7).**
1. (H6) CE has no algebraicity, so Ŵ^cl = Ŵ. The subspace W of the vectors with sum 0 on every class of E (d = 1) satisfies W ≠ Ŵ. Every equivariant W at every level d satisfies W = W^eq.
2. (H7) G2 is homogeneous, its age is a Ramsey class, it has essential algebraicity with a closure that is not unary (for y, z in different rows and columns, (r(y), s(z)) ∈ dcl({y, z}) \ (dcl({y}) ∪ dcl({z}))), and it has no EI. The subspace W of the vectors with sum 0 on every row (d = 1) satisfies W ≠ Ŵ^cl = Ŵ. Every equivariant W at every level satisfies W = W^eq.
3. Ord_2 has a Ramsey age, a closure that is not unary, and no EI. The subspace W of the v with Σ_{s > r} v({r, s}) = 0 for every r (d = 1) satisfies W ≠ Ŵ^cl = Ŵ. Every equivariant W at every level satisfies W = W^eq.

So in these structures closed tuples do not suffice, and imaginaries do.

*Proof.* (1) No algebraicity is [11a], Proposition 4.7 (checked), so Ŵ^cl = Ŵ (Proposition 2.5). The three conditions of `rmk:counterexample-general` hold for CE and E: G is transitive on the points, E has infinitely many infinite classes, and automorphisms map classes to classes. So W ≠ Ŵ. W = W^eq is [12c], Corollary 6.3 (checked). (2) Lemma 7.1 and Example 5.2. W is equivariant, since G maps rows to rows. At d = 1, the closed subsets of dcl({x}) = {x} are ∅ and {x}, so Ŵ^cl = Ŵ = {v : Σ v ∈ E_{Q_0}, v(x) ∈ E_{Q_1}}. For x ≠ x' in one row, x − x' ∈ W, so E_{Q_1} = F. Every w ∈ W has Σ w = 0, so E_{Q_0} = 0. So Ŵ^cl is the set of the vectors with sum 0, and x − x' with x, x' in different rows lies in Ŵ^cl \ W. W = W^eq follows from [12c], Theorem 5.3, with the unary coding set of Lemma 7.1 (4) (d). (3) As in (2): dcl({x}) = {x} gives Ŵ^cl = Ŵ at d = 1; {r, s} − {r, t} ∈ W gives E_{Q_1} = F; Σ w = Σ_r Σ_{s > r} w({r, s}) = 0 gives E_{Q_0} = 0; and {r, s} − {r', s} with r ≠ r' (both smaller than s) lies in Ŵ^cl \ W. W = W^eq follows from [12c], Theorem 5.3, with 𝒞 = Q. ∎

**Proposition 7.4 (without the Ramsey property, EI_d is not enough).** Let B be as in Setting 1.1 with no algebraicity, let k ≥ 2, and let ε : binom(B, d) → binom(B[k], d) map (b_1, …, b_d) to ((b_1, 0), …, (b_d, 0)).
1. Let W ⊆ Lin_F binom(B, d) be an equivariant subspace, and let W' = ε_*(W). Then W' is equivariant, and ε_*(Ŵ) ⊆ (W')^cl, where (W')^cl denotes the closed local closure of W' in B[k]. So W ≠ Ŵ implies W' ≠ (W')^cl.
2. Let B = A_1 of `rmk:conj-false`. Then A_1[k] has algebraicity, it has EI_2, its age is not a Ramsey class, and some equivariant W' ⊆ Lin_F binom(A_1[k], 2) satisfies W' ≠ (W')^cl = (W')^eq.

*Proof. Closed sets of B[k] are unions of fibres, and they mirror the sub-tuples of B.* (1) G ≅ Aut(B) acts diagonally, so ε is an injective G-map, W' is equivariant, and ε_* is injective. By Lemma 7.1, the closed sets of B[k] are the sets Z × [k] with Z ⊆ B finite, and Z × [k] ↦ Z is a bijective G-map from the closed orbit of Z × [k] onto the orbit Q_Z of the tuple Z in B. Let O be an orbit of length d of B. A G-map from ε(O) to a closed orbit maps ε(a) to a closed subset of dcl(ε(a)) = a × [k] (Lemma 1.5 (1)), that is, to (a ∘ ι) × [k] for a unique ι. So these G-maps correspond to the pairs (O, ι) of I_d(Q_Z). For v ∈ Lin_F binom(B, d), the components of ε_*(v)|^cl at (a ∘ ι) × [k] along these maps are the components of v|_{Q_Z}(a ∘ ι), and the components along maps from orbits outside the image of ε vanish for ε_*(v) and for every w ∈ W'. Hence ε_*(v) ∈ (W')^cl for every v ∈ Ŵ. If v ∈ Ŵ \ W, then ε_*(v) ∈ (W')^cl \ W'.
(2) By `rmk:conj-false`, A_1 has no algebraicity and least supports up to length 2, and some W at d = 2 has W ≠ Ŵ. A_1[k] has (essential) algebraicity. The orbits of tuples of length at most 2 of A_1[k] map by bijective G-maps onto orbits of tuples of length at most 2 of A_1 (a pair in one fibre maps to a point). So every imaginary of A_1[k] at level 2 is an imaginary of A_1 at level 2; it has a code Y ⊆ A_1 (Proposition 5.3 (2)), and then Y × {0} codes it in A_1[k]. So A_1[k] has EI_2. The group Aut(A_1) is not extremely amenable (`rmk:ramsey-main` (2)), so the age of A_1[k] is not a Ramsey class (Lemma 7.1 (2), proof). Part (1) gives W' ≠ (W')^cl, and (W')^eq = (W')^cl by Proposition 5.4. ∎

---

## 8. Limits and open problems (H8)

**8.1 (H8) needs a change.** (H8) says: "a Ramsey age with EI and a non-unary closure: OPEN". By Proposition 7.2 (4), Ord_2⁺ has a Ramsey age, EI and a closure that is not unary, and W = Ŵ^cl for every W. So a non-unary closure on points is not an obstacle by itself. Theorem 6.2 needs some unary coding set, and its elements need not be all the points: in Ord_2⁺ the rationals suffice, because a 2-set defines its entries. The correct open case is the following.

**Problem 8.1 (OPEN).** Let the age of A be a Ramsey class, and let A have EI. Is W = Ŵ^cl for every d, every field F and every equivariant W ⊆ Lin_F binom(A, d)?

By Corollary 5.7 (2), Problem 8.1 is Conjecture 5.1 of [11] (W = W^eq for every Ramsey structure) for the structures with EI. By Theorem 6.2, it has a positive answer if A has a unary coding set. So the open case is: a Ramsey age, EI, and no unary coding set. By the proof of [12c], Proposition 7.1, there is no unary coding set if some orbit L of points is primitive (every invariant equivalence relation on L is equality or L × L) and some imaginary e, which G moves, is defined by two points x, y ∈ L but defines neither of them. Such an e is a "meet". This is the obstacle of [12c], Section 7, and of Problem 5.2 of [11]; with EI the meet is coded by real points.

**8.2 A candidate.** Let A_C = (L; C, <) be the convexly ordered binary branching C-relation ([11b], Section 4.2), and let N be the set of its nodes, the classes of "same meet" on the increasing pairs of leaves ([12], Section 1.3). Let T be a structure on L ∪ N that satisfies Setting 1.1 and has the automorphism group Aut(A_C), acting on L ∪ N. Then:
- the age of T is a Ramsey class: Aut(A_C) is extremely amenable, since the age of A_C is a Ramsey class ([11b], Section 4.2, citing [Bod12], Example 8.1.8; checked in [11b-c], Section 3.4), and [KPT], Theorem 4.8, applies to T;
- T has no unary coding set: the proof of [12c], Proposition 7.1, uses only the group and its action on leaves and nodes;
- the closure of T is not unary: the node of two leaves x < y lies in dcl({x, y}), and dcl({x}) = {x}.

I did not check that such a T exists with finitely many relations (a natural choice: the tree order, the linear order that puts every node between the leaves of its two sides, and a ternary relation for the meet), and I did not check that T has EI. If both hold, T is a test case for Problem 8.1. Its level 1 is probably decided by the results on A_C at level 2 ([12], rows 36 to 39), and its level 2 involves A_C at level 4; for A_C the first undecided level is 3 ([12], Section 0, item 7). I did not check these reductions.

**8.3 Without the Ramsey property.** Propositions 5.3, 5.4, Theorem 5.6 and Corollary 5.7 do not use the Ramsey property. So EI_d is necessary for "W = Ŵ^cl for every W at level d" in every structure of the setting. But EI_d is not sufficient without the Ramsey property: A_1[k] (Proposition 7.4) has algebraicity and EI_2, its age is not a Ramsey class, and W ≠ Ŵ^cl = W^eq for some W at d = 2. The failure comes from A_1, which has no algebraicity; neither closed tuples nor imaginaries repair it.

**8.4 Other open points.**
1. *Levels below n.* Corollary 4.3 gives a failure of Ŵ at every level d ≥ n. I did not study the levels d < n.
2. *One level at a time.* Theorem 6.2 assumes EI for all lengths, since [12c], Theorem 5.3, uses (UC1) for all open subgroups. Whether a Ramsey age, EI_d and a unary coding set suffice at level d is open. Under no algebraicity this is the open case of `conj:ramsey` (`rmk:ramsey-main` (1)). By Corollary 5.7 (3), least supports up to length d are at least necessary.
3. *Structures without EI.* In CE, G2 and Ord_2 the imaginaries are needed, and they suffice ([12c]). Without a unary coding set and without EI, the question is Problem 5.2 of [11].

---

## 9. Computations

The programs are in `experiments/local-coefficients/examples/`. All linear algebra is exact.

**C1 (Example 4.6, Theorem 4.1 at d = 2 in the grid).** Program `acl14a_h9_grid.rs`. The grid is the theory `Grid` of `examples/imaginaries_tests.rs` (copied, since examples are not a library): Q × Q with the lexicographic order, the rows and the order of the columns; its group is Aut(Q, <)², and its age is a Ramsey class (Lemma 7.1). The generator is y − y' with y = (x_1, x_2) and y' = (x_1, x), as in Example 4.6. For every isomorphism type S with at most the given number of points, the program computes W ∩ V_S by the complete search of the criterion of Evans (`OmegaSpan::add_joint_types`, exact for a Ramsey structure), Ŵ ∩ V_S by the local side of the note (`local_side`), and W' ∩ V_S from the explicit description of Theorem 4.1 (1) and (3): v vanishes outside O ∪ O', and v(b') + φ_*(v|_O)(b') = 0 for every b' ∈ O', also when the corner point of a pair of S lies outside S. It checks W ∩ V_S = W' ∩ V_S ⊆ Ŵ ∩ V_S.

Command: `RAYON_NUM_THREADS=2 timeout 900 ./target/release/examples/acl14a_h9_grid 4` (56 seconds). Output:

```text
isomorphism types of the grid with 1 points: 1
isomorphism types of the grid with 2 points: 4
isomorphism types of the grid with 3 points: 24
isomorphism types of the grid with 4 points: 196
| field | max |S| | instances | search incomplete | W = W' (explicit Ŵ^cl) | W ≠ W' | W' ⊄ Ŵ | W ≠ Ŵ |
|---|---|---|---|---|---|---|---|
| F_2 | 4 | 224 | 0 | 224 | 0 | 0 | 116 |
first S with W ∩ V_S ≠ Ŵ ∩ V_S: S = 3 points; R0 = []; R1 = [[0, 1], [2, 1], [0, 2]]: dim W ∩ V_S = 0, dim Ŵ ∩ V_S = 1
| F_3 | 4 | 224 | 0 | 224 | 0 | 0 | 116 |
(same first S)
| F_5 | 4 | 224 | 0 | 224 | 0 | 0 | 116 |
(same first S)
```

So on all 224 test sets with at most 4 points, over F_2, F_3 and F_5, W ∩ V_S is the space that Theorem 4.1 predicts, and it is strictly smaller than Ŵ ∩ V_S on 116 of them. The first S has three points in three rows with the columns in the order 0, 2, 1; the vector (0, 1) − (0, 2) lies in Ŵ, and not in W, since the corners (r(0), s(1)) and (r(0), s(2)) differ.

**C1' (the same with at most 5 points).** Command: `RAYON_NUM_THREADS=2 timeout 3000 ./target/release/examples/acl14a_h9_grid 5`. The runs over F_2 and F_3 took about 12 minutes each; their output lines are

```text
| F_2 | 5 | 2240 | 0 | 2240 | 0 | 0 | 1718 |
| F_3 | 5 | 2240 | 0 | 2240 | 0 | 0 | 1718 |
```

The run over F_5 did not finish before I wrote this file.

So over F_2 and F_3, on all 2240 test sets with at most 5 points (2016 of them with 5 points), W ∩ V_S = W' ∩ V_S ⊆ Ŵ ∩ V_S, and W ∩ V_S ≠ Ŵ ∩ V_S on 1718 of them.

**C2 (Example 4.5 and Proposition 7.2 (3), `paired` at d = 1).** Program `check11a_paired_d1.rs` (written for the check of [11a]). It computes, for every generator up to a scalar with at most k points and every S with at most s points, W ∩ V_S by the criterion of Evans, Ŵ ∩ V_S by the local side, and W^eq ∩ V_S from the coupled conditions at the pairs and at the one-point sort. In `paired`, W^eq = Ŵ^cl (Proposition 5.4, EI), and these conditions are those of Example 2.2. Command: `RAYON_NUM_THREADS=2 cargo run --release --example check11a_paired_d1 3 4` (6 seconds). Output:

```text
| structure | field | (k, s) | instances | search incomplete | W = W^eq | W ≠ W^eq | W^eq ⊄ Ŵ | W ≠ Ŵ |
|---|---|---|---|---|---|---|---|---|
| Q x {0, 1} with pairs (negative control) | F_2 | (3, 4) | 912 | 0 | 912 | 0 | 0 | 45 |
| Q x {0, 1} with pairs (negative control) | F_3 | (3, 4) | 2880 | 0 | 2880 | 0 | 0 | 90 |
| Q x {0, 1} with pairs (negative control) | F_5 | (2, 4) | 1056 | 0 | 1056 | 0 | 0 | 180 |
```

So W = Ŵ^cl in all 4848 instances, and W ≠ Ŵ in 315 of them, as Proposition 7.2 (1), (2) predict.

**Cross-check (not my computation).** The parallel report `proof/14b-acl-computations.md` (work in progress, unchecked) implements Ŵ^cl and Ŵ^var in general. Its preliminary table agrees with this file: W = Ŵ^cl ≠ Ŵ in `paired` (Example 4.5), W ≠ Ŵ^cl = Ŵ and W = W^eq in G2 at d = 1 (Proposition 7.3 (2)), Ŵ^var ⊋ Ŵ^cl in G2 at d = 2 (Proposition 2.8 (4)), and W = Ŵ^cl in a grid with the rows and columns added as points, which has EI and a non-unary closure (like Ord_2⁺, Proposition 7.2 (4)).

---

## 10. Conclusion: the answer to the question

*Question.* For atoms with algebraicity, should we always work with algebraically closed tuples and take local coefficients that way?

*Answer.* Yes, in the precise sense below. Closed tuples are the right replacement of tuples when A has elimination of imaginaries; without it, imaginaries are needed.

1. **What it means.** In the setting of the note, algebraically closed means definably closed, and the closure of a finite set is finite (Lemma 1.4). Replacing each d-tuple by its closure does not change the module Lin_F binom(A, d) (Proposition 3.1). The right local coefficients are taken at all closed sets B ⊆ dcl(a), that is, along all G-maps from orbits of d-tuples to orbits of closed tuples (Definition 2.1, Proposition 2.3). Taking only the closures of the sub-tuples of a is not enough (Proposition 2.8: CE⁺ at d = 1, G2 at d = 2).
2. **It never loses, and with essential algebraicity it is needed.** Always W ⊆ W^eq ⊆ Ŵ^cl ⊆ Ŵ (Proposition 2.4). Ŵ^cl = Ŵ for all W if and only if A has no essential algebraicity, that is, if dcl(X) = X ∪ dcl(∅) for every finite X (Proposition 2.5, Remark 4.4 (d)). With essential algebraicity, the closure Ŵ of the note fails at every level d ≥ n, and the closed local closure repairs the subspaces that show this (Theorem 4.1, Corollary 4.3; in `paired` this is (H4)). Algebraicity that comes only from points that G fixes does no harm (Ord^c).
3. **Exactly when closed tuples suffice.** At level d, W = Ŵ^cl for every W if and only if A has EI_d (every imaginary of level d is coded by a finite set of points; equivalently, least closed supports up to length d) and W = W^eq for every W (Corollary 5.7 (2)). In particular W^eq = Ŵ^cl for all W if and only if EI_d holds (Corollary 5.7 (1)).
4. **A sufficient condition.** A Ramsey age, EI and a unary coding set give W = Ŵ^cl for every d, F and W (Theorem 6.2); unary closure on points is one way to get the unary coding set (Corollary 6.3). This contains `cor:ramsey-main` (Corollary 6.4) and covers `paired`, Q × F and all lexicographic products B[k] of structures B as in `cor:ramsey-main`, Ord^c, CE⁺ and Ord_2⁺ (Proposition 7.2).
5. **When imaginaries are needed.** Without EI, closed tuples do not suffice: CE (no algebraicity), G2 and Ord_2 (algebraicity) have W = W^eq for all W, but W ≠ Ŵ^cl for some W at d = 1 (Proposition 7.3). In general Ŵ^cl is exactly the part of W^eq at the real orbits (Proposition 2.3).
6. **Without the Ramsey property**, EI does not help: A_1[k] has algebraicity and EI_2, and W ≠ Ŵ^cl = W^eq for some W at d = 2 (Proposition 7.4).
7. **Open.** A Ramsey age with EI but without a unary coding set (Problem 8.1); a candidate is the C-relation with its nodes as points (Section 8.2). Under EI this is Conjecture 5.1 of [11].
8. **A by-product for the note.** Under no algebraicity, least supports up to length d are necessary for W = Ŵ at level d (Corollary 5.7 (3)). So the four structures of `cor:four-structures` have least supports for tuples of every length (Corollary 5.8), which `rmk:four-structures` (4) leaves open.

In short: work with closed tuples and with all closed sub-configurations, not only with the closures of sub-tuples. This is correct whenever the structure eliminates imaginaries and the imaginary local closure is correct (for example, Ramsey with EI and a unary coding set). When the structure does not eliminate imaginaries, use the imaginary local coefficients of [11a]; the closed local coefficients are their real part.
