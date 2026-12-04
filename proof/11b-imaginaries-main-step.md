# 11b. Task G1: the imaginary main step (MS^eq)

This report belongs to the work on `experiment.tex` ("the note"). It studies the imaginary main step

> (MS^eq) BLin^eq_F(Q) = Cog_F(Q) for every finite S and every S-orbit Q,

for structures whose age is a Ramsey class and which have no algebraicity, but which need not have least supports. Numbers of results of the note refer to the compiled note (`scratchpad/tex/experiment.aux`); for example Lemma 4.6 is `lem:fixed-classes`, Lemma 4.7 is `lem:support`, Lemmas 4.10 to 4.12 are `lem:twin-rule-exists`, `lem:twin-rule-pairs`, `lem:twin-rule-cogs`, Lemma 4.13 is `lem:generic-slice-replacement`.

References. [KPT] Kechris, Pestov, Todorcevic, GAFA 15 (2005) (`scratchpad/dl/kpt/kpt.txt`). [Bod12] Bodirsky, *Complexity classification in infinite-domain constraint satisfaction*, arXiv:1201.0856 (version v10, `scratchpad/dl/bod/bod.txt`); this is `Bod12` of the note. [B14] Bodirsky, *New Ramsey classes from old*, Electron. J. Combin. 21(2) (2014), #P2.22 (`scratchpad/agents/dl-bodirsky/bodirsky.txt`). [Eva26] Evans, *Permutation modules for Ramsey structures*, arXiv:2603.29606 (`scratchpad/dl/evans/evans.txt`). [BPT13] Bodirsky, Pinsker, Tsankov, *Decidability of definability*, J. Symb. Logic 78 (2013) (`BPT13` of the note; cited as in the proof of Theorem 4.5 of the note). All paths `scratchpad/...` are relative to `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/`.

**Status marks.** PROVED: this report gives a complete proof. CITED: the statement is at the place given; I read it there. COMPUTED: a program checked a finite statement; the command is in Section 7. OPEN: not known to me. FALSE: a counterexample is given.

**Dependence on Chapter 4.** Section 3 uses Lemmas 4.10, 4.11 and 4.12 of the note (twin rules). Other agents are checking Chapter 4 now. I read the proofs of these three lemmas line by line and found no error (Section 3.0). All results of Section 2 use only Chapter 3 of the note.

**Status of this file.** Finished (one run). Nobody has checked it. Section 7 lists the computations and their commands.

---

## 0. Result

### 0.1 Answer

1. **(MS^eq) in general: OPEN.** I could not prove it for all Ramsey structures with no algebraicity, and I found no counterexample.
2. **The crux of (O5) is FALSE as stated** (Proposition 5.2). In the convexly ordered binary branching C-relation (a Ramsey structure with no algebraicity), the cog v = z_1 - z_3 of length m = 1 has the following property. The subgroup K' of all automorphisms that map the cone Lc of z_1 at the meet of z_1 and z_3 onto itself contains Aut(A/T), T = {z_1, z_3}, and all twin moves of both atoms; but every subgroup of K' has an orbit (the orbit of z_1) on which the sum of v is 1. So the information "K contains Aut(A/S u T) and moves each atom by twin moves" never gives vanishing orbit sums. The reason is an imaginary (the meet of two atoms) that every twin move fixes. A vector with six atoms shows that even all automorphisms that fix all atoms but one are not enough (Remark 5.3).
3. **A replacement that works: transport and pivots (Section 3).** For Ramsey structures with no algebraicity:
   - *Transport lemma* (Lemma 3.2, PROVED). Let w be a linear combination of cogs of the slice orbit Theta_{i,z}, with atoms P. Then I_z(w) - I_y(w) is in Cog_F(Q) for every y in the *minimal block* of z over S u P. The other atoms of a vector that contains I_z(w) play no role. This is a non-automorphic move; it is the higher-length analogue of "x - y is in Cog for x, y in one class" for m = 1.
   - *Pivot lemma* (Lemma 3.4, PROVED). If all slices at one position i can be transported to one common point, the vector is in Cog.
   - **Conditional theorem** (Theorem 3.6, PROVED). If the age is a Ramsey class, A has no algebraicity and A has the *pivot property* (P) of Definition 3.5, then BLin^eq_F(Q) = Cog_F(Q) for every finite S, every S-orbit Q and every field F.
4. **Structures without least supports where (MS^eq) holds for every S, m and F** (PROVED, via (P)):
   - the convexly ordered equivalence relation (Q x Q, E, <_lex) with infinitely many classes (Corollary 4.3; Ramsey: [KPT], Theorem 6.6 and Corollary 6.8, CITED), and more generally k nested convex equivalence relations (Proposition 4.9; Ramsey property by the argument of [KPT], Theorem 6.6, sketched there);
   - the convexly ordered binary branching C-relation (Corollary 4.8; Ramsey: [Bod12], Example 8.1.8, CITED; the proof uses standard facts on C-relations, listed in Section 4.2).
   In the C-relation the imaginaries (meets) are not definable from single points; this is the structure of item 2.
5. **Structure of BLin^eq** (no algebraicity alone, no Ramsey property; PROVED). Every invariant equivalence relation on Q other than equality contains one of m relations R_1, ..., R_m: "agree outside position j, and the j-th entries lie in one minimal block over S and the other entries" (Lemma 2.5). Hence BLin^eq_F(Q) = BLin^loc_F(Q), the set of vectors whose sums over the classes of R_1, ..., R_m vanish (Corollary 2.6). The relations R_j replace the coordinate equivalences "(all but j)-equal" of the case with least supports.
6. **Experiments** (COMPUTED, Section 7). On finite windows, every vector of BLin^loc_F(Q) with entries in T is a combination of cogs, in: the convexly ordered equivalence relation (m <= 4), the same with one extra generic order (m <= 3) or two extra generic orders (m <= 4), the C-relation (m <= 4), the C-relation with a generic graph (m = 2). This includes vectors whose supports violate (P), in the structure with two extra generic orders, which is Ramsey by [B14], Theorem 1.3 (CITED) and has no least supports. So (P) is sufficient, not necessary, and the experiments support (MS^eq) beyond Theorem 3.6. Controls: no balanced vector outside BLin^loc is ever in the span of the cogs.

### 0.2 Table

| statement | status | where |
|---|---|---|
| (O1) Cog_F(Q) is contained in BLin^eq_F(Q); in a sharp form: each cog pairs off in the classes of every invariant relation | PROVED (no algebraicity) | Lemma 2.3, Corollary 2.4 |
| every invariant equivalence relation other than equality contains some R_j | PROVED (no algebraicity) | Lemma 2.5 |
| BLin^eq_F(Q) = BLin^loc_F(Q), contained in BLin_F(Q) | PROVED (no algebraicity) | Corollary 2.6 |
| (O2) m = 1: BLin^eq_F(Q) = Cog_F(Q); the equivalence relation of the duo pairs is the finest invariant one other than equality | PROVED (no algebraicity) | Lemma 2.2, Proposition 2.7 |
| (O5) slices of vectors of BLin^eq (and of BLin^loc) are in BLin^eq (BLin^loc) over S u {z} | PROVED | Lemma 2.8 |
| decomposition along the classes of Xi = R_1 v ... v R_m | PROVED | Lemma 2.9 |
| (O5) the analogue of Lemma 4.6 of the note for an extremely amenable subgroup Gamma (vanishing Gamma-orbit sums) | PROVED | Lemma 5.0 |
| (O5) K contains the stabiliser of the minimal block beta_z in Aut(A/S u (T \ {z})) | PROVED | Lemma 5.1 |
| the crux of (O5) (twin moves and Aut(A/S u T) in K force vanishing orbit sums) | FALSE | Proposition 5.2, Remark 5.3 |
| m = 1 by the K-method | PROVED, but only with non-automorphic moves and the decomposition by classes; then it is (O2) | Remark 5.4 |
| transport lemma; pivot lemma | PROVED (Ramsey, no algebraicity; uses Lemmas 4.10 to 4.12 of the note) | Lemmas 3.1, 3.2, 3.4 |
| (P) implies (MS^eq) | PROVED | Theorem 3.6 |
| (MS^eq) for the convexly ordered equivalence relation, every S, m, F; the case m = 2 by hand | PROVED | Section 4.1 |
| (MS^eq) for the convexly ordered binary branching C-relation, every S, m, F | PROVED (with standard facts F1 to F6 on C-relations) | Section 4.2 |
| (MS^eq) for k nested convex equivalence relations, every S, m, F | PROVED (Ramsey property: sketch after [KPT]) | Proposition 4.9 |
| (P) fails for the universal permutation and for the convexly ordered equivalence relation with two extra orders, while (MS) holds (resp. is certified on windows) | COMPUTED | Section 7 |
| (MS^eq) for all Ramsey structures with no algebraicity | OPEN | Section 8 |
| (MS^eq) without the Ramsey hypothesis | FALSE (A_1 of Remark 2.24 of the note) | Section 6.2 |
| (O3) acl^eq = dcl^eq for Ramsey structures | PROVED (short; not used) | Remark 2.10 |
| (O4), and the reconstruction W = W^eq from (MS^eq) (O6) | not treated (outside Task G1) | Section 8 |

### 0.3 The extra hypothesis

The proof of Theorem 3.6 needs one extra hypothesis, the *pivot property* (P) (Definition 3.5): for every finite S, every S-orbit Q of length m >= 2, every class c of Xi and every finite set F of tuples of c, there is a position i such that the minimal blocks of the i-th entries of the tuples of F, each over S and its partners in F, have a common point. In words: all slices of a vector at one position can be moved to one point. (P) is a property of the structure alone. It holds in the structures of item 4. It is not a form of weak elimination of imaginaries: it fails in the universal homogeneous permutation, which has least supports (Section 7). A hypothesis that covers both Theorem 3.6 and Chapter 4 is discussed in Remark 3.7.

---

## 1. Setting and definitions

Throughout, A is a countable homogeneous relational structure with finitely many relations, one of them a linear order <, as in the note (Conventions 1.15, 2.1, 2.8 and 3.2). F is a field. **A has no algebraicity in all of this report**; the Ramsey property is assumed only where it is said. For a finite set X we write G_X = Aut(A/X), and O_X(z) for the orbit of a point z under G_X. Let S be a finite set. An S-orbit Q of length m is as in the note: a G_S-orbit of increasing m-tuples with entries outside S. For a tuple a, we also write a for its set of entries; a \ j is the set of entries of a other than a_j, and a[j -> y] is the tuple a with y at position j. Mixed tuples [a, b]_K, switches, duo orbits, cogs, Cog_F(Q), BLin_F(Q), slices, I_y and Theta_{i,z} are as in the note (Definitions 3.4, 3.7, 3.10, 3.36).

**Definition 1.1 (twin pairs, minimal blocks).** Let X be finite and z not in X. A pair (z, z') is a *twin pair over X* if it lies in a duo orbit of O_X(z) (the note, Definition 3.34). By Lemma 3.12 of the note, this holds if and only if z' is in O_X(z) and, for every finite set D containing X u {z}, some automorphism fixes every point of D \ {z} and maps z to a point z'' different from z such that (z, z'') lies in the G_X-orbit of (z, z'). Let ≈_X be the equivalence relation on O_X(z) generated by the twin pairs over X. Its class [z]_X is the *minimal block of z over X* (Lemma 2.2 justifies the name).

**Definition 1.2 (the relations R_j and Xi).** Let Q be an S-orbit of length m >= 1, let a, b be in Q and j in {1, ..., m}. Put X_j(a) = S u (a \ j). Then (a, b) is in R_j if a and b agree at every position other than j, and b_j is in [a_j]_{X_j(a)}. Let Xi be the equivalence relation on Q generated by R_1, ..., R_m.

If a and b in Q agree outside position j, then b_j is in O_{X_j(a)}(a_j): an automorphism in G_S that maps a to b fixes the entries outside position j. So the R_j-class of a is the set of the tuples a[j -> y] with y in [a_j]_{X_j(a)}. For b in this class, X_j(b) = X_j(a). Hence R_j is an equivalence relation. It is G_S-invariant: an automorphism g in G_S conjugates G_{X_j(a)} to G_{X_j(g(a))}, so it maps twin pairs over X_j(a) to twin pairs over X_j(g(a)), and minimal blocks to minimal blocks.

**Definition 1.3 (balanced spaces).**
- BLin^eq_F(Q) is the set of all v in Lin_F Q such that the sum of v over every class of every G_S-invariant equivalence relation on Q other than equality is 0 (the working definition of the task, unchanged).
- BLin^loc_F(Q) is the set of all v in Lin_F Q such that the sum of v over every class of R_j is 0, for every j.

Only finitely many classes meet the support of v, so these conditions are finite. Corollary 2.6 shows that the two spaces are equal; so the working definition needs no refinement, and BLin^loc is a description of it by m relations.

**Remark 1.4.** If A has least supports, then every orbit of a point over a finite set has only trivial invariant equivalence relations (`proof/09-least-supports.md`, Lemma 1.3), so [z]_X = O_X(z). Then R_j is "agree outside position j", and BLin^loc_F(Q) = BLin_F(Q). This is the setting of Chapter 4.

---

## 2. General lemmas (no algebraicity; no Ramsey property)

**Lemma 2.1.** Let X be contained in Y, both finite, and let z be outside Y.
1. Every twin pair (z, z') over Y is a twin pair over X.
2. [z]_Y is contained in [z]_X.

*Proof.* We enlarge the sets D in the definition. (1) We have z' in O_Y(z), which is contained in O_X(z). Let D contain X u {z}. The definition over Y, applied to D u Y, gives an automorphism that fixes (D u Y) \ {z}, so also D \ {z}, and maps z to z'' with (z, z'') in the G_Y-orbit of (z, z'), so in its G_X-orbit. (2) By (1), every twin pair over Y lies in ≈_X. So ≈_Y, which these pairs generate, is contained in ≈_X. ∎

**Lemma 2.2 (the finest relation).** Let X be finite, z outside X, and O = O_X(z).
1. Some pair (z, z') is a twin pair over X.
2. Let ~ be a G_X-invariant equivalence relation on O other than equality. Then y ~ y' for every twin pair (y, y') over X with y in O.
3. ≈_X is G_X-invariant, it is not equality, and it is contained in every G_X-invariant equivalence relation on O other than equality. Every class of ≈_X is infinite.

*Proof.* Part (1) is the existence of switches; part (2) moves a second point of a class by a switch. (1) By Lemma 3.16 of the note (for the base X, m = 1 and the tuple (z)), z has a switch over every finite set that contains X u {z}. By Lemma 3.14 of the note (`lem:duo-orbit-exists`), O has a duo orbit Delta. It is a G_X-orbit of pairs, and G_X is transitive on O, so Delta contains a pair (z, z'). (2) The class of y contains a point y_1 other than y: some class has two points, and G_X moves it onto a class of y. Let D = X u {y, y_1}. There is an automorphism pi that fixes D \ {y} and maps y to y'' with (y, y'') in the G_X-orbit of (y, y'). Then pi is in G_X and fixes y_1. As in Remark 1.38 (1) of the note, pi maps the class of y onto the class of pi(y) = y''; this class contains pi(y_1) = y_1, so it is the class of y. So y ~ y''. An automorphism g in G_X maps (y, y'') to (y, y'), and ~ is invariant; so y ~ y'. (3) The set of twin pairs over X is a union of G_X-orbits, so ≈_X is invariant. By (1) it is not equality, and by (2) it is contained in every other such relation. Let y be in O. By (1) and transitivity, y has a twin partner; by the duo property and Lemma 3.9 (2) of the note, y has twin partners outside every finite set. ∎

**Lemma 2.3 (switches and invariant relations).** Let Q be an S-orbit of length m >= 1, and let ~ be a G_S-invariant equivalence relation on Q other than equality. Let a be in Q, let a' ~ a with a' different from a, and let j be a position such that a_j is not an entry of a'. Such a j exists. Let b, with pi_1, ..., pi_m, be a switch of a over a finite set D that contains S u a u a'. Then [a, b]_K ~ [a, b]_{K u {j}} for every set K of positions with j not in K.

*Proof.* The automorphism pi_j fixes a', so it fixes the class of a; then pi_K maps two equivalent tuples to two equivalent tuples. The tuples a and a' are increasing and have m distinct entries each. If every entry of a were an entry of a', they would have the same set of entries, and so a = a'. So j exists. By (sw1), pi_j fixes every point of D \ {a_j}, which contains S and every entry of a'. So pi_j is in G_S and pi_j(a') = a'. The automorphism pi_j maps the class of a onto the class of pi_j(a), and this class contains pi_j(a') = a'. So pi_j(a) ~ a. Let pi_K be the composition of the pi_k with k in K. By Lemma 3.9 (3) of the note, pi_K(a) = [a, b]_K, and pi_K(pi_j(a)) = [a, b]_{K u {j}} (compose pi_j first). Since pi_K is in G_S and ~ is invariant, pi_K(a) ~ pi_K(pi_j(a)). ∎

**Corollary 2.4 ((O1)).** Let (a, b) be in a duo orbit of Q.
1. For every G_S-invariant equivalence relation ~ on Q other than equality, the sum of cog(a, b) over every class of ~ is 0. So Cog_F(Q) is contained in BLin^eq_F(Q).
2. For every j, [a, b]_K and [a, b]_{K u {j}} are in R_j for every K not containing j. So all mixed tuples of (a, b) lie in one class of Xi, and Cog_F(Q) is contained in BLin^loc_F(Q).

*Proof.* We apply Lemma 2.3 to a switch in the duo orbit and move it back. (1) The class of a contains a point a' other than a (as in the proof of Lemma 2.2 (2)); choose j as in Lemma 2.3. By the definition of a duo orbit there is a switch b'' of a over S u a u a' such that (a, b'') lies in the duo orbit of (a, b). By Lemma 2.3, the 2^m mixed tuples of (a, b'') fall into pairs [a, b'']_K, [a, b'']_{K u {j}} of equivalent tuples. By Lemma 3.13 (1) of the note they are distinct, and their coefficients in cog(a, b'') are (-1)^|K| and -(-1)^|K|. So every class sum of cog(a, b'') is 0. Some g in G_S maps (a, b'') to (a, b). It maps classes onto classes, and g(cog(a, b'')) = cog(a, b) (Lemma 3.13 (3) of the note). (2) Fix j, choose y in [a_j]_{X_j(a)} other than a_j (Lemma 2.2 (3)) and put a' = a[j -> y]. Then a' R_j a, and the only position k with a_k not in a' is k = j. Lemma 2.3 for ~ = R_j and the argument of (1) give the claim for (a, b''), and g moves it to (a, b), since R_j and Xi are invariant. ∎

The proof of (1) is the argument sketched in (O1): in Lin_F(Q/~), the factor (1 - pi_j) of cog = product of the (1 - pi_k) applied to a kills the class of a, and Lemma 3.9 (3) of the note allows to apply this factor first.

**Lemma 2.5 (key lemma).** Let Q be an S-orbit of length m >= 1. Every G_S-invariant equivalence relation ~ on Q other than equality contains R_j for some j.

*Proof.* A switch gives a pair a ~ a[j -> b_j]; the induced relation on the minimal-block orbit of a_j is then not equality, so it contains ≈ by Lemma 2.2. Choose a, a' and j as in Lemma 2.3, and a switch b with pi_1, ..., pi_m of a over D = S u a u a' (Lemma 3.16 of the note). By the proof of Lemma 2.3, pi_j(a) ~ a, and pi_j(a) = a[j -> b_j] with b_j different from a_j. Let X = X_j(a) and O = O_X(a_j). For y in O, the tuple a[j -> y] is in Q: an element of G_X that maps a_j to y maps a to it. For y, y' in O put y ~' y' if a[j -> y] ~ a[j -> y']. This is an equivalence relation on O. It is G_X-invariant, since g in G_X maps a[j -> y] to a[j -> g(y)]. It is not equality: pi_j fixes D \ {a_j}, which contains X, so b_j = pi_j(a_j) is in O, and a_j ~' b_j. By Lemma 2.2 (3), ≈_X is contained in ~'. So the R_j-class of a, which is the set of tuples a[j -> y] with y in [a_j]_X, is contained in the ~-class of a. Let c be in Q, and g in G_S with g(a) = c. Both relations are invariant, so the R_j-class of c is g(R_j-class of a), which is contained in g(~-class of a), the ~-class of c. ∎

**Corollary 2.6.** BLin^eq_F(Q) = BLin^loc_F(Q), and this space is contained in BLin_F(Q).

*Proof.* We compare classes. Each R_j is a G_S-invariant equivalence relation other than equality (Definition 1.2, Lemma 2.2 (3)); so BLin^eq is contained in BLin^loc. Let v be in BLin^loc and ~ an invariant relation other than equality. By Lemma 2.5, ~ contains some R_j, so each class of ~ is a union of R_j-classes, and the sum of v over it is a sum of finitely many zeros. For BLin: the relation "agree outside position j" contains R_j, and the sum of v over its class {a in Q : a o delta_j = t} is v_{delta_j}(t) (the note, Definition 3.4). ∎

**Proposition 2.7 ((O2), m = 1).** Let Q be an S-orbit of length 1; identify (a) with a. Then BLin^eq_F(Q) = BLin^loc_F(Q) = Cog_F(Q), and this is the set of vectors whose sums over the classes of ≈_S vanish.

*Proof.* We write a vector with vanishing class sums as a sum of differences along chains of twin pairs. For m = 1 we have X_1(a) = S and R_1 = ≈_S. So, by Corollary 2.6, the first two spaces are the set of vectors with vanishing sums over the classes of ≈_S. A cog is a - b for a twin pair (a, b) over S, so it lies there. Conversely, let v have vanishing class sums. For a class C that meets the support, fix x_C in C; then the part of v on C is the sum of v(x)(x - x_C). For x in C there is a chain x = y_0, ..., y_n = x_C in which each (y_{l-1}, y_l) or (y_l, y_{l-1}) is a twin pair over S. So x - x_C is the sum of the differences y_{l-1} - y_l, each a cog or the negative of a cog. ∎

This agrees with (O2): the relation generated by the duo pairs is ≈_S, and by Lemma 2.2 (3) it is the finest invariant equivalence relation other than equality.

**Lemma 2.8 (slices; the slice statement of (O5)).** Let Q be an S-orbit of length m >= 2, let i be a position and z = c_i for some c in Q. Let Theta = Theta_{i,z}, an (S u {z})-orbit of length m - 1 (Lemma 3.38 of the note). Let v be in Lin_F Q, and let w be its slice at (i, z).
1. If v is in BLin^eq_F(Q), then w is in BLin^eq_F(Theta), for the base S u {z}.
2. If v is in BLin^loc_F(Q), then w is in BLin^loc_F(Theta).

*Proof.* We transport an invariant relation on Theta to Q. (1) Let ~ be a G_{S u {z}}-invariant equivalence relation on Theta other than equality. For a, b in Q put a ~^Q b if a_i = b_i and g(a) o delta_i ~ g(b) o delta_i for some g in G_S with g(a_i) = z. Such g exists, since a_i and z are i-th entries of tuples of Q. The condition does not depend on g: two choices differ by an element of G_{S u {z}}, and ~ is invariant under it. Also g(a) o delta_i is in Theta. For a fixed value y of the i-th entry, ~^Q is the pull-back of ~ by the bijection a -> g(a) o delta_i from {a in Q : a_i = y} onto Theta; so ~^Q is an equivalence relation. It is G_S-invariant (replace g by g h^{-1}). On the tuples with z at position i it corresponds to ~ under I_z (take g = 1); so it is not equality, and its classes there are the sets I_z(C) for the classes C of ~. Since v is in BLin^eq_F(Q), the sum of w over C, which is the sum of v over I_z(C), is 0. (2) Let j be a position of Theta and j' = delta_i(j). For t in Theta, the set S u {z} u (t \ j) equals X_{j'}(I_z(t)). So I_z maps the R_j-class of t (for the base S u {z}) onto the R_{j'}-class of I_z(t); this class consists of tuples with z at position i, since j' is not i. So the class sums of w are class sums of v. ∎

**Lemma 2.9 (decomposition along Xi).** Let Q be an S-orbit of length m >= 1.
1. Every cog lies in Lin_F c for one class c of Xi.
2. If v is in BLin^loc_F(Q), then its restriction v|_c to every class c of Xi is in BLin^loc_F(Q).
3. Hence BLin^loc_F(Q) = Cog_F(Q) if and only if, for every class c of Xi, every vector of BLin^loc_F(Q) supported in c is a linear combination of cogs that lie in c.

*Proof.* All three claims follow from the definitions. (1) is Corollary 2.4 (2). (2) Every R_j-class lies in one class of Xi. (3) follows from (1) and (2). ∎

**Remark 2.10 ((O3), not used).** If the age is a Ramsey class, then acl^eq = dcl^eq over finite sets. Indeed, let e be an imaginary with a finite orbit under G_X, X finite. The stabiliser of e is open, so G_X acts continuously on the finite discrete orbit; G_X is extremely amenable (Theorem 4.5 of the note), so it fixes a point of the orbit; the action is transitive, so the orbit has one point. (PROVED.)

---

## 3. Transport and pivots (Ramsey structures)

In this section the age of A is a Ramsey class, and A has no algebraicity. Then G_X is extremely amenable for every finite X (Theorem 4.5 of the note), and every point z outside S has a twin rule over S (Lemma 4.10 of the note).

### 3.0 The three lemmas of Chapter 4 that are used

I checked the proofs of Lemmas 4.10, 4.11 and 4.12 of the note line by line. In Lemma 4.10, Step 2 chooses z* = pi*(z) outside D* and puts tau(D_k) = the G_{D_k}-orbit of z*; (t1), (t2) and (t3) hold for the finitely many sets D_k, and the compactness argument is correct. In Lemma 4.12 (b), the identity pi''_j(F) = E holds, with F = D' u {b''_k : k ≠ j} and E = (D' \ {a_j}) u b''; so (t4) and (t1) give epsilon_j, and hat-pi_j is a switch at the position of a_j; (c) is correct. I found no error. I use one consequence of the proof of Lemma 4.11: *if z' is in tau(D) for a twin rule tau for z over S, then (z, z') is a twin pair over every set X with S contained in X and X contained in D \ {z}.* Indeed, z' is in O_X(z) by (t2); for a finite set D_1 containing X u {z}, choose z'' in tau(D u D_1); by (t2) some automorphism fixes (D u D_1) \ {z} and maps z to z''; by (t3) and (t1) some element of G_D maps z'' to z', and it fixes X u {z}; so (z, z'') is in the G_X-orbit of (z, z').

### 3.1 Transport

**Lemma 3.1 (one step).** Let Q be an S-orbit of length m >= 2, let i be a position, z = c_i for some c in Q, and Theta = Theta_{i,z}. Let tau be a twin rule for z over S. Let w be in Cog_F(Theta) (for the base S u {z}), and let P be the set of atoms of w. Let z' be in tau(S u {z} u P). Then I_{z'}(t) is in Q for every t in the support of w, and I_z(w) - I_{z'}(w) is in Cog_F(Q).

*Proof.* We write w as a combination of cogs, move the extra points of these cogs by an element of G_{S u {z} u P}, and apply Lemma 4.12 of the note to each cog. Write w = sum_r alpha_r cog(a^r, b^r) with (a^r, b^r) in duo orbits Delta_r of Theta, for the base S u {z}. Let D be the union of S u {z} u P and of the entries of all a^r, b^r. Choose y in tau(D). By (t3), y is in tau(S u {z} u P). By (t1), this set is one orbit of G_{S u {z} u P}; choose g in this group with g(y) = z'. By (t4), applied to g in G_{S u {z}}, z' = g(y) is in g(tau(D)) = tau(g(D)). The automorphism g fixes every atom of w, so g(w) = w, and by Lemma 3.13 (3) of the note (base S u {z}),

  w = sum_r alpha_r cog(g(a^r), g(b^r)), with (g(a^r), g(b^r)) in Delta_r.

For each r, the set D_r = S u {z} u g(a^r) u g(b^r) is contained in g(D); so z' is in tau(D_r) by (t3). By Lemma 4.12 of the note, applied to (g(a^r), g(b^r)) and D_0 = D_r, the pair (I_z(g(a^r)), I_{z'}(g(b^r))) lies in a duo orbit of Q, and its cog is I_z(cog(g(a^r), g(b^r))) - I_{z'}(cog(g(a^r), g(b^r))). Summing over r gives I_z(w) - I_{z'}(w) in Cog_F(Q). Every t in the support of w is a mixed tuple [g(a^r), g(b^r)]_{K'} for some r and K'. Then I_{z'}(t) is the mixed tuple of (I_z(g(a^r)), I_{z'}(g(b^r))) for the set delta_i(K') u {i}; so it is in Q by Lemma 3.13 (1) of the note. ∎

**Lemma 3.2 (transport in a minimal block).** In the setting of Lemma 3.1, let w be in Cog_F(Theta_{i,z}) with atoms P, and let y be in [z]_{S u P}. Then I_y(t) is in Q for every t in the support of w, and I_z(w) - I_y(w) is in Cog_F(Q).

*Proof.* The pairs given by twin rules generate an invariant relation on O_{S u P}(z); by Lemma 2.2 it contains ≈_{S u P}, and we sum the steps of Lemma 3.1 along a chain. Let X = S u P and O = O_X(z).

(a) *Twin rules along the orbit of z.* Fix a twin rule tau_z for z over S. For y' in O_S(z) choose h in G_S with h(z) = y', and put tau_{y'}(D) = h(tau_z(h^{-1}(D))). This does not depend on h: two choices differ by an element of G_{S u {z}} on the right, and tau_z satisfies (t4). Conjugation preserves (t1) to (t4), so tau_{y'} is a twin rule for y' over S. If sigma is in G_S, then tau_{sigma(y')} = sigma tau_{y'} sigma^{-1}.

(b) *The vector w at the points of O.* Let y' be in O, and choose h in G_X with h(z) = y'. Then h fixes P, so h(I_z(t)) = I_{y'}(t) for t in the support of w; hence I_{y'}(t) is in Q, and h(w) = w. The automorphism h maps switches of a tuple over D (base S u {z}) to switches of its image over h(D) (base S u {y'}), as in Lemma 3.9 (5) of the note; so it maps the duo orbits of Theta_{i,z} onto those of Theta_{i,y'}, and Cog_F(Theta_{i,z}) onto Cog_F(Theta_{i,y'}). So w = h(w) is in Cog_F(Theta_{i,y'}), with the same atoms P.

(c) *The relation.* Let Psi be the set of pairs (y', y'') with y' in O and y'' in tau_{y'}(S u {y'} u P). By (b) and Lemma 3.1 (for y' and tau_{y'}), I_{y'}(w) - I_{y''}(w) is in Cog_F(Q) for every (y', y'') in Psi. By (t2), some automorphism fixes S u P and maps y' to y''; so Psi is contained in O x O. Psi is not empty, and it contains no pair (y', y'), since tau(D) does not meet D. Psi is G_X-invariant: for sigma in G_X, sigma(tau_{y'}(S u {y'} u P)) = tau_{sigma(y')}(S u {sigma(y')} u P) by (a). Let ~ be the equivalence relation on O generated by Psi. It is G_X-invariant and not equality. By Lemma 2.2 (3), ≈_X is contained in ~. So there is a chain z = y_0, ..., y_n = y in O such that (y_{l-1}, y_l) or (y_l, y_{l-1}) is in Psi for every l. In both cases I_{y_{l-1}}(w) - I_{y_l}(w) is in Cog_F(Q). Summing over l gives the claim. ∎

**Remark 3.3.** Lemma 3.2 compares with Lemma 4.13 of the note as follows. Lemma 4.13 moves an atom z of a vector v by an automorphism h that fixes all other atoms; so h(z) must lie in the minimal block of z over S and all other atoms. Lemma 3.2 moves only the tuples of v with z at position i, to a point y in the minimal block of z over S and the partners P of z at this position. It ignores the other atoms, and the new vector v - I_z(w) + I_y(w) need not be an image of v under an automorphism. For m = 1, P is empty, and Lemma 3.2 says that x - y is in Cog_F(Q) for x ≈_S y, as in Proposition 2.7. Lemma 3.2 is the higher-length analogue of this fact; it is the slice replacement of Lemma 3.42 of the note, for every arity, with twin rules in place of twin extensions.

### 3.2 Pivots

**Lemma 3.4 (pivot lemma).** Let Q be an S-orbit of length m >= 2, let v be in BLin_F(Q), and let i be a position. Let z_1, ..., z_n be the atoms of v at position i, let w_l be the slice of v at (i, z_l), and P_l the set of atoms of w_l. Suppose that every w_l is in Cog_F(Theta_{i,z_l}), and that some point y lies in [z_l]_{S u P_l} for every l. Then v is in Cog_F(Q).

*Proof.* We transport all slices to y; the result is balanced and has one atom at position i, so it is 0. Every tuple of the support of v has some z_l at position i; so v = sum_l I_{z_l}(w_l). By Lemma 3.2, every I_y(t) with t in the support of w_l is in Q, and I_{z_l}(w_l) - I_y(w_l) is in Cog_F(Q). Let W = sum_l w_l, a vector on tuples of length m - 1, and u = I_y(W). Then v - u is in Cog_F(Q). Since Cog_F(Q) is contained in BLin_F(Q) (Lemma 3.13 of the note), u is balanced. Every tuple of the support of u has y at position i. So, for every tuple t of length m - 1, the only tuple a of the support of u with a o delta_i = t is I_y(t), and u_{delta_i}(t) = u(I_y(t)) = W(t). Since u is balanced, W = 0. So u = 0, and v is in Cog_F(Q). ∎

**Definition 3.5 (pivot property).** Let Q be an S-orbit of length m >= 2 and F a finite set of tuples of Q. For a position i and a point z, let P^i_F(z) be the set of the entries other than z of the tuples a in F with a_i = z (the partners of z at position i in F). A *pivot* for F at position i is a point y that lies in [z]_{S u P^i_F(z)} for every i-th entry z of a tuple of F. The structure A has the *pivot property* (P) if, for every finite S, every S-orbit Q of length m >= 2, every class c of Xi in Q and every finite set F of tuples of c, there is a pivot for F at some position.

**Theorem 3.6.** Suppose that the age of A is a Ramsey class, that A has no algebraicity, and that A has the pivot property (P). Then BLin^eq_F(Q) = BLin^loc_F(Q) = Cog_F(Q) for every finite S, every S-orbit Q of length m >= 1 and every field F.

*Proof.* We use induction on m; the induction step uses the decomposition along Xi, the slices and the pivot lemma. The first equality is Corollary 2.6, and Cog_F(Q) is contained in BLin^loc_F(Q) by Corollary 2.4. For m = 1 the claim is Proposition 2.7. Let m >= 2, and suppose the claim for m - 1 and every finite base. Let v be in BLin^loc_F(Q). By Lemma 2.9 we may assume that v is supported in one class c of Xi. Let F be the support of v. By (P) there is a position i with a pivot y for F. Let z be an atom of v at position i, with slice w. By Lemma 2.8 (2), w is in BLin^loc_F(Theta_{i,z}), for the base S u {z}; by the induction hypothesis, w is in Cog_F(Theta_{i,z}). The atoms of w are exactly P^i_F(z). So the hypotheses of Lemma 3.4 hold, and v is in Cog_F(Q). ∎

**Remark 3.7 (a variant that also covers Chapter 4).** Let v be in BLin^loc_F(Q), supported in a class c of Xi, let e be the class c as an imaginary, and let K = {pi in G_S : pi(v) - v is in Cog_F(Q)}. The group G_{S,e} (the automorphisms in G_S that map c onto c) is open, hence extremely amenable, and it is transitive on c. The twin moves of Lemma 4.13 of the note lie in K and in G_{S,e}: such a move fixes T \ {z} and maps z to a point of [z]_{S u (T \ {z})} (Section 3.0); by Lemma 2.1 (2) this point lies in [z]_{X_j(a)} for every tuple a of the support with a_j = z, so the move maps a to an R_j-related tuple, and it maps c onto c. So the proofs of Lemma 4.7 and Theorem 4.14 of the note go through, with G_S replaced by G_{S,e}, if the following holds: (RLS) for every finite T, every G_{S,e}-invariant equivalence relation on the G_{S,e}-orbit of a tuple that enumerates S u T has least supports (with "supports" defined by G_{S,e}). Then K contains G_{S,e}, the only orbit of G_{S,e} that meets the support of v is c, the sum of v over c is 0, and Lemma 5.0 gives v in Cog_F(Q). If A has least supports, (RLS) holds. A proof of (MS^eq) under "(P) or (RLS) for each class c of Xi" combines both arguments. I have not proved (RLS) for any structure without least supports. (RLS) fails for the C-relation, where (P) holds: for m = 1 and S empty, Xi has one class (Lemma 4.5), and (RLS) is then least supports up to every length, which fail at length 2 (Section 4.2); Section 5 shows the effect.

**Remark 3.8 ((P) is not necessary).** (P) fails in the universal homogeneous permutation, which has least supports and satisfies (MS) by Theorem 3.48 of the note: Section 7 (run "permpat") finds balanced vectors whose supports have no pivot at any position. It also fails in the convexly ordered equivalence relation with two extra generic orders, where Section 7 certifies (MS^eq) on windows for such vectors.

---

## 4. Structures without least supports that satisfy (P)

### 4.1 The convexly ordered equivalence relation

Let CE = (Q x Q, E, <), where < is the lexicographic order and (r, s) E (r', s') if r = r'. By [KPT], Section 6 (A), text before Theorem 6.6, CE is the Fraïssé limit of the class of finite convexly ordered equivalence relations (finite (X, E, <) in which every class of E is an interval of <); every class is a dense order without endpoints, and so is the set of classes. Its age is a Ramsey class: [KPT], Theorem 6.6 (Aut(CE) is extremely amenable) and Corollary 6.8 (CITED; I read both in `scratchpad/dl/kpt/kpt.txt`). It has no algebraicity: by part (a) of the proof of Lemma 4.1 below, which uses only homogeneity, every orbit O_X(z) contains an infinite interval. It does not have least supports up to length 1, by the argument of Example 1.41 (2) of the note (`eg:least-supports`): a class is supported by each of its points but not by the empty set.

**Lemma 4.1 (minimal blocks in CE).** Let X be finite, z outside X, and C the class of z.
1. If C meets X, then [z]_X is the set I of points of C that are not separated from z by a point of X n C (an open interval of C).
2. If C does not meet X, then [z]_X = C.

*Proof.* We show that I (in case (2): I = C) lies in O_X(z), contains every twin partner of z, and that its stabiliser is transitive on its increasing pairs. (a) Let y be in I. The map that fixes X and sends z to y preserves E and <: y and z have the same class, and they lie on the same side of every point of X (of X n C by the definition of I, and of the other points of X since classes are intervals). By homogeneity it extends to an element of G_X. So I is contained in O_X(z). (b) Let (z, z') be a twin pair over X. Choose a point d of C other than z, with d in X in case (1). There is an automorphism pi that fixes X u {d} and maps z to z'' with (z, z'') in the G_X-orbit of (z, z'). Then z'' E d, so z'' is in C; in case (1), pi fixes X n C and preserves <, so z'' is in I. The property "z'' lies in I(z)" (the set I defined from z) is G_X-invariant; so z' is in I. Hence [z]_X is contained in I. (c) Let u < u' and w < w' be points of I. The map that fixes X and sends u, u' to w, w' is an isomorphism of finite substructures, by the argument of (a). It extends to g in G_X, and g(I) = I, since g(u) = w lies in I. The same holds for decreasing pairs. By Lemma 2.2 (1) and (b), some pair of points of I, increasing or decreasing, is a twin pair over X; by (c), all pairs of this kind are twin pairs. So every two distinct points of I are ≈_X-related, and [z]_X = I. ∎

**Proposition 4.2.** CE has the pivot property (P), with the position i = 1 for every S, Q, c and F.

*Proof.* The blocks of the first entries are intervals of one class with one common lower end. Let F be a finite set of tuples of a class c of Xi, and let z_1, ..., z_n be the first entries of the tuples of F, with partner sets P_l = P^1_F(z_l). All partners are larger than z_l, since the tuples are increasing.

(a) *All z_l lie in one class C, and in one interval of C cut out by S.* By Lemma 4.1, a minimal block of a point lies in its class, and inside the interval of its class cut out by S. A step of R_1 replaces the first entry by a point of its minimal block over a set that contains S; a step of R_j with j >= 2 does not change the first entry. So all first entries of the tuples of c lie in one class C and in one interval J of C cut out by S n C (or J = C if S does not meet C).

(b) *The blocks.* All tuples of F have the same type over S. So either no tuple of F has an entry other than the first one in C, or every tuple of F has one. Suppose first that S n C is empty and that no tuple of F has another entry in C. Then C does not meet S u P_l, and [z_l]_{S u P_l} = C for every l by Lemma 4.1 (2). Otherwise C meets S u P_l for every l, and by Lemma 4.1 (1), [z_l]_{S u P_l} is the set of points of C strictly between s and u_l, where s is the largest point of S n C below J (or "minus infinity" in C), and u_l is the smallest point of (S u P_l) n C above z_l (or "plus infinity"). The lower end s is the same for all l, since the points of P_l are larger than z_l.

(c) In the first case, every point of C is a pivot. In the second case, s < z_l < u_l for every l; so s is smaller than the smallest u_l, and every point of C between s and this u_l is a pivot (C is dense). ∎

**Corollary 4.3.** For CE, BLin^eq_F(Q) = BLin^loc_F(Q) = Cog_F(Q) for every finite S, every S-orbit Q and every field F. (PROVED, by Theorem 3.6 and Proposition 4.2; the Ramsey property is CITED.)

**Example 4.4 (the case m = 2 by hand, S empty).** There are two orbits of increasing pairs.
- Q_N = {(x, y) : x < y, x and y in different classes}. By Lemma 4.1 (2), the R_1-class of (x, y) is C_x x {y} and the R_2-class is {x} x C_y, where C_x is the class of x. The classes of Xi are the sets C x C' for classes C < C'. A vector of BLin^eq_F(Q_N) supported in C x C' is a function on a finite grid with vanishing row sums and column sums; it is a linear combination of the functions (x, y) - (x', y) - (x, y') + (x', y') with x ≠ x' in C and y ≠ y' in C'. These are cogs: a point of a class can be moved inside its class by an automorphism that fixes every other given point, so every such pair ((x, y), (x', y')) lies in a duo orbit. This part needs neither the Ramsey property nor Section 3.
- Q_E = {(x, y) : x < y, x E y}. By Lemma 4.1 (1), the R_1-class of (x, y) is {(x', y) : x' in C, x' < y} and the R_2-class is {(x, y') : y' in C, y' > x}; so BLin^eq_F(Q_E) = BLin_F(Q_E), and the classes of Xi are the sets of increasing pairs of one class. Inside one class this is the case of Ord. Proposition 4.2 gives a pivot below all partners, and Lemma 3.4 applies. (For S empty this case also follows from the result for Ord: Remark 2.15 and Theorem 3.25 of the note.)
For Q_N, BLin_F(Q_N) is strictly larger than BLin^eq_F(Q_N): if x, x'' lie in two different classes, and y, y' lie in two different classes above both, then (x, y) - (x'', y) - (x, y') + (x'', y') is balanced, but its sum over the R_1-class C_x x {y} is 1. This is the phenomenon of Example 2.17 of the note, one length higher.

### 4.2 The convexly ordered binary branching C-relation

Let 𝒞 be the class of finite structures (Y; C, <) such that Y is the set of leaves of a finite rooted tree in which every inner node has exactly two children; C(a; b, c) holds if a is not b, a is not c, and the youngest common ancestor yca(b, c) is a proper descendant of yca(a, b); and < is a linear order of Y in which the leaves below every node form an interval. This is the class of finite substructures of the dense binary branching C-relation (B; |) of [Bod12], Section 4.1, expanded by a compatible order ([Bod12], Example 8.1.8). Let A = (L; C, <) be its Fraïssé limit. Its age is a Ramsey class: [Bod12], Example 8.1.8 (CITED; I read the statement in `scratchpad/dl/bod/bod.txt`, lines 7113 to 7124; it attributes the result to Milliken, Theorem 4.3 in his paper, and to Bodirsky and Piguet); also [B14], list of Ramsey classes on page 2 (CITED). I use the following standard facts on A; each has a short proof in a finite tree that contains the points involved.

- (F1) A is homogeneous, its age is 𝒞, and A is dense: below every node of the tree of a finite substructure, A has infinitely many leaves (extension property).
- (F2) For a point x, the relation "u = u' or C(x; u, u')" is an equivalence relation on L \ {x}; we write u ~_x u'. (In a finite tree: u ~_x u' means that u and u' lie below the same child of yca(x, u).)
- (F3) For a finite non-empty set X and a point z outside X, let K_X(z) be the set of all u outside X with u ~_x z for every x in X. It is the set of leaves below the child towards z of the youngest node among the nodes yca(x, z), x in X. So K_X(z) is an infinite interval of <, and K_X(u) = K_X(z) for every u in K_X(z). If X is contained in Y, then K_Y(z) is contained in K_X(z); and K_{X u Y}(z) = K_X(z) n K_Y(z).
- (F4) For X and z as in (F3), and u < u', w < w' in K_X(z), the map that fixes X and sends u, u' to w, w' is an isomorphism of finite substructures (the relations of u, u' to X are those of z, both C(x; u, u') and C(x; w, w') hold for x in X, and the order relations to X agree since K_X(z) is an interval that does not meet X). So K_X(z) is contained in O_X(z), and the stabiliser of K_X(z) in G_X is transitive on the increasing pairs of K_X(z), and on the decreasing pairs.
- (F5) If x, y, w are distinct and y ~_x w, then for every point u outside {x, y, w}: u ~_w x if and only if u ~_y x. (In a finite tree, yca(y, w) is a proper descendant of yca(x, w) = yca(x, y) =: n, and both conditions say that yca(u, x) is a proper descendant of n.)
- (F6) Aut(A) is transitive on the increasing pairs (all 2-point structures with u < u' are isomorphic); so Aut(A) is primitive on L.

By (F3) and (F4), every orbit O_X(z) with X non-empty contains the infinite set K_X(z), and O_∅(z) = L; so A has no algebraicity.

**Lemma 4.5 (minimal blocks in the C-relation).** Let X be finite and z outside X. If X is not empty, then [z]_X = K_X(z). If X is empty, then [z]_X = L.

*Proof.* As for Lemma 4.1. For X empty, (F6) and Lemma 2.2 (3) give ≈ = L x L. Let X be non-empty. By (F4), K_X(z) is contained in O_X(z). Let (z, z') be a twin pair over X. Choose u in K_X(z) other than z (F3). There is an automorphism pi that fixes X u {u} and maps z to z'' with (z, z'') in the G_X-orbit of (z, z'). Then pi maps K_X(z) = K_X(u) onto K_X(pi(u)) = K_X(u); so z'' is in K_X(z), and so is z', since "z' lies in K_X(z)" is a G_X-invariant property of (z, z'). So [z]_X is contained in K_X(z). By Lemma 2.2 (1), some increasing or decreasing pair of points of K_X(z) is a twin pair over X; by (F4), all pairs of this kind are twin pairs. So [z]_X = K_X(z). ∎

**Lemma 4.6 (classes of Xi are products of cones).** Let Q be an S-orbit of length m >= 2, let a be in Q, and put C_j(a) = [a_j]_{X_j(a)} = K_{X_j(a)}(a_j) for j = 1, ..., m. Then C_j(b) = C_j(a) for every b in the class c of a under Xi; the sets C_1(a), ..., C_m(a) are pairwise disjoint; and c is the set of all tuples (y_1, ..., y_m) with y_j in C_j(a) for every j.

*Proof.* We show that one step of R_j does not change the cones; then we reach every tuple of the product by m steps. Let y be in C_j(a) and b = a[j -> y]. Then X_j(b) = X_j(a), and C_j(b) = K_{X_j(a)}(y) = C_j(a) by (F3). Let k ≠ j. Then X_k(b) = (X_k(a) \ {a_j}) u {y}. Since a_k is in X_j(a), we have y ~_{a_k} a_j. By (F5) (with x = a_k, w = a_j), a point u outside X_k(a) u X_k(b) satisfies u ~_{a_j} a_k if and only if u ~_y a_k. Also y is not in C_k(a): otherwise y ~_{a_j} a_k and y ~_{a_k} a_j would both hold, that is C(a_j; y, a_k) and C(a_k; y, a_j), which contradict each other by the axioms (C1) and (C2) of [Bod12], Section 4.1. In the same way a_j is not in C_k(b). So C_k(b) = C_k(a). Hence the cones are constant on c. Disjointness: if u were in C_k(a) n C_l(a) with k ≠ l, then u ~_{a_l} a_k and u ~_{a_k} a_l, a contradiction as before. Finally, let y_j be in C_j(a) for every j. The tuples a, a[1 -> y_1], a[1 -> y_1][2 -> y_2], ... are joined by steps of R_1, R_2, ..., since the cones do not change; the last one is (y_1, ..., y_m), and it is in Q. Conversely, every tuple of c has its j-th entry in C_j(a). ∎

**Proposition 4.7.** The convexly ordered binary branching C-relation has the pivot property (P), at every position.

*Proof.* The minimal block of a first entry over its partners is the cone C_1 itself. Let F be a finite set of tuples of a class c of Xi, let C_1, ..., C_m be the cones of Lemma 4.6, and let z be a first entry of a tuple of F, with partners P = P^1_F(z). By Lemma 4.5 and (F3), [z]_{S u P} = K_{S u P}(z) is the intersection of the sets K_{X_1(b)}(z) over the tuples b of F with b_1 = z, since S u P is the union of the sets X_1(b). Each of these sets is C_1(b) = C_1. So [z]_{S u P} = C_1 for every z, and every point of C_1 is a pivot. The same argument works at every position. ∎

**Corollary 4.8.** For the convexly ordered binary branching C-relation, BLin^eq_F(Q) = BLin^loc_F(Q) = Cog_F(Q) for every finite S, every S-orbit Q and every field F. (PROVED, by Theorem 3.6 and Proposition 4.7, with the facts (F1) to (F6) and the CITED Ramsey property.)

For m = 2 and S empty, Lemma 4.6 says: the classes of Xi are the sets L_n x R_n, where n is a node (the meet of the two entries) and L_n, R_n are its two cones; and the invariant relation "same meet", which is not a coordinate equivalence, is Xi itself. So the C-relation has least supports up to length 1 but not up to length 2 (Lemma 1.40 of the note). For the orbit Q of increasing pairs, BLin_F(Q) is strictly larger than Cog_F(Q): if x < x' < y < y' and x', y form a cherry (C(x; x', y)), then (x, y) - (x', y) - (x, y') + (x', y') is balanced, but x' is not in K_{{y}}(x), so its sum over the R_1-class of (x, y) is 1. So the conclusion W = Ŵ fails for d = 2 (Theorem 3.25 of the note), while BLin^eq_F(Q) = Cog_F(Q).

**Proposition 4.9 (nested convex equivalence relations).** Let k >= 1, and let N_k = Q^{k+1} with the lexicographic order and the equivalence relations E_1, ..., E_k, where two points are E_i-equivalent if they agree in the first k + 1 - i coordinates (so E_1 is the finest; N_1 = CE). Then N_k is homogeneous, its age is a Ramsey class, it has no algebraicity, it has the pivot property (P) at position 1, and BLin^eq_F(Q) = Cog_F(Q) for every finite S, every S-orbit Q and every field F.

*Proof.* The minimal blocks are as in CE, with the E_1-classes in place of the classes. Homogeneity is a back-and-forth argument, as for CE. *Ramsey property* (sketch, following [KPT]): an automorphism of N_k permutes the E_k-classes by an automorphism of (Q, <) and maps each E_k-class onto its image by an isomorphism of copies of N_{k-1}; as in the proof of [KPT], Theorem 6.6, this gives a topological isomorphism of Aut(N_k) with Aut(Q, <) ⋉ Aut(N_{k-1})^Q. By induction on k (Aut(N_0) = Aut(Q, <) is extremely amenable, [KPT], Theorem 6.5) and [KPT], Lemma 6.7 (ii) and (iii), Aut(N_k) is extremely amenable; by [KPT], Theorem 4.8, the age is a Ramsey class. *Minimal blocks.* Let X be finite, z outside X, and C the E_1-class of z. The proof of Lemma 4.1 carries over word by word, with "class" read as "E_1-class": if C meets X, then [z]_X is the set of points of C not separated from z by a point of X n C; otherwise [z]_X = C. (In (a), a point y of this set has the same E_i-relations and order relations to the points of X as z, since every E_i-class is an interval; in (b), a switch that fixes a point of C keeps z in C; (c) is unchanged.) No algebraicity follows from (a). *(P) and the conclusion.* The proof of Proposition 4.2 uses only this description of the minimal blocks and that C is a dense order without endpoints. So it gives (P) at position 1, and Theorem 3.6 gives the conclusion. ∎

**Remark 4.10 (other structures).** For CE with two extra generic orders (Ramsey by [B14], Theorem 1.3, CITED), (P) fails (Section 7). For the C-relation with a generic graph (Ramsey by [B14], Corollary 1.8, CITED), the tests of Section 7 found no failure of (P), but I have no proof of (P). For both structures I have only computational evidence for (MS^eq).

---

## 5. The group K, and why the crux of (O5) fails

Let Q be an S-orbit of length m >= 1, let v be in BLin^eq_F(Q) with set of atoms T, and let K be the set of all pi in G_S with pi(v) - v in Cog_F(Q). As in Step 1 of the proof of Theorem 4.14 of the note, K is a subgroup of G_S that contains G_{S u T}. For z in T, let beta_z = [z]_{S u (T \ {z})}, the minimal block of z over the other atoms.

**Lemma 5.0 (Lemma 4.6 of the note for a subgroup; the analogue stated in (O5)).** Let Gamma be an extremely amenable subgroup of G_S (with the topology of Convention 4.2 of the note), let U be a Gamma-invariant subspace of Lin_F Q, and let v be in Lin_F Q with pi(v) - v in U for every pi in Gamma. Suppose that the sum of v over every Gamma-orbit of Q is 0. Then v is in U.

*Proof.* We repeat the proof of Lemma 4.6 of the note with Gamma in place of Aut(A/X). Steps 1 to 3 use only that Gamma acts continuously and fixes v modulo U; the proof of continuity in Step 3 holds for every subgroup of Aut(A). In Step 4, a Gamma-invariant chi satisfies chi(lambda a) = chi(lambda a_O) for every a in a Gamma-orbit O and a fixed a_O in O. So chi(v) is the sum, over the finitely many orbits O that meet the support of v, of chi((sum of v over O) a_O) = chi(0) = 0, which contradicts (y3). ∎

Every open subgroup of G_S is extremely amenable if the age is a Ramsey class (Theorem 4.5 of the note and [BPT13], Lemma 13, as in its proof). This lemma is used in Remarks 3.7 and 5.4.

**Lemma 5.1 (the first step of (O5)).** Let z be in T, and let H = G_{S u (T \ {z})}. Suppose that K n H contains an element h with h(z) ≠ z. Then K contains every g in H with g(beta_z) = beta_z.

*Proof.* We read off a block system from the subgroup K n H, and use that beta_z is the smallest block. Let M = K n H; it contains H_z = G_{S u T}. For g, g' in H put g(z) ~ g'(z) if g^{-1} g' is in M. This is well defined, since H_z is contained in M; it is an equivalence relation on O_{S u (T \ {z})}(z), since M is a group; and it is H-invariant. Its class of z is M(z), which contains h(z) ≠ z. By Lemma 2.2 (3), beta_z is contained in M(z). Let g be in H with g(beta_z) = beta_z. Then g(z) is in beta_z, so g(z) = k(z) for some k in M; then k^{-1} g is in H_z, which is contained in M, and g is in M. ∎

If the age is a Ramsey class and the slices of v at z are in Cog over S u {z}, Lemma 4.13 of the note gives such an h (its image h(z) lies in beta_z by Section 3.0). By Lemma 2.8 and induction this applies to every atom; this is (O5). The next proposition shows that this information does not suffice.

**Proposition 5.2 (the crux is false as stated).** Let A be the convexly ordered binary branching C-relation (Section 4.2), S = ∅ and m = 1, so Q = L. Let z_1 < z_3 be points, T = {z_1, z_3}, and v = z_1 - z_3. Let Lc = K_{{z_3}}(z_1) and Rc = K_{{z_1}}(z_3) (the two cones at the meet of z_1 and z_3), and let K' be the set of all g in Aut(A) with g(Lc) = Lc. Then:
1. v = cog(z_1, z_3) is in Cog_F(Q), so the true group K is Aut(A).
2. K' is a subgroup that contains G_T, the group G_{{z_3}, beta_{z_1}} and the group G_{{z_1}, beta_{z_3}} (here G_{X, beta} is the set of elements of G_X that map beta onto beta). So K' contains all twin moves of both atoms and the whole conclusion of Lemma 5.1.
3. For every subgroup Gamma of K', the sum of v over the Gamma-orbit of z_1 is 1. In particular no extremely amenable open subgroup of K' has vanishing orbit sums for v.

*Proof.* Every twin move fixes one atom and keeps the other one in its cone, so it does not move the cone Lc. (1) Let D be a finite set that contains z_1. By (F1) and (F3), the infinite interval K_{D \ {z_1}}(z_1) (or L, if D = {z_1}) contains a point z'' > z_1 (extension property). As in (F4), the map that fixes D \ {z_1} and sends z_1 to z'' is an isomorphism of finite substructures; it extends to an automorphism pi. The pair (z_1, pi(z_1)) is increasing, so it lies in the orbit of (z_1, z_3) by (F6). Hence (z_1, z_3) lies in a duo orbit (Lemma 3.12 of the note), and v = cog(z_1, z_3). For every pi in Aut(A), pi(v) - v has coefficient sum 0, so it is in Cog_F(Q) by Proposition 2.7, since ≈_∅ = L x L (Lemma 4.5). So K = Aut(A). (2) By Lemma 4.5, beta_{z_1} = [z_1]_{{z_3}} = Lc and beta_{z_3} = Rc. An element of G_{{z_3}} that maps Lc onto Lc is in K' by definition; this covers G_T, since g in G_T maps K_{{z_3}}(z_1) onto itself. Let g be in G_{{z_1}} with g(Rc) = Rc. Then g(Lc) = K_{{g(z_3)}}(z_1). Since g(z_3) is in Rc = K_{{z_1}}(z_3), we have g(z_3) ~_{z_1} z_3, and (F5) (with x = z_1, w = z_3, y = g(z_3)) shows that u ~_{z_3} z_1 if and only if u ~_{g(z_3)} z_1, for every u outside {z_1, z_3, g(z_3)}. Neither z_3 nor g(z_3) lies in these two sets. So K_{{g(z_3)}}(z_1) = K_{{z_3}}(z_1) = Lc, and g is in K'. The twin moves of Lemma 4.13 of the note fix one atom and map the other one into its minimal block over the first (Section 3.0); so they lie in these two groups. (3) The Gamma-orbit of z_1 lies in Lc, and Lc n T = {z_1}, since z_3 is not in K_{{z_3}}(z_1). So the sum of v over this orbit is v(z_1) = 1. ∎

So the deduction asked for in the task ("from: K contains Aut(A/S u T) and moves each atom by twin moves, deduce vanishing orbit sums for a suitable extremely amenable open subgroup inside K") is impossible in general: K' satisfies the hypotheses and admits no such subgroup. The obstruction is the imaginary "meet of z_1 and z_3", which every twin move fixes; it is definable from the two atoms together but from neither alone. In Chapter 4 the least supports exclude such imaginaries (Lemma 4.7). The C-relation has least supports up to length 1 (by (F6)) but not up to length 2; so the example also shows that Lemma 4.7 needs least supports up to length |S u T|, even for m = 1, where (MS) itself holds (Corollary 3.27 of the note).

**Remark 5.3 (moves that fix all other atoms are not enough either).** K contains every automorphism that fixes T \ {z} and maps z into [z]_{S u P(z)}, where P(z) is the set of all partners of z: for m = 1 by Proposition 2.7, and for m >= 2 by Lemmas 3.2 and 2.1 (2), applied at every position of z, if the slices of v at z are in Cog over S u {z}. This is more than Lemma 5.1 gives. Still, take a node of A with cones Lc < Rc (as in Proposition 5.2), points z_1, z_2, z_3 in Lc and z_4, z_5, z_6 in Rc, and v = z_1 + z_2 - z_3 - z_4 + z_5 - z_6. Here m = 1, P(z) is empty and [z]_∅ = L, so these moves are all of G_{T \ {z}}. Every set T \ {z} contains a point x of Lc and a point x' of Rc, and Lc = K_{{x'}}(x) by (F3); so every element of G_{T \ {z}} maps Lc onto Lc. Let Gamma be any subgroup of the stabiliser of Lc (for example the group generated by these moves). The Gamma-orbits partition Lc, and the sum of v over Lc is v(z_1) + v(z_2) + v(z_3) = 1, in every field; so some Gamma-orbit has a non-zero sum of v. But v has coefficient sum 0, so v is in Cog_F(Q) (Proposition 2.7 and Lemma 4.5). The transports of Lemma 3.2 that change the configuration of the atoms (for example, moving z_1 into Rc) are not automorphisms; the pivot lemma uses them.

**Remark 5.4 (m = 1 by the K-method).** For m = 1 the method works after two changes, and then it is Proposition 2.7. (a) Use the moves of Lemma 3.2, not only those of Lemma 4.13: for m = 1, pi(v) - v is in Cog_F(Q) for every pi in G_S with pi(x) ≈_S x for all x in T (sum of the differences pi(x) - x). (b) Decompose v along the classes of ≈_S = Xi (Lemma 2.9). For the part v_c of v on one class c, K contains G_{S,c} (the automorphisms in G_S that map c onto c), which is open, hence extremely amenable, and transitive on c; the sum of v_c over c is 0; Lemma 5.0 gives v_c in Cog_F(Q). Without (a), the method fails by Proposition 5.2. Without (b), one needs a subgroup of K whose orbits do not split the classes of ≈_S that meet T; the stabiliser of all these classes can split a class when the structure has a relation between points and classes (for example the generic structure with an equivalence relation and a binary relation R(x, y) that depends only on x and the class of y; I have not checked whether it has a Ramsey order expansion).

**Remark 5.5 (m = 2 in CE).** For CE and m = 2 the transport and pivot proof is Example 4.4. I have not determined whether the K-method alone (with the moves of Lemma 3.2 and the decomposition along Xi) suffices for CE; Remark 3.7 would need (RLS) for CE.

---

## 6. The general case

**6.1 What a general proof would need.** Theorem 3.6 reduces (MS^eq) to the existence of pivots. In general the rows z of a vector at a position i have minimal blocks [z]_{S u P(z)} over different partner sets, and these blocks need not meet: the computations of Section 7 find many finite sets of tuples in one class of Xi without a pivot at any position, in the structure with two extra generic orders and in the universal permutation. For supports of vectors of BLin^loc, pivots exist more often, but not always (Section 7, runs with "parts without a pivot"). In such cases one must combine transports at several positions before a pivot appears, as the normal forms of Chapter 3 of the note do for the universal permutation. I do not know a general way to do this. The K-method of Chapter 4 cannot replace it without a form of least supports (Section 5).

**6.2 The Ramsey hypothesis is needed.** The structure A_1 of Remark 2.24 of the note (`rmk:conj-false`) has no algebraicity and least supports up to length 2 (the note; up to every length by `proof/09-least-supports.md`), and its age is not a Ramsey class. Since A_1 has only coordinate equivalences up to length 2 (Lemma 1.40 of the note), BLin^eq_F(Q) = BLin_F(Q) for every orbit Q of length 2 (S empty). The conclusion W = Ŵ fails for d = 2, and BLin_F = Cog_F holds for length 1 (Corollary 3.27 of the note); so, by Theorem 3.25 of the note, BLin_F(Q) ≠ Cog_F(Q) for some orbit Q of length 2. So (MS^eq) fails without the Ramsey hypothesis (CITED from the note).

**6.3 A dual form (Ramsey structures).** Let the age be a Ramsey class. The structure A with constants for the points of S is homogeneous, and its automorphism group G_S is extremely amenable (Theorem 4.5 of the note); by [KPT], Theorem 4.8, its age is a Ramsey class. So [Eva26], Corollary 1.5 (CITED), applies to it, with the sort W = Q and the submodule Cog_F(Q): a vector v of Lin_F Q with atoms T is in Cog_F(Q) if and only if h(v) = 0 for every G_{S u T}-invariant function h : Q -> F that vanishes on all cogs. Hence (MS^eq) is equivalent to: *for every finite T, every G_{S u T}-invariant function on Q that vanishes on all cogs vanishes on every vector of BLin^loc_F(Q) with entries in T.* For one T this is a finite linear problem: such an h is constant on each of the finitely many G_{S u T}-orbits of Q, and the condition "h vanishes on all cogs" is one linear equation for each of the finitely many G_{S u T}-orbits of duo pairs. A sufficient condition is that every such h is a sum h_1 + ... + h_m, where h_j is G_{S u T}-invariant and constant on the classes of R_j. I have not used this form; it may be the right setting for a general proof.

**6.4 The reconstruction step (O6).** Theorem 3.6 concerns orbits of real tuples. To conclude W = W^eq from (MS^eq), one also needs an analogue of Proposition 3.24 of the note (`prop:reconstruction`) for the imaginary local coefficients. Its proof lifts cogs from local coefficients by switches (Lemma 3.23 of the note), which do not exist on imaginary sorts (O6). I did not treat this step. Task G2 (`proof/11c-imaginaries-reconstruction.md`, in progress when this report was written) treats it.

---

## 7. Experiments (COMPUTED)

**Program.** `experiments/local-coefficients/examples/imaginary_main_step.rs` (Rust; it uses the exact linear algebra of the crate). Build and run with

```bash
cd experiments/local-coefficients
cargo build --release --example imaginary_main_step
target/release/examples/imaginary_main_step MODEL K M CLASSES PER_CLASS EXTRA TRIALS SEED FIELD
```

The documentation at the top of the file explains the arguments.

**Method.** The base is S = ∅. A *window* W is a finite substructure; its first points form the set T. For each orbit Q (isomorphism type of increasing m-tuples, by homogeneity) that has tuples in T, the program:
1. computes a basis of BLin^loc_F(Q) n Lin_F Q_T, where Q_T is the set of tuples of Q with entries in T, from the classes of R_1, ..., R_m restricted to Q_T (the minimal blocks are those of the infinite structure: Lemmas 4.1 and 4.5, and their analogues below);
2. inserts every cog cog(a, b) with a, b tuples of Q with entries in W, into a sparse echelon form; (a, b) is accepted if its 2m entries are distinct and b_j lies in the minimal block of a_j over the other 2m - 2 entries, for every j;
3. tests each basis vector for membership in the span of these cogs. A positive answer is a *certificate*: the vector is in Cog_F(Q);
4. control: tests the balanced vectors of Lin_F Q_T outside BLin^loc; none of them may be in the span, since every cog is in BLin^loc (Corollary 2.4);
5. pivot test: for the basis vectors and 20 random combinations of them, split the support by classes of Xi and test (P) (Definition 3.5) in the infinite structure; also for 50 random subsets of Q_T.

*Soundness of the criterion in step 2.* Suppose that the 2m entries of (a, b) are distinct and that b_j is in the minimal block of a_j over the other 2m - 2 entries, for every j. In the structures used here, the minimal block of a point over a finite set X consists of the points that are "infinitely close" to it relative to X: same class and same position relative to X in every order (CE and its superpositions with orders), the same cone (C-relation), and in addition the same adjacency to X (graph). Then the type of (a, b) over S is determined by the type of a and, for each j, by the relations between a_j and b_j. For a finite set D containing a, choose b''_j infinitely close to a_j relative to D and to the other b''_k, with the relation of b_j to a_j (density, genericity). The map that fixes D \ {a_j} and the other b''_k and sends a_j to b''_j is an isomorphism of finite substructures; by homogeneity it extends to an automorphism. So b'' is a switch of a over D with (a, b'') in the orbit of (a, b), and (a, b) lies in a duo orbit by Lemma 3.12 of the note. For CE and the C-relation this argument uses only Lemmas 4.1 and 4.5. For the superpositions with orders or a graph and for the permutation, the descriptions of the minimal blocks and the genericity are standard properties of free superpositions; I have not written them out.

**Models.** `ce K`: CE with K extra generic linear orders (K = 0: Section 4.1; K >= 1: Ramsey by [B14], Theorem 1.3, CITED; no least supports, since the classes are still imaginaries). `cepat 2`: as `ce 2`, with T built around four classes and the pattern (1, 4, 2, 3), (2, 3, 1, 4) of ranks in the two extra orders, in which no position is extremal in both extra orders. `permpat 1`: the universal homogeneous permutation with T built around the pattern 2413; it has least supports and satisfies (MS) by Theorem 3.48 of the note; a control for (P). `crel G`: the C-relation of Section 4.2 (leaves of a complete binary tree of the given depth, lexicographic order), with a generic graph if G = 1 (Ramsey by [B14], Corollary 1.8, CITED).

**Results, part 1** (all orbits of the window; each line is one run; "dim" is the total dimension of BLin^loc_F(Q) n Lin_F Q_T over the orbits and trials; "cert." the number of certified basis vectors; "ctrl" is the number of balanced vectors outside BLin^loc and, after the slash, how many of them are in the span; "no pivot" counts parts of supports of tested vectors without a pivot, and parts of random subsets without a pivot):

| command arguments | field | orbits | dim | cert. | ctrl | no pivot (vectors; random subsets) |
|---|---|---|---|---|---|---|
| ce 0 2 3 3 6 10 1 | F_2, F_3, Q | 10 | 120 | 120 | 120 / 0 | 0; 0 |
| ce 0 3 3 3 6 10 2 | F_3 | 10 | 80 | 80 | 0 / 0 | 0; 0 |
| ce 0 3 4 2 8 10 3 | F_2 | 10 | 40 | 40 | 60 / 0 | 0; 0 |
| ce 0 4 4 2 8 5 4 | F_3 | 5 | 5 | 5 | 0 / 0 | 0; 0 |
| crel 0 2 8 8 8 10 5 | F_2, F_3 | 10 | 91 | 91 | 114 / 0 | 0; 0 |
| crel 0 3 8 8 8 10 6 | F_3 | 12 | 29 | 29 | 48 / 0 | 0; 0 |
| crel 0 4 9 9 6 5 7 | F_2 | 1 | 2 | 2 | 0 / 0 | 0; 0 |
| ce 1 2 3 3 6 10 11 | F_3 | 19 | 53 | 53 | 72 / 0 | 0; 0 |
| ce 1 3 4 3 12 5 22 | F_3 | 11 | 30 | 30 | 40 / 0 | 0; 0 |
| ce 2 2 3 3 6 10 13 | F_3 | 22 | 20 | 20 | 35 / 0 | 0; 0 |
| ce 2 3 3 4 12 5 21 | F_3 | 4 | 8 | 8 | 3 / 0 | 0; 0 |
| crel 1 2 8 8 16 10 15 | F_3 | 18 | 37 | 37 | 48 / 0 | 0; 0 |
| crel 1 2 8 8 24 10 15 | Q | 19 | 34 | 34 | 38 / 0 | 0; 0 |

With a smaller window (EXTRA = 8), the run `crel 1 2 8 8 8 10 15 3` certified 29 of 30 basis vectors; with EXTRA = 16 and 24 all were certified. So a missing certificate in a small window is not evidence against (MS^eq).

**Results, part 2** (one orbit, selected with `ONLY_KEY`; M = 4, one trial, field F_3; `cepat 2 4 NOISE 7 8 1 SEED 3` with `ONLY_KEY=0,0,0,0,3,1,2,1,2,0,3`, and `permpat 1 4 NOISE 5 8 1 SEED 3` with `ONLY_KEY=1,1,1,1,3,0,2`; runs with an empty orbit are omitted):

| model | NOISE, SEED | dim | cert. | parts of tested vectors / without a pivot | random subsets without a pivot |
|---|---|---|---|---|---|
| cepat | 14; 101, 102, 103, 104, 105, 106 | 126, 112, 4, 107, 34, 164 | all | 146, 132, 24, 127, 54, 184 / 0 | 0 of 50 each |
| cepat | 16; 101, 102, 103, 104, 105, 106 | 16, 11, 36, 55, 21, 14 | all | 36, 31, 56, 75, 41, 34 / 0, **16**, 0, 0, 0, 0 | 0, 50, 0, 0, 0, 0 of 50 |
| cepat | 18; 102, 103, 104, 106 | 43, 34, 3, 80 | all | 63, 54, 22, 100 / 0 | 50, 46, 0, 0 of 50 |
| permpat | 45; 91, 92, 93 | 97, 43, 43 | all | 117, 63, 63 / **15**, 0, 0 | 50 of 50 each |
| permpat | 60; 91, 92, 93 | 6, 12, 34 | all | 26, 32, 54 / 0 | 50 of 50 each |
| permpat | 80; 91, 92 | 2, 32 | all | 21, 52 / 0, **18** | 50 of 50 each |

In the run `cepat` with NOISE 16 and SEED 102, 16 of the 31 tested vectors (11 basis vectors and 20 random combinations) have a support without a pivot at any position, and all of them are certified. So, in a Ramsey structure without least supports, vectors that Theorem 3.6 does not cover directly still lie in Cog_F(Q). The `permpat` runs show the same for the universal permutation, where (MS) is known.

**Summary.** Every basis vector of every run was certified (COMPUTED). No control failed. The pivot test detects failures (random subsets), so its zero counts for CE and the C-relation are meaningful; they agree with Propositions 4.2 and 4.7.

**Limits.** S is empty; m <= 4; the windows have at most 40 points; the minimal blocks and the duo criterion of the superpositions rest on the sketch above. Certificates prove membership in Cog_F(Q) only for the vectors tested; they say nothing about other T.

---

## 8. Open problems

1. (MS^eq) for every structure whose age is a Ramsey class and which has no algebraicity (OPEN). Section 7 supports it, also where (P) fails.
2. A hypothesis weaker than (P) that also covers Chapter 4 of the note, for example "(P) or (RLS)" class by class (Remark 3.7), and a proof of (RLS) for CE with extra generic orders.
3. The reconstruction step: does (MS^eq) for all orbits imply W = W^eq (Section 6.4)?
4. Whether the dual form of Section 6.3 (every G_{S u T}-invariant function that vanishes on all cogs is a sum of functions constant on the classes of R_1, ..., R_m) holds for Ramsey structures with no algebraicity.
