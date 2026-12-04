# 11c. Imaginary local coefficients: the reconstruction step (Task G2)

This report belongs to the work on `experiment.tex` ("the note"). It continues
`proof/11a-imaginaries-d1.md` ([11a]) and uses its definitions (Section 1 of
[11a]): imaginary orbits, G-maps, the sets J_d(I), the imaginary local
coefficients v|^eq_I, the spaces E^eq_I and the imaginary local closure W^eq.
Labels such as `prop:reconstruction` are labels of the note. [KPT], [Ev] and
[BPT] are as in [11a].

**Status marks.** PROVED: this report gives a complete proof, or the proof is
in [11a] (marked "[11a]"; nobody has checked [11a]). CITED: the statement is
at the place given. COMPUTED: a program checked it (exactly, or on finitely
many instances, as stated). OPEN: not known to me.

**Status of this file.** Finished (first version, written in one session).
Nobody has checked it. The program is
`experiments/local-coefficients/examples/imaginaries_reconstruction.rs`.

---

## 0. Result

**Short answer.** The reconstruction step of `prop:reconstruction` carries
over to imaginary local coefficients, with three changes.

1. The induction runs over the *types* (isomorphism classes) of the relevant
   imaginary orbits, in a linear order in which every proper quotient comes
   after the orbit (Lemma 1.3).
2. When all coefficients at later types vanish, the coefficient at the next
   type is *balanced for every proper quotient* (Lemma 2.1).
3. A *cog* of an imaginary orbit is an *extractable vector*: some element P
   of the group algebra F[G] maps one imaginary e to the vector and kills all
   imaginaries of later types (Definition 3.1). The members of a class define
   the class (O6), so P must move them together with the class; the right
   condition is "P kills every imaginary that does not define e".

With these definitions the reconstruction theorem holds (Theorem 3.4, and
Corollary 3.6 in intrinsic form; PROVED). For real orbits, the cogs of the
note are extractable as soon as every point that is algebraic over a relevant
imaginary is definable over it (Proposition 4.1). Together:

> **Theorem B (Theorem 4.4).** Suppose that the age of A is a Ramsey class,
> or more generally that acl^eq = dcl^eq (condition (AD) of [11a]). Let
> d ≥ 0. Suppose that BLin^eq_F(Q) = Cog_F(Q) for every orbit Q of a tuple
> in binom(A, m) with 1 ≤ m ≤ d, and that BLin^eq_F(I) = Cog^ex_F(I) for
> every relevant imaginary orbit I with at least two elements that is not
> isomorphic to such an orbit Q. Then W = W^eq for every equivariant subspace
> W ⊆ Lin_F binom(A, d).
>
> The hypothesis "no algebraicity" is not needed for this implication. It is
> needed for the converse on real orbits (Proposition 4.3) and to make the
> cogs non-zero.

The main step cannot be restricted to real orbits (Proposition 6.1). For
(Q, E, <) with n = ω the conclusion W = W^eq holds for d = 1, holds for d = 2
if the characteristic of F is not 2, and **fails for d = 2 over every field of
characteristic 2** (Section 8). For the Ramsey structure (Q^2, E, <_lex), all
hypotheses of Theorem B hold for d = 2, so W = W^eq for every W at level 2
(Section 7).

| | statement | status | where |
|---|---|---|---|
| 1 | Types of relevant imaginary orbits form a finite strictly partially ordered set; a proper quotient comes later in every linear extension | PROVED (as [11a], Lemma 3.4) | Lemma 1.3 |
| 2 | If all coefficients at later types vanish, every component of the coefficient at I_k is balanced for every proper quotient of I_k | PROVED | Lemma 2.1 |
| 3 | Lifting: an extractable vector, times any λ ∈ E_k, is the coefficient at I_k of a vector of W whose later coefficients vanish | PROVED | Lemma 3.3 |
| 4 | Reconstruction relative to a list: if the components of the coefficients of vectors with vanishing later coefficients lie in the span of the extractable vectors, and each \|Aut_G(I_k)\| is invertible in F, then W = W^eq | PROVED | Theorem 3.4 |
| 5 | Intrinsic form: under (D1), BLin^eq_F(I) = Cog^ex_F(I) for all relevant I implies W = W^eq | PROVED | Corollary 3.6 |
| 6 | Real orbits: under (ADpt), Cog_F(Q) ⊆ Cog^ex_F(Q) ⊆ BLin^eq_F(Q) | PROVED | Proposition 4.1 |
| 7 | Converse on real orbits: under no algebraicity, W = W^eq for all W at level m implies BLin^eq_F(Q) = Cog_F(Q) for every real orbit Q of length m | PROVED | Proposition 4.3 |
| 8 | Theorem B (under acl^eq = dcl^eq, for instance Ramsey) | PROVED | Theorem 4.4 |
| 9 | Coordinate cogs: under a coordinate hypothesis (C1)–(C3), products of moves of the free coordinates of e give a non-zero extractable vector | PROVED | Proposition 5.3 |
| 10 | Real orbits are not enough: three facts | PROVED | Proposition 6.1 |
| 11 | (Q^2, E, <_lex), d = 2: hypotheses of Theorem B hold; W = W^eq for all W; W ≠ Ŵ for some W | PROVED (Ramsey CITED; list of quotients COMPUTED exactly) | Proposition 7.1 |
| 12 | (Q, E, <), n = ω, d = 1: hypotheses of Corollary 3.6 hold; W = W^eq | PROVED | Section 8.1 |
| 13 | (Q, E, <), n = ω, d = 2: eight types; (D1) fails at the ordered pairs of classes; acl^eq ≠ dcl^eq at the unordered pairs of classes; the intrinsic cogs of the sort of classes are 0 if char F ≠ 2 | PROVED (list of quotients COMPUTED exactly) | Lemma 8.1, Remark 8.4 |
| 14 | (Q, E, <), n = ω, d = 2, char F = 2: explicit equivariant W with W ≠ W^eq, among them a cyclic one generated by a vector on three points (a hidden invariant: the number of edges between classes, modulo 2) | PROVED, also COMPUTED | Proposition 8.6 |
| 15 | (Q, E, <), n = ω, d = 2, char F ≠ 2: W = W^eq for all W | PROVED (with item 13) | Proposition 8.7 |
| 16 | Finite instances for (Q, E, <) and (Q^2, E, <_lex), d = 2 | COMPUTED | Section 9 |

**Answers to the four questions of the task.**

1. *Order.* The types of relevant imaginary orbits, ordered by "is a proper
   quotient of" (Lemma 1.3). Any linear extension works for Theorem 3.4; the
   choice matters for the list-relative hypothesis (Remark 8.8).
2. *Balanced.* If the coefficients at all later types vanish, then each
   component of the coefficient at I_k has zero class sums for every
   invariant equivalence relation on I_k other than equality, because the
   class sums are components of the coefficient at a later type (Lemma 2.1).
   The actual set of such coefficients can be smaller (Remark 2.2).
3. *Cogs.* Extractable vectors (Definition 3.1). Extraction and lifting
   become a definition and a three-line lemma (Lemma 3.3). Under a coordinate
   hypothesis, the extractable vectors include products of moves of the free
   coordinates of e (Proposition 5.3); a move of a class moves the members of
   the class with it, which answers (O6).
4. *Reduction to real orbits.* Not possible in general (Proposition 6.1):
   for d = 1 and no algebraicity the main step on real orbits always holds,
   but W = W^eq can fail; for Ramsey structures a reduction for d = 1 would
   answer the open question of [11a], Corollary 5.3. What survives: for real
   orbits the imaginary main step *is* (MS^eq) (Proposition 4.1), and under a
   coordinate hypothesis the main step on an imaginary orbit is a main step
   for orbits of "tuples of coordinates" (Remark 5.5). The iterated-quotient
   argument of d = 1 is the special case in which every relevant imaginary is
   a coordinate (Remark 3.7). A tuple of real points together with its
   equivariant images has an orbit that is isomorphic to the orbit of the
   tuple, so this alone gives no new data; what matters is which imaginaries
   are coordinates.

**Refinements of the working definitions and observations.**

- The working definitions are adopted, as made precise in [11a], Section 1.
  "Relevant" imaginaries (Definition 1.2) are those that are images of
  d-tuples; only they enter W^eq.
- (O3) is used in the form (AD) of [11a] (Lemma 2.3 there), through its
  consequences (D1) and (ADpt) (Section 4).
- (O4) is refined: for n = ω and d = 1 all W satisfy W = W^eq ([11a]), but
  for d = 2 the conclusion fails in characteristic 2 (Proposition 8.6). The
  structure fails acl^eq = dcl^eq at the unordered pairs of classes, and the
  failure is exactly where the counterexample lives.
- (O6) is handled by Definition 3.1 (2) and Proposition 5.3.

---

## 1. Setting and the order on types

**Setting 1.1.** A is a countable homogeneous relational structure with
finitely many relations, one of them a linear order <. G = Aut(A) is
oligomorphic. F is a field and d ≥ 0. For an element y of a set on which G
acts, G_y is its stabiliser. For a finite set Y of such elements, G_(Y) is its
pointwise stabiliser. We say that y *defines* x if G_y ⊆ G_x, and that Y
defines x if G_(Y) ⊆ G_x.

**Definition 1.2.** Let 𝔖_d be the union of all sets O/~, where O is the
orbit of a tuple in binom(A, d) and ~ is a G-invariant equivalence relation on
O. Its elements are the *relevant imaginaries*. An imaginary orbit is
*relevant* if it is isomorphic (by a bijective G-map) to a G-orbit in 𝔖_d.

**Remark 1.2'.**
(a) 𝔖_d is the union of finitely many G-orbits ([11a], Lemma 1.7 (2)).
(b) An imaginary orbit I is relevant if and only if J_d(I) ≠ ∅ ([11a],
    Remark 1.3 (a)).
(c) Every orbit Q of a tuple in binom(A, m) with m ≤ d is relevant, and so are
    its quotients. Indeed, since A is infinite, a tuple b ∈ Q extends by d − m
    new points to a tuple of binom(A, d); if O is its orbit and ι ∈ Inj(m, d)
    gives the positions of the entries of b, then a ↦ a ∘ ι is a G-map from O
    onto Q.
(d) Every relevant imaginary e is the class of a tuple c. So
    G_(T) ⊆ G_e for the finite set T of the entries of c. We call such a set
    T a *support* of e.

**Lemma 1.3 (the order on types).** Two relevant imaginary orbits have the
same *type* if they are isomorphic. For types τ ≠ τ', write τ ≻ τ' if there
is a G-map from an orbit of type τ to an orbit of type τ'.
1. There are finitely many types, and ≻ is a strict partial order.
2. If p : I → I' is a G-map between relevant imaginary orbits and p is not
   injective, then the type of I is ≻ the type of I'.
3. There is a list I_1, …, I_N of relevant imaginary orbits, one of each type
   and each a G-orbit in 𝔖_d, such that type(I_k) ≻ type(I_l) implies
   k < l, and I_N has one element.

*Proof.* This is the proof of [11a], Lemma 3.4, with "sort" replaced by
"relevant imaginary orbit". It uses [11a], Lemma 2.6 (a G-map from an
imaginary orbit to itself is bijective; G-maps in both directions are
bijective), which holds for every oligomorphic G, and Remark 1.2' (a). For (3):
every orbit maps onto the orbit with one element, so this type is the least
one, and it can be put last. ∎

**Convention 1.4.** Fix a list as in Lemma 1.3 (3). Let W ⊆ Lin_F binom(A, d)
be an equivariant subspace. Write J_k = J_d(I_k),
c_k(v) = v|^eq_{I_k} ∈ F^{J_k} ⊗ Lin_F I_k and E_k = E^eq_{I_k}. For
k ≤ N + 1, let N_k be the set of all v with c_l(v) = 0 for every l ≥ k. By
[11a], Lemma 1.7 (3), W^eq is the set of all v with c_k(v)(e) ∈ E_k for every
k and every e ∈ I_k. As in [11a], Convention 3.5, N_{N+1} is the whole space
and N_1 = {0}.

Let H_k be the group of bijective G-maps from I_k to I_k. It is finite: an
element h is determined by h(e) for one e ∈ I_k, and h(e) is a fixed point of
G_e, of which there are finitely many ([11a], proof of Lemma 1.7 (1)). The
group H_k acts on J_k by p ↦ h ∘ p, and on F^{J_k} by
(ρ(h)λ)_p = λ_{h^(-1) ∘ p}. It acts on F^{J_k} ⊗ Lin_F I_k by
h·(λ ⊗ e) = ρ(h)λ ⊗ h(e). Let S_k(x) = Σ_{h ∈ H_k} h·x.

(D1) is the condition of [11a], Section 3.1, for all relevant imaginary
orbits: if y, x lie in one G-orbit of 𝔖_d and y defines x, then y = x. Under
(D1) every H_k is trivial.

**Lemma 1.5.** For every v, every h ∈ H_k and every e ∈ I_k,
c_k(v)(h(e)) = ρ(h)(c_k(v)(e)). So h·c_k(v) = c_k(v) and
S_k(c_k(v)) = |H_k| c_k(v).

*Proof.* For p ∈ J_k, the p-component of c_k(v)(h(e)) is the sum of v(a) over
the a with p(a) = h(e), that is, with (h^(-1) ∘ p)(a) = e. This is the
(h^(-1) ∘ p)-component of c_k(v)(e). ∎

---

## 2. Balanced coefficients

For a relevant imaginary orbit I and a subspace E ⊆ F^J, BLin^eq_E(I) is the
set of all u ∈ Lin_E I whose class sums vanish for every G-invariant
equivalence relation on I other than equality ([11a], Definition 1.9). If I
has at least two elements, the full relation is one of them, so the
coefficients of u sum to 0. Class sums are taken componentwise, so
BLin^eq_{F^J}(I) = F^J ⊗ BLin^eq_F(I).

**Lemma 2.1 (balance).** Let k ≤ N and v ∈ N_{k+1}. Then every component
p_*(v|_O), (O, p) ∈ J_k, of c_k(v) lies in BLin^eq_F(I_k).

*Proof. A class sum of a component along a proper quotient is a component of a
later coefficient.* This is the proof of [11a], Lemma 3.9. Let ≈ be a
G-invariant equivalence relation on I_k other than equality, and let
s : I_k → I_k/≈ be the quotient map. The set I_k/≈ is a relevant imaginary
orbit: if I_k = O'/~, then I_k/≈ is isomorphic to O'/~'' for the preimage
~'' of ≈. So there is a bijective G-map ψ from I_k/≈ to some I_l. The map ψ ∘ s is not injective, so
type(I_k) ≻ type(I_l) by Lemma 1.3 (2), and l > k. The class sums of
p_*(v|_O) are (s ∘ p)_*(v|_O), and ψ_* maps them to the (O, ψ ∘ s ∘ p)-component
of c_l(v), which is 0. Since ψ_* is injective, the class sums vanish. ∎

**Remark 2.2 (the actual balanced coefficients).** The components of the
coefficients c_k(v), v ∈ N_{k+1}, can span a proper subspace of
BLin^eq_F(I_k). For (Q, E, <) with n = ω and d = 2 they lie in ker ∂ for the
sort Z of unordered pairs of classes, while BLin^eq_F(Z) is the larger space of
all vectors with sum 0 (Section 8.4, the step Z). Theorem 3.4 uses the actual components;
Corollary 3.6 uses BLin^eq.

---

## 3. Extraction, lifting and reconstruction

The group algebra F[G] acts on Lin_F 𝔖_d and on every Lin_F I by linear
extension of the action of G, and it commutes with every G-map.

**Definition 3.1 (extractable vectors).** Let I be a relevant imaginary orbit
contained in 𝔖_d, let e ∈ I and let u ∈ Lin_F I.
1. (Relative to the list.) Let I = I_k. The vector u is *L-extractable at e*
   if for every finite set Y ⊆ I_k ∪ I_{k+1} ∪ … ∪ I_N there are P ∈ F[G] and
   g ∈ G with g(P(e)) = u and P(y) = 0 for every y ∈ Y outside H_k e.
2. (Intrinsic.) The vector u is *intrinsically extractable at e* if for every
   finite set Y ⊆ 𝔖_d there are P ∈ F[G] and g ∈ G with g(P(e)) = u and
   P(y) = 0 for every y ∈ Y that does not define e.
3. Cog^L_F(I_k) is the span of all vectors that are L-extractable at some
   element of I_k. Cog^ex_F(I) is the span of all vectors that are
   intrinsically extractable at some element of I. For E ⊆ F^J, Cog^ex_E(I)
   is the span of all λ ⊗ u with λ ∈ E and u ∈ Cog^ex_F(I); similarly for
   Cog^L_E.

The sets of extractable vectors are G-invariant (replace g by hg), so both
spans are G-invariant subspaces.

**Lemma 3.2.**
1. If H_k is trivial (for instance under (D1)), then every intrinsically
   extractable vector of I_k is L-extractable, for every list L.
2. Every intrinsically extractable vector of I lies in BLin^eq_F(I). So
   Cog^ex_F(I) ⊆ BLin^eq_F(I).

*Proof. Both parts use that a proper quotient of e does not define e.*
(1) Let y ∈ I_l with l ≥ k and y ≠ e, and suppose that y defines e. Then
g(y) ↦ g(e) is a well-defined G-map from I_l onto I_k. If the types differ,
type(I_l) ≻ type(I_k), so l < k, which is false. So I_l = I_k, and then
G_y ⊆ G_e implies G_y = G_e ([11a], Lemma 2.4, since y and e are conjugate),
so y = h(e) for the bijective G-map h(g(e)) = g(y) of I_k. Since H_k is
trivial, y = e, which is false. So every y ∈ Y other than e does not define e.
(2) Let ≈ be a G-invariant equivalence relation on I other than equality,
s : I → I/≈ the quotient map, and ψ : I/≈ → I' ⊆ 𝔖_d a bijective G-map.
Let y = ψ(s(e)). If y defined e, then G_{s(e)} = G_e, and s would be
injective, so ≈ would be equality. So y does not define e. Take Y = {y}:
there are P and g with g(P(e)) = u and P(y) = 0. Then
ψ_*(s_*(u)) = g(P(ψ(s(e)))) = g(P(y)) = 0, so the class sums s_*(u) vanish. ∎

**Lemma 3.3 (lifting).** Let k ≤ N, let λ ∈ E_k, and let u be L-extractable at
e ∈ I_k. Then there is w' ∈ W ∩ N_{k+1} with c_k(w') = S_k(λ ⊗ u).

*Proof. We apply P to a vector of W whose coefficient at e is λ.* By [11a],
Lemma 1.6 (2), there is w ∈ W with c_k(w)(e) = λ. Let Y be the union of the
supports of the coefficients c_l(w) with l ≥ k. It is finite. Choose P and g
as in Definition 3.1 (1), and let w' = g(P(w)). Then w' ∈ W. By [11a],
Lemma 1.6 (1), c_l(w') = g(P(c_l(w))), where F[G] acts on the second factor
of F^{J_l} ⊗ Lin_F I_l. Let l > k. Every y in the support of c_l(w) lies in
Y and outside I_k, so P(y) = 0, and c_l(w') = 0. Let l = k. Write
c_k(w) = Σ_y c_k(w)(y) ⊗ y. Then P(y) = 0 unless y ∈ H_k e. By Lemma 1.5,
c_k(w)(h(e)) = ρ(h)λ, and P(h(e)) = h(P(e)) since P commutes with h. So
P(c_k(w)) = S_k(λ ⊗ P(e)). The map S_k commutes with g. So
c_k(w') = S_k(λ ⊗ g(P(e))) = S_k(λ ⊗ u). ∎

**Theorem 3.4 (reconstruction).** Let W ⊆ Lin_F binom(A, d) be an equivariant
subspace, and fix a list L as in Lemma 1.3 (3). Suppose that for every k < N:
- (i) the characteristic of F does not divide |H_k|;
- (ii) for every v ∈ N_{k+1}, every component of c_k(v) lies in
  Cog^L_F(I_k).

Then W = W^eq.

*Proof. As in `prop:reconstruction`, we remove the coefficients of a vector of
W^eq one type at a time, from I_N to I_1.* We show W^eq ∩ N_k ⊆ W by induction
on k ∈ {1, …, N + 1}. For k = 1 this holds since N_1 = {0}. Let k ≤ N, suppose
W^eq ∩ N_k ⊆ W, and let v ∈ W^eq ∩ N_{k+1}. We find w ∈ W ∩ N_{k+1} with
c_k(w) = c_k(v). Then v − w ∈ W^eq ∩ N_k ([11a], Lemma 1.6 (3)), so
v − w ∈ W, and v ∈ W.

*Case k = N.* The orbit I_N has one element ⋆, and c_N(v)(⋆) ∈ E_N. By the
definition of E_N there is w ∈ W with c_N(w)(⋆) = c_N(v)(⋆), and
w ∈ N_{N+1}.

*Case k < N.* Let e_1, …, e_n be a basis of E_k. Since v ∈ W^eq, there are
unique u_i ∈ Lin_F I_k with c_k(v) = Σ_i e_i ⊗ u_i. For j ∈ J_k, the
j-component of c_k(v) is Σ_i e_i(j) u_i. The vectors e_i are linearly
independent, so every u_i is a linear combination of components of c_k(v). By
(ii), u_i ∈ Cog^L_F(I_k). Write u_i = Σ_r μ_{ir} u_{ir} with μ_{ir} ∈ F and
L-extractable vectors u_{ir}. By Lemma 3.3 there are w_{ir} ∈ W ∩ N_{k+1}
with c_k(w_{ir}) = S_k(e_i ⊗ u_{ir}). By Lemma 1.5 and (i),
c_k(v) = |H_k|^(-1) S_k(c_k(v)) = |H_k|^(-1) Σ_{i,r} μ_{ir} S_k(e_i ⊗ u_{ir}).
So w = |H_k|^(-1) Σ_{i,r} μ_{ir} w_{ir} has the required properties. ∎

**Corollary 3.6 (intrinsic form).** Suppose that (D1) holds, and that
BLin^eq_F(I) = Cog^ex_F(I) for every relevant imaginary orbit I ⊆ 𝔖_d with at
least two elements. Then W = W^eq for every equivariant subspace
W ⊆ Lin_F binom(A, d).

*Proof.* By (D1), every H_k is trivial, so (i) holds. Let k < N. Then I_k has
at least two elements, since the orbits with one element form one type. By
Lemma 2.1, the components of c_k(v), v ∈ N_{k+1}, lie in
BLin^eq_F(I_k) = Cog^ex_F(I_k), and Cog^ex_F(I_k) ⊆ Cog^L_F(I_k) by
Lemma 3.2 (1). So (ii) holds, and Theorem 3.4 applies. ∎

**Remark 3.7 (d = 1).** [11a], Theorem 3.3, is a special case of
Corollary 3.6. Let X be a sort and (x, x') a twin pair in the sense of [11a],
Definition 3.6. For a finite Y ⊆ 𝔖_1, the elements of Y that do not define x
form a finite subset of P_x, so there is π ∈ G with P = 1 − π killing them,
π(x) ≠ x and (x, π(x)) ∈ G·(x, x'). Then g(P(x)) = x − x' for some g. So
x − x' is intrinsically extractable, and [11a], Lemma 3.8 (3), gives the
hypothesis of Corollary 3.6. This is the "iterated-quotient argument" of
d = 1. In the language of Section 5, every relevant imaginary is then its own
coordinate (Example 5.2 (b)).

**Remark 3.8.** Lemma 3.3 is the analogue of `lem:lifting`, and the
definition of an extractable vector replaces `lem:extraction`. Nothing in
Section 3 uses no algebraicity, the Ramsey property or a linear order. The
content of the method lies in finding extractable vectors (Sections 4 and 5)
and in the main step (BLin^eq = Cog^ex).

---

## 4. Real orbits and the Ramsey form

**Condition (ADpt).** For every relevant imaginary y and every point b ∈ A:
if the orbit of b under G_y is finite, then G_y ⊆ G_b. This is a special case
of condition (AD) of [11a], Section 2.3.

**Lemma 4.2 (supports that miss an entry).** Assume (ADpt). Let
a ∈ binom(A, m), and let y be a relevant imaginary that does not define a.
Then there are j ∈ {1, …, m} and a finite set T ⊆ A with a_j ∉ T and
G_(T) ⊆ G_y.

*Proof. Some entry of a has an infinite orbit under G_y, and we move a support
of y off this entry.* Let y be the class of a tuple c, so G_c ⊆ G_y. Since G_y
does not fix a, it does not fix some entry a_j. By (ADpt), the orbit of a_j
under G_y is infinite. This orbit is {h^(-1)(a_j) : h ∈ G_y}. Choose h ∈ G_y
such that h^(-1)(a_j) is not an entry of c, and let T be the set of entries
of h(c). Then a_j ∉ T, and G_(T) = h G_c h^(-1) ⊆ h G_y h^(-1) = G_y. ∎

**Proposition 4.1 (real cogs are extractable).** Assume (ADpt). Let Q be the
orbit of a tuple in binom(A, m) with 1 ≤ m ≤ d, and let (a, b) lie in a duo
orbit Δ of Q (`defn:duo-orbit`, S = ∅). Then cog(a, b) is intrinsically
extractable at a. Hence Cog_F(Q) ⊆ Cog^ex_F(Q) ⊆ BLin^eq_F(Q).

*Proof. We take a switch over a set that contains, for each imaginary that
does not define a, a support that misses an entry of a.* Let Y ⊆ 𝔖_d be
finite. For each y ∈ Y that does not define a, choose j_y and T_y as in
Lemma 4.2. Let D be the union of the set of entries of a and all sets T_y.
Since Δ is a duo orbit, there is a switch b'' with π_1, …, π_m of a over D
such that (a, b'') ∈ Δ. Let P = (1 − π_m) ∘ … ∘ (1 − π_1). For K ⊆ {1, …, m},
let π_(K) be the composition of the π_k with k ∈ K, in the order of P.

(a) By `lem:switch` (3), π_(K)(a) = (a|b'')_K. So P(a) = cog(a, b'').

(b) Let y ∈ Y not define a, let j = j_y and let t be a tuple whose entries are
the elements of T_y. The map f(g(t)) = g(y) is a well-defined G-map, since
G_t ⊆ G_y. The entries of t lie in D. As in the proof of `lem:extraction`,
(sw1), (sw2) and (sw3) give π_(K)(t) = t^K, the tuple obtained from t by
replacing a_k by b''_k for every k ∈ K. Since a_j is not an entry of t,
t^{K ∪ {j}} = t^K for every K ∌ j. So π_(K ∪ {j})(y) = f(t^{K ∪ {j}}) =
f(t^K) = π_(K)(y), and the terms of P(y) = Σ_K (−1)^{|K|} π_(K)(y) cancel in
pairs. So P(y) = 0.

(c) Some g ∈ G maps (a, b'') to (a, b), since both pairs lie in the orbit Δ.
By `lem:cogs` (3), g(P(a)) = cog(a, b). So cog(a, b) is intrinsically
extractable at a. The last inclusion is Lemma 3.2 (2). ∎

The proof replaces the argument "every atom lies in D" of `lem:extraction` (2)
by Lemma 4.2. It does not use least supports.

**Proposition 4.3 (the converse on real orbits).** Suppose that A has no
algebraicity. Let m ≥ 1, and suppose that W = W^eq for every equivariant
subspace W ⊆ Lin_F binom(A, m). Then BLin^eq_F(Q) = Cog_F(Q) for every orbit Q
of a tuple in binom(A, m).

*Proof. We apply the hypothesis to W = Cog_F(Q), as in `thm:criterion`.* By
`lem:cogs`, W is an equivariant subspace of Lin_F binom(A, m) (vectors that
vanish outside Q). By (O1) ([11a], Lemma 2.1), W ⊆ BLin^eq_F(Q). We show
BLin^eq_F(Q) ⊆ W^eq. Let v ∈ BLin^eq_F(Q), let I be a relevant imaginary orbit
(for d = m) and e ∈ I. Consider a component (O, p) of the coefficient at e.
If O ≠ Q, the component vanishes for v and for every vector of W. If O = Q
and p is not injective, it vanishes for v, since v ∈ BLin^eq_F(Q), and for
every w ∈ W by (O1). If O = Q and p is injective, then p is a bijective G-map
from Q onto I. Under no algebraicity, there is at most one such map: two of
them differ by a bijective G-map of Q, which fixes every tuple, since a tuple
of Q that defines a tuple of Q has the same entries ([11a], Proposition 1.8
(2)). So the coefficient of v at e is v(p^(-1)(e)) in the component (Q, p) and
0 elsewhere. By `lem:switches-exist` and `lem:cogs` (1), some cog has
coefficient 1 at some tuple; by translation, there is w ∈ W with
w(p^(-1)(e)) = v(p^(-1)(e)), and the other components of its coefficient at e
vanish as shown. So v ∈ W^eq. By the hypothesis W^eq = W, so
BLin^eq_F(Q) ⊆ Cog_F(Q). The converse inclusion is (O1). ∎

**Theorem 4.4 (Theorem B).** Suppose that A satisfies (AD) of [11a] (for
instance, that the age of A is a Ramsey class). Let d ≥ 0. Suppose that
(a) BLin^eq_F(Q) = Cog_F(Q) for every orbit Q of a tuple in binom(A, m) with
    1 ≤ m ≤ d, and
(b) BLin^eq_F(I) = Cog^ex_F(I) for every G-orbit I ⊆ 𝔖_d with at least two
    elements that is not isomorphic to such an orbit Q.

Then W = W^eq for every equivariant subspace W ⊆ Lin_F binom(A, d).

*Proof.* If the age of A is a Ramsey class, A satisfies (AD) by [11a],
Lemma 2.3. Condition (AD) gives (ADpt), and (D1) by [11a], Lemma 2.5. Let
I ⊆ 𝔖_d be a G-orbit with at least two elements. If I is isomorphic to an
orbit Q of a tuple in binom(A, m) with 1 ≤ m ≤ d, then, by Proposition 4.1
and (a),
BLin^eq_F(Q) = Cog_F(Q) ⊆ Cog^ex_F(Q) ⊆ BLin^eq_F(Q). Both BLin^eq and
Cog^ex are defined from the action of G and the relation "defines", so a
bijective G-map carries them from Q to I. Otherwise (b) applies. So
Corollary 3.6 applies. ∎

**Remark 4.4'.** Under no algebraicity, every relevant imaginary orbit that is
isomorphic to an orbit of m-tuples has m ≤ d: the entries of a tuple that is
defined by a d-tuple are entries of the d-tuple. So in this case (b) concerns
exactly the relevant orbits that are not isomorphic to real orbits.

**Remark 4.5.** If A has no algebraicity, hypothesis (a) is necessary, by
Proposition 4.3. Whether (b) is necessary is OPEN for Ramsey structures. Without the Ramsey property it is
not necessary: for (Q, E, <) with n = ω, d = 2 and char F ≠ 2, W = W^eq for all
W (Proposition 8.7), but Cog^ex_F(X) = {0} for the sort X of classes
(Remark 8.4).

---

## 5. Cogs of imaginary orbits: coordinates

This section describes extractable vectors concretely, under a hypothesis that
replaces "points" by "coordinates".

**Definition 5.1 (coordinates).** A *coordinate set* (for d) is a G-invariant
set 𝒞 of elements of relevant imaginary orbits (for example points, or
classes) with the following properties.
- (C1) Every y ∈ 𝔖_d is defined by the set co(y) of all x ∈ 𝒞 that y defines.
  (The set co(y) is finite: its elements are fixed points of G_y in finitely
  many orbits.)
- (C2) Let x ∈ 𝒞 not be fixed by G, and let Z ⊆ 𝒞 be a finite set none of
  whose elements defines x. Then the orbit of x under G_(Z) is infinite.
- (C3) Two elements of 𝒞 that define each other are equal.

For e ∈ 𝔖_d, the set co(e) is preordered by "x' defines x". Its maximal
elements are the *free coordinates* of e; let M(e) be their set. Every element
of co(e) is defined by some free coordinate, so M(e) defines e by (C1). By
(C3), no free coordinate defines another one.

**Example 5.2.**
(a) If A has no algebraicity and least supports up to length d, then A (the
    points) is a coordinate set. For (C1): a relevant imaginary y is the class
    of a tuple; its least support S is fixed pointwise by G_y (as in the proof
    of `lem:least-supports-coordinates` (1)), so S ⊆ co(y), and S defines y.
    (C2) is no algebraicity, and (C3) is clear. The free coordinates of a
    tuple are its entries.
(b) For d = 1, if A satisfies (AD) and (D2) of [11a], the union 𝒞 of one sort
    of each type is a coordinate set: (C1) holds since every point-imaginary
    is interdefinable with an element of 𝒞, (C2) is (D2) together with (AD),
    and (C3) is (D1) inside one sort; elements of sorts of different types
    cannot define each other.
(c) For (Q^2, E, <_lex) and d ≤ 2, the points together with the classes form
    a coordinate set (Section 7).
(d) For (Q, E, <) with n = ω, the points together with the classes form a
    coordinate set for d = 1, but there is none for d = 2 that contains them:
    an unordered pair {C, D} of classes defines no class (Section 8).

**Proposition 5.3 (coordinate cogs).** Let 𝒞 be a coordinate set. Let
e ∈ 𝔖_d not be fixed by G, and let M(e) = {x_1, …, x_r}. Then
r ≥ 1, and there are pairwise distinct elements e_K (K ⊆ {1, …, r}) of the
orbit of e, with e_∅ = e, such that

u = Σ_K (−1)^{|K|} e_K

is intrinsically extractable at e. The free coordinates of e_K are the x_i with
i ∉ K and elements x'_i ≠ x_i of the orbits of the x_i with i ∈ K.

*Proof. We move the free coordinates one at a time; each move fixes every
coordinate that does not define the coordinate that it moves.* By (C1),
co(e) is not empty, since e is not fixed by G; so r ≥ 1. No free coordinate x
is fixed by G. Otherwise every element of co(e) defines x; an element of co(e)
that is not fixed by G would then lie strictly above x, so all elements of
co(e) would be fixed by G, and e would be fixed by (C1).

*Step 1: the moves.* Let Y ⊆ 𝔖_d be finite, and let Z_0 be the union of
co(e) and all co(y), y ∈ Y. We choose π_1, …, π_r ∈ G in turn. Let
Z'_{i−1} = ∪_{K ⊆ {1, …, i−1}} π_(K)(Z_0), where π_(K) is the composition of
the π_k, k ∈ K, in increasing order of k (applied first: the smallest k). Let
Z*_i be the set of the elements of Z'_{i−1} that do not define x_i. By (C2),
the orbit of x_i under G_(Z*_i) is infinite. Choose π_i ∈ G_(Z*_i) with
π_i(x_i) ∉ Z'_{i−1} ∪ M(e).

*Step 2: π_k fixes x_i for k ≠ i, and π_k fixes π_i(x_i) for k > i.* For
k ≠ i, x_i ∈ Z_0 ⊆ Z'_{k−1}, and x_i does not define x_k (no free coordinate
defines another). So x_i ∈ Z*_k, and π_k fixes x_i. For k > i,
π_i(x_i) ∈ Z'_{k−1}, and π_i(x_i) does not define x_k: otherwise x_i would
define π_i^(-1)(x_k) = x_k. So π_k fixes π_i(x_i).

*Step 3: P kills Y.* Let P = (1 − π_r) ∘ … ∘ (1 − π_1), and let y ∈ Y not
define e. Since M(e) defines e, some x_j is not defined by y, and then no
element of co(y) defines x_j. Expand P(y) = Σ_K (−1)^{|K|} π_(K)(y). Let
K ∌ j, and write K = K_< ∪ K_> with K_< ⊆ {1, …, j−1} and K_> ⊆
{j+1, …, r}. The coordinates of y' = π_(K_<)(y) are the elements of
π_(K_<)(co(y)) ⊆ Z'_{j−1}. Since π_(K_<) fixes x_j (Step 2), these elements do
not define x_j. So they lie in Z*_j, π_j fixes them, and π_j fixes y' by (C1).
Hence π_(K ∪ {j})(y) = π_(K_>)(π_j(y')) = π_(K_>)(y') = π_(K)(y), and the terms
of P(y) cancel in pairs. So P(y) = 0.

*Step 4: the terms of P(e) are distinct.* Let e_K = π_(K)(e). By Step 2,
π_(K) maps x_i to x_i for i ∉ K and to x'_i = π_i(x_i) for i ∈ K. Since π_(K)
is an automorphism, M(e_K) = π_(K)(M(e)) = {x_i : i ∉ K} ∪ {x'_i : i ∈ K}.
By the choice of π_i, the elements x'_i are pairwise distinct and not in M(e).
So the sets M(e_K) are pairwise distinct. If e_K = e_{K'}, then M(e_K) =
M(e_{K'}). So the e_K are pairwise distinct, and P(e) = Σ_K (−1)^{|K|} e_K is
not 0.

*Step 5: one vector for all Y.* The tuples (e_K)_K lie in the orbit of e, and
G has finitely many orbits on (Ge)^{2^r}. For a finite Y, let T(Y) be the set
of the orbits of G that contain a tuple (π_(K)(e))_K with pairwise distinct
entries, for some π_1, …, π_r ∈ G such that P = (1 − π_r) ∘ … ∘ (1 − π_1)
kills every y ∈ Y that does not define e. By Steps 1 to 4, T(Y) is not empty.
If Y ⊆ Y', then T(Y') ⊆ T(Y), since moves that work for Y' work for Y. So some orbit Ω lies
in every T(Y): otherwise the union of finitely many sets Y_Ω with Ω ∉ T(Y_Ω)
would have T = ∅. The ∅-entry of a tuple of Ω lies in the orbit of e, so some
tuple (e_K)_K of Ω has e_∅ = e. Fix it, and let u = Σ_K (−1)^{|K|} e_K. For every Y
there are moves with (π_(K)(e))_K ∈ Ω, so some g ∈ G maps (π_(K)(e))_K to
(e_K)_K, and g(P(e)) = u. So u is intrinsically extractable at e. ∎

**Remark 5.4 (O6).** In the note, `lem:extraction` kills every tuple that
misses an entry of a. For an imaginary e this would kill e itself as soon as
the switch fixes a member of e: a class is defined by each of its members. In
Proposition 5.3 a move of a free coordinate x fixes only the coordinates that
do not define x. The members of a class define the class, so they move with
it. The imaginaries that must be killed are exactly those that do not define
e. For a class C of (Q, E, <) the move is one automorphism that maps C (with
all its points in the support) to a new class, and the cog is C − C'.

**Remark 5.5 (what the imaginary main step says).** Under the hypotheses of
Proposition 5.3, BLin^eq_F(I) = Cog^ex_F(I) follows if BLin^eq_F(I) is spanned
by the G-translates of the coordinate cogs u. An element of I is a finite set
of coordinates, closed under definability, in which the free coordinates move
independently. So this is a main step for "orbits of tuples of coordinates".
If 𝒞 = A, it is the main step of the note on real orbits. In general, the
structure on 𝒞 has algebraicity (a point defines its class), and the method
of Chapter 4 of the note does not apply as it stands. In Sections 7 and 8 the
main step on each imaginary orbit is proved by hand, with Lemma 7.2.

**Remark 5.6 (limits).** Some relevant imaginaries are defined by two points
but by neither of them, and define no coordinate. An example: a class of an
invariant equivalence relation on pairs whose classes are spread out. Then no
coordinate set contains the points. Whether such imaginaries always have
non-zero extractable vectors (under the Ramsey property) is OPEN.

---

## 6. The main step on real orbits is not enough

**Proposition 6.1.**
1. ([11a], Remark 3.13.) For (Q, E, <) with n = 3 and d = 1: A has no
   algebraicity, BLin^eq_F(Q) = Cog_F(Q) for every real S-orbit Q of length 1
   and every finite S, but W_T ≠ W_T^eq for W_T = {all class sums are equal}.
2. For (Q, E, <) with n = ω, d = 2 and char F = 2: A has no algebraicity,
   BLin^eq_F(Q) = Cog_F(Q) for every orbit Q of a tuple in binom(A, m),
   m ≤ 2 (Lemma 8.3), W = W^eq for every W at level 1 (Section 8.1), but
   W ≠ W^eq for some W at level 2 (Proposition 8.6).
3. Suppose that the following holds for every structure A with Ramsey age and
   no algebraicity: "if BLin^eq_F(Q) = Cog_F(Q) for every real orbit of length
   1, then W = W^eq for every W ⊆ Lin_F binom(A, 1)". Then statement (a) of
   [11a], Corollary 5.3, holds; so W = W^eq at every level d for every
   structure with Ramsey age, with or without algebraicity, and the conclusion
   of `conj:ramsey` holds in full.

*Proof.* (1) is [11a], Remark 3.13. (2) is Lemma 8.3, Section 8.1 and
Proposition 8.6. (3) Under no algebraicity, BLin^eq_F(Q) = Cog_F(Q) for every
real S-orbit of length 1, by (O2) ([11a], Lemma 2.2). So the assumed
implication gives W = W^eq at level 1 for every structure with Ramsey age and
no algebraicity. This is (a) of [11a], Corollary 5.3, and (a) implies (b)
there. ∎

So a reconstruction theorem with the main step on real orbits only would be at
least as strong as the whole open question of [11a]. This is why Theorem B
puts the main step on the imaginary orbits too.

---

## 7. The convexly ordered equivalence relation for d = 2

Let A_c = (Q^2, E, <_lex) as in [11a], Setting 4.6. Its age is a Ramsey class
([KPT], Theorem 6.6 and Corollary 6.8; CITED, as in [11a]). Its automorphism
group is Aut(Q, <) ⋉ Aut(Q, <)^Q: π = (f, (g_r)_r) maps (r, s) to
(f(r), g_r(s)). A class I_r = {r} × Q is identified with r ∈ Q, and the
classes are ordered by r. Let O_N and O_E be the orbits of increasing pairs in
different classes and in one class. Let
Y_1 = {(b, D) : [b] < D}, Y_2 = {(C, b) : C < [b]} and X2 = binom(X, 2), where
X is the set of classes.

**Lemma 7.2 (rectangles).** Let (L, <) be a linear order, let R, K ⊆ L be
finite, and let B = {(x, y) ∈ R × K : x < y}. Let u : B → F have zero row sums
(Σ_y u(x, y) = 0 for every x ∈ R) and zero column sums. Then u is a linear
combination of the vectors
r(x, x'; y, y') = (x, y) − (x', y) − (x, y') + (x', y')
with x < x' in R, y ≠ y' in K and x' < y, x' < y'.

*Proof. We remove the non-zero entries of the largest row one at a time.* Let
x* be the largest x ∈ R whose row contains a non-zero entry. Its row sum is 0,
so it has two non-zero entries (x*, y_1) and (x*, y_2). Its column y_1 has
another non-zero entry (x', y_1), and x' < x* by the choice of x*. Then
(x', y_2) ∈ B, since x' < x* < y_2. Add u(x*, y_1) · r(x', x*; y_1, y_2) to u.
This kills the entry (x*, y_1), changes only the entries (x*, y_2), (x', y_1)
and (x', y_2), and keeps all row and column sums 0. So the number of non-zero
entries of the row x* decreases, and no row above x* changes. By induction on
the pair (x*, number of non-zero entries in its row), u becomes 0. ∎

**Proposition 7.1.** Let d = 2.
1. The relevant G-orbits are, up to isomorphism, O_N, O_E, Y_1, Y_2, X2, A,
   X and the orbit with one element (COMPUTED exactly, Section 9.1).
2. The points and the classes form a coordinate set, and (AD), (D1) hold.
3. BLin^eq_F(I) = Cog^ex_F(I) for every relevant G-orbit I with at least two
   elements.
4. Hence W = W^eq for every equivariant W ⊆ Lin_F binom(A_c, 2).
5. Let W_0 = {v : v = 0 on O_N, and the class sums of v on O_E vanish}. Then
   W_0 ≠ Ŵ_0.

*Proof. We check the hypotheses of Theorem B orbit by orbit; the main step on
each orbit is Lemma 7.2 or a direct computation.* (1) The invariant
equivalence relations on the orbits of points and of pairs are listed in
Section 9.1: on A, equality, E and everything; on O_E, five relations (keep
a1; keep a2; keep the class; equality; everything); on O_N, nine relations
(equality, a1, a2, (a1, [a2]), ([a1], a2), ([a1], [a2]), [a1], [a2],
everything). Their quotients give the eight orbits.

(2) Every relevant imaginary is defined by its coordinates: a point b by
{b, [b]}, a pair by its points and their classes, (b, D) by {b, [b], D},
(C, b) by {C, b, [b]}, (C, D) by {C, D}. Conversely, an element of
𝒞 = A ∪ X that is defined by such a set lies in it: a point outside the set
can be moved by some g_r that fixes the finitely many second coordinates in its
class, and a class outside the set can be moved by some f that fixes the
finitely many first coordinates. This gives (C1) and (C3), and (C2) in the
form: the moved point or class has infinitely many images. (AD) holds by
[11a], Lemma 2.3, and (D1) by [11a], Lemma 2.5.

(3) *Real orbits.* For A, this is (O2) ([11a], Lemma 2.2). For O_E: the
relations "same a1" and "same a2" are invariant and not equality, so a vector
of BLin^eq_F(O_E) has zero row and column sums; it splits into its parts on
the classes; Lemma 7.2 applies in each class. For O_N: the relations
(a1, [a2]) and ([a1], a2) give zero row and column sums on each block
C × D, C < D, of pairs (x, y) with x ∈ C and y ∈ D, and x < y always holds;
Lemma 7.2 applies. In both cases each r(x, x'; y, y') is the cog of the pair
((x, y), (x', y')), and this pair lies in a duo orbit: for every finite set D_0
there is a switch of (x, y) over D_0 of the same order type, with x'' close to
x and y'' close to y in their classes (`lem:duo-orbit-one-pair`). So
BLin^eq_F(Q) ⊆ Cog_F(Q) ⊆ Cog^ex_F(Q) (Proposition 4.1); with Lemma 3.2 (2),
equality holds.

*The orbit X.* Let C ∈ X have first coordinate r and let Y be finite. Let f
fix all first coordinates of the coordinates of Y except r and map r to some r'
just above r; π = (f, id). Then 1 − π kills every y that does not define C
(all its coordinates are fixed), and (1 − π)(C) = C − C'. So every C − C' with
C < C' is extractable, and these span the vectors with sum 0, which is
BLin^eq_F(X) (Aut(Q, <) is primitive).

*The orbit X2.* For e = (C, D), move C to C' just above C (fixing all other
first coordinates), then D to D' just above D (fixing also the first
coordinate of C'), and let P = (1 − π_2)(1 − π_1). If y does not define C,
then 1 − π_1 kills y. If y defines C but not D, then 1 − π_1 maps y to
y − π_1(y), and π_2 fixes both. So P kills every y that does not define e, and
P(e) = (C, D) − (C', D) − (C, D') + (C', D') with C < C' < D < D'. Up to sign
and renaming these are all vectors r(x, x'; y, y') of Lemma 7.2 for
binom(X, 2). The quotients of X2 are "first class", "second class" and the one
point, so BLin^eq_F(X2) consists of the vectors with zero row and column sums,
and Lemma 7.2 gives BLin^eq_F(X2) = Cog^ex_F(X2).

*The orbit Y_1.* For e = (b, D), move b to b' just above b inside [b] by a
second-coordinate move that fixes every other point of the coordinates of Y
and every class; then move D to D' just above D, fixing [b], b, b' and the
other classes. As for X2, P = (1 − π_2)(1 − π_1) kills every y that does not
define e, and P(e) = (b, D) − (b', D) − (b, D') + (b', D'). Let
u ∈ BLin^eq_F(Y_1). The fibres of (b, D) ↦ ([b], D) and of (b, D) ↦ b have
zero sums. For each class C pick b_C ∈ C, and for each C a class D_C > C.
Then
u = Σ_{(C, D)} Σ_{b ∈ C} u(b, D) ((b, D) − (b_C, D))
  = Σ_b Σ_D u(b, D) [((b, D) − (b_C, D)) − ((b, D_C) − (b_C, D_C))],
where the second equality subtracts Σ_D u(b, D) ((b, D_C) − (b_C, D_C)) = 0
for each b. Each bracket is ± a translate of P(e). So
BLin^eq_F(Y_1) = Cog^ex_F(Y_1). The orbit Y_2 is symmetric.

(4) follows from (2), (3) and Theorem B (or Corollary 3.6).

(5) W_0 is equivariant. For the note's local closure (d = 2): E_{O_N} = 0,
E_{O_E} = F, the coefficient at a point b has components
(Σ_{a1 = b} on O_N, Σ_{a2 = b} on O_N, Σ_{a1 = b} on O_E, Σ_{a2 = b} on O_E),
and E_A = 0 × 0 × F × F (use (b, y) − (b', y) with b, b' < y in one class);
E at the orbit with one element is 0 × 0, since the sum over O_E is the sum of
the class sums. So Ŵ_0 contains every vector that vanishes on O_N and has sum
0 on O_E, for instance (x, y) − (x', y') with (x, y), (x', y') in different
classes. Its class sums are ±1, so it is not in W_0. ∎

---

## 8. The structure (Q, E, <) with n = ω

Let A = (Q, E, <) with infinitely many dense classes ([11a], Setting 4.1), and
let X be the set of classes. By [11a], Lemma 4.2 (1), for every permutation τ
of X and every finite F_0 ⊆ A whose classes τ fixes, some g ∈ G fixes F_0
pointwise and induces τ. The structure has no algebraicity, and its age is not
a Ramsey class ([KPT], Theorem 6.4).

### 8.1 The case d = 1

The relevant G-orbits are A, X and the orbit {⋆} ([11a], Proposition 4.4).
(D1) holds ([11a], Proposition 4.4 (5)). For X: the move of a class C to a new
class C' that fixes the finitely many other classes and points involved gives
the intrinsically extractable vector C − C', so Cog^ex_F(X) is the set of
vectors with sum 0, which is BLin^eq_F(X). For A: (ADpt) holds (for a point y = a ≠ b, the group G_a moves b to
infinitely many points by no algebraicity; for a class y, the group G_y
contains G_c for a point c ∈ y other than b, which moves b to infinitely many
points), so Proposition 4.1 and (O2) give
BLin^eq_F(A) = Cog_F(A) = Cog^ex_F(A). By Corollary 3.6, W = W^eq for
every W at level 1. This agrees with [11a], Proposition 4.4 (2).

### 8.2 The case d = 2: sorts and maps

**Lemma 8.1.**
1. On O_N (pairs in different classes) there are exactly ten invariant
   equivalence relations; they keep: everything, a1, a2, (a1, [a2]),
   ([a1], a2), ([a1], [a2]), {[a1], [a2]}, [a1], [a2], nothing. On O_E (pairs
   in one class) there are five: everything, a1, a2, the class, nothing. On A
   there are three. (COMPUTED exactly, Section 9.1.)
2. So the types of relevant orbits are O_N, O_E, Y = {(b, D) : D ≠ [b]},
   X^(2) (ordered pairs of distinct classes), Z (unordered pairs of distinct
   classes), A, X and {⋆}.
3. The G-maps (the sets J_2): J(Y) = {α, β} with α(a) = (a1, [a2]) and
   β(a) = (a2, [a1]) on O_N; J(X^(2)) = {γ, τ ∘ γ} with γ(a) = ([a1], [a2]) and
   τ(C, D) = (D, C); J(Z) = {ζ}, ζ(a) = {[a1], [a2]}; J(A) = the maps a1, a2 on
   O_N and on O_E; J(X) = the maps [a1], [a2] on O_N and the class on O_E;
   J({⋆}) = the two constant maps.
4. H_k is trivial for every type except X^(2), where H = {1, τ}.
5. (AD) fails: the class C has two conjugates over {C, D} ∈ Z. The
   coordinate hypothesis fails for every set that contains the classes: {C, D}
   defines no class.

*Proof.* (1) is the computation. (2) follows from (1): ([a1], a2) and
(a1, [a2]) give orbits isomorphic to Y, and [a1], [a2] give X. (3) A G-map
from O_N or O_E to an orbit sends a to an element fixed by G_a. By [11a],
Lemma 4.2 (1), G_a induces every permutation of the classes that fixes the
classes of a1 and a2, and it fixes no point other than a1, a2 (no
algebraicity). This leaves the listed maps. (4) A bijective G-map h of an
orbit sends e to an element with the same stabiliser. For X^(2), the elements
fixed by G_{(C, D)} are (C, D) and (D, C). For the other orbits the only such
element is e (for Z: G_{{C, D}} moves every other unordered pair; for Y:
G_{(b, D)} fixes only the points b and the classes [b], D). (5) Some element of
G exchanges C and D. ∎

**Lemma 8.2 (four-cycles in the graph of classes).** Let 𝒳 be an infinite
set, Z the set of its 2-element subsets, 𝒳^(2) the set of ordered pairs of
distinct elements, ∂ : Lin_F Z → Lin_F 𝒳 the map {C, D} ↦ C + D, and
Σ the sum of the coefficients.
1. If char F ≠ 2, ker ∂ is spanned by the alternating 4-cycles
   q(C, D, E, F) = {C, D} − {D, E} + {E, F} − {F, C} (distinct C, D, E, F).
2. If char F = 2, the 4-cycles span ker ∂ ∩ ker Σ, and the triangle
   {C, D} + {D, E} + {E, C} lies in ker ∂ but not in ker Σ.
3. Let Alt_0 be the set of u ∈ Lin_F 𝒳^(2) with u(D, C) = −u(C, D) and
   Σ_D u(C, D) = 0 for every C. Write arc(C, D) = (C, D) − (D, C) and
   δ(C, D, E, F) = arc(C, D) + arc(D, E) + arc(E, F) + arc(F, C). If
   char F ≠ 2, Alt_0 is spanned by the δ(C, D, E, F).

*Proof. We push the support of a vector to two new elements P, P' with
4-cycles, and then use that the rest is a combination of 4-cycles through
P and P'.* (1) Each q lies in ker ∂. Let u ∈ ker ∂. Orient each z in the
support of u as (C_z, D_z), and choose distinct P, P' outside all z in the
support. Let r = u − Σ_z u(z) q(C_z, D_z, P, P'). For a vertex V let
α_V = Σ_{D_z = V} u(z), and let s = Σ_z u(z). A computation gives
r = Σ_V α_V ({V, P} − {V, P'}) − s{P, P'}, using α_V + β_V = (∂u)(V) = 0 with
β_V = Σ_{C_z = V} u(z). Since ∂r = 0, the coefficient of P' in ∂r is
−Σ_V α_V − s = −2s = 0, so s = 0. Fix V_0 with α_{V_0} ≠ 0 (if r ≠ 0). Then
Σ_V α_V = s = 0 gives
r = Σ_{V ≠ V_0} α_V q(V, P, V_0, P'). (2) The same computation, with all signs
equal to +1; now 2s = 0 holds always, and s = 0 is the hypothesis u ∈ ker Σ.
Each 4-cycle has four edges, so it lies in ker Σ. (3) Each δ lies in Alt_0.
Let u ∈ Alt_0, orient each unordered pair z of the support as (C_z, D_z), and
let f_z = u(C_z, D_z), so u = Σ_z f_z arc(C_z, D_z). With P, P' as before,
let r = u − Σ_z f_z δ(C_z, D_z, P, P'). Let α_V = Σ_{D_z = V} f_z and
t(V) = arc(V, P) + arc(P, P') + arc(P', V). The row sum of u at V is
Σ_{C_z = V} f_z − α_V = 0, and a computation gives −r = Σ_V α_V t(V). Now
t(V) − t(V_0) = δ(V, P, V_0, P'), so −r is (Σ_V α_V) t(V_0) plus a
combination of the δ. Finally, for distinct
a, b, c, q, a direct computation gives
δ(a, b, c, q) − δ(a, b, q, c) − δ(a, c, b, q) = 2 (arc(b, c) + arc(c, q) +
arc(q, b)). So every directed triangle, in particular t(V_0), is a
combination of the δ when char F ≠ 2. ∎

The finite versions of (1), (2) and (3) were checked by the program for
complete graphs with 4 to 7 vertices over F_2, F_3 and F_5 (Section 9.2).

**Lemma 8.3 (real orbits).** For every field F, BLin^eq_F(Q) = Cog_F(Q) for
Q = A, O_E and O_N.

*Proof.* For A this is (O2). For O_E and O_N, the proof of Proposition 7.1 (3)
applies: for O_N, the block of an ordered pair (C, D) of classes consists of
the pairs (x, y) with x ∈ C, y ∈ D and x < y, which is the set B of Lemma 7.2;
the duo orbit argument is the same, with switches inside the classes. ∎

**Remark 8.4 (Corollary 3.6 does not apply).** Let char F ≠ 2, d = 2, and let
C, D, E be distinct classes. Let P ∈ F[G] kill {C, D}, {C, E} and {D, E} in Z.
None of these defines C. Since P commutes with ∂,
P(C) + P(D) = P(C) + P(E) = P(D) + P(E) = 0, so 2P(C) = 0 and P(C) = 0. So no
non-zero vector of Lin_F X is intrinsically extractable at C: Cog^ex_F(X) = 0,
while BLin^eq_F(X) ≠ 0. This is the failure of (AD) at work. Theorem 3.4 with
a suitable list still applies (Proposition 8.7).

### 8.3 Characteristic 2: a counterexample

**Definition 8.5.** For v ∈ Lin_F binom(A, 2) let γ_v = γ_*(v|_{O_N}), so
γ_v(C, D) is the sum of v(a) over the a ∈ O_N with [a1] = C and [a2] = D. Then
c_Z(v)({C, D}) = γ_v(C, D) + γ_v(D, C). Let char F = 2 and K = ker c_Z. For
v ∈ K, γ_v is symmetric, and

Φ(v) = Σ_{{C, D} ∈ Z} γ_v(C, D)

(one term for each unordered pair, with either order) does not depend on the
choice of the orders. Let σ_E(v) be the sum of v(a) over a ∈ O_E, and let
Ψ = Φ + σ_E on K.

**Proposition 8.6.** Let char F = 2 and d = 2.
1. K, W_Φ = K ∩ ker Φ and W_Ψ = K ∩ ker Ψ are equivariant subspaces.
2. E^eq_I(W_Φ) = E^eq_I(W_Ψ) = E^eq_I(K) for every relevant imaginary orbit I.
3. Let C ≠ D be classes, x, x' ∈ C and y, y' ∈ D with x < y and y' < x'. Then
   v_0 = (x, y) + (y', x') lies in W_Φ^eq and in W_Ψ^eq, but not in W_Φ and
   not in W_Ψ.
4. (A cyclic example with three points.) Let p_0 < p_1 < p_2 with p_0 E p_2
   and p_1 in another class, g_3 = (p_0, p_1) + (p_0, p_2) + (p_1, p_2), and
   let W_3 be the equivariant subspace generated by g_3. Let s_0 < s_1 < s_2
   with s_1 E s_2 and s_0 in another class, and
   u_3 = (s_0, s_1) + (s_0, s_2) + (s_1, s_2). Then u_3 ∈ W_3^eq and
   u_3 ∉ W_3.

So W ≠ W^eq for W = W_Φ, W_Ψ and W_3.

*Proof. Φ is an invariant that the imaginary local coefficients cannot see,
because a vector with Φ = 1 can be added far away from any given imaginary.*

(1) c_Z is linear and equivariant, so K is an equivariant subspace. Let
π ∈ G and v ∈ K. Then γ_{π(v)}(C, D) = γ_v(π^(-1)(C), π^(-1)(D)), and π^(-1)
permutes Z. Since the order in each pair does not matter, Φ(π(v)) = Φ(v).
Also σ_E(π(v)) = σ_E(v), since π maps O_E onto O_E. So W_Φ and W_Ψ are
equivariant subspaces.

(2) The inclusions ⊆ are clear. Let w ∈ K and e ∈ I. Let T be a support of e.
Choose classes C, D that contain no point of T, and points x, y' in one
interval of A ∖ T and y, x' in one interval of A ∖ T, with x, x' ∈ C,
y, y' ∈ D, x < y and y' < x'. Let w'' = (x, y) + (y', x'). Then
γ_{w''}(C, D) = γ_{w''}(D, C) = 1 and γ_{w''} = 0 elsewhere, so w'' ∈ K,
Φ(w'') = 1 and σ_E(w'') = 0, so Ψ(w'') = 1. The map that fixes T and sends
x ↦ y', y ↦ x' preserves < and E, so it extends to some h ∈ G_(T) ⊆ G_e.
For each component (O, p) of the coefficient at e, the set p^(-1)(e) is
invariant under G_e; it contains (x, y) if and only if it contains
h(x, y) = (y', x'). So the component of the coefficient of w'' at e is 0 or
1 + 1 = 0. If Φ(w) = 1, then w + w'' ∈ W_Φ has the same coefficient at e as
w; similarly for Ψ.

(3) v_0 is the vector w'' of (2) for T = ∅. So v_0 ∈ K and
Φ(v_0) = Ψ(v_0) = 1, and v_0 ∉ W_Φ, v_0 ∉ W_Ψ. Since v_0 ∈ K, its
coefficients lie in the spaces E^eq_I(K), which are the spaces of W_Φ and of
W_Ψ by (2). So v_0 ∈ W_Φ^eq ∩ W_Ψ^eq.

(4) Let P be the class of p_0, p_2 and Q the class of p_1. The pair
(p_0, p_2) lies in O_E, and (p_0, p_1), (p_1, p_2) lie in O_N with
γ_{g_3}(P, Q) = γ_{g_3}(Q, P) = 1. So g_3 ∈ K and
Ψ(g_3) = Φ(g_3) + σ_E(g_3) = 1 + 1 = 0. Hence W_3 ⊆ W_Ψ. For u_3, let R be
the class of s_0 and U the class of s_1, s_2. Then γ_{u_3}(R, U) = 1 + 1 = 0,
so u_3 ∈ K, Φ(u_3) = 0, σ_E(u_3) = 1 and Ψ(u_3) = 1. So u_3 ∉ W_Ψ ⊇ W_3.
Since W_3 is spanned by the translates of g_3, E^eq_I(W_3) is spanned by the
coefficients of g_3 at all elements of I ([11a], Lemma 1.6 (2)). The
coefficients are:

| orbit (components) | coefficients of g_3 | E^eq_I(W_3) | coefficients of u_3 |
|---|---|---|---|
| O_N | 1 | F | 1 |
| O_E | 1 | F | 1 |
| {⋆} (sum on O_N, sum on O_E) | (0, 1) | F·(0, 1) | (0, 1) |
| Z | 0 | 0 | 0 |
| X^(2) (γ, τ ∘ γ) | (1, 1) at (P, Q) and (Q, P) | F·(1, 1) | (0, 0) |
| X ([a1], [a2] on O_N; class on O_E) | (1, 1, 1) at P; (1, 1, 0) at Q | span of (1, 1, 0), (0, 0, 1) | 0 at R; (0, 0, 1) at U |
| A (a1, a2 on O_N; a1, a2 on O_E) | (1, 0, 1, 0) at p_0; (1, 1, 0, 0) at p_1; (0, 1, 0, 1) at p_2 | the vectors with x_1 + x_2 + x_3 + x_4 = 0 | 0 at s_0; (0, 1, 1, 0) at s_1; (0, 1, 0, 1) at s_2 |
| Y (α, β) | (1, 0) at (p_0, Q); (1, 1) at (p_1, P); (0, 1) at (p_2, Q) | F^2 | any |

Every coefficient of u_3 lies in the corresponding space. So u_3 ∈ W_3^eq. ∎

**Remark 8.6'.** The program also confirms u_3 ∉ W_3 independently of Ψ: in
the expansion of A by a linear order <' that is convex for E (Section 9.4),
the sums over the orbits of the pointwise stabiliser of an expansion of
{s_0, s_1, s_2} separate u_3 from W_3. A second cyclic example is generated by
g = (x, y) + (y', x) + (x, w) + (w', x), with y' < w' < x < y < w, y', y ∈ D,
w', w ∈ F' and x ∈ C for distinct classes C, D, F': then Φ(g) = 0, g has no
pair in O_E, and (q_1, q_2) + (q_0, q_1) (with q_0 < q_1 < q_2, q_0, q_2 ∈ D
and q_1 ∈ C) lies in the imaginary local closure of the subspace generated by
g but not in W_Φ (Section 9.3).

### 8.4 Characteristic different from 2

**Proposition 8.7.** Let char F ≠ 2 and d = 2. Then W = W^eq for every
equivariant W ⊆ Lin_F binom(A, 2).

*Proof. We apply Theorem 3.4 with the list
L = (O_N, O_E, Y, X^(2), A, Z, X, {⋆}); the removal goes backwards: {⋆}, X,
Z, A, X^(2), Y, O_E, O_N.* The list is a linear extension of ≻ by
Lemma 8.1 (3). Hypothesis (i) holds by Lemma 8.1 (4), since |H| = 2 is
invertible. We check (ii) type by type. In each case we give the moves; their
existence follows from [11a], Lemma 4.2 (1), and from no algebraicity. "Fresh"
means: a class that contains no point of the finitely many points involved and
is not one of the finitely many classes involved.

*X.* The later orbit is {⋆}. Components of c_X(v), v ∈ N_8, have sum 0 by
Lemma 2.1. For C ∈ X, let π induce the transposition of C and a fresh class
C', and P = 1 − π. Then P kills ⋆ and every other class, and P(C) = C − C'.
These vectors and their translates span the vectors with sum 0.

*Z.* The later orbits are X and {⋆}. For v ∈ N_7, ∂(ζ_*(v)) is the sum of the
components [a1] and [a2] on O_N of c_X(v), which is 0. So the components lie in
ker ∂. For e = {C, D}, let π_1 induce (C C_1), π_2 induce (D D_1), with fresh
C_1 ≠ D_1, and P = (1 − π_2)(1 − π_1). Then P(C) = (1 − π_2)(C − C_1) = 0,
P(D) = 0, P kills every other class, every other element of Z (an element
{C, E} is mapped by 1 − π_1 to {C, E} − {C_1, E}, which π_2 fixes) and ⋆, and
P(e) = q(C, D, C_1, D_1). All alternating 4-cycles are translates of this
vector, and they span ker ∂ by Lemma 8.2 (1).

*A.* The later orbits are Z, X and {⋆}. By Lemma 2.1 the components of
c_A(v), v ∈ N_6, have zero class sums. For a point b, let F_0 consist of the
finitely many points involved other than b, one more point of [b], and one
point of each class involved. Let π ∈ G_(F_0) move b (no algebraicity). Then π
fixes every class involved, so P = 1 − π kills all elements of Z, X, {⋆} and
all other points involved, and P(b) = b − π(b) with π(b) ∈ [b]. These vectors
span the vectors with zero class sums.

*X^(2).* The later orbits are A, Z, X and {⋆}; here H = {1, τ}. For
v ∈ N_5, c_Z(v) = 0 gives γ_v(D, C) = −γ_v(C, D), and c_X(v) = 0 gives zero row
sums. So both components γ_v and τ(γ_v) lie in Alt_0. For e = (C, D): let π_1
fix the points involved outside C and induce (C C_1); let π_2 fix the points
involved outside D and the images under π_1 of those in C, and induce
(D D_1); let σ induce (C D)(C_1 D_1); C_1 ≠ D_1 fresh. Let
P = (1 − π_2)(1 − π_1) and P' = (1 − σ)P. As in the case Z, P kills every
point, class and element of X^(2) involved other than e and τ(e) (a point of C
is moved by π_1, and π_2 fixes it and its image), and every element of Z other
than {C, D}. Also P({C, D}) = q(C, D, C_1, D_1) =: Γ and σ(Γ) = Γ, so P'
kills {C, D}. Finally P(e) = (C, D) − (C_1, D) − (C, D_1) + (C_1, D_1), and σ
maps it to its image under τ. So P'(e) = (1 − τ)P(e) = δ(C, D, C_1, D_1).
Its translates are all δ, which span Alt_0 by Lemma 8.2 (3).

*Y.* The later orbits are X^(2), A, Z, X and {⋆}. By Lemma 2.1 the components
lie in BLin^eq_F(Y) (all proper quotients of Y are later). For e = (b, D): let
π_1 ∈ G move b and fix the other points involved, one more point of [b] and one
point of each class involved; let π_2 fix the points involved outside D and
π_1(b), and induce (D D_1) with D_1 fresh; P = (1 − π_2)(1 − π_1). Then π_1
fixes all classes, so 1 − π_1 kills every element of X^(2), Z, X, {⋆}, every
point other than b, and every (c, F) with c ≠ b; it maps b to b − π_1(b) and
(b, F) to (b, F) − (π_1(b), F), which π_2 fixes if F ≠ D. So P kills all
elements involved other than e, and
P(e) = (b, D) − (π_1(b), D) − (b, D_1) + (π_1(b), D_1). The computation in
the proof of Proposition 7.1 (3) for Y_1 (with D_C any class other than C)
shows that the translates of these vectors span BLin^eq_F(Y).

*O_E and O_N.* (ADpt) holds: for a relevant y and a point b that y does not
define, let F_0 consist of the points that y keeps (Lemma 8.1 (1)) and one
point other than b in each class that y keeps; the elements of G_(F_0) fix y,
and they move b to infinitely many points. By Lemma 3.2 (1) and
Proposition 4.1, the cogs of the note are L-extractable, and by Lemma 2.1 and
Lemma 8.3 the components lie in BLin^eq_F(Q) = Cog_F(Q).

So (ii) holds for every k < N, and Theorem 3.4 gives W = W^eq. ∎

**Remark 8.8.** In characteristic 2, hypothesis (ii) of Theorem 3.4 holds at
every type other than X^(2) (for Z, the condition c_⋆(v) = 0 gives
Σ ζ_*(v) = 0, and Lemma 8.2 (2) applies), and hypothesis (i) fails at X^(2),
where |H| = 2. Proposition 8.6 shows that this is not a defect of the method.
The choice of the list matters for the hypothesis of Theorem 3.4: with X
before Z in the list, the step at X would have to kill elements of Z, which
is impossible by Remark 8.4.

---

## 9. Computations

The program `experiments/local-coefficients/examples/imaginaries_reconstruction.rs`
does four things (command:
`cargo run --release --example imaginaries_reconstruction [N]`, with N
generators per size, default 60).

### 9.1 Quotients of orbits (COMPUTED, exact)

For each orbit of increasing tuples of length 1 and 2, the program lists all
invariant equivalence relations: the closures of single orbitals and all
joins, with the composition of orbitals of `src/primitive.rs`. This is an
exact finite computation. Each relation is matched against the relations
"keep a1, a2, [a1], [a2], {[a1], [a2]}".

| structure | orbit | orbitals | relations | names |
|---|---|---|---|---|
| (Q, E, <), n = ω | points | 5 | 3 | equality, same class, everything |
| | O_N | 55 | 10 | equality, ([a1], a2), (a1, [a2]), a2, a1, ([a1], [a2]), {[a1], [a2]}, [a2], [a1], everything |
| | O_E | 19 | 5 | equality, a2, a1, class, everything |
| (Q^2, E, <_lex) | points | 5 | 3 | equality, same class, everything |
| | O_N | 33 | 9 | as above; ([a1], [a2]) = {[a1], [a2]} |
| | O_E | 15 | 5 | equality, a2, a1, class, everything |

Every relation has a name. This gives Lemma 8.1 (1) and Proposition 7.1 (1).

### 9.2 Lemma 8.2 on complete graphs (COMPUTED, exact)

| field | n | dim ker ∂ | dim (ker ∂ ∩ ker Σ) | rank of 4-cycles | 4-cycles in ker ∂ | dim Alt_0 | rank of directed 4-cycles |
|---|---|---|---|---|---|---|---|
| F_2 | 4 | 3 | 2 | 2 | yes | 3 | 2 |
| F_3 | 4 | 2 | 2 | 2 | yes | 3 | 3 |
| F_5 | 4 | 2 | 2 | 2 | yes | 3 | 3 |
| F_2 | 5 | 6 | 5 | 5 | yes | 6 | 5 |
| F_3 | 5 | 5 | 5 | 5 | yes | 6 | 6 |
| F_5 | 5 | 5 | 5 | 5 | yes | 6 | 6 |
| F_2 | 6 | 10 | 9 | 9 | yes | 10 | 9 |
| F_3 | 6 | 9 | 9 | 9 | yes | 10 | 10 |
| F_5 | 6 | 9 | 9 | 9 | yes | 10 | 10 |
| F_2 | 7 | 15 | 14 | 14 | yes | 15 | 14 |
| F_3 | 7 | 14 | 14 | 14 | yes | 15 | 15 |
| F_5 | 7 | 14 | 14 | 14 | yes | 15 | 15 |

In odd characteristic the 4-cycles span ker ∂ and the directed 4-cycles span
Alt_0; in characteristic 2 both spans have codimension 1.

### 9.3 The counterexamples of Proposition 8.6 (COMPUTED)

Three points (Proposition 8.6 (4)): c_Z(g_3) = 0, Φ(g_3) = 1, Ψ(g_3) = 0;
c_Z(u_3) = 0, Φ(u_3) = 0, Ψ(u_3) = 1; u_3 lies in W_3^eq ∩ V_S, which has
dimension 1. The bound of Evans in the expansion by a convex order (Section
9.4; complete search) has dimension 0. So Ω'(u_3) is not in Ω'(W_3), which
proves u_3 ∉ W_3 a second time, without Ψ.

Five points (Remark 8.6'): c_Z(g) = 0 and Φ(g) = 0; c_Z(v_1) = 0 and
Φ(v_1) = 1; v_1 lies in the imaginary local closure; no combination of
translates of g in 100 random windows (up to 13 points) gives v_1.

### 9.4 The expansion by a convex order

(Q, E, <) is the reduct of the homogeneous structure (Q, E, <, <') whose age
consists of the finite structures with an equivalence relation E, a linear
order <' for which the classes are convex, and an arbitrary linear order <.
(Its reduct to E and < has the extension property of (Q, E, <) with n = ω, so
it is that structure.) Let G' ⊆ G be its automorphism group, and let S' be an
expansion of a finite S. An equivariant W generated by g is also generated, as
a G'-module, by the expansions of the support of g ([Ev], Remark 2.10). Let
Ω'_S' sum the coefficients over the orbits of the pointwise stabiliser of S'
in G'. The program computes Ω'_S'(W) exactly by a complete search over joint
types. If Ω'_S'(u) ∉ Ω'_S'(W), then u ∉ W; this needs nothing. If the age of
the expansion is a Ramsey class, then u ∈ W if and only if
Ω'_S'(u) ∈ Ω'_S'(W) ([Ev], Theorem 2.8). This age is the free superposition of
the convexly ordered equivalence relations and the linear orders; I did not
verify that it is a Ramsey class. So agreement of this bound with W^eq ∩ V_S is
evidence for W = W^eq, not a proof.

### 9.5 Finite instances for d = 2 (COMPUTED)

For an instance (one generator with at most 4 points, a structure S with 2 to
4 points), the program computes Ŵ ∩ V_S (the note's local side), W^eq ∩ V_S
(the eight sorts of Lemma 8.1, or the eight sorts of Proposition 7.1 for the
convex structure), and the part of W ∩ V_S spanned by translates in random
windows; for the convex structure it also uses the criterion of Evans, which
is exact for a Ramsey structure. Every vector found in a window, and for the
convex structure every vector of the bound of Evans, was checked to lie in
W^eq ∩ V_S: no failure occurred. This is an independent check of the
coefficient maps and of W ⊆ W^eq.

Run 1 (8 random generators of each size 2, 3, 4; all S with 2 to 4 points;
windows with up to 10 extra points; seconds):

| structure | field | instances | W^eq ∩ V_S < Ŵ ∩ V_S | W ∩ V_S = W^eq ∩ V_S certified | not certified |
|---|---|---|---|---|---|
| (Q, E, <), n = ω | F_3 | 396 | 93 | 317 | 79 |
| (Q, E, <), n = ω | F_5 | 396 | 47 | 317 | 79 |
| (Q, E, <), n = ω | F_2 | 396 | 15 | 384 | 12 |
| (Q^2, E, <_lex) | F_2 | 252 | 22 | 252 | 0 |
| (Q^2, E, <_lex) | F_3 | 252 | 25 | 252 | 0 |

Run 2 (40 random generators of each size 2, 3; all S with 2 or 3 points; for
each instance without certificate, the bound of Section 9.4):

| field | instances | not certified by windows | bound of 9.4 = W^eq ∩ V_S | bound of 9.4 < W^eq ∩ V_S (proved W ≠ W^eq) |
|---|---|---|---|---|
| F_3 | 294 | 2 | 2 | 0 |
| F_5 | 294 | 4 | 4 | 0 |
| F_2 | 154 | 3 | 0 | 3 |

The three proved counterexamples over F_2 are the generator g_3 of
Proposition 8.6 (4) with three structures S.

Run 3 (over F_3: 12 random generators of each size 2, 3, 4; all S with 2 or 3
points; the bound of Section 9.4 for every instance without certificate):
182 instances, 9 with W^eq ∩ V_S < Ŵ ∩ V_S, 152 certified by windows, 30 not
certified (from 9 different generators). For all 30, the complete search gives
a bound of Section 9.4 equal to W^eq ∩ V_S. (The same run over F_5 and F_2 was
too slow to finish in this session.)

Commands (in `experiments/local-coefficients`): Run 1 is
`ATTEMPTS=8 LARGEST=10 cargo run --release --example imaginaries_reconstruction 8`
(about 5 seconds; it also prints Sections 9.1 to 9.3); Run 2 is
`ONLY=eq3 MAXK=3 MAXS=3 EXPANDED=1 ATTEMPTS=8 LARGEST=10 cargo run --release --example imaginaries_reconstruction 40`
and the same with `ONLY=eq5` and `ONLY=eq2`; Run 3 is
`ONLY=eq3 MAXK=4 MAXS=3 EXPANDED=1 ATTEMPTS=8 LARGEST=10 cargo run --release --example imaginaries_reconstruction 12`
(about 40 minutes); the counterexamples alone:
`COUNTEREXAMPLE=1 cargo run --release --example imaginaries_reconstruction`.
The seeds are fixed.

- For the Ramsey structure (Q^2, E, <_lex), every instance has
  W ∩ V_S = W^eq ∩ V_S, and many have W^eq ∩ V_S < Ŵ ∩ V_S. This agrees with
  Proposition 7.1.
- For (Q, E, <) in odd characteristic, the windows leave about 20% of the
  instances of Run 1 without certificate. These instances need large
  certificates: the proof of Proposition 8.7 uses fresh classes at several
  steps (one instance over F_5 stayed without certificate in windows with up
  to 24 extra points in 6 classes). In every instance without certificate that
  was tested, the bound of Section 9.4 equals W^eq ∩ V_S. This agrees with
  Proposition 8.7 and gives no counterexample.
- In characteristic 2 the bound of Section 9.4 proves W ≠ W^eq in the
  instances without certificate that were tested, as Proposition 8.6 predicts.

---

## 10. Open problems and remarks for the note

1. **The imaginary main step for Ramsey structures.** Theorem B reduces
   W = W^eq to (MS^eq) on real orbits and BLin^eq = Cog^ex on the other
   relevant imaginary orbits. Task G1 studies the first. The second is OPEN in
   general. Under a coordinate hypothesis it is a main step for tuples of
   coordinates (Remark 5.5); a version of Chapter 4 of the note for structures
   with this kind of algebraicity would be needed.
2. **Is hypothesis (b) of Theorem B necessary?** OPEN for Ramsey structures
   (Remark 4.5).
3. **Imaginaries without coordinates** (Remark 5.6). OPEN.
4. **Characteristic.** For (Q, E, <) with n = ω the answer at d = 2 depends on
   the characteristic. Is there a Ramsey structure with no algebraicity where
   W = W^eq depends on the characteristic? OPEN. In Proposition 8.6 the hidden
   invariant comes from an orbit with a finite group of G-automorphisms (H of
   order 2), which (AD) excludes.
5. **Further cases.** The levels d ≥ 3 for (Q, E, <) and for (Q^2, E, <_lex)
   were not studied. Whether the age of the expansion (Q, E, <, <') of Section
   9.4 is a Ramsey class was not verified; with it, the computations of
   Section 9.5 would decide exactly.
6. **Remarks for the note** (suggestions only; I did not edit
   `experiment.tex`). (a) After `prop:reconstruction`: the reconstruction step
   carries over to imaginary local coefficients with extractable vectors as
   cogs (Theorem 3.4, Corollary 3.6). (b) After `eg:counterexample`: for
   n = ω the imaginary local coefficients repair d = 1 but not d = 2 in
   characteristic 2 (Proposition 8.6). (c) `lem:extraction` (2) can be
   replaced, for real orbits, by Lemma 4.2, which uses only acl = dcl for
   points over imaginaries.
