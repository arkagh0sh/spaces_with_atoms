# Referee report on 14b-acl-computations.md

Status: finished (first referee run). Referee of `proof/14b-acl-computations.md` ([14b] below). I did not edit [14b] or its program. New program: `experiments/local-coefficients/examples/check14b_models.rs`. Logs of all reruns: `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/14b-check/` (files `rerun1.log`, `rerun2.log`, `models1.log`, `models2.log`).

**Summary.** I found no wrong claim in Section 0 of [14b]. Every proof of Sections 1 and 2 is complete. Every citation that I checked is at the stated place. Every computation that I reran gives the printed numbers. A new program compares the seven new theories and the closure code with explicit finite models; all comparisons agree. I found one false statement outside Section 0: the table of Section 2.3 says that CE has no unary coding set, but [12c], Corollary 6.3, gives one (E1). Three statements need better wording: claim 16 and the paragraph "Bookkeeping of positions" of Section 3.6 (E2); the sentence "as (H9) claims" of Section 3.6, since (H9) as stated is false ([14a], Remark 4.4 (a)) (E3); and a sentence on the flags of the tree in Section 3.5 (E4). I also remove the only condition in claims 13 and 14: Lemma 3.1 below proves the homogeneity of the tree T, which [14b] only sketches.

## 0. Verdicts

| # | claim of [14b] (short) | status in [14b] | verdict | reason |
|---|---|---|---|---|
| 1 | (H1): acl = dcl with an invariant order; dcl(X) finite | PROVED | correct | §1.1 |
| 2 | (H2) (a), (b), (c): W ⊆ W^eq ⊆ Ŵ^cl ⊆ Ŵ^var ⊆ Ŵ; Ŵ^cl = real part of W^eq; equality of the three closures without algebraicity | PROVED and COMPUTED | correct | §1.2; the internal checks reran with 0 failures (§4.1) |
| 3 | Under EI, W^eq = Ŵ^cl; a non-real sort refutes EI | PROVED | correct | §1.3 |
| 4 | dcl is computed correctly from the age (Lemma 2.1) | PROVED | correct | §1.4; the closures also agree with finite models (§4.2) |
| 5 | The seven new theories are correct on small structures | COMPUTED | correct | reran (§4.1); independent model check (§4.2) covers more: for `grid3` the brute force of [14b] covers only structures with at most 2 points, the model check covers at most 5 |
| 6 | G2, Grid3: homogeneous, Ramsey ages; R ∪ C a unary coding set; Grid3 has EI and a non-unary closure; G2 has no EI | PROVED, [KPT] CITED | correct | §2.1, §2.2 |
| 7 | Chain products B × m: homogeneous, Ramsey ages, EI, unary closure | PROVED | correct | §2.1 |
| 8 | (H4) in `paired`: W = Ŵ^cl ≠ Ŵ | PROVED and COMPUTED | correct | §2.3; `h4` reran |
| 9 | `paired`, d ≤ 3: no instance with W ≠ Ŵ^cl in 772 915; W ≠ Ŵ in 37 495 | COMPUTED | correct | sums and logs checked; two runs reran (§4.1); W = Ŵ^cl is also a theorem here (§2.3) |
| 10 | (H7) in G2, d = 1: W ≠ Ŵ^cl = Ŵ, W = W^eq | COMPUTED | correct | `rowsum` reran; also a two-line proof (§2.3) |
| 11 | G2, d = 1, 2: W = W^eq on all instances, W ≠ Ŵ^cl on many; 28 of 48 sorts real at d = 2 | COMPUTED | correct | reran `run grid2 2 2 3 4 eq`, `rowsums`, `sorts grid2 2`; 48 and 28 agree with [11d], Lemma 3.3 (§2.3) |
| 12 | Grid3, d = 1, 2: no instance with W ≠ Ŵ^cl; all sorts real | COMPUTED | correct | reran; 8 and 100 sorts agree with a count by Lemma 2.2 (§2.3) |
| 13 | Tree T: EI at levels 1 and 2 (4 and 44 sorts, all real), conditional on the homogeneity of T | COMPUTED (conditional) | correct; the condition can be removed | reran (identical output); 44 agrees with the number of closed sets (§2.3); homogeneity proved in Lemma 3.1 (repair R1) |
| 14 | Tree, d = 1, 2: no instance with W ≠ Ŵ^cl; W ≠ Ŵ in 1722 | COMPUTED (conditional) | correct; the condition can be removed | reran two runs (§4.1); Lemma 3.1 (repair R1) |
| 15 | (H9): all valid instances give v ∈ Ŵ \ W and v ∉ Ŵ^cl | COMPUTED | correct | `h9`, `h9tree` reran; I checked by hand that each instance has the form of (H9) (§2.4); the general statement is [14a], Theorem 4.1 (checked) |
| 16 | (H9) bookkeeping: "g must preserve the order"; with the moved point on the other side v ∉ Ŵ; y, y' never in one orbit | COMPUTED | correct after repair | the computations are right, but the vectors "on the other side" are not instances of (H9), and the moved point there does not have the type of x over Y \ {y_i} even without <_lex (E2) |
| 17 | The variant is strictly weaker (G2 d = 2, Grid3, tree d = 2), also when W = Ŵ^cl; equal for unary symmetric closures | COMPUTED; positive part PROVED | correct | tables and reruns; proof checked (§1.5) |
| 18 | Q × {0,1,2} and graph × {0,1}: no instance with W ≠ Ŵ^cl | COMPUTED | correct | reran `run triples 2 2 3 4 eq`; also a theorem (§2.3) |
| 19 | Controls: `paired`, CE ((H6)), Ord, random ordered graph | COMPUTED | correct | reran (§4.1) |
| 20 | Grid3: Ramsey, EI, non-unary closure, W = Ŵ^cl; "unary closure" in (H5) can be weakened to "a unary coding set" | PROVED and COMPUTED | correct | §2.2; EI with a unary closure gives a unary coding set inside A, so the new condition is indeed weaker |
| 21 | (H8) refined: Ramsey age, EI, no unary coding set | OPEN | correct | agrees with [14a], Problem 8.1 |

Errors outside Section 0: E1 (Section 2.3, table, row `ce`). Wording: E2 (claim 16 and Section 3.6), E3 (Section 3.6, "as (H9) claims"), E4 (Section 3.5, flags). Strengthening: R1 (claims 13, 14 and Section 2.3 (f)). The exact new texts are in Section 5.

## 1. Section 1 of [14b]: the proofs

### 1.1 Lemma 1.2 (H1)

Correct. (1) An element of G_X permutes a finite G_X-orbit O and preserves <, so it fixes O pointwise; G_X is transitive on O, so |O| = 1. In an ω-categorical structure acl(X) is the union of the finite G_X-orbits, so acl(X) = dcl(X). (2) G_X has finitely many orbits on A by oligomorphy; dcl(X) is the union of the orbits with one element. Both steps are right.

### 1.2 Lemma 1.5

Correct. I checked each step.
- (2), first part. A G-map p : O → Q into the orbit of a closed tuple sends a to a tuple fixed by G_a, so p(a) ⊆ dcl(a). The orbit of (a, p(a)) determines p, and conversely an orbit O' of pairs (a, B') with B' ⊆ dcl(a) is the graph of a G-map: if (a, B') and (a, B'') lie in O', then B'' = h(B') with h ∈ G_a, and h fixes dcl(a) ⊇ B' pointwise. The push-forward p_*(v|_O)(B) is the sum of v(a) over the pairs (a, B) in O'. So J_d(Q) = I^cl_d(Q), with the same coefficients and the same spaces E.
- (2), second part. For an orbit I of a real tuple c, the map c' ↦ dcl(c') is a G-map; it is injective, since g(dcl(c')) = dcl(c') forces g to fix dcl(c') pointwise. With [11a], Lemma 1.7 (3) (read; checked in [11a-check]), the condition at I is a condition at an orbit of closed tuples.
- (1). W ⊆ W^eq is [11a], Lemma 1.6 (3) (read). For Ŵ^var ⊆ Ŵ, the coefficient v_{O,ι}(b) is the sum of the variant coordinates v_{O'}(B), B = dcl(b), over the orbits O' of pairs (a, B) with a ∈ O and a ∘ ι = B ∘ κ; these properties are invariants of O'. The orbit of (B, κ) depends only on the orbit of b. So L(E^var) = E_Q. Right.
- (3). No algebraicity (`defn:no-algebraicity`) gives dcl(X) = X; then the three index sets coincide.

### 1.3 Corollary 1.6

Correct. Under EI the map g(e) ↦ g(D_e) is a bijective G-map onto an orbit of real tuples, since g(e) = g'(e) if and only if g^{-1}g' ∈ G_e = G_{D_e}. For the converse direction of the realness flags: an imaginary e with G_a ⊆ G_e, a a d-set, lies in an orbit isomorphic to a sort O/~ at level d (the map g(a) ↦ g(e) is a G-map); if this sort is real, e is interdefinable with a tuple. Also an imaginary defined by fewer than d points is defined by a d-set, so "level d" contains the lower levels.

### 1.4 Lemma 2.1 and its implementation

Correct. Both directions use only homogeneity (extension property, then extension of a partial isomorphism). The implementation (`Closer::algebraic`) tries the second copy of the point directly above and directly below it; this suffices, since the two copies lie in the same gap of Y. `Closer::closure` adds algebraic one-point extensions until none is left; an algebraic one-point type over a finite set is realised exactly once in A, so the result is dcl(x). `dcl_in` and `closed_within` use dcl(B) ⊆ dcl(a) for B ⊆ dcl(a). Section 4.2 confirms all of this against finite models.

### 1.5 The variant (Section 3.6, positive part)

Correct. The hypothesis "u ∈ dcl(x) implies dcl(u) = dcl(x)" forces dcl(∅) = ∅ (take u ∈ dcl(∅)). Then each u ∈ B ⊆ dcl(a) lies in dcl(x) for an entry x of a, and x ∈ dcl(u) ⊆ B. So B = dcl(b) for the sub-tuple b of the entries of a in B, and the two index sets coincide.

## 2. Section 2 of [14b]: the structures and the exact statements

### 2.1 Citations and the chain products

I read [KPT], Theorems 4.7, 4.8, 6.2, 6.5, 6.6, Lemma 6.7 (iii) and Corollary 6.8 in `dl/kpt/kpt.txt` (lines 1087 to 1112, 1286, 1318 to 1385): the statements are as cited. Theorem 4.8 needs a Fraïssé order class; all structures of [14b] are homogeneous and ordered. I read [12c], Definition 2.2, Theorem 5.3, Propositions 6.1, 6.2 ("Fact F"), Corollary 6.3 and Proposition 7.1: as cited, except for E1. The argument of Section 2.3 (a) for B × m is right: an automorphism fixes the indices, so it is determined by its action on the blocks, which is an automorphism of B; a partial isomorphism induces one of B on the blocks. Section 2.3 (c) (EI from least supports of B) is right.

### 2.2 The grids (Lemma 2.2)

Correct. I checked the Goursat argument step by step: K_1 is normal in P_1; f(E_1) = E_1 for f ∈ P_1 by the uniqueness part of Fact F; an order-preserving f fixes E_1 pointwise; so K_1 = P_1, and K = K_1 × K_2. Grid3 is homogeneous: the nine relations determine the relative order of all rows that occur (row elements among themselves by <, a row element against the row of a grid point by relations 5 and 6, two grid points by E_R and the lexicographic order), and in the same way for the columns. R ∪ C satisfies (UC1) to (UC3).

Claim 20, last part. Suppose A has a Ramsey age, EI and a unary closure on points. Then A satisfies (AD) ([11a], Lemma 2.3), so two distinct points of one orbit do not define each other ([11a], Lemma 2.5); if two orbits are interdefinable element by element, delete one. The remaining set of points is a unary coding set. So "EI and a unary coding set" is weaker than "EI and a unary closure", and Grid3 shows that it is strictly weaker. With [12c], Theorem 5.3 (W = W^eq) and Corollary 1.6 (W^eq = Ŵ^cl), the weaker hypothesis gives W = Ŵ^cl. Correct.

### 2.3 Consistency checks of the printed numbers

- (H4), claim 8: I redid the direct proof. E^cl at the orbit of the closed pairs is spanned by (1, −1), and E^cl at ∅ is spanned by (1, −1) on (lower points, upper points); so Ŵ^cl = {v : v(x_0) + v(x_1) = 0 on every pair} = W. E_Q = F at each orbit of points and E_∅ = span(1, −1), so Ŵ is the set of vectors with sum 0. There are 2 + 5 + 12 + 29 + 70 = 118 structures S, and W = Ŵ exactly for the 2 one-point structures and the pair, so 115.
- Claim 10 by hand: at d = 1 in G2 the closure of a point is the point, so Ŵ^cl = Ŵ = {v : Σ v = 0}; for a, b in different rows, a − b ∈ Ŵ \ W.
- Claim 11: |I^cl_2(Q)| = 4, 12, 5, 5, 2 for ∅, a point, a row pair, a column pair, a rectangle (`closures grid2 2`, reran) are the numbers |J_2(P_{i,j})| of [11d], R12 (read). By [11d], Lemma 3.3, the sorts on an orbit of pairs with r rows and c columns are the P_{i,j} for i ≤ r and j ≤ c with multiplicities binom(r, i) binom(c, j); this gives 16 + 16 + 8 + 8 = 48 sorts, and the real ones (i, j ≥ 1, or i = j = 0) are 10 + 10 + 4 + 4 = 28.
- Claim 12: by Lemma 2.2, the closed sets of Grid3 are E ∪ F ∪ (E × F) for sets E of rows and F of columns. So dcl(a) has 2^{|E_a| + |F_a|} closed subsets, where E_a and F_a are the rows and columns of a. Over the 3 orbits of elements this gives 2 + 2 + 4 = 8; over the 13 orbits of 2-sets it gives 4 + 4 + 4 + 20 + 20 + 48 = 100. These are the printed numbers of sorts.
- Claim 13: the closure of a 2-set of T has 3 elements for the 4 orbits with a meet outside the pair (7 closed subsets each) and 2 elements for the other 4 orbits (4 closed subsets each): 4 · 7 + 4 · 4 = 44. The rerun prints 7, 7, 4, 7, 4, 7, 4, 4 sorts on the orbits 0 to 7, which matches orbit by orbit (`closures tree 2`, reran).
- Claims 9, 18: `paired`, `triples` and `pairedgraph` have EI and a unary coding set (the points of index 0), so W = W^eq = Ŵ^cl holds for every d and W by [12c], Theorem 5.3, and Corollary 1.6. The computations are consistency checks of a theorem. The same holds for Grid3 (claim 12).
- Instance counts: the sums of the tables are 772 915 and 37 495 (`paired`), 302 011 and 11 518 (G2), 356 978 (Grid3), 129 912 and 1722 (tree), about 1 940 000 in total. The batch logs `scratchpad/14b/batch*.log` contain exactly the rows of the tables.

### 2.4 The (H9) instances

I checked by hand that each instance of `h9` and `h9tree` has the form of (H9). In G2 with y_i = z, g fixes y and the column of y, so g(x) lies in the row of y, in a column above that of y: the cases (0, 1, 2) and (0, 2, 1) are instances, and (1, 0, 2) is not. With y_i = y, the cases (1, 0, 2) and (0, 1, 2) are instances, and (0, 2, 1) is not. In the tree, g fixes x (or y), so g(n) is an ancestor of x with x in its left cone (or of y with y in its right cone); the four configurations encode exactly this. In Grid3, g fixes r and moves the column of x freely; both cases are instances. The general statement behind claim 15 is [14a], Theorem 4.1 (checked in [14a-check], row 9): it gives W = Ŵ^cl ≠ Ŵ whenever Y' ⊆ dcl(Y), |Y| = |Y'| and a point of Y' \ Y is not in dcl(Y ∩ Y').

## 3. The homogeneity of the tree

[14b], Section 2.3 (f), sketches the homogeneity of T = L ⊔ N in the language (U_N, R, <) and makes claims 13 and 14 conditional on it. The following lemma completes the sketch. The proof has three steps: the relations on X determine the meet-closure of X with its sides; leaves on the empty sides turn this configuration into a finite substructure of A_C; the homogeneity of A_C finishes the proof.

*Notation.* For u, w ∈ T write u ⊑ w if u = w or u is a node and w lies in a cone of u. For a node u, C_0(u) and C_1(u) are its left and right cones. meet(a, b) is the ⊑-largest common lower bound of a and b, and R(a, b, c) holds if and only if meet(a, b) ⊑ c. We use the following facts on the tree of A_C: (T1) the lower bounds of an element form a chain; (T2) every cone of a node contains leaves ([11b], Section 4.2, fact (F1)), and C_0(u) < u < C_1(u) in the in-order, with {u} ∪ C_0(u) ∪ C_1(u) convex (definition of the in-order, and convexity of the order of A_C); (T3) two elements of T in one cone C_s(u) have their meet in C_s(u), and two elements in different cones of u have the meet u. (T1) and (T3) are the basic properties of the meets of leaves ([11b], Section 4.2; [12b], proof of Proposition 3.4). A_C is homogeneous ([11b], Section 4.2, fact (F1)).

*Example.* For two leaves x < y the meet-closure is {x, n, y} with n = meet(x, y), x ∈ C_0(n) and y ∈ C_1(n). For one node n it is {n}, and both cones of n are empty of it.

**Lemma 3.1 (T is homogeneous).** Every isomorphism φ : X → X' between finite substructures of T extends to an automorphism of T.

*Proof.* Let τ(X) = {meet(a, b) : a, b ∈ X}.

*Step 1 (the tree order).* For a, b, c, e ∈ X, meet(a, b) ⊑ meet(c, e) if and only if R(a, b, c) and R(a, b, e). Indeed, "only if" holds since meet(c, e) ⊑ c and meet(c, e) ⊑ e. Conversely, if meet(a, b) ⊑ c and meet(a, b) ⊑ e, then meet(a, b) and meet(c, e) are lower bounds of c, hence comparable (T1); and meet(c, e) ⊏ meet(a, b) would contradict the maximality of meet(c, e). So φ̂(meet(a, b)) = meet(φ(a), φ(b)) is a well-defined bijection τ(X) → τ(X') that preserves ⊑ in both directions. The elements of τ(X) \ X are nodes, so φ̂ also preserves U_N. The set τ(X) is closed under meets: if u ⊑ a and w ⊑ c are incomparable, then meet(u, w) = meet(a, c).

*Step 2 (the sides).* Let u ⊏ w in τ(X), and choose c ∈ X with w ⊑ c. Then w and c lie in the same cone of u. If u ∈ X, then c ∈ C_0(u) if and only if c < u. If u ∉ X, write u = meet(a, b) with a, b ∈ X and a < b; then a ∈ C_0(u) and b ∈ C_1(u) by (T2) and (T3). Now c ∈ C_0(u) if and only if c and a lie in one cone of u, that is, if and only if u ⊏ meet(a, c), that is, if and only if not (R(a, c, a) and R(a, c, b)). So the cone of u that contains w is determined by the relations on X, and φ̂ preserves it.

*Step 3 (the order).* For u ≠ w in τ(X): if u ⊏ w, then w < u if and only if w ∈ C_0(u); otherwise u and w lie in different cones of m = meet(u, w) ∈ τ(X), and u < w if and only if u ∈ C_0(m) (T2). So φ̂ preserves <. Hence φ̂ is an isomorphism of finite substructures of T.

*Step 4 (leaves on the empty sides).* Let Y = τ(X). For each node y ∈ Y and each s ∈ {0, 1} with C_s(y) ∩ Y = ∅, choose a leaf λ(y, s) ∈ C_s(y). Let Λ be the set of the leaves of Y and these leaves. Every cone C_s(y) of a node y ∈ Y contains an element of Λ: either it is empty of Y, or it contains a ⊑-maximal element z of Y, which is a leaf of Y or a node with both cones empty of Y. So every node y ∈ Y is meet(λ, λ') for some λ ∈ C_0(y) ∩ Λ and λ' ∈ C_1(y) ∩ Λ (T3). Two chosen cones are disjoint, and a chosen cone contains no other element of Y ∪ Λ: if C_s(y) and C_{s'}(y') are different and contain a common element w, then y and y' are lower bounds of w, hence comparable (T1), and (T3) shows that C_s(y) contains y' or C_{s'}(y') contains y; both lie in Y. Let z ∈ Y ∪ Λ be other than λ(y, s). Then z ∉ C_s(y), and the common lower bounds of λ(y, s) and z are the common lower bounds of y and z; so meet(λ(y, s), z) = meet(y, z). If z is a new leaf λ(y', s'), the same argument gives meet(y, z) = meet(y, y'). In both cases the meet lies in Y. Hence Y ∪ Λ is closed under meets, and its tree with sides is Y with one new leaf on each empty side. Do the same for Y' = τ(X'). φ̂ preserves the sides, so C_s(y) ∩ Y = ∅ if and only if C_s(φ̂(y)) ∩ Y' = ∅. Let ψ extend φ̂ by λ(y, s) ↦ λ'(φ̂(y), s). By Steps 1 to 3 for the meet-closed sets Y ∪ Λ and Y' ∪ Λ', ψ preserves ⊑, the sides and <.

*Step 5 (A_C).* The C-relation and the order on the leaves are determined by ⊑ and < on Y ∪ Λ. So ψ restricted to Λ is an isomorphism of finite substructures of A_C = (L; C, <). A_C is homogeneous ([11b], Section 4.2), so this map extends to g ∈ Aut(A_C). The extension ĝ of g to T maps meet(λ, λ') to meet(g(λ), g(λ')). By Step 4 every node of Y is such a meet, so ĝ agrees with ψ on Y, hence with φ on X. ĝ preserves U_N, R and <, so it is an automorphism of T. ∎

With Lemma 3.1, T is a homogeneous ordered structure with Aut(T) ≅ Aut(A_C) as topological groups (a node stabiliser contains the stabiliser of two leaves), so its age is a Ramsey class by [KPT], Theorem 4.8. So claims 13 and 14 hold without the condition (repair R1). The model check of Section 4.2 confirms the age of T and its closures up to 5 and 4 elements.

## 4. Computations

### 4.1 Reruns of the commands of [14b]

All commands were run in `experiments/local-coefficients` as `RAYON_NUM_THREADS=2 ./target/release/examples/acl14b_closed ARGS` with the binary built from the current source (`cargo build --release --example acl14b_closed` reported it up to date). The binary of the batches was rebuilt after the batches; the reruns show that the current code gives the same numbers.

| command | output of the rerun (instances, undecided, W < Ŵ, W < Ŵ^var, W < Ŵ^cl, W < W^eq, W^eq < Ŵ^cl, Ŵ^cl < Ŵ^var, Ŵ^var < Ŵ, failures) | same as [14b] |
|---|---|---|
| `check grid2`, `check grid3`, `check ce`, `check paired2`, `check triples`, `check pairedgraph`, `BRUTE_MAX=2 check tree` | counts 1, 4, 24, 196, 2016, 24976; 3, 13, 83, 701, 7363; 2^{k−1}; Pell; 3, 12, 46, 177, 681, 2620; 2, 9, 72, 1122, 34864, 2180616; 2, 8, 52, 408, 3552; all "true"; strong amalgamation only for `ce` | yes |
| `closures paired 1`, `closures grid2 2`, `closures tree 2`, `closures grid3 1` | as in Section 3.1 of [14b] | yes |
| `h4` | true over F_2, F_3, F_5; W ≠ Ŵ on 115 of 118 | yes |
| `rowsum` | 225, 0, 221, 221, 221, 0, 221, 0, 0, 0; dimension check true | yes |
| `rowsums` | G2: 224, 0, 13, 13, 13, 0, 13, 0, 0, 0; Grid3: 800, 0, 662, 662, 0, 0, 0, 662, 0, 0 (F_2 and F_3) | yes |
| `h9`, `h9tree` | as in the table of Section 3.6 | yes |
| `sorts paired 2`, `sorts grid2 1`, `sorts grid2 2`, `sorts grid3 1`, `sorts tree 1`, `sorts tree 2`, `sorts ce 1`, `sorts ce 2` | 18/18; 4/2; 48/28; 8/8; 4/4; 44/44 (line by line identical to `scratchpad/14b/sorts_tree2.log`); 3/2; 14/8 | yes |
| `run paired 1 2 4 5 eq` | 5664, 0, 228, 0, 0, 0, 0, 0, 228, 0 | yes |
| `run paired 1 3 3 4 eq`, `run paired2 1 3 3 4 eq` | 2880, 0, 90, 0, 0, 0, 0, 0, 90, 0 (both) | yes |
| `run grid2 2 2 3 4 eq` | 22400, 0, 2530, 2530, 26, 0, 26, 2504, 0, 0 | yes |
| `run grid3 2 2 3 3 eq` | 33120, 0, 288, 264, 0, 0, 0, 264, 24, 0 | yes |
| `run tree 2 2 3 3 eq` | 12960, 0, 120, 120, 0, 0, 0, 120, 0, 0 | yes |
| `run ce 2 2 4 5 eq` | 10380, 0, 1808, 1808, 1808, 0, 1808, 0, 0, 0 | yes |
| `run triples 2 2 3 4 eq` | 46060, 0, 1008, 0, 0, 0, 0, 0, 1008, 0 | yes |
| `sorts grid3 2`, `sorts paired 3` | 100/100 (83.1 s); 80/80 (177.9 s) | yes |
| `sample tree 2 2 3 4 60 1 eq 41` | 28080, 0, 919, 919, 0, 0, 0, 919, 0, 0 | yes |
| `run tree 1 3 3 3 eq` | 14012, 0, 0, 0, 0, 0, 0, 0, 0, 0 | yes |
| `run ce 1 2 4 5 eq` | 465, 0, 78, 78, 78, 0, 78, 0, 0, 0 | yes |
| `run ord 2 3 4 5 eq` | 1316, 0, 0, 0, 0, 0, 0, 0, 0, 0 | yes |
| `run graph 2 2 3 4 eq` | 2516, 0, 0, 0, 0, 0, 0, 0, 0, 0 | yes |
| `sample grid2 2 2 4 4 60 1 eq 12` | 13440, 0, 3190, 3190, 1534, 0, 1534, 1656, 0, 0 | yes |
| `sample grid3 2 3 4 4 30 1 eq 32` | 23910, 0, 2034, 2034, 0, 0, 0, 2034, 0, 0 | yes |

No run printed a failure (the program counts a failure if one of the inclusions of Lemma 1.5 (1) or the equality "real part of W^eq = Ŵ^cl" fails).

### 4.2 Independent check of the theories: `check14b_models`

The program `examples/check14b_models.rs` copies lines 63 to 1401 of `acl14b_closed.rs` (the theories and `Closer`) without change, and adds explicit finite models: the grid k × k for G2 and CE, rows, columns and grid points of a k × k grid for Grid3, the complete binary tree of depth 5 with its in-order for T (every configuration of at most 5 members embeds in it), the products with a chain for `paired`, `paired2`, `triples`, and all graphs on k blocks for `pairedgraph`. The encodings of the models are written from the documentation of the relations, not from the `encode` functions of [14b]. For each n, the program compares (1) the set of the substructures with n elements of the models with `types(theory, n)`; (2) for every structure s with n − 1 points and every position, `extensions(s, pos)` with the structures of the model whose restriction is s; (3) `Closer::closure` and `Closer::dcl_in` with the closure in the model (rows × columns for the grids, rows, columns and their grid points for Grid3, the meet-closure for T, the union of the blocks for the chain products, the set itself for CE).

Command: `RAYON_NUM_THREADS=2 ./target/release/examples/check14b_models THEORY NMAX NCLOSURE` (all n ≤ NMAX are compared; closures for n ≤ NCLOSURE; `dcl_in` on all subsets of closures with at most 12 elements). The arguments were `ce 6 5`, `paired 6 4`, `paired2 5 4`, `triples 5 4`, `grid2 5 3`, `tree 5 4`, `grid3 5 4`, `pairedgraph 4 3`, `grid2 6 4`. Last line of each run (full output in `models1.log` and `models2.log`):

```text
ce: all checks passed: true (0.5 s)
paired: all checks passed: true (0.1 s)
paired2: all checks passed: true (0.0 s)
triples: all checks passed: true (2.3 s)
grid2: all checks passed: true (0.1 s)
tree: all checks passed: true (14.7 s)
grid3: all checks passed: true (9.8 s)
pairedgraph: all checks passed: true (0.3 s)
grid2: all checks passed: true (6.0 s)
```

The numbers of structures agree with [14b] at every n (for example `tree, n = 5: types: 3552, model: 3552, equal: true`; `grid3, n = 5: types: 7363, model: 7363, equal: true`), and `dcl_in` was compared on 25 216 subsets for the tree and on 422 752 subsets for Grid3 at n = 4.

So the ages, the one-point extensions at every position and the closures of [14b] are those of the intended structures on these sizes. For `grid3` this goes beyond [14b], whose brute force covers only structures with at most 2 points.

### 4.3 Code review

- `closed_side` and `closed_data` implement Definition 1.3 exactly: the coordinate of a d-set a at B is the orbit of the pair (a, B), given by the structure on a ∪ B with both sets marked; E^cl_Q is spanned by the coefficients of the generators at the closed sets inside the closures of their supports.
- The W^eq code is a verbatim copy: `diff` of lines 1584 to 1945 of `acl14b_closed.rs` against lines 1053 to 1404 of `imaginaries_tests.rs` shows no difference.
- `real_flags` computes, for each closed B ⊆ dcl(a_0), the kernel of a ↦ B(a) on the pair types, with B(a) the image of B under the unique order-isomorphism dcl(a_0) → dcl(a). This is the criterion of Lemma 1.5 (2) and Corollary 1.6.
- The search of the criterion of Evans stops at dim Ŵ^cl ∩ V_S. For a Ramsey structure every added translate gives a subspace of W ∩ V_S, and W ⊆ Ŵ^cl, so the stop is sound, and "exact" is set correctly.

## 5. Errors and repairs

**E1 (Section 2.3, table, row `ce`, column "unary coding set"). False.** CE = (Q², E, <_lex) has the unary coding set "points ∪ classes": [12c], Proposition 6.2 and Corollary 6.3 (CE is the blow-up Ord_1[Q]), and Example 2.5 (b); checked in [12c-check1], rows 9 and 10. What CE does not have is a unary coding set made of points, that is, least supports ([12c], Proposition 6.1, with [11a], Proposition 4.7). Nothing else in [14b] uses this entry. New text of the cell:

> yes: points ∪ classes ([12c], Corollary 6.3 and Example 2.5 (b)); none made of points ([11a], Proposition 4.7: no least supports; [12c], Proposition 6.1)

**E2 (claim 16 and Section 3.6, paragraph "Bookkeeping of positions"). Imprecise.** In (H9), g is an automorphism, so it preserves the order by definition; this is not an extra condition. The vectors "with the moved point on the other side" are not instances of (H9), and their moved point does not have the type of x over Y \ {y_i}, also without <_lex: in G2 the column order (relation 3) between it and y differs. New text of the claim cell of claim 16 in Section 0:

> (H9) bookkeeping: every tested instance is of the form of (H9); the vectors in G2 whose moved point lies on the other side of the column of the fixed point are not of this form (the moved point has another type over Y \ {y_i}), and for them v ∉ Ŵ. The case "y, y' in one orbit" never occurred; it never occurs ([14a], Lemma 1.5 (3) and Remark 4.4)

New text of the last three sentences of the paragraph "Bookkeeping of positions" (from "For these vectors" to "same type."):

> For these vectors the program finds v ∉ Ŵ (and v ∉ W). They are not instances of (H9): the moved point does not have the type of x over Y \ {y_i}, since its column lies on the other side of the column of the fixed point (relation 3 of G2 differs). So the computation confirms that the hypothesis "g ∈ Aut(A / Y \ {y_i})" of (H9) cannot be weakened to "g(x) lies in the same row as x". In all tested cases y and y' lie in different orbits (in `paired` and `triples` the indices differ; in G2 the pair y has different rows and columns and y' lies in one row or one column; in Grid3 and the tree the sorts of the entries differ). This is general: y and y' never lie in one orbit ([14a], Lemma 1.5 (3) and Remark 4.4).

**E3 (Section 3.6, sentence "So in every instance v ∈ Ŵ \ W, as (H9) claims."). Imprecise.** (H9) as stated is false: in Ord^c (the rationals with a constant) the only algebraicity is dcl(∅) ≠ ∅, the minimal Y is empty, and W = Ŵ for every W ([14a], Remark 4.4 (a), Proposition 7.2 (2); checked in [14a-check], row 11). All instances of [14b] have Y ≠ ∅. New text:

> So in every instance v ∈ Ŵ \ W, as (H9) predicts for these configurations (Y ≠ ∅). In general (H9) needs essential algebraicity: [14a], Theorem 4.1 and Corollary 4.3, prove W = Ŵ^cl ≠ Ŵ for the span W of the orbit of y − y', and [14a], Remark 4.4 (a), shows that (H9) as stated fails for Ord^c.

**E4 (Section 3.5, "and the flags and the nodes that code them are now elements of T"). Imprecise.** The nodes are elements of T, but a flag (x, n) of [12b], Lemma 5.2, is an imaginary that the 2-set {x, n} of elements of T codes; it is not an element of T. New text:

> and the nodes are now elements of T, while each flag (x, n) is coded by the 2-set {x, n} of elements of T.

**R1 (claims 13 and 14, Section 2.3 (f), Section 3.5, Section 6 item 3). Strengthening.** Lemma 3.1 above proves the homogeneity of T. New text of the status cells of claims 13 and 14 in Section 0:

> COMPUTED (homogeneity of T: Lemma 3.1 of `proof/14b-acl-computations-check.md`)

> COMPUTED (exactness of W uses the Ramsey property of T: [KPT], Theorem 4.8, with Lemma 3.1 of `proof/14b-acl-computations-check.md`)

New text of the sentences of Section 2.3 (f) from "I did not write this argument in full detail" to the end of the paragraph:

> A complete proof is Lemma 3.1 of `proof/14b-acl-computations-check.md` (meet-closure with sides, leaves on the empty sides, homogeneity of A_C). So T is homogeneous, its age is a Ramsey class, and the results on `tree` that use the criterion of Evans are exact.

In Section 6, delete item 3, and in Sections 3.5 and 4 delete the phrases "up to the homogeneity argument of Section 2.3 (f)" and "up to the homogeneity sketch".
