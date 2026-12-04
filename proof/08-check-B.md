# 08. Referee check B-twin of the draft Chapter 4 (Section "Twin rules")

**Object.** The draft Chapter 4 ("Ramsey structures with least supports") in
`/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/ch4-clean.tex`.
Line numbers below refer to this file. The full note with this chapter is `experiment-clean.tex` in the same
directory; its PDF is `tex-clean/experiment-clean.pdf` (Section 4.3 "Twin rules" is on pages 81 to 87).

**Scope (referee B-twin).** `defn:twin-rule` (4.10), `eg:twin-rule` (4.11), `eg:twin-rule-graph` (4.12),
`lem:twin-rule-exists` (4.13), `lem:twin-rule-pairs` (4.14), `lem:twin-rule-cogs` (4.15),
`lem:generic-slice-replacement` (4.16), `eg:generic-slice-replacement` (4.17), Figure `fig:twin-rule` (4.1).

**Method.** I checked every step against the exact statements of Chapters 1 to 3 of the note:
`conv:parameters`, `lem:finitely-many-orbits`, `defn:switch`, `lem:switch`, `defn:duo-orbit`,
`lem:duo-orbit-one-pair`, `lem:cogs`, `defn:twin-pair`, `defn:slice`, `lem:slice`, `lem:binary`,
`lem:extension`, `defn:no-algebraicity`, `conv:topology`, `defn:extremely-amenable`. I recomputed the three
examples. I compared the section with `proof/03-example-G2.md` ([E2]) and its check
`proof/03-example-G2-check.md`. I wrote and ran one Rust program (Section 9).

**Order of work, stated honestly.** The task asked me to re-derive `lem:twin-rule-cogs` before I read its
proof. I printed the whole section in one command, so I saw the proof text once before my derivation.
I then wrote my own derivation from the definitions (Section 1), without looking at the text, and compared
it with the draft step by step afterwards. The two arguments agree.

---

## 0. Verdicts

**Main result.** I found no error in the definition and in the four lemmas of the section. In my judgement,
`lem:twin-rule-exists`, `lem:twin-rule-pairs`, `lem:twin-rule-cogs` and `lem:generic-slice-replacement` are
proved as stated, with every hypothesis used, and every use of an earlier statement matches its exact
statement. So the part of `thm:ramsey-main` that depends on this section (Step 2) stands.
The errors that I found are in the examples: three false sentences, none of them used by a proof. There are
two missing one-line justifications (nits), and one figure has a typesetting defect.

| Statement | Verdict | Note |
|---|---|---|
| `defn:twin-rule` (4.10) | correct | Consistent; (t1) to (t4) are all used, and (t4) is necessary (Section 8.2). |
| `eg:twin-rule` (4.11) | correct after repair | **N1**: the text does not check that tau(D) is not empty, which (t1) needs. |
| `eg:twin-rule-graph` (4.12) | correct after repair | (t1) to (t4) and non-emptiness recomputed: correct. **E1**: the last sentence omits "no algebraicity" and is false as stated. |
| `lem:twin-rule-exists` (4.13) | correct | Compactness, finite intersections, action, invariance of Y_0, continuity and (t4) checked. **N2**: the sets Omega_D are not empty; the text does not say it. |
| `lem:twin-rule-pairs` (4.14) | correct | Uses the characterisation in `defn:twin-pair`. |
| `lem:twin-rule-cogs` (4.15) | correct | Re-derived independently (Section 1). D_1, D_2 contain S u {z} and lie in D''; pi''_j(D_2) = D_1 exactly; (t4) applies; the switch has (sw1) to (sw3) at all m positions, z'' included; D_3 lies in g(D'') and in D_0; kappa g maps the pair to the pair; `lem:duo-orbit-one-pair` applies; formula and signs correct. |
| `lem:generic-slice-replacement` (4.16) | correct | Formula for h(v) - v with several positions correct; slices balanced by `lem:slice` (3); case m = 1 correct; D_0 finite and contains what `lem:twin-rule-cogs` needs. |
| `eg:generic-slice-replacement` (4.17) | correct after repair | Slice, duo orbit, h(v), h(v) - v and its sign recomputed: correct. **E2**: the choice of c' must avoid D. **E3**: the last sentence is false for the largest atom 4. |
| Figure `fig:twin-rule` (4.1) | correct after repair | Content correct. **R1**: the leader line of the label tau(D_0) crosses the label 7/2. |

**Errors** (minor; they are in examples and do not affect any statement or proof):

- **E1** (`eg:twin-rule-graph`, lines 455-456). "`lem:twin-rule-exists` shows that a twin rule always exists
  if Aut(A/S u {z}) is extremely amenable." The lemma also assumes no algebraicity, and the sentence is false
  without it. Counterexample (Section 2.3): A = (Q, <, P, L) with P = {p} and L = {x | x < p}, S empty,
  z = p. Here Aut(A/{p}) = Aut(A) is extremely amenable, but no twin rule for p exists, since every
  automorphism fixes p and (t2) fails for every D.
- **E2** (`eg:generic-slice-replacement` (1), line 801). "choose c' > 1 such that no element of D lies
  between 1 and c'". This allows c' in D, for example c' = 3 if D = {1, 3}. For such a c', the claims "c'
  is a switch of 1 over D" and "c' < 3" are false. The same wording is in `eg:duo-orbit` (Chapter 3) and in
  `eg:ramsey-main` (outside my scope); the same repair applies there.
- **E3** (`eg:generic-slice-replacement`, last sentence, lines 822-826). "moves z into the open interval
  between z and the next atom": the atom 4 has no next atom. For z = 4, tau(D_0) is the set of all y > 4.

**Nits with a missing justification** (true facts that the text does not state):

- **N1** (`eg:twin-rule`, line 405). Non-emptiness of tau(D), needed for (t1), is not checked.
  (`eg:twin-rule-graph` does check it.)
- **N2** (`lem:twin-rule-exists`, Step 1, line 478). Each Omega_D is non-empty because A is infinite (no
  algebraicity). This is needed for Y to be non-empty and for "Choose tau in Y with ..." in Step 2.

**Readability.** Section 11 lists eight places with a concrete better wording. The most useful ones: the
leader line of the figure (R1); the symmetric names D_1 = D'' \ {a_j} and D_2 = D'' \ {b''_j} in
`lem:twin-rule-cogs` (b) (R4); the bijection of `lem:slice` (1) in the computation of h(v) - v (R6).

**Computations** (Section 9; program `experiments/local-coefficients/examples/checkB_twin_rule.rs`).
In the random ordered graph G and the random ordered 3-uniform hypergraph H, with explicit twin rules:
`lem:twin-rule-cogs` holds in 20 000 of 20 000 random configurations for each structure (S of size 0 to 2,
m from 2 to 4, every position i, up to 4 more points in D_0); the formula `eq:twin-rule-cog` holds in all of
them. `lem:generic-slice-replacement` (m = 2) holds in all 2 765 (G) and 4 976 (H) random balanced vectors,
over F_2, F_3 and F_1000003, with the cogs inside D_0 u {z'}. A negative control in H, a rule with
(t1), (t2), (t3) but without (t4), fails `lem:twin-rule-cogs` in 20 000 of 20 000 configurations, and the
decomposition inside D_0 u {z'} fails for 14 % to 17 % of the vectors (depending on the field).

---

## 1. My derivation of `lem:twin-rule-cogs`, and the comparison

Notation as in the statement. Let â = I_z(a) and b̂ = I_{z'}(b), and let Δ̂ be the Aut(A/S)-orbit of
(â, b̂). The tuples of Θ lie in binom(A \ (S u {z}), m - 1) by `lem:slice` (1) and `conv:parameters` (3).
So z, S and the entries of a, b are pairwise disjoint as needed.

**(a) â, b̂ are in Q.** By `lem:slice` (1), I_z(a) and I_z(b) are in Q. By (t2) for D_0, some pi fixes
D_0 \ {z} and maps z to z'. It fixes S and b, so pi is in Aut(A/S) and pi(I_z(b)) = b̂.

**(b) A switch of â over an arbitrary finite D' containing S u â.** Then D' contains S u {z} u a. The duo
orbit Δ gives a switch b'' with pi''_1, ..., pi''_{m-1} of a over D', with respect to S u {z}, with
(a, b'') in Δ. By `lem:switch` (2), the b''_j are distinct and outside D'. Let D'' = D' u b'', take z'' in
tau(D''), so z'' is outside D''. By (t2), some rho fixes D'' \ {z} and maps z to z''.
For position i: rho fixes D' \ {z}, maps z to z'' (z'' differs from z since z is in D''), and fixes every
b''_k (b''_k is in D'' and differs from z, since z is in D').
For the position delta_i(j) (entry a_j): pi''_j fixes D' \ {a_j}, which contains S u {z}. So pi''_j is in
Aut(A/S u {z}), and (t4) applies to it. Let E = D'' \ {b''_j}. It contains S u {z} and lies in D''. As a set,
E = (D' \ {a_j}) u {a_j} u {b''_k : k ≠ j}. By (sw1), (sw2), (sw3), pi''_j(E) = (D' \ {a_j}) u b'', which is
D'' \ {a_j} (since a_j is not an entry of b''). By (t3), z'' is in tau(E) and in tau(D'' \ {a_j}). By (t4),
pi''_j(z'') is in tau(pi''_j(E)) = tau(D'' \ {a_j}). By (t1), some kappa_j in Aut(A/D'' \ {a_j}) maps
pi''_j(z'') to z''. Then kappa_j pi''_j fixes D' \ {a_j}, maps a_j to b''_j (b''_j is in D'' \ {a_j}), fixes
b''_k for k ≠ j, and fixes z''. So I_{z''}(b'') with these m automorphisms satisfies (sw1), (sw2), (sw3) at
all m positions.

**(c) (â, I_{z''}(b'')) is in Δ̂.** Some g in Aut(A/S u {z}) fixes a and maps b'' to b. Let
D_3 = S u {z} u a u b. Then D_3 lies in g(D'') = g(D') u b and in D_0. By (t4) and (t3), g(z'') is in
tau(g(D'')), which lies in tau(D_3); and z' is in tau(D_0), which lies in tau(D_3). By (t1), some kappa in
Aut(A/D_3) maps g(z'') to z'. Then kappa g is in Aut(A/S), fixes z and a, maps b'' to b and z'' to z'.

**Conclusion.** By `lem:duo-orbit-one-pair` (with â, b̂ in Q by (a)), Δ̂ is a duo orbit. The map
K -> (K' = delta_i^{-1}(K), [i in K]) is a bijection from the subsets of {1, ..., m} to the pairs (subset of
{1, ..., m-1}, bit). The mixed tuple of (â, b̂) for K is I_z(mixed(a, b, K')) with sign (-1)^{|K'|} if i is
not in K, and I_{z'}(mixed(a, b, K')) with sign -(-1)^{|K'|} if i is in K. Since I_y is linear, this gives
`eq:twin-rule-cog`.

**Comparison.** The draft argues in the same way, with D_1 = (D' \ {a_j}) u b'' (my D'' \ {a_j}; the two sets
are equal) and D_2 = D'' \ {b''_j} (my E). Every step of the draft is in my derivation, and conversely.
The draft leaves two reasons implicit (z'' ≠ z, and b''_k ≠ z); see R5 in Section 11.

---

## 2. `defn:twin-rule`, `eg:twin-rule`, `eg:twin-rule-graph`

### 2.1 The definition

(t1) makes tau(D) one Aut(A/D)-orbit of a point outside D; so tau(D) is not empty and lies in A \ D (the
requirement "tau(D) ⊆ A \ D" in the first sentence is then automatic). By (t1), (t2) for one point of
tau(D) gives (t2) for all points: if pi works for z' and rho is in Aut(A/D), then rho pi works for rho(z').
(t4) is meaningful, since every sigma in Aut(A/S u {z}) maps the domain of tau onto itself.

### 2.2 `eg:twin-rule` (A = Ord, S empty)

Recomputed. tau(D) is the open interval from z to the next element of D, or (z, infinity). It contains no
point of D. (t1): the text shows that tau(D) is the Aut(Ord/D)-orbit of each of its points, if it has one.
It does not say that tau(D) is not empty; this holds since Q is dense and has no largest element (**N1**).
(t2): no point of D lies in [z, y] except z, so the map that fixes D \ {z} and sends z to y preserves <.
(t3) and (t4): correct as stated (sigma fixes z, preserves <, and maps "c > z" to "sigma(c) > z").

### 2.3 `eg:twin-rule-graph` (the random ordered graph)

Recomputed, condition by condition.
- (t1), non-empty: the ordered graph on D u {*} with * directly above z (with respect to D), with the edges
  of z to D \ {z}, and with no edge to z, is a finite ordered graph. It is in the age (`tab:list`, entry
  `row:ordered-graph`). `lem:extension` (1) with Z = D and g the inclusion gives an embedding that fixes D;
  the image of * is in tau(D). Same relations to D: the order of y to every c in D is fixed by (i) (for
  c < z we get c < z < y), and the edges by (ii), (iii). With `lem:binary` (all points have the same 1-type,
  since E and < are irreflexive), the map that fixes D and sends y to y' extends to rho in Aut(A/D).
  Conversely Aut(A/D) maps tau(D) into tau(D). So tau(D) is one orbit. Correct.
- (t2): z' is outside D, no point of D is between z and z', and (ii) holds. By `lem:binary` (also for
  D = {z}, with the 1-type), the map extends. Correct.
- (t3), (t4): correct; the conditions (i) to (iii) are stated with z, D, < and E only.
- The variant "(y, z) in E" is also a twin rule. Correct.
- **E1.** The last sentence omits no algebraicity. Counterexample: A = (Q, <, P, L), where P = {p} and
  L = {x in Q | x < p}. A is homogeneous: a finite partial isomorphism fixes p if p is in its domain, and it
  preserves L; it extends on each of the two halves, which are copies of Ord. A has finitely many relations,
  one of them a linear order, and it has algebraicity. Aut(A) is the stabiliser of p in Aut(Ord), an open
  subgroup of Aut(Ord), so it is extremely amenable (`thm:kpt` for Ord, or KPT05 Theorem 4.8 and BPT13
  Lemma 13). Take S empty and z = p. Then Aut(A/S u {z}) = Aut(A) is extremely amenable. Every automorphism
  fixes p, so (t2) would give a point z' = p in tau(D), but tau(D) does not meet D, which contains p. So there
  is no twin rule for p over the empty set. Repair in Section 10.

---

## 3. `lem:twin-rule-exists`

- **Step 1.** Omega_D is finite by `lem:finitely-many-orbits` (X = D, k = 1). Y is a product of finite
  discrete spaces, so compact Hausdorff (`conv:topology` (3)). The condition (t2) for D depends on the
  coordinate D only; (t3) for D ⊆ D' depends on two coordinates. A set of points of Y defined by finitely many
  coordinates with finite value sets is closed (and open). So Y_0 is closed. Correct.
  **N2:** each Omega_D is non-empty because A \ D is non-empty: since A has no algebraicity and z is not in
  S, the set {pi(z) | pi in Aut(A/S)} is infinite. The text needs this for Y to be non-empty (and so for the
  phrase "Choose tau in Y with ..."); it does not say it.
- **Step 2.** The finite intersection property is used correctly: Y_0 is the intersection of the closed sets
  defined by the single conditions, and Y is compact. For finitely many conditions with sets D_1, ..., D_r,
  no algebraicity gives pi* in Aut(A/D* \ {z}) with z* = pi*(z) outside D* (the orbit of z over the finite set
  D* \ {z} is infinite, and z is not in D* \ {z}). Then G_{D_k} z* is in Omega_{D_k}, since z* is outside D_k.
  (t2) for D_k: rho pi* works. (t3) for D_k ⊆ D_l: Aut(A/D_l) ⊆ Aut(A/D_k). Correct.
- **Step 3.** Well defined: sigma Aut(A/sigma^{-1}(D)) sigma^{-1} = Aut(A/D), so sigma maps an
  Aut(A/sigma^{-1}(D))-orbit of a point outside sigma^{-1}(D) onto an Aut(A/D)-orbit of a point outside D.
  It is a (left) action: ((sigma sigma') . tau)(D) = sigma(sigma'(tau(sigma'^{-1} sigma^{-1}(D)))).
  Invariance of Y_0: for (t2), sigma pi sigma^{-1} maps z to sigma(z'') = z' and fixes D \ {z}, because
  sigma^{-1}(c) is in sigma^{-1}(D) \ {z} for c in D \ {z} (sigma fixes z). For (t3): monotone. Continuity:
  on the open set {sigma' | sigma' = sigma on D_0} times Y, the coordinate map equals
  (sigma', tau') -> sigma(tau'(D_0)), which depends on one coordinate of tau' only. Correct. (The name D_0
  clashes with D_0 of the next two lemmas; see R2.)
- **Step 4.** A fixed point lies in Y_0, so it has (t1) to (t3). The displayed computation gives (t4).
  Correct.
- Hypotheses: no algebraicity is used in Step 2 (and for N2); extreme amenability in Step 4.

---

## 4. `lem:twin-rule-pairs`

By (t2), z' is in the S-orbit of z. For finite D_1 containing S u {z}, a point z'' of tau(D_1) is outside D_1,
some pi_1 fixes D_1 \ {z} and maps z to z''; by (t3), z' and z'' lie in tau(S u {z}); by (t1), some rho in
Aut(A/S u {z}) maps z'' to z'. So (z, pi_1(z)) = (z, z'') lies in the Aut(A/S)-orbit of (z, z'). This is the
characterisation in `defn:twin-pair` (which holds by `defn:duo-orbit` and `lem:duo-orbit-one-pair` for the
length-1 orbit of z). Correct. (The case D_1 = D is allowed.)

---

## 5. `lem:twin-rule-cogs`: the points that the task named

- **D_1 and D_2.** D_1 = (D' \ {a_j}) u b'' contains S u {z}, since a_j is outside S u {z}. D_2 = D'' \ {b''_j}
  contains S u {z}, since b''_j is outside D'. Both lie in D''. Correct.
- **pi''_j(D_2) = D_1 exactly.** D_2 = (D' \ {a_j}) u {a_j} u {b''_k : k ≠ j}: this uses a_j in D', b''_j
  outside D' and b''_j ≠ b''_k (`lem:switch` (2)). The images are D' \ {a_j} (sw1), b''_j (sw2) and the b''_k
  (sw3). Their union is D_1. Correct.
- **(t4) applies to pi''_j.** pi''_j fixes D' \ {a_j}, which contains S u {z}. Correct.
- **The switch.** For position i, rho: (sw1) on D' \ {z}, (sw2) z'' ≠ z, (sw3) all b''_k. For the position
  delta_i(j), kappa_j pi''_j: (sw1) on D' \ {a_j} (it lies in D_1, which kappa_j fixes), (sw2) a_j -> b''_j,
  (sw3) b''_k for k ≠ j (in D_1) and z'' (by the choice of kappa_j). All m entries of the switch, z''
  included, are covered. â is in binom(A \ S, m) by (a). Correct.
- **(c).** g(D'') contains g(S u {z} u a u b'') = D_3, and D_0 contains D_3 by hypothesis. g(D'') contains
  S u {z}, so tau(g(D'')) is defined. kappa g fixes S, z and a (kappa fixes D_3, g fixes S u {z} u a), maps
  b'' to b (kappa fixes b) and z'' to z'. So it maps (â, I_{z''}(b'')) to (â, b̂). Correct.
- **`lem:duo-orbit-one-pair`.** Its hypotheses: â, b̂ in Q (part (a)); for every finite D containing S u â,
  a switch of â over D in Δ̂ (parts (b) and (c), with D' = D arbitrary). Correct.
- **Formula and signs.** Section 1. Correct.
- **Quantifier order.** (a, b) and D_0 are given before z'; D' is arbitrary and comes after z'; b'', D'',
  z'', rho depend on D'; kappa_j depends on j; g depends on b''; kappa depends on g(z''). Correct.
- **Degenerate case m = 2** (Θ of length 1): D_2 = D', D_1 = (D' \ {a_1}) u {b''_1}. Correct.

---

## 6. `lem:generic-slice-replacement`

- **Twin rule.** `lem:twin-rule-exists` applies: no algebraicity, z in T is outside S, and Aut(A/S u {z}) is
  extremely amenable.
- **Case m = 1.** D_0 = S u T contains S u {z}. h fixes D_0 \ {z}, so h is in Aut(A/S), fixes T \ {z}, and
  h(z) = z' is outside D_0, so h(z) ≠ z. h(v) - v = v(z)(z' - z) = -v(z) cog(z, z'). By
  `lem:twin-rule-pairs`, (z, z') lies in a duo orbit of the S-orbit of z, which is Q since (z) is in Q.
  Correct. (Balance of v is not needed here.)
- **Case m ≥ 2.** For i in J, z is the i-th entry of a tuple of Q with non-zero coefficient, so `lem:slice`
  applies: Θ_i is an (S u {z})-orbit of length m - 1, and w_i is balanced by `lem:slice` (3) (m ≥ 2, v
  balanced). The hypothesis writes w_i as a finite combination of cogs of Θ_i. D_0 is finite and contains
  S u {z} and all entries of all a^{i,r}, b^{i,r}; one z' in tau(D_0) serves all i and r at once.
- **h(v) - v with several positions.** For c with v(c) ≠ 0: if z is not an entry, h(c) = c. If z is an entry,
  it is at exactly one position i, and i is in J. By `lem:slice` (1), I^i_z is a bijection from Θ_i onto the
  tuples of Q with z at position i, and w_i(t) = v(I^i_z(t)). So the part of v on these tuples is I^i_z(w_i);
  h maps it to I^i_{z'}(w_i), since h fixes the entries of t (they are in T \ {z}). The sets of tuples for
  different i are disjoint. So h(v) - v is the sum over i in J of I^i_{z'}(w_i) - I^i_z(w_i). Correct. (The
  text leaves the bijection implicit; see R6.)
- **Use of `lem:twin-rule-cogs`.** For each i in J and r: Q has length m ≥ 2, z is the i-th entry of a tuple
  of Q, Θ = Θ_i, I_y = I^i_y, tau is a twin rule for z over S, (a^{i,r}, b^{i,r}) lies in a duo orbit of
  Θ_i with respect to S u {z}, D_0 contains S u {z} and their entries, z' is in tau(D_0). By linearity of
  I_y, I^i_z(w_i) - I^i_{z'}(w_i) is the sum of the terms alpha_{i,r} cog(I^i_z(a^{i,r}), I^i_{z'}(b^{i,r})).
  So h(v) - v is minus a combination of cogs. Correct.
- **Degenerate cases.** T is not empty (z is in T). S empty: no change. An atom with several positions: the
  sum over J. Correct.

---

## 7. `eg:generic-slice-replacement` and Figure `fig:twin-rule`

- (1) The atom 3 occurs in (1, 3) and (2, 3), at position 2 only. Θ = {(c) | c < 3} is the {3}-orbit of (1).
  w(1) = v(1, 3) = 1 and w(2) = v(2, 3) = -1, so w = (1) - (2). The Aut(Ord/{3})-orbit of (1, 2) is
  {(c, c') | c < c' < 3}. With the repair E2 (c' outside D), c' is a switch of 1 over D with respect to {3}
  (the automorphism fixes 3, which is in D \ {1}), and 1 < c' < 3. So the orbit is a duo orbit by
  `lem:duo-orbit-one-pair`, and w = cog(1, 2). Correct after repair.
- (2) With the decomposition w = cog(1, 2), the D_0 of the proof is {1, 2, 3, 4}. tau(D_0) = (3, 4).
  h(v) = (1, 7/2) - (1, 4) - (2, 7/2) + (2, 4). Correct.
- (3) h(v) - v = (1, 7/2) - (2, 7/2) - (1, 3) + (2, 3). cog((1, 3), (2, 7/2)) =
  (1, 3) - (2, 3) - (1, 7/2) + (2, 7/2). So h(v) - v = -cog((1, 3), (2, 7/2)). Also
  cog((1, 3), (2, 7/2)) = I_3(w) - I_{7/2}(w), as `eq:twin-rule-cog` says, and h(v) - v = I_{7/2}(w) - I_3(w).
  The pair has 1 < 2 < 3 < 7/2, so it lies in the duo orbit of `eg:ramsey-main`. Correct.
- **Last sentence (E3).** I computed all four atoms (the D_0 of the proof is {1, 2, 3, 4} in each case):
  z = 1: w = (3) - (4), tau(D_0) = (1, 2), h(v) - v = -cog((1, 3), (z', 4)).
  z = 2: w = -(3) + (4), tau(D_0) = (2, 3), h(v) - v = cog((2, 3), (z', 4)).
  z = 3: as above.
  z = 4: w = -(1) + (2), tau(D_0) = (4, infinity), h(v) - v = cog((1, 4), (2, z')).
  So the claim holds, except that "the open interval between z and the next atom" does not exist for z = 4.
  Repair in Section 10.
- **Figure.** The content agrees with (2): points 1, 2, 3, 7/2, 4 in this order, the shaded band from 3 to 4,
  the arrow h from 3 to 7/2. The drawing is not to scale (the distance 1 from 3 to 4 is twice as long as the
  distance from 2 to 3); this is harmless, since only the order matters. **R1:** the leader line of the label
  tau(D_0) runs through the denominator of the label 7/2 (visible at 200 dpi on page 87), and it points at the
  point 7/2 rather than at the interval. I compiled the old and a repaired version (Section 10, Repair 6);
  the repaired version has no overlap.

---

## 8. Global checks

### 8.1 Every hypothesis is used

- `lem:twin-rule-exists`: no algebraicity (Step 2, and N2); extreme amenability (Step 4).
- `lem:twin-rule-pairs`: (t1), (t2), (t3).
- `lem:twin-rule-cogs`: m ≥ 2 (Θ has length at least 1, so duo orbits of Θ are defined); z is an entry of a
  tuple of Q (`lem:slice`); (t1) in (b) and (c); (t2) in (a) and (b); (t3) in (b) and (c); (t4) in (b) and
  (c); D_0 contains a, b (in (a) and (c)).
- `lem:generic-slice-replacement`: no algebraicity and extreme amenability (only through
  `lem:twin-rule-exists`); balance of v (for m ≥ 2, through `lem:slice` (3)); the hypothesis
  BLin = Cog for length m - 1 over S u {z}.

### 8.2 (t4) is necessary

Without (t4), `lem:twin-rule-cogs` is false. Example in H, the random ordered 3-uniform hypergraph
(this is the configuration of [E2], Proposition 3.2): S empty, m = 2, i = 2, points p_0 < p_1 < z < y,
a = (p_0), b = (p_1), D_0 = {p_0, p_1, z, y}. The pair ((p_0), (p_1)) lies in a duo orbit of Θ with respect to
{z}, by [E2], Lemma 3.1 (c). Let tau(D) be the set of points x outside D, directly above z
with respect to D, with R(x, c, c') iff R(z, c, c') for c, c' in D \ {z}, and R(x, z, c) iff c = p_1. This tau
has (t1), (t2), (t3), but not (t4) (an automorphism that fixes z can move p_1 to p_0). For z' in tau(D_0),
R(p_1, z, z') holds and R(p_0, z, z') fails. So the map p_0 -> p_1 that fixes z and z' is not an isomorphism,
and ((p_0, z), (p_1, z')) is not exchangeable, so it is not in a duo orbit ([E2], Lemma 3.1 (b)). The program
of Section 9 confirms this negative control in all random configurations.

### 8.3 No conflict with the known counterexamples

The argument of the section, unchanged, proves nothing known to be false.
- (Q, E, <) of `eg:support-fails` (dense classes). Its group Aut(A/{z}) is not extremely amenable, but it
  has the explicit twin rule "y directly above z with respect to D, and in the class of z". I checked (t1) to
  (t4) for it. Take m = 1, S empty, and v = a - c with a, c in different classes. The duo orbits of points
  consist of pairs in one class, so Cog_F(Q) is spanned by the differences x - x' with x E x', and v is not in
  Cog_F(Q). The twin rule gives, for each atom, an h with h(v) - v in Cog_F(Q), as the section claims. So the
  group K of `thm:ramsey-main` moves every atom. But K is not Aut(A) when there are at least three classes or
  the characteristic is not 2: an automorphism that maps the class of a to a third class, or that exchanges the
  two classes, changes the sums of the coefficients over the classes. So the failure is in Step 3, which needs
  least supports; this structure has none (`eg:least-supports` (2)). No conflict with the section.
- A_1 (circular order with a linear order): [E2], Remark 2.8 gives explicit twin types that are invariant
  under Aut(A/{z}), that is, twin rules. Take the odd square v = sq(p, p'; e_1, e_2) and z = e_1. The point z'
  of such a rule is next to e_1 in both orders with respect to the atoms, and
  h(v) - v = -sq(p, p'; e_1, z'), an even square. If the slice p - p' is a combination of cogs over {e_1}, then
  `lem:twin-rule-cogs` makes h(v) - v a combination of cogs. So the section does not contradict the failure of
  the conjecture for A_1; that failure must lie in Step 3 or Step 4 of `thm:ramsey-main`, in agreement with
  `eg:fixed-classes-fails`. (Outside my scope; I only checked that the section does not contradict it.)
- A_4 and [E2], Proposition 1.1: there the twin z' is prescribed, not chosen by a twin rule. The section only
  claims the conclusion for z' in tau(D_0). No conflict.

---

## 9. Computations

Program: `experiments/local-coefficients/examples/checkB_twin_rule.rs` (self-contained, standard library
only). It models finite configurations of G (random ordered graph) and H (random ordered 3-uniform
hypergraph). In both, a pair of tuples of one S-orbit lies in a duo orbit if and only if it is exchangeable
over S ([E2], Lemma 3.1 (b) for H, checked in `03-example-G2-check.md`; the same proof works for G).
Twin rules: for G, the rule of `eg:twin-rule-graph` and its variant; for H, the rule q^+ of [E2], Lemma 3.1 (d)
and its variant "R(y, z, c) for all c". The relation of z' to z is chosen at random between the two variants.

- **Test 1 (`lem:twin-rule-cogs`).** Random S (0 to 2 points), m in {2, 3, 4}, i in {1, ..., m}, a pair (a, b)
  exchangeable over S u {z} (built as in [E2], Lemma 3.1 (b), and checked), up to 4 more points in D_0 (one of
  them sometimes between a_1 and b_1). Then z' in tau(D_0). Checks: (t2) for z'; (I_z(a), I_{z'}(b)) is a pair
  of increasing tuples of one S-orbit and exchangeable over S; formula `eq:twin-rule-cog` as an identity of
  formal sums. Negative control (H): R(z', z, c) is flipped for c = b_1.
- **Test 2 (`lem:generic-slice-replacement`, m = 2, S empty).** Random configurations on 5 to 8 points; v is a
  sum of 1 to 4 random squares of one orbit Q with coefficients in {-3, ..., 3} (every square is balanced);
  z is a random atom, with both positions in about a quarter (H) of the cases. Then z' in tau(D_0), and the
  question is whether h(v) - v lies in the span of the cogs of Q with atoms in D_0 u {z'}, over F_2, F_3 and
  F_1000003 (Gaussian elimination). Negative control (H): R(z', z, c) holds for one random atom c only.

Command and output (in `experiments/local-coefficients`, after
`cargo build --release --example checkB_twin_rule`; running time 2.5 s):

```
$ ./target/release/examples/checkB_twin_rule 20000 7
Test 1 (lem:twin-rule-cogs): (a, b) exchangeable over S u {z}, z' in tau(D_0).
  Graph: configurations 20000 | generator gives a pair of a duo orbit of Theta: 20000 | (t2) holds for z': 20000 | conclusion (pair in a duo orbit of Q): 20000 | formula (eq:twin-rule-cog): 20000
  Hyper: configurations 20000 | generator gives a pair of a duo orbit of Theta: 20000 | (t2) holds for z': 20000 | conclusion (pair in a duo orbit of Q): 20000 | formula (eq:twin-rule-cog): 20000
  Hyper, negative control (rule without (t4)): configurations 20000 | conclusion holds: 0
Test 2 (lem:generic-slice-replacement, m = 2, S empty): is h(v) - v a combination of cogs with atoms in D_0 u {z'}?
  Graph: vectors 2765 (z with two positions: 206)
    F_2: in the span: 1798 of 1798
    F_3: in the span: 2079 of 2079
    F_1000003: in the span: 2765 of 2765
  Hyper: vectors 4976 (z with two positions: 1272)
    F_2: in the span: 3824 of 3824
    F_3: in the span: 3956 of 3956
    F_1000003: in the span: 4976 of 4976
  Hyper, negative control (rule without (t4)):
    F_2: in the span: 3289 of 3824
    F_3: in the span: 3373 of 3956
    F_1000003: in the span: 4133 of 4976
```

The run `checkB_twin_rule 2000 20261204` gives the same pattern (2000 of 2000 in Test 1; 278 and 499 vectors in
Test 2, all in the span; negative control 0 of 2000 and 83 % to 86 % in the span). The count per field is
smaller than the number of vectors when h(v) - v is 0 modulo that prime.

Interpretation. These tests confirm the two lemmas in a binary structure and in a structure with a ternary
relation, and they show that (t4) is needed. They do not test anything beyond the lemmas: in H, the
conclusion of Test 1 follows from the construction of q^+ in a few lines. A failure of the negative control in
Test 2 means only that no decomposition exists inside D_0 u {z'}; by [E2], Proposition 3.4, h(v) - v is still
in Cog_F(Q) in H, with cogs that use one more point. This agrees with [E2], Lemma 1.2.

---

## 10. Repairs (exact LaTeX)

None of the repairs changes a statement or a proof that `thm:ramsey-main` uses. The theorem is not affected.

**Repair 1 (N1; `eg:twin-rule`, line 405).** Replace
"For (t1) and (t2), note that a map between finite subsets of $\mathbb Q$ that preserves $<$ extends to an
automorphism, since $\Ord$ is homogeneous."
by
```latex
  The set $\tau(D)$ contains no element of~$D$. It is not empty,
  since $\mathbb Q$ is dense and has no largest element. For (t1) and
  (t2), note that a map between finite subsets of $\mathbb Q$ that
  preserves $<$ extends to an automorphism, since $\Ord$ is
  homogeneous.
```

**Repair 2 (E1; `eg:twin-rule-graph`, lines 454-456).** Replace
"\Cref{lem:twin-rule-exists} shows that a twin rule always exists if $\Aut(\A/S \cup \{z\})$ is extremely
amenable."
by
```latex
  \Cref{lem:twin-rule-exists} shows that a twin rule always exists if
  $\A$ has no algebraicity and $\Aut(\A/S \cup \{z\})$ is extremely
  amenable.
```

**Repair 3 (N2; `lem:twin-rule-exists`, Step 1, after line 479).** After "The set $\Omega_D$ is finite, by
\cref{lem:finitely-many-orbits} for $k = 1$." insert
```latex
  It is not empty. Indeed, the set
  $\{\pi(z) \mid \pi \in \Aut(\A/S)\}$ is infinite, since $\A$ has no
  algebraicity. So $\A \setminus D$ is not empty.
```

**Repair 4 (E2; `eg:generic-slice-replacement` (1), lines 800-801).** Replace
"choose $c' > 1$ such that no element of $D$ lies between $1$ and $c'$."
by
```latex
    choose $c' \notin D$ with $c' > 1$ such that no element of $D$ lies
    between $1$ and~$c'$.
```
The same change ("choose $b' \notin D$ with $b' > a$ ...") is needed in `eg:duo-orbit`, and for $b_1, b_2$ in
`eg:ramsey-main` (outside my scope).

**Repair 5 (E3; `eg:generic-slice-replacement`, lines 822-826).** Replace the last sentence by
```latex
  In the same way, for every atom $z$ of $v$, the twin rule of
  \cref{eg:twin-rule} for $z$ gives an automorphism that maps $z$ to a
  point $z' > z$, fixes the other atoms, and changes $v$ by a linear
  combination of cogs. No atom of $v$ lies between $z$ and~$z'$.
```

**Repair 6 (R1; `fig:twin-rule`, lines 775-776).** Replace
```latex
    \node at (4,-0.95) {$\tau(D_0)$};
    \draw[thin] (4,-0.75) -- (4,-0.45);
```
by
```latex
    \node at (4.5,-0.95) {$\tau(D_0)$};
    \draw[thin] (4.5,-0.75) -- (4.5,-0.1);
```
I compiled both versions with the fonts and TikZ libraries of the note. In the repaired version the leader
line ends at the shaded band between the labels 7/2 and 4, and it crosses no label.

---

## 11. Readability (concrete better wording)

- **R1** (figure): Repair 6.
- **R2** (`lem:twin-rule-exists`, Step 3, lines 530-538). The name $D_0$ is also used, with another meaning, in
  `lem:twin-rule-cogs` and `lem:generic-slice-replacement`. Replace $D_0$ by $E$ in these lines:
  "Let $\sigma \in \Gamma$ and $E = \sigma^{-1}(D)$. Let $\sigma' \in \Gamma$ agree with $\sigma$ on $E$. ..."
- **R3** (`lem:twin-rule-exists`, Step 2, first sentence). Make the compactness argument explicit:
  ```latex
  Each condition of (t2) and (t3) for fixed sets holds on a closed
  subset of~$Y$, and $Y_0$ is the intersection of these subsets. Since
  $Y$ is compact, it is enough to show that every finite intersection of
  these subsets is not empty.
  ```
- **R4** (`lem:twin-rule-cogs` (b), lines 636-650). The symmetric names read better, and they make
  $\pi''_j(D_2) = D_1$ visible:
  ```latex
  Let $D_1 = D'' \setminus \{a_j\}$ and
  $D_2 = D'' \setminus \{b''_j\}$. Both sets contain $S \cup \{z\}$.
  The automorphism $\pi''_j$ fixes every point of
  $D' \setminus \{a_j\}$ and every $b''_k$ with $k \neq j$, and it maps
  $a_j$ to~$b''_j$. So $\pi''_j(D_2) = D_1$.
  ```
  (The two definitions of $D_1$ agree, since $a_j$ is not an entry of $\tuple{b}''$.)
- **R5** (`lem:twin-rule-cogs` (b), lines 630-633). Give the two short reasons: "It maps $z$ to $z''$, and
  $z'' \neq z$, since $z \in D''$. It fixes the entries of $\tuple{b}''$, since they lie in $D''$ and differ
  from $z \in D'$."
- **R6** (`lem:generic-slice-replacement`, lines 741-750). Replace "Also $w_i(\tuple{t}) = v(\tuple{c})$.
  Hence" by
  ```latex
  By \cref{lem:slice}~(1), the map $\tuple{t} \mapsto I^i_z(\tuple{t})$
  is a bijection from $\Theta_i$ onto the set of the tuples
  $\tuple{c} \in Q$ with $c_i = z$, and $w_i(\tuple{t}) =
  v(I^i_z(\tuple{t}))$. So the sum of the terms
  $v(\tuple{c}) \cdot \tuple{c}$ with $c_i = z$ is $I^i_z(w_i)$, and
  $h$ maps it to $I^i_{z'}(w_i)$. Hence
  ```
- **R7** (`lem:twin-rule-cogs`, proof, line 599). "Condition (t4) says that the twin rule does not depend on
  the names of the points." is vague. Better: "Condition~(t4) says that every automorphism that fixes
  $S \cup \{z\}$ maps the choice $\tau(D)$ to the choice $\tau(\sigma(D))$."
- **R8** (`lem:twin-rule-pairs`, line 560). The first line of the proof is typeset with large gaps (the log
  reports an underfull line, badness 1888, in lines 5108-5120 of `experiment-clean.tex`). A wording that
  avoids it: "We check the condition of \cref{defn:twin-pair}. Some $\pi \in \Aut(\A)$ maps $z$ to $z'$ and
  fixes every point of $D \setminus \{z\}$, by~(t2)."
- Optional: one sentence before `defn:twin-rule` would help the reader: "A twin rule chooses, for every
  finite set $D$, one orbit of copies of $z$ over $D \setminus \{z\}$ outside~$D$. The choice becomes smaller
  when $D$ becomes larger, and it commutes with the automorphisms that fix $S \cup \{z\}$."

---

## 12. Comparison with `proof/03-example-G2.md` ([E2]) and its check

- `defn:twin-rule` is [E2], Definition 2.1 (twin type) with invariance under G_(S u {z}), restricted to the
  sets D that contain S u {z}. The restriction is harmless: Aut(A/S u {z}) preserves this family, and all
  uses need only these sets.
- `lem:twin-rule-exists` is [E2], Lemma 2.2 (b), with X = S u {z}. The draft proves non-emptiness of Y_0
  directly from no algebraicity (one switch of z over D*), while [E2] uses part (a) and a duo orbit of points.
  The draft's route is shorter and needs no earlier lemma. The continuity arguments agree.
- `lem:twin-rule-pairs` is the converse half of [E2], Lemma 2.2 (a).
- `lem:twin-rule-cogs` is [E2], Lemma 2.3 (recognition), with the same proof: [E2]'s E_1 = E \ {b*_j} and
  E_2 = E \ {a_j} are the draft's D_2 and D_1. The check of [E2] (Section 3.3) found Lemma 2.3 correct; my
  check agrees.
- `lem:generic-slice-replacement` is [E2], Theorem 2.4 with its "In particular", in a form that suits
  `lem:support`: it moves z at all its positions at once by one automorphism h, instead of replacing z at one
  position. The new point is that one z' must serve all positions; the draft gets this by putting the cog
  decompositions of all slices into one set D_0. [E2] takes z' in q(S u P u {z}) and moves an auxiliary
  z'' to z'; the draft takes z' in tau(D_0) directly, which is simpler.
- [E2], Lemma 1.2 (necessary condition; repaired in the check) explains why the twin rule is needed: a
  decomposition with the atoms z, z' at position i exists only if every part of the slice on one orbit of
  Aut(A/S u {z, z'}) is balanced. For z' in tau(D_0) this holds: by `lem:twin-rule-cogs`, (I_z(a), I_{z'}(b))
  lies in a duo orbit of Q, and the argument of the repaired Lemma 1.2 (check, Section 2.1) then puts all mixed
  tuples of (a, b) into one orbit of Aut(A/S u {z, z'}). The negative control of Section 9 shows the failure for
  a rule without (t4).

---

## 13. What I did not check

- The statements outside the section (Sections 4.1, 4.2, 4.4 of the draft), except where the section uses
  them; referee A-core checks them.
- The cited results behind extreme amenability (KPT05, BPT13, Eva26): `lem:twin-rule-exists` takes extreme
  amenability as a hypothesis.
- The characterisation of duo orbits by exchangeable pairs in G (used only by the program): I did not write
  out its proof for G; it is the proof of [E2], Lemma 3.1 (b) with binary relations.
- The library code under `experiments/local-coefficients/src/` (the program does not use it).
