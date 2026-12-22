# 12c-check. Check of `12c-bhk-fl-odd.md` (characteristic ≠ 2)

> **Note (2026-12-22).** These are §1, §2 and §5.1 of the round-5 check `round5/V2-adversarial-thm51-check.md`, without changes. The other sections check a report that is only in the archive. **Verdict: Theorem 8.1 is CONFIRMED.** Short names in brackets such as [G] or [fpmix]: see `12-bhk.md` §7. Paths that start with `proof/12-bhk/`, `round1/`, ..., `round5/` or `code/` are paths in the archive `proof/12-bhk-archive.tar.gz`. Paths in a session scratchpad no longer exist.

## 1. thm51: reading of the proof (§1-§8 of thm51)

I read thm51 §0-§11 in full, [fpmix] §2.2 and §5, and the relevant parts of [flrall] §3. I tried to break each step.

**1.1 Flip formula (thm51 §1.3).** I rederived (F-red) from the tensor form h_E = ⊗(delta at E, e_0 elsewhere). Below t
the flip phi_{t, pi_0 ∪ pi'} acts through the projection onto [pi'] (coefficient (-1)^{|pi'|} if pi' ⊆ E_<, else 0, since
delta has coefficient -1 at the letter and e_0 has coefficient 0 at the letter); at t it maps e_0 -> e_1 = e_0 - delta and
delta -> -delta. So (phi - 1) h_E = (-1)^{|pi'|}[pi' ⊆ E_<] r_{pi'} ⊗ (toggle - 1)(factor at t) ⊗ (rest), and (toggle - 1)
gives -delta (t ∉ E) or -2 delta (t ∈ E). This is (F-red) with c = -1, -2. (R1)-(R3) follow. I also checked it numerically
(§3 below). CONFIRMED.

**1.2 Step 5.0 (thm51 §2.1).** Strong induction on a + b for all c. The cherry pieces G_J (J ≠ [a]) are subquotients of
Lin(X^{a'} x Lambda^{c+a-1}) ([flrall] Lemma 3.3, REPAIRED theorem, the cherry lemma itself is not touched by the gap). The
tensor of two finite filtrations over a field has the product layers. For a = 1 the convention m_1 = -inf of [flrall] §3.1
covers the single leaf; thm51 does not say this, but it inherits it. No (K2) piece in char != 2 ([flrall] Lemma 3.4: the
(K2) pieces come from the char-2 isomorphism). CONFIRMED.

**1.3 Lemma 2.1 (type filtration) and §2.3 (kinds).** I checked:
- A red flip at a level t <= m_j maps the fibre ball s_j onto another fibre ball at the same level and h_E to h_E; a red flip
  at t > m_j acts by (F-red) or fixes; flips preserve every split (min(x Δ x') is unchanged when both words are toggled at
  t, and is < t when only one is). So omega is fixed, red keys weakly rise, blue keys weakly fall.
- With the orders of thm51 (T1: ">" < "=" < "<"; T2, T3: "<" < "=" < ">"): a red key that rises moves T2 and T3 entries up;
  a blue key that falls moves T1 entries up (n_i vs lambda: ">" -> "=" -> "<") and T3 entries up (M_j vs n_i: "<" -> "=" ->
  ">"). So the type weakly rises. CONFIRMED.
- Kinds are functions of the coordinate index in M_beta: every relation between a key and a label is an entry of delta_r,
  delta_b or beta. Red-red key relations and blue-blue key relations are not labels and not type entries; I checked that
  no step of the proof needs them (they never enter (C1), (E1), (E2), or the level map). CONFIRMED.

**1.4 Lemma 3.1 (thm51 §3; [fpmix] Lemma 2.2).** I rechecked every inequality.
- (P) and M_1 >= M_2 >= ...: the ball b_{s+1} was unprocessed at step s, so its maximum was <= M_s, and the set of alive
  terms only shrinks while values at unprocessed balls do not change. Correct.
- The sets P_>, P_=, P_< are defined with the original relations; by (C1), (C2) and "alive terms keep their class" they do
  not depend on the term or the step. Correct.
- Claim (a): for an exact coordinate v = M_r >= M_s = R(A); for a polluter coordinate with v < R(A), R(A) ∈ (v, M_r]
  and R is relevant by (C2), so the coordinate dies. Correct.
- Case 1 (j_T ∈ P_<): R is relevant to j_T (by (C2) a non-relevant label is below the value), R(T) > k, and R(T) is not in
  (k, M_s], so R(T) > M_s. Every coordinate of T in P_> ∪ P_= has a value > M_s (>= R(T) if R is relevant; > m_j >= R(T)
  if not), so by (P) it sits at one of the s - 1 processed balls. A has s - 1 coordinates in P_> ∪ P_= at the processed
  balls (claim (a)) and j_A ∈ P_= at b_s. Contradiction. Correct.
- Case 2 (j_T ∈ P_>): A's coordinates in P_> have values > M_s, so they sit at processed balls (j_A ∈ P_= at b_s):
  |P_>| <= s - 1. T is exact at all r < s (choice of s), so its s - 1 processed coordinates have values M_r >= M_s > k >
  R(T): in P_>. With j_T: |P_>| >= s. Contradiction. Correct.
Verdict on the abstract lemma: CONFIRMED. An independent random test of the abstract dynamics is in §3.

**1.5 Lemma 3.2 (new).** (i) is immediate from the definition of a twin step. (ii) Case R(X) > M_s: R is relevant to j
(by (C2), since R(X) > M_s > m_j), so j ∈ P_<, every coordinate of X in P_> ∪ P_= sits at a processed ball, and Y has
s - 1 coordinates of value M_r >= M_s = R(Y) at the processed balls plus j' ∈ P_=. Case R(X) < M_s: X's processed
coordinates are in P_> (exact: M_r > R(X); polluter with old value v: R(X) is not in (v, M_r] and R(X) < M_r, so R(X) <= v,
and R(X) ≠ v for a relevant R because a polluter is deep; for a non-relevant R it is in P_> anyway), so |P_>| >= s; Y's
coordinates in P_> have values > M_s and sit at processed balls, so |P_>| <= s - 1. Contradiction. R(X) = M_s is excluded.
CONFIRMED. Remark: the lemma is genuinely needed for the literal reading "m_sigma = coefficients at the exact words"; the
alternative reading (restrict to matching kinds) would also suffice for the extraction, because Lemma 7.2 only needs v to be
the part of u at the final survivors. So Lemma 3.2 is a precision, not a repair.

**1.6 Corollary 3.3.** The images of distinct final survivors are distinct basis states of M_beta (leading terms
h_{pi_s ∪ {t_s}} at twin balls, distinct labellings or other data), so they are independent; the term chosen at the last
step is a final survivor, so m ≠ 0. CONFIRMED.

**1.7 Effect list (thm51 §4).** I checked each case of 4.1 against (F-red): twin step (k < M: M ∈ pi, M ∉ E, 0; k = M,
E ⊉ pi: 0; deep E = pi by maximality among deep words: exact, class unchanged because no label value lies in (M, t];
signed E ⊇ pi: an "=" entry becomes ">", dies), sign step (k = M: signed by the rule, E = pi by maximality; k < M signed:
"=" breaks; k < M deep with pi' ⊆ E: polluter iff no relevant label value in (k, M], non-relevant labels stay below by
(C2)), gap balls (the closing level l lies in (k, M] when M >= l). The case "k = M, deep, at a sign step" cannot occur (it
would be a twin step). The twin level t must avoid only label values and values at the same ball: values at other balls
are not labels (red-red key relations are not type entries). That is why equal twin keys may share one level (thm51 §5).
CONFIRMED. 4.4 (foreign skeleta die): each flip of the phase maps its ball onto itself and fixes every leaf outside it, so
the product of the a operators kills every leaf tensor that misses a ball; a leaf tensor that meets every ball once has the
ball set of s_0. CONFIRMED.

**1.8 Blue phase (thm51 §5) and red phase (thm51 §6).** I checked (C1), (C2) and "labels fixed" for every label.
- Blue phase: the red splits (by role), markers and red keys are relevant to every blue coordinate, so (C2) only concerns
  blue splits >= m'_i, and n_i < m'_i. The values of the red labels vary from term to term (any red skeleton), but blue
  flips fix every red word, so they do not move. (C1): the relations are entries of delta_b, (T1), (T3). Correct.
- Red phase: the blue keys n_i have the term-dependent value N'_{sigma_b(i)}, but the set of values {N'_k} is the same in
  every red term and every blue-key label is relevant to every red coordinate. So a blue-key label that equals M_s in A
  has a copy of value M_s in every term T, relevant to j_T, and T cannot be a polluter. The same holds for blue splits and
  for red splits above m_{j_A} (fixed values on the red terms). So in the red phase only markers can pollute. Correct.
- The red terms are the pairs (X, sigma_b). The red flips act on X only, and the type of X' ⊗ Z' for Z' in C_b.sigma_b depends
  only on X' and on the common keys N'_k. So the abstract setting applies with "term = pair". Correct.
- s_0^r must be taken from the blue-isolated vector ([V1] precision). Correct, and needed (the BRu control, §3 below).

**1.9 Lemma 7.1 (level map).** (a) A survivor X ∈ S has a deep red coordinate at the twin ball b, so M_b differs from every
label value of that coordinate: red levels above m_j, blue splits, and the blue keys N'_k of X. For a blue twin ball k,
M_b ≠ N_k because the blue coordinate of X at k is deep in the blue phase, where the red key M_b (the exact word pi_b) is a
label. The red sign keys are label values of other red coordinates; a label of j' that is not a label of j lies <= m_j <
M_b. (b) is the mirror. (c) The order of t_b against t'_k follows from M_b ≠ N_k and the closeness of t_b to M_b, t'_k to
N_k. I found no missing case. CONFIRMED.
I also checked the alternative that T9 rules out: with distinct twin levels t < t' for equal keys M_b = M_{b'}, no
increasing map sends both to M, and a map sending t' to another level M' ≠ M gives a cell with the key M' at b', whose
extraction is not the part of u at S. So the rule "equal keys, equal twin levels" is needed. The rule is consistent with
the step effects because the values at other balls are not labels (1.7). [fpmix] §2.2 indeed says "a fresh level just
above M", and the step rule there ("just above M, below every other value") would separate the levels of equal keys if
"value" includes values at processed balls. T9 is a correct precision.

**1.10 Lemma 7.2 and §7.3.** alpha fixes F_u (splits of s_0^r, s_0^b, markers of S, sign keys) and maps twin levels to
keys. The 2a red words of alpha~(C_r) have the pairwise splits of C'_r (inside a ball: M_b; between balls: splits of s_0^r,
fixed). By [flrall] Lemma 3.2 (N_r-transitivity on tuples with equal split functions) some n_r repairs them; the closed-ball
reading of gap factors commutes with flips, so the same n_r works for every marker tuple. Step 4 writes h_{pi_b} as a
combination of pairs with split M_b inside ball b. The injectivity argument (3) removes the nonempty set S from the support.
The image of H(kappa) in Aut(Q) is Aut(Q)_{Lambda(kappa)} by (A3) and its mirror. The bound in (5) uses (A6). CONFIRMED.

**1.11 §9 ([indlemma] Prop 3.4).** I read [indlemma] §3.2-3.3. Its Step 2 says "[flrall] Step 2 word for word" and
explicitly allows "(signed balls, char ≠ 2) red flips at the signed level M_i itself". So in char ≠ 2 the literal step
inherits the fixed-order gap of [flrall] Step 2. The statement of Prop 3.4 is not refuted, only the literal proof step.
T13: I checked the label setting. A flip at a level > m(X) fixes all open balls at m(X), so the term dies; in the label
language the label m (value m(X)) lies in (k, M]. An exact term at a twin step has M < m(X) (deep, and M <= m(X)), so
the twin level (chosen below every level of u above M) is < m(X). Markers above m(X) are never equal to a red value
(values are <= m(X)), so dropping them from the label set loses nothing. The relation "marker in (m_j, m]" is part of the
orbit, so relevance does not depend on the term. CONFIRMED. The second route of §9.3 (Lin(Z_{a,b,c}) is a quotient of
Lin(X^a x Y^b x Lambda^{1+c}), [indlemma] Lemma 2.3 (2), then Thm 8.1) is also valid.

**1.12 T14.** If lambda(x, y) = lambda(y, z) = l, then x and z agree with y below l and both differ from y at l, so they
agree at l and lambda(x, z) > l. So three distinct red leaves have exactly one pair at the larger split, Gamma_r fixes the
third leaf, and |Gamma_r| <= 2. A transitive action on four balls needs two cherries with equal splits (D_4). CONFIRMED.

## 2. thm51: computations

All reruns from /Users/jingjieyang/spaces_with_atoms/proof/12-bhk/code/round5/thm51/ (outputs in my scratchpad, not in the
repository). I read mixedgen.py: it works with raw words, recomputes both skeleta after each flip, keeps only states of
type beta and asserts that every other state has a higher type, takes maxima only over the states with the ball set of
s_0, gives deep coordinates priority at ties, uses equal twin levels for equal keys (M + 1/2, N - 1/4 with integer
values, so no integer value lies between a key and its twin level), and tests P(u - u_ex) = 0, P(u_ex - u_ex*) = 0,
P(u_ex*) ≠ 0 and the level map. It does what §10 says.

| command | report | rerun |
|---|---|---|
| `python3 ex21_engine.py`; `python3 ex_blue.py`; `python3 ex21_blue.py` | out_examples.txt | identical output (BRfixrev / BRfixR bad with the stated P(u - u_ex); BR, RB, BRfixB exact) |
| `python3 bluepos.py BRfixrev 600 31` | ok 594, bad 6 | ok 594, bad 6 (36 s) |
| `python3 -I mixedgen.py r2b0 BRfixrev 2000 16` | bad 105 | bad 105 |
| `python3 -I mixedgen.py r3b1 BRfixrev 3000 11` | bad 8 | bad 8 |
| `python3 -I mixedgen.py r4b1 BR 800 41` | ok 800 | ok 800 |
| `python3 -I mixedgen.py r2b3 BR 1500 12` | ok 1500 | ok 1500 |
| `python3 -I sepcheck.py example` | AB bad, BA ok, maxfirst ok | identical |
| `python3 -I sepcheck.py AB 3000 21`; `... maxfirst 3000 21` | 79 bad; 0 bad | 79 bad; 0 bad |

I also recomputed the totals of the table of §10.4: BR 14700 vectors with 0 bad; RB 8300; BRfix 161/14700; BRfixrev
237/14700; RBfix 41/5300; RBfixrev 97/3000; BRfixB 22/3000; BRfixR 0/3000; BRall zero 32; BRu noterms 1014. All agree.

**Independent test of the abstract lemma** (new code `abstract_rule.py`, does not import the reports' code). It implements
the abstract dynamics of thm51 §3.1-3.3 with random instances: 2-4 balls with levels in {0, 10}, Gamma = all
level-preserving permutations, 1-3 labels with term-dependent values, a random relevance relation, (C2) enforced, (C1)
enforced by sampling every term against a template, words with a small pool of extra letters (so nested words and
pi' ⊆ E occur often). It checks (L1) no final survivor was a polluter (Lemma 3.1), (L2) the final survivors are exactly the
terms with the chosen words at every ball (Lemma 3.2 with Lemma 3.1), (L3) a survivor exists.
Commands (from the code directory of this check):
`for o in maxfirst fix fixrev random; do python3 -I abstract_rule.py $o 20000 1; done; python3 -I abstract_rule.py maxfirst 20000 2 noC2`

| order | (C2) | trials | ok | polluter survived | survivors ≠ exact words |
|---|---|---|---|---|---|
| maxfirst | yes | 20000 | 20000 | 0 | 0 |
| fix | yes | 20000 | 19823 | 177 | 0 |
| fixrev | yes | 20000 | 19830 | 170 | 0 |
| random | yes | 20000 | 19826 | 174 | 0 |
| maxfirst | violated | 20000 | 19893 | 107 | 0 |

So the abstract lemma holds in all 20000 maxfirst instances, and the test detects both a wrong order and a violation of
(C2). This supports that (C2) is a real hypothesis, and it is the one that forces the choice of labels in thm51 §5, §6, §9.2
(for example "markers above m(omega) are not labels"; "every blue key is relevant to every red coordinate").

## 5. Verdicts

### 5.1 thm51

| claim | verdict | note |
|---|---|---|
| T1 | CONFIRMED | Every step of §2-§8 checked (§1 above). The proof of [fpmix] Thm 5.1 with the [V1] term sets and the six precisions is complete. |
| T2 | CONFIRMED | Inherits the convention m_1 = -inf of [flrall] §3.1 for a = 1 (not stated in thm51; harmless). |
| T3 | CONFIRMED | Type entries only rise; kinds are functions of the index (§1.3). |
| T4 | CONFIRMED | Lemma 3.1 rechecked line by line; abstract random test 120 000 maxfirst instances with 0 failures, controls fail (§2). |
| T5 | CONFIRMED | Lemma 3.2 is correct. It is a precision: the extraction would also work with "m_sigma restricted to matching kinds". |
| T6 | CONFIRMED | ex_blue.py rerun; labels and (C1), (C2) checked (§1.8). |
| T7 | CONFIRMED | Only markers pollute in the red phase (§1.8). |
| T8 | CONFIRMED | Lemma 7.1, 7.2, §7.3 checked (§1.9, §1.10). |
| T9 | CONFIRMED | Distinct twin levels for equal keys make the level map impossible; equal levels are compatible with the step effects. |
| T10 | CONFIRMED | Four mixedgen runs reproduced exactly; table totals recomputed. |
| T11 | CONFIRMED | bluepos BRfixrev 600 31 reproduced (6 bad). |
| T12 | CONFIRMED | (FALSE for the literal fixed-order Step 2 only.) sepcheck example and random runs reproduced; [indlemma] Step 2 indeed says "word for word" and allows sign flips in char ≠ 2. The proposition is not refuted. |
| T13 | CONFIRMED | The base level m(omega) as a label relevant to every coordinate satisfies (C1), (C2); markers above m(omega) never equal a red value. |
| T14 | CONFIRMED | Three distinct red words have a unique pair at the larger split. |
| T15 | CONFIRMED | ex21_engine.py, ex21_blue.py rerun; BRfixB 22/3000 and BRfixR 0/3000 from the table. |
