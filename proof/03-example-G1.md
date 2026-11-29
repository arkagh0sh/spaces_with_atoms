# 03. Gap G1 (a normal form that allows merging): an example

This report belongs to the work on Conjecture 2.14 of `experiment.tex`.
[T] is `proof/01-technique.md`. [G] is `proof/02-gaps.md`. [R] is `proof/04-refutation-nonfree.md`. EV is the paper of Evans. The names MS(S, m), BLin_F(Q), Cog_F(Q), switch, duo orbit, twin pair, slice, partner are those of [T], Section 6, and of [G], Section 4.1.

**Status marks.** PROVED: this report gives a complete argument. CITED: the statement is at the place given. COMPUTED: with the command given. OPEN: not known to me.

---

## 0. Result

1. **The statement of G1 is correct, but it is the main step in another form** (Section 1). For a Ramsey structure with (H1), the conclusion of G1 holds for a vector v if and only if v is in Cog_F(Q) (Proposition 1.1). Parameters come for free (Proposition 1.2). So the content of the gap is a *construction*: a sequence of slice replacements that leads from v to a normal form (G1\*, Section 1.4).
2. **The test structure** (Section 2) is U, the generic metric space with the distances 1, 2, 3, 4 and a generic linear order. It is a Ramsey structure (CITED, confirmed in the source). It has (H1), (B), (D3), and (H2) for the lengths 1 and 2. It has no free amalgamation, and no distance can play the role of "unrelated" (Lemma 3.2). No theorem of YBK, HEX or [G] covers it.
3. **The gap is filled in this example. Theorem 3.6 (PROVED):** BLin_F(Q) = Cog_F(Q) for every finite S, every m, every G_S-orbit Q of U and every field F. So the claim of Conjecture 2.14 holds for U, for every d and every field (Corollary 3.9). The proof has the form of [G], Theorems 4.4 to 4.6: slice replacement ([G], Lemma 4.1), then merging ([G], Lemma 4.3). It does not use the Ramsey property.
4. **The normal form.** The distances 2 and 3 are *neutral* (Lemma 3.5): a triangle with two neutral sides is always metric, and a side of a metric triangle can be moved to the nearest neutral distance. Two rounds of slice replacements give every pair of atoms that are not partners a neutral distance that depends only on their positions. Then one point z\* merges all atoms at the last position. The single "unrelated" type of the papers is replaced by the two neutral distances.
5. **The form of HEX works as well** (Proposition 3.8, PROVED): for every finite T there is a sequence of slice replacements after which all tuples lie in one G_T-orbit. With the separating function S12 (CITED; this needs the Ramsey property) this gives the main step again.
6. **A structure whose age is not determined by three points** (Section 4): U_n, the same with no n points at pairwise distance 1, n >= 4. Slice replacement holds with one change in the proof (Lemma 4.3), and the proof of Theorem 3.6 works without change (Theorem 4.4, PROVED).
7. **Computations** (Section 6). The octagon vector v_8 is a combination of eight cogs inside two explicit windows with 13 points, over F_2, F_3 and Q; Proposition 3.10 gives the identity by hand. In the broad tests every instance is exact (no counterexample, no undecided instance). Two simulations of the two proofs on random data find no failure. A simulation is not a proof; the proofs are in Sections 3.2 and 3.3.
8. **What the example does not show** (Section 3.7). The proof needs neutral 2-types. The generic metric spaces with the distances 1, ..., delta, delta >= 5, have no set of neutral distances in the sense of Lemma 3.5. They are Ramsey structures with (B) and (D3). They are the next test of G1. Structures with a relation of arity 3 are not touched (gap G2).

---
## 1. Check of the statement of the gap

### 1.1 The statement

> **G1.** Let A be a Ramsey structure with (H1) and (H2) up to d. Let |S| + m <= d, m >= 2, Q a G_S-orbit of S-increasing m-tuples, v in BLin_F(Q), and T a finite set that contains S and the atoms of v. Then there are u in BLin_F(Q) with u - v in Cog_F(Q) and, for every tuple a of u, a pair (a, b(a)) in a duo orbit, such that: if two tuples a, a' of u agree outside a non-empty set K of positions, then a^K and a'^K lie in one G_T-orbit.

### 1.2 G1 is the main step in another form

**Proposition 1.1 (PROVED; S12 is CITED).** Let A be a Ramsey structure with (H1). Fix S, Q, v and T as in G1. The conclusion of G1 holds for v if and only if v is in Cog_F(Q). The same holds for the stronger form of G1 (a vector u, a position i and a point z* as in [G], Lemma 4.3), if the hypotheses of [G], Lemma 4.1 hold.

*Proof. The proof compares G1 with [T], Lemma 6.13.* If v is in Cog_F(Q), take u = 0. Then u - v is in Cog_F(Q), and u has no tuples, so nothing else is required. If the conclusion of G1 holds, apply [T], Lemma 6.13 with U = Cog_F(Q). Its first hypothesis is S12 for G_S, which holds for a Ramsey structure (CITED: EV Corollary 1.5 with EV Theorems 1.7 and 1.8, applied to the group G_S). Its hypothesis (i) holds because (a, b(a)) lies in a duo orbit. Its hypothesis (ii) is the condition of G1. So v is in Cog_F(Q). For the stronger form use [G], Lemma 4.3 in place of [T], Lemma 6.13. ∎

So G1 is stated correctly, but it does not reduce the main step to a smaller statement. What a proof needs is a *construction* of u from v. Section 1.4 restates the gap in this form.

### 1.3 G1 is needed, also for S not empty

By the criterion ([G], Section 1.2), the claim of the corrected statement for d_0 is equivalent to MS(∅, m) for all m <= d_0. The technique needs MS(S, m) for all S with |S| + m <= d_0 (the induction on slices, S8). The next proposition shows that this is not a loss.

**Proposition 1.2 (parameters come for free; PROVED).** Let A satisfy the setting and (H1). Let S be finite with k points, and Q a G_S-orbit of S-increasing m-tuples, m >= 1. For a in Q let a ⊔ s be the increasing tuple with the entries of a and of S, and let Q' be the Aut(A)-orbit of a ⊔ s. If BLin_F(Q') = Cog_F(Q'), then BLin_F(Q) = Cog_F(Q).

*Proof. The proof lifts a balanced vector of Q to a balanced vector of Q' with a cog in the directions of S, and restricts back.*
Let P be the set of the positions of the entries of S in a ⊔ s. It does not depend on a in Q, and Q' does not depend on a.

*Step 1: restriction.* If t is in Q' and t has the entries of S at the positions P, then the rest of t is in Q: write t = g(a ⊔ s) with g in Aut(A) and a in Q; g preserves the order, so g maps S to S pointwise, g is in G_S, and the rest of t is g(a). For such t let R(t) be the rest of t. For the other tuples t of Q' let R(t) = 0. This defines a linear map R from Lin_F(Q') to Lin_F(Q).

*Step 2: lifting.* Let u be in Lin_F(Q), and let D be a finite set that contains S and the atoms of u. By [G], Lemma 1.1 (for the empty set of parameters) the tuple s of the points of S has a switch (s'; π_1, ..., π_k) over D. For a set K of indices let π_K be the product of the π_p with p in K, and s^K = π_K(s). Put
  Λ(u) = sum over K of (-1)^|K| π_K(ι u), where ι u = sum over a of u(a) (a ⊔ s).
π_K fixes the atoms of u. So π_K(a ⊔ s) is the increasing tuple with the entries of a and of s^K, and its entries at P are s^K.
(a) R(Λ(u)) = u, because s^K = s only for K empty.
(b) If u is balanced, then Λ(u) is balanced. For a position outside P, the deletion commutes with π_K and with ι, and u is balanced. For the position of s_p, the tuples for K and for K with p added or removed differ only at this position and have opposite signs.

*Step 3.* Let U be a non-zero G_S-invariant subspace of BLin_F(Q). Let U^ be the Aut(A)-invariant subspace of Lin_F(Q') generated by all vectors Λ(u) with u in U. By (a) and (b), U^ is a non-zero subspace of BLin_F(Q'). By [T], Lemma 6.5, U^ contains Cog_F(Q'), which is BLin_F(Q') by hypothesis. So U^ = BLin_F(Q').
Claim: R(U^) is contained in U. Let g be in Aut(A). The tuples s^K are distinct. So g(s^K) = s for at most one K. If there is none, R(g Λ(u)) = 0. Otherwise R(g Λ(u)) = ± sum over a of u(a) g(a) = ± (g π_K) u, because π_K fixes the atoms of u. Since g π_K (s) = s, the element g π_K is in G_S, and (g π_K) u is in U.

*Step 4.* Let w be in BLin_F(Q). Then Λ(w) is in BLin_F(Q') = U^, and w = R(Λ(w)) is in U. So U = BLin_F(Q). Take U = Cog_F(Q); it is not zero by [G], Lemma 1.1. ∎

**Corollary 1.3 (PROVED).** Let A satisfy the setting and (H1). Suppose that W = W^ for every equivariant W in Lin_F binom(A, d), for all d <= d_0. Then MS(S, m) holds for all finite S and all m >= 1 with |S| + m <= d_0. In particular G_S is primitive on each of its orbits of points, for |S| <= d_0 - 1 ([G], Section 6, item 1).

So, for a Ramsey structure with (H1): G1 for all (S, m) with |S| + m <= d is equivalent to the claim of the corrected statement for all degrees up to d. The gap is needed, and nothing weaker than the claim itself proves it.

### 1.4 The precise form of the gap

The only general tool that changes a balanced vector modulo Cog_F(Q) is the *slice replacement* of [G], Lemma 4.1: replace an atom z at position i by a point z' such that (i) z' has the types of z to all points of S and to all partners of z, and (ii) (z, z') is a twin pair over S. I checked the proof of [G], Lemma 4.1 line by line; it is correct (Section 5).

> **G1\* (constructive form).** Let A be a Ramsey structure with (H1), (H2). For every v in BLin_F(Q) and every finite T that contains S and the atoms of v there is a finite sequence of slice replacements that leads from v to a vector u in a *normal form*.

Three normal forms are sufficient for v in Cog_F(Q):
- (NF-merge) the hypotheses of [G], Lemma 4.3 (a position i and a point z*); this needs no Ramsey property;
- (NF-HEX) the tuples b(a) of G1 ([T], Lemma 6.13);
- (NF-orbit) all tuples of u lie in one G_T-orbit (Lemma 1.4 below). This is the simplest one. It needs S12.

**Lemma 1.4 (one orbit over T is enough; PROVED, S12 CITED).** Suppose that the conclusion of S12 holds for Q (for example A is a Ramsey structure). Let U be a G_S-invariant subspace of BLin_F(Q), v in BLin_F(Q), and T a finite set that contains S and the atoms of v. If there is u with u - v in U such that all tuples of u lie in one G_T-orbit, then v is in U.

*Proof. The proof evaluates the separating function on u.* Suppose that v is not in U. By S12 there is a G_T-invariant function f on Q that is zero on U with f(v) not 0. Then f(u) = f(v). The function f has one value c on the tuples of u. So f(u) is c times the sum of the coefficients of u. This sum is 0, because u = v + (u - v) is balanced and m >= 1. This is a contradiction. ∎

---
## 2. The test case

The test cases of the gap (T1 with d = 3; the crown in T2) are covered by [G], Theorems 4.4 and 4.5. I use a structure that no proof covers.

**The structure U.** Let K be the class of all finite structures (X; d, <), where d is a metric on X with values in {1, 2, 3, 4} and < is a linear order on X. In a relational language: four symmetric binary relations D_1, ..., D_4 (D_r(x, y) if d(x, y) = r) and <. U is the Fraïssé limit of K.

**Why this test is better.**
- U is a Ramsey structure (CITED, see Section 3.1). It has (H1) and (H2) for the lengths 1 and 2 (PROVED and COMPUTED, Section 3.1 and Section 6.1).
- U has (B) and (D3) of [G], Section 4.1: a finite structure is in K if and only if its substructures with three points are. So slice replacement ([G], Lemma 4.1) is available, and G1 is the only gap. A structure whose age is not determined by three points (the "first uncovered case" of the gap) tests G1 and a part of G2 at the same time. Section 4 treats such a structure with the same proof.
- U has no free amalgamation, and no 2-type can play the role of "unrelated" (Lemma 3.2). So YBK and HEX do not apply, and [G], Theorems 4.4 to 4.6 do not apply.

**The explicit instance.** S empty, m = d = 2, Q = Q_1 = the pairs (x, y) with x < y and d(x, y) = 1, any field F.
The *octagon*: eight points c_0, ..., c_7 with d(c_i, c_j) = the distance of i and j on a cycle of length 8, and c_0 < c_2 < c_4 < c_6 < c_1 < c_3 < c_5 < c_7. The vector is
  v_8 = sum over i of (-1)^i (the pair {c_i, c_(i+1)}), indices modulo 8.
It is balanced. The merging normal form fails for v_8 itself: the atoms c_0 and c_4 at position 1 have distance 4, so no point has distance 1 to both; the same holds for c_1 and c_5 at position 2. No cog has all its points among the eight points (COMPUTED, Section 6.2). Section 3.5 treats this instance.

---
## 3. The main step in U

### 3.1 Facts on U

**Notation.** d(x, y) is the distance of two points of U. A triple (a, b, c) of numbers is *metric* if a <= b + c, b <= a + c and c <= a + b. Let X be a finite set of points. A *Katetov function* on X is a function f from X to {1, 2, 3, 4} such that (f(x), f(x'), d(x, x')) is metric for all distinct x, x' in X. A *cut* of X is a subset of X that contains, with each of its points, all smaller points of X. A point y outside X *realises* (f, c) if d(y, x) = f(x) for all x in X, and c is the set of the points of X below y.

**Lemma 3.1 (the age). PROVED; the theorem of Fraïssé is CITED through [R], Lemma 3.2.**
(a) K is closed under isomorphism and under substructures, and K has strong amalgamation.
(b) U exists. It is homogeneous, its age is K, and it has no algebraicity (H1).
(c) *Extension property.* Let X be a finite set of points of U, f a Katetov function on X and c a cut of X. Then a point of U outside X realises (f, c).
(d) U has (B) and (D3) of [G], Section 4.1.
(e) Let S be finite. Two tuples x, x' of the same length, with entries outside S, lie in one G_S-orbit if and only if the map that fixes S and sends x_i to x'_i preserves the distances and the order. So the G_S-orbit of a point z is given by the function d(z, .) on S and by the cut of z in S.

*Proof. The proof amalgamates two metrics by shortest paths through the common part.*
(a) The first two properties are clear. Let B_1, B_2 be in K with intersection B_0, and suppose that they induce the same structure on B_0. For x in B_1 minus B_0 and y in B_2 minus B_0 put
  d(x, y) = min(4, min over b in B_0 of (d(x, b) + d(b, y))),
which is 4 if B_0 is empty. Let x, x' be in B_1 minus B_0, y in B_2 minus B_0 and b in B_0. I check the triangles that are not inside B_1 or B_2.
- d(x, y) <= d(x, b) + d(b, y) by the definition.
- d(x, b) <= d(x, y) + d(y, b). If d(x, y) = 4, this is clear. Otherwise d(x, y) = d(x, b') + d(b', y) for some b' in B_0, and d(x, b) <= d(x, b') + d(b', b) <= d(x, b') + d(b', y) + d(y, b). The inequality for d(y, b) is the same.
- d(x, y) <= d(x, x') + d(x', y). If d(x', y) = 4, this is clear. Otherwise d(x', y) = d(x', b') + d(b', y), and d(x, y) <= d(x, b') + d(b', y) <= d(x, x') + d(x', b') + d(b', y).
- d(x, x') <= d(x, y) + d(y, x'). If one of the two terms is 4, this is clear. Otherwise d(x, y) = d(x, b) + d(b, y) and d(x', y) = d(x', b') + d(b', y), and d(x, x') <= d(x, b) + d(b, b') + d(b', x') <= d(x, b) + d(b, y) + d(y, b') + d(b', x').
The triangles with two points in B_2 minus B_0 are the same with the roles exchanged. A linear order on the union that extends both orders exists by [R], Lemma 3.1.
(b) K has structures of every finite size. Apply [R], Lemma 3.2 (a) and (c).
(c) Add to X one new point y with the distances f(x) and with the cut c. The triangles that contain y are metric, because f is a Katetov function. So the result is in K. By [R], Lemma 3.2 (b) it embeds in U over X.
(d) All relations are binary. A structure in the language is in K if and only if: `<` is a linear order (a condition on at most three points); no point is related to itself, and every two distinct points are in exactly one relation D_r, in both directions (two points); every triangle is metric (three points).
(e) By (B) a map between finite sets is an isomorphism if it preserves the types of pairs. Then use that U is homogeneous. ∎

**Lemma 3.2 (no free amalgamation, no unrelated type). PROVED.** Let r be in {1, 2, 3, 4}.
(a) There are B_1 = {b, x} and B_2 = {b, y} in K such that the structure on {b, x, y} with d(x, y) = r is not in K.
(b) There are points z, x, y of U such that no point z' of U has d(z', x) = d(z, x), d(z', z) = r and d(z', y) = r.

*Proof. The proof gives one triangle that is not metric in each case.*
(a) If r <= 2, take d(b, x) = 4 and d(b, y) = 1: the triple (4, 1, r) is not metric. If r >= 3, take d(b, x) = d(b, y) = 1: the triple (1, 1, r) is not metric.
(b) If r >= 3, take x with d(z, x) = 1 and any y: the triangle (z', z, x) has the distances (r, 1, 1). If r <= 2, take x with d(z, x) = 4 and y with d(x, y) = 1 and d(z, y) = 3 (Lemma 3.1 (c)): the triangle (z', x, y) has the distances (4, r, 1). ∎

*Meaning.* In the language (D_1, ..., D_4) a free amalgam has pairs without a distance, so it is never in K. In the language without D_r, the pairs without a relation have the distance r; by (a) the free amalgam is not always in K. This holds for each r. Property (FA1) of [G], Section 3.2 (a twin of z over X that is unrelated to z and to Y) fails for each choice of the unrelated type, by (b) with X = {x} and Y = {y}. I did not prove that U is not a free amalgamation structure in some other language with the same automorphism group.

**Lemma 3.3 (twin pairs and duo orbits). PROVED.** Let S be a finite set of points of U.
(a) Let z, z' be distinct points outside S. The pair (z, z') is a twin pair over S if and only if z and z' have the same type over S and d(z, z') <= 2.
(b) Let Q be a G_S-orbit of S-increasing m-tuples, and let a, b be in Q with 2m distinct entries. The pair (a, b) lies in a duo orbit if and only if for every i:
  (t1) d(a_i, b_i) <= 2;
  (t2) d(b_i, x) = d(a_i, x) for every point x of S, a, b other than a_i and b_i;
  (t3) no point of S, a, b lies between a_i and b_i in the order.
So the pairs (a, b) of the program `gap1_metric` lie in duo orbits: there b_i is directly above a_i, has the distance 1 or 2 to a_i, and has the distances of a_i to all other points.

*Proof. The proof compares (a, b) with a switch that is built point by point.* (a) is the case m = 1 of (b): for m = 1, "b in Q" says that z' has the type of z over S, and then (t2), (t3) hold.
(b) *Only if.* For each i let x_i be a point with d(x_i, a_i) = 1 (Lemma 3.1 (c)). Let D be the union of S, a and the points x_i. There is a switch (b''; π) of a over D such that (a, b'') lies in the G_S-orbit of (a, b). So it is enough to prove (t1) to (t3) for b''. The automorphism π_i fixes x_i and maps a_i to b''_i. So d(b''_i, x_i) = 1 and d(a_i, b''_i) <= 2. By (sw1) and (sw3), π_i fixes every point of S, a, b'' other than a_i and b''_i. So b''_i has the distances of a_i to these points, and each of them is on the same side of a_i and of b''_i.
*If.* Let D be a finite set that contains S and a. Choose points b''_1, ..., b''_m one after the other. Let D_i be D with b''_1, ..., b''_(i-1). The point b''_i realises over D_i the function f with f(a_i) = d(a_i, b_i) and f(x) = d(a_i, x) for the other points x, and the cut directly above a_i if a_i < b_i, directly below a_i otherwise. The function f is a Katetov function: for x, x' different from a_i the triple is a triangle of U, and (d(a_i, b_i), d(a_i, x), d(a_i, x)) is metric because d(a_i, b_i) <= 2 <= 2 d(a_i, x). So b''_i exists (Lemma 3.1 (c)).
Let σ_i be the map on D and b'', without b''_i, that sends a_i to b''_i and fixes the other points. It preserves distances: for a point of D_i by the choice of b''_i; for b''_j with j > i we have d(b''_i, b''_j) = d(b''_i, a_j) = d(a_i, a_j) = d(a_i, b''_j), by the choice of b''_j and of b''_i. It preserves the order: no point of D_i lies between a_i and b''_i, and a later point b''_j is directly above or directly below a_j. So σ_i extends to an automorphism π_i, and (b''; π) is a switch of a over D.
Both b and b'' have the properties (t1) to (t3), with the same numbers d(a_i, b_i) and the same sides. These properties determine the structure on S, a, b from the structure on S, a: (t2) gives all distances (d(b_i, b_j) = d(a_i, b_j) = d(a_i, a_j)), and (t3) says that b_i is the neighbour of a_i in the order. So the map that fixes S and a and sends b''_i to b_i preserves distances and order, and (a, b'') lies in the G_S-orbit of (a, b) (Lemma 3.1 (e)). Since D is arbitrary, this orbit is a duo orbit. ∎

**Lemma 3.4 (degree one). PROVED.** Let S be finite and let R be a G_S-orbit of points. Then BLin_F(R) = Cog_F(R). So G_S is primitive on R ([G], Section 6, item 1).

*Proof. The proof joins two points of R through a third point at the distance 2 from both.* BLin_F(R) is spanned by the differences x - y of distinct points of R. If d(x, y) <= 2, then (x, y) is a twin pair (Lemma 3.3 (a)) and x - y is its cog. Otherwise let f be the function on S, x, y with f(s) = d(x, s) for s in S and f(x) = f(y) = 2. It is a Katetov function: the triples for two points of S are triangles of U; the triples (2, d(x, s), d(x, s)) for {x, s} and {y, s} are metric (recall d(y, s) = d(x, s)); the triple (2, 2, d(x, y)) is metric. Let z realise f and the cut directly above x. Then z is in R, and x - y = (x - z) - (y - z) is a difference of two cogs. ∎

**Primitivity on tuples (H2). COMPUTED** for the lengths 1 and 2 (command `check`, Section 6.1; the test of the crate is an exact finite computation, see `README.md`). For the length 1 it also follows from Lemma 3.4.

**The Ramsey property. CITED.** K is a Ramsey class. Source: L. Nguyen Van Thé, *Structural Ramsey theory of metric spaces and topological dynamics of isometry groups*, Mem. Amer. Math. Soc. 206 (2010), no. 968; arXiv:0804.1593, Chapter 2, Theorem 13 (attributed to Nešetřil), on page 48 of the arXiv version:

> Let T ⊂ ]0, +∞[ be closed under sums and S be an initial segment of T. Then M^<_S has the Ramsey property.

Directly before the theorem, M^<_S is defined as "the class of all finite ordered metric spaces with distances in S"; the order is any linear order. Directly after the theorem the text says that "in particular" the classes M^<_(ω ∩ ]0, m]) with m > 0 in ω are Ramsey. For m = 4 this is K (T = {1, 2, 3, ...}, S = {1, 2, 3, 4}). I read these sentences in the arXiv version, which I got by a web search. I did not read the proof.
A second source: A. Aranda, D. Bradley-Williams, J. Hubička, M. Karamanlis, M. Kompatscher, M. Konečný, M. Pawliuk, *Ramsey expansions of metrically homogeneous graphs*, arXiv:1707.02612v7, Theorem 4.19: for all admissible primitive parameters the class of the free orderings of A^δ_(K_1, K_2, C_0, C_1) is Ramsey. By Definition 1.6 of that paper, the parameters (δ, K_1, K_2, C_0, C_1) = (4, 1, 4, 14, 13) give all finite metric spaces with distances in {1, ..., 4}; they are admissible (Theorem 3.2 there, case (III)) and primitive (Definition 4.1 there). I checked the inequalities of these definitions for these parameters. I did not read the proof.
The paper of J. Nešetřil (*Metric spaces are Ramsey*, European J. Combin. 28 (2007)) is the source for all finite ordered metric spaces (Theorem 11 of the memoir); I did not read it.
The members of K are rigid, because of the linear order. So U is a Ramsey structure in the sense of EV (a Fraïssé structure whose age is a rigid Ramsey class), and the conclusion of S12 holds for every G_S (CITED: EV Corollary 1.5, with EV Theorems 1.7 and 1.8 for the open subgroup G_S; this is the statement S12 of [T]).
So the value `true` of `is_ramsey` in the program rests on a published theorem, and the status "Evans" of the program is not conditional. The main results of this report (Theorem 3.6, Corollary 3.9, Proposition 3.10) do not use the Ramsey property.

**Lemma 3.5 (neutral distances). PROVED.** Let ν(1) = ν(2) = 2 and ν(3) = ν(4) = 3. For numbers in {1, 2, 3, 4}:
(n1) every triple with two entries in {2, 3} is metric;
(n2) if (a, b, c) is metric, then (ν(a), b, c) is metric;
(n3) (2, c, c) is metric.

*Proof. The proof checks the three inequalities in each case.* (n1) Let the triple be (n, n', c) with n, n' in {2, 3}. Then c <= 4 <= n + n', and n <= 3 <= n' + c, and n' <= 3 <= n + c. (n2) If a is 2 or 3, nothing changes. If a = 1, the new triple is (2, b, c): 2 <= b + c, and b <= 1 + c < 2 + c, and c < 2 + b. If a = 4, the new triple is (3, b, c): 3 < 4 <= b + c, and b <= 4 <= 3 + c, and c <= 4 <= 3 + b. (n3) 2 <= 2c and c <= 2 + c. ∎


I call 2 and 3 the *neutral* distances. No single distance n has (n1) and (n2) with ν(c) = n for all c: for n = 1 the triple (1, 1, 4) is not metric; for n = 2 the triple (4, 1, 4) is metric and (2, 1, 4) is not; for n >= 3 the triple (1, 1, 1) is metric and (n, 1, 1) is not.

### 3.2 The main step, by slice replacement and merging

**Notation for an orbit.** Let S be finite and let Q be a G_S-orbit of S-increasing m-tuples. For a in Q and s in S put σ_k(s) = d(a_k, s) and q(j, k) = d(a_j, a_k), and let γ_k be the cut of a_k in S. By Lemma 3.1 (e) these data do not depend on a. For j < k we have γ_j ⊆ γ_k. Three facts:
(Q1) (q(j, k), q(k, l), q(j, l)) is metric for distinct positions j, k, l;
(Q2) (q(j, k), σ_j(s), σ_k(s)) is metric for j ≠ k and s in S;
(Q3) σ_k is a Katetov function on S.
The *normal distance* of two positions is N(j, k) = ν(q(j, k)) for j ≠ k, and N(k, k) = 2.
Let u be a vector of Lin_F(Q) in which every atom has one position. Two atoms of u are *partners* if they are entries of one tuple of u. If x, y are partners at the positions j, k, then j ≠ k, d(x, y) = q(j, k), and x < y if and only if j < k.

**Theorem 3.6 (main step for U). PROVED.** For every finite S, every m >= 1, every G_S-orbit Q of S-increasing m-tuples and every field F:
  BLin_F(Q) = Cog_F(Q).
The proof uses [G], Lemmas 4.1, 4.2 and 4.3, which Section 5 checks. It does not use the Ramsey property.

*Proof. The proof is an induction on m, for all S at the same time. The step replaces every atom twice. After that the distance of two atoms that are not partners depends only on their positions. Then one new point merges all atoms at the last position.*

*Case m = 1.* This is Lemma 3.4.

*Case m >= 2.* Assume MS(S', m - 1) for all finite S'. By Lemma 3.1, U has (H1), (B) and (D3). So [G], Lemmas 4.1, 4.2 and 4.3 apply to every atom. Let v be in BLin_F(Q). By [G], Lemma 4.2 we can assume that every atom of v has one position.

*One replacement.* Let u be in BLin_F(Q) such that every atom has one position. Let A be the set of the atoms of u, let y be an atom at position k, P the set of the partners of y, and R the set of the atoms other than y that are not partners of y. Let g be a function from R to {2, 3} such that

  (*) the triple (g(x), d(y, w), d(x, w)) is metric for all x in R and all w in S or P.

Let f be the function on S and A with f(y) = 2, f(w) = d(y, w) for w in S or P, and f(x) = g(x) for x in R. Then f is a Katetov function. Indeed, the triple of {w, w'} is a triangle of U with y. The triple of {y, w} is (2, d(y, w), d(y, w)), metric by (n3). The triples of {y, x} and of {x, x'} have two entries in {2, 3}, so they are metric by (n1). The triple of {x, w} is (*).
Let y'' realise f and the cut directly above y (Lemma 3.1 (c)). Then y'' is a new point, (y'', w) has the type of (y, w) for every w in S or P, and (y, y'') is a twin pair over S (Lemma 3.3 (a)). These are (i) and (ii) of [G], Lemma 4.1. So the vector u', which is u with y replaced by y'' at position k, is in BLin_F(Q), and u - u' is in Cog_F(Q). The atom y has only the position k, and y'' is new. So the support of u' is the support of u with y replaced by y'' in every tuple. Hence every atom of u' has one position, the partners of y'' are the points of P, and the other pairs of partners are the same as in u.

*Round 1: neutral distances.* Treat every atom once, in any order, with g(x) = ν(d(y, x)). Condition (*) holds by (n2), because (d(y, x), d(y, w), d(x, w)) is a triangle of U. After the round, every two atoms that are not partners have the distance 2 or 3. Indeed, when the first of the two is treated, its new point gets such a distance to the other atom; when the second one is treated, ν does not change this distance; the replacement of a third atom does not change it.

*Round 2: normal distances.* Treat every atom once, in any order, with g(x) = N(k, j), where j is the position of x. The values of N are 2 and 3. So during this round every two atoms that are not partners have the distance 2 or 3. I check (*). Let x in R be at position j.
- w = s in S. For j = k the triple is (2, σ_k(s), σ_k(s)), metric by (n3). For j ≠ k it is (ν(q(k, j)), σ_k(s), σ_j(s)), metric by (Q2) and (n2).
- w = p in P, at a position l ≠ k; so d(y, p) = q(k, l). If x and p are partners, then l ≠ j and d(x, p) = q(j, l). For j = k the triple is (2, q(k, l), q(k, l)), metric by (n3). For j ≠ k it is (ν(q(k, j)), q(k, l), q(j, l)), metric by (Q1) and (n2). If x and p are not partners, then d(x, p) is 2 or 3, and the triple is metric by (n1).
After the round, every two atoms that are not partners, at the positions j and k, have the distance N(j, k): the argument is the same as in round 1, with N(j, k) = N(k, j).

*Merging at position m.* Let u be the vector after round 2, A its set of atoms, and D the union of S and A. Define f on D by f(s) = σ_m(s) for s in S, f(y) = q(k, m) for an atom y at a position k < m, and f(z) = 2 for an atom z at position m. Then f is a Katetov function:
- {s, s'}: by (Q3).
- {s, y}: the triple is (σ_m(s), q(k, m), σ_k(s)), metric by (Q2).
- {s, z}: the triple is (σ_m(s), 2, σ_m(s)), metric by (n3).
- {y, y'}, at the positions k, l < m. Partners: (q(k, m), q(l, m), q(k, l)), metric by (Q1). Not partners, k ≠ l: (q(k, m), q(l, m), ν(q(k, l))), metric by (Q1) and (n2). Not partners, k = l: (q(k, m), q(k, m), 2), metric by (n3).
- {y, z}, with y at position k < m and z at position m. Partners: (q(k, m), 2, q(k, m)), metric by (n3). Not partners: (q(k, m), 2, ν(q(k, m))), metric by (n3) and (n2).
- {z, z'}, at position m: (2, 2, d(z, z')), metric by (n1).
Let s^+ be the least point of S that is above the m-th entries of the tuples of Q, and let c be the set of the points of D below s^+; if there is no such point of S, let c = D. Every atom lies in c, because an atom at position k lies in the cut γ_k and γ_k ⊆ γ_m. Let z\* realise (f, c) (Lemma 3.1 (c)). Then z\* is outside S and A. Let z be an atom at position m.
(i) For s in S: d(z\*, s) = σ_m(s) = d(z, s), and s < z\* if and only if s is in γ_m, if and only if s < z. For a partner y of z, at position k: d(z\*, y) = q(k, m) = d(z, y), and y < z and y < z\*.
(ii) z and z\* have the same type over S and the distance 2. So (z, z\*) is a twin pair over S (Lemma 3.3 (a)).
By [G], Lemma 4.3 the vector u is in Cog_F(Q). Since v - u is in Cog_F(Q), v is in Cog_F(Q). ∎

**Remark 3.7 (a shorter form). PROVED.** In the proof of Theorem 3.6 it is enough to replace the atoms at the positions k < m:
- round 1 for the atoms at the positions k < m, with g(x) = ν(d(y, x)) for all x in R;
- round 2 for the atoms at the positions k < m, with g(x) = N(k, j) for x in R at a position j < m, and g(x) = d(y, x) for x in R at position m.
*Proof. The proof repeats the checks with one more case.* After round 1, two atoms that are not partners have the distance 2 or 3 if one of them is at a position below m. So in round 2 the function g has values in {2, 3}. Check of (*) in round 2: for x at a position j < m the check is as before (if x and p are not partners, d(x, p) is 2 or 3 because x is at a position below m); for x at position m the triple is a triangle of U. In the merging, the triple of {y, z} for atoms that are not partners is (q(k, m), 2, d(y, z)) with d(y, z) in {2, 3}, metric by (n1). The other triples are as before. ∎
For m = 2 only the atoms at position 1 are replaced. The command `proof2` builds the windows of this form (Section 6.4).

### 3.3 The form of HEX: all tuples in one orbit over T

This section gives the normal form (NF-orbit) of Section 1.4. It is the statement of G1 with a vector u that is built by slice replacements. The command `stages` simulates this construction.

**Notation.** Let S, Q, σ_k, γ_k be as in Section 3.2. Let T be a finite set that contains S, and let T' be T minus S. For t in T' and a position k, a number g *fits* (k, t) if (g, σ_k(s), d(s, t)) is metric for all s in S. Put
  L_k(t) = max over s in S of |σ_k(s) - d(s, t)| (0 if S is empty), and M_k(t) = max(2, L_k(t)).

**Lemma (M). PROVED.** M_k(t) is 2 or 3, and M_k(t) fits (k, t).
*Proof. The proof compares the lower and the upper bounds that the points of S give.* A number g fits (k, t) if and only if L_k(t) <= g and g <= σ_k(s) + d(s, t) for all s in S. We have L_k(t) <= 3, because the distances are between 1 and 4. So M_k(t) is 2 or 3. We have 2 <= σ_k(s) + d(s, t). It remains to show |σ_k(s) - d(s, t)| <= σ_k(s') + d(s', t) for s, s' in S. By (Q3), σ_k(s) <= σ_k(s') + d(s, s') <= σ_k(s') + d(s', t) + d(t, s), and d(s, t) <= d(s, s') + d(s', t) <= σ_k(s) + σ_k(s') + d(s', t). ∎

**Proposition 3.8 (one orbit over T). PROVED.** Let m >= 2, let v be in BLin_F(Q), and let T be a finite set that contains S and the atoms of v. There is a finite sequence of slice replacements ([G], Lemma 4.1 and Lemma 4.2) that leads from v to a vector u in BLin_F(Q) such that u - v is in Cog_F(Q) and all tuples of u lie in one G_T-orbit.
The proof does not use the Ramsey property. With S12 (CITED, Section 3.1) and Lemma 1.4 the proposition gives v in Cog_F(Q). This is a second proof of the step of the induction of Theorem 3.6, in the form of HEX, Section 5.

*Proof. The proof has three stages: the order as in HEX, Lemma 4.3; then neutral distances to T'; then the distances M_k(t).* MS(S', m - 1) holds for all finite S' (Theorem 3.6, or the hypothesis of the induction). By [G], Lemma 4.2 we can assume that every atom has one position. In every step, A is the set of the current atoms, y is an atom at position k, and the new point y'' realises a function f on D = T ∪ A with f(y) = 2 and f(x) = d(y, x) for every x in S or A other than y. In such a step (y, y'') is a twin pair over S (Lemma 3.3 (a)), and y'' has the distances of y to S and to all atoms. So (i) and (ii) of [G], Lemma 4.1 hold if y'' is on the same side as y of every point of S and of every partner of y. The triples of the pairs inside S and A are metric: they are triangles of U with y, or (2, d(y, x), d(y, x)).

*Stage 1: the order.* Here f(t) = d(y, t) for all t in T' other than y, so f is a Katetov function. Treat the positions m, m - 1, ..., 1 in this order, and the atoms of one position in any order. An atom is *moved* if it was created in this stage. Invariant: every moved atom is outside T, and it is above every point of T and above every unmoved atom in the same cut of S. Let y be an unmoved atom at position k. Let s^+ be the least point of S above y, and let c be the set of the points of D below s^+ (all of D if there is no such point) without the moved atoms in the cut γ_k. By the invariant, c is a cut of D. Let y'' realise (f, c). Then y'' lies in γ_k, above all points of T and all unmoved atoms of γ_k, and below all moved atoms of γ_k. A partner of y at a position above k is moved, and it lies in γ_k or in a higher cut of S; so it is above y''. A partner of y at a position below k is unmoved, and it lies in γ_k or in a lower cut; so it is below y''. So (i) holds. The invariant holds again.
After stage 1 no atom is in T, and an atom at position k lies in γ_k above all points of T in γ_k. So the cut in T of an atom depends only on its position. In the stages 2 and 3 the point y'' is directly above y in D; this keeps the cut in T and the order of all atoms.

*Stage 2: neutral distances to T'.* Treat every atom once, with f(t) = ν(d(y, t)) for t in T'. The function f is a Katetov function: the triple of {t, x}, for x in S or A, comes from the triangle (y, t, x) by (n2); for x = y it is (2, ν(d(y, t)), d(y, t)), metric by (n3) and (n2); the triple of {t, t'} has two entries in {2, 3} and is metric by (n1). After this stage d(x, t) is 2 or 3 for every atom x and every t in T'.

*Stage 3: the distances M_k(t).* Treat every atom once, with f(t) = M_k(t) for t in T'. By Lemma (M) these values are 2 or 3. The function f is a Katetov function: the triple of {t, s} for s in S is metric because M_k(t) fits (k, t); the triples of {t, x} for an atom x, of {t, y} and of {t, t'} have two entries in {2, 3}, namely M_k(t) and d(x, t), or M_k(t) and d(y, t), or M_k(t) and M_k(t'); so they are metric by (n1).

After stage 3 an atom at position k has the distances σ_k to S, the distances M_k to T' and a cut in T that depends only on k. So all atoms at one position have the same type over T. The tuples of u are in Q. By Lemma 3.1 (e) all tuples of u lie in one G_T-orbit. ∎

**The program and this proof.** The command `stages` performs stage 1 in two steps (its stage 0 puts a twin directly above every atom, so that the atoms of v stay as points of T; its stage 1 is the move) and stage 2 in two steps (its stage 2 is max(d, 2), its stage 3 is min(d, 3)). Each of these steps is justified by the same arguments. Its stage 4 is stage 3 here. In the program all atoms at the other positions count as partners, and the order of the atoms follows the positions from the start.

### 3.4 Consequences

**Corollary 3.9 (the claim for U). PROVED.** For every d, every field F and every finite S: every G_S-invariant subspace W of the space of the S-increasing d-tuples of U satisfies W = W^. For S empty this is the claim of Conjecture 2.14. The length of Lin_F O is 2^d for every orbit O of d-tuples.

*Proof.* Theorem 3.6 gives the hypothesis of [T], Proposition 6.9 and of [T], Corollary 6.14; switches exist by Lemma 3.3. ∎

So the corrected statement R4 holds for U, and the proof does not use that U is a Ramsey structure. This is the same situation as for T1, T2, T3 in [G]. By [T], Lemma 6.5 every BLin_F(Q) is a simple module.

### 3.5 to 3.7, Sections 4 to 7

(This version of the file was saved in the middle of the work. The sections on the octagon, the broad tests, the answer to the question of the gap, the structure U_n, the check of [G] Lemma 4.1, the computations and the list of what I did not check follow in the next save. Results that are already computed: `gap1_metric octagon F` for F = 2, 3, q: v_8 is a combination of cogs inside each of two explicit windows with 13 points. `gap1_metric proof2 2 5 300000 all 1`: all 228502 structures with 5 points, all four orbits of pairs, 28716 instances with a balanced space that is not zero, all certified by the window of the proof, none not certified. `gap1_metric merge 20000 1` and `gap1_metric stages 20000 1`: no failure.)
