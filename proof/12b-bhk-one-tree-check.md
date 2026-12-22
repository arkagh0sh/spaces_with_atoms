# 12b-check. Check of `12b-bhk-one-tree.md` (finite length for one tree)

> **Note (2026-12-22).** Part 1 is §2 of the round-3 check `round3/V1-one-tree-check.md`. Part 2 is §4 and the start of §5 of the round-4 check `round4/V1-mixed-odd-check.md`. Both are without changes. **Verdict: Theorem 3.6 is correct after one repair (REPAIRED).** Part 1 accepts Step 2 of Theorem 3.5. Part 2 finds a gap there that Part 1 missed (item (d) of §2.4), and confirms the repair. `12c-bhk-fl-odd.md` §3 proves the repair again, and `12c-bhk-fl-odd-check.md` confirms that proof. Short names in brackets such as [G] or [fpmix]: see `12-bhk.md` §7. Paths that start with `proof/12-bhk/`, `round1/`, ..., `round5/` or `code/` are paths in the archive `proof/12-bhk-archive.tar.gz`. Paths in a session scratchpad no longer exist.

---

# Part 1. The round-3 check

## 2. flrall: route (a), Theorem 3.6 (FL_r over every field)

### 2.1 Lemma 3.1 (fibres), Lemma 3.2 (N-transitivity). CONFIRMED.

The balls o_{m_i}(y_i) are pairwise disjoint: if o_{m_i}(y_i) and o_{m_j}(y_j) met, one would contain the other, say y_i in o_{m_j}(y_j), and then lambda(y_i, y_j) > m_j >= lambda(y_i, y_j). Lemma 3.2 is [G] Lemma 1.2 for atoms; the induction step uses flips at levels d > mu, and each prefix differs from every placed atom at a level <= mu. Correct.

### 2.2 Lemma 3.3 (cherry lemma). CONFIRMED.

I checked the claim "for i not in J, o_{m_i}(y_i) is a function of the generators and the split levels" in its three cases (S_i meets J; S_i = {k} with k not in J, then {i, k} is a J^c-cherry; S_i has at least two leaves outside J, then a deepest internal node below S_i gives a J^c-cherry inside S_i). The count a' = |J| + #cherries <= |J| + |J^c|/2 < a is right. The map from the orbit of (generators read as leaves, the a - 1 split levels, L) onto Sigma_J is G-equivariant, because o_m(z) and "the sibling at m" are defined by formulas in z and m. So Lin(Sigma_J) is a quotient of a summand of Lin(X^{a'} x Lambda^{c+a-1}). G_J(Sigma) is the submodule of Lin(Sigma_J) = (+)_{(s_0,L)} (x)_{j in J} Lin(o_{m_j}(s_0)) where every leaf j in J is differenced in its ball. Correct.

### 2.3 Positions and Lemma 3.4 (char 2 recursion). CONFIRMED.

The spans "max E >= l" and "max E > l" are the spans of the pairs with split >= l and > l ([G] Lemma 2.1), so the position filtration is G-stable. I re-derived the char-2 isomorphism "at l" = Lin(R_l(o)) from the flip formula: for a flip at level j < l the two sides change by the same formula, at j = l the coefficient c = -2 vanishes and the flip fixes the balls, above l the new terms have a higher position. Flips at levels <= m_i or with other prefixes move the whole ball o_{m_i} and act in the same way on both sides. The refinement inside I(R_l(o)) gives gap balls below l'' <= l (the quotient "split in (l''', l'') modulo split >= l''" is isomorphic to (+)_{o'} I(R_{l''}(o'))), lower signed balls, or the coarse factor F.

One imprecision, no error: in a (K2) piece the factor of a leaf in J can come from the char-2 recursion, so it is a subquotient of Lin(R_l(o)) and not literally "cut out by spans of pairs with split >= or > a relevant level". Lin(R_l(o)) is a quotient of Lin(o) by a G-stable family (truncation at the relevant level l). So the piece is still a subquotient of Lin(Sigma_J), and the conclusion of (K2) holds.

### 2.4 Theorem 3.5 (fully deep pieces). CONFIRMED.

I checked each step by hand.

*Step 1.* For E inside (m_i, t) and the flip at level t with prefix pi_0 u pi', the words pi_0 u S of h_E move exactly when S = pi'. So (phi - 1) h_E = -(-1)^{|pi'|} [pi' subset of E] r_{t, pi'}. For a gap ball below l and t < l the same holds for the words read as closed balls at l. Correct.

*Step 2.* (a) Deep leaf or gap ball: the terms with E_i containing pi_i have max E_i = M_i, and maximality leaves only E_i = pi_i. A term whose gap ball sits below a marker l(L') <= t_i is fixed by the flip, so 1 - phi kills it. (b) Signed ball: I recomputed (phi - 1) h_E = -2 (-1)^{|pi_i| - 1} eps_{B(M_i, P_i)} if pi_i minus {M_i} is a subset of E. A term at a lower signed level l' goes to terms with max = M_i > l', which are 0 in the piece. (c) Terms on other skeleta: each phi_i moves only words inside the ball o_{m_i}(s_0) and keeps them there, and these a balls are pairwise disjoint. So a tensor of atoms survives only if each ball contains exactly one coordinate; then the coarse skeleton is s_0.sigma, and the argument "an order-preserving self-map of a finite set is the identity" shows sigma in Gamma. (d) Mixed types under Gamma: if sigma in Gamma maps a leaf of one position type to a leaf of another type, the two kinds of terms meet at one ball of s_0. The rule "M_i = largest max E_i over the current support" still works: a term of the other type with max E_i < M_i is killed because pi_i is not inside its E_i. The report does not discuss this case, but the proof covers it.

*My test of Step 2 with foreign skeleta.* flrall's program puts all terms on the Gamma-orbit of s_0. My program `step2_mixed.py` (a = 2, split q, one marker l, kinds deep/deep, deep/gap, gap/deep, gap/gap, Gamma = Z/2) adds terms on random skeleta with shared prefixes and nested balls, applies the flips of Step 2 to the whole vector in the word basis, and compares with the prediction of (*). Command: `cd proof/12-bhk/code/round3/verify-V1-one-tree && for s in 1 2 3; do python3 -I step2_mixed.py $s 400; done`. Result: 4799 of 4800 ok, 1 skip, 0 bad. Negative control (flip level moved below M_b): 600 of 600 bad. COMPUTED.

*Step 3.* alpha must fix every relevant level and every marker of supp(m) and send t_i to M_i. It exists because t_i is closer to M_i than every other relevant point, and the t_i have the order pattern of the M_i. alpha also moves M_i and other word positions, but these are not relevant levels: M_i lies strictly inside a gap. So alpha~ keeps all splits between the words of C, and Lemma 3.2 gives n in N_r that maps the moved base words back. The pitfall of fpgen §6 (a position of other data equal to max pi) does not arise in one tree, because N_r is transitive on tuples of words with the same splits; in the fibre product the blue data cannot be repaired this way (flrall §5 item 2 says so). Then Lemma 3.2 moves the cog to every tensor of pairs with splits M_i in the same balls (the 2a-tuple keeps all its splits). h_{pi_i} = sum over S of (-1)^{|S|} ([pi_0 u S] - [pi_0 u S u {M_i}]) (S inside pi_i minus {M_i}) is a combination of such pairs. So v lies in U. Correct.

*Step 4 and Step 0.* For C = g C_k, W_U(C) = g W_U(C_k) (Gamma commutes with G). So the vectors of Step 2 for all cogs come from the normalised C_k, and U -> (W_U(C_k))_k is injective and keeps strict inclusions. H(C) fixes all words of C, hence all C.sigma; its image in Aut(Q) is all of Aut(Q)_{Lambda(C)} by Lemma 3.2. For a signed ball at a marker level, h in H(C) fixes the word P_i, which lies in the 0-half of B(l, P_i), so h maps eps to eps with sign +1 (with eps = [P_i] - [P_i u {l}]). The set of valid markers of C is a union of Aut(Q)_{Lambda(C)}-orbits. The restriction bound length_K(M) <= length_H(Lin(H/K) (x) M) gives finiteness with [YBK]. Correct.

Minor points (no effect on the result). The bound of Theorem 3.5 is far from sharp: for the slot (q, p) of Lin(X x binom(Lambda, 2)) it gives 4, and the true length is 2 (x3odd Prop 3.4 (iv), x3even Prop 5.3). The number K of normalised cogs is finite because the type of a cog is the weak order of the twin levels against the a - 1 split levels.

### 2.5 Theorem 3.6 and Corollary 3.7. CONFIRMED.

The strong induction on a, for all c at once, closes: P(0) is [YBK]; orbits with repeated leaves reduce to fewer leaves; G_J with J != [a] by Lemma 3.3; the pieces of G_[a] are (K1) (Theorem 3.5) or (K2) (Lemma 3.3 again). I found no circularity: the (K2) pieces and the G_J use P(a') only for a' < a, with c + a - 1 markers.

Consistency checks against the explicit a = 3 results. Every fully deep piece of O_3 computed by x3odd and x3even has length at most the bound of Theorem 3.5, and every coarse piece appears where Lemma 3.3 says (for example G_3 is a subquotient of Lin(X^2 x Lambda^2): generators x_3 and the cherry ball o_1). No conflict.

So FL_r holds over every field (Cor 3.7 (1)); with [G] Thm 5.1 (CONFIRMED in round 1), FL(T) over F is equivalent to FP(F) (Cor 3.7 (4)). Cor 3.7 (3) ("the lower bounds 120 and 156 stay the best known values") is overtaken by the parallel reports x3odd (174) and x3even (372); this is a conflict of status only (§5).

---

# Part 2. The gap in Step 2 and its repair (round-4 check)

## 4. Example 2.1 of fpmix and the gap in [flrall] Step 2 (step 4)

`python3 -I verify-V1-mixed-odd/example21.py` recomputes Example 2.1 with raw flips (my own code). Output:
- order (A, B): the flip at 16 with prefix {0, 6} turns the gap coordinate {4, 6, 12, 14} (key 14, marker 18) of the 'sw' term into
  -2 r_{16,{6}}: no relevant level of that term lies in (14, 16], so it stays in the piece (a polluter). The flip at 18 kills the
  'id' term (its gap ball is closed at its marker 16 < 18). Result: P u = 4 h_{6,16} (x) h_{18} - 4 h_{16} (x) h_{18} on the labelling
  sw. u has no term with the words ({6,16} at A, {18} at B). So (*) of [flrall] Step 2 fails for this order.
- maxfirst (ball B first, maximum 18): the 'id' term dies, the remaining key at A is 14 (deep type), a twin just above 14 gives a
  non-zero multiple of the image of the exact part.

Why [C1] missed it. [C1] §2.4 (d) says that a term of the other type with max E_i < M_i dies "because pi_i is not inside its
E_i". This is true for the twin flip (its prefix contains M_i). It is false for the sign flip: its prefix is P_i = pi_0 u (pi_i minus
{M_i}), which does not contain M_i, so (F1) of [flrall] Step 1 lets every term with pi_i minus {M_i} inside E_i survive, with its
key raised to M_i. [flrall] Step 2 says "if it is a signed ball" as if the kind of a ball were the same in all terms; with
Gamma-mixing of a signed and a deep/gap coordinate it is not. With s_0 = the skeleton of the 'id' term, "the balls i = 1, ..., a in
turn" is the order (A, B), so the literal procedure fails. fpmix C1 (status FALSE) is correct.

The conclusion of [flrall] Theorem 3.5 and Theorem 3.6 is not affected (Lemma 2.2 below repairs the step). The synthesis should
record [flrall] Thm 3.5 Step 2 as REPAIRED (rule maxfirst), not as CONFIRMED.

## 5. Verdicts on fpmix (step 5)

**C1 (status FALSE: fixed order breaks (*) of [flrall] Step 2). CONFIRMED.** §4 above: Example 2.1 is recomputed exactly by my own
code, and the reason ([C1] §2.4 (d) is right for twins only) is identified.

**C2 (Lemma 2.2, Cor 2.3). CONFIRMED.** I checked the proof line by line.
- Monotonicity M_1 >= M_2 >= ...: values at unprocessed balls never change and terms only die. Correct.
- Preservation of the partition P_>, P_=, P_< for the label R: exact survivors keep their value; a twin moves to a fresh level just
  above M with no label in between; a polluter survives only if no relevant label lies in (k, M]; non-relevant labels are
  <= m_j < every value (C2). Correct.
- Claim (a), Case 1 (j_T in P_<: then R(T) > M_s, so all coordinates of T in P_> u P_= sit at the s - 1 processed balls, while A has
  s coordinates there) and Case 2 (j_T in P_>: A has at most s - 1 coordinates in P_>, T has s, using that T was exact before
  step s) are correct. j_T in P_= is impossible (it would be of signed type).
- The list "effect of one step" matches the flip formulas: a twin flip has the prefix P_b u pi with M in pi, so (F1) needs M in E;
  no polluter exists. A sign flip has the prefix P_b u (pi minus {M}); (F1) lets every coordinate with key k < M and
  pi minus {M} inside E survive with key M; a signed coordinate with k < M changes position and dies; a gap ball closed at a
  level <= M is fixed by the flip and dies. Signed coordinates of key M survive only with E = pi (maximality). No other kind exists.
- Hypotheses (C1), (C2) for [flrall]: the position type delta_j fixes the relation of M_j to each labelled relevant level above m_j;
  Gamma preserves the splits. Correct.
- Foreign skeleta: the product of the a operators kills a tuple without a leaf in some ball of s_0; flips with prefixes inside
  the balls of s_0 never move a leaf from outside into these balls. Correct.
Evidence: §1 (reruns), §3 (mixed22.py, two colours), §4 (example21.py).
