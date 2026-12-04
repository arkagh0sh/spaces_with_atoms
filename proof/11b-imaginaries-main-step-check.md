# Check of report 11b (the imaginary main step (MS^eq))

Referee report on `proof/11b-imaginaries-main-step.md` ("the report"), version of commit 1f77c1b. The note is `experiment.tex`. All paths `scratchpad/...` are relative to `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/`.

**Status of this file.** Finished (run 1). One computation (Lemma 2.5 for (Q, E, <) and m = 3) was still running at the end; see the log.

**Verdict marks.** CORRECT: I checked the proof line by line and found no error. CORRECT AFTER REPAIR: the claim is true, but the text needs a change (stated). GAP: a step is missing and I could not fill it. WRONG: the claim is false. NOT CHECKED.

---

## 0. Result

1. **No PROVED claim of the report is wrong.** I checked every proof of Sections 2 to 5 line by line against the definitions of Chapters 3 and 4 of the note. All of them are correct. Some statements need a change of wording (items 4 to 6 below); none of these changes affects a result.
2. **The counterexamples are correct.** Proposition 5.2 and Remark 5.3 (the C-relation) are correct; I recomputed them by hand. Section 6.2 (A_1) is correct, from the note (Remark 2.24, Theorem 3.25, Corollary 3.27, Lemma 1.40).
3. **The computations reproduce exactly.** I reran all 13 runs of part 1 and all 24 runs of part 2 of Section 7. Every number agrees with the report. I also checked the program: the minimal blocks, the duo criterion, the pivot test and the Xi-keys are correct for the models used.
4. **The global checks pass, and they show that Section 3 needs twin rules, not the Ramsey property (an observation, not an error).** No argument of the report, run on A_1, A_3 or (Q, E, <), gives a conclusion that is known to be false. The proofs of Lemmas 3.1, 3.2, 3.4 and Theorem 3.6 use the Ramsey property only to get twin rules (Lemma 4.13 of the current note, `lem:twin-rule-exists`). Some non-Ramsey structures have twin rules:
   - The structure A_1 of Remark 2.24 of the note has twin rules (Section 4.1 below). So the transport and pivot lemmas hold for A_1, and they predict that every balanced vector of length 2 whose support has a pivot is in Cog. A global test agrees: the function phi of the note, which vanishes on Cog and separates BLin from Cog in A_1, vanishes on every balanced vector with a pivot, and no vector with phi ≠ 0 has a pivot (COMPUTED, all 129150 balanced vectors on random sets of 5 to 7 points, Section 4.2).
   - The structure (Q, E, <) with n dense classes (1 ≤ n ≤ ω, including n = 3) has twin rules and the pivot property (P) at position 1 (Section 4.3). So the argument of Theorem 3.6, unchanged, proves (MS^eq) for (Q, E, <) for every S, m and F. This is not known to be false: by `proof/11a-imaginaries-d1.md`, Remark 3.13, W ≠ W^eq for n = 3 comes from the finite imaginary sort, not from a real orbit.
   So Theorem 3.6 holds with "every point has a twin rule over every finite set" in place of "the age is a Ramsey class". The heading of Section 6.2, "The Ramsey hypothesis is needed", is misleading: A_1 shows that (MS^eq) fails for some non-Ramsey structure, but in A_1 the property (P) fails, not the twin rules; and (Q, E, <) is a non-Ramsey structure for which the report's own argument gives (MS^eq).
5. **Overstatement (wording).** Section 0.1, item 2, says that the information "K contains Aut(A/S u T) and moves each atom by twin moves" *never* gives vanishing orbit sums; the summary says it "never forces" them. This is too strong: with least supports this information gives K = G_S (Lemma 4.8 of the current note, `lem:support`), and then the orbit sums vanish. Proposition 5.2 shows that it does not give them *in general*. Section 5 states it correctly ("impossible in general").
6. **Smaller points.** The numbers of the results of Chapter 4 changed in commit f383918 (Section 6.1). Section 6.3 deduces the Ramsey property of A with constants from [KPT], Theorem 4.8, which needs a homogeneous relational structure; the conclusion is right by the remark on canonical structures in [Eva26], Section 1.3 (Section 3.6 below). In Remark 5.3, "every automorphism that fixes T \ {z}" should be "every automorphism in G_S that fixes T \ {z}".

---

## 1. Method

- I read the whole report, Chapters 2 to 4 of the note (current version), and the old version of Chapter 4 that the report cites (commit 1f77c1b). The mathematical content of the twin-rule lemmas did not change in commit f383918: I compared the statements and proofs of `defn:twin-rule`, `lem:twin-rule-exists`, `lem:twin-rule-pairs`, `lem:twin-rule-cogs`, `lem:generic-slice-replacement`, `lem:fixed-classes`, `lem:support` and `thm:ramsey-main` with `diff`; the changes are explanations and names of sets.
- For every claim with status PROVED or FALSE, I checked each step against the definitions of the note: switches (Definition 3.7), duo orbits and cogs (Definition 3.10, Lemmas 3.12, 3.13), twin pairs (Definition 3.34), slices (Definition 3.36, Lemma 3.38), twin rules (Definition 4.10).
- I recomputed the counterexamples by hand and reran the program of the report. I wrote three new Rust programs in `experiments/local-coefficients/examples/`: `check11b_a1_pivot.rs` (global test on A_1), `check11b_qe_window.rs` (window certificates for (Q, E, <)) and `check11b_key_lemma.rs` (exact test of Lemma 2.5).
- I checked the citations in the downloaded texts: [KPT] (`scratchpad/dl/kpt/kpt.txt`), [Bod12] (`scratchpad/dl/bod/bod.txt`), [B14] (`scratchpad/agents/dl-bodirsky/bodirsky.txt`), [Eva26] (`scratchpad/dl/evans/evans.txt`), [BPT13] (`scratchpad/dl/bpt/bpt.txt`).

---

## 2. Verdicts

| claim of the report | status in the report | verdict |
|---|---|---|
| Lemma 2.1 (twin pairs over a larger set) | PROVED | CORRECT |
| Lemma 2.2 (≈_X is the finest invariant relation other than equality; classes infinite) | PROVED | CORRECT |
| Lemma 2.3, Corollary 2.4 ((O1), sharp form) | PROVED | CORRECT |
| Lemma 2.5 (key lemma: every invariant relation other than equality contains some R_j) | PROVED | CORRECT |
| Corollary 2.6 (BLin^eq = BLin^loc ⊆ BLin) | PROVED | CORRECT |
| Proposition 2.7 ((O2), m = 1) | PROVED | CORRECT |
| Lemma 2.8 (slices) | PROVED | CORRECT |
| Lemma 2.9 (decomposition along Xi) | PROVED | CORRECT |
| Remark 2.10 ((O3)) | PROVED | CORRECT |
| Section 3.0 (consequence of Lemma 4.11: tau-pairs are twin pairs over every X with S ⊆ X ⊆ D \ {z}) | (used) | CORRECT |
| Lemma 3.1 (one step of transport) | PROVED | CORRECT |
| Lemma 3.2 (transport in a minimal block) | PROVED | CORRECT |
| Lemma 3.4 (pivot lemma) | PROVED | CORRECT |
| Theorem 3.6 (Ramsey, no algebraicity and (P) imply (MS^eq)) | PROVED | CORRECT; it holds with "twin rules" in place of "Ramsey" (Section 4) |
| Lemma 4.1, Proposition 4.2, Corollary 4.3 (CE) | PROVED | CORRECT |
| Example 4.4 (CE, m = 2, by hand; BLin(Q_N) ≠ BLin^eq(Q_N)) | PROVED | CORRECT |
| (F1) to (F6), Lemmas 4.5, 4.6, Proposition 4.7, Corollary 4.8 (C-relation) | PROVED | CORRECT |
| C-relation: BLin(Q) ≠ Cog(Q) for increasing pairs (the cherry vector) | PROVED | CORRECT |
| Proposition 4.9 (nested convex equivalence relations; Ramsey property sketched) | PROVED | CORRECT (the sketch is complete enough: [KPT], Lemma 6.7 (ii), (iii) say what is used) |
| Lemma 5.0 (Lemma 4.6 of the note for an extremely amenable subgroup) | PROVED | CORRECT |
| Lemma 5.1 (K contains the stabiliser of beta_z in G_{S u (T \ {z})}) | PROVED | CORRECT |
| Proposition 5.2 (the crux of (O5) is false as an implication) | FALSE | CORRECT counterexample |
| Remark 5.3 (moves that fix all other atoms do not suffice) | FALSE | CORRECT counterexample (wording repair, item 6 of Section 0) |
| Remark 5.4 (m = 1 by the K-method) | PROVED | CORRECT |
| Section 6.2 ((MS^eq) fails for A_1) | FALSE (cited) | CORRECT; the heading needs a change (item 4 of Section 0) |
| Section 6.3 (dual form via [Eva26], Corollary 1.5) | CITED | CORRECT AFTER REPAIR (justification of the Ramsey property with constants) |
| Section 0.1, item 2: "never gives vanishing orbit sums" | (summary) | CORRECT AFTER REPAIR: "does not give in general" |
| Section 7 (window certificates; (P) fails in `cepat` and `permpat`; controls) | COMPUTED | REPRODUCED; (P) fails in the permutation also by a hand example (Section 5.3) |
| (MS^eq) for all Ramsey structures with no algebraicity | OPEN | agreed: no proof, no counterexample known to me |

---

## 3. Check of the proofs, section by section

Numbers of results of the note below are those of the report (old numbering), unless I say "current". Section 6.1 gives the translation.

### 3.1 Section 1 (definitions)

- Definition 1.1 is Definition 3.34 of the note with the base X in place of S. The characterisation by Lemma 3.12 of the note is correct.
- Definition 1.2. If a, b in Q agree outside position j, then every g in G_S with g(a) = b fixes S u (a \ j), so b_j is in O_{X_j(a)}(a_j). Hence the R_j-class of a is {a[j -> y] : y in [a_j]_{X_j(a)}}, and X_j is constant on it. So R_j is an equivalence relation. It is G_S-invariant, since g in G_S maps twin pairs over X to twin pairs over g(X). CORRECT.
- Remark 1.4. CORRECT. With least supports, let C be a class of a G_X-invariant equivalence relation on O_X(z) with z, z' in C and z ≠ z'. Its least support lies in (X u {z}) n (X u {z'}) = X. So G_X maps C onto C, and C = O_X(z), since G_X is transitive on O_X(z).

### 3.2 Section 2 (no Ramsey property)

- **Lemma 2.1.** CORRECT. The definition over Y, applied to D u Y, gives the automorphism for D.
- **Lemma 2.2.** CORRECT. (1) uses Lemma 3.16 (switches exist; no algebraicity) and Lemma 3.14 of the note for the base X and the tuple (z). (2) uses the characterisation of twin pairs with D = X u {y, y_1}; the automorphism fixes y_1, so it maps the class of y onto itself. (3) The classes are infinite, since a switch over D lies outside D (Lemma 3.9 (2)).
- **Lemma 2.3.** CORRECT. The main point: a_j is not an entry of a', and D contains a'. So pi_j fixes a' by (sw1), and pi_j(a) ~ a. Lemma 3.9 (3) allows pi_j to act first in pi_{K u {j}}.
- **Corollary 2.4.** CORRECT. In (1), the 2^m mixed tuples of (a, b'') fall into pairs K, K u {j} of equivalent tuples with opposite signs; g in G_S with g(a, b'') = (a, b) moves this to (a, b). In (2), the choice a' = a[j -> y] forces the position j. The "sharp form" of the summary (a position j with [a, b]_K ~ [a, b]_{K u {j}} for all K not containing j) holds for every duo pair (a, b), by the same move with g.
- **Lemma 2.5 (key lemma).** CORRECT. The relation ~' on O = O_{X_j(a)}(a_j) is an equivalence relation (pull-back by the injective map y -> a[j -> y]), G_X-invariant, and not equality (it relates a_j and b_j = pi_j(a_j), and b_j is in O since pi_j fixes X_j(a)). Lemma 2.2 (3) gives ≈_X ⊆ ~'. The transport to every c in Q by G_S is correct. An exact computation confirms the lemma for two structures (Section 5.2).
- **Corollary 2.6.** CORRECT. Each R_j is not equality, since its classes are infinite (Lemma 2.2 (3)).
- **Proposition 2.7.** CORRECT. For m = 1, X_1(a) = S and R_1 = ≈_S; a cog of length 1 is a - b.
- **Lemma 2.8.** CORRECT. (1) The relation ~^Q does not depend on g: two choices differ by an element of G_{S u {z}}. It is G_S-invariant (replace g by g h^{-1}), and on the tuples with z at position i it is ~ transported by I_z. (2) For t in Theta and j' = delta_i(j), the set S u {z} u (t \ j) is X_{j'}(I_z(t)); so I_z maps R_j-classes (base S u {z}) onto R_{j'}-classes, which consist of tuples with z at position i.
- **Lemma 2.9.** CORRECT.
- **Remark 2.10 ((O3)).** CORRECT. The stabiliser of an imaginary contains the pointwise stabiliser of a representative, so it is open; an extremely amenable group fixes a point of every finite discrete space on which it acts continuously.

### 3.3 Section 3 (transport and pivots)

- **Section 3.0.** I checked the consequence of the proof of Lemma 4.11 (current 4.14): for z' in tau(D) and S ⊆ X ⊆ D \ {z}, (z, z') is a twin pair over X. For D_1 ⊇ X u {z}, choose z'' in tau(D u D_1); (t2) gives an automorphism that fixes (D u D_1) \ {z} and maps z to z''; by (t3) and (t1), some kappa in G_D maps z'' to z', and kappa fixes X u {z}. CORRECT. I also checked the proof of Lemma 4.12 (current 4.15, `lem:twin-rule-cogs`) line by line. It is correct; the identity pi''_j(D_2) = D_1 holds, since b''_j is not in D'.
- **Lemma 3.1.** CORRECT. Key steps: g in G_{S u {z} u P} with g(y) = z' exists by (t1), since y is in tau(S u {z} u P) by (t3); g fixes every atom of w, so g(w) = w; (t4) gives z' in tau(g(D)); (t3) gives z' in tau(D_r) for D_r ⊆ g(D); Lemma 4.12 applies to each cog of g(w). The last claim (I_{z'}(t) in Q) follows from Lemma 3.13 (1) for the duo pair of Lemma 4.12.
- **Lemma 3.2.** CORRECT. (a) The conjugated rule tau_{y'} does not depend on h, by (t4), and it satisfies (t1) to (t4). (b) h in G_X fixes P, so h(w) = w, and h maps Cog_F(Theta_{i,z}) onto Cog_F(Theta_{i,y'}). (c) Psi lies in O x O by (t2), contains no pair (y', y'), is not empty, and is G_X-invariant by (a); so the equivalence relation that it generates contains ≈_X by Lemma 2.2 (3).
- **Lemma 3.4.** CORRECT. The vector u = I_y(W) is in Lin_F Q by Lemma 3.2, and it is balanced, since v and Cog_F(Q) are. All tuples of its support have y at position i, so u_{delta_i}(t) = W(t).
- **Definition 3.5 and Theorem 3.6.** CORRECT. The atoms of the slice of v at (i, z) are exactly P^i_F(z), for F the support of v. The induction hypothesis is used for the base S u {z}, and Lemma 2.8 (2) gives the slices in BLin^loc.
- **Where the Ramsey property is used.** Only in Lemma 3.2 (a), through Lemma 4.10 of the note (existence of a twin rule). Lemma 4.12 of the note and Lemmas 3.1, 3.2, 3.4 use only (t1) to (t4) and no algebraicity. So Theorem 3.6 holds for every structure with no algebraicity in which every point z outside a finite set S has a twin rule over S. Section 4 uses this.
- **Remark 3.7.** This is a remark, not marked PROVED. Its checkable claims are correct: G_{S,e} is open (it contains G_{S u a} for a in c) and transitive on c (every g in G_S with g(a) = b, for a, b in c, maps c onto c); the twin moves map tuples of the support to R_j-related tuples (Section 3.0 and Lemma 2.1 (2)). I did not check the claim that the proofs of Lemma 4.7 and Theorem 4.14 "go through" under (RLS); the report does not claim a proof.
- **Remark 3.8.** See Section 5.3: (P) fails in the universal permutation already for a set F of two tuples of length 4.

### 3.4 Section 4 (structures without least supports)

- **CE (Section 4.1).** Lemma 4.1 is CORRECT: in (b), a switch fixes a point d of C (in X n C in case (1)), so z'' stays in C and on the same side of each point of X n C; in (c), the stabiliser of I is transitive on the increasing pairs of I. Proposition 4.2 is CORRECT: all first entries of a class of Xi lie in one class C and in one interval J of C cut out by S n C; all partners of a first entry are larger than it; so the blocks [z_l]_{S u P_l} share the lower end s, and they meet. Example 4.4 is CORRECT: for Q_N, a pair ((x, y), (x', y')) with x E x', y E y' has switches (choose x'' in C_x next to x, on the side of x', with no point of D between them, and y'' in the same way); the balanced vector (x, y) - (x'', y) - (x, y') + (x'', y') has sum 1 over the R_1-class C_x x {y}.
- **C-relation (Section 4.2).** The class 𝒞 is the class of [Bod12], Example 8.1.8: Bodirsky's relation ab|c ("yca(a, b) lies below yca(b, c)") is C(c; a, b) of the report, and a compatible order is one in which the leaves below each node form an interval. I checked (F2) to (F6) in finite trees. For (F5): both conditions say that u lies below the child of n = yca(x, y) = yca(x, w) that contains x. Lemma 4.5 is CORRECT. Lemma 4.6 is CORRECT: one step of R_j keeps every cone, by (F3) for C_j and by (F5) for C_k, k ≠ j; the excluded points y and a_j are handled by (C1) and (C2) of [Bod12]. Proposition 4.7 is CORRECT: K_{S u P}(z) is the intersection of the cones K_{X_1(b)}(z) = C_1 over the tuples b of F with b_1 = z. The cherry vector after Corollary 4.8 is CORRECT: C(x; x', y) gives yca(x', y) below yca(x, x'), so C(y; x', x) fails and x' is not in K_{{y}}(x).
- **Nested relations (Proposition 4.9).** CORRECT. The E_k-classes are copies of N_{k-1}, and Aut(N_k) is the semidirect product Aut(Q, <) ⋉ Aut(N_{k-1})^Q, as in the proof of [KPT], Theorem 6.6. The normal subgroup Aut(N_{k-1})^Q is closed and extremely amenable by [KPT], Lemma 6.7 (iii) and induction; the quotient is Aut(Q, <); so [KPT], Lemma 6.7 (ii) applies (I read both statements in `scratchpad/dl/kpt/kpt.txt`, lines 1352 to 1381). The minimal blocks and (P) are as in CE, with E_1-classes.

### 3.5 Section 5 (the group K)

- **Lemma 5.0.** CORRECT. Steps 1 to 3 of the proof of Lemma 4.6 of the note use only that Gamma acts continuously and that U is Gamma-invariant (both hold); Step 4 sums over the Gamma-orbits that meet the support of v.
- **Lemma 5.1.** CORRECT. The relation g(z) ~ g'(z) iff g^{-1} g' in M is well defined because H_z ⊆ M; it is H-invariant and not equality; Lemma 2.2 (3) gives beta_z ⊆ M(z).
- **Proposition 5.2.** CORRECT. (1) The switch exists by the extension property, and every increasing pair lies in the orbit of (z_1, z_3) by (F6). (2) For g in G_{{z_1}} with g(z_3) in Rc, (F5) with x = z_1, w = z_3, y = g(z_3) gives g(Lc) = K_{{g(z_3)}}(z_1) = Lc; the two exceptional points z_3 and g(z_3) lie in neither set (by (C1), (C2)). The twin moves lie in G_{{z_3}, Lc} and G_{{z_1}, Rc}, since their images lie in the minimal blocks Lc and Rc (Section 3.0, Lemma 4.5). (3) The Gamma-orbit of z_1 lies in Lc, and Lc n T = {z_1}. What is false is the implication, not the existence of a good subgroup of the true K: here the true K is Aut(A), and its only orbit L has the sum 0 for v. Section 5 of the report says this correctly; Section 0.1, item 2, and the summary overstate it ("never"; item 5 of Section 0).
- **Remark 5.3.** CORRECT, with two small repairs. (a) The first sentence should say "every automorphism in G_S that fixes T \ {z} and maps z into [z]_{S u P(z)}". Then the claim follows from Lemma 3.2 at each position of z, and from [z]_{S u P(z)} ⊆ [z]_{S u P_i(z)} (Lemma 2.1 (2)). (b) A remark on the size of the example: in characteristic not 2, four atoms suffice (v = z_1 + z_2 - z_3 - z_4 with z_1, z_2 in Lc and z_3, z_4 in Rc; the sum over Lc is 2). Over F_2 every cone needs an odd number of atoms, at least 3 (each set T \ {z} must meet both cones), so the six atoms of the report are the smallest choice that works in every field. The text could say this.
- **Remark 5.4.** CORRECT.

### 3.6 Section 6

- **6.2.** CORRECT. A_1 has no algebraicity and least supports up to length 2 (Remark 2.24 of the note), so only coordinate equivalences up to length 2 (Lemma 1.40 (1)); hence BLin^eq_F(Q) = BLin_F(Q) for the orbits Q of length 2. W ≠ Ŵ for d = 2 (Remark 2.24), and BLin = Cog for length 1 (Corollary 3.27); Theorem 3.25 (which needs only no algebraicity) gives BLin_F(Q) ≠ Cog_F(Q) for some Q of length 2. The heading "The Ramsey hypothesis is needed" should be weakened (item 4 of Section 0): in A_1 twin rules exist and (P) fails (Section 4).
- **6.3.** CORRECT AFTER REPAIR. [Eva26], Corollary 1.5 (`scratchpad/dl/evans/evans.txt`, lines 162 to 165): for a field F, an ω-categorical Ramsey structure M, a sort W of M^eq, an FG-submodule V ≤ FW and x in FW \ V with support S, there is a G_(S)-invariant f : W -> F with f(V) = 0 and f(x) ≠ 0. The report needs it with G = G_S, and it argues that A with constants for S has a Ramsey age by [KPT], Theorem 4.8. That theorem is about homogeneous relational structures, and A with one unary predicate for each point of S is not homogeneous in general (for Ord and S = {0}, the map 1 -> -1 preserves the predicate and does not extend). Repair: by [Eva26], Section 1.3 (lines 275 to 279 and Theorem 1.7), the canonical structure of the closed group G_S is a Fraïssé structure with automorphism group G_S; it is ω-categorical, and its age is a rigid Ramsey class, since G_S is extremely amenable (Theorem 4.5 of the note). The orbit Q is a sort of it, and Cog_F(Q) is an FG_S-submodule. The rest of Section 6.3 (the equivalence with the dual form, and the sufficient condition) is correct.

## 4. Global checks

The question: does an argument of the report, unchanged, prove something known to be false? The results of Section 2 need only no algebraicity. Section 3 needs, besides, twin rules (Section 3.3 above). So I looked for non-Ramsey structures with twin rules among the known counterexamples.

### 4.1 Twin rules in two non-Ramsey structures

**Claim 1 (CHECKED by hand).** The structure A_1 = (A, R, <) of Remark 2.24 of the note has twin rules. Let z be outside a finite set S. For a finite D ⊇ S u {z}, let tau(D) be the set of points y outside D such that z < y, no point of D lies between z and y in <, and no point of D lies between z and y in the circular order, going forward from z. Then (t1) holds: all such y have the type of z over D \ {z}, together with z < y and R(z, y, d) for all d in D \ {z}; so tau(D) is one orbit of G_D (homogeneity), and it is not empty (the extension property; the age contains all finite sets with a linear order and a circular order). (t2) holds, since y has the type of z over D \ {z}. (t3) and (t4) are clear.

**Claim 2 (CHECKED by hand).** The structure (Q, E, <) with n dense classes and a generic order (entry 30 of Table 1.1 of the note, any n with 1 ≤ n ≤ ω) has twin rules: tau(D) is the set of points y of the class of z with z < y and no point of D between z and y. The checks are those of Example 4.11 of the current note (`eg:twin-rule`), with "of the class of z" added; the classes are dense, so tau(D) is not empty.

### 4.2 A_1: the pivot lemma agrees with the known counterexample

By Claim 1 and Section 3.3, Lemmas 3.1, 3.2 and 3.4 hold for A_1. In A_1 the minimal block of z over a non-empty finite set X is the orbit O_X(z): the group G_X induces on O_X(z) the two generic orders < and "the circular order cut at the gap of X that contains z", and the universal permutation is primitive. For S empty and Q the orbit of increasing pairs, the slices of a balanced vector are balanced vectors of an orbit of length 1 with only trivial invariant relations, so they are in Cog (Proposition 2.7). Hence the pivot lemma predicts: *every balanced vector of Q whose support has a pivot at position 1 or 2 lies in Cog_F(Q).*

The function phi of Remark 2.24 of the note vanishes on Cog_F(Q) (Lemma 3.21 of the note, applied to the non-zero equivariant subspace of the balanced vectors v with phi(v) = 0). So the prediction implies: phi(v) = 0 for every balanced v with a pivot.

- *By hand.* The vector t(a, b, c) - t(a', b, c') with t(x, y, w) = (y, w) - (x, w) + (x, y), (a, b, c) in R and (a', b, c') not in R, is balanced and has phi = 1. At position 1 a pivot y must satisfy R(y, b, c), R(y, c', b) and [R(y, c, c')] = [R(b, c, c')]; the first two conditions force the cyclic order (y, c', b, c), which gives R(b, c, c') and not R(y, c, c'). So there is no pivot at position 1; position 2 is symmetric. The same holds for the "odd square" (a, b) - (a, b') - (a', b) + (a', b') of `proof/02-gaps.md` (Section 1.3), where a, a' and b, b' alternate in the circular order: a and a' give different values of R(., b, b'), and b and b' give different values of R(., a, a'); so there is no pivot at either position.
- *By computation* (`examples/check11b_a1_pivot.rs`, Section 5.2): for random sets T of 5, 6 and 7 points of A_1, all balanced vectors on the pairs of T (over F_3, F_3, F_2): 129150 vectors. No vector with a pivot has phi ≠ 0. There are 69386 vectors with phi ≠ 0, and none of them has a pivot. phi never depends on the choice of the point p.

So A_1 does not contradict the report: in A_1 twin rules exist, and (P) fails exactly where Cog fails. This is a strong consistency test of Lemmas 3.2 and 3.4, on a structure where BLin ≠ Cog.

### 4.3 (Q, E, <): the argument of Theorem 3.6 applies to a non-Ramsey structure

**Claim 3 (PROVED here).** (Q, E, <) with n dense classes (1 ≤ n ≤ ω) has the pivot property (P) at position 1. *Proof.* The minimal block of z over a finite set X is the set of points of the class C of z with no point of X between z and them (as in Lemma 4.1 of the report, but all points of X count, since the classes are not convex). A step of R_1 keeps the first entry in its class and in its interval of (Q, <) cut out by S; so all first entries of a class c of Xi lie in one class C and one such interval J. All partners of a first entry z are larger than z. So the block of z over S u P(z) is the set of points of C between s and u(z), where s is the lower end of J and u(z) is the smallest point of S u P(z) above z. The intersection of these blocks contains the first entry z with the smallest u(z). ∎

With Claim 2, the proof of Theorem 3.6, unchanged except for the source of the twin rules, gives (MS^eq) for (Q, E, <) for every finite S, every S-orbit Q and every field. For n ≥ 2, (Q, E, <) is not Ramsey: for n = ω by [KPT], Theorem 6.4; for finite n, its automorphism group acts on the n classes as the symmetric group, so it fixes no point of a finite discrete space, and it is not extremely amenable. This is not a contradiction: no known result says that (MS^eq) fails for (Q, E, <). The known failures for (Q, E, <) concern W = Ŵ (Example 2.17 of the note) and W = W^eq for 3 ≤ n < ω (`proof/11a-imaginaries-d1.md`, Remark 4.5); by Remark 3.13 of that report, the second failure comes from the finite imaginary sort of the classes, not from a real orbit. A window computation agrees (Section 5.2): every basis vector of BLin^loc n Lin(Q_T) is a combination of window cogs, for n = 2 and 3 (m = 2 and 3) and for n = 5 (m = 2).

**Consequence for the report.** The Ramsey property is not the hypothesis that Theorem 3.6 needs; twin rules are. Section 6.2 should say "(MS^eq) can fail without the Ramsey hypothesis (A_1)", and it may add that A_1 has twin rules and fails (P), while (Q, E, <) has twin rules and (P), and satisfies (MS^eq) by Theorem 3.6. This also shows that (MS^eq) on real orbits is far from W = W^eq (as `proof/11a-imaginaries-d1.md`, Remark 3.13, says for m = 1).

### 4.4 The other arguments

- Section 2 needs only no algebraicity. Its conclusions for the non-Ramsey structures are true: for A_1 to A_4 (least supports up to length 1), Proposition 2.7 is Corollary 3.27 of the note; for (Q, E, <) with n = 3, (MS^eq) for length 1 agrees with `proof/11a-imaginaries-d1.md`, Remark 3.13.
- Lemma 5.0 and Remark 5.4 need an extremely amenable group; they are not applied to non-Ramsey structures.
- The square of A_3 in characteristic 2 (`proof/02-gaps.md`) has no pivot either: for a two-graph, R(a, b, b') + R(a', b, b') = R(a, a', b) + R(a, a', b') = 1 (mod 2), so the conditions of a pivot at position 1 contradict each other; position 2 is symmetric. (I assumed that the minimal blocks of A_3 over two points are the orbits; with smaller blocks a pivot is even harder to find.) I did not check A_2 and A_4.

## 5. Computations

All programs are in `experiments/local-coefficients/examples/`; build with `cargo build --release --example NAME` in `experiments/local-coefficients`.

### 5.1 Reruns of Section 7 of the report (`imaginary_main_step.rs`)

I reran every run of part 1 (13 lines of the table, all fields given there, and the run with EXTRA = 8 of the text) and every run of part 2 (16 runs of `cepat`, 8 runs of `permpat`, with the given `ONLY_KEY`). Every number (orbits, dim, certified, controls, parts without a pivot, random subsets without a pivot) agrees with the tables of the report. Examples:

| run | output (orbits; dim; certified; control; parts / without pivot; random subsets without pivot) |
|---|---|
| `ce 0 2 3 3 6 10 1` (F_2, F_3, Q) | 10; 120; 120; 120 / 0; 0; 0 |
| `crel 0 3 8 8 8 10 6 3` | 12; 29; 29; 48 / 0; 0; 0 |
| `ce 2 3 3 4 12 5 21 3` | 4; 8; 8; 3 / 0; 0; 0 |
| `crel 1 2 8 8 8 10 15 3` | 20; 30; 29 (one vector not certified, as the report says); 50 / 0 |
| `cepat`, NOISE 16, SEED 102 | 1; 11; 11; 0 / 0; 31 / 16; 50 of 50 |
| `permpat`, NOISE 80, SEED 92 | 1; 32; 32; 0 / 0; 52 / 18; 50 of 50 |

Each run takes at most a few seconds.

**Review of the program.** I read the whole program. The minimal blocks (`in_block`) agree with Lemmas 4.1 and 4.5 of the report and, for the superpositions, with the following description, which I checked: the block of z over X is the set of points of the class of z (for `ce`) or of the cone K_X(z) (for `crel`) with the same position as z relative to X in every extra order and the same adjacency to X (graph); the induced action is transitive on each order pattern of pairs, and every pattern is a twin pattern by genericity. The duo criterion is sound for these binary structures and for the C-relation (the tree on a u b is the tree on a with a cherry {a_j, b_j} at each a_j). The Xi-keys are correct for S empty: in `ce K`, one R_j-step moves a point inside its cell, and the cells of the free superposition are connected under such steps, so a class of Xi is the set of tuples of the orbit with the same sequence of classes; in `crel` the key is the tuple of cones (Lemma 4.6). The pivot test `common_point` is correct (density and genericity). One harmless imprecision: in `crel`, the key `tuple_type` ranks the depths of consecutive meets, so two isomorphic tuples (for example with meet depths 3, 1, 3 and 3, 1, 2) can get different keys. Then one orbit is split into several keys. Each key is a union of classes of Xi (an R_j-step keeps all meet depths), so the bases, the cogs and the controls are still correct.

### 5.2 New programs of this check

- `check11b_a1_pivot.rs` (Section 4.2). Command `check11b_a1_pivot N TRIALS SEED FIELD`. Results:

| N, trials, seed, field | balanced vectors | phi ≠ 0 | phi ≠ 0 with a pivot | phi = 0 with a pivot | phi = 0 without a pivot |
|---|---|---|---|---|---|
| 5, 200, 1, F_3 | 5200 | 2502 | **0** | 2698 | 0 |
| 6, 100, 2, F_3 | 72800 | 41796 | **0** | 25724 | 5280 |
| 7, 50, 3, F_2 | 51150 | 25088 | **0** | 17059 | 9003 |

phi never depended on the circular position of p.

- `check11b_qe_window.rs` (Section 4.3): window certificates for (Q, E, <) with n classes. Command `check11b_qe_window N_CLASSES M T EXTRA TRIALS SEED FIELD`. Every basis vector of BLin^loc n Lin(Q_T) is certified, the control never fails, and every support has a pivot at position 1:

| arguments | orbits | dim | certified | balanced vectors outside BLin^loc (in the span) |
|---|---|---|---|---|
| 3 2 7 10 10 1 3 | 12 | 30 | 30 | 25 (0) |
| 3 2 7 10 10 2 2 | 13 | 18 | 18 | 41 (0) |
| 2 2 8 10 10 3 q | 17 | 75 | 75 | 0 (0) |
| 5 2 8 12 10 4 3 | 12 | 14 | 14 | 94 (0) |
| 3 3 8 14 5 6 2 | 3 | 6 | 6 | 2 (0) |
| 3 3 9 12 5 7 3 | 7 | 6 | 6 | 10 (0) |
| 2 3 9 12 5 8 3 | 9 | 29 | 29 | 0 (0) |

- `check11b_key_lemma.rs` (Section 3.2): an exact test of Lemma 2.5 for S empty. It lists all invariant equivalence relations on each orbit of increasing m-tuples as sets of orbitals (with `src/primitive.rs`), computes R_1, ..., R_m as sets of orbitals, checks that each R_j is an equivalence relation, and checks that every relation other than equality contains some R_j. Results: (Q, E, <) with infinitely many classes, m = 1: 2 relations, m = 2: 13 relations (two orbits, with 55 and 19 orbitals); the universal permutation, m = 1: 1, m = 2: 6, m = 3: 42 relations. No failure. (The run for (Q, E, <) and m = 3 had not finished when this file was written; see the log at the end.)

### 5.3 (P) fails in the universal permutation: a hand example

Let Q be the orbit of the increasing 4-tuples whose ranks in the second order are 2, 4, 1, 3 (pattern 2413), so x_3 <_2 x_1 <_2 x_4 <_2 x_2. The structure has least supports, so the minimal blocks are the orbits and Q is one class of Xi. Let a and b be in Q with every entry of b below every entry of a in both orders. A pivot at position 1 must lie, in <_2, above a_3 and below b_4; at position 4, above a_1 and below b_2 in <_2; at position 2, above a_1 and below b_3 in <; at position 3, above a_2 and below b_4 in <. All four intervals are empty. So F = {a, b} has no pivot at any position, and (P) fails. This agrees with Remark 3.8 and the runs `permpat`.

## 6. Citations and numbering

### 6.1 Numbering of the note

The report uses the numbers of the note before commit f383918 (03:01 on 4 December), which added examples to Chapter 4. The labels in the report are correct. The current numbers are:

| report | label | current number |
|---|---|---|
| Lemma 4.6 | `lem:fixed-classes` | Lemma 4.6 |
| Lemma 4.7 | `lem:support` | Lemma 4.8 |
| Lemma 4.10 | `lem:twin-rule-exists` | Lemma 4.13 |
| Lemma 4.11 | `lem:twin-rule-pairs` | Lemma 4.14 |
| Lemma 4.12 | `lem:twin-rule-cogs` | Lemma 4.15 |
| Lemma 4.13 | `lem:generic-slice-replacement` | Lemma 4.16 |
| Theorem 4.14 | `thm:ramsey-main` | Theorem 4.18 |

The definition of a twin rule is now Definition 4.10 (`defn:twin-rule`). The numbers of Chapters 1 to 3 and of Theorem 4.5 and Convention 4.2 did not change. The statements and proofs of the cited lemmas did not change in substance (Section 1).

### 6.2 Citations

- [KPT]: the text before Theorem 6.6 (Fraïssé limit of the convexly ordered equivalence relations is (Q^2, E, <_lex)), Theorem 6.6, Lemma 6.7 (i) to (iii) and Corollary 6.8 are as cited (`scratchpad/dl/kpt/kpt.txt`, lines 1325 to 1384). Theorem 6.4 ((Q, E, <) is not Ramsey) and Theorem 6.5 (Pestov) are also there.
- [Bod12], Example 8.1.8 (`scratchpad/dl/bod/bod.txt`, lines 7110 to 7124): the class of finite substructures of the binary branching C-relation, expanded by a compatible order, is a Ramsey class, "from more general results by Milliken (Theorem 4.3 in [163]) ... shown explicitly in [49]"; [49] is Bodirsky and Piguet, *Finite trees are Ramsey with respect to topological embeddings* (line 13053). The axioms (C1) to (C4) are in Section 4.1 (lines 4162 to 4167). CORRECT.
- [B14], Theorem 1.3 (free superposition of strong amalgamation Ramsey classes), Corollary 1.8 (~C ∧ G is Ramsey, ~C the convexly ordered binary branching C-relations) and the list on page 2 are as cited (`scratchpad/agents/dl-bodirsky/bodirsky.txt`). CORRECT.
- [Eva26], Corollary 1.5: as cited, with the repair of Section 3.6.
- [BPT13], Lemma 13 (an open subgroup of an extremely amenable group is extremely amenable): I read it in `scratchpad/dl/bpt/bpt.txt`, line 381. CORRECT.

---

## Log

- Run 1: read the report and the note; checked Sections 1 to 6 of the report; reran all runs of Section 7; wrote and ran `check11b_a1_pivot.rs`, `check11b_qe_window.rs` and `check11b_key_lemma.rs`.
- The run `check11b_key_lemma equivalence 3` ((Q, E, <) with infinitely many classes, m = 3) did not finish within the session (more than 7 minutes of processor time on a loaded machine; the closure of sets of orbitals of triples is expensive). The finished runs (Section 5.2) cover m ≤ 2 for (Q, E, <) and m ≤ 3 for the universal permutation. The proof of Lemma 2.5 does not depend on these runs.
