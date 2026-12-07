# 15b. EPPA over the rationals, reading (R2): structures without order, refined local coefficients

Status of this file: run 1, complete (Sections 0 to 6). Nobody has checked this file.

**Question.** The user asks (Q1): "If we replace Ramsey with EPPA, does a similar proof structure work?", and adds: "Actually I was thinking about rationals only for EPPA." So the field is F = Q (characteristic 0). This file treats reading (R2) of [13a], Section 1.3: A is a countable homogeneous relational structure with finitely many relations, Age(A) has EPPA, A has no linear order (an infinite structure with a linear order in a finite language never has an EPPA age, [13a], Corollary 1.2), W ⊆ Lin_F binom(A, d) is Aut(A)-equivariant, and the local closure is the refined closure Ŵ^r of [13a], Definition 5.2 (local coefficients at enumerated subsets). The coarse closure is false already for the random graph ([13a], Proposition 5.1; [13d], D4, COMPUTED there), so we do not treat it.

**Short answer.** Over Q the proof structure of Chapter 4 works in reading (R2) with one remaining hypothesis: twin rules. Precisely (Theorem 4.1): if Age(A) has EPPA, A has no algebraicity and least supports, and twin rules exist for every z over every finite S with |S| ≤ d − 2, then W = Ŵ^r for every equivariant W ⊆ Lin_Q binom(A, d). For d ≤ 1 neither EPPA nor twin rules are needed. I checked [13a], Propositions 5.8 and 5.10, Theorem 5.11 and Corollary 5.12 step by step, and I found no mathematical error, only small gaps (Section 1.11). Whether EPPA, no algebraicity and least supports imply twin rules ([13a], C36) is still OPEN. I show that no algebraicity and least supports alone do not imply twin rules: the generic "relative orientation" structure A_Q has no algebraicity and least supports, but no twin rule over ∅ (Proposition 2.6); its age does not have EPPA (Proposition 2.7). A second structure, A_P ("relative pointing"), has no algebraicity, least supports and no twin rule over ∅; whether its age has EPPA is OPEN (Proposition 2.8). So a proof of C36 must use EPPA, and A_P is a test case. Averages do not replace the fixed point of `lem:twin-rule-exists`: under no algebraicity and least supports, a finitely supported invariant average exists only if a twin rule exists (Proposition 3.2), and the proof of `lem:twin-rule-cogs` needs exact invariance of the chosen orbit, not invariance of a distribution (Section 3.3). The method of Step 2 needs less than a twin rule: a "lifting property" (LP) suffices (Lemma 3.4), and it is strictly weaker (A_Q and A_P have (LP_1) over ∅); but (LP) is again a coherent choice and can fail (Example 3.1). So if K_P has EPPA, then W = Ŵ^r holds for A_P and d = 2 over Q.

**References.**
- The note: `experiment.tex`, Chapters 3 and 4.
- [13a] `proof/13a-eppa-method.md` (draft). Its check `proof/13a-eppa-method-check.md` (finished while I wrote this file) finds no wrong claim; for Section 5 it confirms C41 to C49 (verdicts "correct"), independently of Section 1 below. [15a] `proof/15a-eppa-rationals-ordered.md` (the sibling report on reading (R1) over Q; draft, not checked). [13b] `proof/13b-eppa-counterexamples.md` (draft; the check `proof/13b-eppa-counterexamples-check.md` verifies its Theorem 3.4 (EPPA for Γ-two-graphs) and Proposition 3.5, see its verdicts C2, C3). [13c] `proof/13c-eppa-ramsey-literature.md`, [13d] `proof/13d-eppa-computations.md` (drafts, not checked).
- [09] `proof/09-least-supports.md`, Lemmas 1.2, 1.3, 1.7 (checked: `proof/09-check-judgement.md`, Section 0.2). [09] states (Setting 1.1) that its Sections 1 and 2 do not use a linear order; I reread the proofs of Lemmas 1.2, 1.3 and 1.7 and they do not use one.
- [HK26] J. Hubička, M. Konečný, Twenty years of Nešetřil's classification programme of Ramsey classes, arXiv:2501.17293v5, Section 7.1 (`scratchpad/dl/13c-hk26/hk26.txt`, lines 2076 to 2340).
- [HKN-E] J. Hubička, M. Konečný, J. Nešetřil, All those EPPA classes, arXiv:1902.03855v4 (`scratchpad/dl/13c-hkn-eppa/hkn-eppa.txt`), Section 12 (list of applications, lines 2449 to 2800).
- [BHK] S. Brenner, J. Hubička, M. Konečný, EPPA for reducts of the random graph, arXiv:2610.39760v1 (`scratchpad/dl/reducts-rg/rrg.txt`), Theorem 1.1 (line 57), Section 5 (lines 398 to 540).
- All paths `scratchpad/...` are relative to `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/`.

**Status words.** PROVED: complete argument in this file. CITED: exact place in a source or report that I read; I say whether the report is checked. COMPUTED: exact command and output in Section 5. FALSE: refuted, with a counterexample. OPEN: not known to me.

**Notation.** G = Aut(A). For a finite set X, G_X = Aut(A/X) is the pointwise stabiliser. NA = no algebraicity (`defn:no-algebraicity`), LS = least supports for every length (`defn:least-supports`). Both definitions do not use an order. "Twin rule" is `defn:twin-rule`; it does not use an order. For a tuple a, set(a) is the set of its entries. Inj_m is the set of injective m-tuples of A.

---

## 0. Claims

| id | claim | status | place |
|---|---|---|---|
| B1 | Chapter 3 and the parts of Chapter 4 that do not use extreme amenability hold for orbits of injective tuples, with all injections as positions | PROVED (independent re-derivation of [13a], Lemma 5.4) | Lemma 1.1 |
| B2 | relabelling identity v\|_(Q∘σ)(b∘σ) = R_σ(v\|_Q(b)) | PROVED | Lemma 1.2 |
| B3 | extraction for injective tuples ([13a], Lemma 5.5) | PROVED | Lemma 1.3 |
| B4 | lifting with symmetrised cogs ([13a], Lemma 5.6) | PROVED | Lemma 1.4 |
| B5 | symmetric balanced vectors are sums of symmetrised cogs if \|Σ_Q\| ≠ 0 in F ([13a], Lemma 5.7) | PROVED | Lemma 1.5 |
| B6 | [13a], Proposition 5.8 (reconstruction for injective tuples) is correct | PROVED | Proposition 1.6 |
| B7 | [13a], Proposition 5.10 (from injective tuples to sets with refined coefficients) is correct; the multiplicities are orders of pointwise stabilisers in Aut(A\|a) | PROVED | Proposition 1.7 |
| B8 | Step 4 under EPPA in characteristic 0 ([13a], Lemma 2.2, Lemma 3.2, Corollary 3.4) is correct; compactness is not needed, a finitely generated group with finite orbits suffices | PROVED | Lemmas 1.8, 1.9 |
| B9 | [13a], Theorem 5.11 is correct; NA is implied when twin rules exist for all S and z; twin rules are needed only over sets S with \|S\| ≤ d − 2 when the theorem is used up to length d | PROVED | Theorem 1.10 |
| B10 | [13a], Corollary 5.12 is correct (characteristic 0, so F = Q) | PROVED | Corollary 1.11 |
| B11 | gaps in [13a], Section 5: none mathematical; five presentation gaps, each with a repair | PROVED | Section 1.11 |
| B12 | twin rules for z over S are the G_(S∪{z})-invariant one-point twin extensions | PROVED | Lemma 2.1 |
| B13 | finite criterion: a twin rule exists if and only if every finite D has a G_(S∪{z})-coherent twin structure; so a failure is always witnessed by one finite set | PROVED | Proposition 2.2 |
| B14 | under EPPA: a twin rule exists if and only if every finite group H_n of a dense chain and every finite H_n-invariant set C carry an H_n-invariant twin structure | PROVED | Proposition 2.3 |
| B15 | under NA and LS, G_X has no proper open subgroup of finite index | PROVED | Lemma 2.4 |
| B16 | every known EPPA class in a finite relational language whose limit has NA and LS has twin rules (free twins, or binary) | PROVED for each listed class; EPPA of the classes CITED | Section 2.2, Table 2.5 |
| B17 | the generic relative-orientation structure A_Q has NA and LS, has no twin rule over ∅, and has twin rules over every non-empty S | PROVED; obstruction COMPUTED | Proposition 2.6 |
| B18 | Age(A_Q) does not have EPPA (automorphisms of members with at least 4 points have odd order) | PROVED; COMPUTED for 4 and 5 points | Proposition 2.7 |
| B19 | NA and LS do not imply twin rules | PROVED (by B17) | Corollary 2.6' |
| B20 | the generic relative-pointing structure A_P has NA and LS, has no twin rule over ∅, has twin rules over every non-empty S | PROVED; obstruction COMPUTED | Proposition 2.8 |
| B21 | Age(A_P) has EPPA | OPEN (a positive answer refutes [13a], C36) | Proposition 2.8, Remark 2.9 |
| B22 | [13a], C36: EPPA, NA, LS and finitely many relations imply twin rules | OPEN; any proof must use EPPA (B19) | Section 2.5 |
| B23 | under NA and LS: if G_(S∪{z}) has a finite orbit on the space L(S, z) (for example, a finitely supported invariant probability measure), then a twin rule exists; so rational averages over finite orbits give nothing beyond twin rules | PROVED | Proposition 3.2 |
| B24 | an invariant measure ν on L(S, z) exists under EPPA; in the averaged proof of `lem:twin-rule-cogs`, the correction step needs π''_j(ω) = ω for every orbit ω in the support, while invariance of ν gives only (π''_j)_*ν_(D_2) = ν_(D_1); and measures μ with (1 − μ)v ∈ Cog form a semigroup, not a group, so `lem:support` does not apply | PROVED (the two points where the averaged proof breaks) | Section 3.3 |
| B25 | the conclusion of Step 2 (a single-atom move in K for every atom) under EPPA, NA, LS in characteristic 0, without twin rules or (LP) | OPEN | Section 3.5 |
| B26 | reading (R2) over Q: EPPA, NA, LS and twin rules over all S with \|S\| ≤ d − 2 give W = Ŵ^r for every equivariant W ⊆ Lin_Q binom(A, d), and W' = Ŵ'^inj for injective tuples | PROVED (EPPA of the examples CITED) | Theorem 4.1 |
| B27 | for d ≤ 1, NA and LS suffice, in every characteristic | PROVED | Theorem 4.1 (2) |
| B28 | examples of Theorem 4.1: pure set, random graph, free amalgamation classes, Forb_h classes, the generic two-graph, the generic Γ-two-graphs (Γ finite abelian), binary EPPA structures with NA and LS | PROVED from CITED EPPA results | Section 4.2 |
| B29 | a necessary condition for the lifted pair (I_z(a), I_(z')(b)) to lie in a duo orbit: b_j has the type of a_j over S ∪ {z, z'} ∪ rest | PROVED | Lemma 3.1 |
| B30 | in A_Q there are three duo pairs of one slice orbit for which no single z' satisfies the condition of B29; so the lifting step is a coherent-choice problem like twin rules | PROVED; COMPUTED | Example 3.1 |
| B31 | the lifting property (LP_k) suffices for Step 2 in place of twin rules, and twin rules imply it | PROVED | Definition 3.3, Lemma 3.4 |
| B32 | (LP) is strictly weaker than twin rules: A_Q and A_P have (LP_1) at (∅, z); A_Q fails (LP_2) at (∅, z) | PROVED | Proposition 3.5 |
| B33 | if K_P has EPPA, then W = Ŵ^r for every equivariant W ⊆ Lin_Q binom(A_P, 2) | PROVED (conditional on the OPEN B21) | Section 3.4 |

---

## 1. Verification of [13a], Propositions 5.8 and 5.10, Theorem 5.11, Corollary 5.12

I re-derived every step without using the arguments of [13a] beyond its statements. The result: the four statements are correct in characteristic 0. Section 1.11 lists the gaps; none affects the statements.

### 1.1 Setting

A is a countable homogeneous relational structure with finitely many relations, G = Aut(A). For a finite set S, an *S-orbit of length m* is a set Q = {π(a) : π ∈ G_S} with a ∈ Inj_m and set(a) ∩ S = ∅. For an injection ι: {1, ..., m'} → {1, ..., m} (any injection, not only increasing ones) and a ∈ Inj_m, a∘ι = (a_ι(1), ..., a_ι(m')). For W ⊆ Lin_F Inj_d, the local coefficients are those of `defn:local-coefficients` with injective tuples and all injections: I_d(Q) is the set of pairs (O, ι) with O a G-orbit in Inj_d, ι an injection, and a∘ι ∈ Q for a ∈ O. Write Ŵ^inj for the local closure. For σ ∈ Sym(m), Q∘σ is an S-orbit, and Σ_Q = {σ : Q∘σ = Q} is a group.

**Remark (Σ_Q).** For a ∈ Q, σ ∈ Σ_Q if and only if some g ∈ G_S maps a to a∘σ. So Σ_Q is the group of permutations of positions that the setwise stabiliser of set(a) in G_S induces. For S = ∅ it is the group Aut(A|set(a)) written on positions (homogeneity).

### 1.2 The transfer to injective tuples

**Lemma 1.1. PROVED.** The statements and proofs of `lem:finitely-many-orbits`, `lem:projections`, `lem:switch`, `lem:duo-orbit-one-pair`, `lem:cogs`, `lem:duo-orbit-exists`, `lem:product-ramsey`, `lem:switches-exist`, `lem:coefficient-spaces`, `lem:local-closure`, `lem:balanced-local`, `lem:slice`, `lem:support`, `lem:twin-rule-pairs`, `lem:twin-rule-cogs` and `lem:generic-slice-replacement` hold for orbits of injective tuples, with the following changes: "increasing" is deleted; in `lem:generic-slice-replacement` the hypothesis "Aut(A/S ∪ {z}) is extremely amenable" is replaced by "there is a twin rule for z over S", and the hypothesis "A has no algebraicity" is deleted.

*Proof.* I read each proof and record every place where the order or increasing tuples enter.
- `lem:finitely-many-orbits`: uses only `thm:homogeneous-oligomorphic` (finitely many relations). No order.
- `defn:balanced`, `lem:projections`: balance is defined with the maps δ_j. If one uses all injections ι: {1..m−1} → {1..m}, one gets the same notion: ι = δ_j∘ι'' with ι'' a bijection of {1..m−1}, and u_(ι'') is a relabelling of u, so v_ι = 0 if and only if v_(δ_j) = 0. For (3): an injection ι with m' < m misses some j, so ι = δ_j∘ι'' with ι'' = δ_j^(−1)∘ι an injection, and (1) gives v_ι = (v_(δ_j))_(ι'') = 0.
- `defn:switch`, `lem:switch`: (sw1) to (sw3) and the proofs use only that the entries of a are distinct.
- `lem:cogs` (1): the 2m entries are distinct by `lem:switch` (2) and injectivity of a. (2), (3): no order.
- `lem:duo-orbit-exists`, `lem:duo-orbit-one-pair`: no order.
- `lem:product-ramsey` uses the order of {1, ..., N}, not of A. `lem:switches-exist`, Step 1, uses "a_k ≠ a_l for l > k" and "the entries of t_f are distinct, since t_f is equivalent to a": true for injective a.
- `lem:coefficient-spaces`, `lem:local-closure`: linear algebra and π(a)∘ι = π(a∘ι). No order.
- `lem:balanced-local`: the computation (v|_Q)_(δ_j) = v_(O, ι∘δ_j) holds for all injections ι, and (O, ι∘δ_j) ∈ I_d(Q∘δ_j).
- `lem:slice` (1): a∘δ_i is injective with entries outside S ∪ {z}; the rest is the same. (3): position bookkeeping only.
- `lem:support`: uses `defn:least-supports` (orbits of tuples in A^m, no order) and `rmk:supports`. No order.
- `lem:twin-rule-pairs`, `lem:twin-rule-cogs`: use (t1) to (t4), `lem:switch` (2), `lem:duo-orbit-one-pair`, `lem:slice`. No order. I checked the set identity π''_j(D_2) = D_1 in part (b): D_2 = (D' ∖ {a_j}) ∪ {a_j} ∪ {b''_k : k ≠ j} and π''_j fixes D' ∖ {a_j} and every b''_k with k ≠ j, and maps a_j to b''_j; so π''_j(D_2) = D'' ∖ {a_j} = D_1. In part (c), g fixes S ∪ {z} ∪ a and maps b'' to b, so D_3 ⊆ g(D'').
- `lem:generic-slice-replacement`: extreme amenability is used only to get a twin rule from `lem:twin-rule-exists`, and NA only there. The rest uses `lem:slice`, `lem:twin-rule-pairs`, `lem:twin-rule-cogs`. ∎

### 1.3 Relabelling

For σ ∈ Sym(m), the map (O, ι) ↦ (O, ι∘σ) is a bijection I_d(Q) → I_d(Q∘σ), since a∘ι∘σ ∈ Q∘σ if and only if a∘ι ∈ Q. Let R_σ: F^(I_d(Q)) → F^(I_d(Q∘σ)) be the induced map, (R_σ x)_(O, ι∘σ) = x_(O, ι). Then R_τ R_σ = R_(στ).

**Lemma 1.2. PROVED.** For every v ∈ Lin_F Inj_d, b ∈ Q and σ ∈ Sym(m): v|_(Q∘σ)(b∘σ) = R_σ(v|_Q(b)). Hence, for an equivariant W: E_(Q∘σ) = R_σ(E_Q); E_Q is R_σ-invariant for σ ∈ Σ_Q; v|_(Q∘σ) = 0 if and only if v|_Q = 0; and the conditions of Ŵ^inj at Q∘σ are equivalent to those at Q.

*Proof.* v_(O, ι∘σ)(b∘σ) = Σ {v(a) : a ∈ O, a∘ι∘σ = b∘σ} = Σ {v(a) : a ∈ O, a∘ι = b} = v_(O, ι)(b), since σ is a bijection. The rest follows, since R_σ is a bijection and E_Q = {w|_Q(c) : w ∈ W} for any fixed c ∈ Q (`lem:local-closure` (2)). ∎

A vector u ∈ F^(I_d(Q)) ⊗ Lin_F Q is *symmetric* if u(c∘σ) = R_σ(u(c)) for all c ∈ Q and σ ∈ Σ_Q. By Lemma 1.2, every v|_Q is symmetric.

### 1.4 Extraction

For tuples x, y of length m with 2m distinct entries, let fcog(x, y) = Σ_K (−1)^|K| · (mixed tuple of (x, y) for K), the *formal cog*. If (x, y) lies in a duo orbit, fcog(x, y) = cog(x, y).

**Lemma 1.3 (extraction). PROVED.** Let Q be an orbit of length m ≥ 1 (S = ∅), a ∈ Q, Q' an orbit of length m' ≤ m, u ∈ F^I ⊗ Lin_F Q', D ⊇ set(a) ∪ atoms(u) finite, b with π_1, ..., π_m a switch of a over D, and P = (1 − π_m)∘...∘(1 − π_1). Then P(u) = Σ {u(a∘σ) · fcog(a∘σ, b∘σ) : σ ∈ Sym(m), a∘σ ∈ Q'}. In particular P(u) = 0 if Q' is not of the form Q∘σ.

*Proof.* The induction in the proof of `lem:extraction` uses only (sw1) to (sw3) and `lem:switch` (2). It gives, for c ∈ Q' with entries in D: P(c) = 0 unless every a_j is an entry of c, and P(c) = Σ_K (−1)^|K| c^K otherwise, where c^K replaces each entry a_j (j ∈ K) by b_j. If all a_j are entries of c and m' ≤ m, then m' = m and c = a∘σ for a unique σ (c is injective). Position i of c holds a_σ(i); it is replaced if and only if σ(i) ∈ K. So c^K is the mixed tuple of (a∘σ, b∘σ) for σ^(−1)(K), and |σ^(−1)(K)| = |K|. Hence P(c) = fcog(a∘σ, b∘σ). Sum over c with the weights u(c). ∎

If b with π_1, ..., π_m is a switch of a over D, then b∘σ with π_σ(1), ..., π_σ(m) is a switch of a∘σ over D. So if Δ is a duo orbit of Q, then Δ∘σ = {(x∘σ, y∘σ)} is a duo orbit of Q∘σ, and fcog(a∘σ, b∘σ) = cog(a∘σ, b∘σ) for (a, b) ∈ Δ.

### 1.5 Lifting with symmetrised cogs

For (a, b) in a duo orbit of Q and λ ∈ F^(I_d(Q)), let S_λ(a, b) = Σ_(σ ∈ Σ_Q) R_σ(λ) · cog(a∘σ, b∘σ).

**Facts. PROVED.** (i) The tuples (mixed tuple of (a, b) for K)∘σ, for K ⊆ {1..m} and σ ∈ Σ_Q, are pairwise distinct: position i holds a_σ(i) or b_σ(i), and this determines σ(i) and whether σ(i) ∈ K. (ii) (mixed tuple of (a, b) for K)∘σ is the mixed tuple of (a∘σ, b∘σ) for σ^(−1)(K). So the value of S_λ(a, b) at (mixed tuple for K)∘σ is (−1)^|K| R_σ(λ), and S_λ(a, b) is 0 elsewhere. (iii) S_λ(a, b) is symmetric: its value at ((mixed tuple for K)∘σ)∘τ is (−1)^|K| R_(στ)(λ) = R_τ((−1)^|K| R_σ(λ)).

**Lemma 1.4 (lifting). PROVED.** Let W ⊆ Lin_F Inj_d be equivariant, Q an orbit of length 1 ≤ m ≤ d, λ ∈ E_Q, and (a, b) in a duo orbit Δ of Q. Then some w' ∈ W satisfies w'|_Q = S_λ(a, b) and w'|_(Q') = 0 for every orbit Q' of length at most m that is not of the form Q∘σ.

*Proof.* Choose w ∈ W with w|_Q(a) = λ (`lem:local-closure` (2)). Let D = set(a) ∪ atoms(w), and choose a switch b'' of a over D with (a, b'') ∈ Δ. Let w'' = P(w) ∈ W. By `lem:local-closure` (1), w''|_(Q') = P(w|_(Q')) for every Q', and the atoms of w|_(Q') lie in D. Lemma 1.3 gives w''|_(Q') = 0 for the orbits Q' of the statement, and w''|_Q = Σ_(σ ∈ Σ_Q) w|_Q(a∘σ) · cog(a∘σ, b''∘σ). By Lemma 1.2, w|_Q(a∘σ) = R_σ(λ) for σ ∈ Σ_Q. So w''|_Q = S_λ(a, b''). Choose g ∈ G with g(a) = a and g(b'') = b, and let w' = g(w''). Since g(c∘σ) = g(c)∘σ, w'|_Q = S_λ(a, b), and w'|_(Q') = g(w''|_(Q')) = 0. ∎

### 1.6 Symmetric balanced vectors

**Lemma 1.5. PROVED.** Let Q have length m ≥ 1 with BLin_F(Q) = Cog_F(Q). Let E ⊆ F^(I_d(Q)) be R_σ-invariant for every σ ∈ Σ_Q, and let |Σ_Q| ≠ 0 in F. Then every symmetric u ∈ BLin_E(Q) is a sum of vectors S_λ(a, b) with λ ∈ E and (a, b) in duo orbits of Q.

*Proof.* For σ ∈ Σ_Q define T_σ on F^(I_d(Q)) ⊗ Lin_F Q by (T_σ x)(c) = R_σ(x(c∘σ^(−1))). Then T_σ T_τ = T_(τσ), and x is symmetric if and only if T_σ x = x for all σ (put c' = c∘σ^(−1)). The coefficient of c in cog(a∘σ, b∘σ) is the coefficient of c∘σ^(−1) in cog(a, b), by Fact (ii). So T_σ(λ · cog(a, b)) = R_σ(λ) · cog(a∘σ, b∘σ). By `lem:coefficient-spaces`, u = Σ_r λ_r · cog(a^r, b^r) with λ_r ∈ E. Let Avg = |Σ_Q|^(−1) Σ_σ T_σ. Since u is symmetric, u = Avg(u) = Σ_r S_(λ_r / |Σ_Q|)(a^r, b^r), and λ_r / |Σ_Q| ∈ E. ∎

### 1.7 Reconstruction for injective tuples ([13a], Proposition 5.8)

**Proposition 1.6. PROVED.** Let d ≥ 0. Suppose that |Σ_Q| ≠ 0 in F and BLin_F(Q) = Cog_F(Q) for every orbit Q ⊆ Inj_m with 1 ≤ m ≤ d. Then W = Ŵ^inj for every equivariant W ⊆ Lin_F Inj_d.

*Proof.* We follow `prop:reconstruction`, with classes [Q] = {Q∘σ : σ ∈ Sym(m)} in place of orbits. There are finitely many orbits of length at most d. Choose representatives Q_1, ..., Q_t of the classes, with non-increasing lengths. Let N_i be the set of v with v|_(Q_(i')) = 0 for all i' ≥ i; by Lemma 1.2 this means v|_(Q') = 0 for every Q' in these classes. N_(t+1) is the whole space. N_1 = {0}: for an orbit O of length d, (O, id) ∈ I_d(O) and v_(O, id)(b) = v(b). By `lem:local-closure` (3), W ⊆ Ŵ^inj. We show Ŵ^inj ∩ N_i ⊆ W by induction on i. Let v ∈ Ŵ^inj ∩ N_(i+1), Q = Q_i of length m. It suffices to find w ∈ W ∩ N_(i+1) with w|_Q = v|_Q: then w|_(Q∘σ) = v|_(Q∘σ) by Lemma 1.2, so v − w ∈ Ŵ^inj ∩ N_i ⊆ W.
- m = 0: Q = {()} is the last class, and E_Q contains v|_Q(); take w ∈ W with w|_Q() = v|_Q().
- m ≥ 1: every class of length m − 1 has an index larger than i, so v|_(Q') = 0 for every orbit Q' of length m − 1, and v|_Q is balanced (`lem:balanced-local`). It is symmetric (Lemma 1.2) with values in E_Q, and E_Q is R_σ-invariant for σ ∈ Σ_Q (Lemma 1.2). Lemma 1.5 gives v|_Q = Σ_r S_(λ_r)(a^r, b^r) with λ_r ∈ E_Q. Lemma 1.4 gives w_r ∈ W with w_r|_Q = S_(λ_r)(a^r, b^r) and w_r|_(Q') = 0 for every orbit Q' of length at most m outside [Q]. Every Q_(i') with i' > i has length at most m and lies outside [Q]. So w = Σ_r w_r ∈ N_(i+1). ∎

### 1.8 From injective tuples to sets ([13a], Proposition 5.10)

Recall [13a], Definition 5.2: for an orbit Q̃ of injective m-tuples, I^r_d(Q̃) is the set of G-orbits Ψ of pairs (a, b̄) with a ∈ binom(A, d), b̄ ∈ Q̃, set(b̄) ⊆ a; v_Ψ(b̄) = Σ {v(a) : (a, b̄) ∈ Ψ}; v|^r_(Q̃)(b̄) = (v_Ψ(b̄))_Ψ; E^r_(Q̃) = {w|^r_(Q̃)(c̄) : w ∈ W, c̄ ∈ Q̃}; Ŵ^r is the set of v with v|^r_(Q̃)(b̄) ∈ E^r_(Q̃) for all m ≤ d, Q̃, b̄. The map w ↦ w|^r_(Q̃)(c̄) is linear and (πw)|^r(πc̄) = w|^r(c̄), so E^r_(Q̃) is a subspace and W ⊆ Ŵ^r.

**Proposition 1.7. PROVED.** Let d ≥ 0, and suppose that |Aut(A|c)| ≠ 0 in F for every set c with |c| ≤ d. Let W ⊆ Lin_F binom(A, d) be equivariant, and let ℓ(v)(ā) = v(set(ā)). If W' = ℓ(W) satisfies W' = Ŵ'^inj, then W = Ŵ^r.

*Proof.* ℓ is injective and equivariant, so W' is equivariant. Let Õ be an orbit in Inj_d and ι: {1..m} → {1..d} an injection. The pairs (set(ā), ā∘ι), ā ∈ Õ, form one G-orbit Ψ(Õ, ι). Every Ψ arises: for (a, b̄) ∈ Ψ, choose an enumeration ā of a; then b̄ = ā∘ι for a unique ι. Fix (Õ, ι) ∈ I_d(Q̃) and c̄ ∈ Q̃. Then ℓ(v)_(Õ, ι)(c̄) = Σ_a n(a) v(a), where n(a) is the number of ā ∈ Õ with set(ā) = a and ā∘ι = c̄. If (a, c̄) ∉ Ψ(Õ, ι), then n(a) = 0. If (a, c̄) ∈ Ψ(Õ, ι), choose ā_0 ∈ Õ with set(ā_0) = a and ā_0∘ι = c̄. By homogeneity, the enumerations of a in Õ are the tuples π∘ā_0 with π ∈ Aut(A|a), and they are pairwise distinct; π∘ā_0 satisfies (π∘ā_0)∘ι = c̄ if and only if π fixes set(c̄) pointwise. So n(a) = n_Ψ, the order of the pointwise stabiliser of set(c̄) in Aut(A|a). It depends only on Ψ, and it divides |Aut(A|a)|, so n_Ψ ≠ 0 in F. Hence ℓ(v)|_(Q̃)(c̄) = M(v|^r_(Q̃)(c̄)), where (Mx)_(Õ, ι) = n_(Ψ(Õ, ι)) x_(Ψ(Õ, ι)). M is injective, since every Ψ occurs and n_Ψ ≠ 0. So E'_(Q̃) = M(E^r_(Q̃)), and ℓ(v) ∈ Ŵ'^inj if and only if v ∈ Ŵ^r. If v ∈ Ŵ^r, then ℓ(v) ∈ W' = ℓ(W), so v ∈ W. ∎

### 1.9 Step 4 by averaging ([13a], Sections 2 and 3)

**Lemma 1.8 ([13a], Lemma 2.2). PROVED.** Let Age(A) have EPPA. Let X be finite, and let p_1, ..., p_k be partial isomorphisms of A with X ⊆ dom(p_i) that fix X pointwise. Then there are f_i ∈ G_X extending p_i such that every orbit of H = ⟨f_1, ..., f_k⟩ on A is finite.

*Proof.* I checked the construction of [13a]. Enumerate A = {c_0, c_1, ...}. Let B_0 be the union of X and the domains and ranges of the p_i. EPPA gives a finite C' ∈ Age(A) with A|B_0 ⊆ C' and automorphisms of C' that extend the p_i, and `lem:extension` (1) embeds C' into A over B_0; let C_0 be the image and φ_i^(0) the transported automorphisms. Given automorphisms φ_i^(n) of A|C_n, apply the same step to the partial isomorphisms φ_i^(n) of A|(C_n ∪ {c_n}); this gives C_(n+1) ⊇ C_n ∪ {c_n} and automorphisms φ_i^(n+1) extending φ_i^(n). The union f_i is a bijection of A that preserves every relation, so f_i ∈ G. It extends p_i, so it fixes X. Each C_n is invariant under every f_i^(±1), so every H-orbit lies in some C_n. ∎

**Lemma 1.9 (Step 4 in characteristic 0). PROVED.** Let Age(A) have EPPA and char F = 0. Let X be finite, Q a G_X-orbit of tuples, U ⊆ Lin_F Q a G_X-invariant subspace, and v ∈ Lin_F Q with Σ_a v(a) = 0 and π(v) − v ∈ U for every π ∈ G_X. Then v ∈ U.

*Proof.* Let supp(v) = {a_0, ..., a_r}. Choose g_j ∈ G_X with g_j(a_0) = a_j, and let p_j be the restriction of g_j to X ∪ set(a_0). Lemma 1.8 gives a group H ≤ G_X with finite orbits and elements f_j ∈ H with f_j(a_0) = a_j. Let O = H·a_0, a finite subset of Q that contains supp(v), and let P be the finite group of permutations of O induced by H. P is transitive on O. For x ∈ P choose h_x ∈ H that induces x. For a ∈ O, the number of x ∈ P with x(a) = b is |P|/|O| for each b ∈ O. So Σ_x h_x(v) = Σ_a v(a) Σ_x x(a) = (|P|/|O|) (Σ_a v(a)) Σ_(b ∈ O) b = 0. Hence |P| · v = Σ_x (v − h_x(v)) ∈ U. Since char F = 0, v ∈ U. ∎

### 1.10 The main step ([13a], Theorem 5.11)

**Theorem 1.10. PROVED.** Let A be a countable homogeneous relational structure with finitely many relations. Suppose that Age(A) has EPPA, A has NA and LS, and char F = 0. Let S be finite and m ≥ 1. Suppose that for every finite S' ⊇ S with |S' ∖ S| ≤ m − 2 and every z ∉ S' there is a twin rule for z over S'. Then BLin_F(Q) = Cog_F(Q) for every S-orbit Q of injective m-tuples.

*Proof.* Induction on m, with the claim for all finite S at once. Let v ∈ BLin_F(Q) and T = atoms(v); T ∩ S = ∅. Let K = {π ∈ G_S : π(v) − v ∈ Cog_F(Q)}.
- *Step 1.* K is a group that contains G_(S ∪ T): verbatim from `thm:ramsey-main` (uses `lem:cogs` (3)).
- *Step 2.* Let z ∈ T. If m = 1: by NA and [09], Lemma 1.7 (2), z has a twin pair (z, z_0) over S. By `defn:twin-pair`, for D_0 = S ∪ T some h ∈ G fixes D_0 ∖ {z}, moves z, and (z, h(z)) lies in the G_S-orbit of (z, z_0); so (z, h(z)) is a twin pair over S, h ∈ G_S, and h(v) − v = v(z) · (h(z) − z) = −v(z) · cog(z, h(z)) ∈ Cog_F(Q). If m ≥ 2: the hypothesis (with S' = S) gives a twin rule for z over S; the induction hypothesis for S ∪ {z} and length m − 1 holds, because the twin-rule hypothesis for S ∪ {z} and m − 1 is contained in the one for S and m; `lem:generic-slice-replacement` in the form of Lemma 1.1 gives h ∈ K with h(z) ≠ z that fixes (S ∪ T) ∖ {z}.
- *Step 3.* K = G_S by Steps 1, 2 and `lem:support` (Lemma 1.1).
- *Step 4.* The coefficients of v sum to 0 (`lem:projections` (3) with m' = 0), Cog_F(Q) is G_S-invariant (`lem:cogs`), and π(v) − v ∈ Cog_F(Q) for all π ∈ G_S. Lemma 1.9 with X = S and U = Cog_F(Q) gives v ∈ Cog_F(Q). ∎

Remarks. (a) NA follows from the twin-rule hypothesis when twin rules exist for all S and z: (t1) and (t2) give, for every finite F ⊇ S ∪ {z}, a point outside F in the G_S-orbit of z. In Theorem 1.10 NA is needed only for m = 1 when the twin-rule hypothesis is void. (b) The twin rules are used only for lengths m ≥ 2. To prove the claim for ∅-orbits of length at most d, the induction uses twin rules over sets S' of size k only at lengths m − k ≥ 2, so |S'| ≤ d − 2.

### 1.11 Conclusion and gaps

**Corollary 1.11 ([13a], Corollary 5.12, refined). PROVED.** Let A be as in Theorem 1.10 (EPPA, NA, LS, finitely many relations), char F = 0 (for example F = Q), d ≥ 0, and suppose that twin rules exist for every z over every S with |S| ≤ d − 2. Then W' = Ŵ'^inj for every equivariant W' ⊆ Lin_F Inj_d, and W = Ŵ^r for every equivariant W ⊆ Lin_F binom(A, d).

*Proof.* Theorem 1.10 with S = ∅ for m ≤ d, Proposition 1.6 and Proposition 1.7. In characteristic 0 all group orders are non-zero in F. ∎

**Gaps in [13a], Section 5, with repairs.** I found no mathematical error. The gaps are of presentation.
- G1. [13a], Lemma 5.4, lists `lem:generic-slice-replacement` among the lemmas that transfer verbatim. Its hypothesis "Aut(A/S ∪ {z}) extremely amenable" never holds under EPPA ([13a], Lemma 2.4 (3)). Repair: Lemma 1.1, with the twin rule as hypothesis. [13a], Theorem 5.11, already uses it in this form, so the theorem is not affected.
- G2. [13a] uses "all injections ι" for local coefficients but writes Inj(m − 1, m) for balance, which in the note means increasing injections. Repair: both readings give the same balanced vectors (Lemma 1.1, second item).
- G3. [13a], Lemma 5.7, writes Avg = |Σ_Q|^(−1) Σ T_σ without saying that σ ↦ T_σ is an anti-homomorphism (T_σ T_τ = T_(τσ)). Repair: the average is still the identity on vectors fixed by all T_σ, which is all that the proof uses (Lemma 1.5).
- G4. [13a], Corollary 3.4, passes through the compact closure K; Lemma 3.2 and Theorem 3.3 need only the finitely many elements that induce the finite group P. Repair: Lemma 1.9 uses the group H of Lemma 1.8 directly. (In [13a], Theorem 3.3, the group that acts on the P-orbit O is a quotient of P, of order dividing |P|; this is harmless.)
- G5. [13a], Theorem 5.11, assumes NA and twin rules for all S. Repair (refinement, not an error): NA is implied by the twin rules, and only twin rules over sets with |S| ≤ d − 2 are needed for Corollary 5.12 at level d (Theorem 1.10, Remark (b)).

---

## 2. Twin rules under EPPA ([13a], C36)

### 2.1 Twin rules as invariant one-point extensions

Let S be finite and z ∉ S. Let ∗ be a new point. A *twin extension of z* is a structure A^+ on A ∪ {∗} such that:
- (e1) A^+|A = A;
- (e2) the map that fixes A ∖ {z} and sends ∗ to z is an isomorphism from A^+|((A ∖ {z}) ∪ {∗}) onto A;
- (e3) every finite substructure of A^+ is isomorphic to a member of Age(A).
For σ ∈ G_(S∪{z}), let σ·A^+ be the image of A^+ under σ ∪ {∗ ↦ ∗}. By (e2), the only freedom in A^+ is the set of relation tuples that contain both z and ∗. Similarly, for a finite set D ⊇ S ∪ {z}, a *twin structure on D ∪ {∗}* is a structure B on D ∪ {∗} in Age(A) with B|D = A|D such that the map that fixes D ∖ {z} and sends ∗ to z is an isomorphism from B|((D ∖ {z}) ∪ {∗}) onto A|D.

**Lemma 2.1. PROVED.** Let A have NA. The twin rules for z over S correspond bijectively to the G_(S∪{z})-invariant twin extensions of z, by τ(D) = {y ∈ A ∖ D : the map that fixes D and sends y to ∗ is an isomorphism A|(D ∪ {y}) → A^+|(D ∪ {∗})}.

*Proof.* Let A^+ be an invariant twin extension. (t1): by (e3) and `lem:extension` (1), A^+|(D ∪ {∗}) embeds into A over D; the image y of ∗ is not in D. Two points of τ(D) are mapped to each other by an element of G_D (homogeneity), and G_D preserves τ(D). (t2): for y ∈ τ(D), the map that fixes D ∖ {z} and sends z to y is the composite of (e2) (inverted, restricted to D) and the isomorphism that defines τ(D); it extends to an automorphism. (t3): restriction. (t4): invariance of A^+. Conversely, let τ be a twin rule. For a tuple t over A ∪ {∗} with entries in D ∪ {∗}, D ⊇ S ∪ {z} finite, put R(t) in A^+ if R(t[∗ → y]) holds in A for some y ∈ τ(D). By (t1), all y ∈ τ(D) give the same answer, since G_D fixes the other entries; by (t3), a larger D gives the same answer. (e1) is clear, (e2) follows from (t2), (e3) holds since A^+|(D ∪ {∗}) ≅ A|(D ∪ {y}), and invariance follows from (t4). The two maps are inverse to each other. ∎

So a twin rule is a canonical choice of the relations between z and a new twin ∗, definable from S ∪ {z}. For binary structures the choice is the type of the pair (z, ∗) ([13a], Lemma 4.2); for structures with free twins it is "no relation contains z and ∗" ([13a], Lemma 4.4).

**Proposition 2.2 (finite criterion). PROVED.** Let A have NA, and let Γ = G_(S∪{z}). Call a twin structure B on D ∪ {∗} *Γ-coherent* if, for every relation R and all tuples t, t' over D ∪ {∗} that contain both z and ∗, R(t) ⟺ R(t') holds in B whenever some γ ∈ Γ, extended by ∗ ↦ ∗, maps t to t'. Then there is a twin rule for z over S if and only if every finite D ⊇ S ∪ {z} carries a Γ-coherent twin structure. In particular, if there is no twin rule, then one finite set D witnesses this.

*Proof.* "Only if": restrict an invariant twin extension (Lemma 2.1). "If": Γ acts on the tuples over A ∪ {∗} that contain z and ∗ (fixing ∗), with finitely many orbits for each arity (`lem:finitely-many-orbits`). Let 𝒞 be the finite set of functions c that assign a truth value to each pair (R, orbit of such tuples of the arity of R). Each c, with A and (e2), defines a Γ-invariant structure A^+_c on A ∪ {∗} that satisfies (e1) and (e2). Suppose that no A^+_c satisfies (e3). For each c choose a finite D_c with A^+_c|(D_c ∪ {∗}) ∉ Age(A), and let D = S ∪ {z} ∪ ⋃_c D_c. Let B be a Γ-coherent twin structure on D ∪ {∗}. Define c on the orbits that meet D ∪ {∗} by the values of B (well defined by coherence) and arbitrarily on the other orbits. Then B = A^+_c|(D ∪ {∗}), and this structure contains A^+_c|(D_c ∪ {∗}) ∉ Age(A), so B ∉ Age(A). This is a contradiction. So some A^+_c is a Γ-invariant twin extension, and Lemma 2.1 gives a twin rule. ∎

**Proposition 2.3 (finite groups). PROVED.** Let A have NA, and suppose that G_(S∪{z}) has subgroups H_1 ≤ H_2 ≤ ... with finite orbits on A and with dense union. (This holds when Age(A) has EPPA: [13a], Corollary 2.3, with X = S ∪ {z}; its proof is the construction of Lemma 1.8 with one new generator at each stage.) Then a twin rule for z over S exists if and only if, for every n and every finite H_n-invariant set C ⊇ S ∪ {z}, there is a twin structure on C ∪ {∗} that every element of H_n (restricted to C, extended by ∗ ↦ ∗) preserves.

*Proof.* "Only if": restrict an invariant twin extension. "If": let D ⊇ S ∪ {z} be finite. There are finitely many pairs (t, t') of tuples over D ∪ {∗} that contain z and ∗ and lie in one Γ-orbit. For each pair choose γ ∈ Γ that maps t to t', and, by density, an element of some H_n that agrees with γ on the entries of t. Take n so large that H_n contains all these elements, and let C = H_n·D, a finite set. An H_n-invariant twin structure on C ∪ {∗} restricts to a Γ-coherent twin structure on D ∪ {∗}. Proposition 2.2 gives the claim. ∎

So, under EPPA, a failure of twin rules is always witnessed by a finite group H acting on a finite set C ⊇ S ∪ {z}, fixing S ∪ {z} pointwise, such that no twin structure on C ∪ {∗} is H-invariant. `lem:twin-rule-exists` gets a fixed point from extreme amenability; [13a], Lemma 4.1, is the case of a cyclic H.

**Lemma 2.4. PROVED.** Let A have NA and LS, and let X be finite. Then G_X has no proper open subgroup of finite index.

*Proof.* Let H ≤ G_X be open of finite index. Then G_Z ≤ H for some finite Z. By [09], Lemma 1.2, A has (ST): if G_C ≤ H and G_(C') ≤ H, then G_(C ∩ C') ≤ H. So Y = ⋂ {Z' finite : G_(Z') ≤ H} satisfies G_Y ≤ H (an intersection of finitely many subsets of Z), and Y ⊆ Z' for every such Z'. For g ∈ G_X, the conjugate g H g^(−1) has the least set g(Y) in the same sense. There are finitely many conjugates, so the G_X-orbit of each point of Y is finite. By NA, Y ⊆ X. Hence G_X ≤ G_Y ≤ H. ∎

### 2.2 The known EPPA classes

I searched the lists of EPPA classes in [HK26], Section 7.1 (lines 2076 to 2340), [HKN-E], Section 12, and [BHK], Theorem 1.1 and Section 5, and the classes of [13b] and [13c]. Table 2.5 lists the classes in a finite relational language whose Fraïssé limit has NA, with the status of LS and of twin rules. Each class in the table with NA and LS has twin rules, for one of two reasons:
- *free twins* ([13a], Definition 4.3 and Lemma 4.4: the structure B(D, z) on D ∪ {∗} in which no relation tuple contains both z and ∗ embeds into A). I checked [13a], Lemmas 4.4 and 4.5: the proof of Lemma 4.4 is Lemma 2.1 above with the invariant extension "no tuple contains z and ∗"; Lemma 4.5 (a) to (c) is correct.
- *binary* ([13a], Lemma 4.2). I checked it: the type of the pair (z, ∗) is constant along a twin rule by (t3), and by `lem:binary` it determines τ(D).

**Lemma 2.5. PROVED.** The following classes have free twins: (a) the generic Γ-two-graph T_Γ of [13b], Definition 3.1, for every finite abelian group Γ; (b) the (r+1)-uniform hypergraphs in which every (r+2)-set contains an even number of hyperedges ("switching reducts" of the random r-uniform hypergraph, [BHK], Section 5.3).

*Proof.* (a) Let c be a Γ-two-graph on D, z ∈ D. Extend c to D ∪ {∗} by c(t) = c(t[∗ → z]) for triples t with ∗ and without z, and c(t) = 0 for triples with z and ∗. Alternation holds. The cocycle equation on a 4-tuple without z or without ∗ is a copy of one in D. For (z, ∗, x, y): c(∗, x, y) − c(z, x, y) + c(z, ∗, y) − c(z, ∗, x) = 0 − 0 = 0 after the copy rule. Other orders of the same 4-set follow by alternation. Strong amalgamation of K_Γ ([13b], Lemma 3.3) and homogeneity embed this structure over D. (b) In the structure on D ∪ {∗} with no hyperedge that contains z and ∗, an (r+2)-set that contains z and ∗ has the hyperedges U ∖ {∗} and U ∖ {z} together or not at all, and no other hyperedge (every other (r+1)-subset contains z and ∗). So the count is even. Sets without z or without ∗ are copies. ∎

**Table 2.5. EPPA classes in a finite relational language with NA.**

| class | EPPA | LS | twin rules |
|---|---|---|---|
| pure set | trivial | yes ([13a], Ex. 3.6) | free twins |
| random graph; all finite L-structures | Hrushovski, Herwig ([HK26], lines 2097 to 2101) | yes (free amalgamation, [13a], Lemma 4.6) | free twins (also binary) |
| free amalgamation classes; Forb_h(F) | [SS], Cor. 1.9; Herwig–Lascar ([HK26], Theorem 7.2) | yes ([13a], Lemma 4.6) | free twins ([13a], Lemma 4.5 (a), (b)) |
| generic two-graph | [EHKN], Thm 1.1 (cited in [13a], [13b]) | yes ([13a], Lemma 4.7; [13b], Prop. 3.5, checked) | free twins |
| generic Γ-two-graphs T_Γ | [13b], Theorem 3.4 (checked: 13b-check, C2) | yes ([13b], Prop. 3.5, checked: 13b-check, C3) | free twins (Lemma 2.5 (a)) |
| switching reducts of random r-hypergraphs | announced in [BHK], Section 5.3 ("forthcoming work"), not proved there | not checked | free twins (Lemma 2.5 (b)) |
| generalised metric spaces with finitely many distances (Conant), Cherlin's metrically homogeneous graphs of finite diameter (non-antipodal) | [HK26], lines 2113 to 2131 (Conant; Aranda et al.); not checked by me in the sources | not checked here without order ([09] treats ordered versions) | binary |
| n-partite tournaments, semigeneric tournament | [HJKS] (cited in [HK26], Example 7.12) | no (an invariant equivalence relation; [09], Lemma 1.3 (1)) | binary |
| equivalence relations with infinitely many infinite classes; with n ≥ 2 classes | [13a], Ex. 3.8; [BHK], Section 5.2 | no | binary |
| equivalence relations on r-subsets (Ivanov) | [BHK], Section 5.2 | no (r ≥ 2: for X = {x}, the relation "{x, c} equivalent to {x, c'}" is G_x-invariant on A ∖ {x}; it is not equality and not trivial in the generic structure) | pullback twin (ρ: y ↦ z) works; not needed |
| graphs with loops modulo simultaneous complementation (Beliayeu) | [BHK], Prop. 5.1 | no (G is transitive on points and preserves {P, ¬P}) | yes: a complementing automorphism fixes no point, so G_(S∪{z}) ⊆ Aut(R, P) |
| two-graphs modulo complementation, graphs modulo complementation | no ([BHK], Thm 1.1) | no | no for R^± ([13a], Prop. 4.10) |

The classes with algebraicity (antipodal metric spaces, classes with closures or unary functions, finite groups, vector spaces) are outside the setting. I found no EPPA class in a finite relational language with NA and LS that lacks twin rules. The classes of [HKN-E], Theorem 1.6 (locally finite automorphism-preserving subclasses of free amalgamation classes, of irreducible structures) do not have free twins, since B(D, z) is not irreducible; the examples in [HKN-E], Section 12 and [HK26], Section 7.1.1, are binary or have unary functions or closures.

### 2.3 No algebraicity and least supports do not give twin rules

**Definition.** Let L have one 4-ary relation Q. Let K_Q be the class of finite L-structures B with: (Q1) Q(x, y, u, w) implies that x, y, u, w are pairwise distinct; (Q2) Q(x, y, u, w) ⟺ Q(y, x, u, w); (Q3) for pairwise distinct x, y, u, w: Q(x, y, u, w) ⟺ not Q(x, y, w, u). Equivalently, B assigns to every ordered pair (e, f) of disjoint 2-subsets an orientation o(e, f) of f (o(e, f) = (u, w) if Q(x, y, u, w) with e = {x, y}), and these 6 choices per 4-set are independent. Any such assignment is a member of K_Q.

**Proposition 2.6. PROVED; the obstruction COMPUTED (Section 5, check A).** K_Q is a strong amalgamation class. Its Fraïssé limit A_Q has NA and LS. For every z ∈ A_Q there is no twin rule for z over ∅. For every non-empty finite S and z ∉ S there is a twin rule for z over S.

*Proof.* *Amalgamation.* K_Q is closed under isomorphism and substructures. Let B_1, B_2 ∈ K_Q with B_1 ∩ B_2 = B_0 and B_1|B_0 = B_2|B_0. On B_1 ∪ B_2, keep o(e, f) when e ∪ f ⊆ B_1 or e ∪ f ⊆ B_2, and choose any orientation for the other pairs (e, f). The result lies in K_Q. So K_Q has strong amalgamation and the joint embedding property, and its Fraïssé limit A_Q is homogeneous with NA (`thm:no-algebraicity-strong-amalgamation`).

*LS.* Let X be finite, and let y ≠ p lie in one G_X-orbit. We show that (y, p) is a twin pair over X. Let D ⊇ X ∪ {y} be finite, and let p∗ be new. Define a structure Y on D ∪ {p∗}: Y|D = A_Q|D; for (e, f) with p∗ ∈ e ∪ f and y ∉ e ∪ f, copy o(e, f) from the pair with p∗ replaced by y; for (e, f) with y, p∗ ∈ e ∪ f ⊆ X ∪ {y, p∗}, copy o(e, f) from the pair with p∗ replaced by p; for the remaining (e, f) (they contain y, p∗ and a point of D ∖ (X ∪ {y})) choose any orientation. The three rules concern disjoint sets of pairs (e, f), and each copy is a pull-back along an injective map, so Y ∈ K_Q. The two copy rules agree on X ∪ {p∗}, since p and y have the same type over X. By `lem:extension` (1), Y embeds into A_Q over D; let p' be the image of p∗. The map that fixes D ∖ {y} and sends y to p' is an isomorphism, so it extends to π ∈ G, and π moves y. The map that fixes X ∪ {y} and sends p' to p is an isomorphism, so (y, p') lies in the G_X-orbit of (y, p). So (y, p) is a twin pair over X (`defn:twin-pair`). By [09], Lemma 1.7 (3), G_X is primitive on each of its orbits, and by [09], Lemma 1.3 (2) (with NA), A_Q has LS.

*No twin rule over ∅.* Let a, b, z be distinct and D = {z, a, b}. A 3-point substructure has no relation tuple (Q1). So the map that fixes z and exchanges a and b is a partial isomorphism; it extends to σ ∈ G_z with σ(D) = D. Every y ∉ D satisfies (t2) for D. For such y, exactly one of Q(z, y, a, b) and Q(z, y, b, a) holds (Q3), and this is constant on the G_D-orbit O of y. If Q(z, y, a, b), then Q(z, σ(y), b, a), so σ(y) ∉ O. So σ(O) ≠ O for every such orbit, and [13a], Lemma 4.1 (checked: a twin rule would satisfy τ(D) = σ(τ(D)) by (t4)) shows that there is no twin rule for z over ∅.

*Twin rules over S ≠ ∅.* Let s ∈ S and z ∉ S. Define a twin extension A^+ by (e1), (e2) and, for pairs (e, f) of disjoint 2-subsets of A ∪ {∗} with z, ∗ ∈ e ∪ f: if e = {z, ∗} and s ∉ f, o(e, f) = o({s, z}, f); if e = {z, ∗} and f = {s, u}, o(e, f) = (s, u); if f = {z, ∗}, o(e, f) = (z, ∗); if z ∈ e and ∗ ∈ f = {∗, u}, o(e, f) = (∗, u); if ∗ ∈ e and z ∈ f = {z, u}, o(e, f) = (z, u). Every assignment lies in K_Q, so (e3) holds. Every σ ∈ G_(S∪{z}) fixes s, z and ∗ and preserves o, so A^+ is invariant. Lemma 2.1 gives a twin rule. ∎

**Corollary 2.6'. PROVED.** NA and LS (and finitely many relations) do not imply that twin rules exist for every z over every S.

**Proposition 2.7. PROVED; COMPUTED for 4 and 5 points (Section 5, check B).** If C ∈ K_Q has at least 4 points, then every automorphism of C has odd order. Hence K_Q does not have EPPA.

*Proof.* Let g ∈ Aut(C) be an involution. It has a 2-cycle (u w). If it has a second 2-cycle (x y), let e = {x, y}; if not, it fixes at least two points x, y (|C| ≥ 4), and let e = {x, y}. In both cases g(e) = e and g maps (e, {u, w}) to itself, so g preserves o(e, {u, w}). But g maps the orientation (u, w) to (w, u). This contradicts (Q3). So Aut(C) has no involution, and its order is odd. Now let B ∈ K_Q have at least 4 points, and let a ≠ b in B. The map a ↦ b, b ↦ a is a partial isomorphism (Q1). If C ⊇ B is an EPPA witness and g ∈ Aut(C) extends it, then the g-orbit of a is {a, b}, and its size 2 divides the odd order of g. This is a contradiction. ∎

So A_Q is not a counterexample to C36. Its two failures have one root: the transposition that fixes z, which blocks the twin rule, cannot extend to a finite-order automorphism.

### 2.4 A test case: relative pointing

**Definition.** Let L have one 5-ary relation P. Let K_P be the class of finite L-structures that assign to every ordered pair (e, f), with e a 2-set, f a 3-set and e ∩ f = ∅, one point o(e, f) ∈ f: P(x_1, x_2, y_1, y_2, y_3) holds if and only if the entries are distinct, {x_1, x_2} = e, {y_1, y_2, y_3} = f and o(e, f) = y_1. (So P is symmetric in its first two and in its last two places.) All choices are independent.

**Proposition 2.8. PROVED; the obstruction COMPUTED (Section 5, check C).** K_P is a strong amalgamation class. Its limit A_P has NA and LS. There is no twin rule for z over ∅. For every non-empty S there is a twin rule over S. An automorphism of a member of K_P that fixes two points x, y and permutes a 3-set f cyclically does not exist.

*Proof.* Amalgamation, NA and LS: as in Proposition 2.6, with pairs (e, f) of a 2-set and a 3-set, and "choose any point of f" for the free pairs. No twin rule over ∅: let D = {z, a, b, c}. A 4-point substructure has no relation tuple, so the map that fixes z and permutes a → b → c → a extends to σ ∈ G_z with σ(D) = D. Every y ∉ D satisfies (t2) for D. The point o({z, y}, {a, b, c}) is constant on the G_D-orbit of y, and σ maps it to its image under the 3-cycle, which is different. So σ moves every such orbit, and [13a], Lemma 4.1, applies. Twin rules over S ∋ s: choose o({z, ∗}, f) = o({s, z}, f) if s ∉ f and z ∉ f, o({z, ∗}, f) = s if s ∈ f, and choose z or ∗ whenever z or ∗ lies in f; this is invariant under G_(S∪{z}), and every assignment lies in K_P. Last claim: such an automorphism maps (e, f) = ({x, y}, f) to itself and moves o(e, f). ∎

**Remark 2.9 (EPPA for K_P is OPEN).** The analogue of the argument of Proposition 2.7 does not apply: it would need an automorphism of finite order that fixes a 2-set disjoint from f and acts on f as a 3-cycle, and an extension g of the partial map (a b c) need not have such a power (if 9 divides the order of g, the order-3 powers of g fix a, b, c). The constraint "a cyclic 3-set is never fixed together with a fixed 2-set" is weaker than the odd-order constraint of K_Q, and check D finds automorphisms of every small order. If K_P has EPPA, then A_P has EPPA, NA, LS, one relation, and no twin rule over ∅; it would refute C36, and Theorem 4.1 would not apply to it for d ≥ 2. Whether the conclusion W = Ŵ^r holds for A_P is also OPEN.

### 2.5 Status of C36

[13a], C36 ("EPPA, NA, LS and finitely many relations imply twin rules") is OPEN. What I proved: a failure is witnessed by a finite group acting on a finite set without an invariant twin structure (Proposition 2.3); every known EPPA class with NA and LS has twin rules (Table 2.5); NA and LS alone do not suffice (Corollary 2.6'); in A_Q and A_P the failure occurs only over S = ∅, where no parameter breaks the symmetry. A proof of C36 must use EPPA (not only amenability: I do not know whether Aut(A_Q) is amenable). The natural test case is EPPA for K_P.

---

## 3. Averages instead of a fixed point (characteristic 0)

### 3.1 What Step 2 needs

Step 2 of `thm:ramsey-main` needs, for v ∈ BLin_F(Q) and each atom z, one element h ∈ G_(S∪T∖{z}) with h(z) ≠ z and h(v) − v ∈ Cog_F(Q). Step 3 (`lem:support`) needs these elements to lie in the *group* K. In the proof of `lem:generic-slice-replacement`, h maps z to z' ∈ τ(D_0), and `lem:twin-rule-cogs` shows that each pair (I_z(a), I_(z')(b)) lies in a duo orbit of Q. Its proof uses (t4) twice: in part (b) for the switch automorphisms π''_j (which map τ(D_2) to τ(D_1)), and in part (c) for an element g ∈ G_(S∪{z}) with g(a, b'') = (a, b). Both are arbitrary elements of G_(S∪{z}) in the sense that the switch is taken over an arbitrary finite set D'.

**Lemma 3.1 (a necessary condition). PROVED.** Let Q be an S-orbit of length m ≥ 2, i a position, z = c_i for some c ∈ Q, Θ and I_y as in `defn:slice`, (a, b) in a duo orbit of Θ (over S ∪ {z}), and z' a point such that I_(z')(b) ∈ Q. If (I_z(a), I_(z')(b)) lies in a duo orbit of Q, then for every j the point b_j has the type of a_j over S ∪ {z, z'} ∪ (set(a) ∖ {a_j}) ∪ (set(b) ∖ {b_j}).

*Proof.* Let â = I_z(a) and D' = S ∪ set(â). There is a switch b̂'' = I_(z'')(b'') of â over D' in the G_S-orbit of (â, I_(z')(b)). The automorphism of the switch at the position of a_j fixes D' ∖ {a_j} (which contains S, z and set(a) ∖ {a_j}) and the other entries of b̂'' (which include z'' and set(b'') ∖ {b''_j}), and it maps a_j to b''_j. So b''_j has the type of a_j over S ∪ {z, z''} ∪ (set(a) ∖ {a_j}) ∪ (set(b'') ∖ {b''_j}). An element of G_S that fixes â and maps b̂'' to I_(z')(b) carries this to the claim. ∎

So the method of `lem:generic-slice-replacement` needs one point z' that satisfies the conditions of Lemma 3.1 for all pairs of the chosen decompositions of the slices at once. A twin rule provides such a point. Without a twin rule, the conditions of different pairs can be incompatible:

**Example 3.1. PROVED; COMPUTED (Section 5, check E).** In A_Q (Section 2.3), let S = ∅, let Q be the orbit of injective triples with z in position 1, so that Θ is the {z}-orbit of injective pairs of A_Q ∖ {z} (it is all such pairs, since 3-point substructures have no relations). There are distinct points x, y, w, w_1, x_1, y_1 such that the three pairs P_1 = ((x, w), (y, w_1)), P_2 = ((y, x), (w, x_1)), P_3 = ((w, y), (x, y_1)) lie in duo orbits of Θ, and no point z' satisfies the conditions of Lemma 3.1 for P_1, P_2 and P_3 at once.

*Proof.* *Duo orbits.* In A_Q, a pair ((a_1, a_2), (b_1, b_2)) of Θ with four distinct entries lies in a duo orbit if b_1 has the type of a_1 over {z, a_2, b_2} and b_2 has the type of a_2 over {z, a_1, b_1}. Indeed, for a finite D ⊇ {z, a_1, a_2}, define a structure on D ∪ {b_1∗, b_2∗}: a 4-set U that contains b_1∗ but not a_1 gets the structure of U[b_1∗ → a_1]; a 4-set that contains b_2∗ but not a_2 gets that of U[b_2∗ → a_2]; apply both when both apply (the two replacements commute); a set that then lies in {z, a_1, a_2, b_1∗, b_2∗} gets the structure of the corresponding set in {z, a_1, a_2, b_1, b_2}; the remaining 4-sets are free. The two hypotheses make the prescriptions agree on {z, a_2, b_1∗, b_2∗} and {z, a_1, b_1∗, b_2∗}. Every assignment lies in K_Q, so the structure embeds over D, and the maps a_1 ↦ b_1∗ (fixing (D ∖ {a_1}) ∪ {b_2∗}) and a_2 ↦ b_2∗ (fixing (D ∖ {a_2}) ∪ {b_1∗}) are isomorphisms; this is a switch in the orbit of the given pair, and `lem:duo-orbit-one-pair` applies. *The configuration.* The six type conditions for P_1, P_2, P_3 concern the 4-sets T = {z, x, y, w}, {z, x, y, w_1}, {z, y, w, x_1}, {z, w, x, y_1}, and the three pairs {z, y, w, w_1} ∼ {z, x, w, w_1}, {z, w, x, x_1} ∼ {z, y, x, x_1}, {z, x, y, y_1} ∼ {z, w, y, y_1}; each condition identifies two different 4-sets, and the graph of these identifications is a forest. So the conditions can be met, and the finite structure embeds into A_Q. *No common z'.* Write X_pq = {z, z', p, q}. The conditions of Lemma 3.1 give: from P_1 (j = 1): X_yw ≅ X_xw by y ↦ x; from P_2 (j = 1): X_xw ≅ X_xy by w ↦ y; from P_3 (j = 1): X_xy ≅ X_yw by x ↦ w; each map fixes z, z' and the third point. The composite X_xy → X_yw → X_xw → X_xy sends x ↦ w ↦ w ↦ y and y ↦ y ↦ x ↦ x. So the transposition of x and y that fixes z and z' would be an automorphism of A_Q|X_xy, but it reverses o({z, z'}, {x, y}). This contradicts (Q3). ∎

Example 3.1 does not show that Step 2 fails for A_Q: another decomposition of the slice, or another element h, may work. It shows that the conditions of Lemma 3.1 are a coherent-choice problem of the same kind as twin rules.

### 3.2 Finitely supported averages

Let L(S, z) be the space of functions with (t1), (t2), (t3) ([13a], Section 4.1; Steps 1 to 3 of `lem:twin-rule-exists`). It is a non-empty compact space if A has NA, G_(S∪{z}) acts continuously on it, and the twin rules are the fixed points.

**Proposition 3.2. PROVED.** Let A have NA and LS. If G_(S∪{z}) has a finite orbit on L(S, z), then there is a twin rule for z over S. In particular, a G_(S∪{z})-invariant probability measure on L(S, z) with finite support exists only if a twin rule exists, and then the point mass at a twin rule is one.

*Proof.* Let τ lie in a finite orbit. Its stabiliser H is closed (the action is continuous and L(S, z) is Hausdorff) and has finite index. A closed subgroup of finite index is open: its complement is a finite union of closed cosets. By Lemma 2.4, H = G_(S∪{z}). So τ is a twin rule. A finitely supported invariant measure gives a finite invariant set, which is a union of finite orbits. ∎

So rational averages over finite orbits (in particular, averages over the finite groups H_n of Proposition 2.3 that are invariant under all of G_(S∪{z})) give nothing beyond twin rules. An H_n-invariant average is not enough for Step 2, since π''_j and g of Section 3.1 lie outside any fixed H_n (they depend on an arbitrary finite set D').

### 3.3 General invariant measures

Under EPPA, G_(S∪{z}) is amenable ([13a], Lemma 2.4 (1), checked: the proof takes a weak* limit of Haar averages over the compact closures of the H_n). So there is a G_(S∪{z})-invariant probability measure ν on L(S, z). Its marginals ν_D on the finite sets Ω_D of twin orbits satisfy ν_(σ(D)) = σ_*(ν_D) and are coherent under restriction. One can try an averaged slice replacement: replace z' ∈ τ(D_0) by a random z'_ω, ω ∼ ν_(D_0), and the element h by the measure e_z = Σ_ω ν_(D_0)(ω) δ_(h_ω).

**Where it breaks. PROVED.**
1. *The correction step.* In part (b) of `lem:twin-rule-cogs`, the twin z'' ∈ τ(D'') must satisfy π''_j(z'') ∈ τ(D_1), so that κ_j ∈ G_(D_1) can move π''_j(z'') back to z''. With a measure, invariance gives only (π''_j)_*(ν_(D_2)) = ν_(D_1), an equality of distributions on Ω_(D_1). The switch needs, for each orbit ω'' in the support, π''_j(ω''|_(D_2)) = ω''|_(D_1): invariance of each orbit in the support. If this holds for all switch automorphisms over all D', then the support of ν consists of functions τ that satisfy (t4) for these maps. The same holds for g in part (c). So the averaged proof works only if ν is supported on twin rules.
2. *Step 3.* The set 𝒦 of finitely supported probability measures μ on G_S with (1 − μ)·v ∈ Cog_F(Q) is closed under convolution ((1 − μν) = (1 − μ) + μ(1 − ν)), but not under inversion. `lem:support` needs a group that contains a single-atom move for each atom. From e_z ∈ 𝒦 for every atom z one gets only that the map Φ: g(T) ↦ [g(v)] ∈ Lin_F Q / Cog_F(Q) is harmonic for the single-coordinate moves e_z; I found no argument that a G_S-equivariant harmonic map of this kind is constant.

So the replacement of the fixed point by an average does not give Step 2 by these arguments.

### 3.4 A weaker hypothesis than twin rules

**Definition 3.3.** Let S be finite, z ∉ S and k ≥ 1. The *lifting property* (LP_k) at (S, z) says: for every finite D_0 ⊇ S ∪ {z} there is a point z' ∉ D_0 with the type of z over D_0 ∖ {z} such that, for every S-orbit Q of length k + 1, every position i with z = c_i for some c ∈ Q, and every pair (a, b) in a duo orbit of the slice orbit Θ = {c∘δ_i : c ∈ Q, c_i = z} with entries in D_0, the pair (I^i_z(a), I^i_(z')(b)) lies in a duo orbit of Q.

**Lemma 3.4. PROVED.** (a) A twin rule for z over S gives (LP_k) at (S, z) for every k. (b) Theorem 1.10 and Corollary 1.11 remain true if the hypothesis "there is a twin rule for z over S'" is replaced by "(LP_(m−1−|S'∖S|)) holds at (S', z)"; for Corollary 1.11 this is "(LP_j) holds at (S', z) whenever j ≥ 1 and |S'| + j ≤ d − 1".

*Proof.* (a) Take z' ∈ τ(D_0) and apply `lem:twin-rule-cogs` (Lemma 1.1). (b) The proof of `lem:generic-slice-replacement` uses the twin rule only to choose z' ∈ τ(D_0) and to apply `lem:twin-rule-cogs` to the pairs of the decompositions of the slices, which have entries in D_0. A point z' given by (LP) does the same job: h ∈ G fixes D_0 ∖ {z} with h(z) = z', and h(v) − v = −Σ_(i, r) α_(i, r) cog(I^i_z(a^(i, r)), I^i_(z')(b^(i, r))) ∈ Cog_F(Q). In the induction of Theorem 1.10, Step 2 at the base S' and length m' = m − |S' ∖ S| ≥ 2 uses (LP_(m'−1)) at (S', z). ∎

**Proposition 3.5. PROVED.** In A_Q and in A_P, (LP_1) holds at (∅, z) for every z, and every z' with the type of z over D_0 ∖ {z} works. In A_Q, (LP_2) fails at (∅, z). Over every non-empty S, (LP_k) holds in A_Q and A_P for every k.

*Proof.* (LP_1) in A_Q: Q is the orbit of all injective pairs (2- and 3-point substructures have no relations), and Θ is the set of points ≠ z. Let (a, b) be a twin pair over {z} with a, b ∈ D_0, and z' as stated; consider i = 1 (i = 2 is symmetric). Let D' ⊇ {z, a} be finite. Define a structure on D' ∪ {z'', b''}: a 4-set that contains z'' but not z gets the structure of the set with z'' replaced by z; a 4-set that contains b'' but not a gets that of the set with b'' replaced by a; when both rules apply they commute; the 4-set {z, a, z'', b''} gets the structure of {z, a, z', b}; all other 4-sets are free. No 4-set gets two different prescriptions, since {z, a, z'', b''} contains z and a. Every assignment lies in K_Q, so the structure embeds into A_Q over D'. The map that fixes (D' ∖ {z}) ∪ {b''} and sends z to z'', and the map that fixes (D' ∖ {a}) ∪ {z''} and sends a to b'', are isomorphisms, so they extend to automorphisms; this is a switch (z'', b'') of (z, a) over D', and ((z, a), (z'', b'')) lies in the G-orbit of ((z, a), (z', b)) (the 3-point subsets carry no relations). By `lem:duo-orbit-one-pair`, the lifted pair lies in a duo orbit. For A_P the same construction works with 5-sets; there is no prescription from {z, a, z', b}, since a 4-point set carries no relation. (LP_2) fails in A_Q: take D_0 ⊇ {z, x, y, w, w_1, x_1, y_1} as in Example 3.1; for any z', Lemma 3.1 and Example 3.1 show that one of the three lifted pairs does not lie in a duo orbit. Over S ≠ ∅: Propositions 2.6 and 2.8 give twin rules, and Lemma 3.4 (a) applies. ∎

So (LP) is strictly weaker than twin rules: A_Q and A_P have (LP_1) at (∅, z) but no twin rule over ∅. For d = 2, Lemma 3.4 (b) needs only (LP_1) at (∅, z). Hence: **if K_P has EPPA, then W = Ŵ^r for every equivariant W ⊆ Lin_Q binom(A_P, 2)** (Theorem 1.10 with Lemma 3.4 (b), Propositions 1.6, 1.7, 3.5). For A_Q, Step 4 is the obstacle (no EPPA), and (LP_2) fails over ∅.

### 3.5 Decision for item 3

- Step 2 holds whenever a twin rule exists for z over S (Lemma 1.1); for m = 1 it holds with NA alone (Theorem 1.10, Step 2).
- Averages over finite orbits are equivalent to twin rules under NA and LS (Proposition 3.2).
- General invariant measures do not give Step 2 by the arguments of Section 3.3.
- The method of Step 2 needs less than a twin rule: the lifting property (LP) of Definition 3.3 suffices (Lemma 3.4), and it is strictly weaker (Proposition 3.5). But (LP) is again a coherent-choice condition, and it can fail (Example 3.1).
- Whether the conclusion of Step 2 (and of Theorem 1.10) holds under EPPA, NA and LS in characteristic 0 without twin rules or (LP) is OPEN. It holds if C36 holds. The test case is A_P (if K_P has EPPA): there Step 2 works for d = 2 by (LP_1).

---

## 4. The strongest theorem for reading (R2) over Q

### 4.1 Statement

**Theorem 4.1. PROVED (from the cited ingredients below).** Let A be a countable homogeneous relational structure with finitely many relations, G = Aut(A), d ≥ 0, and let F be a field of characteristic 0 (for example F = Q).
1. Suppose that Age(A) has EPPA, A has NA and LS, and for every finite S with |S| ≤ d − 2 and every z ∉ S there is a twin rule for z over S. Then every G-equivariant subspace W ⊆ Lin_F binom(A, d) satisfies W = Ŵ^r, and every equivariant W' ⊆ Lin_F Inj_d satisfies W' = Ŵ'^inj.
2. If d ≤ 1, the conclusion of (1) holds if A has NA and LS, for every field F.
3. In (1), the twin-rule hypothesis can be replaced by: (LP_j) holds at (S, z) for all finite S, z ∉ S and j ≥ 1 with |S| + j ≤ d − 1 (Definition 3.3). For d = 2 this is (LP_1) at (∅, z).

*Proof.* (1) is Corollary 1.11. (3) is Lemma 3.4 (b). (2) For d ≤ 1 the orbits of length m ≤ 1 have Σ_Q = {1} and the sets c have |Aut(A|c)| = 1, so Propositions 1.6 and 1.7 hold in every characteristic. For an S-orbit Q of points, BLin_F(Q) is the set of vectors with coefficient sum 0, and Cog_F(Q) is spanned by the differences z − z' of twin pairs over S. By [09], Lemma 1.3 (1), LS gives primitivity of G_S on Q; by [09], Lemma 1.7 (3) (with NA), any two points of Q are joined by a chain of twin pairs; so x − y ∈ Cog_F(Q) for x, y ∈ Q, and BLin_F(Q) = Cog_F(Q). This is the argument of [09], Corollary 1.8, which does not use the order. ∎

**The ingredients.**

| ingredient | statement | status |
|---|---|---|
| R2-reconstruction | BLin = Cog for all orbits of injective tuples of length ≤ d ⇒ W' = Ŵ'^inj (needs \|Σ_Q\| ≠ 0) | PROVED (Prop. 1.6) |
| sets vs tuples | W' = Ŵ'^inj for ℓ(W) ⇒ W = Ŵ^r (needs \|Aut(A\|c)\| ≠ 0) | PROVED (Prop. 1.7) |
| transfer of Chapters 3–4 | to injective tuples | PROVED (Lemma 1.1) |
| Step 1 | K is a group ⊇ G_(S∪T) | PROVED |
| Step 2, m = 1 | twin pairs (NA) | PROVED ([09], Lemma 1.7 (2), checked) |
| Step 2, m ≥ 2 | twin rule for z over S, or the weaker (LP_(m−1)) at (S, z) | hypothesis; twin rules hold for free twins and binary structures ([13a], Lemmas 4.2, 4.4, checked here); C36 OPEN; (LP) strictly weaker (Prop. 3.5) |
| Step 3 | `lem:support` (LS) | PROVED (no order) |
| Step 4 | averaging over a finite group from EPPA, characteristic 0 | PROVED (Lemmas 1.8, 1.9) |
| EPPA of the examples | see Section 4.2 | CITED |
| coarse local coefficients | false for the random graph, d = 3, every field | CITED ([13a], Prop. 5.1, unchecked draft; [13d], D4, COMPUTED there) |

### 4.2 Examples

Theorem 4.1 (1) applies, for every d and F = Q, to: the pure set; the random graph and the random K_n-free graphs; every free amalgamation class in a finite relational language and every Forb_h(F) class (EPPA: [SS], Corollary 1.9, and Herwig–Lascar, as cited in [13a] and [HK26], Theorem 7.2; NA and LS: [13a], Lemma 4.6; I checked its proof: a point p with the type of y over X, freely amalgamated with X ∪ {y, y'} over X, gives twin pairs (y, p) and (y', p), and [09], Lemmas 1.7 (3) and 1.3 (2) apply); the generic two-graph (EPPA: [EHKN], Theorem 1.1, cited in [13a], [13b]; NA, LS: [13b], Proposition 3.5, checked); the generic Γ-two-graphs T_Γ for finite abelian Γ (EPPA: [13b], Theorem 3.4, checked; NA, LS: [13b], Proposition 3.5, checked; free twins: Lemma 2.5 (a)); and binary homogeneous structures with EPPA, NA and LS (twin rules: [13a], Lemma 4.2). For the generic two-graph and T_Γ the conclusion holds over Q although their generic orderings are not Ramsey ([13c], C1, C6), so Chapter 4 of the note does not apply to them through an order expansion. This agrees with [13d], D3 (two-graph, d = 2, over Q: all tested instances exact).

Theorem 4.1 (2) applies to A_Q and A_P for d ≤ 1. For d ≥ 2, Theorem 4.1 (1) applies to neither (no twin rule over ∅). Theorem 4.1 (3) applies to A_P for d = 2 if K_P has EPPA (Section 3.4); it does not apply to A_Q, whose age has no EPPA.

---

## 5. Computations

Program: `experiments/local-coefficients/examples/eppaq15b_checks.rs` (new, standalone, standard library only). A structure of K_Q or K_P on n points is a function on the set of slots (e, f), and all functions are members. Checks B and D use the following criterion.

**Lemma 5.1. PROVED.** A permutation g of the n points preserves some member of K_Q (of K_P) on these points if and only if, for every slot s whose g-orbit has length k, the power g^k (which maps s to itself) fixes some value of s: for K_Q, an orientation of f, that is, g^k fixes f pointwise; for K_P, a point of f.

*Proof.* If g preserves o, then g^k preserves o and maps s to s, so it fixes o(s). Conversely, choose one slot s in each g-orbit and a value o(s) fixed by g^k, and put o(g^i(s)) = g^i(o(s)) for 0 ≤ i < k. This is well defined and g-invariant, and every assignment is a member. ∎

Command (run in `experiments/local-coefficients`):

```
RAYON_NUM_THREADS=2 timeout 1200 cargo build --release --example eppaq15b_checks
RAYON_NUM_THREADS=2 timeout 1200 ./target/release/examples/eppaq15b_checks
```

Output (run of this session, 0.8 s):

```
A. K_Q on {z,a,b,*}: 64 structures, invariant under (a b): 0
A. PASS
B. K_Q, n = 4, direct: |Aut| -> number of structures: {1: 48, 3: 16}
B. K_Q, n = 4: cycle types of permutations preserving some structure: [[1, 1, 1, 1], [3, 1]]
B. K_Q, n = 5: cycle types of permutations preserving some structure: [[1, 1, 1, 1, 1], [3, 1, 1], [5]]
B. K_Q, n = 6: cycle types of permutations preserving some structure: [[1, 1, 1, 1, 1, 1], [3, 1, 1, 1], [3, 3], [5, 1]]
B. K_Q, n = 7: cycle types of permutations preserving some structure: [[1, 1, 1, 1, 1, 1, 1], [3, 1, 1, 1, 1], [3, 3, 1], [5, 1, 1], [7]]
B. PASS
C. K_P on {z,a,b,c,*}: 59049 structures, invariant under (a b c): 0
C. PASS
D. K_P, n = 5: cycle types preserving some structure: [[1, 1, 1, 1, 1], [2, 1, 1, 1], [2, 2, 1], [4, 1], [5]]
D. K_P, n = 5: element orders that occur: [1, 2, 4, 5]
D. K_P, n = 6: cycle types preserving some structure: [[1, 1, 1, 1, 1, 1], [2, 1, 1, 1, 1], [2, 2, 1, 1], [2, 2, 2], [3, 3], [4, 1, 1], [4, 2], [5, 1], [6]]
D. K_P, n = 6: element orders that occur: [1, 2, 3, 4, 5, 6]
D. K_P, n = 7: cycle types preserving some structure: [[1, 1, 1, 1, 1, 1, 1], [2, 1, 1, 1, 1, 1], [2, 2, 1, 1, 1], [2, 2, 2, 1], [3, 3, 1], [4, 1, 1, 1], [4, 2, 1], [5, 1, 1], [5, 2], [6, 1], [7]]
D. K_P, n = 7: element orders that occur: [1, 2, 3, 4, 5, 6, 7, 10]
D. PASS
E. control: structures satisfying P1 and P2 only: 64 (expected 64)
E. K_Q: structures on the three 4-sets {z,z',p,q} satisfying P1, P2, P3: 0 (of 2^18)
E. PASS
ALL: PASS
```

- Check A: Proposition 2.6, the obstruction to a twin rule over ∅ (no structure on {z, a, b, ∗} is invariant under (a b)).
- Check B: Proposition 2.7. The direct computation for n = 4 (all 64 structures, all 24 permutations) agrees with Lemma 5.1, and all automorphism groups have order 1 or 3. For n ≤ 7 every permutation that preserves a member has odd order.
- Check C: Proposition 2.8, the obstruction over ∅ (all 3^10 structures on {z, a, b, c, ∗}).
- Check D: Proposition 2.8, last claim, and data for Remark 2.9: members of K_P have automorphisms of every order up to 7 and of order 10; the excluded cycle types are those for which some power of g maps a 2-set to itself and acts on a disjoint 3-set as a 3-cycle (Lemma 5.1), for example (3, 1, 1), (3, 2) and (4, 3). So no small-order obstruction to EPPA of the kind of Proposition 2.7 appears.
- Check E: Example 3.1, the incompatibility of the three lifting conditions, with a control (two of the three conditions have 64 common solutions).

---

## 6. Open questions

1. (C36) Do EPPA, NA, LS and finitely many relations imply twin rules? Equivalently (Proposition 2.3): does every finite group H of automorphisms that fix S ∪ {z}, acting on a finite set C, preserve some twin structure on C ∪ {∗}?
2. Does K_P (relative pointing) have EPPA? A positive answer refutes C36.
3. Under EPPA, NA, LS and char F = 0, does the conclusion of Step 2 hold without twin rules? Does W = Ŵ^r hold for A_P (d ≥ 2)?
4. Does EPPA (with NA and LS) imply the lifting property (LP) of Definition 3.3, or at least its restriction to the pairs of suitable decompositions of the slices? Lemma 3.1 gives a necessary condition; Example 3.1 shows that it can fail for some families of pairs.
5. Via the generic order: [15a], C18, shows Ŵ^< = Ŵ^r whenever W = Ŵ^r (and cites [13a], Corollary 5.12, which Section 1 verifies). Does a positive answer in reading (R1) for A^< give W = Ŵ^r for A without [13a], C40?
