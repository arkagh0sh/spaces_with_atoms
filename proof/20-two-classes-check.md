# 20-check. Independent check of `20-two-classes.md`

This file checks `proof/20-two-classes.md` ("the report"). [11], [11a], [11c], [19a], [19a-c] are the files that the report names. I read every proof of the report line by line. I opened every cited statement of [11a], [11c] and [19a], and I compared its hypotheses with the use in the report. I wrote my own programs (Section 4). They do not import a program of the repository.

**Result.** I find no error and no gap. Theorem A, Proposition B, Theorem C and Proposition 4.3 are correct, and their proofs are complete. I find seven nits (Section 2). None of them changes a statement.

---

## 1. Verdicts

| statement | verdict | remark |
|---|---|---|
| Lemma 1.1 | correct | the proof uses that both classes are dense, and that there are at most two classes |
| Lemma 1.2, (S) | correct | |
| Lemma 2.1 | correct | the empty tuple t is trivial (N4) |
| Proposition 2.2 (Proposition B) | correct | |
| Remark 2.3 | correct | one phrase is not exact (N6) |
| Corollary 2.4, the vector v | correct | also COMPUTED with all quotients (Section 4.1) |
| Section 3.1, 3.2, Definition 3.1 | correct, well defined | |
| Example 3.2 | correct | |
| Lemma 3.3 | correct | it holds for every field |
| Definition 4.1, Lemma 4.2 | correct | the case X = ∅ needs a convention (N4) |
| Proposition 4.3, Steps 1 to 7 | correct | also COMPUTED (Section 4.2) |
| Example 4.4 | correct | |
| Definition 5.1, Lemmas 5.2, 5.3 | correct | |
| Theorem 5.4, also d ≤ 1 over every field | correct | |
| Theorem A | correct | |
| Theorem 6.1 (Theorem C, part 1) | correct | |
| Example 6.2 (Theorem C, part 2) | correct after a small repair | one step in the list of the sorts is not exact (N1), one map has no proof (N2) |
| Section 7, hand calculation | the statement is correct | the report gives no proof. Section 3 gives one (N3) |
| Section 7, table | the results are correct | two descriptions are not exact (N5) |
| Section 8 | correct | one word (N7) |

---

## 2. Problems

All problems are nits.

**N1. Example 6.2, "The sorts".** The report says that R_i ⊆ ≈ holds "for both orders, since a third point of the block in the correct class connects them". *Problem.* One third point is not sufficient for p ≥ 5. Let ≈ contain all pairs x < y of one block with χ(y) − χ(x) = i. Let b < a with χ(b) = χ(a) + i. A point c that is in such a pair with a is in the class χ(a) + i after a, or in the class χ(a) − i before a. A point c that is in such a pair with b is in the class χ(a) + 2i after b, or in the class χ(a) before b. These classes have a common element only for p = 3. For p = 2 the pair (b, a) is of the given type, and no third point is necessary. *Repair.* Use two points. Choose a' < b in the class of a. Choose c after a in the class χ(a) + i. Then a' ≈ b, a' ≈ c and a ≈ c. So a ≈ b. The list of the sorts is correct. My program `blocks.py` finds exactly the four relations for p = 2, 3, 5, 7.

**N2. Example 6.2, (D2) for a class x.** The report uses a g ∈ G that fixes all points outside the block r and moves the classes of r by i. It gives no reason. *Repair.* A back-and-forth argument gives an increasing bijection ψ of ℚ with χ(ψ(s)) = χ(s) + i, since the fibres of χ are dense. Let g(r, s) = (r, ψ(s)), and let g fix the other blocks.

**N3. Section 7, "A calculation by hand settles it".** The report states the form of all functions φ that vanish on the orbit of g. It gives no proof. The statement is correct. Section 3 gives a proof. My search also finds the five dimensions (Section 4.3).

**N4. Empty objects.** [19a] Section 2 and [19a] Definition 3.1 define generators and shifts only for X ≠ ∅. Proposition 4.3, Lemma 5.3 and Theorem 5.4 use X = ∅ (at k = N). *Repair.* Add to Definition 4.1: Γ(∅, ∅) = ∅, and the only cog for (∅, ∅) is [∅, ∅]. With this convention all three proofs hold. In Lemma 2.1, the node r exists only if t is not empty. If t is empty, then G_t = G and N = G.

**N5. Section 7, what the program tests.**
- *Row `extract`.* The program tests P_1, not P = 2^(−|S|) P_1 Q. So it tests that P_1[X, S; ε] is 2^|S| times the cog. It does not test Step 1. So it does not test the symbols [X, T'] with T' ≠ S. It also does not test the class condition for leaf generators in Definition 4.1. That condition holds in the program by construction. My program tests all of this. *Repair.* Write P_1 in the row, and add the factor 2^|S|.
- *Row `dim1`.* The result "equal" is a proof on the given points. The result "W^eq larger than W" is not a proof. The program decides "v ∉ W" with the translates of g in a finite set of blocks, and no text shows that this set is sufficient. The result agrees with Example 6.2.

**N6. Remark 2.3 (a).** The text calls [11c] Proposition 8.6 an instance of Proposition 2.2. That proposition gives three subspaces W_Φ, W_Ψ and W_3. Only W_Φ is the subspace W of the proof of Proposition 2.2. The statement "W ≠ W^eq for some W" is an instance, as the remark says in brackets. *Repair.* Name W_Φ.

**N7. Section 8, item on row 79.** The text says "a sharp condition on the characteristic". The next sentence says that the condition is not necessary. *Repair.* Write: "Theorem 6.1 without its hypothesis on the characteristic is false".

---

## 3. A proof for N3

Let F be a field, let g = (1, 2) − (2, 3) − (3, 4) − (1, 4) be the vector of Section 7, and let φ be a function on the pairs x < y that vanishes on the orbit of g. Let ψ(x, y) = φ(x, y) if ¬R(x, y), and ψ(x, y) = −φ(x, y) if R(x, y). For all x_1 < x_2 < x_3 < x_4 of the type of the support of g,

  (∗) ψ(x_1, x_2) − ψ(x_1, x_4) = ψ(x_2, x_3) − ψ(x_3, x_4).

The type says: C(x_1; x_2, x_4), C(x_4; x_2, x_3), ¬R(x_1, x_2), ¬R(x_2, x_3), R(x_3, x_4).

We say that x is *admissible* for a finite set Y of leaves if x < y, C(x; y, y') and ¬R(x, y) hold for all y, y' ∈ Y.

1. *Let y < y' with R(y, y').* Some x_3 is such that (∗) applies to (x, y, x_3, y') for every admissible x. So ψ(x, y) − ψ(x, y') does not depend on x.
2. *Let y, y' be arbitrary, and let x, x' be admissible for {y, y'}.* Choose a node above meet(y, y') and below the meets of y with x and with x'. Choose a leaf z in a later branch of this node, in the class of the branch that contains y. Apply 1 to (y, z) and to (y', z). So ψ(x, y) − ψ(x, y') = ψ(x', y) − ψ(x', y'). We write D(y, y') for this value.
3. Three leaves have a common admissible x. So D(y, y') + D(y', y'') = D(y, y''). Hence D(y, y') = α(y) − α(y') for a function α on the leaves.
4. So for x < y with ¬R(x, y), ψ(x, y) = α(y) + β(x, c). Here c is the branch of meet(x, y) that contains y.
5. Put this into (∗). We get ψ(x_3, x_4) = α(x_3) + α(x_4) + e with e = β(x_2, c) − α(x_2), where c is the branch of meet(x_2, x_3) that contains x_3. For two choices of (x_2, c) with x_3 ∈ c, some x_4 is correct for both. So e depends only on x_3. Two leaves lie in a common branch c of some node. So e is a constant.
6. So ψ(x, y) = α(x) + α(y) + e for all x < y. If char F ≠ 2, we replace α by α + e/2. This is the statement of the report.

Conversely, every such ψ satisfies (∗). The map α ↦ (α(x) + α(y)) is injective on five leaves if char F ≠ 2. So W has codimension 5 on the 10 pairs of five leaves. ∎

---

## 4. Independent computations

The programs are in `experiments/local-coefficients/examples/crel20_referee/` (Python 3, no packages). `model.py` realises T concretely, as in Section 1.1: a leaf is a map ℚ → ℚ with finite support, and χ(v) = 1 if and only if the denominator of v is even. Every run used `nice`, and at most two processes ran at the same time.

### 4.1 The counterexample of Section 2.2, with all imaginaries

Command: `quot.py` (24 s). It is exact.
- It lists the 602 orbits of G on the ordered pairs of 2-sets of leaves, and the 616 850 types of triples of 2-sets.
- It computes all G-invariant equivalence relations on the two orbits of increasing pairs. There are 13 on each orbit. This agrees with Example 3.2: 12 closed sets, and one class of a node.
- It computes all G-maps from the two orbits to the 26 quotients. So it tests the complete definition of W^eq at d = 2, not only the orbits Î of Lemma 3.3.
- W has 52 generators up to G.

| field | v ∈ W^eq | quotients where the condition fails |
|---|---|---|
| F_2 | yes | none |
| F_3 | no | only the quotient with one element |
| F_5 | no | only the quotient with one element |

v ∉ W holds over every field, since Σ_m s_m(v) = 1.

### 4.2 The operator P of Proposition 4.3

Command: `opP.py SEED SECONDS MIN` (at least MIN signed nodes). The program builds the full operator P_1 Q. The maps σ_n are automorphisms of the model: an increasing bijection of ℚ that exchanges the fibres of χ acts on the values at n. The program compares all relations between the elements of D and their images under g_λ. For more than 200 indices it does this for a random part of the indices. It calculates over ℤ. So the result holds in every characteristic, up to the factor 2^(|bare(X)| + |S|). It tests all symbols (X, T') with T' ≠ S. It tests the symbols (Y, T') with X ⊄ Y for the closed subsets Y of a random closed set, and only a part of them if there are many.

| run | trials | trials with 1 / 2 / 3 signed nodes | (X, T'), T' ≠ S | (Y, T'), X ⊄ Y (with T' ≠ ∅) | symbols not killed | P[X, S] not the cog |
|---|---|---|---|---|---|---|
| `1 20 0` | 1724 | 398 / 12 / 1 | 601 | 33 275 (8586) | 0 | 0 |
| `2 20 1` | 621 | 609 / 12 / 0 | 649 | 11 532 (3038) | 0 | 0 |
| `3 55 2` | 171 | 0 / 170 / 1 | 517 | 8033 (2648) | 0 | 0 |
| `4 55 2` | 169 | 0 / 169 / 0 | 507 | 8002 (2574) | 0 | 0 |
| `5 15 1 control` | 1136 | 1130 / 6 / 0 | 1162 | 20 123 (4827) | 0 | 1136 |

All five sorts of generators occur. The control uses only the base i_0 at each signed node. Then P kills the same symbols, but P[X, S] is not the cog in any trial. This is the reason for the second base. Two further controls change the class of b' in (F4) and (F5), or the class of the branch of x' in (F1). The program stops at once with "g_lambda is not an isomorphism" and with "shift".

### 4.3 Theorem 5.4 on random instances

W is spanned by the orbit of a random vector g. `lev.py` and `pool.py` compute W^± on the d-sets of a window with Definition 3.1. Then they search vectors of W in larger windows. If the dimensions are equal, W = W^eq = W^± is proved on the window.

| command | instances | not decided |
|---|---|---|
| `pool.py 2 3 21 80 15` (d = 2, F_3) | 898 | 0 |
| `pool.py 2 5 23 60 15` (d = 2, F_5) | 444 | 0 |
| `pool.py 2 2 22 60 10` (d = 2, F_2) | 230 | 5 (in characteristic 2 this can be W ≠ W^eq) |
| `lev.py rand 3 3 13 55` (d = 3, F_3) | 254 | 5 (short search, no second pass) |

`pool.py hand`: for the vector of N3, W^± has dimension 5 of 10, and the search finds dimension 5 in W, over F_3 and over F_5. `lev.py inst`: for the second vector of the command `example`, W^± has dimension 5 of 6. The search finds dimension 4 over F_2 and dimension 5 over F_3. This agrees with the report.

### 4.4 The program `crel20_check.py`

I read the program. Apart from N5 it tests what Section 7 says. The method of `level` is correct: E is spanned by the coefficients of g, and every vector that the search finds is in W. So equal dimensions prove W = W^eq on the window. I ran these commands again.

| command | result of my run |
|---|---|
| `extract 41 1500`, `extract 42 1500` | 17 752 + 16 584 = 34 336 killed symbols, 153 + 169 = 322 signed nodes, one trial with two signed nodes, no failure; control 150 of 150 two times. These are the numbers of the report |
| `example` | the results of the report |
| `dim1 43 600` | the results of the report (48 and 30 instances) |
| `level 2 3 31 50` | 1285 instances, 2 not decided. One is the instance of the hand calculation |
| `level 2 5 32 50` | 1043 instances, 2 not decided |
| `level 2 2 33 50` | 2060 instances, 2 not decided |
| `level 3 3 34 50` | 385 instances, 5 not decided |

The numbers of `level` depend on the speed of the computer, as the report says. My search (`open5.py`, `pool.py hand`) proves W = W^eq for all four instances with d = 2 and char F ≠ 2 that stayed open in my run.

---

## 5. Points that I examined with special care

- *The proofs "as in [19a]".* I checked [19a] Lemmas 1.1, 1.4, 1.5, 1.6 (3), 2.1, 2.2, 2.4, 3.2 to 3.5, 4.1 and Propositions 3.6, 4.2 again with the relation ~. In [19a] Lemma 3.2 (1) only the generators in U move, so it holds for U ⊆ Γ(X, S). [19a] Lemma 2.4 holds for every non-empty subset of Γ(X), so it holds for subsets of Γ(X, S). [19a] Lemma 3.3 (1) is about all generators in Γ(X). So the sets mov({n}) for n ∈ S are disjoint from the other moved sets, and no other family changes the classes of n.
- *(F6).* The two bases use one node q and one branch d*. The class patterns of both bases agree on d*, so the tree D̂ has at most two classes at q. Part (ii) of [19a] Lemma 3.4 applies, since only n has its parent outside mov({n}), and all images of n are on the D-edge above n.
- *Orientations in Step 6.* The critical case is position (d) with a single branch {b} at a node n ∈ T'. Then b and b' are the images of one branch of n. The condition b' ~ b is necessary here, and the report uses it.
- *Step 7.* The terms (i_0, 1) and (i_1, 1) have the same sign and opposite symbols. They cancel for each fixed choice of the other coordinates.
- *Theorem 5.4.* The set 𝒴 contains symbols (X, T') of a later type with the same X. Only Q removes them. So the order of the types with equal |X| does not matter.
- *Theorem 6.1.* Statement (1) uses l ≥ k, and [11c] Lemma 3.2 (1) proves it. The set Y' ∪ {x̄} is a subset of P_x, so (D2) applies. [11c] Theorem 3.4 is the only place that uses the hypothesis on the characteristic.

**Where the hypotheses are used.**
- *char F ≠ 2.* Step 1 of Proposition 4.3, the factor 2^(−|S|), and the last line of Lemma 5.2. In characteristic 2, P_1[X, S; ε] = 0 for S ≠ ∅, and Q is not defined. So the proof does not give W = W^eq in characteristic 2 for d ≥ 2.
- *Exactly two classes.* The sign itself, and the case "j multiple" in Lemma 5.3. For three classes, b(X_1) ≁ c and b(X_2) ≁ c do not give b(X_1) ~ b(X_2).
- *Both classes dense.* The value c in Lemma 1.1, the branches in Lemma 1.2, b' ~ b in (F4) and (F5), and β(a, C) in Lemma 5.3. Without density, a class can have no new branch at the place of β(a, C).
- *(FI).* Only the case "Z has at least two elements" of Proposition 2.2. (ℚ, E, <) with two classes shows that (FI) cannot be dropped.

I found no false statement that these arguments prove. In particular, Proposition 2.2 does not contradict Theorem 5.4. By Lemma 1.2, an element of G that maps a closed set X to itself fixes X, and it only exchanges the classes of bare nodes.

---

## 6. What I did not check

- I did not check again the proofs in [11a], [11c] and [19a] that the report does not reopen. I checked only that the citations say what the report uses.
- I did not prove that the orders of all groups Aut_G(I) for A_2cl are powers of 2. The report does not claim it.
- The instances for d = 3 that stay open (seven in the report, five in my run of its program, five in `lev.py`) stay open. This is no evidence against Theorem 5.4.
- I did not identify the instances that were open in the runs of the report, apart from the instance of the hand calculation.
- I did not review `crel19a_check.py`, apart from the functions that `crel20_check.py` imports.
- Section 8, "Open": I checked only the claim for r ≥ 3 classes in characteristic 2. It is correct.
