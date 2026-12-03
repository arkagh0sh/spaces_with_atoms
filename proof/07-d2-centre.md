# 07. The main step for pairs by a common centre point

This report belongs to the work on `experiment.tex`. It treats the case d = 2 of Conjecture 2.27 of the note (label `conj:ramsey`; called R4 in `proof/02-gaps.md`).
[05] is `proof/05-refutation-ramsey.md`. [E1] is `proof/03-example-G1.md`. [T] is `proof/01-technique.md`. [G] is `proof/02-gaps.md`. [R] is `proof/04-refutation-nonfree.md`. "The note" is `experiment.tex`. [ABH] is A. Aranda, D. Bradley-Williams, J. Hubička, M. Karamanlis, M. Kompatscher, M. Konečný, M. Pawliuk, *Ramsey expansions of metrically homogeneous graphs*, arXiv:1707.02612v7. [NVT] is L. Nguyen Van Thé, *Structural Ramsey theory of metric spaces and topological dynamics of isometry groups*, Mem. Amer. Math. Soc. 206 (2010), no. 968, arXiv:0804.1593.

**Status marks.** PROVED: this report gives a complete argument. CITED: the statement is at the place given. COMPUTED: the command and the relevant output are in Section 7. OPEN: not known to me.

**Status of this file.** Finished. Nobody has checked it.

---

## 0. Result

### 0.1 Verdict of the check of Section 5 of [05]

I checked Section 5 of [05] line by line, and the facts of Sections 2, 3.1 and 3.3 of [05] that it uses. **I found no error.** Every statement is correct as stated. Some sentences need a more precise wording (nits N1 to N6, Section 2.6). No nit changes a statement. A Rust program confirms every finite claim on triangles, and it simulates the proofs of Theorems 5.7 and 5.10 (with Propositions 5.2, 5.3, 5.5, 5.8, 5.9) on random balanced vectors (Sections 7.1, 7.2; COMPUTED).

| statement of [05] | verdict | where |
|---|---|---|
| Lemma 2.1 (twin types give duo orbits) | correct | 2.1 |
| Lemma 2.2 ((H2) from primitivity) | correct | 2.1 |
| Lemma 2.3 (chains of twin pairs give primitivity) | correct; nit N5 | 2.1 |
| Section 3.1: age, (H1), twin types, (H2) of M_5 | correct | 2.2 |
| Section 3.3: age, (H1), (H2) of M_3^c | correct; nits N3, N4 | 2.2 |
| "New points" (Section 5, first paragraph) | correct | 2.3 |
| Lemma 5.1 (products) | correct | 2.3 |
| Proposition 5.2 (Q_r with 2r >= δ) | correct | 2.3 |
| Proposition 5.3 (Q_2 of M_3^c) | correct | 2.3 |
| Proposition 5.4 (alternating cycles) | correct | 2.3 |
| Proposition 5.5 (Q_1 of M_5, close right atoms) | correct | 2.3 |
| Lemma 5.6 (truncated copies) | correct | 2.3 |
| Theorem 5.7 (M_5) | correct; nit N2 | 2.4 |
| Proposition 5.8 (Q_1 of M_3^c) | correct | 2.4 |
| Proposition 5.9 (Q_3 of M_3^c) | correct | 2.4 |
| Theorem 5.10 (M_3^c) | correct | 2.4 |
| "S empty is enough" for Theorem 3.25 with d_0 = 2 | correct | 2.5 |

So M_5 and M_3^c satisfy the conclusion of R4 for d <= 2 and every field. These proofs do not use the Ramsey property.

### 0.2 The general result

The proofs of [05] have one common core. I extract it for the following class of structures (Setting 1.1): a homogeneous structure whose relations are a linear order < and a symmetric colouring of the pairs by finitely many colours, whose age is "all finite linearly ordered coloured sets whose triangles lie in a given set 𝒯", and which has no algebraicity (H1). The order is free: it is independent of the colours. For a colour t let N_t be the set of colours c such that the triangle (t, t, c) is allowed. Let T be the set of *twin colours*: the colours e such that (e, c, c) is allowed for every colour c. Let Q_r be the orbit of the increasing pairs of colour r.

- (P_r): for every colour c in N_r, two points of colour c are joined by a path of twin colours inside a finite structure of the age whose colours all lie in N_r.
- (CH_r): there are colours ρ_1, t_1, ..., ρ_k, t_k (k >= 0) such that every colour is in N_(ρ_1), N_(t_(i-1)) ⊆ N_(ρ_i) for 2 <= i <= k, the triangle (r, t_i, ρ_i) is allowed for every i, and N_(t_k) ⊆ N_r. (For k = 0 the condition says: every colour is in N_r.)

**Theorem 4.2 (the centre theorem). PROVED.** In Setting 1.1, if (P_r) and (CH_r) hold, then BLin_F(Q_r) = Cog_F(Q_r) for every field F.

**Corollary 4.3. PROVED.** In Setting 1.1, if (P_r) and (CH_r) hold for every colour r, and every colour is joined by a path of twin colours (condition (P_*)), then every equivariant subspace W of Lin_F binom(A, d) satisfies W = W^, for d <= 2 and every field F.

The proof uses three moves. (a) A product (x - x') ⊗ (y - y') whose four cross pairs have the colour r is a sum of cogs (Lemma 3.1, from (P_r)). (b) So an atom can be replaced by any new point that has the colour r to its partners (Lemma 3.2). (c) A new point w with one colour ρ to all atoms of one side is a *centre*: the atoms of the other side can be replaced by points with the colour t to w; afterwards these atoms have pairwise colours in N_t (Lemma 4.1). The chain (CH_r) brings the atoms of one side so close that a common partner exists, and then the vector is a sum of products (Lemma 3.3). The Ramsey property is not used.

A second, simpler condition covers structures with more general binary relations:

**Theorem 6.1. PROVED.** Let A be a homogeneous structure with binary relations only, one of them a linear order, whose age is determined by the structures with at most three points, with (H1). If every type of pairs of the age is a twin type in the sense of [05], Section 2, then BLin_F(Q) = Cog_F(Q) for every orbit Q of increasing pairs and every field F.

### 0.3 Applications

| structure | main step for pairs | claim of R4 for d <= 2 |
|---|---|---|
| U_δ: all ordered metric spaces with distances 1..δ, **every δ >= 1** | PROVED (Theorem 5.1) | PROVED (Ramsey: CITED, [NVT]) |
| M_3^c | PROVED again, in a few lines (Example 5.2) | PROVED |
| Cherlin's primitive classes A^δ_(K_1,K_2,C_0,C_1) with free orders (no Henson constraints), δ <= 14: 1992 distinct classes | conditions COMPUTED for every class; with (H1) (CITED, [ABH]) the main step follows by Theorem 4.2 | follows by Corollary 4.3 |
| bipartite classes A^δ_(∞,0,C_0,2δ+1) with a unary predicate and convex orders, δ <= 14: 48 classes | conditions COMPUTED; main step by Theorem 5.5 if (H1) holds (not checked) | follows under (H1) |
| PL, PG, 2P, GL, L3 of [05] | PROVED (Corollary 6.2) | PROVED |

1. **U_δ for δ >= 5.** The answer to the question of the task is yes: the main step for pairs holds in U_δ for every δ (Theorem 5.1). The chain (CH_r) of the proof has about (δ - 4r)/(2r) + 2 rounds when 4r < δ, and at most one round otherwise; for r = 1 it has about δ/2 rounds. The truncated copies of [05] are not needed; centres alone suffice.
2. **Metrically homogeneous graphs.** For the primitive classes of Cherlin's catalogue ([ABH], Definition 4.1), which are Ramsey with free orders ([ABH], Theorem 4.19, CITED), the program verifies (P_r), (CH_r) and (P_*) for every r and every class with δ <= 14 (COMPUTED). For the bipartite classes (unary predicate and convex order, [ABH], Theorem 6.12), Theorem 4.2 extends (Theorem 5.5), and the program verifies the conditions for δ <= 14; here (H1) is an assumption that I did not check. For general δ both are OPEN. The classes with Henson constraints are not covered: OPEN. The antipodal classes have algebraicity, so they are outside R4.
3. **PL, PG, 2P, GL, L3.** [05] has only tests for these five structures. Theorem 6.1 proves the main step for pairs: every type of pairs is a twin type ([05], Section 3.2), so a common partner of all left atoms always exists, and every product is a cog.

**Simulations (COMPUTED).** The program runs the algorithm of Theorem 4.2 on 13 420 random balanced vectors in U_3, ..., U_12, M_3^c and the 116 Cherlin classes with δ <= 6. It checks every new point (all its triangles) and every step as an exact identity of products. There is no failure. A negative control (a wrong colour t) produces failures.

For the bipartite classes with δ <= 14 the program runs the algorithm (with parts and a convex order) on 24 050 random balanced vectors, with no failure.

**What remains open.** R4 itself; d >= 3 for all these structures; the Cherlin classes for δ >= 15 (only by hand); (H1) for the expanded bipartite classes; Henson constraints; structures with relations of arity 3. Section 8 lists what I did not check.

---

## 1. Setting and notation

**Setting 1.1.** C is a finite set of colours. 𝒯 is a set of triples of colours that is closed under permutations; its members are the *allowed triangles*. K_𝒯 is the class of all finite structures (X, c, <), where < is a linear order on X and c assigns a colour to every pair of distinct points of X (c(x, y) = c(y, x)), such that (c(x, y), c(y, z), c(x, z)) is in 𝒯 for all distinct x, y, z. A is a countable homogeneous structure with age K_𝒯 (relations: < and, for every colour r, the set of pairs of colour r). A has no algebraicity (H1). Every colour occurs.

In Setting 1.1, A is binary, and its age is determined by the structures with at most three points (D3). All points have the same type. By homogeneity, the orbit of an increasing pair (x, y) is determined by c(x, y). Q_r is the orbit of the increasing pairs of colour r. These are all the orbits of binom(A, 2) (S empty).

**Notation.** N_t = {c : (t, t, c) in 𝒯}. T = {e : (e, c, c) in 𝒯 for every colour c} (twin colours). If x and x' both have the colour t to a point w, then c(x, x') is in N_t.

**Conditions.** Let r be a colour.
- (P_r): for every colour c in N_r there are a structure Z of the age whose colours all lie in N_r, and points z_0, ..., z_k of Z (k >= 1) with c(z_0, z_k) = c and c(z_(i-1), z_i) in T for every i.
- (P_*): the same with "all colours" in place of N_r.
- (CH_r): there are colours ρ_1, t_1, ..., ρ_k, t_k (k >= 0) such that N_(ρ_1) contains all colours (if k >= 1), N_(t_(i-1)) ⊆ N_(ρ_i) for 2 <= i <= k, (r, t_i, ρ_i) is in 𝒯 for every i, and N_(t_k) ⊆ N_r. For k = 0 the condition says that N_r contains all colours.

**Vectors.** A vector u in Lin_F Q_r is a finite matrix u(x, y) on the pairs (x, y) of Q_r. It is balanced if all row sums Σ_y u(x, y) and all column sums Σ_x u(x, y) are 0 (the two maps of Inj(1, 2)). The *left atoms* of u are the first entries x, and the *right atoms* are the second entries y, of the pairs with u(x, y) ≠ 0. The *partners* of a left atom x are the right atoms y with u(x, y) ≠ 0; the partners of a right atom are defined in the same way. A point can be a left atom and a right atom.

**Products.** Let x, x', y, y' be points such that each of x, x' is below each of y, y', and the four pairs (x, y), (x, y'), (x', y), (x', y') lie in Q_r. Then
  (x - x') ⊗ (y - y') := (x, y) - (x, y') - (x', y) + (x', y').
If moreover x ≠ x' and y ≠ y', I call (x, x'; y, y') an *r-square*. The colours c(x, x') and c(y, y') of an r-square lie in N_r (the triangles (x, x', y) and (x, y, y')).

**Fact F1 (one-point extensions).** Let Y be a finite set of points, f a function from Y to the colours, and γ an initial segment of Y. Suppose that (f(y), f(y'), c(y, y')) is in 𝒯 for all distinct y, y' in Y. Then for every finite set Z there is a point p outside Z with c(p, y) = f(y) for all y in Y and {y in Y : y < p} = γ.
*Proof.* The structure Y with one new point is in K_𝒯, because its triangles are allowed and the order is free. By the extension property and (H1) (the note, Lemma `lem:extension` (2)), it is realised by a point outside Z. ∎

**Fact F2 (twin products are cogs).** Let (x, x'; y, y') be an r-square with c(x, x') and c(y, y') in T. Then (x - x') ⊗ (y - y') is plus or minus a cog of a duo orbit of Q_r.
*Proof.* Exchange x and x' (and y and y') if necessary, so that x < x' and y < y'; this changes the product by a sign. Since x and x' lie below y and y', the order is x < x' < y < y'. So x' is directly above x and y' is directly above y in the order of the four points. The point x' has the colours of x to y and y' (all are r), and y' has the colours of y to x and x'. In Setting 1.1 a colour e is a twin type in the sense of [05], Section 2, if and only if e is in T (the order is free, and the two structures of the definition have the triangle (c, c, e)). So [05], Lemma 2.1 (with X empty and m = 2) shows that ((x, y), (x', y')) lies in a duo orbit. Its cog is (x - x') ⊗ (y - y'). The proof of [05], Lemma 2.1 uses only the extension property, binary relations and (D3). ∎

---

## 2. The check of Section 5 of [05]

I give for each statement the verdict and the points that I verified. Section 7.1 lists the computations.

### 2.1 Lemmas 2.1, 2.2, 2.3 of [05]

**Lemma 2.1. Correct.** I verified the switch. The structure B_i is in the age: a substructure with at most three points that contains p is a copy of a substructure of D_i, or the twin type t_i, or a structure x < a_i < p or a_i < p < x as in the definition of a twin type (no point of D_i lies between a_i and p). The map σ_i preserves the relations to a later point b''_j: rel(b''_i, b''_j) = rel(b''_i, a_j) = rel(a_i, a_j) = rel(a_i, b''_j). It preserves the order: a later point b''_j is not between a_i and b''_i, since otherwise a_i would lie between a_j and b''_j, or b''_j would lie below a_j. The structure on X, a, b'' equals the structure on X, a, b, because both are determined by the three listed facts.

**Lemma 2.2. Correct.** Step 1: if a_K ⊆ b and b_K ⊆ a, then a and b have the same set of entries, so a = b. Otherwise g in G_X moves a_j, and ga E gb = b E a, where ga differs from a only at position j. Step 2: O(c') is one G_c'-orbit, since an automorphism that maps a tuple of O to a tuple of O with the same entries outside position j fixes c'. Step 3: E' is transitive because, by Step 2, all extensions of c' are E-equivalent. Then a E b if and only if a and b without position j are E'-equivalent. This gives E = J'-equality.

**Lemma 2.3. Correct.** V is a non-zero G_X-invariant subspace; it contains the cog of a twin pair by minimality; the chains give all differences; a difference across two classes is not in V. See nit N5 for the citation.

### 2.2 Sections 3.1 and 3.3 of [05]

**M_5. Correct.** (H1): the amalgamation by shortest paths through the common part, capped at the largest distance, works for every largest distance δ (the proof of [E1], Lemma 3.1 (a) uses only d <= δ). Twin colours: e is a twin colour if and only if (e, c, c) is metric for all c <= 5, that is, e <= 2 (COMPUTED). (H2): for x, y of one type over X with D = d(x, y) >= 3, the function f(x) = 2, f(y) = D - 2, f(s) = d(x, s) is a Katetov function, because D <= d(x, s) + d(s, y) = 2 d(x, s) gives D - 2 <= 2 d(x, s); the triangle (2, D - 2, D) is metric. The induction on D, Lemma 2.3 and Lemma 2.2 give (H2) for every length. The same argument works for every δ.

**M_3^c. Correct.** The age is the class A^3_(1,3,8,9) of [ABH], Definition 1.6, with all linear orders (COMPUTED: the two sets of allowed triangles coincide). Strong amalgamation: I verified (i), (ii), (iii). In (i), the case d(x, b') = 3, d(y, b') = 1 is symmetric. In (iii), the bad triangle (1, 1, 3) forces a triangle (3, 3, 2) or (3, 3, 3) in B_2 (nit N3). The program applies the rule to all amalgamation problems with |B_0| <= 3 and two new points on each side: 2 988 344 amalgams, none outside the age (COMPUTED). (H2): the three cases D = 1, 2, 3 are correct (nit N4).

### 2.3 "New points", Lemma 5.1, Propositions 5.2 to 5.5, Lemma 5.6

**New points. Correct.** This is Fact F1 for U_δ and M_3^c, with "strong amalgamation" in place of (H1); both are proved in [05].

**Lemma 5.1. Correct.** The line z_0, ..., z_k has the steps 2, ..., 2 and D - 2(k - 1), which is 1 or 2. All distances inside the line are at most D <= δ <= 2r. So every triangle (d(z, z'), r, r) is metric. The window contains x, x', y, y' with their structure, so it embeds over them. Each term is an r-square with steps <= 2, hence a cog (Fact F2). The identity is bilinearity.

**Proposition 5.2. Correct.** The point w exists, since (r, r, d) is metric for d <= δ <= 2r. The row sums give Σ u(x, y)(x, w) = 0; the column sums give the products (x - x_0) ⊗ (y - w). Each product is an r-square.

**Proposition 5.3. Correct.** Facts (a), (b), (c) are correct (perimeters at most 7; the line triangles (1, 1, 2), (1, 2, 3)). The window with cross distance 2 is in the age by (a).

**Proposition 5.4. Correct.** I verified the two identities: v_k - v' = Σ_i (x_i - x'_i) ⊗ (y_i - y_(i-1)) and v' = Σ_j (x'_j - x'_(j+1)) ⊗ (y_j - w) (the terms with w cancel cyclically). Every term has inner distances 1, cross distances 3 and the right order. The program builds the window for k = 3, ..., 20, checks all its triangles, both identities and the cog conditions (COMPUTED). It is a special case of Proposition 5.9.

**Proposition 5.5. Correct.** The centre w: the triangles (2, 2, d) need d <= 4, and (2, 3, d), (3, 3, d) are metric for 1 <= d <= 5. The point E_x: the triangles are (1, 1, d(p, p')) with d(p, p') <= 2, (1, 1, 2), (2, 1, 1), and (2, 1, d(x, w)) with d(x, w) in {2, 3}. The first step uses the row sums, the second step uses the row sums for w and the column sums. Every product has inner distances <= 2 and cross distance 1. If a point is a left and a right atom, the argument does not change. Only the first statement is used in Theorem 5.7.

**Lemma 5.6. Correct.** (a): |min(a, 4) - min(b, 4)| <= |a - b| <= c, and c <= min(a, 4) + min(b, 4) because c <= 5 <= 4 + 1 when a = 5; and (2, min(a, 4), a) is metric. (b): the same with 2 and 3; a triangle with two values at most 2 has at most one side 3, so it is not (2, 3, 3) or (3, 3, 3). The program checks both statements on all triples (COMPUTED).

### 2.4 Theorem 5.7, Propositions 5.8 and 5.9, Theorem 5.10

**Theorem 5.7. Correct.** (R1) is Fact F2. (R2): the four triangles of m are metric (COMPUTED for all cases); each of the two products has inner distances <= 2. Every product in the proof has one inner distance <= 2 and the other <= 4, so (R1) or (R2) applies.
*r = 1.* The left atoms do not change in the first phase, so the partners of a right atom at its turn are its original partners. A later copy G_q has the distance min(d(q, G_p), 4) <= 4 to an earlier copy G_p. Proposition 5.5 applies.
*r = 2.* I verified the Katetov function of E_x: every two points with the value 2 have distance <= 4 (two partners of x; x and a partner; w and a right atom; an earlier E with any point that existed before it, value 2 or 3; two E points, distance 2), and d(w, x) = 3. All products have one inner distance 2 and the other <= 4. See nit N2.

**Proposition 5.8. Correct.** (R2'): the point m exists (triangles (1, 1, 1), (1, 1, 2); COMPUTED), and the split may be needed twice (once on each side); the statement "every product with four cross distances 1 and distances <= 2 inside the two positions is a combination of cogs" is correct. After the two phases all atoms have pairwise distance <= 2, so w exists.

**Proposition 5.9. Correct.** (A): I verified each case of the triangles of G_p, in particular a partner y and a point y' with d(p, y') = 3, where y' lies in the clique N_3(p), so d(y, y') = 1 and the new triangle is (3, 2, 1). After (A), right atoms are new points, and a later G_q has distance min(·, 2) to an earlier G_p. (B): I verified each pair of the list. The key facts are: the value 1 at y implies d(x, y) = 1 (both lie in N_3(p)); if d(p', y) = 3 for a partner p' ≠ p, then d(p, y) >= 2 (the triangle (p, p', y) has the sides 1 and 3); an earlier new point x'' has the distance 1 or 2 to the left atoms that were not replaced before it, and 2 or 3 to the right atoms. (C): the triangles of w are (3, 3, 1), (1, 1, c) with c <= 2, and (3, 1, 2), (3, 1, 3). Every product has inner distances 1 and cross distances 3.

**Theorem 5.10. Correct.** It collects Propositions 5.8, 5.3 and 5.9.

### 2.5 S empty is enough

Theorem 3.25 of the note (`thm:criterion`) is stated for the orbits of binom(A, m) with S empty. For d_0 = 2 its condition (b) asks for BLin_F(Q) = Cog_F(Q) for every orbit Q of points (m = 1) and every orbit Q of increasing pairs (m = 2). In M_5 and M_3^c the orbits of increasing pairs are exactly the sets Q_r (all points have one type, and the type of a pair is its distance and its order). So Theorems 5.7 and 5.10 give (b) for m = 2. For m = 1, Corollary 3.27 (`cor:degree-one`) says that (b) is equivalent to least supports up to length 1, under (H1); this is part of (H2) of [05], Sections 3.1 and 3.3. Then (a) of Theorem 3.25 gives W = W^ for d <= 2. No orbit with S not empty is needed. (The slice replacement of the note needs orbits over {z}; Section 5 of [05] does not use it.) So the second sentences of Theorems 5.7 and 5.10 are correct.

### 2.6 Nits

- N1. [05], Lemma 2.1 puts b_i directly above a_i. Section 5 uses pairs where b_i may lie below a_i. Exchanging a_i and b_i changes the cog by a sign; Lemma 5.1 says this, the later proofs use it silently.
- N2. In Theorem 5.7, case r = 2, the second phase (the copies F_x) and the values 3 of w and of E_x at the other points are not needed: the Katetov function of E_x uses only that two partners of x have distance <= 4, and w needs only that the right atoms have pairwise distance <= 4. This is harmless.
- N3. [05], Section 3.3 (iii): "By (i) for the pair (x, y') and the point b" should read: by (i) for the pair (x, y'), which has the common point b' at distance 3, evaluated at the point b.
- N4. [05], Section 3.3, case D = 3: the list of triangles of z omits (2, 2, d(s, s')) for two points s, s' of X. These are allowed by fact (a) of Proposition 5.3.
- N5. [05], Lemma 2.3 cites [T], Lemma 6.5 for G_X with X not empty. The note proves minimality (`lem:minimality`) only for S empty; the proof is the same with Aut(A/X). For d = 2 only sets X with at most one point are needed.
- N6. [05], Proposition 5.4 leaves the claim "S_k is in the age" to the program. A short argument covers every k >= 3. A triangle inside one side has the sides 1 and 2 only, so it is metric and has no side 3. A triangle with two points x_i, x_j and one point y_l has the sides (d(x_i, x_j), a, b) with a, b in {2, 3}; it has two sides 3 only if {x_i, x_j} = {x_l, x_(l+1)}, and these points are adjacent, so the triangle is (1, 3, 3); otherwise it is (1 or 2, a, b) with at most one side 3, which is metric and allowed. Two points of the y side and one x point are symmetric (x_i has the distance 3 to y_i and y_(i-1), which are adjacent). The program checks the whole window for k <= 20 (COMPUTED). Proposition 5.9 covers v_k anyway.

---

## 3. Squares, replacements and cones

In this section A is as in Setting 1.1, r is a colour, and u is in BLin_F(Q_r).

**Lemma 3.1 (squares). PROVED.** Suppose (P_r). Then the product of every r-square is in Cog_F(Q_r).

*Proof. The proof embeds two twin paths with all cross colours r, and it expands the product along the paths.* Let (x, x'; y, y') be an r-square, a = c(x, x') and b = c(y, y'). Both lie in N_r. By (P_r) there are structures Z and W of the age, with all colours in N_r, with points z_0, ..., z_k of Z and w_0, ..., w_l of W such that c(z_0, z_k) = a, c(w_0, w_l) = b, and consecutive points have twin colours. Let V be the structure on the disjoint union of Z and W with the colours of Z and W, the colour r on every pair of a point of Z and a point of W, and an order in which Z lies below W, z_0 < z_k if and only if x < x', and w_0 < w_l if and only if y < y'. A triangle of V inside Z or inside W is allowed. A triangle with two points z, z' of Z and one point of W is (c(z, z'), r, r), which is allowed since c(z, z') is in N_r. The same holds for W. So V is in the age. The map z_0 ↦ x, z_k ↦ x', w_0 ↦ y, w_l ↦ y' is an isomorphism of substructures. By homogeneity (the note, Lemma `lem:extension` (1)), V embeds into A over these four points. Then
  (x - x') ⊗ (y - y') = Σ_(i=1..k) Σ_(j=1..l) (z_(i-1) - z_i) ⊗ (w_(j-1) - w_j).
Each term is an r-square with twin colours inside its two positions, so it is plus or minus a cog (Fact F2). ∎

**Lemma 3.2 (replacement). PROVED.** Let x be a left atom of u with partners P_x. Let x' be a point that is not a left atom of u, with x' < y and c(x', y) = r for every y in P_x. Let u' be the vector with u'(x', y) = u(x, y) for y in P_x, u'(x, y) = 0 for all y, and u' = u at the other pairs. Then u' is balanced. If (P_r) holds, then u - u' is in Cog_F(Q_r). The same holds for a right atom y and a point y' above the partners of y with the colour r to them.

*Proof. The proof writes u - u' as a sum of r-squares.* The row of x' in u' is the row of x in u, and the column sums do not change. So u' is balanced. Fix y_0 in P_x. Since Σ_y u(x, y) = 0,
  u - u' = Σ_(y in P_x) u(x, y) ((x, y) - (x', y)) = Σ_(y in P_x) u(x, y) (x - x') ⊗ (y - y_0).
Each term with y ≠ y_0 is a multiple of the product of the r-square (x, x'; y, y_0). Lemma 3.1 finishes the proof. ∎

**Lemma 3.3 (cone). PROVED.** Suppose that a point v satisfies x < v and c(x, v) = r for every left atom x of u. For each right atom y fix a partner x_y. Then
  u = Σ_y Σ_(x partner of y) u(x, y) (x - x_y) ⊗ (y - v).
So u is in Cog_F(Q_r) if (P_r) holds. The same holds for a point v below all right atoms with the colour r to all of them.

*Proof. The proof subtracts a vector that is 0 by the row sums, and uses the column sums.* The vector Σ_(x, y) u(x, y) (x, v) is 0, because its coefficient at (x, v) is the row sum of u at x. So u = Σ u(x, y) ((x, y) - (x, v)). For fixed y the column sum is 0, so Σ_x u(x, y)((x_y, y) - (x_y, v)) = 0. Subtracting this gives the formula. Each term is the product of an r-square, or 0 (if x = x_y or y = v). Lemma 3.1 finishes the proof. ∎

**Lemma 3.4 (degree one). PROVED.** In Setting 1.1, suppose that for every colour c two points of colour c are joined by a path of twin colours inside a structure of the age (condition (P_*)). Then BLin_F(Q) = Cog_F(Q) for the orbit Q of points (S empty).

*Proof. The proof expands a difference along a twin path.* BLin_F(Q) is spanned by the differences x - y. Embed the structure of (P_*) for c(x, y) over {x, y} (homogeneity; the order is free). Then x - y = Σ (z_(i-1) - z_i), and each (z_(i-1), z_i) is a twin pair over the empty set by [05], Lemma 2.1 with m = 1. So each term is plus or minus a cog. ∎

---

## 4. The centre theorem

**Lemma 4.1 (centre step). PROVED.** Suppose (P_r). Let ρ and t be colours such that (r, t, ρ) is allowed. Suppose that every two right atoms of u have a colour in N_ρ. Then there is u' in BLin_F(Q_r) with u - u' in Cog_F(Q_r), with the same right atoms as u, such that every two left atoms of u' have a colour in N_t. The same holds with left and right exchanged.

*Proof. The proof adds a centre w with the colour ρ to the right atoms, and replaces every left atom by a point with the colour t to w.* Let R be the set of right atoms. The function with the constant value ρ on R satisfies Fact F1, since (ρ, ρ, c(y, y')) is allowed for c(y, y') in N_ρ. Let w be a new point that realises it. Treat the left atoms x one after the other. Let P_x be the set of partners of x in the current vector; it is the set of partners in u, because each step changes only one row. Let f be r on P_x and t at w. Then f satisfies Fact F1: the triangle (r, r, c(y, y')) for y, y' in P_x is allowed, because x has the colour r to y and y'; the triangle (r, t, c(y, w)) = (r, t, ρ) is allowed. Let E_x be a new point that realises f, below all points of P_x. Replace x by E_x (Lemma 3.2). After all steps, the left atoms are the points E_x. Two of them have the colour t to w, so their colour lies in N_t. The right atoms did not change. The mirror statement has the same proof, with the new points above their partners. ∎

**Theorem 4.2 (centre theorem). PROVED.** In Setting 1.1, suppose (P_r) and (CH_r). Then BLin_F(Q_r) = Cog_F(Q_r) for every field F.

*Proof. The proof applies Lemma 4.1 k times, to the left atoms and to the right atoms in turn, and then Lemma 3.3.* Let u be in BLin_F(Q_r). If k = 0, every colour lies in N_r. The constant function r on the right atoms satisfies Fact F1, so a point v below all right atoms has the colour r to all of them, and Lemma 3.3 gives u in Cog_F(Q_r). Let k >= 1. Put u_0 = u. For i = 1, ..., k, apply Lemma 4.1 with ρ_i and t_i to u_(i-1): to the left atoms if i is odd, and to the right atoms if i is even. Its hypothesis holds: for i = 1, any two right atoms have a colour in N_(ρ_1), which contains all colours; for i >= 2, the atoms of the side that is not replaced were produced in step i - 1, so their colours lie in N_(t_(i-1)) ⊆ N_(ρ_i). After step k, the atoms of the side that step k replaced have pairwise colours in N_(t_k) ⊆ N_r. By Fact F1 (constant value r on these atoms; the cut above them if they are left atoms, below them if they are right atoms) there is a common partner v. Lemma 3.3 gives u_k in Cog_F(Q_r). Since u - u_k is in Cog_F(Q_r), so is u. ∎

**Corollary 4.3. PROVED.** In Setting 1.1, suppose (P_*) and, for every colour r, (P_r) and (CH_r). Then every equivariant subspace W of Lin_F binom(A, d) satisfies W = W^, for d in {0, 1, 2} and every field F.

*Proof.* The orbits of binom(A, 1) and binom(A, 2) are the orbit of points and the sets Q_r. Lemma 3.4 and Theorem 4.2 give condition (b) of the note, Theorem 3.25 (`thm:criterion`), for d_0 = 2. Theorem 3.25 needs (H1), which is part of Setting 1.1. ∎

**Remarks.**
1. The proof uses no Ramsey property. It uses (H1) only through Fact F1, to find new points outside the current finite set.
2. (CH_r) is a reachability question in a finite directed graph on the colours: t → t' if N_t ⊆ N_ρ and (r, t', ρ) is allowed for some ρ. The program decides it by breadth-first search (Section 7.3).
3. (P_r) holds, for example, if T contains a colour s and every colour c of N_r is a multiple of s on a line or on a cycle whose distances lie in N_r. The program first tries such lines and cycles, and then a general search.
4. **Theorem 4.2 contains [E1], Remark 3.11 for d <= 2 (PROVED).** Let N, ν and e be as in [E1], Remark 3.11. By (n1), every colour n of N is universal: N_n contains all colours. By (n3), e is a twin colour, and e lies in N_r for every r. Fix r. The set N_r is not empty (by (H1), a point x with c(x, y) = r has a second point y' with c(x, y') = r). Take c in N_r. By (n2), applied to the allowed triangle (c, r, r), the colour ρ = ν(c) is in N and in N_r. So (CH_r) holds with k = 1, ρ_1 = ρ and t_1 = r. (P_r) holds with paths of length 2: for c in N_r, the structure z_0, m, z_2 with c(z_0, z_2) = c and c(z_0, m) = c(m, z_2) = e is allowed by (n1), and its colours c, e lie in N_r. (P_*) holds in the same way. But Theorem 4.2 needs no neutral colours: U_δ with δ >= 5 has none ([E1], Section 3.7), and M_3^c has none ([05], Section 3.3).

---

## 5. Metric spaces and metrically homogeneous graphs

### 5.1 The ordered metric spaces U_δ

U_δ is the homogeneous structure whose age is the class of all finite metric spaces with distances in {1, ..., δ} with all linear orders. It is Setting 1.1 with C = {1, ..., δ} and 𝒯 the metric triples. It has (H1): the shortest-path amalgamation capped at δ is a strong amalgamation (Section 2.2), and [R], Lemma 3.2 (c) applies. M_5 = U_5.

**Theorem 5.1 (U_δ for every δ). PROVED.** For every δ >= 1, every colour r and every field F, BLin_F(Q_r) = Cog_F(Q_r) in U_δ. Hence U_δ satisfies W = W^ for d <= 2 and every field, and it satisfies the claim of R4 for d <= 2.

*Proof. The proof checks (P_*), (P_r) and (CH_r) and applies Corollary 4.3.* If δ = 1, there is one colour, it lies in T and in N_1, and k = 0 works. Let δ >= 2. Then T = {1, 2}, since (e, c, c) is metric for all c if and only if e <= 2. For every t, N_t = {1, ..., min(2t, δ)}.
*(P_r) and (P_*).* Let c be in N_r. The points z_i = 2i for i < k and z_k = c on the real line, with k = ⌈c/2⌉, form a metric space with distances at most c. Its steps are 1 or 2, and all its distances lie in N_r, since N_r = {1, ..., min(2r, δ)} contains every number at most c. The same line gives (P_*).
*(CH_r).* Put D_0 = δ. For i >= 1 put ρ_i = ⌈D_(i-1)/2⌉, t_i = max(r, ρ_i - r) and D_i = min(δ, 2 t_i). Stop at the first i with t_i = r, and put k = i. Then:
- N_(ρ_1) = {1, ..., δ}, since 2ρ_1 >= δ.
- N_(t_(i-1)) = {1, ..., D_(i-1)} ⊆ N_(ρ_i), since 2ρ_i >= D_(i-1).
- (r, t_i, ρ_i) is metric. If t_i = r, then ρ_i - r <= r, so ρ_i <= 2r. If t_i = ρ_i - r > r, then ρ_i = r + t_i, and the other two inequalities are clear.
- N_(t_k) = N_r.
- The process stops: if t_i > r, then D_i <= 2⌈D_(i-1)/2⌉ - 2r <= D_(i-1) + 1 - 2r <= D_(i-1) - 1.
Corollary 4.3 gives W = W^ for d <= 2. The hypotheses of R4 hold: the age is a Ramsey class by [NVT], Chapter 2, Theorem 13 (CITED in [05], Section 3.1; it covers every initial segment {1, ..., δ}); (H1) holds; and (H2) holds for every length by the argument of [05], Section 3.1, which works for every δ (Section 2.2). ∎

Example: for δ = 5 and r = 1 the chain is (ρ, t) = (3, 2), (2, 1). The first step makes the left atoms pairwise at distance <= 4 (with a centre at distance 3 from the right atoms); the second step makes the right atoms pairwise at distance <= 2 (with a centre at distance 2 from the left atoms); then a common partner below the right atoms exists. This replaces the truncated copies of [05].

### 5.2 M_3^c

**Example 5.2 (Theorem 5.10 of [05] again). PROVED.** In M_3^c, T = {1}, N_1 = {1, 2}, N_2 = {1, 2, 3}, N_3 = {1}. (P_1), (P_2) and (P_*) hold by the lines with steps 1 (triangles (1, 1, 2) and (1, 2, 3)); (P_3) holds since N_3 = T. (CH_2) holds with k = 0. (CH_1) holds with (ρ_1, t_1) = (2, 1): the triangle (1, 1, 2) is allowed. (CH_3) holds with (2, 1), (1, 3): the triangles (3, 1, 2) and (3, 3, 1) are allowed, N_1 ⊆ N_1, and N_3 ⊆ N_3. By Corollary 4.3, M_3^c satisfies W = W^ for d <= 2. (COMPUTED as well.)

### 5.3 Cherlin's primitive classes

[ABH], Definition 1.6 defines the class A^δ_(K_1,K_2,C_0,C_1) of all finite metric spaces with distances at most δ whose triangles satisfy three conditions on the perimeter (CITED). [ABH], Definition 4.1 calls the admissible parameters *primitive* if they satisfy case (II) or (III) of Cherlin's Admissibility Theorem ([ABH], Theorem 3.2) and C_0, C_1 >= 2δ + 2. [ABH], Section 4, first paragraph, states that for these parameters the class has strong amalgamation, and the proof of [ABH], Corollary 4.17 uses this (CITED; I did not check it). [ABH], Theorem 4.19 states that the class of free orderings is Ramsey (CITED). So the free orderings of a primitive class form Setting 1.1 with (H1), and they satisfy the Ramsey hypothesis of R4.

**Corollary 5.3. COMPUTED (conditions), then PROVED (consequence).** For every primitive admissible parameter set with 3 <= δ <= 14 (1992 distinct classes), the conditions (P_*), (P_r) and (CH_r) hold for every r. Hence, with (H1) from [ABH], the free orderings of these classes satisfy BLin_F(Q) = Cog_F(Q) for all orbits of points and of increasing pairs, and W = W^ for d <= 2 and every field.

The enumeration follows [ABH], Definition 3.1 and Theorem 3.2 literally; for δ = 3 it gives exactly the ten primitive rows of [ABH], Table 1 (COMPUTED). In all these classes T ⊆ {1, 2} (by hand: (e, c, c) is metric for all c only if e <= 2). In some classes with large K_1 the path of (P_r) is not a line: for A^9_(9,9,28,29) and the colour 1 the program uses the points 0, 2, 4, ..., 18 on a cycle of length 19 with the cycle metric (Section 7.3). For δ >= 15 the conditions are OPEN.

### 5.4 Bipartite classes

For the bipartite classes the Ramsey expansion has a unary predicate for one part and a convex order ([ABH], Theorem 6.12, CITED). Theorem 4.2 extends to this case.

**Setting 5.4.** C and 𝒯 are as in Setting 1.1. C_ev ⊆ C is a set of colours (the *even* colours) such that every allowed triangle has zero or two colours outside C_ev. K' is the class of all finite structures (X, c, P, <) such that the triangles lie in 𝒯; for distinct x, y, c(x, y) is in C_ev if and only if x and y are both in P or both outside P; and every point of P lies below every point outside P. A' is a countable homogeneous structure with age K', and it has (H1).

In Setting 5.4 the relations are P (arity 1), the colours and < (arity 2), and the age is determined by the structures with at most three points. P and its complement are the orbits of points. The orbit of an increasing pair (x, y) is determined by the parts of x and y and by c(x, y). For every colour r, N_r ⊆ C_ev, since (r, r, c) has zero or two colours outside C_ev. Let T be the set of colours e in C_ev with (e, c, c) in 𝒯 for every colour c. Let (CH^ev_r) be (CH_r) with "N_(ρ_1) contains C_ev" in place of "N_(ρ_1) contains all colours" (and "C_ev ⊆ N_r" for k = 0). Let (P^ev_*) be (P_*) with C_ev in place of all colours.

**Theorem 5.5. PROVED.** In Setting 5.4, let Q be the orbit of the increasing pairs of colour r with given parts. If (P_r) and (CH^ev_r) hold, then BLin_F(Q) = Cog_F(Q). If moreover (P^ev_*) holds and (P_r), (CH^ev_r) hold for every r, then W = W^ for d <= 2 and every field.

*Proof. The proof of Theorem 4.2 works with four changes, which concern the parts and the convex order.*
1. Fact F1. The new point must also get a part and a cut that respects the convex order. If Y is not empty, the part of the new point is forced by the colours f(y); this is consistent, because every triangle (f(y), f(y'), c(y, y')) has zero or two colours outside C_ev. In every use below, the cut respects the convex order: a replacing point E_x (or G_y) is put at the bottom (or the top) of its part relative to Y, so it lies below (or above) its partners, which lie in the same part or in the part above (or below); the common partner v is put at the top (or the bottom) of its part relative to Y; the centre w needs no cut.
2. Fact F2. In the proof of [05], Lemma 2.1, the new point p lies in the part of a_i and directly above a_i. So the structure B_i respects P and the convex order, and the 3-point condition is the triangle (c, c, e) with e in T. The rest of the proof does not change.
3. Lemma 3.1. Z lies in the part of the left atoms and W in the part of the right atoms (all colours of Z and W lie in N_r ⊆ C_ev), and Z lies below W. This respects the convex order, since the part of the left atoms is not above the part of the right atoms.
4. Theorem 4.2. The atoms of one side of a vector of Q lie in one part, so their pairwise colours lie in C_ev ⊆ N_(ρ_1). Lemma 3.4: two points of one orbit of points lie in one part, so their colour lies in C_ev, and (P^ev_*) gives the twin path.
The other steps do not use the order or the parts. ∎

**Corollary 5.6. COMPUTED (conditions), then PROVED (consequence), under (H1).** Let 3 <= δ <= 14, and let C_0 > 2δ + 3 be even. For the bipartite class A^δ_(∞,0,C_0,2δ+1) of [ABH], Section 6, with C_ev = the set of even distances, the conditions (P^ev_*), (P_r) and (CH^ev_r) hold for every r (48 distinct classes; COMPUTED). So, if A' has (H1), then BLin_F(Q) = Cog_F(Q) for every orbit of points and of increasing pairs, and W = W^ for d <= 2.

I did not find an explicit statement of strong amalgamation for the expanded bipartite classes in [ABH]; [ABH], Theorem 6.9 gives a completion of connected partial structures that have a completion. So (H1) is an assumption here (it is a hypothesis of R4 anyway). In these classes T = {2}, and no colour is universal, which is why the start set is C_ev (by hand: (ρ, ρ, c) has an even perimeter only if c is even, so N_ρ contains no odd colour; so (CH_r) with the start set "all colours" fails for every r, as the program also finds).

**Remark 5.7 (classes of the catalogue that this report does not cover).**
- Henson constraints ([ABH], Theorems 5.3 and 6.12 with S not empty): the age is not determined by triangles, so Fact F1 needs an extra check, and the twin colour 1 can fail (as for U_n in [E1], Lemma 4.1 (c)). [E1], Theorem 4.3 treats U_n (δ = 4, no n-clique) for every d. The other cases are OPEN.
- Antipodal classes: every point has an antipode at distance δ, so A has algebraicity, and R4 does not apply.
- Diameter 2 (homogeneous graphs): the random graph with a free order is U_2; the Henson graphs are free amalgamation classes (YBK).
- Infinite diameter: infinitely many distances, so the language is not finite.

---

## 6. Structures in which every type of pairs is a twin type

**Theorem 6.1. PROVED.** Let A be a countable homogeneous structure whose relations are binary (no unary relations), one of them a linear order <. Suppose that the age is determined by the structures with at most three points (D3), that A has (H1), and that every structure on two points u < v of the age is a twin type in the sense of [05], Section 2. Then BLin_F(Q) = Cog_F(Q) for every orbit Q of increasing pairs and every field F.

*Proof. The proof finds a common partner of all left atoms above them, and shows that every product of the cone is a cog.* Let τ be the type of the pairs of Q, and let u be in BLin_F(Q) with set L of left atoms. Let Y be the structure on L and a new point * above L, with type τ on (x, *) for every x in L. Its substructures with at most three points that contain * are: {x, *}, of type τ; and {x, x', *} with x < x' < *, with type τ on (x, *) and (x', *) and the type σ of (x, x') on (x, x'). The second one is in the age because σ is a twin type (take c = τ in the definition). By (D3), Y is in the age, and by the extension property some point v realises it over L. The identity of Lemma 3.3 holds with this v (its proof uses only the row and column sums). Consider a term (x - x_y) ⊗ (y - v) with x ≠ x_y and y ≠ v. Put a_1 = min(x, x_y), b_1 = max(x, x_y), a_2 = min(y, v), b_2 = max(y, v). The four cross pairs have the type τ. So b_1 is directly above a_1 and has the relations of a_1 to a_2, b_2; b_2 is directly above a_2 and has the relations of a_2 to a_1, b_1; and the types of (a_1, b_1) and (a_2, b_2) are twin types. By [05], Lemma 2.1 (X empty), ((a_1, a_2), (b_1, b_2)) lies in a duo orbit, and its cog is plus or minus the term. ∎

**Corollary 6.2 (PL, PG, 2P, GL, L3). PROVED.** The five structures PL, PG, 2P, GL, L3 of [05] satisfy BLin_F(Q) = Cog_F(Q) for every orbit Q of points and of increasing pairs. So they satisfy W = W^ for d <= 2, and the claim of R4 for d <= 2, for every field.

*Proof.* [05], Section 3.2 and 3.4 proves that their relations are binary, that their ages are given by axioms on at most three points, that they have strong amalgamation, hence (H1), and that every type of pairs is a twin type (also COMPUTED there). Theorem 6.1 gives the orbits of pairs. For the orbit of points, any two distinct points form a twin pair ([05], Lemma 2.1 with m = 1), so BLin_F(Q) = Cog_F(Q). Theorem 3.25 of the note with d_0 = 2 finishes the proof. The Ramsey property is CITED in [05], Section 3.2. ∎

Theorem 6.1 also covers T1 (two linear orders) and T2 (the generic partial order with a linear extension) of [G] for d = 2; both are proved there for every d. (T1[c] with c >= 2 has unary relations, which Theorem 6.1 excludes as stated.) It agrees with the tests of [05] (no counterexample for d = 2 in these five structures).

---

## 7. Computations

All commands run in `experiments/local-coefficients`. The program is `examples/centre_d2.rs` (standard library only, independent of the code of `ramsey_r4.rs`); build it with `cargo build --release --example centre_d2` and run `./target/release/examples/centre_d2 COMMAND`. Environment variables: `NMIN`, `NSPAN` (random instances have NMIN + (0..NSPAN) points; defaults 8 and 8), `MUTATE` (negative controls), `PATH_BUDGET` (node budget of the path search; default 400 000).

### 7.1 `check05`: the finite claims of Section 5 of [05]

```
Lemma 5.6 (a) (all triples of M_5): true
Lemma 5.6 (b) (all triples of M_3^c): true
M_3^c equals A^3_(1,3,8,9) of [ABH], Definition 1.6: true
U_4 equals A^4_(1,4,14,13): true; U_5 equals A^5_(1,5,16,17): true
twin colours of M_5: [1, 2]; of M_3^c: [1]
(R2) of Theorem 5.7: the point m exists in all cases: true
(R2') of Proposition 5.8: the point m exists in all cases: true
Proposition 5.4, k = 3: window in the age, identity holds, all terms are cogs
... (the same line for every k = 4, ..., 20)
amalgamation rule of proof/05, Section 3.3 (|B_0| <= 3, two new points on each side): 2988344 amalgams, 0 not in the age
(H2) construction for M_5 (Section 3.1): true
(H2) construction for M_3^c (Section 3.3): true
```
(0.6 seconds.)

### 7.2 `sim05`: the proofs of [05] on random balanced vectors

For each case the program draws a random structure of the age (random one-point extensions, the colour r preferred) and a random balanced vector of Q_r (a sum of up to three closed alternating walks with coefficients in {±1, ±2, 3}). It then runs the construction of the proof with the colours that the proof prescribes. The colours that the proof leaves free (a point realised over a subset Y) are found by a backtracking search over the alive points; the search fails if no completion exists. For every new point the program checks all triangles. For every step it checks: each product is an r-square, the cog conditions of the proof ((R1), (R2) with the point m, (R1'), (R2'), inner distance 1 for Q_3 of M_3^c, the window conditions of Lemma 5.1), and the identity "old vector - new vector = sum of the products" with integer coefficients. At the end the vector must be a sum of products.

```
NMIN=10 NSPAN=12 centre_d2 sim05 500 11
M_5 r=1 (Thm 5.7 + Prop 5.5): 500 random balanced vectors (average 9.4 atoms), 0 failures
M_5 r=2 (Thm 5.7): 500 random balanced vectors (average 11.8 atoms), 0 failures
M_5 r=3 (Prop 5.2): 500 random balanced vectors (average 12.9 atoms), 0 failures
M_5 r=4 (Prop 5.2): 500 random balanced vectors (average 13.7 atoms), 0 failures
M_5 r=5 (Prop 5.2): 500 random balanced vectors (average 13.1 atoms), 0 failures
M_3^c r=1 (Prop 5.8): 500 random balanced vectors (average 11.4 atoms), 0 failures
M_3^c r=2 (Prop 5.3): 500 random balanced vectors (average 13.7 atoms), 0 failures
M_3^c r=3 (Prop 5.9): 500 random balanced vectors (average 6.2 atoms), 0 failures
```
Negative controls: `MUTATE=1` (truncation at 5 instead of 4 in M_5) gives failures "right atoms at distance 5 after the truncated copies"; `MUTATE=2` (the value 2 at every y in step (B) of Proposition 5.9) gives 100 failures in 100 runs ("prescribed colours are not a one-point extension: (3, 2, 3)"). So the checks detect wrong colours.

### 7.3 `conditions DMAX UMAX`: the conditions of Theorem 4.2

For each class the program computes T, the universal colours (N_ρ = all colours), (P_*), and for each r the condition (P_r) and a shortest chain (CH_r) by breadth-first search. The path search for (P_r) first tries points 0, s, 2s, ... (s in T) on a line or on a cycle of length L <= 3δ + 3 with the cycle metric, and then a depth-first search (iterative deepening up to 2δ + 2 steps for the Cherlin classes). Every structure that the search returns is checked again by an independent function (`verify_path`: colours in N_r, all triangles allowed, twin colours on consecutive points, the colour c between the end points). Output for δ = 3 (verbose; a chain is printed as the list of (ρ_i, t_i), and "cone" means k = 0):
```
M_3^c: twin colours [1], universal colours [2], P_* true | r=1: P, 1 rounds [(2, 1)]; r=2: P, cone; r=3: P, 2 rounds [(2, 1), (1, 3)];
[III] A^3_(1,2,10,9): twin colours [2], universal colours [2], P_* true | r=1: P, 1 rounds [(2, 1)]; r=2: P, cone; r=3: P, 1 rounds [(2, 3)];
[III] A^3_(1,2,10,11): twin colours [2], universal colours [2], P_* true | r=1: P, 1 rounds [(2, 1)]; r=2: P, cone; r=3: P, 1 rounds [(2, 3)];
[III] A^3_(1,3,8,9): twin colours [1], universal colours [2], P_* true | r=1: P, 1 rounds [(2, 1)]; r=2: P, cone; r=3: P, 2 rounds [(2, 1), (1, 3)];
[III] A^3_(1,3,10,9): twin colours [1, 2], universal colours [2], P_* true | r=1: P, 1 rounds [(2, 1)]; r=2: P, cone; r=3: P, 1 rounds [(2, 1)];
[III] A^3_(1,3,10,11): twin colours [1, 2], universal colours [2, 3], P_* true | r=1: P, 1 rounds [(2, 1)]; r=2: P, cone; r=3: P, cone;
[III] A^3_(2,2,10,9): twin colours [2], universal colours [2], P_* true | r=1: P, 1 rounds [(2, 1)]; r=2: P, cone; r=3: P, 1 rounds [(2, 1)];
[III] A^3_(2,2,10,11): twin colours [2], universal colours [2], P_* true | r=1: P, 1 rounds [(2, 1)]; r=2: P, cone; r=3: P, 1 rounds [(2, 1)];
[III] A^3_(2,3,10,9): twin colours [2], universal colours [2], P_* true | r=1: P, 1 rounds [(2, 1)]; r=2: P, cone; r=3: P, 1 rounds [(2, 1)];
[III] A^3_(2,3,10,11): twin colours [2], universal colours [2, 3], P_* true | r=1: P, 1 rounds [(2, 1)]; r=2: P, cone; r=3: P, cone;
[III] A^3_(3,3,10,11): twin colours [2], universal colours [3], P_* true | r=1: P, 2 rounds [(3, 2), (2, 1)]; r=2: P, 1 rounds [(3, 1)]; r=3: P, cone;
```
(The ten Cherlin classes are the primitive rows of [ABH], Table 1; A^3_(1,3,8,9) is M_3^c.) The metric classes:
```
U_5: twin colours [1, 2], universal colours [3, 4, 5], P_* true | r=1: P, 2 rounds [(3, 2), (2, 1)]; r=2: P, 1 rounds [(3, 1)]; r=3: P, cone; r=4: P, cone; r=5: P, cone;
U_8: ... r=1: P, 3 rounds [(4, 3), (3, 2), (2, 1)]; r=2: P, 1 rounds [(4, 2)]; r=3: P, 1 rounds [(4, 1)]; r=4 to r=8: P, cone;
U_60: ... P_* true | r=1:29 r=2:14 r=3:9 r=4:7 r=5:5 r=6:4 r=7:4 r=8:3 r=9:3 r=10:2 ... r=15 to r=29:1 r=30 to r=60:0
```
The command `conditions 14 60` takes 5 seconds. In its output every line of U_1, ..., U_60 has "P_* true", the letter P for every r, and a chain for every r (no line contains "P?" or "-"); every line of M_3^c and of the Cherlin classes has "P_* true" (2053 lines in all). Its last line is:
```
Cherlin primitive classes with delta <= 14: 1992 distinct classes, conditions hold for all r in 1992; not for: []
```
Numbers of distinct primitive classes: δ = 3: 10, 4: 20, 5: 33, 6: 53, 7: 77, 8: 105, 9: 145, 10: 189, 11: 237, 12: 303, 13: 373, 14: 449. (Several parameter sets give the same set of triangles; the program counts the distinct sets.) Without the cycle structures, the depth-first search alone did not find (P_r) for a few classes with δ in {9, 10} and K_1 >= 9 within its budget; the command `path 9 9 9 28 29 0 1 9` prints the cycle structure 0, 2, ..., 18 on the cycle of length 19. The command `conditions 20 1` (δ <= 20) did not finish within 600 seconds; so the computed range is δ <= 14.

### 7.4 `simA RUNS SEED DMAX`: the centre algorithm on random vectors

The program runs the algorithm of the proof of Theorem 4.2 with the chain found in 7.3: centres, replacements, and the final cone. It checks every new point (all triangles with the alive points), that the side that is not replaced has its colours in N_ρ, that the new atoms have their colours in N_t, that every product is an r-square, and every step as an exact identity.
```
NMIN=10 NSPAN=10 centre_d2 simA 20 13 6
U_3: r=1 20/20 ... (every r of U_3, ..., U_12, M_3^c and the 116 Cherlin classes with delta <= 6: 20/20)
total runs 13420, failures 0
```
Negative control: `MUTATE=3` (colour t + 1 in place of t) gives 308 failures in 2160 runs (for example "new atoms have the colour 3 outside N_1" in U_5, r = 2).

### 7.5 `bipartite DMAX` and `simB RUNS SEED DMAX`: the bipartite classes

`bipartite 14` computes T, (P^ev_*), (P_r) and a shortest chain (CH^ev_r) (start set: the even colours) for the classes A^δ_(∞,0,C_0,2δ+1), 3 <= δ <= 14, C_0 even, 2δ + 4 <= C_0 <= 3δ + 2. Output (start; a chain is printed for δ <= 4):
```
B^3_(C0=10): twin colours [2], P_* (even colours) true | r=1:0[] r=2:0[] r=3:0[]
B^4_(C0=12): twin colours [2], P_* (even colours) true | r=1:1[(2, 1)] r=2:0[] r=3:0[] r=4:1[(2, 4)]
B^4_(C0=14): twin colours [2], P_* (even colours) true | r=1:1[(2, 1)] r=2:0[] r=3:0[] r=4:0[]
...
bipartite classes with delta <= 14: 48 distinct classes, (P_r) and (CH_r) for all r in 48
```
With the start set "all colours" (an earlier version of the same command), every r has no chain, since no colour is universal.

`simB` gives every point a part (the parity of its distance to the first point), makes the order convex, takes the balanced vectors inside one orbit (for even r all atoms in one part), and places every new point in its part (forced by the parities of its colours) at an admissible place of the convex order. The checks are those of 7.4.
```
NMIN=10 NSPAN=10 centre_d2 simB 50 19 14
B^3_(C0=10): r=1 50/50; r=2 50/50; r=3 50/50;
... (every r of the 48 classes: 50/50)
total runs 24050, failures 0
```
Without the parts and the convex order (an earlier version), the random vectors mixed two orbits, and the program reported failures; this is expected, since such vectors are not balanced vectors of one orbit of A'.

---

## 8. What I did not check; open questions

- **Not checked by others.** All proofs of this report are new, and nobody has checked them.
- **Citations.** The strong amalgamation of the primitive Cherlin classes and the Ramsey property of the primitive and bipartite classes are CITED from [ABH]; I read the statements (arXiv v7) but not the proofs. Corollary 5.3 depends on (H1) from [ABH]. Corollary 5.6 assumes (H1) for the expanded bipartite classes; I did not check it. The Ramsey property of U_δ is CITED from [NVT] through [05]. I used the note (Theorem 3.25, Corollary 3.27, Lemma `lem:extension`) and [05], Lemma 2.1 as stated; I checked [05], Lemma 2.1 (Section 2.1).
- **(H2) for the Cherlin classes.** R4 assumes least supports up to length d. For the Cherlin classes I did not check (H2) for length 2. The conclusion W = W^ for d <= 2 does not depend on it.
- **Computations.** Corollaries 5.3 and 5.6 rest on computations for δ <= 14. For δ >= 15 they are OPEN. I expect a uniform proof with lines and cycles, but I did not write it. The simulations test the constructions on random data; they do not replace the proofs.
- **Not covered.** Henson constraints (Remark 5.7), structures with relations of arity 3, and d >= 3. For d >= 3 the main step is needed for orbits of triples, and the centre argument would need a version of Lemma 3.1 with cubes; I did not try it.
- **Relation to the other agent.** This report does not use the YBK/HEX route of `proof/06-d2-technique.md`.
