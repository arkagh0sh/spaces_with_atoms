# 11a. Local coefficients with imaginaries: definitions and the case d = 1

This report belongs to the work on `experiment.tex` ("the note"). It is Task F of the work on the following question of the author of the note: without least supports, can local coefficients with imaginaries restore the conclusion W = Ŵ for Ramsey structures with no algebraicity? This task fixes the definitions and studies the case d = 1.

References. [KPT] is Kechris, Pestov, Todorcevic, GAFA 15 (2005) (the note, `KPT05`); I read it in `scratchpad/dl/kpt/kpt.txt`. [Ev] is Evans, *Permutation modules for Ramsey structures*, arXiv:2603.29606v2 (the note, `Eva26`); I read it in `scratchpad/dl/evans/evans.txt`. [BPT] is the note, `BPT13`. [YBK] is the note, `YBK26`. [BKL] is the note, `BKL14`. [09] is `proof/09-least-supports.md`. Labels such as `lem:minimality` are labels of the note.

**Status marks.** PROVED: this report gives a complete proof. CITED: the statement is at the place given. COMPUTED: a program checked it on finitely many instances. OPEN: not known to me.

**Status of this file.** Finished. Nobody has checked it.

---

## 0. Result

**Short answer for d = 1.** Local coefficients with imaginaries (Definition 1.4) repair d = 1 whenever the definable closure on point-imaginaries is *unary* (condition (D2)) and no element of a sort defines another element of the same sort (condition (D1)): then W = W^eq for every equivariant W ⊆ Lin_F binom(A, 1) (Theorem 3.3, PROVED). The Ramsey property gives (D1) (through acl^eq = dcl^eq); this is the only place where it enters. Neither no algebraicity nor the Ramsey property is used otherwise. With the Ramsey property and no algebraicity alone, the question for d = 1 is OPEN: a blow-up shows that it is equivalent to the same question for all d and all Ramsey structures, also with algebraicity (Corollary 5.3, PROVED). So it contains the case of `conj:ramsey` that `rmk:ramsey-main` (1) lists as open. The example (Q, E, <) with n = 3 dense classes (no algebraicity, not Ramsey) satisfies (D1) but not (D2), and W ≠ W^eq there, for every field (Proposition 4.4, PROVED). The convexly ordered equivalence relation (Q^2, E, <_ℓ) is a Ramsey structure without least supports where W ≠ Ŵ for some W but W = W^eq for all W (Proposition 4.7, PROVED; the Ramsey property CITED from [KPT], Theorem 6.6 and Corollary 6.8).

| | statement | status | where |
|---|---|---|---|
| 1 | Definitions: imaginary orbits over S, G-maps, imaginary local coefficients v\|^eq_I (one vector in F^{J_d(I)} for each imaginary orbit I), E^eq_I, W^eq, BLin^eq | definitions | Defs 1.2, 1.4, 1.9 |
| 2 | The data are finite: J_d(I) is finite, and finitely many imaginary orbits (up to isomorphism) carry conditions | PROVED | Lemma 1.7 |
| 3 | W ⊆ W^eq ⊆ Ŵ, for every structure and every d | PROVED | Prop. 1.8 (1) |
| 4 | W^eq = Ŵ if A has no algebraicity and least supports up to length d | PROVED | Prop. 1.8 (3) |
| 5 | BLin^eq ⊆ BLin under no algebraicity; equality if all invariant relations on Q over S are coordinate equivalences | PROVED | Lemma 1.10 |
| 6 | (O1): Cog_E(Q) ⊆ BLin^eq_E(Q), for every S-orbit Q | PROVED | Lemma 2.1 |
| 7 | (O2): for m = 1 and no algebraicity, the duo orbits generate the finest invariant relation ≈_Q other than equality, and Cog_E(Q) = BLin^eq_E(Q) = ker σ_{≈_Q} | PROVED | Lemma 2.2 |
| 8 | (O3): Ramsey implies acl^eq = dcl^eq (condition (AD)) | PROVED (from [KPT], Thm 4.8; [BPT], Lemma 13) | Lemma 2.3 |
| 9 | (AD) implies (D1); then G-isomorphisms between imaginary orbits are unique | PROVED | Lemma 2.5 |
| 10 | d = 1: (D1) and (D2) imply W = W^eq for all W, and the main step holds on every sort | PROVED | Thm 3.3 |
| 11 | d = 1: Ramsey and (D2) imply W = W^eq | PROVED | Cor. 3.11 |
| 12 | d = 1: Ramsey and no algebraicity imply W = W^eq | OPEN; equivalent to the question for all d | Cor. 5.3, Rmk 5.4 |
| 13 | Blow-ups B ↦ B_d[Q]: no algebraicity, Ramsey if B is Ramsey, and level d of B becomes level 1 of B_d[Q] | PROVED | Prop. 5.2 |
| 14 | Ramsey does not imply (D2) (blow-up of Ord at level 2), but there W = W^eq for all W | PROVED, one step CITED ([YBK], Thm 8.14) | Ex. 5.5 |
| 15 | The main step (MS^eq) on all real S-orbits of length 1 does not imply W = W^eq for d = 1 | PROVED | Rmk 3.13 |
| 16 | (Q, E, <), n = ω: the four equivariant subspaces of Lin_F A satisfy W = W^eq; (D1), (D2) hold | PROVED | Props 4.3, 4.4 |
| 17 | (Q, E, <), n = 2: all W satisfy W = W^eq; (D1) fails, (D2) holds | PROVED | Prop. 4.4 |
| 18 | (Q, E, <), 3 ≤ n < ω: W_T = {all class sums equal} satisfies W_T ≠ W_T^eq, for every field; (D1) holds, (D2) fails | PROVED | Prop. 4.4 |
| 19 | (Q^2, E, <_ℓ): Ramsey, no algebraicity, no least supports up to length 1, (D1) and (D2) hold, W = W^eq for all W, W ≠ Ŵ for W = ker σ | PROVED (Ramsey CITED) | Prop. 4.7 |
| 20 | Two nested convex equivalence relations: Ramsey, no least supports, (D1), (D2), W = W^eq for all W | PROVED (Ramsey from [KPT], Thm 6.5, Lemma 6.7, Thm 4.8) | Ex. 4.8 |
| 21 | Rows 16–19 on finite instances | COMPUTED | Section 7 |

**Corrections and refinements of the working definitions and observations.**
- The working definitions are adopted as they are. Two points are made precise. (i) J_d(I) contains all G-maps; for a real orbit Q it contains I_d(Q), with equality under no algebraicity (Prop. 1.8 (2)); without no algebraicity it also contains "algebraic" maps (Example 1.5 (b)). (ii) BLin^eq ⊆ BLin needs no algebraicity (Lemma 1.10 and the remark after it).
- (O1), (O2) and (O3) are correct as stated (Lemmas 2.1, 2.2, 2.3).
- (O4) is correct. It can be sharpened: for n = ω, all equivariant subspaces of Lin_F binom(A, 1) satisfy W = W^eq, not only the one of `eg:counterexample`; the same holds for n = 2; for n = 3 (and every finite n ≥ 3), exactly one of the five equivariant subspaces fails, for every field (Prop. 4.4).
- The hint for (3) ("iterate over the invariant equivalence relations") works only when every quotient sort behaves like an orbit of points with no algebraicity. This is what (D2) guarantees. Without (D2) a sort can contain "tuples" (Example 5.5: the sort binom(Q, 2)), and then the iteration needs the theory of the note for tuples.
- For d = 1, (O6) is handled by Definition 3.6: twin pairs of a sort are defined relative to the set P_x of point-imaginaries that do not define x.

---

## 1. Definitions

### 1.1 Setting

**Setting 1.1.** A is a countable homogeneous relational structure with finitely many relations. One relation is a linear order <. So A is oligomorphic (`thm:homogeneous-oligomorphic`). G = Aut(A). F is a field. We use the notation of Chapters 2 and 3 of the note: binom(A, m), Inj(m, d), Lin_F X, F^J ⊗ Lin_F X (viewed as functions from X to F^J, `rmk:tensor`), S-orbits and Aut(A/S) (`conv:parameters`), Lin_E Q, BLin_E(Q), duo orbits, cogs and Cog_E(Q) (`defn:balanced`, `defn:duo-orbit`).

For an element y of a set on which G acts, G_y is its stabiliser. For a set Y of such elements, G_Y is the set of all g in G with g(y) = y for every y in Y. So G_∅ = G. We say that y *defines* x if G_y ⊆ G_x, and that Y defines x if G_Y ⊆ G_x.

### 1.2 Imaginary orbits

**Definition 1.2.** Let S ⊆ A be finite.
1. An *imaginary orbit over S* is a set I = Q/~, where Q is an S-orbit of some length m ≥ 0 and ~ is an Aut(A/S)-invariant equivalence relation on Q (`defn:least-supports` (1), with Aut(A/S) in place of Aut(A)). Its elements are the classes of ~. The group Aut(A/S) acts on I by π(C) = {π(c) : c ∈ C}. This is the class of π(c) for every c in C (`rmk:supports` (1)). So the action is transitive. For S = ∅ we say *imaginary orbit*, and its elements are *imaginaries*. We identify an S-orbit Q with Q/= by b ↦ {b}.
2. Let X and I be imaginary orbits over S. An *S-map* p : X → I is a function with p(π(x)) = π(p(x)) for all π in Aut(A/S) and all x in X. For S = ∅ we say *G-map*. A G-map between imaginary orbits is surjective, since its image is non-empty and G-invariant.
3. Two imaginary orbits are *isomorphic* if there is a bijective G-map between them.

**Remark 1.3.**
(a) Let p : O → I be a G-map between imaginary orbits. Its kernel ker p (the relation p(x) = p(x')) is a G-invariant equivalence relation on O, and p induces a bijective G-map O/ker p → I.
(b) Let e be the class of a tuple b̄ under ~. Then G_e contains Aut(A/b̄) (`rmk:supports` (2)). So G_e is an open subgroup of G (`conv:topology`).
(c) Every transitive G-set with open stabilisers is isomorphic to an imaginary orbit. This is Step 1 of the proof of `lem:support` (or [Ev], Section 1.3, "Permutation groups"). We do not use this.

### 1.3 Imaginary local coefficients

**Definition 1.4.** Let d ≥ 0, let v ∈ Lin_F binom(A, d), and let W ⊆ Lin_F binom(A, d) be an equivariant subspace.
1. For an imaginary orbit I, J_d(I) is the set of all pairs (O, p), where O is an orbit of a tuple in binom(A, d) and p : O → I is a G-map.
2. For (O, p) in J_d(I), u ∈ Lin_F O and e ∈ I, the *push-forward* is p_*(u)(e) = Σ { u(a) : a ∈ O, p(a) = e }. The sum is finite.
3. The *imaginary local coefficient* of v at e ∈ I is the vector v|^eq_I(e) = ( p_*(v|_O)(e) )_{(O, p) ∈ J_d(I)} ∈ F^{J_d(I)}. Here v|_O is the restriction of v to O. It is not 0 for only finitely many e. So we view v|^eq_I as an element of F^{J_d(I)} ⊗ Lin_F I.
4. E^eq_I = { w|^eq_I(e) : w ∈ W, e ∈ I } ⊆ F^{J_d(I)}.
5. The *imaginary local closure* of W is the set W^eq of all v such that v|^eq_I(e) ∈ E^eq_I for every imaginary orbit I and every e ∈ I.

**Example 1.5.**
(a) Let Q be an orbit of a tuple in binom(A, m) with m ≤ d. For every (O, ι) in I_d(Q) (`defn:local-coefficients`), the map a ↦ a ∘ ι is a G-map from O to Q. Distinct pairs (O, ι) give distinct pairs (O, p), since the entries of a tuple are distinct. So I_d(Q) is a subset of J_d(Q), and the components of v|^eq_Q(b) at these pairs form the local coefficient v|_Q(b) of the note.
(b) J_d(Q) can be larger than I_d(Q) if A has algebraicity. In the structure `paired` of `experiments/local-coefficients/README.md` (Q × {0, 1} with the lexicographic order), the map that sends (q, 1) to (q, 0) is a G-map from the orbit of the upper points to the orbit of the lower points. So the imaginary local coefficients also see algebraic maps. For no algebraicity, J_d(Q) = I_d(Q) (Proposition 1.8 (2)).

### 1.4 Basic properties

**Lemma 1.6 (linearity).** Let I be an imaginary orbit.
1. The map v ↦ v|^eq_I is linear and equivariant: (g(v))|^eq_I = g(v|^eq_I) for every g ∈ G.
2. For every e ∈ I, E^eq_I = { w|^eq_I(e) : w ∈ W }. So E^eq_I is a linear subspace.
3. W^eq is an equivariant subspace, W ⊆ W^eq, and (W^eq)^eq = W^eq.

*Proof. The proof copies the proof of `lem:local-closure`.* (1) Linearity is clear. Let g ∈ G, (O, p) ∈ J_d(I) and e ∈ I. The map a ↦ g(a) is a bijection of O, and p(g(a)) = g(p(a)). So p_*(g(v)|_O)(e) = Σ { v(g^(-1)(a)) : p(a) = e } = Σ { v(b) : p(b) = g^(-1)(e) } = p_*(v|_O)(g^(-1)(e)). (2) Let w ∈ W and e' ∈ I. Choose g with g(e') = e. Then g(w) ∈ W, and g(w)|^eq_I(e) = w|^eq_I(e') by (1). The set { w|^eq_I(e) : w ∈ W } is the image of W under a linear map. (3) The conditions that define W^eq are linear, and by (1) and (2) they are invariant under G. Every w ∈ W satisfies them by the definition of E^eq_I. Every v ∈ W^eq has v|^eq_I(e) ∈ E^eq_I. So the spaces E^eq_I of W^eq are those of W, and (W^eq)^eq = W^eq. ∎

**Lemma 1.7 (the data are finite).**
1. For every imaginary orbit I, the set J_d(I) is finite.
2. There are imaginary orbits I_1, …, I_s, each of the form O/~ for an orbit O of a tuple in binom(A, d), such that every imaginary orbit I with J_d(I) ≠ ∅ is isomorphic to some I_j.
3. Let ψ : I → I' be a bijective G-map. Then (O, p) ↦ (O, ψ ∘ p) is a bijection from J_d(I) to J_d(I'). With this identification of F^{J_d(I)} and F^{J_d(I')}, we have v|^eq_{I'}(ψ(e)) = v|^eq_I(e) for all v and e, and E^eq_{I'} = E^eq_I.

So W^eq is the set of all v with v|^eq_{I_j}(e) ∈ E^eq_{I_j} for j = 1, …, s and e ∈ I_j. Each E^eq_{I_j} is a subspace of the finite-dimensional space F^{J_d(I_j)}.

*Proof. Part (1) counts fixed points, part (2) uses Remark 1.3 (a), and part (3) is a computation.* (1) There are finitely many orbits O. Fix O and a_0 ∈ O. A G-map p : O → I is determined by p(a_0), since p(g(a_0)) = g(p(a_0)). The class p(a_0) is fixed by Aut(A/a_0). Write I = Q/~. A class C with Aut(A/a_0)(C) = C is a union of orbits of Aut(A/a_0) on Q. There are finitely many such orbits (`lem:finitely-many-orbits`), and distinct classes are disjoint. So there are finitely many choices for p(a_0). (2) Let (O, p) ∈ J_d(I). By Remark 1.3 (a), I is isomorphic to O/ker p. There are finitely many orbits O, and on each O finitely many invariant equivalence relations, since each is a union of orbits of G on O × O and there are finitely many such orbits. (3) The map is a bijection, with inverse (O, p') ↦ (O, ψ^(-1) ∘ p'). The fibre of ψ ∘ p over ψ(e) is the fibre of p over e. This gives the formula, and the formula gives E^eq_{I'} = E^eq_I. The last claim follows from (2), (3) and Lemma 1.6 (2). ∎

**Proposition 1.8 (comparison with Ŵ).** Let Ŵ be the local closure of the note (`defn:instance`).
1. W ⊆ W^eq ⊆ Ŵ.
2. Suppose that A has no algebraicity. Let Q be an orbit of a tuple in binom(A, m), m ≤ d. Then J_d(Q) = I_d(Q) (in the sense of Example 1.5 (a)).
3. Suppose that A has no algebraicity and least supports up to length d. Then W^eq = Ŵ.

*Proof. Part (1) projects vectors, part (2) uses no algebraicity, and part (3) shows that every imaginary orbit that matters is a real orbit.*
(1) The first inclusion is Lemma 1.6 (3). Let v ∈ W^eq, and let Q and b be as in `conj:local-coefficients`. The orbit Q is an imaginary orbit. Let pr : F^{J_d(Q)} → F^{I_d(Q)} forget the components outside I_d(Q). By Example 1.5 (a), pr(v|^eq_Q(b)) = v|_Q(b), and pr(E^eq_Q) = E_Q. So v|_Q(b) ∈ pr(E^eq_Q) = E_Q. Hence v ∈ Ŵ.
(2) Let (O, p) ∈ J_d(Q) and a ∈ O. The tuple p(a) is fixed by Aut(A/a). Each entry c of p(a) is fixed by Aut(A/a). By no algebraicity (`defn:no-algebraicity`, with S the set of entries of a), c is an entry of a. The entries of p(a) are distinct and increasing. So p(a) = a ∘ ι for a unique ι ∈ Inj(m, d). For g ∈ G, p(g(a)) = g(a ∘ ι) = g(a) ∘ ι. So ι does not depend on a, and p is the map of the pair (O, ι).
(3) By `lem:least-supports-coordinates` (1), A has only coordinate equivalences up to length d. Let I be an imaginary orbit with J_d(I) ≠ ∅, and let (O, p) ∈ J_d(I). Then ker p is "J-equal" for a set J ⊆ {1, …, d}. Let ι_J ∈ Inj(|J|, d) enumerate J, and let Q_I = O ∘ ι_J. Then p = ψ ∘ r, where r(a) = a ∘ ι_J and ψ : Q_I → I is a bijective G-map. We show that Q_I and ψ do not depend on (O, p). Let ψ' : Q' → I be a bijective G-map from an orbit Q' of increasing tuples. Let b ∈ Q_I and b' = ψ'^(-1)(ψ(b)). Then G_b = G_{b'}. As in (2), the entries of b' are entries of b, and conversely. Both tuples are increasing. So b' = b. Hence Q' = Q_I and ψ' = ψ. By Lemma 1.7 (3) for ψ and by (2) for Q_I, the condition at I is the condition of the note at Q_I. Every real orbit Q of length at most d is an imaginary orbit with Q_I = Q. So W^eq = Ŵ. ∎

### 1.5 Balanced vectors with imaginaries

**Definition 1.9.** Let Q be an S-orbit of length m ≥ 1, let E ⊆ F^J be a linear subspace, and let ~ be an Aut(A/S)-invariant equivalence relation on Q. The *class-sum map* σ_~ : Lin_E Q → Lin_E (Q/~) is σ_~(v)(C) = Σ_{c ∈ C} v(c). The space BLin^eq_E(Q) is the set of all v ∈ Lin_E Q with σ_~(v) = 0 for every Aut(A/S)-invariant equivalence relation ~ on Q other than equality. The *imaginary main step* for Q is (MS^eq): BLin^eq_F(Q) = Cog_F(Q). The same definitions apply to an imaginary orbit X over S in place of Q.

**Lemma 1.10.**
1. σ_~ is linear and S-equivariant. So BLin^eq_E(Q) is an S-equivariant subspace.
2. If A has no algebraicity, then BLin^eq_E(Q) ⊆ BLin_E(Q).
3. Suppose that A has no algebraicity and that every Aut(A/S)-invariant equivalence relation on Q is "J-equal" for some J ⊆ {1, …, m} (`defn:coordinate-equivalences`). Then BLin^eq_E(Q) = BLin_E(Q).

*Proof. Parts (2) and (3) compare the relations "J-equal" with the projections v ↦ v_ι.* (1) This is the computation of Lemma 1.6 (1). (2) Let j ∈ {1, …, m}, and let ~_j be the relation "a ∘ δ_j = a' ∘ δ_j". It is Aut(A/S)-invariant. It is not equality: let a ∈ Q; by no algebraicity some π ∈ Aut(A/S ∪ (a minus a_j)) moves a_j, and then π(a) ∈ Q, π(a) ≠ a and π(a) ∘ δ_j = a ∘ δ_j. The classes of ~_j are the fibres of the map a ↦ a ∘ δ_j. So σ_{~_j}(v) = 0 says that v_{δ_j} = 0. Hence BLin^eq_E(Q) ⊆ BLin_E(Q). (3) By (2), it remains to show BLin_E(Q) ⊆ BLin^eq_E(Q). Let ~ be "J-equal" and not equality. Then J ≠ {1, …, m}. Choose j ∉ J. Two tuples with the same image under δ_j are J-equal. So every class of ~ is a union of classes of ~_j, and every value of σ_~(v) is a sum of values of σ_{~_j}(v) = v_{δ_j}. For v ∈ BLin_E(Q) these values are 0. ∎

*Remark.* Without no algebraicity, (2) can fail: if ~_j is equality on Q, then BLin_E(Q) = {0}, while BLin^eq_E(Q) does not see ~_j.

---

## 2. The observations (O1), (O2) and (O3)

### 2.1 (O1): cogs are balanced for every invariant relation

**Lemma 2.1 (O1). PROVED.** Let Q be an S-orbit of length m ≥ 1, and let E ⊆ F^J be a linear subspace. Then Cog_E(Q) ⊆ BLin^eq_E(Q). This needs no hypothesis on A beyond Setting 1.1.

*Proof. A cog is a product of factors (1 − π_k) applied to a tuple, and the factors can be applied in any order; we apply first a factor that the class-sum map kills.* It is enough to show σ_~(cog(a, b)) = 0 for every Aut(A/S)-invariant equivalence relation ~ on Q other than equality and every pair (a, b) in a duo orbit Δ of Q. Then σ_~(λ · cog(a, b)) = λ · σ_~(cog(a, b)) = 0 for λ ∈ E.

*Step 1: an equivalent tuple.* Since ~ is not equality, some class has two elements. Every π ∈ Aut(A/S) maps classes onto classes (`rmk:supports` (1)), and Aut(A/S) is transitive on Q. So every class has two elements. Choose a' ∈ Q with a' ~ a and a' ≠ a. Some entry a_j of a is not an entry of a': otherwise a and a' would be increasing tuples with the same set of entries, and a = a'.

*Step 2: a switch that fixes a'.* Let D = S ∪ a ∪ a'. Since Δ is a duo orbit, there is a switch b'' with π_1, …, π_m of a over D such that (a, b'') ∈ Δ. By (sw1), π_j fixes every point of D minus {a_j}. This set contains the entries of a'. So π_j(a') = a'. By `lem:switch` (1) and (3), π_j ∈ Aut(A/S) and π_j(a) = (a | b'')_{{j}}. Since ~ is invariant, π_j(a) ~ π_j(a') = a' ~ a.

*Step 3: the product.* Let P = (1 − π_{k_m}) ∘ … ∘ (1 − π_{k_1}), where k_1 = j and k_2, …, k_m are the other positions. If we expand the product, we get the sum over K ⊆ {1, …, m} of (−1)^{|K|} times a composition of the π_k with k ∈ K. By `lem:switch` (3), this composition maps a to (a | b'')_K, in every order. So P(a) = cog(a, b''). The map σ_~ commutes with every element of Aut(A/S) (Lemma 1.10 (1)). Hence σ_~(P(a)) = R(σ_~(a − π_j(a))), where R = (1 − π_{k_m}) ∘ … ∘ (1 − π_{k_2}) acts on Lin_F(Q/~). Now σ_~(a − π_j(a)) = [a] − [π_j(a)] = 0 by Step 2. So σ_~(cog(a, b'')) = 0.

*Step 4: all pairs of Δ.* Some g ∈ Aut(A/S) maps (a, b'') to (a, b), since both pairs lie in the orbit Δ. By `lem:cogs` (3), cog(a, b) = g(cog(a, b'')). So σ_~(cog(a, b)) = g(σ_~(cog(a, b''))) = 0. ∎

### 2.2 (O2): the case m = 1

**Lemma 2.2 (O2). PROVED.** Suppose that A has no algebraicity. Let Q be an S-orbit of length 1. We identify (a) with a.
1. Let (a, b) lie in a duo orbit of Q, and let ~ be an Aut(A/S)-invariant equivalence relation on Q other than equality. Then a ~ b.
2. Let ≈_Q be the smallest equivalence relation on Q that contains every duo orbit of Q. Then ≈_Q is Aut(A/S)-invariant, it is not equality, and it is contained in every Aut(A/S)-invariant equivalence relation on Q other than equality.
3. For every linear subspace E ⊆ F^J: Cog_E(Q) = BLin^eq_E(Q) = ker σ_{≈_Q}. In particular (MS^eq) holds for Q.

*Proof. Part (1) is Steps 1 and 2 of the proof of Lemma 2.1 for m = 1; part (3) writes a vector with zero class sums as a sum of differences along chains.* (1) For m = 1, Step 2 of the proof of Lemma 2.1 gives b'' ~ a with (a, b'') in the duo orbit. Some g ∈ Aut(A/S) fixes a and maps b'' to b. So b = g(b'') ~ g(a) = a. (2) Every π ∈ Aut(A/S) maps every duo orbit onto itself. So ≈_Q is invariant. By `lem:switches-exist`, Q has a duo orbit, and its pairs (a, b) have a ≠ b (`lem:cogs` (1)). So ≈_Q is not equality. The last claim follows from (1). (3) Lemma 2.1 gives Cog_E(Q) ⊆ BLin^eq_E(Q). By (2), ≈_Q is one of the relations in the definition of BLin^eq_E(Q). So BLin^eq_E(Q) ⊆ ker σ_{≈_Q}. Let v ∈ ker σ_{≈_Q}. For every class C of ≈_Q that meets the support of v, fix c_C ∈ C. Then v = Σ_C Σ_{c ∈ C} v(c) · (c − c_C), since Σ_{c ∈ C} v(c) = 0. For c ≈_Q c_C there is a chain c = x_0, x_1, …, x_n = c_C such that (x_{l−1}, x_l) or (x_l, x_{l−1}) lies in a duo orbit. So c − c_C = Σ_l (x_{l−1} − x_l) is a sum of cogs and negatives of cogs (`eg:duo-orbit`: cog(x, y) = x − y). Hence v ∈ Cog_E(Q). ∎

For S = ∅ and E = F, Lemma 2.2 is [09], Lemma 1.7 (1) and Corollary 1.8, without the hypothesis that G_S is primitive on Q. The observation (O2) is correct as stated.

### 2.3 (O3): the Ramsey property and algebraic imaginaries

We use the following condition on A.

(AD) For every finite set Y of imaginaries and every imaginary x: if the orbit of x under G_Y is finite, then G_Y ⊆ G_x.

In model-theoretic terms, (AD) says that acl^eq(Y) = dcl^eq(Y) for finite sets Y of imaginaries, in the imaginary sorts of Definition 1.2 (cf. [Ev], Section 1.3, "Model theory").

**Lemma 2.3 (O3). PROVED** (from [KPT], Theorem 4.8, and [BPT], Lemma 13). If the age of A is a Ramsey class, then A satisfies (AD).

*Proof. An extremely amenable group has a fixed point in every finite set on which it acts continuously.* By `thm:kpt` (its proof uses [KPT], Theorem 4.8), G is extremely amenable. For every y ∈ Y, choose a tuple b̄_y whose class is y, and let D be the set of all entries of these tuples. Then G_Y ⊇ Aut(A/D). So G_Y is an open subgroup of G, and it is extremely amenable by [BPT], Lemma 13 (= [Ev], Theorem 1.8). Let Z be the orbit of x under G_Y. It is finite, so it is a non-empty compact Hausdorff space with the discrete topology. The action of G_Y on Z is continuous, since the stabiliser of each z ∈ Z is open (Remark 1.3 (b)). So G_Y fixes some z ∈ Z. Since Z is one orbit of G_Y, Z = {z} = {x}. Hence G_Y ⊆ G_x. ∎

For Y = ∅, (AD) says that every finite imaginary orbit has one element. This is the content of (O3) that is used below. [Ev], Lemma 3.13, is a related statement for finite-dimensional subquotients of permutation modules.

**Lemma 2.4 (conjugate open subgroups). PROVED.** Let H be an open subgroup of G and g ∈ G with H ⊆ gHg^(-1). Then H = gHg^(-1).

*Proof. Finitely many subgroups contain a given open subgroup.* Since H is open, H ⊇ Aut(A/D) for a finite set D. Let c̄ be a tuple that enumerates D. Every subgroup K ⊇ Aut(A/D) is a union of double cosets Aut(A/D) h Aut(A/D). These double cosets correspond to the orbits of Aut(A/D) on the orbit of c̄ under G (by h ↦ h(c̄)). There are finitely many such orbits (`lem:finitely-many-orbits`). So finitely many subgroups contain Aut(A/D). The subgroups g^i H g^(−i), i ≥ 0, contain Aut(A/D) and form an increasing chain. So g^i H g^(−i) = g^(i+1) H g^(−i−1) for some i, and conjugation by g^(−i) gives H = gHg^(-1). ∎

**Lemma 2.5 ((AD) gives no definability inside an orbit). PROVED.** Suppose that A satisfies (AD) for sets Y with one element. Let X be an imaginary orbit, and let x, y ∈ X with G_y ⊆ G_x. Then x = y. In particular, there is at most one bijective G-map from one imaginary orbit to another.

*Proof. We show G_x = G_y, put x and y into one finite class of an invariant equivalence relation, and apply (AD) to this class.* Write y = g(x) with g ∈ G. Let H = G_y. Then G_x = g^(-1) H g, so H ⊆ g^(-1) H g. By Lemma 2.4, G_y = G_x. Let ≡ be the relation on X with u ≡ u' if G_u = G_{u'}. It is a G-invariant equivalence relation, since G_{h(u)} = h G_u h^(-1). Let e be the class of x. Every u ∈ e is fixed by G_x. Write X = Q/~ and let x be the class of b̄. A class of ~ that is fixed by Aut(A/b̄) is a union of orbits of Aut(A/b̄) on Q, and there are finitely many such orbits. So e is finite. The relation "u ≡ u'", pulled back to Q, is a G-invariant equivalence relation on Q; so e (as the union of its classes) is an imaginary, and G_e is the setwise stabiliser of e. The orbit of x under G_e lies in e, so it is finite. By (AD), G_e ⊆ G_x. Since y ≡ x, g(e) is the class of g(x) = y, which is e. So g ∈ G_e ⊆ G_x, and y = g(x) = x. For the last claim, let ψ, ψ' : X → X' be bijective G-maps. Then ψ'^(-1) ∘ ψ is a G-map from X to X with G_{ψ'^(-1)ψ(x)} = G_x. So ψ'^(-1)ψ(x) = x for every x. ∎

**Lemma 2.6 (maps between imaginary orbits). PROVED.** Let X and X' be imaginary orbits.
1. Every G-map from X to X is bijective.
2. If there are G-maps f : X → X' and f' : X' → X, then f and f' are bijective.

*Proof. We use Lemma 2.4 for the stabilisers.* (1) Let φ : X → X be a G-map and x ∈ X. Then G_x ⊆ G_{φ(x)}, since g(φ(x)) = φ(g(x)). Write φ(x) = h(x). Then G_{φ(x)} = h G_x h^(-1), and Lemma 2.4 gives G_x = G_{φ(x)}. If φ(g(x)) = φ(g'(x)), then g^(-1) g' ∈ G_{φ(x)} = G_x, so g(x) = g'(x). So φ is injective. It is surjective (Definition 1.2 (2)). (2) By (1), f' ∘ f is bijective. So f is injective, hence bijective. Then f' = (f' ∘ f) ∘ f^(-1) is bijective. ∎

---

## 3. The case d = 1

### 3.1 Point-imaginaries and two conditions

**Definition 3.1.** Let Q_1, …, Q_r be the orbits of G on A = binom(A, 1). A *sort* is an imaginary orbit Q_i/~ for some i and some G-invariant equivalence relation ~ on Q_i. A *point-imaginary* is an element of a sort. Let 𝒫 be the set of all point-imaginaries. The sorts are pairwise disjoint (`rmk:supports` (4)), so every y ∈ 𝒫 lies in exactly one sort. A real point a is the point-imaginary {a} of the sort Q_i/=. For x ∈ 𝒫, let P_x be the set of all y ∈ 𝒫 that do not define x, i.e., with G_y ⊄ G_x.

(D1) For every sort X and all x, y ∈ X: if y defines x, then y = x.

(D2) For every x ∈ 𝒫 that is not fixed by G and every finite set Y ⊆ P_x: Y does not define x, i.e., G_Y ⊄ G_x.

In words: (D1) says that no element of a sort is definable from another element of the same sort. (D2) says that the definable closure on point-imaginaries is *unary*: if a finite set of point-imaginaries defines a point-imaginary x that G moves, then one element of the set defines x.

**Remark 3.2.**
(a) (AD) implies (D1), by Lemma 2.5. So the Ramsey property implies (D1), by Lemma 2.3.
(b) No algebraicity gives (D1) for the sorts Q_i/= (real points): if G_b ⊆ G_a for points a, b of one orbit, then a = b.
(c) The Ramsey property does not imply (D2) (Example 5.5). (D2) does not imply the Ramsey property (Section 4: (Q, E, <) with n = ω).

### 3.2 The theorem

**Theorem 3.3. PROVED.** Suppose that A satisfies (D1) and (D2). Let W ⊆ Lin_F binom(A, 1) be an equivariant subspace. Then W = W^eq. Moreover, (MS^eq) holds on every sort X with at least two elements: BLin^eq_E(X) = Cog_E(X) for every linear subspace E ⊆ F^J (Definition 3.6).

The theorem uses neither no algebraicity nor the Ramsey property. The proof follows `prop:reconstruction`. It removes the imaginary local coefficients of a vector of W^eq one sort at a time, from the coarsest sorts to the finest. Twin pairs of sorts replace the duo orbits of real orbits. The proof has four steps: an order on the sorts (Lemma 3.4); twin pairs and the main step on a sort (Lemmas 3.7 and 3.8); balanced coefficients (Lemma 3.9); lifting (Lemma 3.10).

### 3.3 Types of sorts

**Lemma 3.4 (types). PROVED.** Call two sorts of the same *type* if they are isomorphic. For types τ, τ', write τ ≻ τ' if there is a G-map from a sort of type τ to a sort of type τ' and τ ≠ τ'.
1. There are finitely many types, and ≻ is a strict partial order.
2. If p : X → Z is a G-map between sorts that is not injective, then the type of X is ≻ the type of Z.
3. There is a list τ_1, …, τ_N of all types such that τ_k ≻ τ_l implies k < l, and τ_N is the type of the sorts with one element.

*Proof. We use Lemma 1.7 (2) and Lemma 2.6.* (1) Every sort is Q_i/~, and there are finitely many pairs (i, ~). Sorts of one type are isomorphic, so we may compose G-maps through them. If there are G-maps in both directions between sorts X and X', then they are bijective by Lemma 2.6 (2), and X and X' have the same type. Now let τ ≻ τ' ≻ τ''. Composition gives a G-map from a sort of type τ to a sort of type τ''. If τ = τ'', there would be G-maps in both directions between sorts of the types τ and τ', so τ = τ', which is false. So τ ≻ τ''. Hence ≻ is transitive. It is irreflexive by definition, so it is a strict partial order. (2) Let τ and τ' be the types of X and Z. If τ = τ', then there is a bijective G-map ψ : Z → X, and ψ ∘ p : X → X is not injective. This contradicts Lemma 2.6 (1). So τ ≻ τ'. (3) A finite strict partial order has such a list. Every sort maps onto a sort with one element (the quotient by the full relation), so the type of the sorts with one element is minimal, and we may put it last. ∎

**Convention 3.5.** Fix the list of Lemma 3.4 (3). For each k fix a sort I_k of type τ_k. Write c_k(v) = v|^eq_{I_k} ∈ F^{J_1(I_k)} ⊗ Lin_F I_k and E_k = E^eq_{I_k}. For k ≤ N + 1 let N_k be the set of all v ∈ Lin_F A with c_l(v) = 0 for every l ≥ k.

By Lemma 1.7 (2) and (3), every imaginary orbit I with J_1(I) ≠ ∅ is isomorphic to a sort, hence to some I_k. So W^eq is the set of all v with c_k(v) ∈ Lin_{E_k} I_k for every k. Also N_{N+1} = Lin_F A, and N_1 = {0}: for each i, the orbit Q_i is a sort of some type τ_l; if ψ : Q_i → I_l is bijective, then (Q_i, ψ) ∈ J_1(I_l), and the (Q_i, ψ)-component of c_l(v) is ψ_*(v|_{Q_i}), which is 0 only if v|_{Q_i} = 0.

### 3.4 Twin pairs and the main step on a sort

**Definition 3.6.** Let X be a sort and x ∈ X. A pair (x, x') ∈ X × X is a *twin pair* if, for every finite set Y ⊆ P_x, there is π ∈ G_Y with π(x) ≠ x and (x, π(x)) ∈ G·(x, x') (the orbit of the pair under G). For a linear subspace E ⊆ F^J, Cog_E(X) is the span of all vectors λ ⊗ (y − y') with λ ∈ E and (y, y') a twin pair of X. BLin^eq_E(X) is as in Definition 1.9.

For a real orbit Q_i (the sort Q_i/=) and no algebraicity, a twin pair in this sense is a twin pair over ∅ in the sense of `defn:twin-pair` (Lemma 3.7 (4)). So Definition 3.6 extends `defn:twin-pair` to sorts. The set P_x leaves out the members of the class x, which define x. This is how the proof gets around (O6) for d = 1.

**Lemma 3.7 (twin pairs exist). PROVED.** Suppose (D2). Let X be a sort with at least two elements, and let x ∈ X.
1. There is an x' with (x, x') a twin pair.
2. If (x, x') is a twin pair and g ∈ G, then (g(x), g(x')) is a twin pair.
3. If (x, x') is a twin pair, then x' ∈ X and x' ≠ x.
4. If X = Q_i/= and A has no algebraicity, then (x, x') is a twin pair if and only if it is a twin pair over ∅ (`defn:twin-pair`).

*Proof. Part (1) takes automorphisms over larger and larger finite sets and uses that there are finitely many orbits of pairs, as in `lem:duo-orbit-exists`.* (1) The set 𝒫 is countable. Write P_x = {y_1, y_2, …} and Y_n = {y_1, …, y_n} (if P_x is finite, Y_n = P_x for large n). The point x is not fixed by G, since G is transitive on X and X has two elements. By (D2), Y_n does not define x. So there is π_n ∈ G_{Y_n} with π_n(x) ≠ x. The group G has finitely many orbits on X × X, since X × X is the image of Q_i × Q_i ⊆ A^2 under a G-map. So one orbit Δ contains (x, π_n(x)) for infinitely many n. Let (x, x') ∈ Δ, and let Y ⊆ P_x be finite. Then Y ⊆ Y_n for all large n. Choose such an n with (x, π_n(x)) ∈ Δ. Then π_n ∈ G_Y, π_n(x) ≠ x, and (x, π_n(x)) ∈ G·(x, x'). (2) We have P_{g(x)} = g(P_x). Let Y ⊆ P_{g(x)} be finite. Take π for g^(-1)(Y). Then g π g^(-1) ∈ G_Y, it moves g(x), and (g(x), gπg^(-1)(g(x))) = g(x, π(x)) ∈ G·(g(x), g(x')). (3) Take Y = ∅. Some π moves x, and (x, π(x)) ∈ G·(x, x'). So x' ∈ X and x' ≠ x. (4) Suppose that (a, a') is a twin pair in the sense of Definition 3.6. Let D ⊇ {a} be finite. By no algebraicity, no point b ≠ a defines a. So D minus {a} is a finite subset of P_a, and Definition 3.6 gives the automorphism that `defn:twin-pair` asks for. Conversely, suppose that (a, a') is a twin pair over ∅, and let Y ⊆ P_a be finite. Let y ∈ Y. If y = {a}, then y defines a, which is not the case. So y contains a point c_y ≠ a. The point c_y defines y. Let D = {a} ∪ {c_y : y ∈ Y}. By `defn:twin-pair`, some π fixes every point of D minus {a}, moves a, and has (a, π(a)) ∈ G·(a, a'). Then π fixes every c_y, so π ∈ G_Y. ∎

**Lemma 3.8 (the finest relation and the main step on a sort). PROVED.** Suppose (D1) and (D2). Let X be a sort with at least two elements.
1. Let (x, x') be a twin pair of X, and let ≈ be a G-invariant equivalence relation on X other than equality. Then x ≈ x'.
2. Let ≈_X be the smallest equivalence relation on X that contains all twin pairs. Then ≈_X is G-invariant, it is not equality, and it is contained in every G-invariant equivalence relation on X other than equality.
3. For every linear subspace E ⊆ F^J: BLin^eq_E(X) = Cog_E(X) = ker σ_{≈_X}.

*Proof. Part (1) moves x by an automorphism that fixes an element equivalent to x; part (3) is the chain argument of Lemma 2.2 (3).* (1) As in Step 1 of the proof of Lemma 2.1, there is y ∈ X with y ≈ x and y ≠ x. By (D1), y does not define x, so y ∈ P_x. By Definition 3.6 with Y = {y}, there is π ∈ G_y with (x, π(x)) ∈ G·(x, x'). Then π(x) ≈ π(y) = y ≈ x. Choose g ∈ G with g(x) = x and g(π(x)) = x'. Then x' = g(π(x)) ≈ g(x) = x. (2) By Lemma 3.7 (2), ≈_X is invariant. By Lemma 3.7 (1) and (3), it is not equality. The last claim follows from (1). (3) Let λ ∈ E and let (y, y') be a twin pair. For every invariant ≈ other than equality, y ≈ y' by (1). So σ_≈(λ ⊗ (y − y')) = 0. Hence Cog_E(X) ⊆ BLin^eq_E(X). By (2), ≈_X is one of these relations. So BLin^eq_E(X) ⊆ ker σ_{≈_X}. Let u ∈ ker σ_{≈_X}. For every class C of ≈_X that meets the support of u, fix x_C ∈ C. Then u = Σ_C Σ_{x ∈ C} u(x) ⊗ (x − x_C), with u(x) ∈ E, and each x − x_C is a sum of terms ±(y − y') with (y, y') twin pairs, along a chain. So u ∈ Cog_E(X). ∎

### 3.5 Balanced coefficients and lifting

**Lemma 3.9 (balanced coefficients). PROVED.** Let k ≤ N, and let v ∈ Lin_F A with c_l(v) = 0 for every l > k. Then σ_≈(c_k(v)) = 0 for every G-invariant equivalence relation ≈ on I_k other than equality.

*Proof. A push-forward of a component of c_k(v) along a proper quotient map is a component of a later coefficient.* Let ≈ be such a relation, and let s : I_k → I_k/≈ be the quotient map. The set I_k/≈ is isomorphic to a sort: if I_k = Q_i/~, then I_k/≈ is isomorphic to Q_i/~', where ~' is the preimage of ≈. So there is a bijective G-map ψ from I_k/≈ to some I_l. The map ψ ∘ s is not injective. By Lemma 3.4 (2), τ_k ≻ τ_l, so l > k. Let (Q, p) ∈ J_1(I_k). The (Q, p)-component of σ_≈(c_k(v)) is s_*(p_*(v|_Q)) = (s ∘ p)_*(v|_Q). Its image under ψ is (ψ ∘ s ∘ p)_*(v|_Q), the (Q, ψ ∘ s ∘ p)-component of c_l(v), which is 0. ∎

**Lemma 3.10 (lifting). PROVED.** Suppose (D1) and (D2). Let k < N, λ ∈ E_k, and let (x, x') be a twin pair of I_k. Then there is a w ∈ W with c_k(w) = λ ⊗ (x − x') and c_l(w) = 0 for every l > k.

*Proof. We apply 1 − π to a vector of W, where π moves x and fixes every other point-imaginary that occurs in the coefficients c_l with l ≥ k.* By Lemma 1.6 (2), there is w_0 ∈ W with c_k(w_0)(x) = λ. Let D be the set of atoms of w_0. Let Y be the set of all y ∈ P_x of the form y = p(a), with a ∈ D, l ∈ {1, …, N} and (Q, p) ∈ J_1(I_l) such that a ∈ Q. The set Y is finite (Lemma 1.7 (1)). By Definition 3.6, there is π ∈ G_Y with π(x) ≠ x and (x, π(x)) ∈ G·(x, x').

*The atoms of the coefficients.* Let l ≥ k. Every element of I_l at which c_l(w_0) is not 0 has the form y = p(a) with a ∈ D and (Q, p) ∈ J_1(I_l). Suppose that y ∉ Y. Then y ∉ P_x, so y defines x. Hence the map r : I_l → I_k with r(g(y)) = g(x) is a well-defined G-map. If r is not injective, Lemma 3.4 (2) gives τ_l ≻ τ_k, so l < k, a contradiction. So r is bijective and l = k. Then y and x lie in the sort I_k and y defines x. By (D1), y = x. So: for l > k, π fixes every element at which c_l(w_0) is not 0; for l = k, π fixes every such element other than x.

*The computation.* Let w_1 = w_0 − π(w_0). Then w_1 ∈ W. By Lemma 1.6 (1), c_l(w_1) = c_l(w_0) − π(c_l(w_0)). For l > k this is 0. For l = k, the terms at the elements other than x cancel, and c_k(w_1) = λ ⊗ (x − π(x)). Choose g ∈ G with g(x) = x and g(π(x)) = x'. Let w = g(w_1) ∈ W. Then c_l(w) = g(c_l(w_1)) = 0 for l > k, and c_k(w) = λ ⊗ (x − x'). ∎

### 3.6 Proof of Theorem 3.3

*Proof of Theorem 3.3. The proof is an induction over the list of types, as in `prop:reconstruction`.* The main step on sorts is Lemma 3.8 (3). We show W^eq ∩ N_k ⊆ W by induction on k ∈ {1, …, N + 1}. For k = 1, N_1 = {0} (Convention 3.5). Let k ≤ N, and suppose W^eq ∩ N_k ⊆ W. Let v ∈ W^eq ∩ N_{k+1}.

*Case k = N.* The sort I_N has one element e. Since v ∈ W^eq, c_N(v)(e) ∈ E_N. By Lemma 1.6 (2), there is w ∈ W with c_N(w)(e) = c_N(v)(e). Then v − w ∈ W^eq ∩ N_N, so v − w ∈ W, and v ∈ W.

*Case k < N.* Let u = c_k(v). Since v ∈ W^eq, u ∈ Lin_{E_k} I_k. By Lemma 3.9, σ_≈(u) = 0 for every invariant ≈ other than equality. So u ∈ BLin^eq_{E_k}(I_k). The sort I_k has at least two elements (Lemma 3.4 (3)). By Lemma 3.8 (3), u = Σ_r λ_r ⊗ (x_r − x'_r) with λ_r ∈ E_k and twin pairs (x_r, x'_r). Lemma 3.10 gives w_r ∈ W with c_k(w_r) = λ_r ⊗ (x_r − x'_r) and c_l(w_r) = 0 for l > k. Let w = Σ_r w_r. Then v − w ∈ W^eq (Lemma 1.6 (3)) and v − w ∈ N_k. By the induction hypothesis, v − w ∈ W. So v ∈ W.

For k = N + 1 we get W^eq = W^eq ∩ N_{N+1} ⊆ W. With Lemma 1.6 (3), W = W^eq. ∎

### 3.7 Where the hypotheses are used

**Corollary 3.11. PROVED.** Suppose that the age of A is a Ramsey class and that A satisfies (D2). Then every equivariant W ⊆ Lin_F binom(A, 1) satisfies W = W^eq.

*Proof.* By Lemma 2.3 and Lemma 2.5, A satisfies (D1). Apply Theorem 3.3. ∎

**Remark 3.12 (where each hypothesis is used).**
(a) *The Ramsey property* is used only to get (D1), through (AD) (Lemmas 2.3 and 2.5). In Theorem 3.3, (D1) is used twice: in Lemma 3.8 (1), to know that an element y ≠ x of X with y ≈ x does not define x; and in Lemma 3.10, to know that an atom of c_k(w_0) other than x is not over x. Without (D1), a sort can have non-trivial G-automorphisms. This happens for (Q, E, <) with n = 2 (Section 4), and there the conclusion still holds. I do not know whether (D1) can be dropped from Theorem 3.3.
(b) *(D2)* is used in Lemma 3.7 (1), to get twin pairs, and through Definition 3.6 in Lemma 3.10, to move x while fixing a finite set Y ⊆ P_x. (D2) cannot be dropped: (Q, E, <) with n ≥ 3 finite classes has no algebraicity and satisfies (D1), but not (D2), and W ≠ W^eq for one W (Proposition 4.4).
In the form asked in Task F (3), this example shows that no algebraicity alone does not imply W = W^eq for d = 1, so a further hypothesis is needed (the Ramsey property, or (D2)). It does not show that (D1) is needed, since it satisfies (D1).
(c) *No algebraicity* is not used. For example, the structure `paired` (Example 1.5 (b)) has algebraicity and satisfies (D1) and (D2) (the definable closure of a finite set of points is the set together with the partners). So Theorem 3.3 gives W = W^eq there, while W ≠ Ŵ for some W (`experiments/local-coefficients/README.md`, negative control).
(d) *Oligomorphy* is used for the finiteness of the types, of the sets J_1(I) and of the orbits of G on X × X.

**Remark 3.13 (the main step on real orbits is not enough).** One might hope for an imaginary analogue of `thm:criterion`: if (MS^eq) holds for all real orbits of length at most d, then W = W^eq for all W. This is false already for d = 1. The structure (Q, E, <) with n = 3 has no algebraicity, so (MS^eq) holds for every S-orbit of length 1 and every finite S (Lemma 2.2 (3)). But W ≠ W^eq for the subspace W_T of Proposition 4.4. The proof of Theorem 3.3 shows what is missing: the main step on the sorts themselves (Lemma 3.8 (3)) together with lifting (Lemma 3.10). For n = 3, the sort X of the three classes has no twin pairs: the class C_1 is fixed by G_Y for Y = {C_2, C_3}, and C_2, C_3 ∈ P_{C_1}. So Cog_F(X) = {0}, while BLin^eq_F(X) is the plane of vectors with sum 0.

---

## 4. The examples (Q, E, <)

### 4.1 The structures with n dense classes

**Setting 4.1.** Let n ∈ {2, 3, …} ∪ {ω}, and let A = (Q, E, <) be entry 30 of `tab:list`: E is an equivalence relation with n classes, and every class is dense in (Q, <). This structure has no algebraicity (`tab:list`). Its age is not a Ramsey class: for n finite, G acts without fixed point on the finite set of classes ([KPT], Section 6 (A), the paragraph on the classes of type (iv)); for n = ω, this is [KPT], Theorem 6.4. Let X be the set of classes. For a class C and v ∈ Lin_F A, write s_C(v) = Σ_{a ∈ C} v(a), and let σ : Lin_F A → Lin_F X be the class-sum map, σ(v)(C) = s_C(v). For a ∈ A, [a] is its class.

**Lemma 4.2. PROVED.**
1. Let τ be a permutation of X, and let F_0 ⊆ A be finite with τ([a]) = [a] for every a ∈ F_0. Then some g ∈ G fixes every point of F_0 and satisfies g(C) = τ(C) for every class C.
2. A is one orbit of G, and the G-invariant equivalence relations on A are equality, E and A × A.

*Proof. Part (1) is a back-and-forth argument; part (2) uses the orbits of G on pairs.* (1) Call a finite partial map p : A → A *good* if it preserves <, satisfies p(a) ∈ τ([a]) for every a in its domain, contains F_0 in its domain, and fixes every point of F_0. A good map preserves E, since [a] = [b] if and only if τ([a]) = τ([b]). So it is an isomorphism between finite substructures. The identity of F_0 is good. Let p be good and let c ∉ dom(p). The points of dom(p) cut Q into finitely many open intervals, and c lies in one of them. The image of this interval under p (the interval between the images of its end points) contains infinitely many points of the class τ([c]), since every class is dense. Choose one, c', outside the range of p. Then p ∪ {(c, c')} is good. In the same way we can add a point to the range, with τ^(-1) in place of τ. A back-and-forth construction along an enumeration of Q gives a bijection g of Q whose finite restrictions are good. It preserves < and E, so g ∈ G, and it has the required properties. (2) Any two points induce isomorphic substructures, so A is one orbit (`eg:counterexample`). Two pairs of distinct points lie in one orbit of G if and only if they have the same order and the same E-relation, by homogeneity. Let ~ be a G-invariant equivalence relation other than equality. It is symmetric, so ~ minus equality is a union of some of the two sets {(a, b) : a ≠ b, a E b} and {(a, b) : not a E b}. If ~ contains the second set, let a ≠ b with a E b and let c be in another class (n ≥ 2). Then a ~ c ~ b, so ~ contains the first set too, and ~ = A × A. Otherwise ~ = E. ∎

**Proposition 4.3 (the equivariant subspaces for d = 1). PROVED.** Let F be a field. The non-zero equivariant subspaces of Lin_F A are the sets σ^(-1)(U), where U is a non-zero subspace of Lin_F X that is invariant under all permutations of X. These subspaces U are:
- for n = ω: Aug (the vectors with sum 0) and Lin_F X;
- for n finite: T (the constant vectors), Aug and Lin_F X.

So the equivariant subspaces of Lin_F A are 0, Cog := ker σ, BLin(A) := σ^(-1)(Aug) (the vectors whose coefficients sum to 0), Lin_F A, and, for n finite, W_T := σ^(-1)(T) = {v : s_C(v) is the same for all classes C}.

*Proof. We combine `lem:minimality` with Lemma 2.2 and Lemma 4.2.* Let W ≠ 0 be an equivariant subspace. Since A is one orbit and A has no algebraicity, `lem:minimality` gives Cog_F(A) ⊆ W. By Lemma 4.2 (2), the finest invariant equivalence relation other than equality is E. By Lemma 2.2 (2) and (3), ≈_A = E and Cog_F(A) = ker σ. So W = σ^(-1)(σ(W)), and σ(W) is a non-zero subspace of Lin_F X. It is invariant under the action of G on X, which is the action of all permutations of X by Lemma 4.2 (1) with F_0 = ∅. Conversely, every σ^(-1)(U) is equivariant. Let U ≠ 0 be invariant under all permutations. If U contains a vector u with u(C) ≠ u(C') for two classes C ≠ C', let t be the transposition of C and C'. Then u − t(u) = (u(C) − u(C')) · (C − C') ∈ U. So C − C' ∈ U, and all such differences lie in U, since the permutations are transitive on pairs of distinct classes. These differences span Aug, which has codimension 1 in Lin_F X. So U is Aug or Lin_F X. Otherwise all vectors of U are constant. For n = ω there is no non-zero constant vector with finite support. For n finite, U = T. ∎

### 4.2 The imaginary closures

**Proposition 4.4. PROVED.** Let d = 1.
1. Up to isomorphism, the sorts are A, X and the sort {⋆} with one element. We have J_1(A) = {(A, id)} and J_1({⋆}) = {(A, const)}. For n ≠ 2, J_1(X) = {(A, q)} with q(a) = [a]. For n = 2, J_1(X) = {(A, q), (A, q^c)}, where q^c(a) is the class other than [a]. So the imaginary local coefficients of v are v(a) at a ∈ A, s_C(v) at C ∈ X (for n = 2: the pair (s_C(v), s_{C'}(v)), where C' is the other class), and Σ_a v(a) at ⋆.
2. For n = ω and for n = 2, every equivariant W ⊆ Lin_F A satisfies W = W^eq.
3. For n finite with n ≥ 3, and for every field F: the subspaces 0, Cog, BLin(A) and Lin_F A satisfy W = W^eq. The subspace W_T does not: W_T^eq = Lin_F A if the characteristic of F does not divide n, and W_T^eq = BLin(A) if it divides n. In both cases W_T ≠ W_T^eq.
4. The subspace Cog = ker σ (the subspace of `eg:counterexample`) satisfies Cog ≠ Ĉog = BLin(A), for every n. So the imaginary local closure is finer than the local closure of the note.
5. For n = ω, (D1) and (D2) hold. For n = 2, (D2) holds and (D1) fails. For n ≥ 3 finite, (D1) holds and (D2) fails.

*Proof. We compute the spaces E^eq for each subspace of Proposition 4.3; the conditions (D1) and (D2) follow from Lemma 4.2 (1).*
(1) By Lemma 4.2 (2), the sorts are A = A/=, X = A/E and A/(A × A). By Proposition 1.8 (2), J_1(A) = {(A, id)}. A G-map p : A → X maps a to a class fixed by G_a. By Lemma 4.2 (1), G_a induces every permutation of X that fixes [a]. For n ≥ 3 or n = ω, these permutations fix no class other than [a], so p = q. For n = 2 they fix both classes, so p ∈ {q, q^c}, and q^c is a G-map since every g ∈ G permutes the two classes. The formulas follow from Definition 1.4: the (A, q^c)-component at C is Σ { v(a) : q^c(a) = C } = s_{C'}(v).
(2) and (3). We compute E^eq_A, E^eq_X and E^eq_⋆ for each W of Proposition 4.3. For W = 0 all three are 0, and W^eq = 0. For W = Lin_F A there is nothing to show. For W = Cog: E^eq_A = F (the vector a − b with a ≠ b, a E b, lies in Cog), and the coefficients at X and at ⋆ of every w ∈ Cog are 0. So Cog^eq is the set of all v with s_C(v) = 0 for every C, which is Cog. For W = BLin(A): the coefficient at ⋆ is 0 on W, so W^eq ⊆ BLin(A) = W. For W = W_T and n = 2: the coefficient of w ∈ W_T at C is (s, s) with s = s_C(w) = s_{C'}(w). So E^eq_X is contained in the diagonal of F^2, and every v ∈ W_T^eq has s_C(v) = s_{C'}(v), i.e., v ∈ W_T. Now let n ≥ 3 be finite and W = W_T. Choose one point in each class, and let w be their sum. Then w ∈ W_T and s_C(w) = 1 for every C. So E^eq_X = F and E^eq_A = F. The coefficient of w' ∈ W_T at ⋆ is n · s for the common value s of the class sums. So E^eq_⋆ = F if the characteristic does not divide n, and E^eq_⋆ = 0 otherwise. Hence W_T^eq = Lin_F A, respectively W_T^eq = BLin(A). In the first case a single point a lies in W_T^eq but not in W_T, since s_{[a]}(a) = 1 and s_C(a) = 0 for the other classes. In the second case a − b with [a] ≠ [b] lies in BLin(A) but not in W_T.
(4) This is `eg:counterexample` (`rmk:counterexample-general`).
(5) Let ⋆ be the element of the sort with one element. The point-imaginaries are the points, the classes and ⋆.
*(D2) at a point a.* Since P_a ⊆ 𝒫 minus {a}, it is enough to show that no finite set Y ⊆ 𝒫 minus {a} defines a. Let Y be such a set. Let F_1 be the set of points in Y, together with one point c_C ≠ a of each class C ∈ Y. Choose a' ∈ [a] outside F_1 ∪ {a} with the same order relations to the points of F_1 as a; this is possible since [a] is dense. The map that fixes F_1 and sends a to a' preserves < and E. By homogeneity it extends to some g ∈ G. Then g fixes the points of Y and the classes in Y, so g ∈ G_Y, and g(a) ≠ a.
*(D2) at a class C, n = ω.* The points of C and C itself define C. So P_C ⊆ 𝒫 minus (C ∪ {C}), and it is enough to show that no finite set Y ⊆ 𝒫 minus (C ∪ {C}) defines C. Let Y be such a set. Choose a class C'' ≠ C that is not in Y and contains no point of Y. By Lemma 4.2 (1), for the transposition of C and C'' and for F_0 the set of points of Y, some g ∈ G fixes the points of Y and maps C to C''. It fixes every class in Y, since these classes are different from C and C''. So g ∈ G_Y and g(C) ≠ C.
*(D2) at a class C, n = 2.* Let C' be the other class. Every g ∈ G permutes {C, C'}. So every point and the class C' define C. Hence P_C ⊆ {⋆}, and for Y ⊆ {⋆} we have G_Y = G, which does not fix C.
*(D2) fails for n ≥ 3 finite.* Let C_1, …, C_n be the classes and Y = {C_2, …, C_n}. For j ≥ 2, G_{C_j} contains an element that moves C_1 (Lemma 4.2 (1) with a transposition that fixes C_j; here n ≥ 3 is used). So Y ⊆ P_{C_1}. But every g ∈ G_Y fixes C_1, the only class left. So Y defines C_1.
*(D1).* For points, (D1) follows from no algebraicity. For n ≥ 3 or n = ω and classes C ≠ C', G_{C'} contains an element that moves C, by Lemma 4.2 (1). For n = 2, G_{C_1} = G_{C_2}, so (D1) fails. ∎

**Remark 4.5 (on (O4)).** The observation (O4) is correct. For n = ω, the subspace of `eg:counterexample` satisfies W = W^eq; in fact all four equivariant subspaces of Lin_F A do, and this also follows from Theorem 3.3. The same holds for n = 2, where (D1) fails; so Theorem 3.3 does not cover n = 2, but the direct computation does. For n = 3, the subspace W_T = {all three class sums are equal} satisfies W_T ≠ W_T^eq, for every field. This agrees with (O3): the sort X is finite with three elements, so (AD) fails, and the age is not a Ramsey class. The example works for every finite n ≥ 3. In it, no algebraicity holds, (D1) holds and (MS^eq) holds for every real S-orbit of length 1, but (D2) fails.

### 4.3 A Ramsey example: the convexly ordered equivalence relation

**Setting 4.6.** Let A_c = (Q^2, E, <_ℓ), where <_ℓ is the lexicographic order and (r, s) E (r', s') if r = r'. This is the Fraïssé limit of the class of finite convexly ordered equivalence relations ([KPT], Section 6 (A), the paragraphs before Theorem 6.6). Its age is a Ramsey class: [KPT], Theorem 6.6 and Corollary 6.8 (CITED; I read the statements and the proof in `kpt.txt`). The proof of [KPT], Theorem 6.6, shows that π ↦ (f_π, g_π) is an isomorphism of G with Aut(Q, <) ⋉ Aut(Q, <)^Q: here f_π is the permutation of the classes I_r = {r} × Q, and (g_π)_r maps the second coordinates of I_r to those of I_{f_π(r)}.

**Proposition 4.7. PROVED** (with the Ramsey property CITED).
1. A_c has no algebraicity, and it does not have least supports up to length 1.
2. The G-invariant equivalence relations on A_c are equality, E and A_c × A_c. The group G acts on the set X of classes as Aut(Q, <) acts on Q.
3. (D1) and (D2) hold. So every equivariant W ⊆ Lin_F binom(A_c, 1) satisfies W = W^eq (Theorem 3.3).
4. The equivariant subspaces of Lin_F A_c are 0, Cog := ker σ, BLin(A_c) and Lin_F A_c. The subspace Cog satisfies Cog = Cog^eq but Cog ≠ Ĉog = BLin(A_c).

So for d = 1 and this Ramsey structure without least supports, local coefficients with imaginaries restore the conclusion, while the local coefficients of the note do not.

*Proof. Everything follows from the description of G as a semidirect product.* (1) Let S be finite and a = (r, s) ∉ S. The automorphisms (id, g) with g_{r'} = id for r' ≠ r and g_r ∈ Aut(Q, <) fixing the second coordinates of the points of S in I_r fix S, and they move s to infinitely many values. The class I_r has the supports {a} and {b} for any two points a ≠ b of I_r, and ∅ does not support it; so it has no least support (as in `eg:least-supports` (2)). (2) Two pairs of distinct points lie in one orbit if and only if they have the same order and the same E-relation (homogeneity). The argument of Lemma 4.2 (2) applies. The second claim holds since f_π ranges over all of Aut(Q, <). (3) *(D1).* For points, by (1). For classes, the stabiliser in Aut(Q, <) of a rational number r' moves every r ≠ r'. *(D2) at a point a = (r, s).* It is enough to show that no finite set Y ⊆ 𝒫 minus {a} defines a. Let Y be such a set. Choose g_r ∈ Aut(Q, <) that fixes the second coordinates of the points of Y in I_r and moves s. Then (id, g), with g_{r'} = id for r' ≠ r, fixes every class and every point of Y, and moves a. *(D2) at a class I_r.* The points of I_r and I_r itself define I_r. So it is enough to show that no finite set Y of point-imaginaries outside I_r ∪ {I_r} defines I_r. Let R be the set of the first coordinates of the points and classes in Y. Then r ∉ R. Choose f ∈ Aut(Q, <) that fixes R pointwise and moves r. The map (r', s') ↦ (f(r'), s') is an automorphism of A_c. It lies in G_Y and moves I_r. (4) As in Proposition 4.3, with the subspaces of Lin_F X that are invariant under Aut(Q, <): these are 0, Aug and Lin_F X, by `lem:minimality` for Ord and `eg:duo-orbit` (Cog_F(Q) = BLin_F(Q) = Aug for Ord). Then Cog = Cog^eq by (3), and Ĉog = BLin(A_c) ≠ Cog by `rmk:counterexample-general`. ∎

### 4.4 Other candidate structures

**Example 4.8 (two nested convex equivalence relations). PROVED** (Ramsey property from [KPT], as below). Let A_nest = (Q^3, E_1, E_2, <_ℓ), where <_ℓ is the lexicographic order, (r, s, t) E_2 (r', s', t') if r = r', and (r, s, t) E_1 (r', s', t') if r = r' and s = s'. The maps (r, s, t) ↦ (f(r), g_r(s), h_{r,s}(t)) with f, g_r, h_{r,s} ∈ Aut(Q, <) form G, and they extend every isomorphism between finite substructures (extend the induced map on the first coordinates, then on the second coordinates inside each E_2-class, then on the third coordinates inside each E_1-class). So A_nest is homogeneous, and G is an iterated semidirect product of products of copies of Aut(Q, <). By [KPT], Theorem 6.5 and Lemma 6.7 (ii), (iii), G is extremely amenable, and by [KPT], Theorem 4.8, the age of A_nest is a Ramsey class (this is the proof of [KPT], Theorem 6.6, applied twice; equivalently, A_nest has the automorphisms of the blow-up of (Q^2, E, <_ℓ) at level 1 in the sense of Definition 5.1, and Proposition 5.2 (3) applies). As in Proposition 4.7: A_nest has no algebraicity, the E_1-class of a point has the supports {a} and {b} for two of its points and no least support, and the G-invariant equivalence relations on A_nest are equality, E_1, E_2 and A_nest × A_nest. The point-imaginaries are the points (r, s, t), the E_1-classes (r, s), the E_2-classes (r) and ⋆. A finite set Y of point-imaginaries defines the E_2-class r if and only if some element of Y has first coordinate r; it defines the E_1-class (r, s) if and only if some point or E_1-class in Y has the coordinates (r, s); and it defines a point only if the point is in Y. (Otherwise one of f, g_r, h_{r,s} can move the coordinate in question and fix the finitely many coordinates of Y.) In each case one element of Y defines the point-imaginary, so (D2) holds; (D1) holds by the same description. By Theorem 3.3, every equivariant W ⊆ Lin_F binom(A_nest, 1) satisfies W = W^eq.

**Remark 4.9 (the convexly ordered dense C-relation).** For d = 1 this structure gives nothing new. Its relation C is ternary. Assume, as in the usual axioms, that the truth of C on a triple with a repeated entry depends only on the pattern of equalities. Then a substructure with two points is determined by the order, and all increasing pairs form one orbit (homogeneity). So G is primitive on the points, the structure has least supports up to length 1 (`cor:degree-one`, if it has no algebraicity), and W = Ŵ = W^eq for d = 1 (`cor:degree-one` and Proposition 1.8 (3)). The imaginaries of this structure (the nodes of the tree, which are quotients of orbits of pairs) matter only for d ≥ 2. I did not verify a citation for its Ramsey property; for d = 1 it is not needed. Its no algebraicity is also not verified here.

---

## 5. The Ramsey property alone: the case d = 1 is the general case

This section shows that the question "Ramsey property and no algebraicity imply W = W^eq for d = 1" contains the same question for every d, and for structures with algebraicity. The tool is a blow-up that turns d-tuples of a structure B into points.

**Definition 5.1 (blow-up).** Let B be a structure as in Setting 1.1, possibly with algebraicity, with linear order <_B. Let k_0 ≥ 2 be at least the largest arity of a relation of B. Let d ≥ 1 and X = binom(B, d). The *quantifier-free type* of a tuple c̄ of B is the set of the atomic formulas (relations of B and equalities between entries) that hold on c̄. The *blow-up* B_d[Q] is the structure on the set X × Q with the following relations:
- for every k ≤ k_0 and every quantifier-free type t of a kd-tuple of B, a k-ary relation R_t: ((x_1, r_1), …, (x_k, r_k)) ∈ R_t if the concatenation x_1 x_2 … x_k has type t;
- a binary relation P: (x, r) P (x', r') if x = x' and r < r';
- the linear order <: (x, r) < (x', r') if x <_lex x', or x = x' and r < r'; here <_lex is the lexicographic order on increasing d-tuples.
There are finitely many relations. The set {x} × Q is the *fibre* of x. Let q : Lin_F (X × Q) → Lin_F X be the linear map with q((x, r)) = x.

**Proposition 5.2 (blow-ups). PROVED.** Let A = B_d[Q] and G = Aut(A).
1. A is homogeneous, and it has no algebraicity.
2. Every π ∈ G maps fibres onto fibres, and the induced permutation of X is induced by a unique h ∈ Aut(B). The map ρ : π ↦ h is a surjective continuous homomorphism. Its kernel N is the set of the maps (x, r) ↦ (x, φ_x(r)) with φ_x ∈ Aut(Q, <) for every x, and N, with the topology of `conv:topology`, is the product of the groups Aut(Q, <). The map σ : Aut(B) → G, σ(h)(x, r) = (h(x), r), is a continuous homomorphism with ρ ∘ σ = id.
3. If the age of B is a Ramsey class, then the age of A is a Ramsey class.
4. The orbits of G on A are the sets O × Q for the orbits O of Aut(B) on X. A G-invariant equivalence relation on O × Q other than equality contains the relation "same fibre". These relations correspond to the Aut(B)-invariant equivalence relations on O.
5. Let W ⊆ Lin_F A be an equivariant subspace, and let O × Q be an orbit such that w|_{O × Q} ≠ 0 for some w ∈ W. Then W contains every vector of ker q with support in O × Q.
6. Let W_1 ⊆ Lin_F binom(B, d) be an equivariant subspace. Then q^(-1)(W_1) is an equivariant subspace of Lin_F binom(A, 1), and (q^(-1)(W_1))^eq = q^(-1)(W_1^eq). Here the left side is the imaginary local closure in A for d = 1, and W_1^eq is the imaginary local closure in B at level d. So q^(-1)(W_1) = (q^(-1)(W_1))^eq if and only if W_1 = W_1^eq.

*Proof. The structure on fibres is free, so automorphisms of B and of Q combine; then the sorts of A are the sorts of B and the real orbits of A.*
(1) *Homogeneity.* Let f be an isomorphism between finite substructures of A, with domain S. The binary relations R_t say whether two points lie in one fibre. So f induces a bijection f_X between the sets S_X and T_X of the fibres of the points of the domain and of the range. The map f_X preserves the quantifier-free types of all concatenations of at most k_0 tuples of S_X. Let C_S be the set of the entries of the tuples in S_X. Define g on C_S by g(x_j) = (f_X(x))_j for x ∈ S_X and j ≤ d. This is well defined, since the type of the concatenation x y says which entries of x and y are equal. It preserves the relations of B and <_B: a relation of arity at most k_0 on entries of at most k_0 tuples of S_X is part of the type of their concatenation. So g is an isomorphism between finite substructures of B. Since B is homogeneous, g extends to some h ∈ Aut(B). Then h maps every x ∈ S_X to f_X(x). For every x ∈ S_X, the map r ↦ r' with f((x, r)) = (f_X(x), r') preserves the order, since f preserves P; extend it to φ_x ∈ Aut(Q, <), and let φ_x = id for x ∉ S_X. The map (x, r) ↦ (h(x), φ_x(r)) preserves every R_t (since h preserves types), P and < (since h preserves <_B and hence <_lex). It extends f. *No algebraicity.* Let S ⊆ A be finite and (x, r) ∉ S. The maps (y, s) ↦ (y, φ_y(s)), where φ_y = id for y ≠ x and φ_x fixes the finitely many second coordinates of the points of S in the fibre of x, are automorphisms in Aut(A/S). They move r to infinitely many values.
(2) The relations R_t with k = 2 say which points lie in one fibre, so π maps fibres onto fibres. The induced permutation π_X of X preserves the types of concatenations. As in (1), it induces a bijection h of B; here every point of B is an entry of some tuple in X, since B is infinite. The map h preserves the relations of B, so h ∈ Aut(B), and h is unique. The remaining claims are direct: ρ is a homomorphism; σ(h) ∈ G; ρ(σ(h)) = h; the kernel consists of the maps that fix every fibre and preserve the order in it. If π fixes the points (x_1, r_1), …, (x_n, r_n), then ρ(π) fixes the entries of x_1, …, x_n; every finite set of points of B lies in the entries of finitely many tuples. So ρ is continuous. In the same way σ is continuous, and the topology on N is the product topology.
(3) By `thm:kpt` (from [KPT], Theorem 4.8), Aut(B) is extremely amenable. The group Aut(Q, <) is extremely amenable ([KPT], Theorem 6.5). By [KPT], Lemma 6.7 (iii), N is extremely amenable. The map Aut(B) → G/N, h ↦ σ(h)N, is a continuous bijective homomorphism, and its inverse is induced by ρ, which is continuous. So G/N is isomorphic to Aut(B) as a topological group, and it is extremely amenable. By [KPT], Lemma 6.7 (ii), G is extremely amenable. The structure A is homogeneous with finitely many relations and a linear order, so its age is a Fraïssé order class with limit A. By [KPT], Theorem 4.8, its age is a Ramsey class (in the sense of `defn:ramsey-class`, as the proof of `thm:kpt` explains). This is the argument of [KPT], proof of Theorem 6.6, with B in place of (Q, <).
(4) N acts transitively on every fibre, and Aut(B) acts on X through σ. So the orbits are as stated. Let ~ be G-invariant, not equality, and let (x, r) ~ (y, s) be distinct. If x ≠ y, choose φ ∈ N with φ_x = id and φ_y(s) = s' ≠ s. Then (x, r) ~ (y, s'), so (y, s) ~ (y, s'). So in both cases ~ relates two distinct points of one fibre. The group G is transitive on the pairs ((x, r), (x, r')) with r < r' and x ∈ O. So ~ contains all such pairs, and by symmetry it contains "same fibre". Such a relation is determined by the induced relation on O, which is Aut(B)-invariant, and conversely.
(5) A has no algebraicity by (1). As in the proof of `lem:lifting` (with `lem:extraction` (1) and (2) for m = m' = 1), W contains a non-zero multiple of cog(a, b) = a − b for some pair (a, b) in a duo orbit of O × Q. As in the proof of `lem:minimality`, W contains every cog of O × Q, so W ⊇ Cog_F(O × Q). By (4), the finest invariant equivalence relation on O × Q other than equality is "same fibre". By Lemma 2.2 (3), Cog_F(O × Q) is the set of the vectors with support in O × Q whose sum over every fibre is 0. These are the vectors of ker q with support in O × Q.
(6) *Sorts.* By (4), every sort of A is either an orbit O × Q itself, or isomorphic to O/~_B for an orbit O and an Aut(B)-invariant relation ~_B, with G acting through ρ. *Maps.* Let I be an imaginary orbit of A with J_1(I) ≠ ∅, and let (O × Q, p) ∈ J_1(I). If p is injective, then I is isomorphic to O × Q, and N acts non-trivially on I. Then J_1(I) = {(O × Q, p)}: a non-injective G-map from some O' × Q to I would factor through the fibres (see below), so N would act trivially on I; a bijective G-map from O' × Q to I gives a bijective G-map from O' × Q to O × Q, and by no algebraicity a point that defines a point b equals b, so O' = O and the map is p. Moreover E^eq_I = F for W = q^(-1)(W_1), since W contains (x, r) − (x, r'). So the condition at I is empty. If p is not injective, then by (4) ker p contains "same fibre", so p = p' ∘ q_O, where q_O(x, r) = x and p' : O → I is a G-map. Then N acts trivially on I, so I is an imaginary orbit of B (with Aut(B) acting through σ), and (O × Q, p) ↦ (O, p') is a bijection from J_1(I) to J_d(I) (the set for B). Conversely, every imaginary orbit of B with J_d(I) ≠ ∅ arises in this way. For v ∈ Lin_F A we have p_*(v|_{O × Q}) = p'_*(q(v)|_O), since the fibre of p over e is the union of the fibres {x} × Q with p'(x) = e. So v|^eq_I in A is q(v)|^eq_I in B. Since q(q^(-1)(W_1)) = W_1, the spaces E^eq_I of q^(-1)(W_1) in A and of W_1 in B are equal. Hence v ∈ (q^(-1)(W_1))^eq if and only if q(v) ∈ W_1^eq. ∎

**Corollary 5.3. PROVED.** The following are equivalent.
(a) For every structure A as in Setting 1.1 with no algebraicity whose age is a Ramsey class, every equivariant W ⊆ Lin_F binom(A, 1) satisfies W = W^eq.
(b) For every structure B as in Setting 1.1 whose age is a Ramsey class (with or without algebraicity) and every d ≥ 0, every equivariant W ⊆ Lin_F binom(B, d) satisfies W = W^eq.
If (b) holds, then the conclusion of `conj:ramsey` holds for every structure and every d as in `conj:ramsey`.

*Proof.* (b) gives (a) with B = A and d = 1. Assume (a). For d = 0, Lin_F binom(B, 0) = F, and the coefficient at the sort {()} contains the coefficient v(()) itself; so W^eq = W. For d ≥ 1, let A = B_d[Q]. By Proposition 5.2 (1) and (3), A is as in (a). By Proposition 5.2 (6), every W_1 ⊆ Lin_F binom(B, d) satisfies W_1 = W_1^eq. The last claim follows from Proposition 1.8 (3). ∎

**Remark 5.4 (status of the question for d = 1).** By Corollary 5.3, the question of Task F (3) for d = 1, with only the Ramsey property and no algebraicity, is equivalent to the imaginary question for all d. A positive answer would prove `conj:ramsey` also for structures that have least supports up to length d but not up to every length; `rmk:ramsey-main` (1) lists this case as open. It would also settle the imaginary question for (Q^2, E, <_ℓ) at every level d ≥ 2. So the question for d = 1 in this generality is OPEN, and it is as hard as the whole question. The extra hypothesis (D2) of Corollary 3.11 is what makes d = 1 easy.

**Example 5.5 (the Ramsey property does not imply (D2)). PROVED, with one step CITED.** Let A_2 = Ord_2[Q] be the blow-up of Ord = (Q, <) at level 2. By Proposition 5.2, A_2 has no algebraicity and its age is a Ramsey class (`eg:ramsey-class` (1)). So A_2 satisfies (D1) (Lemmas 2.3 and 2.5).
*(D2) fails.* Let Z = A_2/(same fibre). By Proposition 5.2 (4), Z is a sort, and G acts on Z ≅ binom(Q, 2) through ρ. Let x, y_1, y_2 ∈ Z be the fibres of (2, 3), (1, 2) and (3, 4). The group G_{y_1} = ρ^(-1)(Aut(Q/{1, 2})) moves 3, hence moves x. So y_1 ∈ P_x, and in the same way y_2 ∈ P_x. But for Y = {y_1, y_2}, the pointwise stabiliser G_Y = ρ^(-1)(Aut(Q/{1, 2, 3, 4})) fixes x. And G does not fix x. So (D2) fails.
*W = W^eq nevertheless.* The set binom(Q, 2) is one orbit of Aut(Q, <). Let W ⊆ Lin_F A_2 be equivariant and non-zero. By Proposition 5.2 (5), W ⊇ ker q, so W = q^(-1)(W_1) with W_1 = q(W). By Proposition 5.2 (6), W = W^eq if and only if W_1 = W_1^eq. Ord has no algebraicity and least supports ([BKL], Corollary 9.5; `eg:least-supports` (1)), so W_1^eq = Ŵ_1 by Proposition 1.8 (3). Finally Ŵ_1 = W_1 by [YBK], Theorem 8.14, for Ord and d = 2 (`rmk:conj-known`; the set binom(Q, 2) is one orbit, which is the case that the proof in [YBK], Appendix F, treats) — CITED. So W = W^eq.

So (D2) is not necessary for W = W^eq. In A_2, the failure of (D2) is binary definability in the sort binom(Q, 2): this is the phenomenon of 2-tuples of Ord, and the note handles it with switches that move one entry at a time.

---

## 6. Open questions and remarks for the note

### 6.1 Open questions

1. **The question for d = 1 under the Ramsey property and no algebraicity.** OPEN. By Corollary 5.3 it is equivalent to the imaginary question for all d and all Ramsey structures (also with algebraicity). A first test case beyond (D2) is (Q^2, E, <_ℓ) at level d = 2, or its blow-up at level 2. There the sorts are orbits of mixed tuples of points and classes (for example a point together with the class of another point). This suggests a two-sorted version of the theory of the note, in which a point defines its class.
2. **Can (D1) be dropped from Theorem 3.3?** OPEN. The structure (Q, E, <) with n = 2 fails (D1) and satisfies the conclusion. Without (D1), a sort X can have non-trivial G-automorphisms; then the vectors of E^eq_X are invariant under the permutation of J_1(X) that these automorphisms induce, and Lemma 3.10 would need a version of twin pairs for orbits of Aut_G(X).
3. **A version of Theorem 3.3 for all d.** OPEN. For d ≥ 2 the sorts are quotients of orbits of tuples, and an element of a sort can be definable from two elements of other sorts in the way that a 2-tuple is definable from its entries. Example 5.5 shows that this is unavoidable for Ramsey structures. A theory for all d needs twin moves that move one "coordinate" of an imaginary at a time, as switches do for real tuples.

**Remark 6.1 (consistency with the note).** Suppose that A has no algebraicity and least supports up to length 1. Then every G-invariant equivalence relation on an orbit of points is equality or the full relation (`cor:degree-one`), so the point-imaginaries are the points and the elements of the sorts with one element. (D1) holds by no algebraicity, and (D2) says: if a finite set of points defines a point a, then a is one of them; this is no algebraicity again. So Theorem 3.3 gives W = W^eq = Ŵ for d = 1 (Proposition 1.8 (3)), in agreement with `cor:degree-one`.

### 6.2 Remarks for the note (suggestions only; I did not edit `experiment.tex`)

1. After `eg:counterexample`: with local coefficients over all imaginary orbits (Definition 1.4), the counterexample disappears for n = ω and for n = 2, but not for 3 ≤ n < ω (Proposition 4.4). For finite n ≥ 3 the subspace "all class sums are equal" is a counterexample for every field.
2. The convexly ordered equivalence relation (Q^2, E, <_ℓ) is a Ramsey structure with no algebraicity and without least supports up to length 1 ([KPT], Theorem 6.6 and Corollary 6.8). For it, the subspace of `eg:counterexample` satisfies W ≠ Ŵ but W = W^eq (Proposition 4.7). So `conj:ramsey` needs least supports even with the Ramsey property (this also follows from `cor:degree-one`), and imaginaries repair d = 1 for this structure.
3. An imaginary analogue of `thm:criterion` must put the main step on the sorts, not only on real orbits (Remark 3.13).
4. For d = 1, the Ramsey property enters only through acl^eq = dcl^eq, i.e., (D1) (Remark 3.12 (a)).

---

## 7. Computations

The program `experiments/local-coefficients/examples/imaginaries_d1.rs` tests Propositions 4.4 and 4.7 on finite instances, in the framework of `experiments/local-coefficients/README.md`. For an instance (one generator g, a finite structure S of the age, d = 1) it computes Ŵ ∩ V_S (method A of the README), then W^eq ∩ V_S by adding the conditions at the classes (Proposition 4.4 (1); for n = 2 the pair of class sums), and then bounds W ∩ V_S: from below by translates in random windows (method B), and from above by a complete search of method C (the criterion of Evans, which is exact for the Ramsey structure). Every vector found by method B, and the bound of method C, is checked to lie in W^eq ∩ V_S; this checks W ⊆ W^eq and the claim that the class conditions are functions of Ω_S. The program adds two theories: (Q, E, <) with at most n classes for finite n, and the convexly ordered equivalence relation; it checks on small structures that their ages are hereditary and have strong amalgamation, and the numbers of structures with k points (k ≤ 5) are the expected ones (2^(k−1), the Stirling sums 1, 2, 5, 14, 41, and the Bell numbers).

**Results. COMPUTED.** All generators up to a scalar factor (finite fields), with at most k points, and all structures S with at most s points:

| structure | field | (k, s) | instances | W^eq ∩ V_S < Ŵ ∩ V_S | W = W^eq | W ≠ W^eq proved | undecided | W ≠ Ŵ proved |
|---|---|---|---|---|---|---|---|---|
| (Q^2, E, <_ℓ), convex (Ramsey) | F_2 | (3, 5) | 217 | 26 | 217 | 0 | 0 | 26 |
| (Q^2, E, <_ℓ), convex (Ramsey) | F_3 | (3, 5) | 651 | 52 | 651 | 0 | 0 | 52 |
| (Q^2, E, <_ℓ), convex (Ramsey) | F_2 | (4, 4) | 225 | 33 | 225 | 0 | 0 | 33 |
| (Q^2, E, <_ℓ), convex (Ramsey) | F_3 | (4, 4) | 1275 | 77 | 1275 | 0 | 0 | 77 |
| (Q, E, <), n = ω | F_2 | (3, 5) | 600 | 70 | 599 | 0 | 1 | 70 |
| (Q, E, <), n = ω | F_3 | (3, 5) | 1875 | 140 | 1872 | 0 | 3 | 140 |
| (Q, E, <), n = ω | F_2 | (4, 4) | 529 | 95 | 529 | 0 | 0 | 95 |
| (Q, E, <), n = ω | F_3 | (4, 4) | 3335 | 209 | 3314 | 0 | 21 | 209 |
| (Q, E, <), n = 3 | F_2 | (3, 5) | 504 | 58 | 441 | 58 | 5 | 116 |
| (Q, E, <), n = 3 | F_3 | (3, 5) | 1575 | 116 | 1517 | 58 | 0 | 174 |
| (Q, E, <), n = 3 | F_2 | (4, 4) | 484 | 90 | 462 | 18 | 4 | 108 |
| (Q, E, <), n = 3 | F_3 | (4, 4) | 3014 | 198 | 2888 | 126 | 0 | 324 |
| (Q, E, <), n = 2 | F_2 | (3, 5) | 217 | 26 | 217 | 0 | 0 | 26 |
| (Q, E, <), n = 2 | F_3 | (3, 5) | 651 | 176 | 651 | 0 | 0 | 176 |
| (Q, E, <), n = 2 | F_2 | (4, 4) | 225 | 55 | 225 | 0 | 0 | 55 |
| (Q, E, <), n = 2 | F_3 | (4, 4) | 1275 | 406 | 1275 | 0 | 0 | 406 |

Commands: `cargo run --release --example imaginaries_d1 3 5` and `cargo run --release --example imaginaries_d1 4 4` (about 5 and 10 seconds). The seeds are fixed.

- For the Ramsey structure (Q^2, E, <_ℓ), every instance has W ∩ V_S = W^eq ∩ V_S, and many have W ∩ V_S ≠ Ŵ ∩ V_S. This agrees with Proposition 4.7.
- For n = 2 and n = ω, no instance has W ≠ W^eq. This agrees with Proposition 4.4 (2). For n = ω the structure is not Ramsey, so "W = W^eq" needs a certificate from windows; a few instances are undecided because the random windows found no certificate.
- For n = 3, the counterexamples are the instances of Proposition 4.4 (3). The first one is the generator a + b + c with three points in three classes (it generates W_T) and S with two points in two classes. The undecided instances for F_2 are those where S lies in one class: there x ∈ W_T^eq minus W_T for x ∈ S, but no linear function of Ω_S separates x from W_T over F_2 (the class sums of the two other classes can only enter symmetrically, and on W_T the function α s_{[x]} + β (s_C + s_{C'}) is (α + 2β) times the common class sum). The criterion of Evans is only a necessary condition for structures that are not Ramsey.
