//! Three structures for which the conclusion of the conjecture on local
//! coefficients fails for d = 2. See `proof/04-refutation-nonfree.md`.
//!
//! 1. `circular`: a generic circular order C (arity 3) with an independent
//!    generic linear order `<`.
//! 2. `local-order`: the circular tournament S(2) (arity 2) with an
//!    independent generic linear order `<`.
//! 3. `two-graph`: the generic two-graph T (arity 3) with an independent
//!    generic linear order `<`.
//!
//! In each structure, a relation on triples is a 2-cocycle that is the
//! coboundary of a function on pairs, but of no invariant function on pairs.
//! This gives an invariant linear function on the vectors whose row sum and
//! column sum agree at every point, and this function is not a combination of
//! local coefficients (Theorem 2.5 of the report).
//!
//! Usage:
//!   refute_nonfree_cocycle check
//!       the axioms of the three ages, and the test of primitivity
//!   refute_nonfree_cocycle circular | local-order | two-graph
//!       the instances with squares and with the hexagon (Section 8 of the
//!       report); `local-order [all|one] [FIELD]` chooses the generators
//!       and the field
//!   refute_nonfree_cocycle boundaries circular | local-order | two-graph
//!       the instances with three points (Theorems 5.3, 6.6 and 7.3)
//!   refute_nonfree_cocycle cohomology
//!       the cohomology of the invariant cochains in degrees 1 and 2, for
//!       these structures and for the structures of the crate
//!   refute_nonfree_cocycle survey THEORY FIELD GEN TEST [MAX_GENERATORS]
//!       all single generators with at most GEN points, on all test
//!       structures with TEST points

use local_coefficients::evans::separation;
use local_coefficients::field::{Field, Rng, F2, F3, F5, Q};
use local_coefficients::instance::{all_generators, run, run_instance, sample, Settings, Status};
use local_coefficients::linalg::span;
use local_coefficients::local::{local_data, local_side, Generator, PointSet};
use local_coefficients::primitive::primitive_on_tuples;
use local_coefficients::structure::{mask_of, points_of, subsets, Structure};
use local_coefficients::theory::{check_hereditary, check_one_point_amalgamation, types, Slot, Theory};
use local_coefficients::window::window_trace;
use std::collections::HashMap;
use std::time::Instant;

/// The old points of a structure with the new point `p`.
fn old_points(s : &Structure, p : usize) -> Vec<usize> {
    (0..s.size()).filter(|&q| q != p).collect()
}

/// Whether (i, j, k) is a cyclic rotation of an increasing triple.
fn cyclic(i : usize, j : usize, k : usize) -> bool {
    (i < j && j < k) || (j < k && k < i) || (k < i && i < j)
}

/// A generic circular order with an independent generic linear order.
///
/// The age: the finite structures (X, C, <) such that `<` is a linear order
/// on X and C is the circular order of some linear order on X: C(x, y, z)
/// holds if and only if (x, y, z) is a cyclic rotation of an increasing
/// triple of that linear order.
struct Circular;

impl Circular {
    /// The points of `points` in the linear order "C(base, y, z)", where
    /// `base` is the first point of `points` and is the least element.
    /// `None` if this relation is not a linear order.
    fn cut(s : &Structure, points : &[usize]) -> Option<Vec<usize>> {
        let Some((&base, rest)) = points.split_first() else {
            return Some(Vec::new());
        };
        let before = |y : usize, z : usize| s.holds(0, &[base, y, z]);
        for &y in rest {
            for &z in rest {
                if y != z && before(y, z) == before(z, y) {
                    return None;
                }
                for &w in rest {
                    if y != z && z != w && y != w && before(y, z) && before(z, w) && !before(y, w) {
                        return None;
                    }
                }
            }
        }
        let mut sorted = rest.to_vec();
        sorted.sort_by(|&y, &z| if y == z { std::cmp::Ordering::Equal } else if before(y, z) { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater });
        let mut out = vec![base];
        out.extend(sorted);
        Some(out)
    }
}

impl Theory for Circular {
    fn name(&self) -> &'static str {
        "circular order with a linear order"
    }

    fn arities(&self) -> Vec<usize> {
        vec![3]
    }

    /// C is the circular order of a linear order if and only if it is the
    /// circular order of its cut at the point 0 (Lemma 4.3 of the report).
    fn admits(&self, s : &Structure) -> bool {
        let n = s.size();
        let all : Vec<usize> = (0..n).collect();
        let Some(order) = Circular::cut(s, &all) else {
            return false;
        };
        let mut rank = vec![0usize; n];
        for (i, &x) in order.iter().enumerate() {
            rank[x] = i;
        }
        for x in 0..n {
            for y in 0..n {
                for z in 0..n {
                    let expected = x != y && y != z && x != z && cyclic(rank[x], rank[y], rank[z]);
                    if s.holds(0, &[x, y, z]) != expected {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// One slot: the place of the new point in the cyclic sequence of the
    /// old points. With n >= 2 old points there are n places, and they give
    /// n different structures. With fewer old points, C has no tuple.
    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let old = old_points(s, p);
        if old.len() < 2 {
            return vec![];
        }
        let order = Circular::cut(s, &old).expect("the old points are not circularly ordered");
        let mut slot : Slot = Vec::new();
        for place in 1..=order.len() {
            let mut sequence = order.clone();
            sequence.insert(place, p);
            let mut choice = Vec::new();
            for (i, &x) in sequence.iter().enumerate() {
                for (j, &y) in sequence.iter().enumerate() {
                    for (k, &z) in sequence.iter().enumerate() {
                        if (x == p || y == p || z == p) && i != j && j != k && i != k && cyclic(i, j, k) {
                            choice.push((0, vec![x, y, z]));
                        }
                    }
                }
            }
            slot.push(choice);
        }
        vec![slot]
    }

    /// Not known to the author of this file as a published theorem. So the
    /// program uses no Ramsey property for this structure.
    fn is_ramsey(&self) -> bool {
        false
    }
}

/// The circular tournament S(2) (the local order) with an independent
/// generic linear order.
///
/// The age: the finite structures (X, E, <) such that `<` is a linear order
/// on X and (X, E) is a tournament for which there are a linear order `pi`
/// on X and a map c from X to {0, 1} with: (x, y) in E if and only if
/// either c(x) = c(y) and x is before y in `pi`, or c(x) != c(y) and y is
/// before x in `pi`. These are the tournaments of entry 8 of Table 1.1 of
/// the note: the point x has the angle pi(x) / 2 + c(x) / 2 turns.
struct LocalOrder;

impl LocalOrder {
    /// The colour of `x` when `base` has the colour 0 and is the first point.
    fn colour(s : &Structure, base : usize, x : usize) -> bool {
        x != base && !s.holds(0, &[base, x])
    }

    /// Whether x is before y in the order `pi` normalised at `base`.
    fn before(s : &Structure, base : usize, x : usize, y : usize) -> bool {
        if LocalOrder::colour(s, base, x) == LocalOrder::colour(s, base, y) { s.holds(0, &[x, y]) } else { s.holds(0, &[y, x]) }
    }
}

impl Theory for LocalOrder {
    fn name(&self) -> &'static str {
        "local order S(2) with a linear order"
    }

    fn arities(&self) -> Vec<usize> {
        vec![2]
    }

    /// A tournament has a pair (pi, c) if and only if the relation `before`
    /// normalised at the point 0 is transitive (Lemma 6.1 of the report).
    fn admits(&self, s : &Structure) -> bool {
        let n = s.size();
        for x in 0..n {
            if s.holds(0, &[x, x]) {
                return false;
            }
            for y in 0..x {
                if s.holds(0, &[x, y]) == s.holds(0, &[y, x]) {
                    return false;
                }
            }
        }
        for x in 0..n {
            for y in 0..n {
                for z in 0..n {
                    if x != y && y != z && x != z && LocalOrder::before(s, 0, x, y) && LocalOrder::before(s, 0, y, z) && !LocalOrder::before(s, 0, x, z) {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// One slot: the colour of the new point and its place in the order
    /// `pi` normalised at the first old point. With n >= 1 old points there
    /// are 2 n choices, and they give 2 n different structures.
    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let old = old_points(s, p);
        let Some(&base) = old.first() else {
            return vec![];
        };
        let mut order = old.clone();
        order.sort_by(|&x, &y| if x == y { std::cmp::Ordering::Equal } else if LocalOrder::before(s, base, x, y) { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater });
        let mut slot : Slot = Vec::new();
        for place in 1..=order.len() {
            for colour in [false, true] {
                let mut choice = Vec::new();
                for (i, &q) in order.iter().enumerate() {
                    let same = LocalOrder::colour(s, base, q) == colour;
                    // The new point is before q in `pi` if and only if i >= place.
                    let forward = if same { i >= place } else { i < place };
                    choice.push((0, if forward { vec![p, q] } else { vec![q, p] }));
                }
                slot.push(choice);
            }
        }
        vec![slot]
    }

    /// Not known to the author of this file as a published theorem.
    fn is_ramsey(&self) -> bool {
        false
    }
}

/// The generic two-graph with an independent generic linear order.
///
/// The age: the finite structures (X, T, <) such that `<` is a linear order
/// on X and T is a set of 3-subsets of X (a symmetric relation on triples of
/// distinct points) such that every 4-subset of X contains an even number of
/// elements of T.
struct TwoGraph;

impl TwoGraph {
    fn triple(s : &Structure, x : usize, y : usize, z : usize) -> bool {
        s.holds(0, &[x, y, z])
    }
}

impl Theory for TwoGraph {
    fn name(&self) -> &'static str {
        "two-graph with a linear order"
    }

    fn arities(&self) -> Vec<usize> {
        vec![3]
    }

    fn admits(&self, s : &Structure) -> bool {
        let n = s.size();
        for x in 0..n {
            for y in 0..n {
                for z in 0..n {
                    let holds = s.holds(0, &[x, y, z]);
                    if holds && (x == y || y == z || x == z) {
                        return false;
                    }
                    if holds != s.holds(0, &[y, x, z]) || holds != s.holds(0, &[x, z, y]) {
                        return false;
                    }
                }
            }
        }
        for mask in subsets(n, 4) {
            let q = points_of(mask);
            let count = [(0, 1, 2), (0, 1, 3), (0, 2, 3), (1, 2, 3)].iter().filter(|&&(i, j, k)| TwoGraph::triple(s, q[i], q[j], q[k])).count();
            if count % 2 == 1 {
                return false;
            }
        }
        true
    }

    /// One slot. Let q be the first old point, and let e(x, y) = T(q, x, y)
    /// for old points x, y other than q, and e(q, x) = 0. Then T(x, y, z) =
    /// e(x, y) + e(y, z) + e(x, z) modulo 2 for the old points. A choice is
    /// a set N of old points other than q: the new point p gets e(p, x) = 1
    /// for x in N, and T(p, x, y) = e(p, x) + e(p, y) + e(x, y). Different
    /// sets N give different structures, since T(p, q, x) = e(p, x).
    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let old = old_points(s, p);
        if old.len() < 2 {
            return vec![];
        }
        let base = old[0];
        let rest = &old[1..];
        let edge = |x : usize, y : usize| x != base && y != base && TwoGraph::triple(s, base, x, y);
        let mut slot : Slot = Vec::new();
        for bits in 0u32..(1 << rest.len()) {
            let near = |x : usize| rest.iter().position(|&r| r == x).is_some_and(|i| (bits >> i) & 1 == 1);
            let mut choice = Vec::new();
            for (i, &x) in old.iter().enumerate() {
                for &y in &old[..i] {
                    if near(x) ^ near(y) ^ edge(x, y) {
                        for t in [[p, x, y], [p, y, x], [x, p, y], [x, y, p], [y, p, x], [y, x, p]] {
                            choice.push((0, t.to_vec()));
                        }
                    }
                }
            }
            slot.push(choice);
        }
        vec![slot]
    }

    /// Not known to the author of this file as a published theorem.
    fn is_ramsey(&self) -> bool {
        false
    }
}

/// Whether the binary relation `r` is a linear order on the points.
fn linear_order(s : &Structure, r : usize) -> bool {
    let n = s.size();
    for x in 0..n {
        if s.holds(r, &[x, x]) {
            return false;
        }
        for y in 0..x {
            if s.holds(r, &[x, y]) == s.holds(r, &[y, x]) {
                return false;
            }
        }
    }
    partial_order(s, r)
}

/// Whether the binary relation `r` is irreflexive and transitive.
fn partial_order(s : &Structure, r : usize) -> bool {
    let n = s.size();
    for x in 0..n {
        if s.holds(r, &[x, x]) {
            return false;
        }
        for y in 0..n {
            for z in 0..n {
                if s.holds(r, &[x, y]) && s.holds(r, &[y, z]) && !s.holds(r, &[x, z]) {
                    return false;
                }
            }
        }
    }
    true
}

/// Three generic linear orders: `<` and two more. Only used for the table
/// of the cohomology groups.
struct ThreeOrders;

impl Theory for ThreeOrders {
    fn name(&self) -> &'static str {
        "three linear orders"
    }

    fn arities(&self) -> Vec<usize> {
        vec![2, 2]
    }

    fn admits(&self, s : &Structure) -> bool {
        linear_order(s, 0) && linear_order(s, 1)
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let old = old_points(s, p);
        (0..2).flat_map(|r| old.iter().map(move |&q| vec![vec![(r, vec![p, q])], vec![(r, vec![q, p])]])).collect()
    }

    /// Not used: this structure is not tested with `run_instance`.
    fn is_ramsey(&self) -> bool {
        false
    }
}

/// The generic partial order with an independent generic linear order.
/// Only used for the table of the cohomology groups.
struct PosetFreeOrder;

impl Theory for PosetFreeOrder {
    fn name(&self) -> &'static str {
        "partial order with an independent linear order"
    }

    fn arities(&self) -> Vec<usize> {
        vec![2]
    }

    fn admits(&self, s : &Structure) -> bool {
        partial_order(s, 0)
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        old_points(s, p).into_iter().map(|q| vec![vec![], vec![(0, vec![p, q])], vec![(0, vec![q, p])]]).collect()
    }

    /// Not used: this structure is not tested with `run_instance`.
    fn is_ramsey(&self) -> bool {
        false
    }
}

/// The generic metric space with distances in {1, ..., k} and an
/// independent generic linear order, for k = 3 or 4. The relation number
/// i - 1 holds for two points at distance i < k; two distinct points with no
/// relation are at distance k. Only used for the table of the cohomology
/// groups.
struct Metric(usize);

impl Metric {
    fn distance(&self, s : &Structure, x : usize, y : usize) -> usize {
        (0..self.0 - 1).find(|&r| s.holds(r, &[x, y])).map_or(self.0, |r| r + 1)
    }
}

impl Theory for Metric {
    fn name(&self) -> &'static str {
        if self.0 == 3 { "metric space with distances 1, 2, 3 and a linear order" } else { "metric space with distances 1, 2, 3, 4 and a linear order" }
    }

    fn arities(&self) -> Vec<usize> {
        vec![2; self.0 - 1]
    }

    fn admits(&self, s : &Structure) -> bool {
        let n = s.size();
        for x in 0..n {
            for y in 0..n {
                let count = (0..self.0 - 1).filter(|&r| s.holds(r, &[x, y])).count();
                if count > 1 || (x == y && count > 0) || (0..self.0 - 1).any(|r| s.holds(r, &[x, y]) != s.holds(r, &[y, x])) {
                    return false;
                }
            }
        }
        for x in 0..n {
            for y in 0..n {
                for z in 0..n {
                    if x != y && y != z && x != z && self.distance(s, x, z) > self.distance(s, x, y) + self.distance(s, y, z) {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        old_points(s, p)
            .into_iter()
            .map(|q| {
                let mut slot : Slot = vec![vec![]];
                slot.extend((0..self.0 - 1).map(|r| vec![(r, vec![p, q]), (r, vec![q, p])]));
                slot
            })
            .collect()
    }

    /// Not used: this structure is not tested with `run_instance`.
    fn is_ramsey(&self) -> bool {
        false
    }
}

fn by_name(name : &str) -> Option<Box<dyn Theory>> {
    match name {
        "circular" => Some(Box::new(Circular)),
        "local-order" => Some(Box::new(LocalOrder)),
        "two-graph" => Some(Box::new(TwoGraph)),
        "three-orders" => Some(Box::new(ThreeOrders)),
        "poset-free-order" => Some(Box::new(PosetFreeOrder)),
        "metric-123" => Some(Box::new(Metric(3))),
        "metric-1234" => Some(Box::new(Metric(4))),
        other => local_coefficients::theories::by_name(other),
    }
}

/// The cohomology of the complex of invariant cochains in degrees 1 and 2.
///
/// A cochain of degree k is a function on the orbits of increasing tuples of
/// length k + 1, that is, on the structures of the age with k + 1 points.
/// The coboundary of a cochain e of degree k is the alternating sum of e
/// over the k + 2 faces of a structure with k + 2 points. The result is
/// (number of structures with 2, 3, 4 points, dim H^1, dim H^2).
///
/// By Theorem 2.5 of the report, dim H^2 > 0 implies that the conclusion of
/// the conjecture fails for d = 2 (if all orbits of points are infinite).
fn cohomology<F : Field>(theory : &dyn Theory) -> ([usize; 3], usize, usize) {
    let levels : Vec<Vec<Structure>> = (1..=4).map(|k| types(theory, k)).collect();
    let index : Vec<HashMap<Structure, usize>> = levels.iter().map(|level| level.iter().cloned().enumerate().map(|(i, s)| (s, i)).collect()).collect();
    // The matrix of the coboundary from the structures with k points to the
    // structures with k + 1 points: one row for each structure with k + 1
    // points.
    let coboundary = |k : usize| -> Vec<Vec<F>> {
        levels[k]
            .iter()
            .map(|s| {
                let mut row = vec![F::zero(); levels[k - 1].len()];
                for omitted in 0..=k {
                    let face : Vec<usize> = (0..=k).filter(|&x| x != omitted).collect();
                    let column = index[k - 1][&s.induced(&face)];
                    let sign = F::from_int(if omitted % 2 == 0 { 1 } else { -1 });
                    row[column] = row[column].add(&sign);
                }
                row
            })
            .collect()
    };
    let rank = |k : usize| span(&coboundary(k), levels[k - 1].len()).rank();
    let (rank0, rank1, rank2) = (rank(1), rank(2), rank(3));
    let sizes = [levels[1].len(), levels[2].len(), levels[3].len()];
    (sizes, sizes[0] - rank1 - rank0, sizes[1] - rank2 - rank1)
}

/// One line of the table of the cohomology groups, over F_2, F_3, F_5, Q.
fn cohomology_line(name : &str) {
    let theory = by_name(name).expect("unknown theory");
    let theory = theory.as_ref();
    let (sizes, h1_2, h2_2) = cohomology::<F2>(theory);
    let (_, h1_3, h2_3) = cohomology::<F3>(theory);
    let (_, h1_5, h2_5) = cohomology::<F5>(theory);
    let (_, h1_q, h2_q) = cohomology::<Q>(theory);
    println!("| {} | {} | {} | {} | {} {} {} {} | {} {} {} {} |", theory.name(), sizes[0], sizes[1], sizes[2], h1_2, h1_3, h1_5, h1_q, h2_2, h2_3, h2_5, h2_q);
}

fn pair(x : usize, y : usize) -> PointSet {
    mask_of(&[x, y])
}

/// The square (0, 2) - (0, 3) - (1, 2) + (1, 3) on a structure with the four
/// points 0 < 1 < 2 < 3.
fn square<F : Field>(support : &Structure) -> Generator<F> {
    let minus = F::from_int(-1);
    Generator::new(support, &[(pair(0, 2), F::one()), (pair(0, 3), minus.clone()), (pair(1, 2), minus), (pair(1, 3), F::one())])
}

/// A vector with support in `s`, in the coordinates of `subsets(n, 2)`.
fn vector<F : Field>(s : &Structure, entries : &[(usize, usize, i64)]) -> Vec<F> {
    subsets(s.size(), 2).into_iter().map(|a| entries.iter().filter(|(x, y, _)| pair(*x, *y) == a).fold(F::zero(), |sum, (_, _, c)| sum.add(&F::from_int(*c)))).collect()
}

/// Prints the tests of the age of a theory and the test of primitivity.
fn check(theory : &dyn Theory, expected_types : &[usize], base : usize) {
    let counts : Vec<usize> = (0..expected_types.len()).map(|k| types(theory, k).len()).collect();
    println!("{}", theory.name());
    println!("  structures with 0, 1, ... points: {counts:?}; expected {expected_types:?}; equal: {}", counts == expected_types);
    println!("  closed under substructures up to {} points: {}", base + 1, check_hereditary(theory, base + 1));
    let result = check_one_point_amalgamation(theory, base);
    println!("  one-point amalgamation over bases with at most {base} points: amalgamation {}, strong {}", result.amalgamation, result.strong);
    for m in 1..=2 {
        let start = Instant::now();
        let result = primitive_on_tuples(theory, m);
        println!("  primitive on tuples of length {m}: {} ({} orbits, at most {} orbitals, {:.1} s)", result.exotic.is_none(), result.orbits, result.orbitals, start.elapsed().as_secs_f64());
    }
}

/// One instance: the generators, the set S and a vector u with support in S.
/// It prints the dimension of the local side, whether u is on the local
/// side, and the result of the program. If `separate` is true and the
/// result is a counterexample, it also prints whether a separating function
/// for u was found and checked against all translates (two more searches).
fn instance<F : Field>(theory : &dyn Theory, generators : &[Generator<F>], s : &Structure, u : &[F], label : &str, separate : bool) {
    let start = Instant::now();
    let mut settings = Settings::new(2);
    settings.limit = usize::MAX / 2;
    let data = local_data(generators, 2, true);
    let local = local_side(&data, s);
    let width = subsets(s.size(), 2).len();
    let on_local_side = span(&local, width).contains(u);
    let mut rng = Rng::new(1);
    let report = run_instance(theory, generators, &data, s, &settings, &mut rng);
    let separated = if separate && report.status == Status::Counterexample { format!("{}", separation(theory, generators, s, 2, u).is_some()) } else { "not tested".to_string() };
    println!(
        "  {} | {} | generators {} | S: {} points | dim local side {} | u on local side: {} | dim certified {} | dim omega {:?} | joint types {} | status {:?} | separating function found and checked: {} | {:.1} s",
        label,
        F::field_name(),
        generators.len(),
        s.size(),
        report.local,
        on_local_side,
        report.certified,
        report.omega,
        report.joint_types,
        report.status,
        separated,
        start.elapsed().as_secs_f64()
    );
}

/// The instances for a relation T of arity 3 (the circular order or the
/// two-graph). A square on a < a' < b < b' is *even* if T(a, a', b) =
/// T(a, a', b'), and *odd* otherwise. The generators are the first
/// `max_generators` even squares. The set S is the support of a square u.
/// If `light` is true, only the first odd square is used for S, and no
/// separating function is computed.
fn ternary_instances<F : Field>(theory : &dyn Theory, max_generators : usize, light : bool) {
    let four = types(theory, 4);
    let odd = |s : &Structure| s.holds(0, &[0, 1, 2]) != s.holds(0, &[0, 1, 3]);
    let mut generators : Vec<Generator<F>> = four.iter().filter(|s| !odd(s)).map(square).collect();
    println!("  even squares: {}, odd squares: {}", generators.len(), four.len() - generators.len());
    generators.truncate(max_generators);
    for s in &four {
        let u = vector::<F>(s, &[(0, 2, 1), (0, 3, -1), (1, 2, -1), (1, 3, 1)]);
        if light && !odd(s) {
            continue;
        }
        instance(theory, &generators, s, &u, if odd(s) { "S = odd square " } else { "S = even square" }, !light);
        if light {
            break;
        }
    }
}

/// The arcs of the tournament of points on a circle: x -> y if the
/// counterclockwise angle from x to y is less than 180 degrees.
fn circle(angles : &[i64]) -> Structure {
    let n = angles.len();
    let mut s = Structure::discrete(&[2], n);
    for x in 0..n {
        for y in 0..n {
            let turn = (angles[y] - angles[x]).rem_euclid(360);
            assert!(x == y || (turn != 0 && turn != 180), "two points are equal or antipodal");
            if x != y && turn < 180 {
                s.set(0, &[x, y], true);
            }
        }
    }
    s
}

/// The instances for the local order. The generators are the squares on
/// a < a' < b < b' with arcs from a and a' to b and b'. The set S is the
/// support of the hexagon u of the report: a1 < a2 < a3 < b1 < b2 < b3 at
/// the angles 0, 160, 320, 170, 330, 130 degrees.
fn local_order_instances<F : Field>(theory : &dyn Theory, all_squares : bool) {
    let forward = |s : &Structure| s.holds(0, &[0, 2]) && s.holds(0, &[0, 3]) && s.holds(0, &[1, 2]) && s.holds(0, &[1, 3]);
    let mut generators : Vec<Generator<F>> = types(theory, 4).iter().filter(|s| forward(s)).map(square).collect();
    println!("  squares with all arcs from the lower points to the upper points: {}", generators.len());
    if !all_squares {
        generators.truncate(1);
    }
    let hexagon = circle(&[0, 160, 320, 170, 330, 130]);
    assert!(theory.admits(&hexagon));
    let edges = [(0, 3, 1), (1, 3, -1), (1, 4, 1), (2, 4, -1), (2, 5, 1), (0, 5, -1)];
    assert!(edges.iter().all(|&(a, b, _)| hexagon.holds(0, &[a, b])));
    let u = vector::<F>(&hexagon, &edges);
    instance(theory, &generators, &hexagon, &u, "S = hexagon", true);
    // A control: a hexagon that does not wind around the circle. It is a
    // sum of two squares inside its support.
    let flat = circle(&[0, 10, 20, 100, 110, 120]);
    assert!(edges.iter().all(|&(a, b, _)| flat.holds(0, &[a, b])));
    let u = vector::<F>(&flat, &edges);
    let all : Vec<Generator<F>> = types(theory, 4).iter().filter(|s| forward(s)).map(square).collect();
    let inside = window_trace(&flat, &[0, 1, 2, 3, 4, 5], &all, 2);
    println!("  control: the flat hexagon is a combination of translates of the {} squares inside its support: {}", all.len(), span(&inside, u.len()).contains(&u));
}

/// All single generators with at most `gen_size` points, on all test
/// structures with `test_size` points.
fn survey<F : Field>(theory : &dyn Theory, gen_size : usize, test_size : usize, max_generators : usize) {
    let mut rng = Rng::new(1);
    let mut settings = Settings::new(2);
    settings.limit = 3_000_000;
    let tests = types(theory, test_size);
    for k in 2..=gen_size {
        let all = all_generators::<F>(theory, 2, k);
        let sets : Vec<Vec<Generator<F>>> = sample(&all, max_generators, &mut rng).into_iter().map(|g| vec![g]).collect();
        let summary = run(theory, &sets, &tests, &settings, 1);
        println!(
            "  {} | d 2 | {} | {} of {} single generators with {k} points | S: {test_size} points, {} structures | instances {} | proper {} | certificate {} | counterexamples {} | undecided {} | {:.1} s",
            theory.name(),
            F::field_name(),
            sets.len(),
            all.len(),
            tests.len(),
            summary.instances,
            summary.proper,
            summary.certificate,
            summary.counterexamples,
            summary.undecided,
            summary.seconds
        );
        if let Some(first) = &summary.first {
            for g in &first.generators {
                println!("    first counterexample: generator on {:?}, coefficients {:?}", g.support, g.coefficients.iter().map(|(a, x)| (points_of(*a), x.clone())).collect::<Vec<_>>());
            }
            println!("    S: {:?}", first.s);
            println!("    vector of the local side that is not in W: {:?}", first.witness);
            println!("    separating invariant function found and checked: {}", first.separated);
        }
    }
}

/// The instances of Theorems 5.3, 6.6 and 7.3 of the report. The boundary of
/// a structure on x < y < z is the vector (y, z) - (x, z) + (x, y). The
/// function `positive` is the cocycle T: it says whether T is 1 on a
/// structure with three points. The generators are the boundaries of all
/// structures with T = 0. The set S is a structure with three points, and u
/// is its boundary.
fn boundary_instances<F : Field>(theory : &dyn Theory, positive : &dyn Fn(&Structure) -> bool) {
    let three = types(theory, 3);
    let entries = [(1, 2, 1), (0, 2, -1), (0, 1, 1)];
    let boundary = |s : &Structure| -> Generator<F> {
        let coefficients : Vec<(PointSet, F)> = entries.iter().map(|&(x, y, c)| (pair(x, y), F::from_int(c))).collect();
        Generator::new(s, &coefficients)
    };
    let generators : Vec<Generator<F>> = three.iter().filter(|s| !positive(s)).map(boundary).collect();
    for s in &three {
        let u = vector::<F>(s, &entries);
        instance(theory, &generators, s, &u, if positive(s) { "S: T = 1" } else { "S: T = 0" }, true);
    }
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("check") => {
            // (k - 1)! circular orders; (k - 1)! 2^(k - 1) local orders;
            // 2^((k - 1)(k - 2) / 2) two-graphs.
            check(&Circular, &[1, 1, 1, 2, 6, 24, 120], 4);
            check(&LocalOrder, &[1, 1, 2, 8, 48, 384], 3);
            check(&TwoGraph, &[1, 1, 1, 2, 8, 64], 4);
        }
        Some("circular") => {
            println!("{}: the generators are the even (non-crossing) squares", Circular.name());
            ternary_instances::<F2>(&Circular, usize::MAX, false);
            ternary_instances::<F3>(&Circular, usize::MAX, false);
            ternary_instances::<F5>(&Circular, usize::MAX, false);
            ternary_instances::<Q>(&Circular, usize::MAX, false);
        }
        Some("two-graph") => {
            println!("{}: one generator (an even square), one set S (an odd square), one search", TwoGraph.name());
            ternary_instances::<F2>(&TwoGraph, 1, true);
        }
        Some("local-order") => {
            let all_squares = args.get(2).is_some_and(|a| a == "all");
            println!("{}", LocalOrder.name());
            match args.get(3).map_or("2", |s| s.as_str()) {
                "2" => local_order_instances::<F2>(&LocalOrder, all_squares),
                "3" => local_order_instances::<F3>(&LocalOrder, all_squares),
                "5" => local_order_instances::<F5>(&LocalOrder, all_squares),
                _ => local_order_instances::<Q>(&LocalOrder, all_squares),
            }
        }
        Some("boundaries") => {
            let direct = |s : &Structure| s.holds(0, &[0, 1, 2]);
            let majority = |s : &Structure| [[0, 1], [1, 2], [2, 0]].iter().filter(|arc| s.holds(0, &arc[..])).count() >= 2;
            match args.get(2).map(|s| s.as_str()) {
                Some("circular") => {
                    println!("{}", Circular.name());
                    boundary_instances::<F2>(&Circular, &direct);
                    boundary_instances::<F3>(&Circular, &direct);
                    boundary_instances::<F5>(&Circular, &direct);
                    boundary_instances::<Q>(&Circular, &direct);
                }
                Some("local-order") => {
                    println!("{}", LocalOrder.name());
                    boundary_instances::<F2>(&LocalOrder, &majority);
                    boundary_instances::<F3>(&LocalOrder, &majority);
                    boundary_instances::<F5>(&LocalOrder, &majority);
                    boundary_instances::<Q>(&LocalOrder, &majority);
                }
                Some("two-graph") => {
                    println!("{}", TwoGraph.name());
                    boundary_instances::<F2>(&TwoGraph, &direct);
                    boundary_instances::<F3>(&TwoGraph, &direct);
                }
                _ => eprintln!("usage: refute_nonfree_cocycle boundaries circular | local-order | two-graph"),
            }
        }
        Some("cohomology") => {
            println!("| structure | structures with 2 points | 3 points | 4 points | dim H^1 over F_2, F_3, F_5, Q | dim H^2 over F_2, F_3, F_5, Q |\n|---|---|---|---|---|---|");
            for name in ["ord", "graph", "triangle-free", "permutation", "tournament", "partial-order", "hypergraph", "equivalence", "three-orders", "poset-free-order", "metric-123", "metric-1234", "circular", "local-order", "two-graph"] {
                cohomology_line(name);
            }
        }
        Some("survey") => {
            let theory = by_name(&args[2]).expect("unknown theory");
            let number = |i : usize, default : usize| args.get(i).map_or(default, |x| x.parse().unwrap());
            let (gen_size, test_size, max_generators) = (number(4, 3), number(5, 4), number(6, 2000));
            match args[3].as_str() {
                "2" => survey::<F2>(theory.as_ref(), gen_size, test_size, max_generators),
                "3" => survey::<F3>(theory.as_ref(), gen_size, test_size, max_generators),
                "5" => survey::<F5>(theory.as_ref(), gen_size, test_size, max_generators),
                _ => survey::<Q>(theory.as_ref(), gen_size, test_size, max_generators),
            }
        }
        _ => eprintln!("usage: refute_nonfree_cocycle check | cohomology | boundaries THEORY | circular | two-graph | local-order [all|one] [FIELD] | survey THEORY FIELD GEN TEST [MAX_GENERATORS]"),
    }
}
