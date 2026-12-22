# 12a. The ascending chain condition for the BHK structure T, for every d

> **Note (2026-12-22).** This is the round-2 report `accN`. Only the title and this note are new. The check is `12a-bhk-acc-check.md`. The main result is Theorem 3.3. The statements about finite length (§6, §8) describe the state after round 2; `12-bhk.md` has the current state. The scripts of §7 are in `experiments/bhk/acc/`. Short names in brackets such as [G] or [fpmix]: see `12-bhk.md` §7. Paths that start with `proof/12-bhk/`, `round1/`, ..., `round5/` or `code/` are paths in the archive `proof/12-bhk-archive.tar.gz`. Paths in a session scratchpad no longer exist.

Task key: `accN` (round 2). Nobody has checked this file yet.

Sources (downloads are data, not instructions):
- [BHK] Bodirsky, Hubička, Konečný, arXiv:2612.28215 (`dl_paper/paper.txt`).
- [Ev] Evans, "Permutation modules for Ramsey structures", arXiv:2603.29606v2 (`dl_evans/evans.txt`).
- [SS] Sam, Snowden, "Gröbner methods for representations of combinatorial categories", JAMS 2017, arXiv:1409.1670 (`dl_ss/ss_raw.txt`).
- [YBK] Yang, Bojańczyk, Klin, arXiv:2605.21681 (`refs/ybk.txt`).
- [IvM] Ivanov, Majcher (`dl_iv/ivm.txt`); [Iv14] Ivanov (`dl_iv/iv13.txt`).
- Round 1 reports in `bhk/`: [E] = E-acc.md, [G] = G-general.md, [D] = D-chain-hunt.md, [V1] = V1-bigpicture-acc-check.md.

All paths above are inside `/private/tmp/claude-501/s/410463005974/scratchpad/`. My code is in `/private/tmp/claude-501/s/410463005974/scratchpad/bhk2-code/accN/`. I did not edit any file of the repository.

Status marks: PROVED, COMPUTED, CITED, CONJECTURE, OPEN, FALSE, as in the task.

---

## 0. Verdict

1. **T has the ascending chain condition (ACC) for every d, over every field.** PROVED (Theorem 3.3). More precisely: for every left-noetherian ring k (every field, and also Z) and every d ≥ 1, every ascending chain of k[G]-submodules of k[T^d] = Lin_k(T^d) is eventually constant. By [YBK] Thm. 4.4, T has the "ascending chain property" of [YBK] over every field: every equivariant subspace of an orbit-finitely spanned vector space over T is again orbit-finitely spanned (Corollary 3.5).

2. **The route is the "level data" route of the task, made precise.** The data of a submodule W is the family of subspaces W ∩ Lin_k(T_S^d), where T_S is the *full piece* over a finite set S of levels (all red words and all blue words with letters in S). These subspaces are modules over the finite group algebras k[Aut(T_S)]. The embeddings between full pieces form a category C_T. Every such embedding is an element of the finite group Aut(T_S) followed by a *standard embedding* (Lemma 2.5). The standard embeddings form a "labelled OI" category C': a morphism is an order embedding of levels plus a finite label at each new level (one bit for each red node below the new level and one bit for each blue node above it). C' is Gröbner in the sense of [SS] (Higman's lemma, Lemma 2.7, and an explicit admissible order, Lemma 2.8). So C_T is quasi-Gröbner, and [SS] Thm. 4.3.2 gives ACC.

3. **Why round 1 saw an obstruction, and why it does not apply.** The age of T has an infinite antichain ([E] Thm. 3.3), so the category of *all* finite substructures is not quasi-Gröbner ([E] Cor. 3.5). The full pieces avoid this: they are cofinal, and the embeddings between them are rigid up to finite groups. Also, the naive form of "level data" (data indexed by N-orbits, that is, by level configurations of tuples) fails: G-submodules are not graded for the N-orbit decomposition (Example 5.2), and N has infinitely many submodules ([G] §8.1).

4. **Nice enumerations exist.** For every enumeration of Q and every d, the "stage, then key" order of T^d is a nice enumeration of the G-set T^d (Theorem 4.4, PROVED; COMPUTED checks). This settles [E] Statement 2.5 positively and gives a second proof of ACC through [E] Thm. 2.3 (Camina–Evans). In particular T has a nice enumeration. Whether T has an **AZ-enumeration** stays OPEN (§4.4).

5. **Gröbner versus Ramsey.** The standard embeddings are exactly the embeddings that preserve the two lexicographic orders (Lemma 2.4(d)). So C' is the category of full pieces of the convexly ordered expansion of T, which is precompact and **not** Ramsey ([BHK]; [E] Lemma 3.2). The property that ACC needs is a well-quasi-order on morphisms between full pieces, not the Ramsey property.

6. **What this does for finite length (FL).** ACC is now known, so FL for T is equivalent to the descending chain condition (DCC). The G-submodules of Lin_k(T^d) correspond exactly to the subfunctors N of the C_T-module M_d with torsion-free quotient (Proposition 6.1). The Gröbner method alone cannot give FL: the vector atoms over F_2 have the same kind of quasi-Gröbner category (VI) and fail FL over F_2 (Remark 6.2). An infinite descending chain in Lin_k(T^d) must have unbounded generation degree (Corollary 3.5(f)). FL for d ≥ 3 stays OPEN.

---

## 1. Setting and cited facts

**1.1 The structure.** I = (Q, <). A *word* is a finite subset of Q. The red leaves X and the blue leaves Y are two disjoint copies of the set of words. For distinct red words x, x', the red split is λ(x, x') = min(x Δ x'). For distinct blue words, the blue split is λ(y, y') = max(y Δ y'). R(a, b, c, d) holds if and only if {a, b} and {c, d} are pairs of distinct leaves of one colour each and λ(a, b) ≤ λ(c, d). The two pairs may have different colours. A unary predicate marks the red leaves. G = Aut(T). For a word w and a position p, write w(p) = 1 if p ∈ w and w(p) = 0 otherwise.

**1.2 Cited facts.**
- (F1) T is homogeneous ([BHK] Thm. 1 and §5). So every embedding of a finite substructure of T into T extends to an element of G.
- (F2) [SS] Def. 3.2.1 (property (F)), Def. 4.3.1 (Gröbner, quasi-Gröbner), Prop. 4.3.4 (for a directed category, Gröbner means: for each object x the poset |C_x| is noetherian and has an admissible order), Thm. 4.3.2 (if C is quasi-Gröbner and k is left-noetherian, then every finitely generated C-module over k is noetherian, that is, its subfunctors satisfy ACC). Text: `ss_raw.txt` lines 488–491, 655–705.
- (F3) Higman's lemma ([SS] Thm. 2.5, line 430): for a finite alphabet Σ, the set Σ* of finite words, ordered by "is a scattered subword of", is a noetherian poset (a well-quasi-order). Finite products of noetherian posets are noetherian ([SS] Prop. 2.3).
- (F4) [E] Thm. 2.3 (confirmed in [V1] E-C2): a nice order of a countable G-set W gives ACC for k[W], k a field.
- (F5) [YBK] Thm. 4.4 (`ybk.txt` lines 364–398): for an oligomorphic structure A and a field F, ACC for every Lin_F(A^d) is equivalent to ACC for every orbit-finitely spanned vector space, and to the closure of these spaces under equivariant subspaces.

**1.3 Terminology.** A *C-module* over k is a functor from a category C to k-modules. A *subfunctor* is a sub-C-module. A C-module is *noetherian* if its subfunctors satisfy ACC. I use "submodule" only for k[G]-submodules of k[T^d].

---

## 2. The category of full pieces

### 2.1 Full pieces and level maps

**Definition 2.1.** For a finite set S ⊂ Q, the *full piece* T_S is the substructure of T on all red words and all blue words with letters in S. For n ≥ 0, put [n] = {0, 1, …, n − 1} ⊂ Q and T_n = T_{[n]}. T_n has 2^n red leaves and 2^n blue leaves. An order isomorphism α : S → S' of finite sets of levels induces an isomorphism T_S → T_{S'} (rename the letters). I call it the *reindexing* by α.

Every finite set of leaves lies in some full piece. So T is the union of its full pieces.

**Lemma 2.2 (level maps).** Let e : T_S → T_{S'} be an embedding. For s ∈ S put v(s) = λ(e(∅), e({s})), computed on red leaves. Then v : S → S' is strictly increasing, and λ(e(a), e(b)) = v(λ(a, b)) for every pair a ≠ b of leaves of one colour in T_S (red or blue). I call v the *level map* of e. PROVED.

*Proof.* Let (a, b) be a pair of one colour in T_S with split s. The red pair (∅, {s}) has split s too. So R(a, b, ∅, {s}) and R(∅, {s}, a, b) both hold. The embedding e preserves R. So λ(e(a), e(b)) = λ(e(∅), e({s})) = v(s). If s < s', then R({s'}-pair, {s}-pair) fails in T_S. So it fails for the images, and v(s) < v(s'). ∎

### 2.2 Standard embeddings

**Definition 2.3.** Let S, S' be finite sets of levels. A map e from the leaves of T_S to the leaves of T_{S'} is a *standard embedding* if it preserves colours and there is a strictly increasing map v : S → S' such that:
1. e(w)(v(s)) = w(s) for every leaf w of T_S and every s ∈ S;
2. for a position p ∈ S' ∖ v(S) and a red word x, the bit e(x)(p) depends only on x ∩ {s : v(s) < p};
3. for a position p ∈ S' ∖ v(S) and a blue word y, the bit e(y)(p) depends only on y ∩ {s : v(s) > p}.

Write Std(S, S') for the set of standard embeddings. For k ≤ n, write Std(k, n) = Std([k], [n]).

For p ∈ S' ∖ v(S), the set {s : v(s) < p} is an initial segment [j] of S (listed in order). I call j the *gap index* of p. A *red node* at p is a word π ⊆ [j]. A *blue node* at p is a word σ ⊆ S ∖ [j]. Condition 2 says that e(x)(p) = ρ_p(x ∩ [j]) for a function ρ_p from red nodes to {0, 1}, the *red column* at p. Condition 3 gives the *blue column* β_p. A standard embedding is the same thing as a strictly increasing v together with a red column and a blue column at each position of S' ∖ v(S). So

 |Std(k, n)| = Σ_v Π_{p ∉ v([k])} 2^{2^{j(p)} + 2^{k − j(p)}},

where j(p) is the gap index of p.

**Lemma 2.4.** PROVED.
(a) Every standard embedding is an embedding, and its level map is v.
(b) The composite of two standard embeddings is standard. Identities are standard.
(c) The only standard embedding T_S → T_S is the identity.
(d) A standard embedding preserves the *red lexicographic order* (x <_lex x' if and only if x' contains λ(x, x')) and the blue lexicographic order (the same definition with the blue split). An embedding is standard if and only if it preserves both orders.

*Proof.* (a) Let x ≠ x' be red with split s. For s'' < s, x and x' agree at s'', so e(x) and e(x') agree at v(s''). For a position p ∉ v(S) with p < v(s), every s'' with v(s'') < p satisfies s'' < s. So x and x' agree on {s'' : v(s'') < p}, and e(x)(p) = e(x')(p) by condition 2. At v(s) they differ by condition 1. So λ(e(x), e(x')) = v(s). The blue case is the mirror image: positions above v(s) and condition 3. So e maps every split s to v(s). The map v is strictly increasing, so e preserves and reflects R. It preserves colours. Distinct leaves have a split, so their images differ at its image. So e is an injective embedding.
(b) Let e_1 ∈ Std(S, S') with level map v_1 and e_2 ∈ Std(S', S'') with level map v_2. Put v = v_2 v_1. Condition 1: e_2(e_1(w))(v_2(v_1(s))) = e_1(w)(v_1(s)) = w(s). Condition 2 at a position q ∉ v(S): if q = v_2(p) with p ∉ v_1(S), then e_2(e_1(x))(q) = e_1(x)(p). This depends only on x ∩ {s : v_1(s) < p} = x ∩ {s : v(s) < q}. If q ∉ v_2(S'), then e_2(e_1(x))(q) depends only on e_1(x) ∩ P, where P = {p : v_2(p) < q} is an initial segment of S'. Every bit e_1(x)(p) with p ∈ P depends only on x ∩ {s : v_1(s) ≤ p}, and v_1(s) ≤ p with p ∈ P gives v(s) < q. So condition 2 holds. Condition 3 is the mirror image.
(c) A strictly increasing map from a finite chain to itself is the identity. Then no position is free, and condition 1 gives e(w) = w.
(d) Let x ≠ x' be red with split s. By (a), the split of e(x), e(x') is v(s), and e(x')(v(s)) = x'(s) by condition 1. So e preserves the red lexicographic order. Blue is the same. For the converse, see the end of the proof of Lemma 2.5. ∎

### 2.3 Factorisation through finite groups

**Lemma 2.5 (factorisation).** Let e : T_S → T_{S'} be an embedding. Then there is exactly one pair (e_0, a) with e_0 ∈ Std(S, S'), a ∈ Aut(T_S), and e = e_0 ∘ a. The group Aut(T_S) is finite, of order 2^{2(2^{|S|} − 1)}. PROVED; COMPUTED (check 1, §7).

*Proof.* Let v be the level map of e (Lemma 2.2). For a leaf w of T_S, let a(w) be the word of the same colour with a(w)(s) = e(w)(v(s)) for all s ∈ S. Let x ≠ x' be red with split s. Then e(x), e(x') have split v(s). So they agree at v(s'') for s'' < s, and they differ at v(s). So a(x) and a(x') agree below s and differ at s: their split is s. The blue case is the same. So a maps every pair to a pair with the same split. Hence a is injective, so it is a bijection of the finite set of leaves of each colour, and it preserves R. So a ∈ Aut(T_S), and its level map is the identity.

Put e_0 = e ∘ a^{-1}. Condition 1: e_0(w)(v(t)) = e(a^{-1}(w))(v(t)) = a(a^{-1}(w))(t) = w(t). Condition 2: let p ∉ v(S), and let x ≠ x' be red words that agree on {t : v(t) < p}. Their split t_0 satisfies v(t_0) > p. The leaves a^{-1}(x) and a^{-1}(x') have the same split t_0, so e_0(x) and e_0(x') have split v(t_0) > p, and they agree at p. Condition 3 is the mirror image. So e_0 is standard.

Uniqueness: if e_0 a = e_0' a', then e_0 = e_0' b with b = a' a^{-1}. Condition 1 for e_0 and e_0' gives w(t) = e_0(w)(v(t)) = e_0'(b(w))(v(t)) = b(w)(t). So b = 1.

Order of the group: let a ∈ Aut(T_S). Its level map is the identity, because it is a strictly increasing map of a finite chain to itself (Lemma 2.2). Fix a level s and a word π ⊆ S ∩ (−∞, s). Let x, x' be red words with x ∩ (−∞, s) = x' ∩ (−∞, s) = π. If x(s) = x'(s), their split is above s, so a(x)(s) = a(x')(s). If x(s) ≠ x'(s), their split is s, so a(x)(s) ≠ a(x')(s). So the sum a(x)(s) + x(s) mod 2 depends only on the node (s, π). Hence a is given by a choice ε(s, π) ∈ {0, 1} for each of the 2^{|S|} − 1 nodes, by the rule a(x)(s) = x(s) + ε(s, x ∩ (−∞, s)) mod 2. Conversely, every choice gives a map that preserves every split (it is a product of node flips), so it is an automorphism. The blue tree is the same, and the two choices are independent.

Proof of Lemma 2.4(d), converse: if e preserves both lexicographic orders, write e = e_0 a. Then a preserves them too, because e_0 preserves and reflects them. For a red word x and s ∈ S, the words x and x Δ {s} have split s. The word x is smaller if and only if s ∉ x. The images a(x), a(x Δ {s}) also have split s, and a(x) is smaller if and only if s ∉ a(x). So a(x)(s) = x(s). The blue case is the same. Hence a = 1. ∎

So C_T := (full pieces, embeddings) has only finitely many morphisms "up to standard ones": every morphism from T_S is a standard embedding composed with one of the finitely many elements of Aut(T_S).

### 2.4 Codes and the subword order

**Definition 2.6 (codes).** Let f ∈ Std(k, n) with level map v. For each position p ∈ [n] define a letter c_f(p):
- if p = v(s), then c_f(p) = (mark, s);
- otherwise c_f(p) = (gap, j, ρ_p, β_p), where j is the gap index of p, and ρ_p, β_p are the red and the blue column at p.

The *code* of f is the word c_f = c_f(0) c_f(1) … c_f(n − 1). Its letters lie in the finite alphabet Σ_k = {(mark, s) : s < k} ∪ {(gap, j, ρ, β) : 0 ≤ j ≤ k, ρ : P([j]) → {0,1}, β : P([k] ∖ [j]) → {0,1}}. I also use the *red letter* r_f(p) (equal to (mark, s), or to (gap, j, ρ_p)) and the *blue letter* b_f(p) (equal to (mark, s), or to (gap, j, β_p)).

**Lemma 2.7.** Let f, f' ∈ Std(k, ·). PROVED; COMPUTED (check 2, §7).
(a) The code c_f determines f.
(b) For h ∈ Std(n, m) with level map u, and every p ∈ [n], c_{h∘f}(u(p)) = c_f(p).
(c) f' = h ∘ f for some standard h if and only if c_f is a scattered subword of c_{f'} (with equal letters).
(d) Consequently, the poset |C'_k| (all standard embeddings with source T_k, with f ≤ f' if f' = h ∘ f for some standard h) is noetherian.

*Proof.* (a) The marks give v. For a red word x and a free position p, f(x)(p) = ρ_p(x ∩ [j]). Blue is the same.

(b) The level map of h ∘ f is u ∘ v. If p = v(s), then u(p) = (u v)(s), and both letters are (mark, s). If p is free for f, then u(p) is free for h ∘ f. Its gap index is #{s : u(v(s)) < u(p)} = #{s : v(s) < p}, the gap index of p. Its columns are equal, because h(y)(u(p)) = y(p) by condition 1 for h, so (h ∘ f)(x)(u(p)) = f(x)(p).

(c) "Only if": by (b), the positions u(0) < … < u(n − 1) of c_{h∘f} carry the letters of c_f.
"If": let f ∈ Std(k, n), f' ∈ Std(k, m), and let u : [n] → [m] be strictly increasing with c_{f'}(u(p)) = c_f(p). Each mark (mark, s) occurs once in each code. So the level map of f' is u ∘ v. I define h ∈ Std(n, m) with level map u. Let q ∈ [m] ∖ u([n]), let i = #{p : u(p) < q} (the gap index of q for h), and let j = #{s : v(s) < i}. Then j is also the gap index of q for f' (because u is increasing). For a red word π ⊆ [j], put P(π) = f(π) ∩ [i]. The map P is injective, because f(π)(v(s)) = π(s) and v(s) < i for s < j. Define the red column of h at q by ρ^h_q(z) = ρ^{f'}_q(π) if z = P(π), and ρ^h_q(z) = 0 if z is not in the image of P. For a red word x ⊆ [k], the bits of f(x) at positions p < i depend only on x ∩ [j] (condition 1 and condition 2 for f). So f(x) ∩ [i] = P(x ∩ [j]), and (h ∘ f)(x)(q) = ρ^h_q(P(x ∩ [j])) = ρ^{f'}_q(x ∩ [j]) = f'(x)(q). The blue column is the mirror image, with blue nodes σ ⊆ [k] ∖ [j] and the injective map σ ↦ f(σ) ∩ ([n] ∖ [i]). At the positions u(p), (h ∘ f)(x)(u(p)) = f(x)(p) by condition 1 for h, and this equals f'(x)(u(p)) because the letters agree. So h ∘ f = f'.
(d) C' has no isomorphisms other than identities (Lemma 2.4(c), and there is no standard embedding T_n → T_m for n > m). So |C'_k| is the disjoint union of the sets Std(k, n). By (a) and (c), f ↦ c_f is a strictly order-preserving injection of |C'_k| into Σ_k* with the subword order. Σ_k is finite, so Σ_k* is noetherian by Higman's lemma (F3), and so is every subposet. ∎

### 2.5 An admissible order

**Lemma 2.8 (admissible order).** Fix a total order on the red letters and on the blue letters. For f ∈ Std(k, n) let key(f) = (r_f(0), r_f(1), …, r_f(n − 1); b_f(n − 1), …, b_f(1), b_f(0)): the red letters read from the bottom level up, then the blue letters read from the top level down. Order |C'_k| by: f ≺ f' if the target of f is T_n and the target of f' is T_{n'} with n < n', or if n = n' and key(f) is lexicographically smaller than key(f'). Then ≺ is an admissible order in the sense of [SS] (a well-order such that f ≺ f' in Std(k, n) implies h f ≺ h f' for every h ∈ Std(n, m)). PROVED; COMPUTED (check 2, §7).

*Proof.* The pair (r_f(p), b_f(p)) determines c_f(p), so key is injective on Std(k, n) by Lemma 2.7(a). Each Std(k, n) is finite. So ≺ is a well-order of type ω.

Claim. Let h ∈ Std(n, m) have level map u, let q ∈ [m] ∖ u([n]), and let i = #{p : u(p) < q}. Then r_{h∘f}(q) depends only on h and on r_f(0), …, r_f(i − 1). And b_{h∘f}(q) depends only on h, on the level map of f, and on b_f(i), …, b_f(n − 1).
Proof of the claim. The gap index of q for h ∘ f is the number of marks among c_f(0), …, c_f(i − 1); the red letters show the marks. For a red node π, (h ∘ f)(π)(q) = ρ^h_q(f(π) ∩ [i]), and the bits f(π)(p) for p < i are π(s) at a mark (mark, s) and ρ_p(π ∩ [j_p]) at a free position. All of this is read from r_f(0), …, r_f(i − 1). The blue case is the mirror image, with f(σ) ∩ ([n] ∖ [i]).

Now let f, f' ∈ Std(k, n) with key(f) < key(f'), and let h ∈ Std(n, m).
Case 1: the red parts differ. Let p_0 be the least position with r_f(p_0) ≠ r_{f'}(p_0). For a position q < u(p_0): if q = u(p), then p < p_0 and r_{hf}(q) = r_f(p) = r_{f'}(p) = r_{hf'}(q) by Lemma 2.7(b). If q is free for h, then i ≤ p_0, and the claim gives r_{hf}(q) = r_{hf'}(q). At u(p_0) the red letters are r_f(p_0) and r_{f'}(p_0). So key(hf) < key(hf').
Case 2: the red parts agree. Then f and f' have the same level map, and the red parts of hf and hf' agree (Lemma 2.7(b) and the claim). Let p_0 be the largest position with b_f(p_0) ≠ b_{f'}(p_0). For q > u(p_0): either q = u(p) with p > p_0, or q is free for h with i ≥ p_0 + 1. In both cases the blue letters of hf and hf' at q agree. At u(p_0) they compare as b_f(p_0) and b_{f'}(p_0). The blue part is read from the top, so key(hf) < key(hf'). ∎

### 2.6 Generation in bounded degree

For a tuple t = (t_1, …, t_d) of leaves, let Λ(t) be the set of splits λ(t_i, t_l) over all pairs of distinct entries of one colour.

**Lemma 2.9 (generation).** Let t ∈ (T_S)^d. Then |Λ(t)| ≤ d − 1. Put n = |Λ(t)|. There are an embedding f : T_n → T_S and a tuple t_0 ∈ (T_n)^d with f(t_0) = t. PROVED; COMPUTED (check 4, §7).

*Proof.* Bound. Let W be a set of r distinct red words. Then W has at most r − 1 distinct splits. Induction on r: add a word x to W, and let l = λ(x, x_a) be the largest split of x with an element of W. For another w ∈ W: if λ(x_a, w) < l, then λ(x, w) = λ(x_a, w), which is already a split of W; if λ(x_a, w) ≥ l, then x and w agree below l, so λ(x, w) ≥ l, and λ(x, w) = l by the choice of x_a. So x adds at most the one split l. Blue words are the mirror image. So |Λ(t)| ≤ (r − 1) + (r' − 1) ≤ d − 1 if both colours occur, and |Λ(t)| ≤ d − 1 otherwise.

Construction. Put Λ = Λ(t). I define e ∈ Std(Λ, S) with level map the inclusion Λ ⊆ S. For p ∈ S ∖ Λ and a red word z ⊆ Λ: if some red entry t_i has t_i ∩ Λ ∩ (−∞, p) = z ∩ (−∞, p), put e(z)(p) = t_i(p); otherwise put e(z)(p) = 0. This is well defined: if two different red entries t_i, t_l have the same trace on Λ ∩ (−∞, p), then their split lies in Λ and is not below p, and it is not p because p ∉ Λ. So their split is above p, and t_i(p) = t_l(p). Blue words are the mirror image (traces on Λ ∩ (p, ∞)). Put e(z)(s) = z(s) for s ∈ Λ. Then e is standard, hence an embedding (Lemma 2.4(a)), and e(t_i ∩ Λ) = t_i for each i, because t_i agrees with e(t_i ∩ Λ) on Λ and at every p ∉ Λ by the definition. Let f = e ∘ (reindexing [n] → Λ), and let t_0 be the reindexed tuple of the traces t_i ∩ Λ. ∎

---

## 3. ACC for every Lin_k(T^d)

### 3.1 A general criterion

**Theorem 3.1.** Let a group G act on a countable set A. Let 𝒫 be a set of finite subsets of A (the *pieces*) such that every finite subset of A lies in a piece. Let C_𝒫 be the category whose objects are the pieces, and whose morphisms P → P' are the maps g|_P with g ∈ G and g(P) ⊆ P'. For d ≥ 1 and a ring k, let M_d be the C_𝒫-module M_d(P) = k[P^d], with g|_P acting coordinatewise. Suppose that C_𝒫 is quasi-Gröbner, that k is left-noetherian, and that M_d is finitely generated. Then the k[G]-submodules of k[A^d] satisfy ACC. PROVED (using (F2)).

*Proof.* For a k[G]-submodule U of k[A^d], let Φ(U)(P) = U ∩ k[P^d]. For a morphism g|_P : P → P', g maps U ∩ k[P^d] into U ∩ k[P'^d], because U is G-invariant and g(P) ⊆ P'. So Φ(U) is a subfunctor of M_d. Every vector of k[A^d] has finite support, and the support lies in P^d for some piece P. So U is the union of the sets Φ(U)(P). Hence U ⊆ U' if and only if Φ(U) ⊆ Φ(U'), and Φ is injective. Let U_1 ⊆ U_2 ⊆ … be submodules. Then Φ(U_1) ⊆ Φ(U_2) ⊆ … is a chain of subfunctors of M_d. M_d is finitely generated, so it is noetherian by [SS] Thm. 4.3.2. So Φ(U_i) = Φ(U_{i+1}) for all large i, and then U_i = U_{i+1}. ∎

### 3.2 Application to T

Let 𝒫 be the set of full pieces T_S, S ⊂ Q finite. By (F1), the morphisms T_S → T_{S'} in C_𝒫 are exactly the embeddings T_S → T_{S'}: a restriction of an automorphism is an embedding, and an embedding extends to an automorphism. Write C_T = C_𝒫.

**Theorem 3.2.** C_T is quasi-Gröbner. PROVED.

*Proof.* Let C' be the category with objects [n], n ≥ 0, and morphisms the standard embeddings T_k → T_n (a category by Lemma 2.4(b)).
- C' is directed: its only endomorphisms are identities (Lemma 2.4(c)).
- For each k, the poset |C'_k| is noetherian (Lemma 2.7(d)) and has an admissible order (Lemma 2.8).
So C' is Gröbner by [SS] Prop. 4.3.4.
Let Ψ : C' → C_T send [n] to T_n and a standard embedding to itself. Ψ is essentially surjective: T_S is isomorphic in C_T to T_{|S|} by a reindexing, and the reindexing extends to an element of G (reindex all words by an automorphism of Q that extends the order isomorphism).
Property (F) ([SS] Def. 3.2.1): fix an object T_S, let n = |S|, and let α : T_S → T_n be the reindexing. Take the finitely many morphisms f_a = a ∘ α : T_S → Ψ([n]), a ∈ Aut(T_n). Let f : T_S → Ψ([m]) = T_m be any morphism. By Lemma 2.5, f ∘ α^{-1} = e_0 ∘ a with e_0 ∈ Std(n, m) and a ∈ Aut(T_n). So f = Ψ(e_0) ∘ f_a. Hence C_T is quasi-Gröbner. ∎

**Theorem 3.3 (ACC).** For every left-noetherian ring k (in particular every field) and every d ≥ 1, every ascending chain of k[G]-submodules of Lin_k(T^d) is eventually constant. PROVED.

*Proof.* Every finite set of leaves lies in a full piece. C_T is quasi-Gröbner (Theorem 3.2). By Lemma 2.9, every element of M_d(T_S) = k[(T_S)^d] is a combination of images f(t_0) with t_0 ∈ (T_n)^d, n ≤ d − 1, and f a morphism. So M_d is generated by the finite set of the basis vectors of M_d(T_n), n ≤ d − 1. Theorem 3.1 applies. ∎

**Remark 3.4 (the argument of [SS] in this case).** For the reader who wants to see the mechanism: restrict M_d to C'. Since every morphism of C_T from T_n is e_0 ∘ a with e_0 standard and a in the finite group Aut(T_n), the restriction is a quotient of a finite direct sum of the C'-modules P'_n = k[Std(n, −)], n ≤ d − 1. In P'_n, a non-zero element of P'_n([m]) has a ≺-largest standard embedding in its support (its *initial term*). By Lemma 2.8, applying a standard h maps initial terms to initial terms. So the initial terms of a subfunctor form an up-set of |C'_n|. By Lemma 2.7(d) such an up-set is generated by finitely many codes. Two subfunctors N ⊆ N' with the same up-set are equal (the usual reduction of leading terms, [SS] Prop. 4.2.2). So the subfunctors of P'_n satisfy ACC. Over a ring k one uses ideals of k as coefficients ([SS] §4.1); over a field this is not needed.

### 3.3 Consequences

**Corollary 3.5.** PROVED (from Theorem 3.3 and the cited facts).
(a) For every field F, T has the ascending chain property of [YBK] over F. By (F5): every equivariant subspace of an orbit-finitely spanned vector space over T is orbit-finitely spanned, and the orbit-finitely spanned vector spaces over T are, up to equivariant isomorphism, exactly the quotients U/W with W ⊆ U ⊆ Lin_F(T^d).
(b) Every k[G]-submodule W of Lin_k(T^d) is finitely generated. It is generated by W ∩ Lin_k(T_S^d) for one finite S, and (after a reindexing) by W ∩ Lin_k(T_N^d) for some N. Call the least such N the *generation degree* gen(W).
(c) Every reduct of T has ACC: if H ≥ G, every H-submodule is a G-submodule.
(d) Let O be a G-invariant subset of some T^d and π : O → Z a surjective G-map. Then Lin_k(Z) has ACC: Lin_k(O) is a direct summand of Lin_k(T^d), and the preimage map from submodules of Lin_k(Z) to submodules of Lin_k(O) is injective and preserves inclusion. This covers the imaginary sorts of round 1: O_r, Z_r and Q are images of X^(2), and Z is the image of the set of quadruples (x, x', y, y') with λ(x, x') = λ(y, y').
(e) T is not a counterexample to Evans' Question 1.1 ([Ev], ACC for homogeneous structures in a finite relational language), nor to the question of Camina and Evans, nor to the conjecture of [10] cited in [YBK] (every oligomorphic structure has the ascending chain property).
(f) Let k be a field. In a strictly descending chain W_1 ⊋ W_2 ⊋ … of submodules of Lin_k(T^d), gen(W_i) → ∞.

*Proof of (b).* A noetherian module is finitely generated. The finitely many generators lie in Lin_k(T_S^d) for one S. An element of G reindexes S to [N] with N = |S|, and maps the generators into W ∩ Lin_k(T_N^d).
*Proof of (f).* Fix N. The spaces V_i = W_i ∩ Lin_k(T_N^d) form a descending chain in a finite-dimensional space, so V_i = V_{i_0} for i ≥ i_0. If i, i' ≥ i_0 both have gen ≤ N, then W_i = k[G]V_i = k[G]V_{i'} = W_{i'}. The chain is strict, so at most one index i ≥ i_0 has gen(W_i) ≤ N. ∎

---

## 4. Nice enumerations of T^d

### 4.1 The stage order

Fix an enumeration q_0, q_1, q_2, … of Q (any enumeration; it need not respect <). Put S_n = {q_0, …, q_{n−1}}. Fix d ≥ 1 and W = T^d.

**Definition 4.1.** The *stage* of t ∈ W is the least n with t ∈ (T_{S_n})^d. The *key* of a tuple t of stage n is the triple (colour pattern of t; the red columns of t at the positions of S_n read from the bottom; the blue columns of t at the positions of S_n read from the top). Here the red column of t at p is the tuple (t_i(p)) over the red entries t_i in index order, and the blue column is the same for the blue entries. Define t ≺ t' if stage(t) < stage(t'), or if the stages are equal and key(t) < key(t') lexicographically.

Each stage is finite, so ≺ is a linear order of type ω. A tuple t has stage n ≥ 1 exactly when t ∈ (T_{S_n})^d and some entry of t contains the letter q_{n−1} (the *marker* of t).

**Lemma 4.2 (keys are preserved).** Let e ∈ Std(S, S'), and let u, t ∈ (T_S)^d have keys (computed over S) with key(u) < key(t). Then key(e(u)) < key(e(t)) (computed over S'). PROVED; COMPUTED (check 3(A), §7).

*Proof.* e preserves colour patterns. Suppose the red parts differ, and let p_0 be the least position of S where a red column differs. Every red entry of u agrees with the corresponding entry of t below p_0. At a position v(p) < v(p_0), the columns of e(u) and e(t) are the columns of u and t at p < p_0, so they agree. At a free position q < v(p_0), the bit e(x)(q) of a red entry depends only on x ∩ {s : v(s) < q}, which lies below p_0; so the columns of e(u) and e(t) agree. At v(p_0) the columns are those of u and t at p_0. If the red parts agree, the blue part is the mirror image (positions from the top; a blue bit at a free q depends only on positions above q). ∎

**Lemma 4.3 (the comparison of tuples).** For tuples t of stage n and t' of stage n', write t ⊑ t' if there is e ∈ Std(S_n, S_{n'}) whose level map v satisfies v(q_{n−1}) = q_{n'−1}, and e(t) = t'. Encode t as the word, over the positions of S_n in their order in Q, whose letter at p is (the bits t_1(p), …, t_d(p); the flag p ∈ Λ(t); the flag p = q_{n−1}). Call a position *special* if one of its two flags is 1. Then t ⊑ t' if and only if t and t' have the same colour pattern and there is a strictly increasing map from the positions of t to the positions of t' that preserves letters and hits every special position of t'. PROVED; COMPUTED (check 3(B), §7).

*Proof.* "Only if": let e be as in the definition, with level map v. Condition 1 gives equal bits at p and v(p). The splits of e(t) are the images of the splits of t (Lemma 2.4(a)), so the flag p ∈ Λ(t) is preserved and v(Λ(t)) = Λ(t'). The marker is preserved by the choice of v. So v preserves letters and hits every special position of t'.
"If": let v be such a map. Define e with level map v, as in the proof of Lemma 2.9: put e(z)(v(s)) = z(s) for s ∈ S_n; at a free position p of S_{n'}, a red word z ⊆ S_n gets the bit t'_i(p) if some red entry t_i has t_i ∩ {s : v(s) < p} = z ∩ {s : v(s) < p}, and 0 otherwise. This is well defined: two different red entries t_i, t_l with the same trace below p have a split s_0 ∈ Λ(t) with v(s_0) > p. The entries t'_i, t'_l agree at v(s) for s < s_0 and differ at v(s_0) (letters are preserved). All splits of t' lie in v(S_n), because v hits every flagged position of t'. So λ(t'_i, t'_l) = v(s_0) > p, and t'_i(p) = t'_l(p). Blue is the mirror image. Then e is standard. At v(s) we have e(t_i)(v(s)) = t_i(s) = t'_i(v(s)), because the letters at s and v(s) agree; at a free p we have e(t_i)(p) = t'_i(p) by the definition. So e(t) = t', and v maps the marker to the marker. ∎

**Theorem 4.4 (nice enumeration).** For every enumeration of Q and every d ≥ 1, the order ≺ of Definition 4.1 is a nice enumeration of the G-set T^d ([E] Def. 2.2): for every sequence (w_i) in T^d there are i < j and g ∈ G with g(w_i) = w_j and g(u) ≺ w_j for every u ≺ w_i. PROVED.

*Proof.* Step 0. The tuples of stage 0 (all entries empty) are finitely many. A sequence with infinitely many of them has i < j with w_i = w_j, and g = 1 works. So I assume that every w_i has stage ≥ 1.
Step 1: ⊑ is a well-quasi-order. A tuple has at most |Λ(t)| + 1 ≤ d special positions (Lemma 2.9). Write the word of t as B_0 σ_1 B_1 σ_2 … σ_r B_r, where σ_1, …, σ_r are the letters at the special positions and the B_l are blocks of other letters. By Lemma 4.3, t ⊑ t' if and only if t and t' have the same *type* (colour pattern, r, σ_1, …, σ_r) and each block B_l of t is a scattered subword of the block B'_l of t'. (The special letters must go to special positions in order, since letters are preserved and every special position of t' is hit. Then block l goes into block l.) There are finitely many types, and the alphabet {0,1}^d × {0,1}^2 is finite. By Higman's lemma and [SS] Prop. 2.3, ⊑ is a well-quasi-order.
Step 2: let (w_i) be a sequence. By Step 1 there are i < j with w_i ⊑ w_j. Let e be a witness and g ∈ G an extension of e (F1). Then g(w_i) = w_j. Let u ≺ w_i, with stage n_u ≤ n = stage(w_i). If n_u < n, then u ∈ (T_{S_{n−1}})^d. No entry of u contains q_{n−1}, so no entry of e(u) contains v(q_{n−1}) = q_{n'−1}, and e(u) ∈ (T_{S_{n'−1}})^d has stage < n'. If n_u = n, then key(u) < key(w_i), and e(u) has stage n' (it contains the marker) and key(e(u)) < key(w_j) by Lemma 4.2. In both cases g(u) = e(u) ≺ w_j. ∎

**Corollary 4.5.** PROVED.
(a) [E] Statement 2.5 holds for every d.
(b) A second proof of Theorem 3.3 for fields: Theorem 4.4 and (F4).
(c) The case d = 1 is a nice enumeration of T itself. So T is not an ω-categorical structure without nice enumerations (the question of [IvM] §0, [Iv14] §3).

### 4.4 AZ-enumerations: OPEN

An AZ-enumeration ([Iv14] Def. 0.1) asks for a total self-embedding f : T → T that preserves the order and maps b_i to b_j. The stage order is a natural candidate. Such an f restricted to levels must be an order embedding v : Q → Q that maps the enumeration of Q to a subsequence. So the question contains a labelled AZ-problem for (Q, <) with the enumeration q. The free columns of f must also stay inside the stages. I did not settle this. Theorem 4.4 shows that ACC does not need it. Status: OPEN. (By [E] Prop. 2.4, an AZ-enumeration would give nice orders of T^d; Theorem 4.4 gives them directly.)

---

## 5. Level data: what works and where the naive version breaks

### 5.1 The dictionary

The task asked for G-equivariant data indexed by finite subsets of Q, with values in finite lattices or in modules over finite-dimensional algebras, and with transition maps that form a module over a combinatorial category like OI. Theorems 3.1–3.3 give exactly this:
- *index set*: finite sets S of levels (full pieces T_S), or, up to isomorphism, n ∈ N;
- *data of a submodule W*: Φ(W)(S) = W ∩ Lin_k(T_S^d). It is a k[Aut(T_S)]-submodule of the finite-dimensional module k[T_S^d]; Aut(T_S) is a finite 2-group (Lemma 2.5);
- *transition maps*: the standard embeddings. C' is a labelled version of OI: a morphism [k] → [n] is an order embedding plus, at each new position of gap index j, a label in the finite set {0,1}^{2^j} × {0,1}^{2^{k−j}}. The labels compose by precomposition with the prefix and suffix maps (proof of Lemma 2.7(c)). This is the structure of OI_d in [SS] §7.1, with gap-dependent label sets.
- *the N-part*: it enters only through the finite groups Aut(T_S) and property (F) (Lemma 2.5). No N-submodule lattice is needed.

### 5.2 Break 1: N-orbits do not grade submodules

The task suggested indexing by N-orbits on X^a × Y^b (level configurations). This does not determine G-submodules.

**Example 5.2.** On X^(2), the N-orbits are the sets O_j of pairs with split j, one for each level j ([G] Lemma 1.2(1)). The augmentation kernel W = I(X^(2)) is a G-submodule. Its intersection with each Lin(O_j) is I(O_j). But ⊕_j I(O_j) is the kernel of the map Lin(X^(2)) → Lin(Q), (x, x') ↦ λ(x, x'), and it is strictly smaller than W (W contains (x, x') − (w, w') with different splits). So W is not the sum of its intersections with the N-orbit summands. PROVED.

So data indexed by N-orbits must also record how Aut(Q) glues the configurations (here: a submodule of Lin(Q)). In addition, N has infinitely many submodules on these summands ([G] §8.1). The full pieces do this gluing automatically: a full piece contains every configuration over its levels.

### 5.3 Break 2: the age is not well-quasi-ordered

Indexing by all finite substructures fails: Age(T) has an infinite antichain, so the category of all finite subsets of T with G-maps is not quasi-Gröbner ([E] Thm. 3.3, Cor. 3.5, confirmed in [V1] E-C7–E-C9). The full pieces avoid this for two reasons. (i) They are cofinal, so Theorem 3.1 needs no other objects. (ii) Morphisms between full pieces have a bounded description: a level embedding plus finite labels, up to a finite group. The antichain members A_{σ_r} are subsets of full pieces, not objects; the C_T-module P ↦ k[{copies of A_{σ_r} in P}] is not finitely generated, so it plays no role. This also explains [E] Remark 3.6: wqo of the age is not needed for ACC.

### 5.4 Gröbner versus Ramsey

By Lemma 2.4(d), the standard embeddings are the embeddings that preserve the red and the blue lexicographic orders. These orders are convex (every ball is an interval). Every convex order of a finite substructure is the restriction of the lexicographic orders after a suitable element of N (choose the node flips one node at a time). So C' is the category of full pieces of the convexly ordered expansion of T, which is precompact and not Ramsey ([E] Lemma 3.2, [V1] E-C22, [BHK]). Thus the full-piece category of a non-Ramsey precompact expansion is Gröbner. The Ramsey property is about colourings; the Gröbner property is about a well-quasi-order on morphisms with a compatible well-order. For ACC only the second is needed. PROVED (the statement about C'); the comparison is a remark.

### 5.5 Relation to the skeleton lemma

[D] Thm. 4.3 shows that over F_2 the monomial submodules of Lin(X^a × Y^b) are finitely many. This is consistent with Theorem 3.3 and is not implied by it (Theorem 3.3 gives ACC, not finiteness). The monomial structure of [D] lives in the h-basis; the monomial structure of [SS] lives in the basis of standard embeddings. They are different.

---

## 6. What this gives for finite length

**Proposition 6.1 (submodules are saturated subfunctors).** Call a subfunctor N of M_d *saturated* if M_d(f)^{-1}(N(P')) = N(P) for every morphism f : P → P' of C_T, that is, if M_d/N has no torsion. Then U ↦ Φ(U) is an inclusion-preserving bijection from the k[G]-submodules of Lin_k(T^d) onto the saturated subfunctors of M_d. So FL for Lin_k(T^d) is equivalent to DCC on saturated subfunctors of M_d, that is, to finite length of M_d in the quotient of the category of C_T-modules by the torsion modules. PROVED.

*Proof.* Φ(U) is saturated: if f = g|_P and g(u) ∈ U, then u ∈ U. Conversely, let N be saturated and put U = ∪_P N(P) ⊆ k[T^d] (here P ranges over the full pieces, which are subsets of T). For P ⊆ P', the inclusion is a morphism, so N(P) ⊆ N(P'). The full pieces form a directed family, so U is a subspace. For g ∈ G and u ∈ N(P), g(P) lies in a full piece P', and g(u) ∈ N(P'). So U is a submodule. Clearly N(P) ⊆ Φ(U)(P). If u ∈ U ∩ k[P^d], then u ∈ N(P'') for a full piece P'' ⊇ P, and saturation for the inclusion P → P'' gives u ∈ N(P). So Φ(U) = N. Injectivity is in Theorem 3.1. For the last sentence: the torsion modules (every element is killed by some morphism) form a class closed under subobjects, quotients, extensions and direct sums. (For extensions: if u maps to an element killed by f, then f(u) lies in the torsion submodule and is killed by some f'; so f' f kills u.) So the quotient category exists, and, as for every such class, the subobjects of the torsion-free module M_d in the quotient correspond to the saturated subfunctors. ∎

**Remark 6.2 (the Gröbner method alone cannot give FL).** Let V be a countable vector space over F_2, with G = GL(V). Take as pieces the finite subspaces. The morphisms are the injective linear maps, so C_𝒫 is equivalent to VI over F_2, which is quasi-Gröbner ([SS] Thm. 8.3.1, with R = F_2; over a field every injective linear map is splittable). A d-tuple lies in a subspace of dimension ≤ d, so M_d is finitely generated. So Theorem 3.1 gives ACC for the vector atoms. (This is known: the bit-vector atoms have an AZ-enumeration ([YBK] lines 135–136), which gives nice orders of every V^d by [E] Prop. 2.4, and ACC by [E] Thm. 2.3.) But Lin_{F_2}(V) does not have finite length ([YBK] lines 135–138). So for T, FL needs an argument beyond Theorem 3.3. PROVED (from the cited facts).

**Remark 6.3 (where an FL failure must live).** By Corollary 3.5(f), an infinite chain in Lin_F(T^d) is descending and has unbounded generation degree. In the vector atoms, the descending chain is the chain of powers of the augmentation ideal, and its generation degree grows with the power. In T, the flips destroy the degree ([D] §4.1), and over F_2 there are only finitely many monomial submodules in the h-basis ([D] Thm. 4.3). So a failure of FL needs non-monomial submodules that need more and more levels to be generated. I did not find one. The status of FL for d ≥ 3 is OPEN. With ACC known, [G] Thm. 5.1 can be read as: FL holds if and only if DCC holds for every Lin(X^a) and for every S ⊗ S' of [G] §5.

---

## 7. Computations

All commands run from `/private/tmp/claude-501/s/410463005974/scratchpad/bhk2-code/accN/`. The scripts are mine (pure Python 3). They import the sibling module `tstruct.py`, so they run without `-I`. The partial code from the stopped earlier attempt (tstruct.py, check_factor.py, check_poset.py, check_nice.py) was unverified; I read every function against the definitions of §2 and §4 and reran it. I added check_gen.py and neg_control_gen.py.

1. `python3 check_factor.py big` (15 s). For (k, n) ∈ {(0,0), (0,1), (0,2), (1,1), (1,2), (1,3), (2,2), (2,3), (3,3), (1,4)}: all embeddings T_k → T_n are found by brute force from the definition of R (preservation and reflection of every comparison of two splits). Checked: |Aut(T_k)| = 2^{2(2^k − 1)}; every standard map is an embedding; the standard embeddings are exactly the embeddings that preserve both lexicographic orders; every embedding is e_0 ∘ a in exactly one way; |Emb| = |Aut| · |Std|. Output: ALL OK. Example: k = 2, n = 3: |Emb| = 5120 = 64 · 80. (Lemmas 2.4, 2.5.)
2. `python3 check_poset.py` (3 min). For (k, n, m) ∈ {(0,1,2), (0,2,3), (1,1,3), (1,2,3), (1,2,4), (2,2,3), (2,3,4), (0,2,4)}: the code is injective on Std(k, n) and Std(k, m); f ≤ f' (f' = h f for some h ∈ Std(n, m)) holds exactly when c_f is a scattered subword of c_{f'} (348 160 pairs for (2,3,4)); the key order of Lemma 2.8 is injective and compatible with post-composition for every pair and every h. A control: the naive order (whole letters read from the bottom) is not compatible (for example 1 308 160 violations at (2,3,4)). Output: ALL OK. (Lemmas 2.7, 2.8.)
3. `python3 check_nice.py 1` (7.5 min; also seeds 2 and 3). Positions 0, …, 4 with a random enumeration q. (A) For (n, n') ∈ {(2,3), (2,4), (3,4)} and colour patterns rr, rb, br, bb: every standard embedding T_{S_n} → T_{S_{n'}} preserves the key order (22 834 176 comparisons). (B) For (n, n') ∈ {(1,2), (1,3), (2,3), (2,4), (3,4), (3,5)} and patterns of length 2 and 3: "a standard embedding with v(q_{n−1}) = q_{n'−1} maps t to t'" agrees with the block-Higman criterion of Lemma 4.3 and Theorem 4.4 (5 701 416 pairs, 2544 related). Output for seed 1: ALL OK, enumeration q = [2, 3, 4, 0, 1]. (Lemmas 4.2, 4.3.) The results for seeds 2 and 3 are in §7.1.
4. `python3 check_gen.py 3 3000` (2 s; also seeds 1, 2 with 300 trials). Independent of tstruct.py. For 3000 random tuples (1 ≤ d ≤ 6, up to 8 positions): |Λ(t)| ≤ d − 1, the map e built as in the proof of Lemma 2.9 is consistent, is an embedding by the definition of R, and maps the traces to t. Output: ALL OK, max |Λ| = 5. `python3 neg_control_gen.py`: changing one image bit at a split level is always rejected by the embedding test (500 of 500). (Lemma 2.9.)

### 7.1 Additional seeds of check 3

- seed 2: enumeration q = [2, 1, 3, 4, 0]; (A) True (22 834 176 comparisons); (B) True (5 701 416 pairs, 22 746 related). ALL OK.
- seed 3: enumeration q = [0, 2, 3, 4, 1]; (A) True (22 834 176 comparisons); (B) True (5 701 416 pairs, 38 670 related). ALL OK.

Each seed takes about 7.5 minutes. These checks are finite and test the lemmas on small full pieces only; the proofs in §2 and §4 do not depend on them.

---

## 8. Open questions

1. FL (equivalently, DCC) for Lin_F(T^d), d ≥ 3. By Proposition 6.1 this is a statement about saturated subfunctors of the explicit noetherian C_T-modules M_d. A possible tool is a structure theory of C_T-modules modulo torsion, in the spirit of the "generic category" of FI-modules. Remark 6.2 shows that such a theory must use more than the Gröbner property.
2. Does T have an AZ-enumeration (§4.4)?
3. Theorem 3.1 applies to every structure with a cofinal family of pieces whose embedding category is quasi-Gröbner. Which homogeneous structures in a finite language have such a family? (Q, <) (the category OI), pure sets (FI), T, and the red reduct T_r (the same proof with red words only) do. The Rado graph is a natural test case. For a reduct H ≥ G of T, ACC holds by Corollary 3.5(c), but I did not check property (F) for the H-embeddings of full pieces.

---

## 9. Claims

| id | statement | status | where |
|---|---|---|---|
| C1 | Every embedding T_S → T_{S'} is e_0 ∘ a with e_0 standard and a ∈ Aut(T_S), uniquely; Aut(T_S) is finite of order 2^{2(2^{|S|}−1)}; standard = lex-preserving | PROVED, COMPUTED | Lemmas 2.4, 2.5; §7 item 1 |
| C2 | |C'_k| embeds in the subword order on a finite alphabet, so it is noetherian | PROVED, COMPUTED | Lemma 2.7; §7 item 2 |
| C3 | The key order is an admissible order on |C'_k| | PROVED, COMPUTED | Lemma 2.8; §7 item 2 |
| C4 | M_d is generated by the tuples in T_n^d, n ≤ d − 1 | PROVED, COMPUTED | Lemma 2.9; §7 item 4 |
| C5 | C_T (full pieces, embeddings) is quasi-Gröbner | PROVED | Theorem 3.2 |
| C6 | ACC for Lin_k(T^d), every d, every left-noetherian k | PROVED | Theorems 3.1, 3.3 |
| C7 | T has the ascending chain property of [YBK]; orbit-finitely spanned spaces over T are closed under equivariant subspaces | PROVED (with CITED [YBK] Thm 4.4) | Corollary 3.5(a) |
| C8 | Strictly descending chains have unbounded generation degree | PROVED | Corollary 3.5(f) |
| C9 | The stage order is a nice enumeration of T^d, for every enumeration of Q | PROVED, COMPUTED | Theorem 4.4; §7 item 3 |
| C10 | T has an AZ-enumeration | OPEN | §4.4 |
| C11 | G-submodules are not graded by N-orbits (X^(2)) | PROVED | Example 5.2 |
| C12 | Submodules ↔ saturated subfunctors; FL ⇔ DCC on them | PROVED | Proposition 6.1 |
| C13 | Quasi-Gröbner pieces do not imply FL (vector atoms) | PROVED (from CITED) | Remark 6.2 |
| C14 | FL for d ≥ 3 | OPEN | §6, §8 |
