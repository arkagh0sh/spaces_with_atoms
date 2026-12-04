# 08. Referee check A-core of the draft Chapter 4 ("Ramsey structures with least supports")

**Object.** The draft Chapter 4 in
`/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/ch4-clean.tex`
(line numbers below refer to this file), inside the full note `experiment-clean.tex` of the same
directory (PDF pages 75 to 91). Chapter 4 statement numbers: `thm:kpt` = 4.5, `lem:fixed-classes` = 4.6,
`eg:fixed-classes-fails` = 4.7, `lem:support` = 4.8, `eg:support-fails` = 4.9, `thm:ramsey-main` = 4.18,
`eg:ramsey-main` = 4.19, `cor:ramsey-main` = 4.20, `rmk:ramsey-main` = 4.21.

**Scope (referee A-core).** `lem:fixed-classes`, `lem:support`, `thm:ramsey-main`, `cor:ramsey-main`,
`rmk:ramsey-main`, and the logical structure of the whole chapter: every reference from Chapter 4 to an
earlier statement, the use of each hypothesis, the match with `conj:ramsey`, and the claims of the remarks.
For the logical structure, I also read the proofs of the twin-rule lemmas (`lem:twin-rule-exists`,
`lem:twin-rule-pairs`, `lem:twin-rule-cogs`, `lem:generic-slice-replacement`) line by line, because the
main theorem depends on them. Other referees check these lemmas in more depth.

**Method.** I read every step against the exact statements of Chapters 1 to 3, the cited papers
(KPT05, Eva26, BKL14 in `scratchpad/dl`), and the reports `proof/02-gaps.md`, `proof/03-example-G2.md`,
`proof/04-refutation-nonfree.md`. I recomputed the examples in my scope. I ran two programs
(Section 10).

---

## 0. Verdicts

**Main result.** The proofs of `lem:fixed-classes`, `lem:support`, `thm:ramsey-main` and
`cor:ramsey-main` are correct. I also found no error in the chain of twin-rule lemmas that
`thm:ramsey-main` uses. Every use of an earlier statement matches its exact statement and hypotheses.
So, in my judgement, **the chapter proves `thm:ramsey-main` and `cor:ramsey-main` as stated.**
The errors that I found are in the explanatory text: two remarks (`rmk:chap-ramsey`, and items (2) and
(3) of `rmk:ramsey-main`) claim more than the chapter proves, one sentence of an example is false as
stated, and three examples (one of them in Chapter 3) allow a bad choice of a point. None of them affects
the theorem. Section 8 gives a repair for each. Item (4) of `rmk:ramsey-main` is misleading and uses a
term that the note does not define (readability item R7).

**Verdicts by statement.**

| Statement | Verdict | Note |
|---|---|---|
| `thm:kpt` (4.5, cited) | correct | KPT Theorem 4.8 and Eva26 Theorem 1.8 (= BPT13 Lemma 13) say what is used; the two Ramsey properties agree. One nit (N4). |
| `lem:fixed-classes` (4.6) | correct | Step 1 works for every field; Y is closed, non-empty and invariant; the action is continuous; the final computation is right. |
| `eg:fixed-classes-fails` (4.7) | correct | Recomputed. One nit (N1). |
| `lem:support` (4.8) | correct | The relation is well defined; (eq:support-class) is right; `defn:least-supports` covers the orbit of the tuple c; `rmk:supports` (1)-(3) are used correctly; z is outside h(S u T). |
| `eg:support-fails` (4.9) | correct | Recomputed. |
| `thm:ramsey-main` (4.18) | correct | K is a group; the induction is on m, for all finite parameter sets at once, and is well founded; Step 2 gives exactly the hypothesis of `lem:support`; the coefficients of a balanced vector sum to 0 for m >= 1. |
| `cor:ramsey-main` (4.20) | correct | `prop:reconstruction` needs only the case S = empty. The conclusion is exactly the conclusion of `conj:ramsey`; the hypothesis on least supports is stronger (all lengths), and the text says so. |
| `rmk:ramsey-main` (4.21) | correct after repair | (1) correct, awkward. (2) **E2**: "Step 4 fails for A_1" is not what `eg:fixed-classes-fails` shows. (3) **E3**: the claim on the structures of `tab:list` is not accurate. (4) readability **R7**: "do not use least supports for long tuples" is misleading, and "normal form" is not defined in the note. |
| `rmk:chap-ramsey` (4.1) | correct after repair | **E1**: the same imprecision as E2 for both counterexamples; "normal form" is not defined. |
| `eg:twin-rule-graph` (4.12), last sentence | correct after repair | **E4**: "a twin rule always exists if Aut(A/S u {z}) is extremely amenable" is false as stated; it omits the hypothesis of no algebraicity. |
| `eg:ramsey-main` (4.19) | correct after repair | **E5**: the choice of b_1, b_2 must avoid D. |
| `eg:generic-slice-replacement` (4.17) | correct after repair | **E5**: the choice of c' must avoid D; **N3**: the last sentence is wrong for the largest atom. |
| twin-rule lemmas 4.13 to 4.16 | correct (checked for the logical structure) | Section 5.2. |
| `eg:extremely-amenable` (4.4) | correct | One nit (N5). |

**Errors** (all minor: they are in remarks or examples, not in a statement or a proof that the theorem
uses; each one has a repair in Section 8):

- **E1** (`rmk:chap-ramsey`, lines 34-37). "`eg:fixed-classes-fails` shows that Step (3) fails without the
  Ramsey property. `eg:support-fails` shows that Step (2) fails without least supports." The examples show
  that the conclusions of `lem:fixed-classes` and of `lem:support` fail, for a subspace U = W and for a
  group K that are not the ones of the proof. Also "normal form" is used without a definition.
- **E2** (`rmk:ramsey-main` (2)). "By `eg:fixed-classes-fails`, Step 4 fails for the structure A_1." Step 4
  applies `lem:fixed-classes` to a balanced vector and U = Cog_F(Q). The example uses U = W and a vector
  that is not balanced. The claim as written is not proved.
- **E3** (`rmk:ramsey-main` (3)). "For the other structures of `tab:list` and of `chap:proofs`, this note
  proves least supports up to length 1 only." For most structures of `tab:list` the note proves nothing on
  least supports; some of them do not have least supports up to length 1 (`eg:least-supports` (2),
  `rmk:counterexample-general`); many of them have no linear order.
- **E4** (`eg:twin-rule-graph`, last sentence). Without no algebraicity, a twin rule need not exist,
  although Aut(A/S u {z}) is extremely amenable. Counterexample: the structure `paired` of the crate
  (Section 7.6).
- **E5** (`eg:ramsey-main`, `eg:generic-slice-replacement` (1), and, already in Chapter 3,
  `eg:duo-orbit`). "Choose b > a such that no element of D lies between a and b" allows b in D (the next
  element of D). Then the claimed switch does not exist. The point must be chosen outside D.

**Gaps.** None in my scope.

**Readability.** R1 to R7 (Section 9). The most important one is R7: `rmk:ramsey-main` (4) says that the
proofs of `chap:proofs` "do not use least supports for long tuples", but they do not assume least supports
at all; and "normal form" (also in `rmk:chap-ramsey`) is not defined in the note.

**Nits.** N1 (existence in `eg:fixed-classes-fails` comes from the age, not from homogeneity),
N2 (the axiom of choice in Step 1 of `lem:fixed-classes`), N3 (last sentence of
`eg:generic-slice-replacement`), N4 (KPT classes are closed under isomorphism), N5 (`conv:topology` (1) is
stated for subgroups of Aut(A), and Aut(Eq) is not one). Details in Section 9.

**Global checks** (Section 6).

- Each hypothesis of `thm:ramsey-main` is used: the Ramsey property in Steps 2 and 4 (through `thm:kpt`),
  no algebraicity in Step 2 (through `lem:twin-rule-exists`, Step 2 of its proof), least supports in Step 3
  (through `lem:support`, for tuples of length abs(S) + abs(T)).
- The argument does not prove anything known to be false. **New observation:** the structure A_1 of
  `rmk:conj-false` has least supports for tuples of every length, not only up to length 2 (Lemma 6.2
  below, with a complete proof and a computer test). It has no algebraicity, and the conclusion fails for
  d = 2. So A_1 satisfies every hypothesis of `cor:ramsey-main` except the Ramsey property. This shows that
  the Ramsey hypothesis cannot be dropped, and it is consistent with the proof: the Ramsey property is
  used in Step 4, and the conclusion of `lem:fixed-classes` fails for A_1. I suggest adding this to
  `rmk:ramsey-main` (2) (Section 8, optional addition O1).
- The least supports hypothesis cannot be dropped either: Q x Q with the lexicographic order and the
  equivalence relation "same first coordinate" is a Ramsey structure with no algebraicity
  (KPT05, Corollary 6.8; `proof/02-gaps.md`, Section 5.4), it does not have least supports up to length 1, and the conclusion
  fails for d = 1 (`cor:degree-one`).

---

## 1. `lem:fixed-classes` (Lemma 4.6)

**Statement.** X finite, Aut(A/X) extremely amenable, Q an X-orbit of length m, U an X-equivariant
subspace of Lin_F Q, v in Lin_F Q with coefficient sum 0 and pi(v) - v in U for every pi in Aut(A/X).
Then v is in U.

**Step 1 (one function), for every field.** Since v is not in U, a linear f: M -> F with f(U) = 0 and
f(v) = 1 exists (M has the countable basis Q, so this needs no choice).

- P = F_p (F finite, or infinite of characteristic p): psi_1(k * 1) = k/p + Z is well defined, since
  k * 1 = k' * 1 implies that p divides k - k'. It is additive, and psi_1(1) = 1/p is not 0.
- P isomorphic to Q (characteristic 0): psi_1(q) = q/2 + Z is additive, and psi_1(1) = 1/2 is not 0.
  (The map q -> q + Z would not do, since it sends 1 to 0. The text chooses q/2 correctly.)
- g: F -> P, P-linear with g(1) = 1, exists: extend {1} to a basis of F over P. For infinite F (for
  example F = R) this uses the axiom of choice (N2). For finite F, a finite basis suffices.

chi_0 = psi_1 o g o f is additive, vanishes on U, and chi_0(v) = psi_1(1) = theta, which is not 0.
Correct for every field.

**Step 2 (the space).** T^M is compact Hausdorff (Tychonoff). For fixed u, u', the set where
chi(u + u') = chi(u) + chi(u') is the preimage of the diagonal of T x T under a continuous map; it is
closed since T is Hausdorff and addition is continuous (`conv:topology` (2)). The conditions (y2) and (y3)
are closed since points of T are closed. So Y is closed, compact Hausdorff, and non-empty (chi_0 is in Y).
Correct.

**Step 3 (the action and the invariance of Y).** (pi . chi)(u) = chi(pi^{-1}(u)) is an action:
((pi pi') . chi)(u) = chi(pi'^{-1} pi^{-1} u) = (pi . (pi' . chi))(u). Note that pi^{-1}(u) is in M,
since pi^{-1} maps Q onto Q (`conv:parameters` (3)).
(y1) holds for pi . chi since u -> pi^{-1}(u) is linear. (y2) holds since pi^{-1} is in Aut(A/X) and U is
X-equivariant. (y3): the hypothesis applied to pi^{-1} gives pi^{-1}(v) - v in U, so
(pi . chi)(v) = chi(v) + chi(pi^{-1}(v) - v) = theta + 0. Correct; this is the only place where the
hypothesis "pi(v) - v in U" is used, and it is used for pi^{-1}.
Continuity: for pi' that agrees with pi on D' = pi^{-1}(D), we get pi'^{-1}(d) = pi^{-1}(d) for every d
in D, since pi'(pi^{-1}(d)) = d. So pi'^{-1}(u) = pi^{-1}(u). The set of these pi' is open in the sense of
`conv:topology` (1) (it is the same set for each of its elements). On this open set times T^M, the map is
chi -> chi(pi^{-1}(u)), which is continuous. A map into a product is continuous if every coordinate is
continuous, and a map that is continuous on each set of an open cover is continuous. The restriction to
Gamma x Y is continuous. Correct.

**Step 4 (the fixed point).** The fixed point satisfies chi(pi(u)) = chi(u). Since Q is one Gamma-orbit,
chi(lambda . a) = chi(lambda . a_0), because pi(lambda . a) = lambda . pi(a). With (y1), chi(v) =
chi((sum of the coefficients) . a_0) = chi(0) = 0, which contradicts (y3). Correct.

**Use of the hypotheses.** Extreme amenability (Step 4), X-equivariance of U (Step 3, (y2)), the
hypothesis on pi(v) - v (Step 3, (y3)), the sum condition (Step 4), and the transitivity of Gamma on Q
(Step 4). The sum condition is necessary: for Q = binom(Ord, 1) and U the vectors with sum 0, every v
satisfies the second hypothesis.

The lemma is a variant of Eva26, Proposition 2.5 (I checked the text): there, u is fixed by G_(S); here, v
is fixed modulo U. The proof is the same. The citation "cf." is appropriate.

## 2. `lem:support` (Lemma 4.8)

**(a) Well defined.** If rho(c) = pi(c) and rho'(c) = pi'(c), then rho^{-1} pi and pi'^{-1} rho' fix every
entry of c, so they lie in Aut(A/S u T), which K contains. The identity
rho^{-1} rho' = (rho^{-1} pi)(pi^{-1} pi')(pi'^{-1} rho') then shows that rho^{-1} rho' is in K if and only
if pi^{-1} pi' is in K. Every element of O has the form pi(c). Reflexivity, symmetry and transitivity come
from the group axioms of K. Invariance in the sense of `defn:least-supports` (1):
(sigma pi)^{-1}(sigma pi') = pi^{-1} pi'. Correct.

**(b) (eq:support-class).** pi(c) ~ c = id(c) if and only if pi^{-1} is in K, if and only if pi is in K.
By `rmk:supports` (1), pi(C) is the class of pi(c), so pi(C) = C if and only if pi(c) is in C. Correct.

**(c) Least supports apply.** `defn:least-supports` speaks of "every orbit O of a tuple in A^m" for every
m, with no condition on the tuple. So it covers the orbit of c, a tuple of length n = |S u T| with distinct
entries in any order. The hypothesis "A has least supports" (all lengths) is needed, since n is not
bounded. Correct. Note that the trick of the proof is to put S into the tuple: least supports are
defined with Aut(A)-orbits, and relative statements over S are encoded in this way.

**(d) `rmk:supports`.** (2): the entries of c form S u T, which supports C, so the least support Y is a
subset of S u T. (3) with pi = h: h(S u T) supports h(C) = C, so Y is a subset of h(S u T). Both uses
match the exact statements.

**(e) z is not in h(S u T).** The preimage candidates are the elements of S u T: z itself goes to
h(z), which is not z, and every other c goes to c, which is not z. Correct.

**(f) Degenerate cases.** T empty: the hypothesis is empty and the claim is trivial (Step 3 gives Y a
subset of S). S and T empty: n = 0, O = {()}, C = {()}, Y = empty set. Correct. The hypothesis
"T is a subset of A minus S" is not needed (if z were in S, the proof would still give the claim), but it
is harmless.

The lemma is the direction "least supports implies the intersection property" of BKL14, Fact 9.2 and
Theorem 9.3 (H = K, C = S u T and D = h(S u T), applied once for every z). A "cf." to this place would help
the reader (R6 in Section 9).

## 3. `thm:ramsey-main` (Theorem 4.18)

**K is a group.** It is a subset of Aut(A/S). The identities
pi pi'(v) - v = pi(pi'(v) - v) + (pi(v) - v) and pi^{-1}(v) - v = -pi^{-1}(pi(v) - v) are correct, and
`lem:cogs` (last claim) gives the S-equivariance of Cog_F(Q). So K is a subgroup of Aut(A/S), hence of
Aut(A), as `lem:support` requires. If pi fixes S u T, then pi fixes every tuple with a non-zero
coefficient, so pi(v) = v. Correct.

**The induction.** The statement P(m) is: for every finite X and every X-orbit Theta of length m,
BLin_F(Theta) = Cog_F(Theta). P(1) needs no induction hypothesis (the case m = 1 of
`lem:generic-slice-replacement` needs none). For m >= 2, P(m - 1) is used for the finite set X = S u {z}. The
induction is on m only, and it quantifies over all finite parameter sets at once, so it is well founded.
The cogs in P(m - 1) for X = S u {z} are those of duo orbits with respect to S u {z}; this is exactly what
`lem:generic-slice-replacement` requires. Correct.

**Step 2 gives what `lem:support` needs.** `lem:generic-slice-replacement` gives h in Aut(A/S) with
h(z) not z, h fixing T minus {z}, and h(v) - v in Cog_F(Q). So h is in K, and h fixes every point of
(S u T) minus {z}. Together with Step 1 (K contains Aut(A/S u T)) and "T is a finite subset of A minus S"
(atoms are entries of tuples of Q, which avoid S), all hypotheses of `lem:support` hold. Correct.

**Step 3.** `lem:support` gives K containing Aut(A/S); with K a subset of Aut(A/S), K = Aut(A/S). Correct.

**Step 4: the coefficients sum to 0.** For m >= 1, Inj(0, m) consists of the empty function iota,
Q o iota = {()}, and v_iota() is the sum of all coefficients. `lem:projections` (3) (m' = 0 < m) gives
v_iota = 0. Correct. Then `lem:fixed-classes` with X = S and U = Cog_F(Q) applies: Aut(A/S) is extremely
amenable (`thm:kpt`), Q is an S-orbit, U is S-equivariant (`lem:cogs`), the sum is 0, and Step 3 gives the
second hypothesis. Correct.

**Degenerate cases.** v = 0: T is empty, K = Aut(A/S), and the conclusion is trivial. An atom with several
positions: handled inside `lem:generic-slice-replacement` (one position per tuple; the same z' for all
positions). Correct.

## 4. `cor:ramsey-main` (Corollary 4.20) and `conj:ramsey`

- `prop:reconstruction` assumes BLin_F(Q) = Cog_F(Q) for m in {1, ..., d} and every orbit Q of a tuple in
  binom(A, m), with S = empty and F-valued vectors. It uses `lem:coefficient-spaces` (no extra
  hypothesis), `lem:balanced-local`, `lem:lifting`, `lem:extraction` (no extra hypothesis; the duo orbits
  come from the decomposition). It assumes neither no algebraicity nor least supports. For S = empty,
  the S-orbits of length m are exactly the orbits of tuples in binom(A, m) (`conv:parameters` (3)), and
  BLin and Cog agree with those of `sec:criterion`. So the case S = empty of `thm:ramsey-main` is exactly
  what is needed. The case d = 0 is covered (empty hypothesis; case (i) of the proof of
  `prop:reconstruction`).
- The conclusion "W = W-hat for every equivariant W in Lin_F binom(A, d)" is exactly the conclusion of
  `conj:ramsey` (`conv:local-coefficients` (3)).
- The hypotheses differ: `cor:ramsey-main` assumes least supports for all lengths, `conj:ramsey` up to
  length d only. So `cor:ramsey-main` proves the conclusion of `conj:ramsey` for the structures with least
  supports for all lengths; it does not prove `conj:ramsey`. `rmk:chap-ramsey`, `cor:ramsey-main` and
  `rmk:conj-ramsey` (3) say this correctly.

## 5. Dependencies and the logical structure of the chapter

### 5.1 References from Chapter 4 to earlier statements

| Label | Where used | What is used | Exact statement says it? |
|---|---|---|---|
| `conv:parameters` | `conv:topology`, everywhere | A homogeneous, countable, finite language, linear order; Aut(A/S); S-orbits avoid S and are increasing; atoms; mixed tuples; delta_j | yes |
| `defn:balanced` (implicit) | 4.16, 4.18 | BLin for S-orbits, m >= 1 | yes |
| `lem:projections` (3) | 4.18 Step 4 | v_iota = 0 for iota in Inj(0, m) | yes (m >= 1, m' = 0 < m) |
| `defn:switch`, (sw1)-(sw3) | 4.15 (b) | definition of a switch | yes |
| `lem:switch` (2) | 4.15 (b) | b''_j distinct and outside D' | yes |
| `defn:duo-orbit` (implicit) | 4.15 (b) | switch over D' with (a, b'') in Delta, w.r.t. S u {z} | yes; D' contains S u {z} u a |
| `lem:duo-orbit-one-pair` | 4.15, 4.17, 4.19, via `defn:twin-pair` in 4.14 | switch condition at one pair suffices | yes (a-hat, b-hat in Q checked in 4.15 (a)) |
| `lem:cogs` | 4.18 Steps 1 and 4 | Cog is S-equivariant and a subspace of BLin | yes |
| `defn:twin-pair` | 4.14, 4.16 (m = 1) | twin pair, and its characterisation | yes |
| `defn:slice`, `lem:slice` (1), (3) | 4.15 (a), 4.16 | Theta is an (S u {z})-orbit of length m - 1; I_z bijection onto the tuples with z at position i; slices of balanced vectors are balanced (m >= 2) | yes; "z is not an entry of b" follows from (1), since Theta avoids S u {z} |
| `lem:finitely-many-orbits` | 4.13 Step 1 | Omega_D finite (k = 1, X = D) | yes |
| `prop:reconstruction` | 4.20 | Section 4 above | yes |
| `defn:least-supports` | 4.8 | classes of invariant relations on orbits of tuples of any length | yes |
| `rmk:supports` (1), (2), (3) | 4.8 | Section 2 above | yes |
| `defn:no-algebraicity` (implicit) | 4.13 Step 2 | infinite orbit of z over D* minus {z} | yes |
| `defn:ramsey-class` | 4.5, 4.18, 4.20 | Ramsey property of the age | yes; it agrees with KPT, Section 3 (substructures = copies; trivial cases B not embeddable, k = 1) |
| `conj:ramsey` | 4.1, 4.20, 4.21 | Section 4 above | yes |
| `lem:binary`, `lem:extension` (1), `defn:pair-types` | 4.12 | extension of type-preserving maps; one-point embedding | yes |
| examples and remarks (`eg:balanced` (2), `eg:slice`, `eg:duo-orbit`, `eg:least-supports` (2), `eg:counterexample`, `eg:no-algebraicity`, `eg:ramsey-class`, `rmk:conj-false`, `rmk:four-structures`, `tab:list`) | examples of Chapter 4 | data of examples | yes, except E3 and E5 |

### 5.2 The chain of lemmas

The dependency graph has no cycle:
`thm:kpt` (KPT 4.8, BPT13 Lemma 13); `lem:fixed-classes`; `lem:support`;
`lem:twin-rule-exists` (no algebraicity, extreme amenability, `lem:finitely-many-orbits`);
`lem:twin-rule-pairs`; `lem:twin-rule-cogs` (only the twin rule, `lem:slice`, `lem:switch`,
`lem:duo-orbit-one-pair`); `lem:generic-slice-replacement` (the three before);
`thm:ramsey-main` (all); `cor:ramsey-main` (`thm:ramsey-main`, `prop:reconstruction`).

I checked the four twin-rule lemmas line by line and found no error. The points that matter for the
main theorem:

- `lem:twin-rule-exists`: (t2) at D and (t3) at (D, D') depend on one or two coordinates of the product
  of finite discrete spaces, so Y_0 is closed; the finite intersection property holds with
  z* = pi*(z) outside D* (this is the only use of no algebraicity in the chapter); the action
  (sigma . tau)(D) = sigma(tau(sigma^{-1} D)) is well defined, preserves (t2) and (t3), and is continuous
  (for sigma' that agrees with sigma on D_0 = sigma^{-1}(D), sigma^{-1} sigma' fixes D_0 and so preserves
  every element of Omega_{D_0}); a fixed point gives (t4).
- `lem:twin-rule-pairs`: (t3) puts z' and z'' into tau(S u {z}), and (t1) gives rho fixing S u {z} with
  rho(z'') = z'.
- `lem:twin-rule-cogs` (b): D_1 and D_2 contain S u {z}, are subsets of D'', and pi''_j(D_2) = D_1 by
  (sw1)-(sw3); (t4) and (t1) give kappa_j; kappa_j pi''_j fixes D' minus {a_j}, the points b''_k (k not
  j) and z'', and maps a_j to b''_j. (c): g(D'') contains D_3, and kappa g maps (a-hat, b-hat'') to
  (a-hat, b-hat). The cog formula follows from K' = delta_i^{-1}(K).
- `lem:generic-slice-replacement`: the same z' (from tau(D_0), with D_0 containing all entries of all
  decompositions) works for all positions i in J and all cogs. Every tuple with a non-zero coefficient
  contains z at most once, so h(v) - v = sum over i in J of (I^i_{z'}(w_i) - I^i_z(w_i)). For m = 1,
  h(v) - v = -v(z) cog(z, z').

### 5.3 Step numbering

`rmk:chap-ramsey` describes three steps, and the proof of `thm:ramsey-main` has four (Step (1) of the
remark is Step 2 of the proof, Step (2) is Steps 1 and 3, Step (3) is Step 4). The proof says "It follows
the three steps of `rmk:chap-ramsey`", and `rmk:ramsey-main` (2) uses the numbers of the proof. This is
not an error, but it can confuse (R2 in Section 9).

## 6. Global checks

### 6.1 Where each hypothesis is used

| Hypothesis | Where | Through |
|---|---|---|
| age is a Ramsey class | Step 2 (twin rule for z) and Step 4 (fixed point) | `thm:kpt` for X = S u {z} and X = S |
| no algebraicity | Step 2 | `lem:generic-slice-replacement` -> `lem:twin-rule-exists`, Step 2 (z* outside D*) |
| least supports | Step 3 | `lem:support`, orbit of a tuple of length abs(S) + abs(T) |
| homogeneous, countable, finite language | everywhere | `lem:finitely-many-orbits` (Omega_D finite), `prop:reconstruction`, KPT (Fraisse limit) |
| linear order | everywhere | binom(A, m); KPT Theorem 4.8 needs an order class |

`rmk:ramsey-main` (2) says correctly that the Ramsey property is used at two places.

### 6.2 The structure A_1 has least supports for all lengths

`rmk:conj-false` states that A_1 has least supports up to length 2. In fact it has least supports for
every length. This is not used by the chapter, but it shows that the Ramsey hypothesis of
`cor:ramsey-main` is necessary.

**Lemma 6.2.** The structure A_1 = (A, R, <) of `rmk:conj-false` has least supports.

*Proof.* We write G_X = Aut(A_1/X) for a finite set X. The proof shows that two supports of a class
meet in a support.

*Step 1: one point.* Let E be a finite set, let c, d be distinct points outside E, and let pi be in
G_E. We show that there are theta in G_{E u {d}} and sigma in G_{E u {c}} with sigma(theta(c)) = pi(c).
Let e = pi(c). If e = c, take theta = sigma = id. Otherwise, let F = E u {c, d, e}, and let * be a new
element. It is enough to find a linear order <' and a circular order R' on F u {*}, extending the
relations of A_1 on F, such that:
(alpha) the map that fixes E u {d} and sends c to * is an isomorphism, and
(beta) the map that fixes E u {c} and sends * to e is an isomorphism.
Indeed, every finite set with a linear order and a circular order is isomorphic to a finite substructure
of A_1 (`rmk:conj-false`). By `lem:extension` (1), some embedding h of this structure into A_1 fixes F.
Let c' = h(*). Then c' is not in F, and by homogeneity the two maps with c' in place of * extend to theta
and sigma.

The linear order. (alpha) and (beta) require: for x in E u {d}, x <' * if and only if x < c; for x in
E u {c}, x <' * if and only if x < e. For x in E the two requirements agree, since pi fixes x, maps c to e
and preserves <. Let L be the set of the points required below *, and H the set of the points required
above *. Every element of L is below every element of H: for x, y in E this holds since c (or e) lies
between them; if d is in L and c is in H, then d < c; if c is in L and d is in H, then c < d; if x in E is
in L and d (or c) is in H, then x < c < d (or x < c); if d (or c) is in L and y in E is in H, then
d < c < y (or c < y). So we can put * directly above the largest element of L (or at the bottom if L is
empty).

The circular order. If E is empty, then (alpha) and (beta) say nothing about R', since R holds only for
triples of distinct elements; put * anywhere on the circle. If E is not empty, choose x_0 in E. A circular
order on a finite set Z with x_0 in Z is C_N for the linear order N that starts with x_0, and the
remaining part M of N is given by: y M y' if and only if (x_0, y, y') is in the circular order. A
bijection that fixes x_0 preserves the circular order if and only if it preserves M. The automorphism pi
fixes x_0, so it preserves M. So the argument for the linear order, applied to M on F minus {x_0}, gives
M' on (F minus {x_0}) u {*}, and R' is the circular order of "x_0, then M'".

The two orders are independent, so (F u {*}, <', R') is a finite set with a linear order and a circular
order, and (alpha), (beta) hold.

*Step 2: two supports.* Let H be a subgroup of Aut(A_1), and let X, X' be finite sets with G_X and
G_{X'} contained in H. We show that G_{X n X'} is contained in H, by induction on abs(X u X'). If one
set contains the other, this is clear. Otherwise, choose c in X minus X' and d in X' minus X, and let
E = (X u X') minus {c, d}. Then G_{E u {c}} is in G_X, and G_{E u {d}} is in G_{X'}. Let pi be in G_E,
and let theta, sigma be as in Step 1. Then sigma theta is in H, and (sigma theta)^{-1} pi fixes E u {c},
so it is in H. Hence pi is in H, and G_E is in H. The set X u E = (X u X') minus {d} is smaller, so by
induction G_{X n E} = G_{X minus {c}} is in H. The set (X minus {c}) u X' is smaller, so by induction
G_{(X minus {c}) n X'} = G_{X n X'} is in H.

*Step 3: least supports.* Let C be a class of an invariant equivalence relation on an orbit, and let H be
the set of all pi with pi(C) = C. A finite set X supports C if and only if G_X is in H. The entries of a
tuple of C support C (`rmk:supports` (2)). Let Y be a support with the least number of elements. For every
finite support X, Step 2 shows that X n Y supports C, so X n Y = Y. Hence Y is a least support. QED

Steps 2 and 3 are the proof of BKL14, Theorem 9.3 ((1) implies (2)) in the language of the note; Step 1
is the condition (1) of that theorem for A_1.

**Computations** (Section 10). (i) The program `checkA_circular_onepoint` tests the property of Step 1 by
brute force for abs(E) <= 3 (all 18 982 configurations; it holds in all of them), with a negative control
(a linear order with an independent equivalence relation, where the property must fail; for abs(E) = 0
the program finds exactly the 36 failures that a hand count predicts). (ii) The existing program
`refute_hidden_classes primitive circular 3` confirms that A_1 has only coordinate equivalences up to
length 3, which agrees with Lemma 6.2 by `lem:least-supports-coordinates`.

**Consequence.** A_1 has no algebraicity and least supports for all lengths, its age is not a Ramsey class
(`eg:ramsey-class` (2)), and the conclusion of `conj:ramsey` fails for A_1 and d = 2 (`rmk:conj-false`).
So `cor:ramsey-main` is false without the Ramsey hypothesis. The proof of `thm:ramsey-main` is consistent
with this: Step 4 needs that Aut(A_1/S) is extremely amenable, which fails for S = empty
(`eg:fixed-classes-fails`).

### 6.3 Other structures

- Q x Q with the lexicographic order and the equivalence relation "same first coordinate": Ramsey
  (KPT05, Corollary 6.8: the convexly ordered finite equivalence relations), no algebraicity, no least supports up to length 1; the
  conclusion fails for d = 1 by `cor:degree-one`. Consistent: the proof uses least supports in Step 3.
  `eg:support-fails` gives the same kind of failure for the dense classes of `tab:list`.
- The structure `paired` of the crate (Q x {0, 1}): Ramsey, but with algebraicity; it has no least
  supports either (if d is the partner of c, then G_{E u {c}} = G_{E u {d}}, so the condition of
  Step 1 of Lemma 6.2 fails). So it does not show that no algebraicity is necessary. Under the Ramsey
  property, an algebraic point over a finite set X is fixed by G_X (an extremely amenable group has a
  fixed point on a finite orbit), and with least supports it is then fixed by all of Aut(A). So no
  algebraicity is probably not needed in this form; I did not pursue this.
- A_2, A_3, A_4 (`proof/04-refutation-nonfree.md`, `proof/02-gaps.md`, Section 10.6) are not Ramsey
  structures by `proof/02-gaps.md`, Section 7 (not checked by me; this is the claim of
  `rmk:conj-ramsey` (1)). If one of them were a Ramsey structure with least supports for all lengths, it
  would contradict `cor:ramsey-main`. Since I found no error in the proof, the claim of
  `rmk:conj-ramsey` (1) is supported, for those of A_2, A_3, A_4 that have least supports for all
  lengths.

## 7. Remarks and examples in scope

### 7.1 `rmk:chap-ramsey` (4.1)

The outline is correct. Errors E1 (two imprecise sentences and the undefined term "normal form").
"Step (1) develops an idea of `proof/03-example-G2.md`": correct (twin types, Lemma 2.2 and
Theorem 2.4 there). "Step (3) follows the proof of Eva26, Proposition 2.5": correct.

### 7.2 `eg:fixed-classes-fails` (4.7), recomputed

- R holds only for triples of distinct elements, so binom(A_1, 2) is one orbit. Correct.
- t(a, b, c) = (b, c) - (a, c) + (a, b): coefficient sum 1; row sums at a, b, c are 0, 1, 0, and column
  sums are 0, 1, 0, so t is in D. Correct.
- For L: p, c', b', a', none of (a', b', c'), (p, b', c'), (p, a', c'), (p, a', b') is in C_L (checked each
  of the three cyclic patterns). So phi(t(a', b', c')) = 0, and (a', b', c') is not in R. Correct.
- phi(v) = 1 - 0 = 1 needs one apex below all atoms of v; this is the independence of the apex. Correct.
- phi(pi(v)) = phi(v), since pi preserves R and maps an apex of v to an apex of pi(v). So pi(v) - v is in
  W. Correct.
- The vector v is not balanced (its row-sum projection is b - b'), and U = W is not Cog_F(Q). This is why
  E2 is an error.
- Nit N1: the points p < a' < b' < c' exist because the finite structure is in the age of A_1
  (`rmk:conj-false`), not "since A_1 is homogeneous".

### 7.3 `eg:support-fails` (4.9), recomputed

K (the stabiliser of the class C) is a subgroup and contains Aut(A/T). The maps a -> a', b -> b with
a' in C, a' < b, a' not a, preserve E and <, so they extend; h(C) is the class of h(b) = b. The
same holds for b. For c outside C (n >= 2), some pi maps a to c, and pi(C) is the class of c. Correct.

### 7.4 `eg:ramsey-main` (4.19)

The direct computation is right: the orbit of ((1, 3), (2, 4)) is a_1 < b_1 < a_2 < b_2, and
cog((1, 3), (2, 4)) = (1, 3) - (2, 3) - (1, 4) + (2, 4) = v. Error E5: if D = {1, 3} and b_1 = 3, then no
element of D lies strictly between 1 and b_1, but (b_1, b_2) is not a switch. The points must be outside
D. The citation BKL14, Corollary 9.5 ("the total order symmetry admits least supports") is correct, and
the notion of BKL14, Definition 4.11 implies `defn:least-supports` (a class C is an element of the nominal
set O/~, supported by the entries of any of its tuples). `eg:least-supports` (1) cites BKL14,
Example 4.12 for the same fact; both places are correct.

### 7.5 `rmk:ramsey-main` (4.21)

(1) Correct. The proof applies `lem:support` to a tuple of length abs(S) + abs(T), which is not bounded.
The words "a tuple whose entries are the atoms of a balanced vector" omit the points of S. The first two
sentences are awkward (R3).
(2) E2. A remark on the literal claim: by Lemma 6.2, A_1 has least supports for all lengths. If
Aut(A_1/X) is extremely amenable for every non-empty finite X, then Steps 1 to 3 of the proof of
`thm:ramsey-main` work for A_1 and S = empty (Step 2 and the induction use only non-empty parameter
sets S u {z}), so every balanced vector v of binom(A_1, 2) satisfies pi(v) - v in Cog_F(Q) for every pi.
Then Step 4 fails literally for the odd square of `proof/04-refutation-nonfree.md`, which is balanced and
not in Cog_F(Q). I did not check whether Aut(A_1/X) is extremely amenable for non-empty X. The note
should claim only what `eg:fixed-classes-fails` shows.
(3) E3. The first sentence is correct (`cor:ramsey-main` gives YBK26, Theorem 8.14 again for Ord).
(4) Readability R7. `rmk:four-structures` (1) lists what the proofs of `chap:proofs` use: no algebraicity, binary
relations, twin extensions and explicit one-point extensions; all three proofs use `lem:merging`. They do
not assume least supports at all.

### 7.6 `eg:twin-rule-graph` (4.12), last sentence (E4)

The structure `paired`: A = Q x {0, 1} with the lexicographic order, the relation "same first coordinate"
and the unary relation "second coordinate 0". It is homogeneous (a partial isomorphism induces an
order-preserving map of first coordinates). Aut(A) acts as Aut(Q, <) on the first coordinates, so
Aut(A/X) is extremely amenable for every finite X. Let S = {(q, 0)} and z = (q, 1). Every automorphism that
fixes (q, 0) fixes q, hence z. So (t2) fails for every non-empty tau(D), and (t1) requires tau(D) to be
non-empty. Hence there is no twin rule for z over S. The sentence needs "if A has no algebraicity and".
`lem:twin-rule-exists` itself states this hypothesis.

### 7.7 Other examples (outside my core scope, checked briefly)

- `eg:extremely-amenable`: correct; nit N5.
- `eg:twin-rule`: correct.
- `eg:generic-slice-replacement` with `fig:twin-rule`: the computations are correct
  (h(v) - v = -cog((1, 3), (2, 7/2))); E5 in item (1); N3 in the last sentence (for the atom 4 there is no
  next atom; tau(D_0) is the set of all y > 4).

## 8. Repairs (exact replacement text)

Every repair below restores the text; none is needed for the theorem.

**E1** (`rmk:chap-ramsey`, lines 34-37). Replace

```latex
  \Cref{eg:fixed-classes-fails} shows that Step~(3) fails without the
  Ramsey property. \Cref{eg:support-fails} shows that Step~(2) fails
  without least supports. The proof needs no normal form and no
  merging (cf.\ \cref{lem:merging}).
```

by

```latex
  \Cref{eg:fixed-classes-fails} shows that the conclusion of
  \cref{lem:fixed-classes}, which Step~(3) uses, fails for a structure
  whose age is not a Ramsey class. \Cref{eg:support-fails} shows that
  the conclusion of \cref{lem:support}, which Step~(2) uses, fails for a
  structure without least supports. The proof needs no explicit
  one-point extensions and no merging (cf.\
  \cref{rmk:four-structures}~(1) and \cref{lem:merging}).
```

**E2** (`rmk:ramsey-main` (2), last sentence). Replace

```latex
    $\Aut(\A/S)$ is extremely amenable. By
    \cref{eg:fixed-classes-fails}, Step~4 fails for the structure
    $\A_1$ of \cref{rmk:conj-false}.
```

by

```latex
    $\Aut(\A/S)$ is extremely amenable. By
    \cref{eg:fixed-classes-fails}, the conclusion of
    \cref{lem:fixed-classes}, which Step~4 uses, fails for the
    structure $\A_1$ of \cref{rmk:conj-false} and $X = \emptyset$.
```

**O1** (optional addition after E2, if Lemma 6.2 is added to the note, for example after
`rmk:conj-false` or in Chapter 4):

```latex
    The structure $\A_1$ has no algebraicity and least supports
    (\cref{lem:circular-least-supports}), and the conclusion of
    \cref{conj:ramsey} fails for $\A_1$ and $d = 2$. So
    \cref{cor:ramsey-main} needs the hypothesis that the age of $\A$ is
    a Ramsey class.
```

The lemma can be written from Section 6.2 (three steps: one point, two supports, least supports). Then
"it has least supports up to length $2$" in `rmk:conj-false` can become "it has least supports".

**E3** (`rmk:ramsey-main` (3)). Replace

```latex
  \item By \cref{eg:ramsey-main}, \cref{cor:ramsey-main} gives
    \cite[Theorem~8.14]{YBK26} again for $\Ord$. For the other
    structures of \cref{tab:list} and of \cref{chap:proofs}, this note
    proves least supports up to length $1$ only (cf.\
    \cref{rmk:four-structures}). To apply \cref{cor:ramsey-main} to
    one of them, one must prove that it has least supports.
```

by

```latex
  \item By \cref{eg:ramsey-main}, \cref{cor:ramsey-main} gives
    \cite[Theorem~8.14]{YBK26} again for $\Ord$. To apply
    \cref{cor:ramsey-main} to another structure, one must prove that it
    has least supports for tuples of every length. For the four
    structures of \cref{chap:proofs}, this note proves least supports
    up to length $1$ only (\cref{rmk:four-structures}~(4)). Some
    structures of \cref{tab:list} do not have least supports up to
    length $1$ (\cref{eg:least-supports}~(2) and
    \cref{rmk:counterexample-general}).
```

**R7** (readability; `rmk:ramsey-main` (4)). Replace

```latex
  \item The proofs of \cref{chap:proofs} do not use the Ramsey
    property and do not use least supports for long tuples. But they
    need a normal form for each structure. The proof of this chapter
    is the same for all structures with the three properties.
```

by

```latex
  \item The proofs of \cref{chap:proofs} assume neither that the age
    is a Ramsey class nor that the structure has least supports. But
    they need explicit one-point extensions for each structure, and they
    use merging (cf.\ \cref{rmk:four-structures}~(1) and
    \cref{lem:merging}). The proof of this chapter is the same for all
    structures with the three properties.
```

**E4** (`eg:twin-rule-graph`, last sentence). Replace

```latex
  explicit choice can be hard to find. \Cref{lem:twin-rule-exists}
  shows that a twin rule always exists if $\Aut(\A/S \cup \{z\})$ is
  extremely amenable.
```

by

```latex
  explicit choice can be hard to find. \Cref{lem:twin-rule-exists}
  shows that a twin rule always exists if $\A$ has no algebraicity and
  $\Aut(\A/S \cup \{z\})$ is extremely amenable.
```

**E5** (choice of a point outside D).

In `eg:ramsey-main`, replace

```latex
  pairs $\bigl((a_1, a_2), (b_1, b_2)\bigr)$ with
  $a_1 < b_1 < a_2 < b_2$. Let $D \supseteq \{1, 3\}$ be finite. Choose
  $b_1 > 1$ and $b_2 > 3$ such that no element of $D$ lies between $1$
  and $b_1$ or between $3$ and $b_2$.
```

by

```latex
  pairs $\bigl((a_1, a_2), (b_1, b_2)\bigr)$ with
  $a_1 < b_1 < a_2 < b_2$. Let $D \supseteq \{1, 3\}$ be finite. Choose
  $b_1 > 1$ and $b_2 > 3$ outside $D$ such that no element of $D$ lies
  between $1$ and $b_1$ or between $3$ and $b_2$.
```

In `eg:generic-slice-replacement` (1), replace

```latex
    with $c < c' < 3$. Let $D \supseteq \{1, 3\}$ be finite, and choose
    $c' > 1$ such that no element of $D$ lies between $1$ and $c'$. As
```

by

```latex
    with $c < c' < 3$. Let $D \supseteq \{1, 3\}$ be finite, and choose
    $c' > 1$ outside $D$ such that no element of $D$ lies between $1$
    and $c'$. As
```

In `eg:duo-orbit` (Chapter 3; already in the current note), replace "Choose $b' > a$ such that no
element of $D$ lies between $a$ and $b'$." by "Choose $b' > a$ outside $D$ such that no element of $D$
lies between $a$ and $b'$."

## 9. Nits and readability

- **N1** (`eg:fixed-classes-fails`, line 251). Replace "Such points exist, since $\A_1$ is homogeneous."
  by "Such points exist, since the finite structure with the linear order $p < a' < b' < c'$ and the
  circular order $C_L$ is isomorphic to a finite substructure of $\A_1$ (cf.\ \cref{rmk:conj-false})."
- **N2** (`lem:fixed-classes`, Step 1). The existence of g uses the axiom of choice for infinite F.
  Suggested: "The field $\F$ is a vector space over $P$. By the lemma of Zorn, some basis of this space
  contains $1$. So there is a function $g \colon \F \to P$ that is linear over $P$ with $g(1) = 1$."
  Also "map the rational number $q$" could read "map $q \cdot 1$, for $q \in \mathbb Q$,".
- **N3** (`eg:generic-slice-replacement`, last sentence). Replace "moves $z$ into the open interval
  between $z$ and the next atom" by "moves $z$ to a point above $z$ and below every atom above $z$".
- **N4** (proof of `thm:kpt`). Replace "So the age of $\A$ is a Fra\"iss\'e order class in the sense of
  \cite{KPT05}" by "So the class of all finite structures that are isomorphic to members of the age of
  $\A$ is a Fra\"iss\'e order class in the sense of \cite{KPT05}".
- **N5** (`eg:extremely-amenable`). Replace "with the open sets of \cref{conv:topology}~(1)" by "with the
  open sets defined as in \cref{conv:topology}~(1)", since Aut(Eq) is not a subgroup of Aut(A).
- **R1** (`thm:ramsey-main`, statement). The induction varies S, but the statement takes S from the
  convention. Suggested statement: "... Let $S \subseteq \A$ be a finite set, let $m \geq 1$, and let $Q$
  be an $S$-orbit of length $m$. Then $\BLin_\F(Q) = \Cog_\F(Q)$." In Step 2, write "and, if
  $m \geq 2$, the induction hypothesis for the set $S \cup \{z\}$".
- **R2** (proof of `thm:ramsey-main`, first lines). Replace "It follows the three steps of
  \cref{rmk:chap-ramsey}." by "Step~2 below is Step~(1) of \cref{rmk:chap-ramsey}, Steps~1 and~3 are
  Step~(2), and Step~4 is Step~(3)."
- **R3** (`rmk:ramsey-main` (1), first sentences). Replace "Every tuple has finite length. So least
  supports is a condition on finite tuples only. But for one number $d$, \cref{conj:ramsey} assumes least
  supports up to length $d$ only. The proof of \cref{thm:ramsey-main} applies \cref{lem:support} to a
  tuple whose entries are the atoms of a balanced vector." by "The hypothesis that $\A$ has least supports
  concerns tuples of every finite length. For one number $d$, \cref{conj:ramsey} assumes least supports
  only up to length $d$. The proof of \cref{thm:ramsey-main} applies \cref{lem:support} to a tuple whose
  entries are the points of $S$ and the atoms of a balanced vector."
- **R4** (`lem:support`). The least support is called $Y$, and $Y$ also names the compact spaces of
  `lem:fixed-classes` and `lem:twin-rule-exists`. A different letter (for example $L$) would help.
- **R5** (`lem:fixed-classes`, Step 2). Add "since $\mathbb T$ is Hausdorff and its addition is
  continuous" after "holds on a closed subset of $\mathbb T^M$", to say why (y1) gives a closed set.
- **R6** (`lem:support`). Add "cf.\ \cite[Fact~9.2 and Theorem~9.3]{BKL14}" to the heading; the lemma is
  the direction "least supports imply the intersection property" of these results.
- **R7** (`rmk:ramsey-main` (4) and `rmk:chap-ramsey`). See the replacement text in Section 8. The term
  "normal form" should be replaced by "explicit one-point extensions" (the term of
  `rmk:four-structures` (1)) in both places.

## 10. Computations

1. Primitivity of A_1 on triples (existing program of the crate):

       cd experiments/local-coefficients
       RAYON_NUM_THREADS=2 timeout 600 ./target/release/examples/refute_hidden_classes primitive circular 3

   Output: `circular order with a linear order: primitive on tuples of length 3: true (2 orbits, at most
   801 orbitals, 70.6 s)`. This reproduces `proof/02-gaps.md`, Section 10.6.

2. The one-point property of Lemma 6.2, Step 1 (new program
   `experiments/local-coefficients/examples/checkA_circular_onepoint.rs`, only std):

       cargo build --release --example checkA_circular_onepoint
       ./target/release/examples/checkA_circular_onepoint 3

   Output:

       circular order: |E| = 0, e new: configurations 12, with a good extension 12
       circular order: |E| = 0, e = d: configurations 2, with a good extension 2
       circular order: |E| = 1, e new: configurations 96, with a good extension 96
       circular order: |E| = 1, e = d: configurations 8, with a good extension 8
       circular order: |E| = 2, e new: configurations 960, with a good extension 960
       circular order: |E| = 2, e = d: configurations 48, with a good extension 48
       circular order: |E| = 3, e new: configurations 17280, with a good extension 17280
       circular order: |E| = 3, e = d: configurations 576, with a good extension 576
       circular order: property (P) holds in all tested cases: true
       control (equivalence relation): |E| = 0, e new: configurations 162, with a good extension 126
       control (equivalence relation): |E| = 1, e new: configurations 2560, with a good extension 2176

   Checks of the program: 12 = 3! * 2! (all structures on three points). For the control with abs(E) = 0,
   the program enumerates all 27 functions from {c, d, e} to three class labels; the property fails exactly
   when c E d and not c E e, which holds for 6 of these functions; with the 3! linear orders this gives the
   36 = 162 - 126 failures that the program finds.

## 11. What I did not check

- The claims of `rmk:conj-ramsey` (1) that A_2, A_3, A_4 are not Ramsey structures (`proof/02-gaps.md`).
- BPT13, Lemma 13 itself: I did not read BPT13. I checked that Eva26, Theorem 1.8 states the result with
  this citation, and I checked the standard proof (the induced action on the product X^{G/H}).
- The other examples of Chapter 4 (`eg:twin-rule`, `eg:twin-rule-graph` apart from its last sentence,
  `eg:generic-slice-replacement`) only briefly; other referees check them.
- Whether no algebraicity can be removed from `thm:ramsey-main` (Section 6.3).
