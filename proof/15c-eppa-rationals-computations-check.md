# Check of 15c (EPPA over the rationals: exact computations)

Status of this file: run 2 (resumed after a restart), complete.

**Object of the check.** The report `proof/15c-eppa-rationals-computations.md` ("the report") and its program `experiments/local-coefficients/examples/eppaq15c_tests.rs` ("the program").

**Method.** (1) I checked by hand every proof of the report (Lemmas 1.1 to 1.6, Lemma 1.3 (2) in detail, Lemma 3.0, Remarks 2.2 and 2.3) against the definitions of `experiment.tex`. (2) I checked every citation in its source. (3) I reran the program on 43 commands of the report and on 3 commands with its default options (Section 4). (4) I wrote an independent program, `experiments/local-coefficients/examples/check15c_tests.rs`. It uses nothing from the crate or from the program: it has its own prime fields and rationals, row reduction, encodings of the reducts, keys, versions (from switching classes, checked against all structures of B), twin cogs (written from Lemma 1.5) and enumerations. It also computes a lower bound for W ∩ V_S that uses no theorem on B (method (L), Section 3.1). Raw logs: `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/15c-check/`.

**Summary.** No claim of the report is wrong. Every rerun count agrees with the report. My independent program confirms the printed examples, the absence of failures over Q in the tested families, and the controls. I found one overclaim (the last sentence of Remark 2.3 and one sentence of Section 2.1, about E12), one reproducibility error (the option `cogside=both` is missing from every `coef=cog` command of the tables), and two imprecise sentences. With the repairs of Section 5 all claims are correct. My program also computes a stronger form of the overclaimed sentence for the cog tests for pairs on the tested windows (Section 3.2).

---

## 0. Verdicts

| id | verdict | reason |
|---|---|---|
| E1 | correct | Proof of Lemma 1.1 checked (Section 1.1). My program computes the versions independently (all structures of B with the given reduct); the numbers agree with the report up to the stabiliser of the generator (Section 4.3). |
| E2 | correct | Lemma 1.2 checked (Section 1.2). Remark: a separating row exists in every non-exact instance by construction, so "no key 99" is automatic (nit N3). |
| E3 | correct | Lemma 1.3 (2) checked step by step (Section 1.3). Part (1) is [13b], Proposition 4.2, step 1; I read it, and `proof/13b-eppa-counterexamples-check.md` gives C8 the verdict "correct". |
| E4 | correct | `proof/09-check-judgement.md`, Section 0.2 (lines 42 to 58), items 1, 3, 4 say what the report says. The class of finite oriented graphs is closed under substructures and free amalgams, so B_O is in Setting 2.4a of [09] (line 167). [EHN], Theorem 1.2, is at `ehn.txt`, lines 156 to 159, as quoted. `proof/08-check-chapter4.md` exists. |
| E5 | correct | Lemma 1.5 checked, including the order argument and (sw1) to (sw3) (Section 1.4). |
| E6 | correct | Lemma 1.6 checked against `defn:balanced`, `lem:projections` (3), `lem:cogs`, `thm:criterion` and `prop:reconstruction` (Section 1.5). The table entry omits "A has no algebraicity", which Lemma 1.6 (3) states (nit N2). |
| E7 | correct | Rerun: all seven agreement rows of Section 1.4 are identical (counts and separation keys). The earlier counts are in [13d], lines 19, 97, 116, 156, 167, and [02], Section 10.6. Self-test rerun: "ALL PASS". |
| E8 | correct | COMPUTED claim reproduced by reruns, among them `run a3 0 2 4 6 coef=pm1` (2605056 instances) and `run a3 0 3 4 6 coef=pm1` (294912), all exact (Section 4.1). My program agrees: method (B) exact in every instance, the Ramsey-free method (L) confirms most instances, and the local-side fingerprint of `run a3 0 3 4 6 coef=pm1` agrees exactly (Sections 3.3, 3.4). The commands of the cog rows need `cogside=both` (repair R1). |
| E9 | correct | Rerun: 4032 of 4096 ({0: 4032}), 12208 of 335872 ({0: 12208}), 2164 of 13200 ({0: 2164}); F_3: 0 failures. |
| E10 | correct | Reruns of `run t3ord 0 2 4 5 coef=pm1` (6259194 instances) and `run t3ord 0 3 4 5 coef=pm1` (708588 instances, 401778 with a non-zero local side): all exact. My program agrees, and the local-side fingerprint of the second run agrees exactly (Sections 3.3, 3.4, 4.1). Cog commands need `cogside=both` (R1). |
| E11 | correct | Rerun: 6318 of 6561, 8991 of 9000, 30512 of 1458000, 3467 of 45000, all {0: ...}; F_2: 807003 instances, 0 failures. |
| E12 | correct after repair | The claim as restricted in the table (Example 2.1 and Observation 2.2.2) is correct; I redid both computations (Section 2). But Remark 2.3, last sentence, and Section 2.1 claim it for all failures, including the d = 3 failures, where φ_T (a function of pairs) is not defined. Repairs R2, R3. My program computes the stronger statement W ∩ V_S = Ŵ^A ∩ V_S ∩ ker φ_T for all cog tests for pairs and all S with 5 or 6 points, for A_3 and T_3^< (Section 3.2). |
| E13 | correct | Reruns of `run a3 2 3 0 8 ... nonzero=1` and `run t3ord 3 3 0 7 ... around=2` reproduce 0 failures (4800 and 52488 instances). The status OPEN for the general question is right. |
| E14 | correct | Lemma 3.0 checked (Section 1.6). |
| E15 | correct | The total 776716 is the sum of the refined rows of Sections 3.1 to 3.4 (I added them). Reruns of eight refined rows and my program (four families, 1280 instances, all exact) agree. |
| E16 | correct | Totals 257, 2832, 17 checked against the tables. Reruns of six coarse rows give identical counts and separation keys. Examples 3.1 to 3.3 verified by my program; `eppa13d_reducts rg4 0` reproduces the last instance of Example 3.3 (witness and f(u) = −2). |
| E17 | correct | Checked: [15a] check, C11 "correct" (line 25); [15b] check, "No mathematical claim of [15b] is refuted", no verdict "wrong"; [13b], Theorems 4.1, 4.3, Propositions 6.5, 6.6; [13a], Proposition 5.1, Corollary 5.12. Each tested outcome agrees with these results. |
| E18 | correct | OPEN is the right status: [15a] proves the case of extremely amenable point stabilisers (T_Γ^<), [15b] the case with twin rules; [13b], C12, and [15a], C16, remain open. |

Further findings that are not claims of Section 0: F1 (= R1), the missing option `cogside=both`; F2, an imprecise sentence after Lemma 1.6 (nit N1); F3, the table entry of E6 (nit N2); F4, "no key 99" (nit N3).

---

## 1. The proofs

### 1.1 Lemma 1.1 (versions)

The Aut(A)-translates of g are the vectors e(g) for the embeddings e of the A-structure on X into A: homogeneity of A extends every such e to an automorphism. Pulling back the B-structure along e and numbering the points by the order of B gives a version (Y, σ), and the embedding of Y into B has the same image vector. Conversely, an embedding of Y into B is an embedding of X into A, since the relations of A are quantifier-free definable in B. So the two sets of vectors coincide, and so do their spans. In the unordered case σ ranges over all bijections; the report says this correctly ("if A is ordered, σ is increasing").

### 1.2 Lemma 1.2 (the two sides)

(1) The local coefficient maps are linear and satisfy (πw)|_Q(πb) = w|_Q(b), and a local coefficient at a tuple not inside the support is 0. So E_Q is spanned by the local coefficients of the generators at their tuples of type Q. This also shows that only tuples c inside S give conditions on V_S.

(2) Two copies of S in A that carry the same numbering are related by some π ∈ Aut(A) (homogeneity of A). Since W is Aut(A)-invariant, W ∩ V_S does not depend on the copy, and so it does not depend on the B-structure chosen on S.

(3) W is Aut(B)-invariant, since Aut(B) ≤ Aut(A), so `lem:local-closure` gives W ⊆ Ŵ^B. A condition f of Ŵ^B vanishes on W, so f(u) ≠ 0 gives u ∉ W.

In the program (`instance`, lines 943 to 977), W ∩ V_S is the common kernel of the condition rows of B, and the witness u is a basis vector of Ŵ^A ∩ V_S outside this kernel. So some row has f(u) ≠ 0 in every non-exact instance, and the key 99 can never occur (nit N3; the claim is true but carries no information). The program asserts W ∩ V_S ⊆ Ŵ^A ∩ V_S in every instance, and `gap = a − b` would wrap if b > a; the largest gap in all logs of the report is 10 (I checked with grep), so no such wrap occurs.

### 1.3 Lemma 1.3 (2) (the reduct of the generic ordered oriented graph)

I checked each step. With e'(∗, y_0) = 0 and e'(∗, y) = e(y_0, y) − c'(∗, y_0, y): δe'(∗, y_0, y) = e'(y_0, y) − e'(∗, y) + e'(∗, y_0) = c'(∗, y_0, y). For y, z ∈ Y ∖ {y_0} the cocycle equation on (∗, y_0, y, z) reads c(y_0, y, z) − c(∗, y, z) + c(∗, y_0, z) − c(∗, y_0, y) = 0; it determines the value at (∗, y, z) from the other three, and δe' and c' agree on those. An antisymmetric Z/3-valued e' is an oriented graph, and every ordered oriented graph is in the age of B_O, so the one-point extension is realised. The age is K_(Z/3)^< by [13b], Lemma 3.2 (2). The unordered case is the same with any order <' on Y ∪ {∗}. The orientation convention (c or −c) does not matter: negation of Γ maps K_(Z/3) onto itself.

### 1.4 Lemma 1.5 (twin duo orbits)

Let j < k. The point b''_k lies directly above (below) a_k with respect to D_k, and D_k contains a_j and b''_j. The point a_k is not between a_j and b''_j, since b''_j lies directly above (below) a_j with respect to D_j ∋ a_k. If b''_k were between a_j and b''_j, then a_j or a_k would lie strictly between a_k and b''_k, or a_k would lie between a_j and b''_j; both are excluded. For k < j, b''_k ∈ D_j, and b''_j is directly above (below) a_j with respect to D_j. So b''_j and a_j lie in the same cut of E ∖ {a_j, b''_j}. The relations of b''_j and a_j to every b''_k (k ≠ j) agree with the relation of a_j to a_k, by the construction of b''_k and of b''_j. So p_j is a partial isomorphism of B. Its extension π_j fixes E ∖ {a_j, b''_j} ⊇ (D ∖ {a_j}) ∪ {b''_k : k ≠ j}, which gives (sw1) and (sw3); (sw2) is clear. The structure on a ∪ b'' is Z. `lem:duo-orbit-one-pair` (line 2023 of `experiment.tex`) gives the duo orbit for B, and then for A, since a switch with automorphisms of B is a switch with automorphisms of A. For the unordered structures of reading R2 the cogs serve only as generators; no claim of the report depends on duo orbits there.

### 1.5 Lemma 1.6 (the cog test)

The computation is the one in the proof of `thm:criterion` (line 2582), applied to W_Δ ⊆ Cog_F(Q) instead of Cog_F(Q). W_Δ is spanned by the cogs of the pairs in Δ, since cog(πa, πb) = π cog(a, b). E_Q = F by `lem:cogs` (1); E_(Q'') = 0 for the other orbits of m-tuples; for m' < m the entries of the local coefficients of w ∈ Lin_F Q are w_(Q, ι)(c) = w_ι(c), which vanish for balanced w (`lem:projections` (3)). So Ŵ_Δ is the set of v ∈ Lin_F Q with v_ι = 0 for every ι ∈ Inj(m', m), m' < m; this is BLin_F(Q) by `defn:balanced` and `lem:projections` (3). Item (2) is the chain BLin = Ŵ_Δ = W_Δ ⊆ Cog ⊆ BLin. Item (3) uses `thm:criterion`, (b) ⇒ (a), which is `prop:reconstruction` (line 2523); both need only the orbits for S = ∅, and `thm:criterion` assumes that A has no algebraicity, as Lemma 1.6 (3) states. A_3 and T_3^< have no algebraicity ([13b], Lemma 3.3 and Proposition 3.5).

### 1.6 Lemma 3.0 (coarse and refined closures)

Let b ⊆ a and b̄, b̄' two enumerations of b. A permutation of a that maps b̄ to b̄' is an automorphism of A|a by the hypothesis, and it extends to an element of Aut(A) that maps a onto a. So the orbit of (a, b̄) depends only on the orbit of the pair of sets (a, b), and the map from refined orbits at b̄ to coarse orbits at b is a bijection. Hence the refined local coefficient at b̄ is the coarse local coefficient at b, with the same index set, and the two families of conditions coincide. The applications are right: 3-sets of T are fixed by all permutations; chiral 3-sets of T_3 have the rotations as automorphisms; the path with two edges has automorphism group of order 2. In open question 3, a 4-set of T with exactly two triples in R has a setwise stabiliser of order 4.

---

## 2. Remarks 2.2 and 2.3 (E12)

**Example 2.1.** The pairs with an arc up are 03, 13, 04, 14, 24 (weight 1 in f); the pairs without arc are 01, 02, 12, 23, 34 (weight 2). So f(v) = Σ v(x, y)(2 − e(x, y)) = −Σ v − Σ v(x, y) e(x, y) in F_3. For balanced v (row and column sums 0 for increasing pairs), Σ v(x, y) e(q, y) = Σ_y e(q, y) Σ_x v(x, y) = 0, and in the same way for e(q, x); so Σ v(x, y) c(q, x, y) = Σ v(x, y) e(x, y), and f = −φ_T on balanced vectors. The witness u = (0,3) + 2(2,3) + 2(0,4) + (2,4) is balanced; φ_T(u) = 1 + 0 + 2 + 1 = 1 and f(u) = 1 + 4 + 2 + 1 = 2 in F_3. All as stated.

**Observation 2.2.2.** The printed f has the twelve pairs other than 15, 25, 35, the edges of the presenting graph. So f = Σ v − Σ v e = Σ v e = φ_T on balanced vectors over F_2, and f(u) = 1 + 1 + 1 + 0 = 1.

**Observation 2.2.4** (not part of E12). The 3-sets of the graph with edges 12, 16, 24, 34, 36, 46 that induce a path with two edges are {1,2,6}, {1,2,4}, {2,3,4}, {2,4,6}, {1,3,6}, {1,4,6}; the centre is the first point only for {1,2,6}. So f is the sum over the paths whose centre is not the first point, as stated.

My program confirms all four printed F_p failures of Section 2 (u ∈ Ŵ^A ∩ V_S, u ∉ W ∩ V_S, f a combination of the conditions of B, f(u) as printed; `check15c_tests examples`, Section 4.3).

**The overclaim.** The last sentence of Remark 2.3, "So the failures of the program are the obstruction of [13b], Theorems 4.1 and 4.3 (c), and nothing else in the tested windows", rests on two hand-checked instances. It is not proved for the other failures. For the failures at d = 3 (Observations 2.2.4 and 2.3.4, and the 2164 + 3467 + 11226 failures of the generic families) it does not even make sense as stated: φ_T of [13b], Theorem 2.5, is a function on vectors of pairs, and [13b], Theorems 4.1 and 4.3, concern d = 2. The same overclaim is in Section 2.1 ("every failure is separated by a condition at the empty tuple, and this condition is the cocycle functional φ_T ... (Remark 2.3)"). Section 4, item 4, restricts the statement to the cog tests for pairs; with the computation of Section 3.2 this restricted statement is correct on the tested windows. Repairs R2 and R3.

---

## 3. Independent computations

### 3.1 The program `check15c_tests`

Commands (run in `experiments/local-coefficients` after `cargo build --release --example check15c_tests`):
- `selftest`: for A_3, T_3^<, T, T_3, R and 2 to 5 points, the switching classes (resp. single structures for R) are exactly the fibres of the reduct map, computed from all structures of B. Output: every fibre agrees (log `mine.log`).
- `examples`: the printed failures and witnesses of the report (Section 4.3).
- `lower CASE FIELD D N TRIES WINDOWS EXTRA [seed] [around]`: cog tests with all twin cogs (both sides, no removal of duplicates) on random S; method (B) and method (L).
- `compare CASE FIELD D K N MAXGEN MAXS [seed] [ordered|refined|coarse] [windows] [extra]`: random generators with coefficients in {0, ±1}.
- `phi CASE N [MAXS]`, `aside CASE FIELD D K N` and `isocount CASE N` (Sections 3.2, 3.4, 4.3).

Method (L) uses no theorem on B: W ∩ V_S contains the span of the images of the generator under the embeddings of its support into finite windows S' ⊇ S of A, intersected with V_S. If its dimension equals dim(Ŵ^A ∩ V_S), the instance is exact without `cor:ramsey-main` for B.

### 3.2 The failures of the cog tests for pairs are exactly φ_T (COMPUTED)

`check15c_tests phi CASE N` takes all twin cogs of pairs (both sides) and all structures S with N points (switching normal form e(0, y) = 0), and computes Ŵ^A ∩ V_S and W ∩ V_S (method (B)). With φ_T(v) = Σ_(x<y) v(x, y) e(x, y) for the B-structure e on S, it tests W ∩ V_S = Ŵ^A ∩ V_S ∩ ker φ_T. Output (log `phi.log`):

```
phi A3 F_2 d = 2 | 16 twin cogs (both sides) | 64 structures S with 5 points | instances 1024 | not exact 896 (largest difference 1) | φ_T non-zero on Ŵ^A ∩ V_S: 896 | φ_T non-zero on W ∩ V_S: 0 | identity W ∩ V_S = Ŵ^A ∩ V_S ∩ ker φ_T holds: 1024 | unbalanced local-side vectors: 0
phi T3Ord F_3 d = 2 | 54 twin cogs (both sides) | 729 structures S with 5 points | instances 39366 | not exact 37908 (largest difference 1) | φ_T non-zero on Ŵ^A ∩ V_S: 37908 | φ_T non-zero on W ∩ V_S: 0 | identity W ∩ V_S = Ŵ^A ∩ V_S ∩ ker φ_T holds: 39366 | unbalanced local-side vectors: 0
phi A3 F_2 d = 2 | 16 twin cogs (both sides) | 1024 structures S with 6 points | instances 16384 | not exact 16128 (largest difference 1) | φ_T non-zero on Ŵ^A ∩ V_S: 16128 | φ_T non-zero on W ∩ V_S: 0 | identity W ∩ V_S = Ŵ^A ∩ V_S ∩ ker φ_T holds: 16384 | unbalanced local-side vectors: 0
phi T3Ord F_3 d = 2 | 54 twin cogs (both sides) | 59049 structures S with 6 points | instances 3188646 | not exact 3184272 (largest difference 1) | φ_T non-zero on Ŵ^A ∩ V_S: 3184272 | φ_T non-zero on W ∩ V_S: 0 | identity W ∩ V_S = Ŵ^A ∩ V_S ∩ ker φ_T holds: 3188646 | unbalanced local-side vectors: 0
```

(The commands are `phi a3 5`, `phi t3ord 5`, `phi a3 6`, `phi t3ord 6`; the last one took 555 s.)

The counts agree with the report: 37908 = 6 × 6318 and 16128 = 4 × 4032 (my program keeps the duplicate cogs, 54 = 6 × 9 and 16 = 4 × 4); the fraction of failures for T_3^< with 6 points, 3184272/3188646 ≈ 0.9986, agrees with the sample of the report (8991/9000). Consequence: in every such instance the quotient (Ŵ^A ∩ V_S)/(W ∩ V_S) has dimension at most 1, and every separating condition, restricted to Ŵ^A ∩ V_S = BLin_F(Q) ∩ V_S, is a non-zero multiple of φ_T. So for the cog tests for pairs on these windows the failures are the obstruction of [13b], Theorem 2.5, and nothing else.

### 3.3 Exactness over Q (COMPUTED)

Log `mine.log` (commands as above; "(B)" = method of the report reimplemented, "(L)" = Ramsey-free lower bound):

| command | instances | non-zero local side | (B) exact | (L) reaches the local side |
|---|---|---|---|---|
| `lower t3ord 0 2 5 10 6 22 21` | 540 | 540 | 540 | 540 |
| `lower t3ord 0 2 6 4 6 22 22` | 216 | 216 | 216 | 216 |
| `lower t3ord 2 2 5 4 6 22 26` (F_2) | 216 | 216 | 216 | 216 |
| `lower a3 0 2 6 10 4 14 23` | 160 | 160 | 160 | 160 |
| `lower a3 0 3 7 1 3 10 24 around` | 128 | 128 | 128 | 113 |
| `compare t3ord 0 2 4 5 60 6 31 ordered 6 22` | 360 | 360 | 360 | 349 |
| `compare a3 0 2 4 6 60 6 35 ordered 6 14` | 360 | 360 | 360 | 350 |
| `compare a3 0 3 4 6 30 6 37 ordered 4 10` | 180 | 178 | 178 | 26 |
| `compare t3ord 0 3 4 6 30 6 38 ordered 4 10` | 180 | 154 | 154 | 32 |
| `compare graph 0 3 4 6 40 8 32 refined 6 8` | 320 | 316 | 316 | 268 |
| `compare t3 0 3 4 6 40 8 33 refined 6 8` | 320 | 320 | 320 | 304 |
| `compare twograph 0 3 4 6 40 8 34 refined 6 8` | 320 | 320 | 320 | 320 |
| `compare t3 0 2 4 6 40 8 36 refined 6 10` | 320 | 320 | 320 | 320 |

So over Q, for these samples, my program finds no failure, and for most instances (all cog instances for pairs) exactness holds even without `cor:ramsey-main` for B. Where (L) does not reach the local side, the windows were too small. The program asserts in every instance that (L) is at most the dimension given by (B), and that the space given by (B) lies in Ŵ^A ∩ V_S; no assertion failed.

### 3.4 Fingerprints of the local side for A (COMPUTED)

`check15c_tests aside CASE FIELD D K N` enumerates, with its own code, all generators with coefficients in {0, ±1} up to sign on all structures of A with K points (every point in a d-set with a non-zero coefficient), and all structures S of A with N points, and computes dim(Ŵ^A ∩ V_S). It prints the number of instances with a non-zero local side and the sum of the dimensions; the report's program prints the same two numbers. Log `aside.log`:

| command | generators | instances | non-zero | sum of dimensions | report's program (rerun) |
|---|---|---|---|---|---|
| `aside t3ord 3 3 4 5` | 972 | 708588 | 399756 | 785709 | `run t3ord 3 3 4 5 coef=pm1`: 708588, 399756, 785709 |
| `aside a3 0 3 4 6` | 288 | 294912 | 292678 | 2275718 | `run a3 0 3 4 6 coef=pm1`: 294912, 292678, 2275718 |
| `aside t3ord 0 3 4 5` | 972 | 708588 | 401778 | 812127 | `run t3ord 0 3 4 5 coef=pm1`: 708588, 401778, 812127 |

The numbers agree exactly. (The mode `aside` is not meant for F_2: it then counts each generator twice, since −1 = 1.)

---

## 4. Reruns of the program

### 4.1 Reruns (logs `rerunA.log`, `rerunC.log`, `rerunD.log`, `rerunE.log`, `rg4.log`)

All with `RAYON_NUM_THREADS=2`. "=" means: instances, non-zero local side, not exact and separation keys identical to the report.

| command | result | report |
|---|---|---|
| `run a3 2 2 3 4`, `run a3 3 2 3 4`, `run a3 2 2 4 5`, `run twograph 2 2 4 6`, `run graph 2 3 4 6 local=refined`, `run graph 2 3 4 6`, `run graph 0 3 4 6 local=refined` | 64/14, 160/0, 20992/720, 512/42, 9204/2, 9204/260 {0: 31, 1: 128, 2: 101}, 25896/0 | = |
| `run a3 2 2 4 6 coef=pm1` | 335872, 12208 {0: 12208} | = |
| `run a3 2 3 4 7 coef=pm1 max-s=150 nonzero=1` | 13200, 13191, 2164 {0: 2164}; printed failure as in Observation 2.2.4 | = |
| `run a3 2 2 0 6 coef=cog cogside=both` | 4096, 4032 {0: 4032}; printed failure as in Observation 2.2.2 | = |
| `run a3 3 2 0 6 coef=cog cogside=both` | 4096, 0 | = |
| `run a3 2 3 0 8 coef=cog cogside=both max-s=300 nonzero=1` | 4800, 2504, 0 | = |
| `cogstat a3 0 3 6` | 32 cogs, each 8 of 1024 S non-zero | = |
| `run t3ord 3 2 0 5 coef=cog cogside=both` | 6561, 6318 {0: 6318}; printed failure = Example 2.1 | = |
| `run t3ord 3 2 0 6 coef=cog cogside=both max-s=1000` | 9000, 8991 {0: 8991} | = |
| `run t3ord 3 2 4 5 coef=pm1 max-gen=2000` | 1458000, 30512 {0: 30512} | = |
| `run t3ord 3 3 4 6 coef=pm1 max-gen=300 max-s=150 nonzero=1` | 45000, 37393, 3467 {0: 3467}; printed failure as in Observation 2.3.4 | = |
| `run t3ord 2 2 4 5 coef=pm1 max-gen=2000` | 807003, 0 | = |
| `run t3ord 3 3 0 7 coef=cog cogside=both around=2 max-s=400` | 52488, 17496, 0 | = |
| `run t3ord 0 2 4 5 coef=pm1` | 6259194, 6259194, 0 | = |
| `run t3 0 3 4 6 coef=pm1 local=coarse` / `local=refined` | 6840, 119 {0: 9, 1: 110} / 6840, 0; printed failure = Example 3.1 | = |
| `run graph 0 3 4 6 coef=pm1 local=coarse` | 25896, 202 {0: 95, 1: 25, 2: 82}; printed failure = Example 3.2 | = |
| `run t3 0 3 0 6 coef=cog cogside=both max-gen=4 local=coarse` / `local=refined` | 480, 149, 138 {0: 48, 1: 75, 2: 15} / 480, 23, 0 | = |
| `run graph 0 3 0 6 coef=cog cogside=both local=coarse` | 19968, 1472, 768 {0: 336, 1: 336, 2: 96} | = |
| `run graph 0 3 0 7 coef=cog cogside=both max-gen=40 max-s=300 local=coarse` | 12000, 2335, 1500 {0: 855, 1: 450, 2: 195} | = |
| `run graph 0 4 5 6 coef=pm1 max-gen=150 local=coarse` / `local=refined` | 23400, 9935, 6 {0: 2, 1: 4} / 23400, 9929, 0; printed failure = Example 3.3 | = |
| `eppa13d_reducts rg4 0` | coarse: dimensions 1 and 0, witness and f(u) = −2 as printed; refined: exact | = |
| `run t3ord 3 3 4 5 coef=pm1` | 708588, 399756, 11226 (111 sets) {0: 11226}; printed failure = Observation 2.3.4 | = |
| `run a3 0 3 0 8 coef=cog cogside=both max-s=300 nonzero=1` | 9600, 5008, 0 | = |
| `run a3 0 3 4 6 coef=pm1` | 294912, 292678, 0 | = |
| `run t3ord 0 3 0 7 coef=cog cogside=both around=2 max-s=400` | 52488, 17496, 0 | = |
| `run a3 0 2 4 6 coef=pm1` | 2605056, 2605056, 0 (the report prints "-" for the second number) | = |
| `run graph 0 4 6 7 coef=rand rand=1 max-gen=30 max-s=60 local=refined` | 1800, 1100, 0 | = |
| `run a3 0 3 4 6 coef=pm1 gens=2 max-gen=200 max-s=400` | 80000, 79998, 0 | = |
| `run t3ord 0 2 4 5 coef=pm1 gens=2 max-gen=1000` | 729000, 729000, 0 | = |
| `run twograph 0 3 0 7 coef=cog cogside=both local=refined` | 1728, 960, 0 | = |
| `run set 0 4 0 8 coef=cog cogside=both` | 1, 1, 0 | = |
| `run t3 0 3 0 6 coef=cog cogside=both max-gen=40 seed=11 local=refined` | 4800, 225, 0 | = |
| `run t3ord 0 3 4 5 coef=pm1` | 708588, 401778, 0 (1204 s) | = |

### 4.2 The option `cogside` (repair R1)

The program's default is `cogside=above` (line 901 of the program). Every `coef=cog` run of the report's logs used `cogside=both` (I listed them with grep in `scratchpad/15c/*.log`), and the script `scratchpad/15c/summ.py` deletes " cogside=both" from the commands when it builds the tables. The counts differ without the option:

| command as printed in the report | with the default (rerun) | in the report |
|---|---|---|
| `run a3 0 1 0 6 coef=cog` | 1 generator set, 1024 instances | 2, 2048 |
| `run a3 0 2 0 6 coef=cog` | 4, 4096 | 4, 4096 |
| `run a3 0 3 0 6 coef=cog` | 16, 16384 (128 non-zero) | 32, 32768 (256 non-zero) |

With `cogside=both` the rerun gives the report's numbers (2, 2048 for d = 1). So the printed commands do not reproduce the printed counts for d = 1 and d = 3. No conclusion changes: the runs were made with both sides.

### 4.3 Other checks

- Printed examples (`check15c_tests examples`, log `mine.log`). For Example 2.1, Observations 2.2.2, 2.2.4 and 2.3.4, and Examples 3.1 (coarse) and 3.3 (coarse): u ∈ Ŵ^A ∩ V_S, u ∉ W ∩ V_S, the printed f is a combination of the conditions of B, and f(u) is the printed value. The dimensions are those of the report (3 and 2; 6 and 5; 14 and 13; 3 and 2; 3 and 0; 1 and 0). For Example 3.2 (coarse), u (scaled by 2) is in Ŵ^A ∩ V_S and not in W ∩ V_S, with dimensions 7 and 3. With refined keys, Examples 3.1 to 3.3 are exact.
- Versions. My program counts pairs (σ, Y): 648, 24 and 120 for Examples 3.1, 3.2, 3.3; the report counts distinct vectors: 324, 3 and 30. The ratios 2, 8 and 4 are the orders of the stabilisers of the generators (for Example 3.2 the automorphism group of the perfect matching on 4 points, of order 8; for Example 3.3 the group generated by (2 4) and (1 3)).
- Numbers of isomorphism types (`check15c_tests isocount`, log `isocount.log`): T_3: 1, 1, 1, 2, 4, 14, 120 for 0 to 6 points; T: 1, 1, 1, 2, 3, 7, 16, 54 for 0 to 7 points; graphs: 1, 1, 2, 4, 11, 34, 156. These agree with Section 1.4 and Section 3 of the report.
- Generator counts. For 4 points and coefficients in {0, ±1} up to sign, covering all points: 318 vectors for d = 2 (from the 41 edge covers of K_4) and 36 for d = 3. With 8 structures of A_3 and 27 of T_3^< on 4 points: 2544, 288, 8586, 972, as in the tables; over F_2: 41 × 8 = 328, 11 × 8 = 88, 41 × 27 = 1107.
- Sums. The totals of Section 3.5 (20110; 470016 and 14742; 66840 and 14040; 149184 and 41784; total 776716) and of the coarse failures (257, 2832, 17), and 5008 + 4848 + 5392 + 4560 = 19808 in Section 2.2, are correct.

---

## 5. Repairs (exact new text)

**R1 (reproducibility of the cog rows; Sections 2.2, 2.3, 3.1 to 3.4).** In Section 1.3, replace the item

> - `cog`: the cogs of the twin duo orbits of Lemma 1.5, for all structures Y, all choices ε and both sides (duplicates removed);

by

> - `cog`: the cogs of the twin duo orbits of Lemma 1.5, for all structures Y, all choices ε and both sides (duplicates removed). Both sides require the option `cogside=both`; the default of the program is `cogside=above`. Every run with `coef=cog` in this file was made with `cogside=both`, and the tables omit this option. Without it the counts differ for d = 1 and d = 3 (for example, `run a3 0 3 0 6 coef=cog` then gives 16 generator sets and 16384 instances instead of 32 and 32768).

**R2 (Remark 2.3, last sentence).** Replace

> So the failures of the program are the obstruction of [13b], Theorems 4.1 and 4.3 (c), and nothing else in the tested windows.

by

> So these two failures are the obstruction of [13b], Theorems 4.1 and 4.3 (c). For all cog tests for pairs and all S with 5 or 6 points (A_3 and T_3^<), the check of this file computes W ∩ V_S = Ŵ^A ∩ V_S ∩ ker φ_T in every instance (`check15c_tests phi`, `proof/15c-eppa-rationals-computations-check.md`, Section 3.2); so there the failures are this obstruction and nothing else. For the failures of the generic families this is not checked. At d = 3 the functional φ_T is not defined, since it is a function of pairs; what separates the d = 3 failures at c = ∅ is not analysed here.

**R3 (Section 2.1, second sentence).** Replace

> every failure is separated by a condition at the empty tuple, and this condition is the cocycle functional φ_T of [13b], Theorem 2.5, on balanced vectors (Remark 2.3).

by

> every failure is separated by a condition at the empty tuple; for the cog tests for pairs this condition is, on balanced vectors, ±φ_T, the cocycle functional of [13b], Theorem 2.5 (Remark 2.3).

**R4 (table entry E12, optional).** Replace the status "PROVED for Example 2.1 and Observation 2.2.2" by "PROVED for Example 2.1 and Observation 2.2.2; for all cog tests for pairs and all S with 5 or 6 points COMPUTED in the check file, Section 3.2".

**Nits.**
- N1 (Section 1.2, after Lemma 1.6). The phrase "since by `thm:criterion` they decide the conclusion for all W at once, up to the size of S" is not justified as written: the proof of `prop:reconstruction` uses vectors of W whose supports leave S, so exact cog tests on all S with n points give no conclusion about W ∩ V_S = Ŵ ∩ V_S for other W and S with n points. New text: "since, by Lemma 1.6 (3) and `thm:criterion`, exact cog tests on all finite S would decide the conclusion for all W at once."
- N2 (table entry E6). Add "if A has no algebraicity" before "exact cog tests", as in Lemma 1.6 (3).
- N3 (Section 2.1). The sentence about the key 99 is true but automatic: W ∩ V_S is the common kernel of the condition rows of B, so a non-exact instance always has a separating row. New text: "By construction, every non-exact instance has a separating function f (Lemma 1.2 (3)): W ∩ V_S is the common kernel of the conditions of B, and the witness u lies outside it."
