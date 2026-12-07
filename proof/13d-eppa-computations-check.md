# Check of 13d-eppa-computations.md

Status: run 2, complete (run 2 completed the table of Section 3.2, added Section 3.3, three more reruns, and the repairs R7, R8, R9). Referee report on `proof/13d-eppa-computations.md` ([13d]). I did not edit [13d].

**Method of the check.** (1) I checked by hand every proof of [13d] (Lemmas 1.1, 1.2, 1.3, 4.1, Proposition 5.1, Remarks 5.2, 5.3) and the argument "a failure needs no theorem". (2) I read the program `examples/eppa13d_reducts.rs` in full. (3) I reran the self-test, the four controls, `o6`, `rg3 F`, `rg3b F`, `rg4 F` for F = 2, 3, 5, 0, and 26 runs of the tables in run 1 and 3 more in run 2. (4) I wrote an independent program, `examples/check13d_independent.rs`. It uses nothing from the crate: it has its own prime fields, linear algebra, canonical forms, keys, enumerations of isomorphism types and generators, and versions. It also computes a *lower bound* for W ∩ V_S that uses no theorem (Section 3.2). (5) I checked each citation in the downloaded texts.

All logs are in `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/13dcheck/` (run 1: `controls.log`, `special.log`, `rerun.log`, `rerun2.log`, `indep.log` to `indep4.log`; run 2: `unres1.log`, `single1.log` to `single3.log`, `indep5.log`, `rerun3.log` to `rerun5.log`; this folder may be cleared). All commands run in `experiments/local-coefficients` with `RAYON_NUM_THREADS=2`.

## 0. Verdicts

**Summary.** No mathematical error was found. Every proof is correct. Every rerun reproduces the numbers of [13d] exactly, and the independent program reproduces every count that it was run on (Section 3). Proposition 5.1 (the new failure for the random graph over F_2, d = 3) is correct; I checked it by hand and with the independent program, which uses all enumerations of every subset and no lemma of [13d]. The repairs concern citations and the precision of some sentences: [SS], Corollary 1.9 does not state EPPA (R1); EPPA of the pure set is not at [KR], line 1596 (R2); "the failing step is `lem:fixed-classes`" is proved only for (O6) and Proposition 5.1 (R3, R4); some scope statements in D10, D13 and in the summary are slightly too wide (R5, R6, R9); Section 0 of [13d] says "all generators" over Q, but over Q only the coefficients 0, ±1 were used (R7); and the switching step of Section 6, item 3, changes the count by one local coefficient, not by twice one (R8). The exact instances rely on `cor:ramsey-main` for B, as [13d] says. My theorem-free lower bound never contradicts them. With extensions by 14 to 16 points it determines W ∩ V_S without any theorem for every sampled instance of the random graph and the two-graph (this proves exactness of the sampled exact instances, and the failures of D6 and D14), and for 164 of 199 sampled instances of the K_3-free graph (Sections 3.2, 3.3). One exact instance needs more than 12 auxiliary points (Section 3.3).

| id | verdict | reason |
|---|---|---|
| D1 | correct | Rerun: identical output (64/14, 160/0, 20992/720, 81920/0). The numbers are those of `proof/02-gaps.md`, lines 716, 717, 731. |
| D2 | correct | Rerun of `o6`: identical (dimensions 1, 0 and 3, 2; f = {1,2} at c = ∅). I checked (O6) by hand (Section 1.4). |
| D3 | correct after repair | Reruns of three rows identical (F_2 K = 4 N = 7: 1728/156; F_3 and Q K = 4 N = 6: 2672/0). Independent program: same counts for these rows. Both rows with 5-point generators were also rerun (F_2 N = 7: 33912/2528; F_3 N = 6: 270368/0, run 2): identical. Theorem-free lower bound: L = Ŵ^A for all 267 sampled F_3 instances (Section 3.3). Over Q only generators with coefficients 0, ±1 were run; Section 0 does not say so (repair R7). |
| D4 | correct | Rerun of `rg3 F`, F = 2, 3, 5, 0: identical. Note: the program also reports "refined: exact" over F_5 and Q, so the parenthesis "(over F_2 and F_3, the fields tested)" understates what `rg3` does. |
| D5 | correct | Rerun of `rg4 F`: identical (coarse: exact over F_2, dimensions 1, 0 over F_3, F_5, Q; refined: exact over all four). |
| D6 | correct | Every step of Proposition 5.1 checked by hand (Section 1.2). Rerun of `rg3b 2`: identical. Independent program (`prop51`): dim Ŵ^A = 1 for coarse and refined keys (refined conditions at all 6 enumerations of every 3-set), dim Ŵ^B = 0, the same witness u, h(u) = 1, h = 0 on the 3 versions, lower bound 0. |
| D7 | correct | The proof uses only adjacency inside the triangle-free sets X and S and the universality of the generic order expansion; it transfers to K_n-free graphs, n ≥ 3. Both programs find exactly one refined failure for the K_3-free graph with 4-point generators over F_2, and it is the instance of D6. |
| D8 | correct | The exchange argument of Remark 5.2 is correct; it also works for an order on any finite superset of the points of the support, which gives linearity (Section 1.3). |
| D9 | correct after repair | What is proved: the function φ that separates u also shows that the conclusion of `lem:fixed-classes` fails for Γ = Aut(R), X = ∅ and Q = the 3-sets of type K (Remark 5.3 with [13a], Lemma 3.1 (iv), both checked). The sentence "D6 and (O6) are failures of the conclusion of `lem:fixed-classes`" identifies two different statements. Repair R3. |
| D10 | correct after repair | Counts reproduced for all rows that were rerun (random graph and K_3-free graph with 4-point generators; K_3-free graph over F_2 with 5-point generators, 211 of 142,690; random graph over F_2 with 5-point generators, 1308 of 1,535,040; K_3-free graph over F_3, sample of 3000 generators, 114000/0, run 2). Two scope errors: the 5-point samples over F_5 and Q exist only for the random graph (the K_3-free graph has a 5-point sample only over F_3); "the instance of D6 and its complement" holds for the random graph, while the K_3-free graph has only the instance of D6. Repair R5. Also R7 (Q). |
| D11 | correct | Reruns (graph F_2, F_3, Q coarse; independent: graph F_2, F_3 coarse, K_3-free F_2 coarse) reproduce 260, 204, 202 and 36. |
| D12 | correct after repair | The totals 2,513,932 and 1,340,784 are the sums of the table rows (I added them). Rerun of `run k3free 2 2 5 6`: the total number of generators is indeed 3000 (not a sample). Over Q only coefficients 0, ±1 (R7). |
| D13 | correct after repair | Reruns of `run set 2 3 5 7` and `run set 3 3 5 7`: identical. Independent program, F_2, d = 3, K = 5: 29 generators, all exact, and for all 29 the lower bound equals Ŵ^A, so these instances are exact without any theorem. Scope: for d = 4 over F_3 the 6-point generators are a sample (3000 of 12784), over F_5 only K ≤ 5, and over Q only coefficients 0, ±1 (repairs R7, R9). |
| D14 | correct after repair | Reruns of `run twograph 2 3 4 7` (coarse and refined: 648/10), `run twograph 3 3 4 7 local=refined` (1674/0) and `run twograph 2 3 5 6 local=refined` (12640/26): identical. Independent program: 648/10 for both keyings; for all 10 failures the theorem-free lower bound gives W ∩ V_S = Ŵ^B (Section 3.3). Over Q only coefficients 0, ±1 (R7). |
| D15 | correct after repair | Rerun of `run hypergraph 2 3 4 6 local=refined`: 46992/0. The total 9,462,480 is the sum of the Appendix lines (I added them). Over Q only coefficients 0, ±1 (R7). |
| D16 | correct | Lemma 4.1 checked (Section 1.5). Reruns of `run equivalence 2 1 2 5` (14/6), `3 1 3 5` (49/6), `0 1 3 5` (49/0): identical. |
| D17 | correct | Reruns: "methods compared 110" and "methods compared 12", with 4 failures in the second run. |
| D18 | correct | Rerun of `run graph 2 4 5 6 local=refined`: 420 generators, 65520 instances, all exact (identical). Rerun of `run graph 3 4 5 6 local=refined` (run 2): 1568 of 1568 generators, 244608 instances, all exact (identical). The F_5 row (a sample, 1491 s) was not rerun. |
| D19 | correct | Checked in the texts: Evans, Theorem 2.8 (`evans.txt`, line 508) and Remark 2.10 (line 575); [KPT], Theorem 6.6 (line 1338) and Corollary 6.8 (line 1382); `proof/09-check-judgement.md`, Section 0.2, items 1, 3, 4. |
| D20 | correct after repair | The facts are true, but two places are wrong. [SS], Corollary 1.9 states a dense locally finite subgroup, ample generics and the small index property, not EPPA; EPPA for free amalgamation classes is [SS], Corollary 4.6 (or Corollary 1.9 with Proposition 5.3, as [13a] cites). [KR], line 1596 is about finite graphs; EPPA for finite sets is trivial. [EHKN], Theorem 1.1 (`ehkn.txt`, line 37) and [KR], line 1596 (graphs) are correct. Repairs R1, R2. |
| L1.1 | correct | Checked (Section 1.1). The program's `versions` implements exactly this lemma. |
| L1.3 | correct | Checked (Section 1.1). The independent program imposes the conditions at all enumerations and gets the same counts. |

## 1. The proofs

### 1.1 Lemmas 1.1, 1.2, 1.3

*Lemma 1.1.* The Aut(A)-translates of g are the images e(g) under the embeddings e of X into A (homogeneity of A). Each such e, with the structure of B pulled back and the points numbered by the order of B, is an embedding of a version. Conversely an embedding of B preserves every quantifier-free definable relation, so it is an embedding of the reduct. Correct.

*Lemma 1.2.* E_Q = {w|_Q(c) : w ∈ W, c ∈ Q} is the image of W under a linear map (for one fixed c ∈ Q, by transitivity), and (πw)|_Q(πc) = w|_Q(c). So E_Q is spanned by g|_Q(c) for c ∈ Q, and these vanish unless c ⊆ X. Correct.

*Lemma 1.3.* The map Ψ ↦ Ψσ = {(a, b̄ ∘ σ) : (a, b̄) ∈ Ψ} is a bijection of orbits, v_(Ψσ)(b̄ ∘ σ) = v_Ψ(b̄), and E at the orbit of b̄ ∘ σ is the image of E at the orbit of b̄. Correct.

*"A failure needs no theorem."* The printed function f is a form that vanishes on E_Q^B at one tuple c, composed with the local coefficient map. Since W ⊆ Ŵ^B for every Aut(B)-equivariant W (`lem:local-closure`), f vanishes on W. Correct. The claim u ∈ Ŵ^A needs a correct A-side computation; the independent program confirms the A-side (Section 3).

*Scope (Section 1.1).* If u ∈ Ŵ ∖ W, then finitely many elements of W span all the (finite-dimensional) spaces E_Q; their equivariant span W_0 has Ŵ_0 = Ŵ ∋ u and W_0 ⊆ W ∌ u. Correct, and the order is not used.

### 1.2 Proposition 5.1

I checked every step.

- Every 3-subset of a perfect matching on 4 points contains exactly one edge, so g and u are supported on type K.
- Step 1. The values of g are: at an enumerated edge (0, 2), 2 = 0, so E^r = 0; at the non-edge (0, 1), α_g(0, 1) = 1 (set {0,1,2}) and α_g(1, 0) = 1 (set {0,1,3}), so E^r = F·(1, 1); at a point, e = 2 = 0 and i = 1 for each of the 4 points, so E^r = F·(0, 1); at ∅, 4 = 0.
- Step 2. The 10 type-K sets of S are the 5 sets "edge of C plus the opposite point" and the 5 sets "edge of C plus 5". Each edge lies in 2 of them; a diagonal {x, y} has α_u(x, y) = α_u(y, x) = 1; α_u(x, 5) = 2 = 0 and α_u(5, x) = 0; e_x(u) = 4 = 0 for x ∈ C and e_5(u) = 0; Σ u = 10 = 0. All conditions hold. The coarse conditions are implied (refined closure ⊆ coarse closure, [13a], Lemma 5.3 (1), checked: the coarse coefficients are linear images of the refined ones).
- Step 3. For the three orderings of the matching, h takes the values (0, 0, 0, 0), (1, 0, 0, 1) and (0, 1, 1, 0) on ({0,1,2}, {0,1,3}, {0,2,3}, {1,2,3}); all sums are even. For u with 0 < 1 < ... < 5, h = 1 exactly on {0,1,2}, {1,2,3}, {2,3,4}; so f(u) = 1. Since W is spanned by the vectors e(g) and h(e(a)) depends only on the ordered graph on e(X), f vanishes on W.

### 1.3 Remarks 5.2 and 5.3

*Remark 5.2.* Exchanging two neighbours p, q of the order changes h only on sets containing p and q. If pq is an edge, the third point lies in the support, so it is not between p and q in either order. If pq is a non-edge, h changes exactly on the sets {p, q, r} with r adjacent to exactly one of p, q; the change is α_v(p, q) + α_v(q, p) = 0 on Z_K. The same argument works for an order on any finite set that contains the points of the support; so φ is well defined and linear, and Aut(R)-invariant. g ∈ Z_K and φ(g) = 0, so W ⊆ W' and Ŵ^r ⊆ Ŵ'^r ∋ u, while φ(u) = 1. Correct.

*Remark 5.3.* V = Z_K ∩ {Σ v = 0} lies in I_Q, it is Aut(R)-invariant, u ∈ V and φ(u) = 1. [13a], Lemma 3.1 ((i) ⇔ (iv)) is correct (I checked its proof). So the conclusion of `lem:fixed-classes` fails for Γ = Aut(R), X = ∅ and the orbit Q of type-K 3-sets. Correct. The last sentence (f_< is a linear combination of the coordinates of the local coefficient at ∅ of the note for R^<) is correct.

### 1.4 (O6) (D2)

For d = 2 and T: the coordinate at a point is deg_v(x) (Aut(T) is 2-transitive, so one orbit of pairs), and for W ∌ 0 inside ker ∂ we get E = 0 at points, E = F at 2-sets and E = F at ∅ (Σ ∂t' = 3 = 1). So Ŵ = ker ∂. A triangle t ∈ R has φ(∂t) = 1, so ∂t ∉ W = ker φ ∩ ker ∂. The program's W is the smaller subspace generated by ∂t' (t' ∉ R); its closure contains ∂t, and ∂t ∉ ker φ ⊇ W. Both statements are correct. In terms of B: every presentation of t' has 0 or 2 edges and every presentation of t has 1 or 3 edges, so the edge count modulo 2 separates.

### 1.5 Lemma 4.1 (D16)

(1) The EPPA witness C (m classes of size m) is correct: a partial isomorphism maps classes into classes and distinct classes to distinct classes, so it induces a partial injection of classes, which extends to a permutation of the classes of C, and each class map extends to a bijection. (2) No algebraicity is clear; Aut(A) preserves E, so it is not primitive, and `proof/09-least-supports.md`, Lemma 1.3 (1) (least supports imply primitivity; checked) gives no least supports. (3) For d = 1 the coefficient at x is v(x) and at ∅ it is Σ v; E = F at points and E = 0 at ∅; so Ŵ = {Σ v = 0} and x − z (different classes) is in Ŵ ∖ W. Correct.

## 2. The program `eppa13d_reducts.rs`

I read the whole program. I found no error.

- `canon`: the minimum over the relabellings that sort the points by an isomorphism invariant; isomorphic marked structures give the same set of relabellings. Correct.
- `Keying::key`: coarse = canonical form of the structure on a with b marked (the orbit of (a, b), by homogeneity); refined = the structure on a with b̄ first and the minimum over the orders of the other points (the orbit of (a, b̄)); note = the ordered structure on a and the positions of c. Correct.
- `local_spaces` implements Lemma 1.2; `constraints` imposes, at each site, all linear forms that vanish on E (an orbit without data gives E = 0, so all coordinates must vanish); `closure` is the common null space. Correct.
- `prepare` with refined keys uses one enumeration per set (Lemma 1.3), and `local_spaces` uses all enumerations. Consistent.
- `generators_on`: normalised first coefficient, full support, minimal under Aut(X) and scalars. `versions`: all relabellings and all structures of B in the fibre. Correct.
- `instance` asserts W ∩ V_S ⊆ Ŵ^A ∩ V_S; the assertion never failed in my reruns.
- The separating size |c| is computed for one witness u. When the difference of the dimensions is 1 (all failures in the refined and two-graph runs that print it), the statement "separated at c = ∅" does not depend on the witness.

## 3. Computations

### 3.1 Reruns of the author's program

Binary `./target/release/examples/eppa13d_reducts` (built from the current source; `cargo build` reported no change).

| command | result | [13d] |
|---|---|---|
| `selftest` | ALL PASS (counts 1,1,2,4,11,34,156; 1,1,2,3,7,14,38; 1,1,1,2,3,7,16; 1,1,2,3,5,7,11; 1,1,1,2,5,34) | same |
| `run a3 2 2 3 4`, `run a3 3 2 3 4`, `run a3 2 2 4 5`, `run ordgraph 3 2 3 5` | 64/14, 160/0, 20992/720, 81920/0 | same |
| `o6` | dimensions 1, 0 and 3, 2; f = {1,2} | same |
| `rg3 F`, F = 2, 3, 5, 0 | coarse not exact (1, 0), refined exact, all four fields | same (refined: [13d] names only F_2, F_3) |
| `rg3b F` | F_2: coarse and refined not exact (1, 0), the witness u and f of Prop. 5.1; F_3, F_5, Q: coarse (5, 1), refined exact | same |
| `rg4 F` | coarse: F_2 exact, F_3, F_5, Q (1, 0); refined exact | same |
| `run twograph 2 2 4 7` / `3 2 4 6` / `0 2 4 6` | 1728/156; 2672/0; 2672/0 | same |
| `run twograph 2 3 4 7` (coarse, refined) / `3 3 4 7 local=refined` | 648/10, 648/10; 1674/0 | same |
| `run graph 2 3 4 6` (coarse, refined) | 9204: 260 (6 gens), 2 (2 gens) | same |
| `run graph 3 3 4 6` (coarse, refined) | 25896: 204, 0 | same |
| `run graph 0 3 4 6` (coarse, refined) | 25896: 202, 0 | same |
| `run k3free 2 3 4 6 local=refined` / `5 3 4 6 local=refined` | 1406/1 (the D6 instance); 13414/0 | same |
| `run hypergraph 2 3 4 6 local=refined` | 46992/0 | same |
| `run set 2 3 5 7` / `3 3 5 7` | 29/0; 397/0 | same |
| `run equivalence 2 1 2 5` / `3 1 3 5` / `0 1 3 5` | 14/6; 49/6; 49/0 | same |
| `run graph 2 2 3 4 method=both` / `run twograph 2 2 3 4 method=both` | 110 compared, 0 failures; 12 compared, 4 failures | same |
| `run k3free 2 3 5 6 local=refined` | 142690/211 (45 gens), all at c = ∅, gap 1 | same |
| `run twograph 2 3 5 6 local=refined` | 12640/26 (26 gens), all at c = ∅, gap 1 | same |
| `run k3free 2 2 5 6` | 3000 of 3000 generators, 114000/0 | same |
| `run graph 2 4 5 6 local=refined` | 420 of 420 generators, 65520/0 | same |
| `run graph 2 3 5 6 local=refined` | 9840 of 9840 generators, 1535040/1308 (118 gens), all at c = ∅, gap 1 | same |
| `run twograph 2 2 5 7` | 628 generators, 33912/2528 (48 gens), all at c = ∅, gap 1 | same |
| `run k3free 3 3 5 6 local=refined max-gen=3000` (run 2) | 3000 of 100561 generators, 114000/0 | same |
| `run twograph 3 2 5 6` (run 2) | 16898 of 16898 generators, 270368/0 | same |
| `run graph 3 4 5 6 local=refined` (run 2) | 1568 of 1568 generators, 244608/0 | same |

### 3.2 The independent program `check13d_independent.rs`

For an instance (g, S) it computes three subspaces of V_S: Ŵ^A (coarse or refined keys; for refined keys the conditions are imposed at **all** enumerations of every subset, so Lemma 1.3 is not used), Ŵ^B (local coefficients of the note for the ordered structure B, from the versions), and a lower bound L = Σ_(S') span{e(g) : e an embedding of X into S'} ∩ V_S, over random finite extensions S' ⊇ S of B (for K_3-free graphs the extensions are triangle-free). Without any theorem,

L ⊆ W ∩ V_S ⊆ Ŵ^B ∩ Ŵ^A.

So dim L = dim Ŵ^A proves exactness, and dim Ŵ^B < dim Ŵ^A proves a failure. The program also checks Ŵ^B ⊆ Ŵ^A ("B not inside A" counts violations; it was 0 in every run) and counts the instances with dim L > dim Ŵ^B (impossible; it was 0 in every run).

Command `./target/release/examples/check13d_independent run KIND P D K N KEYING low=R [t=T] [ext=E]` (lower bound for every failure and for every R-th instance, with E extensions by T points; defaults E = 4, T = 3).

| run | instances | A = B | A > B (generators) | lower bound computed: L = A / L = B |
|---|---|---|---|---|
| `prop51` | 1 | | 1 (dims 1, 0; coarse and refined) | L = 0 = B |
| `graph 2 3 4 6 coarse low=100` | 9204 | 8944 | 260 (6) | 350: 49 / 297 |
| `graph 2 3 4 6 refined low=100` | 9204 | 9202 | 2 (2) | 94: 49 / 51 |
| `k3free 2 3 4 6 refined low=10` | 1406 | 1405 | 1 (1) | 141: 94 / 95 |
| `k3free 2 3 4 6 coarse` | 1406 | 1370 | 36 (3) | |
| `twograph 2 2 4 7 coarse low=20` | 1728 | 1572 | 156 (3) | 235: 65 / 180 |
| `twograph 3 2 4 6 coarse low=10` | 2672 | 2672 | 0 | 267: 229 / 229 |
| `twograph 2 3 4 7 refined low=20` | 648 | 638 | 10 (2) | 42: 30 / 38 |
| `twograph 2 3 4 7 coarse` | 648 | 638 | 10 (2) | |
| `set 2 3 5 7 coarse low=1` | 29 | 29 | 0 | 29: 29 / 29 |
| `set 3 3 5 7 coarse` | 397 | 397 | 0 | (not computed; see below) |
| `graph 3 3 4 6 refined low=200 t=4 ext=6` | 25896 | 25896 | 0 | 129: 80 / 80 |
| `graph 3 3 4 6 coarse` | 25896 | 25692 | 204 (2) | |
| `graph 2 2 4 6 coarse low=500` | 27612 | 27612 | 0 | 55: 23 / 23 |
| `graph 5 3 4 6 refined` | 87360 | 87360 | 0 | |
| `twograph 2 3 5 6 refined low=50` | 12640 | 12614 | 26 (26) | 278: 155 / 170 |
| `k3free 2 3 5 6 refined` | 142690 | 142479 | 211 (45) | |

The numbers of generators (59, 37, 32, 167, 12, 29, 397, 166, 177, 560, 790, 3755) and all counts of failures agree with [13d] (Appendix A and Sections 4.3 to 4.5, 4.8 of [13d]). The run `set 3 3 5 7 coarse low=1` of run 1 stopped after 210 s without output; without the lower bound the same run gives the row above in 0.6 s. The failures printed by the independent program are the instances of Section 4.3 of [13d] (the matching and the 5-cycle with an isolated point, and its complement).

Run 1 also used 200 extensions by 4 or 6 points (logs `indep2.log` to `indep4.log`): L = Ŵ^A = Ŵ^B for 54 of 55 sampled instances of `graph 2 2 4 6 coarse`, 125 of 129 of `graph 3 3 4 6 refined`, 266 of 267 of `twograph 3 2 4 6 coarse`, 185 of 199 of `k3free 3 3 4 6 refined`, and L = Ŵ^B for 91 of 94 of `graph 2 3 4 6 refined`. The program was changed after these runs (for example, the `single` mode was added), and a rerun gives other random extensions and slightly different lower bounds (for example 45 / 47 instead of 49 / 51 in the third row). Every value is a valid lower bound.

Interpretation of the lower bound. For every failure where L = B, the space W ∩ V_S is determined without any theorem. For an exact instance where L = A, exactness is proved without `cor:ramsey-main`. Where L < A, the lower bound with these small extensions is too weak to decide, and exactness rests on `cor:ramsey-main` for B, as [13d] says. In no instance does L exceed Ŵ^B.

### 3.3 Lower bounds with larger extensions (run 2)

In run 1 the lower bound L used extensions by at most 6 new points, and for some exact instances L stayed below Ŵ^A. In run 2 I widened the adjacency masks of `check13d_independent.rs` from 16 to 32 bits (the extensions of run 1 had at most 12 points, so run 1 is not affected) and used extensions by 14 to 20 points. (The log `single1.log` contains one run with T = 12 made before the widening: 18 points overflow the 16-bit masks, and its value L = 19 > dim Ŵ^B = 2 is an artefact. I do not use it; after the widening the same run gives L = 0, see the table below.) (The extensions are random; each new point is, with probability 1/2, a twin of an earlier point.)

*One instance in detail.* Random graph, F_3, d = 3, refined keys. The generator is g = {0,1,2} + {0,1,3} + {0,2,3} + 2·{1,2,3} on the path 1–0–2 with an isolated point 3; S is the graph on 6 points with the edges 02, 04, 05, 12, 13, 15, 23, 24, 34. Here dim Ŵ^A = dim Ŵ^B = 2. Command `check13d_independent single 3 3 refined 6,1,1,0 7:1,11:1,13:1,14:2 52,44,27,22,13,3 T E` (E random extensions by T points), and the same with `T 0 twins` (all extensions in which every new point is a twin of an earlier point):

| extensions | L |
|---|---|
| 400 random, T = 4 or 8 | 0 |
| all 2688 twin extensions by 3 points, all 48384 by 4 points | 0 |
| 60 random, T = 12 | 0 |
| 60 random, T = 16 | 2 (reached after 24 extensions) |
| 60 random, T = 20 | 2 (reached after 6 extensions) |

So this instance is exact without any theorem, but the vectors of W ∩ V_S need configurations with more than 12 points outside S. (A computation of the same instance with Evans, Theorem 2.8, through the crate, `check13d_evans.rs`, used 9.4 GB of memory after 3.5 minutes; I stopped it.)

*Sweeps.* `check13d_independent run KIND P D K N KEYING low=R t=T ext=E` (log `indep5.log`):

| run | lower bound computed | L = A | L = B | L > B |
|---|---|---|---|---|
| `graph 3 3 4 6 refined low=200 t=16 ext=20` | 129 | 129 | 129 | 0 |
| `graph 2 3 4 6 refined low=100 t=16 ext=20` | 94 | 92 | 94 | 0 |
| `twograph 3 2 4 6 coarse low=10 t=14 ext=20` | 267 | 267 | 267 | 0 |
| `graph 2 2 4 6 coarse low=500 t=16 ext=20` | 55 | 55 | 55 | 0 |
| `k3free 3 3 4 6 refined low=20 t=14 ext=20` | 199 | 164 | 164 | 0 |
| `twograph 2 3 4 7 refined low=20 t=14 ext=20` | 42 | 32 | 42 | 0 |

In every row except the K_3-free row, L = Ŵ^B for every sampled instance: for the exact instances L = Ŵ^A, so exactness holds without `cor:ramsey-main`; for the failures (in the second row the instance of Proposition 5.1 and its complement; in the last row all 10 failures of the two-graph at d = 3 with 4-point generators, D14) L = Ŵ^B < Ŵ^A, so W ∩ V_S is determined without any theorem. In no instance does L exceed Ŵ^B. For the K_3-free graph the random triangle-free extensions are mostly built from twins, and the lower bound is weaker: with 20 extensions by 14 points L = Ŵ^A for 164 of 199 sampled instances, and with 200 extensions by 6 points (run 1, log `indep4.log`) for 185 of 199; for the other instances neither bound decides. This confirms the exact instances of [13d] that were sampled for the random graph and the two-graph; the other exact instances rest on `cor:ramsey-main` for B, as [13d] says.

## 4. Repairs

**R1 (D20, Sections 4.4, 4.5, 5).** Replace "[SS], Corollary 1.9" (as the source of EPPA) by "[SS], Corollary 4.6 (free amalgamation classes in a finite relational language have coherent EPPA; equivalently Corollary 1.9 with Proposition 5.3)". In the table of Section 0, D20 becomes: "EPPA of the ages of the pure set (trivial), the random graph (Hrushovski; [KR], line 1596), the K_n-free graphs and the 3-hypergraph ([SS], Corollary 4.6) and the generic two-graph ([EHKN], Theorem 1.1) | CITED (checked in `13a-ss/ss.txt`, lines 1068-1071, 1165-1166; `13a-kr/kr.txt`, line 1596; `ehkn/ehkn.txt`, line 37)".

**R2 (Section 4.2).** Replace "EPPA: Hrushovski (the age of the pure set is the class of finite sets; [KR], line 1596, as cited in [13a])." by "EPPA: trivial (the age is the class of finite sets, and every partial bijection of a finite set B extends to a permutation of B; take C = B)."

**R3 (D9, Remark 5.3).** Replace the claim of D9 by: "The function that separates u in D6 (and, for (O6), the function φ of [13a], Example 3.7) also shows that the conclusion of `lem:fixed-classes` fails for Γ = Aut(A), X = ∅ and the orbit Q of 3-sets of type K (of 2-sets for (O6)), in characteristic 2 | PROVED (Remark 5.3; for (O6): [13b], Prop. 6.4)". Add to Remark 5.3: "This does not show that `lem:fixed-classes` is the only step of the proof structure that fails: the reduction from injective tuples to sets ([13a], Proposition 5.10) also needs |Aut(A|c)| ≠ 0 in F, and |Aut(A|c)| = 2 for a 2-set c."

**R4 (Section 0, Summary, item (3)).** Replace "In each case the failing step is `lem:fixed-classes` for X = ∅." by "For (O6) and Proposition 5.1 the separating function also refutes the conclusion of `lem:fixed-classes` for X = ∅ (Remark 5.3); the failures of the two-graph at d = 3 and the failures with 5-point generators were not analysed."

**R5 (D10).** Replace "(all generators with 4 points; samples of 1500 to 3000 generators with 5 points; all S with 6 points)" by "(all generators with 4 points; samples of 1500 to 3000 generators with 5 points for the random graph over F_3, F_5, Q and for the K_3-free graph over F_3; all S with 6 points)", and "the only failures are the instance of D6 and its complement" by "the only failures are the instance of D6 and its complement for the random graph, and the instance of D6 for the K_3-free graph".

**R6 (Section 0, Summary, item (2)).** Replace "(d ≤ 3; d ≤ 4 for the pure set)" by "(d ≤ 3; for the pure set also d = 4 over F_3 and F_5, and for the random graph also d = 4 over F_3 and F_5, with the generators of Section 4.8)".

**R7 (Section 0: D3, D10, D12, D13, D14, D15).** The program uses the coefficients 0, 1, −1 for generators over Q (`eppa13d_reducts.rs`, line 60 and line 611; [13d], Section 2). Section 0 says "all generators" also for Q. Add after the sentence "(4) The controls reproduce the known numbers for A_3." of the Summary: "Over Q every run uses generators with coefficients in {0, 1, −1} (Section 2); in Section 0, "all generators" over Q means all such generators."

**R8 (Section 6, item 3).** Replace "because the moves between expansions (switching; exchange of two neighbours in the order) change the count by twice a local coefficient." by "because each move between expansions changes the count by a combination of local coefficients of A that vanishes on this subspace: switching a presentation graph at a point x changes the edge count of v by deg_v(x) modulo 2, and the exchange of two neighbours p, q in the order changes the count of Remark 5.2 by α_v(p, q) + α_v(q, p)." (For switching the change is one local coefficient, not twice one: Σ_y v({x, y})(1 − 2[xy is an edge]) = deg_v(x) modulo 2.)

**R9 (D13).** Replace "(generators with at most 5 or 6 points; S with 7 or 8 points)" by "(all generators with at most 5 points, and for d = 4 also all generators with 6 points over F_2 and 3000 of 12784 over F_3; S with 8 points for d = 1, 4 and 7 points for d = 2, 3)".

Optional (D4, Section 4.3): "Refined: exact over F_2 and F_3." may become "Refined: exact over F_2, F_3, F_5 and Q."
