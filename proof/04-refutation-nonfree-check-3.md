# Check of counterexample 3: a two-graph and a linear order

Status words: **PROVED** (this document gives a complete argument), **CITED**
(with the place in a paper), **COMPUTED** (with the exact command and the
output lines in Section 11), **OPEN**.

"The report" is `proof/04-refutation-nonfree.md`. This document checks its
counterexample 3 (Section 7, with Sections 2 and 3, Proposition 8.2 and
Section 9.4) and its Theorem 2.5.

## 1. Result

**Counterexample 3 is valid. I found no error in the mathematics.** Let F be
a field of characteristic 2. The structure A_3 satisfies the setting and the
hypotheses (H1) and (H2) of Conjecture 2.14 for d = 2. The subspace W of the
report is an equivariant subspace, and W is different from its local closure.
I found one defect in the checking code of the program. It has no effect on
this result (last item of the list below).

| point | statement | status | place |
|---|---|---|---|
| (i) | the class K_3 has strong amalgamation; A_3 exists, is countably infinite and homogeneous; its relations are R (arity 3) and the linear order `<` | PROVED; the theorem of Fraisse is CITED | Section 3 |
| (ii) | (H1): A_3 has no algebraicity | PROVED | Section 4 |
| (iii) | (H2) for the lengths 0, 1 and 2 | PROVED; also COMPUTED by two independent programs | Section 5 |
| (iv) | phi_T is well defined, linear and invariant on D; W is an equivariant subspace | PROVED | Section 6 |
| (v) | E_O = F, E_{Q_1} = F (1, 1), E_{Q_0} = F; the local closure of W is D | PROVED; also COMPUTED | Section 7 |
| (vi) | bd(x, y, z) is in D and not in W, for a triple with {x, y, z} in R | PROVED | Section 8 |
| Theorem 2.5 of the report | every line is correct; two facts are used and not written (Lemmas 9.1 and 9.2) | PROVED | Section 9 |

Further results of this check:

- All reruns agree with Section 9 of the report, line by line (Section 11.1,
  COMPUTED).
- The theory `TwoGraph` of the program gives exactly the brute-force list of
  two-graphs with at most 6 points (Section 11.2, COMPUTED).
- A brute-force computation that does not use the code of `src/primitive.rs`
  finds exactly 4 invariant equivalence relations on the pairs: the four
  relations "J-equal" (Section 11.2, COMPUTED).
- For every field of characteristic different from 2, every invariant cocycle
  on A_3 is constant, so Theorem 2.5 gives nothing (Lemma 9.3, PROVED).
- Over F_3, all 160 instances with one generator with 3 points and a set S
  with 4 points are exact, and all 64 instances with one square as generator
  are exact. Each one has a certificate that uses no assumption (Section 11.3,
  COMPUTED). The report has 12 undecided instances here.
- OPEN: whether the claim of the conjecture holds for A_3, d = 2 and a field
  of characteristic different from 2.
- The text of the report has small omissions, and no error (Section 10).
- **One defect in the program, with no effect on the result.** The function
  `OmegaSpan::vanishes_on_all_translates` of `src/evans.rs` is the second
  pass behind the words "separating function found and checked". It reports
  only the last block of joint types, and it forgets a failure in an earlier
  block (Section 11.4, COMPUTED). A complete second pass in the new program
  finds no failure for the instances of counterexample 3 (Section 11.4,
  COMPUTED).

## 2. Setting and notation

- [P] is 1 if the statement P holds, and 0 otherwise.
- A *k-subset* of a set is a subset with k elements.
- A *two-graph* on a set X is a set R of 3-subsets of X such that every
  4-subset of X contains an even number of elements of R. As a relation of
  arity 3: R(x, y, z) holds if and only if x, y, z are distinct and {x, y, z}
  is in R.
- K_3 is the class of all finite structures (X; R, <) such that R is a
  two-graph on X and `<` is a linear order on X.
- A_3 is the structure of Theorem 3.6, with the set of points A, and
  G = Aut(A_3). A *pair* is an element (x, y) of binom(A, 2), so x < y. A
  *triple* is an element of binom(A, 3).
- T(x, y, z) = [{x, y, z} in R] for a triple (x, y, z).
- The local coefficients, the sets I_d(Q) and E_Q, the local closure and the
  hypotheses (H1) and (H2) are as in `experiment.tex` (Definitions 1.26, 2.10
  and 2.12, Conjecture 2.14).

## 3. Point (i): the structure A_3

### Lemma 3.1 (the two-graph of a graph) — PROVED

Let X be a set, and let e be a function from the 2-subsets of X to {0, 1}.
Let R_e be the set of the 3-subsets {x, y, z} of X such that
e(x, y) + e(x, z) + e(y, z) is odd. Then R_e is a two-graph on X.

*Proof.* The proof counts modulo 2. Let Y be a 4-subset of X. Each 2-subset
of Y is contained in exactly two 3-subsets of Y. So the sum, over the four
3-subsets t of Y, of the sum of e over the 2-subsets of t, is even. Hence an
even number of the four inner sums are odd. ∎

### Lemma 3.2 (the graph of a two-graph at a point) — PROVED

Let R be a two-graph on X, and let p be in X. Let e_p(x, y) = [{p, x, y} in R]
for a 2-subset {x, y} without p, and e_p(p, x) = 0. Then R = R_{e_p}.

*Proof.* The proof checks the two kinds of 3-subsets. For {p, x, y}, the sum
of e_p is e_p(x, y) = [{p, x, y} in R]. For {x, y, z} without p, the 4-subset
{p, x, y, z} contains an even number of elements of R. So [{x, y, z} in R]
has the parity of [{p, x, y} in R] + [{p, x, z} in R] + [{p, y, z} in R],
which is the sum of e_p over the 2-subsets of {x, y, z}. ∎

### Lemma 3.3 (two-graphs amalgamate) — PROVED

Let R_1 be a two-graph on X_1, and let R_2 be a two-graph on X_2. Suppose
that R_1 and R_2 contain the same 3-subsets of X_0 = X_1 ∩ X_2. Then there is
a two-graph R on X_1 ∪ X_2 such that, for i = 1, 2, the elements of R inside
X_i are the elements of R_i.

*Proof.* The proof glues two graphs. If X_1 is empty, take R = R_2; if X_2 is
empty, take R = R_1. Otherwise choose p_1 in X_1 and p_2 in X_2, with
p_1 = p_2 in X_0 if X_0 is not empty. Let e_i be the function e_{p_i} of
Lemma 3.2 for R_i.

The functions e_1 and e_2 agree on the 2-subsets of X_0. Indeed, if X_0 has a
2-subset, then p = p_1 = p_2 is in X_0. For a 2-subset {x, y} of X_0 without
p, the set {p, x, y} is inside X_0, so e_1(x, y) = [{p, x, y} in R_1]
= [{p, x, y} in R_2] = e_2(x, y). For a 2-subset with p, both values are 0.

A 2-subset inside X_1 and inside X_2 is inside X_0. So there is a function e
on the 2-subsets of X_1 ∪ X_2 that is e_1 inside X_1, e_2 inside X_2, and 0
on the other 2-subsets. Let R = R_e. It is a two-graph by Lemma 3.1. Let t be
a 3-subset of X_i. All 2-subsets of t are inside X_i, so the sum of e over
them is the sum of e_i. By Lemma 3.2, t is in R if and only if t is in
R_{e_i} = R_i. ∎

### Lemma 3.4 (linear orders amalgamate) — PROVED

Let L_1 and L_2 be linear orders on finite sets X_1 and X_2 that agree on
X_0 = X_1 ∩ X_2. Then some linear order on X_1 ∪ X_2 extends L_1 and L_2.

*Proof.* The proof gives every point a key and compares the keys
lexicographically. For x in X_i, let k_i(x) be the number of points of X_0
that are below x in L_i. For x in X_0 we have k_1(x) = k_2(x); call it k(x).
The key of x in X_0 is (2 k(x) + 1, 0, 0). The key of x in X_i outside X_0 is
(2 k_i(x), i, rank of x in L_i). Different points have different keys: the
first entry is odd exactly for the points of X_0, two points of X_0 have
different values of k, two points of X_i outside X_0 have different ranks,
and the second entry separates X_1 from X_2 outside X_0. So the
lexicographic order of the keys is a linear order L.

Let x be below y in L_i. Every point of X_0 below x is below y. There are
four cases.

- x, y in X_0: k(x) < k(y), since x is below y.
- x in X_0, y not: k_i(y) >= k(x) + 1, so 2 k_i(y) > 2 k(x) + 1.
- y in X_0, x not: k(y) >= k_i(x), so 2 k(y) + 1 > 2 k_i(x).
- x, y not in X_0: k_i(x) <= k_i(y). If they are equal, the second entries
  are both i, and the rank of x is smaller.

In every case the key of x is smaller. So L extends L_1 and L_2. ∎

### Proposition 3.5 (the class K_3) — PROVED

- (a) K_3 is closed under isomorphism and under substructures.
- (b) For every n, K_3 has a structure with n points, and K_3 has finitely
  many structures on a fixed set of n points.
- (c) Strong amalgamation: let (X_1; R_1, <_1) and (X_2; R_2, <_2) be in K_3
  and induce the same structure on X_1 ∩ X_2. Then some structure
  (X_1 ∪ X_2; R, <) in K_3 induces both.

*Proof.* (a) The definition of K_3 does not use the names of the points. A
4-subset of a subset Y of X is a 4-subset of X, and a restriction of a linear
order is a linear order. (b) The empty set is a two-graph, and there are
finitely many relations on a finite set. (c) Lemma 3.3 gives R, and Lemma 3.4
gives `<`. The two conditions that define K_3 are independent, so the result
is in K_3. ∎

Proposition 3.5 (c) gives the amalgamation property and the strong
amalgamation property in the form with embeddings (Definition 1.24 of the
note; KPT05, Section 2). Let f_i be an embedding of a structure B_0 into B_i,
for i = 1, 2. Replace B_1 and B_2 by isomorphic copies such that f_1 and f_2
are inclusions and B_1 ∩ B_2 = B_0. Then (c) gives a structure on B_1 ∪ B_2,
the two inclusions are embeddings, and their images meet in B_0 only. The
case B_0 = ∅ is the joint embedding property.

### Theorem 3.6 (Fraisse) — CITED

KPT05, Theorem 2.2: *Let L be a signature and K a class of finitely generated
structures for L, which is non-empty, countable, and satisfies HP, JEP and
AP. Then there is a unique, up to isomorphism, countable structure A such
that A is ultrahomogeneous and K = Age(A).* In KPT05, a class is "countable"
if it has countably many isomorphism types, HP says that K contains every
finitely generated structure that embeds in a member of K, JEP is the joint
embedding property, AP is the amalgamation property, and Age(A) is the class
of the finitely generated structures that embed in A. "Ultrahomogeneous" is
"homogeneous" in the note. The same statement for relational languages is
Cam13, Theorem 3, and Bod12, Theorem 3.2.2. I read the three statements in
the text files of the papers:

- `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/dl/kpt/kpt.txt`, lines 746 to 749;
- `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/dl/cam/cam.txt`, lines 336 to 342;
- `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/dl/bod/bod.txt`, lines 2651 to 2654.

By Proposition 3.5, the class K_3 satisfies the hypotheses. So there is a
countable homogeneous structure **A_3 = (A; R, <)** whose finite
substructures are, up to isomorphism, the members of K_3. It is unique up to
isomorphism.

### Corollary 3.7 (the setting of the conjecture) — PROVED

A_3 is countably infinite and homogeneous. It has two relations: R of arity
3 and `<` of arity 2. The relation `<` is a linear order on A, and R is a
two-graph on A.

*Proof.* A_3 is infinite, since K_3 has structures of every finite size. The
statements "`<` is a linear order" and "R is a two-graph" speak about at most
4 points. They hold in every finite substructure, since it is in K_3. ∎

### Remark 3.8 (no free amalgamation) — PROVED

The class of finite two-graphs is not closed under free amalgams. Take the
two-graph {{p, x, y}} on {p, x, y} and the empty two-graph on {p, x, z}. They
agree on {p, x}. The free amalgam has the single element {p, x, y} in the
4-subset {p, x, y, z}. So it is not a two-graph. Remark 10.2 shows that the
counterexample does not contradict YBK, Theorem 8.14.

## 4. Point (ii): no algebraicity

### Lemma 4.1 (extension property) — PROVED

Let B be a finite subset of A. Let C be a structure in K_3 whose set of
points contains B and that induces on B the same structure as A_3. Then some
embedding h of C into A_3 satisfies h(x) = x for every x in B.

*Proof.* The proof moves a copy of C by an automorphism. By Theorem 3.6 there
is an embedding f of C into A_3. The map f(x) -> x, for x in B, is an
isomorphism between two finite substructures of A_3. By homogeneity, some g
in G extends it. Let h = g f. ∎

### Lemma 4.2 (H1) — PROVED

Let S be a finite subset of A, and let a be a point outside S. Then the set
{ g(a) : g in G, g(x) = x for every x in S } is infinite.

*Proof.* The proof builds n copies of a over S, for every n >= 1. Let C_1 be
the substructure of A_3 on S ∪ {a}, and a_1 = a. Suppose that C_k in K_3 has
the points of S and k more points a_1, ..., a_k, and that for each i the map
that fixes S and maps a to a_i is an isomorphism from C_1 to a substructure
of C_k. Take a new point a_{k+1} and the structure B on S ∪ {a_{k+1}} such
that the map that fixes S and maps a to a_{k+1} is an isomorphism from C_1 to
B. The structures C_k and B induce the same structure on their intersection
S. Proposition 3.5 (c) gives C_{k+1} in K_3 on the union that induces C_k and
B. So C_{k+1} has the same property with k + 1 points.

The structure C_n induces C_1 on S ∪ {a}. By Lemma 4.1, some embedding h of
C_n into A_3 fixes every point of S ∪ {a}. For each i, the map that fixes S
and maps a to h(a_i) is an isomorphism between finite substructures of A_3.
By homogeneity, some g_i in G extends it. So h(a_i) is in the set of the
lemma. The points h(a_1), ..., h(a_n) are distinct. ∎

### Corollary 4.3 — PROVED

A_3 has no least element. So for every finite set of points, some point is
below all of them.

*Proof.* Every automorphism preserves `<`, so it fixes a least element a.
Then the set of Lemma 4.2 for S = ∅ is {a}, which is finite. ∎

## 5. Point (iii): primitive on tuples up to length 2

### Lemma 5.1 (orbits) — PROVED

- (a) A is one orbit, and binom(A, 2) is one orbit; call it O.
- (b) Two triples are in the same orbit if and only if they have the same
  value of T. Both values occur.

*Proof.* The proof uses homogeneity. Let a and b be increasing m-tuples. The
only map from the points of a to the points of b that preserves `<` maps a_i
to b_i. An automorphism maps a to b if and only if this map is an
isomorphism, by homogeneity. For m <= 2, the relation R has no tuple inside
the points of a or b, so the map is an isomorphism. For m = 3, the map is an
isomorphism if and only if T(a) = T(b). Both structures with three points
are in K_3 (there is no 4-subset), so both occur in A_3. ∎

### Lemma 5.2 (a new point above, a new point below) — PROVED

Let t be 0 or 1.

- (a) Let x' < y' and x' < z' with y' != z'. Then some point w above y' and
  z' satisfies T(x', y', w) = T(x', z', w) = t.
- (b) Let x' < z' and y' < z' with x' != y'. Then some point w below x' and
  y' satisfies T(w, x', z') = T(w, y', z') = t.

*Proof.* The proof adds a point to a structure with three points and uses
Lemma 4.1. Let s = [{x', y', z'} in R]. (a) Let C be the structure on x', y',
z' and a new point w with the following properties. The order of x', y', z'
is as in A_3, and w is the greatest point. The set {x', y', z'} is in R_C if
and only if s = 1. The sets {x', y', w} and {x', z', w} are in R_C if and
only if t = 1. The set {y', z', w} is in R_C if and only if s = 1. The only
4-subset contains 2 s + 2 t elements of R_C. So C is in K_3, and C induces
the structure of A_3 on {x', y', z'}. Lemma 4.1 gives an embedding that fixes
x', y', z'. The image of w is the point. (b) The same, with w as the least
point: {w, x', z'} and {w, y', z'} are in R_C if and only if t = 1, and
{w, x', y'} is in R_C if and only if s = 1. ∎

### Lemma 5.3 (lengths 0 and 1) — PROVED

Every invariant equivalence relation on binom(A, 0) or on A is J-equality for
some J.

*Proof.* The set binom(A, 0) has one element. Let ~ be an invariant
equivalence relation on A that is not equality. Then x ~ y for some x < y.
By Lemma 5.1 (a), every pair is the image of (x, y) under some automorphism.
So x' ~ y' for all x' < y'. So ~ has one class: it is J-equality for J = ∅.
Equality is J-equality for J = {1}. ∎

### Proposition 5.4 (length 2) — PROVED

Every invariant equivalence relation ~ on O = binom(A, 2) is J-equality for
some subset J of {1, 2}.

*Proof.* The proof has four steps. Steps 1 and 2 spread one relation between
two pairs with a common entry to all such pairs. Step 3 finds such a relation.
Step 4 treats pairs with no common entry.

*Step 1. If (x, y) ~ (x, z) for some x < y < z, then (x', y') ~ (x', z') for
all pairs with the same first entry.* Let t = T(x, y, z), and let y' != z'.
Take w from Lemma 5.2 (a). The triples (x', y', w) and (x', z', w) have the
value t. By Lemma 5.1 (b) there are g, h in G with g(x, y, z) = (x', y', w)
and h(x, y, z) = (x', z', w). Then (x', y') = g(x, y) ~ g(x, z) = (x', w)
and (x', z') = h(x, y) ~ h(x, z) = (x', w).

*Step 2. If (x, z) ~ (y, z) for some x < y < z, then (x', z') ~ (y', z') for
all pairs with the same second entry.* Let t = T(x, y, z), and let x' != y'.
Take w from Lemma 5.2 (b), and g, h in G with g(x, y, z) = (w, x', z') and
h(x, y, z) = (w, y', z'). Then (w, z') = g(x, z) ~ g(y, z) = (x', z') and
(w, z') = h(x, z) ~ h(y, z) = (y', z').

*Step 3. If ~ is not equality, then the hypothesis of Step 1 or of Step 2
holds.* Take two different pairs (a, a') ~ (b, b'). If a = b, this is the
hypothesis of Step 1. If a' = b', this is the hypothesis of Step 2. Now let
a != b and a' != b'.

- If a' != b: the point a' is outside S = {a, b, b'}. By Lemma 4.2, some g
  in G fixes every point of S and g(a') != a'. Then
  (a, g(a')) = g(a, a') ~ g(b, b') = (b, b') ~ (a, a'). These are two
  different pairs with the first entry a.
- If a' = b: then a < a' = b < b', so b' is outside {a, a'}. Some g in G
  fixes a and a' and g(b') != b'. Then
  (b, g(b')) = g(b, b') ~ g(a, a') = (a, a') ~ (b, b'). These are two
  different pairs with the first entry b.

*Step 4. Suppose that all pairs with the same first entry are equivalent,
and that (a, a') ~ (b, b') for some a < b. Then ~ has one class.* Let p < q
be points. By Lemma 5.1 (a), some g in G maps (a, b) to (p, q). Then
(p, g(a')) ~ (q, g(b')). So every pair with the first entry p is equivalent
to every pair with the first entry q. The first entries of two pairs are
equal or comparable. So all pairs are equivalent. The same argument works
for second entries.

*Conclusion.* Equality is J-equality for J = {1, 2}. Let ~ be different from
equality. By Step 3 and Step 1 or 2, the relation ~ contains {1}-equality or
{2}-equality. Suppose that it contains {1}-equality. If it is not equal to
{1}-equality, it relates two pairs with different first entries, and Step 4
gives one class (J = ∅). The case of {2}-equality is the same. ∎

Proposition 5.4 follows the proof of Lemma 3.4 and Lemma 7.2 of the report. I
checked these two proofs line by line; they are correct. Lemma 7.2 leaves out
two sentences (Section 10).

COMPUTED (Section 11.2). Two programs confirm Lemma 5.3 and Proposition 5.4.
The exact test of the crate (`primitive_on_tuples`) says "primitive" for the
lengths 1 and 2. An independent brute-force computation lists all invariant
equivalence relations as sets of orbitals: 2 relations on A, and 4 relations
on O, with 1, 5, 5 and 61 orbitals. Each one is J-equality.

## 6. Point (iv): the function phi_T and the subspace W

From Lemma 6.2 on, F is a field of characteristic 2. For a vector v in
Lin_F binom(A, 2) and a point x:

    r_x(v) = sum of v(x, y) over all y > x      (row sum),
    c_x(v) = sum of v(w, x) over all w < x      (column sum),
    D = { v : r_x(v) = c_x(v) for every point x },
    bd(x, y, z) = (y, z) - (x, z) + (x, y)      for a triple (x, y, z).

A point p is *below v* if p is below both entries of every pair a with
v(a) != 0.

### Lemma 6.1 (the space D) — PROVED

D is an equivariant subspace of Lin_F binom(A, 2), over every field. Every
vector bd(x, y, z) is in D.

*Proof.* The maps r_x and c_x are linear, so D is a subspace. Let g be in G.
Since g preserves `<`, the pairs with first entry g(x) are the images of the
pairs with first entry x. So r_{g(x)}(g v) = r_x(v), and in the same way
c_{g(x)}(g v) = c_x(v). So g v is in D if v is in D. For bd(x, y, z), the row
sums at x, y, z are -1 + 1 = 0, 1, 0, and the column sums are 0, 1,
1 - 1 = 0. ∎

### Lemma 6.2 (cocycle equation) — PROVED

For all points x < y < z < w:

    T(y, z, w) - T(x, z, w) + T(x, y, w) - T(x, y, z) = 0   in F.

*Proof.* In characteristic 2 the left side is the sum of the four values. It
is the image in F of the number of elements of R in {x, y, z, w}. This number
is even by Corollary 3.7. ∎

### Lemma 6.3 (independence of the apex) — PROVED

Let v be in D, and let p and q be points below v. Then

    sum of v(x, y) T(p, x, y) = sum of v(x, y) T(q, x, y),

where both sums are over all pairs (x, y).

*Proof.* The proof uses Lemma 6.2 for q < p < x < y. Let q < p. Then
T(p, x, y) - T(q, x, y) = T(q, p, x) - T(q, p, y). So the difference of the
two sums is

    sum over x of T(q, p, x) r_x(v)  -  sum over y of T(q, p, y) c_y(v),

where x and y run over the entries of the pairs in the support of v. This is
the sum of T(q, p, x) (r_x(v) - c_x(v)), which is 0. The case p < q is the
same with p and q exchanged. ∎

### Definition 6.4

For v in D, let phi_T(v) = sum of v(x, y) T(p, x, y) over all pairs (x, y),
for a point p below v. Such a point exists by Corollary 4.3. The value does
not depend on p by Lemma 6.3. Let

    W = { v in D : phi_T(v) = 0 }.

### Lemma 6.5 (properties of phi_T) — PROVED

- (a) phi_T is a linear function on D.
- (b) phi_T(g v) = phi_T(v) for all g in G and v in D.
- (c) phi_T(bd(x, y, z)) = T(x, y, z) for every triple.

*Proof.* Each part is a direct computation. (a) For v, v' in D and scalars,
take one point p below v and v'. The formula with this p is linear. (b) Let p
be below v. Then g(p) is below g v, and (g v)(g(x), g(y)) = v(x, y). So
phi_T(g v) = sum of v(x, y) T(g(p), g(x), g(y)) = sum of v(x, y) T(p, x, y),
since g preserves R and `<`. (c) For p < x, the value is
T(p, y, z) - T(p, x, z) + T(p, x, y). By Lemma 6.2 for p < x < y < z, this is
T(x, y, z). ∎

### Corollary 6.6 — PROVED

W is an equivariant subspace of Lin_F binom(A, 2).

*Proof.* W is the kernel of a linear function on the subspace D. By
Lemma 6.1 and Lemma 6.5 (b), g v is in W for every g in G and v in W. ∎

### Lemma 6.7 (a second formula) — PROVED

Let p be any point, and let v be in D. Then

    phi_T(v) = sum of v(x, y) over the pairs (x, y) with x != p, y != p and {p, x, y} in R.

*Proof.* The proof compares two points p and q. Let s_p(x, y) = [{p, x, y}
in R] if p is not x or y, and s_p(x, y) = 0 otherwise. Let Phi_p(v) be the
sum of v(x, y) s_p(x, y). Let p != q. Let f(x) = [{p, q, x} in R] for x
outside {p, q}, and f(p) = f(q) = 0. Then s_p(x, y) + s_q(x, y) and
f(x) + f(y) have the same parity, for every pair (x, y):

- x, y outside {p, q}: the 4-subset {p, q, x, y} contains an even number of
  elements of R;
- {x, y} = {p, q}: both sides are 0;
- p is x or y, and the other entry z is not q: s_p = 0, s_q = [{q, p, z} in
  R] = f(z), and f(p) = 0;
- q is x or y, and the other entry is not p: the same with p and q exchanged.

So, in F, Phi_p(v) + Phi_q(v) is the sum of v(x, y) (f(x) + f(y)), which is
the sum over x of f(x) (r_x(v) + c_x(v)). This is 0, since r_x(v) = c_x(v)
and F has characteristic 2. So Phi_p(v) does not depend on p. If p is below
v, then Phi_p(v) is the sum of Definition 6.4. ∎

Lemma 6.7 is not needed for the counterexample. It gives a second proof of
Lemma 6.3, and it is the formula that the program tests (Section 11.2, part
`cocycle`, COMPUTED for all two-graphs with at most 6 points).

Remark (not used). D is the space of the 1-cycles of the full simplex on A,
bd is the boundary of a triangle, and T is a 2-cocycle with values in F_2.
The simplex has no homology, so every cycle v is the boundary of a 2-chain c,
and phi_T(v) = T(c).

## 7. Point (v): the sets E_Q and the local closure

By Lemma 5.1 there are three orbits Q for m <= 2: Q_0 = binom(A, 0),
Q_1 = A, and O = binom(A, 2).

### Lemma 7.1 (the local coefficients for d = 2) — PROVED

- I_2(O) = {(O, id)}, and v|_O(b) = v(b).
- I_2(Q_1) = {(O, iota_1), (O, iota_2)}, where iota_1(1) = 1 and
  iota_2(1) = 2, and v|_{Q_1}(b) = (r_b(v), c_b(v)).
- I_2(Q_0) = {(O, empty map)}, and v|_{Q_0}() is the sum of all
  coefficients of v.

*Proof.* The proof reads the definitions. The set Inj(m, 2) has the elements
id for m = 2, iota_1 and iota_2 for m = 1, and the empty map for m = 0. There
is one orbit O of pairs, and a o iota is in the only orbit Q of its length.
So all pairs (O, iota) are in I_2(Q). The entry v_{O, iota}(b) is the sum of
v(a) over the pairs a with a o iota = b. For iota_1 these are the pairs with
first entry b, for iota_2 the pairs with second entry b, and for the empty
map all pairs. ∎

### Proposition 7.2 (the sets E_Q of W) — PROVED

E_O = F, E_{Q_1} = F (1, 1) and E_{Q_0} = F. Hence the local closure of W is
D.

*Proof.* The proof uses one vector of W. By Lemma 5.1 (b) there is a triple
(x', y', z') with T = 0. Let g = bd(x', y', z'). Then g is in D, and
phi_T(g) = 0 by Lemma 6.5 (c). So lambda g is in W for every lambda in F.

- The coefficient of lambda g at (x', y') is lambda. So E_O = F.
- The local coefficient of lambda g at y' is (lambda, lambda). Every w in W
  is in D, so every w|_{Q_1}(c) = (r_c(w), c_c(w)) is in F (1, 1). So
  E_{Q_1} = F (1, 1).
- The sum of the coefficients of lambda g is lambda. So E_{Q_0} = F.

By Lemma 7.1, a vector v is in the local closure if and only if v(b) is in F
for every pair b, (r_b(v), c_b(v)) is in F (1, 1) for every point b, and the
sum of the coefficients is in F. The first and the third condition are
empty. The second condition says that v is in D. ∎

COMPUTED (Section 11.2, part `local`). The functions `local_data` and
`local_side` of the crate give the same sets E_Q for the subspace generated
by g. On every two-graph S with at most 5 points, the local side is the
space of the vectors with support in S and with row sum = column sum.

## 8. Point (vi): a vector of D that is not in W

### Proposition 8.1 — PROVED

Let (x, y, z) be a triple with {x, y, z} in R, and u = bd(x, y, z). Then u is
in D, and u is not in W.

*Proof.* Such a triple exists by Lemma 5.1 (b). The vector u is in D by
Lemma 6.1, and phi_T(u) = T(x, y, z) = 1 by Lemma 6.5 (c). ∎

### Theorem 8.2 — PROVED, with Theorem 3.6 CITED

Let F be a field of characteristic 2. Then A_3 satisfies the setting of
Conjecture 2.14, (H1), and (H2) for d = 2. The set W is an equivariant
subspace of Lin_F binom(A_3, 2). Its local closure is D, and D != W. So the
claim of Conjecture 2.14 fails for A_3, d = 2 and F.

*Proof.* Corollary 3.7, Lemma 4.2, Lemma 5.3, Proposition 5.4, Corollary 6.6,
Proposition 7.2 and Proposition 8.1. ∎

Remark (PROVED). There is a second subspace of the same kind. Let sigma(v) be
the sum of the coefficients of v. Then sigma + phi_T is an invariant linear
function on D. It is 0 on bd of a triple in R, and 1 on bd of a triple
outside R. Its kernel is an equivariant subspace with local closure D (the
proof of Proposition 7.2 works with a triple in R). This explains the 14
instances that are not exact in the survey over F_2 (Section 11.3): 7 for
each of the two subspaces.

## 9. Check of Theorem 2.5 of the report, line by line

Theorem 2.5 says: let A be a homogeneous structure with a linear order and
with no algebraicity, let T be an invariant cocycle that is not delta e for
any invariant function e on pairs, and let W_T = { v in D : phi_T(v) = 0 }.
Then W_T is an equivariant subspace, its local closure is D, and W_T != D.

**The statement and its proof are correct.** The table gives the check of
each line. Two facts are used and not written in the report; Lemmas 9.1 and
9.2 prove them.

| line of the report | check | result |
|---|---|---|
| Fact (a): D is equivariant | as Lemma 6.1 above | correct |
| Fact (b): bd(x, y, z) is in D | row sums 0, 1, 0; column sums 0, 1, 0 | correct |
| Fact (c): delta e is a cocycle | in the sum of the four terms, each of the six values e(., .) occurs once with + and once with - | correct |
| Lemma 2.2 (cone) | the sum is v - sum_y c_y(v) (p, y) + sum_x r_x(v) (p, x) = v | correct |
| Lemma 2.3 (apex) | as Lemma 6.3 above; it uses only the cocycle equation and v in D | correct |
| "A has no least element" | as Corollary 4.3 above | correct |
| phi_T is linear on D | one point p below both supports | correct |
| Lemma 2.4 (a) | cocycle equation for p < x < y < z | correct |
| Lemma 2.4 (b) | g(p) is below the support of g v; T is invariant | correct |
| Lemma 2.4 (c) | psi(bd(p, x, y)) = (delta e)(p, x, y); then Lemma 2.2 and linearity of psi | correct |
| Step 1: W_T is equivariant | fact (a) and Lemma 2.4 (b); W_T is the kernel of a linear function on D | correct |
| Step 2: W_T != D | T != 0 since 0 = delta 0; phi_T(bd(s)) = T(s) | correct |
| Step 3: the local closure is in D | needs Lemma 9.2 | correct |
| Step 4, choice of lambda | needs Lemma 9.1: E_Q is a linear subspace | correct |
| Step 4, "psi = c phi_T on D" | W_T is the kernel of phi_T on D and phi_T(u) != 0, so D = W_T + F u; psi is 0 on W_T, since the local coefficient of every w in W_T at b is in E_Q | correct |
| Step 4, case m = 0 | psi(v) = sum over O of lambda_O times the sum of v over O; e = lambda_O / c on O is invariant; psi(bd(s)) = c (delta e)(s) | correct |
| Step 4, case m = 1 or 2 | psi(v) depends only on the coefficients of pairs that contain b_1; bd(s) has no such pair if s does not contain b_1; for s with b_1, no algebraicity gives g that fixes the other two points and moves b_1, and g(s) is a triple without b_1 with T(g(s)) = T(s) | correct |

### Lemma 9.1 (E_Q is a linear subspace) — PROVED

Let W be an equivariant subspace of Lin_F binom(A, d), and let Q be an orbit
of binom(A, m). Then E_Q is a linear subspace of F^{I_d(Q)}.

*Proof.* The proof uses that the local coefficients commute with the
automorphisms. For g in G, an orbit O, and iota: (g w)_{O, iota}(g(c)) is the
sum of w(g^{-1}(a)) over the tuples a in O with a o iota = g(c). The map
a' -> g(a') is a bijection from the tuples a' in O with a' o iota = c onto
these tuples a. So (g w)|_Q(g(c)) = w|_Q(c). Now take w|_Q(c) and w'|_Q(c')
in E_Q, and g in G with g(c') = c. Then
w|_Q(c) + w'|_Q(c') = (w + g w')|_Q(c), which is in E_Q. Also
lambda w|_Q(c) = (lambda w)|_Q(c). ∎

### Lemma 9.2 (row sums from local coefficients) — PROVED

Let Q be an orbit of points, d = 2, and b in Q. The sum of the entries
v_{O, iota_1}(b) over all (O, iota_1) in I_2(Q) is r_b(v). The sum of the
entries v_{O, iota_2}(b) over all (O, iota_2) in I_2(Q) is c_b(v).

*Proof.* The proof shows that every pair with first entry b is counted once.
Let a be a pair with a_1 = b, and let O be its orbit. The first entry of
every pair g(a) of O is g(b), which is in Q. So (O, iota_1) is in I_2(Q).
The pair a is in exactly one orbit. The argument for iota_2 is the same. ∎

### Lemma 9.3 (characteristic different from 2) — PROVED

Let F be a field of characteristic different from 2. Then every invariant
cocycle on A_3 with values in F is constant, and it is delta e for a constant
function e.

*Proof.* The proof evaluates the cocycle equation on one structure with four
points. An invariant function on triples has a value t_0 on the triples
outside R and a value t_1 on the triples in R (Lemma 5.1). Take
x < y < z < w with {y, z, w} and {x, y, w} in R, and {x, z, w} and {x, y, z}
outside R. This is a two-graph, so these points exist in A_3. The cocycle
equation gives t_1 - t_0 + t_1 - t_0 = 0, so t_0 = t_1. For a constant e with
value c, delta e = c - c + c = c. ∎

So Theorem 2.5 gives no counterexample on A_3 in characteristic different
from 2. This agrees with the line "two-graph ... 1 0 0 0" of the table of
the cohomology groups (Section 11.1).

## 10. Remarks on the text of the report

I read Sections 2, 3 and 7, Lemma 8.1, the part of Proposition 8.2 on A_3,
and Section 9.4. The following table lists every difference between the
report and a complete argument. None of them is an error in the mathematics.
The last row is a defect of the program.

| place | remark | consequence |
|---|---|---|
| Lemma 7.2 | The proof does not say that the point w exists in A_3 (Lemma 3.2 (b) of the report), and that the two new triples are in the orbit of (x, y, z). Lemma 5.2 of the report has these two sentences. | none; see Lemma 5.2 and Step 1 above |
| Theorem 2.5, step 4 | The choice of lambda needs that E_Q is a linear subspace. | none; see Lemma 9.1 |
| Theorem 2.5, step 3 | The formula "r_b(v) - c_b(v)" needs Lemma 9.2. | none |
| Lemma 7.1 | "take a point p_i in each B_i" needs that B_1 and B_2 are not empty. | none; the other case is trivial |
| Section 1, "No structure has free amalgamation" | The report gives no argument for A_3. | none; see Remark 3.8 |
| Lemma 3.2 (a) | The report cites KPT05, Cam13 and Hodges. I read the statements of KPT05 and Cam13. I did not read Hodges. | none |
| Sentence after Theorem 7.3 | "no instance that is not exact over F_3": the survey has 12 undecided instances. | Section 11.3 decides them: all are exact |
| Sections 9.2 to 9.5, "separating function found and checked: true" | The second pass of the crate is not complete (Section 11.4). The first pass is complete, and the function is correct by its construction. | none for counterexample 3: Section 11.4 has a complete second pass |

### Proposition 10.1 (Proposition 8.2 of the report, for A_3) — PROVED

Let F have characteristic 2. Let B be the space of the vectors v with
r_x(v) = c_x(v) = 0 for every point x, and W' = { v in B : phi_T(v) = 0 }.
For a < a' < b < b', let sq = (a, b) - (a, b') - (a', b) + (a', b'). Then sq
is in B, and phi_T(sq) = T(a, a', b') - T(a, a', b). The set W' is an
equivariant subspace, its local closure is B, and every sq with
T(a, a', b) != T(a, a', b') is in B and not in W'.

*Proof.* The proof repeats Sections 6 to 8 for B. We have
sq = bd(a, a', b') - bd(a, a', b), and each of a, a', b, b' is in two pairs
of sq with opposite signs at the same entry. This gives the first two
claims, with Lemma 6.5 (c). B is an equivariant subspace of D, so W' is an
equivariant subspace. Both kinds of sq exist: the values [{a, a', b} in R]
and [{a, a', b'} in R] are free, with [{a, b, b'} in R] equal to their sum
modulo 2 and {a', b, b'} outside R. Let sq_0 be a square in W'. Then E_O = F
(a coefficient of lambda sq_0), and E_{Q_1} = 0 and E_{Q_0} = 0, since all row
sums and column sums of the vectors of B are 0, and the sum of the
coefficients is the sum of the row sums. So the local closure of W' is B. ∎

COMPUTED (Section 11.3, `squares 2`): with one square as generator and the
support of a square as S, random windows give a certificate for 48 of the 64
instances. The other 16 instances are exactly the instances of
Proposition 10.1: the generator has T(a, a', b) = T(a, a', b'), and the
square on S has not.

### Remark 10.2 (no conflict with YBK, Theorem 8.14) — PROVED

The claim of the conjecture depends on a structure only through its
automorphism group and the order `<`. The structures of YBK, Theorem 7.3
have relations of arity at most 2. The group G is not the automorphism group
of a structure on A whose relations are `<` and relations of arity at most
2. So Theorem 8.2 does not contradict YBK, Theorem 8.14.

*Proof.* The proof compares G with the group of (A; <). Let M be such a
structure with Aut(M) = G. Every relation of M is a union of orbits of G on
A or on A^2. By Lemma 5.1 (a), these orbits are A and the sets of the tuples
(x, y) with x = y, with x < y, and with x > y. So every automorphism of
(A; <) is an automorphism of M, and Aut(A; <) = G. By Lemma 4.1, the order
(A; <) is dense and has no endpoints: add a point between two points, above
a point or below a point, with no new element of R. So (A; <) is isomorphic
to (Q; <) (Cantor), which is homogeneous (Example 1.14 of the note). So
Aut(A; <) has one orbit of triples. But G has two orbits of triples
(Lemma 5.1 (b)). ∎

## 11. Computations

All commands run in `experiments/local-coefficients`. Every run has
`timeout 300`.

### 11.1 The commands of the report

    cargo build --release --example refute_nonfree_cocycle
    timeout 300 ./target/release/examples/refute_nonfree_cocycle check
    timeout 300 ./target/release/examples/refute_nonfree_cocycle boundaries two-graph
    timeout 300 ./target/release/examples/refute_nonfree_cocycle two-graph
    timeout 300 ./target/release/examples/refute_nonfree_cocycle cohomology

| command | section of the report | comparison |
|---|---|---|
| `check` | 9.1 | all 18 lines are equal |
| `boundaries two-graph` | 9.4 | all 4 lines are equal (also the times) |
| `two-graph` | 9.4 | equal; 189.4 s here, 189.6 s in the report |
| `cohomology` | 9.6 | all 15 rows are equal |

The lines for A_3 of `check`:

    two-graph with a linear order
      structures with 0, 1, ... points: [1, 1, 1, 2, 8, 64]; expected [1, 1, 1, 2, 8, 64]; equal: true
      closed under substructures up to 5 points: true
      one-point amalgamation over bases with at most 4 points: amalgamation true, strong true
      primitive on tuples of length 1: true (1 orbits, at most 3 orbitals, 0.0 s)
      primitive on tuples of length 2: true (1 orbits, at most 61 orbitals, 0.0 s)

The output of `boundaries two-graph`:

    S: T = 0 | F_2 | generators 1 | S: 3 points | dim local side 1 | u on local side: true | dim certified 1 | dim omega None | joint types 0 | status Certificate | separating function found and checked: not tested | 0.0 s
    S: T = 1 | F_2 | generators 1 | S: 3 points | dim local side 1 | u on local side: true | dim certified 0 | dim omega Some(0) | joint types 5624 | status Counterexample | separating function found and checked: true | 0.9 s
    S: T = 0 | F_3 | generators 1 | S: 3 points | dim local side 1 | u on local side: true | dim certified 1 | dim omega None | joint types 0 | status Certificate | separating function found and checked: not tested | 0.0 s
    S: T = 1 | F_3 | generators 1 | S: 3 points | dim local side 1 | u on local side: true | dim certified 1 | dim omega None | joint types 0 | status Certificate | separating function found and checked: not tested | 0.0 s

The second line is the instance of Theorem 8.2: the generator is bd of a
triple outside R, the set S is a triple in R, and u = bd(S). The program
visits all 5624 joint types, and it finds a separating function. This shows
that u is not in the subspace generated by the generator. The program does
not use the function phi_T. The check of the separating function by the
crate is not complete; Section 11.4 gives a complete check. Over F_3 the
same instance is exact.

The output of `two-graph`:

    even squares: 4, odd squares: 4
    S = odd square  | F_2 | generators 1 | S: 4 points | dim local side 1 | u on local side: true | dim certified 0 | dim omega Some(0) | joint types 2366900 | status Counterexample | separating function found and checked: not tested | 189.4 s

The line for A_3 of `cohomology` (the columns are the numbers of structures
with 2, 3, 4 points, dim H^1 and dim H^2 over F_2, F_3, F_5, Q):

    | two-graph with a linear order | 1 | 2 | 8 | 0 0 0 0 | 1 0 0 0 |

I also ran the two surveys of Section 9.5 of the report for A_3:

    RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/refute_nonfree_cocycle survey two-graph 2 3 4
    RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/refute_nonfree_cocycle survey two-graph 3 3 4

    two-graph with a linear order | d 2 | F_2 | 8 of 8 single generators with 3 points | S: 4 points, 8 structures | instances 64 | proper 64 | certificate 50 | counterexamples 14 | undecided 0 | 34.6 s
    two-graph with a linear order | d 2 | F_3 | 20 of 20 single generators with 3 points | S: 4 points, 8 structures | instances 160 | proper 80 | certificate 148 | counterexamples 0 | undecided 12 | 36.5 s

These numbers are the numbers of the table in Section 9.5 of the report.

The unit tests of the crate pass: `timeout 300 cargo test --release --lib`
gives `test result: ok. 40 passed; 0 failed`.

### 11.2 The new program: brute force

The new file is `examples/check_twograph_bruteforce.rs`. It contains a
verbatim copy of the theory `TwoGraph` of `refute_nonfree_cocycle.rs` (I
compared the two texts with `diff`). Its brute-force code lists all sets of
3-subsets of {0, ..., n - 1} and keeps the sets in which every 4-subset has
an even number of elements. This code does not use the trait `Theory`.

    cargo build --release --example check_twograph_bruteforce
    timeout 300 ./target/release/examples/check_twograph_bruteforce

The run takes 7 seconds. Its last lines are:

    summary: [("lists", true), ("theory", true), ("amalgamation", true), ("conditions", true), ("primitive", true), ("cocycle", true), ("local", true)]
    all checks passed: true

**Part `lists`.** The numbers of two-graphs.

    n = 0, ..., 6: [1, 1, 1, 2, 8, 64, 1024]; expected [1, 1, 1, 2, 8, 64, 1024]; equal: true

**Part `theory`.** The function `types` gives exactly the brute-force list.
The function `admits` is the definition. The function `slots` gives exactly
the extensions by one point.

    n = 5: types gives 64 structures, 64 distinct; brute force gives 64; the two sets are equal: true
    n = 6: types gives 1024 structures, 1024 distinct; brute force gives 1024; the two sets are equal: true
    n = 5: admits agrees with the definition on 1024 of 1024 sets of 3-subsets
    n = 6: admits agrees with the definition on 1048576 of 1048576 sets of 3-subsets
    n = 7: types gives 32768 structures, 32768 distinct, all accepted by admits; expected 2^15 = 32768: true
    admits rejects a relation that is not symmetric and a relation with a repeated point: true
    n = 4: extensions by one point at every position: 40 cases, 320 extensions, 40 cases equal to the brute-force list (as lists without repetition)
    n = 5: extensions by one point at every position: 384 cases, 6144 extensions, 384 cases equal to the brute-force list (as lists without repetition)

The lines for the smaller values of n are of the same form, and no line
reports a difference. For more than 6 points, the correctness of `slots`
rests on Lemmas 3.1 and 3.2:
the choices of the slot are the sets N of old points, and the extensions of
a two-graph by one point correspond to these sets one to one.

**Part `amalgamation`.** For every pair of sets X_1, X_2 with union
{0, ..., n - 1} and all two-graphs B_1 on X_1 and B_2 on X_2 that agree on
the intersection, the program searches a two-graph on the union that induces
both. The order is the order of the numbers. So this covers every linear
order on the union that extends the two orders.

    n = 5: 243 pairs (X1, X2), 6192 amalgamation problems, 0 without a two-graph on the union
    n = 6: 729 pairs (X1, X2), 204096 amalgamation problems, 0 without a two-graph on the union

**Part `conditions`.** The two-graphs with 4 points that Lemma 5.2 needs
(conditions (C1) and (C2) of Lemma 3.4 of the report).

    s = 0, t = 0: two-graphs for (C1): 1; for (C2): 1
    s = 0, t = 1: two-graphs for (C1): 1; for (C2): 1
    s = 1, t = 0: two-graphs for (C1): 1; for (C2): 1
    s = 1, t = 1: two-graphs for (C1): 1; for (C2): 1

**Part `primitive`.** An *orbital* is an orbit of pairs of increasing
m-tuples. It is given by the two-graph on the points of both tuples and by
the places of the two tuples. An invariant equivalence relation is a set of
orbitals that contains the identity and is closed under converse and
composition. The orbital of (a, c) is in the composition of the orbitals i
and k if and only if some two-graph on the points of three tuples a, b, c
gives i for (a, b) and k for (b, c); "if" holds by Lemma 4.1. So the
brute-force list up to 3 m = 6 points gives the compositions exactly. The
program computes the relation generated by each orbital, and all joins.

    length 1: 3 orbitals; by number of points [1, 2]
      relation with 1 orbitals: its pairs agree at the coordinates J = [1]; it is J-equality: true
      relation with 3 orbitals: its pairs agree at the coordinates J = []; it is J-equality: true
      2 invariant equivalence relations; expected 2; every one is J-equality: true
      test of the crate (primitive_on_tuples): primitive true (1 orbits, at most 3 orbitals)
    length 2: 61 orbitals; by number of points [1, 12, 48]
      relation with 1 orbitals: its pairs agree at the coordinates J = [1, 2]; it is J-equality: true
      relation with 5 orbitals: its pairs agree at the coordinates J = [1]; it is J-equality: true
      relation with 5 orbitals: its pairs agree at the coordinates J = [2]; it is J-equality: true
      relation with 61 orbitals: its pairs agree at the coordinates J = []; it is J-equality: true
      4 invariant equivalence relations; expected 4; every one is J-equality: true
      test of the crate (primitive_on_tuples): primitive true (1 orbits, at most 61 orbitals)

**Part `cocycle`.** Over F_2, a vector of D with support in n points is a set
of pairs in which every point is in an even number of pairs. For every
two-graph with n <= 6 points and every such vector, the program tests
Lemma 6.7 (the value does not depend on p), Lemma 6.5 (c), and the formula
of Definition 6.4 for every point below the support.

    n = 6: D has 2^10 vectors with support in n points and is spanned by the boundaries: true
           two-graphs: 1024; phi_p does not depend on p: 1024; phi(bd(x, y, z)) = [R(x, y, z)] for all triples: 1024; the formula with an apex below the support agrees: 1024
    control, n = 5: 1024 sets of 3-subsets; phi_p does not depend on p for 64 of them; 64 of these are two-graphs; number of two-graphs: 64

The lines for n = 3, 4, 5 are of the same form. The control shows that the
test can fail: for a set of 3-subsets that is not a two-graph, the value
depends on p.

**Part `local`.** The sets E_Q of the subspace generated by g = bd of a
triple outside R, computed by `local_data`, and the local side computed by
`local_side`.

    local: the sets E_Q of the subspace generated by bd of a triple outside R, over F_2
      Q with 0 points: entries (O, iota) with iota = [0] (bit masks of positions); spanning vectors [[1]]; dimension of E_Q: 1
      Q with 1 points: entries (O, iota) with iota = [1, 2] (bit masks of positions); spanning vectors [[1, 1]]; dimension of E_Q: 1
      Q with 2 points: entries (O, iota) with iota = [3] (bit masks of positions); spanning vectors [[1], [1], [1]]; dimension of E_Q: 1
      n = 4: 8 two-graphs S; the local side on S is D (dimension 3, row sum = column sum, contains all boundaries) for 8 of them
      n = 5: 64 two-graphs S; the local side on S is D (dimension 6, row sum = column sum, contains all boundaries) for 64 of them

The lines for n <= 3 are of the same form. The lines over F_3 are the same,
with the spanning vectors [[1], [2], [1]] for Q with 2 points.

### 11.3 The new program: certificates by windows

A *window* is a finite two-graph that contains S. The program takes random
windows with 4, 7, 10, 13, 16 and 20 points. A window is the two-graph R_e of
a random graph e (Lemma 3.1) that induces S. The program checks that each
window is in K_3 and induces S. It computes the span of all translates of
the generator inside the windows, intersected with the vectors with support
in S (function `window_trace` of the crate). If this span has the dimension
of the local side, the instance is exact. This needs no assumption.

    timeout 300 ./target/release/examples/check_twograph_bruteforce windows 3
    timeout 300 ./target/release/examples/check_twograph_bruteforce squares 3

    windows: single generators with 3 points over F_3, S with 4 points, at most 36 random windows for each instance
      certificates by number of windows (windows, instances): [(1, 6), (2, 24), (3, 39), (4, 53), (5, 20), (6, 10), (8, 2), (9, 1), (10, 1), (11, 1), (12, 1), (17, 1), (18, 1)]; the sizes of the windows are 4, 7, 10, 13, 16, 20, 4, ...
      F_3: 20 generators, 160 instances; exact with a certificate: 160; not exact (complete search of the crate): 0; undecided: 0
    windows: the 8 squares as single generators over F_3, S with 4 points, at most 36 random windows for each instance
      certificates by number of windows (windows, instances): [(1, 8), (2, 7), (3, 11), (4, 14), (5, 17), (6, 6), (9, 1)]; the sizes of the windows are 4, 7, 10, 13, 16, 20, 4, ...
      F_3: 8 generators, 64 instances; exact with a certificate: 64; not exact (complete search of the crate): 0; undecided: 0

So over F_3 all 160 instances of the survey of the report are exact, also
the 12 instances that the report leaves undecided. Eight instances need more
than 6 windows here. The program of the report uses the set S and 6 random
windows for each instance.

The same runs over F_2 are a control:

    timeout 300 ./target/release/examples/check_twograph_bruteforce windows 2
    timeout 300 ./target/release/examples/check_twograph_bruteforce squares 2

    F_2: 8 generators, 64 instances; exact with a certificate: 50; not exact (complete search of the crate): 14; undecided: 0
    F_2: 8 generators, 64 instances; exact with a certificate: 48; not exact (complete search of the crate): 0; undecided: 16

In the first run, the 14 instances without a certificate are: the generator
bd of a triple outside R with each of the 7 sets S that contain a triple in
R, and the generator bd of a triple in R with each of the 7 sets S that
contain a triple outside R. For each one the output has
"dim local side 3, dim certified 2; crate: dim omega Some(2), status
Counterexample". This is what Theorem 8.2 and the remark after it predict:
the kernel of phi_T (or of sigma + phi_T) has codimension 1 in the vectors
of D with support in S. In the second run, the 16 instances without a
certificate are the instances of Proposition 10.1 (4 generators with
T(a, a', b) = T(a, a', b'), and 4 sets S with T(a, a', b) != T(a, a', b')).
For these 16 instances the program runs no complete search; Proposition 10.1
proves that they are not exact.

### 11.4 The second pass over the joint types

**A defect of the crate.** The function `evans::separation` computes a
separating function f from a complete search over the joint types (first
pass). Then it calls `OmegaSpan::vanishes_on_all_translates` to test f on
all translates again (second pass). This function has one search for each
generator and each number j of points of the translate outside S. Its
result is the variable `vanishes`. Every visited joint type overwrites this
variable, and a failure stops only the current search. So a later search
with no failure sets the result to true again. The result says only whether
f is zero on the joint types of the last search that visits a joint type.

    timeout 300 ./target/release/examples/check_twograph_bruteforce second-pass

    second-pass: the function vanishes_on_all_translates of the crate, on a function f that is not zero on a translate
      the first pass is complete: true
      a complete pass: (points outside S, joint types, joint types where f is not zero) = [(0, 4, 2), (1, 120, 20), (2, 3840, 0), (3, 71680, 0)]; total number of failures: 22
      vanishes_on_all_translates reports that f is zero on all translates: true
      the function of the crate is correct on this input: false

Here S has 4 points and no element of R, the generator is bd of a triple
outside R over F_2, and f is 1 at the pair {0, 1} of S and 0 elsewhere. The
function f is not zero on 22 translates, and the crate reports no failure.

This defect has no effect on the mathematics, and no effect on the status
"Counterexample": this status comes from the first pass. It weakens the
words "found and checked" in the output of the program, in Sections 9.2 to
9.5 of the report, and in `README.md`. A repair: return false as soon as one
search stops. I did not edit `src/evans.rs`, since the task does not allow
it.

**A complete second pass for counterexample 3.** The part `separation` of
the new program repeats the computation over F_2 with the public functions
`Omega::row`, `Quotient::insert` and `Quotient::separating_function`. Its
second pass visits all joint types and counts every failure. It also tests
the function of Lemma 6.7 directly on every joint type: Phi_p of the
translate is [R(support of g)], and Phi_p of u is the other value, for
every point p of the joint structure.

    timeout 300 ./target/release/examples/check_twograph_bruteforce separation

    [R(g)] = 0; S with R-values [1]; t = [0, 1, 2]: joint types 5624, rank 352, separating function found: true, its value at u is 1: true, second pass: 5624 joint types, 0 failures; direct test with phi: 0 failures
    [R(g)] = 0; S with R-values [1, 1, 0, 0]; t = [0, 1, 2]: joint types 75642, rank 2042, separating function found: true, its value at u is 1: true, second pass: 75642 joint types, 0 failures; direct test with phi: 0 failures
    [R(g)] = 1; S with R-values [0]; t = [0, 1, 2]: joint types 5624, rank 352, separating function found: true, its value at u is 1: true, second pass: 5624 joint types, 0 failures; direct test with phi: 0 failures
    every vector u is separated, and every test passes: true

The output has 16 lines of this form: the two generators bd of a structure
with three points, and every structure S with 3 or 4 points that has a
triple t with the other value of T; u = bd(t). The lines for S with 4 points
have 75640 or 75642 joint types and the rank 2042. Every line has 0 failures
in the second pass and 0 failures in the direct test. The first line is the
instance of the report (5624 joint types). The run takes 69 seconds.

## 12. What I did not check

- Hodges, Model Theory, Theorem 7.1.2 (cited in the report). I had no copy.
  Theorem 3.6 rests on KPT05 and Cam13, whose statements I read.
- Whether A_3 is a Ramsey structure. No argument and no computation in this
  document uses the Ramsey property.
- Whether (A; R) is isomorphic to the two-graph of the random graph. The
  proofs use only the class K_3.
- The brute-force lists have at most 6 points (7 points for the number of
  structures). The proofs do not depend on them. The search of the report
  with 2366900 joint types uses structures with up to 8 points; for these,
  the correctness of the theory rests on the argument in Section 11.2.
- The code of the crate for the search over joint types. I read
  `src/theory.rs`, `src/evans.rs`, `src/instance.rs`, `src/local.rs`,
  `src/linalg.rs`, `src/primitive.rs` and `src/structure.rs`. I found the
  defect of Section 11.4 and no other error. The unit tests of the crate
  pass. I did not write an independent version of the search over joint
  types. The proof of Theorem 8.2 does not depend on it.
- The search of the report with 2366900 joint types (the squares) has no
  separating function and no second pass. Proposition 10.1 proves its result.
- OPEN: the claim of the conjecture for A_3, d = 2, and fields of
  characteristic different from 2. The computations over F_3 cover single
  generators with 3 points, the 8 squares, and sets S with 4 points only.
- I did not check counterexamples 1 and 2, except for the parts of Sections
  2 and 3 of the report that counterexample 3 uses.
