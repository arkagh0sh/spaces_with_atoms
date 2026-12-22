# 09-check-2. Referee report LS2-structures on proof/09-least-supports.md (Sections 0, 3, 4)

Status: finished (second run; the first run saved only a stub).

Object: `proof/09-least-supports.md` ("the report"): the table of Section 0.2, the claims of Section 0.1 about the structures, Sections 3 and 4.
Sources: `experiment.tex` ("the note"); [KPT], [EHN], [BF13], [B], [NVT], [ABH], [JLNW], [BKL] at the paths given in the report; HEX = `scratchpad/refs/hex.txt`; [HN19] = Hubička, Nešetřil, *All those Ramsey classes (Ramsey classes with closures and forbidden homomorphisms)*, arXiv:1606.07979v4, downloaded in this run to `scratchpad/dl09c/hn/hn.txt`. All `scratchpad/...` paths are relative to `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/`.
New programs: `experiments/local-coefficients/examples/check09_chains.rs` and `experiments/local-coefficients/examples/check09_cherlin_h1.rs` (standard library only). Build: `cargo build --release --example check09_chains --example check09_cherlin_h1` in `experiments/local-coefficients`.

---

## 0. Verdicts

**Summary.** I found no mathematical error in the proofs of Sections 3 and 4 for rows 1 to 8. Every Ramsey citation is at the place given, and the parameters are right. I found one false sentence in Section 0.1 (E1 below), one gap in row 9 (G1, repaired by a computation), and an improvement for row 6 (I1: a published proof of the Ramsey property exists). An independent program, which does not use Theorem 2.12, Lemma 2.8 or Proposition 2.10, confirms (H1) and (LS) for all binary rows, the twin types, and the chain lengths of Section 0.1.

The verdicts depend on the general lemmas of Sections 1 and 2 (Lemmas 1.3, 1.7, 2.1, 2.6, Theorem 2.4, Lemma 2.8, Proposition 2.10, Lemma 2.14). These are the subject of the referee LS1. I read the proofs that the structure claims use (Lemma 1.3 (2), Lemma 1.7 (1) and (3), Lemma 2.1, Theorem 2.4, Lemma 2.6 (1), Lemma 2.8, Proposition 2.10, Lemma 2.14) and found them correct (Section 2.0).

### 0.1 Verdicts per row

"Verified" means: I read the statement at the source, with the pinpoint, and checked that it applies with the parameters given. "Secondary" means: the source states the result and attributes it to others.

| no. | structure | Ramsey | (H1) | (LS), all lengths |
|---|---|---|---|---|
| 1 | Ord | correct (note, `eg:ramsey-class` (1)); [KPT] Thm 6.5 with Thm 4.8 verified | correct | correct (Thm 2.4; Lemma 2.8; [BKL] Cor. 9.5 verified); exact test reproduced |
| 1' | (Q,<,<), (Q,<,>) | correct (Lemma 2.3); [BF13] Section 3, "Fact", verified | correct (Lemma 2.2) | correct (Lemma 2.2) |
| 2 | permutation | [BF13] Thm 5.4 verified; [B] Cor. 1.4 (1) verified | correct (note, `lem:permutation-facts` (1)) | correct (Lemma 2.8); exact test reproduced |
| 3a | random ordered graph | [KPT] Thm 6.2 with Thm 4.8 verified | correct (Thm 2.4) | correct (Thm 2.4; Lemma 2.8); exact test reproduced |
| 3b | K_n-free ordered graph | [KPT] Thm 6.3 with Thm 4.8 verified | correct (Thm 2.4) | correct (Thm 2.4); for n = 3 also Prop. 2.10 (recomputed) and exact test |
| 4 | free amalgamation class with generic order (HEX) | [EHN] Thm 1.2 and Def. 1.1 verified; [KPT] Thms 6.9, 6.11 verified | correct (Thm 2.4) | correct (Thm 2.4, checked step by step) |
| 5 | generic ordered tournament | correct (Lemma 2.3 with row 3a, note `rmk:ordered-tournament`); [JLNW] Section 2, item 2 (secondary) verified | correct (Lemma 2.2) | correct (Lemma 2.2; Lemma 2.8); exact test reproduced |
| 6 | poset with linear extension | report: secondary only. **Upgrade (I1):** [HN19], Section 4.2.1, Theorem 4.12, with a proof; also [KPT] Addendum, pages 66-67 (secondary) | correct (note, `lem:poset-extension`) | correct (Lemma 2.8); exact test reproduced |
| 7a | U, U_n | U: [NVT] Ch. 2, Thm 13 (page 48) verified; U_3: [ABH] Thm 4.19 with (4,2,4,14,13) verified; U_n, n >= 4: [ABH] Thm 5.3 with (4,1,4,14,13), S = {K_n}, verified | correct (note, `lem:metric-facts` (1)) | correct (note, `lem:metric-twins` (1), `lem:metric-degree-one`); U, U_3: Prop. 2.10 recomputed, exact test reproduced |
| 7b | M_delta | [NVT] Ch. 2, Thm 13 verified | correct (cap-delta amalgam checked) | correct (Prop. 2.10; chains of length ceil(delta/2), sharp); exact test reproduced for delta <= 16 |
| 8a | PL, PG, 2P, GL, L3 | [B] Cor. 1.4 (2), (3), (4), Cor. 1.8, Thm 1.3 verified; for PL, PG, 2P they rest on row 6 (now [HN19]) | correct (Lemma 2.14) | correct (Lemma 2.8); exact test reproduced |
| 8b | PK | [B] Cor. 1.8 with P⃗ and F_3 verified; rests on row 6 | correct (Lemma 2.14) | correct (Section 3.9, every chain of ⊏ checked); exact test reproduced |
| 8c | M_3^c | [ABH] Thm 4.19 with (3,1,3,8,9) verified; Def. 1.6 forbids exactly 233 and 333 (recomputed) | correct (one-point rule rechecked) | correct (Prop. 2.10, recomputed); exact test reproduced |
| 9 | Cherlin classes, delta <= 14 | [ABH] Thm 4.19 verified | **gap (G1)**: rests on an unproved remark of [ABH]; **repaired** by an exact computation | correct, given (H1); exact test reproduced (1992 classes) |

### 0.2 Errors, gaps and improvements

- **E1 (error in wording, Section 0.1).** The sentence "So the hypothesis (LS) of Corollary 4.20 is not an obstacle for any structure of this project" is false as stated. The rational blocks of reversed rationals and the reversed rational blocks of rationals (`row:blocks-reversed`, `row:reversed-blocks`) have no algebraicity and Ramsey ages ([BF13], Theorem 1.2, line 64 of `bf.txt`: "The age of each countable homogeneous permutation forms a Ramsey class"), and they do not have least supports up to length 1 (the note, `rmk:counterexample-general`). The convexly ordered equivalence relation has a Ramsey age ([KPT], Corollary 6.8) and no (LS_1) (its classes are blocks). For these structures (LS) is the obstacle, and the conclusion fails already for d = 1. The rest of the report treats these exclusions correctly (Sections 0.6 and 5, item 1). *Repair:* replace "any structure of this project" by "any structure of the table of Section 0.2". The repair keeps every mathematical claim. The task text that summarises the report ("every Ramsey structure of this project has least supports") is also false; the report itself claims this only for its list.
- **G1 (gap, row 9, (H1)).** The report cites (H1) from the text before Definition 4.1 of [ABH]: the primitive parameters "are exactly the parameters where the class has strong amalgamation ... As one can verify". [ABH] gives no proof. The (LS) claim of row 9 uses Corollary 2.13, which needs (H1). The report checks (H1) by computation only for delta <= 4. *Repair (COMPUTED, exact):* Section 4.2 gives a finite criterion for (H1) and a program. All 1992 classes with delta <= 14 have no algebraicity; the 48 antipodal classes (negative controls) have algebraicity. So row 9 holds for delta <= 14, given Cherlin's admissibility theorem ([ABH], Theorem 3.2, for the existence of the Fraïssé limit) and the note, Theorem 1.28.
- **I1 (improvement, row 6 and rows PL, PG, 2P, PK).** The report says that the Ramsey property of the linearly extended posets rests on secondary sources only. [HN19], Section 4.2.1, gives a proof: "Theorem 4.12 ([64, 72]). The class P⃗ of all finite partial orders with a linear extension is Ramsey." The proof shows that P⃗ is a locally finite subclass of the ordered structures (the obstacles are quasi-cycles, Claim 4.11) and applies Theorem 2.11 and Theorem 3.21 of [HN19]. The Ramsey class of [HN19] (Section 1) uses copies, as `defn:ramsey-class`. I read the argument of Section 4.2.1; I did not check Theorems 2.11 and 3.21 of [HN19]. [KPT], Addendum (pages 66-67), is a further secondary source (Nešetřil–Rödl, Fouché). With this, the entries PL, PG, 2P and PK also rest on a proof, through [B].
- **Nits.** N1: Section 3.10 marks (H1) of M_3^c as CITED from [05]; Section 2.8 below gives a short complete proof, so it can be PROVED. N2: Section 0.1 says that the chains have length at most 3 except for M_delta; my computation shows that these bounds are attained (M_3^c needs 3; M_delta needs ceil(delta/2)). This is not an error.

---

## 1. The Ramsey citations

I read each statement in the downloaded text.

1. **[KPT]** (`dl/kpt/kpt.txt`). Theorem 4.8 (line 1109): for a Fraïssé order class K, Aut(Flim(K)) is extremely amenable if and only if K has the Ramsey property. Theorem 6.2 (line 1286, random ordered graph), Theorem 6.3 (line 1295, random K_n-free ordered graph), Theorem 6.5 (line 1318, Pestov, the rationals), Theorem 6.9 (line 1405, random ordered hypergraph of type L_0), Theorem 6.11 (line 1431, random 𝒜-free ordered hypergraph of type L_0, for a class 𝒜 of finite irreducible hypergraphs). Before Theorem 6.2 (pages 29-30) the text attributes the Ramsey property to Nešetřil and Rödl. Corollary 6.8 (convexly ordered equivalence relations are Ramsey) is used in E1. The use of Theorem 4.8 is explained in the note, proof of `thm:kpt` (copies of `defn:ramsey-class` against substructures of [KPT]). **Verified.**
2. **[EHN]** (`dl/ehn/ehn.txt`). Section 1.1 (lines 119-131): Ramsey class with substructures (copies). Theorem 1.2 (line 156): for a relational language L and a free amalgamation class K, K⃗ (all orderings) is a Ramsey class. Section 1.4, Definition 1.1 (line 360): amalgamation class = hereditary, joint embedding, amalgamation; free amalgamation: no tuple meets both new parts (tuples of vertices, so repeated entries are allowed). This is Setting 2.4a and HEX, Section 1.1 (`refs/hex.txt`, lines 62-80). The joint embedding property follows from the free amalgam over the empty set. **Verified.**
3. **[BF13]** (`refs/bf/bf.txt`). Section 2 (lines 72-89): Ramsey classes with embeddings; permutations (two linear orders) are rigid, so embeddings and copies correspond. Section 3, "Fact" (line 181): identity permutations and reversals are Ramsey classes. Theorem 5.4 (line 399): "The class of all permutations is a Ramsey class." Theorem 1.2 (line 64): the age of each countable homogeneous permutation is a Ramsey class (used in E1). **Verified.**
4. **[B]** (`dl09/bod-new/bod-new.txt`, arXiv:1204.3258v2). Page 2: Ramsey property with embeddings; list of Ramsey classes, including "the class of all finite partially ordered sets with a linear extension (see [12])". Theorem 1.3: C_1 ∧ C_2 is Ramsey if C_1, C_2 are strong amalgamation classes with the Ramsey property in disjoint finite signatures. Corollary 1.4 (1) permutations, (2) n linear orders (L3), (3) posets with a linear extension and an additional linear order (PL), (4) two posets, each with a linear extension (2P). Definition 1.7 and Corollary 1.8: C_1 ∧ C_2 is Ramsey for C_1 in {T⃗, G⃗, F⃗_n, P⃗, C⃗, V⃗} and C_2 in {T, G, F_n}; with (P⃗, G) this is PG, with (P⃗, F_3) this is PK. GL is Theorem 1.3 with C_1 = G⃗ (Ramsey by [KPT], Theorems 6.2 and 4.8; strong amalgamation) and C_2 = LO. **Verified** as statements; I did not read the proofs.
5. **[NVT]** (`agents/e1/dl-nvt/nvt.txt`, line 2312, page 48). "Theorem 13 (Nešetřil). Let T ⊂ ]0, +∞[ be closed under sums and S be an initial segment of T. Then M^<_S has the Ramsey property", where M^<_S is the class of finite ordered metric spaces with distances in S (line 2302). With T = {1, 2, ...} and S = {1, ..., delta} this is the age of M_delta; delta = 4 gives U. **Verified.**
6. **[ABH]** (`agents/e1/dl-mhg/mhg.txt`). Definition 1.3: Ramsey class with substructures. Definition 1.6, Definition 3.1, Theorem 3.2, Table 1, Theorem 3.3, Definition 4.1, Theorem 4.19 (line 1659), Theorem 5.3 (line 1749). I recomputed the parameters:
   - M_3^c = (3, 1, 3, 8, 9). The metric triangles with sides at most 3 and their perimeters: 111 (3), 112 (4), 122 (5), 123 (6), 133 (7), 222 (6), 223 (7), 233 (8), 333 (9). The odd perimeters p satisfy 2 < p < 6 + 2m, and p < 9 fails only for 333; the even perimeters satisfy p < 8 except 233. So exactly 233 and 333 are forbidden. Acceptable (1 <= 1 <= 3 <= 6; 7 <= 8, 9 <= 11; parities). Case (III): C = 8 > 2·3 + 1 = 7; K_1 + 2K_2 = 7 >= 5; 3K_2 = 9 >= 6; K_1 + 2K_2 ≠ 5; C' = C + 1. Primitive: 331 is allowed and C_0, C_1 >= 8. Table 1 row "1 3 8 9 2 (III) ∅ No 5-anticycle".
   - U_3 = (4, 2, 4, 14, 13). K_1 = 2 forbids the odd perimeters at most 4, that is 111 only; K_2 = 4 forbids nothing (the largest odd perimeters are 144 (9 < 10), 234 (9 < 12), 333 (9 < 14), 344 (11 < 14)); C_1 = 13 and C_0 = 14 forbid nothing. Case (III): 13 > 10, 10 >= 7, 12 >= 8, C' = C + 1. Primitive: 144 is allowed.
   - U_n, n >= 4: (4, 1, 4, 14, 13) is the class of all metric spaces with distances at most 4, and S = {K_n}. Theorem 3.3: case (III) with K_1 ≠ delta and C ≠ 2 delta + 2, so S may be non-empty; K_n is a (1, delta)-space with at least 4 points and it contains only the allowed triangle 111.
   **Verified.**
7. **[JLNW]** (`dl/jlnw/jlnw.txt`, Section 2). Item 2 (lines 216-242): T^ω* (generic tournament with a generic linear order), Ramsey by Abramson–Harrington and Nešetřil–Rödl. Item 8 (lines 253-256): finite partial orders totally ordered by a linear extension, "see [PTW84], based on unpublished results of Nešetřil-Rödl". **Verified as secondary sources.**
8. **[HN19]** (new; Section 0.2, I1). **Verified** (statement and the argument of Section 4.2.1; not the general theorems it uses).
9. **[BKL]**, Corollary 9.5 (line 1363), "The total order symmetry admits least supports", with Definition 4.11 and Fact 9.2. **Verified** (used as a second source for row 1).

Lemma 2.3 (rows 1' and 5) uses both directions of [KPT], Theorem 4.8; both structures of each pair are homogeneous, have a linear order among their relations, and have the same automorphism group with the same topology. For row 5 the second structure is (A; E', <) of the note, `rmk:ordered-tournament`, which is homogeneous and isomorphic to the random ordered graph. Correct.

---

## 2. (H1) and (LS) for each structure

### 2.0 The general lemmas that the structure claims use

I checked the following steps, since every structure claim rests on them.
- Lemma 1.7 (1): with y ~ z, y ≠ z, and D = X ∪ {z, y}, the automorphism π of the definition lies in G_X and gives π(z) ~ π(y) = y ~ z; then ρ in G_X with ρ(z, π(z)) = (z, z') gives z ~ z'. Lemma 1.7 (3), (iii) implies (i), uses only (1). Correct.
- Lemma 1.3 (2): the relation π(c) ~ π'(c) if π^(-1)π' in H ∩ G_E is well defined since G_(E ∪ {c}) ≤ G_C ≤ H; the element θ of G_(E ∪ {d}) that moves c exists by (H1). Correct.
- Lemma 2.1 and Lemma 2.6 (1): in (c4) of Lemma 2.6 (1), the 3-point sets {c, z, p} satisfy (i), (ii), (iii) of Definition 2.5 with x = c, u' = z, v' = p. Correct.
- Lemma 2.8: in the transitivity check, the case "middle point x" contradicts asymmetry by (ii); the cases "middle point u'" give R(x, v') or R(v', x) by (ii). Correct.
- Proposition 2.10: the four kinds of triangles that contain w are checked in the proof; the triangle {w, s, y'} uses c in I(σ) ⊆ I(ρ). Correct (with nit N4 of the report, already corrected).

### 2.1 Row 1 (Ord) and row 1'

Theorem 2.4 with L empty: every two distinct points are unrelated, so every two distinct points of one orbit of G_X form a twin pair over X. Lemma 2.8 with 𝒪 = {<}: the age is given by irreflexivity, totality (pairs) and transitivity. (H1): the note, `eg:no-algebraicity`. Row 1': (H1) and (LS) are properties of the permutation group G (the definitions of `defn:no-algebraicity` and `defn:least-supports` speak only about Aut(A)); so Lemma 2.2 is correct, even without Lemma 1.2. **Correct.**

### 2.2 Row 2 (permutation)

A finite structure with two binary relations embeds if and only if both are linear orders; this is (a) on pairs (irreflexivity, totality, antisymmetry) and (b) transitivity, so Lemma 2.8 applies with 𝒪 = {<, <_2}. The note, `lem:permutation-facts` (4), proves the same twin pairs directly; I read that proof. **Correct.**

### 2.3 Rows 3a and 3b (random ordered graph, K_n-free ordered graph)

Free amalgamation: the free amalgam of two graphs is a graph; a clique of a free amalgam lies in one part, since two points of different new parts are not adjacent. So Theorem 2.4 applies, for every n >= 3. For the random ordered graph, Lemma 2.8 also applies (symmetry of E is a condition on pairs). For n = 3, Proposition 2.10: 𝒯 is every multiset except {E, E, E}; N is a twin colour ({N, E, E}, {N, N, N} allowed), E is not ({E, E, E} forbidden); I(E) = {N} (since {E, E, E} is forbidden and {N, N, E} is allowed), I(N) = {E, N}; (r2) holds for σ = E with τ = ρ = N. For n >= 4 the age is not determined by triples (K_4 has all its triangles allowed), so Theorem 2.12 does not apply, as the report says. **Correct.**

### 2.4 Row 4 (HEX; Theorem 2.4 applied)

I checked Theorem 2.4 step by step in the setting of HEX, Section 1.1 (any arity, tuples with repeated entries).
- Step 1, (c1): an image ψ(t) inside D contains no p, so t lies in D_0 and ψ(t) = t. (c2): the tuples of B inside D_0 ∪ {p} are exactly the images ψ(t); the order is preserved, since p is next to z. (c3): φψ restricted to X ∪ {z} is the isomorphism from A|_(X ∪ {z}) to A|_(X ∪ {z'}); the image under φ of the set of tuples of B inside X ∪ {z, p} is the set of tuples of A inside X ∪ {z} together with those inside X ∪ {z'}, and this is the set of tuples of A inside X ∪ {z, z'}, because z and z' are unrelated. Since φ is a bijection, it is an isomorphism. (c4): A|_D and ψ(A|_D) agree on D_0, so their free amalgam is in K.
- Step 2: the L-reduct of B' is the free amalgam of A|_(X ∪ F) and a copy of A|_(X ∪ {y}) over X; p, directly above max F, has the cut of y over X. The image of p is in O by homogeneity and is unrelated to F.
- Step 3: (H1) follows, since a finite orbit O would contain a point outside O. The chain y, p, y' has two twin pairs.
For the random 𝒜-free ordered hypergraphs, an irreducible substructure of a free amalgam lies in one part, so Forb(𝒜) has free amalgamation; 𝒜 may be infinite, which Theorem 2.4 allows. Global check: the classes of equivalence relations, of convexly ordered equivalence relations, and the separation relation of A_4 do not have free amalgamation, and structures with algebraicity cannot have it. So Theorem 2.4 does not prove (LS) for a known counterexample. **Correct.**

### 2.5 Row 5 (generic ordered tournament)

Lemma 2.2 with row 3a; Lemma 2.8 with 𝒪 = {<} (antisymmetry and totality of E are conditions on pairs; E need not be transitive). **Correct.**

### 2.6 Row 6 (poset with a linear extension)

The age: ⊏ irreflexive and transitive, < linear, ⊏ ⊆ < (a condition on pairs); this is the note, proof of `lem:poset-facts` (2). Lemma 2.8 with 𝒪 = {⊏, <}. (H1): `lem:poset-extension`. **Correct.** Ramsey: see I1.

### 2.7 Rows 7a and 7b (U, U_n, M_delta)

- *U_n, (LS).* Let x ≠ y lie in one orbit of G_X. The function f with f(s) = d(x, s) on X and f(x) = f(y) = 2 is a clique-free Katětov function (the note, proof of `lem:metric-degree-one`: (2, d(x,s), d(x,s)) and (2, 2, d(x,y)) are metric; a clique of n - 1 points at distance 1 from x would give an n-clique with x). The cut {p : p <= x} puts z directly above x, so z is in the orbit of x. By `lem:metric-twins` (1), whose proof I read (the cut c is a cut of D; f is clique-free), (x, z) and (y, z) are twin pairs over X. **Correct.**
- *U, U_3, Proposition 2.10.* For U_3: twin colours {2} ((2,1,1), (2,2,2), (2,3,3), (2,4,4) allowed; (1,1,1) forbidden; (3,1,1), (4,1,1) not metric); I(1) = I(3) = I(4) = {2, 3, 4}, I(2) = {1, 2, 3, 4}; each of 1, 3, 4 is reducible with τ = ρ = 2 (triangles 122, 223, 224). **Correct.**
- *M_delta, (H1).* In the amalgam d(x,y) = min(delta, min_b (d(x,b) + d(b,y))), the four cases of `lem:metric-facts` (1) hold with 4 replaced by delta: in each case where the cap is reached, the inequality holds because every distance is at most delta. For delta = 1 all distances are 1. **Correct.**
- *M_delta, (LS).* Twin colours e: (e, c, c) metric for all c iff e <= 2 (e = 1 if delta = 1). For 3 <= σ <= delta, (σ, 2, σ - 2) is metric and I(σ) = {c : σ <= 2c} ⊆ I(σ - 2). So σ is in ℛ_(ceil(σ/2) - 1), and the chain has at most ceil(σ/2) twin pairs. My program finds that ceil(delta/2) is attained (Section 4.1). **Correct.**

### 2.8 Rows 8a, 8b, 8c

- *PL, PG, 2P, GL, L3.* The ages (as in [05], Section 3.2) are given by conditions on pairs (totality of the linear orders, symmetry of E, P ⊆ <, P_1 ⊆ <, P_2 ⊆ L) and transitivity of P, P_1, P_2, <, L and the other linear orders. Lemma 2.8 applies. (H1): Lemma 2.14 with the (SA) classes LO, P⃗, G, G⃗ = G ∧ LO. **Correct.**
- *PK (Section 3.9).* The twin types are the types without an edge (with an edge u'v' and x adjacent to u' and v', Y is a triangle). For adjacent y, y', the point p of B: I checked every chain of ⊏ through p: a ⊏ p ⊏ b, p ⊏ a ⊏ b and a ⊏ b ⊏ p (a, b in X) reduce to chains through y; p ⊏ a ⊏ y, y ⊏ a ⊏ p, p ⊏ a ⊏ y' and y' ⊏ a ⊏ p give a ⊏ y and y ⊏ a, a contradiction; p is incomparable with y and y'. The order < extends ⊏, since p ⊏ a gives y < a and no point lies between y and p. The neighbours of p are the neighbours of y in X; they are pairwise not adjacent, so there is no triangle. Global check: with "triangle-free graph" replaced by "equivalence relation", the same p violates transitivity, so the argument does not prove (LS) for a structure with a definable equivalence relation. **Correct.**
- *M_3^c, (H1).* For a pair (d(x,b), d(y,b)) = (p, q), the allowed values c of d(x, y) are: (1,1): {1,2}; (1,2): {1,2,3}; (1,3): {2,3}; (2,2): {1,2,3}; (2,3): {1,2}; (3,3): {1}. So c = 2 works unless some b gives (3,3), and c = 1 works unless some b' gives (1,3) or (3,1). Both cannot occur: then d(b, b') is 2 or 3 (triangle x, b, b' with sides 3, 1), and the triangle y, b, b' has sides 3, 3, d(b,b'), which is forbidden. So one-point strong amalgamation holds, hence strong amalgamation (add the new points one at a time), and the orders amalgamate. This is the rule of [05], Section 3.3. **Correct** (nit N1).
- *M_3^c, (LS).* Twin colours {1}; I(1) = {1,2,3}, I(2) = {1,2}, I(3) = {2}; 2 is reducible with τ = ρ = 1 (211), 3 with τ = 1, ρ = 2 (312). Orb({1}) = {1, 2}, Orb({2}) = {1, 2, 3}, Orb({3}) = {1}: recomputed by hand and by both programs. **Correct.**

### 2.9 Row 9 (Cherlin classes)

Ramsey: [ABH], Theorem 4.19, for admissible primitive parameters and free orderings. My enumeration (written independently from [ABH], Definition 3.1, Theorem 3.2 (II), (III), Definition 4.1) gives 8005 parameter sets with 3 <= delta <= 14 and 1992 distinct classes, as the report (1992 + 6013 duplicates = 8005). (H1): gap G1, repaired in Section 4.2. (LS): the exact test passes for all 1992 classes (reproduced, 6.8 s). With (H1), Corollary 2.13 gives (LS). **Correct after repair.**

---

## 3. Section 4 (Proposition 4.1)

- *A_1.* L can be rotated so that z is least, without changing C_L. In L', z and p are cyclic neighbours in both cases (p directly above z; or z least and p greatest), so C(a, b, z) iff C(a, b, p) for a, b in D \ {z}; cyclic invariance and totality of circular orders give the other triples. The value of C(x, z, z') does not depend on x in X: if z and z' lie in one arc of the chord {x, x'}, they appear in the same order from x and from x' (I checked both arcs). With p directly above z, the order z, p, x gives C(x, z, p); with p greatest, the order z, x, p gives not C(x, z, p). So φ preserves C on {x, z, p}, and on {x, x', p} by (c2). The order is preserved since p is next to z in <. **Correct.**
- *A_2.* The age is K_2 of [R], Section 6 (tournaments with a presentation (L, c), any linear order <). With c(p) = c(z) and p next to z in L, the pairs (a, p) and (a, z) have the same type for a in D \ {z}, and (z, p) is in E iff z L p iff (z, z') is in E. By `lem:binary`, (c1) to (c4) hold. **Correct.**
- *A_3.* R(x, z, z') = R(x', z, z') follows from the 4-set {x, x', z, z'}. In a 4-set {a, b, z, p}, R(a,b,z) = R(a,b,p) and R(a,z,p) = R(b,z,p), so the number of triples is even. **Correct.**
- Consequence 2 follows from `thm:criterion` with d_0 = 2 and `cor:degree-one` ((LS_1) gives (b) for m = 1, so the failure is at m = 2). Consequence 1: Chapter 4 uses extreme amenability (from the Ramsey hypothesis via `thm:kpt`) in `lem:twin-rule-exists` and `lem:fixed-classes`, as stated. **Correct.**

---

## 4. Computations

### 4.1 An independent test of (H1), twin types and chains

Program `examples/check09_chains.rs`. It encodes the ages again (my own predicates for linear orders, strict partial orders, graphs, tournaments, inclusions, triangle-freeness, metric triangles). For every set P of types it computes S(P) = {t : the structure u, v, x with τ(u,v) = t, τ(u,x) = τ(v,x) = q is in the age for every q in P}, and:
- *chains:* for every t in S(P) it searches a structure w_0, ..., w_k with all types in S(P), consecutive types twin types, τ(w_0, w_k) = t, and all triangles allowed. Such a structure embeds over X with w_0, w_k at any two points of the orbit with type t (the age is determined by triples). By Lemma 2.6 (1) and Lemma 1.7 (3) this proves primitivity of G_X on every orbit. It does not use Theorem 2.12 (2), (3), Lemma 2.8 or Proposition 2.10.
- *(H1):* an orbit with profile P is infinite if and only if S(P) contains a type t such that three points with all pairs of type t form a structure of the age (Ramsey's theorem in one direction; the extension property in the other).

Run (`./target/release/examples/check09_chains 6`, 16.5 s): for ord, permutation, ordered graph, ordered K_3-free graph, ordered tournament, poset with linear extension, PL, PG, 2P, GL, L3, PK, U, U_3, M_3^c and M_1, ..., M_10: (H1) holds (0 failures), chains exist for every set P, the twin types are those of the report, and the largest minimal chain length is 1 (rows 1, 2, 3a, 5, 6, 8a, M_1, M_2), 2 (K_3-free, PK, U, U_3, M_3, M_4), 3 (M_3^c, M_5, M_6), 4 (M_7, M_8), 5 (M_9, M_10). Negative controls: (Q, E, <) with dense classes and the convexly ordered equivalence relation have no chain of length at most 6 for the type "u < v, not E" at P = ∅ (here E is a block); the antipodal class A^3_(1,2,8,7) fails the (H1) test (P = {3} gives S(P) = ∅).

### 4.2 (H1) for the Cherlin classes (repair of G1)

Program `examples/check09_cherlin_h1.rs`. Let Γ be the Fraïssé limit of A^delta_(K_1,K_2,C_0,C_1) (it exists by Cherlin's theorem). For a set C of distances of y to X, the orbit of y under Aut(Γ/X) is infinite if and only if some t with {t, c, c} allowed for all c in C has {t, t, t} allowed (the argument of 4.1). The program tests this for every set C ⊆ {1, ..., delta} (realisable or not) and searches a realisation only when the test fails. Run (`check09_cherlin_h1 14`, 1.5 s): `parameter sets: 8005  distinct classes: 1992  no algebraicity: 1992  (sets C that needed the realisability search: 0)`. Negative control (`check09_cherlin_h1 14 antipodal`): all 48 admissible classes with C_1 = 2 delta + 1 show algebraicity (C = {delta}). By the note, Theorem 1.28, the class has strong amalgamation; by Lemma 2.14, so has the class of its free orderings, and A has (H1).

### 4.3 The exact test of Section 7 for two structures

I ran `ls_binary` (rebuilt in this run). For the two structures of my choice:
- *M_3^c:* family {all types, {1,2}, {1}} (3 members), all primitive; twin types 1+, 1-. By hand: Orb({1}) = {1,2}, Orb({2}) = all, Orb({3}) = {1}. In the full set, the closure of 1 contains 2 (triangle 112) and then 3 (triangle 123); the closure of 2 contains 1 and 3 (triangles 221, 223); the closure of 3 contains 1 (triangle 331, the only allowed triangle 33t) and then everything. In {1, 2}, the closures of 1 and of 2 are {1, 2} (triangles 112, 221). So every member is primitive. My chain program: chains of lengths 3, 2, 1 in the three sets. Agreement.
- *PK:* family {all types, types without an edge} (2 members), all primitive; twin types = the 4 types without an edge; Orb(P) for an edge type q is the set of types without an edge. My chain program: chains of length 2 in the full set (the point p of Section 3.9), 1 in the other. Agreement.
I also reproduced Runs 1, 2 and 3 of the report (all 16 structures pass, the 3 controls fail; M_delta passes for delta <= 16 with ceil(delta/2) members; 1992 Cherlin classes pass).

---

## 5. Global checks

- *(Q, E, <) with dense classes.* Lemma 2.8 does not apply (E is symmetric, so it cannot be in 𝒪, and its transitivity is not a condition on pairs); Theorem 2.4 does not apply (no free amalgamation); Proposition 2.10 does not apply (colours E, N: E is the only twin colour, and N is not reducible, since {N, E, E} is forbidden); Proposition 2.11 does not apply, since (Q, E) does not have (LS). Both programs fail on it.
- *Convexly ordered equivalence relation.* Its age is not "all orderings", and convexity is a 3-point condition that is not of the form of Lemma 2.8. Both programs fail on it.
- *A_4.* Not binary, not free; none of the row arguments applies. Over X = {x, x'}, "same side of the chord" is a block, as [G], Proposition 5.4 (e) says; in A_1 the two sides are different orbits, so Proposition 4.1 is consistent with this.
- *Algebraicity.* Every row argument assumes (H1) separately (Proposition 2.10, Lemma 2.8, Corollary 2.13 state it), and (H1) is proved for every row. The antipodal controls of 4.1 and 4.2 show that the tests detect algebraicity.

---

## 6. What I did not check

- The proofs of the cited Ramsey theorems; Theorems 2.11 and 3.21 of [HN19].
- Theorem 2.12 (2), (3) and Corollary 2.13 in detail (referee LS1); I used Step 1 of Theorem 2.12 only, and my chain test does not depend on the rest.
- Cherlin's admissibility theorem ([ABH], Theorem 3.2), which row 9 needs for the existence of the structures.
- Section 5 of the report (proposed LaTeX replacements), except where it repeats the table.
