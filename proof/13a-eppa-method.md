# 13a. The proof of Chapter 4 under EPPA: what survives

Status of this file: run 1, complete draft (Sections 0 to 7). Nobody has checked it.

This report belongs to the work on `experiment.tex` ("the note"). It studies the first question of the user: if we replace "the age is a Ramsey class" by "the age has EPPA", does the proof of `cor:ramsey-main` (Chapter 4 of the note) still work?

**References.**
[KR] A. S. Kechris, C. Rosendal, *Turbulence, amalgamation and generic automorphisms of homogeneous structures*, Proc. London Math. Soc. 94 (2007); arXiv:math/0409567v4. Text: `scratchpad/dl/13a-kr/kr.txt`.
[SS] D. Siniora, S. Solecki, *Coherent extension of partial automorphisms, free amalgamation, and automorphism groups*, J. Symbolic Logic 85 (2020); arXiv:1705.01888v4. Text: `scratchpad/dl/13a-ss/ss.txt`.
[EHKN] D. M. Evans, J. Hubička, M. Konečný, J. Nešetřil, *EPPA for two-graphs and antipodal metric spaces*, arXiv:1812.11157v2. Text: `scratchpad/dl/13a-ehkl/ehkl.txt`. (Observation O5 of the task names the fourth author "Li". The downloaded text names J. Nešetřil.)
[Ev] D. M. Evans, *Permutation modules for Ramsey structures*, arXiv:2603.29606 (`scratchpad/dl/evans/evans.txt`).
[BHK] S. Brenner, J. Hubička, M. Konečný, *EPPA for reducts of the random graph*, arXiv:2610.39760v1 (`scratchpad/dl/reducts-rg/rrg.txt`, downloaded by the agent of report 13b; I read Theorem 1.1, lines 50 to 63).
[13b] `proof/13b-eppa-counterexamples.md` (the companion report of this run, on the negative side; nobody has checked it).
[09] `proof/09-least-supports.md`, with the checks `proof/09-check-2.md` and `proof/09-check-judgement.md`. [G] `proof/02-gaps.md`. [R] `proof/04-refutation-nonfree.md`.
All paths `scratchpad/...` are relative to `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/`.

**Status words.** PROVED: this file gives a complete argument. CITED: the statement is at the given place of a source; I read it in the downloaded text unless I say otherwise. COMPUTED: a program checked it; Section 7 gives the command and the output. FALSE: refuted, with a counterexample. OPEN: not known to me.

**Notation.** G = Aut(A). For a finite set X, G_X = Aut(A/X) is the pointwise stabiliser. A *partial isomorphism* of A is an isomorphism between finite substructures. A class K of finite structures has *EPPA* if for every B ∈ K there is C ∈ K with B ⊆ C (as a substructure) such that every isomorphism between substructures of B extends to an automorphism of C ([SS], Definition 1.1; [EHKN], page 1). For a vector v, supp(v) is the set of basis elements with a non-zero coefficient.

---

## 0. Claims

**Main results.** (1) Under EPPA the groups Aut(A/X) are amenable but never extremely amenable (Lemma 2.4), so both uses of extreme amenability in Chapter 4 need replacements. (2) Step 4 (`lem:fixed-classes`) holds in characteristic 0 for every structure whose age has EPPA, by averaging over compact subgroups (Corollary 3.4); it fails in characteristic 2 for the generic two-graph and for the pure set (Examples 3.6, 3.7). (3) Twin rules exist without extreme amenability for binary structures and for structures with free twins (Lemmas 4.2, 4.4), for example free amalgamation classes and the generic two-graph; R^± (the random graph up to complementation) has no twin rules, but it has neither EPPA nor least supports (Proposition 4.10). Whether EPPA, no algebraicity and least supports imply twin rules is OPEN. (4) Reading (R1) is negative (A_3, characteristic 2). Reading (R2) with coarse local coefficients is false for the random graph, d = 3, every field (Proposition 5.1). With refined local coefficients (at enumerated subsets), the proof structure of Chapter 4 works in characteristic 0 for structures with EPPA, no algebraicity, least supports and twin rules (Theorem 5.11, Corollary 5.12), and it fails in characteristic 2 (Example 5.13). The characteristic enters through averages over finite groups (Section 6.3).

| id | claim | status | place |
|---|---|---|---|
| C1 | O1 as stated ("no class with a linear order that contains a two-point structure has EPPA") | FALSE (distinct colours) | 1.1 |
| C2 | O1 corrected: two points with isomorphic one-point substructures exclude EPPA | PROVED | Lemma 1.1 |
| C3 | an infinite structure with finitely many relations and a linear order never has an EPPA age | PROVED | Cor. 1.2 |
| C4 | ordered structures: elements of finite order and compact subgroups of Aut(A) are trivial | PROVED | Lemma 1.3 |
| C5 | coarse and refined (R2) closures agree with the note when A is ordered | PROVED | Lemma 1.4 |
| C6 | reading (R1): Step 4 has no replacement by averaging inside Aut(A/S) | PROVED | 1.4 |
| C7 | reading (R1) is negative in characteristic 2: A_3 (EPPA reduct, no algebraicity, least supports, W ≠ Ŵ for d = 2) | CITED ([EHKN] Thm 1.1; [09] Prop. 4.1; [R] Thm 7.3) | Prop. 1.5 |
| C8 | O2: EPPA iff a chain of compact subgroups with dense union | CITED ([KR] Prop. 6.4) | Fact 2.1 |
| C9 | EPPA gives compact subgroups of Aut(A/X) that contain extensions of given partial isomorphisms fixing X | PROVED | Lemma 2.2 |
| C10 | EPPA gives a chain of compact subgroups with dense union in every Aut(A/X) | PROVED | Cor. 2.3 |
| C11 | coherent EPPA gives a dense locally finite subgroup of Aut(M) ([SS] Prop. 5.1) and of every Aut(A/X); two-graphs have coherent EPPA ([BHK] Thm 1.1) | CITED; PROVED for Aut(A/X) | 2.3 |
| C12 | plain EPPA gives a dense locally finite subgroup | OPEN | 2.3 |
| C13 | under EPPA, Aut(A/X) is amenable and (if non-trivial) not extremely amenable; an extremely amenable closed subgroup of Sym(A) preserves a linear order | PROVED | Lemma 2.4 |
| C14 | four equivalent forms of the conclusion of `lem:fixed-classes` | PROVED | Lemma 3.1 |
| C15 | averaging over a finite transitive group of order invertible in F | PROVED; instance COMPUTED (check E) | Lemma 3.2 |
| C16 | replacement of `lem:fixed-classes` under condition (C_F) | PROVED | Thm 3.3 |
| C17 | O3: characteristic 0 and EPPA give the conclusion of `lem:fixed-classes` for all X, Q, U, v | PROVED | Cor. 3.4 |
| C18 | characteristic p: sufficient condition (compact subgroups acting through p'-groups); obstruction from elements that permute the entries of a tuple with order divisible by p | PROVED | Cor. 3.5 |
| C19 | pure set, injective pairs, characteristic 2: the conclusion fails; for 2-sets (C_F) holds | PROVED; COMPUTED (check E) | Ex. 3.6 |
| C20 | generic two-graph, 2-sets, characteristic 2: the conclusion fails (EPPA, no algebraicity, least supports) | PROVED; COMPUTED (check B) | Ex. 3.7 |
| C21 | O4: (N, E) with two classes fails in characteristic 2, has EPPA, no least supports | PROVED | Ex. 3.8 |
| C22 | amenability gives v in the ℓ¹-closure of J(v) (F = R) | PROVED | Prop. 3.9 |
| C23 | amenability alone gives the conclusion of `lem:fixed-classes` in characteristic 0 | OPEN | 3.5 |
| C24 | twin rules are fixed points; finite obstruction | PROVED | 4.1, Lemma 4.1 |
| C25 | binary and no algebraicity imply twin rules (every element of L(S, z) is one) | PROVED | Lemma 4.2 |
| C26 | free twins imply no algebraicity and twin rules | PROVED | Lemma 4.4 |
| C27 | free amalgamation classes, Forb_h classes, the generic two-graph and the pure set have free twins | PROVED | Lemma 4.5 |
| C28 | free amalgamation classes have no algebraicity and least supports | PROVED | Lemma 4.6 |
| C29 | the generic two-graph has no algebraicity and least supports; its links are random graphs | PROVED | Lemma 4.7 |
| C30 | O7 (twin rules for the pure set, random graph, free classes, two-graph, M_δ; none for the rational Urysohn space); also (N, E): y E z | PROVED | 4.5 |
| C31 | SIR rule y ⫝_(D∖{z}) z satisfies (t1), (t2), (t4), and (t3) under (DM); free amalgamation has (DM) | PROVED | Lemma 4.8 |
| C32 | the SIR rule violates (t3) on M_δ, δ ≥ 3 | PROVED (SIR axioms for M_δ CITED by analogy with [TZ]) | Lemma 4.9 |
| C33 | every SIR structure with no algebraicity has twin rules | OPEN | 4.6 |
| C34 | R^± (random graph up to complementation) is homogeneous, has no algebraicity, does not have least supports, and has no twin rule for any z over ∅ | PROVED; COMPUTED (check C) | Prop. 4.10 |
| C35 | Age(R^±) does not have EPPA | CITED ([BHK] Thm 1.1) | Prop. 4.10 (e) |
| C36 | EPPA, no algebraicity, least supports, finite language imply twin rules | OPEN | 4.7 |
| C37 | list of the uses of the order in Chapters 3 and 4 | checked | 5.1 |
| C38 | reading (R2) with coarse coefficients is false: random graph, d = 3, every field | PROVED; COMPUTED (check A) | Prop. 5.1 |
| C39 | W ⊆ Ŵ^r ⊆ Ŵ^c, and Ŵ^< ⊆ Ŵ^r for the generic order expansion | PROVED | Lemma 5.3 |
| C40 | Ŵ^< = Ŵ^r for G-equivariant W | OPEN | 5.3 |
| C41 | Chapter 3 and Chapter 4 (except `lem:extraction`, `thm:kpt`, `lem:fixed-classes`, `lem:twin-rule-exists`) transfer verbatim to injective tuples | PROVED | Lemma 5.4 |
| C42 | extraction for injective tuples | PROVED | Lemma 5.5 |
| C43 | lifting with symmetrised cogs | PROVED | Lemma 5.6 |
| C44 | symmetric balanced vectors are sums of symmetrised cogs if \|Σ_Q\| ≠ 0 in F | PROVED | Lemma 5.7 |
| C45 | reconstruction for injective tuples (needs \|Σ_Q\| ≠ 0 in F) | PROVED | Prop. 5.8 |
| C46 | the hypothesis \|Σ_Q\| ≠ 0 is needed: pure set, characteristic 2, d = 2 | PROVED; COMPUTED (check D, the decomposition) | Ex. 5.9 |
| C47 | from injective tuples to sets with refined coefficients (needs \|Aut(A\|c)\| ≠ 0 in F) | PROVED | Prop. 5.10 |
| C48 | `thm:ramsey-main` for injective tuples under EPPA, no algebraicity, least supports, twin rules, characteristic 0 | PROVED | Thm 5.11 |
| C49 | reading (R2), refined, characteristic 0: W = Ŵ^r for all d; examples: pure set, random graph, free amalgamation classes, generic two-graph | PROVED (EPPA of the examples CITED) | Cor. 5.12 |
| C50 | O6: generic two-graph, characteristic 2, d = 2: W ≠ Ŵ^r = Ŵ^c | PROVED | Ex. 5.13 |
| C51 | reading (R2), characteristic p > 2 | OPEN (sufficient conditions given) | 5.6 |
| C52 | O5: the authors of arXiv:1812.11157 are Evans, Hubička, Konečný, Nešetřil (not "Li"); A_3 has least supports for all lengths | CITED ([EHKN] title page; [09] Prop. 4.1) | 1.4 |
| C53 | the results of [13b] that overlap with this report agree with it | checked for consistency only | 6.4 |

---

## 1. Linear orders exclude EPPA; the two readings of Q1

### 1.1 Observation O1

**Lemma 1.1 (O1, corrected form). PROVED.** Let K be a class of finite structures, and let < be a binary relation symbol that is a linear order in every member of K. Suppose that some B ∈ K has two distinct points a and b such that the map a ↦ b is an isomorphism from B|{a} to B|{b}. Then K does not have EPPA.

*Proof.* An automorphism of a finite linear order fixes the least element, and then, by induction, every element. The map p: a ↦ b is a partial isomorphism of B. Let C ∈ K contain B, and let φ ∈ Aut(C) extend p. Then φ preserves the finite linear order of C. So φ(a) = a. But φ(a) = p(a) = b ≠ a. This is a contradiction. ∎

The hypothesis on the one-point substructures is necessary in Lemma 1.1. For example, let K be the class of finite linear orders in which the points have pairwise distinct colours from an infinite set of unary relations. Then every partial isomorphism of a member of K is a partial identity, and K has EPPA trivially. Observation O1 of the task ("no class with a linear order that contains a structure with two points has EPPA") is false in this generality. With finitely many relations it is true:

**Corollary 1.2. PROVED.** Let A be an infinite structure with finitely many relations, one of them a linear order. Then Age(A) does not have EPPA. So the setting of the note (`conv:linear-order`) never has EPPA.

*Proof.* Let n be the number of relations. The isomorphism type of A|{x} is determined by the set of relations that hold on the constant tuple (x, ..., x). So there are at most 2^n types. Choose 2^n + 1 points. Two of them, a and b, have isomorphic one-point substructures. Apply Lemma 1.1 to B = A|{a, b}. ∎

### 1.2 Compact subgroups of ordered structures

We use the topology of `conv:topology` (1) of the note.

**Lemma 1.3. PROVED.** Let A be a structure, and let < be a linear order on A that every automorphism of A preserves.
1. Let h ∈ Aut(A) and a ∈ A. If the set {h^n(a) : n ∈ Z} is finite, then h(a) = a.
2. Every element of finite order of Aut(A) is the identity.
3. If every orbit of a subgroup H ≤ Aut(A) on A is finite, then H = {1}.
4. Every compact subgroup of Aut(A) is trivial.

*Proof.* (1) Suppose that h(a) > a. Since h^n preserves <, we get h^(n+1)(a) > h^n(a) for every n. So the points h^n(a) are pairwise distinct, and the set is infinite. The case h(a) < a is the same. (2) If h^k = 1, then {h^n(a)} has at most k elements. Apply (1). (3) For h ∈ H and a ∈ A, the set {h^n(a)} lies in the finite orbit H·a. Apply (1). (4) Let K be compact, and let a ∈ A. The map K → A, k ↦ k(a), is continuous for the discrete topology on A: the preimage of a point b is open by `conv:topology` (1) with D = {a}. A continuous image of a compact space is compact, and a compact discrete space is finite. So every orbit of K is finite. Apply (3). ∎

### 1.3 The two readings

**Reading (R1).** A satisfies `conv:parameters` of the note: A is countable and homogeneous, it has finitely many relations R_1, ..., R_n and a linear order <. Let A⁻ = (A, R_1, ..., R_n) be the reduct without <. Reading (R1) assumes that A⁻ is homogeneous and that Age(A⁻) has EPPA. The typical case is A⁻ homogeneous with no algebraicity and A = A⁻ with an independent generic linear order. The subspaces W, the local coefficients and Ŵ are those of the note, for A. So W is only Aut(A)-equivariant.

**Reading (R2).** A is a countable homogeneous structure with finitely many relations, and Age(A) has EPPA. By Corollary 1.2, no relation of A is a linear order. Let binom(A, d) be the set of the d-element subsets of A, and let W ⊆ Lin_F binom(A, d) be G-equivariant. The task defines the local coefficients by orbits of pairs of sets:

- *coarse local coefficients.* Let Q be a G-orbit of m-sets, m ≤ d. Let I^c_d(Q) be the set of the G-orbits Ω of pairs (a, b) with a ∈ binom(A, d), b ∈ Q and b ⊆ a. For v ∈ Lin_F binom(A, d) and b ∈ Q, put v_Ω(b) = Σ { v(a) : (a, b) ∈ Ω } and v|^c_Q(b) = (v_Ω(b))_Ω ∈ F^(I^c_d(Q)). Define E^c_Q and Ŵ^c as in `conj:local-coefficients`.

Section 5 shows that this reading gives a false statement even for the random graph (Proposition 5.1). It introduces *refined local coefficients*, at enumerated m-sets (Definition 5.2), and the local closure Ŵ^r.

**Lemma 1.4. PROVED.** If A has a linear order (so A is in the setting of the note), then Ŵ^c and Ŵ^r are the local closure Ŵ of the note, when we identify a d-set with its increasing enumeration.

*Proof.* Let a ⊇ b be a d-set and an m-set. The G-orbit of (a, b) determines the orbit O of the increasing enumeration of a, and the positions ι ∈ Inj(m, d) of the points of b in a. Conversely, (O, ι) determines the orbit of (a, b), since G acts transitively on O. So the coordinates of v|^c_Q(b) are the coordinates v_{O,ι}(b) of `defn:local-coefficients`. For Ŵ^r, every enumeration of b is the increasing enumeration composed with a fixed permutation, and the refined coefficients at it are the coefficients of the note, with the coordinates renamed. ∎

### 1.4 What Lemma 1.3 means for Step 4 in reading (R1)

Step 4 of the proof of `thm:ramsey-main` applies `lem:fixed-classes` to Γ = Aut(A/S) and U = Cog_F(Q). It uses only two facts: U is Γ-invariant, and π(v) − v ∈ U for every π ∈ Γ. Section 3 replaces extreme amenability by an average over a finite group that a compact subgroup of Γ induces. In reading (R1), the only compact subgroup of Aut(A/S) is {1}, by Lemma 1.3. So this method gives nothing inside Aut(A/S). The groups Aut(A⁻/S) have many compact subgroups (Section 2). But U is not Aut(A⁻/S)-invariant in general, and the hypothesis π(v) − v ∈ U is known only for π ∈ Aut(A/S). So Step 4 has no replacement by EPPA in reading (R1).

The conclusion itself fails in reading (R1):

**Proposition 1.5. CITED.** Let A_3 = (A, R, <) be the generic two-graph with an independent generic linear order. Then Age(A_3⁻) has EPPA ([EHKN], Theorem 1.1, line 37 of the text). A_3 has no algebraicity and least supports up to every length ([09], Proposition 4.1; checked in `proof/09-check-2.md`, line 132; I rechecked the 4-sets {a, b, z, p}: R(a, b, z) = R(a, b, p) and R(a, z, p) = R(b, z, p), so the number of triples of R is even). For every field F of characteristic 2 and d = 2, some equivariant W satisfies W ≠ Ŵ ([R], Theorem 7.3, with three checks). For d = 2 and characteristic different from 2, W = Ŵ for every W ([G], Proposition 5.3).

So in reading (R1) the answer to Q1 is negative in characteristic 2. The age of A_3 is not a Ramsey class ([EHKN], Corollary 7.2, line 546; [G], Corollary 5.2). The companion report [13b] (Theorem 4.1; not checked by me) extends the counterexample to every positive characteristic p, with the generic Z/p-two-graph and a generic order, and re-derives [G], Proposition 5.3 ([13b], Proposition 4.2). For A_3 in characteristic different from 2 and d ≥ 3, the question is OPEN.

---

## 2. What EPPA gives for Aut(A) and for the stabilisers Aut(A/X)

### 2.1 The theorem of Kechris and Rosendal (O2)

**Fact 2.1. CITED** ([KR], Definition 6.3 and Proposition 6.4, lines 1570 to 1595 of the text). Let K be a Fraïssé class with Fraïssé limit K. Then K has the Hrushovski property if and only if there is a countable chain C_0 ≤ C_1 ≤ ... of compact subgroups of Aut(K) whose union is dense in Aut(K).

In [KR], the Hrushovski property says that every system (B; p_1, ..., p_n) of finitely many partial isomorphisms between substructures of a structure B ∈ K extends to a system of automorphisms of one finite structure D ∈ K. This is EPPA: a finite structure has finitely many partial isomorphisms. The proof in [KR] uses the Baire category theorem ("the generic infinite sequence (f_i) in G will generate a dense subgroup all of whose finitely generated subgroups are relatively compact", line 1586). [KR] states it for Aut(K) only. We need the stabilisers. Lemma 2.2 gives an elementary proof for them.

### 2.2 Compact subgroups of the stabilisers

**Lemma 2.2. PROVED.** Let A be a countable homogeneous relational structure such that Age(A) has EPPA. Let X ⊆ A be finite, and let p_1, ..., p_k be partial isomorphisms of A such that X ⊆ dom(p_i) and p_i(x) = x for every x ∈ X. Then there are f_1, ..., f_k ∈ G_X such that f_i extends p_i for every i and every orbit of the group H = ⟨f_1, ..., f_k⟩ on A is finite. The closure K of H in G_X is a compact subgroup, and K has the same orbits on A as H.

*Proof.* We build the f_i as unions of automorphisms of an increasing chain of finite substructures. Enumerate A = {c_0, c_1, ...}. We choose finite sets C_0 ⊆ C_1 ⊆ ... ⊆ A with c_n ∈ C_(n+1), and automorphisms φ_i^(n) of A|C_n, such that φ_i^(n+1) extends φ_i^(n).

*Start.* Let B_0 be the union of X and of the domains and ranges of the p_i. The p_i are partial isomorphisms of A|B_0. By EPPA, there is C' ∈ Age(A) with A|B_0 ⊆ C' and automorphisms of C' that extend the p_i. By `lem:extension` (1) of the note, the inclusion of A|B_0 into A extends to an embedding of C' into A. Let C_0 be its image, and let φ_i^(0) be the transported automorphisms.

*Step.* Let B = C_n ∪ {c_n}. The φ_i^(n) are partial isomorphisms of A|B. As in the start, we find a finite C_(n+1) ⊇ B and automorphisms φ_i^(n+1) of A|C_(n+1) that extend the φ_i^(n).

Let f_i be the union of the φ_i^(n). It is well defined, since each φ_i^(n+1) extends φ_i^(n). It is a bijection of A, since each φ_i^(n) is a bijection of C_n and the sets C_n cover A. It preserves every relation, since every tuple lies in some C_n. So f_i ∈ Aut(A). It extends p_i, and so it fixes X. Every C_n is invariant under f_i and f_i^(-1). So every orbit of H lies in some C_n and is finite.

Let g ∈ K and a ∈ A. Then g agrees on {a} with some element of H, so K·a = H·a. Hence K preserves each finite set C_n. The map g ↦ (g(a))_(a ∈ A) identifies K with a subset of the product of the finite sets H·a, which is compact. This subset is closed: a pointwise limit of elements of K preserves the relations, and it maps each C_n injectively into C_n, so onto C_n; hence it is an automorphism, and it lies in the closed set K. So K is compact. ∎

**Corollary 2.3. PROVED.** In the setting of Lemma 2.2, G_X has a dense subgroup H = ⋃_n H_n with H_1 ≤ H_2 ≤ ..., where every H_n is finitely generated and has only finite orbits on A. The closures of the H_n form a chain of compact subgroups of G_X with dense union. This is the relative form of the "only if" part of Fact 2.1.

*Proof.* We modify the construction of Lemma 2.2: at stage n we add a new generator. Enumerate A = {c_1, c_2, ...}, and enumerate the partial isomorphisms p of A with X ⊆ dom(p) and p(x) = x for x ∈ X as p_1, p_2, .... Let C_0 = X. At stage n ≥ 1 we have a finite set C_(n−1) and automorphisms φ_i^(n−1) of A|C_(n−1) for i < n. Let B = C_(n−1) ∪ {c_n} ∪ dom(p_n) ∪ ran(p_n). EPPA and `lem:extension` (1) give a finite set C_n ⊇ B ⊆ A and automorphisms φ_i^(n) of A|C_n, for i ≤ n, such that φ_i^(n) extends φ_i^(n−1) for i < n, and φ_n^(n) extends p_n. Let f_i be the union of the φ_i^(n) with n ≥ i. As in the proof of Lemma 2.2, f_i ∈ G_X and f_i extends p_i. For m ≥ n, the set C_m is invariant under f_1, ..., f_n. So H_n = ⟨f_1, ..., f_n⟩ has only finite orbits, and its closure is compact by Lemma 2.2. The basic open sets of G_X are the sets {g ∈ G_X : g ⊇ p}, where p is a partial isomorphism with X ⊆ dom(p) that fixes X pointwise. Each non-empty such set contains some f_n. So H is dense. ∎

### 2.3 Locally finite subgroups

- [SS], Proposition 5.1 (CITED, lines 1112 to 1150): if Age(M) has *coherent* EPPA ([SS], Definition 1.3: the extension map Part(B) → Aut(C) preserves compositions of coherent triples), then Aut(M) has a dense locally finite subgroup. [SS], Proposition 5.3 (CITED, lines 1160 to 1170): a dense locally finite subgroup implies EPPA.
- [SS], Corollaries 1.9 and 5.2 (CITED): the automorphism group of a free homogeneous structure in a finite relational language has a dense locally finite subgroup. [EHKN], Theorem 5.1 (CITED, line 368): Aut(generic two-graph) has a dense locally finite subgroup, although coherent EPPA for two-graphs is not known ([EHKN], Introduction, item (4)).
- [BHK], Theorem 1.1 (CITED, statement read): the class of finite two-graphs has coherent EPPA.
- *Stabilisers. PROVED.* The proof of [SS], Proposition 5.1, works for G_X: start with a finite A_0 ⊇ X, and enumerate only the partial isomorphisms that fix X pointwise. The coherent map sends such a map to an automorphism that extends it, so all the finite groups H_i of that proof fix X. So coherent EPPA gives a dense locally finite subgroup of every G_X.
- *Plain EPPA.* Corollary 2.3 gives only a dense subgroup whose finitely generated subgroups have compact closure. A finitely generated group with finite orbits can be infinite (an automorphism with finite orbits of unbounded length has infinite order). Whether plain EPPA gives a dense locally finite subgroup is OPEN (not known to me). Section 3 needs only compact subgroups.

### 2.4 Amenable, but never extremely amenable

**Lemma 2.4. PROVED.**
1. A topological group Γ with a chain of compact subgroups K_1 ≤ K_2 ≤ ... whose union is dense is amenable: every continuous action of Γ on a non-empty compact Hausdorff space Y has an invariant Borel probability measure.
2. Let Γ be a closed subgroup of Sym(A), with A countable. If Γ is extremely amenable, then Γ preserves a linear order on A, and every compact subgroup of Γ is trivial.
3. Let A be as in Lemma 2.2, with no algebraicity, and let X ⊆ A be finite with A ≠ X. Then G_X is amenable and not extremely amenable. So `thm:kpt`, `lem:fixed-classes` and `lem:twin-rule-exists` of the note never apply in their present form under EPPA.

*Proof.* (1) Let P(Y) be the set of Radon probability measures on Y with the weak* topology. It is compact and convex (theorem of Riesz and Banach–Alaoglu). For each n, the set M_n of K_n-invariant measures is closed, and it is non-empty: for y ∈ Y, the measure ∫_(K_n) δ_(k·y) dk (Haar measure on K_n) is K_n-invariant. Also M_(n+1) ⊆ M_n. By compactness, some μ lies in every M_n. The set of g ∈ Γ with g_*μ = μ is a closed subgroup: for f ∈ C(Y), the map g ↦ f∘g is continuous into C(Y) with the sup norm, since the action is continuous and Y is compact (standard). This subgroup contains the dense set ⋃ K_n, so it is Γ.
(2) The space of linear orders on A is a non-empty compact space with a continuous action of Γ, by the argument of `eg:extremely-amenable` of the note. A fixed point is a Γ-invariant linear order L. Then Γ ≤ Aut(A, L), and Lemma 1.3 (4) for the structure (A, L) shows that every compact subgroup of Γ is trivial.
(3) By Corollary 2.3 and (1), G_X is amenable. If G_X were extremely amenable, then its compact subgroups would be trivial by (2), and G_X would be the closure of {1}, so G_X = {1}. But A has no algebraicity and A ≠ X, so G_X has an infinite orbit. ∎

So observation O2 is correct, and more holds: under EPPA the groups G_X are never extremely amenable. The proof of Chapter 4 needs new arguments at both places where it uses extreme amenability.

---

## 3. A replacement for `lem:fixed-classes`

### 3.1 Setting and reformulation

**Setting 3.0.** Γ is a group that acts on a set Q, and F is a field. In the applications, Γ = G_X and Q is a Γ-orbit of tuples (increasing tuples, injective tuples) or of finite sets. Let I_Q = {v ∈ Lin_F Q : Σ_a v(a) = 0}. For v ∈ Lin_F Q, let J(v) be the linear span of the vectors g(v) − v with g ∈ Γ.

**Lemma 3.1 (four forms of the conclusion). PROVED.** The following are equivalent.
- (i) For every Γ-invariant subspace U ⊆ Lin_F Q and every v ∈ I_Q with g(v) − v ∈ U for all g ∈ Γ, we have v ∈ U. (This is the conclusion of `lem:fixed-classes`.)
- (ii) v ∈ J(v) for every v ∈ I_Q.
- (iii) For every v ∈ I_Q there is a finitely supported function μ: Γ → F with Σ_g μ(g) = 1 and Σ_g μ(g) g(v) = 0.
- (iv) No Γ-invariant subspace V ⊆ I_Q has a non-zero linear map χ: V → F with χ(g(u)) = χ(u) for all g ∈ Γ and u ∈ V.

*Proof.* (i) ⇒ (ii): the subspace U = J(v) is Γ-invariant, since h(g(v) − v) = (hg)(v) − v − (h(v) − v). (ii) ⇒ (i): J(v) ⊆ U. (ii) ⇔ (iii): if v = Σ_i λ_i (g_i(v) − v), let μ = (1 + Σ_i λ_i) δ_1 − Σ_i λ_i δ_(g_i); then Σ μ = 1 and Σ_g μ(g) g(v) = v − Σ_i λ_i (g_i(v) − v) = 0. Conversely, v = Σ_g μ(g) (v − g(v)) ∈ J(v). (ii) ⇔ (iv): if χ is as in (iv) and χ(v) ≠ 0 for some v ∈ V, then J(v) ⊆ V and χ vanishes on J(v), so v ∉ J(v). If v ∉ J(v) for some v ∈ I_Q, let V = F v + J(v). It is Γ-invariant, since g(v) = v + (g(v) − v), and V ⊆ I_Q. The map χ with χ(J(v)) = 0 and χ(v) = 1 is well defined and Γ-invariant. ∎

### 3.2 Averaging over a finite group

**Lemma 3.2 (averaging). PROVED.** Let O ⊆ Q be finite, and let P be a finite group of permutations of O that is transitive on O. Suppose that every x ∈ P is induced by some g_x ∈ Γ (that is, g_x(b) = x(b) for every b ∈ O), and that |P| ≠ 0 in F. Then v ∈ J(v) for every v ∈ I_Q with supp(v) ⊆ O.

*Proof.* Let μ = |P|^(-1) Σ_(x ∈ P) δ_(g_x). Then Σ μ = 1, and Σ_g μ(g) g(v) = |P|^(-1) Σ_x x(v), since supp(v) ⊆ O. For a ∈ O, the stabiliser P_a has |P|/|O| elements, and Σ_x x(a) = (|P|/|O|) Σ_(b ∈ O) b. This vector does not depend on a. So Σ_x x(v) = (|P|/|O|) (Σ_a v(a)) Σ_(b ∈ O) b = 0. By Lemma 3.1 (iii), v ∈ J(v). ∎

**Theorem 3.3 (replacement of `lem:fixed-classes`). PROVED.** Let A be a countable homogeneous structure, X ⊆ A finite, Γ = G_X, and Q a Γ-orbit of tuples or of finite sets. Suppose:

(C_F) for every finite set Y ⊆ Q, there are a compact subgroup K ≤ Γ and a subgroup P of the finite group K̄ by which K acts on the finite set K·Y, such that Y lies in one P-orbit and |P| ≠ 0 in F.

Then the conclusion of `lem:fixed-classes` holds for X and Q: for every Γ-invariant U ⊆ Lin_F Q and every v ∈ I_Q with π(v) − v ∈ U for all π ∈ Γ, we have v ∈ U.

*Proof.* The orbits of K on A are finite (proof of Lemma 1.3 (4)). The K-orbit of a tuple lies in the product of the K-orbits of its entries, so K·Y is finite. Let v ∈ I_Q, and let Y = supp(v). Let O be the P-orbit that contains Y. Lemma 3.2, with the elements of K that induce the elements of P, gives v ∈ J(v). Lemma 3.1 gives the claim. ∎

**Corollary 3.4 (characteristic 0). PROVED.** Let A be a countable homogeneous relational structure such that Age(A) has EPPA, and let char F = 0. Then the conclusion of `lem:fixed-classes` holds for every finite X ⊆ A and every G_X-orbit Q of tuples or of finite sets.

*Proof.* We check (C_F). Let Y = {a_0, ..., a_r} ⊆ Q (enumerate the sets if Q consists of sets). For each j, choose g_j ∈ G_X with g_j(a_0) = a_j, and let p_j be the restriction of g_j to X and the entries of a_0. Lemma 2.2 gives a compact K ≤ G_X with elements f_j ∈ K that extend p_j. So Y ⊆ K·a_0. Let P = K̄ act on the orbit K·a_0. It is transitive, and |P| ≠ 0 in F. ∎

This is observation O3, with a proof. With Corollary 3.4, Step 4 of `thm:ramsey-main` holds in characteristic 0 for every structure whose age has EPPA.

### 3.3 Positive characteristic

**Corollary 3.5. PROVED.** Let char F = p > 0.
1. (C_F) holds, and so the conclusion of `lem:fixed-classes` holds for X and Q, if for every finite Y ⊆ Q there is a compact subgroup K ≤ G_X such that Y lies in one K-orbit O and K acts on O through a group of order prime to p.
2. Let Q consist of tuples, let a ∈ Q, and let g ∈ G_X with g(set(a)) = set(a), where set(a) is the set of entries of a. Suppose that p divides the order of the permutation σ of the positions with g(a) = a∘σ. Then (C_F) fails for Y = {a, g(a)}.

*Proof.* (1) Take P = K̄ acting on O. (2) Let K and P be as in (C_F). Some x ∈ P maps a to g(a), and x is induced by some k ∈ K. Then k(a) = a∘σ, so k^n(a) = a∘σ^n for every n. If x^n = 1, then k^n(a) = a, so σ^n = 1. So the order of σ divides the order of x, and p divides |P|. ∎

In the situation of (2), the map c ↦ c∘σ preserves the P-orbit O of a and has no fixed point, so p also divides |O|. Whether "Y lies in a K-orbit of size prime to p" is enough for the conclusion is OPEN. The examples below show that the conclusion of `lem:fixed-classes` itself fails in positive characteristic for structures with EPPA, no algebraicity and least supports.

### 3.4 Examples

**Example 3.6 (pure set, injective pairs, characteristic 2). PROVED.** Let A = (N, =), so G = Sym(N); Age(A) has EPPA (take C = B). A has no algebraicity and least supports ([BKL], Example 4.12, quoted in `eg:least-supports` (1) of the note). Let char F = 2, X = ∅, and let Q be the set of injective pairs, one G-orbit. Let ℓ: Lin_F binom(N, 2) → Lin_F Q be the linear map with ℓ({x, y}) = (x, y) + (y, x), and let V be its image. The map ℓ is injective and G-equivariant. So χ = (sum of the coefficients) ∘ ℓ^(-1) is a G-invariant linear map V → F with χ((x, y) + (y, x)) = 1. Also V ⊆ I_Q, since each generator has coefficient sum 2 = 0. By Lemma 3.1 (iv), the conclusion of `lem:fixed-classes` fails for X = ∅ and Q. Explicitly: v = (a, b) + (b, a), U = ker χ.

For the 2-sets of N instead of the injective pairs, (C_F) holds in characteristic 2: the group of maps x ↦ αx + β of F_q with α a non-zero square, for a prime power q ≡ 3 mod 4, has odd order q(q − 1)/2 and is transitive on the 2-subsets of F_q; it extends to a compact subgroup of Sym(N) that fixes N ∖ F_q, for any embedding of F_q into N.

**Example 3.7 (generic two-graph, 2-sets, characteristic 2). PROVED.** Let T = (T, R) be the generic two-graph: R is a set of 3-subsets, every 4-subset contains an even number of them, and T is the Fraïssé limit of the class of finite two-graphs. Age(T) has EPPA ([EHKN], Theorem 1.1). T has no algebraicity and least supports (Lemma 4.7 below). G = Aut(T) is 2-transitive on T, so Q = binom(T, 2) is one G-orbit. Let F = F_2.

Let ∂_2: Lin binom(T, 2) → Lin T, {x, y} ↦ x + y, let ∂_3{x, y, z} = {y, z} + {x, z} + {x, y}, and let ∂_4 be the sum of the four 3-subsets. Let Z = ker ∂_2.
- (a) Z = ∂_3(Lin binom(T, 3)), and ker ∂_3 = ∂_4(Lin binom(T, 4)). *Proof (cone).* Let o be a point outside the atoms. For z ∈ Z: Σ_(e ∈ supp z) ∂_3(e ∪ {o}) = z + Σ_x deg_z(x) {o, x} = z, since all degrees are even. For c ∈ ker ∂_3 (a sum of 3-sets): Σ_(t ∈ supp c) ∂_4(t ∪ {o}) = c + h(∂_3 c) = c, where h(e) = e ∪ {o}.
- (b) Let φ̃: Lin binom(T, 3) → F be the linear map with φ̃(t) = [t ∈ R]. For a 4-set s, φ̃(∂_4 s) is the number of triples of R in s modulo 2, which is 0 by the two-graph condition. So φ̃ vanishes on ker ∂_3, by (a), and φ(∂_3 c) = φ̃(c) defines a linear map φ: Z → F. It is G-invariant.
- (c) For every point o: φ(z) = Σ { z(e) [e ∪ {o} ∈ R] : e ∈ supp(z), o ∉ e }. *Proof.* As in (a), z = Σ_(e ∈ supp z, o ∉ e) ∂_3(e ∪ {o}), also when o is an atom of z, because z({o, x}) = deg_(z without o)(x) for every x.

Let V = Z ∩ I_Q. It is G-invariant. Let t ∈ R and t' ∉ R be disjoint 3-sets (they exist: the two-graph of a graph with one edge inside t and no other edge, on six points, embeds into T). Then v = ∂_3 t + ∂_3 t' ∈ V and φ(v) = 1. So φ|V is a non-zero G-invariant map, and by Lemma 3.1 (iv) the conclusion of `lem:fixed-classes` fails for X = ∅ and Q.

This is an EPPA structure with no algebraicity and least supports for which the conclusion fails in characteristic 2, for sets. Section 5.5 shows that the same φ gives W ≠ Ŵ for d = 2 (observation O6). By (c), φ is "definable over any point": the separation property of [Ev], Remark 2.12, holds here with S = {o}, although the conclusion of `lem:fixed-classes` fails for S = ∅.

**Example 3.8 (O4). PROVED.** Let A = (N, E) with two infinite classes C_1, C_2. Age(A) has EPPA (finite equivalence relations with two classes of equal size are EPPA-witnesses). In characteristic 2, U = {u ∈ Lin_F A : Σ_(C_1) u = Σ_(C_2) u = 0} and v = a − b (a ∈ C_1, b ∈ C_2) refute the conclusion: an automorphism π that exchanges the classes gives π(v) − v with sums −2 = 0 on each class. A does not have least supports (`eg:least-supports` (2) of the note, which has an order, but the argument is the same). In characteristic 0, Corollary 3.4 applies.

### 3.5 Amenability alone (item 3 (d))

**Proposition 3.9. PROVED.** Let Γ act on Q transitively, and suppose that Γ is amenable as a topological group, where Q is discrete and the action is continuous (for example Γ = G_X and Q an orbit of tuples). Let F = R (or a subfield of R). Then every v ∈ I_Q lies in the closure of J(v) in ℓ¹(Q).

*Proof.* Suppose not. By the theorem of Hahn and Banach there is f ∈ ℓ^∞(Q) with f(J(v)) = 0 and f(v) = 1, where f(u) = Σ_a u(a) f(a). Let M = sup |f|. Let Y be the set of h ∈ [−M, M]^Q with Σ_a (g v)(a) h(a) = 1 for every g ∈ Γ. Then f ∈ Y, since f(g v) = f(v) + f(g v − v) = 1, and Y is compact, since each condition involves finitely many coordinates. Γ acts on [−M, M]^Q by (g·h)(a) = h(g^(-1)(a)); the action is continuous, and it preserves Y, since Σ_a (g' v)(a) h(g^(-1)(a)) = Σ_b (g^(-1) g' v)(b) h(b). By amenability there is a Γ-invariant Borel probability measure ν on Y. Let f̄(a) = ∫ h(a) dν(h). By invariance, f̄(g(a)) = f̄(a), so f̄ is constant on the orbit Q, say equal to c. Then 1 = ∫ Σ_a v(a) h(a) dν(h) = Σ_a v(a) f̄(a) = c Σ_a v(a) = 0. This is a contradiction. ∎

**Whether amenability alone gives the conclusion of `lem:fixed-classes` in characteristic 0 is OPEN.** The obstacle: `lem:fixed-classes` needs an exact identity v ∈ J(v), that is, a finitely supported F-valued mean μ with μ·v = 0 (Lemma 3.1 (iii)). Extreme amenability gives it through an exact fixed point in the compact group 𝕋^M of characters. A compact subgroup gives it through a finite average (Lemma 3.2). Amenability gives only an invariant probability measure. Its averages are approximate (Proposition 3.9), and they cannot be applied to 𝕋-valued characters, since an average of characters is not a character. A non-zero Γ-invariant χ on the whole of I_Q is impossible in characteristic 0 when Γ = G_X and Q is an orbit of tuples. Indeed, put h(a) = χ(a − a_0). Then χ(a − b) = h(a) − h(b), and invariance gives h(g a) − h(a) = c(g) for a homomorphism c: Γ → (F, +) that vanishes on the stabiliser Γ_(a_0). There are finitely many subgroups between Γ_(a_0) and Γ (they are unions of double cosets, and these correspond to the finitely many orbits of Γ_(a_0) on Q, `lem:finitely-many-orbits`). So the subgroup c(Γ) of (F, +) has finitely many subgroups, and c = 0 in characteristic 0. Then h is constant on Q and χ = 0. So a counterexample must use a proper invariant subspace V ⊆ I_Q, as in `eg:fixed-classes-fails`.

---

## 4. Twin rules

`defn:twin-rule` of the note ((t1) to (t4)) does not use the linear order. We use it for every countable homogeneous structure A with finitely many relations.

### 4.1 Twin rules are fixed points; a finite obstruction

Let L(S, z) be the set of all functions τ with (t1), (t2) and (t3); it is the set Y_0 of the proof of `lem:twin-rule-exists`. Steps 1 to 3 of that proof show: if A has no algebraicity, then L(S, z) is a non-empty compact space, G_(S∪{z}) acts continuously on it by (σ·τ)(D) = σ(τ(σ^(-1)(D))), and the twin rules for z over S are the fixed points. Steps 1 to 3 use neither the linear order nor extreme amenability. (Step 1 uses `lem:finitely-many-orbits`; Step 2 uses no algebraicity.)

**Lemma 4.1 (finite obstruction). PROVED.** Suppose that there are a finite set D ⊇ S ∪ {z} and σ ∈ G_(S∪{z}) with σ(D) = D, such that σ(O) ≠ O for every G_D-orbit O ⊆ A ∖ D whose points z' satisfy (t2) for D. Then there is no twin rule for z over S.

*Proof.* A twin rule τ satisfies τ(D) = τ(σ(D)) = σ(τ(D)) by (t4), and τ(D) is such an orbit by (t1) and (t2). ∎

### 4.2 Binary structures

**Lemma 4.2. PROVED.** Suppose that every relation of A has arity at most 2 and that A has no algebraicity. Then for every finite S and every z ∉ S there is a twin rule for z over S. In fact, every τ ∈ L(S, z) is a twin rule.

*Proof.* We show that the relation between z and the new point is the same for all D, and that it determines τ(D). Let τ ∈ L(S, z) (non-empty by Section 4.1). Let D be finite with S ∪ {z} ⊆ D, and let y ∈ τ(D). By (t2), y has the 1-type of z, and the pair (y, c) has the type of (z, c) for every c ∈ D ∖ {z} (`defn:pair-types` (2)). Let t_D be the type of the pair (z, y). It does not depend on y ∈ τ(D), by (t1), since G_D fixes z. If D ⊆ D', then τ(D') ⊆ τ(D) by (t3), so t_(D') = t_D. Every D contains S ∪ {z}, so t_D = t := t_(S∪{z}) for all D. Let τ'(D) be the set of y ∈ A ∖ D with the 1-type of z, with (y, c) of the type of (z, c) for every c ∈ D ∖ {z}, and with (z, y) of type t. By `lem:binary`, any two points of τ'(D) are mapped to each other by an element of G_D, so τ'(D) is one G_D-orbit. It contains the non-empty orbit τ(D). So τ(D) = τ'(D). Let σ ∈ G_(S∪{z}). Then σ fixes z and preserves all types, so σ(τ'(D)) = τ'(σ(D)). This is (t4). ∎

So Step 2 of `thm:ramsey-main` needs extreme amenability only when A has a relation of arity at least 3. This covers all binary structures of the note.

### 4.3 Free twins

**Definition 4.3.** Let D ⊆ A be finite and z ∈ D. The *free twin structure* B(D, z) is the finite structure on D ∪ {∗}, with a new element ∗, such that: B(D, z)|D = A|D; a tuple with entries in (D ∖ {z}) ∪ {∗} is in a relation if and only if the tuple with ∗ replaced by z is in it; no tuple in a relation contains both z and ∗. The structure A has *free twins* if B(D, z) embeds into A for every finite D and every z ∈ D.

**Lemma 4.4. PROVED.** Suppose that A has free twins. Then A has no algebraicity, and for every finite S and z ∉ S the function

τ(D) = { y ∈ A ∖ D : the map that fixes D and sends ∗ to y is an embedding of B(D, z) into A }

is a twin rule for z over S.

*Proof.* (t1): τ(D) is not empty, by `lem:extension` (1) of the note applied to the inclusion of B(D, z)|D = A|D. Two points y, y' ∈ τ(D) give isomorphic structures A|(D ∪ {y}) and A|(D ∪ {y'}) over D, so some element of G_D maps y to y' (homogeneity). Every element of G_D maps τ(D) into τ(D). (t2): for y ∈ τ(D), the map that fixes D ∖ {z} and sends z to y is an isomorphism, by the second clause of Definition 4.3, and it extends to an automorphism. (t3): if D ⊆ D' and y ∈ τ(D'), then A|(D ∪ {y}) is the restriction of B(D', z) to D ∪ {∗}, which is B(D, z); and y ∉ D. (t4): σ ∈ G_(S∪{z}) fixes z, so it maps embeddings of B(D, z) over D to embeddings of B(σ(D), z) over σ(D). No algebraicity: let X be finite and a ∉ X, and let F ⊇ X ∪ {a} be finite. A point y ∈ τ(F) for z = a lies outside F and has the type of a over X. So the orbit of a under G_X meets the complement of every finite set. ∎

**Lemma 4.5 (structures with free twins). PROVED.**
- (a) If Age(A) is a free amalgamation class (closed under free amalgams: the union of two structures that meet in a common substructure, with no relation tuple that meets both differences; [TZ], Example 2.2 (1)(c)), then A has free twins: B(D, z) is the free amalgam of A|D and a copy of it over D ∖ {z}.
- (b) If Age(A) = Forb_h(F) is the class of the finite structures that admit no homomorphism from a member of a family F, then A has free twins. Indeed, the map B(D, z) → A|D that fixes D and sends ∗ to z is a homomorphism (every relation tuple of B(D, z) lies in D or in (D ∖ {z}) ∪ {∗}). A homomorphism from a member of F into B(D, z) would give one into A|D ∈ Forb_h(F).
- (c) The generic two-graph T has free twins: in B(D, z), a 4-set {∗, z, c, c'} contains the triples {∗, c, c'} and {z, c, c'} together or not at all, and no triple that contains both ∗ and z; the other 4-sets are copies of 4-sets of A. So B(D, z) is a two-graph, and it embeds into T. The twin rule is "R(y, z, c) fails for every c ∈ D ∖ {z}" (observation O7).
- (d) The pure set (N, =) has free twins, with τ(D) = N ∖ D.

### 4.4 Least supports for these structures

**Lemma 4.6. PROVED.** If Age(A) is a free amalgamation class, then A has no algebraicity and least supports.

*Proof.* This is [09], Theorem 2.4, without the linear order and with "unrelated over X" as in the repair of `proof/09-check-judgement.md`, Section 1.1. No algebraicity holds by Lemmas 4.4 and 4.5 (a). Let X be finite, and let y ≠ y' be points of one orbit O of G_X. Let p be a new point with the type of y over X such that X ∪ {y, y', p} is the free amalgam of X ∪ {y, y'} and X ∪ {p} over X; it embeds into A over X ∪ {y, y'} (`lem:extension` (1)). We show that (y, p) is a twin pair over X (`defn:twin-pair`). Let D ⊇ X ∪ {y} be finite, let y* ∈ τ(D) for the twin rule of Lemma 4.4 for z = y, and let π ∈ G fix D ∖ {y} with π(y) = y*. On X ∪ {y, y*} and on X ∪ {y, p}, the two new points have the type of y over X and no relation tuple contains both of them. So the map that fixes X ∪ {y} and sends y* to p is an isomorphism, and (y, π(y)) lies in the G_X-orbit of (y, p). In the same way (y', p) is a twin pair over X. So y and y' are joined by a chain of two twin pairs. By [09], Lemma 1.7 (3) and Lemma 1.3 (2), A has least supports. ([09], Setting 1.1, states that its Sections 1 and 2 need no linear order.) ∎

**Lemma 4.7. PROVED.** The generic two-graph T has no algebraicity and least supports. For x ∈ T, the graph e_x on T ∖ {x} with e_x(y, y') = [R(x, y, y')] is the random graph, and G_x acts on T ∖ {x} as Aut(T ∖ {x}, e_x).

*Proof.* No algebraicity: Lemmas 4.4 and 4.5 (c). The two-graph condition on {x, a, b, c} gives R(a, b, c) = e_x(a, b) + e_x(b, c) + e_x(a, c) mod 2. So a permutation of T that fixes x is an automorphism of T if and only if it is an automorphism of e_x. The graph e_x has the extension property: for finite disjoint U, V ⊆ T ∖ {x}, let e' be the graph on {x} ∪ U ∪ V ∪ {y} that agrees with e_x on U ∪ V, joins y to U and not to V, and has x isolated. Its two-graph agrees with T on {x} ∪ U ∪ V, by the formula above. Since T is homogeneous and its age is the class of all finite two-graphs, some point y of T realises it, and then e_x(y, u) = 1 for u ∈ U and e_x(y, v) = 0 for v ∈ V. So e_x is the random graph. Now let X be finite. If X = ∅, then G is 2-transitive on T (R is a relation on 3-sets), so G is primitive on T. If x ∈ X, then G_X acts on T ∖ X as the stabiliser of X ∖ {x} in Aut(e_x), which is primitive on its orbits by Lemma 4.6 (the age of the random graph is a free amalgamation class) and [09], Lemma 1.3 (1). By [09], Lemma 1.3 (2), T has least supports. ∎

### 4.5 Check of observation O7

| structure | twin rule | status |
|---|---|---|
| pure set | τ(D) = A ∖ D | PROVED (Lemma 4.5 (d)) |
| random graph | y is a twin of z over D ∖ {z} and y is not adjacent to z; "adjacent" also works | PROVED (Lemmas 4.2, 4.5 (a)) |
| free amalgamation classes, Forb_h classes | free twin | PROVED (Lemmas 4.4, 4.5) |
| generic two-graph | R(y, z, c) false for all c ∈ D ∖ {z}; "true for all c" also works | PROVED (Lemma 4.5 (c); for "true": a 4-set {y, z, c, c'} then contains 2 + 2[R(z, c, c')] triples) |
| (N, E) with n ≥ 2 infinite classes, or infinitely many infinite classes | y E z (the only possible type of (z, y), since D may contain a point of the class of z) | PROVED (Lemma 4.2) |
| metric spaces M_δ, distances 1..δ | d(y, z) = 1; if δ ≥ 2 also d(y, z) = 2 (the triangle inequality needs d(y, z) ≤ 2 d(z, c), and d(z, c) = 1 occurs) | PROVED (Lemma 4.2; the configuration is a metric space with distances in {1, ..., δ}) |
| rational Urysohn space (infinitely many relations) | none: coherence (t3) forces one distance r = d(z, y) for all D, but D may contain c with d(z, c) < r/2, and then a twin y over D ∖ {z} has d(y, z) ≤ 2 d(z, c) < r | PROVED |

So O7 is correct. Its remark "lem:twin-rule-exists needs a fixed point; amenability gives only an invariant measure" is also correct, and Lemma 4.2 removes the need for a fixed point in the binary case.

### 4.6 Stationary independence relations

[TZ] = K. Tent, M. Ziegler, *On the isometry group of the Urysohn space*, J. London Math. Soc. 87 (2013); arXiv:1109.3811v3 (`scratchpad/dl/13a-tz/tz.txt`). A *stationary independence relation* (SIR) on A is a relation A_1 ⫝_B A_2 between finite sets with Invariance, Monotonicity (A ⫝_B CD implies A ⫝_B C and A ⫝_(BC) D), Transitivity, Symmetry, Existence and Stationarity ([TZ], Definition 2.1, lines 56 to 95; CITED).

**Lemma 4.8. PROVED.** Let ⫝ be an SIR on A, and suppose that A has no algebraicity. For finite D ⊇ S ∪ {z}, let D' = D ∖ {z} and

τ_⫝(D) = { y : y has the type of z over D', and y ⫝_(D') z }.

Then τ_⫝ satisfies (t1), (t2) and (t4). It satisfies (t3), and so it is a twin rule, if ⫝ has the property

(DM) if D' ⊆ D_1', y has the type of z over D_1', and y ⫝_(D_1') z, then y ⫝_(D') z.

The SIR of a free amalgamation class ([TZ], Example 2.2 (1)(c)) has (DM).

*Proof.* (t1): Existence gives a point y of the type of z over D' with y ⫝_(D') z. The point y is not in D', since z ∉ D'. We show y ≠ z, that is, z ⫝̸_(D') z. Suppose z ⫝_(D') z. By no algebraicity, some z_2 ≠ z has the type of z over D'. By Existence, some pair (u, u_2) has the type of (z, z_2) over D' and u u_2 ⫝_(D') z. By Symmetry and Monotonicity, u ⫝_(D') z and u_2 ⫝_(D') z. By Stationarity (compare with z ⫝_(D') z), u and u_2 have the type of z over D' ∪ {z}, so u = z = u_2. But u ≠ u_2. By Stationarity, all points of τ_⫝(D) have the same type over D, so τ_⫝(D) is one G_D-orbit (homogeneity), and G_D preserves it (Invariance). (t2): y has the type of z over D'. (t4): Invariance, since σ fixes z. (t3) under (DM): if D ⊆ D_1 and y ∈ τ_⫝(D_1), then y has the type of z over D', y ⫝_(D') z by (DM), and y ∉ D. For free amalgamation, y ⫝_(D_1') z says that no relation tuple with entries in D_1' ∪ {y, z} contains both y and z; this implies the same for D'. ∎

**Lemma 4.9 ((t3) can fail for τ_⫝). PROVED.** Let δ ≥ 3, and let ⫝ on M_δ be the independence of the canonical amalgam: A_1 ⫝_B A_2 if d(a_1, a_2) = min({d(a_1, b) + d(b, a_2) : b ∈ B} ∪ {δ}) for all a_1 ∈ A_1 ∖ B, a_2 ∈ A_2 ∖ B. Let c, z ∈ M_δ with d(z, c) = 1, D = {z} and D_1 = {z, c}. Then τ_⫝(D) = {y : d(y, z) = δ} and τ_⫝(D_1) = {y : d(y, c) = 1, d(y, z) = 2}. These sets are disjoint, so (t3) fails.

That ⫝ is an SIR on M_δ is the analogue of [TZ], Example 2.2 (1)(b), for the bounded Urysohn space; I did not check the axioms for M_δ (CITED by analogy). M_δ is binary, so it has twin rules anyway (Lemma 4.2). **Whether every structure with an SIR, no algebraicity and finitely many relations has twin rules is OPEN.** The obstacle is (t3): the SIR chooses the "most independent" twin over each finite set, and these choices are not coherent when the base grows. [TZ] note (line 186) that their examples satisfy the upward property "A ⫝_B C and B ⊆ B' imply A ⫝_(B') C"; (t3) needs the downward property (DM).

### 4.7 A structure with no twin rule, and the open question

**Proposition 4.10. PROVED; (e) CITED.** Let R be the random graph, and let Q be the 4-ary relation Q(x, y, u, w) ⟺ (x ≠ y, u ≠ w and (E(x, y) ↔ E(u, w))). Let R^± = (R, Q).
- (a) Aut(R^±) consists of the automorphisms of R and the anti-automorphisms of R (bijections with E(g x, g y) ↔ ¬E(x, y)). R^± is homogeneous.
- (b) R^± has no algebraicity.
- (c) R^± does not have least supports (it fails for tuples of length 2).
- (d) For every z ∈ R, there is no twin rule for z over ∅.
- (e) Age(R^±) does not have EPPA ([BHK], Theorem 1.1: "graphs modulo global complementation" do not have EPPA; CITED, statement read, proof not checked). So R^± is not an example for the question below.

*Proof.* (a) Let g preserve Q, and fix a pair e_0 of distinct points. If E(g e_0) ↔ E(e_0), then E(g e) ↔ E(e) for every pair e, so g ∈ Aut(R); otherwise g is an anti-automorphism. The converse is clear. The same argument shows that a partial isomorphism of R^± with at least two points in its domain is a partial isomorphism or a partial anti-isomorphism of R. The complement of R has the extension property, so there is an anti-automorphism α of R. If p is a partial anti-isomorphism, then α^(-1) p is a partial isomorphism of R; it extends to h ∈ Aut(R), and α h extends p. One-point maps extend, since R is vertex-transitive.
(b) G_X ⊇ Aut(R/X), and R has no algebraicity.
(c) Let x ∈ R. Choose h ∈ Aut(R) with h(x) = α^(-1)(x); then α h is an anti-automorphism that fixes x. So G_x is transitive on R ∖ {x}: Aut(R/x) has the two orbits N(x) and R ∖ (N(x) ∪ {x}), and α h exchanges them. The partition into these two sets is G_x-invariant, so G_x is not primitive on R ∖ {x}. By [09], Lemma 1.3 (1), R^± does not have least supports. (Directly: on the orbit of pairs, the relation "(x, y) ≈ (x', y') if x = x' and E(x, y) ↔ E(x', y')" is invariant, and the class of (x, y) is supported by {x, y} and by {x, y''} for y'' ≠ y in the class, but not by {x}.)
(d) Let z ∈ R. Choose 1, 2, 3, 4 ∈ R such that D = {z, 1, 2, 3, 4} induces the pentagon with vertex set Z/5 (z = 0, edges {i, i + 1}). The map i ↦ 2i mod 5 maps the edges {i, i+1} to the non-edges {2i, 2i+2}, so it is an anti-isomorphism of the pentagon that fixes 0. By (a), it extends to some σ ∈ Aut(R^±) with σ(z) = z and σ(D) = D. Let D' = {1, 2, 3, 4}. An element of Aut(R^±) that fixes 1 and 2 preserves E(1, 2), so Aut(R^±/D') = Aut(R/D'). Hence the points z' ∉ D that satisfy (t2) for D are the points y ∉ D with E(y, i) ↔ E(z, i) for i = 1, 2, 3, 4, and their G_D-orbits are O_+ = {y : E(y, z)} and O_− = {y : ¬E(y, z)} (both non-empty by the extension property). For y ∈ O_+, the point σ(y) satisfies (t2) for σ(D) = D and E(σ(y), z) ↔ ¬E(y, z). So σ(O_+) = O_− and σ(O_−) = O_+. By Lemma 4.1, there is no twin rule. ∎

**Question (item 4). OPEN.** Do EPPA, no algebraicity, least supports and finitely many relations imply that twin rules exist? I did not find a counterexample. Evidence: among the five reducts of the random graph, the three with EPPA ([BHK], Theorem 1.1: the pure set, the random graph, the two-graph) have twin rules and least supports (Lemmas 4.2, 4.5, 4.6, 4.7). R^± has neither EPPA nor least supports nor twin rules (Proposition 4.10). For the fifth reduct, the two-graph up to complementation, [BHK] shows that it has no EPPA; I expect that it has no twin rules either (an anti-automorphism that fixes z and stabilises a set D whose link at z is a self-complementary graph would exchange the two twin types "R(y, z, c) ≡ 0" and "R(y, z, c) ≡ 1"), but I did not write out a proof. In the obstructions of Lemma 4.1 that I know, an element σ ∈ G_(S∪{z}) exchanges two twin types, and the same σ exchanges the two blocks of an imprimitive action of some G_X. Whether this is always so is the open point. [13b], Lemma 3.7, gives explicit twin rules for the generic Z/p-two-graphs with a generic order, again without extreme amenability.

## 5. Reading (R2)

Summary. The coarse local coefficients of reading (R2) give a false statement already for the random graph (Proposition 5.1). With refined local coefficients, at enumerated subsets, Chapter 3 transfers to injective tuples, except at one point: the extraction lemma meets the symmetry group of a finite set, and the reconstruction needs to divide by its order (Proposition 5.8). In characteristic 0, the whole proof structure of Chapter 4 then works for EPPA structures with twin rules (Theorem 5.11, Corollary 5.12). In characteristic 2 it fails for the pure set (injective tuples) and for the two-graph (sets).

### 5.1 Where Chapters 3 and 4 use the linear order

I read every lemma of `sec:cogs`, `sec:criterion`, `defn:slice`, `lem:slice` and Chapter 4, and searched the text for "increasing", "<" and "order".

| place in the note | use of the order | without the order |
|---|---|---|
| `conv:linear-order`, `defn:increasing-tuples`, `conv:parameters` (2), (3) | d-sets are increasing d-tuples; S-orbits consist of increasing tuples | use d-sets, or injective tuples |
| `defn:local-coefficients`: positions ι ∈ Inj(m, d) | ι increasing; (O, ι) is the orbit of a pair (a ⊇ b) | coarse: orbits of pairs of sets (fails, Proposition 5.1); refined: orbits of pairs (a, b̄) with b̄ an enumeration (Definition 5.2); for injective tuples: all injections ι |
| `defn:balanced`, `lem:projections` | the maps δ_j | verbatim for injective tuples; for a non-increasing injection ι, v_ι is a relabelling of some v_(ι'), so (3) holds |
| `defn:switch`, `lem:switch`, `defn:duo-orbit`, `lem:duo-orbit-one-pair`, `lem:cogs`, `lem:duo-orbit-exists` | only "a is increasing" | verbatim for injective tuples |
| `lem:product-ramsey`, `lem:switches-exist` | the order of the index set {1, ..., N}, not of A | verbatim |
| `lem:coefficient-spaces`, `lem:local-closure`, `lem:balanced-local` | none | verbatim |
| `lem:extraction`, last step (line 2428): "c and a are increasing tuples with the same entries, so c = a" | **essential** | for injective tuples c = a∘σ for a permutation σ; Lemma 5.5 |
| `lem:minimality`, `lem:lifting` | through `lem:extraction` | symmetrised cogs; Lemma 5.6 |
| `prop:reconstruction` | through `lem:lifting`; the list of orbits | classes {Q∘σ} of orbits and division by \|Σ_Q\|; Proposition 5.8 |
| `lem:least-supports-coordinates`, `rmk:conj-hypothesis`, `cor:degree-one` | (1)(b): "π preserves <, so it fixes X pointwise" | not needed for the main proof; [09], Lemma 1.3 gives least supports without an order |
| `defn:slice`, `lem:slice` (1) (line 2885): slices of increasing tuples are increasing | inessential | verbatim for injective tuples |
| `thm:kpt` | Fraïssé order classes of [KPT] | replaced by EPPA (Section 2) |
| `lem:fixed-classes` | through extreme amenability | Theorem 3.3, Corollary 3.4 |
| `lem:support`, `defn:twin-rule`, `lem:twin-rule-pairs`, `lem:twin-rule-cogs`, `lem:generic-slice-replacement` | none (positions of tuples only) | verbatim for injective tuples |
| `lem:twin-rule-exists` | through extreme amenability | Lemmas 4.2, 4.4 (twin rules as a hypothesis) |
| induction of `thm:ramsey-main` | none beyond the lemmas above | verbatim for injective tuples |

### 5.2 The coarse local coefficients give a false statement

**Proposition 5.1. PROVED.** Let R be the random graph, d = 3, and F any field. There is a G-equivariant subspace W ⊆ Lin_F binom(R, 3) with W ≠ Ŵ^c. Age(R) has EPPA (Hrushovski; [KR], line 1596, CITED), R has no algebraicity, least supports (Lemma 4.6) and twin rules (Lemma 4.2). So reading (R2) with coarse local coefficients is false for every field.

*Proof.* The coarse coefficient at an edge {p, q} adds two numbers that the structure distinguishes only after an enumeration of {p, q}.

*The subspace.* Let Q_3 be the set of the 3-sets that induce a path with two edges; it is one orbit, by homogeneity. In b = {p, q, x} ∈ Q_3 with edges pq and px, the point p is the *centre*. For an ordered pair (p, q) of adjacent points and v ∈ Lin_F Q_3, let

α_v(p, q) = Σ { v({p, q, x}) : x adjacent to p, x not adjacent to q, x ≠ q },

the sum over the sets of Q_3 that contain the edge pq and have centre p. Let W = {v ∈ Lin_F Q_3 : α_v(p, q) = 0 for every ordered pair (p, q) of adjacent points}. It is G-equivariant, since α_(g v)(g p, g q) = α_v(p, q).

*Two elements of W.* (i) Let y have four pairwise non-adjacent neighbours q, x, r, s, and let w_1 = {y, q, x} + {y, r, s} − {y, q, r} − {y, x, s}; all four sets have centre y. Then α_(w_1)(y, q) = 1 − 1 = 0, and in the same way α_(w_1)(y, x) = α_(w_1)(y, r) = α_(w_1)(y, s) = 0; all other values are 0. So w_1 ∈ W. (ii) Let y have three pairwise non-adjacent neighbours q, x, r, and let w_2 = {y, q, x} + {y, x, r} + {y, q, r}. Then α_(w_2)(y, q) = 2, and in characteristic 2 w_2 ∈ W.

*The spaces E^c.* We write the coarse coefficients of a vector v ∈ Lin_F Q_3; the coordinates for orbits of 3-sets other than Q_3 are 0 for such v.
- m = 3: E_(Q_3) = F, since W ≠ 0; E_Q = 0 for the other orbits Q of 3-sets. So Ŵ^c ⊆ Lin_F Q_3.
- m = 2, an edge {p, q}: for the sets of Q_3 that contain {p, q}, the third point is adjacent to exactly one of p, q. These pairs (b, {p, q}) form one orbit Ω: for b = {p, q, x} with centre p and b' = {p, q, x'} with centre q, the map p ↦ q, q ↦ p, x ↦ x' is an isomorphism from R|b to R|b', and it extends to an element of G that maps {p, q} to itself. So the coordinate is α_v(p, q) + α_v(q, p), and E = {0} for W. Condition: α_v(p, q) + α_v(q, p) = 0.
- m = 2, a non-edge {q, x}: the coordinate is β_v({q, x}) = Σ {v({p, q, x}) : p adjacent to q and to x}. Since β_(w_1)({q, x}) = 1, E = F. No condition.
- m = 1, a point y: the coordinates are c_y(v) = Σ {v(b) : y is the centre of b} and e_y(v) = Σ {v(b) : y ∈ b is an end point of b}. For w ∈ W: e_y(w) = Σ_(p adjacent to y) α_w(p, y) = 0, and 2 c_y(w) = Σ_(q adjacent to y) α_w(y, q) = 0. So E = {0} if char F ≠ 2, and E ⊆ F × {0} if char F = 2. Condition: e_y(v) = 0, and c_y(v) = 0 if char F ≠ 2.
- m = 0: the coordinate for Q_3 is Σ_b v(b) = Σ_y c_y(v). For W it is 0 if char F ≠ 2. Condition (char F ≠ 2): Σ_b v(b) = 0.

*A vector of Ŵ^c ∖ W.* Choose a triangle y_0, y_1, y_2 and three further points z_0, z_1, z_2, where z_i is adjacent to y_i only. Indices are modulo 3. Let b_i^+ = {y_i, y_(i+1), z_i} and b_i^− = {y_i, y_(i−1), z_i}; both are in Q_3 with centre y_i. Let v = Σ_i (b_i^+ − b_i^−). Then:
- α_v(y_i, y_(i+1)) = v(b_i^+) = 1 and α_v(y_(i+1), y_i) = v(b_(i+1)^−) = −1; α_v(y_i, z_i) = v(b_i^+) + v(b_i^−) = 0 and α_v(z_i, y_i) = 0. So the edge conditions hold.
- c_(y_i)(v) = v(b_i^+) + v(b_i^−) = 0 and c_(z_i)(v) = 0; e_(y_i)(v) = α_v(y_(i+1), y_i) + α_v(y_(i−1), y_i) = −1 + 1 = 0 and e_(z_i)(v) = 0; Σ_b v(b) = 0.

So v ∈ Ŵ^c for every field. But α_v(y_0, y_1) = 1 ≠ 0, so v ∉ W. ∎

Program `eppa13a_checks` recomputes all values α, β, c, e and the sums above for v, w_1 and w_2 (Section 7, check A; COMPUTED).

### 5.3 Refined local coefficients

**Definition 5.2.** Let m ≤ d, and let Q̃ be a G-orbit of injective m-tuples. Let I^r_d(Q̃) be the set of the G-orbits Ψ of pairs (a, b̄) with a ∈ binom(A, d), b̄ ∈ Q̃ and set(b̄) ⊆ a. For v ∈ Lin_F binom(A, d) and b̄ ∈ Q̃, let v_Ψ(b̄) = Σ {v(a) : (a, b̄) ∈ Ψ} and v|^r_(Q̃)(b̄) = (v_Ψ(b̄))_Ψ. Define E^r_(Q̃) and Ŵ^r with all m ≤ d and all orbits Q̃ of injective m-tuples.

**Lemma 5.3. PROVED.** (1) For every G-equivariant W: W ⊆ Ŵ^r ⊆ Ŵ^c. (2) If A has a linear order, Ŵ^r = Ŵ^c = Ŵ (Lemma 1.4). (3) In Proposition 5.1, v ∉ Ŵ^r: the refined coordinates at the enumerated edge (y_0, y_1) separate α_v(y_0, y_1) = 1 from α_v(y_1, y_0) = −1, and E^r = {(0, 0)} there. (4) Let A have no algebraicity, and let A^< be A with an independent generic linear order (it exists, since Age(A) has strong amalgamation). Every G-equivariant W is Aut(A^<)-equivariant, and its local closure Ŵ^< in the sense of the note satisfies Ŵ^< ⊆ Ŵ^r.

*Proof.* (1) W ⊆ Ŵ^r as in `lem:local-closure`. Fix an enumeration b̄ of an m-set b. The pairs (a, b) of one orbit Ω are the pairs (a, b) with (a, b̄) in one of finitely many orbits Ψ. So v|^c_Q(b) = L(v|^r(b̄)) for a linear map L that depends only on the orbits, E^c_Q = L(E^r), and the conditions of Ŵ^r imply those of Ŵ^c. (3) Direct. (4) In the same way, every G-orbit Ψ is a union of Aut(A^<)-orbits (O, ι) of the note (for the increasing enumeration), so the refined coefficients are linear images of the coefficients of the note. ∎

By (4), if A^< satisfies the hypotheses of `cor:ramsey-main` (Ramsey, no algebraicity, least supports), then W = Ŵ^< for every G-equivariant W. This is a different route, through a Ramsey expansion (question Q2), and it gives the finer closure Ŵ^<, not Ŵ^r. Whether Ŵ^< = Ŵ^r for G-equivariant W is OPEN.

### 5.4 Injective tuples: the analogue of Chapter 3

**Setting.** Inj_m is the set of injective m-tuples of A. For an injective tuple a and σ ∈ Sym(m), a∘σ = (a_(σ(1)), ..., a_(σ(m))). For an orbit Q ⊆ Inj_m (possibly over a finite set S), Q∘σ is an orbit, and Σ_Q = {σ : Q∘σ = Q} is a group; for a ∈ Q it is isomorphic to the group that the setwise stabiliser of set(a) induces on set(a), which is Aut(A|set(a)) when S = ∅ (homogeneity). For W ⊆ Lin_F Inj_d, the local coefficients are those of `defn:local-coefficients` with injective tuples and *all* injections ι: {1, ..., m} → {1, ..., d}. Write Ŵ^inj for the local closure.

*Relabelling.* For σ ∈ Sym(m), (O, ι) ↦ (O, ι∘σ) is a bijection I_d(Q) → I_d(Q∘σ). Let R_σ be the induced map F^(I_d(Q)) → F^(I_d(Q∘σ)). Then v_(O, ι∘σ)(b∘σ) = v_(O, ι)(b), so

v|_(Q∘σ)(b∘σ) = R_σ(v|_Q(b)) for every v, b ∈ Q and σ. (∗)

So E_(Q∘σ) = R_σ(E_Q), the conditions of Ŵ^inj at Q∘σ are equivalent to those at Q, and for σ ∈ Σ_Q the space E_Q is R_σ-invariant. A vector u ∈ F^(I_d(Q)) ⊗ Lin_F Q is *symmetric* if u(c∘σ) = R_σ(u(c)) for all c ∈ Q and σ ∈ Σ_Q. By (∗), every v|_Q is symmetric.

**Lemma 5.4 (verbatim transfer). PROVED.** The statements and proofs of `lem:finitely-many-orbits`, `lem:projections`, `lem:switch`, `lem:duo-orbit-one-pair`, `lem:cogs`, `lem:duo-orbit-exists`, `lem:switches-exist`, `lem:coefficient-spaces`, `lem:local-closure`, `lem:balanced-local`, `lem:slice` and Chapter 4 from `lem:support` to `lem:generic-slice-replacement` hold for orbits of injective tuples, with "increasing" deleted. I checked each proof: the order of A is used only through the facts that the tuples are increasing (`conv:parameters`, `lem:slice` (1)), and these facts are not used in the arguments, except in `lem:extraction`. For `lem:projections` (3) with an arbitrary injection ι whose image misses j, write ι = δ_j ∘ ι'' with ι'' = δ_j^(-1) ∘ ι.

**Lemma 5.5 (extraction for injective tuples). PROVED.** Let Q ⊆ Inj_m be an orbit, m ≥ 1, a ∈ Q, Q' ⊆ Inj_(m') an orbit with m' ≤ m, u ∈ F^I ⊗ Lin_F Q', D ⊇ set(a) ∪ atoms(u) finite, b with π_1, ..., π_m a switch of a over D, and P = (1 − π_m) ∘ ... ∘ (1 − π_1). Then

P(u) = Σ { u(a∘σ) · cog(a∘σ, b∘σ) : σ ∈ Sym(m), a∘σ ∈ Q' }.

Here cog(x, y) denotes the alternating sum Σ_K (−1)^|K| · (mixed tuple of (x, y) for K), as in `defn:duo-orbit` (2). So P(u) = 0 if m' < m or if Q' is not of the form Q∘σ, and P(u) = Σ_(σ ∈ Σ_Q) u(a∘σ) · cog(a∘σ, b∘σ) if Q' = Q.

*Proof.* The induction in the proof of `lem:extraction` does not use the order. It gives P(c) = 0 unless every a_j is an entry of c, and P(c) = Σ_K (−1)^|K| c^K otherwise, where c^K replaces every entry a_j with j ∈ K by b_j. If every a_j is an entry of c ∈ Q' and m' ≤ m, then m' = m and c = a∘σ for a unique σ. Then c^K = (a∘σ)^K is the mixed tuple of (a∘σ, b∘σ) for the set σ^(-1)(K), and |σ^(-1)(K)| = |K|. So P(c) = cog(a∘σ, b∘σ). ∎

If Δ is a duo orbit of Q and σ ∈ Sym(m), then Δ∘σ = {(x∘σ, y∘σ) : (x, y) ∈ Δ} is a duo orbit of Q∘σ: if y'' with π_1, ..., π_m is a switch of x over D, then y''∘σ with π_(σ(1)), ..., π_(σ(m)) is a switch of x∘σ over D. For (a, b) ∈ Δ and λ ∈ E_Q, the *symmetrised cog* is S_λ(a, b) = Σ_(σ ∈ Σ_Q) R_σ(λ) · cog(a∘σ, b∘σ); its terms are cogs of pairs in the duo orbits Δ∘σ of Q. Its value at the tuple (mixed tuple of (a, b) for K)∘σ is (−1)^|K| R_σ(λ); these tuples are pairwise distinct. Since R_τ R_σ = R_(στ), S_λ(a, b) is symmetric.

**Lemma 5.6 (lifting). PROVED.** Let W ⊆ Lin_F Inj_d be equivariant, Q ⊆ Inj_m an orbit with 1 ≤ m ≤ d, λ ∈ E_Q, and (a, b) in a duo orbit Δ of Q. Then some w' ∈ W satisfies w'|_Q = S_λ(a, b) and w'|_(Q') = 0 for every orbit Q' of length at most m that is not of the form Q∘σ.

*Proof.* As in `lem:lifting`. Choose w ∈ W with w|_Q(a) = λ, let D = set(a) ∪ atoms(w), choose a switch b'' of a over D with (a, b'') ∈ Δ, and let w'' = P(w) ∈ W. By `lem:local-closure` (1), w''|_(Q') = P(w|_(Q')). By Lemma 5.5 and (∗), w''|_(Q') = 0 for the orbits Q' of the statement, and w''|_Q = Σ_(σ ∈ Σ_Q) R_σ(λ) · cog(a∘σ, b''∘σ) = S_λ(a, b''). Choose g ∈ G with g(a) = a and g(b'') = b, and let w' = g(w''). Since g(c∘σ) = g(c)∘σ, we get w'|_Q = S_λ(a, b). ∎

**Lemma 5.7 (symmetric balanced vectors). PROVED.** Let Q be an orbit of length m ≥ 1 with BLin_F(Q) = Cog_F(Q), let E ⊆ F^(I_d(Q)) be R_σ-invariant for all σ ∈ Σ_Q, and suppose that |Σ_Q| ≠ 0 in F. Then every symmetric u ∈ BLin_E(Q) is a sum of vectors S_λ(a, b) with λ ∈ E and (a, b) in duo orbits of Q.

*Proof.* We average over Σ_Q. By `lem:coefficient-spaces`, u = Σ_r λ_r · cog(a^r, b^r) with λ_r ∈ E. For σ ∈ Σ_Q, let (T_σ x)(c) = R_σ(x(c∘σ^(-1))). A vector x is symmetric if and only if T_σ x = x for all σ. A direct computation gives T_σ(λ · cog(a, b)) = R_σ(λ) · cog(a∘σ, b∘σ). Let Avg = |Σ_Q|^(-1) Σ_σ T_σ. Then u = Avg(u) = Σ_r S_(λ_r / |Σ_Q|)(a^r, b^r). ∎

**Proposition 5.8 (reconstruction for injective tuples). PROVED.** Let d ≥ 0. Suppose that |Σ_Q| ≠ 0 in F and BLin_F(Q) = Cog_F(Q) for every orbit Q ⊆ Inj_m with 1 ≤ m ≤ d. Then W = Ŵ^inj for every equivariant W ⊆ Lin_F Inj_d.

*Proof.* We follow `prop:reconstruction`, with classes of orbits. Choose representatives Q_1, ..., Q_t of the classes {Q∘σ : σ ∈ Sym(m)} of the orbits of length at most d, with non-increasing lengths. Let N_i be the set of v with v|_(Q_(i')) = 0 for all i' ≥ i; by (∗) this is the set of v with v|_(Q') = 0 for every orbit Q' in these classes. As in the note, N_1 = {0} and N_(t+1) is the whole space. Suppose Ŵ^inj ∩ N_i ⊆ W, and let v ∈ Ŵ^inj ∩ N_(i+1) and Q = Q_i of length m. It is enough to find w ∈ W ∩ N_(i+1) with w|_Q = v|_Q: then w|_(Q∘σ) = v|_(Q∘σ) by (∗), so v − w ∈ Ŵ^inj ∩ N_i ⊆ W. The case m = 0 is as in the note. Let m ≥ 1. All orbits of length m − 1 lie in later classes, so v|_Q is balanced (`lem:balanced-local`), and it is symmetric with values in E = E_Q. By Lemma 5.7, v|_Q = Σ_r S_(λ_r)(a^r, b^r) with λ_r ∈ E. Lemma 5.6 gives w_r ∈ W with w_r|_Q = S_(λ_r)(a^r, b^r) and w_r|_(Q') = 0 for every orbit Q' of length at most m outside the class of Q; so w_r ∈ N_(i+1). Let w = Σ_r w_r. ∎

**Example 5.9 (the hypothesis on |Σ_Q| is needed). PROVED.** Let A = (N, =), char F = 2, d = 2. BLin_F(Q) = Cog_F(Q) for Q = Inj_1 and Q = Inj_2: for Inj_2, a balanced vector v (zero row and column sums) equals Σ_(x,y) v(x, y) · cog((x, y), (o_1, o_2)) for two new points o_1 ≠ o_2, where cog((x, y), (o_1, o_2)) = (x, y) − (o_1, y) − (x, o_2) + (o_1, o_2), since the extra terms are Σ_y c_y(v)(o_1, y) + Σ_x r_x(v)(x, o_2) − (Σ v)(o_1, o_2) = 0; and ((x, y), (o_1, o_2)) is a switch over every finite set that avoids o_1, o_2, so it lies in a duo orbit. But Σ_(Inj_2) = Sym(2) has order 2 = 0 in F. Let ℓ({x, y}) = (x, y) + (y, x), let I be the sum-zero subspace of Lin_F binom(N, 2), and W = ℓ(I). The coefficients of w ∈ W are: at a pair (x, y), the vector (w(x, y), w(y, x)), so E = F(1, 1); at a point x, the row and column sums (r_x(w), c_x(w)), so E = F(1, 1); at the empty tuple, Σ w = 2 Σ u = 0, so E = 0. Hence Ŵ^inj is the set of symmetric v, that is, ℓ(Lin_F binom(N, 2)). It contains ℓ({a, b}) ∉ W. So W ≠ Ŵ^inj. For the 2-sets of N, the same W = I satisfies I = Ŵ^r (the coefficient at the empty tuple gives Σ v = 0).

### 5.5 From injective tuples to sets

**Proposition 5.10. PROVED.** Let d ≥ 0, and suppose that |Aut(A|c)| ≠ 0 in F for every set c ⊆ A with |c| ≤ d. If W' = Ŵ'^inj for every equivariant W' ⊆ Lin_F Inj_d, then W = Ŵ^r for every equivariant W ⊆ Lin_F binom(A, d).

*Proof.* Let ℓ: Lin_F binom(A, d) → Lin_F Inj_d, ℓ(v)(ā) = v(set(ā)); it is injective and equivariant. Let Õ ⊆ Inj_d be an orbit, ι an injection, and c̄ ∈ Q̃. All pairs (set(ā), ā∘ι) with ā ∈ Õ lie in one orbit Ψ(Õ, ι), and every Ψ arises in this way. Let (a, c̄) ∈ Ψ(Õ, ι). The enumerations of a in Õ are the maps π∘ā_0, π ∈ Aut(A|a), for one of them ā_0, and they are pairwise distinct (homogeneity). We can choose ā_0 with ā_0∘ι = c̄. Then π∘ā_0 satisfies (π∘ā_0)∘ι = c̄ if and only if π fixes set(c̄) pointwise. Let n be the number of these π, the order of the pointwise stabiliser of set(c̄) in Aut(A|a). It divides |Aut(A|a)|, so n ≠ 0 in F, and it depends only on Ψ. So ℓ(v)_(Õ, ι)(c̄) = n · v_(Ψ(Õ, ι))(c̄), that is, ℓ(v)|_(Q̃)(c̄) = M(v|^r_(Q̃)(c̄)) for an injective linear map M. Hence E_(Q̃) for ℓ(W) is M(E^r_(Q̃)), and v ∈ Ŵ^r if and only if ℓ(v) ∈ (ℓ(W))^inj-hat. If v ∈ Ŵ^r, then ℓ(v) ∈ ℓ(W) by the hypothesis, and v ∈ W. ∎

### 5.6 The main step for injective tuples, and the conclusion in reading (R2)

**Theorem 5.11 (`thm:ramsey-main` under EPPA). PROVED.** Let A be a countable homogeneous structure with finitely many relations. Suppose that Age(A) has EPPA, A has no algebraicity and least supports, and for every finite S and z ∉ S there is a twin rule for z over S. Let char F = 0. Then BLin_F(Q) = Cog_F(Q) for every finite S, every m ≥ 1 and every S-orbit Q of injective m-tuples.

*Proof.* The proof of `thm:ramsey-main`, with three changes. Step 2 takes the twin rule from the hypothesis instead of `lem:twin-rule-exists`, and uses `lem:twin-rule-cogs` and `lem:generic-slice-replacement` for injective tuples (Lemma 5.4). Step 3 uses `lem:support`, which needs no order. Step 4 uses Corollary 3.4 (characteristic 0 and EPPA) instead of `lem:fixed-classes`, with X = S and U = Cog_F(Q); U is S-equivariant by `lem:cogs`, and the coefficients of a balanced v sum to 0 by `lem:projections` (3). ∎

**Corollary 5.12 (reading (R2), characteristic 0). PROVED.** Under the hypotheses of Theorem 5.11, for every d and every field F of characteristic 0: every equivariant W' ⊆ Lin_F Inj_d satisfies W' = Ŵ'^inj, and every G-equivariant W ⊆ Lin_F binom(A, d) satisfies W = Ŵ^r.

*Proof.* Theorem 5.11 with S = ∅, Proposition 5.8 and Proposition 5.10; in characteristic 0 all group orders are non-zero in F. ∎

**Examples. PROVED.** The hypotheses of Theorem 5.11 hold for: the pure set; the random graph; every free amalgamation class in a finite relational language, for example the random K_n-free graphs and the random 3-hypergraph (EPPA: [SS], Corollary 1.9 with Proposition 5.3, CITED; no algebraicity and least supports: Lemma 4.6; twin rules: Lemmas 4.4, 4.5 (a)); the generic two-graph T (EPPA: [EHKN], Theorem 1.1; Lemma 4.7; Lemma 4.5 (c)). So Corollary 5.12 holds for these structures in characteristic 0. For T this holds although T with a linear order is not Ramsey ([EHKN], Corollary 7.2), so the route through a Ramsey expansion with an order (Lemma 5.3 (4)) does not apply to T directly.

**Example 5.13 (O6: the two-graph in characteristic 2). PROVED.** Let T be the generic two-graph, F = F_2, d = 2, and let Z and φ be as in Example 3.7. Let W = {v ∈ Z : φ(v) = 0}. Then W is G-equivariant, Ŵ^r = Ŵ^c = Z, and W ≠ Z. So reading (R2) fails in characteristic 2, with either kind of local coefficients, for a structure with EPPA, no algebraicity, least supports and twin rules.

*Proof.* For d = 2 the refined and the coarse coefficients carry the same data (the enumerations of a 1-set are trivial, and for m = 2 the only orbit Ψ of pairs (a, b̄) with a = set(b̄) has the coefficient v(set b̄)). G is 2-transitive, so there is one orbit of 2-sets, one of points, and one of pairs (a, {x}). The coefficients of v are: v(e) at a 2-set e; deg_x(v) = (∂_2 v)(x) at a point x; Σ_e v(e) at the empty set. For W: E = F at 2-sets (W ≠ 0: it contains ∂_3 t for t ∉ R); E = 0 at points, since W ⊆ Z; E = F at the empty set, since Σ ∂_3 t = 3 = 1. So Ŵ = Z. A triangle t ∈ R gives ∂_3 t ∈ Z ∖ W. ∎

This agrees with Corollary 5.12 and Proposition 5.10: |Aut(T|c)| = 2 for a 2-set c, and 2 = 0 in F_2. The structure A_3 of Proposition 1.5 is T with a generic order, and W here is the subspace W_T of [R], Theorem 7.3 (in characteristic 2, the condition r_x = c_x of [R] is deg_x = 0, and φ_T with apex p is φ by Example 3.7 (c)).

**Positive characteristic (OPEN in general).** Corollary 5.12 holds in characteristic p if (i) p does not divide |Aut(A|c)| for |c| ≤ d (Propositions 5.8 and 5.10), and (ii) condition (C_F) of Theorem 3.3 holds for every finite S and every S-orbit of injective m-tuples with m ≤ d (Step 4). Both conditions fail for the pure set and the two-graph when p = 2 ≤ d (Corollary 3.5 (2) with σ a transposition). I did not decide whether (ii) holds for p > d, for example for the pure set: (C_F) asks for groups of order prime to p that are transitive on a set of m-tuples containing a given finite set; for m = 2 the groups x ↦ αx + β of F_(2^k), with p ∤ 2^k − 1, suffice.

## 6. Conclusion for Q1

### 6.1 The answer

- **Reading (R1)** (the setting of the note: A has a linear order, and the reduct A⁻ without the order has EPPA): **negative.** The groups Aut(A/X) have no non-trivial compact subgroups (Lemma 1.3), so Step 4 has no replacement by averaging (Section 1.4). The conclusion fails for A_3 in characteristic 2, although Age(A_3⁻) has EPPA and A_3 has no algebraicity and least supports (Proposition 1.5).
- **Reading (R2) with the coarse local coefficients** (orbits of pairs (a ⊇ b) of sets): **false**, for the random graph, d = 3, every field (Proposition 5.1). The coarse coefficients forget which point of b plays which role.
- **Reading (R2) with refined local coefficients** (orbits of pairs (a, b̄) with b̄ an enumeration of b), or with injective tuples:
  - **characteristic 0: positive.** If Age(A) has EPPA, A has no algebraicity and least supports, and twin rules exist, then W = Ŵ^r for every d and every G-equivariant W (Corollary 5.12). Twin rules exist when all relations have arity at most 2 (Lemma 4.2) and when A has free twins (Lemma 4.4), for example for free amalgamation classes, Forb_h classes and the generic two-graph.
  - **characteristic 2: negative** for the generic two-graph, d = 2 (Example 5.13 = O6), although it satisfies all these hypotheses. For injective tuples, already the pure set fails in characteristic 2 (Example 5.9).
  - **characteristic p > 2: OPEN** in general; sufficient conditions are in Section 5.6.

### 6.2 The ingredients of the proof structure of Chapter 4 in reading (R2), refined

| ingredient | in Chapter 4 | under EPPA | status |
|---|---|---|---|
| reduction "BLin = Cog for all orbits ⇒ W = Ŵ" | `prop:reconstruction` | Proposition 5.8 (injective tuples, symmetrised cogs, needs \|Σ_Q\| ≠ 0 in F) and Proposition 5.10 (sets, needs \|Aut(A\|c)\| ≠ 0 in F for \|c\| ≤ d) | PROVED |
| Step 1: K is a group containing G_(S∪T) | formal | verbatim | PROVED |
| Step 2: twin rules | `lem:twin-rule-exists` (extreme amenability) | hypothesis; true for binary structures (Lemma 4.2) and for structures with free twins (Lemma 4.4); false for R^± (Proposition 4.10, no least supports) | PROVED for these classes; OPEN in general (Section 4.7) |
| Step 2: slice replacement | `lem:twin-rule-cogs`, `lem:generic-slice-replacement` | verbatim for injective tuples (Lemma 5.4) | PROVED |
| Step 3: K = G_S | `lem:support` (least supports) | verbatim | PROVED |
| Step 4: v ∈ Cog | `lem:fixed-classes` (extreme amenability) | Corollary 3.4 (EPPA, characteristic 0); Theorem 3.3 under (C_F) | PROVED in characteristic 0; in characteristic p only under (C_F) |
| induction on m | `thm:ramsey-main` | Theorem 5.11 | PROVED (characteristic 0) |

### 6.3 The role of the characteristic

In Chapter 4 the field plays no role: extreme amenability gives an exact fixed point among the 𝕋-valued characters for every field. Under EPPA, the groups G_X are never extremely amenable (Lemma 2.4). The proof then averages over finite groups at two places: the finite groups K̄ that compact subgroups induce on finite sets (Step 4, Lemma 3.2), and the symmetry groups Σ_Q ≅ Aut(A|c) of finite sets (Lemma 5.7, Proposition 5.10). In characteristic 0 these averages always exist. In characteristic p they exist only if the relevant groups have order prime to p. A group element that maps a tuple to a relabelling of itself by a permutation of order p forces p into these orders (Corollary 3.5 (2)). If some two-point substructure {a, b} has an automorphism that exchanges a and b (for example, if all relations are symmetric), then by homogeneity some element of G exchanges a and b, and this gives such a permutation of order 2. So characteristic 2 is a problem for most structures, and Examples 3.6, 3.7, 5.9 and 5.13 show that the conclusion can fail there.

### 6.4 Consistency with the companion report [13b]

[13b] was written in parallel and nobody has checked it. Its claims agree with this report:
- [13b], Proposition 6.6, finds that reading (R2) with coarse coefficients fails for the random graph at d = 4 in every characteristic different from 2 ("chiral" orbits). Proposition 5.1 here gives a failure at d = 3 in every characteristic, with a different mechanism (the coarse coefficient at an edge adds the two "centres").
- [13b], Proposition 6.8, finds that injective tuples fail for the generic Z/p-two-graph T_p at d = 2 over F_p. For p odd, |Aut(T_p|c)| = 2 is non-zero in F_p for a 2-set c, so condition (i) of Section 5.6 holds, and by Proposition 5.8 the failure must come from BLin ≠ Cog, that is, from Step 4 and condition (ii). This agrees with [13b], Theorem 4.3 (Step 4 fails for S = ∅) and Lemma 3.9 (orbit sizes divisible by p).
- [13b], Theorem 3.4, proves EPPA for the generic Γ-two-graphs T_Γ (Γ finite abelian), and [13b], Proposition 3.5, proves no algebraicity and least supports. T_Γ has free twins (the 4-sets {∗, z, c, c'} satisfy the cocycle condition when T(∗, z, c) = 0 for all c and T(∗, c, c') = T(z, c, c')). So, if [13b] is correct, Corollary 5.12 applies to T_Γ in characteristic 0.
- [13b], Theorem 5.1, shows that in characteristic 0 the cocycle mechanism of [R] gives no counterexample in reading (R1). This agrees with the role of the characteristic in Section 6.3.

### 6.5 Remarks related to Q2

These remarks are outside the task and are only pointers. [EHKN], Corollary 7.2 (line 546) shows that the class of finite two-graphs with a linear order is not Ramsey; [EHKN], Introduction, item (3) (line 70), says that in all cases known to the authors except finite groups, an EPPA class has a Ramsey expansion by linear orders of "a variant" of the class, and that two-graphs seem to be an exception. Lemma 2.4 (2), (3) shows that a non-trivial automorphism group cannot be both extremely amenable and the closure of a union of compact subgroups.

### 6.6 Open questions

1. Do EPPA, no algebraicity, least supports and finitely many relations imply that twin rules exist (Section 4.7)? Does every structure with a stationary independence relation and no algebraicity have twin rules (Section 4.6)?
2. Does amenability of the groups G_X give the conclusion of `lem:fixed-classes` in characteristic 0 (Section 3.5)?
3. Does plain EPPA give a dense locally finite subgroup of Aut(A), or of G_X (Section 2.3)?
4. Reading (R2), characteristic p > 2: does condition (C_F) hold for injective tuples of length m ≤ d < p, for example for the pure set, the random graph and the two-graph (Section 5.6)?
5. Reading (R1), characteristic different from 2, d ≥ 3: is W = Ŵ for A_3?
6. For a structure A with no algebraicity and its generic order expansion A^<, is Ŵ^< = Ŵ^r for every G-equivariant W (Lemma 5.3 (4))?

---

## 7. Computations

Program: `experiments/local-coefficients/examples/eppa13a_checks.rs` (new, standalone, no shared code). Command:

```
cd experiments/local-coefficients && RAYON_NUM_THREADS=2 timeout 900 cargo run --release --example eppa13a_checks
```

Output (run of this session):

```
A. vector v: {[0, 1, 3]: 1, [0, 1, 4]: -1, [0, 2, 3]: -1, [0, 2, 5]: 1, [1, 2, 4]: 1, [1, 2, 5]: -1}
   alpha(y0,y1) = 1, alpha(y1,y0) = -1, max|c_y| = 0, max|e_y| = 0, total = 0
   w1: all alpha = 0: true; beta({7,8}) = 1; c_6 = 0
   w2: all alpha even: true; c_11 = 3; total = 3
A. PASS
B. 1000 cycles in 20 random two-graphs on 9 points: phi independent of the apex and of the presentation: true
B. PASS
C. i -> 2i mod 5 is an anti-isomorphism of the pentagon fixing 0: true
C. PASS
D. 200 random balanced vectors on injective pairs: decomposition into cogs with new points o1,o2 holds: true
D. PASS
E. group of order 21 (odd: true), transitive on the 21 2-subsets of F_7: true; averaging kills 100 random sum-zero vectors over F_2: true
E. PASS
ALL: PASS
```

- Check A recomputes the coefficients of Proposition 5.1 on the 15 points that carry v, w_1 and w_2 (points 0, 1, 2 are y_0, y_1, y_2; points 3, 4, 5 are z_0, z_1, z_2; point 6 with 7 to 10 carries w_1; point 11 with 12 to 14 carries w_2). The sums of Proposition 5.1 involve only the sets in the support, so the finite computation is exact. It also checks that all sets in the supports induce paths with two edges.
- Check B tests Example 3.7 (b), (c): for random graphs e on 9 points, the two-graph of e satisfies the 4-set condition, and for 1000 random sums of triangles, the apex formula of (c) gives the same value for every apex o and agrees with the definition φ(∂_3 t) = [t ∈ R].
- Check C tests the anti-isomorphism of Proposition 4.10 (d).
- Check D tests the decomposition of Example 5.9 over the integers.
- Check E tests the odd-order group of Example 3.6 for q = 7 (transitivity on 2-subsets, and Lemma 3.2 over F_2).
