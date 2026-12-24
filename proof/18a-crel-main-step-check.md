# 18a-check. Referee check of `proof/18a-crel-main-step.md`

**Status of this file.** Finished (one run).

**Checked report.** [18a] = `proof/18a-crel-main-step.md`. Other sources: [11] = `proof/11-imaginaries.md`; [11a], [11b], [11c] = `proof/11a-imaginaries-d1.md`, `proof/11b-imaginaries-main-step.md`, `proof/11c-imaginaries-reconstruction.md`; [12] = `proof/12-sorts.md`; [12b] = `proof/12b-sorts-group.md`; [12d] = `proof/12d-sorts-refuter.md`; [14b-c] = `proof/14b-acl-computations-check.md`; the note `experiment.tex` (`rmk:conj-false`, `defn:switch`). A name such as [11c-c] is the check file of [11c].

**Verdict marks.** *correct*; *correct after repair* (the repair is in this file); *gap* (a step is missing); *wrong* (a false step or a counterexample); *not checked*.

**Method.** I read [18a] completely. I assumed that each claim is wrong, and I looked for the error. I compared each definition and each citation with its source. I did every case of Section 3 again by hand. I applied the argument to four structures or vectors for which the conclusion fails. I did one example at d = 3 by hand. I wrote one program, `experiments/local-coefficients/examples/crel18a_referee.py`, from the statements and not from the programs of [18a]. I did not read [18b] and [18c]. I did not edit [18a].

---

## 0. Result

**Theorem A, Theorem 6.1 and Theorem B are correct.** I found no error in a proof. The claim "the Ramsey property is not necessary" is also correct: no step uses it, and no cited result that the proof uses needs it. So row 60 of [12] is settled for the C-relation at every d and over every field. For the blow-ups C_d[Q], row 60 is settled with the claim of [11] Remark 3.8. I read the proof of that claim, and it is correct (Section 7).

I found three gaps. I close all three in this file. None of them is in the chain of proofs from Section 1 to Theorem 6.2 of [18a], except G1, which is a citation that needs one more sentence.

| # | claim of [18a] | verdict | where in this file |
|---|---|---|---|
| 1 | Facts 1.2 (H) | correct | §1.1 |
| 2 | Facts 1.2 (E) | correct after repair (G1) | §1.2 |
| 3 | Lemma 1.3 (closed sets are rigid and define only their elements) | correct | §1.3 |
| 4 | Lemma 1.4 ((EI_d) gives (D1) and equivariant codes) | correct | §1.4 |
| 5 | Lemma 2.1, positions, Lemma 2.3 | correct | §2 |
| 6 | Lemma 3.2 (shifts) | correct | §3.1 |
| 7 | Lemma 3.3 (moved sets) | correct | §3.2 |
| 8 | The new elements, the copies D_V, Lemma 3.4 | correct | §3.3 |
| 9 | Proposition 3.5 (the cogs are extractable) | correct (N1) | §3.4 |
| 10 | Lemma 4.1 (common shifts) | correct | §4.1 |
| 11 | Proposition 4.2 (spanning identity) | correct | §4.2 |
| 12 | Theorem 5.1 = Theorem A | correct | §5 |
| 13 | Remark 5.3 (parameters), row 8 of the table | correct after repair (G2) | §5.3 |
| 14 | Theorem 6.1 (every open subgroup is G_X) | correct | §6 |
| 15 | Theorem 6.2 = Theorem B | correct | §6.4 |
| 16 | Corollary 6.3 (blow-ups) | correct; it does not need the Ramsey property (R2) | §7 |
| 17 | Section 7 (d = 2) | correct | §8.1 |
| 18 | Section 8 (two examples) | correct | §8.2 |
| 19 | Section 9 (does it prove too much?) | correct after repair (G3) | §9 |
| 20 | Section 11 (computations) | reproduced exactly (N6) | §11 |

**Errors.** None.

**Gaps (all closed here).**
- **G1** (Facts 1.2 (E)). The proof uses [14b-c] Lemma 3.1, Step 4, for the abstract tree D̂⁺. That step is a statement on subsets of T. See §1.2.
- **G2** (Remark 5.3 and row 8 of the table). The remark proves that the cogs span a space that contains B(I). It does not prove that the cogs lie in B(I). It also does not say how B(I) is related to BLin^eq over the parameters, or why each imaginary orbit over S_0 is an orbit of closed sets. See §5.3.
- **G3** (Section 9.3, the structure A_1). The text excludes only partners a', b' that are the same for all pairs. The proof of Proposition 4.2 needs less than this. See §9.4.

**Nits.** N1 to N7 in §12.

**Remarks that make the results stronger.** R1: Theorem 6.1 also settles row 64 of [12]. R2: Corollary 6.3 does not need the Ramsey property. R3: Theorem B also holds for the tree T as a structure. See §12.

---

## 1. Section 1 of [18a]

### 1.1 Facts 1.2 (H) — correct

- *What the source gives.* [14b-c] Lemma 3.1 extends each isomorphism between finite substructures of T in the language (U_N, R, <). For a closed X, the set τ(X) of that proof is X itself. Step 3 there needs a bijection that preserves the tree order and the sides, and it gives the order <. Steps 4 and 5 then need only the tree order, the sides and the leaves. So Steps 3 to 5 give exactly (H).
- *Nodes with empty sides.* Step 4 of [14b-c] adds one leaf on each empty side. It covers a node with two empty sides. For X = {n} it uses one leaf on each side of n. So (H) contains "G is transitive on the nodes".
- *Incomparable elements.* φ preserves "y is on side s of z". If m = meet(b, b') in X, then φ(b) and φ(b') lie on different sides of φ(m). So φ(m) is their meet. No extra hypothesis is necessary.
- *No Ramsey property.* Step 5 uses the homogeneity of A only ([11b] §4.2 (F1)).

### 1.2 Facts 1.2 (E) — correct after repair G1

*The statement is what the report uses.* The uses are: a node on an edge (Lemma 1.3, Lemma 4.1), a node above the greatest element (the edge below ∞), a leaf next to an edge, copies of branches (Section 3.2), and three nodes in one side (Theorem 6.1). In each case the larger tree is a sided tree.

*Meets in D̂.* The definition of a sided tree gives meets. Let a and b be incomparable in D̂. The greatest element is above both. Let m be the least common upper bound. If a and b were on one side of m, the greatest element r of this side would be a common upper bound below m, or one of a, b would be above the other. Both are false. So a and b lie on different sides of m. Hence the image of D̂ is closed, and D is closed in D̂ in the same sense.

*Gap G1.* The proof says that by [14b-c] Lemma 3.1, Step 4, the tree of Λ in D̂⁺ has exactly the nodes of D. Step 4 is written for closed subsets of T. At this point of the proof, D̂⁺ is an abstract tree, and it is not yet a subset of T.

*Repair.* Let λ ∈ Λ be the leaf that belongs to the empty side s of the node y ∈ D. Let z ∈ D ∪ Λ be different from λ. If z is on side s of y, then z ∉ D, since this side is empty in D. Also z is not another element of Λ: if z ∈ Λ belongs to side s' of y' ∈ D and z ≺ y, then y and y' are both above z, so they are comparable. If y' ≺ y, then y' is on side s of y, and this is false. If y ≼ y', then z and y are on the same side of y' or y = y'. The first case is false since side s' of y' is empty in D. In the second case s' = s and z = λ. So z is not on side s of y. Hence meet(λ, z) = y if z ≺ y, and meet(λ, z) = meet(y, z) if z and y are incomparable. If z ∈ D, this meet is in D. If z ∈ Λ, use the same argument for z. So all meets of Λ are in D. Conversely, both sides of a node y ∈ D contain an element of Λ, so y is a meet of two elements of Λ. ∎

*Elements above the greatest element of D, and D = ∅.* (T0) of [12b] allows each finite tree that contains the tree of the given leaves. The root of the larger tree can be new. For D = ∅ the set Λ is empty, and (T0) holds with no given leaf. Correct.

### 1.3 Lemma 1.3 — correct

(1) Let D = cl(E ∪ {t}). The elements of D below t are in E. Two occupied sides of t would give t ∈ E. So t is a leaf or a node with at most one occupied side in D. The new element t* has the same relations to D \ {t} as t. The set (D \ {t}) ∪ {t*} is closed. The case E = ∅ and the case "t is the greatest element of D" use the edge below ∞. Correct. (2) and (3) are correct. The rigidity in (3) needs that G preserves the sides, so it needs the convex order.

### 1.4 Lemma 1.4 — correct

(D1) for all relevant imaginary orbits is [11c] Convention 1.4. This is the form that Corollary 3.6 of [11c] needs, and Lemma 1.4 (2) proves this form. In (3), I has one element if and only if G_e = G. By Lemma 1.3 (1) this holds if and only if X_e = ∅.

---

## 2. Section 2 of [18a] — correct

- *Lemma 2.1.* (1) and (3) are correct. (2) Let g be a node in X \ Y that is ≺-minimal there, and let b ∈ X(g, s). Then b ∈ Y. An element of Y on the other side would give g ∈ Y. So the complete side s̄ of g is empty in Y, not only in X. This stronger statement is the one that Lemma 3.3 (2) uses.
- *Positions.* Two closed sets in one orbit have a unique isomorphism. So p(X), a_p(X) and t_p are well defined, and they commute with G.
- *Lemma 2.3.* The relation "p-equivalent" is invariant. It is not equality by Lemma 1.3 (1) with E = X \ {p(X)}. The definition of BLin^eq ([11a] Def. 1.9, [11c] Section 2) takes all invariant relations other than equality. So the inclusion holds.

---

## 3. Section 3 of [18a]

### 3.1 Lemma 3.2 — correct

(1) Let a be the X-parent of y, with y on side t of a. The element y_U, or the node meet(y, y_U), is between y and a. So y_U is on side t of a. If a is moved, then a is a generator with an element of X below it. So a is a one-sided node, and its occupied side is t = σ(a). So a is on side t of a'. This covers chains of one-sided nodes and a leaf directly below a moved node. The rest is transitivity.

(2) *The type of a shift over X is unique.* This is the important point. Different generators have different X-edges, so the new nodes are on different edges. The position of each new element is given by its edge and by σ. So the relations of X ∪ {g'} ∪ {meet(g, g')} are determined. In the structure A_1 exactly this point is false (§9.4).

### 3.2 Lemma 3.3 — correct

(1) I checked the three cases: g and h incomparable; h ≺ g; g ≺ h. If h ≺ g, then h ∈ X(g, t), so g is a one-sided node with occupied side t. The hanging branch at g is on the other side. The hanging branch at h is on side t. (2) If g is an empty node of X, then Y can contain elements on one side of g only, because g ∉ Y. Then Y misses {g} ∪ D(g, σ) or {g} ∪ D(g, σ̄).

### 3.3 The new elements and Lemma 3.4 — correct

I write g for an empty node, H_σ = D(g, σ), H_σ̄ = D(g, σ̄), and H° for a copy. The new tree above g is as follows. The node r_g has H_σ° on side σ and q_g on side σ̄. The node q_g has g on side σ and H_σ̄° on side σ̄. I recomputed the sides of g_V in the four cases.

| V at g | g_V | branch for side σ, and its side at g_V | branch for side σ̄, and its side at g_V |
|---|---|---|---|
| ∅ | g | H_σ: side σ | H_σ̄: side σ̄ |
| {ρ_g} | q_g | H_σ: below g, so side σ | H_σ̄°: side σ̄ |
| {λ_g} | r_g | H_σ°: side σ | H_σ̄: below g ≺ q_g, so side σ̄ |
| {λ_g, ρ_g} | r_g | H_σ°: side σ | H_σ̄°: below q_g, so side σ̄ |

All entries are the required sides. If q_g is above r_g, the case {λ_g} fails. The program confirms this failure (§10).

The other cases of Lemma 3.4:
- *One-sided node g.* If μ_g ∈ V, then g_V = g', and the copy of D(g, s̄) is on side s̄ of g'. The elements of D(g, s) do not move because of μ_g, and they are on side s of g' because g is.
- *Chain g_1 ≺ g_2 of one-sided nodes that are neighbours in D.* The node g_1' is on the edge (g_1, g_2). The node g_2' is above g_2. So g_1' ≺ g_2 ≺ g_2', and the side is the occupied side of g_2 in all four cases.
- *A leaf x directly below a moved node n.* The node k_x is between x and n. So x' is below n and below n', on the side of x.
- *Generators with different edges in D and in X.* The construction uses the edge in D. The D-parent z of g can be an element of D \ X. Then z is not in a hanging branch: g ≺ z ≺ a for the X-parent a, so z is on the occupied side of a. No move moves z. So Case 2 applies with z_V = z. The branches of D that hang on z do not move.
- *Elements of D in no hanging branch and not in X.* They are fixed. A hanging branch contains all elements of D below its elements. So the parent of an element outside all hanging branches is also outside.

Different g ∈ Γ(X) are different elements of D, so their edges in D are different. The new tree is a sided tree also if a hanging branch is empty.

### 3.4 Proposition 3.5 — correct

*P kills Y.* The set D contains every Y ∈ 𝒴. If mov(μ) ∩ Y = ∅, then y_V = y_{V ∪ {μ}} for every y ∈ Y. The terms cancel in pairs.

*P(X).* The moved set of ρ_g meets X only in g. So for λ_g ∈ V the sets V and V Δ {ρ_g} give the same image of X with opposite signs. If there are several empty nodes, use the first one with λ_g ∈ V; this is an involution. The remaining sets V are the sets U ⊆ Γ(X) with |V| = |U|. The family with g' = q_g for empty nodes is a shift for σ, since the D-edge of g is a part of its X-edge.

*One vector for all Y.* [11c] Definition 3.1 (2) needs one vector c that does not depend on Y, and an element h ∈ G that can depend on Y. Lemma 3.2 (2) gives h ∈ G_X. Correct.

*(2).* [11c] Definition 3.1 needs P(y) = 0 for every y ∈ Y that does not define e. The orbit of y can be different from I, and it can be I. Lemma 1.4 (1) translates "y does not define e" into X_e ⊄ X_y. This covers both cases. The coefficients are 1 and −1, so the field has no influence.

---

## 4. Section 4 of [18a]

### 4.1 Lemma 4.1 — correct

*Is p(X)' a function of p and a_p(X) only?* Yes. The construction gives p(X)' = q_s(a, t) or ℓ_s(a, t). Here a = a_p(X). The side t = t_p and the side s = σ(p) depend on p only. The decision "node or leaf" depends on p only. The set Y is fixed for all X ∈ S.

*Is it a shift of each X?* Let r = r(a, t) be the greatest element of Y(a, t). Then g ≼ r ≺ q_s(a, t) ≺ a. No element of X is strictly between g and a, since a is the X-parent. So q_s(a, t) is on the X-edge above g. It can be above elements of Y that are on this edge. The node g is on the side of q_s(a, t) on which r is. For a leaf, meet(g, ℓ_s) = meet(r, ℓ_s) also if g ≠ r. For a one-sided node, s is the occupied side, as Definition 3.1 requires.

*Are the X_U in the orbit I?* Yes, by Lemma 3.2 (1). The elements of X_U can come from one choice for many X. This has no influence on the lemma, because Lemma 3.2 is a statement on one X and one shift.

### 4.2 Proposition 4.2 — correct

*The minimal j.* Let j be ≺-minimal in U, and let X_1, X_2 be j-equivalent. The set X_0 \ {j} is closed, and its isomorphism onto Z is unique. So q(X_1) = q(X_2) for all q ≠ j. For p ∈ U the X_0-parent of p is not j. If it is j, then p ≺ j and j is not minimal. So a_p(X_1) = a_p(X_2) for all p ∈ U, also for p = j. So (X_1)_U = (X_2)_U. If U has several minimal elements, each of them works. If j is not minimal, the claim can be false. The example of §8.3 shows this.

*The sum.* S is the complete support of u. So the sum of u over each j-class is the sum over its elements in S. It is 0. The identity (4.1) holds in Lin_F I.

So B(I) ⊆ C(I) needs neither (EI_d) nor extraction. It needs (H), (E) and rigidity.

---

## 5. Section 5 of [18a]

### 5.1 Theorem 5.1 — correct

- *BLin^eq is the same object.* [11c] Section 2 defines BLin^eq_F(I) with all G-invariant equivalence relations on I other than equality. This is [11a] Definition 1.9 for imaginary orbits. [18a] uses this definition in Lemma 2.3.
- *Transport of Cog^ex.* Let ψ : I → I' be the bijective G-map e ↦ X_e. [11c] Definition 3.1 is written for orbits inside 𝔖_d, and I' is not inside 𝔖_d. Proposition 3.5 (2) proves the condition of the definition for all finite 𝒴' ⊆ 𝔖_d. The operators P and h commute with ψ. So ψ^(-1)(c) is intrinsically extractable at e. This is the transport of [11c], proof of Theorem 4.4. Correct (N1).
- *The chain of inclusions.* C(I) ⊆ Cog^ex ⊆ BLin^eq ⊆ B(I) ⊆ C(I). The second inclusion is [11c] Lemma 3.2 (2). I read its proof. It uses only that a proper quotient of e does not define e.
- *[11c] Corollary 3.6.* I read the proofs of [11c] Lemmas 1.3, 1.5, 2.1, 3.2, 3.3, of Theorem 3.4 and of Corollary 3.6, and of [11a] Lemmas 1.6, 1.7, 2.4 and 2.6. They use oligomorphy and (D1). They do not use the Ramsey property, (AD) or no algebraicity. The hypotheses are (D1) for all relevant imaginary orbits, and BLin^eq = Cog^ex for each relevant imaginary orbit with at least two elements. Theorem 5.1 (1) and Lemma 1.4 (2) give exactly these.

### 5.2 Remark 5.2 — correct

The nodes of cl(a) have two occupied sides. The leaves on side t of the parent of a_j form the cone K_{a \ j}(a_j) of [11b] (F3).

### 5.3 Remark 5.3 — correct after repair G2

The proof in the remark shows that B(I) is contained in the span of the cogs. Three points are missing.

*Repair.* Let Z = cl(S_0), so G_{S_0} = G_Z.
1. *The cogs lie in B(I).* Let p ∈ Γ \ Z and p ∉ U. The sets X_U and X_{U ∪ {p}} are p-equivalent, and their signs are opposite. So each p-class sum of a cog is 0.
2. *BLin^eq over G_Z is B(I).* By Lemma 1.3 (1) with E = X \ {p(X)} ⊇ Z, p-equivalence is not equality under G_Z. This gives one inclusion. Let ≈ be a G_Z-invariant relation on I other than equality. By Theorem 6.1, the stabiliser of the class of X in G_Z is G_{X'} for a closed X'. By Lemma 1.3 (2), Z ⊆ X' ⊊ X. A ≺-minimal element g of X \ X' is a generator outside Z. So X' ⊆ X \ {g}, and each class of ≈ is a union of p-classes. This gives the other inclusion.
3. *The orbits.* By Theorem 6.1 and Lemma 1.3 (2), each open subgroup of G_Z is G_X for a closed X ⊇ Z. So each imaginary orbit over S_0 is isomorphic to an orbit I as in the remark.

Step 2 with Z = ∅ is also a direct proof of BLin^eq_F(I) = B(I), without extraction.

---

## 6. Section 6 of [18a]

### 6.1 The choice of X, and Step 1 — correct

K is open, so K ⊇ G_D for a finite D ⊆ L. Let |X| be minimal with G_X ⊆ K. If k(X) = X for all k ∈ K, then K ⊆ G_X by rigidity. Otherwise X_1 = k(X) ≠ X has the same size, and G_{X_1} ⊆ K. So X ⊄ X_1.

*Step 1.* The closure of a set adds only meets of pairs. So g ∈ cl(X_1 ∪ Z) and g ∉ X_1 ∪ Z give g = meet(b, b') with b, b' ∈ X_1 ∪ Z below g. An element of Z below g is in X_1, since g is ≺-minimal in X \ X_1. So b, b' ∈ X_1 and g ∈ X_1. This is false. Lemma 1.3 (1) with E = cl(X_1 ∪ Z) gives π. Correct.

### 6.2 Step 2 (primitivity) — correct

Let a be the X-parent of g, and let g be on side t of a.
- *Leaf.* No element of Z is on side t of a. So for each leaf w on side t of a, the set Z ∪ {w} is closed and isomorphic to X. For u < u' in Ω, the closure of Z ∪ {u, u'} adds only meet(u, u'), and this node is on side t of a. So there is one orbit of increasing pairs.
- *One-sided node.* All elements of X on side t of a are below or equal to g. Those below g are on side s. So Ω is the set of all nodes between b and a that have b on side s. Two of them are comparable. The set Z ∪ {w, w'} is closed. There is one orbit of pairs w ≺ w'.
- *Empty node.* X has only g on side t of a. So Ω is the set of all nodes on side t of a. The three orbits are as stated. For the first claim I checked the three triples: b ≺ c ≺ e with left sides only; b on the left side of c and c on the right side of e; b on the left side of c, and e incomparable to c, to its right. In each case (b, e) and (c, e) are in the given orbit, and (b, c) is in the first orbit. The mirror argument gives the second orbit. For the third orbit, meet(w, w') is on side t of a. So it is in Ω, and w and w' are its descendants on different sides.
- *No element of X above g.* Then a = ∞, and Ω is defined with the one side of ∞. If g is a leaf or an empty node, then X = {g}, Z = ∅ and Ω = L or Ω = N. If g is a one-sided node, then Ω is the set of all nodes above b with b on side s. The three arguments do not change.

### 6.3 Step 3 — correct

The stabiliser of g in G_Z is G_X, since X = Z ∪ {g}. If G_X ⊆ H ⊆ G_Z, then H·g is a block of G_Z on Ω. For H = K ∩ G_Z the block has more than one element by Step 1. By Step 2 it is Ω. So H = G_Z ⊆ K. The set Z is closed and smaller than X. This is the contradiction.

### 6.4 Theorem 6.2 — correct

G_e contains the stabiliser of a d-tuple, so it is open. The rest is Theorem 6.1 and Theorem 5.1. The statement "Cog^ex_F(I) does not depend on d" is correct: C(I) does not contain d.

### 6.5 An exact finite check of Theorem 6.1

Theorem 6.1 for the groups that contain G_a, a ∈ binom(A, d), is equivalent to this statement: the invariant equivalence relations on the orbit of a are exactly the relations "the same subset at the positions Y", for the closed sets Y of positions of cl(a). The program lists all orbits of pairs (finite trees with labels). It computes the relation that each orbit of pairs generates, with the exact composition of orbits. It also computes the joins.

| d | orbits of d-sets | orbits of pairs, for each | closed sets Y, for each | relations that are not of the form "same Y" |
|---|---|---|---|---|
| 1 | 1 | 3 | 2 | 0 |
| 2 | 1 | 43 | 7 | 0 |
| 3 | 2 | 363, 363 | 22, 22 | 0 |
| 4 | 5 | 2913, 2503, 2603, 2503, 2913 | 67, 67, 62, 67, 67 | 0 |

The values 43 and 7 for d = 2 agree with [12] row 57, which used the program of [11d]. For d = 3 that program did not finish. So the relevant orbits at level 3 are now known: up to isomorphism there are 1 + 4 + 16 = 21 relevant orbits with at least two elements at d = 3, and 101 at d = 4 (for d ≥ 2, the codes of level exactly d are the trees with d leaves in which each leaf is present or absent).

---

## 7. Corollary 6.3 — correct, and the Ramsey property is not necessary

*The claim of [11] Remark 3.8.* I read its proof. The group Aut(A') of the blow-up A' = B_d[Q] acts on an imaginary orbit I of B through the surjective map ρ. The stabiliser of a point (x, r) maps onto the stabiliser of the d-set x. So "defines" is the same relation in A' and in B. The maps σ and ρ carry the operators P in both directions. The proof is correct. It does not use the Ramsey property, although the remark assumes it.

*(ADpt) for the blow-up at d = 1.* [18a] takes (ADpt) from the Ramsey property. It also follows directly. Let y be a relevant imaginary of A' at level 1, and let b = (x, r) be a point. By [11a] Proposition 5.2 (4) and (6), y is a point or N = ker ρ fixes y. In the second case N moves b to infinitely many points. If y is a point other than b, the stabiliser of y in N moves b to infinitely many points. So a finite orbit of b under G_y gives y = b. This is (ADpt). The other parts of the proof use [11a] Proposition 5.2 (1), (2), (4) and (O2), and these do not use the Ramsey property. So Corollary 6.3 holds without it (R2).

---

## 8. Sections 7 and 8 of [18a], and a new example

### 8.1 The case d = 2 — correct

The five rows are correct. For N with σ(n) = left, the moves λ_n and ρ_n are the moves π_1 and π_2 of [12b] Proposition 5.5. With σ(n) = right one gets the mirror form. For the flags, meet(u, u') is always between u and m, so [12b] Proposition 5.6 is the case σ(u) = left.

### 8.2 The two examples at d = 3 — correct

I checked the generators, the signs, the moves and the table of the seven sets U in Section 8.1, and the table of the images of n in Section 8.2. All are correct.

### 8.3 A new example at d = 3: an empty node below a one-sided node

Let X = {n, m}, where n is a node on the right side of m. X is the image of the triples x < y < z with tree (x, (y, z)), where m = meet(x, y) and n = meet(y, z). We write (n, m) for X. The node m is one-sided with occupied side right. The node n is empty. So Γ(X) = {n, m}, and σ(m) = right is forced. We choose σ(n) = right (Section 8.2 of [18a] uses left). There are three moves.

**Extraction.** Let D be the set of the nine elements of this tree:

- b is the greatest element. Its left side has m as greatest element. Its right side is {v}.
- m has x on the left. Its right side has k as greatest element.
- k has n on the left and w on the right.
- n has y on the left and z on the right.

Here x, y, z, w, v are leaves. The edge above n in X is from n to m, and it contains k. The edge above n in D is from n to k. The edge above m in X is from m to ∞, and it contains b. The edge above m in D is from m to b. So both edges are different in X and in D.

*New elements.* Between m and b: a node m' with m on the right, and a copy x° of x on the left. Between n and k: nodes q ≺ r. The node n is on the right of q, and a copy y° of y is on the left of q. The node q is on the left of r, and a copy z° of z is on the right of r.

*Moves.* mov(λ) = {n, z}. mov(ρ) = {n, y}. mov(μ) = {m, x}.

*Copies.* The elements k, w, b, v do not move.

| moves at n | n_V | y_V | z_V | check at n_V | check at k |
|---|---|---|---|---|---|
| ∅ | n | y | z | y left, z right | n left of k |
| λ | r | y | z° | y ≺ n ≺ q, and q is left of r; z° right of r | r left of k |
| ρ | q | y° | z | y° left of q; z ≺ n, and n is right of q | q left of k |
| λ, ρ | r | y° | z° | y° ≺ q, and q is left of r; z° right of r | r left of k |

With μ, the node m' has x° on the left. The node m is on the right of m'. So k, w and all images of n, y, z are on the right of m'. Also m' is on the left of b. So all eight sets D_V are isomorphic to D.

*P(X).* The images of n have the signs n − r − q + r = n − q. The images of m have the signs m − m'. So P(X) = (n, m) − (q, m) − (n, m') + (q, m'). The node n is on the right of q, and q is between n and m. The node m is on the right of m'. So this is the cog of a shift.

*P kills Y.* Let Y ⊆ D be closed with X ⊄ Y.
- n ∉ Y. Then Y does not contain both y and z. If z ∉ Y, then λ fixes Y. If y ∉ Y, then ρ fixes Y. Example: Y = {m, x, k, z, w} is closed, λ moves z, and ρ fixes Y.
- n ∈ Y and m ∉ Y. Then x ∉ Y, since meet(x, n) = m. So μ fixes Y. Example: Y = {n, y, k, w, b, v}.

The set {m, y, z} misses n but it is not closed. P does not kill it, and it must not: y, z and m define X.

**Spanning.** Let Y be the set {m_1, m_2, m_3, e, f, n_1, n_2, n_3} of nodes with this tree: m_2 is on the right of m_3; e is on the right of m_2; m_1 is on the left of e, and n_2 is on the right of e; f is on the right of m_1; n_1 is on the left of f, and n_3 is on the right of f. So n_1 and n_3 are on the right side of m_1, m_2 and m_3. The node n_2 is on the right side of m_2 and m_3, but it is not below m_1. Let

  u = (n_1, m_1) − (n_1, m_2) + (n_2, m_2) − (n_2, m_3) + (n_3, m_3) − (n_3, m_1).

The sums of u for fixed n and for fixed m are 0. So u ∈ B(I). The vector u is not a cog.

*Common shifts.* The greatest elements are r(∞) = m_3, r(m_3, right) = m_2, r(m_2, right) = e and r(m_1, right) = f. Choose m* above m_3 with m_3 on the right. Choose N_1 between f and m_1, N_2 between e and m_2, and N_3 between m_2 and m_3, with f, e and m_2 on the right side. The shift of (n, m_i) is (N_i, m*). For example (n_3, m_3) has the shift (N_3, m*). N_3 is above m_2, and it is on the X-edge from n_3 to m_3. So c(n, m_i) = (n, m_i) − (N_i, m_i) − (n, m*) + (N_i, m*).

*The three sums.*

| U | sum of u(X) X_U | minimal j | how it cancels |
|---|---|---|---|
| {n} | (N_1, m_1) − (N_2, m_2) + (N_2, m_2) − (N_3, m_3) + (N_3, m_3) − (N_1, m_1) | n | fixed m |
| {m} | (n_1, m*) − (n_1, m*) + (n_2, m*) − (n_2, m*) + (n_3, m*) − (n_3, m*) | m | fixed n |
| {n, m} | (N_1, m*) − (N_2, m*) + (N_2, m*) − (N_3, m*) + (N_3, m*) − (N_1, m*) | n | fixed m |

All three sums are 0. So u = Σ u(X) c(X). In the last row the class of j = m does not work: for fixed n_1 the two terms are (N_1, m*) − (N_2, m*) ≠ 0. So j must be minimal. The program confirms this example for both choices of σ(n).

---

## 9. Does the argument prove too much?

I apply the argument literally. In each case a step fails, and I name it.

### 9.1 The C-relation without a convex order

*Version 1: no order, d-subsets instead of increasing d-tuples.* The conclusion of Theorem 5.1 (1) fails at d = 2 over every field. *Proof.* Let I be the set of the 2-sets of leaves, let n = meet(x, y), and let x' ≠ x be on the side of x at n. Consider the G-map φ({x, y}) = (x, n) + (y, n) into the vectors on the flags (leaf, node above it). The flags (x, n) and (y, n) do not define {x, y}. If P kills both flags, then φ(P({x, y})) = P(x, n) + P(y, n) = 0. So φ is 0 on Cog^ex(I). Let u = {x, y} − {x', y}. Then φ(u) = (x, n) − (x', n) ≠ 0. But u ∈ BLin^eq(I): each invariant relation other than equality contains "same meet". (Move x in a small cone, over the other entries. This gives two equivalent 2-sets {x, y}, {x_1, y} with the same meet. The stabiliser of n acts on the 2-sets with meet n as a wreath product in product action, and this action is primitive.) ∎

*Version 2: the C-relation with a generic linear order (not convex).* This structure satisfies Setting 1.1 of [11c], and it has no algebraicity. **W = W^eq fails for it at d = 2 in characteristic 2.** *Proof.* Let K be the space of all v such that, for each node n, the sum of v(x, y) over the pairs with meet n is 0. Let C_n and D_n be the two cones of n. Let γ_v(C, D) be the sum of v(x, y) over x ∈ C, y ∈ D with x < y. On K, γ_v(C_n, D_n) = −γ_v(D_n, C_n) = γ_v(D_n, C_n). So Φ(v) = Σ_n γ_v(C_n, D_n) does not depend on the names of the cones, and Φ is G-invariant. Choose x, y' ∈ C_n and y, x' ∈ D_n with x < y and x' < y'. Then w = (x, y) + (x', y') is in K, and Φ(w) = 1. Let W = K ∩ ker Φ. Then W ≠ K. Let e be a relevant imaginary that G moves. The orbit of e is infinite: by the pigeonhole principle an invariant relation with finitely many classes on the pairs relates two pairs that are one after the other in < and in different branches, and each two pairs have a common third pair in this position. So some translate of w has coefficient 0 at e. The coefficient of w at the one-point orbit is 1 + 1 = 0. So for each v ∈ K, the vector v − Φ(v) g(w) is in W for each g ∈ G, and for a suitable g it has the same coefficient at e as v. Hence K ⊆ W^eq and W ≠ W^eq. ∎ This is the mechanism of [11] §4.2.

*The step that fails.* "G preserves the sides" (Section 1.1). Some g ∈ G exchanges the two cones of n. So (H) is false for each choice of sides, and Lemma 1.3 (3) is false in version 1. (EI_2) is false at the cone C_n. (D1) is false: C_n and D_n are in one orbit and have the same stabiliser. In Theorem 6.1 take K = G_{C_n}. Then X = {x, n} is a smallest closed set with G_X ⊆ K, for x ∈ C_n. Step 1 holds. Step 2 fails at the bullet "g is a leaf": the orbit of x under G_n is C_n ∪ D_n, and it has the two blocks C_n and D_n.

### 9.2 (Q, E, <) with n dense classes, 3 ≤ n < ω, at d = 1

Let T be the set of points and classes. A set is closed if it contains the class of each of its points. Then (EI_1) holds, and spanning holds: C − C' is a combination of the vectors C − C* for one class C*. *The step that fails* is "the new elements" in Section 3.2, that is, fact (E). If D contains all classes, no class outside D exists. Also Lemma 1.3 (1) fails: n − 1 classes define the last class. In Theorem 6.1, let K be the group of the g ∈ G that act on the classes as even permutations. For n = 3, X = {C_1, C_2} is a smallest closed set with G_X ⊆ K, and Step 1 fails: no element of G_{{C_2, C_3}} moves C_1. This agrees with Cog^ex = 0 on the classes ([12d] Example 1.5 (1)). The text of [18a] §9.3 is correct.

### 9.3 (Q, E, <) with infinitely many dense classes, at d = 2

Lemma 1.3 (1), Proposition 3.5 (1) and Section 4 hold here for finite sets of classes. *The step that fails* is Lemma 1.3 (3): an automorphism can exchange C and D. So (EI_2) fails at {C, D}. Proposition 3.5 (2) then fails. The operator P of part (1) kills each closed set that does not contain C, but it does not kill the imaginary {C, D}, which does not define C. In Theorem 6.1 with K = G_{{C, D}}, the first conclusion "k(X) = X gives k ∈ G_X" fails. This agrees with [12d] Example 1.5 (2). The text of [18a] §9.3 is correct.

### 9.4 The structure A_1 of the note, at d = 2 — gap G3

Here each finite set of points is closed. The order < is linear, so closed sets are rigid. (EI_2) holds, since A_1 has least supports up to length 2 and no algebraicity. So Sections 1 and 2 of [18a] hold. The increasing pairs form one orbit Q, and B(Q) = BLin_F(Q). The conclusion is false, since W ≠ W^eq for the W of `rmk:conj-false`. So a step in Section 3 or 4 must fail. Which step fails depends on the definition of a shift.

*Weak shifts: only "all X_U are in I".* Then spanning holds. Choose a* below and b* above all entries of the support. Then u = Σ u(a, b) ((a, b) − (a*, b) − (a, b*) + (a*, b*)) for each u ∈ BLin_F(Q). *The step that fails is Lemma 3.2 (2)*: two weak shifts of (a, b) can have different relations R to a and b. So Proposition 3.5 does not give all weak cogs.

*Strict shifts: partners from a switch.* These cogs are extractable. By (sw1) to (sw3), some automorphism fixes b and b' and moves a to a'. So a and a' are in the same arc of the circle without b and b'. *The step that fails is Lemma 4.1.* [18a] excludes partners a', b' that are the same for all pairs of S. The proof of Proposition 4.2 needs less: for each U there must be j ∈ U such that X_U does not depend on the entry at j.

*Repair.* For U = {1} the partner a' depends on b only. For U = {2} the partner b' depends on a only. For U = {1, 2}, one of the two partners is constant on S. Let S be the set of the pairs (a_i, b_l), i, l ∈ {1, 2, 3}, with a_1, a_2, a_3 < b_1, b_2, b_3 and circular order a_1, b_1, a_2, b_2, a_3, b_3. Suppose that b' = b* is constant. The point b* lies between two neighbours on the circle, or it is one of the six points. In each case, for some l both arcs from b_l to b* contain one of the points a_i. The partner a'(b_l) is in one arc only. So a pair (a_i, b_l) violates the condition. If a' is constant, exchange the two letters. So no choice of strict shifts satisfies the claim of Proposition 4.2. ∎

In T the two definitions agree: a shift in the sense of Definition 3.1 has one type over X (Lemma 3.2 (2)), and Lemma 4.1 gives a common choice. So the proof uses the tree in both places.

### 9.5 The cherry vector at d = 2

The text of [18a] §9.2 is correct. For the tree (x, ((x', y), y')) the vector v = (x, y) − (x', y) − (x, y') + (x', y') is in BLin_F(Q). *The step that fails* is the hypothesis u ∈ B(I): the p-class of {x, y, n} for the first leaf contains no other term of v, so the class sum is 1. The sum for U = {first leaf} is not 0. The program confirms that (4.1) fails for v.

### 9.6 Result

In each case a step fails. The proof uses three special facts: the sides are invariant (rigidity), a new element exists on each edge over each finite set, and one new element has the same relation to all elements of Y on one side of a. The first fails in 9.1 and 9.3, the second in 9.2, the third in 9.4. So the argument does not prove a statement that is known to be false.

---

## 10. The new program (COMPUTED)

`experiments/local-coefficients/examples/crel18a_referee.py` (Python 3, no packages). Part 1 works with orbits of pairs of d-sets (§6.5). Parts 2 and 3 work in a concrete model of T. A leaf is a map from the dyadic rationals to {0, 1} that differs from a fixed map at finitely many places. Two leaves meet at the first place where they differ. The program computes sides, meets and closures from this model. So it also tests (E).

| command | what it checks | result |
|---|---|---|
| `relations 1,2,3` and `relations 4` | Theorem 6.1 for all groups that contain the stabiliser of a d-set, d ≤ 4 (exact; table in §6.5) | no exception |
| `cube 3 3000`, part 1 | Lemma 3.4 and Proposition 3.5 (1): all sided trees D with at most 5 elements, all closed X ≠ ∅, all σ | 10 324 cases, no failure; 200 484 sets Y with P(Y) = 0 |
| `cube 3 3000`, part 2 | the same for 3000 random D with 6 to 9 elements; 738 trials with X of level 3 and 765 of level 4 | no failure; 406 609 sets Y |
| `cube 3 3000`, control | the same with q_g above r_g, both sides of g occupied in D | D_V is not closed in 18 of 18 trials |
| `span 1 6`, level 3 | the identity (4.1) for a basis of the vectors of B(I) on a random Y, for each of the 16 types of codes of level 3, over F_2, F_3, F_5 | 724 vectors, no failure |
| `span 1 6`, level 4 | the same for each of the 80 types of level 4 | 1978 vectors, no failure; each type has a vector u ≠ 0 |
| `span 1 6`, balance | the class sums of each cog for all invariant relations other than equality | all are 0 |
| `span 1 6`, control | the shift of each X is chosen alone, directly above g in Y | (4.1) fails for all 124 (level 3) and all 334 (level 4) vectors |
| `example` | the example of §8.3; the cherry vector | as stated in §8.3 and §9.5 |

*Level* means the least d such that the code occurs at level d. These are finite tests. No verdict of this file depends on them.

---

## 11. The computations of [18a] — reproduced

`crel18a_check.py 2 2500` gives 79 920 sets, no failure, 740 trials with u ≠ 0, and 2245 failures of 2500 in the control. `crel18a_hist.py 7 2500` gives 226, 188, 161, 41. These are the printed numbers. The code tests what the table says, with one difference (N6).

---

## 12. Repairs for [18a]

**Errors.** None.

**Gaps.**
1. **G1**, Facts 1.2 (E). Replace the sentence "By [14b-c] Lemma 3.1, Step 4, ..." by: "The proof of [14b-c] Lemma 3.1, Step 4, uses only that the upper bounds of an element form a chain and that two elements on different sides of a node meet in this node. So it applies to D̂⁺." Or give the argument of §1.2.
2. **G2**, Remark 5.3 and row 8 of the table. Add the three points of §5.3. Without them, row 8 must say "B(I) is contained in the span of the cogs over S_0".
3. **G3**, Section 9.3, the item on A_1. Replace the last part by the argument of §9.4. Also say that "(EI)" means (EI_2) here: the note gives least supports for A_1 up to length 2 only.

**Nits.**
1. **N1**, Proposition 3.5 (2). [11c] Definition 3.1 is for orbits inside 𝔖_d. Say "at e, if we identify e with X_e". ([11c-c] N6 is the same point.)
2. **N2**, Section 0, item 2 of the strategy. A generator that is a leaf is not replaced by an element on the edge. Its partner is a leaf next to the edge.
3. **N3**, Facts 1.2 (E). "Sided subtree" is not defined. Say "with the induced relations". Say also why D̂ has meets (§1.2).
4. **N4**, Theorem 5.1. σ is fixed in Section 3.1. Say that C(I) is the span for one fixed σ. The proof shows that it does not depend on σ.
5. **N5**, Section 9.1. The argument that (EI) fails at L_n treats only closed sets X that contain n. Add: "If n ∉ X, then G_X moves n, so G_X is not the stabiliser of L_n." The conclusion of the theorem is in fact false there (§9.1 of this file).
6. **N6**, Section 11, last row. `crel18a_hist.py` is not exactly "Part 2 again". It uses |X| ≤ 4 and 7 ≤ |Y| ≤ 12.
7. **N7**, Section 9.4. The result of [14b] is on T as a structure, and Theorem 6.2 is on A. Remark R3 gives the connection.

**Remarks that make the results stronger.**
1. **R1.** Theorem 6.1 also settles row 64 of [12]: every imaginary of the C-relation is interdefinable with a finite set of leaves and nodes. It also gives the list of the relevant orbits at each level, which [12] §7 names as unknown at level 3.
2. **R2.** Corollary 6.3 holds without the Ramsey property (§7). So no result of [18a] needs it.
3. **R3.** T is homogeneous in a finite language with a linear order ([14b-c] Lemma 3.1), and Aut(T) = G. By Theorem 6.1, the relevant imaginary orbits of T at each level are orbits of closed sets. The proof of Theorem 5.1 does not change. So W = W^eq for every equivariant W ⊆ Lin_F binom(T, d), every d and every F.

---

## 13. What I did not check

- [18b] and [18c]. I did not read them. So I did not compare Theorem 6.1 with Theorem 5.2 of [18b].
- The facts (F1) to (F6) of [11b] §4.2 and (T0) to (T2) of [12b]. I read them, and I accept their earlier checks. In particular I did not prove again that A is homogeneous.
- The citations of [Ev], [KPT] and [Bod12]. The proofs of Theorems A, B and 6.1 do not use the Ramsey property from them.
- [12c] Proposition 7.1, the structure 𝔹 of [12d], and the group K' of [11] §4.5. [18a] mentions them only for comparison.
- The remark that nodes with three or more branches need a new idea.
- Finite instances of W = W^eq at d = 3. The program tests the main step and the codes, not the reconstruction. The reconstruction is [11c] Corollary 3.6, which I read.
- The case of version 2 in §9.1 has no second check.
