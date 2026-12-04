# 06. Least supports are necessary, and slice replacement without twins

This report belongs to the work on `experiment.tex`. Statement numbers of the note refer to the version on `main` at commit f2d20da (for example, Conjecture 2.13 = `conj:local-coefficients`, Conjecture 2.27 = `conj:ramsey`, Theorem 3.25 = `thm:criterion`).

- [T] is `proof/01-technique.md`. [G] is `proof/02-gaps.md`. [E2] is `proof/03-example-G2.md`. [R] is `proof/04-refutation-nonfree.md`. [F] is `proof/05-refutation-ramsey.md`.
- Names from the note: duo orbit, cog, $\mathrm{BLin}_F(Q)$, $\mathrm{Cog}_F(Q)$, $\delta_i$ (§3.1); slice, partners, $I_y$, twin pair (§3.3); $\widehat W$ (Convention 3.18 (3)).
- (H1) means: $\mathbb A$ has no algebraicity (Definition 1.26 of the note).
- Names from [E2], Section 2: twin type, $q(D)$, (t1), (t2), (t3), $q_x$.

**Status marks.** PROVED: this report gives a complete argument. CITED: the statement is in the note or in a report, at the place given. OPEN: not known to me.

**Setting.** $\mathbb A$ is a countable homogeneous structure in a finite relational language, with a linear order $<$ (Convention 2.8 of the note). $G = \mathrm{Aut}(\mathbb A)$. For a finite set $X$, $G_X$ is the pointwise stabiliser of $X$. For $z \notin X$, the *$X$-orbit of $z$* is $G_X z$. The group $G_X$ is *primitive* on an orbit $R$ if every $G_X$-invariant equivalence relation on $R$ is equality or $R \times R$.

---

## 0. Result

1. **Least supports are a condition on points (Lemma 1.1, PROVED).** Suppose that $\mathbb A$ has no algebraicity, and let $d \ge 1$. Then the following are equivalent:
   - $\mathbb A$ has least supports up to length $d$;
   - for every set $X$ with at most $d - 1$ points, $G_X$ is primitive on each $X$-orbit of points.
2. **An imprimitive stabiliser gives a counterexample (Theorem 2.1, PROVED).** Let $X$ be a finite set with $k - 1$ points. Suppose that $G_X$ is not primitive on some $X$-orbit of points. Then, for every field $F$, some equivariant subspace $W \subseteq \mathrm{Lin}_F \binom{\mathbb A}{k}$ satisfies $W \ne \widehat W$. The proof gives $W$ and a vector of $\widehat W \setminus W$ explicitly. The proof does not use the hypothesis of no algebraicity.
3. **Least supports are necessary (Corollary 2.2, PROVED).** Suppose that $\mathbb A$ has no algebraicity, and suppose that $W = \widehat W$ for every equivariant $W \subseteq \mathrm{Lin}_F \binom{\mathbb A}{d}$, for every $d \le d_0$. Then $\mathbb A$ has least supports up to length $d_0$.
   - This extends the implication (c) ⇒ (a) of Corollary 3.27 from $d_0 = 1$ to every $d_0$.
   - It answers the open question of [G], Section 6, item 6, and Section 8 ("Does a failure of (H2) for length m >= 2 always give a failure of the claim?"). The answer is yes. Let $\ell$ be the least length at which least supports fail. Then the claim fails at degree $\ell$ (Corollary 2.2a). This result is from the check `proof/06-least-supports-check.md`.
4. **Consequences (Corollary 2.3, PROVED from CITED theorems).** The following structures have least supports at every length:
   - the four structures of Corollary 3.68;
   - the structures of [YBK26, Theorem 7.3];
   - the structures of [Pon26, Theorem 6.1], if that preprint is correct.

   This closes the open point of Remark 3.69 (4). The length-3 runs of `src/primitive.rs` become cross-checks.
5. **Slice replacement without twins (Theorem 3.1, PROVED from CITED lemmas).** Suppose that $\mathbb A$ has no algebraicity and that $\mathbb A$ is binary or has a Ramsey age. Let $z$, $S$, $P$ and $w \in \mathrm{Cog}_F(\Theta_z)$ be as in Theorem 2.4 of [E2]. Suppose that $G_{S \cup P}$ is primitive on the $(S \cup P)$-orbit of $z$. Then $I_z(w) - I_{z'}(w) \in \mathrm{Cog}_F(Q)$ for **every** point $z'$ with the type of $z$ over $S \cup P$.
   - No twin condition on $(z, z')$ is needed.
   - For binary structures, the Ramsey property is not used.
   - With least supports at every length, the hypothesis on primitivity holds for every $S$ and $P$ (Lemma 1.1). So the gaps G2 and G3 of [G] are closed under this hypothesis.
6. **G1 becomes a consistency problem (Corollaries 3.2 and 3.3, PROVED).** Under the hypotheses of item 5 and least supports at every length, the main step follows by induction from one condition. After some moves of item 5, the atoms $z_1, \dots, z_n$ at one position $i$ have a *common point* $z^*$: a point with the type of $z_l$ over $S \cup P_l$ for every $l$, where $P_l$ is the set of partners of $z_l$.
   - In a binary structure with unique positions, this asks for one one-point extension (Remark 3.4).
   - Under these hypotheses, gap G1 reduces to this consistency problem. It stays OPEN in general.
7. **Consequences for the conjectures (Section 4).**
   - The hypothesis on least supports in Conjectures 2.13 and 2.27 is necessary in the following sense. If least supports first fail at length $\ell \le d$, then the conclusion fails at degree $\ell$ (Corollary 2.2a). Whether it then also fails at degree $d$ is OPEN.
   - A version of the conjecture for every $d$ must assume least supports at every length.
   - For binary structures, the Ramsey property can only enter through the consistency problem of item 6.

---

## 1. Least supports and primitive stabilisers

**Notation 1.1a.** Let $O$ be the orbit of a tuple in $\binom{\mathbb A}{k}$, and let $j \in \{1, \dots, k\}$. For $\mathbf a \in O$, the tuple $\mathbf a \circ \delta_j$ is $\mathbf a$ without the entry at position $j$. Let $O' = \{\mathbf a \circ \delta_j \mid \mathbf a \in O\}$. For $\mathbf c \in O'$ and a point $y$, $I_y(\mathbf c)$ is the tuple with $y$ inserted at position $j$. The *fibre* of $\mathbf c$ is
$$R(\mathbf c) = \{\, y \mid I_y(\mathbf c) \in O \,\}.$$
Every tuple of $O$ lies in exactly one set $\{I_y(\mathbf c) \mid y \in R(\mathbf c)\}$, namely for $\mathbf c = \mathbf a \circ \delta_j$.

**Fact 1.1b (PROVED).** Let $\mathbf a \in O$, let $\mathbf c = \mathbf a \circ \delta_j$, and let $X$ be the set of entries of $\mathbf c$. Then $R(\mathbf c) = G_X a_j$, the $X$-orbit of $a_j$.

*Proof.* Let $y \in R(\mathbf c)$. Then $I_y(\mathbf c) \in O$, so some $g \in G$ maps $\mathbf a$ to $I_y(\mathbf c)$. The automorphism $g$ preserves $<$. So it maps the entry at each position of $\mathbf a$ to the entry at the same position of $I_y(\mathbf c)$. Hence $g$ fixes every point of $X$, and $g(a_j) = y$. So $y \in G_X a_j$. Conversely, let $g \in G_X$. Then $g(\mathbf a) = I_{g(a_j)}(\mathbf c)$, and this tuple is in $O$. So $g(a_j) \in R(\mathbf c)$. ∎

### Lemma 1.1 (least supports and primitive stabilisers) — PROVED

Suppose that $\mathbb A$ has no algebraicity. Let $d \ge 1$. The following are equivalent:
- (a) $\mathbb A$ has least supports up to length $d$;
- (b) for every set $X$ with at most $d - 1$ points, $G_X$ is primitive on each $X$-orbit of points.

*Proof of (a) ⇒ (b).* The proof turns an imprimitivity system into an equivalence relation on an orbit of tuples.
- Let $X$ have $k - 1 \le d - 1$ points, and let $R$ be an $X$-orbit of points. Let $\sim$ be a $G_X$-invariant equivalence relation on $R$ that is not equality and not $R \times R$.
- Take $z \in R$. Let $\mathbf a$ be the increasing tuple of the points of $X \cup \{z\}$, let $O$ be its orbit, and let $j$ be the position of $z$ in $\mathbf a$. Let $\mathbf c_0 = \mathbf a \circ \delta_j$. By Fact 1.1b, $R(\mathbf c_0) = R$.
- For $\mathbf c = g(\mathbf c_0)$ with $g \in G$, let $\sim_{\mathbf c}$ be the image of $\sim$ under $g$. It is an equivalence relation on $g(R) = R(\mathbf c)$.
  - It does not depend on $g$. If $g(\mathbf c_0) = g'(\mathbf c_0)$, then $g^{-1} g'$ fixes every point of $X$, and it preserves $\sim$.
  - By construction, $h(\sim_{\mathbf c}) = \sim_{h(\mathbf c)}$ for every $h \in G$.
- For $\mathbf b, \mathbf b' \in O$, let $\mathbf b \mathrel E \mathbf b'$ if $\mathbf b \circ \delta_j = \mathbf b' \circ \delta_j = \mathbf c$ and $b_j \sim_{\mathbf c} b'_j$. Then $E$ is an equivalence relation on $O$, and it is invariant.
- Suppose that $E$ is $J$-equality for a set $J$.
  - Since $\sim$ is not equality, some $E$-related tuples differ at position $j$. So $j \notin J$.
  - Then every two tuples of $O$ that agree outside position $j$ are $J$-equal, so they are $E$-related. Hence $\sim_{\mathbf c_0}$, which is $\sim$, is $R \times R$. This is false.
- So $E$ is not $J$-equality for any $J$. Hence $\mathbb A$ does not have only coordinate equivalences up to length $k \le d$. By Lemma 1.40 (1), $\mathbb A$ does not have least supports up to length $d$. ∎

*Proof of (b) ⇒ (a).* This is [F], Lemma 2.2. I checked its proof and give it here in full. By Lemma 1.40 (2), it is enough to show that $\mathbb A$ has only coordinate equivalences up to length $d$. The proof is an induction on the length $m \le d$.
- For $m = 0$, the orbit has one element.
- For $m = 1$, the claim is (b) for $X = \emptyset$: equality is $\{1\}$-equality, and $Q \times Q$ is $\emptyset$-equality.
- Let $2 \le m \le d$. Let $O$ be the orbit of a tuple in $\binom{\mathbb A}{m}$, and let $E$ be an invariant equivalence relation on $O$. If $E$ is equality, it is $\{1, \dots, m\}$-equality. Otherwise, take $(\mathbf a, \mathbf b) \in E$ with $\mathbf a \ne \mathbf b$.

*Step 1: a related pair that differs at exactly one position.*
- Some entry of $\mathbf a$ is not an entry of $\mathbf b$, or some entry of $\mathbf b$ is not an entry of $\mathbf a$. Otherwise the two tuples have the same set of entries, and both are increasing, so $\mathbf a = \mathbf b$. By symmetry, let $a_j$ not be an entry of $\mathbf b$.
- Let $Y$ be the set of the entries of $\mathbf b$ and the entries $a_i$ with $i \ne j$. Then $a_j \notin Y$. Since $\mathbb A$ has no algebraicity, some $g \in G_Y$ moves $a_j$.
- Then $g(\mathbf a) \mathrel E g(\mathbf b) = \mathbf b \mathrel E \mathbf a$. So $g(\mathbf a) \mathrel E \mathbf a$, and $g(\mathbf a)$ differs from $\mathbf a$ exactly at position $j$.

*Step 2: position $j$ is free.*
- Use Notation 1.1a for $O$ and $j$. For $\mathbf c \in O'$, call $y, y' \in R(\mathbf c)$ related if $I_y(\mathbf c) \mathrel E I_{y'}(\mathbf c)$. This is a $G_X$-invariant equivalence relation on $R(\mathbf c)$, where $X$ is the set of entries of $\mathbf c$.
- By Fact 1.1b, $R(\mathbf c)$ is an $X$-orbit, and $X$ has $m - 1 \le d - 1$ points.
- By Step 1, the relation is not equality for $\mathbf c = \mathbf a \circ \delta_j$. The set $O'$ is one orbit, and the relations for different $\mathbf c$ are images of each other. So the relation is not equality for any $\mathbf c$.
- By (b), it is $R(\mathbf c) \times R(\mathbf c)$. So any two tuples of $O$ that agree outside position $j$ are $E$-related.

*Step 3: induction.*
- For $\mathbf c, \mathbf c' \in O'$, let $\mathbf c \mathrel{E'} \mathbf c'$ if some $\mathbf b \in O$ with $\mathbf b \circ \delta_j = \mathbf c$ is $E$-related to some $\mathbf b' \in O$ with $\mathbf b' \circ \delta_j = \mathbf c'$. By Step 2, then every such $\mathbf b$ is $E$-related to every such $\mathbf b'$.
- So $E'$ is an invariant equivalence relation on the orbit $O'$ of tuples of length $m - 1$.
- By the induction hypothesis, $E'$ is $J'$-equality for a set $J'$ of positions of $O'$. Let $J$ be the corresponding set of positions of $O$, which does not contain $j$. Then $E$ is $J$-equality. ∎

**Remark 1.2.**
- The proof of (a) ⇒ (b) does not use no algebraicity.
- Part (a) ⇒ (b) is also [T], Lemma 5.1, for orbits of points.
- Under no algebraicity, Lemma 1.1 gives this criterion: $\mathbb A$ has least supports at every length if and only if $G_X$ is primitive on each $X$-orbit of points for every finite set $X$.

---

## 2. Least supports are necessary

### Theorem 2.1 (an imprimitive stabiliser gives a counterexample) — PROVED

Let $X$ be a finite set with $k - 1$ points, let $R$ be an $X$-orbit of points, and let $\sim$ be a $G_X$-invariant equivalence relation on $R$ that is not equality and not $R \times R$. Let $F$ be a field. Then there is an equivariant subspace $W \subseteq \mathrm{Lin}_F \binom{\mathbb A}{k}$ with $W \neq \widehat W$.

*Proof.* The proof copies Example 2.17 of the note into the fibres of an orbit of $k$-tuples.

*The data.*
- Define $z$, $O$, $j$, $\mathbf c_0$, the fibres $R(\mathbf c)$ and the relations $\sim_{\mathbf c}$ as in the proof of Lemma 1.1, (a) ⇒ (b). So $z \in R$, $R(\mathbf c_0) = R$, and $h(\sim_{\mathbf c}) = \sim_{h(\mathbf c)}$ for $h \in G$.
- The group $G_X$ is transitive on $R$ and preserves $\sim$, so it maps the class of $z$ onto every other class. Since $\sim$ is not equality, the class of $z$ has a point $z' \ne z$. Since $\sim$ is not $R \times R$, the class of $z$ is not $R$, so there is a point $z'' \in R$ with $z'' \not\sim z$.
- Let $\mathbf t = I_z(\mathbf c_0)$, $\mathbf t' = I_{z'}(\mathbf c_0)$ and $\mathbf t'' = I_{z''}(\mathbf c_0)$. These tuples are in $O$.

*The subspaces.*
- Let $f = \mathbf t - \mathbf t'$, and let $W$ be the equivariant subspace generated by $f$.
- Let $U$ be the set of all $v \in \mathrm{Lin}_F \binom{\mathbb A}{k}$ with the following two properties:
  - $v(\mathbf b) = 0$ for every $\mathbf b \notin O$;
  - $\sum_{y \in C} v(I_y(\mathbf c)) = 0$ for every $\mathbf c \in O'$ and every class $C$ of $\sim_{\mathbf c}$.

  The sums are finite, since $v$ has finite support.
- $U$ is a linear subspace. It is equivariant: $h \in G$ maps $O$ to $O$, the fibre of $\mathbf c$ to the fibre of $h(\mathbf c)$, and the classes of $\sim_{\mathbf c}$ to the classes of $\sim_{h(\mathbf c)}$.
- $f \in U$: the support of $f$ lies in the fibre of $\mathbf c_0$, and $z$ and $z'$ lie in one class. So $W \subseteq U$.
- Let $u = \mathbf t - \mathbf t''$. Then $u \notin U$: the class of $z$ in $\sim_{\mathbf c_0}$ has the sum $1$, since $z''$ is not in it. So $u \notin W$.

*The vector $u$ is in $\widehat W$.* We compute the local coefficients of $u$ (Definition 2.11). Let $0 \le m \le k$, let $Q$ be the orbit of a tuple in $\binom{\mathbb A}{m}$, let $\mathbf b \in Q$, and let $(O_1, \iota) \in I_k(Q)$.
- If $O_1 \ne O$, then $u_{O_1, \iota}(\mathbf b) = 0$, since $u$ is $0$ outside $O$.
- For $O_1 = O$: $u_{O, \iota}(\mathbf b) = [\mathbf t \circ \iota = \mathbf b] - [\mathbf t'' \circ \iota = \mathbf b]$. Here $[\cdot]$ is $1$ if the condition holds and $0$ otherwise. There are four cases.
  1. Neither $z$ nor $z''$ is an entry of $\mathbf b$. If $\mathbf t \circ \iota = \mathbf b$, then $j$ is not in the image of $\iota$. Then $\mathbf t'' \circ \iota = \mathbf t \circ \iota$, since $\mathbf t$ and $\mathbf t''$ agree outside position $j$. The same holds with $\mathbf t$ and $\mathbf t''$ exchanged. So $u{\restriction_Q}(\mathbf b) = 0$. This includes the case $m = 0$.
  2. $z$ and $z''$ are both entries of $\mathbf b$. No tuple $\mathbf t \circ \iota$ or $\mathbf t'' \circ \iota$ contains both points. So $u{\restriction_Q}(\mathbf b) = 0$.
  3. $z$ is an entry of $\mathbf b$, and $z''$ is not. Then $\mathbf t'' \circ \iota \ne \mathbf b$ for every $\iota$. So $u{\restriction_Q}(\mathbf b)$ has the entry $[\mathbf t \circ \iota = \mathbf b]$ at $(O, \iota)$ and $0$ elsewhere. The point $z$ is not an entry of $\mathbf t'$, so $f{\restriction_Q}(\mathbf b)$ has the same entries. Hence $u{\restriction_Q}(\mathbf b) = f{\restriction_Q}(\mathbf b) \in E_Q$.
  4. $z''$ is an entry of $\mathbf b$, and $z$ is not.
     - Since $R$ is an $X$-orbit, some $\pi \in G_X$ maps $z$ to $z''$. Then $\pi(f) = \mathbf t'' - I_{\pi(z')}(\mathbf c_0)$, and $\pi(f) \in W$.
     - The point $\pi(z')$ is different from $z''$, since $z' \ne z$. So $z''$ is not an entry of $I_{\pi(z')}(\mathbf c_0)$.
     - As in case 3, $u{\restriction_Q}(\mathbf b) = -\pi(f){\restriction_Q}(\mathbf b)$.
     - $E_Q$ is a linear subspace, by Lemma 3.19 (2). So $u{\restriction_Q}(\mathbf b) \in E_Q$.

In all cases $u{\restriction_Q}(\mathbf b) \in E_Q$. So $u \in \widehat W \setminus W$. ∎

**Remark 2.1a.**
- For $X = \emptyset$ and $k = 1$, the proof is the proof of Lemma 3.26, direction "only if", and of Example 2.17.
- The proof shows $\mathbf t - \mathbf t'' \in \widehat W$ for every $z'' \in R$. For $z'' \not\sim z$, this vector is not in $W$.

### Corollary 2.2 (least supports are necessary) — PROVED

Suppose that $\mathbb A$ has no algebraicity. Let $d_0 \ge 1$ and let $F$ be a field. Suppose that $W = \widehat W$ for every $d \le d_0$ and every equivariant subspace $W \subseteq \mathrm{Lin}_F \binom{\mathbb A}{d}$. Then $\mathbb A$ has least supports up to length $d_0$.

*Proof.*
- Let $X$ have at most $d_0 - 1$ points. If $G_X$ were not primitive on some $X$-orbit of points, then Theorem 2.1 would give a $W$ with $W \ne \widehat W$ in degree $|X| + 1 \le d_0$. So (b) of Lemma 1.1 holds for $d = d_0$.
- By Lemma 1.1, $\mathbb A$ has least supports up to length $d_0$. ∎

By Theorem 3.25 of the note, the hypothesis of Corollary 2.2 is equivalent to $\mathrm{BLin}_F(Q) = \mathrm{Cog}_F(Q)$ for all orbits $Q$ of tuples of length $1, \dots, d_0$. So:

> Under no algebraicity: if every balanced vector of every orbit of length at most $d_0$ is a linear combination of cogs, then $\mathbb A$ has least supports up to length $d_0$.

### Corollary 2.2a (the least failing length) — PROVED in `proof/06-least-supports-check.md`

Suppose that $\mathbb A$ has no algebraicity. Let $d \ge 1$. Suppose that $\mathbb A$ has least supports up to length $d - 1$, and not up to length $d$. Then, for every field $F$, some equivariant subspace $W \subseteq \mathrm{Lin}_F \binom{\mathbb A}{d}$ satisfies $W \ne \widehat W$.

*Proof.*
- Least supports up to length $0$ always hold, since the only orbit of tuples of length $0$ has one element.
- If $d \ge 2$, Lemma 1.1 for $d - 1$ shows that $G_X$ is primitive on its orbits of points for every $X$ with at most $d - 2$ points.
- Lemma 1.1 for $d$ shows that some $G_X$ with at most $d - 1$ points is not primitive on some $X$-orbit of points. So $|X| = d - 1$.
- Theorem 2.1 with $k = d$ gives $W$. ∎

### Corollary 2.3 (structures with least supports at every length) — PROVED from CITED theorems

The following structures have least supports at every length:
1. the universal homogeneous permutation, the generic partial order with a linear extension, $\mathbb U$, and $\mathbb U_n$ for $n \ge 3$;
2. the structures of [YBK26, Theorem 7.3];
3. the structures of [Pon26, Theorem 6.1], if that preprint is correct;
4. T3, the generic partial order with an independent generic linear order. This structure is not Ramsey.

*Proof.*
- The structures in (1) have no algebraicity: Lemma 3.47 (1), Lemma 3.50 (1) and Lemma 3.58 (1) of the note (labels `lem:permutation-facts`, `lem:poset-facts`, `lem:metric-facts`). By Corollary 3.68, they satisfy $W = \widehat W$ for every $d$.
- The structures in (2) and (3) are generic linear orders added to the limits of free amalgamation classes. They have strong amalgamation: amalgamate the reducts freely, and extend the two linear orders to a common linear order ([R], Lemma 3.1). By Theorem 1.28 of the note, they have no algebraicity. [T], line 276, says the same.
- The structures in (2) satisfy $W = \widehat W$ for every $d$ by [YBK26, Theorem 8.14] (Remark 2.15 of the note). Remark 2.15 notes that YBK state the theorem for one orbit at a time. This does no harm here: the subspace $W$ of Theorem 2.1 lies in $\mathrm{Lin}_F O$ for one orbit $O$.
- The structures in (3) satisfy $W = \widehat W$ for every $d$ by [Pon26, Theorem 6.1].
- T3 has no algebraicity and satisfies $W = \widehat W$ for every $d$, by [G], Section 4.6 and Corollary 4.8. `proof/06-check-unchecked.md` checks both, and repairs Corollary 4.8 in one line.
- Apply Corollary 2.2 for every $d_0$. ∎

Consequences:
- Remark 3.69 (4) says: "We know no proof for lengths 2 and more." Corollary 2.3 gives this proof. So the four structures satisfy all hypotheses of Conjecture 2.27, for every $d$, by proofs.
- The structures `graph`, `triangle-free`, `tournament`, `partial-order` and `hypergraph` of the crate have least supports at every length:
  - `graph` and `triangle-free` by (2);
  - `tournament` because it has the same automorphisms as `graph` (Remark 2.23);
  - `partial-order` by (1);
  - `hypergraph` by (3).

  The runs of `primitive THEORY 3` (README of the crate, "not done") must therefore print `true` for length 3. They are now cross-checks of these proofs.

---

## 3. Slice replacement without twins

**Notation.** Let $S$ be finite, let $Q$ be an $S$-orbit of length $m \ge 2$, let $i$ be a position, and let $z = a_i$ for some $\mathbf a \in Q$. Let $\Theta_z = \{\mathbf a \circ \delta_i \mid \mathbf a \in Q,\ a_i = z\}$. It is an $(S \cup \{z\})$-orbit of length $m - 1$ (Lemma 3.38 (1), label `lem:slice`). Cogs of $\Theta_z$ are taken with respect to $S \cup \{z\}$.

### Theorem 3.1 (slice replacement without twins) — PROVED, with [E2] Lemma 2.2, Theorem 2.4 and Corollary 2.7 CITED

Suppose that $\mathbb A$ has no algebraicity, and that one of the following holds:
- (B) every relation of $\mathbb A$ has arity at most 2;
- (Ram) the age of $\mathbb A$ is a Ramsey class.

Let $w \in \mathrm{Cog}_F(\Theta_z)$, and let $P$ be a finite set that contains the atoms of $w$ and not $z$. Let $R$ be the $(S \cup P)$-orbit of $z$, and suppose that $G_{S \cup P}$ is primitive on $R$. Then, for every $z' \in R$:
- $I_{z'}(\mathbf t) \in Q$ for every tuple $\mathbf t$ with $w(\mathbf t) \ne 0$;
- $I_z(w) - I_{z'}(w) \in \mathrm{Cog}_F(Q)$.

*Proof.* The proof joins $z$ to $z'$ by a chain of generic twins.

*Step 1: an invariant twin type.* There is a $G_{S \cup \{z\}}$-invariant twin type $q$ of $z$.
- Under (H1) (no algebraicity), $z$ has a twin type, by [E2], Lemma 2.2 (a). That lemma uses the duo orbits of Lemma 3.16 of the note.
- Under (B), every twin type of $z$ is $G_z$-invariant, by [E2], Lemma 2.2 (c). So it is $G_{S \cup \{z\}}$-invariant.
- Under (Ram), [E2], Lemma 2.2 (b), with $X = S \cup \{z\}$, gives a $G_{S \cup \{z\}}$-invariant twin type.

*Step 2: the family $q_x$.* For $x = g(z)$ with $g \in G_S$, let $q_x(D) = g(q(g^{-1}(D)))$. This does not depend on $g$, and $q_x$ is a $G_{S \cup \{x\}}$-invariant twin type of $x$ ([E2], remark after Definition 2.1). For $h \in G_S$ and every finite $D$, $h(q_x(D)) = q_{h(x)}(h(D))$, since $h(q_x(D)) = hg(q((hg)^{-1}(h D)))$ and $h(x) = hg(z)$.

*Step 3: a relation on $R$.* For $x, x' \in R$, let $x \mathrel\rho x'$ if $x' \in q_x(S \cup P \cup \{x\})$.
- *$\rho$ is $G_{S \cup P}$-invariant.* Let $h \in G_{S \cup P}$ and $x \mathrel\rho x'$. By Step 2, $h(x') \in q_{h(x)}(h(S \cup P \cup \{x\})) = q_{h(x)}(S \cup P \cup \{h(x)\})$. So $h(x) \mathrel\rho h(x')$.
- *$\rho \subseteq R \times R$.* By (t2), a point $x' \in q_x(S \cup P \cup \{x\})$ is the image of $x$ under an automorphism that fixes $S \cup P$ pointwise. So $x' \in R$.
- *$\rho$ is not empty, and $\rho$ is not contained in equality.* The set $q_z(S \cup P \cup \{z\})$ is not empty, by Definition 2.1 of [E2]. Its points are outside $S \cup P \cup \{z\}$, by (t2).

*Step 4: chains.*
- Let $\approx$ be the smallest equivalence relation on $R$ that contains $\rho$. It is $G_{S \cup P}$-invariant, and it is not equality. Since $G_{S \cup P}$ is primitive on $R$, the relation $\approx$ is $R \times R$.
- So for $z' \in R$ there are points $z = z_0, z_1, \dots, z_n = z'$ in $R$ with $z_k \mathrel\rho z_{k+1}$ or $z_{k+1} \mathrel\rho z_k$ for every $k$.
- These are the conditions (c1) and (c2) of [E2], Corollary 2.7, with $q_z = q$. That corollary gives $I_z(w) - I_{z'}(w) \in \mathrm{Cog}_F(Q)$.

*The tuples are in $Q$.* Some $h \in G_{S \cup P}$ maps $z$ to $z'$. It fixes the entries of every tuple $\mathbf t$ of $w$, so it maps $I_z(\mathbf t) \in Q$ to $I_{z'}(\mathbf t)$. Since $h \in G_S$, the tuple $I_{z'}(\mathbf t)$ is in $Q$. ∎

**Remark 3.1a (what changes).**
- Lemma 3.42 of the note and [E2], Corollary 2.5, require (i): $z'$ copies $z$ over $S \cup P$. They also require (ii): $(z, z')$ is a twin pair over $S$.
- Theorem 3.1 drops (ii). It replaces (ii) by primitivity of $G_{S \cup P}$ on $R$.
- With least supports at every length, primitivity holds for every finite $S \cup P$ (Lemma 1.1). Then gap G2 of [G] is closed for every arity under (Ram), and gap G3 is closed. For G3, the chain of Step 4 is a chain of generic twin pairs, each in one of the two orders. This suffices for slice replacement, since $I_z(w) - I_{z'}(w) \in \mathrm{Cog}_F(Q)$ if and only if $I_{z'}(w) - I_z(w) \in \mathrm{Cog}_F(Q)$.
- [E2], Remark 2.10, observes the same argument for $|S \cup P| + 1 \le d$. It calls large $P$ the remaining gap G3. Lemma 1.1 removes the bound, at the price of least supports at every length.

### Corollary 3.2 (merging with a common point) — PROVED

Let $\mathbb A$ satisfy the hypotheses of Theorem 3.1 ((H1), and (B) or (Ram)). Let $Q$ be an $S$-orbit of length $m \ge 2$, let $v \in \mathrm{BLin}_F(Q)$, and let $i$ be a position. Let $z_1, \dots, z_n$ be the atoms of $v$ at position $i$, let $w_l$ be the slice of $v$ at $(i, z_l)$, and let $P_l$ be the set of partners of $z_l$. Suppose:
- (a) $\mathrm{BLin}_F(Q') = \mathrm{Cog}_F(Q')$ for every $l$ and every $(S \cup \{z_l\})$-orbit $Q'$ of length $m - 1$;
- (b) $G_{S \cup P_l}$ is primitive on the $(S \cup P_l)$-orbit of $z_l$, for every $l$;
- (c) there is a point $z^*$ that has the type of $z_l$ over $S \cup P_l$ for every $l$.

Then $v \in \mathrm{Cog}_F(Q)$.

*Proof.* The proof is the proof of Lemma 3.44, with Theorem 3.1 in place of Lemma 3.42.

*We may assume that $z^*$ is not an atom of $v$.*
- For every $k$, by (c), some $h \in G_{S \cup P_k}$ maps $z_k$ to $z^*$. The point $z_k$ is not in $S$, and $z_k \notin P_k$ by Lemma 3.38 (2). So $z^* = h(z_k) \notin S \cup P_k$.
- So $z^* \notin S \cup \bigcup_k P_k$. By no algebraicity, some $g \in G_{S \cup \bigcup_k P_k}$ maps $z^*$ outside the finite set of atoms of $v$. The point $g(z^*)$ still satisfies (c).

*The replacements.*
- By Lemma 3.38, $w_l \in \mathrm{BLin}_F(\Theta_{z_l})$. By (a), $w_l \in \mathrm{Cog}_F(\Theta_{z_l})$.
- Let $v_0 = v$ and $v_l = v_{l-1} - I_{z_l}(w_l) + I_{z^*}(w_l)$. Since $z^*$ is not an atom of $v$, the slice of $v_{l-1}$ at $(i, z_l)$ is $w_l$.
- By (b), (c) and Theorem 3.1, applied with $P = P_l$ and $z' = z^*$, we get $v_{l-1} - v_l \in \mathrm{Cog}_F(Q)$, and $v_l \in \mathrm{Lin}_F Q$. Each $v_l$ is balanced, because $v$ is balanced and the cogs are balanced (Lemma 3.13, label `lem:cogs`).
- The vector $v_n = I_{z^*}(w_1 + \dots + w_n)$ is balanced, and it has the single atom $z^*$ at position $i$. So $v_n(I_{z^*}(\mathbf t)) = (v_n)_{\delta_i}(\mathbf t) = 0$ for every $\mathbf t$, and $v_n = 0$.
- Hence $v = \sum_l (v_{l-1} - v_l) \in \mathrm{Cog}_F(Q)$. ∎

### Corollary 3.3 (the main step reduces to the consistency problem) — PROVED

Suppose that $\mathbb A$ has no algebraicity and least supports at every length, and that (B) or (Ram) holds. Suppose that the following condition (CP) holds for every finite $S$, every $m \ge 2$ and every $S$-orbit $Q$ of length $m$:

> **(CP)** Assume $\mathrm{BLin}_F(Q') = \mathrm{Cog}_F(Q')$ for every $z \notin S$ and every $(S \cup \{z\})$-orbit $Q'$ of length $m - 1$. Then for every $v \in \mathrm{BLin}_F(Q)$ there are $v' \in \mathrm{BLin}_F(Q)$ with $v - v' \in \mathrm{Cog}_F(Q)$ and a position $i$ such that the atoms of $v'$ at position $i$ have a common point in the sense of Corollary 3.2 (c).

Then $\mathrm{BLin}_F(Q) = \mathrm{Cog}_F(Q)$ for every finite $S$, every $m \ge 1$ and every $S$-orbit $Q$ of length $m$. So $W = \widehat W$ for every $d$ (Proposition 3.24).

*Proof.* The proof is an induction on $m$, for all finite $S$ at once.
- For $m = 1$: $G_S$ is primitive on its orbits of points, by Lemma 1.1. By [G], Section 6, item 1 (checked in `proof/02-gaps-check-B.md`, Section 8.1), $\mathrm{BLin}_F(Q) = \mathrm{Cog}_F(Q)$. For $S = \emptyset$, this is Lemma 3.26.
- For $m \ge 2$: the induction hypothesis gives the assumption of (CP). Take $v'$ and $i$ from (CP). Hypothesis (b) of Corollary 3.2 holds by Lemma 1.1. So $v' \in \mathrm{Cog}_F(Q)$, and $v \in \mathrm{Cog}_F(Q)$. ∎

In (CP), the moves that produce $v'$ may be any moves of Theorem 3.1. Each move takes an atom $y$ at a position $j$, with partners $P(y)$, and replaces it by any point $y'$ with the type of $y$ over $S \cup P(y)$. By Corollary 2.6 of [E2] (unique positions, every arity) and its proof with Theorem 3.1, we may also assume that every atom has one position only.

**Remark 3.4 (the binary case).** Let (B) hold, and let every atom of $v$ have one position only.
- For $\mathbf a \in Q$ and positions $j \ne i$, let $\mathrm{tp}_Q(j, i)$ be the type of the pair $(a_j, a_i)$. It does not depend on $\mathbf a$.
- A partner $y$ of $z_l$ at position $j$ lies with $z_l$ in a tuple of $Q$. So the type of $(y, z_l)$ is $\mathrm{tp}_Q(j, i)$.
- For binary relations, the type of $z_l$ over $S \cup P_l$ is given by its types of pairs. So condition (c) of Corollary 3.2 asks for one point $x$ such that:
  - $(x, s)$ has the type of $(a_i, s)$, for $s \in S$ and $\mathbf a \in Q$;
  - $(y, x)$ has the type $\mathrm{tp}_Q(\mathrm{pos}(y), i)$, for every $y \in \bigcup_l P_l$.
- If the age is determined by triples (Definition 3.30 (4)), this holds if and only if every structure on $\{x, y, y'\}$ with $y, y' \in S \cup \bigcup_l P_l$ and these types embeds into $\mathbb A$.
- The only conflicts come from pairs $y \in P_l$, $y' \in P_{l'}$ that are not partners of each other. The type of such a pair is not controlled by $Q$.

So in the binary case, G1 asks for this: move atoms by Theorem 3.1 until no such pair blocks a common point. The type of a non-partner pair can be changed by moving one of its points, because the move fixes only the types over $S$ and over its partners. This is the problem of the neutral distances in `proof/03-example-G1.md` and of the "truncated copies" in [F], Section 5. Moves are now less restricted: a move no longer needs the twin condition (ii).

**Remark 3.5 (the counterexample $\mathbb A_2$).** The structure $\mathbb A_2$ of [R] is the local order $S(2)$ with an independent linear order.
- It is binary, has no algebraicity and has least supports up to length 2. The claim fails for it at $d = 2$.
- Theorem 3.1 holds for it whenever $G_{S \cup P}$ is primitive on the orbit of $z$. So at least one of the following holds:
  - $G_X$ is imprimitive for some $X$ with at least 2 points;
  - (CP) fails. A candidate reason: no point has arcs to all three points of a cyclic triangle, or from all three ([G], Proposition 3.3 (a), `proof/02-gaps.md` line 187). One vector does not prove that (CP) fails, since (CP) allows moves before the merge.
- By Corollary 2.2a, a failure of least supports first at length $\ell$ would give a counterexample in degree $\ell$.
- `proof/07-G1-binary.md`, Section 5 (checked in `proof/07-G1-binary-check.md`), decides this. Every two distinct points with the same type over a finite set $X$ form a twin pair over $X$. So $\mathbb A_2$ has least supports at every length (Proposition 5.1 there), and the first case does not hold. (CP) fails: every move keeps $\varphi_T$, $\varphi_T$ is $0$ on every mergeable vector, and $\varphi_T$ is $-1$ on the hexagon (Proposition 5.3 there). The age of $\mathbb A_2$ is not determined by triples (Proposition 5.2 there).
- So $\mathbb A_2$ is a binary structure with no algebraicity and least supports at every length for which the conclusion fails at $d = 2$. Without a further hypothesis, least supports at every length are not sufficient, also for binary structures.

---

## 4. Consequences for the conjectures

1. **The hypothesis on least supports is sharp in one direction.**
   - By Corollary 2.2, least supports up to length $d$ is *necessary* for the conclusion of Conjecture 2.13 at all degrees $\le d$. By Corollary 2.2a, if least supports first fail at length $\ell$, the conclusion fails at degree $\ell$.
   - It is not sufficient, by $\mathbb A_1$ (Remark 2.24).
   - So the hypothesis cannot be removed. Ramsey together with no algebraicity does not imply it: the convexly ordered equivalence relation is Ramsey, has no algebraicity, and fails at $d = 1$ (`proof/02-gaps-check-B.md`, Section 7.2).
   - OPEN: for a single degree $d$, does a failure of least supports at a length $\ell < d$ give a failure at degree $d$?
2. **A version for every $d$.**
   - "For every $d$, $W = \widehat W$" implies least supports at every length (Corollary 2.2). So a conjecture for every $d$ should assume least supports at every length. The four structures of Chapter 3 satisfy this (Corollary 2.3).
   - With this hypothesis, Theorem 3.1 removes the twin condition from slice replacement for every $S$ and $P$, and Corollary 3.3 reduces the conjecture to (CP).
3. **The rôle of the Ramsey property.**
   - For binary structures, Theorem 3.1 holds without the Ramsey property. So for binary structures, the Ramsey property can only help through (CP).
   - This agrees with two facts. T3 is binary and not Ramsey, and it satisfies the claim ([G], Theorem 4.6; checked in `proof/06-check-unchecked.md`, correct after a one-line repair of Corollary 4.8). $\mathbb A_2$ is binary and not Ramsey, and it fails.
   - In arity 3 or more, the Ramsey property also gives the invariant twin types of Step 1.
4. **The fixed-$d$ version.** Conjecture 2.27 assumes least supports only up to length $d$. The induction of Corollary 3.3 needs primitivity of $G_{S \cup P}$ for partner sets $P$ of any size. So Theorem 3.1 does not settle G3 for the fixed-$d$ version.

## 5. Proposed changes to the note (not made)

- §1.2: add Lemma 1.1 after Lemma 1.40, as a criterion for least supports by primitive stabilisers.
- §3.2: add Theorem 2.1 and Corollary 2.2 after Corollary 3.27. They extend the direction (c) ⇒ (a) of Corollary 3.27 to every $d_0$.
- Remark 3.69 (4): replace "We know no proof for lengths 2 and more" by Corollary 2.3.
- Remark 2.28 (1) says that nobody has checked the proof that the other two counterexamples are not Ramsey. `proof/02-gaps-check-B.md` checks it (Corollary 5.2 (d)). The remark is out of date.
- Optionally: Theorem 3.1 in §3.3, and a version of Conjecture 2.27 for every $d$ with least supports at every length.

## 6. What I did not check, and open questions

- `proof/06-least-supports-check.md` checks this report. It found one wrong citation, two gaps and one overstatement. This version repairs them.
- Theorem 3.1 uses [E2], Lemma 2.2, Theorem 2.4 and Corollary 2.7 as CITED. `proof/03-example-G2-check.md` checks them and finds them correct.
- Corollary 2.3 (3) depends on [Pon26], a preprint.
- Corollary 2.2a answers this for the least failing length $\ell$: the claim fails at degree $\ell$. OPEN: does it also fail at every degree $d > \ell$?
- OPEN: (CP), that is, gap G1, in general.
- OPEN: is (CP) also necessary under the other hypotheses? For binary structures, a necessary and sufficient condition would follow.
