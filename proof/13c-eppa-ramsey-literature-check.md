# Referee report on proof/13c-eppa-ramsey-literature.md

Status of this file: run 1, complete.

Checked file: [A] = `proof/13c-eppa-ramsey-literature.md` (446 lines, "run 1, complete draft"). Downloads: `dl/` means `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/dl/`. Labels of sources ([KPT], [EHKN], [HK26], ...) are those of [A].

**Result in one paragraph.** The main conclusion of [A] is correct: Q2 has a negative answer. Every counterexample of Theorem 2.9 is correct, and every EPPA result that [A] cites is at the cited place. I found no false theorem. I found one wrong detail in a proof (Lemma 5.2), one false general statement on the ordering property (Facts 3.1 (4) and the Warning after Definition 1.9: excluding unary relations is not enough), and four small gaps (Lemma 1.11 versus the literal (O1), the joint embedding property in Section 2.4, the bridge between two definitions of "locally finite subclass" in Theorem 4.5, and the least element of S for ultrametric spaces). Section 3 gives the exact new texts.

---

## 0. Verdicts

| claim | verdict | reason |
|---|---|---|
| C1 | correct | Each non-Ramsey proof checked (Props 2.1, 2.5, Cor. 2.8). EPPA citations checked: [EHKN] Thm 1.1 (`ehkn.txt` l. 37); [HJKS] Thms 1.1, 1.2 (`hjks.txt`, page 2, n ∈ {2, ..., ω}); [ABWH+] Thm 1.2 (2b) ("If G is not antipodal then it has coherent EPPA", `abwh.txt` l. 181–193), Thm 6.13 (l. 2135, δ ≥ 3, C_0 > 2δ+3). EPPA of E_n by Prop. 2.2 (checked). [A] honestly says that SAP of the bipartite classes is not checked; Prop. 2.1 does not need it. |
| C2 | correct | Prop. 2.5 checked. The three cited reports are no longer unchecked: [13b] C3 and C7 are "correct" in `proof/13b-eppa-counterexamples-check.md` (lines 15, 19), and [LS] Prop. 4.1 for A_3 is "Correct" in `proof/09-check-2.md` (line 132). The status words in [A] can be updated (Repair 9). |
| C3 | correct | Prop. 2.1 checked step by step: ε is quantifier-free, so it is preserved by embeddings; {v', w'} is a copy of P because u ↦ v, v ↦ w preserves the order; exactly one of [u'] ⊲ [v'], [v'] ⊲ [u'] holds. Same as [KPT] Thm 6.4 (`kpt.txt` l. 1302–1316, checked). |
| C4 | correct | Prop. 2.2 checked (the class map is an injective partial map because p preserves E in both directions; finite classes of equal size s give the bijections g_X). COMPUTED part rerun with the same output; independent check (F) in Section 4. |
| C5 | correct | Cor. 2.3 checked: SAP construction (number of classes = max of the two numbers); Prop. 2.1 applies. [KPT] Thm 6.4 checked. |
| C6 | correct | Prop. 2.5 checked: a 4-point two-graph with exactly 2 triples is represented neither by K_4 (4 triples) nor by the empty graph (0 triples). [EHKN] Cor. 7.2 at `ehkn.txt` l. 546, proof via Prop. 7.1 (vertex-Ramsey graph), as [A] says. COMPUTED part rerun. |
| C7 | correct | Lemma 2.4 (parity on {c_0, x, y, z}), Lemma 2.6 (1)–(3) checked; switching is an involution, so G_2|A becomes G_1|A. COMPUTED part rerun; independent brute-force check of one-point SAP for |A| ≤ 3 (check (B)). |
| C8 | correct | [EHKN] Thm 1.1 (l. 37); [BHK] Thm 1.1, table "T yes yes" (`rrg.txt` page 2), arXiv metadata 2026-10-29. Only the statement of [BHK] is checked, as [A] says. |
| C9 | correct | [KPT] Prop. 5.3 ((i) AP of K_0 ∗ LO ⇔ (ii) SAP of K_0 ∗ LO ⇔ (iii) SAP of K_0) and Prop. 5.2 (reasonable ⇔ reduct is the Fraïssé limit), `kpt.txt` l. 1139–1190. |
| C10 | correct after repair | The examples are correct ([EHKN] Thm 1.3 l. 128; [ABWH+] l. 460–465; [EHN] Thms 1.3, 1.7 at `ehn.txt` l. 179, 290; [HK26] l. 2905 and Question 8.5; [HKN-E] l. 302). But the general sentence "K^< is not a Ramsey class" uses the joint embedding property of K^<, which [A] does not check. It holds in both examples (Repair 5). |
| C11 | correct after repair | Lemma 1.11 and its proof are correct ([KR] Prop. 6.4 at `kr.txt` l. 1577 checked; the averaging and continuity steps are correct). But (O1) as literally stated is false: it needs two points a < b with the same 1-type. Counterexample: the age of ({0, 1}; <, P) with P = {0} has a two-point chain and EPPA, since all partial automorphisms of its members are partial identities (Repair 4). For the structures of the note, (O1) holds (Cor. 1.13 (1)). |
| C12 | correct | Lemma 1.12 checked (g of finite order k gives a ≺ g^k(a) = a). Cor. 1.13 (1)–(5) checked; for the separation relation I used the definition of [G], Prop. 5.4, and checked by computer that φ(c, ·, ·) is a strict linear order on ψ(c, ·) and that (u, v, w, a) ↦ (u, v, w, b) preserves Sep (check (C)); S(2), S(3) out-neighbourhoods are transitive (check (D)). [PS] Cor. 6.1 at `ps.txt` l. 1889. |
| C13 | correct after repair | Coherent EPPA ([SS] Thm 1.7 (ii) allows infinite families F; Cor. 4.6 at `ss.txt` l. 1068), SAP and Ramsey free orderings ([EHN] Thm 1.2, l. 156) are correct. The ordering-property clause is wrong as stated: "no unary relations" is not sufficient. The free amalgamation class of all finite structures with one binary relation R, where R(x, x) may hold, has no ordering property (order the points with R(x, x) first; check (E)). The correct condition is [EHN] Prop. 3.1 (l. 662): all one-point structures in K are isomorphic (Repair 2). |
| C14 | correct after repair | Citations checked: [HKN-I] Thm 1.1 (l. 21), [HK26] Thm 6.7 (l. 1014), [KPT] Thm 6.16, [ABWH+] Thms 1.1 (2a), 1.2 (2b), lines 766–768 on SAP, [AKL] §10 (iv), [HK26] Thms 7.10, 7.11. Two small defects: for ultrametric spaces "the least λ ∈ S" need not exist; and the cited abstract of [Kon-BC] does not say that it is "the first source" (Repair 6). |
| C15 | correct after repair | The assembly is correct, but one step is not justified: [HK26] Lemma 6.23 needs a *strong locally finite subclass* in the sense of [HK26] Def. 6.14, while the hypothesis uses [HKN-E] Def. 11.2; the two definitions differ in condition 1 ([HK26] Remark 6.16 says so). The bridge is easy (Repair 3). The failure for E_ω is shown in [HN] only for one class R; a complete argument is the contraposition of Theorem 4.5 with Cor. 2.3 (Repair 3). [HKN-E] Thm 1.6 (l. 224), [HK26] Thm 6.15 (l. 1152), Lemma 6.23 (l. 1332), proof of Thm 7.11 (l. 2244–2248), [HN] Thm 2.11 and Example 2.10 (l. 565–612) checked. |
| C16 | correct | Prop. 4.1 checked (LO(O/E) is compact and the action is continuous; X_c is closed, invariant and non-empty by the point-cone formula, which I verified in both cases a_0 ∈ X, a_0 ∉ X). Prop. 4.2 checked (g[a] = [σ h a] = σ[b] = [b]). The least-support statement after Cor. 4.4 checked against `defn:least-supports` of the note. |
| C17 | correct | Agrees with [R] Thm 2.5 and Thm 7.3 (`proof/04-refutation-nonfree.md`) and [G] Lemma 5.1, Cor. 5.2 (a), (d). For A_3: invariant b on pairs is constant, δb = 3b = b is constant, [R] is not. |
| C18 | correct | Prop. 4.6 checked: [KPT] Thm 7.5 (i) is exactly the needed statement (`kpt.txt` l. 1833–1840); the uniform measure is Sym(A)-invariant. Non-amenability: [PS] Thm 5.1 (S(2), S(3)), Thm 5.3 (P(3)), Cor. 2.1 (I_n[S(2)]), §3.1 item 4 (P, Kechris–Sokić); [Z] Thm 1.1 (S(3)); all checked. |
| C19 | correct | [JT] Thm 1.2 (transitive, ℵ_0-categorical, no algebraicity, WEI ⇒ fixed point or uniquely ergodic) and Cor. 1.4 (Hrushovski ⇒ ordering property), `jt.txt` l. 135–200; minimality then follows from [KPT] Thm 7.4; [AKL] Prop. 8.1 (l. 851) checked. |
| C20 | correct | [AKL] §10 (ii) (E_ω uniquely ergodic) checked; [PS] table on page 4 checked on the rendered PDF page: "Generic multipartite D_n: amenable ✓ §4.2, uniquely ergodic ✓ §8.2"; [HJKS] Thm 1.1. |
| C21 | correct after repair | The example (one unary predicate) is correct, and K^< is Ramsey (also [KPT], text after Thm 6.9: Aut(Q, <, A_1, ..., A_k) with dense co-dense A_i is extremely amenable). But the stated fix "needs a language without unary relations" is not enough (loops, see C13). The correct hypothesis is [EHN] Prop. 3.1 (Repair 2). |
| C22 | correct | Lemma 5.3 checked in both directions. The same equivalence also follows from [PS] Prop. 6.2 (`ps.txt` l. 1893: K[L] is a Hrushovski class iff K and L are), with K = age of I_n and L = finite tournaments. |
| C23 | correct after repair | Lemma 5.1 checked (also by the rerun). A_4 checked. Lemma 5.2: the conclusion is correct, but the example triple is wrong: on {1, 2, 4} the cyclic order (1, 3, 2, 4) agrees with the cyclic order of < (check (A)). The triple {1, 2, 3} separates it from <, and {1, 2, 4} from the reverse (Repair 1). |
| C24 | correct | Every row checked against `tab:list` of the note (rows 1–34, same numbering) and against the sources. The partition of the rows into EPPA / no EPPA / OPEN is complete (18 + 12 + 3 rows, row 11 split). Two small citation remarks (Repair 7): row 26 does not use "F empty"; row 34 has a published proof in [HN] Thm 4.12 (`hn-ramsey.txt` l. 2802). The OPEN status of row 6 is honest (Prop. 2.1 indeed does not apply). |
| C25 | correct | [HK26] Conj. 8.1 (l. 2724) says "Conjecture 1.7 from [HKN19]", and [HKN19] (l. 4450) is the paper on partial isometries, which has no conjecture; [HKN-E] Conj. 1.7 is at `hkn-eppa.txt` l. 295. |
| C26 | correct | `ehkn.txt` title page, and the arXiv metadata `dl/13b-check/ehkn-abs.html` (citation_author: Evans, Hubička, Konečný, Nešetřil). |

**Repairs:** 1 (C23), 2 (C13, C21), 3 (C15), 4 (C11), 5 (C10), 6 (C14), 7 (C24, optional), 8 (short answer, nit), 9 (C2 status words, optional). Exact texts in Section 3.

---

## 1. What I did

1. I read all of [A] and every proof in it.
2. I checked every CITED statement that [A] uses in the downloaded texts: [KPT] (Thms 4.7, 4.8, 6.2–6.5, 6.9, 6.11, 6.12, 6.16, Props 5.2, 5.3, 7.1, Def. 7.3, Thms 7.4, 7.5, §8), [KR] Prop. 6.4, [SS] Thm 1.7, Lemma 4.5, Cor. 4.6, Prop. 5.1, [EHN] Thms 1.1–1.7, §1.2, Prop. 3.1, [EHKN] Thms 1.1, 1.3, §7, Cor. 7.2, Rmks 8.1, 8.2, item (3) of the introduction, [BHK] Thm 1.1, [HJKS] Thms 1.1, 1.2, [ABWH+] Thms 1.1, 1.2, 6.12, 6.13 and the quoted lines, [HKN-E] Thm 1.6, Def. 11.2, Conj. 1.7, [HKN-I] Thm 1.1, [HN] Def. 2.8, Example 2.10, Thms 2.11, 4.12, [HK26] Obs. 3.6, 7.1, Example 5.2, Thms 6.5, 6.7, 6.15, Def. 6.14, Remark 6.16, Lemma 6.23, Obs. 6.25, Example 6.28, Thms 7.6, 7.10, 7.11, Conj. 8.1, Questions 8.5, 8.9, 8.11, [AKL] §1.2, Props 8.1, 9.3, §10, [PS] Cor. 2.1, §3.1, Thms 5.1–5.3, Cor. 6.1, Prop. 6.2 and the table on page 4 (rendered with `pdftoppm`), [Z] Thm 1.1, [JT] Thm 1.2, Cors 1.3, 1.4, [JLNW] §2, [BF] Thm 1.2, [Kon-BC] and [Kon-MS] abstracts. All are at the cited places and say what [A] says, except the points listed in Section 0.
3. I checked the row numbering of Section 5.2 against `tab:list` of `experiment.tex` (lines 521–707) and the definitions of `defn:binary-relations`, `conv:linear-order`, `defn:least-supports`, `eg:least-supports`.
4. I reran the COMPUTED part and wrote an independent program (Section 4).

---

## 2. Notes on single claims

**Prop. 2.1 and its uses.** In each application I checked that ε is an equivalence relation on every member of the class and that (u, v) ≅ (v, w) as ordered structures: E_n (ε = E), n-partite and semigeneric tournaments (ε = non-adjacent or equal; B has one point in the second part, so the parity condition of row 13 is empty), bipartite metric spaces (ε = even distance; triangles have even perimeter), antichains of copies of Q (row 5), I_n[T] (row 11). In row 6, (u, v) ≅ (v, w) with u ε w forces u <_P v <_P w, which contradicts u ε w; so Prop. 2.1 indeed does not apply.

**Prop. 4.2.** The order ≺ on D exists because the entries of (a, b) and of (h a, h b) are disjoint; f exists by the extension property of A^<; (a, b) and (a', b') = f(h a, h b) have the same type in A (σh ∈ Aut(A)) and the same order type (f preserves ≺, which copies < from (a, b)); so some g ∈ Aut(A^<) maps one to the other, and g swaps [a] and [b].

**Prop. 4.6.** Correct. An independent argument: the map g< ↦ g x_0 on the orbit G·< is uniformly continuous, because two orders that agree on a finite set F are g< and g'h< with h ∈ Aut(A^<) and g'h g^(-1) in the pointwise stabiliser of F (homogeneity of A^<). This is the content of [KPT] Thm 7.5 (i).

**Theorem 4.5 (C15), the bridge.** [HKN-E] Def. 11.2, condition (1): every irreducible substructure of C embeds in A. [HK26] Def. 6.14, condition 1: every irreducible substructure of C is contained in a copy of B in C. The second (for B) implies the first (for A = B). Conditions (2), (3) are the same, with the same n. An automorphism-preserving completion is strong ([HKN-E], text after Def. 11.2: "automorphism-preserving (hence, in particular, strong)"). So a locally finite automorphism-preserving subclass in the sense of [HKN-E] is a strong locally finite subclass in the sense of [HK26], and Lemma 6.23 applies. [HK26] itself uses this step without comment in the proof of Thm 7.11.

**Ordering property and loops (C13, C21).** [EHN] treats relations as arbitrary sets of tuples (`ehn.txt` l. 300–315), so R(x, x) is allowed. [EHN] Prop. 3.1: "K→ has the ordering property if and only if all closures Cl_A(u) of vertices are mutually isomorphic single element structures." In a relational language Cl_A(u) = {u}, so the condition is that all one-point structures in K are isomorphic. This fails both for unary relations and for loops of binary relations.

**Lemma 5.2 (C23).** Cyclic sequence (1, 3, 2, 4); restricted to {1, 2, 4} it gives (1, 2, 4), which is also the restriction of (1, 2, 3, 4). Restricted to {1, 2, 3} it gives (1, 3, 2), which is also the restriction of the reverse (4, 3, 2, 1). So each of the two triples separates (1, 3, 2, 4) from only one of the two orders.

**Section 2.4 (C10).** Without the joint embedding property of K^<, "Ramsey + JEP ⇒ AP" does not apply. In both examples, Aut(A) has no finite orbit on points, so by P. M. Neumann's lemma (a permutation group with no finite orbits moves any finite set off any other finite set; standard, not in the downloads) two finite substructures can be embedded in A with disjoint images, and then any two orders on them extend to an order of the union. So K^< has JEP there.

**Short answer of [A].** It says "the bipartite metrically homogeneous graphs have EPPA". The tree-like graphs T_(m,2) are bipartite and have no EPPA ([ABWH+] Thm 1.2 (1)). Theorem 2.9 has the correct qualifiers (Repair 8).

**Things I could not refute and that [A] marks as not checked.** SAP of the bipartite non-antipodal classes. (Remark: for δ = 3 with no forbidden even triangles, the class is the age of the generic bipartite graph, which has SAP; in general [ABWH+] l. 766–768 suggests SAP, but I did not prove it.) The proof in [BHK].

---

## 3. Repairs (exact texts)

**Repair 1 (C23, Lemma 5.2, last sentences of the proof).**
Old: "Both differ from (1, 3, 2, 4) (for example on the triple {1, 2, 4}). ∎"
New: "Both differ from (1, 3, 2, 4): the cyclic order of < differs from it on the triple {1, 2, 3}, and the cyclic order of the reverse of < differs from it on the triple {1, 2, 4}. ∎"

**Repair 2 (C13, C21).**
(a) Facts 3.1, item 4. Old: "4. If L has no unary relations, then K^< has the ordering property. CITED: [EHN], Section 1.2 ("It is well known that for every free amalgamation class K of relational structures the class K→ has ordering property"; for unary relations this fails, see the Warning after Definition 1.9); [KPT], Section 8, for graphs and hypergraphs."
New: "4. K^< has the ordering property if and only if all one-point structures in K are isomorphic. CITED: [EHN], Proposition 3.1 (in a relational language the closure of a vertex is the vertex). This holds if L has no unary relations and every relation holds only for tuples of distinct elements, for example for graphs and hypergraphs ([KPT], Section 8). The sentence of [EHN], Section 1.2 ("It is well known that for every free amalgamation class K of relational structures the class K→ has ordering property"), needs this hypothesis: it fails for one unary predicate (Warning after Definition 1.9), and also for one binary relation R when R(x, x) may hold (order the points with R(x, x) first)."
(b) Warning after Definition 1.9. Old: "this example shows that the statement needs a language without unary relations."
New: "this example shows that the statement needs a hypothesis. The correct hypothesis is that all one-point structures in K are isomorphic ([EHN], Proposition 3.1). Excluding unary relations is not enough: in the class of all finite structures with one binary relation R, where R(x, x) may hold, the orderings that put the points with R(x, x) first omit the ordering q ≺ p of A_0 = {p, q} with R(p, p), not R(q, q), and no other relation. The Ramsey property of K^< for one unary predicate is also in [KPT], text after Theorem 6.9."
(c) Section 0, row C13. Old: "(with the ordering property when there are no unary relations)". New: "(with the ordering property exactly when all one-point structures in K are isomorphic, [EHN] Prop. 3.1)".
(d) Section 0, row C21. Old: "So the sentence of [EHN], Section 1.2, on the ordering property of free orderings of free amalgamation classes needs a language without unary relations." New: "So the sentence of [EHN], Section 1.2, on the ordering property of free orderings of free amalgamation classes needs the hypothesis of [EHN], Proposition 3.1 (all one-point structures isomorphic); excluding unary relations is not enough (loops)."

**Repair 3 (C15, Theorem 4.5 and the text after it).**
(a) In item 2 of Theorem 4.5. Old: "K^< is a locally finite subclass of E^< by [HK26], Lemma 6.23, because automorphism-preserving completions are strong;"
New: "K^< is a strong locally finite subclass of E^< by [HK26], Lemma 6.23. Lemma 6.23 needs K to be a strong locally finite subclass of E in the sense of [HK26], Definition 6.14, which differs from [HKN-E], Definition 11.2 ([HK26], Remark 6.16). The hypothesis gives this: condition 1 of [HK26], Definition 6.14, for B implies condition (1) of [HKN-E], Definition 11.2, for A = B, because an irreducible substructure that lies in a copy of B embeds in B; conditions 2 and 3 are the same; and an automorphism-preserving completion is strong ([HKN-E], text after Definition 11.2);"
(b) At the end of "Where Theorem 4.5 does not apply", add: "A complete argument for (b): the class of metric spaces with distances 1 and 3 is hereditary, has SAP and consists of irreducible structures, and its free orderings are not Ramsey (Corollary 2.3). By Theorem 4.5 it is not a locally finite automorphism-preserving subclass of any free amalgamation class in its language. For (a): two-graphs are not irreducible (a two-element two-graph has no triple), so Theorem 4.5 does not apply to them directly. After adding a binary relation that holds for all pairs (this changes neither automorphisms nor copies), the same contraposition with Proposition 2.5 shows that the hypothesis fails."

**Repair 4 (C11, Lemma 1.11 (1)).**
Old: "In particular A has no linear order among its relations (this is observation (O1) of the task)."
New: "In particular A has no linear order among its relations. This is observation (O1) of the task in a correct form. The literal form of (O1) needs two points a < b with the same 1-type: the age of ({0, 1}; <, P) with P = {0} contains a two-point chain and has EPPA, because every partial automorphism of a member is a partial identity. For infinite structures with finitely many relations two such points exist (Corollary 1.13 (1))."
In Section 0, row C11, replace "(O1) is correct:" by "(O1) is correct in the form of Lemma 1.11 (the literal form needs two points of the same 1-type):".

**Repair 5 (C10, Section 2.4, first paragraph).**
Old: "So K has no generic ordering, and K^< is not a Ramsey class (Ramsey classes with the joint embedding property have the amalgamation property, Definition 1.8)."
New: "So K has no generic ordering. If K^< also has the joint embedding property, then K^< is not a Ramsey class (Ramsey classes with the joint embedding property have the amalgamation property, Definition 1.8). K^< has the joint embedding property when Aut(A) has no finite orbit on points: by P. M. Neumann's lemma, two finite substructures of A can be moved to disjoint sets by an automorphism, and the union can be ordered so that both orders are kept. This holds in both examples below."

**Repair 6 (C14, Section 3.2).**
(a) Item 4. Old: "(PROVED by Proposition 2.1 with ε = "distance at most λ" for the least λ ∈ S, and B = {u < v < w} with d(u, w) = λ < d(u, v) = d(v, w))."
New: "(PROVED by Proposition 2.1 with ε = "distance at most λ" for some λ ∈ S that is not the largest element of S, and B = {u < v < w} with d(u, w) = λ < μ = d(u, v) = d(v, w) for some μ ∈ S. If S is infinite, ε is a disjunction of infinitely many relations; the proof of Proposition 2.1 only uses that ε(x, y) depends only on the substructure on {x, y})."
(b) Item 3. Old: "[Kon-BC] (abstract) is the first source for the Ramsey expansions of the primitive 3-constrained classes, and it notes that the completion algorithm also gives EPPA."
New: "[Kon-BC] (abstract) finds Ramsey expansions of the primitive 3-constrained classes and notes that the completion algorithm also gives EPPA."

**Repair 7 (C24, optional).** Row 26, column EPPA. Old: "[SS], Theorem 1.7 (ii) with F empty". New: "[SS], Theorem 1.7 (ii), with F the structures on the entries of one tuple that violate irreflexivity or symmetry (these are Gaifman cliques)". Row 34, last column: after "([JLNW], Section 2, item 8, after Paoli–Trotter–Walker and Nešetřil–Rödl)" add "; published proof: [HN], Theorem 4.12".

**Repair 8 (short answer, nit).** Old: "and the bipartite metrically homogeneous graphs have EPPA". New: "and the bipartite, non-antipodal, not tree-like metrically homogeneous graphs have EPPA".

**Repair 9 (C2, optional).** In Section 0, row C2, and in Theorem 2.9, replace "(unchecked reports)" and "unchecked" by "(checked: `proof/13b-eppa-counterexamples-check.md`, rows C3, C7; `proof/09-check-2.md`, Section 3)".

---

## 4. Computations

**Rerun of the author's program** (from `experiments/local-coefficients`):

```
rustc -O --edition 2021 examples/eppa13c_checks.rs -o $SCRATCH/c13c/eppa13c_checks && timeout 600 $SCRATCH/c13c/eppa13c_checks
```

Output (1.3 s with compilation): identical to Section 6 of [A], ending with "all checks passed".

**Independent program** `experiments/local-coefficients/examples/check13c_independent.rs` (no dependencies; written for this report):

```
rustc -O --edition 2021 examples/check13c_independent.rs -o $SCRATCH/c13c/check13c && timeout 600 $SCRATCH/c13c/check13c
```

Output (1.0 s with compilation):

```
(A) triple [1, 2, 3]: differs from <: true, differs from reverse: false
(A) triple [1, 2, 4]: differs from <: false, differs from reverse: true
(A) triple [1, 3, 4]: differs from <: false, differs from reverse: true
(A) triple [2, 3, 4]: differs from <: true, differs from reverse: false
(B) one-point SAP problems for two-graphs, |A| <= 3: 38 checked, 0 without strong amalgam
(C) separation relation: 750 configurations (u,v,w) on 4..8 points: phi is a strict linear order on psi, map preserves Sep: ok
(D) S(2): 2000 random finite point sets: every out-neighbourhood is a transitive tournament: ok
(D) S(3): 2000 random finite point sets: every out-neighbourhood is a transitive tournament: ok
(E) loops: 66066 structures B_0 with <= 4 points; the looped-first ordering omits (A_0, q < p): ok
(F) K_(n,k): 6302 (B, p) pairs: class map extends to a permutation of the classes of C: ok
all checks done
```

(A) refutes the example triple of Lemma 5.2 (Repair 1). (B) confirms Lemma 2.6 (3) for one-point extensions over |A| ≤ 3. (C), (D) confirm Cor. 1.13 (3)–(5). (E) confirms the counterexample of Repair 2. (F) confirms the class step of Prop. 2.2 for K_(ω,ω), K_(2,ω), K_(ω,2), K_(3,3), K_(2,2), K_(ω,1), K_(1,ω) and |B| ≤ 4.

$SCRATCH is `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad`. The rendered page of [PS] is `/tmp/claude-0/-home-user-spaces-with-atoms/b13a1395-573f-580d-92de-c2bd41f81c66/scratchpad/c13c/render/ps-04.png`.
