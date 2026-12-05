# 12b-check1. Referee check of `proof/12b-sorts-group.md` (line-by-line lens)

**Status of this file.** Finished (one run).

**Checked report.** [12b] = `proof/12b-sorts-group.md`. Other sources: [11] = `proof/11-imaginaries.md`; [11a], [11b], [11c] = `proof/11a-imaginaries-d1.md`, `proof/11b-imaginaries-main-step.md`, `proof/11c-imaginaries-reconstruction.md`; the note `experiment.tex` (`defn:least-supports`, `rmk:supports`, `thm:kpt`, `lem:fixed-classes`, `lem:support`); [Ev] = Evans, *Permutation modules for Ramsey structures* (scratchpad, `dl/evans/evans.txt`: Cor. 1.5, Def. 2.4, Prop. 2.5, Thm. 2.8, §1.3).

**Verdict marks.** *correct*; *correct after repair* (the repair is given here); *gap* (a step is missing and I could not close it); *wrong* (a false step or a counterexample); *not checked*.

**Method.** I read [12b] completely. I checked every proof marked PROVED against the exact definitions ([11] §2, [11a] Def. 3.1 and 3.6, [11c] Def. 1.2 and 3.1, the note), against the exact hypotheses of every result it uses, and in the degenerate cases. I reran the computations of [12b] §7. I wrote one new Rust program, `experiments/local-coefficients/examples/check12b_crel_moves.rs`, that tests the constructions of Propositions 5.5 and 5.6 on random finite trees (Section 7 below). I did not edit [12b] or any other report.

---

## 0. Result

**No claim of [12b] marked PROVED or FALSE is wrong.** The new theorem (Theorem 5.7: W = W^eq for the convexly ordered binary branching C-relation at level 2, over every field) is correct. Its proof rests on Lemma 5.2 (seven invariant relations), Lemma 5.3 (re-attaching a branch), Lemma 5.4 (supports), Propositions 5.5 and 5.6, and Theorem B ([11c] Thm. 4.4, checked). I checked each step by hand, and the program of Section 7 confirms the constructions of Propositions 5.5 and 5.6 on 10 000 random configurations, with a negative control.

I found one small error, in a consistency check that is not a claim of the table (E1 below), and six presentation points (N1 to N6). None of them changes a status.

| # | claim of [12b] (structured summary) | verdict | where in this file |
|---|---|---|---|
| 1 | Lemmas 2.1, 2.2: K_v is open, contains G_T, K_v = G_c; K_v = G gives v ∈ Cog^ex_F(X) (Ramsey age, \|X\| ≥ 2) | correct | §2.1, §2.2 |
| 2 | Lemma 2.3 (Evans form) and Remark 2.4 (dual form from [Ev] Cor. 1.5) | correct | §2.3, §2.4 |
| 3 | Lemmas 2.5, 2.6: push-forward of extractable vectors; a least relation and one extractable difference | correct | §2.5, §2.6 |
| 4 | Lemmas 3.2, 3.3: (LS^eq_⊆) fails when a sort with ≥ 2 elements is a proper quotient; under (AD), (LS^eq_dcl) ⟺ (EI_pt) | correct | §3.1, §3.2 |
| 5 | Prop. 3.4: "every Ramsey structure with no algebraicity has least supports in A^eq" is FALSE (C-relation); G_n = K' | correct (refutation valid for Definition 3.1; see N6) | §3.3 |
| 6 | Prop. 3.5, Rem. 3.6: (Q², E, <_lex) satisfies (EI_pt); least supports and a Ramsey age give (EI_pt) | correct | §3.4, §3.5 |
| 7 | Lemma 4.1: support lemma in A^eq | correct | §4.1 |
| 8 | Lemma 4.3, Ex. 4.4: movers under (D2); without (D2) an atom can be defined by the other atoms | correct (nit N2) | §4.2 |
| 9 | Lemma 5.2: seven invariant relations on the increasing pairs; N primitive | correct | §5.2 |
| 10 | Prop. 5.5: n − q extractable; BLin^eq_F(N) = Cog^ex_F(N) | correct | §5.5 |
| 11 | Prop. 5.6: 4-cycles of flags extractable; BLin^eq_F = Cog^ex_F on F_L, F_R | correct | §5.6 |
| 12 | Thm. 5.7: W = W^eq for every W at level 2, every field | correct | §5.7 |
| 13 | Cor. 5.8: (MS-sort) for the sorts of B_2[Q] of the C-relation | correct, conditional on the unchecked claim of [11] Rem. 3.8, as [12b] says | §5.8 |
| 14 | COMPUTED: 7 relations; 72 + 4708 instances over F_2 and 168 over F_3 with W = W^eq | reproduced | §7 |
| 15 | OPEN: Problem 5.2 and Strategy B in general | agreed (not a claim to check) | — |

**Error found.**
- **E1** ([12b] §6.2, first bullet). For (Q, E, <) with 3 ≤ n < ω classes and v = C_1 − C_2, the report says K_v = G_{{C_1, C_2}} and that the K_v-orbit sums of v are 1, −1, 0. This holds only if char F ≠ 2. In characteristic 2, v = C_1 + C_2, so K_v is the *setwise* stabiliser of {C_1, C_2}. Its orbits on the classes are {C_1, C_2} and the other classes (for n = 3: {C_3}), and every orbit sum of v is 0, while v ∉ U = Cog^ex_F(X) = 0. *Repair:* state the case char F = 2 separately. The conclusion "no contradiction" stays true, since Lemma 2.3 needs an extremely amenable K_v, and the structure is not Ramsey. In fact the corrected example is a better test: it shows that the Evans form (Lemma 2.3) fails without the Ramsey property. (For n > 3 and char F ≠ 2, the K_v-orbits are {C_1}, {C_2} and the other classes, not "the three classes".)

**Presentation points (nits).**
- **N1** (§0 item 5). "The C-relation is a second structure, after (Q², E, <_lex), for which W = W^eq holds at level 2 while W ≠ Ŵ for some W." This is true among the *checked* results on Ramsey structures, over every field. It should say so: [11] row 64 (the grid, unchecked) also claims W = W^eq at every d, and (Q, E, <) with n = ω (not Ramsey) satisfies W = W^eq at level 2 when char F ≠ 2 ([11] row 63).
- **N2** (Example 4.4). The points 3 and 4 occur in T only as maxima of 2-sets. In B_2[Q] they are elements of the sort of maxima (interdefinable with elements of the sort of minima). "Elements of the sort of minima" should be "elements of the sorts of minima and maxima". The argument is not affected.
- **N3** (Lemma 5.4). "The five kinds of elements" should be six (pairs, leaves, nodes, flags of F_L, flags of F_R, ⋆). In (1), "every support of k lies in cone(k)" should read "every support of k listed above lies in cone(k)". Also, (1) has a shorter proof: for every y that does not define n, *every* listed support of y already misses L_n or R_n (a listed two-leaf support meets both cones only if its leaves are a ∈ L_n and b ∈ R_n, and then y is the pair (a, b), the node n or a flag at n, which define n). The program of §7 confirms this.
- **N4** (Remark 3.6). "Lemma 4.1 with 𝒴 = 𝒫 is `lem:support`" is loose. `lem:support` does not assume (AD) and derives hypothesis (i) of Lemma 4.1 from least supports; it needs movers that fix the other points. Under (AD), the two statements agree. A remark only.
- **N5** (the obstacle, §0 and the structured summary). "The first property fails for the C-relation" should read "(EI_pt), the a priori form of the first property, fails for the C-relation". For the C-relation itself at d = 1, K_v = G for every v (the only sorts are L and ⋆), so c_v = ⋆ is coded. [12b] Remark 4.2 (3) says this correctly.
- **N6** (Prop. 3.4 and the FALSE verdict). The verdict depends on Definition 3.1, where supports are finite sets of *point-imaginaries*. This is the natural choice for Problem 5.2, and [12b] states it. With supports among all imaginaries, the definability form is trivial ({c} supports c) and the inclusion form fails trivially. Also, since 𝒫 = L ∪ {⋆} for the C-relation and A has no algebraicity, the failure of (EI_pt) there is equivalent (by Lemma 3.3) to the known failure of least supports up to length 2 ([11] row 58). Proposition 3.4 gives a direct proof and the new identification G_n = K'.

---

## 1. Setting and Fact 1.1 ([12b] §1)

- *Fact 1.1 (a).* Correct. It is the construction of Steps 1 and 2 of `lem:support`, and it is also stated in [Ev] §1.3. The relation is well defined because G_D ⊆ H. The class c is an imaginary at level |D| (take the increasing enumeration of D).
- *Fact 1.1 (b).* Correct ([11] rows 11, 12).
- *Fact 1.1 (c).* Correct. The proof of `thm:kpt` cites [BPT13] Lemma 13 for exactly this: an open subgroup of an extremely amenable group is extremely amenable.
- *U is G-invariant and U ⊆ BLin^eq_F(X).* Correct: [11c] Def. 3.1 (3) (the sets of extractable vectors are G-invariant) and [11c] Lemma 3.2 (2). A sort is a relevant imaginary orbit for d = 1.

## 2. The fixed-point step and the Evans form ([12b] §2)

### 2.1 Lemma 2.1 — correct

The subgroup computation is right, and G_T fixes v. G_T is open, since each atom has an open stabiliser. Fact 1.1 (a) gives c, and G_T ⊆ K = G_c says that T defines c.

### 2.2 Lemma 2.2 — correct

I reread the proof of `lem:fixed-classes` (lines 4692 to 4798 of `experiment.tex`). It uses: (y1) to (y3) and Tychonoff (no hypothesis on Q); the invariance of U; continuity in Step 3, which needs only that "π' agrees with π on D'" is an open condition; and transitivity on Q in Step 4. For the G-set X, the condition π^(-1)π' ∈ G_{D'} is open (D' is a finite set of imaginaries, each with an open stabiliser), G is transitive on X, and G is extremely amenable (`thm:kpt`). The coefficient sum of v is 0 because X × X is an invariant relation other than equality (|X| ≥ 2). So the proof applies. Degenerate case: |X| = 1 is excluded by hypothesis. There the sum argument fails, but the conclusion holds anyway: every element defines ⋆, so ⋆ is intrinsically extractable (P = 1) and Cog^ex_F({⋆}) = Lin_F {⋆}.

### 2.3 Lemma 2.3 — correct

"⇒": U is G-invariant, so v ∈ U gives K = G, and the only K-orbit is X, with sum 0. "⇐": K is open (Lemma 2.1), hence extremely amenable (Fact 1.1 (c)); U is K-invariant; K fixes v modulo U by definition. [11b] Lemma 5.0 (checked, [11] row 16) applies: its Step 4 needs only that χ is constant on λ·O for each K-orbit O, and only finitely many K-orbits meet the support of v. The proof works verbatim for the G-set X. See E1 for the consistency check in [12b] §6.2.

### 2.4 Remark 2.4 — correct

[Ev] Cor. 1.5 is stated for "W a sort in M^eq" and "S the support of x" (the set of atoms, [Ev] Def. 2.4). So it applies directly to the sort X with S = T; no constants are needed (the repair of [11] row 25 concerns S ≠ ∅). The duality step: BLin^eq_F(X) ∩ Lin_F T is the annihilator in F^T of 𝒦(T), so its annihilator is 𝒦(T). For the equivalence, a vector with atoms T' ⊆ T is handled by Cor. 1.5 with T', and every G_{T'}-invariant function is G_T-invariant; so using G_T for all vectors supported in T is legitimate. The equivalence stated in italics follows.

### 2.5 Lemma 2.5 — correct

If y does not define f(e), then y does not define e, because G_e ⊆ G_{f(e)}. And P, g commute with f_*. The remark after it (f_* kills BLin^eq_F(I) if f is not injective) is right: the fibres of f form an invariant relation other than equality.

### 2.6 Lemma 2.6 — correct

BLin^eq_F(X) is the set of vectors whose ≈-class sums vanish, because each class of a coarser relation is a union of ≈-classes; this set is spanned by the differences x − x' with x ≈ x'. The relation x ≡ x' :⟺ x − x' ∈ Cog^ex_F(X) is an invariant equivalence relation, and it is not equality by hypothesis. So it contains ≈. Note: the hypothesis needs only x − x' in the *span* Cog^ex_F(X), not that x − x' is extractable; the structured summary says "extractable", which is a special case.

## 3. Least supports in A^eq ([12b] §3)

### 3.1 Lemma 3.2 — correct

{a} and {x} are supports of x = [a]. They are disjoint, since x is a class with at least two points and the sorts are pairwise disjoint ([11a] Def. 3.1). The empty set is not a support, since G is transitive on X and |X| ≥ 2. The lemma is correct and elementary; it shows that inclusion is the wrong order.

### 3.2 Lemma 3.3 — correct

(1) is immediate. (2): D = dcl_𝒫(Y_0) is finite, because there are finitely many sorts (finitely many orbits of points, each with finitely many invariant relations) and the open group G_{Y_0} has finitely many orbits on each sort. For g ∈ G_c, g(Y_0) is again a support of c with the (LS^eq_dcl) property (G_{g(Y)} = g G_Y g^(-1)). Since Y_0 is a support, it defines every element of g(Y_0), so g(Y_0) ⊆ D. So each y ∈ Y_0 has a finite G_c-orbit, and (AD) for the one-element set {c} gives G_c ⊆ G_y. Here c is an imaginary and y a point-imaginary, so (AD) as in [11] Def. 2.6 applies.

### 3.3 Proposition 3.4 — correct

𝒫 = L ∪ {⋆}, since G is transitive and primitive on L ([11b] (F6)). For a leaf u, choose x' ∈ L_n, y' ∈ R_n outside {u} (both cones are infinite, (F3)); then meet(x', y') = n, so G_{{x',y'}} ⊆ G_n, and no algebraicity gives an element of G_{{x',y'}} that moves u. So G_n fixes no leaf, and G_n = G_Y forces Y ⊆ {⋆} and G_n = G, which is false. (LS^eq_dcl) then fails by Lemma 3.3 (2) (the age is Ramsey, so (AD) holds), and (LS^eq_⊆) implies (LS^eq_dcl). The identification G_n = K': "⊆" holds because G_n maps the class L_n × R_n onto itself; "⊇" uses that n is the least node meet(a, b) with a ∈ L_n and b ∉ L_n, and automorphisms preserve the tree order. I checked the case distinction (b ∈ R_n gives n; b outside cone(n) gives a proper ancestor of n). See N6 for the scope of the FALSE verdict.

### 3.4 Proposition 3.5 — correct

I checked each step.
- The description of G as Aut(Q, <) ≀ Aut(Q, <) is [11a] Setting 4.6. Formula (3.1): h^(-1)(c', t) = (h_0^(-1)(c'), h_{h_0^(-1)(c')}^(-1)(t)), and composing gives n^(h_0(c), h_c α h_c^(-1)). Correct.
- Fact F: correct (least supports of (Q, <) are CITED in the note; π ∈ B fixes E' setwise, hence pointwise, since π preserves the order).
- (1): the element with g_0 = β ∈ Aut(Q/C) and all g_c = 1 fixes D. Correct.
- (2): H_i is normal in p_i(H ∩ N) by (3.1) with h ∈ H ∩ N. From H_i = Aut(Q/D'_i) ⊆ Aut(Q/D''_i) = p_i(H ∩ N) we get D''_i ⊆ D'_i; normality gives β(D'_i) = D'_i for β ∈ Aut(Q/D''_i), so D'_i ⊆ D''_i. The product decomposition of n ∈ N is right, since the factor that is 1 at every c_i fixes D.
- (3): (h^(-1))_c = h_{c_i}^(-1) for c = h_0(c_i), so h^(-1) n^(c,γ) h = n^(c_i, h_{c_i}^(-1) γ h_{c_i}). Correct.
- (4): both inclusions are right; Aut(Q/E_1) ⊆ Aut(Q/E_2) implies E_2 ⊆ E_1, which gives D'_i ⊆ h_{c_i}(D'_i).

### 3.5 Remark 3.6 — correct (nit N4)

For x = [a] with a ~ a' and a ≠ a', the least support of the class x lies in {a} ∩ {a'} = ∅ (both sets support x by `rmk:supports` (2)), so G fixes x. This does not use the Ramsey property. The rest follows from Lemma 3.3 (2), which uses (AD).

## 4. The support step and the movers ([12b] §4)

### 4.1 Lemma 4.1 — correct

G_T ⊆ G_c = G_{Y_0} gives Y_0 ⊆ dcl_𝒴(T). K = G_{Y_0} fixes Y_0, so (ii) forces G to fix Y_0, and K = G. The lemma is correct and short; all the work is in hypothesis (i), as Remark 4.2 (3) says. Remark 4.2 (4) is correct ("finer" means "at least as fine").

### 4.2 Lemma 4.3 and Example 4.4 — correct (nit N2)

Lemma 4.3: [11a] Lemma 3.7 (1) uses (D2) only at the element x, so the local form of (D2) in [12b] suffices. With Y = Z ⊆ P_x, Def. 3.6 gives π; (x, π(x)) is a twin pair by [11a] Lemma 3.7 (2) (applied with g ∈ G_x); x − π(x) ∈ U by [11c] Rem. 3.7 (which uses no (D2)); and π(v) − v = v(x)(π(x) − x), also when π(x) is another atom. The remark that (D2) makes Problem 5.2 immediate is [11] Remark 3.8.

Example 4.4: cog((1,3),(2,4)) = (1,3) − (2,3) − (1,4) + (2,4) is right, and G_{T \ {(1,3)}} = G_{{1,2,3,4}} ⊆ G_{(1,3)} (a 2-set of (Q, <) fixed as an element is fixed pointwise). See N2.

Example 4.5 and the answer to question (1) are remarks; they are consistent with Proposition 3.4.

## 5. The C-relation at level 2 ([12b] §5)

### 5.1 Facts 5.1 — correct

(T0) is the description of the class 𝒞 in [11b] §4.2 with homogeneity and the extension property (F1). (T1) is [11b] after Cor. 4.8. (T2) is a tree fact; its second claim is proved by inserting a leaf on the edge between n and m. (T3): for each of O_L, O_R, O_I, Φ and the mirror of Φ, I checked that every element is read off from a tuple of the stated isomorphism type (choose the extra leaves in the stated cones), and that every such tuple gives an element; the map from tuples to elements is G-equivariant, so each set is one orbit. (T4): R_2 relates (x, y) and (x, y') with y' ∈ [y]_{{x}} = K_{{x}}(y) = R_{meet(x,y)} ([11b] Def. 1.2 and Lemma 4.5); the fibres of (x, y) ↦ (x, meet(x, y)) are these classes by (T1). Correct. The mirror forms (F_R, the mirror of Φ, the mirror of Lemma 5.3) are justified by the order-reversing bijection of L that preserves C: it exists by homogeneity, since 𝒞 is closed under reversing the order, and it conjugates G to itself.

### 5.2 Lemma 5.2 — correct

(1) By (T2), a pair of distinct nodes, in one of its two orders, lies in O_L, O_R or O_I (disjoint cones are intervals, so one lies to the left of the other). Step 1: in the case O_R, (a, c) and (b, c) lie in O_R because cone(a) ⊆ cone(b) ⊆ R_c; in the case O_I, (a, e) ∈ O_I because cone(a) ⊆ cone(b) < cone(e). Step 2: for (n_1, n_2) ∈ O_I, the youngest common ancestor j differs from n_1 and n_2 (the cones are disjoint), and cone(n_1) ⊆ L_j, cone(n_2) ⊆ R_j. Correct.

(2) The choice of Z works: G_Z fixes m = meet(t, w), m' and u', and moves u by no algebraicity. The two kinds of pairs of flags form one orbit each, up to order (types ((u, a), b) and ((u, u''), a)). A relation that contains a kernel is a pull-back; a relation that contains both "same leaf" and "same node" is the full relation, because L is primitive. So the list is complete.

(3) The key lemma ([11b] Lemma 2.5, checked) gives R_1 or R_2. The relations above R_2 are R_2, "same x", "same meet", full; above R_1 they are R_1, "same y", "same meet", full. With equality: seven, all distinct. The program of [11d] agrees (rerun in §7).

### 5.3 Lemma 5.3 (re-attaching a branch) — correct

R_q ∩ D = ∅, since D ∩ cone(q) ⊆ cone(n) ⊆ L_q. In τ(D ∪ {e}), the children of q are n and e: the left side of q holds D ∩ cone(n), which has leaves in both cones of n. The copy B* hangs below a new node on the edge from q to e, so B* ⊆ R_q. I checked that ψ preserves the tree with sides. (i) The meet of a leaf of D ∩ L_n and a leaf of B* is q, as the meet with a leaf of B was n. (ii) Every d ∈ D outside cone(n) lies outside cone(q), so its meet with every leaf of cone(q) is the same node, a proper ancestor of q; this covers both B and B*. (iii) Cone(q) is an interval that contains B, B* and D ∩ L_n, so d lies on the same side of B and of B*. (iv) Inside B* the copy has the same sides. So ψ is an isomorphism of finite substructures, and homogeneity gives π. The hypothesis D ∩ cone(q) ⊆ cone(n) is used in (ii) and to make q the parent of n in τ(D ∪ {e}). The program of §7 confirms ψ on random configurations, and it confirms that the construction fails if this hypothesis is dropped (the control "q_1 above n_1").

### 5.4 Lemma 5.4 (supports) — correct (nit N3)

The six kinds of elements of 𝔖_2 and their listed supports are right: each listed set contains the entries of a pair whose class is the element, so it is a support (`rmk:supports` (2)).

(1) I checked all cases. For a node k that is a proper ancestor of n, the support {t, b'} with t outside cone(n) in the cone of k that contains cone(n) is disjoint from cone(n). For a flag (a, k) ∈ F_L with cone(n) ⊆ R_k, both a and the chosen b' lie outside cone(n). See N3 for a shorter argument.

(2) G_{(u,m)} = G_u ∩ G_m, by the bijective G-map Q/R_2 → F_L. Case 1 is [11c] Lemma 4.2 and uses (ADpt). Case 2: a node defines no leaf (Prop. 3.4); a pair defines u only if u is an entry (no algebraicity); a flag (a, k) or (b, k) with leaf other than u has a support of two leaves without u (the cones are infinite), so it does not define u. For y = {u, z}: if z ∈ R_m then y defines m; so z ∉ R_m, and z < u with z ∈ L_m does not give meet m. For a flag (u, k) with k ≠ m: the nodes k and m are comparable, since u lies in both cones; both sub-cases are right, for flags of F_L and of F_R.

### 5.5 Proposition 5.5 — correct

- *The nodes.* n is a node of τ(D) (x, y ∈ D). Inserting a new node above n with a new leaf on its left gives n_1 with cone(n) ⊆ R_{n_1} and D ∩ cone(n_1) = D ∩ cone(n). The node q_1 is inserted on the edge between n and n_1 of τ(D ∪ {e}), so cone(n) ⊆ L_{q_1} and cone(q_1) ⊆ R_{n_1}.
- *The moves.* The mirror form of Lemma 5.3 applies to D, n, n_1. Then π_1(D ∩ L_n) ⊆ L_{n_1} is disjoint from R_{n_1} ⊇ cone(q_1), so D_1 ∩ cone(q_1) = D ∩ cone(q_1) ⊆ cone(n), and Lemma 5.3 applies to D_1, n, q_1. The choice of q_1 does not depend on π_1, and π_1 does not affect the hypotheses on q_1. Correct.
- *P(n).* π_1(x) ∈ L_{n_1}, y ∈ R_{n_1}; x ∈ L_{q_1}, π_2(y) ∈ R_{q_1}; π_2 fixes π_1(x) ∈ D_1 \ R_n, and R_{q_1} ⊆ R_{n_1}. So P(n) = n − n_1 − q_1 + n_1 = n − q_1.
- *P kills Y.* If Z ∩ L_n = ∅, π_1 fixes Z. If Z ∩ R_n = ∅, then Z ⊆ D_1 \ R_n and π_1(Z) ⊆ (Z \ L_n) ∪ π_1(D ∩ L_n) ⊆ D_1 \ R_n, so π_2 fixes z and π_1(z). Both computations of P(z) are right.
- *One vector.* (n, q_1) ∈ O_L, so some g maps (n, q_1) to (n, q), and g(P(n)) = n − q. The vector u = n − q and the element e = n do not depend on Y, as Definition 2.5 requires.
- *Conclusion.* Lemma 5.2 (1) and Lemma 2.6. Correct.

The remark that N fails (D2) in B_2[Q] is right: the two leaves are point-imaginaries of B_2[Q] (classes of "same x" and "same y"), each in P_n, and together they define n.

### 5.6 Proposition 5.6 — correct

The move of u: u and u_1 form a cherry in τ(D ∪ {u_1}), and no leaf of D lies between them, so the bijection that fixes D \ {u} and maps u to u_1 preserves the tree with sides; u_1 ∈ L_m, since the new node lies below meet(u, t), which lies in L_m. The move of m: Lemma 5.3 for D_1, m, m_1 (D_1 ∩ R_m = D ∩ R_m, since u_1 ∈ L_m). π_2 fixes u, u_1, t. The value of P(u, m) is right; (u, m_1) and (u_1, m_1) are flags of F_L. *P kills Y:* both cases are right (π_1(Z) ⊆ (Z \ {u}) ∪ {u_1} ⊆ D_1 \ R_m in the second case). *One vector:* (u, u_1, m, m_1) ∈ Φ. *Spanning:* r exists (a new leaf to the right of a finite tree that contains M, above its root); every (u, r) with u ∈ L_m, m ∈ M, is a flag, since cone(m) ⊆ L_r; the reduction b ≡ b' (mod U) and the final step (b' is supported in the "same node" class of r, and its "same leaf" class sums are its coefficients) are right. Since U ⊆ B_0 = BLin^eq_F(F_L), b' ∈ B_0 and b' = 0.

### 5.7 Theorem 5.7 — correct

Theorem B ([11c] Thm. 4.4) needs (AD) and: (a) BLin^eq_F(Q') = Cog_F(Q') for the orbits of 1-sets and 2-sets, which is [11b] Cor. 4.8 with S = ∅ (checked, [11] row 21); (b) BLin^eq_F(I) = Cog^ex_F(I) for every G-orbit I ⊆ 𝔖_2 with at least two elements that is not isomorphic to such an orbit. By Lemma 5.2 (3), these orbits are Q/R_2 ≅ F_L, Q/R_1 ≅ F_R and Q/"same meet" = N (the two quotients isomorphic to L are excluded). Propositions 5.5 and 5.6 give (b), and BLin^eq, Cog^ex move along bijective G-maps (proof of [11c] Thm. 4.4). No algebraicity is not needed by Theorem B. The proof is valid over every field. The claim that this settles the C-relation part of [11] row 77 is right.

### 5.8 Corollary 5.8 — correct, conditional

The proof uses the claim of [11] Remark 3.8 (unchecked) to identify the sorts of A' = B_2[Q], with their BLin^eq and Cog^ex, with the orbits of points of A' and the relevant imaginary orbits of B at level 2. This matches [11a] Prop. 5.2 (4) and (6). For the orbits of points: (O2) needs no algebraicity (true for A' by [11a] Prop. 5.2 (1)) and [11c] Prop. 4.1 needs (ADpt) (true: the age of A' is Ramsey by [11a] Prop. 5.2 (3)). For Q and L of B: [11b] Cor. 4.8 and [11c] Prop. 4.1 at level 2. For N, F_L, F_R: Propositions 5.5, 5.6. Then Theorem B at d = 1 for A'. Correct, with the dependence that [12b] states.

## 6. Global check against the counterexamples ([12b] §6.2)

- *Does anything prove too much?* No. Every general statement of [12b] that could apply to a non-Ramsey structure carries the Ramsey hypothesis where it is needed: Lemmas 2.2 and 2.3 use extreme amenability, Lemma 3.3 (2) uses (AD), Lemma 5.4 (2) uses (ADpt), Theorem 5.7 uses Theorem B ((AD)) and [11b] Cor. 4.8 (twin rules). Lemmas 2.5, 2.6, 3.2 and 4.1 hold for every A, and they are consistent with [11] §4.1 and §4.2: in (Q, E, <) with 3 ≤ n < ω, Lemma 2.6 applies and no difference of classes lies in Cog^ex = 0; Lemma 4.1 does not apply.
- *Error E1* (§0): the description of K_v in characteristic 2 is wrong. The corrected example confirms that the Evans form needs the Ramsey property.
- *(Q, E, <), n = ω, d = 2*: the bullet is correct ((EI_pt) and (AD) both fail at the unordered pair of classes; Lemma 3.3 (2) needs (AD)).
- *[11] §4.5*: consistent with Proposition 3.4.
- Section 5 concerns one Ramsey structure, and its constructions use the tree structure; they do not transfer to the counterexamples.

## 7. Computations (COMPUTED)

**Reruns of [12b] §7** (program `imaginaries_tests` of [11d], binary built from the current source, in `experiments/local-coefficients`):

| arguments | result | agrees with [12b] |
|---|---|---|
| `sorts crel 2` | one orbit, 43 orbitals, 7 relations, kept data {x1,x2,meet}, {x2,meet}, {x1,meet}, {x2}, {x1}, {meet}, {} | yes |
| `run crel 2 2 3 4 7` | 72 instances, W = W^eq in 72, W^eq < Ŵ in 10 | yes |
| `run crel 2 3 3 4 8` | 168 instances over F_3, W = W^eq in 168, W^eq < Ŵ in 10 | yes |
| `run crel 2 2 4 5 11` | 4708 instances over F_2, W = W^eq in 4708, W^eq < Ŵ in 320; 369 seconds | yes |

**New program** `experiments/local-coefficients/examples/check12b_crel_moves.rs` (Rust, no new dependency). Command: `cargo run --release --example check12b_crel_moves -- TRIALS MAXLEAVES SEED`. For a random finite tree with sides (D = its leaves), it builds in one ambient finite tree the new leaves and copies of subtrees exactly as in the proofs of Propositions 5.5 and 5.6, and checks: (a) π_1 and π_2 are partial isomorphisms (order on all pairs, C on all triples of their domains), so they extend to automorphisms; (b) the side conditions of the proofs (π_1(D ∩ L_n) ⊆ L_{n_1}, π_2(D ∩ R_n) ⊆ R_{q_1}, D_1 ∩ cone(q_1) ⊆ cone(n), and the analogues for flags); (c) (n, q_1) ∈ O_L and (u, u_1, m, m_1) ∈ Φ; (d) P(n) = n − q_1 and P(u, m) = (u, m) − (u_1, m) − (u, m_1) + (u_1, m_1); (e) P(z) = 0 for every element z of 𝔖_2 that is the class of an increasing pair of D (all seven kinds), that does not define n (resp. (u, m)), and that has a good support among the pairs of D. The criterion "z defines n" (resp. "z defines (u, m)") is the one derived in Lemma 5.4. A sanity count checks that P(z) ≠ 0 for every z that defines n (resp. (u, m)). A negative control puts q_1 above n_1.

| run | trials | partial isomorphisms fail | P(e) wrong | z tested | P(z) ≠ 0 | z without a good support | z defining e with P(z) ≠ 0 |
|---|---|---|---|---|---|---|---|
| `3000 10 1`, nodes | 3000 | 0 | 0 | 137 732 | 0 | 0 | 22 412 of 22 412 |
| `3000 10 1`, flags | 2697 | 0 | 0 | 162 170 | 0 | 0 | 8280 of 8280 |
| `2000 14 7`, nodes | 2000 | 0 | 0 | 150 142 | 0 | 0 | 16 874 of 16 874 |
| `2000 14 7`, flags | 1871 | 0 | 0 | 178 555 | 0 | 0 | 6359 of 6359 |
| control (q_1 above n_1), `3000 10 1` | 3000 | 3000 | 3000 | — | — | — | — |

So the constructions of Propositions 5.5 and 5.6 behave as the proofs say on all tested configurations, and the control detects the failure that [12b] §6.1 predicts for the reversed order of the two nodes. These runs test finite configurations only; the proofs of §5 do not depend on them.

## 8. Repairs for [12b]

1. E1: in §6.2, first bullet, treat char F = 2 separately (K_v is the setwise stabiliser of {C_1, C_2}, all orbit sums vanish, v ∉ U), and say "the classes other than C_1, C_2" for n > 3.
2. N1 to N6: wording, as listed in §0.

No status in the table of [12b] changes.
