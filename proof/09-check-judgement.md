# 09-check-judgement. Judgement on the two referee reports on proof/09-least-supports.md

Status of this file: finished.

Object: `proof/09-least-supports.md` ("the report"). Referee reports: `proof/09-check-1.md` ("R1", Sections 1, 2 and 7 of the report) and `proof/09-check-2.md` ("R2", Sections 0, 3 and 4 of the report). Note: `experiment.tex` ("the note"). Notation as in the report: G = Aut(A), G_X = Aut(A/X); (H1) = no algebraicity; (LS) = least supports for every length; (PR) = G_X is primitive on each of its orbits, for every finite X.

Sources that I read for this judgement: the report; R1; R2; the note (`defn:least-supports`, `rmk:supports`, `lem:least-supports-coordinates`, `eg:least-supports`, `defn:twin-pair`, `lem:metric-twins`, `lem:metric-degree-one`, `rmk:ordered-tournament`, `rmk:counterexample-general`, `cor:degree-one`, `cor:ramsey-main`, `tab:list`); [HN19] = Hubička, Nešetřil, *All those Ramsey classes*, arXiv:1606.07979v4, Section 4.2.1 (`scratchpad/dl09c/hn/hn.txt`, lines 2720 to 2805); [ABH] (`scratchpad/agents/e1/dl-mhg/mhg.txt`: Definition 1.6, Definition 3.1, Theorems 3.2, 3.3, Table 1, the text before Definition 4.1, Theorem 4.9, Corollary 4.17, Theorems 4.19, 5.3); [BF13], Theorem 1.2 (`scratchpad/refs/bf/bf.txt`, line 64); [KPT], Corollary 6.8 (`scratchpad/dl/kpt/kpt.txt`, line 1382). All `scratchpad/...` paths are relative to `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/`.

Programs (all in `experiments/local-coefficients/examples/`): `ls_binary.rs` (the report), `ls_check1_indep.rs` (R1), `check09_chains.rs` and `check09_cherlin_h1.rs` (R2), and `judge09_cherlin.rs` (new; written for this judgement; it shares no code with the other programs). Section 3 gives the runs.

**Main steps of the judgement.** (1) I decided each claimed error, gap and repair by the mathematics (Sections 1 and 2). (2) I reran all programs that the table uses, and I wrote an independent program for row 9, the only row whose (LS) claim rests on a computation alone (Section 3). (3) I collected the final status of every structure (Section 0) and the open points (Section 4).

---

## 0. Final status

### 0.1 The table

The table of Section 0.2 of the report has 14 numbered rows. I split rows 7a and 8a, because their sources differ. This gives 16 lines.

Meaning of the entries. *Ramsey*: "verified" means that a referee or I read the statement at the source, with the pinpoint, and that it applies with the parameters given; "secondary only" means that only a source that attributes the result to others was read; "open" means neither. Nobody checked the proofs of the cited Ramsey theorems. *(H1)*: "proved" means a complete proof in the report or in a referee report, checked; "cited" means a result of the note used as stated. *(LS)*: "proved and checked" means a complete proof, checked by at least one referee and by me where stated; "gap" and "wrong" do not occur.

| no. | structure | age is a Ramsey class | (H1) | (LS), every length |
|---|---|---|---|---|
| 1 | Ord | verified (the note, `eg:ramsey-class` (1); [KPT], Thms 6.5, 4.8) | proved (Thm 2.4 with L empty); also cited (the note, `eg:no-algebraicity`) | proved and checked (Lemma 2.8; Thm 2.4; [BKL], Cor. 9.5); exact test passes |
| 1' | (Q, <, <), (Q, <, >) | verified (Lemma 2.3 with row 1; [BF13], Section 3, "Fact") | proved (Lemma 2.2) | proved and checked (Lemma 2.2) |
| 2 | universal homogeneous permutation | verified ([BF13], Thm 5.4) | cited (the note, `lem:permutation-facts` (1)); Lemma 2.14 with two linear orders also proves it | proved and checked (Lemma 2.8); exact test passes |
| 3a | random ordered graph | verified ([KPT], Thms 6.2, 4.8) | proved (Thm 2.4, Step 3) | proved and checked (Thm 2.4, binary case; Lemma 2.8); exact test passes |
| 3b | random K_n-free ordered graph, n >= 3 | verified ([KPT], Thms 6.3, 4.8) | proved (Thm 2.4, Step 3) | proved and checked (Thm 2.4, binary case); for n = 3 also Prop. 2.10 and the exact test |
| 4 | free amalgamation classes of any arity with a generic order (HEX), random ordered hypergraphs | verified ([EHN], Thm 1.2, Def. 1.1; for type L_0 also [KPT], Thms 6.9, 6.11) | proved (Thm 2.4, Step 3; not affected by the error) | proved and checked **after the repair** of Thm 2.4 by R1 (Section 1.1) |
| 5 | generic ordered tournament | verified (Lemma 2.3 with row 3a and the note, `rmk:ordered-tournament`) | proved (Lemma 2.2) | proved and checked (Lemmas 2.2, 2.8); exact test passes |
| 6 | generic partial order with a linear extension | verified **after the upgrade** I1 of R2: [HN19], Thm 4.12, with a proof (Section 2.3). The report itself had secondary sources only | cited (the note, `lem:poset-extension`, Thm 1.28) | proved and checked (Lemma 2.8); exact test passes |
| 7a (i) | U = U_∞ of the note | verified ([NVT], Ch. 2, Thm 13) | cited (the note, `lem:metric-facts` (1)) | proved and checked (the note, `lem:metric-degree-one`, `lem:metric-twins` (1); Prop. 2.10); exact test passes |
| 7a (ii) | U_n of the note, n >= 3 | verified (U_3: [ABH], Thm 4.19, (4, 2, 4, 14, 13); n >= 4: [ABH], Thm 5.3, (4, 1, 4, 14, 13), S = {K_n}; parameters rechecked by me) | cited (the note, `lem:metric-facts` (1)) | proved and checked (the note, `lem:metric-degree-one`, `lem:metric-twins` (1)); for n = 3 also Prop. 2.10 and the exact test |
| 7b | M_δ (distances 1..δ), δ >= 1 | verified ([NVT], Ch. 2, Thm 13) | proved (amalgam capped at δ) | proved and checked (Prop. 2.10); exact test passes for δ <= 16 |
| 8a (i) | GL, L3 of [05] | verified ([B], Thm 1.3 with [KPT], Thm 6.2; [B], Cor. 1.4 (2)) | proved (Lemma 2.14) | proved and checked (Lemma 2.8); exact test passes |
| 8a (ii) | PL, PG, 2P of [05] | verified ([B], Cor. 1.4 (3), (4), Cor. 1.8); they rest on row 6, now [HN19], Thm 4.12 | proved (Lemma 2.14) | proved and checked (Lemma 2.8); exact test passes |
| 8b | PK of [06] | verified ([B], Cor. 1.8 with P⃗ and F_3); rests on row 6, now [HN19], Thm 4.12 | proved (Lemma 2.14) | proved and checked (Section 3.9 of the report; rechecked by me); exact test passes |
| 8c | M_3^c of [05] | verified ([ABH], Thm 4.19, (3, 1, 3, 8, 9); rechecked by me) | proved (one-point rule; R2, Section 2.8; rechecked by me) | proved and checked (Prop. 2.10; rechecked by me); exact test passes |
| 9 | Cherlin's primitive metric classes with free orders, no Henson constraints, δ <= 14 (1992 classes) | verified ([ABH], Thm 4.19) | proved **by an exact computation** (repair G1 of R2; confirmed by my independent program), given Cherlin's admissibility theorem | proved by an exact computation and checked (two independent programs); open for δ >= 15 |

### 0.2 Structures to which Corollary `cor:ramsey-main` applies

For the following structures all three hypotheses of Corollary `cor:ramsey-main` of the note are established: the age is a Ramsey class (verified citation), A has no algebraicity, and A has least supports for every length. So, by that corollary (whose proof was checked in `proof/08-check-chapter4.md`), every equivariant subspace W ⊆ Lin_F binom(A, d) satisfies W = Ŵ, for every d and every field F.

1. Ord; (Q, <, <); (Q, <, >).
2. The universal homogeneous permutation.
3. The random ordered graph; the random K_n-free ordered graph for every n >= 3.
4. Every structure of Setting 2.4a of the report (free amalgamation class in a finite relational language of any arity, with all linear orders), in particular the random ordered hypergraphs of type L_0 and the random 𝒜-free ordered hypergraphs. This rests on Theorem 2.4 **with the repair** of Section 1.1.
5. The generic ordered tournament.
6. The generic partial order with a linear extension. The Ramsey property rests on [HN19], Theorem 4.12 (Section 2.3), not on the sources that the report cites.
7. U and U_n of the note, for every n >= 3.
8. M_δ for every δ >= 1.
9. GL, L3, PL, PG, 2P of [05] and PK of [06] (for PL, PG, 2P and PK through [B] and [HN19], Theorem 4.12).
10. M_3^c of [05].
11. The 1992 Cherlin classes with free orders and δ <= 14 of Section 3.11 of the report. This entry uses Cherlin's admissibility theorem ([ABH], Theorem 3.2) for the existence of the structures; nobody in this project has checked that theorem.

For no structure of the table is a property refuted. No entry of the table has the status "gap" or "wrong" after the repairs.

### 0.3 Summary of the decisions

| claim of a referee | decision |
|---|---|
| R1: Theorem 2.4 has an error (the notion "unrelated" of Setting 2.4a, read in A, makes Step 2 false for arity >= 3); repair by "unrelated over X" | **Upheld.** The error is real, the repair is correct, and Theorem 2.4 holds with chains of at most two twin pairs (Section 1.1). R2 marked Theorem 2.4 correct and missed the error. |
| R1: (H1) is necessary in Corollary 2.13 (example Q × {0, 1}) | **Upheld** (Section 1.3). The report states (H1) where it is needed, so this is not an error of the report. |
| R1: all other items of Sections 1, 2, 7 are correct (with nits N1 to N4) | **Upheld.** I rechecked Lemma 1.3 (2), Lemma 1.7 (1), (2), Theorem 2.4, and Theorem 2.12 in the case of Setting 2.9 (Section 1.2). |
| R2, E1: the sentence of Section 0.1 "not an obstacle for any structure of this project" is false | **Upheld** (Section 2.1). The claims of the table are not affected. |
| R2, G1: (H1) of row 9 rests on an unproved remark of [ABH]; repair by an exact computation | **Upheld**, gap and repair (Section 2.2). My independent program confirms the repair. |
| R2, I1: the Ramsey property of row 6 (and of PL, PG, 2P, PK) has a published proof, [HN19], Theorem 4.12 | **Upheld** (Section 2.3). I read the statement and the argument at the source. |
| R2, nit N1: (H1) of M_3^c can be marked PROVED | **Upheld** (Section 2.4). |
| R2: all other structure claims and citations are correct | **Upheld.** I rechecked the [ABH] parameters of U_3, U_n and M_3^c, the proof for PK, and Proposition 2.10 for M_3^c and M_δ (Section 2.4). |

---

## 1. Decisions on the general lemmas

| item of the report | R1 | R2 | decision |
|---|---|---|---|
| Lemma 1.2 ((LS) iff (ST)) | correct | (not in scope) | correct |
| Lemma 1.3 (1), (2) ((LS) implies (PR); (H1) and (PR) imply (LS)) | correct | correct (read) | correct; (2) rechecked by me |
| Remark 1.4 (a), (b), (c) | correct, nit N3 | not in scope | correct |
| Lemma 1.6, Lemma 1.7, Corollary 1.8, Remark 1.9 | correct, nit N2 | correct (read) | correct; Lemma 1.7 (1), (2) rechecked by me; nit N2 is right |
| (L-a) as a whole | correct | correct | correct |
| Lemma 2.1 (copy lemma) | correct | correct (read) | correct |
| Lemmas 2.2, 2.3 | correct | correct | correct |
| Theorem 2.4 = (L-b) | error, repaired | correct | **error, repaired; the claim holds** (Section 1.1) |
| Lemma 2.6, Corollary 2.7, Lemma 2.8 | correct | correct | correct |
| Proposition 2.10 | correct | correct | correct |
| Proposition 2.11 | correct | not used | correct (no row of the table uses it) |
| Theorem 2.12, Corollary 2.13 | correct, nit N1 | Step 1 only | correct; (H1) is needed in Corollary 2.13 (Section 1.3) |
| Lemma 2.14 | correct | correct (read) | correct |
| Program `ls_binary` | correct (core); Cherlin encoding not checked | Runs 1 to 3 reproduced | correct; the Cherlin part is now confirmed by an independent program (Section 3) |

### 1.1 Theorem 2.4: the error and the repair

*The claim of R1.* Setting 2.4a defines: "Two distinct points u, v of an L-structure are unrelated if no relation tuple of L contains both u and v." Step 1 assumes unrelated points z, z' of A. Step 2 concludes that the new point p "is unrelated to every point of F".

*Decision: the error is real.* Let A be the random ordered 3-uniform hypergraph (row 4). Let p ≠ f be points of A. The ordered hypergraph on {p, f, w} with the hyperedge {p, f, w} is in the age. By `lem:extension` (1) of the note, some point w of A has R(p, f, w). So no two distinct points of A are unrelated in A. Hence the sentence of Step 2, read in A, is false, and Step 1 never applies. Read in the structure B' of Step 2, the sentence is true, but then Step 1 receives a different notion from the one that its proof uses. The text does not say which L-structure is meant. So the proof of the chains is not correct as written when L has a relation of arity at least 3. The statement (H1) of Step 3 is not affected, since it does not use unrelated points.

*Decision: the repair is correct.* Say that distinct points z, z' outside X are *unrelated over X* if no relation tuple of A with all entries in X ∪ {z, z'} contains both z and z'. I checked the three steps with this notion.
- Step 1 uses unrelatedness only in (c3). There, φ maps the tuples of B inside X ∪ {z, p} onto the tuples of A inside X ∪ {z} together with the tuples of A inside X ∪ {z'}. This set is the set of tuples of A inside X ∪ {z, z'} exactly when z and z' are unrelated over X. The steps (c1), (c2), (c4) do not use unrelatedness.
- Step 2: the embedding of B' is an isomorphism from B' onto A|_(X ∪ F ∪ {p}). In B', no tuple contains p and a point of F. So p and every point f of F are unrelated over X.
- Step 3: for y ≠ y' in one orbit O of G_X, Step 2 with F = {y, y'} gives p in O, unrelated over X to y and to y'. By Step 1, (y, p) and (p, y') are twin pairs over X. Lemma 1.7 (3) and Lemma 1.3 (2) give (LS).

For a language with relations of arity at most 2, a tuple that contains z and z' has all its entries in {z, z'}. So the two notions agree, and rows 1, 3a and 3b are not affected. Row 4 depends on the repaired Theorem 2.4; Proposition 2.11 does not give a second proof, because it needs (LS) for the reduct without the order, which is again Theorem 2.4. The report must be changed as R1 proposes (definition in Setting 2.4a; "unrelated over X" in Steps 1 to 3).

### 1.2 Lemma 1.3 (2) and Lemma 1.7

I rederived the exchange step of Lemma 1.3 (2). Let G_(E ∪ {c}) ≤ H and G_(E ∪ {d}) ≤ H, and let H' = H ∩ G_E. The orbit B of c under H' is a block of G_E on the orbit R of c: if g ∈ G_E and g(h_1(c)) = h_2(c) with h_1, h_2 ∈ H', then h_2^(-1) g h_1 ∈ G_(E ∪ {c}) ≤ H', so g ∈ H' and g(B) = B. By (H1), some θ ∈ G_(E ∪ {d}) ≤ H' moves c, so B has two points. By (PR), B = R. So every π ∈ G_E has π(c) = h(c) with h ∈ H', hence h^(-1) π ∈ G_(E ∪ {c}) and π ∈ H. The induction on |C ∪ D| is then as in the report. This agrees with R1, Section 1.1, and with [BKL], Theorem 9.3.

Lemma 1.7 (1) and (3), "(iii) implies (i)", do not use (H1). Lemma 1.7 (2) is correct with nit N2 of R1: the pair must be chosen with first entry z, for example (z, π_n(z)) for one suitable n.

### 1.3 (H1) is necessary in Corollary 2.13

R1, Section 3 (E4), gives A = Q × {0, 1} with the lexicographic order, unary relations P_0, P_1 and N = {((a, 0), (a, 1))}. I checked it. A finite partial isomorphism induces an injective order-preserving partial map of Q (two points with the same first coordinate are N-related, and N is preserved in both directions), and this map extends to an automorphism of (Q, <). So A is homogeneous and G acts as Aut(Q, <) on both fibres. Each orbit of G_X is a single point or an open interval of one fibre, on which G_X acts as the order-preserving group of an interval of Q; so (PR) holds. The class {(b, 0)} of equality on the orbit P_0 is supported by {(b, 0)} and by {(b, 1)} but not by the empty set; so (LS) fails, and A has algebraicity. The age is determined by triples, and the test of Theorem 2.12 passes at every profile. So a pass of the exact test proves (LS) only together with (H1). The report states (H1) in Corollary 2.13 and proves or cites (H1) for every row; so this is not an error of the report.

---

## 2. Decisions on the structure claims and the citations

### 2.1 E1: the sentence of Section 0.1

The sentence "So the hypothesis (LS) of Corollary 4.20 is not an obstacle for any structure of this project" is false. Entries `row:blocks-reversed` and `row:reversed-blocks` of `tab:list` have no algebraicity, have Ramsey ages ([BF13], Theorem 1.2: "The age of each countable homogeneous permutation forms a Ramsey class"; I read it at line 64 of `bf.txt`), and do not have least supports up to length 1 (the note, `rmk:counterexample-general`). The convexly ordered equivalence relation has a Ramsey age ([KPT], Corollary 6.8, line 1382) and no least supports up to length 1. The repair of R2 ("any structure of the table of Section 0.2") is correct. The report treats the three excluded entries correctly elsewhere (Sections 0.6 and 5). The summary of the report in the task text ("every Ramsey structure of this project has least supports") is false for the same reason; the report claims (LS) only for its table.

### 2.2 G1: (H1) for row 9

*The gap.* The report cites (H1) from the text before Definition 4.1 of [ABH]: the primitive parameters are "exactly the parameters where the class has strong amalgamation", introduced by "As one can verify". I read this place and the later uses. [ABH] gives no proof. Theorem 4.9 of [ABH] assumes that the structure "has a completion", and Corollary 4.17 uses Theorem 4.9 for the free amalgam; so the later sections also presuppose strong amalgamation. The (LS) claim of row 9 uses Corollary 2.13, which needs (H1). So the gap of R2 is real.

*The repair.* In Setting 2.9, let X be finite, let y ∉ X, and let C be the set of colours c(y, s), s ∈ X. Put O(C) = {λ : {λ, c, c} is allowed for every c ∈ C}. Then the orbit of y under G_X is infinite if and only if some λ ∈ O(C) has {λ, λ, λ} allowed. *Proof.* If such a λ exists, the structure on X ∪ {u_1, ..., u_n}, in which every u_i has the colours and the cut of y over X and every pair u_i u_j has the colour λ, has only allowed triangles ({s, s', u_i} is a copy of {s, s', y}; {s, u_i, u_j} is {c, c, λ}; {u_i, u_j, u_k} is {λ, λ, λ}). The age is determined by triples, so this structure embeds over X, and the orbit has n points for every n. Conversely, if the orbit is infinite, the theorem of Ramsey gives three of its points whose three pairs have one colour λ; then {λ, λ, λ} is allowed, and λ ∈ O(C) by Step 1 of Theorem 2.12. ∎ The same argument works for the metric structure without the order. If the test holds for every set C of colours, every orbit is infinite. With the logical route of R2 (the metric Fraïssé limit exists by Cherlin's theorem; the test gives (H1) for it; Theorem 1.28 of the note gives strong amalgamation; Lemma 2.14 gives strong amalgamation of the free orderings, hence the ordered structure exists and has (H1)), row 9 has (H1).

R2's program `check09_cherlin_h1` and my program `judge09_cherlin` (Section 3) both find that every one of the 1992 classes passes the test for every set C. The antipodal classes fail, as they must. So the repair holds. It assumes Cherlin's admissibility theorem, which nobody in this project checked.

### 2.3 I1: the Ramsey property of row 6

I read [HN19], Section 4.2.1, at the source (`hn.txt`, lines 2727 to 2805). Theorem 4.12 reads: "The class P⃗ of all finite partial orders with a linear extension is Ramsey." The proof shows that P⃗ is a locally finite subclass of the ordered structures in the language {⊑, ≤}: the only obstacles to a completion are quasi-cycles (Claim 4.11), and they have at most |C_0| vertices. Then Theorem 2.11 of [HN19] (with Theorem 3.21, the Ramsey property of all ordered structures) gives the claim. [HN19] uses reflexive relations ⊑ and ≤; the class is interdefinable with the class of the note (strict relations), with the same embeddings, so the Ramsey property transfers. So row 6 has a verified primary citation with a proof. Through [B], Corollary 1.4 (3), (4) and Corollary 1.8 (and [B], Theorem 1.3), the entries PL, PG, 2P and PK also rest on this proof. Nobody checked Theorems 2.11 and 3.21 of [HN19]. This is the same level of verification as for every other Ramsey citation of the table.

### 2.4 The other structure claims

I rechecked the following claims by hand.
- *[ABH] parameters.* U_3 = (4, 2, 4, 14, 13): the only forbidden triangle is (1, 1, 1); case (III) (13 > 10; 10 >= 7; 12 >= 8; C' = C + 1); primitive. U_n, n >= 4: (4, 1, 4, 14, 13) allows every metric triangle with sides at most 4; case (III) with K_1 ≠ δ and C ≠ 2δ + 2, so Theorem 3.3 allows S = {K_n}; K_n has at least 4 points and only the allowed triangle (1, 1, 1); so Theorem 5.3 applies. M_3^c = (3, 1, 3, 8, 9): exactly (2, 3, 3) (even perimeter 8) and (3, 3, 3) (odd perimeter 9) are forbidden; acceptable; case (III); primitive. The 10 primitive rows of Table 1 of [ABH] for δ = 3 agree with the 10 classes for δ = 3 that my program finds.
- *(H1) of M_3^c.* For a common point b with (d(x, b), d(y, b)) = (p, q), the allowed values of d(x, y) are {1, 2} for (1, 1), {1, 2, 3} for (1, 2) and (2, 2), {2, 3} for (1, 3), {1, 2} for (2, 3), and {1} for (3, 3). So 2 works unless some b gives (3, 3), and 1 works unless some b' gives (1, 3) or (3, 1). Both cannot occur: then d(b, b') ∈ {2, 3} by the triangle x, b, b' (or y, b, b'), and the other triangle has sides 3, 3, d(b, b'), which is forbidden. So one-point strong amalgamation holds, hence strong amalgamation, and the free orders amalgamate. This is R2, Section 2.8.
- *(LS) of M_3^c and M_δ by Proposition 2.10.* M_3^c: the twin colour is 1; I(2) = {1, 2} ⊆ I(1) = {1, 2, 3}, and (2, 1, 1) is allowed; I(3) = {2} ⊆ I(2), and (3, 1, 2) is allowed. M_δ: the twin colours are 1 and 2 (only 1 if δ = 1); for 3 <= σ <= δ, the triple (σ, 2, σ - 2) is metric and I(σ) = {c : σ <= 2c} ⊆ I(σ - 2).
- *(H1) of M_δ.* The path metric of B_1 ∪ B_2 through B_0, capped at δ, is a metric with distances in {1, ..., δ} that extends both metrics (the cap keeps the triangle inequality). With free orders this is (SA) of `lem:amalgamation-class`.
- *(LS) of U_n.* In `lem:metric-degree-one` of the note, the point z realises the Katětov function f with f(s) = d(x, s) on X and f(x) = f(y) = 2, in the cut of x; so z lies in the orbit of x, and (x, z), (y, z) are twin pairs by `lem:metric-twins` (1). This gives a chain of length 2 and (PR) by Lemma 1.7 (3), without (H1); (H1) and Lemma 1.3 (2) give (LS).
- *PK (Section 3.9 of the report).* I checked every chain of ⊏ through p: chains a ⊏ p ⊏ b with a, b ∈ X reduce to a ⊏ y ⊏ b; the chains p ⊏ a ⊏ y, p ⊏ a ⊏ y', y ⊏ a ⊏ p and y' ⊏ a ⊏ p give a ⊏ y and y ⊏ a (y' has the relations of y to X), which is impossible. The order < extends ⊏, since no point lies between y and p. The neighbours of p are the neighbours of y in X; they are pairwise not adjacent. So the structure is in the age, and (y, p), (p, y') are pairs without an edge, hence twin pairs.
- *Lemma 2.8 rows.* The ages of rows 1, 2, 3a, 5, 6 and 8a are given by conditions on pairs and the transitivity of irreflexive relations, as the report says.
- *Proposition 4.1 (A_1).* For x, x' ∈ X, z and z' lie in the same arc of the chord {x, x'}; so the value of C(x, z, z') does not depend on x ∈ X, and the choice of L' makes φ preserve C. I did not recheck A_2 and A_3; R2 and the report checked them.

I agree with all other verdicts of R2 on rows 1 to 8 and on Section 4.

---

## 3. Computations

All runs in `experiments/local-coefficients`, release build.

- `ls_binary all`: the output agrees with Run 1 of the report line by line; 16 structures pass, the 3 negative controls fail at the empty profile, "unexpected results: 0".
- `ls_binary metric 16`: M_δ passes for δ <= 16.
- `ls_binary cherlin 14`: "distinct classes: 1992 pass: 1992 fail: 0 ... (duplicate parameter sets: 6013)".
- `ls_check1_indep` (R1): yes for the random ordered graph, the K_3-free ordered graph, U_3, M_3^c and M_6; no for (Q, E, <) and the convexly ordered equivalence relation; "unexpected: 0".
- `check09_chains 6` (R2, 15 s): (H1) and chains for all binary rows; the largest chain lengths are 1, 2 or 3, and ⌈δ/2⌉ for M_δ; the negative controls fail.
- `check09_cherlin_h1 14` (R2): "parameter sets: 8005 distinct classes: 1992 no algebraicity: 1992"; with `antipodal`: 48 classes, all with algebraicity.
- **New:** `judge09_cherlin 14` (7 s). It has its own encoding of [ABH], Definition 1.6, Definition 3.1, Theorem 3.2 (II), (III) and Definition 4.1 ("in other words" form), and it applies Theorem 2.12 in the form that it takes in Setting 2.9: types are colours with an orientation; Orb(P) is O(C) with both orientations; a set K ⊆ O(C) is closed if k_1, k_2 ∈ K, λ ∈ O(C) and {k_1, k_2, λ} allowed imply λ ∈ K (the orientations can always be chosen so that the order is linear); G_X is primitive on the orbit if the closure of every {λ} is O(C). It tests (PR) and the (H1) criterion of Section 2.2 for every set C of colours. Output: controls M_1, ..., M_8, U_3, M_3^c pass; (Q, E, <) fails (PR) at C = ∅; the antipodal class (3, 1, 2, 8, 7) fails (H1) at C = {3}; and

  ```
  cherlin 3..=14: parameter sets 8005  distinct classes 1992  (H1) pass 1992  (PR) pass 1992
  distinct classes per delta: [10, 20, 33, 53, 77, 105, 144, 188, 237, 303, 373, 449]
  ```

  So row 9 holds for δ <= 14 by a second, independent computation, both for (H1) and for (LS).

---

## 4. What nobody checked

1. The proofs of the cited Ramsey theorems: [KPT], Theorems 4.8, 6.2, 6.3, 6.5, 6.9, 6.11; [EHN], Theorem 1.2; [BF13], Theorem 5.4; [B], Theorem 1.3, Corollaries 1.4 and 1.8; [NVT], Chapter 2, Theorem 13; [ABH], Theorems 4.19 and 5.3; [HN19], Theorem 4.12 with its general Theorems 2.11 and 3.21.
2. Cherlin's admissibility theorem ([ABH], Theorem 3.2). Row 9 needs it for the existence of the structures. (For M_3^c, existence follows from the one-point argument of Section 2.4; for U, U_n and M_δ from the note and Section 2.4.)
3. Results of the note that this round used as stated: Theorem 1.28 (`thm:no-algebraicity-strong-amalgamation`), `thm:homogeneous-oligomorphic`, `lem:poset-extension`, `lem:permutation-facts`, `lem:poset-facts`, `lem:metric-facts`, `lem:katetov`. R1 and the report read `lem:extension`, `lem:binary`, `lem:finitely-many-orbits`, `lem:amalgamation-class` and the metric lemmas; I read `lem:metric-twins` (1) and `lem:metric-degree-one`.
4. Runs 6b, 6c and 7 of the report were not rerun. The claim of Run 6 that the 112 tables are exactly the three-colour structures of Setting 2.9 without algebraicity depends on the one-point amalgamation test; only its agreement with [ABH], Theorem 3.2, for δ <= 4 (Run 5) was checked. These runs support only the remarks on open questions in Sections 0.7 and 7 of the report, not the table.
5. Section 5 of the report (proposed LaTeX texts for the note). Neither referee checked it. It must at least be updated: the Ramsey property of `row:poset-extension` should cite [HN19], Theorem 4.12, instead of "rests on [JLNW]; we have not read the original proof".
6. Proposition 4.1 for A_2 and A_3 was checked by R2 and by the report, not by me.
7. The proof of Chapter 4 of the note is outside this check (see `proof/08-check-chapter4.md`).

### Changes that the report needs

- Theorem 2.4: the repair of Section 1.1 (R1).
- Section 0.1: "any structure of this project" becomes "any structure of the table of Section 0.2" (R2, E1).
- Row 9, (H1): replace the citation of the remark of [ABH] by the exact computation (R2, G1; confirmed by `judge09_cherlin`).
- Row 6 and rows 8a (PL, PG, 2P), 8b: cite [HN19], Theorem 4.12 (R2, I1); Section 0.7 and Section 5 change accordingly.
- Nits: R1, N1 to N4; R2, N1 (M_3^c (H1) is PROVED).
