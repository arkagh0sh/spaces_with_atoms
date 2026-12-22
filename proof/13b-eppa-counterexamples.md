# 13b. EPPA in place of Ramsey: the limits, by counterexamples

Status of this file: finished (first run). Nobody has checked it.

Status words: PROVED (complete argument in this file), CITED (exact place in a source; I say when I could not check it), COMPUTED (exact command and output in Section 9), FALSE (refuted, with the counterexample), OPEN.

**References.** The note is `experiment.tex`. [R] is `proof/04-refutation-nonfree.md`; [R-c2] and [R-c3] are its checks `proof/04-refutation-nonfree-check-2.md` and `-3.md`. [G] is `proof/02-gaps.md`; [G-cB] is `proof/02-gaps-check-B.md`. [LS] is `proof/09-least-supports.md`, judged in `proof/09-check-judgement.md`. Downloaded texts, all under `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/dl/`:

- [EHKN] D. M. Evans, J. Hubička, M. Konečný, J. Nešetřil, *EPPA for two-graphs and antipodal metric spaces*, Proc. Amer. Math. Soc. 148 (2020), 1901–1915; arXiv:1812.11157v2 (`ehkn/ehkn.txt`, new download). The fourth author is Nešetřil. Observation (O5) names "Li"; this is a mistake.
- [BHK] S. Brenner, J. Hubička, M. Konečný, *EPPA for reducts of the random graph*, arXiv:2610.39760v1 (`reducts-rg/rrg.txt`, new download).
- [EHN] arXiv:1705.02379 (`ehn/ehn.txt`); [KPT] Kechris, Pestov, Todorcevic (`kpt/kpt.txt`); [BKL] Bojańczyk, Klin, Lasota (`bkl/`); [BPT13] as cited in the note's `thm:kpt` (`bpt/`).

**Notation.** G = Aut(A) and G_X = Aut(A/X) for a finite set X. (H1) is "no algebraicity". (LS) is "least supports for every length" (`defn:least-supports`). (PR) says: for every finite X, the group G_X is primitive on each of its orbits of points. F is a field and p is a prime number. EPPA always refers to the age of a structure.

---

## 0. Claims

| no. | claim | status | place |
|---|---|---|---|
| C1 | (O1) is correct: if an infinite structure has a linear order among its relations, its age does not have EPPA. | PROVED | Remark 1.1 |
| C2 | For every finite abelian group Γ, the class of finite Γ-two-graphs has EPPA. For Γ = Z/2 this is the theorem of [EHKN]. | PROVED (proof of [EHKN], Section 3, with Z/2 replaced by Γ); also COMPUTED for small cases | Theorem 3.4, Section 9.1 |
| C3 | The generic Γ-two-graph T_Γ and its generic ordering T_Γ^< are homogeneous, have (H1) and have (LS). Any two distinct points of one G_X-orbit form a twin pair over X. | PROVED | Lemma 3.3, Proposition 3.5 |
| C4 | The age of T_Γ^< is not a Ramsey class (Γ ≠ 0). For Γ = Z/2 (that is, A_3) also [EHKN], Corollary 7.2. | PROVED; CITED (checked) | Proposition 3.6 |
| C5 | For Γ = Z/p, the group Aut(T_p^< / X) is extremely amenable for every non-empty finite X. | PROVED, with [KPT] Thm 4.8, [EHN] Thm 1.2 and the note's `thm:kpt` CITED | Proposition 3.8 |
| C6 | **Q1 in reading R1 fails in every characteristic p > 0.** T_p^< has an EPPA reduct with an independent generic order, (H1) and (LS), and W ≠ Ŵ for d = 2 and every field of characteristic p. For p = 2 this is A_3 ([R], Thm 7.3, re-derived). | PROVED | Theorem 4.1 |
| C7 | A_3 has (LS) for every length ([LS], Prop. 4.1, confirmed). | PROVED | Proposition 3.5 |
| C8 | A_3 in characteristic ≠ 2: W = Ŵ for d ≤ 2 ([G], Prop. 5.3, re-derived; nobody had checked it). | PROVED, with `cor:ramsey-main` for the random ordered graph CITED | Proposition 4.2 |
| C9 | **Location of the failure** for T_p^< (A_3 included): Steps 1–3 of `thm:ramsey-main` hold for every S; Step 4 holds for every non-empty S; Step 4 (`lem:fixed-classes`) fails for S = ∅ in characteristic p. So BLin_F(Q) = Cog_F(Q) for every non-empty S, and G acts trivially on BLin_F(Q)/Cog_F(Q) for S = ∅. | PROVED, using the lemmas of Chapter 4 of the note | Theorem 4.3 |
| C10 | Orbit-size lemma: a group of automorphisms of a finite Z/p-two-graph B that is transitive on the pairs of a set Y on which c is not trivial has all its orbits on B of size divisible by p. So EPPA-witnesses and their automorphism groups have size divisible by p. This is the form that the condition "orbit sizes prime to p" of (O3) takes here. | PROVED | Lemma 3.9, Section 4.4 |
| C11 | Characteristic 0, reading R1: for the generic ordering of any EPPA structure, every Q-valued invariant cocycle (any degree) is an invariant coboundary. So the cocycle mechanism of [R] gives no counterexample over Q. | PROVED | Theorem 5.1 |
| C12 | W = Ŵ for every EPPA reduct with a generic order, (H1), (LS), over Q (reading R1). | OPEN | Section 5 |
| C13 | **Q2 is false.** The generic ordering of an EPPA structure need not be Ramsey: A_3 (and every T_p^<). (Also (N, E) with 2 ≤ n < ω infinite classes, which fails (LS).) | PROVED; CITED [EHKN] Cor. 7.2 | Proposition 3.6, Section 8 |
| C14 | Reading R2: local closure defined by orbits of pairs (a ⊇ b); the sets E_Q are linear subspaces. | PROVED | Definition 6.1, Lemma 6.2 |
| C15 | (O6) is correct: the generic two-graph T (no order), characteristic 2, d = 2: W = ker φ ∩ ker ∂ is equivariant, Ŵ = ker ∂, and a triangle in R is in Ŵ \ W. T has (H1) and (LS). | PROVED | Theorem 6.3, Proposition 3.5 |
| C16 | For T in reading R2 the failure is the failure of the conclusion of `lem:fixed-classes` for X = ∅. | PROVED | Proposition 6.4 |
| C17 | **Reading R2 is false in every characteristic ≠ 2, for reasons unrelated to EPPA:** it fails for T_3 at d = 3 and for the random graph (EPPA, free amalgamation) at d = 4. The unsigned local coefficients do not see the orientation of "chiral" orbits. | PROVED; also COMPUTED (F_3, F_5, Q) | Propositions 6.5, 6.6 |
| C18 | In the tuple reading R2' (injective tuples, all injections ι), T_p fails at d = 2 over F_p. | PROVED | Proposition 6.8 |
| C19 | (H1) and (LS) imply that G_X has no proper open subgroup of finite index, for every finite X. So no structure with (H1) and (LS) has a continuous homomorphism from G_X onto Z/p. | PROVED | Lemma 2.3 |
| C20 | The reducts without order of A_1 (circular order), A_2 (local order S(2)) and A_4 (separation relation) do not have EPPA. | PROVED | Proposition 7.1 |
| C21 | Among the reducts of the random graph exactly the pure set, the random graph and the two-graph have EPPA. | CITED ([BHK], Thm 1.1, `rrg.txt` line 63; I checked the statement, not the proof) | Section 8 |
| C22 | Twin rules (`defn:twin-rule`) exist explicitly for T_Γ^< over every S, without extreme amenability. | PROVED | Lemma 3.7 |

---

## 1. Summary

**Q1, reading R1** (A has a linear order, its reduct A⁻ without the order has EPPA, the order is generic and independent). The answer is **no in every positive characteristic**. For every prime p, the generic ordering T_p^< of the generic Z/p-two-graph satisfies all hypotheses (EPPA of the reduct, (H1), (LS) for every length), and the conclusion of `cor:ramsey-main` fails for d = 2 over every field of characteristic p (Theorem 4.1). For p = 2 this is A_3. The proof of `thm:ramsey-main` breaks at exactly one place: Step 4 (`lem:fixed-classes`) for S = ∅ (Theorem 4.3). All other uses of extreme amenability survive, because the point stabilisers of T_p^< are extremely amenable (Proposition 3.8). In characteristic 0 the cocycle mechanism of [R] cannot work (Theorem 5.1); whether the conclusion holds over Q is OPEN.

**Q1, reading R2** (no order, Lin_F of d-sets, local coefficients from orbits of pairs a ⊇ b). (O6) is correct: the generic two-graph fails in characteristic 2 at d = 2 (Theorem 6.3). But reading R2 fails in every other characteristic already for the random graph (d = 4), which has EPPA and free amalgamation (Proposition 6.6). So R2 is not a good reading. In the tuple reading R2', T_p fails over F_p (Proposition 6.8).

**Q2.** **No.** The generic ordering of the generic two-graph is A_3, which is not Ramsey ([EHKN], Corollary 7.2; Proposition 3.6). The same holds for every T_p^<. [EHKN], Introduction, item (3) (`ehkn.txt`, line 69), says: in all cases known to the authors except finite groups, expanding a variant of an EPPA class by linear orders gives a Ramsey expansion, and two-graphs do not seem to follow this pattern.

**Remark 1.1 (O1). PROVED.** Let A be infinite, with a linear order < among its finitely many relations. Some two points a < b have the same 1-type, because there are finitely many 1-types. The map a ↦ b is an isomorphism between the substructures on {a} and {b}. An EPPA-witness B would contain a and b and have an automorphism g with g(a) = b. The automorphism g preserves the finite linear order of B, so g is the identity. This is a contradiction, since a ≠ b. ∎

---

## 2. General tools

### 2.1 Twin pairs, primitivity and least supports

In this section A is countable and homogeneous with finitely many relations; no linear order is needed. A pair (z, z') is a *twin pair over X* if z ∉ X, z' lies in the G_X-orbit of z, and for every finite D ⊇ X ∪ {z} there is π ∈ G that fixes every point of D \ {z}, has π(z) ≠ z, and has (z, π(z)) in the G_X-orbit of (z, z'). With a linear order this is the characterisation in `defn:twin-pair`.

**Lemma 2.1 (twin pairs and blocks; [LS], Lemma 1.7 (1)). PROVED.** Let R be an orbit of G_X, let (z, z') be a twin pair over X with z ∈ R, and let ~ be a G_X-invariant equivalence relation on R that is not equality. Then z ~ z'. So if every two distinct points of every G_X-orbit form a twin pair over X, then A has (PR).

*Proof.* Some c ≠ c' in R have c ~ c'. Some ρ ∈ G_X maps c to z, so y := ρ(c') satisfies y ≠ z and y ~ z. Let D = X ∪ {z, y}, and take π as in the definition. Then π ∈ G_X, and π(z) ~ π(y) = y ~ z. Choose σ ∈ G_X with σ(z, π(z)) = (z, z'). Then z = σ(z) ~ σ(π(z)) = z'. ∎

**Lemma 2.2 ([LS], Lemmas 1.2 and 1.3 (2); [BKL], Theorem 9.3). PROVED.** Let (ST) be the statement: for every subgroup H ≤ G and all finite sets C, D with G_C ≤ H and G_D ≤ H, we have G_(C∩D) ≤ H. Then (LS) holds if and only if (ST) holds. If A has (H1) and (PR), then A has (ST), and so (LS).

*Proof.* The proof passes between classes of equivalence relations and their stabilisers.

(ST) ⇒ (LS). Let ~ be an invariant equivalence relation on an orbit O of tuples, let K be a class, and let H = {π : π(K) = K}. A finite set T supports K if and only if G_T ≤ H. The entries X of a tuple in K support K (`rmk:supports` (2)). Let Y be the intersection of all subsets of X that support K. By (ST), Y supports K, and T ∩ X supports K for every finite T that supports K. So Y ⊆ T, and Y is the least support.

(LS) ⇒ (ST). Let c list the points of C, and let O be its orbit. Put π(c) ≈ π'(c) if π⁻¹π' ∈ H. This is well defined since G_C ≤ H, and it is an invariant equivalence relation (Step 1 of the proof of `lem:support`). For its class K of c, π ∈ H if and only if π(K) = K (Step 2 there). So T supports K if and only if G_T ≤ H. Hence C and D support K, the least support Y lies in C ∩ D, and G_(C∩D) ≤ G_Y ≤ H.

(H1) and (PR) ⇒ (ST), by induction on |C ∪ D|. If C ⊆ D or D ⊆ C, the claim is trivial. Otherwise take c ∈ C \ D, d ∈ D \ C, and E = (C ∪ D) \ {c, d}. Then G_(E∪{c}) ≤ G_C ≤ H and G_(E∪{d}) ≤ H. Let H' = H ∩ G_E and let R be the G_E-orbit of c. Put π(c) ~ π'(c) for π, π' ∈ G_E if π⁻¹π' ∈ H'. This is a well defined G_E-invariant equivalence relation on R, since G_(E∪{c}) ≤ H'. By (H1) some θ ∈ G_(E∪{d}) moves c; θ ∈ H', so c ~ θ(c) and ~ is not equality. By (PR), ~ = R × R, so G_E ≤ H' ≤ H. Now |C ∪ E| < |C ∪ D|, so by induction G_(C∩E) = G_(C\{c}) ≤ H. Also |(C \ {c}) ∪ D| < |C ∪ D|, so G_((C\{c})∩D) = G_(C∩D) ≤ H. ∎

### 2.2 No subgroups of finite index

**Lemma 2.3. PROVED.** Suppose that A has (H1) and (LS). Let X be finite and let H be an open subgroup of finite index of G_X. Then H = G_X.

*Proof.* The proof removes points from a support one at a time. H has finitely many conjugates in G_X, each open. So the normal core N of H in G_X is open and normal in G_X, and G_Y ≤ N for some finite Y ⊇ X. Suppose that Y ≠ X and take y ∈ Y \ X. By (H1) some π ∈ G_(Y\{y}) has π(y) ∉ Y. Then π ∈ G_X, so G_(π(Y)) = πG_Yπ⁻¹ ≤ πNπ⁻¹ = N. By Lemma 2.2, (ST) holds, so G_(Y ∩ π(Y)) = G_(Y\{y}) ≤ N. Repeat until G_X ≤ N. Hence N = G_X and H = G_X. ∎

So with (H1) and (LS), no G_X maps continuously onto Z/p. This excludes the mechanism of (O4) and of A_4 ([G], Proposition 5.4) for every structure with (LS).

### 2.3 The cocycle obstruction

In this section A has a linear order and (H1), and d = 2. For a vector v of Lin_F binom(A, 2) and a point x, r_x(v) is the sum of v(x, y) over y > x and c_x(v) is the sum of v(w, x) over w < x. D is the set of v with r_x(v) = c_x(v) for every x. For x < y < z, bd(x, y, z) = (y, z) − (x, z) + (x, y). A function T on increasing triples is a *cocycle* if T(y, z, w) − T(x, z, w) + T(x, y, w) − T(x, y, z) = 0 for all x < y < z < w; for e on increasing pairs, δe(x, y, z) = e(y, z) − e(x, z) + e(x, y).

**Lemma 2.4 (E_Q is a subspace; [R-c2], Lemma 7.1). PROVED.** For every W and Q, the set E_Q of `conj:local-coefficients` is a linear subspace.

*Proof.* For π ∈ G and (O, ι) ∈ I_d(Q), (πw)_(O,ι)(π b) = w_(O,ι)(b), since π maps the tuples a ∈ O with a∘ι = b onto the tuples a' ∈ O with a'∘ι = π b. Fix b_0 ∈ Q. For b ∈ Q choose π with π b = b_0; then w|_Q(b) = (πw)|_Q(b_0), and πw ∈ W. So E_Q is the image of the linear map w ↦ w|_Q(b_0) on W. ∎

**Theorem 2.5 (cocycle obstruction; [R], Theorem 2.5). PROVED.** Let T be an invariant cocycle with values in F that is not δe for any invariant e. For v ∈ D let φ_T(v) = Σ v(x, y) T(q, x, y), for any point q below all atoms of v. Then φ_T is a well defined invariant linear function on D, φ_T(bd(s)) = T(s), and W_T = {v ∈ D : φ_T(v) = 0} is an equivariant subspace with Ŵ_T = D ≠ W_T.

*Proof.* The proof has five steps. (H1) gives points below every finite set: a least point would be a finite G-orbit.
1. *Independence of q.* Let q' < q both lie below the atoms of v. The cocycle equation for q' < q < x < y gives T(q, x, y) − T(q', x, y) = T(q', q, x) − T(q', q, y). So the difference of the two sums is Σ_x T(q', q, x)(r_x(v) − c_x(v)) = 0. Linearity follows with one q for two vectors.
2. *Invariance and boundaries.* If q is below v, then π(q) is below π(v), and T is invariant; so φ_T(πv) = φ_T(v). D is equivariant, since π preserves <. For q < x, φ_T(bd(x, y, z)) = T(q, y, z) − T(q, x, z) + T(q, x, y) = T(x, y, z) by the cocycle equation. And bd(s) ∈ D.
3. *W_T ≠ D.* T ≠ 0 = δ0; for a triple s with T(s) ≠ 0, bd(s) ∈ D \ W_T.
4. *Ŵ_T ⊆ D.* For an orbit Q of points, the linear function "sum of the entries for ι(1) = 1 minus sum of the entries for ι(1) = 2" maps v|_Q(b) to r_b(v) − c_b(v). It vanishes on E_Q, since W_T ⊆ D. So it vanishes on v|_Q(b) for v ∈ Ŵ_T (E_Q is a subspace, Lemma 2.4).
5. *D ⊆ Ŵ_T.* Let u ∈ D \ W_T and suppose u ∉ Ŵ_T. Then u|_Q(b) ∉ E_Q for some m, Q, b. Take λ linear, zero on E_Q and not at u|_Q(b), and put ψ(v) = λ(v|_Q(b)). Then ψ is zero on W_T, ψ(u) ≠ 0, and since D = W_T + F u, ψ = κ φ_T on D with κ ≠ 0. If m = 0, then ψ(v) = Σ_O λ_O Σ_(a∈O) v(a); with e(a) = λ_O/κ for a in the orbit O of pairs, T(s) = ψ(bd(s))/κ = δe(s) for every triple s, and e is invariant. This is excluded. If m ∈ {1, 2}, ψ(v) depends only on the coefficients of pairs that contain b_1. So T(s) = 0 for every triple s without b_1. If s contains b_1, (H1) gives g fixing the other two points of s and moving b_1; then T(s) = T(g s) = 0. So T = 0 = δ0, excluded. Since every u ∈ D \ W_T lies in Ŵ_T, and W_T ⊆ Ŵ_T, we get D ⊆ Ŵ_T. ∎

---

## 3. Γ-two-graphs

### 3.1 Definitions and amalgamation

**Definition 3.1.** Let Γ be a finite abelian group, written additively. A *Γ-two-graph* on a set X is a function c from the injective triples of X to Γ that is *alternating* (c(x_σ(1), x_σ(2), x_σ(3)) = sgn(σ) c(x_1, x_2, x_3)) and a *cocycle*: c(y, z, w) − c(x, z, w) + c(x, y, w) − c(x, y, z) = 0 for distinct x, y, z, w. As a relational structure it has the ternary relations R_g = {(x, y, z) : c(x, y, z) = g} for g ∈ Γ \ {0}. A *gain graph* is a function e on the injective pairs with e(y, x) = −e(x, y). We write δe(x, y, z) = e(y, z) − e(x, z) + e(x, y) and δf(x, y) = f(y) − f(x) for f : X → Γ.

For Γ = Z/2, alternating means symmetric, and the cocycle equation says that every 4-set contains an even number of triples with c = 1. So Z/2-two-graphs are the two-graphs of [R], Section 7. For Γ = Z/3, a triple with c ≠ 0 carries a cyclic orientation; for example 2[C] − 1 is a Z/3-two-graph for every circular order C ([R], Lemma 4.2).

**Lemma 3.2. PROVED.** (1) δe is a Γ-two-graph. (2) If p ∈ X, then c = δe_p, where e_p(y, z) = c(p, y, z) for y, z ≠ p and e_p(p, y) = 0. (3) If X ≠ ∅ and δe = δe', then e − e' = δf for some f.

*Proof.* (1) Direct computation: exchanging two arguments changes the sign, and in the alternating sum over a 4-tuple each value of e occurs twice with opposite signs. (2) For y, z, w ≠ p the cocycle equation on (p, y, z, w) gives c(y, z, w) = e_p(z, w) − e_p(y, w) + e_p(y, z). For the triple (p, z, w): δe_p(p, z, w) = e_p(z, w) = c(p, z, w). Alternation gives the other orders. (3) h = e − e' satisfies δh = 0. Fix x_0 and let f(y) = h(x_0, y), f(x_0) = 0. The equation δh(x_0, y, z) = 0 gives h(y, z) = f(z) − f(y). ∎

**Lemma 3.3 (amalgamation). PROVED.** The class K_Γ of finite Γ-two-graphs and the class K_Γ^< of finite Γ-two-graphs with a linear order are closed under isomorphism and substructures and have strong amalgamation. So there are countable homogeneous structures T_Γ and T_Γ^< with these ages ([R], Lemma 3.2 (a), the theorem of Fraïssé, CITED there), and both have (H1) ([R], Lemma 3.2 (c), PROVED there). The reduct of T_Γ^< without < is isomorphic to T_Γ. For Γ = Z/2, T_Γ^< is A_3 and T_Γ is the generic two-graph T.

*Proof.* Let c_1 on X_1 and c_2 on X_2 agree on X_0 = X_1 ∩ X_2. By Lemma 3.2 (2), c_i = δe_i (any e_i if X_i = ∅). If X_0 ≠ ∅, then δ(e_1 − e_2) = 0 on X_0, so e_1 − e_2 = δf on X_0 (Lemma 3.2 (3)); extend f by 0 to X_2 and replace e_2 by e_2 + δf. Now e_1 = e_2 on the pairs of X_0. Let e be e_1 on pairs in X_1, e_2 on pairs in X_2, and 0 on the other pairs. Then δe restricts to c_1 and c_2, and no points are identified. For the orders use [R], Lemma 3.1. The reduct of T_Γ^< has the extension property for K_Γ: a one-point extension of a finite substructure, with any order extending the given one, is in K_Γ^< and is realised over the substructure. So it is homogeneous with age K_Γ, hence isomorphic to T_Γ. ∎

### 3.2 EPPA

**Theorem 3.4. PROVED.** For every finite abelian group Γ, the class K_Γ has EPPA. (For Γ = Z/2: [EHKN], Theorem 1.1, `ehkn.txt` line 37; I checked its proof, Sections 3 and 4, lines 186–344.)

*Proof.* The proof is the construction of [EHKN], Section 3, with Z/2 replaced by Γ. We use covers: a lift of c to a structure where partial isomorphisms preserve a Γ-valued "level".

*Covers.* A *Γ-cover* is a finite set Y with a free action of Γ (the orbits are the *fibres*) and a function λ on the pairs (u, v) of points in different fibres, with values in Γ, such that λ(v, u) = −λ(u, v), λ(u + h, v) = λ(u, v) − h and λ(u, v + h) = λ(u, v) + h. Its *base* is the set of fibres with c_Y(F_1, F_2, F_3) = −(λ(u_1, u_2) + λ(u_2, u_3) + λ(u_3, u_1)) for u_i ∈ F_i. This does not depend on the u_i, and c_Y = δe_s for the gain graph e_s(F, F') = −λ(s(F), s(F')) of any section s; so c_Y is a Γ-two-graph. An isomorphism of covers is a bijection that commutes with the action and preserves λ; it induces an isomorphism of the bases. For a gain graph e on X, the cover X × Γ has λ((x, g), (y, h)) = h − g − e(x, y), and its base is (X, δe).

*Lift.* Let φ : U → V be a partial isomorphism of (X, δe). Then h(x, y) = e(φx, φy) − e(x, y) satisfies δh = 0 on U, so h = δf (Lemma 3.2 (3); trivial if |U| ≤ 1). The map φ'(x, g) = (φx, g + f(x)) is a partial isomorphism of the cover X × Γ between unions of fibres: λ(φ'(x, g), φ'(y, h)) = h − g − e(x, y) + (f(y) − f(x) − h(x, y)) = λ((x, g), (y, h)).

*The structure B.* Let Y be a Γ-cover with fibres M = {E_1, ..., E_n}. The points of B are the pairs (E, χ) with E ∈ M and χ : M → Γ. Let (E, χ) + h = (E, χ + h) (add the constant h), and λ_B((E, χ), (E', χ')) = χ'(E) − χ(E') for points in different fibres. The three rules of a cover hold by direct computation, so B is a Γ-cover.

*Generic copy.* Choose y_i ∈ E_i, and let χ_i(E_j) = 0 for j ≥ i and χ_i(E_j) = λ(y_j, y_i) for j < i. Put ψ(y_i + h) = (E_i, χ_i + h). For i < j, λ_B(ψ y_i, ψ y_j) = χ_j(E_i) − χ_i(E_j) = λ(y_i, y_j) − 0; for i > j, it is 0 − λ(y_j, y_i) = λ(y_i, y_j). With the action, ψ is an embedding of covers, and different i give fibres with different first coordinates.

*Extension.* Let φ be a partial isomorphism of the cover ψ(Y) ⊆ B between unions of fibres. It induces a partial injection of M; extend it to a permutation φ̂ of M. For E in the domain, the domain contains exactly one fibre with first coordinate E. For such E and every F ∈ M let τ(E, F) = χ''(φ̂F) − χ(F), where (E, χ) is in the domain and φ(E, χ) = (φ̂E, χ''). This does not depend on the point of the fibre, since φ commutes with the action. For E ≠ F both in the domain, φ preserves λ_B: η''(φ̂E) − χ''(φ̂F) = η(E) − χ(F) for the corresponding points; so τ(F, E) = τ(E, F). Extend τ to a symmetric function on M × M, with τ = 0 on pairs outside the domain. Define θ(E, χ) = (φ̂E, χ^θ) with χ^θ(φ̂F) = χ(F) + τ(E, F). Then: θ extends φ (by the definition of τ); θ commutes with the action; θ is a bijection (the inverse subtracts τ); and λ_B(θ(E, χ), θ(F, η)) = η(E) + τ(F, E) − χ(F) − τ(E, F) = λ_B((E, χ), (F, η)), by the symmetry of τ. So θ is an automorphism of B.

*Conclusion.* Let (X, c) be finite and non-empty, c = δe (Lemma 3.2 (2)), Y = X × Γ, and B, ψ as above. ψ induces an embedding of (X, c) into the base of B. A partial isomorphism of (X, c) lifts to φ' on Y, moves by ψ to B, extends to θ ∈ Aut(B), and θ induces an automorphism of the base of B that extends it. The base of B is a finite Γ-two-graph. ∎

The program `eppa13b_zp_eppa` checks every step of this proof for Γ = Z/p, p ∈ {2, 3, 5}, on random gain graphs with 3 to 6 points and all their partial isomorphisms (Section 9.1, COMPUTED). [BHK], Section 3, proves coherent EPPA for Z/2 by a variant of the same method (CITED; I read the statement and the outline, not the details).

### 3.3 Least supports, Ramsey property, twin rules

**Proposition 3.5. PROVED.** Let A be T_Γ or T_Γ^<. For every finite X, any two distinct points z, z' of one G_X-orbit form a twin pair over X. So A has (PR) and, with (H1), (LS) for every length. In particular A_3 and T have (LS).

*Proof.* The proof places a copy of z next to z. For x, x' ∈ X the cocycle equation on (x, x', z, z') and c(x, x', z) = c(x, x', z') give c(x, z, z') = c(x', z, z'). Let t be this value (t = 0 if X = ∅). Let D ⊇ X ∪ {z} be finite and q a new point. Define c on D ∪ {q} by the values of A on D, c(a, b, q) = c(a, b, z) and c(a, z, q) = t for a, b ∈ D \ {z}, extended alternatingly. For T_Γ^<, put q directly above z if z < z' and directly below z otherwise. The cocycle equation holds on 4-sets without q (they lie in D), on 4-sets with q and without z (copies of 4-sets of D), and on (a, b, z, q): t − t + c(a, b, z) − c(a, b, z) = 0. So the structure is in the age, and by the extension property some q' ∉ D realises it over D. The map that fixes D \ {z} and sends z to q' is an isomorphism, so it extends to π ∈ G; π fixes D \ {z} and π(z) = q' ≠ z. The map that fixes X ∪ {z} and sends q' to z' is an isomorphism (c(x, x', q') = c(x, x', z) = c(x, x', z'), c(x, z, q') = t = c(x, z, z'), and the order agrees), so it extends to ρ ∈ G_X with ρ(z, q') = (z, z'). Lemmas 2.1 and 2.2 give (PR) and (LS). ∎

This confirms [LS], Proposition 4.1, for A_3, and extends it to every length, every Γ, and the structures without order.

**Proposition 3.6 (not Ramsey). PROVED.** If Γ ≠ 0, the age of T_Γ^< is not a Ramsey class (`defn:ramsey-class`).

*Proof.* Let B be a 2-point substructure and D a 4-point substructure d_0 < d_1 < d_2 < d_3 with c(d_0, d_1, d_2) = 0 and c(d_0, d_1, d_3) = g ≠ 0 (it exists: take e with e(d_1, d_3) = g and e = 0 otherwise). Let C be finite and c|_C = δe (Lemma 3.2 (2)). Colour each pair a < b of C by e(a, b) (|Γ| colours). If all pairs of a copy D' of D had colour h, then c = δe = h − h + h = h on all increasing triples of D', which contradicts c(d'_0, d'_1, d'_2) ≠ c(d'_0, d'_1, d'_3). ∎

For Γ = Z/2 this is [EHKN], Corollary 7.2 ("The class T⃗ is not Ramsey for colouring pairs of vertices"; `ehkn.txt`, line 546), and [G], Corollary 5.2 (d) with (a) (checked in [G-cB], Section 5.5). [EHKN], Section 7, also says that every Ramsey expansion of two-graphs must fix a graph of the switching class.

**Lemma 3.7 (explicit twin rules). PROVED.** Let A = T_Γ^<, S finite, z ∉ S, and σ ∈ Γ. For finite D ⊇ S ∪ {z}, let τ(D) be the set of y ∉ D with: c(y, a, b) = c(z, a, b) for a, b ∈ D \ {z}; c(y, z, a) = σ for a ∈ D \ {z}; z < y, and no point of D lies between z and y. Then τ is a twin rule for z over S. (Without the order condition, the same holds for T_Γ.)

*Proof.* The one-point extension of D by y is in the age (the cocycle equation on (y, z, a, b) reads c(z, a, b) − c(z, a, b) + σ − σ = 0). (t1): all such y have the same type over D, and they exist by the extension property. (t2): the map that fixes D \ {z} and sends z to y preserves c and <. (t3): a larger D gives more conditions. (t4): every element of G_(S∪{z}) preserves the conditions. ∎

So for these structures `lem:twin-rule-exists` (which needs extreme amenability) is not needed in Step 2.

**Proposition 3.8. PROVED** (with CITED results named in the proof). Let p be prime, A = T_p^< := T_(Z/p)^<, and X a non-empty finite set. Then G_X is extremely amenable.

*Proof.* The proof shows that A with a point named is a Ramsey structure.
1. Let z ∈ X. G_X is an open subgroup of G_(z), and an open subgroup of an extremely amenable group is extremely amenable ([BPT13], Lemma 13, as used in the proof of the note's `thm:kpt`). So it is enough to treat G_(z).
2. Let e_z(x, y) = c(z, x, y) and U = {x : x < z}. By Lemma 3.2 (2), c = δe_z, where e_z(z, ·) = 0. So every element of G_(z) restricts to an automorphism of A' = (A \ {z}; e_z, <, U), and every automorphism of A' extends, by z ↦ z, to an element of G_(z): it preserves c = δe_z and the position of z in the order. So G_(z) ≅ Aut(A') as topological groups. Here e_z is a Z/p-gain graph, given by the binary relations E_g, g ≠ 0.
3. Let K_cut be the class of finite ordered Z/p-gain graphs with a down-closed unary predicate U. A' has the extension property for K_cut: for a one-point extension of A'|_Y, the gain graph e'' with e''(z, ·) = 0 gives a Z/p-two-graph δe'' on Y ∪ {z, ∗} that extends A|_(Y∪{z}), with z placed between U and its complement; realise it over Y ∪ {z} in A. So A' is homogeneous with age K_cut.
4. The finite Z/p-gain graphs form a free amalgamation class (the free amalgam sets e = 0 across). By [EHN], Theorem 1.2 (`ehn.txt`, line 156; for p = 2 also [KPT], Theorem 6.2, line 1286), the class of all their orderings is a Ramsey class. Let B be its limit. By the note's `thm:kpt`, Aut(B/{w}) is extremely amenable for a point w. The structure B'' = (B \ {w}; e, <, U_w, (N_g)_g), with U_w = {x < w} and N_g = {x : e(w, x) = g}, is homogeneous (B is binary), and Aut(B'') ≅ Aut(B/{w}). By [KPT], Theorem 4.8, its age is a Ramsey class. This age consists of all finite ordered gain graphs with a down-closed U and an arbitrary partition (N_g).
5. Forget the partition: let B_0 ⊆ D_0 be in K_cut, and k ≥ 1. Expand B_0, D_0 by N_0 = all points. A finite C'' in the age of B'' that is Ramsey for these expansions gives, after forgetting N, a C ∈ K_cut that is Ramsey for B_0, D_0: a monochromatic copy of the expanded D_0 lies in N_0, so its copies of B_0 are copies of the expanded B_0. So K_cut is a Ramsey class.
6. By [KPT], Theorem 4.8 (as in the proof of `thm:kpt`), Aut(A') is extremely amenable. ∎

**Lemma 3.9 (orbit sizes). PROVED.** Let B be a finite Z/p-two-graph, Y ⊆ B, and H ≤ Aut(B) such that any two injective pairs of points of Y lie in one H-orbit (for p = 2: any two 2-subsets of Y). Suppose that some H-orbit O ⊆ B has |O| prime to p. Then c is constant on the triples of Y if p = 2, and c = 0 on Y if p is odd.

*Proof.* The proof averages the cone over the orbit O. Let ε(x, y) = Σ_(q ∈ O \ {x, y}) c(q, x, y). It is a gain graph, and it is H-invariant, since H preserves O and c. For distinct x, y, z, the cocycle equation on (q, x, y, z) gives c(q, y, z) − c(q, x, z) + c(q, x, y) = c(x, y, z) for q ∉ {x, y, z}. The terms with q ∈ {x, y, z} ∩ O contribute c(x, y, z), −c(y, x, z) = c(x, y, z) and c(z, x, y) = c(x, y, z). So δε = |O| c on B. On Y, ε is constant on injective pairs, with value κ. If p is odd, (x, y) and (y, x) lie in one H-orbit, so κ = −κ and κ = 0; hence |O| c = 0 on Y and c = 0 on Y. If p = 2, then c = δε / |O| = κ on the triples of Y. ∎

**Corollary 3.10. PROVED.** Let Y be a finite Z/p-two-graph on which c is not constant (p = 2), or not zero (p odd). Let B be an EPPA-witness for Y. Then every Aut(B)-orbit on B has size divisible by p; so p divides |B| and |Aut(B)|.

*Proof.* All injective pairs of Y are isomorphic substructures, so EPPA makes Aut(B) transitive on them. Apply Lemma 3.9 to every orbit. The orbits partition B, and orbit sizes divide |Aut(B)|. ∎

---

## 4. Reading R1: A_3 and T_p^<

### 4.1 The counterexample in every positive characteristic

**Theorem 4.1. PROVED.** Let p be prime, F a field of characteristic p, and A = T_p^<. Then A is homogeneous with finitely many relations, one of them a linear order; A has (H1) and (LS); the age of its reduct T_p has EPPA; and the age of A is not a Ramsey class. For d = 2, the subspace W_T of Theorem 2.5 with T(x, y, z) = c(x, y, z) ∈ Z/p ⊆ F satisfies W_T ≠ Ŵ_T. So the conclusion of `cor:ramsey-main` fails for A, d = 2 and F.

*Proof.* The structural claims are Lemma 3.3, Proposition 3.5, Theorem 3.4 and Proposition 3.6. T is invariant, and it is a cocycle by Definition 3.1. All increasing pairs form one orbit (a 2-point substructure carries only the order), so an invariant e is constant, and δe is constant. T takes the values 0 and 1. So Theorem 2.5 applies. ∎

For p = 2 this is [R], Theorem 7.3. The witness is bd(x, y, z) for a triple in R. By [R], Section 9.6 and my rerun (Section 9.3), dim H² of A_3 is 1, 0, 0, 0 over F_2, F_3, F_5, Q; for T_3^< and T_5^< it is 1 exactly over F_3 and F_5 (Section 9.1).

**Comparison with [R], Section 7, and its checks.** My proof agrees with [R] and with [R-c3]. It adds: the case X_0 = ∅ of the amalgamation (Lemma 3.3), which [R-c3] noted as missing; the existence of the point w in [R], Lemma 7.2, is replaced by the stronger Proposition 3.5 (twin pairs, every length); Lemma 2.4 (E_Q is a subspace), which [R-c2] noted as unproved in [R]. The rerun of `refute_nonfree_cocycle boundaries two-graph` and `cohomology` agrees line by line with [R], Section 9.4 and 9.6 (Section 9.3).

### 4.2 A_3 in characteristic ≠ 2

**Proposition 4.2 ([G], Proposition 5.3). PROVED, with the note's `cor:ramsey-main` for the random ordered graph CITED.** Let char F ≠ 2. Then W = Ŵ for every equivariant W ⊆ Lin_F binom(A_3, d), d ≤ 2.

*Proof.* The proof views A_3 as a reduct of the random ordered graph B_3.
1. *Reduct.* Let B_3 = (A; e, <) be the random ordered graph and R_e the two-graph of e (triples with an odd number of edges). (A; R_e, <) has the extension property for K_(Z/2)^<: for a one-point extension (Y ∪ {∗}, R', <'), fix y_0 ∈ Y, set e'(∗, y_0) = 0 and e'(∗, y) = R'(∗, y_0, y) + e(y_0, y); then R_(e') = R' on the new triples (the 4-set condition on {∗, y_0, y, y'}); realise e' in B_3. So (A; R_e, <) ≅ A_3, and Aut(B_3) ≤ Aut(A_3).
2. *Criterion.* By `thm:criterion` it is enough that BLin_F(Q) = Cog_F(Q) for the orbits of length 1 and 2. Length 1: `lem:degree-one` and (PR) (Proposition 3.5). Length 2: Q = binom(A_3, 2) is one orbit. W = Cog_F(Q) is Aut(B_3)-invariant. B_3 satisfies the hypotheses of `cor:ramsey-main` ([LS] judgement, Section 0.2, item 3: Ramsey by [KPT], Thms 6.2 and 4.8; (H1) and (LS) proved and checked). So W is its own local closure with respect to B_3.
3. *Cogs.* Let a < a' < b < b' with no triple in R. Then sq = (a, b) − (a, b') − (a', b) + (a', b') ∈ W. Indeed, for finite D ⊇ {a, b}, choose b_1'' ∉ D with the edges of a to D \ {a}, not adjacent to a, directly above a; then b_2'' ∉ D ∪ {b_1''} with the edges of b to (D \ {b}), adjacent to b_1'' iff a is adjacent to b, not adjacent to b, directly above b. The maps a ↦ b_1'' and b ↦ b_2'' (fixing the rest) are partial isomorphisms of B_3, so they give a switch of (a, b) over D in Aut(B_3) ≤ Aut(A_3). On {a, b_1'', b, b_2''} the edges are a b, a b_2'', b_1'' b, b_1'' b_2'' or none, so no triple is in R. All such quadruples form one A_3-orbit. By `lem:duo-orbit-one-pair`, sq is a cog.
4. *Local coefficients for B_3.* The edges among a, a', b, b' are the edges between a set U and its complement. U = {a}: at b the entries (r^e, c^e, r^n, c^n) are (0, 1, 0, −1). U = {b}: at a they are (1, 0, −1, 0). U = {a, b}: the sums over edges and non-edges are (s_e, s_n) = (−2, 2). Also sq has non-zero coefficients on an edge and on a non-edge.
5. *Conclusion.* For v ∈ BLin_F(Q) the B_3-local coefficient at a point is (r^e, c^e, −r^e, −c^e), in the span of the two vectors above; at () it is (s_e, −s_e), a multiple of (−2, 2) since 2 ≠ 0. So v is in the local closure of W with respect to B_3, that is, v ∈ W. ∎

The only change against [G] is step 3: [G] cites YBK for the duo; I give the switch.

### 4.3 Where the proof of `thm:ramsey-main` fails

**Theorem 4.3. PROVED, using the lemmas of Chapter 4 of the note.** Let A = T_p^< and F any field.
(a) For every non-empty finite S and every S-orbit Q of length m ≥ 1, BLin_F(Q) = Cog_F(Q).
(b) For S = ∅, every orbit Q of increasing m-tuples, every v ∈ BLin_F(Q) and every π ∈ G: π(v) − v ∈ Cog_F(Q).
(c) If char F = p and Q = binom(A, 2), then BLin_F(Q) ≠ Cog_F(Q).
So in the proof of `thm:ramsey-main`, Steps 1–3 hold for every S, and Step 4 holds for every non-empty S. Step 4 (`lem:fixed-classes`) fails for S = ∅ and characteristic p.

*Proof.* (a) Run the proof of `thm:ramsey-main` with "every non-empty finite set" in place of "every finite set". The induction uses only the sets S ∪ {z}, which are non-empty. Step 2 needs that G_(S∪{z}) is extremely amenable: Proposition 3.8. Step 3 needs (LS): Proposition 3.5. Step 4 needs that G_S is extremely amenable: Proposition 3.8, since S ≠ ∅.
(b) For S = ∅, Steps 1–3 use only G_({z}) (extremely amenable), (a) for {z}, and (LS). They give K = G for every v ∈ BLin_F(Q).
(c) *A balanced vector with φ_T ≠ 0.* Choose a < a' < b < b' with c(a, a', b) = 0, c(a, a', b') = 1, c(a, b, b') = 1, c(a', b, b') = 0; the cocycle equation reads 0 − 1 + 1 − 0 = 0, so these points exist. The square u = (a, b) − (a, b') − (a', b) + (a', b') = bd(a, a', b') − bd(a, a', b) is balanced, and φ_T(u) = 1 − 0 = 1 (Theorem 2.5).
*φ_T vanishes on cogs.* Let Δ be a duo orbit of Q and (s, t) ∈ Δ, s = (s_1, s_2). Choose a point q < s_1 and D = {q, s_1, s_2}. By `defn:duo-orbit` there is a switch t'' = (t_1'', t_2'') of s over D, with maps π_1, π_2, such that (s, t'') ∈ Δ. The map π_1 fixes q, s_2 and t_2'' and sends s_1 to t_1''; π_2 fixes q, s_1 and t_1'' and sends s_2 to t_2''. Both preserve <, so q lies below t_1'' and t_2''. Hence T(q, t_1'', s_2) = T(q, s_1, t_2'') = T(q, t_1'', t_2'') = T(q, s_1, s_2), and φ_T(cog(s, t'')) = T(q, s_1, s_2) − T(q, t_1'', s_2) − T(q, s_1, t_2'') + T(q, t_1'', t_2'') = 0. Some g ∈ G maps (s, t'') to (s, t); by `lem:cogs` (3), cog(s, t) = g(cog(s, t'')), and φ_T is invariant on D. So φ_T(cog(s, t)) = 0, and φ_T vanishes on Cog_F(Q). Since φ_T(u) ≠ 0, u ∉ Cog_F(Q). ∎

By (b) and (c), BLin_F(Q)/Cog_F(Q) is a non-zero G-module on which G acts trivially. This is exactly the situation of `eg:fixed-classes-fails` for A_1: v = u satisfies the hypotheses of `lem:fixed-classes` for X = ∅ and U = Cog_F(Q), and v ∉ U. For A_3 the quotient has dimension exactly 1 (using `cor:ramsey-main` for B_3, as in Proposition 4.2): Cog_F(Q) is its own B_3-local closure; in characteristic 2 its set E for the empty tuple is 0, since s_e = φ_T on D ([R], Lemma 2.4 (c)) and φ_T vanishes on cogs; so Cog_F(Q) = BLin_F(Q) ∩ ker(φ_T).

### 4.4 Relation to (O3) and to the switching classes

1. *No compact subgroups in R1.* A compact subgroup of G has finite orbits; it preserves the linear order on each finite orbit, so it is trivial. The averaging of (O3) is not available for G in reading R1. The EPPA of the reduct does not act on the ordered structure.
2. *The obstruction lives in the switching class.* T_p is the set of Z/p-gain graphs modulo switching (Lemma 3.2). The cocycle c is the obstruction to a G-invariant choice of a gain graph. Naming one point z chooses the gain graph e_z, and A with z named is a Ramsey structure (Proposition 3.8). This is why only S = ∅ fails in Theorem 4.3.
3. *Orbit sizes.* The cone construction averaged over a finite set O kills the cocycle if |O| is invertible in F (Lemma 3.9; Theorem 5.1 for Q). For T_p, every group that is transitive on the pairs of a set with non-trivial c has all orbits of size divisible by p (Corollary 3.10). So the condition "orbit sizes prime to p" of (O3) fails for every compact subgroup that is transitive enough, and it fails exactly in characteristic p. In characteristic ≠ p the Z/p-valued cocycle has no F-valued image, and no obstruction of this kind exists.
4. *Not a quotient.* The group Z/p here is the coefficient group of a cocycle, not a quotient of G: by Lemma 2.3, G and every G_X have no non-trivial finite quotients with open kernel. (O4) uses a quotient G → Z/2, which needs a failure of (LS).

---

## 5. Characteristic 0 in reading R1

**Theorem 5.1. PROVED.** Let A⁻ be a countable homogeneous structure with finitely many relations whose age has EPPA. Let A be its generic ordering: the age of A is the class of all linear orderings of members of the age of A⁻, A is homogeneous, and A⁻ is the reduct of A. Let n ≥ 1, and let T be an invariant function on the increasing (n+1)-tuples of A with values in Q that is a cocycle (Σ_i (−1)^i T(x without x_i) = 0 on increasing (n+2)-tuples). Then T = δe for an invariant e on increasing n-tuples with values in Q.

*Proof.* The proof transfers T to A⁻ and averages a cone over large EPPA-witnesses.
1. *Transfer.* The A-type of an increasing tuple is its A⁻-type, and every A⁻-type of an injective tuple is realised by an increasing tuple (genericity). So invariant functions on increasing k-tuples of A are the same as functions on the set 𝒫_k of A⁻-types of injective k-tuples, and δ corresponds to the simplicial coboundary of functions on injective tuples. Let τ be T on 𝒫_(n+1). It satisfies the cocycle equation on every injective (n+2)-tuple of A⁻.
2. *Averaging.* Let Y_0 ⊆ A⁻ be finite and realise all types in 𝒫_n and 𝒫_(n+1). For N ≥ 1 take a finite Y_N ⊇ Y_0 with |Y_N| ≥ N and an EPPA-witness B_N ⊇ Y_N, embedded in A⁻ over Y_N. For an injective n-tuple x of B_N let ε_N(x) = |B_N|⁻¹ Σ_(q ∈ B_N \ x) τ(q, x). Every h ∈ Aut(B_N) preserves A⁻-types, so ε_N is Aut(B_N)-invariant. For an injective (n+1)-tuple y of B_N, the cocycle equation on (q, y) for q ∉ y gives δε_N(y) = τ(y) + r_N(y) with |r_N(y)| ≤ 2(n+1) max|τ| / |B_N|.
3. *Types.* By EPPA, two injective n-tuples of Y_N with the same A⁻-type lie in one Aut(B_N)-orbit. So ε_N defines a function ε^(N) on 𝒫_n, and δε^(N) = τ + O(1/N) on 𝒫_(n+1).
4. *Limit.* τ lies in the closure of the image of the linear map δ : R^(𝒫_n) → R^(𝒫_(n+1)). This image is closed, so τ = δε for a real ε. The system is linear with rational coefficients, so a rational ε exists. Transfer back by step 1. ∎

**Consequences.** (1) In reading R1 with an EPPA reduct, Theorem 2.5 gives no counterexample over a field of characteristic 0, and neither does any analogue for longer tuples. (2) The same proof works without the order, for invariant cocycles on injective tuples (reading R2'). (3) In characteristic p the proof works if the averaging sets can be chosen with size prime to p; for alternating τ the error term r_N vanishes exactly (δ of the unnormalised cone is |B_N| τ), but Corollary 3.10 forbids |B_N| prime to p for T_p.

**What remains OPEN (C12).** Whether W = Ŵ holds over Q for every structure of reading R1. In the proof of `thm:ramsey-main`, Step 4 needs that G_S is extremely amenable; in reading R1, G has no compact subgroups (Section 4.4), and I know no replacement. A counterexample over Q would need an obstruction that is not a cocycle with values in Q.

---

## 6. Reading R2

### 6.1 The local closure without an order

**Definition 6.1.** Let A be countable and homogeneous with finitely many relations, d ≥ 0, and binom(A, d) the set of d-element subsets. For v ∈ Lin_F binom(A, d), m ≤ d, and an orbit P of pairs (a, b) with a ∈ binom(A, d), b ∈ binom(A, m), b ⊆ a, let v_P(b) = Σ_(a : (a, b) ∈ P) v(a). For an orbit Q of m-sets, I_d(Q) is the set of these orbits P whose second components lie in Q, and v|_Q(b) = (v_P(b))_(P ∈ I_d(Q)). Then E_Q and Ŵ are defined as in `conj:local-coefficients`. With a linear order, the orbit P of (a, b) corresponds to the pair (O, ι) of the orbit of a and the positions of b in a, so this is `defn:local-coefficients`.

**Lemma 6.2. PROVED.** E_Q is a linear subspace, and W ⊆ Ŵ.

*Proof.* As in Lemma 2.4: (πw)_P(πb) = w_P(b), since P is an orbit. ∎

### 6.2 (O6): the generic two-graph in characteristic 2

Let T = (T; R) be the generic two-graph and F a field of characteristic 2. Let ∂ : Lin_F binom(T, 2) → Lin_F T, ∂{x, y} = x + y, and Z = ker ∂. For a point q and a vector v let Φ_q(v) = Σ v({x, y}) [R(q, x, y)] over the 2-sets {x, y} with q ∉ {x, y}.

**Theorem 6.3 ((O6) is correct). PROVED.** (1) Φ_q(v) does not depend on q for v ∈ Z; call it φ(v). (2) φ is linear and invariant, and φ(∂{x, y, z}) = [R(x, y, z)], where ∂{x, y, z} = {x, y} + {x, z} + {y, z}. (3) W = {v ∈ Z : φ(v) = 0} is an equivariant subspace, Ŵ = Z, and W ≠ Z: the vector ∂{x, y, z} for a triple in R is in Ŵ \ W.

*Proof.* (1) This is [R-c3], Lemma 6.7, without the order. Let q ≠ q', f(x) = [R(q, q', x)] for x ∉ {q, q'}, f(q) = f(q') = 0, and s_q(x, y) = [R(q, x, y)] if q ∉ {x, y} and 0 otherwise. Then s_q(x, y) + s_q'(x, y) = f(x) + f(y) for every 2-set: for x, y ∉ {q, q'} this is the 4-set condition on {q, q', x, y}; the other cases are direct. So Φ_q(v) + Φ_q'(v) = Σ_x f(x) (∂v)(x) = 0.
(2) Linearity is clear. For π ∈ G, Φ_(πq)(πv) = Φ_q(v). Take q = x: only {y, z} contributes, with [R(x, y, z)].
(3) W is the kernel of an invariant linear function on the equivariant subspace Z. G is transitive on points and on 2-sets, and every 2-set has an automorphism that exchanges its points; so each of the sets of pairs ({x, y}, {x}) and ({x, y}, ∅) is one orbit. The local coefficients are v({x, y}), (∂v)(x) and Σ v. A triple outside R gives ∂{x, y, z} ∈ W with coefficient sum 3 = 1; so E for 2-sets and E for ∅ are F. E for points is 0, since W ⊆ Z. Hence Ŵ = Z. A triple in R gives ∂{x, y, z} ∈ Z with φ = 1. ∎

By Proposition 3.5, T has (H1) and (LS) for every length; by [EHKN], Theorem 1.1, its age has EPPA. So in reading R2, "EPPA, (H1), (LS)" does not give W = Ŵ in characteristic 2.

**Proposition 6.4 (location for T). PROVED.** Let Q be the orbit of 2-sets and U = {v ∈ Z : Σ v = 0, φ(v) = 0}, the balanced vectors of Q (all lower local coefficients vanish) in the kernel of φ. Let v = {a, b} + {b, c} + {c, d} + {d, a} with [R(a, b, c)] + [R(a, c, d)] = 1. Then Σ v = 0, π(v) − v ∈ U for every π ∈ G, and v ∉ U. So the conclusion of `lem:fixed-classes` fails for X = ∅.

*Proof.* v = ∂{a, b, c} + ∂{a, c, d}, so v ∈ Z and φ(v) = 1; Σ v = 4 = 0. U is equivariant and φ is invariant, so φ(πv − v) = 0 and πv − v ∈ U. Such points exist: choose [R(a, b, d)] + [R(b, c, d)] = 1 for the 4-set condition. ∎

For T, naming a point z gives the random graph e_z (as in Proposition 3.8, step 2), and Aut(random graph) is not extremely amenable (it exchanges two points, so it fixes no linear order; compare `eg:extremely-amenable`). So in reading R2 the Ramsey-based steps are not available for any S. Twin rules exist by Lemma 3.7. Whether a version of Steps 1–3 holds needs an R2-version of Chapter 3, which does not exist.

### 6.3 Reading R2 fails for chiral orbits in characteristic ≠ 2

Call an orbit O of d-sets *chiral* if the setwise stabiliser of each a ∈ O acts on a by even permutations only. Then each a ∈ O has a *canonical orientation* (an ordering up to even permutations), and the oriented boundary bd(a) = Σ_i (−1)^i (a_0, ..., a_(i−1), a_(i+1), ..., a_(d−1)), with values in the alternating (d−1)-chains, is an equivariant linear map on Lin_F O. So W = ker(bd) ⊆ Lin_F O is an equivariant subspace. The unsigned local coefficients of reading R2 do not see this map.

**Proposition 6.5 (T_3, d = 3). PROVED.** Let A = T_3, char F ≠ 2, O the orbit of 3-sets with c ≠ 0 (chiral: the stabiliser acts by rotations), and W = ker(bd) ⊆ Lin_F O. Let a, a' ∈ O be disjoint. Then a − a' ∈ Ŵ \ W.

*Proof.* There are x, y, z, u with c = 1 on the ordered triples (y, z, u), (x, z, u), (x, y, u), (x, y, z) (the cocycle equation reads 1 − 1 + 1 − 1 = 0). Then w = {y, z, u} − {x, z, u} + {x, y, u} − {x, y, z} ∈ W, since bd(w) = bd(bd(x, y, z, u)) = 0. Orbits: all 2-sets form one orbit, all points one orbit, and for a set a ∈ O all 2-subsets (all points) are in one orbit of pairs, by rotation. The unsigned sum of w at {x, z} is −2, and at x it is −1. So E for 2-sets and E for points contain (1, 0) (the second entry belongs to the 3-sets with c = 0). E_O = F. The vector a − a' has local coefficients (±1, 0) at its 2-sets and points, 0 elsewhere, and coefficient sum 0. So a − a' ∈ Ŵ. But bd(a − a') = bd(a) − bd(a') ≠ 0, since the supports are disjoint. ∎

**Proposition 6.6 (the random graph, d = 4). PROVED; also COMPUTED.** Let A be the random graph (EPPA by Hrushovski, [EHKN] reference [Hru92]; (H1) by strong amalgamation; (LS) by the proof of Proposition 3.5, with the copy q of z adjacent to the neighbours of z in D \ {z}, and adjacent to z if and only if z' is adjacent to z), char F ≠ 2, O the orbit of 4-sets that induce a path P_4 (chiral: the only non-trivial automorphism of P_4 is the reversal (a_1 a_4)(a_2 a_3), which is even), and W = ker(bd) ⊆ Lin_F O, with the canonical orientation along the path. Then W ≠ Ŵ.

*Proof.* The proof uses the 5-cycle for E and a slice at one point for the witness.
1. *An element of W.* In the 5-cycle C_5 = 1 2 3 4 5, every 4-subset induces P_4. The boundary of the simplex (1, 2, 3, 4, 5), written in canonical orientations, is w_0 = the sum of the five 4-subsets with coefficient +1 each (the signs of the five faces and of their reorientations multiply to +1). So w_0 ∈ W.
2. *Coordinates.* For a ∈ O with path order a_1 a_2 a_3 a_4, the orbits of pairs (a, b) are given by the positions of b up to reversal: points: ends, middles; edges: end edge, middle edge; non-edges: {a_1, a_3} ~ {a_2, a_4} ("distance 2"), {a_1, a_4} ("end pair"); 3-sets: P_3-faces, (K_2 + K_1)-faces; and ∅. The unsigned sums of w_0 are (2, 2) at each point, (2, 1) at each edge, (2, 1) at each non-edge, 2 at each 3-set face, and 5 at ∅. So E contains F(1, 1) for points, F(2, 1) for edges and for non-edges (in the coordinates of O; the other coordinates are 0 for W and for the vectors below), and F for the two orbits of 3-sets.
3. *The witness.* Take the graph on {0, 1, 2, 3, 4, 6, 8} with edges 01, 02, 04, 06, 13, 36, 26, 24, 18, 68 (8 has the neighbours of 3; it is not adjacent to 3). The sets A_1 = 2-0-1-3, A_2 = 4-0-1-3, A_3 = 4-0-6-3, A_4 = 1-3-6-2, A_5 = 4-2-6-3 induce paths (orders as written). Let u = −A_1 + 2A_2 − A_3 − A_4 − A_5, let π ∈ G fix 0, 1, 2, 4, 6 and map 3 to 8, and v = u − π(u).
4. *v ∈ Ŵ.* For b ∌ 3, 8, the contributions of u and π(u) cancel. For b ∋ 8, v|(b) = −u|(π⁻¹ b). For b ∋ 3: at {3}, ends −1 + 2 − 1 − 1 = −1 and middles −1 (A_4): (−1, −1) ∈ F(1, 1). Edge {1, 3}: end edge in A_1, A_2, A_4: (−1 + 2 − 1, 0) = (0, 0). Edge {3, 6}: end edge in A_3, A_5, middle edge in A_4: (−2, −1) ∈ F(2, 1). Non-edge {0, 3}: distance 2 in A_1, A_2, A_3: (0, 0). Non-edge {2, 3}: distance 2 in A_4, A_5, end pair in A_1: (−2, −1). Non-edge {3, 4}: end pair in A_2, A_3, A_5: (0, 0). 3-sets: no condition. ∅: Σ v = 0. So v ∈ Ŵ.
5. *v ∉ W.* The face {0, 1, 3} occurs only in A_1 and A_2, as the face (0, 1, 3) with sign +1 in both. Its coefficient in bd(u) is −1 + 2 = 1. Since π(u) has no face containing 3, the coefficient of {0, 1, 3} in bd(v) is 1 ≠ 0. ∎

The program `eppa13b_chirality` confirms Propositions 6.5 and 6.6 on random windows over F_3, F_5 and Q, and finds no failure over F_2 (Section 9.2). Over F_2 orientations do not exist, and Theorem 6.3 is the relevant failure.

**Remark 6.7 (a better reading R2').** Reading R2 loses the orientations. A natural repair is to use Lin_F of the injective d-tuples and local coefficients indexed by the orbits of (a, ι) for all injections ι : {1, ..., m} → {1, ..., d}. With a linear order this keeps the information of R1. I did not test R2' on the random graph.

**Proposition 6.8. PROVED.** In reading R2', T_p fails for d = 2 over every field of characteristic p.

*Proof.* Transfer Theorem 2.5. Basis: ordered pairs (x, y), x ≠ y. Local coefficients for m = 1 are the row sums r_x and column sums c_x (one orbit of ordered pairs, since T_p is 2-transitive on ordered pairs), and for m = 0 the coefficient sum. Let D be the set of v with r_x(v) = c_x(v), bd(x, y, z) = (y, z) − (x, z) + (x, y), and φ(v) = Σ v(x, y) c(q, x, y) for q outside the atoms. Independence of q: the cocycle equation on (q', q, x, y) gives c(q, x, y) − c(q', x, y) = c(q', q, x) − c(q', q, y), and the difference is Σ_x c(q', q, x)(r_x − c_x) = 0. Then φ is invariant, φ(bd(s)) = c(s), and steps 3–5 of Theorem 2.5 hold word for word (invariant e on ordered pairs is constant, so δe is constant, while c is not; (H1) holds). ∎

---

## 7. Reducts of A_1, A_2, A_4

**Proposition 7.1. PROVED.** The ages of the circular order (A; C), of the local order S(2) and of the separation relation (A; Sep) do not have EPPA.

*Proof.* The proof uses small pointwise stabilisers in the finite structures.
1. *Circular orders.* Let Y = {a, b, c} with C(a, b, c). The map a ↦ a, b ↦ c is a partial isomorphism (2-point substructures carry no relation). In a finite circular order B ⊇ Y, an automorphism g with g(a) = a preserves the linear order x <_a y :⟺ C(a, x, y) on B \ {a}, so g is the identity, and g(b) ≠ c.
2. *Local orders.* Let Y = {a, b, c} with arcs a → b, a → c, b → c. The map a ↦ a, b ↦ c is a partial isomorphism. In a finite substructure B of S(2), the out-neighbours of a lie in an open half-circle and form a transitive tournament; so do the in-neighbours. An automorphism fixing a preserves both sets and their linear orders, so it fixes every point. So g(b) ≠ c.
3. *Separation relations.* Two circular orders on a finite set with the same separation relation are equal or reverse ([G], Proposition 5.4 (a): on 4 points Sep determines the cyclic sequence up to reversal, and agreement on one triple propagates through the 4-sets). Let Y = {a, b, c, d, e} in this cyclic order. The map that fixes a, b, c and sends d to e is a partial isomorphism (both 4-sets are in the cyclic order a, b, c, ·). An automorphism g of a finite B ⊇ Y maps C to C or to its reverse. If g fixes a, b, c, then g preserves C(a, b, c), so g preserves C, and by step 1 g is the identity; so g(d) ≠ e. ∎

For the separation relation, point stabilisers are not trivial (a reflection can fix a point), but stabilisers of three points are trivial. This is enough.

---

## 8. Other ideas of item 4, and the answer to Q2

1. *Z/p-analogues of two-graphs.* They work: Theorems 3.4 and 4.1 give counterexamples with EPPA over every field of characteristic p > 0 (reading R1), and over F_3, F_5 in particular.
2. *Reducts of the random graph.* By [BHK], Theorem 1.1 (`rrg.txt`, line 63; I checked the statement, not the proof), the five reducts have EPPA exactly for the pure set, the random graph and the two-graph; "graphs modulo complementation" and "two-graphs modulo complementation" do not have EPPA. With a generic order, the pure set and the random graph give Ramsey structures (the conclusion holds by `cor:ramsey-main`), and the two-graph gives A_3. So the reducts of the random graph give nothing beyond A_3 in reading R1 (and A_3 satisfies the conclusion for d ≤ 2 in characteristic ≠ 2, Proposition 4.2). [BHK], Section 5.3, announces EPPA for the "switching reducts" of random r-uniform hypergraphs ((r+1)-uniform, even number of hyperedges in every (r+2)-set); these carry Z/2-valued r-cocycles. Not checked; the analogue of Theorem 2.5 for d ≥ 3 is OPEN ([R], Section 10.3).
3. *Homomorphisms onto Z/p.* Excluded by (H1) and (LS) (Lemma 2.3).
4. *Characteristic 0.* No counterexample found; the cocycle mechanism is excluded (Theorem 5.1). OPEN.

**Q2. FALSE.** A_3 is the generic ordering of the generic two-graph, whose age has EPPA ([EHKN], Thm 1.1), and A_3 is not Ramsey (Proposition 3.6; [EHKN], Cor. 7.2). The same holds for T_p^< for every p. A simpler example without (LS) is (N, E) with 2 ≤ n < ω infinite classes: its age has EPPA (a finite equivalence relation with at most n classes embeds into one with n classes of equal size, whose automorphism group extends every partial isomorphism), and its generic ordering (`row:ordered-equivalence`) is not Ramsey, since G permutes the n classes transitively, so G has a proper open subgroup of finite index and is not extremely amenable. For free amalgamation classes the answer is yes: their orderings are Ramsey ([EHN], Theorem 1.2).

---

## 9. Computations

All commands run in `experiments/local-coefficients`, after `cargo build --release --example eppa13b_zp_eppa --example eppa13b_chirality`, with `RAYON_NUM_THREADS=2`.

### 9.1 `examples/eppa13b_zp_eppa.rs`

Mode `eppa P N SEEDS [SAMPLE]` builds, for SEEDS random gain graphs on N points, the cover, B, ψ, and for every partial isomorphism φ the lift and θ of Theorem 3.4. It checks with assertions: ψ is an embedding; the lift exists; τ is symmetric on the domain; θ is a bijection, commutes with the action, preserves λ_B (all pairs, or SAMPLE random pairs), and extends φ; the base of B is a Z/p-two-graph (2000 random 4-sets) and ψ induces an embedding of (X, c).

    timeout 600 ./target/release/examples/eppa13b_zp_eppa eppa 2 4 3
    all checks passed: 3 gain graphs, 559 partial isomorphisms, 0.0 s
    timeout 600 ./target/release/examples/eppa13b_zp_eppa eppa 3 3 3
    all checks passed: 3 gain graphs, 93 partial isomorphisms, 0.0 s
    timeout 900 ./target/release/examples/eppa13b_zp_eppa eppa 3 4 3
    p = 3, n = 4, seed 0: |B| = 324, partial isomorphisms of (X, c): 125, failures: 0
    ...
    all checks passed: 3 gain graphs, 393 partial isomorphisms, 0.2 s
    timeout 900 ./target/release/examples/eppa13b_zp_eppa eppa 5 3 4
    all checks passed: 4 gain graphs, 124 partial isomorphisms, 0.1 s
    timeout 900 ./target/release/examples/eppa13b_zp_eppa eppa 2 6 2 200000
    all checks passed: 2 gain graphs, 5774 partial isomorphisms, 110.4 s
    timeout 1200 ./target/release/examples/eppa13b_zp_eppa eppa 3 5 2 100000
    all checks passed: 2 gain graphs, 924 partial isomorphisms, 7.7 s
    timeout 1200 ./target/release/examples/eppa13b_zp_eppa eppa 5 4 2 100000
    all checks passed: 2 gain graphs, 233 partial isomorphisms, 1.9 s

The runs with N ≤ 4 (and p = 5, N = 3) check λ_B on all pairs.

Mode `cohomology`: invariant 2-cocycles modulo invariant coboundaries of T_p^< (types of increasing triples = values of c; one type of increasing pairs):

    timeout 600 ./target/release/examples/eppa13b_zp_eppa cohomology
    Z/2-two-graph with a generic order: dim H^2 over F_2, F_3, F_5, Q = 1 0 0 0 (cocycles 2 1 1 1)
    Z/3-two-graph with a generic order: dim H^2 over F_2, F_3, F_5, Q = 0 1 0 0 (cocycles 1 2 1 1)
    Z/5-two-graph with a generic order: dim H^2 over F_2, F_3, F_5, Q = 0 0 1 0 (cocycles 1 1 2 1)

By hand: T(a) + T(b) may depend only on a + b mod p, which forces T(c) = α + βc with pβ = 0.

### 9.2 `examples/eppa13b_chirality.rs`

For a finite window G it computes W_G = W ∩ V_G exactly, the spaces E_G(Q) ⊆ E_Q spanned by the local coefficients of W_G, and Wh_G = {v ∈ Lin_F O on G : all local coefficients in E_G(Q)} ⊆ Ŵ ∩ V_G. If dim Wh_G > dim W_G, then Ŵ ≠ W (E_O = F holds by the explicit cycles of Section 6.3).

    timeout 600 ./target/release/examples/eppa13b_chirality twograph3 7 1 3
    field F_3: window with 7 points, |O| = 22, dim W_G = 7, dim Wh_G = 21, local closure strictly larger: true
    (same command with FIELD q, 5, 2)
    field Q:   ... dim W_G = 7, dim Wh_G = 22, local closure strictly larger: true
    field F_5: ... dim W_G = 7, dim Wh_G = 22, local closure strictly larger: true
    field F_2: ... dim W_G = 7, dim Wh_G = 7, local closure strictly larger: false

    timeout 900 ./target/release/examples/eppa13b_chirality graph 10 1 q
    field Q: window with 10 points, |O| = 47, dim W_G = 5, dim Wh_G = 13, local closure strictly larger: true
    timeout 900 ./target/release/examples/eppa13b_chirality graph 10 2 q
    field Q: window with 10 points, |O| = 33, dim W_G = 1, dim Wh_G = 3, local closure strictly larger: true
    (graph 10 SEED FIELD for SEED = 1, 2)
    F_3: dim W_G = 5, dim Wh_G = 13 ; dim W_G = 1, dim Wh_G = 3   (larger: true, true)
    F_5: dim W_G = 5, dim Wh_G = 12 ; dim W_G = 1, dim Wh_G = 4   (larger: true, true)
    F_2: dim W_G = 5, dim Wh_G = 5  ; dim W_G = 1, dim Wh_G = 1   (larger: false, false)

    timeout 1800 ./target/release/examples/eppa13b_chirality search
    n = 6: 0 of 335 random windows have dim Wh_G > dim W_G (over Q)
    n = 7: 8 of 386 ... ; n = 8: 39 of 396 ... ; n = 9: 160 of 400 ... ; n = 10: 291 of 400 ...

The witness of Proposition 6.6 is the vector found for n = 9, seed 4 (written as u − π(u)). The window C_5 ⊔ C_6 (`graph 11 c56`) gives no failure over Q and F_3: its W_G is spanned by w_0, and the sum of the six 4-paths of C_6 violates the condition at the non-edges.

### 9.3 Reruns of earlier programs

    timeout 600 ./target/release/examples/refute_nonfree_cocycle boundaries two-graph
    S: T = 1 | F_2 | ... | joint types 5624 | status Counterexample | separating function found and checked: true | 0.6 s
    S: T = 1 | F_3 | ... | status Certificate ...
    timeout 600 ./target/release/examples/refute_nonfree_cocycle cohomology
    | two-graph with a linear order | 1 | 2 | 8 | 0 0 0 0 | 1 0 0 0 |

These agree with [R], Sections 9.4 and 9.6.

---

## 10. Open questions

1. Reading R1 over Q (or any field of characteristic 0): does "EPPA reduct, independent generic order, (H1), (LS)" give W = Ŵ? The cocycle mechanism is excluded (Theorem 5.1).
2. A_3 and T_p^< for d ≥ 3 in characteristic ≠ p: is the trivial module BLin_F(Q)/Cog_F(Q) zero for orbits of increasing m-tuples, m ≥ 3?
3. Do the switching reducts of random hypergraphs ([BHK], Section 5.3) give counterexamples for d = r + 1 in characteristic 2? This needs an analogue of Theorem 2.5 for longer tuples.
4. Reading R2': does the random graph satisfy W = Ŵ? Does R2' fail in characteristic 0 for some EPPA structure?
5. Reading R2 in characteristic 2 for the random graph: open.
