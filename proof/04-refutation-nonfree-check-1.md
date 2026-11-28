# Check of counterexample 1 of `04-refutation-nonfree.md`: a circular order with a linear order

Status words: **PROVED** (this file gives a complete argument), **CITED** (with
the exact place in a paper), **COMPUTED** (with the exact command and the
output lines), **OPEN**.

"The report" is `proof/04-refutation-nonfree.md`. "The program" is
`experiments/local-coefficients/examples/refute_nonfree_cocycle.rs`. "The new
program" is `experiments/local-coefficients/examples/check_circular_age.rs`,
which I wrote for this check.

## 1. Result

**Counterexample 1 is valid.** The claim of Conjecture 2.14 fails for the
structure A_1 (a circular order with an independent linear order), for d = 2
and for every field F. Every point of the task has a complete argument below.

| point | result | where | status |
|---|---|---|---|
| (i) K_1 has strong amalgamation; A_1 exists, is homogeneous, satisfies (H1) | holds | Section 3 | PROVED; Fraisse's theorem CITED |
| (ii) (H2) for the lengths 0, 1, 2 | holds | Section 4 | PROVED; COMPUTED by the test of the crate and by an independent search |
| (iii) phi is well defined on D, linear, invariant | holds | Section 5 | PROVED |
| (iv) W is an equivariant subspace | holds | Section 6 | PROVED |
| (v) the local closure of W is D; all sets E_Q | holds | Section 6 | PROVED |
| (vi) a vector of D that is not in W | holds | Section 6 | PROVED |
| Theorem 2.5 of the report | correct | Section 7 | PROVED |
| Proposition 10.1 of the report | correct | Section 8 | PROVED |
| the four commands of the task | same output as Section 9 of the report | Section 9 | COMPUTED |

What I did.

- I wrote my own proof of each point (Sections 3 to 6).
- I read Sections 1 to 5 and 9, Theorem 2.5 and Proposition 10.1 of the report
  line by line. I found no error. I found three small gaps, and I close them
  (Section 10.1).
- I read `src/primitive.rs`, `src/theory.rs`, `src/structure.rs`,
  `src/local.rs`, `src/evans.rs`, `src/instance.rs` and the program. The test
  of `src/primitive.rs` is correct (Section 4.5). The theory `Circular` of the
  program describes exactly the age of A_1 (Section 4.6).
- I wrote the new program. It compares the theory `Circular` with a
  brute-force list of the age, and it finds all invariant equivalence
  relations on pairs by a search that does not use the code of the crate
  (Section 4.7).

I tried to break the counterexample at the hypotheses (H1) and (H2), at the
invariance of phi, and at the sets E_Q. I did not succeed.

## 2. Setting and notation

A *linear order* is a strict linear order. For a statement P, the number [P]
is 1 if P holds and 0 otherwise.

**Circular orders** (Definition 4.1 of the report). Let L be a linear order on
a set X. Then C_L is the set of all triples (x, y, z) in X^3 such that
x L y L z, or y L z L x, or z L x L y. A *circular order* on X is a relation of
the form C_L. A *cut* of a circular order C is a linear order L with C_L = C.

**The class K_1.** K_1 is the class of all finite structures (X; C, <) such
that `<` is a linear order on X and C is a circular order on X.

**Vectors.** A *pair* is an element (x, y) of binom(A, 2), so x < y. A *triple*
is an element of binom(A, 3). For a triple (x, y, z):

    bd(x, y, z) = (y, z) - (x, z) + (x, y).

For a vector v in Lin_F binom(A, 2) and a point p:

    r_p(v) = sum of v(p, y) over all y > p,
    c_p(v) = sum of v(x, p) over all x < p,
    s(v)   = sum of all coefficients of v,
    D      = { v : r_p(v) = c_p(v) for every point p }.

### Fact 2.1 (E_Q is a linear subspace) — PROVED

Let A be a homogeneous structure with a linear order, G = Aut(A), and let W be
an equivariant subspace of Lin_F binom(A, d). Then every set E_Q of the
conjecture is a linear subspace of F^{I_d(Q)}.

*Proof.* The proof moves two tuples of Q to the same place. Let g be in G. Then
g maps every orbit O onto itself, and (g a) o iota = g (a o iota). So
(g w)|_Q(g c) = w|_Q(c) for all w and all c in Q. Let w, w' be in W and c, c'
in Q. Take g with g c' = c. Then w|_Q(c) + w'|_Q(c') = (w + g w')|_Q(c), and
w + g w' is in W. Multiples are clear. ∎

## 3. Point (i): the class K_1, the structure A_1 and (H1)

### Lemma A.1 (indicator formula) — PROVED

Let L be a linear order on X, and let x, y, z be distinct points of X. Then

    [C_L(x, y, z)] = [x L y] + [y L z] - [x L z].

Hence:

- (a) C_L(x, y, z) holds if and only if C_L(y, z, x) holds;
- (b) exactly one of C_L(x, y, z) and C_L(x, z, y) holds.

*Proof.* The proof checks the six orders of x, y, z under L.

| order under L | right side | C_L(x, y, z) |
|---|---|---|
| x, y, z | 1 + 1 - 1 = 1 | holds |
| y, z, x | 0 + 1 - 0 = 1 | holds |
| z, x, y | 1 + 0 - 0 = 1 | holds |
| x, z, y | 1 + 0 - 1 = 0 | fails |
| y, x, z | 0 + 1 - 1 = 0 | fails |
| z, y, x | 0 + 0 - 0 = 0 | fails |

(a) The definition of C_L does not change under a rotation of (x, y, z).
(b) The right sides for (x, y, z) and for (x, z, y) have the sum
[y L z] + [z L y] = 1. ∎

### Lemma A.2 (rotation) — PROVED

Let L be a linear order on X. Let M be a subset of X such that every point of
M is below every point of X \ M in L. Let L' be the linear order "first the
points of X \ M, then the points of M", with the order L inside each part. Then
C_{L'} = C_L.

*Proof.* The proof compares the two indicator formulas. For distinct x, y we
have [x L' y] - [x L y] = [y in M] - [x in M]: both sides are 0 if x and y are
on the same side; both are 1 if x is outside M and y is in M; both are -1 in
the last case. In the formula of Lemma A.1 the three differences cancel:
([y in M] - [x in M]) + ([z in M] - [y in M]) - ([z in M] - [x in M]) = 0. ∎

### Lemma A.3 (the cut at a point) — PROVED

Let C be a circular order on X, and let p be in X. Then C has exactly one cut
with least element p. We call it the *cut at p*. In this cut, y is below z if
and only if C(p, y, z), for distinct y, z other than p. Hence:

- (a) for a subset Y of X that contains p, the restriction of the cut at p to
  Y is the cut at p of the restriction of C to Y;
- (b) a circular order on a finite set with n >= 1 points has exactly n cuts.

*Proof.* The proof rotates a cut, and then reads the cut from C. Let L be a cut
of C, and let M be the set of the points below p in L. The order L' of
Lemma A.2 is a cut of C with least element p. Now let L' be any cut with least
element p, and let y, z be distinct points other than p. By definition,
C(p, y, z) holds if and only if p L' y L' z or y L' z L' p or z L' p L' y. The
last two cases are impossible. So C(p, y, z) holds if and only if y L' z. This
determines L'.
(a) The restriction of a cut of C to Y is a cut of the restriction of C to Y,
since C_L restricted to Y is the circular order of L restricted to Y. Its
least element is p. (b) Every linear order on a finite non-empty set has a
least element. ∎

### Lemma A.4 (two linear orders) — PROVED

Let L_1 and L_2 be linear orders on finite sets B_1 and B_2 that agree on the
intersection of B_1 and B_2. Then some linear order on the union of B_1 and
B_2 extends both. (This is Lemma 3.1 of the report.)

*Proof.* The proof is an induction on the number of points of B_2 outside B_1.
If there is none, then L_2 is the restriction of L_1, and L_1 works. Otherwise
let b be a point of B_2 outside B_1. By induction, a linear order L' on the
union of B_1 and B_2 \ {b} extends L_1 and the restriction of L_2. Let M be
the set of the points of B_2 below b in L_2, and N the set of the points of
B_2 above b. Every point of M is below every point of N in L_2, hence in L'.
Let M' be the set of the points that are in M or below a point of M in L'.
Then M' contains M and no point of N. Put b above all points of M' and below
all other points. The result is a linear order that extends L', hence L_1. It
has M below b and N above b, so it extends L_2. ∎

### Lemma A.5 (the class K_1) — PROVED

- (a) K_1 is closed under isomorphism and under substructures.
- (b) Let B_1 and B_2 be in K_1, and suppose that they induce the same
  structure on the intersection B_0 of their sets of points. Then a structure
  of K_1 on the union of the two sets induces B_1 and B_2.

So K_1 has strong amalgamation. With an empty set B_0, part (b) is the joint
embedding property.

*Proof.* (a) holds since the restriction of C_L to a subset Y is the circular
order of the restriction of L to Y. For (b), the proof glues two cuts. Let C_i
be the circular order of B_i. If B_0 has a point p, let L_i be the cut at p of
C_i. By Lemma A.3 (a), the restrictions of L_1 and of L_2 to B_0 are both the
cut at p of the common circular order on B_0. So L_1 and L_2 agree on B_0. If
B_0 is empty, let L_i be any cut of C_i. By Lemma A.4, a linear order L on the
union extends L_1 and L_2. Then C_L induces C_{L_1} = C_1 and C_{L_2} = C_2. By
Lemma A.4 again, a linear order on the union extends the two orders `<`. ∎

### Lemma A.6 (the structure A_1) — CITED and PROVED

- (a) There is a countably infinite homogeneous structure A_1 = (A; C, <)
  whose finite substructures are, up to isomorphism, exactly the members of
  K_1. The relation `<` is a linear order on A.
- (b) (extension property) Let B be a finite subset of A, and let B' in K_1 be
  a structure whose set of points contains B and that induces the structure
  of A_1 on B. Then some embedding of B' into A_1 fixes every point of B.
- (c) A_1 has no algebraicity. This is (H1).

*Proof.* (a) CITED: Fraisse's theorem in the form of KPT05, Theorem 2.2 (I
read the statement in the text of the paper). Its hypotheses are: K_1 is not
empty, has countably many isomorphism types (the language is finite), and has
the hereditary property, the joint embedding property and the amalgamation
property (Lemma A.5). The structure A_1 is infinite, since K_1 has structures
of every finite size. The relation `<` is a linear order on every finite
subset of A, and the axioms of a linear order speak about at most three
points.

(b) The proof moves a copy of B' with an automorphism. B' is isomorphic to a
finite substructure of A_1, by a map f. The map f(x) -> x, for x in B, is an
isomorphism between finite substructures of A_1. Some g in Aut(A_1) extends
it. Then g f is an embedding of B' that fixes every point of B.

(c) The proof amalgamates n copies of a point. Let S be a finite subset of A,
let a be a point outside S, and let n >= 1. Lemma A.5 (b), applied n - 1 times
with B_0 = S, gives a structure B' in K_1 on S, a and n - 1 new points
a_2, ..., a_n. It induces the structure of A_1 on S and a. For each i, the map
that fixes S and maps a_i to a is an isomorphism onto this structure. By (b),
B' embeds in A_1 by a map that fixes S and a. Let a'_i be the image of a_i.
The points a, a'_2, ..., a'_n are distinct. The map that fixes
S and maps a to a'_i is an isomorphism between finite substructures of A_1.
Some automorphism extends it. It fixes S pointwise. So the orbit of a under
the pointwise stabiliser of S has at least n points, for every n. ∎

So A_1 is a structure of the setting of the conjecture: it is countably
infinite and homogeneous, it has two relations, and one of them is a linear
order.

From now on, A_1 = (A; C, <) is this structure and G = Aut(A_1). For a triple
(x, y, z) let

    t(x, y, z) = [C(x, y, z)].

The report writes T for t.

## 4. Point (ii): the hypothesis (H2)

### Lemma B.1 (orbits and one-point extensions) — PROVED

- (a) A is one orbit, and O = binom(A, 2) is one orbit.
- (b) Two triples are in the same orbit if and only if they have the same
  value of t. Both values occur.
- (c) Let B be a finite subset of A, and let L be a cut of the circular order
  of B. Let w be a new point. Let L+ be a linear order on B and w that extends
  L, and let <+ be a linear order on B and w that extends `<`. Then there is a
  point w' of A outside B such that the map that fixes B and maps w to w' is
  an isomorphism from (B + w; C_{L+}, <+) to the substructure of A_1 on B and
  w'.

*Proof.* The proof uses homogeneity for (a) and (b) and Lemma A.6 (b) for (c).
(a) C contains no triple with a repeated point. So every map between two
points, and every map (x, y) -> (x', y') between two pairs, is an isomorphism
of substructures. (b) Let x < y < z. By Lemma A.1, C contains on these points
exactly the triples (x, y, z), (y, z, x), (z, x, y) if t(x, y, z) = 1, and
exactly (x, z, y), (z, y, x), (y, x, z) if t(x, y, z) = 0. So the map between
two triples is an isomorphism if and only if the values of t are equal. The
structures on 0 < 1 < 2 with the cuts 0, 1, 2 and 0, 2, 1 are in K_1; they
have t = 1 and t = 0. (c) The structure (B + w; C_{L+}, <+) is in K_1. It
induces the structure of A_1 on B, since C_{L+} restricted to B is C_L. Apply
Lemma A.6 (b). ∎

### Lemma B.2 (lengths 0 and 1) — PROVED

Every invariant equivalence relation on binom(A, 0) and on binom(A, 1) is
J-equality for some J.

*Proof.* The set binom(A, 0) has one element. Let ~ be an invariant
equivalence relation on A that is not equality. Then x ~ y for some x < y. By
Lemma B.1 (a), all pairs are in the orbit of (x, y). So x' ~ y' for all
x' < y', and ~ has one class. ∎

### Lemma B.3 (a common neighbour) — PROVED

Let t_0 be 0 or 1.

- (a) Let x < y and x < z with y != z. Then there is a point w above y and z
  with t(x, y, w) = t(x, z, w) = t_0.
- (b) Let x < z and y < z with x != y. Then there is a point w below x and y
  with t(w, x, z) = t(w, y, z) = t_0.

*Proof.* The proof adds one point to the three given points with
Lemma B.1 (c). Let B = {x, y, z}. In each case below we choose the orders L+
and <+ on B and a new point w. Lemma B.1 (c) then gives a point of A in the
place of w, and C holds for a triple with this point if and only if C_{L+}
holds for the same triple with w.

(a) Let L be the cut at x of the circular order of B. Let w be above all
points of B in <+. If t_0 = 1, let w be above all points of B in L+. Then
x L+ y L+ w and x L+ z L+ w, so C_{L+}(x, y, w) and C_{L+}(x, z, w) hold. If
t_0 = 0, let w be directly above x in L+. Then x L+ w L+ y and x L+ w L+ z, so
C_{L+}(x, w, y) and C_{L+}(x, w, z) hold. By Lemma A.1 (b), C_{L+}(x, y, w)
and C_{L+}(x, z, w) fail.

(b) Let L be the cut at z of the circular order of B. Let w be below all
points of B in <+. If t_0 = 1, let w be directly above z in L+. Then
z L+ w L+ x, so C_{L+}(z, w, x) holds. By Lemma A.1 (a), C_{L+}(w, x, z)
holds. The same holds for y. If t_0 = 0, let w be above all points of B in L+.
Then z L+ x L+ w, so C_{L+}(z, x, w) holds. By Lemma A.1 (b), C_{L+}(z, w, x)
fails, and by Lemma A.1 (a), C_{L+}(w, x, z) fails. The same holds for y. ∎

### Proposition B.4 ((H2) for length 2) — PROVED

Every invariant equivalence relation ~ on O = binom(A, 2) is one of four
relations: equality, {1}-equality, {2}-equality, or the relation with one
class (J-equality for the empty set J).

*Proof.* The proof has four steps and a conclusion. Steps 1 and 2 show that
one non-trivial relation between two pairs with a common entry gives all of
them. Step 3 produces such a relation. Step 4 treats pairs with no common
entry.

*Step 1. If (x, y) ~ (x, z) for some y != z, then ~ contains {1}-equality.*
We may assume y < z. Let t_0 = t(x, y, z). Let (x', y') and (x', z') be pairs
with y' != z'. Lemma B.3 (a) gives a point w above y' and z' with
t(x', y', w) = t(x', z', w) = t_0. By Lemma B.1 (b) there are g, h in G with
g(x, y, z) = (x', y', w) and h(x, y, z) = (x', z', w). Then
(x', y') = g(x, y) ~ g(x, z) = (x', w), and in the same way
(x', z') ~ (x', w). So (x', y') ~ (x', z').

*Step 2. If (x, z) ~ (y, z) for some x != y, then ~ contains {2}-equality.*
We may assume x < y. Let t_0 = t(x, y, z). Let (x', z') and (y', z') be pairs
with x' != y'. Lemma B.3 (b) gives a point w below x' and y' with
t(w, x', z') = t(w, y', z') = t_0. Take g, h in G with
g(x, y, z) = (w, x', z') and h(x, y, z) = (w, y', z'). Then
(w, z') = g(x, z) ~ g(y, z) = (x', z') and (w, z') ~ (y', z').

*Step 3. If (a, a') ~ (b, b') with a != b and a' != b', then ~ relates two
distinct pairs with the same first entry.* If a' != b, then a' is outside
S = {a, b, b'}. By (H1), some g in G fixes S pointwise and moves a'. Then
(a, g a') = g(a, a') ~ g(b, b') = (b, b') ~ (a, a'). If a' = b, then
a < a' = b < b', so b' is outside S = {a, a'}. Some g in G fixes a and a' and
moves b'. Then (b, g b') = g(b, b') ~ g(a, a') = (a, a') ~ (b, b').

*Step 4. If ~ contains {1}-equality and relates two pairs (a, a'), (b, b')
with a != b, then ~ has one class. The same holds for {2}-equality and
a' != b'.* Let (p, q) and (p', q') be pairs with p != p'. By Lemma B.1 (a),
some g in G maps the set {a, b} onto the set {p, p'}. Then g(a, a') and
g(b, b') are two related pairs. One of them has the first entry p, and the
other one has the first entry p'. By {1}-equality, (p, q) is related to the
one with the first entry p, and (p', q') is related to the other one. So
(p, q) ~ (p', q'). Two pairs with p = p' are related by {1}-equality.

*Conclusion.* Let ~ be different from equality. Then ~ relates two distinct
pairs. If they have the same first entry, Step 1 applies. If they have the
same second entry, Step 2 applies. Otherwise Step 3 and Step 1 apply. So ~
contains {1}-equality or {2}-equality. Suppose that ~ contains {1}-equality.
If ~ relates no two pairs with different first entries, then ~ is
{1}-equality. Otherwise ~ has one class by Step 4. The case of {2}-equality is
the same. ∎

Lemmas A.6 (c), B.2 and Proposition B.4 give:

**A_1 has no algebraicity, and A_1 is primitive on tuples up to length 2.**

### 4.4 The proof of the report, line by line

Lemma 3.3, Lemma 3.4 and Lemma 5.2 of the report are correct.

- Lemma 3.3: correct. It is Lemma B.2.
- Lemma 3.4, Step 1: correct. In the case a' != b, the point a' is outside
  {a, b, b'}, because a < a', a' != b and a' != b'. In the case a' = b, the
  point b' is outside {a, a'}, because a < a' = b < b'.
- Lemma 3.4, Step 2: correct. It uses (C1) for the triple (x, y, z) and the
  two automorphisms g and h.
- Lemma 3.4, Step 3: correct. The relation on P is transitive because ~
  contains {1}-equality. It is not equality because ~ is not {1}-equality.
- Lemma 3.4, last sentence: correct. Step 1 gives two distinct related pairs
  with a common entry, Step 2 gives {1}-equality or {2}-equality, and Step 3
  finishes.
- Lemma 5.2: correct. The conditions (C1) and (C2) are Lemma B.3 (a) and (b).
  The report uses the same new point w. In (C2), the sentence "C(w, x', z') is
  C(z', w, x')" is Lemma A.1 (a).

My proof of Proposition B.4 has the same plan as Lemma 3.4 of the report. One
step differs: Step 4 uses that G is transitive on pairs, and the report uses
primitivity on points. The search of Section 4.7 is independent of both
proofs.

### 4.5 The test of `src/primitive.rs` — PROVED (by reading the code)

**The test is correct**, under one condition on the theory: for every
structure of the age with fewer than 3 m points and for every position of a
new point, the function `extensions` lists all one-point extensions that are
in the age, each one once. Then `primitive_on_tuples(theory, m)` returns no
exotic relation if and only if every invariant equivalence relation on every
orbit of binom(A, m) is J-equality for some J. The reasons are:

1. *Orbitals.* Let O be an orbit of binom(A, m). By homogeneity, the orbit of
   a pair (a, c) of tuples of O is given by the structure on the points of a
   and c, together with the set of the points of a and the set of the points
   of c. (The tuples are increasing, so a set gives a tuple.) The function
   `joint_types(theory, p, p)` lists these data, each one once.
2. *Relations.* A relation on O is invariant if and only if it is a union of
   orbitals. It is an equivalence relation if and only if its set of orbitals
   contains the orbital of the pairs (a, a), contains the converse of each of
   its orbitals, and contains every orbital in the composition of two of its
   orbitals.
3. *Composition.* `compose(i, k)` visits every structure of the age on the
   points of three tuples a, b, c such that (a, b) is in i and (b, c) is in k,
   and it returns the orbitals of (a, c). By the extension property, such a
   structure exists if and only if such tuples exist in A. The search allows
   every coincidence of points of a and c, and at most |b u c| - m new points.
4. *Closure.* `closure` adds the identity and the converses, and it composes
   all pairs until nothing changes. So it returns the smallest invariant
   equivalence relation that contains the given orbitals.
5. *All relations.* Every invariant equivalence relation is the join of the
   relations `closure({i})` for its orbitals i. `exotic_relation` computes
   `closure({i})` for every orbital i. Then it computes the join of every two
   relations of its list, and it appends new relations until the list is
   closed under joins of two relations. So the list contains every invariant
   equivalence relation, and each one is tested.
6. *J-equality.* `is_equality_on_coordinates` takes for J the set of all
   coordinates at which all pairs of the relation agree. If the relation is
   K-equality for some K, then K is inside J, and the relation is J-equality.

For the theory `Circular`, the condition holds (Section 4.6), and all data of
the test agree with an independent search (Section 4.7).

### 4.6 The theory `Circular` describes exactly the age — PROVED and COMPUTED

A finite structure of the crate has the points 0, ..., n - 1, and `<` is the
order of the numbers. So every structure of K_1 has exactly one copy of this
form.

PROVED (by reading the code).

- `admits(s)` computes the relation "C(0, y, z)" on the points y, z other than
  0. It rejects s if this relation is not a linear order. Otherwise it puts 0
  below this order and accepts s if and only if C is the circular order of the
  resulting linear order. By Lemma A.3, this accepts exactly the circular
  orders.
- `slots(s, p)` takes the cut of the old points at the first old point. It
  offers the n places of the new point p in this cut that are not below the
  first old point, for n >= 2 old points. By Lemma A.3, the circular orders on
  all points that extend the given one correspond to these places, and
  different places give different circular orders. For fewer than 2 old points
  there is no triple, and the theory offers one extension.

COMPUTED. The new program builds the circular order C_L from Definition 4.1
for all k! linear orders L on k points, for k <= 6. It compares this list with
`types`, with `extensions` at every position of the new point, and with
`admits`.

    cargo build --release --example check_circular_age
    timeout 300 ./target/release/examples/check_circular_age age

    the age: the theory `Circular` against the circular orders of all linear orders
      3 points: 6 linear orders L, 2 structures (expected 2); `types` lists 2 structures, no duplicate: true, same set: true; `admits` accepts all: true
      4 points: 24 linear orders L, 6 structures (expected 6); `types` lists 6 structures, no duplicate: true, same set: true; `admits` accepts all: true
      5 points: 120 linear orders L, 24 structures (expected 24); `types` lists 24 structures, no duplicate: true, same set: true; `admits` accepts all: true
      6 points: 720 linear orders L, 120 structures (expected 120); `types` lists 120 structures, no duplicate: true, same set: true; `admits` accepts all: true
      extensions from 3 to 4 points: 8 cases (structure, position of the new point), 24 extensions, equal to the brute-force list in 8 cases
      extensions from 4 to 5 points: 30 cases (structure, position of the new point), 120 extensions, equal to the brute-force list in 30 cases
      extensions from 5 to 6 points: 144 cases (structure, position of the new point), 720 extensions, equal to the brute-force list in 144 cases
      every substructure with one point less is in the list: true
      3 points: `admits` rejects 54 of 54 structures that differ from the list in one tuple
      4 points: `admits` rejects 384 of 384 structures that differ from the list in one tuple
      5 points: `admits` rejects 3000 of 3000 structures that differ from the list in one tuple
      3 points: of all 2^27 ternary relations, `admits` accepts 2; differences from the list: 0
    all checks of this run passed: true

The lines for 0, 1, 2 points and for the extensions up to 3 points are similar
(all equal). The task asks for 5 points; the test of primitivity for pairs
uses structures with up to 6 points, so I compared up to 6 points.

The new program contains a copy of the theory `Circular`, because the theory
is private to the program. The copy is exact:

    diff <(sed -n '45,159p' examples/refute_nonfree_cocycle.rs) <(sed -n '41,155p' examples/check_circular_age.rs)

This command prints nothing.

### 4.7 An independent search for invariant equivalence relations — COMPUTED

The new program does not use `src/theory.rs` or `src/primitive.rs` in this
part. It gives a structure with n points by its *cyclic sequence*: the points
0 < ... < n - 1 in the order of the cut at the point 0. By Lemma A.3 this is a
bijection between the structures of the age with n points and the sequences
that start with 0. For m = 1 and m = 2, the program visits all structures with
3 m points and all triples (a, b, c) of sets of m points. It records the
orbital of (a, c) and the triple of the orbitals of (a, b), (b, c), (a, c).
Three tuples of A lie in a set of 3 m points, so this gives all orbitals and
the exact composition. Then the program lists all sets of orbitals that are
equivalence relations: it starts with equality, and it adds one orbital and
closes, until no new relation appears.

    timeout 300 ./target/release/examples/check_circular_age primitive

    invariant equivalence relations, by a search over all structures with 3 m points
      m = 1: 2 structures with 3 points, 3 orbitals, 13 triples of orbitals, 2 invariant equivalence relations
        a relation with 1 orbitals; all its pairs agree at the coordinates J = [1]; it is J-equality: true
        a relation with 3 orbitals; all its pairs agree at the coordinates J = []; it is J-equality: true
      m = 2: 120 structures with 6 points, 49 orbitals, 15133 triples of orbitals, 4 invariant equivalence relations
        a relation with 1 orbitals; all its pairs agree at the coordinates J = [1, 2]; it is J-equality: true
        a relation with 5 orbitals; all its pairs agree at the coordinates J = [1]; it is J-equality: true
        a relation with 49 orbitals; all its pairs agree at the coordinates J = []; it is J-equality: true
        a relation with 5 orbitals; all its pairs agree at the coordinates J = [2]; it is J-equality: true
      condition (C1) of Lemma 3.4, for both structures on the given points and both values of t: a point w exists: true
      condition (C2) of Lemma 3.4, for both structures on the given points and both values of t: a point w exists: true
    all checks of this run passed: true

So binom(A, 2) has exactly four invariant equivalence relations, as in
Proposition B.4. The number 49 is 1 + 12 + 36: one orbital with 2 points, 12
with 3 points (2 structures, 6 positions of the two pairs), 36 with 4 points
(6 structures, 6 positions).

The same data come out of `src/primitive.rs`:

    timeout 300 ./target/release/examples/check_circular_age compose

    `src/primitive.rs` against the brute-force search
      m = 1: 3 orbitals in both lists: true; same identity: true; same converses: true; same coordinates of agreement: true
      m = 1: compositions: 9 pairs of orbitals, 13 results, equal to the brute-force search in 9 pairs
      m = 1: `primitive_on_tuples` finds an exotic relation: false
      m = 2: 49 orbitals in both lists: true; same identity: true; same converses: true; same coordinates of agreement: true
      m = 2: compositions: 2401 pairs of orbitals, 15133 results, equal to the brute-force search in 2401 pairs
      m = 2: `primitive_on_tuples` finds an exotic relation: false
    all checks of this run passed: true

## 5. Point (iii): the function phi

### Lemma C.1 (D and the vectors bd) — PROVED

D is an equivariant subspace of Lin_F binom(A, 2). Every vector bd(x, y, z) is
in D.

*Proof.* The proof computes row sums and column sums. D is the common kernel
of the linear functions r_p - c_p. Let g be in G. Since g preserves `<`, it
maps the pairs with first entry p onto the pairs with first entry g p. So
r_{g p}(g v) = r_p(v), and in the same way c_{g p}(g v) = c_p(v). Hence g v is
in D if v is in D. The vector bd(x, y, z) has the pairs (y, z), (x, z), (x, y)
with the coefficients 1, -1, 1. Its row sums at x, y, z are -1 + 1 = 0, 1, 0.
Its column sums are 0, 1, 1 - 1 = 0. ∎

### Lemma C.2 (C has a cut on A) — PROVED

There is a linear order L on A with C_L = C.

*Proof.* The proof defines the cut at a point and reduces to finite sets. Fix
p in A. Let p be the least element, and let y be below z if and only if
C(p, y, z), for distinct y, z other than p. Let Y be a finite subset of A that
contains p. The restriction of C to Y is a circular order, since the
substructure on Y is in K_1. So on Y the relation above is the cut at p of
this circular order (Lemma A.3). The axioms of a linear order speak about at
most three points, and the equation C_L = C speaks about three points. Apply
Lemma A.3 to the set Y of these points and p. ∎

### Lemma C.3 (two cuts) — PROVED

Let L and L' be cuts of the same circular order on a set X. Then there is a
function h from X to {-1, 0, 1} such that, for all distinct x, y,

    [x L' y] - [x L y] = h(y) - h(x).

*Proof.* The proof shows that the difference f(x, y) = [x L' y] - [x L y] is
additive. We have f(y, x) = -f(x, y), since [x L y] + [y L x] = 1 for both
orders. By Lemma A.1 for L and for L', f(x, y) + f(y, z) - f(x, z) = 0 for
distinct x, y, z. Fix a point o, and let h(o) = 0 and h(x) = f(o, x). For
x, y other than o, the equation for (o, x, y) gives f(x, y) = h(y) - h(x). The
cases x = o and y = o follow from the definition of h and from
f(y, x) = -f(x, y). ∎

For a cut L of C on A and a vector v, let

    phi_L(v) = sum of v(x, y) over all pairs (x, y) with x L y.

### Proposition C.4 (phi) — PROVED

- (a) For v in D, the value phi_L(v) is the same for all cuts L of C. We
  write phi(v).
- (b) phi is a linear function on D.
- (c) phi(g v) = phi(v) for all g in G and all v in D.
- (d) phi(bd(x, y, z)) = t(x, y, z) for every triple.

*Proof.* (a) The proof uses Lemma C.3. Let L, L' be cuts and h as in the lemma.
Then

    phi_{L'}(v) - phi_L(v) = sum over the pairs (x, y) of v(x, y) (h(y) - h(x))
                           = sum over the points p of h(p) (c_p(v) - r_p(v)) = 0.

All sums are finite, and the equation holds in every field, since h has
integer values.

(b) phi_L is a linear function on Lin_F binom(A, 2).

(c) Let L^g be the linear order with x L^g y if and only if g x L g y. Since g
preserves C, we have C_{L^g}(x, y, z) iff C_L(g x, g y, g z) iff
C(g x, g y, g z) iff C(x, y, z). So L^g is a cut of C. Since
(g v)(x, y) = v(g^{-1} x, g^{-1} y) and g preserves `<`,

    phi_L(g v) = sum of v(x', y') over the pairs (x', y') with g x' L g y' = phi_{L^g}(v).

By (a) this is phi(v), because v is in D. The vector g v is in D by
Lemma C.1.

(d) phi(bd(x, y, z)) = [y L z] - [x L z] + [x L y] = [C(x, y, z)] by
Lemma A.1. ∎

The function phi is the function phi_T of the report: by Lemma 2.4 (c) of the
report, phi_T(v) is the sum of v(x, y) [x L y] for v in D.

COMPUTED (a control, not needed for the proof). For all structures with at
most 7 points and all their cuts, the new program checks the formula of
Lemma A.1 and the statement of Lemma C.3.

    timeout 300 ./target/release/examples/check_circular_age cuts

    the cuts of a circular order
      6 points: 120 structures; identity (a) in 14400 cases (cut, triple); identity (b) for 4320 pairs of cuts; all hold: true
      7 points: 720 structures; identity (a) in 176400 cases (cut, triple); identity (b) for 35280 pairs of cuts; all hold: true
    all checks of this run passed: true

The output has three more lines of the same form, for 3, 4 and 5 points.
Identity (a) is the formula of Lemma A.1 for the cut L. Identity (b) is the
equation of Lemma C.3.

## 6. Points (iv), (v) and (vi)

Let W = { v in D : phi(v) = 0 }.

### Proposition D.1 (point (iv)) — PROVED

W is an equivariant subspace of Lin_F binom(A, 2).

*Proof.* W is the kernel of the linear function phi on the subspace D. If v is
in W and g in G, then g v is in D (Lemma C.1) and phi(g v) = phi(v) = 0
(Proposition C.4 (c)). ∎

### Proposition D.2 (point (v)) — PROVED

The sets E_Q of W are

    E_{Q_2} = F,    E_{Q_1} = F (1, 1),    E_{Q_0} = F,

and the local closure of W is D.

*Proof.* The proof lists the orbits and the index sets, and then uses one
vector of W.

*Orbits.* By Lemma B.1 (a), the orbits of tuples of length at most 2 are
Q_0 = binom(A, 0), Q_1 = A and Q_2 = O = binom(A, 2). The set O is the only
orbit of binom(A, 2).

*Local coefficients.*

- m = 2: Inj(2, 2) has one element, the identity. So I_2(Q_2) = {(O, id)}, and
  v|_{Q_2}(b) = v(b).
- m = 1: Inj(1, 2) = {iota_1, iota_2} with iota_1(1) = 1 and iota_2(1) = 2.
  Both pairs (O, iota_1) and (O, iota_2) are in I_2(Q_1), since Q_1 = A. The
  entry of v|_{Q_1}(b) at (O, iota_1) is the sum of v(a) over the pairs a with
  first entry b. This is r_b(v). The entry at (O, iota_2) is c_b(v). So
  v|_{Q_1}(b) = (r_b(v), c_b(v)) in F^2.
- m = 0: Inj(0, 2) has one element, the empty map. So I_2(Q_0) has one
  element, and v|_{Q_0}() = s(v).

*A vector of W.* By Lemma B.1 (b) there is a triple (x', y', z') with
t(x', y', z') = 0. Let g = bd(x', y', z'). Then g is in D (Lemma C.1) and
phi(g) = 0 (Proposition C.4 (d)). So g is in W, and so is every multiple of g.
The coefficient of g at (x', y') is 1. The row sum and the column sum of g at
y' are both 1. The sum of the coefficients of g is 1 - 1 + 1 = 1.

*The sets E_Q.* E_{Q_2} is a subset of F that contains every element of F
(use the multiples of g at (x', y')). E_{Q_1} is contained in F (1, 1), since
W is contained in D. It contains every multiple of (1, 1) (use the multiples
of g at y'). E_{Q_0} contains every element of F (use the multiples of g).

*The local closure.* A vector v is in the local closure if and only if v(b) is
in F for all pairs b, (r_b(v), c_b(v)) is in F (1, 1) for all points b, and
s(v) is in F. The second condition says that v is in D. The other two
conditions are empty. ∎

### Proposition D.3 (point (vi)) — PROVED

Let (x, y, z) be a triple with C(x, y, z), and let u = bd(x, y, z). Such a
triple exists. Then u is in D, and u is not in W.

*Proof.* The triple exists by Lemma B.1 (b). u is in D by Lemma C.1. By
Proposition C.4 (d), phi(u) = 1, and 1 != 0 in every field. ∎

### Theorem D.4 — PROVED

A_1 satisfies (H1) and (H2) for d = 2. For every field F, the subspace W of
Lin_F binom(A_1, 2) is equivariant, and W is not equal to its local closure.
So the claim of Conjecture 2.14 fails for A_1 and d = 2.

*Proof.* Lemma A.6 (c), Lemma B.2, Proposition B.4, and
Propositions D.1, D.2, D.3. ∎

COMPUTED (a control, not needed for the proof). The new program takes the
generator g = bd(x', y', z') with C(x', z', y'). It prints the vectors that
span the sets E_Q, computed by `local_data` of the crate. It then checks that
the local side, computed by `local_side` of the crate, is the space D on every
structure S with at most 6 points.

    timeout 300 ./target/release/examples/check_circular_age local

    the sets E_Q and the local side of g = bd(x', y', z') with C(x', z', y')
        E_Q for the orbit Q of the tuples of length 0: spanned by the vectors (injection as a bit mask, entry) [[(0, "1")]]
        E_Q for the orbit Q of the tuples of length 1: spanned by the vectors (injection as a bit mask, entry) [[(1, "1"), (2, "1")]]
        E_Q for the orbit Q of the tuples of length 2: spanned by the vectors (injection as a bit mask, entry) [[(3, "1")], [(3, "-1")], [(3, "1")]]
      Q: the local side is D on all 155 structures S with at most 6 points: true
      F_2: the local side is D on all 155 structures S with at most 6 points: true
      F_3: the local side is D on all 155 structures S with at most 6 points: true
      F_5: the local side is D on all 155 structures S with at most 6 points: true
    all checks of this run passed: true

The bit masks 1 and 2 are the injections iota_1 and iota_2. So the middle line
is the vector (1, 1) of Proposition D.2.

## 7. Theorem 2.5 of the report, line by line

**Theorem 2.5 and Lemmas 2.2, 2.3, 2.4 are correct.** I checked every line.
The setting is: A is homogeneous with a linear order and has no algebraicity,
and T is an invariant cocycle that is not delta e for any invariant e.

| part | what I checked | result |
|---|---|---|
| Facts (a), (b), (c) of Notation 2.1 | (a), (b): Lemma C.1 above, which does not use A_1. (c): each value e(., .) occurs twice in delta(delta e), with opposite signs. | correct |
| Lemma 2.2 (cone) | The sum of v(x, y) bd(p, x, y) is v - sum_y c_y(v) (p, y) + sum_x r_x(v) (p, x). The coefficient of (p, q) is r_q(v) - c_q(v) = 0. | correct |
| Lemma 2.3 (apex) | The cocycle equation for q < p < x < y gives T(p, x, y) - T(q, x, y) = T(q, p, x) - T(q, p, y). The sum over v is sum_w T(q, p, w) (r_w(v) - c_w(v)) = 0. | correct |
| A has no least element | A least element is fixed by G. This contradicts (H1) with S empty. | correct |
| phi_T is well defined and linear | Lemma 2.3, and one apex below two supports. | correct |
| Lemma 2.4 (a) | The cocycle equation for p < x < y < z. | correct |
| Lemma 2.4 (b) | g p is below the support of g v, and T(g p, g x, g y) = T(p, x, y). | correct |
| Lemma 2.4 (c) | psi(bd(p, x, y)) = (delta e)(p, x, y), then Lemma 2.2. | correct |
| Step 1 | W_T is the kernel of an invariant linear function on the equivariant subspace D. | correct |
| Step 2 | T != 0 because 0 = delta 0. Then phi_T(bd(s)) = T(s) != 0. | correct |
| Step 3 | See the first note below. | correct |
| Step 4, first part | E_Q is a linear subspace (Fact 2.1), so lambda exists. D = W_T + F u, because W_T is the kernel of a non-zero linear function on D. So psi = c phi_T on D with c != 0. | correct |
| Step 4, case m = 0 | psi(v) is the sum of lambda_O v(a) over all orbits O of pairs and all a in O. Let e(a) = lambda_O / c for a in O. Then psi(bd(s)) = c (delta e)(s), so T(s) = (delta e)(s), and e is invariant. | correct |
| Step 4, case m = 1 or 2 | See the second note below. | correct |

Notes.

- *Step 3.* Let Q be an orbit of points and b in Q. Every pair with first
  entry b lies in an orbit O of pairs, and the first entries of the pairs of
  O form the orbit Q. So (O, iota_1) is in I_2(Q), and the sum of the entries
  (O, iota_1) of v|_Q(b) is r_b(v). The same holds for iota_2 and c_b(v). The
  report uses this without a proof.
- *Step 4, case m = 1 or 2.* The value psi(v) depends only on the coefficients
  of the pairs that contain b_1. So psi(bd(s)) = 0 and T(s) = 0 for every
  triple s without the point b_1. If s contains b_1, then (H1) gives g in G
  that fixes the other two points of s and moves b_1. The triple g s does not
  contain b_1: the point g b_1 is not b_1, and the other two points of g s are
  not b_1. So T(s) = T(g s) = 0. Then T = 0 = delta 0. This is a
  contradiction.

For A_1, the hypotheses of Theorem 2.5 hold (Theorem 5.3 of the report):
t is invariant; t = delta e for e(x, y) = [x L y] by Lemma A.1, so t is a
cocycle; an invariant e is constant, since O is one orbit; then delta e is
constant, and t is not constant. I checked these lines. Sections 5 and 6 above
do not use Theorem 2.5.

## 8. Proposition 10.1 of the report, line by line

**Proposition 10.1 is correct.** For d = 1 the local coefficients are:
v|_P(b) = v(b) for an orbit P of points and b in P; and v|_{Q_0}() is the
vector of the sums of v over the orbits of points.

| line of the proof | what I checked | result |
|---|---|---|
| "Some g fixes S pointwise and moves c" | (H1) for S and c. The point g c is outside S, since g is a bijection that fixes S. | correct |
| "w - g w = w(c) (c - g c) is in W" | g w has the same coefficients on S, and the coefficient w(c) at g c. | correct |
| "a - b in W" is an invariant equivalence relation on P, and it is not equality | It is reflexive (0 is in W), symmetric, transitive (sums), invariant (W is equivariant). It relates c and g c. | correct |
| "a - b is in W for all a, b in P" | Primitivity on tuples of length 1 for the orbit P. | correct |
| m = 1: the support of v is in the orbits that W meets | If W does not meet P, then E_P = 0, so v(b) = 0 for b in P. | correct |
| m = 0: some w in W has the same sums as v | Q_0 has one tuple. So E_{Q_0} is the set of the local coefficients at this tuple of the vectors w in W. | correct |
| "v - w is a combination of differences" | The support of w is in the orbits that W meets. A vector with sum 0 on a set is a combination of differences of points of this set. | correct |

Section 1 of the report states the claim for d <= 1. Proposition 10.1 treats
d = 1. The case d = 0 is clear (PROVED): Lin_F binom(A, 0) is F, the only
local coefficient of v is v itself, and so the local closure of W is W.

## 9. The four commands

All commands run in `experiments/local-coefficients`. The binary is up to
date: `cargo build --release --example refute_nonfree_cocycle` compiles
nothing. Each command ran with `timeout 300` and ended with exit code 0.

| command | section of the report | result |
|---|---|---|
| `./target/release/examples/refute_nonfree_cocycle check` | 9.1 | all 18 lines are equal to the report, also the run times |
| `./target/release/examples/refute_nonfree_cocycle boundaries circular` | 9.2 | the two lines for F_2 are equal to the report; the six lines for F_3, F_5, Q are the same up to the field and the run time, as the report says |
| `./target/release/examples/refute_nonfree_cocycle circular` | 9.2 | for each field: 4 lines with status Certificate and 2 lines with status Counterexample, 51636 joint types, and a checked separating function, as the report says; the run times are 8.7 s to 10.1 s (the report has 9.2 s) |
| `./target/release/examples/refute_nonfree_cocycle cohomology` | 9.6 | all 15 rows of the table are equal to the report |

The lines for structure 1 (COMPUTED):

    timeout 300 ./target/release/examples/refute_nonfree_cocycle check

    circular order with a linear order
      structures with 0, 1, ... points: [1, 1, 1, 2, 6, 24, 120]; expected [1, 1, 1, 2, 6, 24, 120]; equal: true
      closed under substructures up to 5 points: true
      one-point amalgamation over bases with at most 4 points: amalgamation true, strong true
      primitive on tuples of length 1: true (1 orbits, at most 3 orbitals, 0.0 s)
      primitive on tuples of length 2: true (1 orbits, at most 49 orbitals, 0.0 s)

    timeout 300 ./target/release/examples/refute_nonfree_cocycle boundaries circular

    circular order with a linear order
      S: T = 0 | F_2 | generators 1 | S: 3 points | dim local side 1 | u on local side: true | dim certified 1 | dim omega None | joint types 0 | status Certificate | separating function found and checked: not tested | 0.0 s
      S: T = 1 | F_2 | generators 1 | S: 3 points | dim local side 1 | u on local side: true | dim certified 0 | dim omega Some(0) | joint types 796 | status Counterexample | separating function found and checked: true | 0.0 s

The six lines for F_3, F_5 and Q are the same as these two lines, with run
times 0.0 s or 0.1 s.

    timeout 300 ./target/release/examples/refute_nonfree_cocycle circular

    circular order with a linear order: the generators are the even (non-crossing) squares
      even squares: 4, odd squares: 2
      S = even square | F_2 | generators 4 | S: 4 points | dim local side 1 | u on local side: true | dim certified 1 | dim omega None | joint types 0 | status Certificate | separating function found and checked: not tested | 0.0 s
      S = odd square  | F_2 | generators 4 | S: 4 points | dim local side 1 | u on local side: true | dim certified 0 | dim omega Some(0) | joint types 51636 | status Counterexample | separating function found and checked: true | 9.9 s

For each of F_2, F_3, F_5, Q the output has four lines of the first kind and
two lines of the second kind.

    timeout 300 ./target/release/examples/refute_nonfree_cocycle cohomology

    | circular order with a linear order | 1 | 2 | 6 | 0 0 0 0 | 1 1 1 1 |

Remarks on these computations.

- *What "Counterexample" means.* I read `run_instance` and `separation`. The
  theory `Circular` is not declared a Ramsey structure. Then the status
  "Counterexample" needs a complete search over all joint types of S and the
  support of a generator, and the function `separation` finds a linear
  function f on the orbits over S with f(Omega_S(u)) = 1. It checks in a
  second complete search that f vanishes on Omega_S of every translate of a
  generator. This proves that u is not in the subspace that the generators
  generate. It uses no Ramsey property.
- *Agreement with the proof.* PROVED: such a function f exists. Let s_0 be the
  least point of S, and let L be the cut at s_0 of C on A (Lemma C.2). The
  stabiliser of S fixes s_0 and preserves C, so it preserves L. Hence the
  function "sum of v(x, y) [x L y]" is a function of Omega_S(v). On D it is
  phi. It is 0 on the translates of bd(x', y', z') with t = 0, and 1 on u.
- *The numbers of joint types.* COMPUTED: the new program counts the joint
  types by a search over all structures, without the search of
  `src/theory.rs`.

      timeout 300 ./target/release/examples/check_circular_age joint

      numbers of joint types, by a search over all structures (Section 9.2 of the report)
        S with three points and T = 1, generator with T = 0: 796 (the report has 796)
        S = odd square with the cyclic sequence [0, 2, 1, 3], generators: the 4 even squares: 51636 (the report has 51636)
        S = odd square with the cyclic sequence [0, 3, 1, 2], generators: the 4 even squares: 51636 (the report has 51636)
      all checks of this run passed: true

- *The instances with squares.* The command `circular` belongs to
  Proposition 8.2 of the report, which is outside Sections 1 to 5. PROVED (my
  check, for A_1 only). For a < a' < b < b' the square is
  sq = (a, b) - (a, b') - (a', b) + (a', b') = bd(a, a', b') - bd(a, a', b). So
  sq is in D and phi(sq) = t(a, a', b') - t(a, a', b). The four generators are
  the squares with phi = 0. All row sums and all column sums of a square are
  0. So the sets E_Q of the subspace that the generators generate are
  E_{Q_2} = F, E_{Q_1} = 0 and E_{Q_0} = 0, and its local closure is the space
  of the vectors with all row sums and column sums 0. On four points
  0 < 1 < 2 < 3 these equations give v(0, 1) = v(2, 3) = 0 and
  v(0, 2) = v(1, 3) = -v(0, 3) = -v(1, 2). So this space has dimension 1 and
  contains the square of S, as the program says. If S is an odd square, then
  phi is 1 or -1 on its square, and phi is 0 on every translate of a
  generator. So the status "Counterexample" is right.
- *The cohomology.* PROVED by hand for A_1: an invariant function on pairs is
  a constant c, and delta c = c. An invariant function on triples is a pair of
  values (for t = 0 and t = 1); both the constant 1 and t are cocycles. So the
  cocycles have dimension 2, the coboundaries have dimension 1, and
  dim H^2 = 1 over every field. In degree 1, the cocycles are the constants c
  with delta c = c = 0. So dim H^1 = 0. This agrees with the table.
- I also ran two surveys of Section 9.5 (not asked):
  `RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/refute_nonfree_cocycle survey circular 2 3 3`
  and the same with field 3. The numbers (8 generators with 3 points, 16
  instances, 14 certificates, 2 counterexamples; and 20, 40, 38, 2) and the
  first counterexample are equal to the report.

All parts of the new program in one command:

    timeout 300 ./target/release/examples/check_circular_age all

The last line of the output is `all checks of this run passed: true`. The run
takes 14 seconds.

## 10. Gaps, remarks, and what I did not check

### 10.1 Three small gaps of the report

None of them affects a result.

1. Lemma 3.2 (a) of the report cites Fraisse's theorem. The theorem also needs
   the joint embedding property. The report does not state it. It follows
   from the amalgamation statement of Lemma 3.2 with an empty intersection
   (Lemma A.5 above).
2. Theorem 2.5, Step 4, takes a linear function that vanishes on E_Q. This
   needs that E_Q is a linear subspace. The report does not prove it. See
   Fact 2.1.
3. Theorem 2.5, Step 3, identifies a sum of entries of v|_Q(b) with r_b(v).
   The report does not prove it. See the first note of Section 7.

### 10.2 A_1 is not a Ramsey structure — PROVED

The report says that it did not check this (Section 10.3 of the report).

**Claim.** K_1 does not have the Ramsey property. So A_1 is not a Ramsey
structure, and Theorem 2.8 of Evans does not apply to A_1.

*Proof.* The proof colours pairs by a cut. Let P be the structure of K_1 with
two points, and let B be the structure on 0 < 1 < 2 < 3 with the cut
0, 2, 1, 3. Then t(0, 1, 2) = 0 and t(0, 1, 3) = 1. Let Z be any structure of
K_1, and let L be a cut of its circular order. Colour a pair x < y of Z by
[x L y]. Suppose that all pairs of a copy of B in Z have the same colour c. By
Lemma A.1, every triple of this copy has t = c + c - c = c. This is false,
since B has triples with t = 0 and with t = 1. So no copy of B has one colour,
and Z does not satisfy the Ramsey property for P, B and two colours. ∎

### 10.3 The obstruction of Theorem 2.5 vanishes for Ramsey structures — PROVED, with one CITED theorem

The task does not ask for this remark. It says where counterexamples of this
kind can exist.

**Claim.** Let A be a homogeneous structure with a linear order whose age has
the Ramsey property. Then every invariant cocycle T with values in F is
delta e for an invariant function e on pairs. So Theorem 2.5 of the report
never applies to such a structure.

*Proof.* The proof finds e as a fixed point in a compact space. CITED: by
KPT05, Theorem 4.8 (also Evans, Theorem 1.7), the group G = Aut(A) is
extremely amenable: every continuous action of G on a non-empty compact
Hausdorff space has a fixed point. The function T is constant on orbits, and
binom(A, 3) has finitely many orbits. So the set V of 0 and of the values of T
is finite. Let X be the set of all functions e from binom(A, 2) to V with
delta e = T. With the product topology, X is a closed subset of a compact
space, and G acts on it continuously by (g e)(x, y) = e(g^{-1} x, g^{-1} y);
this maps X to X because T is invariant. X is not empty: for a finite set S
with least point p, the function e(p, x) = 0, e(x, y) = T(p, x, y) for
p < x < y in S, and e = 0 outside S, satisfies delta e = T on all triples of
S, by the cocycle equation for p < x < y < z. The sets X_S of the functions
that satisfy delta e = T on the triples of S are closed, not empty, and
X_S contains X_{S'} if S is inside S'. So their intersection X is not empty by
compactness. A fixed point of G in X is an invariant function e with
delta e = T. ∎

Consequences.

- A counterexample of the form of Theorem 2.5 is never a Ramsey structure.
  This agrees with Section 10.2, and with the table of Section 9.6 of the
  report: the seven structures of the crate that are Ramsey structures (see
  `README.md`) have H^2 = 0.
- In A_1 the function e(x, y) = [x L y] is invariant under the automorphisms
  that preserve the cut L. The structure (A; L, <) has two linear orders. The
  function phi is the restriction to D of a function that is invariant only
  under this smaller group; on D it is invariant under G.
- OPEN: whether the claim of Conjecture 2.14 holds under (H1), (H2) and the
  hypothesis that A is a Ramsey structure. I did not study this.

### 10.4 What I did not check

- Sections 6, 7 and 8 of the report (counterexamples 2 and 3, and the
  hexagon), and the lines of Section 9 for these structures, except that the
  four commands print the same lines as the report. Of Section 8, I checked
  only the part of Proposition 8.2 on A_1 that Section 9 above states.
- The surveys of Section 9.5, except the two small runs named in Section 9.
- The sparse linear algebra of `src/linalg.rs` (`Quotient`). The results
  "Counterexample" of Section 9 depend on it. The proof of Sections 3 to 6
  does not depend on any computation.
- The citations Cam13, Hodges and Bod12 of Lemma 3.2 of the report. I read
  only KPT05, Theorems 2.2 and 4.8, and Evans, Theorem 1.7.
- By computation, whether the theory `Circular` is correct for structures with
  more than 6 points. Section 4.6 proves it by reading the code. The command
  `circular` uses structures with up to 8 points; for them, Section 9 confirms
  only the number of the joint types.
