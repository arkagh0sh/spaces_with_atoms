# 03. Gap G1 (a normal form that allows merging): an example

This report belongs to the work on Conjecture 2.14 of `experiment.tex`.
[T] is `proof/01-technique.md`. [G] is `proof/02-gaps.md`. [R] is `proof/04-refutation-nonfree.md`. EV is the paper of Evans. The names MS(S, m), BLin_F(Q), Cog_F(Q), switch, duo orbit, twin pair, slice, partner are those of [T], Section 6, and of [G], Section 4.1.

**Status marks.** PROVED: this report gives a complete argument. CITED: the statement is at the place given. COMPUTED: with the command given. OPEN: not known to me.

**History.** Sections 1 to 3.4 were written in an earlier session that was stopped. In the session that finished the report I checked them again line by line. I found no error. I made one sentence more precise (Section 2: the reason why the merging fails for v_8 itself). Sections 3.5 to 7 are new or were checked from drafts of the earlier session.

---

## 0. Result

1. **The statement of G1 is correct, but it is the main step in another form** (Section 1). For a Ramsey structure with (H1), the conclusion of G1 holds for a vector v if and only if v is in Cog_F(Q) (Proposition 1.1). Parameters come for free (Proposition 1.2). So the content of the gap is a *construction*: a sequence of slice replacements that leads from v to a normal form (G1\*, Section 1.4).
2. **The test structure** (Section 2) is U, the generic metric space with the distances 1, 2, 3, 4 and a generic linear order. It is a Ramsey structure (CITED, confirmed in the source). It has (H1), (B), (D3), and (H2) for the lengths 1 and 2. It has no free amalgamation, and no distance can play the role of "unrelated" (Lemma 3.2). No theorem of YBK, HEX or [G] covers it.
3. **The gap is filled in this example. Theorem 3.6 (PROVED):** BLin_F(Q) = Cog_F(Q) for every finite S, every m, every G_S-orbit Q of U and every field F. So the claim of Conjecture 2.14 holds for U, for every d and every field (Corollary 3.9). The proof has the form of [G], Theorems 4.4 to 4.6: slice replacement ([G], Lemma 4.1), then merging ([G], Lemma 4.3). It does not use the Ramsey property.
4. **The normal form.** The distances 2 and 3 are *neutral* (Lemma 3.5): a triangle with two neutral sides is always metric, and a side of a metric triangle can be moved to the nearest neutral distance. Two rounds of slice replacements give every pair of atoms that are not partners a neutral distance that depends only on their positions. Then one point z\* merges all atoms at the last position. The single "unrelated" type of the papers is replaced by the two neutral distances.
5. **The form of HEX works as well** (Proposition 3.8, PROVED): for every finite T there is a sequence of slice replacements after which all tuples lie in one G_T-orbit. With the separating function S12 (CITED; this needs the Ramsey property) this gives the main step again.
6. **A structure whose age is not determined by three points** (Section 4): U_n, the same with no n points at pairwise distance 1; for n >= 4 the age is not determined by three points, so (D3) fails. Slice replacement holds with one more check in Step 2 of the proof of [G], Lemma 4.1 (Lemma 4.2), and the proof of Theorem 3.6 works with one more check for each new point (Theorem 4.3, PROVED). U_n is a Ramsey structure (CITED, Aranda et al.).
7. **Computations** (Section 6). The octagon vector v_8 is a combination of eight cogs inside each of two explicit windows with 13 points, over F_2, F_3 and Q; Proposition 3.10 gives the identity by hand, over every field. In the broad tests for d = 2 (Section 3.6) no instance is a counterexample. The general test of the crate leaves 3 of 240 instances on structures with 7 points undecided (a limit of the search); the windows that the proof of Theorem 3.6 builds certify all tested instances, also these 3, with no assumption. Two simulations of the two proofs on random data find no failure. A simulation is not a proof; the proofs are in Sections 3.2 and 3.3.
8. **What the example does not show** (Section 3.7). The proof needs neutral 2-types. Remark 3.11 states the general form: the proof works for every structure whose age is a strong amalgamation class of ordered sets with a symmetric colouring of the pairs, defined by its triangles, with a set of neutral colours. The generic metric spaces with the distances 1, ..., delta, delta >= 5, have no set of neutral distances in the sense of Lemma 3.5. They are Ramsey structures with (B) and (D3). They are the next test of G1. Structures with a relation of arity 3 are not touched (gap G2).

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
It is balanced. The merging normal form fails for v_8 itself: a point z\* for the merging at position 2 needs the distance 1 to all atoms at position 1, but the atoms c_0 and c_4 at position 1 have distance 4, so no point has distance 1 to both; the same holds for c_1 and c_5 at position 2 and the merging at position 1. No cog has all its points among the eight points (COMPUTED, Section 6.2). Section 3.5 treats this instance.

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

### 3.5 The octagon

**The two windows.** Window A has 13 points: c_0, ..., c_7, E_0, ..., E_3 and y. Its metric is the path metric of the graph with the edges {c_i, c_(i+1)}, {E_j, c_(2j-1)}, {E_j, c_(2j)}, {E_j, c_(2j+1)} and {y, E_j} (the indices of c modulo 8, the indices of E modulo 4). Its order is
  c_0 < c_2 < c_4 < c_6 < E_0 < E_1 < E_2 < E_3 < c_1 < c_3 < c_5 < c_7 < y.
Window B is the same without the edges {E_j, c_(2j)}. In both windows all distances are at most 4, and the eight points c_i carry the structure of the octagon (COMPUTED: the program asserts both facts). So both windows are finite substructures of U that contain the octagon.

**Results. COMPUTED** (Section 6.2), with the same output for F_2, F_3 and Q.
- The balanced vectors of Q_1 with support in the octagon have dimension 1. So they are the multiples of v_8.
- No combination of cogs other than 0 has all its points in the octagon.
- Window A: v_8 is a combination of translates of the four cogs (the distances of a_i and b_i are 1 or 2). It is not a combination of translates of the cog with the distances (2, 2) alone, and not of the cog with the distances (1, 1) alone.
- Window B: v_8 is a combination of translates of the cog with the distances (2, 2) alone.
- The general test of the crate gives the status "Evans". Its own windows (at most 12 more points) give no certificate. The explicit windows A and B give a certificate with 5 more points. So the instance (cog, octagon) is exact, with no assumption.

**Proposition 3.10 (the octagon by hand). PROVED.** In window A and in window B, with the index j modulo 4 and every field F,
  v_8 = sum over j of cog((c_(2j), c_(2j+1)), (E_j, c_(2j-1))) + sum over j of cog((E_j, c_(2j+1)), (E_(j+1), y)).
The eight pairs lie in duo orbits. In window A the pairs of the first sum have d(a_1, b_1) = 1 and d(a_2, b_2) = 2, and the pairs of the second sum have d(a_1, b_1) = d(a_2, b_2) = 2. In window B all eight pairs have d(a_1, b_1) = d(a_2, b_2) = 2.

*Proof. The proof computes the two sums and checks (t1) to (t3) of Lemma 3.3 (b).* In a path metric two points have the distance 1 if they are joined by an edge, and the distance 2 if they are not joined and have a common neighbour. Recall cog(a, b) = (a_1, a_2) - (b_1, a_2) - (a_1, b_2) + (b_1, b_2).
Write v_8 = sum over j of ((c_(2j), c_(2j+1)) - (c_(2j), c_(2j-1))). The first cog is
  A_j = (c_(2j), c_(2j+1)) - (E_j, c_(2j+1)) - (c_(2j), c_(2j-1)) + (E_j, c_(2j-1)).
So the sum of the A_j is v_8 - v', with v' = sum over j of ((E_j, c_(2j+1)) - (E_j, c_(2j-1))). The second cog is
  B_j = (E_j, c_(2j+1)) - (E_(j+1), c_(2j+1)) - (E_j, y) + (E_(j+1), y).
The terms with y cancel in the sum over j, and the sum of the terms (E_(j+1), c_(2j+1)) is the sum of the terms (E_j, c_(2j-1)). So the sum of the B_j is v'. The coefficients are integers, so the identity holds over every field.
The pair of A_j: both tuples are in Q_1, and the four points are distinct. d(c_(2j), E_j) is 1 in window A and 2 in window B (common neighbour c_(2j+1)); d(c_(2j+1), c_(2j-1)) = 2. E_j has the distance 1 to c_(2j+1) and to c_(2j-1), as c_(2j) has; c_(2j-1) has the distance 1 to c_(2j) and to E_j, as c_(2j+1) has. In the order of the four points, c_(2j) and E_j are neighbours, and c_(2j-1) and c_(2j+1) are neighbours.
The pair of B_j: d(E_j, E_(j+1)) = 2 (common neighbour y) and d(c_(2j+1), y) = 2 (common neighbour E_j). E_(j+1) has the distance 1 to c_(2j+1) and to y, as E_j has; y has the distance 1 to E_j and to E_(j+1), as c_(2j+1) has. In the order of the four points, E_j and E_(j+1) are neighbours, and c_(2j+1) and y are neighbours. ∎

**Which slice replacements lead from v_8 to 0.** The first sum is four slice replacements at position 1 ([G], Lemma 4.1): the atom c_(2j) is replaced by E_j. The partners of c_(2j) are c_(2j-1) and c_(2j+1); E_j has the distance 1 to both and lies below both; and (c_(2j), E_j) is a twin pair (Lemma 3.3 (a)). After these replacements the vector is v'. Its atoms E_0, ..., E_3 at position 1 have pairwise the distance 2. This is the normal distance N(1, 1) of Theorem 3.6. Now a point with the distance 1 to all of them exists: the point y. The second sum is the merging at position 2 ([G], Lemma 4.3 with z\* = y): each atom c_(2j+1) is replaced by y; its partners are E_j and E_(j+1); y has the distance 1 to both and lies above both; and (c_(2j+1), y) is a twin pair with the distance 2. After the merging the vector is 0.
This is the proof of Theorem 3.6 in the form of Remark 3.7, with the two rounds done in one step. The octagon allows this: one new point E_j can have the distance 1 to the partners of c_(2j) and the distance 2 to the other new points at once.

**Why window A needs cogs with both distances.** In window A the twin pair (c_(2j), E_j) has the distance 1, and the twin pairs (c_(2j+1), c_(2j-1)), (E_j, E_(j+1)) and (c_(2j+1), y) have the distance 2. So the cogs A_j are translates of the cog with the distances (1, 2), and the cogs B_j are translates of the cog with the distances (2, 2). By the computation, the cog with the distances (2, 2) alone, or the cog with the distances (1, 1) alone, does not give v_8 inside window A. In window B the point E_j has the distance 2 to c_(2j), and the cog with the distances (2, 2) is enough. So the need for both distances is a property of window A, not of U. This agrees with [T], Lemma 6.5: each single cog generates Cog_F(Q_1) as an invariant subspace, but possibly only with more points.

### 3.6 Broad tests

Three kinds of tests (COMPUTED, Sections 6.3 to 6.5).
- `run`: the general test of the crate (methods A, B, C of `README.md`) for every orbit Q of pairs and many structures S. The status "Certificate" needs no assumption. The status "Evans" uses the theorem of Evans and the Ramsey property of U (both CITED, Section 3.1). "Counterexample" is given only after a complete search. "Undecided" means that a limit of the search was reached.
- `proof2`: for every orbit Q_r of pairs (r = the distance) and every structure S, the window that the proof of Theorem 3.6 builds (in the form of Remark 3.7), and a certificate inside this window. It needs no assumption. The window contains S, the new points of round 1, the new points of round 2 (only for r = 1; for r >= 2 round 2 is not needed, because the triple (r, r, c) is metric for every c <= 4), the point z\*, and for r >= 2 one more point for each replacement and for the merging, at the distance 2 from all partners, so that each slice is a combination of cogs inside the window (as in Lemma 3.4). The generator is the one cog with the distances (2, 2), except for Q_1, where the four cogs are used (two partners of an atom can have the distance 1, and then a twin pair with the distance 1 is needed inside the window). The certificate is checked by linear algebra, so it is valid even where the window differs from the proof.
- Explicit instances of degree 3.

| command (d = 2) | field | instances | balanced space not zero | Certificate | Evans | Counterexample | Undecided |
|---|---|---|---|---|---|---|---|
| `run 2 F 5 300 all 1` | F_2 | 1200 | 33 | 1182 | 18 | 0 | 0 |
| `run 2 F 5 300 all 1` | F_3 | 1200 | 33 | 1182 | 18 | 0 | 0 |
| `run 2 F 7 60 graph 1` | F_2 | 240 | 58 | 226 | 11 | 0 | 3 |
| `run 2 F 7 60 graph 1` | F_3 (earlier session) | 240 | 58 | 226 | 11 | 0 | 3 |
| `run 2 F 7 60 uniform 1` | F_2 (earlier session) | 240 | 48 | 222 | 18 | 0 | 0 |
| `run 2 F 7 60 uniform 1` | F_3 | 240 | 48 | 222 | 18 | 0 | 0 |

| command (d = 2) | field | instances | balanced space not zero | certified by the window of the proof | not certified |
|---|---|---|---|---|---|
| `proof2 F 5 300000 all 1` (all 228502 structures with 5 points) | F_2 | 914008 | 28716 | 28716 | 0 |
| the same | F_3 | 914008 | 28716 | 28716 | 0 |
| `proof2 F 7 60 graph 1` (the structures of `run 2 F 7 60 graph 1`) | F_2 and F_3 | 240 | 58 | 58 | 0 |
| `proof2 F 8 2000 graph 1` (earlier session) | F_2 and F_3 | 8000 | 2975 | 2975 | 0 |
| `proof2 2 8 2000 uniform 4` (earlier session) | F_2 | 8000 | 2399 | 2399 | 0 |
| `proof2 2 10 400 graph 3` (earlier session) | F_2 | 1600 | 794 | 794 | 0 |
| `proof2 3 10 400 uniform 3` (earlier session) | F_3 | 1600 | 899 | 899 | 0 |
| `proof2 q 8 500 graph 2` (earlier session) | Q | 2000 | 746 | 746 | 0 |

**Summary.**
- No instance is a counterexample. So the tests give no evidence against R4.
- The three undecided instances of `run` lie in the orbit Q_4 of the pairs with the distance 4, on structures with 7 points (the first one: local dimension 5, certified dimension 2, 364135 joint types, above the limit 300000 of the search). The program `proof2` tests the same 60 structures (the same generator of random numbers with the same seed), and the window of the proof certifies all 58 instances with a balanced space that is not zero, also these three. So they are exact with no assumption.
- Every instance with a balanced space that is not zero is certified by the window of the proof. This is a test of the construction of Theorem 3.6 for m = 2 by exact linear algebra; it is not needed for the proof.

**Degree 3.** `run` with d = 3 on random structures with 6 or 8 points (624 instances in three runs) finds only balanced spaces 0: a balanced vector of degree 3 needs a structure with many coincidences of distances, and random structures of this size do not have them. So these runs test nothing. Two explicit instances (Section 6.5):
- `box3 F E`, E = 3 or 4: the alternating sum of the eight triples on x_i, x'_i (i = 1, 2, 3) with d(x_i, x'_i) = E and the distance 2 between different positions. The balanced space has dimension 1, no cog lies inside the six points, and a window with 9 points (one point w_i with the distance 2 to all points, between x_i and x'_i, for each i) certifies it over F_2 (status "Certificate"). By hand (PROVED): write a cog as the product of the differences a_i - b_i of its positions; then the vector is the product of the x_i - x'_i, and x_i - x'_i = (x_i - w_i) + (w_i - x'_i) gives it as the sum of eight cogs, whose pairs lie in duo orbits by Lemma 3.3 (b) (all distances 2, and b_i is the neighbour of a_i in the order of the points of the pair).
- `octagon3 F`: v_8 times the difference t - t' of two points with the distance 2 to the octagon and d(t, t') = 2 or 4, in the orbit of the triples with the distances (1, 2, 2). The balanced space in the ten points has dimension 1, no cog lies inside them, and a window with 16 points certifies it, over F_2, F_3 and Q.

### 3.7 The answer to the question of the gap

**Can the technique construct a normal form in U?** Yes, in two ways.
1. *The merging normal form* (NF-merge of Section 1.4; the stronger form of G1 in [G], Section 8). Theorem 3.6: after two rounds of slice replacements, two atoms that are not partners have the distance N(j, k) of their positions, which is 2 or 3. Then a point z\* with the hypotheses of [G], Lemma 4.3 exists. No separating function and no Ramsey property are needed.
2. *One orbit over T* (NF-orbit, and so the statement G1 with a vector u that is built by slice replacements). Proposition 3.8: after three stages, all atoms at one position have the same type over T. With S12 this gives the main step in the form of HEX.

No step of the technique stops in U. The steps that needed free amalgamation in the papers are replaced as follows.

| Step in the papers | In U |
|---|---|
| (FA1): a twin of z that is unrelated to z and to a set Y | a twin of z with the distance 2 to z and the distance ν(d(z, x)) to each x in Y (round 1); the common value N comes only in a second round |
| (FA2): the local test for one-point extensions | (D3) and the extension property, Lemma 3.1 (c), (d) |
| YBK: conflicts are removed one by one | two rounds over all atoms; no count of conflicts |
| HEX: twins that are free from T minus S | the distances M_k(t) = max(2, L_k(t)) to T minus S (stage 3) |
| HEX: the order (Lemma 4.3 of HEX) | the same (stage 1); for the merging the order needs no stage, because z\* is at the top of its cut of S |

**Remark 3.11 (the general form of the proof). PROVED.** Let C be a finite set of colours and let 𝒯 be a set of triples of colours that is closed under permutations. Let K_𝒯 be the class of all finite sets with a linear order and a symmetric colouring of the pairs of distinct points by C, such that the colours of every triangle form a triple in 𝒯. Assume that K_𝒯 has strong amalgamation. Assume that there are a set N of colours, a map ν from C to N and a colour e in N with:
(n1) every triple with two entries in N is in 𝒯;
(n2) if (a, b, c) is in 𝒯, then (ν(a), b, c) is in 𝒯;
(n3) (e, c, c) is in 𝒯 for every colour c.
Then the Fraïssé limit of K_𝒯 satisfies BLin_F(Q) = Cog_F(Q) for all finite S, all m and all Q. So it satisfies the claim of Conjecture 2.14 for every d and every field.

*Proof. The proof is the proof of Section 3 with "in 𝒯" for "metric" and with e for the distance 2.* I list the places. Lemma 3.1 (b) to (e) use only strong amalgamation and the fact that the class is defined by triangles. Theorem 3.6 uses only the direction "if" of Lemma 3.3 (a); its proof uses only (n3), with e in place of d(a_i, b_i). In Lemma 3.4 take the third point z also when x and y are twins; its triples are (e, c, c) and (e, e, c), which are in 𝒯 by (n3) and (n1). In the proof of Theorem 3.6 the distance 2 occurs as f(y) = 2, N(k, k) = 2 and f(z) = 2. Each check there uses (n1), (n2), (n3) and the facts (Q1), (Q2), (Q3), which say that the triangles of a tuple of Q with the points of S are in 𝒯; it uses no other property of the metric. [G], Lemmas 4.1 to 4.3 need (H1), (B) and (D3), which hold. ∎

Examples. (a) U: N = {2, 3}, e = 2. (b) The generic metric space with the distances 1, 2, 3 and a generic order: N = {2}, ν = 2, e = 2 (every triple (2, b, c) with b, c in {1, 2, 3} is metric). (c) A class with free amalgamation that is defined by forbidden triangles, with a colour 0 for "no relation" such that every triple with an entry 0 is in 𝒯: N = {0}, ν = 0, e = 0. Examples: the random graph and the generic K_3-free graph, with a generic order. These are covered by YBK. I did not check more examples.

**What the example does not show.**
- *Structures without neutral types.* For the distances 1, ..., δ with δ >= 5 there are no N and ν with (n1) and (n2) (PROVED): by (n1) the triple (n, n, δ) is metric for n in N, so 2n >= δ and n >= 3; by (n2) applied to the metric triple (1, 1, 1), the triple (ν(1), 1, 1) is metric, so ν(1) <= 2; but ν(1) is in N. The generic metric space with the distances 1, ..., δ and a generic order is a Ramsey structure with (B) and (D3) (Theorem 13 of the memoir covers every δ). There the merging can need more than two rounds: two atoms at the last position can have the distance 5; a twin pair has the distance at most 2 (the proof of Lemma 3.3 (b), direction "only if", works for every δ); so no point is a twin of both, and these atoms must first come closer. I expect that more rounds of the same kind work, but I did not prove it. This is the next test of G1. OPEN.
- *The role of the Ramsey property.* The proof for U does not use it. So U, like T1, T2, T3, does not show why R4 needs the Ramsey property, and it does not test R4 beyond the structures with neutral types.
- *Arity 3* (gap G2) and *chains of twin pairs* (gap G3). In U all relations are binary, and two points of one G_S-orbit are joined by a chain of at most two twin pairs (Lemma 3.4).

**What the simulations show** (Section 6.6). The command `merge` simulates the proof of Theorem 3.6, and the command `stages` simulates the proof of Proposition 3.8, on random data: a random set S with at most 3 points, 2 to 4 positions, and some atoms. Every new point of the proofs is added to a finite metric space, and the program stops with an error if a triangle is not metric, if a clique is forbidden and appears, or if the final normal form is not reached. In all runs there was no error. The simulations test the Katetov functions of the proofs and the final statements. They do not test [G], Lemma 4.1, the merging lemma or S12, and they do not replace the proofs. The command `proof2` is stronger for m = 2: it builds the window of the proof (Remark 3.7) and checks by linear algebra that every balanced vector is a combination of cogs inside this window.

---

## 4. A structure whose age is not determined by three points

In this section "Lemma 4.1" and "Lemma 4.2" are the lemmas of this section; the lemmas of [G] always carry the prefix [G].

**The structure U_n.** Let n >= 3. A *clique* is a set of points with pairwise distance 1. Let K^(n) be the class of the members of K that have no clique with n points, and let U_n be its Fraïssé limit. For n = 3 the condition is a condition on three points. For n >= 4 the age is not determined by three points: n points with pairwise distance 1 are not in K^(n), and all their triangles are. (COMPUTED for n = 4, Section 6.7: 2029 structures with 4 points are in the age, and 2030 structures with 4 points have all their triangles in the age.) So (D3) fails, [G], Lemma 4.1 does not apply as it stands, and U_n with n >= 4 is the "first uncovered case" of [G], Section 8.

A Katetov function f on a finite set X is *clique-free* if the points x of X with f(x) = 1 contain no clique with n - 1 points.

**Lemma 4.1 (facts on U_n). PROVED.**
(a) K^(n) has strong amalgamation. So U_n exists, it is homogeneous and it has (H1). It has (B).
(b) Let X be a finite set of points of U_n, f a Katetov function on X and c a cut of X. A point outside X realises (f, c) if and only if f is clique-free.
(c) Lemma 3.3 holds for U_n with "d(z, z') = 2" in (a) and "d(a_i, b_i) = 2" in (t1).
(d) BLin_F(R) = Cog_F(R) for every finite S and every G_S-orbit R of points.

*Proof. The proof repeats the proofs of Section 3.1 and checks in each step that no clique with n points appears.*
(a) In the amalgam of Lemma 3.1 (a) all new distances are at least 2. So every clique lies in B_1 or in B_2. Then use [R], Lemma 3.2 as in Lemma 3.1 (b).
(b) The structure on X and the new point is in K^(n) if and only if its triangles are metric and no clique with n points contains the new point. Such a clique is the new point with a clique of n - 1 points x with f(x) = 1. Then use [R], Lemma 3.2 (b).
(c) *If.* In the proof of Lemma 3.3 (b) the point b''_i realises a function f with f(a_i) = 2 and f(x) = d(a_i, x) for the other points x. A clique with n - 1 points at the distance 1 from the new point would not contain a_i, so it would be a clique with n points together with a_i. So f is clique-free, and the proof goes through. *Only if.* The proof of Lemma 3.3 (b) gives d(a_i, b''_i) <= 2 and (t2), (t3). It remains to exclude d(a_i, b''_i) = 1. Choose points e_1, ..., e_(n-2) one after the other: e_j realises the function with the value 1 at a_i, e_1, ..., e_(j-1) and the value min(4, 1 + d(a_i, x)) at the other points x of S and a. This function is a Katetov function (for two points, the two values differ by at most the distance of the points, and their sum is at least this distance), and it is clique-free, because the points with the value 1 form a clique with j <= n - 2 points. So a_i, e_1, ..., e_(n-2) form a clique. Put these points into D. Then b''_i has the distance 1 to all e_j, because π_i fixes them. If d(a_i, b''_i) = 1, then a_i, b''_i, e_1, ..., e_(n-2) is a clique with n points.
(d) As Lemma 3.4: the point z has the distance 2 to x and to y and the distances of x to S; this function is clique-free, because the points with the value 1 are the points s of S with d(x, s) = 1, and these points with x contain no clique with n points. Use z also if d(x, y) = 1. ∎

**Lemma 4.2 (slice replacement in U_n). PROVED.** The statement of [G], Lemma 4.1 holds for U_n, for every n >= 3.

*Proof. The proof is the proof of [G], Lemma 4.1 with one more check in Step 2.* (D3) is used only in Step 2, to show that the structure Y on C_0 and the new point \* is in the age. Every triangle of Y is isomorphic to a triangle of U_n, by the argument of [G]; so the distances of Y form a metric and the order of Y is linear. Suppose that Y has a clique N with n points. If \* is not in N, then N is a clique of U_n. If \* is in N and z is not, replace \* by z: the pair (\*, y) has the type of (z, y) for every y in C_0 other than z, so the result is a clique of U_n with n points. If \* and z are in N, then d(z, \*) = 1; but (z, \*) has the type of the twin pair (z, z'), and d(z, z') = 2 by Lemma 4.1 (c). Each case is a contradiction. So Y is in the age. The Steps 1, 3, 4, 5 do not use (D3). ∎

The same argument shows more: in [G], Lemma 4.1, (D3) can be replaced by the condition "a finite structure is in the age if and only if its substructures with at most three points are in the age and it contains no copy of a member of a family 𝓕, where no member of 𝓕 has two points whose pair has the type of a twin pair". I use it only for U_n.

**Theorem 4.3 (main step for U_n). PROVED.** Let n >= 3. For every finite S, every m >= 1, every G_S-orbit Q of S-increasing m-tuples of U_n and every field F: BLin_F(Q) = Cog_F(Q). So the claim of Conjecture 2.14 holds for U_n, for every d and every field. Proposition 3.8 holds for U_n as well.

*Proof. The proof is the proof of Theorem 3.6; in addition every new point needs a clique-free function.* The proofs of [G], Lemmas 4.2 and 4.3 use only [G], Lemma 4.1, switches and (H1), so they hold with Lemma 4.2. Every twin pair of the proof of Theorem 3.6 has the distance 2, so it is a twin pair in U_n by Lemma 4.1 (c). The case m = 1 is Lemma 4.1 (d). Lemma 3.5 and all checks of triangles do not change. It remains to show that each function f of the proof is clique-free (Lemma 4.1 (b)).
*One replacement.* The points with f = 1 lie in S or P, because f(y) = 2 and g has the values 2 and 3. On S and P the function f is the distance to y. So a clique with n - 1 points among them would be a clique with n points together with y.
*The point z\*.* The points with f = 1 are points of S and atoms at positions below m. Let N be a clique of such points. Two atoms of N are partners, because atoms that are not partners have the distance 2 or 3 after round 2; so they have different positions. Fix a tuple a of Q. Send every atom of N at position k to a_k, and fix the points of S. This map is injective on N. It preserves the distance 1: for two atoms because partners at the positions k, l have the distance q(k, l) = d(a_k, a_l); for an atom and a point s because σ_k(s) = d(a_k, s). The images have the distance 1 to a_m, because f(y) = q(k, m) and f(s) = σ_m(s). So the image of N with a_m is a clique of U_n, and N has at most n - 2 points. So f is clique-free.
*Proposition 3.8.* In stage 1 the function f is the distance to y except f(y) = 2. In the stages 2 and 3 the values at the points of T' are 2 or 3, so the points with f = 1 lie in S or A, where f is the distance to y. So f is clique-free in each step, by the argument of "one replacement". ∎

**The Ramsey property of U_n. CITED** from A. Aranda, D. Bradley-Williams, J. Hubička, M. Karamanlis, M. Kompatscher, M. Konečný, M. Pawliuk, *Ramsey expansions of metrically homogeneous graphs*, arXiv:1707.02612v7 (Section 3.1). For n = 3: Theorem 4.19 with the parameters (δ, K_1, K_2, C_0, C_1) = (4, 2, 4, 14, 13); by Definition 1.6 there, K_1 = 2 forbids exactly the triangle (1, 1, 1), and the other parameters forbid nothing. For n >= 4: Theorem 5.3 ("the class of free linear orderings of A^δ_(K_1,K_2,C_0,C_1) ∩ A^δ_S is Ramsey") with the parameters (4, 1, 4, 14, 13) and S = {the clique with n points}. A clique is a δ-Henson constraint (a (1, δ)-space, Section 3.2 there). I checked the conditions for these parameters: acceptable (Definition 3.1 there), case (III) of Theorem 3.2 there (C = 13 > 2δ + K_1, K_1 + 2K_2 >= 2δ - 1, 3K_2 >= 2δ, C' = C + 1), primitive (Definition 4.1 there: case (III), C_0, C_1 >= 2δ + 2, and the triangle (4, 4, 1) is allowed), and the conditions of Definition 3.2 and Theorem 3.3 there (C_1 > 2δ + 1; K_1 is not δ; C is not 2δ + 2; the constraint has at least 4 points and contains no forbidden triangle). I did not read the proofs. Theorem 4.3 does not use the Ramsey property.

**Computations for U_n** (Section 6.7): the tests of the age, the simulations `merge` and `stages` with a forbidden clique, and a broad test with the command `run`.

---

## 5. Check of [G], Lemmas 4.1, 4.2 and 4.3

Theorem 3.6 rests on these three lemmas. I checked their proofs line by line and found no error. Another agent checks [G], Section 4 independently, so I note only what each step needs.

**[G], Lemma 4.1 (slice replacement).**
- *Step 1.* The set Θ is one orbit of G_(S ∪ {z}): an element of G_S that maps one tuple of Q with z at position i to another one fixes z. For j different from i, a coefficient of del_j(w) is a coefficient of del_j(v) (the position of z in the tuple is fixed by j), so it is 0.
- *Step 2.* This is the only use of (D3). The cases (\* not in X; \* in X and z not in X; X = {z, \*, y}) cover all sets with at most three points. The third case uses (ii) for the set S ∪ {z, y}.
- *Step 3.* The map from B ∪ {\*} to B ∪ {z'} is an isomorphism by (i), the definition of Y, and the fact that a twin pair lies in one G_S-orbit of points. The embedding of Y that extends this map exists because Y is in the age and A is homogeneous ([R], Lemma 3.2 (b)).
- *Step 4.* First, b'' with z'' inserted is a switch of a with z inserted, over D': the maps σ_j preserve the types of all pairs, also of the pairs with z'', and ρ fixes the points b''_j. Second, the map that sends b''_j to b_j and z'' to z' preserves the types of pairs; here Step 3 is used for the entries of a and of b, which lie in h(C_0) and differ from z. The formula for the cog is the expansion of the alternating sum by the position i.
- *Step 5.* The support of w lies in the union of the supports of the cogs of Step 1, so the tuples I_z'(t) are mixed tuples and lie in Q.
- The lemma does not need that every atom has one position. "The type of a pair" includes the unary relations of its two points, so (B) covers structures with unary relations.

**[G], Lemma 4.2 (unique positions).** A switch x' of x over the set D of S and all atoms has the type of x over D minus {x}; x is not a partner of itself. So (i) holds, and (ii) holds because the pair is taken in a duo orbit. Each step lowers the sum over the atoms of (number of positions - 1).

**[G], Lemma 4.3 (merging).** After the first step z\* is an atom at position i. This is allowed in [G], Lemma 4.1: z\* is not a partner of z_l, because it occurs only at position i. The slice at z_l does not change in the earlier steps. At the end the only atom at position i is z\*, and del_i of a balanced vector is 0, so the vector is 0. The words "the hypotheses of Lemma 4.1 for every atom z" mean: (H1), (B), (D3), and MS(S ∪ {z}, m - 1) for the atoms z at position i.

---

## 6. Computations

All commands run in `/home/user/spaces_with_atoms/experiments/local-coefficients` after `cargo build --release --example gap1_metric`, as `RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gap1_metric ARGUMENTS`. The program is `examples/gap1_metric.rs`; I read the functions behind all commands that this report uses. The outputs of this session are in the scratch folder `agents/e1c`, the outputs of the earlier session in `agents/e1` (both under `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/`). Where a line says "earlier session", I did not run the command again.

What the program computes. The generators are the cogs of the pairs (a, b) of `twins`: b_i is directly above a_i, has the distance e_i in {1, 2} to a_i and the distances of a_i to all other points; these pairs lie in duo orbits by Lemma 3.3 (b). "Balanced vectors in S" is method A of the crate; "combinations of cogs with support in S" inside a window is method B (`window_trace`). A window is accepted only if `admits` holds (it is in the age), and `proof2` asserts that the certified space is contained in the balanced space; so equal dimensions give a certificate.

### 6.1 The age and (H2)

`check` (run in both sessions with the same lines; in this session it took 275 s, and the last line ends with "90.6 s"):
```
ordered metric space with distances 1..4
  structures with 0, 1, ... points: [1, 1, 4, 52, 2030]
  the same by a search through all tables: [1, 1, 4, 52, 2030]
  closed under substructures up to 4 points: true
  one-point amalgamation over bases with at most 3 points: amalgamation true, strong true
  structures with 4 points: 2030; structures with 4 points whose triangles are metric: 2030
  primitive on tuples of length 1: true (1 orbits, at most 9 orbitals, 0.0 s)
  primitive on tuples of length 2: true (4 orbits, at most 1267 orbitals, 91.0 s)
```
`primitive 2` (this session):
```
ordered metric space with distances 1..4 | primitive on tuples of length 2: true (4 orbits, at most 1267 orbitals, 82.6 s)
```
The test of primitivity is exact for the orbits of the given length (`README.md` of the crate). (H2) for the length 1 also follows from Lemma 3.4.

### 6.2 The octagon

`octagon 2`, `octagon 3`, `octagon q` (this session; the three outputs agree up to the field name and the times). Output of `octagon 3`:
```
F_3 | generators: the four cogs with distances 1 or 2 between a_i and b_i | S = the octagon | balanced vectors in S: dimension 1 | v_8 balanced: true | combinations of cogs inside S: dimension 0
  window with 13 points (E_0, ..., E_3 and y): combinations of cogs with support in S: dimension 1 | v_8 is such a combination: true
  second window with 13 points (E'_i has the distance 2 to c_(2i)): combinations of cogs with support in S: dimension 1 | v_8 is such a combination: true
  test of the instance (cog, S): local 1 | certified 0 (windows with at most 12 more points) | omega Some(1) | joint types 24868 | status Evans | 22.0 s
F_3 | generators: one cog, with distance 2 between a_i and b_i | ... | combinations of cogs inside S: dimension 0
  window with 13 points (E_0, ..., E_3 and y): combinations of cogs with support in S: dimension 0 | v_8 is such a combination: false
  second window with 13 points (E'_i has the distance 2 to c_(2i)): combinations of cogs with support in S: dimension 1 | v_8 is such a combination: true
  test of the instance (cog, S): local 1 | certified 0 (windows with at most 12 more points) | omega Some(1) | joint types 21462 | status Evans | 17.0 s
F_3 | generators: one cog, with distance 1 between a_i and b_i | ... | combinations of cogs inside S: dimension 0
  window with 13 points (E_0, ..., E_3 and y): combinations of cogs with support in S: dimension 0 | v_8 is such a combination: false
  second window with 13 points (E'_i has the distance 2 to c_(2i)): combinations of cogs with support in S: dimension 0 | v_8 is such a combination: false
```
(The first word of each line, the name of the structure, is left out.) "Window with 13 points" is window A, "second window" is window B of Section 3.5.

### 6.3 The command `run` (d = 2)

Totals (the tables per orbit are in the output files):
```
run 2 2 5 300 all 1:     total: instances 1200 | balanced space not zero 33 | certificate 1182 | Evans 18 | counterexample 0 | undecided 0
run 2 3 5 300 all 1:     total: instances 1200 | balanced space not zero 33 | certificate 1182 | Evans 18 | counterexample 0 | undecided 0
run 2 2 7 60 graph 1:    total: instances 240 | balanced space not zero 58 | certificate 226 | Evans 11 | counterexample 0 | undecided 3
run 2 3 7 60 graph 1:    total: instances 240 | balanced space not zero 58 | certificate 226 | Evans 11 | counterexample 0 | undecided 3   (earlier session)
run 2 2 7 60 uniform 1:  total: instances 240 | balanced space not zero 48 | certificate 222 | Evans 18 | counterexample 0 | undecided 0   (earlier session)
run 2 3 7 60 uniform 1:  total: instances 240 | balanced space not zero 48 | certificate 222 | Evans 18 | counterexample 0 | undecided 0
```
The undecided instances (all in the orbit with the distance 4):
```
| [[4]] | 60 | 14 | 9 | 46 | 11 | 0 | 3 | 183.4 |
  first instance that is not exact or not decided: undecided: S = [[1], [4, 4], [4, 4, 1], [4, 4, 4, 4], [1, 2, 4, 4, 4], [4, 4, 2, 1, 4, 4]]; local 5 certified 2 omega Some(4) joint types 364135
```

### 6.4 The command `proof2` (d = 2)

```
proof2 2 5 300000 all 1:  total: instances 914008 | balanced space not zero 28716 | certificate by the window of the proof 28716 | not certified 0
proof2 3 5 300000 all 1:  total: instances 914008 | balanced space not zero 28716 | certificate by the window of the proof 28716 | not certified 0
proof2 2 7 60 graph 1:    total: instances 240 | balanced space not zero 58 | certificate by the window of the proof 58 | not certified 0
proof2 3 7 60 graph 1:    total: instances 240 | balanced space not zero 58 | certificate by the window of the proof 58 | not certified 0
proof2 2 8 2000 graph 1:  total: instances 8000 | balanced space not zero 2975 | certificate by the window of the proof 2975 | not certified 0   (earlier session)
proof2 3 8 2000 graph 1:  total: instances 8000 | balanced space not zero 2975 | certificate by the window of the proof 2975 | not certified 0   (earlier session)
proof2 2 8 2000 uniform 4: total: instances 8000 | balanced space not zero 2399 | certificate by the window of the proof 2399 | not certified 0  (earlier session)
proof2 2 10 400 graph 3:  total: instances 1600 | balanced space not zero 794 | certificate by the window of the proof 794 | not certified 0   (earlier session)
proof2 3 10 400 uniform 3: total: instances 1600 | balanced space not zero 899 | certificate by the window of the proof 899 | not certified 0   (earlier session)
proof2 q 8 500 graph 2:   total: instances 2000 | balanced space not zero 746 | certificate by the window of the proof 746 | not certified 0   (earlier session)
```
In `proof2 2 7 60 graph 1` the row of the orbit with the distance 4 is `| 4 | 60 | 14 | 9 | 14 | 0 | 21 | 0.0 |`: all 14 instances with a balanced space that is not zero are certified, among them the three undecided instances of Section 6.3.

### 6.5 Degree 3

`box3 2 3` and `box3 2 4` (this session):
```
F_2 | d = 3 | orbit Q: distances (2, 2, 2) | generator: the one cog with distance 2 between a_i and b_i | S: x_i, x'_i with distance 3, i = 1, 2, 3 | balanced vectors in S: dimension 1 | combinations of cogs inside S: dimension 0 | window with 9 points: combinations of cogs with support in S: dimension 1
  test of the instance (cog, S): local 1 | certified 1 (windows with at most 8 more points) | omega None | joint types 0 | status Certificate | 0.0 s
```
(The output for the distance 4 is the same with "distance 4".)
`octagon3 2`, `octagon3 3`, `octagon3 q` (this session), for example over Q:
```
Q | d = 3 | orbit Q: distances (1, 2, 2) | generator: the one cog with distance 2 between a_i and b_i | S = the octagon with t and t', distance of t and t': 2 | balanced vectors in S: dimension 1 | combinations of cogs inside S: dimension 0 | window with 16 points: combinations of cogs with support in S: dimension 1
Q | d = 3 | orbit Q: distances (1, 2, 2) | generator: the one cog with distance 2 between a_i and b_i | S = the octagon with t and t', distance of t and t': 4 | balanced vectors in S: dimension 1 | combinations of cogs inside S: dimension 0 | window with 16 points: combinations of cogs with support in S: dimension 1
```
`run 3 2 6 4 graph 1` and `run 3 3 6 4 graph 1` (earlier session): `total: instances 208 | balanced space not zero 0 | certificate 208 | Evans 0 | counterexample 0 | undecided 0`.
`run 3 2 8 2 uniform 1` (this session): `total: instances 104 | balanced space not zero 0 | certificate 104 | Evans 0 | counterexample 0 | undecided 0`.
`run 3 2 8 6 graph 1` (this session): `total: instances 312 | balanced space not zero 0 | certificate 312 | Evans 0 | counterexample 0 | undecided 0`.

### 6.6 Simulations

```
merge 20000 1:     rounds 1 and 2 and the point z* | clique None | trials 20000 | new points 403578 | every new point gave a metric space of the age | after round 2 all atoms that are not partners had the distances of the normal form: true | the point z* existed: true
stages 20000 1:    stages 0 to 4 | clique None | trials 20000 | new points 901800 | every new point gave a metric space of the age | at the end all atoms at one position had the same type over T: true
```
The program panics at the first failure, so these lines mean that no failure occurred.

### 6.7 The structures U_n

`check 4` (earlier session; the test of primitivity of length 2 did not finish in 300 s):
```
ordered metric space with distances 1..4, no 4 points at distance 1
  structures with 0, 1, ... points: [1, 1, 4, 52, 2029]
  the same by a search through all tables: [1, 1, 4, 52, 2029]
  closed under substructures up to 4 points: true
  one-point amalgamation over bases with at most 3 points: amalgamation true, strong true
  structures with 4 points: 2029; structures with 4 points whose triangles are metric: 2030
  primitive on tuples of length 1: true (1 orbits, at most 9 orbitals, 0.0 s)
```
`check 3` gives the same lines with the numbers [1, 1, 4, 51, 1951] (earlier session).
Simulations with a forbidden clique (this session):
```
merge 20000 1 4:   rounds 1 and 2 and the point z* | clique Some(4) | trials 20000 | new points 403188 | every new point gave a metric space of the age | ... true | the point z* existed: true
merge 20000 2 3:   rounds 1 and 2 and the point z* | clique Some(3) | trials 20000 | new points 403566 | every new point gave a metric space of the age | ... true | the point z* existed: true
stages 20000 1 4:  stages 0 to 4 | clique Some(4) | trials 20000 | new points 899895 | every new point gave a metric space of the age | at the end all atoms at one position had the same type over T: true
```
`check 4` in this session gives the same lines and again stops (exit 124) during the test of primitivity of length 2.
`run 2 2 7 40 graph 1 0 4` (U_4; both sessions, the same totals):
```
| [[4]] | 40 | 9 | 9 | 31 | 7 | 0 | 2 | 112.7 |
  first instance that is not exact or not decided: undecided: S = [[1], [4, 4], [4, 4, 1], [4, 4, 4, 4], [1, 2, 4, 4, 4], [4, 4, 2, 1, 4, 4]]; local 5 certified 1 omega Some(4) joint types 331175
total: instances 160 | balanced space not zero 37 | certificate 140 | Evans 18 | counterexample 0 | undecided 2
```
No counterexample. The two undecided instances are not certified by a window (the command `proof2` does not treat U_n); they are covered by Theorem 4.3. The status "Evans" for U_4 rests on the Ramsey property of U_4 (CITED, Section 4).

---

## 7. What I did not check

- The library of the crate (`local_side`, `window_trace`, `run_instance`, `primitive_on_tuples`). I read the example program `gap1_metric.rs`, not the files under `src/`. The computations are tests; no proof of this report depends on them.
- The proofs of the cited Ramsey theorems (Nešetřil; Nguyen Van Thé, Theorem 13; Aranda et al., Theorems 4.19 and 5.3). I read their statements and checked that the parameters fit. The earlier session found the two arXiv papers by a web search and saved copies; in this session I read the statements again in these copies (the memoir, p. 48; Aranda et al., Definitions 1.6, 3.1, 3.2, 4.1, Theorems 3.2, 3.3, 4.19, 5.3) and did not search again. The main results (Theorem 3.6, Corollary 3.9, Proposition 3.10, Theorem 4.3) do not use them.
- EV, Corollary 1.5 and Theorem 2.8 (S12). They are used only in Proposition 1.1, Lemma 1.4, the second proof (Proposition 3.8 with Lemma 1.4), and the status "Evans" of the program.
- [G], Lemma 1.1 (switches under (H1)) and the criterion of [G], Section 1.2, and [T], Section 6. I used them as stated. [G], Lemmas 4.1 to 4.3 I checked (Section 5).
- (H2) for U with lengths at least 3. It is not needed: Theorem 3.6 gives the claim for every d, and by Corollary 1.3 the claim implies MS(S, 1), which gives the primitivity of G_S on orbits of points; I did not derive (H2) for longer tuples from it.
- (H2) of length 2 for U_n (the test did not finish in the time limit). It is not needed for Theorem 4.3.
- Whether U is a free amalgamation structure in some other language with the same automorphism group.
- The structures with the distances 1, ..., δ, δ >= 5 (Section 3.7): OPEN.
- Lemma 3.3 (b) is proved for pairs (a, b) with 2m distinct entries; pairs with common entries do not occur in duo orbits, and I did not treat them.
