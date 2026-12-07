# 13a-check. Referee report on `proof/13a-eppa-method.md`

Status of this file: finished (run 1).

I checked every proof of the author's file step by step, against the definitions and lemmas of the note (`experiment.tex`, Chapters 3 and 4). I checked every citation in the downloaded texts. I reran the author's program, and I wrote an independent program, `experiments/local-coefficients/examples/check13a_independent.rs`. I did not edit the author's file or `experiment.tex`, and I ran no git command that changes the repository.

[A] denotes the author's file `proof/13a-eppa-method.md`. Paths `dl/...` are relative to `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/`.

**Summary.** No claim of [A] is wrong. Three claims need a small repair (C6, C11, C16): one sentence that says more than the proof gives, and two small gaps in proofs. Three further places need a one-word or one-sentence correction (nits N1 to N3). All computations reproduce, and my independent program confirms Proposition 5.1, Examples 3.6, 3.7, 5.13, Lemma 5.5 and the symmetrisation identities of Lemma 5.7.

## 0. Verdicts

| claim | verdict | reason |
|---|---|---|
| C1 | correct | The class of finite linear orders with pairwise distinct colours has only partial identities as partial isomorphisms, so C = B is an EPPA-witness. A simpler counterexample has finitely many relations: the class of substructures of one two-point chain a < b with P(a), ¬P(b) (Remark 4.1). |
| C2 | correct | Lemma 1.1: an automorphism of a finite linear order is the identity, and φ(a) = b ≠ a. |
| C3 | correct | Corollary 1.2: at most 2^n one-point types; pigeonhole; Lemma 1.1. |
| C4 | correct | Lemma 1.3 checked: h(a) > a gives a strictly increasing orbit; k ↦ k(a) is continuous into the discrete set A, so compact subgroups have finite orbits. |
| C5 | correct | Lemma 1.4: (O, ι) ↔ orbit of (a, b) is a bijection, and the sums agree term by term; for an ordered structure the permutation between an enumeration and the increasing enumeration is constant on a G-orbit of tuples. |
| C6 | correct after repair | The Section 0 statement (no averaging inside Aut(A/S), since its compact subgroups are trivial) is correct. One sentence of Section 1.4, and the headline of Section 6.1, say more: "Step 4 has no replacement by EPPA in reading (R1)" and "(R1): negative". Only characteristic 2 is decided. Repair 1. |
| C7 | correct | [EHKN] Theorem 1.1 (`dl/13a-ehkl/ehkl.txt` line 37), [09] Proposition 4.1 (A_3 case and its check in `09-check-2.md` Section 3), [R] Theorem 7.3, [G] Proposition 5.3: all say what is cited. I rechecked the 4-set argument for A_3. |
| C8 | correct | [KR] Definition 6.3 and Proposition 6.4 are at `dl/13a-kr/kr.txt` lines 1570 to 1595, as cited. The Hrushovski property of [KR] is EPPA (finitely many partial isomorphisms of a finite structure). |
| C9 | correct | Lemma 2.2 checked: the chain C_n, the extensions by EPPA and `lem:extension` (1), the union f_i, the finite orbits, and the compactness of the closure (pointwise limits map each C_n injectively, so bijectively, into C_n). |
| C10 | correct | Corollary 2.3 checked. Nit: the compactness of the closures uses the last paragraph of the proof of Lemma 2.2, not its statement. |
| C11 | correct after repair | [SS] Proposition 5.1 (lines 1116 to 1154), Proposition 5.3 (lines 1165 to 1176), Corollaries 1.9 and 5.2, [EHKN] Theorem 5.1 (line 368) and Introduction item (4) (line 73), [BHK] Theorem 1.1 (`dl/reducts-rg/rrg.txt` line 63): all as cited. The "PROVED for Aut(A/X)" part has a gap: the proof of [SS] starts with H_0 = Aut(A_0), which need not fix X. Repair 2. |
| C12 | correct (OPEN) | Nothing in the sources decides it. |
| C13 | correct | Lemma 2.4 checked: (1) by Haar averages and compactness of the space of probability measures; (2) a fixed point on the space of linear orders, then Lemma 1.3 (4); (3) a dense union of trivial groups gives G_X = {1}, which contradicts no algebraicity. |
| C14 | correct | Lemma 3.1: all four implications checked; J(v) is Γ-invariant, J(v) ⊆ I_Q, and χ on F v + J(v) is well defined and invariant. |
| C15 | correct | Lemma 3.2: Σ_x x(a) = (|P|/|O|) Σ_b b does not depend on a ∈ O. My program P3 confirms the instance q = 7 and seven further primes q ≡ 3 mod 4. |
| C16 | correct after repair | Theorem 3.3: P is a group of permutations of K·Y, while Lemma 3.2 needs a group of permutations of the orbit O. The image of P in Sym(O) works, since its order divides |P|. Repair 3. |
| C17 | correct | Corollary 3.4: Lemma 2.2 applied to the restrictions p_j of g_j to X ∪ a_0 puts Y into one orbit of a compact subgroup; in characteristic 0 every order is invertible. |
| C18 | correct | Corollary 3.5 checked: k^n(a) = a∘σ^n, so ord(σ) divides ord(x). The free action of ⟨σ⟩ on O gives p dividing |O|. Nit N1: the tuples must be injective (they are, in Setting 3.0). |
| C19 | correct | Example 3.6: χ = (coefficient sum)∘ℓ^(-1) is invariant and non-zero on V ⊆ I_Q. For 2-sets: the group x ↦ αx + β (α a non-zero square) of F_q, q ≡ 3 mod 4, has odd order q(q − 1)/2 and is regular on 2-subsets, since exactly one of ±1/(y − x) is a square. Program P3 and P6 confirm (P6: in Sym(5) on injective pairs over F_2, v = (0,1) + (1,0) is not in J(v); over F_3, F_5 it is). |
| C20 | correct | Example 3.7: the cone identities (a), the well-definedness (b) and the apex formula (c) checked by hand, including the case where the apex is an atom. Program P2 confirms φ_o(∂t) = [t ∈ R] for all triples t and all apexes o (33015 tests), and the cone identity. |
| C21 | correct | Example 3.8: EPPA witnesses with two classes of size |B|; π(v) − v has class sums ∓2 = 0; {a} and {b} support a class, ∅ does not. |
| C22 | correct | Proposition 3.9: Hahn–Banach, the compact set Y, the invariant measure and the averaged function f̄ checked; (g'v)(g b) = (g^(-1) g' v)(b). |
| C23 | correct (OPEN) | The supporting argument (no non-zero invariant χ on all of I_Q in characteristic 0) is correct: finitely many subgroups between Γ_(a_0) and Γ, and a non-zero subgroup of (F, +) in characteristic 0 has infinitely many subgroups. |
| C24 | correct | Section 4.1 and Lemma 4.1: twin rules are the fixed points; τ(D) = σ(τ(D)) for σ(D) = D. |
| C25 | correct | Lemma 4.2: the type t_D of (z, y) is constant along inclusions, hence constant; τ'(D) is one G_D-orbit by `lem:binary` and contains τ(D). |
| C26 | correct | Lemma 4.4: (t1) to (t4) and no algebraicity checked; the restriction of B(D', z) to D ∪ {∗} is B(D, z). |
| C27 | correct | Lemma 4.5 (a) to (d) checked; for the two-graph, a 4-set {∗, z, c, c'} contains 0 or 2 triples. |
| C28 | correct | Lemma 4.6: (y, p) and (y', p) are twin pairs over X, by the free twin y* and an isomorphism over X ∪ {y}; then [09] Lemma 1.7 (3) and Lemma 1.3 (2) (checked in `09-least-supports.md` lines 91 to 130). |
| C29 | correct | Lemma 4.7: R(a, b, c) = e_x(a, b) + e_x(b, c) + e_x(a, c) mod 2; the extension property of e_x through the two-graph of a graph with x isolated; primitivity via [09] Lemma 1.3. |
| C30 | correct | Table of Section 4.5 checked row by row (for M_δ: the configuration with d(y, z) ∈ {1, 2} is a metric space; for the rational Urysohn space: the constant distance r of Lemma 4.2 and a point c with d(z, c) < r/2). |
| C31 | correct | Lemma 4.8: z ⫝̸_(D') z by Existence, Symmetry, Monotonicity and Stationarity; (t1), (t2), (t4) and (t3) under (DM) checked. The free amalgamation SIR is [TZ] Example 2.2 (1)(c) (`dl/13a-tz/tz.txt` line 159). |
| C32 | correct | Lemma 4.9: τ(D) = {d(y, z) = δ}, τ(D_1) = {d(y, c) = 1, d(y, z) = 2}, disjoint for δ ≥ 3. [TZ] Example 2.2 (1)(b) (line 150) is the bounded Urysohn space with min{…, 1}; the integer version for M_δ is an analogy, as [A] says. |
| C33 | correct (OPEN) | — |
| C34 | correct | Proposition 4.10 (a) to (d) checked; i ↦ 2i mod 5 maps edges {i, i+1} to non-edges {2i, 2i+2} and non-edges {i, i+2} to edges {2i, 2i−1}; an element of Aut(R^±) that fixes two points is in Aut(R). |
| C35 | correct (CITED) | [BHK] Theorem 1.1 (`rrg.txt` lines 63 to 72): G^± has no EPPA. G^± is quantifier-free interdefinable with Age(R^±), so the partial automorphisms agree. |
| C36 | correct (OPEN) | — |
| C37 | correct | I searched Chapters 3 and 4 for "increasing" and "<". The only essential use outside `thm:kpt` is line 2428 of `lem:extraction`. Line 2885 (`lem:slice` (1)) is inessential. `lem:switches-exist` uses the order of {1, …, N} only. |
| C38 | correct | Proposition 5.1 recomputed by hand: all coarse coefficients of v at points, edges and ∅ vanish, v is supported on Q_3, α_v(y_0, y_1) = 1. Program P1 recomputes this with canonical forms of the pairs (a, b), and confirms that the coarse orbit at an edge merges the two centres while the refined orbits separate them. |
| C39 | correct | Lemma 5.3 (1) to (4): every coarse coordinate is a sum of refined coordinates; every refined coordinate is a sum of coordinates of the note for A^< at the increasing enumeration, with a map that depends only on the Aut(A^<)-orbit of the enumeration. |
| C40 | correct (OPEN) | — |
| C41 | correct | Lemma 5.4: I checked `lem:projections`, `lem:switch`, `lem:duo-orbit-one-pair`, `lem:cogs`, `lem:duo-orbit-exists`, `lem:product-ramsey`, `lem:switches-exist`, `lem:coefficient-spaces`, `lem:local-closure`, `lem:balanced-local`, `lem:slice`, `lem:support`, `lem:twin-rule-pairs`, `lem:twin-rule-cogs` and `lem:generic-slice-replacement`: none uses that tuples are increasing in an essential way. |
| C42 | correct | Lemma 5.5: c^K = mixed(a∘σ, b∘σ; σ^(-1)(K)). Program P4 confirms the formula on 400 random vectors for the pure set (m ≤ 4, m' ≤ m). |
| C43 | correct | Lemma 5.6 and the duo orbits Δ∘σ checked; w|_Q(a∘σ) = R_σ(w|_Q(a)) by (∗). |
| C44 | correct | Lemma 5.7: T_τ T_σ = T_(στ), T_σ(λ·cog(a, b)) = R_σ(λ)·cog(a∘σ, b∘σ). Program P5 confirms R_τ R_σ = R_(στ), the symmetry of S_λ and Σ_σ T_σ(λ·cog) = S_λ. |
| C45 | correct | Proposition 5.8: the classes of orbits, N_1 = {0}, and w_r ∈ N_(i+1) checked. |
| C46 | correct | Example 5.9: BLin = Cog for Inj_1 and Inj_2 by the explicit decomposition (author's check D reproduces); Ŵ^inj = symmetric vectors = ℓ(Lin binom(N, 2)) ≠ ℓ(I). |
| C47 | correct | Proposition 5.10: the multiplicity n_Ψ is the order of a pointwise stabiliser in Aut(A|a), so it divides |Aut(A|a)|. |
| C48 | correct | Theorem 5.11: Steps 1 to 3 transfer (Lemma 5.4 and the twin rule hypothesis); Step 4 is Corollary 3.4 with X = S and U = Cog_F(Q). |
| C49 | correct | Corollary 5.12 and its examples: EPPA ([SS] Corollary 5.2 with Proposition 5.3; Hrushovski via [KR] line 1596; [EHKN] Theorem 1.1), Lemmas 4.2, 4.4 to 4.7. |
| C50 | correct | Example 5.13: for d = 2 the refined and coarse coefficients agree; E = F, 0, F at 2-sets, points, ∅; Ŵ = Z, and ∂t ∉ W for t ∈ R. Program P2 checks the coefficients of ∂t. |
| C51 | correct (OPEN) | The sufficient conditions (i), (ii) of Section 5.6 are correct; for injective pairs of the pure set and p odd, AGL(1, 2^k) with ord_p(2) ∤ k gives (C_F) (program P3). |
| C52 | correct | `ehkl.txt` (arXiv:1812.11157v2) lists Evans, Hubička, Konečný, Nešetřil; `13b-eppa-counterexamples-check.md` confirms this from the arXiv metadata. A_3 has least supports for all lengths by [09] Proposition 4.1. |
| C53 | correct | All cited statements of [13b] exist and say what [A] states. Nit N3: [13b] Theorem 5.1 is over Q, not over every field of characteristic 0. |

## 1. Repairs

**Repair 1 (C6; [A] Section 1.4 and Section 6.1).**
In Section 1.4, replace the sentence "So Step 4 has no replacement by EPPA in reading (R1)." by:

> So the averaging method of Section 3 gives no replacement for Step 4 in reading (R1). Whether another argument gives the conclusion of `lem:fixed-classes` in reading (R1) in characteristic 0 is OPEN. For A_3 and d = 2, the conclusion of the conjecture holds in every characteristic different from 2 ([G], Proposition 5.3).

In Section 6.1, first item, replace "**negative.**" by:

> **negative in characteristic 2; OPEN in characteristic 0.**

*Reason.* The only failure in reading (R1) is in positive characteristic (A_3 in characteristic 2; T_p^< in characteristic p by [13b] Theorem 4.1). In characteristic different from 2, A_3 satisfies the conclusion for d = 2, and [13b] Theorem 5.1 shows that the cocycle mechanism gives no counterexample over Q. Lemma 1.3 excludes one method, not every method.

**Repair 2 (C11; [A] Section 2.3, item "Stabilisers").** Replace "start with a finite A_0 ⊇ X, and enumerate only the partial isomorphisms that fix X pointwise." by:

> start with a finite A_0 ⊇ X and with H_0 = {id_(A_0)} (the proof of [SS] takes H_0 = Aut(A_0), which need not fix X), and enumerate only the partial isomorphisms p with X ⊆ dom(p) and p(x) = x for every x ∈ X.

*Reason.* In [SS], H_(i+1) = ⟨φ(H_i ∪ {p_i})⟩. If H_0 = Aut(A_0) moves a point of X, then H_1 contains φ(h), which extends h and moves that point. With H_0 trivial, induction shows that every H_i fixes X pointwise, since φ(h) extends h and φ(p_i) extends p_i.

**Repair 3 (C16; [A] proof of Theorem 3.3).** Replace "Lemma 3.2, with the elements of K that induce the elements of P, gives v ∈ J(v)." by:

> Let P_O be the group of permutations of O that the elements of P induce. It is transitive on O, its order divides |P|, so |P_O| ≠ 0 in F, and each of its elements is induced by an element of K ≤ Γ. Lemma 3.2, applied to P_O, gives v ∈ J(v).

*Reason.* Lemma 3.2 is stated for a group of permutations of O, while P permutes the larger set K·Y.

**Nits (no change of content).**
- N1 (C18). In Corollary 3.5 (2), replace "Let Q consist of tuples" by "Let Q consist of injective tuples". For a tuple with repeated entries, a∘σ^n = a does not give σ^n = 1.
- N2 (C10). In the proof of Corollary 2.3, replace "its closure is compact by Lemma 2.2" by "its closure is compact by the last paragraph of the proof of Lemma 2.2, which uses only that the finite sets C_m (m ≥ n) are invariant under H_n and cover A".
- N3 (C53). In Section 6.4, last item, replace "in characteristic 0" by "over Q (its extension to other fields of characteristic 0 is not written in [13b]; see `13b-eppa-counterexamples-check.md`, C11)".

## 2. Notes on the checks

### 2.1 Sections 1 and 2 of [A]

- Lemma 1.1 and Corollary 1.2 are correct. Corollary 1.2 needs that A is infinite, which holds in the note.
- Lemma 1.4 (refined coefficients). For b̄ ∈ Q̃, the permutation σ with b̄ = b^<∘σ is the same for all b̄ in the G-orbit Q̃, since G preserves <. So I^r_d(Q̃) is I_d(Q) with renamed coordinates.
- Lemma 2.2. The f_i are bijections, because each restriction to C_n is a bijection of C_n and the C_n cover A. The closure K of H has the orbits of H, since K·a = H·a for the pointwise topology.
- [KR] Proposition 6.4 ("only if") uses Baire category; Corollary 2.3 replaces it by an explicit construction, and it is correct. The basic open sets {g ∈ G_X : g ⊇ p} are non-empty by homogeneity, so density follows.
- Lemma 2.4 (1). The stabiliser of μ is closed because g ↦ f∘g is continuous into C(Y) for a continuous action on a compact space.

### 2.2 Section 3 of [A]

- Lemma 3.1 (iv) ⇒ (ii): if v ∈ J(v) and χ vanishes on J(v), then χ(v) = 0. Correct.
- Corollary 3.4 is the main positive result of Section 3. I tried to refute it with the known failures: `eg:fixed-classes-fails` (A_1 has an order, so no EPPA), (N, E) with two classes in characteristic 0 (v = a − b fails the hypothesis, since π(v) − v has class sums ±2), injective pairs of the pure set in characteristic 0 (killed by the average over Sym(n)). None refutes it, as the proof predicts.
- Example 3.7 (c) when the apex o is an atom of z: z({o, x}) = deg_(z − z_o)(x) for x ≠ o, since deg_z(x) is even. Then the cone sum gives (z − z_o) + z_o = z. Correct.
- The remark after Example 3.7 on [Ev] Remark 2.12 (`dl/evans/evans.txt` line 598) is correct: f_o(e) = [e ∪ {o} ∈ R] is G_o-invariant, vanishes on W ⊆ Z ∩ ker φ, and f_o(∂t) = 1 for t ∈ R.

### 2.3 Section 4 of [A]

- Lemma 4.2 uses no algebraicity only to know that L(S, z) is non-empty (Step 2 of `lem:twin-rule-exists`, which uses neither the order nor extreme amenability).
- Lemma 4.4, no algebraicity: a point of τ(F) for z = a lies outside F and has the type of a over F ∖ {a} ⊇ X, by (t2).
- Lemma 4.6: the map that fixes X ∪ {y} and sends y* to p is an isomorphism, because tuples in X ∪ {y*} copy tuples in X ∪ {y} (free twin), tuples in X ∪ {p} copy tuples in X ∪ {y} (p has the type of y over X), and no relation tuple contains both y and y*, or both y and p.
- Proposition 4.10 (c): the direct argument with the classes {(x, y'') : E(x, y'') ↔ E(x, y)} is also correct: {x, y} and {x, y''} support the class, {x} does not, so a least support would lie in {x} and fail to support.
- Lemma 4.8: [TZ] Definition 2.1 is at `tz.txt` lines 56 to 95, as cited. [TZ] lines 182 to 186 state the upward property for examples 1(a), 1(b) and 1(c) with binary relations; [A] says "their examples", which is accurate up to this restriction.

### 2.4 Section 5 of [A]

- Proposition 5.1. In characteristic 2, E^c at a point is F × {0} (w_2 has c = 3 = 1), and E^c at ∅ is F; the vector v satisfies the stronger conditions (all these coefficients of v are 0), so v ∈ Ŵ^c over every field. In every field, α_v(y_0, y_1) = 1 ≠ 0, so v ∉ W.
- The independent report 13d (`13d-eppa-computations.md`, D4, D6, D9) agrees: the coarse failure at d = 3 is computed over F_2, F_3, F_5, Q; the refined reading fails for the random graph at d = 3 over F_2 (a 3-set with one edge has an automorphism of order 2, so Proposition 5.10 does not apply), and every tested refined instance is exact over F_3, F_5, Q. This is consistent with Corollary 5.12 and Section 6.3 of [A].
- Proposition 5.8, case m ≥ 1: all orbits of length m − 1 lie in classes with larger index, because the lengths do not increase; so `lem:balanced-local` applies.
- Proposition 5.10: the condition is needed only for d-sets; [A] states it for all sets with at most d points, which is stronger than necessary and correct.

## 3. Computations

### 3.1 Rerun of the author's program

```
cd experiments/local-coefficients && RAYON_NUM_THREADS=2 timeout 900 cargo run --release --example eppa13a_checks
```

Output (this run):

```
A. vector v: {[0, 1, 3]: 1, [0, 1, 4]: -1, [0, 2, 3]: -1, [0, 2, 5]: 1, [1, 2, 4]: 1, [1, 2, 5]: -1}
   alpha(y0,y1) = 1, alpha(y1,y0) = -1, max|c_y| = 0, max|e_y| = 0, total = 0
   w1: all alpha = 0: true; beta({7,8}) = 1; c_6 = 0
   w2: all alpha even: true; c_11 = 3; total = 3
A. PASS
B. 1000 cycles in 20 random two-graphs on 9 points: phi independent of the apex and of the presentation: true
B. PASS
C. i -> 2i mod 5 is an anti-isomorphism of the pentagon fixing 0: true
C. PASS
D. 200 random balanced vectors on injective pairs: decomposition into cogs with new points o1,o2 holds: true
D. PASS
E. group of order 21 (odd: true), transitive on the 21 2-subsets of F_7: true; averaging kills 100 random sum-zero vectors over F_2: true
E. PASS
ALL: PASS
```

This is identical to Section 7 of [A]. The vector v of check A is Σ_i (b_i^+ − b_i^−) with y_i = i and z_i = 3 + i, as in Proposition 5.1.

### 3.2 Independent program

File: `experiments/local-coefficients/examples/check13a_independent.rs` (new, standalone; written without reading `eppa13a_checks.rs`). Command:

```
cd experiments/local-coefficients && RAYON_NUM_THREADS=2 timeout 600 cargo run --release --example check13a_independent
```

Output (this run; the first run hung in P3 because of a bug in my random choice for q = 3, which I fixed before this run):

```
P1. v in Lin Q_3: true; w1 in W: true; coarse w1 at non-edge {7,8}: [1]; bad coarse coefficients of v at points/edges/empty: []; non-edges with non-zero coefficient: 6; alpha(0,1) = 1, alpha(1,0) = -1; refined at (0,1): [-1, 1]; coarse labels merge: true, refined labels differ: true
P2. phi_o(bd t) = [t in R] for all t and all apexes o (33015 tests), cone identity, 4-set condition, Example 5.13 coefficients: true
P3. q=3 order=3 odd=true regular=true avg=true; q=7 order=21 odd=true regular=true avg=true; q=11 order=55 odd=true regular=true avg=true; q=19 order=171 odd=true regular=true avg=true; q=23 order=253 odd=true regular=true avg=true; q=31 order=465 odd=true regular=true avg=true; q=43 order=903 odd=true regular=true avg=true; q=47 order=1081 odd=true regular=true avg=true; AGL(1,2^2) sharply 2-transitive: true; AGL(1,2^3) sharply 2-transitive: true; AGL(1,2^4) sharply 2-transitive: true; AGL(1,2^5) sharply 2-transitive: true; AGL(1,2^6) sharply 2-transitive: true; p=3: k<=12 with p not dividing 2^k-1: [1, 3, 5, 7, 9, 11]; p=5: k<=12 with p not dividing 2^k-1: [1, 2, 3, 5, 6, 7, 9, 10, 11]; p=7: k<=12 with p not dividing 2^k-1: [1, 2, 4, 5, 7, 8, 10, 11]; p=11: k<=12 with p not dividing 2^k-1: [1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12]; p=13: k<=12 with p not dividing 2^k-1: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]
P4. extraction formula of Lemma 5.5 for the pure set: 400 random tests, all equal: true
P5. R_tau R_sigma = R_(sigma tau), S_lambda symmetric, sum of T_sigma(lambda cog) = S_lambda: true
P6. Inj_2([5]) over F_2: v in J(v) = false; Inj_2([5]) over F_3: v in J(v) = true; Inj_2([5]) over F_5: v in J(v) = true; binom([5],2) over F_2: v in J(v) = true; binom([7],2) over F_2: v in J(v) = true
RESULT: P1 true P2 true P3 true P4 true P5 true P6 true
ALL PASS
```

What the parts test:
- **P1** (Proposition 5.1, C38, C39 (3)). In the random graph, the G-orbit of a pair (a, b) with b ⊆ a is the isomorphism type of (R|a, b), by homogeneity. The program computes the coarse coefficients from canonical forms of (R|a, b), and the refined ones from canonical forms of (R|a, b̄). It is exact, since only the sets in the support contribute.
- **P2** (Examples 3.7 and 5.13, C20, C50). Random two-graphs (two-graphs of random graphs) on 7, 9 and 10 points: the 4-set condition, φ_o(∂t) = [t ∈ R] for every triple t and every apex o (the ∂t span Z, so φ_o does not depend on o), and the cone identity of (a) and (c) for random cycles.
- **P3** (Example 3.6, Section 5.6, C15, C19, C51).
- **P4** (Lemma 5.5, C42). Switches of the pure set are transpositions (a_j b_j).
- **P5** (Lemma 5.7, C43, C44). Coordinates (O, ι) for the pure set, ι all injections.
- **P6** (finite analogue of Lemma 3.1 and Example 3.6). Sym(n) acting on injective pairs or on 2-sets of {0, …, n − 1}; J(v) computed from all n! elements.

## 4. Remarks

1. (C1) A counterexample to O1 with finitely many relations: let K be the class of the substructures of the structure ({a, b}, <, P) with a < b, P(a) and not P(b). Every partial isomorphism of a member of K is a partial identity, so K has EPPA (with C = B). It is a Fraïssé class with a finite limit. So O1 needs an infinite structure or isomorphic one-point substructures, as in Lemma 1.1 and Corollary 1.2 of [A].
2. (C17, C48) The positive results of [A] in characteristic 0 rest on Corollary 3.4. Its proof is short and I found no gap. Together with Proposition 5.8, Proposition 5.10 and Theorem 5.11, it gives Corollary 5.12 for the pure set, the random graph, free amalgamation classes and the generic two-graph.
3. (C36) [A] leaves open whether EPPA, no algebraicity and least supports imply twin rules. In characteristic 0 this hypothesis is the only gap between "EPPA, no algebraicity, least supports" and the conclusion of Corollary 5.12. I found no counterexample: R^± (Proposition 4.10) fails least supports and EPPA, as [A] says.
