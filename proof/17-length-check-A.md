# Referee report A: the length proofs

> Status: FINAL. Date: 2026-12-22. One of three independent reports on the length formula 2^d:
> [A](17-length-check-A.md) (`experiment.tex` and `ramsey-cogs.tex`), [B](17-length-check-B.md) (`ramsey-least-supports.tex`),
> [C](17-length-check-C.md) (own derivation and computation).
> The report and its line numbers refer to commit b9d1c12. The defects were repaired after the report.
> No referee has read the repaired text again. The reports take `thm:ramsey-main` as given.
> Not applied: D7 (i), since `ramsey-cogs.tex` already uses the word length for equivariant subspaces before this corollary.

Sources: `experiment.tex` (Definition 4.22, Corollary 4.23, Example 4.24, Remark 4.25; lines 6796-6953) and `ramsey-cogs.tex` (lines 1209-1257), commit b9d1c12.
Result: both proofs are correct. I found no error and no gap. I found eight imprecisions or wording points (D1 to D8). None changes a statement.

## (a) Verdicts

| Item | Verdict | Reason |
|---|---|---|
| `defn:length` | correct | l = 0 for V = {0}; l = 1 exists for V != {0}; infinity is defined. Agrees with [YBK26, Def. 4.5] and [Pon26, Section 1.1]. |
| `cor:length` (1), d = 0 and the chain | correct | V_1, V_{n+1}, equivariance and V_{i+1} = {v in V_i : v_J = 0} checked. Setting S = empty is not stated (D1). |
| `cor:length` (1), Step 1 | correct | Hypotheses of `lem:switches-exist` (m = d >= 1, D = entries of a, S empty) and `lem:switch` (3) hold. J empty and r < i vacuous are fine. The sign argument holds in every characteristic. |
| `cor:length` (1), Step 2 | correct | k = 0 is separate. For k >= 1: `lem:projections` (1) with iota_J o delta_j, `thm:ramsey-main` with S empty and m = k, `lem:minimality` for U_J != 0. All hypotheses hold. |
| `cor:length` (1), conclusion | correct | Jordan-Hoelder for modules over the group algebra F[Aut(A)]; no finiteness of the group, the dimension or the field is needed (D2, optional). |
| `cor:length` (2) | correct | t is finite; the sum is finite and direct; each Lin O is equivariant; lengths add. |
| `eg:length`, text and all four rows | correct | Each u is in V_i and not in V_{i+1}. (2,4) is a switch of (1,3) over {1,3}. One ambiguous phrase (D3). |
| `rmk:length` (1) | correct | The list of facts is complete. The citation does not state BLin = Cog (D4). |
| `rmk:length` (2) | correct after repair (imprecision) | True for every finite S and m >= 0. Step 1 also needs a change that the text does not name (D5). |
| `rmk:length` (3) | correct after repair (imprecision) | The files and numbers are right. Corollary 6.14 is conditional (D6). |
| `ramsey-cogs.tex`, `cor:length` and proof | correct | Kernel, embedding, surjectivity, k = 0 and I = empty checked. Small omissions (D7). |
| The two paragraphs after it, and the sidenote | correct after repair (imprecision) | [YBK26, Claim 8.1], [Pon26, Thm 1.1], [YBK26, App. F, Thm 8.14] say what the text claims. The set D must also contain S (D8). |
| Row "length" of the lookup table | correct | Compiled numbers: Cor. 4.23, Rmk. 4.25 (2); [YBK26, Cor. 8.16]. |

## What I verified in the main proof

- J_1, ..., J_n lists each subset once, by size. The only set with d elements is last, and iota is then the identity. So V_{n+1} = {0}.
- Step 1. If J is a subset of J_r, then |J| <= |J_r| <= |J| and J = J_r. So J \ J_r is not empty for r < i. The pairing K, K + {j} gives u_{J_r} = 0. The images of the tuples a^K under iota_J are distinct, since b_j != a_j. So the coefficient of a o iota_J in u_J is exactly 1.
- Step 2. U_J is the image of an equivariant subspace under an equivariant linear map. For k >= 1, iota_J o delta_j is the increasing map with image J minus one element. This set has fewer elements than J, so it comes before J. So all k projections of v_J vanish. This is the definition of balanced. The lift v - u in V_{i+1}, a subset of U, is right.
- S-version (`rmk:length` (2)). I opened the proofs of `lem:extraction` and `lem:minimality`. With S a subset of D, `lem:switch` (1) gives pi_j in Aut(A/S). So P maps Lin Q' to itself and maps V to V. The computation of P on one tuple does not use S. In `lem:minimality`, sigma and pi are taken in Aut(A/S), and D = S + a + atoms of v. `lem:projections`, `lem:switches-exist`, `lem:cogs` and `thm:ramsey-main` are already stated for S-orbits. For m = 0 the space has dimension 1.
- A script checked for d <= 5, over the integers: u_{J'} = 0 if and only if J is not a subset of J'; the coefficient 1; the order of the list. It also reproduced the four vectors of the table.
- Cog note. The kernel of V_k -> sum of Bf(O|_J) is V_{k+1}. The vector v has v|_{J'} = 0 for every J' that does not contain J, in particular for |J'| < k and for |J'| = k, J' != J. The image meets the simple summand of J in a non-zero invariant subspace, so it contains the summand. Cf(O|_J) is not zero, since duos exist under the three hypotheses.
- Sidenote. In [YBK26, F.1], the start uses only no algebraicity, Claim F.4 is formal, and Lemma F.3 uses Theorem 8.12 and Claim F.5. So only F.5 needs a new argument, and the argument of the sidenote works.

## (b) Defects

**D1. `experiment.tex`, proof of `cor:length` (1), after "Let d >= 1." (line 6826). Imprecision.** In this chapter S is a fixed arbitrary finite set (`conv:topology`, `conv:parameters`). The proof uses the lemmas for S = empty and does not say so. With another S, "a switch over the set of its entries" is not defined, since `defn:switch` needs S + a inside D. Also, Lin O is an equivariant subspace of Lin binom(A, d) only by the identification of `conv:local-coefficients` (2), which is stated for one section.
Add: "In this proof, we use the definitions and the lemmas for $S = \emptyset$. As in \cref{conv:local-coefficients}~(2), we view $\Lin_\F O$ as an equivariant subspace of $\Lin_\F \binom{\A}{d}$."

**D2. `experiment.tex`, "Conclusion" (line 6894). Wording, optional.** The text does not say why the theorem of Jordan and Hoelder applies.
Add before it: "The equivariant subspaces of $\Lin_\F O$ are its submodules over the group algebra of $\Aut(\A)$ over $\F$."

**D3. `experiment.tex`, `eg:length`, last sentence (line 6928). Wording.** "The last space is BLin(Q)" can mean V_5 = {0}, the last space of the chain. The claim that the vector is a cog needs a duo orbit; `eg:ramsey-main` proves it.
Replace by: "The space in the last row is $\BLin_\F(Q)$ for $Q = \binom{\A}{2}$. The vector in the last row is a cog, by \cref{eg:ramsey-main}."

**D4. `experiment.tex`, `rmk:length` (1) (line 6938). Imprecision.** The statement of `cor:four-structures` gives W = W^ and least supports, not BLin = Cog.
Replace the last sentence by: "So the same formulas hold for the four structures of \cref{cor:four-structures}, by \cref{thm:permutation,thm:poset,thm:metric}." (`thm:centre` gives the same for the structures of `thm:centre-structures`; the text could add this.)

**D5. `experiment.tex`, `rmk:length` (2) (lines 6939-6944). Imprecision.** The text names the change in the two lemmas only. Step 1 also changes: it takes a switch over the entries of a, and for S not empty the set must contain S.
Replace the last sentence by: "In Step~1, we take a switch over $S \cup \tuple{a}$. The proofs of \cref{lem:extraction,lem:minimality} work for $S$-orbits if $S \subseteq D$."

**D6. `experiment.tex`, `rmk:length` (3) (lines 6945-6951). Imprecision.** Corollary 6.14 does not prove part (1) alone. It assumes the hypothesis of its Proposition 6.9 (BLin = Cog for all orbits of length 1 to d) and a switch of some tuple of O.
Replace by: "Corollary~6.14 of the file ... proves the length $2^d$ in another way, under the hypothesis that $\BLin_\F(Q) = \Cog_\F(Q)$ for the orbits $Q$ of length at most $d$ and that some tuple of $O$ has a switch. Here, \cref{thm:ramsey-main,lem:switches-exist} give this hypothesis. For the upper bound, it counts the dimensions of the spaces $E_Q$."
The sentence on `proof/02-gaps.md` is accurate (Section 1.1, row "Corollary 6.14 (length): correct").

**D7. `ramsey-cogs.tex`, `cor:length` (lines 1209-1238). Wording.** (i) The note never says that length is with respect to Aut(A/S). (ii) The proof does not say V_0 = Lf O and V_{|I|+1} = {0}, which the last sum uses. (iii) "is not zero" has no reason.
(i) Add to the statement: "Here the length counts $\Aut(\A/S)$-equivariant subspaces." (ii) Add after the definition of V_k: "So $V_0 = \Lf O$ and $V_{|I|+1} = 0$." (iii) Replace by: "Then $v|_J = a|_J \cog b|_J$. The coefficient of $a|_J$ is $1$, since $a_i \neq b_i$ for all $i$."

**D8. `ramsey-cogs.tex`, sidenote (line 1245). Imprecision.** "Take a set D that contains the atoms of w." Definition `def:duo` needs D finite and S + a inside D. The entries of a are atoms of w if the coefficient is not zero, but S can be missing. Without S, the pi_i need not fix S.
Replace by: "Take a finite set $D \supseteq S \cup a$ that contains the atoms of $w$, ..."

## (c) Not checked

- The older statements, taken as given: `thm:ramsey-main`, `thm:main`, `thm:permutation`, `thm:poset`, `thm:metric`, `lem:switches-exist` and the other lemmas. I opened the proofs of `lem:projections`, `lem:switch`, `lem:extraction` and `lem:minimality` only as far as the length proofs use them.
- That the ages in the hypotheses are Ramsey classes, and least supports for Ord (cited from [BKL14]).
- The proofs in [YBK26] and [Pon26]. I compared the statements, and I read Appendix F of [YBK26] and Section 7.1 of [Pon26] for the claims above.
- `ramsey-least-supports.tex`, Section 4.5 (Solvability) and the other rows of the lookup table, apart from the numbers that I met.
