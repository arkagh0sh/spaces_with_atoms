# Report C: independent check of the length claims

> Status: FINAL. Date: 2026-12-22. One of three independent reports on the length formula 2^d:
> [A](17-length-check-A.md) (`experiment.tex` and `ramsey-cogs.tex`), [B](17-length-check-B.md) (`ramsey-least-supports.tex`),
> [C](17-length-check-C.md) (own derivation and computation).
> The report and its line numbers refer to commit b9d1c12. The defects were repaired after the report.
> No referee has read the repaired text again. The reports take `thm:ramsey-main` as given.
> The optional defect 3 (E1 and E2) is now in `rmk:length` (1) and (5) of `experiment.tex` and after `cor:length` in `ramsey-cogs.tex`.
> The scripts and the raw output that Part 2 names are not in the repository.

## Part 1. Own derivation (written before I read any written length proof)

Notation. G = Aut(A/S), Q an S-orbit of increasing m-tuples of points outside S, M = Lin_F Q.
For I in {1..m}: Q_I = the projection of Q to the positions in I (an S-orbit of length |I|), v_I = the projection of v.
Bal(Q_I) = balanced vectors for |I| >= 1, and Bal(Q_{}) = F. Cog = span of cogs.
M_k = { v in M : v_I = 0 for all |I| < k }. So M_0 = M, M_{m+1} = 0, all M_k invariant.

(U) Upper bound. The map M_k -> prod_{|I|=k} Lin Q_I, v -> (v_I), is equivariant with kernel M_{k+1}. For k >= 1 its
    image is in prod Bal(Q_I). The index is the set I, not the orbit Q_I (Q_I = Q_J is possible for I != J).
    If all Bal(Q_I) with |I| = k are simple, M_k/M_{k+1} has length <= C(m,k). Sum: <= 2^m.
(S) Simplicity. Let 0 != v in an invariant U <= Lin Q_I, v(c) != 0, Delta a duo orbit of Q_I. Move Delta so that c is a first
    component. Take a switch b of c over D = S + atoms(v) with (c,b) in Delta. A tuple c' != c of supp v misses some c_j, since
    increasing tuples with the same entries are equal. pi_j then fixes every pi_K(c') with j not in K. So prod(1-pi_j) v =
    v(c) cog(c,b), and U contains all cogs of Delta. So U contains Cog(Q_I). If Bal(Q_I) = Cog(Q_I), Bal(Q_I) is simple
    (it is nonzero, since a duo orbit exists). For I empty, Bal = F is simple.
(L) Lower bound. Fix I, |I| = k >= 1, a in Q. Take a switch b of a_I over S + a. w = sum_{K in I} (-1)^|K| a[b/K] is in M (a[b/K] =
    pi_K(a)). If |J| <= k and J != I, some i in I is not in J, and the terms K, K+{i} cancel in w_J. So w_J = 0. And w_I is a
    vector of Bal(Q_I) with coefficient 1 at a_I. So the image of M_k contains, for each I, a nonzero vector supported in the
    I-component alone. By simplicity the image is the full direct sum. So length(M_k/M_{k+1}) = C(m,k), total 2^m.
    A module with a composition series of length l has no strict chain longer than l (Jordan-Hoelder/Schreier).

Which hypothesis is used where:
- homogeneous + finitely many relations: finitely many orbits (t finite; existence of a duo orbit from switches).
- no algebraicity: switches over every finite D. Used in (S) (nonzero Cog) and in (L).
- Ramsey + least supports: only through Bal = Cog (thm:ramsey-main), for every S-orbit Q_I with 1 <= |I| <= m.
- field: none. In characteristic 2 the signs are 1 and the coefficient of c in the cog is still 1.
- (3) needs Bal = Cog for S-orbits with S nonempty, and (S), (L) with Aut(A/S). It does not follow from the case S = {} alone.
- small cases: d = 0: Q = {()}, length 1. d = 1: length 2. t orbits: length is additive over a direct sum.

Two extra facts that follow (used to judge the controls):
(E1) With no algebraicity alone, length(Lin Q) >= 2^m. For (L) without simplicity use Cog(Q_I) in place of Bal(Q_I): the lifts generate
     a submodule whose image contains prod Cog(Q_I), and Cog(Q_I) is simple by (S).
(E2) length(Lin O) >= (2^d - 1) + length(Bal(O)). So length 2^d for O forces Bal(O) = Cog(O). Hence the hypothesis of (4) is also
     necessary: (1) holds for all orbits of m-tuples with 1 <= m <= d if and only if Bal = Cog for all these orbits.

Verdict of Part 1: (1), (2), (3), (4) are all correct, given thm:ramsey-main.

## Part 2. Computation

Scripts: `lencheck/C/` (`layer.cpp` + `run2.sh`/`R.sh` + GAP MeatAxe; `lattice.cpp` + `L.sh`; `summ.py`; job lists `jobs*.txt`; raw output `out/`).

Method. N = a finite substructure, planted in a larger finite substructure NN of A. V(N) = span of the tuples of O inside N.
An embedding e: N -> NN extends to an automorphism (homogeneity). So sum c_e e(v) lies in every invariant subspace that contains v.
- LOWER (exact, no truncation): explicit invariant kernels X_0 > X_1 > ... (kernels of projections; for controls also projections to
  classes and phi). The number of layers T_i = X_i(N)/X_{i+1}(N) that are not 0 is a true lower bound for the length.
- UPPER, `layer.cpp`: B_i = all combinations sum c_e e that map T_i into T_i. If B_i acts irreducibly on T_i (MeatAxe), then an invariant
  subspace between X_{i+1} and X_i that meets the image of V(N) contains all of X_i(N). "full" = dim B_i = k^2: true over all extension fields.
- UPPER, `lattice.cpp`, free of theory: cl(v) = V(N) cap span{e(v)} for every v in V(N) over F_2 or F_3, all closed joins, longest chain.
Truncation. (T1) NN too small: spans are too small, so the upper bound is too LARGE, never too small. Cure: larger NN; the minimum over all NN
is valid. (T2) N too small or special: an extra submodule can be invisible on N. Cure: many N. This happens in fact: for A_1 the N with the
circular order equal to the linear order shows 4 factors, other N show 5.
So the runs show: no invariant subspace beyond the 2^d chain has a trace on the tested N. They do not prove that none exists (T2).

Results for structures that satisfy the hypotheses (p = 2, 3, 32749; "exact" = lower = upper on N):
| structure, orbit | N (points), largest NN | visible factors |
|---|---|---|
| (Q,<) d=0,1,2,3 | 3; 6; 5; 6 and 7 points, NN <= 21 | 1, 2, 4, 8 exact |
| (Q,<), S={s} or {s<s'}: m=2 one side / two sides, m=3 (2+1), (1+1+1) | 5 to 8 points | 4, 4, 8, 8 exact |
| random ordered graph d=1 | 3 random N on 5 points | 2 exact |
| same, d=2, edges and non-edges | K_6, empty_6, 10 random N on 5 points | exact; 4 whenever all layers are visible, also with balanced layer of dim 6 |
| same, all increasing pairs (t=2) | 2 N on 6 points, NN=88 | 8 = 2*2^2 exact |
| same, d=3: triangles, empty triples, types 101, 110, 010 | 6, 7 points | 8 exact in all five types |
| same, S={s}: x1<s<x2; both above s with different adjacency to s | 6 points, NN <= 110 | 4 exact |
| universal homogeneous permutation d=2, both orbits | 5, 6 points, NN <= 60 | 4 exact |
Theory-free lattice test: (Q,<) d=1: 2 (F_2, F_3); d=2: 4 (F_2, F_3), and the full list of cyclic traces agrees with the hand
count (7 for F_2, 8 for F_3, including {v_1=v_2}); d=2 with S={s}: 4; ordered graph d=1: 2, edges: 4 (F_2, F_3), with S={s}: 4.

Controls (the method must give a different number):
| structure | failing hypothesis | result | 2^d |
|---|---|---|---|
| Q[Q], E convex, d=1 | least supports | 3 exact (both tests; F_2, F_3, 32749) | 2 |
| same, d=2, pairs in one class / in two classes | least supports | 5 exact / 9 exact (9: F_2, F_3 only) | 4 |
| E generic to <, infinitely many or 2 classes, d=1 | least supports (and Ramsey) | 3 exact | 2 |
| same, d=2, one class | | 5 exact | 4 |
| same, two classes (n=omega / n=2) | | >= 8 visible (N too small for the 9th) / 5 exact | 4 |
| A_1 = generic linear order + generic circular order, d=2 | Ramsey only (least supports up to length 2 hold) | 5 exact, 5 different N | 4 |
| Q x {0,1} with matched pairs, d=2 matched pair / d=3 | algebraicity | 2 / 4 exact | 4 / 8 |
With only the coordinate projections as chain, the irreducibility test fails on these controls at once (for Q[Q], d=1: 5 = 2 + 3), so the
upper bound test does detect a false 2^d.
So Ramsey, least supports and no algebraicity are each needed for the formula. A_1 shows that (4) needs its hypothesis for m = 2 itself.

Failures and open runs. (a) My first program (`trace.cpp`, one algebra for all of V(N)) gives a valid but weak bound (6 instead of 4 for Q, d=2);
I replaced it. (b) Copies planted near the border or with no gaps give too large upper bounds; I added margins. (c) Several runs first gave
larger upper bounds; all but one became exact with larger NN. Not resolved: graph type 110 with N=0011222 (upper bound > 8 at NN=39;
the same type is exact for N=0001122). (d) `lattice.cpp` did not converge for (Q,<) d=3 (8 against 7 visible at NN=18, time out at 24)
and for A_1 (6 against 5 at NN=48). (e) d=3 with S nonempty for graphs and d >= 4 were not run.

## Part 3. Comparison with the written proofs (read after Parts 1 and 2)

experiment.tex `cor:length`, ramsey-least-supports.tex `sec:length` and ramsey-cogs.tex `cor:length` are correct. I found no mathematical error.
The argument is mine, with one difference: the two long documents order the position sets J_1, ..., J_{2^d} and remove one J at a time;
the cog note and I take all J of one size together. In both forms the index is the set J, not the orbit Q_J. That is necessary.

Checked in detail: V_i equivariant; u in V_i and u_J != 0 (coefficient of a o iota_J is 1 since b_j != a_j); J' = J minus a point comes before J;
the k = 0 case; U_J != 0; v - u in V_{i+1}; Jordan-Hoelder; additivity in (2); d = 0.
Cited items fit: lem:switches-exist, lem:switch (3), lem:projections, lem:minimality, thm:ramsey-main; in the standalone document
lem:twin-rule-exists, lem:twin-rule-pairs, lem:slice (1), lem:twin-rule-cogs, lem:cogs (1), lem:extraction (1), eg:twin-rule-cogs (2).
The induction in lem:length-duo-orbits is correct (tau(D) is never empty by (t1); the induction is over all S). In the cog note the case
J = {} is covered (the proof of thm:main treats I = {} at line 855). [Pon26, Thm 1.1] and [YBK26, Claim 8.1, Cor. 8.16] say what the texts claim.
The table in eg:length is correct in both documents; (2,4) is a switch of (1,3) over {1,3}.

Small defects (none changes a result):
1. experiment.tex, rmk:length (2), lines 6939-6945. "The same proof" for S-orbits needs one more change than the text says: Step 1 of cor:length
   takes a switch over the set of the entries of a. For an S-orbit it must be a switch over S + a. Otherwise the mixed tuples need not be in Q,
   and defn:switch does not even apply. Also Aut(A/S) must replace Aut(A) in lem:minimality (the sigma that maps a' to a).
   Repair: "In Step 1, take a switch over S and the entries of a. The proofs of lem:extraction and lem:minimality work for S-orbits if S is a
   subset of D and Aut(A/S) replaces Aut(A)."
2. ramsey-least-supports.tex, rmk:intro-origin (lines 251-280), is out of date after the new section. It says that five statements with a proof
   are not statements of the note; lem:length-duo-orbits is a sixth (the note has the stronger lem:switches-exist with another proof). It also says
   that Sections 4.1 to 4.4 of the note are chap:proof; cor:length is in Section 4.4 of the note but in chap:scope here.
   rmk:length does say that the reports do not cover the section, so the status of the check is stated correctly.
3. Optional. rmk:length (1) of the note can say more: with no algebraicity, the length is always >= 2^d, and the formula 2^m for all orbits with
   1 <= m <= d is equivalent to Bal = Cog for these orbits (E1, E2 above).
4. For information. rmk:length (3) says that 02-gaps.md contains a check of Corollary 6.14. That check is one table entry ("correct"), line 50.
   I read Corollary 6.14 now; it is correct (upper bound by dimensions of E_Q, lower bound by generated subspaces).

Numbering: "Corollary 4.23" and "Remark 4.25 (2)" are right by my count from cor:ramsey-main = 4.20 (aux/experiment.aux is older than the section).

## Not checked
thm:ramsey-main itself and the lemmas before it (taken as given); the literature results for Ramsey and least supports of the example structures;
the LaTeX build; proofs for the invariance of phi beyond a short own argument; (3) by computation for d = 3 in graphs.
