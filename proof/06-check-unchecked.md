# 06. Check of the claims that nobody had checked

This report checks the following parts of the working reports.

- `proof/02-gaps.md` ([G]): Section 4.6 (the facts on T3, Theorem 4.6, Remark 4.7), Corollary 4.8 for T3, Corollary 5.2 (c), Proposition 5.3 and Proposition 5.4.
- `proof/05-refutation-ramsey.md` ([RR]): Lemmas 2.1, 2.2, 2.3; (H1) and (H2) for M_5 (Section 3.1) and for M_3^c (Section 3.3); Theorems 5.7 and 5.10, together with the results of Section 5 that they use (Lemma 5.1, Propositions 5.2, 5.3, 5.5, 5.8, 5.9 and Lemma 5.6).

**Other names.** [T] is `proof/01-technique.md`. [R] is `proof/04-refutation-nonfree.md`, and [R1], [R2], [R3] are its checks. [E1] is `proof/03-example-G1.md`. [A1], [A2], [B] are `proof/02-gaps-check-A1.md`, `-A2.md`, `-B.md`.
I use these statements without a new check: [T] Section 6 (checked in [G] Section 1.1); [G] Lemma 1.1, Proposition 1.3 and the criterion of Section 1.2 (checked in [B]); [G] Lemmas 4.1, 4.2, 4.3 and fact (c) of Section 4.5 (checked in [A1], [A2]); [G] Lemma 5.1 and Corollary 5.2 (a), (b), (d) (checked in [B]); the results of [R] (checked in [R1], [R2], [R3]).

**Status marks.** PROVED: this report gives or verifies a complete argument. CITED: the statement is in a paper or a report, at the place given. COMPUTED: the command and its output are given. OPEN: not known to me.

Line numbers refer to the files at commit f2d20da.

---

## 0. Verdicts

| Claim | Verdict | Remark |
|---|---|---|
| [G] 4.6, fact (a): strong amalgamation and (H1) for T3 | correct | The one-sentence proof is complete; Section 1.2 writes out the shortcut argument. |
| [G] 4.6, facts (b) and (c) | correct | (c) is the proof of [A2], Lemma A, without the condition on `<`. |
| [G] Theorem 4.6, case m = 1 and unique positions | correct | |
| [G] Theorem 4.6, Change 1 (sorting) | correct | The text refers to HEX Lemma 4.3 for hypothesis (i). Section 1.4 gives the argument. |
| [G] Theorem 4.6, Change 2 (Stage 1, Claim (C)) | correct | The text says "the proof is the same". Section 1.5 writes out Claim (C) for T3, including Case 2. |
| [G] Theorem 4.6, Change 3 (Stage 2) | correct | "No atom must be above z*" means: Up* contains only points of S. Section 1.6 proves this. |
| [G] Remark 4.7 (T3 is not a Ramsey structure) | correct | |
| [G] Corollary 4.8 for T3 | correct after repair | Same one-line repair as in [A2] for T2: the switch hypothesis of [T] Corollary 6.14 follows from [T] Lemma 6.11 (iii). |
| [G] Corollary 5.2 (c) (invariant cone of T3) | correct | The proof is one line. Section 1.10 writes it out. |
| [G] Proposition 5.3 (A_3, d <= 2, characteristic not 2) | correct | It uses [G] Corollary 4.9 (c), which nobody had checked. I checked (c) (Section 2.1). |
| [G] consequences of Proposition 5.3, line 432 | correct after repair | The citation of [R] Section 9.6 covers only F_2, F_3, F_5, Q. Section 2.3 proves "H^2(A_3; F) = 0 if and only if the characteristic of F is not 2" for every field. |
| [G] Proposition 5.4 (a): homogeneity, (H1), (H2) for lengths 1 and 2, index 2 | correct | One case of the argument at line 447 is implicit (Nit N3). |
| [G] Proposition 5.4 (b): one orbit of triples, H^1 = H^2 = 0 | correct | |
| [G] Proposition 5.4 (c): the claim fails for d = 2 and every field | correct | |
| [G] Proposition 5.4 (d) | correct | |
| [G] Proposition 5.4 (e): not primitive on triples | correct | |
| [RR] Lemma 2.1 (twin types give duo orbits) | correct | Nit N5 (the definition of a twin type assumes that there are no unary relations). |
| [RR] Lemma 2.2 ((H2) from primitivity over few points) | correct | |
| [RR] Lemma 2.3 (primitivity from chains of twin pairs) | correct | |
| [RR] 3.1: (H1), twin types and (H2) for M_5 | correct | |
| [RR] 3.3: (H1) for M_3^c | correct | |
| [RR] 3.3: (H2) for M_3^c | correct after repair | The proof does not say where the new point z lies in the order. It must lie in the cut of X of x. |
| [RR] Lemma 5.1, Proposition 5.2 | correct | |
| [RR] Proposition 5.5, Lemma 5.6 | correct | |
| [RR] Theorem 5.7 (main step for the pairs of M_5) | correct | Every Katetov check and every cog check holds. COMPUTED by a random simulation (Section 6.5). |
| [RR] Propositions 5.3, 5.8, 5.9 | correct | Every triangle list is complete. COMPUTED by a random simulation (Section 6.5). |
| [RR] Theorem 5.10 (main step for the pairs of M_3^c) | correct | |
| Ramsey citations of [RR] ([NVT], [ABH], [B]) | not checked | No conclusion that I checked depends on them. |

**Errors.** I found no false statement.

**Repairs.**
- Repair 1 ([G] line 357). Corollary 6.14 of [T] needs a switch of some a in O over S ∪ a. T3 has (H1) (fact (a)) and only binary relations (fact (b)). So [T] Lemma 6.11 (iii) gives a switch of every tuple over every finite set.
- Repair 2 ([G] line 432). Section 2.3 below computes H^2(A_3; F) for every field.
- Repair 3 ([RR] line 119). In the cases D = 2 and D = 3, choose the point z in the cut of X that contains x (for example directly above x). Then z has the type of x over X.

---

## 1. T3: [G] Section 4.6, Corollary 4.8 for T3, Corollary 5.2 (c)

### 1.1 Conventions

T3 = (A; ⊏, <). Its age is the class of the finite sets with a strict partial order ⊏ and any linear order <. The type of a pair (x, y) of distinct points has two parts: x < y or y < x; and x ⊏ y, y ⊏ x or x ∥ y. There are no unary relations. All relations are binary. So a bijection between finite subsets of A is the restriction of an automorphism if and only if it preserves the types of all pairs. I use this without comment.

Q is a G_S-orbit of S-increasing m-tuples. Its positions are 1, ..., m, in the order <. For a in Q, j ⊏_Q k means a_j ⊏ a_k. This does not depend on a. It is a strict partial order on the positions. It need not agree with the order of the positions. An atom at position j has the relations to S that Q prescribes for position j: the cut of S of a_j, and the relations a_j ⊏ s, s ⊏ a_j.

**A remark that saves work.** Hypothesis (i) of Lemma 4.1 and of Lemma 4.3 includes the points of S. So (i) gives that the new point z' has the type of z over S. Then fact (c) gives (ii), because z' is a new point and so z' ≠ z. So for each replacement below it is enough to check that the new point exists and that (i) holds.

### 1.2 Facts (a), (b), (c)

**Fact (a). correct.** Let B_1, B_2 be in the age with intersection B_0, and let them induce the same structure on B_0. On the union, let ⊏ be the transitive closure of ⊏_1 ∪ ⊏_2.
*Shortcut argument (PROVED).* Take a chain x_0 ⊏ x_1 ⊏ ... ⊏ x_n in which each step is a relation of B_1 or of B_2, with x_0 and x_n in B_1. Take a maximal block of consecutive steps in B_2, from x_a to x_b. The point x_a is x_0 or the end of a step in B_1. So x_a is in B_1 and in B_2, that is, in B_0. In the same way x_b is in B_0. By transitivity in B_2, x_a ⊏_2 x_b. The two orders agree on B_0. So x_a ⊏_1 x_b. Replace the block by this one step. After all replacements, the chain lies in B_1, and x_0 ⊏_1 x_n.
So ⊏ adds no relation inside B_1, and in the same way none inside B_2. A cycle x_0 ⊏ ... ⊏ x_0 with x_0 in B_1 would give x_0 ⊏_1 x_0. So ⊏ is irreflexive. The linear orders amalgamate by [R] Lemma 3.1. The age is closed under substructures and has structures of every finite size. So [R] Lemma 3.2 (a), (c) give that T3 exists and has (H1).

**Fact (b). correct.** All relations are binary. The axioms (⊏ irreflexive and transitive; < irreflexive, transitive and total) speak about at most three points.

**Fact (c). correct.** Let z' ≠ z be in the G_S-orbit of z, and let D be finite with S ∪ {z} ⊆ D. Let z'' be a new point: directly next to z in <, on the side of z'; with the ⊏-relations of z to every point of D minus {z}; and related to z by ⊏ as z' is related to z. The case analysis of [A2], Lemma A (the six orders of z, z'' in a chain of length 2) shows that ⊏ stays a strict partial order. It does not use the condition that < extends ⊏. In T3 there is no condition between ⊏ and <. So D ∪ {z''} is in the age, and z'' exists in A over D. The map that fixes D minus {z} and sends z to z'' preserves the types of pairs, because no point of D lies between z and z''. So z'' is a switch of z over D. The map that fixes S ∪ {z} and sends z' to z'' preserves the types of pairs. So (z, z'') is in the G_S-orbit of (z, z'). Since D is arbitrary, this orbit is a duo orbit.

### 1.3 Theorem 4.6: the frame

The proof is an induction on m, for all finite S at the same time.
*m = 1.* BLin_F(Q) is spanned by the differences x − y of distinct points of Q. By fact (c), (x, y) is a twin pair over S, and x − y is its cog.
*m >= 2.* The induction hypothesis is MS(S', m − 1) for every finite S'. With facts (a) and (b), Lemmas 4.1, 4.2 and 4.3 of [G] apply. Lemma 4.2 gives unique positions. Every later replacement uses a new point at one position. So unique positions stay true.
Let i_0 be a position that is maximal for ⊏_Q. Changes 1, 2 and 3 follow.

### 1.4 Change 1 (sorting). correct

*The step.* Treat the positions m, m − 1, ..., i_0 + 1 in this order. Let y be the next atom, at position k. Let D be the union of S and of the current atoms. Let y'' be a new point with the ⊏-relations of y to every point of D minus {y}, with y'' ∥ y, and in <: in the cut of S of y, above every unmoved atom of this cut and below every moved atom of this cut. An atom is *moved* if this stage created it.

*Invariant.* In every cut of S, every moved atom is above every unmoved atom. At the start there is no moved atom.

*y'' exists.* The point y is unmoved. By the invariant, in the cut of y the unmoved atoms are below the moved atoms. So the prescribed place is a non-empty interval of the order of D. The ⊏-part is a copy of y with y'' ∥ y. A chain of length 2 through y'' that does not contain y maps to a chain through y, so transitivity holds for it. Since y ∥ y'', a chain of length 2 that contains y and y'' is y ⊏ w ⊏ y'' or y'' ⊏ w ⊏ y. The first gives y ⊏ w and w ⊏ y (copy), and the second is the same. So these chains do not occur, and ⊏ stays a strict partial order. The order < is free. So D ∪ {y''} is in the age, and y'' exists in A over D.

*Hypothesis (i) of Lemma 4.1.* For p in S: the ⊏-relations are copied, and y'' is in the cut of S of y. For a partner p of y at a position j:
- j > k. Position j was treated before k. So p is moved. If p is in the cut of y, then y'' < p because y'' is below every moved atom of this cut. If p is in a higher cut, then y'' < p because y'' is in the cut of y. In both cases y'' < p, as y < p.
- j < k. Position j is treated after k, or never (j <= i_0). So p is unmoved. In the same way p < y''.
The ⊏-relations to p are copied. So (y'', p) has the type of (y, p).

After the replacement the invariant holds again: y'' is above all unmoved atoms and below all moved atoms of its cut, and y is gone. At the end of the stage, the moved atoms are exactly the atoms at the positions greater than i_0. So: **in every cut of S, every atom at a position greater than i_0 is above every atom at a position at most i_0.** This is the claim of [G], line 347.

### 1.5 Change 2 (Stage 1). correct

*The step.* Treat the positions other than i_0 in an order in which j comes before k whenever j ⊏_Q k. Such an order exists, because ⊏_Q is a strict partial order. Let y be the next atom, at position k, with the set P of partners, and let D be the union of S and of the current atoms. Put
Low(y) = { u in D : u = p or u ⊏ p, for some p in S ∪ P with p ⊏ y },
Up(y) = { w in D : w = p or p ⊏ w, for some p in S ∪ P with y ⊏ p }.
y'' is directly above y in < (with respect to D), u ⊏ y'' exactly for u in Low(y), y'' ⊏ w exactly for w in Up(y), and y'' ∥ every other point of D.

*y'' exists (PROVED).* Low(y) is closed downwards in D, and Up(y) is closed upwards. Every u in Low(y) and w in Up(y) satisfy u ⊏ w, through u ⪯ p ⊏ y ⊏ p' ⪯ w. So Low(y) and Up(y) are disjoint. A chain u ⊏ y'' ⊏ w gives u ⊏ w; a chain x ⊏ u ⊏ y'' gives x in Low(y); a chain y'' ⊏ w ⊏ x gives x in Up(y). So ⊏ stays a strict partial order. This is [A2], Lemma E, without its condition (3) on <, which T3 does not need. Also y is in neither set, so y ∥ y''.

*(i) of Lemma 4.1.* For p in S ∪ P: p ⊏ y gives p in Low(y); y ⊏ p gives p in Up(y); p ∥ y gives that p is in neither set (otherwise p ⊏ y or y ⊏ p by transitivity). The order agrees, because y'' is directly above y. So (y'', p) has the type of (y, p).

*The sorted arrangement of Change 1 stays true.* y'' has the order relations of y to every other point of D. So the order pattern of the atoms does not change.

**Claim (C') (the form of Claim (C) for T3). PROVED.** Let y'' be an atom that Stage 1 created at position k. Let u be a point of S, or an atom at the time when y'' is created, or a point that Stage 1 creates later. If u ⊏ y'', then u is in S, or u is an atom at a position j with j ⊏_Q k.

*Proof. The proof is an induction on the time when y'' is created, and inside it an induction on the time when u is created.*
*Case 1: u is in D when y'' is created.* Then u is in Low(y): u = p or u ⊏ p, for some p in S ∪ P with p ⊏ y.
- p in S. If u is in S, the claim holds. If u is an atom at position j, then a_j ⊏ p ⊏ a_k, so j ⊏_Q k.
- p a partner of y at position j'. Then p ⊏ y gives j' ⊏_Q k. So j' ≠ i_0, because i_0 is maximal. So position j' is treated before k, and p was created by Stage 1 before y''. If u = p or u is in S, the claim holds. Otherwise u ⊏ p, and u is an atom now. So u was an atom when p was created, or u was created later (an atom that is replaced never comes back). So the claim for p gives: u is at a position j with j ⊏_Q j'. Then j ⊏_Q k.
*Case 2: u = x'' is created after y'', in place of an atom x at position k_x.* Position k_x is treated after position k, or at the same time. So k_x ⊏_Q k is false. The point y'' is a current atom when x'' is created. So u ⊏ y'' means y'' is in Up(x): y'' = p or p ⊏ y'', for some p in S ∪ P(x) with x ⊏ p.
- p in S. Then a_(k_x) ⊏ p ⊏ a_k, so k_x ⊏_Q k. This is false.
- p = y''. Then x ⊏ y'' gives k_x ⊏_Q k. This is false.
- p a partner of x at position j_p, and p ⊏ y''. Then x ⊏ p gives k_x ⊏_Q j_p. If p was in D when y'' was created, Case 1 gives j_p ⊏_Q k, so k_x ⊏_Q k. This is false. If p was created after y'', then p ⊏ y'' is Case 2 for the point p, which was created before x''. By the inner induction this case does not occur.
So Case 2 does not occur. ∎

### 1.6 Change 3 (Stage 2). correct

Let a be any tuple of Q, and D the union of S and of all atoms. Put
Low* = { u in D : u = y or u ⊏ y for an atom y at a position k with k ⊏_Q i_0, or u = s or u ⊏ s for some s in S with s ⊏ a_(i_0) },
Up* = { w in D : w = s or s ⊏ w for some s in S with a_(i_0) ⊏ s }.

**Up* contains no atom (PROVED).** Let w be an atom at position j with s ⊏ w and a_(i_0) ⊏ s. Then s ⊏ a_j, so a_(i_0) ⊏ a_j. If j ≠ i_0, then i_0 ⊏_Q j, which contradicts the maximality of i_0. If j = i_0, then s ⊏ a_(i_0) ⊏ s, a cycle. So Up* = { s in S : a_(i_0) ⊏ s }. This is the exact content of "no atom must be above z* in ⊏" ([G], line 349).

*z* exists.* Low* is closed downwards and Up* is closed upwards. Every u in Low* is below every s in Up*: an atom y at a position k with k ⊏_Q i_0 has a_k ⊏ a_(i_0) ⊏ s, so y ⊏ s; and s' ⊏ a_(i_0) ⊏ s gives s' ⊏ s. So the one-point extension with u ⊏ z* exactly for u in Low* and z* ⊏ w exactly for w in Up* is a strict partial order (as in Section 1.5). In <, put z* in the cut of S of position i_0, above every atom of this cut at a position smaller than i_0 and below every atom of this cut at a position greater than i_0. By Change 1 (kept by Change 2) this interval is not empty.

*The relations of z* to S are those of position i_0.* If s ⊏ a_(i_0), then s is in Low*. If s is in Low*, then either s ⊏ y for an atom y at a position k with k ⊏_Q i_0 (s ≠ y, since y is not in S), so s ⊏ a_k ⊏ a_(i_0); or s ⪯ s' ⊏ a_(i_0) for some s' in S. In both cases s ⊏ a_(i_0). z* ⊏ s if and only if s is in Up*, if and only if a_(i_0) ⊏ s. The cut is the cut of position i_0.

*(i) of Lemma 4.3.* Let z be an atom at position i_0 and y a partner at position k.
- Order. If k < i_0, then y < z. The point y is at a position smaller than i_0. If y is in the cut of i_0, then y < z* by the choice of the place. If y is in a lower cut, then y < z* because z* is in the cut of i_0. The case k > i_0 is the same.
- k ⊏_Q i_0. Then y ⊏ z, and y is in Low*, so y ⊏ z*.
- i_0 ⊏_Q k does not occur (maximality).
- k and i_0 are incomparable. Then y ∥ z. We show y ∥ z*. y is not in Up*, since Up* ⊆ S. Suppose y is in Low*. If y = y_2 or y ⊏ y_2 for an atom y_2 at a position k_2 ⊏_Q i_0: then y = y_2 gives k = k_2; and y ⊏ y_2 gives, by Claim (C') for y_2 (k_2 ≠ i_0, so y_2 was created by Stage 1), k ⊏_Q k_2. In both cases k ⊏_Q i_0, a contradiction. If y ⪯ s ⊏ a_(i_0) for s in S, then a_k ⊏ s ⊏ a_(i_0) (y is not in S), so k ⊏_Q i_0, a contradiction.
(ii) follows by the remark of Section 1.1. Lemma 4.3 gives v in Cog_F(Q). ∎

### 1.7 COMPUTED for T3

The release build in `experiments/local-coefficients/target/release/` contained no examples. I built three examples (no file under `src/` changed):

    ~/.cargo/bin/cargo build --release -j 2 --example gapanalysis_reducts --example gapanalysis_mainstep --example ramsey_r4

**Rerun of [G] Section 10.4** (in `experiments/local-coefficients`):

    RAYON_NUM_THREADS=2 perl -e 'alarm shift; exec @ARGV' 300 ./target/release/examples/gapanalysis_mainstep run poset-free 2 3 5 100000 first 2

    partial order with an independent linear order | d = 2 | F_3 | S: 4231 of the 4231 structures with 5 points | twins: first
    | 2 points; R0 = [] | 4231 | 775 | 3 | 4231 | 0 | 0 | 0 | 0.2 |
    | 2 points; R0 = [[1, 0]] | 4231 | 542 | 3 | 4231 | 0 | 0 | 0 | 6.8 |
    | 2 points; R0 = [[0, 1]] | 4231 | 542 | 3 | 4231 | 0 | 0 | 0 | 5.6 |

    perl -e 'alarm shift; exec @ARGV' 300 ./target/release/examples/gapanalysis_mainstep primitive poset-free 2

      structures with 0, 1, ... points: [1, 1, 3, 19, 219]
      closed under substructures up to 4 points: true
      one-point amalgamation over bases with at most 3 points: amalgamation true, strong true
      primitive on tuples of length 1: true (1 orbits, at most 7 orbitals, 0.0 s)
      primitive on tuples of length 2: true (3 orbits, at most 229 orbitals, 0.7 s)

This agrees with [G]. All statuses are Certificate, so no theorem is used.

**A simulation of the proof of Theorem 4.6 (new).** The script `t3_sim.py` is in the scratchpad of this session, at `/private/tmp/claude-501/-Users-jingjieyang-spaces-with-atoms/51b276f1-d47b-42a2-a148-151cee8a726c/scratchpad/check06/t3_sim.py`. It is not in the repository. It takes a random finite T3-structure (5 to 11 points), a random set S (0 to 3 points), a random G_S-orbit Q of m-tuples (m = 2, 3, 4) and a random set of tuples of Q as the support. Then it runs Lemma 4.2, Change 1, Change 2 and Change 3 exactly as in Sections 1.4 to 1.6. At every new point it checks that ⊏ is a strict partial order, that (i) holds, that the new point has the type of the old point over S, and that every tuple stays in Q. It checks the sorted arrangement after Changes 1 and 2, that Up* has no atom, that the place of z* exists, and (i) of Lemma 4.3. (Balancedness plays no role in these checks.)

    python3 -I .../check06/t3_sim.py SEED 5000 proof      for SEED = 2, 3, 4, 5

    mode proof, seed 2: 5000 instances, 0 failures {}
    mode proof, seed 3: 5000 instances, 0 failures {}
    mode proof, seed 4: 5000 instances, 0 failures {}
    mode proof, seed 5: 5000 instances, 0 failures {}

Each run covers all pairs (m, |S|) with m in {2, 3, 4} and |S| in {0, 1, 2, 3}; for example seed 2 has 293, 239, 170, 109 instances with m = 4 and |S| = 0, 1, 2, 3.
*Negative controls* (the checks can fail):

    python3 -I .../check06/t3_sim.py 1 2000 no-change1
    mode no-change1, seed 1: 2000 instances, 6 failures {'no place: 4500 >= 3500': 2, ...}
    python3 -I .../check06/t3_sim.py 1 2000 last-position
    mode last-position, seed 1: 2000 instances, 599 failures {'Change 3: (i) fails': 498, 'Change 3: Up* contains an atom': 101}

Without Change 1 the place of z* can be empty. With merging at the last position (the rule of T2) instead of a maximal position, (i) fails. So the two changes are needed, and the script detects their absence.

### 1.8 Remark 4.7 (T3 is not a Ramsey structure). correct

I use the definition of the note (`defn:ramsey-class`, line 1569): copies are subsets, and the number of colours is k. Let B_0 be the structure on two points u < v with u ∥ v. Its copies in a finite structure Z are the pairs x < y with x ∥ y. Let B be the six-point structure of the remark. It is in the age (disjoint union of two partial orders, any linear order).
Let C be any finite structure in the age and ≺ a linear extension of ⊏ on C (every finite partial order has one). Colour a copy x < y of B_0 by 1 if x ≺ y and by 0 otherwise (k = 2). Let D' be a copy of B in C. It contains a copy f(u) < f(v) < f(w) of B_1, with f(w) ⊏ f(u). If both pairs (f(u), f(v)) and (f(v), f(w)) had colour 1, then f(u) ≺ f(v) ≺ f(w) ≺ f(u), since f(w) ⊏ f(u) gives f(w) ≺ f(u). This is a cycle. In the same way the copy of B_2 has two pairs that do not both have colour 0. These four pairs are copies of B_0 inside D'. So the colouring is not constant on the copies of B_0 in D'. Since C is arbitrary, the Ramsey condition fails for B_0, B and k = 2.

### 1.9 Corollary 4.8 for T3. correct after repair (Repair 1)

- W = W^: Theorem 4.6 gives BLin_F(Q) = Cog_F(Q) for every finite S and every G_S-orbit Q of length m >= 1. This is the hypothesis of [T] Proposition 6.9 in its G_S-form. So W = W^.
- Length 2^d: [T] Corollary 6.14 also needs a switch of some a in O over S ∪ a. The proof at [G] line 357 does not mention it. T3 has (H1) and only binary relations, so [T] Lemma 6.11 (iii) gives it ([G] Lemma 1.1 gives it too).

### 1.10 Corollary 5.2 (c) (T3 has an invariant cone over every finite S). correct

Fix a G_S-orbit P of points. For a point c of P and a point x outside S, say that *c ⊏ x is forced* if c ⊏ s ⊏ x for some s in S, and that *x ⊏ c is forced* if x ⊏ s ⊏ c for some s in S. These conditions depend only on P and on the relations of x to S. For a finite set X outside S, let p(X) be the set of the points c of P such that: c is below every point of X that lies in the cut of S of P; and for every x in X, c ⊏ x only if c ⊏ x is forced, and x ⊏ c only if x ⊏ c is forced. (A forced relation holds by transitivity.)

(c1) Every c in p(X) has the same type over S ∪ X: the type of P over S; the order to x in X, given by the cut of x and by the first condition; and ⊏ to x, given by forcing. Conversely, every point with this type is in p(X). Also c is not in S, and c is not in X (it would be below itself). So p(X) is one G_(S ∪ X)-orbit, if it is not empty. *Non-empty.* Let c be a new point over S ∪ X with this type. Its set of lower points in S ∪ X is { s : s ⊏ c } ∪ { x : x ⊏ c forced }, and its set of upper points is { s : c ⊏ s } ∪ { x : c ⊏ x forced }. Every lower point y satisfies y ⪯ s ⊏ c for some s in S (take s = y if y is in S). *The lower set is closed downwards.* Let y be a lower point, with y ⪯ s ⊏ c, and let y' ⊏ y with y' in S ∪ X. Then y' ⊏ s. If y' is in S, then y' ⊏ c by transitivity in S ∪ {c}, which is the structure of S with a real point of P. If y' is in X, then y' ⊏ c is forced. In the same way the upper set is closed upwards. *Lower points are below upper points.* A lower point y and an upper point y' satisfy y ⪯ s ⊏ c ⊏ s' ⪯ y' with s, s' in S. Then s ⊏ s' (transitivity in S ∪ P), so y ⊏ y'. So ⊏ stays a strict partial order (as in Section 1.5). The order < is free. So c exists in A ([R] Lemma 3.2 (b)).
(c2) The conditions for X' contain the conditions for X. So p(X') ⊆ p(X).
(c3) g in G_S preserves S, P, the cuts of S, ⊏, < and forcing. So p(gX) = g p(X).
Then [G] Lemma 5.1 gives H^n_S(T3; F) = 0 for every n >= 1.

---

## 2. [G] Proposition 5.3 (A_3, d <= 2, characteristic not 2)

### 2.1 The reduct (Corollary 4.9 (c)). correct

The proof of Proposition 5.3 uses that A_3 is the reduct (A; R_e, <) of the random ordered graph B_3 = (A; e, <). Nobody had checked Corollary 4.9. I checked part (c) and the general argument.
*R_e is a two-graph.* In a 4-set each 2-subset lies in two 3-subsets, so the sum of the parities is even.
*One-point extensions.* Let X be a finite set of the reduct, X non-empty, and let (X ∪ {y}, R', <') be in K_3 and extend the structure on X. Take p in X. Put e'(y, p) = 0 and e'(y, x) = [R'(y, x, p)] + e(x, p) modulo 2. On {y, x, p} the parity is [R'(y, x, p)] + e(x, p) + 0 + e(x, p) = [R'(y, x, p)]. On {y, x, x'} with x, x' ≠ p: R_(e') and R' are two-graphs and agree on {y, x, p}, {y, x', p}, {x, x', p}; the condition on the 4-set {y, x, x', p} gives agreement on {y, x, x'}. So (X ∪ {y}, e', <') is an ordered graph whose reduct is (X ∪ {y}, R', <'). The extension property of B_3 gives y in A. (For X empty, every one-point structure is realised.)
So the reduct has age K_3 and the extension property for K_3. By Fraïssé's theorem it is A_3.

### 2.2 The proof of Proposition 5.3. correct

- *Reduction.* A_3 has (H1) and (H2) for lengths 1 and 2 ([R] Lemma 7.2), one orbit of points and one orbit Q of pairs. By the criterion ([G] Section 1.2) and [T] Corollary 6.12, the claim for d <= 2 is equivalent to BLin_F(Q) = Cog_F(Q).
- *Local closure.* W = Cog_F(Q) is Aut(A_3)-invariant. Aut(B_3) ⊆ Aut(A_3), because R_e is defined from e. So W is Aut(B_3)-invariant. B_3 is a structure of YBK Theorem 7.3 (one symmetric irreflexive binary relation, all finite graphs, a generic order). So W = W^ with respect to B_3 (CITED: YBK Theorem 8.14; the note, Remark `rmk:conj-known`).
- *Orbits of B_3.* One orbit of points; two orbits of pairs, O_e and O_n. The local coefficient at a point x is (r^e, c^e, r^n, c^n). The local coefficient of length 0 is (s_e, s_n). N = BLin_F(Q) is the set of v with r^e + r^n = 0 and c^e + c^n = 0 at every point. Then s_e + s_n = 0, the sum of all row sums.
- *Cogs.* A YBK duo of B_3 for pairs is a < a' < b < b' with aa' and bb' non-edges and e constant on the four cross pairs. If the cross pairs are non-edges, no triple has an odd number of edges. If they are edges, each triple has two edges. So no triple of a YBK duo is in R. In B_3 the YBK duos form one duo orbit ([T] Remark 6.3, from YBK Remark 8.4, Lemmas 8.8, 8.9 and the lines after Definition 8.5). The automorphisms of its switches are in Aut(B_3) ⊆ Aut(A_3). So the Aut(A_3)-orbit of the pair ((a, b), (a', b')) is a duo orbit of A_3 ([T] Definition 6.2). All quadruples a < a' < b < b' with no triple in R form one Aut(A_3)-orbit (homogeneity of A_3). So every such square is a cog of this duo orbit.
- *The three squares.* "No triple in R" means that e restricted to the four points is the cut graph of a subset U. I recomputed the three cases. U = {a}: (a, b) edge +1, (a, b') edge −1, (a', b) non-edge −1, (a', b') non-edge +1; at b: (0, 1, 0, −1). U = {b}: (a, b) edge +1, (a, b') non-edge −1, (a', b) edge −1, (a', b') non-edge +1; at a: (1, 0, −1, 0). U = {a, b}: (a, b) and (a', b') non-edges with +1, (a, b') and (a', b) edges with −1; (s_e, s_n) = (−2, 2). In the case U = {a}, sq has coefficient 1 on an edge and on a non-edge.
- *Conclusion.* For v in N the local coefficient at a point is (r^e, c^e, −r^e, −c^e) = r^e (1, 0, −1, 0) + c^e (0, 1, 0, −1). The local coefficient of length 0 is (s_e, −s_e) = (−s_e / 2)(−2, 2); this needs 2 ≠ 0 in F. The coefficients on pairs lie in F. So v is in W^ (with respect to B_3) = W. And W ⊆ N, since cogs are balanced. ∎

### 2.3 The consequences. correct after repair (Repair 2)

[G] line 432 says: for A_3 and d = 2 the claim holds if and only if the characteristic is not 2, if and only if H^2(A_3; F) = 0. The first equivalence is Proposition 5.3 with [R] Theorem 7.3. For the second, [G] cites [R] Section 9.6, which computes only F_2, F_3, F_5 and Q. Here is the computation for every field (PROVED).
A_3 has one orbit of pairs and two orbits of triples (R or not R). An invariant 2-cochain is a pair (t_0, t_1). On x < y < z < w let ε_1, ..., ε_4 be the indicators of R for yzw, xzw, xyw, xyz. Their sum is even, and every even pattern occurs (each is R_e for a graph e on four points). The cocycle equation is t_(ε_1) − t_(ε_2) + t_(ε_3) − t_(ε_4) = 0. The patterns (1, 0, 1, 0) and (0, 1, 0, 1) give ±2(t_1 − t_0) = 0. The other six patterns give 0 = 0. An invariant 1-cochain is a constant c, and δc = (c, c). So H^2(A_3; F) ≅ { t : 2t = 0 }. It is 0 if the characteristic is not 2, and F otherwise.

**Nit N1 ([G] lines 434 and 501).** A_3 shows that the Ramsey property and an invariant cone are not necessary for the claim only for d <= 2 (and characteristic not 2). For d >= 3 the claim for A_3 is OPEN. T3 shows "Ramsey is not necessary" for all d. (T3 has an invariant cone, so it does not show the same for cones.)

### 2.4 COMPUTED

    RAYON_NUM_THREADS=2 perl -e 'alarm shift; exec @ARGV' 300 ./target/release/examples/gapanalysis_reducts cog two-graph 3 6
    ... | F_3 | ... | structures S with 6 points: 1024 of 1024 | balanced space not zero: 1024 | largest dimension 6 | exact 1024 | not exact 0 | ...
    ... cog two-graph 5 6
    ... | F_5 | ... | structures S with 6 points: 1024 of 1024 | ... | exact 1024 | not exact 0 | ...
    ... cog two-graph 2 5
    ... | F_2 | ... | structures S with 5 points: 64 of 64 | ... | exact 8 | not exact 56 | largest difference of dimensions 1 | ...

This reproduces [G] Section 10.6 and agrees with Proposition 5.3.

---

## 3. [G] Proposition 5.4 (the separation relation A_4)

Notation: for distinct points, C^rev(x, y, z) = C(z, y, x) = C(x, z, y), so C^rev is the complement of C on triples of distinct points. T(x, y, z) = [C(x, y, z)] for x < y < z.

**(a) correct.**
- C_L(z, y, x) holds if and only if C_(L^rev)(x, y, z) holds (check the three cyclic orders). So K_1 is closed under reversal. (A; C^rev, <) has the same automorphisms and the same finite partial isomorphisms as A_1. So it is homogeneous with age K_1. Fraïssé's uniqueness gives ρ with ρ preserving < and C(x, y, z) ⟺ C^rev(ρx, ρy, ρz). Since C^rev is the complement of C, ρ is not in Aut(A_1).
- Sep is the same for C and C^rev: C^rev(x, z, y) = C(y, z, x) = not C(x, z, y), and the same for w; "exactly one of P, Q" equals "exactly one of not P, not Q". So ρ is in Aut(A_4).
- *A circular order C' with the relation Sep of C is C or C^rev.* On four points, Sep gives the pair of crossing chords; there are three cyclic orders up to reversal, and three matchings. So C' is C or C^rev on each 4-set. If C' agrees with C on one triple t, then on every 4-set that contains t it equals C (C^rev disagrees with C on every triple), so it agrees with C on every triple that shares two points with t, and so on all triples. If C' disagrees with C on t, the same argument with C^rev gives C' = C^rev. (The text at line 447 writes only the first case; Nit N3.)
- So every g in Aut(A_4) maps C to C or to C^rev, and Aut(A_4) = Aut(A_1) ∪ ρ Aut(A_1). The index is 2.
- *Homogeneity.* Let f : X → X' be an isomorphism of finite substructures of A_4. If |X| >= 4, f maps C on X to a circular order on X' with the relation Sep of C, so to C or C^rev on X'. If |X| <= 3, there are only these two circular orders. In the first case f is an isomorphism for A_1 and extends. In the second case f ρ^(-1) is an isomorphism for A_1 from ρ(X) to X' (ρ^(-1) maps C to C^rev, and f maps C^rev on X to C on X'); it extends to g in Aut(A_1), and g ρ extends f.
- (H1): the orbits of G_S in A_4 contain those in A_1. (H2) for lengths 1 and 2: A_1 has one orbit of points and one of pairs ([R] Lemma 5.2), so A_4 has the same orbits, and an Aut(A_4)-invariant equivalence relation is Aut(A_1)-invariant.

**(b) correct.** T(ρt) = 1 − T(t), so ρ joins the two orbits of triples of A_1 ([R] Lemma 5.2). Invariant functions on pairs and on triples are constants. δ of a constant c on pairs is the constant c on triples. So every invariant 2-cochain is a coboundary (H^2 = 0), and the only invariant 1-cocycle is 0 (H^1 = 0; δ of an invariant 0-cochain is 0).

**(c) correct.** For g in Aut(A_4) minus Aut(A_1), v in D and p below the support of v: g p is below the support of g v, and T(gp, gx, gy) = 1 − T(p, x, y). So φ_T(g v) = s(v) − φ_T(v). D is invariant under every order-preserving bijection ([R] fact (a)), and s is invariant. So D_0 and W are invariant under g, and under Aut(A_1) by [R] Lemma 2.4 (b). So W is Aut(A_4)-invariant.
The local data of W for A_4 (one orbit O of pairs, one orbit of points, the empty tuple):
- E_O = F: an even square sq (T(a, a', b) = T(a, a', b')) is balanced, s(sq) = 0 and φ_T(sq) = 0.
- Points: E ⊆ F(1, 1) since W ⊆ D. For disjoint triples t = (x, y, z), t' with T = 0, the vector bd(t) − bd(t') is in D, has s = 1 − 1 = 0 and φ_T = 0, and its local coefficient at y is (1, 1).
- Empty tuple: s = 0 on W, so E = 0.
So W^ = { v in D : s(v) = 0 } = D_0. An odd square is balanced, so it is in D_0, and φ_T of it is ±1 ([R] Proposition 8.2). So W ≠ W^ for every field.

**(d) correct.** For u in D_0, φ_T(g u + u) = s(u) − φ_T(u) + φ_T(u) = 0. So g acts as −1 on the one-dimensional space D_0 / W. This is a non-trivial action exactly when the characteristic is not 2.

**(e) correct.** The relation "T has the same value" on the single orbit of triples is preserved by Aut(A_1) and by ρ (ρ changes both values). It has two classes. J-equality has one class (J empty) or infinitely many classes (J not empty). So it is not J-equality.

**The consequences (lines 456 to 461).** "R1 is false as stated" follows: for d = 2, R1 needs only H^2_∅ = 0, which holds by (b). "R2a is false in characteristic not 2" follows from (d). I did not check the bullet on Lemma 6.1, nor the claims on Corollary 4.9 (d), (e) for A_4.

**COMPUTED.**

    ... gapanalysis_reducts fibres separation 3
    separation relation, as a reduct of two linear orders | 3 points | structures of A: 1 | structures of B: 6 | sizes of the fibres: 6 to 6
    ... gapanalysis_reducts fibres separation 4
    separation relation, as a reduct of two linear orders | 4 points | structures of A: 3 | structures of B: 24 | sizes of the fibres: 8 to 8
    ... gapanalysis_reducts cog separation 3 4
    ... | F_3 | ... | structures S with 4 points: 3 of 3 | balanced space not zero: 3 | largest dimension 1 | exact 2 | not exact 1 | largest difference of dimensions 1 | 0.0 s
    ... gapanalysis_reducts cog separation 2 4
    ... | F_2 | ... | structures S with 4 points: 3 of 3 | ... | exact 2 | not exact 1 | ...

One structure on three points (one orbit of triples, (b)). Over F_2 and F_3 one structure with four points is not exact (the odd square, (c)).

---

## 4. [RR] Lemmas 2.1, 2.2, 2.3

**Lemma 2.1. correct.**
- *b is in Q.* (b_i, b_j) has the type of (a_i, b_j), which is the type of (a_i, a_j). b_i has the relations of a_i to X. Order: if a_i < a_j, then a_j > b_i (no point of X, a, b lies between a_i and b_i), so b_j > a_j > b_i.
- *B_i is in K.* By (D3) it is enough to look at substructures with at most three points that contain p. Without a_i: map p to a_i; this is a substructure of D_i. {a_i, p}: the twin type t_i, which is in K. {x, a_i, p}: since p is directly above a_i, x < a_i if and only if x < p; with c the type of (x, a_i) or (a_i, x), this is one of the two structures in the definition of a twin type.
- *σ_i is an isomorphism.* For a point y of D_i other than a_i, (b''_i, y) has the type of (a_i, y) by the choice of b''_i. For j > i, b''_j copies a_j over D_j ∋ a_i, b''_i; so (a_i, b''_j) ≅ (a_i, a_j) and (b''_i, b''_j) ≅ (b''_i, a_j) ≅ (a_i, a_j). The order: no point of D_i lies between a_i and b''_i, and b''_j lies directly next to a_j in D_j, so on the same side of a_i and of b''_i. So σ_i extends to π_i, and (sw1), (sw2), (sw3) hold.
- *(a, b'') is in the orbit of (a, b).* Both b and b'' copy a over the other points, have the types t_i with a_i and lie directly above a_i. These data determine all pair types.
- *Last sentence.* Same type over X includes the same cut of X, so no point of X lies between z and z'. For z' < z, put p directly below z; then {x, p, z} with x < p is the first structure of the definition with u = p, v = z.

**Lemma 2.2. correct.**
- Step 1: if a_K ⊆ entries(b) and b_K ⊆ entries(a), then entries(a) = entries(b), and a = b since both increase. So some a_j (or b_j, symmetric) is not an entry of the other tuple. Then a_j is not in X = {b_1, ..., b_m} ∪ {a_i : i ≠ j}. By (H1) some g in G_X moves a_j. Then g a E g b = b E a, and g a differs from a exactly at position j.
- Step 2: O(c') is one G_(c')-orbit: if a, a' in O agree outside position j, an automorphism mapping a to a' fixes the entries of c'. The relation on O(c') is invariant and, by Step 1 and transitivity of G on the tuples c', not equality for every c'. Primitivity of G_(c') (m − 1 points) makes it universal.
- Step 3: E' is well defined and an equivalence relation by Step 2. The induction hypothesis needs primitivity over at most m − 2 points, which the hypothesis for m contains. Then c E d if and only if del_j c E' del_j d, so E is J'-equality.

**Lemma 2.3. correct.** Every point of a chain of twin pairs over X has the type of x over X, so lies in R, and lies outside X. Each twin pair lies in a duo orbit (Lemma 2.1, m = 1, with S = X). V is G_X-invariant and contains x − y for two equivalent distinct points, so it is not zero. [T] Lemma 6.5 (with S = X) gives z − z' in V for every twin pair. So x − y is in V for all x, y in R. For x, y in different classes, x − y has sum 1 on the class of x. Contradiction.

---

## 5. [RR] (H1) and (H2) for M_5 and M_3^c

**M_5, (H1). correct.** [E1] Lemma 3.1 (a) defines d(x, y) = min(4, min over b in B_0 of d(x, b) + d(b, y)) and checks the four kinds of triangles. Each check uses only "if a term is the cap, the inequality is clear" and the triangle inequality inside B_1, B_2. Both work with the cap 5. The linear orders amalgamate by [R] Lemma 3.1. So the age has strong amalgamation, and [R] Lemma 3.2 (c) gives (H1).

**M_5, twin types. correct.** In both structures of the definition, the triangle is (e, c, c). It is metric for all c in {1, ..., 5} if and only if e <= 2c for all c, that is, e <= 2. The program finds the distances 1 and 2 (rerun below).

**M_5, (H2). correct.** For D = d(x, y) >= 3, f is a Katetov function on X ∪ {x, y}: pairs in X are triangles of X ∪ {x}; (2, d(x, s), d(x, s)) is metric; (D − 2, d(y, s), d(y, s)) is metric because D <= 2 d(y, s); (2, D − 2, D) is metric; D − 2 >= 1. The point z directly above x has the type of x over X, d(x, z) = 2 (a twin pair) and d(z, y) = D − 2 >= 1. Induction on D gives a chain. Lemmas 2.3 and 2.2 give (H2) for every length.

**M_3^c, (H1). correct.** I checked (i), (ii), (iii) of [RR] lines 114 to 116.
(i): b ≠ b' since d(x, b) = 3 ≠ 1; the triangle (b, b', y) has two sides 3, so d(b, b') = 1; then (x, b, b') = (3, 1, 1) is not metric. The case d(x, b') = 3, d(y, b') = 1 is symmetric.
(ii): with d(x, y) = 1, (i) gives |p − q| <= 1, and the perimeter is at most 7 < 8; with d(x, y) = 2, (p, q) ≠ (3, 3), so the triangle is metric and has at most one side 3.
(iii): two sides are at most 2, so only (1, 1, 3) can be bad; the argument with b, b' and (i) gives the forbidden triangle (3, 3, d(y', b)) with d(y', b) in {2, 3} inside B_2.
If B_0 is empty, all cross distances are 2, and every triangle is (2, 2, c) or inside one part.

**M_3^c, (H2). correct after repair (Repair 3).** The distance cases are right: (1, c, c) is allowed for c <= 3; for D = 3, (3, c, c) is allowed only for c = 2; the triangles (1, 2, 2), (2, 2, 2), (1, 2, 3) and (2, 2, d(s, s')) are allowed. But a twin pair over X needs the same type over X, and this includes the cut of X. The text does not place z in the order. Repair: put z directly above x. Then z has the type of x over X. With this, (x, z) and (z, y) (D = 2), or (x, z) and the case D = 2 for (z, y) (D = 3), are chains of twin pairs.

**COMPUTED (reruns).**

    RAYON_NUM_THREADS=2 perl -e 'alarm shift; exec @ARGV' 300 ./target/release/examples/ramsey_r4 check metric3c 5 3 2
      structures with 0, ..., 4 points: [1, 1, 3, 20, 272]
      the same by brute force:          [1, 1, 3, 20, 272]
      twin types (1): [2 points; R0 = [[1, 0], [0, 1]]; R1 = []; R2 = []]
      closed under substructures up to 5 points: true
      one-point amalgamation over bases with at most 3 points: amalgamation true, strong true (10.2 s)
      primitive on tuples of length 1: true (1 orbits, at most 7 orbitals, 0.0 s)
      primitive on tuples of length 2: true (3 orbits, at most 355 orbitals, 2.9 s)
    ... ramsey_r4 check metric5 4 2 1
      structures with 0, ..., 4 points: [1, 1, 5, 95, 6321]
      the same by brute force:          [1, 1, 5, 95, 6321]
      twin types (2): [... R1 = [[1, 0], [0, 1]] ..., ... R0 = [[1, 0], [0, 1]] ...]
      closed under substructures up to 4 points: true
      one-point amalgamation over bases with at most 2 points: amalgamation true, strong true (6.2 s)
      primitive on tuples of length 1: true (1 orbits, at most 11 orbitals, 0.0 s)

(R0 is the distance 1, R1 the distance 2.)

**COMPUTED (new): the chains of twin pairs.** `h2_chain.py` (same scratchpad folder) takes random spaces with 4 to 9 points, a random set X and a random pair x ≠ y with the same type over X, and builds the chain of the proof (with z directly above the current point). It checks every new point with the Katetov test and the amalgamation of Section 6.5.

    python3 -I .../check06/h2_chain.py 1
    U5: 3000 pairs with the same type over X joined by chains of twin pairs; pairs by distance: {1: 598, 2: 714, 3: 601, 4: 606, 5: 481}
    M3c: 3000 pairs with the same type over X joined by chains of twin pairs; pairs by distance: {1: 1518, 2: 998, 3: 484}

---

## 6. [RR] Theorems 5.7 and 5.10

### 6.1 Tools

- *New points* ([RR] line 165). correct. The structure on Y and the new point is in the class by (D3); strong amalgamation with Z over Y (Section 5) gives the distances to Z minus Y; the order is free.
- *(R1)* ([RR] line 206). correct. For a pair with {a_1, b_1} < {a_2, b_2}, rename inside each position so that the larger point is b_i. The product changes only its sign. Then b_i is directly above a_i among the four points, has the distances of a_i to the other position (the four cross distances are equal), and (a_i, b_i) has a twin type. Lemma 2.1 with X empty applies. The cog is (a_1 − b_1) ⊗ (a_2 − b_2).
- *Lemma 5.1.* correct. The line has steps t_(i+1) − t_i in {1, 2}. A triangle with two points in one line and one in the other is (d, r, r) with d <= δ <= 2r. The window embeds over {x, x', y, y'}. The telescoping identity is bilinear.
- *Proposition 5.2.* correct. u' = Σ_x r_x(u) (x, w) = 0. The column sums give the products (x − x_0) ⊗ (y − w) with four cross distances r and x, x_0 < y, w.
- *Lemma 5.6.* correct. min(·, 4) and min(·, 2) are 1-Lipschitz; the cases a = 5 (resp. a = 3) use c <= 5 <= 4 + 1 (resp. c <= 3 <= 2 + 1); in M_3^c no triangle with two values at most 2 is forbidden.

### 6.2 Proposition 5.5. correct

The centre w: two points of R give (2, 2, d) with d <= 4; R and L minus R give (2, 3, d); two points of L minus R give (3, 3, d). E_x: the four kinds of triangles of [RR] line 192 are all; d(x, w) is 2 if x is in R and 3 otherwise. First step: the row sum at x is 0, which gives the products; each has d(x, E_x) = 2, four cross distances 1, d(p, p_x) <= 2 and {x, E_x} < {p, p_x}. Second step: the E's lie below all right atoms and w lies above them, so {e, e_p} < {p, w}; d(e, e_p) <= d(e, w) + d(w, e_p) = 2; d(p, w) = 2.

### 6.3 Theorem 5.7. correct

- *r >= 3:* Proposition 5.2, since 2r >= 6 > 5.
- *(R2):* the triangles (2, 2, d(x, x')), (2, 2, 2), (2, D − 2, 2), (2, D − 2, D) are all; both new products satisfy (R1). In Theorem 5.7 every product has one side at distance exactly 2 (d(p, G_p), d(x, F_x), d(x, E_x), d(e, e_p), d(p, w)) and the other side at distance at most 4. So (R1) and (R2) cover all products.
- *r = 1:* G_p is adjacent to the partners of p and d(p, G_p) = 2. The column sum at p gives the products. A later G_(p') has d(G_(p'), G_p) = min(d(p', G_p), 4) <= 4. So the right atoms of the new vector have pairwise distance at most 4, and Proposition 5.5 applies. If a point is both a left and a right atom, only its right occurrence is replaced; this does not change the argument.
- *r = 2:* after the two truncation stages the left atoms are disjoint from the right atoms, and each side has pairwise distances at most 4. The values of w (2 on the right atoms, 3 on the other current points) form a Katetov function, since every triangle (2, 2, c) has c <= 4. For E_x, the points with value 2 have pairwise distance at most 4: two right atoms (<= 4); x and a partner (2); w and a right atom (2); w and x (3); an earlier E with any of P(x), x, w (2 or 3, since these points existed before it); two earlier E's (2). So E_x exists. After the replacement, all left atoms have pairwise distance 2 and distance 2 to w, so every centre product satisfies (R1).
- *The second sentence* follows from the criterion, [T] Corollary 6.12 and Section 3.1.

### 6.4 Propositions 5.3, 5.8, 5.9 of [RR] and Theorem 5.10. correct

- *Proposition 5.3 ([RR]).* The window triangles are (2, 2, c) with c <= 3 and the line triangles (1, 1, 2), (1, 2, 3). Each step product satisfies (R1) with the twin type 1. The cone point w exists by (a).
- *Proposition 5.8.* (R2') splits a side at distance 2 through a point adjacent to the four points; applied to both sides, it reduces every product with four cross distances 1 and inner distances at most 2 to (R1). After the truncations every atom has distance at most 2 to every other atom, so w adjacent to all atoms exists, and the centre products have inner distances at most 2 and 1.
- *Proposition 5.9.* (A): I checked the four kinds of triangles of [RR] line 220. The key case is a partner y and a point y' with d(p, y') = 3; then y, y' lie in the clique N_3(p), so d(y, y') = 1 and the new triangle is (3, 2, 1). (B): I checked the list of [RR] line 221 and found it complete: the pairs of points of Y are (x, p), (x, q), (x, y), (x, x''), (p, p'), (p, q), (p, y), (p, x''), (q, q'), (q, y), (q, x''), (y, y'), (y, x''), (x'', x'''). The case (p, y) with value 1 because of another partner p' uses d(p, y) >= 2 from the triangle (p, p', y). (C): the triangles (3, 3, 1), (1, 1, c), (3, 1, 2), (3, 1, 3) are all. Every product has four cross distances 3 and inner distances 1, so it is a cog by Lemma 2.1.
- *Theorem 5.10.* M_3^c has one orbit of points and the three orbits Q_1, Q_2, Q_3 of pairs. The three propositions, the criterion, [T] Corollary 6.12 and Section 3.3 give the claim for d <= 2. Proposition 5.4 of [RR] is a special case: v_k is balanced (each x_i and each y_j occurs once with +1 and once with −1, at the same entry).

### 6.5 COMPUTED: a simulation of all constructions of Section 5 (new)

`metric_sim.py` (scratchpad folder `/private/tmp/claude-501/-Users-jingjieyang-spaces-with-atoms/51b276f1-d47b-42a2-a148-151cee8a726c/scratchpad/check06/`, not in the repository) does the following. It builds a random space S in the class (U_5 = M_5, or M_3^c) with 5 to N points and a random order. It takes a random non-zero balanced vector u of Q_r with support in S, over Q (exact fractions). Then it runs the construction of the proof: Proposition 5.2 with Lemma 5.1 (U_5, r = 3, 4, 5), Theorem 5.7 for r = 1 (with Proposition 5.5) and r = 2, and Propositions 5.3, 5.8, 5.9 of [RR] (M_3^c, r = 2, 1, 3). For every new point it checks that the prescribed values on Y give only allowed triangles with two points of Y, extends the distances to the other points by the amalgamation formula of [E1] Lemma 3.1 (a) (cap 5) or of [RR] Section 3.3, and checks the whole space again. For every step it checks the identity "old vector − new vector = the listed sum of products". It splits products with (R2), (R2') or the lines of Lemma 5.1 and of Proposition 5.3, adding the points of the proof. At the end it checks u = the sum of all products, and that every product satisfies (R1). It also runs Proposition 5.9 on the alternating cycles S_k of [RR] Proposition 5.4 for k = 3, ..., 8 (and checks that S_k is in the age).

    python3 -I .../check06/metric_sim.py SEED 400        for SEED = 1, 2, 3   (N = 10)
    python3 -I .../check06/metric_sim.py 11 300 13                           (N = 13)

Output for seed 11 (the other three runs have the same form, with 400 vectors per line and no failure):

    U5 Q_1: 300 random balanced vectors checked (largest balanced dimension 28)
    U5 Q_2: 300 random balanced vectors checked (largest balanced dimension 27)
    U5 Q_3: 300 random balanced vectors checked (largest balanced dimension 33)
    U5 Q_4: 300 random balanced vectors checked (largest balanced dimension 37)
    U5 Q_5: 300 random balanced vectors checked (largest balanced dimension 34)
    M3c Q_1: 300 random balanced vectors checked (largest balanced dimension 40)
    M3c Q_2: 300 random balanced vectors checked (largest balanced dimension 42)
    M3c Q_3: 300 random balanced vectors checked (largest balanced dimension 23)
    M3c Q_3: alternating cycle S_3 checked
    ... (the same for S_4 to S_8)

*Negative controls* (`metric_neg.py`, seed 7, 300 vectors each): each control changes one rule of a proof.

    control 1 (U5 Q_1, Prop 5.5 without the truncated copies): 10 of 300 instances fail; messages: {'Prop 5.5: hypothesis fails': 10}
    control 2 (U5 Q_2, Theorem 5.7 r = 2 without truncation): 33 of 300 instances fail; messages: {'r=2: atoms not within distance 4': 33}
    control 3 (M3c Q_3, step (B) with value 3 for the other right atoms): 68 of 300 instances fail; messages: {'Prop 5.9 (B): triangle (1,3,1) not allowed': 66, ...}
    control 4 (M3c Q_3, step (A) with value 2 for the partners): 300 of 300 instances fail; messages: {'Prop 5.9 (A): not R1': 300}
    control 5 (M3c Q_3, step (B) with value 2 for all unreplaced left atoms): 300 of 300 instances fail; messages: {'Prop 5.9 (B): triangle (3,2,3) not allowed': 300}

So the checks detect a wrong rule. With the rules of [RR], no check fails.

---

## 7. Nits

- **N1** ([G] lines 434, 501). A_3 shows that "Ramsey" and "invariant cone" are not necessary for the claim only for d <= 2 and characteristic not 2. See Section 2.3.
- **N2** ([G] lines 347 to 349). The proof of Theorem 4.6 refers to HEX Lemma 4.3 and says "the proof is the same" and "the checks are the same". The statements are true, but a reader must redo Claim (C) with ⊏_Q in place of the order of the positions. Sections 1.4 to 1.6 do this.
- **N3** ([G] line 447). "If C' agrees with C on one triple ..." covers only the case in which C' agrees with C somewhere. The other case gives C' = C^rev by the same argument with C^rev.
- **N4** ([G] line 410). "c is below all points of X in its cut of S" means: below the points of X that lie in the cut of S of P. Points of X in other cuts are not constrained.
- **N5** ([RR] line 48). The definition of a twin type compares c on (x, u) and on (x, v). If the language had unary relations, the 1-types of u, v and of the point 1 of c would also have to agree. All seven structures of [RR] have no unary relations, so nothing changes.
- **N6** ([RR] line 165 and Section 5). "Current set of points" is not defined. The proofs work for every finite set Z that contains the support and the earlier new points; the simulation of Section 6.5 keeps all points ever created.
- **N7** ([RR] line 220). "for all other current points y" includes the points that earlier steps replaced. The triangle check holds for them too (the clique argument for N_3(p) holds for every point).

---

## 8. What I did not check

- The Ramsey citations of [RR] ([NVT] Theorem 13, [ABH] Theorem 4.19 and Table 1, [B] Theorem 1.3, Corollaries 1.4 and 1.8). No conclusion that I checked depends on them: Theorems 5.7 and 5.10 give W = W^ for d <= 2 without the Ramsey property.
- [RR] Sections 3.2 and 3.4 (PL, PG, 2P, GL, L3), Section 4, Section 7 (except the two reruns of Section 5), and the hand check of the undecided PL instance (line 392).
- [RR] Proposition 5.4 as a separate statement (it is a special case of Proposition 5.9; the simulation runs it for k = 3 to 8).
- [G] Corollary 4.9 (a), (b), (d), (e) (I checked only (c) and the general argument, Section 2.1). The bullet of [G] line 461 on Corollary 4.9 for A_4.
- [G] Lemma 6.1 and the remark on twisted coefficients ([G] line 457).
- YBK Theorem 8.14 and YBK Lemmas 8.8, 8.9 (CITED through [T] and the note).
- The COMPUTED claims of [G] Section 10 other than the reruns of Sections 1.7, 2.4 and 3.
- The scripts of Sections 1.7, 5 and 6.5 are random tests. They do not replace the proofs; they test the proofs on finite instances. They are in the scratchpad of this session, not in the repository.
