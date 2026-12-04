//! Task X of the work on imaginaries: tests and refutation attempts
//! (`proof/11d-imaginaries-tests.md`).
//!
//! The program computes the imaginary local closure W^eq of
//! `proof/11a-imaginaries-d1.md` (Definition 1.4) from the structure alone,
//! for every d, without a list of the imaginary sorts written by hand.
//!
//! 1. The orbits O of d-sets are the structures with d points. A *pair type*
//!    between two orbits O and O' is a joint type of their structures: the
//!    orbit of a pair (a, a') with a in O and a' in O'. Pair types compose by
//!    amalgamation (as in `src/primitive.rs`).
//! 2. An invariant equivalence relation on O is a set of pair types of (O, O)
//!    that contains the identity and is closed under converse and
//!    composition. The program lists all of them. A *sort* is a pair (O, ~).
//!    Every imaginary orbit I with J_d(I) non-empty is isomorphic to a sort
//!    (Lemma 1.7 (2) of 11a), and the condition of W^eq at I is the
//!    condition at the sort (Lemma 1.7 (3) of 11a). So the sorts suffice.
//! 3. The G-maps p : O' -> O/~ are the sets graph = ~ o rho, where rho is a
//!    pair type of (O, O') with rho o rho^(-1) contained in ~; then
//!    p(a') = [a] for every a with (a, a') in rho. Two pair types give the
//!    same map if and only if they give the same graph. This is J_d(O/~).
//! 4. Let x be a finite structure and a' a d-set of x. For a map (O', graph)
//!    in J_d(O/~), the imaginary e = p(a') is the class of a tuple a of an
//!    extension y of x with (a, a') in rho (an amalgam). The coefficient of a
//!    vector u on x at e, at the map (O'', graph'') of J_d(O/~), is the sum of
//!    u(b) over the d-sets b of x in O'' with (a, b) in graph''.
//! 5. E_(O/~) is spanned by the coefficients of the generators at the
//!    imaginaries p(a') with a' in their supports. The conditions on V_S are
//!    the coefficients at the imaginaries p(a') with a' in S, composed with
//!    the linear functions that vanish on E_(O/~).
//!
//! W ∩ V_S is bounded from below by translates in windows (method B of the
//! README) and decided by the criterion of Evans (method C; exact for a
//! Ramsey structure, an upper bound for every structure). Every vector found
//! is checked to lie in W^eq ∩ V_S, and W^eq ∩ V_S is checked to lie in the
//! local closure Ŵ ∩ V_S of the note.
//!
//! Usage:
//!   imaginaries_tests check
//!   imaginaries_tests sorts THEORY D
//!   imaginaries_tests run THEORY D FIELD K S [SEED] [LIMIT]
//!   imaginaries_tests sample THEORY D FIELD K S COUNT [SEED] [LIMIT]
//! THEORY: ce, nested, nested3, crel, oe (n = omega), fc3 (n = 3), fc2 (n = 2),
//! ord, paired (Q x {0, 1} with pairs: algebraicity), ceo (ce with a generic
//! linear order), ceo2 (two generic orders), crelo, nestedo (crel, nested with
//! a generic order), grid (Q x Q with rows and columns: algebraicity), and the
//! blow-ups at level 1 ceq, crelq, pairedq, ordq, gridq (every point becomes a
//! dense convex class).
//! FIELD: 2, 3, 5. K: largest number of points of a generator. S: largest
//! number of points of S. `run` tests all generators up to a scalar factor;
//! `sample` tests COUNT random generators with K points.

use local_coefficients::evans::OmegaSpan;
use local_coefficients::field::{Field, Fp, Rng, F2, F3};
use local_coefficients::instance::{all_generators, random_generator};
use local_coefficients::linalg::{nullspace, span, Echelon};
use local_coefficients::local::{local_data, local_side, Generator, PointSet};
use local_coefficients::structure::{for_each_tuple, mask_of, points_of, subsets, Structure};
use local_coefficients::theories::{Ord, OrderedEquivalence, PairedOrder};
use local_coefficients::theory::{check_hereditary, check_one_point_amalgamation, joint_types, random_window, search_joint_types_where, types, Slot, Theory};
use local_coefficients::window::window_trace;
use rayon::prelude::*;
use std::collections::{BTreeSet, HashMap};
use std::sync::Mutex;

type F5 = Fp<5>;

// ---------------------------------------------------------------------------
// Theories
// ---------------------------------------------------------------------------

/// Whether relation `r` is an equivalence relation on distinct points.
fn is_equivalence(s : &Structure, r : usize) -> bool {
    let n = s.size();
    for a in 0..n {
        if s.holds(r, &[a, a]) {
            return false;
        }
        for b in 0..n {
            if s.holds(r, &[a, b]) != s.holds(r, &[b, a]) {
                return false;
            }
            if a == b || !s.holds(r, &[a, b]) {
                continue;
            }
            for c in 0..n {
                if c != a && c != b && s.holds(r, &[b, c]) && !s.holds(r, &[a, c]) {
                    return false;
                }
            }
        }
    }
    true
}

/// Whether the classes of relation `r` are intervals of the order.
fn is_convex(s : &Structure, r : usize) -> bool {
    let n = s.size();
    for a in 0..n {
        for c in a + 2..n {
            if s.holds(r, &[a, c]) && (a + 1..c).any(|b| !s.holds(r, &[a, b])) {
                return false;
            }
        }
    }
    true
}

/// Sets relation `r` between the new point `p` of `out` and every point of
/// the class of `q` (q itself included).
fn join_class(out : &mut Structure, r : usize, p : usize, q : usize) {
    for t in 0..out.size() {
        if t != p && (t == q || out.holds(r, &[t, q])) {
            out.set(r, &[p, t], true);
            out.set(r, &[t, p], true);
        }
    }
}

/// The slot "the new point p and the old point q are related by the
/// relations in the choice".
fn equivalence_slot(p : usize, q : usize, levels : usize) -> Slot {
    // Choice t: the relations 0..t hold? For nested relations, E_1 is relation
    // 0 and E_2 is relation 1, and E_1 implies E_2. So the choices are: none,
    // the coarsest only, ..., all.
    let mut slot : Slot = vec![vec![]];
    for t in (0..levels).rev() {
        let mut choice = Vec::new();
        for r in t..levels {
            choice.push((r, vec![p, q]));
            choice.push((r, vec![q, p]));
        }
        slot.push(choice);
    }
    slot
}

/// k nested convex equivalence relations E_1 (relation 0, finest), ...,
/// E_k (relation k - 1, coarsest) on a dense order: the lexicographic
/// product Q^(k+1). For k = 1 this is the convexly ordered equivalence
/// relation (Q^2, E, <_lex).
struct NestedConvex(usize);

impl NestedConvex {
    /// The extensions of `s` by a new point at `pos`. The new point joins the
    /// class of a neighbour at some level, or no class. Convexity forces: if
    /// both neighbours are in one class of a relation, the new point joins it.
    fn all_extensions(&self, s : &Structure, pos : usize) -> Vec<Structure> {
        let k = self.0;
        let n = s.size();
        let base = s.with_new_point(pos);
        let p = pos;
        // The neighbours in the numbering of `base`.
        let left = (pos > 0).then(|| pos - 1);
        let right = (pos < n).then(|| pos + 1);
        let mut out = Vec::new();
        // Candidates: no relation; or, for a neighbour q and an index r in
        // 0..k, the classes of q for the relations r, ..., k - 1. By convexity,
        // a class of the new point that contains an old point contains a
        // neighbour; by nestedness, the relations of the new point to q are
        // those of index at least some r. So every extension is a candidate.
        let mut candidates : Vec<Structure> = vec![base.clone()];
        for q in [left, right].into_iter().flatten() {
            for r in 0..k {
                let mut c = base.clone();
                for t in r..k {
                    join_class(&mut c, t, p, q);
                }
                candidates.push(c);
            }
        }
        for c in candidates {
            if self.admits(&c) && !out.contains(&c) {
                out.push(c);
            }
        }
        out
    }
}

impl Theory for NestedConvex {
    fn name(&self) -> &'static str {
        match self.0 {
            1 => "(Q^2, E, <_lex), convexly ordered equivalence relation",
            2 => "(Q^3, E_1, E_2, <_lex), two nested convex equivalence relations",
            _ => "nested convex equivalence relations",
        }
    }

    fn arities(&self) -> Vec<usize> {
        vec![2; self.0]
    }

    fn admits(&self, s : &Structure) -> bool {
        let k = self.0;
        for r in 0..k {
            if !is_equivalence(s, r) || !is_convex(s, r) {
                return false;
            }
        }
        // E_1 is contained in E_2, and so on.
        let n = s.size();
        for r in 0..k.saturating_sub(1) {
            for a in 0..n {
                for b in 0..n {
                    if s.holds(r, &[a, b]) && !s.holds(r + 1, &[a, b]) {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        (0..s.size()).filter(|&q| q != p).map(|q| equivalence_slot(p, q, self.0)).collect()
    }

    /// k = 1: Kechris, Pestov and Todorcevic, Theorem 6.6 and Corollary 6.8.
    /// k >= 2: the argument of their Theorem 6.6, applied k times (see the
    /// report).
    fn is_ramsey(&self) -> bool {
        true
    }

    /// The direct construction. It ignores `first_only`, which only sparse
    /// searches use; this program does not use sparse searches.
    fn restricted_extensions(&self, s : &Structure, pos : usize, _first_only : &dyn Fn(&[usize]) -> bool) -> Vec<Structure> {
        self.all_extensions(s, pos)
    }

    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        let all = self.all_extensions(s, pos);
        (!all.is_empty()).then(|| all[rng.below(all.len())].clone())
    }
}

/// (Q, E, <) with at most n classes (n finite): entry 30 of the table of the
/// note, with n dense classes. Not Ramsey.
struct FiniteClasses(usize);

fn class_count(s : &Structure) -> usize {
    let n = s.size();
    (0..n).filter(|&a| (0..a).all(|b| !s.holds(0, &[a, b]))).count()
}

impl Theory for FiniteClasses {
    fn name(&self) -> &'static str {
        match self.0 {
            2 => "(Q, E, <) with 2 dense classes",
            3 => "(Q, E, <) with 3 dense classes",
            _ => "(Q, E, <) with n dense classes",
        }
    }

    fn arities(&self) -> Vec<usize> {
        vec![2]
    }

    fn admits(&self, s : &Structure) -> bool {
        is_equivalence(s, 0) && class_count(s) <= self.0
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        (0..s.size()).filter(|&q| q != p).map(|q| equivalence_slot(p, q, 1)).collect()
    }

    fn is_ramsey(&self) -> bool {
        false
    }

    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        let all = self.extensions(s, pos);
        (!all.is_empty()).then(|| all[rng.below(all.len())].clone())
    }
}

/// The convexly ordered binary branching C-relation: finite structures
/// (Y; C, <), where Y is the set of leaves of a finite rooted binary tree,
/// C(a; b, c) says that a, b, c are distinct and the youngest common
/// ancestor of b and c is a proper descendant of that of a and b, and the
/// leaves below every node form an interval of <. Relation 0 (arity 3) is C
/// on distinct points; C(a; b, c) is stored at (a, b, c) and (a, c, b).
struct CRelation;

impl CRelation {
    /// The leaves below the youngest common ancestor of x and y: x, y and
    /// the points z with not C(z; x, y).
    fn cluster(s : &Structure, x : usize, y : usize) -> u32 {
        let mut m = (1u32 << x) | (1u32 << y);
        for z in 0..s.size() {
            if z != x && z != y && !s.holds(0, &[z, x, y]) {
                m |= 1 << z;
            }
        }
        m
    }

    /// The clusters of the tree of `s`: the leaf sets below its nodes.
    fn clusters(s : &Structure) -> Vec<u32> {
        let n = s.size();
        let mut out : Vec<u32> = Vec::new();
        if n == 0 {
            return out;
        }
        out.push(((1u64 << n) - 1) as u32);
        for x in 0..n {
            out.push(1 << x);
            for y in x + 1..n {
                out.push(Self::cluster(s, x, y));
            }
        }
        out.sort();
        out.dedup();
        out
    }

    fn set_c(s : &mut Structure, a : usize, b : usize, c : usize) {
        s.set(0, &[a, b, c], true);
        s.set(0, &[a, c, b], true);
    }

    /// The extensions of `s` by a new leaf at `pos`: one for each edge of the
    /// tree (the edge above each cluster), if the order allows it.
    fn all_extensions(&self, s : &Structure, pos : usize) -> Vec<Structure> {
        let n = s.size();
        let base = s.with_new_point(pos);
        if n == 0 {
            return vec![base];
        }
        let p = pos;
        let new = |q : usize| if q >= pos { q + 1 } else { q };
        let mut out = Vec::new();
        for cluster in Self::clusters(s) {
            let inside = |q : usize| (cluster >> q) & 1 == 1;
            let k = (0..n).find(|&q| inside(q)).unwrap();
            let mut c = base.clone();
            for x in 0..n {
                for y in x + 1..n {
                    let (nx, ny) = (new(x), new(y));
                    match (inside(x), inside(y)) {
                        (true, true) => Self::set_c(&mut c, p, nx, ny),
                        (true, false) => Self::set_c(&mut c, ny, p, nx),
                        (false, true) => Self::set_c(&mut c, nx, p, ny),
                        (false, false) => {
                            // As for the point k of the cluster.
                            if s.holds(0, &[k, x, y]) {
                                Self::set_c(&mut c, p, nx, ny);
                            } else if s.holds(0, &[x, k, y]) {
                                Self::set_c(&mut c, nx, p, ny);
                            } else {
                                Self::set_c(&mut c, ny, p, nx);
                            }
                        }
                    }
                }
            }
            if self.admits(&c) {
                out.push(c);
            }
        }
        out
    }
}

impl Theory for CRelation {
    fn name(&self) -> &'static str {
        "convexly ordered binary branching C-relation"
    }

    fn arities(&self) -> Vec<usize> {
        vec![3]
    }

    fn admits(&self, s : &Structure) -> bool {
        let n = s.size();
        let c = |a : usize, b : usize, d : usize| s.holds(0, &[a, b, d]);
        for a in 0..n {
            for b in 0..n {
                for d in 0..n {
                    let distinct = a != b && a != d && b != d;
                    if !distinct {
                        if c(a, b, d) {
                            return false;
                        }
                        continue;
                    }
                    if c(a, b, d) != c(a, d, b) {
                        return false;
                    }
                    if a < b && b < d {
                        let count = usize::from(c(a, b, d)) + usize::from(c(b, a, d)) + usize::from(c(d, a, b));
                        if count != 1 {
                            return false;
                        }
                    }
                    // Convexity: the outlier is not between the two others.
                    if c(a, b, d) && ((b < a && a < d) || (d < a && a < b)) {
                        return false;
                    }
                }
            }
        }
        // (C3): C(a; b, d) implies C(a; e, d) or C(e; b, d).
        for a in 0..n {
            for b in 0..n {
                for d in 0..n {
                    if !c(a, b, d) {
                        continue;
                    }
                    for e in 0..n {
                        if e == a || e == b || e == d {
                            continue;
                        }
                        if !c(a, e, d) && !c(e, b, d) {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let others : Vec<usize> = (0..s.size()).filter(|&q| q != p).collect();
        let mut slots = Vec::new();
        for (i, &x) in others.iter().enumerate() {
            for &y in &others[i + 1..] {
                slots.push(vec![
                    vec![(0, vec![p, x, y]), (0, vec![p, y, x])],
                    vec![(0, vec![x, p, y]), (0, vec![x, y, p])],
                    vec![(0, vec![y, p, x]), (0, vec![y, x, p])],
                ]);
            }
        }
        slots
    }

    /// Bodirsky, arXiv:1201.0856, Example 8.1.8 (Milliken's tree theorem).
    fn is_ramsey(&self) -> bool {
        true
    }

    fn restricted_extensions(&self, s : &Structure, pos : usize, _first_only : &dyn Fn(&[usize]) -> bool) -> Vec<Structure> {
        self.all_extensions(s, pos)
    }

    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        let all = self.all_extensions(s, pos);
        (!all.is_empty()).then(|| all[rng.below(all.len())].clone())
    }
}

/// The free superposition of the convexly ordered equivalence relation with
/// a generic linear order: finite (X, E, <, ≺), where E is an equivalence
/// relation with <-convex classes and ≺ is an arbitrary linear order.
/// Relation 0 is E on distinct points, relation 1 is ≺ (strict). Ramsey by
/// Bodirsky, New Ramsey classes from old, Theorem 1.3.
struct ConvexWithOrder;

impl ConvexWithOrder {
    fn all_extensions(&self, s : &Structure, pos : usize) -> Vec<Structure> {
        let n = s.size();
        let convex = NestedConvex(1);
        // The structure without relation 1, extended as a convexly ordered
        // equivalence relation.
        let mut reduct = Structure::discrete(&[2], n);
        for a in 0..n {
            for b in 0..n {
                if s.holds(0, &[a, b]) {
                    reduct.set(0, &[a, b], true);
                }
            }
        }
        let new = |q : usize| if q >= pos { q + 1 } else { q };
        // The ranks of the old points in ≺.
        let rank : Vec<usize> = (0..n).map(|a| (0..n).filter(|&b| s.holds(1, &[b, a])).count()).collect();
        let mut out = Vec::new();
        for e in convex.all_extensions(&reduct, pos) {
            for k in 0..=n {
                let mut c = s.with_new_point(pos);
                for a in 0..n + 1 {
                    for b in 0..n + 1 {
                        if e.holds(0, &[a, b]) {
                            c.set(0, &[a, b], true);
                        }
                    }
                }
                for q in 0..n {
                    if rank[q] < k {
                        c.set(1, &[new(q), pos], true);
                    } else {
                        c.set(1, &[pos, new(q)], true);
                    }
                }
                if self.admits(&c) {
                    out.push(c);
                }
            }
        }
        out
    }
}

impl Theory for ConvexWithOrder {
    fn name(&self) -> &'static str {
        "(Q^2, E, <_lex) with a generic linear order"
    }

    fn arities(&self) -> Vec<usize> {
        vec![2, 2]
    }

    fn admits(&self, s : &Structure) -> bool {
        if !is_equivalence(s, 0) || !is_convex(s, 0) {
            return false;
        }
        let n = s.size();
        for a in 0..n {
            if s.holds(1, &[a, a]) {
                return false;
            }
            for b in 0..n {
                if a != b && s.holds(1, &[a, b]) == s.holds(1, &[b, a]) {
                    return false;
                }
                for c in 0..n {
                    if s.holds(1, &[a, b]) && s.holds(1, &[b, c]) && !s.holds(1, &[a, c]) {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let mut slots : Vec<Slot> = (0..s.size()).filter(|&q| q != p).map(|q| equivalence_slot(p, q, 1)).collect();
        for q in (0..s.size()).filter(|&q| q != p) {
            slots.push(vec![vec![(1, vec![p, q])], vec![(1, vec![q, p])]]);
        }
        slots
    }

    fn is_ramsey(&self) -> bool {
        true
    }

    fn restricted_extensions(&self, s : &Structure, pos : usize, _first_only : &dyn Fn(&[usize]) -> bool) -> Vec<Structure> {
        self.all_extensions(s, pos)
    }

    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        let all = self.all_extensions(s, pos);
        (!all.is_empty()).then(|| all[rng.below(all.len())].clone())
    }
}

/// The grid Q x Q with the lexicographic order <, relation 0 = "same first
/// coordinate" (the rows; a convex equivalence relation) and relation 1 =
/// "smaller second coordinate" (strict). The columns (same second coordinate)
/// are the pairs of distinct points with neither relation 1 nor its converse.
/// Aut = Aut(Q, <) x Aut(Q, <), acting coordinatewise. The structure is
/// homogeneous (a partial isomorphism induces order-preserving partial maps
/// on both coordinates) and has algebraicity: the point (r, s) is definable
/// from (r, s') and (r', s). Its age is a Ramsey class, since Aut is
/// extremely amenable (Kechris, Pestov and Todorcevic, Theorem 6.5 and Lemma
/// 6.7) and the age is a Fraïssé order class (their Theorem 4.8).
struct Grid;

impl Grid {
    /// The column level of each point: the number of points with a smaller
    /// second coordinate.
    fn column_levels(s : &Structure) -> Vec<usize> {
        let n = s.size();
        (0..n).map(|a| (0..n).filter(|&b| s.holds(1, &[b, a])).count()).collect()
    }

    fn all_extensions(&self, s : &Structure, pos : usize) -> Vec<Structure> {
        let n = s.size();
        let new = |q : usize| if q >= pos { q + 1 } else { q };
        // The rows of the new point: join the row of a neighbour, or a new row.
        let mut row_choices : Vec<Option<usize>> = vec![None];
        if pos > 0 {
            row_choices.push(Some(pos - 1));
        }
        if pos < n {
            row_choices.push(Some(pos));
        }
        // The columns: the distinct levels of the old points, in increasing
        // order; the new point is in one of these columns, or in a new column
        // in one of the gaps.
        let levels = Self::column_levels(s);
        let mut distinct : Vec<usize> = levels.clone();
        distinct.sort();
        distinct.dedup();
        let mut out = Vec::new();
        for row in &row_choices {
            // column choice: (2 * j + 1) = the existing column j; 2 * j = the
            // gap below column j (j = 0..=k).
            for choice in 0..(2 * distinct.len() + 1) {
                let mut c = s.with_new_point(pos);
                if let Some(q) = row {
                    // q is an old point (old numbering).
                    for t in 0..n {
                        if t == *q || s.holds(0, &[t, *q]) {
                            c.set(0, &[pos, new(t)], true);
                            c.set(0, &[new(t), pos], true);
                        }
                    }
                }
                for t in 0..n {
                    let j = distinct.iter().position(|&l| l == levels[t]).unwrap();
                    // compare the column of t (2 * j + 1) with the choice
                    let ct = 2 * j + 1;
                    if ct < choice {
                        c.set(1, &[new(t), pos], true);
                    } else if ct > choice {
                        c.set(1, &[pos, new(t)], true);
                    }
                }
                if self.admits(&c) && !out.contains(&c) {
                    out.push(c);
                }
            }
        }
        out
    }
}

impl Theory for Grid {
    fn name(&self) -> &'static str {
        "the grid (Q x Q, rows, columns, <_lex)"
    }

    fn arities(&self) -> Vec<usize> {
        vec![2, 2]
    }

    fn admits(&self, s : &Structure) -> bool {
        if !is_equivalence(s, 0) || !is_convex(s, 0) {
            return false;
        }
        let n = s.size();
        for a in 0..n {
            if s.holds(1, &[a, a]) {
                return false;
            }
            for b in 0..n {
                if a == b {
                    continue;
                }
                // relation 1 is a strict order
                if s.holds(1, &[a, b]) && s.holds(1, &[b, a]) {
                    return false;
                }
                // in one row, the second coordinates increase with <
                if s.holds(0, &[a, b]) && a < b && !s.holds(1, &[a, b]) {
                    return false;
                }
                for c in 0..n {
                    if s.holds(1, &[a, b]) && s.holds(1, &[b, c]) && !s.holds(1, &[a, c]) {
                        return false;
                    }
                    // incomparability (same column or equal) is transitive
                    let inc = |x : usize, y : usize| !s.holds(1, &[x, y]) && !s.holds(1, &[y, x]);
                    if c != a && c != b && inc(a, b) && inc(b, c) && !inc(a, c) {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let mut slots : Vec<Slot> = (0..s.size()).filter(|&q| q != p).map(|q| equivalence_slot(p, q, 1)).collect();
        for q in (0..s.size()).filter(|&q| q != p) {
            slots.push(vec![vec![], vec![(1, vec![p, q])], vec![(1, vec![q, p])]]);
        }
        slots
    }

    fn is_ramsey(&self) -> bool {
        true
    }

    fn restricted_extensions(&self, s : &Structure, pos : usize, _first_only : &dyn Fn(&[usize]) -> bool) -> Vec<Structure> {
        self.all_extensions(s, pos)
    }

    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        let all = self.all_extensions(s, pos);
        (!all.is_empty()).then(|| all[rng.below(all.len())].clone())
    }
}

/// Copies the relations `from..from + count` of `s` into the relations
/// `to..to + count` of `out`, which has the same points.
fn copy_relations(s : &Structure, out : &mut Structure, from : usize, to : usize, count : usize) {
    for k in 0..count {
        for t in s.tuples(from + k) {
            out.set(to + k, &t, true);
        }
    }
}

/// Whether relation `r` is a strict linear order.
fn is_strict_linear_order(s : &Structure, r : usize) -> bool {
    let n = s.size();
    for a in 0..n {
        if s.holds(r, &[a, a]) {
            return false;
        }
        for b in 0..n {
            if a != b && s.holds(r, &[a, b]) == s.holds(r, &[b, a]) {
                return false;
            }
            for c in 0..n {
                if s.holds(r, &[a, b]) && s.holds(r, &[b, c]) && !s.holds(r, &[a, c]) {
                    return false;
                }
            }
        }
    }
    true
}

/// The free superposition of a base theory with a generic linear order ≺,
/// which is the last relation (binary, strict). If the age of the base is a
/// strong amalgamation class with the Ramsey property and a finite signature,
/// then the age of the superposition is a Ramsey class (Bodirsky, New Ramsey
/// classes from old, Theorem 1.3, with the class of finite linear orders as
/// the second class).
struct WithOrder {
    base : Box<dyn Theory>,
    name : &'static str,
}

impl WithOrder {
    fn new(base : Box<dyn Theory>) -> Self {
        let name : &'static str = Box::leak(format!("{} with a generic linear order", base.name()).into_boxed_str());
        WithOrder { base, name }
    }

    fn order_index(&self) -> usize {
        self.base.arities().len()
    }

    fn reduct(&self, s : &Structure) -> Structure {
        let arities = self.base.arities();
        let mut r = Structure::discrete(&arities, s.size());
        copy_relations(s, &mut r, 0, 0, arities.len());
        r
    }

    fn all_extensions(&self, s : &Structure, pos : usize) -> Vec<Structure> {
        let n = s.size();
        let o = self.order_index();
        let reduct = self.reduct(s);
        let new = |q : usize| if q >= pos { q + 1 } else { q };
        // The ranks of the old points in ≺.
        let rank : Vec<usize> = (0..n).map(|a| (0..n).filter(|&b| s.holds(o, &[b, a])).count()).collect();
        let mut out = Vec::new();
        for e in self.base.extensions(&reduct, pos) {
            for k in 0..=n {
                let mut c = s.with_new_point(pos);
                copy_relations(&e, &mut c, 0, 0, o);
                for q in 0..n {
                    if rank[q] < k {
                        c.set(o, &[new(q), pos], true);
                    } else {
                        c.set(o, &[pos, new(q)], true);
                    }
                }
                out.push(c);
            }
        }
        out
    }
}

impl Theory for WithOrder {
    fn name(&self) -> &'static str {
        self.name
    }

    fn arities(&self) -> Vec<usize> {
        let mut a = self.base.arities();
        a.push(2);
        a
    }

    fn admits(&self, s : &Structure) -> bool {
        is_strict_linear_order(s, self.order_index()) && self.base.admits(&self.reduct(s))
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let o = self.order_index();
        let mut slots = self.base.slots(&self.reduct(s), p);
        for q in (0..s.size()).filter(|&q| q != p) {
            slots.push(vec![vec![(o, vec![p, q])], vec![(o, vec![q, p])]]);
        }
        slots
    }

    fn is_ramsey(&self) -> bool {
        self.base.is_ramsey()
    }

    fn restricted_extensions(&self, s : &Structure, pos : usize, _first_only : &dyn Fn(&[usize]) -> bool) -> Vec<Structure> {
        self.all_extensions(s, pos)
    }

    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        let all = self.all_extensions(s, pos);
        (!all.is_empty()).then(|| all[rng.below(all.len())].clone())
    }
}

/// The blow-up B[Q] of a base theory B at level 1 ([11a], Definition 5.1 with
/// d = 1; the relations R_t there are definable from the relations here, and
/// conversely): every point of B becomes a dense convex class. Relation 0 is
/// the equivalence relation E (same class, distinct points). Relation k + 1
/// is relation k of the base: it holds on a tuple if the classes of the
/// entries are pairwise distinct and relation k holds on the tuple of the
/// classes. (The base relations of the theories used here hold only on tuples
/// of distinct points.) If the age of B is a Ramsey class, so is the age of
/// B[Q] ([11a], Proposition 5.2 (3)).
struct BlowUp {
    base : Box<dyn Theory>,
    name : &'static str,
}

impl BlowUp {
    fn new(base : Box<dyn Theory>) -> Self {
        let name : &'static str = Box::leak(format!("blow-up of ({}) at level 1", base.name()).into_boxed_str());
        BlowUp { base, name }
    }

    /// The classes of a structure whose relation 0 is a convex equivalence
    /// relation, as intervals (lo, hi), in increasing order.
    fn classes(s : &Structure) -> Vec<(usize, usize)> {
        let n = s.size();
        let mut out = Vec::new();
        let mut lo = 0;
        while lo < n {
            let mut hi = lo;
            while hi + 1 < n && s.holds(0, &[lo, hi + 1]) {
                hi += 1;
            }
            out.push((lo, hi));
            lo = hi + 1;
        }
        out
    }

    fn class_of(classes : &[(usize, usize)], n : usize) -> Vec<usize> {
        (0..n).map(|q| classes.iter().position(|&(lo, hi)| lo <= q && q <= hi).unwrap()).collect()
    }

    /// The structure of the base on the classes (one representative each).
    fn quotient(&self, s : &Structure) -> Structure {
        let reps : Vec<usize> = Self::classes(s).iter().map(|&(lo, _)| lo).collect();
        let arities = self.base.arities();
        let mut q = Structure::discrete(&arities, reps.len());
        for (k, &a) in arities.iter().enumerate() {
            for_each_tuple(reps.len(), a, |t| {
                let image : Vec<usize> = t.iter().map(|&i| reps[i]).collect();
                if s.holds(k + 1, &image) {
                    q.set(k, t, true);
                }
            });
        }
        q
    }

    /// The structure with n points, the given classes (numbered in increasing
    /// order of their points) and the given structure on the classes.
    fn build(&self, n : usize, class_of : &[usize], quotient : &Structure) -> Structure {
        let mut arities = vec![2];
        arities.extend(self.base.arities());
        let mut c = Structure::discrete(&arities, n);
        for a in 0..n {
            for b in 0..n {
                if a != b && class_of[a] == class_of[b] {
                    c.set(0, &[a, b], true);
                }
            }
        }
        for (k, &ar) in self.base.arities().iter().enumerate() {
            for_each_tuple(n, ar, |t| {
                let cl : Vec<usize> = t.iter().map(|&x| class_of[x]).collect();
                let distinct = (0..cl.len()).all(|i| (i + 1..cl.len()).all(|j| cl[i] != cl[j]));
                if distinct && quotient.holds(k, &cl) {
                    c.set(k + 1, t, true);
                }
            });
        }
        c
    }

    fn all_extensions(&self, s : &Structure, pos : usize) -> Vec<Structure> {
        let n = s.size();
        let classes = Self::classes(s);
        let old_class = Self::class_of(&classes, n);
        let quotient = self.quotient(s);
        let new = |q : usize| if q >= pos { q + 1 } else { q };
        let mut out = Vec::new();
        // The new point joins a class: it must be next to the class.
        for (i, &(lo, hi)) in classes.iter().enumerate() {
            if lo <= pos && pos <= hi + 1 {
                let mut class_of = vec![0usize; n + 1];
                for q in 0..n {
                    class_of[new(q)] = old_class[q];
                }
                class_of[pos] = i;
                out.push(self.build(n + 1, &class_of, &quotient));
            }
        }
        // The new point forms a new class: it must not split a class.
        if classes.iter().all(|&(lo, hi)| pos <= lo || pos > hi) {
            let qpos = classes.iter().filter(|&&(_, hi)| hi < pos).count();
            for e in self.base.extensions(&quotient, qpos) {
                let mut class_of = vec![0usize; n + 1];
                for q in 0..n {
                    let c = old_class[q];
                    class_of[new(q)] = if c < qpos { c } else { c + 1 };
                }
                class_of[pos] = qpos;
                out.push(self.build(n + 1, &class_of, &e));
            }
        }
        out
    }
}

impl Theory for BlowUp {
    fn name(&self) -> &'static str {
        self.name
    }

    fn arities(&self) -> Vec<usize> {
        let mut a = vec![2];
        a.extend(self.base.arities());
        a
    }

    fn admits(&self, s : &Structure) -> bool {
        if !is_equivalence(s, 0) || !is_convex(s, 0) {
            return false;
        }
        let quotient = self.quotient(s);
        if !self.base.admits(&quotient) {
            return false;
        }
        let class_of = Self::class_of(&Self::classes(s), s.size());
        self.build(s.size(), &class_of, &quotient) == *s
    }

    /// Valid slots (every structure comes from exactly one choice), but with
    /// one binary slot for each tuple; used only by the sparse windows.
    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let n = s.size();
        let mut slots : Vec<Slot> = (0..n).filter(|&q| q != p).map(|q| vec![vec![], vec![(0, vec![p, q]), (0, vec![q, p])]]).collect();
        for (k, &ar) in self.base.arities().iter().enumerate() {
            for_each_tuple(n, ar, |t| {
                let distinct = (0..t.len()).all(|i| (i + 1..t.len()).all(|j| t[i] != t[j]));
                if distinct && t.contains(&p) {
                    slots.push(vec![vec![], vec![(k + 1, t.to_vec())]]);
                }
            });
        }
        slots
    }

    fn is_ramsey(&self) -> bool {
        self.base.is_ramsey()
    }

    fn restricted_extensions(&self, s : &Structure, pos : usize, _first_only : &dyn Fn(&[usize]) -> bool) -> Vec<Structure> {
        self.all_extensions(s, pos)
    }

    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        let all = self.all_extensions(s, pos);
        (!all.is_empty()).then(|| all[rng.below(all.len())].clone())
    }
}

/// The extensions of `s` by a new point at `pos`, by brute force over the
/// slots, as the default method of the trait computes them.
fn brute_extensions(theory : &dyn Theory, s : &Structure, pos : usize) -> Vec<Structure> {
    let base = s.with_new_point(pos);
    let slots = theory.slots(&base, pos);
    let mut out = Vec::new();
    let mut choice = vec![0usize; slots.len()];
    loop {
        let mut candidate = base.clone();
        for (slot, &c) in slots.iter().zip(&choice) {
            for (r, tuple) in &slot[c] {
                candidate.set(*r, tuple, true);
            }
        }
        if theory.admits(&candidate) {
            out.push(candidate);
        }
        let mut i = 0;
        loop {
            if i == slots.len() {
                return out;
            }
            choice[i] += 1;
            if choice[i] < slots[i].len() {
                break;
            }
            choice[i] = 0;
            i += 1;
        }
    }
}

fn theory_by_name(name : &str) -> Box<dyn Theory> {
    match name {
        "ce" => Box::new(NestedConvex(1)),
        "nested" => Box::new(NestedConvex(2)),
        "nested3" => Box::new(NestedConvex(3)),
        "crel" => Box::new(CRelation),
        "oe" => Box::new(OrderedEquivalence),
        "fc2" => Box::new(FiniteClasses(2)),
        "fc3" => Box::new(FiniteClasses(3)),
        "ord" => Box::new(Ord),
        "paired" => Box::new(PairedOrder),
        "ceo" => Box::new(ConvexWithOrder),
        "ceo2" => Box::new(WithOrder::new(Box::new(WithOrder::new(Box::new(NestedConvex(1)))))),
        "crelo" => Box::new(WithOrder::new(Box::new(CRelation))),
        "nestedo" => Box::new(WithOrder::new(Box::new(NestedConvex(2)))),
        "ceq" => Box::new(BlowUp::new(Box::new(NestedConvex(1)))),
        "crelq" => Box::new(BlowUp::new(Box::new(CRelation))),
        "pairedq" => Box::new(BlowUp::new(Box::new(PairedOrder))),
        "ordq" => Box::new(BlowUp::new(Box::new(Ord))),
        "grid" => Box::new(Grid),
        "gridq" => Box::new(BlowUp::new(Box::new(Grid))),
        _ => panic!("unknown theory {name}"),
    }
}

// ---------------------------------------------------------------------------
// Pair types, relations, sorts and G-maps
// ---------------------------------------------------------------------------

type Key = (Structure, u32, u32);

/// The orbit of a pair (a, a'): the structure on the points of both tuples,
/// and the positions of the entries of a and of a' in it.
#[derive(Clone, Debug)]
struct PairType {
    u : Structure,
    first : Vec<usize>,
    second : Vec<usize>,
}

/// A G-map from the orbit `source` to a sort O/~: its graph, a set of pair
/// types of (O, source), and one pair type `rep` in the graph with the
/// fewest points.
#[derive(Clone, Debug)]
struct Map {
    source : usize,
    graph : BTreeSet<usize>,
    rep : usize,
}

/// A sort O/~ with its G-maps J_d(O/~).
#[derive(Clone, Debug)]
struct Sort {
    orbit : usize,
    relation : BTreeSet<usize>,
    maps : Vec<Map>,
}

struct Catalog<'a> {
    theory : &'a dyn Theory,
    d : usize,
    orbits : Vec<Structure>,
    pairs : HashMap<(usize, usize), Vec<PairType>>,
    index : HashMap<(usize, usize), HashMap<Key, usize>>,
    cache : HashMap<(usize, usize, usize, usize, usize), Vec<usize>>,
}

fn mark(points : &[usize], tuple : &[usize]) -> u32 {
    points.iter().enumerate().filter(|(_, p)| tuple.contains(p)).fold(0u32, |m, (i, _)| m | (1 << i))
}

impl<'a> Catalog<'a> {
    fn new(theory : &'a dyn Theory, d : usize) -> Self {
        let orbits = types(theory, d);
        let mut pairs = HashMap::new();
        let mut index = HashMap::new();
        for o1 in 0..orbits.len() {
            for o2 in 0..orbits.len() {
                let mut list = Vec::new();
                let mut map = HashMap::new();
                for joint in joint_types(theory, &orbits[o1], &orbits[o2]) {
                    let key = (joint.u.clone(), mask_of(&joint.s_points), mask_of(&joint.b_points));
                    map.insert(key, list.len());
                    list.push(PairType { u : joint.u, first : joint.s_points, second : joint.b_points });
                }
                pairs.insert((o1, o2), list);
                index.insert((o1, o2), map);
            }
        }
        Catalog { theory, d, orbits, pairs, index, cache : HashMap::new() }
    }

    fn orbit_of(&self, p : &Structure) -> usize {
        self.orbits.iter().position(|q| q == p).expect("an orbit of d-sets")
    }

    /// The pair type of (a, b) in the structure y: (orbit of a, orbit of b,
    /// index).
    fn type_of(&self, y : &Structure, a : &[usize], b : &[usize]) -> (usize, usize, usize) {
        let mut points : Vec<usize> = a.iter().chain(b).copied().collect();
        points.sort();
        points.dedup();
        let o1 = self.orbit_of(&y.induced(a));
        let o2 = self.orbit_of(&y.induced(b));
        let key = (y.induced(&points), mark(&points, a), mark(&points, b));
        (o1, o2, self.index[&(o1, o2)][&key])
    }

    fn identity(&self, o : usize) -> usize {
        self.pairs[&(o, o)].iter().position(|p| p.first == p.second).expect("the identity")
    }

    fn converse(&self, o1 : usize, o2 : usize, t : usize) -> usize {
        let p = &self.pairs[&(o1, o2)][t];
        self.index[&(o2, o1)][&(p.u.clone(), mask_of(&p.second), mask_of(&p.first))]
    }

    /// The pair types of the pairs (a, c) with (a, b) of type t12 and (b, c)
    /// of type t23 for some b.
    fn compose_uncached(&self, o1 : usize, o2 : usize, o3 : usize, t12 : usize, t23 : usize) -> Vec<usize> {
        let d = self.d;
        let p12 = &self.pairs[&(o1, o2)][t12];
        let p23 = &self.pairs[&(o2, o3)][t23];
        let mut found : BTreeSet<usize> = BTreeSet::new();
        let same_middle = |sp : &[usize], bp : &[usize]| (0..d).all(|t| sp[p12.second[t]] == bp[p23.first[t]]);
        for j in 0..=p23.u.size() - d {
            search_joint_types_where(self.theory, &p12.u, &p23.u, j, false, &same_middle, &mut |joint| {
                let a : Vec<usize> = p12.first.iter().map(|&x| joint.s_points[x]).collect();
                let c : Vec<usize> = p23.second.iter().map(|&x| joint.b_points[x]).collect();
                let (_, _, t) = self.type_of(&joint.u, &a, &c);
                found.insert(t);
                true
            });
        }
        found.into_iter().collect()
    }

    fn compose(&mut self, o1 : usize, o2 : usize, o3 : usize, t12 : usize, t23 : usize) -> Vec<usize> {
        let key = (o1, o2, o3, t12, t23);
        if let Some(known) = self.cache.get(&key) {
            return known.clone();
        }
        let result = self.compose_uncached(o1, o2, o3, t12, t23);
        self.cache.insert(key, result.clone());
        result
    }

    fn compose_sets(&mut self, o1 : usize, o2 : usize, o3 : usize, r12 : &BTreeSet<usize>, r23 : &BTreeSet<usize>) -> BTreeSet<usize> {
        let mut out = BTreeSet::new();
        for &a in r12 {
            for &b in r23 {
                out.extend(self.compose(o1, o2, o3, a, b));
            }
        }
        out
    }

    /// The smallest invariant equivalence relation on the orbit o that
    /// contains the given pair types.
    fn closure(&mut self, o : usize, generators : &BTreeSet<usize>) -> BTreeSet<usize> {
        let n = self.pairs[&(o, o)].len();
        let mut relation = generators.clone();
        relation.insert(self.identity(o));
        for &i in generators {
            relation.insert(self.converse(o, o, i));
        }
        let mut done : BTreeSet<(usize, usize)> = BTreeSet::new();
        loop {
            if relation.len() == n {
                return relation;
            }
            let pair = relation.iter().flat_map(|&i| relation.iter().map(move |&k| (i, k))).find(|pair| !done.contains(pair));
            let Some((i, k)) = pair else {
                return relation;
            };
            done.insert((i, k));
            for x in self.compose(o, o, o, i, k) {
                relation.insert(x);
                let c = self.converse(o, o, x);
                relation.insert(c);
            }
        }
    }

    /// All invariant equivalence relations on the orbit o. Every such
    /// relation is the join of the relations generated by its pair types.
    fn all_relations(&mut self, o : usize) -> Vec<BTreeSet<usize>> {
        let n = self.pairs[&(o, o)].len();
        let mut relations : Vec<BTreeSet<usize>> = Vec::new();
        for t in 0..n {
            let r = self.closure(o, &BTreeSet::from([t]));
            if !relations.contains(&r) {
                relations.push(r);
            }
        }
        let mut first = 0;
        while first < relations.len() {
            for second in 0..first {
                let union : BTreeSet<usize> = relations[first].union(&relations[second]).copied().collect();
                let join = self.closure(o, &union);
                if !relations.contains(&join) {
                    relations.push(join);
                }
            }
            first += 1;
        }
        relations.sort_by_key(|r| r.len());
        relations
    }

    /// All sorts O/~ with their G-maps from orbits of d-sets.
    fn sorts(&mut self) -> Vec<Sort> {
        let mut out = Vec::new();
        for o in 0..self.orbits.len() {
            for relation in self.all_relations(o) {
                let mut maps : Vec<Map> = Vec::new();
                for o2 in 0..self.orbits.len() {
                    for t in 0..self.pairs[&(o, o2)].len() {
                        let back = self.converse(o, o2, t);
                        let fibre = self.compose(o, o2, o, t, back);
                        if !fibre.iter().all(|x| relation.contains(x)) {
                            continue;
                        }
                        let graph = self.compose_sets(o, o, o2, &relation, &BTreeSet::from([t]));
                        if maps.iter().any(|m| m.source == o2 && m.graph == graph) {
                            continue;
                        }
                        let rep = *graph.iter().min_by_key(|&&x| self.pairs[&(o, o2)][x].u.size()).unwrap();
                        maps.push(Map { source : o2, graph, rep });
                    }
                }
                out.push(Sort { orbit : o, relation, maps });
            }
        }
        out
    }

    /// An extension y of x that contains a tuple a of the orbit o with (a, a2)
    /// of the pair type `rep` of (o, o2). It returns y, the points of the copy
    /// of x in y, and the points of a.
    fn representative(&self, x : &Structure, a2 : &[usize], o : usize, o2 : usize, rep : usize) -> (Structure, Vec<usize>, Vec<usize>) {
        let d = self.d;
        let p = &self.pairs[&(o, o2)][rep];
        let mut result = None;
        let accept = |sp : &[usize], bp : &[usize]| (0..d).all(|i| sp[a2[i]] == bp[p.second[i]]);
        // First the amalgams in which the points of a outside a2 are new
        // points (they exist under strong amalgamation); for a structure with
        // algebraicity, also amalgams that identify some of them with points
        // of x. Every amalgam gives a tuple a with (a, a2) of type `rep`.
        for j in (0..=p.u.size() - d).rev() {
            search_joint_types_where(self.theory, x, &p.u, j, false, &accept, &mut |joint| {
                let a : Vec<usize> = p.first.iter().map(|&q| joint.b_points[q]).collect();
                result = Some((joint.u.clone(), joint.s_points.clone(), a));
                false
            });
            if result.is_some() {
                break;
            }
        }
        result.expect("amalgamation gives a representative")
    }

    /// For the imaginary [a] of the sort (a a tuple of y, of the orbit of the
    /// sort), and for each map of the sort: the d-sets b of x (as masks over
    /// the points of x) that the map sends to [a].
    fn fibres(&self, sort : &Sort, y : &Structure, a : &[usize], x : &Structure, x_points : &[usize]) -> Vec<Vec<PointSet>> {
        let mut out = vec![Vec::new(); sort.maps.len()];
        for b in subsets(x.size(), self.d) {
            let ob = self.orbit_of(&x.induced_mask(b));
            if !sort.maps.iter().any(|m| m.source == ob) {
                continue;
            }
            let bp : Vec<usize> = points_of(b).iter().map(|&i| x_points[i]).collect();
            let (_, _, t) = self.type_of(y, a, &bp);
            for (k, m) in sort.maps.iter().enumerate() {
                if m.source == ob && m.graph.contains(&t) {
                    out[k].push(b);
                }
            }
        }
        out
    }

    /// For the structure x: for every sort, the list of (a', fibres) over the
    /// maps m of the sort and the d-sets a' of x in the source of m. Each entry
    /// gives the imaginary local coefficient at m(a') as a linear function of
    /// a vector on x.
    fn table(&self, sorts : &[Sort], x : &Structure) -> Vec<Vec<(PointSet, Vec<Vec<PointSet>>)>> {
        let d = self.d;
        let mut out = Vec::new();
        for sort in sorts {
            let mut entries = Vec::new();
            for m in &sort.maps {
                for a2 in subsets(x.size(), d) {
                    if self.orbit_of(&x.induced_mask(a2)) != m.source {
                        continue;
                    }
                    let (y, xp, a) = self.representative(x, &points_of(a2), sort.orbit, m.source, m.rep);
                    entries.push((a2, self.fibres(sort, &y, &a, x, &xp)));
                }
            }
            out.push(entries);
        }
        out
    }
}

type Table = Vec<Vec<(PointSet, Vec<Vec<PointSet>>)>>;

/// The tables of the structures that occur, computed once.
struct Tables<'a, 'b> {
    catalog : &'b Catalog<'a>,
    sorts : &'b [Sort],
    known : Mutex<HashMap<Structure, std::sync::Arc<Table>>>,
}

impl<'a, 'b> Tables<'a, 'b> {
    fn get(&self, x : &Structure) -> std::sync::Arc<Table> {
        if let Some(t) = self.known.lock().unwrap().get(x) {
            return t.clone();
        }
        let t = std::sync::Arc::new(self.catalog.table(self.sorts, x));
        self.known.lock().unwrap().insert(x.clone(), t.clone());
        t
    }
}

/// The spaces E_(O/~) of the subspace generated by the generators.
fn coefficient_spaces<F : Field>(tables : &Tables, generators : &[Generator<F>]) -> Vec<Echelon<F>> {
    let mut spaces : Vec<Echelon<F>> = tables.sorts.iter().map(|s| Echelon::new(s.maps.len())).collect();
    for g in generators {
        let table = tables.get(&g.support);
        let value = |b : PointSet| g.coefficients.iter().find(|(s, _)| *s == b).map_or(F::zero(), |(_, v)| v.clone());
        for (k, entries) in table.iter().enumerate() {
            for (a2, fibres) in entries {
                if value(*a2).is_zero() {
                    continue;
                }
                let vector : Vec<F> = fibres.iter().map(|bs| bs.iter().fold(F::zero(), |sum, &b| sum.add(&value(b)))).collect();
                spaces[k].insert(vector);
            }
        }
    }
    spaces
}

/// A basis of W^eq ∩ V_S. The coordinates are the d-sets of S in the order of
/// `subsets`.
fn imaginary_closure<F : Field>(tables : &Tables, spaces : &[Echelon<F>], s : &Structure) -> Vec<Vec<F>> {
    let d = tables.catalog.d;
    let columns = subsets(s.size(), d);
    let position : HashMap<PointSet, usize> = columns.iter().enumerate().map(|(i, &b)| (b, i)).collect();
    let table = tables.get(s);
    let mut rows : Vec<Vec<F>> = Vec::new();
    for (k, entries) in table.iter().enumerate() {
        let width = tables.sorts[k].maps.len();
        let functions = nullspace(spaces[k].rows(), width);
        if functions.is_empty() {
            continue;
        }
        for (_, fibres) in entries {
            for lambda in &functions {
                let mut row = vec![F::zero(); columns.len()];
                for (j, bs) in fibres.iter().enumerate() {
                    if lambda[j].is_zero() {
                        continue;
                    }
                    for b in bs {
                        row[position[b]] = row[position[b]].add(&lambda[j]);
                    }
                }
                if row.iter().any(|x| !x.is_zero()) {
                    rows.push(row);
                }
            }
        }
    }
    let independent = span(&rows, columns.len());
    nullspace(independent.rows(), columns.len())
}

// ---------------------------------------------------------------------------
// Printing the sorts
// ---------------------------------------------------------------------------

/// Names of features of a pair type (a, a') of tuples of one orbit, for the
/// structures with equivalence relations: "x_i" (same i-th entry) and "[x_i]_r"
/// (i-th entries related by relation r or equal).
fn features(theory_name : &str, p : &PairType, d : usize) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let arities = p.u.arities().to_vec();
    // The relations that are not equivalence relations on points: the generic
    // orders, and the lifted pairs of `pairedq` (treated below).
    let skip = |r : usize| match theory_name {
        "ceo" | "crelo" => r == 1,
        "nestedo" => r == 2,
        "ceo2" => r == 1 || r == 2,
        "pairedq" => r == 2,
        "grid" => r == 1,
        "gridq" => r == 1 || r == 2,
        _ => false,
    };
    for i in 0..d {
        let (a, b) = (p.first[i], p.second[i]);
        out.push((format!("x{}", i + 1), a == b));
        if theory_name == "crel" || theory_name == "crelo" {
            continue;
        }
        // The binary relations that are equivalence relations: E (ce, oe,
        // fc2, fc3, ceo, ceq, crelq, pairedq), E_1 and E_2 (nested, ceq), the
        // pairs (paired).
        let binary : Vec<usize> = (0..arities.len()).filter(|&r| arities[r] == 2 && !skip(r)).collect();
        for &r in &binary {
            out.push((format!("[x{}]{}", i + 1, if binary.len() > 1 { (r + 1).to_string() } else { String::new() }), a == b || p.u.holds(r, &[a, b])));
        }
        if theory_name == "grid" {
            // Same column (or equal).
            out.push((format!("|x{}|", i + 1), !p.u.holds(1, &[a, b]) && !p.u.holds(1, &[b, a])));
        }
        if theory_name == "gridq" {
            // Same row of classes, same column of classes (or same class).
            out.push((format!("row(x{})", i + 1), a == b || p.u.holds(0, &[a, b]) || p.u.holds(1, &[a, b])));
            out.push((format!("col(x{})", i + 1), !p.u.holds(2, &[a, b]) && !p.u.holds(2, &[b, a])));
        }
        if theory_name == "pairedq" {
            // Same class or partner classes.
            out.push((format!("<x{}>", i + 1), a == b || p.u.holds(0, &[a, b]) || p.u.holds(2, &[a, b])));
        }
    }
    if (theory_name == "crel" || theory_name == "crelo") && d == 2 {
        // The meet of the two entries: same meet if the clusters agree.
        let ca = CRelation::cluster(&p.u, p.first[0], p.first[1]);
        let cb = CRelation::cluster(&p.u, p.second[0], p.second[1]);
        out.push(("meet".to_string(), ca == cb));
    }
    if theory_name == "crelq" && d == 2 {
        // The meet of the classes of the two entries (the class itself if
        // the entries are in one class): compare the sets of points below it.
        let cluster = |x : usize, y : usize| -> u32 {
            let u = &p.u;
            let n = u.size();
            let same = |s : usize, t : usize| s == t || u.holds(0, &[s, t]);
            if same(x, y) {
                return (0..n).filter(|&z| same(z, x)).fold(0, |m, z| m | (1 << z));
            }
            (0..n).filter(|&z| same(z, x) || same(z, y) || !u.holds(1, &[z, x, y])).fold(0, |m, z| m | (1 << z))
        };
        out.push(("meet".to_string(), cluster(p.first[0], p.first[1]) == cluster(p.second[0], p.second[1])));
    }
    out
}

fn print_sorts(theory_name : &str, d : usize) {
    let theory = theory_by_name(theory_name);
    let mut catalog = Catalog::new(theory.as_ref(), d);
    let sorts = catalog.sorts();
    println!("{} , d = {}: {} orbits of d-sets", theory.name(), d, catalog.orbits.len());
    for (o, p) in catalog.orbits.iter().enumerate() {
        println!("  orbit {o}: {p:?}; {} pair types (orbitals)", catalog.pairs[&(o, o)].len());
    }
    for (k, sort) in sorts.iter().enumerate() {
        let o = sort.orbit;
        // The features that hold for all pair types of the relation, and
        // whether the relation is the set of all pair types with these
        // features.
        let list = &catalog.pairs[&(o, o)];
        let names : Vec<String> = features(theory_name, &list[0], d).into_iter().map(|(n, _)| n).collect();
        let common : Vec<usize> = (0..names.len()).filter(|&f| sort.relation.iter().all(|&t| features(theory_name, &list[t], d)[f].1)).collect();
        let defined : BTreeSet<usize> = (0..list.len()).filter(|&t| common.iter().all(|&f| features(theory_name, &list[t], d)[f].1)).collect();
        let name : Vec<String> = common.iter().map(|&f| names[f].clone()).collect();
        let exact = defined == sort.relation;
        let sources : Vec<String> = sort.maps.iter().map(|m| format!("O{}({} types)", m.source, m.graph.len())).collect();
        println!("  sort {k}: orbit {o}, relation with {} orbitals, keeps {{{}}}{}; |J| = {}: {}", sort.relation.len(), name.join(", "), if exact { "" } else { " (NOT described by these features)" }, sort.maps.len(), sources.join(" "));
    }
}

// ---------------------------------------------------------------------------
// Instances
// ---------------------------------------------------------------------------

#[derive(Default, Debug, Clone)]
struct Counts {
    instances : usize,
    eq_proper : usize,
    exact_windows : usize,
    exact_evans : usize,
    counter : usize,
    undecided : usize,
    hat_counter : usize,
}

/// The outcome of one instance.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Outcome {
    ExactWindows,
    ExactEvans,
    Counterexample,
    Undecided,
}

fn test_instance<F : Field>(theory : &dyn Theory, tables : &Tables, g : &Generator<F>, s : &Structure, seed : u64, limit : usize) -> (bool, Outcome, bool, usize, usize, usize) {
    let d = tables.catalog.d;
    let width = subsets(s.size(), d).len();
    let generators = vec![g.clone()];
    let spaces = coefficient_spaces(tables, &generators);
    let eq = imaginary_closure(tables, &spaces, s);
    let hat = local_side(&local_data(&generators, d, true), s);
    let hat_span = span(&hat, width);
    for v in &eq {
        assert!(hat_span.contains(v), "W^eq ∩ V_S is not contained in Ŵ ∩ V_S");
    }
    let eq_span = span(&eq, width);
    let proper = eq.len() < hat.len();
    let mut rng = Rng::new(seed);
    let all : Vec<usize> = (0..s.size()).collect();
    let mut certified : Echelon<F> = Echelon::new(width);
    let add = |vectors : Vec<Vec<F>>, certified : &mut Echelon<F>| {
        for v in vectors {
            assert!(eq_span.contains(&v), "a combination of translates is outside W^eq ∩ V_S");
            certified.insert(v);
        }
    };
    add(window_trace(s, &all, &generators, d), &mut certified);
    for extra in [2, 3, 4, 6, 8] {
        for _ in 0..4 {
            if certified.rank() == eq.len() {
                break;
            }
            let (u, s_points) = random_window(theory, s, extra, &mut rng);
            add(window_trace(&u, &s_points, &generators, d), &mut certified);
        }
    }
    if certified.rank() == eq.len() {
        return (proper, Outcome::ExactWindows, proper, eq.len(), hat.len(), certified.rank());
    }
    let mut omega : OmegaSpan<F> = OmegaSpan::new(theory, s, d);
    let complete = omega.add_joint_types(&generators, false, None, limit);
    let basis = omega.basis();
    for v in &basis {
        assert!(eq_span.contains(v), "the bound of Evans is outside W^eq ∩ V_S");
    }
    let hat_counter = complete && basis.len() < hat.len();
    if complete && basis.len() < eq.len() {
        return (proper, Outcome::Counterexample, hat_counter, eq.len(), hat.len(), basis.len());
    }
    if theory.is_ramsey() && complete && basis.len() == eq.len() {
        return (proper, Outcome::ExactEvans, proper, eq.len(), hat.len(), basis.len());
    }
    (proper, Outcome::Undecided, hat_counter, eq.len(), hat.len(), certified.rank())
}

fn describe<F : Field>(g : &Generator<F>, s : &Structure) -> String {
    format!("generator on {:?}, coefficients {:?}; S = {:?}", g.support, g.coefficients.iter().map(|(a, x)| (points_of(*a), x.to_string())).collect::<Vec<_>>(), s)
}

fn run_instances<F : Field>(theory : &dyn Theory, d : usize, generators : Vec<Generator<F>>, max_s : usize, seed : u64, limit : usize, label : &str) {
    let start = std::time::Instant::now();
    let mut catalog = Catalog::new(theory, d);
    let sorts = catalog.sorts();
    let tables = Tables { catalog : &catalog, sorts : &sorts, known : Mutex::new(HashMap::new()) };
    let structures : Vec<Structure> = (d..=max_s).flat_map(|k| types(theory, k)).collect();
    let jobs : Vec<(usize, usize)> = (0..generators.len()).flat_map(|i| (0..structures.len()).map(move |j| (i, j))).collect();
    let results : Vec<(usize, usize, (bool, Outcome, bool, usize, usize, usize))> = jobs
        .par_iter()
        .map(|&(i, j)| {
            let r = test_instance(theory, &tables, &generators[i], &structures[j], seed ^ ((i as u64) << 20) ^ (j as u64), limit);
            (i, j, r)
        })
        .collect();
    let mut counts = Counts::default();
    let mut first_counter : Option<String> = None;
    let mut first_undecided : Option<String> = None;
    let mut first_proper : Option<String> = None;
    for (i, j, (proper, outcome, hat_counter, eq, hat, lower)) in results {
        counts.instances += 1;
        counts.eq_proper += usize::from(proper);
        counts.hat_counter += usize::from(hat_counter);
        match outcome {
            Outcome::ExactWindows => counts.exact_windows += 1,
            Outcome::ExactEvans => counts.exact_evans += 1,
            Outcome::Counterexample => {
                counts.counter += 1;
                if first_counter.is_none() {
                    first_counter = Some(format!("{} (dim W^eq ∩ V_S = {eq}, dim Ŵ ∩ V_S = {hat}, Evans bound {lower})", describe(&generators[i], &structures[j])));
                }
            }
            Outcome::Undecided => {
                counts.undecided += 1;
                if first_undecided.is_none() {
                    first_undecided = Some(format!("{} (dim W^eq ∩ V_S = {eq}, lower bound {lower})", describe(&generators[i], &structures[j])));
                }
            }
        }
        if proper && first_proper.is_none() {
            first_proper = Some(format!("{} (dim W^eq ∩ V_S = {eq}, dim Ŵ ∩ V_S = {hat})", describe(&generators[i], &structures[j])));
        }
    }
    println!(
        "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {:.1} |",
        theory.name(),
        d,
        F::field_name(),
        label,
        counts.instances,
        counts.eq_proper,
        counts.exact_windows + counts.exact_evans,
        counts.counter,
        counts.undecided,
        counts.hat_counter,
        start.elapsed().as_secs_f64()
    );
    if std::env::var("VERBOSE").is_ok() {
        println!("  windows: {}, Evans: {}", counts.exact_windows, counts.exact_evans);
        if let Some(t) = first_proper {
            println!("  first instance with W^eq ∩ V_S < Ŵ ∩ V_S: {t}");
        }
    }
    if let Some(t) = first_counter {
        println!("  first counterexample to W = W^eq: {t}");
    }
    if let Some(t) = first_undecided {
        println!("  first undecided instance: {t}");
    }
}

fn run_field<F : Field>(theory : &dyn Theory, d : usize, max_k : usize, max_s : usize, seed : u64, limit : usize, sample : Option<usize>) {
    let generators : Vec<Generator<F>> = match sample {
        None => (1..=max_k).flat_map(|k| all_generators::<F>(theory, d, k)).collect(),
        Some(count) => {
            let mut rng = Rng::new(seed);
            (0..count).map(|_| random_generator::<F>(theory, d, max_k, &mut rng)).filter(|g| !g.is_zero()).collect()
        }
    };
    let label = match sample {
        None => format!("all, <= {max_k} points; S <= {max_s} points"),
        Some(c) => format!("{c} random, {max_k} points; S <= {max_s} points"),
    };
    run_instances(theory, d, generators, max_s, seed, limit, &label);
}

fn header() {
    println!("| structure | d | field | generators; S | instances | W^eq < Ŵ | W = W^eq | W ≠ W^eq proved | undecided | W ≠ Ŵ proved | seconds |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|");
}

// ---------------------------------------------------------------------------
// Checks
// ---------------------------------------------------------------------------

fn check() {
    let names : Vec<String> = match std::env::var("THEORIES") {
        Ok(list) => list.split(',').map(|s| s.to_string()).collect(),
        Err(_) => ["ce", "nested", "crel", "fc3", "ceo"].iter().map(|s| s.to_string()).collect(),
    };
    let theories : Vec<(&str, Box<dyn Theory>)> = names.iter().map(|n| (n.as_str(), theory_by_name(n))).collect();
    for (name, theory) in &theories {
        // The direct construction of the extensions agrees with the brute
        // force over the slots (for the blow-ups only on small structures,
        // since their slots are many).
        let mut agree = true;
        let brute_max = if name.ends_with('q') { 2 } else { 4 };
        for size in 0..=brute_max {
            for s in types(theory.as_ref(), size) {
                for pos in 0..=size {
                    let mut a = theory.extensions(&s, pos);
                    let mut b = brute_extensions(theory.as_ref(), &s, pos);
                    a.sort();
                    b.sort();
                    if a != b {
                        agree = false;
                    }
                }
            }
        }
        let counts : Vec<usize> = (1..=6).map(|k| types(theory.as_ref(), k).len()).collect();
        let a = check_one_point_amalgamation(theory.as_ref(), 4);
        println!("{name}: extensions agree with brute force: {agree}; hereditary: {}; amalgamation: {}; strong amalgamation: {}; structures with 1..6 points: {counts:?}", check_hereditary(theory.as_ref(), 6), a.amalgamation, a.strong);
    }
}

/// The structure (Q, E, <) on points with the given class labels.
fn with_classes(labels : &[usize]) -> Structure {
    let mut s = Structure::discrete(&[2], labels.len());
    for a in 0..labels.len() {
        for b in 0..labels.len() {
            if a != b && labels[a] == labels[b] {
                s.set(0, &[a, b], true);
            }
        }
    }
    s
}

/// The instance of [11c], Proposition 8.6, for (Q, E, <) with infinitely many
/// classes and d = 2 over F_2: the generator g = (x, y) + (y', x) + (x, w) +
/// (w', x) with y' < w' < x < y < w, y' and y in one class, w' and w in one
/// class, x in a third class; S = {q0 < q1 < q2} with q0, q2 in one class;
/// v = (q1, q2) + (q0, q1). The program computes W^eq ∩ V_S with its own
/// sorts and tests whether v lies in it, in the windows and in the bound of
/// Evans (an upper bound for this structure, which is not Ramsey).
fn oe_instance() {
    let theory = OrderedEquivalence;
    let d = 2;
    let mut catalog = Catalog::new(&theory, d);
    let sorts = catalog.sorts();
    let tables = Tables { catalog : &catalog, sorts : &sorts, known : Mutex::new(HashMap::new()) };
    let x = with_classes(&[0, 1, 2, 0, 1]);
    let pair = |a : usize, b : usize| -> PointSet { mask_of(&[a, b]) };
    let g = Generator::new(&x, &[(pair(2, 3), F2::one()), (pair(0, 2), F2::one()), (pair(2, 4), F2::one()), (pair(1, 2), F2::one())]);
    let s = with_classes(&[0, 1, 0]);
    let columns = subsets(3, 2);
    let mut v = vec![F2::zero(); columns.len()];
    for set in [pair(1, 2), pair(0, 1)] {
        v[columns.iter().position(|c| *c == set).unwrap()] = F2::one();
    }
    let generators = vec![g];
    let spaces = coefficient_spaces(&tables, &generators);
    let eq = imaginary_closure(&tables, &spaces, &s);
    let eq_span = span(&eq, columns.len());
    let hat = local_side(&local_data(&generators, d, true), &s);
    println!("[11c], Proposition 8.6: dim Ŵ ∩ V_S = {}, dim W^eq ∩ V_S = {}, v in W^eq ∩ V_S: {}", hat.len(), eq.len(), eq_span.contains(&v));
    let mut rng = Rng::new(5);
    let mut certified : Echelon<F2> = Echelon::new(columns.len());
    for extra in [2, 4, 6, 8, 10, 12] {
        for _ in 0..20 {
            let (u, s_points) = random_window(&theory, &s, extra, &mut rng);
            for row in window_trace(&u, &s_points, &generators, d) {
                certified.insert(row);
            }
        }
    }
    let mut omega : OmegaSpan<F2> = OmegaSpan::new(&theory, &s, d);
    let complete = omega.add_joint_types(&generators, false, None, 5_000_000);
    let bound = span(&omega.basis(), columns.len());
    println!("windows: dim {} , v certified: {}; Evans bound (complete: {complete}): dim {}, v in it: {}", certified.rank(), certified.contains(&v), bound.rank(), bound.contains(&v));
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("check") => check(),
        Some("oe-instance") => oe_instance(),
        Some("sorts") => {
            let d : usize = args[3].parse().unwrap();
            print_sorts(&args[2], d);
        }
        Some(command @ ("run" | "sample")) => {
            let theory = theory_by_name(&args[2]);
            let d : usize = args[3].parse().unwrap();
            let field : usize = args[4].parse().unwrap();
            let max_k : usize = args[5].parse().unwrap();
            let max_s : usize = args[6].parse().unwrap();
            let (sample, rest) = if command == "sample" { (Some(args[7].parse::<usize>().unwrap()), 8) } else { (None, 7) };
            let seed : u64 = args.get(rest).map_or(1, |x| x.parse().unwrap());
            let limit : usize = args.get(rest + 1).map_or(5_000_000, |x| x.parse().unwrap());
            header();
            match field {
                2 => run_field::<F2>(theory.as_ref(), d, max_k, max_s, seed, limit, sample),
                3 => run_field::<F3>(theory.as_ref(), d, max_k, max_s, seed, limit, sample),
                5 => run_field::<F5>(theory.as_ref(), d, max_k, max_s, seed, limit, sample),
                _ => panic!("field 2, 3 or 5"),
            }
        }
        _ => {
            println!("usage: imaginaries_tests check | sorts THEORY D | run THEORY D FIELD K S [SEED] [LIMIT] | sample THEORY D FIELD K S COUNT [SEED] [LIMIT]");
        }
    }
}
