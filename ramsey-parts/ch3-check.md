# Referee check of Chapter 3, "The proof" (ramsey-parts/ch3.tex)

Referee: the adversarial referee of Chapter 3. This file is the log of the
check. Section 0 is the table of verdicts. Sections 1 to 6 give the details.
All changes were made directly in ch3.tex; the header comment of ch3.tex
lists them too. No change of bib-ch3.tex was needed (the chapter cites only
keys of bib.tex; no file bib-ch3.tex exists).

## 0. Table of the items of the chapter

Verdicts: "correct" = checked, no change; "repaired" = a defect was found
and repaired in ch3.tex; "open" = not repaired (see Section 6).

| Item | Kind | Verdict | What was checked / what was changed |
|---|---|---|---|
| rmk:chap-proof | new | correct | The three steps agree with rmk:plan of ch1.tex; the sections named do what the remark says. |
| conv:topology | carried (items (2), (4) new) | repaired | Item (4) defined "fixes" a second time (conv:parameters (1) of ch2.tex defines it). Now (4) defines "moves" only and points to conv:parameters (1). |
| defn:extremely-amenable | carried | correct | Identical to the seed. Citation Eva26 Section 1.3 and KPT05 Section 1 verified in the downloaded texts. |
| eg:extremely-amenable | carried | repaired | The sentence "This is a continuous action" had no proof (the writer flagged this). Added: the proof that it is continuous (the value of pi'.L at (c, d) depends only on L at (pi^{-1}(c), pi^{-1}(d)) for pi' near pi). The rest checked: Y closed, action well defined, no fixed point. |
| thm:kpt | carried | correct | Identical to the seed. KPT05 Theorem 4.8 (the implication (ii) to (i)) and BPT13 Lemma 13 verified in the downloaded texts (dl/kpt/kpt.txt lines 1100-1114, dl/bpt/bpt.txt line 381). |
| lem:character | new (Step 1 of the source proof of lem:fixed-classes) | correct | Statement and proof checked: f exists (U is a subspace, v not in U); psi is well defined and additive in both cases, psi(1) is not 0; g exists (F is a P-vector space); chi = psi g f is additive, 0 on U, chi(v) = psi(1). |
| lem:invariant-additive | new (the computation of Step 4 of the source proof) | correct | Uses pi(lambda a) = lambda pi(a) and additivity; chi(0) = 0 since chi is additive. |
| lem:fixed-classes | carried (proof split) | repaired | The split is faithful (diff against the seed). The continuity argument ended with the map on one open set N x T^M; added the sentence that these open sets cover Gamma x T^M. The action is an action ((pi pi').chi = pi.(pi'.chi) checked). |
| eg:fixed-classes | new | correct | Recomputed: rho_1(v), rho_2(v), rho_1(v) - rho_2(v) = v, v = (rho_1(v) - v) - (rho_2(v) - v); item (2) uses additivity and one value of chi on Q. The writer's program checks it too. |
| eg:circular-subspace | new | repaired | (a) phi was written as the sum of a set of values (a set collapses equal values); now a sum over pairs. (b) The two facts cited from proof/04-refutation-nonfree.md (phi does not depend on p; phi(t(a,b,c)) = [(a,b,c) in R]) are now proved in the text, from the identity eq:circular-identity (new item (3)), which is proved from the indicator formula [(x,y,z) in C_L] = s(x,y) + s(y,z) - s(x,z). The file is still cited (Notation 2.1, Lemmas 2.3, 2.4, 4.2, Theorem 5.3; I read them: the statements agree). (c) The equivariance of D and the invariance of phi now have explicit arguments. (d) The last sentence refers to eg:ramsey-needed of Chapter 4, which proves W != D and local closure = D, instead of "cf. sec:hypotheses". |
| eg:fixed-classes-fails | carried | repaired | The four points p < a' < b' < c' are replaced by three points a' < b' < c' with (a',b',c') not in R (shown from the definition of C_L); phi(t(a',b',c')) = 0 then follows from eg:circular-subspace (5). References to items (4), (5) of the old numbering changed to (5), (6). Recomputed: coefficients of v sum to 0, phi(v) = 1, pi(v) - v in W. |
| lem:support | carried | repaired | Statement and proof identical to the seed. The overview used the undefined word "stabiliser"; now "the set of all automorphisms pi with pi(C) = C". Citations (cf.) Eva26 Section 1.3 and BKL14 Fact 9.2 verified (dl/bkl/bkl.txt line 1305). |
| eg:support | new | correct | The claim (Aut(Ord/T') in K and z in T' imply Aut(Ord/T' minus {z}) in K) proved by hand in all three cases pi(z) = z, pi(z) > z, pi(z) < z; the reduction to h_z(z) > z; the four applications; the class C for Aut(Ord/{4}) and its least support {4}. |
| eg:support-fails | carried | repaired | Mathematics identical to the seed. The pointer to "Example 2.17 of the note" is replaced by a reference to eg:least-supports-needed of Chapter 4, which treats (Q, E, <) for d = 1. |
| defn:twin-pair | carried | correct | The side fact of the source is now rmk:twin-pair. |
| eg:twin-pair | carried | repaired | Moved directly after defn:twin-pair (house style: a definition is followed by an example). It used (tp1) of the remark; now it argues with defn:duo-orbit directly. |
| rmk:twin-pair | new | correct | The equivalence checked in both directions with defn:duo-orbit, defn:switch (m = 1) and lem:duo-orbit-one-pair; the consequences z' != z, z' not in S. Now placed after eg:twin-pair; one sentence added that says that (tp1) fails in eg:twin-pair. |
| defn:slice | carried | correct | Identical to the seed. |
| eg:slice | carried | correct | Now with the numbers 1, 2, 3, 4; recomputed (slices at (2,3) and (2,4), v = I_3(w) - I_4(w)). |
| lem:slice | carried | correct | The expanded proof of (3) checked: j' != i; c is I_z(t) o delta_{j'} for t o delta_j = s; the bijection; c in Q o delta_{j'}; the display; the last sentence on Inj(m-2, m-1). |
| eg:slice-lemma | new | correct | Recomputed: j = j' = 1, s = (), c = (3), w_{delta_1}() = v(1,3) + v(2,3) = 0. |
| defn:twin-rule | carried | correct | Identical to the seed. |
| eg:twin-rule | carried | correct | Identical to the seed (plus a pointer to eg:structures). |
| eg:twin-rule-graph | carried | repaired | The direct argument for arity 2 replaces lem:binary (checked). The structure Y on D + {*} did not say that its first relation is symmetric; now it does, and the text says why Y embeds (defn:binary-relations, eg:test-structures (1)). (t2)-(t4) checked. |
| lem:twin-rule-exists | carried | repaired | Proof identical to the seed; added, as in lem:fixed-classes, that the open sets N x Y cover Gamma x Y. Steps 1-4 re-checked (closedness of Y_0, finite intersection property, the action, (t4) from the fixed point). |
| lem:twin-rule-pairs | carried | correct | Proof checks (tp1) and (tp2); identical mathematics. |
| eg:twin-rule-exists | new | correct | Verified: the orbits of Aut(Ord/D) on Q minus D are the open intervals; (t2) holds for D iff tau(D) is one of the two intervals at z; (t3) forces one side for all D; both functions are in Y_0 and are fixed points; the twin pairs lie in Delta_+ and Delta_-. |
| lem:twin-rule-switch | new (part (b) of the source proof of lem:twin-rule-cogs) | repaired | Proof checked step by step against the seed (rho for position i; D_1, D_2 contain S + {z}; pi_j(D_2) = D_1; (t4), (t1); kappa_j pi_j satisfies (sw1)-(sw3)). The statement now says that the switch is with respect to S + {z} and the conclusion with respect to S (defn:switch needs the set). |
| lem:twin-rule-cogs | carried (part (b) moved to lem:twin-rule-switch) | correct | The reference to lem:slice-replacement is gone; parts (a), (b), (c), lem:duo-orbit-one-pair and the formula checked (the mixed tuples for i in K and i not in K; the sets K' are counted twice). |
| eg:twin-rule-cogs | new | correct | Recomputed: the duo orbit of Theta; tau(D_0) = (3, infinity); cog((1,3),(2,4)) = I_3((1)-(2)) - I_4((1)-(2)) = v; the four mixed tuples; pi_1, pi_1(4) = 5, D_1 = {2,3}, kappa_1, kappa_1 pi_1 fixes every x >= 3 and maps 1 to 2; (sw1)-(sw3). |
| lem:generic-slice-replacement | carried | correct | Identical mathematics; the pointer says "two vectors" (eg:generic-slice-replacement has items (1)-(5)). |
| fig:twin-rule | carried | correct | Identical to the seed. |
| eg:generic-slice-replacement | carried (item (5) new) | correct | Items (1)-(4) as in the seed. Item (5) recomputed: u is balanced; J = {1, 2}; w_2 = (2) - (1), w_1 = (5) - (4); h(u) - u = cog((1,3),(2,7/2)) + cog((3,4),(7/2,5)) (all eight terms compared). |
| eg:generic-slice-replacement-graph | new | correct | Verified: Q is one orbit; tau(D_0) for D_0 = {a, b}; h from (t2); (a, z') a twin pair by lem:twin-rule-pairs; h(v) - v = -cog(a, z'); no automorphism fixes b and maps a to a non-neighbour of b. |
| thm:ramsey-main | carried | correct | Statement identical (plus a pointer to defn:no-algebraicity); proof identical, with rmk:plan in place of rmk:chap-ramsey. |
| eg:ramsey-main | carried | correct | The BKL14 explanation of least supports for Ord is now eg:least-supports (1) of Chapter 1; the direct proof that Delta is a duo orbit is now eg:twin-rule-cogs (2); the four steps point to eg:support and eg:fixed-classes. |
| Proof of thm:main | new (cor:ramsey-main of the seed) | correct | thm:ramsey-main with S empty gives the hypothesis of prop:reconstruction for every m in {1, ..., d} (conv:parameters (3)); the second claim of thm:main is defn:local-closure. |

## 1. Fidelity (carried-over items)

Method: each carried-over environment with its proof was extracted from
the seed (scratchpad rls-seed/ch3-seed.tex) and from ch3.tex and compared
with diff -w. The differences are:

- conv:topology: items (2) (the word "additive") and (4) are new; a
  pointer to Eva26 Section 1.3 is added. No change of the mathematics.
- eg:extremely-amenable: the proof of continuity is new (referee).
- lem:fixed-classes: Step 1 of the source is lem:character; the
  computation of Step 4 is lem:invariant-additive; the steps are
  renumbered; one sentence on the open cover is new (referee). The
  statement is identical.
- eg:fixed-classes-fails: see Section 0; the vector v and the argument are
  the same, except that the triple (a', b', c') with (a', b', c') not in R
  is found directly, and phi(t(a', b', c')) = 0 comes from
  eg:circular-subspace (5).
- lem:support: identical statement and proof; one word in the overview.
- eg:support-fails: identical, except the last sentence.
- defn:twin-pair, rmk:twin-pair: the side fact of the source definition
  is the remark (conditions (tp1), (tp2)); the equivalence is correct.
- eg:twin-pair: the reason why (1, -1) is not a twin pair is spelled out.
- eg:slice: concrete numbers.
- lem:slice: the proof of (3) is expanded (the tuple s ranges over
  Theta o delta_j; the bijection between the two index sets is stated;
  the last sentence names Inj(m-2, m-1)). Correct.
- eg:twin-rule-graph: the direct argument for arity 2 (correct), the
  structure Y (repaired), and a reworded last sentence.
- lem:twin-rule-exists: identical, plus the open-cover sentence (referee).
- lem:twin-rule-pairs: the proof names (tp1) and (tp2).
- lem:twin-rule-cogs: the overview is new; part (b) is
  lem:twin-rule-switch (with b, pi_j, y for b'', pi''_j, z''); the
  abbreviations \hat a, \hat b, \hat Delta are replaced by I_z(a),
  I_{z'}(b), Delta_Q; the formula is proved with a displayed case
  distinction. The mathematics is the same; the reference to Lemma 3.42 of
  the note (lem:slice-replacement) is gone, and nothing depends on it.
- lem:generic-slice-replacement: identical ("two vectors" in the pointer).
- eg:generic-slice-replacement: item (1) points to eg:twin-rule-cogs (1)
  for the duo orbit (which contains the argument of the source); item (4)
  is the last paragraph of the source; item (5) is new.
- thm:ramsey-main: identical (plus one pointer); rmk:plan replaces
  rmk:chap-ramsey.
- eg:ramsey-main: see Section 0.
- Proof of thm:main: the proof of cor:ramsey-main of the seed, for thm:main.

Nothing that a later statement needs was dropped: the proof of thm:main
uses thm:ramsey-main, prop:reconstruction, conv:parameters (3) and
defn:local-closure; thm:ramsey-main uses lem:cogs, lem:projections (3),
thm:kpt, lem:generic-slice-replacement, lem:support, lem:fixed-classes;
these use lem:twin-rule-exists, lem:twin-rule-pairs, lem:slice,
lem:twin-rule-switch, lem:twin-rule-cogs, lem:character,
lem:invariant-additive, lem:finitely-many-orbits, lem:switch,
lem:duo-orbit-one-pair, rmk:supports, defn:least-supports. All are in the
document.

## 2. New text

Every new example was recomputed by hand (Section 0 says what). The
writer's program experiments/local-coefficients/examples/doc16_ch3_examples.rs
was read (it checks eg:fixed-classes, the identity of eg:circular-subspace
on all 720 linear orders of 6 points, eg:support (one step),
eg:slice, eg:slice-lemma, eg:twin-rule-exists, eg:twin-rule-cogs,
eg:generic-slice-replacement (1)-(3) and (5)) and run: it passes. The new
lemmas lem:character, lem:invariant-additive, lem:twin-rule-switch are
faithful splits of the source proofs; their statements are what the
callers need (lem:fixed-classes uses lem:character for chi_0 and
lem:invariant-additive for the fixed point; lem:twin-rule-cogs (b) uses
lem:twin-rule-switch with D', b'', z'').

The new proofs in eg:circular-subspace:

- Indicator formula: for a linear order L on X and distinct x, y, z in X,
  [C_L(x, y, z)] = s(x, y) + s(y, z) - s(x, z) with s(x, y) = [x L y].
  Checked on the six orders: x L y L z: 1 + 1 - 1 = 1; y L z L x:
  0 + 1 - 0 = 1; z L x L y: 1 + 0 - 0 = 1; x L z L y: 1 + 0 - 1 = 0;
  y L x L z: 0 + 1 - 1 = 0; z L y L x: 0 + 0 - 0 = 0. This is Lemma 4.2
  of proof/04-refutation-nonfree.md.
- Identity eq:circular-identity: [pbc] - [pac] + [pab] = [abc] for distinct
  p, a, b, c. With the formula, the left side is (s(p,b) + s(b,c) - s(p,c))
  - (s(p,a) + s(a,c) - s(p,c)) + (s(p,a) + s(a,b) - s(p,b)) = s(b,c) -
  s(a,c) + s(a,b) = [abc]. It needs that R restricted to {p, a, b, c} is a
  circular order, which holds by eg:test-structures (4).
- Independence of p (Lemma 2.3 of the file): for p < q below the atoms
  and a pair (a, b), the identity for (p, q, a, b) gives [pab] - [qab] =
  [pqb] - [pqa]; summing v(a, b) times this over the pairs and grouping by
  the point b = x and the point a = x gives
  sum_x [pqx] (s_x(v) - r_x(v)) = 0 for v in D.
- phi(t(a, b, c)) = [abc] (Lemma 2.4 (a) of the file): the left side of
  the identity with the point p < a.
- Invariance (Lemma 2.4 (b)): computed with the point pi(p).

## 3. Self-containedness

- All references of ch3.tex point to labels of the outline or of ch3.tex
  (checked with grep against the outline list and the labels of ch1.tex,
  ch2.tex, ch4.tex). The references to Chapter 4 are eg:ramsey-needed and
  eg:least-supports-needed (both in ch4.tex, Section sec:hypotheses, as of
  the day of this check). The former references to sec:hypotheses and to
  "Example 2.17 of the note" are gone.
- No reference to conj:*, defn:instance, lem:binary, defn:pair-types,
  lem:slice-replacement, rmk:chap-ramsey, cor:ramsey-main, tab:list,
  row:* remains (grep).
- The proof of thm:main does not depend on pointers to the note or to the
  files proof/*.md. The only pointers to files are in
  eg:circular-subspace (an example of failure; its facts are now also
  proved in the text) and, through eg:test-structures (4) of Chapter 1,
  the existence of A_1.
- Terms: "additive", "open", "action", "continuous", "fixed point",
  "extremely amenable", "moves", "twin pair", "atom at position i",
  "position", "slice", "partners", "twin rule" are defined in this
  chapter before use. Standard topological terms (product topology,
  closed, compact, Hausdorff) are used as in the note. The proof of
  thm:kpt uses the terms "Fraisse order class" and "Fraisse limit" of
  KPT05 to explain the citation (as the note does; left as is).
- New labels of this chapter do not occur in experiment.tex (checked with
  grep): lem:character, lem:invariant-additive, lem:twin-rule-switch,
  rmk:chap-proof, rmk:twin-pair, eg:fixed-classes, eg:circular-subspace,
  eg:support, eg:slice-lemma, eg:twin-rule-exists, eg:twin-rule-cogs,
  eg:generic-slice-replacement-graph, eq:circular-identity, chap:proof.
  The labels eq:support-class, eq:twin-rule-cog and the section labels
  are carried over with their items.

## 4. House style

- Every definition is followed by an example: defn:extremely-amenable ->
  eg:extremely-amenable; defn:twin-pair -> eg:twin-pair (repaired: the
  remark came between them); defn:slice -> eg:slice; defn:twin-rule ->
  eg:twin-rule.
- No text between numbered statements: checked (the figure is a float).
- Each proof starts with a high-level description: checked for all
  lemmas, the theorem and the proof of thm:main.
- Displays: the two inline formulas that produced overfull boxes after the
  repairs (the definition of t(a, b, c) and pi(v)(pi(a), pi(b)) = v(a, b))
  are now displays. No overfull box remains (log of only-ch3 and of
  main.tex).
- Simple Technical English: no contractions; short sentences; one word for
  one meaning ("stabiliser" removed; "fixes" defined once).
- (U5): the techniques have examples with explicit points: slices
  (eg:slice, eg:slice-lemma), twin pairs (eg:twin-pair), twin rules
  (eg:twin-rule, eg:twin-rule-graph, eg:twin-rule-exists), the switch and
  the formula of lem:twin-rule-cogs (eg:twin-rule-cogs), the move of one
  atom (eg:generic-slice-replacement, with fig:twin-rule, and the graph
  example), the group K and the support lemma (eg:support,
  eg:support-fails), the fixed-point lemma (eg:fixed-classes,
  eg:fixed-classes-fails), the whole proof (eg:ramsey-main). All use the
  running vector (1,3) - (1,4) - (2,3) + (2,4) where possible.

## 5. LaTeX

- only-ch3.tex compiles twice without error (exit 0); the only warnings
  are the expected undefined references to other chapters and underfull
  boxes inside bib.tex. No overfull box in the chapter. No label is
  defined twice.
- main.tex (all four chapters) compiles; no undefined reference, no
  overfull box; the missing citations are keys of bib-ch4.tex, which
  main.tex does not input (not a defect of Chapter 3). Chapter 3 is on
  pages 43-66 of that run (24 pages, the last one partly filled).
- Inline formulas cannot break across lines (relpenalty and binoppenalty
  are 10000 in the drivers), and no overfull box remains.

## 6. Open issues

1. Length. Chapter 3 has 24 pages in the merged document (target of the
   writer: 18 to 21). I did not cut content, since the examples are
   required by (U5) and the new proofs in eg:circular-subspace make the
   example independent of the file proof/04-refutation-nonfree.md. If the
   document must be shorter, these items can go without loss for the
   proof of thm:main: eg:twin-rule-exists (one page), item (5) of
   eg:generic-slice-replacement, eg:generic-slice-replacement-graph, item
   (2) of eg:fixed-classes, and the last sentences of eg:support (from
   "For example, the group Aut(Ord/{4}) ...").
2. Cross-chapter references. The chapter refers to eg:ramsey-needed and
   eg:least-supports-needed of Chapter 4, and to the item numbers
   eg:test-structures (1), (2), (4), eg:least-supports (1), (2),
   eg:ramsey-class (1), (2), rmk:supports (1)-(3), lem:extension (1),
   conv:parameters (1), (3), (8), eg:balanced (1), (2), eg:switch (2) of
   Chapters 1 and 2. If these change, Chapter 3 needs the same change.
3. The proof of thm:kpt (carried over) explains the citation with the
   terms "Fraisse order class" and "Fraisse limit" of KPT05, which the
   document does not define. The claim of the theorem rests on the two
   cited results; I verified them in the downloaded texts.
4. eg:extremely-amenable uses Aut(Eq), which is not a structure A of the
   document after conv:linear-order; the example says that the open sets
   are "defined as in conv:topology (1)". Carried over from the note.
