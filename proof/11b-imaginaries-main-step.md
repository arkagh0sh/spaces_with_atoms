# Task G1: the imaginary main step (MS^eq)

Status: IN PROGRESS (first save). This file is written in stages.

## 0. Result (preliminary)

- (O1) Cog_F(Q) is contained in BLin^eq_F(Q): checked, PROVED (see Section 2).
- (O2) m = 1: BLin^eq_F(Q) = Cog_F(Q) under no algebraicity alone: checked, PROVED.
- The K-method of Chapter 4 without least supports: the information
  "K contains Aut(A/S u T) and a twin move of each atom" does NOT force the
  orbit sums to vanish (examples in Section 4). A new ingredient is needed.

(More to come.)

## Working notes (save 2, to be rewritten)

- KEY LEMMA (proved in notes): every nontrivial invariant equivalence relation ~ on an
  S-orbit Q contains R_j for some j, where R_j = "agree off position j, and the j-th
  entries lie in one minimal block over S and the other entries". Hence
  BLin^eq(Q) = BLin^loc(Q) := {v : R_j-class sums vanish, j = 1..m}.
- Xi := R_1 v ... v R_m. Every cog lies in one Xi-class; BLin^eq splits along Xi-classes.
- TRANSPORT LEMMA (Ramsey + no algebraicity): if w in Cog(Theta_{i,z}) and P = atoms(w),
  then I_z(w) - I_y(w) in Cog(Q) for every y in the minimal block of z over S u P.
  (twin rule over S u {z} u P only; other atoms of v play no role.)
- PIVOT LEMMA: if the slices at position i can be transported to one common point, v in Cog.
- CRUX OF (O5) IS FALSE as an implication: convexly ordered binary branching C-relation,
  m = 1, v = z1 - z3 (a cog). Twin moves stabilise the cone L_n, n = meet(z1, z3);
  every subgroup of G_{L_n} has an orbit (of z1) with v-sum 1.
- Ramsey citations: CE: KPT Thm 6.6 + Cor 6.8 (checked in text). C-relation: Bod12
  Example 8.1.8 (statement read), Bodirsky "New Ramsey classes from old" (EJC 2014).
- PLAN (save 3): conditional theorem under a pivot property (P); (P) holds for CE
  (position 1) and for the C-relation (Xi-classes are products of cones). Experiment:
  Rust example imaginary_main_step.rs, windows for CE, CE+2 orders (where (P) can fail),
  C-relation; certify BLin^loc n Lin(Q_T) in span of window cogs.
