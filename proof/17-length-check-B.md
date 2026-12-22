# Report B: check of `sec:length` (Section 4.5) of `ramsey-least-supports.tex`

> Status: FINAL. Date: 2026-12-22. One of three independent reports on the length formula 2^d:
> [A](17-length-check-A.md) (`experiment.tex` and `ramsey-cogs.tex`), [B](17-length-check-B.md) (`ramsey-least-supports.tex`),
> [C](17-length-check-C.md) (own derivation and computation).
> The report and its line numbers refer to commit b9d1c12. The defects were repaired after the report.
> No referee has read the repaired text again. The reports take `thm:ramsey-main` as given.

State checked: branch `ramsey-cogs-note`, commit b9d1c12. Line numbers are those of this commit.
Result: no mathematical error. The three proofs and the example are correct. One general-algebra citation is stated too loosely (D1).
One older remark (`rmk:intro-origin`) now contains false sentences (D2). The other points are imprecisions or wording.

## (a) Verdicts

| Item | Verdict | Reason |
|---|---|---|
| `rmk:sec-length` | correct after repair | D3: the second lemma alone does not show that Cog_F(Q) is the smallest non-zero equivariant subspace. D4: notation. |
| `lem:length-duo-orbits` | correct | See V1. |
| `lem:length-minimality` | correct | See V2. Optional last sentence: D7. |
| `defn:length` | correct | l = 0 is allowed, so length({0}) = 0; the set of possible l is never empty. d is not introduced (D8). |
| `cor:length` (1) | correct after repair (citation only) | Chain, Step 1 and Step 2 are correct (V3). D1: the sentence on Jordan and Hoelder needs the refinement theorem and the module structure. |
| `cor:length` (2) | correct | t is finite and >= 1; the sum is direct and equivariant; additivity holds for finite length. Reason not given (D1, second part). |
| `eg:length` | correct | All four table rows recomputed (V4). D6: the hypotheses for Ord are not cited; "the last space" is ambiguous. |
| `rmk:length` | correct | Corollary 4.23 confirmed by compiling a copy of the note. Incomplete on the two lemmas (D5). |
| `rmk:intro-origin` | wrong in places (not mathematics) | D2. |
| `rmk:duo-orbits-exist` | true, now misleading | D5. |
| `rmk:chap-scope`, `rmk:intro-organisation` | correct | Five topics, five sections; no other chapter depends on Chapter 4. Wording: D9. |
| `conv:scope` | true, now incomplete | D4. |

### What was verified

V1, `lem:length-duo-orbits`. z = c_1 is not in S, since Q is a subset of binom(A \ S, m). `thm:kpt` is used for the finite set X = S u {z}.
`lem:twin-rule-exists` needs no algebraicity (assumed), z not in S, and Aut(A/S u {z}) extremely amenable: all hold.
m = 1: tau(S u {z}) is not empty by (t1); `lem:twin-rule-pairs` applies with D = S u {z}; Q is the S-orbit of z, so `defn:twin-pair` gives a duo orbit of Q itself.
m >= 2: Theta does not depend on the vector v of `defn:slice`; the hypothesis "z = a_i for some a in Q" of `lem:slice` holds for i = 1; Theta is an (S u {z})-orbit of length m - 1 >= 1.
The induction hypothesis is used for S u {z}, and the induction is over all finite S at once, so it is well founded. Its duo orbit is one with respect to S u {z}, as `lem:twin-rule-cogs` requires; D_0 and z' in tau(D_0) exist.

V2, `lem:length-minimality`. S is empty. u and a exist since U is not {0}. D is finite and contains a, so `defn:duo-orbit` (1) applies to (a, b') in Delta.
`lem:extraction` (1) applies with Q' = Q and a one-element I: D contains a and all atoms of u. The sum there is cog(a, b) by `defn:duo-orbit` (2). u(a) is invertible in every field.
If Q has no duo orbit, then Cog_F(Q) = {0} and the claim is trivial; the proof covers this case since it starts from an arbitrary Delta.

V3, `cor:length` (1). d = 0 is treated separately. For d >= 1: iota_J is unique; Q_J is an orbit of length |J|; V_i is an intersection of kernels of equivariant linear maps; J_n is the full set because it is the only set with d elements; iota_{J_n} is the identity.
Step 1: `lem:length-duo-orbits` is used for S empty and m = d >= 1. If J were a subset of J_r, then |J_r| <= |J| would give J = J_r; so j exists. Pairing and signs are correct. Only K = {} contributes to the coefficient of a o iota_J, so it is 1, in every characteristic. For i = 1, J = {} and u = a: correct.
Step 2: U_J is the image of U under an equivariant linear map. (i) covers exactly i = 1. (ii): iota_J o delta_j has image J minus one element, which has smaller size, so it stands before J; `lem:projections` (1) is used with m'' = k - 1, m' = k, m = d; `thm:ramsey-main` with S empty and m = k >= 1; `lem:length-minimality` for Q_J, k >= 1, U_J not {0}. The subtraction argument is correct. The cases i = n and d = 1 are correct.
A small script confirmed u_{J_r} = 0 for r < i and the coefficient 1 for d = 1, ..., 5.

V4, `eg:length`. a = (1,3), b = (2,4) is in a duo orbit by `eg:twin-rule-cogs` (2). The projections u_J of the four rows are 1, (1) - (2), (3) - (4) and the cog: all not 0. The conditions of the earlier rows hold. v_{1} = 0 implies v_{} = 0 by `lem:projections` (1), so rows 3 and 4 describe V_3 and V_4 correctly. V_4 = BLin, since iota_{1} = delta_2 and iota_{2} = delta_1. The last vector is the cog of `eg:cogs` (2).

References. Read in the PDFs of the repository: [YBK26, Theorem 8.10] (minimality), [YBK26, Corollary 8.16] (length exactly 2^d for an ordered orbit), [Pon26, Theorem 1.1] (the same for increasing S-orbits). "cf." is right in all three places.

### Dependencies (no circularity)

- `lem:length-duo-orbits`: `thm:kpt`, `lem:twin-rule-exists`, `lem:twin-rule-pairs`, `defn:twin-pair`, `defn:slice`, `lem:slice` (1), `lem:twin-rule-cogs`.
- `lem:length-minimality`: `defn:duo-orbit`, `lem:extraction` (1), `lem:cogs` (3).
- `cor:length`: `defn:balanced`, `lem:projections` (1), (2), `lem:cogs` (1), `thm:ramsey-main`, `thm:homogeneous-oligomorphic`, the two lemmas, and general algebra.
- `eg:length`: `cor:length`, `eg:twin-rule-cogs` (2), `eg:intro-smallest`.
- Outside the section, only `rmk:intro-organisation` and `rmk:chap-scope` cite it.

## (b) Defects

**D1. Proof of `cor:length`, "Conclusion" and part (2) (lines 5574-5587). Imprecision.**
The theorem of Jordan and Hoelder compares two composition series. The text needs that an arbitrary chain has at most n strict steps. This needs the refinement theorem of Schreier (or the usual corollary). The text also does not say in which category it works. Infinite dimension, the infinite group and the field cause no problem, since equivariant subspaces are submodules over the group ring. In (2), the equivariance of the sum is not mentioned.
Replacement:

    \emph{Conclusion.} The equivariant subspaces of $\Lin_\F O$ are its
    submodules over the group ring of $\Aut(\A)$ over $\F$. By Steps~1
    and~2, the chain is a composition series with $n$ steps. By the
    theorem of Schreier, this chain and any other chain from $\{0\}$ to
    $\Lin_\F O$ have refinements with the same number of strict steps. By
    Step~2, a refinement of our chain has $n$ strict steps. So no chain
    has more than $n$ strict steps, and $\length(\Lin_\F O) = n = 2^d$.

    (2) By \cref{thm:homogeneous-oligomorphic}, the number $t$ is finite.
    The space $\Lin_\F \binom{\A}{d}$ is the direct sum of the $t$
    equivariant subspaces $\Lin_\F O$. Each of them has finite length
    by~(1). So the length of the sum is the sum of the lengths.

An elementary proof is possible without either theorem: Step 2 shows that, for an equivariant U in V_i, the image U_{J_i} is {0} or (V_i)_{J_i}. For W in W', if the same indices i have (W n V_i)_{J_i} not {0}, then W = W' (subtract, by descending induction on i). So each strict step adds an index, and there are n indices.

**D2. `rmk:intro-origin` (lines 251-286). Error (false statements about sources and checks, not mathematics).**
- "Sections 4.1 to 4.4 of the note are `chap:proof` here": false now. Definition 4.22 to Remark 4.25 of the note stand at the end of its Section 4.4, and they are `sec:length` here.
- "for Chapter 4 of the note without its Section 4.5": the reports 08-check also do not cover 4.22 to 4.25, which are newer than the reports.
- "they do not cover `sec:solvability`": they do not cover `sec:length` either.
- "Five statements with a proof are not statements of the note": `lem:length-duo-orbits` is a sixth one. It is a special case of Lemma 3.16 of the note with another proof.
- "Two referees then checked the whole document": they did not check `sec:length`. `rmk:length` says this, 90 pages later, and so contradicts this sentence.
Replacements: "... Chapter~4 of the note without its Section~4.5 and without its items~4.22 to~4.25. Sections~4.1 to~4.4 of the note are \cref{chap:proof} here, except \cref{sec:slices}, which comes from Section~3.3 of the note, and \cref{sec:length}, which comes from the end of Section~4.4." / "... and they do not cover \cref{sec:solvability,sec:length}. Six statements with a proof are not statements of the note." / after the sentence on `cor:reducts`: "\Cref{lem:length-duo-orbits} is a special case of Lemma~3.16 of the note, with another proof." / "Two referees then checked the whole document without \cref{sec:length}, which is newer."
(The comment at lines 11-13 of the file has the same problem.)

**D3. `rmk:sec-length` (lines 5427-5430). Imprecision.**
`lem:length-minimality` states only Cog_F(Q) subset of U. It does not state Cog_F(Q) != {0}, and without a duo orbit Cog_F(Q) = {0}. So "smallest that is not {0}" needs both lemmas. The remark also does not name the main ingredient, `thm:ramsey-main`, or the hypotheses.
Replacement: "The proof uses \cref{thm:ramsey-main} and two lemmas. The first lemma shows that every orbit $Q$ of tuples of length $m \geq 1$ has a duo orbit. So $\Cog_\F(Q) \neq \{0\}$, by \cref{lem:cogs}~(1). The second lemma shows that every equivariant subspace of $\Lin_\F Q$ other than $\{0\}$ contains $\Cog_\F(Q)$."

**D4. Notation: `rmk:sec-length` (line 5427) and `conv:scope` (lines 4217-4227). Imprecision.**
"It uses the notation of `chap:cogs`" is incomplete: `lem:length-duo-orbits` also uses twin rules, twin pairs and Theta of `chap:proof` (each is cited where it is used). `conv:parameters` fixes a finite set S; the section does not say that S is empty outside the first lemma. `conv:scope` lists only items (1) and (5) of `conv:parameters`.
Replacement in `rmk:sec-length`: "It uses the notation of \cref{chap:cogs,chap:proof}. Except in \cref{lem:length-duo-orbits}, we have $S = \emptyset$. As in \cref{conv:local-coefficients}~(2), $\Lin_\F O$ is a subspace of $\Lin_\F \binom{\A}{d}$ for the orbit $O$ of a tuple in $\binom{\A}{d}$." In `conv:scope`, add: "\Cref{sec:length} uses more notation (\cref{rmk:sec-length})."

**D5. `rmk:duo-orbits-exist` (lines 2094-2104) and `rmk:length` (lines 5618-5621). Imprecision (misleading).**
"We do not use this fact" is still literally true, but `sec:length` now proves and uses the fact under one more hypothesis. The reader finds no pointer. `rmk:length` does not name the sources of the two lemmas.
Replacement for "We do not use this fact.": "We do not use this fact in this generality. If the age of $\A$ is also a Ramsey class, \cref{lem:length-duo-orbits} proves it, and only \cref{sec:length} uses that lemma."
Add to `rmk:length`: "\Cref{lem:length-minimality} is Lemma~3.21 of the note. \Cref{lem:length-duo-orbits} is a special case of Lemma~3.16 of the note, with another proof."

**D6. `eg:length` (lines 5590-5616). Imprecision / wording.**
The example applies `cor:length` to Ord without the hypotheses. Add: "It satisfies the three hypotheses (\cref{tab:test-structures})." "The last space is BLin": the last space of the chain is V_5 = {0}. Write "The last space of the table is ...". Rows 3 and 4 omit the condition on the sum; add "If $v_{\{1\}} = 0$, then the coefficients of $v$ sum to $0$, by \cref{lem:projections}~(1)."

**D7. Proof of `lem:length-minimality` (line 5477). Wording.**
The last inclusion is not stated. Add: "So $U$ contains the cogs of all duo orbits of $Q$, and $\Cog_\F(Q) \subseteq U$."

**D8. Small omissions. Wording.**
- `defn:length`: d is not introduced. Write "Let $d \in \{0, 1, \dots\}$, and let $V$ be ...".
- `lem:length-duo-orbits`: write "By the induction hypothesis for the set $S \cup \{z\}$".
- `cor:length`, Step 2 (ii): "Hence $v_J$ is balanced" can cite `rmk:balanced` (1).
- `cor:length`, the chain: J_n is the full set "since it is the only subset with $d$ elements".

**D9. Style (CLAUDE.md: one word for one meaning). Wording, lowest priority.**
`rmk:intro-organisation` and `rmk:chap-scope` say "the length of chains"; `defn:length` defines the length of a space, and chains have "steps". Write "the length of the spaces $\Lin_\F \binom{\A}{d}$". `defn:length` separates this meaning from the length of a tuple, but not from the length of an S-orbit. I found no other clear violation and no harmful clash of notation (n = 2^d and the relations R_1, ..., R_n of A use the same letter; this is harmless).

## (c) Not checked

- The proofs of the older items (taken as given), and the proofs in [YBK26], [Pon26], [KPT05], [BPT13].
- The parallel text in `experiment.tex` (4.22 to 4.25) and `ramsey-cogs.tex`, except numbers and the places compared above.
- The coverage of the older reports: only by search in `proof/02-gaps-check-*.md`, `proof/08-check*.md` and `proof/16-*`, not by a full reading.
- Chapter 4 outside `sec:length`: searched for clashes and stale sentences, not read in full.
- Layout beyond this: a copy compiles in three runs without undefined references.
