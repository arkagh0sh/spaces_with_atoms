# 03. Example for gap G2: slice replacement beyond arity 2

This report belongs to the work on Conjecture 2.14 of `experiment.tex`.
It examines the gap G2 of `proof/02-gaps.md`, Section 8.

- [T] is `proof/01-technique.md`. [G] is `proof/02-gaps.md`. [R] is `proof/04-refutation-nonfree.md`.
- YBK, HEX and EV are the three papers of [T].
- The program of this report is `experiments/local-coefficients/examples/gap2_slice.rs`.

**Status marks.** PROVED: this report gives a complete argument. CITED: the statement is in a paper or in a report, at the place given. COMPUTED: checked with the command given in Section 5. OPEN: not known to me.
A "remark" or a "reason" is not a proof.

---

## 0. Result

1. **The gap is not stated correctly.** G2 has the hypotheses "the setting and (H1)". With these hypotheses it is false. Proposition 1.1: in the structure A_4 of [G] (separation relation with a linear order; arity 4; not a Ramsey structure), with m = 2 and S empty, all hypotheses of G2 hold and v - v' is an odd square, which is not a combination of cogs. PROVED, with [G], Proposition 5.4 (a) and [R], Lemma 4.2 CITED.
2. **The half of the gap on "ages that are not determined by three points" is closed.** Lemma 4.1 of [G] holds for every structure with relations of arity at most 2. The hypothesis (D3) is not needed (Corollary 2.5). PROVED.
3. **A general lemma for every arity (new).** A *twin type* of z is a consistent choice of a twin of z over every finite set (Definition 2.1). Theorem 2.4: if a twin type q of z is invariant under the stabiliser of S and z, then slice replacement holds for every twin z' that realises q over S, P and z. The proof needs no amalgam of three pieces. PROVED.
   Such twin types exist for every Ramsey structure (Lemma 2.2 (b); extreme amenability, CITED from EV), for every structure with relations of arity at most 2 (every twin type is invariant), and by an explicit formula for the structures of HEX.
4. **The test case.** In the random ordered 3-uniform hypergraph, with a twin z' that is not free from z, the statement of G2 holds (Proposition 3.4, PROVED; COMPUTED for the two examples and for all squares on four points, Sections 5.1 and 5.3). But the proof of [G], Lemma 4.1 cannot give it: if the part of the slice on some orbit of G_(S u {z, z'}) is not balanced, then v - v' is not a combination of cogs with the atoms z, z' at position i (Lemma 1.2, PROVED). In the two examples this is the case, because the partners p_0 and p_1 have different types over (z, z') (PROVED: Propositions 3.2 (b) and 3.3 (b); COMPUTED for d = 2 in Section 5.1; for d = 3 the program compares the types over {q_0, q_1, z, z'} only). The vector v - v' is a sum of cogs that use a third point z_1 at position i. This happens already for d = 2, which is a smaller test case than the case d = 3 of the gap list. Sections 3.2 and 3.3 give both cases with all vectors.
5. **A better test case.** The random 3-uniform hypergraph with two generic linear orders has arity 3, is a Ramsey structure (CITED: Bodirsky), has no free amalgamation, and is not covered by HEX or by [G], Lemma 4.1. The statement of G2 holds there for every twin z' (Proposition 3.4, PROVED). COMPUTED for the two examples and for all squares on four points with hypothesis (i) (Sections 5.2 and 5.3). The hypothesis (H2) for this structure is COMPUTED for tuples of length 1 only (Section 5.4); no statement of this report about this structure uses (H2).
6. **What remains of the gap.** For a twin z' that the proof can choose, G2 is closed for all structures of the corrected statement R4 (Ramsey, (H1)). This gives the lemma on unique positions ([G], Lemma 4.2) in every arity (Corollary 2.6). For a prescribed twin z', G2 follows from a chain of generic twins from z to z' (Corollary 2.7). The existence of such chains is the gap G3 of [G], with "twin pair" replaced by "generic twin pair". It cannot follow from (H1) alone (A_4). It is OPEN for Ramsey structures in general.

**Outcome for the workflow:** the statement of the gap holds in the example, and the reason is a general lemma. No counterexample to the corrected statement R4 was found.

**Completion of the report (second agent).** The first agent stopped before Section 5 was written. A second agent built the program, added the missing computations, ran all commands again with the final program, and wrote Section 5. The results:
- No output contradicts a claim of the report. The outcome does not change.
- Every claim with the mark COMPUTED now has a command and output lines in Section 5. Section 5.5 lists the claims and the computations.
- Proposition 3.2 (d) had no computation for the claim "v and v' are not cogs". The program prints it now. The structure X of Section 3.2 contains no cog at all, so (d) holds over every field.
- Item 4 above was not exact. It said: "if the partners of z do not all have the same type over (z, z')". Lemma 1.2 needs more: the part of the slice on some orbit of G_(S u {z, z'}) is not balanced. The item now states the lemma. In the two examples both conditions hold.
- Item 5 above now says that the squares are those with the hypothesis (i), and that (H2) for the hypergraph with two orders is computed for tuples of length 1 only. The tests for length 2 did not end within the time limit.
- Two facts are new in Section 5.3. For squares on four points, the necessary condition of Lemma 1.2 is also sufficient. In the hypergraph with two orders, every balanced vector with atoms in four points is a combination of cogs, over Q, F_2 and F_3 (a test of the main step for this structure, which stays OPEN).
- Corollary 2.9 now stands after Remark 2.8, so that the numbers are in order. No text of a statement or of a proof changed, except items 4 and 5 of this section, the sentence on (d) in the proof of Proposition 3.2, and two new items in Section 6.
- The second agent read the proofs of Proposition 1.1, Lemma 1.2, Lemma 2.2, Lemma 2.3, Theorem 2.4, Corollaries 2.5 to 2.7, Lemma 3.1 and Proposition 3.4 once and found no error. This is not an independent check.

**Rerun of the computations (third agent, 2026-11-29).** I built the program as it is in the repository (commit adae9bb) and ran again every command of Sections 5.1 to 5.4 that ended, with the prefix `RAYON_NUM_THREADS=2 timeout 300`, for the fields Q, F_2 and F_3. Every command ended with exit status 0. The output lines are those of Section 5, except the running times in the lines "cog types of Q" (for example 6.5 s in place of 5.8 s). I did not run again the two commands of Section 5.4 that did not end. One change: item 4 cited a computation for "p_0 and p_1 have different types over (z, z')" in both examples. The program checks this for d = 2 only. For d = 3 it compares the types over {q_0, q_1, z, z'}. The fact for d = 3 is the direct check in the proof of Proposition 3.3 (b). Item 4 now says this. The outcome does not change.

---

## 1. The statement of the gap

### 1.1 Notation

The setting is that of [G], Section 4.1, without (B) and (D3).
A is a countable homogeneous structure with finitely many relations. One relation is a linear order `<`. G = Aut(A). For a finite set X, G_X is the pointwise stabiliser of X.
For tuples x, y and a finite set X, I write x ≅_X y if some element of G_X maps x to y. Since A is homogeneous, this holds if and only if the map that fixes X and sends x to y is an isomorphism of induced substructures. I say: *y has the type of x over X*.

S is a finite set. Q is a G_S-orbit of S-increasing m-tuples, m >= 2. Switches, duo orbits, cogs and Cog_F(Q) are those of [T], Definitions 6.1 and 6.2. BLin_F(Q) is the space of the balanced vectors of Q.
A *twin pair over S* is a pair (z, z') that lies in a duo orbit of the G_S-orbit of the 1-tuple z.

Fix a position i. For a point z outside S, Θ_z = { del_i(a) : a in Q, a_i = z }. This is one G_(S u {z})-orbit of (S u {z})-increasing (m - 1)-tuples ([G], Section 4.1). For a tuple t, I_z(t) is t with z inserted at position i. For a vector w on (m - 1)-tuples, I_z(w) is the sum of w(t) I_z(t).
For v in BLin_F(Q) and an atom z of v at position i: the *slice* is the vector w on Θ_z with w(t) = v(I_z(t)); it is balanced ([G], Lemma 4.1, Step 1). The *partners* P are the atoms of w. The point z is not in P.
MS(S', m') is the statement: BLin_F(Q') = Cog_F(Q') for every G_S'-orbit Q' of S'-increasing m'-tuples. In MS(S u {z}, m - 1) the cogs are those of duo orbits with respect to G_(S u {z}).

### 1.2 The statement, as given

> **G2 ([G], Section 8).** Let A satisfy the setting and (H1). Assume MS(S u {z}, m - 1). Let v, z, i, w, P be as above, and let z' satisfy:
> (i) z' has the type of z over S u P (as a tuple, not only pair by pair);
> (ii) (z, z') is a twin pair over S.
> Then v - v' is in Cog_F(Q), where v' = v - I_z(w) + I_z'(w).

Three remarks make the statement precise. All are PROVED by the lines given.

- (i) includes that z' is outside S u P. By (ii), z' is different from z.
- By (i), I_z'(t) is in Q for every tuple t of w. The vector v' is balanced: del_j commutes with the insertion for j different from i, and del_i(I_z(w)) = w = del_i(I_z'(w)).
- v - v' = I_z(w) - I_z'(w). So the conclusion depends only on w, z and z'. I write **SR(w; z, z')** for the statement "I_z(w) - I_z'(w) is in Cog_F(Q)".

### 1.3 Where the technique needs the statement

In [G], Section 4, slice replacement is used in three places.

1. *Unique positions* ([G], Lemma 4.2; HEX Lemma 4.3, Stage 1; YBK Theorem E.6). The twin z' is a new point. The proof can choose it.
2. *Normal forms* (the sorting stages of [G], Theorems 4.4 to 4.6; HEX Lemma 4.3, Stage 2). The twin is a new point at a place that the proof prescribes.
3. *Merging* ([G], Lemma 4.3; YBK Claim E.4). One point z* is the twin of several atoms.

So the technique needs G2 in two forms: for a twin that the proof can choose (place 1), and for a twin with prescribed relations to S, to P and to z (places 2 and 3). G2 as stated covers both. The statement is needed.

### 1.4 The statement is false as stated

A_1 = (A; C, <) is the first counterexample of [R]: C is a circular order. A_4 = (A; Sep, <) is the structure of [G], Proposition 5.4: Sep(x, y, u, w) holds if the four points are distinct and exactly one of C(x, u, y), C(x, w, y) holds.

**Facts on A_4.**
- (F1) (CITED: [G], Proposition 5.4 (a). I read the proof; it is complete.) A_4 is homogeneous and satisfies the setting and (H1). Every automorphism of A_4 maps C to C or to C^rev, where C^rev(x, y, u) = C(u, y, x). Some automorphism rho of A_4 maps C to C^rev.
- (F2) (CITED: [R], Lemma 4.2.) For distinct x, y, u exactly one of C(x, y, u), C(x, u, y) holds. If L is a cut of C and s(x, y) = [x L y], then [C(x, y, u)] = s(x, y) + s(y, u) - s(x, u).
- (F3) (PROVED) An automorphism g of A_4 that fixes three points maps C to C. *Proof.* Let x, y, u be the points, named so that C(x, y, u). If g maps C to C^rev, then C^rev(x, y, u) holds. This is C(u, y, x), which is C(x, u, y). This contradicts (F2). ∎
- (F4) (PROVED) Aut(A_4) has one orbit of increasing pairs and one orbit of increasing triples. *Proof.* A_1 is homogeneous. Its structures on two points x < y are all isomorphic. Its structures on three points x < y < u have two isomorphism types: C(x, y, u) or C(x, u, y). The automorphism rho preserves `<` and maps a triple of the first type to a triple of the second type. ∎

For points a < a' < b < b' let sq(a, a'; b, b') = (a, b) - (a, b') - (a', b) + (a', b').

**Proposition 1.1 (G2 fails for A_4). PROVED, with (F1) and (F2) CITED.**
Let A = A_4, F any field, S empty, m = 2, Q = binom(A, 2), i = 2. There are a vector v in BLin_F(Q), an atom z of v at position 2 with partners P, and a point z' such that:
(a) MS({z}, 1) holds;
(b) z' has the type of z over P, and (z, z') is a twin pair over the empty set;
(c) v - v' is not in Cog_F(Q).

*Proof. The proof gives a linear function psi that is zero on every cog of A_4 and not zero on v - v'.*

*Step 1: the function psi.* Fix a cut L of C on A ([R], Lemma 4.3 and Corollary 4.4). Let psi be the linear function on Lin_F Q with psi(x, y) = [x L y]. Let a < a' < b < b'. By (F2) for (a, a', b) and for (a, a', b'): s(a, b) - s(a', b) = s(a, a') - [C(a, a', b)] and s(a, b') - s(a', b') = s(a, a') - [C(a, a', b')]. So

    psi(sq(a, a'; b, b')) = [C(a, a', b')] - [C(a, a', b)].

Call the square *even* if C(a, a', b) holds if and only if C(a, a', b') holds, and *odd* otherwise. Then psi is 0 on an even square and 1 or -1 on an odd square.
An automorphism g of A_4 maps even squares to even squares: if g maps C to C^rev, then C(g x, g y, g u) holds if and only if C(x, y, u) does not hold (by (F2)), for all three points of each triple.

*Step 2: every cog of A_4 is an even square, up to the sign.* Let (a, b) lie in a duo orbit of Q. Its mixed tuples are increasing pairs. So the points a_1, b_1 are below the points a_2, b_2, and cog(a, b) is sq(x, x'; y, y') or its negative, where x < x' are the points a_1, b_1 and y < y' are the points a_2, b_2.
Let D be the set {a_1, a_2} with three more points. By the definition of a duo orbit there is a switch (b''; pi) of a over D such that (a, b'') lies in the orbit of (a, b). The automorphism pi_2 fixes the points of D other than a_2, so it fixes three points. By (F3) it preserves C. It fixes a_1 and b''_1 and maps a_2 to b''_2. So C(a_1, b''_1, a_2) holds if and only if C(a_1, b''_1, b''_2) holds. By (F2) the same holds with a_1 and b''_1 exchanged. So the square of (a, b'') is even. By Step 1 the square of (a, b) is even.

*Step 3: the vectors.* Take points p < p' < e_1 < e_2 < y of A such that C on them is the circular order of the cyclic sequence (p, e_1, p', e_2, y). (This structure is in the age of A_1.) Then C(p, e_1, p') holds, so C(p, p', e_1) fails, and C(p, p', e_2) holds. So sq(p, p'; e_1, e_2) is odd.
By (H1) and [T], Lemma 6.11 (i) and (ii), the orbit of points has a duo orbit. By (F4) it is the orbit of the pairs (x, x') with x < x', or the orbit of the pairs with x' < x. In the first case put z = e_1 and z' = e_2. In the second case put z = e_2 and z' = e_1. Then (z, z') is a twin pair over the empty set.
Put v = (p, z) - (p', z) - (p, y) + (p', y). It is balanced. The slice at z is w = p - p', and P = {p, p'}. The structure of A_4 on three points is their order. So z' has the type of z over P. This is (b).
v' = (p, z') - (p', z') - (p, y) + (p', y), and v - v' is sq(p, p'; e_1, e_2) or its negative. So psi(v - v') is 1 or -1, which is not 0 in F. By Step 2, psi is zero on Cog_F(Q). This is (c).

*Step 4: MS({z}, 1).* The G_z-orbits of points are the set of the points below z and the set of the points above z, by (F4) for pairs. Let Θ be one of them. By (F4) for triples, G_z has one orbit of pairs (x, x') in Θ with x < x'. By (H1) and [T], Lemma 6.11, Θ has a duo orbit with respect to G_z. So it is the orbit of the increasing pairs or the orbit of the decreasing pairs. In both cases every difference x - x' of two points of Θ is a cog or the negative of a cog. These differences span BLin_F(Θ). This is (a). ∎

**Consequences.**
- G2 needs more hypotheses than (H1). A_4 is not a Ramsey structure ([G], Section 7), and it is not primitive on tuples of length 3 ([G], Proposition 5.4 (e)).
- In A_4 the hypothesis (i) says nothing about the relation Sep(p, p', z, z'), which has arity 4. In general, (i) and (ii) do not control the relations that hold on z, z' and one or more partners together.
- I do not know a structure with relations of arity at most 3 and (H1) for which G2 fails. OPEN. In A_1 and in A_3 every twin z' with (i) is a generic twin in the sense of Section 2 (Remark 2.8), so G2 holds there by Theorem 2.4.

### 1.5 What the proof of [G], Lemma 4.1 produces

The proof of [G], Lemma 4.1 writes v - v' as a combination of cogs of pairs (I_z(a), I_z'(b)). The atoms of these cogs at position i are z and z'. The next lemma gives a necessary condition for this.

**Lemma 1.2 (necessary condition). PROVED.** Let w be a vector on Θ_z and let z' be a point such that I_z'(t) is in Q for every tuple t of w. Suppose that

    I_z(w) - I_z'(w) = sum over r of alpha_r cog(a^r, b^r),

where every (a^r, b^r) lies in a duo orbit of Q and the entries of a^r and b^r at position i are z and z', in some order. Then for every G_(S u {z, z'})-orbit Ξ of (m - 1)-tuples, the restriction of w to Ξ is balanced.

*Proof. The proof compares the parts of both sides on the tuples with entry z at position i.* Exchanging the entries of a^r and b^r at position i changes the sign of the formal alternating sum cog(a^r, b^r). So we can assume that a^r has the entry z and b^r has the entry z' at position i. Let c^r = del_i(a^r) and e^r = del_i(b^r). The pair (a^r, b^r) is a switch of a^r over S u a^r (move a switch of the duo orbit by an element of G_S that fixes a^r). For a position j different from i, its automorphism pi_j fixes S, z and z'. So all mixed tuples of (c^r, e^r) lie in one G_(S u {z, z'})-orbit Ξ_r. The part of cog(a^r, b^r) on the tuples with entry z at position i is I_z(k_r), where k_r is the alternating sum of the mixed tuples of (c^r, e^r). The vector k_r is balanced (the argument of D4 of [T] is formal). The part of the left side on these tuples is I_z(w). So w is the sum of the vectors alpha_r k_r. Its restriction to Ξ is the sum over the r with Ξ_r = Ξ, which is balanced. ∎

So the proof of [G], Lemma 4.1 can work only if every part of the slice on one G_(S u {z, z'})-orbit is balanced. For relations of arity at most 2 this is no condition: by (i), the type of a tuple of P over S, z, z' is determined by its type over S and z (Section 2.3). For arity 3 it can fail: Section 3.2.

### 1.6 The gap, restated

> **G2a (twins that the proof can choose). PROVED: Theorem 2.4.** Let A satisfy the setting. Let q be a twin type of z that is invariant under G_(S u {z}) (Definition 2.1). Assume MS(S u {z}, m - 1). Then v - v' is in Cog_F(Q) for every z' in q(S u P u {z}).
> Invariant twin types exist if the age of A is a Ramsey class, or if all relations have arity at most 2 and (H1) holds (Lemma 2.2).

> **G2b (prescribed twins). OPEN in general.** Let A be a Ramsey structure with (H1) and (H2) up to d, and |S| + m <= d. Assume MS(S u {z}, m - 1). Let z' have the type of z over S u P. Then v - v' is in Cog_F(Q).
> G2b holds if z and z' are joined by a chain of generic twins (Corollary 2.7). It holds for relations of arity at most 2 with hypothesis (ii) (Corollary 2.5), and for the structures of HEX and the hypergraph with two orders (Proposition 3.4).

G2b follows from MS(S, m). So a structure of R4 in which G2b fails is a counterexample to R4 with S named ([G], Section 6, item 2 explains the range |S| + m <= d).

---

## 2. Twin types and the general lemma

### 2.1 Twin types

**Definition 2.1.** Let z be a point. A *twin type of z* is a map q that assigns to every finite set D that contains z a non-empty set q(D) of points such that:
(t1) q(D) is one orbit of G_D;
(t2) every x in q(D) is a switch of z over D: x is outside D, and some automorphism fixes D minus {z} pointwise and maps z to x;
(t3) if D is a subset of D', then q(D') is a subset of q(D).
A point of q(D) is a *q-twin of z over D*. For a subgroup H of G_z, the twin type q is *H-invariant* if g(q(D)) = q(g D) for all g in H and all D.

(t2) is a property of the orbit: if x is a switch of z over D by pi and g is in G_D, then g x is a switch of z over D by g pi g^(-1).
If q is G_(S u {z})-invariant and x = g z with g in G_S, then q_x(D) = g(q(g^(-1) D)) defines a G_(S u {x})-invariant twin type of x. It does not depend on g, because two choices of g differ by an element of G_(S u {z}).

**Lemma 2.2 (existence). PROVED, with EV Theorems 1.7 and 1.8 CITED in (b).**
(a) Let z be outside S. A pair (z, z') is a twin pair over S if and only if z' is in q(S u {z}) for some twin type q of z. So, under (H1), every point has a twin type.
(b) Suppose that the age of A is a Ramsey class. Then for every finite set X that contains z there is a G_X-invariant twin type of z, if z has a twin type at all.
(c) Suppose that every relation of A has arity at most 2. Then every twin type of z is G_z-invariant.

*Proof. (a) and (b) use a compact space of maps; (c) computes q(D).*
Let 𝒟 be the set of the finite sets that contain z. For D in 𝒟 let Ω_D be the set of the G_D-orbits of points outside D. It is finite, because a homogeneous structure with finitely many relations has finitely many types of points over D. Let Y be the product of the sets Ω_D, with the product topology of the discrete spaces. It is compact and Hausdorff. Let T be the set of the elements of Y that satisfy (t2) and (t3). Each condition speaks about one or two coordinates. So T is closed. T is the set of the twin types of z.

(a) Let (z, z') be a twin pair over S, in the duo orbit Δ. Let T' be the set of the q in T such that q(S u {z}) is the orbit of z'. For a finite subfamily of 𝒟, let D* be the union of its members and of S u {z}. There is a switch x of z over D* with (z, x) in Δ. Put q(D) = G_D x for the members D of the subfamily and for D = S u {z}. Then (t2) and (t3) hold on the subfamily, and q(S u {z}) contains z', because some element of G_S maps (z, x) to (z, z') and it fixes z. So the closed conditions that define T' are finitely satisfiable. By compactness T' is not empty.
Conversely, let q be a twin type and z' in q(S u {z}). For every finite D that contains S u {z}, a point x of q(D) is a switch of z over D, and x is in q(S u {z}) by (t3). So (z, x) and (z, z') lie in one G_S-orbit. This orbit is a duo orbit.
Under (H1), z has a switch over every finite set ([T], Lemma 6.11 (ii)), so some orbit of pairs (z, x) is a duo orbit ([T], Lemma 6.11 (i)).

(b) The group G_z acts on Y by (g q)(D) = g(q(g^(-1) D)). This is well defined: g maps a G_(g^(-1) D)-orbit of points outside g^(-1) D to a G_D-orbit of points outside D. The set T is invariant: g maps a switch of z over g^(-1) D to a switch of z over D, since g z = z.
The action is continuous. Let g q be in the open set { q'' : q''(D) = o }. Let N be the set of the q' with q'(g^(-1) D) = q(g^(-1) D); it is an open neighbourhood of q. Let g' = g h, where h fixes g^(-1) D pointwise; these g' form an open neighbourhood of g. Then g'^(-1) D = g^(-1) D, and (g' q')(D) = g h (q(g^(-1) D)) = g(q(g^(-1) D)) = o, because h maps every G_(g^(-1) D)-orbit to itself.
G is extremely amenable (EV Theorem 1.7, from Kechris, Pestov and Todorcevic; the finite substructures are rigid because of the order). G_X is an open subgroup, so it is extremely amenable (EV Theorem 1.8). It is a subgroup of G_z. So it has a fixed point q in the non-empty compact space T. A fixed point satisfies g(q(g^(-1) D)) = q(D) for all g in G_X. This is G_X-invariance.

(c) Let q be a twin type of z and x_0 in q({z}). Let τ be the type of the pair (x_0, z). For D in 𝒟 let R(D) be the set of the points x outside D such that (x, z) has the type τ and (x, y) has the type of (z, y) for every y in D minus {z}. Every point of q(D) is in R(D), by (t2) and (t3). Any two points of R(D) have the same types of pairs with all points of D. Since the relations have arity at most 2, the map that fixes D and sends one to the other is an isomorphism. So R(D) is one G_D-orbit, and q(D) = R(D). The definition of R(D) is invariant under G_z. ∎

Remarks.
- (b) is the argument of [G], Corollary 5.2 (a), for another compact space.
- In (b), the hypothesis is used only through the fixed point. An invariant twin type can exist for other reasons: Sections 2.3 and 3.1 give explicit ones.

### 2.2 Recognition and the theorem

**Lemma 2.3 (recognition). PROVED.** Let z be outside S, and let q be a G_(S u {z})-invariant twin type of z. Let (a, b) lie in a duo orbit of Θ_z with respect to G_(S u {z}). Let C be a finite set that contains S, z and the entries of a and b, and let z'' be in q(C). Then the pair (I_z(a), I_z''(b)) lies in a duo orbit of Q, and

    cog(I_z(a), I_z''(b)) = I_z(cog(a, b)) - I_z''(cog(a, b)).

*Proof. The proof builds, for every finite set D, a switch of I_z(a) over D in the G_S-orbit of the pair.*
Let D be a finite set that contains S, z and the entries of a.

*The switch.* Since (a, b) lies in a duo orbit with respect to G_(S u {z}), there is a switch (b*; pi) of a over D such that some g in G_(S u {z}) fixes a and maps b* to b. Let E be the union of D and the entries of b*. Take a point z* in q(E).
By (t2), some automorphism rho fixes E minus {z} pointwise and maps z to z*. So rho fixes D minus {z} and all entries of b*.
Let j be a position of a. The automorphism pi_j fixes D minus {a_j} and the entries b*_k with k different from j, and it maps a_j to b*_j. The point z is in D and is different from a_j. So pi_j is in G_(S u {z}). Let E_1 = E minus {b*_j} and E_2 = E minus {a_j}. Then pi_j(E_1) = E_2. By invariance, pi_j(q(E_1)) = q(E_2). By (t3), z* is in q(E_1) and in q(E_2). So pi_j(z*) and z* are both in q(E_2), which is one G_(E_2)-orbit. Take h in G_(E_2) with h(pi_j(z*)) = z*, and put pi'_j = h pi_j. Then pi'_j fixes D minus {a_j}, the entries b*_k with k different from j, and z*; and it maps a_j to b*_j, because b*_j is in E_2.
So the tuple I_z*(b*), with the automorphisms pi'_j and rho, is a switch of I_z(a) over D ([T], Definition 6.1).

*The orbit.* By invariance, g(z*) is in g(q(E)) = q(g E). The set g E contains S, z and the entries of a and b. So g(z*) is in q(S u {z} u a u b), by (t3). The point z'' is in q(C), so it is in q(S u {z} u a u b). Take h' in G_(S u {z} u a u b) with h'(g(z*)) = z''. Then h' g is in G_S, it fixes a and z, and it maps b* to b and z* to z''. So (I_z(a), I_z*(b*)) lies in the G_S-orbit of (I_z(a), I_z''(b)).

Since D is arbitrary, this orbit is a duo orbit. The mixed tuples of the pair are the tuples I_z(a^K) and I_z''(a^K), for the mixed tuples a^K of (a, b). The sign of I_z''(a^K) is the opposite of the sign of a^K in cog(a, b). This gives the formula. ∎

**Theorem 2.4 (slice replacement for generic twins). PROVED.** Let A satisfy the setting. Let z be outside S, and let q be a G_(S u {z})-invariant twin type of z. Let w be in Cog_F(Θ_z), with respect to G_(S u {z}), and let P be a finite set that contains the atoms of w and not z. Then for every z' in q(S u P u {z}):

    I_z'(t) is in Q for every tuple t of w, and I_z(w) - I_z'(w) is in Cog_F(Q).

In particular: assume MS(S u {z}, m - 1), let v be in BLin_F(Q), let z be an atom of v at position i with slice w and partners P, and let z' be in q(S u P u {z}). Then v' = v - I_z(w) + I_z'(w) is in BLin_F(Q) and v - v' is in Cog_F(Q).

*Proof. The proof chooses a twin that is generic over all atoms of a cog decomposition of w, and then moves it to z'.*
Write w as a sum of terms alpha_r cog(a^r, b^r), where (a^r, b^r) lies in a duo orbit of Θ_z with respect to G_(S u {z}). Let C be the union of S u P u {z} and of the entries of all a^r and b^r. Take z'' in q(C). By Lemma 2.3, I_z(w) - I_z''(w) is the sum of the terms alpha_r cog(I_z(a^r), I_z''(b^r)). So it is in Cog_F(Q).
By (t3), z'' is in q(S u P u {z}). This set is one orbit of G_(S u P u {z}) and contains z'. Take h in this group with h(z'') = z'. Then h fixes z and all atoms of w. So h maps I_z(w) - I_z''(w) to I_z(w) - I_z'(w). Cog_F(Q) is invariant under G_S, and h is in G_S.
By (t2), z' has the type of z over S u P. So I_z'(t) is in Q for every tuple t of w. The second claim follows with Section 1.2. ∎

The proof has no step that copies the auxiliary atoms, and no amalgam of three pieces. The twin type gives the point z'' over the whole auxiliary configuration. Invariance gives the recognition.

### 2.3 Consequences

**Corollary 2.5 (arity at most 2: (D3) is not needed). PROVED.** Let A satisfy the setting, and let every relation of A have arity at most 2. Assume MS(S u {z}, m - 1). Let v, z, i, w, P be as in Section 1.1, and let z' be a point such that
(i) z' is not in S u P u {z}, and (z', y) has the type of (z, y) for every y in S u P;
(ii) (z, z') is a twin pair over S.
Then v' is in BLin_F(Q) and v - v' is in Cog_F(Q). So Lemmas 4.1, 4.2 and 4.3 of [G] hold without the hypothesis (D3).

*Proof. The proof shows that z' is a generic twin.* By Lemma 2.2 (a) there is a twin type q of z with z' in q(S u {z}). By Lemma 2.2 (c) it is G_z-invariant. Take x in q(S u P u {z}). By (t3), x is in q(S u {z}), so (x, z) has the type of (z', z). By (t2) and (i), (x, y) has the type of (z, y) and of (z', y) for y in S u P. Since the relations have arity at most 2, the map that fixes S u P u {z} and sends x to z' is an isomorphism. So z' is in q(S u P u {z}). Apply Theorem 2.4. The proofs of Lemmas 4.2 and 4.3 of [G] use (D3) only through Lemma 4.1. ∎

*A direct check.* In [G], Lemma 4.1, Step 2, the structure Y is the structure of A on C_0 and a switch z'' of z over C_0 with (z, z'') in the G_S-orbit of (z, z'). Such a switch exists by (ii). So Y is in the age, without (D3). The remark after [G], Lemma 4.1 ("for A_2 the structure Y can be outside the age") does not apply when (ii) holds.

**Corollary 2.6 (unique positions, every arity). PROVED.** Let A satisfy the setting and (H1). Suppose that every point x outside S has a G_(S u {x})-invariant twin type (for example: the age of A is a Ramsey class). Assume MS(S u {x}, m - 1) for every x outside S. Then for every v in BLin_F(Q) there is v_0 in BLin_F(Q) with v - v_0 in Cog_F(Q) such that every atom of v_0 occurs at one position only.

*Proof. The proof is the proof of [G], Lemma 4.2 with Theorem 2.4.* Let an atom x occur at two positions, and let i be one of them. Let D be the union of S and the atoms of v, and let x' be in q(D) for an invariant twin type q of x. Then x' is not an atom of v, and x' is in q(S u P u {x}) by (t3), where P is the set of the partners of x at position i. Replace x by x' at position i. By Theorem 2.4 the vector changes by an element of Cog_F(Q). The sum over all atoms of (number of positions - 1) drops by one. ∎

**Corollary 2.7 (chains). PROVED.** Let q be a G_(S u {z})-invariant twin type of z, and let q_x be the twin type of x = g z, for g in G_S (Definition 2.1). Let w be in Cog_F(Θ_z), and let P be a finite set that contains the atoms of w and not z. Let z = z_0, z_1, ..., z_n = z' be points such that for every k:
(c1) z_k has the type of z over S u P;
(c2) z_(k+1) is in q_(z_k)(S u P u {z_k}), or z_k is in q_(z_(k+1))(S u P u {z_(k+1)}).
Then I_z(w) - I_z'(w) is in Cog_F(Q).

*Proof. The proof applies Theorem 2.4 to every step of the chain.* By (c1) there is g_k in G_(S u P) with g_k z = z_k. It fixes w, it maps Θ_z to Θ_(z_k), and it maps duo orbits with respect to G_(S u {z}) to duo orbits with respect to G_(S u {z_k}). So w is in Cog_F(Θ_(z_k)). By Theorem 2.4, for z_k and z_(k+1) in one of the two orders, I_(z_k)(w) - I_(z_(k+1))(w) is in Cog_F(Q). Add these vectors. ∎

**Remark 2.8 (when is a prescribed twin generic?). PROVED for the three cases named.**
Let z' have the type of z over S u P. Then z' is a generic twin for an invariant twin type in these cases.
- *Arity at most 2*, if (ii) holds: Corollary 2.5.
- *A_1, S empty.* A twin type: q(D) is the set of the x outside D that are directly after z in the circular order of D u {x} and directly above z in `<`. It is G_z-invariant. There are four such types (before or after, below or above). If z' has the type of z over P, then no two points of P separate z and z' on the circle, and no point of P is between them in `<`. So z' is in q(P u {z}) for one of the four types.
- *A_3 (two-graph), S empty.* If z' has the type of z over P, the condition on four points gives [R(z, z', x)] = [R(z, z', y)] for x, y in P. The two maps "R(z, x', y) for all y" and "R(z, x', y) for no y", with x' directly above z, are G_z-invariant twin types.

For relations of arity 3 or more, a twin z' with (i) and (ii) need not be generic for any invariant twin type: Section 3.2. A necessary condition is: tuples of S u P with the same type over S u {z} have the same type over S u {z, z'}.

**Corollary 2.9 (merging with twin types). PROVED.** Let the hypotheses of Corollary 2.6 hold, with one G_S-equivariant family of twin types q_x on each G_S-orbit of points. Let v be in BLin_F(Q) and i a position. Suppose that there is a point z* such that z* is in q_z(S u P_i(z) u {z}) for every atom z of v at position i, where P_i(z) is the set of the partners of z. Then v is in Cog_F(Q).

*Proof. The proof is the proof of [G], Lemma 4.3 with Theorem 2.4.* Let z_1, ..., z_n be the atoms at position i, and w_l the slice of v at z_l. Put v_0 = v and v_l = v_(l-1) - I_(z_l)(w_l) + I_z*(w_l). The point z* is not an atom at position i and not a partner of z_l, by (t2). So the slice of v_(l-1) at z_l is w_l. By Theorem 2.4, v_(l-1) - v_l is in Cog_F(Q). The vector v_n is balanced and has only the atom z* at position i. So del_i(v_n) = 0 gives v_n = 0. ∎

**Remark 2.10 (the hypothesis (H2)).** Let A satisfy (H1) and (H2) up to d, and |S u P| + 1 <= d. Then G_(S u P) is primitive on each of its orbits of points ([T], Lemma 5.1). The pairs (x, x') of (c2) generate a G_(S u P)-invariant equivalence relation on the orbit of z that is not equality. So every z' with the type of z over S u P is joined to z by a chain, and Corollary 2.7 gives SR(w; z, z'). The set P of partners is not small in general, so this does not prove G2b. This is the gap G3 of [G].

---

## 3. The example

### 3.1 Two structures

- **H** is the random ordered 3-uniform hypergraph (`hypergraph` in the crate): the homogeneous structure (A; R, <) whose age is the class of all finite sets with a set R of 3-subsets and a linear order.
- **H2** is the random 3-uniform hypergraph with two generic linear orders (`hypergraph-two-orders` in the program): the age is the class of all finite sets with a set R of 3-subsets and two linear orders `<` and `<_2`.

H is a structure of HEX. H2 is not: the second order is not a relation of a free amalgamation class. H2 has a relation of arity 3, so [G], Lemma 4.1 does not apply to it.
H2 is a Ramsey structure (CITED: M. Bodirsky, *New Ramsey classes from old*, Electronic Journal of Combinatorics 21(2), 2014, paper P2.22, arXiv:1204.3258: if C_1 and C_2 are Ramsey classes with strong amalgamation, with disjoint finite relational signatures and ω-categorical limits, then the class C_1 ∧ C_2 of the structures with both reducts in the classes is a Ramsey class. I read only the abstract and a summary of Theorems 1.3 and 1.5. Here C_1 is the class of the finite ordered 3-uniform hypergraphs, which is Ramsey by the crate's `README.md`, and C_2 is the class of the finite linear orders.) The results of this section do not use the Ramsey property.

Call a pair (a, b) of S-increasing m-tuples *exchangeable over S* if the 2m entries are distinct and, for every j, the map that sends a_j to b_j and fixes S and the other 2m - 2 entries is an isomorphism of induced substructures.

**Lemma 3.1 (H and H2). PROVED.** Let A be H or H2, and S a finite set.
(a) The age has strong amalgamation. So A exists, is homogeneous and satisfies (H1).
(b) A pair (a, b) of tuples of a G_S-orbit lies in a duo orbit if and only if it is exchangeable over S.
(c) Two distinct points with the same type over S form a twin pair over S.
(d) For a point z and a finite set D that contains z, let q^+(D) be the set of the points x outside D such that: x is directly above z in `<` with respect to D (and also in `<_2`, for H2); R(x, y, y') holds if and only if R(z, y, y') holds, for y, y' in D minus {z}; and R(x, z, y) holds for no y in D. Then q^+ is a G_z-invariant twin type of z. The same holds for q^-, with "directly below" in place of "directly above".

*Proof. (b) builds a switch over a given set from an exchangeable pair.*
(a) Amalgamate the hypergraphs freely and the linear orders by [R], Lemma 3.1. Then use [R], Lemma 3.2.
(b) A pair of a duo orbit is a switch over S u a (move a switch of the orbit by an element of G_S that fixes a). So it is exchangeable over S.
Let (a, b) be exchangeable over S, and let D be a finite set that contains S and a. Since the map for j preserves the order, b_j is directly next to a_j in the order of S u a u b (in each order, for H2).
Define a structure Y on D and new points b''_1, ..., b''_m. In each order, b''_j is directly next to a_j, on the side of b_j. Let r be the map that fixes D and sends b''_j to a_j. Let a 3-subset X of Y be given. If X contains no pair {a_j, b''_j}, then X is in R if and only if r(X) is in R. If X = {a_j, b''_j, x} and x is in S u a u b'', then X is in R if and only if {a_j, b_j, x*} is in R, where x* is x with b''_k replaced by b_k. All other sets X = {a_j, b''_j, x} are not in R.
Y is in the age and extends the structure on D. So we can take the points b''_j in A.
The map that fixes S u a and sends b''_j to b_j is an isomorphism: the orders agree; for a set X of the second kind this is the definition; for a set X of the first kind, X is in R if and only if r(X) is, and the image of X is in R if and only if r(X) is, because (a, b) is exchangeable (replace the entries b_k of the image by a_k one at a time). So (a, b'') and (a, b) lie in one G_S-orbit.
The map sigma_j that sends a_j to b''_j and fixes the other points of Y except b''_j is an isomorphism. It preserves the orders. Let X contain a_j and not b''_j. If X contains no pair {a_k, b''_k}, then sigma_j(X) contains none, and r(sigma_j(X)) = r(X). If X = {a_j, a_k, b''_k}, then X is in R if and only if {a_k, b_k, a_j} is, and sigma_j(X) is in R if and only if {a_k, b_k, b_j} is. These agree, because the map for j of the exchangeable pair fixes a_k and b_k. So sigma_j extends to an automorphism, and b'' is a switch of a over D. Since D is arbitrary, the orbit of (a, b) is a duo orbit.
(c) is (b) for m = 1.
(d) The conditions give the structure on D u {x}. This structure is in the age. So q^+(D) is not empty, and it is one G_D-orbit. (t2): the map that fixes D minus {z} and sends z to x is an isomorphism. (t3): the conditions for D' contain the conditions for D. The conditions are invariant under G_z. ∎

By (c), MS(S', 1) holds for every finite S': every two points of a G_S'-orbit give a cog. For m >= 2, MS(S', m) for H is HEX Theorem 2.6 (CITED). For H2 it is OPEN. Proposition 3.4 below assumes MS(S u {z}, m - 1), as G2 does.

### 3.2 The example with d = 2

Let A be H, F any field, S empty, m = 2, i = 2, Q = binom(A, 2). (Q is one orbit: there is no relation on two points.)
Take points p_0 < p_1 < z < z' < y of H whose hyperedges are exactly

    {p_1, z, z'}, {p_0, z, y}, {p_0, z', y}.

Vectors:

    v  = (p_0, z)  - (p_1, z)  - (p_0, y) + (p_1, y),
    w  = p_0 - p_1,   P = {p_0, p_1},
    v' = (p_0, z') - (p_1, z') - (p_0, y) + (p_1, y),
    u  = v - v' = (p_0, z) - (p_1, z) - (p_0, z') + (p_1, z').

**Proposition 3.2. PROVED; also COMPUTED (Section 5.1).**
(a) The hypotheses of G2 hold: v is balanced; MS({z}, 1) holds; z' has the type of z over P; (z, z') is a twin pair over the empty set.
(b) u is not the cog of ((p_0, z), (p_1, z')), and u is not a combination of cogs whose atoms at position 2 are z and z'.
(c) u is in Cog_F(Q). For every point z_1 above p_1 such that no hyperedge inside {p_0, p_1, z, z', z_1} contains z_1:

    u = cog((p_0, z), (p_1, z_1)) + cog((p_0, z_1), (p_1, z')).

(d) The vectors v and v' are not cogs, and u is not a combination of cogs with atoms in {p_0, p_1, z, z', y}.

*Proof. Each part is a direct check with Lemma 3.1.*
(a) The four pairs of v are increasing, and the sums over each row and column are 0. MS({z}, 1): Lemma 3.1 (c). R(p_0, p_1, z) and R(p_0, p_1, z') are both false. Lemma 3.1 (c) gives the twin pair.
(b) R(p_1, z, z') holds and R(p_0, z, z') does not. So the pair is not exchangeable, and by Lemma 3.1 (b) it is not in a duo orbit. The points p_0 and p_1 lie in different G_({z, z'})-orbits. The restriction of w to the orbit of p_0 is p_0, which is not balanced. Apply Lemma 1.2.
(c) The pairs ((p_0, z), (p_1, z_1)) and ((p_0, z_1), (p_1, z')) are exchangeable: R(p_0, z, z_1), R(p_1, z, z_1), R(p_0, p_1, z), R(p_0, p_1, z_1), R(p_0, z_1, z'), R(p_1, z_1, z'), R(p_0, p_1, z') are all false, and the order has p_0, p_1 below the other points. By Lemma 3.1 (b) both pairs lie in duo orbits. The sum of the two cogs is u: the terms with z_1 cancel.
(d) is COMPUTED only (Section 5.1: no set of four points of {p_0, p_1, z, z', y} is the set of the atoms of a cog; so (d) holds over every field). ∎

In the words of Section 2: z' is not a generic twin of z over P for any G_z-invariant twin type, because p_0 and p_1 have the same type over z and different types over (z, z'). The point z_1 is a q^+-twin of z over P u {z}, or z is a q^+-twin of z_1; the same holds for z_1 and z'. So z, z_1, z' is a chain (Corollary 2.7).

**Why this case is better than d = 3.** The relation R(p, z, z') has one partner in it. So the effect of arity 3 is visible for slices of length 1. The case d = 2 has 4 tuples and 5 points; the case d = 3 has 8 tuples and 7 points and shows nothing more.

### 3.3 The example with d = 3

Let A be H, S empty, m = 3, i = 3. Q is the orbit of the increasing triples that are not hyperedges.
Take points p_0 < p_1 < q_0 < q_1 < z < z' < y of H with exactly the hyperedges {p_1, z, z'}, {p_0, z, y}, {p_0, z', y}.

    w  = (p_0, q_0) - (p_1, q_0) - (p_0, q_1) + (p_1, q_1),   P = {p_0, p_1, q_0, q_1},
    v  = I_z(w) - I_y(w),   v' = I_z'(w) - I_y(w),   u = v - v' = I_z(w) - I_z'(w).

So u is the sum of the triples (p_k, q_l, z) with the sign (-1)^(k + l), minus the same sum with z'.

**Proposition 3.3. PROVED; also COMPUTED (Section 5.1).**
(a) The hypotheses of G2 hold. The slice w is the cog of ((p_0, q_0), (p_1, q_1)) with respect to G_z.
(b) u is the alternating sum of the mixed tuples of ((p_0, q_0, z), (p_1, q_1, z')). This pair is not in a duo orbit. u is not a combination of cogs whose atoms at position 3 are z and z'.
(c) For every point z_1 above q_1 such that no hyperedge inside {p_0, p_1, q_0, q_1, z, z', z_1} contains z_1:

    u = cog((p_0, q_0, z), (p_1, q_1, z_1)) + cog((p_0, q_0, z_1), (p_1, q_1, z')).

*Proof. The proof is that of Proposition 3.2.* (a) All 12 triples of v and v' are not hyperedges, and w is balanced. No hyperedge lies inside P u {z} or inside P u {z'}, so z' has the type of z over P, and ((p_0, q_0), (p_1, q_1)) is exchangeable over {z}. MS({z}, 2) is HEX Theorem 2.6 (CITED); the example does not use it, because w is a cog. (b) p_0 and p_1 have different types over (z, z'). The restriction of w to the G_({z, z'})-orbit of (p_0, q_0) is (p_0, q_0) - (p_0, q_1), which is not balanced. Apply Lemma 1.2. (c) Both pairs are exchangeable, since no hyperedge contains z_1 and no hyperedge lies inside P u {z} or P u {z'}. ∎

### 3.4 The statement of G2 in H and in H2

**Proposition 3.4 (G2b holds in H and in H2). PROVED.** Let A be H or H2. Let S be finite, m >= 2, and let z be a point outside S. Let w be in Cog_F(Θ_z) with atoms in a finite set P that does not contain z. Then SR(w; z, z') holds for every point z' different from z with the type of z over S u P.
So G2 holds for A with hypothesis (i) alone: if MS(S u {z}, m - 1) holds, then v - v' is in Cog_F(Q) for every balanced v and every z' with (i). If w is a sum of n cogs, then v - v' is a sum of 2n cogs.

*Proof. The proof gives a chain with one point between z and z'.* The points z and z' are in the same cut of S u P (in both orders, for H2), and R(z, y, y') holds if and only if R(z', y, y') holds, for y, y' in S u P. Let z_1 be a new point with: z_1 is above z and z' in the cut of S u P (in both orders); R(z_1, y, y') holds if and only if R(z, y, y') holds, for y, y' in S u P; no hyperedge contains z_1 and one of z, z'. This structure on S u P u {z, z', z_1} is in the age. So z_1 exists in A. Then z_1 is in q^+_z(S u P u {z}) and in q^+_(z')(S u P u {z'}) (Lemma 3.1 (d)). Corollary 2.7, for the chain z, z_1, z', gives the claim. Each of the two steps doubles no cog: Theorem 2.4 turns each cog of w into one cog. ∎

**Remark (the structures of HEX). PROVED.** The same proof works for every structure of HEX Theorem 1.1. The twin type q^+(D) is: x is directly above z with respect to D, x has the type of z over D minus {z}, and no relation holds for a tuple of D u {x} that contains x and z. It exists by free amalgamation and the generic order, and it is G_z-invariant. The point z_1 is free from z and from z' over S u P. So SR(w; z, z') holds for every z' with the type of z over S u P. This contains HEX Lemma 4.1 (there z' is a new point in a prescribed cut that is free from z), and it needs no place for the auxiliary atoms.

So in the test case of the gap list (H, d = 3, a twin that is not free from z) the statement of the gap holds. The reason is not special to d = 3 or to H.

---

## 4. What this means for the corrected statement

1. **G2 is not an obstruction to R4.** For twins that the proof can choose, slice replacement holds for every Ramsey structure with (H1), in every arity (Theorem 2.4 with Lemma 2.2 (b)). The step S11 of [T] has the status "extends with changes" for these structures, in the form G2a.
2. **The Ramsey property enters here for the second time.** In HEX it gives the separating function (S12). In Lemma 2.2 (b) it gives a twin of z whose relations to the other points depend only on what z itself can see. In HEX this is the twin that is free from z. For A_4 a G_z-invariant twin type exists too, and Theorem 2.4 holds for it; the failure of Proposition 1.1 is the failure of a chain.
3. **Prescribed twins.** The lemmas that prescribe the twin ([G], Lemma 4.3; HEX Lemma 4.1 with a cut J) need G2b. By Corollary 2.7 this is a question about chains of generic twins inside one orbit of G_(S u P). It is the gap G3 with a sharper notion of twin pair. Corollary 2.9 states merging in this language.
4. **A correction to the list of gaps.** In [G], Section 8, G2 should read: "Slice replacement for a prescribed twin and relations of arity at least 3". The cases "arity at most 2 without (D3)" and "generic twin, every arity" are closed. The test case "A_1, d = 2" of [G] is Remark 2.8.
5. **No counterexample to R4.** A failure of G2b in a Ramsey structure with (H1) and (H2) would give a counterexample to R4 (Section 1.6). I found none. In H and H2 the statement holds. In A_4 the hypotheses of R4 fail.

---

## 5. Computations

All commands run in `experiments/local-coefficients`. The program is `examples/gap2_slice.rs`.

    cargo build --release --example gap2_slice

The program lists the *cog types* of an orbit Q: the structures on 2d points a_1, b_1, ..., a_d, b_d in which (a, b) is exchangeable and a is in Q. By Lemma 3.1 (b), the cogs of Q inside a finite window U are the images of the cogs of the cog types under the embeddings into U. "u is a combination of cogs inside U" is decided by exact linear algebra (`window::window_trace` of the crate). A positive answer needs no assumption. A negative answer is a statement about the window U only.

**Conventions of this section.**
- A *window* is a finite structure of the age that contains the points of the vector. "k more points" means that the window has k points that are not points of the vector.
- THEORY is `hypergraph` (the structure H) or `hypergraph-two-orders` (the structure H2). FIELD is `q`, `2` or `3`, for the fields Q, F_2 and F_3.
- I ran every command below with the prefix `RAYON_NUM_THREADS=2 timeout 300`, with the final version of the program. Every command ended with exit status 0, except the two commands of Section 5.4 that are marked "not finished".
- The output lines are copied from the runs. I left out the lines that print the relations of the structures and the lines that print the vectors w, v, v', u, c1, c2.
- A positive answer of the form "u = c1 + c2" has the coefficients 1 and -1. So it holds over every field. All other answers are computed for the fields Q, F_2 and F_3 only.
- The second agent completed this section. It added three things to the program: the two lines for Proposition 3.2 (d) ("v is a cog ..." and "number of cogs inside X"); the three places of z_1 (the lines "z1 in no hyperedge, ..."); and, in the command `scan`, the search over random windows with two more points. It ran all commands again after these changes.

### 5.1 The two examples in H (Propositions 3.2 and 3.3)

**The example with d = 2.** X is the structure on p_0 < p_1 < z < z' < y of Section 3.2. "The window" is X with one more point z_1 between z and z', in no hyperedge. c1 and c2 are the two cogs of Proposition 3.2 (c).

    ./target/release/examples/gap2_slice e2 hypergraph q

    random ordered 3-uniform hypergraph | d = 2 | Q
    v balanced: true | v' balanced: true | u balanced: true | all tuples in one orbit Q: true
    (i) z' has the type of z over P = {p0, p1}: true
    p0 and p1 have the same type over {z, z'}: false
    cog types of Q: 4
    v is a cog of the pair ((p0, z), (p1, y)): false | v' is a cog of the pair ((p0, z'), (p1, y)): false
    u is a cog of the pair ((p0, z), (p1, z')): false
    u is a combination of cogs inside {p0, p1, z, z'}: false
    u is a combination of cogs inside X: false
    number of cogs inside X (sets of four points that induce a cog type): 0
    ((p0, z), (p1, z1)) is a cog type: true | ((p0, z1), (p1, z')) is a cog type: true
    u = c1 + c2: true
    u is a combination of cogs inside the window (linear algebra): true
    z1 in no hyperedge, p1 < z1 < z: u = cog((p0, z), (p1, z1)) + cog((p0, z1), (p1, z')): true
    z1 in no hyperedge, z < z1 < z': u = cog((p0, z), (p1, z1)) + cog((p0, z1), (p1, z')): true
    z1 in no hyperedge, z' < z1: u = cog((p0, z), (p1, z1)) + cog((p0, z1), (p1, z')): true
    smallest number of more points for a combination of cogs (complete search): 1
    all 1 windows with 0 more points: u is a combination of cogs with the atoms z, z' at the last position in 0 of them
    all 320 windows with 1 more points: u is a combination of cogs with the atoms z, z' at the last position in 0 of them
    2000 random windows with 2 more points: u is a combination of cogs with the atoms z, z' at the last position in 0 of them
    1000 random windows with 3 more points: u is a combination of cogs with the atoms z, z' at the last position in 0 of them

The commands `e2 hypergraph 2` and `e2 hypergraph 3` give the same lines, with F_2 and F_3 in the first line. Each run takes 0.3 seconds.

How the lines match Proposition 3.2:
- (a): the lines "v balanced ..." and "(i) ...". The other two claims of (a) are not computed; they follow from Lemma 3.1 (c).
- (b): the line "u is a cog of the pair ...: false", and the last four lines. The search over the windows with at most one more point is complete (1 + 320 windows). The windows with two and three more points are random samples. The claim (b) for all of A is Lemma 1.2; the computation only agrees with it.
- (c): the lines "u = c1 + c2: true" and the three lines "z1 in no hyperedge, ...". The three lines are the three places of z_1 above p_1.
- (d): the lines "v is a cog ...: false | ...: false", "u is a combination of cogs inside X: false" and "number of cogs inside X ...: 0". A vector with the support {a_1, b_1} x {a_2, b_2} is a cog or the negative of a cog if and only if the structure on the four points is a cog type. By the last of these lines, no set of four points of X induces a cog type. So the only combination of cogs with atoms in X is 0. This holds over every field.
- The line "smallest number ...: 1" repeats this: u is not a combination of cogs inside {p_0, p_1, z, z'}, and u is a combination of cogs inside some window with one more point.

**The example with d = 3.** X is the structure on p_0 < p_1 < q_0 < q_1 < z < z' < y of Section 3.3. "The window" is X with one more point z_1 between z and z', in no hyperedge.

    ./target/release/examples/gap2_slice e3 hypergraph q

    random ordered 3-uniform hypergraph | d = 3 | Q
    v balanced: true | v' balanced: true | u balanced: true | all tuples in one orbit Q: true
    (i) z' has the type of z over P = {p0, p1, q0, q1}: true
    the slice is the cog of the pair ((p0, q0), (p1, q1)) over the parameter z: true
    p0 and p1 have the same type over {q0, q1, z, z'}: false
    cog types of Q: 64 (0.1 s)
    u is a cog of the pair ((p0, q0, z), (p1, q1, z')): false
    u is a combination of cogs inside {p0, p1, q0, q1, z, z'}: false
    u is a combination of cogs inside X: false
    number of cogs inside X (sets of six points that induce a cog type): 0
    ((p0, q0, z), (p1, q1, z1)) is a cog type: true | ((p0, q0, z1), (p1, q1, z')) is a cog type: true
    u = c1 + c2: true
    u is a combination of cogs inside the window without y (linear algebra): true
    z1 in no hyperedge, q1 < z1 < z: u = cog((p0, q0, z), (p1, q1, z1)) + cog((p0, q0, z1), (p1, q1, z')): true
    z1 in no hyperedge, z < z1 < z': u = cog((p0, q0, z), (p1, q1, z1)) + cog((p0, q0, z1), (p1, q1, z')): true
    z1 in no hyperedge, z' < z1: u = cog((p0, q0, z), (p1, q1, z1)) + cog((p0, q0, z1), (p1, q1, z')): true
    all 1 windows with 0 more points: u is a combination of cogs with the atoms z, z' at the last position in 0 of them
    1500 random windows with 1 more points: u is a combination of cogs with the atoms z, z' at the last position in 0 of them
    500 random windows with 2 more points: u is a combination of cogs with the atoms z, z' at the last position in 0 of them

The commands `e3 hypergraph 2` and `e3 hypergraph 3` give the same lines, with F_2 and F_3 in the first line. Each run takes 4 seconds.

How the lines match Proposition 3.3:
- (a): the lines "v balanced ...", "(i) ..." and "the slice is the cog ...".
- (b): the line "u is a cog of the pair ...: false" and the last three lines. Here only the window with no more point is searched completely. The windows with one and two more points are random samples. (I tried the complete search over the 7 * 2^15 windows with one more point; it did not end within 300 seconds, so the program does not do it.) The claim (b) for all of A is Lemma 1.2.
- (c): the lines "u = c1 + c2: true" and the three lines "z1 in no hyperedge, ...".

### 5.2 The two examples in H2

The points and the hyperedges are those of Sections 3.2 and 3.3. The second order is equal to the first order.

    ./target/release/examples/gap2_slice e2 hypergraph-two-orders q

The output is the output of `e2 hypergraph q` in Section 5.1, except for three lines:

    random 3-uniform hypergraph with two linear orders | d = 2 | Q
    cog types of Q: 16
    all 1600 windows with 1 more points: u is a combination of cogs with the atoms z, z' at the last position in 0 of them

    ./target/release/examples/gap2_slice e3 hypergraph-two-orders q

The output is the output of `e3 hypergraph q` in Section 5.1, except for two lines:

    random 3-uniform hypergraph with two linear orders | d = 3 | Q
    cog types of Q: 512 (5.8 s)

The same holds for the fields `2` and `3` (the time in the line "cog types" varies). A run of `e2` takes 1 second. A run of `e3` takes about 30 seconds.
So the computed parts of Propositions 3.2 and 3.3 hold in H2 for these points, with the same two cogs. Here Q is the orbit of the tuples of v: the increasing pairs (for d = 3: the increasing triples that are not hyperedges) on which the two orders agree.

### 5.3 All squares on four points (d = 2, S empty)

The command `scan` takes every structure of the age on four points p_0 < p_1 < z < z' and the vector

    u = (p_0, z) - (p_1, z) - (p_0, z') + (p_1, z').

It keeps the structures in which the four pairs lie in one orbit Q. Every vector of BLin_F(Q) with atoms in a set of four points is a multiple of such a vector u: the sums over the pairs with a fixed first entry and over the pairs with a fixed second entry are 0, so the coefficients of (p_0, p_1) and (z, z') are 0, and the other four coefficients are λ, -λ, -λ, λ.
With i = 2, the atom z, the slice w = p_0 - p_1 and P = {p_0, p_1}, the first column of the table is the hypothesis (i) of G2. The second column is the same hypothesis for i = 1 (the atom p_0, the slice z - z', the twin p_1).
The third column is the smallest number k such that u is a combination of cogs inside a window with k more points. The search is complete for k = 0 and k = 1. For k = 2 the program visits BUDGET random windows (the last argument of the command); a window that it finds is a certificate.
The fourth column says if u is a combination of cogs with the atoms z, z' at position 2, inside a window with at most one more point (complete search).

    ./target/release/examples/gap2_slice scan hypergraph q 2000

    random ordered 3-uniform hypergraph | d = 2 | Q | all structures on p0 < p1 < z < z'
    structures: 16 | the four pairs are not in one orbit: 0
    | z' has the type of z over {p0, p1} | p0 has the type of p1 over {z, z'} | smallest number of more points for a combination of cogs | with at most one more point, cogs with the atoms z, z' at the second position suffice | structures |
    |---|---|---|---|---|
    | false | false | 2 | false | 4 |
    | false | true | 1 | true | 4 |
    | true | false | 1 | false | 4 |
    | true | true | 0 | true | 4 |

    ./target/release/examples/gap2_slice scan hypergraph-two-orders q 5000

    random 3-uniform hypergraph with two linear orders | d = 2 | Q | all structures on p0 < p1 < z < z'
    structures: 384 | the four pairs are not in one orbit: 256
    | z' has the type of z over {p0, p1} | p0 has the type of p1 over {z, z'} | smallest number of more points for a combination of cogs | with at most one more point, cogs with the atoms z, z' at the second position suffice | structures |
    |---|---|---|---|---|
    | false | false | 2 | false | 32 |
    | false | true | 1 | true | 32 |
    | true | false | 1 | false | 32 |
    | true | true | 0 | true | 32 |

The commands with the fields `2` and `3` give the same tables. A run for H takes 0.2 seconds. A run for H2 takes about 30 seconds.
Without the last argument (`scan hypergraph q`), the first row of the table reads "more than 1 (windows with 2 more points not searched)"; the other rows do not change.

What the tables say:
- *Rows 3 and 4 (hypothesis (i) holds).* In all 8 structures of H and all 64 structures of H2, u is a combination of cogs inside a window with at most one more point. This is the statement of G2 for all squares on four points. It agrees with Proposition 3.4 (the point z_1 of the chain is the one more point).
- *Row 3 (hypothesis (i) holds; p_0 and p_1 have different types over {z, z'}).* The cogs with the atoms z, z' at position 2 do not suffice, in every window with at most one more point. This agrees with Lemma 1.2: the part of the slice p_0 - p_1 on the G_({z, z'})-orbit of p_0 is p_0, which is not balanced. The example of Section 3.2 is one of these structures.
- *Columns 2 and 4 are equal in every row.* So, for squares on four points, the necessary condition of Lemma 1.2 is also sufficient.
- *Row 2* is row 3 with the two positions exchanged. It is an instance of G2 with i = 1.
- *Row 1* is not an instance of G2: the hypothesis (i) fails for both positions. The vector u is balanced. So this row is a test of the main step MS(S, 2) for S empty. For H this is HEX Theorem 2.6 (CITED). For H2 the main step is OPEN (Section 3.1); the row says that it holds for all balanced vectors with atoms in four points.

### 5.4 Tests of the definition of H2

The structure H2 is defined in the program (the type `HypergraphTwoOrders`). These commands test the definition.

    ./target/release/examples/gap2_slice check age

    random 3-uniform hypergraph with two linear orders
      structures with 0, 1, ... points: [1, 1, 2, 12, 384]
      closed under substructures up to 4 points: true

The numbers are k! * 2^binom(k, 3) for k = 0, ..., 4, as they must be.

    ./target/release/examples/gap2_slice check amalgamation 2

    random 3-uniform hypergraph with two linear orders
      one-point amalgamation over bases with at most 2 points: amalgamation true, strong true (0.1 s)

    ./target/release/examples/gap2_slice check primitive 1

    random 3-uniform hypergraph with two linear orders
      primitive on tuples of length 1: true (1 orbits, at most 5 orbitals, 0.0 s)

Not finished: the commands `check amalgamation 3` and `check primitive 2` did not end within 300 seconds (exit status 124 of `timeout`). I ran these two commands with earlier builds of the program; the code of the command `check` is the same in the final version. So the hypothesis (H2) for the structure H2 is COMPUTED for tuples of length 1 only. Strong amalgamation for all bases is Lemma 3.1 (a) (PROVED).

### 5.5 Summary: claims and computations

| Claim | Where | Computation | Kind of evidence |
|---|---|---|---|
| The hypotheses of G2 hold in the two examples (the parts "balanced", "one orbit" and (i)) | Propositions 3.2 (a), 3.3 (a) | 5.1, 5.2 | exact |
| u is a sum of two cogs that use a third point z_1 | Propositions 3.2 (c), 3.3 (c); Section 0, items 4 and 5 | 5.1, 5.2: "u = c1 + c2: true", three places of z_1 | exact; holds over every field |
| u is not the cog of the pair with the atoms z, z' | Propositions 3.2 (b), 3.3 (b) | 5.1, 5.2 | exact |
| u is not a combination of cogs with the atoms z, z' at position i | Lemma 1.2; Propositions 3.2 (b), 3.3 (b); Section 0, item 4 | 5.1, 5.2 (last lines); 5.3 (column 4, rows 1 and 3) | complete for d = 2 and windows with at most one more point; random samples otherwise; the general claim is PROVED, not computed |
| v and v' are not cogs; u is not a combination of cogs with atoms in X | Proposition 3.2 (d) | 5.1, 5.2 | exact; holds over every field, because X contains no cog |
| The statement of G2 holds for all squares on four points with hypothesis (i) (rows 3 and 4: i = 2; row 2: i = 1) | Proposition 3.4 for m = 2, S empty; Section 0, items 4 and 5 | 5.3, rows 2, 3, 4 | exact certificates, over Q, F_2, F_3 |
| H2 is given by a class that is closed under substructures and has strong amalgamation | Lemma 3.1 (a) | 5.4 | up to 4 points; bases with at most 2 points |

No output contradicts a claim of the report.

### 5.6 Limits of the computations

- A line "false" or "0 of them" is a statement about the windows that the program searched. The report uses such lines only as a test of statements that it proves (Lemma 1.2), and for Proposition 3.2 (d), where the window is fixed.
- The command `scan` covers d = 2 and S empty only. It does not test Proposition 3.4 for m >= 3, for a set S that is not empty, or for a slice that is a sum of several cogs.
- In the runs for H2 the two examples have the second order equal to the first order. The command `scan` covers all second orders.
- The fields are Q, F_2 and F_3.
- The program has one more command, `mainstep`. This report does not use it.
- The program relies on Lemma 3.1 (b): it takes the translates of the cog types as the cogs. If Lemma 3.1 (b) is wrong, the lines on cogs lose their meaning.

---

## 6. What I did not check

- [G], Proposition 5.4 (a) (A_4 is homogeneous; an automorphism of A_4 maps C to C or C^rev): I read the proof and found no error. I did not check [R], Section 5 (A_1 exists, is homogeneous and has (H1)) again; three checks of [R] exist.
- EV Theorems 1.7 and 1.8 are CITED. I read their statements in the text file of EV.
- The theorem of Bodirsky is CITED from its abstract. I did not read the paper. No result of this report depends on it; it only says that H2 is a structure of R4.
- For H2 to be a structure of R4 with d >= 2, it must also be primitive on tuples up to length d (H2). This is COMPUTED for tuples of length 1 only (Section 5.4). The test for length 2 did not end within the time limit, and I did not prove (H2) for H2. No result of this report depends on it.
- The computations have the limits of Section 5.6: d = 2 and S empty for the complete searches, three fields, and random samples of windows where the output does not say "all".
- HEX Theorem 2.6 is CITED for MS in H with m >= 2. Propositions 3.2, 3.3 and 3.4 do not depend on it, except through the hypothesis MS(S u {z}, m - 1) of Proposition 3.4.
- I did not prove MS for H2 with m >= 2.
- G2b for general Ramsey structures, and for structures of arity 3 with (H1) that are not Ramsey structures, is OPEN.
- Whether every structure with (H1) has a G_z-invariant twin type is OPEN. All structures named in [G] have one.
