# 14b. Local coefficients at closed tuples: computations

Status: finished (first run, not checked by a referee). New program: `experiments/local-coefficients/examples/acl14b_closed.rs`; no other file of the repository was changed.

The user asks whether, for atoms with algebraicity, one should always work with algebraically closed tuples and take local coefficients there. This report implements that idea (the closure Ŵ^cl of hypothesis (H2) of the main session) and compares it on finite instances with W, with the imaginary closure W^eq of [11a] and with the closure Ŵ of the note.

**Short answer from the computations.** (1) Where every imaginary is interdefinable with a finite set of points (EI), the closed-tuple closure Ŵ^cl is the right object. In `paired`, Q × {0,1,2}, the random ordered graph × {0,1} (unary closures), in Grid3 (non-unary closure, with a unary coding set of points), and in the tree of the C-relation with its nodes (non-unary closure, no unary coding set, EI checked at levels 1 and 2), no instance has W ≠ Ŵ^cl, while many have W ≠ Ŵ. Under EI, Ŵ^cl = W^eq (Corollary 1.6), and the program finds all sorts real there. (2) Without EI the closed tuples are not enough: in the ordered grid G2, W ≠ Ŵ^cl already at d = 1 (the row sums, (H7)) and again at d = 2, while W = W^eq on every instance; in CE (no algebraicity) Ŵ^cl = Ŵ ≠ W. So one should take local coefficients at closed tuples of a structure that eliminates imaginaries (for G2: add the rows and the columns as points, which gives Grid3), or use the imaginary local coefficients W^eq directly. (3) One must use all closed subsets B ⊆ dcl(a); the variant with only the closures of sub-tuples of a is strictly weaker in G2, Grid3 and the tree. (4) The tree is a test case for the open class of (H8) (Ramsey, EI, no unary coding set); it gives no counterexample at d ≤ 2.

## 0. Claims

Counts of instances refer to finite instances (one or two generators with at most 3 to 5 points; test sets S with at most 3 to 5 points); "COMPUTED" always means "on these instances". The exact command and output of every run are in Section 3.

| # | Claim | Status | Place |
|---|---|---|---|
| 1 | (H1): with an invariant linear order, acl(X) = dcl(X), and dcl(X) is finite for finite X | PROVED | Lemma 1.2 |
| 2 | (H2) (a), (b), (c): W ⊆ W^eq ⊆ Ŵ^cl ⊆ Ŵ^var ⊆ Ŵ; Ŵ^cl is the real part of W^eq; Ŵ^cl = Ŵ^var = Ŵ under no algebraicity | PROVED (short proofs; also [14a]) and COMPUTED (checked on every instance; 0 failures in about 1.9 million instances) | Lemma 1.5, Section 2.2 |
| 3 | Under EI, W^eq = Ŵ^cl; a non-real sort refutes EI | PROVED | Corollary 1.6 |
| 4 | dcl is computed correctly from the age | PROVED | Lemma 2.1 |
| 5 | The theories `paired2`, `triples`, `pairedgraph`, `grid2`, `grid3`, `tree`, `ce` are correct on small structures (extensions = brute force, independent counts, heredity, amalgamation) | COMPUTED | Section 3.1 |
| 6 | G2 and Grid3 are homogeneous with Ramsey ages; R ∪ C is a unary coding set for both; Grid3 has EI and a non-unary closure; G2 has no EI | PROVED ([KPT] Theorems 4.8, 6.5, Lemma 6.7 CITED) | Section 2.3 (b), (d), Lemma 2.2 |
| 7 | Chain products B × m (B = Ord, random ordered graph) are homogeneous with Ramsey ages, EI and a unary closure | PROVED (from [KPT], [12c] Prop. 6.1, [09]) | Section 2.3 (a), (c) |
| 8 | (H4): in `paired`, W = {v(a) + v(a') = 0 on every pair} has W = Ŵ^cl ≠ Ŵ | PROVED (direct) and COMPUTED (all S with ≤ 5 points; F_2, F_3, F_5) | Section 3.2 |
| 9 | `paired`, d = 1, 2, 3, over F_2, F_3, F_5: no instance with W ≠ Ŵ^cl (in 772 915 instances); W ≠ Ŵ in 37 495 of them | COMPUTED | Section 3.2 |
| 10 | (H7) example: in G2, d = 1, W = (row sums 0) has W ≠ Ŵ^cl = Ŵ and W = W^eq | COMPUTED (all S with ≤ 4 points; F_2, F_3) | Section 3.3 |
| 11 | G2, d = 1, 2: W = W^eq on all instances; W ≠ Ŵ^cl on many (also at d = 2, e.g. the row sums of pairs); every W ≠ Ŵ^cl comes with W^eq ≠ Ŵ^cl | COMPUTED | Section 3.3 |
| 12 | Grid3 (EI, non-unary closure, unary coding set of points), d = 1, 2: no instance with W ≠ Ŵ^cl; all sorts real at levels 1 and 2 | COMPUTED | Sections 3.3, 3.4 |
| 13 | The tree T (leaves and nodes of the C-relation): EI at levels 1 and 2 (all 4 and 44 sorts real) | COMPUTED (the program; conditional on the homogeneity of T in its language, Section 2.3 (f)) | Section 3.5 |
| 14 | The tree, d = 1, 2: no instance with W ≠ Ŵ^cl (129 912 instances); W ≠ Ŵ at d = 2 in 1722 of them | COMPUTED (exactness of W uses the Ramsey property of T, up to the homogeneity sketch) | Section 3.5 |
| 15 | (H9): all valid instances tested (`paired`, Q × {0,1,2}, G2, Grid3, the tree) give v ∈ Ŵ \ W and v ∉ Ŵ^cl | COMPUTED | Section 3.6 |
| 16 | (H9) bookkeeping: g must preserve the order; with the moved point on the other side, v ∉ Ŵ (G2). The case "y, y' in one orbit" never occurred | COMPUTED | Section 3.6 |
| 17 | The variant (closures of sub-tuples only) does not give the same closure: Ŵ^cl ≠ Ŵ^var in G2 (d = 2), Grid3 (d = 1, 2) and the tree (d = 2), even when W = Ŵ^cl; it agrees with Ŵ^cl for unary and symmetric closures | COMPUTED; the positive part PROVED | Sections 3.3 to 3.6 |
| 18 | Q × {0,1,2} (d ≤ 2) and graph × {0,1} (d ≤ 2): no instance with W ≠ Ŵ^cl; W ≠ Ŵ in many | COMPUTED | Section 3.7 |
| 19 | Controls: `paired` has W ≠ Ŵ (negative control); CE has Ŵ^cl = Ŵ^var = Ŵ, W ≠ Ŵ in some instances and W = W^eq in all ((H6)); Ord and the random ordered graph have W = Ŵ^cl = Ŵ | COMPUTED | Sections 3.2, 3.7 |
| 20 | Item 4: Grid3 is a Ramsey structure in a finite relational language with EI and a non-unary closure, and W = Ŵ^cl there; so "unary closure" in (H5) can be weakened to "a unary coding set" | PROVED (W = W^eq from [12c] Thm. 5.3, CITED from a checked report, with Lemma 2.2; W^eq = Ŵ^cl from Cor. 1.6; the general form is [14a], Thm. 6.2) and COMPUTED | Section 4 |
| 21 | (H8): a Ramsey age, EI and no unary coding set; is W = Ŵ^cl? | OPEN; the tree is a test case and gives no counterexample at d ≤ 2 | Sections 3.5, 4 |

## 1. Definitions and basic facts

**Setting 1.1.** A is a countable homogeneous relational structure with finitely many relations, one of which is a linear order <. G = Aut(A). F is a field. For a finite set X ⊆ A, dcl(X) is the set of the points that every element of G_X fixes, where G_X is the pointwise stabiliser of X. A finite set B is *closed* if dcl(B) = B. A tuple is closed if the set of its entries is closed. We identify a finite set with its increasing enumeration.

**Lemma 1.2 (H1). PROVED.** Let X ⊆ A be finite. (1) Every finite G_X-orbit on A has one element; so acl(X) = dcl(X). (2) dcl(X) is finite.

*Proof. Part (1) uses the order; part (2) uses oligomorphy.* (1) Let O be a finite G_X-orbit. Every g ∈ G_X permutes O and preserves <. An order-preserving permutation of a finite linear order is the identity. G_X is transitive on O, so |O| = 1. (2) A is oligomorphic (`thm:homogeneous-oligomorphic`), so G has finitely many orbits on A^{|X|+1}. Hence G_X has finitely many orbits on A. By (1), dcl(X) is the union of the G_X-orbits with one element. So it is finite. ∎

**Definition 1.3 (closed-tuple local coefficients).** Let d ≥ 0, v ∈ Lin_F binom(A, d) and W ⊆ Lin_F binom(A, d) an equivariant subspace.
1. Let B be a closed tuple, and let Q be its orbit. I^cl_d(Q) is the set of the G-orbits O' of pairs (a, B') with a ∈ binom(A, d), B' ∈ Q and B' ⊆ dcl(a).
2. For O' ∈ I^cl_d(Q), v_{O'}(B) = Σ { v(a) : (a, B) ∈ O' }. The *closed local coefficient* of v at B is v|^cl_Q(B) = (v_{O'}(B))_{O' ∈ I^cl_d(Q)}.
3. E^cl_Q = { w|^cl_Q(B') : w ∈ W, B' ∈ Q }, and Ŵ^cl is the set of all v with v|^cl_Q(B) ∈ E^cl_Q for every orbit Q of closed tuples and every B ∈ Q.
4. The *variant* uses only the orbits O' whose pairs (a, B) satisfy B = dcl(b) for some sub-tuple b of a. It gives E^var_Q and the closure Ŵ^var.

**Example 1.4.** (a) In `paired` (Q × {0, 1} with the lexicographic order, the pairs and the lower points), let d = 1 and a = (q, 0). Then dcl(a) = {(q, 0), (q, 1)}. Its closed subsets are ∅ and dcl(a). The orbit Q of the closed pair has |I^cl_1(Q)| = 2: the lower point and the upper point of the pair. So v_{O'}({(q,0), (q,1)}) is v((q, 0)) or v((q, 1)), and the closed local coefficient at the pair is (v((q,0)), v((q,1))). The local coefficients of the note see only one point at a time. (b) In the ordered grid G2, let d = 2 and a = (y, z) with y = (r, s), z = (r', s'), r < r' and s < s'. Then dcl(a) = {r, r'} × {s, s'}, a rectangle with 4 points. It has 10 closed subsets: ∅, the 4 points, the 2 row pairs, the 2 column pairs, and the rectangle. Only 4 of them (∅, {y}, {z}, the rectangle) are closures of sub-tuples of a. The program prints these numbers (`closures grid2 2`, Section 3.1).

**Lemma 1.5. PROVED.** (1) W ⊆ W^eq ⊆ Ŵ^cl ⊆ Ŵ^var ⊆ Ŵ. (2) Ŵ^cl is the set of all v that satisfy the conditions of W^eq ([11a], Definition 1.4) at the imaginary orbits that are isomorphic to orbits of real tuples (the *real part* of W^eq). (3) If A has no algebraicity, then Ŵ^cl = Ŵ^var = Ŵ.

*Proof. Each closure is defined by conditions that are projections of the conditions of the closure before it.* We use [11a], Lemma 1.7 (3) (checked): a bijective G-map between imaginary orbits identifies their sets J_d and their conditions. 
(2) Let Q be the orbit of a closed tuple B. A G-map p : O → Q from an orbit O of d-tuples sends a to a tuple fixed by G_a, that is, to a closed tuple B' ⊆ dcl(a) in Q. The orbit of (a, p(a)) is an element of I^cl_d(Q), and every element of I^cl_d(Q) is the graph of such a map (if (a, B') and (a, B'') lie in one orbit, then B'' = g(B') with g ∈ G_a, so B'' = B'). So J_d(Q) = I^cl_d(Q), and the condition of W^eq at Q is the condition of Ŵ^cl at Q. Now let I be the orbit of any real tuple c. The map c' ↦ dcl(c') is a G-map from I onto the orbit of the closed tuple dcl(c). It is injective: if dcl(c') = dcl(c'') = D and c'' = g(c'), then g(D) = D, so g fixes D pointwise (it preserves <), and c'' = c'. So the condition at I is the condition at an orbit of closed tuples.
(1) W ⊆ W^eq is [11a], Lemma 1.6 (3), and W^eq ⊆ Ŵ^cl follows from (2). For Ŵ^cl ⊆ Ŵ^var: the variant coefficient is the projection pr of the closed coefficient onto the coordinates of the variant, and E^var_Q = pr(E^cl_Q). For Ŵ^var ⊆ Ŵ: let b be a tuple of length m ≤ d, Q its orbit and (O, ι) ∈ I_d(Q). Let B = dcl(b) and let κ give the positions of b in B. For a ∈ O with a ∘ ι = b, the pair (a, B) has B = dcl(a ∘ ι), so its orbit is a coordinate of the variant, and this orbit determines whether a ∈ O and a ∘ ι = B ∘ κ. So v_{O,ι}(b) = L(v|^var(B)) for a linear map L that depends only on (O, ι, κ) and the orbit of B. The orbit of (B, κ) depends only on Q, so L(E^var) = E_Q. Hence v ∈ Ŵ^var gives v|_Q(b) ∈ E_Q.
(3) With no algebraicity, dcl(X) = X for every finite X. So every finite set is closed, B ⊆ dcl(a) = a means that B = a ∘ ι for a unique ι, and B = dcl(B) is the closure of a sub-tuple of a. So the three sets of conditions coincide. ∎

**Corollary 1.6. PROVED.** (1) Suppose that every imaginary e is interdefinable with a finite set D_e of points (G_e = G_{D_e}; elimination of imaginaries, EI). Then W^eq = Ŵ^cl. (2) For each d, a sort O/~ of [11a], Lemma 1.7 (2), that is not real gives an imaginary that is not interdefinable with any finite set of points.

*Proof.* (1) For an imaginary orbit I and e ∈ I, the map g(e) ↦ g(D_e) (as increasing tuples) is well defined and injective, since g(e) = g'(e) if and only if g^{-1}g' ∈ G_e = G_{D_e}. So I is isomorphic to the orbit of the real tuple D_e, and the real part of W^eq is W^eq. Apply Lemma 1.5 (2). (2) If e ∈ O/~ were interdefinable with D, the map of (1) would make O/~ isomorphic to an orbit of real tuples. ∎

So the realness flags of the program test EI for the imaginaries that are defined by d points ("EI at level d"): if all sorts at level d are real, every imaginary e with G_a ⊆ G_e for some d-set a is interdefinable with a finite set of points.

The program checks every inclusion of Lemma 1.5 (1) and the equality of Lemma 1.5 (2) on every instance (column "failures" of the tables; it must be 0).

## 2. The program

The program is `experiments/local-coefficients/examples/acl14b_closed.rs`. Run it in `experiments/local-coefficients` with `cargo run --release --example acl14b_closed -- ARGS`. All linear algebra is exact over F_2, F_3 or F_5 (the crate's `field.rs` and `linalg.rs`).

### 2.1 Definable closure from the age

**Lemma 2.1. PROVED.** Let Y ⊆ A be finite, u ∈ A \ Y, and let s be the structure on Y ∪ {u}. Then u ∈ dcl(Y) if and only if the age of A contains no structure z on Y ∪ {u, u'} with u' ≠ u such that both z|_{Y ∪ {u}} and z|_{Y ∪ {u'}} equal s (by the map that fixes Y and sends u' to u). In such a z, u and u' lie in the same gap of Y, so they are neighbours in the order of z.

*Proof. Both directions use homogeneity.* If u ∉ dcl(Y), some g ∈ G_Y moves u to u'' ≠ u, and the structure on Y ∪ {u, u''} is such a z. Conversely, let z be such a structure. By the extension property of the homogeneous structure A, the inclusion of Y ∪ {u} extends to an embedding of z into A. The image u'' of u' is not u, and the map that fixes Y and sends u to u'' is an isomorphism of finite substructures. By homogeneity it extends to some g ∈ G_Y. So g moves u, and u ∉ dcl(Y). The type of u' over Y contains its order relations to the points of Y, so u' lies in the gap of Y that contains u. ∎

The program implements Lemma 2.1 with the theory's list of one-point extensions (`Closer::algebraic`). It computes dcl(x) of a finite structure x by adding, one at a time, a one-point extension whose new point is algebraic over the current points, until there is none (`Closer::closure`). Each added point lies in dcl(x), since dcl is transitive. When no one-point extension is algebraic, the current set is closed, since a point of dcl(current) outside it would give one. Inside the closed structure X = dcl(x), the closure of a subset Y is the set of the points u of X that are in Y or algebraic over Y (`Closer::dcl_in`), since dcl(Y) ⊆ X. By Lemma 1.2 (1), "algebraic" and "definable" agree.

### 2.2 The closures and the conditions

For a finite structure x (the support of a generator, or S) and each d-set a of x, the program computes dcl(a) inside X = dcl(x), all closed subsets B of dcl(a), and the sets dcl(b) for the sub-tuples b of a (`make_view`). The orbit of a pair (a, B) is given by the structure on a ∪ B with the positions of a and of B (`ckey`): by homogeneity, two such pairs lie in one G-orbit if and only if these data agree. For a generator g, E^cl_Q is spanned by the coefficients of g at the closed sets B ⊆ dcl(supp g) of orbit Q (`closed_data`): the coefficient maps are linear and equivariant, and the coefficient at B is 0 unless B ⊆ dcl(a) for a d-set a with g(a) ≠ 0. For v ∈ V_S, only the closed sets B ⊆ dcl(a) with a ⊆ S can give a non-zero coefficient; they lie in dcl(S). For each of them the program writes the condition "every linear function that vanishes on E^cl_Q vanishes on the coefficient of v at B" as linear equations in the coordinates of v (`closed_side`), in the same way as `local_side` of the crate does for Ŵ. The variant Ŵ^var uses the lists of the sets dcl(b) in place of the lists of all closed sets.

W ∩ V_S is computed by the criterion of Evans with the crate's `OmegaSpan` (method C of the README). For a Ramsey structure every set of translates gives a subspace of W ∩ V_S. Since W ⊆ Ŵ^cl (Lemma 1.5), the search stops when it reaches dim Ŵ^cl ∩ V_S; otherwise it visits all joint types, and then it gives W ∩ V_S exactly. An instance is *undecided* if a limit of the search is reached first (this never happened).

W^eq ∩ V_S is computed with the code of `imaginaries_tests.rs` ([11d], validated there), copied without change: the sorts O/~ for the orbits O of d-sets, their G-maps from orbits of d-sets, and the conditions at the sorts ([11a], Lemma 1.7 (2), (3), checked). The new function `real_flags` marks a sort O/~ as *real* if ~ is the kernel of a map a ↦ B(a), where B is a closed subset of dcl(a_0) for the d-set a_0 of O and B(a) is its copy in dcl(a). By the proof of Lemma 1.5 (2), these are exactly the sorts that are isomorphic to orbits of real tuples. The *real part* of W^eq ∩ V_S is computed with the conditions at the real sorts only.

### 2.3 The structures

Each structure is given by its age, as in the crate (`src/theory.rs`). The points of a finite structure are 0, …, n − 1 in the order <. The program `check THEORY` tests: (i) the one-point extensions agree with a brute force over all tuples that contain the new point, filtered by `admits` (`admits` is the definition of the age: a structure is admitted if and only if it is the encoding of a configuration of coordinates); (ii) the numbers of structures with 1, …, 6 points (1, …, 5 for Grid3 and the tree) agree with an independent count from the configurations; (iii) closure under substructures; (iv) one-point amalgamation over all bases with at most 3 points, and whether it is strong.

| name | structure | Ramsey age | algebraicity | EI | closure on points | unary coding set |
|---|---|---|---|---|---|---|
| `paired` | Q × {0,1}, lexicographic order, pairs, lower points (crate) | yes (a) | yes | yes (c) | unary | yes |
| `paired2` | the same, as a chain product (a second implementation) | yes (a) | yes | yes (c) | unary | yes |
| `triples` | Q × {0,1,2}, lexicographic order, triples, P_0, P_1 | yes (a) | yes | yes (c) | unary | yes |
| `pairedgraph` | random ordered graph × {0,1} | yes (a) | yes | yes (c) | unary | yes |
| `grid2` | G2 = (Q × Q; same row, same column, row order, column order, <_lex) | yes (b) | yes | no (d) | not unary | yes: rows and columns (e) |
| `grid3` | rows, columns and grid points as one sort (M = R ⊔ C ⊔ R × C) | yes (b) | yes | yes (e) | not unary | yes: R ∪ C (e) |
| `tree` | leaves and nodes of the convexly ordered binary branching C-relation | yes (f) | yes | OPEN ([12b], Proposition 3.4 and after it) | not unary | no ([12c], Proposition 7.1) |
| `ce` | CE = (Q², E, <_lex) | yes ([KPT], Theorem 6.6, Corollary 6.8) | no | no | unary (dcl(X) = X) | no ([11a], Proposition 4.7: no least supports) |
| `ord`, `graph` | (Q, <), random ordered graph | yes ([KPT], Theorems 6.5, 6.2 with 4.8) | no | yes | dcl(X) = X | yes: the points ([12c], Proposition 6.1) |

(a) *Chain products.* Let B be a homogeneous structure whose relations hold only on tuples of distinct points, and m ≥ 2. B × m is the set B × {0, …, m − 1} with the lexicographic order, unary predicates P_0, …, P_{m−2} for the index, the relation E "same block", and each relation of B lifted to tuples of points with distinct blocks. A partial isomorphism between finite substructures preserves E, the indices and the lifted relations, so it induces a partial isomorphism of B on the blocks; this extends to an automorphism α of B, and (b, i) ↦ (α(b), i) extends the partial isomorphism. So B × m is homogeneous, and Aut(B × m) ≅ Aut(B) as topological groups. If the age of B is a Ramsey class, Aut(B) is extremely amenable, hence so is Aut(B × m), and the age of B × m is a Ramsey class ([KPT], Theorem 4.8, used twice; I read Theorems 4.7, 4.8, 6.5 and Lemma 6.7 in `scratchpad/dl/kpt/kpt.txt`, lines 1087 to 1112 and 1318 to 1381). For B = Ord the age of B is a Ramsey class by [KPT], Theorem 6.5; for the random ordered graph by [KPT], Theorem 6.2. `paired` is Ord × 2.

(b) *The grids.* Let H = Aut(Q, <). Aut(G2) = Aut(Grid3) = H × H, acting coordinatewise: an automorphism permutes the rows and the columns and preserves their orders, and a grid point is the only point in its row and its column. A partial isomorphism between finite substructures induces increasing partial maps on the rows and on the columns that occur (for Grid3: as elements or as rows and columns of grid points), which extend to f, g ∈ H; so both structures are homogeneous. H × H is extremely amenable ([KPT], Theorem 6.5 and Lemma 6.7 (iii)), so both ages are Ramsey classes ([KPT], Theorem 4.8). This is also [11d], Lemma 3.2, for the grid in a smaller language with the same relations up to quantifier-free definitions.

(c) *EI for chain products.* If B has no algebraicity and least supports, then every open subgroup of Aut(B) is the pointwise stabiliser of a finite set of points ([12c], Proposition 6.1, (UC1) for 𝒞 = B, checked in [12c-check1]). The pointwise stabiliser of Y ⊆ B in Aut(B × m) is that of Y × {0}. So every imaginary of B × m is interdefinable with a finite set of points. Ord has least supports ([BKL14], Example 4.12, cited in `eg:least-supports` (1)), and so has the random ordered graph ([09], Section 3.3, checked in [09-check-judgement]). The closure of a finite set is the union of the blocks of its points, so it is unary.

(d) *G2 has no EI.* The row r of a point is an imaginary with stabiliser {(f, g) : f(r) = r}. A finite set of points fixed by this group is empty (g is arbitrary), and the stabiliser of ∅ is not this group.

(e) **Lemma 2.2 (grids). PROVED.** Every open subgroup K of H × H is H_E × H_F for finite sets E, F ⊆ Q. So the set R ∪ C of the rows and the columns is a unary coding set for G2 and for Grid3 ([12c], Definition 2.2), and Grid3 eliminates imaginaries to finite sets of its elements.

*Proof. Goursat's argument with "Fact F" of [12c].* Fact F ([12c], proof of Proposition 6.2, checked): every subgroup of H that contains H_{E_0} (E_0 finite) is H_{E'} for some E' ⊆ E_0, and H_{E} = H_{E'} only if E = E'. Let K ⊇ H_{E_0} × H_{F_0}. Let K_1 = {f : (f, 1) ∈ K} and P_1 = {f : (f, g) ∈ K for some g}. Both contain H_{E_0}, so K_1 = H_{E_1} and P_1 = H_{E_2} with E_2 ⊆ E_1 (since K_1 ⊆ P_1). K_1 is normal in P_1: if (f, g) ∈ K and (k, 1) ∈ K, then (f k f^{-1}, 1) ∈ K. For f ∈ P_1, f H_{E_1} f^{-1} = H_{f(E_1)}, so f(E_1) = E_1 by Fact F, and f fixes E_1 pointwise since it preserves <. So H_{E_2} ⊆ H_{E_1}, and E_1 ⊆ E_2 because H_{E_2} fixes only the points of E_2 (Fact F). Hence K_1 = P_1. In the same way K_2 = P_2 = H_F for the second factor. Then K ⊆ P_1 × P_2 = K_1 × K_2 ⊆ K. So K = H_{E_1} × H_F. This is the pointwise stabiliser of the rows E_1 and the columns F; this gives (UC1) and EI for Grid3. (UC2): H_E × H_F fixes a row r only if r ∈ E, and a column only if it is in F. (UC3) is clear. ∎

(f) *The tree.* Aut(T) = Aut(A_C) as topological groups (every automorphism of A_C extends uniquely to the nodes, which are classes of pairs of leaves, and preserves the in-order). The age of A_C is a Ramsey class ([Bod12], Example 8.1.8, CITED in [11b], Section 4.2, checked in [11b-check]), so Aut(T) is extremely amenable and, if T is homogeneous, its age is a Ramsey class ([KPT], Theorem 4.8). Homogeneity: the relations U_N, R and < on a finite set X determine its meet-closure with the tree order and the sides (the program reconstructs it in `Tree::decode`), and an isomorphism of finite meet-closed configurations with sides extends to an automorphism (realise each node by two leaves in its two cones and use the homogeneity of A_C). I did not write this argument in full detail; the computational checks of Section 3.1 (extensions against the brute force up to 3 points, the count 2, 8, 52, 408, 3552 against an independent recursion, heredity, amalgamation) support it. So the Ramsey property of the age of `tree` is PROVED only up to this homogeneity argument, and the results on `tree` that use the criterion of Evans carry this caveat.

**Checks on every instance.** The program verifies Ŵ^cl ⊆ Ŵ^var ⊆ Ŵ, W ⊆ W^eq ⊆ (real part of W^eq), W ⊆ Ŵ^cl, and (real part of W^eq) = Ŵ^cl. A violation is counted in the column "failures" of the tables. The last check compares two independent computations: `closed_side` works with closures of finite structures, and the real part works with compositions of pair types and their kernels. **No failure occurred in any run.**

## 3. Results

All commands are run in `experiments/local-coefficients` as `RAYON_NUM_THREADS=2 ./target/release/examples/acl14b_closed ARGS` after `cargo build --release --example acl14b_closed`. The full logs of the batch runs are in `scratchpad/14b/batch*.log` (scratchpad directory of this session). The binary was rebuilt three times while the batches ran; the rebuilds only added commands (`h4`, `h9tree`, `rowsums`), the theory `tree` and the variable `BRUTE_MAX`, and did not change the code of `run` and `sample`.

### 3.1 Checks of the theories (`check THEORY`)

| theory | extensions = brute force (structures with ≤ k points) | numbers of structures with 1, 2, … points | independent count | hereditary | amalgamation | strong |
|---|---|---|---|---|---|---|
| `paired` | yes (k = 4) | 2, 5, 12, 29, 70, 169 | Pell numbers: equal | yes | yes | no |
| `paired2` | yes (k = 4) | 2, 5, 12, 29, 70, 169 | equal | yes | yes | no |
| `triples` | yes (k = 4) | 3, 12, 46, 177, 681, 2620 | a_k = 3a_{k−1} + 3a_{k−2} + a_{k−3}: equal | yes | yes | no |
| `pairedgraph` | yes (k = 4) | 2, 9, 72, 1122, 34864, 2180616 | blocks of size 1 or 2 with a graph on the blocks: equal | yes | yes | no |
| `grid2` | yes (k = 3) | 1, 4, 24, 196, 2016, 24976 | inclusion–exclusion over unused rows and columns: equal; also equal to [11d] | yes | yes | no |
| `grid3` | yes (k = 2) | 3, 13, 83, 701, 7363 | inclusion–exclusion: equal | yes | yes | no |
| `tree` | yes (k = 3, with `BRUTE_MAX=2`) | 2, 8, 52, 408, 3552 | recursion over meet-closures: equal | yes | yes | no |
| `ce` | yes (k = 4) | 1, 2, 4, 8, 16, 32 | 2^{k−1}: equal | yes | yes | yes |

Heredity is checked on structures with at most 5 points (4 for `grid3`), amalgamation over bases with at most 3 points. Strong amalgamation fails exactly for the structures with algebraicity, as it must ([Bod12], Theorem 3.2.3, via `thm:no-algebraicity-strong-amalgamation`).

**The closures** (`closures THEORY D`). In `paired` (d = 1) the closure of a point is its pair; there are 2 orbits of closed tuples, ∅ and the pairs, with |I^cl_1| = 2 each. In G2 with d = 2 there are 4 orbits of increasing pairs; for the two orbits with different rows and columns the closure is a rectangle with 4 points (non-unary). The orbits of closed tuples and the sizes |I^cl_2(Q)| are: ∅: 4; a point: 12; a row pair: 5; a column pair: 5; a rectangle: 2. These are exactly the numbers |J_2(P_{i,j})| of [11d], R12, for (i, j) = (0,0), (1,1), (1,2), (2,1), (2,2), as Lemma 1.5 (2) predicts. In the tree with d = 2 there are 8 orbits of pairs; for 4 of them (two leaves, two incomparable nodes, a leaf and a node whose cone does not contain it, in two orders) the closure contains the meet (non-unary).

**Real sorts** (`sorts THEORY D`; Corollary 1.6 (2)). Numbers of sorts O/~ and of real ones:

| structure | d = 1 | d = 2 | d = 3 |
|---|---|---|---|
| `paired` | 4, all real | 18, all real | 80, all real (165.7 s) |
| `triples` | 6, all real | 42, all real | – |
| `pairedgraph` | 4, all real | – | – |
| G2 | 4, 2 real | 48, 28 real | – |
| Grid3 | 8, all real | 100, all real | – |
| tree | 4, all real | 44, all real | – |
| CE | 3, 2 real | 14, 8 real | – |

This agrees with EI for the chain products and Grid3 (Section 2.3 (c), Lemma 2.2), and with its failure for G2 and CE. For G2 at d = 2 the 28 real sorts are exactly those of the types P_{i,j} of [11d], Lemma 3.3, with i, j ≥ 1 or i = j = 0 (10 on each of the two orbits with different rows and columns, 4 on each of the other two orbits); the 20 others keep only rows or only columns.

### 3.2 `paired` (EI, unary closure): (H4) and the runs

**(H4).** Command `h4`. W is generated by x_0 − x_1 for a pair x_0 < x_1, so W = {v : v(x_0) + v(x_1) = 0 for every pair}. Output (for each field):

```text
(H4) over F_2: for all 118 structures S with 1 to 5 points, dim W ∩ V_S = dim Ŵ^cl ∩ V_S = #pairs in S and dim Ŵ ∩ V_S = |S| − 1: true; W ≠ Ŵ on 115 of them
(H4) over F_3: (the same line)
(H4) over F_5: (the same line)
```

This agrees with a direct proof: E^cl at the orbit of the closed pairs is spanned by (1, −1), so Ŵ^cl is exactly W; and E_Q of the note is F at each orbit of points and the span of (1, −1) at ∅, so Ŵ is the space of the vectors with sum 0. **(H4) is correct.**

**Runs.** The table lists, for each run, the numbers of instances (single generators up to a scalar, or random sets, against all structures S of the given sizes) with a strict inclusion between the spaces. "W < Ŵ" means dim W ∩ V_S < dim Ŵ ∩ V_S, and so on.

| command | d | field | instances | undecided | W < Ŵ | W < Ŵ^var | W < Ŵ^cl | W < W^eq | W^eq < Ŵ^cl | Ŵ^cl < Ŵ^var | Ŵ^var < Ŵ | failures | seconds | generators; S |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `acl14b_closed run paired 1 2 4 5 eq` | 1 | F_2 | 5664 | 0 | 228 | 0 | 0 | 0 | 0 | 0 | 228 | 0 | 8.4 | all single, ≤ 4 points; S ≤ 5 points |
| `acl14b_closed run paired 1 3 4 5 eq` | 1 | F_3 | 34456 | 0 | 686 | 0 | 0 | 0 | 0 | 0 | 686 | 0 | 65.0 | all single, ≤ 4 points; S ≤ 5 points |
| `acl14b_closed run paired 1 5 4 5 eq` | 1 | F_5 | 244260 | 0 | 2292 | 0 | 0 | 0 | 0 | 0 | 2292 | 0 | 747.4 | all single, ≤ 4 points; S ≤ 5 points |
| `acl14b_closed run paired 2 2 4 5 eq` | 2 | F_2 | 144072 | 0 | 15946 | 0 | 0 | 0 | 0 | 0 | 15946 | 0 | 352.2 | all single, ≤ 4 points; S ≤ 5 points |
| `acl14b_closed run paired 2 3 3 5 eq` | 2 | F_3 | 14500 | 0 | 1192 | 0 | 0 | 0 | 0 | 0 | 1192 | 0 | 14.9 | all single, ≤ 3 points; S ≤ 5 points |
| `acl14b_closed run paired 2 5 3 5 eq` | 2 | F_5 | 39556 | 0 | 3408 | 0 | 0 | 0 | 0 | 0 | 3408 | 0 | 49.5 | all single, ≤ 3 points; S ≤ 5 points |
| `acl14b_closed sample paired 2 3 4 5 300 1 eq 7` | 2 | F_3 | 34800 | 0 | 4703 | 0 | 0 | 0 | 0 | 0 | 4703 | 0 | 145.8 | 300 random sets of 1, 4 points; S ≤ 5 points |
| `acl14b_closed sample paired 2 5 4 5 200 1 eq 8` | 2 | F_5 | 23200 | 0 | 2696 | 0 | 0 | 0 | 0 | 0 | 2696 | 0 | 90.8 | 200 random sets of 1, 4 points; S ≤ 5 points |
| `acl14b_closed sample paired 2 3 4 5 150 2 eq 9` | 2 | F_3 | 17400 | 0 | 2678 | 0 | 0 | 0 | 0 | 0 | 2678 | 0 | 203.6 | 150 random sets of 2, 4 points; S ≤ 5 points |
| `acl14b_closed run paired 3 2 4 5 eq` | 3 | F_2 | 36741 | 0 | 544 | 0 | 0 | 0 | 0 | 0 | 544 | 0 | 327.3 | all single, ≤ 4 points; S ≤ 5 points |
| `acl14b_closed run paired 3 3 4 5 eq` | 3 | F_3 | 117216 | 0 | 1312 | 0 | 0 | 0 | 0 | 0 | 1312 | 0 | 794.1 | all single, ≤ 4 points; S ≤ 5 points |
| `acl14b_closed sample paired 3 5 4 5 300 1 eq 10` | 3 | F_5 | 33300 | 0 | 468 | 0 | 0 | 0 | 0 | 0 | 468 | 0 | 591.1 | 300 random sets of 1, 4 points; S ≤ 5 points |
| `acl14b_closed sample paired 3 2 5 5 150 1 eq 11` | 3 | F_2 | 16650 | 0 | 696 | 0 | 0 | 0 | 0 | 0 | 696 | 0 | 418.1 | 150 random sets of 1, 5 points; S ≤ 5 points |
| `acl14b_closed sample paired 3 3 5 5 100 2 eq 12` | 3 | F_3 | 11100 | 0 | 646 | 0 | 0 | 0 | 0 | 0 | 646 | 0 | 354.0 | 100 random sets of 2, 5 points; S ≤ 5 points |

So, for `paired`, d = 1, 2, 3 and F_2, F_3, F_5: **no instance has W ≠ Ŵ^cl, while W ≠ Ŵ in many instances**; W = W^eq = Ŵ^cl = Ŵ^var everywhere. The sorts are all real (`sorts paired 1`: 4 of 4; `sorts paired 2`: 18 of 18; `sorts paired 3`: 80 of 80), as EI predicts (Corollary 1.6).

### 3.3 Row sums: G2 against Grid3

The same group H × H acts on G2 (atoms: the grid points) and on Grid3 (atoms: rows, columns and grid points). G2 has no EI; Grid3 has EI (Lemma 2.2).

**(H7), d = 1 in G2.** Command `rowsum`. W is generated by a − b for two points a < b of one row; so W is the space of the vectors with all row sums 0 (every such vector with finite support is a combination of differences inside rows, and these differences form one orbit). At d = 1 the closure of a point is the point, so Ŵ^cl = Ŵ. Output (F_2; F_3 gives the same numbers):

```text
| G2 | 1 | F_2 | a − b, a and b in one row; S ≤ 4 points | 225 | 0 | 221 | 221 | 221 | 0 | 221 | 0 | 0 | 0 | 0.6 |
  dim W ∩ V_S = |S| − #rows(S) and dim Ŵ^cl ∩ V_S = dim Ŵ ∩ V_S = |S| − 1 for all 225 structures S with 1 to 4 points: true
```

(columns as in Section 3.2: W < Ŵ in 221 instances, W < Ŵ^cl in 221, W < W^eq in 0, W^eq < Ŵ^cl in 221). So W ≠ Ŵ^cl and W = W^eq on these instances. **The example of (H7) is correct.** The imaginary "row" is not interdefinable with a finite set of points, so no closed tuple sees the row sums; the imaginary local coefficient at the row is the row sum.

**d = 2 in G2.** Command `rowsums`. W is generated by (a, b) − (c, e) for a < b < c < e in one row. So W is contained in the space of the vectors on the pairs inside rows whose sum over the pairs of each row is 0. Output:

```text
| G2 | 2 | F_2 | (a, b) − (c, e), a < b < c < e in one row; S ≤ 4 points | 224 | 0 | 13 | 13 | 13 | 0 | 13 | 0 | 0 | 0 | 36.8 |
  first instance with W < Ŵ^cl: S = the four corners of a rectangle (dims: W 0, W^eq 0, Ŵ^cl 1, Ŵ^var 1, Ŵ 1, |V_S| 6)
```

(F_3: the same numbers.) For S a rectangle, the vector (row pair of the first row) − (row pair of the second row) lies in Ŵ^cl but not in W. So the phenomenon of (H7) occurs also at d = 2, where G2 has non-trivial closures.

**All generators in G2** (batch 2). The columns are as in Section 3.2: the command, d, the field, the numbers of instances, undecided instances, and instances with W < Ŵ, W < Ŵ^var, W < Ŵ^cl, W < W^eq, W^eq < Ŵ^cl, Ŵ^cl < Ŵ^var, Ŵ^var < Ŵ, failures, seconds, and the generators and test sets.

| command | d | field | instances | undecided | W < Ŵ | W < Ŵ^var | W < Ŵ^cl | W < W^eq | W^eq < Ŵ^cl | Ŵ^cl < Ŵ^var | Ŵ^var < Ŵ | failures | seconds | generators; S |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `acl14b_closed run grid2 1 2 4 4 eq` | 1 | F_2 | 50625 | 0 | 6412 | 6412 | 6412 | 0 | 6412 | 0 | 0 | 0 | 832.2 | all single, ≤ 4 points; S ≤ 4 points |
| `acl14b_closed run grid2 1 3 3 4 eq` | 1 | F_3 | 23625 | 0 | 884 | 884 | 884 | 0 | 884 | 0 | 0 | 0 | 70.5 | all single, ≤ 3 points; S ≤ 4 points |
| `acl14b_closed run grid2 1 5 3 4 eq` | 1 | F_5 | 90225 | 0 | 1768 | 1768 | 1768 | 0 | 1768 | 0 | 0 | 0 | 296.2 | all single, ≤ 3 points; S ≤ 4 points |
| `acl14b_closed run grid2 2 2 3 4 eq` | 2 | F_2 | 22400 | 0 | 2530 | 2530 | 26 | 0 | 26 | 2504 | 0 | 0 | 67.1 | all single, ≤ 3 points; S ≤ 4 points |
| `acl14b_closed run grid2 2 3 3 4 eq` | 2 | F_3 | 54656 | 0 | 4852 | 4852 | 52 | 0 | 52 | 4800 | 0 | 0 | 122.5 | all single, ≤ 3 points; S ≤ 4 points |
| `acl14b_closed sample grid2 2 5 3 4 150 1 eq 11` | 2 | F_5 | 33600 | 0 | 3094 | 3094 | 39 | 0 | 39 | 3055 | 0 | 0 | 99.8 | 150 random sets of 1, 3 points; S ≤ 4 points |
| `acl14b_closed sample grid2 2 2 4 4 60 1 eq 12` | 2 | F_2 | 13440 | 0 | 3190 | 3190 | 1534 | 0 | 1534 | 1656 | 0 | 0 | 362.7 | 60 random sets of 1, 4 points; S ≤ 4 points |
| `acl14b_closed sample grid2 2 3 3 4 60 2 eq 13` | 2 | F_3 | 13440 | 0 | 2646 | 2646 | 803 | 0 | 803 | 1843 | 0 | 0 | 120.8 | 60 random sets of 2, 3 points; S ≤ 4 points |

In every instance W = W^eq (in agreement with [11d], Theorem 3.4, and [12c], Theorem 5.3 with Lemma 2.2), and every instance with W ≠ Ŵ^cl has W^eq ≠ Ŵ^cl. At d = 1 the closure of a point is the point, so Ŵ^cl = Ŵ^var = Ŵ. At d = 2 the closed coefficients see much more than the local coefficients of the note (for single generators with at most 3 points over F_2: W < Ŵ in 2530 instances, but W < Ŵ^cl only in 26), and the variant sees almost nothing more (Ŵ^var = Ŵ on all instances). The run over F_2 with K = 3 and S ≤ 4 has the same number of instances (22 400) and the same number of instances with W ≠ Ŵ (2530) as the run R12 of [11d] with the same parameters.

**d = 1 in Grid3.** Same command. W is generated by p − q for two grid points p < q of one row, so W is the space of the vectors on the grid points with all row sums 0. Output:

```text
| Grid3 | 1 | F_2 | p − q, p < q grid points in one row; S ≤ 4 elements | 800 | 0 | 662 | 662 | 0 | 0 | 0 | 662 | 0 | 0 | 4.7 |
```

(F_3: the same numbers.) So W = Ŵ^cl on all 800 instances, while W ≠ Ŵ on 662 of them. The closed set {r} (a row element) lies in dcl(p) for every grid point p of the row r, and the closed coefficient at {r} is the row sum. The variant does not see {r} (for d = 1 its sets are ∅ and dcl(p) = {p, r, c}), so Ŵ^var = Ŵ on these instances.

### 3.4 Grid3 (EI, non-unary closure, unary coding set of points)

`sorts grid3 1`: 8 sorts, all real; `sorts grid3 2`: 100 sorts, all real (89.8 seconds). This agrees with Lemma 2.2 (EI). The runs:

| command | d | field | instances | undecided | W < Ŵ | W < Ŵ^var | W < Ŵ^cl | W < W^eq | W^eq < Ŵ^cl | Ŵ^cl < Ŵ^var | Ŵ^var < Ŵ | failures | seconds | generators; S |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `acl14b_closed run grid3 1 2 3 4 eq` | 1 | F_2 | 79200 | 0 | 17073 | 17073 | 0 | 0 | 0 | 17073 | 0 | 0 | 179.5 | all single, ≤ 3 points; S ≤ 4 points |
| `acl14b_closed sample grid3 1 3 3 4 60 1 eq 30` | 1 | F_3 | 48000 | 0 | 4164 | 4164 | 0 | 0 | 0 | 4164 | 0 | 0 | 184.7 | 60 random sets of 1, 3 points; S ≤ 4 points |
| `acl14b_closed run grid3 1 5 2 4 eq` | 1 | F_5 | 44000 | 0 | 7180 | 7180 | 0 | 0 | 0 | 7180 | 0 | 0 | 50.0 | all single, ≤ 2 points; S ≤ 4 points |
| `acl14b_closed run grid3 2 2 3 3 eq` | 2 | F_2 | 33120 | 0 | 288 | 264 | 0 | 0 | 0 | 264 | 24 | 0 | 149.3 | all single, ≤ 3 points; S ≤ 3 points |
| `acl14b_closed run grid3 2 3 3 3 eq` | 2 | F_3 | 80928 | 0 | 528 | 480 | 0 | 0 | 0 | 480 | 48 | 0 | 195.7 | all single, ≤ 3 points; S ≤ 3 points |
| `acl14b_closed sample grid3 2 2 3 4 60 1 eq 31` | 2 | F_2 | 47820 | 0 | 1307 | 1307 | 0 | 0 | 0 | 1307 | 0 | 0 | 324.1 | 60 random sets of 1, 3 points; S ≤ 4 points |
| `acl14b_closed sample grid3 2 3 4 4 30 1 eq 32` | 2 | F_3 | 23910 | 0 | 2034 | 2034 | 0 | 0 | 0 | 2034 | 0 | 0 | 323.5 | 30 random sets of 1, 4 points; S ≤ 4 points |

(The run `run grid3 1 3 3 4 eq`, about 289 000 instances, was stopped by me after 20 minutes to save time and replaced by the sample with seed 30.) So **no instance has W ≠ Ŵ^cl in Grid3**, at d = 1 and d = 2, while W ≠ Ŵ in many instances. The variant fails often (Ŵ^cl < Ŵ^var), since the closure is not unary: at d = 1 the closed sets {row} and {column} lie in dcl(p) for a grid point p, but they are not closures of sub-tuples of (p).

### 3.5 The tree T (C-relation with its nodes): EI at levels 1 and 2

Commands `sorts tree 1` and `sorts tree 2` (single thread). Output (first lines):

```text
tree, d = 1: 2 orbits of d-sets, 4 sorts, 4 real (0.0 seconds)
tree, d = 2: 8 orbits of d-sets, 44 sorts, 44 real (123.6 seconds)
```

At level 1 the sorts are the leaves, the nodes and the one-point sort twice; this agrees with the primitivity of G on the leaves and on the nodes ([12b], (F6) and Lemma 5.2 (1)). At level 2, the orbit of the pairs of leaves carries 7 sorts, with 1, 3, 3, 5, 5, 9 and 43 pair types; this agrees with [12b], Lemma 5.2 (3) (exactly seven invariant equivalence relations: equality, R_1, R_2, same x, same y, same meet, all), and the flags and the nodes that code them are now elements of T. At level 2 every one of the 44 sorts O/~ (on the 8 orbits of pairs) is real. By Corollary 1.6 (2) and [11a], Lemma 1.7 (2): **every imaginary of T that is defined by two elements of T is interdefinable with a finite set of elements (EI at level 2), and W^eq = Ŵ^cl for every W at levels 1 and 2** (COMPUTED). This is new evidence for EI of the tree, the question of [12b] after Proposition 3.4, at the first two levels. With [12c], Proposition 7.1 (no unary coding set), T is a structure of exactly the open class of (H8) up to level 2 (Ramsey age up to the homogeneity argument of Section 2.3 (f); EI at levels ≤ 2; non-unary closure; no unary coding set).

**Runs on the tree** (batch 5; the criterion of Evans is exact here up to the homogeneity argument of Section 2.3 (f)):

| command | d | field | instances | undecided | W < Ŵ | W < Ŵ^var | W < Ŵ^cl | W < W^eq | W^eq < Ŵ^cl | Ŵ^cl < Ŵ^var | Ŵ^var < Ŵ | failures | seconds | generators; S |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `acl14b_closed run tree 1 2 3 4 eq` | 1 | F_2 | 29140 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 415.7 | all single, ≤ 3 points; S ≤ 4 points |
| `acl14b_closed run tree 1 3 3 3 eq` | 1 | F_3 | 14012 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 66.9 | all single, ≤ 3 points; S ≤ 3 points |
| `acl14b_closed run tree 2 2 3 3 eq` | 2 | F_2 | 12960 | 0 | 120 | 120 | 0 | 0 | 0 | 120 | 0 | 0 | 96.9 | all single, ≤ 3 points; S ≤ 3 points |
| `acl14b_closed run tree 2 3 3 3 eq` | 2 | F_3 | 31680 | 0 | 232 | 232 | 0 | 0 | 0 | 232 | 0 | 0 | 105.0 | all single, ≤ 3 points; S ≤ 3 points |
| `acl14b_closed sample tree 2 2 3 4 60 1 eq 41` | 2 | F_2 | 28080 | 0 | 919 | 919 | 0 | 0 | 0 | 919 | 0 | 0 | 121.8 | 60 random sets of 1, 3 points; S ≤ 4 points |
| `acl14b_closed sample tree 2 3 4 4 30 1 eq 42` | 2 | F_3 | 14040 | 0 | 451 | 451 | 0 | 0 | 0 | 451 | 0 | 0 | 321.8 | 30 random sets of 1, 4 points; S ≤ 4 points |

So **no instance has W ≠ Ŵ^cl in the tree**, at d = 1 and d = 2, and W = W^eq on every instance (by EI at level 2, W^eq = Ŵ^cl here). At d = 1 even W = Ŵ on all instances: the closure of a single element is the element itself, so Ŵ^cl = Ŵ at d = 1. At d = 2 there are instances with W ≠ Ŵ (the closure of two leaves contains their meet), and the variant is never better than Ŵ (Ŵ^var = Ŵ on all instances). These are the first computations for a structure of the open class of (H8); they find no counterexample to "W = Ŵ^cl" at levels 1 and 2 (generators with at most 4 elements, S with at most 4 elements).

### 3.6 The instances of (H9), and the variant

Command `h9` (F_2 and F_3, identical answers) and `h9tree`. In each line, Y is minimal with x ∈ dcl(Y) \ Y, y is the tuple of Y, y' the tuple of (Y \ {y_i}) ∪ {x}, W is generated by y − y', and v = y − g(y') for some g ∈ Aut(A / Y \ {y_i}) with g(x) ≠ x. The program builds S = Y ∪ {g(x)} and decides v ∈ W (Evans), v ∈ W^eq (where computed), v ∈ Ŵ^cl, v ∈ Ŵ^var and v ∈ Ŵ.

| structure, d | Y, x, y_i | cases (position of g(x)) | v ∈ W | v ∈ W^eq | v ∈ Ŵ^cl | v ∈ Ŵ^var | v ∈ Ŵ |
|---|---|---|---|---|---|---|---|
| `paired`, 1 | {x_0}, x = x_1 (its partner) | g(x) above or below x_0 | no | no | no | no | yes |
| `triples`, 1 | {x_0}, x = x_1 or x_2 | above or below x_0 | no | no | no | no | yes |
| G2, 2 | {y, z} with different rows and columns; x = (row of y, column of z); y_i = z | g(x) in the row of y, column above that of y (two cases) | no | – | no | yes | yes |
| G2, 2 | the same with y_i = y and x' = (row of z, column of y) | g(x') in the row of z, column below that of z (two cases) | no | – | no | yes | yes |
| Grid3, 2 | {r, c} (a row and a column), x = (r, c); y_i = c | g(x) in row r, column above or below c | no | – | no | no | yes |
| tree, 2 | {x, y} (leaves), n = meet(x, y); y_i = y (y' = (x, n)) or y_i = x (y' = (n, y)) | g(n) an ancestor of x (or of y) above or below n | no | – | no | yes | yes |

So in every instance v ∈ Ŵ \ W, as (H9) claims. The vector v is not in Ŵ^cl: the closed coefficient at a closed set that contains x (for example {y, x} in G2, which is closed but is not the closure of a sub-tuple of y) separates v from W. In G2 and in the tree the variant does not separate them.

**Bookkeeping of positions.** `h9` also tries, in G2, the configurations in which the moved point lies on the other side (column of g(x) below that of y when y_i = z; column of g(x') above that of z when y_i = y). These are not of the form g(y') with g an automorphism that fixes Y \ {y_i}: such a g preserves the order, so g(x) stays on the same side of the fixed points. For these vectors the program finds v ∉ Ŵ (and v ∉ W). So the sketch of (H9) needs g to be an automorphism; replacing x by any point of the same type over Y \ {y_i} without the order does not work. In all tested cases y and y' lie in different orbits (in `paired` and `triples` the indices differ; in G2 the pair y has different rows and columns and y' lies in one row or one column; in Grid3 and the tree the sorts of the entries differ). I did not find a case in which y and y' lie in one orbit; in a structure in a finite relational language with a linear order this case needs x ∈ dcl(Y) with Y and (Y \ {y_i}) ∪ {x} of the same type.

**The variant.** Ŵ^var ≠ Ŵ^cl in G2 (d = 2), in Grid3 (d = 1, Section 3.3) and in the tree (d = 2), and in each case already for subspaces W with W = Ŵ^cl. So the variant does not give the same closure in general. In the chain products (`paired`, `triples`, `pairedgraph`) the two closures agree on all instances; this is a general fact for these structures: **if the closure is unary and symmetric (u ∈ dcl(x) implies dcl(u) = dcl(x)), then every closed B ⊆ dcl(a) equals dcl(b) for the sub-tuple b of the entries of a in B**, since each u ∈ B lies in dcl(x) for an entry x of a, and then x ∈ dcl(u) ⊆ B. (PROVED.) In Grid3 the closure of a grid point contains its row, but the closure of the row does not contain the point, and the variant fails there already at d = 1.

### 3.7 More structures with EI and a unary closure (item 3), and the controls (item 5)

**Q × {0, 1, 2}** (`triples`; algebraicity, EI, unary closure, d ≤ 2), **the random ordered graph × {0, 1}** (`pairedgraph`; d ≤ 2) and **the second implementation of `paired`** (`paired2`). `run paired2 1 3 3 4 eq` and `run paired 1 3 3 4 eq` give the same numbers (2880 instances, 90 with W ≠ Ŵ), a check of the chain-product code against the crate's `PairedOrder`.

| command | d | field | instances | undecided | W < Ŵ | W < Ŵ^var | W < Ŵ^cl | W < W^eq | W^eq < Ŵ^cl | Ŵ^cl < Ŵ^var | Ŵ^var < Ŵ | failures | seconds | generators; S |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `acl14b_closed run triples 1 2 4 4 eq` | 1 | F_2 | 56644 | 0 | 6660 | 0 | 0 | 0 | 0 | 0 | 6660 | 0 | 32.5 | all single, ≤ 4 points; S ≤ 4 points |
| `acl14b_closed run triples 1 3 3 4 eq` | 1 | F_3 | 50218 | 0 | 6642 | 0 | 0 | 0 | 0 | 0 | 6642 | 0 | 14.7 | all single, ≤ 3 points; S ≤ 4 points |
| `acl14b_closed sample triples 1 5 4 4 200 1 eq 20` | 1 | F_5 | 47600 | 0 | 7298 | 0 | 0 | 0 | 0 | 0 | 7298 | 0 | 36.1 | 200 random sets of 1, 4 points; S ≤ 4 points |
| `acl14b_closed run triples 2 2 3 4 eq` | 2 | F_2 | 46060 | 0 | 1008 | 0 | 0 | 0 | 0 | 0 | 1008 | 0 | 41.5 | all single, ≤ 3 points; S ≤ 4 points |
| `acl14b_closed sample triples 2 3 3 4 200 1 eq 21` | 2 | F_3 | 47000 | 0 | 1120 | 0 | 0 | 0 | 0 | 0 | 1120 | 0 | 41.9 | 200 random sets of 1, 3 points; S ≤ 4 points |
| `acl14b_closed sample triples 2 5 4 4 100 1 eq 22` | 2 | F_5 | 23500 | 0 | 1138 | 0 | 0 | 0 | 0 | 0 | 1138 | 0 | 28.7 | 100 random sets of 1, 4 points; S ≤ 4 points |
| `acl14b_closed sample triples 2 2 4 4 100 2 eq 23` | 2 | F_2 | 23500 | 0 | 2414 | 0 | 0 | 0 | 0 | 0 | 2414 | 0 | 32.5 | 100 random sets of 2, 4 points; S ≤ 4 points |
| `acl14b_closed run paired2 1 3 3 4 eq` | 1 | F_3 | 2880 | 0 | 90 | 0 | 0 | 0 | 0 | 0 | 90 | 0 | 0.6 | all single, ≤ 3 points; S ≤ 4 points |
| `acl14b_closed run pairedgraph 1 2 3 3 eq` | 1 | F_2 | 6889 | 0 | 80 | 0 | 0 | 0 | 0 | 0 | 80 | 0 | 44.6 | all single, ≤ 3 points; S ≤ 3 points |
| `acl14b_closed run pairedgraph 1 3 2 4 eq` | 1 | F_3 | 24100 | 0 | 2404 | 0 | 0 | 0 | 0 | 0 | 2404 | 0 | 104.3 | all single, ≤ 2 points; S ≤ 4 points |
| `acl14b_closed run pairedgraph 2 2 3 3 eq` | 2 | F_2 | 24057 | 0 | 64 | 0 | 0 | 0 | 0 | 0 | 64 | 0 | 971.0 | all single, ≤ 3 points; S ≤ 3 points |
| `acl14b_closed sample pairedgraph 2 3 3 3 100 1 eq 24` | 2 | F_3 | 8100 | 0 | 48 | 0 | 0 | 0 | 0 | 0 | 48 | 0 | 834.9 | 100 random sets of 1, 3 points; S ≤ 3 points |

**Controls.** `paired` is the known negative control for Ŵ (Section 3.2: W ≠ Ŵ in many instances, as in the README of the crate). CE has no algebraicity, so Ŵ^cl = Ŵ^var = Ŵ (Lemma 1.5 (3)); the program finds exactly this (columns Ŵ^cl < Ŵ^var and Ŵ^var < Ŵ are 0), together with W ≠ Ŵ in some instances and W = W^eq in all of them. This is **(H6)**: closed tuples do not replace least supports. Ord and the random ordered graph (no algebraicity, least supports) give W = Ŵ^cl = Ŵ on every instance (`cor:ramsey-main`).

| command | d | field | instances | undecided | W < Ŵ | W < Ŵ^var | W < Ŵ^cl | W < W^eq | W^eq < Ŵ^cl | Ŵ^cl < Ŵ^var | Ŵ^var < Ŵ | failures | seconds | generators; S |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `acl14b_closed run ce 1 2 4 5 eq` | 1 | F_2 | 465 | 0 | 78 | 78 | 78 | 0 | 78 | 0 | 0 | 0 | 0.3 | all single, ≤ 4 points; S ≤ 5 points |
| `acl14b_closed run ce 1 3 4 5 eq` | 1 | F_3 | 2635 | 0 | 182 | 182 | 182 | 0 | 182 | 0 | 0 | 0 | 1.5 | all single, ≤ 4 points; S ≤ 5 points |
| `acl14b_closed run ce 2 2 4 5 eq` | 2 | F_2 | 10380 | 0 | 1808 | 1808 | 1808 | 0 | 1808 | 0 | 0 | 0 | 12.9 | all single, ≤ 4 points; S ≤ 5 points |
| `acl14b_closed run ce 2 3 3 5 eq` | 2 | F_3 | 1260 | 0 | 84 | 84 | 84 | 0 | 84 | 0 | 0 | 0 | 0.7 | all single, ≤ 3 points; S ≤ 5 points |
| `acl14b_closed run ord 2 3 4 5 eq` | 2 | F_3 | 1316 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.4 | all single, ≤ 4 points; S ≤ 5 points |
| `acl14b_closed run graph 2 2 3 4 eq` | 2 | F_2 | 2516 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 11.4 | all single, ≤ 3 points; S ≤ 4 points |

## 4. Item 4: a Ramsey structure with EI and a non-unary closure

**Grid3** is such a structure (Section 2.3 (b), (e)): finite relational language (two unary and seven binary relations, and <), homogeneous, Ramsey age, EI to finite sets of elements, and dcl(r, c) ∋ (r, c) with (r, c) ∉ dcl(r) ∪ dcl(c). So the hypothesis "unary closure" of (H5) is not necessary for W = Ŵ^cl: Grid3 has the unary coding set R ∪ C *made of elements*, so [12c], Theorem 5.3, gives W = W^eq at every level, and Corollary 1.6 gives W^eq = Ŵ^cl. The runs on Grid3 (Section 3.4) agree. So the relevant condition in (H5) is "EI and a unary coding set", not "EI and a unary closure on all points".

**The tree** T = L ⊔ N of the convexly ordered binary branching C-relation (Section 2.3 (f)) is the candidate for the open case (H8): Ramsey age (up to the homogeneity argument of 2.3 (f)), non-unary closure (meet(x, y) ∈ dcl(x, y)), and no unary coding set at all ([12c], Proposition 7.1, which depends only on the topological group). Whether T has EI is OPEN ([12b], after Proposition 3.4: "Whether the C-relation satisfies the analogue of (EI_pt) with leaves and nodes in place of point-imaginaries is OPEN"). By Corollary 1.6 (2), the program tests EI at level d: a non-real sort refutes EI, and if all sorts at level d are real, every imaginary defined by d elements of T is interdefinable with a finite set of elements. **Result (Section 3.5): all sorts at levels 1 and 2 are real, and no instance at d = 1, 2 has W ≠ Ŵ^cl.** So T is, up to level 2 and up to the homogeneity sketch, a structure of the open class of (H8), and it gives no counterexample there.

What I tried besides: the blow-ups and products of the crate's structures with finite chains (unary closures); the grid without its rows and columns (G2, no EI); adding the rows and columns (Grid3, EI, but with a unary coding set). A structure with EI, a Ramsey age and *no* unary coding set would decide (H8) negatively if W ≠ Ŵ^cl there, or give evidence for it otherwise; the tree is the natural candidate ([14a], Section 8.2, suggests the same structure). Its full EI and its level 3 remain open; at level 3 the catalog of sorts (pairs of triples of elements) is beyond what the program can do in reasonable time.

## 5. The known results that the exact computations use

1. **The criterion of Evans** ([Evans], Theorem 2.8; I read it in `scratchpad/dl/evans/evans.txt`, Definition 2.6 at line 497 and Theorem 2.8 at line 508): for an ω-categorical Ramsey structure M, a vector u with support in S lies in W if and only if Ω_S(u) ∈ Ω_S(W). "Ramsey structure" there means a countable Fraïssé structure whose age is a rigid Ramsey class (after Theorem 1.7, lines 305 to 323). All structures of this report are homogeneous with finitely many relations (so ω-categorical) and ordered (so the finite structures are rigid). The value "W ∩ V_S" is exact only through this theorem and the Ramsey property of the age: [KPT], Theorems 4.8, 6.2, 6.5, 6.6, Lemma 6.7, Corollary 6.8 (read in `scratchpad/dl/kpt/kpt.txt`), Section 2.3 (a), (b), and, for the tree, [Bod12], Example 8.1.8 as cited in [11b], Section 4.2, together with the homogeneity argument of Section 2.3 (f). The implication "u ∈ W ⇒ Ω_S(u) ∈ Ω_S(W)" holds for every homogeneous structure, so every statement "v ∉ W" uses only homogeneity.
2. **Homogeneity and the extension property**: the joint types of the crate enumerate the orbits of the pointwise stabiliser of S (README of the crate, method C), and Lemma 2.1 computes dcl. The homogeneity of each new structure is proved in Section 2.3 (for the tree only sketched) and supported by the checks of Section 3.1.
3. **The imaginary closure** W^eq is computed with the sorts O/~ of the orbits of d-sets; that these suffice is [11a], Lemma 1.7 (2), (3) (checked in [11a-check]); the program is the one of [11d] (validated there against hand-made tables).
4. **The local closure Ŵ** is computed with `local_side` of the crate (method A of the README).
5. **Lemma 1.5 and Corollary 1.6** (proved here; the same statements are in [14a], Propositions 2.3, 2.4, 2.5 and 5.4) give the inclusions that the program checks and the meaning of the realness flags.

## 6. Open questions

1. **(H8), Problem 8.1 of [14a].** Is W = Ŵ^cl for every Ramsey structure with EI, also without a unary coding set? The tree T is a test case: EI holds at levels 1 and 2, and no instance at d ≤ 2 has W ≠ Ŵ^cl (Section 3.5). Level 3 is not tested.
2. **EI for the tree.** Does T eliminate imaginaries (every open subgroup of Aut(A_C) is the pointwise stabiliser of a finite set of leaves and nodes)? This is the question of [12b] after Proposition 3.4; the program confirms it for the imaginaries defined by at most two elements.
3. **Homogeneity of the tree in the language (U_N, R, <).** It is sketched in Section 2.3 (f) and supported by the checks of Section 3.1, but not written in full.
4. **Larger instances.** All statements "W = Ŵ^cl" here are on finite instances (generators with at most 5 points, S with at most 5 points, d ≤ 3). They are evidence, not proofs. For the structures with EI and a unary coding set, a proof is [14a], Theorem 6.2 (from [12c], Theorem 5.3; [14a] is not yet checked).
5. **The case "y and y' in one orbit" of (H9)** did not occur in any structure tested here; [14a], Remark 4.4 (not yet checked), shows that it never occurs.

## 7. Answer to the question, from the computations

"For atoms with algebraicity, should we always work with algebraically closed tuples and take local coefficients that way?"

- **Yes, if all closed subsets are used and the structure eliminates imaginaries.** Take the coefficient at every closed set B ⊆ dcl(a), indexed by the orbits of the pairs (a, B). Then Ŵ^cl is the real part of W^eq (Lemma 1.5), equal to W^eq under EI (Corollary 1.6). In all tested structures with EI (`paired`, Q × {0,1,2}, graph × {0,1}, Grid3, and the tree, whose EI is known at levels 1 and 2), W = Ŵ^cl on every instance, while W ≠ Ŵ on many.
- **No, if the structure does not eliminate imaginaries.** In G2 the rows are imaginaries that no closed tuple of points codes, and W ≠ Ŵ^cl for the row-sum subspace at d = 1 and d = 2; in CE (no algebraicity) Ŵ^cl = Ŵ ≠ W. There W = W^eq on every instance, so the imaginary local coefficients are the right tool. Adding the missing imaginaries as points (G2 → Grid3) restores W = Ŵ^cl.
- **Only closures of sub-tuples are not enough.** The variant Ŵ^var differs from Ŵ^cl in the three tested structures whose closure is not unary and symmetric (G2, Grid3, the tree); it agrees with Ŵ^cl when the closure is unary and symmetric (Section 3.6).
