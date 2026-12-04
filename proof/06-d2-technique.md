# 06. The main step for pairs (d = 2): what the technique of YBK and HEX proves

This report belongs to the work on Conjecture 2.27 of `experiment.tex` (label `conj:ramsey`). It answers the question: do the techniques of YBK and of the hexagon paper (HEX) prove this conjecture for d = 2?

References. [T] is `proof/01-technique.md`. [G] is `proof/02-gaps.md`. [E1] is `proof/03-example-G1.md`. [E2] is `proof/03-example-G2.md`. [R] is `proof/04-refutation-nonfree.md`. [F] is `proof/05-refutation-ramsey.md`. "The note" is `experiment.tex`. YBK, HEX and EV (Evans, *Permutation modules for Ramsey structures*, arXiv:2603.29606) are as in [T].

**Status marks.** PROVED: this report gives a complete argument. CITED: the statement is in a paper or in a report, at the place given. COMPUTED: the command and the output are in Section 6. OPEN: not known to me.

**Status of this file.** Finished.

---

## 0. Result

By the criterion (the note, Theorem 3.25 and Corollary 3.27), Conjecture 2.27 for d = 2 is equivalent to the main step for pairs:

> **(MS2)** Let A be a countable homogeneous structure with finitely many relations, one of them a linear order, whose age is a Ramsey class, with no algebraicity (H1) and least supports up to length 2 (H2)_2. Then BLin_F(Q) = Cog_F(Q) for every orbit Q of increasing pairs and every field F.

1. **Verdict.** With the steps of YBK and HEX, I could not prove (MS2) for all such structures, and I did not find a counterexample. In the main step for pairs, the following steps hold for every structure of (MS2): S8 (slices), the base case over one named point, unique positions (the equational part of S9), slice replacement with twins that the proof chooses (S11), and the separating function (S12). The steps that fail in general are the three normal forms: merging (S10), the HEX normal form (S13) and the HEX independence claim (S14). The relational conflicts of YBK (S9) have no meaning without free amalgamation. Section 2 gives the table.
2. **What is special for pairs (PROVED, Section 3).** A *square* is a vector (x, y) - (x', y) - (x, y') + (x', y') with its four pairs in Q. Every cog of Q is a square. So (MS2) for Q splits into two statements (Proposition 3.1): **(Sq)** every square of Q is a combination of cogs, and **(Span)** the squares span BLin_F(Q). The second one is a statement on the age alone: (Span) holds if and only if H_1(K(Q); F) = 0, where K(Q) is the simplicial complex of the finite sets of first entries that have a common second entry (Proposition 3.2). The known counterexamples fail in the two ways: A_1, A_3 (characteristic 2) and A_4 fail (Sq), and A_1 satisfies (Span); A_2 fails (Span) (Remark 3.11).
3. **Binary structures (PROVED, Section 3).** Let all relations have arity at most 2. Assume (H1), the base case (MS1\*) (it follows from (H2)_2), and the condition (b): two points of R(x) ∩ R(x') are joined by a chain of twin pairs inside R(x) ∩ R(x'). Then (Sq) holds, so BLin_F(Q) = Cog_F(Q) if and only if H_1(K(Q); F) = 0 (Theorem 3.4). The condition (b) follows from (H1) and (H2)_3. The Ramsey property is not used.
   - **Corollary 3.5.** If, in addition, every finite set of first entries has a common second entry (a *cone*), then BLin_F(Q) = Cog_F(Q).
   - **Corollary 3.7.** The claim of Conjecture 2.27 holds for d <= 2 for the five Ramsey structures PL, PG, 2P, GL, L3 of [F]. Before, there were only tests for them.
   - **Proposition 3.8.** The claim also holds for d <= 2 for PK, the generic partial order with a linear extension and an independent triangle-free graph (a Ramsey structure by a result of Bodirsky, CITED). For the orbits of edges no cone exists; a normal form of the kind of YBK replaces it.
4. **Arity 3 or more (PROVED, Section 3.3).** Assume the Ramsey property and (H2)_3. A square is a combination of cogs if its two second entries have the same type over its two first entries, or the two first entries have the same type over the two second entries (Proposition 3.9). So (MS2) for Q holds if and only if every remaining *cross-orbit square* is a combination of cogs and H_1(K(Q); F) = 0 (Corollary 3.10). Slice replacement with a prescribed twin (the statement G2b of [E2] for m = 2) follows.
5. **The Ramsey property and invariant obstructions (PROVED, Section 4).** Lemma 4.1: if the age is a Ramsey class and (H1), (H2)_2 hold, then BLin_F(Q) has no non-zero linear function that is invariant under Aut(A). This is the form of "the invariant cohomology vanishes" that matters for pairs. It is stronger than H^2(A; F) = 0: it also excludes the obstruction of A_4 in characteristic 2, where H^2(A_4; F) = 0 (Remark 4.2). It is not known to be sufficient: by S12, every obstruction in a Ramsey structure is a function that is invariant under the stabiliser of a finite set T, and Lemma 4.1 says that T cannot be empty. Lemma 4.4 shows: the points of T can be removed one at a time if and only if a moving statement ML(T', t) holds, a normal form for one named point t over a finite set T'.
6. **The missing statements (Section 5).** For structures as in (MS2), the technique needs: (M1) chains of twin pairs over two named points (only when (H2)_3 is not assumed); (M2) cross-orbit squares are combinations of cogs (only in arity 3 or more); (M3) H_1(K(Q); F) = 0 when no cone exists, that is, a normal form that makes a cone. (M2) and (M3) are necessary for (MS2), so a Ramsey structure in which one of them fails would be a counterexample. I know no argument that derives any of them from the Ramsey property, (H1) and (H2). Section 5 gives the reasons and the evidence.
7. **Computations (COMPUTED, Section 6).** A new program `examples/d2_pairs.rs`. (a) The cone condition holds for every orbit of pairs of PL, PG, 2P, GL, L3 and of the random ordered graph, the permutation, the ordered tournament and the partial order; it fails exactly for the orbits of edges of PK and of the triangle-free graph. (b) For PK: the age tests, the twin types and (H2) up to length 2 (exact test). (c) The main step for PK: 9 760 instances (all structures with 4 points; random structures with 6 and 7 points; F_2, F_3, Q): all exact, no counterexample. (d) An octagon of PK whose first entries contain an edge (so no cone): it is a combination of cogs inside the 13-point window that the proof of Proposition 3.8 builds, over F_2, F_3, Q.
8. **Not checked.** All proofs of this report are new and nobody has checked them (Section 7).

---

## 1. Setting and facts

### 1.1 Setting

A is a countable homogeneous structure with finitely many relations. One relation is a linear order `<`. G = Aut(A). For a finite set X, G_X is the pointwise stabiliser of X. (H1) is "no algebraicity". (H2)_k is "least supports up to length k". Under (H1), (H2)_k holds if and only if every invariant equivalence relation on an orbit of increasing tuples of length at most k is J-equality for a set J of positions (the note, Lemma `lem:least-supports-coordinates`). F is a field.

Q is an orbit of increasing pairs (S is empty). Q_1 is the set of the first entries of the pairs of Q, and Q_2 is the set of the second entries. For y in Q_2, L(y) is the set of the points x with (x, y) in Q. For x in Q_1, R(x) is the set of the points y with (x, y) in Q. L(y) is one G_y-orbit, and R(x) is one G_x-orbit (the note, Lemma `lem:slice` (1)).

A vector v in Lin_F Q is a finite matrix: its rows are indexed by first entries, its columns by second entries. The vector v is balanced if and only if every row sum and every column sum is 0 (the note, Definition `defn:balanced`, with Inj(1, 2) = {δ_1, δ_2}). We write N = BLin_F(Q) and C = Cog_F(Q). A *twin pair* is a twin pair over the empty set (the note, Definition `defn:twin-pair`).

**Squares.** Let x, x' be distinct points and y, y' distinct points such that the four pairs (x, y), (x', y), (x, y'), (x', y') are in Q. The *square* is

    sq(x, x'; y, y') = (x, y) - (x', y) - (x, y') + (x', y').

We put sq(x, x; y, y') = 0. A square is balanced. N_sq is the span of all squares. A square is *cross-orbit* if y and y' have different types over {x, x'} and x and x' have different types over {y, y'}.

The *complex* K(Q) is the simplicial complex with the vertex set Q_1 whose simplices are the finite non-empty sets σ ⊆ Q_1 such that some point y has (x, y) in Q for all x in σ. (In topology this is a Dowker complex.) Its simplicial homology with coefficients in F is H_*(K(Q); F).

### 1.2 Facts that this report uses

- **(F1) Base case. CITED** ([T], Lemma 5.1; [G], Section 6, item 1; both checked in `proof/02-gaps-check-B.md`, Section 8). Assume (H1). Let k >= 1 and let (H2)_k hold. Let X be a set with at most k - 1 points. Then G_X is primitive on each of its orbits of points, and BLin_F(Θ) = Cog_F(Θ) for every G_X-orbit Θ of points (cogs with respect to G_X).
- **(F2) Criterion. CITED** (the note, Theorem `thm:criterion` and Corollary `cor:degree-one`). Assume (H1) and (H2)_1. Then the claim of Conjecture 2.27 holds for all d <= 2 and the field F if and only if BLin_F(Q) = Cog_F(Q) for every orbit Q of increasing pairs.
- **(F3) Slice replacement. CITED** (the note, Lemma `lem:slice-replacement`). It needs that A is binary and has twin extensions (the note, Definition `defn:twin-extension`). [E2], Corollary 2.5 (checked in `proof/03-example-G2-check.md`) gives the same for every binary structure with (H1). Remark 1.1 below shows directly that every binary structure has twin extensions.
- **(F4) Separating function. CITED** ([T], S12; EV, Corollary 1.5 and Theorem 2.8, with EV, Theorems 1.7 and 1.8). Let the age be a Ramsey class. Let U be a G-invariant subspace of Lin_F Q and v a vector outside U. Let T be the set of the atoms of v. Then there is a G_T-invariant function f : Q -> F whose linear extension is 0 on U and not 0 at v.
- **(F5) Extreme amenability. CITED** (EV, Theorems 1.7 and 1.8, from Kechris, Pestov and Todorcevic). If the age is a Ramsey class, then G and every open subgroup of G (for example G_X for a finite set X) have a fixed point in every non-empty compact space on which they act continuously.
- **(F6) Generic twins. CITED** ([E2], Lemma 2.2 (b), Theorem 2.4 and Corollary 2.7; checked in `proof/03-example-G2-check.md`). If the age is a Ramsey class, every point y has a G_y-invariant twin type q_y, and slice replacement holds for every twin that realises q_y over the partners (details in the proof of Proposition 3.9).

**Remark 1.1 (binary structures have twin extensions). PROVED.** *The proof realises the new point of the twin extension by a switch.* Let A be binary. Let (z, z') be a twin pair over a finite set S, and let C be a finite set that contains z. By the note, Definition `defn:twin-pair`, applied to D = S ∪ C, there is π in Aut(A) that fixes every point of D other than z, such that z'' = π(z) is not z and (z, z'') lies in the orbit of (z, z') under G_S. By the note, Lemma `lem:switch` (2), z'' is not in C. Let e be the map on C ∪ {∗} that fixes C and sends ∗ to z''. It is injective. We check the conditions (e1), (e2), (e3) of the note, Definition `defn:twin-extension`, pair by pair. On C, e is the identity. For y in C other than z, the pair (z'', y) = π(z, y) has the type of (z, y), which is the type of (∗, y) by (e2). The point z'' has the 1-type of z. The pair (z, z'') has the type of (z, z'), which is the type of (z, ∗) by (e3). Since A is binary, e is an isomorphism onto its image (the note, Lemma `lem:binary`). So the twin extension Y(C, z, z') embeds into A. ∎

---

## 2. The steps S7 to S14 for pairs

### 2.1 Slices and slice replacement for pairs

**Lemma 2.1 (cogs, slices and slice replacement for pairs). PROVED.** *The proof expands the definitions for m = 2.*
(a) Let ((a_1, a_2), (b_1, b_2)) lie in a duo orbit of Q. Then cog((a_1, a_2), (b_1, b_2)) = sq(a_1, b_1; a_2, b_2).
(b) Let v be in N, let z be an atom of v at position 2, let w be the slice of v at (2, z), and let P be the set of the partners. Then w is a vector on L(z) with sum 0. For every p_0 in P, w = sum over p in P of w(p) (p - p_0).
(c) In (b), let z' be a point outside P ∪ {z} with (p, z') in Q for every p in P. Then

    I_z(w) - I_z'(w) = sum over p in P of w(p) sq(p, p_0; z, z').

The same holds at position 1, with rows in place of columns.

*Proof.* (a) The four subsets K of {1, 2} give the mixed tuples (a_1, a_2), (b_1, a_2), (a_1, b_2), (b_1, b_2) with the signs +, -, -, +. (b) The sum of the coefficients of w is the column sum of v at z, which is 0. So w - sum_p w(p)(p - p_0) = (sum_p w(p)) p_0 = 0. (c) Apply I_z - I_z' to (b). For each p, (I_z - I_z')(p - p_0) = (p, z) - (p_0, z) - (p, z') + (p_0, z') = sq(p, p_0; z, z'). ∎

So, for pairs, slice replacement (S11, and HEX Lemma 4.1 in S13) is exactly the statement that the squares sq(p, p_0; z, z') are in C. The cog decomposition of the slice (Step 1 of the note, Lemma `lem:slice-replacement`) is only a tool to prove this.

**Condition (MS1\*).** For every point z and every G_z-orbit Θ of points, BLin_F(Θ) = Cog_F(Θ) (cogs with respect to G_z). By (F1), (H1) and (H2)_2 imply (MS1\*).

**Lemma 2.2 (squares with a twin pair; binary structures). PROVED, with (F3) CITED.** Let A be binary with (H1) and (MS1\*). Let sq(x, x'; y, y') be a square of Q such that (y, y') is a twin pair or (x, x') is a twin pair. Then sq(x, x'; y, y') is in C.

*Proof. The proof applies slice replacement to the square itself.* We may assume x ≠ x'. Suppose that (y, y') is a twin pair. Let v = sq(x, x'; y, y'). It is balanced. The slice of v at (2, y) is w = x - x', and the partners are P = {x, x'}. By (MS1\*), BLin_F(Θ) = Cog_F(Θ) for every G_y-orbit Θ of points. By Remark 1.1, A has twin extensions. The point y' satisfies (i) and (ii) of the note, Lemma `lem:slice-replacement`, with S empty and z = y: y' is not x, x' or y; the pairs (x, y') and (x', y') are in Q, so they have the types of (x, y) and (x', y); and (y, y') is a twin pair. By that lemma, v - v' is in C, where v' = v - I_y(w) + I_y'(w). By Lemma 2.1 (c), I_y(w) - I_y'(w) = v, so v' = 0 and v is in C. If (x, x') is a twin pair, apply the same argument at position 1. ∎

### 2.2 The table

The status words: *holds* (for every structure of (MS2), with the proof named); *holds with an extra hypothesis* (named); *fails in general* (the statement as used by the papers is false or not available for some structures of (MS2) or for the known counterexamples, and nothing replaces it in general).

| Step | Form for pairs | Status |
|---|---|---|
| S7 main step | BLin_F(Q) = Cog_F(Q) | OPEN in general; equivalent to H_1(K(Q); F) = 0 for binary structures with (b) (Theorem 3.4) |
| S8 slices | the column slice at z is a vector on L(z) with sum 0 | holds (Lemma 2.1 (b)) |
| base case | BLin_F(Θ) = Cog_F(Θ) for every G_z-orbit Θ of points | holds ((F1) with (H1), (H2)_2) |
| S9, equational conflicts | an atom at both positions; removal = unique positions | holds: binary, the note, Lemma `lem:unique-positions` with Remark 1.1; every arity, [E2], Corollary 2.6 (Ramsey) |
| S9, relational conflicts (YBK, Lemma E.3) | "related" atoms outside the prescribed relations | no meaning without free amalgamation ([G], Section 2) |
| S10 merging (YBK, Claim E.4) | one point z\* that is Q-right of every first entry and a twin of every second entry | the lemma holds (binary: the note, Lemma `lem:merging`; every arity: [E2], Corollary 2.9); its hypothesis **fails in general** (Section 2.3) |
| S11 slice replacement, chosen twin | squares sq(p, p_0; z, z') with (z, z') a twin pair | holds: binary, Lemma 2.2; every arity, (F6) |
| S11, S13 slice replacement, prescribed z' | squares sq(p, p_0; z, z') where z' has the type of z over P only | holds with an extra hypothesis: binary with (b) (Theorem 3.4 and Lemma 2.1 (c)); every arity with Ramsey and (H2)_3 (Corollary 3.10 (b)). With (H2)_2 only it needs (M1) |
| S12 separating function | G_T-invariant f on Q, zero on C | holds ((F4)) |
| S13 HEX Lemma 4.3 | all atoms moved into prescribed far cuts | **fails in general** (Section 2.3) |
| S14 HEX Section 5 | the type over T of a mixed tuple depends only on the retained entry | formal part holds ([T], Lemma 6.13); the independence claim **fails in general** (Section 2.3) |

### 2.3 Why the normal forms are not available

**S10 (merging).** For pairs, the partners of the second entries of v are all the first entries of v. So the point z\* of the note, Lemma `lem:merging` (at position 2), must be Q-right of every first entry of v: the set of the first entries must have a common second entry. This fails for vectors of Ramsey structures:
- In M_5 ([F], Section 3.1), Q = Q_1 (distance 1): two points at distance 3 or more have no common neighbour at distance 1, since (1, 1, 3) is not a metric triangle. Balanced vectors with such first entries exist (for example the octagon of [E1], Section 2, has first entries at distance 4 in U_4; the same configuration lies in M_5).
- In the random ordered triangle-free graph, Q = the increasing edges: two adjacent first entries have no common neighbour. YBK remove such pairs first (relational conflicts, Lemma E.3); this uses free amalgamation.
- For A_1 (not Ramsey) the demands on z\* contradict each other already over two partners ([G], Proposition 3.1).

**S13 (HEX Lemma 4.3).** HEX moves every atom to the top of a prescribed cut of T, far from its old place, and keeps only its type over S and its partners. This needs a free choice of the place of a new point in the order and of its relations to the points between. For example, in T2 (the partial order with a linear extension) an atom cannot be moved far in `<` without new relations of ⊏; [G], Theorem 4.5 moves atoms only directly above their old place. So the normal form of S13 is replaced by a different normal form for each structure ([G], Theorems 4.4 to 4.6; [E1], Theorem 3.6; [F], Theorems 5.7 and 5.10).

**S14 (independence).** For pairs, the claim needs, for each tuple a = (x, y) of the normal form u, a pair (a, (x°, y°)) in a duo orbit such that the type of (x°, y) over T depends only on y, the type of (x, y°) over T depends only on x, and the type of (x°, y°) over T is the same for all tuples a. HEX gets this from twins that are free from T. In A_1 no such normal form exists ([G], Proposition 3.2). For a Ramsey structure, the claim is again a normal form, and its simplest form ("all tuples of u lie in one G_T-orbit", [E1], Lemma 1.4) is equivalent to the main step ([E1], Proposition 1.1).

So the step that the technique cannot do in general is the construction of a normal form. For pairs, Sections 3 and 4 make the required statement precise.

---

## 3. Squares and the complex K(Q)

**Proposition 3.1 (the two parts of (MS2)). PROVED.** BLin_F(Q) = Cog_F(Q) holds if and only if (Sq) and (Span) hold:
- (Sq) every square of Q is in C;
- (Span) N_sq = N.

*Proof.* By Lemma 2.1 (a), every cog is a square. Squares are balanced. So C ⊆ N_sq ⊆ N. ∎

**Proposition 3.2 (squares and the complex K(Q)). PROVED.** There is a linear isomorphism from N / N_sq onto H_1(K(Q); F). In particular, (Span) holds if and only if H_1(K(Q); F) = 0. This holds for every homogeneous structure with a linear order, of any arity.

*Proof. The proof defines maps in both directions with the help of chosen common neighbours, and checks that they are inverse modulo squares and boundaries.* We use oriented edges [x, x'] of K(Q), with [x', x] = -[x, x'] and [x, x] = 0, and ∂[x, x', x''] = [x', x''] - [x, x''] + [x, x'] for a 2-simplex.

*From vectors to cycles.* For every y in Q_2 fix a point x_y in L(y). For v in N put Ψ(v) = sum over (x, y) of v(x, y) [x, x_y]. Each [x, x_y] is an edge of K(Q), since y is a common neighbour. The boundary of Ψ(v) is sum over (x, y) of v(x, y) (x_y - x) = sum_y c_y x_y - sum_x r_x x, where r_x and c_y are the row and column sums of v. They are 0. So Ψ(v) is a 1-cycle. Let s = sq(x, x'; y, y'). Then Ψ(s) = ([x, x_y] - [x', x_y]) - ([x, x_y'] - [x', x_y']). The set {x, x', x_y} has the common neighbour y, so [x, x_y] - [x', x_y] = [x, x'] - ∂[x, x', x_y]. In the same way [x, x_y'] - [x', x_y'] = [x, x'] - ∂[x, x', x_y']. So Ψ(s) is a boundary. Hence Ψ induces a linear map Ψ' from N / N_sq to H_1(K(Q); F).

*From cycles to vectors.* For every edge {x, x'} of K(Q) fix a common neighbour y(x, x') and put Φ[x, x'] = (x, y(x, x')) - (x', y(x, x')). Another choice y' changes Φ[x, x'] by the square sq(x, x'; y, y'). Let ζ be a 1-cycle. The coefficient of x in ∂ζ is 0, and this coefficient is (up to the sign) the row sum of Φ(ζ) at x. Every column of Φ(ζ) gets the coefficients +a and -a from each edge. So Φ(ζ) is in N. For a 2-simplex {x, x', x''} with a common neighbour y, choose y for its three edges; then Φ(∂[x, x', x'']) = 0. Other choices change this by squares. Hence Φ induces a linear map Φ' from H_1(K(Q); F) to N / N_sq.

*The maps are inverse.* Ψ(Φ[x, x']) = [x, x_y] - [x', x_y] with y = y(x, x'), which is [x, x'] minus a boundary, as above. So Ψ' Φ' is the identity. For v in N, choose y as the common neighbour of {x, x_y}. Then Φ(Ψ(v)) = sum over (x, y) of v(x, y) ((x, y) - (x_y, y)) modulo squares, and this is v - sum_y c_y (x_y, y) = v. So Φ' Ψ' is the identity. ∎

**Lemma 3.3 (cone). PROVED.** Suppose that every finite subset of Q_1 has a common neighbour in Q_2: for every finite X ⊆ Q_1 there is a point c with (x, c) in Q for all x in X. Then (Span) holds. More precisely, let v be in N, let c be a common neighbour of the first entries of v, and for every second entry y of v fix a first entry x_y with v(x_y, y) ≠ 0. Then

    v = sum over (x, y) of v(x, y) sq(x, x_y; y, c),

where the terms with y = c or x = x_y are 0.

*Proof. The proof adds the zero vectors that come from the row sums and the column sums.* The right side is sum v(x, y) [(x, y) - (x_y, y) - (x, c) + (x_y, c)]. The second part is sum_y c_y (x_y, y) = 0. The third part is sum_x r_x (x, c) = 0. The fourth part is sum_y c_y (x_y, c) = 0. So the right side is v. If y = c, the four pairs (x, y), (x_y, y), (x, c), (x_y, c) cancel in pairs. ∎

**Theorem 3.4 (binary structures). PROVED, with (F1), (F3) CITED.** Let A be binary with (H1) and (MS1\*) (for example with (H2)_2). Let Q be an orbit of increasing pairs. Assume:
- (b) for all distinct x, x' in Q_1 and all y, y' in R(x) ∩ R(x') there are points y = y_0, y_1, ..., y_k = y' in R(x) ∩ R(x') such that every (y_(i-1), y_i) is a twin pair.

Then (Sq) holds. So BLin_F(Q) = Cog_F(Q) if and only if H_1(K(Q); F) = 0. Moreover, (b) holds if A has (H1) and (H2)_3.

*Proof. The proof splits a square into squares with a twin pair, and uses primitivity over two points for (b).* Let sq(x, x'; y, y') be a square with x ≠ x'. Take the chain of (b). Every (x, y_i) and (x', y_i) is in Q. So sq(x, x'; y, y') is the sum of the squares sq(x, x'; y_(i-1), y_i), where we drop the terms with y_(i-1) = y_i. By Lemma 2.2, each of them is in C. This proves (Sq). The equivalence follows from Propositions 3.1 and 3.2.

Now assume (H2)_3. Let x ≠ x' be in Q_1 with Θ = R(x) ∩ R(x') not empty. The set Θ is one G_{x,x'}-orbit: for y, y'' in Θ, the map that fixes x and x' and sends y to y'' preserves the types of all pairs, so it extends to an automorphism (the note, Lemma `lem:binary`). Let E be the equivalence relation on Θ that is generated by the twin pairs inside Θ. It is G_{x,x'}-invariant, since G maps twin pairs to twin pairs. It is not equality: by (H1) and the note, Lemma `lem:switches-exist`, the orbit of a point y of Θ has a duo orbit; it contains a pair (y, y'') where y'' is a switch of y over {x, x', y}; the switch fixes x and x', so y'' is in Θ, and y'' ≠ y. By (F1) with k = 3, G_{x,x'} is primitive on Θ. So E = Θ × Θ. This is (b). ∎

The same holds with the positions exchanged: with the chains of (b) in L(y) ∩ L(y'), and with the complex on Q_2 of the finite sets that have a common first entry. By Proposition 3.2 and its mirror image, the two complexes have the same first homology.

**Corollary 3.5 (cone, binary). PROVED.** Let A be binary with (H1), (MS1\*) and (b) (for example with (H2)_3). If every finite subset of Q_1 has a common neighbour in Q_2, then BLin_F(Q) = Cog_F(Q).

*Proof.* Theorem 3.4 and Lemma 3.3. ∎

Section 3.1 below applies Corollary 3.5 to the five structures of [F].

### 3.1 Five Ramsey structures of [F]

The structures PL, PG, 2P, GL and L3 are defined in [F], Sections 3.2 and 3.4. They are binary. Their ages are given by axioms on at most three points: each of the relations P, P_1, P_2 is a strict partial order, each of `<` and L is a linear order, P ⊆ `<` (in PL, PG), P_1 ⊆ `<` and P_2 ⊆ L (in 2P), and E is a graph (in PG, GL). Their ages are Ramsey classes (CITED in [F], Section 3.2, from M. Bodirsky, *New Ramsey classes from old*; not used below). Each age is a strong amalgamation class ([F], Sections 3.2 and 3.4; the reducts amalgamate separately on the same set). So each structure has (H1) ([R], Lemma 3.2 (c)) and one orbit of points.

A *twin type* is a structure t on two points u < v such that, for every structure c on two points 0 < 1 of the age, the structure on x < u < v with c on (x, u), c on (x, v) and t on (u, v), and the structure on u < v < x with c on (u, x), c on (v, x) and t on (u, v), are in the age ([F], Section 2).

**Lemma 3.6 (twin types give twin pairs; cf. [F], Lemma 2.1). PROVED, with [R], Lemma 3.2 (b) CITED.** Let A be binary, with an age that is a strong amalgamation class determined by its structures with at most three points. Let X be a finite set, and let y ≠ y' be points with the same type over X such that the structure on {y, y'} is a twin type. Then (y, y') lies in a duo orbit of the G_X-orbit of y. In particular (y, y') is a twin pair.

*Proof. The proof builds a switch of y over a given finite set by one new point.* Let D be a finite set that contains X and y. Let B be the structure on D and a new point p in which p has the relations of y to every point of D other than y, the structure on {y, p} is the structure on {y, y'}, and p lies directly above y in the order of D if y < y' (directly below y otherwise). Every substructure of B with at most three points is in the age: if it does not contain p, it is a substructure of A; if it contains p and not y, it is a copy of a substructure of A with y in place of p; if it is {y, p}, it is a twin type; if it is {x, y, p}, it is one of the two structures of the definition, because no point of D lies between y and p. So B is in the age. By the extension property ([R], Lemma 3.2 (b)), some point y'' of A realises B over D. The map that fixes D minus {y} and sends y to y'' preserves the types of all pairs and the order. It extends to an automorphism π (the note, Lemma `lem:binary`). So y'' with π is a switch of y over D. The map that fixes X and sends (y, y'') to (y, y') also preserves all pair types, since y'' and y' both have the type of y over X and the structures on {y, y''} and {y, y'} agree. So (y, y'') lies in the G_X-orbit of (y, y'). By the note, Lemma `lem:duo-orbit-one-pair` (with S = X), this orbit is a duo orbit. For a finite set D that does not contain X, use D ∪ X. So the G-orbit of (y, y') also contains a switch of y over every finite set, and (y, y') is a twin pair. ∎

**Corollary 3.7 (the claim for d <= 2 for PL, PG, 2P, GL, L3). PROVED.** Let A be one of PL, PG, 2P, GL, L3, and let F be a field. Then BLin_F(Q) = Cog_F(Q) for every orbit Q of increasing points or pairs. So the claim of Conjecture 2.27 holds for A, for d <= 2 and F.

*Proof. The proof checks the hypotheses of Corollary 3.5: every pair type is a twin type, and every orbit of pairs has a cone.*

*Step 1: every structure on two points is a twin type.* Let t be on (u, v) and c on (x, u) and on (x, v). The axioms on pairs hold, since c and t are in the age. Let R be one of the transitive relations (P, P_1, P_2, `<`, L), and let R(p, q) and R(q, r) hold with {p, q, r} = {x, u, v}. If q = x, then R(u, x) and R(x, v), or R(v, x) and R(x, u). But R(u, x) holds if and only if R(v, x) holds, since c is on both pairs. So R(v, x) and R(x, v) hold, or R(u, x) and R(x, u) hold. This contradicts the asymmetry of R. If q is u or v, then the conclusion R(p, r) concerns x and one of u, v, and it holds because x is related to u and to v in the same way. The two inclusions (P ⊆ `<`, P_2 ⊆ L) concern pairs only. So the structure is in the age. ([F], Section 7.1 also COMPUTED that all structures on two points are twin types.)

*Step 2: (MS1\*), (H2)_1 and (b).* Let X be a finite set and Θ a G_X-orbit of points. Two distinct points of Θ have the same type over X, so by Step 1 and Lemma 3.6 they form a pair in a duo orbit of Θ, and their difference is a cog. The differences span BLin_F(Θ). So BLin_F(Θ) = Cog_F(Θ). For X empty and for X = {z} this gives the claim for orbits of points and (MS1\*). For X = {x, x'} with x, x' in Q_1, the set R(x) ∩ R(x') is one G_X-orbit (the proof of Theorem 3.4), and two of its points form a twin pair by Lemma 3.6. This is (b) with chains of length 1.

*Step 3: cones.* Let Q be an orbit of pairs, and let q be the structure of its pairs (x, y). Let X be a finite subset of Q_1 (any finite set of points). Let c be a new point above all points of X in `<`. For each relation, relate c to every x in X as q relates x to y: for a partial order P (or P_1), c is above all of X if q has P(x, y), and c is incomparable with all of X otherwise; for the linear order L, c is above all of X in L if q has L(x, y), and below all of X otherwise; for P_2 (which lies inside L), c is above all of X in P_2 if q has P_2(x, y), below all of X in P_2 if q has P_2(y, x), and incomparable otherwise; for E, c is adjacent to all of X or to none, as in q. The axioms on three points hold: c is an extreme element of each order, it is a greatest or least element of P, P_1, P_2 or incomparable with all points, and these choices respect P ⊆ `<` and P_2 ⊆ L, because q respects them. So the structure on X and c is in the age, and by the extension property some point c of A realises it. It is a common neighbour of X in Q_2.

By Corollary 3.5, BLin_F(Q) = Cog_F(Q). By the note, Theorem `thm:criterion` (which needs only (H1)), the claim holds for d <= 2. ∎

The structures T1[c], T2, T3 of [G] satisfy the hypotheses of Corollary 3.5 in the same way. For them the claim is known for every d ([G], Corollary 4.8).

### 3.2 A structure without cones: the partial order with a triangle-free graph

Let PK be the homogeneous structure whose age is the class of all finite structures (X; ⊏, E, <) such that ⊏ is a strict partial order, `<` is a linear order that extends ⊏, and E is a graph with no triangle. It is binary, and its age is given by axioms on at most three points. Its age is a Ramsey class (CITED: [F], Section 3.2, quotes M. Bodirsky, *New Ramsey classes from old*, Corollary 1.8, for "C_1 ∧ C_2" with C_1 the linearly extended posets and C_2 the K_n-free graphs; I did not read this paper; the Ramsey property is not used below). Its age is a strong amalgamation class (the two reducts amalgamate separately on the same set, as in [F], Section 3.2; triangle-free graphs have free amalgamation). So PK has (H1) and one orbit of points.

For an orbit Q of pairs whose structure q contains an edge, two adjacent points of Q_1 have no common neighbour in Q_2 (it would give a triangle). So Lemma 3.3 does not apply. A normal form of the kind of YBK makes a cone.

**Proposition 3.8 (the claim for d <= 2 for PK). PROVED, with the facts above CITED.** For every orbit Q of increasing pairs of PK and every field F, BLin_F(Q) = Cog_F(Q). So the claim of Conjecture 2.27 holds for PK, for d <= 2.

*Proof. The proof checks (MS1\*) and (b) with Lemma 3.6, and then replaces the first entries by points that are pairwise not adjacent, so that a cone exists.*

*Step 1: twin types.* A structure t on two points is a twin type if and only if it has no edge. If t has an edge, take c with an edge: the three points form a triangle. If t has no edge, no triangle can appear, and the partial order and the order behave as in Step 1 of Corollary 3.7.

*Step 2: chains of twin pairs.* Let X be finite, and let y ≠ y' have the same type over X. If y and y' are not adjacent, (y, y') is a twin pair over X by Lemma 3.6. Suppose they are adjacent. Let B be the structure on X ∪ {y, y'} and a new point p, where p lies directly above y in `<`, has the relations ⊏ of y to all points of X, is incomparable with y and with y', is adjacent exactly to the neighbours of y in X, and is not adjacent to y or y'. The relation ⊏ stays transitive: a chain through p is a chain through y with p in place of y, and a chain y ⊏ a ⊏ p or y' ⊏ a ⊏ p (or the reverse) with a in X would give y ⊏ a ⊏ y, since a ⊏ p if and only if a ⊏ y, and y' has the type of y over X. The order `<` extends ⊏, because no point lies between y and p. There is no triangle: the neighbours of p have the common neighbour y, so they are pairwise not adjacent. So B is in the age, and p is realised in A by the extension property. Then (y, p) and (p, y') have no edge, and p has the type of y over X. By Lemma 3.6, both are twin pairs over X. So any two points of a G_X-orbit are joined by a chain of at most two twin pairs over X, inside the orbit. As in Step 2 of Corollary 3.7, this gives the claim for orbits of points, (MS1\*), and (b).

*Step 3: orbits without an edge.* If q has no edge, Step 3 of Corollary 3.7 gives a cone (c is adjacent to no point), and Corollary 3.5 applies.

*Step 4: orbits with an edge; the normal form.* Let q have an edge, and let v be in N. We replace the first entries of v one after the other. Let x be the next first entry, and let P be the set of its partners at position 1 (the second entries y with v(x, y) ≠ 0). All points of P are adjacent to x, so P has no edge. Let x' be a new point directly above x in `<`, with the relations ⊏ of x to all current atoms, incomparable with x, adjacent exactly to the points of P, and not an atom. As in Step 2, this structure is in the age. The pair (x, x') has no edge, so it is a twin pair (Lemma 3.6). Every (x', y) with y in P has the structure of (x, y): the relations ⊏ and E are copied, and y > x' since y > x. By Lemma 2.1 (c) at position 1 and Lemma 2.2 at position 1, replacing x by x' at position 1 changes v by a combination of squares with the twin pair (x, x'), so by an element of C. The point x' occurs only at position 1, and it is adjacent only to second entries. After all first entries are replaced, we have v' with v - v' in C, and the first entries of v' are pairwise not adjacent: a later point x'_2 is adjacent only to second entries, and an earlier point x'_1 is not a second entry.

*Step 5: the cone.* Let c be a new point above all atoms in `<`, adjacent exactly to the first entries of v'. If q has x ⊏ y, let c be above every atom that is below or equal to a first entry of v' in ⊏, and incomparable with the other atoms; otherwise let c be incomparable with all atoms. There is no triangle, since the first entries are pairwise not adjacent. The relation ⊏ is transitive, since the set of the points below c is closed downwards. The order `<` extends ⊏, since c is the greatest point. So c exists. It is a common neighbour of the first entries of v' in Q_2. By Lemma 3.3, v' is in N_sq. By Theorem 3.4 and Step 2, every square is in C. So v' is in C, and v is in C. ∎

The proof uses the triangle-free graph only through two facts: a new point can be made non-adjacent to given points, and the neighbours of a point carry no edge. This is the place of YBK, Lemma E.3 (unrelated twins) and Claim E.4 (the common atom). The partial order is handled by copying the relations of the replaced point.

### 3.3 Arity 3 or more

**Proposition 3.9 (squares that are not cross-orbit). PROVED, with (F1), (F6) CITED.** Let the age of A be a Ramsey class, and let A have (H1) and (H2)_3. Let sq(x, x'; y, y') be a square of Q such that y and y' have the same type over {x, x'}. Then sq(x, x'; y, y') is in C. The same holds if x and x' have the same type over {y, y'}.

*Proof. The proof joins y to y' by a chain of generic twins over {x, x'}, using primitivity of G_{x,x'}, and applies [E2], Corollary 2.7.* By [E2], Lemma 2.2 (a) and (b) (Ramsey and (H1)), y has a G_y-invariant twin type q_y. For z = g y with g in G put q_z(D) = g(q_y(g^(-1) D)); this does not depend on g, and g q_z(D) = q_(g z)(g D) for all g in G ([E2], Definition 2.1 and the remark after it, with S empty). Let Θ be the set of the points with the type of y over {x, x'}. It is one G_{x,x'}-orbit, and it contains y'. For z, z' in Θ write z ~ z' if z' is in q_z({x, x', z}) or z is in q_(z')({x, x', z'}). The points of q_z({x, x', z}) are switches of z over {x, x', z} ([E2], Definition 2.1 (t2)), so they lie in Θ. The relation ~ is G_{x,x'}-invariant. The equivalence relation that it generates on Θ is not equality, since q_y({x, x', y}) is not empty and does not contain y. By (F1) with k = 3, G_{x,x'} is primitive on Θ. So y and y' are joined by a chain z_0 = y, ..., z_n = y' in Θ with z_(k-1) ~ z_k for every k. These are the conditions (c1) and (c2) of [E2], Corollary 2.7, with S empty, z = y and P = {x, x'}. The vector w = x - x' lies in BLin_F(L(y)), which is Cog_F(L(y)) by (F1) with k = 2. By [E2], Corollary 2.7, I_y(w) - I_y'(w) = sq(x, x'; y, y') is in C. For the second claim exchange the positions. ∎

**Corollary 3.10. PROVED.** Let the age of A be a Ramsey class, and let A have (H1) and (H2)_3.
(a) BLin_F(Q) = Cog_F(Q) if and only if every cross-orbit square is in C and H_1(K(Q); F) = 0.
(b) Slice replacement with a prescribed point holds for pairs: let v be in N, z an atom at position 2 with slice w and partners P, and z' a point outside P ∪ {z} with the type of z over P. Then v - (I_z(w) - I_z'(w)) is balanced and I_z(w) - I_z'(w) is in C. The same holds at position 1. (This is the statement G2b of [E2], Section 1.6, for m = 2 and S empty.)

*Proof.* (a) Propositions 3.1, 3.2 and 3.9. (b) By Lemma 2.1 (c), I_z(w) - I_z'(w) is a combination of squares sq(p, p_0; z, z'). The point z' has the type of z over {p, p_0}, so Proposition 3.9 applies. ∎

For binary structures with (b), Corollary 3.10 (b) holds for every z' outside P ∪ {z} with (p, z') in Q for all p in P, by Lemma 2.1 (c) and Theorem 3.4.

### 3.4 The counterexamples

**Remark 3.11 (the two ways to fail). PROVED, with [G], Proposition 1.3, [G], Proposition 5.4, [E2], Proposition 1.1 and [R], Proposition 8.3 CITED.**
- A_1 (a circular order with a linear order): (Span) holds, by Lemma 3.3, since Q = binom(A_1, 2) is the only orbit of pairs and every finite set has a point above it. (Sq) fails: an odd square is not in C ([G], Section 1.3). An odd square sq(a, a'; b, b') is cross-orbit: C(a, a', b) and C(a, a', b') differ, and C(a, b, b') and C(a', b, b') differ (if the cyclic sequence is a, b, a', b', then C(a, b, b') holds and C(a', b, b') does not). A_1 has (H2)_3 (COMPUTED in [G], Section 10.6). So Proposition 3.9 would apply, except for the Ramsey property.
- A_3 in characteristic 2 and A_4 in every characteristic: (Sq) fails ([R], Proposition 8.2; [G], Proposition 5.4 (c); [E2], Proposition 1.1).
- A_2 (a local order with a linear order; binary): (Span) fails. By [R], Proposition 8.3, the function φ_T is 0 on every square of O_+ and -1 on the hexagon h, which is balanced. So h is not in N_sq, and H_1(K(O_+); F) is not 0 (Proposition 3.2). In K(O_+) the three edges of a cyclic triangle are present, but the triangle is not a simplex ([G], Proposition 3.3).

So the two conditions of Proposition 3.1 are independent of each other: A_1 satisfies (Span) and not (Sq).

---

## 4. The Ramsey property: invariant obstructions and named points

### 4.1 No invariant obstruction

The *graph* Γ_Q is the bipartite graph with the left vertices Q_1, the right vertices Q_2 (a point of Q_1 ∩ Q_2 gives two vertices) and the edges (x, y) in Q. A vector of Lin_F Q is a 1-chain of Γ_Q, and it is balanced if and only if it is a 1-cycle.

**Lemma 4.1 (no invariant linear function). PROVED, with (F5) CITED.** Let the age of A be a Ramsey class, and let A have (H1) and (H2)_2. Let φ be a linear function on BLin_F(Q) such that φ(g v) = φ(v) for all g in G and v in BLin_F(Q). Then φ = 0.

*Proof. The proof writes every balanced vector as a combination of short cycles through one edge each, chosen by a G-invariant rule; by invariance φ has one value on all these cycles; the coefficients add up to 0.*

*Step 1: Γ_Q is connected and has finite diameter.* "Lying in one connected component" is a G-invariant equivalence relation on Q. By (H2)_2 it is J-equality for a set J of positions. For x in Q_1, the set R(x) is infinite by (H1), and all pairs (x, y) with y in R(x) lie in one component. So 2 is not in J. In the same way 1 is not in J. So J is empty, all edges lie in one component, and Γ_Q is connected. The distance between two vertices depends only on the G-orbit of the two points. There are finitely many such orbits. So there is k such that any left vertex and any right vertex are joined by a walk with 2k + 1 edges (a walk can be made longer by 2 by going back and forth along its last edge).

*Step 2: walks as chains.* A walk from a left vertex u_0 to a right vertex w_(k+1) is a tuple (u_0, w_1, u_1, ..., u_k, w_(k+1)) with (u_(i-1), w_i) and (u_i, w_i) in Q. Its chain is the sum of the (u_(i-1), w_i) minus the sum of the (u_i, w_i). Its row sums are 1 at u_0 and 0 elsewhere. Its column sums are 1 at w_(k+1) and 0 elsewhere. (Repeated points are allowed; the sums add up.)

A *configuration* for a finite set X is a tuple that consists of a pair (c', c) in Q, a walk from x to c for every x in X ∩ Q_1, and a walk from c' to y for every y in X ∩ Q_2. For a configuration and a pair (x, y) in Q with x, y in X, let

    e(x, y) = (x, y) - (chain of the walk from x) - (chain of the walk to y) + (c', c).

By Step 2, all row sums and column sums of e(x, y) are 0. So e(x, y) is in BLin_F(Q).

*Step 3: an invariant choice.* A *rule* ψ assigns to every finite set X of points one G_X-orbit ψ(X) of configurations for X, such that for X' ⊆ X the configurations of ψ(X), with the walks of the points of X minus X' deleted, lie in ψ(X'). The set of the rules is a closed subset of the product over all X of the finite sets of G_X-orbits of configurations for X (finite by oligomorphy, since the length of a configuration is bounded in terms of |X|). So it is compact. It is not empty: for finitely many sets X_1, ..., X_r, take one configuration for their union (Step 1) and its restrictions. The group G acts on the rules by (g ψ)(X) = g(ψ(g^(-1) X)). The action is continuous, by the argument of [E2], Lemma 2.2 (b). By (F5), there is a G-invariant rule ψ.

*Step 4: the computation.* Let v be in BLin_F(Q), let X be the set of its atoms, and take a configuration in ψ(X). Then

    sum over (x, y) of v(x, y) e(x, y) = v - sum_x r_x (chain of the walk from x) - sum_y c_y (chain of the walk to y) + (sum of all coefficients) (c', c) = v,

since all row sums r_x and column sums c_y of v are 0. For a pair (x, y) of v, the vector e(x, y) depends only on the restriction of the configuration to {x, y}, which lies in ψ({x, y}). Two configurations in ψ({x, y}) differ by an element of G_{x,y}, so φ(e(x, y)) does not depend on the choice. Since ψ is G-invariant, ψ({g x, g y}) = g ψ({x, y}), so φ(e(g x, g y)) = φ(e(x, y)). Since Q is one orbit, φ(e(x, y)) is a constant κ. Hence φ(v) = κ · (sum of the coefficients of v) = 0. ∎

**Remark 4.2 (invariant cohomology). PROVED from the cited facts.**
- By [G], Proposition 1.3, an invariant cocycle on triples that is not the coboundary of an invariant function gives a non-zero G-invariant linear function φ_T on the balanced vectors of some orbit of pairs (it is 0 on the cogs). By Lemma 4.1, this cannot happen in a Ramsey structure with (H1) and (H2)_2. So Lemma 4.1 contains H^2(A; F) = 0 for these structures ([G], Corollary 5.2 (a) proves this in all degrees, by a cone).
- Lemma 4.1 is stronger than H^2(A; F) = 0. For A_4 in characteristic 2, H^2(A_4; F) = 0, but φ_T is a G-invariant linear function on the balanced vectors that is not 0 on an odd square ([G], Proposition 5.4 (b), (c): φ_T(g v) = s(v) - φ_T(v), and s(v) = 0 for balanced v). By Lemma 4.1, A_4 is not a Ramsey structure (this is known, [G], Section 7). In characteristic different from 2, φ_T is invariant only under the subgroup Aut(A_1) of index 2. In a Ramsey structure, G has no proper open subgroup of finite index ([G], Section 5.1, last paragraph), so obstructions of this kind are excluded as well.
- So, for pairs, "the invariant cohomology vanishes" in the strongest form (no G-invariant linear function on BLin_F(Q) at all) holds for every structure of (MS2). It is not known to be enough. By (F4), if BLin_F(Q) ≠ Cog_F(Q), there is a function f on Q that is 0 on the cogs and not 0 on some balanced vector, and f is invariant under G_T for a finite set T. By Lemma 4.1, its restriction to BLin_F(Q) is not G-invariant: the named points T are essential. In A_1 the obstruction f_p(a, b) = [C(p, a, b)] is G_p-invariant, and on the balanced vectors whose atoms do not contain p it does not depend on p ([G], Proposition 3.2, and [R], Lemma 2.4 (c)): there the named point is not essential, and indeed φ_T is G-invariant. For a Ramsey structure, the question is whether named points can always be removed. Section 4.2 makes this precise.

### 4.2 Removing named points one at a time

In this section m is any length; we need only m = 2. Q is an orbit of increasing m-tuples, N = BLin_F(Q), C = Cog_F(Q).

**Definition.** Let T' be a finite set and t a point outside T'. An *invariant extension of t over T'* is a map p from the finite sets X of points to sets of points such that: (i) p(X) is one G_{T' ∪ X}-orbit of points outside T' ∪ X; (ii) if X ⊆ X', then p(X') ⊆ p(X); (iii) p(g X) = g p(X) for all g in G_{T'}; (iv) t is in p(∅). (This is an invariant cone over T' in the sense of [G], Section 5.1, that starts at the type of t.) We say that t is *p-generic over X* if t is in p(X).

**Lemma 4.3 (invariant extensions exist). PROVED, with (F5) CITED.** Let the age be a Ramsey class and let A have (H1). Then every point t outside a finite set T' has an invariant extension over T'.

*Proof. The proof is the proof of [G], Corollary 5.2 (a), with the closed condition (iv) added.* The maps with (i), (ii) and (iv) form a closed subset of a product of finite sets, so a compact space. It is not empty: for finitely many sets X_1, ..., X_r, (H1) gives a point t' in the G_{T'}-orbit of t outside T' and all X_j; put p(X) = G_{T' ∪ X} t' for these sets. The group G_{T'} acts continuously by (g p)(X) = g p(g^(-1) X), and it is extremely amenable (F5). A fixed point satisfies (iii). ∎

**Property P(T).** For a finite set T: every G_T-invariant function f : Q -> F whose linear extension is 0 on C is 0 on N.

**Property ML(T', t).** For every v in N there are u in N with u - v in C and an invariant extension p of t over T' such that t is p-generic over the set of the atoms of u.

**Lemma 4.4 (named points one at a time). PROVED, with (F4) CITED.** Let the age be a Ramsey class and let A have (H1).
(a) N = C if and only if P(T) holds for every finite set T.
(b) P(∅) holds.
(c) Let T = T' ∪ {t} with t outside T'. If P(T') and ML(T', t) hold, then P(T) holds.
(d) So N = C if and only if ML(T', t) holds for every finite set T' and every point t outside T'.

*Proof. The proof moves the named point t to a generic place by an invariant extension, and uses the induction hypothesis for the function that it gives.*
(a) If N = C, P(T) is trivial. If v is in N and not in C, (F4) gives a G_T-invariant f, with T the set of the atoms of v, that is 0 on C and not 0 at v. So P(T) fails.
(b) A G-invariant function on Q is constant, since Q is one orbit. A constant c gives c · (sum of the coefficients), which is 0 on N.
(c) Let f be G_T-invariant and 0 on C. For s in the G_{T'}-orbit of t let f_s = σ f, where σ in G_{T'} maps t to s and (σ f)(b) = f(σ^(-1) b). This does not depend on σ, since f is G_T-invariant. Let v be in N, and take u and p as in ML(T', t). Define f* on Q by f*(a) = f_s(a) for any s in p(a), where p(a) means p of the set of the entries of a. This does not depend on s: two points of p(a) differ by some h in G_{T' ∪ a}, and f_(h s)(a) = (h σ f)(a) = f_s(h^(-1) a) = f_s(a). By (ii), for every vector u' and every s in p(atoms of u'), f*(u') = f_s(u'). The function f* is G_{T'}-invariant: for g in G_{T'}, p(g a) = g p(a) by (iii), and f_(g s)(g a) = f_s(a). It is 0 on C: for a cog c with atoms E, f*(c) = f_s(c) for s in p(E), and f_s = σ f is 0 on C, because C is G-invariant. By P(T'), f* is 0 on N. Since t is in p(atoms of u), f(u) = f_t(u) = f*(u) = 0. Since u - v is in C, f(v) = f(u) = 0.
(d) If ML holds always, (b) and (c) give P(T) for all T by induction on |T|, and (a) gives N = C. Conversely, if N = C, take u = 0 and any invariant extension (Lemma 4.3). ∎

**Remark 4.5.**
- ML(T', t) is a normal form, like G1 of [G] ([E1], Proposition 1.1), but it concerns one point t at a time: the atoms of u must be generic for t over T'; their relations to the points of T' are free. HEX needs all of T at once (S14).
- **Binary structures. PROVED.** If A is binary, then t is p-generic over X if and only if t is p-generic over {x} for every x in X. *Proof.* If t is in p({x}) for all x, then t and a point s of p(X) have the same 1-type and the same pairs with every point of T' ∪ X (both lie in p({x}), which is one G_{T' ∪ {x}}-orbit). Since A is binary, some h in G_{T' ∪ X} maps s to t (the note, Lemma `lem:binary`). So t is in p(X). The converse is (ii). ∎ So, for binary A, ML(T', t) asks: move every atom z of v, modulo cogs, to a place where the pair (t, z) has the type that p prescribes for the type of z over T'.
- For pairs, ML can be reduced to short cycles in binary structures: by Step 4 of the proof of Lemma 4.1 (with any configuration, not an invariant one), every balanced vector is a combination of cycles e(x, y) of length at most 4k + 4. In a binary structure, if each e(x, y) is equivalent modulo C to a vector whose atoms are p-generic for one fixed p, then so is v (genericity is pointwise). For T' empty this is a finite problem: there are finitely many types of a point t together with a cycle of bounded length. I did not carry out this test.

---

## 5. The missing statements

For pairs the technique needs a normal form; Sections 3 and 4 give its precise forms. The table lists what is missing for a structure as in (MS2) (Ramsey, (H1), (H2)_2), and what would be needed in addition.

| Statement | Needed for | Necessary for (MS2)? | Known sufficient conditions | Status for all structures of (MS2) |
|---|---|---|---|---|
| (M1) for distinct x, x' and points y, y' with the same type over {x, x'}: a chain of twin pairs (generic twins, in arity 3 or more) from y to y' among the points with this type | (Sq) for the squares that are not cross-orbit | no (only through (Sq)) | (H2)_3 (Theorem 3.4, Proposition 3.9) | OPEN without (H2)_3 |
| (M2) every cross-orbit square is in C | (Sq) in arity 3 or more | yes | none known | OPEN |
| (M3) H_1(K(Q); F) = 0 | (Span) | yes | a cone (Lemma 3.3); a normal form that makes a cone (Proposition 3.8) | OPEN |
| ML(T', t) for all T', t | (MS2), via (F4) | yes (Lemma 4.4) | none known in general | OPEN |

**Why Ramsey, (H1) and (H2) do not seem to give (M1).** (H2)_2 gives primitivity of G_X on its orbits of points only for sets X with at most one point ((F1)). (M1) is primitivity over two points, restricted to twin pairs. The Ramsey property gives invariant twin types ((F6)), so the relation "generic twin" is invariant under G_{x,x'}; it gives no connectivity. This is the gap G3 of [G], Section 8, for a set P with two points. I know no Ramsey structure with (H1) and (H2)_2 in which (H2)_3 fails. (H2) for all lengths is proved in [F], Section 3, for the seven structures there (not checked), and it holds for PK by Step 2 of Proposition 3.8 and [F], Lemma 2.2 (not checked); (H2)_3 is COMPUTED for (Q, <) and the permutation (the note, Remark `rmk:experiment-results` (1)).

**Why they do not seem to give (M2).** A cross-orbit square cannot be changed into a square with a twin pair by one slice replacement over its two partners, because the type over the partners must be kept (Lemma 2.1 (c) and [E2], Lemma 1.2). It must be split through other squares. The only known reason why a square is not a combination of cogs is a cocycle on triples that is invariant, or invariant up to a sign (A_1, A_3, A_4). Lemma 4.1 and Remark 4.2 exclude every such reason in a Ramsey structure. But Lemma 4.1 does not exclude an obstruction that needs named points.

**Why they do not seem to give (M3).** The complex K(Q) depends only on the age: on which finite sets of first entries have a common second entry. The Ramsey property gives fixed points of compact flows, for example a G-invariant cone ([G], Corollary 5.2 (a)). A cone point c has, by invariance, one fixed relation to all points of an orbit; it is a common neighbour in Q_2 only if this relation is the one of Q, that is, only if the cone condition of Lemma 3.3 holds. In M_5 with Q_1, in the triangle-free graph with the edges, and in PK with the edges, the cone condition fails. In these cases (M3) holds, but each known proof builds a normal form by hand (YBK; [F], Theorem 5.7; Proposition 3.8). Lemma 4.1 with Proposition 3.2 shows only that H^1(K(Q); F) has no non-zero G-invariant element.

**Evidence.** No counterexample to (MS2) is known. In particular no Ramsey structure is known in which (M2) or (M3) fails; a failure would be a counterexample to Conjecture 2.27 for d = 2. The tests of [F] (seven binary Ramsey structures, all orbits of pairs, structures with at most 8 points) and of [E2] (two Ramsey structures with a relation of arity 3, all structures with 4 points) test (Sq) and (Span) at the same time and found no failure.

---

## 6. Computations

All commands run in `experiments/local-coefficients` after `cargo build --release --example d2_pairs`, as `RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/d2_pairs ARGUMENTS` (timeouts 600 for `run`). The program is `examples/d2_pairs.rs` (new). It uses only the public library of the crate; no file under `src/` was changed. The theories `pl`, `pg`, `2p`, `gl`, `l3` have the axioms of `examples/ramsey_r4.rs` ([F]); `pk` is PK. The theories `graph`, `triangle-free`, `permutation`, `tournament`, `partial-order` are those of the crate. The outputs are in the scratch folder `agents/d2` under `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/`.

### 6.1 The ages and the hypotheses

`check THEORY HEREDITARY BASE M` prints the numbers of structures with 0, ..., 4 points, the tests of closure under substructures and of one-point amalgamation, the twin types (Section 3.1), and the exact test of primitivity on tuples of the lengths 1, ..., M (`primitive_on_tuples` of the crate).

```
check pk 5 3 2
  structures with 0, ..., 4 points: [1, 1, 4, 49, 1640]
  closed under substructures up to 5 points: true
  one-point amalgamation over bases with at most 3 points: amalgamation true, strong true (138.3 s)
  twin types (2 of 4 structures on two points): the two structures without an edge
  primitivity on tuples of length 1: orbits 1, orbitals 9, exotic None
  primitivity on tuples of length 2: orbits 4, orbitals 1145, exotic None (61.7 s)
check pl 4 2 1:  [1, 1, 4, 42, 960];      twin types 4 of 4; amalgamation true, strong true
check pg 4 2 1:  [1, 1, 4, 56, 2560];     twin types 4 of 4; amalgamation true, strong true
check gl 4 2 1:  [1, 1, 4, 48, 1536];     twin types 4 of 4; amalgamation true, strong true
check l3 4 2 1:  [1, 1, 4, 36, 576];      twin types 4 of 4; amalgamation true, strong true
check 2p 4 2 1:  [1, 1, 8, 294, 38400];   twin types 8 of 8; amalgamation true, strong true (77.8 s)
```

The numbers of structures agree with those of [F], Section 7.1, which agree there with a brute-force count. So the axioms of this program are those of [F]. For PK, the twin types agree with Step 1 of Proposition 3.8, and (H2)_1, (H2)_2 hold by the exact test (Step 2 of Proposition 3.8 proves more).

### 6.2 Cones

`cones THEORY 3` tests, for every orbit of increasing pairs (x, y), whether every structure X of the age with at most 3 points has a point c above X with (x, c) in the orbit for all x in X. Since these ages are determined by structures with at most three points, sets with 2 points decide the question (the complex K(Q) is then the clique complex of its edges); the test with 3 points is a check.

```
pl, pg, gl, l3 (4 orbits each), 2p (8 orbits): cone for all sets with at most 3 points, for every orbit
pk:            orbits 0, 1 (no edge): cone for all sets with at most 3 points
               orbits 2, 3 (edge):    cone for all sets with at most 1 point; no common neighbour for two adjacent points
graph, permutation, tournament, partial-order: cone for all sets with at most 3 points, for every orbit
triangle-free: orbit 0 (no edge): cone; orbit 1 (edge): no common neighbour for two adjacent points
```

This agrees with Step 3 of Corollary 3.7 and with Section 3.2.

### 6.3 The main step for PK

`run pk FIELD N COUNT KIND SEED [ORBITS]` tests the instances (cogs of Q, S) for every orbit Q of pairs, as in [F], Section 1: the generators are the cogs of the pairs of Lemma 3.6 for all choices of twin types at the two positions; an instance is exact if and only if every balanced vector of Q with support in S is a combination of cogs. The status Evans uses the Ramsey property (CITED), the status Certificate uses nothing.

```
run pk 2 4 2000 all 1        (all 1640 structures with 4 points)
  orbits 0, 1, 2, 3: instances 6560, balanced space not zero 40, certificate 6553, Evans 7, counterexample 0, undecided 0
run pk F 6 200 random 7      for F = F_2, F_3, Q (each the same numbers)
  orbit 0: 200 instances, certificate 200
  orbit 1: 200 instances, certificate 145, Evans 55
  orbit 2: 200 instances, certificate 199, Evans 1
  orbit 3: 200 instances, certificate 200
  total per field: 800 instances, balanced space not zero 800, counterexample 0, undecided 0
run pk F 7 200 random 11 2,3   for F = F_2, F_3 (each the same numbers)
  orbit 2: 200 instances, balanced space not zero 200, largest dimension 4, certificate 198, Evans 2
  orbit 3: 200 instances, balanced space not zero 200, largest dimension 4, certificate 200
  counterexample 0, undecided 0
```

`octagon FIELD` tests one instance of the orbit 2 (no relation of the partial order, an edge) in which the cone fails: points x_1 < x_2 < x_3 < x_4 < y_1 < y_2 < y_3 < y_4 with no relation of the partial order, the edges x_1 y_1, x_2 y_1, x_2 y_2, x_3 y_2, x_3 y_3, x_4 y_3, x_4 y_4, x_1 y_4 and the edge x_1 x_3. The balanced vector is the alternating sum of the eight pairs of the cycle; its first entries x_1 and x_3 are adjacent, so they have no common neighbour. The program then builds the window of the proof of Proposition 3.8 (13 points: the eight points, x'_i directly above x_i and adjacent exactly to the partners of x_i, and the cone point c above all points and adjacent exactly to x'_1, ..., x'_4), checks that it is in the age, and checks by linear algebra whether the translates of the cogs inside this window span the balanced space.

```
octagon 2: balanced space of dimension 1 | status Evans | window of the proof (13 points): rank 1, balanced space contained in it: true
octagon 3: the same
octagon q: the same
```

So the octagon is a combination of cogs over F_2, F_3 and Q, with an explicit certificate inside the window that the proof constructs (no Ramsey property used).

All instances are exact. This agrees with Proposition 3.8. The orbits 2 and 3 are the orbits without a cone.

---

## 7. What I checked and what I did not check

- **New and not checked by anyone.** All statements marked PROVED in this report: Remark 1.1, Lemmas 2.1, 2.2, Propositions 3.1, 3.2, Lemma 3.3, Theorem 3.4, Corollary 3.5, Lemma 3.6, Corollary 3.7, Proposition 3.8, Proposition 3.9, Corollary 3.10, Remark 3.11, Lemma 4.1, Remark 4.2, Lemmas 4.3, 4.4 and Remark 4.5. I recommend an independent check, first of Proposition 3.2, Theorem 3.4, Proposition 3.8 and Lemma 4.1.
- **Used as stated, not checked again.** The note: Lemmas `lem:slice-replacement`, `lem:merging`, `lem:unique-positions`, `lem:switch`, `lem:switches-exist`, `lem:duo-orbit-one-pair`, `lem:binary`, `lem:least-supports-coordinates`, Theorem `thm:criterion` and Corollary `cor:degree-one`. [T], Lemma 5.1 and [G], Section 6, item 1 (checked in `proof/02-gaps-check-B.md`, Section 8). [E2], Lemma 2.2, Theorem 2.4, Corollaries 2.5, 2.6, 2.7, 2.9 (checked in `proof/03-example-G2-check.md`). [G], Propositions 1.3, 3.1, 3.2, 3.3, 5.4 and Corollary 5.2; [R], Lemma 3.2 and Propositions 8.2, 8.3. [F], Sections 3.2 and 3.4 for the strong amalgamation of PL, PG, 2P, GL, L3 (not checked; the program confirms one-point amalgamation over bases with at most 2 points, Section 6.1).
- **Cited from papers that I did not read.** EV, Corollary 1.5, Theorem 2.8 and Theorems 1.7, 1.8 (through [T], S12, and [G], Corollary 5.2). The Ramsey property of PL, PG, 2P, GL, L3 and PK (Bodirsky, as quoted in [F], Section 3.2). These are used only to place the structures in the scope of Conjecture 2.27; Corollary 3.7 and Proposition 3.8 do not use them.
- **Metric spaces.** Another agent checks and generalises [F], Theorems 5.7 and 5.10. I did not work on them. In the terms of this report, they prove (M3) for the orbits of M_5 and M_3^c without a cone.
- **Not done.** No search for a structure in which (M1), (M2) or (M3) fails, beyond the tests of [F] and [E2] that this report cites and the tests of PK. No test of ML(T', t) (Remark 4.5). No work on d = 3.
