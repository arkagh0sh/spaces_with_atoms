# Refutation of Conjecture 2.14 by structures without free amalgamation

Status words: **PROVED** (this report gives a complete argument), **CITED**
(with the place in a paper), **COMPUTED** (with the exact command in
Section 9), **OPEN**.

## 1. Result

**Conjecture 2.14 is false for d = 2.** This report gives three
counterexamples. Each one has a complete proof, and the program confirms each
one by a complete search.

| No. | structure A | relations | field F | proof | program |
|---|---|---|---|---|---|
| 1 | a generic circular order with an independent generic linear order | C (arity 3), `<` | every field | Theorem 5.3 | not exact over F_2, F_3, F_5, Q |
| 2 | the local order S(2) with an independent generic linear order | E (arity 2), `<` | every field | Theorem 6.6 | not exact over F_2, F_3, F_5, Q |
| 3 | the generic two-graph with an independent generic linear order | R (arity 3), `<` | every field of characteristic 2 | Theorem 7.3 | not exact over F_2 |

No structure has free amalgamation. Structure 2 has a binary language.

In each case the subspace and the witness have the same form. For points
x < y < z let

    bd(x, y, z) = (y, z) - (x, z) + (x, y),

and let D be the space of the vectors v whose row sum and column sum agree at
every point (Notation 2.1). The structure has an invariant function T on
increasing triples, with values 0 and 1. There is an invariant linear function
phi_T on D with phi_T(bd(x, y, z)) = T(x, y, z). The subspace is
W = { v in D : phi_T(v) = 0 }. The local closure of W is D. The witness is
bd(x, y, z) for one triple with T(x, y, z) = 1. Its support has three points.

| No. | T(x, y, z) = 1 for x < y < z if and only if |
|---|---|
| 1 | C(x, y, z) |
| 2 | at least two of the arcs (x, y), (y, z), (z, x) are in E |
| 3 | {x, y, z} is in R |

The common cause is Theorem 2.5: the function T is a 2-cocycle, and it is not
the coboundary of an invariant function on pairs. The hypotheses (H1) and (H2)
do not exclude this.

The six arguments that a counterexample needs are in the following places.

| argument | structure 1 | structure 2 | structure 3 |
|---|---|---|---|
| (i) homogeneous, age with amalgamation | K_1, Lemma 5.1, Lemma 3.2 (a) | K_2, Lemma 6.2, Lemma 3.2 (a) | K_3, Lemma 7.1, Lemma 3.2 (a) |
| (ii) (H1) | Lemma 5.2 | Lemma 6.4 | Lemma 7.2 |
| (iii) (H2) for lengths 0, 1, 2 | Lemma 5.2 | Lemma 6.4 | Lemma 7.2 |
| (iv) W is an equivariant subspace | Theorem 5.3 with Theorem 2.5 | Theorem 6.6 with Theorem 2.5 | Theorem 7.3 with Theorem 2.5 |
| (v) the witness is in the local closure; all sets E_Q | Theorem 5.3 | Theorem 6.6 | Theorem 7.3 |
| (vi) the witness is not in W | phi_T is 0 on W and 1 on the witness | the same | the same |

For length 0, the set binom(A, 0) has one element, so (H2) is trivial.

Further results:

- For d <= 1 the claim of the conjecture is true (Proposition 10.1, PROVED).
- In structures 1 and 3, an alternating sum over a square is in the local
  closure of the span of the other squares, but not in this span. In
  structure 2, a hexagon is a balanced vector that is not a combination of
  squares (Section 8, PROVED). So the step "cogs span the balanced vectors"
  of YBK (Theorem 8.12) has no analogue here.
- The obstruction of Theorem 2.5 is a finite linear computation on the
  structures with at most 4 points. It vanishes for all structures of the
  earlier experiments and for four more structures of the hints (Section 9.6,
  COMPUTED). For these structures I found no counterexample.

## 2. The obstruction

### Notation 2.1

A is a countably infinite homogeneous structure with a linear order `<`, and
G = Aut(A). F is a field. All vectors are in Lin_F binom(A, 2). A *pair* is an
element (x, y) of binom(A, 2), so x < y. A *triple* is an element of
binom(A, 3). For a vector v and a point x:

    r_x(v) = sum of v(x, y) over all y > x      (row sum),
    c_x(v) = sum of v(w, x) over all w < x      (column sum),
    D = { v : r_x(v) = c_x(v) for every point x }.

For an orbit O of pairs, r^O_x(v) and c^O_x(v) are the same sums over the pairs
in O only. The local coefficients for d = 2 are:

- m = 2, Q = O an orbit of pairs: I_2(O) = {(O, id)}, and v|_O(b) = v(b);
- m = 1, Q an orbit of points: v|_Q(b) has the entry r^O_b(v) for (O, iota_1)
  and the entry c^O_b(v) for (O, iota_2), where iota_1(1) = 1 and
  iota_2(1) = 2, for all (O, iota) in I_2(Q);
- m = 0: v|_Q() has one entry for each orbit O of pairs: the sum of v over O.

For a function e on pairs, (delta e)(x, y, z) = e(y, z) - e(x, z) + e(x, y).
A function T from binom(A, 3) to F is a *cocycle* if, for all x < y < z < w,

    T(y, z, w) - T(x, z, w) + T(x, y, w) - T(x, y, z) = 0.

A function on pairs or triples is *invariant* if it is constant on every orbit
of G.

Three facts follow directly from the definitions (PROVED):

- (a) D is an equivariant subspace: r_{g x}(g v) = r_x(v) and
  c_{g x}(g v) = c_x(v), since g preserves `<`.
- (b) bd(x, y, z) is in D: its row sums at x, y, z are 0, 1, 0, and its
  column sums are 0, 1, 0.
- (c) delta e is a cocycle for every e: in the sum of the four terms, each
  value e(., .) occurs twice with opposite signs.

### Lemma 2.2 (cone) — PROVED

Let v be in D, and let p be a point below all points of the pairs in the
support of v. Then v is the sum of v(x, y) bd(p, x, y) over all pairs (x, y).

*Proof.* The proof expands the sum. We have
bd(p, x, y) = (x, y) - (p, y) + (p, x). So the sum is
v - sum_y c_y(v) (p, y) + sum_x r_x(v) (p, x). The coefficient of (p, x) is
r_x(v) - c_x(v) = 0. ∎

### Lemma 2.3 (independence of the apex) — PROVED

Let T be a cocycle, let v be in D, and let p and q be points below the
support of v. Then sum v(x, y) T(p, x, y) = sum v(x, y) T(q, x, y).

*Proof.* The proof uses the cocycle equation for q < p < x < y. Let q < p.
The equation gives T(p, x, y) - T(q, x, y) = T(q, p, x) - T(q, p, y). So the
difference of the two sums is
sum_x T(q, p, x) r_x(v) - sum_y T(q, p, y) c_y(v) = 0, since v is in D. ∎

Suppose that A has no algebraicity. Then A has no least element (a least
element is fixed by G, so its orbit is finite). So every finite set has a
point below it. For a cocycle T and v in D we define

    phi_T(v) = sum of v(x, y) T(p, x, y) over all pairs (x, y),

for any point p below the support of v. By Lemma 2.3 this does not depend on
p. The map phi_T is linear on D: for two vectors, use one point p below both
supports.

### Lemma 2.4 (properties of phi_T) — PROVED

Let A have no algebraicity, and let T be a cocycle.

- (a) phi_T(bd(x, y, z)) = T(x, y, z) for every triple.
- (b) If T is invariant, then phi_T(g v) = phi_T(v) for all g in G, v in D.
- (c) If T = delta e for a function e on pairs (invariant or not), then
  phi_T(v) = sum of v(x, y) e(x, y) for every v in D.

*Proof.* Each part is a direct computation. (a) For p < x the value is
T(p, y, z) - T(p, x, z) + T(p, x, y), which is T(x, y, z) by the cocycle
equation for p < x < y < z. (b) If p is below the support of v, then g(p) is
below the support of g v. So phi_T(g v) = sum v(x, y) T(g p, g x, g y)
= sum v(x, y) T(p, x, y). (c) Let psi(v) = sum v(x, y) e(x, y). Then
psi(bd(p, x, y)) = (delta e)(p, x, y) = T(p, x, y). Apply psi to the formula
of Lemma 2.2. ∎

### Theorem 2.5 (cocycle obstruction) — PROVED

Let A be a homogeneous structure with a linear order and with no algebraicity.
Let T be an invariant cocycle with values in F. Suppose that T is not
delta e for any invariant function e on pairs. Let

    W_T = { v in D : phi_T(v) = 0 }.

Then W_T is an equivariant subspace, the local closure of W_T is D, and
W_T != D. Every u in D with phi_T(u) != 0 is in the local closure and not in
W_T; for example u = bd(s) for a triple s with T(s) != 0.

*Proof.* The proof has four steps.

1. W_T is equivariant, by fact (a) and Lemma 2.4 (b).
2. W_T != D. We have T != 0, since 0 = delta 0. Take a triple s with
   T(s) != 0. Then bd(s) is in D and phi_T(bd(s)) != 0 by Lemma 2.4 (a).
3. The local closure is contained in D. Let Q be an orbit of points. The
   linear function "sum of the entries (O, iota_1) minus sum of the entries
   (O, iota_2)" on F^{I_2(Q)} maps v|_Q(b) to r_b(v) - c_b(v). It vanishes on
   E_Q, since W_T is contained in D. So it vanishes on v|_Q(b) for every v in
   the local closure.
4. D is contained in the local closure. Let u be in D and not in W_T.
   Suppose that u is not in the local closure. Then there are m, Q, b with
   u|_Q(b) not in E_Q. Take a linear function lambda on F^{I_2(Q)} that
   vanishes on E_Q and not on u|_Q(b). Let psi(v) = lambda(v|_Q(b)). Then psi
   is linear, psi vanishes on W_T, and psi(u) != 0. Since D = W_T + F u, we
   get psi = c phi_T on D, with c = psi(u) / phi_T(u) != 0.
   - Case m = 0. Then psi(v) is the sum of lambda_O v(a) over all orbits O
     and all a in O. Let e(a) = lambda_O / c for a in O. Then e is invariant,
     and T(s) = phi_T(bd(s)) = psi(bd(s)) / c = (delta e)(s) for every triple
     s. This contradicts the hypothesis.
   - Case m = 1 or m = 2. Then psi(v) depends only on the coefficients of the
     pairs that contain the point b_1. So psi(bd(s)) = 0, and hence T(s) = 0,
     for every triple s that does not contain b_1. Let s be a triple that
     contains b_1. Since A has no algebraicity, some g in G fixes the other
     two points of s and moves b_1. Then g(s) does not contain b_1, and
     T(s) = T(g s) = 0. So T = 0 = delta 0, a contradiction. ∎

### Remark 2.6 (a finite test)

Orbits of increasing k-tuples of a homogeneous structure are the isomorphism
types of the structures of the age with k points. So the invariant cocycles
and the functions delta e with e invariant are the solutions of finitely many
linear equations, indexed by the structures with at most 4 points. Let H^2 be
the quotient of the two spaces. Theorem 2.5 says: if A has no algebraicity and
H^2 != 0 over F, then the claim of the conjecture fails for d = 2 and F.
Section 9.6 gives dim H^2 for 15 structures (COMPUTED).

## 3. Tools for the hypotheses

### Lemma 3.1 (linear orders) — PROVED

Let L_1 and L_2 be linear orders on finite sets B_1 and B_2 that agree on the
intersection of B_1 and B_2. Then some linear order on the union extends both.

*Proof.* The proof is by induction on the number of points of B_2 outside B_1.
If there is none, L_1 works. Otherwise take b in B_2 outside B_1, and let L' be
a linear order on B_1 and B_2 \ {b} that extends L_1 and L_2. Let M be the set
of the points of B_2 below b in L_2. In L', every point of M is below every
point of B_2 above b. Put b directly above the greatest point of M in L' (at
the bottom if M is empty). ∎

### Lemma 3.2 (Fraisse limits) — CITED and PROVED

Let K be a class of finite structures in a finite relational language. Suppose
that K is closed under isomorphism and substructures, contains structures of
every finite size, and has strong amalgamation: for B_1, B_2 in K whose
intersection induces the same substructure in both, there is a structure in K
on the union of B_1 and B_2 that induces B_1 and B_2.

- (a) CITED (Fraisse's theorem: KPT05, Theorem 2.2; Cam13, Theorem 3; Hodges,
  Model Theory, Theorem 7.1.2). There is a countably infinite homogeneous
  structure A whose finite substructures are, up to isomorphism, the members
  of K. It is unique up to isomorphism.
- (b) PROVED (extension property). If B is a finite subset of A and C in K
  contains A|_B, then some embedding of C into A fixes every point of B.
- (c) PROVED. A has no algebraicity.

*Proof.* (b) C is isomorphic to a finite substructure of A, by a map f. The
map f(x) -> x, for x in B, is an isomorphism between finite substructures of
A. By homogeneity some g in Aut(A) extends it. Then g f is the embedding.
(c) Let S be finite, a outside S, and n >= 1. By strong amalgamation, applied
n - 1 times over S, there is a structure C_n in K that contains A|_{S + a}
and n distinct points a = a_1, ..., a_n outside S such that the map that
fixes S and maps a_i to a is an isomorphism. By (b), C_n embeds in A over
S + a. By homogeneity, the images of a_1, ..., a_n are in the orbit of a
under the pointwise stabiliser of S. ∎

Part (c) is one direction of Theorem 1.28 of the note (Bod12, Theorem 3.2.3;
Cam13, Proposition 10).

### Lemma 3.3 (primitive on points) — PROVED

If binom(A, 1) is one orbit and binom(A, 2) is one orbit, then every invariant
equivalence relation on A is equality or has one class.

*Proof.* If x and y are equivalent and x < y, then all pairs are in the orbit
of (x, y). So all points are equivalent. ∎

### Lemma 3.4 (primitive on pairs) — PROVED

Let A be homogeneous with a linear order and with no algebraicity. Suppose
that A is primitive on tuples up to length 1. Let O be an orbit of pairs with
the following two properties.

- (C1) For every triple (x, y, z) with (x, y), (x, z) in O, and for all
  pairs (x', y'), (x', z') in O with y' != z', there is a point w such that
  (x', y', w) and (x', z', w) are triples in the orbit of (x, y, z).
- (C2) For every triple (x, y, z) with (x, z), (y, z) in O, and for all
  pairs (x', z'), (y', z') in O with x' != y', there is a point w such that
  (w, x', z') and (w, y', z') are triples in the orbit of (x, y, z).

Then every invariant equivalence relation ~ on O is J-equality for some J.

*Proof.* The proof has three steps. Let ~ be different from equality.

Step 1: ~ relates two distinct pairs with the same first entry, or two
distinct pairs with the same second entry. Take distinct (a, a') ~ (b, b').
If a = b or a' = b', we are done. Otherwise, if a' is not b: a' is outside
S = {a, b, b'}, so some g fixes S pointwise and moves a'. Then
(a, g a') ~ (b, b') ~ (a, a'). If a' = b: then b' is outside {a, a'}, and
some g fixes a and a' and moves b'. Then (b, g b') ~ (a, a') ~ (b, b').

Step 2: if (x, y) ~ (x, z) with y < z, then ~ contains {1}-equality. Let
(x', y'), (x', z') be in O with y' != z'. Take w from (C1), and g, h in G
with g(x, y, z) = (x', y', w) and h(x, y, z) = (x', z', w). Then
(x', y') ~ (x', w) ~ (x', z'). In the same way, (C2) shows: if two distinct
pairs with the same second entry are related, then ~ contains {2}-equality.

Step 3. Suppose that ~ contains {1}-equality and is not equal to it. The set
P of the first entries of the pairs in O is an orbit of points. Call two
points of P related if some pair with the first one as first entry is
~-related to some pair with the second one as first entry. This is an
invariant equivalence relation on P, and it is not equality. So it has one
class, and ~ has one class: it is J-equality for the empty set J. The same
holds for {2}-equality. By Step 1, one of the two cases applies. ∎

## 4. Circular orders

### Definition 4.1

Let L be a linear order on a set X. Then C_L is the set of all triples
(x, y, z) of points of X such that x L y L z, or y L z L x, or z L x L y. A
*circular order* on X is a relation of the form C_L. A *cut* of a circular
order C is a linear order L with C_L = C. We write [P] for 1 if P holds and
for 0 otherwise.

### Lemma 4.2 (indicator formula) — PROVED

Let L be a linear order on X, and s(x, y) = [x L y]. For distinct x, y, z:

    [C_L(x, y, z)] = s(x, y) + s(y, z) - s(x, z).

So exactly one of C_L(x, y, z) and C_L(x, z, y) holds. If `<` is a second
linear order on X, then T(x, y, z) = [C_L(x, y, z)], for x < y < z, is
delta e for e(x, y) = [x L y]. In particular T is a cocycle (fact (c)).

*Proof.* The proof checks the six orders of x, y, z under L. The right side
is 1 for x L y L z, y L z L x, z L x L y, and 0 for x L z L y, y L x L z,
z L y L x. The sum of the right sides for (x, y, z) and (x, z, y) is
s(y, z) + s(z, y) = 1. ∎

### Lemma 4.3 (the cut at a point) — PROVED

Let C be a circular order on X and p in X. Define L_p as follows: p is the
least element, and y L_p z if and only if C(p, y, z), for y, z != p. Then L_p
is a cut of C. It is the only cut of C with least element p.

*Proof.* The proof rotates a cut. Let L be a cut of C, and let M be the set of
the points below p in L. Let L* be the order "first the points outside M,
then the points of M", with the order L inside each part. Then
[x L* y] - [x L y] = [y in M] - [x in M] for all x != y. So the right side of
Lemma 4.2 is the same for L and L*, and C_{L*} = C. The least element of L* is
p. For a cut L' with least element p and y, z != p: C(p, y, z) holds if and
only if y L' z, by Definition 4.1. So L' = L_p. ∎

### Corollary 4.4 — PROVED

Let C be a ternary relation on a set A whose restriction to every finite
subset is a circular order. Then C is a circular order on A.

*Proof.* Fix p and define L_p as in Lemma 4.3. The statements "L_p is a linear
order" and "C_{L_p} = C" speak about at most three points besides p. They hold
in the restriction of C to these points and p, by Lemma 4.3. ∎

## 5. Counterexample 1: a circular order and a linear order

Let K_1 be the class of all finite structures (X, C, <) such that `<` is a
linear order on X and C is a circular order on X.

### Lemma 5.1 — PROVED

K_1 is closed under isomorphism and substructures and has strong
amalgamation.

*Proof.* The restriction of C_L to a subset Y is the circular order of the
restriction of L. For amalgamation, let B_1, B_2 be in K_1 with intersection
B_0. If B_0 has a point p, let L_i be the cut at p of the circular order of
B_i. By Lemma 4.3, L_1 and L_2 agree on B_0. If B_0 is empty, take any cuts.
By Lemma 3.1 there is a linear order L on the union that extends L_1 and L_2.
Then C_L induces the circular orders of B_1 and B_2. Lemma 3.1 also gives the
order `<`. ∎

Let **A_1 = (A, C, <)** be the homogeneous structure with age K_1
(Lemma 3.2 (a)). It satisfies the setting of the conjecture: two relations, one
of them a linear order. It has no free amalgamation, since C holds for every
set of three points in one of the two directions.

### Lemma 5.2 (hypotheses) — PROVED

A_1 has no algebraicity (H1), and A_1 is primitive on tuples up to length 2
(H2 for d = 2).

*Proof.* (H1) is Lemma 3.2 (c). For (H2): C has no tuple with a repeated
point. So binom(A, 1) is one orbit, and O = binom(A, 2) is one orbit. By
Lemma 4.2, the structure on x < y < z is determined by [C(x, y, z)]. Length 1
is Lemma 3.3. For length 2 we check (C1) and (C2) of Lemma 3.4.

(C1) Let t = [C(x, y, z)], and let x' < y', x' < z' with y' != z'. Let L be
the cut at x' of C on {x', y', z'}. Add a new point w that is the greatest
point for `<`. If t = 1, put w at the top of L. Then C_L(x', y', w) and
C_L(x', z', w) hold. If t = 0, put w directly above x' in L. Then
C_L(x', w, y') and C_L(x', w, z') hold, so C_L(x', y', w) and C_L(x', z', w)
fail. The new structure is in K_1. By Lemma 3.2 (b) the point w exists in A.
The triples (x', y', w) and (x', z', w) have the value t, so they are in the
orbit of (x, y, z).

(C2) Let t = [C(x, y, z)], and let x' < z', y' < z'. Let L be the cut at z'.
Add w as the least point for `<`. Note that C(w, x', z') is C(z', w, x'). If
t = 1, put w directly above z' in L; if t = 0, put w at the top of L. ∎

### Theorem 5.3 — PROVED

Let F be any field, and let T(x, y, z) = [C(x, y, z)] for x < y < z in A_1.
Let W = { v in D : phi_T(v) = 0 }. Let x < y < z with C(x, y, z), and
u = bd(x, y, z). Then W is an equivariant subspace of Lin_F binom(A_1, 2), the
vector u is in the local closure of W, and u is not in W. So the claim of
Conjecture 2.14 fails for A_1, d = 2 and F.

*Proof.* The proof verifies the hypotheses of Theorem 2.5 and then computes
every set E_Q directly.

*T is an invariant cocycle.* T is invariant since G preserves C. By
Corollary 4.4, C has a cut L on A. By Lemma 4.2, T = delta e for
e(x, y) = [x L y].

*T is not delta e for an invariant e.* There is one orbit of pairs. So an
invariant e is a constant c, and delta e = c - c + c is constant. But T takes
the values 0 and 1.

So Theorem 2.5 applies: W is equivariant, and u is not in W, since
phi_T(u) = T(x, y, z) = 1.

*The sets E_Q.* Let x' < y' < z' with C(x', z', y'), and g = bd(x', y', z').
Then phi_T(g) = 0, so g is in W.

- E_O = F, since g has the coefficient 1 at (x', y').
- E_{Q_1} = F (1, 1), in the coordinates (r_b, c_b). It is contained in
  F (1, 1) since W is in D. The local coefficient of g at y' is (1, 1).
- E_{Q_0} = F, since the sum of the coefficients of g is 1.

So the local closure of W is { v : r_b(v) = c_b(v) for all b } = D, and u is
in D by fact (b). ∎

By Lemma 2.4 (c), phi_T(v) is the sum of v(x, y) over the pairs with x L y,
for any cut L of C. COMPUTED: Section 9.2.

## 6. Counterexample 2: the local order and a linear order

This structure has a binary language.

A *presentation* of a tournament (X, E) on a finite set X is a pair (L, c),
where L is a linear order on X and c maps X to {0, 1}, such that for all
distinct x, y:

    (R)  (x, y) in E  iff  (c(x) = c(y) and x L y) or (c(x) != c(y) and y L x).

A *local order* is a finite tournament with a presentation. Every pair (L, c)
is the presentation of exactly one tournament.

Remark (not used in the proofs). Put the point x with rank i in L, among n
points, at the angle (i + n c(x)) / (2 n) turns on a circle. Then (x, y) is in
E if and only if the counterclockwise angle from x to y is less than a half
turn. Conversely, for points on a circle with no two points equal or
antipodal, the colour "the angle is at least a half turn" and the order of
the angles modulo a half turn are a presentation of this tournament. So the
local orders are the tournaments of entry 8 of Table 1.1 of the note.

Let K_2 be the class of all finite structures (X, E, <) such that `<` is a
linear order on X and (X, E) is a local order.

Every tournament on three points is a local order (PROVED). For a tournament
with arcs (x, y), (y, z), (x, z), take the order x, y, z and the colour 0 for
all points. For a tournament with arcs (x, y), (y, z), (z, x), take the order
x, z, y, the colour 1 for z, and the colour 0 for x and y.

### Lemma 6.1 (normal form) — PROVED

Let (X, E) be a local order and p in X. There is exactly one presentation
(L, c) in which p is the least element of L and c(p) = 0. In it, c(x) = 0 if
and only if (p, x) is in E, for x != p.

*Proof.* The proof rotates a presentation. Let (L, c) be a presentation, and
let M be the set of the points below p. Let L* be "first the points outside
M, then the points of M", and let c* be c outside M and 1 - c on M. For two
points on the same side, nothing changes. For x outside M and y in M, the
order and the equality of colours both change, so (R) gives the same E. If
c*(p) = 1, replace c* by 1 - c*. For uniqueness: (R) for the pair (p, x)
gives the formula for c, and then (R) gives L. ∎

### Lemma 6.2 — PROVED

K_2 is closed under isomorphism and substructures and has strong
amalgamation.

*Proof.* A restriction of a presentation is a presentation. Let B_1, B_2 be in
K_2 with intersection B_0. If B_0 has a point p, take the presentations
(L_i, c_i) of Lemma 6.1 for p. By the uniqueness in Lemma 6.1, applied to
B_0, they agree on B_0. If B_0 is empty, take any presentations. Let L extend
L_1 and L_2 (Lemma 3.1), and let c be the union of c_1 and c_2. The tournament
with the presentation (L, c) induces B_1 and B_2. Lemma 3.1 also gives `<`. ∎

Let **A_2 = (A, E, <)** be the homogeneous structure with age K_2. For a
tournament, let C_E be the set of the triples (x, y, z) of distinct points
such that at least two of (x, y), (y, z), (z, x) are in E.

### Lemma 6.3 (the circular order of a local order) — PROVED

Let (L, c) be a presentation of (X, E). Let L° be the linear order "first the
points of colour 0, then the points of colour 1", with the order L inside
each colour. Then C_E is the circular order of L°.

*Proof.* The proof checks the colours of x, y, z. Both relations are invariant
under cyclic rotation of (x, y, z). Let s(x, y) = [x L° y] and
a(x, y) = [(x, y) in E]. By Lemma 4.2, [C_{L°}(x, y, z)] = N - 1 with
N = s(x, y) + s(y, z) + s(z, x).

- All colours equal. Then a = s on the three pairs, N is 1 or 2, and
  [a(x, y) + a(y, z) + a(z, x) >= 2] = N - 1.
- c(x) = c(y) != c(z) (the other cases are rotations). Then
  {s(y, z), s(z, x)} = {0, 1}, so N - 1 = s(x, y) = [x L y]. By (R),
  a(x, y) = [x L y], a(y, z) = [z L y], a(z, x) = [x L z]. If x L y, at least
  one of z L y and x L z holds, so the sum is at least 2. If y L x, at most
  one of them holds, so the sum is at most 1. ∎

So C_E is a circular order on every finite subset of A_2, and Aut(A_2)
preserves C_E.

### Lemma 6.4 (hypotheses) — PROVED

A_2 has no algebraicity (H1), and A_2 is primitive on tuples up to length 2
(H2 for d = 2).

*Proof.* (H1) is Lemma 3.2 (c). For (H2), note that binom(A, 1) is one orbit,
and that binom(A, 2) has two orbits: O_+ (x < y and (x, y) in E) and O_-
(x < y and (y, x) in E). In all constructions below we add a point w to a
finite substructure. We give w a colour and a place in the presentation of
Lemma 6.1 for a base point, and we make w the greatest or the least point for
`<`. The result is in K_2, so w exists in A by Lemma 3.2 (b).

*Length 1.* Let ~ be an invariant equivalence relation on A, not equality.
Then ~ contains O_+ or O_-. Let x < y, with base point x.
If ~ contains O_+: we need w > y with (x, w), (y, w) in E. If (x, y) is in
E, give w the colour 0 and the top place. If (y, x) is in E, then c(y) = 1;
give w the colour 0 and a place between x and y. Then x ~ w ~ y.
If ~ contains O_-: we need w > y with (w, x), (w, y) in E. Give w the colour
1; put w at the top if c(y) = 0, and between x and y if c(y) = 1.
So ~ has one class.

*Length 2.* We check (C1) and (C2) of Lemma 3.4 for O_+ and O_-. A structure
on three points u_1 < u_2 < u_3 is determined by its three arcs. In (C1) the
new point w takes the role of z in the model triple (x, y, z), and the base
point is x'. In (C2) it takes the role of x, and the base point is z'. The
two given points are y', z' in (C1) and x', y' in (C2). In the model triple,
the point z (or x) is either the head of the arc to the other point that is
not common, or its tail. The point w must be the head of the arcs to both
given points in the first case, and the tail of both in the second case.

| case | base | colour of the two given points | colour of w | place of w if w must be the tail | place of w if w must be the head |
|---|---|---|---|---|---|
| (C1), O_+ | x' | 0 | 0 | directly above x' | top |
| (C1), O_- | x' | 1 | 1 | directly above x' | top |
| (C2), O_+ | z' | 1 | 1 | directly above z' | top |
| (C2), O_- | z' | 0 | 0 | directly above z' | top |

The colours of the given points come from Lemma 6.1. The colour of w gives
the right arc between w and the base point, also by Lemma 6.1. In every row
the two given points and w have the same colour. So by (R) every arc between
them goes from the lower place to the higher place. In (C1) the point w is
the greatest point for `<`, in (C2) the least. So the two new triples are
isomorphic to the model triple. ∎

### Lemma 6.5 — PROVED

Let T(x, y, z) = [C_E(x, y, z)] for x < y < z in A_2. Then T is an invariant
cocycle with values in any field F, and T is not delta e for any invariant e.

*Proof.* T is invariant since C_E is. By Lemma 6.3 and Corollary 4.4, C_E has
a cut on A, so T is a cocycle by Lemma 4.2. An invariant e has a value alpha
on O_+ and a value beta on O_-. Evaluate T = delta e on three structures on
x < y < z:

- arcs (x, y), (y, z), (x, z): T = 1 and delta e = alpha, so alpha = 1;
- arcs (y, x), (z, y), (z, x): T = 0 and delta e = beta, so beta = 0;
- arcs (x, y), (y, z), (z, x): T = 1 and delta e = alpha - beta + alpha = 2.

So 2 = 1 in F, which is false. ∎

### Theorem 6.6 — PROVED

Let F be any field, T as in Lemma 6.5, and W = { v in D : phi_T(v) = 0 }. Let
x < y < z in A_2 with (x, y), (y, z), (x, z) in E, and u = bd(x, y, z). Then W
is an equivariant subspace, u is in the local closure of W, and u is not in
W. So the claim of Conjecture 2.14 fails for A_2, d = 2 and F.

*Proof.* By Lemmas 6.4 and 6.5, Theorem 2.5 applies. So W is equivariant, and
phi_T(u) = T(x, y, z) = 1. We compute the sets E_Q directly. We write a
structure on x' < y' < z' by its arcs. The following vectors bd(x', y', z')
are in W, since T = 0:

- g_1 with arcs (x', y'), (z', y'), (x', z');
- g_2 with arcs (y', x'), (y', z'), (x', z');
- g_3 with arcs (y', x'), (z', y'), (x', z').

Use the coordinates (r^+, c^+, r^-, c^-) for an orbit of points, and
(sum over O_+, sum over O_-) for m = 0.

- E_{O_+} = E_{O_-} = F: g_1 has the coefficient 1 at (x', y') in O_+ and at
  (y', z') in O_-.
- E_{Q_1} = { r^+ + r^- = c^+ + c^- }. It is contained in this space since W
  is in D. The local coefficients of g_1 at y' and z' are (0, 1, 1, 0) and
  (0, -1, 0, 1). The local coefficient of g_2 at x' is (-1, 0, 1, 0). These
  three vectors are independent.
- E_{Q_0} = F^2: g_1 gives (0, 1), and g_3 gives (-1, 2).

So the local closure of W is D, and u is in D. ∎

COMPUTED: Section 9.3.

## 7. Counterexample 3: a two-graph and a linear order

A *two-graph* on X is a set R of 3-subsets of X such that every 4-subset of X
contains an even number of elements of R. As a relation, R(x, y, z) holds if
{x, y, z} has three points and is in R. Let K_3 be the class of all finite
structures (X, R, <) such that `<` is a linear order and R is a two-graph.

### Lemma 7.1 — PROVED

K_3 is closed under isomorphism and substructures and has strong
amalgamation.

*Proof.* The proof passes to graphs. For a function e from the 2-subsets of X
to {0, 1}, let R_e be the set of the 3-subsets on which the sum of e is odd.
Then R_e is a two-graph: in a 4-subset, each 2-subset is in two 3-subsets.
For a two-graph R and a point p, let e_p(x, y) = [R(p, x, y)] and
e_p(p, x) = 0. Then R = R_{e_p}, by the condition on {p, x, y, z}. Now let
B_1, B_2 be in K_3 with intersection B_0. If B_0 has a point p, take e_i = e_p
in B_i; they agree on B_0. If B_0 is empty, take a point p_i in each B_i. Let
e extend e_1 and e_2, with e = 0 on the pairs between the two new parts. Then
R_e induces the two-graphs of B_1 and B_2. Lemma 3.1 gives `<`. ∎

Let **A_3 = (A, R, <)** be the homogeneous structure with age K_3.

### Lemma 7.2 (hypotheses) — PROVED

A_3 has no algebraicity (H1), and A_3 is primitive on tuples up to length 2
(H2 for d = 2).

*Proof.* (H1) is Lemma 3.2 (c). As in Lemma 5.2, binom(A, 1) and binom(A, 2)
are single orbits, and a structure on x < y < z is determined by
t = [R(x, y, z)]. Length 1 is Lemma 3.3. For (C1), let x' < y', x' < z' and
s = [R(x', y', z')]. Add w as the greatest point with
[R(x', y', w)] = [R(x', z', w)] = t and [R(y', z', w)] = s. The 4-subset
contains 2 t + 2 s elements of R, so the structure is in K_3. (C2) is the same
with w as the least point. ∎

### Theorem 7.3 — PROVED

Let F be a field of characteristic 2, and T(x, y, z) = [R(x, y, z)] for
x < y < z in A_3. Let W = { v in D : phi_T(v) = 0 }. Let x < y < z with
R(x, y, z), and u = bd(x, y, z). Then W is an equivariant subspace, u is in
the local closure of W, and u is not in W.

*Proof.* T is invariant. In characteristic 2, the cocycle equation says that
the number of elements of R in a 4-subset is even. As in Theorem 5.3, an
invariant e is constant, delta e is constant, and T is not constant. So
Theorem 2.5 applies. The sets E_Q are as in Theorem 5.3, with a triple
x' < y' < z' outside R: E_O = F, E_{Q_1} = F (1, 1), E_{Q_0} = F (the sum of
the three coefficients of bd is 1). So the local closure is D. ∎

For characteristic different from 2, H^2 = 0 over F_3, F_5 and Q (Section
9.6), and the program finds no instance that is not exact over F_3 (Section
9.5). COMPUTED: Section 9.4.

## 8. Balanced vectors: squares and a hexagon

A vector v is *balanced* if r^O_x(v) = c^O_x(v) = 0 for every orbit O of pairs
and every point x. Let B_O be the space of the balanced vectors with support
in O. In YBK this is BLin_F O (Section 8.1), and their proof needs that B_O is
the span of one orbit of cogs (Theorem 8.12 and the remark after
Definition 8.5). For a < a' < b < b' the *square* is

    sq(a, a'; b, b') = (a, b) - (a, b') - (a', b) + (a', b')
                     = bd(a, a', b') - bd(a, a', b).

So phi_T(sq(a, a'; b, b')) = T(a, a', b') - T(a, a', b) by Lemma 2.4 (a).

### Lemma 8.1 — PROVED

Let O be an orbit of pairs, and let W be a non-zero equivariant subspace of
B_O. Then the local closure of W is B_O.

*Proof.* E_O = F, since W is not zero. E_{O'} = 0 for every other orbit O' of
pairs. All sets E_Q with m <= 1 are zero: the row and column sums vanish, and
the sum over an orbit is the sum of its row sums. These conditions define
B_O. ∎

### Proposition 8.2 (structures 1 and 3) — PROVED

In A_1 (any field) and in A_3 (characteristic 2), let O = binom(A, 2) and
W' = { v in B_O : phi_T(v) = 0 }. A square is in W' if and only if
T(a, a', b) = T(a, a', b'). Both kinds of squares exist. So W' is a non-zero
equivariant subspace, its local closure is B_O, and every square with
T(a, a', b) != T(a, a', b') is in the local closure and not in W'.

In A_1 the squares outside W' are the squares in which a, a' and b, b'
alternate in the circular order. In particular, the span of the squares of
the other kind is an equivariant subspace that does not contain them.

*Proof.* The formula for phi_T of a square and Lemma 8.1 give everything,
except that both kinds exist. In A_1, the cyclic sequence (a, a', b, b')
gives T = 1, 1, and (a, b, a', b') gives T(a, a', b) = 0, T(a, a', b') = 1.
In A_3, the values [R(a, a', b)] and [R(a, a', b')] are arbitrary: choose
[R(a, b, b')] equal to their sum modulo 2 and [R(a', b, b')] = 0. ∎

### Proposition 8.3 (structure 2) — PROVED

In A_2, every square with support in O_+ has phi_T = 0. There are points
a_1 < a_2 < a_3 < b_1 < b_2 < b_3 such that the hexagon

    h = (a_1, b_1) - (a_2, b_1) + (a_2, b_2) - (a_3, b_2) + (a_3, b_3) - (a_1, b_3)

is in B_{O_+} and phi_T(h) = -1. So W' = { v in B_{O_+} : phi_T(v) = 0 } is a
non-zero equivariant subspace, its local closure is B_{O_+}, and h is in the
local closure and not in W'. In particular, h is balanced and is not a linear
combination of squares with support in O_+.

*Proof.* The proof computes T with the rule "at least two of three arcs".
For a square in O_+, the arcs (a, b), (a, b'), (a', b), (a', b') are in E.
So T(a, a', b) = [(a, a') in E] = T(a, a', b'), and phi_T = 0. Such squares
exist (take a transitive tournament).

For h, take the local order on six points with the following presentation:
the order L is a_1, b_3, a_3, b_2, a_2, b_1, and the points a_3 and b_2 have
the colour 1, the other points the colour 0. Let a_1 < a_2 < a_3 < b_1 < b_2
< b_3. This structure is in K_2, so it is a substructure of A_2. (It is the
tournament of the points at the angles 0, 160, 320, 170, 330, 130 degrees, in
the order a_1, a_2, a_3, b_1, b_2, b_3; see the remark before Lemma 6.1.)

By (R), the six pairs of h are in O_+: (a_1, b_1), (a_2, b_1), (a_3, b_2),
(a_1, b_3) have equal colours and the first point is lower in L; (a_2, b_2)
and (a_3, b_3) have different colours and the first point is higher in L.
Every point is in two pairs of h, with opposite signs, at the same entry. So
h is in B_{O_+}. We have

    h = - bd(a_1, a_2, b_1) - bd(a_2, a_3, b_2) + bd(a_1, a_3, b_3) + bd(a_1, a_2, a_3).

By (R), the arcs among a_1, a_2, a_3 are (a_1, a_2), (a_2, a_3) and
(a_3, a_1). Recall that T(x, y, z) = 1 if and only if at least two of (x, y),
(y, z), (z, x) are arcs. The triple (a_1, a_2, b_1) has the arcs (a_1, a_2)
and (a_2, b_1). The triple (a_2, a_3, b_2) has the arcs (a_2, a_3) and
(a_3, b_2). The triple (a_1, a_2, a_3) has all three arcs. So T = 1 on these
three triples. For the triple (a_1, a_3, b_3), only (a_3, b_3) is an arc
among (a_1, a_3), (a_3, b_3), (b_3, a_1). So T = 0 there, and
phi_T(h) = -1 - 1 + 0 + 1 = -1. Lemma 8.1 gives the local closure. ∎

COMPUTED: Sections 9.2 to 9.4.

## 9. Computations

All commands run in `experiments/local-coefficients`. The new file is
`examples/refute_nonfree_cocycle.rs`. It defines the three structures as
implementations of the trait `Theory`, with `is_ramsey` = false. So the
program uses no Ramsey property: the result "Counterexample" means that the
search over all joint types is complete, and that the span of Omega_S of all
translates does not contain the vector.

    cargo build --release --example refute_nonfree_cocycle

### 9.1 The ages and the hypothesis (H2)

    timeout 300 ./target/release/examples/refute_nonfree_cocycle check

    circular order with a linear order
      structures with 0, 1, ... points: [1, 1, 1, 2, 6, 24, 120]; expected [1, 1, 1, 2, 6, 24, 120]; equal: true
      closed under substructures up to 5 points: true
      one-point amalgamation over bases with at most 4 points: amalgamation true, strong true
      primitive on tuples of length 1: true (1 orbits, at most 3 orbitals, 0.0 s)
      primitive on tuples of length 2: true (1 orbits, at most 49 orbitals, 0.0 s)
    local order S(2) with a linear order
      structures with 0, 1, ... points: [1, 1, 2, 8, 48, 384]; expected [1, 1, 2, 8, 48, 384]; equal: true
      closed under substructures up to 4 points: true
      one-point amalgamation over bases with at most 3 points: amalgamation true, strong true
      primitive on tuples of length 1: true (1 orbits, at most 5 orbitals, 0.0 s)
      primitive on tuples of length 2: true (2 orbits, at most 85 orbitals, 0.1 s)
    two-graph with a linear order
      structures with 0, 1, ... points: [1, 1, 1, 2, 8, 64]; expected [1, 1, 1, 2, 8, 64]; equal: true
      closed under substructures up to 5 points: true
      one-point amalgamation over bases with at most 4 points: amalgamation true, strong true
      primitive on tuples of length 1: true (1 orbits, at most 3 orbitals, 0.0 s)
      primitive on tuples of length 2: true (1 orbits, at most 61 orbitals, 0.0 s)

The expected numbers are (k - 1)!, (k - 1)! 2^(k - 1) and 2^((k - 1)(k - 2)/2).
The test of primitivity is the exact test of `src/primitive.rs`.

### 9.2 Structure 1

The instances of Theorem 5.3. The generator is bd of the structure with
three points and T = 0. The set S is a structure with three points, and u is
bd of S.

    timeout 300 ./target/release/examples/refute_nonfree_cocycle boundaries circular

    S: T = 0 | F_2 | generators 1 | S: 3 points | dim local side 1 | u on local side: true | dim certified 1 | dim omega None | joint types 0 | status Certificate | separating function found and checked: not tested | 0.0 s
    S: T = 1 | F_2 | generators 1 | S: 3 points | dim local side 1 | u on local side: true | dim certified 0 | dim omega Some(0) | joint types 796 | status Counterexample | separating function found and checked: true | 0.0 s

The lines for F_3, F_5 and Q are the same (status Counterexample for T = 1,
796 joint types, separating function found and checked: true).

The instances of Proposition 8.2. The generators are the four squares with
T(a, a', b) = T(a, a', b') ("even squares"). The set S is the support of a
square u.

    timeout 300 ./target/release/examples/refute_nonfree_cocycle circular

    even squares: 4, odd squares: 2
    S = even square | F_2 | generators 4 | S: 4 points | dim local side 1 | u on local side: true | dim certified 1 | dim omega None | joint types 0 | status Certificate | separating function found and checked: not tested | 0.0 s
    S = odd square  | F_2 | generators 4 | S: 4 points | dim local side 1 | u on local side: true | dim certified 0 | dim omega Some(0) | joint types 51636 | status Counterexample | separating function found and checked: true | 9.2 s

The output has 6 lines for each of F_2, F_3, F_5, Q: four even squares with
status Certificate, and two odd squares with status Counterexample, 51636
joint types, and separating function found and checked: true.

### 9.3 Structure 2

The instances of Theorem 6.6. The generators are bd of the four structures
with three points and T = 0. The set S is a structure with three points, and
u is bd of S.

    timeout 300 ./target/release/examples/refute_nonfree_cocycle boundaries local-order

    S: T = 0 | F_2 | generators 4 | S: 3 points | dim local side 1 | u on local side: true | dim certified 1 | dim omega None | joint types 0 | status Certificate | separating function found and checked: not tested | 0.0 s
    S: T = 1 | F_2 | generators 4 | S: 3 points | dim local side 1 | u on local side: true | dim certified 0 | dim omega Some(0) | joint types 5552 | status Counterexample | separating function found and checked: true | 0.3 s

For each of F_2, F_3, F_5, Q the output has 8 lines: the four structures with
T = 0 have status Certificate, and the four structures with T = 1 have status
Counterexample (5548 to 5554 joint types) with a separating function found
and checked.

The instance of Proposition 8.3. The generator is one square with support in
O_+. The set S is the support of the hexagon h, and u = h. Each of the three
commands prints three lines: the number of squares, the result for the
hexagon, and a control. The lines for the hexagon are below.

    timeout 300 ./target/release/examples/refute_nonfree_cocycle local-order one 2
    timeout 300 ./target/release/examples/refute_nonfree_cocycle local-order one 3
    timeout 300 ./target/release/examples/refute_nonfree_cocycle local-order one q

    S = hexagon | F_2 | generators 1 | S: 6 points | dim local side 1 | u on local side: true | dim certified 0 | dim omega Some(0) | joint types 241513 | status Counterexample | separating function found and checked: true | 89.7 s
    S = hexagon | F_3 | generators 1 | S: 6 points | dim local side 1 | u on local side: true | dim certified 0 | dim omega Some(0) | joint types 241513 | status Counterexample | separating function found and checked: true | 91.7 s
    S = hexagon | Q | generators 1 | S: 6 points | dim local side 1 | u on local side: true | dim certified 0 | dim omega Some(0) | joint types 241513 | status Counterexample | separating function found and checked: true | 91.6 s

The other two lines are the same in the three runs:

    squares with all arcs from the lower points to the upper points: 4
    control: the flat hexagon is a combination of translates of the 4 squares inside its support: true

The control is the hexagon at the angles 0, 10, 20, 100, 110, 120 degrees. It
is a sum of two squares.

### 9.4 Structure 3

    timeout 300 ./target/release/examples/refute_nonfree_cocycle boundaries two-graph

    S: T = 0 | F_2 | generators 1 | S: 3 points | dim local side 1 | u on local side: true | dim certified 1 | dim omega None | joint types 0 | status Certificate | separating function found and checked: not tested | 0.0 s
    S: T = 1 | F_2 | generators 1 | S: 3 points | dim local side 1 | u on local side: true | dim certified 0 | dim omega Some(0) | joint types 5624 | status Counterexample | separating function found and checked: true | 0.9 s
    S: T = 0 | F_3 | generators 1 | S: 3 points | dim local side 1 | u on local side: true | dim certified 1 | dim omega None | joint types 0 | status Certificate | separating function found and checked: not tested | 0.0 s
    S: T = 1 | F_3 | generators 1 | S: 3 points | dim local side 1 | u on local side: true | dim certified 1 | dim omega None | joint types 0 | status Certificate | separating function found and checked: not tested | 0.0 s

Over F_3 the instance is exact, as expected: Theorem 7.3 needs characteristic 2.

The instance of Proposition 8.2, with one generator (one square with
T(a, a', b) = T(a, a', b')) and one set S (a square of the other kind). The
search is complete, but it takes 190 seconds, so the program does not compute
a separating function here.

    timeout 300 ./target/release/examples/refute_nonfree_cocycle two-graph

    even squares: 4, odd squares: 4
    S = odd square  | F_2 | generators 1 | S: 4 points | dim local side 1 | u on local side: true | dim certified 0 | dim omega Some(0) | joint types 2366900 | status Counterexample | separating function found and checked: not tested | 189.6 s

### 9.5 Surveys

All single generators with at most 3 points (up to a scalar), on all test
structures with 3 or 4 points. These runs found the instances with three
points of Sections 5 to 7.

    RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/refute_nonfree_cocycle survey THEORY FIELD 3 TEST

| THEORY | FIELD | TEST | generators with 3 points | instances | certificate | counterexamples | undecided |
|---|---|---|---|---|---|---|---|
| circular | 2 | 3 | 8 | 16 | 14 | 2 | 0 |
| circular | 3 | 3 | 20 | 40 | 38 | 2 | 0 |
| circular | 2 | 4 | 8 | 48 | 37 | 10 | 1 |
| circular | 3 | 4 | 20 | 120 | 102 | 10 | 8 |
| circular | 5 | 4 | 56 | 336 | 306 | 10 | 20 |
| two-graph | 2 | 4 | 8 | 64 | 50 | 14 | 0 |
| two-graph | 3 | 4 | 20 | 160 | 148 | 0 | 12 |
| local-order | 2 | 4 | 32 | 1536 | 939 | 90 | 507 |
| local-order | 3 | 4 | 80 | 3840 | 2044 | 146 | 1650 |

In every run, the generators with 2 points give certificates only. The first
counterexample of the run `survey circular 3 3 3`:

    first counterexample: generator on 3 points; R0 = [[2, 1, 0], [0, 2, 1], [1, 0, 2]], coefficients [([0, 1], 1), ([0, 2], 2), ([1, 2], 1)]
    S: 3 points; R0 = [[1, 2, 0], [2, 0, 1], [0, 1, 2]]
    vector of the local side that is not in W: [1, 2, 1]
    separating invariant function found and checked: true

This is the instance of Theorem 5.3: the generator is bd(x, y, z) for a
triple with C(x, z, y), and the vector is bd of a triple with C(x, y, z).
"Undecided" means: the structure is not declared a Ramsey structure, no
window gave a certificate, and the complete search did not separate the
vectors. These instances say nothing.

### 9.6 The test of Remark 2.6

    timeout 300 ./target/release/examples/refute_nonfree_cocycle cohomology

| structure | structures with 2 points | 3 points | 4 points | dim H^1 over F_2, F_3, F_5, Q | dim H^2 over F_2, F_3, F_5, Q |
|---|---|---|---|---|---|
| Ord | 1 | 1 | 1 | 0 0 0 0 | 0 0 0 0 |
| random ordered graph | 2 | 8 | 64 | 0 0 0 0 | 0 0 0 0 |
| random K_3-free ordered graph | 2 | 7 | 41 | 0 0 0 0 | 0 0 0 0 |
| universal permutation | 2 | 6 | 24 | 0 0 0 0 | 0 0 0 0 |
| ordered generic tournament | 2 | 8 | 64 | 0 0 0 0 | 0 0 0 0 |
| partial order with a linear extension | 2 | 7 | 40 | 0 0 0 0 | 0 0 0 0 |
| random ordered 3-uniform hypergraph | 1 | 2 | 16 | 0 0 0 0 | 0 0 0 0 |
| (Q, E, <) with dense classes | 2 | 5 | 15 | 0 0 0 0 | 0 0 0 0 |
| three linear orders | 4 | 36 | 576 | 0 0 0 0 | 0 0 0 0 |
| partial order with an independent linear order | 3 | 19 | 219 | 0 0 0 0 | 0 0 0 0 |
| metric space with distances 1, 2, 3 and a linear order | 3 | 24 | 482 | 0 0 0 0 | 0 0 0 0 |
| metric space with distances 1, 2, 3, 4 and a linear order | 4 | 52 | 2030 | 0 0 0 0 | 0 0 0 0 |
| circular order with a linear order | 1 | 2 | 6 | 0 0 0 0 | 1 1 1 1 |
| local order S(2) with a linear order | 2 | 8 | 48 | 0 0 0 0 | 1 1 1 1 |
| two-graph with a linear order | 1 | 2 | 8 | 0 0 0 0 | 1 0 0 0 |

Here H^1 is the analogous quotient one degree lower. The first eight
structures are the structures of the crate. For Ord, the random ordered graph
and the random K_3-free ordered graph, the claim of the conjecture is a
theorem (YBK, Theorem 8.14), so Theorem 2.5 forces H^2 = 0; the computation
agrees. The four structures in the middle are from the hints. For them I
implemented only the age (functions `admits` and `slots`); I did not test
amalgamation, (H2), or any instance.

The condition H^2 = 0 does not imply the claim of the conjecture: the
structure (Q, E, <) has H^2 = 0, and the claim fails for it (Example 2.17 of
the note; this structure does not satisfy (H2)).

## 10. Remarks

### Proposition 10.1 (the case d = 1) — PROVED

Let A be a homogeneous structure with a linear order, with no algebraicity and
primitive on tuples up to length 1. Then every equivariant subspace W of
Lin_F A is equal to its local closure. (The linear order is not used.)

*Proof.* The proof shows that W contains all differences inside an orbit that
W meets. Let P be an orbit of points, and let w in W have w(c) != 0 for some
c in P. Let S be the support of w without c. Some g fixes S pointwise and
moves c. Then w - g w = w(c) (c - g c) is in W. The relation "a - b is in W"
is an invariant equivalence relation on P, and it is not equality. So a - b is
in W for all a, b in P. Now let v be in the local closure. For m = 1, the
support of v is in the union of the orbits that W meets. For m = 0, some w in
W has the same sum as v on every orbit. Then v - w has sum 0 on every orbit
and support in the orbits that W meets. So v - w is a combination of
differences a - b as above, and v is in W. ∎

So d = 2 is the first case in which the conjecture fails.

### 10.2 Where a proof by the technique of YBK fails

The proof of YBK, Theorem 8.14, uses two facts about the balanced vectors of
an orbit O: they are spanned by cogs (Theorem 8.12), and all cogs are in one
orbit, so the span has length 1 (Corollary 8.11). Proposition 8.2 shows that
in A_1 and A_3 the balanced vectors of O = binom(A, 2) have a proper non-zero
equivariant subspace. Proposition 8.3 shows that in A_2 the squares in O_+ do
not span the balanced vectors of O_+. So both facts need a hypothesis that
excludes these structures. Free amalgamation is such a hypothesis (CITED:
hexagon paper, Theorem 2.6 "Bal(O) = Cog(O)", and Section 6 for the
description by marginals). The hexagon paper says in its Section 8 that
classes "whose amalgamation imposes additional relations" need a replacement
for the argument with free amalgams. By Theorem 2.5, every hypothesis that
makes the conjecture true for d = 2 must imply H^2 = 0 for all fields.

This report says nothing about finite length. The three structures may have
the finite length property; I did not study this.

### 10.3 What I did not check, and open questions

- OPEN: whether (H1), (H2) and H^2 = 0 imply the claim for d = 2. In
  particular the claim is open for the universal permutation, three linear
  orders, the partial order with an independent linear order, and the metric
  spaces with distances {1, 2, 3, 4}. For these four structures I computed
  H^2 = 0 only. I ran no instance for the last three.
- OPEN: the analogue for d >= 3. I did not study it. A natural guess is that
  invariant 3-cocycles give counterexamples for d = 3 in the same way; this is
  not proved here.
- Not checked: whether A_1, A_2, A_3 are Ramsey structures. No argument and no
  computation of this report uses the Ramsey property.
- Not proved here: that the tournament (A, E) of A_2 is isomorphic to S(2).
  The proofs use only the age K_2. The name is justified by the description
  of entry 8 of Table 1.1.
- The tests of Section 9.1 (closure under substructures, one-point
  amalgamation) cover structures with at most 5 points. The proofs of
  Lemmas 5.1, 6.2 and 7.1 do not depend on them.
- In Section 9.4, the instance with four points has one generator and no
  separating function. The instance with three points has a checked
  separating function.
- The undecided instances of Section 9.5 are not decided.
