# 13b-check. Referee report on `proof/13b-eppa-counterexamples.md`

Status of this file: finished (first run).

I checked every proof of the author's file step by step. I checked every citation in the downloaded texts, and I checked the author lists and titles of [EHKN] and [BHK] on arXiv. I reran every command of Section 9 of the author's file. I wrote two independent programs: `examples/check13b_eppa.rs` (EPPA by a brute-force automorphism search, without the map θ of the proof) and `examples/check13b_witness.rs` (Propositions 6.5, 6.6 and Theorem 6.3 (1)). I did not edit the author's file.

Notation as in the author's file. [A] is the author's file `proof/13b-eppa-counterexamples.md`.

## 0. Verdicts

| claim | verdict | reason |
|---|---|---|
| C1 | correct | Remark 1.1: two points with one 1-type exist; an automorphism of a finite linear order is the identity. |
| C2 | correct | Theorem 3.4 checked line by line (covers, lift, B, generic copy, symmetry of τ, θ). It is the Γ-version of [EHKN] Section 3 (`ehkn.txt` lines 186–300, checked). The author's program reruns as stated; my brute-force search (Section 3.1) confirms EPPA for p = 2 (n ≤ 5), p = 3 (n ≤ 4), p = 5 (n = 3), with a negative control. |
| C3 | correct | Lemmas 2.1, 2.2 (the proof of [BKL] Theorem 9.3, `bkl.txt` line 1322, with (PR) in place of condition (1)), Lemma 3.3 and Proposition 3.5 checked. |
| C4 | correct | Proposition 3.6 checked (colour a pair by e). [EHKN] Corollary 7.2 is at `ehkn.txt` line 546, as cited. |
| C5 | correct | Proposition 3.8 checked. [EHN] Thm 1.2 (`ehn.txt` line 156), [KPT] Thm 6.2 (line 1286), Thm 4.8 (line 1109), [BPT13] Lemma 13 (`bpt.txt` line 381) say what is used. No lemma of Chapter 4 of the note assumes the Ramsey property except through `thm:kpt`. |
| C6 | correct | Theorem 4.1 = Lemma 3.3 + Proposition 3.5 + Theorem 3.4 + Proposition 3.6 + Theorem 2.5; T = c is invariant, a cocycle and not constant, and invariant coboundaries are constant. Theorem 2.5 checked step by step. |
| C7 | correct | Proposition 3.5 for Γ = Z/2; agrees with [LS] Proposition 4.1. |
| C8 | correct | Proposition 4.2 checked: the reduct, the switch of step 3 (both partial maps checked, including the order and the edge between the two new points), the local coefficients of step 4 and the span argument of step 5. The citation of `cor:ramsey-main` for B_3 rests on `09-check-judgement.md` Section 0.2 item 3 (checked). |
| C9 | correct | Theorem 4.3 (a), (b), (c) checked. Step 4 needs EA only of G_S; Step 2 needs only a twin rule (Lemma 3.7) and the induction hypothesis for S ∪ {z}. The dimension-1 remark for A_3 is correct (Section 2.4). The word "exactly" refers to S only; see Repair 6. |
| C10 | correct after repair | Lemma 3.9 and Corollary 3.10 are correct as stated in their text. The table entry says "c is not trivial"; for p = 2 this must mean "not constant". Literal counterexample: B = Y = three points with c = 1, H = Sym(3), one orbit of size 3. Repair 1. |
| C11 | correct after repair | Theorem 5.1 checked (the error term, the transfer, the limit). Consequence (1) speaks of every field of characteristic 0, but the theorem is over Q; one sentence is missing. Repair 2. |
| C12 | correct (OPEN) | Nothing in [A] or in my checks decides it. |
| C13 | correct | A_3 is not Ramsey (C4), its reduct has EPPA ([EHKN] Thm 1.1, `ehkn.txt` line 37). (N, E) with 2 ≤ n < ω classes: the EPPA argument and the finite-index argument are correct. [EHN] Thm 1.2 is the Nešetřil–Rödl theorem for free amalgamation classes (checked). |
| C14 | correct | Definition 6.1 and Lemma 6.2 checked. |
| C15 | correct | Theorem 6.3 checked; all cases of s_q + s_q' = f(x) + f(y) checked; my program confirms (1) on random two-graphs. |
| C16 | correct | Proposition 6.4 checked. |
| C17 | correct | Propositions 6.5 and 6.6 checked by hand (all local coefficients of step 4 recomputed; the orientation signs of w_0 recomputed). My independent program confirms both over F_3, F_5, F_7 and Q, and shows that the same witnesses fail over F_2. The author's runs reproduce. |
| C18 | correct after repair | Proposition 6.8 is correct. In reading R2' the local coefficient for m = 2 has two entries (v(x, y), v(y, x)); the proof does not list it, but Step 5 of Theorem 2.5 covers it. Repair 4. |
| C19 | correct | Lemma 2.3 checked. |
| C20 | correct | Proposition 7.1 checked; the fact on separation relations is in the proof of [G] Proposition 5.4 (a) (checked). |
| C21 | correct (CITED) | [BHK] Theorem 1.1 is at `rrg.txt` line 63, as cited; title and authors confirmed on arXiv (2610.39760). I did not check the proof either. |
| C22 | correct after repair | Lemma 3.7 is correct. The proof checks the cocycle equation only on the 4-sets (y, z, a, b); the 4-sets (y, a, b, b') also need a word. Repair 3. |
| (O5) correction | correct | `ehkn.txt` and the arXiv metadata of 1812.11157 list Evans, Hubička, Konečný, Nešetřil. |
| summary line "both questions get a negative answer" | correct after repair | Q1 is answered negatively only over fields of positive characteristic; over characteristic 0 it is OPEN (C12), as Section 1 of [A] says. Repair 5. |

No claim is wrong. No computation disagrees with [A].

## 1. Method

1. I read the definitions and lemmas of the note that [A] uses: `defn:local-coefficients`, `conj:local-coefficients`, `defn:least-supports`, `defn:twin-pair`, `defn:twin-rule`, `lem:twin-rule-pairs`, `lem:twin-rule-cogs`, `lem:generic-slice-replacement`, `lem:support`, `lem:fixed-classes`, `thm:kpt`, `thm:ramsey-main`, `cor:ramsey-main`, `prop:reconstruction`, `thm:criterion`, `lem:degree-one`.
2. I recomputed every proof of [A] by hand.
3. I checked each citation in the downloaded text. I fetched the arXiv abstract pages of 1812.11157 and 2610.39760 (saved in `dl/13b-check/`).
4. I reran the commands of Section 9 of [A] and wrote two independent programs (Section 3).

## 2. Notes on the proofs

### 2.1 Sections 1–2 of [A]

- Remark 1.1. Correct. The age contains the two-point structure on {a, b}, and an EPPA-witness lies in the age, so it carries a finite linear order.
- Lemma 2.1. Correct. The point y = ρ(c') lies in R, so y ∉ X, and π ∈ G_X.
- Lemma 2.2. Correct in all three parts. In the induction, C ⊆ E ∪ {c} because d ∉ C, and C ∩ E = C \ {c}. (H1) gives θ ∈ G_(E∪{d}) with θ(c) ≠ c, and θ ∈ H'. This is the proof of [BKL] Theorem 9.3, (1) ⇒ (2), with (PR) in place of (1).
- Lemma 2.3. Correct. Y ∩ π(Y) = Y \ {y}, since π fixes Y \ {y} and π(y) ∉ Y.
- Theorem 2.5. Correct. Step 1 uses the cocycle equation on q' < q < x < y; the points x with r_x or c_x non-zero are atoms, so they lie above q. In Step 5 the vector D = W_T + F u holds because W_T is the kernel of the non-zero function φ_T on D. For m = 2 the local coefficient is v(b) itself, which depends on pairs containing b_1.

### 2.2 Section 3 of [A]

- Lemma 3.2 and Lemma 3.3. Correct. The case |X_0| = 1 needs nothing (no pairs in X_0).
- Theorem 3.4. Correct. I checked: c_Y does not depend on the representatives; c_Y = δe_s; the three rules for λ_B also hold for two points (E, χ), (E, χ') with the same first coordinate and χ' − χ not constant; ψ preserves λ in both cases i < j and i > j; τ does not depend on the point of a fibre; τ(F, E) = τ(E, F) for E ≠ F in the domain; θ preserves λ_B also for two points with the same first coordinate (the two values τ(E, E) cancel).
- Proposition 3.5. Correct. For X = ∅ the value t is arbitrary; t = 0 is a valid choice. The map q' ↦ z' over X ∪ {z} preserves c (c(x, z, q') = t = c(x, z, z')) and the order.
- Proposition 3.6. Correct.
- Lemma 3.7. Correct; see Repair 3.
- Proposition 3.8. Correct. Step 3: on Y ∪ {z}, δe'' = c, and the realised point *' has e_z(*', y) = c(z, *', y) = e''(*, y). Step 4: Z/p-gain graphs are Forb(F) for a set F of irreducible structures (a loop, a pair with two values, a pair (x, y) in E_g without (y, x) in E_(−g)), so they form a free amalgamation class in the sense of [EHN]. Step 5: the copies of B_0 inside a monochromatic copy of the expanded D_0 lie in N_0, so they are copies of the expanded B_0.
- Lemma 3.9. Correct. I recomputed δε = |O| c, including the three terms with q ∈ {x, y, z} ∩ O.
- Corollary 3.10. Correct; see Repair 1 for the table.

### 2.3 Section 4 of [A]

- Theorem 4.1. Correct. Both values 0 and 1 of c occur, so T is not constant.
- Proposition 4.2. Correct. Step 1: for y, y' ≠ y_0, R_(e')(∗, y, y') = R'(∗, y_0, y) + R'(∗, y_0, y') + R(y_0, y, y'), which is R'(∗, y, y') by the 4-set condition. Step 3: π_1 (fixing (D \ {a}) ∪ {b_2''}) is a partial isomorphism because b_2'' is adjacent to b_1'' if and only if a is adjacent to b, if and only if b_2'' is adjacent to a; and b_1'' < b < b_2''. The same holds for π_2. On {a, b_1'', b, b_2''} the graph is empty or the 4-cycle a b b_1'' b_2'', so no triple lies in R. Step 4: I recomputed the three local coefficients. Step 5: (r^e, c^e, −r^e, −c^e) is in the span of (1, 0, −1, 0) and (0, 1, 0, −1); (s_e, −s_e) is a multiple of (−2, 2) when 2 ≠ 0; both B_3-orbits of pairs have E = F.
- Theorem 4.3. Correct.
  - (a): `lem:generic-slice-replacement` uses extreme amenability only to obtain a twin rule (`lem:twin-rule-exists`); Lemma 3.7 or Proposition 3.8 gives one. Step 4 uses `lem:fixed-classes` for X = S ≠ ∅ (Proposition 3.8). The induction hypothesis is needed only for sets S ∪ {z}.
  - (b): correct, with (a) for {z}.
  - (c): the four values of c on {a, a', b, b'} satisfy the cocycle equation; u = bd(a, a', b') − bd(a, a', b) is balanced; φ_T(u) = 1. The vanishing of φ_T on cogs uses (sw1)–(sw3) of the switch (as in the proof of `lem:twin-rule-cogs`): π_1 fixes q, s_2, t_2'' and π_2 fixes q, s_1, t_1''; so q lies below all atoms of cog(s, t''), and the three values T(q, ·, ·) equal T(q, s_1, s_2).
- Remark after Theorem 4.3 (dimension 1 for A_3 in characteristic 2): correct. Cog_F(Q) is Aut(B_3)-invariant, so it equals its B_3-local closure. For v ∈ BLin_F(Q) with φ_T(v) = 0: the point coefficients (r^e, c^e, r^e, c^e) lie in the span given by the squares sq of Proposition 4.2, step 3 (that step does not use the characteristic); the coefficient at () is (s_e, s_n) = (φ_T(v), φ_T(v)) = 0, since s_e = φ_T on D in characteristic 2 and s_e + s_n = 0; both orbits of pairs have E = F. So BLin_F(Q) ∩ ker φ_T ⊆ Cog_F(Q). The converse inclusion holds because φ_T vanishes on cogs.
- Section 4.4. Item 1 is correct (a compact subgroup has finite orbits and preserves the order on each). Item 3 speaks of compact subgroups; in reading R1 the group G has none (item 1), so the item is about compact subgroups of the reduct; see Repair 7. Item 4 is Lemma 2.3.

### 2.4 Section 5 of [A]

Theorem 5.1 is correct. For an injective (n+1)-tuple y of B_N, summing the cocycle equation on (q, y) over q ∈ B_N \ y gives
|B_N| δε_N(y) = (|B_N| − n − 1) τ(y) + Σ_i (−1)^i τ(y_i, y without y_i),
so |r_N(y)| ≤ 2(n+1) max|τ| / |B_N|, as stated. For alternating τ the last sum is (n+1) τ(y), so r_N = 0, as Consequence (3) says. The embedding of B_N into A⁻ over Y_N exists by the extension property. Consistency check: A_1 has H² ≠ 0 over Q ([R]), and its reduct (the circular order) has no EPPA (C20), as Theorem 5.1 requires.

### 2.5 Section 6 of [A]

- Theorem 6.3. Correct. I checked s_q + s_q' = f(x) + f(y) in the cases x, y ∉ {q, q'}; x = q, y ∉ {q, q'}; {x, y} = {q, q'}; x = q', y ∉ {q, q'}.
- Proposition 6.4. Correct.
- Section 6.3. The "canonical orientation" is a G-invariant orientation. It exists because the stabiliser of a set acts by even permutations, and it is unique up to one global reversal. For T_3 [A] fixes it by c = 1, and for P_4 by the path order. So the proofs are correct; see Repair 8 for the wording.
- Proposition 6.5. Correct. The orbit O is one orbit (an odd permutation changes c into −c ≠ c). The coefficient at a 2-set has two entries (O and the orbit O' of 3-sets with c = 0); w gives (−2, 0), which spans F × 0 when 2 ≠ 0.
- Proposition 6.6. Correct. I recomputed: every 4-subset of C_5 induces P_4; the five faces of the simplex (1, ..., 5), written in path orientation, all have sign +1 (for the face without j the sign is (−1)^(j−1) times the sign of the reordering, and the product is +1 for j = 1, ..., 5); the coefficient vectors of w_0; the five sets A_1, ..., A_5 induce paths in the orders written; π exists (8 has the neighbours 1, 6 of 3 and is not adjacent to 3); all coefficients at b ∋ 3 listed in step 4; the face {0, 1, 3} has sign +1 in A_1 and A_2.
- Proposition 6.8. Correct; see Repair 4.

### 2.6 Sections 7–8 of [A]

- Proposition 7.1. Correct in all three parts.
- Section 8. The (N, E) argument is correct: a partial isomorphism induces a partial injection between classes; extend it to a permutation of the n classes and, inside each class, to a bijection between classes of equal size.

## 3. Computations

All commands run in `experiments/local-coefficients` with `RAYON_NUM_THREADS=2`.

### 3.1 Independent EPPA check (`examples/check13b_eppa.rs`, new)

The program builds the base of B directly as a Z/p-two-graph on n·p^(n−1) fibres. It checks that the base is alternating and a cocycle on all 4-sets, that ψ embeds (X, c), and then, for every partial isomorphism φ of (X, c), it searches by backtracking with forward checking for an automorphism of the base that extends ψφψ⁻¹, and it verifies the automorphism found on all triples. It does not use the map θ of [A]. It also prints the orbit sizes of the group generated by the extensions found.

    cargo build --release --example check13b_eppa
    timeout 600 ./target/release/examples/check13b_eppa 2 4 3
    total: 559 partial isomorphisms, 0 without extension
    timeout 600 ./target/release/examples/check13b_eppa 3 3 3
    total: 93 partial isomorphisms, 0 without extension
    timeout 900 ./target/release/examples/check13b_eppa 5 3 3
    total: 93 partial isomorphisms, 0 without extension   (|base B| = 75)
    timeout 1500 ./target/release/examples/check13b_eppa 3 4 3
    total: 393 partial isomorphisms, 0 without extension  (|base B| = 108)
    timeout 1500 ./target/release/examples/check13b_eppa 2 5 3
    total: 1902 partial isomorphisms, 0 without extension (|base B| = 80)

Every line also reports "base is a Z/p-two-graph: true, psi embedding: true". The group generated by the extensions is transitive on the base in all runs (orbit sizes 32, 27, 108, 75, and 80 in the run `check13b_eppa 2 5 1`), so all orbit sizes are divisible by p, as Corollary 3.10 requires. Negative control (the same search in (X, c) itself):

    timeout 600 ./target/release/examples/check13b_eppa control 2 4 1
    control p = 2, n = 4, seed 0: 141 partial isomorphisms of (X, c), 92 do not extend to Aut(X, c)
    timeout 1500 ./target/release/examples/check13b_eppa control 3 4 3
    ... 125 ..., 81 do not extend; 127 ..., 99 do not extend; 141 ..., 80 do not extend

The numbers of partial isomorphisms (141, 209, 209 for p = 2, n = 4; 31 for n = 3; 125, 127, 141 for p = 3, n = 4) agree with the author's runs.

### 3.2 Independent witness check (`examples/check13b_witness.rs`, new)

The program computes local coefficients of reading R2 with orbits of pairs (a, b) given by a canonical form of the finite structure on a with b named. It takes E_Q to be the span of the local coefficients of one known element of W (a subspace of the true E_Q), so "inside the span" implies membership in Ŵ.

    timeout 300 ./target/release/examples/check13b_witness p66 FIELD     (FIELD = q, 3, 5, 7, 2)
    Q, F_3, F_5, F_7: bd(w_0) has 0 non-zero coefficients
                      local coefficients of v outside the span of those of w_0: 0;
                      bd(v) has 16 non-zero coefficients; coefficient of bd(v) at {0,1,3}: 1
    F_2:              14 local coefficients outside the span (for example b = [3], value [-1, -1])
    timeout 300 ./target/release/examples/check13b_witness p65 FIELD
    Q, F_3, F_5, F_7: bd(w) 0; local coefficients of a - a' outside the span: 0; bd(a - a') 6 non-zero
    F_2:              6 local coefficients outside the span (the six 2-sets)
    timeout 300 ./target/release/examples/check13b_witness o6 5
    seeds 0..4: Phi_q(v) independent of q: true (values 1, 0, 1, 1, 1)

The program also asserts that A_1, ..., A_5 of Proposition 6.6 induce paths in the orders written in [A].

### 3.3 Reruns of the author's commands

    timeout 900 ./target/release/examples/eppa13b_zp_eppa eppa 2 4 3     -> all checks passed: 3 gain graphs, 559 partial isomorphisms
    timeout 900 ./target/release/examples/eppa13b_zp_eppa eppa 3 3 3     -> all checks passed: 3 gain graphs, 93 partial isomorphisms
    timeout 900 ./target/release/examples/eppa13b_zp_eppa eppa 3 4 3     -> all checks passed: 3 gain graphs, 393 partial isomorphisms
    timeout 900 ./target/release/examples/eppa13b_zp_eppa eppa 5 3 4     -> all checks passed: 4 gain graphs, 124 partial isomorphisms
    timeout 900 ./target/release/examples/eppa13b_zp_eppa cohomology     -> 1 0 0 0 (cocycles 2 1 1 1); 0 1 0 0 (1 2 1 1); 0 0 1 0 (1 1 2 1)
    timeout 600 ./target/release/examples/eppa13b_chirality twograph3 7 1 {3,q,5,2}  -> dim W_G = 7; dim Wh_G = 21, 22, 22, 7; larger: true, true, true, false
    timeout 900 ./target/release/examples/eppa13b_chirality graph 10 1 {q,3,5,2}     -> dim W_G = 5; dim Wh_G = 13, 13, 12, 5
    timeout 900 ./target/release/examples/eppa13b_chirality graph 10 2 {q,3,5,2}     -> dim W_G = 1; dim Wh_G = 3, 3, 4, 1
    timeout 600 ./target/release/examples/eppa13b_chirality graph 11 c56 {q,3}       -> dim W_G = 1, dim Wh_G = 1, larger: false
    timeout 600 ./target/release/examples/refute_nonfree_cocycle boundaries two-graph -> T = 1, F_2: status Counterexample, separating function found and checked: true; F_3: Certificate
    timeout 600 ./target/release/examples/refute_nonfree_cocycle cohomology          -> | two-graph with a linear order | 1 | 2 | 8 | 0 0 0 0 | 1 0 0 0 |

All agree with Section 9 of [A]. I did not rerun the long runs `eppa 2 6 2 200000` and `search` (they are not needed for any claim; Propositions 6.5 and 6.6 are proved by hand and confirmed in Section 3.2). By hand, the cohomology numbers also follow: an invariant cocycle is a function T on Z/p with T(a) − T(b) + T(c) − T(a − b + c) = 0, so T − T(0) is a homomorphism from Z/p to F.

### 3.4 The literal counterexample to the table wording of C10

Let p = 2 and B = Y = {x, y, z} with c = 1 on the triple. Then B is a Z/2-two-graph (there are no 4-sets), H = Sym(B) preserves c and is transitive on the 2-subsets, and its only orbit has size 3, which is odd. So "c not trivial" in the table must mean "c not constant" for p = 2. Lemma 3.9 itself is stated correctly.

## 4. Repairs

**Repair 1 (C10, table of Section 0 of [A]).** Replace
"a group of automorphisms of a finite Z/p-two-graph B that is transitive on the pairs of a set Y on which c is not trivial has all its orbits on B of size divisible by p."
by
"a group of automorphisms of a finite Z/p-two-graph B that is transitive on the injective pairs of a set Y ⊆ B has all its orbits on B of size divisible by p, if c is not constant on the triples of Y (p = 2) or not zero on Y (p odd)."

**Repair 2 (C11, Theorem 5.1, Consequences (1)).** After "(1) In reading R1 with an EPPA reduct, Theorem 2.5 gives no counterexample over a field of characteristic 0," insert:
"Indeed, let F have characteristic 0. The invariant F-valued cocycles and coboundaries are the solutions and images of finite linear systems with rational coefficients (there are finitely many types). So every invariant F-valued cocycle is an F-linear combination of invariant Q-valued cocycles, and each of these is δ of an invariant Q-valued function by Theorem 5.1."

**Repair 3 (C22, proof of Lemma 3.7).** Replace
"The one-point extension of D by y is in the age (the cocycle equation on (y, z, a, b) reads c(z, a, b) − c(z, a, b) + σ − σ = 0)."
by
"The one-point extension of D by y is in the age. The cocycle equation holds on 4-sets without y (they lie in D), on 4-sets (y, a, b, b') with a, b, b' ∈ D \ {z} (they are copies of (z, a, b, b')), and on 4-sets (y, z, a, b), where it reads c(z, a, b) − c(z, a, b) + σ − σ = 0."

**Repair 4 (C18, proof of Proposition 6.8).** Replace
"Local coefficients for m = 1 are the row sums r_x and column sums c_x (one orbit of ordered pairs, since T_p is 2-transitive on ordered pairs), and for m = 0 the coefficient sum."
by
"Local coefficients for m = 2 are the pairs (v(x, y), v(y, x)) (the injections id and the transposition), for m = 1 the row sums r_x and column sums c_x (one orbit of ordered pairs, since T_p is 2-transitive on ordered pairs), and for m = 0 the coefficient sum. For m = 2 the local coefficient at (b_1, b_2) depends only on pairs that contain b_1, so Step 5 applies."

**Repair 5 (summary of [A] as given to the referee).** Replace
"Both questions get a negative answer, with counterexamples that have no algebraicity and least supports for every length."
by
"Q2 has a negative answer. Q1 (reading R1) has a negative answer over every field of positive characteristic; over fields of characteristic 0 it is open, and the cocycle mechanism cannot give a counterexample there. All counterexamples have no algebraicity and least supports for every length."
(Section 1 of [A] already says this; only the one-line summary is too strong.)

**Repair 6 (C9, optional precision).** At the end of the statement of Theorem 4.3 add:
"For S = ∅ and a field of characteristic other than p, the conclusion of Step 4 is open in general. For A_3 and m ≤ 2 it holds, by Proposition 4.2 and `thm:criterion`, (a) ⇒ (b)."

**Repair 7 (Section 4.4, item 3).** Replace
"So the condition "orbit sizes prime to p" of (O3) fails for every compact subgroup that is transitive enough, and it fails exactly in characteristic p."
by
"So the condition "orbit sizes prime to p" of (O3) fails for every compact subgroup of Aut(T_p) (the reduct without order) that is transitive on the injective pairs of a finite set with non-trivial c, in characteristic p. (G = Aut(T_p^<) itself has no non-trivial compact subgroups, by item 1.)"

**Repair 8 (Section 6.3, wording).** Replace
"Then each a ∈ O has a *canonical orientation* (an ordering up to even permutations),"
by
"Then the orbit O has a G-invariant orientation (an ordering of each a ∈ O up to even permutations), unique up to one global reversal; we fix one,"
and replace "canonical orientation" by "the fixed invariant orientation" in Propositions 6.5 and 6.6.
