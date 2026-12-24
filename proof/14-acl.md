# 14. Algebraically closed tuples and local coefficients (synthesis)

**Question of the author of `experiment.tex` (the note).** "For atoms with algebraicity, should we always work with algebraically closed tuples and take local coefficients that way?" The atoms are the points of the structure A.

**Sources.** [14a] = `proof/14a-acl-theory.md` (theory), checked in [14a-c] = `proof/14a-acl-theory-check.md`. [14b] = `proof/14b-acl-computations.md` (computations), checked in [14b-c] = `proof/14b-acl-computations-check.md`. All four files exist; no agent failed. Other labels: [09] = `proof/09-least-supports.md` (checked in `proof/09-check-judgement.md`), [11a] = `proof/11a-imaginaries-d1.md`, [12c] = `proof/12c-sorts-closures.md` (checked in `proof/12c-sorts-closures-check1.md`), [KPT] as in [14a]. Labels such as `cor:ramsey-main` are labels of the note.

**Status words.** PROVED: a complete argument is at the given place (in a report, after the repairs of Section 3, or in this file). CITED: the statement is at the given place of a source or of a checked report, and I read it there. COMPUTED: exact command and output at the given place. FALSE: refuted, with the counterexample. OPEN: not known.

**Status of this file.** Finished (judge and synthesis, first run). I edited no other file and wrote no new program. My reruns are in Section 4.

---

## 0. Answer and claims

### 0.1 Answer to the question

1. Yes, with one change: use every closed set B ⊆ dcl(a), not only the closures of the sub-tuples of a. ("Algebraically closed" is "definably closed" here, and closures of finite sets are finite.)
2. The resulting closure Ŵ^cl always satisfies W ⊆ W^eq ⊆ Ŵ^cl ⊆ Ŵ, so it is never worse than Ŵ.
3. At level d, Ŵ^cl = Ŵ for every W if and only if d < n (Definition 1.1); for d ≥ n, some W has W = Ŵ^cl ≠ Ŵ, as in `paired`.
4. Limit: at level d, W = Ŵ^cl for every W if and only if A has EI up to length d and W = W^eq for every W. Without EI (CE, the grid G2), imaginaries are needed.
5. A Ramsey age, EI_d and a unary coding set give W = Ŵ^cl at level d; this contains `cor:ramsey-main`.
6. OPEN: a Ramsey age with EI and no unary coding set (test case: the tree of the C-relation; no counterexample at d ≤ 2).

### 0.2 Claims

"[14a-c] correct" means that the referee found no error; "judge" marks a point that I verified myself (Section 2). The labels H1 to H9 are the hypotheses of the main session.

| # | claim | status | proof place | check verdict |
|---|---|---|---|---|
| 1 | (H1) With the order, acl(X) = dcl(X) for finite X, and dcl(X) is finite; dcl is a closure operator with G_{dcl(X)} = G_X | PROVED | [14a] Lemma 1.4; [14b] Lemma 1.2 | correct ([14a-c] §1.1, [14b-c] §1.1) |
| 2 | A G-map p : O → Q between orbits of tuples has p(a) ⊆ dcl(a); a ↦ dcl(a) is a bijective G-map onto a closed orbit; a G-map O → O is the identity | PROVED | [14a] Lemma 1.5 | correct |
| 3 | (H2 a) J^cl_d(Q) = J_d(Q), and Ŵ^cl is the real part of W^eq (orbits of arbitrary real tuples add no condition) | PROVED; COMPUTED (two independent codes agree on about 1.9 million instances) | [14a] Prop. 2.3; [14b] Lemma 1.5 (2), §2.3 | correct ([14a-c] §1.2; [14b-c] §1.2, §4.1) |
| 4 | (H2 b) W ⊆ W^eq ⊆ Ŵ^cl ⊆ Ŵ^var ⊆ Ŵ | PROVED; COMPUTED (0 failures) | [14a] Props. 2.4, 2.8 (1); [14b] Lemma 1.5 (1) | correct |
| 5 | (H2 c) Ŵ^cl = Ŵ for every d and W if A has no essential algebraicity (dcl(X) = X ∪ dcl(∅) for all finite X); in particular under no algebraicity | PROVED | [14a] Prop. 2.5 | correct (second paragraph of the proof not needed) |
| 6 | At level d: Ŵ^cl = Ŵ for every W if and only if d < n | PROVED | Section 2, A1 (from [14a] Prop. 2.5 and Cor. 4.3) | addition of [14a-c] (A1); judge: re-derived |
| 7 | (H2, variant) Ŵ^var = Ŵ^cl if every closed subset of dcl(a) is the closure of a sub-tuple of a; this holds if the closure is unary and symmetric | PROVED | [14a] Prop. 2.8 (2); [14b] §3.6 | correct ([14a-c] §1.3; [14b-c] §1.5) |
| 8 | (H2, variant) "The variant gives the same closure" | FALSE: CE⁺ at d = 1, G2 at d = 2 (W = Ŵ^cl ≠ Ŵ^var); also Grid3 and the tree (computed) | [14a] Prop. 2.8 (3), (4); [14b] §3.3 to §3.6; [14a-c] §4 (T2) | correct |
| 9 | The local coefficients of the note, taken only at the closed sub-tuples, give a closure that contains Ŵ and can be larger (`paired`, W = {0}) | PROVED | [14a] Rem. 2.9 | correct |
| 10 | (H3) Lin_F binom(A, d) ≅ ⊕_{Q̄} F^{P_d(Q̄)} ⊗ Lin_F Q̄ over the closed orbits Q̄; the module does not change | PROVED | [14a] Prop. 3.1 | correct (wording N1) |
| 11 | (H4) In `paired`, W = {v : v(a) + v(a') = 0 for every pair} has W = Ŵ^cl ≠ Ŵ | PROVED; COMPUTED | [14a] Ex. 4.5; [14b] §3.2 | correct |
| 12 | In `paired`, W = Ŵ^cl for every W at every level | PROVED; COMPUTED (d ≤ 3, 772 915 instances; d = 2 independently, 77 780) | [14a] Prop. 7.2 (3); [14b] §3.2; [14a-c] §4 (b) | correct |
| 13 | (H9, general form) If Y' ⊆ dcl(Y), \|Y\| = \|Y'\|, and a point of Y' \ Y is outside dcl(Y ∩ Y'), then the span W of the orbit of y − y' has W = Ŵ^cl ≠ Ŵ | PROVED; COMPUTED (G2: all 10 configurations at d = 2, all 650 at d = 3) | [14a] Thm. 4.1; [14a-c] §4 (T1) | correct; the computation of [14a] tests only parts (1), (2) (repair E2) |
| 14 | (H9, corrected) Essential algebraicity gives W = Ŵ^cl ≠ Ŵ for some W at every level d ≥ n | PROVED | [14a] Lemma 4.2, Cor. 4.3 | correct |
| 15 | (H9, as stated) "If A has algebraicity, then W ≠ Ŵ for some d and W" | FALSE: Ord^c (Q with one fixed point) has algebraicity and W = Ŵ for every W | [14a] Rem. 4.4 (a), Prop. 7.2 (2); COMPUTED in [14a-c] §4 (b) (d ≤ 3) | correct |
| 16 | (H9, bookkeeping) y and y' never lie in one orbit; only the sets of entries matter | PROVED; COMPUTED (the case never occurs) | [14a] Lemma 1.5 (3), Rem. 4.4 (b), (c); [14b] §3.6 | correct; [14b] claim 16 correct after repair E2' |
| 17 | (H5) EI_d ⟺ least closed supports up to length d; under no algebraicity ⟺ least supports up to length d; ⟺ every invariant equivalence relation on an orbit of tuples of length ≤ d is the kernel of a G-map to an orbit of tuples; EI ⟺ every open subgroup is G_Y with Y finite | PROVED | [14a] Prop. 5.3 | correct |
| 18 | (H5) EI_d gives W^eq = Ŵ^cl at level d | PROVED | [14a] Prop. 5.4; [14b] Cor. 1.6 | correct |
| 19 | Converse (no Ramsey hypothesis): if EI_d fails, some W at level d has W = W^eq ≠ Ŵ^cl | PROVED (new) | [14a] Thm. 5.6 (with Neumann's lemma, Lemma 5.5) | correct; judge: re-derived (Section 2) |
| 20 | Criterion: at level d, W^eq = Ŵ^cl for every W ⟺ EI_d; W = Ŵ^cl for every W ⟺ EI_d and W = W^eq for every W | PROVED | [14a] Cor. 5.7 (1), (2) | correct |
| 21 | Under no algebraicity: W = Ŵ for every W at level d implies least supports up to length d (the note has this for d ≤ 1, `cor:degree-one`) | PROVED (new) | [14a] Cor. 5.7 (3) | correct |
| 22 | The four structures of `cor:four-structures` have least supports for every length | PROVED (second proof; the first is [09]) | [14a] Cor. 5.8; [09] §0.2, rows 2, 6, 7a | correct after repair E3 (credit) |
| 23 | EI and a unary closure on points give a unary coding set of points | PROVED | [14a] Lemma 6.1 | correct |
| 24 | (H5) A Ramsey age, EI_d and a unary coding set give W = Ŵ^cl at level d, for every F | PROVED | [14a] Thm. 6.2 with repair E1; [12c] Thm. 5.3 (CITED, checked) | correct; EI_d suffices (E1); judge: verified |
| 25 | (H5) A Ramsey age, EI and dcl(X) = ∪_{x ∈ X} dcl(x) give W = Ŵ^cl for every d; this contains `cor:ramsey-main` | PROVED | [14a] Cors. 6.3, 6.4 | correct |
| 26 | "Unary closure" in (H5) can be weakened to "unary coding set": Ord_2⁺ and Grid3 have a Ramsey age, EI, a non-unary closure and W = Ŵ^cl for every W | PROVED; COMPUTED (Grid3, d ≤ 2) | [14a] Prop. 7.2 (4); [14b] §4, Lemma 2.2 | correct |
| 27 | The example structures B[k], Q[k], Ord^c, CE, CE⁺, G2, Ord_2, Ord_2⁺, chain products, Grid3: setting, groups, closures, Ramsey ages, EI or not, unary coding sets | PROVED; Ramsey ages CITED ([KPT] Thms. 4.8, 6.2, 6.5, 6.6, Lemma 6.7) | [14a] Lemma 7.1; [14b] §2.3, Lemma 2.2 | correct; [14b] table §2.3 row `ce` wrong (repair E1') |
| 28 | W = Ŵ^cl for every W in Q[k], B[k] (B Ramsey, no algebraicity, least supports), Ord^c, CE⁺, Ord_2⁺; W ≠ Ŵ for some W at every d ≥ 1 there, except in Ord^c | PROVED | [14a] Prop. 7.2 | correct |
| 29 | (H6) CE: no algebraicity, so Ŵ^cl = Ŵ; W ≠ Ŵ for the class-sum subspace at d = 1; W = W^eq for every W | PROVED (W = W^eq CITED: [12c] Cor. 6.3); COMPUTED | [14a] Prop. 7.3 (1); [14b] §3.7 | correct |
| 30 | (H7) G2 is homogeneous with a Ramsey age, essential algebraicity, a non-unary closure and no EI; the row-sum subspace has W ≠ Ŵ^cl = Ŵ at d = 1; W = W^eq for every W | PROVED; COMPUTED | [14a] Lemma 7.1, Prop. 7.3 (2); [14b] §3.3 | correct |
| 31 | In G2 also W ≠ Ŵ^cl at d = 2 (row-pair sums) | COMPUTED | [14b] §3.3 (`rowsums`) | correct |
| 32 | Ord_2: Ramsey age, non-unary closure, no EI; W ≠ Ŵ^cl = Ŵ at d = 1 for some W; W = W^eq for every W | PROVED | [14a] Prop. 7.3 (3) | correct |
| 33 | The Ramsey hypothesis cannot be dropped: A_1[k] has algebraicity, EI and a unary coding set, and W ≠ Ŵ^cl = W^eq for some W at d = 2 | PROVED | [14a] Prop. 7.4 with repair E4; [09] Prop. 4.1 | correct after repair E4; judge: verified |
| 34 | (H8, as stated) "Ramsey + EI + non-unary closure" is the open case | needs a change: Ord_2⁺ and Grid3 lie in this class and are decided (row 26) | [14a] §8.1; [14b] §4 | correct |
| 35 | The tree T (leaves and nodes of the convexly ordered binary branching C-relation, language U_N, R, <) is homogeneous, has a Ramsey age, a non-unary closure and no unary coding set | PROVED | [14b-c] Lemma 3.1; [KPT] Thm. 4.8; [12c] Prop. 7.1 | correct (homogeneity was a sketch in [14b]; repair R1) |
| 36 | T has EI_2 (all 4 and 44 sorts at levels 1, 2 are real) | COMPUTED (exact finite computation, with Lemma 3.1 of [14b-c]) | [14b] §3.5; my rerun of level 1 (Section 4) | correct |
| 37 | In T at d ≤ 2, no instance has W ≠ Ŵ^cl (129 912 instances); W ≠ Ŵ on 1722 | COMPUTED | [14b] §3.5 | correct |
| 38 | Problem 8.1: a Ramsey age and EI give W = Ŵ^cl at every level (open only without a unary coding set) | OPEN | [14a] §8.1; [14b] §6 | correct |
| 39 | Other computations: `paired2`, `triples`, `pairedgraph` (no W ≠ Ŵ^cl), controls (Ord, random ordered graph: W = Ŵ), the theories against finite models | COMPUTED | [14b] §3.1, §3.7; [14b-c] §4.2 | correct |

---

## 1. Definitions and the main results

The definitions are those of [14a], Sections 1, 2 and 5. A is as in the note, with an invariant linear order, and G = Aut(A).

**Definition 1.1.** For a finite set X ⊆ A, dcl(X) is the set of the points that G_X fixes. X is *closed* if dcl(X) = X. Put K = dcl(∅). A has *essential algebraicity* if dcl(X) ≠ X ∪ K for some finite X; then n is the least size of such an X. Otherwise n = ∞.

*Example.* In `paired` = Q × {0, 1}, dcl({(q, 0)}) = {(q, 0), (q, 1)} and K = ∅, so n = 1. In Ord^c (Q with one extra point c below Q), dcl(X) = X ∪ {c}: there is algebraicity, but no essential algebraicity. In the grid G2, single points are closed, and two points in different rows and columns have the rectangle of four points as closure; so n = 2.

**Definition 1.2 (closed local closure).** Let W ⊆ Lin_F binom(A, d) be equivariant. For a closed orbit Q, the index set J^cl_d(Q) is the set of the G-orbits O' of pairs (a, B) with a ∈ binom(A, d), B ∈ Q and B ⊆ dcl(a). The closed local coefficient of v at B ∈ Q is the vector (Σ { v(a) : (a, B) ∈ O' })_{O' ∈ J^cl_d(Q)}. E^cl_Q is the set of these vectors for w ∈ W and B ∈ Q, and Ŵ^cl is the set of the v whose closed local coefficients lie in E^cl_Q at every closed orbit Q. The *variant* Ŵ^var uses only the pairs with B = dcl(b) for a sub-tuple b of a.

*Example.* In `paired` at d = 1, the closed local coefficient at a pair u = {(q, 0), (q, 1)} is (v(q, 0), v(q, 1)). For the subspace W of row 11, E^cl at the orbit of the pairs is {(s, −s)}, so Ŵ^cl = W. The note's coefficients see one point at a time, and Ŵ is the set of the vectors with sum 0.

**Definition 1.3 (EI).** A has EI up to length d (EI_d) if, for every class C of an invariant equivalence relation on an orbit of tuples of length at most d, the setwise stabiliser of C is G_Y for a finite set Y of points. A has EI if it has EI_d for every d. A *unary coding set* is as in [12c], Definition 2.2: a G-invariant set of imaginaries, a union of finitely many orbits, that codes every open subgroup (UC1), has a unary closure (UC2), and has no two distinct interdefinable elements (UC3).

*Example.* Q[k] and Ord_2⁺ have EI. G2 does not: a row has no code. The rows and the columns form a unary coding set of imaginaries for G2 ([14a], Lemma 7.1 (4) (d)).

**Main results.** Theorem A (rows 3 to 6): W ⊆ W^eq ⊆ Ŵ^cl ⊆ Ŵ, with Ŵ^cl = Ŵ at level d for every W if and only if d < n. Theorem B (rows 17 to 20): at level d, W = Ŵ^cl for every W if and only if EI_d holds and W = W^eq for every W. Theorem C (rows 23 to 25): a Ramsey age, EI_d and a unary coding set give W = Ŵ^cl at level d. Theorem D (rows 13, 14): essential algebraicity breaks Ŵ at every level d ≥ n, and Ŵ^cl repairs the subspaces that show this.

---

## 2. Judgement on the points that the checks raise

The two checks find no false claim in Section 0 of either report. There is no disagreement between an author and a referee on the truth of a claim. The checks require changes of wording, credit and justification, one correction of a statement outside a table in each report, and one addition. I verified each of them as follows.

**[14a-c] E1 (fixed level).** Correct. [12c], Theorem 5.3 (2), assumes only a Ramsey age and a unary coding set, and it gives W = W^eq at every level. [14a], Proposition 5.4, assumes only EI_d, and it gives W^eq = Ŵ^cl at level d. So the three hypotheses give W = Ŵ^cl at level d. The open question of [12c], Section 7, problem 3, is a different one: there the unary coding set is weakened to (UC1) up to level d.

**[14a-c] E2 (computation C1).** Correct. The program `acl14a_h9_grid.rs` compares W with the space {u − φ_*(u)} of [14a], Theorem 4.1 (1), and it does not compute Ŵ^cl. Part (3) of Theorem 4.1 is tested by `check14a_closed.rs` of [14a-c], which computes Ŵ^cl from Definition 1.2. I reran a small instance (Section 4).

**[14a-c] E3 (credit).** Correct. [09], Proposition 4.1 and Section 0.2, rows 2, 6 and 7a, prove least supports for every length for the four structures (I read these places).

**[14a-c] E4 (Remark 6.6).** Correct. [09], Proposition 4.1, states: "A_1, A_2 and A_3 have (LS) up to every length." With [14a], Lemma 7.1 (3), A_1[k] has EI, and its closure dcl(X) = π(X) × [k] is unary; so Lemma 6.1 gives a unary coding set. Its age is not a Ramsey class, and [14a], Proposition 7.4, gives W ≠ Ŵ^cl = W^eq at d = 2.

**[14a-c] A1 (levels below n).** Correct. *Proof.* Let d < n and a ∈ binom(A, d). Then dcl(a) = a ∪ K. Let B ⊆ a ∪ K. Since G fixes K, G_B = G_{B \ K}, and dcl(B) = (B \ K) ∪ K because |B \ K| ≤ d < n. So the closed subsets of dcl(a) are the sets (a ∘ ι) ∪ K. Hence every G-map from an orbit of length d to a closed orbit has the form a ↦ (a ∘ ι) ∪ K. The first paragraph of the proof of [14a], Proposition 2.5, applies to these maps without change. It shows that each condition of Ŵ^cl is a condition of Ŵ, so Ŵ ⊆ Ŵ^cl. Proposition 2.4 gives Ŵ^cl ⊆ Ŵ. With [14a], Corollary 4.3, Ŵ^cl = Ŵ for every W at level d if and only if d < n. ∎ The data agree: in G2 and in the tree (n = 2), [14b] finds Ŵ^cl = Ŵ on every instance at d = 1; in Grid3 (n = 1), it finds Ŵ^cl ≠ Ŵ at d = 1.

**[14a-c] N1.** Correct (two points of wording).

**[14a], Theorem 5.6 (new; the converse in Theorem B).** I re-derived the five steps. Step 1 lifts a class without a code from length m ≤ d to length d. Step 3 uses that a G-map from O is determined by its value at a, a tuple inside the finite set dcl(a); so the set 𝒜 of the G-maps that are constant on the classes is finite, and a missing code gives a_2 ≁ a_1 with p(a_2) = p(a_1) for every p ∈ 𝒜. Step 4 uses Neumann's lemma: if a class [c] cannot avoid b under the finitely many other G-maps, then one of them has a finite orbit under G_{[c]}, so G_{[c]} fixes its value (the order), and the map is constant on the classes. Step 5 writes the coefficient of a_1 − a_2 as ξ_{a_1} − ξ_{a_2} with ξ_c the coefficient of c − c' ∈ W. Each step is correct.

**[14b-c] E1' (row `ce` of the table of [14b], §2.3).** Correct: CE has the unary coding set "points ∪ classes" ([12c], Corollary 6.3), but no unary coding set of points (no least supports).

**[14b-c] E2' (claim 16 of [14b]).** Correct. In (H9), g is an automorphism, so it preserves the order by definition. The vectors "on the other side" are not instances of (H9). My rerun of `h9` (Section 4) shows the two cases with v ∉ Ŵ in G2; both are the non-instances that [14b-c], §2.4, names.

**[14b-c] E3' and E4'.** Correct ((H9) as stated is false, row 15; a flag of the tree is coded by a 2-set, not by an element).

**[14b-c] R1 (homogeneity of the tree).** I read Lemma 3.1 of [14b-c]. Steps 1 to 3 show that the relations on X determine the meet-closure of X with the tree order, the sides and the order. Step 4 adds one leaf on each empty side. Step 5 applies the homogeneity of A_C to the leaves. The argument is complete. So T is homogeneous, its group is Aut(A_C), and its age is a Ramsey class ([KPT], Theorem 4.8). Hence the computations on T that use the criterion of Evans are exact.

---

## 3. Repairs (applied in this file, not in the reports)

The table of Section 0 states every claim in its repaired form. The repaired texts are those of the checks, with the following content.

1. **[14a], §8.4 (2) (E1).** Replace the item by: "A Ramsey age, EI_d and a unary coding set give W = Ŵ^cl at level d. Under no algebraicity, a Ramsey age, least supports up to length d and a unary coding set give W = Ŵ at level d. Open: the same with a unary coding set only up to level d ([12c], Section 7, problem 3), and the case of `conj:ramsey` with no unary coding set. Least supports up to length d are necessary (Corollary 5.7 (3))." Add after [14a], Theorem 6.2: "At a fixed level d, EI_d suffices in place of EI."
2. **[14a], Example 4.6, §9 C1, row 33 (E2).** C1 confirms that W ∩ V_S is the space of Theorem 4.1 (1) and that W ≠ Ŵ. It does not compute Ŵ^cl. Theorem 4.1 (3) is confirmed by [14a-c], §4 (a).
3. **[14a], Corollary 5.8, §10 item 8, row 20 (E3).** Corollary 5.8 is a second proof. The first proof is [09], Section 0.2, rows 2, 6, 7a.
4. **[14a], Remark 6.6, §10 item 6 (E4).** Replace the sentence by: "The Ramsey property cannot be dropped from Theorem 6.2. A_1 has least supports for every length ([09], Proposition 4.1). So A_1[k] has EI, a unary coding set and algebraicity; its age is not a Ramsey class, and W ≠ Ŵ^cl for some W at d = 2 (Proposition 7.4)."
5. **[14a], §8.4 (1) and Remark 4.4 (d) (A1).** Replace §8.4 (1) by the statement and proof of A1 in Section 2. Add to Remark 4.4 (d): "For d < n, Ŵ^cl = Ŵ for every W."
6. **[14a], §10 item 4 and Example 3.2 (N1).** "Q × F" becomes "Q[k]". The last sentence of Example 3.2 becomes: "By Proposition 2.3, the G-maps from O to closed orbits correspond to the closed subsets of dcl(a)."
7. **[14b], §2.3, row `ce` (E1').** "Unary coding set: yes, points ∪ classes ([12c], Corollary 6.3); none made of points ([11a], Proposition 4.7; [12c], Proposition 6.1)."
8. **[14b], claim 16 and §3.6 (E2', E3').** Every tested instance has the form of (H9). The G2 vectors "on the other side" are not instances, and for them v ∉ Ŵ. y and y' never lie in one orbit ([14a], Lemma 1.5 (3)). "As (H9) claims" becomes "as (H9) predicts for these configurations (Y ≠ ∅)"; (H9) as stated is false (row 15).
9. **[14b], §3.5 (E4').** "The nodes are now elements of T, while each flag (x, n) is coded by the 2-set {x, n}."
10. **[14b], claims 13, 14, §2.3 (f), §3.5, §4, §6 item 3 (R1).** The homogeneity of T is Lemma 3.1 of [14b-c]. The conditions "up to the homogeneity argument" are removed, and item 3 of §6 of [14b] is deleted.

---

## 4. Computations of the judge

All commands were run in `experiments/local-coefficients` with the binaries that the reports and the checks built. Logs: `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/14-judge/`.

1. `RAYON_NUM_THREADS=2 timeout 900 ./target/release/examples/check14a_closed 4 3 2 3` (6 s). Over F_2 and F_3, test sets with at most 4 points (d ≤ 2) and at most 3 points (d = 3):

   ```text
   | T3 rows d=1 | F_2 | 4 | 225 | 4 | 221 | 0 | 0 | 221 | 0 | 0 |
   | T2 kernel κ d=2 | F_2 | 4 | 224 | 224 | 0 | 0 | 0 | 115 | 115 | 115 |
   |   d=2 config y = [(0, 0), (1, 1)], y' = [(0, 0), (0, 1)] | F_2 | 4 | 224 | 224 | 0 | 0 | 0 | 116 | 116 | 116 |
   | T1 Thm 4.1 d=2 (10 configs; 10 with W ≠ Ŵ on some S) | F_2 | 4 | 2240 | 2240 | 0 | 0 | 0 | 1350 | 928 | 1350 |
   | T1 Thm 4.1 d=3 (650 configs; 0 with W ≠ Ŵ on some S) | F_2 | 3 | 15600 | 15600 | 0 | 0 | 0 | 0 | 0 | 0 |
   ```

   (columns: test, field, max |S|, sets, W = Ŵ^cl, W ≠ Ŵ^cl, W ⊄ Ŵ^cl, chain fails, W ≠ Ŵ, Ŵ^cl ≠ Ŵ^var, Ŵ^cl ≠ Ŵ; F_3 gives the same counts). This reproduces the count 116 of [14a], C1, for the configuration of Example 4.6, and W = Ŵ^cl for every configuration of Theorem 4.1. At d = 3, sets with 3 points are too small to show W ≠ Ŵ; [14a-c] uses 4 points.
2. `RAYON_NUM_THREADS=2 timeout 600 ./target/release/examples/acl14b_closed h9` (0.3 s). The output is the table of [14b], §3.6: in every instance v ∉ W and v ∉ Ŵ^cl. In G2 the two lines with v ∉ Ŵ are "y_i = z, columns (1, 0, 2)" and "y_i = y, columns (0, 2, 1)", the two non-instances of [14b-c], §2.4.
3. `RAYON_NUM_THREADS=2 timeout 600 ./target/release/examples/acl14b_closed rowsum` (7 s). Over F_2 and F_3: 225 instances, W < Ŵ^cl in 221, W < W^eq in 0, and "dim W ∩ V_S = |S| − #rows(S) and dim Ŵ^cl ∩ V_S = dim Ŵ ∩ V_S = |S| − 1 for all 225 structures S with 1 to 4 points: true". This is (H7), row 30.
4. `RAYON_NUM_THREADS=2 timeout 600 ./target/release/examples/acl14b_closed sorts tree 1`: "tree, d = 1: 2 orbits of d-sets, 4 sorts, 4 real". This agrees with row 36.

---

## 5. What remains OPEN

1. **Problem 8.1 of [14a].** Let the age of A be a Ramsey class, and let A have EI. Is W = Ŵ^cl for every d, F and W? By row 20, this is the conjecture "W = W^eq for every Ramsey structure" ([11], Conjecture 5.1) restricted to structures with EI. It is open only without a unary coding set.
2. **The tree T.** Does T have EI for all lengths, that is, is every open subgroup of Aut(A_C) the pointwise stabiliser of a finite set of leaves and nodes? EI_2 is COMPUTED (row 36). If T has EI, it lies in the open class of item 1. Level 3 of T is not tested. **Settled later (`18-crel.md`):** T has EI for all lengths, and W = Ŵ^cl for every d, F and W ⊆ Lin_F binom(T, d). So T is not a counterexample to item 1.
3. **One level at a time without a unary coding set.** Do a Ramsey age, EI_d and a unary coding set "up to level d" give W = Ŵ^cl at level d ([12c], Section 7, problem 3)?
4. **Without EI**, closed tuples do not suffice (Theorem B). The remaining question there is whether W = W^eq for a Ramsey age ([11], Conjecture 5.1); it is decided when a unary coding set exists ([12c], Theorem 5.3).

---

## 6. Next steps

1. **For the note.** Add the closed local closure as a definition for structures with algebraicity, with Theorems A to D: the chain W ⊆ W^eq ⊆ Ŵ^cl ⊆ Ŵ, the example `paired`, the criterion "W = Ŵ^cl at level d for every W ⟺ EI_d and W = W^eq", and Theorem C, which contains `cor:ramsey-main`. Extend `rmk:criterion` with [14a], Corollary 5.7 (3) (least supports up to length d are necessary at every d), and answer `rmk:four-structures` (4) with [09] (and [14a], Corollary 5.8, as a second proof).
2. **EI for the tree.** Try to prove EI for T with the method of "Fact F" ([12c], proof of Proposition 6.2) for Aut(A_C), or find an imaginary at level 3 without a code (a non-real sort). The program `acl14b_closed.rs` decides the realness of sorts; level 3 needs a faster enumeration of the pair types.
3. **Test Problem 8.1 on T at d = 3** with random generators, if EI_3 holds.
4. **Search for other Ramsey structures with EI and no unary coding set**, for example blow-ups C_d[Q] of the C-relation with their nodes, and decide their EI at levels 1 and 2 with `acl14b_closed.rs`.
