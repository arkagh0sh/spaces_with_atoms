# Check of Chapter 2, "Balanced vectors and cogs"

File under check: `ramsey-parts/ch2.tex` (the version of the writer, 1241 lines).
Source: `experiment.tex`, Sections 3.1 and 3.2 (lines 1708-2107, 2260-2291, 2295-2363, 2365-2432,
2459-2580). Seed: `rls-seed/ch2-seed.tex`; the seed is equal, line for line, to these source blocks
(checked with `diff`, five blocks, all identical).

Status: COMPLETE (third run of the referee; the first two runs stopped before any repair).

Marks. PROVED: I verified the argument step by step, or I wrote my own proof. COMPUTED: I
recomputed the example by hand, and the program `doc16_ch2_examples.rs` confirms it (it prints
"All checks passed"). CITED: I read the cited place in the source.

## Section 0. Table of the items

| Item | Verdict | What I changed |
|---|---|---|
| rmk:chap-cogs (new) | repaired | Reworded the sentence on duo orbits in (2). Every claim of the remark is a statement of the chapter; the claim that no lemma uses the three hypotheses is PROVED by reading every proof (Section 3 below). |
| conv:parameters | repaired | New item (11): the term "preserves <" (used in five examples, so far defined inside `eg:parameters`). Items (1) to (10) agree with the source; the additions (9), (10) and "fixes" are correct. |
| eg:parameters (new) | repaired | Uses (11). Gives the extension argument for Ord once (injective, isomorphism of finite substructures, homogeneity). The other examples point to it. Computations COMPUTED. |
| lem:finitely-many-orbits | correct | Proof reworded by the writer; PROVED. |
| defn:balanced | repaired | (2) now says that v_iota has finite support (the expression v_iota in Lin_E(Q o iota) needs it). |
| eg:balanced | repaired | The vector of `eg:local-coefficients` is called v there; the sentence now says so. COMPUTED. |
| rmk:balanced (new) | correct | (1) to (3) PROVED. |
| lem:projections | correct | The writer added "I finite" and "m' <= m", "m >= 1"; PROVED. |
| defn:switch | correct | Verbatim. |
| eg:switch | repaired | (1) verbatim. (2) is new: COMPUTED ((sw1) to (sw3), and the negative claim on (2, 6)). Pointer to `eg:parameters` (1) for the extension. |
| lem:switch | correct | Verbatim; PROVED. |
| defn:duo-orbit | correct | (2) points forward to `lem:cogs` (1); no circularity (its proof uses only `lem:switch` and (1)). |
| eg:duo-orbit | repaired | Pointer to `eg:parameters` (1). New sentences (the diagonal orbit is not a duo orbit; c not an atom of v) PROVED. Citation of YBK26, Section 8.2, CITED. |
| lem:duo-orbit-one-pair | correct | PROVED. |
| lem:cogs | correct | PROVED, including the additions of the writer. |
| eg:cogs (new) | repaired | Pointer to `eg:parameters` (1). (1) to (3) COMPUTED; the proof that the orbit of ((1,3),(2,4)) is a duo orbit PROVED. |
| eg:duo-orbit-graph (new) | repaired | Pointer to `defn:duo-orbit`; an explicit instance (D = {a, c}) added. All claims PROVED (Section 2.5 below). |
| rmk:duo-orbits-exist (new) | correct | "Lemma 3.16 of the note" CITED: it is `lem:switches-exist`, number 3.16 in the aux file of the current `experiment.tex`; its statement contains the claim. |
| lem:coefficient-spaces | correct | Basis renamed to lambda_k. PROVED. |
| conv:local-coefficients | correct | (3) refers to `defn:local-closure`; (1) PROVED. |
| lem:local-closure | correct | Verbatim; PROVED. |
| eg:local-closure-ord (new) | repaired | Pointer to `eg:parameters` (1). All formulas and (1) to (4) COMPUTED and PROVED. |
| lem:extraction | correct | The added sentences on id (x) pi and P(lambda . x) PROVED. |
| eg:extraction (new) | correct | COMPUTED. |
| lem:balanced-local | correct | PROVED. |
| rmk:balanced-invisible (new) | correct | PROVED. |
| lem:lifting | correct | PROVED, including the sentence on the two spaces on which P acts. |
| eg:lifting (new) | correct | COMPUTED. |
| prop:reconstruction | correct | The writer corrected the first sentence of the proof: the steps treat the shortest tuples first. This is right (Section 1.3 below). PROVED. |
| eg:reconstruction (new) | repaired | The reason for pi_1 (the map preserves <) added. COMPUTED. |

Labels: all 34 labels of the file are in the outline or new; the 12 new labels do not occur in
`experiment.tex`, and no label is defined twice in `ch1.tex` to `ch4.tex`.

## 1. Fidelity

Method: I extracted the word-level differences between the source blocks and `ch2.tex`
(the seed is verbatim, so the seed served as the source) and read every difference.

1.1. Moved notation (no change of mathematics). `defn:balanced` (1) of the source defined
lambda . u and the identification of F^I with F for |I| = 1; this is now `conv:parameters` (10),
for lambda in F^I instead of lambda in E (the more general form is what `lem:extraction` uses).
`defn:balanced` (2) of the source defined Q o iota; this is `conv:parameters` (9). The sentence
"For S = empty and E = F, this is the function v_{Q, iota} of defn:local-coefficients" is
`rmk:balanced` (3).

1.2. Additions in statements. `lem:projections`: "let I be a finite set"; (2) "Let m' <= m"
and "for m >= 1". `lem:cogs`: "for every finite set I". `defn:duo-orbit` (2): "By lem:cogs (1)
below, every mixed tuple is in Q" before the cog is written (the source wrote the cog first and
said afterwards that it lies in Lin_F Q). `defn:duo-orbit` (3): "Let I be a finite set".
`lem:extraction`: "By lem:switch (3), every mixed tuple is in Q" before the formula.
`prop:reconstruction`: "for every orbit Q of a tuple in binom(A, m) with 1 <= m <= d" (same
content). All correct.

1.3. Changes in proofs. (a) `lem:finitely-many-orbits`: the tuple (x, c) is explained; the last
sentence says the conclusion. (b) `lem:cogs` (1): "This gives the last two claims" added; (2):
the conclusion "By rmk:balanced (1), the cog is balanced" added. (c) `lem:extraction`: the
paragraph "An automorphism pi acts on F^I (x) Lin_F Q' by id (x) pi. So P_k(lambda . x) =
lambda . P_k(x)" is added; it is needed for "By linearity, P(u) = sum u(c) . P(c)" when |I| > 1,
and it is correct (`defn:equivariant`). (d) `lem:balanced-local`: the last sentence cites
`rmk:balanced` (1) for "v|_Q is balanced". (e) `lem:lifting`: "We use this formula on
Lin_F binom(A, d) and on the spaces F^{I_d(Q')} (x) Lin_F Q'" and "for every orbit Q' of a tuple in
binom(A, m') with m' <= d": correct, this is what `lem:local-closure` (1) gives.
(f) `prop:reconstruction`: the source said "from the longest tuples to the shortest"; the file
says "For a given vector, the steps treat the shortest tuples first". The file is right: the
induction shows W-hat cap N_i subset W for i = 1, ..., t + 1, and for a vector v in W-hat the
recursion first finds w with w|_{Q_t} = v|_{Q_t} (length 0), then treats Q_{t-1}, and so on; in
case (ii), v|_{Q_i} is balanced because the orbits of length m - 1 come after Q_i and v is in
N_{i+1}, so the shorter tuples must be treated before Q_i.

1.4. Nothing was dropped that a later statement needs. Chapters 3 and 4 refer to
`conv:parameters` (1), (3), (5), (8), `defn:balanced`, `eg:balanced` (1), (2), `eg:switch` (2),
`eg:duo-orbit`, `defn:switch`, `defn:duo-orbit`, `lem:duo-orbit-one-pair`, `lem:switch` (2),
`lem:cogs`, `lem:projections` (2), (3), `lem:finitely-many-orbits`, `lem:local-closure` (1) to
(3), `prop:reconstruction` (grep over `ch3.tex`, `ch4.tex`). All of these are present with the
numbers used. The new item (11) of `conv:parameters` is at the end, so no number changes.
The omitted items of the note (Lemmas 3.14 to 3.16, Lemma 3.21, Theorem 3.25 to Remark 3.28;
numbers from the aux file) are not referred to anywhere in `ch1.tex` to `ch4.tex`.

## 2. New text

2.1. `rmk:chap-cogs`. (1) restates `defn:balanced` via `rmk:balanced` (1); the two claims on local
coefficients are `rmk:balanced-invisible` and `lem:balanced-local`. (2) restates `defn:switch`
and `defn:duo-orbit` for S = empty; the description of a duo orbit as "an orbit of pairs that
contains, for every D, a pair (a, b'') with b'' a switch of a over D" is the hypothesis of
`lem:duo-orbit-one-pair`, which is equivalent to the definition (the definition implies it, and
the lemma gives the converse). (3) is `lem:extraction` (1) with Q' = Q and |I| = 1, and
`lem:lifting`. (4) is the proof of `prop:reconstruction`. The claim "the lemmas and the
proposition of this chapter do not suppose that the age is a Ramsey class, no algebraicity or
least supports" is PROVED: the proofs use `thm:homogeneous-oligomorphic` (homogeneity), the
linear order (increasing tuples have distinct entries, `lem:extraction`), and the definitions.
`rmk:duo-orbits-exist` mentions no algebraicity only as a side fact that is not used.

2.2. `eg:parameters`. (1) The two sets {c : c < 0} and {c : c > 0} are invariant under
Aut(Ord/{0}), and any two elements of one set are in one orbit (the map 0 -> 0, c -> c' preserves
<, so it extends). (2) (1,3 | 2,4)_{{2}} = (1, 4); (1,3) o delta_1 = (3); (1,3) o delta_2 = (1);
atoms of (1,3) - (1,5): 1, 3, 5; (0,1) . ((3) - (5)) maps (3) to (0,1), (5) to (0,-1). COMPUTED.

2.3. `rmk:balanced`. (1) An increasing function {1..m-1} -> {1..m} misses exactly one j and is
delta_j. iota_1 = delta_2 and iota_2 = delta_1 (iota_1(1) = 1 = delta_2(1), iota_2(1) = 2 =
delta_1(1)). (2), (3) are restatements.

2.4. `eg:switch` (2). pi_1: 1 -> 2, fixes 3, 4, 5 (1 < 3 < 4 < 5 maps to 2 < 3 < 4 < 5);
pi_2: 3 -> 4, fixes 1, 2, 5. (sw1): pi_1 fixes D minus {1} = {3, 5}, pi_2 fixes {1, 5}. (sw2):
pi_1(1) = 2, pi_2(3) = 4. (sw3): pi_1(4) = 4, pi_2(2) = 2. No automorphism fixes 5 and maps 3 to
6. COMPUTED.

2.5. `eg:cogs`. (2) The orbit of ((1,3),(2,4)) is the set of pairs with a_1 < b_1 < a_2 < b_2.
For finite D containing {1, 3}: b_1, b_2 outside D, above 1 and 3, with no element of D in
between; then b_1 < 3 because 3 is in D; the map fixing (D minus {1}) cup {b_2} and sending 1 to
b_1 preserves < (every element of D minus {1} is below 1 or above b_1; b_2 > 3 > b_1); the map
fixing (D minus {3}) cup {b_1} and sending 3 to b_2 preserves < (b_1 < 3 and b_1 < b_2). So
(b_1, b_2) is a switch of (1, 3) over D in the orbit; `lem:duo-orbit-one-pair` applies. Mixed
tuples (1,3), (2,3), (1,4), (2,4) = (1,3), pi_1(1,3), pi_2(1,3), pi_2 pi_1(1,3). The cog is
(1,3) - (2,3) - (1,4) + (2,4) = v. (3) (1,2 | 3,4)_{{1}} = (3, 2), not increasing. COMPUTED.

`eg:duo-orbit-graph`. The structure Y = (D cup {y}, E', <') is a finite graph with a linear
order, so it embeds into the random ordered graph (`eg:test-structures` (1)); `lem:extension`
(1) with Z = D and g = id_D gives an embedding h that fixes D; b = h(y) is outside D and has the
relations of y to D. The map fixing D minus {a} and sending a to b is an isomorphism: for x in
D minus {a}, x < a iff x < y (no element of D between a and y), and x adjacent to a iff x
adjacent to y. So b with the extension pi_1 is a switch of a over D ((sw3) is empty). Delta =
{(a', b') : a' < b', not adjacent} is one orbit by homogeneity, contains (a, b) for every a and
D, so it is a duo orbit by `defn:duo-orbit` (1). The three other choices give the three other
orbits of pairs of distinct points, so four duo orbits. The explicit instance D = {a, c}, a < c
adjacent: y lies between a and c (no element of D between a and y), adjacent to c, not to a.
Second paragraph: the four mixed tuples of a pair in a duo orbit of O_1 are in O_1 by
`lem:cogs` (1), so a_1, b_1 are each adjacent to a_2, b_2. PROVED.

2.6. `rmk:duo-orbits-exist`. CITED: `experiment.tex`, `lem:switches-exist` (lines 2170-2176),
"Suppose that A has no algebraicity ... So every S-orbit Q of length m has a duo orbit"; its
number in the compiled current version is 3.16 (aux file). The orbit O_1 of the random ordered
graph is covered since that structure has no algebraicity (`eg:no-algebraicity`).

2.7. `eg:local-closure-ord`. I_2(O) = {(O, id)}, I_2(Q_0) = {(O, empty)}, I_2(Q_1) =
{(O, iota_1), (O, iota_2)} in the order of `eg:local-coefficients`; the three formulas follow.
(1) w_0|_{Q_1}(3) = (0, 1), w_0|_{Q_1}(5) = (0, -1), w_0|_{Q_1}(1) = (1 - 1, 0) = (0, 0);
w_0|_{Q_0}() = 0. (2) E_Q = span of the values of w_0|_Q, by linearity and `lem:local-closure`
(1), (2): E_O = F, E_{Q_1} = {(0, mu)}, E_{Q_0} = {0}. (3) The Q_0-condition follows from the
first-coordinate conditions (the sum of all coefficients is the sum of the first coordinates);
so W-hat is given by (2.1). (1,3) - (2,3) violates (2.1) at a = 1; v satisfies it. (4) The
decomposition x = sum x(a,b) . ((a,b) - (a,c_a)) holds by (2.1), and each term is pi(w_0) for
the extension of 1 -> a, 3 -> b, 5 -> c_a. COMPUTED (the program also compares the dimensions
of W and of the local closure in the window {1, ..., 7}: both 15).

2.8. `eg:extraction`. (1 - pi_1)(w_0) = (1,3) - (1,5) - (2,3) + (2,5); pi_2 of it = (1,4) -
(1,5) - (2,4) + (2,5); P(w_0) = (1,3) - (2,3) - (1,4) + (2,4) = v. P_1(1,5) = (1,5) - (2,5),
P_2(1,5) = 0. (2) (1 - pi_1)(1) = (1) - (2), then 0; (1 - pi_1)(w_0|_{Q'}) = 0. COMPUTED.

2.9. `rmk:balanced-invisible`. For (O, iota) in I_m(Q') with O /= Q the sum is 0; for O = Q,
Q o iota and Q' are orbits with Q o iota subset Q', so equal; then v_{Q, iota} = v_iota = 0 by
`lem:projections` (3). PROVED. The example: v|_{Q_1} = 0 and v|_{Q_0} = 0. COMPUTED.

2.10. `eg:lifting`. D = {1, 3, 5}; (2, 5) is not a switch over D since 5 is in D; b'' = (2, 4);
w'' = P(w_0) = v in W; g: 1, 2, 3 fixed, 4 -> 5; w' = (1,3) - (1,5) - (2,3) + (2,5) =
cog((1,3),(2,5)); its local coefficients at points and at () are 0. COMPUTED.

2.11. `eg:reconstruction`. u|_{Q_0}() = 0; u|_{Q_1} = (0,1) . (5) - (0,1) . (4) = lambda .
cog(5, 4), (5, 4) in Delta_-; -w_0 has local coefficient (0, 1) at 5; 4 with pi_1 (1, 3 fixed,
5 -> 4) is a switch of 5 over {1, 3, 5}; w_1 = (1,5) - (1,4), in W cap N_3, with w_1|_{Q_1} =
u|_{Q_1}; u - w_1 = cog((1,3),(2,5)) in W cap N_2 by `eg:lifting`. COMPUTED.

## 3. Self-containedness

Every term is defined before its use: "fixes" (conv (1)), "preserves <" (conv (11), new),
S-orbit, atoms, mixed tuple, delta_j, Q o iota, lambda . u (conv), balanced, switch, duo orbit,
cog (definitions of the chapter); local coefficient, I_d(Q), E_Q, local closure, equivariant,
orbit, adjacent, embeds (Chapter 1). The undefined references of the standalone compile are
exactly 26 labels of Chapter 1 or 3 of the outline (`chap:proof`, `lem:slice`,
`lem:twin-rule-pairs`, `lem:twin-rule-cogs`, `thm:ramsey-main`, `thm:main`, `defn:isomorphism`
and the definitions and examples of Chapter 1). No reference to an item outside the outline
remains. The only pointer to the note is in `rmk:duo-orbits-exist` (a side fact, not used).
The proof of `thm:main` (Chapter 3) uses `prop:reconstruction` and `conv:parameters` (3) of
this chapter; neither depends on a pointer to the note.

## 4. House style

Every paragraph is inside a numbered environment or a proof (checked with a script: no
non-empty line at depth 0 except `\chapter`, `\section` and comments). Every definition is
followed by an example (`defn:balanced`, `defn:switch`, `defn:duo-orbit`; the two conventions
too). Every proof starts with its main steps. Notation and side facts are in conventions and
remarks (`conv:parameters` (9), (10), (11), `rmk:balanced`, `rmk:balanced-invisible`). The term
"preserves <" is now in a convention and not inside an example. Finite sets are D, X, S, T;
elements a, b, c; no element is called e (the basis of E is lambda_1, ..., lambda_n). (U5):
examples with explicit points exist for local coefficients and the local closure
(`eg:local-closure-ord`), balanced vectors (`eg:balanced`), switches (`eg:switch`), duo orbits
(`eg:duo-orbit`, `eg:cogs` (2), `eg:duo-orbit-graph`), cogs (`eg:cogs`), extraction
(`eg:extraction`), lifting (`eg:lifting`), reconstruction (`eg:reconstruction`); the random
ordered graph appears in `eg:duo-orbit-graph`; every example says which statement it
illustrates and uses the running vector v = (1,3) - (1,4) - (2,3) + (2,4) where possible.
Language: short sentences, present tense, no contractions; "i.e." occurs three times (as in the
note).

## 5. LaTeX

`only-ch2.tex` compiles (two runs, exit code 0), with no overfull box, no error, no label
defined twice; the undefined references are those of the other chapters. The whole document
`main.tex` compiles with the current `ch1.tex`, `ch3.tex`, `ch4.tex` (87 pages) with no overfull
box, no label defined twice and no undefined reference (the undefined citations `Bod14`,
`Bod15`, `Bod21`, `EHN19`, `EHN21`, `HK25`, `HN19` come from Chapter 4, whose `bib-ch4.tex` is
not in `main.tex`). In this build, Chapter 2 is on pages 23 to 42, and the references of the
examples to `eg:parameters` (1) print as "Example 2.3 (1)".
Inline formulas cannot break across lines: the drivers set `\relpenalty` and
`\binoppenalty` to 10000, and no inline formula of the chapter contains glue (`\ `, `\quad`).
The program `experiments/local-coefficients/examples/doc16_ch2_examples.rs` runs
(`cargo run --release --example doc16_ch2_examples`) and prints "All checks passed."

## 6. Citations

YBK26 (arXiv:2605.21681v2, downloaded to the scratchpad folder `dl/ybk26/`, read at the cited
places): Section 8.1 defines BLin_F O as the intersection of the kernels of the projections
(`defn:balanced`); Definition 8.3 (O-duo), Remark 8.4 (the automorphisms pi_i that send a_i to
b_i and fix the other elements of a, b and S: `defn:switch`), Definition 8.5 (O-cog), Claim 8.6
(Cog subset BLin: `lem:cogs`), the sentence after Definition 8.5 ("all O-duos ... are in the
same Aut(A/S)-equivariant orbit": `eg:duo-orbit`), Theorem 8.10 (the maps id - pi_i:
`lem:extraction`), Remark 8.13 (Cog_E: `lem:coefficient-spaces`), Lemma F.3
(`prop:reconstruction`), Claim F.4 (`lem:balanced-local`), Claim F.5 (`lem:lifting`),
Section 8 and Appendix F (`rmk:chap-cogs`). All CITED.

Pon26: the bibliography gives "hexagon:2611.00356"; this is not an arXiv number (arXiv
2611.00356 is a paper on 360-degree video), and the preprint server "hexagon" is not
reachable from here. The file `proof/01-technique.md` of the repository says that its author
read the paper. The citations of Pon26 in this chapter (Definition 2.1, Example 2.2,
Definitions 2.3 and 2.4, (5), Theorem 6.1, Sections 2 and 6) are carried over from the note
and are not re-verified by me.

## 7. Open issues

1. The citations of Pon26 could not be verified (no copy available; see Section 6).
2. Length: in the full build (`main.tex` with the current `ch1.tex`, `ch3.tex`, `ch4.tex`),
   Chapter 2 occupies pages 23 to 42 (table of contents: Chapter 2 on page 23, Section 2.2 on
   page 34, Chapter 3 on page 43), that is about 20 pages, not the 16.5 pages that the writer
   reported; the target was 14 to 16 pages. I did not shorten the chapter: every example is
   required by (U5) or by the rule "every definition is followed by an example", and the
   repairs added about 15 lines. If the merge needs a shorter chapter, the parts with the
   least content are `eg:extraction` (2), `rmk:balanced` (3), the last sentences of
   `eg:switch` (2), and `rmk:duo-orbits-exist`.
3. For the merge: `conv:topology` (4) of Chapter 3 defines "fixes" again (it is `conv:parameters`
   (1) here) and adds "moves"; Chapters 3 and 4 use "preserves <" without a definition, which
   `conv:parameters` (11) now supplies. The names O, Q_1, Q_0, iota_1, iota_2 agree with the
   current `ch1.tex` (`eg:local-coefficients`, `eg:conj-ord`, `eg:local-closure-pairs`).
4. Not a defect of this chapter: `main.tex` does not input `bib-ch4.tex`, so the citations of
   Chapter 4 are undefined in the full build.
