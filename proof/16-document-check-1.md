# Referee report 1 on ramsey-least-supports.tex (whole document)

Status: FINAL. Date: 2026-12-08.

Object: the merged document `/home/user/spaces_with_atoms/ramsey-least-supports.tex`
(5304 lines, 88 pages, 4 chapters, 169 numbered items). Lens: the mathematics.
I did not edit the document, the note or the chapter files.

## Result

1. **No statement is wrong.** I checked every step of every lemma, proposition,
   theorem and corollary. Every hypothesis that a proof uses is in its statement.
   No proof uses a later statement.
2. **The proof of `thm:main` is complete inside the document.** It uses
   `thm:ramsey-main` and `prop:reconstruction`. These use only items of
   Chapters 1 to 3 and two results of the literature: `thm:homogeneous-oligomorphic`
   and `thm:kpt` ([KPT05, Theorem 4.8] with [BPT13, Lemma 13]; I read both).
   No step depends on a pointer to the note or to a file of the repository.
3. **The carried-over proofs keep the mathematics of the note.** I extracted all
   items by label from both files and examined every difference (Section 2).
4. **The new material is correct.** I proved or recomputed every new claim, and
   I tried to refute the new claims with small examples (Section 3). A new
   program checks the numerical claims (Section 6).
5. **Defects.** I found five small defects (Section 1). None of them affects a
   proof. Defect 2 closes an open issue of the merge: the preprint [Pon26] is
   the file `references/pongracz-hexagon-2611.00356v1.pdf` of the repository,
   and I verified its nine citations there.
6. **Not verified by me.** Table 4.1 (`tab:covered`) and `rmk:covered-basis`
   rest on the repository report and on cited Ramsey theorems. The document
   says so. `thm:main` does not use them.

## Method

- I read the document from line 1 to line 5304 and checked each item when I
  read it. I recomputed every example by hand.
- I extracted every labelled environment (with its proof) from
  `ramsey-least-supports.tex` and from `experiment.tex` with one `awk` script,
  normalised the white space, and compared the two versions with `diff`
  (104 common labels; 11 identical; 93 with differences, all examined).
- I read the cited places in the texts of the sources (folder `dl` of the
  scratchpad and folder `references` of the repository); see Section 5.
- I wrote and ran the program
  `/home/user/spaces_with_atoms/experiments/local-coefficients/examples/doc16_ref1_checks.rs`
  and ran the four programs `doc16_ch1_examples.rs` to `doc16_ch4_examples.rs`
  again (all pass); see Section 6.
- I compiled the document three times in the scratchpad: no undefined
  reference, no overfull box, no `??` in the text.

## Section 0: table of all numbered statements

Verdicts: *correct*, *correct after repair*, *wrong*, *unverified*. The word
NEW marks an item that is not in the note in this form. "Pointer" means: the
item reports a statement of the note or of a repository file; I checked that
the statement is there, and I say what I proved myself.

| Item | Label | Verdict | Reason |
|---|---|---|---|
| Remark 1.1 | `rmk:intro-result` | correct | Agrees with defn:equivariant, defn:local-coefficients, defn:local-closure and thm:main. |
| Example 1.2 | `eg:intro-smallest` | correct | Recomputed: the three subspaces have (E_1, E_0) = (0, 0), (F, 0), (F, F); eg:conj-ord proves it. |
| Remark 1.3 | `rmk:intro-hypotheses` | correct | The three paraphrases agree with defn:ramsey-class, defn:no-algebraicity, defn:least-supports. |
| Remark 1.4 | `rmk:intro-sources` | correct | Read at the sources: YBK26 Thm 7.3, Thm 8.14, Sec. 8, App. F; Pon26 Sec. 2 and 6; Eva26 Prop. 2.5, Thm 2.8; KPT05 Thm 4.8. |
| Remark 1.5 | `rmk:intro-organisation` | correct | Agrees with the four chapters. |
| Remark 1.6 | `rmk:intro-origin` | correct | Section numbers of the note checked in its aux file (3.1, 3.2, 3.3, 4.1 to 4.5). The named reports exist. See defect 3 (which reports cover lem:slice and Section 4.4). |
| Definition 1.7 | `defn:relational-structure` | correct | Same content as the note. |
| Remark 1.8 | `rmk:finitely-many-relations` | correct | Follows from the definition. |
| Convention 1.9 | `conv:underlying-set` | correct | Adds "point" and "fixes"; the document uses them in this sense. |
| Example 1.10 | `eg:structures` | correct | Direct. |
| Definition 1.11 | `defn:automorphism` | correct | Same content as the note. |
| Example 1.12 | `eg:automorphisms` | correct | Direct. |
| Definition 1.13 | `defn:substructure` | correct | Identical to the note. |
| Example 1.14 | `eg:substructures` | correct | Recomputed. |
| Definition 1.15 | `defn:age` | correct | Same content as the note. |
| Example 1.16 | `eg:ages` | correct | Direct. |
| Definition 1.17 | `defn:isomorphism` | correct | Extended to structures of the type of A; defn:embedding and lem:extension need this form. |
| Example 1.18 | `eg:isomorphisms` | correct | Direct. |
| Definition 1.19 | `defn:homogeneous` | correct | Same content as the note. |
| Example 1.20 | `eg:homogeneous` | correct | (N, <): 0 -> 1 is an isomorphism of substructures with one point; every automorphism fixes 0. |
| Convention 1.21 | `conv:homogeneous` | correct | Convention. |
| Convention 1.22 | `conv:function-on-tuples` | correct | Convention. |
| Definition 1.23 | `defn:orbit` | correct | Same content as the note. |
| Example 1.24 | `eg:orbits` | correct | Direct from homogeneity. |
| Definition 1.25 | `defn:oligomorphic` | correct | Same content as the note. |
| Theorem 1.26 | `thm:homogeneous-oligomorphic` | correct | Cited (Cam13, Theorem 4 and Section 1.10 exist). Own argument: by homogeneity the orbit of a tuple is determined by the relations among its entries, and there are finitely many relations. |
| Example 1.27 | `eg:oligomorphic` | correct | Three orbits of pairs in Ord. |
| Definition 1.28 | `defn:embedding` | correct | Same content as the note. |
| Example 1.29 | `eg:embeddings` | correct | Recomputed. |
| Definition 1.30 | `defn:isomorphic-structures` | correct | Same content as the note. |
| Example 1.31 | `eg:isomorphic-structures` | correct | Direct. |
| Theorem 1.32 | `thm:fraisse-uniqueness` | correct | Cited (KPT05, Theorem 2.2, read). The statement fits: both structures are countably infinite and homogeneous. |
| Definition 1.33 | `defn:binary-relations` | correct | Standard. |
| Convention 1.34 | `conv:linear-order` | correct | Adds "preserves"; used in this sense. |
| Lemma 1.35 | `lem:extension` | correct | Proof checked: pi o h_0 extends g. Part (2) of the note is removed; no item of the document uses it. |
| Example 1.36 | `eg:test-structures` | correct | NEW. (1), (2), (3) read in KPT05, Section 6 (A): text before Thm 6.2, before Thm 6.4, before Thm 6.6. (4): existence rests on Lemmas 3.2 and 5.1 of the repository file (they exist); thm:main does not use it. |
| Definition 1.37 | `defn:no-algebraicity` | correct | Same content as the note. |
| Example 1.38 | `eg:no-algebraicity` | correct | New proof for the four structures checked case by case (order, edges, classes, convexity, C_{L'}); lem:extension is applied correctly. |
| Definition 1.39 | `defn:least-supports` | correct | Same content as the note; the remark on uniqueness moved to rmk:supports. |
| Remark 1.40 | `rmk:supports` | correct | (1), (2), (3) proved. Item (4) of the note is dropped; nothing uses it. |
| Example 1.41 | `eg:least-supports` | correct; (4) is a pointer | (1): BKL14 Ex. 4.12, Cor. 9.5 read; least support {0} recomputed. (2), (3): proved in the text. (4): Theorem 2.4 and Proposition 4.1 of the report exist; I did not prove them again. |
| Remark 1.42 | `rmk:coordinate-equivalences` | correct (pointer) | Lemma 1.40 of the note states it (read). Not used. |
| Definition 1.43 | `defn:ramsey-class` | correct | Same content as the note. |
| Example 1.44 | `eg:ramsey-class` | correct | (1): theorem of Ramsey. (2): recomputed by hand and by program (4 of 24 orders M contain the two triples; chi is never constant). (3): KPT05 Thm 6.1, 6.2, 6.4, 6.6, Cor. 6.8 read; the last sentence refers to the next item (defect 5). |
| Remark 1.45 | `rmk:ramsey-kpt` | correct | NEW as a remark (from the proof of thm:kpt in the note). Compared with KPT05, Section 1 (D) and Section 3; the cases k = 1, B empty, no copy are treated. |
| Table 1.1 | `tab:test-structures` | correct | Agrees with eg:no-algebraicity, eg:least-supports, eg:ramsey-class. |
| Convention 1.46 | `conv:vector-spaces` | correct | Convention. |
| Definition 1.47 | `defn:lin` | correct | Same content as the note. |
| Convention 1.48 | `conv:formal-sums` | correct | Convention. |
| Example 1.49 | `eg:lin` | correct | Identical to the note. |
| Remark 1.50 | `rmk:tensor` | correct | Basis argument. |
| Definition 1.51 | `defn:equivariant` | correct | Same content as the note. |
| Example 1.52 | `eg:eq-subspaces` | correct | YBK26, Example 4.2 read. |
| Definition 1.53 | `defn:increasing-tuples` | correct | Same content as the note. |
| Example 1.54 | `eg:increasing-tuples` | correct | Inj(2, 3) has three elements. |
| Definition 1.55 | `defn:local-coefficients` | correct | Same content as the note. |
| Example 1.56 | `eg:local-coefficients` | correct | Recomputed: (0, 0), (0, 1), (0, -1) in Ord; (1, 0, -1, 0) in the random ordered graph. |
| Definition 1.57 | `defn:local-closure` | correct | NEW. Agrees with conv:local-coefficients (3) and with YBK26, Definition F.2. |
| Example 1.58 | `eg:conj-ord` | correct | The new direct proof is checked step by step. |
| Remark 1.59 | `rmk:local-closure` | correct | W is a subset of its local closure by the definition of E_Q. |
| Example 1.60 | `eg:local-closure-pairs` | correct | NEW. Recomputed by hand. A finite form (points 0..n-1, n = 5, 6, 7, over F_2, F_3, F_5) is checked by program. |
| Theorem 1.61 | `thm:main` | correct | Statement as prescribed. Proof (Section 3.5) checked; it uses only thm:ramsey-main and prop:reconstruction. |
| Remark 1.62 | `rmk:plan` | correct | Agrees with the proofs of prop:reconstruction and thm:ramsey-main. |
| Remark 1.63 | `rmk:related` | correct | YBK26 Thm 7.3, Thm 8.14, first lines of App. F.1; Pon26 Thm 6.1; judgement, Section 0.2 read. |
| Remark 2.1 | `rmk:chap-cogs` | correct | Agrees with the items of Chapter 2. |
| Convention 2.2 | `conv:parameters` | correct | Items (9) and (10) come from defn:balanced of the note; same content. |
| Example 2.3 | `eg:parameters` | correct | NEW. Two {0}-orbits of length 1; mixed tuple (1, 4); atoms 1, 3, 5. |
| Lemma 2.4 | `lem:finitely-many-orbits` | correct | Proof checked. |
| Definition 2.5 | `defn:balanced` | correct | Same content as the note. |
| Example 2.6 | `eg:balanced` | correct | Recomputed. |
| Remark 2.7 | `rmk:balanced` | correct | NEW. (1): Inj(m-1, m) is the set of the delta_j. (3): the two sums agree for O = Q. |
| Lemma 2.8 | `lem:projections` | correct | Proof checked; (2) now says "for m >= 1". |
| Definition 2.9 | `defn:switch` | correct | Identical to the note. |
| Example 2.10 | `eg:switch` | correct | (2) NEW; (sw1), (sw2), (sw3) recomputed; (2, 6) is no switch over {1, 3, 5}. |
| Lemma 2.11 | `lem:switch` | correct | Identical to the note; proof checked. |
| Definition 2.12 | `defn:duo-orbit` | correct | Part (2) refers forward to lem:cogs (1) (as in the note). No circle: the proof of lem:cogs (1) does not use cogs. See defect 4. |
| Example 2.13 | `eg:duo-orbit` | correct | Exactly two duo orbits; Cog = BLin for points of Ord. |
| Lemma 2.14 | `lem:duo-orbit-one-pair` | correct | Proof checked. |
| Lemma 2.15 | `lem:cogs` | correct | Proof checked. |
| Example 2.16 | `eg:cogs` | correct | NEW. Recomputed: cog((1,3),(2,4)) = v; ((1,2),(3,4)) lies in no duo orbit. |
| Example 2.17 | `eg:duo-orbit-graph` | correct | NEW. Four duo orbits of points; adjacency conditions for m = 2. |
| Remark 2.18 | `rmk:duo-orbits-exist` | correct (pointer) | Lemma 3.16 of the note (lem:switches-exist) states it (read). Not used. |
| Lemma 2.19 | `lem:coefficient-spaces` | correct | Proof checked. |
| Convention 2.20 | `conv:local-coefficients` | correct | Same content as the note. |
| Lemma 2.21 | `lem:local-closure` | correct | Identical to the note; proof checked. |
| Example 2.22 | `eg:local-closure-ord` | correct | NEW. E_O = F, E_{Q_1} = {(0, mu)}, E_{Q_0} = 0; items (3), (4) recomputed. |
| Lemma 2.23 | `lem:extraction` | correct | Induction on k checked, cases (a) and (b); (1) and (2) follow. |
| Example 2.24 | `eg:extraction` | correct | NEW. Recomputed by hand and by program. |
| Lemma 2.25 | `lem:balanced-local` | correct | Proof checked. |
| Remark 2.26 | `rmk:balanced-invisible` | correct | NEW. Proof checked (Q o iota = Q', then lem:projections (3)). |
| Lemma 2.27 | `lem:lifting` | correct | Proof checked. |
| Example 2.28 | `eg:lifting` | correct | NEW. Recomputed. |
| Proposition 2.29 | `prop:reconstruction` | correct | Induction checked, also for d = 0 and for the orbit of length 0. |
| Example 2.30 | `eg:reconstruction` | correct | NEW. Recomputed: u = w_1 + cog((1,3),(2,5)). |
| Remark 3.1 | `rmk:chap-proof` | correct | Agrees with Chapter 3. |
| Convention 3.2 | `conv:topology` | correct | Adds "additive" and "moves". |
| Definition 3.3 | `defn:extremely-amenable` | correct | Identical to the note. |
| Example 3.4 | `eg:extremely-amenable` | correct | The proof of continuity is now given and is correct. |
| Theorem 3.5 | `thm:kpt` | correct | KPT05 Thm 4.8 and BPT13 Lemma 13 read; they say what the proof uses. The proof uses two terms of KPT05 without a definition (defect 1). |
| Lemma 3.6 | `lem:character` | correct | NEW (Step 1 of the proof of lem:fixed-classes in the note). Checked for prime fields of both kinds. |
| Lemma 3.7 | `lem:invariant-additive` | correct | NEW (last step of that proof). Checked. |
| Lemma 3.8 | `lem:fixed-classes` | correct | Proof checked: Y closed, action well defined and continuous, fixed point. |
| Example 3.9 | `eg:fixed-classes` | correct | NEW. rho_1(v) - rho_2(v) = v recomputed. |
| Example 3.10 | `eg:circular-subspace` | correct | NEW in this form. The identity (3.1) holds for all 24 linear orders (program); phi is well defined, linear and invariant. |
| Example 3.11 | `eg:fixed-classes-fails` | correct | Recomputed with eg:circular-subspace (5). |
| Lemma 3.12 | `lem:support` | correct | Proof checked: relation well defined and invariant; Y is a subset of S. |
| Example 3.13 | `eg:support` | correct | NEW. The claim is proved; for Aut(Ord/{4}) the least support is {4}. |
| Example 3.14 | `eg:support-fails` | correct | Recomputed. |
| Definition 3.15 | `defn:twin-pair` | correct | Same content as the note; the equivalent form moved to rmk:twin-pair. |
| Example 3.16 | `eg:twin-pair` | correct | Direct. |
| Remark 3.17 | `rmk:twin-pair` | correct | NEW as a remark. (tp1) and (tp2) are equivalent to the definition, by lem:duo-orbit-one-pair. |
| Definition 3.18 | `defn:slice` | correct | Identical to the note. |
| Example 3.19 | `eg:slice` | correct | Recomputed: v = I_3(w) - I_4(w). |
| Lemma 3.20 | `lem:slice` | correct | Proof checked; the bijection in (3) is now explicit. |
| Example 3.21 | `eg:slice-lemma` | correct | NEW. Recomputed. |
| Definition 3.22 | `defn:twin-rule` | correct | Identical to the note. |
| Example 3.23 | `eg:twin-rule` | correct | (t1) to (t4) checked. |
| Example 3.24 | `eg:twin-rule-graph` | correct | (t1) to (t4) checked; lem:binary of the note is replaced by a direct argument. |
| Lemma 3.25 | `lem:twin-rule-exists` | correct | Proof checked: compact space, finite intersection property, action, fixed point. |
| Lemma 3.26 | `lem:twin-rule-pairs` | correct | Proof checked. |
| Example 3.27 | `eg:twin-rule-exists` | correct | NEW. Y_0 has exactly two elements. |
| Lemma 3.28 | `lem:twin-rule-switch` | correct | NEW (part (b) of the proof of lem:twin-rule-cogs in the note). pi_j(D_2) = D_1 and the corrected automorphisms are checked. |
| Lemma 3.29 | `lem:twin-rule-cogs` | correct | Proof checked; same mathematics as the note. |
| Example 3.30 | `eg:twin-rule-cogs` | correct | NEW. pi_1(4) = 5, kappa_1(5) = 4, kappa_1 pi_1 fixes every x >= 3 (program). |
| Lemma 3.31 | `lem:generic-slice-replacement` | correct | Proof checked for m = 1 and m >= 2. |
| Example 3.32 | `eg:generic-slice-replacement` | correct | Item (5) NEW; h(u) - u recomputed by hand and by program. |
| Figure 3.1 | `fig:twin-rule` | correct | Agrees with eg:generic-slice-replacement (2). |
| Example 3.33 | `eg:generic-slice-replacement-graph` | correct | NEW. Recomputed. |
| Theorem 3.34 | `thm:ramsey-main` | correct | Proof checked; every hypothesis that it uses is in the statement. |
| Example 3.35 | `eg:ramsey-main` | correct | Agrees with eg:support, eg:fixed-classes, eg:twin-rule-cogs. |
| Remark 4.1 | `rmk:chap-scope` | correct | No statement of Chapters 1 to 3 depends on Chapter 4 (checked). |
| Convention 4.2 | `conv:scope` | correct | Convention. |
| Remark 4.3 | `rmk:hypotheses-used` | correct | NEW. I checked that no other step uses the three hypotheses. |
| Example 4.4 | `eg:ramsey-needed` | correct | NEW in this form. The local closure of W is D, and W is not D (recomputed). Least supports of A_1 is a pointer (eg:least-supports (4)). |
| Example 4.5 | `eg:least-supports-needed` | correct | NEW in this form. Recomputed. |
| Remark 4.6 | `rmk:least-supports-necessary` | correct as a pointer | Corollary 5.7 (3) and Theorem 5.6 of the file say this (read). I proved the case d = 1 directly; I did not check the proof of Theorem 5.6 again. |
| Lemma 4.7 | `lem:fixed-points` | correct | NEW. Proof checked; Step 1 uses the linear order; no hidden hypothesis. |
| Remark 4.8 | `rmk:fixed-points` | correct | Follows from lem:fixed-points. |
| Example 4.9 | `eg:fixed-points` | correct; (1) is a pointer | (2): I proved homogeneity again. (1): Lemma 7.1 and Proposition 7.2 (2) of the file exist and say this; I checked d = 1 by hand. |
| Remark 4.10 | `rmk:imaginaries` | correct (pointer) | Definition 5.1 and Proposition 5.3 (2) of the file read. |
| Remark 4.11 | `rmk:every-length` | correct | v_k has 4k atoms; Conjecture 2.27 and Corollary 3.27 of the note read. |
| Remark 4.12 | `rmk:covered` | correct | Describes the table. |
| Remark 4.13 | `rmk:covered-basis` | unverified in part | Reports what the report and the judgement say (Sections 0.2, 1.1, 1.3 of the judgement read). The argument for row 5 is correct. I did not check the proofs of the report. |
| Table 4.1 | `tab:covered` | unverified | No algebraicity and least supports rest on the repository report; the Ramsey theorems are citations. I read KPT05 Thm 6.2, 6.3, 6.5 and BF13 Thm 5.4. thm:main does not use the table. |
| Definition 4.14 | `defn:expansion` | correct | Standard. |
| Example 4.15 | `eg:expansion` | correct | Direct. |
| Question 4.16 | `question:bpt` | correct | Text read in BPT13 (arXiv v4), Problem 27. |
| Conjecture 4.17 | `conj:bodirsky` | correct | Text read in Bod15, Conjecture 1.1. |
| Remark 4.18 | `rmk:question-reading` | correct | Quoted sentence read in BPT13. For structures with a linear order, a copy is the image of exactly one embedding. |
| Remark 4.19 | `rmk:expansion-status` | correct | Read: HK25 Question 6.2, Thm 6.31, Conj. 6.37, Sec. 8.1.1; BPT13 Problem 28; Bod21 Conj. 11.1.1, Thm 11.1.14; Bod15 Sec. 7.3; Eva26 Sec. 1.2. The example "Ord is finitely bounded" is correct. |
| Corollary 4.20 | `cor:reducts` | correct | NEW. Direct from thm:main, since Aut(A) is a subset of G. |
| Example 4.21 | `eg:reducts` | correct | NEW. Local coefficients recomputed. I found an explicit decomposition of the clique vector into four squares (Section 3 of this report; program, item 7). |
| Remark 4.22 | `rmk:reducts-solvability` | correct | Eva26, Remarks 2.10 read; the vectors g.t_i lie in finitely many orbits (own argument). |
| Remark 4.23 | `rmk:solvability` | correct | GHL22 Thm 6.1 and Eva26 Remarks 2.11 read. |
| Definition 4.24 | `defn:orbit-count` | correct | Identical to the note. |
| Example 4.25 | `eg:orbit-count` | correct | Seven cells. |
| Convention 4.26 | `conv:cells` | correct | NEW as a convention (from the proof of lem:orbit-count-ord in the note). |
| Lemma 4.27 | `lem:orbit-count-ord` | correct | Proof checked; formula compared with a count by brute force for n <= 5, d <= 4 (program). |
| Remark 4.28 | `rmk:orbit-count-ord` | correct | 7 and 25 recomputed; leading coefficient 2^d / d!. |
| Lemma 4.29 | `lem:orbit-count-graph` | correct | Proof checked; lem:binary of the note is replaced by a direct argument. |
| Remark 4.30 | `rmk:orbit-count-bound` | correct | Identical to the note; inequality checked. |
| Definition 4.31 | `defn:omega` | correct | Same content as the note. |
| Example 4.32 | `eg:omega` | correct | Recomputed. |
| Theorem 4.33 | `thm:evans` | correct | Eva26 Thm 1.4, Def. 2.4, Def. 2.6, Thm 2.8 and the definition of a sort read; the hypotheses hold; P is finite. |
| Example 4.34 | `eg:evans` | correct | The 25 vectors have rank 6, and Omega_S(u) lies in their span (program). |
| Lemma 4.35 | `lem:local-test` | correct | Proof checked. |
| Example 4.36 | `eg:local-test` | correct | Recomputed. |
| Example 4.37 | `eg:local-test-pairs` | correct | NEW. 41 and 129 recomputed; nine sums. |
| Remark 4.38 | `rmk:solvability-cost` | correct | Degree k + 2d checked (also if k < d); the example in (3) recomputed. |

Count: 169 items; 161 *correct*; 6 *correct* with a pointer part that I did
not prove again; 2 *unverified* (in part); 0 *correct after repair*; 0 *wrong*.

## Section 1: defects, ordered by importance

No defect concerns the truth of a statement. Line numbers are those of
`ramsey-least-supports.tex`.

### Defect 1. `thm:kpt` (Theorem 3.5), proof, lines 2602 to 2605: two terms are not defined

The proof says that a class "is a Fraïssé order class in the sense of [KPT05],
and A is its Fraïssé limit". The document does not define these terms, and the
proof does not say where [KPT05] proves the claim. The claim is true: I read
[KPT05], Definition 2.4 and the two sentences after it, and the definition of
an order class before Theorem 4.7. Repair: replace the sentence

```latex
  So the class of all finite structures that are isomorphic to
  $\A|_B$ for a non-empty finite set $B \subseteq \A$ is a
  Fra\"iss\'e order class in the sense of \cite{KPT05}, and $\A$ is its
  Fra\"iss\'e limit. This class has the Ramsey property of
```

by

```latex
  Let $\mathcal K_0$ be the class of all finite structures that are
  isomorphic to $\A|_B$ for a non-empty finite set $B \subseteq \A$.
  We use three terms of \cite{KPT05}. A \emph{Fra\"iss\'e structure}
  is a countably infinite homogeneous structure in which every finite
  set lies in a finite substructure \cite[Definition~2.4]{KPT05}. The
  structure $\A$ is one, since it has only relations. The class
  $\mathcal K_0$ is the age of $\A$ in the sense of \cite{KPT05}. So
  $\mathcal K_0$ is a \emph{Fra\"iss\'e class}, and $\A$ is its
  \emph{Fra\"iss\'e limit} \cite[text after Definition~2.4]{KPT05}.
  An \emph{order class} is a class of structures in which one fixed
  relation is a linear order \cite[text before Theorem~4.7]{KPT05}.
  Since one relation of $\A$ is a linear order, $\mathcal K_0$ is an
  order class. The class $\mathcal K_0$ has the Ramsey property of
```

The rest of the proof is unchanged.

### Defect 2. Bibliography, entry [Pon26], lines 5285 to 5289: the source can be found

The merge reports that the identifier `hexagon:2611.00356` cannot be resolved
and that the nine citations of [Pon26] are not verified. The preprint is in
the repository: `references/pongracz-hexagon-2611.00356v1.pdf` (title, author
and date agree; the file `proof/01-technique.md` names it). I read its text
and verified all nine citations: Section 2 and Section 6 (`rmk:intro-sources`,
`rmk:chap-cogs`), Section 6.2 (`defn:lin`), Definition 2.1 (`defn:balanced`),
Example 2.2 (`eg:balanced`), Definitions 2.3 and 2.4 (`defn:duo-orbit`),
formula (5) (`lem:cogs`), Theorem 6.1 (`prop:reconstruction`, `rmk:related`).
Repair: replace the entry by

```latex
\bibitem{Pon26}
  A.~Pongr\'acz.
  \newblock Finite-length permutation modules for free-amalgamation
  structures of arbitrary arity.
  \newblock Preprint hexagon:2611.00356v1, 10 November 2026.
  \newblock A copy is in the folder \texttt{references} of the
  repository of this document.
```

and add to the comment before the bibliography (after line 5168) the lines

```latex
% [Pon26]: references/pongracz-hexagon-2611.00356v1.pdf; [YBK26]:
% references/yang-bojanczyk-klin-2605.21681.pdf (files of the
% repository).
```

(A longer entry with the full file name gives underfull boxes of badness
10000 on the narrow page; the short form above gives none.)

### Defect 3. `rmk:intro-origin` (Remark 1.6), lines 257 to 260: the remark does not say who checked `lem:slice` and Section 4.4

The remark names the reports on Sections 3.1 and 3.2 and on Chapter 4 of the
note "without its Section 4.5". A reader can conclude that nobody checked
`lem:slice` (from Section 3.3 of the note) and Section 4.4. In fact the
reports `proof/08-check-A.md` and `proof/08-check-B.md` cover `defn:slice` and
`lem:slice`, and the referees of this document checked Section 4.4 (file
`ramsey-parts/ch4-check.md` and this report). Repair: replace

```latex
  which comes from Section~3.3 of the note. Section~4.5 of the note is
  \cref{sec:solvability} here.
```

by

```latex
  which comes from Section~3.3 of the note. The reports on Chapter~4
  of the note also cover \cref{defn:slice,lem:slice}. Section~4.5 of
  the note is \cref{sec:solvability} here. No report on the note
  covers it. The referees of this document checked
  \cref{sec:solvability}; their reports are the files
  \texttt{ramsey-parts/\allowbreak ch4-check.md} and
  \texttt{proof/\allowbreak 16-document-check-1.md}.
```

### Defect 4. `defn:duo-orbit` (Definition 2.12), part (2), lines 1702 to 1703: a definition uses a later lemma

The cog is defined as an element of `Lin_F Q`. This needs that every mixed
tuple is in Q, which is `lem:cogs` (1), three items later. There is no circle:
the proof of `lem:cogs` (1) uses only part (1) of the definition, `lem:switch`
and the fact that a duo orbit is an orbit. The text should say this. Repair:
replace

```latex
    $Q$. By \cref{lem:cogs}~(1) below, every mixed tuple
    $\mixed{\tuple{a}}{\tuple{b}}{K}$ is in $Q$. The \emph{cog} of
```

by

```latex
    $Q$. Every mixed tuple $\mixed{\tuple{a}}{\tuple{b}}{K}$ is in
    $Q$. \Cref{lem:cogs}~(1) below proves this; its proof uses only
    part~(1) of this definition. The \emph{cog} of
```

### Defect 5. `eg:ramsey-class` (Example 1.44), item (3), lines 808 to 810: a reference to the next item

Item (3) says "By `rmk:ramsey-kpt`", and the remark is the next item. The
remark does not use the example, so there is no circle. Repair: replace

```latex
    $n < \omega$. By \cref{rmk:ramsey-kpt}, the Ramsey property
    of \cite[Section~3]{KPT05} for the finite structures that embed
    into $\A$ is the property of \cref{defn:ramsey-class}.
```

by

```latex
    $n < \omega$. These sources use the Ramsey property of
    \cite[Section~3]{KPT05}. \Cref{rmk:ramsey-kpt} below shows that,
    for the finite structures that embed into $\A$, it is the
    property of \cref{defn:ramsey-class}.
```

### Points that I accept without repair

- `thm:main` says "for every m ≤ d"; the meaning is m in {0, …, d}, as in
  `defn:local-closure`. The statement is the prescribed one.
- Table 1.1, `eg:conj-ord`, `eg:local-closure-pairs` and `eg:local-closure-ord`
  name `thm:main` before or outside its proof. They prove their claims
  directly; they do not use the theorem.
- `eg:extremely-amenable` uses `thm:kpt` "below" for the first sentence only;
  `eg:fixed-classes` uses this sentence. `thm:kpt` does not use the example.
- The letter D is a subspace in `eg:circular-subspace`, `eg:fixed-classes-fails`
  and `eg:ramsey-needed`, and a finite set elsewhere. The two uses do not meet
  in one item.
- The pointers to the note carry the right numbers. I checked them in the aux
  file of the note: Lemma 1.40 (`lem:least-supports-coordinates`), Example 2.17,
  Remarks 2.18 and 2.23, Conjecture 2.27, Lemma 3.16 (`lem:switches-exist`),
  Corollary 3.27 (`cor:degree-one`), entries 23 and 24 of Table 1.1. I read
  these items; they say what the document reports.
- The numbering "Problem 27" and "Problem 28" of [BPT13] is that of
  arXiv:1012.2381v4 (I read the same text); the document says so.

## Section 2: comparison with experiment.tex

Method: one `awk` script extracts each theorem-like environment with its label
and the proof that follows it; `diff` compares the two versions after
normalisation of white space. Of the 104 labels that occur in both files, 11
are identical (`defn:substructure`, `defn:switch`, `lem:switch`, `defn:slice`,
`defn:twin-rule`, `defn:extremely-amenable`, `defn:orbit-count`,
`lem:local-closure`, `eg:lin`, `rmk:orbit-count-bound`,
`thm:homogeneous-oligomorphic`). I examined the other 93 differences. They are
of four kinds.

**(a) Wording only** (announcements, one sentence per step, names of
variables, references of the outline in place of references of the note):
`lem:finitely-many-orbits`, `lem:projections`, `lem:duo-orbit-one-pair`,
`lem:cogs`, `lem:coefficient-spaces` (basis λ_1, …, λ_n in place of
e_1, …, e_n), `lem:extraction`, `lem:balanced-local`, `lem:lifting`,
`prop:reconstruction`, `lem:support`, `lem:twin-rule-exists`,
`lem:twin-rule-pairs`, `lem:generic-slice-replacement`, `thm:ramsey-main`,
`lem:local-test`, all definitions and conventions, and the examples that are
not named below.

**(b) A proof is split into lemmas or a part is moved; the mathematics is the
same.**

| Item of the note | Items of the document | Check |
|---|---|---|
| proof of `lem:fixed-classes`, Step 1 and the end of Step 4 | `lem:character`, `lem:invariant-additive` | the same functions f, g, ψ; the same computation of χ(v) |
| proof of `lem:twin-rule-cogs`, part (b) | `lem:twin-rule-switch` | the same automorphisms ρ and κ_j π_j, the same sets D_1, D_2 |
| `defn:twin-pair`, second half | `rmk:twin-pair` | the same equivalence, now with the names (tp1), (tp2) |
| proof of `thm:kpt`, comparison of the two Ramsey properties | `rmk:ramsey-kpt` | the same comparison, with all cases written out; the proof of `thm:kpt` adds that the structure C is not empty |
| `defn:balanced` (1), notation λ · u and Q ∘ ι | `conv:parameters` (9), (10) | the same notation |
| `defn:least-supports`, uniqueness of a least support | `rmk:supports`, first lines | the same sentence |
| proof of `lem:orbit-count-ord`, definition of the cells | `conv:cells` | the same sets |

**(c) A part of the note is removed.** `lem:extension` (2) and `rmk:supports`
(4) are removed. I searched the document: no item uses them.

**(d) An argument is replaced.** Each replacement is correct.

| Item | Change | Check |
|---|---|---|
| `lem:slice` (3) | s is now a tuple of Θ ∘ δ_j, and the bijection between the two index sets of the sums is stated | correct; the note leaves the bijection to the reader |
| `lem:orbit-count-ord`, Step 1 | "if a_j ∈ S or a'_j ∈ S" in place of "if a_j ∈ S" | correct; the map f needs both cases |
| `lem:orbit-count-graph`, `eg:twin-rule-graph` | `lem:binary` of the note is replaced by: the relations have arity 2 and are irreflexive, so pairs decide | correct |
| `thm:evans` | "a vector whose atoms lie in S" in place of V_S; the sort is the set of increasing d-tuples in place of A^d | correct: a sort of [Eva26] is a finite union of orbits (Section 1.3 there) |
| `eg:fixed-classes-fails` | φ(t(a', b', c')) = 0 by `eg:circular-subspace` (5), without the extra point p | correct |
| `eg:conj-ord` | a direct proof replaces the citation `rmk:conj-known` | correct, checked step by step |
| `eg:least-supports` (1) | the citation [BKL14] and one computed least support replace the argument with coordinate equivalences | correct |
| `eg:no-algebraicity` | Eq is dropped; a new proof treats the four test structures | correct |
| `rmk:solvability-cost` (3) | the example is now explicit: T = {a − b}, u = a − c | correct |
| `rmk:solvability` | [GHL22, Theorem 6.1] is quoted as a decidability result | agrees with the source |

## Section 3: the new material

**`eg:test-structures` and Table 1.1.** (1) to (3): the descriptions agree
with [KPT05], Section 6 (A): the text before Theorem 6.2, the item (iii) with
Theorem 6.4, the item (iv) before it, and the text before Theorem 6.6. For (2)
the source states "exactly n classes" and "every class is dense". (4): the
definition of C_L and the claim "embeds if and only if" agree with the
repository file; the existence rests on that file. The entries of Table 1.1
agree with the three examples. The proof of `eg:no-algebraicity` is new; I
checked the four cases, in particular that the classes of the structure Y
stay convex in case (3) (three positions of the new point in a triple).

**`defn:local-closure`, `eg:conj-ord`, `eg:local-closure-pairs`,
`eg:local-closure-ord`.** Recomputed by hand. For `eg:local-closure-pairs` the
program checks a finite form: on the points 0, …, n − 1 (n = 5, 6, 7; fields
F_2, F_3, F_5), every vector without the atom 0 that satisfies r_x = s_x for
all x lies in the span of the vectors t(a, b, c).

**New examples of Chapters 2 and 3.** All vector identities are recomputed by
hand and by the program: `eg:extraction`, `eg:lifting`, `eg:reconstruction`,
`eg:fixed-classes`, `eg:twin-rule-cogs` (with the maps π_1 and κ_1),
`eg:generic-slice-replacement` (2), (3), (5). `eg:support`: I checked the
claim "Aut(Ord/T') ⊆ K implies Aut(Ord/T' \ {z}) ⊆ K"; the map that sends
h_z(z) to π(z) and fixes T' preserves <, since both points lie between z and
the next element of T'. `eg:twin-rule-exists`: (t2) holds exactly for the two
intervals with the end point z, and (t3) forces one side.

**`eg:circular-subspace`.** The formula [(x, y, z) ∈ R] = s(x, y) + s(y, z) −
s(x, z) and the identity (3.1) hold for all 24 linear orders of four points
(by hand for the six orders of a triple; by program for all). The function φ
is well defined on D, linear and invariant. So W is an equivariant subspace,
and `eg:fixed-classes-fails` and `eg:ramsey-needed` follow.

**Section 4.1.**
- `lem:fixed-points`: the proof is correct. Step 1 uses the linear order (a
  bijection of a finite linearly ordered set that preserves < is the
  identity). Attempts to refute: the structure A' of `eg:fixed-points` (2) has
  algebraicity and no fixed point; the class {(0, 1)} of equality is supported
  by {(0, 1)} and by {(0, 0)} but not by the empty set; so A' has no least
  supports up to length 1, as the lemma needs. The structure Ord^c has a fixed
  point and algebraicity, and it has least supports up to length 1 (the class
  {c} has the least support ∅, a class {a} has the least support {a}); this
  agrees with the lemma.
- `eg:fixed-points` (2): own proof of homogeneity. A partial isomorphism f
  between finite substructures induces a map g on first coordinates; g is
  well defined since N is preserved; g is strictly increasing, since
  f(r, i) and f(r', j) with r < r' can only have equal first coordinates if
  they are N-related, and N is preserved in both directions. So g extends to
  an automorphism of (Q, <), which gives an automorphism that extends f.
- `rmk:least-supports-necessary`: a pointer. Own proof for d = 1: let ~ be an
  invariant equivalence relation on an orbit O of points, with a class that
  has no least support. If ~ is equality, the class {a} has the least support
  {a} by no algebraicity. If ~ has one class, the least support is ∅. So ~
  has at least two classes, and a class with two points a ≠ b. The subspace W
  of all vectors on O with all class sums 0 contains a − b, so E_{Q_1} = F
  for Q_1 = O, and the coordinate of O in E_{Q_0} is 0. Hence a − c with c in
  another class lies in the local closure, but not in W.
- `eg:ramsey-needed`, `eg:least-supports-needed`: recomputed (the sets E_Q
  and the local closures).

**`cor:reducts` and `eg:reducts`.** The corollary is direct. In the example I
recomputed the four entries of the local coefficient at a point and the sets
E_Q. If the characteristic of F is not 2, the second property implies the
third one. In characteristic 2 it does not (take three pairwise adjacent
points and the coefficient 1 at each of the three pairs). So the list of
three properties is correct in every characteristic. Test of the last
claim by an explicit formula: let y_1, …, y_4 be pairwise adjacent. Choose
points s, t such that s is adjacent to y_2, y_4 and t, and not to y_1, y_3,
and t is adjacent to y_1, y_3, and not to y_2, y_4 (they exist, since every
finite ordered graph embeds). Then (y_1, y_2, s, t), (y_3, y_2, s, t),
(y_3, y_4, s, t), (y_1, y_4, s, t) are squares, and

  γ(y_1, y_2, s, t) − γ(y_3, y_2, s, t) + γ(y_3, y_4, s, t) − γ(y_1, y_4, s, t)
  = {y_1, y_2} − {y_2, y_3} + {y_3, y_4} − {y_4, y_1}.

So the vector of the example is a linear combination of four vectors γ(x),
as the example says (program, item 7).

**Section 4.4.**
- `lem:orbit-count-ord`: proof checked; the formula agrees with a count by
  brute force for all n ≤ 5 and d ≤ 4. Values: N_1 = 7 and N_2 = 25 for n = 3;
  N_2 = 41 and N_3 = 129 for n = 4; N_1 = 2n + 1.
- `rmk:orbit-count-ord`: the leading coefficient is the sum of 1/(j! (d − j)!),
  which is 2^d / d!.
- `lem:orbit-count-graph`, `rmk:orbit-count-bound`: checked;
  (n + 1)^k − n^k ≤ k (n + 1)^(k − 1).
- `thm:evans`: compared with [Eva26]: Theorem 1.4 and its proof, Definitions
  2.4 and 2.6, Theorem 2.8, and the definitions of a sort, of a Ramsey class
  and of a Ramsey structure in Section 1.3. The hypotheses hold: the finite
  substructures of A are rigid, the age is a Ramsey class in the sense of
  [Eva26] by `rmk:ramsey-kpt`, the set of increasing d-tuples is a finite
  union of orbits, and u is fixed by Aut(A/S). The bound |P| ≤ Σ N_{k_t}(S) is
  correct.
- `eg:evans`: the 25 vectors Ω_S(p) have rank 6 over F_2, F_3, F_5, F_7 and
  F_1000003, and Ω_S(u) = (0, 3, 0, −1, 0, −2, 0) lies in their span.
- `lem:local-test`: both parts checked. `eg:local-test-pairs`: local
  coefficients of t_0 and of u recomputed; nine sums (two at each of four
  points, and the total).
- `rmk:solvability-cost`: (1) the degree k + 2d is correct, also if every
  vector of T is 0; (2) there are 2^d functions ι in the sets Inj(m, d),
  m ≤ d; (3) the example is correct: the local closure of the span of the
  vectors π(a − b) is the set of all vectors with sum 0.

**Where each hypothesis is needed (test of `rmk:hypotheses-used`).** For the
three test structures that fail one hypothesis, the step of the proof that
fails is the step that the remark names: A_1 (no Ramsey class): the
conclusion of `lem:fixed-classes` fails (`eg:fixed-classes-fails`); the
structures (2) and (3) (no least supports): the conclusion of `lem:support`
fails (`eg:support-fails`). In a structure with a fixed point c (Ord^c of
`eg:fixed-points`), no automorphism moves c. So Step 2 of the proof of
`lem:twin-rule-exists` fails for z = c, and the conclusion of
`lem:generic-slice-replacement` fails for the atom c.

## Section 4: logical order

- `thm:main` ← `thm:ramsey-main`, `prop:reconstruction`.
- `prop:reconstruction` ← `thm:homogeneous-oligomorphic` (cited),
  `lem:local-closure`, `lem:balanced-local`, `lem:coefficient-spaces`,
  `lem:lifting`; `lem:lifting` ← `lem:local-closure`, `defn:duo-orbit`,
  `lem:extraction`, `lem:cogs`; `lem:extraction` ← `lem:switch`;
  `lem:cogs` ← `lem:switch`, `lem:projections`, `rmk:balanced`.
- `thm:ramsey-main` ← `lem:cogs`, `thm:kpt` (cited), `lem:generic-slice-replacement`,
  `lem:support`, `lem:projections`, `lem:fixed-classes`;
  `lem:generic-slice-replacement` ← `lem:twin-rule-exists`, `lem:twin-rule-pairs`,
  `lem:slice`, `lem:twin-rule-cogs`; `lem:twin-rule-exists` ←
  `lem:finitely-many-orbits`; `lem:twin-rule-cogs` ← `lem:slice`,
  `lem:twin-rule-switch`, `lem:duo-orbit-one-pair`; `lem:twin-rule-pairs` ←
  `rmk:twin-pair`; `lem:support` ← `rmk:supports`; `lem:fixed-classes` ←
  `lem:character`, `lem:invariant-additive`; `thm:kpt` ← `rmk:ramsey-kpt`.
- Every arrow points to an earlier item. The only forward references are in
  definitions, examples and remarks: `defn:duo-orbit` (2) → `lem:cogs` (1)
  (defect 4), `eg:ramsey-class` (3) → `rmk:ramsey-kpt` (defect 5),
  `eg:extremely-amenable` → `thm:kpt`, `rmk:local-closure` → `lem:local-closure`,
  and pointers from examples to later examples.
- No proof of Chapters 1 to 3 uses an item of Chapter 4, a pointer to the
  note, or a repository file. The pointers occur in `eg:test-structures` (4),
  `eg:least-supports` (4), `rmk:coordinate-equivalences`,
  `rmk:duo-orbits-exist`, `eg:circular-subspace` (source of the construction;
  the example proves its claims) and in Chapter 4.

## Section 5: sources that I read

- [KPT05] (text in the scratchpad): Section 1 (C), (D), (E); Proposition 2.1,
  Theorem 2.2, Definition 2.4 and the text after it; the definition of an
  order class before Theorem 4.7; Theorems 4.7 and 4.8; in Section 6 the
  statements of Theorems 6.1 to 6.6 and of Corollary 6.8 and the text
  between Theorem 6.1 and Theorem 6.6.
- [BPT13] (arXiv v4): Lemma 13; the paragraph before Problem 27; Problems 27
  and 28.
- [Eva26]: Sections 1.2 and 1.3 (sort, Ramsey class, Ramsey structure,
  Theorems 1.7 and 1.8); Theorem 1.4; Definitions 2.4 and 2.6; Proposition 2.5;
  Theorem 2.8 with its proof; the proof of Theorem 1.4; Remarks 2.10 and 2.11.
- [YBK26]: Definition 4.1, Example 4.2; Theorem 7.3; Section 8.2
  (Definitions 8.3 and 8.5, Remark 8.4, Claim 8.6); Theorem 8.14;
  Example 8.15; Appendix F.1 (first paragraph, Definitions F.1 and F.2,
  statement of Lemma F.3).
- [Pon26] (file `references/pongracz-hexagon-2611.00356v1.pdf`): abstract,
  Section 2 (Definitions 2.1, 2.3, 2.4, Example 2.2, formula (5)),
  Section 6.2, Theorem 6.1.
- [BKL14]: Definitions 4.3 and 4.11, Example 4.12, Fact 9.2, Corollary 9.5.
- [BF13]: Theorems 1.2 and 5.4. [Bod15]: Conjecture 1.1, Sections 1 and 7.3.
  [Bod21]: Conjecture 11.1.1, Theorem 11.1.14. [HK25]: Question 6.2,
  Theorem 6.31, Conjecture 6.37, Section 8.1.1. [GHL22]: Theorem 6.1.
  [Cam13]: the statements of Theorem 4 and Proposition 9, the first lines
  of Theorem 3, the first paragraphs of Section 1.10.1; the headings of
  Sections 1.5 and 1.10.
- Repository: `proof/14a-acl-theory.md` (Definitions 1.2, 1.6, 5.1,
  Propositions 5.3, 5.4, Theorem 5.6, Corollary 5.7, Lemma 7.1,
  Proposition 7.2); `proof/09-check-judgement.md` (Sections 0.2, 1.1, 1.3);
  `proof/09-least-supports.md` (Setting 2.4a, Theorem 2.4, Proposition 4.1,
  headings); `proof/04-refutation-nonfree.md` (headings and the table of
  Section 1); the note (the items named in Section 1 of this report).
- Not read by me: the proofs of the Ramsey theorems of the third column of
  Table 4.1; [EHN21], [HN19], [ABH17], [NVT10], [Bod14], [JLNW14] (the referee
  of Chapter 4 read the cited statements, file `ramsey-parts/ch4-check.md`).

## Section 6: computations

Program:
`/home/user/spaces_with_atoms/experiments/local-coefficients/examples/doc16_ref1_checks.rs`
(standard library only). Command, in the folder
`/home/user/spaces_with_atoms/experiments/local-coefficients`:

```
cargo run --release --example doc16_ref1_checks
```

Output (2026-12-08):

```
(1) eq:circular-identity for the 24 linear orders: ok
(2) eg:ramsey-class (2): 4 of 24 orders M give the two triples of D; chi is never constant: ok
(3) lem:orbit-count-ord for n <= 5, d <= 4; N_1 = 7, N_2 = 25 (n = 3); N_2 = 41, N_3 = 129 (n = 4): ok
(4) eg:evans: 25 vectors, rank 6, Omega_S(u) in the span (p = 2, 3, 5, 7, 1000003): ok
(5) eg:local-closure-pairs, finite form for n = 5, 6, 7 over F_2, F_3, F_5: ok
(6) vector identities of the examples of Chapters 1, 2 and 3: ok
(7) eg:reducts: the clique vector is a combination of four squares: ok
All checks of referee 1 passed.
```

The programs `doc16_ch1_examples.rs`, `doc16_ch2_examples.rs`,
`doc16_ch3_examples.rs` and `doc16_ch4_examples.rs` also end with the message
that all checks passed (run on 2026-12-08).

LaTeX: three runs of `pdflatex` in the scratchpad end with exit code 0; the
log has no "undefined" and no "Overfull"; `pdftotext` finds no `??`.

Test of the repairs: I applied the five repairs of Section 1 to a copy of the
document in the scratchpad
(`/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/ref16m/rep/t.tex`)
and compiled it: 88 pages, exit code 0, no undefined reference, no overfull
box. Repair 1 makes the proof of `thm:kpt` nine lines longer; in my test this
moves a page break in Chapter 3 and gives one new message "Underfull \vbox
(badness 10000)" near page 51. The agent who applies the repairs should look
at this page break.
