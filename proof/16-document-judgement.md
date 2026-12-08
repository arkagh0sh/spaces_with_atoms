# Judgement on the two checks of ramsey-least-supports.tex

Status: FINAL. Date: 2026-12-08.

Object: `/home/user/spaces_with_atoms/ramsey-least-supports.tex` (after this
judgement: 5567 lines, 96 pages, 172 numbered statements, 2 tables, 1 figure,
21 bibliography entries).

Reports: `proof/16-document-check-1.md` (referee 1, the mathematics) and
`proof/16-document-check-2.md` (referee 2, the reader and the sources). Both
reports exist and are finished. No report is missing.

Main steps of the judgement. (1) I read the two reports and the whole
document. (2) For every defect, I read the place in the document and the
cited place in the source, and I recomputed the examples that the repairs
add. (3) I applied the repairs, in the house style. (4) I compiled the
document three times and ran the automatic checks. (5) I wrote this file.

## 0. Result

1. **No referee found a wrong statement or a gap in a proof.** I read the
   whole document and saw none. I did not prove every statement again: I
   verified the places of the defects, the cited places of the sources, and
   all new text of the repairs. All 22 defects of the two reports (5 of
   referee 1, 17 of referee 2; three of them are the same in both reports)
   concern wording, pointers, quotations, missing examples and the
   bibliography.
2. **All defects are real. I applied a repair for each of them.** For five
   defects, the repair differs from the proposed text (Section 2). One
   sentence of a proposed repair is not exact, and I rejected it (Section 3).
3. **The referees disagree in two places.** The letter `D` (referee 1: no
   repair; referee 2: optional repair): I applied the repair. The entry
   [Pon26] and the proof of `thm:kpt` (two different texts): I wrote one text
   from both.
4. **The document compiles cleanly** (Section 5): no undefined reference or
   citation, no label defined twice, no overfull box, no inline formula
   broken across lines, every bibliography entry cited, no text outside a
   numbered environment.
5. **The numbers of the statements changed.** Six new examples and remarks
   shift the numbers: `thm:main` is now Theorem 1.63 (before: 1.61),
   `prop:reconstruction` is Proposition 2.31, `thm:ramsey-main` is
   Theorem 3.35, `question:bpt` is Question 4.16, `cor:reducts` is
   Corollary 4.20. The two reports use the old numbers and the old line
   numbers. The labels did not change.

## 1. Method

- Sources read for the defects (texts in the scratchpad folder `dl`, and the
  file `references/pongracz-hexagon-2611.00356v1.pdf` of the repository):
  [KPT05] Section 2 (structures, substructures, age, HP, Theorem 2.2,
  Definition 2.4 and the text after it), Section 3 (the Ramsey property),
  Section 4 (the text before Theorem 4.7, Theorems 4.7 and 4.8); [BPT13]
  Section 1 (Ramsey, ordered, reduct), Problems 27 and 28 and the sentence
  before them; [Eva26] Section 1.3 (Ramsey classes and extreme amenability,
  Theorem 1.7); [GHL22] Theorem 6.1; [ABH17] Definition 3.1, Theorem 3.2,
  Section 3.2; [Pon26] first page, Definitions 2.1, 2.3, 2.4, Example 2.2,
  Section 6.2; the first page of every source for its version.
- Repository files read for the defects: `proof/08-check-A.md`,
  `proof/08-check-B.md`, `proof/08-check-chapter4.md` (how they treat
  `lem:slice`), `ramsey-parts/ch3-check.md`, `ramsey-parts/ch4-check.md`,
  `proof/09-check-judgement.md` (the count 1992), `proof/04-refutation-nonfree.md`
  (Notation 2.1).
- Computations: the new program
  `experiments/local-coefficients/examples/doc16_judge_checks.rs` checks the
  examples that this judgement adds (Section 8). The five earlier programs
  pass again.

## 2. Decisions on the defects

"R1-n" is defect n of referee 1. "Dn" is defect n of referee 2. The column
"Check of the judge" says what I verified myself.

| Defect | Place | Check of the judge | Decision |
|---|---|---|---|
| R1-1 = D5 | proof of `thm:kpt`: terms of [KPT05] without definition | [KPT05]: Definition 2.4 (Fraïssé class, Fraïssé structure); the text after it (the age of a Fraïssé structure is a Fraïssé class with this structure as its limit); Section 2 (a substructure has a non-empty underlying set; the age); the text before Theorem 4.7 (order class) | **applied, own text.** The proof now defines the class K_0, says why it is the age of A in the sense of [KPT05], gives the four terms with their places, and shows that K_0 is hereditary and has the Ramsey property |
| R1-2 = D7 (b) | entry [Pon26] | first page of the preprint: hexagon:2611.00356v1, 10 November 2026; the file is in the folder `references` of the repository (tracked by git) | **applied, order of the words changed**: "Preprint, 10 November 2026, hexagon:2611.00356v1. A copy is in the folder references of the repository of this document." The order of referee 1 gives two lines with badness 10000 in the final layout |
| R1-3 = D4 | `rmk:intro-origin` | labels compared with `experiment.tex` (the five statements are not in the note); the 08 reports read for `lem:slice`; `ch4-check.md` read for Section 4.4; versions read on the first pages | **applied, merged.** New sentences: `thm:main` is Corollary 4.20 of the note; what the reports on the note do not cover; the five statements that are not statements of the note; the reports on this document, with the two check files and this judgement file (task of the judge). One sentence of referee 1 is rejected (Section 3). The list of versions is in the bibliography, with a short new remark `rmk:versions` |
| R1-4 | `defn:duo-orbit` (2): a definition uses a later lemma | proof of `lem:cogs` (1) read: it uses part (1) of the definition, `lem:switch` (2), (3) and that a duo orbit is an orbit; no circle | **applied** as proposed |
| R1-5 | `eg:ramsey-class` (3): "By" the next item | read | **applied**, with "for the class of the finite structures" |
| D1 | "moves" before its definition | grep: `rmk:plan`, `rmk:chap-proof` use the word before `conv:topology` (4) | **applied.** Also repaired by the judge: "K moves" for a group (idea of the proof of `lem:support`; title of Step 2 of `thm:ramsey-main`) and "moves ... to" (now "maps ... to" in `rmk:chap-proof` and in the proof of `lem:generic-slice-replacement`) |
| D2 | proof of `thm:evans`: old pointer | [Eva26] Section 1.3: a Ramsey class is closed under isomorphisms and substructures and has the colouring property | **applied, fuller**: the proof now says why the class of the finite structures that embed into A is a Ramsey class in the sense of [Eva26] |
| D3 | `rmk:ramsey-kpt`: "hereditary" left out | [KPT05] Section 3: "K is hereditary (i.e., satisfies HP) and for any A ≤ B in K, k = 2, 3, ..." | **applied.** The remark now names the two properties, shows the first one, and ends with the equivalence for the Ramsey property |
| D6 | `rmk:question-reading`: "reduct" in [BPT13] | [BPT13] Section 1: "A structure Γ is called a reduct of a structure ∆ with the same domain iff all relations in Γ are first-order definable in ∆" | **applied** |
| D7 (a) | bibliography not in the table of contents | toc file | **applied** |
| D8 | `defn:binary-relations` has no example; "comparable" is not used | the four relations recomputed (program, item 1); "comparable" occurs once | **applied**; E_1 in a display |
| D9 | "coordinate", "component", "entry" | grep | **applied** (four places) |
| D10 (a) | `eg:support` does not follow the proof | recomputed: T ∩ h_3(T) = {1, 2, 4}; the four sets give Y = ∅ (program, item 5) | **applied**; two reasons added (C has a least support; h_3(C) = C since h_3 ∈ K) |
| D10 (b) | no cog in the random ordered graph | proof read step by step; all 621 ordered graphs on D with at most three more points checked by program (item 3) | **applied** as `eg:cogs-graph`; added: (b_1, b_2) ∈ Q; the cog is the vector γ(a_1, a_2, b_1, b_2) of `eg:reducts` |
| D10 (c) | no example for `lem:projections` | recomputed (program, item 2) | **applied** as `eg:projections`; item (2) on part (2) of the lemma added by the judge |
| D10 (d) | the function χ is never shown | recomputed (program, item 4) | **applied** as `eg:character`; second paragraph added by the judge: the same sets show that `lem:fixed-classes` needs the hypothesis on the sum of the coefficients |
| D10 (e) | no example for `lem:orbit-count-graph` | 1 + 2 · 2 = 5; four pairs (ℓ, ν) | **applied** as `eg:orbit-count-graph` |
| D11 | the letter D for a subspace and for finite sets | 28 occurrences in `eg:circular-subspace`, `eg:fixed-classes-fails`, `eg:ramsey-needed`; all of them denote the subspace | **applied** (referee 1: no repair; referee 2: optional). The subspace is now Z in calligraphic type; one sentence says that the file `04-refutation-nonfree.md` calls it D. Reason: Chapters 2 and 3 use D for finite sets in more than 300 places, and `eg:fixed-classes-fails` stands between two such sections |
| D12 | `eg:ages` | read | **applied** |
| D13 | "Henson constraint" without pointer | [ABH17]: Section 3.2 has the title "Henson constraints" | **applied** |
| D14 | "S-orbits" one item early | read | **applied** |
| D15 | sentence of 46 words | read | **applied** |
| D16 | row 11 of `tab:covered`: lower bound for δ | [ABH17] Definition 3.1 (3 ≤ δ) and Theorem 3.2; `09-check-judgement.md`: "cherlin 3..=14 ... distinct classes 1992" | **applied**; "parameters, 3 ≤ δ ≤ 14" (one word less, so that the table still fits on its page) |
| D17 | `rmk:solvability`: hypothesis of [GHL22, Theorem 6.1] | "Fin-Solv(K) is decidable for every fixed effective commutative ring K"; the paper works with equality atoms | **applied** |

## 3. Repairs rejected, with reasons

1. **Referee 1, defect 3, the sentence "The reports on Chapter 4 of the note
   also cover `defn:slice`, `lem:slice`".** Rejected. The reports
   `proof/08-check-A.md` (table "Exact statement says it?") and
   `proof/08-check-B.md` ("I checked every step against the exact statements
   of Chapters 1 to 3 of the note") use the statement of `lem:slice`. They do
   not report a check of its proof. The document now says: the reports on the
   note treat `defn:slice` and `lem:slice` as items of an earlier chapter of
   the note. The proof of `lem:slice` is checked in `ramsey-parts/ch3-check.md`
   and in both reports on the whole document.
2. **Referee 2, D4, the remark with the list of 18 versions.** Not adopted in
   this form. Each bibliography entry now names the version that was read
   (I verified each version on the first page of the file). The new remark
   `rmk:versions` says this in four sentences and names the three sources
   that nobody read ([EHN19], [Fra53], [Ram30]).
3. **Referee 1, defect 2, the order of the words in the entry [Pon26].** Not
   adopted (two underfull lines of badness 10000). The content is the same.
4. **The two proposed texts for the proof of `thm:kpt`.** Neither is adopted
   word for word. The text of referee 2 names the places but not the meaning
   of the terms. The text of referee 1 gives the meaning. After D3, the proof
   also has to say that K_0 is hereditary; no proposed text does this.
5. **Referee 1, the position "no repair" for the letter D.** Not followed
   (see D11).

I accept the points that the referees accept without repair: "m ≤ d" in
`thm:main` (prescribed text); the examples that name `thm:main` before its
proof prove their claims directly; `eg:extremely-amenable` uses `thm:kpt`
"below" for its first sentence only; [Bod21] has no volume number; the term
"partners" is used in three items only; [YBK26, Theorem 7.3] also asks for
irreflexive relations, "without loss of generality".

## 4. Other changes of the judge

1. `tab:test-structures` stands one item earlier (before `rmk:ramsey-kpt`).
   Reason: after the repairs, its old place gave a page that was five lines
   short (underfull page, badness 10000).
2. `rmk:duo-orbits-exist`: the sentence with the example now points to
   `eg:cogs-graph`.
3. `conv:topology` says that "fixes" and "moves" are as in
   `conv:underlying-set` (its item (4) is deleted by D1).
4. The comments at the head of the file and before the bibliography name the
   check files, this file, the programs and the copies of [Pon26] and [YBK26]
   in the folder `references`.

## 5. State of the document after the repairs

Three runs of `pdflatex` (2026-12-08, output directory `rls-tex/full` of the
scratchpad): exit code 0; 96 pages.

- Undefined references or citations: 0. Labels defined twice: 0. `??` in the
  PDF text: 0.
- Overfull boxes: 0.
- Underfull boxes: 12 messages on underfull lines, with badness at most 4266
  (five of them in four entries of the bibliography; the worst one is the
  entry [Pon26], as before the repairs); 2 underfull pages with badness 3568 (page 57, end of Section 3.2) and 1502
  (page 80, end of Section 4.2, as before the repairs).
- Inline formulas: the document sets `\relpenalty` and `\binoppenalty` to
  10000, and no inline formula contains `\allowbreak`. So TeX has no legal
  break inside an inline formula. A search of the PDF text for lines that end
  in a relation or operation sign finds no new line.
- Bibliography: 21 entries; each is cited; each citation has an entry.
- No text outside a numbered environment, a proof, a table or a figure
  (script).
- New labels: `rmk:versions`, `eg:binary-relations`, `eg:projections`,
  `eg:cogs-graph`, `eg:character`, `eg:orbit-count-graph`. None occurs in
  `experiment.tex`.
- The length grew from 88 to 96 pages: about five pages of new text, and
  empty pages before chapters and before the bibliography.

Files changed by the judge: `ramsey-least-supports.tex`,
`proof/16-document-judgement.md` (this file), and the new file
`experiments/local-coefficients/examples/doc16_judge_checks.rs`. I did not
change `experiment.tex`, the chapter files or the two reports. I ran no git
command that changes the repository.

## 6. What remains open

1. **The final text has no second reader.** The repairs of Section 2 and the
   sentences that the judge wrote were checked by the judge and, for the new
   examples, by the program of Section 8. No referee read the document after
   the repairs. Section 7 lists the parts that fewer than two agents
   verified.
2. **Proofs of the cited results.** Nobody checked the proofs of the cited
   theorems of the literature: [KPT05, Theorem 4.8], [BPT13, Lemma 13],
   [Cam13, Theorem 4], the theorem of Fraïssé, [Eva26, Theorems 1.4 and 2.8],
   the Ramsey theorems of the third column of `tab:covered`, and Cherlin's
   admissibility theorem [ABH17, Theorem 3.2]. The statements were read at
   the sources. The proof of `thm:main` uses the first three (through
   `thm:kpt` and `thm:homogeneous-oligomorphic`), and no other cited
   result.
3. **Statements that the document only points to.** Lemma 1.40, Lemma 3.16
   and Corollary 3.27 of the note; Theorem 2.4 and Proposition 4.1 of
   `proof/09-least-supports.md`; Theorem 5.6 and Proposition 7.2 of
   `proof/14a-acl-theory.md`. In this round, the referees checked that these
   statements stand at the cited places and that earlier checks accept them.
   Nobody proved them again. The proof of `thm:main` does not use them. Rows
   of Table 1.1 and of `tab:covered` use them (least supports of the random
   ordered graph and of A_1, and the rows of `tab:covered`).
4. **Versions.** The numbers of the cited statements are those of the arXiv
   versions (for [BKL14]: the journal version; for [Bod21]: the postprint of
   15 November 2026). Nobody compared them with the journal versions.
   Nobody read [EHN19], [Fra53] and [Ram30]. [Bod21] has no volume number in
   its entry.
5. **Mathematical questions that the document states as open.** Whether
   least supports up to length d are enough for the conclusion of `thm:main`
   for this d (`rmk:every-length`; Conjecture 2.27 of the note); the classes
   of row 11 of `tab:covered` for δ ≥ 15; which homogeneous structures have
   an expansion that satisfies the three hypotheses
   (`rmk:reducts-solvability`); `question:bpt` itself.
6. **Layout.** Two pages are a few lines short (Section 5). The table
   `tab:covered` fills its page; one more line in it gives a float that is
   too large.

## 7. New material and the status of its check

"New" means: not carried over from the note in this form. Status **two**:
verified by both referees of the whole document (each report has a verdict
for the item in its Section 0); in most cases the referee of the chapter
verified it too (`ramsey-parts/ch1-check.md` to `ch4-check.md`). Status
**two (pointer)**: both referees checked that the cited statement stands at
the cited place; nobody proved it again. Status **R2 + judge**: referee 2
proposed and computed the text, and the judge verified it (with the program
where Section 8 names the item). Status **judge only**: written and verified
by the judge.

### Chapter 1

| Item | Status |
|---|---|
| Section 1.1: `rmk:intro-result`, `eg:intro-smallest`, `rmk:intro-hypotheses`, `rmk:intro-sources`, `rmk:intro-organisation` | two |
| `rmk:intro-origin`: the sentences of the merged version | two |
| `rmk:intro-origin`: the new sentences on what the reports on the note cover, and on the reports on this document | judge only (facts from both reports; see Section 3, item 1) |
| `rmk:versions` | versions: R2 + judge; text: judge only |
| `eg:binary-relations` | R2 + judge |
| `eg:test-structures`, `tab:test-structures` | two; item (4) of the example is a pointer for the existence of A_1 |
| `eg:no-algebraicity` (new proof for the four structures) | two |
| `eg:least-supports` (1) (citation and one computed least support) | two |
| `eg:least-supports` (4), `rmk:coordinate-equivalences` | two (pointer) |
| `eg:ramsey-class` (2) written out; `rmk:ramsey-kpt` (the comparison, all cases) | two |
| `rmk:ramsey-kpt`: "hereditary" and the last two sentences | R2 + judge |
| `defn:local-closure`, `rmk:local-closure`, `eg:conj-ord` (direct proof), `eg:local-closure-pairs` | two |
| `thm:main` (statement), `rmk:plan`, `rmk:related` | two |

### Chapter 2

| Item | Status |
|---|---|
| `rmk:chap-cogs`, `eg:parameters`, `rmk:balanced` | two |
| `eg:projections` (1), (3) | R2 + judge |
| `eg:projections` (2) | judge only (program, item 2) |
| `eg:switch` (2), `eg:cogs`, `eg:duo-orbit-graph` | two |
| `eg:cogs-graph` | R2 + judge (program, item 3); the sentence "(b_1, b_2) ∈ Q" is of the judge; the last sentence (square, γ) is in the check of referee 2 |
| `rmk:duo-orbits-exist` | two (pointer); the new sentence with the example: judge only |
| `eg:local-closure-ord`, `eg:extraction`, `rmk:balanced-invisible`, `eg:lifting`, `eg:reconstruction` | two |

### Chapter 3

| Item | Status |
|---|---|
| `rmk:chap-proof` | two |
| proof of `thm:kpt`: the cited facts on [KPT05] and [BPT13] | two, and the judge |
| proof of `thm:kpt`: the new text (age in the sense of [KPT05]; K_0 is hereditary) | judge only; the facts are in D5 of referee 2 and defect 1 of referee 1 |
| `lem:character`, `lem:invariant-additive` (parts of a proof of the note, now lemmas) | two |
| `eg:character`, first paragraph | R2 + judge (program, item 4) |
| `eg:character`, second paragraph (the hypothesis on the sum in `lem:fixed-classes`) | judge only |
| `eg:fixed-classes`, `eg:circular-subspace`, `eg:fixed-classes-fails` (argument without the extra point) | two; the new name of the subspace: judge only |
| `eg:support` | two |
| `eg:support`, last paragraph (Step 3 of the proof for K) | R2 + judge (program, item 5) |
| `rmk:twin-pair`, `lem:slice` (3) with the explicit bijection, `eg:slice-lemma` | two |
| `eg:twin-rule-exists`, `lem:twin-rule-switch`, `eg:twin-rule-cogs`, `eg:generic-slice-replacement` (5), `eg:generic-slice-replacement-graph` | two |
| proof of `thm:main` (Section 3.5) | two |

### Chapter 4

| Item | Status |
|---|---|
| `rmk:chap-scope`, `conv:scope`, `rmk:hypotheses-used` | two |
| `eg:ramsey-needed`, `eg:least-supports-needed` | two; the new name of the subspace: judge only |
| `rmk:least-supports-necessary`, `rmk:imaginaries`, `eg:fixed-points` (1) | two (pointer) |
| `lem:fixed-points`, `rmk:fixed-points`, `eg:fixed-points` (2), `rmk:every-length` | two |
| `rmk:covered`, `tab:covered`, `rmk:covered-basis` | referee 2 compared them row by row with `proof/09-check-judgement.md`; referee 1 read the cited places; the proofs behind the table are not checked again (two (pointer)) |
| `tab:covered`, row 11 ("3 ≤ δ ≤ 14"); `rmk:covered-basis` (pointer for "Henson constraint") | R2 + judge |
| `defn:expansion`, `eg:expansion`, `question:bpt`, `conj:bodirsky`, `rmk:expansion-status` | two (quotations compared with the sources by both) |
| `rmk:question-reading` | two; the sentences on "reduct" in [BPT13]: R2 + judge |
| `cor:reducts`, `eg:reducts`, `rmk:reducts-solvability` | two |
| Section 4.4 as a whole (Section 4.5 of the note, which no report on the note covers) | two, and the referee of Chapter 4 |
| `conv:cells`, `eg:local-test-pairs`, Step 1 of `lem:orbit-count-ord`, the direct argument in `lem:orbit-count-graph`, the example in `rmk:solvability-cost` (3) | two |
| `eg:orbit-count-graph` | R2 + judge (program, item 6) |
| `rmk:solvability`: the hypothesis of [GHL22, Theorem 6.1] | R2 + judge |
| proof of `thm:evans`: the sentences on a Ramsey class in the sense of [Eva26] | R2 + judge (referee 1 read the same place of [Eva26]) |

### New material that fewer than two agents verified

1. `eg:projections` (2): π(u)_ι = (3, 4) − (3, 5) = π(u_ι).
2. `eg:character`, second paragraph: for U and v = (1), all hypotheses of
   `lem:fixed-classes` hold except the hypothesis on the sum, and v ∉ U.
3. The new text of the proof of `thm:kpt` (the cited facts have two
   readers; the text has one).
4. `rmk:intro-origin`: the sentences on the coverage of the reports;
   `rmk:versions`: the text.
5. `rmk:duo-orbits-exist`: the new sentence with the example.
6. `rmk:ramsey-kpt`: the last two sentences.
7. The new name of the subspace in three examples (28 replacements, checked
   by a script and by reading).

## 8. Computations

New program:
`/home/user/spaces_with_atoms/experiments/local-coefficients/examples/doc16_judge_checks.rs`
(standard library only). Command, in the folder
`/home/user/spaces_with_atoms/experiments/local-coefficients`:

```
cargo run --release --example doc16_judge_checks
```

Output (2026-12-08):

```
(1) eg:binary-relations: the four relations have the stated properties: ok
(2) eg:projections: parts (1), (2), (3): ok
(3) eg:cogs-graph: 621 ordered graphs D; the two maps are isomorphisms, the six pairs among a1, b1, a2, b2 are as stated, and the cog is gamma(a1, a2, b1, b2): ok
(4) eg:character: chi is additive, 0 on U, invariant, chi(v) = 1/2: ok
(5) eg:support, last part: the sets h_z(T) and T have an empty intersection: ok
(6) eg:orbit-count-graph: N_1(S) = 5 for S with one element: ok
All checks of the judge passed.
```

Item (3) takes a_1 < a_2 adjacent, adds up to three more points to D (below
a_1, between a_1 and a_2, above a_2), and runs over all graphs on D in which
a_1 and a_2 are adjacent (1 + 12 + 96 + 512 = 621 cases). In each case it
builds b_1 and b_2 as in the example and checks that the two maps of the
example are isomorphisms between finite substructures, and (sw1) to (sw3).

The programs `doc16_ch1_examples.rs`, `doc16_ch2_examples.rs`,
`doc16_ch3_examples.rs`, `doc16_ch4_examples.rs` and `doc16_ref1_checks.rs`
end with the message that all checks passed (run again on 2026-12-08, after
the repairs).
