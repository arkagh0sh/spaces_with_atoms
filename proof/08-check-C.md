# Referee report C: topology and citations of the draft Chapter 4

Object: the draft Chapter 4 ("Ramsey structures with least supports") in
`ch4-clean.tex`, inside the full note `experiment-clean.tex` (compiled; Chapter 4
is on pages 75 to 91). Labels refer to that file. Numbers in the compiled file:
`conv:topology` = 4.2, `defn:extremely-amenable` = 4.3, `eg:extremely-amenable` = 4.4,
`thm:kpt` = 4.5, `lem:fixed-classes` = 4.6, `lem:twin-rule-exists` = 4.13. In the
bibliography, [15] = KPT05, [6] = BPT13, [10] = Eva26, [5] = BKL14.

Scope (referee C): the topology and the citations. (a) `conv:topology`,
`defn:extremely-amenable`, `eg:extremely-amenable`; (b) `thm:kpt` and its sources;
(c) `lem:fixed-classes`; (d) `lem:twin-rule-exists`; (e) [BKL14, Corollary 9.5] in
`eg:ramsey-main`.

Sources used: `dl/kpt/kpt.txt` (KPT, arXiv v4), `dl/evans/evans.txt` (Evans, arXiv
v2), `dl/bkl/bkl.txt` (BKL, LMCS version), and the paper of Bodirsky, Pinsker and
Tsankov, which I downloaded from arXiv into `dl/bpt/` (arXiv:1012.2381v4, marked
"full journal version (17 pages)"). Line numbers below refer to these text files.

---

## 0. Verdicts

**Main result.** I found no error and no gap in my scope. Every topological argument
is correct, and every citation says what the note uses. The statements
`thm:kpt`, `lem:fixed-classes` and `lem:twin-rule-exists` are proved as stated, with
every hypothesis used. The text omits some routine facts (nits N1 to N11 below); none
of them changes a statement or a step. Section 9 gives a LaTeX repair for each nit.

| Item | Verdict | Note |
|---|---|---|
| `conv:topology` (4.2) | correct | (1) is the topology of pointwise convergence; it makes the group a topological group. Nits N1 (Tychonoff gives compactness, not the Hausdorff property) and N2 (the subspace topology). |
| `defn:extremely-amenable` (4.3) | correct, standard | Agrees with KPT, Section 1 (A) and (D), with Evans, Section 1.3, and with BPT, Definition 11. Nit N3: the definition is in KPT Section 1, not Section 4. |
| `eg:extremely-amenable` (4.4) | correct, standard | The space of linear orders is closed and not empty; the action is continuous and has no fixed point. Nit N4 (Eq is not "as in `conv:parameters`"; non-emptiness and continuity are asserted without a reason). |
| `thm:kpt` (4.5) | correct | KPT Theorem 4.8 (direction (ii) to (i)) gives Aut(A); BPT Lemma 13 gives Aut(A/X). The age of A is a Fraisse order class with limit A; the two Ramsey properties are equivalent (Section 2.2). Nits N2 and N5. |
| "an open subgroup of an extremely amenable group is extremely amenable" | correct | It is BPT Lemma 13, verbatim (bpt.txt line 381), and Evans Theorem 1.8 cites it with the same number. BPT's continuity step uses sequences; this is harmless (Section 2.4). Section 2.4 also gives a self-contained proof (optional repair N12). |
| bibitem `BPT13` | correct | Crossref: J. Symbolic Logic 78(4), 1036-1054, December 2013, DOI 10.2178/jsl.7804020; authors M. Bodirsky, M. Pinsker, T. Tsankov. Also agrees with Evans, reference [5]. |
| bibitems `KPT05`, `BKL14`, `Eva26` | correct | KPT: GAFA 15(1), 106-189, 2005 (Crossref). BKL: LMCS 10(3:4), 1-44, 2014 (header of the paper). Evans: arXiv:2603.29606. |
| `lem:fixed-classes` (4.6) | correct | Step 1 works for every field; Y is closed, non-empty and invariant; the action is jointly continuous; the final computation is right. Nits N6, N7. It is a correct variant of Evans, Proposition 2.5, combined with the computation in the proof of Evans, Theorem 2.8 (Section 3.6). |
| `lem:twin-rule-exists` (4.13) | correct | The product of the finite discrete sets is compact; (t2) and (t3) are closed conditions; the finite intersection property holds by no algebraicity; the action is well defined, preserves Y_0 and is continuous; a fixed point gives (t4). Nit N8 (the sets Omega_D are not empty; the text does not say it). |
| [BKL14, Corollary 9.5] in `eg:ramsey-main` | correct | "The total order symmetry admits least supports" (bkl.txt line 1363). The notion of BKL (every element of every nominal set has a least finite support) implies the notion of `defn:least-supports` for Ord, and is in fact equivalent to it (Section 5). Nit N10 (one sentence of translation is missing in the note). |
| [KPT05, Theorem 4.8] in `eg:fixed-classes-fails` | correct | Applied to the Fraisse order class of A_1, it agrees with `eg:ramsey-class` (2). Nit N9 (the points p, a', b', c' exist because of the age of A_1, not because of homogeneity). |
| Other citations of Chapter 4 | correct | [Eva26, Section 1.3], [Eva26, Theorems 1.7, 1.8], [Eva26, Proposition 2.5], [KPT05, Section 3], [YBK26, Theorem 8.14] in `rmk:ramsey-main` (3) (consistent with `rmk:conj-known`), the file `proof/03-example-G2.md` in `rmk:chap-ramsey`. Nit N11 (the construction of Step 1 of `lem:support` is in [Eva26, Section 1.3] and is not cited there). |

**Errors.** None in my scope.

**Gaps.** None in my scope. (I could verify every step; the omitted facts are routine and
are listed as nits.)

**Nits** (details and LaTeX in Section 9):
N1 Tychonoff gives compactness only; N2 the topology of a subgroup is the subspace topology
(used in `thm:kpt` to apply BPT Lemma 13); N3 KPT Section 1, not Section 4, defines extreme
amenability; N4 `eg:extremely-amenable`: Eq is not as in `conv:parameters`, and two easy facts
are asserted without a reason; N5 `thm:kpt`: KPT's age is closed under isomorphism and has no
empty structure, and "is the property" should be "is equivalent to the property"; N6
`lem:fixed-classes` Step 2: closedness of (y1) needs the continuity of the addition of T and the
closedness of points; N7 "On it" should name the open set of pairs; N8 Omega_D is not empty;
N9 existence of points in `eg:fixed-classes-fails` comes from the age; N10 translation of the
notion of BKL; N11 cite [Eva26, Section 1.3] in `lem:support`; N12 (optional) a
self-contained proof of BPT Lemma 13.

**Readability.** R1 to R5 (Section 10). The most useful: name the basic open sets in
`conv:topology` (1) and use the name in the two continuity proofs (R1); cite
[Eva26, Theorem 2.8] next to Proposition 2.5 (R4).

**Global checks** (Section 7). The topological statements do not prove anything known to be
false: for A_1 the hypothesis of `thm:kpt` fails, and the conclusion of `lem:fixed-classes`
fails, which agrees with KPT Theorem 4.8. Every hypothesis of `thm:kpt`,
`lem:fixed-classes` and `lem:twin-rule-exists` is used. The Ramsey property enters the
chapter only through `thm:kpt`.

**Experiments** (Section 8). The program
`experiments/local-coefficients/examples/checkC_topology.rs` (standard library only)
recomputes the finite facts of `eg:fixed-classes-fails` (all 24 orders on 4 points; the
independence of phi from p for all orders on 6 and 7 points) and checks the formulas of the
coinduction proof of Section 2.4 in the finite model G = S_4, H = stabiliser of a point,
for four H-sets. All checks pass.

**Outside my scope.** I also read `lem:support`, `lem:twin-rule-pairs`, `lem:twin-rule-cogs`,
`lem:generic-slice-replacement` and the four steps of the proof of `thm:ramsey-main` once, and
checked each use of `thm:kpt`, `lem:fixed-classes`, `lem:twin-rule-exists` and `lem:support`
against its exact statement. I found no error. In particular, the switch of part (b) of the
proof of `lem:twin-rule-cogs` satisfies (sw1) to (sw3) at all m positions, and Step 4 of the
proof of `thm:ramsey-main` meets every hypothesis of `lem:fixed-classes`. This reading is not a
full check of these parts; referees A and B cover them. So, as far as my reading goes, the
chapter proves `thm:ramsey-main` and `cor:ramsey-main`.

**Agreement with the other referees.** I made my checks before I read Section 0 of the reports
of referees A and B (`proof/08-check-A.md`, `proof/08-check-B.md`); afterwards I compared. Some
nits were found independently: my N9 is A's N1, part of my N5 is A's N4, part of my N4 is A's
N5, and my N8 is B's N2. Referee A also states, briefly, that the two Ramsey properties agree
and that the citation of [BKL14, Corollary 9.5] is correct; my Sections 2.2 and 5 give the full
arguments. Referee A did not read BPT13 itself, but checked the standard proof (A, Section 11);
Section 2.4 of this report checks BPT Lemma 13 in the paper itself, and Section 2.5 checks its
bibitem. The nits N1 to N3, N6, N7 and N10 to N12 are not in those reports.

---

## 1. Topology: `conv:topology`, `defn:extremely-amenable`, `eg:extremely-amenable`

### 1.1 `conv:topology` (1)

For a subgroup Gamma of Aut(A), a set U is open if every pi in U has a finite set D such that
U contains the basic set N(pi, D) = {pi' in Gamma : pi'(c) = pi(c) for c in D}.

- This is a topology: Gamma is open (D empty), unions are open, and the intersection of two
  open sets is open (take the union of the two finite sets). Each set N(pi, D) is open, since
  N(pi'', D) = N(pi, D) for every pi'' in N(pi, D).
- It is the topology of pointwise convergence on Gamma, as a subspace of A^A with A discrete
  (Evans, Section 1.3, evans.txt lines 200-203: "gG_(A) = {h in G : h|A = g|A}").
- Gamma is a topological group. If pi_1' agrees with pi_1 on pi_2(D) and pi_2' agrees with
  pi_2 on D, then pi_1' pi_2' agrees with pi_1 pi_2 on D. And pi'^{-1} agrees with pi^{-1} on D
  if and only if pi' agrees with pi on pi^{-1}(D). The topology is Hausdorff (two different
  permutations differ at one point c; take D = {c}).
- The citation "cf. [KPT05, Section 4]" is acceptable: KPT Section 4 uses the pointwise
  stabilisers G_(F) as a local basis at the identity (kpt.txt lines 945-948, after
  Proposition 4.2). KPT Section 2 also says it (line 702: "with the pointwise convergence
  topology, Aut(A) is Polish").

**Subspace topology (nit N2).** Let Gamma' be a subgroup of Gamma. Then the open sets of
Gamma' in the sense of (1) are the sets U ∩ Gamma' with U open in Gamma. Proof: for pi in
Gamma', N_Gamma(pi, D) ∩ Gamma' = N_Gamma'(pi, D). If U' is open in Gamma', then U' is the
union of sets N_Gamma'(pi, D_pi), so U' = U ∩ Gamma' for the open set U = union of the sets
N_Gamma(pi, D_pi). If U is open in Gamma and pi is in U ∩ Gamma', then N_Gamma'(pi, D) is in
U ∩ Gamma'. The proof of `thm:kpt` needs this fact: BPT Lemma 13 gives the extreme amenability
of Aut(A/X) with the subspace topology of Aut(A), while the note means the topology of (1) for
Gamma = Aut(A/X). The note does not state the fact. It is routine.

### 1.2 `conv:topology` (2) and (3)

(2) is standard. (3): "A product of compact Hausdorff spaces is a compact Hausdorff space, by
the theorem of Tychonoff." The theorem of Tychonoff gives compactness. A product of Hausdorff
spaces is Hausdorff for an elementary reason. Nit N1. Finite discrete spaces are compact
Hausdorff. Correct.

### 1.3 `defn:extremely-amenable`

The definition (continuous action of a topological group on a non-empty compact Hausdorff
space has a fixed point) is the standard one:
- KPT, Section 1 (A), lines 384-404: continuous actions of topological groups on non-empty
  compact Hausdorff spaces are G-flows; Section 1 (D), lines 622-626: "a topological group is
  extremely amenable if any G-flow X has a fixed point".
- Evans, Section 1.3, "Ramsey classes and extreme amenability": identical wording.
- BPT, Definition 11 (line 371): the same (non-emptiness is implicit there).

The bracket "[Eva26, Section 1.3]" is exact. "cf. [KPT05, Section 4]" should be
"cf. [KPT05, Section 1]": Section 4 uses the notion, Section 1 defines it (nit N3).

### 1.4 `eg:extremely-amenable`

- Aut(Ord) is extremely amenable by `eg:ramsey-class` (1) and `thm:kpt` with X empty. This is
  Pestov's theorem (KPT, line 64). Correct.
- Gamma = Sym(N) = Aut(Eq) (`eg:automorphisms` (3)). Y = linear orders on N, as a subset of
  {0,1}^(N^2). The conditions of `defn:binary-relations` (irreflexive: one element; transitive:
  three; any two distinct elements adjacent: two) each depend on finitely many coordinates, so
  each defines a clopen set, and Y is closed. Y is not empty (the usual order). So Y is a
  non-empty compact Hausdorff space. Correct.
- The action: (pi . L)(x, y) = L(pi^{-1}(x), pi^{-1}(y)). It is an action:
  ((pi pi') . L)(x, y) = L(pi'^{-1} pi^{-1} x, pi'^{-1} pi^{-1} y) = (pi . (pi' . L))(x, y).
  It is continuous: for fixed (x, y) and pi, every pi' that agrees with pi on
  {pi^{-1}(x), pi^{-1}(y)} gives the same pair (pi'^{-1}(x), pi'^{-1}(y)), so on an open
  neighbourhood of (pi, L) the coordinate map is a projection. The text only says "This is a
  continuous action" (nit N4).
- No fixed point: if a L b and pi = (a b), then b is smaller than a in pi . L, and not b L a.
  Correct. This is the standard argument (KPT, Proposition 4.3, (i) implies (iii)(a)': an
  extremely amenable closed subgroup of S_infinity preserves an ordering).
- Nit N4: `conv:topology` (1) is stated for subgroups of Aut(A) with A as in
  `conv:parameters`; Eq has no linear order, so it is not such a structure. The definition of
  the topology does not use the order, so the example is right; the wording should say "defined
  as in".

---

## 2. `thm:kpt`

### 2.1 The age of A is a Fraisse order class with limit A

Conventions of KPT (kpt.txt):
- line 714: a substructure has a non-empty universe;
- lines 726-728: Age(A) is the class of finitely generated structures that embed in A, "i.e.,
  the closure under isomorphism of the collection of finitely generated substructures of A";
  for a relational signature, finitely generated means finite;
- line 740, Proposition 2.1: the age of an ultrahomogeneous structure is non-empty and has HP,
  JEP, AP;
- line 746, Theorem 2.2: uniqueness of the countable ultrahomogeneous structure with a given
  age; lines 752-753: Flim(K);
- line 771, Definition 2.4: a Fraisse class is a countable class of finite structures, with
  structures of arbitrarily large finite cardinality, and with HP, JEP, AP;
- line 1080: an order class is a class of structures in which the distinguished symbol < is a
  linear ordering.

Conventions of the note: A is countably infinite (`defn:relational-structure`), has finitely
many relations, is homogeneous in the sense of `defn:homogeneous` (this is KPT's
ultrahomogeneity for relational structures), and one relation is a linear order
(`conv:linear-order`). The note's age (`defn:age`) is the set of all A|_B with B finite,
including B empty, and it is not closed under isomorphism.

Let K be the class of finite structures isomorphic to A|_B for a non-empty finite B. Then K is
KPT's Age(A). It is countable, it contains structures of every finite size (A is infinite), it
has HP, JEP and AP (Proposition 2.1), and < is a linear order in each member. So K is a Fraisse
order class, and A is isomorphic to Flim(K) by Theorem 2.2. The isomorphism carries Aut(A) to
Aut(Flim(K)) as topological groups. So the sentence of the proof is correct, with the
translation "the age of A" = K (nit N5).

### 2.2 The two Ramsey properties

KPT, lines 823-829: K has the Ramsey property if K has HP and, for all A_0 <= B_0 in K and
k >= 2, there is C_0 in K with B_0 <= C_0 and C_0 -> (B_0)^{A_0}_k; here (C_0 choose B_0) is
the set of substructures of C_0 isomorphic to B_0 (line 806: "(B choose A) = {A' : A' is a
substructure of B isomorphic to A}"), and colourings are of substructures.

`defn:ramsey-class`: for all finite B, D in A and k >= 1 there is a finite C such that every
colouring of the copies of A|_B in A|_C with k colours is constant on the copies of A|_B in
A|_D' for some copy D' of A|_D in A|_C.

For finite B, C in A, the substructures of A|_C isomorphic to A|_B are exactly the structures
A|_B' for the copies B' of A|_B in A|_C. With this dictionary:

- Note implies KPT. Let A_0 <= B_0 in K and k >= 2. Choose non-empty finite B, D with
  A|_B isomorphic to A_0 and A|_D isomorphic to B_0, and take C from the note. Applied to any
  colouring (even the empty one), the property gives a copy D' of A|_D in A|_C. So C is not
  empty, C_0 = A|_C is in K, and B_0 <= C_0. Transport a colouring of (C_0 choose A_0) to the
  copies of A|_B; the copy D' gives a monochromatic member of (C_0 choose B_0).
- KPT implies the note. If k = 1, or B is empty (one copy, the empty set), or D is empty, or
  A|_B does not embed in A|_D (no copy of A|_B in any copy of A|_D), then C = D works. Otherwise
  B and D are non-empty, A|_B <= A|_D, k >= 2, and KPT gives C_0 in K with
  C_0 -> (A|_D)^{A|_B}_k; C_0 is isomorphic to A|_C for a finite C, and the property transfers.

So the two properties are equivalent. The proof says "is the property"; it should say "is
equivalent to the property" and give the dictionary (nit N5). Earlier checks
(`proof/02-gaps-check-B.md`, `proof/03-example-G2-check.md`) reached the same conclusion for
the version of Evans.

### 2.3 KPT Theorem 4.8

kpt.txt lines 1109-1112: "Let K be a Fraisse order class and A = Flim(K). Then the following
are equivalent: (i) Aut(A) is extremely amenable. (ii) K has the Ramsey property." The proof
uses (ii) implies (i). The topology of KPT is the pointwise convergence topology (line 702,
Section 2), which is the topology of `conv:topology` (1). Correct.

### 2.4 Open subgroups: BPT Lemma 13

**The statement.** bpt.txt lines 381-382 (arXiv:1012.2381v4, Section 4.3): "Lemma 13. Let G
be an extremely amenable group, and let H be an open subgroup of G. Then H is extremely
amenable." The arXiv page marks v4 as the "full journal version (17 pages)". Evans cites the
journal version as "[5], Lemma 13" (Theorem 1.8, evans.txt line 346; reference [5], line 908:
J. Symbolic Logic 78 (2013), 1036-1054). So the number 13 is right for the journal version as
well. BPT use it to show that the expansion of an ordered homogeneous Ramsey structure by
finitely many constants is again Ramsey (their Proposition 10); this is exactly the use in the
note.

**Openness.** Aut(A/X) = N_{Aut(A)}(1, X) is a basic open set, and it is a subgroup. With nit
N2, its topology in `conv:topology` (1) is the subspace topology. So BPT Lemma 13 applies.

**The proof of BPT.** It is the standard coinduction: a section s of G -> H\G with s(H) = 1,
the cocycle alpha(w, g) = s(w) g s(wg)^{-1} in H, and the action
(g . xi)(w) = alpha(w, g) . xi(wg) on X^{H\G}; a G-fixed point xi_0 gives the H-fixed point
xi_0(H). I checked the cocycle identity, the action property and the last line, also
computationally (Section 8, (B1) to (B4)). One remark: the continuity step is written with
sequences ("suppose that (g_n, xi_n) -> (g, xi)"). Sequences determine continuity only on
first countable spaces, and X^{H\G} need not be first countable if X is not metrizable. The
same argument works with nets, or as follows: for fixed w and g_0, the set of g with
wg = wg_0 is open, and on it (g, xi) -> alpha(w, g) . xi(wg_0) is continuous. So the lemma is
true as stated, and the note may cite it. This remark concerns BPT, not the note.

**A self-contained proof** (optional repair N12, LaTeX in Section 9). The version with
H-equivariant maps avoids the section: Z = {xi : G -> Y : xi(gh) = h^{-1} . xi(g)} with
(g . xi)(k) = xi(g^{-1} k). It is closed in Y^G, not empty, and the action is continuous
because H is open; a G-fixed xi is constant, and its value is H-fixed. Checked in the finite
model of Section 8 ((B5)).

### 2.5 The bibitem BPT13

The note: "M. Bodirsky, M. Pinsker, and T. Tsankov. Decidability of definability. Journal of
Symbolic Logic, 78(4):1036-1054, 2013." Crossref (query of 2026-12-04): title "Decidability of
Definability", The Journal of Symbolic Logic, volume 78, issue 4, pages 1036-1054, issued
2013-12, DOI 10.2178/jsl.7804020, authors Bodirsky, Pinsker, Tsankov. Correct. (A conference
version with the same title is in LICS 2011, pages 321-328; the note correctly cites the
journal version.)

---

## 3. `lem:fixed-classes`

I checked each step. Notation: Gamma = Aut(A/X), M = Lin_F Q.

### 3.1 Step 1 (one function)

- f exists: U is a subspace and v is not in U; extend a basis of U by v to a basis of M and
  define f on the basis. (M has the countable basis Q, since A is countable.)
- P = F_p: psi_1(k . 1) = k/p + Z is well defined (k . 1 = k' . 1 iff p divides k - k'),
  additive, and psi_1(1) = 1/p is not 0. P = Q: psi_1(q) = q/2 + Z is additive and
  psi_1(1) = 1/2 is not 0.
- g exists: extend {1} to a basis of F over P (Zorn's lemma if F is uncountable; this is ZFC,
  as everywhere in the note).
- chi_0 = psi_1 o g o f is additive, vanishes on U, and chi_0(v) = psi_1(1) = theta.
Correct for every field.

### 3.2 Step 2 (the space)

T^M is compact Hausdorff (Tychonoff; M may be uncountable, which is fine). For fixed u, u',
the map chi -> (chi(u + u'), chi(u) + chi(u')) into T x T is continuous, because evaluations
are continuous and the addition of T is continuous; the diagonal of T x T is closed because T
is Hausdorff. So (y1) is closed. (y2) and (y3) are preimages of points, which are closed. So Y
is closed, hence compact Hausdorff, and chi_0 is in Y. Correct. The text deduces closedness
from the continuity of evaluations only; the continuity of the addition and the closedness of
points are needed too (nit N6; both facts are in `conv:topology` (2)).

### 3.3 Step 3 (the action)

- Action: ((pi pi') . chi)(u) = chi(pi'^{-1}(pi^{-1}(u))) = (pi . (pi' . chi))(u). Correct.
- Invariance of Y: (y1) since u -> pi^{-1}(u) is linear; (y2) since U is X-equivariant and
  pi^{-1} is in Gamma; (y3) since pi^{-1}(v) - v is in U (the hypothesis for pi^{-1}).
  Correct.
- Continuity: it suffices to check each coordinate (product topology). For fixed u and pi, let
  D be the atoms of u and D' = pi^{-1}(D). If pi' agrees with pi on D', then for d = pi(d') in
  D we get pi'(d') = d, so pi'^{-1}(d) = d' = pi^{-1}(d); hence pi'^{-1}(u) = pi^{-1}(u). The
  set N of these pi' is open (`conv:topology` (1) with the finite set D'), and on the open set
  N x T^M the coordinate map is chi -> chi(pi^{-1}(u)), a projection. Continuity is local, so
  the coordinate map is continuous; so is the action on T^M, and its restriction to
  Gamma x Y. Correct. ("On it" should be "on N x T^M"; nit N7.) The case u = 0 (D empty) is
  included.

### 3.4 Step 4 (a fixed point)

A fixed chi satisfies chi(pi(u)) = chi(u) (apply pi^{-1} . chi = chi). Q is one Gamma-orbit,
so chi(lambda . a) = chi(lambda . a_0) for all a in Q. Additivity gives chi(0) = 0 and the
displayed chain. It contradicts (y3). Correct. The case m = 0 is trivial (then v = 0).

### 3.5 Hypotheses

All are used: extreme amenability (Step 4), F a field and U a subspace (Step 1), U
X-equivariant (Step 3, (y2)), pi(v) - v in U (Step 3, (y3)), Q one X-orbit and the sum zero
(Step 4).

### 3.6 Comparison with Evans, Proposition 2.5 and Theorem 2.8

- Evans, Proposition 2.5 (evans.txt lines 479-495): u has support "contained in S", i.e., u is
  fixed by G_(S) (Definition 2.4); the space H = {h : (h, X) = 0, (h, u) = delta} is closed,
  non-empty and G_(S)-invariant; extreme amenability of G_(S) gives a G_(S)-invariant k.
- Evans, Theorem 2.8 (lines 508-528): a G_(S)-invariant h is constant on each G_(S)-orbit,
  (h, z) = [h]_S * Omega_S(z).
- The note: the set Y is Gamma-invariant because v is fixed modulo U (not fixed), and the group
  Gamma = Aut(A/X) does not fix the atoms of v. Step 4 is the computation of Theorem 2.8 for
  the single orbit Q, and the conclusion v in U is the case Omega(v) = 0. The separating
  character of Step 1 replaces Evans's use of Pontryagin duality (Ann(<X, u>) < Ann(X)); the
  set of additive maps M -> T is the Pontryagin dual of the discrete group M, so Y is the
  analogue of Evans's set H.

So `lem:fixed-classes` does not follow verbatim from the statements of Evans; it is a correct
variant with a complete proof in the note. The bracket "cf. [Eva26, Proposition 2.5]" is
appropriate; adding "and Theorem 2.8" would be more precise (R4).

---

## 4. `lem:twin-rule-exists`

Gamma = Aut(A/S u {z}); script D = finite sets containing S u {z}.

**Step 1.** Omega_D = set of Aut(A/D)-orbits of points outside D; its elements are subsets of
A \ D (Aut(A/D) preserves A \ D). Omega_D is finite by `lem:finitely-many-orbits` (X = D,
k = 1). Omega_D is not empty because A is infinite and D is finite; the text does not say this
(nit N8), and it is needed, since Step 2 chooses tau in Y with prescribed values on finitely many
sets, which needs every factor to be non-empty. Y = product of the discrete Omega_D is compact
Hausdorff. An element of Y is exactly a function with (t1) and with values in subsets of A \ D,
as `defn:twin-rule` requires. The condition (t2) for one D depends on the coordinate D only,
and (t3) for D in D' on two coordinates; preimages of subsets of finite discrete spaces under
continuous projections are clopen. So Y_0 is closed. Correct.

**Step 2.** Finite intersection property: if no condition is chosen (r = 0), any tau in Y works.
Otherwise D* = union of D_1, ..., D_r contains z. No algebraicity (`defn:no-algebraicity`) with
the finite set D* \ {z} and the point z (not in it) gives infinitely many images of z, so some
pi* fixes D* \ {z} and pi*(z) = z* is not in D*. The value Aut(A/D_k) z* is in Omega_{D_k}
since z* is not in D_k. (t2): rho pi* maps z to z' and fixes D_k \ {z} (pi* fixes it since it
lies in D* \ {z}, and rho fixes D_k). (t3): Aut(A/D_l) is in Aut(A/D_k). Correct.

**Step 3.** sigma^{-1}(D) contains sigma^{-1}(S u {z}) = S u {z}. Conjugation by sigma is a
bijection from Aut(A/sigma^{-1} D) onto Aut(A/D), so sigma(Aut(A/sigma^{-1}D) y) =
Aut(A/D) sigma(y), with sigma(y) outside D. The action property:
((sigma sigma') . tau)(D) = sigma sigma'(tau(sigma'^{-1} sigma^{-1} D)) =
(sigma . (sigma' . tau))(D). Invariance of Y_0: for (t2), sigma pi sigma^{-1} maps z to z'
(sigma^{-1}(z) = z), and fixes every c in D \ {z}, because sigma^{-1}(c) is in
sigma^{-1}(D) \ {z} (it is not z, since c is not z = sigma(z)). For (t3), apply sigma to the
inclusion. Continuity: if sigma' agrees with sigma on D_0 = sigma^{-1}(D), then
sigma'^{-1}(D) = D_0, sigma^{-1} sigma' is in Aut(A/D_0), it maps each element of
Omega_{D_0} onto itself, and (sigma' . tau')(D) = sigma(tau'(D_0)). On the open set N x Y (N
the set of these sigma'), this is the composite of the projection to Omega_{D_0} and a map from
a discrete space. Correct (nit N7: name the open set N x Y).

**Step 4.** Y_0 is a non-empty compact Hausdorff space with a continuous action (restriction to
an invariant closed subspace). A fixed point satisfies
tau(sigma(D)) = (sigma . tau)(sigma(D)) = sigma(tau(D)), which is (t4). Correct.

**Hypotheses.** No algebraicity is used in Step 2 and extreme amenability in Step 4. Both are
needed: referee B (`proof/08-check-B.md`, E1) gives a structure with algebraicity and an
extremely amenable stabiliser without a twin rule; and an element of Y_0 need not satisfy (t4)
(referee B, Section 8.2, gives one in the random ordered 3-uniform hypergraph).

---

## 5. [BKL14, Corollary 9.5] in `eg:ramsey-main`

**The statements.**
- BKL Definition 2.2 and Example 2.3: the total order symmetry is (Q, G) with G the group of
  monotone bijections. From Example 2.5 (three orbits on D^2) and the proof of Corollary 9.5,
  "monotone" means order preserving, so G = Aut(Ord).
- BKL Definition 4.3 (line 596): "A set C in D supports an element x in X if x . pi = x for all
  pi in G that act as identity on C. A G-set is nominal ... if every element of it has a finite
  support." Actions are right actions.
- BKL Definition 4.11 (line 682): "(D, G) admits least supports if each element of every
  nominal G-set has a least finite support with respect to set inclusion."
- BKL Corollary 9.5 (line 1363): "The total order symmetry admits least supports." Example 4.12
  states the same and refers to Corollaries 9.4 and 9.5.

**The notion of BKL implies the notion of the note.** Let O be the orbit of a tuple in Q^m (any
m, repeated entries allowed) and let ~ be an invariant equivalence relation on O. The set of
classes, with the right action C . pi = pi^{-1}(C), is a G-set (by `rmk:supports` (1), pi(C) is
a class). A finite set E supports C in the sense of BKL if and only if pi^{-1}(C) = C for all pi
fixing E pointwise, if and only if pi(C) = C for all such pi (the pointwise stabiliser is a
group), which is "E supports C" in `defn:least-supports` (2). Each class is supported by the
entries of a representative (`rmk:supports` (2)), so the G-set is nominal. BKL then gives a least
finite support, which is a least support in the sense of `defn:least-supports` (3). So Ord has
least supports up to length d for every d, i.e., it has least supports.

**The converse also holds** (not needed by the note). By BKL Lemma 4.13, every single-orbit
nominal set is an equivariant image of D^(C), which is the orbit of a tuple enumerating C; the
fibres of the map form an invariant equivalence relation, and the supports correspond. A nominal
set is a disjoint union of single orbits. So the two notions coincide.

**The proof in BKL.** Theorem 9.3 reduces least supports to the condition
c . G_E is contained in c . (G_{E u {c}} + G_{E u {d}}); Corollary 9.5 checks it for Q with two
order-preserving maps sigma, theta. I checked the argument. There are typos in BKL: "G_{C u {c}}
+ G_{C u {d}}" should be "G_{E u {c}} + G_{E u {d}}" (proofs of Corollaries 9.4 and 9.5), "(infinity,
c]" should be "(-infinity, c]", and "G_{D u {d}}" in the proof of Theorem 9.3 should be
"G_{E u {d}}". They do not affect the result.

**Consistency.** `eg:least-supports` (1) cites [BKL14, Example 4.12] for the same fact. Both
citations are correct; Corollary 9.5 is the place of the proof. Nit N10: the note never says in
one sentence why the notion of BKL gives the notion of `defn:least-supports`; Section 9 gives the
sentence.

---

## 6. Other citations in Chapter 4

| Place | Citation | Verdict |
|---|---|---|
| `rmk:chap-ramsey`, last lines | [Eva26, Proposition 2.5] for Step (3) | correct (Section 3.6); add Theorem 2.8 (R4) |
| `rmk:chap-ramsey` | file `proof/03-example-G2.md` for Step (1) | correct: Definition 2.1 (twin type), Lemma 2.2 (b) (existence by extreme amenability) and Lemma 2.3 of that file contain the idea of a twin rule |
| `conv:topology` (1) | [KPT05, Section 4] | acceptable (Section 1.1) |
| `defn:extremely-amenable` | [Eva26, Section 1.3]; cf. [KPT05, Section 4] | first exact; second should be Section 1 (N3) |
| `thm:kpt` | [KPT05, Theorem 4.8], [BPT13, Lemma 13], cf. [Eva26, Theorems 1.7, 1.8] | correct (Section 2) |
| proof of `thm:kpt` | [KPT05, Section 3] for the Ramsey property | correct (Section 2.2) |
| `lem:fixed-classes` | cf. [Eva26, Proposition 2.5] | correct (Section 3.6) |
| `eg:fixed-classes-fails`, end | [KPT05, Theorem 4.8] | correct: A_1 is homogeneous with a linear order, so its age is a Fraisse order class (Section 2.1), and Theorem 4.8 with `eg:ramsey-class` (2) says that Aut(A_1) is not extremely amenable |
| `eg:ramsey-main` | [BKL14, Corollary 9.5] | correct (Section 5) |
| `rmk:ramsey-main` (3) | [YBK26, Theorem 8.14] | consistent with `rmk:conj-known`: YBK Theorem 8.14 holds for the structures of YBK Theorem 7.3, which include Ord (sigma_0 empty, C_0 all finite sets); the note reads it as the conclusion of `conj:local-coefficients`, as in `rmk:conj-known` |
| `lem:support`, Step 1 | none | the construction "E(ga, ha) iff g^{-1} h in H; the stabiliser of the class of a is H" is in [Eva26, Section 1.3] (evans.txt lines 215-219); a citation would help (N11) |

I also checked the computations of `eg:fixed-classes-fails`, since the example ends with the
citation of KPT Theorem 4.8. They are correct: phi(t(a, b, c)) = [(a, b, c) in R] (all 24
orders, Section 8), the four triples are not in C_L for L = (p, c', b', a'), v is in D with
coefficient sum 0, phi(v) = 1, and phi(pi(v)) = phi(v) because pi preserves R and <. One
justification is wrong (nit N9): the points p < a' < b' < c' exist because every finite
structure with a linear order and a circular order embeds in A_1 (definition of A_1 in
`rmk:conj-false`), not because A_1 is homogeneous.

---

## 7. Global checks

- **Does an argument prove something false?** `thm:kpt` needs the Ramsey property; for A_1 it
  fails (`eg:ramsey-class` (2)), and indeed `eg:fixed-classes-fails` shows with
  `lem:fixed-classes` that Aut(A_1) is not extremely amenable. For Eq (no order), Aut(Eq) is not
  extremely amenable (`eg:extremely-amenable`), and `thm:kpt` does not apply, since the
  conventions require a linear order. `lem:twin-rule-exists` needs no algebraicity, and
  referee B gives a structure without it and without twin rules. I found no argument that, unchanged,
  applies to a known counterexample.
- **Every hypothesis used.** Yes for `thm:kpt` (Ramsey property; homogeneity, countability and
  the order for KPT; X finite for openness), `lem:fixed-classes` (Section 3.5) and
  `lem:twin-rule-exists` (Section 4).
- **Where the Ramsey property enters.** Only through `thm:kpt`, which is used in Step 2
  (for S u {z}, to get twin rules) and Step 4 (for S) of `thm:ramsey-main`, and in
  `eg:extremely-amenable`. This agrees with `rmk:chap-ramsey` and `rmk:ramsey-main` (2) as far
  as the places are concerned. (Referee A, E2, notes that the second sentence of
  `rmk:ramsey-main` (2) claims more than `eg:fixed-classes-fails` shows; that is outside my
  scope, and I agree with A: the vector of the example has coefficient sum 0, but it is not
  balanced in general, since its one-point projections are b - b'.)
- **Degenerate cases.** X empty, m = 0, u = 0 in `lem:fixed-classes`; r = 0 in Step 2 of
  `lem:twin-rule-exists`; B or D empty and k = 1 in the Ramsey equivalence. All are fine.

---

## 8. Experiments

Program: `experiments/local-coefficients/examples/checkC_topology.rs` (standard library only).
Command: `cargo run --release --example checkC_topology`. Output (complete):

```
(A1) checked 24 linear orders on 4 points: ok
(A2) the four triples are not in C_L: ok
(A3) n = 6, low points = 2, dim D = 3: 2160 checks, 0 failures
(A3) n = 7, low points = 3, dim D = 3: 15120 checks, 0 failures
(A3) n = 7, low points = 2, dim D = 6: 30240 checks, 0 failures
(B1) alpha takes values in H: ok
(B2) cocycle identity: ok
Y = natural on {0,1,2}: (B3) action ok, (B4) fixed points [] vs H-fixed []: ok, (B5) []: ok
Y = natural on {0,1,2,3}: (B3) action ok, (B4) fixed points [3] vs H-fixed [3]: ok, (B5) [3]: ok
Y = sign on {0,1}: (B3) action ok, (B4) fixed points [] vs H-fixed []: ok, (B5) []: ok
Y = trivial on {0,1}: (B3) action ok, (B4) fixed points [0, 1] vs H-fixed [0, 1]: ok, (B5) [0, 1]: ok
Part A: all checks passed
Part B: all checks passed
```

- (A1): for every linear order L on {p < a < b < c}, phi_p(t(a, b, c)) = [(a, b, c) in C_L].
  This is the fact behind "phi(t(a, b, c)) = 1" in `eg:fixed-classes-fails`.
- (A2): for L = (p, c', b', a') the four triples are not in C_L.
- (A3): for every linear order on n points and every vector of a basis of D (pairs of the
  "high" points), phi_p(v) is the same for all "low" points p. This supports the claim of
  `rmk:conj-false` used in the example ("phi(v) does not depend on p").
- (B1) to (B5): in the finite model G = S_4, H = stabiliser of 3 (composition (pq)(x) =
  p(q(x)), as in the note), the formulas of the coinduction proof are right: the cocycle takes
  values in H and satisfies alpha(w, g_1 g_2) = alpha(w, g_1) alpha(w g_1, g_2); the formula
  (g . xi)(w) = alpha(w, g) . xi(wg) is a left action; and in both versions (with a section, and
  with H-equivariant maps) the G-fixed points correspond exactly to the H-fixed points of Y.

The experiments test formulas and finite facts only. No conclusion of this report depends on
them.

---

## 9. Repairs (LaTeX, in the style of the note)

None of these repairs changes a statement. All of them keep the theorem.

**N1** (`conv:topology` (3)). Replace "A product of compact Hausdorff spaces is a compact
Hausdorff space, by the theorem of Tychonoff." by:

```latex
A product of compact Hausdorff spaces is compact, by the theorem of
Tychonoff, and it is Hausdorff.
```

**N2** (`conv:topology` (1) and the proof of `thm:kpt`). At the end of (1), add:

```latex
For $\pi \in \Gamma$ and a finite set $D \subseteq \A$, we denote by
$\Gamma_{\pi, D}$ the set of all $\pi' \in \Gamma$ with
$\pi'(c) = \pi(c)$ for every $c \in D$. This set is open, since
$\Gamma_{\pi'', D} = \Gamma_{\pi, D}$ for every
$\pi'' \in \Gamma_{\pi, D}$. Let $\Gamma' \subseteq \Gamma$ be a
subgroup. Then the open sets of $\Gamma'$ are the sets
$\mathcal U \cap \Gamma'$ with $\mathcal U \subseteq \Gamma$ open,
since $\Gamma_{\pi, D} \cap \Gamma' = \Gamma'_{\pi, D}$ for every
$\pi \in \Gamma'$.
```

In the proof of `thm:kpt`, replace "The subgroup $\Aut(\A/X)$ is an open subset of $\Aut(\A)$:
in \cref{conv:topology}~(1), take $D = X$." by:

```latex
Let $\Gamma = \Aut(\A)$, and let $1$ be the identity. The subgroup
$\Aut(\A/X)$ is the set $\Gamma_{1, X}$, so it is open in $\Gamma$. By
\cref{conv:topology}~(1), its topology is the subspace topology.
```

**N3** (`defn:extremely-amenable`). Replace "cf.\ {\cite[Section~4]{KPT05}}" by
"cf.\ {\cite[Section~1]{KPT05}}".

**N4** (`eg:extremely-amenable`). Replace "with the open sets of \cref{conv:topology}~(1)," by
"with the open sets defined as in \cref{conv:topology}~(1),". Replace "So $Y$ is a non-empty
compact Hausdorff space." by:

```latex
The usual order of $\mathbb N$ is in $Y$. So $Y$ is a non-empty compact
Hausdorff space.
```

Replace "This is a continuous action." by:

```latex
This is a continuous action. Indeed, the value of $\pi \cdot L$ at
$(a, b)$ is the value of $L$ at $(\pi^{-1}(a), \pi^{-1}(b))$. This pair
does not change if we replace $\pi$ by an element of $\Gamma$ that
agrees with $\pi$ on $\{\pi^{-1}(a), \pi^{-1}(b)\}$.
```

**N5** (proof of `thm:kpt`). Replace "So the age of $\A$ is a Fra\"iss\'e order class in the sense
of \cite{KPT05}, and $\A$ is its Fra\"iss\'e limit. The Ramsey property of \cite[Section~3]{KPT05}
for this class is the property of \cref{defn:ramsey-class}." by:

```latex
Let $\mathcal K$ be the class of all finite structures that are
isomorphic to $\A|_B$ for a non-empty finite set $B \subseteq \A$. This
class is the age of $\A$ in the sense of \cite[Section~2]{KPT05}. It is
countable, it contains structures of every finite size, and $<$ is a
linear order in each of its members. By
\cite[Proposition~2.1]{KPT05}, it has the hereditary property, the
joint embedding property and the amalgamation property. So
$\mathcal K$ is a Fra\"iss\'e order class in the sense of
\cite[Definition~2.4 and Section~4]{KPT05}. By
\cite[Theorem~2.2]{KPT05}, $\A$ is its Fra\"iss\'e limit. The class
$\mathcal K$ has the Ramsey property of \cite[Section~3]{KPT05} if and
only if the age of $\A$ is a Ramsey class. Indeed, for finite sets
$B, C \subseteq \A$, the substructures of $\A|_C$ that are isomorphic
to $\A|_B$ are the structures $\A|_{B'}$ for the copies $B'$ of $\A|_B$
in $\A|_C$. In \cref{defn:ramsey-class}, the cases with $k = 1$, with
$B = \emptyset$ or $D = \emptyset$, or with no copy of $\A|_B$ in
$\A|_D$ hold with $C = D$.
```

**N6** (`lem:fixed-classes`, Step 2). Replace "So each of the conditions in (y1), (y2) and (y3)
holds on a closed subset of $\mathbb T^M$." by:

```latex
The addition of $\mathbb T$ is continuous, and the points of
$\mathbb T$ are closed. So each of the conditions in (y1), (y2) and
(y3) holds on a closed subset of $\mathbb T^M$.
```

**N7** (continuity in `lem:fixed-classes`, Step 3, and in `lem:twin-rule-exists`, Step 3). In
`lem:fixed-classes`, replace "The set of these $\pi'$ is an open set that contains $\pi$. On it,
the map is $(\pi', \chi) \mapsto \chi(\pi^{-1}(u))$, which is continuous." by:

```latex
The set $\Gamma_{\pi, D'}$ of these $\pi'$ is open, and it contains
$\pi$. On the open set $\Gamma_{\pi, D'} \times \mathbb T^M$, the map
is $(\pi', \chi) \mapsto \chi(\pi^{-1}(u))$, which is continuous.
```

In `lem:twin-rule-exists`, replace "The set of these $\sigma'$ is an open set that contains
$\sigma$, and the map $\tau' \mapsto \tau'(D_0)$ is continuous." by:

```latex
The set $\Gamma_{\sigma, D_0}$ of these $\sigma'$ is open, and it
contains $\sigma$. On the open set $\Gamma_{\sigma, D_0} \times Y$, the
map is $(\sigma', \tau') \mapsto \sigma(\tau'(D_0))$. It is continuous,
since the map $\tau' \mapsto \tau'(D_0)$ is continuous and
$\Omega_{D_0}$ is discrete.
```

(If N2 is not adopted, write "The set $\mathcal N$ of these ..." and use $\mathcal N$.)

**N8** (`lem:twin-rule-exists`, Step 1). After "These sets are subsets of $\A \setminus D$." add:

```latex
The set $\Omega_D$ is not empty, since $\A$ is infinite and $D$ is
finite.
```

**N9** (`eg:fixed-classes-fails`). Replace "Such points exist, since $\A_1$ is homogeneous." by:

```latex
Such points exist, since every finite set with a linear order and a
circular order is isomorphic to a finite substructure of $\A_1$ (cf.\
\cref{rmk:conj-false}).
```

**N10** (`eg:ramsey-main`, and a sentence for `eg:least-supports` (1)). In `eg:ramsey-main`,
replace "and $\Ord$ has least supports \cite[Corollary~9.5]{BKL14}." by "and $\Ord$ has least
supports (\cref{eg:least-supports}~(1) and \cite[Corollary~9.5]{BKL14})." At the end of
`eg:least-supports` (1), after the citation of BKL, add:

```latex
To see that the notion of \cite[Definition~4.11]{BKL14} gives the
notion of \cref{defn:least-supports}, let $\sim$ be an invariant
equivalence relation on an orbit $O$. The set of classes of $\sim$,
with the action $C \cdot \pi = \pi^{-1}(C)$, is a nominal set in the
sense of \cite[Definition~4.3]{BKL14}, by \cref{rmk:supports}~(1)
and~(2). A finite set supports a class in the sense of
\cite[Definition~4.3]{BKL14} if and only if it supports the class in
the sense of \cref{defn:least-supports}.
```

**N11** (`lem:support`, Step 1). Replace "\emph{Step 1: the relation.}" by
"\emph{Step 1: the relation} (cf.\ \cite[Section~1.3]{Eva26})."

**N12** (optional; a self-contained proof of [BPT13, Lemma 13]). If the author wants the note to
prove the claim on open subgroups, insert before `thm:kpt`:

```latex
\begin{lem}[{\cite[Lemma~13]{BPT13}}]\label{lem:open-subgroup}
  Let $G$ be an extremely amenable topological group, and let $H$ be an
  open subgroup of $G$, with the subspace topology. Then $H$ is
  extremely amenable.
\end{lem}

\begin{proof}
  The idea is as follows. We turn an action of $H$ into an action of
  $G$ on a larger compact space. A fixed point of $G$ gives a fixed
  point of $H$.

  Let $H$ act continuously on a non-empty compact Hausdorff space $Y$.
  Let $Z$ be the set of all functions $\xi \colon G \to Y$ such that
  \[
    \xi(g h) = h^{-1} \cdot \xi(g)
    \quad\text{for all } g \in G \text{ and } h \in H.
  \]

  \emph{Step 1: the space.} We give $Y^G$ the product topology. For
  fixed $g$ and $h$, the maps $\xi \mapsto \xi(g h)$ and
  $\xi \mapsto h^{-1} \cdot \xi(g)$ are continuous, and $Y$ is
  Hausdorff. So the condition for $g$ and $h$ holds on a closed set.
  Hence $Z$ is closed, and $Z$ is a compact Hausdorff space. We show
  that $Z$ is not empty. Choose an element $r_c$ of every left coset
  $c$ of $H$, and choose $y \in Y$. Every $g \in G$ is equal to
  $r_c h$ for exactly one coset $c$ and one $h \in H$. Let
  $\xi(r_c h) = h^{-1} \cdot y$. Then $\xi \in Z$.

  \emph{Step 2: the action.} For $g \in G$ and $\xi \in Z$, let
  $(g \cdot \xi)(k) = \xi(g^{-1} k)$ for every $k \in G$. Then
  $g \cdot \xi \in Z$, and this is an action of $G$ on $Z$. We show
  that it is continuous. It is enough to show that, for every
  $k \in G$, the map $(g, \xi) \mapsto \xi(g^{-1} k)$ is continuous.
  Let $g_0 \in G$. For $g \in G$, let
  $\eta(g) = k^{-1} g_0 g^{-1} k$. Then
  $g^{-1} k = g_0^{-1} k \, \eta(g)$. The map $\eta$ is continuous,
  and $\eta(g_0) = 1$. Since $H$ is open, the set $\mathcal N$ of all
  $g \in G$ with $\eta(g) \in H$ is an open set that contains $g_0$.
  For $g \in \mathcal N$ and $\xi \in Z$, we have
  $\xi(g^{-1} k) = \eta(g)^{-1} \cdot \xi(g_0^{-1} k)$. On the open
  set $\mathcal N \times Z$, this is a continuous function of
  $(g, \xi)$, since the action of $H$ on $Y$ is continuous.

  \emph{Step 3: a fixed point.} Since $G$ is extremely amenable, some
  $\xi \in Z$ satisfies $g \cdot \xi = \xi$ for every $g \in G$. Then
  $\xi(g^{-1}) = \xi(1)$ for every $g \in G$. So $\xi$ is constant. Let
  $y_0 = \xi(1)$. For every $h \in H$, we have
  $y_0 = \xi(h) = h^{-1} \cdot \xi(1) = h^{-1} \cdot y_0$. So $y_0$ is
  a fixed point of the action of $H$.
\end{proof}
```

Then the last sentence of the proof of `thm:kpt` becomes "By \cref{lem:open-subgroup}, the group
$\Aut(\A/X)$ is extremely amenable." I checked every line of this proof; Section 8, (B5), checks
the fixed point correspondence in a finite model.

---

## 10. Readability

- **R1** (`conv:topology` (1)). Name the basic open sets ($\Gamma_{\pi, D}$, see N2). The two
  continuity proofs (`lem:fixed-classes`, `lem:twin-rule-exists`) and `eg:extremely-amenable`
  then use one short phrase each (see N7).
- **R2** (`lem:fixed-classes`, Step 1). The subscript in $\psi_1$ has no meaning (there is no
  $\psi_2$). Write $\psi$.
- **R3** (proof of `thm:kpt`). Say which direction of KPT Theorem 4.8 is used: "By the
  implication from (ii) to (i) of \cite[Theorem~4.8]{KPT05}, the group $\Aut(\A)$ is extremely
  amenable."
- **R4** (`lem:fixed-classes` and `rmk:chap-ramsey`). Step 4 is the computation of the proof of
  [Eva26, Theorem 2.8] (an invariant character is constant on orbits). Write
  "cf.\ {\cite[Proposition~2.5 and Theorem~2.8]{Eva26}}" in the header of the lemma, and
  "Step~(3) follows the proofs of \cite[Proposition~2.5 and Theorem~2.8]{Eva26}" in the remark.
- **R5** (idea of the proof of `lem:fixed-classes`). One clause would connect the proof with
  Evans: "An additive function from $\Lin_\F Q$ to $\mathbb T$ is a character of the discrete
  group $\Lin_\F Q$ (cf.\ \cite[Section~2.2]{Eva26})."
