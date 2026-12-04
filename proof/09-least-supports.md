# 09. Which structures have least supports up to every length

This report belongs to the work on `experiment.tex` ("the note"). It decides which structures of this project satisfy the three hypotheses of Corollary 4.20 of the note (label `cor:ramsey-main`, in the cleaned Chapter 4 `scratchpad/ch4-clean.tex`): the age is a Ramsey class, no algebraicity (H1), and least supports up to every length (LS).

References. [BKL] is Bojańczyk, Klin, Lasota, *Automata theory in nominal sets*, Log. Methods Comput. Sci. 10(3:4), 2014 (`scratchpad/dl/bkl/bkl.txt`). [KPT] is Kechris, Pestov, Todorcevic, *Fraïssé limits, Ramsey theory, and topological dynamics of automorphism groups*, GAFA 15 (2005) (`scratchpad/dl/kpt/kpt.txt`). [EHN] is Evans, Hubička, Nešetřil, *Ramsey properties and extending partial automorphisms for classes of finite structures*, arXiv:1705.02379v3 (`scratchpad/dl/ehn/ehn.txt`). [JLNW] is Jasiński, Laflamme, Nguyen Van Thé, Woodrow, arXiv:1310.6466 (the note, `JLNW14`; `scratchpad/dl/jlnw/jlnw.txt`). [B] is Bodirsky, *New Ramsey classes from old*, Electron. J. Combin. 21(2) (2014), #P2.22; I read arXiv:1204.3258v2 (downloaded in this run to `scratchpad/dl09/bod-new/`). [BF13] is Böttcher, Foniok, *Ramsey properties of permutations*, arXiv:1103.5686v2 (`scratchpad/refs/bf/bf.txt`). [NVT] is Nguyen Van Thé, *Structural Ramsey theory of metric spaces and topological dynamics of isometry groups*, Mem. AMS 206 (2010), arXiv:0804.1593v2 (saved copy `scratchpad/agents/e1/dl-nvt/nvt.txt`). [ABH] is Aranda, Bradley-Williams, Hubička, Karamanlis, Kompatscher, Konečný, Pawliuk, *Ramsey expansions of metrically homogeneous graphs*, arXiv:1707.02612v7 (saved copy `scratchpad/agents/e1/dl-mhg/mhg.txt`). HEX is the hexagon paper (Pongrácz, 2611.00356v1; `scratchpad/refs/hex.txt`). [T] is `proof/01-technique.md`. [G] is `proof/02-gaps.md`. [GB] is `proof/02-gaps-check-B.md`. [E1] is `proof/03-example-G1.md`, and [E1c] is `proof/03-example-G1-check.md`. [R] is `proof/04-refutation-nonfree.md`. [05], [06], [07] are `proof/05-refutation-ramsey.md`, `proof/06-d2-technique.md`, `proof/07-d2-centre.md`. All paths `scratchpad/...` are relative to `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/`.

**Status marks.** PROVED: this report gives a complete proof. CITED: the statement is at the place given. COMPUTED: a program checked a finite statement; the command is in Section 7. OPEN: not known to me. NOT VERIFIED: the citation rests on a secondary source, or nobody in this project has read the statement.

**Status of this file.** Finished (third run). Nobody has checked the third run. Section 1 comes from the first run; the second run finished a draft of Sections 0 to 6; the third run checked the whole draft as a referee (Section 6), verified the Ramsey citations at the sources, changed the numbering to the cleaned Chapter 4, renamed the metric spaces with distances 1 to δ (M_δ, Section 3.7), and added an exact finite test for binary structures (Theorem 2.12, Section 7).

---

## 0. Result

### 0.1 Main result

Every structure of the list of the task has least supports up to every length (PROVED). For every finite set X, any two points of one orbit of Aut(A/X) are joined by a chain of *twin pairs* over X (the note, Definition 3.34, `defn:twin-pair`); the chains have length at most 3, except for M_δ, where the length is at most ⌈δ/2⌉. By Lemma 1.7 and Lemma 1.3, such chains give (LS). For the binary structures determined by triples, an exact finite test (Theorem 2.12) confirms (LS) for every length (COMPUTED). So the hypothesis (LS) of Corollary 4.20 is not an obstacle for any structure of this project. Whether the proof of Corollary 4.20 is correct is not the subject of this report.

### 0.2 The table

Numbers of lemmas and theorems without a reference refer to this report; numbers with "the note" refer to `scratchpad/experiment-clean.tex`. "Exact test" means Theorem 2.12 with the program of Section 7 (COMPUTED; it decides (LS) for all lengths).

| no. | structure | age is a Ramsey class | (H1) | (LS), all lengths |
|---|---|---|---|---|
| 1 | Ord | PROVED in the note (`eg:ramsey-class` (1)) | CITED (the note, `eg:no-algebraicity`) | PROVED (Thm 2.4; Lemma 2.8); CITED ([BKL], Cor. 9.5); exact test |
| 1' | (Q, <, <) and (Q, <, >) | PROVED (Lemma 2.3 with row 1); CITED ([BF13], Section 3, "Fact") | PROVED (Lemma 2.2) | PROVED (Lemma 2.2) |
| 2 | universal homogeneous permutation | CITED ([BF13], Thm 5.4, verified in this run; also [B], Cor. 1.4 (1)) | CITED (the note, `lem:permutation-facts` (1)) | PROVED (Lemma 2.8; the note, `lem:permutation-facts` (4)); exact test |
| 3a | random ordered graph | CITED ([KPT], Thm 6.2 with Thm 4.8) | PROVED (Thm 2.4) | PROVED (Thm 2.4; Lemma 2.8); exact test |
| 3b | random K_n-free ordered graph, n >= 3 | CITED ([KPT], Thm 6.3 with Thm 4.8) | PROVED (Thm 2.4) | PROVED (Thm 2.4); exact test for n = 3 |
| 4 | free amalgamation class of any arity with a generic order (HEX); random ordered hypergraphs | CITED ([EHN], Thm 1.2; for type L_0 also [KPT], Thms 6.9, 6.11) | PROVED (Thm 2.4) | PROVED (Thm 2.4) |
| 5 | generic ordered tournament | PROVED (Lemma 2.3 with row 3a); also [JLNW], Section 2, item 2 | PROVED (Lemma 2.2) | PROVED (Lemmas 2.2, 2.8); exact test |
| 6 | generic partial order with a linear extension | CITED from secondary sources only ([JLNW], Section 2, item 8; [B], page 2); primary source NOT VERIFIED | CITED (the note, `lem:poset-extension`) | PROVED (Lemma 2.8; the note, `lem:poset-facts` (4)); exact test |
| 7a | U and U_n (n >= 3) of the note (distances 1..4) | CITED (U: [NVT], Ch. 2, Thm 13, verified in this run; U_n: [ABH], Thms 4.19, 5.3, checked in [E1c], Section 5) | CITED (the note, `lem:metric-facts` (1)) | PROVED (Section 3.7, from `lem:metric-twins` (1)); exact test for U and U_3 |
| 7b | M_δ: distances 1..δ, every δ >= 1 (M_4 = U) | CITED ([NVT], Ch. 2, Thm 13, verified in this run) | PROVED (Section 3.7) | PROVED (Prop. 2.10); exact test for δ <= 16 |
| 8a | PL, PG, 2P, GL, L3 of [05] | CITED ([B], Cor. 1.4 (2)-(4), Cor. 1.8, Thm 1.3, verified in this run); for PL, PG, 2P it rests on row 6 | PROVED (Lemma 2.14) | PROVED (Lemma 2.8); exact test |
| 8b | PK of [06] | CITED ([B], Cor. 1.8, verified in this run); rests on row 6 | PROVED (Lemma 2.14) | PROVED (Section 3.9); exact test |
| 8c | M_3^c of [05] | CITED ([ABH], Thm 4.19 with (3, 1, 3, 8, 9), verified in this run) | CITED ([05], Section 3.3; checked in [07], Section 2.2, and in this run) | PROVED (Prop. 2.10); exact test |
| 9 | Cherlin's primitive metric classes with free orders, no Henson constraints, δ <= 14 (1992 classes; [07]) | CITED ([ABH], Thm 4.19) | CITED ([ABH], text before Def. 4.1); COMPUTED for δ <= 4 (Section 7, Run 5) | COMPUTED for all lengths by the exact test; OPEN for δ >= 15 |

Earlier computations agree with the table: (LS) up to length 2 or 3 is COMPUTED for rows 1, 2, 3a, 3b (n = 3), 4 (one ternary relation), 5, 6, 7a (U), 8a (PL, PG, GL, L3), 8b, 8c (the note, `rmk:experiment-results` (1); [E1], Section 6.1; [05], Section 7.1; [06], Section 6).

### 0.3 General lemmas (all PROVED)

- (L-a) *Primitivity and chains of twin pairs.* Under (H1), A has (LS) if and only if, for every finite set X, Aut(A/X) is primitive on each of its orbits of points (Lemma 1.3), if and only if every two points of one such orbit are joined by a chain of twin pairs over X (Lemma 1.7). No linear order and no cogs are needed.
- (L-b) *Free amalgamation.* Every structure of HEX (free amalgamation in a finite relational language of any arity, with a generic linear order) has (H1) and (LS). Chains of length 2 suffice (Theorem 2.4).
- (L-c) *Binary structures determined by triples.* (1) A pair of distinct points of one orbit of Aut(A/X) is a twin pair over X if and only if its type is a twin type (Lemma 2.6, under (H1)). (2) If the age is given by conditions on pairs and the transitivity of strict orders, every type is a twin type (Lemma 2.8). (3) For coloured sets with a free order, a test on triangles gives chains (Proposition 2.10). (4) **New: an exact criterion.** Primitivity of Aut(A/X) on the orbit of y depends only on the set P of types of the pairs (y, x), x in X, and it is decided by a closure computation on a finite set of types (Theorem 2.12). So, under (H1), (LS) is decidable by a finite computation, and (LS) up to length N + 1 implies (LS), where N is the number of types of pairs (Corollary 2.13).
- *Other tools.* A copy lemma that reduces twin pairs to one-point extensions (Lemma 2.1); (H1), (LS) and the Ramsey property depend only on the automorphism group (Lemmas 2.2, 2.3); adding a generic linear order keeps (H1) and (LS) (Proposition 2.11); superpositions of strong amalgamation classes have (H1) (Lemma 2.14).

### 0.4 Verdict of the referee check (third run)

I checked every proof of Sections 1 to 4 line by line (Section 6.2). **I found no mathematical error.** I found nits only (Section 6.3): two small gaps in exposition (Theorem 2.4, Step 2, needs F non-empty; Proposition 2.10 omits the case σ in ℛ_(k-1)), an outdated numbering, a clash of notation (U_δ against U_n of the note), and Ramsey citations that the draft took from other reports without reading the source ([BF13], [B], [NVT], [ABH]); I have now read the cited statements. I also checked [05], Lemmas 2.2 and 2.3, and the claims "(H2) for every length" of [05], Sections 3.1 to 3.4, for the seven structures M_5, M_3^c, PL, PG, 2P, GL, L3. They are correct; [07], Section 2.1, says the same for Lemmas 2.1 to 2.3 and Sections 3.1, 3.3. Lemma 2.3 of [05] cites the minimality of cogs for a set X that is not empty ([07], nit N5); Lemma 1.7 below gives a proof without this citation.

### 0.5 Counterexamples without the Ramsey hypothesis (Section 4)

The counterexamples A_1, A_2 (every field) and A_3 (characteristic 2) of [R] have (H1) and (LS) up to every length (PROVED). So Theorem 4.18 and Corollary 4.20 of the note are false without the Ramsey hypothesis, and their proof must use the Ramsey property. It does, in Step 2 (twin rules) and Step 4 (Lemma 4.6, `lem:fixed-classes`). The structure A_4 of [G] does not have (LS) up to length 3 (CITED, [G], Proposition 5.4 (e); checked).

### 0.6 Remarks for the note (Section 5)

Remark 4.21 (3) (`rmk:ramsey-main`) and Remark 3.69 (4) (`rmk:four-structures`) say that the note proves least supports only up to length 1 for the structures other than Ord. This report removes that gap for every entry of Table 1.1 (`tab:list`) that has a linear order among its relations, except the three entries that do not have least supports up to length 1, and for the structures of Chapter 3. Section 5 gives replacement texts in LaTeX. Remark 2.24 (`rmk:conj-false`) says that A_1 has least supports up to length 2; in fact it has them up to every length. Lemma 4.8 (`lem:support`) has a shorter proof with the stabiliser form (ST) (Section 5, item 5).

### 0.7 What remains open

Nothing of the task is open. Row 9 (an extension beyond the list of the task) is OPEN for δ >= 15. The Ramsey property of row 6, and hence of PL, PG, 2P and PK, rests on a statement that nobody in this project has read at the primary source (Paoli, Trotter, Walker 1985; Nešetřil 2005; Sokić 2010). In general it is OPEN whether the Ramsey property, (H1) and (LS) up to some length d imply (LS) up to every length; for binary structures determined by triples with (H1), (LS) up to length N + 1 suffices, where N is the number of types of pairs (Corollary 2.13); for coloured sets with a free order, three colours and (H1) (Setting 2.9), (LS) up to length 1 suffices (COMPUTED, Section 7, Run 6), and a random sample with four colours agrees (Run 6b).

---

## 1. Three forms of the hypothesis

### 1.1 Setting

**Setting 1.1.** A is a countable homogeneous relational structure with finitely many relations (the note, Definitions 1.1 and 1.13, `defn:relational-structure`, `defn:homogeneous`). G = Aut(A). For a finite set X ⊆ A, G_X = Aut(A/X) is the group of the automorphisms that fix every point of X. An *orbit of G_X* is an orbit of G_X on A \ X, that is, a set R = {π(c) : π in G_X} with c in A \ X. If a linear order is among the relations, R is an X-orbit of length 1 in the sense of the note (`conv:parameters`). Sections 1 and 2 do not need a linear order, except where they say so.

- (H1) is "no algebraicity" (`defn:no-algebraicity`): for every finite X and every a outside X, the orbit of a under G_X is infinite.
- (LS) is "least supports", that is, least supports up to every length (the note, Definition 1.37, `defn:least-supports`). (LS_k) is "least supports up to length k".
- A group that acts on a set R with one orbit is *primitive on R* if every invariant equivalence relation on R is equality or R × R.
- (PR) is: for every finite X ⊆ A, the group G_X is primitive on each orbit of G_X.
- (ST) is: for every subgroup H of G and all finite sets C, D ⊆ A, if G_C ≤ H and G_D ≤ H, then G_(C ∩ D) ≤ H.

A subgroup H with G_C ≤ H for a finite set C is an open subgroup in the topology of the note (`conv:topology`). (ST) is the condition of [BKL], Fact 9.2 and Theorem 9.3 (2).

### 1.2 The stabiliser form

**Lemma 1.2 (stabiliser form). PROVED.** A has (LS) if and only if A has (ST).

*Proof. The proof passes from a class of an equivalence relation to its setwise stabiliser, and back.*
*(ST) implies (LS).* Let O be an orbit of m-tuples, let ~ be an invariant equivalence relation on O, and let K be a class of ~. Let H be the group of all π in G with π(K) = K. By the definition, a finite set T supports K if and only if G_T ≤ H. Let c be a tuple in K, and let X be the set of its entries. The set X supports K (the note, Remark 1.38 (2), `rmk:supports`). Let Y be the intersection of all subsets of X that support K. There are finitely many such subsets. By (ST), the intersection of two of them supports K. So Y supports K. Let T be a finite set that supports K. By (ST), T ∩ X supports K. So Y ⊆ T ∩ X ⊆ T. Hence Y is the least support of K.
*(LS) implies (ST).* Let H, C, D be as in (ST). Let c be a tuple whose entries are the elements of C, each once, and let O be its orbit. For π, π' in G put π(c) ~ π'(c) if π^(-1) π' is in H. This is well defined, because G_C ≤ H: this is Step 1 of the proof of Lemma 4.8 of the note (`lem:support`), with C in place of S ∪ T and H in place of K. It is an invariant equivalence relation on O. Let K be the class of c. By Step 2 of that proof, π is in H if and only if π(K) = K. So a finite set T supports K if and only if G_T ≤ H. Hence C and D support K. Let Y be the least support of K. Then Y ⊆ C ∩ D, and G_(C ∩ D) ≤ G_Y ≤ H. ∎

### 1.3 The primitivity form

**Lemma 1.3 (primitivity form). PROVED.**
(1) If A has (LS), then A has (PR).
(2) If A has (H1) and (PR), then A has (LS).

*Proof. Part (1) applies (ST) to the stabiliser of a block. Part (2) is the induction of [BKL], Theorem 9.3, with primitivity in place of condition (1) there.*
(1) By Lemma 1.2, A has (ST). Let X be finite, let R be an orbit of G_X, and let ~ be a G_X-invariant equivalence relation on R that is not equality. Choose c ≠ c' in R with c ~ c', and let B be the class of c. Let H be the group of all π in G_X with π(B) = B. Let π be in G_(X ∪ {c}). Then π is in G_X, and π(B) is the class of π(c) = c. So π is in H. Hence G_(X ∪ {c}) ≤ H. The set B is also the class of c'. So G_(X ∪ {c'}) ≤ H in the same way. The intersection of X ∪ {c} and X ∪ {c'} is X. By (ST), G_X ≤ H. So every π in G_X maps B to B. Since R is one orbit of G_X, B = R. So ~ is R × R.
(2) We prove (ST) by induction on the number of elements of C ∪ D. Let H, C, D be as in (ST). If C ⊆ D or D ⊆ C, then C ∩ D is C or D, and the claim holds. Otherwise choose c in C \ D and d in D \ C, and let E = (C ∪ D) \ {c, d}. Then C ⊆ E ∪ {c} and D ⊆ E ∪ {d}. So G_(E ∪ {c}) ≤ G_C ≤ H and G_(E ∪ {d}) ≤ G_D ≤ H.
*Claim: G_E ≤ H.* Let H' = H ∩ G_E, and let R be the orbit of c under G_E. For π, π' in G_E put π(c) ~ π'(c) if π^(-1) π' is in H'. This is well defined, because G_(E ∪ {c}) ≤ H'. It is a G_E-invariant equivalence relation on R, and π(c) ~ c if and only if π is in H'. By (H1), some θ in G_(E ∪ {d}) has θ(c) ≠ c, because c is not in E ∪ {d}. This θ is in H'. So c ~ θ(c), and ~ is not equality. By (PR), ~ is R × R. So every π in G_E satisfies π(c) ~ c, that is, π is in H'. This proves the claim.
The set C ∪ E = (C ∪ D) \ {d} has fewer elements than C ∪ D, and G_C ≤ H, G_E ≤ H. By the induction hypothesis, G_(C ∩ E) ≤ H. Here C ∩ E = C \ {c}. The set (C \ {c}) ∪ D = (C ∪ D) \ {c} has fewer elements than C ∪ D. By the induction hypothesis, G_((C \ {c}) ∩ D) ≤ H. Here (C \ {c}) ∩ D = C ∩ D. So (ST) holds. By Lemma 1.2, A has (LS). ∎

**Remark 1.4 (other forms of the hypothesis).**
(a) **[BKL], Theorem 9.3. CITED; I checked the proof.** (ST) holds if and only if, for every finite E and all distinct c, d outside E, the orbit of c under G_E is the orbit of c under the group generated by G_(E ∪ {c}) and G_(E ∪ {d}). The orbit of c under this group is a block of G_E that contains c; under (H1) it has more than one point. So, under (H1), this condition for all d is primitivity of G_E on the orbit of c. This is the content of the proof of Lemma 1.3 (2). By Lemma 1.2, (LS) of the note is the property "the symmetry (A, G) admits least supports" of [BKL], Definition 4.11.
(b) **Open subgroups. PROVED.** Suppose that one relation of A is a linear order and that A has (H1). Then A has (LS) if and only if every subgroup H of G that contains G_X for a finite set X is equal to G_Y for some Y ⊆ X. *Proof.* Let A have (ST), and let G_X ≤ H. As in the proof of Lemma 1.2, there is a set Y ⊆ X with G_Y ≤ H that is contained in every finite set T with G_T ≤ H. Let π be in H. Then G_(π(Y)) = π G_Y π^(-1) ≤ H. So Y ⊆ π(Y), and Y = π(Y), since Y is finite. The map π preserves the order, so it fixes every point of Y. Hence H ≤ G_Y, and H = G_Y. Conversely, let G_C ≤ H and G_D ≤ H. Then H = G_Y for some Y ⊆ C. If some y in Y is not in D, then by (H1) some element of G_D moves y, and it is not in G_Y. So Y ⊆ C ∩ D, and G_(C ∩ D) ≤ G_Y = H. ∎
(c) **The form for one length. "Only if" PROVED; "if" CITED** ([05], Lemma 2.2; checked in [07], Section 2.1, and again in this run, Section 6.2; also [T], Lemma 5.1 and [GB], Lemma 8.2). Suppose that one relation of A is a linear order and that A has (H1). Let k ≥ 1. Then A has (LS_k) if and only if G_X is primitive on each orbit of G_X for every set X with at most k - 1 points. *Proof of "only if".* Let X, R, ~, c, c', B and H be as in the proof of Lemma 1.3 (1), with |X| ≤ k - 1. Let x be the tuple of the points of X in increasing order, and let O be the orbit of the tuple (x, c), of length |X| + 1 ≤ k. As in the proof of Lemma 1.2, the relation "π(x, c) ≈ π'(x, c) if π^(-1) π' is in H" is a well-defined invariant equivalence relation on O, because G_(X ∪ {c}) ≤ H. Its class K of (x, c) is supported by a finite set T if and only if G_T ≤ H. So X ∪ {c} and X ∪ {c'} support K. By (LS_k), K has a least support Y ⊆ X. So G_X ≤ H, and B = R. ∎ This direction needs neither the linear order nor (H1). So the computations of the note for the lengths 2 and 3 are tests of (PR) for sets X with at most 1 or 2 points.

### 1.4 Orbital graphs and twin pairs

**Definition 1.5.** Let X be finite, let R be an orbit of G_X, and let c ≠ d be points of R. Γ(c, d) is the graph on R in which u and v are adjacent if (u, v) or (v, u) lies in the orbit of (c, d) under G_X. So Γ(c, d) = Γ(d, c).

**Lemma 1.6 (orbital graphs; D. G. Higman). PROVED.** Let X be finite, and let R be an orbit of G_X. Then G_X is primitive on R if and only if Γ(c, d) is connected for all distinct c, d in R.

*Proof. The proof compares an invariant equivalence relation with the relation "joined by a path".* The relation "u and v are joined by a path of Γ(c, d)" is a G_X-invariant equivalence relation on R. It is not equality, since c and d are adjacent. If G_X is primitive on R, this relation is R × R, so Γ(c, d) is connected. Conversely, let ~ be a G_X-invariant equivalence relation on R that is not equality. Choose c ≠ d with c ~ d. Every edge of Γ(c, d) joins two equivalent points, since ~ is invariant and symmetric. If Γ(c, d) is connected, then ~ is R × R. ∎

A *twin pair over X* is defined in the note (Definition 3.34, `defn:twin-pair`): (z, z') is a twin pair over X if z is not in X, z' lies in the orbit of z under G_X and, for every finite set D that contains X ∪ {z}, some π in G fixes every point of D \ {z}, moves z, and has (z, π(z)) in the orbit of (z, z') under G_X. This condition makes sense without a linear order. If (z, z') is a twin pair over X and ρ is in G_X, then (ρ(z), ρ(z')) is a twin pair over X.

**Lemma 1.7 (twin pairs and blocks). PROVED.** Let X be finite, and let R be an orbit of G_X.
(1) Let (z, z') be a twin pair over X with z in R, and let ~ be a G_X-invariant equivalence relation on R that is not equality. Then z ~ z'.
(2) If A has (H1), then every point z of R has a twin pair (z, z') over X.
(3) Suppose that A has (H1). The following are equivalent: (i) G_X is primitive on R; (ii) Γ(z, z') is connected for one twin pair (z, z') over X with z in R; (iii) every two points x, y of R are joined by a *chain of twin pairs over X*: a sequence x = x_0, ..., x_n = y of points of R such that (x_(i-1), x_i) or (x_i, x_(i-1)) is a twin pair over X for every i.

*Proof. Part (1) moves z by an automorphism that fixes a point equivalent to z. Part (2) uses that there are finitely many orbits of pairs.*
(1) Since ~ is not equality and G_X has one orbit on R, there is a point y ≠ z in R with y ~ z. Let D = X ∪ {z, y}. By the definition, some π in G fixes every point of X ∪ {y}, has π(z) ≠ z, and has (z, π(z)) in the orbit of (z, z') under G_X. Then π is in G_X, and π(z) ~ π(y) = y ~ z. Choose ρ in G_X with ρ(z) = z and ρ(π(z)) = z'. Then z = ρ(z) ~ ρ(π(z)) = z'.
(2) Since A is countable, there are finite sets D_1 ⊆ D_2 ⊆ ... with union A that contain X ∪ {z}. By (H1), for every n some π_n in G fixes every point of D_n \ {z} and moves z. Each π_n is in G_X. The group G_X has finitely many orbits on pairs of points (the note, Lemma 3.3, `lem:finitely-many-orbits`; its proof does not use a linear order). So one orbit Δ of G_X contains (z, π_n(z)) for infinitely many n. Let (z, z') be in Δ. Every finite set D that contains X ∪ {z} is a subset of D_n for some n with (z, π_n(z)) in Δ. So (z, z') is a twin pair over X.
(3) (i) implies (ii) by (2) and Lemma 1.6. (ii) implies (iii): every edge of Γ(z, z') is a twin pair over X, in one of the two directions. (iii) implies (i): let ~ be a G_X-invariant equivalence relation on R that is not equality. By (1), the two points of every twin pair over X in R are equivalent. By (iii), ~ is R × R. ∎

Lemma 1.7 (3) with Lemma 1.3 is the criterion (L-a). Lemma 1.7 (1) and (3) give a direct proof of Lemma 2.3 of [05], without the minimality of cogs (this avoids nit N5 of [07]): the pairs that [05] calls twin pairs over X are twin pairs in the sense of the note, by [05], Lemma 2.1, and by Lemma 2.6 below.

**Corollary 1.8 (the base case of the main step). PROVED.** Let A be as in Chapter 3 of the note (one relation is a linear order), with (H1). Let S be finite, and let Q be an S-orbit of length 1. Then BLin_F(Q) = Cog_F(Q) if and only if G_S is primitive on Q. So A has (LS) if and only if BLin_F(Q) = Cog_F(Q) for every finite set S and every S-orbit Q of length 1.

*Proof. The proof identifies the cogs of Q with the differences of twin pairs.* For length 1, a pair (z, z') lies in a duo orbit of Q if and only if it is a twin pair over S with z in Q, and its cog is z - z' (`defn:twin-pair`, `defn:duo-orbit`). The space BLin_F(Q) is the space of the vectors whose coefficients sum to 0 (`eg:balanced`). It is spanned by the differences x - y of points of Q.
Let G_S be primitive on Q. By Lemma 1.7 (3), every two points x, y of Q are joined by a chain of twin pairs. So x - y is a sum of cogs and negatives of cogs. Hence BLin_F(Q) = Cog_F(Q).
Let G_S be not primitive on Q. By Lemma 1.7 (3), the relation "joined by a chain of twin pairs over S" is a G_S-invariant equivalence relation on Q with at least two classes. Let K be one class, and let f(v) be the sum of the coefficients v(x) with x in K. The function f is linear. It is 0 on every cog z - z', since z and z' are both in K or both outside K. For x in K and y outside K, the vector x - y is balanced and f(x - y) = 1. So BLin_F(Q) ≠ Cog_F(Q).
The last sentence follows from Lemma 1.3. ∎

**Remark 1.9 (consequences for the note).**
(a) Theorems 3.48, 3.53 and 3.67 of the note (`thm:permutation`, `thm:poset`, `thm:metric`) state BLin_F(Q) = Cog_F(Q) for every finite S and every S-orbit Q, for the four structures of Corollary 3.68 (`cor:four-structures`). With m = 1 and Corollary 1.8, these theorems imply that the four structures have (LS). So Remark 3.69 (4) ("we know no proof for lengths 2 and more") can be replaced. Sections 3.2, 3.6 and 3.7 give direct proofs that do not depend on these theorems.
(b) The hypothesis (LS) of Theorem 4.18 (`thm:ramsey-main`) is necessary for its conclusion, which speaks about every finite set S: if A has (H1) and BLin_F(Q) = Cog_F(Q) for every finite set S and every S-orbit Q of length 1, then A has (LS). So, for a structure with (H1) whose age is a Ramsey class, Theorem 4.18 and Corollary 1.8 together give an equivalence: A has (LS) if and only if BLin_F(Q) = Cog_F(Q) for all finite S and all S-orbits Q. This equivalence assumes that the proof of Theorem 4.18 is correct; nobody has checked it. For the conclusion of Corollary 4.20 (S empty), only (LS_1) is known to be necessary (the note, Corollary 3.27, `cor:degree-one`).

---

## 2. General lemmas

### 2.1 The copy lemma

**Lemma 2.1 (copy lemma). PROVED.** Let A be homogeneous (any arity; no linear order is needed). Let X ⊆ A be finite, and let z, z' be distinct points of A \ X. Suppose that, for every finite set D with X ∪ {z} ⊆ D, there is a finite structure B of the type of A (the note, Definition 3.30 (1), `defn:pair-types`) on the set D ∪ {p}, where p is a new point, with the following properties:
(c1) B|_D = A|_D;
(c2) the map ψ that fixes every point of D \ {z} and sends z to p is an isomorphism from B|_D to B|_((D \ {z}) ∪ {p});
(c3) the map that fixes every point of X ∪ {z} and sends p to z' is an isomorphism from B|_(X ∪ {z, p}) to A|_(X ∪ {z, z'});
(c4) B embeds into A.
Then (z, z') is a twin pair over X. Conversely, if (z, z') is a twin pair over X, then such a structure B exists for every D.

*Proof. The proof realises p in A by the extension property, and it extends two isomorphisms to automorphisms.* Let D be given, and let B be as above. By the note, Lemma 3.33 (1) (`lem:extension`), applied with Z = D and the identity map of D, some embedding h of B into A is the identity on D. Put q = h(p). Then q ∉ D, since h is injective. By (c2), the map that fixes D \ {z} and sends z to q is an isomorphism from A|_D to A|_((D \ {z}) ∪ {q}). By homogeneity it extends to some π in G. So π fixes every point of D \ {z}, and π(z) = q ≠ z. By (c3), the map that fixes X ∪ {z} and sends q to z' is an isomorphism from A|_(X ∪ {z, q}) to A|_(X ∪ {z, z'}). By homogeneity it extends to some ρ in G. Then ρ is in G_X and ρ(z, q) = (z, z'). So (z, π(z)) lies in the orbit of (z, z') under G_X. The map π is in G_X, since X ⊆ D \ {z}. So ρπ is in G_X, and ρπ(z) = z'. Hence z' lies in the orbit of z under G_X, and (z, z') is a twin pair over X.
Conversely, let (z, z') be a twin pair over X, and let D be given. Take π as in the definition. The point π(z) is not in D: it is not z, and it is not a point c of D \ {z}, since π(c) = c and π is injective. Let B be A|_(D ∪ {π(z)}), with π(z) in the role of p. Then (c1) and (c4) hold. (c2) holds, since π maps D onto (D \ {z}) ∪ {π(z)} and fixes D \ {z}. For (c3), take ρ in G_X with ρ(z, π(z)) = (z, z'). ∎

### 2.2 Properties of the group

**Lemma 2.2 (only the group matters). PROVED.** Let A and A' be homogeneous structures on the same set with Aut(A) = Aut(A'). Then A has (H1) if and only if A' has (H1), and A has (LS) if and only if A' has (LS).

*Proof.* (H1) and (ST) are statements about the subgroups G_X of the permutation group G. By Lemma 1.2, (LS) is equivalent to (ST). ∎

**Lemma 2.3 (the Ramsey property depends only on the group). PROVED, from [KPT], Theorem 4.8.** Let A and A' be structures as in the note (countable, homogeneous, finitely many relations, one of them a linear order) on the same set, with Aut(A) = Aut(A'). If the age of A is a Ramsey class, then the age of A' is a Ramsey class.

*Proof. The proof passes through extreme amenability.* The age of A is a Fraïssé order class with limit A in the sense of [KPT], Section 4 (as in the proof of Theorem 4.5 of the note, `thm:kpt`). By [KPT], Theorem 4.8, the age of A is a Ramsey class if and only if Aut(A) is extremely amenable. The same holds for A'. The topology of Aut(A) (`conv:topology` (1)) depends only on the permutation group. So the claim follows. The Ramsey property of [KPT] is the property of Definition 2.25 of the note (`defn:ramsey-class`), as the proof of Theorem 4.5 of the note explains. ∎

### 2.3 Free amalgamation with a generic order: (L-b)

**Setting 2.4a (HEX, Section 1.1).** L is a finite relational language. The relations may have any arity, and relation tuples may have repeated entries. Let B_1, B_2 be finite L-structures that induce the same structure on B_0 = B_1 ∩ B_2. Their *free amalgam* is the L-structure on B_1 ∪ B_2 whose relation tuples are exactly the relation tuples of B_1 and the relation tuples of B_2. A class K of finite L-structures, closed under isomorphism and substructures, has *free amalgamation* if it contains the free amalgam of any two of its members that induce the same structure on their intersection. K^< is the class of all expansions of members of K by a linear order <. A is a countably infinite homogeneous structure in the language L ∪ {<} whose age is K^<, for a class K with free amalgamation. Two distinct points u, v of an L-structure are *unrelated* if no relation tuple of L contains both u and v.

This is the setting of HEX (I read HEX, Section 1.1). It contains Ord (L empty), the random ordered graph, the random K_n-free ordered graph, the random ordered hypergraphs of type L_0 and the random 𝒜-free ordered hypergraphs ([KPT], Section 6 (B)). Indeed, the free amalgam of two graphs (or hypergraphs of type L_0) is a graph (a hypergraph of type L_0); and a clique, or more generally an irreducible substructure, of a free amalgam lies in one of the two parts, since two points from different new parts are unrelated. The definition of a free amalgamation class in [EHN], Section 1.4, Definition 1.1, is the same (it also asks for the joint embedding property, which is the free amalgam over the empty set).

**Theorem 2.4 (free amalgamation gives least supports). PROVED.** In Setting 2.4a, A has (H1). For every finite set X, any two distinct points of one orbit of G_X are joined by a chain of at most two twin pairs over X. So A has (LS).

*Proof. The proof doubles a point by a free amalgam (Step 1), joins two points through a free copy (Step 2), and applies Lemmas 1.7 and 1.3.* Every finite substructure of A has its L-reduct in K, since the age of A is K^<.

*Step 1: unrelated points of one orbit form a twin pair.* Let X be finite, and let z ≠ z' be unrelated points of one orbit of G_X. We check the hypothesis of Lemma 2.1. Let D ⊇ X ∪ {z} be finite, put D_0 = D \ {z}, and let ψ be the map that fixes D_0 and sends z to a new point p. Let B be the following structure on D ∪ {p}. Its relation tuples of L are the tuples of A|_D and their images under ψ. So the L-reduct of B is the free amalgam of A|_D and of its copy ψ(A|_D) over D_0. Its order is the order of A on D, with p directly above z if z < z' and directly below z if z' < z; so c < p if and only if c < z, for every c in D_0.
(c1) A tuple ψ(t) with t in A|_D lies in D only if it does not contain p, that is, only if t lies in D_0; then ψ(t) = t. So B|_D = A|_D.
(c2) A tuple of A|_D that lies in D_0 ∪ {p} lies in D_0, and it is its own image under ψ. So the tuples of B inside D_0 ∪ {p} are exactly the images ψ(t). The map ψ preserves the order, since p and z have the same position relative to D_0.
(c3) Let φ fix X ∪ {z} and send p to z'. The tuples of B inside X ∪ {z, p} are the tuples of A inside X ∪ {z}, and the images ψ(t) of the tuples t of A inside X ∪ {z}; no tuple contains both z and p. Now φψ fixes X and sends z to z'. This map is an isomorphism from A|_(X ∪ {z}) to A|_(X ∪ {z'}), since z' is in the orbit of z under G_X. The tuples of A inside X ∪ {z, z'} are the tuples inside X ∪ {z} and the tuples inside X ∪ {z'}, since z and z' are unrelated. So φ preserves the relations of L. It preserves the order: for x in X, x < p if and only if x < z if and only if x < z'; and z < p if and only if z < z'.
(c4) The L-reduct of B is a free amalgam of two members of K that agree on D_0. So it is in K, and B is in K^<. So B embeds into A.
By Lemma 2.1, (z, z') is a twin pair over X.

*Step 2: a free copy.* Let X be finite, let y be a point outside X, let O be the orbit of y under G_X, and let F ⊆ O be finite and not empty. Let B' be the structure on X ∪ F ∪ {p}, with p new, whose L-reduct is the free amalgam of A|_(X ∪ F) and of a copy of A|_(X ∪ {y}) on X ∪ {p} (by the map that fixes X and sends y to p) over X. Its order is the order of A on X ∪ F, with p directly above the greatest point of F. Then p lies in the cut of X that contains y, since all points of F have the same cut of X. So B' is in K^<. By the note, Lemma 3.33 (1), some embedding of B' into A is the identity on X ∪ F. The image of p, again denoted p, is not in X ∪ F. The map that fixes X and sends y to p is an isomorphism, so p is in O by homogeneity. The point p is unrelated to every point of F, by the definition of the free amalgam.

*Step 3: conclusion.* (H1): let S be finite and a ∉ S. If the orbit O of a under G_S were finite, Step 2 with X = S and F = O would give a point of O outside O, which is absurd. So O is infinite. Chains: let X be finite, and let y ≠ y' be points of one orbit O of G_X. Step 2 with F = {y, y'} gives a point p in O, outside X ∪ {y, y'}, unrelated to y and to y'. By Step 1, (y, p) and (p, y') are twin pairs over X. If y and y' are unrelated, then (y, y') is already a twin pair over X. By Lemma 1.7 (3), G_X is primitive on O. So A has (PR), and by Lemma 1.3 (2), A has (LS). ∎

The proof does not use the Ramsey property. It also works without the order, with K in place of K^<.

### 2.4 Binary structures determined by triples: (L-c)

In this section A is *binary*, that is, every relation has arity 1 or 2. Types of pairs and 1-types are as in the note, Definition 3.30 (2). A is *determined by triples* as in Definition 3.30 (4). By the note, Lemma 3.32 (`lem:binary`), a bijection between finite sets of points is an isomorphism if and only if it preserves the 1-types and the types of pairs. A linear order is not needed in Sections 2.4 and 2.6, except where they say so. We write τ(u, v) for the type of the pair (u, v) of distinct points, and t^(-1) for the type of the reversed pair.

**Definition 2.5 (twin type; [05], Section 2).** Let u ≠ v be points of A with the same 1-type, and let t be the type of (u, v). The type t is a *twin type* if every finite structure Y of the type of A on three points x, u', v' with the following three properties embeds into A: (i) the pair (u', v') has the type t; (ii) the map that fixes x and sends u' to v' is an isomorphism from Y|_{x, u'} to Y|_{x, v'}; (iii) Y|_{x, u'} embeds into A.

If one relation is a linear order, then by (ii), x lies below both u' and v', or above both, in the order of Y. So this is the definition of [05], Section 2 (there, x < u < v or u < v < x). Condition (ii) is symmetric in u' and v'. So the type of (u, v) is a twin type if and only if the type of (v, u) is a twin type.

**Lemma 2.6 (twin pairs in binary structures). PROVED.** Let A be binary and determined by triples. Let X be finite, and let z ≠ z' be points of one orbit of G_X.
(1) If the type of (z, z') is a twin type, then (z, z') is a twin pair over X.
(2) If A has (H1) and (z, z') is a twin pair over X, then the type of (z, z') is a twin type.

*Proof. Part (1) checks the copy lemma on triples. Part (2) reads a triple off a twin pair.*
(1) Let t be the type of (z, z'), and let D ⊇ X ∪ {z} be finite. Let B be the structure on D ∪ {p}, p new, with: B|_D = A|_D; p has the 1-type of z; for c in D \ {z}, the pair (p, c) has the type of (z, c); the pair (z, p) has the type t. Since A is binary, these data define B. (If a linear order is among the relations, this puts p directly above or directly below z, as t says.) (c1) holds. (c2): the map ψ preserves the 1-types and the types of pairs, by the construction; so it is an isomorphism by Lemma 3.32. (c3): the map φ that fixes X ∪ {z} and sends p to z' preserves the types of pairs: for x in X, the type of (p, x) is the type of (z, x), which is the type of (z', x), since z' is in the orbit of z under G_X; the pair (z, p) has the type t of (z, z'); and the 1-types agree. (c4): A is determined by triples, so it suffices that every substructure of B with at most three points embeds into A. A substructure that does not contain p is a substructure of A|_D. A substructure that contains p but not z is mapped by ψ^(-1) onto a substructure of A|_D. The structure on {z, p} has the type t. Let c be in D \ {z}. The structure on {c, z, p} satisfies (i), (ii) and (iii) of Definition 2.5, with x = c, u' = z and v' = p. So it embeds into A, since t is a twin type. By Lemma 2.1, (z, z') is a twin pair over X.
(2) Let t be the type of (z, z'), and let Y on {x, u', v'} be as in Definition 2.5. By (iii), Y|_{x, u'} embeds into A. The point u' has the 1-type of z. By the note, Lemma 3.33 (2), there is an embedding of Y|_{x, u'} into A that sends u' to z and x to a point c outside X ∪ {z}. Let D = X ∪ {z, c}. Since (z, z') is a twin pair over X, some π in G fixes X ∪ {c}, and q = π(z) ≠ z satisfies: (z, q) lies in the orbit of (z, z') under G_X. So (z, q) has the type t. The pair (c, q) = π(c, z) has the type of (c, z). So the map x ↦ c, u' ↦ z, v' ↦ q preserves the 1-types and the types of pairs, by (i) and (ii). By Lemma 3.32, it is an embedding of Y into A. ∎

**Corollary 2.7 (chains of twin types). PROVED.** Let A be binary, determined by triples, with (H1). Then A has (LS) if and only if, for every finite set X and all distinct points y, y' of one orbit of G_X, there are points y = y_0, y_1, ..., y_n = y' of this orbit such that the type of (y_(i-1), y_i) is a twin type for every i. In particular, if the type of every pair of distinct points with the same 1-type is a twin type, then any two distinct points of one orbit of G_X form a twin pair over X, and A has (LS).

*Proof.* By Lemma 2.6 and the symmetry of twin types, for two distinct points of one orbit of G_X the following are equivalent: the pair has a twin type; the pair is a twin pair over X; the reversed pair is a twin pair over X. So the sequences of the statement are the chains of twin pairs over X. The claim follows from Lemma 1.7 (3) and Lemma 1.3. ∎

**Lemma 2.8 (conditions on pairs and strict orders). PROVED.** Let A be binary. Let 𝒪 be a set of relations of A that are irreflexive on A. Suppose that a finite structure Y of the type of A embeds into A if and only if (a) every substructure of Y with at most two points embeds into A, and (b) every relation in 𝒪 is transitive on Y. Then A is determined by triples, and the type of every pair of distinct points with the same 1-type is a twin type. So, if A has (H1), then any two distinct points of one orbit of G_X form a twin pair over X, for every finite X, and A has (LS).

*Proof. Conditions on pairs hold trivially; transitivity is checked as in [05], Section 3.2.* Conditions (a) and (b) speak about at most three points, so A is determined by triples. Let t be a type as in Definition 2.5, and let Y on {x, u', v'} satisfy (i), (ii), (iii). (a) holds: the structure on {x, u'} embeds by (iii); the structure on {x, v'} is isomorphic to it by (ii); the structure on {u', v'} has the type t; and the structures on one point are substructures of these. (b): let R be in 𝒪. The relation R is asymmetric on A, since it is irreflexive and transitive there; by (a), R is irreflexive and asymmetric on Y. Let R(p, q) and R(q, r) hold with p, q, r in Y. If two of p, q, r are equal, these two facts contradict irreflexivity or asymmetry. So let {p, q, r} = {x, u', v'}. If q = x, then {p, r} = {u', v'}, and by (ii), R(p, x) implies R(r, x); with R(x, r) this contradicts asymmetry. If q = u', then {p, r} = {x, v'}: if p = x, then R(x, u') gives R(x, v') by (ii); if r = x, then R(u', x) gives R(v', x) by (ii). The case q = v' is the same. So R is transitive on Y, and Y embeds into A. The last sentence follows from Corollary 2.7. ∎

The structures of the following list satisfy the hypothesis of Lemma 2.8, with 𝒪 the set of their linear orders and partial orders; all other axioms of their ages are conditions on pairs: Ord; the universal homogeneous permutation; the random ordered graph; the generic ordered tournament (antisymmetry and totality of E are conditions on pairs); the generic partial order with a linear extension (P ⊆ < is a condition on pairs); PL, PG, 2P, GL, L3 of [05] (the axioms are listed in [05], Section 3.2, and in Section 3.8 below).

### 2.5 Coloured sets with a free order

**Setting 2.9 ([07], Setting 1.1).** A is homogeneous. Its relations are a linear order < and relations D_λ, for λ in a finite set Λ of *colours*; each D_λ is symmetric and irreflexive, and every pair of distinct points lies in exactly one D_λ. We write c(x, y) = c(y, x) for the colour of {x, y}. There is a set 𝒯 of multisets of three colours (the *allowed triangles*) such that the age of A consists of all finite structures of this kind, with any linear order, whose 3-point substructures have their multisets of colours in 𝒯. Every colour occurs in A. So A is binary and determined by triples, all points have one 1-type, and the order is free. By Lemma 3.32 and homogeneity, two points y, y' outside a finite set X lie in one orbit of G_X if and only if c(y, s) = c(y', s) and (y < s if and only if y' < s), for every s in X.

A colour e is a *twin colour* if {e, c, c} is in 𝒯 for every colour c. For a colour σ, let I(σ) be the set of colours c with {c, c, σ} in 𝒯. The set of *reducible colours* is the smallest set ℛ of colours with: (r1) every twin colour is in ℛ; (r2) if σ is a colour, τ is a twin colour, ρ is in ℛ, {σ, τ, ρ} is in 𝒯 and I(σ) ⊆ I(ρ), then σ is in ℛ.

**Proposition 2.10 (reduction criterion). PROVED.** In Setting 2.9, suppose that A has (H1) and that every colour is reducible. Then, for every finite X, any two distinct points of one orbit of G_X are joined by a chain of twin pairs over X. So A has (LS).

*Proof. The proof replaces the colour of a pair by a smaller one through a new point, by induction on the step at which the colour enters ℛ.* Let ℛ_0 be the set of twin colours, and let ℛ_(k+1) be ℛ_k together with the colours σ for which (r2) holds with some ρ in ℛ_k. Then ℛ is the union of the sets ℛ_k. We show by induction on k: if y ≠ y' lie in one orbit O of G_X and c(y, y') is in ℛ_k, then y and y' are joined by a chain of at most k + 1 twin pairs over X.
*k = 0.* Let e = c(y, y') be a twin colour. A structure Y as in Definition 2.5 for the type of (y, y') has the colours c(x, u') = c(x, v') = c, by (ii), and c(u', v') = e. Its multiset {c, c, e} is in 𝒯, and its order is a linear order, since x lies below both u' and v' or above both. So Y embeds into A, and the type of (y, y') is a twin type. By Lemma 2.6 (1), (y, y') is a twin pair over X.
*k ≥ 1.* Let σ = c(y, y') be in ℛ_k. If σ is in ℛ_(k-1), the induction hypothesis gives a chain of at most k twin pairs. Otherwise, let τ, ρ be as in (r2), with ρ in ℛ_(k-1). Let Y be the structure on X ∪ {y, y', w}, w new, with: the structure of A on X ∪ {y, y'}; c(w, s) = c(y, s) for s in X; c(y, w) = τ; c(w, y') = ρ; and w directly above y in the order. We check its triangles that contain w. For s, s' in X, the triangle {w, s, s'} has the colours of {y, s, s'}. For s in X, the triangle {w, s, y} is {c, c, τ} with c = c(y, s); it is allowed, since τ is a twin colour. The triangle {w, s, y'} is {c, c, ρ}, since c(y', s) = c(y, s) = c. The triangle {y, y', s} of A is {σ, c, c}. So c is in I(σ) ⊆ I(ρ), and {c, c, ρ} is allowed. The triangle {w, y, y'} is {τ, ρ, σ}, which is in 𝒯. So Y is in the age of A. By Lemma 3.33 (1), some point w of A, outside X ∪ {y, y'}, realises Y over X ∪ {y, y'}. Then w is in O, since it has the colours and the cut of y over X. By the case k = 0, (y, w) is a twin pair over X. By the induction hypothesis, w and y' are joined by a chain of at most k twin pairs over X. This proves the claim. By Lemma 1.7 (3) and Lemma 1.3, A has (LS). ∎

**Proposition 2.11 (a generic order keeps least supports). PROVED.** Let A be a structure as in the note with linear order <, and let A_0 be its reduct without <. Suppose that A_0 is homogeneous, that the age of A is the class of all linear orderings of the members of the age of A_0, and that A_0 has (H1) and (LS). Then A has (H1) and (LS).

*Proof. The proof moves a chain of A_0 into one cut of X, and combines the two copy structures of Lemma 2.1.* (H1): by Theorem 1.28 of the note (`thm:no-algebraicity-strong-amalgamation`), the age of A_0 has strong amalgamation. Strong amalgams of the reducts and of the orders (the note, proof of Lemma 1.36, `lem:poset-extension`, "the linear order") can be taken on the same set. So the age of A has strong amalgamation, and A has (H1). Let X be finite, and let y ≠ y' lie in one orbit of G_X. They lie in one orbit of Aut(A_0/X), which contains Aut(A/X). By Lemma 1.7 (3) for A_0, there is a chain y = y_0, ..., y_n = y' of twin pairs of A_0 over X. Let Y be the structure A_0 on X ∪ {y_0, ..., y_n}, with the order of A on X ∪ {y, y'} and with the other points y_i placed in the cut of X that contains y. By Lemma 3.33 (1), Y embeds into A over X ∪ {y, y'}; let w_i be the image of y_i. Each pair (w_(i-1), w_i) or (w_i, w_(i-1)) is a twin pair of A_0 over X, since this depends only on the structure of A_0 on X and the pair (homogeneity of A_0). All w_i have the cut of y over X. Let (z, z') be such a pair, and let D ⊇ X ∪ {z} be finite. By the converse part of Lemma 2.1 for A_0, there is a structure B_0 on D ∪ {p} with (c1) to (c4) for A_0. Give D ∪ {p} the order of A on D, with p directly above z if z < z', and directly below z otherwise. The result B satisfies (c1) to (c4) for A: the reduct of B is B_0, and the order is preserved by the maps of (c2) and (c3), because z and z' have the same cut of X. By Lemma 2.1, (z, z') is a twin pair of A over X. By Lemma 1.7 (3) and Lemma 1.3, A has (LS). ∎

### 2.6 An exact criterion for binary structures determined by triples

In this section A is binary and determined by triples. For a 1-type ε, Π_ε is the set of the types τ(u, v) of the pairs of distinct points u, v of A that both have the 1-type ε. Let X be finite, and let y ∉ X. The *profile* of y over X is the set P(y, X) = {τ(y, x) : x in X}.

Let q be the type of a pair whose first point has the 1-type ε, and let t, t_1, t_2, t_3 be in Π_ε. Y(t; q) is the finite structure on three points u, v, x with τ(u, v) = t and τ(u, x) = τ(v, x) = q. Y(t_1, t_2, t_3) is the finite structure on three points u, v, w with τ(u, v) = t_1, τ(v, w) = t_2 and τ(u, w) = t_3. (Since A is binary, the 1-types and the types of pairs define these structures.) For a set P of such types q, let

  Orb(P) = { t in Π_ε : Y(t; q) embeds into A for every q in P }.

So Orb(∅) = Π_ε, and Orb(P) is the intersection of the sets Orb({q}), q in P. A set C ⊆ Orb(P) is *closed in Orb(P)* if (i) t in C implies t^(-1) in C, and (ii) if t_1, t_2 are in C, t_3 is in Orb(P) and Y(t_1, t_2, t_3) embeds into A, then t_3 is in C. Intersections of closed sets are closed. The *closure* of a set is the smallest closed set that contains it. The set Orb(P) itself is closed, since Y(t^(-1); q) is Y(t; q) with u and v exchanged.

**Theorem 2.12 (exact criterion). PROVED.** Let A be binary and determined by triples. Let X be finite, let y ∉ X have the 1-type ε, let R be the orbit of y under G_X, and let P = P(y, X).
(1) The types of the pairs of distinct points of R are exactly the elements of Orb(P). Two such pairs lie in one orbit of G_X if and only if they have the same type.
(2) For C ⊆ Orb(P), let u ~_C v hold if u = v or τ(u, v) is in C (u, v in R). The map C ↦ ~_C is a bijection from the sets that are closed in Orb(P) onto the G_X-invariant equivalence relations on R.
(3) G_X is primitive on R if and only if ∅ and Orb(P) are the only closed sets in Orb(P), if and only if, for every t in Orb(P), the closure of {t, t^(-1)} is Orb(P).

*Proof. The proof realises configurations of copies of y over X by the extension property, and it identifies orbits of pairs with types by Lemma 3.32.*
*Step 1: the types in R.* Let u ≠ v be in R, and let x be in X. Since u and v lie in the orbit of y under G_X, τ(u, x) = τ(y, x) = τ(v, x). So A|_{u, v, x} is isomorphic to Y(τ(u, v); τ(y, x)), and τ(u, v) is in Orb(P). Conversely, let t be in Orb(P). Let Z be the finite structure on X ∪ {u, v}, with u, v new, such that Z|_X = A|_X, u and v have the 1-type ε, τ(u, x) = τ(v, x) = τ(y, x) for every x in X, and τ(u, v) = t. Every substructure of Z with at most three points embeds into A: a substructure inside X ∪ {u} is a copy of a substructure of A|_(X ∪ {y}), by the map that sends u to y; the same holds for X ∪ {v}; the structure on {u, v} has the type t; and the structure on {u, v, x} is Y(t; τ(y, x)), which embeds since t is in Orb(P). Since A is determined by triples, Z embeds into A. By Lemma 3.33 (1), some embedding h of Z into A is the identity on X. By Lemma 3.32 and homogeneity, the map that fixes X and sends y to h(u) extends to an element of G_X. So h(u) is in R. In the same way h(v) is in R. Also τ(h(u), h(v)) = t.
*Step 2: the orbits of pairs.* Let (u, v) and (u', v') be pairs of distinct points of R with τ(u, v) = τ(u', v'). The map that fixes X and sends u to u' and v to v' preserves the 1-types and the types of all pairs, since τ(u, x) = τ(y, x) = τ(u', x) and τ(v, x) = τ(v', x) for x in X. By Lemma 3.32 and homogeneity, it extends to an element of G_X. The converse is clear.
*Step 3: the closed sets.* Let ~ be a G_X-invariant equivalence relation on R, and let C be the set of the types τ(u, v) with u ~ v and u ≠ v. By Step 2, for u ≠ v we have u ~ v if and only if τ(u, v) is in C. So ~ is ~_C, and C ⊆ Orb(P) by Step 1. The set C satisfies (i), since ~ is symmetric. For (ii), let t_1, t_2 be in C and t_3 in Orb(P), such that Y(t_1, t_2, t_3) embeds into A. Let Z' be the structure on X ∪ {u, v, w}, with u, v, w new, in which u, v, w have the 1-type ε and the types τ(y, x) to every x in X, and τ(u, v) = t_1, τ(v, w) = t_2, τ(u, w) = t_3. Its substructures with at most three points are copies of substructures of A|_(X ∪ {y}), structures Y(t_i; τ(y, x)) with t_i in Orb(P), or Y(t_1, t_2, t_3). So, as in Step 1, R contains points u, v, w with these types. Then u ~ v ~ w, so u ~ w, and t_3 = τ(u, w) is in C, since u ≠ w. So C is closed.
Conversely, let C be closed in Orb(P). The relation ~_C is reflexive, it is symmetric by (i), and it is G_X-invariant, since the elements of G_X preserve types. It is transitive: let u ~_C v ~_C w. If two of u, v, w are equal, then u ~_C w. Otherwise τ(u, v) and τ(v, w) are in C, τ(u, w) is in Orb(P) by Step 1, and A|_{u, v, w} is isomorphic to Y(τ(u, v), τ(v, w), τ(u, w)); by (ii), τ(u, w) is in C. By Step 1, every element of Orb(P) is the type of a pair of R; so different closed sets give different relations. This proves (2).
*Step 4: primitivity.* The relation ~_∅ is equality, and ~_(Orb(P)) is R × R, by Step 1. So (2) gives the first equivalence of (3). For the second, let C be closed with C ≠ ∅ and C ≠ Orb(P), and let t be in C; then the closure of {t, t^(-1)} lies in C. Conversely, a closure of {t, t^(-1)} that is not Orb(P) is a closed set other than ∅ and Orb(P). ∎

Theorem 2.12 does not use (H1). It says that the action of G_X on the orbit of y depends only on the profile P(y, X), not on X.

**Corollary 2.13 (a finite test for least supports). PROVED.** Let A be binary, determined by triples, with (H1). Call a set P of types *realisable for ε* if P = P(y, X) for some finite set X and some y ∉ X with the 1-type ε.
(1) A has (LS) if and only if, for every 1-type ε and every set P that is realisable for ε, the only closed sets in Orb(P) are ∅ and Orb(P).
(2) Let N be the number of types of pairs of distinct points of A. If A has (LS_(N+1)), then A has (LS).

*Proof. Part (1) combines Theorem 2.12 with Lemma 1.3; part (2) realises every profile with at most N points.* (1) The orbits of the groups G_X are the sets R of Theorem 2.12, and their profiles are the realisable sets. By Theorem 2.12 (3), (PR) holds if and only if the condition of (1) holds. By Lemma 1.3, under (H1), (PR) is equivalent to (LS). (2) Let P = P(y, X) be realisable. For every type q in P choose one point x_q in X with τ(y, x_q) = q, and let X' be the set of these points. Then P(y, X') = P, and X' has at most N points. By Remark 1.4 (c), "only if" (which needs neither a linear order nor (H1)), (LS_(N+1)) implies that G_(X') is primitive on the orbit of y. By Theorem 2.12 (3), the only closed sets in Orb(P) are ∅ and Orb(P). By (1), A has (LS). ∎

Corollary 2.13 (1) is a finite computation: there are finitely many sets P, and each set Orb(P) is computed from the 3-point structures of the age. The program of Section 7 tests the stronger condition for **all** sets P of types (realisable or not), with one 1-type. If this stronger condition holds, then A has (LS). If it fails for some set, the program searches for a realisable set with the same Orb(P) (a finite search over the structures on y and one point for each type of P). Lemma 2.8 and Proposition 2.10 are sufficient conditions for the hypothesis of Corollary 2.13 (1). Twin types are the elements of Orb(Π_ε) (the case P = Π_ε, with one 1-type).

### 2.7 Superpositions

**Lemma 2.14 (superpositions of strong amalgamation classes). PROVED.** Let C_1 and C_2 be classes of finite structures in disjoint finite relational languages σ_1 and σ_2. Suppose that each C_i is closed under isomorphism and under substructures, and that it has the following property (SA): for all members B_1, B_2 of the class that induce the same structure on B_1 ∩ B_2, some member of the class on the set B_1 ∪ B_2 induces B_1 and B_2. Let C_1 ∧ C_2 be the class of all finite structures in the language σ_1 ∪ σ_2 whose σ_1-reduct is in C_1 and whose σ_2-reduct is in C_2.
(1) C_1 ∧ C_2 is closed under isomorphism and under substructures, and it has (SA).
(2) Every homogeneous structure A whose age is C_1 ∧ C_2 has no algebraicity.

*Proof. The proof amalgamates the two reducts on the same set.* (1) The closure properties are clear. Let B_1 and B_2 be in C_1 ∧ C_2 and induce the same structure on B_1 ∩ B_2. Their σ_1-reducts are members of C_1 that induce the same structure on B_1 ∩ B_2. By (SA) for C_1, some member of C_1 on B_1 ∪ B_2 induces both σ_1-reducts. In the same way, some member of C_2 on B_1 ∪ B_2 induces both σ_2-reducts. Together they form a structure on B_1 ∪ B_2 whose reducts are in C_1 and C_2. So it is in C_1 ∧ C_2, and it induces B_1 and B_2. (2) By (1), condition (SA) of Lemma 3.45 of the note (`lem:amalgamation-class`) holds for A. By that lemma, A has no algebraicity. ∎

The classes used below have (SA): finite linear orders and finite linearly extended partial orders (the note, proof of Lemma 1.36, `lem:poset-extension`: the amalgam is built on the set D = T_1 ∪ N, which is the union), finite graphs and finite K_n-free graphs (the free amalgam), and the finite ordered graphs (the superposition of graphs and linear orders, by (1)).

---

## 3. The structures

For each structure: the Ramsey property, (H1), and (LS). "Lemma 1.7 and Lemma 1.3" below always means: chains of twin pairs over every finite X give (PR), and (H1) with (PR) gives (LS). "Exact test" means Corollary 2.13 with the program of Section 7.

### 3.1 Ord

- **Ramsey. PROVED in the note** (Example 2.26 (1), `eg:ramsey-class`, from the theorem of Ramsey). Also [KPT], Theorem 6.5 (Pestov) with Theorem 4.8.
- **(H1). CITED** (the note, Example 1.27, `eg:no-algebraicity`).
- **(LS). PROVED** by Theorem 2.4 with L empty (K is the class of finite sets, and the free amalgam is the union), and by Lemma 2.8 with 𝒪 = {<}: any two distinct points of one orbit of G_X form a twin pair over X. **CITED** as well: [BKL], Corollary 9.5 ("The total order symmetry admits least supports"); I read its proof; with Lemma 1.2 and Remark 1.4 (a) this is (LS) of the note. Exact test: passes (Section 7).
- **Two more entries of Table 1.1.** The rationals (Q, <, <) and the reversed rationals (Q, <, >) have the automorphism group of Ord. By Lemmas 2.2 and 2.3, their ages are Ramsey classes, and they have (H1) and (LS) (PROVED). [BF13], Section 3, states the Ramsey property of these two classes as a "Fact" (from the theorem of Ramsey); I read it in `scratchpad/refs/bf/bf.txt`.

### 3.2 The universal homogeneous permutation (A; <, <_2)

- **Ramsey. CITED:** [BF13], Theorem 5.4 ("The class of all permutations is a Ramsey class."). I read the statement in `scratchpad/refs/bf/bf.txt` (arXiv:1103.5686v2, page 8); there a permutation is a set with two linear orders (Section 3), and the Ramsey property colours embeddings (Section 2), which for ordered structures is the property of `defn:ramsey-class`. Also [B], Corollary 1.4 (1). The note cites [BF13], Theorem 5.4, in Remark 3.69 (2).
- **(H1). CITED** (the note, Lemma 3.47 (1), `lem:permutation-facts`).
- **(LS). PROVED.** The age consists of all finite sets with two linear orders. So Lemma 2.8 applies with 𝒪 = {<, <_2}: any two distinct points of one orbit of G_X form a twin pair over X. The same fact is the note, Lemma 3.47 (4). Lemma 1.7 and Lemma 1.3 give (LS). Remark 1.9 (a) gives a second proof. Exact test: passes. COMPUTED up to length 3 (the note, `rmk:experiment-results` (1)).

### 3.3 The random ordered graph and the random K_n-free ordered graph

- **Ramsey. CITED:** [KPT], Theorem 6.2 (random ordered graph) and Theorem 6.3 (random K_n-free ordered graph), each with [KPT], Theorem 4.8 (extreme amenability of the automorphism group is equivalent to the Ramsey property of the age). Before Theorem 6.2 (pages 29 and 30), [KPT] states that Nešetřil and Rödl proved the Ramsey property of these classes. I read these places in `scratchpad/dl/kpt/kpt.txt`.
- **(H1). PROVED** by Theorem 2.4. Finite graphs and finite K_n-free graphs form classes with free amalgamation (Setting 2.4a).
- **(LS). PROVED** by Theorem 2.4: chains of at most two twin pairs; for non-adjacent points one twin pair. For the random ordered graph, Lemma 2.8 gives a second proof (every pair of distinct points of one orbit of G_X is a twin pair). For n = 3, Proposition 2.10 gives a third proof: with the colours E (edge) and N (non-edge), N is the only twin colour, I(E) = {N} ⊆ I(N), and {E, N, N} is allowed. Exact test: passes for the random ordered graph and for n = 3 (for n >= 4 the age is not determined by triples). COMPUTED up to length 2 (the note, `rmk:experiment-results` (1)).

### 3.4 Free amalgamation classes with a generic order (HEX)

- **Ramsey. CITED:** [EHN], Theorem 1.2 ("Nešetřil–Rödl Theorem for free amalgamation classes. Let L be a relational language and K be a free amalgamation class of relational L-structures. Then K⃗ is a Ramsey class."), where K⃗ is the class of all orderings of members of K. [EHN] defines free amalgamation classes in Section 1.4, Definition 1.1 (no relation tuple meets both new parts; tuples are tuples of vertices, so repeated entries are allowed), and Ramsey classes with copies in Section 1.1; these are Setting 2.4a and the property of `defn:ramsey-class`. I read the statements and definitions in `scratchpad/dl/ehn/ehn.txt`; I did not read the proof. HEX, Section 3, cites the same theorem. For the hypergraphs of type L_0 (symmetric irreflexive relations of arity at least 2), [KPT], Theorems 6.9 and 6.11 with Theorem 4.8, give the same.
- **(H1). PROVED** (Theorem 2.4).
- **(LS). PROVED** (Theorem 2.4). COMPUTED up to length 2 for the random ordered hypergraph with one ternary relation (the note, `rmk:experiment-results` (1)).

### 3.5 The generic ordered tournament (A; E, <)

- **Ramsey. PROVED** from cited results. By the note, Remark 2.23 (`rmk:ordered-tournament`), there is a relation E' such that (A; E', <) is isomorphic to the random ordered graph, is homogeneous, and has the same automorphism group as (A; E, <). The age of the random ordered graph is a Ramsey class (Section 3.3). By Lemma 2.3, the age of (A; E, <) is a Ramsey class. [JLNW], Section 2, item 2, states the same and attributes it to Abramson–Harrington and Nešetřil–Rödl.
- **(H1) and (LS). PROVED.** By Section 3.3, (A; E', <) has (H1) and (LS). By Lemma 2.2, (A; E, <) has them. Lemma 2.8 gives a second proof: the age consists of the finite tournaments with a linear order; antisymmetry and totality of E are conditions on pairs, and 𝒪 = {<}. Exact test: passes. COMPUTED up to length 2 (the note, `rmk:experiment-results` (1)).

### 3.6 The generic partial order with a linear extension (A; ⊏, <)

- **Ramsey. CITED from secondary sources only:** [JLNW], Section 2, item 8 (the class of finite partial orders with a linear extension; attributed to Paoli, Trotter and Walker [PTW84], "based on unpublished results of Nešetřil–Rödl"), read in `scratchpad/dl/jlnw/jlnw.txt`; and [B], page 2 (list of known Ramsey classes: "the class of all finite partially ordered sets with a linear extension (see [12])", where [12] is Nešetřil, *Ramsey classes and homogeneous structures*, 2005), read in arXiv:1204.3258v2. The primary sources are NOT VERIFIED; the note says the same in a source comment of Remark 3.69 (2).
- **(H1). CITED** (the note, Lemma 1.36, `lem:poset-extension`, with Theorem 1.28).
- **(LS). PROVED.** The age consists of the finite structures in which ⊏ is irreflexive and transitive, < is a linear order, and ⊏ ⊆ < (the note, proof of Lemma 3.50 (2), `lem:poset-facts`). So Lemma 2.8 applies with 𝒪 = {⊏, <}. The same fact is the note, Lemma 3.50 (4). Remark 1.9 (a) gives a second proof. Exact test: passes. COMPUTED up to length 2 (the note, `rmk:experiment-results` (1)).

### 3.7 The ordered metric spaces

*Notation.* In this report M_δ is the structure of all ordered metric spaces with distances in {1, ..., δ} (all linear orders), as in [05], where M_5 occurs. [07] calls it U_δ; I avoid this name, since U_n of the note (Definition 3.54, `defn:metric`) means something else. So M_4 = U = U_∞ of the note, and M_1 has the automorphism group of Ord.

**(a) U and U_n of the note (distances 1, 2, 3, 4; no clique with n points, that is, no n points at pairwise distance 1), n in {3, 4, ...}.**
- **Ramsey. CITED:** for U, [NVT], Chapter 2, Theorem 13, with T = {1, 2, 3, ...} and S = {1, 2, 3, 4}; I read it in the saved copy (`scratchpad/agents/e1/dl-nvt/nvt.txt`, page 48: "Let T ⊂ ]0, +∞[ be closed under sums and S be an initial segment of T. Then M^<_S has the Ramsey property"; M^<_S is the class of all finite ordered metric spaces with distances in S). For U_3, [ABH], Theorem 4.19 with (δ, K_1, K_2, C_0, C_1) = (4, 2, 4, 14, 13); for U_n with n ≥ 4, [ABH], Theorem 5.3 with (4, 1, 4, 14, 13) and the clique with n points as a Henson constraint. These places and parameters were checked in [E1c], Section 5. The note gives them in Remark 3.69 (2).
- **(H1). CITED** (the note, Lemma 3.58 (1), `lem:metric-facts`).
- **(LS). PROVED.** Let X be finite, and let x ≠ y lie in one orbit of G_X. The proof of the note, Lemma 3.63 (`lem:metric-degree-one`), gives a point z of this orbit with d(z, x) = d(z, y) = 2 (it realises the clique-free Katětov function with f(s) = d(x, s) for s in X and f(x) = f(y) = 2, in the cut of x). By the note, Lemma 3.62 (1) (`lem:metric-twins`), (x, z) and (y, z) are twin pairs over X. So x and y are joined by a chain of two twin pairs (one, if d(x, y) = 2). Lemma 1.7 and Lemma 1.3 give (LS). Remark 1.9 (a) gives a second proof. For U and U_3 (both are determined by triples, since a clique with 3 points is the triangle (1, 1, 1)), Proposition 2.10 gives a third proof, and the exact test passes. COMPUTED up to length 2 for U ([E1], Section 6.1).

**(b) M_δ, δ ≥ 1.**
- **Ramsey. CITED:** [NVT], Chapter 2, Theorem 13, with T = {1, 2, 3, ...} and S = {1, ..., δ} (the place quoted in (a)). The text after the theorem says that in particular the classes M^<_(ω ∩ ]0, m]) are Ramsey for every m > 0. [05], Section 3.1, quotes the same place.
- **(H1). PROVED.** The proof of the note, Lemma 3.58 (1), works with 4 replaced by δ: the amalgam by shortest paths through the common part, capped at δ, satisfies the triangle inequality (the four cases of that proof use only that every distance is at most the cap), and a linear order on the union extends the two orders. There is no clique condition. So the age has (SA), and Lemma 3.45 of the note gives (H1). ([05], Section 3.1, and [07], Section 2.2, say the same.)
- **(LS). PROVED** by Proposition 2.10. Here Λ = {1, ..., δ}, and 𝒯 is the set of metric triples. A colour e is a twin colour if and only if e ≤ 2c for every c ≥ 1, that is, e ≤ 2 (or e = 1 if δ = 1). For a colour σ, I(σ) is the set of the c with σ ≤ 2c. Let 3 ≤ σ ≤ δ. Take τ = 2 and ρ = σ - 2: the triple (σ, 2, σ - 2) is metric, and I(σ) ⊆ I(σ - 2). By induction on σ, every colour is reducible. So two points of one orbit of G_X at distance D are joined by a chain of at most ⌈D/2⌉ twin pairs over X. This is the argument of [05], Section 3.1 (checked in [07], Section 2.2), in the form of Proposition 2.10. Exact test: passes for 1 ≤ δ ≤ 16 (Section 7).

### 3.8 PL, PG, 2P, GL, L3 of [05]

*Ages* ([05], Section 3.2). PL: a strict partial order P, a linear order < that extends P, and a linear order L. PG: P and < as in PL, and a graph E. 2P: strict partial orders P_1, P_2 and linear orders <, L, with P_1 ⊆ < and P_2 ⊆ L. GL: a graph E and two linear orders <, L. L3: three linear orders.
- **Ramsey. CITED** from [B], which I read in arXiv:1204.3258v2 (this run; [05] read the published version): Corollary 1.4 (3) ("the class of all finite posets with a linear extension and an additional arbitrary linear order", PL), Corollary 1.4 (4) ("all finite sets carrying two posets, a linear extension of the first, and a linear extension of the second poset", 2P), Corollary 1.4 (2) ("all finite sets carrying n linear orders", L3 for n = 3), Corollary 1.8 (C_1 ∧ C_2 is Ramsey for C_1 in {T⃗, G⃗, F⃗_n, P⃗, C⃗, V⃗} and C_2 in {T, G, F_n}; with C_1 = P⃗, the linearly extended posets, and C_2 = G, the graphs, this is PG), and Theorem 1.3 (C_1 ∧ C_2 is Ramsey if C_1, C_2 are strong amalgamation classes with the Ramsey property in disjoint finite languages; with C_1 the ordered graphs, Ramsey by [KPT], Theorem 6.2, and C_2 the linear orders, this is GL). [B] colours embeddings; for ordered structures this is the property of `defn:ramsey-class`. For PL, PG and 2P, [B] derives the statement from the Ramsey property of P⃗, which it takes from Nešetřil 2005 (Section 3.6). So these three entries rest on the same NOT VERIFIED primary source as row 6.
- **(H1). PROVED** by Lemma 2.14: PL = P⃗ ∧ LO, PG = P⃗ ∧ G, 2P = P⃗ ∧ P⃗' (in the languages {P_1, <} and {P_2, L}), GL = G⃗ ∧ LO, L3 = LO ∧ LO ∧ LO. [05], Section 3.2, gives the same argument.
- **(LS). PROVED** by Lemma 2.8. The ages are given by conditions on pairs (irreflexivity, totality of the linear orders, symmetry of E, the inclusions P ⊆ <, P_1 ⊆ <, P_2 ⊆ L) and the transitivity of the strict orders P, P_1, P_2, <, L and of the further linear orders. So any two distinct points of one orbit of G_X form a twin pair over X. This is also the claim of [05], Section 3.2, "(H2) for every length", with a proof that uses the minimality of cogs (via [05], Lemma 2.3). Exact test: passes for all five (all types are twin types). COMPUTED up to length 2 for PL, PG, GL, L3 ([05], Section 7.1).

### 3.9 PK of [06]: a partial order with a linear extension and a triangle-free graph

The age of PK consists of the finite structures (Y; ⊏, E, <) in which ⊏ is a strict partial order, < is a linear order that extends ⊏, and E is a graph with no triangle. PK is binary and determined by triples.
- **Ramsey. CITED:** [B], Corollary 1.8, with C_1 = P⃗ (the linearly extended posets) and C_2 = F_3 (the K_3-free graphs). I read it in arXiv:1204.3258v2. [06], Section 3.2, did not read [B]. As in Section 3.8, this rests on the Ramsey property of P⃗ (row 6).
- **(H1). PROVED** by Lemma 2.14: PK = P⃗ ∧ F_3.
- **(LS). PROVED.** *Twin types.* The type of a pair with no edge is a twin type. Let Y on {x, u', v'} be as in Definition 2.5, with no edge between u' and v'. As in the proof of Lemma 2.8, ⊏ and < are transitive on Y, and the conditions on pairs hold. A triangle of E in Y would need the edge u'v'. So Y is in the age. *Chains* ([06], Proposition 3.8, Step 2). Let X be finite, and let y ≠ y' lie in one orbit of G_X. If y and y' are not adjacent, (y, y') is a twin pair over X by Lemma 2.6 (1). Let y and y' be adjacent. Let B be the structure on X ∪ {y, y', p}, p new, where p lies directly above y in <; for a in X, a ⊏ p if and only if a ⊏ y, and p ⊏ a if and only if y ⊏ a; p is incomparable with y and y'; p is adjacent exactly to the neighbours of y in X. Then ⊏ is transitive on B: a chain through p with both other points in X is a chain through y with p in place of y; and a chain with a in X between p and y, or between p and y', would give a ⊏ y and y ⊏ a (for y', use that y' has the relations of y to a). The order < extends ⊏, since no point of B lies between y and p. There is no triangle, since the neighbours of p are neighbours of y in X, and they are pairwise not adjacent. So B is in the age, and some point p of A realises it over X ∪ {y, y'}. The point p is in the orbit of y under G_X. The pairs (y, p) and (p, y') have no edge. By Lemma 2.6 (1), they are twin pairs over X. Lemma 1.7 and Lemma 1.3 give (LS). Exact test: passes; the twin types are exactly the types without an edge, and the points adjacent to a fixed point form an orbit whose pairs have no edge. COMPUTED up to length 2 ([06], Section 6.1).

### 3.10 M_3^c of [05]: distances 1, 2, 3, no triangles (2, 3, 3) and (3, 3, 3)

- **Ramsey. CITED:** [ABH], Theorem 4.19 ("For every choice of admissible primitive parameters δ, K_1, K_2, C_0 and C_1, the class of free orderings of A^δ_(K_1,K_2,C_0,C_1) is Ramsey and has the expansion property"), with (δ, K_1, K_2, C_0, C_1) = (3, 1, 3, 8, 9). I read it in the saved copy `scratchpad/agents/e1/dl-mhg/mhg.txt` and checked the parameters. Definition 1.6 there forbids exactly the even perimeter 8, that is (2, 3, 3), and the odd perimeter 9, that is (3, 3, 3); no other metric triangle with sides at most 3 is forbidden. Acceptable (Definition 3.1): 1 ≤ 1 ≤ 3 ≤ 6, 7 ≤ 8, 9 ≤ 11, C_0 even, C_1 odd. Case (III) of Theorem 3.2: C = 8 > 2δ + K_1 = 7, K_1 + 2K_2 = 7 ≥ 5, 3K_2 = 9 ≥ 6, K_1 + 2K_2 ≠ 5, C' = C + 1. Primitive (Definition 4.1): (3, 3, 1) is permitted and C_0, C_1 ≥ 8. Table 1 there lists this class as "No 5-anticycle".
- **(H1). CITED** ([05], Section 3.3, strong amalgamation by the rule "distance 1 if some common point is at distance 3 from both, else 2"; checked in [07], Section 2.2). I checked the three cases (i), (ii), (iii) again; (iii) needs the wording of nit N3 of [07].
- **(LS). PROVED** by Proposition 2.10. Λ = {1, 2, 3}; 𝒯 is the set of metric triples other than (2, 3, 3) and (3, 3, 3). The twin colours: 1 is one, since (1, 1, 1), (1, 2, 2) and (1, 3, 3) are allowed; 2 and 3 are not, since (2, 3, 3) is forbidden and (3, 1, 1) is not metric. I(1) = {1, 2, 3}; I(2) = {1, 2}, since (3, 3, 2) is forbidden; I(3) = {2}, since (1, 1, 3) is not metric and (3, 3, 3) is forbidden. The colour 2 is reducible with τ = ρ = 1: (2, 1, 1) is allowed and I(2) ⊆ I(1). The colour 3 is reducible with τ = 1 and ρ = 2: (3, 1, 2) is allowed and I(3) ⊆ I(2). This is the argument of [05], Section 3.3 (checked in [07], Section 2.2). Exact test: passes; Orb({1}) = {1, 2}, Orb({2}) = {1, 2, 3}, Orb({3}) = {1} (colours, both orientations). COMPUTED up to length 2 ([05], Section 7.1).

### 3.11 Cherlin's primitive metric classes with free orders (an extension)

[07] considers the classes A^δ_(K_1,K_2,C_0,C_1) of [ABH], Definition 1.6, with admissible primitive parameters (Theorem 3.2 and Definition 4.1 there), no Henson constraints, and all linear orders. For δ ≤ 14 there are 1992 distinct classes (as sets of allowed triangles); the program of Section 7 finds the same number.
- **Ramsey. CITED:** [ABH], Theorem 4.19 (quoted in Section 3.10).
- **(H1). CITED:** [ABH], text before Definition 4.1: the primitive parameters are "exactly the parameters where the class A^δ_(K_1,K_2,C_0,C_1) has strong amalgamation and contains at least one triangle with odd perimeter". With free orders, Lemma 2.14 (with C_2 the linear orders) gives (H1). I did not check the claim of [ABH] by hand; for δ ≤ 4 the one-point amalgamation test of Section 7 (Run 5) confirms strong amalgamation of every primitive class (COMPUTED).
- **(LS). COMPUTED** (exact, all lengths) for δ ≤ 14: all 1992 classes pass the test of Corollary 2.13 (Section 7). OPEN for δ ≥ 15. These are Setting 2.9 structures, so Corollary 2.13 applies.

---

## 4. The counterexamples without the Ramsey hypothesis

The structures A_1, A_2, A_3 of [R] are counterexamples to Conjecture 2.13 of the note (`conj:local-coefficients`) for d = 2: A_1 and A_2 for every field, A_3 for every field of characteristic 2 ([R], Theorems 5.3, 6.6, 7.3; three independent checks). Their ages are not Ramsey classes (the note, Example 2.26 (2) for A_1, and Remark 2.28 (1)). [R] proves (H1) and (LS) up to length 2 (Lemmas 5.2, 6.4, 7.2).

**Proposition 4.1. PROVED.** A_1, A_2 and A_3 have (LS) up to every length. In each of them, any two distinct points of one orbit of G_X form a twin pair over X, for every finite X.

*Proof. The proof checks the copy lemma: a copy of z is placed directly next to z.* Let X be finite, let z ≠ z' lie in one orbit of G_X, and let D ⊇ X ∪ {z} be finite. In each case we define a structure B on D ∪ {p} with (c1) to (c4) of Lemma 2.1. In all three cases, p is directly above z in < if z < z', and directly below z otherwise. Then the map ψ of (c2) preserves <, since p and z have the same position relative to D \ {z}. The map φ of (c3) preserves <, since x < p, x < z and x < z' are equivalent for x in X (z and z' have the same cut of X), and z < p holds if and only if z < z' holds.
*A_1 = (A; C, <)*, C a generic circular order and < an independent generic linear order ([R], Section 5). Choose a linear order L on D with C|_D = C_L in which z is the least point (rotate any such order). If C(x, z, z') holds for the points x of X (or if X is empty), let L' be L with p directly above z; otherwise let L' be L with p as the greatest point. Put C on D ∪ {p} equal to C_(L'). Then C restricted to D is C_L, which is (c1). For a, b in D \ {z}, the points z and p are neighbours in the circular order C_(L'), so C(a, b, z) holds if and only if C(a, b, p) holds; this gives (c2). The truth value of C(x, z, z') does not depend on x in X: for x, x' in X, the points z and z' lie on the same side of the chord {x, x'}, since C(x, x', z) holds if and only if C(x, x', z') holds; so they appear in the same order seen from x and from x'. If p is directly above z in L', then z, p, x is the order of these points in L', and C(x, z, p) holds. If p is the greatest point of L', then the order is z, x, p, and C(x, z, p) fails. So, with the choice of L', the map φ preserves C on the triples (x, z, p). On the triples (x, x', p) it preserves C, since C(x, x', p) holds if and only if C(x, x', z) holds, by (c2), and z' has the type of z over X. This gives (c3). B is a set with a circular order and a linear order, so it is in the age ([R], Lemma 5.1). This gives (c4).
*A_2 = (A; E, <)*, E a local order and < an independent generic linear order ([R], Section 6). A_2 is binary. Its age K_2 consists of the finite structures (Y, E, <) in which < is a linear order and (Y, E) is a tournament with a *presentation* (L, c): a linear order L on Y and a map c from Y to {0, 1} such that (u, w) is in E if and only if either c(u) = c(w) and u L w, or c(u) ≠ c(w) and w L u ([R], Section 6). Let (L, c) be a presentation of the tournament of A|_D. Extend it to D ∪ {p} by c(p) = c(z), and by putting p directly above z in L if (z, z') is in E, and directly below z otherwise. Let E on D ∪ {p} be the tournament of this presentation. For a in D \ {z}, the points z and p have the same colour and the same position relative to a in L. So (a, p) is in E if and only if (a, z) is in E, and (p, a) is in E if and only if (z, a) is in E. Also (z, p) is in E if and only if z L p, that is, if and only if (z, z') is in E. So ψ and φ preserve the types of pairs, and B is in K_2. By Lemma 3.32 of the note, (c1) to (c4) hold.
*A_3 = (A; R, <)*, R a generic two-graph (every 4-set contains an even number of triples of R) and < an independent generic linear order ([R], Section 7). For x, x' in X, the 4-set {x, x', z, z'} contains R(x, x', z) and R(x, x', z'), which agree; so R(x, z, z') and R(x', z, z') agree. Put R(a, b, p) = R(a, b, z) for a, b in D \ {z}, and R(a, z, p) = R(x, z, z') for all a in D \ {z}, with x in X (or false, if X is empty). A 4-set of D ∪ {p} that contains p but not z is a copy of a 4-set of A. A 4-set {a, b, z, p} contains R(a, b, z) and R(a, b, p), which agree, and R(a, z, p) and R(b, z, p), which agree; so it contains an even number of triples. So B is a two-graph with a linear order, and it is in the age K_3 ([R], Section 7). (c1) and (c2) hold by the construction. (c3) holds, since R(x, z, p) = R(x, z, z') and R(x, x', p) = R(x, x', z) = R(x, x', z') for x, x' in X.
By Lemma 2.1, (z, z') is a twin pair over X in each case. With (H1) ([R], Lemmas 5.2, 6.4, 7.2), Lemma 1.7 and Lemma 1.3 give (LS). ∎

**Consequences.**
1. A_1, A_2 (every field) and A_3 (characteristic 2) have (H1) and (LS), and the conclusion of Corollary 4.20 fails for them for d = 2. So Theorem 4.18 and Corollary 4.20 are false without the Ramsey hypothesis, even with (LS) for every length. Any correct proof of them must use the Ramsey property. The proof in Chapter 4 uses it in Step 2 (twin rules, Lemma 4.13, `lem:twin-rule-exists`) and Step 4 (Lemma 4.6, `lem:fixed-classes`). Example 4.7 (`eg:fixed-classes-fails`) shows that Step 4 fails for A_1.
2. By the criterion of the note (Theorem 3.25, `thm:criterion`, with Corollary 3.27), each of A_1, A_2 has an orbit Q of increasing pairs with BLin_F(Q) ≠ Cog_F(Q). So a test of the proof of Chapter 4 on A_1 must find a step that uses the Ramsey property and fails there.
3. [G], Section 5.1, states that (LS) for all lengths does not exclude A_1, on the basis of a computation of (LS_3) for A_1 ([G], Section 10.6). Proposition 4.1 proves this statement.
4. A_4 (the separation relation of A_1, with the linear order) does not have (LS_3): all increasing triples form one orbit, and "the circular order has the same value" is an invariant equivalence relation with two classes on it, which is not J-equality (CITED, [G], Proposition 5.4 (e); I checked this short proof). It is outside the hypotheses of Corollary 4.20.

---

## 5. Consequences for the note

1. **Remark 4.21 (3) (`rmk:ramsey-main`).** It says: "For the other structures of `tab:list` and of `chap:proofs`, this note proves least supports up to length 1 only (cf. `rmk:four-structures`). To apply `cor:ramsey-main` to one of them, one must prove that it has least supports." The entries of Table 1.1 with a linear order among their relations are: `row:ord`; the rationals (Q, <, <) and (Q, <, >); `row:blocks-reversed`, `row:reversed-blocks`, `row:permutation`; `row:ordered-graph`, `row:ordered-henson`, `row:ordered-equivalence`, `row:ordered-hypergraph`, the random 𝒜-free ordered hypergraph, `row:ordered-tournament`, `row:poset-extension`. The three entries `row:blocks-reversed`, `row:reversed-blocks` and `row:ordered-equivalence` do not have least supports up to length 1 (the note, Example 1.41 (2) and Remark 2.18). For all other entries, and for U and U_n of Chapter 3, this report proves (H1) and (LS) up to every length, and it proves or cites that the age is a Ramsey class (Section 3). So, if Chapter 4 is correct, Corollary 4.20 applies to all of them, for every d and every field. (For `row:poset-extension`, the Ramsey citation rests on secondary sources; Section 3.6.) Proposed replacement for item (3):

```latex
  \item By \cref{eg:ramsey-main}, \cref{cor:ramsey-main} gives
    \cite[Theorem~8.14]{YBK26} again for $\Ord$. The file
    \texttt{proof/\allowbreak 09-least-supports.md} of the repository
    of this note proves that the following structures have least
    supports: the entries of \cref{tab:list} that have a linear order
    among their relations, except
    entries~\ref{row:blocks-reversed}, \ref{row:reversed-blocks}
    and~\ref{row:ordered-equivalence}; and the structures $\Uord_n$ of
    \cref{chap:proofs}, for every
    $n \in \{3, 4, \dots\} \cup \{\infty\}$. The proofs show that
    every two points of one $S$-orbit of length~$1$ are joined by a
    chain of twin pairs over~$S$. These structures have no
    algebraicity, and their ages are Ramsey classes
    (cf.\ \cref{rmk:experiment,rmk:four-structures} and
    \cite[Theorem~6.11]{KPT05}). So
    \cref{cor:ramsey-main} applies to them. For
    entry~\ref{row:poset-extension}, the Ramsey property rests on
    \cite[Section~2, item~8]{JLNW14}; we have not read the original
    proof. The three excluded entries do not have least supports up
    to length~$1$ (cf.\ \cref{eg:least-supports,rmk:counterexample-general}).
```

   The random 𝒜-free ordered hypergraph is Ramsey by [KPT], Theorem 6.11; Remark 2.21 of the note (`rmk:experiment`) cites Theorems 6.2, 6.3, 6.5 and 6.9 of [KPT] only. This is why the replacement cites Theorem 6.11 separately.
2. **Remark 3.69 (4) (`rmk:four-structures`).** "We know no proof for lengths 2 and more" can be replaced by Remark 1.9 (a) (a consequence of Theorems 3.48, 3.53, 3.67) or by Sections 3.2, 3.6 and 3.7 (direct proofs). Proposed replacement for the last two sentences of item (4):

```latex
    For $\Uord_n$, this test for length~$2$ did not finish (same
    file, Section~6.7). In fact, the four structures have least
    supports for every length. Indeed, by
    \cref{thm:permutation,thm:poset,thm:metric} for $m = 1$, the
    group $\Aut(\A/S)$ is primitive on every $S$-orbit of length~$1$,
    for every finite set $S$; and under no algebraicity this implies
    least supports for every length (file
    \texttt{proof/\allowbreak 09-least-supports.md}, Lemma~1.3 and
    Corollary~1.8).
```

3. **Remark 2.24 (`rmk:conj-false`).** A_1 has least supports up to every length, not only up to length 2 (Proposition 4.1). Possible replacement of "and it has least supports up to length $2$": "and it has least supports (file \texttt{proof/\allowbreak 09-least-supports.md}, Proposition~4.1)".
4. **New structures in the scope of Corollary 4.20.** If Chapter 4 is correct, Corollary 4.20 gives W = Ŵ for every d for M_δ (every δ), PL, PG, 2P, GL, L3, PK, M_3^c and the Cherlin classes of Section 3.11 with δ ≤ 14. Before, the conclusion was known for these structures for d ≤ 2 ([05], Theorems 5.7, 5.10; [06], Proposition 3.8; [07], Theorems 4.2, 5.1, Corollary 6.2). For every d it was known only for M_1 (the group of Ord), for M_2 (the group of the random ordered graph, since every triangle with sides in {1, 2} is metric) and for M_4 = U (the note, Theorem 3.67). For the HEX structures, the hexagon paper claims that the cogs span all balanced vectors in every degree (HEX, Section 1.2); with Proposition 3.24 of the note (`prop:reconstruction`) this gives the conclusion, and Corollary 4.20 would give a second proof.
5. **A simplification for Chapter 4.** By Lemma 1.2, the hypothesis "least supports" of Lemma 4.8 (`lem:support`) can be replaced by (ST). Then the proof of Lemma 4.8 is short. Let z_1, ..., z_k be the points of T, and let C_j = (S ∪ T) \ {z_1, ..., z_j}. If G_(C_(j-1)) ≤ K, then G_(h(C_(j-1))) = h G_(C_(j-1)) h^(-1) ≤ K for the element h of K that moves z_j and fixes the other points of S ∪ T; and C_(j-1) ∩ h(C_(j-1)) = C_j, since h fixes C_j and h(z_j) is not in S ∪ T. By (ST), G_(C_j) ≤ K. After k steps, G_S ≤ K. I checked this argument; it is correct. The note would then need Lemma 1.2 (or its direction "(LS) implies (ST)", which is Steps 1 and 2 of the present proof of Lemma 4.8), so the gain is small.

---

## 6. Checks and limits

### 6.1 The check of Section 1 by the second run

Section 1 comes from the first run. The second run checked every proof line by line and found no mathematical error. It made three changes. (1) Remark 1.4 (c) proves the direction "only if" and cites [05], Lemma 2.2, for "if". (2) Remark 1.9 (b) says that the equivalence assumes Theorem 4.18, and that only (LS_1) is known to be necessary for the conclusion of Corollary 4.20. (3) The definition of twin pairs in Section 1.4 states z ∉ X, as the note does.

### 6.2 The check of the whole draft by the third run

I read every proof of Sections 1, 2 (Lemmas 2.1 to 2.8, Propositions 2.10, 2.11), 3 and 4 of the second-run draft, as a referee, and I found no mathematical error. Points that I checked with care:
- Lemma 1.2: the case m = 0 (the class is {()} and every set supports it) and C = ∅ (then H = G) need no special treatment.
- Lemma 1.3 (2): C ∪ E = (C ∪ D) \ {d} and C ∩ E = C \ {c} use c ∈ C \ D and d ∈ D \ C; the induction is for one fixed H.
- Remark 1.4 (a): a block containing c corresponds to a subgroup between G_(E ∪ {c}) and G_E; if a non-trivial block B contains c, then G_(E ∪ {d}) stabilises B for every d in B \ {c}. So the condition of [BKL], Theorem 9.3 (1), for all d, is primitivity, under (H1).
- Lemma 1.7 (2): the point z' lies in the orbit of z under G_X, since (z, z') = g(z, π_n(z)) with g, π_n in G_X.
- Lemma 2.1 (c2), (c3): the maps of the statement are h∘ψ and φ∘h^(-1) restricted to the right sets.
- Theorem 2.4: in (c3), every tuple of B inside X ∪ {z, p} is a tuple of A|_D without p or an image ψ(t) without z, also with repeated entries; a tuple with both z and p is not in B, and its image contains z and z', which are unrelated.
- Lemma 2.6 (1): the order of B is the order of D with p inserted next to z; (c4) uses that z and p have the same 1-type, as Definition 2.5 needs.
- Lemma 2.8: (a) for the 2-point substructures gives totality and antisymmetry of the linear orders.
- Proposition 2.10, case k = 0: the order of Y is linear because of (ii).
- Proposition 2.11: the w_i are in the orbit of y under G_X, since they have the A_0-type of y over X and the cut of y.
- Section 3.9: I checked every chain of ⊏ through p, including p ⊏ a ⊏ y' and y' ⊏ a ⊏ p.
- Proposition 4.1: for A_1, the points z and p are cyclic neighbours in C_(L') in both cases (p directly above z, or p greatest and z least); for A_2, the presentation of D ∪ {p} gives (z, p) in E if and only if z L p; for A_3, the 4-sets {a, b, z, p} have two pairs of equal values.
- [05], Lemma 2.2 (Step 1: if a_K ⊆ b and b_K ⊆ a, then a = b, since both are increasing; Step 2: O(c') is one orbit of G_(c'); Step 3: E' is well defined because all extensions of c' are E-equivalent), [05], Lemma 2.1 (the relations of b''_i to later points b''_j and the order are preserved), and [05], Lemma 2.3 (correct with nit N5 of [07]; Lemma 1.7 avoids it).
- [05], Sections 3.1 to 3.4: the claims "(H2) for every length" for M_5, M_3^c, PL, PG, 2P, GL, L3 are correct. They follow from (H1), chains of twin pairs ([05], Lemma 2.1 for m = 1) and [05], Lemmas 2.2, 2.3. The same claims follow from Lemma 1.7 and Lemma 1.3 here, and the exact test confirms them.
- The Ramsey citations: I read [KPT], Theorems 4.8, 6.2, 6.3, 6.5, 6.9, 6.11; [EHN], Theorem 1.2 and Definition 1.1; [JLNW], Section 2, items 2 and 8; [BF13], Theorem 5.4 and the "Fact" of Section 3; [B], Theorem 1.3, Corollaries 1.4 and 1.8, and the list on page 2; [NVT], Chapter 2, Theorem 13; [ABH], Definitions 1.6, 3.1, 4.1, Theorem 3.2, Table 1, Theorem 4.19; [BKL], Fact 9.2, Theorem 9.3, Corollary 9.5.

### 6.3 Nits and corrections of the second-run draft

- N1. The draft cites "Corollary 4.15" and "Theorem 4.14". In the cleaned Chapter 4 these are Corollary 4.20 and Theorem 4.18; Lemma `lem:support` is Lemma 4.8. Corrected everywhere.
- N2. The draft writes U_δ for the spaces with distances 1 to δ, and U_n for the spaces of the note with no n-clique. Then "U_3" has two meanings (Section 3.7 (a) uses U_3 of the note). Corrected: M_δ.
- N3. Theorem 2.4, Step 2, puts p "directly above the greatest point of F", so F must not be empty. All uses have F non-empty. Corrected: "finite and not empty".
- N4. Proposition 2.10, case k ≥ 1, chooses τ, ρ "as in (r2), with ρ in ℛ_(k-1)", which exists only if σ is not in ℛ_(k-1). Corrected: the case σ in ℛ_(k-1) uses the induction hypothesis.
- N5. Sections 3.2, 3.8, 3.9 said that [BF13] and [B] were not read in this report, and Sections 3.7 (b) and 3.10 took [NVT] and [ABH] from [05]. I have read the cited statements now (Section 6.2). For PL, PG, 2P and PK, the Ramsey property in [B] rests on the Ramsey property of P⃗, which [B] cites from Nešetřil 2005; the draft did not say this.
- N6. (H1) for PL, PG, 2P, GL, L3, PK and M_δ was marked CITED. It is now PROVED (Lemma 2.14; the proof of `lem:metric-facts` (1) with 4 replaced by δ).
- N7. Section 3.4 gave page numbers of the PDF of [EHN] ("page 7", "page 3"). I give the places as Section 1.4, Definition 1.1, and Section 1.1. This is not an error.

### 6.4 What I did not check

- The proofs of the cited Ramsey theorems. The Ramsey property of P⃗ (row 6, and through it PL, PG, 2P, PK) at the primary source.
- The claim of [ABH] that primitive parameters give strong amalgamation (row 9), except by computation for δ ≤ 4.
- Lemmas of the note that I use as stated: `lem:extension`, `lem:binary`, `lem:finitely-many-orbits`, `lem:amalgamation-class`, `lem:permutation-facts`, `lem:poset-extension`, `lem:poset-facts`, `lem:metric-facts`, `lem:metric-twins` (1), `rmk:ordered-tournament`, `thm:no-algebraicity-strong-amalgamation`. I read the proofs of `lem:metric-facts` (1), `lem:metric-twins` (1), `lem:metric-degree-one`, `lem:extension`, `lem:binary` and `lem:amalgamation-class` (first part) again; they are correct.
- The proof of Chapter 4 of the note. This report only checks its hypotheses. Section 4 shows that the Ramsey hypothesis cannot be removed from its statement.

---

## 7. Computations

The program is `experiments/local-coefficients/examples/ls_binary.rs` (new; standard library only; it does not use the crate). It implements Corollary 2.13 for binary structures with irreflexive relations (one 1-type) whose ages are determined by triples. For a structure it lists the types of pairs and the allowed 3-point structures, computes the sets Orb({q}), the family of all their intersections (the sets Orb(P) for all sets P of types), and for every member S the closure of {t, t^(-1)} in S for every t in S. If a member fails, it searches a realisable profile with this Orb(P). Build: `cargo build --release --example ls_binary` in `experiments/local-coefficients`.

**Run 1** (`./target/release/examples/ls_binary all`, 0.1 s): 16 structures with expected answer "yes" and 3 negative controls with expected answer "no".

```
ord                            types  2  family    1  twin types [+< -<]  least supports: YES (all lengths)
permutation                    types  4  family    1  ...  least supports: YES (all lengths)
ordered-graph                  types  4  family    1  ...  least supports: YES (all lengths)
ordered-K3-free                types  4  family    2  twin types [+< -<]  least supports: YES (all lengths)
ordered-tournament             types  4  family    1  ...  least supports: YES (all lengths)
poset-extension                types  4  family    1  ...  least supports: YES (all lengths)
PL                             types  8  family    1  ...  least supports: YES (all lengths)
PG                             types  8  family    1  ...  least supports: YES (all lengths)
2P                             types 16  family    1  ...  least supports: YES (all lengths)
GL                             types  8  family    1  ...  least supports: YES (all lengths)
L3                             types  8  family    1  ...  least supports: YES (all lengths)
PK                             types  8  family    2  twin types [+< -< +<,+P -<,-P]  least supports: YES (all lengths)
U=M_4                          types  8  family    2  twin types [1+ 1- 2+ 2-]  least supports: YES (all lengths)
U_3(note)                      types  8  family    2  twin types [2+ 2-]  least supports: YES (all lengths)
M_3^c                          types  6  family    3  twin types [1+ 1-]  least supports: YES (all lengths)
M_5                            types 10  family    3  twin types [1+ 1- 2+ 2-]  least supports: YES (all lengths)
ordered-equivalence(n=omega)   types  4  family    2  twin types [+<,=E -<,=E]  least supports: NO
    witness: profile P = [], Orb(P) = [+< -< +<,=E -<,=E], closure of +<,=E = [+<,=E -<,=E]
convex-equivalence             types  4  family    2  twin types [+<,=E -<,=E]  least supports: NO
    witness: profile P = [], Orb(P) = [+< -< +<,=E -<,=E], closure of +<,=E = [+<,=E -<,=E]
blocks-of-reversed             types  4  family    2  twin types [-<,+L +<,-L]  least supports: NO
    witness: profile P = [], Orb(P) = [+<,+L -<,+L +<,-L -<,-L], closure of -<,+L = [-<,+L +<,-L]
unexpected results: 0
```

(A type is written as a list: "+R" means R(u, v) only, "-R" means R(v, u) only, "=R" means both; "1+" means distance 1 and u < v. "family" is the number of distinct sets Orb(P). The "..." replace long lists of twin types: for these structures every type is a twin type. The final version of the program also prints the number of members of the family that are not primitive; it is 0 for the 16 structures and 1 for the 3 negative controls. So for the 16 structures the answer does not depend on the realisability search: Orb(P) is primitive for every set P of types.) The twin types agree with the hand proofs: all types for the structures of Lemma 2.8; the types without an edge for the K_3-free ordered graph and PK; the colour 1 for M_3^c; the colour 2 for U_3; the colours 1, 2 for M_δ, δ ≥ 2. The three negative controls fail at the empty profile, as they must (their equivalence relations on points are blocks).

**Run 2** (`ls_binary metric 16`, 0.03 s): M_δ passes for 1 ≤ δ ≤ 16; the family has ⌈δ/2⌉ members, all primitive, and the twin types are the colours 1 and 2 (the colour 1 for δ = 1).

**Run 3** (`ls_binary cherlin 14`, 5.5 s): `distinct classes: 1992  pass: 1992  fail: 0  classes with a non-primitive member of the family: 0  (duplicate parameter sets: 6013)`. So for every class, Orb(P) is primitive for every set P of types. The parameters are enumerated as in `examples/centre_d2.rs` of [07] (acceptable, case (II) or (III) of [ABH], Theorem 3.2, C_0, C_1 ≥ 2δ + 2), with the additional condition of [ABH], Definition 4.1, that some triangle (δ, δ, a) with a ≥ 1 is permitted; the number of distinct classes agrees with [07].

**Run 4** (`ls_binary selftest`, 1.2 s): a synthetic table of triangles (colours 1, 2, 3; all triangles except {1, 1, 2} and {2, 2, 3}; not claimed to be an amalgamation class) checks the code path for a failure at a non-empty profile. The program reports the realisable profile P = {2+} with Orb(P) = {1, 2} and the closed set {1}, as expected by hand. The same run compares the realisability search with a brute-force search over all assignments, for all sets of at most 4 types, on seven tables (the two synthetic tables, the K_3-free ordered graph, PL, PK, U_3 and M_3^c): 0 disagreements. On the table with the allowed triangles {1, 1, 1} and {2, 2, 2} only, 7 of the 16 sets are realisable (the sets that do not mix the two colours), as expected by hand.

**Run 5** (`ls_binary aptest 4`, 1.1 s): a check of the one-point amalgamation test that Run 6 uses. In Setting 2.9, one-point amalgamation of B_0 + x and B_0 + y needs a colour c for {x, y} such that every triangle {c, c(x, b), c(y, b)} with b in B_0 is allowed; the program tests all inclusion-minimal sets of pairs (c(x, b), c(y, b)) without a common colour and searches a base that realises them. By the usual argument (add the new points one at a time), one-point amalgamation over all bases gives amalgamation, and here it is strong, since x ≠ y. I compared the test with Cherlin's admissibility theorem ([ABH], Theorem 3.2) for all acceptable parameters with K_1 finite, 3 ≤ δ ≤ 4, and some triangle of odd perimeter allowed (316 parameter sets): `agree: 316  disagree: 0  admissible, not primitive: 0 pass, 3 fail  (skipped, no odd triangle: 131)`. So the primitive classes pass, the classes that are not admissible fail, and the three admissible classes that are not primitive (antipodal) fail, as they must (they have algebraicity). The 131 skipped parameter sets allow no triangle of odd perimeter; they describe bipartite classes of case (I), whose parameters [ABH] writes with K_1 = ∞.

**Run 6** (`ls_binary search3`, 0.03 s): all 1024 tables of allowed triangles on three colours. 112 tables have one-point amalgamation and a monochromatic triangle; so they are the ages of the structures of Setting 2.9 with three colours (with no algebraicity). Result: `tables with amalgamation: 112  least supports: 49 (of which 0 have a non-primitive set Orb(P) for a set P that is not realisable)  fail at the empty profile: 63  fail only at a larger profile: 0`. So, for the structures of Setting 2.9 with three colours and no algebraicity, (LS_1) implies (LS) (COMPUTED): 63 of them are not primitive on points, and the other 49 have (LS). (A table with amalgamation but without strong one-point amalgamation gives a structure with algebraicity; such tables are not counted.) (A first version of this run classified the failures by the first witness that the program found; this was wrong, and the run above tests the empty profile separately.)

**Run 6b** (`ls_binary search4 60000 12345`, 4.6 min): 60000 random tables on four colours (each triangle allowed with probability 1/2 or 3/4). Result: `sampled: 60000  with amalgamation: 5920  least supports: 5750  fail at the empty profile: 170  fail only at a larger profile: 0`. So, in this sample, (LS_1) implies (LS) as well.

**Run 6c** (`RESTRICT=0 ls_binary search4c 100000 2024`, 7.0 min): a targeted search for a failure at the profile {p}. Colours a, e, p, f (numbers 1, 2, 3, 4). The triangles {a, p, p} and {e, p, p} are allowed, and {p, p, p}, {f, p, p}, {a, a, e} are forbidden; the other 15 triangles are random. Then Orb({p}) = {a, e} (both orientations), and {a} is closed in it. So a table of this kind with one-point amalgamation that is primitive at the empty profile would be a structure with (H1) and (LS_1) but without (LS_2). Result: `tables meeting the constraints: 87577  with amalgamation: 70  least supports: 0  fail at the empty profile: 70  fail only at a larger profile: 0`. In the printed examples the closure of {a} at the empty profile is {a} or {a, f}; it misses e. A second run with the extra condition "no colour c has both {c, a, a} and {c, a, e} allowed" (`ls_binary search4c 200000 99`, 7.9 min) gives 152 tables with amalgamation, all failing at the empty profile. So in these tables the closed set {a} of Orb({p}) always comes from a closed set of colours of the whole structure. Whether (LS_1) implies (LS) for every structure of Setting 2.9 is OPEN; I have no proof.

**Run 7** (crate, `ramsey_r4 check metric3c 3 2 3`, started in the background): the exact test of the crate for primitivity on tuples of length 3 of M_3^c, which by Remark 1.4 (c) is (PR) for sets X with at most 2 points, by a method independent of Theorem 2.12. Lengths 1 and 2: `true` (3.7 s, as in [05]). Length 3 did not finish within 46 minutes, and I stopped it. It is not needed: Theorem 2.12 and Proposition 2.10 decide (PR) for M_3^c.

**Limits.** The program trusts my encoding of the axioms. It counts the types of ordered pairs (u, v); this is twice the number of structures on two points u < v. Its counts 8, 8, 16, 8 for PL, PG, 2P, GL agree with the counts 4, 4, 8, 4 of [05], Section 3.2, and the twin types agree with [05] and [06]. Unary relations (several 1-types) are not implemented; Theorem 2.12 covers them. The first version of the realisability search read pairs of points that were not yet assigned; it was never used on a profile with two or more types before I fixed it, and Run 4 checks the fixed version against brute force. The answers of Runs 1 to 3 for the structures with least supports do not depend on the realisability search, since all members of their families are primitive; the negative controls fail at the empty profile, which is realisable. Runs 6 and 6b use the search to classify the tables that have a non-primitive member at a non-empty profile; Run 4 checks the search.
