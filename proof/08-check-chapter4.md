# 08. Judgement of the four referee checks of the draft Chapter 4 ("Ramsey structures with least supports")

**Status of this file.** Finished. Nobody has checked this judgement.

**Object.** The draft Chapter 4 in
`/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/ch4-clean.tex`
(line numbers below refer to this file). The full note with this chapter is `experiment-clean.tex` in the same
directory; there, Chapter 4 is lines 4549 to 5509, verbatim, and it is on pages 75 to 91 of
`tex-clean/experiment-clean.pdf`.

**Reports judged.** All four reports exist: `proof/08-check-A.md` (A, core), `proof/08-check-B.md` (B, twin rules),
`proof/08-check-C.md` (C, topology and citations), `proof/08-check-D.md` (D, adversary). No referee is missing.

**Method.**
1. I read the whole draft line by line, and I checked every step against the exact statements of Chapters 1 to 3
   in `experiment-clean.tex`: `conv:parameters`, `lem:finitely-many-orbits`, `defn:balanced`, `lem:projections`,
   `defn:switch`, `lem:switch`, `defn:duo-orbit`, `eg:duo-orbit`, `lem:duo-orbit-one-pair`, `lem:cogs`,
   `lem:coefficient-spaces`, `defn:twin-pair`, `defn:slice`, `lem:slice`, `lem:slice-replacement`, `lem:binary`,
   `lem:extension`, `prop:reconstruction`, `lem:degree-one`, `cor:degree-one`, `defn:least-supports`,
   `rmk:supports`, `defn:no-algebraicity`, `defn:ramsey-class`, `eg:ramsey-class`, `rmk:conj-false`,
   `conj:ramsey`, `rmk:four-structures`, `tab:list`. I read the proofs of most of these statements again.
2. For every claimed error, gap or repair of the four reports, I opened the TeX and decided myself (Section 1).
3. I checked the cited statements that the repairs rely on in the source texts: KPT05 (extreme amenability is
   defined in Section 1, line 625 of `dl/kpt/kpt.txt`; Theorem 4.8, line 1109), BPT13 Lemma 13
   (`dl/bpt/bpt.txt`, line 381), BKL14 (Fact 9.2, Theorem 9.3, Corollary 9.5, lines 1305 to 1363 of
   `dl/bkl/bkl.txt`), Eva26 (Proposition 2.5 and the proof of Theorem 2.8, lines 479 to 528 of
   `dl/evans/evans.txt`).
4. I re-ran the four programs of the referees. All outputs agree with the reports (Section 3.3).
5. I rendered page 87 of the PDF at 400 dpi to check the claim on Figure 4.1, and I compiled the figure with the
   repair of B (Section 3.4).
6. I wrote one Rust program, `experiments/local-coefficients/examples/judge_apply_repairs.rs`. It reads the
   repair blocks of Section 4 of this file, checks that every old text occurs exactly once, and applies the
   repairs. I applied all repairs of Section 4 in this way and compiled the repaired note (Section 4.4).

---

## 0. Final verdict

**`thm:ramsey-main` (Theorem 4.18): proved.** **`cor:ramsey-main` (Corollary 4.20): proved.**

- No step of the proofs of `thm:ramsey-main` and `cor:ramsey-main`, and no step of a lemma that they use, needs a
  repair. The four referees agree on this, and my own check agrees.
- The proof uses each of its three hypotheses: the Ramsey property in Steps 2 and 4 (through `thm:kpt`), no
  algebraicity in Step 2 (through Step 2 of the proof of `lem:twin-rule-exists`), and least supports in Step 3
  (through `lem:support`, for tuples of length |S| + |T|, which is not bounded).
- `cor:ramsey-main` proves the conclusion of `conj:ramsey`, for every d and every field, under a stronger
  hypothesis on least supports (all lengths, not only up to length d). The text says this correctly. It does not
  prove `conj:ramsey` itself.
- The chapter has false or overstated sentences at seven places, all in examples and remarks. No proof uses
  them. One more place of the same kind is in `eg:duo-orbit` of Chapter 3. Section 4.1 gives the eight repairs
  (K1 to K8). Section 4.2 gives readability repairs (L1 to L23). All repairs apply mechanically and the
  repaired note compiles (Section 4.4).

**Errors of the text (none affects a statement or a proof):**

| no. | where | error | found by | repair |
|---|---|---|---|---|
| K1 | `eg:twin-rule-graph`, last sentence | omits "no algebraicity"; false as stated | A (E4), B (E1) | K1 |
| K2 | `eg:generic-slice-replacement` (1) | the point c' may be chosen in D; then it is no switch | A (E5), B (E2), D (E1) | K2 |
| K3 | `eg:generic-slice-replacement`, last sentence | "the next atom" does not exist for the atom 4 | A (N3), B (E3), D (E2) | K3 |
| K4 | `eg:ramsey-main` | the points b_1, b_2 may be chosen in D; also (sw3) is not checked | A (E5), D (E1); (sw3): mine | K4 |
| K5 | `rmk:chap-ramsey` | says that the examples show that Steps (3) and (2) fail; they show that the conclusions of the lemmas fail, for a subspace W and a group K that are not those of the proof; "normal form" is not defined | A (E1), D (E3) | K5 |
| K6 | `rmk:ramsey-main` (2) | the same overstatement for Step 4 and A_1 | A (E2), D (E3) | K6 |
| K7 | `rmk:ramsey-main` (3) | says that the note proves least supports up to length 1 for the other structures of `tab:list`; false for several of them | A (E3) | K7 |
| K8 | `eg:duo-orbit` (Chapter 3, not in the draft) | as K2 | A (E5), B, D | K8 |

**Gaps.** None. Two facts that the proofs use are not stated, but each is immediate: the sets Omega_D in the
proof of `lem:twin-rule-exists` are not empty (A is infinite; B N2, C N8), and the topology of `Aut(A/X)` from
`conv:topology` (1) is the subspace topology of `Aut(A)` (C N2). I classify both as nits and give repairs
(L7, L10).

**Verdicts for every numbered statement, example and figure of the draft.**

| no. | label | verdict | note |
|---|---|---|---|
| 4.1 | `rmk:chap-ramsey` | correct after repair | Outline correct. K5: overstated sentences on the two examples; "normal form" undefined. |
| 4.2 | `conv:topology` | correct | Nits: Tychonoff gives compactness only (L13); subspace topology of subgroups not stated (L10). |
| 4.3 | `defn:extremely-amenable` | correct | Standard. Nit: KPT05 defines the notion in Section 1, not Section 4 (L11). |
| 4.4 | `eg:extremely-amenable` | correct | Recomputed: Y closed and not empty, action continuous, no fixed point. Nits: `conv:topology` (1) is stated for subgroups of Aut(A), and Aut(Eq) is not one; non-emptiness of Y unstated (L12). |
| 4.5 | `thm:kpt` (cited) | correct | KPT05 Theorem 4.8 (direction (ii) to (i)) and BPT13 Lemma 13 say what is used. Nits: translation of the age and of the Ramsey property; subspace topology (L10). |
| 4.6 | `lem:fixed-classes` | correct | Re-derived for every field. One unclear phrase in the idea paragraph (L23, new); closedness reason terse (L14). |
| 4.7 | `eg:fixed-classes-fails` | correct | Recomputed completely. Nit: the four points exist because of the age of A_1, not because of homogeneity (L5). |
| — | `eq:support-class` | correct | |
| 4.8 | `lem:support` | correct | Re-derived, with the degenerate cases T empty and S u T empty. |
| 4.9 | `eg:support-fails` | correct | Recomputed. Nit: "the hypotheses" means "all hypotheses except least supports" (L6). |
| 4.10 | `defn:twin-rule` | correct | Consistent; (t1) to (t4) are all used. |
| 4.11 | `eg:twin-rule` | correct | Recomputed. Nit: tau(D) not empty is unstated (L8). |
| 4.12 | `eg:twin-rule-graph` | correct after repair | (t1) to (t4) recomputed. K1: last sentence false as stated. |
| 4.13 | `lem:twin-rule-exists` | correct | Re-derived. Nit: Omega_D not empty is unstated (L7). |
| 4.14 | `lem:twin-rule-pairs` | correct | Re-derived against the characterisation in `defn:twin-pair`. |
| 4.15 | `lem:twin-rule-cogs` (with `eq:twin-rule-cog`) | correct | Re-derived step by step, including pi''_j(D_2) = D_1, the switch at all m positions, part (c) and the signs. |
| 4.16 | `lem:generic-slice-replacement` | correct | Re-derived, including m = 1 and an atom with several positions. |
| Fig. 4.1 | `fig:twin-rule` | correct after repair (typesetting) | Content correct. The leader line runs through the label 7/2 (I saw it at 400 dpi). L9 fixes it (compiled). |
| 4.17 | `eg:generic-slice-replacement` | correct after repair | Computations correct (all four atoms recomputed). K2 and K3. |
| 4.18 | `thm:ramsey-main` | **proved** | Section 2. |
| 4.19 | `eg:ramsey-main` | correct after repair | Computations correct. K4. Item (2) rests on the last sentence of 4.17; it is true, and K3 makes the sentence true. |
| 4.20 | `cor:ramsey-main` | **proved** | Needs only the case S empty of `prop:reconstruction`, which assumes neither no algebraicity nor least supports. |
| 4.21 | `rmk:ramsey-main` | correct after repair | (1) correct, awkward (L4). (2) K6. (3) K7. (4) misleading, "normal form" undefined (L1). |

---

## 1. Decisions on the claims of the referees

For each claim I state my decision and the reason. "Agree" means that I checked the claim myself in the TeX.

### 1.1 Claims of errors and gaps

1. **A E4 = B E1 (`eg:twin-rule-graph`, last sentence, lines 454 to 456). Agree: an error.** The sentence states
   `lem:twin-rule-exists` without its hypothesis of no algebraicity, and the preceding sentence speaks of a general
   structure, so the sentence is a general claim. It is false. Two counterexamples, both checked:
   - B: A = (Q, <, P, L) with P = {p} and L = {x | x < p}. A is homogeneous (a finite partial isomorphism
     preserves P and L, so it extends by p -> p and then on each side of p). Aut(A) is the stabiliser of p in
     Aut(Ord), an open subgroup of an extremely amenable group, so it is extremely amenable. For S empty and z = p,
     (t2) gives a pi that maps z to a point z' outside D; but every automorphism fixes p. So no twin rule exists.
   - A: the structure `paired` (Q x {0, 1}, lexicographic order, "same first coordinate", "second coordinate 0"),
     S = {(q, 0)}, z = (q, 1). It is homogeneous, and Aut(A) acts on the first coordinates as Aut(Q, <); so
     Aut(A/S u {z}) is the stabiliser of q, which is extremely amenable. Every automorphism that fixes (q, 0)
     fixes z, so (t2) fails again.
2. **A E5 = B E2 = D E1 (`eg:generic-slice-replacement` (1), `eg:ramsey-main`, and `eg:duo-orbit` of Chapter 3).
   Agree: an error.** "Choose c' > 1 such that no element of D lies between 1 and c'" allows the next element of
   D above 1, for example c' = 3 when D = {1, 3}. Then the map that fixes D \ {1} and sends 1 to c' is not
   injective, and c' is not a switch (`lem:switch` (2)). The claim "c' is a switch" must hold for every allowed
   choice, so the text is wrong, although the intended choice is clear. The same holds for b_1 and b_2 in
   `eg:ramsey-main` and for b' in `eg:duo-orbit`. **New point (mine):** in `eg:ramsey-main`, "As in
   `eg:duo-orbit`" also skips condition (sw3), which `eg:duo-orbit` (m = 1) does not need; the repair of D spells
   it out, and I adopt it (K4).
3. **A N3 = B E3 = D E2 (`eg:generic-slice-replacement`, last sentence). Agree: an error (minor).** For the atom
   4 there is no next atom; tau(D_0) is the set of all y > 4. I recomputed all four atoms: for z = 1, 2, 3, 4 the
   slice is a cog with atoms in T, D_0 = {1, 2, 3, 4}, and h(v) - v is -cog((1,3),(z',4)), cog((2,3),(z',4)),
   -cog((1,3),(2,z')) and -cog((2,4),(1,z')) respectively. So the conclusion holds for every atom, and
   `eg:ramsey-main` (2), which rests on this sentence, is true. A calls it a nit, B and D an error; it is a false
   sentence, so I call it an error, of the smallest kind.
4. **A E1 and D E3 (`rmk:chap-ramsey`, lines 34 to 36). Agree in substance: an overstatement.** The examples
   show that the conclusions of `lem:fixed-classes` (for U = W and a vector that is not balanced) and of
   `lem:support` (for the stabiliser of a class) fail. Steps (3) and (2) of the proof apply these lemmas to
   U = Cog_F(Q), a balanced vector, and the group K of the proof. In a weak reading ("the tool of the step fails")
   the sentences are true. In the natural reading ("the step of this proof fails for that structure") the
   examples do not show it. D shows that the natural reading is even false in one case: for (Q, E, <) with two
   classes and characteristic 2, the group K of the proof is all of Aut(A) (I recomputed: an automorphism that
   exchanges the two classes changes a - c by a vector with class sums -2 and 2), so, in the numbering of the
   remark, Step (2) holds and Step (3) fails there. A remark should say what the example shows. Repair K5. Also "normal form" (line 36) is not
   defined anywhere in the note (I searched `experiment-clean.tex`: the term occurs only in Chapter 4).
5. **A E2 and D E3 (`rmk:ramsey-main` (2), lines 947 to 949). Agree in substance: an overstatement.** Here the
   weak reading is close to the text: the sentence before says "Step 4 uses that Aut(A/S) is extremely amenable",
   and the example does show that Aut(A_1) is not extremely amenable. But "Step 4 fails" suggests that the
   conclusion of Step 4 is false for A_1, which needs Steps 1 to 3 to work for A_1. D proposes a proof of this
   (Claim 2.1 of D, from Bodirsky's superposition theorem, and least supports of A_1 from A, Lemma 6.2). I did not
   check Claim 2.1, and the note need not depend on it. I adopt the minimal repair K6, which says exactly what the
   example shows. I do not adopt D's strong option: it cites two new claims of the proof files that nobody has
   refereed.
6. **A E3 (`rmk:ramsey-main` (3), lines 950 to 955). Agree: an error.** The sentence says that, for the other
   structures of `tab:list`, the note proves least supports up to length 1. But (a) the note proves that the
   structures of entries `row:ordered-equivalence`, `row:blocks-reversed` and `row:reversed-blocks` do *not* have
   least supports up to length 1 (`eg:least-supports` (2), `rmk:counterexample-general`); (b) many entries of
   `tab:list` have no linear order, so Chapter 4 does not apply to them; (c) for most entries the note proves
   nothing on least supports. Repair K7 (the text of A). I checked that `rmk:four-structures` (4) proves least
   supports up to length 1 for the four structures of `chap:proofs` and only computes longer lengths.
7. **B N1 (`eg:twin-rule`: tau(D) not empty). Agree: a nit.** (t1) needs it; it holds since Q is dense and has
   no largest element. Repair L8.
8. **B N2 = C N8 (`lem:twin-rule-exists`: Omega_D not empty). Agree: a nit.** Step 2 chooses tau in Y with
   prescribed values on finitely many sets, which needs every factor Omega_D to be non-empty. It is non-empty
   since A is infinite (`defn:relational-structure`) and D is finite. I adopt the wording of C (L7); the wording
   of B uses no algebraicity, which is not needed here.
9. **B (Figure 4.1, leader line). Agree.** At 400 dpi the line from the label tau(D_0) runs through the
   denominator 2 of the label 7/2. I compiled the figure with the repair of B and the preamble of the note: the
   line then stands between the labels 7/2 and 4 and crosses no label. Repair L9 (typesetting only).
10. **C N1 to N11, A N1, A N2, A N4, A N5, D N1, D N2 (nits).** I agree that each is a nit and not an error; the
    statements are true and each step is valid. Decisions on each are in Section 1.3.
11. **"A_1 has least supports for all lengths" (A, Lemma 6.2) and "Aut(A_1/X) is extremely amenable for
    non-empty X" (D, Claim 2.1).** These are new claims, not used by the chapter. I did not check them in full.
    A's Lemma 6.2 agrees with Proposition 4.1 of `proof/09-least-supports.md` (an independent proof; its third run
    is not refereed), with D's hand check of Step 1, and with the program of A, which I re-ran. If Lemma 6.2 is
    right, A_1 satisfies all hypotheses of `cor:ramsey-main` except the Ramsey property while the conclusion fails
    for d = 2; so the Ramsey hypothesis cannot be dropped. This is consistent with the proof, which uses the
    Ramsey property in Step 4, where `lem:fixed-classes` fails for A_1.
12. **"No algebraicity can be dropped" (D, Section 4.1, optional).** I checked the argument in outline and find
    no error: under the Ramsey property, a point z algebraic over a finite set X not containing z is fixed by
    Aut(A/X) (an extremely amenable group has a fixed point on the finite orbit of z, and the orbit is one orbit);
    with least supports, the class {z} of equality then has the empty set as least support, so every
    automorphism fixes z; and a point fixed by Aut(A) is never an atom of a non-zero balanced vector. This is not
    needed for the verdict, and I do not propose to change the theorem.
13. **D G1 (state `lem:generic-slice-replacement` with a twin rule as hypothesis).** Correct: the proof uses no
    algebraicity and extreme amenability only to get a twin rule from `lem:twin-rule-exists`. Optional; it changes
    a statement, so I leave it to the author and give no repair text.
14. **B Section 8.2: (t4) is necessary.** Plausible, and the negative control of B's program (which I re-ran)
    agrees. Not needed for the verdict.

### 1.2 Claims that a statement is correct

All four referees find `thm:ramsey-main`, `cor:ramsey-main` and every lemma of the chapter correct. I agree, after
my own re-derivation (Section 2). The referees differ only in depth: A and D re-derived the main proof, B
re-derived the twin-rule lemmas (with an honest note that B saw the proof text once before the derivation), and C
checked the topology and the citations at the sources.

### 1.3 Readability claims and nits: decisions

| claim | decision |
|---|---|
| A R1 (make S explicit in `thm:ramsey-main`; "if m >= 2" in Step 2) | adopted (L3, L3b) |
| A R2 = D R-1 (three steps against four steps) | adopted (L2) |
| A R3 = D R-4 (`rmk:ramsey-main` (1): points of S and atoms; awkward start) | adopted (L4) |
| A R4 (letter Y for the least support) | not adopted: the clash is between different proofs and is harmless |
| A R5 = C N6 (closedness in `lem:fixed-classes`, Step 2) | adopted (L14) |
| A R6 = C N11 (citations for `lem:support`) | adopted (L19), with both citations |
| A R7 (`rmk:ramsey-main` (4), "normal form") | adopted (L1) |
| A N1 = C N9 = D N1 (points of A_1 come from the age) | adopted (L5) |
| A N2 (axiom of choice for g in `lem:fixed-classes`) | not adopted: the note works in ZFC, as everywhere |
| A N4 = C N5 (age and Ramsey property in `thm:kpt`) | adopted in a short form (L10) |
| A N5 = C N4 (Aut(Eq) and `conv:topology` (1); Y not empty) | adopted (L12a, L12b); the continuity explanation of C N4 is not adopted (standard) |
| B R2 (rename D_0 in `lem:twin-rule-exists`) | not adopted: harmless; L18 names the open set instead |
| B R3 (compactness argument explicit) | not adopted: standard |
| B R4 = D R-3 (D_1 = D'' \ {a_j}) | adopted (L16) |
| B R5 (two reasons in `lem:twin-rule-cogs` (b)) | not adopted: each reason is in the sentence before |
| B R6 (bijection of `lem:slice` (1)) | adopted (L17) |
| B R7 (meaning of (t4)) | adopted (L20) |
| B R8 (underfull line in `lem:twin-rule-pairs`) | not adopted: cosmetic, depends on the final layout |
| B, sentence before `defn:twin-rule` | not adopted: "one orbit of copies of z over D \ {z}" is not exact (the orbit is under Aut(A/D)) |
| C N1 (Tychonoff) | adopted (L13) |
| C N2 (subspace topology) | adopted (L10) |
| C N3 (KPT Section 1) | adopted (L11) |
| C N7 ("On it") | adopted (L15, L18) |
| C N10 (BKL notion against the note's notion) | adopted in `eg:ramsey-main` (L21) |
| C N12 (self-contained proof of BPT13 Lemma 13) | not adopted: the citation is correct and checked |
| C R2 (psi_1 -> psi) | not adopted: cosmetic, six occurrences |
| C R3 (direction of KPT Theorem 4.8) | adopted (L10) |
| C R4 (cite Eva26 Theorem 2.8 too) | adopted (L22a, L22b); I checked that the proof of Theorem 2.8 contains the computation of Step 4 |
| C R5 (characters of Lin_F Q) | not adopted: optional |
| D N2 = D R6, D R-5 (`eg:support-fails`) | adopted (L6) |
| D R-2 (identity phi(t(x,y,z)) = [R(x,y,z)]) | not adopted: the present computation is correct; the identity is true (I checked all six orders) |
| new (mine): idea paragraph of `lem:fixed-classes`, "one value on all multiples" | adopted (L23) |

---

## 2. My check of the proof of the main theorem

I re-derived every step. The points where an error could hide, and what I found:

- **`lem:fixed-classes`.** Step 1: f exists (M has a countable basis); psi_1 is well defined and additive with
  psi_1(1) not 0 in both cases (q -> q/2 is needed in characteristic 0, and the text has it); g exists (a basis
  of F over P that contains 1). Step 2: (y1) is closed because T is Hausdorff and its addition is continuous;
  (y2), (y3) are closed because points of T are closed. Step 3: it is a left action; (y3) is preserved because the
  hypothesis is applied to pi^{-1}; continuity holds because pi'^{-1}(u) = pi^{-1}(u) whenever pi' agrees with pi
  on pi^{-1}(D). Step 4: chi(lambda . a) = chi(lambda . a_0) since Q is one orbit, so chi(v) = chi(0) = 0. The
  case m = 0 is trivial. Every hypothesis is used.
- **`lem:support`.** The relation is well defined because K contains the stabiliser Aut(A/S u T) of the tuple c;
  it is an invariant equivalence relation; pi is in K if and only if pi(C) = C (via `rmk:supports` (1)); the least
  support Y lies in S u T (`rmk:supports` (2)) and in h(S u T) (`rmk:supports` (3)); z is not in h(S u T). So Y
  lies in S, and Aut(A/S) fixes C. The tuple c has length |S u T|, so least supports for all lengths are needed.
  T empty and S u T empty are covered.
- **`lem:twin-rule-exists`.** Y_0 is closed (each condition depends on one or two coordinates of a product of
  finite discrete spaces). The finite intersection property holds with z* = pi*(z) outside D*; this is the only
  use of no algebraicity. The action is well defined (conjugation maps Aut(A/sigma^{-1}(D)) onto Aut(A/D)), it is
  an action, it preserves Y_0 (for (t2), sigma^{-1}(c) is not z for c in D \ {z}), and it is continuous. A fixed
  point gives (t4).
- **`lem:twin-rule-pairs`.** (t3) puts z' and z'' into tau(S u {z}); (t1) gives rho in Aut(A/S u {z}) with
  rho(z'') = z'. This is the characterisation in `defn:twin-pair`, which follows from `defn:duo-orbit` and
  `lem:duo-orbit-one-pair` for m = 1.
- **`lem:twin-rule-cogs`.** (a) b-hat is in Q by (t2) for D_0. (b) For every finite D' containing S u a-hat:
  D_1 = (D' \ {a_j}) u b'' equals D'' \ {a_j}; D_2 = D'' \ {b''_j}; both contain S u {z} and lie in D''; pi''_j
  fixes S u {z}; pi''_j(D_2) = D_1 by (sw1) to (sw3) and `lem:switch` (2); (t4) and (t1) give kappa_j in
  Aut(A/D_1); kappa_j pi''_j satisfies (sw1) to (sw3) at the position of a_j and fixes z''; rho satisfies them at
  position i. (c) g(D'') contains D_3 = S u {z} u a u b, D_0 contains D_3, and kappa g maps (a-hat, b-hat'') to
  (a-hat, b-hat). `lem:duo-orbit-one-pair` applies. The formula follows from K' = delta_i^{-1}(K), with
  |K| = |K'| + [i in K].
- **`lem:generic-slice-replacement`.** The one point z' from tau(D_0) serves all positions i in J and all cogs,
  since D_0 contains all entries of all decompositions. Every tuple with a non-zero coefficient contains z at most
  once; by `lem:slice` (1) the part of v with z at position i is I^i_z(w_i), and h maps it to I^i_{z'}(w_i). So
  h(v) - v = sum over i in J of (I^i_{z'}(w_i) - I^i_z(w_i)), and `lem:twin-rule-cogs` writes each term as minus a
  combination of cogs. For m = 1, h(v) - v = -v(z) cog(z, z').
- **`thm:ramsey-main`.** K is a subgroup of Aut(A/S) that contains Aut(A/S u T) (S-equivariance of Cog_F(Q),
  `lem:cogs`). The induction is on m, for all finite parameter sets at once; P(1) needs no induction hypothesis;
  for m >= 2, Step 2 uses P(m - 1) for the finite set S u {z}. Step 2 gives exactly the hypothesis of
  `lem:support` (h is in Aut(A/S), so it fixes S). Step 4: the coefficients of v sum to 0 by `lem:projections` (3)
  with m' = 0, and `lem:fixed-classes` applies with X = S and U = Cog_F(Q).
- **`cor:ramsey-main`.** `prop:reconstruction` needs BLin_F(Q) = Cog_F(Q) only for S empty and F-valued vectors
  (the general E comes from `lem:coefficient-spaces`); its proof (via `lem:balanced-local`, `lem:lifting`)
  assumes neither no algebraicity nor least supports. The conclusion W = W-hat is the conclusion of
  `conj:ramsey` (`conv:local-coefficients` (3)).

Every reference from Chapter 4 to Chapters 1 to 3 matches the exact statement. The dependency graph has no
cycle.

---

## 3. Global checks

### 3.1 Every hypothesis is used

| hypothesis | where | through |
|---|---|---|
| the age is a Ramsey class | Step 2 (twin rule) and Step 4 (fixed point) | `thm:kpt` for X = S u {z} and X = S |
| no algebraicity | Step 2 | `lem:generic-slice-replacement`, `lem:twin-rule-exists` (Step 2: z* outside D*) |
| least supports | Step 3 | `lem:support`, for a tuple of length abs(S) + abs(T) |
| homogeneity, countability, finite language, linear order | throughout | `lem:finitely-many-orbits`, KPT05 Theorem 4.8, `prop:reconstruction` |

### 3.2 The argument proves nothing known to be false

For each known structure with a false conclusion, a hypothesis fails, and the proof stops at a step that uses it:

- A_1 (`rmk:conj-false`): not Ramsey. Step 4 cannot be carried out for S empty: Aut(A_1) is not extremely
  amenable, and the conclusion of `lem:fixed-classes` fails (`eg:fixed-classes-fails`). D's exact computation
  (re-run by me for one case) agrees with the stronger prediction that Steps 1 to 3 work for A_1.
- (Q, E, <) with dense classes (`eg:counterexample`): no least supports up to length 1. Step 3 fails
  (or Step 4, for two classes in characteristic 2; D, Section 2.5, recomputed by me).
- Q x Q with the lexicographic order and "same first coordinate": Ramsey (KPT05, Theorem 6.6 and Corollary 6.8;
  I read both statements, lines 1338 and 1382 of `dl/kpt/kpt.txt`),
  no algebraicity, no least supports up to length 1, and the conclusion fails for d = 1 by `cor:degree-one`. Step 3
  fails. So the hypothesis on least supports cannot be dropped.
- `paired` and (Q, <, P, L): algebraicity, no twin rule. Step 2 fails (for `paired`).

### 3.3 The programs of the referees, re-run

In `experiments/local-coefficients` (all built with `cargo build --release`):

- `checkA_circular_onepoint 3`: output identical to Section 10 of A (property (P) holds in all 18 982
  configurations; the control finds 36 and 384 failures).
- `checkB_twin_rule 20000 7`: output identical to Section 9 of B (20 000 of 20 000 in Test 1 for both structures,
  0 of 20 000 for the negative control; all vectors of Test 2 in the span; negative control 3289 of 3824, 3373 of
  3956, 4133 of 4976).
- `checkC_topology`: output identical to Section 8 of C (all checks passed).
- `checkD_adversary module circular 2 4 300 7`: 300 of 300 with pi(v) - v in Cog, 104 of them with v not in Cog,
  as in Section 6.1 of D. `checkD_adversary module separation 3 5 300 32 reverse`: 602 in Cog, 298 not in Cog, as
  in D.

I re-ran the programs; I did not audit their code. They support the lemmas and examples, but no verdict of this
file rests on them.

### 3.4 Figure 4.1

At 400 dpi (page 87), the leader line of the label tau(D_0) runs through the denominator of the label 7/2. With
repair L9, compiled with the preamble of the note, the line stands at x = 4.5, between the labels 7/2 and 4, ends
just below the shaded band, and crosses no label.

---

## 4. Repairs (exact LaTeX)

Each repair gives the old text, copied exactly from `ch4-clean.tex` (or, for K8, from Chapter 3 of the note), and
the new text. The repairs touch disjoint parts of the file, so they can be applied in any order. The program of
Section 4.4 applied all of them.

### 4.1 Repairs needed for the correctness of the text (none affects a statement or a proof)

#### K1. `eg:twin-rule-graph`, last sentence (lines 454 to 456)

The sentence omits the hypothesis of no algebraicity of `lem:twin-rule-exists`, and it is false without it
(Section 1.1, item 1).

**Old.**
```latex
  explicit choice can be hard to find. \Cref{lem:twin-rule-exists}
  shows that a twin rule always exists if $\Aut(\A/S \cup \{z\})$ is
  extremely amenable.
```

**New.**
```latex
  explicit choice can be hard to find. \Cref{lem:twin-rule-exists}
  shows that a twin rule always exists if $\A$ has no algebraicity and
  $\Aut(\A/S \cup \{z\})$ is extremely amenable.
```

#### K2. `eg:generic-slice-replacement` (1), the choice of c' (lines 800 to 804)

The point c' must be outside D; otherwise it is not a switch, and c' < 3 can fail.

**Old.**
```latex
    with $c < c' < 3$. Let $D \supseteq \{1, 3\}$ be finite, and choose
    $c' > 1$ such that no element of $D$ lies between $1$ and $c'$. As
    in \cref{eg:duo-orbit}, $c'$ is a switch of $1$ over $D$, and
    $c' < 3$. By \cref{lem:duo-orbit-one-pair}, the orbit of $(1, 2)$
```

**New.**
```latex
    with $c < c' < 3$. Let $D \supseteq \{1, 3\}$ be finite, and choose
    $c' \notin D$ with $c' > 1$ such that no element of $D$ lies between
    $1$ and $c'$. Then $c' < 3$, since $3 \in D$. As in
    \cref{eg:duo-orbit}, $c'$ is a switch of $1$ over $D$. By
    \cref{lem:duo-orbit-one-pair}, the orbit of $(1, 2)$
```

#### K3. `eg:generic-slice-replacement`, last sentence (lines 822 to 825)

The atom 4 has no next atom. The new sentence (the text of B) is true for every atom and every choice of D_0, and
it gives what `eg:ramsey-main` (2) uses.

**Old.**
```latex
  In the same way, for every atom $z$ of $v$, the twin rule of
  \cref{eg:twin-rule} for $z$ gives an automorphism that moves $z$
  into the open interval between $z$ and the next atom, fixes the
  other atoms, and changes $v$ by a linear combination of cogs.
```

**New.**
```latex
  In the same way, for every atom $z$ of $v$, the twin rule of
  \cref{eg:twin-rule} for $z$ gives an automorphism that maps $z$ to a
  point $z' > z$, fixes the other atoms, and changes $v$ by a linear
  combination of cogs. No atom of $v$ lies between $z$ and $z'$.
```

#### K4. `eg:ramsey-main`, the choice of b_1 and b_2 (lines 903 to 908)

The points b_1 and b_2 must be outside D. Also, `eg:duo-orbit` treats m = 1 only, so "As in `eg:duo-orbit`"
skips (sw3). The new text (the text of D) checks (sw1) to (sw3).

**Old.**
```latex
  pairs $\bigl((a_1, a_2), (b_1, b_2)\bigr)$ with
  $a_1 < b_1 < a_2 < b_2$. Let $D \supseteq \{1, 3\}$ be finite. Choose
  $b_1 > 1$ and $b_2 > 3$ such that no element of $D$ lies between $1$
  and $b_1$ or between $3$ and $b_2$. As in \cref{eg:duo-orbit},
  $(b_1, b_2)$ is a switch of $(1, 3)$ over $D$, and
  $\bigl((1, 3), (b_1, b_2)\bigr) \in \Delta$. By
```

**New.**
```latex
  pairs $\bigl((a_1, a_2), (b_1, b_2)\bigr)$ with
  $a_1 < b_1 < a_2 < b_2$. Let $D \supseteq \{1, 3\}$ be finite. Choose
  $b_1 \notin D$ and $b_2 \notin D$ with $b_1 > 1$ and $b_2 > 3$ such
  that no element of $D$ lies between $1$ and $b_1$ or between $3$ and
  $b_2$. Then $b_1 < 3$, since $3 \in D$. The map that fixes
  $(D \setminus \{1\}) \cup \{b_2\}$ and sends $1$ to $b_1$ preserves
  $<$. So does the map that fixes $(D \setminus \{3\}) \cup \{b_1\}$
  and sends $3$ to $b_2$. Since $\Ord$ is homogeneous, they extend to
  automorphisms $\pi_1$ and $\pi_2$. So $(b_1, b_2)$ with $\pi_1$ and
  $\pi_2$ is a switch of $(1, 3)$ over $D$, and
  $\bigl((1, 3), (b_1, b_2)\bigr) \in \Delta$. By
```

#### K5. `rmk:chap-ramsey`, the sentences on the examples (lines 34 to 37)

The examples show that the conclusions of the lemmas fail, not that the steps of this proof fail. "Normal form"
is not defined in the note; `rmk:four-structures` (1) names what the proofs of `chap:proofs` use.

**Old.**
```latex
  \Cref{eg:fixed-classes-fails} shows that Step~(3) fails without the
  Ramsey property. \Cref{eg:support-fails} shows that Step~(2) fails
  without least supports. The proof needs no normal form and no
  merging (cf.\ \cref{lem:merging}).
```

**New.**
```latex
  \Cref{eg:fixed-classes-fails} shows that the conclusion of
  \cref{lem:fixed-classes}, which Step~(3) uses, fails for a structure
  whose age is not a Ramsey class. \Cref{eg:support-fails} shows that
  the conclusion of \cref{lem:support}, which Step~(2) uses, fails for
  a structure without least supports. Unlike the proofs of
  \cref{chap:proofs}, the proof needs no explicit one-point extensions
  and no merging (cf.\ \cref{rmk:four-structures}~(1) and
  \cref{lem:merging}).
```

#### K6. `rmk:ramsey-main` (2), last sentence (lines 947 to 949)

The example shows that Aut(A_1) is not extremely amenable and that the conclusion of `lem:fixed-classes` fails
for X empty; it does not show that the conclusion of Step 4 is false for A_1.

**Old.**
```latex
    rule. Step~4 uses that $\Aut(\A/S)$ is extremely amenable. By
    \cref{eg:fixed-classes-fails}, Step~4 fails for the structure
    $\A_1$ of \cref{rmk:conj-false}.
```

**New.**
```latex
    rule. Step~4 uses that $\Aut(\A/S)$ is extremely amenable. For the
    structure $\A_1$ of \cref{rmk:conj-false}, the group $\Aut(\A_1)$
    is not extremely amenable, and the conclusion of
    \cref{lem:fixed-classes} fails for $X = \emptyset$
    (\cref{eg:fixed-classes-fails}).
```

#### K7. `rmk:ramsey-main` (3) (lines 950 to 955)

The claim on the structures of `tab:list` is false (Section 1.1, item 6). The new text is the text of A.

**Old.**
```latex
  \item By \cref{eg:ramsey-main}, \cref{cor:ramsey-main} gives
    \cite[Theorem~8.14]{YBK26} again for $\Ord$. For the other
    structures of \cref{tab:list} and of \cref{chap:proofs}, this note
    proves least supports up to length $1$ only (cf.\
    \cref{rmk:four-structures}). To apply \cref{cor:ramsey-main} to
    one of them, one must prove that it has least supports.
```

**New.**
```latex
  \item By \cref{eg:ramsey-main}, \cref{cor:ramsey-main} gives
    \cite[Theorem~8.14]{YBK26} again for $\Ord$. To apply
    \cref{cor:ramsey-main} to another structure, one must prove that it
    has least supports for tuples of every length. For the four
    structures of \cref{chap:proofs}, this note proves least supports
    up to length $1$ only (\cref{rmk:four-structures}~(4)). Some
    structures of \cref{tab:list} do not have least supports up to
    length $1$ (\cref{eg:least-supports}~(2) and
    \cref{rmk:counterexample-general}).
```

#### K8. `eg:duo-orbit` (Chapter 3, lines 2008 to 2009 of `experiment.tex` and of `experiment-clean.tex`)

The same error as K2, in the text that K2 and K4 refer to. This repair is outside the draft.

**Old (note).**
```latex
  Choose $b' > a$ such that no element of $D$ lies between $a$ and
  $b'$. The map that fixes every element of $D \setminus \{a\}$ and
```

**New (note).**
```latex
  Choose $b' \notin D$ with $b' > a$ such that no element of $D$ lies
  between $a$ and $b'$. The map that fixes every element of
  $D \setminus \{a\}$ and
```

### 4.2 Readability repairs (not needed for correctness)

#### L1. `rmk:ramsey-main` (4) (lines 956 to 959)

"Do not use least supports for long tuples" suggests that the proofs use least supports for short tuples; they
assume no least supports at all. "Normal form" is not defined. All three proofs of `chap:proofs` use
`lem:merging` (lines 3525 to 3533, 3854 to 3870, 4449 to 4452 of `experiment-clean.tex`).

**Old.**
```latex
  \item The proofs of \cref{chap:proofs} do not use the Ramsey
    property and do not use least supports for long tuples. But they
    need a normal form for each structure. The proof of this chapter
    is the same for all structures with the three properties.
```

**New.**
```latex
  \item The proofs of \cref{chap:proofs} assume neither that the age
    is a Ramsey class nor that the structure has least supports. But
    they need explicit one-point extensions for each structure, and
    they use merging (cf.\ \cref{rmk:four-structures}~(1) and
    \cref{lem:merging}). The proof of this chapter is the same for all
    structures with the three properties.
```

#### L2. Proof of `thm:ramsey-main`, first lines (lines 839 to 840)

The proof has four steps, the remark three, and `rmk:ramsey-main` (2) uses the numbers of the proof.

**Old.**
```latex
  The proof is an induction on $m$. It follows the three steps of
  \cref{rmk:chap-ramsey}. The induction hypothesis is the claim for
```

**New.**
```latex
  The proof is an induction on $m$. Step~2 below is Step~(1) of
  \cref{rmk:chap-ramsey}, Steps~1 and~3 are Step~(2), and Step~4 is
  Step~(3). The induction hypothesis is the claim for
```

#### L3. `thm:ramsey-main`, statement (lines 833 to 835)

The induction varies S. Naming S in the statement makes the quantifier visible.

**Old.**
```latex
  $\A$ has least supports (cf.\ \cref{defn:least-supports}). Let
  $m \geq 1$, and let $Q$ be an $S$-orbit of length $m$. Then
  $\BLin_\F(Q) = \Cog_\F(Q)$.
```

**New.**
```latex
  $\A$ has least supports (cf.\ \cref{defn:least-supports}). Let
  $S \subseteq \A$ be a finite set, let $m \geq 1$, and let $Q$ be an
  $S$-orbit of length $m$. Then $\BLin_\F(Q) = \Cog_\F(Q)$.
```

#### L3b. `thm:ramsey-main`, Step 2 (lines 866 to 867)

For m = 1 there is no induction hypothesis.

**Old.**
```latex
  amenable. By \cref{lem:generic-slice-replacement} and the induction
  hypothesis for the set $S \cup \{z\}$, there is an $h \in K$ with
```

**New.**
```latex
  amenable. By \cref{lem:generic-slice-replacement} and, if
  $m \geq 2$, the induction hypothesis for the set $S \cup \{z\}$,
  there is an $h \in K$ with
```

#### L4. `rmk:ramsey-main` (1), first sentences (lines 935 to 940)

The tuple of `lem:support` also contains the points of S. The first two sentences are awkward.

**Old.**
```latex
  \item Every tuple has finite length. So least supports is a
    condition on finite tuples only. But for one number $d$,
    \cref{conj:ramsey} assumes least supports up to length $d$ only.
    The proof of \cref{thm:ramsey-main} applies \cref{lem:support} to
    a tuple whose entries are the atoms of a balanced vector. A
```

**New.**
```latex
  \item The hypothesis that $\A$ has least supports concerns tuples of
    every finite length. For one number $d$, \cref{conj:ramsey}
    assumes least supports only up to length $d$. The proof of
    \cref{thm:ramsey-main} applies \cref{lem:support} to a tuple whose
    entries are the points of $S$ and the atoms of a balanced vector. A
```

#### L5. `eg:fixed-classes-fails`, existence of p, a', b', c' (lines 250 to 251)

Homogeneity does not give the existence of a finite configuration; the age of A_1 does.

**Old.**
```latex
  \mbox{$p \mathrel{L} c' \mathrel{L} b' \mathrel{L} a'$}. Such points
  exist, since $\A_1$ is homogeneous. The triples $(a', b', c')$,
```

**New.**
```latex
  \mbox{$p \mathrel{L} c' \mathrel{L} b' \mathrel{L} a'$}. Such points
  exist, since every finite set with a linear order and a circular
  order is isomorphic to a finite substructure of $\A_1$ (cf.\
  \cref{rmk:conj-false}). The triples $(a', b', c')$,
```

#### L6. `eg:support-fails` (lines 364 to 365)

The first hypothesis of `lem:support` is that A has least supports, which fails here. The group K here is not the
group K of the main proof.

**Old.**
```latex
  element of $K$ moves $b$ and fixes $a$. So $K$ satisfies the
  hypotheses of \cref{lem:support}.
```

**New.**
```latex
  element of $K$ moves $b$ and fixes $a$. So $K$ satisfies all
  hypotheses of \cref{lem:support} except the hypothesis on least
  supports. This group $K$ is not the group $K$ of the proof of
  \cref{thm:ramsey-main}.
```

#### L7. `lem:twin-rule-exists`, Step 1 (lines 478 to 479)

Step 2 needs every Omega_D to be non-empty.

**Old.**
```latex
  $\A \setminus D$. The set $\Omega_D$ is finite, by
  \cref{lem:finitely-many-orbits} for $k = 1$. Let $Y$ be the product
```

**New.**
```latex
  $\A \setminus D$. The set $\Omega_D$ is finite, by
  \cref{lem:finitely-many-orbits} for $k = 1$. It is not empty, since
  $\A$ is infinite and $D$ is finite. Let $Y$ be the product
```

#### L8. `eg:twin-rule`, tau(D) not empty (lines 404 to 405)

Condition (t1) needs tau(D) to be non-empty.

**Old.**
```latex
  (cf.\ \cref{fig:twin-rule}). Then $\tau$ is a twin rule for $z$ over
  $\emptyset$. For (t1) and (t2), note that a map between finite
```

**New.**
```latex
  (cf.\ \cref{fig:twin-rule}). Then $\tau$ is a twin rule for $z$ over
  $\emptyset$. The set $\tau(D)$ contains no element of $D$. It is not
  empty, since $\mathbb Q$ is dense and has no largest element. For
  (t1) and (t2), note that a map between finite
```

#### L9. `fig:twin-rule`, the leader line (lines 775 to 776)

The line crosses the label 7/2. The new lines are those of B (compiled; Section 3.4).

**Old.**
```latex
    \node at (4,-0.95) {$\tau(D_0)$};
    \draw[thin] (4,-0.75) -- (4,-0.45);
```

**New.**
```latex
    \node at (4.5,-0.95) {$\tau(D_0)$};
    \draw[thin] (4.5,-0.75) -- (4.5,-0.1);
```

#### L10. Proof of `thm:kpt` (lines 113 to 121)

The age of the note is a set of substructures, not closed under isomorphism; the two Ramsey properties are
equivalent, not equal; the proof uses one direction of KPT05 Theorem 4.8; and BPT13 Lemma 13 needs the subspace
topology (C N2, N5, R3; A N4).

**Old.**
```latex
  So the age of $\A$ is a Fra\"iss\'e order class in the sense of
  \cite{KPT05}, and $\A$ is its Fra\"iss\'e limit. The Ramsey property
  of \cite[Section~3]{KPT05} for this class is the property of
  \cref{defn:ramsey-class}. By \cite[Theorem~4.8]{KPT05}, the group
  $\Aut(\A)$ is extremely amenable. Let $X \subseteq \A$ be a finite
  set. The subgroup $\Aut(\A/X)$ is an open subset of $\Aut(\A)$: in
  \cref{conv:topology}~(1), take $D = X$. By
```

**New.**
```latex
  So the class of all finite structures that are isomorphic to
  $\A|_B$ for a non-empty finite set $B \subseteq \A$ is a
  Fra\"iss\'e order class in the sense of \cite{KPT05}, and $\A$ is its
  Fra\"iss\'e limit. This class has the Ramsey property of
  \cite[Section~3]{KPT05} if and only if the age of $\A$ is a Ramsey
  class. Indeed, the substructures of $\A|_C$ that are isomorphic to
  $\A|_B$ are the structures $\A|_{B'}$ for the copies $B'$ of $\A|_B$
  in $\A|_C$. Also, the cases of \cref{defn:ramsey-class} with $k = 1$,
  with $B = \emptyset$, or with no copy of $\A|_B$ in $\A|_D$ hold with
  $C = D$. By the implication from~(ii) to~(i) of
  \cite[Theorem~4.8]{KPT05}, the group $\Aut(\A)$ is extremely
  amenable. Let $X \subseteq \A$ be a finite set. The subgroup
  $\Aut(\A/X)$ is an open subset of $\Aut(\A)$: in
  \cref{conv:topology}~(1), take $D = X$. The open sets of
  $\Aut(\A/X)$ in \cref{conv:topology}~(1) are the intersections of
  $\Aut(\A/X)$ with the open sets of $\Aut(\A)$. By
```

#### L11. `defn:extremely-amenable`, citation (lines 66 to 67)

KPT05 defines extreme amenability in Section 1 (line 625 of `dl/kpt/kpt.txt`).

**Old.**
```latex
\begin{defn}[{\cite[Section~1.3]{Eva26}}; cf.\
  {\cite[Section~4]{KPT05}}]\label{defn:extremely-amenable}
```

**New.**
```latex
\begin{defn}[{\cite[Section~1.3]{Eva26}}; cf.\
  {\cite[Section~1]{KPT05}}]\label{defn:extremely-amenable}
```

#### L12a. `eg:extremely-amenable`, the topology (lines 84 to 85)

`conv:topology` (1) is stated for subgroups of Aut(A), and Aut(Eq) is not one.

**Old.**
```latex
  $\Gamma$ of all permutations of $\mathbb N$, i.e., the group
  $\Aut(\Eq)$, with the open sets of \cref{conv:topology}~(1), is not
```

**New.**
```latex
  $\Gamma$ of all permutations of $\mathbb N$, i.e., the group
  $\Aut(\Eq)$, with the open sets defined as in
  \cref{conv:topology}~(1), is not
```

#### L12b. `eg:extremely-amenable`, Y not empty (lines 91 to 92)

**Old.**
```latex
  linear order speaks about at most three elements. So $Y$ is a
  non-empty compact Hausdorff space. For $\pi \in \Gamma$ and
```

**New.**
```latex
  linear order speaks about at most three elements. The usual order of
  $\mathbb N$ is in $Y$. So $Y$ is a non-empty compact Hausdorff space.
  For $\pi \in \Gamma$ and
```

#### L13. `conv:topology` (3) (lines 60 to 61)

The theorem of Tychonoff gives compactness; the Hausdorff property is elementary.

**Old.**
```latex
    product of compact Hausdorff spaces is a compact Hausdorff space,
    by the theorem of Tychonoff. A finite set has the discrete
```

**New.**
```latex
    product of compact Hausdorff spaces is compact, by the theorem of
    Tychonoff, and it is Hausdorff. A finite set has the discrete
```

#### L14. `lem:fixed-classes`, Step 2 (lines 179 to 181)

Closedness of (y1) needs the continuity of the addition and the Hausdorff property of T.

**Old.**
```latex
  continuous. So each of the conditions in (y1), (y2) and (y3) holds
  on a closed subset of $\mathbb T^M$. Hence $Y$ is closed, and $Y$ is
```

**New.**
```latex
  continuous. The addition of $\mathbb T$ is continuous, and
  $\mathbb T$ is Hausdorff. So each of the conditions in (y1), (y2) and
  (y3) holds on a closed subset of $\mathbb T^M$. Hence $Y$ is closed,
  and $Y$ is
```

#### L15. `lem:fixed-classes`, Step 3, "On it" (lines 204 to 206)

**Old.**
```latex
  $\pi'^{-1}(u) = \pi^{-1}(u)$. The set of these $\pi'$ is an open set
  that contains $\pi$. On it, the map is
  $(\pi', \chi) \mapsto \chi(\pi^{-1}(u))$, which is continuous.
```

**New.**
```latex
  $\pi'^{-1}(u) = \pi^{-1}(u)$. The set $\mathcal N$ of these $\pi'$ is
  open, and it contains $\pi$. On the open set
  $\mathcal N \times \mathbb T^M$, the map is
  $(\pi', \chi) \mapsto \chi(\pi^{-1}(u))$, which is continuous.
```

#### L16. `lem:twin-rule-cogs` (b), symmetric names (lines 634 to 648)

With D_1 = D'' \ {a_j} (the same set as in the draft, since a_j is not an entry of b''), the equation
pi''_j(D_2) = D_1 is visible.

**Old.**
```latex
  \item Consider a position of $\hat a$ with an entry $a_j$ of
    $\tuple{a}$. Let
    \[
      D_1 = (D' \setminus \{a_j\}) \cup \tuple{b}''
      \quad\text{and}\quad
      D_2 = D'' \setminus \{b''_j\}.
    \]
    Both sets are finite, contain $S \cup \{z\}$, and are subsets of
    $D''$. By (t3), $z'' \in \tau(D_1)$ and $z'' \in \tau(D_2)$. By
    (sw1), $\pi''_j$ fixes every point of $D' \setminus \{a_j\}$. This
    set contains $S \cup \{z\}$. So
    $\pi''_j \in \Aut(\A/S \cup \{z\})$. The set $D_2$ is the union of
    $D' \setminus \{a_j\}$, of $\{a_j\}$ and of the set of the points
    $b''_k$ with $k \neq j$. By (sw1), (sw2) and (sw3),
    $\pi''_j(D_2) = D_1$. By (t4),
```

**New.**
```latex
  \item Consider a position of $\hat a$ with an entry $a_j$ of
    $\tuple{a}$. Let
    \[
      D_1 = D'' \setminus \{a_j\}
      \quad\text{and}\quad
      D_2 = D'' \setminus \{b''_j\}.
    \]
    Both sets contain $S \cup \{z\}$, since $a_j$ and $b''_j$ are not in
    $S \cup \{z\}$. By (t3), $z'' \in \tau(D_1)$ and
    $z'' \in \tau(D_2)$. By (sw1), $\pi''_j$ fixes every point of
    $D' \setminus \{a_j\}$. This set contains $S \cup \{z\}$. So
    $\pi''_j \in \Aut(\A/S \cup \{z\})$. The automorphism $\pi''_j$
    maps $a_j$ to $b''_j$, by (sw2), and it fixes every $b''_k$ with
    $k \neq j$, by (sw3). So $\pi''_j(D_2) = D_1$. By (t4),
```

#### L17. `lem:generic-slice-replacement`, the computation of h(v) - v (lines 746 to 749)

The bijection of `lem:slice` (1) is the reason for the formula; the text leaves it implicit.

**Old.**
```latex
  $\tuple{c} = I^i_z(\tuple{t})$ for the tuple
  $\tuple{t} = \tuple{c} \circ \delta_i$, and
  $h(\tuple{c}) = I^i_{z'}(\tuple{t})$. Also
  $w_i(\tuple{t}) = v(\tuple{c})$. Hence
```

**New.**
```latex
  $\tuple{c} = I^i_z(\tuple{t})$ for the tuple
  $\tuple{t} = \tuple{c} \circ \delta_i$, and
  $h(\tuple{c}) = I^i_{z'}(\tuple{t})$. By \cref{lem:slice}~(1), the
  map $I^i_z$ is a bijection from $\Theta_i$ to the set of all tuples
  of $Q$ with $z$ at position $i$, and $w_i(\tuple{t}) = v(\tuple{c})$.
  So the sum of all terms $v(\tuple{c}) \cdot \tuple{c}$ with $c_i = z$
  is $I^i_z(w_i)$, and $h$ maps this sum to $I^i_{z'}(w_i)$. Hence
```

#### L18. `lem:twin-rule-exists`, Step 3, the end of the continuity argument (lines 537 to 539)

**Old.**
```latex
  $\tau' \in Y$. The set of these $\sigma'$ is an open set that
  contains $\sigma$, and the map $\tau' \mapsto \tau'(D_0)$ is
  continuous.
```

**New.**
```latex
  $\tau' \in Y$. The set $\mathcal N$ of these $\sigma'$ is open, and
  it contains $\sigma$. On the open set $\mathcal N \times Y$, the map
  is $(\sigma', \tau') \mapsto \sigma(\tau'(D_0))$. It is continuous,
  since the map $\tau' \mapsto \tau'(D_0)$ is continuous and
  $\Omega_{D_0}$ is discrete.
```

#### L19. `lem:support`, citations (line 283)

Step 1 is the construction of Eva26, Section 1.3; the lemma is a case of the intersection property of BKL14,
Fact 9.2 (applied to C = S u T and D = h(S u T)).

**Old.**
```latex
\begin{lem}\label{lem:support}
```

**New.**
```latex
\begin{lem}[cf.\ {\cite[Section~1.3]{Eva26}} and
  {\cite[Fact~9.2]{BKL14}}]\label{lem:support}
```

#### L20. Idea of the proof of `lem:twin-rule-cogs` (lines 598 to 601)

"Does not depend on the names of the points" is vague.

**Old.**
```latex
  duo orbit $\Delta$, and it may move $z''$. Condition~(t4) says that
  the twin rule does not depend on the names of the points. With~(t1),
  this allows us to correct the automorphism such that it fixes
  $z''$.
```

**New.**
```latex
  duo orbit $\Delta$, and it may move $z''$. Condition~(t4) says that
  every automorphism $\sigma$ that fixes $S \cup \{z\}$ maps the choice
  $\tau(D)$ to the choice $\tau(\sigma(D))$. With~(t1), this allows us
  to correct the automorphism such that it fixes $z''$.
```

#### L21. `eg:ramsey-main`, the notion of least supports of BKL14 (lines 889 to 890)

The note never says why the notion of BKL14 gives the notion of `defn:least-supports` (C N10). I checked the
sentence against BKL14, Definitions 4.3 and 4.11.

**Old.**
```latex
  (\cref{eg:no-algebraicity}), and $\Ord$ has least supports
  \cite[Corollary~9.5]{BKL14}.
```

**New.**
```latex
  (\cref{eg:no-algebraicity}), and $\Ord$ has least supports
  \cite[Corollary~9.5]{BKL14}. Indeed, the classes of an invariant
  equivalence relation on an orbit form a nominal set in the sense of
  \cite[Definition~4.3]{BKL14}, and a finite set supports a class in
  the sense of \cite{BKL14} if and only if it supports the class in the
  sense of \cref{defn:least-supports}.
```

#### L22a. `lem:fixed-classes`, citation (line 124)

Step 4 is the computation in the proof of Eva26, Theorem 2.8 (an invariant character is constant on orbits);
I checked it in `dl/evans/evans.txt`, lines 508 to 528.

**Old.**
```latex
\begin{lem}[cf.\ {\cite[Proposition~2.5]{Eva26}}]\label{lem:fixed-classes}
```

**New.**
```latex
\begin{lem}[cf.\ {\cite[Proposition~2.5 and Theorem~2.8]{Eva26}}]\label{lem:fixed-classes}
```

#### L22b. `rmk:chap-ramsey`, citation (lines 39 to 40)

**Old.**
```latex
  of this note. Step~(3) follows the proof of
  \cite[Proposition~2.5]{Eva26}.
```

**New.**
```latex
  of this note. Step~(3) follows the proofs of
  \cite[Proposition~2.5 and Theorem~2.8]{Eva26}.
```

#### L23. Idea of the proof of `lem:fixed-classes` (lines 141 to 143) — new, not raised by the referees

"One value on all multiples" can be read as one value for all lambda, which is false (chi(0 . a) = 0). The value
is constant in the tuple, for each lambda.

**Old.**
```latex
  compact space, and $\Aut(\A/X)$ acts on it. A fixed point $\chi$ has
  one value on all multiples $\lambda \cdot \tuple{a}$ with
  $\tuple{a} \in Q$. Then $\chi(v) = 0$, since the coefficients of $v$
```

**New.**
```latex
  compact space, and $\Aut(\A/X)$ acts on it. For every
  $\lambda \in \F$, a fixed point $\chi$ has one value on all vectors
  $\lambda \cdot \tuple{a}$ with $\tuple{a} \in Q$. Then
  $\chi(v) = 0$, since the coefficients of $v$
```

### 4.3 Suggestions that I do not turn into repairs

- A O1 (add to `rmk:ramsey-main` (2) that A_1 has least supports for all lengths, so that the Ramsey hypothesis is
  necessary). This is a good addition, but it needs a lemma in the note (A, Lemma 6.2, or
  `proof/09-least-supports.md`, Proposition 4.1). Neither proof is refereed yet. Add it after a check.
- D, strong option R4 (Steps 1 to 3 work for A_1). It rests on D, Claim 2.1, which nobody has checked.
- D G1 (state `lem:generic-slice-replacement` with a twin rule as hypothesis). Correct and useful, but it changes a
  statement; the author decides.
- `proof/09-least-supports.md`, Section 0.6, says that report 09 proves least supports for all lengths for many
  entries of `tab:list`. If that report is accepted, K7 can be strengthened. I did not check report 09.

### 4.4 Mechanical check of the repairs

Command (in `experiments/local-coefficients`, after `cargo build --release --example judge_apply_repairs`):

    ./target/release/examples/judge_apply_repairs \
      ../../proof/08-check-chapter4.md \
      SCRATCH/ch4-clean.tex SCRATCH/judge/ch4-repaired.tex \
      SCRATCH/experiment-clean.tex SCRATCH/judge/note-k8.tex

where SCRATCH is the scratchpad directory of the task.

Result:

- The program found every old text exactly once and applied all 34 repair pairs (K1 to K8 and L1 to L23, with
  L3b, L12a, L12b, L22a, L22b): "repairs applied: 34, failures: 0".
- I put the repaired chapter into the repaired note (in place of lines 4550 to 5510 of `note-k8.tex`) and ran
  `pdflatex` three times. There is no error and no undefined or multiply defined reference. The repaired note
  has 94 pages (the draft has 92).
- Chapter 4 has no overfull line before or after the repairs. The only underfull line of Chapter 4 is the one in
  the proof of `lem:twin-rule-pairs` that B noted (badness 1888); it is unchanged. So the repairs add no bad line
  breaks.
- I looked at the repaired Figure 4.1 and at the repaired `eg:ramsey-main` in the PDF; they are set correctly.

---

## 5. What nobody checked

- **Cited results.** The proofs of KPT05 Theorem 4.8 and of BPT13 Lemma 13. C read both statements at the source
  and checked the standard proof of the second; C notes that the continuity step of BPT uses sequences, which is
  harmless. Nobody re-proved KPT05 Theorem 4.8.
- **Chapters 1 to 3.** In this round, the referees and I checked that every statement of Chapters 1 to 3 that
  Chapter 4 uses says what Chapter 4 needs. I re-read the proofs of `lem:switch`, `lem:duo-orbit-one-pair`,
  `lem:cogs`, `lem:projections`, `lem:slice`, `lem:finitely-many-orbits`, `lem:coefficient-spaces`,
  `lem:balanced-local` and `prop:reconstruction`. I did not re-read the proofs of `lem:extraction`,
  `lem:local-closure` and `thm:homogeneous-oligomorphic`, on which `prop:reconstruction` and
  `lem:finitely-many-orbits` rest. They belong to Chapter 3, which this round did not re-check, and I found no
  earlier report in `proof/` that checks `lem:extraction`.
- **New claims of the referees, not needed for the verdict:** A, Lemma 6.2 (A_1 has least supports for all
  lengths; checked only in Step 1, by D, and by a program); D, Claim 2.1 (Aut(A_1/X) is extremely amenable for
  non-empty X; nobody checked it, and it rests on Bodirsky's superposition theorem, of which only the statement was
  read); D, Section 4.1 (no algebraicity can be dropped; I checked it in outline only); B, Section 8.2 ((t4) is
  necessary; supported by B's program only); the claims of `rmk:conj-ramsey` (1) that A_2, A_3, A_4 are not
  Ramsey structures.
- **The programs.** I re-ran the four programs of the referees and got their outputs, but nobody audited their
  code. The program `judge_apply_repairs` only checks that the repairs apply and compile; it does not check their
  mathematics.
- **The rest of the note.** Only Chapter 4, and the text of Chapters 1 to 3 that it uses, was checked.
