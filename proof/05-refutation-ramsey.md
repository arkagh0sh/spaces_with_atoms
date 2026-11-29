# 05. Attempt to refute the corrected conjecture R4 on Ramsey structures

This report belongs to the work on `experiment.tex`. It tests Conjecture 2.27 of the note (label `conj:ramsey`; called R4 in `proof/02-gaps.md`).
It uses the names of `proof/01-technique.md` ([T]), `proof/02-gaps.md` ([G]), `proof/03-example-G1.md` ([E1]) and `proof/04-refutation-nonfree.md` ([R]). EV is Evans, *Permutation modules for Ramsey structures*, arXiv:2603.29606. [B] is M. Bodirsky, *New Ramsey classes from old*, Electron. J. Combin. 21(2) (2014), #P2.22. [NVT] is L. Nguyen Van Thé, *Structural Ramsey theory of metric spaces and topological dynamics of isometry groups*, Mem. Amer. Math. Soc. 206 (2010), no. 968, arXiv:0804.1593. [ABH] is A. Aranda, D. Bradley-Williams, J. Hubička, M. Karamanlis, M. Kompatscher, M. Konečný, M. Pawliuk, *Ramsey expansions of metrically homogeneous graphs*, arXiv:1707.02612v7.

**Status marks.** PROVED: this report gives a complete argument. CITED: the statement is in a paper or a report, at the place given. COMPUTED: the command and the relevant output are in Section 7. OPEN: not known to me.

**Status of this file.** Finished.

---

## 0. Result

**Outcome: no counterexample.** I tested seven Ramsey structures that no proof covers. For d = 2 I tested all orbits of pairs over F_2, F_3, F_5 and Q; for d = 3 I made smaller tests over F_2, F_3 and F_5. No instance has the status Counterexample. Every instance that the program decided is exact. The undecided instances (the search reached its limit) are 8 instances of M_5 with d = 2, all in orbits where Theorem 5.7 proves the main step by hand, and one instance of PL with d = 3, which is exact by a direct check (Section 7.3).

| structure | Ramsey (CITED) | (H1) | (H2) | result |
|---|---|---|---|---|
| M_5: generic metric space with the distances 1..5 and a generic order | [NVT], Theorem 13 | PROVED (3.1) | PROVED, all lengths (3.1) | claim of R4 PROVED for d <= 2 (Theorem 5.7); tests agree |
| M_3^c: distances 1..3, no triangles 233, 333, generic order | [ABH], Theorem 4.19 | PROVED (3.3) | PROVED, all lengths; COMPUTED for 1, 2 | claim of R4 PROVED for d <= 2 (Theorem 5.10); tests agree |
| PL: generic partial order with a linear extension and a second generic linear order | [B], Corollary 1.4 (3) | PROVED (3.2) | PROVED, all lengths; COMPUTED for 1, 2 | tests: no counterexample |
| PG: generic partial order with a linear extension and an independent random graph | [B], Corollary 1.8 | PROVED (3.2) | PROVED, all lengths; COMPUTED for 1, 2 | tests: no counterexample |
| 2P: two generic partial orders, each with its own linear extension (< extends the first) | [B], Corollary 1.4 (4) | PROVED (3.2) | PROVED, all lengths | tests: no counterexample |
| GL: random graph with two generic linear orders | [B], Theorem 1.3 | PROVED (3.2) | PROVED, all lengths; COMPUTED for 1, 2 | tests: no counterexample |
| L3: three generic linear orders | [B], Corollary 1.4 (2) | PROVED (3.4) | PROVED, all lengths; COMPUTED for 1, 2 | tests: no counterexample (also d = 3) |

M_5 and M_3^c have no neutral distances, so [E1], Remark 3.11 does not cover them.

**New facts (PROVED here).** Lemma 2.1 (twin types give duo orbits); Lemma 2.2 ((H2) for all lengths follows from (H1) and primitivity of the stabilisers of finite sets on their orbits of points); Lemma 2.3; and in Section 5: the main step for all orbits of pairs of M_5 and of M_3^c (Theorems 5.7 and 5.10, by "truncated copies" of atoms and a common centre point), so both satisfy the claim of R4 for d <= 2 and every field. These proofs do not use the Ramsey property. They show that the absence of neutral distances ([E1], Section 3.7) is not an obstruction for d = 2.

**What remains open.** R4 itself. For M_5 and M_3^c: d >= 3. For PL, PG, 2P, GL, L3: no proof; only tests.

---

## 1. The task and the method

**R4.** Let A be a countable homogeneous structure with finitely many relations, one of them a linear order <. Suppose that the age of A is a Ramsey class, that A has no algebraicity (H1), and that A has least supports up to length d (H2). Then every equivariant subspace W of Lin_F binom(A, d) satisfies W = W^, for every field F.

Under (H1), (H2) is equivalent to "only coordinate equivalences up to length d" (the note, Lemma `lem:least-supports-coordinates`): every invariant equivalence relation on an orbit of increasing m-tuples, m <= d, is J-equality for some set J of positions. The crate tests this form (`primitive::primitive_on_tuples`).

**The criterion** ([G], Section 1.2): under (H1), the claim holds for all d <= d_0 if and only if BLin_F(Q) = Cog_F(Q) for every orbit Q of binom(A, m), 1 <= m <= d_0. For m = 1 this holds under (H1) and (H2) ([T], Corollary 6.12). So a counterexample to R4 with d = 2 is an orbit Q of pairs and a balanced vector of Q that is not a combination of cogs.

**One instance.** Let Q be an orbit of m-tuples, c a cog of a duo orbit of Q, and W the equivariant subspace that c generates. By [T], Lemma 6.5, W = Cog_F(Q). The sets E of W are F for Q and 0 for every other orbit ([T], proof of Theorem 6.10, (a) => (b)). So W^ = BLin_F(Q). For a finite structure S, the instance (cogs of Q, S) is exact if and only if every balanced vector of Q with support in S is a combination of cogs. The program uses several cogs as generators (the cogs of several duo orbits); they generate the same W, so this only helps the search. The crate decides an instance with the methods A, B, C of its `README.md`. The status Certificate needs no assumption. The status Evans uses EV, Theorem 2.8 and the Ramsey property. The status Counterexample is given only after a complete search. The status Undecided means that a limit was reached.

---

## 2. Three general lemmas

**Setting of this section.** A is a countable homogeneous structure. Its relations other than < are binary. Its age K has strong amalgamation, and K is determined by the structures with at most three points: a finite structure is in K if all its substructures with at most three points are in K. (This is (D3) of [G], Section 4.1.) A *twin type* is a structure t in K on two points u < v such that for every structure c in K on two points 0 < 1 the following two structures are in K: the structure on x < u < v with c on (x, u), c on (x, v) and t on (u, v); and the structure on u < v < x with c on (u, x), c on (v, x) and t on (u, v).

**Lemma 2.1 (twin types give duo orbits). PROVED.** Let X be a finite set and Q a G_X-orbit of X-increasing m-tuples. Let a be in Q, let t_1, ..., t_m be twin types, and let b be a tuple such that for every i: b_i is directly above a_i in the order of X, a and b; b_i has the relations of a_i to all points of X, a and b other than a_i and b_i; and (a_i, b_i) has the type t_i. Then (a, b) lies in a duo orbit of G_X. In particular, if z, z' are points with the same type over X and the type of (z, z') (or of (z', z)) is a twin type, then (z, z') lies in a duo orbit of G_X; I call (z, z') a *twin pair over X*.

*Proof. The proof builds a switch point by point, as in [E1], Lemma 3.3 (b), direction "if".* Let D be a finite set that contains X and a. Choose b''_1, ..., b''_m one after the other. Let D_i be D with b''_1, ..., b''_(i-1). Let B_i be the structure on D_i and a new point p, where p has the relations of a_i to all points of D_i other than a_i, the pair (a_i, p) has the type t_i, and p is directly above a_i in the order of D_i. Then B_i is in K: a substructure with at most three points that contains p is a copy of a substructure of D_i (if it does not contain a_i), or it is t_i, or it is a structure on {x, a_i, p} as in the definition of a twin type. By the extension property ([R], Lemma 3.2 (b)) some point b''_i of A realises B_i over D_i.
Let σ_i be the map on D and b''_1, ..., b''_m, without b''_i, that sends a_i to b''_i and fixes the other points. It preserves the binary relations: for a point of D_i by the choice of b''_i; for b''_j with j > i, the point b''_j has the relations of a_j to a_i and to b''_i, and b''_i has the relations of a_i to a_j. It preserves the order: no point of D_i is between a_i and b''_i, and a later point b''_j is directly above a_j. The relations are binary, so σ_i is an isomorphism between finite substructures, and it extends to an automorphism π_i (homogeneity). Then (sw1), (sw2), (sw3) of [T], Definition 6.1 hold. The structure on X, a and b'' is the structure on X, a and b, by the same three facts. So (a, b'') is in the G_X-orbit of (a, b). Since D is arbitrary, this orbit is a duo orbit. For the last sentence take m = 1 (if z' is below z, put p directly below z). ∎

The program `ramsey_r4` finds all twin types with this definition (function `twin_types`), and it builds the pairs (a, b) of the lemma with X empty (function `twin_pair`). So its generators are cogs of duo orbits.

**Lemma 2.2 ((H2) from primitivity over few points). PROVED.** Let A be homogeneous with a linear order and (H1) (any relations), and let m >= 1. Suppose that for every set X with at most m - 1 points, G_X is primitive on each G_X-orbit of points. Then every invariant equivalence relation E on an orbit O of increasing m-tuples is J-equality for some set J of positions.

*Proof. The proof is an induction on m. It finds an E-equivalent pair that differs at one position, frees this position by primitivity, and passes to the tuples without this position.* For m = 1 this is primitivity of G = G_∅. Let m >= 2 and suppose E is not equality. Let (a, b) be in E with a ≠ b, and let K be the set of the positions where a and b differ.
*Step 1: a pair that differs at exactly one position.* If a_K ⊆ {b_1, ..., b_m} and b_K ⊆ {a_1, ..., a_m}, then a and b have the same set of entries (outside K they agree, and the entries of a tuple are distinct), and since both are increasing, a = b. This is false. So for some j in K, a_j is not an entry of b (or b_j is not an entry of a; this case is symmetric). The point a_j is not in the finite set X = {b_1, ..., b_m} ∪ {a_i : i ≠ j}. By (H1) some g in G_X moves a_j. Then g a E g b = b E a, and g a differs from a exactly at position j.
*Step 2: position j is free.* For an (m-1)-tuple c' that is the tuple a without position j for some a in O, let O(c') be the set of the points z such that inserting z at position j into c' gives a tuple of O. It is one G_c'-orbit. The relation "the tuples with z and with z' at position j are E-equivalent" is a G_c'-invariant equivalence relation on O(c'). By Step 1 it is not equality for one c', and so for all c' (they form one G-orbit). By primitivity of G_c' (|c'| = m - 1) it is universal. So any two tuples of O that agree outside position j are E-equivalent.
*Step 3: induction.* Let O' be the orbit of the (m-1)-tuples obtained from O by deleting position j. For c', d' in O' put c' E' d' if some extensions c, d in O are E-equivalent. By Step 2, then all extensions are E-equivalent, so E' is an invariant equivalence relation on O'. By the induction hypothesis (with the sets of at most m - 2 points), E' is J'-equality for a set J' of positions other than j. Then E is J'-equality on O. ∎

**Lemma 2.3 (primitivity over finite sets). PROVED.** In the setting of this section let X be finite and R a G_X-orbit of points. If every two points of R are joined by a chain of twin pairs over X, then G_X is primitive on R.

*Proof. The proof uses the minimality of the cogs ([T], Lemma 6.5).* Let ~ be a G_X-invariant equivalence relation on R that is not equality, and suppose it has more than one class. Let V be the set of the vectors of Lin_F R whose sum over every class is 0. V is G_X-invariant and not zero. A twin pair (z, z') over X lies in a duo orbit (Lemma 2.1), so by [T], Lemma 6.5, V contains its cog z - z'. With the chains, V contains x - y for all x, y in R. For x, y in different classes, x - y is not in V. This is a contradiction. ∎

---

## 3. The structures

All seven structures have only binary relations besides <, and their ages are defined by axioms on at most three points (partial orders, linear orders, graphs, triangle inequalities). So the setting of Section 2 applies once strong amalgamation is known. The program checks the ages on small structures (Section 7.1): the numbers of structures with at most 4 points agree with a brute-force count, the ages are closed under substructures up to 4 points, and one-point amalgamation holds over bases with at most 2 or 3 points.

### 3.1 M_5: the generic ordered metric space with the distances 1, ..., 5

**Age.** All finite sets with a metric with values in {1, ..., 5} and a linear order (any). Relations D_1, ..., D_5 (D_r: distance r).

**Ramsey property. CITED.** [NVT], Chapter 2, Theorem 13 (attributed to Nešetřil), page 48 of the arXiv version: "Let T ⊂ ]0, +∞[ be closed under sums and S be an initial segment of T. Then M^<_S has the Ramsey property." Directly before it, M^<_S is "the class of all finite ordered metric spaces with distances in S", and directly after it the text says that in particular the classes M^<_(ω ∩ ]0, m]) with m > 0 in ω are Ramsey. I read these lines in the arXiv PDF (web search, this session). For m = 5 this is the age of M_5. I did not read the proof.

**(H1). PROVED.** The proof of [E1], Lemma 3.1 (a) (amalgamation by shortest paths through the common part, capped at the largest distance) works verbatim with 4 replaced by 5. So the age has strong amalgamation, and M_5 has (H1) by [R], Lemma 3.2 (c).

**Twin types. PROVED and COMPUTED.** A two-point structure with distance e is a twin type if and only if (e, c, c) is metric for every c in {1, ..., 5}, that is, e <= 2. The program finds exactly the distances 1 and 2.

**(H2) for every length. PROVED.** Let X be finite and x ≠ y two points with the same type over X. If d(x, y) <= 2, then (x, y) is a twin pair over X. If D = d(x, y) >= 3, let f(s) = d(x, s) for s in X, f(x) = 2 and f(y) = D - 2. This is a Katetov function: (2, d(x, s), d(x, s)) and (D - 2, d(y, s), d(y, s)) are metric because D <= d(x, s) + d(s, y) = 2 d(y, s), and (2, D - 2, D) is metric. A point z that realises f directly above x has the type of x over X and d(z, y) = D - 2. By induction on D, x and y are joined by a chain of twin pairs over X. By Lemma 2.3, G_X is primitive on its orbits of points, for every finite X. Lemma 2.2 gives (H2) for every length.
The exact test of the crate for length 2 did not finish within 300 seconds for one orbit (Section 7.1). It is not needed.

### 3.2 The four free superpositions PL, PG, 2P, GL

**Ages.**
- PL: finite sets with a strict partial order P, a linear order < that extends P, and a second linear order L (any).
- PG: finite sets with a strict partial order P, a linear order < that extends P, and a graph E (any).
- 2P: finite sets with strict partial orders P_1, P_2 and linear orders <, L such that < extends P_1 and L extends P_2.
- GL: finite sets with a graph E and two linear orders <, L.

**Ramsey property. CITED** from [B], which I read in the published PDF (web search, this session). [B], Theorem 1.3: if C_1 and C_2 are strong amalgamation classes with the Ramsey property, with disjoint finite signatures, then C_1 ∧ C_2 (the finite structures whose two reducts are in C_1 and C_2) has the Ramsey property. [B], Corollary 1.4 lists as Ramsey: "(3) the class of all finite posets with a linear extension and an additional arbitrary linear order" (this is PL) and "(4) the class of all finite sets carrying two posets, a linear extension of the first, and a linear extension of the second poset" (this is 2P). [B], Corollary 1.8: C_1 ∧ C_2 is Ramsey for C_1 among the linearly ordered tournaments, graphs, K_n-free graphs, linearly extended posets, convexly ordered C-relations, affine spaces, and C_2 among the tournaments, graphs, K_n-free graphs; with C_1 the linearly extended posets and C_2 the graphs this is PG. GL is [B], Theorem 1.3 with C_1 the ordered graphs (Ramsey: Nešetřil and Rödl; KPT, Theorem 6.2, as cited in the crate) and C_2 the linear orders (Ramsey's theorem).

**(H1). PROVED.** Each component class has strong amalgamation: linear orders by [R], Lemma 3.1; graphs by free amalgamation; linearly extended posets by the note, Lemma `lem:poset-extension` (cited in [G], Section 4.5, fact (a)). The strong amalgams of the two reducts can be taken on the same set (the union of the two structures), because the classes are closed under substructures. So the superposition has strong amalgamation, and (H1) holds by [R], Lemma 3.2 (c).

**Twin types. PROVED and COMPUTED.** In all four structures every structure t on two points is a twin type. The axioms on three points are: each of P, P_1, P_2, L is irreflexive and transitive (hence asymmetric), L is total, P lies inside <, P_2 lies inside L, and E is symmetric and irreflexive. In a structure on x, u, v as in the definition, the conditions on pairs hold because c and t are in K. Transitivity R(p, q), R(q, r) => R(p, r): if the middle point q is x, then R(u, x) and R(x, v) (or R(v, x) and R(x, u)) cannot both hold, since R(u, x) <=> R(v, x) and R is asymmetric; if the middle point is u or v, the conclusion is a relation between x and u or v, which holds because x is related to u and v in the same way. The program finds 4, 4, 8, 4 twin types, which are all the structures on two points (Section 7.1).

**(H2) for every length. PROVED; COMPUTED for the lengths 1 and 2 for PL, PG, GL.** Two points with the same type over a finite set X form a twin pair over X, because every type of pairs is a twin type. By Lemma 2.3 every G_X is primitive on its orbits of points, and Lemma 2.2 gives (H2) for every length. The exact test of the crate confirms primitivity on pairs for PL, PG and GL; for 2P it did not finish within 300 seconds per orbit.

**Why these structures are not covered.** None of them is a free amalgamation structure with a generic order (the second linear order, or the partial order inside <, is not free). [G], Theorems 4.4 to 4.6 treat T1[c] (two linear orders and colours) and T2 (a partial order with a linear extension); the structures here add a further relation to these. I did not try to extend the proofs of [G] to them; it is likely that the sorting arguments of [G], Theorems 4.4 and 4.5 extend, but this is not checked.

### 3.3 M_3^c: distances 1, 2, 3 and no triangles 233, 333

**Age.** All finite sets with a metric with values in {1, 2, 3} in which no triangle has the distances (2, 3, 3) or (3, 3, 3), and a linear order (any). In the notation of Aranda, Bradley-Williams, Hubička, Karamanlis, Kompatscher, Konečný, Pawliuk, *Ramsey expansions of metrically homogeneous graphs*, arXiv:1707.02612v7 ([ABH]), this is the class A^3_(1,3,8,9) of Definition 1.6 there with all linear orders: K_1 = 1 and K_2 = 3 forbid nothing for δ = 3; C_0 = 8 forbids the even perimeter 8, that is (2, 3, 3); C_1 = 9 forbids the odd perimeter 9, that is (3, 3, 3). I checked these inequalities by hand.

**Why this structure.** It has no neutral distances in the sense of [E1], Remark 3.11: by (n3) the colour e must satisfy "(e, c, c) is allowed for every c", so e = 1 ((2, 3, 3) is forbidden); by (n1) with e in N the triangle (1, 1, 3) would be allowed, which is false. Its only twin type is the distance 1 (COMPUTED; by hand: (e, 3, 3) is allowed only for e = 1). Also, the points at distance 3 from a fixed point have pairwise distance 1 (the triangles (2, 3, 3), (3, 3, 3) are forbidden), so the neighbourhoods of Q_3 are cliques.

**Ramsey property. CITED.** [ABH], Table 1 (all admissible parameters with δ = 3), row "No 5-anticycle": (δ, K_1, K_2, C_0, C_1) = (3, 1, 3, 8, 9), case (III) of Cherlin's Admissibility Theorem (Theorem 3.2 there). By Definition 4.1 there, admissible parameters are primitive if they satisfy case (II) or (III) and are not antipodal, "in other words, the triangle δδa for some a >= 1 is permitted and C_0, C_1 >= 2δ + 2"; here (3, 3, 1) is permitted and C_0 = 8, C_1 = 9 >= 8. Theorem 4.19 there: "For every choice of admissible primitive parameters δ, K_1, K_2, C_0 and C_1, the class of free orderings of A^δ_(K_1,K_2,C_0,C_1) is Ramsey and has the expansion property." I read these places in the arXiv PDF (v7, this session). I did not read the proof.

**(H1). PROVED.** Strong amalgamation of the metric spaces: let B_1, B_2 be in the class with intersection B_0. For x in B_1 minus B_0 and y in B_2 minus B_0 put d(x, y) = 1 if some b in B_0 has d(x, b) = d(y, b) = 3, and d(x, y) = 2 otherwise. Claim: the result is in the class.
(i) If d(x, b) = d(y, b) = 3 for some b in B_0, then |d(x, b') - d(y, b')| <= 1 for every b' in B_0. Otherwise, say d(x, b') = 1 and d(y, b') = 3. In B_2 the triangle (b, b', y) has two sides 3, so d(b, b') = 1. Then the triangle (x, b, b') of B_1 has the sides (3, 1, 1), which is not metric.
(ii) Triangles (x, y, b) with b in B_0: if d(x, y) = 1, then by (i) the sides are (1, p, q) with |p - q| <= 1 and perimeter at most 7: allowed. If d(x, y) = 2, the sides are (2, p, q) with (p, q) ≠ (3, 3): metric (|p - q| <= 2) and not forbidden.
(iii) Triangles (x, y, y') with y, y' in B_2 minus B_0: the sides are (d(x, y), d(x, y'), d(y, y')) with the first two in {1, 2}. The only bad case is (1, 1, 3). Then there are b, b' in B_0 with d(x, b) = d(y, b) = 3 and d(x, b') = d(y', b') = 3. By (i) for the pair (x, y') and the point b, d(y', b) is 2 or 3. The triangle (y, y', b) of B_2 has the sides (3, d(y', b), 3), which is forbidden. So this case does not occur. Triangles (x, x', y) are symmetric.
The linear orders amalgamate by [R], Lemma 3.1. So the age has strong amalgamation, and (H1) holds by [R], Lemma 3.2 (c). The program also finds strong one-point amalgamation over all bases with at most 3 points (COMPUTED).

**(H2) for every length. PROVED and COMPUTED (lengths 1, 2).** Let X be finite and x ≠ y with the same type over X; put D = d(x, y) and c(s) = d(x, s) = d(y, s). If D = 1, (x, y) is a twin pair over X. If D = 2, a point z with d(z, s) = c(s), d(z, x) = d(z, y) = 1 exists (its triangles are (1, c, c), allowed for c <= 3, and (1, 1, 2)), and (x, z), (z, y) are twin pairs over X. If D = 3, the triangle (3, c(s), c(s)) is allowed only for c(s) = 2; so c(s) = 2 for all s, and a point z with d(z, s) = 2, d(z, x) = 1, d(z, y) = 2 exists (triangles (1, 2, 2), (2, 2, 2), (1, 2, 3)); then use the case D = 2 for (z, y). Lemma 2.3 and Lemma 2.2 give (H2) for every length.

### 3.4 Three generic linear orders (L3)

The class of all finite sets with three linear orders. Ramsey: [B], Corollary 1.4 (2) (CITED). (H1), twin types (all four types of pairs) and (H2) as in Section 3.2. It is close to T1 = T1[1] of [G], Theorem 4.4, and the sorting proof there probably extends; I include it because the task lists it.

### 3.5 Rejected or not tested

- Convexly ordered binary branching C-relations: rejected without a test, by the warning of the task (the meet of a pair gives an invariant equivalence relation on pairs, so (H2) fails for length 2).
- The 3-uniform hypergraph with two generic linear orders ([B], Theorem 1.3): not tested; the program handles binary relations only.
- Metrically homogeneous graphs with forbidden triangles: not tested.

---

## 4. Results of the tests

**What one run does.** For every orbit Q of d-tuples (or the orbits named in the command), the program builds cogs of Q (Lemma 2.1; `all`: all choices of twin types at the positions, `diag`: the same twin type at all positions, `one`: one cog), and tests the instance (cogs, S) for every structure S of a list: all structures with N points (`all`, a random sample if COUNT is smaller), or random structures with N points (`uniform`, `sparse`, `dense`, `graph`) of which only those with a balanced space that is not zero are kept. The column "balanced space not zero" counts the informative instances.

**Totals (COMPUTED, Section 7.2 and 7.3).**

| structure | d | fields | instances | balanced space not zero | Certificate | Evans | Counterexample | Undecided |
|---|---|---|---|---|---|---|---|---|
| PL | 2 | F_2, F_3, F_5, Q | 344 480 | 24 672 | 338 136 | 6 344 | 0 | 0 |
| PG | 2 | F_2, F_3, F_5, Q | 81 240 | 3 513 | 79 740 | 1 500 | 0 | 0 |
| GL | 2 | F_2, F_3, F_5, Q | 81 240 | 4 955 | 79 440 | 1 800 | 0 | 0 |
| 2P | 2 | F_2, F_3, F_5, Q | 308 640 | 1 952 | 307 324 | 1 316 | 0 | 0 |
| L3 | 2 | F_2, F_3, F_5, Q | 58 400 | 6 496 | 57 120 | 1 280 | 0 | 0 |
| M_3^c | 2 | F_2, F_3, F_5, Q | 1 762 | 960 | 1 334 | 428 | 0 | 0 |
| M_5 | 2 | F_2, F_3, F_5, Q | 2 286 | 290 | 2 251 | 27 | 0 | 8 (smaller limits; orbits Q_2, Q_5; covered by Theorem 5.7) |
| L3 | 3 | F_2, F_3, F_5 | 104 | 104 | 18 | 86 | 0 | 0 |
| PL | 3 | F_2, F_3 | 24 | 24 | 6 | 17 | 0 | 1 (exact by hand, Section 7.3) |
| PG | 3 | F_2 | 4 | 4 | 4 | 0 | 0 | 0 |
| M_3^c | 3 | F_3 | 21 | 21 | 19 | 2 | 0 | 0 |
| GL, 2P | 3 | F_2, F_3 | 0 | 0 | 0 | 0 | 0 | 0 (no informative structure found, or stopped in the first orbit) |

The rows for d = 3 count only complete orbits of the runs of Section 7.3.

- PL, PG, GL, 2P, L3, M_3^c: every decided instance is exact (status Certificate or Evans), and there is no Counterexample. The only undecided instance (PL, d = 3) is exact by hand: its balanced vector is a cog of another duo orbit (Section 7.3).
- M_5: no Counterexample. The search of method C is slow for M_5 (up to 230 seconds for one instance with 6 points), and some runs stopped at 300 seconds. With smaller limits the program leaves some instances of Q_2, Q_5 undecided. Theorem 5.7 proves the main step for all orbits of pairs, so these instances are exact.
- Structured instances: the alternating cycles of Q_3 in M_3^c with 6 and 8 points are exact (Certificate, Evans); with 10 and 12 points the search did not end; Proposition 5.4 proves them.
- d = 3: random structures with 6 or 7 points rarely have a balanced space that is not zero for an orbit of triples, so these tests are small (153 informative instances in all, none for GL and 2P). (H2) up to length 3 holds for all seven structures (Section 3).

---

## 5. The metric spaces: proofs by hand

Let U_δ be the generic ordered metric space with the distances 1, ..., δ (δ >= 2), and Q_r the orbit of the pairs x < y with d(x, y) = r. (M_5 = U_5.) **New points.** In U_δ and in M_3^c, let Z be the current finite set of points, Y a subset, and f a function from Y to the distances such that all triangles formed by a new point with the values f and two points of Y are allowed. Then for every cut of Z some point outside Z realises f on Y: the metric space on Y and the new point is in the class (D3); amalgamate it with Z over Y (strong amalgamation, Sections 3.1 and 3.3); the order is independent of the metric, so put the new point into the given cut; and use the extension property ([R], Lemma 3.2 (b)). I use this without comment below. [E1], Lemma 3.3 holds for U_δ with the same proof: (a, b) lies in a duo orbit if d(a_i, b_i) <= 2, b_i has the distances of a_i to the other points of a and b, and no point of a, b is between a_i and b_i. For Q_r the four points of a cog satisfy {a_1, b_1} < {a_2, b_2}, so the last condition is automatic.

**Lemma 5.1 (products). PROVED.** Let 2r >= δ. Let x, x' < y, y' be points with d(x, y) = d(x, y') = d(x', y) = d(x', y') = r. Then the product (x - x') ⊗ (y - y') := (x, y) - (x, y') - (x', y) + (x', y') is in Cog_F(Q_r).

*Proof. The proof joins x to x' and y to y' by chains of steps of length at most 2, and multiplies the chains.* Let D = d(x, x') and k = ⌈D/2⌉. Let Z be the metric space of k + 1 points z_0 = x, z_1, ..., z_k = x' on a line: d(z_i, z_j) = |t_i - t_j| with t_i = 2i for i < k and t_k = D. Its distances are integers between 1 and D <= δ, and d(z_i, z_(i+1)) <= 2. In the same way let W be a line y = w_0, ..., w_l = y'. Let the window be Z ∪ W, with all distances between Z and W equal to r, and with all points of Z below all points of W (inside Z and W keep the orders of x, x' and of y, y', and put the new points anywhere). It is a metric space: a triangle with two points in Z and one in W has the sides (d(z, z'), r, r), and d(z, z') <= δ <= 2r. It contains x, x', y, y' with their structure, so it embeds into U_δ over these points. Now (x - x') ⊗ (y - y') is the sum over i, j of (z_i - z_(i+1)) ⊗ (w_j - w_(j+1)). Each term is plus or minus the cog of the pair ((z_i, w_j), (z_(i+1), w_(j+1))) (or with the two points of a position exchanged, so that b is above a): the distances of z_i and z_(i+1) are at most 2, their distances to w_j and w_(j+1) are r, and the same for the w's. ∎

**Proposition 5.2 (the orbits Q_r with 2r >= δ). PROVED.** If 2r >= δ, then BLin_F(Q_r) = Cog_F(Q_r) for S empty.

*Proof. The proof writes a balanced vector as a sum of products with one common new point.* Let u be in BLin_F(Q_r). Let w be a point above all points of the support of u with d(w, p) = r for all points p of the support. It exists, because (r, r, d(p, p')) is metric when d(p, p') <= δ <= 2r. Put u' = sum over (x, y) of u(x, y) (x, w). The coefficient of (x, w) in u' is the row sum of u at x, which is 0. So u = u - u' = sum over y of sum over x of u(x, y) ((x, y) - (x, w)). Fix y and a point x_0 with (x_0, y) in the support. The column sum of u at y is 0, so the inner sum equals sum over x of u(x, y) (x - x_0) ⊗ (y - w). In each product the four distances are r, and x, x_0 < y, w. By Lemma 5.1 every product is in Cog_F(Q_r). ∎

**Proposition 5.3 (the orbit Q_2 of M_3^c). PROVED.** In M_3^c, BLin_F(Q_2) = Cog_F(Q_2) for S empty.

*Proof. The proof is the proof of Lemma 5.1 and Proposition 5.2, with lines of steps 1 and the common distance 2.* Three facts about M_3^c: (a) every triangle (2, 2, c) with c in {1, 2, 3} is allowed (perimeter at most 7); (b) for D <= 3, the line z_0, ..., z_D with d(z_i, z_j) = |i - j| is in the age (its triangles are (1, 1, 2) and (1, 2, 3)); (c) the only twin type is the distance 1. Products: let x, x' < y, y' with the four distances 2 between {x, x'} and {y, y'}. Take lines from x to x' and from y to y' with steps 1 (D = d(x, x') <= 3), all distances between the two lines equal to 2, and the first line below the second. By (a) and (b) this window is in the age. The product (x - x') ⊗ (y - y') is the sum of the products of consecutive points, and each of them is a cog of a duo orbit (Lemma 2.1 with the twin type 1). Cone: for u in BLin_F(Q_2), a point w above the support with the distance 2 to every point of the support exists by (a). The computation of Proposition 5.2 writes u as a sum of products (x - x_0) ⊗ (y - w) with the four distances 2. ∎

**Proposition 5.4 (the alternating cycles of Q_3 in M_3^c). PROVED.** Let k >= 3. Let S_k consist of points x_1 < ... < x_k < y_1 < ... < y_k of M_3^c with: d(x_i, x_j) = 1 if i, j are cyclically adjacent and 2 otherwise; the same for the y's; d(x_i, y_j) = 3 if j = i or j = i - 1 (indices modulo k) and 2 otherwise. (S_k is in the age; the program asserts this, command `cycle3`.) Let v_k = sum over i of ((x_i, y_i) - (x_i, y_(i-1))). Then v_k is balanced and v_k is in Cog_F(Q_3) for every field F.

*Proof. The proof first replaces every x_i by a point x'_i so that the new points have pairwise distance 1, and then uses one common point w as in Proposition 5.2.* For points p, p', q, q' write (p - p') ⊗ (q - q') = (p, q) - (p, q') - (p', q) + (p', q').
*The window.* Add points x'_1, ..., x'_k and w with: d(x'_i, x'_j) = 1, d(x'_i, x_j) = 1 for all i, j; d(x'_i, y_j) = 3 if j = i or j = i - 1, and 2 otherwise; d(w, x_j) = 2, d(w, x'_i) = 3, d(w, y_j) = 1. Order: x_1 < ... < x_k < x'_1 < ... < x'_k < y_1 < ... < y_k < w. All triangles are allowed. The triangles inside S_k are checked by the program. The new triangles have the sides: (1, 1, 1 or 2) for x'_i and two points among the x's and x''s; (1, p, q) with p, q in {2, 3} for x'_i, a point x_a or x'_j, and y_b; for x'_i, y_a, y_b: (3, 3, 1) if {a, b} = {i - 1, i} (then y_a, y_b are adjacent), and otherwise (3, 2, 1 or 2) or (2, 2, 1 or 2); for w: (2, 2, ·), (3, 1, 2), (3, 3, 1), (2, 1, 2 or 3), (3, 1, 2 or 3), (1, 1, 1 or 2). Each of these is metric and is neither (2, 3, 3) nor (3, 3, 3).
*First step.* Let v' = sum over i of ((x'_i, y_i) - (x'_i, y_(i-1))). Then v_k - v' = sum over i of (x_i - x'_i) ⊗ (y_i - y_(i-1)). The i-th term is the cog of the pair a = (x_i, y_i), b = (x'_i, y_(i-1)) (up to the sign that comes from the side of b_2): d(x_i, x'_i) = 1, and x'_i has the distances 3 of x_i to y_i and y_(i-1); d(y_i, y_(i-1)) = 1, and y_(i-1) has the distances 3 of y_i to x_i and x'_i; and {x_i, x'_i} < {y_i, y_(i-1)}. By Lemma 2.1 (the only twin type is the distance 1) this pair lies in a duo orbit.
*Second step.* For each i, the coefficients of v' on the pairs with first entry x'_i sum to 0. So the vector u = sum over (p, q) of v'(p, q) · (p, w) is 0, and v' = v' - u = sum over j of (x'_j - x'_(j+1)) ⊗ (y_j - w). The j-th term is the cog of a = (x'_j, y_j), b = (x'_(j+1), w): d(x'_j, x'_(j+1)) = 1, and both have the distance 3 to y_j and to w; d(y_j, w) = 1, and both have the distance 3 to x'_j and x'_(j+1); and {x'_j, x'_(j+1)} < {y_j, w}. The coefficients are ±1, so the identity holds over every field. ∎

The program finds the status Certificate for k = 3 and Evans for k = 4; for k = 5, 6 its search did not end within 300 seconds (Section 7). The proposition decides these instances by hand.

**Proposition 5.5 (Q_1 in M_5 with close right atoms). PROVED.** In M_5, let u be in BLin_F(Q_1) (S empty), and suppose that the second entries of the pairs in the support of u (the *right atoms*) have pairwise distance at most 4. Then u is in Cog_F(Q_1). The same holds if the first entries (the *left atoms*) have pairwise distance at most 4.

*Proof. The proof replaces every left atom by a point that is adjacent to its partners and to one common centre w, and then uses w as in Proposition 5.2.* Write "adjacent" for "at distance 1". Let R be the set of right atoms and L the set of left atoms (a point can be in both).
*The centre.* Let w be a new point above all atoms with d(w, z) = 2 for z in R and d(w, z) = 3 for z in L minus R. This is a Katetov function: two points of R give (2, 2, d) with d <= 4; a point of R and a point of L minus R give (2, 3, d), metric for 1 <= d <= 5; two points of L minus R give (3, 3, d).
*The replacements.* For a left atom x let P(x) be the set of its partners (the right atoms p with (x, p) in the support); they are adjacent to x, so they have pairwise distance at most 2. Let E_x be a new point below all right atoms with d(E_x, w) = 1, d(E_x, p) = 1 for p in P(x), and d(E_x, x) = 2. These values form a Katetov function on {w, x} ∪ P(x): the triples are (1, 1, d(p, p')) with d(p, p') <= 2, (1, 1, 2) for w and p, (2, 1, 1) for x and p, and (2, 1, d(x, w)) with d(x, w) in {2, 3}. So E_x exists (extend the function to all other points by the maximal Katetov extension, and use the extension property). Choose the points E_x one after the other.
*First step.* Let u' be u with every left atom x replaced by E_x. Since the row sum of u at x is 0, u - u' = sum over x of sum over p in P(x) of u(x, p) (x - E_x) ⊗ (p - p_x), where p_x is a fixed element of P(x). Each term is a cog: d(x, E_x) = 2 and both are adjacent to p and p_x; d(p, p_x) <= 2 and both are adjacent to x and E_x; and {x, E_x} < {p, p_x}.
*Second step.* The left atoms of u' are the points E_x; all are adjacent to w. As in Proposition 5.2, u' = sum over p of sum over e of u'(e, p) (e - e_p) ⊗ (p - w), with e_p a fixed left atom of u' adjacent to p. Each term is a cog: d(e, e_p) <= 2 (both are adjacent to w), and both are adjacent to p and w; d(p, w) = 2, and both p and w are adjacent to e and e_p; and {e, e_p} < {p, w}. The coefficients are integers, so this holds over every field.
For the second statement use the mirror construction: w below all atoms, at distance 2 from the left atoms and 3 from the others, and replace the right atoms. ∎

This generalises the octagon of [E1], Proposition 3.10. For δ = 4 the hypothesis always holds. The next lemma removes the hypothesis for δ = 5.

**Lemma 5.6 (truncated copies). PROVED.** (a) In M_5, let Z be a finite set and z in Z. For every cut of Z there is a point z' outside Z in this cut with d(z', z) = 2 and d(z', y) = min(d(z, y), 4) for all y in Z other than z. (b) In M_3^c the same holds with d(z', z) = 1 and d(z', y) = min(d(z, y), 2).

*Proof. The proof checks that the prescribed distances form a Katetov function, and uses the extension property.* (a) Put f(z) = 2 and f(y) = min(d(z, y), 4). For y, y' other than z, with a = d(z, y), b = d(z, y'), c = d(y, y'): |min(a, 4) - min(b, 4)| <= |a - b| <= c; and c <= min(a, 4) + min(b, 4), because c <= a + b, and if a = 5 then c <= 5 <= 4 + min(b, 4). For y and z: (2, min(a, 4), a) is metric since a - min(a, 4) <= 1. (b) Put f(z) = 1 and f(y) = min(d(z, y), 2). Metric: as in (a), with 3 <= 2 + 1. Forbidden triangles: a triangle (f(y), f(y'), c) with f-values at most 2 is forbidden only if it is (2, 3, 3), which needs two sides 3; the triangle (1, a, min(a, 2)) has perimeter at most 6. ∎

**Theorem 5.7 (the main step for pairs in M_5). PROVED.** In M_5, BLin_F(Q_r) = Cog_F(Q_r) for r = 1, ..., 5, S empty and every field F. Hence the claim of R4 holds for M_5 for d <= 2 and every field.

*Proof. The proof brings the atoms close together by truncated copies, and then uses a centre as in Propositions 5.2 and 5.5.* For r >= 3 this is Proposition 5.2. Below, "partners" are as in Proposition 5.5, and every replacement of an atom by a new point keeps the vector balanced. Two rules are used again and again.
(R1) A pair ((a_1, a_2), (b_1, b_2)) with {a_1, b_1} < {a_2, b_2}, all four distances between {a_1, b_1} and {a_2, b_2} equal to r, d(a_1, b_1) <= 2 and d(a_2, b_2) <= 2 is in a duo orbit ([E1], Lemma 3.3, valid for every δ, or Lemma 2.1), so (a_1 - b_1) ⊗ (a_2 - b_2) is plus or minus a cog.
(R2) Let r = 2, let x, x' be at distance <= 2, let p, p' be at distance D in {3, 4}, with all four distances between {x, x'} and {p, p'} equal to 2 and {x, x'} < {p, p'}. A point m above x, x' with d(m, x) = d(m, x') = d(m, p) = 2 and d(m, p') = D - 2 exists (the triangles are (2, 2, d(x, x')), (2, 2, 2), (2, D - 2, 2) and (2, D - 2, D)). Then (x - x') ⊗ (p - p') = (x - x') ⊗ (p - m) + (x - x') ⊗ (m - p'), a sum of two cogs by (R1). The same holds with the roles of the two positions exchanged.
*r = 1.* Let u be in BLin_F(Q_1). For every right atom p, one after the other, add a truncated copy G_p above all points (Lemma 5.6 (a), with Z the current set of points). It is adjacent to the partners of p (min(1, 4) = 1) and d(p, G_p) = 2. Replace p by G_p. The difference is the sum over p and over its partners x of u(x, p) (x - x_p) ⊗ (p - G_p), with x_p a fixed partner of p; each term is a cog by (R1) (two partners of p have distance <= 2). The new right atoms have pairwise distance <= 4. Proposition 5.5 finishes the proof.
*r = 2.* Let u be in BLin_F(Q_2). First replace every right atom p by a truncated copy G_p above all points, and then every left atom x by a truncated copy F_x below all points (Lemma 5.6 (a), each time with Z the current set of points). The copies keep the distance 2 to the partners. The differences are sums of products (x - x_p) ⊗ (p - G_p) and (x - F_x) ⊗ (q - q_x) with the four cross distances 2, d(p, G_p) = d(x, F_x) = 2, and d(x, x_p), d(q, q_x) <= 4 (two partners of one atom); by (R1) and (R2) they are combinations of cogs. Now any two left atoms and any two right atoms have distance <= 4. Let w be a new point above all points with d(w, z) = 2 for every right atom z and d(w, z) = 3 for the other points z of the current set (Katetov as in Proposition 5.5). For the left atoms x, one after the other, let E_x be a new point below all right atoms with d(E_x, z) = 2 for z in P(x) ∪ {x, w} ∪ {the earlier points E_x'}, and d(E_x, z) = 3 for all other current points z. This is a Katetov function: any two of the points with the value 2 have distance <= 4 (two right atoms; x and a partner; w and a right atom or x; an earlier E_x' has the distances 2 or 3 to all points that existed before it, and 2 to the later E's), so their triangles (2, 2, c) are metric; the triangles (2, 3, c) and (3, 3, c) are metric for all c <= 5. Replace every left atom x by E_x. The difference is a sum of products (x - E_x) ⊗ (p - p_x) with four cross distances 2, d(x, E_x) = 2 and d(p, p_x) <= 4, so a combination of cogs by (R1) and (R2). In the new vector u', all left atoms have pairwise distance 2 and distance 2 to w, and all right atoms have distance 2 to w. As in Proposition 5.2, u' = sum over p of sum over e of u'(e, p) (e - e_p) ⊗ (p - w), and each term is a cog by (R1). All coefficients are integers, so the proof works over every field.
The second sentence follows from the criterion ([G], Section 1.2) and [T], Corollary 6.12 (d <= 1), with (H1) and (H2) from Section 3.1. ∎

**Proposition 5.8 (the orbit Q_1 of M_3^c). PROVED.** In M_3^c, BLin_F(Q_1) = Cog_F(Q_1) for S empty.

*Proof. The same method, with truncated copies at distance 1 and chains of length 2.* The only twin type is the distance 1. (R1') A pair as in (R1) with r = 1 and d(a_1, b_1) = d(a_2, b_2) = 1 is in a duo orbit (Lemma 2.1). (R2') If x, x' have distance 2 and all four distances to p, p' are 1, with d(p, p') <= 2 and {x, x'} < {p, p'}, then a point m below p, p' adjacent to x, x', p, p' exists (all triangles are (1, 1, 1) or (1, 1, 2)), and (x - x') ⊗ (p - p') = (x - m) ⊗ (p - p') + (m - x') ⊗ (p - p'); the same with the positions exchanged. So every product with four cross distances 1 and distances <= 2 inside the two positions is a combination of cogs.
Replace every right atom by a truncated copy above all points, then every left atom by a truncated copy below all points (Lemma 5.6 (b)). The copies keep the distance 1 to the partners, and two partners of one atom have distance <= 2; so the differences are combinations of cogs by (R1') and (R2'). Afterwards all atoms have pairwise distance <= 2: the right atoms among themselves, the left atoms among themselves, and a left atom (created later) to a right atom. Let w be a new point above all points, adjacent to all atoms (triangles (1, 1, c) with c <= 2). Then u' = sum over p of sum over e of u'(e, p) (e - e_p) ⊗ (p - w), where e, e_p are adjacent to p and w, d(e, e_p) <= 2, and d(p, w) = 1; each term is a combination of cogs by (R1') and (R2'). ∎

**Proposition 5.9 (the orbit Q_3 of M_3^c). PROVED.** In M_3^c, BLin_F(Q_3) = Cog_F(Q_3) for S empty.

*Proof. The proof generalises Proposition 5.4: first the right atoms come within distance 2 of each other, then the left atoms are replaced by points with pairwise distance 1, then a centre finishes.* Write N_3(z) for the set of points at distance 3 from z; it is a clique (pairwise distance 1), because (2, 3, 3) and (3, 3, 3) are forbidden. The partners of an atom lie in such a set, so two partners of one atom have distance 1. The only twin type is 1; so a product (a_1 - b_1) ⊗ (a_2 - b_2) with {a_1, b_1} < {a_2, b_2}, the four cross distances 3 and d(a_1, b_1) = d(a_2, b_2) = 1 is plus or minus a cog of a duo orbit (Lemma 2.1). Let u be in BLin_F(Q_3).
*(A) Right atoms.* For every right atom p, one after the other, add a new point G_p above all points with d(G_p, p) = 1, d(G_p, y) = 3 for the partners y of p, and d(G_p, y) = min(d(p, y), 2) for all other current points y. The triangles with two points y, y' are allowed: for two partners, (3, 3, 1); for a partner y and another point y', the triangle (p, y, y') = (3, a', c) is allowed, and the new triangle is the same if a' = d(p, y') <= 2, and (3, 2, 1) if a' = 3 (then c = 1); for two other points, as in Lemma 5.6 (b); with p: (1, 3, 3) and (1, a, min(a, 2)). Replace p by G_p. The difference is a sum of products (x - x_p) ⊗ (p - G_p), with x, x_p partners of p (distance 1) and four cross distances 3; these are cogs. Afterwards the right atoms are new points; a later G_p has distance min(·, 2) <= 2 to an earlier one, because an earlier G is not a partner of p (partners are left atoms). So the right atoms have pairwise distance <= 2, and no point is both a left and a right atom.
*(B) Left atoms.* For the left atoms x, one after the other, add a new point x' below all right atoms with these distances to the set Y of the current atoms and of the earlier new points: d(x', x) = 1; d(x', p) = 3 for the partners p of x; d(x', q) = 2 for the other right atoms q; for a left atom y ≠ x that is not replaced yet, d(x', y) = 1 if d(y, p) = 3 for some partner p of x, and 2 otherwise; d(x', x'') = 1 for the earlier new points x''. All triangles of x' with two points of Y are allowed. I list the pairs. (x, p): (1, 3, 3). (x, q): (1, 2, c), c <= 3. (x, y): if the value at y is 1, then y and x lie in N_3(p), so d(x, y) = 1 and the triangle is (1, 1, 1); otherwise (1, 2, c). (x, x''): (1, 1, c) with c <= 2, because x'' gave x the value 1 or 2. (p, p'): (3, 3, 1). (p, q): (3, 2, c) with c <= 2. (p, y): if d(p, y) = 3, the value at y is 1 and the triangle is (3, 1, 3); if the value at y is 1 because d(p', y) = 3 for another partner p', then d(p, y) >= 2 (the triangle (p, p', y) has the sides 1 and 3), and the triangle is (3, 1, 2) or (3, 1, 3); otherwise (3, 2, c) with c <= 2. (p, x'') and (q, x''): x'' gave every right atom the value 2 or 3, so the triangles are (3, 1, 2), (3, 1, 3), (2, 1, 2), (2, 1, 3). (q, q'): (2, 2, c), c <= 2. (q, y): (2, 1 or 2, c). (y, y'): with values 1, 1 both y, y' have distance 1 to x, so c <= 2; the other cases are (1, 2, c), (2, 2, c). (y, x''): (1 or 2, 1, c) with c <= 2. (x'', x'''): (1, 1, 1). Each of these is metric and is not (2, 3, 3) or (3, 3, 3). Replace x by x'. The difference is a sum of products (x - x') ⊗ (p - p_x) with p, p_x partners of x (distance 1), d(x, x') = 1 and four cross distances 3; these are cogs.
*(C) Centre.* Now the left atoms have pairwise distance 1, the right atoms have pairwise distance <= 2, and a left atom has the distance 3 or 2 to a right atom. Let w be a new point above all points with d(w, e) = 3 for the left atoms e and d(w, p) = 1 for the right atoms p; its triangles with two atoms are (3, 3, 1), (1, 1, c) with c <= 2, and (3, 1, 2), (3, 1, 3). As in Proposition 5.2, the vector is the sum over p and e of u'(e, p) (e - e_p) ⊗ (p - w), and each term is a cog (d(e, e_p) = 1, d(p, w) = 1, four cross distances 3). The coefficients are integers. ∎

**Theorem 5.10 (the main step for pairs in M_3^c). PROVED.** In M_3^c, BLin_F(Q_r) = Cog_F(Q_r) for r = 1, 2, 3, S empty and every field F (Propositions 5.8, 5.3, 5.9). Hence the claim of R4 holds for M_3^c for d <= 2 and every field (criterion of [G], Section 1.2, [T], Corollary 6.12, and Section 3.3). Proposition 5.4 is a special case of Proposition 5.9.

**Consequence.** M_5 and M_3^c satisfy the claim of R4 for d <= 2 (Theorems 5.7 and 5.10). For d = 3 the main step is also needed for orbits of triples; none of the results above covers this. OPEN. The proofs of this section use only the extension property and the shape of the forbidden triangles; they do not use the Ramsey property.

---

## 6. What was not tested, and what I did not check

- **Not tested.** Structures with relations of arity 3 (the program handles binary relations only); metrically homogeneous graphs other than M_3^c; ordered metric spaces with other distance sets (only U_6 briefly, Section 7.2); Henson-type constraints; structures with algebraicity or without (H2) (they are outside R4). For d = 3 only small tests (Section 7.3); for d >= 4 nothing.
- **Sizes.** For d = 2 the sets S have at most 8 points; "all" runs cover every structure with 4 points (2P, M_3^c) or 5 points (PL, L3), and samples of 20000 or 400 structures otherwise. Random structures are biased by the generators of the program (`uniform`, `sparse`, `dense`, `graph`); only those with a balanced space that is not zero are kept.
- **Generators.** One run uses the cogs of the twin types of Lemma 2.1: for `diag` one cog per twin type (the same type at all positions), for `all` one cog per choice of types, for `one` a single cog. Each cog generates Cog_F(Q) ([T], Lemma 6.5), so the choice changes only the speed of the search.
- **Dependence on the Ramsey property.** The status Evans uses EV, Theorem 2.8 and the cited Ramsey theorems; I did not read the proofs of these theorems. The status Certificate and the proofs of Section 5 use no Ramsey property.
- **Limits.** Undecided instances occur only for M_5 (all covered by Theorem 5.7). Runs stopped at 300 seconds are marked in the tables; for them only complete orbits are counted.
- **Not checked by others.** All proofs of Sections 2, 3 and 5 are new and nobody has checked them. I used [G], Section 1.2 (the criterion), [T], Lemma 6.5 and Corollary 6.12, [R], Lemmas 3.1 and 3.2, [E1], Lemmas 3.1 (a) and 3.3, and the note, Lemmas `lem:poset-extension` and `lem:least-supports-coordinates`, as they are stated; I did not check them again.

---

## 7. Computations

All commands run in `experiments/local-coefficients` with `RAYON_NUM_THREADS=2` (some with 1) and `timeout 300`, as `./target/release/examples/ramsey_r4 ...`. The program is `examples/ramsey_r4.rs`; build it with `cargo build --release --example ramsey_r4`. It uses only the public library of the crate; no file under `src/` was changed. The theory names are `metric5` (M_5), `metric6` (U_6), `metric3c` (M_3^c), `poset-order` (PL), `poset-graph` (PG), `two-posets` (2P), `graph-order` (GL), `three-orders` (L3). In the output, a structure on two points of a metric space shows the relation R(r-1) for the distance r. The orbit numbers of pairs are: M_5: 0: Q_3, 1: Q_2, 2: Q_4, 3: Q_1, 4: Q_5; M_3^c: 0: Q_2, 1: Q_1, 2: Q_3.

Some runs use smaller limits for method C, set by environment variables: `SHORT_LIMIT=5000 WINDOW_LIMIT=50000 OMEGA_WINDOWS=300` (the defaults of the crate are 20000, 600000, 4000), and the last argument LIMIT of `run` (default 300000). Smaller limits can only turn Evans into Undecided; they never produce a wrong Certificate, Evans or Counterexample. With `VERBOSE=1` the program prints one line per instance.

### 7.1 Ages, twin types and (H2)

`check THEORY HEREDITARY BASE M`: the numbers of structures with 0, ..., 4 points by the search of the program and by brute force; the twin types; closure under substructures up to HEREDITARY points; one-point amalgamation over bases with at most BASE points; the exact test of primitivity on tuples of the lengths 1, ..., M. `primitive THEORY M INDEX`: the exact test for one orbit.

```
check metric5 4 2 2
ordered metric space with distances 1..5
  structures with 0, ..., 4 points: [1, 1, 5, 95, 6321]
  the same by brute force:          [1, 1, 5, 95, 6321]
  twin types (2): [distance 2, distance 1]
  closed under substructures up to 4 points: true
  one-point amalgamation over bases with at most 2 points: amalgamation true, strong true (9.8 s)
  primitive on tuples of length 1: true (1 orbits, at most 11 orbitals, 0.0 s)
  (length 2: stopped at 300 s; also `primitive metric5 2 0` and `primitive metric5 2 1` stopped at 300 s)

check metric3c 5 3 2
ordered metric space with distances 1..3 and no triangles 233, 333
  structures with 0, ..., 4 points: [1, 1, 3, 20, 272]
  the same by brute force:          [1, 1, 3, 20, 272]
  twin types (1): [distance 1]
  closed under substructures up to 5 points: true
  one-point amalgamation over bases with at most 3 points: amalgamation true, strong true (14.8 s)
  primitive on tuples of length 1: true (1 orbits, at most 7 orbitals, 0.0 s)
  primitive on tuples of length 2: true (3 orbits, at most 355 orbitals, 3.8 s)

check poset-order 4 3 2
partial order with a linear extension and a second linear order
  structures with 0, ..., 4 points: [1, 1, 4, 42, 960]
  the same by brute force:          [1, 1, 4, 42, 960]
  twin types (4): all four structures on two points
  closed under substructures up to 4 points: true
  one-point amalgamation over bases with at most 3 points: amalgamation true, strong true (140.2 s)
  primitive on tuples of length 1: true (1 orbits, at most 9 orbitals, 0.0 s)
  primitive on tuples of length 2: true (4 orbits, at most 441 orbitals, 36.2 s)

check poset-graph 4 2 1, then primitive poset-graph 2 i for i = 0, 1, 2, 3
  structures with 0, ..., 4 points: [1, 1, 4, 56, 2560]; brute force the same
  twin types (4): all four structures on two points
  closed under substructures up to 4 points: true
  one-point amalgamation over bases with at most 2 points: amalgamation true, strong true (1.4 s)
  primitive on tuples of length 1: true (1 orbits, at most 9 orbitals, 0.0 s)
  orbits 0, 1, 2, 3 of 2-tuples: orbitals 1145, 1145, 821, 821 | only coordinate equivalences: true (103.6, 104.9, 44.4, 43.5 s)

check graph-order 4 2 1, then primitive graph-order 2 i for i = 0, 1, 2, 3
  structures with 0, ..., 4 points: [1, 1, 4, 48, 1536]; brute force the same
  twin types (4): all four structures on two points
  closed under substructures up to 4 points: true
  one-point amalgamation over bases with at most 2 points: amalgamation true, strong true (1.2 s)
  primitive on tuples of length 1: true (1 orbits, at most 9 orbitals, 0.0 s)
  orbits 0, 1, 2, 3 of 2-tuples: orbitals 597 each | only coordinate equivalences: true (16.1, 10.6, 14.3, 11.0 s)

check two-posets 4 2 1
  structures with 0, ..., 4 points: [1, 1, 8, 294, 38400]; brute force the same
  twin types (8): all eight structures on two points
  closed under substructures up to 4 points: true
  one-point amalgamation over bases with at most 2 points: amalgamation true, strong true (127.7 s)
  primitive on tuples of length 1: true (1 orbits, at most 17 orbitals, 0.0 s)
  (primitive two-posets 2 0 and 2 1: stopped at 300 s each)

check three-orders 4 2 2
  structures with 0, ..., 4 points: [1, 1, 4, 36, 576]; brute force the same
  twin types (4): all four structures on two points
  closed under substructures up to 4 points: true
  one-point amalgamation over bases with at most 2 points: amalgamation true, strong true (0.4 s)
  primitive on tuples of length 1: true (1 orbits, at most 9 orbitals, 0.0 s)
  primitive on tuples of length 2: true (4 orbits, at most 235 orbitals, 11.1 s)
```
(The twin types are printed by the program as structures; I wrote them in words.)

### 7.2 The main step for pairs (d = 2)

`run THEORY D FIELD N COUNT KIND SEED GEN [LIMIT] [ORBITS]`. Each row is one command; the numbers are the sums over the orbits of the output table ("instances", "balanced space not zero", "certificate", "Evans", "counterexample", "undecided"). "all" rows test every structure with N points (or a random sample of COUNT); the other rows keep, for each orbit, up to COUNT random structures with a balanced space that is not zero (fewer if 300 · COUNT attempts did not find them). The first column gives the exact arguments. For `all`, a COUNT at least the number of structures means all of them; these numbers are 42840 (PL, 5 points), 122880 (GL, 5 points), 365568 (PG, 5 points), 38400 (2P, 4 points), 14400 (L3, 5 points), 272 (M_3^c, 4 points), 6321 (M_5, 4 points). The raw outputs are in the scratchpad of this session (`agents/r4-out/`), not in the repository.

| arguments of `run` | instances | balanced space not zero | Certificate | Evans | Counterexample | Undecided | seconds |
|---|---|---|---|---|---|---|---|
| `poset-order 2 2 5 50000 all 1 diag` | 171360 | 11456 | 168411 | 2949 | 0 | 0 | 60 |
| `poset-order 2 3 5 50000 all 1 diag` | 171360 | 11456 | 168412 | 2948 | 0 | 0 | 63 |
| `metric5 2 2 4 400 all 1 all` | 2000 | 4 | 1996 | 4 | 0 | 0 | 8 |
| `metric5 2 2 6 30 graph 1 all` (orbits Q_3, Q_2, Q_4, Q_1 complete; stopped in Q_5) | 85 | 85 | 83 | 2 | 0 | 0 | 300 (stopped) |
| `metric3c 2 2 5 12 uniform 1 all` | 36 | 36 | 22 | 14 | 0 | 0 | 8 |
| `poset-order 2 2 6 150 sparse 1 diag` | 600 | 600 | 477 | 123 | 0 | 0 | 10 |
| `poset-order 2 3 6 150 uniform 2 diag` | 600 | 600 | 427 | 173 | 0 | 0 | 8 |
| `poset-order 2 5 7 60 sparse 3 diag` | 240 | 240 | 183 | 57 | 0 | 0 | 6 |
| `poset-order 2 q 7 40 dense 4 diag` | 160 | 160 | 101 | 59 | 0 | 0 | 6 |
| `graph-order 2 2 5 20000 all 1 diag` | 80000 | 3715 | 78623 | 1377 | 0 | 0 | 43 |
| `graph-order 2 3 6 150 sparse 2 diag` | 600 | 600 | 425 | 175 | 0 | 0 | 16 |
| `graph-order 2 5 7 60 uniform 3 diag` | 240 | 240 | 149 | 91 | 0 | 0 | 13 |
| `graph-order 2 q 6 60 dense 4 diag` | 240 | 240 | 140 | 100 | 0 | 0 | 11 |
| `poset-graph 2 2 5 20000 all 1 diag` | 80000 | 2273 | 78976 | 1024 | 0 | 0 | 67 |
| `poset-graph 2 3 6 150 sparse 2 diag` | 600 | 600 | 394 | 206 | 0 | 0 | 30 |
| `poset-graph 2 5 7 60 uniform 3 diag` | 240 | 240 | 119 | 121 | 0 | 0 | 39 |
| `poset-graph 2 q 6 60 dense 4 diag` | 240 | 240 | 143 | 97 | 0 | 0 | 12 |
| `two-posets 2 2 4 40000 all 1 diag` | 307200 | 512 | 306810 | 390 | 0 | 0 | 49 |
| `two-posets 2 2 5 100 sparse 1 diag` | 228 | 228 | 151 | 77 | 0 | 0 | 32 |
| `two-posets 2 3 6 100 uniform 2 diag` | 800 | 800 | 178 | 622 | 0 | 0 | 237 |
| `two-posets 2 5 6 60 sparse 3 diag` | 147 | 147 | 99 | 48 | 0 | 0 | 45 |
| `two-posets 2 q 7 40 dense 4 diag` | 265 | 265 | 86 | 179 | 0 | 0 | 190 |
| `metric5 2 2 6 60 graph 11 all 300000 1,3` | 120 | 120 | 115 | 5 | 0 | 0 | 1 |
| `metric5 2 5 7 30 graph 13 all 300000 1,3` | 60 | 60 | 53 | 7 | 0 | 0 | 5 |
| `poset-order 2 2 8 40 sparse 21 diag` | 160 | 160 | 125 | 35 | 0 | 0 | 4 |
| `graph-order 2 3 8 40 sparse 22 diag` | 160 | 160 | 103 | 57 | 0 | 0 | 27 |
| `poset-graph 2 5 8 40 sparse 23 diag` | 160 | 160 | 108 | 52 | 0 | 0 | 38 |
| `metric3c 2 2 4 1000 all 1 all` | 816 | 14 | 806 | 10 | 0 | 0 | 4 |
| `metric3c 2 2 6 100 uniform 31 all` | 300 | 300 | 203 | 97 | 0 | 0 | 90 |
| `metric3c 2 3 6 100 sparse 32 all` | 250 | 250 | 82 | 168 | 0 | 0 | 207 |
| `metric3c 2 5 7 50 uniform 33 all` | 150 | 150 | 93 | 57 | 0 | 0 | 88 |
| `metric3c 2 q 6 40 dense 34 all` | 120 | 120 | 77 | 43 | 0 | 0 | 45 |
| `metric3c 2 3 8 30 uniform 35 all` | 90 | 90 | 51 | 39 | 0 | 0 | 72 |
| `three-orders 2 2 5 20000 all 1 diag` | 57600 | 5696 | 56472 | 1128 | 0 | 0 | 22 |
| `three-orders 2 3 6 100 uniform 41 diag` | 400 | 400 | 319 | 81 | 0 | 0 | 3 |
| `three-orders 2 5 7 60 sparse 42 diag` | 240 | 240 | 186 | 54 | 0 | 0 | 5 |
| `three-orders 2 q 6 40 dense 43 diag` | 160 | 160 | 143 | 17 | 0 | 0 | 2 |
| `metric5 2 3 6 8 uniform 12 all 50000 1` (smaller limits, VERBOSE=1) | 8 | 8 | 1 | 4 | 0 | 3 | 189 |
| `metric5 2 q 6 8 sparse 14 all 50000 1` (smaller limits, VERBOSE=1) | 1 | 1 | 0 | 1 | 0 | 0 | 1 |
| `metric5 2 2 7 8 uniform 15 all 50000 1` (smaller limits, VERBOSE=1) | 8 | 8 | 2 | 3 | 0 | 3 | 240 |
| `metric5 2 5 6 8 dense 16 all 50000 1` (smaller limits, VERBOSE=1) | 1 | 1 | 0 | 1 | 0 | 0 | 1 |
| `metric6 2 2 6 10 graph 18 all 50000 0,1,2,3,4,5` (U_6; smaller limits, VERBOSE=1; orbits Q_3, Q_2, Q_4, Q_1, Q_5 complete, stopped in Q_6) | 30 | 30 | 28 | 2 | 0 | 0 | 300 (stopped) |

The runs `metric5 2 3 6 60 uniform 12 all 300000 1,3` and `metric5 2 q 6 30 sparse 14 all 300000 1,3` stopped at 300 seconds before the first orbit was complete, so they give no numbers. Single instances of M_5 can take long: with `VERBOSE=1`, `run metric5 2 3 6 10 uniform 12 all 300000 1,3` printed four instances (one Certificate, three Evans), one of them with 122785 joint types and 234.6 s.

**M_5, the orbit Q_5 (orbit 4).** `run metric5 2 2 6 30 graph 1 all` completed the orbits Q_3, Q_2, Q_4, Q_1 (85 instances: 83 Certificate, 2 Evans; Q_4 had no informative structure) and stopped in Q_5. With `VERBOSE=1 SHORT_LIMIT=5000 WINDOW_LIMIT=50000 OMEGA_WINDOWS=300` and LIMIT 50000, `run metric5 2 2 6 3 graph 1 all 50000 4` gave: instance 0 Certificate; instance 1 local 5, certified 1, omega 4, 58162 joint types, Undecided; instance 2 local 2, certified 0, omega 1, 57400 joint types, Undecided. With 100 windows of near-twins in addition (`TWIN_WINDOWS=100 TWIN_EXTRA=6`, `run metric5 2 2 6 10 graph 1 all 30000 4`), 8 instances were printed before the time limit: 1 Certificate (from a near-twin window), 1 Evans, 6 Undecided. I checked instances 1 and 2 by hand before Proposition 5.2 was found: in both, the balanced space is spanned by products (x - x') ⊗ (y - y') with the four cross distances 5, which are combinations of cogs by Lemma 5.1. In any case Proposition 5.2 covers Q_5.

### 7.3 Tests with d = 3

Same format as in Section 7.2. All d = 3 runs use one cog per orbit (`one`) or all cogs (`all`). The first row uses the default limits with LIMIT 100000; all other rows use the smaller limits `SHORT_LIMIT=5000 WINDOW_LIMIT=50000 OMEGA_WINDOWS=300` with LIMIT 50000. For stopped runs only the complete orbits are counted. A random structure with 6 or 7 points has a balanced space that is not zero for an orbit of triples only rarely, so many orbits get no instance.

| arguments of `run` | instances | balanced space not zero | Certificate | Evans | Counterexample | Undecided | seconds |
|---|---|---|---|---|---|---|---|
| `poset-order 3 2 6 5 sparse 31 one 100000 0,1,2,3,4,5,6,7,8,9` (RAYON_NUM_THREADS=1; orbit 0 complete) | 5 | 5 | 2 | 3 | 0 | 0 | 300 (stopped) |
| `three-orders 3 2 6 4 sparse 51 one 50000 0,7` (RAYON_NUM_THREADS=1) | 4 | 4 | 1 | 3 | 0 | 0 | 2 |
| `three-orders 3 2 6 10 uniform 52 one 50000` | 20 | 20 | 1 | 19 | 0 | 0 | 48 |
| `three-orders 3 3 7 6 sparse 53 one 50000` | 41 | 41 | 4 | 37 | 0 | 0 | 269 |
| `poset-order 3 2 6 6 uniform 54 one 50000` | 1 | 1 | 0 | 1 | 0 | 0 | 25 |
| `graph-order 3 2 6 6 uniform 55 one 50000` | 0 | 0 | 0 | 0 | 0 | 0 | 26 |
| `metric3c 3 2 6 6 uniform 56 all 50000` | 0 | 0 | 0 | 0 | 0 | 0 | 13 |
| `poset-order 3 2 7 6 sparse 61 one 50000` | 12 | 12 | 4 | 7 | 0 | 1 | 300 (stopped) |
| `poset-order 3 3 7 6 dense 62 one 50000` | 6 | 6 | 0 | 6 | 0 | 0 | 300 (stopped) |
| `graph-order 3 2 7 6 sparse 63 one 50000` (stopped in the first orbit) | 0 | 0 | 0 | 0 | 0 | 0 | 300 (stopped) |
| `graph-order 3 3 7 6 dense 64 one 50000` | 0 | 0 | 0 | 0 | 0 | 0 | 300 (stopped) |
| `poset-graph 3 2 7 4 sparse 65 one 50000` | 4 | 4 | 4 | 0 | 0 | 0 | 32 |
| `two-posets 3 2 7 3 sparse 66 one 50000` (stopped in the first orbit) | 0 | 0 | 0 | 0 | 0 | 0 | 300 (stopped) |
| `metric3c 3 2 7 6 sparse 67 all 50000` (stopped in the first orbit) | 0 | 0 | 0 | 0 | 0 | 0 | 300 (stopped) |
| `metric3c 3 3 7 6 dense 68 all 50000` | 21 | 21 | 19 | 2 | 0 | 0 | 24 |
| `three-orders 3 5 7 6 dense 69 one 50000` | 39 | 39 | 12 | 27 | 0 | 0 | 155 |

**The undecided instance of PL (d = 3).** In `poset-order 3 2 7 6 sparse 61 one 50000` one instance was undecided (local 1, certified 0, omega 0 after 76991 joint types). Its orbit Q is "no P, and L agrees with <" (orbit 0), and S has 7 points 0 < ... < 6 with P = {(0, 1), (3, 4), (2, 6)} and the second order 1 <_L 0 <_L 3 <_L 2 <_L 4 <_L 6 <_L 5 (read from the printed relation R1). By hand (PROVED): the triples of Q in S are the 13 triples (0, 2, 4), (0, 2, 5), (0, 3, 5), (0, 3, 6), (0, 4, 5), (0, 4, 6), the same six with 1 in place of 0, and (2, 4, 5). For a balanced vector, the projection that deletes the second position shows that the coefficients of (0, 2, 4), (1, 2, 4) and (2, 4, 5) vanish (the pairs (0, 4), (1, 4), (2, 5) occur in one triple each); then the projection that deletes the third position shows the same for (0, 2, 5) and (1, 2, 5). The remaining eight triples form the box {0, 1} × {3, 4} × {5, 6}, so the balanced space is spanned by v = (0 - 1) ⊗ (3 - 4) ⊗ (5 - 6). This v is plus or minus the cog of the pair a = (0, 3, 5), b = (1, 4, 6): b_i is the neighbour of a_i in < among the six points, and b_i has the relations of a_i (P and L) to the four points of the other positions (P holds only inside {0, 1} and {3, 4} among these points, and in L the points 0, 1 lie below 3, 4, which lie below 5, 6). All types of pairs are twin types, so this pair lies in a duo orbit (Lemma 2.1). So the instance is exact. The program did not find this because the run used one cog with other twin types; its windows were too small to produce the cog of another duo orbit.

### 7.4 Structured instances

`cycle3 K FIELD`: the alternating cycle S_k of Proposition 5.4 with 2K points in M_3^c, orbit Q_3, all cogs.
```
cycle3 3 2: local 1 | certified 1 | omega None | joint types 0 | status Certificate | 0.0 s
cycle3 4 2: local 1 | certified 0 | omega Some(1) | joint types 21375 | status Evans | 18.5 s
cycle3 5 2, cycle3 6 2: stopped at 300 s (RAYON_NUM_THREADS=1)
```
