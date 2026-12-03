# Check of `proof/07-G1-binary.md`

Adversarial check, 2026-12-03. The report under check is `proof/07-G1-binary.md` (untracked file, on top of commit f2d20da). I call it [C]. Line numbers refer to [C].

- [N] is `experiment.tex`. I read the label numbers from `aux/experiment.aux`. Every label that [C] cites exists.
- [G], [E1], [E2], [R], [R5] are as in [C]. [L] is `proof/06-least-supports.md`. [LC] is `proof/06-least-supports-check.md`. [U] is `proof/06-check-unchecked.md`.
- I did not change any existing file. I did not commit.

**Status marks.** PROVED: this check gives or verifies a complete argument. CITED: the statement is in the note or in a report, at the place given. COMPUTED: the command and the output are in Section 12. OPEN: not known to me.

**Verdict words.** *correct*: I found no error. *correct after repair*: there is a gap or an overstatement, and this check gives the repair. *error*: a statement is false. *nit*: a small defect that does not change a claim.

---

## 0. Verdict table

| Claim of [C] | Verdict | Remark |
|---|---|---|
| Definition 2.0, Lemmas 2.1, 2.2, 2.3, Theorem 2.3' (lines 63 to 81), with [GSR] | correct | [GSR] is Theorem 3.1 (B) of [L], checked correct in [LC]. Section 1. |
| Definition 2.4 (lines 85 to 101) | correct | The twin type in (6)(i) must have the 1-type of x at both ends. This is implicit (nit N4). Section 2. |
| Lemma 2.5, realisation (lines 103 to 113) | correct | Every substructure with at most three points is listed. The partner graph does not change. Section 2. |
| Theorem 2.6 (lines 115 to 118) | correct | It uses [GSR]. Section 3. |
| Lemma 2.7 (lines 122 to 124) | correct | Section 4. |
| Lemma 2.8 (lines 126 to 131) | correct | Section 4. |
| Theorem 2.9 (lines 133 to 135) | correct | The hypotheses of `lem:slice-replacement`, `lem:unique-positions` and `lem:merging` hold at every step. Section 5. |
| "No result of this report depends on [GSR]" (lines 21, 275, 342) | correct | Section 5.3. |
| Lemma 2.10, free superpositions (lines 141 to 148) | correct | No constraint mixes components. The twin end holds. Section 6. |
| Remark after Lemma 2.10 (line 150) | correct | Section 6. |
| Lemma 3.1 (lines 158 to 168) | correct | COMPUTED: 13 397 random systems, no failure. Section 7. |
| Proposition 3.2 (lines 174 to 204) | correct | All encodings are exact. One phrase in the cycle argument is loose (nit N6). COMPUTED. Section 8.1. |
| Remark, triangle-free graphs (line 206) | correct | Not used. COMPUTED. Section 8.1. |
| Proposition 3.3 (lines 212 to 218) | correct | COMPUTED. Section 8.2. |
| Remark after Proposition 3.3 (line 220) | correct after repair | "A new proof for `thm:metric` with n = 3 and any δ" needs (TC) and strong amalgamation for δ ≠ 4. Both hold. Repair in Section 8.2. |
| Proposition 3.4 (lines 226 to 238) | correct | COMPUTED. Section 8.3. |
| Proposition 3.5 (lines 244 to 251) | correct | Section 8.4. |
| Remark after Proposition 3.5 (line 253) | correct | Section 8.4. |
| Table of ages (lines 263 to 273) | correct | Section 9.1. |
| Theorem 4.1 (lines 275 to 277) | correct | One citation needs one more line (Section 9.2). |
| Corollary 4.1' (line 279) | correct after repair | Strong amalgamation of C_𝒯 without the order is not the hypothesis of [E1], Remark 3.11. It follows from it. Section 9.2. |
| Lemma 4.2 (lines 283 to 294) | correct | The tool copies x in the order component too. So it contains the repair of [U] for [R5], Section 3.3. COMPUTED. Section 9.3. |
| The Ramsey property (line 296) | not checked | CITED. No proof of [C] uses it. |
| Proposition 5.1 (lines 304 to 306) | correct | COMPUTED. Section 10.1. |
| Proposition 5.2 (lines 310 to 312) | correct | COMPUTED. Section 10.2. |
| Proposition 5.3 (lines 314 to 326) | correct | Every move changes the vector by a sum of squares in O_+. COMPUTED. Section 10.3. |
| "How this explains the failure", "A check of [GSR]" (lines 328 to 330) | correct | A heuristic, not marked PROVED. One hypothesis of Theorem 2.3' is not named (nit N10). Section 10.4. |
| Section 6, on [GSR] (lines 336 to 342) | correct | The source of [GSR] is out of date (nit N1). Section 11. |
| Section 7.1, simulation (lines 350 to 375) | COMPUTED | I reran a small part. My independent test is in Section 12. |
| Section 7.2, crate tests (lines 379 to 383) | COMPUTED | I reproduced the run for `metric3c`: 20 instances, 20 Certificate. |
| Section 8, OPEN item "products with two metric components" (line 394) | can be closed | (TC) holds for these products. Proof in Section 9.4. |

**Summary.** I found no false mathematical statement among the claims marked PROVED. I give one repair of a citation (Corollary 4.1', line 277), one repair of an overstatement in a remark that [C] does not use (line 220), and I close one OPEN item (line 394). The other remarks are nits.

---

## 1. Section 2.1: moves with [GSR]

**Verdict: correct.**

1. The statement of [GSR] (line 61) is Theorem 3.1 of [L] under (B). [LC], Section 9, checks it and finds it correct. The hypotheses agree: (H1), (B), w in Cog_F(Θ_z), atoms of w in P, z not in P, and G_(S ∪ P) primitive on the orbit of z.
2. Lemma 2.1. The slice w_y is balanced (`lem:slice` (3)). MS(S ∪ {y}, m − 1) puts it in Cog_F(Θ_y). Its atoms are P(y), and y is not in P(y). (PR) for S ∪ P(y) gives the primitivity. So [GSR] applies. The tuples I_y'(t) are in Q by `lem:binary`. The point y has one position, and y' is not an atom. So no tuple cancels, and the partners are renamed.
3. Lemma 2.2. x' is in the orbit of x under G_(D \ {x}). So x' has the type of x over S ∪ P. The proof of Lemma 2.1 applies at position i. The count μ of `lem:unique-positions` drops by 1.
4. Lemma 2.3. The identity u = Σ_l I_(z_l)(w_l) holds, since every tuple of u has an atom at position i. All tuples of u_* have z* at position i. So (u_*)_(δ_i)(t) = u_*(I_(z*)(t)), and u_* = 0. The argument does not need that z* is not an atom.
5. Theorem 2.3' follows.

## 2. Definition 2.4 and Lemma 2.5

**Verdict: correct.**

*Definition 2.4.* The age K of A satisfies the closure condition of the definition exactly when A has (D3). The values, (U), (E), the target and the two extra conditions are well defined. In (6)(i) the twin type τ_0 must have the 1-type of x at both ends. Otherwise the structure on x, x', w is not defined. This is implicit (nit N4).

*Lemma 2.5 (1).* The structures of (U) and (E) are the substructures {y, s, w} and {y, p, w} of A. Partners have the type τ_(pos(y), pos(p)), since they are entries of one tuple of Q. Every atom at position j has the type of a_j over S.

*Lemma 2.5 (2).* The structure Y lives on S ∪ P(y) ∪ {w} ∪ {∗}. I list the substructures with ∗ and at most three points: {∗}; {∗, b}; {∗, w}; {∗, b, b'}; {∗, s, w} (this is (U) for h'); {∗, p, w} (this is (E) for h', since h'(p) = h_w(p) = tp(p, w)). The list is complete. The point y is not in B, since y is not in S, not in P(y) and not w. `lem:extension` (2) gives y' outside any finite set.

*Lemma 2.5 (3).* The new substructures are {∗, y}, {∗, y, b} and {∗, y, w}. In {∗, y, b} the point b has the same type to y and to ∗. The definition of a twin type covers this case with c = b, u = y, v = ∗.

*Lemma 2.5 (4).* For a partner p of an atom z at position i, tp(p, w) = t(p) = τ_(ji) = tp(p, z). With tp(w/S) = tp(z/S) and `lem:binary`, w has the type of z over S ∪ P(z).

*The partner graph.* After a move, the tuples with y are the tuples I_y(t). They become I_y'(t), with the same coefficients. Every other tuple stays. So the atoms at other positions keep their partners, and y' has the partners of y. The new function h_w is h' with y' in place of y, and w is still a centre.

## 3. Theorem 2.6

**Verdict: correct.** It uses [GSR] through Lemmas 2.1 to 2.3. For m = 1, `lem:switches-exist` gives a duo orbit of R. The equivalence relation that it generates is G_S-invariant and not equality. (PR) makes it R × R. Then the argument of `lem:degree-one` applies. For m ≥ 2 the path of Definition 2.4 (5) is realised by Lemma 2.5 (2), and Lemmas 2.1 and 2.3 finish the proof.

## 4. Lemmas 2.7 and 2.8

**Verdict: correct.**

*Lemma 2.7.* The structure Y has the substructures {∗, c, c'} (a copy of {z, c, c'}), {z, ∗} (the type tp(z, z')) and {c, z, ∗} (in K by the definition of a twin type). (D3) and `lem:extension` (1) give z'' outside D. The map that fixes D \ {z} and sends z to z'' preserves the types of pairs. The map that fixes X ∪ {z} and sends z' to z'' is injective, since z' is not in X ∪ {z} and z'' is not in D. It preserves the types of pairs and the 1-types. So (z, z'') lies in the G_X-orbit of (z, z'). This is the criterion of `defn:twin-pair`. (H1) is not needed in this proof.

*Lemma 2.8 (1).* The cog of a twin pair (x, x') over X is x − x'. With the chains, every difference of two points of R is a sum of cogs and negatives of cogs.

*Lemma 2.8 (2).* Let a ~ b with a ≠ b, and let (z, z') be a twin pair over X with z in R. The duo orbit Δ of (z, z') contains a pair with first entry a. The definition of a duo orbit, with D = X ∪ {a, b}, gives a switch b'' of a by some π in G_X with (a, b'') in Δ. Then π fixes b, so b'' = π(a) ~ π(b) = b ~ a. An element of G_X maps (a, b'') to (z, z'). So z ~ z' for every twin pair over X in R. The chains give one class.

## 5. Theorem 2.9 and the independence of [GSR]

**Verdict: correct.**

### 5.1 The hypotheses of the lemmas of [N] at every step

- *Twin extensions.* A is binary and has (D3). So `lem:twin-extension` (3) applies.
- *`lem:unique-positions`.* It needs (H1), binary, twin extensions and MS(S ∪ {z}, m − 1) for all z outside S. The induction hypothesis gives MS(S', m − 1) for every finite S'.
- *`lem:slice-replacement` at a step at y.* Lemma 2.5 (3) gives y' outside S ∪ X(u) ∪ {w}, with the type of y over S ∪ P(y) and tp(y, y') = τ_0. So (i) holds. The points y and y' are outside S and have the same type over S, and τ_0 is a twin type of K. Lemma 2.7 with X = S gives (ii). The slice hypothesis is MS(S ∪ {y}, m − 1).
- *`lem:merging` at the end.* The point w is not in S and not an atom. Lemma 2.5 (4) gives (i). For an atom z at position i, tp(z, w) is a twin type by the twin end, and tp(z/S) = tp(w/S). Lemma 2.7 gives (ii).
- *m = 1.* Lemma 2.8 (1) with X = S.

### 5.2 The path is realisable step by step

The path is fixed at the start, for the instance (Σ_Q, i, H_u) and the assignment h_w. Each move keeps the partner graph (Section 2). After the move, the function h_w is the next assignment of the path. So the next step of the path is again a step of Lemma 2.5 for the current vector. The steps at vertices of position i are also allowed. They do not cause a problem, since Lemma 2.5 does not use the position of y.

### 5.3 No result of [C] depends on [GSR]

- Section 4 uses Theorem 2.9, Lemma 2.10, Propositions 3.2 to 3.5 and Lemma 4.2. None of them uses [GSR]. The phrase "as in Lemma 2.1" in the proof of Theorem 2.9 refers only to the bookkeeping of the tuples, which does not use [GSR].
- Lemma 4.2 (c) uses [R5], Lemma 2.2 and `lem:least-supports-coordinates` (2), not [GSR].
- Section 5 uses Lemma 2.7 (its second half), Lemma 2.8, [R], Proposition 8.3 and Lemma 2.4. It does not use [GSR]. The paragraph "A check of [GSR]" (line 330) uses [GSR] as a test only.
- Theorem 2.6, Lemmas 2.1 to 2.3 and Theorem 2.3' depend on [GSR]. [C] says so.

Line 21 says that the proof of Theorem 2.9 "uses only" `lem:slice-replacement`, `lem:unique-positions` and `lem:merging`. It also uses `lem:twin-extension` (3), `lem:extension` and `lem:binary` (nit N3). This does not change the claim on [GSR].

## 6. Lemma 2.10 and the remark after it

**Verdict: correct.**

1. *(1).* A structure is in C_1 ∧ C_2 if and only if both reducts are. Substructures commute with reducts. So (D3) and the closure properties pass to C_1 ∧ C_2. For strong amalgamation, restrict two strong amalgams of the reducts to B_1 ∪ B_2 and combine them.
2. *(2).* The three-point structure of the definition of a twin type has the reducts (ρ_l, ρ_l, τ_l). Each reduct ρ_l is a type of pairs of C_l.
3. *(3), local consistency.* The structures of (U) and (E) are three-point structures. Such a structure is in C_1 ∧ C_2 if and only if its two reducts are. The reduct to L_l is the structure of (U) or (E) for the instance (Σ|L_l, i, H) and the assignment h_l. So h is locally consistent if and only if h_1 and h_2 are. **No constraint mixes the components.** This is the reason why the two-phase path works.
4. *(3), the two phases.* In phase 1, every assignment is (h_1^k, h_2) with h_1^k and h_2 locally consistent. In phase 2, every assignment is (h_1^N, h_2^k). The target of the product is the pair of the targets.
5. *(3), twin steps.* For a step in the first component, the C_2-reduct of {x, x', w} has tp_2(x, w) = tp_2(x', w). So it is in C_2 for every twin type τ_(0,2) of C_2 of the right 1-type. The type (τ_(0,1), τ_(0,2)) is a twin type by (2). The twin end holds in each component at the end of the path, since phase 2 does not change the first component.
6. *Iteration.* Lemma 2.10 (3) is applied to C_0 ∧ C_1 ∧ ... ∧ C_r one component after the other. Each partial superposition has a twin type for each 1-type, by (2).
7. *Remark (line 150).* O, P, E, Gr have no unary relations, and every type of pairs with equal 1-types is a twin type. M_δ has the twin types 1 and 2, C has 1, C_𝒯 has e. In Un the only type of pairs with given equal 1-types has no binary relation, so it is a twin type.

## 7. Lemma 3.1

**Verdict: correct.**

- g = max(h, t) satisfies (b), (d) and (s), as stated.
- *Ascent.* x + e_a can violate only a constraint x_a − x_b ≤ c. It is tight at x, since the values are integers. Then x_b = x_a − c < g_a − c ≤ g_b, so b is in the set A. A cycle of tight constraints has weight 0. This contradicts the hypothesis. A constraint with b = a is never violated by a change of x_a.
- *Descent.* x − e_a cannot violate (b) or (s), since x − e_a ≥ t. A violated constraint x_b − x_a ≤ c is tight, and b is in A. The same cycle argument applies.
- *Last sentence.* min(h, t) satisfies (d) and the upper sum constraints. The path goes down from h and up to t. Every point of the path is at most h or at most t.
- The lemma does not claim anything for systems with lower and upper sum constraints together. My test shows that this restriction is necessary (Section 12, test L).

## 8. The components (Section 3)

### 8.1 Proposition 3.2 and the remark on triangle-free graphs

**Verdict: correct.**

I checked the nine cases of (π_x, π_p) for x ⊏ p and for x ∥ p by hand. "x ⊏ p" allows exactly π_x ≤ π_p. "x ∥ p" allows exactly |π_x − π_p| ≤ 1. For (O), {x, p, w} with x < p is linear if and only if ℓ_x ≤ ℓ_p. For (E), the four values satisfy 0 ≤ ℓ − π ≤ 1, and ⊏ ⊆ L on the pairs {x, w}, {p, w} is exactly this constraint. The constraints (U) give intervals, so they are bounds.

*Positive cycles.* The constraints with c = 0 go from ℓ_p to ℓ_x with pos(x) below pos(p) in the order of Σ, from ℓ_x to π_x, and from π_p to π_x with pos(x) ⊏ pos(p) in Σ. A cycle cannot return from π to ℓ. Along ℓ the positions strictly decrease in a linear order of Σ. Along π they strictly decrease in the strict partial order ⊏ of Σ. So there is no cycle of weight 0. Line 198 says "strictly below p in the order" also for π. In the class (P) alone there is no order. The correct phrase is "strictly below in ⊏ of Σ" (nit N6). The argument is correct.

*Target.* For an edge {x, p} with pos(p) = i, x has the type tp_Σ(j, i) to p and to w. The structure is in the class, since every type with equal 1-types is a twin type. So t is locally consistent.

*Twin steps.* I checked the four cases of (E) by hand. They are as in [C].

*Triangle-free graphs (line 206).* "No edge" is compatible with every value. The path and the twin type are as stated. The remark is not used.

COMPUTED (test T, Section 12): for O, P, E, Gr and the triangle-free graphs, every locally consistent assignment of every small instance reaches the target set by twin steps.

### 8.2 Proposition 3.3 and the remark after it

**Verdict: Proposition 3.3 correct. Remark (line 220): correct after repair.**

- e is a twin type if and only if (e, r, r) is metric for all r, that is, e ≤ 2.
- (E) gives |r_x − r_p| ≤ q and r_x + r_p ≥ q. The difference constraints have c = q ≥ 1. So all cycles have positive weight.
- The target (value 2 at position i) satisfies (q, 2, q) and (2, d, d).
- The twin step triple (2, r, r ± 1) is metric.

COMPUTED (test T): no failure for δ = 2, ..., 7.

*Remark (line 220).* The extension to the class without the triangle (1, 1, 1) is correct as a statement on twin-centre-reconfigurability: the constraint r_x + r_p ≥ 3 for q = 1 is of kind (s), and the value 2 never forms (1, 1, 1). COMPUTED (test T, δ = 4). But the sentence "This gives a new proof for [N] `thm:metric` with n = 3 and any δ" overstates. `thm:metric` treats only δ = 4. A proof for the ordered class needs two more facts. *Repair.* (a) Strong amalgamation: the shortest-path amalgam gives new distances min(δ, d(x, b) + d(b, y)) ≥ 2, so it creates no triangle (1, 1, 1). (b) (TC): use the chain of Lemma 4.2 (b) for M_δ. In the step with D = d(x, y) ≥ 3, every s in X has d(x, s) = d(y, s) ≥ 2, since D ≤ 2 d(x, s). So the triangles (d, D − 2, d) and (d, 2, d) are not (1, 1, 1), and (2, D − 2, D) is not (1, 1, 1). The rest of the proof of Theorem 4.1 applies.

### 8.3 Proposition 3.4

**Verdict: correct.**

- (F1), (F2), (F3) are correct. The triples with perimeter at least 8 are (2, 3, 3) and (3, 3, 3).
- A vertex at a pinned position has the value 1 in every locally consistent assignment, by (F3).
- Step (A) keeps local consistency, by (F2) and (F1) applied to the current assignment.
- The assignment c* is locally consistent. In particular, no edge joins two pinned positions j, k ≠ i with d_Σ(j, k) = 3: in Σ, d(i, j) = d(i, k) = 1 by (F3), so d(j, k) ≤ 2. An edge between a pinned and an unpinned position gives (1, 2, q), which is allowed.
- The reverse of a path of locally consistent assignments is such a path. The twin step triples (1, 2, 3) and (1, 1, 2) are allowed.

COMPUTED (test T): no failure for C, alone and in O ∧ C.

### 8.4 Proposition 3.5 and the remark after it

**Verdict: correct.**

- Phase 1 uses (n2) on the current triples. The twin step triple (e, c, ν(c)) is in 𝒯 by (n2) applied to the permutation (c, e, c) of (e, c, c).
- Phase 2: all partner values are in N, so (E) holds by (n1). (U) holds by (n2) applied to the triangle (c(j, i), c(i, s), c(j, s)) of Σ, and by (n3) at position i.
- Phase 3: the three kinds of partner values are as listed. For a partner at position i the triple is (t(x), e, t(x)), in 𝒯 by (n3).
- *Remark (line 253).* [E1], Section 3.7 proves that M_δ with δ ≥ 5 has no N and ν with (n1) and (n2). [R5], Section 3.3 proves the same for C. Both arguments are correct.

## 9. Section 4

### 9.1 The table of ages

**Verdict: correct.** I compared each row with its source.

- U_δ: [R5], Section 3.1 and [N] `defn:metric` (U_4 = Uord). Age O ∧ M_δ.
- M_3^c: [R5], Section 3.3. Age O ∧ C.
- PL, PG, 2P, GL: [R5], Section 3.2, "Ages". The order < extends the first partial order, and in 2P the order L extends the second one.
- L3: [R5], Section 3.4.
- [E1], Remark 3.11: a linear order and a colouring with triangles in 𝒯. Age O ∧ C_𝒯.
- T1[c], T2, T3: [G], Sections 4.4 to 4.6. Ages O ∧ O ∧ Un_c, E, O ∧ P.

### 9.2 Theorem 4.1 and Corollary 4.1'

**Verdict: Theorem 4.1 correct. Corollary 4.1': correct after repair.**

The sources of strong amalgamation are correct for O ([R], Lemma 3.1), P ([G], Section 4.6, fact (a)), E (`lem:poset-extension`), Gr and Un, M_δ ([E1], Lemma 3.1 (a) with δ in place of 4), and C ([R5], Section 3.3; I checked the proof, and [U] checks it too).

*The gap.* Line 277 says that C_𝒯 has strong amalgamation "by the hypothesis of [E1], Remark 3.11". That remark assumes strong amalgamation of K_𝒯 = O ∧ C_𝒯, with the order. For Theorem 4.1 this is enough, since K = K_𝒯. For Corollary 4.1' with C_0 = C_𝒯 and other components, Lemma 2.10 (1) needs strong amalgamation of C_𝒯 itself.

*Repair (PROVED).* Let B_1, B_2 be in C_𝒯 with the same structure on B_0 = B_1 ∩ B_2. Choose a linear order on B_0, and extend it to linear orders of B_1 and of B_2. Then B_1 and B_2 are in K_𝒯 and agree on B_0. A strong amalgam in K_𝒯 on B_1 ∪ B_2 forgets its order to a strong amalgam in C_𝒯.

The rest of the proof of Theorem 4.1 is correct: existence by `thm:fraisse-existence` (each class contains structures of every size; for C_𝒯 take all colours e, by (n1)), (H1) by `thm:no-algebraicity-strong-amalgamation`, twin-centre-reconfigurability by Section 3 and Lemma 2.10, (TC) by Lemma 4.2, Theorem 2.9, and `prop:reconstruction`.

### 9.3 Lemma 4.2

**Verdict: correct.**

- (a) Every type of pairs with equal 1-types is a twin type in O, P, E, Gr and Un. Lemma 2.10 (2) and Lemma 2.7 give the claim.
- *The tool.* In each component C_l other than C_0, the point ∗ copies x over Z \ {x}, including the order component and the point y, and tp_l(x, ∗) is a twin type. By (D3) this C_l-structure is in C_l. So the new point z has the type of x over X in every component, also in the order. [U] repairs [R5], Section 3.3, at exactly this place ("the new point must lie in the cut of X of x"). The tool of [C] contains this repair.
- *M_δ.* I checked the triangles (d, 2, d), (d, D − 2, d) with D ≤ 2d, and (2, D − 2, D). After the step, z and y have the same type over X, and d(z, y) = D − 2. The induction on D ends at D ≤ 2.
- *C.* D = 2: triangles (1, c, c), (1, 1, 2). D = 3: c(s) = 2 for all s, and the triangles (2, 2, d(s, s')), (2, 1, 2), (2, 2, 2), (1, 2, 3) are allowed.
- *C_𝒯.* Triangles (c, e, c) by (n3) and (e, e, c(x, y)) by (n1).
- (c) [R5], Lemma 2.2 is checked correct in [U]. `lem:least-supports-coordinates` (2) needs (H1), which holds.

COMPUTED (test X, Section 12): the one-point extensions of the chains are metric (or allowed) in all 985 configurations with |X| ≤ 2 for M_3, ..., M_6, |X| ≤ 1 for M_7, M_8, and |X| ≤ 3 for C.

### 9.4 The OPEN item on two metric components (line 394)

**Verdict: the item is not open. (TC) holds (PROVED).** Let A be a superposition with an order component, other components among O, P, E, Gr, Un, and several components C_0^1, ..., C_0^k among M_δ, C, C_𝒯. Let x, y have the same type over X.

- Generalise the tool of Lemma 4.2 (b): prescribe the types ρ_0 in one metric component C_0^l only. In every other component, also in the other metric components, let ∗ copy x over Z \ {x} with a twin type to x. This structure is in K, by (D3) and the definition of a twin type in each component.
- Reduce the distance in C_0^1 by the chain of Lemma 4.2 (b). Each step (x, z) has a twin type in every component, so it is a twin pair (Lemma 2.7). The point z copies x in C_0^2, ..., C_0^k over Z \ {x} ∋ y. So the types of (z, y) in these components are those of (x, y).
- Then reduce C_0^2, and so on. The steps in C_0^l copy x in C_0^1, ..., C_0^(l−1). So the distances there stay twin types.
- At the end, (x, y) is joined by a chain in which every pair has a twin type in every component.

So Corollary 4.1' extends to several metric components, for example M_5 ∧ C ∧ O. I did not write this out as a full proof with every triangle, since each step is the step of Lemma 4.2 (b). Twin-centre-reconfigurability of such products is Lemma 2.10. COMPUTED (test T, random): M_3 ∧ C, 120 instances, no failure.

## 10. Section 5: the structure A_2

### 10.1 Proposition 5.1

**Verdict: correct.**

- In the presentation, ∗ is next to z in L and has the colour of z. Rule (R) of [R], Section 6, decides (x, ∗) by the colours and by the L-order. For x in D \ {z}, both are the same as for (x, z), since no point of D lies between z and ∗ in L.
- (z, ∗) is in E if and only if z L ∗, if and only if (z, z') is in E.
- The restriction of a presentation is a presentation, so Y induces A_2 on D. The point ∗ is next to z in <, so it has the order type of z to D \ {z}, and the order type of z' to z.
- The rest is the second half of the proof of Lemma 2.7. (PR) follows by Lemma 2.8 (2), and least supports by [R5], Lemma 2.2 and `lem:least-supports-coordinates` (2).
- The claim is new. [L], Remark 3.5 left open whether G_X is primitive for |X| ≥ 2.

COMPUTED (test A): 3000 random local orders, no failure of the construction.

### 10.2 Proposition 5.2

**Verdict: correct.** With p = x in [R], Lemma 6.1, c(a) = c(b) = c(c) = 1, since the arcs go from a, b, c to x. Points of equal colour carry the L-order. A 3-cycle is not an order. COMPUTED (test A): the tournament has no presentation among the 4! · 2^4 pairs (L, c), and each of its 3-point substructures has one.

### 10.3 Proposition 5.3

**Verdict: correct.**

- A vector supported in O_+ with v_ι = 0 for ι in Inj(1, 2) has zero row and column sums. So BLin_F(O_+) ⊆ D.
- *(1): every move changes the vector by a sum of squares in O_+.* Let y be at position 2, with slice w and partners P. The slice is balanced of length 1, so Σ_p w(p) = 0. Hence u − u' = Σ_(p ≠ p_0) w(p) ((p, y) − (p, y') − (p_0, y) + (p_0, y')). Every p and p_0 is below y and y' (the order type over P is kept). So each bracket is 0 (if p = p_0 or y = y') or ± sq(min(p, p_0), max(p, p_0); min(y, y'), max(y, y')). Its four pairs are in O_+, since y' has the arcs of y to P. By [R], Proposition 8.3, φ_T vanishes on these squares. Position 1 is symmetric, with p, p_0 above y and y'.
- *(2).* Each difference I_(z_l)(w_l) − I_(z*)(w_l) is a sum of such squares, by the computation of (1). The rest is the computation of Lemma 2.3.
- *(3).* The six pairs of h are in O_+, a_1, a_2, a_3 occur only at position 1, and b_1, b_2, b_3 only at position 2.

COMPUTED (test A): φ_T(h) = −1 for every place of the apex; after 300 random sequences of 1 to 8 moves (each new point realised in a presentation with the arcs and the order of the old atom to its partners), the vector is balanced, in O_+, and φ_T = −1.

### 10.4 The explanation and the check of [GSR] (lines 328 to 330)

**Verdict: correct.** This part is a heuristic, and [C] does not mark it PROVED. Theorem 2.3' also assumes MS(S', 1) for every finite S'. For A_2 this holds by Proposition 5.1 and Lemma 2.8 (1). Line 328 does not name it (nit N10). The example with two right partners b, b' is correct: if y' is a tail of b, b' and w, then [R], Lemma 6.1 with base point y' gives b, b', w the colour 0, so their arcs are transitive. The check of [GSR] is consistent: [GSR] applies to A_2 by Proposition 5.1, and Cog_F(O_+) lies in the kernel of φ_T by `lem:minimality` and [R], Proposition 8.3.

## 11. Section 6 of [C]

**Verdict: correct.** The four steps agree with Theorem 3.1 of [L] and with [E2], Lemma 2.2 (c) and Corollary 2.7. The formula for q(D) in step 1 is the set R(D) of the proof of [E2], Lemma 2.2 (c). The source of [GSR] is out of date: line 8 says that its proof "is in the task, not in a file". It is now [L], Theorem 3.1, and [LC] checks it (nit N1).

## 12. Computations of this check

All scripts are in my scratchpad directory `/private/tmp/claude-501/-Users-jingjieyang-spaces-with-atoms/51b276f1-d47b-42a2-a148-151cee8a726c/scratchpad/`. They are independent of `centre_sim.py`. They use only the Python standard library.

**Test T (twin-centre-reconfigurability, `tcr_check.py`, `run_exh.py`).** For a class given by its types of pairs and its allowed triangles, the program enumerates every structure Σ on S ⊔ {1, ..., m}, every position i, every graph H with a map pos (adjacent vertices at different positions), and every locally consistent assignment. It computes, by breadth-first search, the set of the assignments that are joined to the target set (target types at positions other than i, a twin type at position i) by twin steps through locally consistent assignments. A twin step from ρ to ρ' needs a twin type τ_0 with the triangle (τ_0, ρ', ρ) allowed. The steps are symmetric, so this set is the set of the assignments that have a path to the target. This tests Definition 2.4 (6) directly, without the paths of [C]. Sizes: |S| ≤ maxS, m ≤ maxm, |S| + m ≤ maxpts, |X| ≤ maxn.

| class | maxS, maxm, maxn, maxpts | instances (Σ, i, H) | locally consistent h | not reaching the target |
|---|---|---|---|---|
| O | 2, 3, 4, 5 | 811 744 | 4 966 304 | 0 |
| P | 2, 3, 3, 4 | 117 062 | 1 511 486 | 0 |
| E | 2, 3, 3, 4 | 492 254 | 12 738 892 | 0 |
| Gr | 1, 3, 3, 4 | 31 136 | 231 520 | 0 |
| triangle-free graphs | 2, 3, 3, 4 | 23 704 | 122 866 | 0 |
| M_2 | 2, 3, 3, 4 | 35 488 | 261 728 | 0 |
| M_3 | 1, 3, 3, 4 | 215 874 | 3 954 574 | 0 |
| C (M_3^c) | 2, 3, 3, 4 | 143 576 | 1 678 960 | 0 |
| M_4 | 1, 3, 3, 4 | 884 494 | 33 120 200 | 0 |
| M_4 without the triangle (1, 1, 1) | 1, 3, 3, 4 | 850 586 | 31 642 724 | 0 |
| control: "odd number of colour 1 in every triangle" | 1, 2, 2, 3 | 1 | 2 | 1 (the first instance fails) |

Random instances: |S| ≤ 3, m ≤ 4, |X| ≤ 6 (|X| ≤ 5 for classes with more than 8 types), random Σ, random H. The first eight rows come from `python3 tcr_check.py rand 21 250` (the run stopped at the time limit after these rows). The other rows come from `python3 run_rand2.py` (seed 22).

| class | structure | instances | locally consistent h | not reaching the target |
|---|---|---|---|---|
| M_5 | | 250 | 252 935 | 0 |
| M_6 | | 250 | 615 482 | 0 |
| M_7 | | 250 | 1 905 996 | 0 |
| C | | 250 | 15 819 | 0 |
| O ∧ C | M_3^c | 250 | 274 103 | 0 |
| E ∧ O | PL | 250 | 707 259 | 0 |
| O ∧ M_4 | Uord | 250 | 2 668 490 | 0 |
| O ∧ P | T3 | 250 | 276 386 | 0 |
| E ∧ Gr | PG | 120 | 339 120 | 0 |
| O ∧ Gr ∧ O | GL | 120 | 138 056 | 0 |
| M_3 ∧ C | two metric components | 120 | 475 986 | 0 |
| control | | 2 | 5 | 3 |

The control shows that the test can fail: in that class no twin step changes a value.

**Test L (Lemma 3.1, `lemma31_check.py 5 20000`).** Random systems with 2 to 4 variables, bounds in [−2, 5], up to 6 difference constraints and up to 3 sum constraints. I computed the minimum cycle weight by Floyd–Warshall, enumerated all integer solutions, and tested connectivity by unit steps. Systems with at least two solutions:

| sum constraints | positive cycles: connected / not | some cycle of weight ≤ 0: connected / not |
|---|---|---|
| lower only (kind (s)) | 6771 / 0 | 72 / 199 |
| upper only | 6626 / 0 | 71 / 182 |
| lower and upper | 3803 / 45 | 38 / 104 |

So Lemma 3.1 holds in all tested cases. Its two restrictions (positive cycles; not both kinds of sum constraints) are necessary.

**Test X (Lemma 4.2 (b), part of `a2_check.py`).** All metric configurations on X ∪ {x, y} with d(x, s) = d(y, s) and the distance D of the case. The program checks every triangle of the one-point extension of Lemma 4.2 (b). Number of configurations: 15 (M_3), 76 (M_4), 199 (M_5), 450 (M_6), 31 (M_7), 42 (M_8), 172 (C). Failures: 0 in each class.

**Test A (Section 5, `a2_check.py`).** Output: "Y is a local order: False"; "all 3-point substructures are local orders: True"; "construction failures: 0 of 3000"; "phi_T(h) = -1 for every apex p: True"; "phi_T stays -1 in 300 of 300 random move sequences".

**Reruns of the computations of [C].**
- `python3 -I examples/centre_sim.py 11 20` (in `experiments/local-coefficients`): all 14 structures `{'ok': 20}`. `python3 -I examples/centre_sim.py 7 20 control`: 1, 6, 4, 3 stuck of 20. This agrees in kind with lines 354 to 375. I did not rerun the full 400 instances.
- `RAYON_NUM_THREADS=2 SHORT_LIMIT=5000 WINDOW_LIMIT=50000 OMEGA_WINDOWS=300 perl -e 'alarm shift; exec @ARGV' 300 ./target/release/examples/ramsey_r4 run metric3c 3 3 7 6 dense 72 all 50000`: "total: instances 20 | balanced space not zero 20 | certificate 20 (near-twin windows 0) | Evans 0 | counterexample 0 | undecided 0". This agrees with line 380. I did not rerun the `metric5` run, which gave no information.

---

## Nits

- **N1 (line 8, line 342).** [GSR] is now proved in [L], Theorem 3.1, and checked in [LC]. "Its proof is in the task, not in a file. Another agent checks it" is out of date.
- **N2 (line 6).** "[N] is `experiment.tex`, Chapter 3", but [C] also cites labels of Chapters 1 and 2 (`thm:no-algebraicity-strong-amalgamation`, `lem:poset-extension`, `lem:least-supports-coordinates`, `conj:local-coefficients`, `conj:ramsey`).
- **N3 (line 21).** Theorem 2.9 also uses `lem:twin-extension` (3), `lem:extension` and `lem:binary`, not "only" the three lemmas named.
- **N4 (lines 87, 95, 106).** A twin type τ_0 in a twin step must have the 1-type of x at both ends. Say so, since Un has several 1-types.
- **N5 (line 166).** The set of variables is called A, the same letter as the structure.
- **N6 (line 198).** "x is strictly below p in the order" for the variables π: for the class (P) alone, say "pos(x) ⊏ pos(p) in Σ".
- **N7 (line 122).** Lemma 2.7 assumes (H1), but its proof does not use it.
- **N8 (lines 294, 390).** "[R5], Section 3.3 (strong amalgamation of C) and [R5], Lemma 2.2 ... have no independent check" is out of date. [U] checks both and finds them correct.
- **N9 (line 36).** "7 classes of components": Section 7.1 lists O, P, E, Gr, M_δ, C and "products". The count is not clear. It does not matter.
- **N10 (line 328).** Theorem 2.3' also needs MS(S', 1) for all S'. It holds for A_2 by Proposition 5.1 and Lemma 2.8 (1).

## What I did not check

- The Ramsey citations of line 296 ([NVT], [ABH], [B], [N] `rmk:four-structures`). No proof of [C] uses them.
- The lemmas of [N] that [C] uses without a new check (`lem:slice-replacement`, `lem:unique-positions`, `lem:merging`, `lem:twin-extension`, `lem:extension`, `prop:reconstruction`, `lem:minimality`). I read `lem:slice-replacement`, `lem:unique-positions` and `lem:merging` to compare their hypotheses with [C], but I did not recheck their proofs.
- The results of [R] (Lemma 2.4, Lemma 6.1, Lemma 6.5, Proposition 8.3). I used them as CITED, and I recomputed φ_T(h) = −1.
- The proof of [GSR] in [L]. [LC] checks it. I compared only the statement.
- The linear algebra of the simulation `centre_sim.py`. It does not test linear algebra.
- Test T is exhaustive only for small sizes (at most 5 points in Σ and at most 4 vertices in H). The proofs of [C] cover all sizes; the test only supports them.
