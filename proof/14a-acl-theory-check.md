# 14a-check. Referee report on `proof/14a-acl-theory.md`

**Status of this file.** Finished (first run).

**Checked report.** [14a] = `proof/14a-acl-theory.md`. Other sources that I read: the note `experiment.tex` (`defn:no-algebraicity`, `defn:least-supports`, `rmk:supports`, `lem:least-supports-coordinates`, `eg:least-supports`, `defn:local-coefficients`, `conj:local-coefficients`, `rmk:counterexample-general`, `rmk:conj-false`, `defn:ramsey-class`, `conv:parameters`, `lem:finitely-many-orbits`, `lem:degree-one`, `cor:degree-one`, `rmk:criterion`, `cor:four-structures`, `rmk:four-structures`, `conv:topology`, `thm:kpt`, `lem:support`, `cor:ramsey-main`, `rmk:ramsey-main`); [11] = `proof/11-imaginaries.md` (Setting 2.1, Conjecture 5.1); [11a] = `proof/11a-imaginaries-d1.md` (Definitions 1.2, 1.4, Remark 1.3, Example 1.5, Lemmas 1.6, 1.7, 2.3, 2.4, 2.5, Proposition 1.8, Setting 4.6, Proposition 4.7); [12c] = `proof/12c-sorts-closures.md` (Setting 1.1, Definitions 2.1, 2.2, Lemma 2.3, Theorem 5.3, Remark 5.4, Propositions 6.1, 6.2, Corollary 6.3, Proposition 7.1) and its check [12c-c] = `proof/12c-sorts-closures-check1.md` (Section 0); [09] = `proof/09-least-supports.md` (Section 0, Proposition 4.1) and [09-j] = `proof/09-check-judgement.md` (Section 0); [14b] = `proof/14b-acl-computations.md` (Section 0, work in progress); [KPT] in the scratchpad, `dl/kpt/kpt.txt`, lines 1100 to 1116 and 1315 to 1380.

**Verdict words.** *correct*: I found no error. *correct after repair*: the claim is true, and it is fully justified after the repair that I give. *wrong*: the claim is false. *unverified*: I could not decide it.

**Method.** I read [14a] completely. For each claim of its Section 0, I checked every step of the proof against the exact definitions, the order of the quantifiers and the hypotheses of each cited result. I read each cited statement at its source. I reran both commands of [14a], Section 9. I wrote two new programs (Section 4): `experiments/local-coefficients/examples/check14a_closed.rs`, which shares no code with the crate or with the programs of [14a] and [14b], and `experiments/local-coefficients/examples/check14a_crate.rs`, which uses the exact membership test of the crate. I edited no other file.

---

## 0. Verdicts

**Summary.** I found no false claim in the table of [14a]. All proofs are complete, except for points of wording. I found one false statement outside the table: Section 8.4 (2) of [14a] calls a question open that the results of [14a] already answer (E1 below). I found three statements whose justification or credit must change: the computation C1 does not test part (3) of Theorem 4.1, although the text says so (E2); Corollary 5.8 is not new, since [09] proves it directly (E3); and Remark 6.6 uses only EI_2 where Theorem 6.2 needs EI and a unary coding set (E4, repaired with [09], Proposition 4.1). I add one result that [14a] lists as not studied: at a level d < n, Ŵ^cl = Ŵ for every W (A1). Two new programs confirm, on all finite test sets that I could run, Theorem 4.1 (3) for every configuration in G2 at d = 2 and d = 3, Proposition 2.8 (4), Proposition 7.3 (2), W = Ŵ in Ord^c at d ≤ 3, and W = Ŵ^cl in `paired` at d = 2 (Section 4).

| # | claim of [14a] | verdict | reason |
|---|---|---|---|
| 1 | (H1) acl = dcl for finite X; dcl(X) finite; closure operator, G_{dcl(X)} = G_X | correct | §1.1 |
| 2 | Lemma 1.5: p(a) ⊆ dcl(a); a ↦ dcl(a) bijective onto a closed orbit; G-maps O → O are the identity | correct | §1.1 |
| 3 | (H2 a) J^cl_d(Q) = J_d(Q); Ŵ^cl = real part of W^eq | correct | §1.2 |
| 4 | (H2 b) W ⊆ W^eq ⊆ Ŵ^cl ⊆ Ŵ | correct | §1.2 |
| 5 | (H2 c) Ŵ^cl = Ŵ without essential algebraicity | correct | §1.2 (the second paragraph of the proof is not needed) |
| 6 | Variant: Ŵ^cl ⊆ Ŵ^var ⊆ Ŵ, equality under the stated hypothesis | correct | §1.3 |
| 7 | FALSE: "the variant gives the same closure" (CE⁺ at d = 1, G2 at d = 2) | correct (both refutations valid) | §1.3, §4 |
| 8 | (H3) Lin_F binom(A, d) ≅ ⊕ F^{P_d(Q̄)} ⊗ Lin_F Q̄ | correct | §1.4 |
| 9 | Theorem 4.1 | correct (the computation of [14a] tests (1) and (2) only, E2; the program of §4 tests (3) for every configuration at d = 2 and d = 3) | §2.1, §4 |
| 10 | Corollary 4.3 | correct | §2.1 |
| 11 | FALSE: (H9) as stated (Ord^c) | correct (the refutation rests on [12c], Theorem 5.3; see §4) | §2.2 |
| 12 | y and y' never in one orbit | correct | §2.1 |
| 13 | Ŵ^cl = Ŵ for all d and W ⟺ no essential algebraicity | correct (A1 gives the exact form at a fixed level) | §2.2 |
| 14 | (H4) in `paired` | correct | §2.2, §4 |
| 15 | Proposition 5.3 (EI_d ⟺ least closed supports, etc.) | correct | §2.3 |
| 16 | Proposition 5.4: EI_d gives W^eq = Ŵ^cl | correct | §2.3 |
| 17 | Theorem 5.6: no EI_d gives W = W^eq ≠ Ŵ^cl for some W | correct | §2.3 |
| 18 | Corollary 5.7 (2) (criterion) | correct | §2.3 |
| 19 | Corollary 5.7 (3) | correct | §2.3 |
| 20 | Corollary 5.8 (four structures, least supports for all lengths) | correct after repair (true and proved, but not new: [09] proves it directly; E3) | §2.4 |
| 21 | Lemma 6.1 | correct | §3.1 |
| 22 | Theorem 6.2 | correct (it holds with EI_d in place of EI at level d; E1) | §3.1 |
| 23 | Corollaries 6.3, 6.4 | correct | §3.1 |
| 24 | Lemma 7.1 (example structures) | correct | §3.2 |
| 25 | Proposition 7.2 | correct | §3.3, §4 |
| 26 | (H6) CE | correct | §3.3 |
| 27 | (H7) G2 | correct | §3.3, §4 |
| 28 | Ord_2 | correct | §3.3 |
| 29 | Proposition 7.4 (A_1[k]) | correct (Remark 6.6, which uses it, needs E4) | §3.4 |
| 30 | (H8) needs a change (Ord_2⁺) | correct | §3.5 |
| 31 | Problem 8.1 OPEN | correct | §3.5 |
| 32 | C-relation candidate OPEN | correct (as a conditional proposal) | §3.5 |
| 33 | Computations C1, C1', C2 | correct after repair (both commands reproduce the output; the description of C1 must change; E2) | §4 |

**Errors and repairs outside the table.**

- **E1 ([14a], Section 8.4 (2), wrong).** The text says: "Whether a Ramsey age, EI_d and a unary coding set suffice at level d is open. Under no algebraicity this is the open case of `conj:ramsey`." This is false. [12c], Theorem 5.3 (2), needs only a Ramsey age and a unary coding set, and it gives W = W^eq at every level. Proposition 5.4 of [14a] needs only EI_d, and it gives W^eq = Ŵ^cl at level d. So the three hypotheses give W = Ŵ^cl at level d. The reason that [14a] gives ("[12c], Theorem 5.3, uses (UC1) for all open subgroups") concerns the unary coding set, which is a separate hypothesis; (UC1) for a set 𝒞 of imaginaries does not imply EI (G2 has the unary coding set "rows and columns" and no EI). The case is also not the open case of `conj:ramsey` (`rmk:ramsey-main` (1)), which has no unary coding set among its hypotheses. The open question that [12c], Section 7, problem 3, and [12], row 67, state is different: it weakens the unary coding set to (UC1) "up to level d". *Repair:* replace item 2 of Section 8.4 by: "2. *One level at a time.* The proof of Theorem 6.2 uses EI only through Proposition 5.4, which needs only EI_d. So a Ramsey age, EI_d and a unary coding set give W = Ŵ^cl at level d. Under no algebraicity, a Ramsey age, least supports up to length d and a unary coding set (whose elements may be imaginaries) give W = Ŵ at level d (Propositions 5.3 (2), 5.4 and 2.5; or [11a], Proposition 1.8 (3)). Open: the same with a unary coding set only "up to level d" ([12c], Section 7, problem 3; [12], row 67), and the case of `conj:ramsey` with no unary coding set (`rmk:ramsey-main` (1)). By Corollary 5.7 (3), least supports up to length d are necessary." Also add after Theorem 6.2: "At a fixed level d, EI_d suffices in place of EI: the proof uses EI only through Proposition 5.4."
- **E2 ([14a], Example 4.6, Section 9 C1 and Section 0 row 33, wording).** The program `acl14a_h9_grid.rs` does not compute Ŵ^cl. Its space W' is the space {u − φ_*(u)} of Theorem 4.1 (1), cut out by the two conditions that the proof of Theorem 4.1 (3) extracts from Ŵ^cl. So the column "W = W'" tests Theorem 4.1 (1) and the program, and the column "W ≠ Ŵ" tests Theorem 4.1 (2). Nothing in C1 tests that Ŵ^cl has no further vectors, which is the content of Theorem 4.1 (3). *Repair:* in Example 4.6, replace "Section 9 confirms W = Ŵ^cl ≠ Ŵ" by "Section 9 confirms that W ∩ V_S is the space of Theorem 4.1 (1) and that W ≠ Ŵ"; in Section 9, replace "W' ∩ V_S from the explicit description of Theorem 4.1 (1) and (3)" by "W' ∩ V_S from the explicit description of Theorem 4.1 (1) (the two conditions of the proof of (3))", and the column title "W = W' (explicit Ŵ^cl)" by "W = W'"; in row 33, replace "W = Ŵ^cl in all" for the grid by "W equals the space of Theorem 4.1 (1) in all". The program of Section 4 of this check computes Ŵ^cl itself.
- **E3 ([14a], Corollary 5.8 and the sentence after it; Section 10, item 8).** [09], Section 0.2, rows 2, 6 and 7a, proves least supports for every length for the four structures, by twin pairs. [09-j], Section 0.1, confirms these rows ("proved and checked"). So `rmk:four-structures` (4) is already answered in this repository. Corollary 5.8 is a second, independent proof, and it is correct. *Repair:* replace "This answers the question of `rmk:four-structures` (4) ("We know no proof for lengths 2 and more"), with a proof that rests on Chapter 3 of the note." by "This gives a second proof of the answer to `rmk:four-structures` (4); the first proof is [09] = `proof/09-least-supports.md`, rows 2, 6, 7a of Section 0.2 (checked in `proof/09-check-judgement.md`). The new proof rests on Chapter 3 of the note." In Section 10, item 8, replace "which `rmk:four-structures` (4) leaves open" by "which `rmk:four-structures` (4) leaves open and [09] proves by another method".
- **E4 ([14a], Remark 6.6, justification).** The sentence "The Ramsey property cannot be dropped from Theorem 6.2: B[k] with B = A_1 has algebraicity and EI_2, and W ≠ Ŵ^cl for some W at d = 2" does not show this: Theorem 6.2 assumes EI for all lengths and a unary coding set, and Proposition 7.4 gives only EI_2. The claim is true: A_1 has least supports for every length ([09], Proposition 4.1). Then A_1[k] has EI (Lemma 7.1 (3)) and a unary coding set (Lemma 6.1, with the unary closure dcl(X) = π(X) × [k]). *Repair:* replace the sentence by: "The Ramsey property cannot be dropped from Theorem 6.2. The structure A_1 of `rmk:conj-false` has least supports for every length ([09], Proposition 4.1). So A_1[k] has EI (Lemma 7.1 (3)), a unary closure and hence a unary coding set (Lemma 6.1), and algebraicity; its age is not a Ramsey class, and W ≠ Ŵ^cl for some W at d = 2 (Proposition 7.4). Already A_1 itself (no algebraicity, so Ŵ^cl = Ŵ) shows this." The same remark applies to Section 10, item 6, where "EI_2" may be replaced by "EI".
- **A1 (addition to [14a], Section 8.4 (1) and Remark 4.4 (d)).** Let n be as in Corollary 4.3 (n = ∞ without essential algebraicity). *Claim:* for every d < n and every W ⊆ Lin_F binom(A, d), Ŵ^cl = Ŵ. *Proof.* For a ∈ binom(A, d), |a| = d < n, so dcl(a) = a ∪ K. The first paragraph of the proof of Proposition 2.5 uses the hypothesis only in the form "dcl(a) = a ∪ K for every a ∈ binom(A, d)", and every closed set contains K. So it applies, and it shows that the conditions of Ŵ^cl are conditions of Ŵ; Proposition 2.4 gives the other inclusion. ∎ With Corollary 4.3: *at level d, Ŵ^cl = Ŵ for every W if and only if d < n.* *Suggested text* for Section 8.4 (1): "1. *Levels below n.* For d < n, Ŵ^cl = Ŵ for every W: every a ∈ binom(A, d) has dcl(a) = a ∪ K, and the first paragraph of the proof of Proposition 2.5 applies. So, at level d, Ŵ^cl = Ŵ for every W if and only if d < n."
- **N1 (minor).** Section 10, item 4: "Q × F" should be "Q[k]". Example 3.2, last sentence: "Ŵ^cl is the local closure of the note for the module F^P ⊗ Lin_F Q̄, where we keep only the sub-tuples of closed tuples that are closed" is not a defined statement; it is right in the sense of Proposition 2.3 (the G-maps O → Q correspond to the closed subsets of dcl(a)), and it should say so or be removed.

---

## 1. Sections 1 to 3 of [14a]

### 1.1 Lemmas 1.4 and 1.5 (claims 1, 2)

**Lemma 1.4.** Correct. (1) A finite G_X-orbit is permuted by G_X with the order kept, so each element of G_X fixes it pointwise. (2) `lem:finitely-many-orbits` with k = 1 gives finitely many G_X-orbits on A, and each point of dcl(X) is one of them. (3) Direct.

**Lemma 1.5.** Correct. (1) G_a fixes p(a); conversely, b ⊆ dcl(a) makes g(a) ↦ g(b) well defined, and its values lie in the orbit of b. (2) If g(dcl(a)) = dcl(a), then g fixes dcl(a) pointwise, so g(a) = a. (3) I checked the iteration: p^k(a) = h^k(a) by induction, G_a ⊆ G_{p^k(a)}, so all h^k(a) are increasing d-tuples inside the finite set dcl(a); since h preserves <_lex, the sequence is strictly monotone if h(a) ≠ a. The last sentence follows.

### 1.2 Propositions 2.3, 2.4, 2.5 (claims 3, 4, 5)

**Proposition 2.3.** Correct. (1) If (a, b), (a, b') lie in one orbit, an element of G_a maps b to b', and G_a fixes b. The converse uses Lemma 1.5 (1). (2) is [11a], Lemma 1.7 (3), which I read; it holds for every bijective G-map between imaginary orbits. (3) The bijection from an orbit of arbitrary tuples onto the orbit of the increasing tuple of the distinct entries is in the proof of `lem:least-supports-coordinates` (I read it).

**Proposition 2.4.** Correct. The projection uses [11a], Example 1.5 (a): (O, ι) ↦ (O, a ↦ a ∘ ι) is injective, since a has distinct entries. pr(E^eq_{Q'}) = E_{Q'} holds since both sides are images of W under the same linear maps at a fixed b ([11a], Lemma 1.6 (2)).

**Proposition 2.5.** Correct. I checked that p(a) \ K = a ∘ ι with ι independent of a (G fixes K and keeps <), and that (O, ι) ↦ (O, a ↦ (a ∘ ι) ∪ K) is a bijection from I_d(Q) onto J^cl_d(Q̄) when Q is the orbit of B \ K. This already shows that the conditions of Ŵ^cl are among the conditions of Ŵ, so Ŵ ⊆ Ŵ^cl, and Proposition 2.4 gives equality. The second paragraph (orbits that meet K) shows Ŵ^cl ⊆ Ŵ once more; it is correct but not needed.

### 1.3 The variant (claims 6, 7)

**Proposition 2.8 (1), (2).** Correct: comparisons of index sets.

**Proposition 2.8 (3) (CE⁺, d = 1).** Correct. I recomputed: the closed orbits with conditions are {()}, the class points O_C and the closed pairs Q_M; the G-maps into O_C are id and μ : (r, s) ↦ [r]; so E^cl_{O_C} = 0 for W, and Ŵ^cl ⊆ W. In the variant, μ is missing (dcl(()) = ∅ and dcl((r, s)) = {[r], (r, s)}), E^var_{O_C} = 0, E^var_{Q_M} = F, E^var_{Q_0} = 0, so Ŵ^var = {v : v = 0 on class points, Σ_{members} v = 0} = Ŵ, and (r, s) − (r', s) ∈ Ŵ^var \ W for r ≠ r'. I also checked the homogeneity of CE⁺ (Lemma 7.1 (d)): the map κ on classes is well defined and injective because "same class" is "equal, E or M", and it keeps the order because the classes are convex.

**Proposition 2.8 (4) (G2, d = 2).** Correct. dcl(x, y) = {x, κ, κ', y}; κ is a G-map from O to the orbit of points that is not of the form a ↦ dcl(a ∘ ι). Ŵ^cl ⊆ W: the components (O'', dcl) force v = 0 outside O, and the component (O, κ) forces κ_*(v) = 0. For u ∈ Ŵ^var, the key fact is that every w ∈ W vanishes outside O; so all components that come from orbits O'' ≠ O vanish on E^var, and it is enough to compare the components that come from O. I checked (i) to (iii): E^var_{Q_0} = 0 and Σ u = 0; E^var_{Q_4} contains e_{(O, dcl)} via a' − a'' with κ(a') = κ(a''); E^var_{Q_1}, projected to the two components (O, a ↦ a_1), (O, a ↦ a_2), is F² (the vectors (0, 1) at z = y_1 and (1, 0) at z = x_1 of [14a]). Section 4 confirms W = Ŵ^cl ≠ Ŵ^var on finite test sets.

**Remark 2.9.** Correct (W = {0} in `paired`; Ŵ = {0}; the closure from closed sub-tuples contains (q, 0) − (q', 0)).

### 1.4 Proposition 3.1 (claim 8)

Correct. O ↦ (Q̄_O, ι_O) is a bijection onto the pairs (Q̄, ι) with ι ∈ P_d(Q̄), and each Lin_F O is identified with Lin_F Q̄_O by the bijective G-map of Lemma 1.5 (2). See N1 for the last sentence of Example 3.2.

## 2. Sections 4 and 5 of [14a]

### 2.1 Theorem 4.1, Lemma 4.2, Corollary 4.3 (claims 9, 10, 12)

**Theorem 4.1.** Correct. I checked each step. (1) y' ⊆ dcl(y) and y' ≠ y give a G-map φ with φ(y) = y' and y' ∉ O (Lemma 1.5). (2) The existence of g uses Lemma 5.5 (Neumann) for the finitely many cosets {h ∈ H : h(x) = t}, x ∈ Δ, t ∈ Y ∪ Y'; each H_x has infinite index since x ∉ acl(Y ∩ Y'). The facts (i) to (iv) follow from g(Y') = (Y ∩ Y') ∪ Γ ∪ g(Δ). The four cases for b cover all b: if b ⊆ Y and b ⊆ g(Y'), then b ⊆ Y ∩ g(Y') = Y ∩ Y' by (i), which is case 1. In each case I checked the components [y ∘ ι = b] and −[g(y') ∘ ι = b] against w_1 or w_2. (3) The components (O'', dcl) kill v outside O ∪ O'. The two pairs (O, ψ ∘ φ) and (O', ψ) of J_d(Q̄_{O'}) are distinct since O ≠ O', and for w = u − φ_*(u) their components at ψ(b') are φ_*(u)(b') and −φ_*(u)(b'). So v(b') = −φ_*(v|_O)(b'), and v ∈ W.

**Lemma 4.2.** Correct. The bound N = |dcl(U ∪ {z})| is constant on the infinite G_U-orbit Ω, and z ∉ ∪_j h_j(F_0) gives h_j^(-1)(z) ∈ Ω \ F_0.

**Corollary 4.3.** Correct. With |Y_0| = n and U = Y_0 \ {y_i}, x ∉ dcl(U) = U ∪ K. After padding, Y ∩ Y' = U ∪ Z, Y' \ Y = {x}, x ∉ dcl(U ∪ Z), |Y| = |Y'| = d.

**Claim 12.** Correct (Lemma 1.5 (3)).

### 2.2 Remark 4.4, Example 4.5 (claims 11, 13, 14)

**Claim 11.** Correct. Ord^c has algebraicity in the sense of `defn:no-algebraicity` (S = ∅, a = c), and the sketch of (H9) has no y_i, since the minimal Y is ∅. The claim "W = Ŵ for every d and W in Ord^c" rests on Proposition 7.2 (2), hence on Theorem 6.2 and [12c], Theorem 5.3 (checked in [12c-c]). Section 4 tests it independently.

**Claim 13.** Correct. A1 (Section 0) gives the exact form at a fixed level.

**Claim 14 (Example 4.5).** Correct. W = {v : v(q', 0) + v(q', 1) = 0} is the space {u − φ_*(u)}; Ŵ = {Σ v = 0}; Ŵ^cl = W by E^cl_{Q_P} = {(s, −s)}.

### 2.3 Propositions 5.3, 5.4, Theorem 5.6, Corollary 5.7 (claims 15 to 19)

**Proposition 5.3.** Correct. (1) A code can be replaced by its closure, and a least closed support Y satisfies Y = g(Y) for g ∈ G_C (sizes), hence g fixes Y pointwise. (3) The kernel of the G-map a ↦ Y (Lemma 1.5 (1)) is ~, by `rmk:supports` (1) and invariance. (4) Steps 1 and 2 of the proof of `lem:support` do not use least supports; I read them, and with K = H, S = ∅, T = D they give a class C with G_C = H.

**Proposition 5.4.** Correct. EI_d applies, since I is isomorphic to O/ker p with O of length d ([11a], Remark 1.3 (a)).

**Theorem 5.6.** Correct. I checked the five steps. Step 1: the lifted relation has G_{[a]} = G_e. Step 2: the components (O'', id) and (O, q) give W^eq ⊆ W. Step 3: 𝒜 is finite because the orbits of length m are orbits of increasing tuples (Setting 1.1), so p(a) is a subset of the finite set dcl(a); G_{[a]} ⊆ G_Y, and a missing code gives g ∈ G_Y \ G_{[a]}. Step 4: H = G_{[c]} is transitive on [c]; the nonempty sets H_p are left cosets of H ∩ G_{p(c)}; Neumann gives a coset of finite index; then H fixes the tuple p(c) (finite orbit, H keeps <_lex), so p is constant on the classes, a contradiction. Step 5: v|^eq_Q(b) = ξ_{a_1} − ξ_{a_2} ∈ E^eq_Q, and E^eq_Q is a subspace ([11a], Lemma 1.6 (2)).

**Lemma 5.5 (Neumann).** Correct. The induction on the number of distinct subgroups is standard; I checked the step that replaces the cosets of K by cosets of the other subgroups.

**Corollary 5.7.** Correct. Part (3) needs only level d in the hypothesis, by Theorem 5.6 with Step 1 (lifting from length m ≤ d to length d).

### 2.4 Corollary 5.8 (claim 20)

The proof is correct: `rmk:four-structures` (3) gives no algebraicity, `cor:four-structures` gives W = Ŵ for every d, and Corollary 5.7 (3) applies at each d. But the result is not new in this repository (E3).

## 3. Sections 6 to 8 of [14a]

### 3.1 Lemma 6.1, Theorem 6.2, Corollaries 6.3, 6.4 (claims 21 to 23)

**Lemma 6.1.** Correct. "Linked" is the relation "there is a bijective G-map", so it is an equivalence relation. (UC1) replaces each y by y* with G_{y*} = G_y. (UC2) is the unary closure. (UC3) uses Lemma 1.5 (3) for one orbit and the choice of one orbit per class for two orbits.

**Theorem 6.2.** Correct. [12c], Theorem 5.3 (2), is stated for A as in [11], Setting 2.1 (the setting of the note, with no hypothesis on algebraicity), with a Ramsey age and a unary coding set; [12c-c], Section 0, row 7, finds it correct and confirms that no algebraicity is not used. Remark 6.5 is an extra check for a set of points; I agree with it, including the derivation of (AD) from EI. The proof uses EI only through Proposition 5.4 at level d (E1).

**Corollaries 6.3, 6.4 and the remark after 6.4.** Correct. For the remark: S ∪ K is a least closed support if S is a least support and dcl(T) = T ∪ K.

### 3.2 Lemma 7.1 (claim 24)

Correct. I checked each structure.
- B[k]: σ(b, i) = (g(b), i) since σ keeps E and each P_i; a partial isomorphism induces ψ on π(X), which keeps the relations of B in both directions (choose the same representative for equal entries), and B is homogeneous. G ≅ Aut(B) as topological groups. The equivalence of the Ramsey properties uses both directions of [KPT], Theorem 4.8 (`kpt.txt`, lines 1109 to 1112), not only `thm:kpt` (which gives one direction); [14a] cites Theorem 4.8 itself, so this is correct.
- Ord^c, Q[k]: direct.
- CE, CE⁺: [KPT], Theorem 6.6 and the text before it (`kpt.txt`, lines 1324 to 1339) give the Fraïssé limit and extreme amenability; Theorem 6.5 is at line 1318.
- G2: G = Aut(Q, <)²; [KPT], Lemma 6.7 (iii) (`kpt.txt`, line 1358).
- Ord_2, Ord_2⁺: I checked the reconstruction of f from σ in Ord_2 (f(r) = smaller entry of σ({r, s}); "same smaller entry" and "the larger entry of x is the smaller entry of x''" are unions of orbits; f is injective because σ^(-1) also keeps these relations, and surjective because σ is onto).
- (3): Fact F of [12c] (proof of Proposition 6.2) is checked in [12c-c]. In Ord_2, a rational has no code: a non-empty finite set of 2-sets has stabiliser Aut(Q/Y) with |Y| ≥ 2.
- (4) (d): I checked the argument that an open H ⊆ Aut(Q, <)² is a product: H_1 is normal in P_1, so every f ∈ P_1 keeps E_1 setwise, hence pointwise.

### 3.3 Propositions 7.2 and 7.3 (claims 25 to 28)

Correct. In Proposition 7.2 (2), K = ∅ and n = 1 in the four structures, since G has no fixed point and some point defines another point. In Proposition 7.3, at d = 1 the only G-map from the orbit of points to itself is the identity (Lemma 1.5 (3)), so Ŵ^cl = Ŵ in G2 and Ord_2; E_{Q_1} = F and E_{Q_0} = 0 give Ŵ = {Σ v = 0}. In Ord_2, {r, s} is closed, since dcl({{r, s}}) = binom({r, s}, 2).

### 3.4 Proposition 7.4 (claim 29)

Correct. (1) The G-maps from ε(O) to closed orbits are a ↦ (a ∘ ι) × [k], and they match I_d(Q_Z); the components from orbits outside the image of ε vanish for ε_*(v) and for W'. (2) The orbits of length at most 2 of A_1[k] are in bijection (by G-maps) with orbits of length at most 2 of A_1, so EI_2 follows from Proposition 5.3 (2) for A_1. In fact A_1 has least supports for every length ([09], Proposition 4.1), so A_1[k] has EI; see E4.

### 3.5 Section 8 (claims 30 to 32)

**Claim 30.** Correct. Ord_2⁺ has a Ramsey age, EI, a non-unary closure ({r < s} ∈ dcl({r, s})) and the unary coding set Q; so Theorem 6.2 applies. "Needs a change" is a refinement: the class "Ramsey, EI, non-unary closure" still contains open cases (Problem 8.1), but a non-unary closure is not the obstacle by itself.

**Claim 31.** Correct. Under EI, Corollary 5.7 (2) turns "W = Ŵ^cl" into "W = W^eq". The criterion of [12c], Proposition 7.1, as [14a] restates it (a primitive orbit L and a moved imaginary e defined by two points of L that defines neither) is what the proof of [12c], Proposition 7.1, uses: G_x is maximal, so G_u ∈ {G_x, G}.

**Claim 32.** Correct as a conditional proposal. The existence of T with finitely many relations and EI is not checked in [14a], and it says so.

**Section 8.4 (2).** Wrong; see E1.

## 4. Computations

**Reruns (claim 33).** In `experiments/local-coefficients`:

`RAYON_NUM_THREADS=2 timeout 900 ./target/release/examples/acl14a_h9_grid 4` (58 s) gives exactly the table of [14a], C1: 224 instances, 0 incomplete, W = W' on 224, W ≠ Ŵ on 116, over F_2, F_3 and F_5, with the same first S.

`RAYON_NUM_THREADS=2 timeout 600 ./target/release/examples/check11a_paired_d1 3 4` (6 s) gives exactly the table of [14a], C2: 912, 2880 and 1056 instances, W = W^eq in all, W ≠ Ŵ in 45, 90, 180.

**Independent programs.** I wrote two programs, both new files in `experiments/local-coefficients/examples/`.

*(a) `check14a_closed.rs`.* It shares no code with the crate or with the programs of [14a] and [14b]: it has its own model of G2 (points are pairs of integers; two increasing tuples lie in one orbit if and only if they have the same pattern of row ranks and column ranks; G = Aut(Q, <)²) and its own linear algebra mod p. It computes Ŵ^cl ∩ V_S directly from Definition 2.1 of [14a]: the closed sets are ∅ and the rectangles R × C, the orbit of R × C is (|R|, |C|), and the G-maps from the orbit of a d-tuple a to closed orbits are a ↦ rows_a[ρ] × cols_a[γ] (Lemma 1.5 (1)); E^cl is spanned by the coefficients of the generators at all closed sets. It computes Ŵ^var ∩ V_S (only the keys whose rectangle is the closure of a sub-tuple) and Ŵ ∩ V_S (the local coefficients of the note) in the same way. W ∩ V_S comes from an explicit description of W. The test sets S are all subsets of a grid in normal form (every row and column used), one for each isomorphism type; the counts 1, 4, 24, 196, 2016 agree with [14a], Section 9. Tests:
- T1: Theorem 4.1 for *every* configuration (y, y') at d = 2 (10 configurations: y in one of the two orbits of pairs in different rows and columns, y' any other 2-subset of dcl(y)) and at d = 3 (650 configurations that satisfy the hypothesis; 88 more that do not, for information). W = {u − φ_*(u)} (Theorem 4.1 (1), which is elementary). The test checks W ∩ V_S = Ŵ^cl ∩ V_S (this is Theorem 4.1 (3), which C1 of [14a] does not test) and counts the S with W ≠ Ŵ.
- T2: Proposition 2.8 (4). W = {v vanishing outside O, κ_*(v) = 0}, spanned by the translates of (x, y) − (x, y_2) (y, y_2 in one column) and (x, y) − (x_2, y) (x, x_2 in one row). The test checks W = Ŵ^cl and counts Ŵ^var ≠ Ŵ^cl.
- T3: Proposition 7.3 (2). W = (row sums 0) at d = 1. The test checks Ŵ^cl = Ŵ and counts W ≠ Ŵ^cl.
In all tests it also checks W ⊆ Ŵ^cl ⊆ Ŵ^var ⊆ Ŵ.

Command: `timeout 3000 ./target/release/examples/check14a_closed 5 4 2 3 5 7` (d = 2 and d = 1 with at most 5 points, d = 3 with at most 4 points, over F_2, F_3, F_5, F_7). Running time 5 min 25 s. Output (the lines for F_2; the lines for F_3, F_5 and F_7 have the same counts in every column):

```text
| test | field | max |S| | sets | W = Ŵ^cl | W ≠ Ŵ^cl | W ⊄ Ŵ^cl | chain fails | W ≠ Ŵ | Ŵ^cl ≠ Ŵ^var | Ŵ^cl ≠ Ŵ |
| T3 rows d=1 | F_2 | 5 | 2241 | 5 | 2236 | 0 | 0 | 2236 | 0 | 0 |
| T2 kernel κ d=2 | F_2 | 5 | 2240 | 2240 | 0 | 0 | 0 | 1774 | 1774 | 1774 |
|   d=2 config y = [(0, 0), (1, 1)], y' = [(0, 0), (0, 1)] | F_2 | 5 | 2240 | 2240 | 0 | 0 | 0 | 1718 | 1718 | 1718 |
| T1 Thm 4.1 d=2 (10 configs; 10 with W ≠ Ŵ on some S) | F_2 | 5 | 22400 | 22400 | 0 | 0 | 0 | 18194 | 13744 | 18194 |
| T1 Thm 4.1 d=3 (650 configs; 650 with W ≠ Ŵ on some S) | F_2 | 4 | 143000 | 143000 | 0 | 0 | 0 | 6164 | 3540 | 6164 |
| (info) d=3, hypothesis of Thm 4.1 fails (88 configs) | F_2 | 4 | 19360 | 19360 | 0 | 0 | 0 | 0 | 0 | 0 |
```

Second command: `timeout 3600 ./target/release/examples/check14a_closed 6 1 2 3` (d = 1 and d = 2 with at most 6 points, 24976 isomorphism types with 6 points; d = 3 skipped; 3 min 37 s). Output for F_2 (F_3 has the same counts):

```text
| T3 rows d=1 | F_2 | 6 | 27217 | 6 | 27211 | 0 | 0 | 27211 | 0 | 0 |
| T2 kernel κ d=2 | F_2 | 6 | 27216 | 27216 | 0 | 0 | 0 | 25366 | 25366 | 25366 |
|   d=2 config y = [(0, 0), (1, 1)], y' = [(0, 0), (0, 1)] | F_2 | 6 | 27216 | 27216 | 0 | 0 | 0 | 24696 | 24696 | 24696 |
| T1 Thm 4.1 d=2 (10 configs; 10 with W ≠ Ŵ on some S) | F_2 | 6 | 272160 | 272160 | 0 | 0 | 0 | 251966 | 197568 | 251966 |
```

Conclusions. (1) Theorem 4.1 (3) holds on every test set, for every configuration at d = 2 (sets with at most 6 points) and d = 3 (at most 4 points), and Theorem 4.1 (2) (W ≠ Ŵ on some S) holds for every configuration. (2) For the configuration of Example 4.6, the program finds W ≠ Ŵ on 116 of the 224 sets with at most 4 points (separate run `check14a_closed 4 1 2`) and on 1718 of the 2240 sets with at most 5 points, over F_2, F_3, F_5 and F_7. These are the numbers of [14a], C1 and C1'; the F_5 line also completes the run that [14a] could not finish (for the column W ≠ Ŵ). (3) Proposition 2.8 (4): W = Ŵ^cl everywhere, and Ŵ^var ≠ Ŵ^cl on 1774 sets. (4) Proposition 7.3 (2): Ŵ^cl = Ŵ everywhere, and W ≠ Ŵ^cl on every S with at least two rows (the 5 sets with W = Ŵ^cl lie in one row). (5) No inclusion of Proposition 2.4 or 2.8 (1) fails.

*(b) `check14a_crate.rs`.* It uses the crate for the exact membership test (the criterion of Evans, `OmegaSpan::add_joint_types`, exact for Ramsey structures) and for the local side of the note. It adds a theory for Ord^c (relation 0 holds only at the least point) and its own closed local coefficients for `paired` (closed sets are unions of units {(q, 0), (q, 1)}; the orbit of a closed set is its number of units; the G-maps from the orbit of a are a ↦ (a set of units of a), with key (pattern, set of unit ranks)). It enumerates all generators with at most k points (up to a scalar) and all test sets with at most s points.

Commands and outputs (`RAYON_NUM_THREADS=2 timeout 3000 ./target/release/examples/check14a_crate ARGS`):

```text
ARGS = ord_c 1 3 4
| Ord^c | F_2 | 1 | (3, 4) | 48 | 0 | W = Ŵ: 48 | W ≠ Ŵ: 0 | W ⊄ Ŵ: 0 | W ≠ Ŵ: 0 | control (W ≠ local side without orbits): 7 |
| Ord^c | F_3 | 1 | (3, 4) | 112 | 0 | W = Ŵ: 112 | W ≠ Ŵ: 0 | W ⊄ Ŵ: 0 | W ≠ Ŵ: 0 | control (W ≠ local side without orbits): 30 |
ARGS = ord_c 2 4 6   (13 s)
| Ord^c | F_2 | 2 | (4, 6) | 920 | 0 | W = Ŵ: 920 | W ≠ Ŵ: 0 | W ⊄ Ŵ: 0 | W ≠ Ŵ: 0 | control (W ≠ local side without orbits): 167 |
| Ord^c | F_3 | 2 | (4, 6) | 6580 | 0 | W = Ŵ: 6580 | W ≠ Ŵ: 0 | W ⊄ Ŵ: 0 | W ≠ Ŵ: 0 | control (W ≠ local side without orbits): 1609 |
ARGS = ord_c 3 4 6   (2 s)
| Ord^c | F_2 | 3 | (4, 6) | 192 | 0 | W = Ŵ: 192 | W ≠ Ŵ: 0 | W ⊄ Ŵ: 0 | W ≠ Ŵ: 0 | control (W ≠ local side without orbits): 17 |
| Ord^c | F_3 | 3 | (4, 6) | 592 | 0 | W = Ŵ: 592 | W ≠ Ŵ: 0 | W ⊄ Ŵ: 0 | W ≠ Ŵ: 0 | control (W ≠ local side without orbits): 108 |
ARGS = paired 1 3 4   (7 s)
| Q x {0, 1} with pairs (negative control) | F_2 | 1 | (3, 4) | 912 | 0 | W = Ŵ^cl: 912 | W ≠ Ŵ^cl: 0 | W ⊄ Ŵ^cl: 0 | W ≠ Ŵ: 45 |
| Q x {0, 1} with pairs (negative control) | F_3 | 1 | (3, 4) | 2880 | 0 | W = Ŵ^cl: 2880 | W ≠ Ŵ^cl: 0 | W ⊄ Ŵ^cl: 0 | W ≠ Ŵ: 90 |
ARGS = paired 2 3 5   (3 min 28 s)
| Q x {0, 1} with pairs (negative control) | F_2 | 2 | (3, 5) | 6148 | 0 | W = Ŵ^cl: 6148 | W ≠ Ŵ^cl: 0 | W ⊄ Ŵ^cl: 0 | W ≠ Ŵ: 468 |
| Q x {0, 1} with pairs (negative control) | F_3 | 2 | (3, 5) | 14500 | 0 | W = Ŵ^cl: 14500 | W ≠ Ŵ^cl: 0 | W ⊄ Ŵ^cl: 0 | W ≠ Ŵ: 1192 |
ARGS = paired 2 4 4   (F_2 part only; I stopped the run during the F_3 part)
| Q x {0, 1} with pairs (negative control) | F_2 | 2 | (4, 4) | 57132 | 0 | W = Ŵ^cl: 57132 | W ≠ Ŵ^cl: 0 | W ⊄ Ŵ^cl: 0 | W ≠ Ŵ: 3800 |
```

Conclusions. (1) In Ord^c, W = Ŵ on every instance at d = 1, 2, 3; the negative control (the local side without orbits) is strictly larger than W on many instances, so the test can see a difference. This supports claim 11 (the refutation of (H9) as stated) and Proposition 7.2 (2), independently of [12c], Theorem 5.3. (2) In `paired`, my own Ŵ^cl agrees with W on every instance at d = 1 (the same counts as [14a], C2) and at d = 2 (77780 instances: generators with at most 3 points and test sets with at most 5 points, and generators with at most 4 points and test sets with at most 4 points over F_2), while W ≠ Ŵ on 5460 of the instances at d = 2. This supports Proposition 7.2 (3) at d = 2, which [14a] proves but does not compute.

