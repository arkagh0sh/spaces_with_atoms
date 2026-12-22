# 12d-check. Check of `12d-bhk-fl-even.md` (characteristic 2)

> **Note (2026-12-22).** This is the round-5 check `round5/V1-n2-char2-check.md`. Only the title and this note are new. It also checks [x2y2even], a second proof for d = 4 that is in the archive. **Verdict: Theorem 3.2 is CONFIRMED.** This is the only check of Theorem 3.2. The computer tests cover a ≤ 2 and b ≤ 2 only (§5 item 5). Short names in brackets such as [G] or [fpmix]: see `12-bhk.md` §7. Paths that start with `proof/12-bhk/`, `round1/`, ..., `round5/` or `code/` are paths in the archive `proof/12-bhk-archive.tar.gz`. Paths in a session scratchpad no longer exist.

Referee: verifier V1-n2-char2. Reports read: proof/12-bhk/round5/abeven.md and proof/12-bhk/round5/x2y2even.md.
Code of this check: proof/12-bhk/code/round5/verify-V1-n2-char2/ (pure Python 3).

Status: complete. Verdicts in §6. All PROVED and COMPUTED claims of both reports are CONFIRMED (x2y2even C8 with a precision, §5 item 1); x2y2even C12 (FALSE in char ≠ 2) is CONFIRMED. No claim is refuted.

## 0. Plan

1. Read both reports in full, and the round-4 results they use (x2yeven §3, Lemmas 3.3-3.5; fpmix C10; x2y2odd §2, §3; sigma; indlemma Lemma 7.2).
2. Check by hand the key char-2 identities: the red signed-ball recursion at a blue split (abeven Lemma 2.1), its mirror (Lemma 2.3), promotion with several keys (Lemma 2.4), stripping (x2y2even Lemma 2.3).
3. Write an independent standard-basis test over F_2 (with F_3 controls) of the moves at a red key equal to the blue split q.
4. Check the measures and the leaves of the recursions (fpmix C10 scope; x2y2odd Thm 3.2 scope; x2yeven Thm 3.6 scope).
5. Rerun the cheapest commands of the COMPUTED claims.
6. Verdicts.

## 1. Reading notes (step 1)

Both reports prove the same main result (FL of N_2 = L_1 ⊗ L~_1 in char 2) by the same mechanism, in two models:

- abeven works in the pieces model of [flrall] §3 and [fpmix] §5 for all (a, b, c). Its moves are Lemma 2.1 (red key at a level,
  a blue split included: L ≅ L^♭ = closed balls at λ, then a filtration of L^♭), Lemma 2.3 (mirror), Lemma 2.4 (promotion).
  The leaves are the alone layers, covered by [fpmix] C10 (CONFIRMED by round-4 V1, C10; the twin-only form of Steps 5.2-5.4).
- x2y2even works in the state model of [x2y2odd] §2 for (a, b) = (2, 2) with c markers and possibly empty words. Its move is one
  stripping lemma (Lemma 2.3): case (F) (a key at a fixed level p, q or a marker) and case (P) (red keys = blue keys at a free level).
  The leaves are the alone types of N_2^c (Thm 3.1, a marker version of [x2y2odd] Thm 3.2) and the absent-key types (Cor 1.5,
  via [x2yeven] Thm 3.6).

The new mathematical point is the same in both: the blue split q is a level fixed by every flip (flips preserve splits; only
reindexings move q), and every blue flip fixes every red word, hence every red closed ball. The blue flip at q (in the state
model: V_q changes η only) therefore commutes with the removal of the letter q from a red word. The only red move that sees the
letter q of a red word W with max W = q is U_q, and in char 2 it acts by c(q, W) = -2 = 0. So the round-4 obstruction
([x2yeven] §6.3: "a red key can equal a blue split") is an obstruction only for the isolation step (Step 3 of [x2yeven] Thm 3.2);
the char-2 recursion removes the coincidence before the isolation step is used. I checked this reasoning by hand in both
models (details in §2 and §3 below) and by an independent program (§4).

Cross-check with the round-5 report thm51 (second reading of [fpmix] Thm 5.1): verdict CONFIRMED; it does not touch the twin-only
form (C10) except to add the rule "equal twin keys of one colour need equal twin levels", which [x2y2odd] Thm 3.2, x2y2even
Thm 3.1 and [flrall] Step 2 follow. So the leaf input (C3) of abeven is not weakened by thm51.

## 2. Hand check of the stripping move (x2y2even Lemma 2.3; abeven Lemmas 2.1, 2.3, 2.4 at a = b = 2)

Notation of x2y2even §1. In char 2, U_j h_W = [j ∉ W] h_{R_j W} on the word that U_j acts on (Lemma 1.2, from [x2y2odd]
Lemma 2.1, CONFIRMED). Let a red key κ ∈ S_r have the word W = W'' ∪ {k}, max W = k, and let Ψ remove k.

- j > k: U_j W gives the key j > k. Left: rel(κ, f) (case F) or rel(κ, β) (case P) goes from "=" to ">", so the term is 0
  in M_t. Right: the key j > k = f* violates (T2). Both 0.
- j = k: left coefficient [k ∉ W] = 0 (char 2 only; it is −2 in general). Right: R_k W'' = {k}, key = f*, violates (T2).
- p < j < k: R_j W ∋ k, the type stays t; R_j W'' has max < k, (T2) holds and the non-stripped relations do not move.
  [j ∉ W] = [j ∉ W''] and R_j W ∖ {k} = R_j W''. Equal.
- j ≤ p, and all U_j that act on no word: only (p, π, ε) moves; Ψ does not touch it.
- blue moves V_j: they fix every red word. In particular V_q (case 4 of Lemma 1.2) changes only η. For a red key at q the
  survival condition "rel(κ, v) unchanged for the moved blue key v" reads "rel(q, v) unchanged" on the left, and q is a
  non-stripped blue-side symbol of the target: the same condition. So the red key at the blue split is case (F) exactly
  like a marker. The mirror holds for a blue key at the red split p (U_p changes only ε).
- case (P): the same computation for the red keys (against the new marker ℓ_{c+1} = k) and the mirror for the blue keys.

Bijection: the inverse adds k back; k > p if S_r ≠ ∅ and k < q if S_b ≠ ∅ (checked in the proof). Convexity of 𝒯 holds
((T1) fixes components; (T2) puts components into down-sets). Terms of g Ψ(s) outside 𝒯 have type ≥ type(Ψ(s)) ∈ 𝒯, so they
lie in (≥𝒯) ∖ 𝒯 and vanish in M_𝒯. I found no gap. The proof uses only that the generators are the empty-prefix and
empty-suffix flips and the reindexings, which generate a dense subgroup ([F] Lemma 1.1; I rechecked the key conjugation:
φ_{i,∅} φ_{j,∅} φ_{i,∅}^{-1} = φ_{j,{i}} for i < j, so all prefixes arise).

abeven Lemma 2.1 is the same statement in the pieces model, written as L ≅ L^♭ (closed balls at λ) followed by a filtration of
L^♭. I checked Step 2 flip by flip: for t < λ the closed-ball flip formula is the image of (1.1) under the G-map
x ↦ B(λ, x) (which sends h_E to h^λ_E if max E < λ and to 0 otherwise), so the formulas agree and c(t, E) = c(t, E^♭); for
t = λ both sides are 0 (char 2); for t > λ both sides are 0. Blue flips fix every red closed ball. The entry rel(M_j, n_i) =
rel(λ, n_i) is controlled on the L^♭ side by β^♭_0 (λ red) or by ε_i (λ blue). Step 3 and the factor E^♭ = ∅ are as in
[x2yeven] Lemma 3.3 (CONFIRMED). Lemma 2.4 (promotion with several keys) is [x2yeven] Lemma 3.5 (CONFIRMED) with I' added;
the survival argument (M_j(e') ≥ k ≥ n_i(e') forces equality) is correct for any I, I'. Lemma 2.3 is the mirror.

## 3. Measures, leaves and the main theorems (step 4)

- abeven Lemma 3.1: in Lemma 2.1 the factors (a) keep Λ and have M_j < λ, so B drops by ≥ 1 and no ρ(M_j, n_i) rises
  (if n_i = λ the new relation is "<"). Promotion followed by Lemma 2.1 at k: for i ∈ I', ρ drops 1 → 0; B may rise (new
  marker) but A comes first. CONFIRMED.
- x2y2even Lemma 2.4: case (F) keeps A from rising and lowers B; case (P) lowers A by ≥ 1 (a stripped red-blue pair goes
  from "=" to "<" or stops counting). CONFIRMED.
- Leaves of abeven: alone layers = layers with no position "at λ" and no "=" entry in β = exactly the hypothesis of
  [fpmix] C10 ("Every field" paragraph of §5; CONFIRMED by round-4 V1 C10, "only twin steps occur; Lemma 2.2 is not
  needed"). The round-5 report thm51 confirms Steps 5.2-5.4 and adds only precisions; none concerns twin-only layers
  except the rule "equal twin keys of one colour get equal twin levels", which [flrall] Step 2 already has. So the leaf
  input is within the proved scope, for all (a, b, c).
- Exits of abeven (Lemma 1.3; the factor (b) of Lemmas 2.1, 2.3): subquotients of Lin(X^{a'} × Y^{b'} × Λ^{c'}) with
  a' + b' < a + b, by the cherry lemma ([flrall] Lemma 3.3, CONFIRMED) and the augmentation of Lin(R_λ(o_j)). CONFIRMED.
- Leaves of x2y2even: (i) absent-key types: Corollary 1.5. Lemma 1.4 is correct (ker f = ⊕ I(o) ⊗ Lin(o^s); different
  summands go to disjoint basis sets because (x', p) determines (p, o^s)); the quotients are summands of
  Lin(X × Y^2 × Λ^{c+1}) and Lin(X^2 × Y × Λ^{c+1}), of finite length in char 2 by [x2yeven] Thm 3.6 and θ (CONFIRMED);
  the modular-law step is correct. (ii) alone types of N_2^c: Theorem 3.1, a marker version of [x2y2odd] Thm 3.2
  (CONFIRMED for N_2 with c = 0 and for N_1^c). I read Steps 1-6: the twin flips fix the markers; a twin level is closer to
  its key than every point of 𝒫, which contains all markers, so an alone key keeps its relation to every marker; the
  level map α of Step 6 exists because an alone key differs from p, q, every marker and every key of the other colour;
  the multiplicity spaces lie in ⊕_γ Lin(Λ^(c)) over Aut(Q)_{K(R)}, of finite length ([fpgen] Fact 4.2, CONFIRMED). It is
  also the special case (a, b) = (2, 2) of [fpmix] C10. CONFIRMED.
- The theorems: abeven Thm 3.2 (outer induction on a + b over all c, inner well-founded induction on μ ∈ N × N lex) and
  x2y2even Thm 2.5 (induction on μ over all c) are correct given the above. Corollaries: Lin(T^4) is the sum of the
  colour patterns (domain of T = X ⊔ Y); FP follows from exactness of ⊗ over a field.

## 4. Computations of this check (step 3 and step 5)

All commands run in proof/12-bhk/code/round5/verify-V1-n2-char2/ unless stated otherwise.

### 4.1 Independent standard-basis test of stripping (new code)

`strip_indep.py N trials seed P kind [c]` is written from scratch. It uses the state basis of x2y2even §1 with possibly empty
words and c markers, applies **all** red flips φ_{j,P} (every prefix P ⊆ [0, j)) and **all** blue flips ψ_{j,S} (every suffix)
to the standard words, converts back by Möbius inversion, and tests Ψ(proj_t(g s)) = proj_𝒯(g Ψ(s)) at **every** stripping
level of the state (not only the lowest one), with 𝒯 built directly from (T1), (T2). It also tests monotonicity. Output:
`out_strip_indep.txt`. COMPUTED:

| command | moves | generator tests | acting non-trivially on the layer | mismatches |
|---|---|---|---|---|
| `strip_indep.py 6 150 7 2 Rq 0` | 209 | 26 334 | 2 291 | 0 |
| `strip_indep.py 6 150 7 2 Bp 0` | 209 | 26 334 | 2 265 | 0 |
| `strip_indep.py 6 150 7 2 RB 0` | 216 | 27 216 | 1 802 | 0 |
| `strip_indep.py 6 150 7 2 multi 0` (≥ 3 keys at one level) | 165 | 20 790 | 1 044 | 0 |
| `strip_indep.py 6 120 8 2 K 1`, K = Rl, Bl, RBl, any | 644 | 81 144 | 6 428 | 0 |
| `strip_indep.py 7 60 s 2 K 2`, (s, K) = (9, any), (10, multi), (11, Rq) | 251 | 63 754 | 2 991 | 0 |
| controls over F_3: Rq, Bp, RB, multi (N = 6, c = 0), RBl (c = 1) | 269 | 33 894 | 4 542 | **736** |

No monotonicity violation occurred. All 736 F_3 mismatches come from a flip at the level k itself (the program counts the
mismatches at a flip level ≠ k: 0 in every control run), as the hand proof predicts (coefficient −2 ≠ 0); the examples
printed include red flips at k = q with the prefixes ∅ and {1}.
So Lemma 2.3 of x2y2even, and Lemmas 2.1, 2.3, 2.4 of abeven at a = b = 2, pass an independent test that uses
non-empty prefixes and suffixes too.

### 4.2 Cross-check of the two recursion engines (new code)

`cross_lb.py` imports the engine `rec_lb.py` of x2y2even and replaces only its leaf bound by the leaf rule of abeven
(|H_t| for alone leaves with a pair; |H_t| · 2^f = 2^f for leaves with at most one leaf of each colour). COMPUTED
(`python3 cross_lb.py`, < 1 s):

| module | x2y2even engine with the abeven leaf rule | abeven lb_run.py / lb_indep.py |
|---|---|---|
| L_1 ⊗ I_Y | 616 | 616 |
| Lin(X^(2) × Y) | 804 | 804 |
| N_2 (p < q, q < p, p = q) | 8 118 624 (8 118 616, 4, 4) | 8 118 624 (8 118 616, 4, 4) |
| Lin(X^(2) × Y^(2)) | 8 242 140 | 8 242 140 |

The agreement is exact. The engines are independent (different models, different order of moves: abeven does red keys at
levels first; x2y2even does the lowest fixed level first; x2y2even's order_lb.py with the reversed order gives the same numbers).
So the difference between the two reports (8 118 624 against 9 927 272 for N_2; 616 against 632 for L_1 ⊗ I_Y) comes only
from the leaf bound: x2y2even's Prop 6.1 adds the factor 2^f at the alone leaves with a pair. There is no conflict.

### 4.3 Reruns of the reports' commands

- `abeven/lb_run.py`: 616, 804, 12, 10, 804; N_2 ≥ 8 118 624; Lin(X^(2) × Y^(2)) ≥ 8 242 140. `abeven/lb_indep.py`: 616 and
  8 118 624. Reproduced.
- `abeven/test_moves.py 5 3 1000 1` (the F_3 control): output identical to out_moves_5_F3.txt (step 2 fails in the six
  recursion cases, step 3 and promotion pass). Reproduced.
- `abeven/isolation_test.py 300 11 2`: 300/300 ok (the report ran 2000).
- `x2y2even/types5.py -v`: 229 types, 47/96/68/16/2, RB 44 (11 orbits), Rq 26 (9), Bp 26 (9), all-alone 21 orbits.
  My own `count_types_indep.py` (brute force over weak orders of {p, q, a, a2, b, b2}) gives the same numbers.
- `x2y2even/rec_lb.py`, `lb_stats.py`, `order_lb.py`: 8, 12, 2, 10, 130, 1456 (= 2912/2, one order of the two markers),
  632, 820; N_2 ≥ 9 927 272; Lin(X^(2) × Y^(2)) ≥ 10 059 972; the opposite order gives the same numbers; per number of
  coincidences 84 / 1 816 776 / 4 432 328 / 3 091 580 / 586 504. Reproduced.
- `x2y2even/strip_check.py 7 0 300 11 2 Rq`: 0 mismatches in 5 908 tests; the F_3 control `... 100 11 3 Rq` gives 78.

The code reads as described: abeven/model.py applies every flip (all prefixes and suffixes) to words and converts back;
the closed-ball coordinate truncates the flipped word at λ; test_moves.py compares θ(proj_L(g s)) with proj_{L♭}(g θ(s)).
x2y2even/strip_check.py uses only empty-prefix and empty-suffix flips (enough, since they generate a dense subgroup with the
reindexings); my strip_indep.py covers the other prefixes.

### 4.4 Further reruns and a test against exact values

- `abeven/test_moves.py 5 2 3000 1` and `5 3 1000 1`: outputs identical (diff) to out_moves_5_F2.txt and out_moves_5_F3.txt.
- `x2y2even/strip_check.py 7 0 3000 11 2 K`, K = Rq, Bp, RB: 4 212 + 4 135 + 4 292 = 12 639 moves, 58 968 + 57 890 + 60 088 =
  176 946 generator tests, 0 mismatches, 0 targets outside 𝒯: the first row of the table of x2y2even §4.2 exactly.
  `validate_targets.py 6 2 0`: 120 137 states, 182 types, 0 outside, 146 equal (as reported). `consistency.py 200 7`: 4 800
  tests, 0 disagreements.
- `exact_layers.py` (new): a lower bound above a proved exact value would refute an engine. With both leaf rules the engine
  gives E_{1,1} ≥ 5 (exact 5, [indlemma] R6), layer (=,=) of L_1 ⊗ I_Y ≥ 30 (exact 30, [indlemma] R7), Lin(X × Y × Λ) ≥ 130
  (exact 130, [indlemma] R13). No bound exceeds a known exact value; the bounds are sharp on these three.

### 4.5 Cross-report check with n2adv (round 5)

n2adv (adversarial search over F_2) finds no failure of FL in N_2. Its Lemma 4.2 (a red top at q can be stripped in char 2)
and Lemma 4.6 (promotion) are the same moves as x2y2even Lemma 2.3 and abeven Lemmas 2.1, 2.4, found in a third model (the
ordered model). n2adv reduces FL of N_2 to the alone-layer isolation (H_c) for N_2 ⊗ Lin(Λ^c), c ≤ 4, which it leaves
conditional; x2y2even Thm 3.1 proves (H_c) for every c, and [fpmix] C10 covers it as well. Its certified window bounds
(N_2 ≥ 119 216, Lin(X^(2) × Y^(2)) ≥ 124 384) are far below both recursion bounds, as expected. No conflict.

## 5. Precisions found (none changes a statement that matters for FL)

1. x2y2even C8 (§5 item 2): "no type layer is frozen at p or at q" is proved for the types with a present red key (resp.
   blue key), as the proof says. A type of 𝔐^c with both red keys absent is frozen at p (every U_j, j > p, creates a key and
   raises the type). For N_2 (all four keys present), which is what the task asked, the statement is correct.
2. x2y2even §6.3 says rec_lb.py takes "about 2 minutes"; it runs in under one second here (memoised on 3 614 types). No effect.
3. abeven B3 (3) and x2y2even C6 (d ≤ 4 over every field) are fine as stated: B3 (3) is marked by abeven as conditional on
   [fpmix] Thm 5.1, and C6 uses only the d = 4, char ≠ 2 results of round 4 that do not need Thm 5.1 ([syn4] §4.2).
4. The two reports give different lower bounds for the same modules. This is not a conflict (§4.2): the trees agree, and
   x2y2even's leaf rule |H_t| · 2^f (Prop 6.1, which I checked: deletion of free markers is a G-map, a single generator that
   changes an alone type changes a relation with the nearest symbol of the other side, which is a key, p, q or a pinned
   marker; the chain v_A of [fpodd] Cor 5.2; and length M_t = 2^r length (M_t)_H for a free F[H]-module in char 2) is
   stronger. The larger numbers supersede: len N_2 ≥ 9 927 272 and len Lin_{F_2}(X^(2) × Y^(2)) ≥ 10 059 972.
5. The window tests of abeven cover a ≤ 2, b ≤ 2 only; Theorem 3.2 for a ≥ 3 or b ≥ 3 rests on the hand proof. I checked that
   for a ≥ 3 nothing new appears: a red key at a red split of two other leaves is [x2yeven] Lemma 3.3 (CONFIRMED, b = 1, proof
   independent of b), a red key at a blue split is the new case, and the leaves are [fpmix] C10 for all (a, b, c).

## 6. Verdicts

### 6.1 abeven

| claim | status in report | verdict | reason (section of this check) |
|---|---|---|---|
| A2 (Lemma 2.1, red recursion at any level, a blue split included, char 2) | PROVED | CONFIRMED | §2 (flip-by-flip check of Steps 2-3; blue flips fix red closed balls; only t = λ needs −2 = 0); §4.1, §4.3 tests |
| A3 (Lemma 2.3, blue mirror, char 2) | PROVED | CONFIRMED | §2 (mirror; U_p changes only ε); §4.1 (Bp, Bl) |
| A4 (Lemma 2.4, promotion with any number of keys, every field) | PROVED | CONFIRMED | §2 (survival argument for any I, I'); §4.1 kind multi; F_3 promotion test passes in abeven, as it must |
| A5 (measure (A, B); exits reduce a or b) | PROVED | CONFIRMED | §3 |
| B1 (Thm 3.2: char 2, Lin(X^a × Y^b × Λ^c) has FL for all a, b, c) | PROVED | CONFIRMED | §2, §3; leaves = [fpmix] C10 within its proved scope; §5 item 5 |
| B2 (Cor 3.3: N_2, Lin(X^(2) × Y^(2)) FL; FL at d = 4 over every field) | PROVED | CONFIRMED | §3 (also proved independently by x2y2even) |
| B3 (Cor 3.4: FL in char 2 for every d, FP in char 2; with [fpmix] Thm 5.1 FL and FL + ACC over every field) | PROVED (last part given Thm 5.1) | CONFIRMED | (1), (2) from B1; (3) is correctly stated as conditional on [fpmix] Thm 5.1 (REPAIRED in round 4; the round-5 report thm51 gives CONFIRMED, subject to its own check) |
| C1 (window tests N = 5, 6) | COMPUTED | CONFIRMED | §4.3, §4.4 (N = 5 runs reproduced identically; code reads as described) |
| C2 (twin isolation, a = b = 2) | COMPUTED | CONFIRMED | §4.3 (300/300 rerun); it tests a CONFIRMED result |
| D1 (Lemma 5.1 exits are layers; Lemma 5.2 length ≥ \|Γ'\|) | PROVED | CONFIRMED | §5 item 4 context; free Γ'-action and composition length of F[(Z/2)^r]; bookkeeping supported by §4.2 |
| D2 (616, 804, 804, 12, 10) | COMPUTED | CONFIRMED | §4.3 rerun; §4.2 cross-engine |
| D3 (N_2 ≥ 8 118 624; ((1+τ)L_1) ⊗ ((1+τ~)L~_1) ≥ 2 029 656; Lin(X^(2) × Y^(2)) ≥ 8 242 140) | COMPUTED | CONFIRMED | §4.2 (an independent engine gives the same numbers with the same leaf rule); superseded by the larger x2y2even bounds |

### 6.2 x2y2even

| claim | status in report | verdict | reason |
|---|---|---|---|
| C1 (229 types; 47/96/68/16/2; RB 44 (11), Rq 26 (9), Bp 26 (9)) | COMPUTED | CONFIRMED | §4.3 (rerun and my own brute force `count_types_indep.py`, also the orbit counts) |
| C2 (Lemma 2.3 stripping, cases F and P, char 2) | PROVED | CONFIRMED | §2 (hand check); §4.1 (independent test with all prefixes and suffixes, 0 mismatches over F_2) |
| C3 (measure drops; recursion ends at alone or absent-key layers) | PROVED | CONFIRMED | §3 |
| C4 (Thm 3.1, alone layers of N_2^c, every field) | PROVED | CONFIRMED | §3 (twins fix markers; α of Step 6 exists; special case of [fpmix] C10) |
| C5 (Thm 2.5: every type layer has FL; N_2 and Lin(X^(2) × Y^(2)) FL, char 2) | PROVED | CONFIRMED | §3 |
| C6 (Cor 2.6: Lin(T^4) FL in char 2; FL for d ≤ 4 over every field) | PROVED | CONFIRMED | §3, §5 item 3 |
| C7 (tests: 621 938 random + 4 273 608 exhaustive, 0 mismatches; F_3 controls fail; 1 061 runs of Thm 3.1; targets) | COMPUTED | CONFIRMED | §4.3, §4.4 (first table row, targets N = 6 and consistency reproduced exactly; not every row rerun) |
| C8 (type filtration same in both models; no type layer frozen; σ-route not needed) | PROVED | CONFIRMED, with the precision §5 item 1 (the "not frozen" statement needs a present key of that colour; true for all N_2 types) |
| C9 (Prop 6.1: alone layer length ≥ \|H_t\| 2^f; proves (H1) of [x2yeven]) | PROVED | CONFIRMED | §5 item 4; alone layers have no core markers, so the free markers are those of [fpodd] §5.1 and (H1) |
| C10 (632, 316, 820, 830, 5 800; known values reproduced) | PROVED (with COMPUTED recursion) | CONFIRMED | §4.3 rerun; §4.4 (no bound exceeds an exact value); arithmetic 2·316 + 188 = 820, 3·830 = 2 490, 2·410 + 2·2 490 = 5 800 |
| C11 (N_2 ≥ 9 927 272; Lin_{F_2}(X^(2) × Y^(2)) ≥ 10 059 972; one-coincidence types 1 816 776; reversed order same) | PROVED (with COMPUTED recursion) | CONFIRMED | §4.3 rerun (rec_lb, lb_stats, order_lb); §4.2 (the trees agree with abeven's engine) |
| C12 (Lemma 2.3 false in char ≠ 2: Ψ does not commute with U_k) | FALSE | CONFIRMED | by hand: U_k s = −2 s[W ↦ {k}] has type t and Ψ of it is a non-zero basis class, while U_k Ψ(s) = −h_{k} leaves 𝒯; §4.1 F_3 controls: 736 mismatches, all at flips at the level k |

### 6.3 Conflicts

- Between the two reports: none. They prove the same theorem in two models; the different lower bounds come only from
  the leaf rule (§4.2), and the larger ones (x2y2even) supersede.
- With round 4: the obstruction of [x2yeven] §6.3, [V2] §3.7 and [syn4] §4.5 ("a red key can equal a blue split, which is not
  a key") concerned the isolation step; in char 2 the recursion removes the coincidence before isolation. [indlemma] Remark 6.3
  (CONJECTURE: frozen letters for several words) is now covered in the form of x2y2even Lemma 2.3 for (a, b) = (2, 2).
  [syn4] §4.5's equivalence "FL of Lin(X^(2) × Y^(2)) ⟺ FL of N_2" is not needed (both are proved).
- With round 5: n2adv agrees (§4.5); thm51 does not touch the twin-only leaves (§1).

### 6.4 Summary of the check

Every PROVED claim of both reports is CONFIRMED; every COMPUTED claim is CONFIRMED (reruns reproduce the numbers, and an
independent stripping test and an independent engine cross-check agree); the FALSE claim C12 of x2y2even is CONFIRMED.
Consequences: in characteristic 2, Lin_F(X^a × Y^b × Λ^c) has finite length for all a, b, c (abeven Thm 3.2), so T has FL
in characteristic 2 for every d; N_2 and Lin(X^(2) × Y^(2)) have finite length (two independent proofs); T has FL for
d ≤ 4 over every field; with [fpmix] Thm 5.1, T has FL and ACC over every field. Best proved bounds in char 2:
len N_2 ≥ 9 927 272, len Lin_{F_2}(X^(2) × Y^(2)) ≥ 10 059 972, len Lin_{F_2}(X^(2) × Y) ≥ 820, len Lin_{F_2}(T^3) ≥ 5 800.

Code of this check: strip_indep.py, out_strip_indep.txt, cross_lb.py, count_types_indep.py, exact_layers.py in
proof/12-bhk/code/round5/verify-V1-n2-char2/.
