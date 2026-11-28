# 01. The technique of YBK and of the hexagon paper

This report belongs to the work on Conjecture 2.14 of `experiment.tex`.
It describes the proofs in two papers.

- **YBK**: Yang, Bojańczyk, Klin, *The finite length property of the Rado graph and friends*, arXiv:2605.21681v2.
- **HEX**: Pongrácz, *Finite-length permutation modules for free-amalgamation structures of arbitrary arity*, hexagon:2611.00356v1, a preprint of 10 November 2026.
- **EV**: Evans, *Permutation modules for Ramsey structures*, arXiv:2603.29606. HEX uses one result of EV.

**Status marks.**
CITED: the statement is in a paper, at the place given. I read every cited proof in YBK and HEX. I found no gap.
PROVED: this report gives a complete proof.
COMPUTED: checked with the command given.
OPEN: not known to me.
A "proof idea" is not a proof. It only says how the cited proof works.

Page numbers of YBK and HEX are the page numbers of the PDF files in `references/`.

---

## 0. Overview

Fix a finite set S of named atoms. Fix an orbit O of increasing d-tuples with entries outside S.
Both papers prove the following chain of statements.

1. **Reduction.** It is enough to study the spaces Lin_F O. (Steps S1, S2.)
2. **Doubling.** A *duo* is a tuple a in O with a "twin" tuple b. Each of the 2^d mixed tuples lies in O. The *cog* of the duo is the alternating sum of the mixed tuples. A cog is *balanced*: all its coordinate sums are zero. (S3.)
3. **Existence.** Every a in O has a twin over every finite set of parameters. For each coordinate i, an automorphism maps a_i to b_i and fixes all other atoms in sight. (S4, S5.)
4. **Minimality.** Every non-zero invariant subspace of Lin_F O contains all cogs. (S6.)
5. **Main step.** Every balanced vector is a linear combination of cogs. (S7 to S14.)
6. **Reconstruction.** Apply 3, 4 and 5 to all projections of O, from long tuples to short tuples. The result is W = W^ for every invariant subspace W. (S15 to S18.)
7. **Length.** The length of Lin_F O is 2^d. (S19.)

The two papers differ only in the proof of the main step.
YBK removes "conflicts" from the vector and then adds one fresh atom that completes many duos at once. This needs relations of arity at most 2.
HEX takes a linear functional that separates the vector from the cogs. A Ramsey theorem of Evans makes this functional invariant. HEX then moves the support of the vector into fixed order intervals. There the functional is a sum of functions of proper subtuples. Such a sum is zero on a balanced vector.

**Main conclusions.**

- **C1 (CITED).** HEX proves more than finite length. HEX Theorem 6.1 is the analogue of YBK Theorem 8.14 for every arity. So the conclusion of the conjecture is a known result for the random ordered 3-uniform hypergraph, if HEX is correct. See Section 3.
- **C2 (PROVED, Section 6).** Steps 4, 6 and 7 are formal. Step 4 needs only the twins of step 3. Steps 6 and 7 need only the twins of step 3 and the main step 5. Section 6 states and proves them for every homogeneous structure with a linear order. Consequence: the conclusion of the conjecture is equivalent to the main step, in a form that Section 6 makes exact (Theorem 6.10).
- **C3.** Only steps 3 and 5 use free amalgamation and the generic order. Section 5 lists every place.
- **C4.** Neither paper uses the words "primitive" or (H2). In both papers the main step does the work of (H2). Corollary 6.12 shows how (H2) enters for d = 1.

---

## 1. Setting and notation

### 1.1 The structures of the two papers

**YBK Theorem 7.3 (CITED, YBK p. 17).**
Let σ0 be a finite vocabulary with relations of arity at most 2.
Let C0 be a free amalgamation class of finite irreflexive σ0-structures.
Let C be the class of all expansions of members of C0 by a linear order <.
Let A be the Fraïssé limit of C.
Then A has the finite length property over every field. The same holds after finitely many constants are named.

YBK use the following description of C0 (YBK p. 16, cited there from Siniora and Solecki). C0 = Forb(F), where F is a set of finite σ0-structures. In every member of F, every two distinct elements x, y are *related*: R(x, y) or R(y, x) holds for some binary R in σ0.

**HEX Theorem 1.1 (CITED, HEX p. 2).**
Let L be a finite relational language of any arity. Let K be a Fraïssé class of finite L-structures with free amalgamation. Let K^< be the class of all expansions of members of K by a linear order <. Let A be the Fraïssé limit of K^<.
Then for every field F, every finite S and every increasing orbit O of degree d over S, the length of F[O] under the pointwise stabiliser of S is 2^d.

In both papers the order is *generic*: every linear order on every member of the class is allowed. So the order is independent of the other relations.

### 1.2 Notation

S is a finite subset of A. G_S is the pointwise stabiliser of S in Aut(A). YBK write Aut(A/S). HEX writes H_S.
A tuple is *S-increasing* if its entries are outside S and increase. An *orbit* is a G_S-orbit of S-increasing tuples.

Dictionary:

- S-increasing tuple: "S-ordered tuple" in YBK (indexed by a finite ordered set I); element of an "increasing orbit of degree d over S" in HEX; element of binom(A, d) in the note (S empty).
- Projection of a tuple a to a set J of positions: a|^J in YBK; p_J(a) in HEX; a o iota in the note. This report writes proj_J. Deletion of position i: (−)|^{−i} in YBK; p_{−i} in HEX. This report writes del_i.
- Balanced vectors: BLin_F O in YBK; Bal(O) in HEX. BLin_F O is the intersection of the kernels of del_i for all positions i.
- Doubled configuration: "O-duo a ∥ b" in YBK (Definition 8.3); "independent doubling (a, b)" in HEX (Definition 2.3).
- Mixed tuple: for a set K of positions, a^K has entry b_i for i in K and entry a_i otherwise.
- Cog: cog(a, b) = sum over all K of (−1)^{|K|} a^K. YBK write a ≬ b (Definition 8.5). HEX writes c(a, b) (Definition 2.4). Cog_F O is the span of all cogs.
- Coefficients in a space E: E is a linear subspace of F^n. Lin_E O is the set of finitely supported functions O -> E. A cog with coefficient λ in E is the formal product λ · cog(a, b). (YBK Remark 8.13.)
- Local coefficients: the maps ↾_i of YBK Definition F.1; the maps ρ_P of HEX (11); v|_Q in the note.
- Local closure W^: YBK Definition F.2; right side of HEX (12); the note.

---

## 2. The steps

Each step has: statement, role, proof idea, what the proof uses, place.

### S1. Reduction to ordered orbits

**Statement (CITED, YBK Claim 8.1, p. 18).** For every finite S the following are equivalent. (a) For each d, chains of G_S-invariant subspaces of Lin_F A^d have bounded length. (b) For each d and each orbit O of S-increasing d-tuples, Lin_F O has finite length under G_S.

**Role.** It replaces A^d by orbits of increasing tuples outside S. The conjecture is already stated on binom(A, d). So the conjecture does not need S1.

**Proof idea.** A^d is a finite union of G_S-orbits. Delete the entries in S and the repeated entries of a tuple, and sort the rest. This is a G_S-equivariant bijection from each orbit to an orbit of S-increasing tuples. Length is additive on direct sums.

**Uses.** A has finitely many orbits on A^d over S. The order < is invariant. No free amalgamation.

**Also in HEX.** Proof of Theorem 1.1, p. 21. HEX keeps a multiplicity space E_O for each orbit.

### S2. Reduction to balanced vectors

**Statement (CITED, YBK Claim 8.2, pp. 18–19).** For every finite S: Lin_F O has finite length for every orbit O if and only if BLin_F O has finite length for every orbit O.

**Role.** For finite length only. The description of all subspaces uses S16 in its place.

**Proof idea.** Induction on the number of positions. The map v -> (del_i v)_i has kernel BLin_F O. So length(Lin_F O) − length(BLin_F O) is at most the sum of the lengths of the spaces Lin_F del_i(O).

**Uses.** Linear algebra only.

### S3. Duos and cogs

**Definition (CITED, YBK Definition 8.3, p. 19).** Let O be an orbit with position set I. An *O-duo* a ∥ b consists of a, b in O with:
(1) a_i < b_i for all i;
(2) b_i < a_j for all i < j;
(3) for every binary R in σ0 and all i, j in I: R(a_i, b_j) <=> R(a_i, a_j) <=> R(b_i, b_j) <=> R(b_i, a_j).
With i = j and irreflexivity, (3) says: a_i and b_i are unrelated.

**Definition (CITED, HEX Definition 2.3, p. 6).** An *independent doubling* of a over S is a tuple b of distinct points outside S and a, with a_1 < b_1 < a_2 < b_2 < ... < a_d < b_d, such that a_i and b_i lie in the same cut over S, and the L-relations on S, a, b obey the *doubling rule*. Let r fix S and a and map b_i to a_i. An instance that contains both a_i and b_i for some i is false. Every other instance R(c_1, ..., c_m) has the truth value of R(r(c_1), ..., r(c_m)).

For arity at most 2 and irreflexive relations the two definitions agree (PROVED: compare (3) with the doubling rule pair by pair; the relations with S agree because a and b lie in O).

**Properties (CITED).**

- **D1, mixed tuples.** Every mixed tuple a^K lies in O. (YBK Remark 8.4; HEX p. 7.)
- **D2, switching automorphisms.** For each i there is an automorphism π_i in G_S with π_i(a_i) = b_i that fixes all other entries of a and of b. (YBK Remark 8.4; HEX Section 6.1.)
- **D3, one orbit.** All O-duos lie in one G_S-orbit. So Cog_F O is generated by one cog. (YBK p. 20, the lines after Definition 8.5; HEX p. 7, the lines after Definition 2.4.)
- **D4, balanced.** Cog_F O is contained in BLin_F O. (YBK Claim 8.6; HEX (5).) Proof idea: deletion of position i identifies a^K with a^{K xor {i}}, and their signs are opposite.

**Uses.** D4 uses nothing. D1, D2, D3 use homogeneity and the fact that the definition fixes the whole diagram of S, a, b. In YBK this needs arity at most 2: a diagram is determined by its pairs. In HEX the doubling rule fixes the diagram in every arity.

### S4. The fresh twin

**Statement (CITED, YBK Lemma 8.7, p. 20).** Let X, Y, {z} be disjoint finite subsets of A. Then there is an automorphism τ of A such that: (1) τ fixes every x in X; (2) τ(z) is unrelated to every y in Y and to z; (3) τ(z) > z.

**Role.** It is the only source of new atoms in YBK. The proof also gives: no element of X or Y lies between z and τ(z).

**Proof idea.** Form the free amalgam in C0 of X ∪ Y ∪ {z} and X ∪ {z'} over X. Put z' immediately after z in the order. Embed by homogeneity.

**Uses.** Free amalgamation of C0 (for "unrelated"). Generic order (the position of z' is free). Homogeneity. The statement implies no algebraicity.

**HEX.** HEX has no single lemma of this kind. It repeats the construction where it needs it: p. 6 (doublings), p. 8 (degree one), p. 13 (Lemma 4.1, Step 3), p. 17 (Section 5), p. 19 (Section 6.1).

### S5. Existence of duos over every finite parameter set

**Statement (CITED, YBK Lemma 8.8 and Lemma 8.9, pp. 20–21).**
Lemma 8.8: let a ∥ b be an O-duo over S, let z be in S, let S' = S minus {z}, and let X be a finite set that contains a, b and S' and not z. Let z' = τ(z) with τ from S4 for this X. Then az ∥ bz' is a duo over S' for the orbit of az.
Lemma 8.9: every a in O extends to an O-duo a ∥ b.

**What is used later.** S is arbitrary in Lemma 8.9. So for every finite D that contains S and a there is a duo a ∥ b such that the automorphisms π_i of D2 fix every atom of D other than a_i. This report calls such a pair (b; π_1, ..., π_d) a *switch of a over D* (Definition 6.1).

**Proof idea.** Start with the empty duo over S ∪ a. Move the entries of a one at a time from the parameter set into the tuple with Lemma 8.8.

**Uses.** S4. Arity at most 2 and irreflexivity (the case analysis in Lemma 8.8 is on pairs; the case R(z, z') uses "unrelated").

**HEX (CITED, pp. 6–7 and Section 6.1, p. 19).** Independent doublings are built by d successive free amalgamations. Stage i copies the current structure over itself minus {a_i} and puts b_i immediately after a_i. Section 6.1 does this over B = D minus a for any finite D, and checks that the map σ_i (a_i to b_i, identity elsewhere on D ∪ b minus {b_i}) is a partial isomorphism in every arity. Uses: free amalgamation, generic order, homogeneity.

### S6. Every non-zero invariant subspace contains the cogs

**Statement (CITED, YBK Theorem 8.10 and Corollary 8.11, p. 21).** Every non-zero G_S-invariant subspace V of Lin_F O contains Cog_F O. So Cog_F O has length 1.

**Role.** It shows that the bottom layer of Lin_F O is simple. It is the model for S17.

**Proof idea.** Take v in V and a with v(a) ≠ 0. Let S* be S together with all atoms of v that are not entries of a. Take a duo a ∥ b over S* (S5) and its automorphisms π_i. Then the product of the operators (1 − π_i), applied to v, is v(a) · cog(a, b). Reason: (1 − π_i) kills every tuple that does not contain a_i. Only a contains all a_i. Then D3 gives all cogs.

**Uses.** S5 over the large parameter set S*. D2. D3. No further use of free amalgamation.

**HEX.** HEX does not restate this. It cites it in Section 6.1 and Theorem 6.1.

### S7. The main step: balanced vectors are spanned by cogs

**Statement (CITED).**
YBK Theorem 8.12 = Theorem E.6 (pp. 23 and 41): let E be a subspace of some F^n. Every v in BLin_E O is a finite sum of terms λ · cog(a, b) with λ in E and a ∥ b an O-duo.
HEX Theorem 2.6 (p. 8): Bal(O) = Cog(O), for every finite S, every d ≥ 1 and every increasing orbit O of degree d over S. Coefficients are in F.

**The version with E follows from the version with F (PROVED).** *The proof writes v in a basis of E.* Let e_1, ..., e_n be a basis of E and v = sum_k e_k v_k with v_k in Lin_F O. Then del_i v = sum_k e_k del_i v_k. The e_k are independent. So v is balanced if and only if every v_k is balanced. Write each v_k as a combination of cogs and multiply by e_k. ∎

**Role.** With D4 it gives BLin = Cog. With S2 and S6 it gives finite length. With S16 and S17 it gives the description of all subspaces.

**Uses.** See S8 to S11 (YBK) and S12 to S14 (HEX). Both proofs are inductions on the degree. Both must treat all finite S at once (see S8).

### S8. Slices of a balanced vector are balanced

**Statement (CITED, YBK Lemma E.1, p. 36; HEX Lemma 4.1, Step 1, p. 12).** Let v be balanced, i a position and z an atom. Let O^{i:z} be the set of tuples of O with entry z at position i. Let v^{i:z} be the part of v on O^{i:z}. Then del_i(O^{i:z}) is one orbit of (S ∪ {z})-increasing tuples, and del_i(v^{i:z}) is balanced.

**Role.** It is the induction step on the degree in both proofs. The degree drops by one. The parameter set grows by one atom.

**Uses.** Nothing. Consequence: an extension of the main step to another structure must be stated for all finite parameter sets S.

### S9. YBK: conflicts and their resolution

**Definitions (CITED, YBK p. 36).** Let T be a finite subset of O. A *location* in T is a pair (i, x): position i and atom x = c_i for some c in T. Two locations (i, x) and (j, y) are in
- an *equational conflict* if i ≠ j and x = y;
- a *relational conflict* if x and y are related in σ0 (or equal), but not in the same way as c_i and c_j for c in O.
Two distinct unrelated atoms are never in conflict. The order plays no role in conflicts. The locations of a cog have no conflict.

**Lemma E.2 (CITED, p. 37).** Let K and V0 ⊆ V be finite subsets of O. Suppose V0 ∪ K and V have no equational conflict. Then some automorphism π fixes S and all atoms of V0, and V ∪ π(K) has no equational conflict.

**Lemma E.3 (CITED, p. 37).** The same with "relational conflict" in place of "equational conflict".

**Role.** They move the auxiliary atoms of a cog decomposition away from the atoms of the vector.

**Uses.** E.2 uses S4 with Y empty. It needs only: an atom outside a finite set X has an image under G_X different from itself. This follows from (H1).
E.3 uses S4 with Y non-empty: the new atom is unrelated to the atoms of Y. The conflict then disappears, because unrelated atoms are not in conflict. This is free amalgamation.

### S10. YBK: conflict-free vectors, with one fresh top atom

**Statement (CITED, YBK Claim E.4, pp. 38–39).** If v in BLin_E O has no conflict, then v is a sum of cogs λ · cog(a^+, a^−) such that the tuples of v and all the duos together have no conflict.

**Proof idea.** Induction on the degree, then on the number k of distinct atoms at the greatest position j.
(a) If k ≤ 1 then v = 0.
(b) Take two atoms a ≠ b at position j. By S8 and the outer induction, del_j(v^{j:a}) is a sum of cogs over S ∪ {a}. The same holds for b. Lemma E.3 makes all these duos conflict-free together with v.
(c) *Invent one new atom z.* It is greater than all atoms present. It lies in the S-cut of a and b. It is related to S and to the atoms of the duos of a exactly as a is. It is related to the atoms of the duos of b exactly as b is. It is unrelated to a and to b. These demands are consistent because there is no equational conflict.
(d) The structure with z embeds in A. Suppose it contains a forbidden structure F. All pairs of F are related. So F contains z, and not a or b. F contains at most one atom per position, because two atoms at one position are unrelated. Map z to a, map the atom of F at position i to a^+_i for one fixed duo, and fix S. This is an embedding of F into A. YBK note: "we only need to check this for pairs". This is a contradiction.
(e) Now a^+ a ∥ a^− z and b^+ b ∥ b^− z are duos. Subtract the corresponding cogs. The slices at a and at b both move to z. So k drops.

**Uses.** Free amalgamation in the form C0 = Forb(F) with all pairs related. Arity at most 2 (step d, and the definition of conflict). Generic order (z is above everything, in a given S-cut). The single atom z is a twin of a over one set and a twin of b over another set at the same time.

**Remark.** On p. 39, "K = A^− a ∪ B^− z" is probably a misprint for "K = A^− z ∪ B^− z". The argument is not affected.

### S11. YBK: removal of relational and of equational conflicts

**Statement (CITED, YBK Claim E.5, pp. 40–41, and Theorem E.6, p. 41).**
E.5: if v in BLin_E O has no equational conflict, then v is a sum of cogs, and v with the duos has no equational conflict.
E.6: every v in BLin_E O is a sum of cogs.

**Proof idea (the slice replacement).** Take a location (i, a) in a conflict. By S8 and induction, v^{i:a} = sum of λ · (cog(a^+, a^−) with a inserted at position i). Take a twin a' of a by S4, over all other atoms present. By Lemma 8.8, a^+ a ∥ a^− a' is a duo. Put
v' = v − sum λ · cog(a^+ a, a^− a') = v − v^{i:a} + (the same slice with a' in place of a).
The location (i, a) is gone. In E.5 the twin a' is also unrelated to all atoms that were in relational conflict with (i, a) (S4 with Y non-empty). In E.6, Y is empty. The number of conflicts drops. The base cases are E.4 and E.5.

**Uses.** S4 (free amalgamation, generic order), Lemma 8.8 (arity at most 2), S8, S9.

### S12. HEX: the separating functional

**Statement (CITED, HEX Lemma 3.1, p. 9; from EV Corollary 1.5, p. 4).** Let U be a G_S-invariant subspace of F[O] and v a vector outside U. Let T be S together with the atoms of v. Then there is a function f : O -> F, invariant under G_T, whose linear extension is zero on U and non-zero on v.

**Role.** It turns "v is not in Cog(O)" into a function f that depends only on the type of a tuple over T.

**Uses.** (A, S) is ω-categorical and Ramsey. HEX cites the Nešetřil–Rödl theorem for K^< and a result that naming constants keeps the Ramsey property (HEX p. 8). No use of the form of the amalgamation beyond this. EV Corollary 1.5 follows from EV Theorem 2.8 by linear algebra in F^l (as in the proof of EV Corollary 2.3, pp. 12–13).

### S13. HEX: slice replacement into a prescribed cut, and the fixed-interval representative

**Lemma 4.1 (CITED, HEX pp. 11–14).** Let v be balanced, let z occur at position i, and let P be the set of *partners* of z: the atoms at other positions in tuples of v with z at position i. Let D be a finite set that contains S and the atoms of v. Let J be a cut over D such that every p in S ∪ P has the same order relation to the points of J as to z. Then there is z' in J such that the vector v', obtained from v by the replacement of z by z' at position i only, satisfies: v' is balanced, v − v' is in Cog(O), and the atoms of v' are atoms of v or z'.

**Proof idea.**
Step 1: the slice is a sum of cogs of degree d − 1 over S ∪ {z} (S8 and induction).
Step 2: copy the auxiliary atoms of these cogs over B = S ∪ {z} ∪ P, so that no copied atom lies between z and the cut J. This uses an amalgam with D over B and a free choice of the order.
Step 3: add z' in J as a copy of z over the copied configuration C minus {z}, by a free amalgam. Then every instance with both z and z' is false. Each cog of degree d − 1, with z and with z' inserted, gives a cog of degree d. This is checked against the doubling rule in every arity.
Step 4: v − v' is the sum of these cogs.

**Lemma 4.3 (CITED, HEX pp. 15–16).** Let T ⊇ S be finite. Let J_i be the rightmost T-cut inside the S-cut of position i. For every balanced v there is a balanced u with v − u in Cog(O), no atom of u in T, and the i-th entry of every tuple of u in J_i.

**Proof idea.** Stage 1 gives every atom one position (as in YBK E.6). Stage 2 treats positions d, d − 1, ..., 1 and moves each atom above all unmoved atoms and all points of T in its S-cut, and below all moved atoms. Then the hypothesis of Lemma 4.1 on the partners holds.

**Uses.** Free amalgamation: z' is free from z (Step 3). Generic order, in a strong form: the twin z' can lie far from z in the order, across points of D (Steps 2 and 3, Lemma 4.3). The induction hypothesis over S ∪ {z}.
By inspection of Steps 3 and 4: the proof does not use that the amalgam of Step 2 is free. It uses that an amalgam exists whose order can be chosen as described.

### S14. HEX: completion of the main step

**Statement (CITED, HEX Section 5, pp. 16–18).** Bal(O) = Cog(O).

**Proof idea.** Degree one is direct (HEX p. 8): one fresh point b, free from all atoms of v and to their right, makes every [x] − [b] a cog.
For d ≥ 2 suppose v is balanced and not in Cog(O). Take f from S12 with f(v) = 1, and u from Lemma 4.3. Then f(u) = 1.
For each tuple a of u choose an independent doubling b(a) over S that is freely amalgamated with T ∪ a over S ∪ a, with b_i in the T-cut of a_i.
*Key claim:* for a non-empty set K of positions, the type of the mixed tuple a^K over T depends only on the retained subtuple of a (the entries at positions outside K). Three cases for an instance: no twin (it is an instance on T and the retained entries); a twin and a point of T minus S (false by free amalgamation); a twin and no such point (given by the doubling rule and the diagram of O). The order relations with T are fixed because all i-th entries lie in the cut J_i.
So f(a^K) = g_K(retained subtuple of a). Since f is zero on cog(a, b(a)): f(a) = − sum over K ≠ ∅ of (−1)^{|K|} g_K(retained subtuple). Multiply by u(a) and add. Each term is a sum of g_K against a proper projection of u. It is zero. So f(u) = 0. Contradiction.

**Uses.** Ramsey (S12). Free amalgamation: the twins are free from T minus S over S ∪ a. Generic order: twins in the T-cut of their originals; Lemma 4.3. No bound on the arity. No conflicts. No explicit decomposition.

### S15. Projected orbits and the local coefficient maps

**Statement (CITED, YBK p. 42, start of F.1, and Definitions F.1, F.2; HEX Section 6.1, pp. 19–20, and (11)).** Let O have position set I. For J ⊆ I, proj_J(O) is an orbit. A G_S-equivariant bijection between proj_J(O) and proj_J'(O) is the re-indexing of positions. Let Q_1, ..., Q_t be the distinct projected orbits, with non-increasing degrees. For each i, the map ↾_i collects the projections proj_J v for all J with proj_J(O) = Q_i. The local closure W^ is the set of v with v↾_i(a) in W↾_i(Q_i) for all i and all a in Q_i.

**Role.** It defines the maps of Theorem 8.14. These are the local coefficients of the note.

**Uses.** No algebraicity (H1), for the statement on equivariant bijections. YBK cite Hodges. HEX derives (H1) from free amalgamation.

### S16. Claim F.4

**Statement (CITED, YBK Claim F.4, pp. 42–43).** If v is in W^ and v↾_i' = 0 for all i' > i, then v↾_i is a balanced vector of Lin_E Q_i with E = W↾_i(Q_i).

**Role.** It replaces S2. Once the local coefficients on shorter tuples vanish, the local coefficient on Q_i is balanced.

**Uses.** Nothing: composition of projections. HEX p. 20 says the same.

### S17. Claim F.5

**Statement (CITED, YBK Claim F.5, p. 43).** Every cog λ · cog(a, b) of Q_i with λ in W↾_i(Q_i) is the image under ↾_i of a vector w' in W with w'↾_i' = 0 for all i' > i.

**Proof idea.** Take w in W with w↾_i(a) = λ. Let S' be S with all atoms of w outside a. Take a duo of a over S' and its automorphisms π_j (S5). Put w' = product of (1 − π_j) applied to w. As in S6: w'↾_i = λ · cog(a, b), and w'↾_i' = 0 for i' > i. YBK then write: "Since all Q_i-duos are in the same orbit, it is enough to show [this] for this particular duo."

**Uses.** S5 over the large parameter set S'. D2. D3.

### S18. Lemma F.3, Theorem 8.14 and HEX Theorem 6.1

**Statement (CITED, YBK Lemma F.3, p. 42, and Theorem 8.14, p. 24).** For i = 1, ..., t + 1: W^ ∩ ker(↾_i) ∩ ... ∩ ker(↾_t) is contained in W. For i = t + 1 this is W^ = W.

**Proof idea.** Induction on i. The case i = 1 is trivial, because ↾_1 is the identity. For the step take v in W^ with v↾_i' = 0 for i' > i. By S16, v↾_i is balanced. By S7 it is a sum of cogs. By S17 there is w in W with the same ↾_i and with w↾_i' = 0 for i' > i. Then v − w falls under the induction hypothesis.

**Uses.** S7 for every projected orbit Q_i and every coefficient space E. S15, S16, S17. Nothing else.

**YBK prove this for one orbit O.** They write that the case of several orbits "is very similar" (p. 41). **HEX Theorem 6.1 (CITED, pp. 20–21)** states the case of several orbits with multiplicities, for every arity. Its proof is "by transfer": it checks that S16, S7 (HEX Theorem 2.6) and S17 (HEX Section 6.1) are available. Proposition 6.9 below gives the argument for several orbits in full.

### S19. The length formula

**Statement (CITED, YBK Corollary 8.16, p. 24, Corollary F.6 and Section F.2, p. 44; HEX Theorem 1.1 and Section 7.1, p. 21).** The length of Lin_F O under G_S is exactly 2^d.

**Proof idea.** Upper bound: by S18, W is determined by the spaces W↾_i(Q_i). Their dimensions add up to the number of subsets J of I, which is 2^d. Lower bound: for a duo of a with automorphisms π_j, put v_J = product over j in J of (1 − π_j) applied to a. The J'-component of the local coefficients of v_J is non-zero exactly if J ⊆ J'. Add the vectors v_J one at a time, in order of non-increasing |J|. Each step is strict.

**Uses.** Upper bound: S18. Lower bound: S5 only.

**Also in HEX (CITED, Corollary 1.2, p. 3, and Section 7.2).** For a finite field F there are finitely many closed invariant subspaces of F^{A^k}. Each is generated by functions that are fixed over S and at most k more atoms. This is the dual form of Theorem 6.1. I did not check Section 7.2 in detail.

---

## 3. Which results describe all invariant subspaces

1. **YBK Theorem 8.14 (CITED, p. 24; proof in Appendix F.1).** Structures: those of YBK Theorem 7.3 (Section 1.1), so arity at most 2. Statement: there is a finite family of equivariant linear maps ↾_i from Lin_F A^d to Lin_{F^{n_i}} O_i, with O_i an orbit of increasing tuples of length at most d, such that every equivariant subspace W equals the set of v with v↾_i(a) in E_i for all i and a, where E_i = { w↾_i(b) : w in W, b in O_i }. The proof works with G_S for any finite S and with one orbit O.

2. **HEX Theorem 6.1 (CITED, p. 20).** Structures: generic linear order added to the limit of a free amalgamation class in a finite relational language of **any arity**. Statement: let 𝒪 be a finite set of increasing orbits over S of degree at most k, with a finite-dimensional space E_O for each O, and V the direct sum of the spaces E_O ⊗ F[O]. For a target orbit P let Z_P be the direct sum of E_O over all pairs (O, J) with proj_J(O) = P, and ρ_P(v)(b) the vector of the sums of v_O(a) over a in O with proj_J(a) = b. Then every G_S-invariant W ⊆ V equals { v : ρ_P(v)(b) in E_P(W) for all P and all b in P }, with E_P(W) = { ρ_P(w)(b) : w in W }.

3. **EV Theorem 1.4 and Theorem 2.8 (CITED, pp. 4 and 12).** Structures: ω-categorical Ramsey structures. Statement: u lies in an invariant submodule X if and only if Ω_S(u) lies in Ω_S(X), where S supports u and Ω_S takes the sums over the orbits of the stabiliser of S. This describes every submodule, but with sums that depend on the support of u. It is not a description by a fixed finite family of local coefficients.

4. YBK list further results for comparison at Theorem 8.14: Gray [26, Cor. 3.17]; Hofman, Leroux, Totzke [31, Thm. 15]; Hofman, Różycki [32, Thm. 3.4]; Ghosh, Hofman, Lasota [23, Sec. 6]; Evans [18, Thm. 1.4]. The last one is item 3. I did not read the other four papers. Their titles concern the symmetric group of infinite degree, unordered data vectors and orbit-finite systems of linear equations.

**Answer to the question on HEX.** HEX proves the analogue of YBK Theorem 8.14 for arbitrary arity, and not only finite length. The route is: Theorem 2.6 (cogs span balanced vectors), then Theorem 6.1 (marginal description), then Theorem 1.1 (length).

**Translation to the note (PROVED).** *The proof matches the two notations.* Take S empty, 𝒪 the set of all orbits of binom(A, d), and E_O = F. Then V = Lin_F binom(A, d). A target orbit P is an orbit Q of binom(A, m) with m ≤ d. A pair (O, J) with proj_J(O) = Q is a pair (O, iota) in I_d(Q). So Z_P = F^{I_d(Q)}, ρ_P(v)(b) = v|_Q(b) and E_P(W) = E_Q. HEX (12) is W = W^. ∎

**Consequence (CITED: HEX Theorem 6.1).** The conclusion of Conjecture 2.14 holds, for every d and every field, for the random ordered 3-uniform hypergraph, and for every "random (A-free) ordered hypergraph" of the table of the note. The class of all finite 3-uniform hypergraphs has free amalgamation, and the order is generic. So this structure is a known case, **under the condition that HEX is correct**. HEX is a preprint. The 9 undecided instances of the experiment are then exact.
HEX does not cover the universal homogeneous permutation (the second order is not a free relation) and the generic partial order with a linear extension (the partial order is not free, and the linear order is not generic).

---

## 4. The two proofs of the main step

| | YBK Appendix E | HEX Sections 3 to 5 |
|---|---|---|
| Form | direct: builds the decomposition | indirect: a separating functional gives a contradiction |
| Induction | on the degree, then on the number of conflicts, then on the number of top atoms | on the degree only |
| Normal form of the vector | no equational conflict, then no relational conflict | no atom in T, and position i inside one T-cut, where T = S ∪ atoms of the first vector |
| Twin of one atom (slice replacement) | E.5, E.6: twin immediately after z, unrelated to z and to the conflicting atoms | Lemma 4.1: twin in a prescribed cut, possibly far from z, free from z |
| How slices are merged | E.4: one new atom z is a twin of a and of b at the same time | never; the identity f(a) = − sum (−1)^{\|K\|} g_K and balancedness replace it |
| Ramsey property | not used | used (EV Corollary 1.5) |
| Arity | at most 2 | any |
| Coefficients | any subspace E of F^n | F; E by a basis (S7) |

**What YBK Appendix E needs from the structure.**

- (Y1) A twin z' of an atom z over a finite set X: same type over X, z' > z, no atom of X between them, and z' unrelated to z. (S4 with Y empty.)
- (Y2) The same, and z' unrelated to a given finite set Y. Then relational conflicts disappear. (S4 with Y non-empty.)
- (Y3) A common top atom: one atom z that has the relations of a to one finite set and the relations of b to another finite set, is unrelated to a and b, and lies above all atoms present. The existence proof uses that a forbidden structure has all pairs related, and that types are determined by pairs. (S10.)
- (Y4) Recognition: the pairs of tuples that the construction produces are duos. This is checked on pairs. (Definition 8.3, Lemma 8.8.)

**What HEX needs from the structure.**

- (X1) (A, S) is ω-categorical and Ramsey, for every finite S. (S12.) For S empty, the remark with label `rmk:experiment` of the note cites this property for the universal homogeneous permutation, for the generic partial order with a linear extension and for the random ordered hypergraph. I did not check these citations.
- (X2) A twin z' of z in a prescribed cut over D. The cut must agree with z on S and on the partners of z. z' has the type of z over the auxiliary configuration and is free from z. The auxiliary configuration can be copied so that it does not separate z from the cut. (S13.)
- (X3) Recognition: a cog of degree d − 1 over S ∪ {z}, with z and z' inserted, is a cog of degree d over S. (S13, Step 3.)
- (X4) An independence statement: for each tuple a of the normal form there is a doubling b(a) such that the type of a^K over T is a function of K and of the retained subtuple of a. Free amalgamation gives this for the L-relations: twins are free from T minus S. The fixed cuts give it for the order. (S14.) Lemma 6.13 states the formal part of S14 with exactly this hypothesis.

**The main differences.**
(1) YBK must build one atom that serves two slices (Y3). HEX never does this. This is the reason why HEX has no bound on the arity.
(2) HEX pays with the Ramsey property and with the stronger use of the order (X2): twins in far cuts.
(3) YBK control the relations among the atoms of the vector (conflicts). HEX controls only the position of the atoms relative to T.
(4) Both use a canonical "free" type of a twin pair, and both use that the new atom is free from given old atoms: (Y2), (Y3) in YBK; (X2), (X4) in HEX.

---

## 5. Places that matter for structures without free amalgamation

### 5.1 Uses of "all duos lie in one orbit" (D3)

| Place | What is used |
|---|---|
| YBK p. 20, after Definition 8.5 | Cog_F O is generated by one cog. |
| YBK Theorem 8.10, first line of the proof | "it is enough to show that V contains a ≬ b for some b": the duo over S* gives all cogs. |
| YBK Corollary 8.11 | Cog_F O has length 1. |
| YBK Claim F.5, p. 43 | the duo over S' (atoms of w) gives every cog of the decomposition of S7. |
| YBK Lemma 8.8; Claim E.4 ("routine to check that a^+a ∥ a^−z and b^+b ∥ b^−z are O-duos"); Claim E.5 and Theorem E.6 (through Lemma 8.8) | recognition: new pairs of tuples are duos, because Definition 8.3 is a condition on pairs. |
| HEX p. 7, after Definition 2.4 | the doubled configurations "form one H_S-orbit". |
| HEX Lemma 4.1, Step 2 (transported cogs h(c_r)) and Step 3 (I_z(c_r) − I_z'(c_r) is a cog) | recognition by the doubling rule. The rule is symmetric in a_i and b_i, so both orders of z and z' are allowed. |
| HEX p. 8 (degree one) and Section 5 (c(a, b(a)) is in U) | recognition. |
| HEX Theorem 6.1 and Section 7.1 | through YBK Theorem 8.10 and Claim F.5: a doubling over D minus a is a doubling over S. |

The lower bound of S19 needs one duo and not D3.
Section 6 shows what replaces D3 in S6, S17 and S18: every orbit of pairs (a, b) that contains a switch over every finite set (a *duo orbit*). Then the main step must produce cogs of duo orbits. D3 is not needed for the formal steps.

### 5.2 Uses of "the new atom is unrelated to (free from) old atoms"

| Place | New atom | Unrelated to |
|---|---|---|
| YBK Definition 8.3 (3) with i = j; Remark 8.4 | b_i | a_i |
| YBK Lemma 8.7 (2) | τ(z) | z and all of Y |
| YBK Lemma 8.8, last case | z' | z |
| YBK Lemma E.3 | τ(a) | the atoms in relational conflict with (i, a) |
| YBK definition of relational conflict, p. 36 | | unrelated atoms are never in conflict |
| YBK Claim E.4 | z | a and b; step (d) uses that forbidden structures have all pairs related |
| YBK Claim E.5 | a' | a and the conflicting atoms Y |
| YBK Theorem E.6 | a' | a |
| HEX p. 6, construction of doublings | b_i | a_i (every instance with both is false) |
| HEX p. 8, degree one | b | every atom x of v, at the same time |
| HEX Lemma 4.1, Step 3 | z' | z (and D minus C) |
| HEX Section 5 | the twins b(a) | T minus S, in instances with any further arguments |
| HEX Section 6.1 | b_i | a_i; also: no algebraicity from free amalgamation |

YBK Lemma E.2 uses Lemma 8.7 only for a fresh image. Unrelatedness is not used there.

### 5.3 Uses of the generic order

YBK: Lemma 8.7 (3) (twin immediately after z); Claim E.4 (z above all atoms, in a given S-cut); the amalgamation of the class C (p. 16).
HEX: doublings (b_i immediately after a_i); degree one (b to the right of all atoms of v); Lemma 4.1 Steps 2 and 3 and Lemma 4.3 (twins in far cuts; free placement of auxiliary atoms); Section 5 (b_i in the T-cut of a_i); the Ramsey property of K^<.

### 5.4 Uses of arity at most 2 in YBK

Definition 8.3 (3) and Remark 8.4 (a diagram is determined by pairs); Lemma 8.7 ("unrelated" is a statement on pairs); Lemma 8.8; the definition of conflicts; Claim E.4, step (d).

### 5.5 Named parameters

- S8: both inductions pass from (S, degree d) to (S ∪ {z}, degree d − 1). The number |S| + d does not grow.
- S6 and S17 need twins over large parameter sets (S*, S'). They need no other property of these sets.
- S12 needs the Ramsey property with S named, and the invariance of f over T.

**Lemma 5.1 (PROVED).** Suppose A has no algebraicity and is primitive on tuples up to length d. Let S have k elements, and let O be a G_S-orbit of S-increasing m-tuples with k + m ≤ d. Then every G_S-invariant equivalence relation ~ on O is J-equality for some set J of positions.

*Proof. The proof moves ~ to an Aut(A)-invariant relation on tuples of length k + m.* For a in O let t(a) be the increasing tuple with entry set S ∪ a. The set P of positions of the entries of S in t(a) does not depend on a. Let O' be the Aut(A)-orbit of t(a); it does not depend on a. For t' in O' let S(t') be the subtuple at the positions P and x(t') the subtuple at the other positions. If t' = h t(a), then S(t') = hS and x(t') = ha. Define t' ≈ t'' if S(t') = S(t'') and g^{-1}x(t') ~ g^{-1}x(t'') for an automorphism g that maps S to S(t') in increasing order. Two such g differ by an element of G_S, and g^{-1}x(t') lies in O. So ≈ is well defined. It is an Aut(A)-invariant equivalence relation on O'. By (H2) it is J'-equality for some J'. Suppose a position p of P is not in J'. By (H1) some automorphism fixes all entries of t' except the entry at p and moves that entry. Then t' and its image are J'-equal and have different S-parts. This contradicts the definition of ≈. So P ⊆ J'. For a, a' in O: a ~ a' if and only if t(a) ≈ t(a'), if and only if a and a' agree at the positions that correspond to J' minus P. ∎

### 5.6 (H1) and (H2) in the two papers

(H1) is used explicitly once: S15. It is also what YBK Lemma E.2 needs. It follows from free amalgamation.
(H2) is not mentioned in either paper. The main step implies what (H2) is needed for. Example: in degree one HEX joins any two points x, y of O through one fresh point b, and [x] − [b], [y] − [b] are cogs. For a general structure this "connectedness by cogs" is exactly where (H2) must be used. See Corollary 6.12.

---

## 6. The formal part of the proof, for every homogeneous structure with a linear order

This section is my analysis. All statements are PROVED here, except where marked.
It isolates what S6, S16, S17, S18 use. It shows that the conjecture is equivalent to the main step.

**Setting.** A is a countable homogeneous structure with finitely many relations. One relation is a linear order <. S is a finite subset of A. X_d is the set of S-increasing d-tuples. "Orbit" means G_S-orbit. "Invariant" means G_S-invariant. For v in Lin_F X_d and an orbit Q of S-increasing m-tuples, the local coefficient v|_Q, the space E_Q(W) and the local closure W^ are defined as in the note, with G_S-orbits of S-increasing tuples. For S empty this is the setting of the note. A has finitely many orbits of m-tuples and of pairs of m-tuples, for each m.

**Definition 6.1 (switch).** Let Q be an orbit of m-tuples, a in Q, and D a finite set that contains S and a. A *switch of a over D* is a tuple b = (b_1, ..., b_m) with automorphisms π_1, ..., π_m of A such that for every j:
(sw1) π_j fixes every element of D other than a_j;
(sw2) π_j(a_j) = b_j and b_j ≠ a_j;
(sw3) π_j(b_k) = b_k for every k ≠ j.

Then π_j is in G_S, b_j is outside D, and the b_j are distinct. The mixed tuple a^K is the image of a under the product of the π_j with j in K, in any order. So a^K lies in Q. A switch over D is a switch over every smaller D' that contains S and a.

**Definition 6.2 (duo orbit, cog).** An orbit Δ of pairs (a, b) in Q × Q is a *duo orbit* if for one (equivalently every) pair (a, b) in Δ and every finite D ⊇ S ∪ a there is a switch (b'; π) of a over D with (a, b') in Δ. For (a, b) in a duo orbit, cog(a, b) = sum over K ⊆ {1..m} of (−1)^{|K|} a^K. For a coefficient space E, Cog_E(Q) is the span of all λ · cog(a, b) with λ in E and (a, b) in a duo orbit. For m = 0 the only cog is the empty tuple.

Cog_E(Q) is invariant, and g · cog(a, b) = cog(ga, gb). For m ≥ 1, Cog_E(Q) ⊆ BLin_E(Q), by the argument of D4.

**Remark 6.3.** In the setting of YBK the O-duos form one duo orbit: D3, and S5 over the parameter set D minus a. In the setting of HEX the independent doublings form one duo orbit: HEX p. 7 and Section 6.1. So the cogs of the papers are cogs in the sense of Definition 6.2. There can be more duo orbits, for example with b_j < a_j.

**Lemma 6.4 (extraction).** Let Q be an orbit of m-tuples and Q' an orbit of m'-tuples. Let u be in Lin_E Q' for a coefficient space E. Let a be in Q, let D be a finite set that contains S, a and all atoms of u, and let (b; π) be a switch of a over D. Put P = (1 − π_m) ... (1 − π_1). Then P u = u(a) · cog(a, b) if Q' = Q, and P u = 0 if Q' ≠ Q and m' ≤ m.

*Proof. The proof computes P on one tuple c with entries in D.* Let P_k = (1 − π_k) ... (1 − π_1). Claim: P_k c = 0 if some a_j with j ≤ k is not an entry of c; otherwise P_k c is the sum over K ⊆ {1..k} of (−1)^{|K|} c^K, where c^K has b_j in place of a_j for j in K. Induction on k. If some a_j with j < k is not an entry of c, then P_{k−1} c = 0 and so P_k c = 0. Suppose a_1, ..., a_{k−1} are entries of c. The entries of c^K, for K ⊆ {1..k−1}, are elements of D or some b_j with j < k. If a_k is not an entry of c, then π_k fixes c^K by (sw1) and (sw3), and (1 − π_k) c^K = 0. If a_k is an entry of c, then π_k c^K = c^{K ∪ {k}}. This proves the claim. Now P c ≠ 0 only if all a_j are entries of c. Then m' ≥ m. If m' = m, then c = a, because both are increasing, and Q' = Q. So for Q' ≠ Q and m' ≤ m no tuple of u contributes. For Q' = Q only c = a contributes, and P a = cog(a, b). ∎

**Lemma 6.5 (minimality; abstract form of S6).** Every non-zero invariant subspace V of Lin_F Q contains Cog_F(Q). So Cog_F(Q) is zero or a simple module.

*Proof. The proof extracts a cog of each duo orbit from one vector of V.* Take a non-zero v in V and a with v(a) ≠ 0. Let D contain S and the atoms of v. Let Δ be a duo orbit. By invariance Δ contains a pair with first entry a. So there is a switch (b; π) of a over D with (a, b) in Δ. By Lemma 6.4 with Q' = Q, the vector P v = v(a) · cog(a, b) is in V. So V contains the cogs of all pairs of Δ. ∎

**Lemma 6.6 (balanced; abstract form of S16).** Let v be in Lin_F X_d and Q an orbit of m-tuples, m ≥ 1. If v|_Q' = 0 for every orbit Q' of (m−1)-tuples, then v|_Q is a balanced vector of Lin_{F^{I_d(Q)}} Q.

*Proof. The proof composes two projections.* Let (O, iota) be in I_d(Q) and delete position j of Q. Let δ be the increasing map that omits j. For a tuple c of length m − 1 in the orbit Q' = del_j(Q), the coefficient of c in del_j(v_{O,iota}) is the sum of v(a) over a in O with a o iota o δ = c. This is v_{O, iota o δ}(c), and (O, iota o δ) is in I_d(Q'). So it is a component of v|_Q'(c) = 0. ∎

**Lemma 6.7 (lifting; abstract form of S17).** Let W be an invariant subspace of Lin_F X_d. Let Q be an orbit of m-tuples, m ≤ d. Let λ be in E_Q(W) and (a, b) in a duo orbit of Q. Then there is w' in W with w'|_Q = λ · cog(a, b) and w'|_Q' = 0 for every orbit Q' ≠ Q of tuples of length at most m.

*Proof. The proof applies Lemma 6.4 to the local coefficients of a vector of W.* There is w in W with w|_Q(a) = λ: by definition λ = w_0|_Q(c) for some w_0 in W and c in Q, and an automorphism in G_S maps c to a. Let D contain S, a and the atoms of w. Let (b'; π) be a switch of a over D with (a, b') in the duo orbit of (a, b). Put w'' = P w, which is in W. The map v -> v|_Q' is linear and commutes with G_S, and the atoms of w|_Q' are atoms of w. So w''|_Q' = P(w|_Q'). By Lemma 6.4, w''|_Q = λ · cog(a, b') and w''|_Q' = 0 for the other orbits Q' of length at most m. Some g in G_S fixes a and maps b' to b. Put w' = g w''. ∎

**Remark 6.8.** Lemmas 6.5 and 6.7 do not use D3. They use this: the pair (a, b) lies in an orbit that contains a switch over every finite set. A proof of the main step for a new structure must therefore produce cogs of duo orbits. In YBK and HEX this is the "recognition" of Section 5.1.

**Proposition 6.9 (reconstruction; abstract form of S18, for several orbits).** Suppose BLin_F(Q) = Cog_F(Q) for every orbit Q of S-increasing tuples of length m with 1 ≤ m ≤ d. Then W = W^ for every invariant subspace W of Lin_F X_d.

*Proof. The proof is the induction of YBK Lemma F.3 over all orbits of tuples of length at most d.* By the basis argument of S7, the hypothesis gives BLin_E(Q) = Cog_E(Q) for every coefficient space E. For m = 0 the same holds trivially. List the orbits of tuples of length at most d as Q_1, ..., Q_t with non-increasing lengths. Let N_i be the set of v with v|_{Q_i'} = 0 for all i' ≥ i. Then N_1 = {0}, because the list starts with the orbits of d-tuples and v|_Q(b) = v(b) for these. And N_{t+1} is the whole space. Claim: W^ ∩ N_i ⊆ W for all i. For i = t + 1 this is the proposition, since W ⊆ W^ always.
Induction step. Let v be in W^ ∩ N_{i+1} and let m be the length of Q_i. By the definition of W^, v|_{Q_i} has coefficients in E = E_{Q_i}(W). For m ≥ 1, all orbits of (m−1)-tuples come after Q_i in the list. So v|_{Q_i} is balanced by Lemma 6.6. By hypothesis it is a sum of terms λ_r · cog(a^r, b^r) with λ_r in E and (a^r, b^r) in duo orbits. Lemma 6.7 gives w_r in W ∩ N_{i+1} with w_r|_{Q_i} = λ_r · cog(a^r, b^r). Let w be the sum of the w_r. Then v − w is in W^ ∩ N_i, which is contained in W. So v is in W. ∎

(H1) and (H2) are not hypotheses of Proposition 6.9. They are hidden in its hypothesis: a non-zero space Cog_F(Q) needs switches over every finite set, and BLin_F(Q) = Cog_F(Q) fails for (Q, E, <) in degree one, where the cogs are the differences a − b with a, b in one class of E.

**Theorem 6.10 (the conjecture is equivalent to the main step).** Let S be empty and d_0 ≥ 0. Suppose every orbit Q of tuples of length at most d_0 has a duo orbit. The following are equivalent.
(a) For every d ≤ d_0, every equivariant subspace W of Lin_F binom(A, d) satisfies W = W^.
(b) For every orbit Q of tuples of length m, 1 ≤ m ≤ d_0: BLin_F(Q) = Cog_F(Q).
(c) For every such Q, BLin_F(Q) has no invariant subspace other than 0 and itself.

*Proof. The proof applies (a) to the subspace Cog_F(Q).* (b) => (a) is Proposition 6.9. (b) <=> (c): Cog_F(Q) is non-zero, since a has coefficient 1 in cog(a, b). It lies in BLin_F(Q), and by Lemma 6.5 it lies in every non-zero invariant subspace of BLin_F(Q). (a) => (b): let Q have length m and put d = m, W = Cog_F(Q). Then E_Q(W) = F, and E_Q'(W) = 0 for every other orbit Q' of length m. For Q' of length less than m, every component of w|_Q' is a proper projection of the balanced vector w, or a projection of the zero part of w on another orbit. So E_Q'(W) = 0. Hence W^ is the set of vectors of Lin_F Q whose proper projections vanish. This is BLin_F(Q). By (a), Cog_F(Q) = BLin_F(Q). ∎

**Lemma 6.11 (existence of switches and duo orbits).**
(i) If a has a switch over every finite D, then Q has a duo orbit.
(ii) If A has no algebraicity and m = 1, then every a in Q has a switch over every finite D.
(iii) If A has no algebraicity and all relations of A have arity at most 2, then every a in Q has a switch over every finite D, for every m.
(iv) (CITED, HEX Section 6.1.) The same holds for the structures of HEX.
(v) (OPEN.) I do not know if (H1) gives switches for m ≥ 2 when some relation has arity at least 3.

*Proof. (i) is a pigeonhole argument; (ii) and (iii) choose the twins one at a time.*
(i) Let D_1 ⊆ D_2 ⊆ ... be finite sets with union A, all containing S and a. Choose a switch b^n over D_n. There are finitely many orbits of pairs. So one orbit Δ contains (a, b^n) for infinitely many n. Every finite D lies in such a D_n.
(ii) By (H1) some automorphism fixes D minus {a_1} and moves a_1.
(iii) Put C_0 = D. For j = 1, ..., m choose by (H1) an automorphism ρ_j that fixes C_{j−1} minus {a_j} and moves a_j. Put b_j = ρ_j(a_j) and C_j = C_{j−1} ∪ {b_j}. Let σ_j be the map on C_m minus {b_j} that maps a_j to b_j and fixes all other elements. Claim: σ_j is a partial isomorphism. Relations have arity at most 2. So it is enough to show that the pairs (a_j, y) and (b_j, y) have the same type for every y ≠ a_j, b_j in C_m. For y in C_{j−1} this holds by ρ_j. For y = b_k with k > j: ρ_k fixes a_j and b_j. So (a_j, b_k) has the type of (a_j, a_k), and (b_j, b_k) has the type of (b_j, a_k). And (a_j, a_k), (b_j, a_k) have the same type by ρ_j. By homogeneity σ_j extends to an automorphism π_j. ∎

**Corollary 6.12 (the conjecture for d ≤ 1).** Let A be as in the Setting with S empty. Suppose A has no algebraicity and is primitive on tuples up to length 1. Then W = W^ for every equivariant subspace W of Lin_F binom(A, d), for d = 0 and d = 1.

*Proof. The proof checks the hypothesis of Proposition 6.9 for m = 1.* Let Q be an orbit of elements. By Lemma 6.11 (ii) and (i), Q has a duo orbit. A pair (a, b) of a duo orbit has a ≠ b, and its cog is a − b. Let ~ be the equivalence relation on Q generated by all pairs of all duo orbits. It is invariant and it is not equality. By (H2) for m = 1 all elements of Q are equivalent. So every difference x − y with x, y in Q is a sum of terms ±cog along a path. The differences span BLin_F(Q), the set of vectors with sum zero. So BLin_F(Q) = Cog_F(Q). ∎

This shows the role of each hypothesis: (H1) gives the twins; (H2) gives the main step in degree one.
The corollary agrees with the rows with d = 1 of the table of experiments of the note: all tested instances of the structures that are primitive on elements are exact, and (Q, E, <) has instances that are not exact.

**Lemma 6.13 (the formal part of S14).** Let Q be an orbit of m-tuples, m ≥ 1. Suppose the conclusion of S12 holds for Q: for every invariant subspace U' of Lin_F Q and every vector v' outside U' there is a function f : Q -> F that is invariant under the stabiliser of S and of the atoms of v', zero on U' and non-zero on v'. Let U be an invariant subspace of BLin_F(Q) and v in BLin_F(Q). Let T be a finite set that contains S and the atoms of v. Suppose there are u in BLin_F(Q) with u − v in U and, for each tuple a of u, a tuple b(a) such that:
(i) all mixed tuples a^K lie in Q, and the alternating sum of the a^K lies in U;
(ii) if a, a' are tuples of u and K is a non-empty set of positions, and a, a' agree outside K, then a^K and a'^K lie in one G_T-orbit.
Then v is in U.

*Proof. The proof is the computation of HEX Section 5.* Suppose v is not in U. Take f from S12: f is G_T-invariant, zero on U, and f(v) ≠ 0. Then f(u) = f(v). By (ii) there are functions g_K with f(a^K) = g_K(proj of a to the positions outside K), for K ≠ ∅. By (i), f(a) = − sum over K ≠ ∅ of (−1)^{|K|} f(a^K). So f(u) is a combination of the numbers: sum over t of g_K(t) · (proj u)(t), where proj is the projection to the positions outside K. This projection is proper. So it is zero on the balanced vector u. Hence f(u) = 0. Contradiction. ∎

**Corollary 6.14 (length; abstract form of S19).** Suppose the hypothesis of Proposition 6.9 holds for d. Let O be an orbit of d-tuples such that some a in O has a switch over S ∪ a. Then the length of Lin_F O is 2^d.

*Proof. The upper bound counts dimensions of local coefficient spaces; the lower bound is the chain of YBK Section F.2.* Upper bound. For an invariant W ⊆ Lin_F O, the components (O', iota) of E_Q(W) with O' ≠ O are zero. By Proposition 6.9, W is determined by the spaces E_Q(W), and these grow with W. So each strict step of a chain raises the dimension of some E_Q(W). The number of pairs (O, iota) is the number of sets of positions, 2^d.
Lower bound. Let (b; π) be a switch of a. For a set J of positions let v_J be the sum over K ⊆ J of (−1)^{|K|} a^K. For a set J' of positions: proj_J'(v_J) = 0 if J is not contained in J' (pair K with K xor {j} for some j in J outside J'), and proj_J'(v_J) ≠ 0 if J ⊆ J' (the projections of the tuples a^K are distinct). List all sets of positions as J_1, J_2, ... with non-increasing size. Let W_n be the invariant subspace generated by v_{J_1}, ..., v_{J_n}. For r < n, J_r is not contained in J_n. So proj_{J_n} is zero on W_{n−1} and non-zero on v_{J_n}. Hence W_{n−1} ≠ W_n, and the chain has length 2^d. ∎

---

## 7. What I checked and what I did not check

- I read YBK completely. I checked Sections 7, 8 and Appendices E, F line by line, in the PDF where the text file was garbled. I read Sections 5, 6 and Appendices A to D without a detailed check; they are not used here.
- I read HEX completely and checked Sections 2 to 6 line by line. I did not check Section 7.2 (duality) in detail.
- I did not check results from other papers: EV Corollary 1.5 beyond its derivation from EV Theorem 2.8; the Ramsey property of K^<; that naming constants keeps the Ramsey property; the description C0 = Forb(F) of free amalgamation classes.
- Neither paper writes out the case of several orbits of S18. Proposition 6.9 does this.
- COMPUTED: the cog identity of the example in YBK Section 8.4 (p. 23), v' = (ah ≬ g'z) − (ae ≬ cz) − (cg ≬ dz) + (b'f ≬ dz) − (b'i ≬ g'z). Command: `python3 /tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/agents/a01/check_ybk_84.py`. Output: `identity holds : True`, `v balanced : True`. This confirms my reading of the sign convention of cogs. No other computation was done.
- OPEN, for the next steps: Lemma 6.11 (v); and the main step, Theorem 6.10 (b), for structures without free amalgamation. Section 4 lists what each known proof of the main step needs: (Y1) to (Y4), or (X1) to (X4).
