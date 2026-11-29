# Check B of `proof/02-gaps.md` ([G])

This report checks the following parts of [G]: Section 1.2 (Lemma 1.0, Lemma 1.1, the consequence), Section 1.3 (Proposition 1.3 and the examples after it), Section 5.1 lines 396 to 413 (invariant cones, Lemma 5.1, Corollary 5.2), Section 5.4 (the two examples), and Section 6 items 1 and 2. It also checks Example 2.26 (2) of `experiment.tex`.

Names: [T] = `proof/01-technique.md`, [R] = `proof/04-refutation-nonfree.md`, EV = Evans, arXiv:2603.29606, KPT = Kechris, Pestov, Todorcevic, *Fraïssé limits, Ramsey theory, and topological dynamics of automorphism groups*, 2005 (text in the scratchpad, `dl/kpt/kpt.txt`).
Status words: PROVED (this report gives a complete argument), CITED (with the place), COMPUTED (with the command and the output), OPEN.

Scope (decision of the user): I did not check Corollary 5.2 (c) (T3 is not a Ramsey structure), Propositions 5.3 and 5.4, and the statements on R1, R2 and the dependence on the field.

## 0. Verdicts

| Claim of [G] | Verdict | Note |
|---|---|---|
| Lemma 1.0 (product Ramsey) | correct | Section 1. |
| Lemma 1.1 (switches under (H1)) | correct | (sw1), (sw2), (sw3) are proved word by word. The finiteness of the set of G_D'-orbits of 2m-tuples is used only in Lemma 1.0. It holds in the setting. Section 2. |
| Consequence of Section 1.2 (the criterion) | correct | It is Theorem 6.10 of [T] together with Lemma 1.1 and Lemma 6.11 (i) of [T]. Section 3. |
| Proposition 1.3 and the three examples | correct | Section 4. |
| Lemma 5.1 (a cone kills the cohomology) | correct | Signs checked. The case n = 1 checked. Section 5.2. |
| Corollary 5.2 (a) | correct | Routine details (Y is not empty, the action is continuous) are written out in Section 5.3. "The age is a Ramsey class" gives the hypothesis of EV Theorem 1.7, because the linear order makes every finite substructure rigid. |
| Corollary 5.2 (b) | correct | Section 5.4. |
| Corollary 5.2 (c) | not checked | Out of scope (T3). |
| Corollary 5.2 (d) | correct | With (a): the ages of A_1, A_2, A_3 are not Ramsey classes. This proves Remark 2.28 (1) of the note. Section 5.5. |
| Example 2.26 (2) of the note | correct | Section 6. The task names lines 1343 to 1375; the example is at lines 1591 to 1618. |
| Section 5.4: (H1) is still needed (`paired`) | correct_after_repair | [G] does not check (H2) for `paired` and gives no proof of the failure. Section 7.1 gives both. |
| Section 5.4: (H2) is still needed (Q x Q) | correct_after_repair | [G] does not check (H1) and gives no proof of the failure. Section 7.2 gives both, and the exact citation KPT Corollary 6.8. |
| Section 6, item 1 (degree one) | correct | Section 8.1. |
| Section 6, item 2 (degree one over named points) | correct_after_repair | The implication "(H1) and (H2) up to d give the base case" is correct. The word "exactly" also needs the converse. [G] does not prove it. Lemma 8.2 below proves it. |

I found no false statement.

---

## 1. Lemma 1.0 (product Ramsey)

**Verdict: correct.**

The induction is sound. Two points need care, and both hold.
- N is chosen with N ≥ N'. So [N'] is a subset of [N], and the restriction of chi(e, .) to ([N']^(2))^(m-1) makes sense.
- The induction hypothesis gives 3-subsets H_2, ..., H_m of {1, ..., N'}, which are subsets of {1, ..., N}. For e in [H_1]^(2) and e_i in [H_i]^(2), chi(e, e_2, ..., e_m) = chi'(e_2, ..., e_m), and chi' is constant on the product. So chi is constant on [H_1]^(2) x ... x [H_m]^(2).

The colour set Gamma' of the colouring of [N]^(2) has |Gamma|^(binom(N', 2)^(m-1)) elements, a finite number. So the theorem of Ramsey for pairs applies.

## 2. Lemma 1.1 (existence of switches)

**Verdict: correct.**

**Comparison with Definition 6.1 of [T].** Definition 6.1 asks for automorphisms pi_1, ..., pi_m of A and a tuple b with, for every j:
(sw1) pi_j fixes every element of D other than a_j;
(sw2) pi_j(a_j) = b_j and b_j ≠ a_j;
(sw3) pi_j(b_k) = b_k for every k ≠ j.

Step 3 of [G] gives pi_k = h rho_k h^(-1) with h, rho_k in G_D'. So pi_k is an automorphism of A.
- (sw1): D contains a, so D = D' ∪ {a_1, ..., a_m}. The map pi_k fixes D' because h and rho_k fix D'. For l ≠ k: pi_k(a_l) = h rho_k(alpha_l) = h(alpha_l) = a_l. So pi_k fixes every element of D other than a_k.
- (sw2): pi_k(a_k) = h rho_k(alpha_k) = h(beta_k) = b_k. The points alpha_k = c^k_(j_k) and beta_k = c^k_(j_k') are distinct by (g1), since j_k < j_k'. So b_k ≠ a_k.
- (sw3): for l ≠ k: pi_k(b_l) = h rho_k(beta_l) = h(beta_l) = b_l.

Also S is a subset of D', because S is in D and the entries of a are outside S. So every pi_k is in G_S, as [T] notes after Definition 6.1.

**Step 1 (the grid).** I checked the induction on k.
- For k = 1 the hypothesis says that a is equivalent to a. This is true.
- a_k is not in X. It is not in D' by the definition of D'. It differs from a_l for l > k because a is increasing. It differs from every c^l_j with l < k, because some tuple of the induction hypothesis has c^l_j at position l and a_k at position k, and this tuple is equivalent to a, so its entries are distinct.
- h_(f(k)) fixes X. X contains all c^l_j with l < k and a_(k+1), ..., a_m. So h_(f(k)) maps (c^1_(f(1)), ..., c^(k-1)_(f(k-1)), a_k, ..., a_m) to (c^1_(f(1)), ..., c^k_(f(k)), a_(k+1), ..., a_m). Since h_(f(k)) fixes D', the two tuples are equivalent over D'.
- (H1) is applied to the finite set X and the point a_k outside X.

**Step 3.** The tuples (alpha_1, beta_1, ..., alpha_k, gamma_k, ..., alpha_m, beta_m) and (alpha_1, beta_1, ..., beta_k, gamma_k, ..., alpha_m, beta_m) have the colours chi(..., {j_k, j_k''}, ...) and chi(..., {j_k', j_k''}, ...). Both arguments are in [H_1]^(2) x ... x [H_m]^(2). So the colours agree, and some rho_k in G_D' maps the first tuple to the second. It fixes alpha_l and beta_l for l ≠ k, maps alpha_k to beta_k, and fixes gamma_k. Some h in G_D' maps (alpha_1, ..., alpha_m) to a, by (g2) with f(k) = j_k.

**Where finiteness is used.** The finiteness of the set Gamma of G_D'-orbits of 2m-tuples is used only to apply Lemma 1.0. It holds in the setting (PROVED): by homogeneity, two 2m-tuples u, u' lie in one G_D'-orbit if and only if the map that fixes D' and maps u_i to u'_i (i = 1, ..., 2m) is a well-defined isomorphism between finite substructures. Such an orbit is determined by the isomorphism type of a structure with |D'| + 2m labelled points (some labels may name the same point). The language is finite and relational, so there are finitely many such types. The tuples in Step 2 may have entries in D'; this does not matter.

**The last sentence of the lemma.** "Every orbit of S-increasing tuples has a duo orbit" follows from Lemma 6.11 (i) of [T]. I checked that proof: A is countable, so there are finite sets D_1 ⊆ D_2 ⊆ ... with union A; there are finitely many G_S-orbits of pairs of m-tuples; so one orbit Delta contains (a, b^n) for infinitely many n, and every finite D lies in such a D_n.

**Test on a small case.** For m = 1, Lemma 1.0 is the theorem of Ramsey for pairs, and the proof gives rho_1 in G_D' that maps (alpha_1, gamma_1) to (beta_1, gamma_1). This agrees with Lemma 6.11 (ii) of [T].

## 3. The consequence (the criterion)

**Verdict: correct.**

Theorem 6.10 of [T] has S empty and the hypothesis "every orbit Q of tuples of length at most d_0 has a duo orbit". For lengths m ≥ 1 this follows from Lemma 1.1 with S empty and Lemma 6.11 (i) of [T]. The proof of Theorem 6.10 uses duo orbits only for 1 ≤ m ≤ d_0: in (b) <=> (c) it uses a cog to see that Cog_F(Q) is not zero, and Proposition 6.9 treats m = 0 by the convention that the only cog is the empty tuple. The third form in [G] ("every such BLin_F(Q) is zero or a simple module") is (c) of Theorem 6.10. For m ≥ 1, BLin_F(Q) is never zero, because it contains a non-zero cog.

The consequence depends on Section 6 of [T]. I read the proofs of Lemmas 6.4, 6.5, 6.6, 6.7, Proposition 6.9 and Theorem 6.10 of [T] line by line and found no error. Points that I checked:
- Lemma 6.4: the tuples c^K are images of c under products of the pi_j, so they are increasing. If a_k is an entry of c, it is still an entry of c^K for K ⊆ {1, ..., k-1}, because the b_j are outside D.
- Lemma 6.7: (g v)|_Q'(g b) = v|_Q'(b) for g in G_S. The vector cog(a, b) depends only on (a, b): the mixed tuple a^K has b_j at the positions j in K and a_i at the other positions. So g cog(a, b') = cog(a, b) when g fixes a and maps b' to b.
- Proposition 6.9: the sets E_Q are linear subspaces (for w|_Q(c) and w'|_Q(c'), take g in G_S with g c' = c; then the sum is (w + g w')|_Q(c)). So W^ is a linear subspace, and v - w is in W^.
- Theorem 6.10, (a) => (b): for d = m, the set I_m(Q) is {(Q, id)}, so E_Q(W) = F for W = Cog_F(Q); the components for shorter orbits are projections of balanced vectors, so they vanish.

## 4. Proposition 1.3 and the examples

**Verdict: correct.**

**(a).** [R] Theorem 2.5 (confirmed by three checks) gives: W_T is equivariant, W_T^ = D, and some v in D has phi_T(v) ≠ 0.
- The induction step of Proposition 6.9 of [T] for one orbit Q_i uses only BLin_E(Q_i) = Cog_E(Q_i) for this orbit, and Lemma 6.7 for this orbit. For the empty tuple this holds trivially. For an orbit of points it holds by Corollary 6.12 of [T] ((H1) and (H2) for length 1) and the basis argument. The order "first the empty tuple, then the orbits of points" is the order of the induction of Proposition 6.9 (from the end of the list).
- The result is w in W_T such that u = v - w has all local coefficients of length 0 and 1 equal to zero. For d = 2 the local coefficient at a point b of an orbit Q of points has the entries r^O_b(u) for the orbits O whose first entries are in Q, and c^O_b(u) for the orbits O whose second entries are in Q. The first entries of the pairs of O form one orbit of points, and the second entries form one orbit of points. So all row sums and all column sums of u_O vanish, at every point. Hence u_O is balanced, u_O is in D, and phi_T(u_O) is defined.
- phi_T is linear on D, phi_T(w) = 0, and u = sum of the u_O. So some phi_T(u_O) is not zero.

**(b).** phi_T is invariant on D ([R] Lemma 2.4 (b)). So K = ker(phi_T) ∩ BLin_F(O) is an invariant subspace of codimension at most 1. A duo orbit of O exists (Lemma 1.1), and its cog c = (a_1, a_2) - (b_1, a_2) - (a_1, b_2) + (b_1, b_2) is in BLin_F(O). Let x be an atom of c. By (H1) some g fixes the three other atoms and maps x to a point outside the four atoms. Then g c has a tuple with an entry outside the support of c, so g c is not a multiple of c. So BLin_F(O) has dimension at least 2, K is not zero, and Lemma 6.5 of [T] gives Cog_F(O) ⊆ K. Remark: (b) holds for every orbit O of pairs, not only for the orbit of (a).

**The examples.**
- A_1. Take the cyclic sequence (a, b, a', b') with a < a' < b < b'. Then C(a, a', b) fails and C(a, a', b') holds, so phi_T(sq) = T(a, a', b') - T(a, a', b) = 1 ([R] Section 8 and Proposition 8.2). The remark "this pair is not a switch" is also correct: C(a, b, b') holds and C(a', b, b') fails in this cyclic sequence, and pi_1 in (sw1), (sw3) would fix b and b' and map a to a'.
- A_2. [R] Proposition 8.3 (CITED; checked in [R2]): h is in BLin_F(O_+) and phi_T(h) = -1.
- A_3, characteristic 2. [R] Proposition 8.2 (CITED).
In each case the hypotheses of Proposition 1.3 hold by [R] Lemmas 5.2, 6.4, 7.2 and Theorems 5.3, 6.6 (Lemma 6.5), 7.3.

## 5. Invariant cones, Lemma 5.1, Corollary 5.2

### 5.1 The definition

The definition is well posed. By (c1), p(X) is a subset of A minus (S ∪ X). In (c3), g in G_S maps finite subsets of A minus S to finite subsets of A minus S.

### 5.2 Lemma 5.1

**Verdict: correct.** I check each step. Let n ≥ 1 and let T be in C^n_S with delta T = 0.

*The alternating extension.* T~(y_0, ..., y_n) = sgn(sigma) T(sorted y), for distinct points outside S. Put (delta' T~)(y_0, ..., y_(n+1)) = sum over j of (-1)^j T~(y without y_j). This function is alternating: if y_k and y_(k+1) are exchanged, the terms with j ≠ k, k+1 change sign because T~ is alternating, and the terms with j = k and j = k+1 exchange their arguments and change their signs (-1)^k, (-1)^(k+1). On increasing tuples delta' T~ = delta T. So delta T = 0 on increasing tuples if and only if delta' T~ = 0 on all tuples of distinct points. This is the claim of [G].

*T~ is invariant.* For g in G_S, g preserves the order, so the sorting permutation of g y is the sorting permutation of y. Hence T~(g y) = T~(y).

*e is well defined.* Let x be S-increasing of length n, X its set of entries, and c, c' in p(X). By (c1) some h in G_(S ∪ X) maps c to c'. Then T~(c', x) = T~(h c, h x) = T~(c, x). The points c, x_0, ..., x_(n-1) are distinct and outside S, because c is outside S ∪ X.

*e is invariant.* For g in G_S, p(g X) = g p(X) by (c3). So g c is in p(g X), and e(g x) = T~(g c, g x) = T~(c, x) = e(x). So e is in C^(n-1)_S.

*delta e = T.* Let x be S-increasing of length n + 1 and c in p({x_0, ..., x_n}). For each i, the face X_i = {x_0, ..., x_n} minus {x_i} is a subset, so c is in p(X_i) by (c2), and e(x without x_i) = T~(c, x without x_i). The equation delta' T~ = 0 at (c, x_0, ..., x_n): the term j = 0 is T~(x) = T(x); the term j = i + 1 is (-1)^(i+1) T~(c, x without x_i). So T(x) = sum over i of (-1)^i T~(c, x without x_i) = (delta e)(x).

*The case n = 1.* e(x_0) = T~(c, x_0) for c in p({x_0}). For x_0 < x_1 and c in p({x_0, x_1}): the cocycle equation at (c, x_0, x_1) is T(x_0, x_1) - T~(c, x_1) + T~(c, x_0) = 0. So T(x_0, x_1) = e(x_1) - e(x_0) = (delta e)(x_0, x_1). The signs agree with the definition of delta in [G] Section 5.1 (line 384) and in [R] Notation 2.1.

### 5.3 Corollary 5.2 (a)

**Verdict: correct.** Here "Ramsey structure" means: A satisfies the setting (countable, homogeneous, finitely many relations, one of them a linear order), and the age of A is a Ramsey class (Definition 2.25 of the note).

*The hypothesis of EV Theorem 1.7.* EV Theorem 1.7 (CITED, EV p. 7, from KPT): "Suppose that M is a countable Fraïssé structure in a language L and G = Aut(M). Then G is extremely amenable if and only if Age(M) is a Ramsey class of rigid finite L-structures." EV (p. 8) defines a Ramsey class as a class closed under isomorphism and substructures with the Ramsey property for copies. The age of A is closed under isomorphism and substructures. Every finite substructure of A is rigid, because an automorphism of a finite linear order is the identity. For rigid structures, copies (subsets) and embeddings correspond one to one. Definition 2.25 of the note quantifies over finite subsets of A; every member of the age is isomorphic to such a substructure. So Definition 2.25 is the Ramsey property of EV for Age(A), and G = Aut(A) is extremely amenable.

*G_S.* G_S is an open subgroup of G (a basic open set of the topology of pointwise convergence). By EV Theorem 1.8 (CITED, EV p. 8, from [5] Lemma 13 of EV), G_S is extremely amenable.

*Y is compact.* For a finite set X ⊆ A minus S, let Orb(X) be the set of G_(S ∪ X)-orbits of points outside S ∪ X. It is finite (Section 2, finiteness argument, with k = 1). Y is the set of the maps p with p(X) in Orb(X) for every X ((c1)) and with (c2). The product of the finite discrete sets Orb(X) is compact and Hausdorff (Tychonoff). Each instance of (c2) involves two coordinates, so it defines a closed set. So Y is compact.

*Y is not empty.* For a finite family Phi of finite sets X, let Y_Phi be the set of maps in the product that satisfy (c2) for all X ⊆ X' in Phi. Y_Phi is closed. It is not empty: take c outside S and outside all sets of Phi (A is infinite), put p(X) = G_(S ∪ X) c for X in Phi, and choose p(X) arbitrarily for the other X; then G_(S ∪ X') c ⊆ G_(S ∪ X) c for X ⊆ X'. Y_Phi ∩ Y_Psi contains Y_(Phi ∪ Psi). By compactness the intersection of all Y_Phi is not empty, and this intersection is Y.

*The action.* For g in G_S put (g p)(X) = g p(g^(-1) X). Then g p(g^(-1) X) is an orbit of g G_(S ∪ g^(-1) X) g^(-1) = G_(S ∪ X), outside S ∪ X. (c2) is preserved. (g h) p = g (h p). Continuity: fix g_0, p_0 and X. Put X_0 = g_0^(-1) X and choose c in p_0(X_0). On the open set of the pairs (g, p) with g^(-1) = g_0^(-1) on X, g(c) = g_0(c), and p(X_0) = p_0(X_0), the coordinate X of g p is the G_(S ∪ X)-orbit of g_0(c), a constant.

*The fixed point.* A fixed point p satisfies p(g X) = g p(X) for all g in G_S, which is (c3). So p is an invariant cone over S.

### 5.4 Corollary 5.2 (b)

**Verdict: correct.** The structures are: YBK Theorem 7.3 (CITED, YBK p. 17: sigma_0 finite and at most binary, C_0 a free amalgamation class of irreflexive structures, C all total orderings of structures of C_0) and HEX Theorem 1.1 (CITED, HEX Section 1, Theorem 1.1 and the two paragraphs before it: K a free amalgamation class in a finite relational language of any arity, K^< all expansions by a linear order; tuples may have repeated entries).

I read "c is below all points of X in the cut of S of P" as: c < x for every x in X that lies in the S-interval of P. (All points of P lie in one interval of A minus S, because G_S fixes S and preserves the order.)

*(c1), one orbit.* Let c be in p(X). Its quantifier-free type over S ∪ X is determined: the relations on tuples with entries in S ∪ {c} are given by the G_S-orbit P; no relation of the free amalgamation language holds on a tuple that contains c and a point of X; the order between c and S ∪ X is given by the interval of P and the condition "below the points of X in this interval". By homogeneity, two points with the same quantifier-free type over S ∪ X are in one G_(S ∪ X)-orbit. So p(X) is contained in one orbit. Conversely, every point of this orbit satisfies the conditions, because they are invariant under G_(S ∪ X). c is not in S ∪ X.

*(c1), not empty.* Take c_0 in P. Form the free amalgam over S of the structure on S ∪ {c} (a copy of S ∪ {c_0}) and the structure on S ∪ X. It is in the free amalgamation class. Order it: put c in the interval of P, below all points of X in this interval. This linear order extends the orders of both parts, and every linear order is allowed (generic order). By the extension property, this structure embeds in A over S ∪ X. The image of c has the type of c_0 over S, so it is in P (homogeneity), and it is in p(X).

*(c2) and (c3).* If X ⊆ X', the conditions for X' imply the conditions for X. An element of G_S preserves P, the intervals of S, the relations and the order; so c is in p(X) if and only if g c is in p(g X).

### 5.5 Corollary 5.2 (d)

**Verdict: correct.** I checked each case.

*A_1.* By (c1), C(c, y, z) has the same value for all c in p({y, z}), since G_(y, z) preserves C. By (c3), and since binom(A_1, 2) is one orbit, the value t does not depend on the pair. For y < z < w and c in p({y, z, w}), (c2) gives c in p({y, z}), p({y, w}), p({z, w}). For four distinct points and any cut L, with s(u, v) = [u L v]:
[C(c, z, w)] - [C(c, y, w)] + [C(c, y, z)] = (s(c, z) + s(z, w) - s(c, w)) - (s(c, y) + s(y, w) - s(c, w)) + (s(c, y) + s(y, z) - s(c, z)) = s(z, w) - s(y, w) + s(y, z) = [C(y, z, w)].
This uses [R] Lemma 4.2, which holds for distinct points in any order. So [C(y, z, w)] = t for every increasing triple. But the age contains increasing triples with both values.

*A_3.* In the same way t = [R(c, y, z)] is constant. The 4-set {c, y, z, w} contains an even number of elements of R. So [R(y, z, w)] = -3t = t modulo 2 for every increasing triple. But R takes both values. (The argument does not use the field.)

*A_2.* binom(A_2, 1) is one orbit ([R] Lemma 6.4). By (c1), the direction of the arc between c and y is the same for all c in p({y}); by (c3) it is the same for all y. Let X be a cyclic triangle (it exists: every tournament on three points is a local order, [R] Section 6). For c in p(X), (c2) gives c in p({x}) for each x in X. So c has arcs to all three points of X, or arcs from all three. [G] Proposition 3.3 (a) excludes this. I checked Proposition 3.3 (a): in the presentation of [R] Lemma 6.1 with z least and c(z) = 0, the rule (R) gives (x, z) in E if and only if c(x) = 1, and (z, x) in E if and only if c(x) = 0; among points of one colour every arc goes from the L-lower to the L-higher point, so these points carry a transitive tournament.

*Conclusion.* By (a) and (d), the ages of A_1, A_2 and A_3 are not Ramsey classes (PROVED, with EV Theorems 1.7 and 1.8 CITED). This is the claim of Remark 2.28 (1) of the note. The argument does not need (H1) or (H2).

## 6. Example 2.26 (2) of `experiment.tex`

**Verdict: correct.** The example is at lines 1591 to 1618 (the task names lines 1343 to 1375; these lines now hold Definition 2.19 and Example 2.20 on instances).

- With L: 0 L 2 L 1 L 3, the triple (0, 1, 2) is not in C_L (none of 0 L 1 L 2, 1 L 2 L 0, 2 L 0 L 1 holds), and (0, 1, 3) is in C_L (0 L 1 L 3). The structure ({0, 1, 2, 3}, C_L, <) is in the age, so it is A_1|_D for some D.
- C_L contains only triples of distinct points. So every 2-subset of A_1 is a copy of A_1|_B.
- R ∩ C^3 is a circular order on C because A_1|_C is in the age. So M exists.
- If chi is constant on the 2-subsets of D', then M is < or the reverse of < on D'. If M = <, both (d_0', d_1', d_2') and (d_0', d_1', d_3') are in C_M. If M is the reverse, for u < v < w none of u M v M w, v M w M u, w M u M v holds, so both triples are outside C_M. In both cases the two triples agree. An isomorphism from A_1|_D to A_1|_D' preserves <, so it maps d_j to d_j', and the two triples disagree. Contradiction.
- The argument holds for every finite C (also when C contains no copy of A_1|_D). So the property of Definition 2.25 fails for B, D and k = 2.

## 7. Section 5.4: (H1) and (H2) are still needed under the Ramsey hypothesis

### 7.1 The structure `paired`

**Verdict: correct_after_repair.** [G] says that `paired` is a Ramsey structure and cites 292 counterexamples of the README. To show that (H1) is needed, the structure must also satisfy (H2) up to d = 1. [G] does not check this. The following lemma gives the complete argument.

The structure (`src/theories.rs`, `PairedOrder`): A = Q x {0, 1} with the lexicographic order <, the unary relation P = Q x {0}, and the symmetric relation E that holds between (q, 0) and (q, 1).

**Lemma 7.1. PROVED, with EV Theorem 1.7 CITED.**
(a) A is homogeneous, and Aut(A) is isomorphic as a topological group to Aut(Q, <).
(b) The age of A is a Ramsey class.
(c) A is primitive on tuples up to length 1, and A does not have (H1).
(d) The claim fails for d = 1 and every field F.

*Proof. The proof reduces everything to (Q, <).*
(a) Every automorphism maps E-pairs to E-pairs and preserves P, so it has the form (q, i) -> (sigma(q), i) for a bijection sigma of Q, and sigma preserves < because the order is lexicographic. Conversely every sigma in Aut(Q, <) gives an automorphism. The map is a group isomorphism. The stabiliser of a finite set of A corresponds to the stabiliser of its set of first coordinates, so the map is a homeomorphism. Homogeneity: let f be an isomorphism between finite substructures. It preserves P, so it preserves the second coordinate. If (q, 0) and (q, 1) are both in the domain, their images are E-related, so they have the same first coordinate. So f induces a map tau between finite sets of first coordinates. If q < q', take x, x' in the domain with these first coordinates; then x < x', so f(x) < f(x'), and f(x), f(x') are not E-related, so tau(q) < tau(q'). Extend tau to sigma in Aut(Q, <) (homogeneity of (Q, <)). The induced automorphism extends f.
(b) The age of (Q, <) is a Ramsey class (note, Example 2.26 (1); Ramsey's theorem). By EV Theorem 1.7, Aut(Q, <) is extremely amenable. By (a), Aut(A) is extremely amenable. Every finite substructure of A is rigid (it has a linear order). By EV Theorem 1.7 in the other direction, the age of A is a Ramsey class.
(c) binom(A, 1) has two orbits, Q_0 = P and Q_1 = A minus P. Aut(A) acts on each Q_i as Aut(Q, <) acts on Q, and it is transitive on increasing pairs of Q_i. So an invariant equivalence relation on Q_i that relates two distinct points relates all points. Length 0 is trivial. (H1) fails: the stabiliser of (q, 0) fixes (q, 1).
(d) Let W be the span of the vectors (q, 0) - (q, 1), q in Q. W is equivariant by (a). For d = 1 the local coefficients are v(b) for b in Q_i, and (s_0(v), s_1(v)), the sums over Q_0 and Q_1, for the empty tuple. E_(Q_0) = E_(Q_1) = F and E_() = F (1, -1). So W^ = { v : s_0(v) + s_1(v) = 0 }. For q ≠ q', v = (q, 0) - (q', 1) is in W^. Every vector of W has the same coefficient, up to sign, at (q, 0) and (q, 1). But v(q, 0) = 1 and v(q, 1) = 0. So v is not in W. ∎

COMPUTED (supplementary). In `experiments/local-coefficients`:

    RAYON_NUM_THREADS=2 timeout 300 ./target/release/local_coefficients run paired --d 1 --field 3 --gen 2 --test 2

Relevant output lines:

    | Q x {0, 1} with pairs (negative control) | 1 | F_3 | single, at most 2 points | 2 | 60 | 44 | 51 | 1 | 8 | 0 | 0.0 |
    first counterexample:
      generator on 2 points; R0 = [[0]]; R1 = [[1, 0], [0, 1]]
        coefficients [(1, 1), (2, 1)]
      S: 2 points; R0 = []; R1 = []
      vector of the local side that is not in W: [2, 1]
      separating invariant function found and checked: true

This is the generator (q, 0) + (q, 1) and the vector -x + y for two upper points x, y; the same computation as in (d) with W^ = { s_0 = s_1 }. And:

    RAYON_NUM_THREADS=2 timeout 300 ./target/release/local_coefficients primitive paired 1

    | Q x {0, 1} with pairs (negative control) | 1 | 2 | 3 | true | 0.0 |

This agrees with (c).

### 7.2 The structure Q x Q with the lexicographic order

**Verdict: correct_after_repair.** [G] gives the structure, "d = 1" and "a Ramsey structure by KPT". It does not check (H1), and it does not give the counterexample. Note: this structure is not entry 30 of Table 1.1 of the note; there the classes are dense and the order is generic, and that age is not a Ramsey class (KPT Theorem 6.4, as cited in the note).

The structure: A = Q x Q with the lexicographic order and (r, s) E (r', s') if and only if r = r'.

**Lemma 7.2. PROVED, with KPT CITED.**
(a) A is homogeneous, and its age is a Ramsey class.
(b) A has no algebraicity (H1).
(c) A is not primitive on tuples of length 1.
(d) The claim fails for d = 1 and every field F.

*Proof. The proof uses the action on the classes and inside the classes.*
(a) CITED: KPT, p. 31: the class of convexly ordered finite equivalence relations is a Fraïssé order class with limit (Q^2, E, <_lex); Theorem 6.6: its automorphism group is extremely amenable; Corollary 6.8: the class has the Ramsey property.
(b) Let S be finite and a = (r, s) outside S. If the class {r} x Q meets S, let s_1 < ... < s_k be the second coordinates of the points of S in this class. Some interval between them (or below or above them) contains s, and order automorphisms of Q that fix s_1, ..., s_k move s to infinitely many points of this interval. Acting by such an automorphism on the class {r} x Q and by the identity elsewhere gives automorphisms of A that fix S. If the class of a does not meet S, let r_1 < ... < r_k be the first coordinates of S. Order automorphisms of Q that fix r_1, ..., r_k move r to infinitely many points, and (u, v) -> (sigma(u), v) is an automorphism of A that fixes S. In both cases the orbit of a under G_S is infinite.
(c) binom(A, 1) is one orbit (homogeneity). E is an invariant equivalence relation on it with infinitely many classes, and it is not equality. So it is not J-equality for J = ∅ or J = {1}.
(d) Let W be the set of v with sum 0 on every class. It is equivariant, since automorphisms permute the classes. For d = 1 there is one orbit Q_1 of points and the empty tuple. For distinct x, y in one class and lambda in F, lambda x - lambda y is in W, so E_(Q_1) = F. Every vector of W has total sum 0, so E_() = 0. So W^ is the set of vectors with total sum 0. For x, z in different classes, x - z is in W^ and not in W (its sum on the class of x is 1). This is the argument of Example 2.17 of the note (Remark 2.18 lists the properties it uses). ∎

So R4 needs (H1) (Lemma 7.1) and (H2) (Lemma 7.2), both for d = 1.

## 8. Section 6, items 1 and 2

### 8.1 Item 1 (degree one)

**Verdict: correct.**
- A duo orbit of Q exists under (H1) (Lemma 6.11 (ii) and (i) of [T], with S). Every pair (a, b) of a duo orbit has a ≠ b, and cog(a, b) = a - b.
- If G_S is primitive on Q, the equivalence relation generated by one duo orbit is G_S-invariant and not equality, so it has one class. So for x, y in Q, x - y is a sum of terms ±(a_i - b_i) along a path. The differences span BLin_F(Q), the vectors on Q with sum 0. So BLin_F(Q) = Cog_F(Q).
- If ~ is G_S-invariant on Q, not equality, and has at least two classes: the vectors with sum 0 on every class form an invariant subspace U of BLin_F(Q). U contains x - y for distinct equivalent points, and U does not contain x - y' for points in different classes. Lemma 6.5 of [T] gives Cog_F(Q) ⊆ U, a proper subspace of BLin_F(Q).
- Q is a G_S-orbit, so G_S is transitive on Q, and "not primitive" means that such a relation ~ exists.

### 8.2 Item 2 (degree one over named points)

**Verdict: correct_after_repair.** The text says: by Lemma 5.1 of [T], (H2) up to d gives that G_S is primitive on its orbits of points for |S| ≤ d - 1; "so (H2) up to d is exactly the hypothesis that the base case of the induction needs".

*The implication.* Correct. Lemma 5.1 of [T] needs (H1) and (H2) up to d (item 2 does not repeat (H1); item 1 states it). I checked the proof of Lemma 5.1 of [T]: the positions P of S in t(a) do not depend on a, because G_S fixes S and preserves the order; the relation ≈ is well defined, because two automorphisms that map S to S(t') in increasing order differ by an element of G_S; P ⊆ J' follows from (H1), because an automorphism that fixes all entries of t' but the entry at a position p in P, and moves that entry, gives a J'-equal tuple of O' with a different S-part. For m = 1 and k = |S| ≤ d - 1 the only J-equalities are equality and the relation with one class. So G_S is primitive on each orbit of points. With item 1, BLin_F(Q) = Cog_F(Q) for every G_S-orbit Q of points with |S| ≤ d - 1.

*The word "exactly".* It also claims the converse: if the base case holds for all S with |S| ≤ d - 1, then (H2) holds up to d. [G] does not prove this. By item 1, the base case for all such S is equivalent to the primitivity of G_S on its orbits of points for all |S| ≤ d - 1. The following lemma gives the converse, so the statement of item 2 is true.

**Lemma 8.2 (primitivity over points gives (H2)). PROVED.** Assume the setting and (H1). Let d ≥ 1. Suppose that for every finite S with |S| ≤ d - 1, G_S is primitive on each G_S-orbit of points outside S. Let S be finite, r ≥ 1 with |S| + r ≤ d, and F a G_S-orbit of S-increasing r-tuples. Then every G_S-invariant equivalence relation ≈ on F is J-equality for some J ⊆ {1, ..., r}. In particular (S empty), A is primitive on tuples up to length d.

*Proof. The proof is an induction on r; it finds a related pair that differs in one position and then projects this position away.*
For r = 1 this is the hypothesis: equality is {1}-equality, and the relation with one class is ∅-equality.
Let r ≥ 2. If ≈ is equality, it is {1, ..., r}-equality. Otherwise take a ≈ b with a ≠ b.

*Step 1: a related pair that differs in one position.* a and b are increasing and distinct, so their entry sets differ, and some entry a_j is not an entry of b. Let X = S ∪ (entries of b) ∪ (entries of a other than a_j). a_j is not in X. By (H1) some g in G_X moves a_j. Then g is in G_S, g b = b, and g a ≈ g b = b ≈ a. The tuple g a is in F and differs from a exactly at position j.

*Step 2: the fibre is one orbit of points.* Let S' = S ∪ (entries of a other than a_j). Then |S'| = |S| + r - 1 ≤ d - 1. Let Phi be the set of the points x such that F contains the tuple a[j := x] that agrees with a outside position j and has x at position j. Phi is the G_(S')-orbit of a_j: if x = h a_j with h in G_(S'), then h a = a[j := x] is in F; if a[j := x] is in F, some h in G_S maps a to it, and this h fixes the entries of a other than a_j, so h is in G_(S').

*Step 3: ≈ contains the relation "agree outside position j".* Put x ~ y on Phi if a[j := x] ≈ a[j := y]. This relation is G_(S')-invariant (h a[j := x] = a[j := h x] for h in G_(S')), and it relates a_j and g a_j, two distinct points of Phi. By the hypothesis it has one class. So every tuple of F that agrees with a outside position j is ≈-related to a. Since G_S is transitive on F and preserves ≈ and the relation "agree outside position j", every two tuples of F that agree outside position j are ≈-related.

*Step 4: projection.* Let del_j delete position j. F' = del_j(F) is a G_S-orbit of S-increasing (r - 1)-tuples. Put u ≡ u' on F' if some c, c' in F with del_j(c) = u, del_j(c') = u' satisfy c ≈ c'. This relation is reflexive, symmetric and G_S-invariant. It is transitive: if c ≈ c' and c'' ≈ c''' with del_j(c') = del_j(c''), then c' ≈ c'' by Step 3, so c ≈ c'''. By the induction hypothesis (|S| + r - 1 ≤ d), ≡ is J''-equality for some set J'' of positions of F'. For c, c' in F: c ≈ c' if and only if del_j(c) ≡ del_j(c'). (If del_j(c) ≡ del_j(c'), take e ≈ e' with the same projections; then c ≈ e ≈ e' ≈ c' by Step 3.) So ≈ is J-equality, where J is the image of J'' under the increasing bijection from {1, ..., r - 1} to {1, ..., r} minus {j}. ∎

So, under (H1): (H2) up to d holds if and only if G_S is primitive on its orbits of points for every S with |S| ≤ d - 1 (Lemma 5.1 of [T] and Lemma 8.2), if and only if BLin_F(Q) = Cog_F(Q) for every G_S-orbit Q of points with |S| ≤ d - 1 (item 1). This is the exact form of "exactly".

The description of the induction of the papers ("from (S, m) to (S ∪ {z}, m - 1)") is CITED from [T] Section 5.5 (S8). I did not check it in YBK or HEX.

## 9. What I did not check

- Corollary 5.2 (c), Propositions 5.3 and 5.4, and Section 5.1 outside lines 396 to 413 (out of scope or not in the task).
- The proofs of EV Theorems 1.7 and 1.8 and of KPT Theorem 6.6 and Corollary 6.8. I read their statements in the text files (EV pp. 7 to 8; KPT pp. 30 to 32).
- The papers YBK and HEX, beyond the statements of YBK Theorem 7.3 and HEX Theorem 1.1 (and the definition of the generically ordered limit in HEX Section 1).
- Lemma 6.11 (ii), (iii) and Corollary 6.12 of [T]: I used them as stated; I read their proofs but did not write a separate check.
- The claims of Section 5.4 of [G] other than the two examples (the check of [R1], what HEX uses, the assessment of R4).
