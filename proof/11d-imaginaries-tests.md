# 11d. Imaginary local coefficients: tests and refutation attempts (Task X)

This report belongs to the work on `experiment.tex` ("the note"). It continues `proof/11a-imaginaries-d1.md` ([11a]), `proof/11b-imaginaries-main-step.md` ([11b]) and `proof/11c-imaginaries-reconstruction.md` ([11c]). It uses the definitions of [11a], Section 1: imaginary orbits, G-maps, the sets J_d(I), the imaginary local coefficients v|^eq_I, the spaces E^eq_I and the imaginary local closure W^eq. The working definitions of the task are used without change.

References. [KPT] Kechris, Pestov, Todorcevic, GAFA 15 (2005) (`KPT05` of the note; I read `scratchpad/dl/kpt/kpt.txt`). [Bod12] Bodirsky, *Complexity classification in infinite-domain constraint satisfaction*, arXiv:1201.0856 (`Bod12` of the note; `scratchpad/dl/bod/bod.txt`). [B14] Bodirsky, *New Ramsey classes from old*, Electron. J. Combin. 21(2) (2014), #P2.22 (`scratchpad/agents/dl-bodirsky/bodirsky.txt`). [YBK] is `YBK26` of the note. [Ev] is Evans, *Permutation modules for Ramsey structures*, arXiv:2603.29606 (`Eva26` of the note; `scratchpad/dl/evans/evans.txt`). [Mac91] is Macpherson, *Interpreting groups in ω-categorical structures*, J. Symbolic Logic 56 (1991) 1317–1324 (abstract only, read on the page of the journal). [02] and [04] are `proof/02-gaps.md` and `proof/04-refutation-nonfree.md`. Here `scratchpad` is `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad`. Labels such as `lem:extraction` are labels of the note.

**Status marks.** PROVED: this report gives a complete proof. CITED: the statement is at the place given, and I read it there. COMPUTED: a program checked it on finitely many instances; Section 6 gives the command. OPEN: not known to me.

**Status of this file.** Finished (the first run was interrupted by a restart of the machine; this second run added Sections 3.4, 4.6, the Fact and Corollary on groups in Section 4.2, the runs R10 to R12, and a new Section 0). Nobody has checked it.

---

## 0. Result

**Short answer.** I found no counterexample. In every test, local coefficients with imaginaries give W = W^eq for the Ramsey structures with no algebraicity, and also for the two Ramsey structures with algebraicity that I tested. The results are of three kinds.

1. *Proofs for two structures.* For the convexly ordered equivalence relation CE = (Q x Q, E, <_lex), every equivariant W satisfies W = W^eq for d = 1 ([11a]) and for d = 2 (Theorem 2.9), although W ≠ Ŵ for some W. The proof lists the imaginary sorts by hand (Lemma 2.3) and lifts their cogs with point moves and class moves. [11c], Proposition 7.1, proves the case d = 2 by another route. For the grid (Q x Q with rows and columns; Ramsey, with algebraicity), every equivariant W satisfies W = W^eq for every d (Theorem 3.4), although W ≠ Ŵ for some W; so the same holds at level 1 for its blow-ups, which are Ramsey structures with no algebraicity.
2. *Computations.* A new program finds the imaginary sorts of a structure from its age and decides W ∩ V_S = W^eq ∩ V_S on finite instances. It found no instance with W ≠ W^eq in 379 358 instances over ten Ramsey structures: CE (d ≤ 3), two nested convex equivalence relations, the convexly ordered C-relation, CE and the C-relation with a generic linear order, the blow-ups at level 1 of `paired`, of the C-relation and of the grid (these eight have no algebraicity), the grid and `paired` (these two have algebraicity) (Section 6, Tally).
3. *Excluded mechanisms.* In a Ramsey structure every imaginary orbit carries a G-invariant linear order (Lemma 4.1). This excludes the mechanisms of the known counterexamples to W = W^eq of the form (Q, E, <): a finite sort for 3 ≤ n < ω, a symmetric sort for n = ω and d = 2. The other known counterexamples come from the structures A_1, ..., A_4 of [02] and [04] (A_1 is the structure of `rmk:conj-false`), which are not Ramsey and have least supports up to length 2, and from their blow-ups; for Ramsey structures with least supports, Chapter 4 of the note excludes the failure that occurs in A_1, ..., A_4. No imaginary sort carries an infinite invariant group, by a theorem of Macpherson (Corollary 4.3). The imaginary main step (MS^eq) over ∅ is the special case W = Cog_F(Q) of W = W^eq (Lemma 4.4).

The general statement "Ramsey + no algebraicity implies W = W^eq for all d" stays OPEN. So the answer to the question of the author is positive in every case that I could decide, by proof or by computation, and OPEN in general. The definition of W^eq in [11a] (all imaginary local coefficients, collected for each imaginary orbit) needed no change in these cases.

| | statement | status | where |
|---|---|---|---|
| 1 | CE: the age is a Ramsey class ([KPT], Section 6 (A), Theorem 6.6 and Corollary 6.8); no algebraicity; least supports fail already for length 1 | CITED / PROVED | Section 2.1 |
| 2 | CE: the invariant equivalence relations on the two orbits of increasing pairs: 9 on Q_N (different classes), 5 on Q_E (one class); all are "keep a point, its class, or nothing, at each coordinate" | PROVED, and COMPUTED | Lemma 2.3, Section 6 |
| 3 | CE: up to isomorphism there are 8 imaginary orbits I with J_2(I) non-empty; the sets J_2(I) have 1, 1, 1, 1, 4, 1, 3, 2 elements | PROVED, and COMPUTED | Lemma 2.5 |
| 4 | CE, d = 1: every equivariant W satisfies W = W^eq | CITED ([11a], Proposition 4.7); recomputed | Section 2.2 |
| 5 | CE, d = 2: every equivariant W ⊆ Lin_F binom(CE, 2) satisfies W = W^eq, for every field F; W ≠ Ŵ for some W | PROVED (uses the conclusion of the conjecture for Ord and d ≤ 2, [YBK], Theorem 8.14, CITED) | Theorem 2.9 |
| 6 | CE: (MS^eq) holds for the two orbits of increasing pairs (S = ∅) | PROVED | Lemma 2.8, Section 4.6 |
| 7 | CE: no instance with W ≠ W^eq (61 044 instances for d = 2, 1104 for d = 3) | COMPUTED | Section 6, R3, R9 |
| 8 | Two nested convex equivalence relations A_nest: Ramsey (A_nest is the blow-up of CE at level 1); 16, 6 and 10 invariant equivalence relations on the three orbits of pairs; no instance with W ≠ W^eq for d = 1 and d = 2 | PROVED in [11a] / COMPUTED | Section 3.1, R2, R4 |
| 9 | Convexly ordered binary branching C-relation A_C: Ramsey ([Bod12], Example 8.1.8; [B14], page 2); one orbit of pairs with 7 invariant equivalence relations (point, meet, point and meet); W = W^eq for d = 1 (by `cor:degree-one`); no instance with W ≠ W^eq for d = 2 | CITED / PROVED (d = 1) / COMPUTED (d = 2) | Section 3.2, R7 |
| 10 | CE and A_C with a generic linear order (Ramsey by [B14], Theorem 1.3): the same lattices of relations as CE and A_C; no instance with W ≠ W^eq for d = 2 (and d = 1 for CE) | CITED / COMPUTED | Section 3.3, R8, R11 |
| 11 | Blow-ups at level 1 of `paired` and of A_C (Ramsey, no algebraicity, by [11a], Proposition 5.2): no instance with W ≠ W^eq for d = 1 and d = 2 | COMPUTED | Section 6, R10 |
| 12 | The grid (Ramsey, algebraicity through imaginaries): every orbit is a product of two orbits of Ord; W = W^eq for every d and every F; W ≠ Ŵ for some W; hence W = W^eq at level 1 for its blow-ups Grid_d[Q] (Ramsey, no algebraicity, no least supports); at d = 2 two different real orbits of pairs are isomorphic G-sets; no instance with W ≠ W^eq for Grid_1[Q] at level 2 | PROVED (uses [YBK], Theorem 8.14, CITED), and COMPUTED for d ≤ 2 | Theorem 3.4, R12 |
| 13 | d = 1 without (D2): the blow-ups CE_2[Q] and Grid_d[Q] (Ramsey, no algebraicity, (D2) of [11a] fails) satisfy W = W^eq for every equivariant W ⊆ Lin_F binom(A, 1) | PROVED (Theorems 2.9 and 3.4 with Lemma 3.5) | Remark 3.7 |
| 14 | Every imaginary orbit of a Ramsey structure carries a G-invariant linear order. So finite imaginary orbits have one element, and an invariant equivalence relation with finite classes is equality | PROVED (from `thm:kpt`) | Lemma 4.1 |
| 15 | No imaginary sort (over a finite set S) carries an infinite Aut(A/S)-invariant group structure, for example a vector space | PROVED from Macpherson's theorem (CITED, abstract only) | Corollary 4.3 |
| 16 | Without algebraicity, (MS^eq) for an orbit Q over ∅ is equivalent to W = W^eq for W = Cog_F(Q) | PROVED (from [11c], Proposition 4.3) | Lemma 4.4 |
| 17 | The obvious candidates for a counterexample fail: finite and symmetric sorts (item 14), sorts with a group structure (item 15), algebraicity (`paired`, the grid), binary definability among imaginaries (C-relation, X2 of CE) | PROVED / COMPUTED | Section 4 |
| 18 | "Ramsey + no algebraicity implies W = W^eq for all d" | OPEN | Section 5 |

**Corrections and remarks on the observations of the task.** (O1)–(O3) are proved in [11a] and [11b]; my computations agree with them. Item 14 strengthens (O3): an extremely amenable group fixes a linear order on every imaginary orbit, not only a point of every finite orbit. (O4) agrees with [11a], Proposition 4.4, and with my runs on 3 classes (R2). (O5) is studied in [11b]; I did not use it. (O6) is the reason why the proof of Theorem 2.9 needs class moves besides point moves: a class is defined by each of its points, so a move that changes a class must move the points of the class too, and the order of the sorts in the induction must put P1 before P2 and X2 after the point sort (Remark 2.10 (2)). The proof of Theorem 2.9 does not use the Ramsey property; it uses the explicit automorphism group of CE and the theorem of [YBK] for Ord. The working definitions of the task are used without change.

---

## 1. Method of the computations

The program `experiments/local-coefficients/examples/imaginaries_tests.rs` computes W^eq ∩ V_S from the age of the structure alone, for every d. It does not use a list of sorts written by hand. Section 6 gives the commands.

1. *Orbits and pair types.* By homogeneity, the orbits of d-sets are the structures with d points. A *pair type* between orbits O and O' is a joint type of the two structures: an orbit of pairs (a, a') with a ∈ O, a' ∈ O'. Pair types compose by amalgamation, as in `src/primitive.rs`.
2. *Sorts.* An invariant equivalence relation on O is a set of pair types of (O, O) that contains the identity and is closed under converse and composition. The program lists all of them: the relations generated by one pair type, and their joins until nothing new appears. A *sort* is a pair (O, ~). Every imaginary orbit I with J_d(I) ≠ ∅ is isomorphic to a sort, and the condition of W^eq at I is the condition at that sort ([11a], Lemma 1.7 (2) and (3)).
3. *G-maps.* A G-map p : O' → O/~ is determined by its graph {(a, a') : p(a') = [a]}. This graph is ~ ∘ ρ for one pair type ρ of (O, O') with ρ ∘ ρ^(-1) ⊆ ~; conversely, every such ρ gives a G-map. (Proof: the G-orbit ρ of one pair (a, a') of the graph satisfies these conditions, and p(a') = [a] for every (a, a') ∈ ρ.) The program lists J_d(O/~) as the distinct graphs.
4. *Coefficients.* Let x be a finite structure, a' a d-set of x and (O', graph) ∈ J_d(O/~). The imaginary e = p(a') is the class of a tuple a of an amalgam y of x and ρ. The coefficient of a vector u on x at e, at a map (O'', graph'') ∈ J_d(O/~), is the sum of u(b) over the d-sets b of x in O'' with (a, b) ∈ graph''.
5. *Closure.* E^eq is spanned by the coefficients of the generators at the imaginaries p(a'), a' in their supports. The conditions on V_S are the coefficients at the imaginaries p(a'), a' ⊆ S, composed with the linear functions that vanish on E^eq. Only these imaginaries carry non-zero coefficients of a vector of V_S.
6. *W ∩ V_S* is bounded from below by translates in random windows (method B of `experiments/local-coefficients/README.md`) and decided by the criterion of Evans (method C). Method C is exact for a Ramsey structure. For every structure it is an upper bound, so "Evans bound < W^eq ∩ V_S" proves W ≠ W^eq.

*Checks done by the program on every instance.* W^eq ∩ V_S ⊆ Ŵ ∩ V_S (Proposition 1.8 (1) of [11a]); every vector of a window, and the whole Evans bound, lie in W^eq ∩ V_S. (The Evans bound lies in W^eq ∩ V_S for every structure: each condition of W^eq at an imaginary over S is a G_S-invariant linear function, hence a function of Ω_S.) None of these checks failed.

*Validation.* For d = 1 the program reproduces the tables of [11a], Section 7, which use sorts written by hand: for CE over F_2, (3, 5): 217 instances, 26 with W^eq < Ŵ, 217 with W = W^eq; for (Q, E, <) with 3 classes over F_3, (3, 5): 1575, 116, 1517, 58 counterexamples, 0 undecided, 174 — the same numbers. For CE and d = 2 it finds exactly the sorts and maps of Lemmas 2.3 and 2.5. The theories were checked as in the README: their extensions agree with a brute force over the slots, the ages are hereditary and have strong amalgamation on small structures, and the numbers of structures with 1, ..., 6 points are 2^(k−1) (CE), 3^(k−1) (two nested relations), the Catalan numbers 1, 1, 2, 5, 14, 42 (C-relation), and 1, 4, 24, 192, 1920, 23040 = k! 2^(k−1) (CE with a generic order). The grid (Section 3.4) was added in this session: its extensions agree with the brute force, its age is hereditary and has amalgamation but not strong amalgamation (algebraicity), and the numbers 1, 4, 24, 196, 2016, 24976 (grid) and 1, 5, 33, 281, 2961, 37277 (its blow-up at level 1) agree with an independent count (convex partitions into rows, times the weak orders of the columns that increase along each row; for the blow-up, convex partitions into classes times the grid structures on the classes). The blow-up at level 1 has strong amalgamation on small structures, as it must (no algebraicity).

---

## 2. The convexly ordered equivalence relation

### 2.1 The structure

**Setting 2.1.** CE = (Q x Q, E, <), where < is the lexicographic order and (r, s) E (r', s') if r = r'. For r ∈ Q let I_r = {r} x Q, a class of E. Let X be the set of classes. G = Aut(CE).

*Ramsey property. CITED.* [KPT], Section 6 (A): the paragraph before Theorem 6.6 says that the class of finite convexly ordered equivalence relations is a Fraïssé order class whose limit is CE; Theorem 6.6 says that Aut(CE) is extremely amenable; Corollary 6.8 says that the class has the Ramsey property. I read these statements in `kpt.txt` (lines 1324–1386). The proof of Corollary 6.8 is "By 6.7 and 6.1": Lemma 6.7 gives Theorem 6.6, and [KPT], Theorem 6.1 (lines 1225–1231), says that for a Fraïssé order class the automorphism group of the limit is extremely amenable if and only if the class has the Ramsey property.

**Lemma 2.2. PROVED.**
1. The maps (r, s) ↦ (f(r), g_r(s)), with f and every g_r in Aut(Q, <), are exactly the automorphisms of CE. (This is the isomorphism of the proof of [KPT], Theorem 6.6.)
2. CE has no algebraicity.
3. CE does not have least supports up to length 1.

*Proof. Everything follows from (1).* (1) Such a map preserves E and <. Conversely, an automorphism π maps classes onto classes and preserves their order, so π(I_r) = I_{f(r)} for some f ∈ Aut(Q, <), and π restricted to I_r is an increasing bijection onto I_{f(r)}. (2) Let D be finite and a = (r, s) ∉ D. Choose g_r ∈ Aut(Q, <) that fixes the second coordinates of the points of D ∩ I_r and moves s; let f and the other g_t be the identity. These automorphisms fix D and move a to infinitely many points. (3) The class I_r is supported by {a} and by {b} for any two points a ≠ b of I_r, but not by ∅, since G moves I_r. As in `eg:least-supports` (2), I_r has no least support. ∎

### 2.2 The case d = 1

[11a], Proposition 4.7 (PROVED there, with the Ramsey property CITED): the invariant equivalence relations on CE are equality, E and CE x CE; (D1) and (D2) of [11a] hold; every equivariant W ⊆ Lin_F CE satisfies W = W^eq; and the subspace Cog = ker σ of `eg:counterexample` type satisfies Cog ≠ Ĉog. My program confirms these facts (Section 1, Validation; Section 6, R1 and R2).

### 2.3 Sorts and maps for d = 2

There are two orbits of increasing pairs: Q_N = {(x, y) : x < y, not x E y} and Q_E = {(x, y) : x < y, x E y}. For a point x let [x] be its class. For α, β ∈ {pt, cl, ∅} let ~_{α,β} be the relation on Q_N with (x, y) ~ (x', y') if [α = pt: x = x'; α = cl: [x] = [x']; α = ∅: always] and [the same for β, y, y'].

**Lemma 2.3 (invariant equivalence relations). PROVED.**
1. The G-invariant equivalence relations on Q_N are the nine relations ~_{α,β}.
2. The G-invariant equivalence relations on Q_E are: equality, "same x", "same y", "same class", and Q_E x Q_E.

We use two facts on Aut(Q, <).
(a) For a finite set R ⊆ Q, the subgroups of Aut(Q, <) that contain the pointwise stabiliser Aut(Q, <)_R are the pointwise stabilisers of the subsets of R. (Ord has least supports, [BKL], Corollary 9.5, so it has only coordinate equivalences, `lem:least-supports-coordinates`; a subgroup H ⊇ Aut(Q, <)_R is the stabiliser of the class of an increasing enumeration of R under an invariant equivalence relation, which is "J-equal" for some J; that stabiliser is Aut(Q, <)_{R_J}, since automorphisms preserve the order.) In particular a point stabiliser is a maximal subgroup and is not normal.
(b) Let K_1, K_2 be groups and M_i ⊆ K_i maximal subgroups that are not normal. Every subgroup L with M_1 x M_2 ⊆ L ⊆ K_1 x K_2 is L_1 x L_2 with L_i ∈ {M_i, K_i}. (Let L_i be the projection of L to K_i and N_1 = {k : (k, 1) ∈ L}. Then M_1 ⊆ N_1 ⊆ L_1, and N_1 is normal in L_1. If N_1 = M_1 and L_1 = K_1, then M_1 is normal in K_1, which is false. So N_1 = L_1, and in the same way N_2 = L_2. Hence L ⊇ L_1 x L_2 ⊇ L.)

*Proof of Lemma 2.3. Invariant equivalence relations on an orbit correspond to subgroups between the stabiliser of a point and G; we show that each such subgroup is the stabiliser of one of the imaginaries listed.* Let O be an orbit and a ∈ O. The map ~ ↦ G_{[a]} (the setwise stabiliser of the class of a) is a bijection from the invariant equivalence relations on O to the subgroups H with G_a ⊆ H ⊆ G; the inverse maps H to the relation whose class of g(a) is gH(a). Let N be the normal subgroup of the automorphisms with f = id. So N = Π_r Aut(Q, <), and π ↦ f_π maps G onto Aut(Q, <) with kernel N. For a subgroup H let H̄ = {f_h : h ∈ H}.

(1) Let a = (a_1, a_2) with a_i = (r_i, s_i), r_1 < r_2, and let H ⊇ G_a.

*Step 1.* H ∩ N contains G_a ∩ N, which is Stab(s_1) at r_1, Stab(s_2) at r_2, and Aut(Q, <) at every other r. So H ∩ N = L x Π_{r ≠ r_1, r_2} Aut(Q, <), and by (a) and (b), L = L_1 x L_2 with L_i ∈ {Stab(s_i), Aut(Q, <)}.

*Step 2.* H̄ contains Ḡ_a = Aut(Q, <)_{r_1, r_2}, so by (a) it is the pointwise stabiliser of a subset of {r_1, r_2}. Suppose that H̄ moves r_i, and let j ≠ i. Choose h ∈ H with r_i ∉ {f_h(r_1), f_h(r_2)}. This is possible: if H̄ = Aut(Q, <)_{r_j}, take any h with f_h(r_i) ≠ r_i, since then f_h(r_j) = r_j ≠ r_i; if H̄ = Aut(Q, <), take h such that f_h maps r_1 and r_2 to points above r_2. Then H ⊇ h G_a h^(-1) = G_{h(a)}, and G_{h(a)} ∩ N is Aut(Q, <) at r_i, since no entry of h(a) lies in I_{r_i}. So L_i = Aut(Q, <). (The first version of this step chose h only with f_h(r_i) ≠ r_i. That is not enough: f_h(r_j) = r_i is possible.)

*Step 3.* Let e be the imaginary that keeps, at each coordinate i: the point a_i if L_i = Stab(s_i) (then H̄ fixes r_i by Step 2); the class [a_i] if L_i = Aut(Q, <) and H̄ fixes r_i; nothing if H̄ moves r_i. By Lemma 2.2 (1), H' = G_e contains G_a, H̄' = H̄ and H' ∩ N = H ∩ N.

*Step 4: H ⊆ H'.* Let h ∈ H. Then f_h ∈ H̄, so h fixes the classes that e keeps. Suppose that e keeps a_i and that h(a_i) = (r_i, s_i') with s_i' ≠ s_i. Then G_{h(a)} ⊆ H, and G_{h(a)} ∩ N is Stab(s_i') at r_i. So L_i contains Stab(s_i) and Stab(s_i'), and L_i = Aut(Q, <) by the maximality in (a), a contradiction. So h fixes e.

*Step 5: H' ⊆ H.* Let π ∈ H'. Since H̄ = H̄', some h ∈ H has f_h = f_π. Then h^(-1) π ∈ H' ∩ N = H ∩ N, so π ∈ H.

So H = G_e, and the relation is "same e", which is one of the relations ~_{α,β}. The nine relations are distinct, since the corresponding imaginaries have distinct stabilisers (they fix different sets of points and classes).

(2) Let a = ((r, s_1), (r, s_2)) ∈ Q_E and H ⊇ G_a. As in Step 1, H ∩ N = L x Π_{t ≠ r} Aut(Q, <) with L ⊇ Aut(Q, <)_{s_1, s_2}; by (a), L is the pointwise stabiliser of a subset T of {s_1, s_2}. H̄ is Stab(r) or Aut(Q, <), since Stab(r) is maximal. If H̄ moves r, then L = Aut(Q, <), as in Step 2. Let e be: the points (r, s) with s ∈ T, if H̄ fixes r and T ≠ ∅; the class I_r, if H̄ fixes r and T = ∅; nothing, if H̄ moves r. Steps 3 to 5 work without change. (In Step 4, let h ∈ H fix I_r and let g = (g_h)_r. Then G_{h(a)} ∩ N ⊆ H gives L ⊇ Aut(Q, <)_{g(s_1), g(s_2)}, so T ⊆ {g(s_1), g(s_2)} by (a). The same argument for h^(-1) gives g(T) ⊆ {s_1, s_2}. Since g is increasing and s_1 < s_2, g fixes T pointwise: for example, if T = {s_1} and g(s_1) = s_2, then s_1 = g(s_2), so g(s_2) < g(s_1), which is false.) So H = G_e, and the five possible e give the five relations listed. ∎

The program finds the same relations (Section 6, `sorts ce 2`): 33 orbits of pairs of pairs (orbitals) on Q_N and 15 on Q_E, 9 and 5 relations, each described exactly by the coordinates it keeps.

**Definition 2.4 (the eight sorts).** Let
- σ_1 = Q_N, σ_2 = Q_E;
- σ_3 = P1 = {(x, C) : x a point, C a class, [x] < C} ≅ Q_N/~_{pt,cl};
- σ_4 = P2 = {(C, y) : C < [y]} ≅ Q_N/~_{cl,pt};
- σ_5 = CE (points) ≅ Q_N/~_{pt,∅} ≅ Q_N/~_{∅,pt} ≅ Q_E/(same x) ≅ Q_E/(same y);
- σ_6 = X2 = {(C, C') : C < C'} ≅ Q_N/~_{cl,cl};
- σ_7 = X ≅ Q_N/~_{cl,∅} ≅ Q_N/~_{∅,cl} ≅ Q_E/(same class);
- σ_8 = {⋆} ≅ Q_N/(Q_N x Q_N) ≅ Q_E/(Q_E x Q_E).

The isomorphisms are the obvious G-maps, for example (x, y) ↦ (x, [y]). By Lemma 2.3, every sort O/~ (O ∈ {Q_N, Q_E}) is isomorphic to exactly one σ_k. (The σ_k are pairwise non-isomorphic. A bijective G-map preserves stabilisers, and by Lemma 2.2 (1) the stabiliser of an element of σ_k fixes exactly the points and classes that occur in the element, together with the classes of these points. These sets differ: for example, an element of P1 gives one point and two classes, with the point in the smaller class, and an element of P2 gives one point and two classes, with the point in the larger class.)

**Lemma 2.5 (the G-maps). PROVED.** The sets J_2(σ_k) are:
- J_2(Q_N) = {id}, J_2(Q_E) = {id};
- J_2(P1) = {(Q_N, (x, y) ↦ (x, [y]))}, J_2(P2) = {(Q_N, (x, y) ↦ ([x], y))};
- J_2(σ_5) has 4 elements: (x, y) ↦ x and (x, y) ↦ y, on Q_N and on Q_E;
- J_2(X2) = {(Q_N, (x, y) ↦ ([x], [y]))};
- J_2(X) has 3 elements: (x, y) ↦ [x] and (x, y) ↦ [y] on Q_N, and (x, y) ↦ [x] on Q_E;
- J_2(⋆) has 2 elements, one for each orbit.

So, for v ∈ Lin_F binom(CE, 2), the imaginary local coefficients are: v(a) at a tuple a; the row sums Σ_{y ∈ C} v(x, y) at (x, C) ∈ P1; the column sums Σ_{x ∈ C} v(x, y) at (C, y) ∈ P2; the local coefficient v|_{σ_5}(a) ∈ F^4 of the note at a point a; the block sum Σ_{x ∈ C, y ∈ C'} v(x, y) at (C, C') ∈ X2; the triple (Σ_{Q_E, x ∈ C} v, Σ_{Q_N, x ∈ C} v, Σ_{Q_N, y ∈ C} v) at a class C; and (Σ_{Q_N} v, Σ_{Q_E} v) at ⋆.

*Proof. A G-map is determined by the image of one tuple, which must be fixed by the stabiliser of the tuple.* Let O be an orbit, a ∈ O and I a sort. The map p ↦ p(a) is a bijection from the G-maps O → I to the elements of I fixed by G_a (if e is fixed by G_a, then g(a) ↦ g(e) is well defined). By Lemma 2.2 (1), G_a fixes exactly the entries of a (no algebraicity), and the classes of the entries of a. For a ∈ Q_N these are two points and two classes; for a ∈ Q_E, two points and one class. The fixed elements of each σ_k are the elements built from these points and classes: for example, the elements of P1 fixed by G_a, a = (a_1, a_2) ∈ Q_N, are the pairs (x, C) with x ∈ {a_1, a_2}, C ∈ {[a_1], [a_2]} and [x] < C; only (a_1, [a_2]) qualifies. For a ∈ Q_E there is no such pair, since only one class is fixed. The other cases are the same. ∎

The program finds the same sets (Section 6, R1: the sorts 0 and 9 (Q_N, Q_E) and 1, 2 (P2, P1) have |J| = 1; the sorts 3, 4, 10, 11 (points) have |J| = 4; the sort 5 (X2) has |J| = 1; the sorts 6, 7, 12 (X) have |J| = 3; the sorts 8, 13 (⋆) have |J| = 2).

### 2.4 The theorem for d = 2

We use the order σ_1, ..., σ_8 of Definition 2.4. For v ∈ Lin_F binom(CE, 2) write c_k(v) = v|^eq_{σ_k} ∈ F^{J_2(σ_k)} ⊗ Lin_F σ_k, and E_k = E^eq_{σ_k} for an equivariant subspace W. By Lemma 1.7 of [11a] and Definition 2.4, W^eq is the set of all v with c_k(v) ∈ Lin_{E_k} σ_k for k = 1, ..., 8. For k ≤ 9 let N_k be the set of all v with c_l(v) = 0 for every l ≥ k. Then N_9 is the whole space, and N_1 = {0}, since c_1(v) and c_2(v) are the restrictions of v to Q_N and Q_E.

**Lemma 2.6 (balanced coefficients). PROVED.** Let k ≤ 7 and v ∈ N_{k+1}. Let ≈ be a G-invariant equivalence relation on σ_k other than equality. Then the class sums of c_k(v) for ≈ vanish.

*Proof. This is Lemma 3.9 of [11a].* The quotient σ_k/≈ is a sort, so it is isomorphic to some σ_l by a bijective G-map ψ. One checks from Lemma 2.3 that every proper quotient of σ_k is isomorphic to a σ_l with l > k: the proper quotients of Q_N are P1, P2, σ_5, X2, X, ⋆; those of Q_E are σ_5, X, ⋆; those of P1 and of P2 are X2, σ_5, X, ⋆; those of σ_5 are X and ⋆; those of X2 are X and ⋆; that of X is ⋆. Let s : σ_k → σ_k/≈ be the quotient map and (O, p) ∈ J_2(σ_k). The (O, p)-component of the class sums of c_k(v) is s_*(p_*(v|_O)) = (s ∘ p)_*(v|_O). Its image under ψ is the (O, ψ ∘ s ∘ p)-component of c_l(v), which is 0. ∎

**Definition 2.7 (cogs of the sorts).** We call the following vectors the *cogs* of σ_k.
- σ_1 = Q_N: (x, y) − (x', y) − (x, y') + (x', y') with x ≠ x' in one class C and y ≠ y' in one class C' > C.
- σ_2 = Q_E: the cogs of the duo orbits of Q_E (`defn:duo-orbit`).
- σ_3 = P1: (x, C) − (x', C) − (x, C') + (x', C') with x ≠ x' in one class, and C ≠ C' classes above that class.
- σ_4 = P2: (C, y) − (C', y) − (C, y') + (C', y') with y ≠ y' in one class, and C ≠ C' classes below that class.
- σ_5: a − b with a ≠ b in one class.
- σ_6 = X2: under the bijection X2 → binom(Q, 2), (I_r, I_t) ↦ (r, t), the cogs of the duo orbits of binom(Q, 2) in Ord.
- σ_7 = X: C − C' with C ≠ C'.
Cog_E(σ_k) is the span of the vectors λ ⊗ c with λ ∈ E and c a cog of σ_k. BLin^eq_E(σ_k) is the set of u ∈ Lin_E σ_k whose class sums vanish for every invariant equivalence relation on σ_k other than equality.

**Lemma 2.8 (main step on the sorts). PROVED.** For k ≤ 7 and every linear subspace E ⊆ F^J: BLin^eq_E(σ_k) ⊆ Cog_E(σ_k).

*Proof. Each case reduces to vectors on a grid with zero row and column sums, or to Ord.* For a grid we use the identity
  M = Σ_{i ≠ i_0} Σ_{j ≠ j_0} M[i, j] (e_{i,j} − e_{i_0,j} − e_{i,j_0} + e_{i_0,j_0}),
valid for every finite matrix M with entries in E whose row sums and column sums vanish (compare the coefficients: at (i_0, j) the right side gives −Σ_{i ≠ i_0} M[i, j] = M[i_0, j], and so on). The coefficients M[i, j] lie in E.
- Q_N. The classes of ~_{cl,pt} are the sets C x {y}, and those of ~_{pt,cl} the sets {x} x C'. So u ∈ BLin^eq_E(Q_N) restricted to C x C' is a grid with zero row and column sums, and the identity writes it as a combination of cogs. (This is [11b], Example 4.4.)
- Q_E. The classes of "same class" are unions of classes of "same x", so BLin^eq_E(Q_E) = BLin_E(Q_E). A balanced vector restricted to binom(C, 2) is balanced, since the projections of a tuple of binom(C, 2) lie in C. Inside one class this is Ord: by [YBK], Theorem 8.14 (`rmk:conj-known`) and `thm:criterion`, BLin_F(binom(Q, 2)) = Cog_F(binom(Q, 2)) for Ord, and `lem:coefficient-spaces` gives the same for E. A duo orbit of binom(C, 2) for the order of C is contained in a duo orbit of Q_E: a switch inside C over D ∩ C, extended by the identity outside C, is a switch over D (Lemma 2.2 (1)), and two pairs of tuples of binom(C, 2) lie in one G-orbit if they lie in one orbit of Aut(C, <).
- P1. The proper quotients include X2 (via (x, C) ↦ ([x], C)) and σ_5 (via (x, C) ↦ x). So for a fixed class C_0, the restriction of u to {(x, C) : x ∈ C_0} is a grid (rows x ∈ C_0, columns C > C_0) with zero row and column sums. The identity gives the claim.
- P2. The same, with columns y ∈ C_0 and rows C < C_0.
- σ_5. The proper quotients are X and ⋆. So the sum of u over every class vanishes, and u = Σ_C Σ_{x ∈ C} u(x) ⊗ (x − x_C) for fixed x_C ∈ C.
- X2. Under the bijection with binom(Q, 2), the invariant equivalence relations of X2 are those of binom(Q, 2) under Aut(Q, <) (G acts on X2 through f_π, and π ↦ f_π is onto). So BLin^eq_E(X2) = BLin_E(binom(Q, 2)) for Ord, and Ord gives the claim as for Q_E.
- X. The only proper quotient is ⋆, so the sum of u vanishes, and u = Σ_C u(C) ⊗ (C − C_0). ∎

**Theorem 2.9. PROVED.** Let F be a field and W ⊆ Lin_F binom(CE, 2) an equivariant subspace. Then W = W^eq.

*Proof. We remove the imaginary coefficients of a vector of W^eq one sort at a time, from σ_8 down to σ_1, as in `prop:reconstruction`; the new part is the lifting of the cogs of the imaginary sorts, done with two kinds of automorphisms.* We use the following automorphisms (Lemma 2.2 (1)). Let D ⊆ CE be finite.
- A *point move* of a = (r, s) ∈ D over D: (r, s') ↦ (r, h(s')) on I_r and the identity elsewhere, where h ∈ Aut(Q, <) fixes the second coordinates of the points of (D ∩ I_r) \ {a} and moves s to a point s'' on a given side of s, with no such coordinate between s and s''. It fixes D \ {a}, fixes every class, and maps a to (r, s'').
- A *class move* of I_r over D: (t, s') ↦ (f(t), s'), where f ∈ Aut(Q, <) fixes the first coordinates of the points of D outside I_r and moves r to a point r'' on a given side of r, with no such coordinate between r and r''. It fixes every point of D outside I_r and every class of such a point, and maps I_r onto I_{r''}.

We show W^eq ∩ N_k ⊆ W by induction on k. For k = 1 this holds, since N_1 = {0}. Let k ≤ 8, and let v ∈ W^eq ∩ N_{k+1}.

*Case k = 8.* Since v ∈ W^eq, c_8(v)(⋆) ∈ E_8, so some w ∈ W has c_8(w) = c_8(v) ([11a], Lemma 1.6 (2)). Then v − w ∈ W^eq ∩ N_8.

*Case k ≤ 7.* By Lemma 2.6, u = c_k(v) lies in BLin^eq_{E_k}(σ_k). By Lemma 2.8, u = Σ_t λ_t ⊗ c_t with λ_t ∈ E_k and cogs c_t. It is enough to find, for every λ ∈ E_k and every cog c of σ_k, a vector w ∈ W ∩ N_{k+1} with c_k(w) = λ ⊗ c (*lifting*). Then v − Σ_t w_t ∈ W^eq ∩ N_k (Lemma 1.6 (3) of [11a]), and the induction hypothesis gives v ∈ W.

*Lifting.* Let c be a cog with first element e (the element with coefficient 1, for example (x, C) for a cog of P1). We may assume λ ≠ 0. By [11a], Lemma 1.6 (2), there is w_0 ∈ W with c_k(w_0)(e) = λ. Let D be the set of atoms of w_0. Since c_k(w_0)(e) ≠ 0, the points of e lie in D and the classes of e are classes of points of D. Every imaginary at which some c_l(w_0) is not 0 is built from points of D and their classes. We apply to w_0 an element P of the group algebra; then P(w_0) ∈ W and c_l(P(w_0)) = P(c_l(w_0)) for every l ([11a], Lemma 1.6 (1)). We check that P(c_k(w_0)) = λ ⊗ c' for a cog c' in the G_e-orbit of c, and that P(c_l(w_0)) = 0 for every l > k. Then w = g(P(w_0)) for some g ∈ G_e that maps c' to c.
- k = 7 (X; c = C − C'). P = 1 − π for a class move π of C over D toward C'. It fixes the other classes of D, so P(c_7(w_0)) = λ ⊗ (C − π(C)); and P(c_8(w_0)) = 0, since G acts trivially on ⋆.
- k = 6 (X2). Let (r_1, r_2) correspond to e, and let φ_1, φ_2 with a tuple (r_1'', r_2'') be a switch of (r_1, r_2) in Ord over the set of first coordinates of D, in the duo orbit of c. Let π_j(t, s) = (φ_j(t), s). Then π_j acts on X2, X and ⋆ as φ_j acts on binom(Q, 2), binom(Q, 1) and binom(Q, 0). With P = (1 − π_2)(1 − π_1), `lem:extraction` (1) for Ord gives P(c_6(w_0)) = λ ⊗ cog, and `lem:extraction` (2) gives P(c_7(w_0)) = P(c_8(w_0)) = 0.
- k = 5 (σ_5; c = a − b, a E b). P = 1 − π for a point move π of a over D toward b. It fixes the other points of D, so P(c_5(w_0)) = λ ⊗ (a − π(a)). It fixes every class, so it acts trivially on X2, X and ⋆, and P kills c_6, c_7, c_8.
- k = 4 (P2; e = (C, y)). Let π_1 be a class move of C over D ∪ {y}, π_2 a point move of y over D ∪ π_1(D), and P = (1 − π_2)(1 − π_1). So π_1 fixes every point of D outside C (in particular y, since [y] > C) and every class of such a point, and π_2 fixes every class and every point of D ∪ π_1(D) other than y. We compute P on the imaginaries built from D.
  - (C_1, z) ∈ P2 with C_1 ≠ C and [z] ≠ C: π_1 fixes it, so (1 − π_1) kills it.
  - (C_1, z) ∈ P2 with [z] = C: then C_1 < C, and (1 − π_1) gives (C_1, z) − (C_1, π_1(z)). Both z and π_1(z) lie outside [y] and in D ∪ π_1(D), so π_2 fixes both terms, and (1 − π_2) kills the difference.
  - (C, z) ∈ P2 with z ≠ y: (1 − π_1) gives (C, z) − (π_1(C), z), and π_2 fixes both terms.
  - (C, y): P gives (C, y) − (π_1(C), y) − (C, π_2(y)) + (π_1(C), π_2(y)), a cog.
  - A point z of D: (1 − π_1) gives 0 or, for z ∈ C, z − π_1(z); π_2 fixes both points. An element of X2, a class, or ⋆: (1 − π_1) gives 0 or a difference of two such elements, and π_2 fixes every class.
  Hence P(c_4(w_0)) = λ ⊗ cog and P kills c_5, ..., c_8.
- k = 3 (P1; e = (x, C)). Let π_1 be a point move of x over D and π_2 a class move of C over D ∪ π_1(D), and P = (1 − π_2)(1 − π_1). The point move π_1 fixes every class and every point of D other than x. So (1 − π_1) kills every imaginary built from D in which x does not occur, and maps an imaginary in which x occurs to the difference of it and the same imaginary with π_1(x) in place of x. The class move π_2 fixes x, π_1(x) and every class of D other than C. So (1 − π_2) kills such a difference unless the imaginary contains C, and among the imaginaries of P1, P2, σ_5, X2, X, ⋆ built from D, those that contain both x and C are only (x, C) (an element (C_1, x) of P2 has C_1 < [x] < C). Hence P(c_3(w_0)) = λ ⊗ cog and P kills c_4, ..., c_8.
- k = 2 (Q_E) and k = 1 (Q_N). Let (b, π_1, π_2) be a switch of e over D, made of point moves (for Q_E inside the class of e, by the proof of Lemma 2.8; for Q_N, one point move in each of the two classes), with (e, b) in the duo orbit of c; P = (1 − π_2)(1 − π_1). `lem:extraction` gives P(c_k(w_0)) = λ ⊗ cog(e, b) and, for k = 1, P(c_2(w_0)) = 0. The point moves fix every class. So (1 − π_1) kills every imaginary of P1, P2, σ_5, X2, X, ⋆ in which e_1 does not occur, and maps the others to differences of two imaginaries in which only e_1 and π_1(e_1) differ; π_2 fixes e_1, π_1(e_1) and every class, so (1 − π_2) kills these differences. (For k = 1 and the imaginary (e_1, [e_2]) ∈ P1, π_2 fixes e_1 and the class [e_2].) So P kills c_l(w_0) for l > k.

*The last step.* We choose the sides of the moves so that c' lies in the G_e-orbit of c. This is possible. For the cogs of Q_E and X2, (e, b) and the pair of c lie in one duo orbit, as in `lem:lifting`. For the other sorts, the G_e-orbit of a cog of Definition 2.7 is determined by the sides of the changed coordinates: for P2 and e = (C, y), by whether C' < C and whether y' < y, since G_{C, y} acts on the classes below [y] other than C with two orbits, on [y] minus {y} with two orbits, and independently on both (class moves and point moves); the cases Q_N, P1, σ_5 and X are the same. So some g ∈ G_e maps c' to c, and w = g(P(w_0)) ∈ W ∩ N_{k+1} satisfies c_k(w) = λ ⊗ c.

For k = 8 the induction gives W^eq = W^eq ∩ N_9 ⊆ W, and W ⊆ W^eq always. ∎

**Remark 2.10.** (1) The proof does not use the Ramsey property of CE. It uses the description of G (Lemma 2.2) and the conclusion of the conjecture for Ord and d ≤ 2 ([YBK]). (2) The proof follows the plan of `prop:reconstruction`, with the list of sorts in place of the list of real orbits. The order of the list matters: the moves that lift a cog of P1 also kill the coefficients at P2, so P1 comes before P2; the class moves that lift a cog of X2 do not kill the coefficients at P1 or at the points, so X2 comes after P1, P2 and σ_5. (3) For (Q, E, <) with infinitely many classes (not Ramsey), the same plan breaks at the sort of pairs of classes: G acts on the classes as the full symmetric group, the sort Q_N/~_{cl,cl} is the set of *ordered* pairs of distinct classes, and it has the automorphism (C, C') ↦ (C', C). [11c], Proposition 8.6, gives a counterexample for d = 2 over every field of characteristic 2 there (a hidden invariant: the number of edges between classes, modulo 2), and [11c], Proposition 8.7, proves W = W^eq for d = 2 in the other characteristics. My program confirms that the vector of [11c], Proposition 8.6, lies in W^eq ∩ V_S, but it cannot decide membership in W for this structure: the criterion of Evans is only an upper bound for a structure that is not Ramsey (Section 6, R5; 6476 of 14 014 instances over F_2 remained undecided).

---

## 3. Other Ramsey structures without least supports

### 3.1 Two nested convex equivalence relations

Let A_nest = (Q^3, E_1, E_2, <_lex), where (r, s, t) E_2 (r', s', t') if r = r', and E_1 if moreover s = s' ([11a], Example 4.8; [11b], Proposition 4.9). *Ramsey property.* A_nest is the blow-up CE_1[Q] of CE at level 1 ([11a], Definition 5.1): the fibres are the E_1-classes, and the relation R_t of a pair of fibres says whether the corresponding points of CE are E-related, that is, whether the fibres lie in one E_2-class. The two structures have the same automorphisms, so A_nest is homogeneous and its age is a Ramsey class by [11a], Proposition 5.2 (1) and (3) (PROVED there; the check `proof/11a-imaginaries-d1-check.md`, Sections 4 and 5.1, confirms the proof and this identification). The program confirms the identification: `sorts ceq 2` (the blow-up of CE) and `sorts nested 2` give the same numbers of orbits, orbitals and relations (Section 6, R4). No algebraicity and the failure of least supports follow as in Lemma 2.2. By [11a], Proposition 5.2 (6), level 1 of A_nest is equivalent to level 1 of CE, where W = W^eq holds (Section 2.2); [11a], Example 4.8, proves W = W^eq for d = 1 directly.

COMPUTED (Section 6): for d = 1 there are 4 relations on the points (equality, E_1, E_2, full). For d = 2 there are three orbits of increasing pairs (different E_2-classes; same E_1-class; same E_2-class but different E_1-classes) with 61, 17 and 35 orbitals and 16, 6 and 10 invariant equivalence relations; each relation is "keep, at each coordinate, the point, its E_1-class, its E_2-class, or nothing", with the obvious compatibilities. No instance with W ≠ W^eq: d = 1 (F_3, all generators with at most 3 points, S with at most 5 points: 5203 instances); d = 2 (13 752 + 3627 instances with all generators, 36 000 with 300 random 4-point generators).

I expect that the proof of Theorem 2.9 extends to A_nest for d = 2, with three kinds of moves (points inside E_1-classes, E_1-classes inside E_2-classes, E_2-classes); I have not written it.

### 3.2 The convexly ordered binary branching C-relation

Let A_C = (L; C, <) be the Fraïssé limit of the finite structures (Y; C, <), where Y is the set of leaves of a finite rooted binary tree, C(a; b, c) says that a, b, c are distinct and the youngest common ancestor of b and c lies strictly below that of a and b, and < is an order of Y in which the leaves below every node form an interval.

*Ramsey property. CITED.* [Bod12], Example 8.1.8 (`bod.txt`, lines 7113–7124): the class of all finite substructures of the binary branching C-relation B of [Bod12], Section 4.1, expanded by a compatible ordering, is a Ramsey class; the example attributes this to Milliken's tree theorem and to a paper of Bodirsky and Piguet. [B14], page 2, lists "the class of all finite convexly ordered binary branching C-relations on a finite set" among the Ramsey classes. In [Bod12], Section 4.1, B is the Fraïssé limit of the leaf structures of finite rooted binary trees, with ab|c for C(c; a, b). The program checks that its class of structures is hereditary and has strong amalgamation on small structures, and that the numbers of structures are the Catalan numbers.

*No algebraicity and no least supports* are shown in [11b], Section 4.2 (facts F1–F6 and the paragraph after Corollary 4.8): A_C has least supports up to length 1, but not up to length 2, because of the invariant relation "same meet" on pairs. [11b], Section 4.2, also shows BLin_F(Q) ≠ Cog_F(Q) for the orbit Q of increasing pairs (so W ≠ Ŵ for some W at d = 2, by `thm:criterion`), while BLin^eq_F(Q) = Cog_F(Q). This agrees with the instances with W^eq ∩ V_S < Ŵ ∩ V_S in R7. *d = 1 (PROVED from the facts of [11b], Section 4.2):* A_C has no algebraicity and least supports up to length 1, so `cor:degree-one` gives W = Ŵ for every equivariant W at d ≤ 1, and hence W = W^eq, since W ⊆ W^eq ⊆ Ŵ ([11a], Proposition 1.8 (1)).

COMPUTED (Section 6): one orbit of increasing pairs, 43 orbitals, 7 invariant equivalence relations: equality, (x, meet), (meet, y), x, y, meet, full. The node sort Q/(same meet) is a sort with "binary definability": the meet of two nodes is definable from the two nodes, but in general not from one of them. So the analogue of (D2) of [11a] fails for this sort (and (D2) itself fails for the blow-up of A_C at level 2). No instance with W ≠ W^eq for d = 2: F_2, all generators with at most 4 points, S with at most 5 points (4708 instances); F_3, 150 random 4-point generators (3300 instances); further samples in Section 6.

*Sketch (not a proof).* The plan of Theorem 2.9 seems to work for A_C and d = 2 with the order Q, (x, meet), (meet, y), points, nodes, ⋆. The new ingredient is the node sort: for a vector u of nodes, take a node n_0 of its support with no other support node below it, and move the whole subtree below n_0 slightly up (an automorphism by homogeneity); this moves n_0 and only nodes below n_0, which carry the coefficient 0. A minimal-node induction then shows that the nodes give no obstruction. For the sorts (x, meet) and (meet, y), the vectors with zero sums form the cycle space of a bipartite incidence graph between leaves and nodes, and the highest node of a cycle is adjacent to all leaves of the cycle, so 4-cycles generate it. I have not checked every step, so I mark the case d = 2 for A_C as COMPUTED only.

### 3.3 CE with a generic linear order

Let CE^≺ be the Fraïssé limit of the finite (X, E, <, ≺), where (X, E, <) is a convexly ordered equivalence relation and ≺ is an arbitrary linear order. *Ramsey:* [B14], Theorem 1.3 (CITED; read in `bodirsky.txt`, lines 126–131): if C_1 and C_2 are strong amalgamation classes with the Ramsey property and disjoint finite signatures, then C_1 ∧ C_2 has the Ramsey property. Here C_1 is the age of CE and C_2 is the class of finite linear orders. It has no algebraicity (strong amalgamation) and no least supports (the classes of E are still imaginaries). COMPUTED: four orbits of increasing pairs (E or not, ≺ agreeing with < or not), with 151, 151, 59, 59 orbitals and 9, 9, 5, 5 invariant equivalence relations, the same lattice as for CE. No instance with W ≠ W^eq for d = 2 (Section 6, R8).

*Remark for [11c].* After renaming the two orders, CE^≺ is the expansion (Q, E, <, <') of (Q, E, <) with infinitely many classes that [11c], Section 9.4, uses for exact bounds (E convex for <', and < arbitrary). [11c] writes that it did not verify that its age is a Ramsey class. [B14], Theorem 1.3, gives this: the age of CE (signature {E, <'}) and the class of finite linear orders (signature {<}) are strong amalgamation classes with the Ramsey property and disjoint finite signatures, and the age of the expansion is C_1 ∧ C_2. So the bounds of [11c], Section 9.4, are exact (by [Ev], Theorem 2.8), not only evidence. Note also that the reduct (Q, E, <) fails W = W^eq for d = 2 in characteristic 2, while for the Ramsey expansion I found no failure.

### 3.4 The grid: algebraicity through imaginaries

This structure has algebraicity, so it is not a test of the question itself. It tests the equivalent form (b) of [11a], Corollary 5.3 (all Ramsey structures, with or without algebraicity), and its blow-ups are Ramsey structures with no algebraicity. In it, a point is definable from its row and its column, which are imaginaries; this is "algebraicity among imaginaries" of a simple kind.

**Setting 3.1.** Let H = Aut(Q, <). The *grid* is Grid = (Q x Q, R, <_2, <), where (r, s) R (r', s') if r = r' and s ≠ s' (same *row*), (r, s) <_2 (r', s') if s < s', and < is the lexicographic order. Two points are in the same *column* if they have the same second coordinate. The program calls it `grid`. For i ≥ 0 let X_i = binom(Q, i), with H acting, and let P_{i,j} = X_i x X_j, with H x H acting factorwise.

**Lemma 3.2. PROVED.**
1. Aut(Grid) is the set of the maps (r, s) ↦ (f(r), g(s)) with f, g ∈ H. So G ≅ H x H.
2. Grid is homogeneous, and its age is a Ramsey class.
3. Grid has algebraicity: for r ≠ r' and s ≠ s', the point (r, s) is fixed by Aut(Grid/{(r, s'), (r', s)}).

*Proof. Automorphisms permute rows and columns independently.* (1) An automorphism π preserves "same row" and "same column" (the pairs with neither (x, y) nor (y, x) in <_2). So it permutes the rows by some f and the columns by some g. The point (r, s) is the only point in row r and column s, so π(r, s) = (f(r), g(s)). The order < compares the first coordinates of points in different rows, so f is increasing; <_2 shows that g is increasing. Conversely, these maps preserve R, <_2 and <. (2) Let p be an isomorphism between finite substructures. It preserves "same row" and "same column", so it induces maps on the first and on the second coordinates; they are increasing, as in (1). Extend them to f, g ∈ H. Then (f, g) extends p. The group H x H is extremely amenable ([KPT], Theorem 6.5 and Lemma 6.7 (iii)). The age of Grid is a Fraïssé order class, so it is a Ramsey class by [KPT], Theorem 6.1. (3) The maps (f, g) that fix (r, s') and (r', s) have f(r) = r and g(s) = s. ∎

**Lemma 3.3 (the sorts of the grid). PROVED.** Let R, S ⊆ Q be finite.
1. The subgroups L with H_R x H_S ⊆ L ⊆ H x H are the groups H_{R'} x H_{S'} with R' ⊆ R and S' ⊆ S. (H_R is the pointwise stabiliser.)
2. The orbit of a tuple of points with set of rows R and set of columns S is isomorphic to P_{|R|,|S|} as a G-set. Every imaginary orbit over ∅ is isomorphic to exactly one P_{i,j}.
3. The G-invariant equivalence relations on P_{i,j} are the relations "J_1-equal in the first factor and J_2-equal in the second factor", for J_1 ⊆ {1, ..., i} and J_2 ⊆ {1, ..., j}. The quotient is isomorphic to P_{|J_1|,|J_2|}.
4. Let a be a d-set of points with set of rows R and set of columns S. The G-maps from the orbit of a to P_{i,j} correspond to the elements (R', S') of P_{i,j} with R' ⊆ R and S' ⊆ S, by p ↦ p(a).

*Proof. A Goursat argument with fact (a) in the proof of Lemma 2.3.* (1) Let L_1, L_2 be the projections of L, and N_1 = {h : (h, 1) ∈ L}. Then H_R ⊆ N_1 ⊆ L_1, and N_1 is normal in L_1. By fact (a), L_1 = H_{R'} and N_1 = H_{R''} with R' ⊆ R'' ⊆ R. Let z ∈ R'' \ R'. Since Ord has no algebraicity, some h ∈ H_{R'} maps z outside R''. Then h N_1 h^(-1) = H_{h(R'')} ≠ H_{R''}, which contradicts normality. So N_1 = L_1, and in the same way N_2 = L_2. Hence L ⊇ N_1 x N_2 = L_1 x L_2 ⊇ L. (2) The automorphism (f, g) fixes the point (r, s) if and only if f(r) = r and g(s) = s. So the stabiliser of the tuple is H_R x H_S, and the orbit is isomorphic to (H/H_R) x (H/H_S) ≅ P_{|R|,|S|}. An imaginary orbit O/~ is isomorphic to G/G_{[a]}, and by (1) G_{[a]} = H_{R'} x H_{S'}. The P_{i,j} are pairwise non-isomorphic, since a bijective G-map preserves stabilisers, and H_R x H_S determines |R| and |S|. (3) The invariant equivalence relations correspond to the subgroups between the stabiliser H_R x H_S of a point (R, S) and G. By (1) these are H_{R'} x H_{S'}, which is the stabiliser of the class of (R, S) for the relation that keeps the entries R' and S'. (4) A G-map from the orbit of a is determined by p(a), which can be any element fixed by G_a = H_R x H_S. Since Ord has no algebraicity, these are the (R', S') with R' ⊆ R and S' ⊆ S. ∎

**Theorem 3.4. PROVED (uses [YBK], Theorem 8.14, for Ord, CITED).** Let d ≥ 0 and let F be a field. Every equivariant subspace W ⊆ Lin_F binom(Grid, d) satisfies W = W^eq. For d = 1 some W satisfy W ≠ Ŵ.

*Proof. The plan of Theorem 2.9; the sorts are the products P_{i,j}, their main step is the tensor product of two main steps of Ord, and the moves are (f, id) and (id, g).* By Lemma 3.3 (2) and (4), the imaginary orbits I with J_d(I) ≠ ∅ are, up to isomorphism, the sorts P_{i,j} with 0 ≤ i, j ≤ d. List them by decreasing i + j. By Lemma 3.3 (3), every proper quotient of a sort comes later in the list. Let c_{i,j}(v) be the imaginary local coefficient of v at P_{i,j}, and define N_k as in the proof of Theorem 2.9.
- *N_1 = {0}.* A real orbit O of d-sets with i rows and j columns has exactly one bijective G-map onto P_{i,j} (Lemma 3.3 (4) with R' = R and S' = S). It is a component of c_{i,j}. So v = 0 if all coefficients vanish.
- *Balanced coefficients.* If all coefficients after P_{i,j} vanish, then the class sums of c_{i,j}(v) vanish for every invariant relation other than equality. This is the proof of Lemma 2.6.
- *Main step.* By Lemma 3.3 (3), a vector u ∈ Lin_F P_{i,j} = Lin_F X_i ⊗ Lin_F X_j has vanishing class sums for every proper quotient if and only if (σ_ι ⊗ 1)(u) = 0 and (1 ⊗ σ_ι')(u) = 0 for all ι ∈ Inj(i − 1, i) and ι' ∈ Inj(j − 1, j); here σ_ι is the map w ↦ w_ι of `defn:balanced` (2) (the classes of the other proper quotients are unions of the classes of these ones), and the conditions for i = 0 or j = 0 are empty. For vector spaces, the intersection of the kernels of these maps is BLin_F(X_i) ⊗ BLin_F(X_j) (with BLin_F(X_0) := F). By [YBK], Theorem 8.14 and `thm:criterion`, BLin_F(X_m) = Cog_F(X_m) for Ord and every m ≥ 1. So BLin^eq_F(P_{i,j}) is spanned by the vectors c ⊗ c', where c is a cog of X_i (or () if i = 0) and c' a cog of X_j (or () if j = 0). With a basis of E as in `lem:coefficient-spaces`, the same holds for coefficients in E ⊆ F^J.
- *Lifting.* Let λ ∈ E_{i,j} and let c ⊗ c' be as above, with first element e = (r, s). Choose w_0 ∈ W with c_{i,j}(w_0)(e) = λ ([11a], Lemma 1.6 (2)). Let D_1 and D_2 be the sets of first and second coordinates of the atoms of w_0. Choose a switch r'' with φ_1, ..., φ_i of r over D_1 in Ord, with (r, r'') in the duo orbit of c, and a switch s'' with ψ_1, ..., ψ_j of s over D_2, with (s, s'') in the duo orbit of c' (for i = 0 or j = 0 there is no switch in that factor). Let P = Π_l (1 − (id, ψ_l)) Π_k (1 − (φ_k, id)). By Lemma 3.3 (4), every imaginary at which some coefficient of w_0 is not 0 is a pair (R', S') with R' ⊆ D_1 and S' ⊆ D_2. The operator P maps (R', S') to P_1(R') ⊗ P_2(S'), where P_1 = Π_k (1 − φ_k) and P_2 = Π_l (1 − ψ_l) (an empty product is the identity). By the claim in the proof of `lem:extraction` (for Ord), P_1(R') = 0 unless R' contains every entry of r, and P_2(S') = 0 unless S' contains every entry of s. A sort P_{i',j'} that is equal to P_{i,j} or comes after it has i' + j' ≤ i + j. So the only imaginary of these sorts that survives is e itself, and P(e) = cog(r, r'') ⊗ cog(s, s''). Hence c_{i,j}(P(w_0)) = λ ⊗ cog(r, r'') ⊗ cog(s, s''), and the coefficients of P(w_0) at the later sorts vanish. Some element of G_e = H_r x H_s maps (r, r'') and (s, s'') to the pairs of c and c'.
- *Induction.* As in the proof of Theorem 2.9 (the sort P_{0,0} = {⋆} is the case k = 8 there).

So W^eq ⊆ W. For d = 1 and W = {v : all row sums of v vanish}, the conditions of Ŵ are only "the sum of v is 0" (the orbit of points gives no condition, since W contains (r, s) − (r, s')). So Ŵ ≠ W. ∎

**Lemma 3.5 (transfer to blow-ups). PROVED.** Let B be as in Setting 1.1 of [11a], possibly with algebraicity, let d ≥ 1, let A = B_d[Q] be the blow-up of [11a], Definition 5.1, and let q : Lin_F A → Lin_F binom(B, d) be the map of that definition. Suppose that W_1 = W_1^eq for every equivariant W_1 ⊆ Lin_F binom(B, d). Then W = W^eq for every equivariant W ⊆ Lin_F A.

*Proof. This is [11a], Proposition 5.2 (6), extended to subspaces that vanish on some orbits.* Let T be the set of the orbits O of binom(B, d) such that some w ∈ W is not 0 on O x Q, and let A_T be the union of the sets O x Q with O ∈ T. Every vector of W has support in A_T. By [11a], Proposition 5.2 (5), W contains every vector of ker q with support in A_T. Let W_1 = q(W). Then W is the set of all v with support in A_T and q(v) ∈ W_1: if v is such a vector and w ∈ W has q(w) = q(v), then v − w ∈ W. Now let v ∈ W^eq. For O ∉ T, the identity map of O x Q is in J_1(O x Q), and the space E^eq of W there is {0}; so v has support in A_T. By the proof of [11a], Proposition 5.2 (6), every imaginary orbit I of B with J_d(I) ≠ ∅ gives an imaginary orbit of A at which the coefficient of v is the coefficient of q(v) at I, and the spaces E^eq of W and of W_1 = q(W) at I are equal. So q(v) ∈ W_1^eq = W_1, and v ∈ W. ∎

By Theorem 3.4 and Lemma 3.5, for every d ≥ 1 every equivariant W ⊆ Lin_F Grid_d[Q] satisfies W = W^eq. By [11a], Proposition 5.2 (1) and (3), Grid_d[Q] is a Ramsey structure with no algebraicity, and it does not have least supports up to length 1 (a fibre is an imaginary without a least support, as in Lemma 2.2 (3)). The program tests the blow-up at level 1 (`gridq`).

**Remark 3.6 (products). PROVED by the proof of Theorem 3.4, with the changes below.** Let A and B be structures as in Setting 1.1 of [11a], with orders <_A and <_B. Let A ⊠ B be the structure on the set A x B with the relations "same row" and "same column", one relation for each relation of A, which holds on a tuple of points if the tuple of their first coordinates is in the relation, the same for B on the second coordinates, and the lexicographic order. (The grid is Ord ⊠ Ord, up to quantifier-free interdefinability.) As in Lemma 3.2, Aut(A ⊠ B) = Aut(A) x Aut(B), and A ⊠ B is homogeneous with finitely many relations; it has algebraicity; if the ages of A and B are Ramsey classes, so is the age of A ⊠ B ([KPT], Lemma 6.7 (iii) and Theorem 6.1). Suppose that A and B have no algebraicity and least supports, and that BLin_F(O) = Cog_F(O) for every orbit O of a tuple of length 1, ..., d of A and of B. Then every equivariant W ⊆ Lin_F binom(A ⊠ B, d) satisfies W = W^eq. *Changes in the proofs of Lemma 3.3 and Theorem 3.4:* fact (a) holds for Aut(A) and Aut(B), since least supports give only coordinate equivalences (`lem:least-supports-coordinates`), and the stabiliser of the class of an increasing tuple under "J-equal" is the pointwise stabiliser of its J-entries; the normality step uses no algebraicity of A and B; the sorts are the products O_A x O_B of orbits of increasing tuples of A and of B, ordered by decreasing sum of the lengths; the main step uses the hypothesis on BLin_F(O) in place of [YBK]; the switches are switches of A and of B. By Chapter 4 of the note (now being checked), the hypothesis on BLin_F(O) holds for every Ramsey structure with no algebraicity and least supports. So, if Chapter 4 is correct, A ⊠ B satisfies W = W^eq for every d whenever A and B are Ramsey structures with no algebraicity and least supports, and by Lemma 3.5 the blow-ups (A ⊠ B)_d[Q] are Ramsey structures with no algebraicity, without least supports, that satisfy W = W^eq at level 1.

**Remark 3.7 (new cases of d = 1 without (D2)).** Lemma 3.5 turns Theorem 2.9 and Theorem 3.4 into results for d = 1: every equivariant W ⊆ Lin_F A satisfies W = W^eq for A = CE_2[Q] (by Theorem 2.9) and for A = Grid_d[Q], d ≥ 1 (by Theorem 3.4). These structures are Ramsey and have no algebraicity ([11a], Proposition 5.2 (1) and (3)). Condition (D2) of [11a] fails for them, so [11a], Corollary 3.11, does not apply. For Grid_1[Q]: let x be the fibre of a grid point (r, s), y_1 its row and y_2 its column, as point-imaginaries. Neither y_1 nor y_2 defines x, but {y_1, y_2} defines x, and G moves x. For CE_2[Q] and for Grid_d[Q] with d ≥ 2, the argument of [11a], Example 5.5, applies (the fibres of (p_1, p_2) and (p_3, p_4) together define the fibre of (p_2, p_3), for p_1 < p_2 < p_3 < p_4 in distinct classes, or in distinct rows and columns). [11a], Example 5.5 (Ord_2[Q]), is an earlier example of this kind.

*d = 2 in the program.* The grid has four orbits of increasing pairs: O_0 (different rows, s_1 > s_2), O_1 (different rows, one column), O_2 (different rows, s_1 < s_2) and O_3 (one row). By Lemma 3.3 (2), O_0 and O_2 are both isomorphic to P_{2,2}: the map ((r_1, s_1), (r_2, s_2)) ↦ ((r_1, s_2), (r_2, s_1)) (the other diagonal of the rectangle) is a bijective G-map from O_2 onto O_0. So two different real orbits of pairs are isomorphic G-sets, and the imaginary local coefficients compare the values of v on O_0 and on O_2; the local coefficients of the note do not. `sorts grid 2` finds 48 sorts (16 on each of O_0 and O_2, 8 on each of O_1 and O_3), all described by the points, rows and columns that they keep, and |J| = 2 for the sort O_0 itself, in agreement with Lemma 3.3. The runs R12 agree with Theorem 3.4.

---

## 4. Refutation attempts

### 4.1 What the Ramsey property excludes

**Lemma 4.1. PROVED.** Suppose that the age of A is a Ramsey class. Let I be an imaginary orbit (over ∅).
1. There is a G-invariant linear order on I.
2. If I is finite, then I has one element.
3. Let ≈ be a G-invariant equivalence relation on I whose classes are finite. Then ≈ is equality.

*Proof. An extremely amenable group has a fixed point in the compact space of linear orders on I.* (1) The set LO(I) of strict linear orders on I is a closed subset of 2^{I x I}, so it is compact, and it is not empty, since I is countable. G acts on 2^{I x I} by (g·R)(e, e') = R(g^(-1) e, g^(-1) e'). For fixed (e, e'), the value of g·R at (e, e') is R(g^(-1)(e), g^(-1)(e')). The map g ↦ g^(-1)(e) is constant on the set G_e g, which is open, since G_e is open ([11a], Remark 1.3 (b)). So the action is continuous, and LO(I) is invariant. By `thm:kpt`, G is extremely amenable, so it fixes some element of LO(I). (2) A group that preserves a linear order on a finite set acts trivially on it, and G is transitive on I. (3) Let e ∈ I and let K be its class. The setwise stabiliser G_K preserves the order of (1) on the finite set K, so it fixes every element of K; in particular G_K ⊆ G_e. Also G_e ⊆ G_K. So G_e = G_K = G_{e'} for every e' ∈ K. Let e' ∈ K and g ∈ G with g(e) = e'. Then g(K) = K, since K is the class of e' = g(e). So g fixes every element of K, and e' = g(e) = e. ∎

Lemma 4.1 (2) is (O3) for Y = ∅ ([11a], Lemma 2.3); Lemma 4.1 (3) is a form of (AD). Lemma 4.1 (1) is stronger: it excludes every sort on which G acts like a symmetric group, for example the set of classes of (Q, E, <) with infinitely many classes (G acts on it as Sym(ω)), and the swap (C, C') ↦ (C', C) of ordered pairs of classes (Remark 2.10 (3)). These are the mechanisms of the known counterexamples of the form (Q, E, <): 3 ≤ n < ω classes ([11a], Proposition 4.4; a finite sort) and the case n = ω, d = 2 of [11c] (a symmetric sort). The other known counterexamples to W = W^eq are the structures A_1, ..., A_4 of [02] and [04] (A_1 is the structure of `rmk:conj-false`) and their blow-ups at level 2 ([11a], Proposition 5.2 (6); see the check of [11a], Section 9). The structures A_1, ..., A_4 have least supports up to length 2, so W^eq = Ŵ for them at d = 2 ([11a], Proposition 1.8 (3)), and their ages are not Ramsey classes. There the failure concerns real orbits of pairs (for A_1, the hidden invariant φ of `rmk:conj-false`), and Chapter 4 of the note excludes such failures for Ramsey structures with least supports.

### 4.2 Sorts with algebraic structure

A natural candidate is a structure whose imaginary sort carries an algebraic structure, for example an infinite vector space V over a finite field on which G acts by linear maps. For instance, replace every vector of V by a dense convex class. The points have no algebraicity, since a class has infinitely many points. But the sort of classes has: v_1 + v_2 is definable from v_1 and v_2, and from no single one of them. Switches have no analogue for such a sort. Such sorts do not occur in the setting of the note.

**Fact 4.2 (Macpherson). CITED.** D. Macpherson, *Interpreting groups in ω-categorical structures*, J. Symbolic Logic 56 (1991), no. 4, 1317–1324, abstract: "no infinite group is interpretable in any structure which is homogeneous in a finite relational language". (I read the abstract on the page of the journal, not the paper.)

**Corollary 4.3. PROVED from Fact 4.2.** Let A be as in Setting 1.1 of [11a] (homogeneous, finitely many relations). Let I be a finite union of imaginary orbits over a finite set S ⊆ A. If I is infinite, then I carries no Aut(A/S)-invariant group structure. In particular, no infinite imaginary orbit of A is a vector space on which Aut(A/S) acts by linear maps.

*Proof. An invariant group structure is an interpretable group, after naming S.* Let A_S be the structure on A with one new relation for each relation R of A and each way of putting elements of S into some positions of R (a relation on the remaining positions), and one unary relation {c} for each c ∈ S. It has finitely many relations, and Aut(A_S) = Aut(A/S). It is homogeneous: an isomorphism p between finite substructures of A_S preserves the new relations, so p ∪ id_S is an isomorphism between finite substructures of A, and an automorphism of A that extends it lies in Aut(A/S) and extends p. Since A_S is ω-categorical (it has finitely many relations and is homogeneous), a subset of A^n is ∅-definable in A_S if and only if it is Aut(A/S)-invariant (theorem of Ryll-Nardzewski, Engeler and Svenonius). So I is a finite union of quotients of ∅-definable sets by ∅-definable equivalence relations, and the graph of an invariant multiplication is ∅-definable. Hence an invariant group structure on I is a group interpretable in A_S. By Fact 4.2 such a group is finite, so I is finite. ∎

Ordered vector spaces over finite fields do have Ramsey ages (Graham, Leeb and Rothschild; [B14], Definition 1.7 lists "the class of all finite affine vector spaces V, equipped with a 'natural order'", "represented as relational structures with an infinite signature that contains a relation symbol for every affine equation"; [Ev], Section 1, lists the "generic locally reverse lexicographically ordered E-vector space" among the Ramsey structures). But they need infinitely many relations, and they have algebraicity. So these candidates are outside the setting of the note. A counterexample with finitely many relations cannot come from an interpretable group.

### 4.3 Algebraicity and blow-ups

By [11a], Corollary 5.3, the question for d = 1 and all Ramsey structures with no algebraicity is equivalent to the question for all d and all Ramsey structures, with or without algebraicity. So a counterexample may be searched among Ramsey structures with algebraicity at small levels. The structure `paired` (Q x {0, 1} with the lexicographic order, the pairs and the lower points; Ramsey since its automorphism group is that of (Q, <); algebraicity) has J-sets that contain the algebraic maps (a point ↦ its partner). COMPUTED: no instance with W ≠ W^eq for d = 1 (7080 instances, F_3) and d = 2 (57 132 instances over F_2 with generators of at most 4 points and S of at most 4 points; 14 500 over F_3). In 230 (d = 1) and 3800 (d = 2) of these instances W^eq ∩ V_S < Ŵ ∩ V_S, and then W ≠ Ŵ. Its blow-up at level 1 (`pairedq`; Ramsey, no algebraicity) was tested at level 2, where it is a new structure (R10): no failure.

The grid (Section 3.4) is the second Ramsey structure with algebraicity. There the algebraicity comes from imaginaries: a point is the only point of its row and its column. Theorem 3.4 proves W = W^eq for every d, and Lemma 3.5 transfers this to the blow-ups Grid_d[Q], which have no algebraicity. So this candidate fails for a structural reason: every orbit is a product of two orbits of Ord, and the main step of Ord gives the main step on every sort by a tensor product.

### 4.4 Binary definability among imaginaries

The obstruction in the proof for d = 1 in [11a] is the failure of (D2): an imaginary that is definable from two others but not from one. Ramsey structures can have it: the blow-up Ord_2[Q] ([11a], Example 5.5; there W = W^eq for d = 1 by [YBK]), the sort X2 of CE for d = 2 (the pair (C_1, C_3) is definable from (C_1, C_2) and (C_2, C_3); Theorem 2.9 handles it with switches of Ord), and the node sort of A_C (the meet of two nodes). In all three cases the obstruction disappears once the cogs of the sort are allowed to move several "coordinates" of an imaginary at once (switches), or once the moves are chosen at a minimal element (A_C). The computations for A_C and d = 2 (Section 3.2) found no counterexample.

### 4.5 Where a counterexample would have to come from

By Lemma 4.1, every sort of a Ramsey structure is linearly ordered by G, and has no finite invariant partition. By Corollary 4.3, sorts cannot carry a group structure in a finite homogeneous language. The proofs (Theorems 2.9 and 3.4, [11a] Theorem 3.3, [11b]) need, for each sort, enough moves that change one coordinate of an imaginary and fix the other relevant imaginaries. In CE the coordinates are points and classes, and the moves are point moves and class moves; in the grid they are rows and columns, and every sort is a product (Lemma 3.3), so the main step is a tensor product of main steps of Ord. A counterexample would need a sort whose elements are "entangled": a sort σ and a finite set of imaginaries such that every automorphism that moves an element e of σ also moves other elements of the support in a way that does not cancel. I found no such sort in the structures above. A candidate that I could not test is a structure that combines several of these features, for example the C-relation with a generic linear order, at d = 3; the program can do it, but the runs are long. (At d = 2 it is tested in R11.)

### 4.6 The imaginary main step as a special case

**Lemma 4.4. PROVED.** Suppose that A has no algebraicity. Let Q be an orbit of a tuple in binom(A, m) with m ≥ 1, and let W = Cog_F(Q), viewed in Lin_F binom(A, m). Then W^eq = BLin^eq_F(Q) (for d = m). Hence BLin^eq_F(Q) = Cog_F(Q) if and only if W = W^eq.

*Proof. Compute the spaces E^eq_I of W.* The proof of [11c], Proposition 4.3, shows BLin^eq_F(Q) ⊆ W^eq: the components of the coefficients of W at a map (O, p) vanish if O ≠ Q or p is not injective (the latter by (O1), [11a], Lemma 2.1), and for each imaginary orbit I there is at most one injective map (Q, p) ∈ J_m(I). I checked this proof. Conversely, let v ∈ W^eq. For an orbit O ≠ Q of m-sets, the identity map of O is in J_m(O), and the component of E^eq_O at this map is {0}, since every vector of W vanishes on O; so v vanishes outside Q. For an invariant equivalence relation ~ ≠ equality on Q, the quotient map Q → Q/~ is in J_m(Q/~) and is not injective, so its component of E^eq_{Q/~} is {0}; so the class sums of v for ~ vanish. Hence v ∈ BLin^eq_F(Q). The last claim follows, since W ⊆ BLin^eq_F(Q) by (O1). ∎

By `lem:minimality`, Cog_F(Q) is generated by one cog, a vector with 2m atoms (`lem:cogs` (1)). So every run of Section 6 with all generators on 2m points contains the instances "W = Cog_F(Q)" for all orbits Q of m-sets, and it tests (MS^eq) over ∅ on the sets S of the run. For m = 2 these are `run ce 2 2 4 5`, `run ce 2 3 4 4` and `run crel 2 2 4 5` (Section 6, R3 and R7). They found no failure.

*Proved cases.* For CE, Lemma 2.8 and (O1) give (MS^eq) over ∅ for Q_N and Q_E: the vectors (x, y) − (x', y) − (x, y') + (x', y') of Definition 2.7 are cogs of duo orbits of Q_N, since one point move of x and one point move of y over D (proof of Theorem 2.9) form a switch (`lem:duo-orbit-one-pair`). [11b] proves (MS^eq) for every S-orbit, every m and every F for CE ([11b], Corollary 4.3), for k nested convex equivalence relations ([11b], Proposition 4.9) and for A_C ([11b], Corollary 4.8), and it tests (MS^eq) on windows in further structures ([11b], Section 7). I did not check these proofs; the referee check `proof/11b-imaginaries-main-step-check.md` (in progress when I wrote this) reports no error in the proved claims of [11b]. That check also observes that the argument of [11b] gives (MS^eq) for (Q, E, <) with n dense classes, where W ≠ W^eq for 3 ≤ n < ω; this is another instance of the fact that the main step on the real orbits is not enough. By [11a], Remark 3.13 and [11c], Proposition 6.1, (MS^eq) on the real orbits alone does not imply W = W^eq; the proof of Theorem 2.9 also needs the main step on the imaginary sorts (Lemma 2.8).

---

## 5. Open problems

1. "Ramsey + no algebraicity implies W = W^eq for all d" (OPEN). By [11a], Corollary 5.3, it is equivalent to the same statement for d = 1, and to the same statement for all Ramsey structures, with or without algebraicity.
2. Theorem 2.9 for A_nest (d = 2), for A_C (d = 2, sketch in Section 3.2), for the grid (d = 2), and for CE at d = 3. For A_C, [11b], Corollary 4.8 (all real orbits) and [11c], Theorem B, reduce the case d = 2 to the main step on the three imaginary sorts (x, meet), (meet, y) and the nodes; the sketch of Section 3.2 treats these sorts, but I did not check every step.
3. A general version of the moves of the proof of Theorem 2.9 (point moves and class moves) for imaginary sorts: for each sort, a list of "coordinates" (real points and imaginaries) such that each coordinate can be moved while the others stay fixed. This seems to be the right analogue of switches for sorts. In all structures of this report the sorts have such coordinates: points, classes, rows, columns, meets.
4. A structure in which the coordinates of item 3 do not exist would be the first candidate for a counterexample. By Corollary 4.3 its sorts cannot carry a group. Corollary 4.3 does not exclude a sort with a G-invariant binary operation that is not a group operation, for example the quasigroup of a Steiner triple system (two elements define the third element of their triple). I do not know whether a Ramsey structure with finitely many relations and no algebraicity can have such a sort.

---

## 6. Computations

**Program.** `experiments/local-coefficients/examples/imaginaries_tests.rs` (Rust, in the crate of `experiments/local-coefficients/README.md`; it uses the exact linear algebra, the joint types and the criterion of Evans of the crate). Build and run:

```bash
cd experiments/local-coefficients
cargo build --release --example imaginaries_tests
target/release/examples/imaginaries_tests check
target/release/examples/imaginaries_tests sorts THEORY D
target/release/examples/imaginaries_tests run THEORY D FIELD K S [SEED] [LIMIT]
target/release/examples/imaginaries_tests sample THEORY D FIELD K S COUNT [SEED] [LIMIT]
target/release/examples/imaginaries_tests oe-instance
```

THEORY is one of `ce` (CE), `nested` (A_nest), `crel` (A_C), `ceo` (CE^≺), `crelo` (A_C with a generic linear order), `oe` ((Q, E, <) with infinitely many classes), `fc3` (3 classes), `paired`, `grid` (Section 3.4), and the blow-ups at level 1 `ceq`, `pairedq`, `crelq`, `gridq`. `run` tests all generators up to a scalar factor with at most K points (exactly k points for k = 1, ..., K) against all structures S with at most S points (and at least d). `sample` tests COUNT random generators with exactly K points. LIMIT bounds the number of joint types of method C (default 5 000 000; it was never reached). With `VERBOSE=1` the program prints the first instance with W^eq ∩ V_S < Ŵ ∩ V_S. The machine has 4 cores; the program runs the instances in parallel.

The columns of the tables: "W^eq < Ŵ": instances with W^eq ∩ V_S strictly smaller than Ŵ ∩ V_S; "W = W^eq": instances in which W ∩ V_S = W^eq ∩ V_S is certified, by windows (any structure) or by method C (Ramsey structures only); "W ≠ W^eq proved": the complete bound of Evans is strictly smaller than W^eq ∩ V_S; "W ≠ Ŵ proved": W ∩ V_S is known and strictly smaller than Ŵ ∩ V_S.

**R0. Checks of the theories.** `check`:

```text
ce: extensions agree with brute force: true; hereditary: true; amalgamation: true; strong amalgamation: true; structures with 1..6 points: [1, 2, 4, 8, 16, 32]
nested: extensions agree with brute force: true; hereditary: true; amalgamation: true; strong amalgamation: true; structures with 1..6 points: [1, 3, 9, 27, 81, 243]
crel: extensions agree with brute force: true; hereditary: true; amalgamation: true; strong amalgamation: true; structures with 1..6 points: [1, 1, 2, 5, 14, 42]
fc3: extensions agree with brute force: true; hereditary: true; amalgamation: true; strong amalgamation: true; structures with 1..6 points: [1, 2, 5, 14, 41, 122]
ceo: extensions agree with brute force: true; hereditary: true; amalgamation: true; strong amalgamation: true; structures with 1..6 points: [1, 4, 24, 192, 1920, 23040]
```

`THEORIES=grid,gridq check` (150 seconds; for the blow-up the brute force is run on structures with at most 2 points):

```text
grid: extensions agree with brute force: true; hereditary: true; amalgamation: true; strong amalgamation: false; structures with 1..6 points: [1, 4, 24, 196, 2016, 24976]
gridq: extensions agree with brute force: true; hereditary: true; amalgamation: true; strong amalgamation: true; structures with 1..6 points: [1, 5, 33, 281, 2961, 37277]
```

`THEORIES=pairedq,crelq,crelo,ceq check` (84 seconds):

```text
pairedq: extensions agree with brute force: true; hereditary: true; amalgamation: true; strong amalgamation: true; structures with 1..6 points: [2, 7, 24, 82, 280, 956]
crelq: extensions agree with brute force: true; hereditary: true; amalgamation: true; strong amalgamation: true; structures with 1..6 points: [1, 2, 5, 15, 51, 188]
crelo: extensions agree with brute force: true; hereditary: true; amalgamation: true; strong amalgamation: true; structures with 1..6 points: [1, 2, 12, 120, 1680, 30240]
ceq: extensions agree with brute force: true; hereditary: true; amalgamation: true; strong amalgamation: true; structures with 1..6 points: [1, 3, 9, 27, 81, 243]
```

The numbers agree with formulas. For a blow-up at level 1 of a base with b(m) structures on m points, the number is Σ_m binom(k − 1, m − 1) b(m) (a convex partition into m classes, then a structure of the base on the classes); with b(m) = p(m) for `paired` (p(1) = 2, p(2) = 5, p(m) = 2 p(m − 1) + p(m − 2): every point is a single lower or upper point, or a lower point followed by its partner), b(m) = Catalan(m − 1) for A_C, and b(m) = 2^(m − 1) for CE, this gives the rows `pairedq`, `crelq` and `ceq` (the last one is 3^(k − 1), as for `nested`). For `crelo` the number is Catalan(k − 1) · k!.

**R1. Sorts.** `sorts ce 1`: one orbit of points, 5 orbitals, 3 relations (equality, E, full), with |J| = 1, 1, 1. `sorts ce 2` (0.07 seconds):

```text
  orbit 0: 2 points; R0 = []; 33 pair types (orbitals)                 [Q_N]
  orbit 1: 2 points; R0 = [[1, 0], [0, 1]]; 15 pair types (orbitals)   [Q_E]
  sort 0: orbit 0, relation with 1 orbitals, keeps {x1, [x1], x2, [x2]}; |J| = 1
  sort 1: orbit 0, relation with 3 orbitals, keeps {[x1], x2, [x2]}; |J| = 1      [P2]
  sort 2: orbit 0, relation with 3 orbitals, keeps {x1, [x1], [x2]}; |J| = 1      [P1]
  sort 3: orbit 0, relation with 5 orbitals, keeps {x2, [x2]}; |J| = 4            [points]
  sort 4: orbit 0, relation with 5 orbitals, keeps {x1, [x1]}; |J| = 4            [points]
  sort 5: orbit 0, relation with 9 orbitals, keeps {[x1], [x2]}; |J| = 1          [X2]
  sort 6: orbit 0, relation with 15 orbitals, keeps {[x2]}; |J| = 3               [X]
  sort 7: orbit 0, relation with 15 orbitals, keeps {[x1]}; |J| = 3               [X]
  sort 8: orbit 0, relation with 33 orbitals, keeps {}; |J| = 2                   [⋆]
  sort 9: orbit 1, relation with 1 orbitals, keeps {x1, [x1], x2, [x2]}; |J| = 1
  sort 10: orbit 1, relation with 3 orbitals, keeps {[x1], x2, [x2]}; |J| = 4     [points]
  sort 11: orbit 1, relation with 3 orbitals, keeps {x1, [x1], [x2]}; |J| = 4     [points]
  sort 12: orbit 1, relation with 13 orbitals, keeps {[x1], [x2]}; |J| = 3        [X]
  sort 13: orbit 1, relation with 15 orbitals, keeps {}; |J| = 2                  [⋆]
```

(The labels in brackets are mine. "keeps" lists the coordinates on which all pairs of the relation agree; the program checks that the relation is exactly the set of pairs that agree on them; a relation that is not described in this way would be marked "NOT described".) This agrees with Lemmas 2.3 and 2.5. `sorts nested 2`: orbits with 61, 17 and 35 orbitals; 16, 6 and 10 relations; all described by the coordinates x_i, [x_i]_1, [x_i]_2 that they keep. `sorts crel 2`: one orbit with 43 orbitals; 7 relations, keeping {x1, x2, meet}, {x2, meet}, {x1, meet}, {x2}, {x1}, {meet}, {}; |J| = 1, 1, 1, 2, 2, 1, 1. `sorts ceo 2` (90 seconds): orbits with 151, 151, 59 and 59 orbitals; 9, 9, 5 and 5 relations, all described by the coordinates x_i, [x_i] that they keep.

**R2. Validation for d = 1** (agrees with [11a], Section 7, where the numbers can be compared):

| command | structure | field | instances | W^eq < Ŵ | W = W^eq | W ≠ W^eq proved | undecided | W ≠ Ŵ proved | seconds |
|---|---|---|---|---|---|---|---|---|---|
| `run ce 1 2 3 5 1` | CE | F_2 | 217 | 26 | 217 | 0 | 0 | 26 | 0.0 |
| `run ce 1 3 3 5 2` | CE | F_3 | 651 | 52 | 651 | 0 | 0 | 52 | 0.1 |
| `run fc3 1 3 3 5 1` | (Q, E, <), 3 classes | F_3 | 1575 | 116 | 1517 | 58 | 0 | 174 | 1.1 |
| `run oe 1 3 3 5 1` | (Q, E, <), ω classes | F_3 | 1875 | 140 | 1818 | 0 | 57 | 140 | 0.4 |
| `run nested 1 3 3 5 5` | A_nest | F_3 | 5203 | 592 | 5203 | 0 | 0 | 592 | 10.8 |
| `run paired 1 3 3 5 1` | paired | F_3 | 7080 | 230 | 7080 | 0 | 0 | 230 | 4.3 |

The rows CE and 3 classes are the rows of [11a] for (3, 5). For ω classes, [11a] has 1872 certified and 3 undecided instances with more windows; my program uses fewer windows, and no instance is a proved counterexample in either program. The first counterexample for 3 classes is the generator a + b + c with three points in three classes and S with two points in two classes, as in [11a].

**R3. CE, d = 2.**

| command | field | generators; S | instances | W^eq < Ŵ | W = W^eq (windows; Evans) | W ≠ W^eq proved | undecided | W ≠ Ŵ proved | seconds |
|---|---|---|---|---|---|---|---|---|---|
| `run ce 2 2 4 5 3` | F_2 | all, ≤ 4 points; ≤ 5 points | 10 380 | 1808 | 10 380 (6624; 3756) | 0 | 0 | 1808 | 16.4 |
| `run ce 2 3 4 4 4` | F_3 | all, ≤ 4 points; ≤ 4 points | 36 204 | 4221 | 36 204 (22 256; 13 948) | 0 | 0 | 4221 | 32.0 |
| `run ce 2 3 3 5 2` | F_3 | all, ≤ 3 points; ≤ 5 points | 1260 | 84 | 1260 (1218; 42) | 0 | 0 | 84 | 0.3 |
| `sample ce 2 2 5 5 300 19` | F_2 | 300 random, 5 points; ≤ 5 points | 9000 | 2348 | 9000 (3518; 5482) | 0 | 0 | 2348 | 39.5 |
| `sample ce 2 3 5 4 300 20` | F_3 | 300 random, 5 points; ≤ 4 points | 4200 | 742 | 4200 (1670; 2530) | 0 | 0 | 742 | 8.7 |

The first instance with W^eq ∩ V_S < Ŵ ∩ V_S: the generator (x, y) + (x, z) over F_2 with x < y < z, where y and z lie in one class and x in another, and S with three points in three classes; there dim Ŵ ∩ V_S = 1 and W^eq ∩ V_S = 0. The coefficient at the sort P1 (row sums Σ_{y ∈ C} v(x, y)) is 0 on W, and it is not 0 on the vector of Ŵ ∩ V_S.

**R4. A_nest, d = 2.**

| command | field | generators; S | instances | W^eq < Ŵ | W = W^eq | W ≠ W^eq proved | undecided | seconds |
|---|---|---|---|---|---|---|---|---|
| `run nested 2 2 3 4 6` | F_2 | all, ≤ 3; ≤ 4 | 1521 | 83 | 1521 | 0 | 0 | 2.4 |
| `run nested 2 2 4 3 14` | F_2 | all, ≤ 4; ≤ 3 | 13 752 | 730 | 13 752 | 0 | 0 | 9.7 |
| `run nested 2 3 3 4 15` | F_3 | all, ≤ 3; ≤ 4 | 3627 | 108 | 3627 | 0 | 0 | 2.7 |
| `sample nested 2 2 4 5 300 16` | F_2 | 300 random, 4; ≤ 5 | 36 000 | 7694 | 36 000 | 0 | 0 | 153.1 |

`sorts ceq 2` (the blow-up of CE at level 1; 1.7 seconds) gives 3 orbits of increasing pairs with 17, 61 and 35 orbitals and 6, 16 and 10 relations (32 sorts), the same numbers as `sorts nested 2` (1.9 seconds). (For `ceq` the printed descriptions "keeps ..." use features that are not adapted to the blow-up, and 9 of them are marked "NOT described"; only the numbers are compared.)

**R5. (Q, E, <) with infinitely many classes, d = 2 (not Ramsey; control).** `run oe 2 2 4 4 11`: 14 014 instances, 2302 with W^eq < Ŵ, 7538 with W = W^eq certified by windows, 0 proved counterexamples, 6476 undecided (85.5 seconds). `oe-instance` tests the instance of [11c], Proposition 8.6:

```text
[11c], Proposition 8.6: dim Ŵ ∩ V_S = 1, dim W^eq ∩ V_S = 1, v in W^eq ∩ V_S: true
windows: dim 0 , v certified: false; Evans bound (complete: true): dim 1, v in it: true
```

So my program confirms, with its own sorts, that the vector v of [11c] lies in W^eq ∩ V_S. It cannot decide whether v ∈ W: the windows find nothing, and the bound of Evans contains v, as it must if v ∉ W is detected only by a function that is not G_S-invariant in the sense of method C. The claim v ∉ W is from [11c]; I did not check its proof.

**R6. paired (algebraicity), d = 2.** `run paired 2 2 4 4 12`: F_2, all generators with at most 4 points, S with at most 4 points: 57 132 instances, 3800 with W^eq < Ŵ, all with W = W^eq (48 718 by windows, 8414 by Evans), 3800 with W ≠ Ŵ (34.8 seconds). `run paired 2 3 3 5 13`: F_3, (3, 5): 14 500 instances, 1192 with W^eq < Ŵ, all with W = W^eq (2.5 seconds).

**R7. A_C, d = 2.**

| command | field | generators; S | instances | W^eq < Ŵ | W = W^eq (windows; Evans) | W ≠ W^eq proved | undecided | seconds |
|---|---|---|---|---|---|---|---|---|
| `run crel 2 2 3 4 7` | F_2 | all, ≤ 3; ≤ 4 | 72 | 10 | 72 (72; 0) | 0 | 0 | 0.2 |
| `run crel 2 2 4 5 8` | F_2 | all, ≤ 4; ≤ 5 | 4708 | 320 | 4708 (2325; 2383) | 0 | 0 | 464.6 |
| `sample crel 2 3 4 5 150 17` | F_3 | 150 random, 4; ≤ 5 | 3300 | 159 | 3300 (1616; 1684) | 0 | 0 | 242.6 |
| `sample crel 2 2 5 4 200 18` | F_2 | 200 random, 5; ≤ 4 | 1600 | 58 | 1600 (328; 1272) | 0 | 0 | 205.5 |

**R8. CE^≺, d = 2.**

| command | field | generators; S | instances | W^eq < Ŵ | W = W^eq (windows; Evans) | W ≠ W^eq proved | undecided | seconds |
|---|---|---|---|---|---|---|---|---|
| `run ceo 2 2 3 3 21` | F_2 | all, ≤ 3; ≤ 3 | 2800 | 40 | 2800 (2754; 46) | 0 | 0 | 89.4 |
| `run ceo 2 3 3 3 22` | F_3 | all, ≤ 3; ≤ 3 | 6832 | 64 | 6832 (6469; 363) | 0 | 0 | 98.1 |
| `sample ceo 2 2 3 4 40 23` | F_2 | 40 random, 3; ≤ 4 | 8800 | 318 | 8800 (8124; 676) | 0 | 0 | 138.4 |
| `run ceo 1 3 3 4 24` (d = 1) | F_3 | all, ≤ 3; ≤ 4 | 23 205 | 1504 | 23 205 (11 779; 11 426) | 0 | 0 | 216.5 |

**R9. CE, d = 3.** `sorts ce 3` (336 seconds, one thread): four orbits of 3-sets, namely Q_NNN (three classes; 245 orbitals), the two orbits with one pair in a class (87 orbitals each), and Q_EEE (one class; 65 orbitals). They carry 27, 15, 15 and 9 invariant equivalence relations. Every relation is described exactly by the points and classes of the entries that it keeps: 27 = 3^3 on Q_NNN (point, class or nothing at each coordinate); 15 = 3 x 5 when two entries share a class (the 5 relations of Lemma 2.3 (2) on these two entries); 9 = 7 + 2 on Q_EEE (a non-empty set of the three points, the class, or nothing). So the pattern of Lemma 2.3 persists at d = 3. There are 66 sorts, with |J| between 1 and 12.

| command | field | generators; S | instances | W^eq < Ŵ | W = W^eq (windows; Evans) | W ≠ W^eq proved | undecided | seconds |
|---|---|---|---|---|---|---|---|---|
| `run ce 3 2 4 4 31` | F_2 | all, ≤ 4; ≤ 4 | 1104 | 5 | 1104 (1103; 1) | 0 | 0 | 343.1 |

The first instance with W^eq ∩ V_S < Ŵ ∩ V_S: the generator (x_0, x_1, x_2) + (x_0, x_1, x_3) over F_2 on four points x_0 < x_1 < x_2 < x_3, where x_2 and x_3 lie in one class and x_0, x_1 in two other classes, and S with four points in four classes.

**R10. Blow-ups at level 1 (Ramsey, no algebraicity).** `pairedq` and `crelq` are the blow-ups B_1[Q] of [11a], Definition 5.1, of `paired` and of A_C: every point becomes a dense convex class. The program uses the relations E (same class) and, for each relation of B, the same relation on tuples of points in pairwise distinct classes; these are quantifier-free interdefinable with the relations of [11a], Definition 5.1, for d = 1. By [11a], Proposition 5.2 (1) and (3), both structures have no algebraicity and Ramsey ages. At level 1 they are equivalent to level 1 of the base ([11a], Proposition 5.2 (6)); at level 2 they are new test structures. The sorts (`sorts pairedq 1`, `sorts pairedq 2`, `sorts crelq 1`, `sorts crelq 2`; about one second each): `pairedq` has 2 orbits of points and 6 sorts at d = 1, 7 orbits of 2-sets and 51 sorts at d = 2; `crelq` has 1 orbit of points and 3 sorts at d = 1, 2 orbits of 2-sets and 19 sorts at d = 2. Every relation is described exactly by the points, the classes, the pairs of partner classes (`pairedq`) and the meets of classes (`crelq`) that it keeps.

| command | field | generators; S | instances | W^eq < Ŵ | W = W^eq (windows; Evans) | W ≠ W^eq proved | undecided | seconds |
|---|---|---|---|---|---|---|---|---|
| `run pairedq 1 3 3 4 41` | F_3 | all, ≤ 3; ≤ 4 | 12 880 | 1422 | 12 880 (7973; 4907) | 0 | 0 | 7.3 |
| `run pairedq 2 2 3 4 42` | F_2 | all, ≤ 3; ≤ 4 | 11 639 | 290 | 11 639 (11 522; 117) | 0 | 0 | 2.8 |
| `run pairedq 2 3 3 4 45` | F_3 | all, ≤ 3; ≤ 4 | 27 911 | 548 | 27 911 (27 336; 575) | 0 | 0 | 5.3 |
| `sample pairedq 2 2 4 4 200 47` | F_2 | 200 random, 4; ≤ 4 | 22 600 | 1388 | 22 600 (17 559; 5041) | 0 | 0 | 23.1 |
| `run crelq 2 2 3 4 43` | F_2 | all, ≤ 3; ≤ 4 | 484 | 57 | 484 (480; 4) | 0 | 0 | 1.2 |
| `run crelq 2 3 3 4 46` | F_3 | all, ≤ 3; ≤ 4 | 1144 | 72 | 1144 (1037; 107) | 0 | 0 | 2.5 |
| `sample crelq 2 2 4 4 200 48` | F_2 | 200 random, 4; ≤ 4 | 4400 | 628 | 4400 (2471; 1929) | 0 | 0 | 76.2 |

**R11. The convexly ordered C-relation with a generic linear order** (`crelo`; Ramsey by [B14], Theorem 1.3, as for CE^≺). `sorts crelo 2` (81 seconds): two orbits of increasing pairs (the generic order agrees with < or not), with 201 orbitals each, and 7 relations on each orbit, the same lattice as for A_C (equality, (x, meet), (meet, y), x, y, meet, full). The age is C_1 ∧ C_2 with C_1 the age of A_C (signature {C, <}) and C_2 the finite linear orders; both are strong amalgamation classes with the Ramsey property ([Bod12], Example 8.1.8, for C_1), so [B14], Theorem 1.3, applies. No algebraicity (strong amalgamation); no least supports up to length 2 (the meet of two points is still an imaginary without a least support).

| command | field | generators; S | instances | W^eq < Ŵ | W = W^eq (windows; Evans) | W ≠ W^eq proved | undecided | seconds |
|---|---|---|---|---|---|---|---|---|
| `run crelo 2 2 3 4 44` | F_2 | all, ≤ 3; ≤ 4 | 6700 | 968 | 6700 (5316; 1384) | 0 | 0 | 433.4 |

The run `sample crelo 2 2 4 4 100 49` (generators with 4 points) did not finish in 110 CPU minutes, and I stopped it; it printed no result.

**R12. The grid (Section 3.4).** `sorts grid 1`: one orbit of points, 9 orbitals, 4 relations (equality, same row, same column, full), |J| = 1 each, as in the proof of Theorem 3.4. `sorts grid 2` (70 seconds): 4 orbits of increasing pairs with 169, 39, 169 and 39 orbitals, and 48 sorts (16, 8, 16, 8), all described exactly by the points, rows and columns that they keep. The sort "orbit O_0 itself" has |J| = 2: the identity of O_0 and the map from O_2 (the other diagonal). All values of |J| agree with Lemma 3.3 (4), which gives |J_2(P_{i,j})| = Σ_O binom(r_O, i) binom(c_O, j), where O runs over the four orbits and r_O, c_O are the numbers of rows and columns of a pair of O ((2, 2), (2, 1), (2, 2), (1, 2)): this gives 2, 5, 5, 12, 3, 3, 7, 7, 4 for (i, j) = (2,2), (1,2), (2,1), (1,1), (0,2), (2,0), (0,1), (1,0), (0,0), as printed. The 16 relations on O_0 give the types P_{i,j} of Lemma 3.3: (2,2) once, (1,2) and (2,1) twice each, (1,1) four times (for example "keep the row of x_2 and the column of x_1", a point that is not an entry of the pair), (2,0), (0,2) once each, (1,0), (0,1) twice each, (0,0) once.

| command | field | generators; S | instances | W^eq < Ŵ | W = W^eq (windows; Evans) | W ≠ W^eq proved | undecided | seconds |
|---|---|---|---|---|---|---|---|---|
| `run grid 1 2 3 4 51` | F_2 | all, ≤ 3; ≤ 4 | 6525 | 442 | 6525 (3193; 3332) | 0 | 0 | 294.4 |
| `run gridq 1 2 3 3 53` | F_2 | all, ≤ 3; ≤ 3 | 1521 | 100 | 1521 (512; 1009) | 0 | 0 | 22.2 |
| `run grid 2 2 3 3 54` | F_2 | all, ≤ 3; ≤ 3 | 2800 | 104 | 2800 (2746; 54) | 0 | 0 | 80.2 |
| `run grid 2 2 3 4 55` | F_2 | all, ≤ 3; ≤ 4 | 22 400 | 2530 | 22 400 (20 820; 1580) | 0 | 0 | 309.0 |
| `run gridq 2 2 3 3 57` | F_2 | all, ≤ 3; ≤ 3 | 5206 | 124 | 5206 (5134; 72) | 0 | 0 | 308.3 |

The run `run gridq 2 2 3 3 57` is a test of the blow-up Grid_1[Q] (Ramsey, no algebraicity) at level 2, which Theorem 3.4 and Lemma 3.5 do not cover. `sorts gridq 2` (298 seconds): 5 orbits of increasing pairs (one class; different classes in one row; different classes in one column; different classes in different rows and columns, two orientations) with 21, 59, 59, 213 and 213 orbitals, and 7, 13, 13, 25 and 25 relations (83 sorts), all described exactly by the points, classes, rows of classes and columns of classes that they keep. On the orbit "one class" the 7 relations are: equality, same first point, same second point, same class, same row, same column, and the full relation.

Two runs were stopped by me before the end, because they were too slow and Theorem 3.4 covers them: `run grid 1 2 3 5 51` (about 65 000 instances, with S of up to 5 points) and `sample grid 2 2 4 4 30 56` (29 CPU minutes; generators with 4 points, for which the search of method C is long in the grid).

The first instance with W^eq ∩ V_S < Ŵ ∩ V_S for d = 1: the generator x + y over F_2 with x and y in one column and in different rows, and S with two points in different rows and different columns. Every vector of W has column sums 0 (over F_2), so W^eq ∩ V_S = 0, while Ŵ ∩ V_S is spanned by the sum of the two points of S. Since W = W^eq (Theorem 3.4), this instance has W ≠ Ŵ.

**Tally.** Instances on Ramsey structures, all with W ∩ V_S = W^eq ∩ V_S: CE 63 016 (R2: 868; R3: 61 044; R9: 1104), A_nest 60 103 (R2: 5203; R4: 54 900), A_C 9680 (R7), CE^≺ 41 637 (R8), A_C^≺ 6700 (R11), `paired` 78 712 (R2: 7080; R6: 71 632), `pairedq` 75 030 and `crelq` 6028 (R10), the grid 31 725 and `gridq` 6727 (R12). Total: 379 358. No instance on a Ramsey structure was undecided. (The non-Ramsey controls `oe` and `fc3` are not counted.)

**Limits.** The generators have at most 5 points and S has at most 5 points; d ≤ 2, and d = 3 for CE (R9). "W = W^eq" for an instance means W ∩ V_S = W^eq ∩ V_S; it says nothing about larger S. The criterion of Evans is used as exact only for the Ramsey structures (CE, A_nest, A_C, CE^≺, A_C^≺, paired, the blow-ups, the grid), with the Ramsey property CITED or PROVED as above. The time of `sorts ce 3` is about 8 minutes (single thread), so larger d needs a faster composition of pair types. For structures with many types (the grid, A_C^≺) the runs with S of 5 points take hours; I used S with at most 4 points there.
