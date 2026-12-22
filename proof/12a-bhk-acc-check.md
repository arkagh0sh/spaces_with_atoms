# 12a-check. Check of `12a-bhk-acc.md` (ACC)

> **Note (2026-12-22).** This is §2 of the round-2 check `round2/V3-acc-compute-chains-check.md`, without changes. The other sections check reports that are only in the archive. **Verdict: Theorem 3.3 is CONFIRMED.** Short names in brackets such as [G] or [fpmix]: see `12-bhk.md` §7. Paths that start with `proof/12-bhk/`, `round1/`, ..., `round5/` or `code/` are paths in the archive `proof/12-bhk-archive.tar.gz`. Paths in a session scratchpad no longer exist.

## 2. accN (ACC for every d)

### 2.1 Claim-by-claim

**C1 (factorisation; |Aut(T_S)|; standard = lex-preserving). CONFIRMED.**
- Lemma 2.2: an embedding preserves R. R compares red and blue splits. So there is one common level map v, and it is strictly increasing.
- Lemma 2.4(a): for red x ≠ x' with split s, every position below v(s) agrees. Marks agree by condition 1. A free position p < v(s) agrees by condition 2, because every level t with v(t) < p is below s. At v(s) the words differ. So the split maps to v(s). Blue is the mirror.
- Lemma 2.4(b): composition works. Both cases (q = v_2(p) with p free, and q free for e_2) reduce to x ∩ {s : v(s) < q}.
- Lemma 2.5: a(w)(s) = e(w)(v(s)) defines a split-preserving bijection of T_S. e ∘ a^{-1} is standard: two red words that agree on {t : v(t) < p} have their split t_0 with v(t_0) > p. Uniqueness holds.
- The order: one bit ε(s, π) for each node. There are Σ_s 2^{#below s} = 2^{|S|} − 1 nodes in each colour.
- The converse of Lemma 2.4(d) is correct: x and x Δ {s} have split s, so a(x)(s) = x(s).
- Brute force (accN check 1, rerun) and my independent count (Part A, up to (2,4)) agree.

**C2 (codes embed |C'_k| in the subword order). CONFIRMED.**
- In Lemma 2.7(c) "if", the map P(π) = f(π) ∩ [i] is injective. The bits of f(x) below i depend only on x ∩ [j], by conditions 1 and 2 for f. The blue map σ ↦ f(σ) ∩ ([n] ∖ [i]) is the mirror.
- Each mark occurs once in each code. So the level map of f' is u ∘ v, and h is well defined and standard.
- The criterion is an equivalence. So the code map is an order embedding into Σ_k*, and Higman's lemma ([SS] Thm 2.5) applies.
- Independent test (Part B): 0 mismatches in 3 072 + 1 024 + 393 216 + 348 160 pairs.

**C3 (the key order is admissible). CONFIRMED.**
- The Claim holds. The red letter of h∘f at a free q reads only r_f(0..i−1). The blue letter reads b_f(i..n−1) and the marks.
- Case 1 (the red parts differ first at p_0): every position q < u(p_0) agrees. Case 2 is the mirror, read from the top.
- [SS] (§4.3, the sentence before Prop. 4.3.4) asks only for compatibility for f, f' in the same Hom(x, y), and this is what the proof gives. Ordering first by target size makes it a well-order of type ω.
- Independent test: 0 violations, for example in 220 032 (1,3,4) and 91 008 (2,3,4) comparisons. The naive order fails (40 048 and 17 896 violations).

**C4 (generation in degree ≤ d − 1). CONFIRMED.**
- The bound uses the tree property: a new word adds at most one split. In fact, if both colours occur, |Λ(t)| ≤ d − 2.
- The construction is well defined. Two red entries with the same trace on Λ ∩ (−∞, p) have their split in Λ above p. So they agree at p.

**C5 (C_T is quasi-Gröbner). CONFIRMED.**
- C' is directed (Lemma 2.4(c)). So [SS] Prop. 4.3.4 applies.
- By homogeneity ([BHK] §5), the morphisms of C_T are exactly the embeddings. Ψ is essentially surjective by reindexings.
- Property (F) ([SS] Def. 3.2.1) holds with the |Aut(T_n)| morphisms f_a = a ∘ α, by Lemma 2.5.

**C6 (ACC). CONFIRMED.**
- In Theorem 3.1, Φ(U) is a subfunctor of M_d. Φ is injective and preserves inclusion, because U = ∪_P Φ(U)(P).
- [SS] Thm 4.3.2 gives noetherianity of the finitely generated M_d, for k left-noetherian.

**C7 ([YBK] ascending chain property; reducts; images). CONFIRMED.**
- [YBK] Thm 4.4 (lines 364–398) needs an oligomorphic structure and condition (c). T is ω-categorical.
- (c): an H-submodule is a G-submodule.
- (d): the preimage map is injective and preserves inclusion, because π_* is onto. Lin(O) is a direct summand.

**C8 (every submodule is finitely generated; gen → ∞ along a strictly descending chain). CONFIRMED.**
- Proof of (f): fix N. Then W_i ∩ Lin(T_N^d) is eventually constant. Two indices i, i' beyond that point with gen ≤ N give W_i = k[G]V_i = W_{i'}. So at most one such index exists.

**C9 (nice enumeration; second proof). CONFIRMED.**
- Lemma 4.2: standard maps preserve keys. Red columns agree below v(p_0) by condition 2. Blue is the mirror.
- Lemma 4.3 "if": two red entries with the same trace below p have a split s_0 with v(s_0) > p. All splits of t' lie in v(S_n), because v hits every flagged position. So t'_i and t'_l first differ at v(s_0) > p.
- Theorem 4.4: there are at most d special positions, and a finite type. Higman's lemma applies blockwise. For u ≺ w_i of a lower stage, no entry of e(u) contains the new marker. For the same stage, Lemma 4.2 applies.
- [E] Def. 2.2 (E-acc line 66) is exactly the property proved. So E-acc Statement 2.5 holds. I did not rerun `check_nice.py`. The hand proof is complete.

**C10 (AZ-enumeration). UNCLEAR (status OPEN is correct).** Nothing in the three reports bears on it. It is no longer needed for ACC.

**C11 (G-submodules are not graded by N-orbits). CONFIRMED.** On X^(2) the N-orbits are the split classes O_j. ⊕_j I(O_j) is the kernel of Lin(X^(2)) → Lin(Q), and this kernel is strictly smaller than I(X^(2)).

**C12 (submodules ↔ saturated subfunctors; FL ⟺ DCC). CONFIRMED.**
- In the converse direction, U = ∪ N(P) is G-stable, because every g|_P is a morphism. Saturation for the inclusion P ⊆ P'' gives Φ(U) = N.
- The torsion class is closed under extensions, as shown. The remark on the Serre quotient is standard, because M_d is torsion-free (all M_d(f) are injective).

**C13 (vector atoms: quasi-Gröbner + finitely generated M_d, but no FL). CONFIRMED.** [SS] Thm 8.3.1 (VI_R quasi-Gröbner, R finite) and [YBK] lines 135–138 (Lin of the bit-vector atoms over F_2 has infinite length) say exactly this.

**C14 (FL for d ≥ 3). UNCLEAR (status OPEN is correct).** Remark 6.3 is consistent with chain3 and compute3.

### 2.2 Remarks on accN

- §5.4 ("Gröbner, not Ramsey") is a remark. Its precise content is Lemma 2.4(d): C' is the category of full pieces with their two lexicographic orders. The extra sentence "every convex order of a finite substructure is the restriction of the lexicographic orders after a suitable element of N" is not proved in detail, but nothing depends on it.
- The ACC proof never uses round-1 claims beyond homogeneity. So it does not inherit any round-1 gap.
