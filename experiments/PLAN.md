# Plan: an experiment to test Conjecture 2.12

Status: phases 1 to 5 and 7 are done. The code and the results are in
`local-coefficients/`; see its `README.md`. Phase 6 (the lattice) was not
done. The experiment showed that the conjecture needs one more hypothesis
(primitivity on tuples). The conjecture is now Conjecture 2.14 of the note.

## 1. Goal

Test Conjecture 2.12 of `experiment.tex` (local coefficients) by computer on
small cases. For each structure and each set of parameters, the result is one
of:

- **no counterexample**, with a certificate for every tested instance;
- **a counterexample**, given by explicit vectors and a certificate.

The experiment gives evidence. It does not give a proof.

## 2. What is tested

Fix a structure 𝔸 as in the conjecture (homogeneous, with a linear order `<`,
no algebraicity), a number d and a field F.

- For a finite set S ⊆ 𝔸, let V_S = Lin_F (S choose d).
- For a finite set G of vectors, let W = ⟨G⟩ be the equivariant subspace
  that G generates.
- Let Ŵ be the right-hand side of the conjecture: the vectors whose local
  coefficients lie in the sets E_Q of W.

W ⊆ Ŵ always holds. The conjecture says W = Ŵ. So one **instance** is a
triple (G, S), and the test is

    dim (W ∩ V_S) = dim (Ŵ ∩ V_S).

It is enough to test finitely generated W: a vector v ∈ Ŵ has finite support,
so finitely many elements of W witness all its local coefficients.

## 3. Method

Three computations. Each one is finite linear algebra.

**A. The local side, Ŵ ∩ V_S.** Compute the sets E_Q from the generators (only
tuples inside the supports of the generators matter). Then solve the linear
conditions at the tuples inside S.

**B. A lower bound for W ∩ V_S (windows).** Take a finite structure U ⊇ S in
the age (a window). Compute the span of all translates of G inside U, and
intersect it with V_S. Every vector found comes with an explicit combination
of translates. This needs no assumption.

**C. The exact W ∩ V_S (Evans).** Evans, *Permutation modules for Ramsey
structures* (arXiv:2603.29606), Theorems 1.4 and 2.8: if 𝔸 is a Ramsey
structure and u has support in S, then

    u ∈ W   if and only if   Ω_S(u) ∈ Ω_S(W).

Here Ω_S sums the coefficients of a vector over each orbit of the pointwise
stabiliser of S. These orbits are the types of d-sets over S, so there are
finitely many. Ω_S(W) is spanned by Ω_S of one translate for each joint type
of S and the support of a generator.

**Decision for one instance.**

1. If B reaches Ŵ ∩ V_S, the instance is verified, with certificates.
2. Otherwise run C to the end.
   - If C gives Ŵ ∩ V_S, the instance is verified (this uses the Ramsey
     property), and the window was too small.
   - If C gives less, the instance is a counterexample. The certificate is an
     invariant function that vanishes on all translates but not on the
     vector. This certificate is sound without the Ramsey property.

## 4. Framework (Rust)

A new crate in this repository, in the style of Oligo-poly.

- A structure is given by a theory: a signature with `<` and universal
  axioms. Its finite models are the age (as `SymbolicTheory` in Oligo-poly).
  By Theorem 1.32, this determines the structure.
- A finite structure has its points numbered in increasing order. It has no
  automorphism except the identity, so a type is a canonical object.
- Primitives: the types of size k; the joint types of two finite structures
  (as `orbits_in_product`); one-point extensions; embeddings.
- Vectors are sparse maps from d-sets to F. Fields: F_p and ℚ.
- The public functions are equivariant. Each algorithm gets a short
  correctness argument and a test (the rules of Oligo-poly's `CLAUDE.md`).

Oligo-poly itself is used as an independent implementation, to cross-check
the numbers of orbits. It is not used in the main loop: its search with a SAT
solver is too slow for millions of joint types.

## 5. Structures

| Structure | Relations besides `<` | Conjecture | Ramsey |
|---|---|---|---|
| Ord (entry 2) | none | known | yes |
| random ordered graph (28) | graph | known | yes |
| random K_3-free ordered graph (29) | graph, no triangle | known | yes |
| universal permutation (25) | second linear order | open | yes |
| ordered generic tournament | tournament | open | yes |
| ordered 3-uniform hypergraph (31) | one relation of arity 3 | open | yes |
| partial order with a linear extension | partial order inside `<` | open | yes |
| (ℚ, E, <), dense classes (30) | equivalence relation | open | no |

"Known" means: covered by Theorem 8.14 of Yang–Bojańczyk–Klin. For the
structure that is not Ramsey, only method B applies, or method C on a Ramsey
expansion (Evans, Remarks 2.10).

**Negative controls.** The experiment must find a counterexample for:

- ℚ × {0, 1} with the lexicographic order, the pairing and a unary relation
  (it has algebraicity);
- the random ordered graph, when the local coefficients are indexed by the
  injection ι alone, without the orbit O.

## 6. Phases

1. **Core.** Finite structures, theories, enumeration of types and joint
   types. Tests: counts against closed formulas and against Oligo-poly;
   strong amalgamation of each age, by brute force up to size 5.
2. **Linear algebra, methods A and B.** Reproduce the Python prototype on Ord
   (d ≤ 2 over F_2, F_3, F_5: no mismatch found).
3. **Method C.** Cross-check B against C on random instances: B ⊆ C always,
   and equality for large windows.
4. **Controls.** The three known structures must pass. The two negative
   controls must fail.
5. **Runs on the open structures.** All single generators over F_2 and F_3
   for small supports; random sets of generators over F_5 and ℚ.
6. **Lattice (optional).** List all equivariant subspaces generated by
   vectors of support at most k, over F_2. Check that W ↦ (E_Q) is injective.
   Report the number of subspaces and the length. Compare with the known
   length 2^d of one ordered orbit (Yang–Bojańczyk–Klin, Corollary 8.16).
7. **Report.** A table of results in `experiment.tex`, and a README with the
   commands.

## 7. Parameters and cost

- d = 1 and d = 2 first; d = 3 for Ord and the universal permutation.
- Supports of generators: at most 2d points. Test supports: at most 2d + 1.

Sizes for d = 2 and a test support of 4 points:

| Structure | Orbits over S | Joint types with a 4-point generator |
|---|---|---|
| Ord | 41 | 321 |
| random ordered graph | about 8 · 10³ | up to 4.6 · 10⁶ |

For rich signatures, method C stops as soon as it reaches Ŵ ∩ V_S, or uses
generators with 3 points.

## 8. Risks

- The evidence is finite: small d, small supports, few fields.
- Method C is exact only for Ramsey structures. Method B and the
  counterexample certificates do not depend on this.
- The answer may depend on the characteristic. So the runs use F_2, F_3, F_5
  and ℚ.
- The number of joint types grows fast with the signature.

## 9. Decisions needed

1. Where the code goes: a new crate `experiments/local-coefficients` in this
   repository (proposed), or inside Oligo-poly.
2. The order of the structures in phase 5 (proposed: universal permutation,
   ordered tournament, partial order, hypergraph, equivalence relation).
3. Whether to do the optional lattice phase.
