# 12c-check1. Referee check of `proof/12c-sorts-closures.md` (line-by-line lens)

**Status of this file.** Finished (first run).

**Checked report.** [12c] = `proof/12c-sorts-closures.md`. Other sources: [11] = `proof/11-imaginaries.md` (Sections 0 to 5, Definitions 2.1 to 2.6); [11a], [11b], [11c] and their checks; [12a], [12b] and their checks `proof/12a-sorts-coordinates-check1.md`, `proof/12b-sorts-group-check1.md`; the note `experiment.tex`: `defn:least-supports`, `rmk:supports`, `conv:parameters`, `defn:balanced`, `defn:switch`, `lem:switch`, `defn:duo-orbit`, `lem:duo-orbit-one-pair`, `lem:cogs`, `thm:kpt`, `lem:fixed-classes`, `lem:support`, `defn:twin-rule`, `lem:twin-rule-exists`, `lem:twin-rule-pairs`, `lem:twin-rule-cogs`, `lem:generic-slice-replacement`, `thm:ramsey-main`, `cor:ramsey-main`; [KPT] (scratchpad `dl/kpt/kpt.txt`, lines 1080 to 1114) and [EHN] (`dl/ehn/ehn.txt`, lines 320 to 330).

**Verdict marks.** *correct*: I found no error. *correct after repair*: the claim is true, and the proof is complete after the repair given here. *gap*: a step is missing and I could not close it. *wrong*: the claim is false. *not checked*.

**Method.** I read [12c] completely. My default assumption was that each claim marked PROVED or FALSE contains an error. I checked each proof step against the exact definitions, the order of the quantifiers, what each object depends on, each use of an earlier result against its exact hypotheses, and the degenerate cases (length 0, F_S(y) = c, empty sets of positions, fixed elements of 𝒞). I compared each new lemma with the lemma of Chapter 4 of the note that it replaces. I reran the four commands of [12c] Section 9, and I ran two new tests of a consequence of Proposition 6.2 with the existing program (Section 9). I wrote no new program and edited no other file.

---

## 0. Result

**No claim of [12c] marked PROVED or FALSE is wrong.** The main theorem is correct: a Ramsey age and a unary coding set give BLin^eq_F(I) = Cog^ex_F(I) on every relevant imaginary orbit with at least two elements, and W = W^eq at every level (Theorems 5.2 and 5.3). The examples are correct: least supports with no algebraicity give the unary coding set A (Proposition 6.1), unary coding sets pass to blow-ups (Proposition 6.2), and so W = W^eq holds at every level for (Q², E, <_lex) and for every N_k (Corollary 6.3). The limit is correct: the C-relation and its blow-ups have no unary coding set (Proposition 7.1), so the FALSE claim is correctly refuted. The four computations of Section 9 are reproduced, and two new computations agree with a consequence of Proposition 6.2, for N_3 at d = 2 and for (Q², E, <_lex) at d = 3.

I found no error in a proof. I found one inaccurate sentence in the structured summary (W1), one inaccurate description of `lem:support` (W2), one missing line in Proposition 1.2 (2) (W3), and five presentation points (N1 to N5). None of them changes a status.

| # | claim (structured summary of [12c]) | verdict | where in this file |
|---|---|---|---|
| 1 | Reduction: M homogeneous in the canonical language, invariant order, Ramsey age; acl = dcl, finite closures; closed under point-imaginaries; Problem 5.2 = BLin^eq = Cog^ex on the orbits of points of M; (D2) = unary closure | correct (one missing line, W3) | §1 |
| 2 | A natural finite language need not make M homogeneous; M has algebraicity; least supports for inclusion fail in M | correct (conditional on a sort that is a proper quotient; N1) | §1 |
| 3 | Lemma 2.7: under (UC1), G_{S∪T} ⊆ K ⊆ G_S and K moves every element of co(S ∪ T) \ co(S) give K = G_S | correct (wording W2 on the comparison with `lem:support`) | §2 |
| 4 | Closed sets, maximal positions, BLin_S; sequential switches, duo orbits, cogs (balanced); BLin^eq(I) embeds in BLin_∅(Q_I); closed cogs are intrinsically extractable | correct | §2, §3 |
| 5 | Twin rules with closures exist; slices; transfer at non-maximal positions; twin-rule cogs at maximal positions; moving one atom | correct | §4 |
| 6 | Theorem 5.2: BLin_S(Q) = Cog_S(Q) for every finite S ⊆ 𝒞, every S-orbit of closed sets, every field | correct | §5 |
| 7 | Theorem 5.3: BLin^eq_F(I) = Cog^ex_F(I), W = W^eq at every level, Problem 5.2; no algebraicity not needed | correct (wording N2 on "of any level") | §5 |
| 8 | Under no algebraicity: least supports ⟺ 𝒞 = A is a unary coding set; Theorem 5.3 with [11a] Prop. 1.8 (3) gives `cor:ramsey-main` again | correct after repair (W1): correct as stated in [12c]; the summary wording "no algebraicity plus least supports is equivalent to 𝒞 = A being a unary coding set" is false without the words "under no algebraicity" | §6.1 |
| 9 | Proposition 6.2: unary coding sets pass to blow-ups, 𝒞 = 𝒞_B ∪ A | correct | §6.2 |
| 10 | Corollary 6.3: iterated blow-ups; (Q², E, <_lex) at every d, N_k at every d; first two items of row 77 of [11] settled | correct | §6.3 |
| 11 | Proposition 7.1: the C-relation and its blow-ups (A_C)_d[Q] have no unary coding set | correct | §7 |
| 12 | FALSE: "every Ramsey structure with acl = dcl has a unary coding set" | correct (refutation valid) | §7 |
| 13 | OPEN: Problem 5.2 without a unary coding set; first open case C_3[Q] | agreed (C_2[Q] is treated by [12a] and [12b], each checked once) | §7 |
| 14 | COMPUTED: N_3 at d = 2 (36 288 instances), CE at d = 3 over F_3 (48 instances) | reproduced (all four commands) | §9 |

**Global check.** The proof of Theorem 5.2 uses the Ramsey property at three identified places: (AD) in Lemma 2.3 (5), extreme amenability of open subgroups in Lemma 4.2 and in Lemma 5.1. Each known counterexample fails a hypothesis that the proof uses (§8). The theorem says nothing about the C-relation at d ≥ 2, where the obstruction of [11] Section 4.5 lives, since that structure has no unary coding set. I found no case where the theorem proves too much.

---

## 1. Section 1 of [12c]: the structure M of point-imaginaries

**Setting 1.1.** Correct. Two points need a reference, and both have one. (a) Every open subgroup of G is extremely amenable: the proof of `thm:kpt` cites [BPT] Lemma 13 for exactly this statement ("an open subgroup of an extremely amenable group is extremely amenable"). The open subgroups G_Y (Y a finite set of imaginaries) are therefore extremely amenable, not only the groups Aut(A/X) for finite sets X of points. (b) (AD) in [11a] Lemma 2.3 is stated for every finite set Y of imaginaries and every imaginary x; this is the form that [12c] uses.

**Proposition 1.2.**
- (1) Correct. The step "σ|_A ∈ Aut(A)" uses that σ and σ^(-1) preserve every G-orbit on A^n, and the relations of A are unions of such orbits. The step "τ fixes x = [a]" uses the G-orbit R of the pairs (b, [b]), which is a relation of M_G; (a, y) ∈ R forces y = [a]. Both are right.
- (2) Correct after one added line (**W3**). The invariant order exists since G is extremely amenable and acts continuously on the compact space of linear orders of the countable set M (stabilisers of elements of M are open). Homogeneity of (M_G, ≺) is right: a partial isomorphism respects the relation of the G-orbit of the tuple, so it maps the tuple to a tuple of the same G-orbit. For the cited part, [KPT] Theorem 4.7, (i) ⇒ (ii), needs G to be a closed and extremely amenable subgroup of Sym(M). Closedness follows from (1). Extreme amenability holds for the topology of Sym(M), because this topology on G is the topology of Aut(A): A ⊆ M gives one inclusion of the families of basic open sets, and the openness of the stabilisers of elements of M in Aut(A) gives the other. [12c] does not say this. *Repair:* add this sentence. I read [KPT] lines 1088 to 1114: the proof of (i) ⇒ (ii) is as [12c] describes; the signature of the induced structure may be infinite there.
- (3) Correct. A finite set Z of point-imaginaries is defined by a finite set D of points (one representative for each element), and the elements of cl(Z) are fixed points of G_D in finitely many G-orbits, each with finitely many G_D-orbits.
- (4) Correct: ~' (the preimage of ≈ on O) is a G-invariant equivalence relation, and [b]_~ ↦ [b]_{~'} induces the bijective G-map.
- (5) Correct. Definitions 2.4 and 2.5 of [11] depend only on the G-set X, its invariant equivalence relations, F[G] and "defines". By (4), every relevant imaginary of M for d = 1 is interdefinable with an element of M, and "P(y) = 0" and "y defines e" are invariant under bijective G-maps.

**Remark 1.3.**
- (a), (b) Correct, under the stated condition that some sort with at least two elements is a proper quotient O/~ (**N1**: the summary says "M has algebraicity" without this condition; without it, M still has algebraicity, trivially, through the fixed element ⋆, but (b) can fail).
- (c) Correct. For A = (Q², E, <_lex), a point a and a class C ∌ a satisfy the same atomic formulas of the given language whether [a] lies before or after C in the order of the classes, but the two pairs lie in different G-orbits.
- (d) Correct: (D2) at x is the statement cl(Z) ∋ x ⟹ some cl({z}) ∋ x, which is the unary closure of [EHN] (I read lines 327 to 329) at x, for x not fixed by G.

---

## 2. Section 2 of [12c]: unary coding sets and closed sets

**Definition 2.2 and the comments after it.** The definition is consistent. The claim that (UC3) can be arranged is right: if two distinct elements x, y ∈ 𝒞 define each other, then G_x = G_y, so x ↦ y extends to a bijective G-map between their orbits; deleting one orbit keeps (UC1) (replace an element by its partner) and (UC2) (a condition on subsets of a smaller set). Two distinct elements of one orbit cannot define each other under (AD) ([11a] Lemma 2.5, checked).

**Lemma 2.3.** Correct, all six parts.
- (1) uses that 𝒞 has finitely many G-orbits, and that every imaginary is defined by a finite set of points.
- (2) "⊆" is exactly (UC2): an element defined by Z is in co(∅) or in some co(z).
- (3) Antisymmetry is (UC3). co(∅) is the set of the elements that G fixes, by the definition of "defines".
- (4) By (UC1), G_e = G_Y with Y finite; Y ⊆ co(e), so G_{co(e)} ⊆ G_Y = G_e ⊆ G_{co(e)}.
- (5) co(S ∪ Z) = co(S) ∪ ⋃ co(z) misses x, so S ∪ Z does not define x, and (AD) gives an infinite orbit. The quantifiers are right: the conclusion is for the fixed finite sets S, Z.
- (6) 𝒞 is countable (each orbit is a quotient of a countable orbit of tuples), and the argument of Proposition 1.2 (2) applies.

**Definition 2.4.** Correct. In (4), c \ {c_j} is closed over S: for x ∈ c \ {c_j}, co(x) ⊆ co(S) ∪ c, and c_j ∉ co(x), since c_j ≤ x with x ≠ c_j contradicts the maximality of c_j. Positions are well defined, since G_S preserves ◁. In (5), for 𝒞 = A with no algebraicity, BLin_S(Q) is `defn:balanced` (3): there the maps ι ∈ Inj(m − 1, m) are the maps δ_j, and (p_j)_* v = v_{δ_j}.

**Example 2.5.** Correct (**N3**: in (b), "a' < b" and "a < b'" should read "a' ◁ b" and "a ◁ b'"; ◁ agrees with < or with > on the points of one class, and the position of the class C in ◁ is the same for all points of C, since G_C is transitive on C).

**Lemma 2.6.** Correct. Injectivity of ĉ: g fixes ĉ(e) setwise, hence pointwise (◁), and fixes co(∅); so g ∈ G_{co(e)} = G_e. The non-injectivity of p_j ∘ ĉ uses Lemma 2.3 (5) with S = ∅ and Z = c \ {x}; no element of c \ {x} is ≥ x since x is maximal, and x ∉ co(∅) since c is closed over ∅. The element g ∈ G_{c \ {x}} with g(x) ≠ x gives g(c) ≠ c and p_j(g(c)) = p_j(c), because g(c)_j = g(c_j) = g(x). The class sums of the kernel of p_j ∘ ĉ are the values of (p_j)_* ĉ_*(u). The remark after the lemma (the converse inclusion follows from Theorem 5.3) is right: the chain of inclusions in the proof of Theorem 5.3 (1) becomes a chain of equalities.

**Lemma 2.7.** Correct. K is open; by (UC1), K = G_Y with Y finite; G_{S∪T} ⊆ G_Y gives Y ⊆ co(S ∪ T); K fixes Y pointwise, so the hypothesis gives Y ∩ (co(S ∪ T) \ co(S)) = ∅; hence G_S ⊆ G_Y = K.

**W2 (the comparison with `lem:support`).** [12c] writes: "There, A has least supports and no algebraicity; ... so Lemma 2.7 contains `lem:support`." In the note, `lem:support` assumes only least supports; no algebraicity is a hypothesis of Chapter 4, not of the lemma. The containment is right when A has no algebraicity (then co(S ∪ T) \ co(S) = T, and (UC1) for 𝒞 = A follows from least supports alone, by the first half of the proof of Proposition 6.1). With algebraicity, co(S ∪ T) \ co(S) can be larger than T, and Lemma 2.7 then asks for more movers than `lem:support`; `lem:support` avoids this because the least support lies in S ∪ T. *Repair:* say "In the setting of Chapter 4 (least supports and no algebraicity), ...". I also confirmed the main point of the comparison: under least supports, the group K of `lem:support` is G_Y for its least support Y (as in Proposition 6.1), so the condition "h fixes the other atoms" is not needed there either.

---

## 3. Section 3 of [12c]: switches and cogs for closed sets

**Definition 3.1 and Lemma 3.2.** Correct. I checked each part.
- (1) No element of S is ≥ c_{j_l}, since c_{j_l} ∉ co(S).
- (2) First part: c_i ≥ c_{j_l} with i ≠ j_l contradicts the maximality of c_{j_l} (with (UC3)). Second part: b_{j_k} ∈ π_k(Z_{k−1}) ⊆ Z_k ⊆ Z_{l−1}; if b_{j_k} ≥ c_{j_l}, then c_{j_k} ≥ π_k^(-1)(c_{j_l}) = c_{j_l} (π_k fixes c_{j_l} by the first part), which is false.
- (3) Induction along l_1 < ⋯ < l_s with (2). The entry b_j sits at position j, since π_(K) ∈ G_S preserves ◁.
- (4) b_{j_l} ∉ Z_{l−1} ⊇ D ∪ {b_{j_k} : k < l}; for j ∈ K \ K', the set (c|b)_K contains b_j and (c|b)_{K'} does not.
- (5) Conjugation by σ ∈ G_S maps Z_l to σ(Z_l) and preserves ≤ and the positions.

The comparison with `defn:switch` is accurate. The note's (sw3) asks π_j to fix every b_k, k ≠ j (also later ones); [12c] asks π_l to fix Z_{l−1}, which contains the images of D under the earlier moves, and nothing about later moves. The two notions of switch differ, so the two notions of cog may differ; [12c] says so (after Proposition 6.1) and never uses the note's cogs.

**Definition 3.3 and Lemma 3.4.** Correct. In a duo orbit, c and c' agree outside M(Q): an element σ ∈ G_S with σ(c, c⁺) = (c, c') fixes c pointwise (◁), and c⁺ agrees with c outside M(Q). Part (2) then gives σ((c|c⁺)_K) = (c|c')_K. Part (4): the mixed sets for K and K ∪ {j} differ only at position j, so they have the same image under p_j. Part (1) is `lem:duo-orbit-one-pair` with Lemma 3.2 (5).

**Lemma 3.5.** Correct. This is the key extraction step, so I checked it in detail.
- D = c ∪ ⋃_{y ∈ Y} co(y) is finite and contains S ∪ c (S = ∅); the duo orbit gives a switch over D.
- P = (1 − π_r) ∘ ⋯ ∘ (1 − π_1) expands to Σ_K (−1)^{|K|} π_(K), with the order of composition of Definition 3.1. P(c) = cog(c, c⁺) by Lemma 3.2 (3), and P(e) = ĉ^(-1)_*(P(c)), since ĉ is a bijective G-map.
- If y does not define e, some maximal c_{j_l} is not in co(y): co(y) is closed downwards in 𝒞, and c ⊆ co(y) would give G_y ⊆ G_c = G_{co(e)} = G_e.
- For K ∌ j_l: π_(K_<)(co(y)) ⊆ Z_{l−1} (each π_k with k < l maps Z_{k−1} into Z_k); its elements are not ≥ c_{j_l}, because π_(K_<) fixes c_{j_l} (Lemma 3.2 (2)) and c_{j_l} ∉ co(y); so π_l fixes co(y') pointwise by (sw1), and fixes y' by Lemma 2.3 (4). Hence π_(K ∪ {j_l})(y) = π_(K)(y), and P(y) = 0.
- g(P(e)) = ĉ^(-1)_*(cog(c, c')) by Lemma 3.4 (3).

The set Y may be any finite set of imaginaries, which is more than [11] Definition 2.5 asks (relevant imaginaries only). The sequential form of (sw1) is used exactly in the third bullet.

---

## 4. Section 4 of [12c]: twin rules with closures

**Definition 4.1.** Consistent with `defn:twin-rule`; for 𝒞 = A with no algebraicity, "fix the x ∈ D with x ≱ z" is "fix D \ {z}". Every π of (t2) fixes S, since no element of S is ≥ z.

**Lemma 4.2.** Correct. I compared it with the proof of `lem:twin-rule-exists`, step by step.
- Ω_D is finite (G_D has finitely many orbits on the G-orbit of z) and not empty (G(z) is infinite by Lemma 2.3 (5) with S = Z = ∅, since z ∉ co(∅)).
- Finite intersection property: with Z* = {x ∈ D* : x ≱ z}, Lemma 2.3 (5) (S = ∅, Z = Z*) gives π* ∈ G_{Z*} with π*(z) ∉ D*. For z' = ρ(z*) with ρ ∈ G_{D_k}, the element ρπ* maps z to z' and fixes every x ∈ D_k with x ≱ z, since such x lies in Z* ∩ D_k. (t3) holds since G_{D_l} ⊆ G_{D_k} for D_k ⊆ D_l.
- The action of Γ = G_{S∪{z}} preserves Y_0, since σ preserves ≤ and fixes z; continuity is as in Step 3 of `lem:twin-rule-exists`; Γ is open, hence extremely amenable (Setting 1.1); a fixed point gives (t4) (replace D by σ(D) in σ·τ = τ).

**Definition 4.3 and Lemma 4.4.** Correct.
- (1) F_S(y) ⊆ c for every c ∈ Q with c_i = y, since c is closed. t = c \ co(S ∪ {y}), and t is closed over S ∪ {y}, since co(S ∪ {y} ∪ t) = co(S ∪ c) = co(S) ∪ c = co(S ∪ {y}) ∪ t. An element of G_S that maps c to c' with c'_i = y fixes y. The length drops by |F_S(y)| ≥ 1.
- (2) If x ∈ t and x < z ∈ F_S(y), then x ∈ co(y) \ co(S) = F_S(y), which is false; so the elements of c above an element of t lie in t. A maximal element of c in F_S(y) is y.
- (3) This is the step that [12c] flags as weakest; it is right. If a, c ∈ Q and p_{k'}(a) = p_{k'}(c) = b, then a and c agree at every position other than k', because in both sets exactly k' − 1 elements of b lie before the removed element (positions are defined by ◁ inside Q). So a_i = y. Neither a_{k'} nor c_{k'} is in F_S(y), since a maximal element in F_S(y) equals y and i ≠ k'. So I_y maps the p_k-fibre of t_0 bijectively onto the p_{k'}-fibre of c, and the fibre sums agree. This works both for i ∈ M(Q) and for i ∉ M(Q).

**Lemma 4.5.** Correct. With i ∉ M(Q), the maximal positions of Θ and of Q correspond, and the maximal elements of a and of I_y(a) are the same. A switch of a over D (over S ∪ {y}) satisfies the same conditions (sw1), (sw2) as a switch of I_y(a) over D (over S), with the same sets Z_l. Its moves lie in G_{S∪{y}}, so they fix F_S(y) ⊆ co(S ∪ {y}), and the final set is I_y(a⁺). The element g ∈ G_{S∪{y}} that maps (a, a⁺) to (a, a') fixes F_S(y). Lemma 3.4 (1) then gives the duo orbit, and the mixed sets correspond.

**Lemma 4.6.** Correct. This replaces `lem:twin-rule-cogs`; the change (the move of y comes last) is legitimate and simplifies the note's correction by the maps κ_j.
- (a) The π of (t2) fixes S, a' and F_S(y) \ {y} (none of them is ≥ y), so b̂ = π(I_y(a')) ∈ Q, with y' at position i.
- (b) The tuple (π''_1, …, π''_r, ρ) is a switch of â over D. For l ≤ r, the sets Z_l and the conditions are those of the switch of a, since â_{j_l} = a_{k_l}. For ρ, (sw1) is relative to Z_r = Z''_r and holds by the choice of ρ through (t2); (sw2) holds since τ(Z''_r) misses Z''_r; and τ(Z''_r) is defined since S ∪ {y} ⊆ D ⊆ Z''_r. The final set is I_{y''}(a''), since a'' and F_S(y) \ {y} lie in Z''_r and are not ≥ y (a'' ∈ Θ, so I_y(a'') ∈ Q has y maximal).
- (c) D_3 = S ∪ {y} ∪ a ∪ a' lies in g(Z''_r) (as Z''_r ⊇ D ∪ a'') and in D_0. (t4), (t3), (t1) give κ ∈ G_{D_3} with κ(g(y'')) = y'. Then κg ∈ G_S fixes â (it fixes S ∪ {y}, hence co(S ∪ {y}) ⊇ F_S(y), and it fixes a) and maps I_{y''}(a'') to b̂.
- Formula: π_(K)(â) = I_y((a|a'')_{K'}) for i ∉ K and I_{y''}((a|a'')_{K'}) for i ∈ K; applying κg gives the formula. The sign is right, since |K| = |K'| + 1 when i ∈ K.
- Degenerate case Θ = {∅}: the empty switch (r = 0) and the convention of Definition 3.3 for m = 0 give `lem:twin-rule-pairs`, as [12c] says.

**Lemma 4.7.** Correct.
- h ∈ G_S, and h(y) ≠ y since τ(D_0) ∩ D_0 = ∅ and y ∈ D_0.
- A set c of the support with y ∉ c has no element ≥ y (co(x) ⊆ co(S) ∪ c for x ∈ c, and y ∉ co(S)), so h fixes c. This is the place where the closedness of the sets in the support matters.
- For i ∈ J ∩ M(Q): h(I^i_y(t)) = I^i_{y'}(t) for t in the support of w_i, so h(I^i_y(w_i)) = I^i_{y'}(w_i) by linearity of I_{y'} on formal combinations of finite sets; Lemma 4.6 applies to every pair (a^{i,r}, a'^{i,r}) with the same D_0 and the same y'.
- For i ∈ J \ M(Q): h may move elements above y, but I^i_y(w_i) is already in Cog_S(Q) by Lemma 4.5, and Cog_S(Q) is G_S-invariant.

---

## 5. Section 5 of [12c]: the main theorem

**Lemma 5.1.** Correct. The proof of `lem:fixed-classes` uses only an extremely amenable group Γ that acts transitively on Q and the continuity of Step 3. For Γ = G_S (S a finite set of imaginaries), G_S is open, hence extremely amenable; for π' ∈ πG_E, with E the set of the entries of the tuples in the support of π^(-1)(u), we have π'^(-1)(u) = π^(-1)(u), and πG_E is open.

**Theorem 5.2.** Correct. The induction hypothesis is the claim for all finite S' ⊆ 𝒞 and all smaller lengths, which is what Lemma 4.7 needs for S ∪ {y}. Step 3 is right: co(S ∪ T) = co(S) ∪ ⋃_{t ∈ T} co(t) by Lemma 2.3 (2), and co(t) ⊆ co(S) ∪ c for t ∈ c in the support of v, since c is closed; T ∩ co(S) = ∅. Step 4: M(Q) ≠ ∅ for m ≥ 1, so the coefficient sum factors through some p_j and vanishes. Degenerate case v = 0 (T = ∅) is trivial.

I compared the proof with `thm:ramsey-main`. The three steps are the same. The differences are exactly those that [12c] lists: the movers need not fix the other atoms (Lemma 2.7 needs only that each element of co(S ∪ T) \ co(S) is moved), the move of an atom may move the atoms above it (Lemma 4.7), and the switches are sequential.

**Theorem 5.3.** Correct.
- (1) The chain ĉ_*(BLin^eq_F(I)) ⊆ BLin_∅(Q_I) = Cog_∅(Q_I) ⊆ ĉ_*(Cog^ex_F(I)) is right, and [11c] Lemma 3.2 (2) gives the other inclusion. (**N2**: Cog^ex_F(I) is defined in [11c] Definition 3.1 relative to the set 𝔖_d of relevant imaginaries at level d. Lemma 3.5 kills every finite set of imaginaries, so the vectors are extractable at every level at which I is relevant, and every imaginary orbit is relevant at some level, since an orbit of tuples is G-isomorphic to the orbit of the increasing enumeration of its sets of entries. *Suggested wording:* "for every d and every relevant imaginary orbit I at level d with at least two elements".)
- (2) A Ramsey age gives (D1) ([11a] Lemmas 2.3 and 2.5); (1) gives the hypothesis of [11c] Corollary 3.6, whose exact hypotheses are (D1) and BLin^eq_F(I) = Cog^ex_F(I) for every relevant I ⊆ 𝔖_d with at least two elements. The chain does not use the hypothesis of no algebraicity.
- (3) The sorts are the relevant imaginary orbits for d = 1.

**Remark 5.4.** Correct, except one detail (**N4**): sequential switches are used also in Lemma 4.6 (b), where (sw1) for ρ is relative to Z''_r and no condition on later moves is needed. With the switches of the note one would need the correction by the maps κ_j of `lem:twin-rule-cogs` (b). The sentence "needed only in Lemma 3.5" is an unproved side remark, not a claim of the table.

---

## 6. Section 6 of [12c]: examples

### 6.1 Proposition 6.1 and the remark after it

Correct. (UC1): Steps 1 and 2 of the proof of `lem:support` use only that H contains G_D; the least support Y of the class C satisfies G_Y ⊆ H, and π ∈ H gives Y ⊆ π(Y) by `rmk:supports` (3), hence π(Y) = Y and π fixes Y pointwise (<). (UC2), (UC3): no algebraicity. The identification of the S-orbits of closed sets and of BLin_S is §2 above.

The converse is right as [12c] states it, under no algebraicity: if C has stabiliser G_Y with Y ⊆ A finite, then a finite T ⊆ A supports C if and only if G_T ⊆ G_Y, if and only if Y ⊆ T. The deduction of `cor:ramsey-main` from Theorem 5.3 (2) and [11a] Proposition 1.8 (3) (checked) is right; it gives an independent proof of `cor:ramsey-main`, which uses from Chapter 4 only `lem:fixed-classes`, the method of `lem:twin-rule-exists`, and Steps 1 and 2 of `lem:support`.

**W1 (summary wording).** The structured summary says: "No algebraicity plus least supports is equivalent to 𝒞 = A being a unary coding set." The direction "⟸" is false. *Counterexample:* A = (Q ∪ {∗}, <, P), where ∗ is the least element and P = {∗}. It is homogeneous (P forces ∗ ↦ ∗), Aut(A) = Aut(Q, <) fixes ∗, so A has algebraicity. 𝒞 = A is a unary coding set: every open subgroup is Aut(Q/Y) with Y ⊆ Q finite (least supports of Ord), (UC2) holds since G fixes ∗, and (UC3) holds. [12c] itself states the equivalence correctly ("if A has no algebraicity and 𝒞 = A satisfies (UC1), then A has least supports"; Section 0, item 3; Remark 7.3). *Repair:* "Under no algebraicity, least supports are equivalent to 𝒞 = A being a unary coding set."

### 6.2 Proposition 6.2 (blow-ups)

Correct. [12c] flags step 2 of the proof of (UC1) as weak; it is right. I checked every step against [11a] Proposition 5.2 (2) (checked), which gives the form π(x, r) = (ρ(π)(x), φ_x(r)), N as the full product of the groups Aut(Q, <), and σ with ρσ = id.
- (6.1): I recomputed π n^(x,α) π^(-1) = n^(ρ(π)(x), φ_x α φ_x^(-1)).
- Fact F: Proposition 6.1 for Ord ([BKL14] Cor. 9.5, cited in `eg:ramsey-main`) gives Aut(Q/E') with E' finite, and no algebraicity gives E' ⊆ E.
- Step 1: σ(Aut(B)_E) ⊆ G_D, so H_0 = ρ(H) contains Aut(B)_E and is open.
- Step 2: H_x is normal in p_x(H ∩ N), by (6.1) with ρ(m) = 1. D''_x ⊆ D'_x from H_x ⊆ p_x(H ∩ N). Every β ∈ Aut(Q/D''_x) normalises Aut(Q/D'_x), so β(D'_x) = D'_x and β fixes D'_x pointwise; since Aut(Q/D''_x) fixes only D''_x, D'_x ⊆ D''_x. The description of H ∩ N: "⊇" since n is a product of the finitely many n^(x, n_x), x ∈ C, and an element of N that is trivial on the fibres in C (which fixes D, so lies in H); "⊆" since n_x ∈ p_x(H ∩ N) = H_x.
- Step 3: x is a d-set of B, an imaginary of B; not fixed by H_0 = Aut(B)_{Y_B} means Y_B does not define x, and (AD) for B (B has a Ramsey age) gives an infinite orbit. The conjugate h^(-1) n^(x',γ) h is n^(x, ψγψ^(-1)) with ψ the fibre map of h^(-1) at x'.
- Step 4: both inclusions are right; m = h^(-1)g lies in N ∩ G_Y because h ∈ H ⊆ G_Y.
- (UC2): for x ∈ A, an element n^(b,γ) moves x and fixes Z; for x ∈ 𝒞_B, ρ(G_Z) = Aut(B)_{Z_B} (the inclusion "⊇" through σ uses Aut(B)_b = Aut(B)_{co_B(b)}, Lemma 2.3 (4) for B), and (UC2) for B finishes.
- (UC3): right.

### 6.3 Corollary 6.3 and Remark 6.4

Correct. The induction is right: [11a] Proposition 5.2 (1), (3) and Definition 5.1 keep Setting 2.1, no algebraicity and the Ramsey property, and Proposition 6.2 keeps a unary coding set. The identification of N_k with (N_{k−1})_1[Q] is right: by [11b] Proposition 4.9, E_i means "agree in the first k + 1 − i coordinates", E_1 is the finest, N_k/E_1 is N_{k−1}, and the automorphisms of both structures are the maps (x, r) ↦ (h(x), φ_x(r)) with h ∈ Aut(N_{k−1}) and φ_x ∈ Aut(Q, <) ([11a] Proposition 5.2 (2)). All notions in Theorem 5.3 depend only on the permutation group (the Ramsey property enters only through extreme amenability and (AD), which are properties of the group). Row 77 of [11] lists exactly (Q², E, <_lex) at d = 3 and two nested relations at d = 2 as open, so the claim "new" is right. The statement "Problem 5.2 itself was known for blow-ups of structures with least supports" is right modulo Chapter 4 (checked by four referees) and the claim of [11] Remark 3.8 (unchecked).

---

## 7. Section 7 of [12c]: limits

**Proposition 7.1.** Correct. I checked the facts used: [11b] (F3) (cones are infinite), (F6) (transitive on increasing pairs, hence primitive on L), and [11b] Lemma 4.6 for m = 2, S = ∅ (the Ξ-class of (x, y) is L_n × R_n with disjoint cones and all such pairs in Q); all checked in [11b-c] §3.4.
- (ii): x' ∈ L_n \ {x} exists, (x', y) ∈ e, and an element g with g(x, y) = (x', y) lies in G_e and moves x.
- (iii): (a, b) and (b, c) in one class would give b ∈ L ∩ R = ∅.
- The main argument: G_x is a maximal subgroup (primitivity), so an element u of Y_e defined by some z ∈ Y_x has G_u ∈ {G_x, G}; G_u = G_x would make e define x. So G fixes Y_e and G_e = G, against (iii). The quantifiers are right: Y_x, Y_y, Y_e are fixed first, then (UC2) is applied to each u ∈ Y_e with the fixed set Y_x ∪ Y_y.
- Blow-ups: stabilisers in G' are preimages under the onto map ρ, so (i) to (iii) and maximality transfer. The proposition covers the blow-ups (A_C)_d[Q]; iterated blow-ups are not stated, although the same argument works for them (**N5**).

**The FALSE claim** ("every Ramsey structure with acl = dcl has a unary coding set"). The refutation is valid: A_C has a Ramsey age ([11] row 21, CITED there), hence (AD), and Proposition 7.1 shows that it has no unary coding set. The claim is a statement that [12c] formulated itself (the closure version of least supports is defined as a unary coding set), and it is correctly refuted for this definition.

**Remark 7.2.** Correct as a description. (**N5** continued: it says "Whether 𝒞 satisfies (UC1) is not needed here" and then uses Lemma 2.7, which needs (UC1); the sentence "Lemma 2.7 would give K = G if K moved n" should be conditional on (UC1).) The facts used ((UC3) for leaves and nodes, failure of (UC2), twin moves fix the node) are right; a leaf defines no node, by maximality of G_x and (ii), (iii).

**Remark 7.3 and the open problems.** Agreed. C_2[Q] is treated by [12a] (Theorem 3.9) and [12b] (Theorem 5.7), and both are checked correct by one referee each (`proof/12a-sorts-coordinates-check1.md`, after one repair; `proof/12b-sorts-group-check1.md`). So "the first open case is C_3[Q]" is consistent with the checked state.

---

## 8. Global check against the counterexamples

I checked [12c] Section 8 and repeated the check for the main theorem.
- *(Q, E, <), 3 ≤ n < ω, d = 1.* Not Ramsey. (AD) fails for the classes, so Lemma 2.3 (5) and Lemma 4.2 fail for a class; and for 𝒞 = points ∪ classes, (UC2) fails (two classes define the third for n = 3, since G induces the full symmetric group on the classes). Correct.
- *(Q, E, <), n = ω, d = 2, char 2.* Not Ramsey; (AD) fails; for 𝒞 = points ∪ classes, (UC1) fails at the setwise stabiliser of an unordered pair of classes. [12c] does not claim that no unary coding set exists; it does not need to, since (AD) fails. Correct.
- *A_1.* 𝒞 = A is a unary coding set and twin rules exist; Lemma 5.1 fails (`eg:fixed-classes-fails`). So the proof stops at Step 4 of Theorem 5.2, exactly as Chapter 4 stops there. Correct.
- *The C-relation, v = z_1 − z_3 ([11] Section 4.5).* No unary coding set (Proposition 7.1); Theorem 5.3 is silent.
- *Further consistency.* (Q², E, <_lex): 𝒞 = points ∪ classes; the theorem gives W = W^eq at every level, consistent with [11c] Prop. 7.1 (d ≤ 2) and with all computations. Ord_2[Q]: consistent with [11a] Ex. 5.5. The grid (algebraicity) has the unary coding set "rows ∪ columns" (I did not write this out); the theorem would then agree with the unchecked [11d] Theorem 3.4. I found no Ramsey structure for which the theorem predicts W = W^eq and a computation or a checked proof gives W ≠ W^eq.

---

## 9. Computations

All commands run in `experiments/local-coefficients` with the existing binary `target/release/examples/imaginaries_tests` (source `examples/imaginaries_tests.rs`, unchanged in the working tree). Outputs are in the scratchpad directory `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/12c-check1/`.

**Reruns of [12c] Section 9.** COMPUTED.

| arguments | instances | W^eq < Ŵ | W = W^eq | W ≠ W^eq | seconds | agrees with [12c] |
|---|---|---|---|---|---|---|
| `run nested3 2 2 3 4 101` | 5712 | 266 | 5712 | 0 | 49.2 | yes |
| `run nested3 2 3 3 4 102` | 13 776 | 342 | 13 776 | 0 | 51.6 | yes |
| `sample nested3 2 2 4 4 200 104` | 16 800 | 2584 | 16 800 | 0 | 110.5 | yes |
| `run ce 3 3 3 4 103` | 48 | 0 | 48 | 0 | 489.4 (run in parallel with another job; [12c]: 408.7) | yes |

**A new test of Proposition 6.2 (N_3, d = 2).** COMPUTED. Under (UC1) to (UC3) and (AD), the invariant equivalence relations on an orbit Q of closed sets correspond one to one to the downward closed subsets of the poset c ∈ Q: the class of c has an open stabiliser G_Y with Y ⊆ co(c) closed downwards, and two different downward closed sets give different relations by Lemma 2.3 (5). (This is the converse remark after Lemma 2.6.) For N_3 with 𝒞 = points ∪ E_1-, E_2-, E_3-classes, the closed set of a pair that shares exactly ℓ classes is a chain of length ℓ with two chains of length 4 − ℓ above it; the number of its downward closed subsets is ℓ + (5 − ℓ)², that is 25, 17, 11, 7 for ℓ = 0, 1, 2, 3, in total 60. The command `sorts nested3 2` (50 seconds) computes the invariant equivalence relations on the four orbits of pairs from the orbitals, independently of [12c]. It prints 60 relations, with 25, 7, 11 and 17 on its orbits 0 to 3; by the relations R0, R1, R2 that it prints, these orbits are ℓ = 0, 3, 2, 1. So the counts agree with the prediction orbit by orbit. For CE at d = 2 the same prediction (9 + 5 = 14) agrees with the 14 sorts of [11d] R1, and the program even labels each relation by the coordinates that it keeps, which are exactly the downward closed subsets of {x1, [x1], x2, [x2]}.

**The same test for CE at d = 3.** COMPUTED. For 𝒞 = points ∪ classes the prediction is 9 relations on the orbit of 3-sets inside one class (the empty set, or {C} with any subset of the three points), 5 · 3 = 15 on each of the two orbits with two points in one class and one point in another, and 3³ = 27 on the orbit with three classes; in total 66. The command `sorts ce 3` (8 minutes) prints 66 relations, with 27, 15, 15, 9 on its orbits 0 to 3, which by the printed relation R0 are the orbits with three classes, with the last two points in one class, with the first two points in one class, and with one class. So the counts agree orbit by orbit. These two tests check a consequence of (UC1) to (UC3) for 𝒞 = 𝒞_B ∪ A in Proposition 6.2 (iterated for N_3), with a program that does not use [12c]; they do not check the rest of the proof.

---

## 10. Repairs and presentation points

- **W1** (structured summary, row on Proposition 6.1): write "Under no algebraicity, least supports are equivalent to 𝒞 = A being a unary coding set." The unconditional equivalence is false (§6.1).
- **W2** (after Lemma 2.7): `lem:support` assumes least supports only; Lemma 2.7 contains it in the setting of Chapter 4 (no algebraicity), not in general (§2).
- **W3** (Proposition 1.2 (2)): add that the topology of Sym(M) on G is the topology of Aut(A), so that [KPT] Theorem 4.7 applies to G ≤ Sym(M) (§1).
- **N1** (summary, Remark 1.3): "M has algebraicity" and "least supports fail in M" need the condition of Remark 1.3 (a) (a sort with at least two elements that is a proper quotient), or the trivial element ⋆ for the first.
- **N2** (Theorem 5.3 (1)): replace "of any level" by "for every d and every relevant imaginary orbit at level d" (§5).
- **N3** (Example 2.5 (b)): "<" should be "◁" in the description of rows and columns.
- **N4** (Remark 5.4): sequential switches are also used in Lemma 4.6 (b).
- **N5** (Proposition 7.1, Remark 7.2): iterated blow-ups are not covered as stated (the same proof works); in Remark 7.2 the use of Lemma 2.7 needs (UC1), although the remark says that (UC1) is not needed.
