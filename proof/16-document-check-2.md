# Check 2 of the document ramsey-least-supports.tex (whole document)

Status of this report: FINISHED (2026-12-08).

Object: `/home/user/spaces_with_atoms/ramsey-least-supports.tex` (version of
2026-12-08, 5304 lines, 88 pages, four chapters). Referee: independent
referee of the merged document. Lens: the reader and the sources. I did not
edit the document.

**Main steps of the check.**
(1) I read the document from start to end, and I checked every proof step by
step. (2) I recomputed every example by hand, and I ran the four programs
`doc16_ch1_examples.rs` to `doc16_ch4_examples.rs` (all checks pass).
(3) I checked the house rules on every numbered statement, with scripts for
the rules that a script can test. (4) I checked every citation in the
downloaded texts, and every pointer to a file `proof/*.md` and to the note
`experiment.tex`, at the place that the document names. (5) I compiled the
document, and I searched the PDF text. (6) I applied all repairs of Section 1
to a scratch copy (except the optional D11) and compiled it: 90 pages, no
overfull box, no undefined reference, no text outside a numbered environment.

**Result.** I found no wrong statement and no gap in a proof. The proof of
`thm:main` is complete and does not depend on a pointer to the note or to a
file. All examples are exact. All citations with a downloaded source say what
the document says, with the numbers that the document gives; this includes
the nine citations of [Pon26], which the merge left unverified (the text of
[Pon26] is in the scratchpad, see Section 3). The defects are of four kinds:
one word used before its definition (D1), inexact pointers and quotations
(D2 to D7), one definition without an example and gaps in the examples for
(U5) (D8, D10), and wording (D9, D11 to D17). Section 1 gives the exact new
text for each.

Numbers of statements are those of the current version (aux file of my run).

---

## 0. Table of all numbered statements

Verdicts: *correct*; *correct after repair* (the mathematics is right, the
text needs the repair of Section 1 that is named); *wrong*; *unverified*. No
statement has the verdict *wrong*. "Recomputed" means: I recomputed the
example by hand with the points of the text.

### Chapter 1

| no. | label | verdict | reason |
|---|---|---|---|
| 1.1 | rmk:intro-result | correct | agrees with 1.51, 1.55, 1.57, 1.61 |
| 1.2 | eg:intro-smallest | correct | recomputed; the three pairs (E_1, E_0) are those of 1.58 |
| 1.3 | rmk:intro-hypotheses | correct | agrees with 1.37, 1.39, 1.43 and Table 1.1 |
| 1.4 | rmk:intro-sources | correct | [YBK26] Thms 7.3, 8.14, Section 8, App. F; [Pon26] Sections 2, 6; [Eva26] Prop. 2.5, Thm 2.8; [KPT05] Thm 4.8: all read |
| 1.5 | rmk:intro-organisation | correct | agrees with the contents |
| 1.6 | rmk:intro-origin | correct after repair (D4) | the section numbers of the note are right (aux file of the note); but five statements with a proof are not in the note |
| 1.7 | defn:relational-structure | correct | definition |
| 1.8 | rmk:finitely-many-relations | correct | |
| 1.9 | conv:underlying-set | correct after repair (D1) | the word "moves" belongs here |
| 1.10 | eg:structures | correct | |
| 1.11 | defn:automorphism | correct | |
| 1.12 | eg:automorphisms | correct | |
| 1.13 | defn:substructure | correct | |
| 1.14 | eg:substructures | correct | recomputed |
| 1.15 | defn:age | correct | |
| 1.16 | eg:ages | correct after repair (D12) | "respectively" is missing; as written, each substructure is in both ages |
| 1.17 | defn:isomorphism | correct | |
| 1.18 | eg:isomorphisms | correct | |
| 1.19 | defn:homogeneous | correct | |
| 1.20 | eg:homogeneous | correct | [KPT05] Section 2 and [Cam13] Section 1.5 read |
| 1.21 | conv:homogeneous | correct | |
| 1.22 | conv:function-on-tuples | correct | |
| 1.23 | defn:orbit | correct | |
| 1.24 | eg:orbits | correct | |
| 1.25 | defn:oligomorphic | correct | example 1.27 follows the theorem (order of the outline) |
| 1.26 | thm:homogeneous-oligomorphic | correct (cited) | [Cam13] Thm 4 and Section 1.10.1; [YBK26] Def. 2.1: read. Proof not in the document |
| 1.27 | eg:oligomorphic | correct | |
| 1.28 | defn:embedding | correct | |
| 1.29 | eg:embeddings | correct | recomputed |
| 1.30 | defn:isomorphic-structures | correct | |
| 1.31 | eg:isomorphic-structures | correct | |
| 1.32 | thm:fraisse-uniqueness | correct (cited) | [KPT05] Thm 2.2, [Cam13] Thm 3 (b): read |
| 1.33 | defn:binary-relations | correct after repair (D8) | no example follows; the term "comparable" is never used |
| 1.34 | conv:linear-order | correct | |
| 1.35 | lem:extension | correct | proof checked |
| 1.36 | eg:test-structures | correct | [KPT05] Section 6 (A) and the text before Thm 6.6; `proof/04-refutation-nonfree.md`, Lemmas 3.2, 5.1: read |
| 1.37 | defn:no-algebraicity | correct | |
| 1.38 | eg:no-algebraicity | correct | all five structures rechecked; for (3), convexity checked in the three positions of the new point |
| 1.39 | defn:least-supports | correct | [BKL14] Defs 4.3, 4.11 read |
| 1.40 | rmk:supports | correct | |
| 1.41 | eg:least-supports | correct | (1) to (3) recomputed; [BKL14] Example 4.12, Cor. 9.5 read; (4): Theorem 2.4 and Proposition 4.1 of `09-least-supports.md` and Sections 1.1, 2.4 of the judgement say what the text says |
| 1.42 | rmk:coordinate-equivalences | correct (pointer) | Lemma 1.40 of the note states this; I did not recheck its proof; not used |
| 1.43 | defn:ramsey-class | correct | |
| 1.44 | eg:ramsey-class | correct after repair (D15, style) | (1) ok; (2) recomputed, also by the program (31304 copies); (3): [KPT05] Thms 6.1, 6.2, 6.4, 6.6, Cor. 6.8 and the texts before them read |
| 1.45 | rmk:ramsey-kpt | correct after repair (D3) | the equivalence is right; the quoted definition of [KPT05] leaves out "hereditary" |
| Table 1.1 | tab:test-structures | correct | agrees with 1.38, 1.41, 1.44 |
| 1.46 | conv:vector-spaces | correct | |
| 1.47 | defn:lin | correct | [YBK26] Def. 4.1, [Pon26] Section 6.2 read |
| 1.48 | conv:formal-sums | correct | |
| 1.49 | eg:lin | correct | |
| 1.50 | rmk:tensor | correct | [YBK26] Remark 8.13 read |
| 1.51 | defn:equivariant | correct | |
| 1.52 | eg:eq-subspaces | correct | [YBK26] Example 4.2 read |
| 1.53 | defn:increasing-tuples | correct | |
| 1.54 | eg:increasing-tuples | correct | |
| 1.55 | defn:local-coefficients | correct | [YBK26] Def. F.1 read |
| 1.56 | eg:local-coefficients | correct after repair (D9) | recomputed: (0,0), (0,1), (0,-1) and (1,0,-1,0); "entries" must be "coordinates" |
| 1.57 | defn:local-closure | correct | [YBK26] Def. F.2 read |
| 1.58 | eg:conj-ord | correct | recomputed; [YBK26] Example 8.15 read |
| 1.59 | rmk:local-closure | correct | |
| 1.60 | eg:local-closure-pairs | correct after repair (D9) | recomputed, also v = t(1,3,4) - t(2,3,4) |
| 1.61 | thm:main | correct | the statement is the required text, word for word; proof in Section 3.5 |
| 1.62 | rmk:plan | correct after repair (D1) | uses "moves" before its definition |
| 1.63 | rmk:related | correct | [YBK26] Thms 7.3, 8.14, first lines of App. F.1; [Pon26] Thm 6.1; [Eva26] Thm 2.8; judgement, Section 0.2: read |

### Chapter 2

| no. | label | verdict | reason |
|---|---|---|---|
| 2.1 | rmk:chap-cogs | correct after repair (D14) | "S-orbits" before conv 2.2 without a pointer |
| 2.2 | conv:parameters | correct | |
| 2.3 | eg:parameters | correct | recomputed |
| 2.4 | lem:finitely-many-orbits | correct | proof checked |
| 2.5 | defn:balanced | correct | [YBK26] Section 8.1, [Pon26] Def. 2.1 read |
| 2.6 | eg:balanced | correct | recomputed; [Pon26] Example 2.2 contains this vector with the points 1, 2, 3, 4 |
| 2.7 | rmk:balanced | correct | |
| 2.8 | lem:projections | correct | proof checked; no example (D10 (c)) |
| 2.9 | defn:switch | correct | [YBK26] Remark 8.4 read |
| 2.10 | eg:switch | correct | recomputed, also the failure for (2, 6) |
| 2.11 | lem:switch | correct | proof checked |
| 2.12 | defn:duo-orbit | correct | [YBK26] Defs 8.3, 8.5; [Pon26] Defs 2.3, 2.4 read |
| 2.13 | eg:duo-orbit | correct | recomputed; [YBK26], the sentence after Def. 8.5, read |
| 2.14 | lem:duo-orbit-one-pair | correct | proof checked |
| 2.15 | lem:cogs | correct | proof checked; [YBK26] Claim 8.6, [Pon26] (5) read |
| 2.16 | eg:cogs | correct | recomputed |
| 2.17 | eg:duo-orbit-graph | correct | recomputed (four duo orbits of points); it gives no cog for m = 2 (D10 (b)) |
| 2.18 | rmk:duo-orbits-exist | correct (pointer) | Lemma 3.16 of the note states this; not used |
| 2.19 | lem:coefficient-spaces | correct | proof checked |
| 2.20 | conv:local-coefficients | correct | |
| 2.21 | lem:local-closure | correct | proof checked |
| 2.22 | eg:local-closure-ord | correct | recomputed; the program finds dimension 15 = 15 on the window {1, ..., 7} |
| 2.23 | lem:extraction | correct | proof checked, cases (a), (b) |
| 2.24 | eg:extraction | correct | recomputed |
| 2.25 | lem:balanced-local | correct after repair (D9) | proof checked; "component" must be "coordinate" |
| 2.26 | rmk:balanced-invisible | correct | |
| 2.27 | lem:lifting | correct | proof checked |
| 2.28 | eg:lifting | correct | recomputed |
| 2.29 | prop:reconstruction | correct | proof checked, also d = 0 |
| 2.30 | eg:reconstruction | correct | recomputed: u = w_1 + cog((1,3),(2,5)) |

### Chapter 3

| no. | label | verdict | reason |
|---|---|---|---|
| 3.1 | rmk:chap-proof | correct after repair (D1) | "moves" before its definition |
| 3.2 | conv:topology | correct after repair (D1) | item (4) moves to conv 1.9 |
| 3.3 | defn:extremely-amenable | correct | [Eva26] Section 1.3, [KPT05] Section 1 (D) read |
| 3.4 | eg:extremely-amenable | correct | action, continuity and the missing fixed point rechecked |
| 3.5 | thm:kpt | correct after repair (D5) | [KPT05] Thm 4.8, Def. 2.4, Section 4; [BPT13] Lemma 13; [Eva26] Thms 1.7, 1.8: read. The proof uses three terms of [KPT05] without their place |
| 3.6 | lem:character | correct | proof checked; no example (D10 (d)) |
| 3.7 | lem:invariant-additive | correct | proof checked |
| 3.8 | lem:fixed-classes | correct | proof checked (space, action, continuity, fixed point) |
| 3.9 | eg:fixed-classes | correct | recomputed: rho_1(v) - rho_2(v) = v |
| 3.10 | eg:circular-subspace | correct | the identity (3.1) checked on the six orders; the file 04 (Notation 2.1, Lemmas 2.3, 2.4, 4.2, Theorem 5.3) read; the letter D has a second meaning here (D11, optional) |
| 3.11 | eg:fixed-classes-fails | correct | recomputed |
| 3.12 | lem:support | correct | proof checked |
| 3.13 | eg:support | correct | the claim rechecked; the example does not follow the proof of 3.12 (D10 (a)) |
| 3.14 | eg:support-fails | correct | recomputed |
| 3.15 | defn:twin-pair | correct | |
| 3.16 | eg:twin-pair | correct | |
| 3.17 | rmk:twin-pair | correct | |
| 3.18 | defn:slice | correct | |
| 3.19 | eg:slice | correct | recomputed |
| 3.20 | lem:slice | correct | proof checked, both cases of j' |
| 3.21 | eg:slice-lemma | correct | recomputed |
| 3.22 | defn:twin-rule | correct | |
| 3.23 | eg:twin-rule | correct | (t1) to (t4) rechecked |
| 3.24 | eg:twin-rule-graph | correct | (t1) to (t4) rechecked |
| 3.25 | lem:twin-rule-exists | correct | proof checked, Steps 1 to 4 |
| 3.26 | lem:twin-rule-pairs | correct | proof checked |
| 3.27 | eg:twin-rule-exists | correct | recomputed: Y_0 has two elements |
| 3.28 | lem:twin-rule-switch | correct | proof checked: pi_j(D_2) = D_1 |
| 3.29 | lem:twin-rule-cogs | correct | proof checked, (a), (b), (c) and the formula |
| 3.30 | eg:twin-rule-cogs | correct | recomputed: pi_1(4) = 5, kappa_1(5) = 4, kappa_1 pi_1 fixes every x >= 3 |
| 3.31 | lem:generic-slice-replacement | correct | proof checked, m = 1 and m >= 2 |
| 3.32 | eg:generic-slice-replacement | correct | recomputed, also the vector u of item (5) |
| Fig. 3.1 | fig:twin-rule | correct | agrees with 3.32 (2) |
| 3.33 | eg:generic-slice-replacement-graph | correct | recomputed |
| 3.34 | thm:ramsey-main | correct | proof checked, Steps 1 to 4 and the induction |
| 3.35 | eg:ramsey-main | correct | agrees with 3.9, 3.13, 3.32 |
| -- | proof of thm:main | correct | uses only 2.29 and 3.34 |

### Chapter 4

| no. | label | verdict | reason |
|---|---|---|---|
| 4.1 | rmk:chap-scope | correct | |
| 4.2 | conv:scope | correct | |
| 4.3 | rmk:hypotheses-used | correct | I found no other use of the three hypotheses in Chapters 2 and 3 |
| 4.4 | eg:ramsey-needed | correct | recomputed; Theorems 5.3, 6.6, 7.3 of the file 04 read |
| 4.5 | eg:least-supports-needed | correct | recomputed; Example 2.17 of the note read |
| 4.6 | rmk:least-supports-necessary | correct (pointer) | `14a-acl-theory.md`, Cor. 5.7 (3), states this; `14a-acl-theory-check.md` §2.3 and `14-acl.md` §2 give "correct". I did not recheck Theorem 5.6 there |
| 4.7 | lem:fixed-points | correct | new; proof checked |
| 4.8 | rmk:fixed-points | correct | |
| 4.9 | eg:fixed-points | correct | (1): `14a-acl-theory.md`, Def. 1.6 (c), Lemma 7.1 (1), (2), Prop. 7.2 (2) say this; (2) recomputed; judgement, Section 1.3 |
| 4.10 | rmk:imaginaries | correct | `14a-acl-theory.md`, Def. 5.1, Prop. 5.3 (2) read |
| 4.11 | rmk:every-length | correct | Conjecture 2.27 and Corollary 3.27 of the note read |
| 4.12 | rmk:covered | correct | |
| Table 4.1 | tab:covered | correct; one small repair (D16) | row by row against the judgement (Sections 0.1, 0.2) and the report (Sections 2.3, 3.1 to 3.11): see Section 3.3. The proofs of the cited Ramsey theorems are *unverified*, as 4.13 (1) says |
| 4.13 | rmk:covered-basis | correct; one small repair (D13) | every sentence has its place in the judgement or in the note (Section 3.3); "Henson constraint" has no pointer |
| 4.14 | defn:expansion | correct | [KPT05] Section 5 read |
| 4.15 | eg:expansion | correct | [Cam13] Prop. 9; [KPT05], text before Thm 6.2: read |
| 4.16 | question:bpt | correct | the text is Problem 27 of [BPT13] (arXiv v4), word for word |
| 4.17 | conj:bodirsky | correct | the text is Conjecture 1.1 of [Bod15] (arXiv v3), word for word |
| 4.18 | rmk:question-reading | correct after repair (D6) | all quotations exact; "reduct" in [BPT13] means "first-order definable", which the remark does not say |
| 4.19 | rmk:expansion-status | correct | all quotations exact (Section 3.4) |
| 4.20 | cor:reducts | correct | new; proof checked |
| 4.21 | eg:reducts | correct | recomputed; the program confirms the three properties on Paley graphs |
| 4.22 | rmk:reducts-solvability | correct | [Eva26] Remarks 2.10 read |
| 4.23 | rmk:solvability | correct after repair (D17) | [GHL22] Thm 6.1 is for effective commutative rings |
| 4.24 | defn:orbit-count | correct | |
| 4.25 | eg:orbit-count | correct | recomputed |
| 4.26 | conv:cells | correct | |
| 4.27 | lem:orbit-count-ord | correct | proof checked |
| 4.28 | rmk:orbit-count-ord | correct | 7 and 25 recomputed; leading coefficient 2^d/d! |
| 4.29 | lem:orbit-count-graph | correct | proof checked; no example (D10 (e)) |
| 4.30 | rmk:orbit-count-bound | correct | |
| 4.31 | defn:omega | correct | [Eva26] Def. 2.6 read |
| 4.32 | eg:omega | correct | recomputed |
| 4.33 | thm:evans | correct after repair (D2) | [Eva26] Thms 1.4, 2.8, Def. 2.4, Section 1.3 read; one pointer is out of date |
| 4.34 | eg:evans | correct | recomputed: 25 vectors |
| 4.35 | lem:local-test | correct | proof checked |
| 4.36 | eg:local-test | correct | recomputed |
| 4.37 | eg:local-test-pairs | correct | recomputed: 9 sums; N_2 = 41; N_3 = 129 |
| 4.38 | rmk:solvability-cost | correct | degrees k + 2d and d rechecked |
| -- | bibliography | correct after repair (D7) | 21 entries, all cited, every citation has an entry |

---

## 1. Defects and repairs, ordered by importance

Line numbers refer to the current file `ramsey-least-supports.tex`. Each
repair gives the exact new text. I applied all repairs, except the optional
D11, to a scratch copy and compiled it three times: no error, no overfull
box, no undefined reference.
No repair changes a statement or a proof step of Chapters 2 and 3.

### D1. The word "moves" is used before its definition (rule: no undefined terms)

*Place.* `rmk:plan` (1), (2) (lines 1214, 1222) and `rmk:chap-proof`
(line 2507) use "moves". The definition is in `conv:topology` (4)
(lines 2542 to 2544), in Chapter 3. The merge moved "fixes" and "preserves"
to Chapter 1, but not "moves".

*Repair.* In `conv:underlying-set` (lines 283 to 285), replace

```latex
  call the elements of $A$ \emph{points}. A function $f$ \emph{fixes}
  a point $c$ if $f(c) = c$. It fixes a set or a tuple if it fixes
  every element of the set or every entry of the tuple.
```

by

```latex
  call the elements of $A$ \emph{points}. A function $f$ \emph{fixes}
  a point $c$ if $f(c) = c$, and it \emph{moves} $c$ if
  $f(c) \neq c$. It fixes a set or a tuple if it fixes
  every element of the set or every entry of the tuple.
```

In `conv:topology`, delete item (4) (lines 2542 to 2544):

```latex
  \item An automorphism $\pi$ \emph{moves} a point $c$ if
    $\pi(c) \neq c$, i.e., if it does not fix $c$
    (\cref{conv:underlying-set}).
```

No reference to `conv:topology` (4) exists; the references to
`conv:topology` (1) stay valid.

### D2. A pointer in the proof of `thm:evans` is out of date after the merge

*Place.* Proof of `thm:evans`, line 4957: "(cf. the proof of `thm:kpt`)".
The merge moved the comparison of the two definitions of a Ramsey class from
the proof of `thm:kpt` to `rmk:ramsey-kpt`. The definition of a Ramsey class
in [Eva26, Section 1.3] is the property of `rmk:ramsey-kpt` (closed under
isomorphisms and substructures, colourings of copies).

*Repair.* Replace

```latex
  \cite[Section~1.3]{Eva26} (cf.\ the proof of \cref{thm:kpt}). By
```

by

```latex
  \cite[Section~1.3]{Eva26} (cf.\ \cref{rmk:ramsey-kpt} and the proof
  of \cref{thm:kpt}). By
```

### D3. `rmk:ramsey-kpt` leaves out one condition of the definition that it quotes

*Place.* `rmk:ramsey-kpt`, lines 816 to 817 and 826 to 830. In [KPT05,
Section 3], a class has the Ramsey property "if K is hereditary (i.e.,
satisfies HP) and for any A ≤ B in K, k = 2, 3, ..., there is C in K with
B ≤ C such that C → (B)^A_k". The remark gives the second condition only.
The claim of the remark stays true, since the class of the remark is
hereditary.

*Repair.* Replace (lines 816 to 817)

```latex
  There, a class $\mathcal K$ of finite structures has the
  \emph{Ramsey property} if the following holds for all members
```

by

```latex
  There, a class $\mathcal K$ of finite structures has the
  \emph{Ramsey property} if every finite structure that embeds into a
  member of $\mathcal K$ is a member of $\mathcal K$, and the
  following holds for all members
```

and replace (lines 828 to 830)

```latex
  \cref{defn:isomorphism,defn:embedding}). We show that the age of
  $\A$ is a Ramsey class if and only if $\mathcal K$ has the Ramsey
  property.
```

by

```latex
  \cref{defn:isomorphism,defn:embedding}). A finite structure that
  embeds into a member of $\mathcal K$ embeds into $\A$, so it is a
  member of $\mathcal K$. We show that the age of
  $\A$ is a Ramsey class if and only if $\mathcal K$ has the Ramsey
  property.
```

### D4. `rmk:intro-origin` says too much about the origin; the versions of the sources are not visible

*Place.* `rmk:intro-origin`, lines 246 to 248 and 259 to 260. The first
sentence says that "the statements and proofs of this document come from
Chapters 3 and 4 of the note". Five statements with a proof are not
statements of the note (I compared all labels with `experiment.tex`):
`lem:character`, `lem:invariant-additive`, `lem:twin-rule-switch` (parts of
proofs of the note, now lemmas), `lem:fixed-points` and `cor:reducts` (new).
The remark then says that referees checked the proofs of the note; a reader
concludes that they checked these five proofs, which is not so. Also, the
fact that `thm:main` is Corollary 4.20 of the note stands only in a TeX
comment. Last, the list of the versions of the sources that fix the theorem
numbers stands only in a TeX comment before the bibliography; [KPT05],
[NVT10], [EHN21], [HN19] and others are listed as journal versions, but the
numbers were read in arXiv versions.

*Repair.* Replace the whole remark by the following two remarks (the first
one changes the first sentences and adds the last four sentences). I checked
each version on the first page of the downloaded file.

```latex
\begin{rmk}\label{rmk:intro-origin}
  Most statements and proofs of this document come from Chapters~3
  and~4 of the note \texttt{experiment.tex} in the repository of this
  document. \Cref{thm:main} is Corollary~4.20 of the note. The
  definitions come from its Chapters~1 and~2.
  Independent referees checked the proofs of the note. Their reports
  are in the repository: the files
  \texttt{proof/\allowbreak 02-gaps-check-$x$.md} with
  $x \in \{\texttt{A1}, \texttt{A2}, \texttt{B}\}$ for Sections~3.1
  and~3.2 of the note (\cref{chap:cogs} here), and the files
  \texttt{proof/\allowbreak 08-check-$x$.md} with
  $x \in \{\texttt{A}, \texttt{B}, \texttt{C}, \texttt{D}\}$ and their
  judgement \texttt{proof/\allowbreak 08-check-chapter4.md} for
  Chapter~4 of the note without its Section~4.5. Sections~4.1 to~4.4
  of the note are \cref{chap:proof} here, except \cref{sec:slices},
  which comes from Section~3.3 of the note. Section~4.5 of the note is
  \cref{sec:solvability} here. Five statements with a proof are not
  statements of the note.
  \Cref{lem:character,lem:invariant-additive,lem:twin-rule-switch} are
  parts of proofs of the note, stated as lemmas.
  \Cref{lem:fixed-points,cor:reducts} are new. Most examples and
  \cref{sec:hypotheses,sec:covered,sec:ramsey-expansions} are new too.
\end{rmk}

\begin{rmk}\label{rmk:versions}
  We cite the statements of the sources by their numbers in the
  following versions, which we read: \cite{KPT05}
  arXiv:math/0305241v4; \cite{BKL14} the journal version; \cite{BPT13}
  arXiv:1012.2381v4; \cite{Eva26} arXiv:2603.29606v2; \cite{YBK26}
  arXiv:2605.21681v2; \cite{Pon26} version~1 of 10~November 2026;
  \cite{HK25} arXiv:2501.17293v5; \cite{Bod14} arXiv:1204.3258v2;
  \cite{Bod15} arXiv:1502.05146v3; \cite{Bod21} the postprint version
  of 15~November 2026; \cite{EHN21} arXiv:1705.02379v3; \cite{HN19}
  arXiv:1606.07979v4; \cite{NVT10} arXiv:0804.1593v2; \cite{ABH17}
  arXiv:1707.02612v7; \cite{BF13} arXiv:1103.5686v2; \cite{Cam13}
  arXiv:1301.7544v1; \cite{JLNW14} arXiv:1310.6466v3; \cite{GHL22}
  arXiv:2201.09060v2. We did not check \cite{EHN19}, \cite{Fra53} and
  \cite{Ram30} at the source. The text cites their results through
  \cite{HK25}, \cite{Bod21}, \cite{KPT05} and \cite{Cam13}.
\end{rmk}
```

### D5. The proof of `thm:kpt` uses three terms of [KPT05] without their place

*Place.* Proof of `thm:kpt`, lines 2602 to 2605: "is a Fraïssé order class
in the sense of [KPT05], and A is its Fraïssé limit". The reader cannot check
the hypothesis of [KPT05, Theorem 4.8] without the definitions. They are:
[KPT05, Definition 2.4] (Fraïssé class, Fraïssé structure; the text after it
says that the age of a Fraïssé structure is a Fraïssé class with this
structure as its limit) and [KPT05, Section 4, before Theorem 4.7] (order
class).

*Repair.* Replace

```latex
  So the class of all finite structures that are isomorphic to
  $\A|_B$ for a non-empty finite set $B \subseteq \A$ is a
  Fra\"iss\'e order class in the sense of \cite{KPT05}, and $\A$ is its
  Fra\"iss\'e limit. This class has the Ramsey property of
  \cite[Section~3]{KPT05}, by \cref{rmk:ramsey-kpt}: for non-empty
```

by

```latex
  Let $\mathcal K_0$ be the class of all finite structures that are
  isomorphic to $\A|_B$ for a non-empty finite set $B \subseteq \A$.
  We use three terms of \cite{KPT05} in this proof only. By
  \cite[Definition~2.4 and the text after it]{KPT05}, $\mathcal K_0$
  is a \emph{Fra\"iss\'e class}, and $\A$ is its \emph{Fra\"iss\'e
  limit}. By \cite[Section~4]{KPT05}, $\mathcal K_0$ is an \emph{order
  class}, since the relation $<$ is a linear order on every member. So
  $\mathcal K_0$ is a Fra\"iss\'e order class. The class
  $\mathcal K_0$ has the Ramsey property of
  \cite[Section~3]{KPT05}, by \cref{rmk:ramsey-kpt}: for non-empty
```

(In [KPT05, Definition 2.4], a Fraïssé class is a class of finite
structures with arbitrarily large members, countably many isomorphism types,
and the properties HP, JEP and AP; the text after the definition says that
the map from a countably infinite homogeneous structure to its age is the
inverse of the map from a Fraïssé class to its limit. The structures of
[KPT05] have non-empty underlying sets; this is why the proof speaks of
non-empty sets B.)

### D6. `rmk:question-reading` does not say that "reduct" has another meaning in [BPT13]

*Place.* `rmk:question-reading`, lines 4489 to 4496. The quoted sentence of
[BPT13] uses "reduct". In [BPT13, Section 1]: "A structure Γ is called a
reduct of a structure ∆ with the same domain iff all relations in Γ are
first-order definable in ∆." In the document (`defn:expansion`), a reduct
has some of the relations. The conclusion of the remark is right in both
readings, but the reader must know which reading the document takes.

*Repair.* Replace (lines 4492 to 4493)

```latex
  homogeneous Ramsey structure with finite relational signature''. We
  read the question in the form that this sentence suggests: does
```

by

```latex
  homogeneous Ramsey structure with finite relational signature''.
  In \cite[Section~1]{BPT13}, a structure $\Gamma$ is a reduct of a
  structure $\Delta$ with the same domain if all relations of $\Gamma$
  are first-order definable in $\Delta$. A reduct in the sense of
  \cref{defn:expansion} is a reduct in this sense. We
  read the question in the form that this sentence suggests, with
  expansions as in \cref{defn:expansion}: does
```

The new sentence on reducts is the definition of [BPT13] in the words of the
document. The question then reads "expansion" as in `defn:expansion`; such
an expansion is one in the sense of [BPT13] too.

### D7. Bibliography: no entry in the table of contents; the entry [Pon26]

*Place.* Line 5170 and lines 5285 to 5289. The table of contents ends with
Section 4.4; the bibliography (pages 87 and 88) is not listed. The entry
[Pon26] gives "hexagon:2611.00356, 2026". The first page of the text that
the note used
(`/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/pongracz-hexagon-2611.00356v1.txt`)
gives
"hexagon:2611.00356v1" and the date 10 November 2026.

*Repair.* Before `\begin{thebibliography}{99}` insert

```latex
\cleardoublepage
\phantomsection
\addcontentsline{toc}{chapter}{Bibliography}
```

and replace the last line of the entry [Pon26] by

```latex
  \newblock Preprint hexagon:2611.00356v1, 10 November 2026.
```

Not repaired here: [Bod21] has no volume number of the series; I found none
in the downloaded postprint, so I give none.

### D8. `defn:binary-relations` has no example, and it defines a word that is never used

*Place.* `defn:binary-relations`, lines 475 to 488. The next items are a
convention and a lemma. The word "comparable" (lines 485 to 486) occurs
nowhere else in the document.

*Repair.* Replace (lines 485 to 487)

```latex
  adjacent. In a partial order, adjacent elements are also called
  \emph{comparable}. We also say that $E$ is a graph on $S$, a linear
  order on $S$, and so on.
```

by

```latex
  adjacent. We also say that $E$ is a graph on $S$, a linear
  order on $S$, and so on.
```

and insert after `\end{defn}` (line 488):

```latex
\begin{eg}\label{eg:binary-relations}
  We give four relations on the set $S = \{1, 2, 3\}$ for
  \cref{defn:binary-relations}. Let
  $E_1 = \{(1, 2), (2, 1), (2, 3), (3, 2)\}$. The pair $(S, E_1)$ is a
  graph. The elements $1$ and $2$ are adjacent, and the elements $1$
  and $3$ are not adjacent. Let $E_2 = \{(1, 2), (2, 3), (3, 1)\}$.
  The pair $(S, E_2)$ is a directed graph, and it is a tournament. It
  is not a partial order: we have $(1, 2) \in E_2$ and
  $(2, 3) \in E_2$, but $(1, 3) \notin E_2$. Let
  $E_3 = \{(1, 2), (1, 3)\}$. The pair $(S, E_3)$ is a partial order.
  It is not a linear order, since $2$ and $3$ are not adjacent. Let
  $E_4 = \{(1, 2), (1, 3), (2, 3)\}$. The pair $(S, E_4)$ is a linear
  order, namely the usual order of the numbers $1$, $2$ and $3$. It
  is also a tournament.
\end{eg}
```

(Check: E_1 is irreflexive and symmetric. E_2 is irreflexive, has no pair in
both directions, and every two distinct elements are adjacent; it is not
transitive. E_3 is irreflexive and transitive, since no two of its pairs
form a chain. E_4 is irreflexive, transitive and total.)

### D9. Three words for one meaning: "coordinate", "component", "entry" of a local coefficient

*Place.* The document says "coordinate" for an element of a vector of
F^I in lines 2099, 5029, 5096, 5113, 5127, 5131, but "entries" in lines 1035
and 1151, and "component" in lines 2260 and 2273. "Entry" is also the word
for an element of a tuple.

*Repair.* Line 1035: replace `has separate entries for the two orbits.` by
`has separate coordinates for the two orbits.` Line 1151: replace
`This condition relates two entries of one` by
`This condition relates two coordinates of one`. Line 2260: replace

```latex
  $\tuple{a} \circ \iota \in Q$. So the $(O, \iota)$-component of
```

by

```latex
  $\tuple{a} \circ \iota \in Q$. So the coordinate with index
  $(O, \iota)$ of
```

Line 2273: replace `So this number is a component of` by
`So this number is a coordinate of`.

### D10. (U5) Examples that are missing or that do not carry out the technique

Section 2 gives the list of the techniques. The following five texts fill
the gaps. All are computed by hand; (b) is a proof.

**(a) The support lemma.** `eg:support` shows the conclusion of
`lem:support` by another argument (a claim on Aut(Ord/T')). It does not
carry out the argument of the proof (the least support Y and the sets
h(S ∪ T)). Insert before `\end{eg}` of `eg:support` (after line 3062):

```latex

  We also follow Step~3 of the proof of \cref{lem:support} for the
  group $K$ itself. Let $\tuple{c} = (1, 2, 3, 4)$, let $C$ be the
  class of that proof, and let $Y$ be the least support of $C$. The
  set $T$ supports $C$, so $Y \subseteq \{1, 2, 3, 4\}$. Suppose, for
  example, that $h_3(3) = 7/2$. The set
  $h_3(T) = \{1, 2, 7/2, 4\}$ supports $h_3(C) = C$. So
  $Y \subseteq \{1, 2, 4\}$. In the same way, $h_1$, $h_2$ and $h_4$
  show that $1$, $2$ and $4$ are not in $Y$. So $Y = \emptyset$.
  Hence $\pi(C) = C$ for every $\pi \in \Aut(\Ord)$, and
  $K = \Aut(\Ord)$ by \eqref{eq:support-class}.
```

**(b) Switch, duo orbit and cog for m = 2 in the random ordered graph.**
`eg:duo-orbit-graph` gives a switch and duo orbits for m = 1, and for m = 2
only a necessary condition. No example gives a cog in the random ordered
graph, where a cog shows more than in Ord (the four tuples are edges, and
the two pairs (a_j, b_j) are not). Insert after `eg:duo-orbit-graph` (after
line 1932):

```latex
\begin{eg}\label{eg:cogs-graph}
  We compute a cog for $m = 2$ in the random ordered graph $\A$ (cf.\
  \cref{eg:duo-orbit-graph}). Let $S = \emptyset$, and let $Q$ be the
  orbit of the pairs $(a_1, a_2) \in \binom{\A}{2}$ such that $a_1$
  and $a_2$ are adjacent. Let $(a_1, a_2) \in Q$, and let
  $D \supseteq \{a_1, a_2\}$ be a finite set.

  We first find a switch of $(a_1, a_2)$ over $D$. As in
  \cref{eg:duo-orbit-graph}, there is a point $b_1 \notin D$ with
  $a_1 < b_1$ such that no element of $D$ lies between $a_1$ and
  $b_1$, the point $b_1$ is adjacent to the same elements of
  $D \setminus \{a_1\}$ as $a_1$, and $b_1$ is not adjacent to $a_1$.
  Let $D^+ = D \cup \{b_1\}$. In the same way, there is a point
  $b_2 \notin D^+$ with $a_2 < b_2$ such that no element of $D^+$ lies
  between $a_2$ and $b_2$, the point $b_2$ is adjacent to the same
  elements of $D^+ \setminus \{a_2\}$ as $a_2$, and $b_2$ is not
  adjacent to $a_2$. Since $a_2 \in D$, we get
  \[
    a_1 < b_1 < a_2 < b_2.
  \]
  The point $b_1$ is adjacent to $a_2$, since $a_1$ is. The point
  $b_2$ is adjacent to $a_1$ and to $b_1$, since $a_2$ is. So the map
  that fixes every element of $(D \setminus \{a_1\}) \cup \{b_2\}$
  and sends $a_1$ to $b_1$ preserves $<$ and the relation
  ``adjacent''. By the choice of $b_2$, so does the map that fixes
  every element of $(D \setminus \{a_2\}) \cup \{b_1\}$ and sends
  $a_2$ to $b_2$. Both maps are isomorphisms between finite
  substructures. Since $\A$ is homogeneous, they extend to
  automorphisms $\pi_1$ and $\pi_2$. So $(b_1, b_2)$ with $\pi_1$ and
  $\pi_2$ is a switch of $(a_1, a_2)$ over $D$.

  We now find the duo orbit and the cog. The order of the points
  $a_1$, $b_1$, $a_2$ and $b_2$ does not depend on $D$. The same holds
  for the set of the pairs of adjacent points among them. So all pairs
  $\bigl((a_1, a_2), (b_1, b_2)\bigr)$ of this form lie in one orbit
  $\Delta$, since $\A$ is homogeneous. By
  \cref{lem:duo-orbit-one-pair}, $\Delta$ is a duo orbit of $Q$. By
  \cref{defn:duo-orbit},
  \[
    \cog\bigl((a_1, a_2), (b_1, b_2)\bigr) =
    (a_1, a_2) - (b_1, a_2) - (a_1, b_2) + (b_1, b_2).
  \]
  The four tuples are pairs of adjacent points, as
  \cref{lem:cogs}~(1) says. The points $a_1$ and $b_1$ are not
  adjacent, and the points $a_2$ and $b_2$ are not adjacent. The cog
  of \cref{eg:cogs}~(2) in $\Ord$ has the same form, without
  conditions on adjacent points.
\end{eg}
```

(Check of the two maps. For c in D \ {a_1}: c < a_1 if and only if c < b_1,
and c is adjacent to a_1 if and only if c is adjacent to b_1, by the choice
of b_1. For b_2: a_1 < b_2 and b_1 < b_2, and b_2 is adjacent to both. The
second map is an isomorphism by the choice of b_2 over D ∪ {b_1}. (sw1) to
(sw3) hold: pi_1 fixes D \ {a_1} and b_2; pi_2 fixes D \ {a_2} and b_1. The
vector is the vector γ(a_1, a_2, b_1, b_2) of `eg:reducts`.)

**(c) `lem:projections`.** No example. Insert after the proof of
`lem:projections` (after line 1580):

```latex
\begin{eg}\label{eg:projections}
  We check \cref{lem:projections} in $\A = \Ord$ for $S = \emptyset$.
  \begin{enumerate}[label=(\arabic*)]
  \item Let $Q = \binom{\A}{3}$, and let
    \[
      u = (1, 2, 3) - (1, 2, 4).
    \]
    Let $\iota$ be the function $\delta_1$ in $\Inj(2, 3)$, and let
    $\iota'$ be the function $\delta_1$ in $\Inj(1, 2)$. Then
    \[
      u_\iota = (2, 3) - (2, 4)
      \quad\text{and}\quad
      (u_\iota)_{\iota'} = (3) - (4).
    \]
    The function $\iota \circ \iota'$ maps $1$ to $3$. So
    $u_{\iota \circ \iota'}(b)$ is the sum of the coefficients of the
    tuples of $Q$ with the third entry $b$. Hence
    $u_{\iota \circ \iota'}$ is $(3) - (4)$ too, as
    \cref{lem:projections}~(1) says. The vector $u_{\delta_3}$ is
    $(1, 2) - (1, 2) = 0$. But $u$ is not balanced, since
    $u_{\delta_1} \neq 0$.
  \item The vector $v = (1, 3) - (1, 4) - (2, 3) + (2, 4)$ of
    \cref{eg:balanced}~(2) is balanced. For the empty function
    $\iota \in \Inj(0, 2)$, we get $v_\iota() = 1 - 1 - 1 + 1 = 0$,
    as \cref{lem:projections}~(3) says.
  \end{enumerate}
\end{eg}
```

**(d) `lem:character` and `lem:invariant-additive`.** No example gives the
function χ. Insert after the proof of `lem:invariant-additive` (after
line 2677):

```latex
\begin{eg}\label{eg:character}
  We give the function $\chi$ of \cref{lem:character} in one case,
  and we check \cref{lem:invariant-additive} for it. Let $\F$ be the
  field with two elements, let $\A = \Ord$, let $Q = \binom{\A}{1}$,
  and let $M = \Lin_\F Q$. Let $U$ be the set of all vectors of $M$
  whose coefficients sum to $0$, and let $v$ be the tuple $(1)$. Then
  $v \notin U$. In the proof of \cref{lem:character}, we can take for
  $f(u)$ the sum of the coefficients of $u$. We have $P = \F$, the
  function $g$ is the identity, and $\psi$ maps the element $1$ of
  $\F$ to $1/2 + \mathbb Z$. So $\chi(u) = 1/2 + \mathbb Z$ if $u$ has
  an odd number of atoms, and $\chi(u) = 0 + \mathbb Z$ otherwise. In
  particular, $\chi(v) = 1/2 + \mathbb Z \neq 0$. An automorphism does
  not change the number of atoms of a vector. So
  $\chi(\pi(u)) = \chi(u)$ for every $\pi \in \Aut(\Ord)$ and every
  $u \in M$. The vector $(2) - (3)$ has two atoms, and its
  coefficients sum to $0$. So $\chi\bigl((2) - (3)\bigr) = 0$, as
  \cref{lem:invariant-additive} says.
\end{eg}
```

**(e) `lem:orbit-count-graph`.** No example. Insert after its proof (after
line 4878):

```latex
\begin{eg}\label{eg:orbit-count-graph}
  Let $\A = (A, E, <)$ be the random ordered graph, and let
  $S = \{s\}$. Then \cref{lem:orbit-count-graph} gives
  $N_1(S) = 1 + 2 \cdot 2 = 5$. The five orbits of $\Aut(\A/S)$ are
  the set $\{s\}$, the set of the points $x < s$ that are adjacent to
  $s$, the set of the points $x < s$ that are not adjacent to $s$,
  and the two sets of the points $x > s$ with the same two
  properties.
\end{eg}
```

### D11. The letter D has two meanings

*Place.* D is a finite set in `defn:switch`, `defn:duo-orbit`,
`defn:twin-rule`, the lemmas of Sections 2.1, 2.2, 3.4 and their examples.
D is a subspace in `eg:circular-subspace` (lines 2806 to 2906),
`eg:fixed-classes-fails` (lines 2913 to 2940) and `eg:ramsey-needed`
(lines 4028 to 4068). The two meanings do not meet in one item, but
`eg:fixed-classes-fails` stands between two sections that use D for finite
sets.

*Repair (optional).* In these three examples, replace every `$D$` that
denotes the subspace by `$\mathcal Z$` (the letter is free: the document
uses `\mathcal D`, `\mathcal U`, `\mathcal N`, `\mathcal K`, `\mathcal F`
only). The places are: lines 2806, 2812, 2813, 2822, 2827, 2862,
2879, 2881, 2888, 2902, 2905 (`eg:circular-subspace`: "The space $D$", "Let
$D$ be", "$v \in D$", "$\pi(v) \in D$", "$\varphi \colon D \to \F$",
"$\{v \in D \mid \varphi(v) = 0\}$", "is not $D$, and $D$ is"); lines 2913,
2921, 2933, 2939, 2940 (`eg:fixed-classes-fails`); lines 4028, 4030, 4045,
4052, 4057, 4064, 4066, 4068 (`eg:ramsey-needed`). In these three examples,
D never denotes a finite set. The file
`proof/04-refutation-nonfree.md` keeps its letter D; add to the first
sentence of item (1) of `eg:circular-subspace`: "(the file above calls it
$D$)".

### D12. `eg:ages`: the sentence says more than is meant

*Place.* Lines 338 to 340: "The two substructures of `eg:substructures` are
members of Age(Ord) and of Age(Eq)." The first one is a member of Age(Ord)
only, the second one of Age(Eq) only.

*Repair.* Replace

```latex
  each with the usual order. The two substructures of
  \cref{eg:substructures} are members of $\Age(\Ord)$ and of
  $\Age(\Eq)$.
```

by

```latex
  each with the usual order. The first substructure of
  \cref{eg:substructures} is a member of $\Age(\Ord)$, and the second
  one is a member of $\Age(\Eq)$.
```

### D13. Terms of [ABH17] in Section 4.2 without a mark

*Place.* `tab:covered`, row 11 ("primitive admissible parameters") and
`rmk:covered-basis` (1), line 4396 ("one Henson constraint"). The document
does not define these terms. Row 11 points to [ABH17, Definition 1.6]; line
4396 has no pointer.

*Repair.* Line 4396: replace `with one Henson constraint for` by
`with one Henson constraint \cite[Section~3.2]{ABH17} for`. (Section 3.2 of
[ABH17] has the title "Henson constraints".)

### D14. `rmk:chap-cogs` uses "S-orbits" one item before the definition

*Place.* Lines 1320 to 1321.

*Repair.* Replace

```latex
  or that $\A$ has least supports. \Cref{sec:cogs} works with
  $S$-orbits for a finite set $S$, since the induction of
```

by

```latex
  or that $\A$ has least supports. \Cref{sec:cogs} works with
  $S$-orbits for a finite set $S$ (\cref{conv:parameters}~(3)), since
  the induction of
```

### D15. One sentence of 46 words in `eg:ramsey-class` (1) (rule: short sentences)

*Place.* Lines 760 to 765.

*Repair.* Replace

```latex
    $s$ elements. By the theorem of Ramsey \cite{Ram30}, there is a
    number $N$ such that, for every colouring of the subsets with $r$
    elements of a set with $N$ elements by $k$ colours, some subset
    with $s$ elements has all its subsets with $r$ elements in one
    colour. So every set $C \subseteq \mathbb Q$ with $N$ elements is
    as required.
```

by

```latex
    $s$ elements. By the theorem of Ramsey \cite{Ram30}, there is a
    number $N$ with the following property. Let $X$ be a set with $N$
    elements, and let every subset of $X$ with $r$ elements have one
    of $k$ colours. Then some subset of $X$ with $s$ elements has all
    its subsets with $r$ elements in one colour. So every set
    $C \subseteq \mathbb Q$ with $N$ elements is as required.
```

Three other long sentences state definitions (`defn:least-supports`,
`defn:ramsey-class`, the quotation in `rmk:ramsey-kpt`). Three more have 39
to 41 words (`eg:generic-slice-replacement` (4), the second sentence of
`rmk:every-length`, Step 2 of the proof of `lem:orbit-count-graph`); they
are clear. I propose no change there.

### D16. `tab:covered`, row 11: the lower bound for δ

*Place.* Line 4368: "and $\delta \le 14$". [ABH17, Theorem 3.2] is for
δ ≥ 3, and the count 1992 of the judgement (Section 3) is for
3 ≤ δ ≤ 14.

*Repair.* Replace `parameters and $\delta \le 14$ ($1992$ classes), with any`
by `parameters and $3 \le \delta \le 14$ ($1992$ classes), with any`.

### D17. `rmk:solvability`: the hypothesis of [GHL22, Theorem 6.1]

*Place.* Lines 4692 to 4694. [GHL22, Theorem 6.1] reads: "Fin-Solv(K) is
decidable for every fixed effective commutative ring K." The document states
decidability without the hypothesis on the ring.

*Repair.* Replace

```latex
  linear order, this is the subject of \cite{GHL22}. By
  \cite[Theorem~6.1]{GHL22}, it is decidable whether an orbit-finite
  system of linear equations has a solution with finitely many
```

by

```latex
  linear order, this is the subject of \cite{GHL22}. By
  \cite[Theorem~6.1]{GHL22}, for $\Eq$ and for every effective
  commutative ring in the sense of \cite{GHL22} in place of $\F$, it
  is decidable whether an orbit-finite
  system of linear equations has a solution with finitely many
```

---

## 2. Techniques of the proof and their examples (U5)

For each technique of the list of (U5), the table names the examples that
carry it out with explicit points, and what is missing. "Ord" and "graph"
say in which structure the example works (graph = the random ordered graph).

| technique | examples | carried out? | missing; repair |
|---|---|---|---|
| local coefficients | 1.56 (Ord and graph), 2.22 (1) | yes | 1.56 uses points a < b < c, not numbers; this is exact, no repair |
| local closure | 1.58 (Ord, d = 1), 1.60 and 2.22 (Ord, d = 2), 4.21 (graph, d = 2) | yes | -- |
| balanced vectors | 2.6 (Ord), 2.26 (last sentences) | yes | -- |
| projections (`lem:projections`) | none | no | D10 (c) |
| switches | 2.10 (Ord), 2.17 (graph, m = 1) | yes for m = 1, 2 in Ord and m = 1 in the graph | graph, m = 2: D10 (b) |
| duo orbits | 2.13, 2.16 (2) (Ord), 2.17 (graph, m = 1) | yes | graph, m = 2: D10 (b) |
| cogs | 2.16 (Ord) | yes in Ord | no cog in the graph: D10 (b) |
| extraction | 2.24 (Ord) | yes, both parts of the lemma | -- |
| lifting | 2.28 (Ord) | yes, with the automorphism g | -- |
| reconstruction | 2.30 (Ord) | yes, three orbits in the order of the proof | -- |
| slices | 3.19, 3.21 (Ord) | yes | -- |
| twin pairs | 3.16 (Ord), 3.27 (last sentences) | yes | -- |
| twin rules | 3.23 (Ord), 3.24 (graph), 3.27 (the space Y_0), 3.30 (Ord) | yes | -- |
| the move of one atom | 3.32 (Ord, m = 2, one and two positions), 3.33 (graph, m = 1) | yes | -- |
| the group K and the support lemma | 3.13 (Ord), 3.14 (failure) | the conclusion yes; the argument of the proof (least support) no | D10 (a) |
| the fixed-point lemma | 3.9 (Ord), 3.11 (failure in A_1) | yes; the function χ of `lem:character` is never shown | D10 (d) |
| the whole proof | 3.35 (Ord) | yes | -- |

So no technique of the list is without an example. The gaps are: one lemma
without an example (`lem:projections`), one example that proves the claim of
a lemma but does not follow its proof (`eg:support`), one object that is
never shown (χ), and no cog in the random ordered graph. D10 gives the four
texts, and a fifth one for `lem:orbit-count-graph`. D8 gives the example for
`defn:binary-relations`.

Every example says which statement it illustrates, either by a reference or
by its place directly after the definition. Every example with numbers is
exact (Section 0).

---

## 3. Sources

### 3.1 The literature

I read each cited place in the downloaded text (folder
`/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/dl/` of this session, and
`/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/refs/bf/bf.txt` for [BF13]).
"Agrees" means: the source says what the document says, at the number that
the document gives.

| source (version read) | cited places | result |
|---|---|---|
| [KPT05] (arXiv:math/0305241v4) | Section 1; Section 2; Thm 2.2; Section 3; Section 4; Thm 4.8; Section 5; Section 6 (A); Thms 6.1 to 6.6, Cor. 6.8, Thms 6.9, 6.11; texts before Thms 6.2 and 6.6 | agrees. In Section 3 the Ramsey property also asks that the class is hereditary (D3). The topology is named in Section 2, and Section 4 (after 4.2) gives the basis of the pointwise stabilisers of finite sets; so "cf. Section 4" is right |
| [Eva26] (arXiv:2603.29606v2) | Sections 1.2, 1.3; Thms 1.4, 1.7, 1.8; Def. 2.4; Prop. 2.5; Def. 2.6; Thm 2.8; Remarks 2.10, 2.11 | agrees; the quotation in `rmk:expansion-status` (4) is exact |
| [BKL14] (journal version) | Defs 4.3, 4.11; Example 4.12; Fact 9.2; Cor. 9.5 | agrees |
| [BPT13] (arXiv:1012.2381v4) | Section 1; Lemma 13; Problems 27, 28; the sentence before Problem 27 | agrees; all three quotations are exact. The journal version was not available; the page numbers of the entry agree with Crossref (78(4), 1036 to 1054) |
| [YBK26] (arXiv:2605.21681v2) | Section 2; Def. 4.1; Example 4.2; Section 7; Thm 7.3; Sections 8.1, 8.2; Defs 8.3, 8.5; Remark 8.4; Claim 8.6; Thm 8.10; Remark 8.13; Thm 8.14; Example 8.15; App. F; Defs F.1, F.2; Lemma F.3; Claims F.4, F.5 | agrees. Theorem 7.3 also asks that the structures of the class are irreflexive, "without loss of generality"; `rmk:related` leaves this out, which is harmless |
| [Pon26] (hexagon:2611.00356v1, 10 November 2026; file `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/pongracz-hexagon-2611.00356v1.txt`) | Sections 2, 6, 6.2; Defs 2.1, 2.3, 2.4; Example 2.2; (5); Thm 6.1 | agrees; Example 2.2 contains the vector (1,3) - (1,4) - (2,3) + (2,4). The folder `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/dl/pon26` holds another paper; the right text is the file named here |
| [HK25] (arXiv:2501.17293v5) | Section 6; Question 6.2; Thm 6.31; Conj. 6.37; Section 8.1.1 | agrees; the quotation of Question 6.2 is exact; the survey attributes it to [BPT11], the conference version |
| [Bod14] (arXiv:1204.3258v2) | Thm 1.3; Cors 1.4, 1.8 | agrees (Section 3.3, row 9) |
| [Bod15] (arXiv:1502.05146v3) | Section 1; Conj. 1.1; Def. 2.3; Section 7.3 | agrees; both quotations are exact |
| [Bod21] (postprint, 15 November 2026) | Conj. 11.1.1; Thm 11.1.14 | agrees; the quotation is exact |
| [Cam13] (arXiv:1301.7544v1) | Section 1.5; Prop. 9; Thms 3, 4; Section 1.10 | agrees |
| [EHN21] (arXiv:1705.02379v3) | Def. 1.1; Thm 1.2 | agrees |
| [HN19] (arXiv:1606.07979v4) | Thm 4.12 | agrees |
| [NVT10] (arXiv:0804.1593v2) | Chapter 2, Thm 13 | agrees |
| [ABH17] (arXiv:1707.02612v7) | Def. 1.6; Thm 3.2; Thms 4.19, 5.3 | agrees |
| [BF13] (arXiv:1103.5686v2) | Thms 1.2, 5.4 | agrees |
| [JLNW14] (arXiv:1310.6466v3) | Section 2 (item 2 of the list) | agrees |
| [GHL22] (arXiv:2201.09060v2) | Thm 6.1 | agrees, for effective commutative rings (D17) |
| [EHN19], [Fra53], [Ram30] | -- | not downloaded; the document cites their results through [HK25], [Bod21], [KPT05], [Cam13] |

### 3.2 The files of the repository and the note

All 17 files `proof/*.md` that the document names exist.

| pointer of the document | place in the file | result |
|---|---|---|
| `eg:test-structures` (4): file 04, Lemmas 3.2, 5.1 | Lemma 3.2 (Fraïssé limits), Lemma 5.1 (K_1 has strong amalgamation) | agrees |
| `eg:least-supports` (4): report, Theorem 2.4, Proposition 4.1; judgement, Sections 1.1, 2.4 | as named; the judgement finds an error of Theorem 2.4 only for arity at least 3, and it rechecks Proposition 4.1 for A_1 | agrees, with the status that the text gives |
| `rmk:related`: judgement, Section 0.2 | item 4 (free amalgamation classes of any arity with all linear orders) | agrees |
| `eg:circular-subspace`: file 04, Notation 2.1, Lemmas 2.3, 2.4, 4.2, Theorem 5.3; three check files | as named | agrees |
| `eg:ramsey-needed`: file 04, Theorems 5.3, 6.6, 7.3 | as named; Theorem 7.3 is for characteristic 2 | agrees |
| `rmk:least-supports-necessary`: 14a, Corollary 5.7 (3), Theorem 5.6; 14a-check, Section 2.3; 14-acl, Section 2 | as named; both checks give "correct" | agrees |
| `eg:fixed-points` (1): 14a, Lemma 7.1 (1), (2), Proposition 7.2 (2); 14a-check, Sections 3.2, 3.3; 14-acl, Section 0.2 | as named (rows 27, 28 of Section 0.2 of 14-acl) | agrees |
| `eg:fixed-points` (2): judgement, Section 1.3 | the same structure, with the proof that it is homogeneous | agrees |
| `rmk:imaginaries`: 14a, Definition 5.1, Proposition 5.3 (2) | as named | agrees |
| `rmk:intro-origin`: 02-gaps-check-A1, -A2, -B; 08-check-A to -D; 08-check-chapter4 | the files exist; Sections 3.1, 3.2 and 4.1 to 4.5 of the note are as the remark says | agrees (see D4 for the first sentence) |

Pointers to numbered items of the note (aux file of the note compiled on
2026-12-08; I also read each statement in `experiment.tex`):

| pointer | item of the note | result |
|---|---|---|
| Lemma 1.40 (`rmk:coordinate-equivalences`) | `lem:least-supports-coordinates` | agrees |
| Example 2.17 (`eg:least-supports-needed`) | `eg:counterexample` | agrees |
| Remark 2.18 and entries 23, 24 of Table 1.1 (`rmk:covered-basis` (3)) | `rmk:counterexample-general`, `row:blocks-reversed`, `row:reversed-blocks` | agrees |
| Remark 2.23 (`rmk:covered-basis` (1)) | `rmk:ordered-tournament` | agrees, also the definition of E' |
| Conjecture 2.27 (`rmk:every-length`) | `conj:ramsey` | agrees |
| Lemma 3.16 (`rmk:duo-orbits-exist`) | `lem:switches-exist` | agrees |
| Corollary 3.27 (`rmk:every-length`) | `cor:degree-one` | agrees |
| Corollary 4.20 (TeX comment; D4) | `cor:ramsey-main` | agrees |

### 3.3 Section 4.2 against `proof/09-check-judgement.md`, row by row

| row of Table 4.1 | lines of the judgement (Section 0.1; Section 0.2) | third column | last column | result |
|---|---|---|---|---|
| 1 | 1, 1'; item 1 | judgement: `eg:ramsey-class` (1), [KPT] Thms 6.5, 4.8; for (Q,<,<), (Q,<,>): Lemma 2.3 of the report | report 3.1 (it treats the two other structures too) | agrees |
| 2 | 2; item 2 | [BF13] Thm 5.4 | 3.2 | agrees |
| 3 | 3a, 3b; item 3 | [KPT] Thms 6.2, 6.3 | 3.3 | agrees |
| 4 | 4; item 4 | [EHN] Thm 1.2, Def. 1.1; [KPT] Thms 6.9, 6.11 for hypergraphs | 2.3 (Theorem 2.4), 3.4 | agrees; the repair of Theorem 2.4 is named in `rmk:covered-basis` (2) |
| 5 | 5; item 5 | judgement: Lemma 2.3 with row 3a and Remark 2.23 of the note; the report adds [JLNW], Section 2, item 2 | 3.5 | agrees |
| 6 | 6; item 6 | [HN19] Thm 4.12 (upgrade I1) | 3.6 | agrees |
| 7 | 7b and 7a (i) (U = M_4); item 8 and the structure U of item 7 | [NVT] Chapter 2, Thm 13 | 3.7 (b) | agrees |
| 8 | 7a (ii); the structures U_n of item 7 | [ABH] Thm 4.19 with (4,2,4,14,13) for n = 3; Thm 5.3 with (4,1,4,14,13) for n >= 4 | 3.7 (a) | agrees |
| 9 | 8a (i), 8a (ii), 8b; item 9 | [B] Thm 1.3 (graph and two linear orders, with [KPT] Thm 6.2), Cor. 1.4 (2), (3), (4), Cor. 1.8 | 3.8, 3.9 | agrees: the six structures GL, L3, PL, PG, 2P, PK are the six descriptions of the row |
| 10 | 8c; item 10 | [ABH] Thm 4.19 with (3,1,3,8,9) | 3.10 | agrees |
| 11 | 9; item 11 | [ABH] Thm 4.19; 1992 classes | 3.11 | agrees; δ ranges from 3 to 14 (D16) |

Every sentence of `rmk:covered-basis` has its place: item (1) in Sections 4,
2.3, 0.1 (row 5) and 2.4 of the judgement; item (2) in Lemmas 1.3 (2) and
1.7 (3) of the report and in Sections 1.1, 2.2, 3 and 4 (items 2, 3) of the
judgement; item (3) in Section 2.1 of the judgement. The table contains no
structure that the judgement does not list, and it leaves out no structure
of Section 0.2 of the judgement.

### 3.4 Section 4.3 against [BPT13] and the survey, line by line

| text of the document | source | result |
|---|---|---|
| `question:bpt` | [BPT13], Problem 27 | identical |
| `conj:bodirsky` | [Bod15], Conjecture 1.1 | identical |
| "discussions of the three authors ... in 2010" | [Bod15], Section 1 | agrees |
| "Ramsey" and "ordered" in [BPT13] | [BPT13], Section 1 (colourings of copies; k >= 1; no condition that P embeds into H) | agrees |
| Ramsey property for embeddings | [Bod15], Defs 2.2, 2.3 | agrees |
| the sentence before the problem | [BPT13], Section 7 | identical; "reduct" there is first-order (D6) |
| Question 6.2 of the survey | [HK25] | identical; attributed there to [BPT11] |
| "names no answer"; H_4-free 3-hypertournaments | [HK25], Sections 6 and 8.1.1 | agrees ("might turn out to be an important example which may answer Question 6.2 negatively") |
| "ω-categorical" | [HK25], Section 6 | agrees |
| Problem 28 | [BPT13] | identical |
| the answer no | [Bod21], Thm 11.1.14; [HK25], Thm 6.31 | agrees |
| the question of [Bod15], Section 7.3 | [Bod15] | identical |
| "finitely bounded" | [BPT13], Section 1 | agrees; the example Ord is right (checked: a relation on a finite set is a linear order if and only if its restrictions to one, two and three points are) |
| Conjecture 11.1.1 | [Bod21]; [HK25], Conj. 6.37 | identical |
| the class "which is conjectured to include all finitely homogeneous structures" | [Eva26], Section 1.2 | identical |

---

## 4. LaTeX

Three runs of `pdflatex` on the document (2026-12-08): exit 0; 88 pages; no
overfull box; nine underfull hboxes with badness at most 4266 (three of them
in the bibliography) and one underfull vbox; no undefined reference, no
undefined citation, no label defined twice; `pdftotext` finds no `??`.

- *Inline formulas.* I searched the PDF text for lines that end in a
  relation or an operation sign. There are 58 hits: 38 are the sign of
  "not in", which `pdftotext` splits; 15 are displays; 3 are formulas with
  one symbol at the end of a line; 2 are exponents -1, which `pdftotext`
  splits. No inline formula breaks across two lines.
- *No text between numbered statements.* A script finds no line outside the
  numbered environments, the proofs, the two tables and the figure.
- *Numbers.* The numbers that the PDF prints for the references agree with
  the aux file. The eight pointers to numbers of the note are right
  (Section 3.2).
- *Table of contents.* It lists the four chapters and their sections. The
  bibliography is missing (D7).
- *Bibliography.* 21 entries; each is cited; each citation has an entry.
  The entry [Pon26] needs the version and the date (D7).
- *After the repairs.* The scratch copy with all repairs of Section 1
  (except the optional D11) is
  `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/ref16/repair/doc.tex`;
  the file
  `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/ref16/repair/repairs.diff`
  is its difference from the
  document. It compiles to 90 pages with no overfull box and no undefined
  reference. The scratchpad can be cleared; Section 1 has all texts.

---

## 5. House style and language: results of the checks

- *Definitions followed by an example.* 29 definitions. 24 are followed
  directly by an example. Four are followed by a remark, a convention or a
  theorem and then by the example (1.7, 1.25, 1.39, 1.47); this is the order
  of the outline. One has no example: 1.33 (D8).
- *Terms before their definition.* "moves" (D1); "S-orbit" by one item
  (D14). The terms "Fraïssé order class" and "Fraïssé limit" (D5), "Henson
  constraint" and "primitive admissible parameters" (D13) belong to cited
  sources. I found no other undefined term.
- *One word for one meaning.* "coordinate" / "component" / "entry" (D9).
  The letter D (D11). "points" and "elements" are declared equal in 1.9.
  The term "partners" (`defn:slice` (4)) is used in 3.19, 3.20 (2) and 3.21
  only; this is harmless.
- *Proofs.* Each of the 31 proofs starts with a description of its main
  steps or of its idea. Each part is announced. I found no step without a
  reason.
- *Goal first, conclusion last.* The long examples and remarks open with
  the goal ("We show ...", "We compute ...") and close with the conclusion.
- *Sentences.* My script finds nine sentences with more than 38 words. Two
  hits are artifacts (a display between two sentences). Three state a
  definition (`defn:least-supports`, `defn:ramsey-class`, the quotation in
  `rmk:ramsey-kpt`). Four are other sentences with 39 to 46 words; D15
  splits the longest one.
- *Language.* No contraction. No idiom found. The past tense occurs only
  where a remark says what somebody read or checked. The form "is" or "are"
  with a participle occurs 38 times; 20 of these are adjectives ("is
  balanced", "is closed", "is bounded"), and the others are passives in
  fixed phrases ("is fixed by every automorphism", "is determined by", "is
  coded by", "are joined by"). I propose no change.
- *The letter e* is not used for an element.

---

## 6. What I did not verify

1. The proofs of the cited theorems of the literature (in particular the
   Ramsey theorems of the third column of Table 4.1 and Cherlin's
   admissibility theorem). I read the statements only. The document says the
   same in `rmk:covered-basis`.
2. The proofs in the files `proof/*.md` and in the note that the document
   points to (Lemma 1.40, Lemma 3.16 and Corollary 3.27 of the note;
   Theorem 2.4 and Proposition 4.1 of the report; Theorem 5.6 and
   Proposition 7.2 of `14a-acl-theory.md`). I read the statements and the
   verdicts of their checks. The proof of `thm:main` does not use them.
3. The journal versions of [BPT13], [KPT05], [NVT10], [EHN21], [HN19],
   [Bod14], [Bod15], [GHL22]; their numbering can differ from the arXiv
   versions. D4 makes the versions visible to the reader.
4. The volume number of [Bod21] in its series.
5. The sources [EHN19], [Fra53], [Ram30].

## 7. Answers to the open issues of the merge

- *[Pon26].* The text is in the scratchpad (file named in Section 3.1). All
  nine citations agree with it. The identifier of the entry is the one on
  its first page; D7 adds the version and the date.
- *Terms of [KPT05] in the proof of `thm:kpt`.* D5.
- *Numbering of [BPT13].* Read in arXiv v4, as `rmk:question-reading` says;
  the journal version stays unverified (Section 6, item 3).
- *`eg:extremely-amenable` uses Aut(Eq).* The example says that the open
  sets are defined as in `conv:topology` (1). This is enough; the proof in
  the example uses only this topology.
- *The letter D.* D11 (optional).
- *Length (88 pages).* I propose additions of about two pages (D8, D10).
  Of the candidates for cuts that the merge names, the following carry a
  technique of (U5) and should stay: the last sentences of `eg:switch` (2),
  `eg:extraction` (2), `eg:twin-rule-exists`, item (5) of
  `eg:generic-slice-replacement`, `eg:generic-slice-replacement-graph`,
  `eg:fixed-classes` (2), the last sentences of `eg:support`.
