# 08. Referee check D-adversary of the draft Chapter 4 ("Ramsey structures with least supports")

**Status of this file.** Finished. Nobody has checked it.

**Object.** The draft Chapter 4 in
`/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/ch4-clean.tex`
(line numbers below refer to this file), inside the full note `experiment-clean.tex` of the same directory
(PDF `tex-clean/experiment-clean.pdf`, pages 75 to 91). Statement numbers: `thm:kpt` = 4.5,
`lem:fixed-classes` = 4.6, `eg:fixed-classes-fails` = 4.7, `lem:support` = 4.8, `eg:support-fails` = 4.9,
`defn:twin-rule` = 4.10, `lem:twin-rule-exists` = 4.13, `lem:twin-rule-pairs` = 4.14, `lem:twin-rule-cogs` = 4.15,
`lem:generic-slice-replacement` = 4.16, `eg:generic-slice-replacement` = 4.17, `thm:ramsey-main` = 4.18,
`eg:ramsey-main` = 4.19, `cor:ramsey-main` = 4.20, `rmk:ramsey-main` = 4.21.

**Scope (referee D-adversary).** (a) Try to refute `thm:ramsey-main` and `cor:ramsey-main`: run the proof on
structures for which the conclusion is false or a hypothesis fails, and find the step that fails. (b) Recompute
`eg:fixed-classes-fails`, `eg:support-fails` and `eg:ramsey-main`. (c) Check the consistency of the theorem with the
data of the project. (d) Small computations with the Rust crate.

**Method.** I read the chapter line by line against the exact statements of Chapters 1 to 3 (`conv:parameters`,
`defn:least-supports`, `rmk:supports`, `defn:switch`, `lem:switch`, `defn:duo-orbit`, `lem:duo-orbit-one-pair`,
`lem:cogs`, `lem:minimality`, `defn:slice`, `lem:slice`, `defn:twin-pair`, `lem:degree-one`, `cor:degree-one`,
`prop:reconstruction`, `thm:criterion`), and the cited statements of KPT05 (Theorem 4.8, 6.4, 6.5, 6.6,
Corollary 6.8), BPT13 (Lemma 13) and Eva26 (Theorems 1.7, 1.8, Proposition 2.5, Theorem 2.8) in
`scratchpad/dl`. I read the reports `proof/02-gaps.md` (Sections 3, 5, 10.6), `proof/04-refutation-nonfree.md`,
`proof/05-refutation-ramsey.md`, `proof/06-d2-technique.md`, `proof/07-d2-centre.md`, `proof/09-least-supports.md`
(Section 4) and the two earlier checks of this chapter, `proof/08-check-A.md` and `proof/08-check-B.md`. I read the verdict sections of
A and B early in the work; I re-derived every step of the chapter myself. I wrote one new Rust program,
`experiments/local-coefficients/examples/checkD_adversary.rs` (Section 6).

---

## 0. Verdicts

**Main result. I could not refute `thm:ramsey-main` or `cor:ramsey-main`.** I found no error in their proofs.
For every structure of the task for which the conclusion fails, the proof stops at a definite step, and this step
uses a hypothesis that the structure does not have (Section 2, table 2.8). The data of the project contain no
instance that contradicts the theorem (Section 5). New exact computations agree with a non-trivial prediction of
the proof (Section 6).

**The strongest test (new).** For the counterexample A_1 (a circular order with an independent linear order),
Steps 1 to 3 of the proof work, and only Step 4 fails. Indeed, A_1 has no algebraicity and least supports
(`proof/08-check-A.md`, Lemma 6.2; `proof/09-least-supports.md`, Proposition 4.1), it has explicit twin rules
(Section 2.1), and Aut(A_1/X) is extremely amenable for every non-empty finite set X (Section 2.1, from
Bodirsky's superposition theorem). So the proof predicts a non-trivial fact: **for Q = binom(A_1, 2), every
automorphism pi of A_1 and every balanced vector v, the vector pi(v) - v is a linear combination of cogs**, although
BLin_F(Q) is not Cog_F(Q). The exact test of Section 6.1 confirms this prediction in all 11 400 tested cases
(3 760 of them with v not in Cog_F(Q)), over F_2, F_3 and Q, with up to 16 points. The same holds for A_2 and A_3
(characteristic 2), which also have least supports and explicit twin rules. A negative control behaves as the proof
says it must: for A_4 (the separation relation, which does not have least supports up to length 3) and an
automorphism that reverses the circular order, pi(v) - v is not a combination of cogs exactly when v is not, over
F_3, F_5 and Q (Step 3 fails there), and it is a combination of cogs over F_2.

**Verdicts by statement** (in my scope; the other referees checked the remaining statements in more depth).

| Statement | Verdict | Note |
|---|---|---|
| `thm:ramsey-main` (4.18) | correct | Every step re-derived; every use of an earlier statement matches its exact statement (Section 1). Hypothesis H1 is used, but it can be dropped from the statement (Section 4.1, optional). |
| `cor:ramsey-main` (4.20) | correct | `prop:reconstruction` needs only S = empty. |
| `lem:fixed-classes`, `lem:support`, `lem:twin-rule-exists`, `lem:twin-rule-pairs`, `lem:twin-rule-cogs`, `lem:generic-slice-replacement` | correct | Re-derived for the dependency check (Section 1). `lem:generic-slice-replacement` uses no algebraicity and extreme amenability only to get a twin rule (optional generalisation G1, Section 7). |
| `eg:fixed-classes-fails` (4.7) | correct | Recomputed completely (Section 3.1). Nit N1: the four points exist because the finite structure is in the age, not "since A_1 is homogeneous". |
| `eg:support-fails` (4.9) | correct | Recomputed (Section 3.2). Nit N2: K satisfies the hypotheses of `lem:support` except least supports; the text says "the hypotheses". |
| `eg:ramsey-main` (4.19) | correct after repair | **E1**: b_1 and b_2 must be chosen outside D. **E2**: item (2) rests on the last sentence of `eg:generic-slice-replacement`, which is false for the atom 4 (Section 3.3). |
| `eg:generic-slice-replacement` (4.17) | correct after repair | E1 (the point c' must avoid D) and E2 (no next atom for z = 4). Found also by referees A and B. |
| `rmk:chap-ramsey` (4.1), lines 34-36 | correct after repair | **E3**: the two sentences on the examples are imprecise. Correct status (new): Step (3) does fail for A_1 (Section 2.1), but `eg:fixed-classes-fails` does not show it; and for (Q, E, <) with two classes and char F = 2 the failing step is Step (3), not Step (2), in the numbering of the remark (Section 2.5). |
| `rmk:ramsey-main` (4.21) (2) | correct after repair | **E3**: "By `eg:fixed-classes-fails`, Step 4 fails for A_1" is true, but the example does not prove it. Replacement text with a proof in Section 7 (R4). |

**Errors** (none of them affects a statement or a proof; all are in examples and remarks; repairs in Section 7):

- **E1** (`eg:ramsey-main`, lines 904-906; `eg:generic-slice-replacement` (1), lines 800-803; and, in Chapter 3,
  `eg:duo-orbit`). "Choose b > a such that no element of D lies between a and b" allows the next element of D. For
  D = {1, 3}, the choice b_1 = 3 satisfies the words, and then (b_1, b_2) is not a switch and
  ((1, 3), (b_1, b_2)) is not in Delta. The point must be chosen outside D.
- **E2** (`eg:generic-slice-replacement`, lines 822-825, used in `eg:ramsey-main` (2)). "moves z into the open
  interval between z and the next atom": the atom 4 has no next atom; tau(D_0) is the set of all y > 4 for z = 4.
  The conclusion of `eg:ramsey-main` (2) still holds (I computed h(v) - v = -cog((2, 4), (1, 5)) for z = 4 and
  h(v) - v = -cog((1, 3), (3/2, 4)) for z = 1).
- **E3** (`rmk:chap-ramsey`, lines 34-36, and `rmk:ramsey-main` (2), lines 948-949). The examples show that the
  conclusions of the two lemmas fail for a subspace W and a group K that are not those of the proof. The literal
  claims about the steps of the proof need a different argument. For A_1 the claim "Step 4 fails" is true, with
  the proof of Section 2.1. For (Q, E, <) the claim "Step (2) fails without least supports" is false in one case
  (two classes, characteristic 2; Section 2.5).

**Gaps.** None in the proofs. The new claims of this report (Sections 2.1, 2.4, 2.5, 4.1) are my own arguments;
nobody has checked them.

**Relation to referees A and B.** E1 is E5 of `proof/08-check-A.md` and E2 of `proof/08-check-B.md`; E2 is N3 of A and
E3 of B; E3 is E1 and E2 of A. I read the verdicts of A before I recomputed the examples; I recomputed each of these
points and agree with them. New in this report: Steps 1 to 3 work
for A_1 and Step 4 fails literally (Claim 2.1 and the strong option R4, which settles the point left open in A,
Section 7.5); the failing step for A_2, A_3, A_4, the two-class case of (Q, E, <), Q x Q with E and `paired`; the
observation that no algebraicity can be dropped (Section 4.1); the computations of Section 6.

**Readability.** Five places (Section 8). The most important: the remark `rmk:chap-ramsey` has three steps and the
proof of `thm:ramsey-main` has four, and both numberings are used in the same chapter (R-1).

**Computations** (Section 6; all exact linear algebra; each run under 2 minutes, RAYON_NUM_THREADS=2).

| Test | Result |
|---|---|
| A_1, pi(v) - v in Cog for pi in Aut(A_1), K = 4 to 8 points, F_2, F_3, Q | 11 400 of 11 400 (3 760 with v not in Cog) |
| A_2 (local order), K = 4 to 7, F_2, F_3, F_5 | 45 365 of 45 365 (328 with v not in Cog) |
| A_3 (two-graph), K = 4 to 7, F_2 and F_3 | 7 000 of 7 000 (2 042 with v not in Cog, all over F_2) |
| A_4, pi in Aut(A_1) (no reversal), F_2, F_3, F_5, Q | 1 200 of 1 200 |
| A_4, pi reverses the circular order, F_3, F_5, Q (negative control) | fails for exactly the 298 + 298 + 298 vectors v not in Cog; passes for all others |
| A_4, pi reverses the circular order, F_2 | 900 of 900 |
| Codimension of Cog_F(Q) in BLin_F(Q) on every tested set S | 0 or 1 (agrees with `proof/02-gaps.md`, Section 10.6) |
| Fresh instances for d = 3 (crate `run`): universal permutation, partial order with a linear extension, ordered tournament | 73 900 instances, all exact (Certificate or Evans), none undecided |
| Fresh instances for d = 3 (`ramsey_r4`): three generic linear orders (L3; no proof covers it except Chapter 4) | 26 informative instances, all exact (4 Certificate, 22 Evans) |

---

## 1. The proof of `thm:ramsey-main` and what each step uses

I re-derived every step. The table lists, for each step, the statements it uses and the hypotheses it needs. All
uses match the exact statements.

| Step | Claim | Uses | Hypotheses needed |
|---|---|---|---|
| 1 | K = {pi in Aut(A/S) : pi(v) - v in Cog_F(Q)} is a group that contains Aut(A/S u T) | `lem:cogs` (Cog_F(Q) is S-equivariant) | none |
| 2 | for every atom z, some h in K moves z and fixes (S u T) \ {z} | `thm:kpt` (X = S u {z}), `lem:generic-slice-replacement`, induction hypothesis for S u {z} and length m - 1 | twin rule for z over S (from no algebraicity and extreme amenability of Aut(A/S u {z}), `lem:twin-rule-exists`) |
| 3 | K = Aut(A/S) | `lem:support` for the tuple of S u T | least supports for tuples of length abs(S) + abs(T) |
| 4 | v in Cog_F(Q) | `lem:projections` (3) (coefficient sum 0), `thm:kpt` (X = S), `lem:fixed-classes` (U = Cog_F(Q)) | Aut(A/S) extremely amenable |

Details that I checked and that a skeptical reader may doubt:

- **K is a group.** K is the stabiliser of the coset v + Cog_F(Q) in Lin_F Q / Cog_F(Q) under Aut(A/S). The two
  displayed identities of Step 1 are correct.
- **`lem:support`.** The relation pi(c) ~ pi'(c) iff pi^{-1} pi' in K is well defined because K contains the
  stabiliser Aut(A/S u T) of the tuple c. A finite set Y supports the class C of c if and only if
  Aut(A/Y) is contained in K. The least support Y lies in S u T and in h(S u T) for every h of Step 2; z is not in
  h(S u T). So Y lies in S. This is the "least support of an open subgroup" form of the hypothesis
  (`proof/09-least-supports.md`, Lemma 1.2). Degenerate cases: T empty (then the claim is trivial), S empty
  (then Y is empty and K = Aut(A)), S u T empty (c is the empty tuple). All are covered by the proof.
- **`lem:twin-rule-cogs`, part (b).** pi''_j fixes D' \ {a_j}, which contains S u {z}; so (t4) applies to it.
  pi''_j(D'' \ {b''_j}) = (D' \ {a_j}) u b'' exactly, by (sw1) to (sw3). kappa_j fixes D_1, which contains b''_j,
  the points b''_k and D' \ {a_j}. So kappa_j pi''_j satisfies (sw1) to (sw3) at the position of a_j and fixes
  z''. At position i, rho fixes D' \ {z} and the points b''_k, since they lie in D'' \ {z}. Part (c):
  D_3 = S u {z} u a u b lies in g(D'') = g(D') u b and in D_0. All correct.
- **`lem:generic-slice-replacement`.** The formula h(v) - v = sum over i in J of (I^i_{z'}(w_i) - I^i_z(w_i)) holds
  also when z has several positions: every tuple of v contains z at most once, and h fixes the other atoms.
  One point z' serves all positions, since D_0 contains all entries of all cog decompositions.
- **Step 4.** For m >= 1 the coefficients of a balanced vector sum to 0 (`lem:projections` (3) with m' = 0).
  `lem:fixed-classes` needs a single X-orbit Q, which holds for X = S.
- **Induction.** The induction is on m, for all finite parameter sets at once; Step 2 uses the claim for the set
  S u {z}. The case m = 1 uses no induction hypothesis (`lem:generic-slice-replacement`, case m = 1).

## 2. The proof on structures where the conclusion fails or a hypothesis fails

For each structure I name the step that fails and give the reason. "Steps 1 to 3 work" means that their
conclusions hold, with the proof of the chapter (possibly with an explicit twin rule in place of
`lem:twin-rule-exists`).

### 2.1 A_1: a circular order R with an independent generic linear order (d = 2, every field)

Hypotheses: no algebraicity (yes); least supports for all lengths (yes: `proof/08-check-A.md`, Lemma 6.2, and
`proof/09-least-supports.md`, Proposition 4.1; I checked Step 1 of the first proof by hand, including the case
e = d); age a Ramsey class (no, `eg:ramsey-class` (2)). Q = binom(A_1, 2) is one orbit.

**Claim 2.1 (extreme amenability over a point). PROVED here from cited results.** For every point z, the group
Aut(A_1/{z}) is extremely amenable. Hence Aut(A_1/X) is extremely amenable for every non-empty finite set X.

*Proof.* Let A' = A \ {z} with the relations <, P = {x : x < z} and L = {(x, y) : (z, x, y) in R}.
(i) Restriction to A' is an isomorphism of topological groups from Aut(A_1/{z}) onto Aut(A'; <, P, L). Indeed, an
automorphism of (A'; <, P, L), extended by z -> z, preserves <, since P gives the comparisons with z, and it
preserves R: a circular order on a finite set that contains z is C_N for the linear order N that starts with z and
continues with L; so R(z, x, y), R(x, y, z), R(y, z, x) all hold if and only if x L y, and R on triples in A' is
C_L. (ii) For the same reason, (A'; <, P, L) is homogeneous, and its age is C_1 ^ C_2 in the notation of Bodirsky
([B] = arXiv:1204.3258, Definition 1.2), where C_1 is the class of finite linear orders with a unary predicate that is
an initial segment, and C_2 is the class of finite linear orders in a new symbol. (Every such finite structure, with
z added between P and its complement and with the circular order of "z, then L", is in the age of A_1.)
(iii) C_2 is a strong amalgamation class with the Ramsey property (KPT05, Theorem 6.5 with Theorem 4.8). C_1 has
strong amalgamation (amalgamate the parts in P and outside P separately). C_1 is the age of two copies of (Q, <),
one above the other, whose automorphism group is Aut(Q, <) x Aut(Q, <); a product of two extremely amenable groups is
extremely amenable (the fixed points of the second factor form a non-empty closed set on which the first factor acts);
so C_1 has the Ramsey property by KPT05, Theorem 4.8. (iv) By [B], Theorem 1.3 (statement read in
`scratchpad/dl09/bod-new/bod-new.txt`, lines 136-138), C_1 ^ C_2 is a Ramsey class. It is an order class with <. By
KPT05, Theorem 4.8, Aut(A'; <, P, L) is extremely amenable. The last claim follows from BPT13, Lemma 13. ∎

An explicit twin rule also exists, without extreme amenability. For z and a finite set D containing S u {z}, let
tau(D) be the set of all y outside D such that z < y, y < c for every c in D with z < c, and (z, y, c) in R for every
c in D \ {z}. (The point y follows z directly in < and on the circle, relative to D.) (t1) holds: all such y have the
same relations to D, and tau(D) is not empty (the configuration is in the age). (t2) holds: y has the position of z
relative to D \ {z} in both orders. (t3) and (t4) are clear.

**Steps.** Step 1 works. Step 2 works for every S: twin rules exist, and the induction hypothesis over S u {z} is the
theorem for a non-empty parameter set, for which the whole proof works (Claim 2.1 for Steps 2 and 4, least supports
for Step 3). Step 3 works. **Step 4 fails for S = empty**: Aut(A_1) is not extremely amenable, and the conclusion of
`lem:fixed-classes` fails for X = empty, U = Cog_F(Q) and v an odd square. Indeed, Steps 1 to 3 give
pi(v) - v in Cog_F(Q) for every pi and every v in BLin_F(Q); and BLin_F(Q) is not Cog_F(Q): otherwise
`cor:degree-one` (A_1 has least supports up to length 1) and `prop:reconstruction` would give W = W^ for every
equivariant subspace for d = 2, against `rmk:conj-false`.

**Prediction tested.** "pi(v) - v in Cog_F(Q) for every automorphism pi and every balanced v" is a strong statement.
Section 6.1 confirms it exactly on 11 400 cases. So A_1 is a structure for which the proof works up to the last step.
This answers the question left open in `proof/08-check-A.md`, Section 7.5 (2).

### 2.2 A_2: the local order S(2) with an independent generic linear order (d = 2, every field)

Hypotheses: no algebraicity (yes); least supports for all lengths (yes, `proof/09-least-supports.md`, Proposition
4.1); Ramsey (no: A_2 has no invariant cone over the empty set, `proof/02-gaps.md`, Corollary 5.2 (d), while every
Ramsey structure has one, Corollary 5.2 (a)).

Explicit twin rule. Fix z. The presentation (L_z, c_z) of the local order with z least in L_z and c_z(z) = 0 is
unique: c_z(x) = 1 if and only if (x, z) is in E, and L_z is determined by E on each colour class and between them
(`proof/04-refutation-nonfree.md`, Lemma 6.1). Let tau(D) be the set of all y outside D such that y follows z directly
in < relative to D, c_z(y) = 0, and y lies below every point of D \ {z} in L_z. Then (y, x) is in E if and only if
c_z(x) = 0, if and only if (z, x) is in E, for x in D \ {z}; so (t2) holds. (t1) holds since the relations of y to D
are determined. (t3) is clear, and (t4) holds since (L_z, c_z) is determined by z.

Steps 1 to 3 work for S = empty and m = 2 (the base case m = 1 over {z}: Aut(A_2/{z}) is primitive on its orbits of
points by least supports, `proof/09-least-supports.md`, Lemma 1.3 (1), and then the argument of the implication from
right to left in `lem:degree-one` gives BLin = Cog; it works for every finite parameter set). **Step 4 fails.**
Section 6.1 confirms the predicted triviality of the action (328 non-trivial cases, among them hexagons).

### 2.3 A_3: the generic two-graph with an independent generic linear order (d = 2, characteristic 2)

Hypotheses as for A_2 (least supports: `proof/09-least-supports.md`, Proposition 4.1; not Ramsey: `proof/02-gaps.md`,
Corollary 5.2 (d)). Explicit twin rule: tau(D) is the set of all y outside D that follow z directly in < relative to D
and satisfy (z, y, c) not in R for every c in D \ {z}. The 4-set condition of a two-graph gives
R(y, c, c') = R(z, c, c') for c, c' in D \ {z}, so (t2) holds. Steps 1 to 3 work; **Step 4 fails** (in
characteristic 2; in other characteristics BLin = Cog, `proof/02-gaps.md`, Proposition 5.3, and nothing fails).
Section 6.1 confirms the prediction (2 042 non-trivial cases over F_2).

### 2.4 A_4: the separation relation of A_1 with the linear order (d = 2, every field)

Hypotheses: no algebraicity (yes); least supports (no: not up to length 3, `proof/02-gaps.md`, Proposition 5.4 (e));
Ramsey (no: Aut(A_1) is a closed subgroup of index 2 of Aut(A_4), hence open, and Aut(A_4) acts on the two cosets
without a fixed point).

**Step 2: its tool fails, its conclusion holds.** There is no twin rule for z over the empty set. *Proof.* Let tau be
one. For D containing z with at least three other points, every automorphism of A_4 that fixes three points
preserves R (a reversal of the circular order cannot fix three points). So, by (t2), the points of tau(D) lie on the
circle between z and one of its two neighbours in D; by (t1) all of them on the same side; by (t3) the side is the
same for all such D. A reversal sigma that fixes z exists (compose any reversal with an element of Aut(A_1)). By
(t4), tau(sigma(D)) = sigma(tau(D)) lies on the other side. Contradiction. ∎ But the conclusion of
`lem:generic-slice-replacement` holds with h in Aut(A_1), since Cog_F(Q) of A_1 is contained in Cog_F(Q) of A_4 (a duo
orbit of A_1, together with its image under a reversal, is a duo orbit of A_4).

**Step 3 fails in characteristic other than 2.** For an odd square u, the group K contains Aut(A_1) (Section 2.1),
and a reversal rho is not in K, because rho(u) - u has phi-value -2 phi(u), which is not 0, and phi vanishes on the
subspace W of `proof/02-gaps.md`, Proposition 5.4 (c), which contains Cog_F(Q) by `lem:minimality`. So K = Aut(A_1):
K satisfies all hypotheses of `lem:support` except least supports, and its conclusion fails. **In characteristic 2,
Step 4 fails instead**: then rho(u) - u is in Cog (Section 6.1), so K = Aut(A_4), and Aut(A_4) is not extremely
amenable. Section 6.1 confirms both cases (the negative control).

### 2.5 (Q, E, <) with n dense classes (entry `row:ordered-equivalence`, 2 <= n <= omega; d = 1)

Hypotheses: no algebraicity (yes); least supports (no, `eg:least-supports` (2)); Ramsey (no: Aut acts without a fixed
point on the finite set of classes for finite n, and on the space of linear orders of the classes for n = omega,
KPT05, Theorem 6.4). The conclusion fails for d = 1 (`eg:counterexample`). Take v = a - c with a, c in different
classes C_a, C_c, so T = {a, c} and Cog_F(Q) = W (the vectors with sum 0 on every class).

- Step 2 works: tau(D) = the points y of C_z outside D that follow z directly in <, relative to D, is a twin rule.
- The group of the proof is K = {pi : pi(a) - pi(c) - a + c in W}. If char F is not 2, K is the group of the pi with
  pi(C_a) = C_a and pi(C_c) = C_c. If char F = 2, K is the group of the pi with pi({C_a, C_c}) = {C_a, C_c}.
- So **Step 3 fails** unless n = 2 and char F = 2. **If n = 2 and char F = 2, then K = Aut(A), Step 3 holds, and
  Step 4 fails** (Aut(A) swaps the two classes; the action on the two-point set of classes is continuous and has no
  fixed point).

So the sentence "`eg:support-fails` shows that Step (2) fails without least supports" of `rmk:chap-ramsey` is not
accurate for every structure of the entry (E3).

### 2.6 Q x Q with the lexicographic order and E = "same first coordinate" (d = 1)

Ramsey (KPT05, Theorem 6.6 and Corollary 6.8, read in `scratchpad/dl/kpt/kpt.txt`, lines 1338 and 1382), no
algebraicity, no least supports up to length 1. The conclusion fails for d = 1 (`cor:degree-one`). Steps 1 and 2 work.
**Step 3 fails**: for v = a - c with a, c in different classes, K is the group of the pi that fix the two classes
(classes are convex, so no automorphism exchanges them), which is not Aut(A). Step 4 would work.

### 2.7 A structure with algebraicity: `paired` of the crate (d = 1)

Q x {0, 1} with the lexicographic order, the relation "same first coordinate" and the unary relation "second
coordinate 0". Ramsey (its automorphism group is that of (Q, <); `proof/02-gaps.md`, Section 5.4), with
algebraicity, without least supports (`proof/08-check-A.md`, Section 6.3). The conclusion fails for d = 1 (292
counterexamples, crate `README.md`). Let Q be the orbit of the lower points. No duo orbit of Q exists: over a set D
that contains the partner of a point, no automorphism that fixes D \ {a'} moves a'. So Cog_F(Q) = {0}.
**Step 2 fails**: for v = z_1 - z_2 (two lower points), every h that moves z_1 gives h(v) - v = h(z_1) - z_1, which is
not 0. The tool fails at the place that uses no algebraicity: no twin rule exists, since (t2) fails for every D that
contains the partner of z (Step 2 of the proof of `lem:twin-rule-exists`).

### 2.8 Summary

| Structure | Ramsey | H1 | LS (all lengths) | conclusion | step that fails |
|---|---|---|---|---|---|
| A_1 | no | yes | yes | fails (d = 2) | **Step 4** only (Steps 1-3 work; prediction confirmed) |
| A_2 | no | yes | yes | fails (d = 2) | **Step 4** only (prediction confirmed) |
| A_3, char 2 | no | yes | yes | fails (d = 2) | **Step 4** only (prediction confirmed) |
| A_4, char not 2 | no | yes | no (length 3) | fails (d = 2) | Step 2 has no twin rule but its conclusion holds; **Step 3** fails (confirmed) |
| A_4, char 2 | no | yes | no | fails | **Step 4** (K = Aut(A_4); confirmed) |
| (Q, E, <), n >= 3 or char not 2 | no | yes | no (length 1) | fails (d = 1) | **Step 3** |
| (Q, E, <), n = 2, char 2 | no | yes | no | fails (d = 1) | **Step 4** (K = Aut) |
| Q x Q lexicographic with E | yes | yes | no | fails (d = 1) | **Step 3** |
| `paired` | yes | no | no | fails (d = 1) | **Step 2** (no twin rule; Cog = 0) |

No structure with a false conclusion passes all four steps. In every case the failing step uses a hypothesis that
fails for the structure.

## 3. Recomputation of the examples

### 3.1 `eg:fixed-classes-fails` (4.7)

1. R holds only for triples of distinct points (a, b, c in C_L implies a L b L c up to rotation). So the type of a
   pair a < b is unique, and binom(A_1, 2) is one orbit by homogeneity. Correct.
2. W is an equivariant subspace of Lin_F Q: this is stated in `rmk:conj-false` (proof in
   `proof/04-refutation-nonfree.md`). Correct as a citation.
3. t(a, b, c) = (b, c) - (a, c) + (a, b): coefficient sum 1. Row sums at a, b, c: 1 - 1 = 0, 1, 0. Column sums:
   0, 1, 1 - 1 = 0. So t is in D. Correct.
4. phi(t(a, b, c)) = [pbc] - [pac] + [pab] for p below, where [xyz] is 1 if (x, y, z) is in R. With L_p the cut of the
   circle at p, [pxy] = 1 if and only if x L_p y. I checked all six orders of a, b, c under L_p: the value equals
   [abc] in each case. So phi(t(a, b, c)) = 1 if (a, b, c) is in R. Correct.
5. The order p L c' L b' L a'. (a', b', c'): a' L b' fails, b' L c' fails, and c' L a' L b' fails since a' L b' fails.
   (p, b', c'), (p, a', c'), (p, a', b'): each pattern needs the second point L-below the third, or p L-above
   another point; both fail. So none of the four triples is in C_L, and phi(t(a', b', c')) = 0 - 0 + 0 = 0. Correct.
   Nit N1: such points exist because ({p, a', b', c'}, C_L, <) is in the age of A_1 (`rmk:conj-false`), not
   "since A_1 is homogeneous" (homogeneity is not about existence).
6. v = t(a, b, c) - t(a', b', c') has coefficient sum 0 and lies in D. The independence of the apex makes phi
   linear on D (use one apex below both supports). phi(v) = 1. So v is not in W. Correct. (v is not balanced: its
   row-sum projection is b - b'. This is why the example does not show that Step 4 fails; see E3.)
7. pi(v) is in D, pi(q) is an apex for pi(v), and pi preserves R; so phi(pi(v)) = phi(v) and pi(v) - v is in W.
   Correct.
8. Conclusion: the hypotheses of `lem:fixed-classes` hold for X = empty, U = W, and v is not in W. So Aut(A_1) is not
   extremely amenable; this agrees with KPT05, Theorem 4.8, and `eg:ramsey-class` (2). Correct.

### 3.2 `eg:support-fails` (4.9)

K = {pi : pi(C) = C} is a subgroup and contains Aut(A/T) (an automorphism that fixes a maps C to the class of a).
Since C is dense, there are a' in C with a' < b, a' not a; the map a -> a', b -> b preserves E and <, so it extends to
h, and h(C) is the class of h(b) = b. The same for b. For c outside C (n >= 2), some pi maps a to c, and pi(C) is the
class of c. All correct. Nit N2 (line 365): "So K satisfies the hypotheses of `lem:support`" should say "all
hypotheses of `lem:support` except least supports"; the first hypothesis of the lemma is that A has least supports.

### 3.3 `eg:ramsey-main` (4.19) and the parts of `eg:generic-slice-replacement` it uses

- Hypotheses: `eg:ramsey-class` (1), `eg:no-algebraicity`, [BKL14, Corollary 9.5]. Correct (the citation was checked
  by referees A and C).
- Item (1): K contains Aut(Ord/{1, 2, 3, 4}) by Step 1. Correct.
- Item (2) rests on the last sentence of `eg:generic-slice-replacement`. I recomputed all four atoms. For every z, the
  cog decompositions of the slices use only atoms of v (z = 1: (3) - (4) = cog(3, 4) over {1}; z = 2:
  (4) - (3) = cog(4, 3) over {2}; z = 3: (1) - (2) = cog(1, 2) over {3}; z = 4: (2) - (1) = cog(2, 1) over {4}), so
  D_0 = {1, 2, 3, 4}. Then tau(D_0) is (1, 2), (2, 3), (3, 4) and the set of all y > 4. For z = 1 and z' = 3/2:
  h(v) - v = -cog((1, 3), (3/2, 4)). For z = 4 and z' = 5: h(v) - v = -cog((2, 4), (1, 5)). Both pairs lie in duo
  orbits (`lem:twin-rule-cogs`; directly: patterns a_1 < b_1 < a_2 < b_2 and b_1 < a_1 < a_2 < b_2 with b_i directly
  next to a_i). So item (2) is true, but the sentence it cites is false for z = 4 (E2).
- Items (3) and (4): correct applications of `lem:support` and `lem:fixed-classes` (Aut(Ord) is extremely amenable by
  `thm:kpt`).
- The direct computation: the orbit of ((1, 3), (2, 4)) is the set of a_1 < b_1 < a_2 < b_2, and
  cog((1, 3), (2, 4)) = (1, 3) - (2, 3) - (1, 4) + (2, 4) = v. Correct. E1: the points b_1, b_2 must avoid D (for
  D = {1, 3}, b_1 = 3 satisfies the words of the text and gives no switch).

## 4. Global checks

### 4.1 Is every hypothesis used? (H1 can be dropped; optional)

Each hypothesis is used: the Ramsey property in Steps 2 and 4, no algebraicity in Step 2 (Step 2 of the proof of
`lem:twin-rule-exists`), least supports in Step 3. Section 2 shows that the Ramsey property and least supports cannot
be dropped (A_1; Q x Q with E). **No algebraicity can be dropped from `thm:ramsey-main` and `cor:ramsey-main`**,
under the two other hypotheses. Proof (mine, not checked):

1. Let the age be Ramsey and let z be algebraic over a finite set X with z not in X. The orbit O of z under
   Aut(A/X) is finite, and the action on O is continuous (stabilisers of points are open). An extremely amenable
   group has a fixed point on O, and O is one orbit; so O = {z}.
2. With least supports, the class {z} of the equality relation on the orbit of z has a least support Y. Both X and
   {z} support {z}. So Y lies in X and in {z}, and Y is empty. So every automorphism fixes z.
3. A point z that every automorphism fixes is never an atom of a non-zero balanced vector: if z = c_i for some c in
   an S-orbit Q, then every tuple of Q has z at position i, so v_{delta_i}(t) = v(I_z(t)), and balanced implies v = 0.
4. So every atom z of a balanced vector is not algebraic over any finite set that does not contain it. This is all
   that Step 2 of the proof of `lem:twin-rule-exists` uses (the point pi*(z) outside D*).

So `thm:ramsey-main` holds for every A whose age is a Ramsey class and which has least supports. Under these two
hypotheses, "no algebraicity" is equivalent to "no point is fixed by Aut(A)". The structure `paired` (Section 2.7)
does not contradict this: it does not have least supports. A check: let A be (Q, <) with the two unary relations
{c} and {x : x < c} for one point c (with both relations, A is homogeneous). Then A has algebraicity, its age is a
Ramsey class (Aut(A) is the stabiliser of c in Aut(Q, <), an open subgroup; KPT05, Theorem 4.8), and A has least
supports (the property (ST) of `proof/09-least-supports.md`, Lemma 1.2, passes from Aut(Q, <) to the stabiliser of c).
An orbit that contains c has only the zero balanced vector (item 3), and the other orbits are {c}-orbits of Ord, for
which `thm:ramsey-main` holds. So A satisfies the conclusion, as the argument predicts. I suggest at most a remark; the
note need not change.

### 4.2 Does an argument, unchanged, prove something false?

- `lem:twin-rule-exists` would give a twin rule for A_4; it does not apply, since Aut(A_4/{z}) is not extremely
  amenable, and indeed no twin rule exists (Section 2.4).
- `lem:support` would give K = Aut(A_4) in characteristic 3; it does not apply (no least supports), and indeed K has
  index 2 (Sections 2.4 and 6.1).
- `lem:fixed-classes` would give v in Cog_F(Q) for A_1; it does not apply (Aut(A_1) is not extremely amenable).
- The proof with "Aut(A/X) extremely amenable for non-empty X" in place of the Ramsey property proves "pi(v) - v in
  Cog_F(Q) for all pi" for S = empty. For A_1, A_2, A_3 this is true (Section 6.1). For A_4 it would be false in
  characteristic 3, but A_4 lacks least supports. No contradiction.

### 4.3 Degenerate cases

m = 1 (`lem:generic-slice-replacement`, case m = 1; Step 4 uses that balanced means coefficient sum 0); T empty
(v = 0); S empty; S u T empty; an atom with several positions (one z' for all positions). All are handled.

## 5. Consistency with the data of the project

Under the three hypotheses, `thm:ramsey-main` for S = empty and m = 2 gives (MS2) of `proof/06-d2-technique.md`, hence
(Sq), (Span), (M2) and (M3) (Propositions 3.1 and 3.2 there), and `cor:ramsey-main` gives that every instance is exact.

| Source | Structures with Ramsey, H1 and LS (all lengths: `proof/09-least-supports.md`, table 0.2) | Data | Consistent? |
|---|---|---|---|
| `tab:experiment` | Ord, random ordered graph, random K_3-free ordered graph, ordered tournament, permutation, partial order with a linear extension, ordered 3-hypergraph | no instance "not exact"; 9 undecided (hypergraph, d = 3) | yes (prediction: the 9 are exact) |
| `tab:experiment` | (Q, E, <), n = omega: not Ramsey, no LS | instances not exact | yes (outside the theorem) |
| `proof/05-refutation-ramsey.md` | M_5, M_3^c, PL, PG, 2P, GL, L3 | every decided instance exact; 8 undecided (M_5, proved exact by Theorem 5.7) and 1 undecided (PL, d = 3, exact by hand) | yes |
| `proof/06-d2-technique.md` | PK and the structures above | (Sq), (Span) hold where tested; failures of (Sq) or (Span) only for A_1, A_2, A_3, A_4 (Remark 3.11), none Ramsey | yes |
| `proof/06-d2-technique.md`, Lemma 4.1 | Ramsey, H1, LS_2 | no invariant linear function on BLin_F(Q) | yes: with Steps 1-3 it gives an alternative Step 4 for pairs |
| `proof/07-d2-centre.md` | U_delta, M_3^c, Cherlin classes (delta <= 14) | main step for pairs proved or simulated, no failure | yes |
| `proof/02-gaps.md`, Section 10.6 | A_1 to A_4 (not Ramsey) | codimension of Cog in BLin at most 1 on every tested S | yes; it is also implied by the trivial action for A_1 (Section 6.1) |

I found no contradiction.

## 6. Computations

All runs: `cd experiments/local-coefficients; RAYON_NUM_THREADS=2; timeout 300` or less. Exact linear algebra
(crate `src/linalg.rs`).

### 6.1 The trivial action on BLin / Cog (new program `examples/checkD_adversary.rs`)

**Method.** As in `examples/gapanalysis_reducts.rs`: A is a reduct of a structure B for which the conclusion of the
conjecture is known (two linear orders for A_1 and A_4, by `cor:four-structures`; two linear orders with two colours
for A_2, by `proof/02-gaps.md`, Theorem 4.4; the random ordered graph for A_3, by YBK26, Theorem 8.14). Cog_F(Q) is the
invariant subspace generated by one cog (`lem:minimality`), and its vectors with support in S are the local closure,
with respect to B, of the versions of the cog (`proof/02-gaps.md`, Corollary 4.9; I re-derived the two inclusions).
BLin_F(Q) on S is the local closure of the cog with respect to A. One trial: a random structure b_X of B on K points;
a random set of fixed indices; a random structure b_S of B on S = X u X' with two copies of b_X that agree on the fixed
indices (with `reverse`: the second order of the second copy is reversed). Both copies have the same structure of A,
so some automorphism pi of A maps X to X'. For every basis vector v of the balanced vectors of X, the program tests
whether v_X - v_{X'} = v_X - pi(v_X) lies in Cog on S. Sanity checks in every trial: both copies have the structure of
A; Cog on S lies in BLin on S; v_X and v_{X'} are balanced; v is in Cog on X if and only if v_X is in Cog on S. No
sanity check failed.

**Commands and results** (one line of output each, shortened; "nt" = number of passes with v not in Cog):

    checkD_adversary module circular F K TRIALS SEED

| Case | F | K | trials | vectors | pi(v) - v in Cog | nt | not in Cog | codim on S |
|---|---|---|---|---|---|---|---|---|
| circular (A_1) | F_2, F_3, Q | 4 | 300 each | 300 each | 300 each | 104 each | 0 | 0 or 1 |
| circular | F_2, F_3, Q | 5 | 300 each | 900 each | 900 each | 315 each | 0 | 0 or 1 |
| circular | F_2, F_3, Q | 6 | 300 each | 1 800 each | 1 800 each | 567 each | 0 | 0 or 1 |
| circular | F_3 | 7 | 150 | 1 500 | 1 500 | 516 | 0 | 0 or 1 |
| circular | F_2 | 8 | 60 | 900 | 900 | 286 | 0 | 1 |
| local-order (A_2) | F_2, F_3 | 4, 5, 6 | 300 each | 27 to 299 | all | 0 to 1 | 0 | 0 or 1 |
| local-order | F_2 / F_3 | 6 | 20 000 | 18 641 / 18 370 | all | 104 / 96 | 0 | 0 or 1 |
| local-order | F_5 | 7 | 4 000 | 7 490 | 7 490 | 126 | 0 | 0 or 1 |
| two-graph (A_3) | F_2 | 4, 5, 6, 7 | 300, 300, 300, 100 | 300, 900, 1 800, 1 000 | all | 155, 460, 917, 510 | 0 | 0 or 1 |
| two-graph | F_3 | 4, 5, 6 | 300 each | 300, 900, 1 800 | all | 0 | 0 | 0 |
| separation (A_4), no reversal | F_2, F_3, F_5, Q | 4 | 300 each | 300 each | 300 each | 94 each | 0 | 0 or 1 |
| separation, reversal | F_2 | 5 | 300 | 900 | 900 | 298 | 0 | 0 or 1 |
| separation, reversal | F_3, F_5, Q | 5 | 300 each | 900 each | 602 each | 0 | **298 each** | 0 or 1 |

Seeds: 7 (A_1, K = 4, 5, 6), 41, 42 (A_1, K = 7, 8), 11, 21, 22, 23 (A_2), 13, 43 (A_3), 31, 32 (A_4). Runs over
several fields with the same seed use the same random structures; so the counts over different fields are not
independent samples. The first run with
seed 1 (A_1, K = 4, F_2 and F_3, 200 trials; A_4 reversal, F_2 and F_3) gave the same picture: 200 of 200 for A_1; for
A_4 with reversal over F_3, 80 failures, exactly the 80 trials with an odd square.

**Reading.** For A_1, A_2 and A_3 the action of Aut(A) on BLin_F(Q) / Cog_F(Q) is trivial on all tested vectors, as
Steps 1 to 3 predict. For A_4 with a reversal, the action is -1 in characteristic other than 2 (Proposition 5.4 (d)
of `proof/02-gaps.md`), so pi(v) - v is not in Cog exactly when v is not; this is the failure of Step 3. In
characteristic 2 the action is trivial again. A computation is evidence, not a proof; the windows have at most 16
points.

### 6.2 Fresh instances for d = 3

Main crate (`target/release/local_coefficients run THEORY --d 3 ...`), new seeds:

| Arguments | instances | proper | Certificate | Evans | not exact | undecided | seconds |
|---|---|---|---|---|---|---|---|
| `permutation --field 2 --gen 4 --test 5 --max-generators 60 --max-tests 20 --seed 808` | 1 320 | 521 | 1 191 | 129 | 0 | 0 | 0.4 |
| `permutation --field 2 --gen 4 --test 5 --max-generators 400 --max-tests 60 --seed 811` | 16 200 | 6 040 | 14 358 | 1 842 | 0 | 0 | 5.5 |
| `permutation --field 3 --gen 4 --test 5 --max-generators 300 --max-tests 40 --seed 812` | 12 240 | 4 693 | 10 489 | 1 751 | 0 | 0 | 8.5 |
| `permutation --field 2 --gen 5 --test 6 --sets 40 --max-tests 30 --seed 813` | 1 200 | 1 152 | 611 | 589 | 0 | 0 | 96.0 |
| `partial-order --field 2 --gen 4 --test 5 --max-generators 400 --max-tests 60 --seed 821` | 24 420 | 7 399 | 21 298 | 3 122 | 0 | 0 | 15.3 |
| `partial-order --field 3 --gen 4 --test 5 --max-generators 300 --max-tests 40 --seed 822` | 12 280 | 3 592 | 10 708 | 1 572 | 0 | 0 | 17.6 |
| `tournament --field 2 --gen 4 --test 5 --max-generators 200 --max-tests 30 --seed 831` | 6 240 | 1 478 | 5 530 | 710 | 0 | 0 | 5.5 |

`examples/ramsey_r4` with `SHORT_LIMIT=5000 WINDOW_LIMIT=50000 OMEGA_WINDOWS=300`:
`run three-orders 3 2 6 12 uniform 91 one 50000` (L3, d = 3, F_2, structures with 6 points): 26 informative
instances, 4 Certificate, 22 Evans, 0 Counterexample, 0 Undecided, 55 seconds. L3 is a Ramsey structure with no
algebraicity and least supports (`proof/09-least-supports.md`, row 8a) that no proof except Chapter 4 covers.

The status "Evans" uses Eva26, Theorem 2.8, and the Ramsey property; it is not independent of the method of
`lem:fixed-classes`. The status "Certificate" uses no assumption. The structures of the main crate are also covered
by `cor:four-structures` (permutation, partial order) and by YBK26 with `rmk:ordered-tournament` (tournament).

## 7. Repairs (exact replacement text)

All replacements keep the style of the note. None of them changes a statement or a proof that the theorem uses.

**R1 (E1, `eg:ramsey-main`, lines 904-908).** Replace

    Let $D \supseteq \{1, 3\}$ be finite. Choose
    $b_1 > 1$ and $b_2 > 3$ such that no element of $D$ lies between $1$
    and $b_1$ or between $3$ and $b_2$. As in \cref{eg:duo-orbit},
    $(b_1, b_2)$ is a switch of $(1, 3)$ over $D$, and
    $\bigl((1, 3), (b_1, b_2)\bigr) \in \Delta$.

by

    Let $D \supseteq \{1, 3\}$ be finite. Choose $b_1 \notin D$ and
    $b_2 \notin D$ with $b_1 > 1$ and $b_2 > 3$ such that no element of
    $D$ lies between $1$ and $b_1$ or between $3$ and $b_2$. Then
    $b_1 < 3$, since $3 \in D$. The map that fixes
    $(D \setminus \{1\}) \cup \{b_2\}$ and sends $1$ to $b_1$ preserves
    $<$. So does the map that fixes $(D \setminus \{3\}) \cup \{b_1\}$
    and sends $3$ to $b_2$. Since $\Ord$ is homogeneous, they extend to
    automorphisms $\pi_1$ and $\pi_2$. So $(b_1, b_2)$ with $\pi_1, \pi_2$
    is a switch of $(1, 3)$ over $D$, and
    $\bigl((1, 3), (b_1, b_2)\bigr) \in \Delta$.

**R2 (E1, `eg:generic-slice-replacement` (1), lines 800-803).** Replace

    Let $D \supseteq \{1, 3\}$ be finite, and choose
    $c' > 1$ such that no element of $D$ lies between $1$ and $c'$. As
    in \cref{eg:duo-orbit}, $c'$ is a switch of $1$ over $D$, and
    $c' < 3$.

by

    Let $D \supseteq \{1, 3\}$ be finite, and choose $c' \notin D$ with
    $c' > 1$ such that no element of $D$ lies between $1$ and $c'$.
    Then $c' < 3$, since $3 \in D$. As in \cref{eg:duo-orbit}, $c'$ is a
    switch of $1$ over $D$.

The same change ("choose $b' \notin D$ with $b' > a$ such that ...") is needed in `eg:duo-orbit` of Chapter 3.

**R3 (E2, `eg:generic-slice-replacement`, lines 822-825).** Replace the last sentence by

    In the same way, for every atom $z$ of $v$, the twin rule of
    \cref{eg:twin-rule} for $z$ gives an automorphism that moves $z$ to a
    point of $\tau(D_0)$, fixes the other atoms, and changes $v$ by a
    linear combination of cogs. For $z \in \{1, 2, 3\}$, the set
    $\tau(D_0)$ is the open interval between $z$ and $z + 1$. For
    $z = 4$, it is the set of all $y > 4$.

**R4 (E3, `rmk:ramsey-main` (2), lines 944-949).** Two options.

*Minimal option.* Replace the last sentence by

    By \cref{eg:fixed-classes-fails}, the conclusion of
    \cref{lem:fixed-classes} fails for the structure $\A_1$ of
    \cref{rmk:conj-false}.

*Strong option* (it proves what the draft claims). Replace the last sentence by

    The structure $\A_1$ of \cref{rmk:conj-false} shows that the use in
    Step~4 is necessary. The structure $\A_1$ has no algebraicity and has
    least supports (file \texttt{proof/\allowbreak 08-check-A.md},
    Lemma~6.2). For every non-empty finite set $X \subseteq \A_1$, the
    group $\Aut(\A_1/X)$ is extremely amenable (file
    \texttt{proof/\allowbreak 08-check-D.md}, Section~2.1). So the proof
    of \cref{thm:ramsey-main} works for $\A_1$ if $S \neq \emptyset$.
    Let $S = \emptyset$ and $Q = \binom{\A_1}{2}$. Then Steps~1 to~3
    work, and they show that $\pi(v) - v \in \Cog_\F(Q)$ for every
    $\pi \in \Aut(\A_1)$ and every $v \in \BLin_\F(Q)$. But
    $\BLin_\F(Q) \neq \Cog_\F(Q)$. Otherwise \cref{cor:degree-one} and
    \cref{prop:reconstruction} give $W = \widehat W$ for every
    equivariant subspace $W \subseteq \Lin_\F \binom{\A_1}{2}$, and this
    contradicts \cref{rmk:conj-false}. So Step~4 fails for $\A_1$.

**R5 (E3, `rmk:chap-ramsey`, lines 34-36).** Replace

    \Cref{eg:fixed-classes-fails} shows that Step~(3) fails without the
    Ramsey property. \Cref{eg:support-fails} shows that Step~(2) fails
    without least supports.

by

    \Cref{eg:fixed-classes-fails} shows that \cref{lem:fixed-classes},
    which Step~(3) uses, fails without the Ramsey property.
    \Cref{eg:support-fails} shows that \cref{lem:support}, which
    Step~(2) uses, fails without least supports.

With the strong option of R4, one can add: "For the structure $\A_1$ of \cref{rmk:conj-false}, Steps~(1) and~(2)
work and Step~(3) fails (\cref{rmk:ramsey-main})."

**R6 (N2, `eg:support-fails`, line 365).** Replace "So $K$ satisfies the hypotheses of \cref{lem:support}." by
"So $K$ satisfies all hypotheses of \cref{lem:support} except least supports."

**R7 (N1, `eg:fixed-classes-fails`, lines 250-251).** Replace "Such points exist, since $\A_1$ is homogeneous." by
"Such points exist, since the finite structure $(\{p, a', b', c'\}, C_L, <)$ is in the age of $\A_1$ (cf.\
\cref{rmk:conj-false})."

**G1 (optional generalisation, `lem:generic-slice-replacement`).** The proof uses no algebraicity and the extreme
amenability of Aut(A/S u {z}) only in its fourth sentence, to get a twin rule. Stating the lemma with "Let $\tau$ be
a twin rule for $z$ over $S$" in place of these two hypotheses, and adding "By \cref{lem:twin-rule-exists}" in Step 2
of the proof of `thm:ramsey-main`, isolates the use of the Ramsey property and makes Sections 2.1 to 2.3 of this
report direct applications of the lemma (explicit twin rules exist there).

## 8. Readability

- **R-1 (step numbering).** `rmk:chap-ramsey` has Steps (1) to (3); the proof of `thm:ramsey-main` has Steps 1 to 4,
  and its Steps 2, 3, 4 are the Steps (1), (2), (3) of the remark. The proof says "It follows the three steps of
  `rmk:chap-ramsey`", and `rmk:ramsey-main` (2) uses the numbering of the proof. Better: name the steps of the proof
  "Step~1: $K$ is a group", "Step~2 (Step~(1) of \cref{rmk:chap-ramsey})", and so on, or merge Step 1 into Step 2 of
  the proof so that both have three steps.
- **R-2.** `eg:fixed-classes-fails` computes phi(t(a', b', c')) with a special apex p. A shorter route is the identity
  phi(t(x, y, z)) = 1 if (x, y, z) is in R and 0 otherwise, which is the computation of item 4 of Section 3.1 for any
  apex; if the note adds it to `rmk:conj-false`, the configuration with L is not needed.
- **R-3.** In the proof of `lem:twin-rule-cogs` (b), the sets D_1 = (D' \ {a_j}) u b'' and D_2 = D'' \ {b''_j} are
  easier to read as D'' \ {a_j} and D'' \ {b''_j}, since a_j is not an entry of b'' (same as referee B, R4).
- **R-4.** In `rmk:ramsey-main` (1), "a tuple whose entries are the atoms of a balanced vector" should be "a tuple
  whose entries are the points of $S$ and the atoms of a balanced vector".
- **R-5.** In `eg:support-fails`, the group K is the stabiliser of a class, not the group K of the proof of
  `thm:ramsey-main`. One sentence at the end of the first paragraph would prevent the confusion: "This group $K$ is
  not the group $K$ of the proof of \cref{thm:ramsey-main}."

## 9. What I did not check

- The proofs of least supports for A_1, A_2, A_3 (`proof/08-check-A.md`, Lemma 6.2; `proof/09-least-supports.md`,
  Proposition 4.1) beyond Step 1 of the first one; the extreme amenability of point stabilisers of A_2 and A_3 (not
  needed: explicit twin rules exist).
- The proof of `proof/02-gaps.md`, Corollary 4.9 (the reduct method of Section 6.1), beyond the two inclusions
  W_A = W_B and the homogeneity of the reduct of two linear orders to a circular order, which I re-derived. The
  computations for A_2 also rest on `proof/02-gaps.md`, Theorem 4.4 (the main step for two linear orders with
  colours), which I did not check; those for A_1 and A_4 rest on `cor:four-structures` of the note, and those for
  A_3 on YBK26, Theorem 8.14.
- The proof of Bodirsky's Theorem 1.3 (I read the statement only).
- The citations of `thm:kpt` beyond the statements (KPT05, Theorem 4.8; BPT13, Lemma 13; Eva26, Theorems 1.7 and
  1.8); referee C checks them.
