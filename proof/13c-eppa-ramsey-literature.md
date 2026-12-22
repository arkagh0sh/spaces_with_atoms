# 13c. EPPA and the generic linear order: question Q2 and the literature

Status of this file: run 1, complete draft (Sections 0 to 6). Nobody has checked it.

**Question Q2 of the user.** If we add a generic linear order to a structure whose age has EPPA, do we get a Ramsey structure?

**Short answer.** No. The generic two-graph, the equivalence relations with n ≥ 2 infinite classes, the generic n-partite and semigeneric tournaments and the bipartite metrically homogeneous graphs have EPPA, and their generic orderings are not Ramsey (Section 2). The generic ordering of the generic two-graph is A_3. Where the answer is positive (free amalgamation classes, metric-like classes), one theorem usually gives both properties: the class is a locally finite automorphism-preserving subclass in the sense of Hubička, Konečný and Nešetřil (Section 4.3). The literature replaces Q2 by a conjecture: every strong amalgamation class with EPPA has some precompact Ramsey expansion ([HKN-E], Conjecture 1.7). Both EPPA and the Ramsey property of the generic ordering imply that Aut(A) is amenable (Section 4.4).

**Status words.** PROVED: complete argument in this file. CITED: the statement is at the given place of the source, and I read it in the downloaded text (I say so when I could not check it). COMPUTED: exact command and output. FALSE: refuted, with the counterexample. OPEN: not known to me.

**Sources.** All downloads are under `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/dl/`. Below, `dl/` means this folder. New downloads of this run are in the subfolders `dl/13c-*`.

| label | source | text |
|---|---|---|
| [KPT] | A. S. Kechris, V. G. Pestov, S. Todorcevic, Fraïssé limits, Ramsey theory, and topological dynamics of automorphism groups, GAFA 15 (2005); arXiv:math/0305241v4 | `dl/kpt/kpt.txt` |
| [KR] | A. S. Kechris, C. Rosendal, Turbulence, amalgamation and generic automorphisms of homogeneous structures, Proc. LMS 94 (2007); arXiv:math/0409567v4 | `dl/13a-kr/kr.txt` |
| [AKL] | O. Angel, A. S. Kechris, R. Lyons, Random orderings and unique ergodicity of automorphism groups, JEMS 16 (2014); arXiv:1208.2389v1 | `dl/13c-akl/akl.txt` |
| [PS] | M. Pawliuk, M. Sokić, Amenability and unique ergodicity of automorphism groups of countable homogeneous directed graphs, Ergodic Theory Dynam. Systems; arXiv:1712.09461v1 | `dl/13c-ps/ps.txt` (table on page 4 read from the rendered PDF page, because the text extraction prints both check marks and crosses as "X") |
| [Z] | A. Zucker, Amenability and unique ergodicity of automorphism groups of Fraïssé structures, Fund. Math. 226 (2014); arXiv:1304.2839v2 | `dl/13c-zucker/zucker.txt` |
| [JT] | C. Jahel, T. Tsankov, Invariant measures on products and on the space of linear orders, J. Éc. polytech. Math. 9 (2022); arXiv:2007.00281v3 | `dl/13c-jt/jt.txt` |
| [EHN] | D. M. Evans, J. Hubička, J. Nešetřil, Ramsey properties and extending partial automorphisms for classes of finite structures, Fund. Math. 253 (2021); arXiv:1705.02379v3 | `dl/ehn/ehn.txt` |
| [EHKN] | D. M. Evans, J. Hubička, M. Konečný, J. Nešetřil, EPPA for two-graphs and antipodal metric spaces, Proc. AMS 148 (2020), 1901–1915; arXiv:1812.11157v2 | `dl/ehkn/ehkn.txt` |
| [BHK] | S. Brenner, J. Hubička, M. Konečný, EPPA for reducts of the random graph, arXiv:2610.39760v1 (preprint, October 2026) | `dl/reducts-rg/rrg.txt` |
| [SS] | D. Siniora, S. Solecki, Coherent extension of partial automorphisms, free amalgamation, and automorphism groups, JSL 85 (2020); arXiv:1705.01888v4 | `dl/13a-ss/ss.txt` |
| [HKN-E] | J. Hubička, M. Konečný, J. Nešetřil, All those EPPA classes (strengthenings of the Herwig–Lascar theorem), Trans. AMS 375 (2022); arXiv:1902.03855v4 | `dl/13c-hkn-eppa/hkn-eppa.txt` |
| [HKN-I] | J. Hubička, M. Konečný, J. Nešetřil, A combinatorial proof of the extension property for partial isometries, Comment. Math. Univ. Carolin. 60 (2019); arXiv:1807.10976v2 | `dl/13c-hkn-isometries/hkn-isometries.txt` |
| [HN] | J. Hubička, J. Nešetřil, All those Ramsey classes, Adv. Math. 356 (2019); arXiv:1606.07979v4 | `dl/13c-hn-ramsey/hn-ramsey.txt` |
| [HK26] | J. Hubička, M. Konečný, Twenty years of Nešetřil's classification programme of Ramsey classes, Computer Science Review 59 (2026); arXiv:2501.17293v5 (survey) | `dl/13c-hk26/hk26.txt` |
| [Hub] | J. Hubička, Structural Ramsey theory and the extension property for partial automorphisms, arXiv:2010.05041v1 (survey) | `dl/13c-thesis/thesis.txt` |
| [ABWH+] | A. Aranda, D. Bradley-Williams, J. Hubička, M. Karamanlis, M. Kompatscher, M. Konečný, M. Pawliuk, Ramsey expansions of metrically homogeneous graphs; arXiv:1707.02612v7 | `dl/13c-abwh/abwh.txt` |
| [Kon-MS] | M. Konečný, Semigroup-valued metric spaces, Master thesis, Charles University (2019); arXiv:1810.08963v2 | `dl/13c-konecny-ms/konecny-ms.txt` |
| [Kon-BC] | M. Konečný, Combinatorial properties of metrically homogeneous graphs, Bachelor thesis (2018); arXiv:1805.07425v1 | `dl/13c-konecny-bc/konecny-bc.txt` |
| [HJKS] | J. Hubička, C. Jahel, M. Konečný, M. Sabok, Extension property for partial automorphisms of the n-partite and semigeneric tournaments, Combinatorica 45 (2025); arXiv:2401.12153v4 | `dl/13c-hjks/hjks.txt` |
| [JLNW] | J. Jasiński, C. Laflamme, L. Nguyen Van Thé, R. Woodrow, Ramsey precompact expansions of homogeneous directed graphs, EJC 21 (2014); arXiv:1310.6466v3 | `dl/jlnw/jlnw.txt` |
| [NVT13] | L. Nguyen Van Thé, More on the Kechris–Pestov–Todorcevic correspondence: precompact expansions, Fund. Math. 222 (2013); arXiv:1201.1270v3 | `dl/13c-nvt-precompact/nvt-precompact.txt` |
| [NVT-S] | L. Nguyen Van Thé, A survey on structural Ramsey theory and topological dynamics with the KPT correspondence in mind; arXiv:1412.3254v2 | `dl/13c-nvt-survey/nvt-survey.txt` |
| [BF] | J. Böttcher, J. Foniok, Ramsey properties of permutations, EJC 20 (2013); arXiv:1103.5686v2 | `dl/13c-bf/bf.txt` |

Repository files: the note `experiment.tex`; [G] `proof/02-gaps.md`; [R] `proof/04-refutation-nonfree.md`; [LS] `proof/09-least-supports.md`; [13a] `proof/13a-eppa-method.md`; [13b] `proof/13b-eppa-counterexamples.md` (the sibling reports on Q1; nobody has checked them).

**Two corrections to the task text.** (1) The paper that proves EPPA for two-graphs is by Evans, Hubička, Konečný and **Nešetřil** ([EHKN], title page), not by "Evans, Hubička, Konečný, Li". (2) [HK26], Conjecture 8.1, attributes the conjecture "every strong amalgamation class with EPPA has a precompact Ramsey expansion" to "Conjecture 1.7 of [HKN19]", where [HKN19] is [HKN-I]. The downloaded text of [HKN-I] has no conjecture. The conjecture is Conjecture 1.7 of [HKN-E] (`hkn-eppa.txt`, line 295).

---

## 0. Claims

| no. | claim | status | place |
|---|---|---|---|
| C1 | **Q2 is false.** Each of the following has EPPA and a non-Ramsey generic ordering (more precisely: the free orderings of its age are not a Ramsey class): E_n and the complete n-partite graphs (2 ≤ n ≤ ω); the generic two-graph (its generic ordering is A_3); the generic n-partite tournaments (2 ≤ n ≤ ω) and the semigeneric tournament; the bipartite, non-antipodal, not tree-like metrically homogeneous graphs of finite diameter. | PROVED, with the EPPA results CITED ([EHKN] Thm 1.1, [HJKS] Thms 1.1–1.2, [ABWH+] Thm 1.2 (2b)) | Theorem 2.9 |
| C2 | A_3 is a counterexample to Q2 that also has no algebraicity and least supports; the other counterexamples have an invariant equivalence relation on points. | PROVED here (not Ramsey) + [13b] C3, C7 and [LS] Prop. 4.1 (unchecked reports) | Theorem 2.9 |
| C3 | Colouring obstruction: a quantifier-free definable equivalence relation with a configuration u < v < w, u ε w, (u, v) ≅ (v, w), prevents the Ramsey property. | PROVED (the argument of [KPT] Thm 6.4) | Prop. 2.1 |
| C4 | The classes K_(n,k) of finite equivalence relations (≤ n classes of size ≤ k) have EPPA. | PROVED; COMPUTED for ≤ 4 points | Prop. 2.2, Section 6 |
| C5 | (Q, E, <) of `row:ordered-equivalence` (2 ≤ n ≤ ω) is not Ramsey. | PROVED; CITED [KPT] Thm 6.4 (n = ω) | Cor. 2.3 |
| C6 | Free orderings of finite two-graphs are not Ramsey; a 4-point B with two triples suffices. | PROVED; COMPUTED; CITED [EHKN] Cor. 7.2 | Prop. 2.5, Section 6 |
| C7 | Finite two-graphs: every one is R(G); graphs with the same two-graph differ by a switch; the class has SAP. | PROVED; COMPUTED for n ≤ 6 | Lemmas 2.4, 2.6 |
| C8 | The two-graph has EPPA and coherent EPPA. | CITED [EHKN] Thm 1.1; [BHK] Thm 1.1 (preprint; statement checked, proof not checked) | Cor. 2.7 |
| C9 | The generic linear order exists if and only if the age has SAP. | CITED [KPT] Props 5.2, 5.3 | Lemma 1.5 |
| C10 | Relational EPPA classes without SAP have no generic ordering: equivalence relations with classes of size k (2 ≤ k < ω), antipodal metric spaces. In languages with unary functions, free amalgamation classes have EPPA and Ramsey free orderings; finite groups have EPPA and no known precompact Ramsey expansion. | PROVED (first); CITED [EHKN] Thm 1.3, [ABWH+] Thm 1.2, [EHN] Thms 1.3, 1.7; finite groups CITED only through [HK26], [HKN-E] | Section 2.4 |
| C11 | (O1) is correct: EPPA and Aut(A) ≠ 1 imply that no linear order is Aut(A)-invariant; Aut(A) is amenable and not extremely amenable. | PROVED (as in [JT], proof of Cor. 1.4; [AKL] §1.2) | Lemma 1.11 |
| C12 | Definable chains block EPPA; hence no EPPA for partial orders (not antichains), S(2), I_n[S(2)], S(3), circular orders, separation relations. | PROVED; also CITED [PS] Cor. 6.1 for S(2), S(3), P, P(3), I_n[S(2)] | Lemma 1.12, Cor. 1.13 |
| C13 | Free amalgamation classes (finite relational language) answer Q2 positively: coherent EPPA, SAP, Ramsey free orderings (with the ordering property when there are no unary relations). | CITED [SS] Thm 1.7 (ii), Lemma 4.5; [EHN] Thms 1.2, 1.5–1.7, §1.2; [KPT] §8 | Cor. 3.2 |
| C14 | Metric spaces and the primitive, not tree-like metrically homogeneous graphs answer Q2 positively (the latter with finitely many relations). | CITED [HKN-I] Thm 1.1 (Solecki, Vershik); [HK26] Thm 6.7 (Nešetřil); [ABWH+] Thms 1.1 (2a), 1.2 (2b), §4 | Section 3.2 |
| C15 | One hypothesis gives both: a hereditary class of irreducible structures with SAP that is a locally finite automorphism-preserving subclass of a free amalgamation class has coherent EPPA and Ramsey free orderings. Two-graphs and E_ω do not satisfy it. | CITED (assembled from [HKN-E] Thm 1.6, [EHN] Thms 1.2, 1.7, [HK26] Thm 6.15 and Lemma 6.23, [HN] Thm 2.11); the two failures CITED ([EHKN] Rmk 8.1; [HN] Section 2) | Theorem 4.5 |
| C16 | Fixed-point criterion: if A^< is Ramsey, Aut(A^<) fixes a point in every compact Aut(A)-flow; in particular invariant orders on classes of invariant equivalence relations exist, and every Aut(A^<)-invariant F_2-cocycle is the coboundary of an Aut(A^<)-invariant cochain. A swap of two classes (with disjoint entries) prevents the Ramsey property. A definable equivalence relation as in Prop. 2.1 also destroys least supports of A^<. | PROVED from [KPT] Thm 4.8 | Props 4.1, 4.2, Cor. 4.4 |
| C17 | The cocycle obstruction of C16 is the mechanism of [R] (W ≠ Ŵ for A_3 over F_2); it gives nothing in characteristic 0. | PROVED (remark) | Remark 4.3 |
| C18 | If A^< is Ramsey, then Aut(A) is amenable. So non-amenable groups (generic partial order, S(2), S(3), P(3), I_n[S(2)]) exclude both EPPA and a Ramsey generic ordering. | PROVED from [KPT] Thm 7.5 (i); non-amenability CITED [PS] Thms 5.1, 5.3, Cor. 2.1, [Z] Thm 1.1, Kechris–Sokić via [PS] | Prop. 4.6 |
| C19 | Under EPPA, transitivity, no algebraicity and weak elimination of imaginaries, LO(A) is minimal and uniquely ergodic and the free orderings have the ordering property; if also A^< is Ramsey, Aut(A) is uniquely ergodic with universal minimal flow LO(A). | CITED [JT] Thm 1.2, Cor. 1.4; [KPT] Thm 7.5 (ii); [AKL] Prop. 8.1 | Section 4.4 (3) |
| C20 | Unique ergodicity and EPPA do not imply that A^< is Ramsey (E_ω; generic n-partite tournaments). | PROVED + CITED [AKL] §10 (ii), [PS] table, [HJKS] | Section 4.4 (4) |
| C21 | The Ramsey property of K^< does not imply the ordering property of K^< (one unary predicate). So the sentence of [EHN], Section 1.2, on the ordering property of free orderings of free amalgamation classes needs a language without unary relations. | PROVED | Def. 1.9, Warning |
| C22 | EPPA for the age of I_n[T^∞] is equivalent to EPPA for finite tournaments, hence OPEN. | PROVED (equivalence) | Lemma 5.3 |
| C23 | Free orderings of finite partial orders and of finite circular orders are not Ramsey; A_4 is not Ramsey. | PROVED; COMPUTED (finite parts) | Lemmas 5.1, 5.2, Section 5.2 |
| C24 | Table of `tab:list` and A_1–A_4: EPPA of the reduct holds in rows 1, 2, 4, 9, 12, 13, 16–20, 26–32, A_3; fails in rows 3, 5, 6, 8, 14, 15, 21–25, 34, A_1, A_2, A_4 and row 11 with S(2); is OPEN in rows 7, 10, 33 and row 11 with T^∞. Among the EPPA rows the generic ordering is Ramsey in rows 1, 2, 4, 9, 16–18, 19 (n = 1), 26–29, 31, 32 and not Ramsey in rows 12, 13, 19–20 (n ≥ 2), 30, A_3. Row 6: Ramsey property of the generic ordering OPEN. | PROVED / CITED entry by entry | Section 5.2 |
| C25 | The correct form of Q2 is Conjecture 1.7 of [HKN-E]: every strong amalgamation class with EPPA has a precompact Ramsey expansion. | OPEN; statement CITED ([HKN-E] Conj. 1.7; [HK26] Conj. 8.1, which gives a wrong source) | Section 3.3 |
| C26 | Task corrections: the fourth author of [EHKN] is Nešetřil, not Li. | CITED ([EHKN] title page) | Introduction |

**Open questions.**
1. Conjecture 1.7 of [HKN-E] (C25). Test cases: finite groups, finite skew-symmetric bilinear forms ([HKN-E], Section 1.4).
2. EPPA for finite tournaments (Herwig–Lascar), for the generic I_n-free directed graphs (n ≥ 3), and so for rows 7, 10, 11 (T^∞), 33.
3. Is the generic ordering of the Q-chain of antichains (row 6) Ramsey? (Not needed for Q2.)
4. Is there a structure with EPPA, SAP, transitivity and weak elimination of imaginaries whose generic ordering is not Ramsey, apart from the two-graph? By [JT] its free orderings have the ordering property and LO(A) is uniquely ergodic, so the obstruction must be a compact flow that is not a factor of LO(A), as for the two-graph (Remark 2.10). I did not check whether the generic two-graph has weak elimination of imaginaries.
5. For the note: is W = Ŵ for every A^< with A having EPPA, no algebraicity and least supports, over fields of characteristic 0? (This is Claim C12 of [13b]; Section 4.1 here gives no obstruction in characteristic 0.)

---

## 1. Definitions and basic facts

Throughout, L is a relational language with finitely many symbols, unless we say otherwise. A *class* is a class of finite L-structures that is closed under isomorphism and under substructures. The *age* of a countable structure A is the class of finite structures that embed in A. A *partial automorphism* of a structure B is an isomorphism between two substructures of B. A countable structure is *homogeneous* if every partial automorphism with finite domain extends to an automorphism. G = Aut(A) carries the topology of pointwise convergence.

### 1.1 EPPA

**Definition 1.1 (EPPA).** A class K has the *extension property for partial automorphisms* (EPPA, also called the *Hrushovski property*) if for every B ∈ K there is C ∈ K with B ⊆ C such that every partial automorphism of B extends to an automorphism of C. Such a C is an *EPPA-witness* for B. A structure *has EPPA* if its age has EPPA.

CITED: [EHKN], page 1 (`ehkn.txt`, lines 31–36); [SS], Definition 1.1; [HK26], Section 7.1. [KR], Definition 6.3, and [AKL], Section 1.2, use the name "Hrushovski property" for the simultaneous extension of finitely many partial isomorphisms of one finite structure. This is the same property, since one EPPA-witness extends all partial automorphisms of B.

**Definition 1.2 (coherent EPPA).** A triple (p_1, p_2, q) of partial bijections is *coherent* if dom p_2 = dom q, ran p_1 = ran q, ran p_2 = dom p_1 and q = p_1 ∘ p_2. An EPPA-witness C for B is *coherent* if there is a map φ from the partial automorphisms of B to Aut(C) such that φ(p) extends p for every p and φ maps coherent triples to coherent triples. A class has *coherent EPPA* if every member has a coherent EPPA-witness in the class.

CITED: [SS], Definitions 1.2 and 1.3; [HK26], Definition 7.4; [BHK], page 1 (there in the form Φ(q ∘ p) = Φ(q)Φ(p)).

**Facts 1.3.** Let K be a Fraïssé class with limit A.
1. If K has EPPA and the joint embedding property, then K has the amalgamation property. CITED: [HK26], Observation 7.1 (with proof); [EHKN], Section 7.
2. K has EPPA if and only if Aut(A) has a chain C_0 ≤ C_1 ≤ ... of compact subgroups whose union is dense. CITED: [KR], Proposition 6.4 (Section 6.2, `kr.txt`, line 1577); also [AKL], Section 1.2, page 4, and [HK26], Section 7.1.2.
3. If K has coherent EPPA, then Aut(A) has a dense locally finite subgroup. CITED: [SS], Proposition 5.1 (`ss.txt`, line 1116; the introduction of [SS] calls it "Theorem 5.1").

### 1.2 The generic linear order

**Definition 1.4.** Let L_0 be a language without the symbol <, and let K be a class of L_0-structures. The class of *free orderings* of K is

  K^< = K ∗ LO = { (B, ≺) : B ∈ K and ≺ is a linear order on B }.

CITED: the notation K_0 ∗ LO is in [KPT], Section 5 (before Proposition 5.3) and [AKL], Section 9; the name "free orderings" and the notation K^< are in [HK26], Definition 3.9; [EHN], Section 1.1, writes K with an arrow.

A class K has *strong amalgamation* (SAP) if every amalgamation problem over A has a solution in which the two copies intersect exactly in the copy of A.

**Lemma 1.5 (existence of the generic order). CITED: [KPT], Propositions 5.2 and 5.3.** Let K be a Fraïssé class in L_0 with limit A.
1. K^< has the amalgamation property if and only if K^< has SAP, if and only if K has SAP.
2. If K has SAP, then K^< is a Fraïssé class, and the reduct to L_0 of its limit is isomorphic to A.

*Comment.* Part 2 uses that K^< is "reasonable" in the sense of [KPT], Definition 5.1. This holds for K^< trivially: every linear order on a substructure extends to a linear order on the larger structure. In the setting of the note, SAP is the same as "no algebraicity" (`thm:no-algebraicity-strong-amalgamation` of the note).

**Definition 1.6.** Let A be homogeneous with SAP. The limit of K^< is the *generic ordering* A^< of A, and its order is the *generic linear order*. By Lemma 1.5 we may assume that A^< is an expansion of A. Every order-preserving partial automorphism of A with finite domain extends to an automorphism of A^<, since A^< is homogeneous.

**Remark 1.7 (the note's convention).** In the note (`conv:linear-order`) the order < is one of the relations of A. Q2 concerns structures A⁻ without an order. For a structure A of the note, let A⁻ be its reduct without <. Then A is the generic ordering of A⁻ if and only if age(A) = age(A⁻)^<. For example, A_3 is the generic ordering of the generic two-graph, and the structure (Q, E, <) of `row:ordered-equivalence` is the generic ordering of the equivalence relation with n classes. The structure of `row:poset-extension` is not the generic ordering of its reduct (its order extends the partial order).

### 1.3 Ramsey classes and the ordering property

**Definition 1.8 (Ramsey class).** For structures A ⊆ B ⊆ C, let binom(C, A) be the set of substructures of C isomorphic to A ("copies of A"). We write C → (B)^A_k if for every map c : binom(C, A) → {1, ..., k} there is B' ∈ binom(C, B) such that c is constant on binom(B', A). A class K has the *Ramsey property* (is a *Ramsey class*) if for all A ⊆ B in K and every k ≥ 2 there is C ∈ K with B ⊆ C and C → (B)^A_k. It suffices to take k = 2. A homogeneous structure is *Ramsey* if its age is a Ramsey class.

CITED: [KPT], Section 1 (D) and page 18 ("Note that by a simple induction, we can restrict this condition to k = 2"); [EHKN], Section 7; [HK26], Section 5.1, item 3. Ramsey classes with the joint embedding property have the amalgamation property ([EHKN], Section 7, which cites Nešetřil; [HK26], Observation 3.6). Members of a Ramsey class are rigid ([EHKN], Section 7). In this file all structures in Ramsey classes carry a linear order, so a copy is the same as an embedding.

**Definition 1.9 (ordering property; expansion property).** Let K be a class of ordered L-structures and K_0 the class of their reducts to L \ {<}. K has the *ordering property* if for every A_0 ∈ K_0 there is B_0 ∈ K_0 such that (A_0, ≺) embeds in (B_0, ≺') for every (A_0, ≺) ∈ K and every (B_0, ≺') ∈ K. CITED: [KPT], Definition 7.3; [EHN], Section 1.2. The *expansion property* is the same condition for a general precompact expansion K* of K_0 in place of K. CITED: [NVT13]; [HK26], Section 5.2; [PS], Section 2.3.

*Warning.* The Ramsey property of K^< does not imply the ordering property of K^<. Example: K = finite sets with one unary predicate P. K^< is a Ramsey class (Nešetřil–Rödl theorem with unary relations; [EHN], Theorem 1.2, since K is a free amalgamation class). But no B_0 has the property for A_0 = {p, q} with p ∈ P, q ∉ P: an order of B_0 in which every point of P is below every point outside P contains no copy of q ≺ p. (PROVED; compare [JT], Section 5.1.1.) [EHN], Section 1.2, states that K^< has the ordering property for every free amalgamation class K of relational structures; this example shows that the statement needs a language without unary relations. [KPT], Section 8 (CITED), proves the ordering property for ordered graphs, K_n-free graphs, hypergraphs and A-free hypergraphs (all relations of arity at least 2).

### 1.4 The Kechris–Pestov–Todorcevic correspondence

A topological group G is *extremely amenable* if every continuous action of G on a non-empty compact Hausdorff space (a *G-flow*) has a fixed point. G is *amenable* if every G-flow has a G-invariant Borel probability measure. G is *uniquely ergodic* if every minimal G-flow has exactly one invariant probability measure.

**Theorem 1.10 (KPT correspondence).** Let K be a Fraïssé class of ordered structures with limit F, let F_0 be the reduct of F without <, and G_0 = Aut(F_0).
1. Aut(F) is extremely amenable if and only if K is a Ramsey class. CITED: [KPT], Theorems 4.7 and 4.8.
2. Suppose that K_0 is a Fraïssé class with limit F_0 (that is, K is reasonable, [KPT], Proposition 5.2). Let X_K be the closure of the G_0-orbit of <^F in the space LO(F) of linear orders. Then X_K is a minimal G_0-flow if and only if K has the ordering property. CITED: [KPT], Theorem 7.4.
3. In the situation of (2): if K is a Ramsey class, then the G_0-ambit (X_K, <^F) maps onto every G_0-ambit (X, x_0) with Aut(F) · x_0 = {x_0}. If K is a Ramsey class with the ordering property, then X_K is the universal minimal flow of G_0. CITED: [KPT], Theorem 7.5.
4. The same holds for precompact expansions by finitely many relations, with the expansion property in place of the ordering property. CITED: [NVT13], quoted as Theorems 1.1 and 1.2 in [JLNW] (`jlnw.txt`, lines 133–139); [HK26], Section 5.3.

For K = K_0^<, the space X_K is the whole space LO(F_0) ([KPT], Proposition 7.1: a linear order is K-admissible if every finite restriction lies in K).

### 1.5 Two lemmas on EPPA

**Lemma 1.11 (EPPA and invariant orders). PROVED.** Let A be a countable homogeneous structure whose age has EPPA, with Aut(A) ≠ {1}.
1. No linear order on A is Aut(A)-invariant. In particular A has no linear order among its relations (this is observation (O1) of the task).
2. Aut(A) is amenable and not extremely amenable.

*Proof.* The proof uses the compact subgroups of Fact 1.3(2), applied to K = age(A).
1. Let C_0 ≤ C_1 ≤ ... be compact subgroups with dense union. For a ∈ A, the orbit C_n · a is the image of the compact set C_n under the continuous map g ↦ g(a) into the discrete set A. So every orbit of C_n is finite. Suppose that ≺ is an Aut(A)-invariant linear order. Then C_n permutes each of its finite orbits and preserves ≺ on it, so C_n acts trivially. So the union of the C_n is {1}, and its closure Aut(A) is {1}. This is a contradiction. (The same argument is in the proof of Corollary 1.4 of [JT].)
2. Not extremely amenable: G = Aut(A) acts continuously on the compact space LO(A). A fixed point is an invariant linear order, which does not exist by (1). Amenable: let X be a G-flow. Every C_n is compact, so X has a C_n-invariant probability measure μ_n (average any probability measure over the Haar measure of C_n). Let μ be a weak* accumulation point of (μ_n). For g ∈ C_m, the measures μ_n with n ≥ m are g-invariant, and push-forward by g is weak* continuous, so μ is g-invariant. So μ is invariant under H = ∪ C_n. For a continuous function f on X, the map g ↦ f ∘ g from G to C(X) is continuous for the sup norm, because X is compact and the action is continuous. So g ↦ ∫ f ∘ g dμ is continuous and constant on the dense set H. So μ is G-invariant. ∎

CITED in the same form: "the automorphism groups of Hrushovski structures are compactly approximable, whence amenable" ([AKL], Section 1.2, page 4); [HJKS], text after Theorem 1.2.

**Lemma 1.12 (definable chains block EPPA). PROVED.** Let K be a class. Suppose that there are B ∈ K, a tuple c of B, distinct elements a, b of B, and quantifier-free formulas ψ(z, x) and φ(z, x, y) with the following properties.
1. The map that fixes c and sends a to b is a partial automorphism of B.
2. B satisfies ψ(c, a), ψ(c, b) and φ(c, a, b).
3. For every D ∈ K with B ⊆ D, the relation φ(c, ·, ·) is irreflexive and transitive on the set ψ(c, D).

Then K does not have EPPA.

*Proof.* Let D be an EPPA-witness for B, and let g ∈ Aut(D) extend the map of (1). Then g fixes c, so g preserves the set S = ψ(c, D) and the relation x ≺ y :⇔ φ(c, x, y) on S. Since g(a) = b and a ≺ b, we have g^i(a) ≺ g^(i+1)(a) for all i ≥ 0. By transitivity a ≺ g^k(a) for all k ≥ 1. The automorphism g of the finite structure D has finite order k. So a ≺ a, which contradicts irreflexivity. ∎

**Corollary 1.13. PROVED.** The ages of the following structures do not have EPPA.
1. Every infinite structure with finitely many relations that has a linear order among its relations; in particular every structure of the note. (c empty, φ = (x < y), ψ true; two points a < b with the same 1-type exist by the pigeonhole principle.)
2. Every homogeneous partial order that is not an antichain: the universal homogeneous partial order, the antichain of n copies of Q (2 ≤ n ≤ ω), the Q-chain of antichains. (c empty, φ = (x <_P y); all points have the same 1-type.)
3. The local order S(2) and I_n[S(2)] (2 ≤ n < ω). (c = (v), ψ = E(v, x), φ = E(x, y). In every finite local order the out-neighbourhood of v is a transitive tournament: by the description of the age in `tab:list`, it lies in the open half circle after v, where E is the counterclockwise order. For a, b out-neighbours of v with E(a, b), the map v ↦ v, a ↦ b is a partial automorphism.)
4. The directed graph S(3). (Same formulas. The out-neighbourhood of v lies in an open arc of length 2π/3, where any two points are adjacent and E is the counterclockwise order.)
5. The circular order (reduct of A_1) and the separation relation (reduct of A_4). For the circular order C: c = (v), ψ true on points ≠ v, φ = C(v, x, y). For the separation relation Sep: c = (u, v, w), ψ(c, x) = Sep(u, v, x, w) (x lies on the arc from u to v that does not contain w), φ(c, x, y) = Sep(u, y, x, v) (the points u, x, y, v occur in this cyclic order). On every finite set of points of the circle these are strict linear orders, and for a, b on that arc the map (u, v, w, a) ↦ (u, v, w, b) preserves Sep, because the cyclic orders of u, a, v, w and u, b, v, w agree.

For (3) and (4) the same results follow from non-amenability: CITED [PS], Corollary 6.1 ("S(2), S(3), P, P(3), Age(S(2)[I_n]), Age(I_n[S(2)]), and Age(Q̂) are not Hrushovski classes"). [13b], Proposition 7.1, also treats the reducts of A_1, A_2, A_4.

---

## 2. Q2: the answer is negative

### 2.1 An obstruction from definable equivalence relations

**Proposition 2.1 (colouring obstruction). PROVED.** Let K be a class of finite ordered structures. Let ε(x, y) be a quantifier-free formula that defines an equivalence relation on every member of K. Suppose that K contains a structure B with three points u < v < w such that ε(u, w) holds, ε(u, v) fails, and the map u ↦ v, v ↦ w is an isomorphism between the substructures on {u, v} and {v, w}. Let P be the substructure on {u, v}. Then C ↛ (B)^P_2 for every C ∈ K. So K is not a Ramsey class.

*Proof.* The proof colours the copies of P by comparing the classes of their two points. Fix C ∈ K and a linear order ⊲ on the set of ε-classes of C. A copy of P in C has two points x < y in different classes, since ε fails on P. Colour it red if [x] ⊲ [y] and blue otherwise. Let u' < v' < w' be the images of u, v, w in a copy B' of B. Then [u'] = [w'] ≠ [v']. The copies {u', v'} and {v', w'} of P are red if and only if [u'] ⊲ [v'] and [v'] ⊲ [u'] respectively. Exactly one of these holds. So binom(B', P) is not monochromatic. ∎

This is the argument of [KPT], Theorem 6.4, for the class OEQ of finite ordered equivalence relations (CITED, `kpt.txt`, lines 1302–1316). [HK26], Example 5.2 and Observation 6.25, give the same kind of colouring.

**Proposition 2.2 (EPPA for equivalence relations). PROVED.** For 1 ≤ n ≤ ω and 1 ≤ k ≤ ω, let K_(n,k) be the class of finite equivalence relations with at most n classes, each of size at most k. Then K_(n,k) has EPPA. (K_(n,k) is the age of the equivalence relation with n classes of size k.)

*Proof.* The proof makes all classes equally large and then permutes the classes. Let B ∈ K_(n,k) have the classes B_1, ..., B_m. Let s = k if k is finite and s = |B| otherwise; let t = n if n is finite and t = |B| otherwise. Then m ≤ t and |B_i| ≤ s. Let C ⊇ B be an equivalence relation with exactly t classes, each of size s, in which B_1, ..., B_m lie in distinct classes. Then C ∈ K_(n,k). Let p : U → V be a partial automorphism of B. For u, u' ∈ U we have u E u' if and only if p(u) E p(u'). So p induces an injective partial map from the classes of C that meet U to the classes of C that meet V. Extend it to a permutation σ of the t classes of C. For every class X, the restriction of p to X ∩ U is an injection into σ(X). Since |X| = |σ(X)| = s is finite, it extends to a bijection g_X : X → σ(X). The union g of the maps g_X maps classes onto classes, so g ∈ Aut(C), and g extends p. ∎

**Corollary 2.3. PROVED, with [KPT], Theorem 6.4, CITED for n = ω.** Let 2 ≤ n ≤ ω and let E_n be the equivalence relation with n infinite classes. Its age has EPPA and SAP. Its generic ordering, the structure (Q, E, <) of `row:ordered-equivalence`, is not Ramsey.

*Proof.* EPPA is Proposition 2.2 with k = ω. SAP: let B_1 ⊇ A and B_2 ⊇ A with B_1 ∩ B_2 = A. On B_1 ∪ B_2, a class of B_1 and a class of B_2 that meet A in the same class of A become one class. Pair the remaining classes of B_1 with the remaining classes of B_2 as far as possible, and let each pair become one class. No two points are identified, both B_i are substructures, and the number of classes is the larger of the two numbers of classes of B_1 and B_2, so at most n. Not Ramsey: apply Proposition 2.1 with ε = E and B = {u < v < w} with u E w and v in another class. All pairs of inequivalent points have the same type, so the required map is an isomorphism. ∎

The same holds for the graph versions (`tab:list`, disjoint union of n copies of K_ω and its complement, 2 ≤ n ≤ ω): they are the same permutation structure as E_n.

### 2.2 The generic two-graph

A *two-graph* is a set with a set R of 3-element subsets such that every 4-element subset contains an even number of members of R. For a graph G, the set R(G) of triples that contain an odd number of edges is a two-graph. The graphs G with R(G) = R form the *switching class* of R.

**Lemma 2.4. PROVED.** Every finite two-graph (C, R) is R(G) for some graph G on C. If G is a graph on C and B ⊆ C, then R(G|B) = R(G)|B.

*Proof.* Fix c_0 ∈ C. Let G have no edges at c_0, and let xy be an edge (x, y ≠ c_0) if and only if {c_0, x, y} ∈ R. A triple {c_0, x, y} contains exactly the edge xy or no edge, so it is in R(G) if and only if it is in R. A triple {x, y, z} not containing c_0 contains [c_0xy] + [c_0xz] + [c_0yz] edges, where [T] = 1 if T ∈ R and 0 otherwise. Modulo 2 this equals [xyz], because the 4-set {c_0, x, y, z} contains an even number of members of R. The second claim holds because R(G) is defined triple by triple. ∎

**Proposition 2.5. PROVED; also CITED: [EHKN], Corollary 7.2.** The class of free orderings of finite two-graphs is not a Ramsey class. Let P be the ordered two-graph with two points (it is unique up to isomorphism). Let B be any ordered two-graph on four points with exactly two triples in R. Then C ↛ (B)^P_2 for every finite ordered two-graph C.

*Proof.* The proof colours pairs by a graph of the switching class. By Lemma 2.4, choose a graph G on C with R(G) = R^C. Colour a copy {x, y} of P red if xy is an edge of G and blue otherwise. Let B' be a copy of B in C. By Lemma 2.4, the graph G|B' has R(G|B') = R^C|B', which has exactly two triples. If G|B' were complete, all four triples of B' would contain three edges and lie in R. If G|B' had no edge, no triple would lie in R. So G|B' has an edge and a non-edge, and binom(B', P) is not monochromatic. ∎

[EHKN], Corollary 7.2, proves the same statement with a larger B from a vertex-Ramsey graph (Proposition 7.1 there). Their Proposition 7.1 also shows that the expansion of two-graphs by a graph of the switching class and a linear order (the random ordered graph) has the expansion property; this is the optimal Ramsey expansion ([EHKN], text after Corollary 7.2; [HK26], Example 6.28).

**Lemma 2.6 (switching). PROVED.**
1. Switching a graph G at a set S (complementing the pairs that meet S in exactly one point) does not change R(G).
2. If G and G' are graphs on a finite set A with R(G) = R(G'), then G' is a switch of G.
3. The class of finite two-graphs has SAP.

*Proof.* (1) A triple meets S in 0, 1, 2 or 3 points. Switching changes 0, 2, 2 or 0 of its pairs. So the parity of its edges does not change.
(2) Let H be the symmetric difference of the edge sets of G and G'. Every triple contains an even number of pairs of H. Fix a ∈ A and let S = {x ≠ a : ax ∈ H}. For x, y ≠ a, the triple {a, x, y} gives [xy ∈ H] = [x ∈ S] + [y ∈ S] modulo 2, and [ax ∈ H] = [x ∈ S] by definition. So H is the set of pairs that meet S in exactly one point, and G' is the switch of G at S.
(3) Let B_1 ⊇ A and B_2 ⊇ A be finite two-graphs with B_1 ∩ B_2 = A. Choose graphs G_1, G_2 that represent them (Lemma 2.4). By (2), G_2|A is the switch of G_1|A at some S ⊆ A. Switch G_2 at S (as a subset of B_2). By (1) the new G_2 still represents B_2, and now G_2|A = G_1|A. Let G be the free amalgam of G_1 and G_2 over A (no edges between B_1 \ A and B_2 \ A). By Lemma 2.4, R(G) restricts to the two-graphs of B_1 and B_2, and B_1, B_2 meet only in A. ∎

**Corollary 2.7. CITED and PROVED.** The generic two-graph T has EPPA ([EHKN], Theorem 1.1) and coherent EPPA ([BHK], Theorem 1.1; a preprint; I checked the statement, not the proof). Its age has SAP (Lemma 2.6 (3)), so its generic ordering exists. This generic ordering is A_3, and A_3 is not Ramsey (Proposition 2.5). This agrees with [G], Corollary 5.2 (d), which proves that A_3 is not Ramsey by the absence of an invariant cone, and with [13b], Claim C4.

### 2.3 Tournaments with parts, and metrically homogeneous graphs

**Corollary 2.8. CITED (EPPA) and PROVED (not Ramsey).**
1. For n ∈ {2, 3, ..., ω}, the class of finite n-partite tournaments has EPPA ([HJKS], Theorem 1.1). The class of finite semigeneric tournaments has EPPA ([HJKS], Theorem 1.2). These are the ages of entries "complete n-partite directed graph" and "semigeneric directed graph" of `tab:list`. The classes of free orderings are not Ramsey: apply Proposition 2.1 with ε(x, y) = "x = y or x, y are not adjacent" and B = {u < v < w}, where u, w are not adjacent and u → v → w. (B has one point in the second part, so the parity condition of the semigeneric class is empty.)
2. Let Γ be a bipartite, not antipodal, not tree-like metrically homogeneous graph of Cherlin's catalogue (as a metric space with one relation for each distance). Its age has coherent EPPA ([ABWH+], Theorem 1.2 (2b); Theorem 6.13 for the classes A^δ_(∞,0,C_0,2δ+1)). The class of free orderings is not Ramsey: apply Proposition 2.1 with ε(x, y) = "d(x, y) is even" and B a path u < v < w with d(u, v) = d(v, w) = 1 and d(u, w) = 2. The Ramsey expansion with the expansion property adds a unary predicate for the bipartition and a convex linear order ([ABWH+], Theorem 1.1 (2b) and Theorem 6.12).

For (2) I did not check in [ABWH+] whether these classes have SAP. Proposition 2.1 does not need SAP: it shows that the class of free orderings is not Ramsey, whether or not it is an amalgamation class.

### 2.4 Classes with EPPA and without SAP

By Lemma 1.5, if a class K of relational structures has EPPA but not SAP, then K^< is not an amalgamation class. So K has no generic ordering, and K^< is not a Ramsey class (Ramsey classes with the joint embedding property have the amalgamation property, Definition 1.8). Examples:

1. The equivalence relation with infinitely many classes of size k, for 2 ≤ k < ω. EPPA: Proposition 2.2. Algebraicity: the class of a point is algebraic over the point. (PROVED.)
2. Antipodal metric spaces of diameter 3 and the other antipodal classes of Cherlin's catalogue: coherent EPPA ([EHKN], Theorem 1.3; [ABWH+], Theorem 1.2 (2a); M. Konečný, Extending partial isometries of antipodal graphs, Discrete Math. 343 (2020), which I did not download). The antipode of a point is algebraic: [ABWH+] (`abwh.txt`, lines 460–465) states that the matching of edges of length δ "implies non-trivial algebraic closure in the Fraïssé limits (in other words the class is not closed for strong amalgamation)".

*Languages with functions.* Here algebraic closures can be part of the language, and Q2 makes sense again (orders on closed substructures).
1. Free amalgamation classes in languages with relations and unary functions have coherent EPPA ([EHN], Theorem 1.7), and their free orderings are a Ramsey class ([EHN], Theorem 1.3, for relations and set-valued functions). So for these classes the analogue of Q2 has a positive answer.
2. A finite vector space V over a finite field is its own EPPA-witness, because every linear isomorphism between subspaces extends to an element of GL(V) (PROVED; also listed as a Hrushovski class in [AKL], Section 1.2). Its Ramsey expansion with the ordering property uses the "natural" (lexicographic) orders, not all orders ([KPT], Theorem 6.12; [AKL], Section 10, item (v)).
3. The class of all finite groups has EPPA (D. Siniora, PhD thesis, Leeds 2017; CITED via [HK26], Section 7.1.1, and [HKN-E], Section 1.4; I could not check the thesis). It is not known whether it has a precompact Ramsey expansion ([HK26], Question 8.5). This class is the exception named in [EHKN], Introduction, item (3), and a test case for Conjecture 1.7 of [HKN-E] (Section 3.3).

*Neither property.* The tree-like metrically homogeneous graphs T_(m,n) have no EPPA ([ABWH+], Theorem 1.2 (1)) and no precompact Ramsey expansion ([ABWH+], Theorem 1.1 (1)).

### 2.5 Summary for Q2

**Theorem 2.9. PROVED from the results above.** Q2 has a negative answer, also under strong hypotheses. Each of the following structures A is homogeneous in a finite relational language, its age has EPPA, and the class of free orderings of its age is not Ramsey (so A has no Ramsey generic ordering):
- E_n, 2 ≤ n ≤ ω (Corollary 2.3), and the complete n-partite graphs;
- the generic two-graph T (Proposition 2.5, Corollary 2.7); its age has coherent EPPA by [BHK];
- the generic n-partite tournament, 2 ≤ n ≤ ω, and the semigeneric tournament (Corollary 2.8 (1));
- the bipartite, non-antipodal, not tree-like metrically homogeneous graphs of finite diameter (Corollary 2.8 (2)).

For A = T, the generic ordering A^< = A_3 also has no algebraicity and least supports ([13b], Claims C3, C7, unchecked; [LS], Proposition 4.1). So A_3 is a counterexample to Q2 inside the setting of `cor:ramsey-main` except for the Ramsey hypothesis. In the other examples the obstruction is an invariant equivalence relation on points, and their generic orderings do not have least supports up to length 1 (Corollary 4.4 and the paragraph after it; the note's `eg:least-supports` for (Q, E, <)).

**Remark 2.10 (what the counterexamples have in common).** In every example, Aut(A^<) acts without fixed point on a compact space that comes from A:
- E_n and the tournaments with parts: the space of linear orders on the set of classes;
- T: the space of graphs in the switching class (closed in 2^binom(A,2)); a fixed point is an Aut(A_3)-invariant graph G with R(G) = R; since Aut(A_3) is transitive on the pairs of points, G is complete or empty, and then R is empty or contains all triples, which is false.

Section 4 turns this into a general necessary condition.

---

## 3. Positive results

In this section a class K "answers Q2 positively" if K has EPPA and SAP and K^< is a Ramsey class.

### 3.1 Free amalgamation classes

A class K of relational structures is a *free amalgamation class* if it has the amalgamation property witnessed by the free amalgam (the union over the common substructure, with no new tuples). Free amalgamation implies SAP.

**Facts 3.1.** Let L be a finite relational language.
1. K is a free amalgamation class if and only if K = Forb_e(F) (no member of F embeds) for a family F of structures whose Gaifman graphs are complete. CITED: [SS], Lemma 4.5 and the Fact in Section 1.
2. Every free amalgamation class has coherent EPPA. CITED: [SS], Theorem 1.7 (ii) with Lemma 4.5 (Corollary 1.9 there gives the dynamical consequences); [EHN], Theorem 1.5 (Hodkinson–Otto: clique faithful EPPA-witnesses), Theorem 1.6 (Siniora–Solecki) and Theorem 1.7 (the same for languages with unary functions). The first cases are Hrushovski's theorem for graphs (1992), Herwig's theorems for all relational structures (1995) and for K_n-free graphs (1998), and the Herwig–Lascar theorem (2000, Theorem 3.2: classes defined by finitely many forbidden homomorphic images). I did not download these four papers; their statements are quoted in [HK26], Section 7.1 (Theorem 7.2 is [HL00], Theorem 3.2), [EHKN], page 1, and [AKL], Section 1.2.
3. For every free amalgamation class K, the class K^< is a Ramsey class (Nešetřil–Rödl theorem). CITED: [EHN], Theorems 1.1 and 1.2; [HK26], Theorem 6.5; [KPT], Theorems 6.2, 6.3, 6.9, 6.11 for graphs, K_n-free graphs, hypergraphs and A-free hypergraphs. For relations and set-valued functions: [EHN], Theorem 1.3.
4. If L has no unary relations, then K^< has the ordering property. CITED: [EHN], Section 1.2 ("It is well known that for every free amalgamation class K of relational structures the class K→ has ordering property"; for unary relations this fails, see the Warning after Definition 1.9); [KPT], Section 8, for graphs and hypergraphs.

**Corollary 3.2. PROVED from Facts 3.1.** Every free amalgamation class in a finite relational language answers Q2 positively. Examples in `tab:list`: the pure set, the Rado graph, the Henson graphs H_n, the Henson digraphs (T-generic directed graphs: forbid loops, 2-cycles and the tournaments in T), the random hypergraphs and the random A-free hypergraphs.

The complement of H_n is not a free amalgamation class, but complementation is a bijection between classes that preserves embeddings and automorphisms. So it also answers Q2 positively (PROVED). The same trick handles the generic digraph that omits I_n: the class of its free orderings is Ramsey ([JLNW], Section 2, item 10, by switching edges and non-edges), but EPPA for it is OPEN (Section 5).

### 3.2 Metric spaces and metric-like classes

1. EPPA for finite metric spaces (rational, integer or real distances): Solecki (2005) and Vershik (2008). CITED: [HKN-I], Theorem 1.1 (with a self-contained combinatorial proof); [KR], Section 6.2; [HK26], Section 7.1 and Example 7.8.
2. The free orderings of finite metric spaces are a Ramsey class: Nešetřil (2007). CITED: [HK26], Theorem 6.7 (with proof in Section 6.2.1); [KPT], Theorem 6.16 (stated there from an announcement of Nešetřil).
3. These classes have infinitely many relations. Classes with finitely many relations: the integer-valued metric spaces of diameter at most δ and, more generally, the primitive (not antipodal, not bipartite) metrically homogeneous graphs that are not tree-like. Their free orderings are a Ramsey class ([ABWH+], Theorem 1.1 (2a)) and their ages have coherent EPPA ([ABWH+], Theorem 1.2 (2b)). [Kon-BC] (abstract) is the first source for the Ramsey expansions of the primitive 3-constrained classes, and it notes that the completion algorithm also gives EPPA. These classes have SAP ([ABWH+], Section 4, `abwh.txt`, lines 766–768: the primitive parameters are "exactly the parameters where the class A^δ_(K1,K2,C0,C1) has strong amalgamation and contains at least one triangle with odd perimeter"). So they answer Q2 positively.
4. Conant's generalised metric spaces and Sauer's S-metric spaces: EPPA and Ramsey expansions in [Kon-MS] (abstract: "We also solve several open problems such as EPPA for Λ-ultrametric spaces, S-metric spaces or Conant's generalised metric spaces"). I checked the abstract and not the theorems. Ultrametric spaces are a negative case: for a set S of distances with at least two elements, the age of the ultrametric Urysohn space U_S has EPPA ([AKL], Section 10, item (iv): "U_S is Hrushovski"), its Ramsey expansion uses convex orders (same place), and the free orderings are not Ramsey (PROVED by Proposition 2.1 with ε = "distance at most λ" for the least λ ∈ S, and B = {u < v < w} with d(u, w) = λ < d(u, v) = d(v, w)).
5. Diversities: coherent EPPA and Ramsey free orderings. CITED: [HK26], Theorems 7.10 and 7.11 (from Hallbäck's construction).

### 3.3 What the experts say

[EHKN], Introduction, item (3) (CITED, `ehkn.txt`, lines 69–72): "In all cases known to the authors except for the class of all finite groups, whenever a class of structures C has EPPA then expanding a variant of C by linear orders gives a Ramsey expansion. This does not seem to be the case for two-graphs." The word "variant" matters: for E_n one needs convex orders, for the bipartite metric graphs a unary predicate and convex orders, and for two-graphs a graph of the switching class (Section 2). [HKN-E], Section 1.4 (CITED), adds: "whenever a Ramsey expansion of an EPPA class is known, the expansion only adds a 'small amount of information'", and states Conjecture 1.7: **every strong amalgamation class with EPPA has a precompact Ramsey expansion.** This conjecture is the correct form of Q2. It is OPEN ([HK26], Conjecture 8.1). The class of finite groups and the class of finite skew-symmetric bilinear forms are named there as test cases. The survey [Hub] (abstract and Section 1) describes the parallel between the classification programmes for Ramsey classes and for EPPA classes.

---

## 4. General criteria

### 4.1 A fixed-point criterion

**Proposition 4.1. PROVED from [KPT], Theorem 4.8.** Let A be homogeneous with SAP and let A^< be its generic ordering. If A^< is Ramsey, then Aut(A^<) has a fixed point in every compact Aut(A)-flow. In particular:
1. For every Aut(A)-invariant equivalence relation E on an Aut(A)-orbit O of tuples, there is an Aut(A^<)-invariant linear order on O/E.
2. For every Aut(A^<)-invariant function c from the (m+1)-element subsets of A to F_2 with δc = 0 (m ≥ 1), there is an Aut(A^<)-invariant function b from the m-element subsets to F_2 with δb = c. Here (δb)(X) is the sum of b(Y) over the m-element subsets Y of X. (The same holds for every finite field, with cochains on increasing tuples as in [G], Section 5.1.)

*Proof.* By [KPT], Theorem 4.8, Aut(A^<) is extremely amenable, so it has a fixed point in every compact Aut(A^<)-flow, in particular in every Aut(A)-flow. (1) The space LO(O/E) of linear orders on the countable set O/E is compact, and Aut(A) acts continuously on it, because the stabiliser of a class contains the stabiliser of a representative. (2) The set X_c = {b : δb = c} is a closed subset of the compact space F_2^binom(A,m). It is Aut(A^<)-invariant because c is invariant, and Aut(A^<) acts continuously on it. It is not empty: fix a_0 ∈ A, put b(Y) = c(Y ∪ {a_0}) if a_0 ∉ Y and b(Y) = 0 if a_0 ∈ Y; then δc = 0 on the (m+2)-sets that contain a_0 gives δb = c. ∎

**Proposition 4.2 (swapping classes). PROVED.** Let A be homogeneous with SAP, and let E be an Aut(A)-invariant equivalence relation on an Aut(A)-orbit O ⊆ A^k. Suppose that there are a, b ∈ O in different E-classes and h ∈ Aut(A) with h[a] = [b], h[b] = [a], such that the sets of entries of (a, b) and of (h a, h b) are disjoint. Then A^< is not Ramsey.

*Proof.* The proof constructs an element of Aut(A^<) that swaps [a] and [b]; then (1) of Proposition 4.1 fails. Let D be the substructure of A on the entries of a, b, h a, h b. Choose a linear order ≺ on D that agrees with < on the entries of (a, b), and such that the map (a, b) ↦ (h a, h b) preserves ≺ (the two sets of entries are disjoint, so we can copy the order and put the copy above). Then (D, ≺) is in the age of A^<. By the extension property of the Fraïssé limit A^<, there is an embedding f : (D, ≺) → A^< that fixes the entries of a and b. By homogeneity of A, f extends to σ ∈ Aut(A). Put a' = σ h a and b' = σ h b. Then (a', b') has the same type as (a, b) in A, and the same order type. So some g ∈ Aut(A^<) maps (a, b) to (a', b'). Since σ fixes a and b and preserves E, we get g[a] = [a'] = σ[b] = [b] and g[b] = [b'] = σ[a] = [a]. An Aut(A^<)-invariant linear order on O/E would have [a] before [b] and [b] before [a]. ∎

For a quantifier-free definable E, Proposition 2.1 gives the same conclusion with an explicit colouring.

**Remark 4.3 (the connection with the counterexamples of the note).** The "cocycle mechanism" of [R], Section 2 (Theorem 2.5), starts from an invariant cocycle that is not an invariant coboundary. Proposition 4.1 (2) shows by a fixed-point argument that over a finite field this never happens when A^< is Ramsey. [G], Lemma 5.1 and Corollary 5.2 (a), prove the same with invariant cones: an invariant cone kills the invariant cohomology, and every Ramsey structure has an invariant cone. For A = T (generic two-graph) and c = [R]: the group Aut(A_3) is transitive on increasing pairs, so an invariant b is constant, and δb is constant on triples. But [R] is not constant. So X_c has no Aut(A_3)-fixed point, and this is the same obstruction that gives W ≠ Ŵ for A_3 at d = 2 over F_2 ([R], Theorem 7.3). Over a field of characteristic 0 the set of solutions b is not compact, and Proposition 4.1 (2) gives nothing; compare [13b], Claim C11.

### 4.2 Necessary conditions in terms of the structure

**Corollary 4.4. PROVED from Propositions 2.1, 4.1, 4.2.** Let A be homogeneous with SAP. Each of the following implies that A^< is not Ramsey.
1. A has a quantifier-free definable equivalence relation ε on points, and there are points u, v, w with ε(u, w), not ε(u, v), and the same quantifier-free type of (u, v) and (v, w) in A (Proposition 2.1, with the order u < v < w). For example: E_n, the tournaments with parts, the bipartite metrically homogeneous graphs, the antichains of copies of Q, I_n[T].
2. Aut(A) can swap two classes of an invariant equivalence relation on an orbit of tuples, with disjoint entries (Proposition 4.2).
3. Some Aut(A)-invariant F_2-valued cocycle is not the coboundary of an Aut(A^<)-invariant cochain (Proposition 4.1 (2)). For example: the two-graph.
4. Aut(A) is not amenable (Proposition 4.6 below). For example: S(2), S(3), the generic partial order, P(3), I_n[S(2)].

In (1) the structure A^< does not have least supports up to length 1 (PROVED): the class [u] of u is supported by {u} and by {w}, and it is not supported by the empty set, because some automorphism of A^< maps u to v (u and v have the same 1-type) and so moves [u] to [v]. The note's `eg:least-supports` shows this for (Q, E, <). The two-graph shows that (3) occurs also for primitive structures with least supports.

### 4.3 One hypothesis that gives both properties

**Theorem 4.5. CITED (assembled from [HKN-E], [EHN], [HN], [HK26]).** Let L be a finite relational language and let E be a free amalgamation class of L-structures (for example all finite L-structures). Let K ⊆ E be a hereditary class of irreducible structures with SAP that is a *locally finite automorphism-preserving subclass* of E ([HKN-E], Section 11; [HK26], text after Theorem 7.6). Then:
1. K has coherent EPPA ([HKN-E], Theorem 1.6, with coherent EPPA of E from [EHN], Theorem 1.7 or [SS], Theorem 1.7 (ii));
2. K^< is a Ramsey class ([HK26], Theorem 6.15, the survey form of [HN], Theorem 2.11, applied to R = E^<, which is a Ramsey class by [EHN], Theorem 1.2, and [HK26], Theorem 6.5; K^< is a locally finite subclass of E^< by [HK26], Lemma 6.23, because automorphism-preserving completions are strong; K^< consists of irreducible structures because of the order).

So K answers Q2 positively. This is how [HK26] proves Theorems 7.10 and 7.11 for diversities (there E is the class of all finite structures in the language of diversities) (proof of Theorem 7.11, `hk26.txt`, lines 2244–2248), and it covers the metric spaces ([HK26], Example 7.8) and the primitive metrically homogeneous graphs ([ABWH+], Sections 4 and 4.6). [HK26], Section 7.1.1, says: "we obtained all the ingredients for a proof of EPPA in an intermediate step for a proof of the Ramsey property."

*Where Theorem 4.5 does not apply.* (a) Two-graphs have no automorphism-preserving completions ([EHKN], Remark 8.1 and Section 6). (b) E_ω is the class of metric spaces with distances 1 and 3 (the only forbidden triangle is (1, 1, 3), so "distance at most 1" is an equivalence relation, and every equivalence relation arises; PROVED). [HN], Section 2 (`hn-ramsey.txt`, lines 590–606), shows that this class is not a locally finite subclass of the class R used there: the cycle with one edge of length 3 and all other edges of length 1 has no completion, but all its proper substructures have one (CITED).

### 4.4 Amenability, unique ergodicity and Kechris–Rosendal

**Proposition 4.6. PROVED from [KPT], Theorems 4.8 and 7.5 (i).** Let A be homogeneous with SAP. If A^< is Ramsey, then Aut(A) is amenable.

*Proof.* Let G = Aut(A) and let X be a G-flow. Aut(A^<) is extremely amenable ([KPT], Theorem 4.8), so it fixes some x_0 ∈ X. Let Y be the closure of G · x_0. By [KPT], Theorem 7.5 (i), applied to K = age(A)^<, there is a continuous G-map φ : X_K → Y with φ(<) = x_0, and X_K = LO(A) ([KPT], Proposition 7.1). The uniform measure μ on LO(A) (each linear order of an n-element set has measure 1/n!; [AKL], Section 9) is invariant under every permutation of A, so it is G-invariant. Then φ_*μ is a G-invariant probability measure on Y ⊆ X. ∎

[AKL], Proposition 9.3, proves this under the additional hypothesis of the ordering property ("excellent pair").

**Consequences.**
1. EPPA implies amenability (Lemma 1.11), and so does the Ramsey property of A^< (Proposition 4.6). So a non-amenable Aut(A) excludes both. Non-amenable examples: the generic partial order (Kechris–Sokić, CITED via [PS], Section 3.1, item 4, and [AKL], Section 1.2), S(2) and S(3) ([PS], Theorem 5.1; [Z], Theorem 1.1 for S(3)), P(3) ([PS], Theorem 5.3), I_n[S(2)] and S(2)[I_n] ([PS], Corollary 2.1). [PS], Corollary 6.1, draws the same conclusion for EPPA.
2. Neither property implies the other. EPPA without Ramsey generic ordering: Section 2. Ramsey generic ordering without known EPPA: the random tournament and the generic I_n-free digraph (EPPA OPEN, Section 5). Ramsey generic ordering without EPPA: (Q, <) (the generic ordering is the universal permutation, Ramsey by [BF], Theorem 1.2; no EPPA by Lemma 1.11).
3. **Unique ergodicity.** Let A be transitive, homogeneous in a finite relational language, with no algebraicity and weak elimination of imaginaries. If age(A) has EPPA, then: the action of Aut(A) on LO(A) is minimal and uniquely ergodic, and age(A)^< has the ordering property (CITED: [JT], Theorem 1.2 and Corollary 1.4; the fixed point case of Theorem 1.2 is excluded by Lemma 1.11). If moreover A^< is Ramsey, then LO(A) is the universal minimal flow of Aut(A) ([KPT], Theorem 7.5 (ii)), and Aut(A) is uniquely ergodic ([AKL], Proposition 8.1: G is uniquely ergodic if and only if its universal minimal flow is). This holds for the random graph, the Henson graphs and the random hypergraphs ([AKL], Theorem 1.4; [JT], list after Theorem 1.2).
4. Unique ergodicity does not imply that A^< is Ramsey. E_ω has EPPA and Aut(E_ω) is uniquely ergodic ([AKL], Section 10, item (ii)), but E_ω^< is not Ramsey (Corollary 2.3); here the universal minimal flow is the space of convex orders, a proper subflow of LO. The generic n-partite tournaments behave in the same way ([PS], table on page 4: amenable and uniquely ergodic; [HJKS]: EPPA; Corollary 2.8: not Ramsey).
5. **Kechris–Rosendal.** By Fact 1.3 (2), EPPA means that Aut(A) is the closure of a chain of compact subgroups. Compact subgroups have finite orbits, so they cannot preserve a linear order (Lemma 1.11). The Ramsey property of an ordered expansion A^+ means that Aut(A^+) is extremely amenable ([KPT], Theorem 4.8), and an extremely amenable subgroup of Sym(ω) preserves a linear order ([KPT], proof of Theorem 4.7). So the Ramsey expansion must destroy all non-trivial compact subgroups. [HKN-E], Section 1.4, calls the absence of a definable global order for EPPA classes "one of the main dividing lines", with reference to [JT]. Under EPPA and APA, Aut(A) has ample generics ([HK26], Section 7.1.2, after Hodges, Hodkinson, Lascar and Shelah; [KR], Section 6); this is not related to Q2.
6. Ivanov asked whether every structure with an amenable automorphism group has a precompact Ramsey expansion ([HK26], text after Conjecture 8.1, CITED; the source is A. Ivanov, Math. Logic Quart. 61 (2015), not downloaded). Since EPPA implies amenability, a positive answer would imply Conjecture 1.7 of [HKN-E] for ω-categorical structures.

---

## 5. The structures of the note

### 5.1 Three lemmas for the table

**Lemma 5.1 (generic orderings of partial orders). PROVED.** The class of free orderings of finite partial orders is not a Ramsey class. So the generic ordering of the universal homogeneous partial order is not Ramsey.

*Proof.* The proof colours incomparable pairs by a linear extension. Let I be the ordered structure {x < y} with x, y incomparable; it is unique up to isomorphism. Let B have six points x_1 < y_1 < z_1 < x_2 < y_2 < z_2, with z_1 <_P x_1 and x_2 <_P z_2 as the only comparabilities. Let C be any finite ordered partial order, and let ⊏ be a linear extension of <_P on C. Colour a copy {x < y} of I red if x ⊏ y and blue otherwise. Let B' be a copy of B, with the same names for its points. If all copies of I in B' are red, then x_1 ⊏ y_1 ⊏ z_1; but z_1 <_P x_1 gives z_1 ⊏ x_1. If all are blue, then z_2 ⊏ y_2 ⊏ x_2; but x_2 <_P z_2 gives x_2 ⊏ z_2. Both cases are impossible. ∎

The same conclusion follows from the non-amenability of the automorphism group of the generic partial order (Kechris–Sokić; CITED via [PS], Section 3.1, item 4) and Proposition 4.6.

**Lemma 5.2 (A_1). PROVED.** Let A_1 be the dense circular order with an independent generic linear order (the structure A_1 of [G] and [R]). The age of A_1 is the class of free orderings of finite circular orders, and it is not a Ramsey class.

*Proof.* The first claim: A_1 is the reduct (A; C_L, <) of the universal permutation (A; <, L), where C_L is the circular order of L ([G], Corollary 4.9 (a)). Every finite circular order with every linear order occurs, since a finite circular order is the circular order of some linear order L (cut it at any point), and L and < are independent in the universal permutation. Now the colouring. For a linear order L, let C_L(x, y, z) hold if x L y L z or y L z L x or z L x L y. Let P be the ordered structure on two points (it is unique, because C is ternary). Let B have four points 1 < 2 < 3 < 4 with the circular order of the cyclic sequence (1, 3, 2, 4). Let C be a finite ordered circular order with circular order Cyc. Fix c_0 ∈ C and let L be the linear order with c_0 first and x L y if and only if Cyc(c_0, x, y), for x, y ≠ c_0. Then C_L = Cyc. Colour a copy {x < y} of P red if x L y and blue otherwise. For a copy B' of B, the restriction L|B' is a linear order with C_(L|B') = Cyc|B', which is the cyclic order (1, 3, 2, 4). If all pairs of B' were red, L|B' would be <, with the cyclic order (1, 2, 3, 4). If all were blue, L|B' would be the reverse of <, with the cyclic order (1, 4, 3, 2). Both differ from (1, 3, 2, 4) (for example on the triple {1, 2, 4}). ∎

**Lemma 5.3 (tournaments inside I_n[T^∞]). PROVED.** Let 2 ≤ n < ω. The age of I_n[T^∞] has EPPA if and only if the class of finite tournaments has EPPA.

*Proof.* The proof works copy by copy. (⇒) Let A be a finite tournament and C an EPPA-witness for A in the age of I_n[T^∞]. The relation "adjacent or equal" is an equivalence relation on C, and A lies in one class X. Let p be a non-empty partial automorphism of A and g ∈ Aut(C) an extension. Then g maps X onto the class of g(dom p), which is X. So g|X ∈ Aut(X) extends p, and X is a tournament EPPA-witness for A. (⇐) Let A be in the age, with classes A_1, ..., A_m (m ≤ n). Let D be a finite tournament that contains each A_i as a substructure (take disjoint copies and orient the other pairs arbitrarily), and let B be a tournament EPPA-witness for D. Let C be the union of n disjoint copies B_1, ..., B_n of B, with no edges between copies, and embed A by A_i ⊆ D ⊆ B_i. A partial automorphism p of A maps the classes that meet dom p injectively to classes; extend this to a permutation σ of {1, ..., n}. For each i, the restriction of p to A_i is a partial automorphism of D (after the identifications A_i ⊆ D and A_σ(i) ⊆ D); extend it to g_i ∈ Aut(B). The map that sends B_i to B_σ(i) by g_i (and by the identity of B where p does not meet A_i) is an automorphism of C that extends p. ∎

### 5.2 The table

Columns: M is the structure of the note (entry of `tab:list`, or A_1 to A_4 of [G]). M⁻ is M without the order < of `conv:linear-order`; if M has no linear order among its relations, M⁻ = M. "EPPA" is the status of EPPA for the age of M⁻. "M⁻^< Ramsey" is the status of the Ramsey property for the free orderings of the age of M⁻ (equivalently, for the generic ordering of M⁻ when the age of M⁻ has SAP; all entries of `tab:list` have no algebraicity, so SAP holds). "M = M⁻^<" says whether M is itself the generic ordering of M⁻.

| No. | M | M⁻ | EPPA of age(M⁻) | M⁻^< Ramsey | M = M⁻^< ; remarks |
|---|---|---|---|---|---|
| 1 | Eq = (N, =) | M | yes, PROVED (every partial bijection of a finite set extends to a permutation of it) | yes: the limit is (Q, <); CITED [KPT], Theorem 6.5 (finite Ramsey theorem) | — |
| 2 | Ord = (Q, <) | Eq | yes (row 1) | yes (row 1) | yes; M Ramsey |
| 3 | universal homogeneous partial order P | M | no: PROVED (Corollary 1.13 (2)); CITED [PS], Corollary 6.1 | no: PROVED (Lemma 5.1); also from non-amenability (Kechris–Sokić via [PS]) and Proposition 4.6 | — ; its Ramsey expansion uses linear extensions ([JLNW], Section 2, item 8) |
| 4 | antichain (N, ∅) | M | yes (as row 1) | yes (as row 1) | — |
| 5 | antichain of n copies of Q, 2 ≤ n ≤ ω | M | no: PROVED (Corollary 1.13 (2)) | no: PROVED (Proposition 2.1 with ε = "comparable or equal"; B = {u < v < w}, u <_P w, v in another class) | — |
| 6 | Q-chain of antichains | M | no: PROVED (Corollary 1.13 (2)) | OPEN (not determined here; Proposition 2.1 does not apply, because the classes are ordered by <_P, and I found no other obstruction; not needed for Q2) | — |
| 7 | random tournament T^∞ | M | OPEN (Herwig–Lascar question; [HK26], Question 8.9) | yes: CITED [JLNW], Section 2, item 2 (Abramson–Harrington, Nešetřil–Rödl); also PROVED by the bijection with ordered graphs of the note's `rmk:ordered-tournament` and [KPT], Theorem 6.2 | — ; Aut(T^∞) amenable and uniquely ergodic ([PS], table) |
| 8 | local order S(2) | M | no: PROVED (Corollary 1.13 (3)); CITED [PS], Corollary 6.1 | no: Aut(S(2)) not amenable (CITED [PS], Theorem 5.1) and Proposition 4.6; the generic ordering is A_2 (below) | — |
| 9 | T-generic directed graph | M | yes, coherent: CITED [SS], Theorem 1.7 (ii) and Lemma 4.5; [EHN], Theorem 1.7 (free amalgamation class: forbid loops, 2-cycles and T) | yes: CITED [EHN], Theorem 1.2; [JLNW], Section 2, item 11 | — ; positive answer to Q2 |
| 10 | generic directed graph without I_n, 3 ≤ n < ω | M | OPEN (CITED: [HK26], Section 8.2, "EPPA is also open for the class of all finite oriented graphs with no independent set of size k, k ≥ 3"; Question 8.11) | yes: CITED [JLNW], Section 2, item 10 | — |
| 11 | I_n[T], T ∈ {T^∞, S(2)}, 2 ≤ n < ω | M | T = T^∞: OPEN, equivalent to EPPA for tournaments (Lemma 5.3). T = S(2): no, PROVED (Corollary 1.13 (3)); CITED [PS], Corollary 6.1 | no: PROVED (Proposition 2.1 with ε = "adjacent or equal"; B = {u < v < w}, u, w adjacent, v in another copy) | — |
| 12 | n-partite tournament n ∗ I_∞, 2 ≤ n ≤ ω | M | yes: CITED [HJKS], Theorem 1.1 | no: PROVED (Corollary 2.8 (1)) | — ; counterexample to Q2 |
| 13 | semigeneric directed graph | M | yes: CITED [HJKS], Theorem 1.2 | no: PROVED (Corollary 2.8 (1)) | — ; counterexample to Q2 |
| 14 | S(3) | M | no: PROVED (Corollary 1.13 (4)); CITED [PS], Corollary 6.1 | no: Aut(S(3)) not amenable (CITED [Z], Theorem 1.1; [PS], Theorem 5.1) and Proposition 4.6 | — |
| 15 | P(3) | M | no: Aut(P(3)) not amenable (CITED [PS], Theorem 5.3) and Lemma 1.11; [PS], Corollary 6.1 | no: [PS], Theorem 5.3, and Proposition 4.6 | — |
| 16 | Rado graph R | M | yes, coherent: Hrushovski (CITED via [EHKN], page 1); [BHK], Theorem 1.1 (table); [SS], Theorem 1.7 (ii) | yes: CITED [KPT], Theorem 6.2 | — ; positive |
| 17 | Henson graph H_n, 3 ≤ n < ω | M | yes, coherent: Herwig (CITED via [AKL], Section 1.2); [SS], Theorem 1.7 (ii) | yes: CITED [KPT], Theorem 6.3 | — ; positive |
| 18 | complement of H_n | M | yes: PROVED (complement of row 17) | yes: PROVED (complement of row 17) | — ; positive |
| 19 | n copies of K_ω, 1 ≤ n ≤ ω | M | yes: n = 1 as row 1; n ≥ 2 PROVED (Proposition 2.2) | n = 1: yes ([KPT], Theorem 6.5, the case EQ_1). n ≥ 2: no, PROVED (Corollary 2.3); CITED [KPT], Theorem 6.4 (n = ω), [HK26], Example 5.2 (n = 2) | — ; counterexample to Q2 for n ≥ 2 |
| 20 | complement of row 19, 2 ≤ n ≤ ω | M | yes (complement of row 19) | no (complement of row 19) | — ; counterexample to Q2 |
| 21 | (Q, <, <) | (Q, <_2) ≅ Ord | no: Corollary 1.13 (1) | yes: M⁻^< is the universal permutation, row 25 | no; M itself is Ramsey (Aut(M) = Aut(Q, <), [KPT], Theorem 6.5) |
| 22 | (Q, <, >) | ≅ Ord | no | yes (row 25) | no; M Ramsey (same group as row 21) |
| 23 | rational blocks of reversed rationals | (A, <_2) ≅ Ord | no | yes (row 25) | no; M Ramsey ([BF], Theorem 1.2: the age of every countable homogeneous permutation is a Ramsey class) |
| 24 | reversed rational blocks of rationals | ≅ Ord | no | yes (row 25) | no; M Ramsey ([BF]) |
| 25 | universal homogeneous permutation | ≅ Ord | no | yes: CITED [BF], Theorem 1.2 | yes |
| 26 | random hypergraph of type L_0 | M | yes, coherent: Herwig 1995 (via [HK26], Section 7.1); [SS], Theorem 1.7 (ii) with F empty | yes: CITED [KPT], Theorem 6.9 | — ; positive |
| 27 | random A-free hypergraph | M | yes, coherent: [SS], Theorem 1.7 (ii) (irreducible hypergraphs are Gaifman cliques) | yes: CITED [KPT], Theorem 6.11 | — ; positive |
| 28 | random ordered graph | R | yes (row 16) | yes (row 16) | yes |
| 29 | random K_n-free ordered graph | H_n | yes (row 17) | yes (row 17) | yes |
| 30 | (Q, E, <), 2 ≤ n ≤ ω | E_n | yes: PROVED (Proposition 2.2) | no: PROVED (Corollary 2.3); [KPT], Theorem 6.4 for n = ω | yes; **counterexample to Q2** (but no least supports) |
| 31 | random ordered hypergraph | row 26 | yes | yes ([KPT], Theorem 6.9) | yes |
| 32 | random A-free ordered hypergraph | row 27 | yes | yes ([KPT], Theorem 6.11) | yes |
| 33 | generic ordered tournament | T^∞ | OPEN (row 7) | yes (row 7) | yes |
| 34 | generic partial order with a linear extension | P | no (row 3) | no (row 3) | no; M itself is Ramsey ([JLNW], Section 2, item 8, after Paoli–Trotter–Walker and Nešetřil–Rödl) |
| A_1 | circular order with a generic linear order | dense circular order | no: PROVED (Corollary 1.13 (5)) | no: PROVED (Lemma 5.2); also [G], Corollary 5.2 (d) | yes |
| A_2 | local order with a generic linear order | S(2) | no (row 8) | no (row 8); also [G], Corollary 5.2 (d) | yes ([G], Corollary 4.9 (b): A_2 is a reduct of the universal permutation with two colours, so all orders occur) |
| A_3 | generic two-graph with a generic linear order | T | yes: CITED [EHKN], Theorem 1.1; coherent [BHK], Theorem 1.1 | no: PROVED (Proposition 2.5); CITED [EHKN], Corollary 7.2; [G], Corollary 5.2 (d) | yes; **counterexample to Q2 with no algebraicity and least supports** ([13b], [LS], Proposition 4.1) |
| A_4 | separation relation with a generic linear order | separation relation | no: PROVED (Corollary 1.13 (5)) | no: PROVED (below) | yes |

*Proof for A_4.* By [G], Proposition 5.4 (a), A_4 is homogeneous and Aut(A_1) has index 2 in Aut(A_4). The separation relation determines the circular order up to reversal. So Aut(A_4) acts on the two-element set {C, C^rev} of circular orders that induce Sep. The stabiliser of C contains the pointwise stabiliser of any three points, so it is open, and the action is continuous. Some automorphism of A_4 is not in Aut(A_1), so it maps C to C^rev, and the action has no fixed point. So Aut(A_4) is not extremely amenable, and A_4 is not Ramsey by [KPT], Theorem 4.8. The age of A_4 is the class of free orderings of finite separation relations, since the age of A_1 is the class of free orderings of finite circular orders (Lemma 5.2). ∎

*Comments on the rows 21–25.* The order < of `conv:linear-order` is <_1. M⁻ = (A, <_2) is a countable linear order. It is dense and has no end points, because M is homogeneous and its age contains three-element chains in every position. By Cantor's theorem M⁻ ≅ (Q, <). Its age (finite linear orders) has SAP, and its free orderings form the class of all finite permutations (two linear orders).

**Summary of the table.** The age of M⁻ has EPPA in the rows 1, 2, 4, 9, 12, 13, 16–20, 26–32 and A_3 (CITED or PROVED). It has no EPPA in the rows 3, 5, 6, 8, 14, 15, 21–25, 34, A_1, A_2, A_4 and in row 11 with T = S(2). EPPA is OPEN in the rows 7, 10, 33 and in row 11 with T = T^∞. Among the rows with EPPA, the generic ordering is Ramsey in the rows 1, 2, 4, 9, 16–18, 19 (n = 1), 26–29, 31, 32, and it is not Ramsey in the rows 12, 13, 19 and 20 (n ≥ 2), 30 and A_3.

---

## 6. Computations

The finite parts of Lemma 2.4, Lemma 2.6, Proposition 2.5, Lemma 5.1, Lemma 5.2 and Proposition 2.2 were checked by `experiments/local-coefficients/examples/eppa13c_checks.rs` (no dependencies).

Command (from `experiments/local-coefficients`):

```
rustc -O --edition 2021 examples/eppa13c_checks.rs -o $SCRATCH/eppa13c_checks && timeout 600 $SCRATCH/eppa13c_checks
```

Output (0.13 s):

```
(1) n = 3: 8 graphs, 2 two-graphs, all represented, switching classes = fibres: ok
(1) n = 4: 64 graphs, 8 two-graphs, all represented, switching classes = fibres: ok
(1) n = 5: 1024 graphs, 64 two-graphs, all represented, switching classes = fibres: ok
(1) n = 6: 32768 graphs, 1024 two-graphs, all represented, switching classes = fibres: ok
(2) graphs on 4 points whose two-graph has exactly 2 triples: 48; none is complete or empty: ok
(3) linear extensions of the 6-point poset B: 180; none makes the incomparable pairs monochromatic: ok
(4) the cyclic order (1,3,2,4) differs from the cyclic orders of < and of >: ok
(5) EPPA-witness construction of Proposition 2.2: 5791 (B, p) pairs checked: ok
all checks passed
```

The numbers of two-graphs agree with the formula 2^binom(n-1, 2) (one two-graph for each graph on n − 1 points, by Lemma 2.4 with c_0 isolated). Item (5) runs the construction of the proof of Proposition 2.2 for the classes K_(ω,ω), K_(2,ω), K_(ω,2), K_(3,3), K_(2,2), all B with at most 4 points and all partial automorphisms p of B, and verifies that the constructed map is an automorphism of C that extends p.
