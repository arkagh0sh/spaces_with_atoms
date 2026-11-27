# An experiment on the conjecture on local coefficients

This crate tests Conjecture 2.12 of `experiment.tex` on finite instances. The
plan is in `../PLAN.md`. The results are in Table 2.1 of the note and in the
section "Results" below.

## What is tested

Fix a homogeneous structure 𝔸 with a linear order `<`, a number d and a field
F. An *instance* is a pair (T, S):

- T is a finite set of vectors of Lin_F (𝔸 choose d), the *generators*;
- S is a finite subset of 𝔸.

Let W be the equivariant subspace that T generates. Let Ŵ be the right-hand
side of the conjecture: the vectors whose local coefficients lie in the sets
E_Q of W. Let V_S be the space of the vectors with support in S. Always
W ⊆ Ŵ. The instance *agrees with* the conjecture if W ∩ V_S = Ŵ ∩ V_S.
Otherwise it *refutes* the conjecture.

The conjecture holds for 𝔸, d and F if and only if every instance agrees with
it. Indeed, let W be an equivariant subspace and v a vector of Ŵ outside W.
Each set E_Q is a subspace of a finite-dimensional space, and there are
finitely many orbits Q. So finitely many vectors of W generate a subspace
with the same sets E_Q. These vectors and the support of v form an instance
that refutes the conjecture.

## Method

The program computes three subspaces of V_S with

    certified  ⊆  W ∩ V_S  ⊆  omega  ⊆  Ŵ ∩ V_S.

**A. The local side** (`src/local.rs`). The sets E_Q are spanned by the local
coefficients of the generators at the tuples inside their supports. The
conditions at the tuples inside S give Ŵ ∩ V_S.

**B. Windows** (`src/window.rs`). A window is a finite structure of the age
that contains S. The span of all translates of the generators inside a
window, intersected with V_S, is a subspace of W ∩ V_S. This needs no
assumption. The windows are random; half of them are sparse.

**C. The criterion of Evans** (`src/evans.rs`). D. M. Evans, *Permutation
modules for Ramsey structures* (arXiv:2603.29606), Theorem 2.8: if 𝔸 is an
ω-categorical Ramsey structure and u has support in S, then

    u ∈ W   if and only if   Ω_S(u) ∈ Ω_S(W).

Here Ω_S sums the coefficients of a vector over each orbit of the pointwise
stabiliser of S. These orbits are the isomorphism types of the structures on
S and a d-set. The space Ω_S(W) is spanned by Ω_S of one translate of a
generator for each joint type of S and the support of the generator.

- The implication from left to right holds for every structure. So a linear
  function f on the orbits with f(Ω_S(t)) = 0 for every translate t and
  f(Ω_S(u)) ≠ 0 proves that u is not in W. The program checks such a function
  against all joint types in a second pass.
- For a Ramsey structure, every set of translates gives a subspace of
  W ∩ V_S. So the search can stop when it reaches Ŵ ∩ V_S.

The search of method C uses, in this order: the translates inside the windows
of method B; a short search over the joint types by increasing number of new
points; the translates inside many sparse and dense random windows; a search
over the joint types in which the new points have few relations with S; and
a search over all joint types up to a limit. Sparse windows have few
relations, so the same orbits over S occur in many windows, and translates of
different windows cancel.

The linear algebra is exact, over F_2, F_3, F_5 or ℚ (`src/field.rs`,
`src/linalg.rs`).

## Results of one instance

| result | meaning | assumption |
|---|---|---|
| certificate | every vector of a basis of Ŵ ∩ V_S is a combination of translates inside one window | none |
| Evans | Ŵ ∩ V_S ⊆ W by the criterion of Evans | 𝔸 is a Ramsey structure |
| counterexample | a vector of Ŵ ∩ V_S and a separating function, after a complete search | none |
| undecided | a limit of the search was reached, or 𝔸 is not a Ramsey structure and no window gave a certificate | |

## Structures

A structure is given by its age (`src/theory.rs`, `src/theories.rs`): a test
for the finite structures, and the possible relations of a new point. The
points of a finite structure are 0, …, n − 1 in the order `<`. The command
`check` tests on small structures that each age is closed under
substructures and has (strong) amalgamation.

| name | structure | entry of Table 1.1 | Ramsey |
|---|---|---|---|
| `ord` | (ℚ, <) | 2 | yes: Ramsey's theorem; KPT, Theorem 6.5 |
| `graph` | random ordered graph | 28 | yes: KPT, Theorem 6.2 |
| `triangle-free` | random K_3-free ordered graph | 29 | yes: KPT, Theorem 6.3 |
| `permutation` | universal homogeneous permutation | 25 | yes: Böttcher and Foniok |
| `tournament` | generic ordered tournament | 33 | yes: JLNW, Section 2 |
| `partial-order` | generic partial order with a linear extension | 34 | yes: JLNW, Section 2 |
| `hypergraph` | random ordered 3-uniform hypergraph | 31 | yes: KPT, Theorem 6.9 |
| `equivalence` | (ℚ, E, <) with infinitely many dense classes | 30 | no: KPT, Theorem 6.4 |
| `paired` | ℚ × {0, 1} with the lexicographic order, the pairs and the lower points | not in the table | yes |

KPT: Kechris, Pestov and Todorcevic, *Fraïssé limits, Ramsey theory, and
topological dynamics of automorphism groups*, 2005. JLNW: Jasiński, Laflamme,
Nguyen Van Thé and Woodrow, *Ramsey precompact expansions of homogeneous
directed graphs*, arXiv:1310.6466. Böttcher and Foniok, *Ramsey properties of
permutations*, Electronic Journal of Combinatorics 20(1), 2013.

The structure `paired` has algebraicity. It is a negative control.

## Commands

```bash
cargo test --release
```

```bash
cargo run --release -- check
```

```bash
cargo run --release -- run permutation --d 2 --field 3 --gen 4 --test 4
```

```bash
cargo run --release -- suite --quick
```

`run THEORY` tests one structure. The options are listed by the program when
it is called with no argument. `--gen K` is the largest number of points in
the support of a generator, and `--test S` is the number of points of S. For
a finite field, all generators up to a scalar factor are used (a random
sample if there are more than `--max-generators`). `--sets N` uses N random
sets of generators instead. `--no-orbits` indexes the local coefficients by
the injection alone; this is the second negative control.

`suite` runs all runs of the report. It prints one line for each run, the
first counterexample of each run, and the totals by structure and d. Without
`--quick`, the samples are four times larger.

Three examples help to inspect single instances: `slow` lists the instances
that take long, `show` prints one instance and its local side, and `windows`
tests sparse windows on one instance.

## Results

The numbers below are the output of `suite --quick` (seed 1, four cores,
about ten minutes).

### Totals by structure and d

| structure | d | instances | certificate | Evans | counterexamples | undecided |
|---|---|---|---|---|---|---|
| Ord | 1 | 402 | 402 | 0 | 0 | 0 |
| Ord | 2 | 1354 | 1344 | 10 | 0 | 0 |
| random ordered graph | 2 | 11008 | 5672 | 5336 | 0 | 0 |
| random K_3-free ordered graph | 2 | 10332 | 2791 | 7541 | 0 | 0 |
| Q x {0, 1} with pairs (negative control) | 1 | 4835 | 4515 | 28 | 292 | 0 |
| random ordered graph (without orbits) | 2 | 928 | 469 | 87 | 372 | 0 |
| universal permutation | 1 | 48 | 48 | 0 | 0 | 0 |
| universal permutation | 2 | 4840 | 2839 | 2001 | 0 | 0 |
| ordered generic tournament | 1 | 64 | 64 | 0 | 0 | 0 |
| ordered generic tournament | 2 | 10248 | 5645 | 4603 | 0 | 0 |
| partial order with a linear extension | 1 | 56 | 56 | 0 | 0 | 0 |
| partial order with a linear extension | 2 | 6856 | 3831 | 3025 | 0 | 0 |
| random ordered 3-uniform hypergraph | 1 | 4 | 4 | 0 | 0 | 0 |
| random ordered 3-uniform hypergraph | 2 | 2224 | 1140 | 1084 | 0 | 0 |
| random ordered 3-uniform hypergraph | 3 | 3680 | 2507 | 1164 | 0 | 9 |
| (Q, E, <) with dense classes | 1 | 40 | 32 | 0 | 8 | 0 |
| (Q, E, <) with dense classes | 2 | 1110 | 785 | 0 | 92 | 233 |

- No instance refutes the conjecture for `ord`, `graph`, `triangle-free`,
  `permutation`, `tournament`, `partial-order` and `hypergraph`.
- **The conjecture fails for (ℚ, E, <).** For d = 1, let W be the space of
  the vectors whose coefficients sum to 0 on every class of E. The local
  coefficients of W only say that the coefficients sum to 0. So x − z is in
  Ŵ but not in W, for two points x, z of different classes. See Example 2.15
  of the note. The program finds this instance and checks a separating
  function.
- The generic ordered tournament has the same automorphisms as the random
  ordered graph (an arc is an edge if it agrees with the order). So this run
  is a third run on a structure where the conjecture is known.
- The nine undecided instances of the hypergraph have d = 3 and generators
  with four points. The searches reached their limits. In an earlier run
  without dense windows, 48 instances were undecided.
- The undecided instances of (ℚ, E, <) have no certificate inside the six
  windows of method B. The criterion of Evans does not apply, because the
  structure is not a Ramsey structure.
- Both negative controls give counterexamples, as they must: the structure
  with algebraicity, and the local coefficients without the orbit in the
  index.

### Controls

| structure | d | field | generators | points of S | instances | proper | certificate | Evans | counterexamples | undecided | seconds |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Ord | 1 | F_2 | single, at most 2 points | 3 | 2 | 1 | 2 | 0 | 0 | 0 | 0.0 |
| Ord | 1 | Q | single, at most 2 points | 3 | 400 | 30 | 400 | 0 | 0 | 0 | 0.0 |
| Ord | 2 | F_2 | single, at most 4 points | 4 | 46 | 23 | 46 | 0 | 0 | 0 | 0.0 |
| Ord | 2 | F_3 | single, at most 4 points | 4 | 329 | 115 | 323 | 6 | 0 | 0 | 0.1 |
| Ord | 2 | F_5 | single, at most 4 points | 4 | 329 | 70 | 325 | 4 | 0 | 0 | 0.1 |
| Ord | 2 | Q | single, at most 4 points | 4 | 600 | 39 | 600 | 0 | 0 | 0 | 0.6 |
| Ord | 2 | Q | 50 random sets of 2, at most 4 points | 5 | 50 | 0 | 50 | 0 | 0 | 0 | 0.1 |
| random ordered graph | 2 | F_2 | single, at most 3 points | 4 | 2176 | 1828 | 1587 | 589 | 0 | 0 | 1.2 |
| random ordered graph | 2 | F_3 | single, at most 3 points | 4 | 5248 | 4806 | 3092 | 2156 | 0 | 0 | 5.7 |
| random ordered graph | 2 | F_2 | single, at most 4 points | 4 | 2944 | 2641 | 682 | 2262 | 0 | 0 | 30.8 |
| random ordered graph | 2 | Q | 40 random sets of 2, at most 4 points | 4 | 640 | 122 | 311 | 329 | 0 | 0 | 6.9 |
| random K_3-free ordered graph | 2 | F_2 | single, at most 4 points | 4 | 7380 | 7030 | 1356 | 6024 | 0 | 0 | 62.0 |
| random K_3-free ordered graph | 2 | F_3 | single, at most 3 points | 4 | 2952 | 2777 | 1435 | 1517 | 0 | 0 | 2.3 |
| Q x {0, 1} with pairs (negative control) | 1 | F_2 | single, at most 2 points | 2 | 35 | 23 | 30 | 1 | 4 | 0 | 0.0 |
| Q x {0, 1} with pairs (negative control) | 1 | Q | single, at most 2 points | 3 | 4800 | 4076 | 4485 | 27 | 288 | 0 | 0.1 |
| random ordered graph (without orbits) | 2 | F_2 | single, at most 3 points | 3 | 272 | 190 | 181 | 27 | 64 | 0 | 1.0 |
| random ordered graph (without orbits) | 2 | F_3 | single, at most 3 points | 3 | 656 | 342 | 288 | 60 | 308 | 0 | 4.1 |

### Structures where the conjecture is not known

| structure | d | field | generators | points of S | instances | proper | certificate | Evans | counterexamples | undecided | seconds |
|---|---|---|---|---|---|---|---|---|---|---|---|
| universal permutation | 1 | F_2 | single, at most 2 points | 3 | 18 | 12 | 18 | 0 | 0 | 0 | 0.0 |
| universal permutation | 1 | F_3 | single, at most 2 points | 3 | 30 | 12 | 30 | 0 | 0 | 0 | 0.0 |
| universal permutation | 2 | F_2 | single, at most 3 points | 4 | 624 | 514 | 534 | 90 | 0 | 0 | 0.1 |
| universal permutation | 2 | F_3 | single, at most 3 points | 4 | 1488 | 1334 | 1122 | 366 | 0 | 0 | 0.4 |
| universal permutation | 2 | F_2 | single, at most 4 points | 4 | 1512 | 1340 | 525 | 987 | 0 | 0 | 1.7 |
| universal permutation | 2 | F_3 | single, at most 4 points | 4 | 816 | 746 | 371 | 445 | 0 | 0 | 1.1 |
| universal permutation | 2 | F_5 | 25 random sets of 2, at most 4 points | 4 | 200 | 72 | 144 | 56 | 0 | 0 | 0.1 |
| universal permutation | 2 | Q | 25 random sets of 2, at most 4 points | 4 | 200 | 64 | 143 | 57 | 0 | 0 | 0.2 |
| ordered generic tournament | 1 | F_2 | single, at most 2 points | 3 | 24 | 16 | 24 | 0 | 0 | 0 | 0.0 |
| ordered generic tournament | 1 | F_3 | single, at most 2 points | 3 | 40 | 16 | 40 | 0 | 0 | 0 | 0.0 |
| ordered generic tournament | 2 | F_2 | single, at most 3 points | 4 | 2176 | 1828 | 1554 | 622 | 0 | 0 | 1.3 |
| ordered generic tournament | 2 | F_3 | single, at most 3 points | 4 | 5248 | 4806 | 3202 | 2046 | 0 | 0 | 5.8 |
| ordered generic tournament | 2 | F_2 | single, at most 4 points | 4 | 1608 | 1454 | 409 | 1199 | 0 | 0 | 15.8 |
| ordered generic tournament | 2 | F_3 | single, at most 4 points | 4 | 816 | 767 | 264 | 552 | 0 | 0 | 10.5 |
| ordered generic tournament | 2 | F_5 | 25 random sets of 2, at most 4 points | 4 | 200 | 64 | 86 | 114 | 0 | 0 | 0.8 |
| ordered generic tournament | 2 | Q | 25 random sets of 2, at most 4 points | 4 | 200 | 64 | 130 | 70 | 0 | 0 | 0.7 |
| partial order with a linear extension | 1 | F_2 | single, at most 2 points | 3 | 21 | 14 | 21 | 0 | 0 | 0 | 0.0 |
| partial order with a linear extension | 1 | F_3 | single, at most 2 points | 3 | 35 | 14 | 35 | 0 | 0 | 0 | 0.0 |
| partial order with a linear extension | 2 | F_2 | single, at most 3 points | 4 | 1200 | 1002 | 933 | 267 | 0 | 0 | 0.3 |
| partial order with a linear extension | 2 | F_3 | single, at most 3 points | 4 | 2880 | 2619 | 1892 | 988 | 0 | 0 | 1.3 |
| partial order with a linear extension | 2 | F_2 | single, at most 4 points | 4 | 1560 | 1412 | 434 | 1126 | 0 | 0 | 5.7 |
| partial order with a linear extension | 2 | F_3 | single, at most 4 points | 4 | 816 | 755 | 311 | 505 | 0 | 0 | 3.8 |
| partial order with a linear extension | 2 | F_5 | 25 random sets of 2, at most 4 points | 4 | 200 | 64 | 115 | 85 | 0 | 0 | 0.2 |
| partial order with a linear extension | 2 | Q | 25 random sets of 2, at most 4 points | 4 | 200 | 57 | 146 | 54 | 0 | 0 | 0.2 |
| random ordered 3-uniform hypergraph | 1 | F_2 | single, at most 2 points | 3 | 4 | 2 | 4 | 0 | 0 | 0 | 0.0 |
| random ordered 3-uniform hypergraph | 2 | F_2 | single, at most 3 points | 4 | 144 | 128 | 144 | 0 | 0 | 0 | 0.0 |
| random ordered 3-uniform hypergraph | 2 | F_3 | single, at most 3 points | 4 | 336 | 160 | 308 | 28 | 0 | 0 | 2.1 |
| random ordered 3-uniform hypergraph | 2 | F_2 | single, at most 4 points | 4 | 1744 | 928 | 688 | 1056 | 0 | 0 | 72.1 |
| random ordered 3-uniform hypergraph | 3 | F_2 | single, at most 4 points | 4 | 2848 | 1312 | 1994 | 846 | 0 | 8 | 179.6 |
| random ordered 3-uniform hypergraph | 3 | F_3 | single, at most 4 points | 4 | 672 | 384 | 409 | 262 | 0 | 1 | 66.0 |
| random ordered 3-uniform hypergraph | 3 | Q | 10 random sets of 2, at most 4 points | 4 | 160 | 44 | 104 | 56 | 0 | 0 | 30.2 |

### The structure where the conjecture fails

| structure | d | field | generators | points of S | instances | proper | certificate | Evans | counterexamples | undecided | seconds |
|---|---|---|---|---|---|---|---|---|---|---|---|
| (Q, E, <) with dense classes | 1 | F_2 | single, at most 2 points | 3 | 15 | 10 | 11 | 0 | 4 | 0 | 0.0 |
| (Q, E, <) with dense classes | 1 | F_3 | single, at most 2 points | 3 | 25 | 10 | 21 | 0 | 4 | 0 | 0.0 |
| (Q, E, <) with dense classes | 2 | F_2 | single, at most 3 points | 4 | 330 | 266 | 256 | 0 | 29 | 45 | 0.3 |
| (Q, E, <) with dense classes | 2 | F_3 | single, at most 3 points | 4 | 780 | 678 | 529 | 0 | 63 | 188 | 0.7 |

The column "proper" counts the instances in which Ŵ ∩ V_S is not zero and
not V_S. The first counterexample of the runs on (ℚ, E, <) with d = 1:

```text
generator on 2 points; R0 = [[1, 0], [0, 1]]
  coefficients [(1, 1), (2, 1)]
S: 3 points; R0 = []
vector of the local side that is not in W: [1, 1, 0]
separating invariant function found and checked: true
```

The generator is x + y over F_2 for two equivalent points x < y. The set S has
three points in three classes. The vector is the sum of the first two points
of S.

## Limits

- The experiment gives evidence, not a proof: the generators have at most 4
  points, S has at most 5 points, and d is at most 3.
- The result "Evans" uses the theorem of Evans and the Ramsey property of the
  structure.
- For a finite field and small supports, all generators are tested. The
  other runs use random samples. The seed is fixed, so the runs can be
  repeated.
