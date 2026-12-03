# Check of `proof/06-least-supports.md`

Adversarial check, 2026-12-03. The report under check is `proof/06-least-supports.md` (untracked file, on top of commit f2d20da). I call it [L]. Line numbers refer to [L].

- The note is `experiment.tex` at commit f2d20da. I read the statement numbers from `aux/experiment.aux`. Every number that [L] cites agrees with the aux file (list in Section 15).
- [T], [G], [E2], [R], [F] are as in [L]. [E1] is `proof/03-example-G1.md`.
- I did not change any existing file. I did not commit.

**Status marks.** PROVED: this check gives a complete argument. CITED: the statement is in the note or in a report, at the place given. OPEN: not known to me.

**Verdict words.** *correct*: I found no error. *correct after repair*: there is a gap or an overstatement, and this check gives the repair. *error*: a statement or a citation is false. *nit*: a small defect that does not change a claim.

---

## 0. Verdict table

| Claim of [L] | Verdict | Remark |
|---|---|---|
| Notation 1.1a, Fact 1.1b (lines 46 to 52) | correct | One reason in the proof is wrong but not needed (nit N3). Section 1. |
| Lemma 1.1, (a) ⇒ (b) (lines 60 to 70) | correct | The transported relations are well defined. $E$ is invariant and is not a coordinate equivalence. Section 2. |
| Lemma 1.1, (b) ⇒ (a) (lines 72 to 91) | correct | It agrees with [F], Lemma 2.2, which is also correct. Section 3. |
| Remark 1.2 (lines 93 to 96) | correct | Section 4. |
| Theorem 2.1 (lines 102 to 136) | correct | $U$ is well defined and equivariant. The four cases are complete for every $m$, $Q$, $(O_1, \iota)$. So $u \in \widehat W \setminus W$. Section 5. |
| Remark 2.1a (lines 138 to 140) | correct | Two sentences are loose (nits N6, N7). Section 6. |
| Corollary 2.2 and the paragraph after it (lines 142 to 152) | correct | Section 7. |
| Section 0, item 3, second and third bullet (lines 22 to 23) | correct | The answer can be sharpened (Section 14, Corollary R). |
| Corollary 2.3 (lines 154 to 165) | correct after repair | Parts (2) and (3) state "no algebraicity" without a source. Repair in Section 8. |
| Consequences of Corollary 2.3 (lines 167 to 175) | correct | Section 8. |
| Theorem 3.1 (lines 183 to 212) | correct | $\rho$ is $G_{S \cup P}$-invariant. The chain satisfies (c1) and (c2) of [E2], Corollary 2.7, with the same family $q_x$. The binary case does not use the Ramsey property. Section 9. |
| Remark 3.1a (lines 214 to 218) | correct | The direction of the twin pairs in G3 needs one word (nit N13). Section 10. |
| Corollary 3.2 (lines 220 to 240) | correct after repair | The reduction "we may assume that $z^*$ is not an atom" proves $z^* \notin S \cup \bigcup_k P_k$ only in the case $z^* = z_l$. Repair in Section 11. |
| Corollary 3.3 (lines 242 to 252) | correct | Section 12. |
| Paragraph after Corollary 3.3 (line 254) | correct | Section 12. |
| Remark 3.4 (lines 256 to 265) | correct | Not marked PROVED. One pair is written in the wrong order (nit N14). Section 13. |
| Remark 3.5 (lines 267 to 273) | error (citation) | The logic is correct. "[R], Proposition 3.3 (a)" does not exist; the statement is [G], Proposition 3.3 (a). The "for example" is not proved. Section 13. |
| Section 0, item 7, first bullet (line 38), and Section 4, item 1 (lines 279 to 282) | correct after repair | "Cannot be weakened" follows from Corollary 2.2 only for the conclusion at all degrees $\le d$. For the single-degree Conjectures 2.13 and 2.27 it needs Corollary R (Section 14). |
| Section 4, items 2 to 4 (lines 283 to 290) | correct | Item 3 is a heuristic. It cites a file that does not exist (nit N16). |
| Section 5, Remark 2.28 (1) is out of date (line 297) | correct | `proof/02-gaps-check-B.md`, Section 5.5, checks [G], Corollary 5.2 (d). |
| Section 6, first OPEN item (line 304) | correct after repair | It is not fully open. Corollary R answers it for the least length at which least supports fail. Section 14. |

I found no false mathematical statement among the claims marked PROVED. I found one false citation (line 271), two gaps that I repair (lines 163 to 164, lines 232 to 233), and one overstatement that I repair (lines 38 and 282).

---

## 1. Notation 1.1a and Fact 1.1b

**Verdict: correct.**

- $O' = O \circ \delta_j$ is one orbit, since $\pi(\mathbf a) \circ \delta_j = \pi(\mathbf a \circ \delta_j)$.
- A tuple $\mathbf b \in O$ lies in the set $\{I_y(\mathbf c) \mid y \in R(\mathbf c)\}$ exactly for $\mathbf c = \mathbf b \circ \delta_j$. So the sets partition $O$.
- Fact 1.1b. Let $y \in R(\mathbf c)$ and $g(\mathbf a) = I_y(\mathbf c)$. The equality of tuples holds entry by entry. So $g$ fixes $a_p = c_{p'}$ for every $p \ne j$, and $g(a_j) = y$. So $y \in G_X a_j$. The converse is as in [L].
- Line 52 gives the reason "The automorphism $g$ preserves $<$" for the entrywise statement. This reason is not needed, since $g(\mathbf a)$ is defined entry by entry (nit N3). The claim is correct.

## 2. Lemma 1.1, (a) ⇒ (b)

**Verdict: correct.** I check each step.

1. $O$, $j$ and $\mathbf c_0$ do not depend on the choice of $z \in R$. If $\pi \in G_X$ maps $z$ to $z_1$, then $\pi$ preserves $<$ and fixes $X$. So $z_1$ has the position of $z$ in $X \cup \{z_1\}$, and the increasing tuples lie in one orbit.
2. $R(\mathbf c_0) = R$ by Fact 1.1b, since the entries of $\mathbf c_0$ are the points of $X$.
3. $R(g(\mathbf c_0)) = g(R)$. Indeed, $y \in R(g \mathbf c_0)$ if and only if $g^{-1} I_y(g \mathbf c_0) = I_{g^{-1} y}(\mathbf c_0) \in O$.
4. **The transported relation is well defined.** If $g \mathbf c_0 = g' \mathbf c_0$, then $g^{-1} g'$ fixes every entry of $\mathbf c_0$. So $g^{-1} g' \in G_X$, and it preserves $\sim$. So $g'(\sim) = g(g^{-1} g'(\sim)) = g(\sim)$.
5. $h(\sim_{\mathbf c}) = \sim_{h(\mathbf c)}$: for $\mathbf c = g \mathbf c_0$, both sides are $hg(\sim)$.
6. $E$ is an equivalence relation on $O$: $b_j \in R(\mathbf b \circ \delta_j)$ for every $\mathbf b \in O$, and $\sim_{\mathbf c}$ is an equivalence relation on $R(\mathbf c)$. $E$ is invariant in the sense of Definition 1.37 (1): $h$ maps $\mathbf b \circ \delta_j$ to $h(\mathbf b) \circ \delta_j$ and $b_j$ to $h(b_j)$, and step 5 applies.
7. Suppose that $E$ is $J$-equality. Two distinct $\sim$-related points $y, y' \in R$ give $E$-related tuples $I_y(\mathbf c_0)$, $I_{y'}(\mathbf c_0)$ that differ at $j$. So $j \notin J$. Then all tuples that agree outside $j$ are $J$-equal, so $E$-related. So $\sim$ is $R \times R$. This is false.
8. $O$ is the orbit of an increasing tuple of length $k \le d$. So $\mathbb A$ does not have only coordinate equivalences up to length $d$ (Definition 1.39 (2) asks for every $m \le d$). Lemma 1.40 (1) (CITED), in the contrapositive form, gives that $\mathbb A$ does not have least supports up to length $d$. [L] first says "up to length $k$" and then concludes for $d$. Both readings are correct.

The proof does not use no algebraicity. Lemma 1.40 (1) does not need it either.

## 3. Lemma 1.1, (b) ⇒ (a), and [F], Lemma 2.2

**Verdict: correct.** The proof is the proof of [F], Lemma 2.2, with the positions written by $\delta_j$. I checked both texts.

- Lemma 1.40 (2) (CITED) needs no algebraicity. The lemma assumes it.
- $m = 0$: the only orbit is $\{()\}$, and its only equivalence relation is $\emptyset$-equality, which is also $\{1, \dots, 0\}$-equality.
- $m = 1$: (b) for $X = \emptyset$ needs $d - 1 \ge 0$. This holds, since $d \ge 1$.
- Step 1. If every entry of $\mathbf a$ is an entry of $\mathbf b$ and conversely, the two increasing tuples are equal. $E$ is symmetric, so "by symmetry" is valid. $a_j \notin Y$, since $a_j$ is not an entry of $\mathbf b$ and the entries of $\mathbf a$ are distinct. No algebraicity gives $g \in G_Y$ with $g(a_j) \ne a_j$. Then $g(\mathbf b) = \mathbf b$, and $g(\mathbf a) \mathrel E \mathbf b \mathrel E \mathbf a$.
- Step 2. The relation on $R(\mathbf c)$ is $G_X$-invariant, since $g(I_y(\mathbf c)) = I_{g(y)}(\mathbf c)$ for $g \in G_X$. For $h \in G$ with $h(\mathbf c) = \mathbf c'$, $h$ maps the relation on $R(\mathbf c)$ onto the relation on $R(\mathbf c')$, since $E$ is invariant. $X$ has $m - 1 \le d - 1$ points. So (b) applies.
- Step 3. $E'$ is reflexive and symmetric. It is transitive: if $\mathbf b \mathrel E \mathbf b'$ and $\mathbf b'' \mathrel E \mathbf b'''$ with $\mathbf b' \circ \delta_j = \mathbf b'' \circ \delta_j$, then $\mathbf b' \mathrel E \mathbf b''$ by Step 2. $E'$ is invariant. Then $\mathbf b \mathrel E \mathbf b'$ holds if and only if $(\mathbf b \circ \delta_j) \mathrel{E'} (\mathbf b' \circ \delta_j)$, by Step 2. With $J = \delta_j(J')$ this is $J$-equality.

[F], Lemma 2.2 has the same three steps. Its last sentence identifies the positions of $O'$ with positions of $O$ without $\delta_j$. [L] makes this exact. The setting of [F], Section 2 assumes binary relations, but [F], Lemma 2.2 says "(any relations)", and its proof does not use the arity. [L] uses it with any relations. This is correct.

## 4. Remark 1.2

**Verdict: correct.**

- (a) ⇒ (b) does not use no algebraicity (Section 2).
- [T], Lemma 5.1 (CITED) assumes no algebraicity and "primitive on tuples up to length $d$". "Primitive on tuples" means "only coordinate equivalences" ([G], Section 7; the README of the crate). With no algebraicity this is least supports up to length $d$ (Lemma 1.40). For $m = 1$ and $k \le d - 1$, [T], Lemma 5.1 gives (b). So "also [T], Lemma 5.1" is correct. [T] needs no algebraicity, and [L] does not.
- The criterion for every length follows from Lemma 1.1 for every $d$.

## 5. Theorem 2.1

**Verdict: correct.** This is the main new result. I checked every step.

*The data.* The relations $\sim_{\mathbf c}$ are those of Section 2, so they are well defined and $h(\sim_{\mathbf c}) = \sim_{h(\mathbf c)}$. [L] chooses $z$ twice (line 109 through Lemma 1.1, and line 110). By Section 2, step 1, this does not matter (nit N4). The points $z'$ and $z''$ exist: $G_X$ is transitive on $R$ and preserves $\sim$, so all classes have the same size; some class has two points, since $\sim$ is not equality; the class of $z$ is not $R$, since $\sim$ is not $R \times R$. Also $z' \ne z''$, since $z' \sim z \not\sim z''$.

*$U$ is well defined and equivariant.* The classes $C$ of $\sim_{\mathbf c}$ are subsets of $R(\mathbf c)$, so $I_y(\mathbf c) \in O$ for $y \in C$. For $h \in G$ and $v \in U$:
$$\sum_{y \in C} h(v)(I_y(\mathbf c)) = \sum_{y \in C} v(I_{h^{-1} y}(h^{-1} \mathbf c)) = \sum_{y' \in h^{-1}(C)} v(I_{y'}(h^{-1} \mathbf c)) = 0,$$
since $h^{-1}(C)$ is a class of $\sim_{h^{-1}(\mathbf c)}$. Also $h(v)$ is $0$ outside $O$. So $U$ is an equivariant subspace.

*$g \in U$ and $u \notin U$.* The tuples $\mathbf t$, $\mathbf t'$, $\mathbf t''$ lie in the fibre of $\mathbf c_0$ only (Section 1). The class of $z$ has the sum $1 - 1 = 0$ for $g$ and the sum $1$ for $u$. All other sums are $0$. $1 \ne 0$ in every field. Since $W$ is the smallest equivariant subspace that contains $g$, $W \subseteq U$, and $u \notin W$.

*$u \in \widehat W$.* Let $0 \le m \le k$, let $Q$ be an orbit in $\binom{\mathbb A}{m}$, let $\mathbf b \in Q$ and let $(O_1, \iota) \in I_k(Q)$. The four cases (is $z$ an entry of $\mathbf b$? is $z''$ an entry of $\mathbf b$?) cover all $\mathbf b$. They compute the whole vector $u{\restriction_Q}(\mathbf b)$, that is, all components $(O_1, \iota)$ at once. For $O_1 \ne O$ every component of $u$, $g$ and $\pi(g)$ is $0$. For $O_1 = O$:

1. Neither point is an entry. If $\mathbf t \circ \iota = \mathbf b$, then $j \notin \iota(\{1, \dots, m\})$, so $\mathbf t'' \circ \iota = \mathbf t \circ \iota = \mathbf b$; and conversely. Every component is $0$. For $m = 0$ both tuples are $()$.
2. Both are entries. The entries of $\mathbf t$ are $X \cup \{z\}$, and $z'' \notin X \cup \{z\}$. The entries of $\mathbf t''$ are $X \cup \{z''\}$, and $z \notin X \cup \{z''\}$. So no $\mathbf t \circ \iota$ or $\mathbf t'' \circ \iota$ is $\mathbf b$.
3. $z$ is an entry, $z''$ is not. Then $[\mathbf t'' \circ \iota = \mathbf b] = 0$ and $[\mathbf t' \circ \iota = \mathbf b] = 0$, since $z$ is not an entry of $\mathbf t'$ or $\mathbf t''$. So $u{\restriction_Q}(\mathbf b) = g{\restriction_Q}(\mathbf b)$, which is in $E_Q$ by the definition of $E_Q$ (Conjecture 2.13).
4. $z''$ is an entry, $z$ is not. Then $[\mathbf t \circ \iota = \mathbf b] = 0$, since $z''$ is not an entry of $\mathbf t$. $\pi(g) = \mathbf t'' - I_{\pi(z')}(\mathbf c_0)$, and $\pi(z') \ne z''$ since $\pi$ is injective and $z' \ne z$. So $z''$ is not an entry of $I_{\pi(z')}(\mathbf c_0)$, and $u{\restriction_Q}(\mathbf b) = -\pi(g){\restriction_Q}(\mathbf b)$. Lemma 3.19 (2) (CITED) gives that $E_Q$ is a linear subspace.

So $u \in \widehat W$ (Convention 3.18 (3)). The proof uses no algebraicity nowhere. It uses only that $R$ is an $X$-orbit, that $\sim$ is $G_X$-invariant, and that $\sim$ is neither equality nor $R \times R$.

Remark (PROVED). In case 4, $\pi(z') \ne z$ also holds: $\pi(z') \sim \pi(z) = z''$, and $z'' \not\sim z$. [L] does not need this.

## 6. Remark 2.1a

**Verdict: correct**, with two loose sentences.

- Line 139: for $X = \emptyset$ and $k = 1$, the proof is *close to* the proof of Lemma 3.26, "only if", and of Example 2.17. It is not the same proof. Lemma 3.26 shows $\mathrm{Cog}_F(Q) \subseteq U \ne \mathrm{BLin}_F(Q)$ with Lemma 3.21. Example 2.17 takes $W = U$. Theorem 2.1 takes the subspace generated by $g$ (nit N6).
- Line 140: the case analysis of Section 5 uses only $z'' \ne z$. So $\widehat W$ contains $\mathbf t - \mathbf t''$ for every $z'' \in R$. This is correct. "But $W$ does not" is true only for $z'' \not\sim z$. For $z'' \sim z$ the report does not decide whether $\mathbf t - \mathbf t'' \in W$ (nit N7).

## 7. Corollary 2.2 and the paragraph after it

**Verdict: correct.**

- "$G_X$ is not primitive on $R$" means that a relation $\sim$ as in Theorem 2.1 exists. Theorem 2.1 gives $W \ne \widehat W$ in degree $|X| + 1 \le d_0$. So (b) of Lemma 1.1 holds for $d = d_0 \ge 1$. Lemma 1.1, (b) ⇒ (a), needs no algebraicity, which the corollary assumes.
- Line 150: Theorem 3.25 (CITED) assumes no algebraicity and the same field. Its (a) is "for every $d \in \{0, \dots, d_0\}$". This is the hypothesis of Corollary 2.2. So the paragraph is correct.
- Line 22: Corollary 3.27 (c) is "$W = \widehat W$ for $d = 0$ and $d = 1$", and (a) is "least supports up to length 1". Corollary 2.2 for $d_0 = 1$ is (c) ⇒ (a). Correct.
- Line 23: [G], Section 6, item 6 and the question in [G], Section 8 (line 585 of [G]) are quoted correctly. Under no algebraicity, a failure of (H2) for length $m$ is a failure of least supports up to length $m$ (Lemma 1.40). Corollary 2.2 gives a failure at some degree $k \le m$. By Theorem 3.25, some orbit $Q$ of length at most $m$ has $\mathrm{Cog}_F(Q) \ne \mathrm{BLin}_F(Q)$. So $\mathrm{Cog}_F(Q)$ is a proper non-zero invariant subspace of $\mathrm{BLin}_F(Q)$ (non-zero by Lemma 3.16). This answers [G], item 6, for "some $Q$ of length at most $m$". Corollary R (Section 14) sharpens it.

## 8. Corollary 2.3 and its consequences

**Verdict: correct after repair.**

*Part (1).* Lemma 3.47 (1), Lemma 3.50 (1) and Lemma 3.58 (1) state no algebraicity. Lemma 3.58 (1) covers $n \in \{3, 4, \dots\} \cup \{\infty\}$, and $\mathbb U = \mathbb U_\infty$ (Definition 3.54 (3)). Corollary 3.68 gives $W = \widehat W$ for every $d$ and every field, for the four structures, with $\mathbb U_n$ for $n \in \{3, 4, \dots\}$. Correct.

*Parts (2) and (3): the gap.* Lines 163 and 164 say that these structures have no algebraicity. [L] gives no source.

*Repair (PROVED, with the definitions CITED from [T], Section 1.1).* Let $\mathcal C_0$ be a free amalgamation class, and let $\mathcal C$ be the class of all expansions of members of $\mathcal C_0$ by a linear order. Let $B_0 \subseteq B_1, B_2$ be members of $\mathcal C$ with $B_1 \cap B_2 = B_0$. Take the free amalgam of the reducts of $B_1$ and $B_2$ over $B_0$. It is in $\mathcal C_0$, by the definition of a free amalgamation class. Take a linear order on $B_1 \cup B_2$ that extends both orders (strong amalgamation of linear orders, [R], Lemma 3.1, CITED). The result is in $\mathcal C$. So $\mathcal C$ has strong amalgamation. By Theorem 1.28 of the note (CITED), its Fraïssé limit has no algebraicity. This covers [YBK26, Theorem 7.3] and [Pon26, Theorem 1.1]. [T], line 276, says the same: "YBK cite Hodges. HEX derives (H1) from free amalgamation."

*The citation of [Pon26, Theorem 6.1].* [T], Section 3, item 2 (CITED) describes [Pon26, Theorem 6.1]: it is the analogue of [YBK26, Theorem 8.14] for every arity, for the generic orderings of free amalgamation classes. So "the structures of [Pon26, Theorem 6.1]" names the right class. The note cites the same theorem only with "cf." at Proposition 3.24. This is consistent.

*A remark on part (2).* Remark 2.15 of the note says that [YBK26] prove Theorem 8.14 only for subspaces of $\mathrm{Lin}_F O$ for one orbit $O$. This does not affect Corollary 2.3. The proof of Corollary 2.2 uses the hypothesis $W = \widehat W$ only for the subspace $W$ of Theorem 2.1, and this $W$ lies in $\mathrm{Lin}_F O$ for one orbit $O$. The vector $u$ also lies in $\mathrm{Lin}_F O$.

*Consequences (lines 167 to 175).*
- Remark 3.69 (4) ends with "We know no proof for lengths 2 and more." Correct quotation. The four structures satisfy the Ramsey hypothesis by Remark 3.69 (2) (CITED there from the literature), no algebraicity by Remark 3.69 (3), and least supports at every length by Corollary 2.3. "By proofs" is used in the sense of Remark 3.69 (5) of the note: not by computations.
- The crate: `graph` is the random ordered graph and `triangle-free` is the random $K_3$-free ordered graph (`src/theories.rs`). Both are structures of [YBK26, Theorem 7.3]. `partial-order` is `PartialOrderWithExtension`, which is structure (2) of Corollary 3.68. `hypergraph` is the random ordered 3-uniform hypergraph, a structure of [Pon26]. `tournament` has the automorphism group of the random ordered graph (Remark 2.23). Definition 1.37 depends only on $\mathrm{Aut}(\mathbb A)$. So least supports transfer. Correct.
- `src/main.rs`, function `primitive`, prints `result.exotic.is_none()` in the column "primitive". The README table has "not done" for length 3 for these five structures. So "must print `true`" is the right prediction, if the program and the cited theorems are correct.

## 9. The notation of Section 3 and Theorem 3.1

**Verdict: correct.**

*Notation (line 181).* Lemma 3.38 (1) gives that $\Theta_z$ is an $(S \cup \{z\})$-orbit of length $m - 1$. The definitions of switches, duo orbits and cogs in [T], Definitions 6.1 and 6.2, which [E2] uses, agree with Definitions 3.7 and 3.10 of the note. So $\mathrm{Cog}_F(\Theta_z)$ means the same in [L] and in [E2].

*Step 1: an invariant twin type.* I compare each use with the exact statement of [E2], Lemma 2.2.
- (a) has the hypotheses "$z$ outside $S$" and (H1). In [L], $z$ is an entry of a tuple of the $S$-orbit $Q$, so $z \notin S$. (H1) is no algebraicity ([G], Section 4.1). [L] uses the name (H1) without a definition (nit N10). The theorem assumes no algebraicity.
- (c) has the hypothesis "every relation has arity at most 2". It gives $G_z$-invariance. $G_{S \cup \{z\}}$ is a subgroup of $G_z$. So $q$ is $G_{S \cup \{z\}}$-invariant.
- (b) has the hypotheses "the age is a Ramsey class", "$X$ is finite and contains $z$", and "$z$ has a twin type". [L] takes $X = S \cup \{z\}$, and (a) gives the twin type.

*Step 2: the family $q_x$.* This is the transport of [E2], remark after Definition 2.1, which `proof/03-example-G2-check.md`, Section 3.1, checks. The formula $h(q_x(D)) = q_{h(x)}(h(D))$ is correct: with $x = g(z)$, $h(q_x(D)) = hg(q(g^{-1} D)) = hg(q((hg)^{-1}(hD)))$, and $hg \in G_S$ maps $z$ to $h(x)$. The set $D$ must contain $x$; this is implicit.

*Step 3: the relation $\rho$.*
- Every $x \in R$ is $g(z)$ for some $g \in G_{S \cup P} \subseteq G_S$. So $q_x$ is defined on $R$.
- **$\rho$ is $G_{S \cup P}$-invariant.** For $h \in G_{S \cup P}$, Step 2 gives $h(q_x(S \cup P \cup \{x\})) = q_{h(x)}(h(S \cup P \cup \{x\}))$. Since $h$ fixes $S \cup P$ pointwise, $h(S \cup P \cup \{x\}) = S \cup P \cup \{h(x)\}$. Both properties of $h$ are needed: $h \in G_S$ for the transport, and $h$ fixes $P$ for the set. Correct.
- **$\rho \subseteq R \times R$.** $x \notin S \cup P$, since $x$ is the image of $z \notin S \cup P$ under $G_{S \cup P}$. By (t2) for $q_x$, a point $x' \in q_x(S \cup P \cup \{x\})$ is the image of $x$ under an automorphism that fixes $(S \cup P \cup \{x\}) \setminus \{x\} = S \cup P$. So $x' \in R$.
- **$\rho$ is not contained in equality.** $q_z = q$. The set $q(S \cup P \cup \{z\})$ is not empty by Definition 2.1 of [E2] (not by (t1), as line 205 says; nit N12). Its points lie outside $S \cup P \cup \{z\}$ by (t2).

*Step 4: chains.* The smallest equivalence relation $\approx$ that contains a $G_{S \cup P}$-invariant relation is $G_{S \cup P}$-invariant. $\approx$ is not equality. By primitivity, $\approx = R \times R$. A chain with steps in $\rho \cup \rho^{-1}$ exists, and all its points lie in $R$, since $\rho \subseteq R \times R$.

*(c1) and (c2) of [E2], Corollary 2.7.* (c1) asks that $z_k$ has the type of $z$ over $S \cup P$. This holds, since $z_k \in R$. (c2) asks that $z_{k+1} \in q_{z_k}(S \cup P \cup \{z_k\})$ or $z_k \in q_{z_{k+1}}(S \cup P \cup \{z_{k+1}\})$. This is $z_k \mathrel\rho z_{k+1}$ or $z_{k+1} \mathrel\rho z_k$. **The family is the same.** Corollary 2.7 uses "$q_x$, the twin type of $x = gz$, for $g \in G_S$ (Definition 2.1)", that is, the transport of $q$. Theorem 3.1 uses the same transport of the same $q$, and $q_z = q$ by invariance. The other hypotheses of Corollary 2.7 ($q$ is $G_{S \cup \{z\}}$-invariant; $w \in \mathrm{Cog}_F(\Theta_z)$; $P$ is finite, contains the atoms of $w$ and not $z$) are the hypotheses of Theorem 3.1. The setting of [E2] is [G], Section 4.1 without (B) and (D3). It includes (H1), which Theorem 3.1 assumes.

*The tuples are in $Q$.* $h \in G_{S \cup P}$ with $h(z) = z'$ fixes the entries of every tuple $\mathbf t$ with $w(\mathbf t) \ne 0$, since these entries are atoms of $w$. $I_z(\mathbf t) \in Q$ by Lemma 3.38 (1), and $h \in G_S$ maps $Q$ onto $Q$. Correct.

*The binary case does not use the Ramsey property (PROVED).* Under (B), Theorem 3.1 uses [E2], Lemma 2.2 (a) and (c), Theorem 2.4 (through Corollary 2.7), Lemma 2.3 (through Theorem 2.4), and Corollary 2.7. The proof of (a) uses (H1), homogeneity and the finiteness of the sets $\Omega_D$ (compactness). The proof of (c) uses only arity at most 2 and homogeneity. Lemma 2.3, Theorem 2.4 and Corollary 2.7 use only the setting and the invariance of $q$. None of them uses the Ramsey property or EV. Only (b) uses EV, Theorems 1.7 and 1.8. So the claim on line 32 is correct.

*Cited statements.* `proof/03-example-G2-check.md` finds [E2], Lemma 2.2, Lemma 2.3, Theorem 2.4 and Corollary 2.7 correct (its Sections 3.1 to 3.5). I read the proofs of these statements once more and compared their hypotheses with the uses in [L]. I did not repeat the full check.

## 10. Remark 3.1a

**Verdict: correct.**

- Lemma 3.42 (i) and (ii), and [E2], Corollary 2.5 (i) and (ii), are quoted correctly.
- [E2], Remark 2.10 is quoted correctly: it gives the chain only for $|S \cup P| + 1 \le d$ and calls the general case G3.
- Line 217, "gap G3 is closed": a step of the chain of Step 4 gives $z_{k+1} \in q_{z_k}(S \cup P \cup \{z_k\}) \subseteq q_{z_k}(S \cup \{z_k\})$ (by (t3)), so $(z_k, z_{k+1})$ is a twin pair over $S$ by [E2], Lemma 2.2 (a). A step in the other direction gives the twin pair $(z_{k+1}, z_k)$. [G], Section 8 states G3 with "every $(z_k, z_{k+1})$ is a twin pair over $S$". The direction does not matter for slice replacement, because $I_x(w) - I_y(w) \in \mathrm{Cog}_F(Q)$ if and only if $I_y(w) - I_x(w) \in \mathrm{Cog}_F(Q)$. [L] should say "in one of the two orders" (nit N13).
- Remark (PROVED). The plain form of G3 (chains of twin pairs in either order) holds under no algebraicity and least supports at every length alone, without (B) and without (Ram). Let $T$ be the set of the pairs $(x, x') \in R \times R$ that are twin pairs over $S$. $T$ is $G_{S \cup P}$-invariant, since $G_S$ maps every duo orbit onto itself. By Lemma 3.16 the $S$-orbit of $z$ has a duo orbit $\Delta$, and $\Delta$ contains a pair $(z, x)$. By Definition 3.10 there is a switch $x''$ of $z$ over $S \cup P \cup \{z\}$ with $(z, x'') \in \Delta$. Then $x'' \in R$ and $x'' \ne z$. By Lemma 1.1 and primitivity, $T$ generates $R \times R$. The generic twins of Theorem 3.1 need (B) or (Ram). [E2], Proposition 1.1 shows that plain twin pairs are not enough for slice replacement in arity 4. So [L] is right to use the generic form.

## 11. Corollary 3.2

**Verdict: correct after repair.**

*The gap (lines 232 to 233).* [L] proves: if $z^* = z_l$ for some $l$, then $z_l \notin S \cup P_k$ for every $k$. Then it writes "So $z^* \notin S \cup \bigcup_k P_k$". The case $z^* \ne z_l$ for every $l$ is not treated. In this case $z^*$ can still be an atom of $v$, for example a partner or an atom at another position.

*Repair (PROVED).* Let $k$ be an index. By (c), some $h \in G_{S \cup P_k}$ maps $z_k$ to $z^*$. The point $z_k$ is not in $S$, since it is an entry of a tuple of $Q$. It is not in $P_k$, by Lemma 3.38 (2). So $z_k \notin S \cup P_k$. Since $h$ fixes $S \cup P_k$ pointwise and is injective, $z^* = h(z_k) \notin S \cup P_k$. This holds for every $k$, so $z^* \notin S \cup \bigcup_k P_k$. The rest of the paragraph is correct: no algebraicity gives $g \in G_{S \cup \bigcup_k P_k}$ that maps $z^*$ outside the finite set of atoms of $v$, and $g(z^*)$ has the type of $z^*$, so of $z_l$, over $S \cup P_l$ for every $l$. The case analysis of [L] for $z^* = z_l$ is then not needed.

*The replacements.* Correct.
- $w_l \in \mathrm{BLin}_F(\Theta_{z_l})$ by Lemma 3.38 (3) ($m \ge 2$, $v$ balanced). (a) gives $w_l \in \mathrm{Cog}_F(\Theta_{z_l})$.
- The tuples of $v_{l-1}$ with $z_l$ at position $i$ are those of $v$, since the earlier steps change only the tuples with $z_1, \dots, z_{l-1}$ or $z^*$ at position $i$, and $z^* \ne z_l$. So the slice of $v_{l-1}$ at $(i, z_l)$ is $w_l$.
- Theorem 3.1 applies with $z = z_l$ (an atom at position $i$, so $z_l = a_i$ for some $\mathbf a \in Q$), $w = w_l$, $P = P_l$ (finite, contains the atoms of $w_l$, does not contain $z_l$), and $z' = z^*$. Hypothesis (b) is the primitivity of Theorem 3.1. Hypothesis (c) says $z^* \in R$. Theorem 3.1 does not use $v$, so it does not matter that $v_{l-1} \ne v$.
- $v_l = v - \sum_{k \le l} (v_{k-1} - v_k)$ is balanced, by Lemma 3.13.
- $v = \sum_l I_{z_l}(w_l)$, since every tuple of $v$ has some $z_l$ at position $i$. So $v_n = I_{z^*}(\sum_l w_l)$. For a tuple $\mathbf t$ of length $m - 1$, the only tuple $\mathbf c$ with $v_n(\mathbf c) \ne 0$ and $\mathbf c \circ \delta_i = \mathbf t$ is $I_{z^*}(\mathbf t)$. So $v_n(I_{z^*}(\mathbf t)) = (v_n)_{\delta_i}(\mathbf t) = 0$, and $v_n = 0$.

## 12. Corollary 3.3 and the paragraph after it

**Verdict: correct.**

- $m = 1$: Lemma 1.1, (a) ⇒ (b), with $d = |S| + 1$, gives that $G_S$ is primitive on its orbits of points. [G], Section 6, item 1 (CITED; checked in `proof/02-gaps-check-B.md`, Section 8.1) needs (H1) and primitivity. For $S = \emptyset$, Lemma 3.26 needs no algebraicity. Both hold.
- $m \ge 2$: the induction hypothesis for the finite sets $S \cup \{z\}$ is the assumption of (CP). It also gives hypothesis (a) of Corollary 3.2 for $v'$. Lemma 1.1, (a) ⇒ (b), with $d = |S \cup P_l| + 1$, gives (b). (CP) gives (c). If $v' = 0$, then $v' \in \mathrm{Cog}_F(Q)$ trivially. So $v = (v - v') + v' \in \mathrm{Cog}_F(Q)$.
- Proposition 3.24 needs $\mathrm{BLin}_F(Q) = \mathrm{Cog}_F(Q)$ for $S = \emptyset$ and $1 \le m \le d$. This holds.
- Line 254 (not marked PROVED). [E2], Corollary 2.6 needs (H1), an invariant twin type at every point $x \notin S$, and MS$(S \cup \{x\}, m - 1)$ for every $x \notin S$. Under (B) the twin types come from [E2], Lemma 2.2 (a) and (c); under (Ram) from (a) and (b). The assumption of (CP) gives MS. Correct.

## 13. Remarks 3.4 and 3.5

**Remark 3.4. Verdict: correct (heuristic, not marked PROVED).**
- $\mathrm{tp}_Q(j, i)$ does not depend on $\mathbf a$, since $Q$ is one $G_S$-orbit.
- With unique positions, a partner $y$ of $z_l$ has the position $\mathrm{pos}(y)$ in every tuple of $v$, so the type of $(y, z_l)$ is $\mathrm{tp}_Q(\mathrm{pos}(y), i)$.
- By Lemma 3.32, the type over $S \cup P_l$ is given by the types of pairs. Line 261 writes "$(x, y)$ has the type $\mathrm{tp}_Q(\mathrm{pos}(y), i)$". By the definition on line 257, $\mathrm{tp}_Q(j, i)$ is the type of $(a_j, a_i)$, so the pair must be $(y, x)$ (nit N14). For ordered pairs this matters, for example for $<$.
- The "if and only if" for ages determined by triples holds: an embedding of the structure on $S \cup \bigcup_l P_l \cup \{x\}$ that extends the identity exists by Lemma 3.33 (1). Two-point substructures with $x$ are realised by $(y, z_l)$ or $(s, z_l)$.
- "The only conflicts come from pairs ... that are not partners of each other" is true as an inclusion. Some of these pairs give no conflict, for example two points of one $P_l$: then $z_l$ realises the triple.

**Remark 3.5. Verdict: error (citation); the logic is correct.**
- $\mathbb A_2$ is binary and has no algebraicity and (H2) up to length 2 ([R], Lemma 6.4, CITED). With Lemma 1.40 this is least supports up to length 2. The claim fails at $d = 2$ ([R], Theorem 6.6, CITED).
- The dichotomy is correct. If least supports held at every length and (CP) held, Corollary 3.3 would give $W = \widehat W$ for $d = 2$. By Lemma 1.1, $G_X$ is primitive for $|X| \le 1$. So an imprimitive $G_X$ needs $|X| \ge 2$.
- **Error.** Line 271 cites "[R], Proposition 3.3 (a)". `proof/04-refutation-nonfree.md` has no Proposition 3.3. Its Section 3 has Lemmas 3.1 to 3.4 only. The statement "in a local order, the set of the points with an arc to a given point contains no cyclic triangle" is [G], Proposition 3.3 (a) (`proof/02-gaps.md`, line 187). Repair: replace [R] by [G].
- "(CP) fails, for example because a cyclic triangle of partners admits no common point" is not proved. (CP) allows moves before the merge. A cyclic triangle in one vector does not show that (CP) fails. The sentence should say "a possible cause".
- Line 273 cites `proof/07-G1-binary.md`. This file does not exist (nit N15).

## 14. Section 0, item 7, Section 4 and Section 6: a sharper corollary

**Corollary R (PROVED).** Suppose that $\mathbb A$ has no algebraicity. Let $d \ge 1$. Suppose that $\mathbb A$ has least supports up to length $d - 1$ and not up to length $d$. Then, for every field $F$, some equivariant subspace $W \subseteq \mathrm{Lin}_F \binom{\mathbb A}{d}$ satisfies $W \ne \widehat W$.

*Proof.*
- By Lemma 1.1 for $d$, (b) ⇒ (a), condition (b) fails. So some finite set $X$ with at most $d - 1$ points has an $X$-orbit $R$ on which $G_X$ is not primitive.
- Suppose that $|X| \le d - 2$. Then $d \ge 2$. $\mathbb A$ has least supports up to length $d - 1 \ge 1$. By Lemma 1.1 for $d - 1$, (a) ⇒ (b), $G_X$ is primitive on $R$. This is a contradiction. So $|X| = d - 1$.
- Theorem 2.1 with $k = d$ gives $W$. ∎

*Use 1: the first OPEN item of Section 6 (line 304).* Let $m$ be the least length such that least supports up to length $m$ fail. By Corollary R the claim fails at degree $m$ itself. So the question is open only for lengths $m' > m$: does a failure at degree $m$ give a failure at degree $m'$? [L] says only "Theorem 2.1 gives a failure at some degree $k \le m$". The same sharpening applies to line 23.

*Use 2: "the hypothesis cannot be weakened" (lines 38 and 282).* Corollary 2.2 needs the conclusion $W = \widehat W$ at **all** degrees $d' \le d$. Conjectures 2.13 and 2.27 state the conclusion at **one** degree $d$. So Corollary 2.2 alone shows only this: a weakened hypothesis $H'_d$ that is inherited by smaller degrees ($H'_d \Rightarrow H'_{d'}$ for $d' \le d$), and under which the conjecture holds, implies least supports up to length $d$ under no algebraicity. For a general weakening, one needs that a failure at degree $k < d$ gives a failure at degree $d$. [L] does not prove this, and it is OPEN. Section 4, item 1, first bullet, has the correct form ("at all degrees $\le d$"). The third bullet and line 38 drop it. Corollary R gives the single-degree form for the weakening "least supports up to length $d - 1$": every structure with no algebraicity, least supports up to length $d - 1$ and not up to length $d$ fails the conclusion at degree $d$. Verdict: correct after repair (state the claim with "at all degrees $\le d$", or for the weakening "up to length $d - 1$" with Corollary R).

An illustration (with CITED inputs). $\mathbb A_4$ of [G], Proposition 5.4 has (H1) and (H2) for the lengths 1 and 2, and (H2) fails for length 3 ([G], Proposition 5.4 (a) and (e), CITED; not checked by any check report). By Corollary R, $\mathbb A_4$ also fails the conclusion at degree 3, by an imprimitive $G_X$ with $|X| = 2$. This agrees with [G], Section 6, item 5, which finds the obstruction in the subgroup of index 2.

*Section 4, item 1, third bullet: the convexly ordered equivalence relation.* The claims are correct, but [L] gives no source. `proof/02-gaps-check-B.md`, Section 7.2 checks the structure $\mathbb Q \times \mathbb Q$ with the lexicographic order and "equal first coordinates": it is Ramsey (KPT, Corollary 6.8), it has no algebraicity, and the conclusion fails for $d = 1$. Remark 2.18 of the note gives the argument for the failure. Note that the structure of Example 2.17 (generic order, dense classes) is not this structure. For $n = \omega$ it does not satisfy the hypothesis of [Eva26, Theorem 2.8], by KPT, Theorem 6.4 (Remark 2.21 of the note).

*Section 4, items 2 to 4.* Item 2 is correct (Corollary 2.2 under no algebraicity; Corollary 2.3; Theorem 3.1 also needs (B) or (Ram)). Item 3 is a heuristic. "$T_3$ ... satisfies the claim ([G], Theorem 4.6)": the claim is [G], Corollary 4.8, which uses Theorem 4.6; both are unchecked. Line 288 cites `proof/06-check-unchecked.md`, which does not exist (nit N16). $\mathbb A_2$ is not Ramsey by [G], Corollary 5.2 (d), which `proof/02-gaps-check-B.md` checks. Item 4 is correct.

*Section 0, item 6, last bullet (line 36).* "Gap G1 is exactly this consistency problem" is informal. G1 in [G], Section 8 assumes Ramsey and (H2) up to $d$ with $|S| + m \le d$. The reduction of Corollary 3.3 needs least supports at every length (Section 4, item 4 of [L] says this). So (CP) is the stronger form of G1 under the hypotheses of Corollary 3.3 (nit N11).

## 15. Statement numbers

Every number that [L] cites agrees with `aux/experiment.aux` at f2d20da: Definition 1.37, Definition 1.39, Lemma 1.40, Convention 2.8, Definition 2.11, Conjecture 2.13, Remark 2.15, Example 2.17, Remark 2.23, Remark 2.24, Conjecture 2.27, Remark 2.28, Lemma 3.13, Lemma 3.16, Convention 3.18, Lemma 3.19, Proposition 3.24, Theorem 3.25, Lemma 3.26, Corollary 3.27, Definition 3.30, Lemma 3.38, Lemma 3.42, Lemma 3.44, Lemma 3.47, Lemma 3.50, Lemma 3.58, Corollary 3.68, Remark 3.69. The quoted texts (Remark 3.69 (4), Remark 2.28 (1), [G], Section 8) agree with the sources.

## 16. Nits

- N1 (line 6). $\delta_i$ is defined in Convention 3.2 (8), in §3.1, not in §3.3.
- N2 (line 20). "It needs no algebraicity" can be read as "it needs the hypothesis 'no algebraicity'". Write "The proof does not use the hypothesis of no algebraicity."
- N3 (line 52). The reason "$g$ preserves $<$" is not needed. A tuple equality holds entry by entry.
- N4 (lines 109 to 110). $z$ is chosen in the proof of Lemma 1.1 and again in Theorem 2.1. The choice does not matter (Section 2, step 1).
- N5 (line 114). The letter $g$ names an automorphism in Section 1 and a vector in Theorem 2.1.
- N6 (line 139). "The proof is the proof of" should be "is close to the proof of" (Section 6).
- N7 (line 140). "But $W$ does not" holds for $z'' \not\sim z$ only.
- N8 (line 163). The sources for no algebraicity in Corollary 2.3 (2) and (3) are missing (repaired in Section 8).
- N9 (line 168). "By proofs": the Ramsey property is CITED, not proved, in the note. This agrees with the usage of Remark 3.69 (5).
- N10 (lines 196, 222). "(H1)" is not defined in [L]. It is no algebraicity ([G], Section 4.1).
- N11 (line 36). "Exactly" is informal (Section 14).
- N12 (line 205). Non-emptiness of $q(D)$ is part of Definition 2.1 of [E2], not of (t1).
- N13 (line 217). The chain gives twin pairs in one of the two orders (Section 10).
- N14 (line 261). The pair $(x, y)$ should be $(y, x)$.
- N15 (line 273). `proof/07-G1-binary.md` does not exist.
- N16 (line 288). `proof/06-check-unchecked.md` does not exist.
- N17 (line 271). Wrong citation (Section 13). I list it here also, because it is a reference error.

## 17. What I did not check

- [E2], Lemma 2.2, Lemma 2.3, Theorem 2.4 and Corollary 2.7: I read the proofs and compared the hypotheses with the uses in [L]. For the full check I rely on `proof/03-example-G2-check.md`.
- [G], Section 6, item 1: I rely on `proof/02-gaps-check-B.md`, Section 8.1.
- The cited theorems of [YBK26], [Pon26], KPT and EV: statements only, through [T] and the note.
- The proofs of Theorems 3.48, 3.53, 3.67 and Corollary 3.68 of the note.
- [R], Lemma 6.4 and Theorem 6.6 ($\mathbb A_2$), and [G], Proposition 5.4 ($\mathbb A_4$): CITED only.
- Whether the twin pair relation over $S$ is symmetric in general. [L] does not need it.
- The heuristic parts: Remark 3.4, the "for example" of Remark 3.5, Section 4, item 3.
- I did not run the crate, and I did not compile the note. I used `aux/experiment.aux`.
