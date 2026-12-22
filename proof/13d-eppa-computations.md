# 13d. EPPA in place of Ramsey, reading (R2): exact computations

Status of this file: run 1, complete. Nobody has checked it.

This file reports computations for the first question of the user (Q1: if we replace "Ramsey" by "EPPA", does a similar proof structure work?) in reading (R2): structures A without a linear order whose age has EPPA, the space Lin_F binom(A, d) of the d-element subsets, and local coefficients defined by the Aut(A)-orbits of pairs (a ⊇ b) of a d-set a and an m-set b. These are the *coarse* local coefficients of `proof/13a-eppa-method.md` ([13a]), Section 1.3, and of `proof/13b-eppa-counterexamples.md` ([13b]), Definition 6.1. I also test the *refined* local coefficients of [13a], Definition 5.2 (orbits of pairs (a, b̄) with b̄ an enumeration of b), because [13a] proves that the coarse ones fail for the random graph.

Program: `experiments/local-coefficients/examples/eppa13d_reducts.rs` (new). All commands run in `experiments/local-coefficients` after `cargo build --release --example eppa13d_reducts`, with `RAYON_NUM_THREADS=2`. The binary is `./target/release/examples/eppa13d_reducts`.

**References.** [13a] `proof/13a-eppa-method.md`; [13b] `proof/13b-eppa-counterexamples.md`; [R] `proof/04-refutation-nonfree.md`; the note is `experiment.tex`. Downloaded texts in `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/dl/`: [Ev] D. M. Evans, *Permutation modules for Ramsey structures*, arXiv:2603.29606 (`evans/evans.txt`); [KPT] Kechris, Pestov, Todorcevic (`kpt/kpt.txt`). Cited through [13a], [13b] without rereading: [EHKN] Evans, Hubička, Konečný, Nešetřil, arXiv:1812.11157; [SS] Siniora, Solecki, arXiv:1705.01888; [KR] Kechris, Rosendal, arXiv:math/0409567.

**Status words.** PROVED: complete argument in this file. CITED: the place in a source. COMPUTED: the command and its output are in this file (Appendix A lists the summary line of every batch run). FALSE, OPEN as usual.

## 0. Claims

**Summary.** In reading (R2) the answer to Q1 depends on the local coefficients and on the characteristic. (1) With the coarse coefficients (orbits of pairs (a ⊇ b) of sets) the conclusion fails for the random graph and the random K_3-free graph at d = 3 over every tested field, for reasons that have nothing to do with EPPA. (2) With the refined coefficients of [13a] (orbits of pairs (a, b̄), b̄ an enumeration of b), no failure was found over F_3, F_5 and Q for the pure set, the random graph, the K_3-free graph, the generic two-graph and the 3-hypergraph (d ≤ 3; d ≤ 4 for the pure set). (3) Over F_2 the refined reading fails for the generic two-graph (d = 2, (O6); and d = 3) and, new, for the random graph and the random K_n-free graphs (d = 3, Proposition 5.1), although these structures have EPPA, no algebraicity, least supports and twin rules. In each case the failing step is `lem:fixed-classes` for X = ∅. (4) The controls reproduce the known numbers for A_3.

| id | claim | status | place |
|---|---|---|---|
| D1 | Controls: for A_3 (two-graph with a generic order, local coefficients of the note) the program gives the numbers of `gapanalysis_reducts` and [R]: F_2, d = 2: 64 instances, 14 not exact; 20992 instances, 720 not exact; F_3: 160 instances, all exact. For A = B (random ordered graph): 81920 instances, all exact | COMPUTED | Section 3 |
| D2 | (O6) is correct: T = generic two-graph, F_2, d = 2, generator ∂{x,y,z} with {x,y,z} ∉ R, S = a triple in R: not exact. The separating function is the number of edges, modulo 2, of a graph that presents T | COMPUTED; the proof is in [13a], Ex. 5.13, and [13b], Thm 6.3 | Section 4.1 |
| D3 | T, d = 2: over F_3, F_5, Q every tested instance is exact (all generators with at most 4 points, and with 5 points over F_3; all S with 6 points). Over F_2, 2756 of 36232 tested instances are not exact; each failure is separated by a condition at c = ∅ (a combination of the edge and non-edge counts of a presentation graph) | COMPUTED | Section 4.1 |
| D4 | The coarse reading fails for the random graph at d = 3 over F_2, F_3, F_5 and Q on the instance (w_1, v) of [13a], Prop. 5.1; this instance is exact for the refined coefficients (over F_2 and F_3, the fields tested) | COMPUTED; the coarse failure is PROVED in [13a] | Section 4.3 |
| D5 | The coarse reading fails for the random graph at d = 4 over F_3, F_5, Q on the instance of [13b], Prop. 6.6; this instance is exact over F_2, and exact for the refined coefficients over all four fields | COMPUTED; the coarse failure is PROVED in [13b] | Section 4.3 |
| D6 | New: the refined reading fails for the random graph at d = 3 in characteristic 2. Generator g = ∂{0,1,2,3} on a perfect matching; S = a 5-cycle and an isolated point; u = the sum of the ten 3-subsets of S with one edge; u ∈ Ŵ^r and u ∉ W | PROVED (Proposition 5.1); COMPUTED (`rg3b 2`) | Section 5 |
| D7 | The proof of D6 works for the random K_n-free graph, n ≥ 3; the program finds the same instance for n = 3 | PROVED; COMPUTED | Section 5, Section 4.4 |
| D8 | Mechanism of D6: on the space Z_K (3-sets with one edge, α_v(p,q) = α_v(q,p)), the count of 3-sets whose isolated point lies between the ends does not depend on the order (characteristic 2), and gives an Aut(R)-invariant function that no local coefficient sees | PROVED | Remark 5.2 |
| D9 | D6 and (O6) are failures of the conclusion of `lem:fixed-classes` for X = ∅ in characteristic 2 | PROVED (for (O6): [13b], Prop. 6.4) | Remark 5.3 |
| D10 | Random graph and K_3-free graph, d = 3, refined coefficients: no failure over F_3, F_5, Q (all generators with 4 points; samples of 1500 to 3000 generators with 5 points; all S with 6 points). Over F_2: with 4-point generators the only failures are the instance of D6 and its complement; with 5-point generators 1308 of 1,535,040 instances (random graph) and 211 of 142,690 (K_3-free) are not exact, all separated at c = ∅ | COMPUTED | Sections 4.3, 4.4, 4.8 |
| D11 | Random graph and K_3-free graph, d = 3, coarse coefficients: failures over all four fields already with 4-point generators | COMPUTED | Sections 4.3, 4.4 |
| D12 | Random graph and K_3-free graph, d = 1, 2: no failure over F_2, F_3, F_5, Q (all generators with at most 4 points, all S with 6 points: 2,513,932 instances; over F_2 at d = 2 also all generators with 5 points: 1,340,784 instances) | COMPUTED | Sections 4.3, 4.4, 4.8 |
| D13 | Pure set: no failure for d = 1, 2, 3 over F_2, F_3, F_5, Q, and for d = 4 over F_2, F_3, F_5 (generators with at most 5 or 6 points; S with 7 or 8 points) | COMPUTED | Sections 4.2, 4.8 |
| D14 | Two-graph T, d = 1: no failure. d = 3: no failure over F_3, F_5, Q (generators with at most 4 points, S with 7 points); failures over F_2 for both kinds of coefficients (10 of 648 instances with 4-point generators, 26 of 12640 with 5-point generators), all separated at c = ∅ | COMPUTED | Section 4.5 |
| D15 | 3-hypergraph: no failure, d ≤ 3, over all four fields, coarse or refined (all generators with at most 4 points, all 2136 S with 6 points; 9,462,480 instances) | COMPUTED | Section 4.5 |
| D16 | (N, E) with infinitely many infinite classes: its age has EPPA, it has no algebraicity and no least supports, and W ≠ Ŵ at d = 1 over every field; the program finds failures at d = 1, 2, 3 over all four fields | PROVED (Lemma 4.1); COMPUTED | Section 4.6 |
| D17 | The methods `local` (uses `cor:ramsey-main` for B) and `evans` (uses Evans, Theorem 2.8) give the same W ∩ V_S on all 122 instances where both were run | COMPUTED | Section 4.7 |
| D18 | Random graph, d = 4, refined coefficients: no failure over F_2 (all 420 generators with 5 points), F_3 (all 1568) and F_5 (1500 of 8656), all S with 6 points | COMPUTED | Section 4.8 |
| D19 | Known results used by the exact instances: `cor:ramsey-main` for (Q, <), the random ordered graph, the random ordered K_3-free graph and the random ordered 3-hypergraph (hypotheses: `proof/09-check-judgement.md`, Section 0.2, items 1, 3, 4); Evans, Theorem 2.8 (`evans.txt`, line 508); the Ramsey property of (Q², E, <_lex) ([KPT], Theorem 6.6, Corollary 6.8; `kpt.txt`, lines 1338, 1382) | CITED (checked in the downloaded texts and in the repository) | Section 1.1 |
| D20 | EPPA of the ages of the pure set, the random graph, the K_n-free graphs, the 3-hypergraph (Hrushovski, Herwig; [SS], Cor. 1.9) and the generic two-graph ([EHKN], Thm 1.1) | CITED as in [13a], [13b]; I did not reread the sources | Section 4 |

## 1. Method

### 1.1 The two sides of an instance

Let B be a countable homogeneous structure with a linear order, and let A be a reduct of B with the same universe: each relation of A is defined in B by a quantifier-free formula. Assume that A is homogeneous. An *instance* is a pair (g, S): a vector g ∈ Lin_F binom(A, d) with support X (a finite structure of A), and a finite structure S of A. Let W be the Aut(A)-invariant subspace generated by g, and V_S the space of the vectors with support in S. Let Ŵ^A be the local closure of W in reading (R2) (coarse or refined). Always W ⊆ Ŵ^A ([13b], Lemma 6.2; [13a], Lemma 5.3 (1)). The instance is *exact* if W ∩ V_S = Ŵ^A ∩ V_S.

**Lemma 1.1 (versions; Evans, Remark 2.10, in this form). PROVED.** Let a *version* of g be the vector g ∘ σ on a structure Y of B with points 0, ..., k − 1 (in their order), where σ is a bijection from {0, ..., k − 1} onto X such that the reduct of Y is the structure of A pulled back by σ. Then W is the Aut(B)-invariant subspace generated by the versions of g, placed in B by embeddings.

*Proof.* By homogeneity of A, the Aut(A)-translates of g are the vectors e(g), where e runs through the embeddings of the structure X into A. Let e be such an embedding. Pull back the structure of B along e, and number the points of X by the order of their images; this gives a version (Y, g ∘ σ) and an embedding of Y into B whose image of g ∘ σ is e(g). Conversely, an embedding h of Y into B preserves the relations of A, since they are quantifier-free definable in B; so h ∘ σ⁻¹ is an embedding of X into A. By homogeneity of B, the Aut(B)-translates of a version are its images under embeddings of Y into B. ∎

The program lists the versions: for every relabelling σ of X and every structure Y of B on the numbered points whose reduct is the relabelled structure (`fn versions`).

**Lemma 1.2 (the sets E_Q). PROVED.** For each orbit Q (of m-sets for coarse coefficients, of injective m-tuples for refined ones, of increasing m-tuples for the note), E_Q is spanned by the local coefficients of g at the m-subsets (enumerations) of X of type Q. The same holds for the versions with respect to B.

*Proof.* The local coefficient map at b is linear, and (π w)|_Q(π b) = w|_Q(b) for π in the automorphism group, since the entries are indexed by orbits of pairs. So E_Q is spanned by the vectors (π g)|_Q(b) = g|_Q(π⁻¹ b). The local coefficient of g at a tuple not inside X is 0. ∎

So both local closures, for A and for B, restricted to V_S, are solutions of finite systems of linear equations (`fn local_spaces`, `fn constraints`, `fn closure`). The two dimensions are compared.

**Lemma 1.3 (one enumeration suffices). PROVED.** For the refined closure, the conditions at an enumeration b̄ ∘ σ of a set b are equivalent to the conditions at b̄.

*Proof.* The map (a, b̄) ↦ (a, b̄ ∘ σ) commutes with the automorphisms, so it induces a bijection τ from the orbits of pairs (a, b̄) onto the orbits of pairs (a, b̄ ∘ σ). For every vector v, the coefficient of v at b̄ ∘ σ is the coefficient at b̄ with the coordinates renamed by τ. The same holds for every w ∈ W, so E at b̄ ∘ σ is the image of E at b̄. ∎

The runs of Section 4.8 for d = 4 use this lemma (the program imposes the conditions at the increasing enumeration of each set only; the sets E are still computed from all enumerations). The earlier runs imposed the conditions at all enumerations. I reran `run graph 2 3 4 6 local=refined`, `run graph 3 3 4 6 local=refined`, `run k3free 2 3 4 6 local=refined` and `rg4 3` after the change: the results are the same (2, 0, 1 failures; `rg4` refined exact).

**How W ∩ V_S is obtained.**
- *Method `local`.* By Lemma 1.1, W is Aut(B)-invariant and generated by the versions. If W = Ŵ^B for B (the conclusion of `cor:ramsey-main`, with the local coefficients of the note for B), then W ∩ V_S = Ŵ^B ∩ V_S. The structure of B on S may be any structure of B whose reduct is S: two such choices are related by an automorphism of A.
- *Method `evans`.* For an ω-categorical Ramsey structure B: u ∈ W if and only if Ω_S(u) ∈ Ω_S(W) (Evans, Theorem 2.8, `evans.txt` line 508, CITED). The crate computes this with all joint types (`src/evans.rs`).

**Which known results an answer uses.**
- *Not exact* needs no theorem. The program prints a vector u ∈ Ŵ^A ∩ V_S and a linear function f on V_S with f(u) ≠ 0. The function f is a condition of the local closure for B: f(v) = λ(v|_Q(c)) for a tuple c inside S and a linear form λ that vanishes on E_Q of the versions. For every structure B, W ⊆ Ŵ^B (`lem:local-closure` of the note), so f vanishes on W, and u ∉ W. Hence u ∈ Ŵ^A ∖ W: the conclusion W = Ŵ^A fails for the equivariant subspace W generated by g. (In method `evans` the function of Evans is printed; it vanishes on Ω_S of every translate, which also needs no theorem.)
- *Exact* in method `local` uses W = Ŵ^B for B, that is `cor:ramsey-main` of the note (proof checked in `proof/08-check-chapter4.md`). Its hypotheses hold for B = (Q, <), the random ordered graph, the random ordered K_3-free graph and the random ordered 3-hypergraph: `proof/09-check-judgement.md`, Section 0.2, items 1, 3, 4 (Ramsey class: verified citations; no algebraicity and least supports: proved and checked).
- *Exact* in method `evans` uses Evans, Theorem 2.8, for B; for B = (Q², E, <_lex) the Ramsey property is [KPT], Theorem 6.6 and Corollary 6.8 (`kpt.txt`, lines 1338 and 1382, CITED).

**Scope.** The tests use single generators. A failure of W = Ŵ^A for some W is always visible on finitely many generators and one finite S (`experiments/local-coefficients/README.md`, "What is tested"; the argument does not use the order), but it may need more than one generator. An exact instance for S implies exactness for every S' ⊆ S. So the runs test all structures S with exactly N points.

### 1.2 Self-tests

`eppa13d_reducts selftest` checks: (1) the numbers of isomorphism types of the structures of A with n points: graphs 1, 1, 2, 4, 11, 34, 156 (OEIS A000088); K_3-free graphs 1, 1, 2, 3, 7, 14, 38 (A006785); two-graphs 1, 1, 1, 2, 3, 7, 16 (A002854, shifted); equivalence relations 1, 1, 2, 3, 5, 7, 11 (partitions); 3-hypergraphs 1, 1, 1, 2, 5, 34 (A000665); (2) the canonical forms are invariant under relabelling; (3) on 196 random instances, the local closure with the keys of the note agrees with `local_side` of the crate. Output: `selftest: ALL PASS`.

## 2. The program

`examples/eppa13d_reducts.rs` uses the crate only for finite structures, the theories of B (`Ord`, `OrderedGraph`, `OrderedTriangleFree`, `OrderedHypergraph`), the fields, the linear algebra, the function `local_side` (only in the self-test) and `evans.rs` (method `evans`). It adds:

- canonical forms of unordered structures (`fn canon`: the smallest relabelling among those that sort the points by an invariant), the isomorphism types of A with n points (`fn classes`), and the structures of B grouped by their reducts (`fn fibres`);
- the theory `ConvexClasses` of (Q², E, <_lex) (as in `imaginaries_d1.rs`) and the two-graph map (as in `gapanalysis_reducts.rs`);
- the keys of local coefficients (`enum Keying`: `Ordered` for the note, `Coarse` and `Refined` for reading (R2)), the sets E_Q (`fn local_spaces`, with a basis for each orbit) and the conditions on V_S (`fn constraints`);
- the generators with exactly K points up to isomorphism and scalars (`fn generators_on`: the smallest coefficient vector in each orbit of Aut(X) × F^×) and their versions (`fn versions`);
- one instance (`fn instance`): it asserts W ∩ V_S ⊆ Ŵ^A ∩ V_S, compares the dimensions, and for a failure picks a witness u and the separating condition of B at the smallest tuple c.

Commands: `selftest`; `classes CASE N`; `run CASE FIELD D K N [max-gen=M] [max-s=M] [terms=T] [method=local|evans|both] [local=coarse|refined] [print=P] [seed=X]`; `o6`; `rg3 FIELD`; `rg3b FIELD`; `rg4 FIELD`. CASE is one of `set`, `graph`, `k3free`, `hypergraph`, `twograph`, `equivalence`, `a3`, `ordgraph`; FIELD is 2, 3, 5 or 0 (the rationals, with generator coefficients in {0, 1, −1}). Each run prints one summary line (generators, structures S, instances, exact, not exact, the sizes |c| of the separating tuples, time) and the first P failures in full. Appendix A lists the summary lines of all runs.

## 3. Controls

| command | result |
|---|---|
| `run a3 2 2 3 4` | F_2: 8 generators, 8 structures S, 64 instances, 50 exact, 14 not exact |
| `run a3 3 2 3 4` | F_3: 20 generators, 160 instances, all exact |
| `run a3 2 2 4 5` | F_2: 328 generators, 64 structures S, 20992 instances, 20272 exact, 720 not exact |
| `run ordgraph 3 2 3 5` | A = B: 80 generators, 1024 structures S, 81920 instances, all exact |

The first three lines are the numbers of `gapanalysis_reducts` (`proof/02-gaps.md`, Section 10.6: "two-graph 2 3 4: 64, 50, 14"; "two-graph 3 3 4: 160, 160, 0"; "`run two-graph 2 4 5`: 20992 instances, 720 not exact"), which agree with the complete searches of [R], Section 9.5. Here A_3 keeps its order, so the keys are those of the note. Every failure is separated at c = ∅.

## 4. Results

### 4.1 The generic two-graph T (B = random ordered graph), d = 2

EPPA: [EHKN], Theorem 1.1 (CITED in [13a], [13b]). T has no algebraicity and least supports ([13b], Proposition 3.5). For d = 2 the coarse and the refined coefficients coincide (a pair (a, b̄) with |b̄| ≤ 1 or b̄ an enumeration of a = b carries the same data).

**(O6).** `o6`: generator g = {0,1} + {0,2} + {1,2} on a triple outside R (4 versions). For S = a triple in R: local side for A of dimension 1, W ∩ V_S = 0, witness u = {0,1} + {0,2} + {1,2}. The structure of B on S is the graph with the single edge {1, 2}, and the separating function is f = {1,2}, a condition at c = ∅. In words: E^B_∅ is spanned by the pairs (number of edges, number of non-edges) of the versions, which are (0, 3) and (2, 1), so E^B_∅ = F_2 · (0, 1), and f counts the edges of a presentation graph modulo 2. For S with 4 points the result is the same (dimensions 3 and 2).

Commands `run twograph FIELD 2 K N`: all generators with exactly K points (up to isomorphism and scalars), all two-graphs S with exactly N points.

| field | K | N | generators | S | instances | exact | not exact | separated at |c| |
|---|---|---|---|---|---|---|---|---|
| F_2 | 2 | 6 | 1 | 16 | 16 | 16 | 0 | |
| F_2 | 3 | 6 | 4 | 16 | 64 | 34 | 30 | 0: 30 |
| F_2 | 4 | 6 | 32 | 16 | 512 | 470 | 42 | 0: 42 |
| F_2 | 4 | 7 | 32 | 54 | 1728 | 1572 | 156 | 0: 156 |
| F_2 | 5 | 7 | 628 | 54 | 33912 | 31384 | 2528 | 0: 2528 |
| F_3 | 2, 3, 4 | 6 | 1, 8, 167 | 16 | 16, 128, 2672 | all | 0 | |
| F_3 | 5 | 6 | 16898 | 16 | 270368 | 270368 | 0 | |
| F_5 | 2, 3, 4 | 6 | 1, 16, 1501 | 16 | 16, 256, 24016 | all | 0 | |
| Q (coefficients 0, ±1) | 2, 3, 4 | 6 | 1, 8, 167 | 16 | 16, 128, 2672 | all | 0 | |

In every failure over F_2 the largest difference of the dimensions is 1, and the separating condition is at c = ∅. At c = ∅ the orbits of B on 2-sets are "edge" and "non-edge", so the separating function is a linear combination of the weighted edge count and the weighted non-edge count of the presentation graph of S, as in (O6).

### 4.2 The pure set (B = (Q, <))

EPPA: Hrushovski (the age of the pure set is the class of finite sets; [KR], line 1596, as cited in [13a]). Coarse and refined coefficients coincide, since every permutation of a finite set is a partial automorphism.

Commands `run set FIELD D K N`, K = 1, ..., 5. There is one structure S with N points.

| field | d = 1 (N = 8): generators with K = 1..5 points | d = 2 (N = 7): K = 2..5 | d = 3 (N = 7): K = 3..5 | not exact |
|---|---|---|---|---|
| F_2 | 1, 1, 1, 1, 1 | 1, 2, 7, 23 | 1, 3, 29 | 0 |
| F_3 | 1, 2, 2, 3, 3 | 1, 4, 30, 370 | 1, 7, 397 | 0 |
| F_5 | 1, 3, 5, 10, 14 | 1, 8, 220, 22305 | 1, 18, 22515 | 0 |
| Q (0, ±1) | 1, 2, 2, 3, 3 | 1, 4, 30, 370 | 1, 7, 397 | 0 |

### 4.3 The random graph (B = random ordered graph)

EPPA: Hrushovski ([KR], line 1596, as cited in [13a]).

**Known instances.**
- `rg3 FIELD` (the generator w_1 = {0,1,2} + {0,3,4} − {0,1,3} − {0,2,4} on the star with centre 0, and S = the six points of [13a], Prop. 5.1): coarse: not exact over F_2, F_3, F_5, Q (dimensions 1 and 0; the witness is ±v of [13a]; the separating condition is at c = ∅: for Q it is f = 2·{0,1,3} + 2·{0,2,3} + {0,1,4} + 2·{1,2,4} + {0,2,5} + {1,2,5}, a weighted count of the paths with two edges by the position of their centre in the order of B). Refined: exact over F_2 and F_3.
- `rg4 FIELD` (d = 4; the generator w_0 = sum of the five 4-subsets of a 5-cycle, and S = the seven points of [13b], Prop. 6.6, renumbered): coarse: not exact over F_3, F_5, Q (dimensions 1 and 0; the witness is the vector v of [13b] up to a scalar), exact over F_2. Refined: exact over all four fields.
- `rg3b FIELD` (new; Section 5): generator g = ∂{0,1,2,3} = {0,1,2} + {0,1,3} + {0,2,3} + {1,2,3} on the perfect matching with edges 02, 13 (3 versions); S = the 5-cycle 0-2-4-1-3-0 and an isolated point 5.
  - F_2, coarse and refined: not exact; dimensions 1 and 0; witness u = {0,1,2} + {1,2,3} + {0,1,4} + {0,3,4} + {2,3,4} + {0,2,5} + {0,3,5} + {1,3,5} + {1,4,5} + {2,4,5}; separating function f = {0,1,2} + {1,2,3} + {2,3,4} (condition at c = ∅).
  - F_3, F_5, Q, coarse: not exact (dimensions 5 and 1). Refined: exact.

**Generic runs** (`run graph FIELD D K 6`: all generators with exactly K points, all 156 graphs S with 6 points; for d = 3 also with `local=refined`). For d ≤ 2 the coarse and the refined coefficients coincide.

| field | d | K: generators | instances | not exact (coarse) | not exact (refined) |
|---|---|---|---|---|---|
| F_2 | 1 | 1: 1, 2: 2, 3: 4, 4: 11 | 156, 312, 624, 1716 | 0 | 0 |
| F_2 | 2 | 2: 2, 3: 10, 4: 177 | 312, 1560, 27612 | 0 | 0 |
| F_2 | 3 | 3: 4, 4: 59 | 624, 9204 | 0, 260 (6 generators) | 0, 2 (2 generators) |
| F_3 | 1 | 1: 1, 2: 4, 3: 10, 4: 50 | 156, 624, 1560, 7800 | 0 | 0 |
| F_3 | 2 | 2: 2, 3: 22, 4: 1080 | 312, 3432, 168480 | 0 | 0 |
| F_3 | 3 | 3: 4, 4: 166 | 624, 25896 | 0, 204 (2 generators) | 0, 0 |
| F_5 | 1 | 1: 1, 2: 6, 3: 30, 4: 260 | 156, 936, 4680, 40560 | 0 | 0 |
| F_5 | 2 | 2: 2, 3: 50, 4: 11034 | 312, 7800, 1721304 | 0 | 0 |
| F_5 | 3 | 3: 4, 4: 560 | 624, 87360 | 0, 204 (2 generators) | 0, 0 |
| Q (0, ±1) | 1 | 1: 1, 2: 4, 3: 10, 4: 50 | 156, 624, 1560, 7800 | 0 | 0 |
| Q (0, ±1) | 2 | 2: 2, 3: 22, 4: 1080 | 312, 3432, 168480 | 0 | 0 |
| Q (0, ±1) | 3 | 3: 4, 4: 166 | 624, 25896 | 0, 202 (2 generators) | 0, 0 |

The coarse failures at d = 3 are separated at tuples c of all sizes 0, 1, 2 (for F_2: 31, 128, 101 instances). The two refined failures over F_2 are the instance of Proposition 5.1 and its complement (generator ∂{0,1,2,3} on the 4-cycle with edges 02, 03, 12, 13; S = the 5-cycle with a point adjacent to all its points); both are separated at c = ∅. Complementation of graphs maps the random graph to itself, so these two failures are one failure up to this symmetry.

### 4.4 The random K_3-free graph (B = random ordered K_3-free graph)

EPPA: Herwig; [SS], Corollary 1.9 (free amalgamation classes), as cited in [13a]. Commands `run k3free FIELD D K 6`: all 38 K_3-free graphs S with 6 points.

| field | d | K: generators | instances | not exact (coarse) | not exact (refined) |
|---|---|---|---|---|---|
| F_2 | 1 | 1: 1, 2: 2, 3: 3, 4: 7 | 38, 76, 114, 266 | 0 | 0 |
| F_2 | 2 | 2: 2, 3: 8, 4: 115 | 76, 304, 4370 | 0 | 0 |
| F_2 | 3 | 3: 3, 4: 37 | 114, 1406 | 0, 36 (3 generators) | 0, 1 |
| F_3 | 1 | 1: 1, 2: 4, 3: 8, 4: 32 | 38, 152, 304, 1216 | 0 | 0 |
| F_3 | 2 | 2: 2, 3: 18, 4: 696 | 76, 684, 26448 | 0 | 0 |
| F_3 | 3 | 3: 3, 4: 105 | 114, 3990 | 0, 44 (2 generators) | 0, 0 |
| F_5 | 1 | 1: 1, 2: 6, 3: 25, 4: 164 | 38, 228, 950, 6232 | 0 | 0 |
| F_5 | 2 | 2: 2, 3: 42, 4: 7078 | 76, 1596, 268964 | 0 | 0 |
| F_5 | 3 | 3: 3, 4: 353 | 114, 13414 | 0, 44 (2 generators) | 0, 0 |
| Q (0, ±1) | 1 | 1: 1, 2: 4, 3: 8, 4: 32 | 38, 152, 304, 1216 | 0 | 0 |
| Q (0, ±1) | 2 | 2: 2, 3: 18, 4: 696 | 76, 684, 26448 | 0 | 0 |
| Q (0, ±1) | 3 | 3: 3, 4: 105 | 114, 3990 | 0, 43 (2 generators) | 0, 0 |

The refined failure over F_2 is the instance of Proposition 5.1 (the same generator, S and witness).

### 4.5 The 3-hypergraph (B = random ordered 3-hypergraph), and the two-graph at d = 1 and d = 3

**3-hypergraph.** EPPA: [SS], Corollary 1.9 (free amalgamation class), as cited in [13a]. Commands `run hypergraph FIELD D K 6`: all 2136 3-hypergraphs S with 6 points (OEIS A000665).

| field | d = 1, K = 1..4: generators | d = 2, K = 2..4 | d = 3, K = 3, 4 (coarse and refined) | instances in all | not exact |
|---|---|---|---|---|---|
| F_2 | 1, 1, 2, 5 | 1, 4, 56 | 2, 22 | 252,048 | 0 |
| F_3 | 1, 2, 4, 19 | 1, 8, 309 | 2, 57 | 986,832 | 0 |
| F_5 | 1, 3, 10, 86 | 1, 16, 2915 | 2, 176 | 7,236,768 | 0 |
| Q (0, ±1) | 1, 2, 4, 19 | 1, 8, 309 | 2, 57 | 986,832 | 0 |

(The counts of instances add the coarse and the refined runs at d = 3.) No failure, in any characteristic. This agrees with the mechanism of Section 6, item 3: a 3-set of a 3-hypergraph has the full symmetric group as automorphism group, and only one order type in B, so no order-dependent count on 3-sets exists.

**Two-graph, d = 1 and d = 3.** Commands `run twograph FIELD D K N` (d = 3 also with `local=refined`).

| field | d | K: generators | N | instances | not exact (coarse) | not exact (refined) |
|---|---|---|---|---|---|---|
| F_2 | 1 | 1: 1, 2: 1, 3: 2, 4: 3 | 7 | 54, 54, 108, 162 | 0 | 0 |
| F_2 | 3 | 3: 2, 4: 12 | 7 | 108, 648 | 0, 10 (2 generators) | 0, 10 (2 generators) |
| F_2 | 3 | 5: 790 | 6 | 12640 | 26 (26 generators) | 26 (26 generators) |
| F_3 | 1 | 1: 1, 2: 2, 3: 4, 4: 11 | 7 | 54, 108, 216, 594 | 0 | 0 |
| F_3 | 3 | 3: 2, 4: 31 | 7 | 108, 1674 | 0 | 0 |
| F_5 | 1 | 1: 1, 2: 3, 3: 10, 4: 46 | 7 | 54, 162, 540, 2484 | 0 | 0 |
| F_5 | 3 | 3: 2, 4: 92 | 7 | 108, 4968 | 0 | 0 |
| Q (0, ±1) | 1 | 1: 1, 2: 2, 3: 4, 4: 11 | 7 | 54, 108, 216, 594 | 0 | 0 |
| Q (0, ±1) | 3 | 3: 2, 4: 31 | 7 | 108, 1674 | 0 | 0 |

Every failure at d = 3 over F_2 is separated at c = ∅, with difference of dimensions 1. Example (`run twograph 2 3 4 7 local=refined`): the generator is ∂{0,1,2,3} on a 4-set with no triple in R (8 versions); S is the two-graph of the graph with edges 03, 04, 14, 15, 35 on 7 points; the witness is u = {0,1,2} + {1,2,3} + {0,1,4} + {0,3,4} + {2,3,4} + {0,2,5} + {0,3,5} + {1,3,5} + {1,4,5} + {2,4,5}, and the separating function is a sum of 19 triples of S (printed by the program). I did not analyse this failure by hand.

### 4.6 Equivalence relations (B = (Q², E, <_lex), method `evans`)

Let A = (N, E) be an equivalence relation with infinitely many infinite classes. Its reduct-expansion B = (Q², E, <_lex) has convex classes; B is a Ramsey structure ([KPT], Theorem 6.6 and Corollary 6.8, `kpt.txt` lines 1338 and 1382, CITED), but B does not have least supports, so `cor:ramsey-main` does not apply to B. The program therefore uses method `evans` (Evans, Theorem 2.8).

**Lemma 4.1. PROVED.** (1) The age of A (all finite equivalence relations) has EPPA. (2) A has no algebraicity and does not have least supports. (3) For d = 1 and every field, the equivariant subspace W generated by x − y, with x E y and x ≠ y, satisfies W ≠ Ŵ (coarse and refined coefficients coincide for d = 1).

*Proof.* (1) Let B be a finite equivalence relation with at most m classes of size at most m, and let C ⊇ B have exactly m classes of size m. A partial isomorphism p of B maps each class into one class and different classes into different classes, so it induces a partial injection of the set of classes of B. Extend it to a permutation π of the classes of C. For each class K of C, extend the injection K ∩ dom(p) → π(K) to a bijection K → π(K). The union of these bijections is an automorphism of C that extends p.
(2) For finite X, every orbit of Aut(A/X) outside X is infinite. Aut(A) preserves E, so it is not primitive on its single orbit of points; least supports imply this primitivity (`proof/09-least-supports.md`, Lemma 1.3 (1)).
(3) W is the space of the vectors with sum 0 on each class. For d = 1 the local coefficient at a point x is v(x) (one orbit of pairs ({x}, {x})), and at ∅ it is Σ v (one orbit of points). So E for points is F and E for ∅ is 0, and Ŵ is the space of the vectors with sum 0. For x, z in different classes, x − z ∈ Ŵ ∖ W. ∎

The failure in (3) is the same as for ordered structures without least supports (Example 2.17 of the note, for (Q, E, <)); it has nothing to do with EPPA. The program finds it: `run equivalence 2 1 2 5` gives the generator {0} + {1} on two equivalent points, S = four points in different classes, witness u = {0} + {1}, and a separating function of Evans whose restriction to V_S is the coordinate of {0}.

Commands `run equivalence FIELD D K 5` (all 7 equivalence relations S with 5 points; the exact instances use Evans, Theorem 2.8, for B; the failures need no theorem):

| field | d | K: generators | instances | not exact |
|---|---|---|---|---|
| F_2 | 1 | 1: 1, 2: 2, 3: 3, 4: 5 | 7, 14, 21, 35 | 0, 6, 0, 12 |
| F_2 | 2 | 2: 2, 3: 7, 4: 57 | 14, 49, 399 | 0, 8, 81 |
| F_2 | 3 | 3: 3, 4: 21 | 21, 147 | 0, 20 |
| F_3 | 1 | 1: 1, 2: 4, 3: 7, 4: 19 | 7, 28, 49, 133 | 0, 6, 6, 12 |
| F_3 | 2 | 2: 2, 3: 15, 4: 304 | 14, 105, 2128 | 0, 12, 326 |
| F_3 | 3 | 3: 3, 4: 30 of 55 | 21, 210 | 0, 36 |
| F_5 | 1 | 1: 1, 2: 6, 3: 20, 4: 30 of 82 | 7, 42, 140, 210 | 0, 6, 6, 6 |
| F_5 | 2 | 2: 2, 3: 33, 4: 30 of 2782 | 14, 231, 210 | 0, 16, 16 |
| F_5 | 3 | 3: 3, 4: 30 of 166 | 21, 210 | 0, 33 |
| Q (0, ±1) | 1 | 1: 1, 2: 4, 3: 7, 4: 19 | 7, 28, 49, 133 | 0, 6, 0, 12 |
| Q (0, ±1) | 2 | 2: 2, 3: 15, 4: 30 of 304 | 14, 105, 210 | 0, 10, 32 |
| Q (0, ±1) | 3 | 3: 3, 4: 30 of 55 | 21, 210 | 0, 28 |

("30 of 55" means a random sample of 30 of the 55 generators, `max-gen=30`.) The method `evans` is slow here (up to 1621 s for one run with one thread), because it visits all joint types of S and of every version.

### 4.7 The two methods agree

`run graph 2 2 3 4 method=both` (110 instances, 196 s) and `run twograph 2 2 3 4 method=both` (12 instances, 50 s): in every instance the space W ∩ V_S of method `local` (the local closure of the versions for B, which uses `cor:ramsey-main`) equals the space of method `evans` (Evans, Theorem 2.8, with all joint types). The program asserts this equality ("methods compared 110", "methods compared 12"). The two-graph run has 4 instances that are not exact, with both methods.

### 4.8 Larger generators, d = 4, and the remaining runs

Generators with 5 points (S with 6 points; `max-gen=M` means a random sample of M generators, seed 7):

| command | generators | instances | not exact | separated at |c| |
|---|---|---|---|---|
| `run graph 2 2 5 6` | 7864 of 7864 | 1,226,784 | 0 | |
| `run k3free 2 2 5 6` | 3000 of 3000 | 114,000 | 0 | |
| `run graph 2 3 5 6 local=refined` | 9840 of 9840 | 1,535,040 | 1308 (118 generators) | 0: 1308 |
| `run k3free 2 3 5 6 local=refined` | 3755 of 3755 | 142,690 | 211 (45 generators) | 0: 211 |
| `run graph 3 3 5 6 local=refined max-gen=3000` | 3000 of 264,996 | 468,000 | 0 | |
| `run k3free 3 3 5 6 local=refined max-gen=3000` | 3000 of 100,561 | 114,000 | 0 | |
| `run graph 5 3 5 6 local=refined max-gen=1500` | 1500 of 21,067,376 | 234,000 | 0 | |
| `run graph 0 3 5 6 local=refined max-gen=1500` | 1500 of 264,996 | 234,000 | 0 | |

The two printed failures of the run over F_2 for the random graph have the same S and the same witness u as Proposition 5.1, with generators that contain ∂{0,1,2,3} of the matching and one or two more 3-sets. All failures over F_2 are separated at c = ∅.

**d = 4.** Pure set, `run set FIELD 4 K 8` (one S with 8 points): F_2 with K = 4, 5, 6: 1, 4, 150 generators (all); F_3 with K = 4, 5, 6: 1, 10, and 3000 of 12784 (`max-gen=3000`); F_5 with K = 4, 5: 1, 32. No failure. (For F_5 and K = 6 the enumeration of 5^15 coefficient vectors is too long; I stopped that run.)

Random graph, d = 4, refined coefficients (`run graph FIELD 4 5 6 local=refined`, all 156 graphs S with 6 points):

| field | generators with 5 points | instances | not exact |
|---|---|---|---|
| F_2 | 420 of 420 | 65,520 | 0 |
| F_3 | 1568 of 1568 | 244,608 | 0 |
| F_5 | 1500 of 8656 (`max-gen=1500`) | 234,000 | 0 |

Over F_3 every 4-set c that induces a claw K_{1,3} or a triangle with an isolated point has |Aut(c)| = 6, so the hypothesis of [13a], Proposition 5.10, fails; still no failure appears at this size.

## 5. A failure of the refined reading in characteristic 2 for the random graph

**Proposition 5.1. PROVED.** Let R be the random graph, F a field of characteristic 2, and d = 3. Let g = ∂{0,1,2,3} = {0,1,2} + {0,1,3} + {0,2,3} + {1,2,3}, where the 4-set {0,1,2,3} induces the perfect matching with edges 02 and 13, and let W be the equivariant subspace generated by g. Let S = {0, ..., 5} induce the 5-cycle 0-2-4-1-3-0 and the isolated point 5, and let u be the sum of the ten 3-subsets of S that induce exactly one edge. Then u lies in the refined local closure Ŵ^r (so also in the coarse one), and u ∉ W.

R has EPPA, no algebraicity, least supports and twin rules ([13a], Lemmas 4.2, 4.6). So, in characteristic 2, reading (R2) with refined local coefficients fails already for the random graph at d = 3. This complements [13a], Example 5.13 (the two-graph, d = 2) and Corollary 5.12 (characteristic 0).

*Proof.* The proof computes the refined local coefficients of g and u, and separates u from W by a function that depends on an order of B.

Call a 3-set *of type K* if it induces one edge, and in it call the two ends of the edge the *ends* and the third point the *isolated point*. Both g and u are sums of 3-sets of type K (every 3-subset of a perfect matching has type K). So all coordinates for other orbits of 3-sets are 0 for g, for u and for E^r.

*Step 1: the sets E^r.* By Lemma 1.2 they are spanned by the coefficients of g. We list the refined coordinates of type K and the values for g.
- m = 3: E^r = F for the three orbits of enumerated sets of type K (g ≠ 0). No condition.
- m = 2, an enumerated edge (x, y): the coordinate is Σ { v({x,y,z}) : {x,y,z} of type K }. For g at (0, 2): {0,1,2} + {0,2,3}, the value 2 = 0. So E^r = 0. Condition: for every edge xy, Σ_z v({x, y, z}) = 0, the sum over the points z adjacent to neither x nor y.
- m = 2, an enumerated non-edge (x, y): the coordinates are α_v(x, y) = Σ { v({x,y,z}) : z ~ x, z ≁ y } (x an end, y isolated) and α_v(y, x). For g at (0, 1): {0,1,2} gives α(0,1) = 1, and {0,1,3} gives α(1,0) = 1; the other non-edges of the matching behave in the same way. So E^r = F·(1, 1). Condition: α_v(x, y) = α_v(y, x).
- m = 1, a point x: the coordinates are e_x(v) (sets where x is an end) and i_x(v) (sets where x is isolated). For g at 0: e_0 = 2 = 0 ({0,1,2}, {0,2,3}), i_0 = 1 ({0,1,3}). By symmetry E^r = F·(0, 1). Condition: e_x(v) = 0.
- m = 0: the sum of the coefficients; for g it is 4 = 0. Condition: Σ v = 0.

*Step 2: u ∈ Ŵ^r.* In the 5-cycle C, every edge has exactly one point of C adjacent to neither end; the point 5 is adjacent to no point. So the ten sets of u are: the five sets {x, y, z} with xy an edge of C and z ∈ C adjacent to neither, and the five sets {x, y, 5} with xy an edge of C.
- Edge xy of C: two sets of u contain it (the one with z ∈ C and the one with 5). The sum is 2 = 0.
- Non-edge {x, y} inside C (a diagonal): x has two neighbours in C, and exactly one of them is adjacent to y. So α_u(x, y) = 1, and in the same way α_u(y, x) = 1.
- Non-edge {x, 5} with x ∈ C: α_u(x, 5) = 2 = 0 (both neighbours of x), α_u(5, x) = 0.
- Point x ∈ C: x is an end of the sets of u that contain one of its two edges, two sets for each edge; so e_x(u) = 4 = 0. The point 5 is never an end: e_5(u) = 0.
- Σ u = 10 = 0.
All conditions of Step 1 hold, so u ∈ Ŵ^r. By [13a], Lemma 5.3 (1), u is also in the coarse closure.

*Step 3: u ∉ W.* Let R^< be R with an independent generic linear order (the random ordered graph, B in Lemma 1.1). Since R^< realises every finite ordered graph, we may choose the copy of S in R so that the order induces 0 < 1 < ... < 5 on it; by homogeneity of R the choice of the copy does not matter. For a 3-set a of type K, put h(a) = 1 if the isolated point lies between the two ends in the order, and h(a) = 0 otherwise. Let f(v) = Σ_a h(a) v(a), the sum over the 3-sets of type K. The function f is Aut(R^<)-invariant. The versions of g are g on the three orderings of the perfect matching:
- edges {0,1}, {2,3}: no isolated point lies between the ends; f = 0;
- edges {0,2}, {1,3}: h = 1 for {0,1,2} and {1,2,3}; f = 2 = 0;
- edges {0,3}, {1,2}: h = 1 for {0,1,3} and {0,2,3}; f = 2 = 0.
So f vanishes on every version, hence on every Aut(R^<)-translate of a version, hence on W by Lemma 1.1. In u, the sets with the isolated point between the ends are {0,1,2} (edge 02), {1,2,3} (edge 13) and {2,3,4} (edge 24); for the sets {x, y, 5} the isolated point 5 is the largest. So f(u) = 3 = 1 ≠ 0, and u ∉ W. ∎

The program finds the same function f (`rg3b 2`). For F_3, F_5 and Q the refined closure of g is exact on this S, and on all 156 graphs S with 6 points for all generators with 4 points (Section 4.3). The same proof works word for word for the random K_n-free graph, n ≥ 3 (the matching and the 5-cycle are triangle-free; EPPA by [SS], Corollary 1.9, as cited in [13a]), and the program finds the same instance for the K_3-free graph (Section 4.4).

**Remark 5.2 (the mechanism; it is the analogue of (O6)). PROVED.** Let F have characteristic 2. Let Z_K be the space of the vectors v supported on 3-sets of type K with α_v(p, q) = α_v(q, p) for every non-edge {p, q}. For a finite linear order < on the support of v, let f_<(v) = Σ_a h_<(a) v(a), with h_< as in Step 3. Then f_<(v) does not depend on <. So φ(v) := f_<(v) is an Aut(R)-invariant linear function on the Aut(R)-invariant subspace Z_K, and W' = Z_K ∩ ker φ is an equivariant subspace with u ∈ Ŵ'^r ∖ W' (the vector g lies in W', and Step 1 shows that E^r of W' contains the coefficients of g).

*Proof.* Any two orders differ by a sequence of exchanges of two neighbours p, q. Such an exchange changes h(a) only if a contains p and q. If pq is an edge, the third point of a is isolated, and it is between p and q in neither order. If pq is a non-edge, a = {p, q, r} has type K only if r is adjacent to exactly one of p, q, and then the exchange changes h(a) for every such r. So f changes by α_v(p, q) + α_v(q, p) = 2 α_v(p, q) = 0. ∎

**Remark 5.3 (the failing step). PROVED.** Let Q be the orbit of the 3-sets of type K, and let V = {v ∈ Z_K : Σ v = 0}. Then V ⊆ I_Q is Aut(R)-invariant, and φ restricted to V is a non-zero Aut(R)-invariant linear function: u ∈ V by Step 2 and φ(u) = 1. By [13a], Lemma 3.1 (iv), the conclusion of `lem:fixed-classes` fails for Γ = Aut(R), X = ∅ and this orbit Q in characteristic 2. This is the same location as for the two-graph ([13b], Proposition 6.4). In the note the corresponding function f_< is a local coefficient at ∅ for the ordered structure R^< (it is Aut(R^<)-invariant), so it is seen by the local closure of B; without the order it is a global invariant that no local coefficient sees.

## 6. Discussion: what the computations say about Q1 in reading (R2)

1. **The coarse reading is not a good analogue.** It fails for the random graph and the random K_3-free graph at d = 3 over every tested field, and at d = 4 over F_3, F_5, Q (chiral orbits). These failures do not come from the passage from Ramsey to EPPA: the coarse coefficients forget which point of b plays which role ([13a], Prop. 5.1; Section 4.3) or the orientation of a chiral orbit ([13b], Prop. 6.6).
2. **The refined reading in characteristic different from 2.** Over F_3, F_5 and Q, no failure was found for the refined coefficients: pure set (d ≤ 4), random graph and K_3-free graph (d ≤ 3; all generators with at most 4 points and samples with 5 points; all S with 6 points), two-graph (d ≤ 3; at d = 2 all generators with 5 points over F_3), 3-hypergraph (d ≤ 3). This agrees with [13a], Corollary 5.12 (characteristic 0, proved there for structures with EPPA, no algebraicity, least supports and twin rules), and it suggests that odd characteristic also works at d ≤ 3 for these structures, although 3 divides |Aut(A|c)| for some 3-sets c (so the hypothesis of [13a], Proposition 5.10, fails over F_3).
3. **Characteristic 2.** The refined reading fails for the two-graph at d = 2 ((O6)) and d = 3 (Section 4.5), and for the random graph and the random K_n-free graphs at d = 3 (Proposition 5.1; many more failures with 5-point generators, Section 4.8). All these structures have EPPA, no algebraicity, least supports and twin rules. For (O6) and Proposition 5.1 the mechanism is the same: a Ramsey expansion B has an Aut(B)-invariant count (edges of a presentation; isolated points between the ends) which, on a subspace defined by local conditions, does not depend on the expansion, because the moves between expansions (switching; exchange of two neighbours in the order) change the count by twice a local coefficient. So the count is an Aut(A)-invariant linear function that the local coefficients of A do not see. In proof terms, the conclusion of `lem:fixed-classes` fails for X = ∅ (Remark 5.3; [13b], Prop. 6.4): this is the step where Chapter 4 uses a fixed point of an extremely amenable group, and where [13a], Section 3, replaces it by an average over a finite group, which needs an odd group order in characteristic 2.
4. **Without least supports** (equivalence relations, Section 4.6) the conclusion fails already at d = 1, as for ordered structures; this is not related to EPPA.

## 7. Open questions

1. **Odd characteristic, refined reading.** Do EPPA, no algebraicity, least supports and twin rules give W = Ŵ^r over every field of odd characteristic, for every d? The runs found no failure for d ≤ 3 over F_3 and F_5 (Sections 4.1 to 4.5), although 3 divides |Aut(A|c)| for some 3-sets c, so that [13a], Proposition 5.10, does not apply over F_3. At d = 4 the runs found no failure for the random graph over F_2 and F_3 with all generators with 5 points, and over F_5 with a sample (Section 4.8); larger generators and larger d were not tested.
2. **Characteristic 2.** Which structures with EPPA (and no algebraicity, least supports) fail the refined reading over F_2? The runs show failures for the two-graph (d = 2, 3), the random graph and the K_3-free graph (d = 3), and none for the pure set (d ≤ 3) and the 3-hypergraph (d ≤ 3). Is every failure explained by the mechanism of Section 6, item 3 (a count of a Ramsey expansion that does not depend on the expansion on a subspace defined by local conditions)? Does the pure set fail at some d ≥ 4 over F_2?
3. **Several generators.** All runs use single generators. A failure may need several generators; this was not tested.
4. **Larger instances.** For d = 3 the runs use all generators with at most 4 points, and generators with 5 points for some structures (all of them over F_2, samples over F_3, F_5, Q; Section 4.8), and S with 6 or 7 points. The instance of Proposition 5.1 needs |S| = 6; the first failures for the coarse coefficients with the generator w_1 of [13a] need generators with 5 points.

## Appendix A. Summary lines of the runs

Each line is the summary line of one command `run CASE FIELD D K N [options]`, shortened: case | field | d | local coefficients of A (Coarse or Refined; for the pure set and for d ≤ 2 the two coincide) | K = number of points of the generators, generators used / all | N = number of points of S, structures S used / all | instances | not exact (generators with a failure) | sizes |c| of the tuples of the separating conditions | time. The lines for (N, E) use method `evans`; all others use method `local`.

The runs made outside the batch scripts (Sections 3, 4.1, 4.3, 4.7) are reported in those sections with their full output values:
`run a3 2 2 3 4`, `run a3 3 2 3 4`, `run a3 2 2 4 5`, `run ordgraph 3 2 3 5`; `run twograph FIELD 2 K N` (table of Section 4.1); `o6`; `rg3 FIELD`, `rg3b FIELD`, `rg4 FIELD`; `run graph 2 3 4 6 local=refined print=4`; `run graph 2 2 3 4 method=both` and `run twograph 2 2 3 4 method=both`.

```
pure set | F_2 | d=1 | Coarse | K=1 gens 1/1 | N=8 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_2 | d=1 | Coarse | K=2 gens 1/1 | N=8 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_2 | d=1 | Coarse | K=3 gens 1/1 | N=8 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_2 | d=1 | Coarse | K=4 gens 1/1 | N=8 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_2 | d=1 | Coarse | K=5 gens 1/1 | N=8 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_2 | d=2 | Coarse | K=2 gens 1/1 | N=7 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_2 | d=2 | Coarse | K=3 gens 2/2 | N=7 S 1/1 | inst 2 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_2 | d=2 | Coarse | K=4 gens 7/7 | N=7 S 1/1 | inst 7 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_2 | d=2 | Coarse | K=5 gens 23/23 | N=7 S 1/1 | inst 23 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_2 | d=3 | Coarse | K=3 gens 1/1 | N=7 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_2 | d=3 | Coarse | K=4 gens 3/3 | N=7 S 1/1 | inst 3 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_2 | d=3 | Coarse | K=5 gens 29/29 | N=7 S 1/1 | inst 29 | not exact 0 (0 gens) | {} | 0.1 s
pure set | F_3 | d=1 | Coarse | K=1 gens 1/1 | N=8 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_3 | d=1 | Coarse | K=2 gens 2/2 | N=8 S 1/1 | inst 2 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_3 | d=1 | Coarse | K=3 gens 2/2 | N=8 S 1/1 | inst 2 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_3 | d=1 | Coarse | K=4 gens 3/3 | N=8 S 1/1 | inst 3 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_3 | d=1 | Coarse | K=5 gens 3/3 | N=8 S 1/1 | inst 3 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_3 | d=2 | Coarse | K=2 gens 1/1 | N=7 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_3 | d=2 | Coarse | K=3 gens 4/4 | N=7 S 1/1 | inst 4 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_3 | d=2 | Coarse | K=4 gens 30/30 | N=7 S 1/1 | inst 30 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_3 | d=2 | Coarse | K=5 gens 370/370 | N=7 S 1/1 | inst 370 | not exact 0 (0 gens) | {} | 0.4 s
pure set | F_3 | d=3 | Coarse | K=3 gens 1/1 | N=7 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_3 | d=3 | Coarse | K=4 gens 7/7 | N=7 S 1/1 | inst 7 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_3 | d=3 | Coarse | K=5 gens 397/397 | N=7 S 1/1 | inst 397 | not exact 0 (0 gens) | {} | 0.5 s
pure set | F_5 | d=1 | Coarse | K=1 gens 1/1 | N=8 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_5 | d=1 | Coarse | K=2 gens 3/3 | N=8 S 1/1 | inst 3 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_5 | d=1 | Coarse | K=3 gens 5/5 | N=8 S 1/1 | inst 5 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_5 | d=1 | Coarse | K=4 gens 10/10 | N=8 S 1/1 | inst 10 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_5 | d=1 | Coarse | K=5 gens 14/14 | N=8 S 1/1 | inst 14 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_5 | d=2 | Coarse | K=2 gens 1/1 | N=7 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_5 | d=2 | Coarse | K=3 gens 8/8 | N=7 S 1/1 | inst 8 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_5 | d=2 | Coarse | K=4 gens 220/220 | N=7 S 1/1 | inst 220 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_5 | d=2 | Coarse | K=5 gens 22305/22305 | N=7 S 1/1 | inst 22305 | not exact 0 (0 gens) | {} | 26.7 s
pure set | F_5 | d=3 | Coarse | K=3 gens 1/1 | N=7 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_5 | d=3 | Coarse | K=4 gens 18/18 | N=7 S 1/1 | inst 18 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_5 | d=3 | Coarse | K=5 gens 22515/22515 | N=7 S 1/1 | inst 22515 | not exact 0 (0 gens) | {} | 36.9 s
pure set | Q | d=1 | Coarse | K=1 gens 1/1 | N=8 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | Q | d=1 | Coarse | K=2 gens 2/2 | N=8 S 1/1 | inst 2 | not exact 0 (0 gens) | {} | 0.0 s
pure set | Q | d=1 | Coarse | K=3 gens 2/2 | N=8 S 1/1 | inst 2 | not exact 0 (0 gens) | {} | 0.0 s
pure set | Q | d=1 | Coarse | K=4 gens 3/3 | N=8 S 1/1 | inst 3 | not exact 0 (0 gens) | {} | 0.0 s
pure set | Q | d=1 | Coarse | K=5 gens 3/3 | N=8 S 1/1 | inst 3 | not exact 0 (0 gens) | {} | 0.0 s
pure set | Q | d=2 | Coarse | K=2 gens 1/1 | N=7 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | Q | d=2 | Coarse | K=3 gens 4/4 | N=7 S 1/1 | inst 4 | not exact 0 (0 gens) | {} | 0.0 s
pure set | Q | d=2 | Coarse | K=4 gens 30/30 | N=7 S 1/1 | inst 30 | not exact 0 (0 gens) | {} | 0.0 s
pure set | Q | d=2 | Coarse | K=5 gens 370/370 | N=7 S 1/1 | inst 370 | not exact 0 (0 gens) | {} | 2.4 s
pure set | Q | d=3 | Coarse | K=3 gens 1/1 | N=7 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | Q | d=3 | Coarse | K=4 gens 7/7 | N=7 S 1/1 | inst 7 | not exact 0 (0 gens) | {} | 0.0 s
pure set | Q | d=3 | Coarse | K=5 gens 397/397 | N=7 S 1/1 | inst 397 | not exact 0 (0 gens) | {} | 2.5 s
random graph | F_2 | d=1 | Coarse | K=1 gens 1/1 | N=6 S 156/156 | inst 156 | not exact 0 (0 gens) | {} | 0.0 s
random graph | F_2 | d=1 | Coarse | K=2 gens 2/2 | N=6 S 156/156 | inst 312 | not exact 0 (0 gens) | {} | 0.1 s
random graph | F_2 | d=1 | Coarse | K=3 gens 4/4 | N=6 S 156/156 | inst 624 | not exact 0 (0 gens) | {} | 0.1 s
random graph | F_2 | d=1 | Coarse | K=4 gens 11/11 | N=6 S 156/156 | inst 1716 | not exact 0 (0 gens) | {} | 0.1 s
random graph | F_2 | d=2 | Coarse | K=2 gens 2/2 | N=6 S 156/156 | inst 312 | not exact 0 (0 gens) | {} | 0.1 s
random graph | F_2 | d=2 | Coarse | K=3 gens 10/10 | N=6 S 156/156 | inst 1560 | not exact 0 (0 gens) | {} | 0.2 s
random graph | F_2 | d=2 | Coarse | K=4 gens 177/177 | N=6 S 156/156 | inst 27612 | not exact 0 (0 gens) | {} | 1.3 s
random graph | F_2 | d=3 | Coarse | K=3 gens 4/4 | N=6 S 156/156 | inst 624 | not exact 0 (0 gens) | {} | 0.3 s
random graph | F_2 | d=3 | Refined | K=3 gens 4/4 | N=6 S 156/156 | inst 624 | not exact 0 (0 gens) | {} | 0.4 s
random graph | F_2 | d=3 | Coarse | K=4 gens 59/59 | N=6 S 156/156 | inst 9204 | not exact 260 (6 gens) | {0: 31, 1: 128, 2: 101} | 1.9 s
random graph | F_2 | d=3 | Refined | K=4 gens 59/59 | N=6 S 156/156 | inst 9204 | not exact 2 (2 gens) | {0: 2} | 2.5 s
random graph | F_3 | d=1 | Coarse | K=1 gens 1/1 | N=6 S 156/156 | inst 156 | not exact 0 (0 gens) | {} | 0.0 s
random graph | F_3 | d=1 | Coarse | K=2 gens 4/4 | N=6 S 156/156 | inst 624 | not exact 0 (0 gens) | {} | 0.1 s
random graph | F_3 | d=1 | Coarse | K=3 gens 10/10 | N=6 S 156/156 | inst 1560 | not exact 0 (0 gens) | {} | 0.1 s
random graph | F_3 | d=1 | Coarse | K=4 gens 50/50 | N=6 S 156/156 | inst 7800 | not exact 0 (0 gens) | {} | 0.1 s
random graph | F_3 | d=2 | Coarse | K=2 gens 2/2 | N=6 S 156/156 | inst 312 | not exact 0 (0 gens) | {} | 0.1 s
random graph | F_3 | d=2 | Coarse | K=3 gens 22/22 | N=6 S 156/156 | inst 3432 | not exact 0 (0 gens) | {} | 0.2 s
random graph | F_3 | d=2 | Coarse | K=4 gens 1080/1080 | N=6 S 156/156 | inst 168480 | not exact 0 (0 gens) | {} | 5.8 s
random graph | F_3 | d=3 | Coarse | K=3 gens 4/4 | N=6 S 156/156 | inst 624 | not exact 0 (0 gens) | {} | 0.2 s
random graph | F_3 | d=3 | Refined | K=3 gens 4/4 | N=6 S 156/156 | inst 624 | not exact 0 (0 gens) | {} | 0.4 s
random graph | F_3 | d=3 | Coarse | K=4 gens 166/166 | N=6 S 156/156 | inst 25896 | not exact 204 (2 gens) | {0: 78, 1: 43, 2: 83} | 5.8 s
random graph | F_3 | d=3 | Refined | K=4 gens 166/166 | N=6 S 156/156 | inst 25896 | not exact 0 (0 gens) | {} | 7.3 s
random graph | F_5 | d=1 | Coarse | K=1 gens 1/1 | N=6 S 156/156 | inst 156 | not exact 0 (0 gens) | {} | 0.0 s
random graph | F_5 | d=1 | Coarse | K=2 gens 6/6 | N=6 S 156/156 | inst 936 | not exact 0 (0 gens) | {} | 0.0 s
random graph | F_5 | d=1 | Coarse | K=3 gens 30/30 | N=6 S 156/156 | inst 4680 | not exact 0 (0 gens) | {} | 0.1 s
random graph | F_5 | d=1 | Coarse | K=4 gens 260/260 | N=6 S 156/156 | inst 40560 | not exact 0 (0 gens) | {} | 0.5 s
random graph | F_5 | d=2 | Coarse | K=2 gens 2/2 | N=6 S 156/156 | inst 312 | not exact 0 (0 gens) | {} | 0.1 s
random graph | F_5 | d=2 | Coarse | K=3 gens 50/50 | N=6 S 156/156 | inst 7800 | not exact 0 (0 gens) | {} | 0.5 s
random graph | F_5 | d=2 | Coarse | K=4 gens 11034/11034 | N=6 S 156/156 | inst 1721304 | not exact 0 (0 gens) | {} | 55.6 s
random graph | F_5 | d=3 | Coarse | K=3 gens 4/4 | N=6 S 156/156 | inst 624 | not exact 0 (0 gens) | {} | 0.3 s
random graph | F_5 | d=3 | Refined | K=3 gens 4/4 | N=6 S 156/156 | inst 624 | not exact 0 (0 gens) | {} | 0.3 s
random graph | F_5 | d=3 | Coarse | K=4 gens 560/560 | N=6 S 156/156 | inst 87360 | not exact 204 (2 gens) | {0: 99, 1: 25, 2: 80} | 15.9 s
random graph | F_5 | d=3 | Refined | K=4 gens 560/560 | N=6 S 156/156 | inst 87360 | not exact 0 (0 gens) | {} | 22.6 s
random graph | Q | d=1 | Coarse | K=1 gens 1/1 | N=6 S 156/156 | inst 156 | not exact 0 (0 gens) | {} | 0.0 s
random graph | Q | d=1 | Coarse | K=2 gens 4/4 | N=6 S 156/156 | inst 624 | not exact 0 (0 gens) | {} | 0.0 s
random graph | Q | d=1 | Coarse | K=3 gens 10/10 | N=6 S 156/156 | inst 1560 | not exact 0 (0 gens) | {} | 0.0 s
random graph | Q | d=1 | Coarse | K=4 gens 50/50 | N=6 S 156/156 | inst 7800 | not exact 0 (0 gens) | {} | 0.2 s
random graph | Q | d=2 | Coarse | K=2 gens 2/2 | N=6 S 156/156 | inst 312 | not exact 0 (0 gens) | {} | 0.1 s
random graph | Q | d=2 | Coarse | K=3 gens 22/22 | N=6 S 156/156 | inst 3432 | not exact 0 (0 gens) | {} | 0.6 s
random graph | Q | d=2 | Coarse | K=4 gens 1080/1080 | N=6 S 156/156 | inst 168480 | not exact 0 (0 gens) | {} | 32.8 s
random graph | Q | d=3 | Coarse | K=3 gens 4/4 | N=6 S 156/156 | inst 624 | not exact 0 (0 gens) | {} | 0.2 s
random graph | Q | d=3 | Refined | K=3 gens 4/4 | N=6 S 156/156 | inst 624 | not exact 0 (0 gens) | {} | 0.4 s
random graph | Q | d=3 | Coarse | K=4 gens 166/166 | N=6 S 156/156 | inst 25896 | not exact 202 (2 gens) | {0: 95, 1: 25, 2: 82} | 13.5 s
random graph | Q | d=3 | Refined | K=4 gens 166/166 | N=6 S 156/156 | inst 25896 | not exact 0 (0 gens) | {} | 16.6 s
random K_3-free graph | F_2 | d=1 | Coarse | K=1 gens 1/1 | N=6 S 38/38 | inst 38 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_2 | d=1 | Coarse | K=2 gens 2/2 | N=6 S 38/38 | inst 76 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_2 | d=1 | Coarse | K=3 gens 3/3 | N=6 S 38/38 | inst 114 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_2 | d=1 | Coarse | K=4 gens 7/7 | N=6 S 38/38 | inst 266 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_2 | d=2 | Coarse | K=2 gens 2/2 | N=6 S 38/38 | inst 76 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_2 | d=2 | Coarse | K=3 gens 8/8 | N=6 S 38/38 | inst 304 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_2 | d=2 | Coarse | K=4 gens 115/115 | N=6 S 38/38 | inst 4370 | not exact 0 (0 gens) | {} | 0.1 s
random K_3-free graph | F_2 | d=3 | Coarse | K=3 gens 3/3 | N=6 S 38/38 | inst 114 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_2 | d=3 | Refined | K=3 gens 3/3 | N=6 S 38/38 | inst 114 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_2 | d=3 | Coarse | K=4 gens 37/37 | N=6 S 38/38 | inst 1406 | not exact 36 (3 gens) | {0: 5, 1: 8, 2: 23} | 0.2 s
random K_3-free graph | F_2 | d=3 | Refined | K=4 gens 37/37 | N=6 S 38/38 | inst 1406 | not exact 1 (1 gens) | {0: 1} | 0.3 s
random K_3-free graph | F_3 | d=1 | Coarse | K=1 gens 1/1 | N=6 S 38/38 | inst 38 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_3 | d=1 | Coarse | K=2 gens 4/4 | N=6 S 38/38 | inst 152 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_3 | d=1 | Coarse | K=3 gens 8/8 | N=6 S 38/38 | inst 304 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_3 | d=1 | Coarse | K=4 gens 32/32 | N=6 S 38/38 | inst 1216 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_3 | d=2 | Coarse | K=2 gens 2/2 | N=6 S 38/38 | inst 76 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_3 | d=2 | Coarse | K=3 gens 18/18 | N=6 S 38/38 | inst 684 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_3 | d=2 | Coarse | K=4 gens 696/696 | N=6 S 38/38 | inst 26448 | not exact 0 (0 gens) | {} | 0.7 s
random K_3-free graph | F_3 | d=3 | Coarse | K=3 gens 3/3 | N=6 S 38/38 | inst 114 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_3 | d=3 | Refined | K=3 gens 3/3 | N=6 S 38/38 | inst 114 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_3 | d=3 | Coarse | K=4 gens 105/105 | N=6 S 38/38 | inst 3990 | not exact 44 (2 gens) | {0: 17, 1: 9, 2: 18} | 0.5 s
random K_3-free graph | F_3 | d=3 | Refined | K=4 gens 105/105 | N=6 S 38/38 | inst 3990 | not exact 0 (0 gens) | {} | 0.8 s
random K_3-free graph | F_5 | d=1 | Coarse | K=1 gens 1/1 | N=6 S 38/38 | inst 38 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_5 | d=1 | Coarse | K=2 gens 6/6 | N=6 S 38/38 | inst 228 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_5 | d=1 | Coarse | K=3 gens 25/25 | N=6 S 38/38 | inst 950 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_5 | d=1 | Coarse | K=4 gens 164/164 | N=6 S 38/38 | inst 6232 | not exact 0 (0 gens) | {} | 0.1 s
random K_3-free graph | F_5 | d=2 | Coarse | K=2 gens 2/2 | N=6 S 38/38 | inst 76 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_5 | d=2 | Coarse | K=3 gens 42/42 | N=6 S 38/38 | inst 1596 | not exact 0 (0 gens) | {} | 0.1 s
random K_3-free graph | F_5 | d=2 | Coarse | K=4 gens 7078/7078 | N=6 S 38/38 | inst 268964 | not exact 0 (0 gens) | {} | 7.6 s
random K_3-free graph | F_5 | d=3 | Coarse | K=3 gens 3/3 | N=6 S 38/38 | inst 114 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_5 | d=3 | Refined | K=3 gens 3/3 | N=6 S 38/38 | inst 114 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | F_5 | d=3 | Coarse | K=4 gens 353/353 | N=6 S 38/38 | inst 13414 | not exact 44 (2 gens) | {0: 22, 1: 5, 2: 17} | 1.8 s
random K_3-free graph | F_5 | d=3 | Refined | K=4 gens 353/353 | N=6 S 38/38 | inst 13414 | not exact 0 (0 gens) | {} | 2.2 s
random K_3-free graph | Q | d=1 | Coarse | K=1 gens 1/1 | N=6 S 38/38 | inst 38 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | Q | d=1 | Coarse | K=2 gens 4/4 | N=6 S 38/38 | inst 152 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | Q | d=1 | Coarse | K=3 gens 8/8 | N=6 S 38/38 | inst 304 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | Q | d=1 | Coarse | K=4 gens 32/32 | N=6 S 38/38 | inst 1216 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | Q | d=2 | Coarse | K=2 gens 2/2 | N=6 S 38/38 | inst 76 | not exact 0 (0 gens) | {} | 0.0 s
random K_3-free graph | Q | d=2 | Coarse | K=3 gens 18/18 | N=6 S 38/38 | inst 684 | not exact 0 (0 gens) | {} | 0.1 s
random K_3-free graph | Q | d=2 | Coarse | K=4 gens 696/696 | N=6 S 38/38 | inst 26448 | not exact 0 (0 gens) | {} | 3.5 s
random K_3-free graph | Q | d=3 | Coarse | K=3 gens 3/3 | N=6 S 38/38 | inst 114 | not exact 0 (0 gens) | {} | 0.1 s
random K_3-free graph | Q | d=3 | Refined | K=3 gens 3/3 | N=6 S 38/38 | inst 114 | not exact 0 (0 gens) | {} | 0.1 s
random K_3-free graph | Q | d=3 | Coarse | K=4 gens 105/105 | N=6 S 38/38 | inst 3990 | not exact 43 (2 gens) | {0: 20, 1: 5, 2: 18} | 1.8 s
random K_3-free graph | Q | d=3 | Refined | K=4 gens 105/105 | N=6 S 38/38 | inst 3990 | not exact 0 (0 gens) | {} | 2.4 s
random 3-hypergraph | F_2 | d=1 | Coarse | K=1 gens 1/1 | N=6 S 2136/2136 | inst 2136 | not exact 0 (0 gens) | {} | 1.2 s
random 3-hypergraph | F_2 | d=1 | Coarse | K=2 gens 1/1 | N=6 S 2136/2136 | inst 2136 | not exact 0 (0 gens) | {} | 1.1 s
random 3-hypergraph | F_2 | d=1 | Coarse | K=3 gens 2/2 | N=6 S 2136/2136 | inst 4272 | not exact 0 (0 gens) | {} | 1.2 s
random 3-hypergraph | F_2 | d=1 | Coarse | K=4 gens 5/5 | N=6 S 2136/2136 | inst 10680 | not exact 0 (0 gens) | {} | 1.2 s
random 3-hypergraph | F_2 | d=2 | Coarse | K=2 gens 1/1 | N=6 S 2136/2136 | inst 2136 | not exact 0 (0 gens) | {} | 1.4 s
random 3-hypergraph | F_2 | d=2 | Coarse | K=3 gens 4/4 | N=6 S 2136/2136 | inst 8544 | not exact 0 (0 gens) | {} | 1.8 s
random 3-hypergraph | F_2 | d=2 | Coarse | K=4 gens 56/56 | N=6 S 2136/2136 | inst 119616 | not exact 0 (0 gens) | {} | 5.6 s
random 3-hypergraph | F_2 | d=3 | Coarse | K=3 gens 2/2 | N=6 S 2136/2136 | inst 4272 | not exact 0 (0 gens) | {} | 2.4 s
random 3-hypergraph | F_2 | d=3 | Refined | K=3 gens 2/2 | N=6 S 2136/2136 | inst 4272 | not exact 0 (0 gens) | {} | 2.6 s
random 3-hypergraph | F_2 | d=3 | Coarse | K=4 gens 22/22 | N=6 S 2136/2136 | inst 46992 | not exact 0 (0 gens) | {} | 8.2 s
random 3-hypergraph | F_2 | d=3 | Refined | K=4 gens 22/22 | N=6 S 2136/2136 | inst 46992 | not exact 0 (0 gens) | {} | 13.2 s
random 3-hypergraph | F_3 | d=1 | Coarse | K=1 gens 1/1 | N=6 S 2136/2136 | inst 2136 | not exact 0 (0 gens) | {} | 1.3 s
random 3-hypergraph | F_3 | d=1 | Coarse | K=2 gens 2/2 | N=6 S 2136/2136 | inst 4272 | not exact 0 (0 gens) | {} | 1.3 s
random 3-hypergraph | F_3 | d=1 | Coarse | K=3 gens 4/4 | N=6 S 2136/2136 | inst 8544 | not exact 0 (0 gens) | {} | 1.3 s
random 3-hypergraph | F_3 | d=1 | Coarse | K=4 gens 19/19 | N=6 S 2136/2136 | inst 40584 | not exact 0 (0 gens) | {} | 1.4 s
random 3-hypergraph | F_3 | d=2 | Coarse | K=2 gens 1/1 | N=6 S 2136/2136 | inst 2136 | not exact 0 (0 gens) | {} | 1.5 s
random 3-hypergraph | F_3 | d=2 | Coarse | K=3 gens 8/8 | N=6 S 2136/2136 | inst 17088 | not exact 0 (0 gens) | {} | 2.1 s
random 3-hypergraph | F_3 | d=2 | Coarse | K=4 gens 309/309 | N=6 S 2136/2136 | inst 660024 | not exact 0 (0 gens) | {} | 27.7 s
random 3-hypergraph | F_3 | d=3 | Coarse | K=3 gens 2/2 | N=6 S 2136/2136 | inst 4272 | not exact 0 (0 gens) | {} | 3.0 s
random 3-hypergraph | F_3 | d=3 | Refined | K=3 gens 2/2 | N=6 S 2136/2136 | inst 4272 | not exact 0 (0 gens) | {} | 3.0 s
random 3-hypergraph | F_3 | d=3 | Coarse | K=4 gens 57/57 | N=6 S 2136/2136 | inst 121752 | not exact 0 (0 gens) | {} | 23.9 s
random 3-hypergraph | F_3 | d=3 | Refined | K=4 gens 57/57 | N=6 S 2136/2136 | inst 121752 | not exact 0 (0 gens) | {} | 35.1 s
random 3-hypergraph | F_5 | d=1 | Coarse | K=1 gens 1/1 | N=6 S 2136/2136 | inst 2136 | not exact 0 (0 gens) | {} | 1.8 s
random 3-hypergraph | F_5 | d=1 | Coarse | K=2 gens 3/3 | N=6 S 2136/2136 | inst 6408 | not exact 0 (0 gens) | {} | 1.7 s
random 3-hypergraph | F_5 | d=1 | Coarse | K=3 gens 10/10 | N=6 S 2136/2136 | inst 21360 | not exact 0 (0 gens) | {} | 1.7 s
random 3-hypergraph | F_5 | d=1 | Coarse | K=4 gens 86/86 | N=6 S 2136/2136 | inst 183696 | not exact 0 (0 gens) | {} | 3.9 s
random 3-hypergraph | F_5 | d=2 | Coarse | K=2 gens 1/1 | N=6 S 2136/2136 | inst 2136 | not exact 0 (0 gens) | {} | 2.1 s
random 3-hypergraph | F_5 | d=2 | Coarse | K=3 gens 16/16 | N=6 S 2136/2136 | inst 34176 | not exact 0 (0 gens) | {} | 4.3 s
random 3-hypergraph | F_5 | d=2 | Coarse | K=4 gens 2915/2915 | N=6 S 2136/2136 | inst 6226440 | not exact 0 (0 gens) | {} | 265.7 s
random 3-hypergraph | F_5 | d=3 | Coarse | K=3 gens 2/2 | N=6 S 2136/2136 | inst 4272 | not exact 0 (0 gens) | {} | 2.8 s
random 3-hypergraph | F_5 | d=3 | Refined | K=3 gens 2/2 | N=6 S 2136/2136 | inst 4272 | not exact 0 (0 gens) | {} | 2.7 s
random 3-hypergraph | F_5 | d=3 | Coarse | K=4 gens 176/176 | N=6 S 2136/2136 | inst 375936 | not exact 0 (0 gens) | {} | 52.5 s
random 3-hypergraph | F_5 | d=3 | Refined | K=4 gens 176/176 | N=6 S 2136/2136 | inst 375936 | not exact 0 (0 gens) | {} | 83.2 s
random 3-hypergraph | Q | d=1 | Coarse | K=1 gens 1/1 | N=6 S 2136/2136 | inst 2136 | not exact 0 (0 gens) | {} | 1.5 s
random 3-hypergraph | Q | d=1 | Coarse | K=2 gens 2/2 | N=6 S 2136/2136 | inst 4272 | not exact 0 (0 gens) | {} | 1.4 s
random 3-hypergraph | Q | d=1 | Coarse | K=3 gens 4/4 | N=6 S 2136/2136 | inst 8544 | not exact 0 (0 gens) | {} | 1.4 s
random 3-hypergraph | Q | d=1 | Coarse | K=4 gens 19/19 | N=6 S 2136/2136 | inst 40584 | not exact 0 (0 gens) | {} | 2.6 s
random 3-hypergraph | Q | d=2 | Coarse | K=2 gens 1/1 | N=6 S 2136/2136 | inst 2136 | not exact 0 (0 gens) | {} | 2.2 s
random 3-hypergraph | Q | d=2 | Coarse | K=3 gens 8/8 | N=6 S 2136/2136 | inst 17088 | not exact 0 (0 gens) | {} | 4.2 s
random 3-hypergraph | Q | d=2 | Coarse | K=4 gens 309/309 | N=6 S 2136/2136 | inst 660024 | not exact 0 (0 gens) | {} | 86.9 s
random 3-hypergraph | Q | d=3 | Coarse | K=3 gens 2/2 | N=6 S 2136/2136 | inst 4272 | not exact 0 (0 gens) | {} | 4.1 s
random 3-hypergraph | Q | d=3 | Refined | K=3 gens 2/2 | N=6 S 2136/2136 | inst 4272 | not exact 0 (0 gens) | {} | 6.6 s
random 3-hypergraph | Q | d=3 | Coarse | K=4 gens 57/57 | N=6 S 2136/2136 | inst 121752 | not exact 0 (0 gens) | {} | 83.2 s
random 3-hypergraph | Q | d=3 | Refined | K=4 gens 57/57 | N=6 S 2136/2136 | inst 121752 | not exact 0 (0 gens) | {} | 150.6 s
generic two-graph | F_2 | d=3 | Coarse | K=3 gens 2/2 | N=7 S 54/54 | inst 108 | not exact 0 (0 gens) | {} | 1.2 s
generic two-graph | F_2 | d=3 | Refined | K=3 gens 2/2 | N=7 S 54/54 | inst 108 | not exact 0 (0 gens) | {} | 1.3 s
generic two-graph | F_2 | d=3 | Coarse | K=4 gens 12/12 | N=7 S 54/54 | inst 648 | not exact 10 (2 gens) | {0: 10} | 1.6 s
generic two-graph | F_2 | d=3 | Refined | K=4 gens 12/12 | N=7 S 54/54 | inst 648 | not exact 10 (2 gens) | {0: 10} | 2.0 s
generic two-graph | F_2 | d=1 | Coarse | K=1 gens 1/1 | N=7 S 54/54 | inst 54 | not exact 0 (0 gens) | {} | 1.0 s
generic two-graph | F_2 | d=1 | Coarse | K=2 gens 1/1 | N=7 S 54/54 | inst 54 | not exact 0 (0 gens) | {} | 1.2 s
generic two-graph | F_2 | d=1 | Coarse | K=3 gens 2/2 | N=7 S 54/54 | inst 108 | not exact 0 (0 gens) | {} | 1.0 s
generic two-graph | F_2 | d=1 | Coarse | K=4 gens 3/3 | N=7 S 54/54 | inst 162 | not exact 0 (0 gens) | {} | 0.9 s
generic two-graph | F_3 | d=3 | Coarse | K=3 gens 2/2 | N=7 S 54/54 | inst 108 | not exact 0 (0 gens) | {} | 1.3 s
generic two-graph | F_3 | d=3 | Refined | K=3 gens 2/2 | N=7 S 54/54 | inst 108 | not exact 0 (0 gens) | {} | 1.5 s
generic two-graph | F_3 | d=3 | Coarse | K=4 gens 31/31 | N=7 S 54/54 | inst 1674 | not exact 0 (0 gens) | {} | 2.7 s
generic two-graph | F_3 | d=3 | Refined | K=4 gens 31/31 | N=7 S 54/54 | inst 1674 | not exact 0 (0 gens) | {} | 3.0 s
generic two-graph | F_3 | d=1 | Coarse | K=1 gens 1/1 | N=7 S 54/54 | inst 54 | not exact 0 (0 gens) | {} | 1.0 s
generic two-graph | F_3 | d=1 | Coarse | K=2 gens 2/2 | N=7 S 54/54 | inst 108 | not exact 0 (0 gens) | {} | 1.2 s
generic two-graph | F_3 | d=1 | Coarse | K=3 gens 4/4 | N=7 S 54/54 | inst 216 | not exact 0 (0 gens) | {} | 1.2 s
generic two-graph | F_3 | d=1 | Coarse | K=4 gens 11/11 | N=7 S 54/54 | inst 594 | not exact 0 (0 gens) | {} | 1.3 s
generic two-graph | F_5 | d=3 | Coarse | K=3 gens 2/2 | N=7 S 54/54 | inst 108 | not exact 0 (0 gens) | {} | 1.4 s
generic two-graph | F_5 | d=3 | Refined | K=3 gens 2/2 | N=7 S 54/54 | inst 108 | not exact 0 (0 gens) | {} | 1.2 s
generic two-graph | F_5 | d=3 | Coarse | K=4 gens 92/92 | N=7 S 54/54 | inst 4968 | not exact 0 (0 gens) | {} | 6.0 s
generic two-graph | F_5 | d=3 | Refined | K=4 gens 92/92 | N=7 S 54/54 | inst 4968 | not exact 0 (0 gens) | {} | 6.9 s
generic two-graph | F_5 | d=1 | Coarse | K=1 gens 1/1 | N=7 S 54/54 | inst 54 | not exact 0 (0 gens) | {} | 1.2 s
generic two-graph | F_5 | d=1 | Coarse | K=2 gens 3/3 | N=7 S 54/54 | inst 162 | not exact 0 (0 gens) | {} | 1.1 s
generic two-graph | F_5 | d=1 | Coarse | K=3 gens 10/10 | N=7 S 54/54 | inst 540 | not exact 0 (0 gens) | {} | 1.2 s
generic two-graph | F_5 | d=1 | Coarse | K=4 gens 46/46 | N=7 S 54/54 | inst 2484 | not exact 0 (0 gens) | {} | 1.3 s
generic two-graph | Q | d=3 | Coarse | K=3 gens 2/2 | N=7 S 54/54 | inst 108 | not exact 0 (0 gens) | {} | 1.6 s
generic two-graph | Q | d=3 | Refined | K=3 gens 2/2 | N=7 S 54/54 | inst 108 | not exact 0 (0 gens) | {} | 1.8 s
generic two-graph | Q | d=3 | Coarse | K=4 gens 31/31 | N=7 S 54/54 | inst 1674 | not exact 0 (0 gens) | {} | 7.6 s
generic two-graph | Q | d=3 | Refined | K=4 gens 31/31 | N=7 S 54/54 | inst 1674 | not exact 0 (0 gens) | {} | 9.1 s
generic two-graph | Q | d=1 | Coarse | K=1 gens 1/1 | N=7 S 54/54 | inst 54 | not exact 0 (0 gens) | {} | 1.0 s
generic two-graph | Q | d=1 | Coarse | K=2 gens 2/2 | N=7 S 54/54 | inst 108 | not exact 0 (0 gens) | {} | 1.1 s
generic two-graph | Q | d=1 | Coarse | K=3 gens 4/4 | N=7 S 54/54 | inst 216 | not exact 0 (0 gens) | {} | 0.9 s
generic two-graph | Q | d=1 | Coarse | K=4 gens 11/11 | N=7 S 54/54 | inst 594 | not exact 0 (0 gens) | {} | 1.2 s
generic two-graph | F_2 | d=3 | Coarse | K=5 gens 790/790 | N=6 S 16/16 | inst 12640 | not exact 26 (26 gens) | {0: 26} | 84.8 s
generic two-graph | F_2 | d=3 | Refined | K=5 gens 790/790 | N=6 S 16/16 | inst 12640 | not exact 26 (26 gens) | {0: 26} | 91.8 s
(N, E) | F_2 | d=1 | Coarse | K=1 gens 1/1 | N=5 S 7/7 | inst 7 | not exact 0 (0 gens) | {} | 0.0 s
(N, E) | F_2 | d=1 | Coarse | K=2 gens 2/2 | N=5 S 7/7 | inst 14 | not exact 6 (1 gens) | {} | 0.0 s
(N, E) | F_2 | d=1 | Coarse | K=3 gens 3/3 | N=5 S 7/7 | inst 21 | not exact 0 (0 gens) | {} | 0.4 s
(N, E) | F_2 | d=1 | Coarse | K=4 gens 5/5 | N=5 S 7/7 | inst 35 | not exact 12 (2 gens) | {} | 3.8 s
(N, E) | F_2 | d=2 | Coarse | K=2 gens 2/2 | N=5 S 7/7 | inst 14 | not exact 0 (0 gens) | {} | 0.0 s
(N, E) | F_2 | d=2 | Coarse | K=3 gens 7/7 | N=5 S 7/7 | inst 49 | not exact 8 (3 gens) | {} | 1.4 s
(N, E) | F_2 | d=2 | Coarse | K=4 gens 57/57 | N=5 S 7/7 | inst 399 | not exact 81 (23 gens) | {} | 191.5 s
(N, E) | F_2 | d=3 | Coarse | K=3 gens 3/3 | N=5 S 7/7 | inst 21 | not exact 0 (0 gens) | {} | 0.5 s
(N, E) | F_2 | d=3 | Coarse | K=4 gens 21/21 | N=5 S 7/7 | inst 147 | not exact 20 (11 gens) | {} | 58.7 s
(N, E) | F_3 | d=1 | Coarse | K=1 gens 1/1 | N=5 S 7/7 | inst 7 | not exact 0 (0 gens) | {} | 0.0 s
(N, E) | F_3 | d=1 | Coarse | K=2 gens 4/4 | N=5 S 7/7 | inst 28 | not exact 6 (1 gens) | {} | 0.1 s
(N, E) | F_3 | d=1 | Coarse | K=3 gens 7/7 | N=5 S 7/7 | inst 49 | not exact 6 (1 gens) | {} | 1.6 s
(N, E) | F_3 | d=1 | Coarse | K=4 gens 19/19 | N=5 S 7/7 | inst 133 | not exact 12 (2 gens) | {} | 45.0 s
(N, E) | F_3 | d=2 | Coarse | K=2 gens 2/2 | N=5 S 7/7 | inst 14 | not exact 0 (0 gens) | {} | 0.1 s
(N, E) | F_3 | d=2 | Coarse | K=3 gens 15/15 | N=5 S 7/7 | inst 105 | not exact 12 (4 gens) | {} | 5.8 s
(N, E) | F_3 | d=2 | Coarse | K=4 gens 304/304 | N=5 S 7/7 | inst 2128 | not exact 326 (88 gens) | {} | 1620.9 s
(N, E) | F_3 | d=3 | Coarse | K=3 gens 3/3 | N=5 S 7/7 | inst 21 | not exact 0 (0 gens) | {} | 0.5 s
(N, E) | F_3 | d=3 | Coarse | K=4 gens 30/55 | N=5 S 7/7 | inst 210 | not exact 36 (14 gens) | {} | 102.4 s
(N, E) | F_5 | d=1 | Coarse | K=1 gens 1/1 | N=5 S 7/7 | inst 7 | not exact 0 (0 gens) | {} | 0.0 s
(N, E) | F_5 | d=1 | Coarse | K=2 gens 6/6 | N=5 S 7/7 | inst 42 | not exact 6 (1 gens) | {} | 0.1 s
(N, E) | F_5 | d=1 | Coarse | K=3 gens 20/20 | N=5 S 7/7 | inst 140 | not exact 6 (1 gens) | {} | 5.2 s
(N, E) | F_5 | d=1 | Coarse | K=4 gens 30/82 | N=5 S 7/7 | inst 210 | not exact 6 (1 gens) | {} | 90.1 s
(N, E) | F_5 | d=2 | Coarse | K=2 gens 2/2 | N=5 S 7/7 | inst 14 | not exact 0 (0 gens) | {} | 0.0 s
(N, E) | F_5 | d=2 | Coarse | K=3 gens 33/33 | N=5 S 7/7 | inst 231 | not exact 16 (5 gens) | {} | 10.5 s
(N, E) | F_5 | d=2 | Coarse | K=4 gens 30/2782 | N=5 S 7/7 | inst 210 | not exact 16 (5 gens) | {} | 187.9 s
(N, E) | F_5 | d=3 | Coarse | K=3 gens 3/3 | N=5 S 7/7 | inst 21 | not exact 0 (0 gens) | {} | 0.4 s
(N, E) | F_5 | d=3 | Coarse | K=4 gens 30/166 | N=5 S 7/7 | inst 210 | not exact 33 (14 gens) | {} | 152.0 s
(N, E) | Q | d=1 | Coarse | K=1 gens 1/1 | N=5 S 7/7 | inst 7 | not exact 0 (0 gens) | {} | 0.0 s
(N, E) | Q | d=1 | Coarse | K=2 gens 4/4 | N=5 S 7/7 | inst 28 | not exact 6 (1 gens) | {} | 0.2 s
(N, E) | Q | d=1 | Coarse | K=3 gens 7/7 | N=5 S 7/7 | inst 49 | not exact 0 (0 gens) | {} | 1.8 s
(N, E) | Q | d=1 | Coarse | K=4 gens 19/19 | N=5 S 7/7 | inst 133 | not exact 12 (2 gens) | {} | 49.5 s
(N, E) | Q | d=2 | Coarse | K=2 gens 2/2 | N=5 S 7/7 | inst 14 | not exact 0 (0 gens) | {} | 0.1 s
(N, E) | Q | d=2 | Coarse | K=3 gens 15/15 | N=5 S 7/7 | inst 105 | not exact 10 (3 gens) | {} | 5.5 s
(N, E) | Q | d=2 | Coarse | K=4 gens 30/304 | N=5 S 7/7 | inst 210 | not exact 32 (8 gens) | {} | 178.7 s
(N, E) | Q | d=3 | Coarse | K=3 gens 3/3 | N=5 S 7/7 | inst 21 | not exact 0 (0 gens) | {} | 0.7 s
(N, E) | Q | d=3 | Coarse | K=4 gens 30/55 | N=5 S 7/7 | inst 210 | not exact 28 (12 gens) | {} | 142.8 s
random graph | F_2 | d=2 | Coarse | K=5 gens 7864/7864 | N=6 S 156/156 | inst 1226784 | not exact 0 (0 gens) | {} | 112.5 s
random K_3-free graph | F_2 | d=2 | Coarse | K=5 gens 3000/3000 | N=6 S 38/38 | inst 114000 | not exact 0 (0 gens) | {} | 12.6 s
random graph | F_2 | d=3 | Refined | K=5 gens 9840/9840 | N=6 S 156/156 | inst 1535040 | not exact 1308 (118 gens) | {0: 1308} | 720.5 s
random K_3-free graph | F_2 | d=3 | Refined | K=5 gens 3755/3755 | N=6 S 38/38 | inst 142690 | not exact 211 (45 gens) | {0: 211} | 64.5 s
random graph | F_3 | d=3 | Refined | K=5 gens 3000/264996 | N=6 S 156/156 | inst 468000 | not exact 0 (0 gens) | {} | 233.4 s
random K_3-free graph | F_3 | d=3 | Refined | K=5 gens 3000/100561 | N=6 S 38/38 | inst 114000 | not exact 0 (0 gens) | {} | 72.1 s
random graph | F_5 | d=3 | Refined | K=5 gens 1500/21067376 | N=6 S 156/156 | inst 234000 | not exact 0 (0 gens) | {} | 267.3 s
random graph | Q | d=3 | Refined | K=5 gens 1500/264996 | N=6 S 156/156 | inst 234000 | not exact 0 (0 gens) | {} | 399.9 s
pure set | F_2 | d=4 | Coarse | K=4 gens 1/1 | N=8 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_2 | d=4 | Coarse | K=5 gens 4/4 | N=8 S 1/1 | inst 4 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_2 | d=4 | Coarse | K=6 gens 150/150 | N=8 S 1/1 | inst 150 | not exact 0 (0 gens) | {} | 1.4 s
pure set | F_3 | d=4 | Coarse | K=4 gens 1/1 | N=8 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_3 | d=4 | Coarse | K=5 gens 10/10 | N=8 S 1/1 | inst 10 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_3 | d=4 | Coarse | K=6 gens 3000/12784 | N=8 S 1/1 | inst 3000 | not exact 0 (0 gens) | {} | 87.8 s
pure set | F_5 | d=4 | Coarse | K=4 gens 1/1 | N=8 S 1/1 | inst 1 | not exact 0 (0 gens) | {} | 0.0 s
pure set | F_5 | d=4 | Coarse | K=5 gens 32/32 | N=8 S 1/1 | inst 32 | not exact 0 (0 gens) | {} | 0.0 s
random graph | F_3 | d=4 | Refined | K=5 gens 1568/1568 | N=6 S 156/156 | inst 244608 | not exact 0 (0 gens) | {} | 807.6 s
random graph | F_2 | d=4 | Refined | K=5 gens 420/420 | N=6 S 156/156 | inst 65520 | not exact 0 (0 gens) | {} | 191.9 s
random graph | F_5 | d=4 | Refined | K=5 gens 1500/8656 | N=6 S 156/156 | inst 234000 | not exact 0 (0 gens) | {} | 1491.4 s
```
