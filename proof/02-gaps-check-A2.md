# Check A2 of [G]: Section 4.5 (T2) and Corollary 4.8 for T2

This report checks lines 299 to 335 of `proof/02-gaps.md` ([G]) and Corollary 4.8 of [G] for T2 only.
I am an adversarial checker. I went through every step against the definitions of [T], Definitions 6.1 and 6.2, and of [G], Section 4.1.

**Scope (decision of the user).** I do not check T3 (Theorem 4.6, Remark 4.7), reducts, the field dependence, or sharper versions of Conjecture 2.14. As instructed, I take the STATEMENTS of Lemmas 4.1, 4.2, 4.3 of [G] as given. Another agent checks them. So every verdict below is conditional on these three statements.

**Marks.** PROVED: I give or verify a complete argument. CITED: with the exact place. COMPUTED: with the exact command and output.

## 0. Result

| Claim | Verdict | Remark |
|---|---|---|
| Fact (a): T2 has (H1) | correct | CITED, the note, Lemma `lem:poset-extension` (line 712 of `experiment.tex`). I read its proof. |
| Fact (b): (B) and (D3) | correct | |
| Fact (c): twin pairs | correct | The text "transitivity holds because z'' copies z" is short. Section 2 gives the full case analysis. |
| The facts on q(j, k) | correct | |
| Theorem 4.5, case m = 1 | correct | |
| Theorem 4.5, Stage 1 | correct | y'' is in the age; hypotheses (i), (ii) of Lemma 4.1 hold exactly. |
| Theorem 4.5, Claim (C) | correct | The inner induction of Case 2 is not needed (Remark R2). |
| Theorem 4.5, Stage 2 | correct | z* is in the age; hypotheses (i), (ii) of Lemma 4.3 hold exactly, also for q(k, m) = ∥. |
| Corollary 4.8, for T2 | correct after a one-line repair | The proof does not say why the switch hypothesis of Corollary 6.14 of [T] holds. It follows from Lemma 6.11 (iii) of [T]. |

I found no error. The hand tests of Section 5 and the computations of Section 6 agree with the proof.
The proof of Theorem 4.5 uses neither the Ramsey property nor (H2).

---

## 1. Conventions used in this check

- T2 = (A; ⊏, <). Its age is the class of finite sets with a strict partial order ⊏ and a linear order < with x ⊏ y ⇒ x < y.
- The type of a pair (x, y) with x ≠ y is given by two data: x < y or y < x; and x ⊏ y, y ⊏ x or x ∥ y. T2 has no unary relations.
- Q is a G_S-orbit of S-increasing m-tuples. So the entries of a tuple are outside S and increase in <.
- A *switch* of a 1-tuple z over D (D finite, D ⊇ S ∪ {z}) is a point z'' ≠ z with an automorphism π that fixes D \ {z} and maps z to z'' ((sw1), (sw2); (sw3) is empty for m = 1).
- A *twin pair over S* is a pair (z, z') whose G_S-orbit is a duo orbit of the G_S-orbit of z ([G], Section 4.1; [T], Definition 6.2).

By (B) and homogeneity, a bijection between finite subsets of A is the restriction of an automorphism if and only if it preserves the types of all pairs. I use this without comment.

## 2. Facts (a), (b), (c)

**Fact (a). correct.** [G] cites Lemma `lem:poset-extension` of the note (line 712). It states strong amalgamation for the structure of row `row:poset-extension` (line 696), whose age is exactly the age of T2 (lines 699 to 701). It concludes no algebraicity by `thm:no-algebraicity-strong-amalgamation`. I read the proof (lines 755 to 825): gluing, a common linear order L, the transitive closure E_D of E_1 ∪ E_2 (irreflexive since E_D ⊆ L), the "shortcut" argument that E_D agrees with E_1 on T_1 and with E_2 on U. I found no gap.

**Fact (b). correct.** Every relation is binary. Each axiom (irreflexivity, transitivity of ⊏; irreflexivity, totality, transitivity of <; x ⊏ y ⇒ x < y) has at most three variables. So a finite structure is in the age if and only if all its substructures with at most three points are.

**Fact (c). correct.** I give the complete argument, because the text of [G] is short.

**Lemma A (fact (c)). PROVED.** Let z ∉ S and let z' ≠ z lie in the G_S-orbit of z. Then (z, z') is a twin pair over S.

*Proof. The proof builds, for every finite D, a switch z'' of z over D with (z, z'') in the G_S-orbit of (z, z').* Let D be finite with D ⊇ S ∪ {z}. Let Y be D with one new point z'':
- in <, z'' is directly next to z (no point of D between them), above z if z < z' and below z if z' < z;
- for y ∈ D \ {z}, the pair (z'', y) has the ⊏-relation of (z, y);
- z ⊏ z'' if z ⊏ z'; z'' ⊏ z if z' ⊏ z; z ∥ z'' if z ∥ z'.

*Y is in the age.* Irreflexivity is clear. Transitivity: take a chain x ⊏ y ⊏ w in Y that contains z''. If it does not contain z, the bijection that sends z'' to z and fixes D \ {z} preserves ⊏ on D \ {z} ∪ {z''}, and the chain maps to a chain in D. So x ⊏ w. If the chain contains z and z'', there are six orders of the two points in the chain:
- (z, z'', w): z'' ⊏ w gives z ⊏ w (copy). (z'', z, w): z ⊏ w gives z'' ⊏ w (copy).
- (x, z, z''): x ⊏ z gives x ⊏ z''. (x, z'', z): x ⊏ z'' gives x ⊏ z.
- (z, y, z''): y ⊏ z'' gives y ⊏ z, against z ⊏ y. (z'', y, z): z'' ⊏ y gives z ⊏ y, against y ⊏ z. These chains do not occur.

In the first two lines, w = z or x = z'' would need both z ⊏ z'' and z'' ⊏ z; at most one of them holds. So these chains have three distinct points.

So ⊏ is a strict partial order on Y. The order < extends ⊏: for y ∈ D \ {z}, the pair (z'', y) has the type of (z, y) also in <, since no point of D lies between z and z''. For the pair (z, z''): if z ⊏ z'' then z ⊏ z', so z < z', so z < z''. The case z'' ⊏ z is symmetric.

*z'' is a switch.* Since Y is in the age and A is homogeneous, there is a copy of z'' in A over D. The map that fixes D \ {z} and sends z to z'' preserves all pair types. So it extends to π. Also z'' ∉ D.

*Same orbit.* The map that fixes S ∪ {z} and sends z' to z'' preserves pair types: (z'', s) has the type of (z, s), which is the type of (z', s); and (z, z'') has the type of (z, z') by construction. So (z, z'') is in the G_S-orbit of (z, z'). ∎

This covers the comparable case (z ⊏ z' or z' ⊏ z) as well as the incomparable case.

**Facts on q. correct.** For j < k and a ∈ Q we have a_j < a_k, so a_k ⊏ a_j is impossible. Hence q(j, k) ∈ {⊏, ∥}. It does not depend on a, since Q is one orbit. Transitivity of q is transitivity of ⊏.

## 3. A one-point extension lemma

Stage 1 and Stage 2 both add a point with the same kind of prescription. I check this once.

**Lemma E (one-point extension). PROVED.** Let D be a finite subset of A. Let L, U ⊆ D such that (1) L is closed downwards in D under ⊏, and U is closed upwards; (2) every element of L is ⊏-below every element of U; (3) there is a place in the order < of D (a cut) such that every element of L is below it and every element of U is above it. Let n be a new point at this place, with u ⊏ n exactly for u ∈ L, n ⊏ w exactly for w ∈ U, and n ∥ every other point of D. Then D ∪ {n} is in the age of T2. So n can be chosen in A.

*Proof. The proof checks the axioms on chains that contain n.* By (2) and irreflexivity, L ∩ U = ∅. So the prescription is consistent. Chains: u ⊏ n ⊏ w gives u ∈ L, w ∈ U, so u ⊏ w by (2). x ⊏ u ⊏ n gives u ∈ L, so x ∈ L by (1), so x ⊏ n. n ⊏ w ⊏ x gives x ∈ U by (1). A chain n ⊏ x ⊏ n would put x in L ∩ U. The order < extends ⊏ by (3). Then homogeneity gives n in A over D. ∎

## 4. Theorem 4.5

### 4.1 Case m = 1 and the induction

**correct.** For m = 1, del_1 maps to the empty tuple, so BLin_F(Q) is the set of vectors with coefficient sum 0. It is spanned by the differences x − y with x ≠ y in Q. By Lemma A, (x, y) is a twin pair, and cog(x, y) = x − y. The induction for m ≥ 2 assumes MS(S', m − 1) for all finite S'. This contains MS(S ∪ {z}, m − 1), which Lemmas 4.1 to 4.3 need. (H1), (B), (D3) hold by facts (a), (b). So Lemmas 4.1, 4.2, 4.3 apply. Lemma 4.2 gives v_0 with unique positions.

### 4.2 Bookkeeping of Stage 1

These facts are implicit in [G]. I state and check them, because Claim (C) and Stage 2 depend on them.

**Lemma B (bookkeeping). PROVED.** During Stage 1 the following hold.
(F1) A replacement by Lemma 4.1 removes exactly the atom y and adds exactly the atom y''. No other atom appears or disappears.
(F2) Every atom has one position. Its relations to S (in ⊏ and in <) are those of a_j, where j is its position.
(F3) When position k is treated, all atoms at positions j < k are processed, and all atoms at positions j > k are atoms of v_0 (original atoms).
(F4) A processed atom is never removed. An atom that is present at time t_2 was present at every earlier time t_1 at which it already existed. In particular, an atom present at time t_2 was present when y'' was created (t_1 < t_2), or it was created after y''.
(F5) If two atoms lie in a common tuple at positions j < k, then they are related like a_j and a_k.

*Proof.* (F1): v' = v − I_y(w) + I_y''(w). The tuples of I_y''(w) contain the new point y'', so nothing cancels. The tuples of v − I_y(w) are the tuples of v without y at position k. By unique positions, y is in no other tuple. An atom x ≠ y that occurs only in tuples with y still occurs in I_y''(t). (F2): all tuples are in Q (Lemma 4.1), and y'' is new. (F3): the positions are treated in increasing order, and each original atom of a position is processed once. (F4): an atom is removed only when it is processed as "the next atom y", and processed atoms are not treated again. (F5): the tuple is in Q. ∎

### 4.3 Stage 1

**Age. correct.** Apply Lemma E with L = Low(y), U = Up(y), and the place directly above y in < (with respect to D = S ∪ current atoms).
- Low(y) is closed downwards (if u' ⊏ u ⊑ p then u' ⊏ p). Up(y) is closed upwards.
- Every u ∈ Low(y) has u ⊏ y: u ⊑ p ⊏ y. Every w ∈ Up(y) has y ⊏ w. So u ⊏ y ⊏ w gives (2).
- u ⊏ y gives u < y, so u is below the place. y ⊏ w gives y < w with w ∈ D \ {y}. No point of D lies between y and the place. So w is above it. This gives (3).
- y ∉ Low(y) ∪ Up(y), since y ⊑ p ⊏ y is impossible. So y'' ∥ y.

**Hypothesis (i) of Lemma 4.1. correct.** y'' is new, so y'' ∉ S ∪ P ∪ {y}. For p ∈ S ∪ P (p ≠ y): the order agrees, since p ∈ D and no point of D lies between y and y''. If p ⊏ y then p ∈ Low(y), so p ⊏ y''. If y ⊏ p then p ∈ Up(y), so y'' ⊏ p. If p ∥ y then p ∉ Low(y) (its elements are ⊏ y) and p ∉ Up(y) (its elements are ⊐ y), so p ∥ y''. The three cases are exhaustive, so (y'', p) has the type of (y, p).

**Hypothesis (ii). correct.** y'' and y have the same pair types to S, so they lie in one G_S-orbit. They are distinct. Lemma A applies.

**Current atoms.** Low(y), Up(y) and P are taken with respect to the current vector and the current set D. This is what Lemma 4.1 needs: its hypothesis (i) concerns the partners in the current vector. Atoms replaced earlier are not in D, and the proof never uses relations to them.

**Remark R1 (Up relations need not be minimal).** An original atom w at position k can satisfy p ⊏ w for an original atom p at a position j > k (they lie in different tuples). If p is a partner of y with y ⊏ p, then w ∈ Up(y) and y'' ⊏ w. This is allowed: Lemma 4.1 says nothing about w, and Stage 2 does not need minimal Up relations. Claim (C) only controls the points below processed atoms.

### 4.4 Claim (C)

**Statement.** Let y'' be a processed atom at position k. Let u be a point of S, or an atom at the time when y'' is created, or a point created later in Stage 1. If u ⊏ y'', then u ∈ S, or u is an atom at a position j < k with q(j, k) = ⊏.

**Verdict: correct.** The induction is on the creation time of y''. The induction hypothesis is (C) for every processed atom created earlier, for all u of its three kinds.

*Case 1: u ∈ D at the creation of y''.* Then u ∈ Low(y): u ⊑ p with p ∈ S ∪ P and p ⊏ y.
- p ∈ S, u ∈ S: done. p ∈ S, u an atom at position j: by (F2), a_j ⊑ p ⊏ a_k; u ≠ p since u ∉ S, so a_j ⊏ a_k, which gives j < k (in particular j ≠ k) and q(j, k) = ⊏.
- p a partner at position j': by (F5), p ⊏ y gives j' < k and q(j', k) = ⊏. By (F3), p is processed and was created before y''. If u = p, done. If u ⊏ p: by (F4), u is in S, or an atom at the creation of p, or created after p. So (C) for p applies: u ∈ S, or u is at a position j < j' with q(j, j') = ⊏, and then q(j, k) = ⊏.

*Case 2: u = x'' created after y''.* x is at a position k_x ≥ k (positions are treated in increasing order). By (F4), y'' is in D at the creation of x''. So x'' ⊏ y'' gives y'' ∈ Up(x): y'' ⊒ p with p ∈ S ∪ P(x) and x ⊏ p.
- p ∈ S: then p ≠ y'', so a_(k_x) ⊏ p ⊏ a_k, so k_x < k. Contradiction.
- p a partner of x at position j_p: x ⊏ p gives j_p > k_x ≥ k, so p ≠ y'' and p ⊏ y''. By (F3), p is an original atom. By (F4), p was present at the creation of y''. Case 1 gives j_p < k. Contradiction.

So Case 2 does not occur, and (C) holds.

**Remark R2.** [G] treats in Case 2 also a partner p "created after y''" by an inner induction. By (F3) this case is empty: the partners of x above x are at positions greater than k_x, which are untreated. The inner induction is correct but not needed.

**The parenthetical remark of [G]** ("every atom that is present at a later time was present when y'' was created, or was created later") is (F4). It is correct.

**Remark R3 (new points).** "A new point" means a point outside D. It could coincide with an atom that was removed earlier. This does no harm: Lemma 4.1 needs only z' ∉ S ∪ P ∪ {z}, and (F1) to (F5) and (C) hold as stated. One can also avoid it: by (H1) the realisations of a type over D form an infinite set.

### 4.5 Stage 2

Let D = S ∪ all atoms after Stage 1, and a ∈ Q.

**Age. correct.** Apply Lemma E with L = Low*, U = Up*, and the place "in the cut of S of position m, above all atoms of this cut".
- (1): both sets are unions of down-sets, respectively up-sets.
- (2): u ⊑ y with y at a position k < m, q(k, m) = ⊏, and w ⊒ s with s ∈ S, a_m ⊏ s. By (F2), y ⊏ s because a_k ⊏ a_m ⊏ s. So u ⊏ w. And u ⊑ s' with s' ∈ S, s' ⊏ a_m: then s' ⊏ a_m ⊏ s, so u ⊏ w.
- (3): if u ⊑ y with y at position k < m, then y is in the cut of S of position k, which is the cut of position m or a lower one, because a_k < a_m. In the first case y is below the place, since the place is above all atoms of this cut. In the second case a point of S separates them. So u ≤ y < z*. If u ⊑ s' with s' ⊏ a_m, then s' < a_m, so s' is below the cut and u < z*. If w ⊒ s with a_m ⊏ s, then s is above the cut, so w > z*.

**Relations of z* to S. correct.** The order: z* is in the cut of position m. If s' ⊏ a_m then s' ∈ Low*. Conversely, if s' ∈ S ∩ Low*: s' cannot be an atom; s' ⊏ y with y at position k, q(k, m) = ⊏, gives s' ⊏ a_k ⊏ a_m; s' ⊑ s with s ⊏ a_m gives s' ⊏ a_m. If a_m ⊏ s then s ∈ Up*. Conversely s ∈ Up* gives a_m ⊑ s_0 ⊑ s, so a_m ⊏ s. So z* has the pair types of a_m to S, and z* lies in the G_S-orbit of every atom at position m.

**Hypothesis (i) of Lemma 4.3. correct.** z* is new, so it is outside S and outside the atoms. Let z be an atom at position m and y ∈ P_m(z). Since m is the last position, y is at a position k < m in a common tuple with z.
- Points of S: shown above.
- Order: y < z by (F5); y < z* by (3) above (y is in the cut of position k).
- q(k, m) = ⊏: y ⊏ z by (F5), and y ∈ Low*, so y ⊏ z*.
- q(k, m) = ∥: y ∥ z by (F5). Suppose y ∈ Up*: s ⊏ y with a_m ⊏ s; by (F2) a_m ⊏ s ⊏ a_k, against a_k < a_m. Suppose y ∈ Low*. Sub-case y ⊑ y_2 with y_2 at position k_2 < m, q(k_2, m) = ⊏. If y = y_2, then k = k_2 and q(k, m) = ⊏, a contradiction. If y ⊏ y_2: y_2 is processed (k_2 ≤ m − 1), and by (F4) y was present at the creation of y_2 or was created later. So (C) applies to y_2 and u = y: y is not in S, so its position k satisfies k < k_2 and q(k, k_2) = ⊏. With q(k_2, m) = ⊏ this gives q(k, m) = ⊏, a contradiction. Sub-case y ⊑ s with s ∈ S, s ⊏ a_m: y ≠ s, so a_k ⊏ s ⊏ a_m, a contradiction. So y ∥ z*.

So (z*, y) has the type of (z, y) for every y ∈ S ∪ P_m(z).

**Hypothesis (ii). correct.** z and z* are distinct points of one G_S-orbit. Lemma A applies.

The relation between z* and the atoms at position m is not prescribed by Lemma 4.3, and it plays no role. (In fact z* ∥ all of them, by (C) and (F2).)

**Conclusion.** By Lemma 4.3, the vector after Stage 1 is in Cog_F(Q). Lemma 4.2 and every replacement of Stage 1 change v by an element of Cog_F(Q). So v ∈ Cog_F(Q). Theorem 4.5 holds, given the statements of Lemmas 4.1 to 4.3.

**Why Stage 1 is needed.** Without Stage 1, an atom y at a position k with q(k, m) = ∥ can be ⊏-below an atom y_2 at a position k_2 with q(k_2, m) = ⊏ (from a different tuple). Then y ∈ Low* and (i) fails. Example 5.2 shows such a vector.

## 5. Hand tests

### 5.1 The hexagon on the crown (S empty, m = 2, Q = comparable pairs)

Points x_1 < x_2 < x_3 < y_1 < y_2 < y_3, with x_i ⊏ y_i and x_i ⊏ y_(i+1) (indices modulo 3), and no other relation. Let
h = (x_1,y_1) − (x_1,y_2) + (x_2,y_2) − (x_2,y_3) + (x_3,y_3) − (x_3,y_1).
Every x_i and every y_j occurs once with + and once with −, so h is balanced. Unique positions hold.

*Stage 1 (position 1).* For x_1: P = {y_1, y_2}. No point of S ∪ P is below x_1, so Low(x_1) = ∅. Up(x_1) = {y_1, y_2}: no point of D is above a y_j. So x_1'' is directly above x_1 in <, ⊏-below y_1 and y_2, and ∥ to x_1, x_2, x_3, y_3. Lemma 4.1 (i) holds. The same for x_2 and x_3. After Stage 1 the crown has the same shape, with x_i'' in place of x_i.

*Stage 2.* q(1, 2) = ⊏. Low* = {x_1'', x_2'', x_3''} (nothing is below them). Up* = ∅. z* is above all six atoms in <, above the three x_i'' in ⊏, and ∥ to the y_j. For y_j the partners are x_j'' and x_(j−1)''; both are ⊏ y_j and ⊏ z*, and below both in <. So Lemma 4.3 applies.

*The three cogs.* The slices at y_1, y_2, y_3 are x_1'' − x_3'', x_2'' − x_1'', x_3'' − x_2''. Lemma 4.1 gives
h = cog((x_1'',y_1),(x_3'',z*)) + cog((x_2'',y_2),(x_1'',z*)) + cog((x_3'',y_3),(x_2'',z*)),
where cog((x,y),(x',z*)) = (x,y) − (x',y) − (x,z*) + (x',z*). I expanded the sum by hand: the six terms with z* cancel, and the rest is h.
I also checked by hand that the orbit of ((x_1'', y_1), (x_3'', z*)) is a duo orbit: over any D, take b_2 directly above y_1 with the relations of y_1 and b_2 ∥ y_1, then b_1 directly above x_1'' with the relations of x_1'' to D ∪ {b_2} and b_1 ∥ x_1''. Both exchange maps preserve pair types. This agrees with Step 4 of Lemma 4.1.

### 5.2 Triples with q(1,3) = ⊏, q(2,3) = ∥ (and q(1,2) = ∥)

Points, in the order <: x_2 < x_2' < y_2 < y_2' < x_1 < x_1' < y_1 < y_1' < z_1 < z_1' < z_2 < z_2'. Relations: x_1, x_1' ⊏ z_1, z_1'; x_2, x_2' ⊏ z_2, z_2'; y_2 ⊏ x_1, and hence y_2 ⊏ z_1, z_1'. Nothing else. This is a partial order and < extends it. Let
v = (x_1 − x_1') ⊗ (y_1 − y_1') ⊗ (z_1 − z_1') + (x_2 − x_2') ⊗ (y_2 − y_2') ⊗ (z_2 − z_2').
All 16 tuples are in Q (y_2 ∥ z_2, z_2'), and v is balanced.

*Without Stage 1 the merging fails.* Low* would contain x_1 and then y_2. So z* would be above y_2, while y_2 ∥ z_2 and y_2 is a partner of z_2.

*Stage 1.* For x_1: P = {y_1, y_1', z_1, z_1'}; Low(x_1) = ∅; Up(x_1) = {z_1, z_1'}. So x_1'' is directly above x_1 in <, ⊏-below z_1 and z_1', and ∥ to all other points of D. In particular y_2 ∥ x_1''. The same for x_1', x_2, x_2'. For y_1: Low(y_1) = Up(y_1) = ∅ (its partners at position 1 are ∥ y_1, and those at position 3 are ∥ y_1). So y_1'' is ∥ to all points. The same for y_1', y_2, y_2'. Claim (C) holds: nothing is below a processed atom.

*Stage 2.* Low* = the four processed atoms of position 1. Up* = ∅. z* is above all atoms in <, above the atoms of position 1 in ⊏, and ∥ the rest. For z ∈ {z_1, z_1', z_2, z_2'}: partners at position 1 are ⊏ z and ⊏ z*; partners at position 2 are ∥ z and ∥ z*. Lemma 4.3 applies.

I also traced the case q(1,2) = ⊏ in general: then Low(y) for y at position 2 is the set of its partners at position 1 (by (C) nothing is below them), and Up(y) = ∅ since q(2,3) = ∥. Stage 2 is the same.

## 6. Computations

**COMPUTED (the crown).** In `/home/user/spaces_with_atoms/experiments/local-coefficients`:

    cargo build --release --example gapanalysis_mainstep
    RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gapanalysis_mainstep crown q

Output (first two lines, T2):

    partial order with a linear extension | Q | cog on 4 points; R0 = [[0, 2], [1, 2], [0, 3], [1, 3]] | S: the crown | balanced vectors in S: dimension 1 | hexagon balanced: true | dim certified 1 | dim omega None | joint types 0 | status Certificate | 0.0 s
    partial order with a linear extension | Q | cog on 4 points; R0 = [[0, 1], [0, 2], [1, 2], [0, 3], [1, 3], [2, 3]] | S: the crown | balanced vectors in S: dimension 1 | hexagon balanced: true | dim certified 0 | dim omega Some(1) | joint types 340 | status Evans | 0.0 s

This is identical to [G], Section 10.3.

**COMPUTED (d = 2).**

    RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gapanalysis_mainstep run partial-order 2 3 6

    | 2 points; R0 = [] | 4824 | 3217 | 6 | 4823 | 1 | 0 | 0 | 0.6 |
    | 2 points; R0 = [[0, 1]] | 4824 | 2657 | 6 | 4279 | 545 | 0 | 0 | 4.3 |

(Columns: orbit, instances, balanced space not zero, largest dimension, certificate, Evans, counterexample, undecided, seconds.) This agrees with [G]: certificate 4823 and 4279, Evans 1 and 545.

**COMPUTED (d = 3).**

    RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gapanalysis_mainstep run partial-order 3 3 6

    | 3 points; R0 = [] | 4824 | 8 | 1 | 4824 | 0 | 0 | 0 | 0.9 |
    | 3 points; R0 = [[0, 2]] | 4824 | 8 | 1 | 4818 | 6 | 0 | 0 | 1.1 |
    | 3 points; R0 = [[1, 2]] | 4824 | 8 | 1 | 4818 | 6 | 0 | 0 | 0.7 |
    | 3 points; R0 = [[0, 2], [1, 2]] | 4824 | 8 | 1 | 4818 | 6 | 0 | 0 | 0.8 |
    | 3 points; R0 = [[0, 1]] | 4824 | 8 | 1 | 4818 | 6 | 0 | 0 | 0.9 |
    | 3 points; R0 = [[0, 1], [0, 2]] | 4824 | 8 | 1 | 4818 | 6 | 0 | 0 | 0.9 |
    | 3 points; R0 = [[0, 1], [0, 2], [1, 2]] | 4824 | 8 | 1 | 4817 | 7 | 0 | 0 | 0.8 |

This agrees with [G] ("7 orbits; all exact"). The evidence for d = 3 is weak: with six points the balanced spaces have dimension at most 1.
The status "Evans" uses the Ramsey property of the age of T2. The code cites it in `src/theories.rs` (line 276: Paoli, Trotter and Walker; Nešetřil and Rödl; see Jasinski, Laflamme, Nguyen Van Thé and Woodrow, Section 2). I did not check this citation. The status "Certificate" needs no assumption.

## 7. Corollary 4.8 for T2

**Statement (for T2).** For every d, every field F and every finite S, every G_S-invariant subspace W of Lin_F X_d satisfies W = W^. For S empty this is the claim of Conjecture 2.14. The length of Lin_F O is 2^d for every orbit O of d-tuples.

**Verdict: correct after a one-line repair.**
- W = W^: Theorem 4.5 gives BLin_F(Q) = Cog_F(Q) for every G_S-orbit Q of length m ≥ 1. This is the hypothesis of Proposition 6.9 of [T] for every d, in its G_S-version. Proposition 6.9 gives W = W^.
- Length: Corollary 6.14 of [T] has a second hypothesis: some a ∈ O has a switch over S ∪ a. The proof in [G] says only that Theorem 4.5 gives "the hypothesis of Corollary 6.14". **Repair:** T2 has (H1) (fact (a)) and only binary relations (fact (b)). So Lemma 6.11 (iii) of [T] gives a switch of every a over every finite D, in particular over S ∪ a. ([G], Section 1.1, found Lemma 6.11 (iii) and Corollary 6.14 correct; Lemma 1.1 of [G] gives the same.)

**Relevance for R4.** Theorem 4.5 uses neither the Ramsey property nor (H2). So T2 satisfies the claim for every d, whatever (H2) says. Since the age of T2 is a Ramsey class (as cited in the code; not checked by me) and T2 has (H1), T2 is a positive instance of R4.

## 8. What I did not check

- The statements and proofs of Lemmas 4.1, 4.2, 4.3 of [G] (by instruction; another agent checks them). All verdicts above depend on their statements.
- Section 6 of [T] (Proposition 6.9, Lemma 6.11, Corollary 6.14): I used the statements; [G], Section 1.1, and the task mark them as checked.
- The theorem `thm:no-algebraicity-strong-amalgamation` of the note.
- The Ramsey property of the age of T2 (used only for the status "Evans" of the computations, not by the proof).
- T3, Theorem 4.6, Remark 4.7 (out of scope).
