# 12. The BHK structure T has finite length and ACC: summary

**Result.** Let T be the structure of Bodirsky, Hubička and Konečný (arXiv:2612.28215). It is finitely bounded and homogeneous, and it has no precompact Ramsey expansion. For every d ≥ 1:

- **(ACC)** Lin_k(T^d) satisfies the ascending chain condition for every left-noetherian ring k.
- **(FL)** Lin_F(T^d) has finite length for every field F.

So T gives no counterexample to Evans' Question 1.1 (ACC) or Question 1.2 (FL). It also shows that a finitely homogeneous structure can have finite length without a precompact Ramsey expansion.

**Status.** The files 12a to 12e contain a complete proof. Automated agents wrote the proofs and the checks. The files record no check by a person. The weakest part is characteristic 2 with at least two leaves of each colour and at least five leaves in total (§4).

---

## 1. The structure T

A *level* is an element of Q. A *word* is a finite subset of Q. T is the disjoint union of two copies of the set of words: the *red leaves* X and the *blue leaves* Y. The *split* of two distinct leaves of one colour is

- min(x Δ x') for red leaves x, x';
- max(y Δ y') for blue leaves y, y'.

T has a predicate for the colour and the relation R(a, b, c, d): "{a, b} and {c, d} are pairs of one colour each, and the split of {a, b} is ≤ the split of {c, d}". The two pairs can have different colours.

*Example.* The words {1, 3} and {1, 5} have the symmetric difference {3, 5}. As red leaves they have the split 3. As blue leaves they have the split 5.

G = Aut(T). Two kinds of elements of G are enough for all computations. A *reindexing* applies an element of Aut(Q) to all words. A red *flip* at a level t with prefix π adds or removes the letter t in each red word x with x ∩ (−∞, t) = π. It fixes all other leaves. A blue flip is the mirror image. A flip preserves every split.

Λ is the set Q of levels as a G-set. A coordinate in Λ is a *marker*.

---

## 2. The proof in outline

### 2.1 ACC (12a, Theorem 3.3)

1. For a finite set S of levels, let T_S be the set of all leaves with letters in S. The spaces W ∩ Lin_k(T_S^d) determine a submodule W of Lin_k(T^d).
2. Every embedding T_S → T_S' is an element of the finite group Aut(T_S), followed by a *standard* embedding.
3. A word over a finite alphabet encodes a standard embedding. One standard embedding factors through another if and only if its code contains the other code as a scattered subword.
4. By Higman's lemma, this order is a well-quasi-order. So the category of the sets T_S is quasi-Gröbner in the sense of Sam and Snowden (arXiv:1409.1670), and their theorem gives ACC.

### 2.2 FL: the common part

The statement for the induction is: **Lin_F(X^a × Y^b × Λ^c) has finite length for all a, b, c.** The induction is on a + b, for all c at once. The case c = 0 gives FL, because Lin_F(T^d) is a finite direct sum of modules Lin_F(X^a × Y^b) with a + b = d.

1. *Fewer leaves.* Take an orbit of tuples with distinct leaves. Its module has a finite filtration. In some of the pieces, an open ball replaces a leaf. Each such piece is a subquotient of a module with fewer leaves and more markers (12b, Lemma 3.3). The induction covers it.
2. *Keys.* In the other pieces, each leaf has a coordinate h_E = Σ_{S ⊆ E} (−1)^{|S|} [π ∪ S]. Here E ≠ ∅ is a finite set of levels, and π is the part of the word that is fixed in the open ball of the leaf. The *key* is max E for a red leaf and min E for a blue leaf. A red flip never lowers a red key. A blue flip never raises a blue key.
3. *Layers.* So the order relations of the keys to the splits, to the markers and to the keys of the other colour change in one direction only. They give a finite filtration (12c, Lemma 2.1). It is enough to prove that each layer has finite length.
4. *Alone layers.* A layer is *alone* if no key equals a split, a marker or a key of the other colour. Every alone layer has finite length over every field (12c, §7 and the paragraph "Every field" in §8). A flip at a new level next to a key isolates one term of a vector. A reindexing moves the new level back to the key. So finitely many smaller modules determine a submodule of the layer. Each of them is a submodule of a finite sum of copies of Lin_F(Λ^c), for the stabiliser in Aut(Q) of a finite set of levels, and these sums have finite length.

What remains is a layer in which some key equals a split, a marker or a key of the other colour. The next example shows why the characteristic matters.

*Example.* Take one red leaf with E = {1, 3} and a marker at the level 3. So the key equals the marker. Let φ be the red flip at the level 3 with the empty prefix. It exchanges the words ∅ and {3}, and it fixes {1} and {1, 3}. So

 h_{1,3} = [∅] − [{1}] − [{3}] + [{1,3}] and (φ − 1) h_{1,3} = −2([∅] − [{3}]) = −2 h_{3}.

If char F ≠ 2, then −2 is invertible, and φ − 1 isolates terms. If char F = 2, then (φ − 1) h_{1,3} = 0.

### 2.3 FL in characteristic ≠ 2 (12c, Theorem 8.1)

If a key equals a split, a marker or a key of the other colour, use the flip at the level of the key. The factor −2 is invertible, so this flip also isolates a term. There is one danger: the flip can raise a smaller key of a different term to the same level, and then this term survives too. The order of the steps prevents this. First treat the blue leaves, with the smallest key first. Then treat the red leaves, with the largest key first. Then no wrong term survives to the end (12c, Lemma 3.1). A fixed order of the leaves fails in explicit examples (12c, §10.2).

### 2.4 FL in characteristic 2 (12d, Theorem 3.2)

1. *A key equals a split or a marker λ.* The flip at λ acts by −2 = 0. It also fixes every closed ball at the level λ. All other flips act in the same way on the leaf and on its closed ball at the level λ. So this closed ball can replace the leaf (12d, Lemmas 2.1 and 2.3). The layer then has a finite filtration. One factor has fewer leaves. In every other factor the red key is lower than λ, or the blue key is higher than λ.
2. *A red key equals a blue key.* Make the common value a new marker (12d, Lemma 2.4). Then use step 1.
3. A measure in N × N drops in both steps (12d, Lemma 3.1). So the process stops. It stops at modules with fewer leaves and at alone layers.

### 2.5 One colour (12b, Theorem 3.6)

The induction in 2.3 and 2.4 starts with b = 0 or a = 0. This is the case of one tree, and 12b proves it over every field. Step 2 of 12b, Theorem 3.5 had a gap: it used a fixed order of the leaves. The rule of 2.3 closes the gap. A note in 12b marks the place.

---

## 3. Lengths

| Module | char F ≠ 2 | char F = 2 | Source |
|---|---|---|---|
| Lin(T) | 4 | 4 | [G] |
| Lin(X × Y) | 6 | 10 | [Bxy] |
| Lin(X^(2)) | 10 | 12 | [G] |
| Lin(T²) | 36 | 48 | [G] |
| Lin(X × Y × Λ) | 28 | 130 | [fp21], [fpodd]; [indlemma] |
| Lin(X^(3)) | 174 | 372 | [x3odd]; [x3even] |
| Lin(X^(2) × Y) | 56 | ≥ 820 | [fp21]; [x2yeven], [x2y2even] |
| Lin(T³) | 784 | ≥ 5 800 | [x3odd], [fp21]; [x2y2even] |
| Lin(X^(2) × Y^(2)) | ≥ 962 | ≥ 10 059 972 (over F_2) | [x2y2odd]; [x2y2even] |

X^(n) is the set of n-tuples of distinct red leaves. The entries without "≥" are exact. All sources of this table are in the archive (§7). The proof of FL does not use the table. The proofs give an upper bound for each row, but nobody has evaluated it in the rows with "≥".

---

## 4. How well each part is checked

| Part | Proof | Check | Verdict | Computer tests |
|---|---|---|---|---|
| ACC | 12a | 12a-check | CONFIRMED | small cases of each lemma |
| FL, one colour | 12b | 12b-check | REPAIRED (one gap, closed) | random vectors, a = 2 |
| FL, char ≠ 2 | 12c | 12c-check | CONFIRMED; 12c is itself a second reading of [fpmix] | random vectors, a ≤ 4 and b ≤ 3 |
| FL, char 2 | 12d | 12d-check | CONFIRMED | only a ≤ 2 and b ≤ 2 |

- For d ≤ 4, finite length does not depend on Theorem 8.1 of 12c or on Theorem 3.2 of 12d alone. The archive has separate proofs: [x2y2odd] with [fpmix] for d = 4 in characteristic ≠ 2, [x2y2even] for d = 4 in characteristic 2, and the reports of rounds 1 to 4 for d ≤ 3.
- **In characteristic 2 with a, b ≥ 2 and a + b ≥ 5, FL rests on 12d alone.** One check read the proof. No computer test covers these cases. The case b = 1 (and its mirror a = 1) has a separate checked proof for every a ([x2yeven], Theorem 3.6).
- The proofs use these published or preprint results: T is homogeneous ([BHK]); Lin_F(Q^m) has finite length for Aut(Q) ([YBK], Claim D.1); the theorems of Sam and Snowden on Gröbner categories.

---

## 5. Other results

- **The note's methods do not apply to T.** T is not a reduct of an ω-categorical Ramsey structure, and T has no invariant linear order. So Chapter 4 of `experiment.tex` does not apply, and T is not a counterexample to its conjectures ([A] §2 to §4).
- **One tree is Ramsey.** The red reduct of T has a precompact Ramsey expansion ([flrgen], Theorem 4.1; CONFIRMED). So one tree alone does not cause the failure for T. The cause is that the two trees share the levels.
- **Characteristic 2 is different.** Let V ⊆ Lin_F(X × Y) be the span of the vectors (x − x') ⊗ (y − y') such that the split of {x, x'} is ≥ the split of {y, y'}. If char F = 2, then the functional v ↦ Σ v(x, y)·|x ∩ y| on V is G-invariant. It is not G-invariant on all of Lin_F(X × Y). It shows that some conclusions of Evans for Ramsey structures (his Lemma 3.10 and Theorem 2.8) fail for T ([A], Proposition 2.11).
- **FL at d is equivalent to a bound on the generation degree at d** ([gendeg], [chaineven]). So a bound D(d) exists for every d. No explicit bound is known.
- **False conjectures.** [fpgen] Conjecture 6.3 is false over every field ([fpodd], Proposition 3.4). [fpgen] Conjecture 8.5 is false (round-2 check V1).

---

## 6. Open points

1. Read 12d again for a, b ≥ 2 and a + b ≥ 5, and test its moves in the shapes (a, b) = (3, 2) and (2, 3).
2. Write one connected proof for the note. 12b, 12c and 12d use the same model, but each has its own notation.
3. Find an explicit bound D(d), and evaluate an upper bound for the lengths in characteristic 2.
4. Find the exact values for the rows with "≥" in §3.
5. Find the general principle. For which structures that are built from several trees over (Q, <) does this proof work?

---

## 7. Files

| File | Content | Old name |
|---|---|---|
| `12a-bhk-acc.md` and `-check` | ACC | round 2, `accN` |
| `12b-bhk-one-tree.md` and `-check` | FL for one colour | round 3, `flrall` |
| `12c-bhk-fl-odd.md` and `-check` | FL in characteristic ≠ 2 | round 5, `thm51` |
| `12d-bhk-fl-even.md` and `-check` | FL in characteristic 2 | round 5, `abeven` |
| `12e-bhk-lemmas.md` | the lemmas that 12b, 12c and 12d take from other reports | several |
| `../experiments/bhk/` | the test scripts for 12a to 12d | `code/` |

**The archive.** `12-bhk-archive.tar.gz` contains all 512 original files: the 48 reports, checks and syntheses of the five rounds, the progress report, and all code with its output. Git ignores it, so it exists only on the computer where it was made. To unpack it, run `tar -xzf 12-bhk-archive.tar.gz` in `proof/`. This creates `12-bhk/` and `12-bhk-progress.md` again.

**Short names in 12a to 12e.** A name such as [fpmix] is a report in the archive:

- Round 1: [A] `A-bigpicture`, [Bxy] `B-xy`, [C] `C-imaginaries`, [D] `D-chain-hunt`, [E] `E-acc`, [F] `F-compute`, [G] `G-general`.
- Round 2: [accN] (= 12a), [chain3], [compute3], [flrgen], [fp21], [fpgen].
- Round 3: [chaineven], [compute4], [flrall] (= 12b), [fp21even], [fpodd], [gendeg], [x3even], [x3odd].
- Round 4: [compute5], [fpmix], [indlemma], [sigma], [x2y2odd], [x2yeven].
- Round 5: [abeven] (= 12d), [n2adv], [thm51] (= 12c), [x2y2even].
- [syn3], [syn4]: the syntheses of rounds 3 and 4.
- Checks: [C1], [C2], [C3] are the round-3 checks V1, V2, V3. [W1], [W2] are the round-5 checks V1, V2. **The names [V1], [V2], [V3] depend on the file:** round 1 in 12a, round 2 in 12b, round 4 in 12c and 12d.
- Literature: [BHK] arXiv:2612.28215. [YBK] arXiv:2605.21681. [Ev] or [EV] Evans, arXiv:2603.29606. [SS] Sam and Snowden, arXiv:1409.1670. [HEX] arXiv:2611.00356. [IvM] Ivanov and Majcher, arXiv:math/0611515. [Iv14] Ivanov, arXiv:1310.7116. [P11] is `11-imaginaries.md`.
