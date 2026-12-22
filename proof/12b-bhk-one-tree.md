# 12b. Finite length for one tree: Lin_F(X^a x Lambda^c) over every field

> **Note (2026-12-22).** This is the round-3 report `flrall`. New: the title, this note, and one marked correction in §3.4, Step 2. The check is `12b-bhk-one-tree-check.md`. The main result is Theorem 3.6; its proof is §3. §2 and §4 are other routes, and nothing depends on them. The statements about open cases describe the state after round 3; `12-bhk.md` has the current state. The script of §6 is `experiments/bhk/one-tree/fdm_check.py`. Short names in brackets such as [G] or [fpmix]: see `12-bhk.md` §7. Paths that start with `proof/12-bhk/`, `round1/`, ..., `round5/` or `code/` are paths in the archive `proof/12-bhk-archive.tar.gz`. Paths in a session scratchpad no longer exist.

Key: `flrall` (round 3). Report: `proof/12-bhk/round3/flrall.md`. Code: `proof/12-bhk/code/round3/flrall/`.
I did not edit any other file of the repository.

Sources. [flrgen] = round2/flrgen.md. [V2] = round2/V2-one-tree-check.md. [fpgen] = round2/fpgen.md. [V1] = round2/V1-fibre-products-check.md.
[accN] = round2/accN.md. [G] = round1/G-general.md. [Bxy] = round1/B-xy.md. [Ev] = Evans arXiv:2603.29606v2. [YBK] = Yang-Bojanczyk-Klin.
[P11] = proof/11-imaginaries.md. Status marks as in the task: PROVED, COMPUTED, CITED, CONJECTURE, OPEN, FALSE.
I use as proved only results that a check marks CONFIRMED or REPAIRED.


---

## 0. Verdict

**Main result (route (a), Section 3).** FL_r holds over every field, in every characteristic. More strongly, Lin_F(X^a x Lambda^c) has finite length for all a, c >= 0 (Theorem 3.6). PROVED. The proof is a strong induction on the number a of leaves, for all numbers c of level markers at once. Three tools make it work.
- The *cherry lemma* (Lemma 3.3). A piece in which some leaf is coarsened to its open ball at its split level is a subquotient of a module with fewer leaves and more markers. The coarsened balls are functions of the remaining leaves and of one leaf in each cherry ball.
- *Positions* (Section 3.3). The h-basis of each fibre is filtered by the place of max E in the finite chain of relevant levels (splits and markers). This defines "height" and "previous level" precisely, as [V2] §6 asks. The non-coarse pieces are *fully deep*: each leaf is a deep leaf, a gap ball or (char != 2) a signed ball. In characteristic 2 a signed ball is a permutation module on closed balls, and its pieces are again gap balls, lower signed balls, or coarse.
- The *precise factorisation lemma* (Theorem 3.5). The lattice of a fully deep piece embeds into a finite product of lattices of Aut(Q)_{Lambda_k}-submodules of |Gamma| copies of Lin(Lambda^c). The proof isolates a leading h-basis term by flips at fresh levels in the gaps, then moves the fresh levels down by a reindexing that fixes all markers. This works because no relevant level lies inside a gap.

**Consequences.** By [G] Thm 5.1 (CONFIRMED), FL for T is now equivalent to FP alone. With [fp21] (CONFIRMED), T has FL for d <= 3 in characteristic != 2 (Corollary 5.1). In characteristic 2 the case d = 3 still needs FP for Lin(X^(2) x Y).

**Route (b), Section 4.** The pivot property (P) of [P11] fails for T*, T*_< and T_r (Proposition 4.2, explicit example). The real main step still holds for T*, with Gamma = 1 (Theorem 4.3). W = W^eq for T*_< reduces to the imaginary main step on the sorts of levels and balls (Corollary 4.4); this stays a CONJECTURE, and Theorem 3.6 makes it unnecessary for FL_r. Evans' Thm 3.8, Cor 3.9 and Lemma 3.10 give ACC-type and counting statements only. They do not give FL in any characteristic (4.5).

**Route (c), Section 2.** A uniform generation-degree bound D(a) implies FL_r(a) (Theorem 2.3). The converse and an explicit D(a) stay OPEN; they are not needed after Theorem 3.6. I found no family of vectors whose cyclic submodules need unboundedly many levels.

**Caution.** Theorem 3.6 settles a question that rounds 1 and 2 left open. The proof is short, and the key identity of Step 2 is tested by a program (Section 6), but the proof has not yet been checked independently. A check should look first at Step 2 (survivors and skeleta) and Step 3 (the reindexing g = n alpha~) of Theorem 3.5, and at the char 2 recursion of Lemma 3.4.

---

## 1. Setting and cited facts

I = (Q, <). X is the set of finite subsets of Q (red words). lambda(x, x') = min(x Delta x'). G = G_r = N_r semidirect Aut(Q).
o_p(x) is the open ball at level p that contains x. B(p, x) is the closed ball at level p that contains x.

Cited facts (all CONFIRMED or REPAIRED in round 2):
- (C1) [flrgen] Prop 2.2: FL_r(F) iff Lin_F(O) has finite length for every orbit O of injective leaf tuples.
- (C2) [flrgen] Lemma 3.1 (lattice lemma) and Thm 3.2 (deep layer). CONFIRMED in [V2] 2.1, 2.2.
- (C3) [fpgen] Thm 4.1: Lin_F(X x Lambda^c) has finite length for every c and F. CONFIRMED in [V1] 3.3.
- (C4) [accN] Thm 3.3: ACC for Lin_k(T^d); Cor 3.5 (b), (f): generation degree. CONFIRMED in round2/V3.
- (C5) [flrgen] Thm 4.1: T* = (T_r, P) is a precompact Ramsey expansion; G* = Aut(T*) is extremely amenable. CONFIRMED in [V2] 3.1.
- (C6) [V2] 2.3, Prop V.1: the repaired values G_123 = 6/10, G_12 = 4, G_13 = 6 (char != 2) for O_3.
- (C7) [YBK]: Lin_F(Q^m) has finite length for Aut(Q), every field.

---

## 2. Route (c): generation degree

**2.1 Notation.** For N >= 0 let [N] = {0, ..., N-1} in Q and V_N = Lin_F((X_[N])^a). For a G-submodule W of Lin_F(X^a), gen(W) is the least N with W = F[G](W cap V_N). It exists by [accN] Cor 3.5 (b): G acts on X through G_r, so the G_r-submodules of Lin(X^a) are G-submodules of the summand Lin(X^a) of Lin(T^a).

**Lemma 2.2 (no algebraicity of leaves).** Let A be a finite set of leaves and let s in Lin_F(X^a) be fixed by the pointwise stabiliser G_(A). Then every tuple of supp(s) has all entries in A. PROVED.

*Proof.* Let y be a tuple with an entry z not in A. Let t_0 be above all positions of the words of A and of z. For a level t > t_0, let phi_t be the flip at level t with prefix z. A word w moves under phi_t only if w cap (-inf, t) = z. A word a of A has a cap (-inf, t) = a, and a != z. So phi_t fixes A pointwise, and phi_t(z) = z u {t}. So the G_(A)-orbit of z is infinite, and so is the G_(A)-orbit of y. If s(y) != 0, then s(g y) = s(y) != 0 for all g in G_(A), because g s = s. This contradicts the finite support of s. ∎

**Theorem 2.3 (bounded generation degree gives FL).** Let a >= 1. Suppose there is D such that gen(W) <= D for every G-submodule W of Lin_F(X^a). Then every chain of G-submodules of Lin_F(X^a) has length at most 2^{aD}. PROVED.

*Proof.* Let W subsetneq W' be submodules. Then W' = F[G](W' cap V_D). If W' cap V_D = W cap V_D, then W' = F[G](W cap V_D), which lies in W. This is false. So the map W -> W cap V_D keeps strict inclusions. Its values are subspaces of V_D, and dim V_D = 2^{aD}. ∎

*Remark 2.4 (the converse).* If Lin_F(X^a) has finite length, is gen bounded? One step is easy. Let 0 = M_0 < M_1 < ... < M_l be a composition series of a submodule W, and suppose every simple subquotient M_i/M_{i-1} contains the class of an element of M_i cap V_N. Then W is generated by l elements of V_N, so gen(W) <= N. The difficulty is uniformity: a pair W' < W with W/W' simple might have W cap V_N inside W' for small N. By Lemma 2.2, a lift of a class need not have small support when the invariants of G_(A) are not exact (characteristic 2). So I state only: FL_r(a) holds iff gen is bounded, *if* the composition factors S of Lin(X^a) satisfy S^K = (lift)^K for the open subgroups K = G_(X_[N]). I do not use the converse. Status of the converse: OPEN (not needed).

**2.5 Where a level reduction comes from.** Theorem 2.3 reduces FL_r(a) to a *level-reduction lemma*: every submodule W is generated by W cap V_{D(a)}. I found no direct proof of such a lemma for one tree, and no vector whose cyclic submodules need unboundedly many levels. The route that works is route (a) (Section 3). There the level reduction happens inside each fully deep piece: Step 3 of Theorem 3.5 moves the fresh twin levels down to the levels of the leading h-basis term by a reindexing that fixes all markers, and the submodule is then generated by vectors whose levels are the relevant levels of finitely many normalised cogs, plus the levels of the markers in W_U(C_k). Theorem 2.3 shows that a bound D(a) would suffice. Theorem 3.6 proves FL_r directly, so the bound is no longer needed. Whether FL implies such a bound (Remark 2.4), and an explicit D(a), stay OPEN (not needed).

---

## 4. Route (b): the Ramsey expansion T*

G* = Aut(T*) is the stabiliser in G_r of a generic orientation omega of all closed balls (C5). T*_< adds the convex order defined from P; Aut(T*_<) = G*. For a closed ball B(l, x), side(x, l) in {left, right} is the half of B(l, x) that contains x, read with omega. By (C5), the qf-type of a leaf z over a finite set A of leaves in T* is given by the splits lambda(z, a) (a in A), and by side(z, l) and side(a, l) for the levels l in Lambda(A u {z}).

**Lemma 4.1 (orbits and blocks in T*).** Let A be a finite set of leaves, z not in A, m = max_{a in A} lambda(z, a) (A != empty), and L = max(Lambda(A) u {m}).
(1) The G*_A-orbit O_A(z) is the set of z' in o_m(z) with side(z', l) = side(z, l) for every l in Lambda(A) with l > m.
(2) The relation "z', z'' agree on (-inf, L]" is a G*_A-invariant equivalence relation on O_A(z), with infinite classes. So the minimal block [z]_A of [P11] Def 2.4 / [11b] Def 1.1 lies in o_L(z) (the open ball at level L that contains z).
(3) If Lambda(A) has no level above m, then [z]_A = o_m(z). PROVED.

*Proof.* (1) If z' has the type of z over A, then lambda(z', a_0) = m for an a_0 with lambda(z, a_0) = m. So z' agrees with a_0 below m, and z'(m) != a_0(m), so z'(m) = z(m). Hence z' lies in o_m(z). The sides at the levels l > m in Lambda(A) are part of the type. Conversely, such a z' has the same splits to A, the same closed balls (and so the same sides) at the levels <= m, and the same sides at the other levels; the relations P(a; z', b) concern levels lambda(z', b) = lambda(z, b) <= m. So z' has the qf-type of z over A, and homogeneity (C5) gives an element of G*_A. (2) G*_A fixes the level L: L is a split of two elements of A, or L = m = lambda(z, a_0), and every element of O_A(z) has split m with a_0. Every g in G_r with alpha_g(L) = L maps two words that agree on (-inf, L] to two such words (flips act on both words in the same way, and the reindexing fixes L). A class contains z u {t} for every t above all positions of z and of A, so it is infinite. By [11b] Lemma 2.2 (2) (CITED, checked), the relation generated by twin pairs is contained in every invariant equivalence relation other than equality. So [z]_A lies in the class of z. (3) Then O_A(z) = o_m(z) by (1). Every two elements of o_m(z) have split > m, and G*_A acts on o_m(z) with no invariant relation other than equality and o_m(z) x o_m(z) (the only invariant data are splits and sides at levels of A u {z}, all <= m). So [z]_A = o_m(z). ∎

**Proposition 4.2 (the pivot property fails).** The pivot property (P) of [P11] Def 2.6 ([11b] Def 3.5) fails for T* and for T*_<. It fails already for S = empty and m = 2. PROVED.

*Proof.* Let lambda be a level, B a closed ball at lambda, and o_1, o_2 its two halves. Let Q be the G*-orbit of a pair (z, w) in o_1 x o_2. Every pair of o_1 x o_2 lies in Q (all splits are lambda, and the sides at lambda are those of o_1 and o_2). By Lemma 4.1 (3), [z]_{w} = o_1 and [w]_{z} = o_2. So R_1 and R_2 connect all pairs of o_1 x o_2, and o_1 x o_2 lies in one class c of Xi. Choose levels l, k > lambda and leaves
- w_1, w_2, w_3, w_4 in o_2 with lambda(w_1, w_2) = lambda(w_3, w_4) = l;
- z_1, z_2 in o_1 with z_1(l) != z_2(l);
- z_3, z_4, z_5, z_6 in o_1 with lambda(z_3, z_4) = lambda(z_5, z_6) = k;
- w_5, w_6 in o_2 with w_5(k) != w_6(k).
Let F = {(z_1, w_1), (z_1, w_2), (z_2, w_3), (z_2, w_4), (z_3, w_5), (z_4, w_5), (z_5, w_6), (z_6, w_6)}, a subset of c.
Position 1: the partners of z_1 are {w_1, w_2}. Here L = l, so [z_1]_{w_1, w_2} lies in o_l(z_1) by Lemma 4.1 (2). In the same way [z_2]_{w_3, w_4} lies in o_l(z_2). These open balls are disjoint, because z_1(l) != z_2(l). So F has no pivot at position 1.
Position 2: in the same way [w_5]_{z_3, z_4} lies in o_k(w_5) and [w_6]_{z_5, z_6} lies in o_k(w_6), and these are disjoint. So F has no pivot at position 2. T*_< has the same automorphism group, so the same orbits and blocks. ∎

The same F works for T_r itself (the relation of Lemma 4.1 (2) is G_r,A-invariant). So [P11] Thm 3.3 cannot be applied to T* or T*_<. But (P) is only sufficient. The real main step holds anyway:

**Theorem 4.3 (real main step for T*).** Let O* be a G*-orbit of injective a-tuples of leaves, a >= 1, and F any field. Then D_top(O*) (the span of the deep cogs based in O*) is the unique minimal G*-submodule of Lin_F(O*), it is simple, and BLin^eq(O*) = Cog(O*) = D_top(O*). PROVED.

*Proof.* I follow [flrgen] Thm 3.2 (C2), with G* in place of G_r.
- Gamma = 1. A permutation pi with y o pi in O* is an automorphism of the finite substructure of T* on the entries of y. The age of T* consists of rigid structures (C5, Thm 4.1 (1)). So pi = id.
- Fibres. Let M = M(y) be the largest split of y. If z_i lies in o_M(y_i) for all i, then z has the splits of y and the sides of y at all levels <= M. So z lies in O*. Hence Lin(O*) is the direct sum of the fibres prod_i o_M(y_i), and D_top(O*) = sum over the fibres of tensor_i I(o_M(y_i)).
- (L2). By the rewriting of [flrgen] 1.3, every deep cog is a sum of deep cogs whose twin levels all equal one level mu > M. Such a cog c(y, y') = tensor_i (y_i - y_i') changes sign when y_i and y_i' are exchanged, and the exchanged base tuple still lies in O*. So, up to sign, the twin y_i' lies on the right of y_i at mu, for every i. All 2a-tuples (y, y') with this property have one qf-type in T*: the splits and the sides at the levels of y are those of y, and at mu the sides are fixed. By homogeneity they form one G*-orbit. So D_top(O*) = span(G* C_0) for one deep cog C_0.
- (L4), isolation. Let u in U, U a non-zero G*-submodule, and u(y) != 0. Let t be above all positions of the words of supp(u). For i = 1, ..., a in turn, let A_i be the set of words of the support of the current vector v^(i-1) other than y_i. The word y_i u {t_i}, for a fresh t_i > t, has the qf-type of y_i over A_i. By homogeneity some g_i in G* fixes A_i pointwise and maps y_i to y_i u {t_i}. Put v^(i) = v^(i-1) - g_i v^(i-1). As in [YBK] Thm 8.10, v^(a) = sum over the tuples z of supp(u) whose entries include all y_i of u(z) times a cog. Since the entries are distinct and Gamma = 1, only z = y survives, and v^(a) = u(y) c(y, y') with y'_i = y_i u {t_i}. This is a deep cog.
- So every non-zero U contains a deep cog, and with (L2) it contains D_top(O*). D_top(O*) is not 0, so it is simple and it is the unique minimal submodule.
- For each i, "same open ball at level M in position i" is a G*-invariant equivalence relation on O*. The intersection of the kernels of the quotient maps is D_top(O*) ([flrgen] Thm 3.2 (4), same proof). So BLin^eq(O*) lies in D_top(O*). Cog(O*) is not 0 and lies in BLin^eq(O*) ([P11] row 8). D_top(O*) is simple, so the three spaces are equal. ∎

**Corollary 4.4 (what is left on the Ramsey route).** For T*_<, with any field F:
(1) (AD) holds (the age of T*_< is a Ramsey class; [P11] row 11, CITED).
(2) (MS^eq) holds on every orbit of an m-set, m >= 1 (Theorem 4.3: an m-set of T*_< is an injective m-tuple listed in the order <).
(3) So, by [P11] Thm 3.2 (2) (Theorem B, CITED, checked there), W = W^eq for every G*-submodule W of Lin_F(binom(T*, d)) follows from: BLin^eq_F(I) = Cog^ex_F(I) for every relevant imaginary orbit I of T*_< at level d that is not real and has at least two elements.
(4) With [flrgen] Prop 4.7 (C17, CONFIRMED), (3) would give FL_r over F, in every characteristic, char 2 included. PROVED (as a reduction).

So the Ramsey route ends at the *imaginary main step* for the sorts of levels, closed balls and open balls of T* and their joint configurations. A closed ball B(l, x) is defined by {x, l} but by neither x nor l (the hard case of [P11] Problem 5.2). These are the layers of Lin(O) whose atoms are balls and levels. Route (a) handles exactly these layers by other means: level markers in the induction, the cherry lemma and Theorem 3.5 (Section 3). So Theorem 3.6 gives FL_r without the imaginary main step.

**4.5 Evans' results.** [Ev] Thm 3.8, Cor 3.9 and Lemma 3.10 apply to T_r through G* ([flrgen] Cor 4.4, CONFIRMED). Thm 3.8 and Cor 3.9 concern ACC; ACC is already known (C4). Lemma 3.10 bounds the number of *trivial* composition factors of Lin_F(W) by the number of G*-orbits on W, in every characteristic. It says nothing about the non-trivial factors. So Evans' results do not give FL_r, in any characteristic. In characteristic 2 the separation property fails for G_r ([flrgen] Prop 4.6), but it holds for G* (G* is extremely amenable). This is no obstacle to Corollary 4.4: W = W^eq is a statement about G*-submodules, and it implies FL for G* and hence for G_r. CONJECTURE (not refuted by anything known): W = W^eq for T*_< over every field. FL_r itself no longer depends on it (Theorem 3.6).

---

## 3. Route (a): FL_r by induction on the number of leaves, with level markers

This section gives a precise form of [flrgen] Conjecture 3.6 and proves it. The induction is on a, for all numbers c of level markers at once:

  P(a): for every c >= 0 and every field F, Lin_F(X^a x Lambda^c) has finite length.

P(0) is [YBK] (C7): Lambda^c is a finite union of G-sets binom(Q, n), and G acts on them through Aut(Q). P(1) is [fpgen] Thm 4.1 (C3). The proof below of (P(a') for all a' < a) => P(a) contains the proof of [fpgen] Thm 4.1 as the case a = 1.

### 3.1 Orbits, relevant levels, coarse skeleta

Fix a >= 1, c >= 0 and a G-orbit Sigma of tuples (y, L) = (y_1, ..., y_a, l_1, ..., l_c) with y_1, ..., y_a distinct leaves and l_j levels. (Every G-orbit on X^a x Lambda^c is isomorphic to such an orbit with fewer leaves, through its equality pattern. So P(a) needs only these orbits, and the orbits with a' < a distinct leaves are covered by P(a'), a' < a.)

- The *relevant levels* of (y, L) are Lambda(y, L) = {lambda(y_i, y_j) : i != j} u {l_1, ..., l_c}. This is a finite subset of Q. G maps relevant levels to relevant levels.
- For a >= 2, m_i = max_{j != i} lambda(y_i, y_j) is the *split level* of leaf i. For a = 1 put m_1 = -inf and o_{-inf}(y) = X.
- The *coarse skeleton* is s_0(y) = (o_{m_1}(y_1), ..., o_{m_a}(y_a)).

**Lemma 3.1 (fibres).** If z_i lies in o_{m_i}(y_i) for every i, then (z, L) lies in Sigma. So Lin(Sigma) = direct sum over (s_0, L) of tensor_i Lin(o_{m_i}(s_0)), and G maps the summand of (s_0, L) to the summand of g(s_0, L), factor by factor. PROVED.

*Proof.* Let i != j. Then lambda(y_i, y_j) <= m_i, so y_j does not lie in o_{m_i}(y_i). So z_i agrees with y_i on (-inf, m_i], and lambda(z_i, y_j) = lambda(y_i, y_j). Change the entries one at a time. All splits stay the same, and the markers do not change. By (F1) of [flrgen] 1.2 (the orbit of a tuple of leaves and levels is given by the equality pattern and the weak order of the splits and the levels), (z, L) lies in Sigma. ∎

For J subset of [a] put G_J(Sigma) = direct sum over (s_0, L) of tensor_{i in J} I(o_{m_i}(s_0)) (with the trivial factor F for i not in J). The subspaces F_J = sum_{(s_0, L)} tensor_{i in J} I tensor tensor_{i not in J} Lin are G-submodules, and Lin(Sigma) has a finite filtration with graded pieces G_J(Sigma), J subset of [a] (as in [flrgen] 3.3, CONFIRMED in [V2] 2.3).

**Lemma 3.2 (N-transitivity).** Let (w_1, ..., w_k) and (w'_1, ..., w'_k) be tuples of *atoms*: each w_i is a leaf, or a closed ball B(l_i, .) at a level l_i, and w'_i has the same kind and level. Suppose no atom lies inside another (as sets of leaves), and lambda(w_i, w_j) = lambda(w'_i, w'_j) for all i != j. Then some n in N_r maps w_i to w'_i for all i. PROVED.

*Proof.* Represent a closed ball B(l, w) by the word w cap (-inf, l). Two atoms that are not nested have their split below both levels. So the representatives have the same pairwise splits as the atoms. A flip at a level d < l maps B(l, w) onto B(l, flip(w)). A flip at a level d >= l maps B(l, w) onto itself. So it is enough to move the representatives by flips, and to check that the flips used fix the atoms already placed. Use induction on k.

k = 1. Let w Δ w' = {d_1 < ... < d_r}. The flip at d_1 with prefix w cap (-inf, d_1) maps w to w Δ {d_1}. Repeat this for d_2, ..., d_r. The result is w'.

k > 1. By induction some n_1 in N_r maps w_i to w'_i for i < k. Put v = n_1(w_k). Then lambda(v, w'_i) = lambda(w'_k, w'_i) for i < k. Let mu be the largest of these splits, reached at i_0. Both v and w'_k agree with w'_{i_0} on (-inf, mu) and differ from it at mu. So v and w'_k agree on (-inf, mu]. Every d in v Δ w'_k is therefore > mu. Move v to w'_k as in the case k = 1, with flips at levels d > mu and prefixes p = v cap (-inf, d) (updated after each flip). Each such prefix differs from every word of every atom w'_i (i < k) at the level lambda(v, w'_i) <= mu < d. So these flips fix the atoms w'_1, ..., w'_{k-1}. Flips preserve levels. So the product maps w_i to w'_i for all i. ∎

(This is the argument of [G] Lemma 1.2 and §11 D1, written for tuples.)

### 3.2 The cherry lemma: the pieces G_J with J != [a]

**Lemma 3.3 (cherry lemma).** Let J be a proper subset of [a]. Then G_J(Sigma) is a subquotient of Lin(X^{a'} x Lambda^{c + a - 1}) with a' <= a - 1. So P(a') for a' < a implies that G_J(Sigma) has finite length. PROVED.

*Proof.* Look at the leveled binary tree of y ([flrgen] Prop 2.1). For a leaf i, the *sibling subtree* of i is the set S_i of leaves k with lambda(y_i, y_k) = m_i. A *J^c-cherry* is a pair {i, k} of leaves outside J with S_i = {k} and S_k = {i}. Define the *generators*: the leaves y_j with j in J, and for each J^c-cherry {i, k} the open ball o_{m_i}(y_i). Let a' = |J| + (number of J^c-cherries). Each J^c-cherry uses two leaves of J^c, and J^c is not empty. So a' <= |J| + |J^c|/2 < a.

Claim: for every i not in J, the ball o_{m_i}(y_i) is a function of the generators and the relevant levels. If i lies in a J^c-cherry, o_{m_i}(y_i) is a generator or the sibling half of one. Otherwise S_i contains a generator g. Indeed, S_i is the set of leaves below one node of the tree, at a level > m_i. If S_i contains a leaf of J, take it as g. If S_i = {k} with k not in J, then m_k = m_i (a leaf l with lambda(y_k, y_l) > m_i would lie in S_i), so S_k = {i} and {i, k} is a J^c-cherry; this is the first case. If S_i has two or more leaves, all outside J, then a deepest internal node below S_i has two leaves; they form a J^c-cherry, and its ball, at a level > m_i, is the generator g. For every k in S_i, o_{m_i}(y_i) is the set of words that agree with y_k below m_i and differ from y_k at m_i. This set depends only on o_{m_i}(y_k), and o_{m_i}(y_k) contains the ball g (or the leaf g). So o_{m_i}(y_i) is a function of g and m_i.

Let Sigma_J be the G-orbit of (y_J, (o_{m_i}(y_i))_{i not in J}, L). By the claim, Sigma_J is the image of a G-orbit of tuples (z_1, ..., z_{a'}, levels) under a G-map: z_j = y_j for j in J, z = any leaf of the cherry ball for a J^c-cherry, and the levels are the a - 1 split levels and the c markers (a cherry ball is o_m(z) with m one of these levels). So Lin(Sigma_J) is a quotient of a summand of Lin(X^{a'} x Lambda^{c+a-1}). Finally G_J(Sigma) is the G-submodule of Lin(Sigma_J) equal to the intersection of the kernels of the maps that coarsen one leaf y_j (j in J) to o_{m_j}(y_j) (Lemma 3.1 applied to Sigma_J). For a' >= 1, Lin(X^{a'} x Lambda^n) is a summand of Lin(X^{a-1} x Lambda^n) (repeat a coordinate). For a' = 0 it is Lin(Lambda^n). ∎

*Examples.* For O_3 (c = 0), G_3, G_13, G_12, G_1, G_∅ are subquotients of Lin(X^2 x Lambda^2): G_3 has the generators x_3 and the cherry ball o_1 = o_p(x_1); G_12 has x_1, x_2; G_∅ has o_1 only (a' = 1). This explains why [fpgen] Thm 4.1 already settles G_1 and G_∅ ([V2] §4).

### 3.3 The top piece G_[a]: positions and fully deep pieces

Fix (s_0, L) and a leaf i. Let o = o_{m_i}(s_0) and let pi_0 = (the common prefix of o) = y_i cap (-inf, m_i]. For a finite non-empty set E of levels in (m_i, inf) put h_E = sum_{S subset of E} (-1)^{|S|} [pi_0 u S]. These vectors form a basis of I(o) (the h-basis of [G] §2.1, relative to o). By [G] Lemma 2.1 (CITED), the span of the h_E with max E >= t is the span of the pairs of o with split >= t, and the span of the h_E with max E > t is the span of the pairs with split > t. Let l_1 < ... < l_r be the relevant levels of (s_0, L) above m_i. The *position* of E is:
- "top" if max E > l_r (or r = 0);
- "gap below l_k" if l_{k-1} < max E < l_k (with l_0 = m_i);
- "at l_k" if max E = l_k.
Order the positions by the value of max E. For each position p, the span of the h_E (relative to every o_{m_i}(s_0)) with position >= p is G-stable, because G maps relevant levels to relevant levels and pairs to pairs. Taking the product over the a leaves (and a linear order that refines the product order) gives a finite G-stable filtration of G_[a](Sigma). Its graded pieces are indexed by *deep types* delta = (delta_1, ..., delta_a), one position type for each leaf, where the type names the position relative to the order pattern of Sigma (for example "gap below the second marker"). Write Pi_delta for the piece. It has the basis of the classes of h_{E_1} tensor ... tensor h_{E_a} tensor (s_0, L) with E_i of position delta_i.

Concretely ([fpgen] 4.2 and Lemma 4.4, same computation):
- "top": the factor is I of the open ball at level l_r (or o) that contains the leaf; the leaf is a *deep leaf*.
- "gap below l": the factor is I(R_l(o')), where o' is the open ball at the previous relevant level; the leaf acts as a closed ball at level l whose twins split in the gap; this is a *gap ball*.
- "at l": the factor is the direct sum over the closed balls c at level l inside o of the lines F eps_c, where eps_c is the class of a pair with split l in c; G acts on these lines with a sign. This is a *signed ball*.

**Lemma 3.4 (characteristic 2).** If char F = 2, a signed-ball factor "at l" is isomorphic to Lin(R_l(o)) (no sign), through the class of h_E (max E = l) |-> h_{E minus {l}}. Lin(R_l(o)) = I(R_l(o)) + F, with quotient F (sum of coefficients). Refine I(R_l(o)) again by the position of max E' relative to the relevant levels in (m_i, l). Its pieces are gap balls (below some l' <= l), or signed balls at some l' < l, which are again of the form Lin(R_{l'}(o)). Since l' < l, this recursion stops after at most r steps. PROVED ([fpgen] Lemma 4.4 (2) for the isomorphism; the rest is the same filtration argument).

So, in every characteristic, G_[a](Sigma) has a finite filtration whose pieces are of two kinds:
- (K1) *fully deep pieces* Pi_delta: every leaf is a deep leaf, a gap ball, or (only if char F != 2) a signed ball;
- (K2) pieces in which at least one leaf has the factor F of Lemma 3.4, that is, this leaf is coarsened to o_{m_i}(y_i). Let J be the set of leaves that are not coarsened; it is a proper subset of [a]. The factor F of leaf i is the image of the sum-of-coefficients map, so G acts on it through the summand index (s_0, L). For i in J, the factor of leaf i is a subquotient of Lin(o_{m_i}(s_0)) cut out by spans of pairs with split >= or > a relevant level. All relevant levels of (y, L) are functions of the tuple (y_J, (o_{m_i}(y_i))_{i not in J}, L) (disjoint open balls have a well defined split). So the piece is a subquotient of Lin(Sigma_J) in the notation of Lemma 3.3. By the proof of Lemma 3.3, Lin(Sigma_J) is a quotient of a summand of Lin(X^{a'} x Lambda^{c+a-1}) with a' <= a - 1.

*Check against [flrgen] Prop 3.3.* For O_3 and J = [3] the leaves x_1, x_2 have no relevant level above p, so they are deep leaves. Leaf x_3 has the relevant level p above q. The three types of x_3 give D_top (top), M_= (at p) and M_< (gap below p). In characteristic 2, M_= = Lin(R_p(o_3)) tensor ... has the gap-ball part N_1 = M_< and the coarse part N/N_1 = G_12 (a (K2) piece). This is exactly the structure that [flrgen] found (lengths 2 + 2 + 2, and 2 + 6 + 2 in characteristic 2).

### 3.4 Fully deep pieces have finite length (the precise factorisation lemma)

**Theorem 3.5 (fully deep pieces).** Let Pi = Pi_delta be a fully deep piece of G_[a](Sigma) (type (K1)). Then Pi has finite length, over every field (signed balls occur only if char F != 2). More precisely, let Gamma be the group of permutations sigma of [a] with (y o sigma, L) in Sigma, and let C_1, ..., C_K be representatives of the finitely many G-orbits of *normalised cogs* defined below. Then the map U |-> (W_U(C_k))_k is injective and keeps strict inclusions, and

  length(Pi) <= |Gamma| * sum_k length_{Aut(Q)_{Lambda_k}} Lin(Lambda^c) < inf,

where Lambda_k is the finite set of relevant levels of C_k (without markers). PROVED.

*Definitions for the proof.* A *cog* of Pi is a vector C tensor L', where C = tensor_i r_i and r_i is a pair of atoms in the fibre of leaf i: for a deep leaf, r_i = [pi_i] - [pi_i u {t_i}] with pi_i a word of o_{m_i}(s_0) and t_i > max pi_i; for a gap ball below l, the same pair of words read as closed balls at level l; for a signed ball at l, r_i = eps_c. The *twin level* of r_i is t_i (for a signed ball, l). The cog lies in Pi (for the markers L' of its support) if each t_i has position delta_i. Its *type* is the G-orbit of the tuple (base words, twin words, L'). A cog is *normalised* if its markers are not part of the type: for C = tensor r_i, the set Lambda(C) of its relevant levels is {splits of the base words} u {levels l of the gap and signed balls that are splits} u {t_i}. For a normalised cog C and a submodule U of Pi put

  W_U(C) = { (m_sigma)_{sigma in Gamma} : sum_sigma (C . sigma) tensor m_sigma lies in U },

where m_sigma ranges over combinations of marker tuples L' such that every C . sigma tensor L' lies in Pi, and C . sigma is C with the factors permuted by sigma (the same pairs, at the positions given by sigma). Let H(C) be the pointwise stabiliser in G of all words of C.

*Step 0 (H(C) acts on markers through Aut(Q)_{Lambda(C)}).* An element of H(C) fixes the levels Lambda(C). Conversely, let alpha in Aut(Q) fix Lambda(C) pointwise. Then alpha~ maps the words of C to atoms with the same splits and levels, and by Lemma 3.2 some n in N_r maps them back. So n alpha~ lies in H(C) and acts on markers as alpha. Hence the H(C)-submodules of Lin(markers) are its Aut(Q)_{Lambda(C)}-submodules, and W_U(C) is an Aut(Q)_{Lambda(C)}-submodule of a direct sum of |Gamma| copies of a summand of Lin(Lambda^c). By [fpgen] Lemma 2.2 (C3, CONFIRMED) and [YBK] (C7), its length is at most |Gamma| * length_{Aut(Q)}(Lin(Lambda^c x Lambda^{|Lambda(C)|})) < inf.

*Step 1 (flips act factor by factor).* Let phi be the flip at level t with prefix pi, where t lies in the gap (or the top gap) of leaf i and pi extends the prefix of o_{m_i}(s_0). The atoms of the other leaves are not in o_{m_i}(s_0) (Lemma 3.1), so phi fixes them, and it fixes all levels and markers. On factor i, phi acts by the flip formula (F1) of [fpgen] §1: for E subset of (-inf, t), (phi - 1) h_E = -(-1)^{|pi'|} [pi' subset of E] r_{t, pi'}, where pi' is the part of pi in the gap and r_{t, pi'} = [pi_0 u pi'] - [pi_0 u pi' u {t}]. In particular (phi - 1) h_E does not depend on E once E contains pi'.

> **Correction to Step 2 (2026-12-22).** Do not process the balls in the fixed order i = 1, ..., a. Use the rule of `12c-bhk-fl-odd.md` §3.2: at each step, process the ball with the largest current maximum. A fixed order can fail in characteristic ≠ 2 when an element of Gamma exchanges a signed ball with a deep leaf or a gap ball. Then the sign flip can raise a smaller key of another labelling to M_i, and this term survives, so (*) is false. `12b-bhk-one-tree-check.md` Part 2 has an example. With the rule, Lemma 3.1, Lemma 3.2 and Corollary 3.3 of `12c-bhk-fl-odd.md` prove (*). Steps 0, 1, 3 and 4 do not change.

*Step 2 (isolation).* Let 0 != u in U. Fix a coarse skeleton s_0 that occurs in u. Write the Gamma-translates s_0 . sigma of s_0, and read every term of u with skeleton s_0 . sigma in the labelling of s_0: its factor at the ball o_{m_i}(s_0) is h_{E_i}. Process the balls i = 1, ..., a in turn. For ball i: if it is a signed ball, its factor in a term is h_{E_i} with max E_i = l, where l = l(L') is the level of the signed ball for the markers L' of the term. Let M_i be the largest max E_i over the current support, and let pi_i be maximal for inclusion among the E_i with max E_i = M_i. Apply phi_i - 1, where phi_i is the flip at the level M_i itself with prefix P_i = pi_0 u (pi_i minus {M_i}). In the piece, h_E (max E = M_i) is the sum over S' subset of E minus {M_i} of (-1)^{|S'|} eps_{B(M_i, pi_0 u S')}. The flip negates eps_{B(M_i, P_i)} and fixes the other lines at M_i. So (phi_i - 1) h_E = -2 (-1)^{|pi_i| - 1} eps_{B(M_i, P_i)} if pi_i minus {M_i} is a subset of E, and 0 otherwise; by maximality only E = pi_i survives. A term with signed level l' < M_i goes to a combination of pairs with split M_i > l'. Such pairs have a higher position than "at l'", so their class in Pi is 0. Since char F != 2, the factor -2 is invertible. Otherwise (a deep leaf or a gap ball), let M_i be the largest max E_i over the current support, let pi_i be maximal for inclusion among the E_i with max E_i = M_i, choose t_i with M_i < t_i < (the next relevant level above M_i of every marker tuple of the support), and apply phi_i - 1, where phi_i is the flip at level t_i with prefix pi_0 u pi_i. By Step 1 and the maximality of pi_i, exactly the terms with E_i = pi_i survive, and their factor i becomes -(-1)^{|pi_i|} r_{t_i, pi_i}. Choose each t_i closer to M_i than any other point of the finite set of positions, levels and markers that occur, and put t_i = t_j when M_i = M_j. Then the t_i have the same weak order as the M_i, also relative to all relevant levels. After all a balls:

  P u = ± sum_sigma (C . sigma) tensor m_sigma,   (*)

where C = tensor_i r_{t_i, pi_i} (for a signed ball, the factor is eps_{B(M_i, P_i)} and there is no t_i), and m_sigma is the vector of coefficients of u at the terms with skeleton s_0 . sigma and E = (pi_i)_i *exactly*, over all marker tuples. So (m_sigma) lies in W_U(C). Terms with a skeleton outside the Gamma-orbit of s_0 are killed. Indeed, expand a term into tensors of atoms. The atoms of one tuple are pairwise not nested, and the flips phi_i move atoms of the disjoint balls o_{m_i}(s_0). So a tensor of atoms survives only if, for each i, exactly one coordinate sigma(i) lies in o_{m_i}(s_0). Take leaves z_k inside these atoms. Then lambda(z_{sigma(i)}, z_{sigma(j)}) = lambda(y_i, y_j) (Lemma 3.1). Hence the coarse skeleton of the term is s_0 with the coordinates permuted by sigma. Also (y o sigma^{-1}, L') lies in Sigma, and the splits of y o sigma^{-1} take the same finite set of values in the same weak order as those of y; an order-preserving self-map of a finite set is the identity, so the splits of y o sigma^{-1} equal those of y, and (y o sigma^{-1}, L) lies in Sigma. So sigma lies in Gamma, and every element of Gamma preserves all splits.

*Step 3 (moving the twin levels down).* For every marker tuple L' of the support of m, the level M_i and the level t_i lie in the same gap of (s_0, L') (the term (s_0, L', pi) lies in Pi, and nothing relevant lies in (M_i, t_i)). Let alpha in Aut(Q) map each t_i to M_i and fix the other relevant levels and all markers of supp(m); it exists because the t_i have the order pattern of the M_i. By Lemma 3.2 there is n in N_r with g = n alpha~ in G mapping the base words of C back to the base words pi_0 u pi_i. Then g applied to (*) gives ± sum_sigma (C' . sigma) tensor m_sigma in U, where C' = tensor_i r_{M_i, pi''_i} is a cog with twin levels M_i, based at the same balls. By Lemma 3.2 again (N_r fixes markers), every tensor product of pairs with splits M_i at these balls, permuted by sigma and tensored with m_sigma, lies in U. Now h_{pi_i} is a combination of pairs with split exactly max pi_i = M_i ([G] Lemma 2.1, proof). So

  v := sum_sigma (tensor_i h_{pi_i}) . sigma tensor m_sigma  lies in U,

and v is exactly the part of u at the terms (s_0 . sigma, L', (pi_i)). (For a signed ball, the factor of C is already a line at the level M_i, there is no twin level to move, and h_{pi_i} is the combination of the lines eps_{B(M_i, pi_0 u S')} given above; Lemma 3.2 moves eps_{B(M_i, P_i)} to each of them, up to sign.) So u - v lies in U and has a smaller support.

*Step 4 (conclusion).* By induction on the support, every u in U lies in the span of the G-translates of the vectors sum_sigma (C . sigma) tensor m_sigma with (m_sigma) in W_U(C), where C runs over cogs with twin levels in the gaps. The tuple of t_i can be replaced by any tuple with the same order pattern (a reindexing that fixes the markers, as in Step 3). So C can be taken among the normalised representatives C_1, ..., C_K: one for each G-orbit of (base configuration of a atoms, order pattern of the twin levels in the gaps); there are finitely many. If W_U(C_k) = W_{U'}(C_k) for all k, then U = U'. If U is a proper subset of U', then W_U(C_k) is a subset of W_{U'}(C_k) for all k, with one strict inclusion. With Step 0 this gives the bound. ∎

*Remarks.* (1) For Sigma = an orbit of leaves (c = 0) and delta = all "top", Theorem 3.5 is [flrgen] Thm 3.2 (2) with the weaker bound |Gamma|. (2) For a = 1, the gap pieces are [fpgen] Lemma 4.3 (slot lemma) and the signed pieces are [fpgen] Lemma 4.4 (1); the proof above follows those proofs. (3) The key point, which [flrgen] §3.4 calls "the twin region of a D-atom depends on the top relevant level of the whole configuration", is handled by the positions: in a fully deep piece every atom twins inside a *gap* of the finite chain of relevant levels, and no marker lies inside a gap. So a reindexing that fixes all markers moves the twin level to the level of the leading h-basis term.

*Precision on Step 0 (markers at ball levels).* A gap ball or a signed ball can sit at a level l that is a marker. Then the closed balls of the factor depend on the marker tuple. I therefore record a cog by *words*: the base word pi_0 u pi_i and the twin word pi_0 u pi_i u {t_i} (all positions below l), and C tensor L' means "read these words as closed balls at the level l(L') given by L'". This reading is G-equivariant. H(C) is the pointwise stabiliser of these words, Lambda(C) is the set of their pairwise splits, and Step 0 applies as written. Isolation (Step 2) is unchanged, because a flip at a level below l acts on a word and on its closed ball at level l in the same way.

### 3.5 The main theorem

**Theorem 3.6 (FL for one tree, with level markers).** For every field F and all a, c >= 0, Lin_F(X^a x Lambda^c) has finite length as a G-module. In particular FL_r(F) holds: Lin_F(X^a) has finite length for every a. PROVED.

*Proof.* Strong induction on a. P(0) is [YBK] (C7). Let a >= 1 and assume P(a') for all a' < a (this covers the case a' = 0 of Lemma 3.3). Lin(X^a x Lambda^c) is the direct sum of the modules Lin(Sigma) over the finitely many G-orbits Sigma. An orbit whose leaf entries are not distinct is isomorphic to an orbit of X^{a'} x Lambda^c with a' < a (equality pattern), so P(a') covers it. Let Sigma have a distinct leaves. Lin(Sigma) has the finite filtration of §3.1 with pieces G_J(Sigma). For J != [a], G_J(Sigma) has finite length by Lemma 3.3 and P(a'), a' < a. G_[a](Sigma) has the finite filtration of §3.3 and Lemma 3.4. Its pieces of kind (K1) have finite length by Theorem 3.5. Its pieces of kind (K2) have finite length by the cherry lemma and P(a'), a' < a. A module with a finite filtration whose pieces have finite length has finite length. ∎

**Corollary 3.7.** For every field F:
(1) Lin_F(X^a) and Lin_F(Y^a) have finite length for every a (FL_r and its mirror, by the reversal theta).
(2) Every orbit in T_r^eq that is a quotient of an orbit of tuples of leaves and levels has a permutation module of finite length; in particular Lin(Sk) for every skeleton, and the open layers G_1, G_3, G_∅ and (in characteristic 2) G_13 of Lin(O_3) listed in [flrgen] §3.3.
(3) Lin_F(X^(3)) has finite length in every characteristic. The lower bounds 120 (char != 2) and 156 (char 2) of [V2] Prop V.1 stay the best known values; Theorem 3.5 gives an explicit, but large, upper bound.
(4) By [G] Thm 5.1 (FL(T) iff FL_r and FP), FL for T is now equivalent to FP alone: S tensor S' has finite length for every simple subquotient S of Lin(X^a) and S' of Lin(Y^b). PROVED (from Theorem 3.6 and the cited reduction).

*How this answers [V2] §6 on [flrgen] C11.* The undefined notions get these definitions.
- "Free atom": a leaf of the orbit (a coarsened leaf is not free; it is a function of the generators of the cherry lemma).
- "Height of an atom": its position in the finite chain Lambda(y, L) of relevant levels (§3.3).
- "Previous level": the previous element of this finite chain, not of Q.
- "Factorisation with parameters": Theorem 3.5. The lattice of a fully deep piece embeds into a product of lattices of Aut(Q)_{Lambda_k}-submodules of |Gamma| copies of Lin(Lambda^c).
- Termination: the outer induction is on the number a of leaves, for all c at once (markers are free). The inner recursion of Lemma 3.4 lowers the level of a signed ball inside a finite chain. No induction on imaginary orbits of the same size is needed: the cherry lemma shows that every coarsening that is not "deep" lowers the number of independent leaf-like generators.

---

## 5. Strongest proved result, and what is left

**Proved here (every field, every characteristic):**
- Theorem 3.6: Lin_F(X^a x Lambda^c) has finite length for all a, c. So FL_r holds for every a, and (by the reversal theta) its blue mirror holds too.
- Theorem 3.5 (precise factorisation lemma): the lattice of every fully deep piece embeds into a finite product of lattices of Aut(Q)_{Lambda_k}-submodules of |Gamma| copies of Lin(Lambda^c).
- Lemma 3.3 (cherry lemma): the non-top pieces G_J of Lin(Sigma) have fewer independent leaf-like generators.
- Section 4: (P) fails for T* and T*_<; the real main step (MS^eq) holds for T* anyway (Theorem 4.3); the Ramsey route reduces to the imaginary main step for the sorts of levels and balls of T*_< (Corollary 4.4); Evans' results give no FL.
- Section 2: bounded generation degree implies FL (Theorem 2.3); leaves have no algebraicity (Lemma 2.2).

**What is left for FL of T.**
1. By [G] Thm 5.1 (CONFIRMED in round 1, V2-modules-check C12) and Theorem 3.6, FL for T over F is equivalent to FP(F): S tensor S' has finite length for every simple subquotient S of Lin(X^a) and S' of Lin(Y^b). This is now the only open part. For d <= 2 it holds (round 1). For d = 3 it holds in characteristic != 2 for the two mixed patterns ([fp21], CONFIRMED), so T has FL at d = 3 in characteristic != 2: Lin(T^3) is the sum of the parts with colour patterns (3,0), (2,1), (1,2), (0,3); the pure parts are Lin(X^3), Lin(Y^3) (Theorem 3.6) and the mixed parts have length 186 ([fp21]). In characteristic 2 the mixed part Lin(X^(2) x Y) is still open.
2. A natural next step: the method of Section 3 may extend to the fibre product. In Lin(X^a x Y^b x Lambda^c) a red leaf and a blue leaf have no split, and their relative position is only the order of their levels. The cherry lemma works colour by colour. The new difficulty is in the fully deep pieces: a red twin lives in a red gap (above the red top level) and a blue twin in a blue gap (below the blue bottom level), and the "free red levels that no operator detects" of [V1] (rows f1, g of A_r tensor I_Y) show that in characteristic 2 the red markers can sit inside a blue gap. Step 3 of Theorem 3.5 needs "no marker inside a gap"; for mixed pieces a blue atom's levels act as markers for the red atoms and conversely. I did not work this out (OPEN).
3. The exact lengths of Lin(X^(3)): lower bounds 120 / 156 ([V2] Prop V.1); the upper bound from Theorem 3.5 is not computed (OPEN).
4. An explicit generation-degree bound D(a) (Section 2; OPEN, not needed).

**Corollary 5.1 (FL for T at d = 3, characteristic != 2).** If char F != 2, then Lin_F(T^d) has finite length for d <= 3. PROVED.

*Proof.* Lin(T^3) is the direct sum of the modules Lin(Z_1 x Z_2 x Z_3) with each Z_k in {X, Y}. The pure parts Lin(X^3) and Lin(Y^3) have finite length by Theorem 3.6 and its mirror. Each mixed part (2 red, 1 blue) or (1 red, 2 blue) has length 186 by [fp21] (CONFIRMED after repair in [V1]; see the progress file). The case d <= 2 is round 1. ∎

---

## 6. Computations

Code: `proof/12-bhk/code/round3/flrall/fdm_check.py` (pure Python 3, exact integers).

- **C1 (isolation identity (*) of Theorem 3.5, Step 2).** Command: `cd proof/12-bhk/code/round3/flrall && for s in 1 2 3 4; do python3 -I fdm_check.py $s 300; done`. Three cases. (A) a = 2, one marker l, leaf 1 a deep leaf and leaf 2 a gap ball below the marker, with terms on several marker values (Gamma = 1). (B) A cherry with a marker below it, both leaves deep, terms on both skeleta s_0 and s_0 . sigma (Gamma = Z/2). (C) Leaf 1 deep and leaf 2 a signed ball at the marker level l, with l varying over the terms; here the program works in the piece Pi (h-basis, terms of other positions are set to 0) and uses the flip at the level M_i itself, as in the corrected Step 2. For random u (up to 6 terms, coefficients in [-3, 3]) the program runs the procedure of Step 2 and compares P u with ± sum_sigma (C . sigma) tensor m_sigma (with the factor -2 for the signed ball). Output: 0 mismatches in all 12 runs (300 trials each). Negative control: `python3 -I fdm_check.py 3 300 --negative` takes a minimal instead of a maximal set pi_i. It gives 4 mismatches in (B) and 1 in (C) (with a small pool of positions so that nested sets occur), and 0 in (A). So the control detects the error, but it is weak.

This check tests the key identity on random vectors. It does not replace the proof, and it does not compute a length.

---

## 7. Claims

| id | claim | status | where |
|---|---|---|---|
| 1 | Leaves have no algebraicity: a G_(A)-fixed vector of Lin(X^a) is supported on A^a | PROVED | 2.2 |
| 2 | Bounded generation degree gen(W) <= D for all W implies FL_r(a) (chains of length <= 2^{aD}) | PROVED | 2.3 |
| 3 | Fibres: Lin(Sigma) = sum over coarse skeleta of tensor products of Lin(o_{m_i}) | PROVED | 3.1 |
| 4 | Cherry lemma: G_J (J != [a]) is a subquotient of Lin(X^{a'} x Lambda^{c+a-1}), a' < a | PROVED | 3.2 |
| 5 | Positions and fully deep pieces; char 2 signed balls become Lin(R_l) and recurse | PROVED | 3.3, 3.4 |
| 6 | Fully deep pieces have finite length (precise factorisation lemma, fixes [flrgen] C11 / [V2] §6) | PROVED; C1 COMPUTED | 3.5 |
| 7 | Lin_F(X^a x Lambda^c) has finite length for all a, c and every field F; so FL_r holds | PROVED | 3.6 |
| 8 | FL for T is equivalent to FP (with [G] Thm 5.1) | PROVED | 3.7, 5 |
| 9 | T has FL for d <= 3 in characteristic != 2 | PROVED (uses [fp21]) | 5.1 |
| 10 | The pivot property (P) fails for T*, T*_< and T_r | PROVED | 4.2 |
| 11 | Real main step for T*: D_top(O*) is simple and essential, BLin^eq = Cog on every real G*-orbit | PROVED | 4.3 |
| 12 | Ramsey route: W = W^eq for T*_< reduces to the imaginary main step on levels and balls | PROVED (reduction, uses [P11] Thm B) | 4.4 |
| 13 | Evans' Thm 3.8, Cor 3.9, Lemma 3.10 do not give FL_r in any characteristic | PROVED (by inspection) | 4.5 |
| 14 | FP in general; Lin(X^(2) x Y) in characteristic 2; exact length of Lin(X^(3)) | OPEN | 5 |
| 15 | FL implies bounded generation degree (converse of claim 2) | OPEN | 2.4 |
