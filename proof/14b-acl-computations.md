# 14b. Local coefficients at closed tuples: computations

Status: WORK IN PROGRESS. The runs of Section 3 are still being made; the table of Section 0 is updated as they finish.

The user asks whether, for atoms with algebraicity, one should always work with algebraically closed tuples and take local coefficients there. This report implements that idea (the closure Ŵ^cl of hypothesis (H2) of the main session) and compares it on finite instances with W, with the imaginary closure W^eq of [11a] and with the closure Ŵ of the note.

**Short answer from the computations (so far).** In the structures with elimination of imaginaries and a unary closure (`paired`, Q × {0, 1, 2}), no instance has W ≠ Ŵ^cl, while many have W ≠ Ŵ. In the ordered grid G2 (no elimination of imaginaries), W ≠ Ŵ^cl already for d = 1, while W = W^eq. The variant that uses only the closures of sub-tuples is strictly weaker than Ŵ^cl in G2.

## 0. Claims

| # | Claim | Status | Place |
|---|---|---|---|
| 1 | (H1): with an invariant linear order, acl(X) = dcl(X), and dcl(X) is finite for finite X | PROVED | Lemma 1.2 |
| 2 | W ⊆ W^eq ⊆ Ŵ^cl ⊆ Ŵ^var ⊆ Ŵ, Ŵ^cl is the real part of W^eq, and Ŵ^cl = Ŵ^var = Ŵ under no algebraicity | PROVED (short proofs; the full treatment is in [14a]) | Lemma 1.5 |
| 3 | The program computes dcl from the age correctly | PROVED | Lemma 2.1 |
| 4 | The new theories (chain products, G2, Grid3, CE) are correct on small structures | COMPUTED | Section 2.2 |
| 5 | (H7) example: in G2, d = 1, W = (row sums 0) has W ≠ Ŵ^cl = Ŵ and W = W^eq | COMPUTED (all S with at most 4 points, F_2 and F_3) | Section 3.2 |
| 6 | (H9): the instances in `paired`, Q × {0,1,2}, G2 and Grid3 give v ∈ Ŵ \ W | COMPUTED | Section 3.6 |
| 7 | The variant Ŵ^var differs from Ŵ^cl in G2 (d = 2) | COMPUTED | Section 3.6 |

## 1. Definitions and basic facts

**Setting 1.1.** A is a countable homogeneous relational structure with finitely many relations, one of which is a linear order <. G = Aut(A). F is a field. For a finite set X ⊆ A, dcl(X) is the set of the points that every element of G_X fixes, where G_X is the pointwise stabiliser of X. A finite set B is *closed* if dcl(B) = B. A tuple is closed if the set of its entries is closed. We identify a finite set with its increasing enumeration.

**Lemma 1.2 (H1). PROVED.** Let X ⊆ A be finite. (1) Every finite G_X-orbit on A has one element; so acl(X) = dcl(X). (2) dcl(X) is finite.

*Proof. Part (1) uses the order; part (2) uses oligomorphy.* (1) Let O be a finite G_X-orbit. Every g ∈ G_X permutes O and preserves <. An order-preserving permutation of a finite linear order is the identity. G_X is transitive on O, so |O| = 1. (2) A is oligomorphic (`thm:homogeneous-oligomorphic`), so G has finitely many orbits on A^{|X|+1}. Hence G_X has finitely many orbits on A. By (1), dcl(X) is the union of the G_X-orbits with one element. So it is finite. ∎

**Definition 1.3 (closed-tuple local coefficients).** Let d ≥ 0, v ∈ Lin_F binom(A, d) and W ⊆ Lin_F binom(A, d) an equivariant subspace.
1. Let B be a closed tuple, and let Q be its orbit. I^cl_d(Q) is the set of the G-orbits O' of pairs (a, B') with a ∈ binom(A, d), B' ∈ Q and B' ⊆ dcl(a).
2. For O' ∈ I^cl_d(Q), v_{O'}(B) = Σ { v(a) : (a, B) ∈ O' }. The *closed local coefficient* of v at B is v|^cl_Q(B) = (v_{O'}(B))_{O' ∈ I^cl_d(Q)}.
3. E^cl_Q = { w|^cl_Q(B') : w ∈ W, B' ∈ Q }, and Ŵ^cl is the set of all v with v|^cl_Q(B) ∈ E^cl_Q for every orbit Q of closed tuples and every B ∈ Q.
4. The *variant* uses only the orbits O' whose pairs (a, B) satisfy B = dcl(b) for some sub-tuple b of a. It gives E^var_Q and the closure Ŵ^var.

**Example 1.4.** (a) In `paired` (Q × {0, 1} with the lexicographic order, the pairs and the lower points), let d = 1 and a = (q, 0). Then dcl(a) = {(q, 0), (q, 1)}. Its closed subsets are ∅ and dcl(a). The orbit Q of the closed pair has |I^cl_1(Q)| = 2: the lower point and the upper point of the pair. So v_{O'}({(q,0), (q,1)}) is v((q, 0)) or v((q, 1)), and the closed local coefficient at the pair is (v((q,0)), v((q,1))). The local coefficients of the note see only one point at a time. (b) In the ordered grid G2, let d = 2 and a = (y, z) with y = (r, s), z = (r', s'), r < r' and s < s'. Then dcl(a) = {r, r'} × {s, s'}, a rectangle with 4 points. It has 11 closed subsets: ∅, the 4 points, the 2 row pairs, the 2 column pairs, and the rectangle. Only 4 of them (∅, {y}, {z}, the rectangle) are closures of sub-tuples of a. The program prints these numbers (`closures grid2 2`, Section 3.2).

**Lemma 1.5. PROVED.** (1) W ⊆ W^eq ⊆ Ŵ^cl ⊆ Ŵ^var ⊆ Ŵ. (2) Ŵ^cl is the set of all v that satisfy the conditions of W^eq ([11a], Definition 1.4) at the imaginary orbits that are isomorphic to orbits of real tuples (the *real part* of W^eq). (3) If A has no algebraicity, then Ŵ^cl = Ŵ^var = Ŵ.

*Proof. Each closure is defined by conditions that are projections of the conditions of the closure before it.* We use [11a], Lemma 1.7 (3) (checked): a bijective G-map between imaginary orbits identifies their sets J_d and their conditions. 
(2) Let Q be the orbit of a closed tuple B. A G-map p : O → Q from an orbit O of d-tuples sends a to a tuple fixed by G_a, that is, to a closed tuple B' ⊆ dcl(a) in Q. The orbit of (a, p(a)) is an element of I^cl_d(Q), and every element of I^cl_d(Q) is the graph of such a map (if (a, B') and (a, B'') lie in one orbit, then B'' = g(B') with g ∈ G_a, so B'' = B'). So J_d(Q) = I^cl_d(Q), and the condition of W^eq at Q is the condition of Ŵ^cl at Q. Now let I be the orbit of any real tuple c. The map c' ↦ dcl(c') is a G-map from I onto the orbit of the closed tuple dcl(c). It is injective: if dcl(c') = dcl(c'') = D and c'' = g(c'), then g(D) = D, so g fixes D pointwise (it preserves <), and c'' = c'. So the condition at I is the condition at an orbit of closed tuples.
(1) W ⊆ W^eq is [11a], Lemma 1.6 (3), and W^eq ⊆ Ŵ^cl follows from (2). For Ŵ^cl ⊆ Ŵ^var: the variant coefficient is the projection pr of the closed coefficient onto the coordinates of the variant, and E^var_Q = pr(E^cl_Q). For Ŵ^var ⊆ Ŵ: let b be a tuple of length m ≤ d, Q its orbit and (O, ι) ∈ I_d(Q). Let B = dcl(b) and let κ give the positions of b in B. For a ∈ O with a ∘ ι = b, the pair (a, B) has B = dcl(a ∘ ι), so its orbit is a coordinate of the variant, and this orbit determines whether a ∈ O and a ∘ ι = B ∘ κ. So v_{O,ι}(b) = L(v|^var(B)) for a linear map L that depends only on (O, ι, κ) and the orbit of B. The orbit of (B, κ) depends only on Q, so L(E^var) = E_Q. Hence v ∈ Ŵ^var gives v|_Q(b) ∈ E_Q.
(3) With no algebraicity, dcl(X) = X for every finite X. So every finite set is closed, B ⊆ dcl(a) = a means that B = a ∘ ι for a unique ι, and B = dcl(B) is the closure of a sub-tuple of a. So the three sets of conditions coincide. ∎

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

**Checks on every instance.** The program verifies Ŵ^cl ⊆ Ŵ^var ⊆ Ŵ, W ⊆ W^eq ⊆ (real part of W^eq), W ⊆ Ŵ^cl, and (real part of W^eq) = Ŵ^cl. A violation is counted in the column "failures" of the tables. The last check compares two independent computations: `closed_side` works with closures of finite structures, and the real part works with compositions of pair types and their kernels. **No failure occurred in any run.**
