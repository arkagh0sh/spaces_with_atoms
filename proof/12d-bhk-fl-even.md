# 12d. Finite length of Lin_F(X^a × Y^b × Λ^c) in characteristic 2

> **Note (2026-12-22).** This is the round-5 report `abeven`. Only the title and this note are new. The check is `12d-bhk-fl-even-check.md`; so the sentences "no check has read it yet" are out of date. The main result is Theorem 3.2; its proof is §1 to §3. Where to find the inputs from [fpmix]: Steps 5.0 and 5.1 are in `12c-bhk-fl-odd.md` §2, and claim C10 is the paragraph "Every field" after Theorem 8.1 there. §5 gives lower bounds for lengths, and nothing depends on it; [x2y2even] has larger bounds. The scripts of §4 are in `experiments/bhk/fl-even/`. The scripts of §5 are in the archive. Short names in brackets such as [G] or [fpmix]: see `12-bhk.md` §7. Paths that start with `proof/12-bhk/`, `round1/`, ..., `round5/` or `code/` are paths in the archive `proof/12-bhk-archive.tar.gz`. Paths in a session scratchpad no longer exist.

Key: `abeven` (round 5). Report: `proof/12-bhk/round5/abeven.md`. Code: `proof/12-bhk/code/round5/abeven/`. I edit no other file of the repository.

Status: complete for this round. The sections were appended step by step; §0 was written last. No check has read the new proofs yet.

Citations. [G], [Bxy], [D], [F] = round-1 reports. [fp21], [fpgen], [chain3], [flrgen], [accN] = round-2 reports. [flrall], [fpodd], [x3even], [fp21even], [compute4], [chaineven], [gendeg] = round-3 reports. [fpmix], [x2y2odd], [x2yeven], [indlemma], [sigma], [compute5] = round-4 reports. [V1], [V2], [V3] = the round-4 checks V1-mixed-odd-check, V2-char2-check, V3-sigma-compute-check. [C1], [C2], [C3] = the round-3 checks. [syn4] = round4/synthesis-round4.md.

Status marks: PROVED, COMPUTED, CITED, CONJECTURE, OPEN, FALSE. I use as proved only results that a check marks CONFIRMED or REPAIRED. A result that I prove here is marked PROVED; no check has read it yet.

---

## 0. Summary

**Main result (PROVED).** Let char F = 2. Then Lin_F(X^a × Y^b × Λ^c) has finite length for all a, b, c (Theorem 3.2). In particular N_2 = L_1 ⊗ L~_1 has finite length, so T has FL at d = 4 in characteristic 2 (Corollary 3.3). With [syn4] §5.2, T has FL at d = 4 over every field. T has FL in characteristic 2 for every d (Corollary 3.4). With [fpmix] Theorem 5.1 (characteristic ≠ 2, REPAIRED), T has FL over every field, and FL + ACC with [accN].

**The proof.** The tensor product of the red and blue piece filtrations, refined by the type β, has layers L(ω, δ, ε, β). The factors with fewer leaves are exits; they are covered by an outer induction on a + b over all c. A layer is handled by three moves:
- Lemma 2.1: a red key at any level, a blue split included, gets the char-2 signed-ball recursion. The new point: a blue split q is a level fixed by every flip. The blue flips at q fix every red closed ball at q, so they commute with the identification θ. The only flip that acts on the side of L is the red flip at the level itself, with the coefficient −2 = 0.
- Lemma 2.3: the blue mirror.
- Lemma 2.4: a red key equal to a blue key gets promotion, with any number of keys at the value.

The measure (A, B) of §3.1 drops, and the alone layers that remain have FL over every field by [fpmix] C10 (CONFIRMED). So the obstruction named in [x2yeven] §6.3 (a red key at the blue split) is not an obstruction: no failing layer remains.

**Computations.**
- Window tests over F_2 with an F_3 control (§4): every move passes over F_2. Over F_3, only the char-2 step fails, as it must.
- A direct test of the twin isolation for a = b = 2 (§4.1).
- The recursion trees give proved lower bounds in char 2 (§5). They reproduce 616, 804 and 12 exactly. They give length N_2 ≥ 8 118 624 and length Lin(X^(2) × Y^(2)) ≥ 8 242 140, about 500 times the window bound 16 609. Two independent programs agree.

---

## 0.1 Plan

1. §1. Setting: the pieces model for two colours, the order type ω, the types β of [fpmix] Step 5.1, and the cited facts.
2. §2. The three char-2 moves in the presence of several blue leaves: the red recursion at any level (a red relevant level or a blue split), the blue recursion at any level (a blue split or a red relevant level), and promotion with several red and several blue keys at one level.
3. §3. The main theorem: in characteristic 2, Lin_F(X^a × Y^b × Λ^c) has finite length for all a, b, c. The leaves are the alone layers of [fpmix] C10. Corollaries: N_2 has finite length, FL at d = 4 in characteristic 2, FL for T in characteristic 2.
4. §4. Window tests of the new moves over F_2, with controls over F_3.
5. §5. The recursion lower bounds: calibration (616 for L_1 ⊗ I_Y, 804 for Lin(X^(2) × Y)), and the bound for N_2 and for Lin_{F_2}(X^(2) × Y^(2)), compared with 16 609.
6. §6. Claims and open questions.

---

## 1. Setting and cited facts

Throughout, F is a field. A statement that needs char F = 2 says so.

### 1.1 Pieces of the two colours

*Red side ([flrall] §3.1, §3.3, CONFIRMED [C1]).* Let Σ_r be a G-orbit in X^a × Λ^(c) of tuples (x, L) with a distinct red leaves and c distinct markers. The *red relevant levels* are Λ_r(x, L) = {red splits λ(x_j, x_k), j ≠ k} ∪ {markers}. For a ≥ 2, m_j = max_{k ≠ j} λ(x_j, x_k) is the split level of leaf j; for a = 1, m_1 = −∞. The coarse skeleton is s_0^r = (o_{m_j}(x_j))_j, and o_j = o_{m_j}(s_0^r) is the *fibre ball* of leaf j. π_0^{(j)} = x_j ∩ (−∞, m_j] is its prefix. For a finite set E ⊆ (m_j, ∞), h_E = Σ_{S ⊆ E} (−1)^{|S|} [π_0^{(j)} ∪ S] is the relative h-vector. For E ≠ ∅, the *red key* is M_j = max E. The *position* of E is "top", "gap below λ" or "at λ", relative to the red relevant levels above m_j. Lin(Σ_r) has the finite filtration with the factors G_J(Σ_r), J ⊆ [a], and G_[a](Σ_r) has the finite position filtration with the factors Π_δ, δ = (δ_1, …, δ_a). I keep all positions, including "at λ".

*Blue side (the mirror by the reversal θ).* Let Σ_b be a G-orbit in Y^(b) of tuples y of b distinct blue leaves. The blue split is λ(y, y') = max(y Δ y'). The *blue relevant levels* are Λ_b(y) = {λ(y_i, y_k) : i ≠ k}. For b ≥ 2, m'_i = min_{k ≠ i} λ(y_i, y_k); for b = 1, m'_1 = +∞. The blue open ball is o'_m(y) = {z ∈ Y : z ∩ [m, ∞) = y ∩ [m, ∞)}. The fibre ball of blue leaf i is o'_i = o'_{m'_i}(y_i), with suffix σ^{(i)} = y_i ∩ [m'_i, ∞). For a finite set E ⊆ (−∞, m'_i), h'_E = Σ_{S ⊆ E} (−1)^{|S|} [σ^{(i)} ∪ S]. For E ≠ ∅, the *blue key* is n_i = min E. The *position* of E is "bottom", "gap above λ'" or "at λ'", relative to the blue relevant levels below m'_i. The factors are G'_{J'}(Σ_b), J' ⊆ [b], and the blue position pieces Π'_ε, ε = (ε_1, …, ε_b). All of this is the image of [flrall] §3.1 and §3.3 under θ.

### 1.2 The order type, the states and the types

Lin(Σ_r) ⊗ Lin(Σ_b) = Lin(Σ_r × Σ_b). Put Λ = Λ_r ∪ Λ_b, where each level carries its name (the split of the red leaves j and k, the marker ℓ_k, the split of the blue leaves i and k). The *order type* ω is the weak order of these named levels. A red level can be equal to a blue level. By [G] (F1) (the orbit of a tuple is given by the colours, the equality pattern and the weak order of all its levels), Σ_r × Σ_b is the disjoint union of the G-orbits Σ_ω. The filtrations of §1.1 respect this decomposition, because they are defined summand by summand over the skeleta (s_0^r, L, s_0^b).

A *state* of the ω-part of Π_δ ⊗ Π'_ε is e = X ⊗ Z, where X is the class of h_{E_1} ⊗ … ⊗ h_{E_a} ⊗ (s_0^r, L) with E_j of position δ_j, and Z is the class of h'_{E'_1} ⊗ … ⊗ h'_{E'_b} ⊗ s_0^b with E'_i of position ε_i, and the levels of (s_0^r, L, s_0^b) have the order type ω. The states form a basis. The *type* of e is ([fpmix] Step 5.1)

 β(e) = ( rel(n_i, λ) for i ≤ b and λ ∈ Λ_r ; rel(M_j, λ') for j ≤ a and λ' ∈ Λ_b ; rel(M_j, n_i) for all j, i ),

with rel ∈ {<, =, >}. The entries rel(n_i, λ) are ordered > before = before <; the entries rel(M_j, ·) are ordered < before = before >. Types are ordered entry by entry.

**Lemma 1.1 (monotonicity and type filtration).** Let g ∈ G and let e be a state of the ω-part of Π_δ ⊗ Π'_ε. Then g e is a combination of states e' whose named levels are α_g of the named levels of e, with M_j(e') ≥ α_g(M_j(e)) for all j and n_i(e') ≤ α_g(n_i(e)) for all i. Hence, for every up-set 𝒰 of types, the span of the states with type in 𝒰 is a G-submodule. PROVED (every field; all positions, including "at λ").

*Proof.* G acts diagonally. On the red factor, g maps the summand of (s_0^r, L) to the summand of g(s_0^r, L), factor by factor ([flrall] Lemma 3.1). In a factor, g maps the span of the h_E with max E ≥ t (relative to o_j) into the span of the h_E with max E ≥ α_g(t) (relative to g o_j), because this span is the span of the pairs of o_j with split ≥ t ([G] Lemma 2.1). A term whose position changes is 0 in Π_δ. The blue factor is the mirror: g maps the span of the h'_E with min E ≤ t into the span of the h'_E with min E ≤ α_g(t). The levels are moved by α_g, and their names are kept. So every entry of the type weakly rises. This is the proof of [fpmix] Lemma 3.2 and Step 5.1 (CONFIRMED [V1] C4, C9); it does not use the kind of the positions. ∎

The *layer* L(ω, δ, ε, β) is the factor of type β of the ω-part of Π_δ ⊗ Π'_ε. The classes of the states of type β form a basis of it.

### 1.3 Keys, levels and alone layers

In a layer, every state has the same relation of each key to each named level of Λ (by δ, ε and β), and the same relation of each red key to each blue key (by β). The layer does not fix the relation of two red keys, or of two blue keys.

**Definition 1.2.** A layer is *alone* if no key equals a level of Λ and no red key equals a blue key. (So no position is "at λ", and β has no entry "=".)

### 1.4 Cited facts

- (C1) [flrall] Lemmas 3.1–3.3 (fibres, N-transitivity, cherry lemma), Lemma 3.4 (in char 2 a signed ball "at l" is Lin(R_l(o))), Theorem 3.6 (FL_r over every field; Step 2 of Theorem 3.5 REPAIRED by the maxfirst rule, [fpmix] Cor 2.3, CONFIRMED [V1] C2). The blue mirrors hold by θ.
- (C2) [fpmix] Lemma 1.1, Step 5.0 and Step 5.1 (CONFIRMED [V1] C3, and the text of the verdict C9).
- (C3) [fpmix] Theorem 5.1, paragraph "Every field" (claim C10 of [fpmix], CONFIRMED [V1] C10): over every field, every layer L(ω, δ, ε, β) in which no coordinate has a signed position and β has no entry "=" has finite length. In the language of Definition 1.2: **every alone layer has finite length, over every field.** The proof uses only twin steps, so it divides by nothing.
- (C4) [x2yeven] Lemma 1.1 (equivariance test, CONFIRMED [V2] §2.1): a linear map between smooth G-modules that commutes with all empty-prefix red flips, all empty-suffix blue flips and all reindexings is G-equivariant. The same holds for a linear bijection between G-subquotients ([sigma] Lemma 1.1).
- (C5) Flip formulas ([flrall] Step 1, [fpgen] §1 (F1), [G] Lemma 2.2). Let φ be a red flip at a level t with prefix π that acts inside the fibre ball o_j (so t > m_j and π ⊇ π_0^{(j)}). Put π' = π ∩ (m_j, t). For a finite set E ⊆ (m_j, ∞),

 (φ − 1) h_E = c(t, E) (−1)^{|π'|} [π' ⊆ E_{<t}] Σ_{S ⊆ π'} (−1)^{|S|} h_{S ∪ {t} ∪ E_{>t}}, (1.1)

 with c(t, E) = −1 if t ∉ E and c(t, E) = −2 if t ∈ E. In characteristic 2, c(t, E) = [t ∉ E]. The other red factors, all blue factors and all markers are fixed by φ. A red flip at a level t ≤ m_j that meets the fibre balls permutes the coarse skeleta and keeps the relative words. The blue mirror holds for a blue flip at a level t with suffix σ that acts inside o'_i (t < m'_i), with σ' = σ ∩ (t, m'_i) and the terms h'_{E_{<t} ∪ {t} ∪ S}.
- (C6) *Closed balls.* Let λ > m_j and let R_λ(o_j) be the set of red closed balls B(λ, w) = {x : x ∩ (−∞, λ) = w} inside o_j. For a finite set E ⊆ (m_j, λ) put h^λ_E = Σ_{S ⊆ E} (−1)^{|S|} B(λ, π_0^{(j)} ∪ S). These vectors form a basis of Lin(R_λ(o_j)) (E = ∅ included). A red flip at a level t < λ inside o_j acts on them by (1.1) (with E_{>t} ⊆ (t, λ)), because it acts on the words w ∩ (−∞, λ) in the same way as on words. A red flip at a level t ≥ λ maps every closed ball at level λ to itself, because it changes only letters at levels ≥ λ. Blue flips fix every red word, so they fix every red closed ball. The blue mirror holds for blue closed balls B'(λ, w) = {y : y ∩ (λ, ∞) = w}.

### 1.5 Exits

Call a G-module an *exit of (a, b)* if it is a subquotient of Lin(X^{a'} × Y^{b'} × Λ^{c'}) for some a' ≤ a, b' ≤ b with a' + b' < a + b and some c'.

**Lemma 1.3 (exits).** (1) Let J ⊊ [a]. Every G-subquotient of Lin(Σ_{r,J}) ⊗ Lin(Σ_b) is an exit of (a, b). Here Σ_{r,J} is the G-orbit of (x_J, (o_{m_k}(x_k))_{k ∉ J}, L) of [flrall] Lemma 3.3. In particular G_J(Σ_r) ⊗ Π'_ε is an exit. (2) The mirror statement holds for J' ⊊ [b]. PROVED (every field).

*Proof.* (1) By [flrall] Lemma 3.3 (proof), Lin(Σ_{r,J}) is a quotient of a summand of Lin(X^{a'} × Λ^{c+a−1}) with a' ≤ a − 1. So Lin(Σ_{r,J}) ⊗ Lin(Σ_b) is a quotient of a summand of Lin(X^{a'} × Λ^{c+a−1}) ⊗ Lin(Y^b) = Lin(X^{a'} × Y^b × Λ^{c+a−1}). G_J(Σ_r) is a G-submodule of Lin(Σ_{r,J}) ([flrall] Lemma 3.3), and Π'_ε is a subquotient of Lin(Σ_b). (2) The mirror, with the blue cherry lemma; the blue splits become markers. ∎

By Lemma 1.3, the factors G_J ⊗ G'_{J'} with J ≠ [a] or J' ≠ [b] of the tensor product of the two filtrations of §1.1 are exits ([fpmix] Step 5.0). This holds in every characteristic. The remaining factors are the ω-parts of Π_δ ⊗ Π'_ε, and Lemma 1.1 filters them by the layers L(ω, δ, ε, β).

*Task step (1).* The cherry pieces (J ≠ [a] or J' ≠ [b]) reduce a or b by Lemma 1.3, in every characteristic. The (K2) pieces of [flrall] §3.3 (a leaf coarsened to its fibre ball) appear here as the factors (b) of Lemmas 2.1 and 2.3. They reduce a (or b) by one, also by Lemma 1.3 (see the factor E^♭ = ∅ in the proof of Lemma 2.1). In char 2 the signed ball at λ is Lin(R_λ(o)) ((C1), [flrall] Lemma 3.4), so this factor exists exactly as in [flrall].

---

## 2. The three moves with several blue leaves

### 2.1 The red recursion at any level (char 2)

**Lemma 2.1 (red recursion).** Let char F = 2. Let L = L(ω, δ, ε, β) be a layer, let j ≤ a, and let λ be a named level of Λ with λ > m_j such that M_j = λ in every state of L. (Either λ ∈ Λ_r and δ_j = "at λ", or λ ∈ Λ_b and β has rel(M_j, λ) = "=".) Then L has a finite filtration whose factors are of two kinds:

- (a) layers L(ω, δ', ε, β') with δ'_k = δ_k for k ≠ j, the same ε, the same entries of β that do not involve M_j, and M_j < λ in every state;
- (b) exactly one factor that is a G-subquotient of Lin(Σ_{r,J}) ⊗ Lin(Σ_b) with J = [a] ∖ {j}; it is an exit of (a, b) (Lemma 1.3).

PROVED.

*Proof.* *Step 1 (the comparison module).* The level λ is a red split λ(x_k, x_l) with k, l ≠ j, a marker or a blue split, because every red split that involves leaf j is ≤ m_j < λ. So λ is a function of the tuple with the leaf x_j removed. Let κ be the map (x, L, y) ↦ (x_{−j}, B(λ, x_j), L, y) on Σ_ω, where x_{−j} is x without its j-th entry and B(λ, x_j) is the red closed ball at level λ that contains x_j. g ∈ G maps the closed ball B(λ, x_j) onto B(α_g(λ), g x_j), and it maps the named level λ to α_g(λ). So κ is a G-map. Let Σ^♭ = κ(Σ_ω). By [flrall] Lemma 3.1, its mirror, and λ > m_j,

 Lin(Σ^♭) = ⊕_{(s_0^r, L, s_0^b)} Lin(R_λ(o_j)) ⊗ ⊗_{k ≠ j} Lin(o_k) ⊗ ⊗_{i ≤ b} Lin(o'_i),

with the sum over the skeleta of order type ω. Give coordinate j the basis h^λ_{E^♭}, E^♭ ⊆ (m_j, λ) finite, of (C6). Let P^♭ be the subquotient of Lin(Σ^♭) in which the coordinates k ≠ j get the piece conditions of Π_δ (E_k ≠ ∅ of position δ_k), the blue coordinates get the piece conditions of Π'_ε, and coordinate j is free. P^♭ is a G-subquotient, because these conditions are defined factor by factor by G-stable spans, as in [flrall] §3.1 and §3.3. On P^♭ let β^♭ be the type of Lemma 1.1 without the entries that involve M_j. The proof of Lemma 1.1 applies to P^♭ (coordinate j does not enter β^♭), so β^♭ defines a finite G-filtration of P^♭. Let L^♭ be its factor of type β^♭_0, where β^♭_0 is β without the entries that involve M_j. The states of L^♭ are the states of P^♭ of type β^♭_0, with E^♭ ⊆ (m_j, λ) arbitrary (E^♭ = ∅ included).

*Step 2 (L ≅ L^♭).* A state of L has E_j = E^♭ ∪ {λ} with E^♭ ⊆ (m_j, λ). Let θ map the class of this state to the class of the state of L^♭ with h^λ_{E^♭} at coordinate j and the same other data. The entries of β that involve M_j are fixed by M_j = λ and ω, except rel(M_j, n_i) = rel(λ, n_i). The relation rel(n_i, λ) is an entry of β^♭_0 if λ ∈ Λ_r, and it is fixed by ε_i (or by n_i < m'_i ≤ λ) if λ ∈ Λ_b. So θ is a bijection between the two bases. By (C4) it is enough to compare reindexings, red flips and blue flips.

- Reindexings: θ(α̃ e) = α̃ θ(e), because α moves λ, the closed balls and the relative words together.
- A red flip φ at a level t with prefix π that acts inside o_j. It fixes the other coordinates and all levels. If t < λ, then by (1.1) every term of (φ − 1)h_{E^♭ ∪ {λ}} has the form h_{S ∪ {t} ∪ E_{>t}} with λ ∈ E_{>t}, so its key is λ and its type is β. c(t, E^♭ ∪ {λ}) = c(t, E^♭), because t ≠ λ. By (C6) the same formula gives (φ − 1)h^λ_{E^♭} in L^♭, and all its terms have type β^♭_0. So θ(φ − 1) = (φ − 1)θ. If t = λ, then λ ∈ E_j, so c(λ, E_j) = −2 = 0 in characteristic 2, and (φ − 1) e = 0. On the other side φ fixes every closed ball at level λ (C6), so (φ − 1)θ(e) = 0. If t > λ, every term of (φ − 1) e has red key t > λ. Then δ_j changes (λ ∈ Λ_r) or rel(M_j, λ) changes from "=" to ">" (λ ∈ Λ_b). So the term is 0 in L. On the other side (φ − 1)θ(e) = 0 by (C6).
- A red flip that acts inside o_k, k ≠ j. It acts by the same formula on coordinate k on both sides and fixes everything else. A term survives in L if and only if δ_k and the entries of β that involve M_k are unchanged. These entries are entries of β^♭_0, so the same terms survive in L^♭.
- A red flip at a level t that meets no fibre ball from inside (t ≤ m_k for the balls it moves, or a prefix outside all fibre balls). It permutes the coarse skeleta, keeps all relative words and all levels, and maps R_λ(o_j) onto R_λ(φ o_j) with the same relative words (it changes only letters at levels ≤ m_j < λ). Both sides change in the same way.
- A blue flip ψ. It fixes every red word, hence every red closed ball, and every level (C6). It acts on the blue coordinates in the same way on both sides. A term survives in L if and only if ε and the entries of β that involve the blue keys are unchanged. Among these entries, rel(M_j, n_i) = rel(λ, n_i) is controlled on the other side by β^♭_0 or ε_i (see above). So the same terms survive. **In particular, if λ is a blue split, the blue flips at the level λ (they swap blue subtrees and permute the blue skeleta) commute with θ.**

So θ is a G-isomorphism.

*Step 3 (the filtration of L^♭).* For a state of L^♭ with E^♭ ≠ ∅ put M^♭ = max E^♭ ∈ (m_j, λ). Its *data* are the position of M^♭ relative to the levels of Λ in (m_j, λ) and the relations rel(M^♭, n_i), i ≤ b. By (C6) and [G] Lemma 2.1 for closed balls, M^♭ only rises under G, and it stays < λ; blue keys only fall. The span of the h^λ_{E^♭} with E^♭ ≠ ∅ is the augmentation ideal I(R_λ(o_j)), which is G-stable. So the data (ordered as in Lemma 1.1) define a finite G-filtration of the part E^♭ ≠ ∅ of L^♭, and the part E^♭ = ∅ is the top factor.

*Factor E^♭ = ∅.* The G-map (x_{−j}, B, L, y) ↦ (x_{−j}, o_{m_j}(B), L, y) maps Σ^♭ onto Σ_{r,J} × Σ_b (J = [a] ∖ {j}), and the induced linear map ε_j : Lin(Σ^♭) → Lin(Σ_{r,J} × Σ_b) is G-equivariant and onto. On each summand it is the augmentation of Lin(R_λ(o_j)), so its kernel is spanned by the states with E^♭ ≠ ∅. Write L^♭ = A/B with A, B spanned by states. Then the factor E^♭ = ∅ is A/(A ∩ (B + ker ε_j)) ≅ ε_j(A)/ε_j(B), a G-subquotient of Lin(Σ_{r,J}) ⊗ Lin(Σ_b). This is the factor (b).

*Factors with E^♭ ≠ ∅.* Fix the data e. Let δ'_j be the position of M^♭ relative to the red relevant levels above m_j, and let β' be β^♭_0 together with the entries rel(M_j, λ') (λ' ∈ Λ_b) and rel(M_j, n_i) given by e. The data e and δ'_j, β' contain the same information: the relation of M_j to every level of Λ and to every blue key. In particular L(ω, δ', ε, β') has M_j < λ in every state. Map the class of the state with h^λ_{E^♭} at coordinate j to the class of the state with h_{E^♭} (relative to o_j) at coordinate j. This is a bijection of bases. It commutes with reindexings. A red flip inside o_j at a level t < λ acts by (1.1) on both sides, and a term survives on one side if and only if the relation of M_j to every level and every blue key is unchanged, that is, if and only if it survives on the other side. A red flip inside o_j at a level t ≥ λ gives 0 on the side of L^♭ (C6); on the side of L(ω, δ', ε, β') its terms have key t ≥ λ, so the relation of M_j to λ changes and the terms are 0. All other flips act as in Step 2. By (C4) the factor of data e is G-isomorphic to L(ω, δ', ε, β'). These are the factors (a). ∎

*Remark 2.2.* For λ ∈ Λ_r this is [x2yeven] Lemma 3.3 (CONFIRMED [V2]) with several blue leaves; the proof there does not use b = 1. For λ ∈ Λ_b (a red key at a blue split) it is new. [syn4] §4.5 and [V2] §3.7 name this case as the obstruction for b ≥ 2, because a blue split is not a key and promotion does not apply. Lemma 2.1 shows that no promotion is needed: a blue split is a level that every flip fixes, like a marker, and the blue flips at the blue split fix every red closed ball. Only the flip at λ itself needs char 2 (c(λ, E) = −2 = 0).

### 2.2 The blue recursion at any level (char 2)

**Lemma 2.3 (blue recursion).** Let char F = 2. Let L = L(ω, δ, ε, β) be a layer, let i ≤ b, and let λ be a named level of Λ with λ < m'_i such that n_i = λ in every state of L. (Either λ ∈ Λ_b and ε_i = "at λ", or λ ∈ Λ_r and β has rel(n_i, λ) = "=".) Then L has a finite filtration whose factors are of two kinds:

- (a) layers L(ω, δ, ε', β') with ε'_k = ε_k for k ≠ i, the same δ, the same entries of β that do not involve n_i, and n_i > λ in every state;
- (b) exactly one factor that is a G-subquotient of Lin(Σ_r) ⊗ Lin(Σ_{b,J'}) with J' = [b] ∖ {i}; it is an exit of (a, b).

PROVED.

*Proof.* This is the mirror of Lemma 2.1, with the colours exchanged. The level λ is not a blue split that involves leaf i (those are ≥ m'_i > λ), so it is a function of the tuple without y_i. Coordinate i is replaced by the blue closed balls B'(λ, w) at level λ inside o'_i, with the basis h'^λ_{E^♭}, E^♭ ⊆ (λ, m'_i). A blue flip at a level t > λ inside o'_i acts on both sides by the mirror of (1.1). A blue flip at t = λ acts by c(λ, E) = −2 = 0 on the side of L (λ ∈ E'_i) and trivially on the blue closed balls at level λ. A blue flip at t < λ inside o'_i lowers the blue key below λ on the side of L (so the term is 0) and acts trivially on the blue closed balls at level λ. Red flips fix every blue word, every blue closed ball and every level. In particular the red flips at the level λ, if λ is a red split, swap red subtrees and fix every blue closed ball. The relation rel(M_j, n_i) = rel(M_j, λ) is fixed on the other side by δ_j (λ ∈ Λ_r, λ > m_j), by M_j > m_j ≥ λ, or by β (λ ∈ Λ_b). The factor E^♭ = ∅ is a subquotient of Lin(Σ_r) ⊗ Lin(Σ_{b,J'}) through the blue augmentation. The factors with E^♭ ≠ ∅ are the layers with n_i = min E^♭ > λ. ∎

### 2.3 Promotion with several keys (every field)

**Lemma 2.4 (promotion).** Let L = L(ω, δ, ε, β) be a layer of Π_δ(Σ_r) ⊗ Π'_ε(Σ_b). Suppose that β has an entry rel(M_{j_0}, n_{i_0}) = "=", and that no key of L equals a level of Λ. Put I = {j : rel(M_j, n_{i_0}) = "="} and I' = {i : rel(M_{j_0}, n_i) = "="}. In every state let k be the common value M_j = n_i (j ∈ I, i ∈ I'). Let Σ'_r be the G-orbit of (x, L, k) in X^a × Λ^(c+1), where k has the position fixed by δ_{j_0} and β, and let ω' be the order type of Λ ∪ {k}. Then appending k to the markers induces a G-isomorphism of L onto the layer L' = L(ω', δ', ε, β') of Π_{δ'}(Σ'_r) ⊗ Π'_ε(Σ_b), where

- δ'_j = "at k" for j ∈ I, and for j ∉ I, δ'_j is the position of M_j relative to the red relevant levels of (x, L, k) above m_j;
- β' is β together with the entries rel(n_i, k): "=" for i ∈ I', and rel(n_i, M_{j_0}) (an entry of β) for i ∉ I'.

This holds over every field. PROVED.

*Proof.* *The sets I, I' and k.* For every state, M_j = n_{i_0} if and only if j ∈ I, and n_i = M_{j_0} if and only if i ∈ I'. So M_j = k for j ∈ I, n_i = k for i ∈ I', M_j ≠ k for j ∉ I and n_i ≠ k for i ∉ I', in every state. The position of k = M_{j_0} relative to the red relevant levels is fixed by δ_{j_0} (above m_{j_0}) and by k > m_{j_0} (below it); its position relative to the blue splits is fixed by β. By [G] (F1), Σ'_r is one G-orbit, and ω' is fixed. k is not a level of Λ, because no key equals a level.

*Bijection.* A state of L determines k, and appending k gives a state of Π_{δ'}(Σ'_r) ⊗ Π'_ε of order type ω'. Its type is β' and its positions are δ': for j ∈ I, M_j = k; for j ∉ I with k > m_j, the position of M_j relative to the levels with k added is fixed by δ_j and rel(M_j, k) = rel(M_j, n_{i_0}) ∈ β. Conversely, a state of L' with k removed is a state of L. So the map is a bijection of bases.

*Equivariance.* Reindexings commute, because k moves with α. A flip g fixes all levels, k included, and acts on the words in the same way on both sides. So it suffices to show that a term e' of g e (e a state of L) survives in L if and only if it survives in L'. By Lemma 1.1, M_j(e') ≥ M_j(e) and n_i(e') ≤ n_i(e). The term survives in L if and only if δ, ε and β are unchanged. For j ∈ I and i ∈ I' this gives M_j(e') = n_i(e'), and with M_j(e') ≥ k ≥ n_i(e') it gives M_j(e') = n_i(e') = k. The term survives in L' if and only if δ', ε and β' are unchanged. For j ∈ I this includes M_j(e') = k (a larger key has a higher position than "at k"), and for i ∈ I' it includes n_i(e') = k. Given these equalities, the other conditions agree:
- for j ∉ I: "rel(M_j, n_i) unchanged for i ∈ I'" is the same as "rel(M_j, k) unchanged", so "δ_j and β unchanged" is the same as "δ'_j and β' unchanged";
- for i ∉ I': "rel(M_j, n_i) unchanged for j ∈ I" is the same as "rel(n_i, k) unchanged";
- the entries of the keys at k do not change, and the entries between keys outside I ∪ I' are the same on both sides.
By (C4) the bijection is a G-isomorphism. ∎

*Remark 2.5.* For b = 1 this is [x2yeven] Lemma 3.5 (CONFIRMED [V2]). With b ≥ 2 the new points are: several blue keys can sit at k (the set I'), and k has a position relative to the blue splits. Neither point changes the proof, because the marker k is a red marker, every flip fixes it, and the blue positions ε do not refer to markers.

---

## 3. The main theorem

### 3.1 The measure

For a layer L of (a, b) let Λ ⊆ Q be its finite set of levels (as values) and put

 A(L) = Σ_{j ≤ a, i ≤ b} ρ(M_j, n_i), with ρ(<) = 0, ρ(=) = 1, ρ(>) = 2;
 B(L) = Σ_{j ≤ a} #{λ ∈ Λ : λ ≤ M_j} + Σ_{i ≤ b} #{λ ∈ Λ : λ ≥ n_i};
 μ(L) = (A(L), B(L)) in the lexicographic order on N × N.

A(L) and B(L) do not depend on the state: δ, ε, β and ω fix every relation of a key to a level and of a red key to a blue key. N × N with the lexicographic order is well ordered.

**Lemma 3.1 (the measure drops).**
1. In Lemma 2.1, every factor (a) L_1 has A(L_1) ≤ A(L) and B(L_1) < B(L).
2. In Lemma 2.3, every factor (a) L_1 has A(L_1) ≤ A(L) and B(L_1) < B(L).
3. In Lemma 2.4 followed by Lemma 2.1 applied to L' and one j_0 ∈ I (with λ = k), every factor (a) L_1 has A(L_1) ≤ A(L) − |I'| < A(L).
PROVED.

*Proof.* (1) The factors have the same levels Λ and M_j < λ = M_j(L). So ρ(M_j, n_i) does not increase for any i, the other keys do not change, and the level λ is no longer counted for M_j. (2) The mirror. (3) A does not depend on the markers. In a factor (a) of Lemma 2.1 for L' and j_0, M_{j_0} < k. For i ∈ I', n_i = k, so ρ(M_{j_0}, n_i) drops from 1 to 0. For i ∉ I', ρ(M_{j_0}, n_i) ≤ ρ(k, n_i) = ρ(M_{j_0}(L), n_i). All other pairs do not change. ∎

### 3.2 The theorem

**Theorem 3.2 (char 2).** Let char F = 2. For all a, b, c ≥ 0, Lin_F(X^a × Y^b × Λ^c) has finite length. PROVED.

*Proof.* Strong induction on a + b, for all c at once.

*Base.* If b = 0, this is [flrall] Theorem 3.6 (REPAIRED, every field). If a = 0, Lin(Y^b × Λ^c) is the image of Lin(X^b × Λ^c) under the reversal θ, so [flrall] Theorem 3.6 applies again.

*Step.* Let a, b ≥ 1. Lin(X^a × Y^b × Λ^c) = ⊕ Lin(Σ_r) ⊗ Lin(Σ_b) over the finitely many G-orbits Σ_r of X^a × Λ^c and Σ_b of Y^b. An orbit with repeated leaves or repeated markers is isomorphic to an orbit with fewer leaves or fewer markers (equality pattern). Fewer leaves is covered by the induction hypothesis. So it suffices to show, for every c, every Σ_r with a distinct leaves and c distinct markers, and every Σ_b with b distinct leaves, that Lin(Σ_r) ⊗ Lin(Σ_b) has finite length. Tensor products over F are exact. The tensor product of the two filtrations of §1.1 has the factors G_J(Σ_r) ⊗ G'_{J'}(Σ_b). If J ≠ [a] or J' ≠ [b], the factor is an exit (Lemma 1.3), so it has finite length by the induction hypothesis. The factors with J = [a] and J' = [b] are filtered by the ω-parts of the pieces Π_δ ⊗ Π'_ε, and these by the layers L(ω, δ, ε, β) (Lemma 1.1). There are finitely many of each.

It remains to show: **every layer L of (a, b) has finite length** (for every c, Σ_r, Σ_b, ω, δ, ε, β). I use induction on μ(L). Exactly one of the following cases is chosen, in this order.

1. Some red key equals a level of Λ. Apply Lemma 2.1. The factors (b) are exits. The factors (a) have a smaller μ (Lemma 3.1 (1)).
2. Some blue key equals a level of Λ. Apply Lemma 2.3. The factors (b) are exits. The factors (a) have a smaller μ (Lemma 3.1 (2)).
3. Some red key equals some blue key. Then no key equals a level (cases 1 and 2 do not apply). Apply Lemma 2.4: L ≅ L', a layer of (a, b) with c + 1 markers, in which M_{j_0} = k is a level of Λ'. Apply Lemma 2.1 to L' and j_0. The factors (b) are exits. The factors (a) have a smaller μ than L (Lemma 3.1 (3)).
4. Otherwise L is alone (Definition 1.2), and it has finite length by (C3).

In cases 1–3, L has a finite filtration whose factors have finite length (exits by the outer induction, the other factors by the inner induction). So L has finite length. ∎

*Remarks.*
1. The induction runs over all c at once, because case 3 adds a marker. The exits also add markers (the splits of the coarsened leaves become markers, Lemma 1.3).
2. Only Lemmas 2.1 and 2.3 use char 2, and only at the flip at the level λ itself. Lemma 2.4, Lemma 1.1, Lemma 1.3 and (C3) hold over every field.
3. For b = 1 the theorem is [x2yeven] Theorem 3.6 (CONFIRMED [V2]). The proof above does not use the isolation theorem [x2yeven] Theorem 3.2 (one blue leaf); it uses (C3), which covers every b. For a = b = 1 it gives back [x2yeven] Theorem 2.3 with a slightly different recursion tree (Lemma 2.1 first, instead of the move RB).

### 3.3 Corollaries

**Corollary 3.3 (char 2, d = 4).**
1. N_2 = L_1 ⊗ L~_1 has finite length.
2. Lin_F(X^(2) × Y^(2)) has finite length.
3. T has FL at d = 4 in characteristic 2. With [syn4] §5.2 (d = 4 in characteristic ≠ 2, CONFIRMED), **T has FL at d = 4 over every field.**
PROVED.

*Proof.* Let Σ_r be the orbit of pairs of distinct red leaves (c = 0) and Σ_b the orbit of pairs of distinct blue leaves. Then L_1 = G_{12}(Σ_r) = Π_{(top, top)} (no relevant level lies above the split p), and L~_1 = Π'_{(bottom, bottom)}. So N_2 = L_1 ⊗ L~_1 is the sum of its three ω-parts (p < q, p = q, p > q), and each is filtered by layers of (2, 2). Every layer has finite length by the proof of Theorem 3.2. (2) is Theorem 3.2 with a = b = 2, c = 0. (3) Lin(T^4) is the direct sum of the permutation modules of the G-orbits of 4-tuples of leaves; an orbit with a red and b blue coordinates is isomorphic to an orbit of X^a × Y^b (permute the coordinates). Theorem 3.2 with c = 0 covers all of them. ∎

**Corollary 3.4 (char 2, all d).**
1. T has FL in characteristic 2: Lin_F(T^d) has finite length for every d.
2. FP(S, S') holds in characteristic 2 for every simple subquotient S of some Lin(X^a) and every simple subquotient S' of some Lin(Y^b).
3. With [fpmix] Theorem 5.1 (characteristic ≠ 2; REPAIRED by one check, [V1] C9), **T has FL over every field**, and with [accN] (ACC over every left-noetherian ring, CONFIRMED in round 2), T has FL and ACC for every d over every field.
PROVED (1, 2); (3) PROVED given [fpmix] Theorem 5.1.

*Proof.* (1) As in Corollary 3.3 (3), for every d. (2) S ⊗ S' is a subquotient of Lin(X^a × Y^b) (tensor products over F are exact). (3) Combine (1) with [fpmix] Theorem 5.1 and [accN]. ∎

*What does not depend on [fpmix] Theorem 5.1.* Corollary 3.3 and Corollary 3.4 (1)–(2) use from [fpmix] only Lemma 1.1, Step 5.0, Step 5.1 and the claim C10 ((C2), (C3)); [V1] confirms all of these. Without Theorem 5.1: T has FL over every field for d ≤ 4, and in characteristic 2 for every d.

---

## 4. Window tests of the moves (COMPUTED)

Code: `proof/12-bhk/code/round5/abeven/model.py` and `test_moves.py` (pure Python 3).

**Model.** Window of levels {0, …, N − 1}. Red words and blue words are subsets of the window. The generators are **all** red flips φ_{j,π} (every level j, every prefix π ⊆ [0, j)) and **all** blue flips ψ_{j,σ} (every suffix σ ⊆ (j, N)), not only the empty-prefix ones. A flip is applied to the words of each leaf (the standard basis), and the result is converted back to the pieces basis of §1: for a = 2 the coarse skeleton (p, prefix, bit) and the relative h-words of the two leaves; for a = 1 the absolute h-word; the blue mirror for b = 1, 2. A closed-ball coordinate ('B', λ, E) is a red closed ball at level λ with relative h-word E (the flip is applied to the word truncated at λ, and the result is truncated again); the blue mirror is the same. Coefficients are reduced mod P. The *data* of a state are the order of the named levels, the relation of every key to every named level and the relation of every red key to every blue key; two states lie in the same layer if and only if they have the same data (§1.3).

**Tests.** For every sampled state s of the case and every flip g:
- *monotonicity* (Lemma 1.1): every term of g s has data ≥ the data of s (red keys rise, blue keys fall, entry by entry);
- *step 2* of Lemma 2.1 or 2.3: θ(proj_L(g s)) = proj_{L♭}(g θ(s)), where θ replaces the coordinate at the level λ by the closed ball at λ;
- *step 3*: for the states of L♭ with E♭ ≠ ∅, the identification of the factor of data e with the layer L(ω, δ', ε, β') commutes with g modulo the respective higher terms;
- *promotion* (Lemma 2.4): θ(proj_L(g s)) = proj_{L'}(g θ(s)), where θ appends the marker k.

**Cases.** Rq: a = b = 2, red key M_1 = q (the blue split; the new case). Rq1: a = 1, b = 2, M = q. Rl: a = b = 2 with one marker l, M_1 = l. Bp: a = b = 2, blue key n_1 = p (the red split; new). Bp1: a = 2, b = 1, n = p ([x2yeven] Lemma 3.4). Bl: a = b = 2, one marker, n_1 = l. P: a = b = 2, some red key equals some blue key and no key lies at a level (the cases with two blue keys or two red keys at k are included; the program counts the states with ≥ 3 keys at one level). P1: a = 1, b = 2, the same.

Commands (in `proof/12-bhk/code/round5/abeven/`; arguments N P K seed, K = the number of sampled states per case):
`python3 test_moves.py 5 2 3000 1`, `python3 test_moves.py 5 3 1000 1`, `python3 test_moves.py 6 2 1500 2`, `python3 test_moves.py 6 3 500 2`. Outputs: `out_moves_5_F2.txt`, `out_moves_5_F3.txt`, `out_moves_6_F2.txt`, `out_moves_6_F3.txt`.

Results for N = 5 (all 62 flips; 3000 states per case over F_2, 1000 over F_3):

| case | states (of all in the window) | monotonicity: bad / tests | step 2 F_2 | step 3 F_2 | promotion F_2 | step 2 F_3 (control) | step 3 F_3 | promotion F_3 |
|---|---|---|---|---|---|---|---|---|
| Rq | 3000 (of 233 216) | 0 / 256 472 | 0 / 186 000 | 0 / 135 098 | – | **2487 / 62 000** | 0 / 42 966 | – |
| Rq1 | 3000 (of 9 088) | 0 / 262 035 | 0 / 186 000 | 0 / 171 802 | – | **4687 / 62 000** | 0 / 57 350 | – |
| Rl | 3000 (of 538 756) | 0 / 257 629 | 0 / 186 000 | 0 / 119 412 | – | **2299 / 62 000** | 0 / 40 238 | – |
| Bp | 3000 (of 233 216) | 0 / 256 255 | 0 / 186 000 | 0 / 131 874 | – | **2560 / 62 000** | 0 / 45 632 | – |
| Bp1 | 3000 (of 9 088) | 0 / 261 495 | 0 / 186 000 | 0 / 169 756 | – | **4803 / 62 000** | 0 / 57 598 | – |
| Bl | 3000 (of 538 756) | 0 / 256 219 | 0 / 186 000 | 0 / 120 714 | – | **2245 / 62 000** | 0 / 38 998 | – |
| P | 3000 (of 13 424; 1324 with ≥ 3 keys at one level) | 0 / 291 367 | – | – | 0 / 186 000 | – | – | 0 / 62 000 |
| P1 | 2400 (all; 416 with ≥ 3 keys at one level) | 0 / 232 936 | – | – | 0 / 148 800 | – | – | 0 / 62 000 |

(The F_3 monotonicity tests also give 0 bad.)

Reading. Over F_2 every test passes. Over F_3 the step 2 test fails in every recursion case, as it must: the flip at the level λ acts on the side of L by c(λ, E) = −2 ≠ 0. The step 3 test and the promotion test pass over F_3 too, as they must: their proofs do not use char 2. So the window confirms exactly the division of labour of §2: only the identification of a key at a level with a closed ball needs char 2. The new cases Rq, Rq1 (a red key at the blue split) and Bp (a blue key at the red split) behave like the old ones (Rl, Bp1, Bl).

**Results for N = 6** (all 126 flips; 1500 states per case over F_2, 500 over F_3; seed 2). F_2: 0 bad results in all tests and all eight cases (for example Rq: monotonicity 0 / 259 360, step 2 0 / 189 000, step 3 0 / 156 366; P: promotion 0 / 189 000, 440 states with ≥ 3 keys at one level). F_3: step 2 fails in every recursion case (Rq 1750, Rq1 3463, Rl 1562, Bp 1895, Bp1 3455, Bl 1492, each of 63 000), and every other test passes.

### 4.1 Test of the twin isolation in alone layers with a = b = 2 (COMPUTED)

(C3) = [fpmix] C10 is CONFIRMED. It is the base of the induction, so I also tested its isolation step directly in the new situation a = b = 2, in char 2.

Program: `isolation_test.py`. Levels of the states: 5, 10, 15, 20, 25 (a window of 27 levels). A trial takes a random alone layer of N_2 (c = 0, p < q), a random vector u of 6 states on one red skeleton (p, π) and one blue skeleton (q, σ), plus 2 states on other skeleta with the same layer data. The blue phase applies, for each blue ball, the operator g − 1 with g the blue flip at N − 1 (or N − 2 if N − 1 is used) with the suffix of the ball and a maximal word among the terms with the minimal key N (minfirst). The red phase applies the mirror (maxfirst, the twin at M + 1 or M + 2). The operators project to the layer. The test asks: the product P of the four operators kills the part of u on the other words and on the other skeleta, and P does not kill the part on the isolated words.

Commands: `python3 isolation_test.py 2000 11 2` and `python3 isolation_test.py 1000 12 3` (output `out_isolation.txt`). Results: F_2: 2000 of 2000 trials pass. F_3: 999 of 1000 trials pass; in the remaining trial the sampler finds no alone state (no test). Remark: the twins must lie at fresh levels, and the choice of the minimal key and of the maximal word must use the terms on the fixed skeleton only. A first version of the program that broke these two rules gave false failures.

---

## 5. Recursion lower bounds in characteristic 2

The proof of Theorem 3.2 gives, for every layer, a finite recursion tree. Lengths add along a finite filtration, and a factor of a factor is a subquotient. So the length of a layer is the sum of the lengths of the leaves of its tree, counted with multiplicity. A lower bound for each leaf gives a lower bound for the layer. For this I need the exits as exact layers (not only as subquotients), and a lower bound for the alone layers with two leaves of one colour.

### 5.1 The exits are layers

**Lemma 5.1 (exits are layers).** Let L be a layer of (a, b) with a ≤ 2, and let j, λ be as in Lemma 2.1. Let F_b be the factor (b) of Lemma 2.1.
1. If a = 1, F_b is G-isomorphic to the layer of Lin(Λ^c-orbit) ⊗ Π'_ε (a = 0) with the same markers, the same ω restricted to the remaining levels, the same ε and the same entries rel(n_i, λ'').
2. If a = 2, let j' be the other red leaf. F_b is G-isomorphic to the layer of (a, b) = (1, b) for the orbit of (x_{j'}, L, p) in X × Λ^(c+1) (the red split p becomes a marker; it is merged with a marker that has the same value), tensored with Π'_ε, in which the red key M_{j'} (now an absolute h-key, > p) has the same relation to every level and to every blue key as in L, and the blue data are those of L.
3. The mirror statements hold for the factor (b) of Lemma 2.3.
PROVED (every field).

*Proof.* (2) is [x2yeven] Lemma 5.1 (CONFIRMED [V2] C1) with the blue factor Lin(Y) replaced by Π'_ε. The proof there works for a fixed blue word and fixed markers: G_{{j'}}(Σ_r) is the span of the h_D (D the absolute h-word of x_{j'}) with max D > p inside Lin of the orbit of (x_{j'}, p, L), and for every fixed word E above p the vectors h_{D' ∪ E} (D' ⊆ (−∞, p]) and o ⊗ h^{rel o}_E (o an open ball at p) span the same space. The conditions that cut out F_b and the layer are conditions on max E = M_{j'}, on the blue keys and on the levels. They are the same conditions. The blue factor does not enter the change of basis. (1) The bottom factor of Lin(R_λ(X)) is F with the trivial action, and the conditions on the blue coordinates are those of the layer. (3) The mirror by θ. ∎

The same argument identifies the pieces of Lin(X^(2)) with layers of Lin(X × Λ) ([x2yeven] Lemma 5.1, [fp21] §1): G_{{1}} ≅ G_{{2}} ≅ the span of the h_D ⊗ p with max D > p, and G_∅ ≅ Lin(X × Λ)_{(x,p)}/(that span), with the basis h_D ⊗ p, D ⊆ (−∞, p]. The blue mirror holds for Lin(Y^(2)).

### 5.2 Alone layers with two leaves of one colour

**Lemma 5.2 (free symmetry).** Let L = L(ω, δ, ε, β) be a layer, and let Γ' be the group of pairs (σ_r, σ_b) ∈ Γ_r × Γ_b that map the data (δ, ε, β), with the keys permuted, to themselves. Then length L ≥ |Γ'|, over every field. PROVED.

*Proof.* Γ_r × Γ_b permutes the coordinates of Lin(Σ_r × Σ_b). This commutes with the diagonal G-action. Every σ_r ∈ Γ_r preserves all splits ([flrall] Step 2, end), so the action preserves ω, maps states to states and maps L(ω, δ, ε, β) onto the layer with the permuted data. So Γ' acts on L by G-maps. A non-trivial element changes the skeleton of every state (the fibre balls of distinct coordinates are disjoint), so Γ' permutes the basis of states freely, and L ≅ F[Γ'] ⊗ W as an F[Γ']-module, with W ≠ 0. For every left ideal J of F[Γ'], J·L is a G-submodule, and J ⊊ J' gives J·L ⊊ J'·L. Γ' is an elementary abelian 2-group, so the regular module F[Γ'] has composition length |Γ'|: in char 2 the only simple module of a 2-group is the trivial module, of dimension 1; in char ≠ 2, F[Γ'] is the sum of |Γ'| characters with values ±1. A composition series of left ideals gives a chain of G-submodules of L of length |Γ'|. ∎

For a = 2, Γ_r = {1, τ}; for a = 1, Γ_r = 1. So |Γ'| ∈ {1, 2, 4}. For b = 1 and an alone layer with a = 2, Lemma 5.2 is [x2yeven] Lemma 5.2.

### 5.3 The bounds

Leaf bounds used (all PROVED): for a layer with a ≤ 1 and b ≤ 1, the layer is a type of Lin(X × Y × Λ^(c)) and its bound is Σ 2^f over the leaves of its char-2 recursion ([x2yeven] §2.3, `types_rec.py`, CONFIRMED [V2] A4; [fpodd] Cor 5.2); for an alone layer with a = 2 or b = 2, the bound |Γ'| of Lemma 5.2. The exits are evaluated through Lemma 5.1. The order of the moves is that of the proof of Theorem 3.2 (red recursion first, then blue recursion, then promotion; the first key in index order).

Programs: `lb_engine.py` (the recursion on symbolic layers: level groups, codes of the keys, relations inside a gap, with a realisability test by brute force over weak orders) and `lb_run.py` (the start layers). `lb_indep.py` is an independent second implementation: it works with concrete rational configurations, finds the children by moving the key to every interesting value for every realisation of the layer, and uses classes of configurations. Both give the same numbers.

Commands (in `proof/12-bhk/code/round5/abeven/`): `python3 lb_run.py` (4 s), `python3 lb_indep.py` (2 s).

**Calibration (COMPUTED).** The engine gives back the proved values of [x2yeven] Theorem 5.3 exactly:

| module (char 2) | this engine | known |
|---|---|---|
| L_1 ⊗ I_Y | 616, with 20 coarse exits (524), 35 alone (2,1) layers (54), 23 red-only pieces (38) | 616 with the same leaf counts ([x2yeven] Thm 5.3, CONFIRMED [V2] C2) |
| Lin(X^(2) × Y) | 804 | 804 |
| Lin(X × Y^(2)) | 804 | 804 (mirror) |
| Lin(X^(2)) | 12 | 12 |
| Lin(X × Y) | 10 | 10 |

**Theorem 5.3 (char 2).**
1. N_2 = L_1 ⊗ L~_1 has length ≥ 8 118 624. Its ω-parts: p < q: 227 start layers (45 alone), bound 8 118 616; p = q: one start layer, alone, bound 4; p > q: one start layer, alone, bound 4. (229 start layers in all, the number of types of [x2y2odd] Lemma 2.2.)
2. length(((1 + τ)L_1) ⊗ ((1 + τ~)L~_1)) = length(N_2)/4 ≥ 2 029 656.
3. length Lin_F(X^(2) × Y^(2)) ≥ 8 242 140.
4. length Lin_F(X^2 × Y^2) ≥ 8 242 140 + 804 + 804 + 10 = 8 243 758, and the (2, 2) part of Lin_F(T^4) (six copies of Lin(X^2 × Y^2)) has length ≥ 49 462 548.
PROVED, given the arithmetic of the COMPUTED trees.

*Proof.* (1) and (3): the recursion trees and Lemmas 5.1, 5.2. (2) τ swaps the two red coordinates and τ~ the two blue coordinates. They commute with G and with each other, and the group ⟨τ, τ~⟩ ≅ (Z/2)^2 permutes the states of N_2 freely (Lemma 5.2). So N_2 ≅ F[⟨τ, τ~⟩] ⊗ W as a module over this group. In char 2, multiplication by 1 + τ gives N_2/(1 + τ)N_2 ≅ (1 + τ)N_2, because ker(1 + τ) = (1 + τ)N_2 on a free F⟨τ⟩-module. In the same way (1 + τ)N_2/(1 + τ)(1 + τ~)N_2 ≅ (1 + τ)(1 + τ~)N_2, and (1 + τ)(1 + τ~)N_2 = ((1 + τ)L_1) ⊗ ((1 + τ~)L~_1). So length N_2 = 4 · length(((1 + τ)L_1) ⊗ ((1 + τ~)L~_1)). (3) The start layers of Lin(X^(2) × Y^(2)) are the layers of the sixteen products G_J ⊗ G'_{J'} (J, J' ∈ {∅, {1}, {2}, {1,2}}) with the three order types of p and q, identified with layers of smaller modules by §5.1; G_{{1}} ≅ G_{{2}} gives the multiplicity 2. The table printed by `lb_run.py` lists all 48 parts. (4) Lin(X^2 × Y^2) = Lin(X^(2) × Y^(2)) ⊕ Lin(X^(2) × Y) ⊕ Lin(X × Y^(2)) ⊕ Lin(X × Y) (equality patterns), and the (2,2) part of Lin(T^4) is the sum over the six colour patterns. ∎

Leaves of the tree of N_2 (part p < q), with multiplicity: 26 769 alone (2,2) layers (bound 64 356); 70 808 alone (2,1) layers and 70 808 alone (1,2) layers (111 704 each); 30 568 alone (2,0) and 30 568 alone (0,2) layers (48 632 each); 57 936 exits to types of Lin(X × Y × Λ^(c)) (7 219 164) and 21 932 exits to types of Lin(Y × Λ^(c)) (514 424). The exits carry 95 % of the bound. Their level groups: up to six (p, q and four markers from promotions). The largest start layer is M_1 = M_2 = q, n_1 = n_2 = p (bound 476 724): after the two recursions the four keys share the gap (p, q), and their coincidences create up to four new markers.

**Comparison with 16 609.** The window bound of [compute4] (CONFIRMED in round 3) for Lin_{F_2}(X^(2) × Y^(2)) is 16 609. The proved bound of Theorem 5.3 is about 500 times larger. This agrees with [V3] §3.11: the window counts stay far below the true lengths, because a window of four or five levels cannot hold the up to six level groups (and the free markers) of the deep leaves of the recursion. In characteristic ≠ 2, L_1^e ⊗ L~_1^{e'} = 83 for each of the four signs, so N_2 has length exactly 332 there ([x2y2odd], CONFIRMED [V1]); the char-2 bound for N_2 is about 24 000 times larger. The reason is the char-2 recursion: every coincidence layer is a permutation module of closed balls, and its keys produce new coincidences and new markers.

*Remark on the upper bound.* The proof of Theorem 3.2 also gives an upper bound (the bound of (C3) for each alone leaf, and [x2yeven] (A3) for the exits), but I did not evaluate it. FL does not need it.

The helper `lb_debug.py` prints the distribution of the leaves by the number of level groups (`python3 lb_debug.py`, 2 s): the exits of N_2 to types of Lin(X × Y × Λ^(c)) have 2, 3, 4, 5, 6 level groups 92, 2640, 12 880, 35 584, 28 672 times, with bounds 2644, 181 632, 1 816 448, 4 667 904, 1 064 960; the tree uses 8572 promotions.

---

## 6. Claims and open questions

### 6.1 Claims

| id | statement | status | where |
|---|---|---|---|
| A1 | Monotonicity and type filtration for (a, b) leaves with markers, every field (Lemma 1.1). | PROVED | §1.2 |
| A2 | Red recursion at any level λ of Λ_r ∪ Λ_b, including a blue split, in char 2 (Lemma 2.1). The blue flips at λ fix every red closed ball at λ; only the flip at λ needs c(λ, E) = −2 = 0. | PROVED | §2.1 |
| A3 | Blue recursion at any level, char 2 (Lemma 2.3). | PROVED | §2.2 |
| A4 | Promotion with several red and blue keys at one value k, every field (Lemma 2.4). | PROVED | §2.3 |
| A5 | The measure (A, B) drops in every move (Lemma 3.1). | PROVED | §3.1 |
| B1 | Char 2: Lin_F(X^a × Y^b × Λ^c) has finite length for all a, b, c (Theorem 3.2). | PROVED | §3.2 |
| B2 | Char 2: N_2 = L_1 ⊗ L~_1 and Lin(X^(2) × Y^(2)) have finite length. T has FL at d = 4 over every field (with [syn4] §5.2). | PROVED | §3.3 |
| B3 | T has FL in char 2 for every d; FP holds in char 2. With [fpmix] Thm 5.1 (REPAIRED), T has FL, and FL + ACC, over every field. | PROVED (given Thm 5.1 for the last part) | §3.3 |
| C1 | Window tests over F_2 (N = 5, 6, all flips): 0 failures in monotonicity, the θ-identification, the factor identification and promotion; over F_3 only the θ-identification fails. | COMPUTED | §4 |
| C2 | Twin isolation in alone layers with a = b = 2: 2000 / 2000 trials over F_2, all tested trials over F_3. | COMPUTED | §4.1 |
| D1 | The exits are exact layers (Lemma 5.1) and an alone layer has length at least the order of Γ' (Lemma 5.2). | PROVED | §5.1, §5.2 |
| D2 | The recursion bound gives back 616, 804, 804, 12, 10 exactly. | COMPUTED | §5.3 |
| D3 | Char 2: length N_2 ≥ 8 118 624; length ((1 + τ)L_1) ⊗ ((1 + τ~)L~_1) ≥ 2 029 656; length Lin(X^(2) × Y^(2)) ≥ 8 242 140 (the window bound is 16 609). | PROVED from COMPUTED trees (two programs agree) | §5.3 |

### 6.2 Open questions

1. An independent check of Lemma 2.1 at a blue split (step 2: the blue flips at λ = q fix the red closed balls) and of the measure argument of Theorem 3.2.
2. A second check of [fpmix] Theorem 5.1 (characteristic ≠ 2, REPAIRED by one check). FL over every field for d ≥ 5 depends on it.
3. Upper bounds and exact lengths in char 2. The proof gives an upper bound through (C3) and [x2yeven] (A3), but I did not evaluate it. Is length N_2 = 8 118 624?
4. A bound on the generation degree in char 2 (for the degree questions of [gendeg]).
