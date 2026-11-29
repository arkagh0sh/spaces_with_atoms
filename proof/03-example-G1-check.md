# Check of `proof/03-example-G1.md` (example for gap G1)

Checker: adversarial check, 2026-11-29. Status: FINISHED.

[E1] is `proof/03-example-G1.md`. [T] is `proof/01-technique.md`, [G] is `proof/02-gaps.md`, [R] is `proof/04-refutation-nonfree.md`, EV is the paper of Evans. I use the definitions of [T], Definitions 6.1 (switch: (sw1), (sw2), (sw3)) and 6.2 (duo orbit, cog), and of [G], Section 4.1 ((B), (D3), type of a pair, twin pair, slice, partners, MS).

**Scope.** The user decided that no work is done on sharper versions of Conjecture 2.14. This check therefore checks the statements of [E1] as they are written. It proposes no new statement and no new conjecture. I checked every statement that [E1] marks as PROVED, the citations of the Ramsey property, and the computations that a conclusion uses.

**Status marks.** PROVED: I verified a complete argument. CITED: with the place. COMPUTED: with the command and the output.

## 0. Result

I found no false statement and no gap. Every proof that [E1] marks as PROVED is complete. Some sentences need a more precise wording (nits N1 to N7, Section 9). None of them changes a statement or a step.

| # | Claim of [E1] | Verdict | Note |
|---|---|---|---|
| 1 | Proposition 1.1 (G1 for v iff v in Cog_F(Q)) | correct | Section 1.1. S12 is CITED (EV). |
| 2 | Proposition 1.2 (parameters come for free) | correct | Section 1.2. R, Λ and Step 3 verified. |
| 3 | Corollary 1.3 | correct | No proof is written; it is one line (Section 1.3, nit N1). |
| 4 | Lemma 1.4 (one G_T-orbit is enough) | correct | Section 1.4. |
| 5 | Lemma 3.1 (age, strong amalgamation, (H1), extension property, (B), (D3), orbits) | correct | Section 2.1. Nit N2. |
| 6 | Lemma 3.2 (no free amalgamation, no unrelated distance) | correct | Section 2.2. |
| 7 | Lemma 3.3 (twin pairs, duo orbits (t1)-(t3)) | correct | Section 2.3. Both directions verified. |
| 8 | Lemma 3.4 (m = 1) | correct | Section 2.4. |
| 9 | Lemma 3.5 (neutral distances) | correct | Section 2.5; also COMPUTED independently. |
| 10 | Theorem 3.6 (BLin_F(Q) = Cog_F(Q) in U) | correct | Section 3.1. Every new point checked. |
| 11 | Remark 3.7 (only positions below m) | correct | Section 3.2. |
| 12 | Lemma (M) and Proposition 3.8 (one G_T-orbit) | correct | Section 3.3. Nits N3, N4. |
| 13 | Corollary 3.9 (W = W^ in U, length 2^d) | correct | Section 3.4. |
| 14 | Proposition 3.10 (v_8 as 8 cogs) | correct | Section 3.5; also COMPUTED independently. |
| 15 | Section 3.6, box vector of degree 3 | correct | Section 3.6. |
| 16 | Remark 3.11 (triangle-defined classes with neutral colours) | correct | Section 3.7. Nit N5. |
| 17 | Section 3.7 (no neutral set for δ >= 5) | correct | Section 3.8; also COMPUTED for δ <= 8. |
| 18 | Lemma 4.1 (facts on U_n) | correct | Section 4.1. Nit N6. |
| 19 | Lemma 4.2 ([G] Lemma 4.1 for U_n) | correct | Section 4.2. |
| 20 | Theorem 4.3 (main step and claim for U_n) | correct | Section 4.3. |

**Ramsey citations.** Both are correct (Section 5). Theorem 13 of the memoir of Nguyen Van Thé covers exactly the class K of all finite metric spaces with distances in {1, 2, 3, 4} with all linear orders. The parameters for Aranda et al. satisfy all conditions that the cited theorems need.

**Computations.** I reran three commands of [E1]; the outputs agree with [E1] (Section 6.1). An independent program (`examples/checkg1_neutral.rs`, standard library only) confirms Lemma 3.5, Lemma (M), Section 3.7 for δ <= 8, and Proposition 3.10 (Section 6.2). No main conclusion of [E1] depends on a computation: Theorem 3.6, Corollary 3.9, Proposition 3.10 and Theorem 4.3 are proved by hand, and they do not use the Ramsey property.

---

## 1. Section 1 of [E1]

### 1.1 Proposition 1.1. Verdict: correct.

*If v is in Cog_F(Q):* u = 0 works. Then u − v = −v is in Cog_F(Q), and the condition on the tuples of u is empty.

*If the conclusion of G1 holds:* I compared it with [T], Lemma 6.13, for U = Cog_F(Q).
- The S12 hypothesis of Lemma 6.13 gives f invariant under the stabiliser of S and of the atoms of v. Since T contains S and the atoms of v, f is G_T-invariant. This is what the proof of Lemma 6.13 uses.
- Hypothesis (i): for (a, b(a)) in a duo orbit, the mixed tuples lie in Q, and cog(a, b(a)) lies in Cog_F(Q) = U.
- Hypothesis (ii) is word for word the condition of G1.
So v is in Cog_F(Q). The stronger form: if the hypotheses of [G], Lemma 4.3 hold for u, then u is in Cog_F(Q), so v is. Conversely u = 0 satisfies them vacuously (any z\* outside S). S12 for G_S is CITED (EV Corollary 1.5 with Theorems 1.7 and 1.8); I did not check EV.

### 1.2 Proposition 1.2 (parameters come for free). Verdict: correct.

I checked each step.
- *P does not depend on a.* All tuples of Q have the same cuts in S, because G_S fixes S and preserves the order.
- *Step 1.* If t = g(a ⊔ s) has the entries of S at the positions P, then g maps the increasing tuple s to s. So g fixes S pointwise, g is in G_S, and the rest of t is g(a), which is in Q. So R is a well defined linear map into Lin_F(Q).
- *Step 2.* The switch (s'; π_1, ..., π_k) of the k-tuple s over D exists by [G], Lemma 1.1 with the empty parameter set (checked correct in `proof/02-gaps-check-B.md`). π_p fixes D minus {s_p}, so π_K fixes all atoms of u, and π_K(s) = s^K has s'_p at the positions p in K. Since s'_p ≠ s_p, the tuples s^K are distinct.
  (a) Only K = ∅ gives tuples with S at the positions P. So R(Λ(u)) = R(ιu) = u.
  (b) For a position i outside P (position i' of a): del_i(ιu) = ι'(del_i' u), where ι' adds s to an (m−1)-tuple. del_i commutes with π_K. So del_i(Λ(u)) = Σ_K (−1)^|K| π_K ι'(del_i' u) = 0. For m = 1, del_i' u is the sum of the coefficients, which is 0. For the position of s_p: deletion maps the tuples for K and for K Δ {p} to the same tuple, with opposite signs. So del_i(Λ(u)) = 0. Thus Λ(u) is in BLin_F(Q').
- *Step 3.* U^ is non-zero by (a) and lies in BLin_F(Q') by (b), because BLin_F(Q') is Aut(A)-invariant. [T], Lemma 6.5 (with the empty parameter set) gives Cog_F(Q') ⊆ U^. So U^ = BLin_F(Q').
  *Claim R(U^) ⊆ U.* U^ is spanned by the vectors g Λ(u). The tuple g π_K(a ⊔ s) has g(s^K) at the positions P. Since g is injective and the s^K are distinct, g(s^K) = s for at most one K. For that K, g π_K is in G_S, and R(g Λ(u)) = (−1)^|K| Σ_a u(a) g(a) = (−1)^|K| (g π_K)(u), because π_K fixes every tuple of u. Since U is G_S-invariant, this lies in U. Every image tuple g(a) = (g π_K)(a) lies in Q.
- *Step 4.* For w in BLin_F(Q): Λ(w) ∈ BLin_F(Q') = U^, and w = R(Λ(w)) ∈ U. With U = Cog_F(Q), which is non-zero by [G], Lemma 1.1, this gives BLin_F(Q) = Cog_F(Q).

I also tested the statement by hand for k = 0 (Λ = ι, trivial) and for m = 1, k = 1 (Λ(u) = ιu − π(ιu); R picks the first term). No problem.

### 1.3 Corollary 1.3. Verdict: correct.

[E1] writes no proof. The proof is one line: by the criterion ([G], Section 1.2, checked in `02-gaps-check-B.md`), the claim for all d <= d_0 gives BLin_F(Q') = Cog_F(Q') for every Aut(A)-orbit Q' of length k + m <= d_0; Proposition 1.2 gives MS(S, m). The primitivity statement follows from MS(S, 1) and [G], Section 6, item 1 (which needs (H1)).

### 1.4 Lemma 1.4. Verdict: correct.

u = v + (u − v) is balanced, because v and u − v are. f is G_T-invariant (as in 1.1). f(u) = f(v) ≠ 0, but f(u) = c · Σ_a u(a), and Σ_a u(a) = 0 for a balanced vector with m >= 1. This is a contradiction.

---

## 2. The structure U (Section 3.1 of [E1])

### 2.1 Lemma 3.1. Verdict: correct.

(a) I checked the amalgam d(x, y) = min(4, min_b (d(x, b) + d(b, y))) for all triangles that meet both sides: (x, y, b) in all three directions, (x, x', y) in all three directions, and symmetrically (x, y, y'). Every case is as in [E1]. The new distances are in {2, 3, 4} (in {4} if B_0 is empty). The order exists by [R], Lemma 3.1. The amalgam is strong.
(b) [R], Lemma 3.2 (a), (c): K is closed under isomorphism and substructures, has every finite size and strong amalgamation.
(c) The new point y with distances f and cut c: c is a cut, so the order is linear; every triangle with y is metric because f is a Katetov function. [R], Lemma 3.2 (b) embeds it over X.
(d) (B) holds. (D3): a structure in the language is in K if and only if conditions on at most three points hold (irreflexivity, exactly one D_r per pair and symmetry, totality and transitivity of <, metric triangles).
(e) holds for tuples with distinct entries (nit N2), by (B) and homogeneity.

### 2.2 Lemma 3.2. Verdict: correct.

(a) (4, 1, r) is not metric for r <= 2; (1, 1, r) is not metric for r >= 3. (b) For r >= 3: the triangle (z', z, x) is (r, 1, 1). For r <= 2: y exists because (3, 1, 4) is metric (f(z) = 3, f(x) = 1, d(z, x) = 4); the triangle (z', x, y) is (4, r, 1), not metric.

### 2.3 Lemma 3.3. Verdict: correct.

*Only if.* x_i with d(x_i, a_i) = 1 exists by Lemma 3.1 (c). The switch over D = S ∪ a ∪ {x_i} gives d(b''_i, x_i) = 1, so d(a_i, b''_i) <= 2. By (sw1) and (sw3), π_i fixes every point of S, a, b'' other than a_i and b''_i; this gives (t2) and (t3). The element of G_S that maps (a, b) to (a, b'') fixes S ∪ a, so (t1) to (t3) transfer from b'' to b.
*If.* The function f for b''_i is a Katetov function: for {a_i, x} the triple (d(a_i, b_i), d(a_i, x), d(a_i, x)) is metric because d(a_i, b_i) <= 2 <= 2 d(a_i, x). I checked that σ_i preserves distances: for p in D_i by the choice of b''_i; for b''_j with j > i, d(b''_i, b''_j) = d(a_j, b''_i) = d(a_i, a_j) = d(a_i, b''_j). σ_i preserves the order: no point of D_i lies strictly between a_i and b''_i; if a later b''_j were strictly between them, then a_i or b''_i (both in D_j) would lie strictly between a_j and b''_j, which is excluded by the choice of b''_j. So (sw1) to (sw3) hold.
*Determination.* (t2) gives all distances on S ∪ a ∪ b (d(b_i, b_j) = d(a_i, b_j) = d(a_i, a_j)). (t3) gives the order: b_i is on the side of a_i of every point of S ∪ a other than a_i; and b_i < b_j for i < j, because b_j < b_i would put b_j strictly between a_i and b_i. So (a, b'') is in the G_S-orbit of (a, b).
Pairs in a duo orbit always have 2m distinct entries, by (sw2) and because b_j is outside D ⊇ a. So the restriction in (b) loses nothing.

### 2.4 Lemma 3.4. Verdict: correct.

The function f (f(s) = d(x, s), f(x) = f(y) = 2) is a Katetov function; for {y, s} the triple is (2, d(x, s), d(y, s)) with d(y, s) = d(x, s). The point z directly above x has the type of x over S. (x, z) and (y, z) are twin pairs by Lemma 3.3 (a).

### 2.5 Lemma 3.5. Verdict: correct.

I checked all cases by hand. COMPUTED independently (Section 6.2): the program checks (n1), (n2), (n3) for all triples, and finds that N = {2, 3} is the only set with (n1) and a map ν with (n2) for δ = 4, and that ν is unique there.

---

## 3. The main step in U (Sections 3.2 to 3.7 of [E1])

### 3.1 Theorem 3.6. Verdict: correct.

I checked the induction, the use of [G], Lemmas 4.1 to 4.3 (whose hypotheses (H1), (B), (D3) and MS(S ∪ {z}, m − 1) hold), and every new point.

*One replacement.* The function f on S ∪ A covers all pairs: {w, w'} (a triangle with y), {y, w} by (n3), {y, x} and {x, x'} by (n1), {x, w} by (*). The point y'' directly above y in S ∪ A has the cut of y in S and the side of y with respect to every partner. So (i) of [G], Lemma 4.1 holds, and (ii) holds by Lemma 3.3 (a) with d(y, y'') = 2. Since y has one position and y'' is new, the support of u' is the support of u with y replaced by y''; so unique positions and the partner relation are kept.
*Round 1.* (*) holds by (n2) applied to the triangle (y, x, w). After the round, the distance of two non-partners was set at the later of their two treatments, to a value ν(·) in {2, 3}.
*Round 2.* I checked (*) in all cases: w in S with j = k and j ≠ k; w in P with x and w partners (j = k and j ≠ k; then j, k, l are distinct for (Q1)) and not partners (then also the case j = l is covered, by (n1)). After the round, non-partners have the distance N(j, k), because N is symmetric.
*Merging.* I checked all six kinds of pairs of the function f, including {y, z} for non-partners: (q(k, m), 2, ν(q(k, m))) is metric by (n3) and then (n2) applied to the entry q(k, m). Every atom at position k lies below s^+, because γ_k ⊆ γ_m. So z\* lies in the cut γ_m of S and above all atoms. (i) and (ii) of [G], Lemma 4.3 hold.

### 3.2 Remark 3.7. Verdict: correct.

After round 1, two non-partners have the distance 2 or 3 if one of them is below m, and this is kept in round 2. So g has values in {2, 3}. (*) for x at position m is a triangle of U. In the merging, the triple for non-partners y, z is (q(k, m), 2, d(y, z)) with d(y, z) in {2, 3}, metric by (n1).

### 3.3 Lemma (M) and Proposition 3.8. Verdict: correct (nits N3, N4).

Lemma (M): the two inequalities of the proof are correct; COMPUTED independently on all configurations with |S| <= 3 (Section 6.2).
Proposition 3.8, Stage 1: I read the invariant as "every moved atom is outside T, and it lies above every point of T and above every unmoved atom that lie in its cut of S" (nit N3). With this reading c is a cut of D: the removed points (moved atoms in γ_k) lie above every other point of D below s^+. y'' lies in the cut γ_k of S. Partners above k are moved and lie above y'' (in γ_k by the invariant, in a higher cut because they lie above s^+). Partners below k are unmoved and lie below y''. The invariant is kept. After stage 1 the cut in T of an atom depends only on its position.
Stages 2 and 3: all Katetov conditions hold as written; in stage 3 the triple of {t, y} is (M_k(t), 2, d(y, t)) with two entries in {2, 3}. At the end all atoms at one position have the same type over T, and Lemma 3.1 (e) with the parameter set T gives one G_T-orbit (the atoms are outside T).

### 3.4 Corollary 3.9. Verdict: correct.

Theorem 3.6 gives the hypothesis of [T], Proposition 6.9 for every d. Switches exist (Lemma 3.3, direction "if", or [G], Lemma 1.1), so [T], Corollary 6.14 gives the length 2^d.

### 3.5 Proposition 3.10. Verdict: correct.

By hand: the path metrics of windows A and B have diameter 4, and the edges at E_j and y create no shortcut between the c_i (a path through y has length at least 4). The order makes every pair {c_i, c_(i+1)} the pair (c_even, c_odd). So v_8 = Σ_j ((c_2j, c_2j+1) − (c_2j, c_2j−1)). The sums of the A_j and of the B_j are v_8 − v' and v'. I checked (t1) to (t3) of Lemma 3.3 (b) for all eight pairs in both windows, including j = 0 (c_(−1) = c_7) and j = 3 (E_4 = E_0).
COMPUTED independently (Section 6.2): the same identity over Z, the same distances (1, 2) and (2, 2), and (t1) to (t3).

### 3.6 Box vector of degree 3 (Section 3.6). Verdict: correct.

The eight triples of the vector are increasing, so the two points of each position lie between the points of the neighbouring positions. Each term of the expansion of the product of (x_i − w_i) + (w_i − x'_i) is cog(p, q) with p_i, q_i in {x_i, w_i} or {w_i, x'_i}. p and q lie in Q (all distances between positions are 2), and (t1) to (t3) hold (d(p_i, q_i) = 2, all other distances 2, w_i between x_i and x'_i). The window is metric (all triangles are (2, 2, c) with c <= 4).

### 3.7 Remark 3.11. Verdict: correct (nit N5).

I went through the places that [E1] lists, with "in 𝒯" for "metric" and e for the distance 2.
- Lemma 3.1 (b) to (e): strong amalgamation gives the Fraïssé limit and (H1) ([R], Lemma 3.2); the class is defined by conditions on at most three points, so (B), (D3) and the extension property hold.
- Lemma 3.3, direction "if", with e in place of d(a_i, b_i): the only new triple is (e, c, c), in 𝒯 by (n3).
- Lemma 3.4 with z also for twins: triples (e, c, c) and (e, e, c), in 𝒯 by (n3) and (n1).
- Theorem 3.6: every check uses only (n1), (n2), (n3), (Q1) to (Q3) and the symmetry of N. ν need not fix N (nit N5).
The examples (a), (b), (c) satisfy (n1) to (n3); for (b) every triple (2, b, c) with b, c in {1, 2, 3} is metric.

### 3.8 Section 3.7 (no neutral set for δ >= 5). Verdict: correct.

(n1) for (n, n, δ) gives n >= 3; (n2) for (1, 1, 1) gives ν(1) <= 2; but ν(1) is in N. COMPUTED independently for δ = 5, ..., 8 (Section 6.2: no set N exists). The remark that a twin pair has distance at most 2 for every δ is correct: the "only if" proof of Lemma 3.3 (b) uses only a point at distance 1. The rest of Section 3.7 is marked OPEN and makes no claim.

---

## 4. The structures U_n (Section 4 of [E1])

### 4.1 Lemma 4.1. Verdict: correct (nit N6).

(a) New distances of the amalgam are at least 2, so every clique lies in B_1 or in B_2.
(b) Both directions are correct; the "only if" direction holds because the realising point and X form a substructure of U_n.
(c) *If:* a clique of n − 1 points at distance 1 from b''_i avoids a_i and would give an n-clique with a_i. *Only if:* I checked the function for e_j: it is a Katetov function (the map c ↦ min(4, 1 + c) is 1-Lipschitz, and the values at a_i, e_l are 1 with all mutual distances 1), and its points with value 1 are a_i, e_1, ..., e_(j−1), at most n − 2 points. π_i fixes the e_j, so d(a_i, b''_i) = 1 would give an n-clique.
(d) The function for z is clique-free: its points with value 1 are the points s of S with d(x, s) = 1.

### 4.2 Lemma 4.2. Verdict: correct.

The three-point argument of [G], Step 2 shows that Y is an ordered metric space. The three cases for an n-clique N of Y are complete. In the third case d(z, \*) = d(z, z') = 2 by Lemma 4.1 (c). Steps 1, 3, 4, 5 of [G], Lemma 4.1 do not use (D3); I confirmed this against the text of [G] and `proof/02-gaps-check-A1.md`.

### 4.3 Theorem 4.3. Verdict: correct.

All twin pairs of the proof have distance 2. *One replacement:* the points with f = 1 lie in S ∪ P, where f is the distance to y. *The point z\*:* two atoms of a clique N have distance 1, so they are partners (non-partners have distance 2 or 3 after round 2, also at equal positions, where N(k, k) = 2); the map to a fixed tuple a is injective and preserves the distance 1, and the image with a_m is a clique of U_n; so |N| <= n − 2. *Proposition 3.8:* the values at T' are 2 or 3 in stages 2 and 3. All checks hold.

---

## 5. The Ramsey citations

**U (CITED, correct).** I read the saved copy of arXiv:0804.1593v2 (`scratchpad/agents/e1/dl-nvt/nvt.txt`), lines 2307 to 2321 (page 48): "For S ⊂ ]0, +∞[, let M^<_S denote the class of all finite ordered metric spaces with distances in S. Theorem 13 (Nešetřil [63]). Let T ⊂ ]0, +∞[ be closed under sums and S be an initial segment of T. Then M^<_S has the Ramsey property. It follows that in particular, the classes ... M^<_(ω∩]0,m]) with m > 0 in ω are Ramsey." The definition of the Ramsey property (lines 219 to 224) is the usual one for classes of ordered structures, and "ordered metric space" means a metric space with an arbitrary linear order. With T = {1, 2, 3, ...} and S = {1, 2, 3, 4} this is K. So the citation covers the distance set {1, 2, 3, 4} with free linear orders. I did not do a new web search; the file header names arXiv:0804.1593v2, and the statement agrees with what I know of the literature (Nešetřil 2007; Nguyen Van Thé 2010).

**U_n (CITED, correct).** I read the saved copy of arXiv:1707.02612v7 (`scratchpad/agents/e1/dl-mhg/mhg.txt`): Definition 1.6 (lines 414 to 422), Definition 3.1, Theorem 3.2, Definition 3.2, Theorem 3.3 (lines 679 to 757), Definition 4.1 (line 771), Theorem 4.19 (line 1659), Theorem 5.3 (line 1749). "Free orderings" means all linear orders (Theorem 1.1 and line 328). I checked the parameters.
- (4, 1, 4, 14, 13): acceptable (1 <= 1 <= 4 <= 8; 9 <= 13, 14 <= 14; C_0 even, C_1 odd). Definition 1.6 forbids nothing for distances <= 4: an odd perimeter is at most 11 < 13, an even one at most 12 < 14, and an odd triangle with shortest side 1 has the form (1, c, c) with perimeter at most 9 < 2K_2 + 2 = 10. Case (III): C = 13 > 9, K_1 + 2K_2 = 9 >= 7, 3K_2 = 12 >= 8, K_1 + 2K_2 ≠ 7, C' = C + 1. Primitive: (4, 4, 1) is allowed and C_0, C_1 >= 10.
- (4, 2, 4, 14, 13) for n = 3: the condition p > 2K_1 = 4 forbids exactly the odd perimeter 3, that is (1, 1, 1). Case (III): C = 13 > 10, K_1 + 2K_2 = 10 >= 7, 3K_2 >= 8, C' = C + 1. Primitive as before.
- n >= 4, S = {K_n}: K_n is a (1, δ)-space. Definition 3.2: C_1 = 13 > 9; K_n has at least 4 points and only the triangle (1, 1, 1), which K_1 = 1 allows. Theorem 3.3: admissible; C = 13 ≠ 2δ + 1; in case (III), K_1 ≠ δ and C ≠ 2δ + 2.
I did not read the proofs of these theorems.

**Use.** The Ramsey property is used only in Proposition 1.1, Lemma 1.4, the second proof via Proposition 3.8, and the status "Evans" of the program. The value `true` of `is_ramsey` in `examples/gap1_metric.rs` (lines 180 to 195) cites these theorems correctly.

---

## 6. Computations

### 6.1 Reruns of three commands of [E1]

All in `/home/user/spaces_with_atoms/experiments/local-coefficients` (binary already built; `cargo build --release --example gap1_metric` reported "Finished"). Outputs in `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/agents/e1check/`.

1. `RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gap1_metric primitive 2`
```
ordered metric space with distances 1..4 | primitive on tuples of length 2: true (4 orbits, at most 1267 orbitals, 85.5 s)
```
Agrees with [E1], Section 6.1. This is the only evidence for (H2) of length 2. I did not check `primitive_on_tuples` in `src/`.

2. `RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gap1_metric octagon 3`: the output agrees line by line with [E1], Section 6.2, except the times (21.8 s and 17.9 s). In particular: "balanced vectors in S: dimension 1 | v_8 balanced: true | combinations of cogs inside S: dimension 0"; window A with the four cogs: "v_8 is such a combination: true"; window A with the (2, 2) cog alone: "false"; window B with the (2, 2) cog: "true"; "status Evans".

3. `RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gap1_metric proof2 2 7 60 graph 1`
```
| 4 | 60 | 14 | 9 | 14 | 0 | 21 | 0.0 |
total: instances 240 | balanced space not zero 58 | certificate by the window of the proof 58 | not certified 0
```
Agrees with [E1], Section 6.4. I checked in the source (lines 546 to 562 and 1200 to 1211) that `run` and `proof2` draw the structures with the same generator and seed. So the three undecided instances of `run 2 2 7 60 graph 1` (orbit with the distance 4, local dimension 5) are among the 14 certified instances.

### 6.2 Independent program

`examples/checkg1_neutral.rs` (new file; standard library only; it shares no code with `gap1_metric.rs`). Build: `cargo build --release --example checkg1_neutral`. Commands and output:

`./target/release/examples/checkg1_neutral neutral 8`
```
delta 3 | N = [2] | (n1) true | allowed nu(a) for a = 1..delta: [[2], [2], [2]] | e with (n3): [2]
delta 3 | N = [2, 3] | (n1) true | allowed nu(a) for a = 1..delta: [[2], [2], [2, 3]] | e with (n3): [2]
delta 3 | number of sets N with (n1) and a map nu with (n2): 2
delta 4 | N = [2, 3] | (n1) true | allowed nu(a) for a = 1..delta: [[2], [2], [3], [3]] | e with (n3): [2]
delta 4 | number of sets N with (n1) and a map nu with (n2): 1
delta 5 | number of sets N with (n1) and a map nu with (n2): 0
delta 6 | number of sets N with (n1) and a map nu with (n2): 0
delta 7 | number of sets N with (n1) and a map nu with (n2): 0
delta 8 | number of sets N with (n1) and a map nu with (n2): 0
Lemma 3.5 for nu(1) = nu(2) = 2, nu(3) = nu(4) = 3: true
```
`./target/release/examples/checkg1_neutral lemma_m` (all S ∪ {a_k} and S ∪ {t} metric, |S| <= 3)
```
Lemma (M), |S| = 0: configurations 1 | failures 0
Lemma (M), |S| = 1: configurations 16 | failures 0
Lemma (M), |S| = 2: configurations 690 | failures 0
Lemma (M), |S| = 3: configurations 82118 | failures 0
```
`./target/release/examples/checkg1_neutral octagon`
```
window A | maximal distance 4 | octagon metric on c_0..c_7: true | all mixed tuples in Q_1: true | (t1)-(t3) for the 8 pairs: true | v_8 = sum of the 8 cogs over Z: true | distances (d(a_1,b_1), d(a_2,b_2)): [(1, 2), (1, 2), (1, 2), (1, 2), (2, 2), (2, 2), (2, 2), (2, 2)]
window B | maximal distance 4 | octagon metric on c_0..c_7: true | all mixed tuples in Q_1: true | (t1)-(t3) for the 8 pairs: true | v_8 = sum of the 8 cogs over Z: true | distances (d(a_1,b_1), d(a_2,b_2)): [(2, 2), (2, 2), (2, 2), (2, 2), (2, 2), (2, 2), (2, 2), (2, 2)]
```

### 6.3 Do the conclusions follow from the computations?

- The main results do not depend on computations. The tables of Section 3.6 and the simulations of [E1] are tests.
- "Counterexample 0" and "Certificate" need no assumption (beyond the correctness of the crate, which I did not check).
- The status "Evans" needs EV Theorem 2.8 and the Ramsey property of U (or of U_4). The Ramsey property is correctly cited (Section 5). [E1] says the status is "not conditional"; it is conditional on EV (CITED) and on the crate. No conclusion of [E1] rests on an "Evans" status.
- The claim that the three undecided instances are exact follows from the `proof2` certificates (rerun above), and anyway from Theorem 3.6.
- (H2) of length 2 for U is COMPUTED only. It is not used by any proof of [E1]; it is needed only to say that U satisfies the hypotheses of R4 for d = 2. Since the claim holds for U for every d, R4 holds for U in any case.

---

## 7. Points of special care of the task

1. *Proposition 1.2.* R is well defined (Step 1), Λ(u) is balanced and R(Λ(u)) = u (Step 2), and R(U^) ⊆ U (Step 3) because at most one K satisfies g(s^K) = s and then g π_K lies in G_S. Correct.
2. *Facts on U.* Strong amalgamation: correct. (H1): correct. (H2): length 1 PROVED (Lemma 3.4), length 2 COMPUTED (rerun). Ramsey: the cited theorem covers {1, 2, 3, 4} with free linear orders.
3. *New points.* I checked every new point of Lemmas 3.3, 3.4, 4.1, Theorem 3.6, Remark 3.7, Proposition 3.8 and Theorem 4.3: each gives a metric space (all triangles), has the required types to S and to the partners (distances and sides of the order), and forms a twin pair (distance 2 and the type of the old point over S). In U_n each function is clique-free.
4. *Computations.* See Section 6.3.

---

## 8. What I did not check

- The proofs of the cited Ramsey theorems, and EV (S12, Theorem 2.8).
- The library under `src/` (method A, `window_trace`, `run_instance`, `primitive_on_tuples`). I read only the parts of `gap1_metric.rs` named above (`admits`, `is_ramsey`, `twins`, `cogs`, and the structure generation of `run` and `proof2`).
- The commands of [E1] other than the three reruns, and the simulations `merge` and `stages`.
- Section 5 of [E1] (its recheck of [G], Lemmas 4.1 to 4.3). These lemmas were checked independently in `proof/02-gaps-check-A1.md` (verdict: correct). I used their statements.
- The commentary that [E1] does not mark as PROVED (the "Meaning" after Lemma 3.2, the table in Section 3.7, the expectation on δ >= 5).

## 9. Nits (wording; no change of a statement or a step)

- **N1** (Section 1.2, the sentence after Corollary 1.3). "G1 for all (S, m) with |S| + m <= d is equivalent to the claim for all degrees up to d": G1 has m >= 2, so the direction from G1 to the claim also needs MS(∅, 1). It follows from (H2) for length 1, which is a hypothesis of G1 ([G], Section 6, item 1). Corollary 1.3 has no written proof (Section 1.3 above gives it).
- **N2** (Lemma 3.1 (e)). The criterion is for tuples with distinct entries (otherwise the map need not be well defined). All uses have distinct entries.
- **N3** (Proposition 3.8, Stage 1). The invariant must read "above every point of T and every unmoved atom that lie in the same cut of S". Read literally ("above every point of T") it is false, since a moved atom lies below s^+, which is in T.
- **N4** (Proposition 3.8, general step). "(y, y'') is a twin pair over S" also needs that y'' lies in the cut of y in S; the next sentence of [E1] makes this a condition, and every stage satisfies it.
- **N5** (Remark 3.11). ν is not required to fix N, so the sentence "ν does not change this distance" of round 1 does not transfer. It is not needed: the colour of two non-partners is set at the later of their two treatments and lies in N.
- **N6** (Lemma 4.1 (c), "only if"). The points e_1, ..., e_(n−2) are needed for every position i, and all of them go into D. The point x_i of Lemma 3.3 (b) is then not needed (e_1 has distance 1 to a_i).
- **N7** (Section 3.1). "(H2) for the lengths 1 and 2 (PROVED and COMPUTED)": length 2 is only COMPUTED.
