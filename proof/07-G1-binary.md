# 07. Gap G1 for binary structures: the centre method

This report belongs to the work on Conjecture 2.27 of `experiment.tex` (label `conj:ramsey`). It treats gap G1 of `proof/02-gaps.md`, Section 8, for structures whose relations have arity at most 2.

References.
- [N] is `experiment.tex`. I cite its statements by their labels, for example [N] `lem:slice-replacement`.
- [G] is `proof/02-gaps.md`. [E1] is `proof/03-example-G1.md`. [E2] is `proof/03-example-G2.md`. [R] is `proof/04-refutation-nonfree.md`. [R5] is `proof/05-refutation-ramsey.md`.
- [GSR] is the "generalised slice replacement", stated in Section 2.1. It is Theorem 3.1 (case (B)) of `proof/06-least-supports.md`, checked in `proof/06-least-supports-check.md`.
- `proof/07-G1-binary-check.md` checks this report. It finds no false statement, two items that need a repair, and one OPEN item that it closes. This version contains these repairs.

**Status marks.** PROVED: this report gives a complete argument. CITED: the statement is at the place given. COMPUTED: the command and the output are in Section 7. OPEN: not known to me.

---

## 0. Result

**Main idea.** Choose the merge point first. Fix a position i and a point w that has the type of the i-th entries over S. Call w the *centre*. Then move the atoms, one at a time, until every atom y at a position j ≠ i has the type tp(a_j, a_i) to w. Then w merges all atoms at position i. A move of y may change the type tp(y, w). If the age is determined by triples, a move of y to a new type ρ is possible if and only if some triangles with vertices y', w and a point of S or a partner of y are in the age. The types between atoms that are not partners never enter. So the consistency problem of gap G1 becomes a reconfiguration problem for a binary constraint problem on the graph of partners (Section 2).

**Results.**

1. **Theorem 2.6 (centre criterion; PROVED, uses [GSR]).** Let A be binary, with no algebraicity, determined by triples, and with (PR): every stabiliser G_X of a finite set is primitive on each of its orbits of points. If the age of A is *centre-reconfigurable* (Definition 2.4), then BLin_F(Q) = Cog_F(Q) for every finite S, every m >= 1, every S-orbit Q and every field F.
2. **Theorem 2.9 (the same without [GSR]; PROVED).** The same conclusion holds if the age is *twin-centre-reconfigurable* (Definition 2.4) and every two points of an orbit of G_X are joined by a chain of twin pairs over X. The proof uses only [N] `lem:slice-replacement`, `lem:unique-positions` and `lem:merging`. All applications below satisfy these hypotheses. So no result of this report depends on [GSR].
3. **Lemma 2.10 (free superpositions; PROVED).** If two classes are twin-centre-reconfigurable, then their free superposition is twin-centre-reconfigurable. This is aim 1 of the task, for the property "twin-centre-reconfigurable".
4. **Lemma 3.1 (a reconfiguration lemma; PROVED).** Integer solutions of a system of difference constraints with only positive cycles, bounds, and lower bounds on sums of two variables are connected by steps of size 1 in one variable.
5. **Components (Section 3; PROVED).** The following classes are twin-centre-reconfigurable at every position: linear orders; partial orders; partial orders with a linear extension; graphs; unary predicates; metric spaces with the distances 1, ..., δ, for every δ >= 2 (Proposition 3.3); the metric spaces of M_3^c (Proposition 3.4); every class with neutral colours in the sense of [E1], Remark 3.11 (Proposition 3.5). The metric spaces with δ >= 5 and those of M_3^c have no neutral colours ([E1], Section 3.7; [R5], Section 3.3). So the condition of Theorem 2.9 is strictly weaker than the condition of [E1], Remark 3.11.
6. **Structures covered for all d and every field (Theorem 4.1; PROVED).** The main step holds, and so W = Ŵ for every d and every equivariant subspace W, for:
   - M_5 and, more generally, U_δ (the generic ordered metric space with the distances 1, ..., δ) for every δ >= 2;
   - M_3^c;
   - PL, PG, 2P, GL, L3 of [R5];
   - every structure of [E1], Remark 3.11;
   - T1[c], T2, T3 of [G] (new proofs).
   Each of them has least supports at all lengths (Lemma 4.2). The proofs do not use the Ramsey property.
7. **The counterexample A_2 (Section 5; PROVED).** A_2 is binary, has no algebraicity and has (PR) for every finite set. So it has least supports at all lengths (Proposition 5.1; this is new). The main step fails for A_2 at m = 2. The reason is a *merging inconsistency*: the function φ_T of [R] does not change under any move, it is 0 on every vector that one point can merge, and it is −1 on the hexagon of [R], Proposition 8.3 (Proposition 5.3). The age of A_2 is not determined by triples (Proposition 5.2). In A_2 the possibility of a move depends on the type between two partners of y that are not partners of each other. This type is not controlled. Under (D3) this cannot happen.
8. **The tool [GSR].** I read its proof against [E2], Section 2. I found no problem (Section 6). A_2 satisfies all its hypotheses, and its conclusion agrees with the invariant φ_T.
9. **OPEN.** A necessary and sufficient condition. In particular: is every binary structure with a linear order, no algebraicity, (PR) and an age determined by triples centre-reconfigurable? I know no counterexample. Section 8 lists further open points.

**Computations (Section 7).** A simulation of the centre method on random configurations (7 classes of components, 14 structures, 800 random instances for each structure) finds no failure. Four control runs with a wrong order of the steps get stuck in 17 to 23 percent of the instances, so the test is not empty. Two exact tests of the crate with d = 3 (M_5 and M_3^c) are in Section 7.2.

---

## 1. Setting and notation

**Setting.** A is a countable homogeneous structure with finitely many relations. Every relation has arity 1 or 2. One relation is a linear order <. G = Aut(A), and G_X is the set of the elements of G that fix every point of X. K is the age of A. The field F is arbitrary.

- The *type* tp(x, y) of a pair of distinct points is the isomorphism type of the structure on (x, y), with x and y marked ([N] `defn:pair-types` (2)). It contains the 1-types of x and y. The type tp(x/X) of a point over a finite set is the isomorphism type of the structure on X ∪ {x} over X. Since A is binary, tp(x/X) = tp(x'/X) if and only if x and x' have the same 1-type and tp(x, b) = tp(x', b) for every b in X ([N] `lem:binary`).
- (H1): A has no algebraicity. By [N] `thm:no-algebraicity-strong-amalgamation`, this holds if and only if K has strong amalgamation.
- (D3): A is determined by triples ([N] `defn:pair-types` (4)).
- (PR): for every finite set X, the group G_X is primitive on each of its orbits of points.
- (TC): for every finite set X, every two points of one orbit of G_X are joined by a chain of twin pairs over X. A *chain of twin pairs over X* from x to x' is a sequence x = x_0, ..., x_n = x' such that (x_(k-1), x_k) or (x_k, x_(k-1)) is a twin pair over X for every k ([N] `defn:twin-pair`).
- MS(S, m): BLin_F(Q) = Cog_F(Q) for every S-orbit Q of length m ([N] `conv:parameters`, `defn:balanced`, `defn:duo-orbit`).

**An orbit and its data.** Let Q be an S-orbit of length m >= 2, and let a be in Q. Write τ_jk = tp(a_j, a_k) for j ≠ k. Let Σ_Q be the structure of A on S ∪ {a_1, ..., a_m}, with a_j renamed j. These data do not depend on a, since G_S acts on Q.

**Vectors.** Let u be in BLin_F(Q). The atoms, positions, slices and partners are those of [N] `defn:slice`. X(u) is the set of the atoms of u. We say that u has *unique positions* if every atom has exactly one position; then pos(y) is this position, and P(y) is the set of the partners of y. Two partners y, p satisfy pos(y) ≠ pos(p) and tp(y, p) = τ_(pos(y), pos(p)). An atom y at position j satisfies tp(y/S) = tp(a_j/S).

---

## 2. The centre method

### 2.1 Moves and merging with [GSR]

**[GSR] (the tool of the task; not proved here).** Let A be binary with (H1). Let S be finite, z a point outside S, P a finite set with z not in P, and w in Cog_F(Θ_z) with atoms in P, where Θ_z is the (S ∪ {z})-orbit of [N] `defn:slice` (3). Suppose that G_(S ∪ P) is primitive on the G_(S ∪ P)-orbit of z. Then I_z(w) − I_z'(w) is in Cog_F(Q) for every z' with tp(z'/S ∪ P) = tp(z/S ∪ P).

**Definition 2.0 (move, mergeable).** Let u be in BLin_F(Q) with unique positions.
1. A *move* replaces an atom y by a point y' outside S ∪ X(u) with tp(y'/S ∪ P(y)) = tp(y/S ∪ P(y)). The result is u' = u − I_y(w_y) + I_y'(w_y), where w_y is the slice of u at (pos(y), y).
2. u is *mergeable at position i* if there is a point z* with tp(z*/S ∪ P(z)) = tp(z/S ∪ P(z)) for every atom z of u at position i.

**Lemma 2.1 (a move; PROVED with [GSR]).** Let A be binary with (H1) and (PR). Assume MS(S ∪ {z}, m − 1) for every z outside S. Let u and u' be as in Definition 2.0 (1). Then u' is in BLin_F(Q), u − u' is in Cog_F(Q), u' has unique positions, X(u') = (X(u) \ {y}) ∪ {y'}, pos(y') = pos(y), and two atoms of u' are partners if and only if the corresponding atoms of u are partners (with y' in place of y).

*Proof. We apply [GSR] to the slice.* Let j = pos(y). By [N] `lem:slice` (1) and (3), w_y is a balanced vector of Lin_F(Θ_y), and Θ_y is an (S ∪ {y})-orbit of length m − 1. By MS(S ∪ {y}, m − 1), w_y is in Cog_F(Θ_y). Its atoms are the points of P(y), and y is not in P(y) ([N] `lem:slice` (2)). By (PR) for X = S ∪ P(y), the hypotheses of [GSR] hold for z = y, P = P(y) and z' = y'. So I_y(w_y) − I_y'(w_y) = u − u' is in Cog_F(Q). For a tuple t of w_y, the map that fixes S and the entries of t and sends y to y' is an isomorphism, by the choice of y'. It extends to an element of G_S, and it maps I_y(t) to I_y'(t). So I_y'(t) is in Q. Cogs are balanced ([N] `lem:cogs`), so u' is balanced. The point y has only the position j. So the tuples of u that contain y are exactly the tuples I_y(t), and u' has the same tuples with y' in place of y. No tuple cancels, since y' is not an atom of u. This gives the other claims. ∎

**Lemma 2.2 (unique positions; PROVED with [GSR]).** Under the hypotheses of Lemma 2.1, every v in BLin_F(Q) differs by an element of Cog_F(Q) from a vector of BLin_F(Q) with unique positions.

*Proof. This is the proof of [N] `lem:unique-positions`, with [GSR] in place of `lem:slice-replacement`.* Let x be an atom with two positions, let i be one of them, and let P be the set of the partners of x at position i. Let D = S ∪ X(v). By (H1), the orbit of x under G_(D \ {x}) is infinite. Choose x' in it, outside D. Then tp(x'/S ∪ P) = tp(x/S ∪ P), since x is not in S ∪ P. As in the proof of Lemma 2.1, replacing x by x' at position i changes v by an element of Cog_F(Q), and the number μ of [N] `lem:unique-positions` drops by 1. ∎

**Lemma 2.3 (merging; PROVED with [GSR]).** Under the hypotheses of Lemma 2.1, every vector u in BLin_F(Q) with unique positions that is mergeable at some position i is in Cog_F(Q).

*Proof. This is the proof of [N] `lem:merging`.* Let z_1, ..., z_n be the atoms at position i, w_l the slice at (i, z_l), and z* as in Definition 2.0 (2). As in Lemma 2.1, every vector I_(z_l)(w_l) − I_(z*)(w_l) is in Cog_F(Q), and every tuple I_(z*)(t) with t in the support of w_l is in Q. Every tuple of u has some z_l at position i, so u = Σ_l I_(z_l)(w_l). Hence u_* = I_(z*)(w_1 + ... + w_n) = u − Σ_l (I_(z_l)(w_l) − I_(z*)(w_l)) is balanced. All tuples of u_* have z* at position i. So u_*(I_(z*)(t)) = (u_*)_(δ_i)(t) = 0 for every t, and u_* = 0. ∎

**Theorem 2.3' (the game; PROVED with [GSR]).** Let A be binary with (H1) and (PR). Let m >= 2 and assume MS(S' , m − 1) for every finite S'. If for every v in BLin_F(Q) with unique positions some finite sequence of moves leads to a vector that is mergeable at some position, then MS(S, m) holds.

*Proof.* Lemmas 2.2, 2.1 and 2.3. ∎

### 2.2 The centre and the constraint problem

**Definition 2.4 (instances, assignments, reconfigurability).** Let L be a binary language and C a class of finite L-structures, closed under isomorphism and substructures, such that a finite L-structure is in C if all its substructures with at most three points are in C. (So C has (D3) by definition.)

1. A *twin type* of C is a type τ of pairs (u, v) in C, with the same 1-type at u and v, such that for every type ρ of pairs (c, u) in C the structure on three points c, u, v with tp(c, u) = tp(c, v) = ρ and tp(u, v) = τ is in C.
2. An *instance* is a triple (Σ, i, H). Here Σ is in C, its universe is S ⊔ {1, ..., m} with S finite and m >= 2, i is in {1, ..., m}, and H is a finite graph on a set X with a map pos from X to {1, ..., m} such that adjacent vertices have different values of pos. Let w be a new symbol. For x in X, a *value* of x is a type ρ of pairs (x, w) in C whose 1-types are the 1-types of pos(x) and of i in Σ. An *assignment* h gives every x in X a value.
3. The assignment h is *locally consistent* if:
   - (U) for every x in X and every s in S, the structure on the three points x, s, w with tp(x, s) = tp_Σ(pos(x), s), tp(s, w) = tp_Σ(s, i) and tp(x, w) = h(x) is in C;
   - (E) for every edge {x, p} of H, the structure on x, p, w with tp(x, p) = tp_Σ(pos(x), pos(p)), tp(x, w) = h(x) and tp(p, w) = h(p) is in C.
4. The *target* of x with pos(x) ≠ i is t(x) = tp_Σ(pos(x), i).
5. C is *centre-reconfigurable at position i for Σ* if for every graph H as in (2) and every locally consistent assignment h there are locally consistent assignments h = h_0, h_1, ..., h_N such that h_k and h_(k-1) differ at exactly one vertex, and h_N(x) = t(x) for every x with pos(x) ≠ i. Such a sequence is a *path to the target*.
6. C is *twin-centre-reconfigurable at position i for Σ* if moreover the path can be chosen such that:
   - (i) (twin steps) if h_k differs from h_(k-1) at x, with h_(k-1)(x) = ρ and h_k(x) = ρ', then there is a twin type τ_0 such that the structure on three points x, x', w with tp(x, w) = ρ, tp(x', w) = ρ' and tp(x, x') = τ_0 is in C;
   - (ii) (twin end) h_N(x) is a twin type for every x with pos(x) = i.
7. We omit "at position i for Σ" if the property holds for every Σ and every i.

In (U) and (E), x, s, w (or x, p, w) are three distinct points, and the three types determine the structure, since L is binary.

**Remark.** The definition speaks only about C. The graph H is any graph, not only a graph of partners. This makes the property stronger, and the proofs of Section 3 work for every graph.

**Lemma 2.5 (realisation; PROVED).** Let A satisfy the setting, (H1) and (D3). Let u be in BLin_F(Q) with unique positions, and let i be a position. Let w be a point outside S ∪ X(u) with tp(w/S) = tp(a_i/S) (a *centre*). Let H_u be the graph of partners of u, with the map pos, and let h_w(y) = tp(y, w).
1. h_w is a locally consistent assignment of the instance (Σ_Q, i, H_u).
2. Let h' differ from h_w only at the atom y, and let h' be locally consistent. Then there is a point y' outside S ∪ X(u) ∪ {w} with tp(y'/S ∪ P(y)) = tp(y/S ∪ P(y)) and tp(y', w) = h'(y). So the move of y to y' exists, w is a centre for the new vector, and the new function h_w is h' (with y' in place of y).
3. In (2), let τ_0 be a twin type of K such that the structure on y, y', w with tp(y, w) = h_w(y), tp(y', w) = h'(y) and tp(y, y') = τ_0 is in K. Then y' can be chosen with tp(y, y') = τ_0 in addition.
4. If h_w(y) = t(y) for every atom y with pos(y) ≠ i, then u is mergeable at position i, with z* = w.

*Proof. The proof checks substructures with at most three points.*
(1) The structures in (U) and (E) are isomorphic to the substructures {y, s, w} and {y, p, w} of A.
(2) Let B = S ∪ P(y) ∪ {w}, and let Y be the structure on B ∪ {∗} that induces A on B, with tp(∗, b) = tp(y, b) for b in S ∪ P(y) and tp(∗, w) = h'(y). We check that every substructure Z of Y with at most three points is in K. If ∗ is not in Z, then Z is a substructure of A. The structures {∗}, {∗, b} and {∗, b, b'} with b, b' in S ∪ P(y) are isomorphic to {y}, {y, b} and {y, b, b'}. The structure {∗, w} has the type h'(y), which is a type of pairs in K. The structure {∗, s, w} with s in S is in K by (U) for h'. The structure {∗, p, w} with p in P(y) is in K by (E) for h', since h'(p) = tp(p, w). By (D3), Y is in K. By [N] `lem:extension` (2), some embedding of Y into A fixes B and maps ∗ to a point y' outside S ∪ X(u) ∪ {w}.
(3) Add y to B and the condition tp(y, ∗) = τ_0. The new substructures are {∗, y}, of type τ_0; {∗, y, b} with b in S ∪ P(y), in which b has the same type to y and to ∗, so it is in K since τ_0 is a twin type; and {∗, y, w}, which is in K by hypothesis. The rest is as in (2).
(4) Let z be an atom at position i and p a partner of z, at a position j ≠ i. Then tp(p, w) = t(p) = τ_ji = tp(p, z). Also tp(w/S) = tp(a_i/S) = tp(z/S). Since A is binary, tp(w/S ∪ P(z)) = tp(z/S ∪ P(z)). ∎

**Theorem 2.6 (centre criterion; PROVED with [GSR]).** Let A satisfy the setting, (H1), (D3) and (PR). Suppose that for every finite S, every m >= 2 and every S-orbit Q of length m, the age K is centre-reconfigurable at some position i for Σ_Q. Then MS(S, m) holds for every finite S and every m >= 1.

*Proof. The proof is an induction on m, for all finite sets S at the same time.* For m = 1, let R be an S-orbit of points. By [N] `lem:switches-exist`, R has a duo orbit Δ. The smallest equivalence relation on R that contains Δ is G_S-invariant, and it is not equality. By (PR) it is R × R. So every difference x − y of points of R is a sum of cogs and negatives of cogs (as in [N] `lem:degree-one`). These differences span BLin_F(R) ([N] `eg:balanced` (1)).
Let m >= 2, and assume MS(S', m − 1) for every finite S'. Let v be in BLin_F(Q). By Lemma 2.2 we may assume that v has unique positions. Let i be a position as in the hypothesis. By (H1), the G_S-orbit of a_i is infinite, so there is a centre w. By Lemma 2.5 (1), h_w is locally consistent. Take a path to the target from h_w. By Lemma 2.5 (2), each step of the path is realised by a move, and after the step the function h_w is the next assignment of the path. By Lemma 2.1 each move changes the vector by an element of Cog_F(Q). At the end, the vector is mergeable at position i (Lemma 2.5 (4)), and Lemma 2.3 shows that it is in Cog_F(Q). So v is in Cog_F(Q). ∎

### 2.3 The same without [GSR]

**Lemma 2.7 (twin types give twin pairs; PROVED).** Let A satisfy the setting, (H1) and (D3). Let X be finite, let z, z' be points outside X with tp(z/X) = tp(z'/X), and suppose that tp(z, z') is a twin type of K. Then (z, z') is a twin pair over X.

*Proof. This is the argument of [N] `lem:permutation-facts` (4).* Let D be a finite set with X ∪ {z} ⊆ D. Let Y be the structure on D ∪ {∗} that induces A on D, with tp(∗, c) = tp(z, c) for c in D \ {z} and tp(z, ∗) = tp(z, z'). Every substructure of Y with at most three points is in K: without ∗ it is in A; with ∗ and without z it is isomorphic to a substructure of A (send ∗ to z); {z, ∗} has the type tp(z, z'); {c, z, ∗} with c in D \ {z} is in K, since c has the same type to z and to ∗ and tp(z, z') is a twin type. By (D3) and [N] `lem:extension` (1), some embedding of Y fixes D. Let z'' be the image of ∗. The map that fixes D \ {z} and sends z to z'' preserves the types of pairs, so it extends to some π in G with π(z) = z'' ≠ z. The map that fixes X ∪ {z} and sends z' to z'' preserves the types of pairs: tp(z'', x) = tp(z, x) = tp(z', x) for x in X, and tp(z, z'') = tp(z, z'). So (z, z'') lies in the G_X-orbit of (z, z'). By [N] `defn:twin-pair`, (z, z') is a twin pair over X. ∎

**Lemma 2.8 (chains; PROVED).** Let X be finite and R an orbit of G_X on points such that every two points of R are joined by a chain of twin pairs over X. Then:
1. BLin_F(R) = Cog_F(R), with respect to G_X;
2. G_X is primitive on R.

*Proof.* (1) For a twin pair (x, x') over X, the vector x − x' is its cog. So x − y is a sum of cogs and negatives of cogs for all x, y in R. These differences span BLin_F(R).
(2) Let ~ be a G_X-invariant equivalence relation on R that is not equality. Let a ~ b with a ≠ b. Let (z, z') be a twin pair over X, in the duo orbit Δ. Choose g in G_X with g(z) = a. Then (a, g(z')) is in Δ. By [N] `defn:duo-orbit` there is a switch b'' of a over X ∪ {a, b}, given by some π, with (a, b'') in Δ. The automorphism π fixes X and b, and π(a) = b''. So b'' = π(a) ~ π(b) = b ~ a. Some element of G_X maps (a, b'') to (z, z'), so z ~ z'. With the chains, R is one class. ∎

**Theorem 2.9 (centre criterion without [GSR]; PROVED).** Let A satisfy the setting, (H1), (D3) and (TC). Suppose that for every finite S, every m >= 2 and every S-orbit Q of length m, the age K is twin-centre-reconfigurable at some position i for Σ_Q. Then MS(S, m) holds for every finite S and every m >= 1. Moreover A has (PR).

*Proof. This is the proof of Theorem 2.6 with the lemmas of [N].* (PR) is Lemma 2.8 (2). By (D3) and [N] `lem:twin-extension` (3), A has twin extensions. The case m = 1 is Lemma 2.8 (1). Let m >= 2, assume MS(S', m − 1) for all S', and let v be in BLin_F(Q). By [N] `lem:unique-positions`, we may assume unique positions. Choose a centre w and a path to the target with twin steps and twin end. For a step at the atom y, choose y' as in Lemma 2.5 (3). Then tp(y/S) = tp(y'/S) and tp(y, y') = τ_0 is a twin type. By Lemma 2.7, (y, y') is a twin pair over S. Also y' is not in S ∪ P(y) ∪ {y}, and (y', b) has the type of (y, b) for b in S ∪ P(y). So [N] `lem:slice-replacement` applies, and the vector changes by an element of Cog_F(Q). As in Lemma 2.1, the new vector has unique positions, and the partners are renamed. At the end, every atom y with pos(y) ≠ i satisfies tp(y, w) = t(y). Let z be an atom at position i. Then tp(z/S) = tp(w/S), and tp(z, w) is a twin type by (ii). By Lemma 2.7, (z, w) is a twin pair over S. Condition (i) of [N] `lem:merging` holds by Lemma 2.5 (4), and w is not in S and not an atom. By [N] `lem:merging`, the vector is in Cog_F(Q). ∎

### 2.4 Free superpositions

Let L_1 and L_2 be disjoint binary languages and C_1, C_2 classes as in Definition 2.4. The *free superposition* C_1 ∧ C_2 is the class of the finite (L_1 ∪ L_2)-structures Y with Y|L_1 in C_1 and Y|L_2 in C_2. A type of pairs of C_1 ∧ C_2 is a pair (ρ_1, ρ_2) of types of pairs of C_1 and C_2.

**Lemma 2.10 (superpositions; PROVED).**
1. C_1 ∧ C_2 is closed under isomorphism and substructures and has (D3). If C_1 and C_2 have strong amalgamation, then C_1 ∧ C_2 has strong amalgamation.
2. If τ_1 and τ_2 are twin types of C_1 and C_2, then (τ_1, τ_2) is a twin type of C_1 ∧ C_2.
3. Let (Σ, i) be given for C_1 ∧ C_2. Suppose that C_l is centre-reconfigurable at position i for Σ|L_l, for l = 1, 2. Then C_1 ∧ C_2 is centre-reconfigurable at position i for Σ. The same holds for "twin-centre-reconfigurable", if every 1-type of C_1 and of C_2 has a twin type.

*Proof.* (1) A structure is in C_1 ∧ C_2 if and only if its two reducts are. A substructure with at most three points has the reducts of the substructure. For strong amalgamation, take strong amalgams of the reducts; since the classes are closed under substructures, we may take both on the same set B_1 ∪ B_2 (the union over the common part).
(2) A three-point structure is in C_1 ∧ C_2 if and only if its reducts are.
(3) A value of a vertex is a pair (h_1(x), h_2(x)), and an assignment is locally consistent if and only if both components are locally consistent (by (2) of this proof, applied to the structures in (U) and (E)). First follow a path of C_1 in the first component, with the second component fixed. Then follow a path of C_2 in the second component, with the first component fixed. Each step is locally consistent. For twin steps: if the step changes the first component with the twin type τ_(0,1), let τ_(0,2) be a twin type of C_2 for the 1-type of the vertex. In the structure x, x', w, the point w has the same C_2-type to x and to x'. So the C_2-reduct is in C_2, since τ_(0,2) is a twin type. By (2), (τ_(0,1), τ_(0,2)) is a twin type. The twin end holds in each component, so it holds by (2). ∎

**Remark.** In all classes of Section 3 every 1-type has a twin type: the classes there have no unary relations, except the class of unary predicates, where the only type of pairs with equal 1-types is a twin type.

---

## 3. Reconfiguration lemmas and the components

### 3.1 A lemma on integer constraints

**Lemma 3.1 (unit steps; PROVED).** Let V be a finite set of integer variables. Let Φ be a set of constraints of three kinds:
- (b) bounds l_a <= x_a <= u_a;
- (d) difference constraints x_b − x_a <= c, with an integer c;
- (s) lower sum constraints x_a + x_b >= c, with an integer c.

Suppose that every cyclic sequence of difference constraints x_(a_2) − x_(a_1) <= c_1, x_(a_3) − x_(a_2) <= c_2, ..., x_(a_1) − x_(a_r) <= c_r of Φ satisfies c_1 + ... + c_r > 0. Let h and t be integer solutions of Φ. Then there are solutions h = x^0, x^1, ..., x^N = t such that x^k and x^(k-1) differ by 1 in exactly one variable. If Φ has no constraint of kind (s), the same holds with the constraints x_a + x_b <= c in place of (s).

*Proof. The path goes from h up to the maximum g of h and t, and then down to t.* Let g_a = max(h_a, t_a). Then g is a solution: it satisfies (b); for (d), if g_b = h_b then g_b − g_a <= h_b − h_a <= c, and in the same way if g_b = t_b; and g satisfies (s), since g >= h.
*Ascent.* Let x be a solution with h <= x <= g and x ≠ g. Let A be the set of the variables a with x_a < g_a. We claim that x + e_a is a solution for some a in A. Suppose not. Let a be in A. The vector x + e_a satisfies (b), since x_a + 1 <= g_a <= u_a, and it satisfies (s) and every constraint x_b − x_a <= c. So it violates some constraint x_a − x_b <= c, and this constraint is tight at x: x_a − x_b = c. Then x_b = x_a − c < g_a − c <= g_b. So b is in A. Hence every element of A has a successor in A along a tight constraint. Since A is finite, there is a cycle a_1, ..., a_r with x_(a_k) − x_(a_(k+1)) = c_k (indices modulo r). The sum of these equations gives c_1 + ... + c_r = 0. This contradicts the hypothesis. So we can go from h to g by steps +e_a.
*Descent.* Let x be a solution with t <= x <= g and x ≠ t. Let A be the set of the variables a with x_a > t_a. If x − e_a violates a constraint, then (b) is not violated, since x_a − 1 >= t_a >= l_a; (s) is not violated, since x − e_a >= t; so a constraint x_b − x_a <= c is tight at x. Then x_b = x_a + c > t_a + c >= t_b, and b is in A. As before, a cycle of tight constraints contradicts the hypothesis. So we can go from g to t by steps −e_a.
For the last sentence, use the minimum of h and t in place of the maximum, first the descent and then the ascent; the constraints x_a + x_b <= c hold since all vectors on the path are at most h or at most t. ∎

### 3.2 Classes given by difference constraints

In this section the centre CSP of a class is encoded by integer variables. In each case I check that "locally consistent" (Definition 2.4) means "a solution of a system of constraints as in Lemma 3.1", and that a step of size 1 in one variable is a twin step.

**Proposition 3.2 (PROVED).** The following classes are twin-centre-reconfigurable (at every position, for every Σ), and every type of pairs with equal 1-types is a twin type:
- (O) linear orders;
- (P) strict partial orders;
- (E) structures (L, ⊏) where ⊏ is a strict partial order and L is a linear order that contains ⊏;
- (Gr) graphs (one symmetric irreflexive relation, no condition);
- (Un) sets with unary predicates, with a condition on single points (for example "every point is in exactly one predicate").

*Proof.* All five classes are defined by conditions on at most three points.

*Twin types.* (O): if c is below u and v (or above both), then {c, u, v} is linearly ordered for both orders of u, v. (P): if c is below both u and v, or above both, or incomparable to both, then every relation between u and v gives a partial order (if u ⊏ v and v ⊏ c then u ⊏ c holds, since c has the same relation to u and v; the other chains are similar). (E): the conjunction of (O) and (P), and ⊏ ⊆ L holds on {c, u}, {c, v} and {u, v}. (Gr): every graph on three points is allowed. (Un): the three-point structure has no binary relation, and its 1-types are allowed.

*Encoding.* Let (Σ, i, H) be an instance. For a vertex x, write j = pos(x).
- (O): ℓ_x = 0 if x < w and ℓ_x = 1 if w < x.
- (P): π_x = −1 if x ⊏ w, π_x = 0 if x and w are incomparable, π_x = 1 if w ⊏ x.
- (E): the pair (ℓ_x, π_x) (with L in place of <). The four values are (0, −1), (0, 0), (1, 0), (1, 1), that is, 0 <= ℓ_x − π_x <= 1.
- (Gr): no variable is needed; every assignment is locally consistent, since every graph on three points is allowed.
- (Un): every vertex has exactly one value.

*Local consistency.* Let {x, p} be an edge, with x < p (for (O)) or x <_L p (for (E)).
- (O): {x, p, w} is linearly ordered if and only if not (p < w < x), that is, ℓ_x <= ℓ_p.
- (P): if x ⊏ p, the structure is a partial order if and only if π_x <= π_p. Indeed, p ⊏ w forces x ⊏ w; w ⊏ x forces w ⊏ p; p ⊏ w ⊏ x is impossible; and the six pairs (π_x, π_p) with π_x <= π_p give partial orders. If x and p are incomparable, the structure is a partial order if and only if |π_x − π_p| <= 1: the only forbidden chains are x ⊏ w ⊏ p and p ⊏ w ⊏ x.
- (E): the structure is in the class if and only if its L-part is linear, its ⊏-part is a partial order, and ⊏ ⊆ L. The last condition holds for the three pairs by the choice of the values. So the conditions are those of (O) for L and of (P) for ⊏. (The case p ⊏ x does not occur, since x <_L p.)
- The conditions (U) are the same conditions with a point s of S in place of p, and s has a fixed value. So they are bounds.

So local consistency is a system of constraints of kinds (b) and (d), with c = 0 for the constraints ℓ_x − ℓ_p <= 0 (x below p) and π_x − π_p <= 0 (x ⊏ p), c = 1 for |π_x − π_p| <= 1, and, in (E), the constraints π_x − ℓ_x <= 0 and ℓ_x − π_x <= 1 inside one vertex. All constraints have c >= 0. So a cyclic sequence with total weight at most 0 has total weight 0, and it uses only constraints with c = 0. Follow such a cycle as a sequence of variables, where x_(a_(k+1)) <= x_(a_k) is the constraint. From ℓ_p the cycle goes to ℓ_x with x strictly below p in the order, or (in (E)) to π_p. From π_p it goes to π_x with x ⊏ p, so x is strictly below p in the order. So the cycle cannot return from a variable π to a variable ℓ, and along variables of one kind the vertices strictly decrease in the order. So there is no such cycle, and the hypothesis of Lemma 3.1 holds.

*Target.* For pos(x) ≠ i let t(x) be the target. For pos(x) = i let t(x) = h(x). Then t is locally consistent. The conditions (U) and the conditions (E) between vertices at positions other than i hold, since the three points are a copy of a substructure of Σ. Let {x, p} be an edge with pos(p) = i and pos(x) = j ≠ i. Then x has the type tp_Σ(j, i) both to p and to w. In each of the classes this three-point structure is allowed for every type between p and w, by the argument for twin types (with c = x). The conditions at p are those of h.

*Path.* By Lemma 3.1 (applied to the whole system, which has only kinds (b) and (d)), there is a path from h to t with steps of size 1 in one variable. In (Gr), change the value of every vertex at a position other than i directly to its target; every assignment is locally consistent. In (Un) there is nothing to do.

*Twin steps.* (O): if ℓ_x changes from 0 to 1, take τ_0 = "x < x'"; then x < w < x' is a linear order. From 1 to 0, take "x' < x". (P): π_x changes by 1; take τ_0 = "x and x' are incomparable"; then the structure x, x', w satisfies |π_x − π_(x')| <= 1, so it is a partial order (by the computation above for incomparable points). (E): if ℓ_x changes, then π_x = 0 before and after; take τ_0 = (x <_L x', incomparable) for 0 to 1 and (x' <_L x, incomparable) for 1 to 0; then x <_L w <_L x' (or the reverse), and all three points are pairwise incomparable. If π_x changes, ℓ_x is fixed; take τ_0 = (x <_L x', incomparable); the L-part is linear since x and x' lie on the same side of w, and the ⊏-part is a partial order as in (P). (Gr): any τ_0. *Twin end:* every type of pairs with equal 1-types is a twin type. ∎

**Remark (triangle-free graphs).** The class of triangle-free graphs is also twin-centre-reconfigurable: "no edge" is a value that is compatible with every value of a partner. First change every value to "no edge", then every value at a position other than i to its target, and keep "no edge" at position i. The twin type is "no edge". This gives a new proof of the main step for the generic ordered triangle-free graph, which YBK already cover. I do not use it below.

### 3.3 Metric spaces with the distances 1, ..., δ

Let δ >= 2, and let M_δ be the class of the finite metric spaces with distances in {1, ..., δ} (relations D_1, ..., D_δ, as in [N] `defn:metric`, without the order). It has (D3) and strong amalgamation: the proof of [N] `lem:metric-facts` (1) works with 4 replaced by δ (shortest paths through the common part, capped at δ).

**Proposition 3.3 (PROVED).** M_δ is twin-centre-reconfigurable. The distances 1 and 2 are twin types.

*Proof.* A type of pairs is a distance. The distance e is a twin type if and only if (e, r, r) is metric for every r >= 1, that is, e <= 2.
*Encoding.* For a vertex x let r_x = h(x), the distance from x to w. For an edge {x, p} let q = d_Σ(pos(x), pos(p)). Condition (E) says that (r_x, r_p, q) is metric: r_x − r_p <= q, r_p − r_x <= q and r_x + r_p >= q. Condition (U) for s says that (r_x, d_Σ(i, s), d_Σ(pos(x), s)) is metric; this gives bounds. Also 1 <= r_x <= δ. So local consistency is a system of kinds (b), (d), (s). Every difference constraint has c = q >= 1, so every cycle has positive weight.
*Target.* Let t(x) = d_Σ(pos(x), i) for pos(x) ≠ i and t(x) = 2 for pos(x) = i. Then t is locally consistent. For vertices at positions j, k other than i, the triples are triangles of Σ. For an edge {x, p} with pos(p) = i and pos(x) = j, the triple is (q, 2, q) with q = d_Σ(j, i); it is metric, since 2 <= 2q. For p at position i and s in S, the triple is (2, d, d) with d = d_Σ(i, s); it is metric.
*Path.* Lemma 3.1 gives a path from h to t with steps of size 1.
*Twin steps.* Take τ_0 = 2. The triple of x, x', w is (2, r, r') with |r − r'| = 1; it is metric, since |r − r'| <= 2 and r + r' >= 3. *Twin end:* the value at position i is 2. ∎

**Remark.** The same proof works for the class of these metric spaces without triangles (1, 1, 1): the extra condition is r_x + r_p >= 3 if q = 1 (or the same with a point of S), which is of kind (s). Together with strong amalgamation and (TC) for this class, this gives the main step for the ordered metric spaces with the distances 1, ..., δ and no triangle (1, 1, 1), for every δ (for δ = 4 this is [N] `thm:metric` with n = 3). Both facts hold (`proof/07-G1-binary-check.md`): the shortest-path amalgam creates only distances >= 2; and in the chain of Lemma 4.2 (b), D >= 3 forces d(x, s) >= 2, so no triangle (1, 1, 1) appears. I do not use this remark below.

### 3.4 The metric spaces of M_3^c

Let C be the class of the finite metric spaces with distances in {1, 2, 3} without triangles (2, 3, 3) and (3, 3, 3). A triple (a, b, c) of numbers in {1, 2, 3} is *allowed* if it is metric and a + b + c <= 7. A finite metric space with distances in {1, 2, 3} is in C if and only if all its triangles are allowed: the triples with perimeter at least 8 are (2, 3, 3) and (3, 3, 3). So C has (D3). It has strong amalgamation (CITED: [R5], Section 3.3, (H1), PROVED there).

**Proposition 3.4 (PROVED).** C is twin-centre-reconfigurable. The distance 1 is a twin type.

*Proof. The path goes through a "middle" assignment that depends only on the graph.* The triple (1, r, r) is allowed for r <= 3, so 1 is a twin type. For a vertex x, write j = pos(x).
*Three facts on allowed triples.*
- (F1) (2, b, c) is allowed if and only if (b, c) ≠ (3, 3). Indeed, |b − c| <= 2 <= b + c, and 2 + b + c <= 7 unless b = c = 3.
- (F2) If (3, b, c) is allowed, then (b, c) ≠ (3, 3), since (3, 3, 3) is not allowed.
- (F3) (r, 3, 3) is allowed if and only if r = 1.

*Pinned positions.* Call a position j *pinned* if d_Σ(i, s) = d_Σ(j, s) = 3 for some s in S. By (F3) and (U), every vertex at a pinned position has the value 1 in every locally consistent assignment. By (F1), a vertex x at a position that is not pinned can take the value 2 if and only if no partner p has h(p) = 3 and d_Σ(j, pos(p)) = 3.
*From any locally consistent h to the middle.* (A) As long as some vertex x has the value 3, change it to 2. This step is locally consistent. Indeed, for every edge {x, p} the triple (3, h(p), q) is allowed, so (h(p), q) ≠ (3, 3) by (F2); for every s in S the triple (3, d_Σ(i, s), d_Σ(j, s)) is allowed, so these two numbers are not both 3. By (F1), all triples with the value 2 at x are allowed. (B) Then no vertex has the value 3, and no step creates the value 3. Change every vertex with the value 1 at a position that is not pinned to 2. This is locally consistent by (F1). The result c* has the value 2 at the positions that are not pinned and 1 at the pinned positions. It depends only on H and Σ.
*The target.* Let t(x) = d_Σ(j, i) for j ≠ i and t(x) = 1 for j = i. Then t is locally consistent: triangles of Σ for vertices at positions other than i; the triples (q, 1, q) and (1, d, d) for the vertex at position i; all are allowed.
*Path.* Steps (A) and (B) give a path from h to c* and a path from t to c*. A step is locally consistent if the assignment after the step is locally consistent. So the reverse of a path of locally consistent assignments is again such a path. Hence h → c* → t is a path to the target.
*Twin steps.* All steps change a value between 2 and 3 or between 1 and 2. Take τ_0 = 1. The triples (1, 3, 2) and (1, 1, 2) are allowed. *Twin end:* the value at position i is 1. ∎

### 3.5 Neutral colours

Let C_𝒯 be a class as in [E1], Remark 3.11, without the order: finite sets with a symmetric colouring of the pairs by a finite set of colours, such that the colours of every triangle form a triple in 𝒯 (𝒯 closed under permutations). Assume that it has strong amalgamation, and that there are a set N of colours, a map ν into N and a colour e in N with (n1) every triple with two entries in N is in 𝒯; (n2) if (a, b, c) is in 𝒯 then (ν(a), b, c) is in 𝒯; (n3) (e, c, c) is in 𝒯 for every colour c.

**Proposition 3.5 (PROVED).** C_𝒯 is twin-centre-reconfigurable. The colour e is a twin type.

*Proof. Three phases; each phase changes every vertex once, in any order.* By (n3), e is a twin type. A value is a colour. (E) for an edge {x, p} says that (h(x), h(p), q) is in 𝒯, with q the colour of (pos(x), pos(p)) in Σ; (U) is the same with s in S.
- Phase 1: change h(x) to ν(h(x)). By (n2), (ν(h(x)), b, c) is in 𝒯 for every triple (h(x), b, c) of (E) or (U). After phase 1 all values are in N.
- Phase 2: change h(x) to ν(t(x)) if pos(x) ≠ i, and to e if pos(x) = i. Every partner has a value in N at this time, so (E) holds by (n1). (U) holds by (n2), applied to the triangle (t(x), d, d') of Σ, and by (n3) for pos(x) = i.
- Phase 3: change h(x) from ν(t(x)) to t(x), for pos(x) ≠ i. A partner p has the value ν(t(p)), t(p) or e. The triple (t(x), ν(t(p)), q) is in 𝒯 by (n2), applied to the triangle (t(x), t(p), q) of Σ; the triple (t(x), t(p), q) is a triangle of Σ; the triple (t(x), e, t(x)) (p at position i) is in 𝒯 by (n3). (U) holds since the triples are triangles of Σ.

*Twin steps.* Take τ_0 = e. The step triples are (e, c, ν(c)) in phase 1 and (e, ν(c), c) in phase 3; they are in 𝒯 by (n2), applied to (e, c, c), which is in 𝒯 by (n3). In phase 2 both values are in N, and the triple is in 𝒯 by (n1). *Twin end:* the value at position i is e. ∎

**Remark.** By Proposition 3.5, [E1], Remark 3.11 is a special case of Theorem 4.1 below. The converse fails: M_δ with δ >= 5 and C have no neutral colours ([E1], Section 3.7, PROVED there; [R5], Section 3.3, PROVED there), but they are twin-centre-reconfigurable.

---

## 4. The structures

### 4.1 The theorem

Write O, P, E, Gr, Un, M_δ, C, C_𝒯 for the classes of Section 3. In a superposition, the relation < of the note is the order of one component O or the order L of one component E. The ages are:

| structure | age | source of the definition |
|---|---|---|
| U_δ (δ >= 2); U_4 is Uord of [N], U_5 is M_5 | O ∧ M_δ | [N] `defn:metric`; [R5], Section 3.1 |
| M_3^c | O ∧ C | [R5], Section 3.3 |
| PL | E(<, ⊏) ∧ O(L) | [R5], Section 3.2 |
| PG | E(<, ⊏) ∧ Gr | [R5], Section 3.2 |
| 2P | E(<, ⊏_1) ∧ E(L, ⊏_2) | [R5], Section 3.2 |
| GL | O(<) ∧ Gr ∧ O(L) | [R5], Section 3.2 |
| L3 | O(<) ∧ O(L_2) ∧ O(L_3) | [R5], Section 3.4 |
| the structures of [E1], Remark 3.11 | O ∧ C_𝒯 | [E1], Remark 3.11 |
| T1[c], T2, T3 | O ∧ O ∧ Un_c, E, O ∧ P | [G], Sections 4.4 to 4.6 |

**Theorem 4.1 (PROVED).** Let A be one of the structures of the table. Then BLin_F(Q) = Cog_F(Q) for every finite S, every m >= 1, every S-orbit Q of length m and every field F. Hence, for every d and every field, every equivariant subspace W of Lin_F binom(A, d) satisfies W = Ŵ ([N] `prop:reconstruction`). So the conclusion of [N] `conj:local-coefficients` and of [N] `conj:ramsey` holds for A for every d. The proof does not use the Ramsey property and does not use [GSR].

*Proof.* Each component class has (D3) (its axioms speak about at most three points) and strong amalgamation: O by [R], Lemma 3.1; P by [G], Section 4.6, fact (a); E by [N] `lem:poset-extension`; Gr and Un by free amalgamation (for Un, the union of two structures that agree on the common part); M_δ by Section 3.3; C by [R5], Section 3.3 (CITED); C_𝒯 by the hypothesis of [E1], Remark 3.11 (that remark assumes strong amalgamation of O ∧ C_𝒯; for C_𝒯 alone, give B_1 and B_2 linear orders that agree on B_0, amalgamate in O ∧ C_𝒯, and forget the order). By Lemma 2.10 (1), the age K has (D3) and strong amalgamation. So A exists ([N] `thm:fraisse-existence`), it is binary, and it has (H1) ([N] `thm:no-algebraicity-strong-amalgamation`). By Propositions 3.2 to 3.5, the remark after Lemma 2.10, and Lemma 2.10 (3) (applied to the components one after the other), K is twin-centre-reconfigurable at every position for every Σ. By Lemma 4.2 below, A has (TC). Theorem 2.9 gives the main step. The rest is [N] `prop:reconstruction` (or [N] `thm:criterion`). ∎

**Corollary 4.1' (PROVED).** The same holds for every free superposition C_0 ∧ C_1 ∧ ... ∧ C_r in which C_1 is O or E (it gives the order <), C_2, ..., C_r are among O, P, E, Gr, Un, and C_0 is one of M_δ, C, C_𝒯, or is absent. *Proof.* The proof of Theorem 4.1, with Lemma 4.2 (b) and (c). ∎

### 4.2 Twin chains and least supports

**Lemma 4.2 (twin chains; PROVED).** Let A be a structure of Corollary 4.1'.
- (a) If C_0 is absent, then every two distinct points z, z' with tp(z/X) = tp(z'/X) form a twin pair over X, for every finite X.
- (b) If C_0 is present, then every two points of one orbit of G_X are joined by a chain of twin pairs over X.
- (c) So A has (TC) and (PR), and it has least supports at all lengths.

*Proof.* (a) In O, P, E, Gr and Un every type of pairs with equal 1-types is a twin type (Proposition 3.2). By Lemma 2.10 (2), tp(z, z') is a twin type of K. Lemma 2.7 gives the claim.
(b) *A tool.* Let Z be a finite set, x a point of Z and ρ_0 a type of C_0 of pairs (∗, b), given for every b in Z, such that the C_0-structure on Z ∪ {∗} with these types is in C_0. Then some point z outside any given finite set has tp_0(z, b) = ρ_0(b) for every b in Z and, in every other component C_l, the C_l-type of x over Z \ {x} and a twin type to x. Indeed, the C_l-structure on Z ∪ {∗} in which ∗ copies x over Z \ {x} and tp_l(x, ∗) is a twin type is in C_l, by (D3) and the definition of a twin type (as in the proof of Lemma 2.7). So the structure on Z ∪ {∗} is in K, and [N] `lem:extension` (2) gives z. If moreover tp_0(z, b) = tp_0(x, b) for b in X ⊆ Z \ {x}, then tp(z/X) = tp(x/X). If tp_0 of a step of the chain is a twin type of C_0, then the type of the step is a twin type of K (Lemma 2.10 (2)), and Lemma 2.7 applies.
Let x ≠ y be in one orbit of G_X, and let Z = X ∪ {x, y}.
- C_0 = M_δ. Let D = d(x, y). If D <= 2, then tp(x, y) is a twin type of K (Lemma 2.10 (2): D is a twin type of M_δ, and every type is a twin type in the other components), so (x, y) is a twin pair by Lemma 2.7. If D >= 3, let ρ_0(s) = d(x, s) for s in X, ρ_0(x) = 2 and ρ_0(y) = D − 2. This is a metric one-point extension: for s, s' in X the triangle is a triangle of A; for s and x it is (2, d, d) with d = d(x, s); for s and y it is (D − 2, d, d) with d = d(y, s) = d(x, s), and D − 2 < D <= 2d; for x and y it is (2, D − 2, D). The tool gives z. Then (x, z) is a twin pair over X, and d(z, y) = D − 2. Induction on D gives a chain. (This is the argument of [R5], Section 3.1.)
- C_0 = C. Let D = d(x, y) and c(s) = d(x, s) = d(y, s). If D = 1, (x, y) is a twin pair, as in the case of M_δ. If D = 2, let ρ_0(s) = c(s) and ρ_0(x) = ρ_0(y) = 1; the triangles are (1, c, c), (1, 1, 2) and triangles of A, all allowed. The tool gives z, and (x, z), (z, y) are twin pairs. If D = 3, the triangle (3, c(s), c(s)) is allowed only for c(s) = 2. Let ρ_0(s) = 2, ρ_0(x) = 1, ρ_0(y) = 2; the triangles are (2, 2, d(s, s')), (1, 2, 2), (2, 2, 2) and (1, 2, 3), all allowed. The tool gives z with d(z, x) = 1 and d(z, y) = 2, and the case D = 2 applies to (z, y). (This is the argument of [R5], Section 3.3.)
- C_0 = C_𝒯. Let ρ_0(s) = c(x, s) for s in X and ρ_0(x) = ρ_0(y) = e. The triangles are (e, c, c) (in 𝒯 by (n3)), (e, e, c(x, y)) (in 𝒯 by (n1)) and triangles of A. The tool gives z, and (x, z), (z, y) are twin pairs, since e is a twin type.
- Several metric components (for example M_5 ∧ C ∧ O). Reduce one metric component at a time with the tool above. In every other component, including the other metric components, the new point copies x and has a twin type to x. (This closes an item that an earlier version of this report listed as OPEN; see `proof/07-G1-binary-check.md`.)
(c) (TC) is (a) or (b). (PR) follows by Lemma 2.8 (2). By [R5], Lemma 2.2 (checked in `proof/06-check-unchecked.md`; it is also Lemma 1.1, (b) ⇒ (a), of `proof/06-least-supports.md`), (PR) for the sets with at most m − 1 points gives "only coordinate equivalences up to length m". By [N] `lem:least-supports-coordinates` (2) and (H1), A has least supports up to every length. ∎

**The Ramsey property (CITED, not used).** The ages of M_5, M_3^c, PL, PG, 2P, GL and L3 are Ramsey classes by the sources in [R5], Section 3. For U_δ with any δ this is [NVT], Theorem 13, as quoted in [E1], Section 3.1. For T1, T2 and U_4 see [N] `rmk:four-structures`. So these structures satisfy all hypotheses of [N] `conj:ramsey` for every d, and Theorem 4.1 confirms its conclusion. The structures T3 and the structures of [E1], Remark 3.11 need not be Ramsey structures (T3 is not one, [G], Remark 4.7); for them Theorem 4.1 confirms the conclusion of [N] `conj:local-coefficients`.

---

## 5. The counterexample A_2: a merging inconsistency

A_2 = (A, E, <) is the structure of [R], Section 6: E is a local order (a tournament with a presentation (L, c)), and < is an independent linear order. It is binary, it has (H1), and the main step fails for it at m = 2 ([R], Proposition 8.3 with [N] `lem:minimality`; see below).

**Proposition 5.1 (least supports at all lengths; PROVED).** Let X be a finite set of points of A_2, and let z ≠ z' be points with tp(z/X) = tp(z'/X). Then (z, z') is a twin pair over X. So A_2 has (PR) for every finite set, and it has least supports up to every length.

*Proof. We put a copy of z directly next to z in the presentation and in the order.* Let D be a finite set with X ∪ {z} ⊆ D, and let (L, c) be a presentation of the tournament on D. Let Y be the structure on D ∪ {∗} in which: ∗ is directly after z in L if (z, z') is in E, and directly before z otherwise; c(∗) = c(z); ∗ is directly above z in < if z < z', and directly below otherwise; and E on D ∪ {∗} is the tournament of this presentation. By rule (R) of [R], Section 6, for x in D \ {z} the pair (x, ∗) is in E if and only if (x, z) is in E, since ∗ and z have the same colour and no point of D lies between them in L. Also (z, ∗) is in E if and only if z L ∗, if and only if (z, z') is in E. So Y is in K_2, Y induces A_2 on D, and ∗ has the types of z to D \ {z} and the type of (z, z') to z. Now the proof of Lemma 2.7 (from "By (D3) and [N] `lem:extension` (1)" on) gives the claim. (PR) follows from Lemma 2.8 (2), and least supports follow as in Lemma 4.2 (c). ∎

So A_2 satisfies the hypotheses "binary", (H1) and "least supports at all lengths". The failure of the main step must come from the merging.

**Proposition 5.2 (PROVED).** The age K_2 of A_2 is not determined by triples.

*Proof.* Let Y be the tournament on {a, b, c, x} with the arcs (a, b), (b, c), (c, a), (a, x), (b, x), (c, x), with any linear order <. Every substructure with three points is a tournament on three points with a linear order, so it is in K_2 ([R], Section 6: every tournament on three points is a local order). Suppose that Y is a local order. By [R], Lemma 6.1 for p = x, it has a presentation (L, c) with c(x) = 0 in which c(y) = 0 if and only if (x, y) is in E. So c(a) = c(b) = c(c) = 1. For points of equal colour, (R) says that (u, v) is in E if and only if u L v. So E is transitive on {a, b, c}. This contradicts the arcs (a, b), (b, c), (c, a). ∎

**Proposition 5.3 (the invariant; PROVED).** Let F be a field, S = ∅, Q = O_+ (the pairs x < y with (x, y) in E), and let φ_T be the linear function of [R], Section 2 (CITED: [R], Lemma 2.4 and Lemma 6.5), defined on the space D of [R], Notation 2.1. Every vector of BLin_F(O_+) is in D, since its row and column sums are 0.
1. Let u be in BLin_F(O_+) with unique positions, and let u' arise from u by a move (Definition 2.0). Then u' is in BLin_F(O_+), u' has unique positions, and φ_T(u') = φ_T(u).
2. If u is in BLin_F(O_+), has unique positions and is mergeable at position 1 or 2, then φ_T(u) = 0.
3. The hexagon h of [R], Proposition 8.3 is in BLin_F(O_+), has unique positions, and φ_T(h) = −1.

So no finite sequence of moves leads from h to a vector that one point can merge. The consistency problem of gap G1 has no solution for h.

*Proof. Every move changes the vector by a sum of squares, and φ_T is 0 on squares in O_+.* For points p, p_0 and y, y' with p, p_0 < y, y' and all four pairs in O_+, the vector (p, y) − (p, y') − (p_0, y) + (p_0, y') is 0 or plus or minus a square sq(a, a'; b, b') of [R], Section 8, with all four pairs in O_+. By [R], Proposition 8.3 (CITED), φ_T is 0 on it.
(1) Let y be the atom of the move, at position 2 (position 1 is the same with the entries exchanged). Let w be the slice at (2, y) and P = P(y). By [N] `eg:balanced` (1) and [N] `lem:slice` (3), the coefficients of w sum to 0. Fix p_0 in P. Then
  u − u' = Σ_p w(p) ((p, y) − (p, y')) = Σ_(p ≠ p_0) w(p) ((p, y) − (p, y') − (p_0, y) + (p_0, y')).
Since tp(y', p) = tp(y, p) for p in P, all pairs here are in O_+. So u − u' is a sum of squares in O_+. Squares are balanced, so u' is balanced. As in Lemma 2.1, u' has unique positions. Since φ_T is linear, φ_T(u') = φ_T(u).
(2) Let z_1, ..., z_n be the atoms at position i, w_l their slices, and z* the merging point. As in the proof of Lemma 2.3, u = Σ_l (I_(z_l)(w_l) − I_(z*)(w_l)) + I_(z*)(Σ_l w_l). By the computation of (1), each I_(z_l)(w_l) − I_(z*)(w_l) is a sum of squares in O_+. So I_(z*)(Σ_l w_l) is balanced, and it is 0, since all its tuples have z* at position i. Hence φ_T(u) = 0.
(3) This is [R], Proposition 8.3 (CITED). The atoms a_1, a_2, a_3 occur only at position 1, and b_1, b_2, b_3 only at position 2. ∎

**How this explains the failure.** A_2 satisfies all hypotheses of Theorem 2.3' (binary, (H1), (PR)). It also satisfies (TC). Only (D3) fails. Proposition 5.3 shows that the game of Theorem 2.3' cannot be won for h. The mechanism is visible in the centre method. Let w be a centre for position 2. A centre move of a left atom y needs a point y' with the arcs of y to the right partners of y and a new arc to w. This is a condition on the structure on P(y) ∪ {w, y'} in K_2. By Proposition 5.2, this condition is not a condition on triangles. For example, if b and b' are two right partners of y and y' must be a tail of b, b' and w, then the arcs among b, b' and w must be transitive. But b and b' are both at position 2, so they are not partners, and their arc is not controlled by the moves. Under (D3) such a condition never occurs: in Definition 2.4 only the triangles {x, s, w} and {x, p, w} enter, and the type between two partners of x is irrelevant. In this sense, (D3) is what makes the consistency problem a binary constraint problem.

**A check of [GSR].** All hypotheses of [GSR] hold in A_2 (Proposition 5.1). [GSR] says that every move changes the vector by an element of Cog_F(O_+). This agrees with Proposition 5.3 (1): by [R], Proposition 8.3 and [N] `lem:minimality`, Cog_F(O_+) is contained in the kernel of φ_T on BLin_F(O_+), and h is not in Cog_F(O_+).

---

## 6. On the tool [GSR]

I read the proof of [GSR] given in the task against [E2], Section 2. I found no problem. The steps:
1. A twin type q of z exists by [E2], Lemma 2.2 (a) (uses (H1)). In a binary structure it is G_z-invariant by [E2], Lemma 2.2 (c). There, q(D) is the set of the points x' outside D with tp(x', z) = τ and tp(x', b) = tp(z, b) for b in D \ {z}, for a fixed type τ. So the transported twin type q_x (x = g z with g in G_S) is given by the same formula with x in place of z. It does not depend on g.
2. Let R be the G_(S ∪ P)-orbit of z, and let ℛ be the set of the pairs (x, x') with x in R and x' in q_x(S ∪ P ∪ {x}). For g in G_(S ∪ P), the formula of step 1 gives g(q_x(S ∪ P ∪ {x})) = q_(gx)(S ∪ P ∪ {gx}). So ℛ is G_(S ∪ P)-invariant. If (x, x') is in ℛ, then x' has the type of x over S ∪ P, so x' is in R (homogeneity). The set ℛ is not empty, and x' ≠ x. So the equivalence relation generated by ℛ is G_(S ∪ P)-invariant and not equality.
3. By primitivity it is R × R. Let z' have the type of z over S ∪ P. Then z' is in R, so there is a chain z = z_0, ..., z_n = z' in R in which (z_(k-1), z_k) or (z_k, z_(k-1)) is in ℛ. This is (c1) and (c2) of [E2], Corollary 2.7.
4. [E2], Corollary 2.7 (with Theorem 2.4 and Lemma 2.3 there) gives the claim.

Two remarks. First, the task also states that "least supports up to length d" is equivalent to "G_X is primitive on its orbits of points for |X| <= d − 1". I used only one direction, and only through [R5], Lemma 2.2. I did not check the other direction. Second, Section 5 gives a test: A_2 satisfies the hypotheses of [GSR], and the conclusion agrees with the invariant φ_T. The results of Section 4 do not depend on [GSR] (Theorem 2.9).

---

## 7. Computations

### 7.1 A simulation of the centre method

The program is `experiments/local-coefficients/examples/centre_sim.py` (Python 3, standard library only; cargo ignores it). Command, in that directory: `python3 examples/centre_sim.py SEED REPS` and `python3 examples/centre_sim.py SEED REPS control`.

*What it does.* Each component class is given by its types of pairs and a test for triangles (O, P, E, Gr, M_δ, C, products). For each structure and each instance it chooses a random Σ on S ⊔ {1, ..., m} (|S| <= 3, 2 <= m <= 4; the positions are increasing in the order <), a random set of 2 to 6 tuples with shared atoms, and a random finite structure on S and the atoms in which partners have the types of Σ and the other pairs have random types; all triangles are checked. It chooses a centre w with the types of position i over S and random types to the atoms. Then it runs the path of the proofs: Lemma 3.1 with the minimum for O, P, E (for these classes the minimum works as well, by the last sentence of Lemma 3.1) and with the maximum for M_δ; the middle path of Proposition 3.4 for C; the three phases of Proposition 3.5 for M_4 with N = {2, 3}; direct steps for Gr. For every step it checks local consistency, a twin step (a twin type τ_0 with the triangle {y, y', w} in the class), and it realises y' by a greedy extension to all current points (all triangles checked). At the end it checks that w has the target types and that w merges the atoms at position i. It tests the combinatorics of Sections 2 and 3, not the linear algebra.

*Results (COMPUTED).* Seeds 11 and 12, 400 instances for each structure and each seed:

| structure (strategy) | seed 11: ok / moves | seed 12: ok / moves |
|---|---|---|
| U_4 (Lemma 3.1) | 400 / 3060 | 400 / 2984 |
| U_5 (Lemma 3.1) | 400 / 3729 | 400 / 3466 |
| U_6 (Lemma 3.1) | 400 / 4311 | 400 / 4521 |
| U_7 (Lemma 3.1) | 400 / 5311 | 400 / 5243 |
| U_4 (neutral colours, Proposition 3.5) | 400 / 3587 | 400 / 3550 |
| M_3^c (Proposition 3.4) | 400 / 3053 | 400 / 3115 |
| T2 | 400 / 1254 | 400 / 1138 |
| T1 | 400 / 932 | 400 / 958 |
| T3 | 400 / 1377 | 400 / 1326 |
| PL | 400 / 1560 | 400 / 1650 |
| PG | 400 / 2312 | 400 / 2181 |
| 2P | 400 / 2548 | 400 / 2498 |
| L3 | 400 / 1315 | 400 / 1208 |
| GL | 400 / 1932 | 400 / 2024 |

No instance failed. A first run with seed 1 and 60 instances for each structure also had no failure.

*Controls (COMPUTED, seed 7, 150 instances each).* With a wrong order of the two halves of the path, the greedy search gets stuck: U_5 with the minimum first: 25 stuck; U_6 with the minimum first: 34 stuck; M_3^c with the maximum first: 31 stuck; M_3^c with the minimum first: 25 stuck. So the test can fail, and the order of the steps in Lemma 3.1 and Proposition 3.4 matters.

### 7.2 Exact tests with d = 3 (the crate)

In `experiments/local-coefficients`, with `RAYON_NUM_THREADS=2 SHORT_LIMIT=5000 WINDOW_LIMIT=50000 OMEGA_WINDOWS=300` and a limit of 600 seconds (`perl -e 'alarm shift; exec @ARGV' 600 ...`):
- `./target/release/examples/ramsey_r4 run metric3c 3 3 7 6 dense 72 all 50000`: 20 instances with a balanced space that is not zero, 20 Certificate, 0 Evans, 0 Counterexample, 0 Undecided. COMPUTED.
- `./target/release/examples/ramsey_r4 run metric5 3 3 7 6 dense 71 all 50000`: stopped by the limit after 21 orbits; in these orbits the random structures gave no instance with a balanced space that is not zero. So this run gives no information. COMPUTED.

These tests are consistent with Theorem 4.1. They are not needed for it.

---

## 8. What I did not check, and open questions

- **Check.** `proof/07-G1-binary-check.md` checks every statement marked PROVED, with independent exhaustive and random computations. It finds no false statement.
- **What I used without a new check.** [N] `lem:slice-replacement`, `lem:unique-positions`, `lem:merging`, `lem:twin-extension` (checked by others according to [N] `rmk:chap-proofs`); [R], Lemma 6.1, Proposition 8.3 and the properties of φ_T (checked three times according to [N] `rmk:conj-false`); [R5], Section 3.3 (strong amalgamation of C) and [R5], Lemma 2.2 (I read both proofs and found no error, but they have no independent check); [E2], Section 2 (for [GSR] only).
- **The Ramsey property.** No proof of this report uses it. So Theorem 4.1 does not explain why [N] `conj:ramsey` needs it. In all known counterexamples (A_1, A_2, A_3) either a relation has arity 3 or the age is not determined by triples.
- **OPEN: a necessary and sufficient condition.** Theorem 2.3' gives a sufficient condition (the game can be won) under (PR). I do not know whether it is necessary: if v is in Cog_F(Q), can moves bring v to a mergeable vector?
- **OPEN: is (D3) with (H1) and (PR) enough?** I do not know a binary structure with a linear order, (H1), (PR) and an age determined by triples that is not centre-reconfigurable. If every such structure is centre-reconfigurable, then the main step holds for all of them (Theorem 2.6), with or without the Ramsey property. A candidate for a counterexample must have a centre constraint problem in which some partner constraints force two values to change at the same time.
- **Products with two metric components** (for example M_5 ∧ C ∧ O). Closed: (TC) holds by Lemma 4.2 (b), last item, and Lemma 2.10 gives twin-centre-reconfigurability. So Corollary 4.1' extends to free superpositions with several components among M_δ, C, C_𝒯.
- **Not treated.** Ages that are not determined by triples (for example U_n with n >= 4, which [N] `thm:metric` covers, and the ordered K_n-free graphs with n >= 4, which YBK cover) and relations of arity 3 or more. The centre method needs (D3) only in Lemma 2.5 (2), (3); without (D3), a centre move is possible if and only if the structure Y there is in the age, and Section 5 shows that this condition can make the problem unsolvable.
- **Computations.** The simulation tests random instances with at most 3 parameters, 4 positions and 6 tuples. The exact test for M_5 with d = 3 gave no information.
