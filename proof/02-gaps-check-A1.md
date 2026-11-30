# Check A1 of [G], Section 4, lines 220 to 298

Checked text: `proof/02-gaps.md` ([G]), Sections 4.1 to 4.4: the setting 4.1, Lemmas 4.1, 4.2, 4.3, the facts (a) to (d) on T1[c], and Theorem 4.4.
Definitions used: [T] = `proof/01-technique.md`, Definitions 6.1 and 6.2 (lines 442 to 451), Lemma 6.5, Lemma 6.11; [G] Lemma 1.1.
Scope: only what matters for the corrected conjecture R4. I did not look at T2, T3, A_3, A_4, R1, R2, or at the dependence on the field. I did not work on sharper versions of Conjecture 2.14.

## 0. Result

| Claim of [G] | Verdict | Remark |
|---|---|---|
| Setting 4.1 ((B), (D3), type of a pair, twin pair, slice, partners, MS) | correct | Nit N1 (one-point maps). Theta is one orbit: argument in Section 1. |
| Lemma 4.1 (slice replacement) | correct | Every step verified, including Steps 2 to 4 for all positions. Nits N2, N3. |
| Lemma 4.2 (unique positions) | correct | x is never its own partner. The measure drops by exactly one. |
| Lemma 4.3 (merging) | correct | Slices and partners do not change; v_n = 0 verified. |
| Facts (a) to (d) on T1[c] | correct | [G] gives no written proof of (c); it is two lines (Section 5). |
| Theorem 4.4 (main step for T1[c], all S, all m, all F) | correct | Stage 1, the final claim of Stage 1, Stage 2 and the use of the induction hypothesis verified. Nits N4, N5. |

I found no error and no gap. The nits N1 to N6 (Section 8) are imprecisions of wording. None of them changes a statement or a step.
Consequence (CITED from [G], not checked here): with the criterion of [G] Section 1.2, Theorem 4.4 gives the claim of the conjecture for T1[c], for every d and every field.

Conventions. A *point* is an element of A. All orbits are G_S-orbits unless another group is named. tp(x, y) is the type of the pair (x, y) of distinct points (Setting 4.1 of [G]). For a tuple a, "y in a" means that y is an entry of a.

---

## 1. Setting 4.1

**(B) and isomorphisms.** Let f be an injective map between finite subsets of A. If the domain has at least two points, then f is an isomorphism if and only if f preserves tp of all pairs. The reason: a relation of arity at most 2 holds or fails on a tuple with at most two distinct entries, and every such tuple lies inside one pair of distinct points of the domain. The 1-type of a point is part of tp of every pair that contains it. (Nit N1: for a one-point domain one must also compare the 1-types. In all uses in Section 4 the domain has at least two points, or the 1-types are compared explicitly.)

**Theta is one G_(S u {z})-orbit. PROVED.** Every element of Theta is (S u {z})-increasing, because the entries of a in Q are distinct, outside S and increasing. Let a, a' in Q with a_i = a'_i = z. Some g in G_S maps a to a'. Then g(z) = z, so g is in G_(S u {z}), and g maps del_i(a) to del_i(a'). Conversely every g in G_(S u {z}) maps a tuple a in Q with a_i = z to a tuple of Q with entry z at position i. So Theta is one G_(S u {z})-orbit.

**z is not a partner of itself. PROVED.** The atoms of the slice w are the entries of the tuples del_i(a) with a in the support of v and a_i = z. The entries of a are distinct. So z is not in P_i(z), even when z occurs at other positions in other tuples of v.

**A twin pair (z, z') over S** means: z' is in the G_S-orbit of z, and for every finite D containing S and z there is z'' outside D and rho in Aut(A) with rho fixing D minus {z}, rho(z) = z'', and (z, z'') in the G_S-orbit of (z, z'). This is Definitions 6.1 and 6.2 of [T] for m = 1. In particular z' differs from z and is outside S.

The other definitions (type, atom, slice, partners, MS(S', m')) are consistent with [T] Section 6.

---

## 2. Lemma 4.1 (slice replacement): correct

I use the notation of [G]. The point z' satisfies (i) and (ii).

**Step 1. Verified.** Let j be a position of Theta, and let j' be the corresponding position of Q (j' differs from i). Let c be the (m-1)-tuple obtained from an (m-2)-tuple s by inserting z at the place of position i. A tuple a of Q with del_j'(a) = c has the entry z at position i, because position i survives the deletion of j'. So del_j(w)(s) = del_j'(v)(c) = 0. Hence w is in BLin_F(Theta). Theta is a G_(S u {z})-orbit of (S u {z})-increasing (m-1)-tuples and m - 1 >= 1. So MS(S u {z}, m - 1) applies.

**Step 2. Verified.** Y is well defined: the second component of tp(z, y) is the 1-type of y in A, and the second component of tp(z, z') is the 1-type of z', which is the 1-type of z by (ii). The three cases of (D3):
- * not in X: X is a substructure of A.
- * in X, z not in X: the map that fixes X minus {*} and sends * to z is injective (z is not in X), and it preserves tp by the definition of Y.
- X = {z, *, y} with y in C_0 minus {z} (y may lie in S). Take D = S u {z, y}. By (ii) there is a switch z'' of z over D, given by rho, with (z, z'') in the G_S-orbit of (z, z'). rho fixes D minus {z} = S u {y}. So tp(z'', y) = tp(z, y) = tp(*, y), and tp(z, z'') = tp(z, z') = tp(z, *). The point z'' is outside D, so z, z'', y are distinct. The map z -> z, * -> z'', y -> y is an isomorphism from X onto a substructure of A. The case X = {z, *} is the case X = {z, *, y} restricted.
So Y is in the age by (D3). This answers point (1) of the task for Step 2: (ii) gives the switch z'' over S u {z, y} with the stated properties.

**Step 3. Verified.** The map B u {*} -> B u {z'} that fixes B is injective, because z' is not in B by (i). It preserves tp: for y in S u P, tp(*, y) = tp(z, y) = tp(z', y) by the definition of Y and by (i); and tp(z, *) = tp(z, z'). The extension to an embedding E of Y is the extension property of a homogeneous structure ([R] Lemma 3.2 (b), applied after an isomorphism). E restricted to C_0 is an isomorphism onto E(C_0) that fixes B; it extends to h in G_B. For y = E(c) in h(C_0) minus {z}, c is in C_0 minus {z} (E(z) = z and E is injective), and tp(z', y) = tp(E(*), E(c)) = tp(*, c) = tp(z, c) = tp(E(z), E(c)) = tp(z, y). Also z' = E(*) is not in E(C_0) = h(C_0).
*Why h w = w.* Every tuple of the support of w has all its entries in P, and h fixes P pointwise. So h fixes every tuple of the support of w, and h w = w. Since h is in G_(S u {z}), it maps every duo orbit of Theta to itself, and h cog(a^r, b^r) = cog(h a^r, h b^r).
*Note.* z' may lie in C_0, for example as an entry of some a^r or b^r, or as an atom of v outside P. This causes no problem: E moves such an entry, and z' is not in h(C_0).

**Step 4. Verified.** Write (a, b) for (h a^r, h b^r). The entries of a and b are in h(C_0) minus {z}, because the tuples of Theta avoid z. So by Step 3:
(4.a) tp(z', y) = tp(z, y) for every y in S u a u b, and z' is not an entry of a or b.
Hence b^ = I_z'(b) is in Q: the map that fixes S u b and sends z to z' is an isomorphism by (4.a), and I_z(b) is in Q.

Let D' be finite with D' containing S and a^ (so D' contains S, z and a).
- The switch (b''; pi'') of a over D' with (a, b'') in the G_(S u {z})-orbit of (a, b) exists because (a, b) lies in a duo orbit of Theta and D' contains S u {z} u a. Let g in G_(S u {z}) with g(a) = a and g(b'') = b. Since z is in D' and differs from every a_j, each pi''_j fixes z.
- The switch z'' of z over D' u b'' with rho exists by (ii). rho fixes D' u b'' minus {z}.
- *The tuple b''^ (b'' with z'' inserted at position i) is a switch of a^ over D'.* Position i: take rho. (sw1): rho fixes D' minus {z}. (sw2): rho(z) = z'' differs from z. (sw3): rho fixes every b''_k, since b''_k is in D' u b'' and differs from z. Position of an entry a_j of a: sigma_j is the map on (D' u b'' u {z''}) minus {b''_j} that sends a_j to b''_j and fixes the rest. It is injective. For y in (D' u b'') minus {a_j, b''_j}, pi''_j fixes y by (sw1) or (sw3), so tp(a_j, y) = tp(b''_j, y). For y = z'': rho fixes a_j and b''_j, so tp(a_j, z'') = tp(a_j, z) and tp(b''_j, z'') = tp(b''_j, z); and pi''_j fixes z, so tp(a_j, z) = tp(b''_j, z). So sigma_j extends to an automorphism pi^_j. (sw1): pi^_j fixes D' minus {a_j}. (sw2): pi^_j(a_j) = b''_j, which differs from a_j. (sw3): pi^_j fixes z'' and b''_k for k different from j. This holds for every position, including i.
- *The map f that fixes S u a^, sends b''_j to b_j and z'' to z'.* It is a bijection from S u a^ u b'' u {z''} onto S u a^ u b u {z'}: the entries of b'' are outside D', z'' is outside D' u b''; the entries of b are outside S u {z} u a because (a, b) = g(a, b''); and z' is outside S u {z} u a u b by (i), (ii) and (4.a). On S u {z} u a u b'' the map f agrees with g, so it preserves tp there. The remaining pairs contain z'':
  - y in S u a: tp(z'', y) = tp(z, y) (rho fixes y) = tp(z', y) by (4.a);
  - y = b''_j: tp(z'', b''_j) = tp(z, b''_j) (rho) = tp(z, b_j) (g) = tp(z', b_j) by (4.a);
  - y = z: tp(z, z'') = tp(z, z'), because the two pairs lie in one G_S-orbit.
  So f extends to some k in G_S, and k(a^, b''^) = (a^, b^).
So the G_S-orbit of (a^, b^) contains, for every D', a pair (a^, b''^) in which b''^ is a switch of a^ over D'. This is the definition of a duo orbit (Definition 6.2 of [T]). This answers point (1) of the task for Step 4.

*Formula.* For K a set of positions of Q, the mixed tuple (a^)^K has z at position i if i is not in K, and z' if i is in K. The other entries form a^(K') for the corresponding set K' of positions of Theta. The sign is (-1)^|K'| or -(-1)^|K'|. So cog(a^, b^) = I_z(cog(a, b)) - I_z'(cog(a, b)). Verified.

**Step 5. Verified.** I_z and I_z' are linear on Lin_F Theta. So I_z(w) - I_z'(w) = sum of alpha_r cog(a^r^, b^r^), which is in Cog_F(Q). Every t in the support of w is a mixed tuple of some (a^r, b^r), so I_z'(t) is a mixed tuple of (a^r^, b^r^) and lies in Q. (It also follows directly from (i).) Cogs are balanced ([T], after Definition 6.2), so v' is balanced.

---

## 3. Lemma 4.2 (unique positions): correct

Point (2) of the task. Let x occur at two positions, and let i be one of them. D = S u (atoms of v). By Lemma 6.11 (ii) and (i) of [T] (Lemma 1.1 of [G] is not needed for 1-tuples), the G_S-orbit of x has a duo orbit; by G_S-invariance it contains a pair (x, x') in which x' is a switch of x over D. Then:
- x' is outside D, so x' is not in S u P_i(x) u {x};
- the switch fixes D minus {x}, which contains S u P_i(x) (Section 1: x is not in P_i(x)); so tp(x', y) = tp(x, y) for y in S u P_i(x);
- (x, x') is a twin pair over S.
So (i) and (ii) of Lemma 4.1 hold. The fact that x occurs at other positions does not matter: P_i(x) never contains x.
*The measure drops by exactly one.* v' = v - I_x(w) + I_x'(w). The tuples I_x'(t) contain x', which is not an atom of v, so nothing cancels. Every tuple with x at position i is removed, and no tuple with x at another position is touched (it cannot also have x at position i). x' occurs at position i only. All other atoms keep their sets of positions, because I_x'(t) and I_x(t) agree outside position i. So x loses exactly position i (and keeps at least one other position), and x' contributes 0. The process ends after finitely many steps. By Lemma 4.1 the final v_0 is balanced and v - v_0 is in Cog_F(Q).

---

## 4. Lemma 4.3 (merging): correct

Point (3) of the task. By induction on l: v_l = v - sum_(k <= l) I_(z_k)(w_k) + sum_(k <= l) I_z*(w_k), where w_k is the slice of v at z_k (position i). The tuples of v_(l-1) with z_l at position i are exactly the tuples of v with z_l at position i: the removed tuples have z_k (k < l) at position i, and the added tuples have z* at position i; z* differs from z_l because z* is not an atom of v. So the slice of v_(l-1) at z_l is w_l, which is not zero (z_l is an atom of v at position i). Hence the partners are P_i(z_l) of v. They are atoms of v, so z* is not a partner, z* is not in S, and z* differs from z_l. With the hypotheses (i), (ii) of Lemma 4.3 this gives (i), (ii) of Lemma 4.1 for v_(l-1), z_l and z' = z*. So v_(l-1) - v_l is in Cog_F(Q) and v_l is balanced.
*The last step.* Every tuple of v has some z_k at position i, so v = sum_k I_(z_k)(w_k), and v_n = I_z*(sum_k w_k). Every tuple of v_n has z* at position i. For t in del_i(Q), the only tuple with del_i equal to t and z* at position i is I_z*(t). So 0 = del_i(v_n)(t) = v_n(I_z*(t)). Hence v_n = 0, and v = sum over l of (v_(l-1) - v_l) is in Cog_F(Q).

---

## 5. Facts (a) to (d) on T1[c]: correct

(a) The class K of finite sets with two linear orders and a partition into c classes is closed under isomorphism and substructures and has members of every size. Strong amalgamation: apply [R] Lemma 3.1 to each order (its proof is correct: I checked it); the classes of the two structures agree on the intersection. So [R] Lemma 3.2 (a), (c) gives T1[c] and (H1).
(b) Every relation is unary or binary. Irreflexivity and "exactly one class" speak about one point, totality and antisymmetry about two points, transitivity about three points. So (D3) holds.
(c) [G] states (c) without proof. Proof: let x, x' be outside S. They are in one G_S-orbit if and only if the map that fixes S and sends x to x' is an isomorphism (homogeneity), if and only if (by (B), with at least two points in the domain, or with the class compared when S is empty) x and x' are in the same class and, for every s in S and for each order, x and x' lie on the same side of s. This is the condition of (c).
(d) Verified. Let D contain S and z. "Directly next to z on the side of z'" means: no point of D lies between z and z'' in that order. D u {z''} with these orders and the class of z is in K. By [R] Lemma 3.2 (b), some z'' in A realises it over D. The map that fixes D minus {z} and sends z to z'' preserves tp: no point of D minus {z} lies between z and z'' in either order, and the classes agree. So it extends to rho, and z'' is a switch of z over D ((sw3) is empty for m = 1). The map that fixes S u {z} and sends z'' to z' preserves tp: tp(z'', s) = tp(z, s) = tp(z', s) for s in S (z'' and z' are in the G_S-orbit of z); and z, z'' compare in each order as z, z' do, with the same classes. So (z, z'') is in the G_S-orbit of (z, z'). Since D is arbitrary, (z, z') is a twin pair over S.

---

## 6. Theorem 4.4 (main step for T1[c]): correct

Point (4) of the task.

**Case m = 1, every S. Verified.** For m = 1, del_1 maps to the empty tuple, so BLin_F(Q) is the set of vectors on Q with coefficient sum 0. It is spanned by the differences x - y of distinct points of Q. By (d), (x, y) lies in a duo orbit, and cog(x, y) = x - y. No restriction on S is used.

**Induction.** The statement for m is "MS(S, m) for every finite S". Lemmas 4.1 to 4.3 for the orbit Q over S need MS(S u {z}, m - 1) for atoms z outside S. This is an instance of the induction hypothesis. Q may have entries between points of S in both orders; the proof handles this through the cuts. So the induction is used correctly.

**H and Lo. Verified.** sigma does not depend on a in Q, because Q is a G_S-orbit and G_S preserves <_2. The positions different from m are exactly H u Lo. For every position j, the cut of S for each order that contains the entry at position j does not depend on the tuple (G_S fixes S). I write c_2(j) for the <_2-cut and c_1(j) for the <-cut. If sigma(j) < sigma(k), then c_2(j) <= c_2(k) (as cuts), because a_j <_2 a_k in every a in Q. Similarly c_1(j) <= c_1(k) for j < k.

**Stage 1.** I read "the atoms of one position" as "the atoms at this position when the position is reached". These are unmoved, and each is treated once (Nit N4). Each moved atom occurs at one position, and it is never replaced again.
- *Two facts.* (F1) Once a position j of H is treated, every atom at position j is moved, and stays moved: a later replacement changes only the entry at the treated position. (F2) A position j that is m, in Lo, or in H and not yet treated, carries only unmoved atoms.
- *The place of y''. Verified.* In <: directly above y with respect to D. This keeps the <-cut of S and the relation in < to every point of D minus {y}. In <_2: let u be the largest unmoved atom in the <_2-cut c of y (it exists, since y is one). Put y'' directly above u with respect to D. By the invariant, the points of D above u inside c are moved atoms. So y'' is in c, above all unmoved atoms of c, and below all moved atoms of c. The class is that of y. D u {y''} is in K, so y'' exists ([R] Lemma 3.2 (b)), and it is a new point. y'' is in the G_S-orbit of y by (c).
- *(i) of Lemma 4.1, for every partner p at position j of the current vector. Verified.* p and y are entries of one tuple of the current vector, and this tuple is in Q (Lemma 4.1). The classes of y and y'' agree, and the relation in < is kept. For <_2:
  - sigma(j) > sigma(k): then p >_2 y. Also sigma(j) > sigma(m), so j is in H and was treated before k. By (F1), p is moved. If p is in c, then y'' <_2 p by the choice of y''. If p is in another cut, that cut is above c (since p >_2 y), so y'' <_2 p.
  - sigma(j) < sigma(k): then p <_2 y. j is m, in Lo, or in H and treated after k. By (F2), p is unmoved. If p is in c, then p <_2 y''. Otherwise the cut of p is below c, and p <_2 y''.
  Partners that were replaced earlier are moved atoms at treated positions; they are covered by the first case. Partners in other cuts are covered in both cases. Partners at position m are covered by the second case. The types with respect to S agree by (c). y'' is not in S u P u {y}.
- *(ii).* By (d).
- *The invariant after the replacement.* y occurs only at position k, so y is no longer an atom. y'' is moved, lies in c, and is above all remaining unmoved atoms of c. The other cuts do not change. Every atom still has one position.

**The final claim of Stage 1. PROVED (verified; [G] gives a short form).** Let p be an atom at a position l in Lo and q an atom at a position h in H, after Stage 1. By (F2), p is unmoved; by (F1), q is moved. Since sigma(l) < sigma(m) < sigma(h), c_2(l) <= c_2(h). If c_2(l) = c_2(h), the invariant gives p <_2 q. Otherwise every point of the cut c_2(l) is below every point of the cut c_2(h), so p <_2 q. Note that p and q need not lie in one tuple; only the positions matter.

**Stage 2. Verified.** The place of z*: in <, inside c_1(m), above all current atoms of c_1(m). In <_2: inside c_2(m), above the largest atom of c_2(m) at a position of Lo (at the bottom of c_2(m) if there is none), directly, with respect to S and the current atoms. By the final claim of Stage 1, every atom of c_2(m) at a position of H is above that point. Atoms at positions of Lo in other cuts lie in lower cuts (c_2(l) <= c_2(m)), and atoms at positions of H in other cuts lie in higher cuts. The class is the class of position m. So the place exists; z* is new, outside S and outside the atoms of v.
(i) of Lemma 4.3: let z be an atom at position m and y a partner at position k < m. The types with respect to S agree by (c). In <: y < z, and y < z* (same <-cut: z* is above all atoms of that cut; otherwise c_1(k) < c_1(m)). In <_2: y <_2 z if and only if sigma(k) < sigma(m), that is k in Lo, and y <_2 z* if and only if k in Lo, by the choice of z*. Classes agree. (ii): by (d). Lemma 4.3 gives that the vector after Stage 1 is in Cog_F(Q). Together with Lemma 4.2 and Stage 1, v is in Cog_F(Q).

---

## 7. Hand test and computation

**Hand test (T1, S empty, m = 2).** Q is the orbit of the pairs (x, y) with x < y and y <_2 x. So sigma(1) = 2, sigma(2) = 1, H = {1}, Lo is empty. Take six points with
x1 < x2 < x3 < y1 < y2 < y3 and y1 <_2 y2 <_2 x1 <_2 y3 <_2 x2 <_2 x3,
and the hexagon v = (x1,y1) - (x1,y2) + (x2,y2) - (x2,y3) + (x3,y3) - (x3,y1). All six tuples are in Q; (x1, y3) is not in Q. v is balanced, and it is not a single cog (a cog for m = 2 has four tuples).
- Stage 1, x1: partners y1, y2; x1'' is directly above x1 in < and at the top of <_2. Slice y1 - y2 = cog(y1, y2) over {x1}. v - v' = cog((x1, y1), (x1'', y2)). I checked directly that the orbit of ((x1, y1), (x1'', y2)) is a duo orbit: for D' given, take b'' directly above y1 in both orders and then z'' directly above x1 in both orders.
- x2: x2'' directly above x2 in <, and in <_2 above x3 and below x1''. Partners y2, y3 are below both x2 and x2'' in <_2. x3: x3'' above x3 in <, and in <_2 between x3 and x2''.
- After Stage 1: y1 <_2 y2 <_2 y3 <_2 x3'' <_2 x2'' <_2 x1''. Stage 2: z* above all atoms in <, below all x'' in <_2. The slices at position 2 are x1'' - x3'', x2'' - x1'', x3'' - x2''; their sum is 0, so v_n = 0.
- Result: v = cog((x1,y1),(x1'',y2)) + cog((x2,y2),(x2'',y3)) + cog((x3,y3),(x3'',y1)) + cog((x1'',y1),(x3'',z*)) + cog((x2'',y2),(x1'',z*)) + cog((x3'',y3),(x2'',z*)). I expanded the last three cogs by hand: their sum is the vector after Stage 1. The test agrees with the proof.

**COMPUTED (rerun of [G] Section 10.2).** In `experiments/local-coefficients`, after `cargo build --release --example gapanalysis_mainstep` (no rebuild was needed):

    RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gapanalysis_mainstep run permutation 2 3 6
    universal permutation | d = 2 | F_3 | S: 720 of the 720 structures with 6 points | twins: first
    | 2 points; R0 = [[1, 0]] | 720 | 488 | 6 | 612 | 108 | 0 | 0 | 0.7 |
    | 2 points; R0 = [[0, 1]] | 720 | 488 | 6 | 621 | 99 | 0 | 0 | 0.6 |

    RAYON_NUM_THREADS=2 timeout 300 ./target/release/examples/gapanalysis_mainstep run permutation 3 3 7
    universal permutation | d = 3 | F_3 | S: 5040 of the 5040 structures with 7 points | twins: first
    | 3 points; R0 = [[1, 0], [2, 0], [2, 1]] | 5040 | 248 | 4 | 4900 | 140 | 0 | 0 | 7.1 |
    | 3 points; R0 = [[1, 0], [2, 0], [1, 2]] | 5040 | 248 | 3 | 4908 | 132 | 0 | 0 | 6.0 |
    | 3 points; R0 = [[1, 0], [0, 2], [1, 2]] | 5040 | 248 | 3 | 4902 | 138 | 0 | 0 | 5.9 |
    | 3 points; R0 = [[2, 0], [0, 1], [2, 1]] | 5040 | 248 | 3 | 4903 | 137 | 0 | 0 | 6.9 |
    | 3 points; R0 = [[0, 1], [2, 1], [0, 2]] | 5040 | 248 | 3 | 4897 | 143 | 0 | 0 | 6.8 |
    | 3 points; R0 = [[0, 1], [0, 2], [1, 2]] | 5040 | 248 | 4 | 4904 | 136 | 0 | 0 | 7.7 |

The counts agree with [G] (612/108 and 621/99; the six rows of Section 10.2), and the columns "counterexample" and "undecided" are 0. Limits of this evidence: S is empty, the windows are small, c = 1, and the status "Evans" uses the Ramsey property of finite permutations (Böttcher and Foniok, cited in `src/theories.rs`). The program uses one cog type; this suffices, because by Lemma 6.5 of [T] the translates of one cog span Cog_F(Q).

---

## 8. Nits (no effect on the results)

- N1 (Setting 4.1). "A map between finite subsets is an isomorphism iff it preserves the types of all pairs" needs "injective" and a domain with at least two points (or equal 1-types). All uses satisfy this.
- N2 (Lemma 4.1, Step 4). The bijectivity of the map b''_j -> b_j, z'' -> z' is not stated. It follows from Step 3 (z' is not in h(C_0)) and from (a, b) = g(a, b''). Section 2 writes it out.
- N3 (Remark after Lemma 4.1). (B) is used also in Step 3 (the map B u {*} -> B u {z'}) and in Step 5 (I_z'(t) in Q); the remark names Steps 2 and 4 only.
- N4 (Theorem 4.4, Stage 1). "The atoms of one position" should be "the atoms at this position when it is reached"; the moved atoms created at this position are not treated again.
- N5 (Theorem 4.4, Stage 2). "y < z*" needs the case of a partner in a lower <-cut; it is immediate (Section 6).
- N6 (Fact (c)). Marked PROVED without a written proof; the proof is in Section 5.

## 9. What I did not check

- [G] Lemma 1.1 (checked by another agent). It is not needed in Section 4: for 1-tuples Lemma 6.11 (i), (ii) of [T] suffices.
- [T] Lemmas 6.4 to 6.7 and the criterion of [G] Section 1.2: I used the definitions and Lemma 6.5 only; I did not recheck their proofs.
- Fraïssé's theorem ([R] Lemma 3.2 (a), CITED there).
- Whether T1[c] for c >= 2 is a Ramsey structure. Theorem 4.4 does not use it.
- Sections 4.5 onwards of [G] (out of scope).
