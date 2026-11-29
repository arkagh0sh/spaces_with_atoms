# Check of `proof/03-example-G2.md` (example for gap G2)

Adversarial check, 2026-11-29. [E2] is `proof/03-example-G2.md` (commit adae9bb; the program `examples/gap2_slice.rs` and `src/` have no change between adae9bb and HEAD). [T], [G], [R], EV, HEX are as in [E2].

**Scope.** The user decided that no work is done on sharper versions of Conjecture 2.14. So this check covers only what matters for R4 (Ramsey age, (H1), (H2)), and point (4) of the task. By this decision I did NOT check: Proposition 1.1 and the facts (F1) to (F4) on A_4 (Section 1.4); the bullets on A_1 and A_3 in Remark 2.8; the sentence on A_4 in Section 4, item 2.

---

## 0. Summary

| Claim of [E2] | Verdict |
|---|---|
| Section 1.2, three remarks (v' balanced, I_z'(t) in Q) | correct |
| Lemma 1.2 (necessary condition) | correct after repair (Section 2.1 below) |
| Definition 2.1 and the remark after it (transport q_x) | correct |
| Lemma 2.2 (a), (b), (c) (existence of twin types) | correct |
| Lemma 2.3 (recognition) | correct |
| Theorem 2.4 (slice replacement for generic twins) | correct |
| Corollary 2.5 (arity at most 2, no (D3)) | correct; true for A_2 (point (4), Section 4 below) |
| Corollary 2.6 (unique positions) | correct |
| Corollary 2.7 (chains) | correct |
| Corollary 2.9 (merging with twin types) | correct |
| Remark 2.8, first bullet, and its last sentence (necessary condition) | correct |
| Lemma 3.1 (H and H2: (H1), duo orbits = exchangeable pairs, q^+) | correct |
| Proposition 3.2 (example d = 2), including (d) | correct; (d) also checked by hand |
| Proposition 3.3 (example d = 3) | correct |
| Proposition 3.4 (G2b in H and H2) | correct (one implicit identification, Section 5.2) |
| Remark on the structures of HEX | correct |
| Citation: the age of H2 is a Ramsey class (Bodirsky) | correct (CITED; better source for one input, Section 5.3) |
| COMPUTED: Sections 5.1 to 5.3 | rerun of three commands: identical output |

**Answer to point (4).** There is no contradiction. Corollary 2.5 is true for A_2. The remark of [G] after Lemma 4.1 ("for A_2 the structure Y of Step 2 can be outside the age") is false when the hypothesis (ii) of [G], Lemma 4.1 holds: the switch of z over C_0 that (ii) gives realises Y. So [G], Lemma 4.1 holds under (H1) and (B) alone. This is an error in [G], not in [E2].

---

## 1. Section 1 of [E2] (statement of G2)

**Section 1.1.** Θ_z is one G_(S u {z})-orbit: if a, a' are in Q with a_i = a'_i = z and g in G_S maps a to a', then g fixes z. The entries of a tuple of Θ_z are outside S u {z}. Correct.

**Section 1.2, three remarks. Correct.** (i) means that the map that fixes S u P and sends z to z' is a partial isomorphism; since z is not in S u P, z' is not in S u P. By (ii), z' is a switch-image of z, so z' is not z. The automorphism g in G_(S u P) with g z = z' maps I_z(t) to I_z'(t), so I_z'(t) is in Q. The slice w is balanced ([G], Lemma 4.1, Step 1; I checked this step). For j different from i, del_j(I_z(w)) = I_z(del_j'(w)) = 0 for the shifted position j'; and del_i(I_z(w)) = w = del_i(I_z'(w)). So v' is balanced.

**Section 1.6.** G2a is Theorem 2.4 with Lemma 2.2: correct. The sentence "G2b follows from MS(S, m)" is correct (v - v' is balanced). The sentence "a structure of R4 in which G2b fails is a counterexample to R4 with S named" is a remark; it needs that (A, S) satisfies the hypotheses of R4 up to m, which holds for |S| + m <= d by [T], Lemma 5.1 and by EV Theorem 1.8. I did not check it in detail.

---

## 2. Lemma 1.2

### 2.1 Verdict: correct after repair

*The hole.* The proof first exchanges the entries of a^r and b^r at position i (a formal step that changes the sign of the alternating sum). Then it says: "The pair (a^r, b^r) is a switch of a^r over S u a^r (move a switch of the duo orbit by an element of G_S that fixes a^r)." After the exchange, the pair need not lie in a duo orbit, so the reason in parentheses does not apply to it.

*Repair (PROVED).* This shows that the exchange is not needed. Let (a, b) be one of the original pairs, in a duo orbit of Q. As in the proof, (a, b) is a switch of a over S u a, with automorphisms π_1, ..., π_m. For j different from i, π_j fixes S, a_i and b_i, so it fixes z and z'. Let J be the set of positions other than i, c = del_i(a), e = del_i(b), and for K ⊆ J let c^K be c with e_j in place of c_j for j in K. Then c^K = del_i(a^K) = del_i(a^(K u {i})), and c^K is the image of c under the product of the π_j with j in K. So all c^K lie in one G_(S u {z, z'})-orbit Ξ. In cog(a, b), the tuples with z at position i are the I_z(c^K) with the sign (-1)^|K| if a_i = z, and with the sign -(-1)^|K| if b_i = z. So the part of cog(a, b) on these tuples is ± I_z(k), with k = sum over K ⊆ J of (-1)^|K| c^K. The vector k is balanced (pair K with K Δ {j}). The rest of the proof of [E2] applies without change. ∎

The other steps of the proof are correct: the part of I_z(w) - I_z'(w) on the tuples with z at position i is I_z(w) (since z' is not z), I_z is injective, and a sum of balanced vectors on Ξ is balanced.

---

## 3. Section 2 of [E2] (twin types; the general lemma)

### 3.1 Definition 2.1 and the transport remark: correct

(t2) is a property of the orbit: if π fixes D minus {z} and maps z to x, and g is in G_D, then g π g^(-1) fixes D minus {z} and maps z to g x. Transport: let q be G_(S u {z})-invariant, x = g z with g in G_S, and q_x(D) = g(q(g^(-1) D)). If g' = g h with h in G_(S u {z}), then g'(q(g'^(-1) D)) = g(h q(h^(-1) g^(-1) D)) = g(q(g^(-1) D)) by invariance. For k in G_(S u {x}), g^(-1) k g is in G_(S u {z}), and k q_x(D) = q_x(k D). The conditions (t1) to (t3) are transported by g. **Invariance** means: g(q(D)) = q(g D) for all g in H and all finite D that contain z. This is the notion that Lemma 2.3 uses (for π_j and for g in G_(S u {z})).

### 3.2 Lemma 2.2: correct

*The space.* Ω_D is finite (finitely many 1-types over a finite set in a homogeneous structure with finitely many relations). Y is compact Hausdorff. (t2) is a condition on one coordinate, (t3) on two coordinates; so T is closed. (t1) is built into Ω_D.

*(a).* Forward: I checked the finite-satisfiability argument. For a finite subfamily, x is a switch of z over D* and so over every member D (a switch over D* is a switch over every smaller set that contains z); x is outside D*; G_D x ⊆ G_D' x for D' ⊆ D; and q(S u {z}) contains z' because the element of G_S that maps (z, x) to (z, z') fixes z. Backward: x in q(D) is a switch over D, and x is in q(S u {z}) by (t3), so (z, x) lies in the G_S-orbit of (z, z'); also z' lies in G_S z. This is exactly Definition 6.2 of [T] for the 1-tuple z. Correct.

*(b).* The action (g q)(D) = g(q(g^(-1) D)) of G_z maps T to T (g fixes z). The proof of continuity is correct: for g' = g h with h in G_(g^(-1) D) and q' in the neighbourhood N, (g' q')(D) = g h(q(g^(-1) D)) = g(q(g^(-1) D)). EV Theorem 1.7 (CITED, I read it in the text of EV, line 305): for a countable Fraïssé structure M, Aut(M) is extremely amenable if and only if Age(M) is a Ramsey class of rigid finite structures. The finite structures of A are rigid because of the order, and the definition of a Ramsey class in the note (Definition `defn:ramsey-class`, copies as sets) agrees with the definition of EV. EV Theorem 1.8 (CITED, line 346): an open subgroup of an extremely amenable group is extremely amenable. G_X is open and contained in G_z. A fixed point in the non-empty compact space T is a G_X-invariant twin type. Correct. Note: (b) needs a twin type of z; under (H1) it exists by (a).

*(c).* Every point x of q(D) satisfies: (x, y) has the type of (z, y) for y in D minus {z} (by (t2)), and (x, z) has the type τ (by (t3), x is in q({z}) = G_z x_0). Two points of R(D) have the same pair types with all points of D (the unary type is part of a pair type). With arity at most 2 the map that fixes D and sends one to the other is an isomorphism. So R(D) is one G_D-orbit that contains q(D). R(D) is defined from z, D and τ only, so g R(D) = R(g D) for g in G_z. Correct.

### 3.3 Lemma 2.3: correct

I checked every step against Definitions 6.1 and 6.2 of [T].
- The switch (b*; π) of a over D exists because D contains S u {z} u a, the parameter set of the duo orbit of Θ_z. Each π_j fixes D minus {a_j}, which contains S and z, so π_j is in G_(S u {z}).
- π_j(E_1) = E_2: π_j fixes D minus {a_j} and b*_k (k ≠ j), and maps a_j to b*_j. Both sets contain z.
- π'_j = h π_j with h in G_(E_2): it fixes D minus {a_j}, the b*_k with k ≠ j, and z*; it maps a_j to b*_j because b*_j is in E_2.
- ρ fixes E minus {z}, which contains D minus {z} and all b*_k (they are outside D, so different from z), and ρ(z) = z* is outside E.
- So (I_z*(b*); π'_j, ρ) satisfies (sw1), (sw2), (sw3) for the tuple I_z(a) over D: for the position i, ρ fixes D minus {z} and every b*_k; for a position j of a, π'_j fixes D minus {a_j}, the b*_k with k ≠ j, and z*.
- The orbit: g(z*) is in q(g E) ⊆ q(S u {z} u a u b), and z'' is in q(C) ⊆ q(S u {z} u a u b). The element h' g is in G_S and maps (I_z(a), I_z*(b*)) to (I_z(a), I_z''(b)).
- I_z''(b) is in Q (it is the image of I_z(b) under the switch automorphism of z'' over C). So the orbit is an orbit of pairs in Q × Q, and D ⊇ S u I_z(a) is arbitrary. This is Definition 6.2.
- The formula for the cog: the mixed tuples with i in K have z'' at position i and one more sign. Correct.

### 3.4 Theorem 2.4: correct

MS(S u {z}, m - 1) is used only in the part "In particular", to write the balanced slice w as a combination of cogs of Θ_z with respect to G_(S u {z}); Θ_z is a G_(S u {z})-orbit of (S u {z})-increasing (m - 1)-tuples, so MS(S u {z}, m - 1) applies to it. The first part needs only w in Cog_F(Θ_z). The step from z'' to z' uses h in G_(S u P u {z}): h fixes w, maps I_z''(w) to I_z'(w), and Cog_F(Q) is G_S-invariant. The pairs that the proof produces are pairs (I_z(a^r), I_z''(b^r)) in duo orbits of Q with respect to G_S, with all of (sw1) to (sw3) (Section 3.3), moved by h in G_S. Correct.

### 3.5 Corollaries 2.5, 2.6, 2.7, 2.9: correct

- *2.5.* Lemma 2.2 (a) gives q with z' in q(S u {z}); (c) gives G_z-invariance. For x in q(S u P u {z}): (x, z) has the type of (z', z) (both in q(S u {z})), and (x, y) has the type of (z, y), hence of (z', y), for y in S u P. With arity at most 2, z' is in G_(S u P u {z}) x = q(S u P u {z}). Theorem 2.4 applies. The proofs of [G], Lemmas 4.2 and 4.3 use (D3) only through Lemma 4.1 (I read both proofs). Correct.
- *2.6.* x is not a partner of itself (the entries of a tuple of Q are distinct). x' in q(D) is not an atom of v. After the replacement, every atom other than x, x' keeps its set of positions, x loses the position i, and x' has only the position i. So the sum drops by one. Correct.
- *2.7.* g_k in G_(S u P) fixes w, maps Θ_z to Θ_(z_k) and duo orbits with respect to G_(S u {z}) to duo orbits with respect to G_(S u {z_k}); z_k is not in P. Theorem 2.4 applies to each step, in either order. Correct.
- *2.9.* By (t2), z* is not in S u P_i(z_l) u {z_l} for every l. So the slice of v_(l-1) at z_l is w_l, and it is balanced. At the end v_n = I_z*(sum of the w_l) is balanced and del_i is injective on it, so v_n = 0. Correct.
- *Remark 2.8, last sentence* (necessary condition): if t, t' are tuples of S u P and g in G_(S u {z}) maps t to t', then g z' and z' both lie in q(S u {z} u t'), and h' g with h' in G_(S u {z} u t') fixes z' and maps t to t'. Correct.
- *Remark 2.10* (not marked PROVED). I checked it: the relation generated by the pairs of (c2) is G_(S u P)-invariant (h q_x(S u P u {x}) = q_(hx)(S u P u {hx}) for h in G_(S u P)), and it is not equality; [T], Lemma 5.1 with k = |S u P| and m = 1 gives a chain when |S u P| + 1 <= d. The remark is correct as stated, with the implicit hypothesis that invariant twin types exist.

---

## 4. Point (4): Corollary 2.5 and the remark of [G] on A_2

**Statement (PROVED).** Let A be homogeneous with relations of arity at most 2. In [G], Lemma 4.1, Step 2, assume (ii): (z, z') lies in a duo orbit Δ of the G_S-orbit of z. Then the structure Y is in the age of A.

*Proof. The proof realises Y by one switch.* C_0 is finite and contains S u {z}. By Definition 6.2 of [T], there is a switch z'' of z over C_0 with (z, z'') in Δ. So (z'', y) has the type of (z, y) for every y in C_0 minus {z}, and (z, z'') has the type of (z, z'), since some element of G_S maps (z, z'') to (z, z'). By (B), Y is determined by these pair types. So the map that fixes C_0 and sends * to z'' is an isomorphism from Y onto the substructure C_0 u {z''} of A. ∎

**Consequences.**
- Corollary 2.5 is true, also for A_2. Its proof does not use [G], Lemma 4.1; it uses Theorem 2.4 and Lemma 2.2 (c), both correct.
- The remark of [G] after Lemma 4.1 is false under the hypotheses of that lemma. Step 2 of [G] uses switches only over the small sets S u {z, y} and then needs (D3); a switch over C_0 itself removes the need. The remark is true only if (ii) is weakened (for example, if (z, *) is only required to have the type of a pair (z, z') with z' of the type of z over S). So [G], Lemma 4.1 holds under (H1) and (B), without (D3). The "direct check" paragraph of [E2], Section 2.3 says the same; it is correct.
- No contradiction with [R]: in A_2 the failure of the main step is the failure of the normal form (gap G1), not of slice replacement. Corollary 2.5 needs a twin z' with the type of z over S u P; it says nothing about vectors whose atoms at position i have different types over their partners.

---

## 5. Section 3 of [E2] (the example) and point (5)

### 5.1 Lemma 3.1: correct

(a) Free amalgamation of the hypergraphs and strong amalgamation of each order give strong amalgamation; then (H1). (b) "Only if": a pair of a duo orbit, moved by an element of G_S that fixes a, is a switch over S u a; its automorphisms restrict to the maps of the definition of "exchangeable". "If": I checked the construction of Y line by line. The order of S u a u b'' is the order of S u a u b, because in both b_j (resp. b''_j) is directly next to a_j on the same side, and such an order is unique. A 3-set of Y contains at most one pair {a_j, b''_j}, so the definition of R on Y is consistent. The two kinds of 3-sets and the map σ_j are as stated; the case X = {a_j, a_k, b''_k} uses the exchangeable map for j, which fixes a_k and b_k. σ_j preserves both orders because b''_j is directly next to a_j in Y. So (sw1) to (sw3) hold for b'' over D. (c) is (b) for m = 1. (d) The conditions determine the structure on D u {x}; (t2), (t3) and G_z-invariance are immediate. In fact q^+ is defined uniformly: g(q^+_z(D)) = q^+_(gz)(g D) for every g in G.

### 5.2 Propositions 3.2, 3.3, 3.4: correct

*Proposition 3.2.* (a): v is balanced (row sums and column sums are 0); R(p_0, p_1, z) and R(p_0, p_1, z') are false. (b): R(p_1, z, z') holds and R(p_0, z, z') does not, so the map for j = 1 is not an isomorphism; p_0 and p_1 lie in different G_({z, z'})-orbits, and w restricted to the orbit of p_0 is p_0, whose sum is 1; Lemma 1.2 applies. (c): I checked the seven non-edges and the order for both pairs, and c1 + c2 = u. (d), checked by hand (PROVED here): by Lemma 3.1 (b), a cog with atoms in X has atoms x < x' < y < y' with R(x, y, y') ⇔ R(x', y, y') and R(x, x', y) ⇔ R(x, x', y'). The five 4-subsets of X fail this: {p_0, p_1, z, z'} (R(p_0,z,z') ≠ R(p_1,z,z')), {p_0, p_1, z, y} (R(p_0,z,y) ≠ R(p_1,z,y)), {p_0, p_1, z', y} (R(p_0,z',y) ≠ R(p_1,z',y)), {p_0, z, z', y} (R(p_0,z',y) ≠ R(z,z',y)), {p_1, z, z', y} (R(p_1,z,z') ≠ R(p_1,z,y)). So X contains no cog, and (d) holds over every field.

*Proposition 3.3.* The 12 triples of v and v' contain one of z, z', y only, so none is a hyperedge. ((p_0, q_0), (p_1, q_1)) is exchangeable over {z}, so w is a cog with respect to G_z. (b): the restriction of w to the G_({z, z'})-orbit of (p_0, q_0) is (p_0, q_0) - (p_0, q_1) (the tuples (p_0, q_0), (p_0, q_1) have the same type over {z, z'}; the tuples with p_1 do not, because R(p_1, z, z')); its del_1 is q_0 - q_1 ≠ 0. (c): both pairs are exchangeable (no hyperedge inside P u {z, z_1} or P u {z_1, z'}), and the sum of the two cogs is u.

*Proposition 3.4.* The structure on S u P u {z, z', z_1} is in the age (every finite structure with a 3-uniform hypergraph and one or two linear orders is). z_1 is directly above z with respect to S u P u {z}, has the relations of z to S u P, and lies in no hyperedge with z; so z_1 is in q^+_z(S u P u {z}); in the same way z_1 is in q^+_(z')(S u P u {z'}). *One implicit step:* Corollary 2.7 uses the transported twin type q_(z') of q = q^+_z. Since q^+ is defined uniformly (Section 5.1), q_(z') = q^+_(z'). Alternatively, apply Theorem 2.4 twice, with q^+_z and with q^+_(z') (both invariant by Lemma 3.1 (d)), using w in Cog_F(Θ_(z')) (transport by g in G_(S u P)). With this, the proof is complete. The count "2n cogs" is correct.

*Remark on HEX.* HEX, Section 1.1 (text lines 62 to 90): the structures are the generically ordered limits of free amalgamation classes, arity unbounded, repeated entries allowed. The structure on D u {x} for q^+ is the free amalgam of D and a copy of D over D minus {z}, with x directly above z; it is in K_<. The point z_1 is the free amalgam over S u P. So the proof of Proposition 3.4 applies. Correct.

### 5.3 The Ramsey property of H2 (point (5))

The abstract of M. Bodirsky, *New Ramsey classes from old*, arXiv:1204.3258 (fetched from arxiv.org/abs/1204.3258 during this check) says: "Let C_1 and C_2 be strong amalgamation classes of finite structures, with disjoint finite signatures sigma and tau. Then C_1 wedge C_2 denotes the class of all finite (sigma cup tau)-structures whose sigma-reduct is from C_1 and whose tau-reduct is from C_2. We prove that when C_1 and C_2 are Ramsey, then C_1 wedge C_2 is also Ramsey." With C_1 = finite ordered 3-uniform hypergraphs (signature {R, <}) and C_2 = finite linear orders (signature {<_2}), C_1 ∧ C_2 is the age of H2. Both classes have strong amalgamation.
- The Ramsey property of C_2 is in the note (Example `eg:ramsey-class` (1)).
- [E2] cites the Ramsey property of C_1 from the crate's `README.md`. That is not a published source. A citable source: EV, page 8, first bullet (a free amalgamation class with all orderings is a Ramsey class; due to Nešetřil and Rödl).
- I did not read Bodirsky's paper beyond the abstract, and the arXiv page gives no journal reference; I did not confirm the journal reference of [E2].
- No proof of [E2] uses the Ramsey property of H2 (Proposition 3.4 uses the explicit q^+). The Ramsey property matters only for the claim that H2 is a structure of R4. (H2) for H2 is COMPUTED in [E2] for tuples of length 1 only; for length 2 it is OPEN.

---

## 6. Computations (rerun of three commands)

All in `experiments/local-coefficients`, after `cargo build --release --example gap2_slice` (finished, no rebuild needed). Every command ended with exit status 0. Outputs are in `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/agents/g2check/`.

1. `RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gap2_slice e2 hypergraph q`. The lines from "v balanced" to the last line "1000 random windows with 3 more points: ... in 0 of them" are identical to [E2], Section 5.1, including "cog types of Q: 4", "number of cogs inside X ...: 0", "u = c1 + c2: true", "smallest number of more points ... (complete search): 1", "all 320 windows with 1 more points: ... in 0 of them".
2. `RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gap2_slice e3 hypergraph 2`. First line "random ordered 3-uniform hypergraph | d = 3 | F_2"; the other lines are identical to [E2], Section 5.1 (e3), including "cog types of Q: 64 (0.1 s)", "number of cogs inside X (sets of six points that induce a cog type): 0", "u = c1 + c2: true", the three lines "z1 in no hyperedge, ...: true", and the last three lines with "in 0 of them".
3. `RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gap2_slice scan hypergraph-two-orders q 5000`. Output identical to [E2], Section 5.3: "structures: 384 | the four pairs are not in one orbit: 256" and the four rows (false, false, 2, false, 32), (false, true, 1, true, 32), (true, false, 1, false, 32), (true, true, 0, true, 32).

*Code read.* In `gap2_slice.rs` I read `cog_types`, `cog_vector`, `cog_of_pair`, `certified`, `certified_where`, `smallest_window` and the theory `HypergraphTwoOrders`. The cog types are the exchangeable structures with the lower points inducing Q; by Lemma 3.1 (b) and the sign rule cog(a, b) = ± cog(lower, upper), their translates span the cogs. `is_ramsey` returns false, which is safe (the program does not use the method of Evans). I did not read `src/`.

No conclusion of [E2] in scope depends on a computation that I could not confirm: the only "COMPUTED only" item that a statement needs, Proposition 3.2 (d), is now also proved by hand (Section 5.2).

---

## 7. What I did not check

- By the scope decision: Proposition 1.1, (F1) to (F4), Remark 2.8 for A_1 and A_3, and all statements on A_4.
- Section 1.6, last sentence (R4 with S named): only a rough check.
- HEX Theorem 2.6 and EV Theorems 1.7, 1.8 are CITED; I read their statements, not their proofs.
- Bodirsky's theorem: abstract only.
- The commands of Section 5.4 (`check age`, `check amalgamation 2`, `check primitive 1`) and the other field variants: not rerun (the third agent of [E2] reran them).
- The library code under `src/` (`window_trace`, `extensions`, `embeddings`).
