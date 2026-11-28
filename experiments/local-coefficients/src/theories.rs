//! The theories of the experiment.
//!
//! Each theory gives the age of a homogeneous structure with a linear order.
//! The relation `<` is the order of the points and is not stored.

use crate::field::Rng;
use crate::structure::Structure;
use crate::theory::{Slot, Theory};

/// Whether the binary relation `r` holds for no pair (a, a).
fn irreflexive(s : &Structure, r : usize) -> bool {
    (0..s.size()).all(|a| !s.holds(r, &[a, a]))
}

/// Whether the binary relation `r` is symmetric.
fn symmetric(s : &Structure, r : usize) -> bool {
    let n = s.size();
    (0..n).all(|a| (0..a).all(|b| s.holds(r, &[a, b]) == s.holds(r, &[b, a])))
}

/// Whether R(a, b) and R(b, c) imply R(a, c) for distinct a, b, c.
fn transitive_on_distinct(s : &Structure, r : usize) -> bool {
    let n = s.size();
    for a in 0..n {
        for b in 0..n {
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

/// Whether exactly one of R(a, b) and R(b, a) holds for all distinct a, b.
fn one_direction(s : &Structure, r : usize) -> bool {
    let n = s.size();
    (0..n).all(|a| (0..a).all(|b| s.holds(r, &[a, b]) != s.holds(r, &[b, a])))
}

/// The slot "the pair {p, q} is in the symmetric relation r, or not".
fn symmetric_slot(r : usize, p : usize, q : usize) -> Slot {
    vec![vec![], vec![(r, vec![p, q]), (r, vec![q, p])]]
}

/// The slot "R(p, q) or R(q, p)".
fn direction_slot(r : usize, p : usize, q : usize) -> Slot {
    vec![vec![(r, vec![p, q])], vec![(r, vec![q, p])]]
}

/// The old points of a structure with the new point `p`.
fn old_points(s : &Structure, p : usize) -> impl Iterator<Item = usize> {
    (0..s.size()).filter(move |&q| q != p)
}

/// The dense linear order (Q, <): entry 2 of the table. No relation besides `<`.
pub struct Ord;

impl Theory for Ord {
    fn name(&self) -> &'static str {
        "Ord"
    }

    fn arities(&self) -> Vec<usize> {
        vec![]
    }

    fn admits(&self, _ : &Structure) -> bool {
        true
    }

    fn slots(&self, _ : &Structure, _ : usize) -> Vec<Slot> {
        vec![]
    }

    /// By the theorem of Ramsey.
    fn is_ramsey(&self) -> bool {
        true
    }
}

/// The random ordered graph: entry 28. The relation E is a graph.
pub struct OrderedGraph;

impl Theory for OrderedGraph {
    fn name(&self) -> &'static str {
        "random ordered graph"
    }

    fn arities(&self) -> Vec<usize> {
        vec![2]
    }

    fn admits(&self, s : &Structure) -> bool {
        irreflexive(s, 0) && symmetric(s, 0)
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        old_points(s, p).map(|q| symmetric_slot(0, p, q)).collect()
    }

    /// Nesetril and Rodl; see Kechris, Pestov and Todorcevic, Section 6.
    fn is_ramsey(&self) -> bool {
        true
    }
}

/// Whether the graph `r` has three pairwise adjacent points.
fn has_triangle(s : &Structure, r : usize) -> bool {
    let n = s.size();
    for a in 0..n {
        for b in 0..a {
            if !s.holds(r, &[a, b]) {
                continue;
            }
            for c in 0..b {
                if s.holds(r, &[a, c]) && s.holds(r, &[b, c]) {
                    return true;
                }
            }
        }
    }
    false
}

/// The random ordered graph with no triangle: entry 29 for n = 3.
pub struct OrderedTriangleFree;

impl Theory for OrderedTriangleFree {
    fn name(&self) -> &'static str {
        "random K_3-free ordered graph"
    }

    fn arities(&self) -> Vec<usize> {
        vec![2]
    }

    fn admits(&self, s : &Structure) -> bool {
        irreflexive(s, 0) && symmetric(s, 0) && !has_triangle(s, 0)
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        old_points(s, p).map(|q| symmetric_slot(0, p, q)).collect()
    }

    /// Nesetril and Rodl; see Kechris, Pestov and Todorcevic, Section 6.
    fn is_ramsey(&self) -> bool {
        true
    }

    /// The neighbours of the new point are an independent set: take the old
    /// points in a random order, and keep a point with probability 1/2 if it
    /// is adjacent to no point kept before.
    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        let mut out = s.with_new_point(pos);
        let mut order : Vec<usize> = old_points(&out, pos).collect();
        for i in (1..order.len()).rev() {
            order.swap(i, rng.below(i + 1));
        }
        let mut kept : Vec<usize> = Vec::new();
        for q in order {
            if rng.coin() && kept.iter().all(|&k| !out.holds(0, &[k, q])) {
                kept.push(q);
            }
        }
        for q in kept {
            out.set(0, &[pos, q], true);
            out.set(0, &[q, pos], true);
        }
        Some(out)
    }
}

/// The universal homogeneous permutation: entry 25. The relation R is a second
/// linear order.
pub struct TwoOrders;

impl Theory for TwoOrders {
    fn name(&self) -> &'static str {
        "universal permutation"
    }

    fn arities(&self) -> Vec<usize> {
        vec![2]
    }

    fn admits(&self, s : &Structure) -> bool {
        irreflexive(s, 0) && one_direction(s, 0) && transitive_on_distinct(s, 0)
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        old_points(s, p).map(|q| direction_slot(0, p, q)).collect()
    }

    /// The class of finite sets with two linear orders is a Ramsey class:
    /// J. Bottcher and J. Foniok, Ramsey properties of permutations,
    /// Electronic Journal of Combinatorics 20(1), 2013.
    fn is_ramsey(&self) -> bool {
        true
    }

    /// Put the new point at a random rank of the second order.
    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        let mut out = s.with_new_point(pos);
        let old : Vec<usize> = old_points(&out, pos).collect();
        // The rank of an old point: the number of old points below it in R.
        let rank = |q : usize| old.iter().filter(|&&x| x != q && out.holds(0, &[x, q])).count();
        let ranks : Vec<usize> = old.iter().map(|&q| rank(q)).collect();
        let cut = rng.below(old.len() + 1);
        for (&q, &r) in old.iter().zip(&ranks) {
            if r < cut {
                out.set(0, &[q, pos], true);
            } else {
                out.set(0, &[pos, q], true);
            }
        }
        Some(out)
    }
}

/// The generic tournament with a generic linear order. The relation T is a
/// tournament.
pub struct OrderedTournament;

impl Theory for OrderedTournament {
    fn name(&self) -> &'static str {
        "ordered generic tournament"
    }

    fn arities(&self) -> Vec<usize> {
        vec![2]
    }

    fn admits(&self, s : &Structure) -> bool {
        irreflexive(s, 0) && one_direction(s, 0)
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        old_points(s, p).map(|q| direction_slot(0, p, q)).collect()
    }

    /// Abramson and Harrington, Nesetril and Rodl; see Jasinski, Laflamme,
    /// Nguyen Van The and Woodrow, Section 2.
    fn is_ramsey(&self) -> bool {
        true
    }
}

/// The generic partial order with a generic linear extension. The relation P
/// is a partial order, and P(a, b) implies a < b.
pub struct PartialOrderWithExtension;

impl Theory for PartialOrderWithExtension {
    fn name(&self) -> &'static str {
        "partial order with a linear extension"
    }

    fn arities(&self) -> Vec<usize> {
        vec![2]
    }

    fn admits(&self, s : &Structure) -> bool {
        let n = s.size();
        let inside_order = (0..n).all(|a| (0..=a).all(|b| !s.holds(0, &[a, b])));
        inside_order && transitive_on_distinct(s, 0)
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        old_points(s, p).map(|q| vec![vec![], vec![(0, if q < p { vec![q, p] } else { vec![p, q] })]]).collect()
    }

    /// Paoli, Trotter and Walker; Nesetril and Rodl; see Jasinski, Laflamme,
    /// Nguyen Van The and Woodrow, Section 2.
    fn is_ramsey(&self) -> bool {
        true
    }

    /// Choose a random set of points below `pos`, and close it downwards:
    /// these are the points below the new point. The points above the new
    /// point must be above all of them; choose a random set of such points
    /// above `pos`, and close it upwards.
    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        let mut out = s.with_new_point(pos);
        let n = out.size();
        let mut below = vec![false; n];
        for q in 0..pos {
            if rng.coin() {
                below[q] = true;
            }
        }
        for q in 0..pos {
            if below[q] {
                for x in 0..q {
                    if out.holds(0, &[x, q]) {
                        below[x] = true;
                    }
                }
            }
        }
        let allowed = |r : usize| (0..pos).all(|q| !below[q] || out.holds(0, &[q, r]));
        let mut above = vec![false; n];
        for r in pos + 1..n {
            if allowed(r) && rng.coin() {
                above[r] = true;
            }
        }
        for r in pos + 1..n {
            if above[r] {
                for x in r + 1..n {
                    if out.holds(0, &[r, x]) {
                        above[x] = true;
                    }
                }
            }
        }
        for q in 0..pos {
            if below[q] {
                out.set(0, &[q, pos], true);
            }
        }
        for r in pos + 1..n {
            if above[r] {
                out.set(0, &[pos, r], true);
            }
        }
        debug_assert!(self.admits(&out));
        Some(out)
    }
}

/// The random ordered 3-uniform hypergraph: entry 31 for one relation of arity
/// 3. The relation R holds only for three distinct points, and it does not
/// depend on their order.
pub struct OrderedHypergraph;

impl Theory for OrderedHypergraph {
    fn name(&self) -> &'static str {
        "random ordered 3-uniform hypergraph"
    }

    fn arities(&self) -> Vec<usize> {
        vec![3]
    }

    fn admits(&self, s : &Structure) -> bool {
        let n = s.size();
        for a in 0..n {
            for b in 0..n {
                for c in 0..n {
                    let holds = s.holds(0, &[a, b, c]);
                    if holds && (a == b || b == c || a == c) {
                        return false;
                    }
                    if holds != s.holds(0, &[b, a, c]) || holds != s.holds(0, &[a, c, b]) {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let old : Vec<usize> = old_points(s, p).collect();
        let mut slots = Vec::new();
        for (i, &q) in old.iter().enumerate() {
            for &r in &old[..i] {
                let edge = vec![
                    (0, vec![p, q, r]),
                    (0, vec![p, r, q]),
                    (0, vec![q, p, r]),
                    (0, vec![q, r, p]),
                    (0, vec![r, p, q]),
                    (0, vec![r, q, p]),
                ];
                slots.push(vec![vec![], edge]);
            }
        }
        slots
    }

    /// Nesetril and Rodl, Abramson and Harrington; see Kechris, Pestov and
    /// Todorcevic, Theorem 6.9.
    fn is_ramsey(&self) -> bool {
        true
    }
}

/// The rationals with an equivalence relation with infinitely many dense
/// classes: entry 30 for n = omega. The relation E holds for two distinct
/// equivalent points.
pub struct OrderedEquivalence;

impl Theory for OrderedEquivalence {
    fn name(&self) -> &'static str {
        "(Q, E, <) with dense classes"
    }

    fn arities(&self) -> Vec<usize> {
        vec![2]
    }

    fn admits(&self, s : &Structure) -> bool {
        irreflexive(s, 0) && symmetric(s, 0) && transitive_on_distinct(s, 0)
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        old_points(s, p).map(|q| symmetric_slot(0, p, q)).collect()
    }

    /// Kechris, Pestov and Todorcevic, Theorem 6.4: the class of finite
    /// equivalence relations with a linear order is not a Ramsey class.
    fn is_ramsey(&self) -> bool {
        false
    }

    /// Put the new point into a random old class, or into a new class.
    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        let mut out = s.with_new_point(pos);
        let old : Vec<usize> = old_points(&out, pos).collect();
        // One representative for each class: the smallest point.
        let representatives : Vec<usize> = old.iter().copied().filter(|&q| old.iter().all(|&x| x >= q || !out.holds(0, &[x, q]))).collect();
        let choice = rng.below(representatives.len() + 1);
        if choice < representatives.len() {
            let class = representatives[choice];
            for &q in &old {
                if q == class || out.holds(0, &[class, q]) {
                    out.set(0, &[pos, q], true);
                    out.set(0, &[q, pos], true);
                }
            }
        }
        Some(out)
    }
}

/// The negative control: Q x {0, 1} with the lexicographic order. The unary
/// relation P holds for the points (q, 0), and E pairs (q, 0) with (q, 1).
/// This structure is homogeneous, but it has algebraicity: the automorphisms
/// that fix (q, 0) also fix (q, 1).
///
/// The axioms: E is symmetric, and E(x, y) with x < y implies P(x), not P(y),
/// and that no point lies between x and y.
pub struct PairedOrder;

impl Theory for PairedOrder {
    fn name(&self) -> &'static str {
        "Q x {0, 1} with pairs (negative control)"
    }

    fn arities(&self) -> Vec<usize> {
        vec![1, 2]
    }

    fn admits(&self, s : &Structure) -> bool {
        if !irreflexive(s, 1) || !symmetric(s, 1) {
            return false;
        }
        let n = s.size();
        for x in 0..n {
            for y in x + 1..n {
                if s.holds(1, &[x, y]) && (y != x + 1 || !s.holds(0, &[x]) || s.holds(0, &[y])) {
                    return false;
                }
            }
        }
        true
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let mut slots = vec![vec![vec![], vec![(0, vec![p])]]];
        slots.extend(old_points(s, p).map(|q| symmetric_slot(1, p, q)));
        slots
    }

    /// The automorphism group is the group of (Q, <), acting on the pairs, so
    /// it is extremely amenable.
    fn is_ramsey(&self) -> bool {
        true
    }

    /// No point can go between two paired points. Otherwise choose P at
    /// random, and pair the new point with a neighbour when the axioms allow
    /// it, with probability 1/2.
    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        if pos > 0 && pos < s.size() && s.holds(1, &[pos - 1, pos]) {
            return None;
        }
        let mut out = s.with_new_point(pos);
        let n = out.size();
        let paired = |out : &Structure, q : usize| (0..n).any(|x| x != q && out.holds(1, &[q, x]));
        let in_p = rng.coin();
        if in_p {
            out.set(0, &[pos], true);
        }
        if rng.coin() {
            // The partner of a point in P is the next point; the partner of a
            // point outside P is the previous point.
            let partner = if in_p { (pos + 1 < n).then_some(pos + 1) } else { pos.checked_sub(1) };
            if let Some(q) = partner {
                if out.holds(0, &[q]) != in_p && !paired(&out, q) {
                    out.set(1, &[pos, q], true);
                    out.set(1, &[q, pos], true);
                }
            }
        }
        debug_assert!(self.admits(&out));
        Some(out)
    }
}

/// The theory with the given short name, for the command line.
pub fn by_name(name : &str) -> Option<Box<dyn Theory>> {
    match name {
        "ord" => Some(Box::new(Ord)),
        "graph" => Some(Box::new(OrderedGraph)),
        "triangle-free" => Some(Box::new(OrderedTriangleFree)),
        "permutation" => Some(Box::new(TwoOrders)),
        "tournament" => Some(Box::new(OrderedTournament)),
        "partial-order" => Some(Box::new(PartialOrderWithExtension)),
        "hypergraph" => Some(Box::new(OrderedHypergraph)),
        "equivalence" => Some(Box::new(OrderedEquivalence)),
        "paired" => Some(Box::new(PairedOrder)),
        _ => None,
    }
}

/// The short names of all theories.
pub const NAMES : [&str; 9] =
    ["ord", "graph", "triangle-free", "permutation", "tournament", "partial-order", "hypergraph", "equivalence", "paired"];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structure::for_each_tuple;
    use crate::theory::{check_hereditary, check_one_point_amalgamation, joint_types, random_window, search_joint_types, sparse_window, types, Amalgamation};

    fn binomial(n : usize, k : usize) -> usize {
        if k > n {
            return 0;
        }
        (0..k).fold(1, |b, i| b * (n - i) / (i + 1))
    }

    fn factorial(n : usize) -> usize {
        (1..=n).product()
    }

    fn count(theory : &dyn Theory, k : usize) -> usize {
        types(theory, k).len()
    }

    /// The numbers of structures with k points, against closed formulas and
    /// known sequences.
    #[test]
    fn numbers_of_types() {
        for k in 0..=5 {
            assert_eq!(count(&Ord, k), 1);
            assert_eq!(count(&OrderedGraph, k), 1 << binomial(k, 2));
            assert_eq!(count(&OrderedTournament, k), 1 << binomial(k, 2));
            assert_eq!(count(&TwoOrders, k), factorial(k));
        }
        // Labelled graphs with no triangle (sequence A006785).
        let triangle_free = [1, 1, 2, 7, 41, 388, 5789];
        // Partial orders on {1, ..., k} inside the usual order (A006455).
        let natural_orders = [1, 1, 2, 7, 40, 357, 4824];
        // Partitions of a set with k elements: the Bell numbers.
        let bell = [1, 1, 2, 5, 15, 52, 203];
        for k in 0..=6 {
            assert_eq!(count(&OrderedTriangleFree, k), triangle_free[k]);
            assert_eq!(count(&PartialOrderWithExtension, k), natural_orders[k]);
            assert_eq!(count(&OrderedEquivalence, k), bell[k]);
        }
        for k in 0..=5 {
            assert_eq!(count(&OrderedHypergraph, k), 1 << binomial(k, 3));
        }
    }

    /// All structures with `k` points and the given arities that `admits`
    /// accepts, by a search through all tables.
    fn brute_force(theory : &dyn Theory, k : usize) -> Vec<Structure> {
        let arities = theory.arities();
        let mut tuples : Vec<(usize, Vec<usize>)> = Vec::new();
        for (r, &a) in arities.iter().enumerate() {
            for_each_tuple(k, a, |t| tuples.push((r, t.to_vec())));
        }
        assert!(tuples.len() <= 20, "too many tables");
        let mut out = Vec::new();
        for bits in 0u32..(1 << tuples.len()) {
            let mut s = Structure::discrete(&arities, k);
            for (i, (r, t)) in tuples.iter().enumerate() {
                if (bits >> i) & 1 == 1 {
                    s.set(*r, t, true);
                }
            }
            if theory.admits(&s) {
                out.push(s);
            }
        }
        out
    }

    /// The search with slots finds exactly the structures that `admits`
    /// accepts.
    #[test]
    fn slots_agree_with_brute_force() {
        let binary : [&dyn Theory; 6] =
            [&OrderedGraph, &OrderedTriangleFree, &TwoOrders, &OrderedTournament, &PartialOrderWithExtension, &OrderedEquivalence];
        for theory in binary {
            for k in 0..=4 {
                let mut a = types(theory, k);
                let mut b = brute_force(theory, k);
                a.sort();
                b.sort();
                assert_eq!(a, b, "{} with {k} points", theory.name());
            }
        }
        for k in 0..=4 {
            let mut a = types(&PairedOrder, k);
            let mut b = brute_force(&PairedOrder, k);
            a.sort();
            b.sort();
            assert_eq!(a, b, "the negative control with {k} points");
        }
        for k in 0..=2 {
            assert_eq!(types(&OrderedHypergraph, k), brute_force(&OrderedHypergraph, k));
        }
    }

    /// Every age is closed under substructures and has amalgamation. The
    /// amalgamation is strong, except for the negative control.
    #[test]
    fn amalgamation() {
        let strong = Amalgamation { amalgamation : true, strong : true };
        let with_three : [&dyn Theory; 7] =
            [&Ord, &OrderedGraph, &OrderedTriangleFree, &TwoOrders, &OrderedTournament, &PartialOrderWithExtension, &OrderedEquivalence];
        for theory in with_three {
            assert!(check_hereditary(theory, 4), "{}", theory.name());
            assert_eq!(check_one_point_amalgamation(theory, 3), strong, "{}", theory.name());
        }
        assert!(check_hereditary(&OrderedHypergraph, 4));
        assert_eq!(check_one_point_amalgamation(&OrderedHypergraph, 3), strong);
        assert!(check_hereditary(&PairedOrder, 4));
        assert_eq!(check_one_point_amalgamation(&PairedOrder, 3), Amalgamation { amalgamation : true, strong : false });
    }

    /// For (Q, <), the joint types of a set with s points and a set with k
    /// points: choose j new points, the k - j shared points, and the places of
    /// the new points.
    #[test]
    fn joint_types_of_the_dense_order() {
        let formula = |s : usize, k : usize| (0..=k).map(|j| binomial(s, k.saturating_sub(j)) * binomial(s + j, j) * usize::from(k - j <= s)).sum::<usize>();
        for s in 0..=4 {
            for k in 0..=4 {
                let a = &types(&Ord, s)[0];
                let b = &types(&Ord, k)[0];
                assert_eq!(joint_types(&Ord, a, b).len(), formula(s, k), "s = {s}, k = {k}");
            }
        }
        assert_eq!(formula(4, 4), 321);
        assert_eq!(formula(3, 3), 63);
    }

    /// In a joint type, the two copies induce the two structures, and they
    /// cover all points. For graphs, the number of joint types is known.
    #[test]
    fn joint_types_are_consistent() {
        let theories : [&dyn Theory; 4] = [&OrderedGraph, &TwoOrders, &PartialOrderWithExtension, &PairedOrder];
        for theory in theories {
            let small = types(theory, 2);
            let large = types(theory, 3);
            for s in &large {
                for b in &small {
                    for joint in joint_types(theory, s, b) {
                        assert!(theory.admits(&joint.u));
                        assert_eq!(joint.u.induced(&joint.s_points), *s);
                        assert_eq!(joint.u.induced(&joint.b_points), *b);
                        let covered = (0..joint.u.size()).all(|p| joint.s_points.contains(&p) || joint.b_points.contains(&p));
                        assert!(covered);
                    }
                }
            }
        }
        // Graphs: s with 2 points, b with 2 points and 2 new points: 6 places,
        // and 4 pairs between the new and the old points.
        let s = &types(&OrderedGraph, 2)[0];
        let b = &types(&OrderedGraph, 2)[1];
        let mut count = 0;
        crate::theory::for_each_joint_type(&OrderedGraph, s, b, 2, &mut |_| count += 1);
        assert_eq!(count, 6 * 16);
    }

    /// Random windows are in the age and contain the copy of the structure.
    #[test]
    fn random_windows() {
        let mut rng = Rng::new(1);
        for name in NAMES {
            let theory = by_name(name).unwrap();
            let extra = if name == "hypergraph" { 5 } else { 8 };
            for s in types(theory.as_ref(), 2) {
                let (u, s_points) = random_window(theory.as_ref(), &s, extra, &mut rng);
                assert!(theory.admits(&u), "{name}");
                assert_eq!(u.induced(&s_points), s, "{name}");
                assert!(u.size() > s.size(), "{name}");
                // The same for sparse and for dense windows.
                for dense in [false, true] {
                    let (u, s_points) = sparse_window(theory.as_ref(), &s, extra, 4, dense, &mut rng);
                    assert!(theory.admits(&u), "{name}");
                    assert_eq!(u.induced(&s_points), s, "{name}");
                    assert!(u.size() > s.size(), "{name}");
                }
            }
        }
    }

    /// Sparse windows of graphs have few edges, and dense windows have many.
    #[test]
    fn sparse_windows_are_sparse() {
        let mut rng = Rng::new(2);
        let s = &types(&OrderedGraph, 1)[0];
        let edges = |dense : bool, rng : &mut Rng| -> usize { (0..20).map(|_| sparse_window(&OrderedGraph, s, 11, 8, dense, rng).0.tuples(0).len() / 2).sum() };
        // 20 windows with 12 points have 20 * 66 pairs; about one pair in
        // eight is an edge in a sparse window.
        let (few, many) = (edges(false, &mut rng), edges(true, &mut rng));
        assert!(few < 20 * 66 / 4, "{few}");
        assert!(many > 20 * 66 * 3 / 4, "{many}");
    }

    /// The sparse search visits a part of the joint types, and it visits
    /// each joint type at most once.
    #[test]
    fn sparse_search_visits_a_part() {
        let theories : [&dyn Theory; 3] = [&OrderedGraph, &OrderedHypergraph, &PartialOrderWithExtension];
        for theory in theories {
            let s = &types(theory, 3)[1];
            for b in types(theory, 3) {
                for j in 0..=3 {
                    let mut all = Vec::new();
                    search_joint_types(theory, s, &b, j, false, &mut |joint| {
                        all.push(joint.clone());
                        true
                    });
                    let mut part = Vec::new();
                    search_joint_types(theory, s, &b, j, true, &mut |joint| {
                        part.push(joint.clone());
                        true
                    });
                    assert!(part.iter().all(|joint| all.contains(joint)));
                    assert!(part.iter().enumerate().all(|(i, joint)| !part[..i].contains(joint)));
                    // With no new point, or with all points new and no point
                    // in both copies, nothing changes or everything is fixed.
                    if j == 0 {
                        assert_eq!(part.len(), all.len());
                    }
                    assert!(part.len() <= all.len());
                }
            }
        }
        // The search stops when the function returns false.
        let s = &types(&OrderedGraph, 3)[0];
        let b = &types(&OrderedGraph, 2)[0];
        let mut visited = 0;
        let complete = search_joint_types(&OrderedGraph, s, b, 2, false, &mut |_| {
            visited += 1;
            visited < 5
        });
        assert!(!complete);
        assert_eq!(visited, 5);
    }
}
