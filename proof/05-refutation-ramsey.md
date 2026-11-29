# 05. Attempt to refute the corrected conjecture R4 on Ramsey structures

This report belongs to the work on `experiment.tex`. It tests Conjecture 2.27 of the note (label `conj:ramsey`; called R4 in `proof/02-gaps.md`).
It uses the names of `proof/01-technique.md` ([T]), `proof/02-gaps.md` ([G]), `proof/03-example-G1.md` ([E1]) and `proof/04-refutation-nonfree.md` ([R]). EV is Evans, *Permutation modules for Ramsey structures*, arXiv:2603.29606. [B] is M. Bodirsky, *New Ramsey classes from old*, Electron. J. Combin. 21(2) (2014), #P2.22. [NVT] is L. Nguyen Van Thé, *Structural Ramsey theory of metric spaces and topological dynamics of isometry groups*, Mem. Amer. Math. Soc. 206 (2010), no. 968, arXiv:0804.1593.

**Status marks.** PROVED: this report gives a complete argument. CITED: the statement is in a paper or a report, at the place given. COMPUTED: the command and the relevant output are in Section 7. OPEN: not known to me.

**Status of this file.** Work in progress; the sections are updated after every result.

---

## 0. Result

**Outcome so far: no counterexample.** I tested five Ramsey structures that no proof covers, for d = 2, over F_2, F_3, F_5 and Q. Every decided instance is exact. There is no instance with the status Counterexample. The only undecided instances are in the metric space with distances 1, ..., 5, in orbits where Proposition 5.2 below proves the main step by hand.

| structure | Ramsey (CITED) | (H1) | (H2), lengths 1 and 2 | d = 2 tests |
|---|---|---|---|---|
| M_5: generic metric space, distances 1..5, generic order | [NVT], Theorem 13 | PROVED (3.1) | PROVED (3.1) | see Section 4 |
| PL: generic partial order with a linear extension and a second generic linear order | [B], Corollary 1.4 (3) | PROVED (3.2) | PROVED and COMPUTED | no counterexample |
| PG: generic partial order with a linear extension and an independent random graph | [B], Corollary 1.8 | PROVED (3.2) | PROVED and COMPUTED | no counterexample |
| 2P: two generic partial orders, each with its own linear extension; < is the extension of the first | [B], Corollary 1.4 (4) | PROVED (3.2) | PROVED | see Section 4 |
| GL: random graph with two generic linear orders | [B], Theorem 1.3 | PROVED (3.2) | PROVED and COMPUTED | no counterexample |

New facts (PROVED here): Lemma 2.1 (twin types give duo orbits), Lemma 2.2 ((H2) for pairs follows from primitivity over at most one point), Lemma 2.3, and Proposition 5.2: in the generic ordered metric space with distances 1, ..., δ, the main step holds for the orbit Q_r of the pairs with distance r whenever 2r >= δ (S empty, m = 2). So for M_5 only the orbits Q_1 and Q_2 remain open for d = 2.

---

## 1. The task and the method

**R4.** Let A be a countable homogeneous structure with finitely many relations, one of them a linear order <. Suppose that the age of A is a Ramsey class, that A has no algebraicity (H1), and that A has least supports up to length d (H2). Then every equivariant subspace W of Lin_F binom(A, d) satisfies W = W^, for every field F.

Under (H1), (H2) is equivalent to "only coordinate equivalences up to length d" (the note, Lemma `lem:least-supports-coordinates`): every invariant equivalence relation on an orbit of increasing m-tuples, m <= d, is J-equality for some set J of positions. The crate tests this form (`primitive::primitive_on_tuples`).

**The criterion** ([G], Section 1.2): under (H1), the claim holds for all d <= d_0 if and only if BLin_F(Q) = Cog_F(Q) for every orbit Q of binom(A, m), 1 <= m <= d_0. For m = 1 this holds under (H1) and (H2) ([T], Corollary 6.12). So a counterexample to R4 with d = 2 is an orbit Q of pairs and a balanced vector of Q that is not a combination of cogs.

**One instance.** Let Q be an orbit of m-tuples, c a cog of a duo orbit of Q, and W the equivariant subspace that c generates. By [T], Lemma 6.5, W = Cog_F(Q). The sets E of W are F for Q and 0 for every other orbit ([T], proof of Theorem 6.10, (a) => (b)). So W^ = BLin_F(Q). For a finite structure S, the instance (cogs of Q, S) is exact if and only if every balanced vector of Q with support in S is a combination of cogs. The program uses several cogs as generators (the cogs of several duo orbits); they generate the same W, so this only helps the search. The crate decides an instance with the methods A, B, C of its `README.md`. The status Certificate needs no assumption. The status Evans uses EV, Theorem 2.8 and the Ramsey property. The status Counterexample is given only after a complete search. The status Undecided means that a limit was reached.

---

## 2. Three general lemmas

**Setting of this section.** A is a countable homogeneous structure. Its relations other than < are binary. Its age K has strong amalgamation, and K is determined by the structures with at most three points: a finite structure is in K if all its substructures with at most three points are in K. (This is (D3) of [G], Section 4.1.) A *twin type* is a structure t in K on two points u < v such that for every structure c in K on two points, the two structures on three points x, u, v with c on {x, u}, c on {x, v} (x in the same place as in c) and t on {u, v}, once with x below u and once with x above v, are in K.

**Lemma 2.1 (twin types give duo orbits). PROVED.** Let X be a finite set and Q a G_X-orbit of X-increasing m-tuples. Let a be in Q, let t_1, ..., t_m be twin types, and let b be a tuple such that for every i: b_i is directly above a_i in the order of X, a and b; b_i has the relations of a_i to all points of X, a and b other than a_i and b_i; and (a_i, b_i) has the type t_i. Then (a, b) lies in a duo orbit of G_X. In particular, if z, z' are points with the same type over X and the type of (z, z') (or of (z', z)) is a twin type, then (z, z') lies in a duo orbit of G_X; I call (z, z') a *twin pair over X*.

*Proof. The proof builds a switch point by point, as in [E1], Lemma 3.3 (b), direction "if".* Let D be a finite set that contains X and a. Choose b''_1, ..., b''_m one after the other. Let D_i be D with b''_1, ..., b''_(i-1). Let B_i be the structure on D_i and a new point p, where p has the relations of a_i to all points of D_i other than a_i, the pair (a_i, p) has the type t_i, and p is directly above a_i in the order of D_i. Then B_i is in K: a substructure with at most three points that contains p is a copy of a substructure of D_i (if it does not contain a_i), or it is t_i, or it is a structure on {x, a_i, p} as in the definition of a twin type. By the extension property ([R], Lemma 3.2 (b)) some point b''_i of A realises B_i over D_i.
Let σ_i be the map on D and b''_1, ..., b''_m, without b''_i, that sends a_i to b''_i and fixes the other points. It preserves the binary relations: for a point of D_i by the choice of b''_i; for b''_j with j > i, the point b''_j has the relations of a_j to a_i and to b''_i, and b''_i has the relations of a_i to a_j. It preserves the order: no point of D_i is between a_i and b''_i, and a later point b''_j is directly above a_j. The relations are binary, so σ_i is an isomorphism between finite substructures, and it extends to an automorphism π_i (homogeneity). Then (sw1), (sw2), (sw3) of [T], Definition 6.1 hold. The structure on X, a and b'' is the structure on X, a and b, by the same three facts. So (a, b'') is in the G_X-orbit of (a, b). Since D is arbitrary, this orbit is a duo orbit. For the last sentence take m = 1 (if z' is below z, put p directly below z). ∎

The program `ramsey_r4` finds all twin types with this definition (function `twin_types`), and it builds the pairs (a, b) of the lemma with X empty (function `twin_pair`). So its generators are cogs of duo orbits.

**Lemma 2.2 ((H2) for pairs). PROVED.** Let A be homogeneous with a linear order and (H1) (any relations). Suppose that Aut(A) is primitive on each orbit of points, and that for every point c the stabiliser G_c is primitive on each G_c-orbit of points. Then every invariant equivalence relation E on an orbit O of increasing pairs is J-equality for some J in {∅, {1}, {2}, {1, 2}}.

*Proof. The proof first finds an E-equivalent pair that differs at one position, and then uses primitivity twice.* Suppose E is not equality. Let (a, b) be in E with a ≠ b.
*Step 1: a pair that differs at one position.* If a and b agree at one position, we are done. Otherwise a_1 ≠ b_1 and a_2 ≠ b_2. If a_2 ≠ b_1, then a_2 is not in {a_1, b_1, b_2}, and by (H1) some g in G that fixes a_1, b_1, b_2 moves a_2. Then g a E g b = b E a, and g a = (a_1, g a_2) differs from a only at position 2. If a_2 = b_1, then a_1 < a_2 = b_1 < b_2, so a_1 is not in {a_2, b_1, b_2}, and in the same way we get an E-equivalent pair that differs only at position 1.
*Step 2.* Suppose that E contains a pair that differs only at position 1, say ((x, y), (x', y)) with x ≠ x'. For a point y' let O_y' be the set of the points z with (z, y') in O. It is one G_y'-orbit. The relation "(z, y') E (z', y')" is a G_y'-invariant equivalence relation on O_y'. It is not equality: for y' = y it contains (x, x'), and for other y' use an automorphism that maps y to y'. By primitivity it is universal. So E contains {2}-equality. The case of position 2 is symmetric and gives {1}-equality.
*Step 3.* Say E contains {2}-equality. If every pair of E agrees at position 2, then E is {2}-equality. Otherwise some (c, c') in E has c_2 ≠ c'_2. Let P be the orbit of the second entries of O. For y, y' in P put y F y' if (z, y) E (z', y') for some z, z'; since E contains {2}-equality, this then holds for all z, z' with (z, y), (z', y') in O. F is an invariant equivalence relation on P, and c_2 F c'_2. By primitivity F is universal, so E is universal, which is ∅-equality. ∎

**Lemma 2.3 (primitivity over finite sets). PROVED.** In the setting of this section let X be finite and R a G_X-orbit of points. If every two points of R are joined by a chain of twin pairs over X, then G_X is primitive on R.

*Proof. The proof uses the minimality of the cogs ([T], Lemma 6.5).* Let ~ be a G_X-invariant equivalence relation on R that is not equality, and suppose it has more than one class. Let V be the set of the vectors of Lin_F R whose sum over every class is 0. V is G_X-invariant and not zero. A twin pair (z, z') over X lies in a duo orbit (Lemma 2.1), so by [T], Lemma 6.5, V contains its cog z - z'. With the chains, V contains x - y for all x, y in R. For x, y in different classes, x - y is not in V. This is a contradiction. ∎

---

## 3. The structures

All five structures have only binary relations besides <, and their ages are defined by axioms on at most three points (partial orders, linear orders, graphs, triangle inequalities). So the setting of Section 2 applies once strong amalgamation is known. The program checks the ages on small structures (Section 7.1): the numbers of structures with at most 4 points agree with a brute-force count, the ages are closed under substructures up to 4 points, and one-point amalgamation holds over bases with at most 2 or 3 points.

### 3.1 M_5: the generic ordered metric space with the distances 1, ..., 5

**Age.** All finite sets with a metric with values in {1, ..., 5} and a linear order (any). Relations D_1, ..., D_5 (D_r: distance r).

**Ramsey property. CITED.** [NVT], Chapter 2, Theorem 13 (attributed to Nešetřil), page 48 of the arXiv version: "Let T ⊂ ]0, +∞[ be closed under sums and S be an initial segment of T. Then M^<_S has the Ramsey property." Directly before it, M^<_S is "the class of all finite ordered metric spaces with distances in S", and directly after it the text says that in particular the classes M^<_(ω ∩ ]0, m]) with m > 0 in ω are Ramsey. I read these lines in the arXiv PDF (web search, this session). For m = 5 this is the age of M_5. I did not read the proof.

**(H1). PROVED.** The proof of [E1], Lemma 3.1 (a) (amalgamation by shortest paths through the common part, capped at the largest distance) works verbatim with 4 replaced by 5. So the age has strong amalgamation, and M_5 has (H1) by [R], Lemma 3.2 (c).

**Twin types. PROVED and COMPUTED.** A two-point structure with distance e is a twin type if and only if (e, c, c) is metric for every c in {1, ..., 5}, that is, e <= 2. The program finds exactly the distances 1 and 2.

**(H2) for the lengths 1 and 2. PROVED.** Let X be finite and x ≠ y two points with the same type over X. If d(x, y) <= 2, then (x, y) is a twin pair over X. If D = d(x, y) >= 3, let f(s) = d(x, s) for s in X, f(x) = 2 and f(y) = D - 2. This is a Katetov function: (2, d(x, s), d(x, s)) and (D - 2, d(y, s), d(y, s)) are metric because D <= d(x, s) + d(s, y) = 2 d(y, s), and (2, D - 2, D) is metric. A point z that realises f directly above x has the type of x over X and d(z, y) = D - 2. By induction on D, x and y are joined by a chain of twin pairs over X. By Lemma 2.3, G_X is primitive on its orbits of points, for every finite X. Lemma 2.2 gives (H2) for pairs; X empty gives (H2) for points.
The exact test of the crate for length 2 did not finish within 300 seconds for one orbit (Section 7.1). It is not needed.

### 3.2 The four free superpositions PL, PG, 2P, GL

**Ages.**
- PL: finite sets with a strict partial order P, a linear order < that extends P, and a second linear order L (any).
- PG: finite sets with a strict partial order P, a linear order < that extends P, and a graph E (any).
- 2P: finite sets with strict partial orders P_1, P_2 and linear orders <, L such that < extends P_1 and L extends P_2.
- GL: finite sets with a graph E and two linear orders <, L.

**Ramsey property. CITED** from [B], which I read in the published PDF (web search, this session). [B], Theorem 1.3: if C_1 and C_2 are strong amalgamation classes with the Ramsey property, with disjoint finite signatures, then C_1 ∧ C_2 (the finite structures whose two reducts are in C_1 and C_2) has the Ramsey property. [B], Corollary 1.4 lists as Ramsey: "(3) the class of all finite posets with a linear extension and an additional arbitrary linear order" (this is PL) and "(4) the class of all finite sets carrying two posets, a linear extension of the first, and a linear extension of the second poset" (this is 2P). [B], Corollary 1.8: C_1 ∧ C_2 is Ramsey for C_1 among the linearly ordered tournaments, graphs, K_n-free graphs, linearly extended posets, convexly ordered C-relations, affine spaces, and C_2 among the tournaments, graphs, K_n-free graphs; with C_1 the linearly extended posets and C_2 the graphs this is PG. GL is [B], Theorem 1.3 with C_1 the ordered graphs (Ramsey: Nešetřil and Rödl; KPT, Theorem 6.2, as cited in the crate) and C_2 the linear orders (Ramsey's theorem).

**(H1). PROVED.** Each component class has strong amalgamation: linear orders by [R], Lemma 3.1; graphs by free amalgamation; linearly extended posets by the note, Lemma `lem:poset-extension` (cited in [G], Section 4.5, fact (a)). The strong amalgams of the two reducts can be taken on the same set (the union of the two structures), because the classes are closed under substructures. So the superposition has strong amalgamation, and (H1) holds by [R], Lemma 3.2 (c).

**Twin types. PROVED and COMPUTED.** In all four structures every structure on two points is a twin type: the axioms are transitivity of P, P_1, P_2, L, the linear order axioms, and P inside its order; a point x outside {u, v} has the same relations to u and to v, so transitivity can only fail for a triple with a pair related "through" x in both directions, and this is excluded because x is related to u and v in the same way. The program finds 4, 4, 8, 4 twin types, which are all the structures on two points (Section 7.1).

**(H2) for the lengths 1 and 2. PROVED; COMPUTED for PL, PG, GL.** Two points with the same type over a finite set X form a twin pair over X, because every type of pairs is a twin type. By Lemma 2.3 every G_X is primitive on its orbits of points, and Lemma 2.2 gives (H2) for pairs. The exact test of the crate confirms primitivity on pairs for PL, PG and GL; for 2P it did not finish within 300 seconds per orbit.

**Why these structures are not covered.** None of them is a free amalgamation structure with a generic order (the second linear order, or the partial order inside <, is not free). [G], Theorems 4.4 to 4.6 treat T1[c] (two linear orders and colours) and T2 (a partial order with a linear extension); the structures here add a further relation to these. I did not try to extend the proofs of [G] to them; it is likely that the sorting arguments of [G], Theorems 4.4 and 4.5 extend, but this is not checked.

### 3.3 Rejected or not tested

- Convexly ordered binary branching C-relations: rejected without a test, by the warning of the task (the meet of a pair gives an invariant equivalence relation on pairs, so (H2) fails for length 2).
- The 3-uniform hypergraph with two generic linear orders ([B], Theorem 1.3): not tested; the program handles binary relations only.
- Metrically homogeneous graphs with forbidden triangles: not tested.
- Three generic linear orders ([B], Corollary 1.4 (2)): see Section 4 if tested.

---

## 4. Results of the tests

(Tables for d = 2 are in Section 7; this section is updated.)

- PL, PG, GL: every instance is exact (status Certificate or Evans). No Counterexample, no Undecided.
- M_5: for the orbits Q_3, Q_4, Q_5 the crate leaves instances undecided (the search for method C is too long). Proposition 5.2 proves the main step for these orbits by hand. The orbits Q_1 and Q_2: see Section 7.

---

## 5. The metric spaces: the orbits with a large distance

Let U_δ be the generic ordered metric space with the distances 1, ..., δ (δ >= 2), and Q_r the orbit of the pairs x < y with d(x, y) = r. [E1], Lemma 3.3 holds for U_δ with the same proof: (a, b) lies in a duo orbit if d(a_i, b_i) <= 2, b_i has the distances of a_i to the other points of a and b, and no point of a, b is between a_i and b_i. For Q_r the four points of a cog satisfy {a_1, b_1} < {a_2, b_2}, so the last condition is automatic.

**Lemma 5.1 (products). PROVED.** Let 2r >= δ. Let x, x' < y, y' be points with d(x, y) = d(x, y') = d(x', y) = d(x', y') = r. Then the product (x - x') ⊗ (y - y') := (x, y) - (x, y') - (x', y) + (x', y') is in Cog_F(Q_r).

*Proof. The proof joins x to x' and y to y' by chains of steps of length at most 2, and multiplies the chains.* Let D = d(x, x') and k = ⌈D/2⌉. Let Z be the metric space of k + 1 points z_0 = x, z_1, ..., z_k = x' on a line: d(z_i, z_j) = |t_i - t_j| with t_i = 2i for i < k and t_k = D. Its distances are integers between 1 and D <= δ, and d(z_i, z_(i+1)) <= 2. In the same way let W be a line y = w_0, ..., w_l = y'. Let the window be Z ∪ W, with all distances between Z and W equal to r, and with all points of Z below all points of W (inside Z and W keep the orders of x, x' and of y, y', and put the new points anywhere). It is a metric space: a triangle with two points in Z and one in W has the sides (d(z, z'), r, r), and d(z, z') <= δ <= 2r. It contains x, x', y, y' with their structure, so it embeds into U_δ over these points. Now (x - x') ⊗ (y - y') is the sum over i, j of (z_i - z_(i+1)) ⊗ (w_j - w_(j+1)). Each term is plus or minus the cog of the pair ((z_i, w_j), (z_(i+1), w_(j+1))) (or with the two points of a position exchanged, so that b is above a): the distances of z_i and z_(i+1) are at most 2, their distances to w_j and w_(j+1) are r, and the same for the w's. ∎

**Proposition 5.2 (the orbits Q_r with 2r >= δ). PROVED.** If 2r >= δ, then BLin_F(Q_r) = Cog_F(Q_r) for S empty.

*Proof. The proof writes a balanced vector as a sum of products with one common new point.* Let u be in BLin_F(Q_r). Let w be a point above all points of the support of u with d(w, p) = r for all points p of the support. It exists, because (r, r, d(p, p')) is metric when d(p, p') <= δ <= 2r. Put u' = sum over (x, y) of u(x, y) (x, w). The coefficient of (x, w) in u' is the row sum of u at x, which is 0. So u = u - u' = sum over y of sum over x of u(x, y) ((x, y) - (x, w)). Fix y and a point x_0 with (x_0, y) in the support. The column sum of u at y is 0, so the inner sum equals sum over x of u(x, y) (x - x_0) ⊗ (y - w). In each product the four distances are r, and x, x_0 < y, w. By Lemma 5.1 every product is in Cog_F(Q_r). ∎

**Consequence.** For M_5 (δ = 5) the main step holds for Q_3, Q_4, Q_5 with S empty. With the criterion, the claim of R4 for M_5 and d = 2 reduces to the orbits Q_1 and Q_2. (For d = 3 the main step is needed also with one named point, and Proposition 5.2 does not cover this.) For Q_1 and Q_2 the point w needs pairwise small distances among the first entries, and the method of [E1] (neutral distances) is not available for δ >= 5 ([E1], Section 3.7). OPEN.

---

## 7. Computations

All commands run in `experiments/local-coefficients` with `RAYON_NUM_THREADS=2` and `timeout 300`. The program is `examples/ramsey_r4.rs`; build it with `cargo build --release --example ramsey_r4`. The theory names are `metric5`, `poset-order` (PL), `poset-graph` (PG), `two-posets` (2P), `graph-order` (GL). In the output, a structure on two points of M_5 shows the relation R(r-1) for the distance r; the orbit numbers of M_5 are 0: Q_3, 1: Q_2, 2: Q_4, 3: Q_1, 4: Q_5.

(Section to be completed with the exact commands and outputs.)
