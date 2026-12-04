# 09. Which structures have least supports up to every length

This report belongs to the work on `experiment.tex` ("the note"). It decides which structures of this project satisfy the three hypotheses of Corollary 4.15 of the note (label `cor:ramsey-main`): the age is a Ramsey class, no algebraicity (H1), and least supports up to every length (LS).

References. [BKL] is Bojańczyk, Klin, Lasota, *Automata theory in nominal sets*, Log. Methods Comput. Sci. 10(3:4), 2014. [KPT] is Kechris, Pestov, Todorcevic, *Fraïssé limits, Ramsey theory, and topological dynamics of automorphism groups*, GAFA 15 (2005). [T] is `proof/01-technique.md`. [G] is `proof/02-gaps.md`. [GB] is `proof/02-gaps-check-B.md`. [R] is `proof/04-refutation-nonfree.md`. [05], [06], [07] are `proof/05-refutation-ramsey.md`, `proof/06-d2-technique.md`, `proof/07-d2-centre.md`. HEX is the hexagon paper (Pongrácz, 2611.00356v1). The other papers are cited as in the note.

**Status marks.** PROVED: this report gives a complete proof. CITED: the statement is at the place given. COMPUTED: the command and the output are in Section 9. OPEN: not known to me.

**Status of this file.** DRAFT, in progress. Nobody has checked it.

---

## 0. Result

(Section 0 is written last. See the sections below.)

---
## 1. Three forms of the hypothesis

### 1.1 Setting

**Setting 1.1.** A is a countable homogeneous relational structure with finitely many relations (the note, Definitions `defn:relational-structure`, `defn:homogeneous`). G = Aut(A). For a finite set X ⊆ A, G_X = Aut(A/X) is the group of the automorphisms that fix every point of X. An *orbit of G_X* is an orbit of G_X on A \ X, that is, a set R = {π(c) : π in G_X} with c in A \ X. For a linear order among the relations, R is an X-orbit of length 1 in the sense of the note (`conv:parameters`). This section does not need a linear order, except where it says so. Section 4 uses structures without a linear order.

- (H1) is "no algebraicity" (`defn:no-algebraicity`): for every finite X and every a outside X, the orbit of a under G_X is infinite.
- (LS) is "least supports", that is, least supports up to every length (`defn:least-supports`). (LS_k) is "least supports up to length k".
- A group that acts on a set R with one orbit is *primitive on R* if every invariant equivalence relation on R is equality or R × R.
- (PR) is: for every finite X ⊆ A, the group G_X is primitive on each orbit of G_X.
- (ST) is: for every subgroup H of G and all finite sets C, D ⊆ A, if G_C ≤ H and G_D ≤ H, then G_(C ∩ D) ≤ H.

A subgroup H with G_C ≤ H for a finite set C is an open subgroup in the topology of the note (`conv:topology`). (ST) is the condition of [BKL], Fact 9.2 and Theorem 9.3 (2).

### 1.2 The stabiliser form

**Lemma 1.2 (stabiliser form). PROVED.** A has (LS) if and only if A has (ST).

*Proof. The proof passes from a class of an equivalence relation to its setwise stabiliser, and back.*
*(ST) implies (LS).* Let O be an orbit of m-tuples, let ~ be an invariant equivalence relation on O, and let K be a class of ~. Let H be the group of all π in G with π(K) = K. By the definition, a finite set T supports K if and only if G_T ≤ H. Let c be a tuple in K, and let X be the set of its entries. The set X supports K (the note, Remark `rmk:supports` (2)). Let Y be the intersection of all subsets of X that support K. There are finitely many such subsets. By (ST), the intersection of two of them supports K. So Y supports K. Let T be a finite set that supports K. By (ST), T ∩ X supports K. So Y ⊆ T ∩ X ⊆ T. Hence Y is the least support of K.
*(LS) implies (ST).* Let H, C, D be as in (ST). Let c be a tuple whose entries are the elements of C, each once, and let O be its orbit. For π, π' in G put π(c) ~ π'(c) if π^(-1) π' is in H. This is well defined, because G_C ≤ H: this is Step 1 of the proof of Lemma `lem:support` of the note, with C in place of S ∪ T and H in place of K. It is an invariant equivalence relation on O. Let K be the class of c. By Step 2 of that proof, π is in H if and only if π(K) = K. So a finite set T supports K if and only if G_T ≤ H. Hence C and D support K. Let Y be the least support of K. Then Y ⊆ C ∩ D, and G_(C ∩ D) ≤ G_Y ≤ H. ∎

### 1.3 The primitivity form

**Lemma 1.3 (primitivity form). PROVED.**
(1) If A has (LS), then A has (PR).
(2) If A has (H1) and (PR), then A has (LS).

*Proof. Part (1) applies (ST) to the stabiliser of a block. Part (2) is the induction of [BKL], Theorem 9.3, with primitivity in place of condition (1) there.*
(1) By Lemma 1.2, A has (ST). Let X be finite, let R be an orbit of G_X, and let ~ be a G_X-invariant equivalence relation on R that is not equality. Choose c ≠ c' in R with c ~ c', and let B be the class of c. Let H be the group of all π in G_X with π(B) = B. Let π be in G_(X ∪ {c}). Then π is in G_X, and π(B) is the class of π(c) = c. So π is in H. Hence G_(X ∪ {c}) ≤ H. The set B is also the class of c'. So G_(X ∪ {c'}) ≤ H in the same way. The intersection of X ∪ {c} and X ∪ {c'} is X. By (ST), G_X ≤ H. So every π in G_X maps B to B. Since R is one orbit of G_X, B = R. So ~ is R × R.
(2) We prove (ST) by induction on the number of elements of C ∪ D. Let H, C, D be as in (ST). If C ⊆ D or D ⊆ C, then C ∩ D is C or D, and the claim holds. Otherwise choose c in C \ D and d in D \ C, and let E = (C ∪ D) \ {c, d}. Then C ⊆ E ∪ {c} and D ⊆ E ∪ {d}. So G_(E ∪ {c}) ≤ G_C ≤ H and G_(E ∪ {d}) ≤ G_D ≤ H.
*Claim: G_E ≤ H.* Let H' = H ∩ G_E, and let R be the orbit of c under G_E. For π, π' in G_E put π(c) ~ π'(c) if π^(-1) π' is in H'. This is well defined, because G_(E ∪ {c}) ≤ H'. It is a G_E-invariant equivalence relation on R, and π(c) ~ c if and only if π is in H'. By (H1), some θ in G_(E ∪ {d}) has θ(c) ≠ c, because c is not in E ∪ {d}. This θ is in H'. So c ~ θ(c), and ~ is not equality. By (PR), ~ is R × R. So every π in G_E satisfies π(c) ~ c, that is, π is in H'. This proves the claim.
The set C ∪ E = (C ∪ D) \ {d} has fewer elements than C ∪ D, and G_C ≤ H, G_E ≤ H. By the induction hypothesis, G_(C ∩ E) ≤ H. Here C ∩ E = C \ {c}. The set (C \ {c}) ∪ D = (C ∪ D) \ {c} has fewer elements than C ∪ D. By the induction hypothesis, G_((C \ {c}) ∩ D) ≤ H. Here (C \ {c}) ∩ D = C ∩ D. So (ST) holds. By Lemma 1.2, A has (LS). ∎

**Remark 1.4 (other forms of the hypothesis).**
(a) **[BKL], Theorem 9.3. CITED; I checked the proof.** (ST) holds if and only if, for every finite E and all distinct c, d outside E, the orbit of c under G_E is the orbit of c under the group generated by G_(E ∪ {c}) and G_(E ∪ {d}). The orbit of c under this group is a block of G_E that contains c; under (H1) it has more than one point. So, under (H1), this condition for all d is primitivity of G_E on the orbit of c. This is the content of the proof of Lemma 1.3 (2).
(b) **Open subgroups. PROVED.** Suppose that one relation of A is a linear order and that A has (H1). Then A has (LS) if and only if every subgroup H of G that contains G_X for a finite set X is equal to G_Y for some Y ⊆ X. *Proof.* Let A have (ST), and let G_X ≤ H. As in the proof of Lemma 1.2, there is a set Y ⊆ X with G_Y ≤ H that is contained in every finite set T with G_T ≤ H. Let π be in H. Then G_(π(Y)) = π G_Y π^(-1) ≤ H. So Y ⊆ π(Y), and Y = π(Y), since Y is finite. The map π preserves the order, so it fixes every point of Y. Hence H ≤ G_Y, and H = G_Y. Conversely, let G_C ≤ H and G_D ≤ H. Then H = G_Y for some Y ⊆ C. If some y in Y is not in D, then by (H1) some element of G_D moves y, and it is not in G_Y. So Y ⊆ C ∩ D, and G_(C ∩ D) ≤ G_Y = H. ∎
(c) **The form for one length. CITED** ([GB], Section 8.2: [T], Lemma 5.1, and [GB], Lemma 8.2; I read both proofs again and found no error). Suppose that one relation of A is a linear order and that A has (H1). Let k ≥ 1. Then A has (LS_k) if and only if G_X is primitive on each orbit of G_X for every set X with at most k - 1 points. Lemma 2.2 of [05] is the direction "if"; its proof is the proof of [GB], Lemma 8.2. So the computations of the note for the lengths 2 and 3 are tests of (PR) for sets X with at most 1 or 2 points.

### 1.4 Orbital graphs and twin pairs

**Definition 1.5.** Let X be finite, let R be an orbit of G_X, and let c ≠ d be points of R. Γ(c, d) is the graph on R in which u and v are adjacent if (u, v) or (v, u) lies in the orbit of (c, d) under G_X. So Γ(c, d) = Γ(d, c).

**Lemma 1.6 (orbital graphs; D. G. Higman). PROVED.** Let X be finite, and let R be an orbit of G_X. Then G_X is primitive on R if and only if Γ(c, d) is connected for all distinct c, d in R.

*Proof. The proof compares an invariant equivalence relation with the relation "joined by a path".* The relation "u and v are joined by a path of Γ(c, d)" is a G_X-invariant equivalence relation on R. It is not equality, since c and d are adjacent. If G_X is primitive on R, this relation is R × R, so Γ(c, d) is connected. Conversely, let ~ be a G_X-invariant equivalence relation on R that is not equality. Choose c ≠ d with c ~ d. Every edge of Γ(c, d) joins two equivalent points, since ~ is invariant and symmetric. If Γ(c, d) is connected, then ~ is R × R. ∎

A *twin pair over X* is defined in the note (`defn:twin-pair`): (z, z') is a twin pair over X if z' lies in the orbit of z under G_X and, for every finite set D that contains X ∪ {z}, some π in G fixes every point of D \ {z}, moves z, and has (z, π(z)) in the orbit of (z, z') under G_X. This condition makes sense without a linear order. If (z, z') is a twin pair over X and ρ is in G_X, then (ρ(z), ρ(z')) is a twin pair over X.

**Lemma 1.7 (twin pairs and blocks). PROVED.** Let X be finite, and let R be an orbit of G_X.
(1) Let (z, z') be a twin pair over X with z in R, and let ~ be a G_X-invariant equivalence relation on R that is not equality. Then z ~ z'.
(2) If A has (H1), then every point z of R has a twin pair (z, z') over X.
(3) Suppose that A has (H1). The following are equivalent: (i) G_X is primitive on R; (ii) Γ(z, z') is connected for one twin pair (z, z') over X with z in R; (iii) every two points x, y of R are joined by a *chain of twin pairs over X*: a sequence x = x_0, ..., x_n = y of points of R such that (x_(i-1), x_i) or (x_i, x_(i-1)) is a twin pair over X for every i.

*Proof. Part (1) moves z by an automorphism that fixes a point equivalent to z. Part (2) uses that there are finitely many orbits of pairs.*
(1) Since ~ is not equality and G_X has one orbit on R, there is a point y ≠ z in R with y ~ z. Let D = X ∪ {z, y}. By the definition, some π in G fixes every point of X ∪ {y}, has π(z) ≠ z, and has (z, π(z)) in the orbit of (z, z') under G_X. Then π is in G_X, and π(z) ~ π(y) = y ~ z. Choose ρ in G_X with ρ(z) = z and ρ(π(z)) = z'. Then z = ρ(z) ~ ρ(π(z)) = z'.
(2) Since A is countable, there are finite sets D_1 ⊆ D_2 ⊆ ... with union A that contain X ∪ {z}. By (H1), for every n some π_n in G fixes every point of D_n \ {z} and moves z. Each π_n is in G_X. The group G_X has finitely many orbits on pairs of points (the note, Lemma `lem:finitely-many-orbits`; its proof does not use a linear order). So one orbit Δ of G_X contains (z, π_n(z)) for infinitely many n. Let (z, z') be in Δ. Every finite set D that contains X ∪ {z} is a subset of D_n for some n with (z, π_n(z)) in Δ. So (z, z') is a twin pair over X.
(3) (i) implies (ii) by (2) and Lemma 1.6. (ii) implies (iii): every edge of Γ(z, z') is a twin pair over X, in one of the two directions. (iii) implies (i): let ~ be a G_X-invariant equivalence relation on R that is not equality. By (1), the two points of every twin pair over X in R are equivalent. By (iii), ~ is R × R. ∎

Lemma 1.7 (3) is the criterion (L-a) of the task: under (H1), A has (LS) if and only if, for every finite X, every two points of one orbit of G_X are joined by a chain of twin pairs over X (Lemma 1.3). Lemma 1.7 (1) is a direct proof of Lemma 2.3 of [05]; see Section 2.

**Corollary 1.8 (the base case of the main step). PROVED.** Let A be as in Chapter 3 of the note (one relation is a linear order), with (H1). Let S be finite, and let Q be an S-orbit of length 1. Then BLin_F(Q) = Cog_F(Q) if and only if G_S is primitive on Q. So A has (LS) if and only if BLin_F(Q) = Cog_F(Q) for every finite set S and every S-orbit Q of length 1.

*Proof. The proof identifies the cogs of Q with the differences of twin pairs.* For length 1, a pair (z, z') lies in a duo orbit of Q if and only if it is a twin pair over S with z in Q, and its cog is z - z' (`defn:twin-pair`, `defn:duo-orbit`). The space BLin_F(Q) is the space of the vectors whose coefficients sum to 0 (`eg:balanced`). It is spanned by the differences x - y of points of Q.
Let G_S be primitive on Q. By Lemma 1.7 (3), every two points x, y of Q are joined by a chain of twin pairs. So x - y is a sum of cogs and negatives of cogs. Hence BLin_F(Q) = Cog_F(Q).
Let G_S be not primitive on Q. By Lemma 1.7 (3), the relation "joined by a chain of twin pairs over S" is an equivalence relation on Q with at least two classes. Let K be one class, and let f(v) be the sum of the coefficients v(x) with x in K. The function f is linear. It is 0 on every cog z - z', since z and z' are both in K or both outside K. For x in K and y outside K, the vector x - y is balanced and f(x - y) = 1. So BLin_F(Q) ≠ Cog_F(Q).
The last sentence follows from Lemma 1.3. ∎

**Remark 1.9 (consequences for the note).**
(a) Theorems `thm:permutation`, `thm:poset` and `thm:metric` of the note state BLin_F(Q) = Cog_F(Q) for every finite S and every S-orbit Q, for the four structures of Corollary `cor:four-structures`. With m = 1 and Corollary 1.8, these theorems imply that the four structures have (LS). So Remark `rmk:four-structures` (4) ("we know no proof for lengths 2 and more") can be replaced. Sections 5 and 6 give direct proofs that do not depend on these theorems.
(b) The hypothesis (LS) of Theorem `thm:ramsey-main` is necessary for its conclusion: if A has (H1) and BLin_F(Q) = Cog_F(Q) for every finite S and every S-orbit Q of length 1, then A has (LS). So, for a structure with (H1) whose age is a Ramsey class, Theorem `thm:ramsey-main` and Corollary 1.8 give an equivalence: A has (LS) if and only if BLin_F(Q) = Cog_F(Q) for all finite S and all S-orbits Q.

---
