# 09-check-1. Referee report LS1-general on Sections 1 and 2 of proof/09-least-supports.md

Status of this file: finished (second run). The first run of this referee saved only a list of preliminary verdicts without details. This run checked every item again, from the start.

Object: `proof/09-least-supports.md` ("the report"), Sections 1 and 2, and the program of Section 7.
Sources: `experiment.tex` ("the note"); [BKL] = Bojańczyk, Klin, Lasota, `scratchpad/dl/bkl/bkl.txt`; [KPT] = `scratchpad/dl/kpt/kpt.txt`; [EHN] = `scratchpad/dl/ehn/ehn.txt`; [05] = `proof/05-refutation-ramsey.md`. All paths `scratchpad/...` are relative to `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/`.
Programs: `experiments/local-coefficients/examples/ls_binary.rs` (the program of the report) and `experiments/local-coefficients/examples/ls_check1_indep.rs` (new; written for this check; it shares no code with `ls_binary.rs`).

Notation as in the report: G = Aut(A), G_X = Aut(A/X); (H1) = no algebraicity; (LS) = least supports for every length; (PR) = G_X is primitive on each of its orbits on A \ X, for every finite X; (ST) = the stabiliser form of Lemma 1.2.

---

## 0. Verdicts

| item | verdict | note |
|---|---|---|
| Lemma 1.2 (LS iff ST) | correct | both directions checked against `defn:least-supports`, `rmk:supports` and Steps 1, 2 of `lem:support` |
| Lemma 1.3 (1) (LS implies PR) | correct | needs neither (H1) nor an order |
| Lemma 1.3 (2) (H1 and PR imply LS) | correct | my own derivation (Section 1.1) gives the same induction; it is the induction of [BKL], Theorem 9.3 |
| Remark 1.4 (a) | correct | under (H1), condition (1) of [BKL], Theorem 9.3, for all d is (PR) |
| Remark 1.4 (b) | correct | |
| Remark 1.4 (c) | correct | "only if" proved in the report; "if" is [05], Lemma 2.2, which I checked again |
| Lemma 1.6 (orbital graphs) | correct | |
| Lemma 1.7 (twin pairs and blocks) | correct | nit N2 |
| Corollary 1.8, Remark 1.9 | correct | |
| Lemma 2.1 (copy lemma) | correct | |
| Lemmas 2.2, 2.3 | correct | [KPT], Theorem 4.8, is an equivalence (checked at the source, `kpt.txt`, line 1109) |
| Theorem 2.4 (free amalgamation) | **error, repaired; the claim holds** | the notion "unrelated" of Setting 2.4a, read in A, makes Step 2 false for relations of arity at least 3 (Section 2.3); with "unrelated over X" the proof is correct |
| Lemma 2.6, Corollary 2.7 | correct | |
| Lemma 2.8 | correct | |
| Proposition 2.10 | correct | |
| Proposition 2.11 | correct | |
| Theorem 2.12 (exact criterion) | correct | |
| Corollary 2.13 | correct | under (H1), the test decides (LS) for all lengths by a finite computation; (H1) is necessary (Section 3) |
| Lemma 2.14 | correct | |
| Program `ls_binary` | correct (core and the encodings I checked) | the core implements Theorem 2.12 (3) and Corollary 2.13; the axioms of Run 1 agree with the descriptions of Sections 3.1 to 3.10 of the report; Runs 1 to 6 reproduced; an independent program agrees (Section 4); the Cherlin encoding not checked |

**Summary.** I found one error. In Theorem 2.4 (the only proof of (LS) for row 4 of the table, free amalgamation classes of arity at least 3), Step 2 claims that the new point p is "unrelated" to the points of F in A. With the definition of Setting 2.4a this is false for every pair of points of the random ordered 3-uniform hypergraph. So Step 1 never applies there, and the chains of Step 3 do not exist as written. The repair is one definition: z and z' are *unrelated over X* if no relation tuple of A with all entries in X ∪ {z, z'} contains both. Step 1 uses unrelatedness only inside X ∪ {z, z'}, and Step 2 gives exactly this local property. With the repair, Theorem 2.4 holds, with chains of length at most 2. For binary languages the two notions agree, so rows 1, 3a, 3b are not affected. All other items of Sections 1 and 2 are correct. The exact test (Theorem 2.12 with Corollary 2.13) decides (LS) for every length by a finite computation, for binary structures with (H1) whose ages are determined by triples; the core of the program implements it correctly, and it gives the known answers on two structures with least supports and two structures without them.

---

## 1. Section 1 of the report: the three forms of the hypothesis

### 1.1 My derivation of Lemma 1.3 (2), and [BKL], Theorem 9.3

*Honesty note.* In this run, the file printed the proof of Lemma 1.3 (2) together with its statement, so the derivation below was not written blind. The first run of this referee reports a blind derivation, but its text was not saved.

**Claim.** Under (H1) and (PR), A has (LS).

*Derivation.* By Lemma 1.2 it suffices to prove (ST). The key step is an exchange lemma.

*(E) Let E be finite, let c ≠ d be points outside E, and let H ≤ G with G_(E ∪ {c}) ≤ H and G_(E ∪ {d}) ≤ H. Then G_E ≤ H.* Let K = H ∩ G_E and let R be the orbit of c under G_E. The set B = {k(c) : k ∈ K} is a block of G_E on R: if g ∈ G_E and g(k_1(c)) = k_2(c), then k_2^(-1) g k_1 fixes c, so it lies in G_(E ∪ {c}) ≤ K, and g ∈ K, so g(B) = B. By (H1), the orbit of c under G_(E ∪ {d}) is infinite, since c ∉ E ∪ {d}. So some θ ∈ G_(E ∪ {d}) ≤ K moves c, and B has at least two points. By (PR), B = R. Let π ∈ G_E. Then π(c) = k(c) for some k ∈ K, so k^(-1) π ∈ G_(E ∪ {c}) ≤ K, and π ∈ K ≤ H.

*(E) implies (ST).* Let G_C ≤ H and G_D ≤ H. Induction on |C ∪ D|. If C ⊆ D or D ⊆ C, there is nothing to prove. Otherwise choose c ∈ C \ D, d ∈ D \ C and put E = (C ∪ D) \ {c, d}. Then G_(E ∪ {c}) ≤ G_C ≤ H and G_(E ∪ {d}) ≤ G_D ≤ H, so G_E ≤ H by (E). The pair (C, E) has union (C ∪ D) \ {d}, so G_(C ∩ E) = G_(C \ {c}) ≤ H by induction. The pair (C \ {c}, D) has union (C ∪ D) \ {c}, so G_(C ∩ D) ≤ H by induction. ∎

*Comparison.* The proof of the report is the same: its relation ~ on R is "u ~ v if u, v lie in one translate of the block B". [BKL], Theorem 9.3 (page 29 of `bkl.txt`), proves "(1) implies (2)" with the same induction on |C ∪ D|, the same choice of c, d, E, and the same two applications of the induction hypothesis. The only difference is the proof of G_E ≤ H: [BKL] assumes condition (1), "c · G_E ⊆ c · (G_(E ∪ {c}) + G_(E ∪ {d}))", and writes π(c) = τ(c) with τ a product of elements of G_(E ∪ {c}) and G_(E ∪ {d}). Under (H1), condition (1) for all d is (PR): the orbit of c under the group generated by G_(E ∪ {c}) and G_(E ∪ {d}) is a block of G_E (this group contains the stabiliser G_(E ∪ {c}) of c in G_E), and it has at least two points by (H1); conversely, a block B ∋ c of G_E with a second point d is stabilised by G_(E ∪ {c}) and by G_(E ∪ {d}), so condition (1) forces B = R. This confirms Remark 1.4 (a). (A typo in [BKL]: "G_(D ∪ {d}) ≤ H" in the proof should be "G_(E ∪ {d}) ≤ H"; it does not matter.) [BKL], Fact 9.2, states "admits least supports iff (ST)"; Lemma 1.2 proves the corresponding statement for (LS) of the note.

### 1.2 Lemma 1.2

*(ST) implies (LS).* H = {π : π(K) = K} is a subgroup, and "T supports K" is "G_T ≤ H" by `defn:least-supports` (2). The set X of entries of a tuple of K supports K (`rmk:supports` (2)). The intersection Y of the subsets of X that support K supports K, by (ST) applied finitely often. For any finite T that supports K, (ST) gives that T ∩ X supports K, so Y ⊆ T. Correct.

*(LS) implies (ST).* The relation π(c) ~ π'(c) iff π^(-1) π' ∈ H is well defined because G_C ≤ H (the computation is Step 1 of the proof of `lem:support`, line 4858 ff. of the note), it is an invariant equivalence relation, and π ∈ H iff π(K) = K (Step 2 of `lem:support`, with `rmk:supports` (1)). So C and D support K, the least support Y lies in C ∩ D, and G_(C ∩ D) ≤ G_Y ≤ H. The degenerate case C = ∅ forces H = G and is harmless. Correct.

### 1.3 Lemma 1.3 (1)

The class B of c is mapped to the class of π(c) by every π ∈ G_X, so G_(X ∪ {c}) and G_(X ∪ {c'}) stabilise B. Since c ≠ c' are outside X, (X ∪ {c}) ∩ (X ∪ {c'}) = X, and (ST) with the subgroup H = Stab_(G_X)(B) of G gives G_X ≤ H. So B is G_X-invariant and B = R. Correct; neither (H1) nor an order is used.

### 1.4 Remark 1.4

(a) See Section 1.1. Correct.

(b) *(ST) implies "every H ⊇ G_X equals some G_Y, Y ⊆ X".* Y is the least set as in Lemma 1.2; for π ∈ H, G_(π(Y)) = π G_Y π^(-1) ≤ H, so Y ⊆ π(Y), hence Y = π(Y); π preserves the order, so it fixes Y pointwise. *Converse.* If H = G_Y with Y ⊆ C and y ∈ Y \ D, then by (H1) some element of G_D moves y, contradicting G_D ≤ G_Y. Correct. (The first direction does not use (H1); the second does.)

(c) *"Only if".* The relation π(x, c) ≈ π'(x, c) iff π^(-1) π' ∈ Stab_(G_X)(B) is a well-defined invariant equivalence relation on the orbit of (x, c), of length |X| + 1 ≤ k, and X ∪ {c}, X ∪ {c'} support its class. Correct, without (H1) and without the order. *"If"* is [05], Lemma 2.2. I checked its proof again: Step 1 (a pair of equivalent tuples that differ at one position, by (H1)), Step 2 (the position is free, by primitivity of G_(c') with |c'| = m - 1), Step 3 (induction on m with the relation E' on the shorter tuples, which is transitive because all extensions of c' are E-equivalent by Step 2). With `lem:least-supports-coordinates` (2) this gives (LS_k). Correct.

### 1.5 Lemma 1.6, Lemma 1.7, Corollary 1.8, Remark 1.9

- Lemma 1.6 (Higman): correct.
- The sentence "if (z, z') is a twin pair over X and ρ ∈ G_X, then (ρ(z), ρ(z')) is a twin pair over X": correct (conjugate the automorphism π of `defn:twin-pair` by ρ and apply it to ρ^(-1)(D)).
- Lemma 1.7 (1): y ∉ X since y ∈ R; π fixes D \ {z} = X ∪ {y}; π(z) ~ π(y) = y ~ z; ρ maps (z, π(z)) to (z, z'). Correct.
- Lemma 1.7 (2): π_n ∈ G_X because X ⊆ D_n \ {z}; `lem:finitely-many-orbits` (line 1750) uses `thm:homogeneous-oligomorphic` and no order. Correct (nit N2).
- Lemma 1.7 (3): (i) ⇒ (ii) by (2) and Lemma 1.6; (ii) ⇒ (iii) since the edges of Γ(z, z') are G_X-images of (z, z'); (iii) ⇒ (i) by (1). Correct; (iii) ⇒ (i) does not need (H1).
- Corollary 1.8: for m = 1 a duo orbit of Q is exactly an orbit of twin pairs over S with first entry in Q (`defn:twin-pair`, line 2813), the cog is z - z' (`defn:duo-orbit` (2)), and BLin_F(Q) is the space of vectors with coefficient sum 0 (`eg:balanced` (1)). The functional "sum of the coefficients over one class" vanishes on all cogs and is 1 on x - y. Correct.
- Remark 1.9 (a): `thm:permutation`, `thm:poset`, `thm:metric` (lines 3366, 3680, 4325) state BLin_F(Q) = Cog_F(Q) for every finite S and every S-orbit of every length m ≥ 1; with m = 1 and Corollary 1.8 they give (PR), and with (H1) they give (LS). Correct as a conditional remark. Remark 1.9 (b): correct, and it states its dependence on Theorem 4.18.

---

## 2. Section 2 of the report: the general lemmas

### 2.1 Lemma 2.1 (copy lemma)

`lem:extension` (1) applies with Y = B, Z = D and g = id_D, because B|_D = A|_D by (c1) and B embeds into A by (c4). The isomorphisms h ∘ ψ (from A|_D to A|_((D \ {z}) ∪ {q})) and φ ∘ h^(-1) (from A|_(X ∪ {z, q}) to A|_(X ∪ {z, z'})) extend to π and ρ by homogeneity; π ∈ G_X since X ⊆ D \ {z}; ρπ(z) = z' shows that z' lies in the orbit of z. This is the characterisation of `defn:twin-pair`. The converse takes B = A|_(D ∪ {π(z)}). Correct.

### 2.2 Lemmas 2.2 and 2.3

Lemma 2.2: (H1) and (ST) are properties of the permutation group. Correct.

Lemma 2.3: [KPT], Theorem 4.8 (`kpt.txt`, line 1109, page 25): "Let K be a Fraïssé order class and A = Flim(K). Then the following are equivalent: (i) Aut(A) is extremely amenable. (ii) K has the Ramsey property." It is an equivalence, as the proof needs. A structure of the note is countably infinite (`defn:relational-structure`), so its age (without the empty structure) is a Fraïssé order class, as in the proof of `thm:kpt` (line 4661), which also identifies the Ramsey property of [KPT] with `defn:ramsey-class`. The topology of `conv:topology` (1) depends only on the permutation group. A and A' may have different linear orders; [KPT], Theorem 4.8, is applied to each separately. Correct.

### 2.3 Theorem 2.4: the error and the repair

**The error.** Setting 2.4a: "Two distinct points u, v of an L-structure are *unrelated* if no relation tuple of L contains both u and v." Step 1 assumes "unrelated points of one orbit of G_X" of A. Step 2 concludes: "The point p is unrelated to every point of F, by the definition of the free amalgam." Read in A, this is false when L has a relation of arity at least 3.

*Counterexample to the literal claim.* Let L = {R} with R ternary, and let K be the class of finite 3-uniform hypergraphs (R symmetric, with no repeated entries). K has free amalgamation, so the random ordered 3-uniform hypergraph A is in Setting 2.4a (it is in row 4 of the table). Let p ≠ f be points of A. The ordered hypergraph on {p, f, w}, w new, with the hyperedge {p, f, w}, is in K^<. By `lem:extension` (1) with Z = {p, f}, some point w of A satisfies R(p, f, w). So no two distinct points of A are unrelated. Hence the conclusion of Step 2 is false, Step 1 never applies, and Step 3 gives no chain. As written, the proof of the chains (and so of (LS)) fails for row 4 whenever the language has a relation of arity at least 3. Step 3 (H1) is not affected.

**The repair.** Say that distinct points z, z' outside X are *unrelated over X* if no relation tuple of A whose entries all lie in X ∪ {z, z'} contains both z and z'. For binary languages this is the notion of Setting 2.4a.
- Step 1 with "unrelated over X": the hypothesis is used only in (c3), in the sentence "the tuples of A inside X ∪ {z, z'} are the tuples inside X ∪ {z} and the tuples inside X ∪ {z'}". This sentence needs exactly the local property. I checked (c1), (c2), (c3), (c4) again, also for tuples with repeated entries: ψ replaces every entry z by p; no tuple of B contains both z and p; the L-reduct of B is the free amalgam of A|_D and ψ(A|_D) over D_0, and both induce A|_(D_0) on D_0; the order of B is linear and ψ, φ preserve it because z and z' have the same cut of X.
- Step 2: B' is the free amalgam of A|_(X ∪ F) and a copy of A|_(X ∪ {y}) on X ∪ {p}; the embedding is an isomorphism from B' onto A|_(X ∪ F ∪ {p}). So no relation tuple of A inside X ∪ F ∪ {p} contains p and a point of F. In particular p and f are unrelated over X, for every f ∈ F. The other claims of Step 2 are correct: B'|_(X ∪ F) = A|_(X ∪ F) (copy tuples inside X ∪ F lie in X); p lies in the cut of X that contains y, because p is directly above the greatest point of F and all points of F have the cut of y; so the map that fixes X and sends y to p is an isomorphism, and p ∈ O by homogeneity.
- Step 3: (y, p) and (p, y') are twin pairs over X by the repaired Step 1. Lemma 1.7 (3) and Lemma 1.3 (2) give (LS).

So the claim of Theorem 2.4 holds, with chains of at most two twin pairs. [EHN], Definition 1.1 and the paragraph before it (`ehn.txt`, lines 345 to 370), define the free amalgam as in Setting 2.4a (tuples that meet both new parts are in no relation); this agrees with the report. *Suggested text:* in Setting 2.4a replace the definition of "unrelated" by the definition of "unrelated over X" above, write "unrelated over X" in Steps 1 and 3, and in Step 2 write "p and every point of F are unrelated over X".

### 2.4 Lemma 2.6, Corollary 2.7, Lemma 2.8

- Definition 2.5 and its symmetry: if Y witnesses the type t^(-1), then exchanging the names u', v' gives a witness for t (condition (ii) is replaced by its inverse isomorphism, and (iii) holds by (ii)). Correct.
- Lemma 2.6 (1): B is well defined (the 1-type of p is the 1-type of z and z'); (c2), (c3) follow from `lem:binary`; in (c4), the 3-point sets {c, z, p} satisfy (i), (ii), (iii) of Definition 2.5 with x = c. Correct.
- Lemma 2.6 (2): `lem:extension` (2) applies to Y|_({x, u'}) with Z = {u'}, g(u') = z and the finite set X ∪ {z}; it gives c ∉ X ∪ {z}. The map x ↦ c, u' ↦ z, v' ↦ q is injective (q = π(z) ≠ π(c) = c) and preserves the three types. Correct; (H1) is used only here.
- Corollary 2.7: correct.
- Lemma 2.8: R ∈ 𝒪 is transitive on A because every finite substructure of A satisfies (b); so R is asymmetric on A and, by (a), irreflexive and asymmetric on Y. The case analysis (q = x is impossible; q = u' or v' follows from (ii)) is complete. Correct. The list of structures after the lemma: I checked the axioms for Ord, the permutation, the random ordered graph, the ordered tournament and the poset with a linear extension; the encodings of PL, PG, 2P, GL, L3 belong to the check of Section 3 (referee LS2).

### 2.5 Proposition 2.10

The case k = 0: by (ii), c(x, u') = c(x, v') and x lies below both or above both, so the order of Y is linear and its only triangle is {c, c, e}. The case k ≥ 1: the new point w has the colours of y to X and the cut of y; its triangles {w, s, s'}, {w, s, y} = {c, c, τ}, {w, s, y'} = {c, c, ρ} (allowed since c ∈ I(σ) ⊆ I(ρ), from the triangle {y, y', s} = {σ, c, c}) and {w, y, y'} = {τ, ρ, σ} are allowed. The decomposition ℛ = ∪ ℛ_k is correct, and the case σ ∈ ℛ_(k-1) is treated (nit N4 of the report, already corrected). Correct.

### 2.6 Proposition 2.11

(H1): from strong amalgamation of the age of A_0 (`thm:no-algebraicity-strong-amalgamation`), one gets condition (SA) of `lem:amalgamation-class` for A_0; two linear orders that agree on the intersection extend to a linear order of the union; so (SA) holds for A, and `lem:amalgamation-class` gives (H1). The chain of A_0 is moved into the cut of y over X by `lem:extension` (1); its pairs remain twin pairs of A_0 by homogeneity of A_0; each w_i lies in the G_X-orbit of y (same A_0-type over X and same cut, then homogeneity of A). The copy structure B_0 of A_0 plus the order "p directly above or below z" satisfies (c1) to (c4) for A, since the age of A contains all linear orderings of members of the age of A_0. Correct.

### 2.7 Theorem 2.12 and Corollary 2.13

I checked every step.
- Step 1: Z on X ∪ {u, v} has all its substructures with at most three points in the age (inside X ∪ {u}: a copy of A|_(X ∪ {y}); {u, v}: the type t ∈ Π_ε; {u, v, x}: Y(t; τ(y, x)), which embeds since t ∈ Orb(P)). Since A is determined by triples, Z embeds; `lem:extension` (1), `lem:binary` and homogeneity put h(u), h(v) in R.
- Step 2: the map that fixes X and sends (u, v) to (u', v') preserves all types; `lem:binary` and homogeneity. Correct.
- Step 3: the realisation of Y(t_1, t_2, t_3) over X uses that t_1, t_2 ∈ C ⊆ Orb(P) and t_3 ∈ Orb(P), so that every triangle {a, b, x} is some Y(t_i; τ(y, x)). Transitivity of ~_C uses Step 1 for τ(u, w) ∈ Orb(P). Injectivity of C ↦ ~_C uses that every element of Orb(P) is realised in R (Step 1).
- Step 4: correct; the degenerate case Orb(P) = ∅ (R with one point) is also consistent.

Corollary 2.13 (1): the profiles of the orbits of the groups G_X are exactly the realisable sets, and Lemma 1.3 needs (H1). Corollary 2.13 (2): a realisable profile is realised over a set X' with at most N points, and Remark 1.4 (c), "only if", needs neither (H1) nor an order. Correct. The remark "twin types are the elements of Orb(Π_ε)" is correct for one 1-type: condition (ii) of Definition 2.5 says τ(u', x) = τ(v', x), and (iii) says that this type q occurs in A.

**Does the test decide (LS) for all lengths by a finite computation?** Yes, under three hypotheses that the computation does not check: A is binary, the age of A is determined by triples (and is given by its list of 3-point structures), and A has (H1). Then: the sets P are subsets of a finite set of types; Orb(P) and the closed sets are computed from the 3-point table; realisability of P is a finite search over structures on y and one point for each type of P (it suffices to take one point x_q for each q, as in the proof of Corollary 2.13 (2)); and by Corollary 2.13 (1) the answer is (LS) for all lengths. A failure at a realisable profile refutes (PR), hence (LS), even without (H1) (Lemma 1.3 (1)). A pass without (H1) proves nothing (Section 3, example (E4)). The program `ls_binary` handles only one 1-type; Theorem 2.12 covers several.

### 2.8 Lemma 2.14

(1): the two reducts are amalgamated on the same set B_1 ∪ B_2, which is possible because (SA) asks for a member on exactly B_1 ∪ B_2. (2): the finite structures that embed into A are, up to isomorphism, the members of C_1 ∧ C_2, so (1) is condition (SA) of `lem:amalgamation-class` (line 3255). Correct.

---

## 3. Global checks

I tested whether an argument of Sections 1 and 2, unchanged, proves (LS) for a structure that is known not to have it.

- (E1) (Q, E, <), dense classes (`eg:least-supports` (2)). Lemma 1.3 (2) does not apply: E is a non-trivial block of G = G_∅, so (PR) fails. Theorem 2.4 does not apply: the class of finite equivalence relations does not have free amalgamation, and Step 1 fails at (c4) (for c ∈ D_0 with c E z, B has c E z and c E p but not z E p). Lemma 2.8 does not apply: "E is an equivalence relation" is not a condition on pairs plus transitivity of an irreflexive relation. Proposition 2.10 does not apply: with the colours E, N, the only twin colour is E, and N is not reducible ({N, E, E} is not allowed). Proposition 2.11 does not apply: the reduct (Q, E) is not primitive on points. The exact test answers "no" at the empty profile (both programs; three closed sets, matching the three invariant equivalence relations equality, E, A × A).
- (E2) The convexly ordered equivalence relation. Its age is not "all linear orderings" of a class of L-structures, so Theorem 2.4, Proposition 2.10 and Proposition 2.11 do not apply; Lemma 2.8 does not apply for the reason of (E1). The exact test answers "no" at the empty profile (both programs). Over one point x, the profile {x < y, not x E y} gives three closed sets and {x < y, x E y} gives two (independent program), as expected by hand.
- (E3) A_4 of [G] (the separation relation with the order). It is not binary, so Sections 2.4 to 2.6 do not apply. Its age has no free amalgamation: any 4 distinct points of a circular order satisfy Sep in exactly one of the three pairings, so a tuple of Sep contains any two given points; so Theorem 2.4 does not apply. Lemma 1.3 is consistent with [G], Proposition 5.4 (e): (LS_3) fails, so by Remark 1.4 (c), "if", (PR) fails for some set with at most 2 points.
- (E4) A structure with algebraicity: A = Q × {0, 1} with the lexicographic order <, unary relations P_0, P_1 (second coordinate) and the binary relation N = {((a, 0), (a, 1))}. It is homogeneous (a finite partial isomorphism induces an order-preserving partial map of Q, which extends to an automorphism of (Q, <)), and Aut(A) ≅ Aut(Q, <). Every orbit of G_X is a singleton or an open interval of one fibre, on which G_X acts as the automorphisms of an interval of Q; so (PR) holds. (LS) fails: the class {(b, 0)} of equality on the orbit P_0 is supported by {(b, 0)} and by {(b, 1)} (G_((b,0)) = G_((b,1))), but not by ∅. So (H1) is necessary in Lemma 1.3 (2), in Remark 1.4 (b) (converse) and in Corollary 2.13 (1); the report states it each time, and the proof of Lemma 1.3 (2) uses it exactly at the choice of θ. The age of this A is determined by triples, so the exact test would pass for it; a pass is evidence of (LS) only together with (H1).

No argument of Sections 1 and 2 proves (LS) for these structures. The only defect that a global check exposes is the literal reading of "unrelated" in Theorem 2.4 (Section 2.3), and it does not produce a false (LS) claim: it makes the proof inapplicable, not wrong in its conclusion.

---

## 4. Computations

All runs in `experiments/local-coefficients`, built with `cargo build --release --example NAME`.

**4.1 Review of `ls_binary.rs`.** I read the code that the claims use. `closure` computes the smallest set containing {t, t^(-1)} that is closed under inverses and under "t_1, t_2 ∈ C, t_3 ∈ S, ok(t_1, t_2, t_3) ⇒ t_3 ∈ C", where ok(a, b, c) is the 3-point structure with τ(0, 1) = a, τ(1, 2) = b, τ(0, 2) = c; so Y(t_1, t_2, t_3) is ok(t_1, t_2, t_3) and Y(t; q) is ok(t, q, q), as used. `primitive` is Theorem 2.12 (3). The family of all sets Orb(P) is the closure of {all types} under intersection with the sets Orb({q}). For a non-primitive member S, every P with Orb(P) = S lies in P_max = {q : S ⊆ Orb({q})}, so the realisability search is complete; `realisable` assigns the pairs row by row and checks each triangle when its last pair is set. The encodings `relational` and `coloured` compute the types and the 3-point table from axioms. The axioms of the 19 structures of Run 1 and of M_δ (Run 2) agree with the descriptions of the ages in Sections 3.1 to 3.10 of the report (for example PK: < linear, P irreflexive, antisymmetric and transitive, P ⊆ <, E symmetric and triangle-free); the cyclic orders excluded in `coloured` are exactly the non-linear orientations of a triangle. Whether those descriptions agree with [05] and [06] belongs to the check of Section 3.

**4.2 Reruns.** `ls_binary all` (0.007 s): the output agrees with Run 1 of the report line by line, and the column "non-primitive" is 0 for the 16 positive structures and 1 for the 3 negative controls; "unexpected results: 0". `ls_binary metric 16`: M_δ passes for δ ≤ 16, family size ⌈δ/2⌉, twin types 1, 2 (Run 2). `ls_binary selftest`: "selftest passed", 0 disagreements between the realisability search and brute force on 7 tables (Run 4). `ls_binary cherlin 14` (7.0 s): "distinct classes: 1992 pass: 1992 fail: 0 classes with a non-primitive member of the family: 0" (Run 3). `ls_binary aptest 4` (1.1 s): "agree: 316 disagree: 0" (Run 5). `ls_binary search3` (0.03 s): "tables with amalgamation: 112 least supports: 49 ... fail at the empty profile: 63 fail only at a larger profile: 0" (Run 6). I did not rerun Runs 6b, 6c (several minutes each) and 7; they support only the remarks on open questions (Sections 0.7 and 7), not a claim of the table.

**4.3 Independent program `ls_check1_indep.rs` (new).** It uses its own encoding (relation matrices on at most three points, or a distance matrix with a linear order of three points), and a different algorithm: for every set P of types it enumerates all subsets C of Orb(P) and tests the two conditions of "closed" directly, so it counts the invariant equivalence relations of Theorem 2.12 (2); it decides realisability by its own backtracking search. Command: `./target/release/examples/ls_check1_indep` (0.15 s). Output (abbreviated: "..." replaces the count of non-primitive unrealisable sets, which is 0 everywhere, and the type lists of the witnesses are summarised in words):

```
random ordered graph                     types  4  profiles    16 (realisable    16)  least supports: yes  (expected yes; ...)
random ordered K3-free graph             types  4  profiles    16 (realisable    16)  least supports: yes  (expected yes; ...)
U_3 of the note (1..4, no (1,1,1))       types  8  profiles   256 (realisable   256)  least supports: yes  (expected yes; ...)
M_3^c (1..3, no (2,3,3), (3,3,3))        types  6  profiles    64 (realisable    64)  least supports: yes  (expected yes; ...)
M_6 (1..6)                               types 12  profiles  4096 (realisable  4096)  least supports: yes  (expected yes; ...)
(Q, E, <), dense classes                 types  4  profiles    16 (realisable    16)  least supports: no  (expected no; ...)
    witness: P = [], Orb(P) = [4 types], closed [the two types with E], 3 closed sets
convexly ordered equivalence             types  4  profiles    16 (realisable    16)  least supports: no  (expected no; ...)
    witness: P = [], Orb(P) = [4 types], closed [the two types with E], 3 closed sets
unexpected: 0
```

The two structures with known answers that the task asks for are the random ordered graph (least supports: [KPT] and Theorem 2.4 with Lemma 2.8; known answer yes) and (Q, E, <) (`eg:least-supports` (2); known answer no). Both programs give the known answers, and they agree on every structure that both contain. The per-profile output for (Q, E, <) and for the convexly ordered equivalence relation (`ls_check1_indep dense`, `ls_check1_indep convexly`) agrees with the hand computation of Section 3, (E1) and (E2).

---

## 5. Nits

- N1. Theorem 2.12, last paragraph: "the action of G_X on the orbit of y depends only on the profile" is loose. What the theorem shows is that the types of pairs of R and the lattice of G_X-invariant equivalence relations on R depend only on P.
- N2. Lemma 1.7 (2): "Let (z, z') be in Δ" should say "with first entry z", for example z' = π_n(z) for one n with (z, π_n(z)) ∈ Δ.
- N3. Remark 1.4 (a): the sentence "The orbit of c under this group is a block of G_E" should give the reason: the group contains G_(E ∪ {c}), the stabiliser of c in G_E.
- N4. Section 2.6 says "the program tests the stronger condition for all sets P of types"; for several 1-types the program is not applicable (it assumes irreflexive relations). The report says so in Section 7, "Limits".

## 6. What I did not check

- The axioms that encode PL, PG, 2P, GL, L3, PK and the Cherlin classes in `ls_binary.rs` (they belong to the check of Section 3), and the theory behind the one-point amalgamation test of Runs 5 and 6 beyond its comparison with [ABH], Theorem 3.2, that the program prints.
- HEX, Section 1.1 (I used [EHN], Definition 1.1, for the free amalgam).
- The lemmas of the note used as stated (`thm:homogeneous-oligomorphic`, `thm:no-algebraicity-strong-amalgamation`, `lem:poset-extension`); I read `lem:binary`, `lem:extension`, `lem:finitely-many-orbits`, `lem:amalgamation-class`, `lem:support`, `defn:twin-pair`, `defn:duo-orbit`, `defn:least-supports`, `rmk:supports` and `lem:least-supports-coordinates`.
