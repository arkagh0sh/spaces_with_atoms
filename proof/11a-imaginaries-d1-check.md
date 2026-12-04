# Check of `proof/11a-imaginaries-d1.md`

This file is a referee check of the report `proof/11a-imaginaries-d1.md` ("the report"), Task F of the work on imaginaries. I assumed that each claim with status PROVED has an error, and I looked for it. I checked every proof line by line against `experiment.tex` ("the note") and the working definitions of the task. I checked every cited statement in the source. I recomputed every example by hand, I ran the program of the report again, and I wrote one independent Rust program.

References are as in the report: [KPT] = `scratchpad/dl/kpt/kpt.txt`, [BPT] = `scratchpad/dl/bpt/bpt.txt` (arXiv:1012.2381v4), [Ev] = `scratchpad/dl/evans/evans.txt`, [BKL] = `scratchpad/dl/bkl/bkl.txt`, [09] = `proof/09-least-supports.md`. Numbers such as "Lemma 2.5" refer to the report.

**Status of this file.** First full draft. The independent computation of Section 8.2 is in progress.

---

## 0. Result

**Verdict.** I found no error in the main results. Theorem 3.3 (d = 1: (D1) and (D2) imply W = W^eq), Corollary 3.11, the reduction of Section 5 (Proposition 5.2 and Corollary 5.3), the counterexample (Q, E, <) with 3 ≤ n < ω (Proposition 4.4), and the Ramsey example (Q^2, E, <_ℓ) (Proposition 4.7) are correct. All cited statements are at the places given. The tables of Section 7 reproduce exactly.

I found two small errors and one small gap. None of them affects a main result.

- **E1 (Proposition 4.3, statement and one sentence of the proof).** The first sentence says that the non-zero equivariant subspaces are the sets σ^(-1)(U) with U ≠ 0. This misses Cog = ker σ = σ^(-1)(0), which is non-zero. The proof says "σ(W) is a non-zero subspace", which is false for W = Cog. The final list of subspaces in the proposition is correct. Repair: let U range over all permutation-invariant subspaces, including 0.
- **E2 (sentence after Lemma 2.3).** "For Y = ∅, (AD) says that every finite imaginary orbit has one element. This is the content of (O3) that is used below." Lemma 2.5 uses (AD) for sets Y with one element, not for Y = ∅. Repair: replace "Y = ∅" by "one-element sets Y" in the second sentence.
- **G1 (remark after Lemma 1.10).** The claim "without no algebraicity, (2) can fail" is not shown: the remark gives no structure where BLin^eq_E(Q) ≠ {0} and some ~_j is equality. The claim is true. Example: in `paired`, the orbit Q of the pairs ((q, 0), (q, 1)) has BLin_F(Q) = {0} and BLin^eq_F(Q) = {v : Σ v = 0} ≠ {0} (Section 2.4 below).

The status OPEN of the question "Ramsey and no algebraicity imply W = W^eq for d = 1" is honest: Corollary 5.3 reduces it to the general imaginary question, which contains a case of `conj:ramsey` that `rmk:ramsey-main` (1) lists as open.

**Global checks (Section 9).** The proof of Theorem 3.3 does not prove anything known to be false. For (Q, E, <) with 3 ≤ n < ω, condition (D2) fails, and the proof stops at Lemma 3.7 (1): the sort of classes has no twin pairs. For n = 2, condition (D1) fails. For the blow-ups of the non-Ramsey counterexamples A_1, …, A_4 at level 2 (they give counterexamples to W = W^eq for d = 1 by Proposition 5.2 (6)), condition (D2) fails by the argument of Example 5.5. So no known counterexample satisfies the hypotheses of Theorem 3.3.

### Verdicts

| # | claim of the report | status in report | verdict |
|---|---|---|---|
| 1 | Definitions 1.2, 1.4, 1.9 (imaginary orbits, J_d(I), v\|^eq_I, E^eq_I, W^eq, BLin^eq) | definitions | consistent with the working definitions and the note |
| 2 | Lemma 1.6 (linearity, W ⊆ W^eq, (W^eq)^eq = W^eq) | PROVED | correct |
| 3 | Lemma 1.7 (the data are finite) | PROVED | correct |
| 4 | Prop. 1.8 (1): W ⊆ W^eq ⊆ Ŵ | PROVED | correct |
| 5 | Prop. 1.8 (2): J_d(Q) = I_d(Q) under no algebraicity | PROVED | correct |
| 6 | Prop. 1.8 (3): W^eq = Ŵ under no algebraicity and least supports up to length d | PROVED | correct |
| 7 | Lemma 1.10 (BLin^eq ⊆ BLin under no algebraicity; equality for coordinate equivalences) | PROVED | correct; the remark after it has gap G1 (repaired here) |
| 8 | Lemma 2.1 (O1): Cog_E(Q) ⊆ BLin^eq_E(Q) | PROVED | correct |
| 9 | Lemma 2.2 (O2): m = 1, no algebraicity: Cog_E(Q) = BLin^eq_E(Q) = ker σ_{≈_Q} | PROVED | correct |
| 10 | Lemma 2.3 (O3): Ramsey implies (AD) | PROVED | correct (citations checked); the sentence after it has error E2 |
| 11 | Lemma 2.4 (open subgroup contained in a conjugate) | PROVED | correct |
| 12 | Lemma 2.5 ((AD) for one-element sets implies (D1); uniqueness of G-isomorphisms) | PROVED | correct |
| 13 | Lemma 2.6 (G-maps X → X are bijective) | PROVED | correct |
| 14 | Lemma 3.4 (types, the order ≻, the list) | PROVED | correct |
| 15 | Lemma 3.7 (twin pairs exist under (D2)) | PROVED | correct |
| 16 | Lemma 3.8 (the main step on a sort) | PROVED | correct |
| 17 | Lemma 3.9 (balanced coefficients) | PROVED | correct |
| 18 | Lemma 3.10 (lifting) | PROVED | correct |
| 19 | Theorem 3.3 ((D1) and (D2) imply W = W^eq for d = 1) | PROVED | correct |
| 20 | Corollary 3.11 (Ramsey and (D2) imply W = W^eq for d = 1) | PROVED | correct |
| 21 | Remark 3.12 (c): `paired` satisfies (D1) and (D2) | (remark) | correct; also tested in Section 8.2 |
| 22 | Remark 3.13 ((MS^eq) on real orbits does not imply W = W^eq) | PROVED | correct |
| 23 | Lemma 4.2 ((Q, E, <): back and forth; invariant relations) | PROVED | correct |
| 24 | Prop. 4.3 (equivariant subspaces of Lin_F A for (Q, E, <)) | PROVED | correct after repair (error E1) |
| 25 | Prop. 4.4 (imaginary closures for (Q, E, <); W_T ≠ W_T^eq for 3 ≤ n < ω; (D1), (D2)) | PROVED | correct; counterexample recomputed |
| 26 | Prop. 4.7 ((Q^2, E, <_ℓ): Ramsey, no least supports, (D1), (D2), W = W^eq ≠ Ŵ) | PROVED, Ramsey CITED | correct; citation checked |
| 27 | Example 4.8 (two nested convex equivalence relations) | PROVED | correct |
| 28 | Prop. 5.2 (blow-ups B_d[Q]) | PROVED | correct |
| 29 | Corollary 5.3 (the case d = 1 under Ramsey and no algebraicity is equivalent to the general case) | PROVED | correct |
| 30 | Remark 5.4 and question F(3) | OPEN | the status is honest |
| 31 | Example 5.5 (Ramsey does not imply (D2); W = W^eq for Ord_2[Q]) | PROVED, one step CITED | correct; citation checked |
| 32 | Remark 6.1 (consistency with `cor:degree-one`) | (remark) | correct |
| 33 | Section 7 (finite instances) | COMPUTED | reproduced exactly; code reviewed |

---

(Sections 1 to 9 follow.)
