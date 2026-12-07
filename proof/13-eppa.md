# 13. EPPA in place of Ramsey: synthesis of the reports 13a to 13d

Status of this file: run 1, complete.

This file judges and combines four reports and their checks. All eight files exist:
[13a] `proof/13a-eppa-method.md` with `proof/13a-eppa-method-check.md`;
[13b] `proof/13b-eppa-counterexamples.md` with `proof/13b-eppa-counterexamples-check.md`;
[13c] `proof/13c-eppa-ramsey-literature.md` with `proof/13c-eppa-ramsey-literature-check.md`;
[13d] `proof/13d-eppa-computations.md` with `proof/13d-eppa-computations-check.md`.
No check finds a false main result. The checks require small repairs, which Section 3 applies here. Section 4 adds one new result (Proposition J1): reading (R2) with refined coefficients fails in every positive characteristic. I did not edit the reports or `experiment.tex`, and I ran no git command that changes the repository.

**Notation.** G = Aut(A), G_X = Aut(A/X). (H1) = no algebraicity. (LS) = least supports for every length. EA = extremely amenable. T is the generic two-graph. T_p is the generic Z/p-two-graph: its relation is an alternating function c from ordered triples to Z/p that satisfies the cocycle equation ([13b], Section 3); T_2 = T. T_p^< is T_p with an independent generic linear order; A_3 = T^<. Reading (R1): A has a linear order, and the reduct A⁻ without the order has an EPPA age; W and Ŵ are those of the note. Reading (R2): A has no order, Age(A) has EPPA, and W ⊆ Lin_F binom(A, d) is G-equivariant. In (R2) there are two local closures: the coarse closure Ŵ^c (orbits of pairs a ⊇ b of sets, as in the task) and the refined closure Ŵ^r ([13a], Definition 5.2: orbits of pairs (a, b̄), where b̄ is an enumeration of b).

**Status words** as in the task. In the tables, the column "check" gives the verdict of the check file: "ok" means correct, "ok+R" means correct after the repair named in Section 3.

---

## 0. Answers

**Q1 (Ramsey replaced by EPPA).**
1. The setting of the note never has EPPA (E1). Under EPPA every G_X is amenable but never EA (E3); EA must be replaced by averages over finite groups, so the characteristic matters.
2. Over characteristic 0, reading (R2) with refined local coefficients works if twin rules exist (E25).
3. Over characteristic 0, reading (R1) is OPEN in these reports (later progress: Section 6, item 1).
4. Over every characteristic p > 0 both readings fail: T_p^< at d = 2 for (R1) (E16), and T_p at d = p for (R2) (Proposition J1).
5. The coarse local coefficients of the task give a false statement in every characteristic (E22).

**Q2 (does a generic order on an EPPA structure give a Ramsey structure?).**
1. No. T has EPPA, and its generic ordering A_3 is not Ramsey ([EHKN], Corollary 7.2; short proof in Section 2.2).
2. A_3 has (H1) and (LS), so it is a counterexample inside the setting of `cor:ramsey-main`.
3. More counterexamples: every T_p^<, E_n (2 ≤ n ≤ ω), the n-partite and semigeneric tournaments, some bipartite metrically homogeneous graphs (E31).
4. The answer is yes for free amalgamation classes ([EHN], Theorem 1.2).
5. The literature asks instead for a precompact Ramsey expansion ([HKN-E], Conjecture 1.7; OPEN).

---

## 1. Claims

Places: "a Cor. 3.4" means [13a], Corollary 3.4; "a 3.4" means [13a], Section 3.4; similarly for b, c, d. "J" refers to Section 4 of this file.

### 1.1 The observations of the main session

| id | observation | verdict | place | check |
|---|---|---|---|---|
| O1 | no class with a linear order and a two-point member has EPPA | FALSE as stated: the age of ({0, 1}; <, P) with P = {0} has EPPA, because every partial isomorphism of a member is a partial identity. It is true if two points have isomorphic one-point substructures, so for every infinite structure with finitely many relations (E1). | a 1.1; b Rmk 1.1; c Lemma 1.11 | ok; c: ok+R (c-R4) |
| O2 | EPPA iff Aut is the closure of an increasing chain of compact subgroups; amenable, not necessarily EA | CITED ([KR] Prop. 6.4; `13a-kr/kr.txt`, lines 1577 to 1595, which I reread). More holds: under EPPA and (H1), no G_X with X ≠ A is EA (E3). | a 2.1 to 2.4 | ok |
| O3 | Step 4 survives in characteristic 0 by averaging | PROVED (E5, re-derived in Section 2.3). In characteristic p the condition (C_F) suffices (E6). | a 3.2, 3.3 | ok+R (a-R3) |
| O4 | (N, E) with two classes refutes `lem:fixed-classes` in characteristic 2 and has no least supports | PROVED. Also, (H1) and (LS) exclude every proper open subgroup of finite index of G_X, so this mechanism never occurs under (LS). | a Ex. 3.8; b Lemma 2.3 | ok |
| O5 | T has EPPA (Evans, Hubička, Konečný, Li); A_3 has (H1) and (LS) up to length 2 | The fourth author is Nešetřil, not Li (CITED: title page of `ehkn/ehkn.txt` and the arXiv metadata). A_3 has (LS) for every length: PROVED ([09] Prop. 4.1, checked in `09-check-2.md`; [13b] Prop. 3.5, checked). | a 1.4; b 3.5; c 0 | ok |
| O6 | T without order, F_2, d = 2: W = ker φ ∩ ker ∂ and Ŵ = ker ∂ | PROVED (for d = 2 the coarse and refined closures agree); COMPUTED. It is the case p = 2 of Proposition J1. | a Ex. 3.7, 5.13; b Thm 6.3; d D2 | ok (three checks) |
| O7 | explicit twin rules for many EPPA structures; `lem:twin-rule-exists` needs a fixed point | PROVED for every listed structure. For binary structures with (H1) no fixed point is needed: every element of L(S, z) is a twin rule. | a 4.2 to 4.5 | ok |
| O8 | (N, E) with n ≥ 2 infinite classes has EPPA; (Q, E, <) is not Ramsey | PROVED. EPPA: witnesses with classes of equal size. Not Ramsey: the argument of [KPT] Thm 6.4. | b 8; c Prop. 2.2, Cor. 2.3; d Lemma 4.1 | ok |

### 1.2 General facts on EPPA

| id | claim | status | place | check |
|---|---|---|---|---|
| E1 | Let K be a class of finite ordered structures. If some B ∈ K has two points with isomorphic one-point substructures, K has no EPPA. So an infinite structure with finitely many relations and a linear order never has an EPPA age. | PROVED | a Lemma 1.1, Cor. 1.2 | ok |
| E2 | If Aut(A) preserves a linear order, its compact subgroups and its elements of finite order are trivial. | PROVED | a Lemma 1.3; c Lemma 1.12 | ok |
| E3 | EPPA gives in every G_X a chain of compact subgroups with dense union, so G_X is amenable. An EA closed subgroup of Sym(A) preserves a linear order. Hence under (H1) no G_X with X ≠ A is EA. | PROVED | a Lemma 2.2, Cor. 2.3, Lemma 2.4 | ok+R (a-N2) |
| E4 | Coherent EPPA gives a dense locally finite subgroup of every G_X; the two-graphs have coherent EPPA. Whether plain EPPA gives one is OPEN. | PROVED for G_X; CITED ([SS] Prop. 5.1; [BHK] Thm 1.1, statement only) | a 2.3 | ok+R (a-R2) |

### 1.3 Step 4 (`lem:fixed-classes`) and Step 2 (twin rules)

| id | claim | status | place | check |
|---|---|---|---|---|
| E5 | EPPA and char F = 0 give the conclusion of `lem:fixed-classes` for every finite X and every G_X-orbit of tuples or of finite sets. | PROVED (Section 2.3) | a Cor. 3.4 | ok |
| E6 | In characteristic p, condition (C_F) suffices. An element that permutes the entries of a tuple by a permutation of order divisible by p blocks (C_F). | PROVED | a Thm 3.3, Cor. 3.5 | ok+R (a-R3, a-N1) |
| E7 | The conclusion of `lem:fixed-classes` fails in characteristic 2 for the pure set on injective pairs and for T on 2-sets. Both structures have EPPA, (H1) and (LS). | PROVED; COMPUTED | a Ex. 3.6, 3.7 | ok |
| E8 | Amenability gives only v in the ℓ¹-closure of J(v). The exact conclusion from amenability alone is OPEN. | PROVED / OPEN | a Prop. 3.9 | ok |
| E9 | Binary structures with (H1) and structures with free twins (free amalgamation classes, Forb_h classes, T_p, the pure set) have twin rules. Free amalgamation classes and T_p have (H1) and (LS). | PROVED | a Lemmas 4.2, 4.4 to 4.7, a 6.4; b Prop. 3.5; J 4.1 | ok |
| E10 | The natural rule of a stationary independence relation satisfies (t1), (t2) and (t4); (t3) fails for M_δ with δ ≥ 3. | PROVED (the SIR axioms for M_δ by analogy with [TZ]) | a Lemmas 4.8, 4.9 | ok |
| E11 | R^± (the random graph up to complementation) has no twin rule, no (LS) and no EPPA. | PROVED; EPPA part CITED ([BHK] Thm 1.1, statement only) | a Prop. 4.10 | ok |
| E12 | EPPA, (H1), (LS) and finitely many relations imply that twin rules exist. | OPEN | a 4.7 | ok |

### 1.4 Reading (R1)

| id | claim | status | place | check |
|---|---|---|---|---|
| E13 | The averaging of E5 gives nothing inside G_S, by E2. Whether another argument gives Step 4 in characteristic 0 is OPEN. | PROVED / OPEN | a 1.4 | ok+R (a-R1) |
| E14 | For every finite abelian Γ, the class of finite Γ-two-graphs has EPPA. | PROVED; COMPUTED (p = 2, 3, 5; independent brute force in the check) | b Thm 3.4 | ok |
| E15 | T_p^< has (H1) and (LS) for every length, its age is not Ramsey, G_X is EA for every non-empty X, and explicit twin rules exist. | PROVED | b Props. 3.5, 3.6, 3.8, Lemma 3.7 | ok+R (b-R3) |
| E16 | **(R1) fails over every field of characteristic p > 0**: for T_p^< and d = 2, some W satisfies W ≠ Ŵ. | PROVED (the cocycle mechanism of [R] Thm 2.5) | b Thm 4.1 | ok |
| E17 | For T_p^<, only Step 4 with S = ∅ fails; BLin_F(Q) = Cog_F(Q) for every non-empty S. | PROVED | b Thm 4.3 | ok (b-R6 optional) |
| E18 | A_3 over fields of characteristic ≠ 2: W = Ŵ for d ≤ 2. | PROVED, with `cor:ramsey-main` for the random ordered graph | b Prop. 4.2 | ok |
| E19 | Characteristic 0: for the generic ordering of an EPPA structure, every invariant cocycle is an invariant coboundary. So the cocycle mechanism gives no counterexample. | PROVED over Q; over every field of characteristic 0 by b-R2 | b Thm 5.1 | ok+R (b-R2) |
| E20 | (R1) over fields of characteristic 0. | OPEN in 13a to 13d (Section 6, item 1) | b 5; a 1.4 | ok |

### 1.5 Reading (R2)

| id | claim | status | place | check |
|---|---|---|---|---|
| E21 | Besides `thm:kpt`, `lem:fixed-classes` and `lem:twin-rule-exists`, only `lem:extraction` uses the order in an essential way. | PROVED (by inspection) | a 5.1, Lemma 5.4 | ok |
| E22 | The coarse closure gives a false statement: the random graph at d = 3 over every field; the random graph at d = 4 and T_3 at d = 3 over every field of characteristic ≠ 2. | PROVED; COMPUTED | a Prop. 5.1; b Props. 6.5, 6.6; d D4, D5 | ok+R (b-R8) |
| E23 | W ⊆ Ŵ^r ⊆ Ŵ^c; if A has a linear order, both closures equal the Ŵ of the note. | PROVED | a Lemmas 1.4, 5.3 | ok |
| E24 | For injective tuples, the reconstruction needs \|Σ_Q\| ≠ 0 in F (the pure set in characteristic 2 shows this); the passage from tuples to sets needs \|Aut(A\|c)\| ≠ 0 in F. | PROVED | a Props. 5.8, 5.10, Ex. 5.9 | ok |
| E25 | **If char F = 0, Age(A) has EPPA, A has (H1) and (LS), and twin rules exist, then W = Ŵ^r for every d and every W.** Examples: the pure set, the random graph, free amalgamation classes in a finite language, T_p. | PROVED | a Thm 5.11, Cor. 5.12 | ok; also re-proved in 15b |
| E26 | (R2), refined, fails in characteristic 2: T at d = 2 (O6) and at d = 3; the random graph and the random K_n-free graphs at d = 3. | PROVED (T at d = 2; graphs at d = 3); COMPUTED (T at d = 3) | a Ex. 5.13; d Prop. 5.1, D14 | ok+R (d-R3, d-R4) |
| E27 | Tuple reading (R2'): T_p fails at d = 2 over F_p. | PROVED | b Prop. 6.8 | ok+R (b-R4) |
| E28 | (R2), refined, over characteristic p > 2. | Reports: OPEN. Now **FALSE in general**: T_p fails at d = p in every characteristic p (Prop. J1). For d < p it is OPEN. | a 5.6; J Prop. J1 | (not checked) |
| E29 | No failure was found over F_3 and F_5 for the pure set (d ≤ 4), the random graph (d ≤ 4), the K_3-free graph and the 3-hypergraph (d ≤ 3), T (d ≤ 3); also T_3 over F_3 at d = 2. | COMPUTED | d D3, D10, D13 to D15, D18; J 4.3 | ok+R (d-R5 to d-R9) |
| E30 | (N, E) with infinitely many infinite classes: EPPA, no (LS), and W ≠ Ŵ already at d = 1. | PROVED; COMPUTED | d Lemma 4.1 | ok |

### 1.6 Question Q2

| id | claim | status | place | check |
|---|---|---|---|---|
| E31 | **A_3 is not Ramsey**, and its reduct T has EPPA. More EPPA structures with a non-Ramsey generic ordering: every T_p^<; E_n and the complete n-partite graphs (2 ≤ n ≤ ω); the generic n-partite and the semigeneric tournaments; the bipartite, non-antipodal, not tree-like metrically homogeneous graphs. In all these except T_p^< the obstruction is an invariant equivalence relation on points, and the generic ordering has no (LS). | PROVED (Section 2.2 for A_3); EPPA CITED ([EHKN] Thm 1.1, line 37; [HJKS] Thms 1.1, 1.2; [ABWH+] Thm 1.2 (2b)); [EHKN] Cor. 7.2 (line 546) CITED | b Prop. 3.6; c Prop. 2.5, Thm 2.9, Cor. 4.4 | ok |
| E32 | A generic order exists if and only if the age has strong amalgamation. | CITED ([KPT] Props. 5.2, 5.3) | c Lemma 1.5 | ok |
| E33 | Positive cases: free amalgamation classes, metric spaces, the primitive metrically homogeneous graphs. One hypothesis (a locally finite automorphism-preserving subclass of a free amalgamation class) gives both EPPA and Ramsey free orderings. | CITED | c 3, Thm 4.5 | ok+R (c-R3) |
| E34 | If A^< is Ramsey, then Aut(A^<) fixes a point in every compact Aut(A)-flow, so every Aut(A^<)-invariant F_2-cocycle is an invariant coboundary. EPPA and a Ramsey generic ordering both imply that Aut(A) is amenable. | PROVED from [KPT] Thms 4.8, 7.5 (i) | c Props. 4.1, 4.6 | ok |
| E35 | Free orderings have the ordering property iff all one-point structures of the class are isomorphic ([EHN] Prop. 3.1). The claim that "no unary relations" suffices is FALSE (one binary relation with loops). | CITED; the FALSE part is refuted in the check (part (E)) | c 3.1 (4) | ok+R (c-R2) |
| E36 | Conjecture 1.7 of [HKN-E]: every strong amalgamation class with EPPA has a precompact Ramsey expansion. | OPEN; [HK26] Conj. 8.1 names a wrong source | c 3.3 | ok |

### 1.7 New in this file

| id | claim | status | place |
|---|---|---|---|
| J1 | For every prime p and every field F of characteristic p, T_p (EPPA, (H1), (LS), twin rules) has a G-equivariant W ⊆ Lin_F binom(T_p, p) with W ≠ Ŵ^r. For p = 2 this is O6. | PROVED; COMPUTED (p = 3 by two programs; the witness for p = 2, 3, 5, 7) | Section 4 |
| J2 | T_3, d = 2, refined: no failure over F_3, F_2, Q. | COMPUTED | Section 4.3 |

---

## 2. Disagreements and own verification

### 2.1 Disagreements between the reports

1. **Observation O1.** [13b] (Remark 1.1) and [13c] (Lemma 1.11) call O1 correct; [13a] calls it false. The literal statement is false (O1 row). The proofs of [13b] and [13c] are correct for infinite structures with finitely many relations, where two points with the same 1-type exist. Verdict: E1.
2. **Reading (R1).** [13a] (Section 6.1) says "negative". [13b] says "negative in every positive characteristic, open in characteristic 0". All known failures are in characteristic p (E16), and [13b] Theorem 5.1 excludes the cocycle mechanism in characteristic 0. Verdict: negative for p > 0, OPEN for characteristic 0 (a-R1, b-R5).
3. **"The failing step is `lem:fixed-classes`" in (R2).** [13d] says this for every failure. It is proved only for O6 ([13b] Prop. 6.4) and for [13d] Proposition 5.1 (Remark 5.3). For the other failures in characteristic 2, the passage from tuples to sets also needs \|Aut(A\|c)\| ≠ 0 in F (E24), and \|Aut(A\|c)\| = 2 for a 2-set c. Verdict: d-R3, d-R4.
4. **EPPA citations.** [13d] D20 cites [SS] Corollary 1.9 for EPPA. I checked `13a-ss/ss.txt`: Corollary 1.9 (line 166) is about the automorphism group; EPPA for free amalgamation classes is Corollary 4.6 (lines 1070 to 1071), or Corollary 1.9 with Proposition 5.3 (line 1165), as [13a] cites. Verdict: d-R1, d-R2.
5. **(R2) in characteristic p > 2.** [13a] (C51) leaves it OPEN, and [13d] finds no failure over F_3 and F_5. Neither report tested T_p over F_p for sets. Proposition J1 shows that (R2) fails there at d = p.

No computation is disputed: each check reran the author's commands with identical output, and each independent program agrees with the author.

### 2.2 Q2: a short proof that A_3 is not Ramsey

*Idea.* A graph that presents T and is fixed by Aut(A_3) is constant, and a constant graph does not present T.

Let X be the set of graphs e on T with R = δe, where δe(x, y, z) = e(x, y) + e(x, z) + e(y, z) mod 2. X is closed in 2^(pairs), so it is compact, and Aut(T) acts continuously on it. X is not empty: for a point o, the graph e with e(o, y) = 0 and e(y, z) = [R(o, y, z)] lies in X, by the two-graph condition on the 4-sets {o, x, y, z}. Suppose that the age of A_3 is a Ramsey class. Then Aut(A_3) is EA ([KPT] Thm 4.8; A_3 is an ordered Fraïssé structure), so it fixes some e ∈ X. Aut(A_3) has one orbit on increasing pairs, since R is a relation on 3-sets and the order is generic and independent. So e is constant, and R = δe contains all triples or none. This is false for T. ∎

This is the argument of [13c] Proposition 4.1 and Remark 4.3. The obstruction is an F_2-cocycle that is not an invariant coboundary; this is why it matches the failure of W = Ŵ for A_3 in characteristic 2.

### 2.3 Step 4 in characteristic 0 (re-derivation of [13a] Corollary 3.4)

*Idea.* EPPA puts the finite support of v into one finite orbit of a group with finite orbits, and the average over the finite group induced on this orbit kills v.

Let Γ = G_X, let Q be a Γ-orbit, let U ⊆ Lin_F Q be Γ-invariant, and let v satisfy Σ v = 0 and π(v) − v ∈ U for all π ∈ Γ. Let supp(v) = {a_0, ..., a_r}, and choose g_j ∈ Γ with g_j(a_0) = a_j. By [13a] Lemma 2.2 (EPPA applied along an increasing chain of finite sets), there are f_j ∈ Γ that agree with g_j on X ∪ a_0 and generate a group H with finite orbits. The orbit O = H·a_0 contains supp(v). Let P be the finite group of permutations that H induces on O, and for x ∈ P choose h_x ∈ H that induces x. Since P is transitive on O, Σ_(x ∈ P) x(v) = (|P|/|O|)(Σ v)(Σ_(b ∈ O) b) = 0. So |P|·v = Σ_x (v − h_x(v)) ∈ U. In characteristic 0, |P| ≠ 0, so v ∈ U. ∎

In characteristic p the last step needs p ∤ |P|. In reading (R1), G_X has no non-trivial compact subgroup (E2), so this argument does not apply there.

---

## 3. Repairs required by the checks (applied in this file)

The statements of Section 1 already use the repaired forms. "a-R1" is Repair 1 of the check of [13a], and so on.

- **a-R1.** (R1) is negative in characteristic 2 (by [13b], in every characteristic p) and OPEN in characteristic 0. [13a] Section 1.4 excludes only the averaging method. (E13, E20.)
- **a-R2.** In the stabiliser version of [SS] Prop. 5.1, start with H_0 = {id}, not with Aut(A_0), and enumerate only the partial isomorphisms that fix X pointwise. (E4.)
- **a-R3.** In the proof of [13a] Thm 3.3, apply Lemma 3.2 to the group P_O that P induces on O; its order divides |P|. (E6.)
- **a-N1, a-N2, a-N3.** Corollary 3.5 (2) is for injective tuples. The compactness in Corollary 2.3 comes from the last paragraph of the proof of Lemma 2.2. [13b] Theorem 5.1 is over Q (b-R2 extends it).
- **b-R1.** Orbit-size lemma ([13b] Lemma 3.9): the group must be transitive on the injective pairs of Y, and c must be non-constant on the triples of Y (p = 2) or non-zero on Y (p odd).
- **b-R2.** [13b] Thm 5.1 extends from Q to every field of characteristic 0: the invariant cocycles and coboundaries are the solutions and images of finite linear systems with rational coefficients.
- **b-R3.** In [13b] Lemma 3.7 the cocycle equation must also be checked on the 4-sets (y, a, b, b'); they are copies of (z, a, b, b').
- **b-R4.** In [13b] Prop. 6.8 the coefficient for m = 2 is (v(x, y), v(y, x)); Step 5 covers it.
- **b-R5.** In the summary of [13b], Q1 (R1) is negative only over fields of positive characteristic.
- **b-R6 (optional).** For S = ∅ and char F ≠ p, Step 4 for T_p^< is open in general; for A_3 and m ≤ 2 it holds.
- **b-R7.** The condition "orbit sizes prime to p" fails for compact subgroups of Aut(T_p), the reduct; Aut(T_p^<) has no non-trivial compact subgroup.
- **b-R8.** "Canonical orientation" in [13b] Section 6.3 means a fixed G-invariant orientation, unique up to one global reversal.
- **c-R1.** In [13c] Lemma 5.2, the triple {1, 2, 3} separates (1, 3, 2, 4) from <, and the triple {1, 2, 4} separates it from the reverse order.
- **c-R2.** The ordering property of free orderings holds iff all one-point structures are isomorphic ([EHN] Prop. 3.1). (E35.)
- **c-R3.** [13c] Thm 4.5 needs the bridge between [HK26] Def. 6.14 and [HKN-E] Def. 11.2 (given in the check). The failure for E_ω follows by contraposition with [13c] Cor. 2.3.
- **c-R4.** O1 holds in the form E1, not literally.
- **c-R5.** In [13c] Section 2.4, "K^< is not Ramsey" needs the joint embedding property of K^<. It holds when Aut(A) has no finite orbit on points (P. M. Neumann's lemma; standard, not in the downloads).
- **c-R6.** For ultrametric spaces, use some λ ∈ S that is not the largest element of S. [Kon-BC] is not claimed to be the first source.
- **c-R7 to c-R9 (optional).** The citation for row 26; the published proof [HN] Thm 4.12 for row 34; the qualifiers "bipartite, non-antipodal, not tree-like"; the status words of the cited reports, which are now checked.
- **d-R1, d-R2.** EPPA citations: [SS] Cor. 4.6 for free amalgamation classes; EPPA of the pure set is trivial.
- **d-R3, d-R4.** "`lem:fixed-classes` fails at X = ∅" is proved only for O6 and [13d] Prop. 5.1.
- **d-R5, d-R6, d-R9.** The scope of the samples: which fields and which generator sizes were run.
- **d-R7.** Over Q only generators with coefficients 0, ±1 were run.
- **d-R8.** A switching move changes the count by a combination of local coefficients that vanishes on the subspace (deg_v(x), or α_v(p, q) + α_v(q, p)), not by twice a local coefficient.

---

## 4. New result: (R2) fails at d = p in characteristic p

### 4.1 Statement

Let p be a prime and F a field of characteristic p. Let T_p be the generic Z/p-two-graph, with relation c. Let Q_0 be the set of p-subsets a of T_p with c = 0 on all triples of a, and let Z_0 = {v ∈ Lin_F Q_0 : deg_x(v) = 0 for every point x}, where deg_x(v) = Σ_(a ∋ x) v(a).

**Proposition J1. PROVED.** There is a G-invariant linear map Φ: Z_0 → F such that W = Z_0 ∩ ker Φ is a G-equivariant subspace of Lin_F binom(T_p, p) with W ≠ Ŵ^r (and so W ≠ Ŵ^c). Age(T_p) has EPPA ([13b] Thm 3.4), T_p has (H1) and (LS) ([13b] Prop. 3.5), and T_p has twin rules (E9). For p = 2, W is the subspace of O6.

(Twin rules: T_p has free twins in the sense of [13a] Definition 4.3. In B(D, z) put c(∗, x, y) = c(z, x, y) and c(∗, z, x) = 0 for x, y ∈ D ∖ {z}. The 4-sets (∗, x, y, w) are copies of (z, x, y, w), and on (∗, z, x, y) the cocycle equation reads c(z, x, y) − c(z, x, y) + 0 − 0 = 0. So [13a] Lemma 4.4 applies; this is [13a] Section 6.4.)

The proof has four steps. Lemma 4.1 defines Φ from a presentation of c and shows that it does not depend on the presentation. Lemma 4.2 computes Ŵ^r = Z_0. Lemma 4.3 gives a vector u ∈ Z_0 with Φ(u) ≠ 0. Then u ∈ Ŵ^r ∖ W.

### 4.2 Proof

*Presentations.* A presentation of c is an antisymmetric function e on ordered pairs with values in Z/p such that c = δe, where δe(x, y, z) = e(y, z) − e(x, z) + e(x, y). A presentation exists: fix a point o, and put e(o, x) = 0 and e(x, y) = c(o, x, y) for x, y ≠ o; the cocycle equation on (o, x, y, z) gives δe = c. If e and e' are presentations, then δ(e' − e) = 0, and the cocycle equation on (o, x, y) gives e'(x, y) − e(x, y) = s(y) − s(x) with s(x) = e'(o, x) − e(o, x).

*The function H.* Let a ∈ Q_0. Since δe = 0 on a, there is φ_a: a → Z/p with e(x, y) = φ_a(y) − φ_a(x) for x, y ∈ a (put φ_a(x) = e(a_0, x) for a fixed a_0 ∈ a); φ_a is unique up to an additive constant. Put H_e(a) = Σ_(x ∈ a) φ_a(x). A constant k changes this sum by p·k = 0, so H_e(a) is well defined.

**Lemma 4.1.** Let Φ_e(v) = Σ_a v(a) H_e(a) for v ∈ Z_0. Then Φ_e does not depend on the presentation e, and Φ = Φ_e is G-invariant.

*Proof.* Let e' = e + δs as above. Then φ'_a = φ_a + s on a, so H_(e')(a) = H_e(a) + Σ_(x ∈ a) s(x). Hence Φ_(e')(v) − Φ_e(v) = Σ_x s(x) deg_x(v) = 0 for v ∈ Z_0. Let π ∈ G. The function e^π(x, y) = e(πx, πy) is a presentation of c, since π preserves c. So Φ_e(πv) = Σ_b v(b) H_e(πb) = Σ_b v(b) H_(e^π)(b) = Φ_(e^π)(v) = Φ_e(v). ∎

So W = Z_0 ∩ ker Φ is G-invariant. For a (p + 1)-set Y with c = 0 on Y, let g_Y be the sum of the p-subsets of Y. Then deg_x(g_Y) = p = 0 for x ∈ Y, and Φ(g_Y) = Σ_(t ⊆ Y) Σ_(x ∈ t) φ_Y(x) = p Σ_(x ∈ Y) φ_Y(x) = 0. So g_Y ∈ W.

**Lemma 4.2.** Ŵ^r = Z_0.

*Proof.* Every permutation of a ∈ Q_0 preserves c = 0, so by homogeneity, for each orbit of injective m-tuples b̄ there is at most one orbit Ψ_0 of pairs (a, b̄) with a ∈ Q_0 and set(b̄) ⊆ a. Since W ⊆ Lin_F Q_0, the coordinates of the refined coefficients of W at the other orbits Ψ are 0; every v ∈ Lin_F Q_0 also satisfies these conditions. At Ψ_0 the coordinate is Σ_(a ∈ Q_0, a ⊇ b) v(a). We compute E at Ψ_0 with g_Y ∈ W, for b̄ inside Y:
- m = p: the coordinate is v(a), and g_Y gives 1. So E = F. No condition.
- 2 ≤ m ≤ p − 1: g_Y gives the number of p-subsets of Y that contain b, which is p + 1 − m ≠ 0 in F. So E = F. No condition.
- m = 1: the coordinate is deg_x(v). It is 0 on W ⊆ Z_0, so E = 0. Condition: deg_x(v) = 0.
- m = 0: the coordinate is Σ_(a ∈ Q_0) v(a), and g_Y gives p + 1 = 1. So E = F. No condition.
Hence Ŵ^r = {v ∈ Lin_F Q_0 : deg_x(v) = 0 for all x} = Z_0. ∎

**Lemma 4.3.** Some u ∈ Z_0 satisfies Φ(u) = 1.

*Proof.* Let K = b_0 ∪ b_1 ∪ {k} with |b_0| = |b_1| = p − 1, and let z be one more point. Let e(y, z) = 1 = −e(z, y) for y ∈ b_1, and e = 0 on all other pairs. The finite Z/p-two-graph δe embeds into T_p; we identify K ∪ {z} with its image. Some global presentation agrees with e on K ∪ {z}: if e_g is a global presentation, then e_g − e = δs on K ∪ {z} for some s, and e_g − δs' is a presentation that agrees with e there, where s' extends s by 0. By Lemma 4.1 we may compute Φ with it. Every p-subset of K lies in Q_0 and has H = 0. The sets b_0 ∪ {z} and b_1 ∪ {z} lie in Q_0, with H(b_0 ∪ {z}) = 0 and H(b_1 ∪ {z}) = 1 (φ = 0 on b_1 and φ(z) = 1). Write b_0 = {x_1, ..., x_(p−1)} and b_1 = {y_1, ..., y_(p−1)}, and choose (p − 1)-sets C_i ⊆ K ∖ {x_i, y_i}; they exist since |K| − 2 = 2p − 3 ≥ p − 1. Let

u = (b_1 ∪ {z}) − (b_0 ∪ {z}) + Σ_i [(C_i ∪ {x_i}) − (C_i ∪ {y_i})].

The first two terms have degree 0 at z, +1 at each y_i and −1 at each x_i; the sum over i has degree +1 at each x_i and −1 at each y_i. So u ∈ Z_0, and Φ(u) = 1 − 0 + 0 = 1. ∎

*Proof of Proposition J1.* By Lemmas 4.2 and 4.3, u ∈ Ŵ^r, and u ∉ W since Φ(u) ≠ 0. Since Ŵ^r ⊆ Ŵ^c ([13a] Lemma 5.3), also u ∈ Ŵ^c. For p = 2, every 2-set lies in Q_0, H(a) = e(a) is the edge indicator of the presentation graph, Z_0 = ker ∂, and Φ is the edge count modulo 2; this is the subspace W of O6 ([13d] D2). ∎

*Remarks.* (1) The construction uses d = p: for a ∈ Q_0 we have \|Aut(T_p\|a)\| = p!, which is 0 in F, so [13a] Proposition 5.10 does not apply. (2) Over fields of characteristic 0 there is no such Φ, since H is defined only modulo p; this agrees with E25. (3) Q_0 is one G-orbit (homogeneity), V = Z_0 ∩ {Σ v = 0} is G-invariant and lies in the sum-zero space of Lin_F Q_0, and the witness u of Lemma 4.3 has Σ u = 0. So Φ is a non-zero G-invariant function on V, and by [13a] Lemma 3.1 (iv) (checked) the conclusion of `lem:fixed-classes` fails for X = ∅ and the orbit Q_0 of p-sets. This is the mechanism of O6 ([13b] Prop. 6.4). (As in d-R3, I do not claim that it is the only step of the proof structure that fails.)

### 4.3 Computations

All commands run in `experiments/local-coefficients` with `RAYON_NUM_THREADS=2`. Logs: `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/13judge/t3sets.log`.

*(a) Search with the program of report 15c* (`./target/release/examples/eppaq15c_tests`, built at 15:28; the program is not yet checked; a failure it prints needs no theorem, an exact instance uses `cor:ramsey-main` for the generic ordered oriented graph, whose hypotheses are in `proof/09-check-judgement.md`, Section 0.2, item 4).

| command | result |
|---|---|
| `run t3 3 3 4 6 local=refined` (T_3, F_3, d = 3) | 6840 instances, **77 not exact** (2 generators), all separated at c = ∅ |
| `run t3 3 2 4 6 local=refined` (T_3, F_3, d = 2) | 48960 instances, all exact |
| `run t3 3 2 4 7 local=refined` | 1314576 instances, all exact |
| `run t3 3 2 0 6 coef=cog local=refined` | 1080 instances, all exact |
| `run t3 3 2 4 6 gens=2 max-gen=3000 local=refined` | 360000 instances (pairs of generators), all exact |
| `run t3 0 2 4 6 local=refined` (Q) | 48960 instances, all exact |
| `run t3 2 2 4 6 local=refined` (F_2) | 7440 instances, all exact |

The failing generator at d = 3 is g_Y = {0,1,2} + {0,1,3} + {0,2,3} + {1,2,3} with c = 0 on Y. One printed witness is u = 2{0,1,2} + 2{0,1,3} + 2{0,1,5} + {2,3,5} on the structure S = δe with arcs 0 → 5 and 1 → 5; up to sign it is the witness of Lemma 4.3 for p = 3.

*(b) Independent check* (new file `examples/eppa13judge_t3sets.rs`, no crate code):

```
rustc -O --edition 2021 examples/eppa13judge_t3sets.rs -o $SCRATCH/13judge/t3sets && timeout 60 $SCRATCH/13judge/t3sets
Part 1: dimension of the space of functions h on the 9 types: 1
  basis vector: h(0,1)=2, h(0,2)=1, h(1,0)=1, h(1,2)=2, h(2,0)=2, h(2,1)=1
Part 2, instance 1: c = 0 on supp(u): true; all point sums of u are 0: true; F(u) for the basis of h: [2]; u not in W: true
Part 2, instance 2: c = 0 on supp(u): true; all point sums of u are 0: true; F(u) for the basis of h: [1]; u not in W: true
Part 3, p = 2: |supp u| = 4; c = 0 on supp(u): true; point sums 0: true; Φ(u) = 1; Φ(u) unchanged by 200 random switchings: true; Φ(g_Y) = 0 for 200 random Y: true
Part 3, p = 3: |supp u| = 6; ... Φ(u) = 1; ... true; ... true
Part 3, p = 5: |supp u| = 10; ... Φ(u) = 1; ... true; ... true
Part 3, p = 7: |supp u| = 14; ... Φ(u) = 1; ... true; ... true
RESULT: PASS (u is in the refined local closure and not in W)
```

($SCRATCH = `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad`.) Part 1 solves, for p = 3 and the generated subspace W = ⟨g_Y⟩, for all functions h of the order and the orientation of a 3-set with c = 0 such that Σ_(t ⊆ Y) h(t) = 0 for every ordered oriented 4-set Y with δe = 0. The solution space is spanned by h(α, β) = α − β, where α = e(p, q) and β = e(q, r) for p < q < r. Since e(x, y) = φ(y) − φ(x), α − β = 2φ(q) − φ(p) − φ(r) = −H(a) in Z/3. So the B-side condition found by the program is −Φ, which confirms Lemma 4.1 independently. Parts 2 and 3 check the A-side conditions of Lemma 4.2 for the witnesses.

---

## 5. What remains OPEN

1. (R1) over fields of characteristic 0 (E20). The cocycle mechanism gives no counterexample there (E19).
2. Twin rules from EPPA, (H1) and (LS) (E12). In characteristic 0 this is the only gap between "EPPA, (H1), (LS)" and W = Ŵ^r in (R2).
3. (R2), refined, for sets, over characteristic p with d < p. All known failures for sets have d ≥ p (E26, J1). For d < p, |Aut(A|c)| divides d!, so it is invertible in F, and no permutation of at most d entries has order divisible by p, so the obstruction E6 does not occur. But the proof structure can still fail: for T_p (p odd) and d = 2 the tuple version fails (E27), so the route through [13a] Propositions 5.8 and 5.10 is blocked, while the conclusion for sets holds in all tests for T_3 (J2).
4. The exact conclusion of `lem:fixed-classes` from amenability alone (E8); a dense locally finite subgroup from plain EPPA (E4).
5. Ŵ^< = Ŵ^r for G-equivariant W ([13a] C40).
6. Conjecture 1.7 of [HKN-E] (E36).

## 6. Next steps

1. **Later reports.** The reports 15a and 15b (both checked: "no claim wrong" and "no mathematical claim refuted") continue this work over Q; I did not re-verify them. 15a, Theorem 5.3: for T_Γ^< and every d, W = Ŵ if and only if char F ∤ |Γ|; 15a, Corollary 4.2: (R1) holds over characteristic 0 when G_X is EA for every non-empty X; 15a, Theorem 7.3: Ŵ^< = Ŵ^r over characteristic 0 (item 5 above). 15b re-proves E25 and needs twin rules only over sets S with |S| ≤ d − 2. A synthesis of 15a to 15c should update items 1 and 5 of Section 5.
2. Check Proposition J1 by a referee, and test whether d < p gives failures for T_p, for example T_5 at d = 2, 3, 4 over F_5.
3. Decide item 2 (twin rules) with the finite criterion of 15b (Proposition 2.2 there) on further EPPA classes with relations of arity at least 3, for example the classes listed in [HKN-E], Section 12.
4. For the note, if the authors wish: a remark after `rmk:chap-ramsey` that Chapter 4 uses EA exactly at Steps 2 and 4, that EPPA replaces EA only over characteristic 0 (E5, E25), that both readings fail in every positive characteristic (E16, J1), and that A_3 answers Q2 negatively (E31).
