# 13d. EPPA in place of Ramsey, reading (R2): exact computations

Status of this file: run 1, in progress (partial results). Nobody has checked it.

This file reports computations for the first question of the user (Q1: if we replace "Ramsey" by "EPPA", does a similar proof structure work?) in reading (R2): structures A without a linear order whose age has EPPA, the space Lin_F binom(A, d) of the d-element subsets, and local coefficients defined by the Aut(A)-orbits of pairs (a ⊇ b) of a d-set a and an m-set b (the "coarse" local coefficients of `proof/13a-eppa-method.md`, Section 1.3, and Definition 6.1 of `proof/13b-eppa-counterexamples.md`).

Program: `experiments/local-coefficients/examples/eppa13d_reducts.rs`. All commands run in `experiments/local-coefficients` after `cargo build --release --example eppa13d_reducts`, with `RAYON_NUM_THREADS=2`.

## 0. Claims

(The table is completed as the runs finish.)

| id | claim | status | place |
|---|---|---|---|
| D1 | The program reproduces the known numbers for A_3 (two-graph with a generic order, local coefficients of the note): F_2, d = 2: 64 instances, 14 not exact (3-point generators, 4-point S) and 20992 instances, 720 not exact (4-point generators, 5-point S); F_3: 160 instances, all exact | COMPUTED | Section 3 |
| D2 | (O6) is correct: generic two-graph T, F_2, d = 2, generator ∂{x,y,z} with {x,y,z} ∉ R, S a triple in R: not exact; the separating function is the number of edges of a presentation graph (modulo 2) | COMPUTED (the proof is in 13a, Ex. 5.13, and 13b, Thm 6.3) | Section 4.1 |
| D3 | T, d = 2: over F_3, F_5 and Q every tested instance is exact; over F_2 many are not, and every failure is separated by a condition at c = ∅ (edge and non-edge counts of a presentation graph) | COMPUTED | Section 4.1 |
| D4 | Random graph, d = 3: the vector v of 13a, Prop. 5.1, is in the local closure of the generator w_1 and not in W, over F_2, F_3, F_5 and Q | COMPUTED (the proof is in 13a, Prop. 5.1) | Section 4.3 |

## 1. Method

(in progress)

## 4. Results (partial)

### 4.1 The generic two-graph T, d = 2

Commands `run twograph FIELD 2 K N`. Each line: generators with exactly K points (all, up to isomorphism and scalars), all two-graphs S with exactly N points.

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

### 4.3 The random graph, d = 3

Command `rg3 FIELD`: the generator w_1 = {0,1,2} + {0,3,4} − {0,1,3} − {0,2,4} on the star with centre 0 and leaves 1, 2, 3, 4, and S = the six points of 13a, Prop. 5.1 (triangle 0, 1, 2; the point 3 + i adjacent to i only). For F = F_2, F_3, F_5, Q: the local side for A has dimension 1, W ∩ V_S = 0, the witness is ±v of 13a. The separating condition is at c = ∅; for Q it is f = 2·{0,1,3} + 2·{0,2,3} + {0,1,4} + 2·{1,2,4} + {0,2,5} + {1,2,5}, that is, a weighted count of the paths with two edges by the position of their centre in the order of B (weight 2 for the centre first, 1 for the centre in the middle).
