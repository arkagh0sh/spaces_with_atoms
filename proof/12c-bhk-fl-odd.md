# 12c. Finite length of Lin_F(X^a x Y^b x Lambda^c) in characteristic ≠ 2

> **Note (2026-12-22).** This is the round-5 report `thm51`. Only the title and this note are new. It is a second reading of a round-4 proof ([fpmix] Theorem 5.1), and it writes that proof out in full. The check is `12c-bhk-fl-odd-check.md`. The main result is Theorem 8.1; its proof is §1 to §8. `12d-bhk-fl-even.md` uses the paragraph "Every field" after Theorem 8.1. Convention: m_1 = −∞ for a = 1, and m'_1 = +∞ for b = 1. §9 is about [indlemma], and nothing depends on it. The sentence in §8 that calls the signed layers in characteristic 2 open is out of date: `12d-bhk-fl-even.md` treats them. The scripts of §10 are in `experiments/bhk/fl-odd/`, except `sepcheck.py` (for §9), which is in the archive. Short names in brackets such as [G] or [fpmix]: see `12-bhk.md` §7. Paths that start with `proof/12-bhk/`, `round1/`, ..., `round5/` or `code/` are paths in the archive `proof/12-bhk-archive.tar.gz`. Paths in a session scratchpad no longer exist.

Key: `thm51` (round 5). Report: `proof/12-bhk/round5/thm51.md`. Code: `proof/12-bhk/code/round5/thm51/`.
I edit no other file of the repository.

Sources. [fpmix], [x2y2odd], [indlemma], [V1] = round4/fpmix.md, round4/x2y2odd.md, round4/indlemma.md,
round4/V1-mixed-odd-check.md. [syn4] = round4/synthesis-round4.md. [flrall], [fpodd] = round-3 reports.
[C1] = round3/V1-one-tree-check.md. [fpgen], [fp21] = round-2 reports. [G], [F] = round-1 reports (G-general, F-compute).
Status marks: PROVED, COMPUTED, CITED, CONJECTURE, OPEN, FALSE. I use as proved only results that a check marks CONFIRMED
or REPAIRED. [fpmix] Thm 5.1 itself is the object of this check, so I do not use it.

Work log. The sections are appended step by step. §0 is written at the end.

---

## 0. Verdict (written at the end)

**Verdict on [fpmix] Thm 5.1: CONFIRMED.** For char F ≠ 2 and all a, b, c ≥ 0, Lin_F(X^a × Y^b × Λ^c) has finite
length. So **T has FL for every d in characteristic ≠ 2.** I wrote out Steps 5.0-5.4 in full (§2-§8) and checked every
step against the flip formulas (§1, §4). No step fails. The proof is the one of [fpmix] §5 with the term sets of the [V1]
repair. I add six precisions that the write-ups do not state (§8): (1) the term sets of the two phases ([V1]); (2) the kind
(signed or deep) of a coordinate is a function of its index in a layer M_β (§2.3); (3) a new lemma: under the
extreme-key-first rule, a state with the chosen words at all balls has the right kind at every ball (Lemma 3.2), so the
identity (\*) holds literally as written; (4) equal twin keys of one colour need equal twin levels ([fpmix] §2.2 says "a
fresh level"; [flrall] Step 2 has the right rule); (5) a proof of the single level map of Step 5.4, including the order of
red against blue twin levels (Lemma 7.1); (6) after the blue phase only the markers can produce red polluters, while in
the blue phase the red keys, the red splits and the markers can (§5, §6). None of them changes a statement or the
structure of the proof.

**Checks (a)-(e) of the task.** (a) Type filtration with b ≥ 2: Lemma 2.1 (every field). (b) Blue minfirst phase with the
red keys (and the red splits, which depend on the term there) as labels; (C1), (C2) for blue deep, gap and signed positions:
§5, Remark 5.2; a blue polluter with a red key as label exists (§10.2), so the rule is needed. (c) Red phase with the blue
keys N'_k as labels: §6. (d) Single level map and [fpmix] Remark 5.2: Lemma 7.1. (e) N_r × N_b extraction and finiteness of
the cell orbits: Lemma 7.2, §7.3.

**Computations.** `mixedgen.py` extends [V1] mixed22.py to exact raw-word tests over Q in the shapes (a, b) = (3, 1), (2, 3)
(blue gap and blue signed positions), (2, 2), (3, 2), (4, 1) with Γ_r = D_4 mixing four balls, and red-only shapes, with two
markers, several red and blue skeleta in one vector, and fixed-order controls. The rule of [fpmix] §5 gives 0 failures
in 15300 random vectors, and the red-first order in 8900; the fixed-order controls fail (for example 237 of 14700 vectors
for the reversed order), and explicit vectors show that each phase needs the rule (§10.2). Controls of the term sets
also fail as predicted. For a = 3, Γ_r cannot mix three balls (it is at most Z/2); that needs a = 4.

**[indlemma] Prop 3.4.** In characteristic ≠ 2 its Step 2 ("[flrall] Step 2 word for word", a fixed order) inherits the gap:
[fpmix] Example 2.1 transfers to separated modules, also with term-dependent base levels (`sepcheck.py`: fixed orders fail
in 79 and 75 of 3000 random trials, maxfirst in 0). The maxfirst rule transfers: the base level m(ω) is a label relevant to
every coordinate, with a value that depends on the term, and the markers above m(ω) are not labels (§9). So [indlemma]
R1-R3 and R9 stand in characteristic ≠ 2. In characteristic 2 Prop 3.4 is not affected (twin steps only).

---

## 1. Conventions and the flip formulas (derived here)

**1.1 Words, balls, flips.** A red leaf is a finite set x of levels (a word). The red split is lambda(x, x') = min(x Delta x').
The red open ball at m of x is o_m(x) = {x' : x' and x agree on (-inf, m]}. The red closed ball at l of x is
R_l(x) = {x' : x' and x agree on (-inf, l)}. The red flip phi_{t,P} (P a word in (-inf, t)) maps every red word x with
x ∩ (-inf, t) = P to x Delta {t}, and fixes every other red word, every blue word and every level. The blue words, the blue
split max(y Delta y'), the blue open ball o'_m(y) = {y' : y' and y agree on [m, inf)}, the blue closed ball
B_l(y) = {y' : agree on (l, inf)} and the blue flip psi_{t,S} (S a word in (t, inf)) are the mirror images.

**1.2 The h-basis of a fibre ball.** Let o be a red open ball at a level m with prefix pi_0 = (the common part of its words
on (-inf, m]). For a finite non-empty word E in (m, inf) put h_E = sum_{S ⊆ E} (-1)^{|S|} [pi_0 ∪ S]. The key of E is max E.
Inversion: [pi_0 ∪ S] = sum_{E ⊆ S} (-1)^{|E|} h_E (with h_∅ = [pi_0]). The h_E with E ≠ ∅ form a basis of I(o).
For a blue open ball o' at m' with suffix sigma_0, put h'_F = sum_{S ⊆ F} (-1)^{|S|} [sigma_0 ∪ S] for F in (-inf, m');
the key of F is min F.

**1.3 Flip formula (red).** Let phi = phi_{t, pi_0 ∪ pi'} with t > m and pi' ⊆ (m, t). Let E be a word in (m, inf). Write
E_< = E ∩ (-inf, t) and E_> = E ∩ (t, inf). Relative to o, h_E is the tensor product over the positions of the factors delta = e_0 - e_1 (positions in E) and e_0 (other
positions). phi acts on the positions below t through the projection onto the prefix pi', and then toggles the position t.
The coefficient of [pi'] in the factor below t is (-1)^{|pi'|} if pi' ⊆ E_<, and 0 otherwise. The toggle maps e_0 to
e_1 = e_0 - delta and delta to -delta. So

  (F-red)  (phi - 1) h_E = c (-1)^{|pi'|} [pi' ⊆ E_<] sum_{S ⊆ pi'} (-1)^{|S|} h_{S ∪ {t} ∪ E_>},
           with c = -1 if t is not in E, and c = -2 if t is in E.

Consequences (all used below; they are [flrall] Step 1 and [fpmix] §4.2):
- (R1) If t > max E: (phi - 1) h_E = -(-1)^{|pi'|} [pi' ⊆ E] r_{t,pi'}, where r_{t,pi'} = [pi_0 ∪ pi'] - [pi_0 ∪ pi' ∪ {t}]
  = sum_{S ⊆ pi'} (-1)^{|S|} h_{S ∪ {t}}. Every term has the key t. The leading term is (-1)^{|pi'|} h_{pi' ∪ {t}}.
- (R2) If t = max E: (phi - 1) h_E = -2 (-1)^{|pi'|} [pi' ⊆ E minus {t}] r_{t,pi'}. Every term has the key t.
- (R3) If t < max E: every term has the key max E (the key does not change).
So a red flip never lowers a key. The blue mirror (F-blue): for psi = psi_{t, sigma_0 ∪ tau'} with t < m', tau' ⊆ (t, m'),
(psi - 1) h'_F = c (-1)^{|tau'|} [tau' ⊆ F_>] sum_{S ⊆ tau'} (-1)^{|S|} h'_{F_< ∪ {t} ∪ S}, with c as above; a blue flip
never raises a blue key; (B1) t < min F gives -(-1)^{|tau'|} [tau' ⊆ F] r'_{t,tau'} (key t); (B2) t = min F gives
-2 (-1)^{|tau'|} [tau' ⊆ F minus {t}] r'_{t,tau'} (key t).

**1.4 Where a flip acts.** If P ∩ (-inf, m] = pi_0 and t > m, then phi_{t,P} fixes every red word outside o (such a word
differs from pi_0 at a level <= m < t). So in a tensor of h-words at disjoint fibre balls, phi_{t,P} acts only on the factor
at o. A red flip at a level t <= m maps the ball o onto a ball o'' at the same level, and maps h_E (relative to o) to h_E
(relative to o''); it does not change any key. ([flrall] Step 1, Lemma 3.1.)

**1.5 Twin and sign steps.** Let a ball b have the h-words of the alive terms, all with key <= M at b.
- *Twin step* (key M, word pi with max pi = M, level t in (M, next level)): phi_{t, pi_0 ∪ pi}. By (R1), a term with word E
  at b survives iff pi ⊆ E. Since M ∈ pi and max E <= M, this means max E = M and E ⊇ pi. Its factor becomes
  -(-1)^{|pi|} r_{t,pi} (key t).
- *Sign step* (key M, word pi with max pi = M): phi_{M, pi_0 ∪ (pi minus {M})}. Put pi' = pi minus {M}. By (R2), a term with
  key M survives iff pi' ⊆ E, and its factor becomes -2(-1)^{|pi'|} r_{M,pi'}. By (R1), a term with key k < M survives iff
  pi' ⊆ E, and its factor becomes -(-1)^{|pi'|} r_{M,pi'}: its key rises from k to M.
If pi is maximal for inclusion among the words of key M at b, then "max E = M and E ⊇ pi" forces E = pi. In a twin step
one must take pi maximal among the words of key M that are of *deep* kind (§3), and a word of signed kind E ⊋ pi then
rises to t and dies by its type (§3). The blue steps are the mirror (minimum, level t' just below N, suffixes).

---

## 2. Step 5.0 (reduction) and Step 5.1 (type filtration) in full

Throughout §2-§8, F is a field with char F != 2, unless a statement says "every field".

**2.1 Cited facts.** All are CONFIRMED or REPAIRED in the checks.
- (A1) [flrall] Thm 3.6 (FL_r, every field; REPAIRED by the maxfirst rule, [V1] §4-5): Lin_F(X^a x Lambda^c) has finite
  length for all a, c. By the reversal theta (it normalises G and maps red to blue), Lin_F(Y^b x Lambda^c) has finite length.
- (A2) [flrall] §3.1-3.3: Lemma 3.1 (fibres), the filtration of Lin(Sigma) by the pieces G_J, Lemma 3.3 (cherry lemma),
  the position filtration of G_[a], Lemma 3.4. In char != 2 every position piece is of kind (K1): pieces of kind (K2)
  come only from the char-2 isomorphism of Lemma 3.4. The mirror statements hold for blue orbits by theta.
- (A3) [flrall] Lemma 3.2 (N-transitivity) and its mirror for N_b.
- (A4) [F] Lemma 1.1 ((F3) of [fpmix]): a subspace of a subquotient of Lin(T^d) is a G-submodule iff it is stable under
  all flips of both colours and all reindexings.
- (A5) [G] (F1) ((F5) of [fpmix]): the G-orbit of a tuple of leaves of both colours and levels is fixed by the equality
  pattern, the colours, and the weak order of all its levels (red splits, blue splits, markers), with their roles.
- (A6) [fpgen] Lemma 2.2 with [YBK] ((F4) of [fpmix]): for a finite set K of levels, Lin(Lambda^c) has finite length over
  Aut(Q)_K.

**Step 5.0 (reduction).** Claim: if Lin_F(Pi_r (x) Pi_b) has finite length for every pair of fully deep pieces (for all
a, b, c), then Lin_F(X^a x Y^b x Lambda^c) has finite length for all a, b, c. PROVED.

*Proof.* Strong induction on a + b, for all c at once. If a = 0 or b = 0, use (A1). Let a, b >= 1.
1. X^a x Lambda^c is the disjoint union of its G-orbits Sigma_r, and Y^b is the disjoint union of its G-orbits Sigma_b.
   So Lin(X^a x Y^b x Lambda^c) = Lin(X^a x Lambda^c) (x) Lin(Y^b) = ⊕ Lin(Sigma_r) (x) Lin(Sigma_b), a finite sum
   (finitely many orbits by (A5)). The product Sigma_r x Sigma_b need not be one orbit; this is not used.
2. If Sigma_r has two equal leaf entries, then Sigma_r is G-isomorphic to an orbit of X^{a'} x Lambda^c with a' < a, and
   Lin(Sigma_r) (x) Lin(Sigma_b) is a summand of Lin(X^{a'} x Y^b x Lambda^c). The induction covers it. The same holds
   for Sigma_b. So let both orbits have distinct leaves.
3. By (A2), Lin(Sigma_r) has a finite filtration whose layers are the cherry pieces G_J (J ≠ [a]) and the fully deep pieces
   Pi_r. Lin(Sigma_b) has the mirror filtration. Over a field, the tensor product of two finitely filtered modules has a
   finite filtration whose layers are the products of the layers (filter by A_i (x) B first, then each
   (A_i/A_{i-1}) (x) B by (A_i/A_{i-1}) (x) B_k; (x) is exact over F).
4. A layer G_J (x) P_b with J ≠ [a]: by the cherry lemma G_J is a subquotient of Lin(X^{a'} x Lambda^{c+a-1}) with a' < a,
   and P_b is a subquotient of Lin(Y^b). So G_J (x) P_b is a subquotient of
   Lin(X^{a'} x Lambda^{c+a-1}) (x) Lin(Y^b) = Lin(X^{a'} x Y^b x Lambda^{c+a-1}). The induction covers it.
   A layer P_r (x) G'_J with a blue cherry piece G'_J: G'_J is a subquotient of Lin(Y^{b'} x Lambda^{b-1}), b' < b, so the
   layer is a subquotient of Lin(X^a x Lambda^c) (x) Lin(Y^{b'} x Lambda^{b-1}) = Lin(X^a x Y^{b'} x Lambda^{c+b-1}).
   The induction covers it.
5. The remaining layers are Pi_r (x) Pi_b with both pieces fully deep. In char != 2 they are of kind (K1) (A2).
A module with a finite filtration whose layers have finite length has finite length. ∎

**2.2 States.** Fix Sigma_r (a distinct red leaves, c markers), its group Gamma_r = {sigma in Sym(a) : (y o sigma, L) in
Sigma_r}, and a red position type delta_r. A *red state* is X = h_{E_1} (x) ... (x) h_{E_a} (x) (s, L), where s is a coarse
skeleton of Sigma_r (an ordered tuple of fibre balls; coordinate j lies in the ball s_j at the split level m_j), E_j is an
h-word relative to s_j with position (delta_r)_j, and L is a marker tuple. The classes of the red states form a basis of
Pi_r ([flrall] §3.3). The *red keys* are M_j(X) = max E_j. The blue states Z (blue skeleton s', blue h-words F_i, blue keys
n_i(Z) = min F_i, blue position type delta_b relative to the blue splits below the blue split m'_i of coordinate i) are the
mirror; Sigma_b has no markers. The states X (x) Z form a basis of Pi_r (x) Pi_b.

Two facts on Gamma: every sigma in Gamma_r preserves every red split (m_{sigma(j)} = m_j, [flrall] Step 2), and the
skeleta s o sigma (sigma in Gamma_r) of one coarse skeleton s have the same set of balls. I call this set of balls the
*ball set* of s. The Gamma_r-orbit of s is the set of skeleta of Sigma_r with this ball set. Proof of the inclusion
"⊇": let (y, L), (y', L') ∈ Sigma_r have skeleta s and s' with the same ball set, so s'_j = s_{tau(j)} for a permutation tau.
Leaves in two disjoint open balls have the split of the balls, so lambda(y'_j, y'_k) = lambda(y_{tau(j)}, y_{tau(k)}). Some g ∈ G
maps (y, L) to (y', L'); alpha_g maps the finite set of split values of y onto the set of split values of y', which is the
same set, and it keeps the order. An order-preserving bijection of a finite set onto itself is the identity. So
lambda(y_j, y_k) = lambda(y_{tau(j)}, y_{tau(k)}) for all j, k, and (y o tau, L) has the order type of (y, L) with roles. By (A5),
tau ∈ Gamma_r.

**Step 5.1 (order type and type filtration, every field).** Let omega(X (x) Z) be the weak order, with roles, of the set of
all red splits, all markers and all blue splits of X (x) Z. Define the *type* beta(X (x) Z) as the tuple of the entries
- (T1) rel(n_i, lambda) for every blue coordinate i and every red split and every marker lambda (by role);
- (T2) rel(M_j, lambda') for every red coordinate j and every blue split lambda' (by role);
- (T3) rel(M_j, n_i) for all red coordinates j and blue coordinates i.
Order the entries (T1) by ">" before "=" before "<", and the entries (T2), (T3) by "<" before "=" before ">". Order the
types coordinatewise.

**Lemma 2.1.** (1) For each order type omega, the span of the states with this omega is a G-submodule, and Pi_r (x) Pi_b is
the direct sum of these submodules. (2) In one omega-part, for every up-set O of types, the span of the states of type in O
is a G-submodule. So every omega-part has a finite G-filtration whose layers M_beta have as a basis the classes of the
states of type beta. PROVED (every field).

*Proof.* By (A4) it is enough to check flips and reindexings.
- A reindexing alpha~ maps a state to a state (letters, keys, splits and markers are moved by alpha), and it keeps every
  relation. So it keeps omega and beta.
- A red flip phi is a group element. It acts on X (x) Z as (phi X) (x) Z, and on X coordinate by coordinate:
  phi(h_{E_1} (x) ... (x) h_{E_a} (x) (s, L)) = (phi h_{E_1}) (x) ... (x) (phi h_{E_a}) (x) (phi s, L). For each j, §1.3-1.4 give:
  phi h_{E_j} = h_{E_j} (relative to s_j or to its image ball) plus terms whose keys are >= max E_j. A term whose key leaves
  the position (delta_r)_j has a higher position, so it is 0 in Pi_r. So phi X is a combination of states X' with the same
  splits and markers and with M_j(X') >= M_j(X) for all j. Blue keys, blue splits and Z do not change. So omega does not
  change, the entries (T1) do not change, and the entries (T2), (T3) weakly rise.
- A blue flip is the mirror: blue keys weakly fall, so (T1) and (T3) weakly rise, and (T2) and omega do not change.
So the type of every state in the image of a state of type beta is >= beta. The type takes finitely many values. ∎

**2.3 Kinds.** Fix a layer M_beta. The *labels* of a red coordinate j are: the red splits and markers above m_j (its
relevant levels; their relations to M_j form (delta_r)_j), all blue splits, and all blue keys. The labels of a blue
coordinate i are: the blue splits below m'_i (their relations to n_i form (delta_b)_i), all red splits, all markers, and
all red keys. (The red splits and markers <= m_j are < M_j, and the blue splits >= m'_i are > n_i; so they never equal the
key, and the kind does not depend on them.) A coordinate is of *signed kind* if its key equals the value of one of its labels, and of *deep kind*
otherwise. Every relation of a key to a label is an entry of delta_r, delta_b or beta. So **the kind of a coordinate is
the same in all states of M_beta**: it is a function of the coordinate index. A red coordinate of signed kind is a signed
ball of Pi_r ("at l"), or a deep leaf or gap ball whose key equals a blue split or a blue key. A blue coordinate of signed
kind is a blue signed ball (key = a blue split below m'_i), or a blue deep leaf or blue gap ball whose key equals a red
split, a marker or a red key. (For [fpmix] §6 item 3 and (a) of the task: a blue key may equal a red key of signed red
kind; then both coordinates are of signed kind, and each colour treats the other key as a label.)

---

## 3. The extreme-key-first lemma, stated with the term sets (a full proof)

I restate [fpmix] Lemma 2.2 in the form that §5 and §6 use. I write it for maxfirst (red). The blue form (minfirst) is
the mirror: reverse every order of levels.

**3.1 Setting.** There is a finite set of *balls*, and a finite set of *terms* (states). Each term X has exactly one
coordinate at each ball; the coordinate of X at a ball b depends on X (through its labelling). A coordinate j of X has a
*value* v_X(j) (its key). There is a finite set of *labels*; each label R has a value R(X) in each term X (it may depend on
X). There is a relation "R is relevant to j" between labels and coordinate indices; it does not depend on the term. Each
coordinate j has a level m_j, the same in all terms, with v_X(j) > m_j for all X.
- (C1) If R is relevant to j, then rel(v_X(j), R(X)) is the same for all terms X.
- (C2) If R is not relevant to j, then R(X) <= m_j for all terms X.
- (C0) The kind of j (signed if v_X(j) = R(X) for some relevant R, deep otherwise) is the same for all X. (This follows
  from (C1).)
The *class* of a term is the family of all relations rel(v_X(j), R(X)) for relevant pairs (j, R). By (C1) all terms have
the same class.

**3.2 Steps.** The balls are processed one at a time. At step s the rule picks an unprocessed ball b_s with the largest
current maximum M_s = max of v_X(coordinate of X at b_s) over the alive terms X. If some alive term has a deep coordinate
of value M_s at b_s, the step is a *twin step* (level t_s just above M_s, below every other value and label value that
is > M_s; equal maxima of twin steps get equal levels t_s). Otherwise it is a *sign step* at the level M_s. The word pi_s
is chosen maximal among the words of value M_s at b_s of the alive terms of the kind of the step.

**3.3 Effect of one step** (checked against the flip formulas in §4). After step s the alive terms are:
- (E1) the *exact* terms: their coordinate at b_s has the kind of the step, the value M_s and the word pi_s. Their class
  does not change.
- (E2) at a sign step only, the *polluters*: their coordinate j at b_s is of deep kind, has a value k < M_s, the word
  contains pi_s minus {M_s}, and no label relevant to j has its value in (k, M_s]. A polluter gets the value M_s at b_s,
  and its class does not change.
All other terms die (their images are 0 in the layer). The values at the unprocessed balls do not change. An alive term
keeps its class. Label values do not change during the phase.

**Lemma 3.1 ([fpmix] Lemma 2.2).** Under the rule of 3.2, no term that survives all steps was a polluter at any step. So
every final survivor is exact at every ball. PROVED.

*Proof.* The values at the unprocessed balls do not change, and terms only die. So M_1 >= M_2 >= ..., and
(P) at step s every alive term has all its values at the unprocessed balls <= M_s.
Suppose that some final survivor was a polluter. Let s be the first step at which some final survivor T is a polluter.
Step s is a sign step at b = b_s. Some alive term A has at b a coordinate j_A of signed kind with value M_s, so
M_s = R(A) for a label R relevant to j_A. Let j_T be the coordinate of T at b. It is of deep kind, its value is k < M_s,
and no label relevant to j_T has its value in (k, M_s].
Let P_>, P_=, P_< be the sets of coordinate indices j with v_X(j) > R(X), = R(X), < R(X). By (C1) and (C2) these sets do not
depend on X (if R is not relevant to j, then j is in P_> for all X). An alive term keeps its class, so a processed
coordinate of an alive term stays in its set. j_A is in P_=. j_T is not in P_=, because it is of deep kind (if R is
relevant to j_T) or because it is in P_> (if R is not relevant).
Claim (a): every coordinate of A at a processed ball b_r (r < s) is in P_> or P_=. Let v be the value that A had at b_r
before step r. A survived step r. So v = M_r >= M_s (exact), or v < M_r and no label relevant to the coordinate has its value
in (v, M_r] (polluter). If v < M_s = R(A), then R(A) lies in (v, M_r]. R is relevant to the coordinate, since otherwise
R(A) <= m < v by (C2). So the coordinate would have died. Hence v >= R(A).
Case 1: j_T in P_<. Then R is relevant to j_T, and R(T) > k. Since R(T) is not in (k, M_s], R(T) > M_s. A coordinate of T in
P_> or P_= has a value >= R(T) > M_s (or, if R is not relevant to it, a value > m >= R(T)). By (P) it lies at a processed
ball. So |P_>| + |P_=| <= s - 1. But by claim (a), A has s - 1 coordinates in P_> ∪ P_= at the processed balls, and j_A in
P_= at b. So |P_>| + |P_=| >= s. Contradiction.
Case 2: j_T in P_>. Then R(T) < k < M_s. A coordinate of A in P_> has a value > R(A) = M_s, so by (P) it lies at a processed
ball: |P_>| <= s - 1. T was exact at every step r < s (choice of s), so its value at b_r is M_r >= M_s > R(T): its s - 1
processed coordinates are in P_>. With j_T this gives |P_>| >= s. Contradiction. ∎

**Lemma 3.2 (no kind mismatch; new).** Let Y be a term whose word at every ball b_r is the chosen word pi_r (so its value at
b_r is M_r). Then the coordinate of Y at b_r has the kind of step r, for every r. PROVED.

*Proof.* Suppose not. Let s be the first step where the kind differs. At every step r < s, Y has the word pi_r and the
kind of step r at b_r, so Y is exact at step r (E1) and is alive at step s. Let j' be the coordinate of Y at b_s.
(i) Step s is a sign step and j' is of deep kind. Then Y is an alive term with a deep coordinate of value M_s at b_s, so
step s is a twin step by 3.2. Contradiction.
(ii) Step s is a twin step and j' is of signed kind: M_s = R(Y) for a label R relevant to j'. Some alive term X has at b_s a
coordinate j of deep kind with value M_s. Define P_>, P_=, P_< for R as above; j' is in P_=. Y has the value M_r at b_r, and
M_r >= M_s for r < s, M_r <= M_s for r > s.
Case R(X) > M_s. As in Case 1 above, every coordinate of X in P_> ∪ P_= lies at a processed ball, so |P_>| + |P_=| <= s - 1.
The coordinates of Y at b_1, ..., b_{s-1} have values >= M_s = R(Y), so they are in P_> ∪ P_= (by (C2) if R is not relevant).
With j' this gives |P_>| + |P_=| >= s. Contradiction.
Case R(X) < M_s. Then j is in P_>. The coordinates of X at the processed balls are in P_> (exact: value M_r >= M_s > R(X);
polluter with old value v: R(X) is not in (v, M_r], and R(X) < M_r, so R(X) < v, and v ≠ R(X) because a polluter is of deep
kind). So |P_>| >= s. A coordinate of Y in P_> has a value > M_s, so it lies at some b_r with r < s: |P_>| <= s - 1.
Contradiction. (R(X) = M_s is impossible: j is of deep kind, and if R is not relevant to j, then R(X) <= m_j < M_s.) ∎

**Corollary 3.3 (the identity (\*)).** Let the terms be the states of u on the skeleta with the ball set of a skeleton s_0
of a state of u, and apply the a operators phi_s - 1 of the steps to u. Then

  P u = kappa * sum_{sigma} (C . sigma) (x) m_sigma,    kappa = prod_s kappa_s != 0,

where kappa_s = -(-1)^{|pi_s|} (twin step) or -2 (-1)^{|pi_s| - 1} (sign step), C is the tensor of the step factors
(r_{t_s, pi_s} at a twin step, r_{M_s, pi_s minus {M_s}} at a sign step; relative to the balls of s_0), sigma runs over the
labellings of the ball set, and m_sigma is the vector of the coefficients of u at the states on sigma whose words are
exactly (pi_s)_s (over all marker tuples, or all data of the other colour). The vector m = (m_sigma) is not 0. PROVED.

*Proof.* States on other skeleta die (§4.4). By Lemma 3.1 the final survivors are the exact terms at every step. By
Lemma 3.2, a state with the words (pi_s) at all balls has the right kind at every ball, so it is exact at every step and
survives. Each step multiplies an exact term by kappa_s and replaces its factor at b_s by the step factor (§1.5). Distinct
surviving states have distinct pairs (sigma, other data), so their images kappa (C . sigma) (x) (other data) are linearly
independent. The term chosen at the last step is exact at the last step, so it is a final survivor; its coefficient is
not 0. So m ≠ 0. ∎

*Remark.* Without Lemma 3.2, (\*) must be read with m_sigma = 0 for the labellings whose coordinates have the wrong kind
at some ball (an exact word alone does not give survival: a state with a signed coordinate of the chosen word at a twin
ball dies, by 4.1). Under the extreme-key-first rule this precaution is empty, by Lemma 3.2. The proof of Lemma 3.2 uses
the rule (through (P)); for a fixed order I do not claim it. In all computations of §10 the number of such states
("mismatch_kind_terms") is 0, also in the fixed-order controls; so the computations do not separate the two readings.

---

## 4. The effect list (E1), (E2) checked against the flip formulas

Fix a layer M_beta and a phase. I check 3.3 for every kind of coordinate. "Dies" means: the image is 0, or every state in
the image has a type > beta (so it is 0 in M_beta, a subquotient), or a position > delta (0 in the piece).

**4.1 Red coordinates at a red step** (ball b with fibre ball o, prefix pi_0; maximum M; word pi). Let the coordinate of a
term at b have the word E, the key k = max E <= M, and the kind kappa.

Twin step: phi = phi_{t, pi_0 ∪ pi}, M < t, no value or label value in (M, t].
- k < M: M ∈ pi but M ∉ E, so pi ⊄ E, and (R1) gives 0. Dies.
- k = M, E ⊉ pi: (R1) gives 0. Dies.
- k = M, E ⊇ pi, kind deep: E = pi (pi is maximal among the deep words of key M). (R1) gives -(-1)^{|pi|} r_{t,pi}: all
  states have the key t. Every label value R(X) satisfies rel(t, R(X)) = rel(M, R(X)), because M ≠ R(X) (deep) and no label
  value lies in (M, t]. So the class and the type do not change. Exact (E1).
- k = M, E ⊇ pi, kind signed: the key moves from M = R(X) to t > R(X). The entry rel(key, R) changes from "=" to ">". If R is
  a red relevant level, the position rises (0 in Pi_r). If R is a blue split or a blue key, an entry (T2) or (T3) rises.
  Dies. (This is the case of a signed word E ⊋ pi, and of a signed word E = pi on another labelling.)
Sign step: phi = phi_{M, pi_0 ∪ pi'} with pi' = pi minus {M}. By the rule, every coordinate of key M at b is of signed kind.
- k = M: (R2) gives -2 (-1)^{|pi'|} [pi' ⊆ E] r_{M,pi'}. By maximality, pi' ⊆ E forces E = pi. The key stays M. Exact.
  (For a signed ball "at l" of Pi_r the image is the line -2(-1)^{|pi'|} eps_{B(M, pi_0 ∪ pi')}, as in [flrall] Step 2;
  for a deep leaf or a gap ball whose key equals a blue split or a blue key, it is the pair r_{M,pi'} with split M; this is
  [fpmix] §4.2, and (R2) gives it directly.)
- k < M, pi' ⊄ E: (R1) gives 0. Dies.
- k < M, pi' ⊆ E, kind signed: the key rises from k = R(X) to M. The entry "=" breaks. Dies.
- k < M, pi' ⊆ E, kind deep: (R1) gives -(-1)^{|pi'|} r_{M,pi'}, all with key M. For a label R relevant to the coordinate,
  rel(M, R(X)) = rel(k, R(X)) iff R(X) is not in (k, M]. For a label R not relevant to it, R(X) <= m_j < k by (C2), and the
  relation stays ">". So the state keeps its type iff no relevant label value lies in (k, M]. This is (E2) (polluter), or it dies.
- Gap ball closed at a level l (a red split or a marker above m_j): if M >= l, then l lies in (k, M] (k < l), so it dies.
  This is the case "a flip at or above the closing marker acts trivially" of [fpmix] §6 item 1: read as closed balls at l,
  the flip fixes the coordinate and phi - 1 gives 0; read in the h-basis, the key reaches the position >= l, which is 0 in
  Pi_r. Both readings give "dies".
No other case exists: k > M is impossible (M is the maximum over the alive terms; the foreign states are treated in 4.4).

**4.2 Values at the other balls.** By §1.4, phi acts only on the factor at b. The keys and words at the other red balls, the
blue factor, all splits and all markers do not change. So the values at the unprocessed balls and all label values (red
levels, blue splits, blue keys) do not change during a red step.

**4.3 Blue coordinates at a blue step.** The mirror of 4.1 by (F-blue): replace max by min, "t just above M" by "t' just below
N", (k, M] by [N, k), prefixes by suffixes. The blue kinds: a blue signed ball "at a blue split lambda' < m'_i"
(position of Pi_b), or a blue deep or gap coordinate whose key equals a red split, a marker or a red key. A blue gap ball
closed at a blue split lambda' (lambda' < n_i < next blue split): a blue step at a level N <= lambda' puts lambda' into [N, k),
so the coordinate dies. Blue flips fix red words, red keys, red splits and markers (§1.1), so the labels of the blue phase
do not move.

**4.4 States on other skeleta die.** Let s_0 be a skeleton of the colour of the phase, with balls b_1, ..., b_a (pairwise
disjoint fibre balls). Let a state have a skeleton s with another ball set. Expand it into tensors of leaves z = (z_1, ..., z_a)
with z_j in s_j. Each flip phi_b of the phase fixes every leaf outside the ball b and maps b to itself (§1.4). So
(phi_b - 1) z = 0 unless some z_j lies in b, and the leaves of the image lie in the same balls as before. So the product of
the a operators is 0 on z unless every ball b_r contains exactly one leaf. In that case let z_j lie in b_r. The split of two
leaves in two disjoint open balls is the split of the balls. So m_j(z) = max_{k ≠ j} lambda(z_j, z_k) is the split level m_r
of b_r in s_0, and s_j = o_{m_r}(z_j) = b_r. So s has the ball set of s_0, a contradiction. Hence the product kills the state.
(This is [flrall] Step 2 and the V1 repair of the term sets. In the blue phase the red skeleton is arbitrary; in the red
phase the blue factor is already fixed.)

**4.5 Conclusion.** (E1), (E2), "all others die", "values at unprocessed balls fixed", "labels fixed" and "alive terms keep
their class" hold for red steps with the labels of 2.3 and for blue steps with the mirror labels. The only facts used are
(F-red), (F-blue), §1.4, and the definition of the type. No case uses a division other than by 2.

---

## 5. Step 5.2: the blue phase (minfirst) with the red keys as labels

Fix 0 ≠ u in M_beta (a layer of an omega-part of Pi_r (x) Pi_b), written in the basis of the states of type beta.

**Choice of the terms.** Let s_0^b be the blue skeleton of a state of u. The *blue terms* are the states of u whose blue
skeleton has the ball set of s_0^b (equivalently, lies in the Gamma_b-orbit of s_0^b, §2.2), with any red state (any red
skeleton, any red words, any marker tuple). The b blue balls are the balls of s_0^b.

**Labels and the hypotheses.** For a blue coordinate i the labels are:
- the blue splits below m'_i, relevant to i (fixed values, because all blue terms have the ball set of s_0^b);
- the blue splits >= m'_i, not relevant to i;
- every red split (by role) and every marker, relevant to every blue coordinate (values depend on the term: the red
  skeleton and the marker tuple vary);
- every red key M_j (one label for each red coordinate j), relevant to every blue coordinate (values depend on the term).
Mirror (C1): rel(n_i(X), R(X)) for a relevant R is an entry of (delta_b)_i (blue splits below m'_i), of (T1) (red splits,
markers) or of (T3) (red keys). These entries are the same in all states of M_beta. Mirror (C2): a label that is not
relevant to i is a blue split >= m'_i, and every value n_i < m'_i (letters of a blue h-word in the fibre ball at m'_i).
The levels m'_i are the same in all blue terms (Gamma_b preserves the blue splits).
Labels fixed: only blue flips are applied, and they fix red words, red keys, red splits and markers (4.3).
Effect list: 4.3 (mirror of 4.1) for all blue kinds: blue deep leaves, blue gap balls (closed at a blue split), blue signed
balls (at a blue split), and blue deep or gap coordinates whose key equals a red split, a marker or a red key.

**Result of the blue phase.** By the mirror of Lemma 3.1, Lemma 3.2 and Corollary 3.3 (the "other data" of a term is its
red state):

  P_b u = kappa_b * sum_{sigma_b} w_{sigma_b} (x) (C_b . sigma_b),   (5.1)

where sigma_b runs over the labellings of the ball set of s_0^b, C_b is the tensor of the blue step factors
(r'_{t'_k, tau_k} at a twin ball k, r'_{N_k, tau_k minus {N_k}} at a sign ball), and w_{sigma_b} = sum_X c(X (x) Z_{sigma_b}) X is
a red vector: Z_{sigma_b} is the blue state on sigma_b with the chosen words tau_k, and c(.) is the coefficient in u. Some
w_{sigma_b} is not 0. Every blue state that occurs in C_b . sigma_b has the key N'_k at the ball k, where N'_k = t'_k (twin)
or N_k (sign). For every red state X in the support of w_{sigma_b}, the vector X (x) (C_b . sigma_b) is a combination of states
of type beta (exact survivors keep the type, 4.1/4.3), all with the same keys.

**Precision on the twin levels.** t'_k is chosen just below N_k, below no other value: no blue split, red split, marker,
red key or letter of any state of u lies in [t'_k, N_k). Equal blue twin keys N_k = N_{k'} get equal levels t'_k = t'_{k'}.
This is allowed: the twin at ball k' acts only inside the ball k' (§1.4), and its effect there is 4.3. (fpmix §2.2 says "a
fresh level"; for equal keys the level must be the same, as in [flrall] Step 2 "put t_i = t_j when M_i = M_j", because the
level map of Step 5.4 must send both twin levels to the same key.)

**Remark 5.1 (where the order rule is needed in the blue phase).** The red keys are labels whose values vary from term to
term. So blue polluters exist: a term T with a blue deep coordinate of key k > N_k at the ball k, where the sign step at N_k
comes from a term A with a blue key equal to its own red key or marker, and T has no red key, red split or marker in
[N_k, k). This is the mirror of [fpmix] Example 2.1 with a red key in the role of the marker. The minfirst rule is needed
here. §10.2 (`ex_blue.py`) gives an explicit blue polluter with a red key as the label: with the blue order (A', B') the
identity (\*) fails, and with minfirst it holds. The phase-split controls of §10.4 (reversed fixed order in the blue phase
only) also fail in random vectors.

**Remark 5.2 (blue gap and blue signed positions, (b) of the task).** For b = 3 the blue skeleton has two blue splits
p' < q' (blue leaves are close when the split is small): the cherry (two leaves with split p') and one leaf with split q'.
The third coordinate has the blue relevant level p' below q', so its position is "deep" (n < p'), "at p'" (signed) or "gap
above p'" (p' < n < q'). Gamma_b swaps the cherry and fixes the third leaf. (C1) for the third coordinate and the label p'
is its position (delta_b)_3. Mirror (C2) holds: the only non-relevant label is q' >= m'_3 = q'. The third coordinate
never shares a Gamma_b-orbit with the cherry coordinates, but its kind matters for the Lemma 3.1 count: in the proof the
sets P_>, P_=, P_< run over all blue coordinates, including the third one. The proof of Lemma 3.1 does not use Gamma at
all; it uses only (C1), (C2) and the step effects.

---

## 6. Step 5.3: the red phase (maxfirst) with the blue keys N'_k as labels

**Choice of the terms.** Let v_b = P_b u (5.1). Choose s_0^r as the red skeleton of a red state X in the support of some
w_{sigma_b} (the V1 precision: from the blue-isolated vector, not from u; a red skeleton of u may have no surviving state).
The *red terms* are the pairs (X, sigma_b) with X in the support of w_{sigma_b} and with red ball set that of s_0^r. The
"state" of the term is X (x) (C_b . sigma_b), a combination of states of type beta with the same keys (§5).

**Labels and the hypotheses.** For a red coordinate j the labels are:
- the red splits and markers above m_j, relevant to j (red splits have fixed values on the red terms; markers depend on
  the term);
- the red splits and markers <= m_j, not relevant to j;
- every blue split (by role), relevant to every red coordinate (fixed values: all red terms carry the blue ball set of s_0^b);
- every blue key n_i (one label for each blue coordinate i), relevant to every red coordinate; its value in the term
  (X, sigma_b) is N'_{sigma_b(i)}.
(C1): rel(M_j(X), R) for a relevant R is an entry of (delta_r)_j, (T2) or (T3) of the type of X (x) (C_b . sigma_b), which is
beta. (C2): a non-relevant label is a red split or marker <= m_j, and M_j > m_j. Labels fixed: red flips fix blue words,
blue keys, all splits and markers (4.2). Effect list: 4.1 with the term (X, sigma_b); the blue factor does not change.

**Which labels can pollute in the red phase.** A polluter needs a label R relevant to j_A with R(A) = M_s, and no label
relevant to j_T in (k, M_s]. If R is a blue split or a blue key, then R(A) is one of the values {blue splits} ∪ {N'_k}, and
this set of values is the same for every red term (every term has one blue coordinate at each blue ball). These labels are
relevant to j_T, so M_s = R(A) is a relevant label value of T in (k, M_s], and T dies. If R is a red split above m_{j_A}:
its value is fixed; if R is relevant to j_T it blocks T in the same way; if not, R <= m_{j_T} < k by (C2), which contradicts
R = M_s > k. So **in the red phase only the markers can produce polluters**, exactly as in [flrall]. In the blue phase,
the red keys, the red splits (term-dependent there) and the markers can produce polluters (Remark 5.1). This explains
why [V1] found red-first and blue-first orders both exact: both phases are covered by Lemma 3.1.

**Result of the red phase.** By Lemma 3.1, Lemma 3.2 and Corollary 3.3:

  P u := P_r P_b u = kappa_r kappa_b * sum_{sigma_r, sigma_b} (C_r . sigma_r) (x) (C_b . sigma_b) (x) m_{sigma_r, sigma_b},   (6.1)

where m_{sigma_r, sigma_b} = sum_{L'} c(state on (sigma_r, sigma_b) with the red words pi_b, the blue words tau_k and the markers
L') L' is the vector of the coefficients of u at the states with exact words in both colours, and m ≠ 0. The states of u
with exact words are exactly the final survivors (Lemma 3.2 in both phases).

**Precision on the red twin levels.** t_b is chosen just above M_b, closer to M_b than every other level of every state
of u and than every blue twin level t'_k already chosen. Equal red twin keys get equal levels.

---

## 7. Step 5.4: the single level map, the extraction by N_r x N_b, cells and finiteness

Notation of (6.1). Let S be the set of final survivors (the states of u with exact words in both colours). Let F_u be the
finite set of: all red splits of s_0^r, all blue splits of s_0^b, all markers of the states in S, the keys M_b of the red
sign steps and the keys N_k of the blue sign steps. Let T_r = {t_b : b a red twin ball}, T_b = {t'_k : k a blue twin ball}.

**Lemma 7.1 (Remark 5.2 of [fpmix], with proof).** (a) For a red twin ball b, M_b is not in F_u and is not equal to N_k for any
blue ball k. (b) For a blue twin ball k, N_k is not in F_u. (c) The map f defined by f(x) = x on F_u, f(t_b) = M_b,
f(t'_k) = N_k is well defined, injective and strictly increasing. So f extends to some alpha in Aut(Q). PROVED.

*Proof.* (a) Let X ∈ S. Its coordinate j at b is of deep kind (it survived a twin step). So M_b differs from every label
value of j in X: the red splits and markers above m_j, all blue splits, and all blue keys of X after the blue phase, that
is all N'_k (X has one blue coordinate at each blue ball). Markers and red splits <= m_j are < M_b. So M_b is not a split
and not a marker of X. M_b is not a red sign key M_{b'}: M_{b'} is the value of a label R relevant to the coordinate j' of X
at b'. If R is a blue split or blue key, it is also a label of j, so M_{b'} ≠ M_b. If R is a red split or a marker above
m_{j'}: either it is above m_j, so it is a label of j and differs from M_b; or it is <= m_j < M_b. M_b ≠ N_k for a blue sign
ball k (N_k = N'_k is a label value). For a blue twin ball k: the blue coordinate i of X at k is of deep kind, so N_k
differs from every red key of X, in particular from M_b (X keeps its red key M_b at b: X has the exact word pi_b). So
M_b ≠ N_k for all k. Every state of S has the word pi_b at b, so the argument applies to each X ∈ S; the markers in F_u
are markers of states of S. So M_b ∉ F_u.
(b) Let X ∈ S, and let i be its blue coordinate at k. It is of deep kind, so N_k differs from every red split, marker and
red key of X, and from every blue split below m'_i; the blue splits >= m'_i are > N_k. The red sign keys M_b are red keys of
X. A blue sign key N_{k'} is the value of a label R' relevant to the blue coordinate i' at k'. If R' is a red split, a marker
or a red key, it is a label of i as well, so N_{k'} ≠ N_k. If R' is a blue split below m'_{i'}: it is below m'_i (then a label
of i, so ≠ N_k) or >= m'_i > N_k.
(c) Well defined: a point of T_r is not in F_u (it is chosen outside all levels of u; F_u consists of levels of states of
u), a point of T_b likewise, T_r ∩ T_b = ∅ (t_b is chosen closer to M_b than every t'_k, and t'_k ∈ T_b is not a key of u),
and equal twin keys have equal twin levels. Injective: by (a), (b), the values M_b, N_k, and the points of F_u are pairwise
distinct, except M_b = M_{b'} (then t_b = t_{b'}) and N_k = N_{k'} (then t'_k = t'_{k'}). Increasing: take x < y in the
domain. If both are in F_u, trivial. If x ∈ F_u and y = t_b: no point of F_u lies in [M_b, t_b] (M_b ∉ F_u and t_b is closer
to M_b than every level), so x < M_b. The cases (t_b, y ∈ F_u), (x ∈ F_u, t'_k), (t'_k, y ∈ F_u) are the same. If x = t_b and
y = t_{b'}: M_b ≠ M_{b'}, and the order of the t's is the order of the M's (each t is closer to its M than every other key).
If x = t_b, y = t'_k (or the converse): M_b ≠ N_k by (a); if M_b < N_k then M_b < t_b < t'_k < N_k, and if N_k < M_b then
t'_k < N_k < M_b < t_b. So the order is kept. A strictly increasing map between finite subsets of Q extends to an
automorphism of Q (Q is homogeneous). ∎

This is the content of [fpmix] Remark 5.2 ("no twin key equals a label"). The point that a red twin key cannot equal a
blue twin key N_k is (a): it holds because the survivor X has a deep blue coordinate at k and keeps its red key M_b.

**Lemma 7.2 (extraction).** Let v be the part of u at the states in S:
  v = sum_{sigma_r, sigma_b} ((⊗_b h_{pi_b}) . sigma_r) (x) ((⊗_k h'_{tau_k}) . sigma_b) (x) m_{sigma_r, sigma_b}.
If U is a G-submodule of M_beta with u ∈ U, then v ∈ U. PROVED.

*Proof.* P u ∈ U. Let alpha be as in Lemma 7.1, and alpha~ ∈ G its reindexing. alpha fixes all splits of s_0^r and s_0^b,
all markers of the states in S, and the sign keys. It maps every twin level to its key.
1. alpha~ maps the red step factor at a twin ball b (two words pi_0(b) ∪ pi_b and pi_0(b) ∪ pi_b ∪ {t_b}, read as leaves, or
   as closed balls at the closing level l(L') for a gap ball) to two words with the split M_b. It maps the factor at a sign
   ball (two words with the split M_b) to two words with the split M_b. Between two balls the splits are the splits of
   s_0^r, which alpha fixes. So the 2a red words of alpha~(C_r) have the same pairwise splits as the words of a tensor C'_r
   of pairs with the split M_b inside the ball b of s_0^r, for every b. The words of alpha~(C_r) may lie in other balls
   (alpha moves letters near the keys), but the splits match. By (A3) there is n_r ∈ N_r with n_r alpha~ (C_r) = C'_r (as
   tuples of words). The reading as closed balls at a level l commutes with every flip (a flip at d < l maps R_l(w) onto
   R_l(flip(w)); a flip at d >= l fixes R_l(w)). So the same n_r works for the gap balls, for every marker tuple.
   The mirror gives n_b ∈ N_b with n_b alpha~ (C_b) = C'_b (pairs with the split N_k inside the ball k of s_0^b).
2. n_r fixes all blue words and all levels; n_b fixes all red words and all levels; n_r and n_b commute. alpha~ fixes the
   markers of the states in S. A group element acts on C . sigma coordinate by coordinate, so g(C . sigma) = (gC) . sigma.
   So g = n_r n_b alpha~ maps (6.1) to kappa * sum (C'_r . sigma_r) (x) (C'_b . sigma_b) (x) m_{sigma_r, sigma_b} ∈ U.
3. Let D_r be any tensor of pairs with the split M_b inside the ball b (for all b), and D_b any tensor of blue pairs with the
   split N_k inside the ball k. The 2a words of D_r have the same pairwise splits as those of C'_r. By (A3), some n ∈ N_r
   maps C'_r to D_r; it fixes the blue words and the markers. With the mirror, sum (D_r . sigma_r) (x) (D_b . sigma_b) (x) m ∈ U.
4. The map (D_r, D_b) -> sum (D_r . sigma_r) (x) (D_b . sigma_b) (x) m is multilinear in the pairs at the balls. And
   h_{pi_b} = sum_{S ⊆ pi_b minus {M_b}} (-1)^{|S|} ([pi_0 ∪ S] - [pi_0 ∪ S ∪ {M_b}]) is a combination of pairs with the split
   M_b in the ball b; h'_{tau_k} likewise. So v ∈ U.
The kind of each coordinate plays no role in steps 3 and 4: for a signed ball "at l" of Pi_r, h_{pi_b} is again a combination of
pairs with the split M_b = l (in Pi_r, of the lines eps_c), and for a deep coordinate whose key equals a blue label, the
pairs with the split M_b are states of key M_b, of type beta. ∎

**7.3 Cells, multiplicity spaces and finiteness.** A *cell* kappa is a pair (C'_r, C'_b): a tensor of red pairs, one at each
ball of a red skeleton s^r (Gamma_r-orbit of a coarse skeleton of Sigma_r), and a tensor of blue pairs at the balls of a blue
skeleton s^b, with given splits, such that the vectors (C'_r . sigma_r) (x) (C'_b . sigma_b) (x) L' are combinations of states of
type beta for the allowed marker tuples L'. Let Omega_{kappa, sigma} be the set of allowed L' for the labelling sigma =
(sigma_r, sigma_b), A_kappa = ⊕_sigma Lin(Omega_{kappa, sigma}), and

  W_U(kappa) = { m ∈ A_kappa : sum_sigma (C'_r . sigma_r) (x) (C'_b . sigma_b) (x) m_sigma ∈ U }.

Let H(kappa) be the pointwise stabiliser in G of the words of kappa, and Lambda(kappa) the set of their pairwise splits.
- (1) h ∈ H(kappa) acts by h((C' . sigma) (x) L') = (C' . sigma) (x) alpha_h(L'). So Omega_{kappa, sigma} is H(kappa)-stable and
  W_U(kappa) is an H(kappa)-submodule of A_kappa. The image of H(kappa) in Aut(Q) is Aut(Q)_{Lambda(kappa)}: H(kappa) fixes the
  splits of its words; conversely, for alpha fixing Lambda(kappa), alpha~ maps the words of kappa to words with the same splits,
  and (A3) with its mirror gives n_r n_b with n_r n_b alpha~ ∈ H(kappa). N_r and N_b act trivially on markers. So the
  H(kappa)-submodules of A_kappa are its Aut(Q)_{Lambda(kappa)}-submodules.
- (2) W_U(g kappa) = alpha_g W_U(kappa) for g ∈ G (transport of structure; U is G-stable).
- (3) Injectivity. Let U ⊆ U' be G-submodules of M_beta with W_U(kappa) = W_{U'}(kappa) for all cells. Suppose U ≠ U'. Choose
  u ∈ U' minus U with the fewest states. §5-§6 and step 2 of Lemma 7.2 give a cell kappa (the pairs C'_r, C'_b at the
  balls of s_0^r, s_0^b) with m ∈ W_{U'}(kappa) = W_U(kappa), m ≠ 0. Steps 3-4 of Lemma 7.2, applied to U, give v ∈ U. Then
  u - v ∈ U' minus U, and it has fewer states (v is the part of u at the states in S, and S ≠ ∅). Contradiction.
- (4) Finitely many cell orbits. The G-orbit of a cell is the G-orbit of its tuple of at most 2a red and 2b blue words
  (with the kinds of the factors), and by (A5) it is fixed by the weak order of the pairwise splits, with roles. There are
  at most a - 1 + a red splits (the splits of s^r and the keys) and b - 1 + b blue splits. So there are finitely many orbits.
- (5) Bound. Let kappa_1, ..., kappa_K represent the cell orbits. By (2) and (3), U -> (W_U(kappa_k))_k is injective and keeps
  strict inclusions on the G-submodules of M_beta. By (1),

  length(M_beta) <= sum_k length_{Aut(Q)_{Lambda(kappa_k)}} (A_kappa_k) <= sum_k |Gamma_r| |Gamma_b| length_{Aut(Q)_{Lambda(kappa_k)}} Lin(Lambda^c),

  which is finite by (A6) (Omega_{kappa, sigma} is an Aut(Q)_{Lambda(kappa)}-stable subset of Lambda^c, so Lin(Omega) is a direct
  summand of Lin(Lambda^c)). PROVED.

---

## 8. Theorem 5.1, assembled

**Theorem 8.1 ([fpmix] Thm 5.1).** Let char F ≠ 2. For all a, b, c >= 0, Lin_F(X^a x Y^b x Lambda^c) has finite length. So
Lin_F(T^d) has finite length for every d: T has FL in characteristic ≠ 2. PROVED.

*Proof.* By Step 5.0 (§2.1) it is enough to show that Pi_r (x) Pi_b has finite length for every pair of fully deep pieces.
By Lemma 2.1 it has a finite filtration (omega-parts, then types) with the layers M_beta. By §7.3 (5) each M_beta has finite
length. The inputs of §7.3 are: the blue phase (§5: Lemmas 3.1, 3.2, Cor 3.3 in mirror form, with the hypotheses checked
in §5 and the step effects in §4.3), the red phase (§6: the same lemmas, hypotheses in §6, effects in §4.1), the level map
(Lemma 7.1) and the extraction (Lemma 7.2). The division by 2 occurs only in the sign steps (kappa_s = -2(-1)^{...}).
For the last statement: T = X ⊔ Y as a G-set. So T^d is the disjoint union of 2^d G-sets, one for each choice of
the colours of the d coordinates, and each of them is G-isomorphic to X^a x Y^b (a + b = d) by a permutation of the
coordinates. So Lin(T^d) is a finite direct sum of modules Lin(X^a x Y^b). Take c = 0. ∎

**Every field (the twin-only part).** In every field, a layer M_beta in which every coordinate of both colours is of deep
kind has finite length: only twin steps occur, kappa_s = -(-1)^{...} is a unit, there are no polluters (Lemma 3.1 is not
needed), and §7 holds without change. This is [fpmix] C10 (CONFIRMED in [V1]). In characteristic 2 the signed layers
remain open (the sign steps multiply by -2 = 0).

**What this reading adds to [fpmix] §5 and to the repair of [V1].** No step fails. The following points are not in
the write-up of [fpmix] §5 or of [V1] §5, and they are needed for a complete proof:
1. *Term sets* ([V1] repair): the blue terms have any red skeleton; s_0^r is taken from the blue-isolated vector (§5, §6).
2. *Kinds are coordinate functions* (§2.3), so "exact at ball b" is well defined on a labelling.
3. *No kind mismatch* (Lemma 3.2, new): under the extreme-key-first rule, a state with the chosen words at all balls has the
   right kind at every ball. Without it, (\*) as written in [fpmix] Lemma 2.2 ("m_sigma = the coefficients at the terms with
   the words (pi_b) exactly") would need the restriction to the labellings with matching kinds. The extraction of Lemma
   7.2 removes exactly the states in S; so Lemma 3.2 is what makes "the part of u at the exact words" the right vector v.
4. *Equal twin levels for equal keys* in each colour (§5, §6). [fpmix] §2.2 says "a fresh level just above M". If two
   balls of one colour have the same twin key, fresh distinct levels t < t' would make the level map of Step 5.4
   impossible (it must send both to M). [flrall] Step 2 has the right rule ("put t_i = t_j when M_i = M_j").
5. *The level map* (Lemma 7.1): the proof that no red twin key equals a blue key, a split, a marker or a sign key, and the
   order argument for red twin levels against blue twin levels.
6. *Which labels pollute* (§6): in the red phase (after the blue phase) only markers; in the blue phase also red keys
   and red splits (which depend on the term there).
None of these changes the statement or the structure of the proof. So the verdict on Thm 5.1 is CONFIRMED, with these
six precisions as part of the proof text.

---

## 9. [indlemma] Prop 3.4 in characteristic ≠ 2, and the base level m(omega) ([syn4] §4.1 item 2)

**9.1 Prop 3.4 needs the maxfirst rule in characteristic ≠ 2.** [indlemma] Prop 3.4, Step 2 is "[flrall] Step 2 word for
word", with the decorated markers omega = (m; blue open balls at m; markers) in place of the marker tuples. In
characteristic ≠ 2 the fully deep pieces of a separated module have signed balls ("at l_k", including "at m"). Gamma can mix a
signed and a gap coordinate: for a = 2 with the split q, swapping the two red balls keeps the type of z (Lemma 2.1 of
[indlemma]), so Gamma = Z/2, and the deep type delta = (at l, gap below l) is allowed. Then [fpmix] Example 2.1 transfers
without change: read every word as a red open ball at a base level m larger than all its letters. A red flip at a level
<= m acts on open balls at m as on words, so the computation is the same.

*Computation* (`sepcheck.py`, exact over Q, raw flips on open balls at m, with term-dependent base levels):
- `python3 -I sepcheck.py example`: u = 2 [sw: B has coordinate 1 with {18}, A has coordinate 2 with {4,6,12,14}, l = 18,
  m = 20] - 2 [id: A has coordinate 1 with {6,16}, B has coordinate 2 with {2}, l = 16, m = 19]. Order AB: bad,
  P(u - u_exact) = -4 [B; {16} at A; {18} at B; l = 18, m = 20] + 4 [B; {6,16}; {18}; 18, 20] ≠ 0, the same polluter as in
  [fpmix] Example 2.1. Order BA and maxfirst: exact. COMPUTED.
- `for r in maxfirst AB BA; do python3 -I sepcheck.py $r 3000 21; done` (random deep types from {gap below l, at l, gap below
  m, at m}^2, Gamma = Z/2, 2-6 states, base levels and markers vary from term to term): maxfirst 3000 ok, 0 bad; AB 79 bad;
  BA 75 bad. No trial gave P(u_exact) = 0. COMPUTED.
So the literal Step 2 of [indlemma] Prop 3.4 inherits the gap of [flrall] Step 2 in characteristic ≠ 2 (the statement is
not affected; see 9.2). [V2] did not discuss this point. In characteristic 2 the (K1) pieces have no signed balls
([indlemma] §3.2 with [flrall] Lemma 3.4), only twin steps occur, and Prop 3.4 is not affected.

**9.2 The maxfirst rule transfers with the term-dependent base level.** Hypotheses of §3.1 for the separated module:
- Terms: the states of u whose red coarse part lies in the Gamma-orbit of that of s_0, with any decoration omega (any base
  level m(omega)). The other states die by the red-word argument of [flrall] Step 2 ([indlemma] Step 2 keeps it).
- Labels of a red coordinate j: the red splits above m_j (relevant; fixed values on the terms), the red splits <= m_j (not
  relevant), the markers in (m_j, m] (relevant), the markers <= m_j (not relevant), and **the base level m, relevant to
  every coordinate, with the value m(omega) that depends on the term**. Whether a marker lies in (m_j, m] is part of the
  order type of Lambda(z) with roles, so it does not depend on the term (Lemma 2.1 of [indlemma]).
- Markers above m(omega) and blue splits above m(omega) are not labels. They are not relevant levels of red coordinates
  (the red data live at levels <= m), and they would violate (C2) as stated. They are not needed: every red value v_X(j)
  is <= m(X), and a deep coordinate has v_X(j) < m(X); if such a level R(X) > m(X) lay in (k, M], then m(X) would lie in
  (k, M] as well, and m(X) already blocks.
- (C1): the position (delta)_j is the family of relations of M_j to the relevant levels in (m_j, m(omega)], including m(omega).
  (C2): the non-relevant labels have values <= m_j.
- Step effects: those of §4.1, with one extra case: a flip at a level t > m(X) fixes every open ball at m(X), so a term X
  with m(X) < t dies (phi - 1 gives 0). In the label language: the label m has the value m(X) in (k, t], so the term dies.
  At a twin step with key M, an exact term X has M < m(X) (deep kind: M ≠ m(X), and M <= m(X)), and t is chosen below every
  level of u larger than M, so t < m(X): the twin acts on X.
So Lemma 3.1 and Lemma 3.2 hold, (*) of [indlemma] Step 2 holds with the maxfirst rule, and [indlemma] Step 3 needs no
change: the maxfirst twin levels satisfy M_i < t_i < m_*, as Step 3 requires. So [indlemma] Prop 3.4 holds in
characteristic ≠ 2 with Step 2 repaired by the maxfirst rule; [indlemma] R1-R3 and R9 stand. The remark of [syn4] §4.1
item 2 is CONFIRMED, with the precision that m(omega) must be a label relevant to every coordinate and that the markers
above m(omega) are not labels.

**9.3 A second route in characteristic ≠ 2.** By [indlemma] Lemma 2.3 (2) (part of the proof of R1, CONFIRMED in [V2]),
Lin(Z_{a,b,c}) is a quotient of Lin(X^a x Y^b x Lambda^{1+c}). So Theorem 8.1 gives R1 in characteristic ≠ 2 directly, and
then R2, R3, R9 follow as in [indlemma] §4, §6.

---

## 10. Computations (exact over Q, raw flips on words)

All code is in `proof/12-bhk/code/round5/thm51/`, pure Python 3. `mixedgen.py` and `sepcheck.py` run with `python3 -I`;
`ex21_engine.py`, `ex_blue.py`, `bluepos.py` import `mixedgen` and must be run from that directory without `-I`.

**10.1 The engine `mixedgen.py`.** It extends [V1] mixed22.py to general shapes (it does not import it). Differences:
- Raw words everywhere. After every flip the coarse skeleta of both colours are recomputed from the words
  (split_j = max_{k ≠ j} lambda(x_j, x_k), base_j = x_j ∩ (-inf, split_j], and the mirror), so no assumption on where a
  flip acts is built in. Components with an empty word must vanish (checked). States of another type must have a higher
  type (checked; then dropped, as 0 in the subquotient M_beta).
- The type is the full tuple of relations of §2 (red keys against red splits, markers, blue splits and blue keys; blue keys
  against blue splits, red splits and markers; all level-level relations). Red positions and blue positions are part of it.
- Vectors contain states on several red and blue skeleta (prefix variants and split variants), so the term sets of §5-§6
  are tested: the maxima are taken over the states with the ball set of s_0; every flip is applied to the whole vector; the
  foreign states must be dead at the end of each phase ("foreign_survived" counts violations).
- Values of the states of one vector are drawn by a random order-preserving map of the values of a template (so all states
  have the type of the template, but the relations between values of different states vary: this is what produces
  polluters), plus independent perturbations filtered by the type. A bias makes the two coordinates of a Gamma-orbit of
  balls of different kinds in about half of the templates.
- Shapes: r3b1 (a = 3: a red cherry and a third leaf, two markers, one blue leaf); r2b3 (a = 2, two markers; b = 3: a blue
  cherry and a third blue leaf with blue gap and blue signed positions relative to the blue cherry split); r2b2 (two
  markers); r3b2 (one marker); r4b1, r4b0 (a = 4, two red cherries with the same split: Gamma_r = D_4 of order 8 mixes four
  balls; two markers); r2b0, r3b0, r2b1.
- Orders: BR ([fpmix] §5: blue minfirst, then red maxfirst), RB (red first); controls BRfix, BRfixrev, RBfix, RBfixrev (fixed
  ball orders in both phases), BRfixB, BRfixR (reversed fixed order in one phase only), BRall (maxima over all states,
  also foreign ones), BRu (red base skeleton taken from u, not from the blue-isolated vector).
- Test: P(u - u_ex) = 0, P(u_ex - u_ex*) = 0, P(u_ex*) ≠ 0 (§3, Cor 3.3 and Lemma 3.2), and the level map of Lemma 7.1 is a
  strictly increasing injection ("levelmap_fail").

Note on the task's "(a, b) = (3, 1) with Gamma_r mixing three balls": for a = 3 this cannot happen. Three distinct red words
have exactly two split values p < q, and the pair with the split q is unique (if lambda(x, y) = lambda(y, z) = l, then x and z
both differ from y at l, so lambda(x, z) > l). Gamma_r preserves the splits, so it fixes the third leaf and is at most Z/2. So
the shape r3b1 has Gamma_r = Z/2 on the cherry and a third ball; Gamma_r mixing four balls needs a = 4 (shape r4b1, D_4).

**10.2 Example 2.1 and its blue mirror.**
- `python3 ex21_engine.py`: [fpmix] Example 2.1 through the engine (shape r2b0). Order (A, B) (BRfixrev): bad,
  P(u - u_ex) = 4 h_{6,16} (x) h_{18} - 4 h_{16} (x) h_{18} on the labelling sw (the same vector as [V1] example21.py); orders
  BR (maxfirst) and (B, A): exact. COMPUTED.
- `python3 ex_blue.py`: a blue polluter whose label is a red key (Remark 5.1). One red leaf, two blue leaves with the blue
  split 0; u = 2 [sw: B' has blue coordinate 1 with {-18}, A' has blue coordinate 2 with {-14,-12,-6,-4}, red key -18]
  - 2 [id: A' has blue coordinate 1 with {-16,-6}, B' has blue coordinate 2 with {-2}, red key -16]. Blue coordinate 1 is of
  signed kind (its key equals the red key), blue coordinate 2 of deep kind. Blue order (A', B'): the sign step at -16 lowers
  the key -14 of sw to -16 (no red key of sw in [-16, -14)): a polluter; the sign step at -18 kills id (its red key -16 lies
  in [-18, -2)). Result: P(u - u_ex) = 8 [{-18} at B', {-16} at A'] - 8 [{-18}, {-16,-6}] ≠ 0. Minfirst (B' first) and the
  order (B', A'): exact. COMPUTED. So the minfirst rule is needed in the blue phase because the red keys vary from term
  to term.
- `python3 ex21_blue.py`: Example 2.1 tensored with a fixed deep blue part (two blue leaves with the blue split -80 and
  the words {-100}, {-90}, the same in both terms; a = b = 2). Blue minfirst, then the red order (A, B) (orders BRfixR and
  BRfixrev): bad, with the same P(u - u_ex) = 4 h_{6,16} (x) h_{18} - 4 h_{16} (x) h_{18} (times the blue factor). Orders
  BR, RB, BRfixB (fixed blue order, maxfirst red): exact. COMPUTED. So a marker still pollutes in the red phase when b >= 1,
  as §6 says, and the maxfirst rule is needed there too.

**10.3 Blue gap and blue signed positions** (`bluepos.py`: shape r2b3, only templates in which the third blue coordinate has
a blue gap position (p' < n < q') or the blue signed position n = p'; 600 vectors per order, seed 31):
`for o in BR RB BRfix BRfixrev; do python3 bluepos.py $o 600 31; done` gives

| order | ok | bad | zero | gap / signed layers | sign steps at the third blue ball |
|---|---|---|---|---|---|
| BR | 600 | 0 | 0 | 446 / 154 | 301 |
| RB | 600 | 0 | 0 | 443 / 157 | 298 |
| BRfix | 599 | 1 | 0 | 446 / 154 | 301 |
| BRfixrev | 594 | 6 | 0 | 446 / 154 | 301 |

In all runs: foreign_survived 0, levelmap_fail 0, mismatch_kind_terms 0. COMPUTED.


**10.4 Random exact tests.** Command (from the code directory): `sh run_all.sh`; each line of it has the form
`python3 -I mixedgen.py SHAPE ORDER N SEED [2]` (N random vectors; the optional 2 allows two extra letters per word). The
table is `python3 -I summarize.py out_r3b1.txt out_r2b3.txt out_r2b2.txt out_r3b2.txt out_r4b1.txt out_r4b0.txt
out_red_only.txt out_words2.txt out_phasefix.txt`. Columns: "bad" = P(u - u_ex) ≠ 0 or P(u_ex - u_ex*) ≠ 0 (failure of
(\*)); "zero" = P u = 0 (failure of m ≠ 0); "noterms" = the red phase has no term; "foreign_survived" = a state on another
skeleton is alive at the end of its phase; "levelmap_fail" = the map of Lemma 7.1 is not strictly increasing;
"mismatch" = vectors with a state that has the chosen words but a wrong kind at some ball (Lemma 3.2); "mixed kinds" =
vectors in which two coordinates of one Gamma-orbit of balls have different kinds (the situation of the polluters); "red
signed" / "blue signed" = vectors with a red / blue sign step; "foreign states in u" = vectors with states on several
red or several blue skeleta. The last five columns count only the vectors where the procedure ran to the end.

| shape | order | vectors | ok | bad | zero | noterms | foreign_survived | levelmap_fail | mismatch | mixed kinds | red signed | blue signed | foreign states in u |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| r3b1 | BR | 3000 | 3000 | 0 | 0 | 0 | 0 | 0 | 0 | 1409 | 2093 | 1494 | 1902 |
| r3b1 | RB | 3000 | 3000 | 0 | 0 | 0 | 0 | 0 | 0 | 1417 | 2096 | 1502 | 1886 |
| r3b1 | BRfix | 3000 | 3000 | 0 | 0 | 0 | 0 | 0 | 0 | 1409 | 2093 | 1494 | 1902 |
| r3b1 | BRfixrev | 3000 | 2992 | 8 | 0 | 0 | 0 | 0 | 0 | 1409 | 2093 | 1494 | 1902 |
| r3b1 | RBfix | 3000 | 2990 | 10 | 0 | 0 | 0 | 0 | 0 | 1417 | 2096 | 1502 | 1886 |
| r3b1 | RBfixrev | 3000 | 2903 | 97 | 0 | 0 | 0 | 0 | 0 | 1417 | 2096 | 1502 | 1886 |
| r3b1 | BRall | 3000 | 2994 | 0 | 6 | 0 | 0 | 0 | 0 | 1407 | 2091 | 1490 | 1896 |
| r3b1 | BRu | 3000 | 2294 | 0 | 0 | 706 | 0 | 0 | 0 | 1105 | 1608 | 1111 | 1169 |
| r2b3 | BR | 1500 | 1500 | 0 | 0 | 0 | 0 | 0 | 0 | 1127 | 1270 | 1287 | 1164 |
| r2b3 | RB | 1500 | 1500 | 0 | 0 | 0 | 0 | 0 | 0 | 1118 | 1260 | 1285 | 1187 |
| r2b3 | BRfix | 1500 | 1492 | 8 | 0 | 0 | 0 | 0 | 0 | 1127 | 1270 | 1287 | 1164 |
| r2b3 | BRfixrev | 1500 | 1498 | 2 | 0 | 0 | 0 | 0 | 0 | 1127 | 1270 | 1287 | 1164 |
| r2b3 | RBfix | 1500 | 1490 | 10 | 0 | 0 | 0 | 0 | 0 | 1123 | 1262 | 1276 | 1185 |
| r2b3 | BRall | 1500 | 1474 | 0 | 26 | 0 | 0 | 0 | 0 | 1115 | 1231 | 1275 | 1162 |
| r2b3 | BRu | 1500 | 1192 | 0 | 0 | 308 | 0 | 0 | 0 | 916 | 979 | 1018 | 876 |
| r2b2 | BR | 1500 | 1500 | 0 | 0 | 0 | 0 | 0 | 0 | 1186 | 1181 | 1150 | 1221 |
| r2b2 | RB | 1500 | 1500 | 0 | 0 | 0 | 0 | 0 | 0 | 1188 | 1183 | 1146 | 1222 |
| r2b2 | BRfix | 1500 | 1483 | 17 | 0 | 0 | 0 | 0 | 0 | 1186 | 1181 | 1150 | 1221 |
| r2b2 | BRfixrev | 1500 | 1480 | 20 | 0 | 0 | 0 | 0 | 0 | 1189 | 1178 | 1155 | 1221 |
| r3b2 | BR | 1500 | 1500 | 0 | 0 | 0 | 0 | 0 | 0 | 1084 | 1219 | 1160 | 1113 |
| r3b2 | RB | 1500 | 1500 | 0 | 0 | 0 | 0 | 0 | 0 | 1073 | 1213 | 1157 | 1096 |
| r3b2 | BRfix | 1500 | 1495 | 5 | 0 | 0 | 0 | 0 | 0 | 1084 | 1219 | 1160 | 1113 |
| r3b2 | BRfixrev | 1500 | 1496 | 4 | 0 | 0 | 0 | 0 | 0 | 1061 | 1195 | 1149 | 1115 |
| r4b1 | BR | 800 | 800 | 0 | 0 | 0 | 0 | 0 | 0 | 393 | 556 | 395 | 460 |
| r4b1 | RB | 800 | 800 | 0 | 0 | 0 | 0 | 0 | 0 | 389 | 556 | 396 | 460 |
| r4b1 | BRfix | 800 | 797 | 3 | 0 | 0 | 0 | 0 | 0 | 393 | 556 | 395 | 460 |
| r4b1 | BRfixrev | 800 | 799 | 1 | 0 | 0 | 0 | 0 | 0 | 393 | 556 | 395 | 460 |
| r4b1 | RBfix | 800 | 779 | 21 | 0 | 0 | 0 | 0 | 0 | 389 | 556 | 396 | 460 |
| r4b0 | BR | 1500 | 1500 | 0 | 0 | 0 | 0 | 0 | 0 | 612 | 845 | 0 | 930 |
| r4b0 | BRfix | 1500 | 1477 | 23 | 0 | 0 | 0 | 0 | 0 | 612 | 845 | 0 | 930 |
| r4b0 | BRfixrev | 1500 | 1476 | 24 | 0 | 0 | 0 | 0 | 0 | 612 | 845 | 0 | 930 |
| r3b0 | BR | 2000 | 2000 | 0 | 0 | 0 | 0 | 0 | 0 | 847 | 1239 | 0 | 1203 |
| r2b0 | BR | 2000 | 2000 | 0 | 0 | 0 | 0 | 0 | 0 | 1018 | 1033 | 0 | 1116 |
| r3b0 | BRfix | 2000 | 1993 | 7 | 0 | 0 | 0 | 0 | 0 | 847 | 1239 | 0 | 1203 |
| r2b0 | BRfix | 2000 | 1902 | 98 | 0 | 0 | 0 | 0 | 0 | 1018 | 1033 | 0 | 1116 |
| r3b0 | BRfixrev | 2000 | 1928 | 72 | 0 | 0 | 0 | 0 | 0 | 847 | 1239 | 0 | 1203 |
| r2b0 | BRfixrev | 2000 | 1895 | 105 | 0 | 0 | 0 | 0 | 0 | 1018 | 1033 | 0 | 1116 |
| r3b1 (2 extra letters) | BR | 600 | 600 | 0 | 0 | 0 | 0 | 0 | 0 | 266 | 416 | 295 | 378 |
| r2b3 (2 extra letters) | BR | 300 | 300 | 0 | 0 | 0 | 0 | 0 | 0 | 224 | 244 | 253 | 227 |
| r3b1 (2 extra letters) | BRfix | 600 | 600 | 0 | 0 | 0 | 0 | 0 | 0 | 266 | 416 | 295 | 378 |
| r2b3 (2 extra letters) | BRfix | 300 | 300 | 0 | 0 | 0 | 0 | 0 | 0 | 224 | 244 | 253 | 227 |
| r3b1 (2 extra letters) | BRfixrev | 600 | 600 | 0 | 0 | 0 | 0 | 0 | 0 | 266 | 416 | 295 | 378 |
| r2b3 (2 extra letters) | BRfixrev | 300 | 299 | 1 | 0 | 0 | 0 | 0 | 0 | 224 | 244 | 253 | 227 |
| r2b3 | BRfixB | 1500 | 1498 | 2 | 0 | 0 | 0 | 0 | 0 | 1127 | 1270 | 1287 | 1164 |
| r2b2 | BRfixB | 1500 | 1480 | 20 | 0 | 0 | 0 | 0 | 0 | 1189 | 1178 | 1155 | 1221 |
| r2b3 | BRfixR | 1500 | 1500 | 0 | 0 | 0 | 0 | 0 | 0 | 1130 | 1265 | 1287 | 1161 |
| r2b2 | BRfixR | 1500 | 1500 | 0 | 0 | 0 | 0 | 0 | 0 | 1189 | 1178 | 1155 | 1221 |

Reading of the table. COMPUTED.
- The rule of [fpmix] §5 (BR: blue minfirst, then red maxfirst) gives 0 bad, 0 zero, 0 foreign_survived and 0
  levelmap_fail in all 14700 vectors of the table (8166 of them with mixed kinds), and in the 600 vectors of §10.3. The
  red-first order RB gives the same in 8300 + 600 vectors. This covers (a, b) = (3, 1), (2, 3) with blue gap and blue signed
  positions, (2, 2), (3, 2), (4, 1) with Gamma_r = D_4 mixing four balls, (4, 0), (3, 0), (2, 0), two markers (one marker
  in r3b2), and states on several red and blue skeleta in one vector.
- mismatch = 0 in every run, also in the controls. This agrees with Lemma 3.2 (and does not test the fixed-order case,
  see the Remark after Corollary 3.3).
- The fixed-order controls fail: in total BRfix 161 of 14700, BRfixrev 237 of 14700, RBfix 41 of 5300, RBfixrev 97 of 3000
  vectors. (For r3b1 with one extra letter and for some shapes with two extra letters the sorted order BRfix happens to be
  safe; the reversed orders fail there.) The failures are of the type of [fpmix] Example 2.1: the first bad vector of
  r3b1 BRfixrev (printed in out_r3b1.txt) has the red cherry coordinates of kinds "signed at the marker l2" and "gap",
  and the fixed order makes the sign step at 18 (a value of l2) at one cherry ball before the other cherry ball, whose
  maximum is 30. A gap coordinate with no marker in (k, 18] is polluted, as in [fpmix] Example 2.1.
- Phase-split controls: a reversed fixed order in the blue phase only (BRfixB) fails (2 and 20 vectors); a reversed fixed
  order in the red phase only (BRfixR) gives 0 failures in 3000 random vectors with b >= 2. This agrees with §6: after the
  blue phase, only the markers produce red polluters, and the generator, which makes one key equal to a label of some
  kind, rarely makes a marker polluter when blue labels are present. The explicit vector of `ex21_blue.py` (§10.2) shows
  that BRfixR does fail. So both phases need the rule; the random failures with b >= 1 come mostly from the blue phase
  (red keys and red splits as labels) and from the red-first order (blue keys as labels).
- Term-set controls: BRall (maxima and words taken over all alive states, also those on other skeleta) gives P u = 0 in 6
  (r3b1) and 26 (r2b3) vectors, so the term sets of §5 matter. BRu (red base skeleton taken from u, not from the
  blue-isolated vector) leaves no red term in 706 (r3b1) and 308 (r2b3) vectors, so the [V1] precision of §6 matters.

**10.5 What the computations do not test.** They run over Q (characteristic 0); characteristic p > 2 enters the proof
only through the division by 2, which the computations do not single out. They test the identity (\*), the term sets, the
kinds and the level map; they do not compute the N_r x N_b extraction of Lemma 7.2 or the cell orbits of §7.3 (these are
proved, not computed). The vectors are random, so the counts of failures of the controls are not exhaustive.

---

## 11. Claims

| # | Statement | Status | Where |
|---|---|---|---|
| T1 | [fpmix] Thm 5.1: for char F ≠ 2 and all a, b, c, Lin_F(X^a x Y^b x Lambda^c) has finite length; T has FL for every d in char ≠ 2. Verdict of this reading: CONFIRMED (no step fails; six precisions, §8) | PROVED | §8 (with §2-§7) |
| T2 | Step 5.0: reduction to Pi_r (x) Pi_b of two fully deep pieces by strong induction on a + b (cherry lemmas of both colours, no (K2) in char ≠ 2) | PROVED | §2.1 |
| T3 | Step 5.1 with b ≥ 2: omega-parts and the type filtration by (T1)-(T3) (every field); the kind of a coordinate is a function of its index in M_beta | PROVED | Lemma 2.1, §2.3 |
| T4 | [fpmix] Lemma 2.2 re-proved in the abstract setting; the effect list (exact terms, polluters, all others die) checked against the flip formulas for red deep, gap, signed coordinates, red keys equal to blue labels, and the blue mirrors including blue gap and blue signed positions | PROVED | §1, §3 (Lemma 3.1), §4 |
| T5 | New: under the extreme-key-first rule a state with the chosen words at all balls has the right kind at every ball (no kind mismatch), so (*) holds literally as written in [fpmix] | PROVED | Lemma 3.2, Cor 3.3 |
| T6 | Blue phase: (C1), (C2) hold with the blue splits, red splits, markers and red keys as labels (red splits and red keys depend on the term); blue polluters with a red key as label exist, so minfirst is needed there | PROVED; example COMPUTED | §5, §10.2 |
| T7 | Red phase after the blue phase: (C1), (C2) hold with the blue splits and blue keys N'_k as labels; only markers can produce red polluters | PROVED | §6 |
| T8 | Step 5.4: the single level map exists (no red twin key equals a split, marker, sign key or any blue key; red and blue twin levels keep the order); the N_r x N_b extraction gives the exact part; finitely many cell orbits; length(M_beta) <= sum_k |Gamma_r||Gamma_b| length over Aut(Q)_{Lambda(kappa_k)} of Lin(Lambda^c) | PROVED | Lemmas 7.1, 7.2, §7.3 |
| T9 | Precision: equal twin keys of one colour need equal twin levels ([fpmix] §2.2 says "fresh"); [flrall] Step 2 has the right rule | PROVED | §5, §6, §8 item 4 |
| T10 | Exact raw-word tests over Q (mixedgen.py, `sh run_all.sh`): the rule BR gives 0 failures in 14700 random vectors and RB in 8300, in the shapes (a, b) = (3,1), (2,3), (2,2), (3,2), (4,1) with Gamma_r = D_4, (4,0), (3,0), (2,0), two markers, several skeleta per vector; fixed orders fail (BRfix 161/14700, BRfixrev 237/14700, RBfix 41/5300, RBfixrev 97/3000); maxima over all states give P u = 0 (32 vectors); the red skeleton from u leaves no term (1014 vectors) | COMPUTED | §10.4 |
| T11 | Blue gap and blue signed positions (b = 3, `bluepos.py`, 600 vectors per order): BR and RB 0 failures; BRfix 1 and BRfixrev 6 failures | COMPUTED | §10.3 |
| T12 | [indlemma] Prop 3.4, Step 2 "word for word" (fixed order) fails in char ≠ 2: Example 2.1 transfers to separated modules with term-dependent base levels | FALSE (the literal step), COMPUTED | §9.1 |
| T13 | The maxfirst rule transfers to [indlemma] Prop 3.4 with the term-dependent base level m(omega) as a label relevant to every coordinate; R1-R3, R9 stand in char ≠ 2 ([syn4] §4.1 item 2 CONFIRMED with this precision) | PROVED | §9.2 |
| T14 | For a = 3, Gamma_r is at most Z/2 (it cannot mix three balls); mixing of four balls needs a = 4 (D_4), tested in r4b1 | PROVED; COMPUTED | §10.1 |
| T15 | Explicit vectors: [fpmix] Example 2.1 fails for the order (A, B) and is exact under maxfirst, also tensored with a deep blue factor (b = 2); a blue polluter whose label is a red key fails for the blue order (A', B') and is exact under minfirst. Random phase-split controls: a fixed order in the blue phase only fails (22 of 3000); in the red phase only, 0 of 3000 (b >= 2), as §6 predicts (only markers pollute there) | COMPUTED | §10.2, §10.4 |
