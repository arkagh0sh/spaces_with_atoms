# Check of counterexample 2: the local order with an independent linear order

This report checks counterexample 2 of `proof/04-refutation-nonfree.md`. I
call that file **[R]**. A reference such as "[R], Lemma 6.1" is a statement of
[R]. Every other number is a statement of this report. "The note" is
`experiment.tex`.

Status words: **PROVED** (this report gives a complete argument), **CITED**
(with the exact place), **COMPUTED** (with the exact command and the output
lines in Section 11), **OPEN**.

## 1. Result

**Counterexample 2 is valid.** I tried to break each of the six points. I found
no error in [R], Section 6, in [R], Theorem 2.5, in [R], Proposition 8.3, or in
the program. Each point has a complete argument. Sections 3 to 8 give my own
arguments. Two kinds of computations agree with them: the reruns of the
program of [R], and a new program that lists the local orders by brute force,
without the theory of the crate.

| point | statement | status | this report | [R] |
|---|---|---|---|---|
| (i) | A_2 exists; it is homogeneous; the language is {E, <}; `<` is a linear order | PROVED (Fraisse's theorem CITED) | Section 3 | Lemmas 3.1, 3.2, 6.1, 6.2 |
| (ii) | (H1): no algebraicity | PROVED | Section 4 | Lemma 3.2 (c), Lemma 6.4 |
| (iii) | (H2) for the lengths 0, 1, 2, on both orbits of pairs | PROVED; COMPUTED by two exact tests | Section 5 | Lemmas 3.4, 6.4 |
| (iv) | phi_T is well defined, linear and invariant on D; W is an equivariant subspace | PROVED | Section 6 | Lemmas 2.2 to 2.4, 6.3, 6.5 |
| (v) | all sets E_Q for m = 0, 1, 2; the local closure of W is D | PROVED; COMPUTED | Section 7 | Theorem 6.6 |
| (vi) | bd(x, y, z) is in D and not in W, for a triple with the arcs (x, y), (y, z), (x, z) | PROVED; COMPUTED | Section 8 | Theorem 6.6 |

Further results of the check:

- [R], Theorem 2.5 is correct. Section 9 checks it line by line. It also
  lists my check of every statement of [R], Sections 3, 4 and 6 that
  counterexample 2 uses.
- [R], Proposition 8.3 is correct (Section 10). It gives a second
  counterexample, inside the single orbit O_+.
- The four reruns agree with [R], Section 9, up to the running times
  (Section 11.1).
- The theory `LocalOrder` of the program is the class K_2 (Section 11.2). It
  agrees with brute-force lists of the local orders with at most 6 points,
  made by three definitions (Section 11.3).

[R] has three small gaps. None of them changes a result. This report fills
them. Section 12 lists them, with three minor remarks.

1. [R] uses that every set E_Q is a linear subspace, and does not prove it
   (Lemma 7.1).
2. [R] states without proof that the tournaments with a presentation are the
   tournaments of points on a circle (Lemma 3.2).
3. [R] does not prove that the tournament (A, E) of A_2 is S(2) (Remark 3.8).

## 2. Definitions

**Tournaments.** A *tournament* (X, E) is a set X with a binary relation E on
X such that no (x, x) is in E, and for distinct x, y exactly one of (x, y),
(y, x) is in E. An element of E is an *arc*.

**Presentations** ([R], Section 6). Let X be a finite set. A *presentation* of
a tournament (X, E) consists of a linear order L on X and a map c from X to
{0, 1} such that for all distinct x, y:

    (R)  (x, y) in E  iff  (c(x) = c(y) and x L y) or (c(x) != c(y) and y L x).

The number c(x) is the *colour* of x.

**Circles.** I measure angles in turns. For a real number t, let frac(t) be
the number in [0, 1) such that t - frac(t) is an integer. A *circle
configuration* on a finite set X is a map theta from X to [0, 1) such that,
for all distinct x, y, the number frac(theta(y) - theta(x)) is not 0 and not
1/2. So the points are distinct and no two of them are antipodal. The
number frac(theta(y) - theta(x)) is the counterclockwise angle from x to y.
The relation E_theta of theta is:

    (x, y) in E_theta  iff  0 < frac(theta(y) - theta(x)) < 1/2.

For a number t that is not an integer, frac(-t) = 1 - frac(t). So
(X, E_theta) is a tournament.

**Local orders.** A *local order* is a finite tournament (X, E) with
E = E_theta for some circle configuration theta. This is the description of
the finite substructures of S(2) in entry 8 of Table 1.1 of the note. By
Lemma 3.2, a finite tournament is a local order if and only if it has a
presentation. The second property is the definition of [R].

**The class K_2.** K_2 is the class of all finite structures (X, E, <) such
that (X, E) is a local order and `<` is a linear order on X.

**Vectors.** A_2 = (A, E, <) is the structure of Proposition 3.6, and
G = Aut(A_2). F is a field. A *pair* is an element (x, y) of binom(A, 2), so
x < y. The word "pair" has no other meaning in this report. An arc (x, y)
can have x > y. A *triple* is an element of binom(A, 3). All vectors are in
Lin_F binom(A, 2). The *points of v* are the points of the pairs with a
non-zero coefficient in v. A point p is *below v* if p < x for every point x
of v. For a vector v and a point x:

    r_x(v) = sum of v(x, y) over all y > x      (row sum),
    c_x(v) = sum of v(w, x) over all w < x      (column sum),
    D = { v : r_x(v) = c_x(v) for every point x },
    bd(x, y, z) = (y, z) - (x, z) + (x, y)      for a triple (x, y, z).

For a triple (x, y, z), let T(x, y, z) = 1 if at least two of (x, y), (y, z),
(z, x) are arcs, and T(x, y, z) = 0 otherwise.

## 3. Point (i): the structure A_2

### Lemma 3.1 (a presentation gives one tournament) — PROVED

Let L be a linear order on a finite set X, and let c map X to {0, 1}. Let E be
the set of all (x, y) with x != y that satisfy the right side of (R). Then:

- (a) (X, E) is a tournament. So (L, c) is a presentation of exactly one
  tournament.
- (b) (L, 1 - c) is a presentation of the same tournament.
- (c) For a subset Y of X, the restriction of (L, c) to Y is a presentation
  of the tournament that E induces on Y.

*Proof.* The proof reads rule (R) for (x, y) and for (y, x). Let x != y. If
c(x) = c(y), then (x, y) is in E if and only if x L y, and (y, x) is in E if
and only if y L x. If c(x) != c(y), then (x, y) is in E if and only if y L x,
and (y, x) is in E if and only if x L y. In both cases exactly one of (x, y),
(y, x) is in E. This is (a). Rule (R) uses c only in the condition
"c(x) = c(y)". This condition does not change if we replace c by 1 - c. This
is (b). Rule (R) for two points of Y uses only the restrictions of L and c
to Y. This is (c). ∎

### Lemma 3.2 (circles and presentations) — PROVED

Let (X, E) be a finite tournament. Then E = E_theta for some circle
configuration theta if and only if (X, E) has a presentation.

*Proof.* The proof translates an angle into a colour and a place, and back.

*From a circle to a presentation.* Let theta be a circle configuration. Let
c(x) = 0 if theta(x) < 1/2 and c(x) = 1 otherwise. Let
tau(x) = theta(x) - c(x)/2. Then 0 <= tau(x) < 1/2. Let x != y and
delta = tau(y) - tau(x). Then -1/2 < delta < 1/2 and

    theta(y) - theta(x) = delta + (c(y) - c(x)) / 2.

If delta = 0, then theta(y) - theta(x) is 0, 1/2 or -1/2, so
frac(theta(y) - theta(x)) is 0 or 1/2. This is excluded. So delta != 0, and
"x L y if and only if tau(x) < tau(y)" defines a linear order L on X.

- Let c(x) = c(y). Then frac(theta(y) - theta(x)) = frac(delta). This number
  is delta if delta > 0, and 1 + delta > 1/2 if delta < 0. So (x, y) is in
  E_theta if and only if delta > 0, that is, x L y.
- Let c(x) != c(y). Then theta(y) - theta(x) is delta + 1/2 or delta - 1/2.
  Since 0 < delta + 1/2 < 1, we get
  frac(theta(y) - theta(x)) = delta + 1/2. This number is less than 1/2 if
  and only if delta < 0. So (x, y) is in E_theta if and only if y L x.

This is rule (R). So (L, c) is a presentation of (X, E_theta).

*From a presentation to a circle.* Let (L, c) be a presentation of (X, E). Let
n be the number of points of X, and let i(x) be the number of points below x
in L. Let

    theta(x) = (i(x) + n c(x)) / (2 n).

Then 0 <= theta(x) < 1. For x != y, the number
theta(y) - theta(x) = (i(y) - i(x)) / (2n) + (c(y) - c(x)) / 2 is between -1
and 1, and it is not 0, 1/2 or -1/2, since 0 < |i(y) - i(x)| / (2n) < 1/2.
So frac(theta(y) - theta(x)) is not 0 and not 1/2, and theta is a circle
configuration. We have theta(x) < 1/2 if and only if c(x) = 0. So the colour
of the first part of the proof is c, and its number tau(x) is i(x) / (2n).
Hence the first part of the proof gives the presentation (L, c) of E_theta.
By Lemma 3.1 (a), E_theta = E. ∎

### Lemma 3.3 (normal form) — PROVED

Let (X, E) be a local order and p a point of X. There is exactly one
presentation (L, c) of (X, E) such that p is the least element of L and
c(p) = 0. In this presentation, for all distinct points x, y other than p:

- (a) c(x) = 0 if and only if (p, x) is an arc;
- (b) x L y if and only if either c(x) = c(y) and (x, y) is an arc, or
  c(x) != c(y) and (y, x) is an arc.

I call it the *normal form of (X, E) at p*.

*Proof.* The proof rotates a presentation, and then reads (R) for the
uniqueness.

*Existence.* By Lemma 3.2, (X, E) has a presentation (L, c). Let M be the set
of the points x with x L p. Let L* be the linear order "first the points
outside M, then the points of M", with the order L inside each of the two
parts. Let c* = c outside M and c* = 1 - c on M. I show that (L*, c*) is a
presentation of (X, E). Let x != y.

- If x and y are both in M or both outside M, then L* and L agree on x, y,
  and c*(x) = c*(y) if and only if c(x) = c(y). So (R) gives the same answer
  for (L*, c*) and for (L, c).
- Let x be outside M and y in M. Then y L p, and p = x or p L x. So y L x.
  By (R) for (L, c): (x, y) is in E if and only if c(x) != c(y). In L* we
  have x L* y. So the right side of (R) for (L*, c*) and for (x, y)
  says: c*(x) = c*(y). Since c*(x) = c(x) and c*(y) = 1 - c(y), this is
  c(x) != c(y). The two conditions agree. Since both relations are
  tournaments, the answers for (y, x) also agree.

The least element of L* is p, since the points outside M are p and the points
above p in L. If c*(p) = 1, replace c* by 1 - c* (Lemma 3.1 (b)).

*Uniqueness, (a) and (b).* Let (L, c) be a presentation with least element p
and c(p) = 0. Let x != p. Then p L x. By (R) for (p, x): (p, x) is an arc if
and only if c(x) = c(p) = 0. This is (a), and it determines c. Let x, y be
distinct. If c(x) = c(y), then by (R), x L y if and only if (x, y) is an arc.
If c(x) != c(y), then by (R), (x, y) is an arc if and only if y L x; so x L y
if and only if (y, x) is an arc. This is (b), and it determines L. ∎

### Lemma 3.4 (linear orders) — PROVED

Let L_1 and L_2 be linear orders on finite sets B_1 and B_2 that agree on the
intersection of B_1 and B_2. Then some linear order on the union of B_1 and
B_2 extends L_1 and L_2.

*Proof.* The proof adds the points of B_2 outside B_1 one after the other. If
there is no such point, L_1 is the order. Otherwise let b be such a point. By
induction there is a linear order L' on the union of B_1 and B_2 \ {b} that
extends L_1 and the restriction of L_2. Let M be the set of the points of
B_2 below b in L_2. Every point of M is below every point of B_2 above b,
in L_2 and so in L'. Put b directly above the greatest point of M in L', and
at the bottom if M is empty. The new order extends L', so it extends L_1.
In it, b is above all points of M and below all points of B_2 that are above
b in L_2. So the new order extends L_2. ∎

### Lemma 3.5 (the class K_2) — PROVED

- (a) K_2 is closed under isomorphism and under substructures.
- (b) K_2 has structures with n points for every n.
- (c) (strong amalgamation) Let B_1 and B_2 be in K_2. Suppose that B_1 and
  B_2 induce the same structure on the intersection B_0 of their sets of
  points. Then some structure of K_2 on the union of the two sets induces
  B_1 and B_2.

*Proof.* The proof glues two normal forms at a common point.

(a) and (b). An isomorphism transports a presentation. The restriction of a
presentation is a presentation (Lemma 3.1 (c)), and the restriction of a
linear order is a linear order. Every choice of L and c on n points gives a
local order (Lemmas 3.1 and 3.2).

(c) Write B_i = (X_i, E_i, <_i). Suppose first that B_0 has a point p. Let
(L_i, c_i) be the normal form of (X_i, E_i) at p. The restriction of
(L_i, c_i) to B_0 is a presentation of the tournament on B_0
(Lemma 3.1 (c)). Its least element is p, and the colour of p is 0. By the
uniqueness in Lemma 3.3, the two restrictions are equal. So L_1 and L_2 agree
on B_0, and c_1 and c_2 agree on B_0. If B_0 is empty, let (L_i, c_i) be any
presentation of (X_i, E_i). In both cases, Lemma 3.4 gives a linear order L
on the union X that extends L_1 and L_2. Let c be the union of c_1 and c_2.
Let E be the tournament with the presentation (L, c). By Lemma 3.1 (c), E
induces a tournament with the presentation (L_i, c_i) on X_i. This
tournament is E_i (Lemma 3.1 (a)). Lemma 3.4 also gives a linear order `<`
on X that extends <_1 and <_2. The structure (X, E, <) is in K_2 by
Lemma 3.2. ∎

### Proposition 3.6 (the structure A_2) — CITED and PROVED

There is a countably infinite homogeneous structure A_2 = (A, E, <) such that
the finite substructures of A_2 are, up to isomorphism, the members of K_2.
It is unique up to isomorphism. Its language has the two binary relations E
and `<`. The relation `<` is a linear order on A, and (A, E) is a tournament.

*Proof.* The proof applies Fraisse's theorem to K_2. CITED: Kechris, Pestov
and Todorcevic (KPT05), Theorem 2.2: a non-empty class of finite structures
with countably many isomorphism types and with the hereditary property, the
joint embedding property and the amalgamation property is the age of a
countable homogeneous structure, which is unique up to isomorphism. See also
Cameron (Cam13), Theorem 3, and Theorem 1.32 of the note for the uniqueness.
The language is finite, so K_2 has countably many isomorphism types. The
hereditary property is Lemma 3.5 (a). Lemma 3.5 (c) with an empty
intersection gives the joint embedding property. Lemma 3.5 (c), applied to
isomorphic copies that meet exactly in the common part, gives the
amalgamation property. The structure is infinite by Lemma 3.5 (b). The
statements "`<` is a linear order" and "E is a tournament" speak about at most
three points, and they hold in every finite substructure. ∎

So A_2 satisfies the setting of Conjecture 2.14: it is a countably infinite
homogeneous relational structure with finitely many relations, and one of
them is a linear order.

### Lemma 3.7 (extension property) — PROVED

Let B be a finite subset of A, and let C be a structure of K_2 that contains
the structure A_2|_B. Then some embedding of C into A_2 fixes every point of
B.

*Proof.* The proof corrects an embedding of C by an automorphism. C is
isomorphic to a finite substructure of A_2, by a map f. The map f(x) -> x,
for x in B, is an isomorphism between finite substructures of A_2. Some g in
G extends it, since A_2 is homogeneous. The map g f is an embedding of C into
A_2, and it fixes every point of B. ∎

### Remark 3.8 (the literature) — CITED

The proofs above do not use this remark.

- CITED: Ackerman, Freer and Patel (AFP16, arXiv:1206.4011v4), Section 5.2.3,
  page 37: "The circular tournament S(2), also known as the local order,
  which consists of a countable dense subset of a circle where no two points
  are antipodal, with x -> y if and only if the angle of xOy is less than
  pi [...]. The ages of all three exhibit strong amalgamation (see [Che98,
  §2.1])." The three structures are (Q, <), the generic tournament and S(2).
  The classification of the homogeneous tournaments is cited there from
  Lachlan (Lac84).
- PROVED: the finite substructures of this S(2) are, up to isomorphism, the
  local orders. A finite subset of S(2) is a circle configuration.
  Conversely let (L, c) be a presentation of (X, E), with n and i(x) as in
  the proof of Lemma 3.2. The open arcs from (i(x) + n c(x)) / (2n) to
  (i(x) + n c(x) + 1) / (2n) turns are disjoint. Choose a point of S(2) in
  the arc of each x. These points form a circle configuration. Its colours
  are c, and the order of its numbers tau is L. So its tournament has the
  presentation (L, c) by the proof of Lemma 3.2, and it is E.
- CITED: KPT05, Proposition 5.3: let K_0 be a class of structures and
  K = K_0 * LO the class of the structures of K_0 with an arbitrary linear
  order. Then K has the amalgamation property if and only if K has the
  strong amalgamation property, if and only if K_0 has the strong
  amalgamation property. So "adding an independent linear order" keeps
  strong amalgamation. With K_0 the class of local orders, K is K_2.
- CITED: KPT05, Proposition 5.2: K_2 = K_0 * LO is a reasonable class, so
  the reduct (A, E) of A_2 is the Fraisse limit of the class of local
  orders. With the first two items, (A, E) is isomorphic to S(2).
- CITED: Jasinski, Laflamme, Nguyen Van The and Woodrow (JLNW14,
  arXiv:1310.6466v3), Section 1, item 2 of the list, page 5: S(2) with two
  unary relations for the two halves of the circle has a definable linear
  order, "obtained by reversing edges that are between elements lying in
  different parts". This is a presentation (L, c).

I read AFP16, KPT05 and JLNW14 in the text files of the scratchpad
(`dl/afp/afp.txt`, `dl/kpt/kpt.txt`, `dl/jlnw/jlnw.txt`). I did not read
Lachlan (Lac84) or Cherlin (Che98).

COMPUTED (Section 11.3, parts A, B, C): for at most 6 points, the following
three lists are equal: the tournaments with a presentation; the tournaments
of points on a circle (four different grids); the tournaments in which, for
every point v, neither the points with an arc from v nor the points with an
arc to v contain a cycle of three arcs. The number of these tournaments on
n >= 1 points is (n - 1)! 2^(n - 1). Every local order has exactly one
normal form at every point. Every amalgamation problem with at most 6 points
has a solution on the union.

## 4. Point (ii): no algebraicity (H1)

### Lemma 4.1 — PROVED

A_2 has no algebraicity: for every finite subset S of A and every point a
outside S, the orbit of a under the pointwise stabiliser of S is infinite.

*Proof.* The proof makes n copies of a over S, for every n. Let C_1 be the
structure A_2|_{S + a}, and let a_1 = a. Suppose that C_k is a structure of
K_2 with the following properties: its points are the points of S and
distinct points a_1, ..., a_k outside S; it induces C_1 on S + a; and for
every i the map that fixes S and maps a_i to a is an isomorphism from the
structure on S + a_i to A_2|_{S + a}. Let B be a copy of A_2|_{S + a} in which
a is replaced by a new point a_{k+1}. The structures C_k and B meet in S, and
they induce A_2|_S on S. By Lemma 3.5 (c), a structure C_{k+1} of K_2 on the
union induces both. It has the three properties. So C_n exists for every n.
By Lemma 3.7, an embedding h of C_n into A_2 fixes every point of S + a. For
every i, the map that fixes S and maps h(a_i) to a is an isomorphism between
finite substructures of A_2. Some automorphism extends it, and it fixes S
pointwise. So the n distinct points h(a_1), ..., h(a_n) are in the orbit of
a under the pointwise stabiliser of S. ∎

## 5. Point (iii): primitive on tuples up to length 2 (H2)

### Lemma 5.1 (orbits) — PROVED

- (a) binom(A, 0) has one element. All points of A form one orbit.
- (b) binom(A, 2) has exactly two orbits: O_+, the pairs (x, y) with (x, y)
  an arc, and O_-, the pairs (x, y) with (y, x) an arc.
- (c) Two triples are in the same orbit if and only if the map between them
  that preserves `<` preserves the arcs. All 8 choices of the three arcs
  occur.

*Proof.* The proof uses that A_2 is homogeneous. Two increasing tuples are in
the same orbit if and only if the map between them that preserves `<` is an
isomorphism of the induced structures. A structure with one point has no
arc. A structure on x < y has the arc (x, y) or the arc (y, x), and both
structures are in K_2. Every tournament on three points is a local order:
the transitive tournament has a presentation with one colour, and the cycle
x -> y -> z -> x has the presentation with the order x, z, y and the colours
0, 1, 0 for x, z, y. So all 8 structures on three points are in K_2. ∎

### Lemma 5.2 (adding a point) — PROVED

Let B be a finite subset of A and p a point of B. Let (L, c) be the normal
form of (B, E) at p. Choose a colour gamma in {0, 1}, a place "top" or "low",
and a side "above" or "below". Then there is a point w of A outside B with
the following properties.

- (1) If the side is "above", then w > b for all b in B. If the side is
  "below", then w < b for all b in B.
- (2) (p, w) is an arc if gamma = 0, and (w, p) is an arc if gamma = 1.
- (3) Let x be a point of B other than p, with c(x) = gamma. If the place is
  "top", then (x, w) is an arc. If the place is "low", then (w, x) is an arc.
- (4) Let x be a point of B other than p, with c(x) != gamma. If the place is
  "top", then (w, x) is an arc. If the place is "low", then (x, w) is an arc.

*Proof.* The proof builds a structure of K_2 on B and a new point, and uses
the extension property. Let w' be a new point. Let L' be the linear order on
B + w' that extends L, with w' above all points of B (place "top"), or with
w' directly above p (place "low"). Let c' extend c by c'(w') = gamma. Let E'
be the tournament with the presentation (L', c'). By Lemma 3.1, E' induces E
on B. Let <' extend `<` with w' as the greatest or the least point. The
structure (B + w', E', <') is in K_2 and contains A_2|_B. By Lemma 3.7 an
embedding h fixes B. Let w = h(w'). Property (1) holds. In L', p is below w'.
By (R), (p, w') is an arc if and only if gamma = c(p) = 0. This is (2). Let
x be in B, x != p. For the place "top" we have x L' w', and for the place
"low" we have w' L' x. By (R), for equal colours the arc goes from the lower
point of L' to the higher point, and for different colours it goes from the
higher point to the lower point. This gives (3) and (4). ∎

### Lemma 5.3 (length 1) — PROVED

Every invariant equivalence relation on A is equality or has one class.

*Proof.* The proof joins two points by a third point. Let ~ be an invariant
equivalence relation that is not equality. Then a ~ b for some a < b. Let O
be the orbit of (a, b), so O is O_+ or O_-. Since ~ is invariant, x ~ y for
all (x, y) in O. Now let x < y be any two points. I show that there is a
point w with (x, w) in O and (y, w) in O. Then x ~ w ~ y, and ~ has one
class. Use Lemma 5.2 with B = {x, y}, p = x and the side "above". By
Lemma 3.3 (a), c(y) = 0 if and only if (x, y) is an arc.

- O = O_+. Take gamma = 0. Then (x, w) is an arc. Take the place "top" if
  c(y) = 0, and "low" if c(y) = 1. By (3) or by (4), (y, w) is an arc.
- O = O_-. Take gamma = 1. Then (w, x) is an arc. Take the place "top" if
  c(y) = 0, and "low" if c(y) = 1. By (4) or by (3), (w, y) is an arc.

Since x < y < w, both pairs (x, w) and (y, w) are in O. ∎

### Lemma 5.4 (a criterion for pairs) — PROVED

This is [R], Lemma 3.4. In this lemma only, A is any homogeneous structure
with a linear order and with no algebraicity. Suppose that every invariant
equivalence relation on every orbit of points is equality or has one class.
Let O be an orbit of pairs with the following two properties.

- (C1) For every triple (x, y, z) with (x, y), (x, z) in O, and for all
  pairs (x', y'), (x', z') in O with y' != z', there is a point w such that
  (x', y', w) and (x', z', w) are triples in the orbit of (x, y, z).
- (C2) For every triple (x, y, z) with (x, z), (y, z) in O, and for all
  pairs (x', z'), (y', z') in O with x' != y', there is a point w such that
  (w, x', z') and (w, y', z') are triples in the orbit of (x, y, z).

Then every invariant equivalence relation ~ on O is J-equality for some
subset J of {1, 2}.

*Proof.* The proof has three steps. If ~ is equality, then J = {1, 2}. Let ~
be different from equality.

*Step 1: ~ relates two distinct pairs with the same first entry, or two
distinct pairs with the same second entry.* Take distinct pairs
(a, a') ~ (b, b'). If a = b or a' = b', the step is done. Suppose that
a != b and a' != b'.

- Case a' != b. The point a' is not in S = {a, b, b'}. Since A has no
  algebraicity, some automorphism g fixes S pointwise and moves a'. Then
  (a, g a') = g (a, a') ~ g (b, b') = (b, b') ~ (a, a'). The pairs
  (a, g a') and (a, a') are distinct.
- Case a' = b. Then a < a' = b < b', so b' is not in {a, a'}. Some
  automorphism g fixes a and a' and moves b'. Then
  (b, g b') = g (b, b') ~ g (a, a') = (a, a') ~ (b, b'). The pairs
  (b, g b') and (b, b') are distinct.

*Step 2.* Suppose that (x, y) ~ (x, z) with y != z. We may assume y < z.
Let (x', y'), (x', z') be in O with y' != z'. Take w from (C1), and
automorphisms g, h with g (x, y, z) = (x', y', w) and
h (x, y, z) = (x', z', w). Then (x', y') ~ (x', w) and (x', z') ~ (x', w). So
(x', y') ~ (x', z'), and ~ contains {1}-equality. In the same way, suppose
that (x, z) ~ (y, z) with x < y. Let (x', z'), (y', z') be in O with
x' != y'. Take w from (C2), and g, h with g (x, y, z) = (w, x', z') and
h (x, y, z) = (w, y', z'). Then (w, z') ~ (x', z') and (w, z') ~ (y', z'). So
~ contains {2}-equality.

*Step 3.* Suppose that ~ contains {1}-equality and is not {1}-equality. Let P
be the set of the first entries of the pairs of O. It is an orbit of points.
For a in P, all pairs of O with the first entry a are in one class of ~; call
it K(a). Let a ≈ b if K(a) = K(b). This is an invariant equivalence relation
on P. Some pairs (a, a') ~ (b, b') have a != b, so ≈ is not equality. So ≈
has one class, and ~ has one class: J is empty. The same argument with the
second entries works for {2}-equality.

By Steps 1 and 2, ~ contains {1}-equality or {2}-equality. By Step 3, ~ is
then {1}-equality, {2}-equality, or the relation with one class. ∎

### Lemma 5.5 ((C1) and (C2) in A_2) — PROVED

In A_2, the orbits O_+ and O_- satisfy (C1) and (C2).

*Proof.* The proof adds the point w with Lemma 5.2. Let O be O_+ or O_-.

(C1) Let (x, y, z) be a triple with (x, y), (x, z) in O, and let (x', y'),
(x', z') be in O with y' != z'. Use Lemma 5.2 with B = {x', y', z'}, p = x'
and the side "above". Let kappa = 0 if O = O_+, and kappa = 1 if O = O_-. By
Lemma 3.3 (a), c(y') = c(z') = kappa. Take gamma = kappa. By (2), the pair
(x', w) is in O. Take the place "top" if (y, z) is an arc, and "low" if
(z, y) is an arc. The points y', z', w have the same colour. By (3), the arc
between y' and w has the direction of the arc between y and z, and so has
the arc between z' and w. So the maps (x, y, z) -> (x', y', w) and
(x, y, z) -> (x', z', w) preserve `<` and the arcs. By Lemma 5.1 (c), the two
triples are in the orbit of (x, y, z).

(C2) Let (x, y, z) be a triple with (x, z), (y, z) in O, and let (x', z'),
(y', z') be in O with x' != y'. Use Lemma 5.2 with B = {x', y', z'}, p = z'
and the side "below". Let kappa = 1 if O = O_+, and kappa = 0 if O = O_-. By
Lemma 3.3 (a), c(x') = c(y') = kappa: for O_+ the arc is (x', z'), so
(z', x') is no arc. Take gamma = kappa. By (2), (w, z') is an arc if
O = O_+, and (z', w) is an arc if O = O_-. Since w < z', the pair (w, z') is
in O. Take the place "low" if (x, y) is an arc, and "top" if (y, x) is an
arc. By (3), the arc between w and x' has the direction of the arc between x
and y, and so has the arc between w and y'. So the maps
(x, y, z) -> (w, x', z') and (x, y, z) -> (w, y', z') preserve `<` and the
arcs. ∎

### Proposition 5.6 (H2) — PROVED

A_2 is primitive on tuples up to length 2 (Definition 2.12 of the note).

*Proof.* The proof treats the lengths 0, 1 and 2. Length 0: binom(A, 0) has
one element, and J is empty. Length 1: there is one orbit (Lemma 5.1 (a)).
By Lemma 5.3 an invariant equivalence relation is {1}-equality or J-equality
for the empty set J. Length 2: the orbits are O_+ and O_- (Lemma 5.1 (b)).
Lemma 5.4 applies to both, by Lemmas 4.1, 5.3 and 5.5. ∎

COMPUTED (Section 11.3, part D). Two exact tests agree with Proposition 5.6:
the test `primitive_on_tuples` of the crate, and a test of this check that
uses only the brute-force lists of local orders with at most 6 points. Both
find 5 orbits of G on A x A, and 85 orbits of G on O x O for each of
O = O_+ and O = O_-. The second test lists all invariant equivalence
relations:
equality and the relation with one class on A; equality, {1}-equality,
{2}-equality and the relation with one class on each of O_+ and O_-. The
conditions of the proofs of Lemmas 5.3 and 5.5 hold in the lists of
structures with 3 and 4 points.

## 6. Point (iv): the function phi_T and the subspace W

### Lemma 6.1 (T on a finite set) — PROVED

Let X be a finite subset of A, and let (L, c) be a presentation of the
tournament on X. Let L° be the linear order "first the points of colour 0,
then the points of colour 1", with the order L inside each colour. Let
s(x, y) = 1 if x L° y, and s(x, y) = 0 otherwise. Then for all x < y < z in
X:

    T(x, y, z) = s(x, y) + s(y, z) - s(x, z).

*Proof.* The proof checks the colours of the three points. For distinct
points x, y, z of X, in any order, let m(x, y, z) = 1 if at least two of
(x, y), (y, z), (z, x) are arcs, and 0 otherwise. Let
N(x, y, z) = s(x, y) + s(y, z) + s(z, x). I show m = N - 1. Both sides do not
change under a cyclic rotation of (x, y, z). So there are two cases.

- All colours are equal. Then L° = L on the three points, and by (R),
  (u, v) is an arc if and only if s(u, v) = 1. So the number of arcs
  among (x, y), (y, z), (z, x) is N. A linear order has no cycle, so N is 1
  or 2. Hence m = N - 1.
- c(x) = c(y) != c(z). In L°, the point z is above x and y, or below x and
  y. So s(y, z) + s(z, x) = 1, and N - 1 = s(x, y), which is 1 if and only
  if x L y. By (R): (x, y) is an arc iff x L y; (y, z) is an arc iff z L y;
  (z, x) is an arc iff x L z. If x L y, then z L y or x L z, so at least two
  of (x, y), (y, z), (z, x) are arcs. If y L x, then z L y and x L z do not
  both hold, so at most one of (x, y), (y, z), (z, x) is an arc. Hence
  m = N - 1.

For x < y < z we get T(x, y, z) = m(x, y, z) = s(x, y) + s(y, z) + s(z, x) - 1
= s(x, y) + s(y, z) - s(x, z), since s(z, x) = 1 - s(x, z). ∎

### Lemma 6.2 (T is an invariant cocycle) — PROVED

- (a) T(g x, g y, g z) = T(x, y, z) for all g in G and all triples.
- (b) For all x < y < z < w in A, the following holds in the integers, and
  so in every field:

      T(y, z, w) - T(x, z, w) + T(x, y, w) - T(x, y, z) = 0.

*Proof.* The proof applies Lemma 6.1 to four points. (a) An automorphism
preserves `<` and the arcs. (b) Let X = {x, y, z, w}. The tournament on X is
a local order, so it has a presentation. Replace the four values of T by the
formula of Lemma 6.1. The sum is

    [s(y,z) + s(z,w) - s(y,w)] - [s(x,z) + s(z,w) - s(x,w)]
    + [s(x,y) + s(y,w) - s(x,w)] - [s(x,y) + s(y,z) - s(x,z)].

Each of the six values of s occurs twice, with opposite signs. ∎

### Lemma 6.3 (points below a finite set) — PROVED

For every finite subset S of A there is a point p with p < x for all x in S.

*Proof.* The proof shows that A has no least element. A least element would
be fixed by every automorphism. Its orbit under the stabiliser of the empty
set would have one point. This contradicts Lemma 4.1. So there is a point
below the least point of S. If S is empty, every point works. ∎

### Lemma 6.4 (the space D) — PROVED

- (a) D is an equivariant subspace.
- (b) bd(x, y, z) is in D for every triple.
- (c) Let v be in D and p a point below v. Then v is the sum of
  v(x, y) bd(p, x, y) over all pairs (x, y).

*Proof.* Each part is a direct computation. (a) D is the set of the common
zeros of the linear functions r_x - c_x. Let g be in G. We have
(g v)(g x, g y) = v(x, y), and g preserves `<`. So r_{g x}(g v) = r_x(v) and
c_{g x}(g v) = c_x(v). (b) The row sums of bd(x, y, z) at x, y, z are
1 - 1 = 0, 1, 0. The column sums are 0, 1, 1 - 1 = 0. (c) Since
bd(p, x, y) = (x, y) - (p, y) + (p, x), the sum is

    v - sum_y c_y(v) (p, y) + sum_x r_x(v) (p, x).

The coefficient of (p, x) is r_x(v) - c_x(v) = 0. ∎

### Lemma 6.5 (the apex does not matter) — PROVED

Let v be in D, and let p and q be points below v. Then

    sum of v(x, y) T(p, x, y) = sum of v(x, y) T(q, x, y),

where both sums are over all pairs (x, y).

*Proof.* The proof uses the cocycle equation for q < p < x < y. If p = q,
there is nothing to show. Otherwise we may assume q < p. Lemma 6.2 (b) gives
T(p, x, y) - T(q, x, y) = T(q, p, x) - T(q, p, y). So the difference of the
two sums is

    sum_x T(q, p, x) r_x(v) - sum_y T(q, p, y) c_y(v)
    = sum_x T(q, p, x) (r_x(v) - c_x(v)) = 0. ∎

### Definition 6.6

For v in D, let phi_T(v) be the sum of v(x, y) T(p, x, y) over all pairs
(x, y), where p is any point below v. Such a point exists by Lemma 6.3. The
value does not depend on p by Lemma 6.5. Let W = { v in D : phi_T(v) = 0 }.

### Lemma 6.7 (properties of phi_T) — PROVED

- (a) phi_T is a linear map from D to F.
- (b) phi_T(bd(x, y, z)) = T(x, y, z) for every triple.
- (c) phi_T(g v) = phi_T(v) for all g in G and v in D.
- (d) phi_T is the only linear map from D to F with property (b).

*Proof.* Each part follows from the definition. (a) For two vectors of D,
take one point p below both (Lemma 6.3). The sum with this p is linear.
(b) Let p < x. The value is T(p, y, z) - T(p, x, z) + T(p, x, y). By
Lemma 6.2 (b) for p < x < y < z, this is T(x, y, z). (c) By Lemma 6.4 (a),
g v is in D. If p is below v, then g p is below g v. So
phi_T(g v) = sum of v(x, y) T(g p, g x, g y) = sum of v(x, y) T(p, x, y), by
Lemma 6.2 (a). (d) By Lemma 6.4 (c), the vectors bd(x, y, z) span D. ∎

### Proposition 6.8 (point (iv)) — PROVED

W is an equivariant subspace of Lin_F binom(A_2, 2), and W is contained in D.

*Proof.* The proof uses Lemma 6.7. W is the kernel of a linear map on the
subspace D. For w in W and g in G, the vector g w is in D by Lemma 6.4 (a),
and phi_T(g w) = phi_T(w) = 0 by Lemma 6.7 (c). ∎

### Remark 6.9 (a formula for phi_T) — PROVED

Let v be in D, and let X be a finite subset of A that contains the points of
v. Let (L, c) be a presentation of the tournament on X, and let s be as in
Lemma 6.1. Then phi_T(v) is the sum of v(x, y) s(x, y): the sum of the
coefficients of the pairs (x, y) with x L° y.

*Proof.* The proof extends the presentation to a point below v. We may
assume that X is not empty. Let p be a point below v, and let Y be the set X
with the point p. Let q be the least element of L. If c(q) = 0,
then (L, c) is the normal form of X at q. By the uniqueness in Lemma 3.3, it
is the restriction of the normal form of Y at q. If c(q) = 1, then
(L, 1 - c) is the normal form of X at q, and it is the restriction of the
normal form (L', c') of Y at q; then (L', 1 - c') is a presentation of Y
(Lemma 3.1 (b)) with the restriction (L, c). So in both cases some
presentation of Y has the restriction (L, c) to X. Its order L° extends the
order L° of X, so its function s extends s. By Lemma 6.1 for Y,
T(p, x, y) = s(x, y) - s(p, y) + s(p, x). So phi_T(v) is

    sum of v(x, y) s(x, y) - sum_y c_y(v) s(p, y) + sum_x r_x(v) s(p, x),

and the last two sums cancel, since r_x(v) = c_x(v). ∎

In the second part of the proof of Lemma 3.2, the order L° is the order of
the angles theta(x) in [0, 1). The proof of Lemma 6.1 shows that
T(x, y, z) = 1 if and only if (x, y, z) is a cyclic rotation of an
increasing triple of L°. So T(x, y, z) = 1 if and only if x, y, z follow
each other counterclockwise on the circle. This is the cocycle of
counterexample 1, for the circular order of the points on the circle.

## 7. Point (v): the sets E_Q and the local closure of W

### Lemma 7.1 (E_Q is a linear subspace) — PROVED

In this lemma only, A is any homogeneous structure with a linear order, d is
any number, and V is an equivariant subspace of Lin_F binom(A, d). Let
m <= d and let Q be an orbit of binom(A, m).

- (a) (g v)|_Q(g b) = v|_Q(b) for every automorphism g, every vector v and
  every b in Q.
- (b) E_Q = { w|_Q(c) : w in V, c in Q } is a linear subspace of
  F^{I_d(Q)}.

*Proof.* The proof moves the tuple by an automorphism. (a) Let (O, iota) be
in I_d(Q). Then (g v)_{O, iota}(g b) is the sum of v(g^{-1} a) over all a in
O with a o iota = g b. Put a = g a'. Then a' runs through the elements of O
with a' o iota = b, since g O = O and (g a') o iota = g (a' o iota). So the
sum is v_{O, iota}(b). (b) The map w -> w|_Q(c) is linear. So E_Q contains 0
and is closed under multiplication by scalars. Let w, w' be in V and c, c'
in Q. Some automorphism g maps c' to c. By (a),
w|_Q(c) + w'|_Q(c') = (w + g w')|_Q(c), and w + g w' is in V. ∎

### Lemma 7.2 (the local coefficients for d = 2) — PROVED

In A_2 and for d = 2, the orbits Q and the local coefficients are:

- m = 2: Q = O_+ or Q = O_-. I_2(Q) = {(Q, id)}, and v|_Q(b) = v(b).
- m = 1: Q = A. I_2(A) has the four elements (O_+, iota_1), (O_+, iota_2),
  (O_-, iota_1), (O_-, iota_2), where iota_1(1) = 1 and iota_2(1) = 2. In
  this order, v|_A(b) = (r^+_b(v), c^+_b(v), r^-_b(v), c^-_b(v)). Here
  r^+_b(v) is the sum of v(b, y) over the pairs (b, y) in O_+, c^+_b(v) is
  the sum of v(x, b) over the pairs (x, b) in O_+, and r^-_b, c^-_b are the
  same sums for O_-. We have r_b = r^+_b + r^-_b and c_b = c^+_b + c^-_b.
- m = 0: Q = binom(A, 0). I_2(Q) has the two elements (O_+, e) and (O_-, e),
  where e is the empty map. v|_Q() = (sum of v over O_+, sum of v over O_-).

*Proof.* The proof reads Definition 2.10 of the note. The orbits are in
Lemma 5.1. Inj(2, 2) has the identity only, and a o id is in Q for all a in
O if and only if O = Q. Inj(1, 2) = {iota_1, iota_2}, and a o iota is in A
for every pair a. Inj(0, 2) has the empty map only. The formulas are the
definition of v_{O, iota}(b). ∎

### Proposition 7.3 (the sets E_Q of W) — PROVED

For every field F:

- E_{O_+} = F and E_{O_-} = F;
- E_A = H, where H is the set of the vectors (r^+, c^+, r^-, c^-) of F^4
  with r^+ + r^- = c^+ + c^-;
- E_Q = F^2 for Q = binom(A, 0).

*Proof.* The proof computes the local coefficients of three vectors of W. By
Lemma 5.1 (c) there are triples (x', y', z') with each of the following sets
of arcs. Let g_i = bd(x', y', z') = (y', z') - (x', z') + (x', y') for the
i-th triple.

| vector | arcs | (x', y'), (y', z'), (z', x') arcs? | T | orbit of (x', y') | of (x', z') | of (y', z') |
|---|---|---|---|---|---|---|
| g_1 | (x', y'), (x', z'), (z', y') | yes, no, no | 0 | O_+ | O_+ | O_- |
| g_2 | (y', x'), (x', z'), (y', z') | no, yes, no | 0 | O_- | O_+ | O_+ |
| g_3 | (y', x'), (x', z'), (z', y') | no, no, no | 0 | O_- | O_+ | O_- |

By Lemma 6.4 (b) and Lemma 6.7 (b), each g_i is in D and phi_T(g_i) = 0. So
g_1, g_2, g_3 are in W. By Lemma 7.1, every E_Q is a linear subspace.

m = 2. The coefficient of g_1 at (x', y') in O_+ is 1, and at (y', z') in
O_- it is 1. So E_{O_+} = F and E_{O_-} = F.

m = 1. Since W is contained in D, E_A is contained in H. The dimension of H
is 3. The local coefficients are:

- g_1 at y': the pairs with y' are (y', z') in O_- with the coefficient 1,
  and (x', y') in O_+ with the coefficient 1. So the vector is (0, 1, 1, 0).
- g_1 at z': the pairs with z' are (y', z') in O_- with the coefficient 1,
  and (x', z') in O_+ with the coefficient -1. So the vector is
  (0, -1, 0, 1).
- g_2 at x': the pairs with x' are (x', z') in O_+ with the coefficient -1,
  and (x', y') in O_- with the coefficient 1. So the vector is (-1, 0, 1, 0).

Let a (0, 1, 1, 0) + b (0, -1, 0, 1) + c (-1, 0, 1, 0) = 0. The first entry
gives c = 0, the fourth entry gives b = 0, and then a = 0. So the three
vectors are linearly independent over every field, and E_A = H.

m = 0. The local coefficient of g_1 is (1 - 1, 1) = (0, 1). The local
coefficient of g_3 is (-1, 1 + 1) = (-1, 2). The determinant of these two
vectors is 0 * 2 - 1 * (-1) = 1. So E_Q = F^2. ∎

### Corollary 7.4 (point (v)) — PROVED

The local closure of W is D.

*Proof.* The proof inserts Proposition 7.3 into the definition. A vector v is
in the local closure if and only if v(b) is in F for every pair b, the vector
v|_A(b) is in H for every point b, and v|_Q() is in F^2. Only the second
condition restricts v. By Lemma 7.2 it says r_b(v) = c_b(v) for every point
b. ∎

COMPUTED (Section 11.3, parts E and G): the local coefficients of the four
vectors bd with T = 0 span H (the greatest common divisor of the minors of
size 3 is 1) and F^2 (the same for size 2). For the subspace that these four
vectors generate, and for every structure S with at most 6 points, the
function `local_side` of the crate gives exactly the vectors on S with
r_b = c_b for all b, over F_2, F_3, F_5 and Q.

## 8. Point (vi): a vector of D outside W

### Proposition 8.1 — PROVED

Let x < y < z be points of A_2 such that (x, y), (y, z), (x, z) are arcs. Such
points exist. Let u = bd(x, y, z). Then u is in D, and phi_T(u) = 1. So u is
not in W, for every field F.

*Proof.* The proof evaluates T. The points exist by Lemma 5.1 (c). The pairs
(x, y) and (y, z) are arcs, so T(x, y, z) = 1. By Lemma 6.4 (b), u is in D.
By Lemma 6.7 (b), phi_T(u) = 1, and 1 != 0 in F. ∎

### Theorem 8.2 (counterexample 2) — PROVED

Let F be any field. The structure A_2 is a countably infinite homogeneous
structure with the two binary relations E and `<`, and `<` is a linear order.
It has no algebraicity (H1), and it is primitive on tuples up to length 2
(H2). The set W is an equivariant subspace of Lin_F binom(A_2, 2). The local
closure of W is D, and W != D. So the claim of Conjecture 2.14 fails for A_2,
d = 2 and F.

*Proof.* The proof collects Proposition 3.6, Lemma 4.1, Proposition 5.6,
Proposition 6.8, Corollary 7.4 and Proposition 8.1. ∎

For the witness u, the local coefficients are (0, 0, 0, 0) at x and z, and
(1, 1, 0, 0) = (0, 1, 1, 0) - (-1, 0, 1, 0) at y.

COMPUTED (Section 11.1): the program of [R] finds, by a complete search, that
u is not in the equivariant subspace generated by the four vectors bd with
T = 0, over F_2, F_3, F_5 and Q, and it checks a separating function.

## 9. Check of [R], line by line

### Part 1: [R], Section 2 and Theorem 2.5

All statements of [R], Section 2 are correct. The table gives my check of
each line.

| place in [R] | claim | check |
|---|---|---|
| Notation 2.1, fact (a) | D is an equivariant subspace | Correct. This is Lemma 6.4 (a). |
| fact (b) | bd(x, y, z) is in D; row sums 0, 1, 0, column sums 0, 1, 0 | Correct. Lemma 6.4 (b). |
| fact (c) | delta e is a cocycle | Correct. Each value of e occurs twice with opposite signs, as in the proof of Lemma 6.2 (b). |
| Lemma 2.2 | v = sum of v(x, y) bd(p, x, y) for v in D and p below v | Correct. Lemma 6.4 (c). |
| Lemma 2.3 | the sum of v(x, y) T(p, x, y) does not depend on p | Correct. The equation for q < p < x < y is used with the right signs. Lemma 6.5. |
| text after Lemma 2.3 | no algebraicity gives a point below every finite set; phi_T is linear | Correct. A least element has an orbit with one point under the stabiliser of the empty set. Lemma 6.3. |
| Lemma 2.4 (a) | phi_T(bd(x, y, z)) = T(x, y, z) | Correct. Cocycle equation for p < x < y < z. |
| Lemma 2.4 (b) | phi_T(g v) = phi_T(v) for invariant T | Correct. g p is below g v. |
| Lemma 2.4 (c) | if T = delta e, then phi_T(v) = sum of v(x, y) e(x, y) | Correct. Apply the linear map psi(v) = sum of v(x, y) e(x, y) to Lemma 2.2; psi(bd(p, x, y)) = T(p, x, y). |
| Theorem 2.5, step 1 | W_T is equivariant | Correct. |
| step 2 | W_T != D | Correct. T != 0 since 0 = delta 0, and 0 is invariant. |
| step 3 | the local closure is contained in D | Correct, with one remark. The sum of the entries (O, iota_1) of v restricted to Q at b is r_b(v), because every pair (b, y) with b in Q is in an orbit O with (O, iota_1) in I_2(Q): the first entries of an orbit of pairs form one orbit of points. The same holds for iota_2 and c_b. |
| step 4, start | a linear function lambda that vanishes on E_Q and not on u restricted to Q at b; psi = c phi_T on D with c != 0 | Correct. It needs that E_Q is a linear subspace. [R] does not prove this; see Lemma 7.1. D = W_T + F u holds since W_T is the kernel of phi_T on D and phi_T(u) != 0. |
| step 4, case m = 0 | T = delta e for the invariant function e = lambda_O / c | Correct. psi(bd(x, y, z)) = lambda_{O(y,z)} - lambda_{O(x,z)} + lambda_{O(x,y)}, where O(a) is the orbit of the pair a. |
| step 4, case m = 1 or 2 | T = 0 | Correct. psi(v) uses only the coefficients of the pairs that contain b_1. So T(s) = 0 if b_1 is not in s. If b_1 is in s, some g fixes the other two points of s and moves b_1; then b_1 is not in g s, g s is a triple, and T(s) = T(g s) = 0. |
| conclusion | every u in D with phi_T(u) != 0 is in the local closure and not in W_T | Correct. |
| Remark 2.6 | the test is a finite linear computation on the structures with at most 4 points | Correct for a homogeneous structure. |

The hypotheses of [R], Theorem 2.5 hold for A_2 and T: Lemma 4.1, Lemma 6.2,
and the next lemma. So [R], Theorem 2.5 gives Theorem 8.2 again, without
Section 7.

### Lemma 9.1 ([R], Lemma 6.5: T is not a coboundary) — PROVED

There is no function e on pairs that is constant on O_+ and on O_- and
satisfies T(x, y, z) = e(y, z) - e(x, z) + e(x, y) for all triples. This
holds for values in every field.

*Proof.* The proof evaluates the equation on three triples. Let e = alpha on
O_+ and e = beta on O_-. By Lemma 5.1 (c) the following triples exist.

- Arcs (x, y), (y, z), (x, z): T = 1, and all pairs are in O_+. So
  alpha = 1.
- Arcs (y, x), (z, y), (z, x): only (z, x) is among (x, y), (y, z), (z, x),
  so T = 0. All pairs are in O_-. So beta = 0.
- Arcs (x, y), (y, z), (z, x): T = 1. The pairs (x, y), (y, z) are in O_+,
  and (x, z) is in O_-. So 2 alpha - beta = 1.

The third equation minus two times the first plus the second is 0 = -1. ∎

COMPUTED (Section 11.3, part E): the eight equations, and this combination.
COMPUTED (Section 11.1): the program of [R] gives dim H^2 = 1 over F_2, F_3,
F_5 and Q for this structure.

### Part 2: the other statements of [R] that counterexample 2 uses

I checked every line of the following statements of [R]. All are correct.

| statement of [R] | check |
|---|---|
| Lemma 3.1 (linear orders) | Correct. It is Lemma 3.4 here. |
| Lemma 3.2 (a) (Fraisse) | Correct citation. See Proposition 3.6 and Section 12, item 5. |
| Lemma 3.2 (b), (c) | Correct. They are Lemmas 3.7 and 4.1 here. |
| Lemma 3.3 | Correct. Counterexample 2 does not use it, since A_2 has two orbits of pairs. |
| Lemma 3.4 | Correct. It is Lemma 5.4 here. In Step 1 both cases are complete: the point that moves is outside the set that is fixed. |
| Lemma 4.2 | Correct. I checked the six orders of x, y, z. |
| Lemma 4.3, Corollary 4.4 | Correct. [R] uses them in Lemma 6.5 to get a cut of C_E on A. This report does not need them: Lemma 6.1 on four points is enough for the cocycle equation. |
| Section 6, "every tournament on three points is a local order" | Correct. Both presentations satisfy (R). |
| Lemma 6.1 | Correct. It is Lemma 3.3 here. |
| Lemma 6.2 | Correct. It is Lemma 3.5 here. |
| Lemma 6.3 | Correct. It is the equation m = N - 1 in the proof of Lemma 6.1 here. |
| Lemma 6.4, length 1 | Correct. The four cases are the four cases of Lemma 5.3 here. |
| Lemma 6.4, length 2 | Correct. I checked the four rows of the table (colours of the given points, colour of w, the two places). They are the cases of Lemma 5.5 here. |
| Lemma 6.5 | Correct. It is Lemma 6.2 (b) and Lemma 9.1 here. |
| Theorem 6.6 | Correct. T = 0 on the triples of g_1, g_2, g_3. I computed the vectors (0, 1, 1, 0), (0, -1, 0, 1), (-1, 0, 1, 0), (0, 1) and (-1, 2) again; see Proposition 7.3. |

## 10. Check of [R], Proposition 8.3 (squares and the hexagon)

[R], Proposition 8.3 and [R], Lemma 8.1 are correct. I checked each step.
The notation of [R] is as follows. For an orbit O of pairs, B_O is the space
of the vectors v with support in O such that, for every point x, the sum of
v(x, y) over the pairs (x, y) in O is 0, and the sum of v(w, x) over the
pairs (w, x) in O is 0. These vectors are *balanced*. For a < a' < b < b',
the *square* is

    sq(a, a'; b, b') = (a, b) - (a, b') - (a', b) + (a', b').

For points a_1 < a_2 < a_3 < b_1 < b_2 < b_3, the *hexagon* is

    h = (a_1, b_1) - (a_2, b_1) + (a_2, b_2) - (a_3, b_2) + (a_3, b_3) - (a_1, b_3).

- PROVED. For a < a' < b < b', sq(a, a'; b, b') = bd(a, a', b') - bd(a, a', b):
  the terms (a, a') cancel. A square is in D, since its row sums and column
  sums are 0. So phi_T(sq) = T(a, a', b') - T(a, a', b).
- PROVED. If the four pairs of the square are in O_+, then (a', b) is an arc
  and (b, a) is no arc. So T(a, a', b) = 1 if and only if (a, a') is an arc.
  The same holds for b'. So phi_T(sq) = 0.
- PROVED. Let v = (a, b) - (a, b') - (a', b) + (a', b') be a non-zero vector
  whose four terms are pairs. Then a != a', b != b' and
  max(a, a') < min(b, b'). An exchange of a and a', or of b and b', changes
  the sign of v. So v is a square of [R] or the negative of one. Hence the
  squares of [R] with support in O_+ are, up to the sign, all vectors of
  this form with the four pairs in O_+.
- CITED. The cogs for d = 2 of YBK (Definitions 8.3 and 8.5) and of the
  hexagon paper (Definitions 2.3 and 2.4, Example 2.5, formula (4)) have
  this form with a < a' < b < b'. Both definitions have further conditions.
  One of them is that a and a' are in no relation besides `<`, and the same
  for b and b' (YBK, Remark 8.4; hexagon paper, Definition 2.3). In a
  tournament this never holds. So A_2 has no cog in the sense of these
  papers, and I read "cogs of this orbit" as the squares of [R].
- PROVED. The six-point structure: the order L is a_1, b_3, a_3, b_2, a_2,
  b_1; the colour is 1 for a_3, b_2 and 0 for the other points. By (R):
  (a_1, b_1), (a_2, b_1), (a_3, b_2), (a_1, b_3) are arcs (equal colours,
  first point lower in L); (a_2, b_2), (a_3, b_3) are arcs (different
  colours, first point higher in L); (a_1, a_2) is an arc (equal colours);
  (a_2, a_3) is an arc (different colours, a_3 lower in L); (a_3, a_1) is an
  arc (different colours, a_1 lower in L). With a_1 < a_2 < a_3 < b_1 < b_2
  < b_3 the structure is in K_2.
- PROVED. Every point is in two pairs of h, at the same entry, with opposite
  signs, and all six pairs are in O_+. So h is balanced with support in O_+.
- PROVED. h = - bd(a_1, a_2, b_1) - bd(a_2, a_3, b_2) + bd(a_1, a_3, b_3)
  + bd(a_1, a_2, a_3): I expanded the right side; the terms (a_1, a_2),
  (a_2, a_3), (a_1, a_3) cancel.
- PROVED. T(a_1, a_2, b_1) = 1 (arcs (a_1, a_2), (a_2, b_1)).
  T(a_2, a_3, b_2) = 1 (arcs (a_2, a_3), (a_3, b_2)). T(a_1, a_2, a_3) = 1
  (three arcs). T(a_1, a_3, b_3) = 0 (only (a_3, b_3) is an arc among
  (a_1, a_3), (a_3, b_3), (b_3, a_1)). So phi_T(h) = -1 - 1 + 0 + 1 = -1.
- PROVED. Since phi_T is linear on D and vanishes on all squares in O_+, the
  vector h is not a linear combination of squares with support in O_+.
- PROVED ([R], Lemma 8.1). For a non-zero equivariant subspace W' of B_O:
  E_O = F; E_{O'} = 0 for the other orbit; the local coefficients at points
  and at the empty tuple are 0. So the local closure is B_O.

Consequence (PROVED): W' = { v in B_{O_+} : phi_T(v) = 0 } is an equivariant
subspace with support in the single orbit O_+. It is not zero, since it
contains a square (a transitive tournament on four points gives one). Its
local closure is B_{O_+}, and h is in B_{O_+} and not in W'. So the claim of
the conjecture also fails for a subspace of Lin_F O for one orbit O.

COMPUTED (Section 11.3, part F): the arcs, the angles 0, 160, 320, 170, 330,
130 degrees, the four values of T, and phi_T(h) = -1 in three ways: by the
formula above, by the definition with every possible point p below the six
points (12 structures with 7 points), and by Remark 6.9. COMPUTED (Section
11.1): the program of [R] finds by a complete search that h is not in the
subspace generated by one square, over F_2.

## 11. Computations

All commands run in `/home/user/spaces_with_atoms/experiments/local-coefficients`.
The complete outputs are in the temporary directory
`/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/agents/check2/`
(files `out_check.txt`, `out_boundaries.txt`, `out_local_order.txt`,
`out_cohomology.txt`, `out_bruteforce.txt`).

### 11.1 The four reruns of the program of [R]

    cargo build --release --example refute_nonfree_cocycle

**Command 1.**

    timeout 300 ./target/release/examples/refute_nonfree_cocycle check

Output for the local order (2.6 seconds for the whole command):

    local order S(2) with a linear order
      structures with 0, 1, ... points: [1, 1, 2, 8, 48, 384]; expected [1, 1, 2, 8, 48, 384]; equal: true
      closed under substructures up to 4 points: true
      one-point amalgamation over bases with at most 3 points: amalgamation true, strong true
      primitive on tuples of length 1: true (1 orbits, at most 5 orbitals, 0.0 s)
      primitive on tuples of length 2: true (2 orbits, at most 85 orbitals, 0.1 s)

The whole output (18 lines, three structures) is equal to the text of [R],
Section 9.1, character by character (I compared the two with `diff`).

**Command 2.**

    timeout 300 ./target/release/examples/refute_nonfree_cocycle boundaries local-order

The output has the title and 32 lines, 8 for each of F_2, F_3, F_5, Q (5.7
seconds). The first two of them:

    S: T = 0 | F_2 | generators 4 | S: 3 points | dim local side 1 | u on local side: true | dim certified 1 | dim omega None | joint types 0 | status Certificate | separating function found and checked: not tested | 0.0 s
    S: T = 1 | F_2 | generators 4 | S: 3 points | dim local side 1 | u on local side: true | dim certified 0 | dim omega Some(0) | joint types 5552 | status Counterexample | separating function found and checked: true | 0.4 s

In every field, the four structures with T = 0 have the status Certificate,
and the four structures with T = 1 have the status Counterexample with
"separating function found and checked: true". The numbers of joint types
are 5552, 5548, 5554, 5554. This agrees with [R], Section 9.3. The only
difference from the two lines printed in [R] is the running time (0.4 s
instead of 0.3 s).

**Command 3.**

    timeout 300 ./target/release/examples/refute_nonfree_cocycle local-order

Without further arguments this is the run `local-order one 2` of [R] (one
generator, field F_2). Output (94.7 seconds):

    local order S(2) with a linear order
      squares with all arcs from the lower points to the upper points: 4
      S = hexagon | F_2 | generators 1 | S: 6 points | dim local side 1 | u on local side: true | dim certified 0 | dim omega Some(0) | joint types 241513 | status Counterexample | separating function found and checked: true | 94.7 s
      control: the flat hexagon is a combination of translates of the 4 squares inside its support: true

This agrees with [R], Section 9.3 (there: 89.7 s). [R] says that the command
prints three lines; it prints the title and three lines.

**Command 4.**

    timeout 300 ./target/release/examples/refute_nonfree_cocycle cohomology

The 17 lines of the table are equal to the table of [R], Section 9.6,
character by character. The line of this structure:

    | local order S(2) with a linear order | 2 | 8 | 48 | 0 0 0 0 | 1 1 1 1 |

**What the status "Counterexample" means.** I read `src/instance.rs`,
`src/evans.rs` and `src/local.rs`. For a theory with `is_ramsey` = false, the
function `run_instance` visits all joint types of S and of the support of
each generator (the limit is `usize::MAX / 2`). The status is Counterexample
only if this search is complete and the vectors u on S with Omega_S(u) in
the span of Omega_S of the translates form a smaller space than the local
side. The implication "u in W implies Omega_S(u) in Omega_S(W)" holds for
every structure. So the status proves, without the Ramsey property, that
the instance is not exact. The function `separation` then finds a function f
on the orbits over S, and checks in a second complete pass that f vanishes
on Omega_S of every translate and that f(Omega_S(u)) = 1.

### 11.2 The theory `LocalOrder` of the program

I read `examples/refute_nonfree_cocycle.rs`, lines 161 to 249. PROVED by
reading:

- `colour(s, base, x)` is true if and only if x != base and (base, x) is no
  arc. This is the colour of Lemma 3.3 (a).
- `before(s, base, x, y)` is the relation of Lemma 3.3 (b).
- `admits` tests that E is a tournament, and that `before` at the base
  point 0 is transitive on distinct points. For a tournament, `before` holds
  for exactly one of (x, y), (y, x). If it is transitive, it is a linear
  order L with least element 0, and (L, colour) satisfies (R) by the
  definition of `before`. Conversely, for a local order, Lemma 3.3 says that
  `before` is the order of the normal form. So `admits` accepts exactly the
  structures of K_2.
- `slots` gives, for a new point p, one choice for each place 1, ..., n and
  each colour in the normal form at the first old point. The arc between p
  and an old point q follows (R). By Lemma 3.3, every structure of K_2 that
  extends the old points arises from exactly one choice.
- `is_ramsey` is false.
- The cocycle `majority` in `main` is T. The entries of `boundary_instances`
  are bd. The vector of `local_order_instances` is h, and its generators
  are squares with the four pairs in O_+.

### 11.3 A new brute-force program

The new file is `examples/check_localorder_bruteforce.rs`. It contains a copy
of the theory `LocalOrder` (the code is equal to the lines 45 to 48 and 170
to 249 of the program of [R]; I compared with `diff`; one comment differs).
The rest of the file does not use this theory. It lists the local orders by
the definitions of Section 2 and tests the statements of this report.

    cargo build --release --example check_localorder_bruteforce
    timeout 300 ./target/release/examples/check_localorder_bruteforce 6

The run takes about 7 seconds and ends with the line `ALL CHECKS PASSED`. The
argument 6 is the largest number of points. With the argument 5 the program
runs all parts except the exact test of (H2) for length 2, which needs 6
points.

**Part A: the lists of local orders, and the theory of the program.** The
lists are: all tournaments of presentations (all orders L and all colours
c); all tournaments of n points on a circle with 2n + 1, 4n + 3, 2n and 4n
equally spaced places (two points must not be equal or antipodal); all
tournaments in which, for every point v, neither the points with an arc from
v nor the points with an arc to v contain a cycle of three arcs ("locally
transitive").

    A. Local orders with at most 6 points, by three definitions (six lists)
    4 points: 64 tournaments; presentations 48; circle with 9, 19, 8, 16 places: 48, 48, 48, 48; locally transitive 48; (n-1)! 2^(n-1) = 48; all lists equal: true
    5 points: 1024 tournaments; presentations 384; circle with 11, 23, 10, 20 places: 384, 384, 384, 384; locally transitive 384; (n-1)! 2^(n-1) = 384; all lists equal: true
    6 points: 32768 tournaments; presentations 3840; circle with 13, 27, 12, 24 places: 3840, 3840, 3840, 3840; locally transitive 3840; (n-1)! 2^(n-1) = 3840; all lists equal: true
    4 points: `admits` tested on 65536 binary relations: 0 wrong answers; `types` gives 48 structures, 48 distinct; equal to the list: true
    5 points: `admits` tested on 1024 tournaments: 0 wrong answers; `types` gives 384 structures, 384 distinct; equal to the list: true
    6 points: `admits` tested on 32768 tournaments: 0 wrong answers; `types` gives 3840 structures, 3840 distinct; equal to the list: true
    4 points: `extensions` at every position, 240 cases: equal to the list and without repetition: true; numbers of extensions: {8}
    5 points: `extensions` at every position, 2304 cases: equal to the list and without repetition: true; numbers of extensions: {10}
    crate: closed under substructures up to 6 points: true; one-point amalgamation over bases with at most 4 points: amalgamation true, strong true

The lines for fewer points have the same form, with the numbers 1, 1, 2, 8
of local orders and "true". An ordered structure with n points is a local
order on the points 0 < 1 < ... < n - 1, so the lists are also the lists of
the structures of K_2 up to isomorphism. The lines with `extensions` test
the functions `slots` and `admits` for a new point at every position of
`<`: the result is the list of all structures with one more point that
induce the old structure, each one once. The search for joint types of the
crate uses these extensions.

**Part B: Lemma 3.3 and Lemma 6.1 on all presentations.**

    5 points: each local order and each point p have exactly one presentation with p least and c(p) = 0: true; in it c(x) = 0 iff (p, x) is an arc: true; numbers of presentations of one local order: {10}; C_E = C_(L°) for all presentations: true
    6 points: each local order and each point p have exactly one presentation with p least and c(p) = 0: true; in it c(x) = 0 iff (p, x) is an arc: true; numbers of presentations of one local order: {12}; C_E = C_(L°) for all presentations: true

The lines for 1 to 4 points have the same form, with 2n presentations. The
statement "C_E = C_(L°)" is the equation m = N - 1 of the proof of
Lemma 6.1: at least two of (x, y), (y, z), (z, x) are arcs if and only if
(x, y, z) is a cyclic rotation of an increasing triple of L°. The program
tests it for all triples of distinct points.

**Part C: strong amalgamation.** For every n <= 6 and every partition of
the points into a common part with n0 points and two parts with n1 <= n2
points, the program counts the amalgamation problems: the local orders B_1
and B_2 on the common part with the first part, and on the common part with
the second part, that agree on the common part. It also counts the problems
that a local order on all n points solves. The output calls a problem a
"pair". The two numbers are equal in all 22 cases. The last five lines of
this part (the case (3,1,1) has 5 points, the other cases have 6 points):

    (3,1,1): pairs 288, solved 288, amalgams per pair 1 to 2 | (0,1,5): pairs 384, solved 384, amalgams per pair 10 to 10 | (0,2,4): pairs 96, solved 96, amalgams per pair 40 to 40
    (0,3,3): pairs 64, solved 64, amalgams per pair 60 to 60 | (1,1,4): pairs 768, solved 768, amalgams per pair 5 to 5 | (1,2,3): pairs 384, solved 384, amalgams per pair 10 to 10
    (2,1,3): pairs 1536, solved 1536, amalgams per pair 1 to 4 | (2,2,2): pairs 1152, solved 1152, amalgams per pair 1 to 6 | (3,1,2): pairs 2304, solved 2304, amalgams per pair 1 to 3
    (4,1,1): pairs 3072, solved 3072, amalgams per pair 1 to 2
    linear orders: every amalgamation problem with at most 6 points has a solution on the union: true

**Part D: (H2).**

    O = O_+, structure on x < y: [0>1]: 1 structures with such a point w
    O = O_+, structure on x < y: [1>0]: 1 structures with such a point w
    O = O_-, structure on x < y: [0>1]: 1 structures with such a point w
    O = O_-, structure on x < y: [1>0]: 1 structures with such a point w
    (C1) for O_+: 2 model triples, 4 cases, at least 1 points w in each case
    (C2) for O_+: 2 model triples, 4 cases, at least 1 points w in each case
    (C1) for O_-: 2 model triples, 4 cases, at least 1 points w in each case
    (C2) for O_-: 2 model triples, 4 cases, at least 1 points w in each case
    orbit of points (m = 1): 5 orbitals; invariant equivalence relations: J = {1} (1 orbitals); J = {} (5 orbitals); all are J-equality: true
    orbit O_+ (m = 2): 85 orbitals; invariant equivalence relations: J = {1, 2} (1 orbitals); J = {1} (5 orbitals); J = {} (85 orbitals); J = {2} (5 orbitals); all are J-equality: true
    orbit O_- (m = 2): 85 orbitals; invariant equivalence relations: J = {1, 2} (1 orbitals); J = {1} (5 orbitals); J = {} (85 orbitals); J = {2} (5 orbitals); all are J-equality: true
    crate, `primitive_on_tuples` with m = 1: primitive true (1 orbits, at most 5 orbitals)
    crate, `primitive_on_tuples` with m = 2: primitive true (2 orbits, at most 85 orbitals)

The first eight lines test the statements of the proofs of Lemmas 5.3 and
5.5 on the lists with 3 and 4 points. The next three lines are an exact test
that does not use the crate. An invariant equivalence relation on an orbit O
of m-tuples is a union of orbits of G on O x O (orbitals). An orbital is
given by a structure of K_2 on the points of two tuples a and b of O, with
a and b marked. The orbital of (a, c) is in the composition of the orbitals
of (a, b) and (b, c) if and only if some structure of K_2 with at most 3m
points carries such tuples a, b, c; this uses that A_2 is homogeneous with
age K_2. The program computes all compositions from the lists with at most
3m <= 6 points, then all relations generated by one orbital, and all their
joins. The notation `x>y` means that (x, y) is an arc.

**Part E: the cocycle and the sets E_Q.**

    [0>1 0>2 1>2]: T = 1; delta e = 1 alpha + 0 beta
    [0>2 1>0 1>2]: T = 0; delta e = 0 alpha + 1 beta
    [0>1 1>2 2>0]: T = 1; delta e = 2 alpha + -1 beta
    [1>0 1>2 2>0]: T = 1; delta e = 1 alpha + 0 beta
    [0>1 0>2 2>1]: T = 0; delta e = 0 alpha + 1 beta
    [0>2 1>0 2>1]: T = 0; delta e = -1 alpha + 2 beta
    [0>1 2>0 2>1]: T = 1; delta e = 1 alpha + 0 beta
    [1>0 2>0 2>1]: T = 0; delta e = 0 alpha + 1 beta
    equation of [0>1 1>2 2>0] minus 2 times equation of [0>1 0>2 1>2] plus equation of [1>0 2>0 2>1]: 0 alpha + 0 beta = -1
    cocycle equation over the integers, on all 59568 quadruples of all structures with 4 to 6 points: true
    T(x, y, z) = s(y, z) - s(x, z) + s(x, y) with s(x, y) = [x L° y], for all presentations with 3 to 6 points: true
    [0>2 1>0 1>2]: (r+, c+, r-, c-) at x, y, z: [-1, 0, 1, 0], [1, 0, 0, 1], [0, 0, 0, 0]; (sum on O_+, sum on O_-): [0, 1]
    [0>1 0>2 2>1]: (r+, c+, r-, c-) at x, y, z: [0, 0, 0, 0], [0, 1, 1, 0], [0, -1, 0, 1]; (sum on O_+, sum on O_-): [0, 1]
    [0>2 1>0 2>1]: (r+, c+, r-, c-) at x, y, z: [-1, 0, 1, 0], [0, 0, 1, 1], [0, -1, 0, 1]; (sum on O_+, sum on O_-): [-1, 2]
    [1>0 2>0 2>1]: (r+, c+, r-, c-) at x, y, z: [0, 0, 0, 0], [0, 0, 1, 1], [0, 0, 0, 0]; (sum on O_+, sum on O_-): [0, 1]
    m = 2: a coefficient 1 or -1 at a pair of O_+: true; at a pair of O_-: true
    m = 1: all vectors satisfy r+ + r- = c+ + c-: true; gcd of the minors of size 3: 1; of size 4: 0
    m = 0: gcd of the minors of size 2: 1

The points x, y, z are 0, 1, 2. The structures [0>1 0>2 2>1], [0>2 1>0 1>2]
and [0>2 1>0 2>1] are the triples of g_1, g_2 and g_3 of Proposition 7.3,
and the vectors agree with its proof.

**Part F: the squares and the hexagon.**

    structures on a < a' < b < b' with arcs from a, a' to b, b': 4; phi_T of the square = T(a, a', b') - T(a, a', b): [0, 0, 0, 0]
    the hexagon structure: [0>1 0>3 0>5 1>2 1>3 1>4 2>0 2>4 2>5 3>2 3>4 4>0 4>5 5>1 5>3]; equal to the tournament of the angles 0, 160, 320, 170, 330, 130: true
    the six pairs of h are in O_+: true; all row sums and column sums of h are 0: true
    T(a1, a2, b1), T(a2, a3, b2), T(a1, a3, b3), T(a1, a2, a3) = [1, 1, 0, 1]; phi_T(h) = -T - T + T + T = -1
    structures with 7 points that add a least point p to the hexagon structure: 12; values of the sum of h(x, y) T(p, x, y): {-1}
    the sum of h(x, y) [x L° y]: -1

The points a_1, a_2, a_3, b_1, b_2, b_3 are 0, ..., 5.

**Part G: the local side of the crate.**

    F_2: the local side is the set of the vectors on S with equal row sum and column sum at every point: true; dimensions for 0, 1, ... points: [0, 0, 0, 1, 3, 6, 10]

The lines for F_3, F_5 and Q are the same.

## 12. Remarks on [R]

I found no wrong statement in the parts of [R] that I checked. The following
points are gaps or small inaccuracies.

1. **E_Q is a subspace.** [R], Theorem 2.5, step 4 takes a linear function
   that vanishes on E_Q and not on a vector outside E_Q. [R], Theorem 6.6
   concludes E_{Q_1} = { r^+ + r^- = c^+ + c^- } from three independent
   vectors, which are local coefficients at three different points. Both
   steps need that E_Q is a linear subspace. This is true (Lemma 7.1), and
   the proof needs that W is equivariant and that Q is one orbit.
2. **Presentations and circles.** The remark before [R], Lemma 6.1 says
   without proof that the tournaments with a presentation are the
   tournaments of points on a circle. [R] says that its proofs do not use
   the remark. This is right, but the name "local order" and the description
   of the structure as "S(2) with a linear order" use it. Lemma 3.2 proves
   the remark.
3. **(A, E) is S(2).** [R], Section 10.3 leaves this open. Remark 3.8 gives
   exact citations for it.
4. [R], Theorem 2.5, step 3 uses that the first entries of the pairs of an
   orbit form one orbit of points. This is clear; see the table of Section 9.
5. [R], Lemma 3.2 (a) cites Fraisse's theorem and does not name the joint
   embedding property. It follows from the strong amalgamation of [R] for
   two structures with no common point.
6. [R], Section 9.3 says that each of the three commands prints three lines.
   Each command prints the title and three lines.

## 13. What I did not check

- I did not check counterexamples 1 and 3 ([R], Sections 5 and 7),
  [R], Proposition 8.2, [R], Proposition 10.1, [R], Sections 10.2 and 10.3,
  and the commands of [R], Sections 9.2, 9.4 and 9.5. I read [R], Section 4
  (circular orders) and found no error; this report does not use it.
- I did not rerun `local-order one 3`, `local-order one q` and
  `local-order all`. So the hexagon is COMPUTED over F_2 only, and with one
  generator. The proof of Section 10 covers all fields and all squares.
- The computations of Section 11.3 cover structures with at most 6 points
  (7 points for the hexagon with a point below it). The proofs do not depend
  on them.
- I did not read Lachlan (Lac84) and Cherlin (Che98). Remark 3.8 quotes
  AFP16, KPT05 and JLNW14 from text files made by `pdftotext`.
- I did not check whether A_2 is a Ramsey structure. No argument and no
  computation of this report uses the Ramsey property.
- I did not study (H2) for lengths greater than 2. The case d = 2 does not
  need them.
- I did not run `git pull`. When this task started, the repository had been
  fetched in the same minute (17:33 UTC), and the branch was equal to its
  remote branch. I did not commit and did not push. The only files that I
  added to the repository are this report and
  `experiments/local-coefficients/examples/check_localorder_bruteforce.rs`.
  I did not change any other file.
