# Check of Chapter 1, "The theorem"

File under check: `ramsey-parts/ch1.tex` (written by another agent). Source: `experiment.tex` ("the note"):
Chapters 1 and 2, Definition 3.30 (1), Lemma 3.33, Remark 4.1, Corollary 4.20. The referee now owns the file and
has repaired it. The referee edited no other file. No new bibliography entry is needed (`bib-ch1.tex` does not exist).

Status of this log: FINISHED.

**Main steps of the check.** (1) Word-level diff of every carried-over item against the note (same label).
(2) Every new claim checked by a proof of the referee, by a computation by hand with the points of the text, or by
reading the cited place. (3) Every reference checked against the outline. (4) House style, rule by rule.
(5) LaTeX: driver, whole document with Chapters 2 and 3, loose lines.

**Result.** The referee found no mathematical error. The referee made 17 repairs (Section 2): one use of a
letter before its introduction, one example that used the main theorem before its statement, missing reasons in
three examples, one undefined term, and wording. Four issues stay open (Section 5); the main one is the length
(about 16.7 pages; the target of the writer was 12 to 15 pages).

---

## Section 0. Table of the items

Verdicts: *correct* (no change), *repaired* (changed by the referee; the change is in the last column), *open*
(see Section 5). "New" means: not in the note. Numbers are those of the compiled chapter.

| no. | label | status | verdict | what the referee changed |
|---|---|---|---|---|
| 1.1 | `rmk:intro-result` | new | repaired | pointers to `defn:equivariant`, `defn:local-coefficients`, `defn:local-closure` added |
| 1.2 | `eg:intro-smallest` | new | correct | |
| 1.3 | `rmk:intro-hypotheses` | new | correct | |
| 1.4 | `rmk:intro-sources` | new | repaired | the sentence no longer starts with a citation |
| 1.5 | `rmk:intro-organisation` | new | correct | |
| 1.6 | `rmk:intro-origin` | new | repaired | active voice; exact correspondence between the checked parts of the note and this document |
| 1.7 | `defn:relational-structure` | note 1.1 | repaired | "consists of" in place of "is given by" (active voice) |
| 1.8 | `rmk:finitely-many-relations` | note | correct | |
| 1.9 | `conv:underlying-set` | note | correct | |
| 1.10 | `eg:structures` | note | correct | |
| 1.11 | `defn:automorphism` | note | correct | |
| 1.12 | `eg:automorphisms` | note | correct | |
| 1.13 | `defn:substructure` | note | correct | |
| 1.14 | `eg:substructures` | note | correct | |
| 1.15 | `defn:age` | note | correct | |
| 1.16 | `eg:ages` | note | correct | |
| 1.17 | `defn:isomorphism` | note, extended | repaired | wording: "It is finite" could refer to A; now "The structure B is finite" |
| 1.18 | `eg:isomorphisms` | note | repaired | wording of the note restored ("the substructure" twice), to remove a loose line |
| 1.19 | `defn:homogeneous` | note | correct | |
| 1.20 | `eg:homogeneous` | note, new proofs | correct | |
| 1.21 | `conv:homogeneous` | note | correct | |
| 1.22 | `conv:function-on-tuples` | note | correct | |
| 1.23 | `defn:orbit` | note | correct | |
| 1.24 | `eg:orbits` | note, new proof | correct | |
| 1.25 | `defn:oligomorphic` | note | correct | |
| 1.26 | `thm:homogeneous-oligomorphic` | note | correct | |
| 1.27 | `eg:oligomorphic` | note, extended | correct | |
| 1.28 | `defn:embedding` | note, extended | correct | |
| 1.29 | `eg:embeddings` | note, new part | correct | |
| 1.30 | `defn:isomorphic-structures` | note | correct | |
| 1.31 | `eg:isomorphic-structures` | note | correct | |
| 1.32 | `thm:fraisse-uniqueness` | note | correct | |
| 1.33 | `defn:binary-relations` | note | correct | |
| 1.34 | `conv:linear-order` | note 2.8, moved | correct | |
| 1.35 | `lem:extension` | note 3.33 | correct; part (2) open | nothing (part (2) is not used; Section 5, O2) |
| 1.36 | `eg:test-structures` | new | repaired | "homogeneous relational structure" (the uniqueness theorem needs a countably infinite set) |
| 1.37 | `defn:no-algebraicity` | note | correct | |
| 1.38 | `eg:no-algebraicity` | note, new proofs | repaired | "next element above" is now defined; three reasons added (R on X is a circular order; the classes of Y are convex; h∘f is an isomorphism); "and P is infinite" |
| 1.39 | `rmk:extension` | new | correct; open | nothing (Section 5, O2) |
| 1.40 | `defn:least-supports` | note 1.37 | repaired | π(C) is now defined in words (a long formula made two loose lines) |
| 1.41 | `rmk:supports` | note 1.38 | repaired | the letter C was used before its introduction; reordered |
| 1.42 | `eg:least-supports` | note 1.41; (1) new computation, (3), (4) new | repaired | (4): which result of the proof file treats which structure; (2): first sentence split |
| 1.43 | `rmk:coordinate-equivalences` | new | correct | |
| 1.44 | `defn:ramsey-class` | note | correct | |
| 1.45 | `eg:ramsey-class` | note 2.26; (3) new | repaired | (2): reasons added (the two triples of C_L; the image of j; R on C is a circular order; all sets with two elements are copies; the two cases; the conclusion) |
| Table 1.1 | `tab:test-structures` | new | correct | |
| 1.46 | `conv:vector-spaces` | note | repaired | wording (a loose line) |
| 1.47 | `defn:lin` | note | correct | |
| 1.48 | `conv:formal-sums` | note | correct | |
| 1.49 | `eg:lin` | note | correct | |
| 1.50 | `rmk:tensor` | note | correct | |
| 1.51 | `defn:equivariant` | note | correct | |
| 1.52 | `eg:eq-subspaces` | note, changed | correct | |
| 1.53 | `defn:increasing-tuples` | note | correct | |
| 1.54 | `eg:increasing-tuples` | note | correct | |
| 1.55 | `defn:local-coefficients` | note | correct | |
| 1.56 | `eg:local-coefficients` | note; second part new | repaired | last sentence: "has separate entries for the two orbits" in place of "keeps the two orbits apart" |
| 1.57 | `defn:local-closure` | new (note 2.13, 2.19 (2)) | repaired | wording only (a loose line) |
| 1.58 | `eg:conj-ord` | note 2.16 | repaired | the example used `thm:main` before its statement; it now proves W = Ŵ directly; v is introduced before the display |
| 1.59 | `rmk:local-closure` | new | repaired | "Let W be as in Definition 1.57" added |
| 1.60 | `eg:local-closure-pairs` | new | repaired | "Let a < b < c" added; the local coefficient of t at the other elements; bound variables y in the sums; range of the last sum |
| 1.61 | `thm:main` | new (note 4.20) | correct | (the statement is the exact statement of the common rules) |
| 1.62 | `rmk:plan` | new (note 4.1) | repaired | the sentence on the orbits of Aut(A/S) is now exact |
| 1.63 | `rmk:related` | new | repaired | "free amalgamation" was an undefined term: one-sentence definition added; sentences no longer start with a citation |

---

## Section 1. Fidelity: differences between the chapter and the note

Method: for each label of the chapter that occurs in the note, the environment (and its proof) was extracted from
both files and compared word by word. The differences in the mathematics are the following. All are correct.

1. `eg:structures`, `eg:automorphisms`, `eg:substructures`, `eg:ages`, `eg:isomorphisms`, `eg:homogeneous`: the
   structure (N, <) of the note is dropped. `eg:homogeneous` keeps it as one sentence: the map 0 ↦ 1 is an
   isomorphism between finite substructures, and every automorphism fixes the least element 0. Correct.
   `eg:homogeneous` proves that Eq is homogeneous (the note cites [BKL14] and [KPT05]). Correct.
2. `defn:isomorphism`, `defn:embedding`, `defn:isomorphic-structures`: stated for structures of the type of A
   (Definition 3.30 (1) of the note), since `lem:extension` and `eg:test-structures` need embeddings of finite
   structures into A. The isomorphisms of the note are the special case B = B' = A. An embedding is injective in
   both versions (in the note this follows from "isomorphism onto the image"). Correct.
3. `thm:fraisse-uniqueness`: A is the fixed homogeneous structure, B a homogeneous relational structure of the
   same type. Same statement as in the note.
4. `eg:orbits`, `eg:oligomorphic`, `eg:embeddings`, `eg:no-algebraicity`: the items on Eq are dropped, since Eq
   has no linear order (see 5). New content: the proof for the orbit of (0, 1); the three orbits of pairs of Ord;
   the finite structure on {3, ∗, 4}. Correct.
5. `conv:linear-order` stands in Section 1.2 (in the note: Convention 2.8, in Chapter 2). So the definitions of
   Sections 1.3 and 1.4 (no algebraicity, least supports, Ramsey class) are stated for structures with a linear
   order. The note states them for every homogeneous structure. Chapters 2 and 3 need them only with a linear
   order. Chapter 4 must say so where it speaks about structures without a linear order (Section 5, O4).
6. `lem:extension` (2): the note supposes that A has no algebraicity. The chapter defines this term later
   (Section 1.3). So part (2) states the property that it uses: for every c outside g(Z), the set of the elements
   σ(c), with σ an automorphism that fixes every element of g(Z), is infinite. `rmk:extension` says that this
   holds if A has no algebraicity. The proof is the proof of the note. Correct.
7. Theorem 1.28 of the note (no algebraicity and strong amalgamation), Definition 1.39 and Lemma 1.40 (coordinate
   equivalences) are not in the outline. Nothing in the chapters needs them. `rmk:coordinate-equivalences` points
   to Lemma 1.40; its statement agrees with the lemma.
8. `defn:least-supports`: the sentence on uniqueness is now in `rmk:supports`. `rmk:supports`: item (4) of the
   note is dropped. Only Lemma 1.40 of the note uses it; Chapter 3 uses (1), (2), (3) (checked in `ch3.tex`).
9. `eg:least-supports` (1): the note proves least supports up to length 1 by Lemma 1.40 and cites [BKL14] for all
   lengths. The chapter cites [BKL14, Example 4.12 and Corollary 9.5] and computes one least support. (2) is the
   text of the note. (3) and (4) are new.
10. `eg:ramsey-class` (2): the argument of the note in another order. (3) is new.
11. `rmk:tensor`: the two sentences on the notation of [YBK26] and [Pon26] are dropped. `eg:eq-subspaces`: the
    three equivariant subspaces of Lin Eq are now a citation; the example in Ord and the subspace of the vectors
    with coefficient sum 0 are new and correct.
12. `defn:local-closure` is the set on the right-hand side of Conjecture 2.13 of the note, with the name of
    Definition 2.19 (2). `thm:main` is Corollary 4.20 of the note with this definition. `rmk:plan` is Remark 4.1.
13. `eg:conj-ord`: the note takes W = Ŵ from [YBK26, Theorem 8.14]; the writer took it from `thm:main`; the
    referee replaced this by a direct proof (Section 2, repair 2).

Nothing that a later statement needs was dropped. The uses of Chapter 1 in `ch2.tex`, `ch3.tex` and in the present
draft of `ch4.tex` were listed by a script; all cited items and item numbers exist: `lem:extension` (1);
`rmk:supports` (1) to (3); `defn:least-supports` (1); `eg:least-supports` (1) to (4); `eg:ramsey-class` (1) to (3);
`eg:test-structures` (1) to (4); the names ι_1, ι_2, O, O_1, O_2 of `eg:local-coefficients`; Q_1, Q_0 of
`eg:conj-ord`; Steps (1) to (3) and the group K of `rmk:plan`.

---

## Section 2. Repairs

1. **`rmk:supports`.** The first sentence spoke about "a least support of C" before C was introduced. The
   sentence now follows the introduction of ∼, c̄ and C. The items (1) to (3) keep their numbers.
2. **`eg:conj-ord`.** The example concluded W = Ŵ from `thm:main`, which is stated one page later (the writer
   listed this as an open issue). The example now has three parts: it computes Ŵ (as before), it proves Ŵ ⊆ W
   directly, and it concludes. The direct proof: if some w in W has a coefficient w(c) ≠ 0, an automorphism π
   moves c and fixes the other atoms of w (no algebraicity of Ord); then π(w) − w = w(c)·(π(c) − c), so
   π(c) − c is in W; the pairs of distinct elements form two orbits, so a − b is in W for all a ≠ b; these
   vectors span the vectors with coefficient sum 0; if some vector of W has a sum of coefficients λ ≠ 0, then
   every a is in W. The example points to `lem:extraction` (case m = 1) for the first step. The example no
   longer depends on `thm:main`. The header is now "cf. [YBK26, Example 8.15]".
3. **`eg:ramsey-class` (2).** Steps without reasons, now with reasons: (0, 1, 3) is in C_L and (0, 1, 2) is not
   (each of the three conditions for (0, 1, 2) contains 1 L 2 or 2 L 0, and both fail); the isomorphism maps j to
   d_j, since it preserves <; R on C is a circular order, since A_1|_C embeds into A_1; all sets with two
   elements are copies of A_1|_B, since a circular order has no triple with two equal entries; the two cases
   "M agrees with <" and "M agrees with the reverse order"; the conclusion "no set C is as required".
4. **`eg:no-algebraicity`.** The phrase "next element above a" is now defined (larger than a, and no element of
   X between a and ∗). Reasons added: R ∩ X^3 is a circular order, since A|_X embeds into A; every class of Y is
   convex, since every class of A|_X is convex and ∗ is the next element above a; h∘f is an isomorphism from
   A|_X onto its image. "Y is a structure of the type of A". Last sentence: "and P is infinite".
5. **`eg:local-closure-pairs`.** "Let a < b < c" before t = t(a, b, c); the local coefficient of t at every
   element other than a, b, c is (0, 0) (needed for "r_x(w) = s_x(w) for all w in W"); the sums use the bound
   variable y, as `eg:ramsey-needed` of Chapter 4 does; the range of the last sum is stated.
6. **`rmk:related`.** "Free amalgamation classes" was an undefined term. Three short sentences define it
   (Chapter 4 uses the term in `tab:covered`, row 4, without a definition). Two sentences started with a
   citation; reworded.
7. **`rmk:intro-origin`.** "is extracted" replaced by an active sentence. New sentences: Sections 4.1 to 4.4 of
   the note are Chapter 3 here, except Section 3.3 (slices and twin pairs), which comes from Section 3.3 of the
   note; Section 4.5 of the note is the section on solvability here.
8. **`rmk:intro-result`.** Pointers to the three definitions that the remark describes in words.
9. **`rmk:intro-sources`.** The second sentence no longer starts with a citation.
10. **`eg:test-structures`.** "at most one homogeneous relational structure" (`thm:fraisse-uniqueness` is a
    statement on relational structures, which are countably infinite by Definition 1.7).
11. **`eg:least-supports`.** (4): "Theorem 2.4 there treats the random ordered graph, and Proposition 4.1 there
    treats A_1. We use Theorem 2.4 only for relations of arity at most 2." (2): first sentence split.
12. **`rmk:plan`.** "The statement is for the group Aut(A/S)" became "The statement there is for the orbits of
    the group Aut(A/S) ..., since the induction needs these orbits".
13. **`defn:relational-structure`, `defn:isomorphism`.** "consists of" in place of "is given by". In
    `defn:isomorphism`, "for example, A itself. It is finite if ..." became "For example, A is a structure of the
    type of A. The structure B is finite if ...".
14. **`defn:least-supports`, `defn:local-closure`, `conv:vector-spaces`, `eg:isomorphisms`.** Wording, to remove
    loose lines (long formulas that cannot break). No change of content. In `defn:least-supports` (2), π(C) is
    "the set of all tuples π(c̄) with c̄ in C".
15. **`rmk:local-closure`.** The remark did not say what W is. Added: "Let W be as in Definition 1.57."
16. **`eg:local-coefficients`.** Last sentence: "the local coefficient has separate entries for the two orbits"
    in place of "keeps the two orbits apart" (plain words).
17. **Header comment of `ch1.tex`.** Updated: `eg:conj-ord` does not use `thm:main`; list of the names and
    numbers of this chapter that the other chapters use.

A change that the referee made and took back: the generic point of `eg:local-closure-pairs` had the name a for a
short time. The draft of Chapter 4 (`eg:ramsey-needed`) and the program of the writer use r_x and s_x. So the
chapter keeps r_x and s_x.

---

## Section 3. Verification of the new text

Each line gives the claim and how the referee verified it.

- **`eg:intro-smallest`, `eg:conj-ord`.** By the direct proof of repair 2, written by the referee. The local
  coefficients for d = 1: I_1(Q_1) = {(Q_1, id)}, I_1(Q_0) = {(Q_1, empty function)}; so the two coefficients are
  v(a) and the sum of all coefficients. A subset of F that contains 0 and is closed under multiplication by
  elements of F is {0} or F.
- **`eg:homogeneous`, `eg:orbits`, `eg:oligomorphic`, `eg:embeddings`, `eg:eq-subspaces`,
  `eg:increasing-tuples`.** Computed by hand with the points of the text (for example, a ↦ a + 1 maps
  (0, 1) − (0, 2) to (1, 2) − (1, 3); 3 < 7/2 < 4).
- **`eg:test-structures`.** (1), (2): [KPT05, Section 6 (A)] read (lines 1234 to 1325 of `dl/kpt/kpt.txt`): the
  classes of finite ordered graphs and of finite ordered equivalence relations with at most n classes are
  Fraïssé order classes; for n ≥ 2 the limit has exactly n classes, the order is isomorphic to Q, and every class
  is dense; for infinitely many classes the same with the usual order of Q. The referee also proved "dense" and
  "exactly n classes" from `lem:extension` (1). [KPT05] codes an equivalence relation as a graph without the
  diagonal; this does not change the embeddings. (3): [KPT05, text before Theorem 6.6] read (lines 1326 to
  1337); the referee also checked directly that the finite substructures of (Q^2, E, <_lex) are the convexly
  ordered equivalence relations and that the structure is homogeneous. (4): `proof/04-refutation-nonfree.md`,
  Lemmas 3.1, 3.2, 5.1 read: the class is closed under isomorphism and substructures and has strong
  amalgamation; Lemma 3.2 (a) is the theorem of Fraïssé. [KPT05, Theorem 2.2] and [Cam13, Theorem 3] read.
- **`eg:no-algebraicity`.** The referee checked the proof for each of the four structures: the linear order of
  Y; the graph (1); the number of classes (2); convexity of every class of Y, by the four cases "∗ is not in the
  triple", "∗ is the first, the second, the third element" (3); C_{L'} restricted to X is C_L, and f is an
  isomorphism of the linear orders L and L', so of the circular orders (4). The characterisation of P uses that
  A is homogeneous. Ord: P is an interval of Q without S.
- **`rmk:extension`.** Take S = g(Z) in Definition 1.37. Correct.
- **`eg:least-supports`.** (1): [BKL14], Definitions 4.3, 4.11, Example 4.12, Corollary 9.5 read (lines 596,
  682, 687, 1363 of `dl/bkl/bkl.txt`). The classes of an invariant equivalence relation form a set with an
  action of Aut(Ord); every class has a finite support (`rmk:supports` (2)); so this is a nominal set, and
  "supports" has the same meaning. The computed example: π(C) is the class of (π(0), π(1)); it is C if and only
  if π(0) = 0; a set T without 0 does not support C by no algebraicity. Correct. (3): the three facts hold for
  (Q^2, E, <_lex). (4): `proof/09-least-supports.md`, Lemmas 1.2, 1.3, 1.7, 2.1, Theorem 2.4 and
  Proposition 4.1 read in full; `proof/09-check-judgement.md`, Sections 0.2, 1.1, 2.4 read. The error that the
  judgement found in Theorem 2.4 concerns relations of arity at least 3 only. The referee derived again the case
  of the random ordered graph (two points of one orbit without an edge are a twin pair; two points of one orbit
  have a common point without an edge to both) and Proposition 4.1 for A_1 (the value of R(x, z, z') does not
  depend on x in X: four cyclic arrangements checked; the choice of L' makes the map p ↦ z' an isomorphism).
- **`rmk:coordinate-equivalences`.** Agrees with Lemma 1.40 of the note (the number is that of the current
  note). `eg:least-supports` (1) has J = {1}.
- **`eg:ramsey-class`.** (2): by hand, as in repair 3; also checked by the program of the writer for all linear
  orders on at most 7 points. (3): [KPT05], Theorem 6.1, the text before Theorem 6.2, Theorems 6.2, 6.4, 6.6,
  Corollary 6.8 read. For finite n, the text before Theorem 6.2 says that the automorphism group is not
  extremely amenable, and Theorem 6.1 gives that the class does not have the Ramsey property. The colouring in
  the proof of Theorem 6.4 works for every n ≥ 2 (the referee checked this: order the classes of C by their
  least elements; in a copy of the structure a < b < c with a E c, the pairs {a, b} and {b, c} get two colours).
  The last sentence points to the proof of `thm:kpt`; `ch3.tex` contains the explanation.
- **`tab:test-structures`.** Each of the 15 entries agrees with Examples 1.38, 1.42, 1.45.
- **`eg:local-coefficients`.** Ord: (0, 0), (0, 1), (0, −1). Random ordered graph: two orbits of increasing
  pairs, one orbit of points, I_2(Q) has four elements, the local coefficient at a is (1, 0, −1, 0). Correct.
- **`defn:local-closure`.** Agrees with Conjecture 2.13 and Definition 2.19 (2) of the note, with
  `conv:local-coefficients` (3) of Chapter 2, and with [YBK26, Definition F.2].
- **`eg:local-closure-pairs`.** r_a(t) = 0, s_a(t) = 0, r_b(t) = s_b(t) = 1, r_c(t) = 0, s_c(t) = 0. E_O = F,
  E_{Q_1} = {(λ, λ)}, E_{Q_0} = F. (a, b) = t(p, a, b) + (p, b) − (p, a). The coefficient of (p, x) in
  v − Σ v(a, b) t(p, a, b) is s_x(v) − r_x(v). The running vector: t(1, 3, 4) − t(2, 3, 4) =
  (1, 3) − (1, 4) − (2, 3) + (2, 4), and r_x = s_x = 0 at x = 1, 2, 3, 4. Correct.
- **`thm:main`.** Word for word the statement of the common rules. The proof in `ch3.tex` uses
  `thm:ramsey-main` and `prop:reconstruction`, as `rmk:plan` says.
- **`rmk:plan`.** Compared with `prop:reconstruction`, `defn:balanced`, `rmk:balanced`, `defn:duo-orbit`,
  `conv:parameters`, `thm:ramsey-main`, `lem:generic-slice-replacement`, `lem:twin-rule-exists`, `lem:support`,
  `lem:fixed-classes`, `thm:kpt` in `ch2.tex` and `ch3.tex`. Each sentence agrees. "This part needs none of the
  three hypotheses" agrees with `rmk:chap-cogs`.
- **`rmk:related`, `rmk:intro-sources`.** [YBK26], Section 7, Theorem 7.3, Theorem 8.14, Example 8.15,
  Appendix F read (unary and binary relations; "The general multi-orbit case is very similar"). [Pon26],
  Section 1.1 and Theorem 6.1 read (relations of any arity). [Eva26], Proposition 2.5 and Theorem 2.8 read.
  [KPT05, Theorem 4.8] read. `proof/09-check-judgement.md`, Section 0.2, item 4: every structure of this kind
  satisfies the three hypotheses.
- **`rmk:intro-origin`.** The files exist. Sections 3.1, 3.2, 3.3, 4.1 to 4.5 of the note have these numbers in
  the current note. `proof/08-check-chapter4.md` is the judgement of the four reports on Chapter 4 of the note.

The program `experiments/local-coefficients/examples/doc16_ch1_examples.rs` of the writer was read and run again
after the repairs: "all checks passed". The referee wrote no new program: every computation of the chapter is a
finite check that the referee did by hand.

---

## Section 4. Self-containedness, house style, LaTeX

- **References.** 58 different labels are referred to. Each is a label of the outline or a label of this
  chapter. No reference to an item outside the outline. Pointers to the note or to `proof/*.md`: in
  `rmk:intro-origin`, `eg:test-structures` (4), `eg:least-supports` (4), `rmk:coordinate-equivalences`,
  `rmk:related`. All are side facts or facts on the test structures. The proof of `thm:main` does not use them.
- **Terms.** Every term is defined before its first use, with two exceptions that the task asks for: the
  introduction (Section 1.1) and the plan of the proof (`rmk:plan`), which describe later notions in words and
  point forward to their definitions (balanced vector, cog, twin rule, extremely amenable group). The pointer
  "cf. `lem:extraction`" in `eg:conj-ord` uses no term of Chapter 2. "Equivalence relation", "class", "field",
  "vector space", "tensor product" are used as known.
- **Definitions and examples.** Every definition is followed by an example. `defn:local-closure` is followed by
  `eg:conj-ord`.
- **No text between numbered statements.** Checked. The table is a float between Example 1.45 and Section 1.5.
- **Proofs.** The chapter has one proof (`lem:extension`); it starts with a description of its steps. The
  examples that contain arguments (`eg:conj-ord`, `eg:local-closure-pairs`, `eg:ramsey-class` (2)) announce
  their goal and their parts.
- **Language.** No contraction, no "i.e." or "e.g.". Two passive sentences removed (repairs 7 and 13).
- **(U5).** Local coefficients: `eg:local-coefficients` (Ord and the random ordered graph). Local closure:
  `eg:conj-ord` (Ord, d = 1), `eg:local-closure-pairs` (Ord, d = 2, with the running vector
  (1, 3) − (1, 4) − (2, 3) + (2, 4)). The other techniques belong to Chapters 2 and 3.
- **LaTeX.** The chapter compiles with `only-ch1.tex` (two runs): no error, no overfull box, no label defined
  twice. With `ch2.tex` and `ch3.tex` (a driver in the scratchpad): no overfull box, no label defined twice; the
  only undefined references are labels of Chapter 4. No inline formula breaks across lines (the document forbids
  breaks at relations and operators, and the chapter has no `\allowbreak` inside a formula). Loose lines: a run
  with `\hbadness=300` reports three lines of the chapter with badness between 343 and 497; none above 500.
- **Length.** 16 full pages and 30 lines (pages 5 to 21 of the whole document).

---

## Section 5. Open issues

- **O1. Length.** The chapter has about 16.7 pages. The writer had 15.7 pages and a target of 12 to 15 pages.
  The repairs added about one page (direct proof in `eg:conj-ord`: 14 lines; reasons in `eg:ramsey-class` (2)
  and `eg:no-algebraicity`: 11 lines; definition of free amalgamation: 5 lines). The referee did not remove
  items, since Chapter 4 is in work and can refer to them. Possible cuts, in this order: (a) `lem:extension` (2)
  with its proof and `rmk:extension` (14 lines; see O2); (b) `rmk:coordinate-equivalences` (7 lines; a pointer
  that nothing uses); (c) the direct proof in `eg:conj-ord`, if a reference to `thm:main` is accepted there
  (12 lines).
- **O2. `lem:extension` (2) and `rmk:extension` are not used.** Neither `ch2.tex`, `ch3.tex` nor the present
  draft of `ch4.tex` refers to them. If the final Chapter 4 does not use them, the merge can remove part (2), its
  proof and `rmk:extension`. The lemma must then keep the number (1) for its statement, or the references
  "`lem:extension` (1)" of Chapters 1 to 4 must change.
- **O3. `eg:ramsey-class` (3) uses the proof of `thm:kpt`** (Chapter 3) for the fact that the Ramsey property of
  [KPT05, Section 3] is the property of `defn:ramsey-class`. This explanation must stay in Chapter 3.
- **O4. Structures without a linear order.** After `conv:linear-order`, the structure A of Sections 1.3 to 1.6
  has a linear order. Chapter 4 (reducts, Ramsey expansions) must state its own setting where it speaks about
  structures without a linear order; it cannot use `defn:no-algebraicity`, `defn:least-supports` or
  `defn:ramsey-class` for such structures without a remark.

Notes for the merge (no action needed in Chapter 1):
- Names and numbers of this chapter that other chapters use are listed in the header comment of `ch1.tex`.
- The introduction says that `sec:hypotheses` shows what happens without each hypothesis and that `sec:covered`
  lists structures that satisfy the hypotheses. The present draft of `ch4.tex` (`rmk:chap-scope`) agrees.
- The entry [Pon26] of `bib.tex` prints "hexagon:2611.00356"; the referee did not check this identifier.
