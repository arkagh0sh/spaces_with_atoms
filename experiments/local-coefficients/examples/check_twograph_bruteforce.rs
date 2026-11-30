//! Independent checks for counterexample 3 of
//! `proof/04-refutation-nonfree.md`: the generic two-graph with an
//! independent linear order, d = 2, characteristic 2. The report of these
//! checks is `proof/04-refutation-nonfree-check-3.md`.
//!
//! The parts of the first group use a brute-force list of all two-graphs on
//! the points 0 < 1 < ... < n - 1, for n <= 6. The list comes from the
//! definition alone: a two-graph is a set of 3-subsets such that every
//! 4-subset contains an even number of them. The brute-force code does not
//! use the trait `Theory`. The parts of the second group use the search over
//! joint types and the windows of the crate.
//!
//! Usage:
//!   check_twograph_bruteforce [PART]
//!
//! The parts (all parts run if no part is given):
//!   lists         the numbers of two-graphs
//!   theory        the theory `TwoGraph` of `refute_nonfree_cocycle.rs`
//!                 (a verbatim copy) against the brute-force list
//!   amalgamation  strong amalgamation for all pairs of two-graphs whose
//!                 union has at most 6 points
//!   conditions    the conditions (C1) and (C2) of Lemma 3.4 of the report
//!   primitive     all invariant equivalence relations on the points and on
//!                 the increasing pairs, by composition of orbitals
//!   cocycle       the function phi_T over F_2 on all two-graphs with at
//!                 most 6 points
//!   local         the sets E_Q and the local side, with the functions of
//!                 the crate
//!
//! Four more parts run only if they are named:
//!   separation    over F_2: a separating function for bd of a triple, from
//!                 a complete search over the joint types, with a second
//!                 pass that counts every failure, and a direct test with
//!                 the function phi_T
//!   second-pass   a test of the function `vanishes_on_all_translates` of
//!                 the crate on a function that is not zero on a translate
//!   windows FIELD [ROUNDS]
//!                 all single generators with 3 points over F_2 or F_3
//!                 (FIELD = 2 or 3), on all structures S with 4 points:
//!                 certificates by translates inside random windows with at
//!                 most 20 points
//!   squares FIELD [ROUNDS]
//!                 the same for the 8 squares with 4 points as generators

use local_coefficients::evans::{Omega, OmegaSpan};
use local_coefficients::field::{Field, Rng, F2, F3};
use local_coefficients::instance::{all_generators, run_instance, Settings};
use local_coefficients::linalg::{span, sparse_dot, Echelon, Quotient, SparseRow};
use local_coefficients::local::{local_data, local_side, Generator, LocalKey, PointSet};
use local_coefficients::primitive::primitive_on_tuples;
use local_coefficients::structure::{mask_of, points_of, subsets, Structure};
use local_coefficients::theory::{check_hereditary, check_one_point_amalgamation, search_joint_types, types, Slot, Theory};
use local_coefficients::window::window_trace;
use std::collections::{BTreeSet, HashMap, HashSet};

// ---------------------------------------------------------------------
// A verbatim copy of the theory `TwoGraph` of `refute_nonfree_cocycle.rs`
// (the function `old_points` and the lines from `struct TwoGraph` to the end
// of `impl Theory for TwoGraph`).
// ---------------------------------------------------------------------

/// The old points of a structure with the new point `p`.
fn old_points(s : &Structure, p : usize) -> Vec<usize> {
    (0..s.size()).filter(|&q| q != p).collect()
}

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

// ---------------------------------------------------------------------
// Brute force: sets of 3-subsets of {0, ..., n - 1}.
// ---------------------------------------------------------------------

fn choose(n : usize, k : usize) -> usize {
    if k > n {
        return 0;
    }
    (0..k).fold(1, |b, i| b * (n - i) / (i + 1))
}

/// The number of the 3-subset {x, y, z} with x < y < z. It does not depend
/// on n, and the 3-subsets of {0, ..., n - 1} have the numbers below
/// choose(n, 3).
fn triple_index(x : usize, y : usize, z : usize) -> usize {
    debug_assert!(x < y && y < z);
    choose(z, 3) + choose(y, 2) + x
}

/// The number of the 2-subset {x, y} with x < y.
fn pair_index(x : usize, y : usize) -> usize {
    debug_assert!(x < y);
    choose(y, 2) + x
}

/// The points of a bit mask, in increasing order.
fn points(mask : u32) -> Vec<usize> {
    (0..32).filter(|&i| (mask >> i) & 1 == 1).collect()
}

/// All bit masks with k bits among the lowest n bits.
fn k_subsets(n : usize, k : usize) -> Vec<u32> {
    (0..1u32 << n).filter(|m| m.count_ones() as usize == k).collect()
}

/// A set of 3-subsets of the points 0 < 1 < ... < n - 1. Bit number
/// `triple_index(x, y, z)` of `mask` says whether {x, y, z} is in the set.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
struct Hyper {
    n : usize,
    mask : u32,
}

impl Hyper {
    /// Whether the set of the three distinct points x, y, z is in the set.
    fn has(&self, x : usize, y : usize, z : usize) -> bool {
        let mut t = [x, y, z];
        t.sort();
        debug_assert!(t[0] < t[1] && t[1] < t[2] && t[2] < self.n);
        (self.mask >> triple_index(t[0], t[1], t[2])) & 1 == 1
    }

    /// The induced set of 3-subsets on `subset`, which is increasing. The
    /// point number i of the result is `subset[i]`.
    fn restrict(&self, subset : &[usize]) -> Hyper {
        let m = subset.len();
        let mut mask = 0;
        for k in 0..m {
            for j in 0..k {
                for i in 0..j {
                    if self.has(subset[i], subset[j], subset[k]) {
                        mask |= 1 << triple_index(i, j, k);
                    }
                }
            }
        }
        Hyper { n : m, mask }
    }

    /// The definition: every 4-subset contains an even number of elements.
    fn is_two_graph(&self) -> bool {
        for z in 0..self.n {
            for y in 0..z {
                for x in 0..y {
                    for w in 0..x {
                        let count = self.has(w, x, y) as u32 + self.has(w, x, z) as u32 + self.has(w, y, z) as u32 + self.has(x, y, z) as u32;
                        if count % 2 == 1 {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }

    /// The structure of the crate: the symmetric relation of arity 3.
    fn structure(&self) -> Structure {
        let mut s = Structure::discrete(&[3], self.n);
        for z in 0..self.n {
            for y in 0..z {
                for x in 0..y {
                    if self.has(x, y, z) {
                        for t in [[x, y, z], [x, z, y], [y, x, z], [y, z, x], [z, x, y], [z, y, x]] {
                            s.set(0, &t, true);
                        }
                    }
                }
            }
        }
        s
    }
}

/// All sets of 3-subsets of n points.
fn hypergraphs(n : usize) -> impl Iterator<Item = Hyper> {
    (0..1u32 << choose(n, 3)).map(move |mask| Hyper { n, mask })
}

/// The brute-force list of all two-graphs on n points.
fn two_graphs(n : usize) -> Vec<Hyper> {
    hypergraphs(n).filter(|h| h.is_two_graph()).collect()
}

/// The lists for n = 0, ..., max.
fn lists(max : usize) -> Vec<Vec<Hyper>> {
    (0..=max).map(two_graphs).collect()
}

// ---------------------------------------------------------------------
// Part `lists`.
// ---------------------------------------------------------------------

fn part_lists() -> bool {
    println!("lists: the numbers of two-graphs on n points, by brute force");
    let counts : Vec<usize> = (0..=6).map(|n| two_graphs(n).len()).collect();
    // 2^((n - 1)(n - 2) / 2): a two-graph is determined by the graph e_p.
    let expected : Vec<usize> = (0..=6usize).map(|n| if n == 0 { 1 } else { 1 << choose(n - 1, 2) }).collect();
    let ok = counts == expected;
    println!("  n = 0, ..., 6: {counts:?}; expected {expected:?}; equal: {ok}");
    ok
}

// ---------------------------------------------------------------------
// Part `theory`.
// ---------------------------------------------------------------------

fn part_theory() -> bool {
    println!("theory: the theory TwoGraph (verbatim copy) against the brute-force list");
    let theory = TwoGraph;
    let mut ok = true;
    for n in 0..=6 {
        let brute : BTreeSet<Structure> = two_graphs(n).iter().map(|h| h.structure()).collect();
        let listed = types(&theory, n);
        let listed_set : BTreeSet<Structure> = listed.iter().cloned().collect();
        let equal = listed.len() == listed_set.len() && listed_set == brute;
        println!("  n = {n}: types gives {} structures, {} distinct; brute force gives {}; the two sets are equal: {equal}", listed.len(), listed_set.len(), brute.len());
        ok &= equal;
    }
    for n in 0..=6 {
        let (mut count, mut wrong) = (0usize, 0usize);
        for h in hypergraphs(n) {
            count += 1;
            if theory.admits(&h.structure()) != h.is_two_graph() {
                wrong += 1;
            }
        }
        println!("  n = {n}: admits agrees with the definition on {} of {count} sets of 3-subsets", count - wrong);
        ok &= wrong == 0;
    }
    // Seven points: the list of all sets of 3-subsets is too long. The
    // number of two-graphs is 2^15 (a two-graph is determined by its graph
    // at one point, and every graph occurs).
    let seven = types(&theory, 7);
    let seven_set : BTreeSet<&Structure> = seven.iter().collect();
    let seven_ok = seven.len() == 1 << 15 && seven_set.len() == seven.len() && seven.iter().all(|s| theory.admits(s));
    println!("  n = 7: types gives {} structures, {} distinct, all accepted by admits; expected 2^15 = {}: {seven_ok}", seven.len(), seven_set.len(), 1 << 15);
    ok &= seven_ok;
    // Relations that are not sets of 3-subsets.
    let mut ordered = Structure::discrete(&[3], 3);
    ordered.set(0, &[0, 1, 2], true);
    let mut repeated = Structure::discrete(&[3], 2);
    for t in [[0, 0, 1], [0, 1, 0], [1, 0, 0]] {
        repeated.set(0, &t, true);
    }
    let rejected = !theory.admits(&ordered) && !theory.admits(&repeated);
    println!("  admits rejects a relation that is not symmetric and a relation with a repeated point: {rejected}");
    ok &= rejected;
    for n in 0..=5 {
        let larger = two_graphs(n + 1);
        let (mut cases, mut wrong, mut total) = (0usize, 0usize, 0usize);
        for h in two_graphs(n) {
            let s = h.structure();
            for pos in 0..=n {
                let old : Vec<usize> = (0..=n).filter(|&q| q != pos).collect();
                let mut expected : Vec<Structure> = larger.iter().filter(|u| u.restrict(&old) == h).map(|u| u.structure()).collect();
                expected.sort();
                let mut found = theory.extensions(&s, pos);
                found.sort();
                cases += 1;
                total += found.len();
                if found != expected {
                    wrong += 1;
                }
            }
        }
        println!("  n = {n}: extensions by one point at every position: {cases} cases, {total} extensions, {} cases equal to the brute-force list (as lists without repetition)", cases - wrong);
        ok &= wrong == 0;
    }
    let hereditary = check_hereditary(&theory, 6);
    let amalgamation = check_one_point_amalgamation(&theory, 4);
    println!("  functions of the crate: closed under substructures up to 6 points: {hereditary}; one-point amalgamation over bases with at most 4 points: amalgamation {}, strong {}", amalgamation.amalgamation, amalgamation.strong);
    ok && hereditary && amalgamation.amalgamation && amalgamation.strong
}

// ---------------------------------------------------------------------
// Part `amalgamation`.
// ---------------------------------------------------------------------

/// For every n <= 6 and every pair of sets X1, X2 with union {0, ..., n - 1}:
/// every two-graph on X1 and every two-graph on X2 that induce the same
/// two-graph on the intersection are induced by one two-graph on the union.
/// The order of the union is the order of the numbers, so this covers every
/// linear order on the union that extends the two given orders.
fn part_amalgamation() -> bool {
    println!("amalgamation: two-graphs B1 on X1 and B2 on X2 that agree on the intersection, union {{0, ..., n - 1}}");
    let all = lists(6);
    let mut ok = true;
    for n in 0..=6usize {
        let (mut patterns, mut problems, mut failures) = (0usize, 0usize, 0usize);
        // Each point is in X1 only (digit 0), in X2 only (1), or in both (2).
        for code in 0..3usize.pow(n as u32) {
            let digit = |i : usize| (code / 3usize.pow(i as u32)) % 3;
            let x1 : Vec<usize> = (0..n).filter(|&i| digit(i) != 1).collect();
            let x2 : Vec<usize> = (0..n).filter(|&i| digit(i) != 0).collect();
            // The positions of the common points inside X1 and inside X2.
            let common1 : Vec<usize> = (0..x1.len()).filter(|&i| digit(x1[i]) == 2).collect();
            let common2 : Vec<usize> = (0..x2.len()).filter(|&i| digit(x2[i]) == 2).collect();
            let achieved : HashSet<(Hyper, Hyper)> = all[n].iter().map(|u| (u.restrict(&x1), u.restrict(&x2))).collect();
            for b1 in &all[x1.len()] {
                let base = b1.restrict(&common1);
                for b2 in &all[x2.len()] {
                    if b2.restrict(&common2) == base {
                        problems += 1;
                        if !achieved.contains(&(*b1, *b2)) {
                            failures += 1;
                        }
                    }
                }
            }
            patterns += 1;
        }
        println!("  n = {n}: {patterns} pairs (X1, X2), {problems} amalgamation problems, {failures} without a two-graph on the union");
        ok &= failures == 0;
    }
    ok
}

// ---------------------------------------------------------------------
// Part `conditions`.
// ---------------------------------------------------------------------

/// (C1): for all values s = [R(x', y', z')] and t there is a two-graph on
/// x' < {y', z'} < w with [R(x', y', w)] = [R(x', z', w)] = t.
/// (C2): for all values s = [R(x', y', z')] and t there is a two-graph on
/// w < {x', y'} < z' with [R(w, x', z')] = [R(w, y', z')] = t.
fn part_conditions() -> bool {
    println!("conditions: (C1) and (C2) of Lemma 3.4, on the two-graphs with 4 points");
    let four = two_graphs(4);
    let mut ok = true;
    for s in [false, true] {
        for t in [false, true] {
            // (C1): x' = 0, {y', z'} = {1, 2}, w = 3.
            let c1 = four.iter().filter(|u| u.has(0, 1, 2) == s && u.has(0, 1, 3) == t && u.has(0, 2, 3) == t).count();
            // (C2): w = 0, {x', y'} = {1, 2}, z' = 3.
            let c2 = four.iter().filter(|u| u.has(1, 2, 3) == s && u.has(0, 1, 3) == t && u.has(0, 2, 3) == t).count();
            println!("  s = {}, t = {}: two-graphs for (C1): {c1}; for (C2): {c2}", s as u8, t as u8);
            ok &= c1 > 0 && c2 > 0;
        }
    }
    ok
}

// ---------------------------------------------------------------------
// Part `primitive`.
// ---------------------------------------------------------------------

/// An orbit of pairs of increasing m-tuples: the two-graph on the points of
/// both tuples, and the sets of the points of the first and of the second
/// tuple. By homogeneity, two pairs of tuples are in the same orbit if and
/// only if these data are equal.
type Orbital = (Hyper, u32, u32);

fn orbital_of(u : &Hyper, a : u32, b : u32) -> Orbital {
    let used = points(a | b);
    let mark = |set : u32| used.iter().enumerate().filter(|(_, p)| (set >> **p) & 1 == 1).fold(0u32, |m, (i, _)| m | (1 << i));
    (u.restrict(&used), mark(a), mark(b))
}

/// The orbitals of the increasing m-tuples and their compositions.
struct Orbitals {
    m : usize,
    list : Vec<Orbital>,
    /// `composition[i][k]`: the set of the orbitals of the pairs (a, c) such
    /// that (a, b) is in the orbital i and (b, c) is in the orbital k for
    /// some tuple b.
    composition : Vec<Vec<u64>>,
    converse : Vec<usize>,
    identity : usize,
}

impl Orbitals {
    /// Correctness of the compositions. If (a, b) is in i and (b, c) is in k,
    /// then the two-graph on the at most 3 m points of a, b, c is in the
    /// brute-force list, and the loop visits it. Conversely, if a two-graph U
    /// on the points of a, b, c gives the orbitals i, k and j for (a, b),
    /// (b, c) and (a, c), then every pair (a', c') of the orbital j has a
    /// tuple b' with (a', b') in i and (b', c') in k: the structure U with
    /// the order of the numbers is in the age, so it embeds over a' and c'
    /// (extension property).
    fn new(m : usize, all : &[Vec<Hyper>]) -> Self {
        let mut list : Vec<Orbital> = Vec::new();
        let mut index : HashMap<Orbital, usize> = HashMap::new();
        for k in m..=2 * m {
            let full = (1u32 << k) - 1;
            for u in &all[k] {
                for &a in &k_subsets(k, m) {
                    for &b in &k_subsets(k, m) {
                        if a | b == full {
                            index.insert((*u, a, b), list.len());
                            list.push((*u, a, b));
                        }
                    }
                }
            }
        }
        assert!(list.len() <= 64, "too many orbitals for a bit mask");
        let mut composition = vec![vec![0u64; list.len()]; list.len()];
        for n in m..=3 * m {
            let full = (1u32 << n) - 1;
            let sets = k_subsets(n, m);
            for u in &all[n] {
                for &a in &sets {
                    for &b in &sets {
                        for &c in &sets {
                            if a | b | c == full {
                                let (i, k, j) = (index[&orbital_of(u, a, b)], index[&orbital_of(u, b, c)], index[&orbital_of(u, a, c)]);
                                composition[i][k] |= 1 << j;
                            }
                        }
                    }
                }
            }
        }
        let converse : Vec<usize> = list.iter().map(|(u, a, b)| index[&(*u, *b, *a)]).collect();
        let identity = list.iter().position(|(_, a, b)| a == b).unwrap();
        Orbitals { m, list, composition, converse, identity }
    }

    /// The coordinates at which the two tuples of the orbital agree.
    fn agreement(&self, i : usize) -> u32 {
        let (_, a, b) = &self.list[i];
        let (a, b) = (points(*a), points(*b));
        (0..self.m).filter(|&t| a[t] == b[t]).fold(0, |mask, t| mask | (1 << t))
    }

    /// The relation "equal at the coordinates of J".
    fn equality_on(&self, coordinates : u32) -> u64 {
        (0..self.list.len()).filter(|&i| self.agreement(i) & coordinates == coordinates).fold(0, |set, i| set | (1 << i))
    }

    /// The smallest set of orbitals that contains `generators` and the
    /// identity and is closed under converse and composition. This is the
    /// invariant equivalence relation generated by `generators`.
    fn closure(&self, generators : u64) -> u64 {
        let mut relation = generators | (1 << self.identity);
        loop {
            let mut next = relation;
            for i in (0..self.list.len()).filter(|&i| (relation >> i) & 1 == 1) {
                next |= 1 << self.converse[i];
                for k in (0..self.list.len()).filter(|&k| (relation >> k) & 1 == 1) {
                    next |= self.composition[i][k];
                }
            }
            if next == relation {
                return relation;
            }
            relation = next;
        }
    }

    /// All invariant equivalence relations: the relations generated by one
    /// orbital, and their joins. Every invariant equivalence relation is the
    /// join of the relations generated by its orbitals.
    fn all_relations(&self) -> Vec<u64> {
        let mut relations : Vec<u64> = Vec::new();
        for i in 0..self.list.len() {
            let relation = self.closure(1 << i);
            if !relations.contains(&relation) {
                relations.push(relation);
            }
        }
        loop {
            let mut added = false;
            for x in relations.clone() {
                for y in relations.clone() {
                    let join = self.closure(x | y);
                    if !relations.contains(&join) {
                        relations.push(join);
                        added = true;
                    }
                }
            }
            if !added {
                relations.sort_by_key(|r| r.count_ones());
                return relations;
            }
        }
    }
}

fn part_primitive() -> bool {
    println!("primitive: invariant equivalence relations on increasing tuples, by composition of orbitals (brute-force lists up to 6 points)");
    let all = lists(6);
    let mut ok = true;
    for m in 1..=2usize {
        let orbitals = Orbitals::new(m, &all);
        let by_size : Vec<usize> = (m..=2 * m).map(|k| orbitals.list.iter().filter(|(u, _, _)| u.n == k).count()).collect();
        println!("  length {m}: {} orbitals; by number of points {:?}", orbitals.list.len(), by_size);
        let relations = orbitals.all_relations();
        let mut every_one_is_equality = true;
        for relation in &relations {
            let common = (0..orbitals.list.len()).filter(|&i| (relation >> i) & 1 == 1).fold(u32::MAX, |mask, i| mask & orbitals.agreement(i)) & ((1u32 << m) - 1);
            let is_equality = *relation == orbitals.equality_on(common);
            every_one_is_equality &= is_equality;
            let coordinates : Vec<usize> = points(common).iter().map(|t| t + 1).collect();
            println!("    relation with {} orbitals: its pairs agree at the coordinates J = {:?}; it is J-equality: {is_equality}", relation.count_ones(), coordinates);
        }
        let expected = 1usize << m;
        println!("    {} invariant equivalence relations; expected {expected}; every one is J-equality: {every_one_is_equality}", relations.len());
        ok &= every_one_is_equality && relations.len() == expected;
        // The test of the crate, on the copy of the theory.
        let result = primitive_on_tuples(&TwoGraph, m);
        println!("    test of the crate (primitive_on_tuples): primitive {} ({} orbits, at most {} orbitals)", result.exotic.is_none(), result.orbits, result.orbitals);
        ok &= result.exotic.is_none() && result.orbitals == orbitals.list.len();
    }
    ok
}

// ---------------------------------------------------------------------
// Part `cocycle`.
// ---------------------------------------------------------------------

/// The rank over F_2 of vectors given as bit masks.
fn rank_f2(vectors : &[u32]) -> usize {
    let mut basis : Vec<u32> = Vec::new();
    for &v in vectors {
        let mut x = v;
        for &b in &basis {
            x = x.min(x ^ b);
        }
        if x != 0 {
            basis.push(x);
        }
    }
    basis.len()
}

/// The vectors of D over F_2 with support in n points, as sets of pairs:
/// row sum = column sum at a point means that the point is in an even
/// number of pairs.
fn even_sets_of_pairs(n : usize) -> Vec<u32> {
    let incident : Vec<u32> = (0..n).map(|p| (0..n).filter(|&q| q != p).fold(0u32, |m, q| m | (1 << pair_index(p.min(q), p.max(q))))).collect();
    (0..1u32 << choose(n, 2)).filter(|v| incident.iter().all(|m| (v & m).count_ones() % 2 == 0)).collect()
}

/// For a set H of 3-subsets and a point p: the set of the pairs {x, y} with
/// x, y != p and {p, x, y} in H. This is the graph e_p.
fn derived_graph(h : &Hyper, p : usize) -> u32 {
    let mut mask = 0;
    for y in 0..h.n {
        for x in 0..y {
            if x != p && y != p && h.has(p, x, y) {
                mask |= 1 << pair_index(x, y);
            }
        }
    }
    mask
}

/// Whether the number of pairs {x, y} of v with {p, x, y} in H has the same
/// parity for all points p, for every v of `even`.
fn apex_independent(h : &Hyper, even : &[u32]) -> bool {
    let graphs : Vec<u32> = (0..h.n).map(|p| derived_graph(h, p)).collect();
    even.iter().all(|v| graphs.iter().all(|e| (v & e).count_ones() % 2 == (v & graphs[0]).count_ones() % 2))
}

fn part_cocycle() -> bool {
    println!("cocycle: phi_T over F_2; phi_p(v) = number of pairs {{x, y}} of v with {{p, x, y}} in R, modulo 2");
    let mut ok = true;
    for n in 3..=6usize {
        let even = even_sets_of_pairs(n);
        let mut triangles : Vec<(usize, usize, usize, u32)> = Vec::new();
        for z in 0..n {
            for y in 0..z {
                for x in 0..y {
                    triangles.push((x, y, z, (1 << pair_index(x, y)) | (1 << pair_index(x, z)) | (1 << pair_index(y, z))));
                }
            }
        }
        let dimension = choose(n - 1, 2);
        let rank = rank_f2(&triangles.iter().map(|t| t.3).collect::<Vec<_>>());
        let spaces = even.len() == 1 << dimension && rank == dimension;
        let (mut count, mut independent, mut boundaries, mut below) = (0usize, 0usize, 0usize, 0usize);
        for u in two_graphs(n) {
            count += 1;
            let graphs : Vec<u32> = (0..n).map(|p| derived_graph(&u, p)).collect();
            if apex_independent(&u, &even) {
                independent += 1;
            }
            // phi(bd(x, y, z)) = [R(x, y, z)], with every apex p.
            if triangles.iter().all(|&(x, y, z, v)| graphs.iter().all(|e| ((v & e).count_ones() % 2 == 1) == u.has(x, y, z))) {
                boundaries += 1;
            }
            // The formula of the report: for an apex p below the support,
            // phi(v) = sum of v(x, y) T(p, x, y). All apexes below the
            // support give the same value.
            let formula = |v : u32, p : usize| -> u32 {
                let mut sum = 0;
                for y in 0..n {
                    for x in 0..y {
                        if (v >> pair_index(x, y)) & 1 == 1 && u.has(p, x, y) {
                            sum += 1;
                        }
                    }
                }
                sum % 2
            };
            let lowest = |v : u32| (0..n).find(|&p| (0..n).any(|q| q != p && (v >> pair_index(p.min(q), p.max(q))) & 1 == 1)).unwrap_or(n);
            if even.iter().all(|&v| (0..lowest(v)).all(|p| formula(v, p) == formula(v, 0) && formula(v, p) == (v & graphs[p]).count_ones() % 2)) {
                below += 1;
            }
        }
        println!("  n = {n}: D has 2^{dimension} vectors with support in n points and is spanned by the boundaries: {spaces}");
        println!("         two-graphs: {count}; phi_p does not depend on p: {independent}; phi(bd(x, y, z)) = [R(x, y, z)] for all triples: {boundaries}; the formula with an apex below the support agrees: {below}");
        ok &= spaces && independent == count && boundaries == count && below == count;
    }
    // A control of the test: for a set of 3-subsets that is not a two-graph,
    // the value depends on the apex.
    for n in 4..=5usize {
        let even = even_sets_of_pairs(n);
        let (mut independent, mut independent_two_graphs, mut total) = (0usize, 0usize, 0usize);
        for h in hypergraphs(n) {
            total += 1;
            if apex_independent(&h, &even) {
                independent += 1;
                if h.is_two_graph() {
                    independent_two_graphs += 1;
                }
            }
        }
        println!("  control, n = {n}: {total} sets of 3-subsets; phi_p does not depend on p for {independent} of them; {independent_two_graphs} of these are two-graphs; number of two-graphs: {}", two_graphs(n).len());
        ok &= independent == independent_two_graphs && independent == two_graphs(n).len();
    }
    ok
}

// ---------------------------------------------------------------------
// Part `local`.
// ---------------------------------------------------------------------

fn pair(x : usize, y : usize) -> PointSet {
    mask_of(&[x, y])
}

/// The sets E_Q of the subspace generated by g = bd(x', y', z') for a triple
/// outside R, and the local side on all two-graphs with at most 5 points,
/// computed by `local_data` and `local_side` of the crate.
fn part_local<F : Field>() -> bool {
    println!("local: the sets E_Q of the subspace generated by bd of a triple outside R, over {}", F::field_name());
    let three = two_graphs(3);
    let outside = three.iter().find(|h| !h.has(0, 1, 2)).unwrap().structure();
    let entries = [(1usize, 2usize, 1i64), (0, 2, -1), (0, 1, 1)];
    let coefficients : Vec<(PointSet, F)> = entries.iter().map(|&(x, y, c)| (pair(x, y), F::from_int(c))).collect();
    let g = Generator::new(&outside, &coefficients);
    let data = local_data(&[g], 2, true);
    let mut ok = true;
    let mut orbits : Vec<&Structure> = data.spans.keys().collect();
    orbits.sort_by_key(|q| q.size());
    for q in orbits {
        let vectors = &data.spans[q];
        let keys : Vec<LocalKey> = vectors.iter().flat_map(|v| v.keys().cloned()).collect::<BTreeSet<_>>().into_iter().collect();
        let rows : Vec<Vec<F>> = vectors.iter().map(|v| keys.iter().map(|k| v.get(k).cloned().unwrap_or(F::zero())).collect()).collect();
        let rank = span(&rows, keys.len()).rank();
        let injections : Vec<u32> = keys.iter().map(|k| k.iota).collect();
        println!("  Q with {} points: entries (O, iota) with iota = {:?} (bit masks of positions); spanning vectors {:?}; dimension of E_Q: {rank}", q.size(), injections, rows);
        ok &= rank == 1;
        if q.size() == 1 {
            // E_Q is the line spanned by (1, 1).
            ok &= keys.len() == 2 && rows.iter().all(|r| r[0] == r[1]);
        }
    }
    ok &= data.spans.len() == 3;
    for n in 0..=5usize {
        let columns = subsets(n, 2);
        let (mut count, mut good) = (0usize, 0usize);
        for h in two_graphs(n) {
            count += 1;
            let s = h.structure();
            let basis = local_side(&data, &s);
            let expected = if n == 0 { 0 } else { choose(n - 1, 2) };
            // Row sum = column sum at every point, for every basis vector.
            let balanced = basis.iter().all(|v| {
                (0..n).all(|p| {
                    let mut difference = F::zero();
                    for (a, value) in columns.iter().zip(v) {
                        let ends = points_of(*a);
                        if ends[0] == p {
                            difference = difference.add(value);
                        }
                        if ends[1] == p {
                            difference = difference.sub(value);
                        }
                    }
                    difference.is_zero()
                })
            });
            // The boundary of every triple is in the local side.
            let local = span(&basis, columns.len());
            let mut all_boundaries = true;
            for z in 0..n {
                for y in 0..z {
                    for x in 0..y {
                        let u : Vec<F> = columns.iter().map(|&a| entries.iter().find(|&&(i, j, _)| pair([x, y, z][i], [x, y, z][j]) == a).map_or(F::zero(), |&(_, _, c)| F::from_int(c))).collect();
                        all_boundaries &= local.contains(&u);
                    }
                }
            }
            if basis.len() == expected && balanced && all_boundaries {
                good += 1;
            }
        }
        println!("  n = {n}: {count} two-graphs S; the local side on S is D (dimension {}, row sum = column sum, contains all boundaries) for {good} of them", if n == 0 { 0 } else { choose(n - 1, 2) });
        ok &= good == count;
    }
    ok
}

// ---------------------------------------------------------------------
// Part `windows`.
// ---------------------------------------------------------------------

/// A random set of k points among n points, in increasing order.
fn random_subset(n : usize, k : usize, rng : &mut Rng) -> Vec<usize> {
    let mut chosen : Vec<usize> = Vec::new();
    while chosen.len() < k {
        let p = rng.below(n);
        if !chosen.contains(&p) {
            chosen.push(p);
        }
    }
    chosen.sort();
    chosen
}

/// A random two-graph on n points that induces `s` on the points of
/// `inside`. It is the two-graph of a graph e: a 3-subset is in it if and
/// only if e has an odd number of edges in it. On the points of `inside`,
/// e is the graph of `s` at its first point. Every other pair is an edge
/// with probability `eighths` / 8.
fn random_window(s : &Hyper, n : usize, inside : &[usize], eighths : usize, rng : &mut Rng) -> Structure {
    let place = |p : usize| inside.iter().position(|&q| q == p);
    let mut edge = vec![vec![false; n]; n];
    for y in 0..n {
        for x in 0..y {
            let value = match (place(x), place(y)) {
                (Some(i), Some(j)) => i != 0 && s.has(0, i, j),
                _ => rng.below(8) < eighths,
            };
            edge[x][y] = value;
            edge[y][x] = value;
        }
    }
    let mut u = Structure::discrete(&[3], n);
    for z in 0..n {
        for y in 0..z {
            for x in 0..y {
                if edge[x][y] ^ edge[x][z] ^ edge[y][z] {
                    for t in [[x, y, z], [x, z, y], [y, x, z], [y, z, x], [z, x, y], [z, y, x]] {
                        u.set(0, &t, true);
                    }
                }
            }
        }
    }
    u
}

/// The R-values of a structure with 3 or 4 points, for the output.
fn values(s : &Structure) -> Vec<u8> {
    let n = s.size();
    let mut out = Vec::new();
    for z in 0..n {
        for y in 0..z {
            for x in 0..y {
                out.push(s.holds(0, &[x, y, z]) as u8);
            }
        }
    }
    out
}

/// All single generators with 3 points (up to a scalar), on all structures S
/// with 4 points. If `squares` is true, the generators are instead the
/// squares (a, b) - (a, b') - (a', b) + (a', b') on the 8 structures with
/// the 4 points a < a' < b < b'.
///
/// For each instance: the dimension of the local side, and the dimension of
/// the span of the translates inside random windows, intersected with the
/// vectors with support in S. If the two dimensions are equal, the instance
/// is exact; this needs no assumption. For the other instances and
/// generators with 3 points, the function `run_instance` of the crate gives
/// its result. For squares, the complete search of the crate takes minutes
/// for one instance, so these instances are only listed.
fn part_windows<F : Field>(rounds : usize, squares : bool) -> bool {
    println!("windows: {} over {}, S with 4 points, at most {rounds} random windows for each instance", if squares { "the 8 squares as single generators" } else { "single generators with 3 points" }, F::field_name());
    let theory = TwoGraph;
    let tests = two_graphs(4);
    let generators : Vec<Generator<F>> = if squares {
        let minus = F::from_int(-1);
        tests.iter().map(|h| Generator::new(&h.structure(), &[(pair(0, 2), F::one()), (pair(0, 3), minus.clone()), (pair(1, 2), minus.clone()), (pair(1, 3), F::one())])).collect()
    } else {
        all_generators::<F>(&theory, 2, 3)
    };
    let mut rng = Rng::new(1);
    let (mut instances, mut exact, mut counterexamples, mut undecided) = (0usize, 0usize, 0usize, 0usize);
    // `windows_used[k]`: the number of instances with a certificate after
    // exactly k windows.
    let mut windows_used = vec![0usize; rounds + 1];
    for g in &generators {
        let data = local_data(std::slice::from_ref(g), 2, true);
        for s in &tests {
            let structure = s.structure();
            let local = local_side(&data, &structure);
            let local_span = span(&local, 6);
            let mut certified : Echelon<F> = Echelon::new(6);
            let mut used = 0;
            for round in 0..rounds {
                if certified.rank() == local.len() {
                    break;
                }
                let n = [4, 7, 10, 13, 16, 20][round % 6];
                let eighths = [4, 1, 7, 2, 6][round % 5];
                let inside = random_subset(n, 4, &mut rng);
                let u = random_window(s, n, &inside, eighths, &mut rng);
                assert!(theory.admits(&u), "the window is not a two-graph");
                assert!(u.induced(&inside) == structure, "the window does not induce S");
                for v in window_trace(&u, &inside, std::slice::from_ref(g), 2) {
                    assert!(local_span.contains(&v), "a combination of translates is outside the local side");
                    certified.insert(v);
                }
                used = round + 1;
            }
            instances += 1;
            if certified.rank() == local.len() {
                exact += 1;
                windows_used[used] += 1;
                continue;
            }
            let coefficients : Vec<(Vec<usize>, F)> = g.coefficients.iter().map(|(a, x)| (points_of(*a), x.clone())).collect();
            print!(
                "  not certified after {used} windows: generator with R-values {:?}, coefficients {:?}; S with R-values (012, 013, 023, 123) = {:?}; dim local side {}, dim certified {}",
                values(&g.support),
                coefficients,
                values(&structure),
                local.len(),
                certified.rank()
            );
            if squares {
                println!();
                undecided += 1;
                continue;
            }
            // The result of the crate, with a complete search.
            let mut settings = Settings::new(2);
            settings.limit = 3_000_000;
            let report = run_instance(&theory, std::slice::from_ref(g), &data, &structure, &settings, &mut rng);
            println!("; crate: dim omega {:?}, status {:?}", report.omega, report.status);
            match report.status {
                local_coefficients::instance::Status::Counterexample => counterexamples += 1,
                local_coefficients::instance::Status::Certificate => exact += 1,
                _ => undecided += 1,
            }
        }
    }
    let histogram : Vec<(usize, usize)> = windows_used.iter().copied().enumerate().filter(|(_, count)| *count > 0).collect();
    println!("  certificates by number of windows (windows, instances): {histogram:?}; the sizes of the windows are 4, 7, 10, 13, 16, 20, 4, ...");
    println!("  {}: {} generators, {instances} instances; exact with a certificate: {exact}; not exact (complete search of the crate): {counterexamples}; undecided: {undecided}", F::field_name(), generators.len());
    undecided == 0
}

// ---------------------------------------------------------------------
// Part `separation`.
// ---------------------------------------------------------------------

/// The result of `separate`.
struct Separation {
    /// The number of joint types of S and the support of the generator.
    joint_types : usize,
    /// The dimension of the span of Omega_S of the translates.
    rank : usize,
    /// Whether a separating function was found.
    found : bool,
    /// The value of the separating function at u.
    value_is_one : bool,
    /// The number of joint types of the second pass, and the number of them
    /// on which the separating function is not zero.
    second_pass : usize,
    failures : usize,
    /// The number of joint types on which the direct test with phi fails.
    phi_failures : usize,
}

/// The value Phi_p of Lemma 6.7 of the check report, over F_2, for a set of
/// pairs of the structure `u`: the number of the pairs {x, y} without p such
/// that {p, x, y} is in R, modulo 2.
fn phi_at(u : &Structure, pairs : &[(usize, usize)], p : usize) -> bool {
    pairs.iter().filter(|&&(x, y)| x != p && y != p && u.holds(0, &[p, x, y])).count() % 2 == 1
}

/// Over F_2: the generator g is bd of a structure with three points, S is a
/// structure, and u is bd of the triple `triple` of S. The function visits
/// all joint types of S and the support of g twice.
///
/// First pass: Omega_S of one translate for each joint type, and the direct
/// test: Phi_p(translate) = [R(support of g)] for every point p of the joint
/// structure. Then a separating function f for u (if there is one). Second
/// pass: f is zero on Omega_S of every translate. The second pass counts
/// every failure; it does not stop.
fn separate(theory : &dyn Theory, g : &Generator<F2>, s : &Structure, triple : [usize; 3]) -> Separation {
    let [x, y, z] = triple;
    let boundary = [(x, y), (x, z), (y, z)];
    let u : Vec<F2> = subsets(s.size(), 2).into_iter().map(|a| if boundary.iter().any(|&(i, j)| pair(i, j) == a) { F2::one() } else { F2::zero() }).collect();
    let expected = g.support.holds(0, &[0, 1, 2]);
    let mut omega = Omega::new(s, 2);
    let mut quotient : Quotient<F2> = Quotient::new();
    let (mut joint_types, mut phi_failures) = (0usize, 0usize);
    for j in 0..=g.support.size() {
        search_joint_types(theory, s, &g.support, j, false, &mut |joint| {
            let row = omega.row(g, &joint.u, &joint.s_points, &joint.b_points);
            quotient.insert(&row);
            joint_types += 1;
            // The pairs of the translate, and the pairs of u, in the joint structure.
            let b = &joint.b_points;
            let translate = [(b[0], b[1]), (b[0], b[2]), (b[1], b[2])];
            let sp = &joint.s_points;
            let witness = [(sp[x], sp[y]), (sp[x], sp[z]), (sp[y], sp[z])];
            let good = (0..joint.u.size()).all(|p| phi_at(&joint.u, &translate, p) == expected && phi_at(&joint.u, &witness, p) != expected);
            if !good {
                phi_failures += 1;
            }
            true
        });
    }
    let target = omega.inside_vector(&u);
    let rank = quotient.rank();
    let Some(f) = quotient.separating_function(&target) else {
        return Separation { joint_types, rank, found : false, value_is_one : false, second_pass : 0, failures : 0, phi_failures };
    };
    let value_is_one = sparse_dot(&f, &target) == F2::one();
    let (mut second_pass, mut failures) = (0usize, 0usize);
    for j in 0..=g.support.size() {
        search_joint_types(theory, s, &g.support, j, false, &mut |joint| {
            let row = omega.row(g, &joint.u, &joint.s_points, &joint.b_points);
            second_pass += 1;
            if !sparse_dot(&f, &row).is_zero() {
                failures += 1;
            }
            true
        });
    }
    Separation { joint_types, rank, found : true, value_is_one, second_pass, failures, phi_failures }
}

/// Over F_2, for each of the two generators g = bd of a structure with three
/// points, and each structure S with 3 or 4 points that has a triple t with
/// [R(t)] different from [R(support of g)]: the vector u = bd(t), for the
/// first such triple t, is separated from the subspace generated by g.
fn part_separation() -> bool {
    println!("separation: over F_2, g = bd of a structure with three points, u = bd of a triple t of S with [R(t)] != [R(g)]");
    let theory = TwoGraph;
    let mut ok = true;
    let generators : Vec<Generator<F2>> = two_graphs(3).iter().map(|h| Generator::new(&h.structure(), &[(pair(0, 1), F2::one()), (pair(0, 2), F2::one()), (pair(1, 2), F2::one())])).collect();
    for g in &generators {
        let value = g.support.holds(0, &[0, 1, 2]);
        for n in 3..=4usize {
            for h in two_graphs(n) {
                let mut found : Option<[usize; 3]> = None;
                for z in 0..n {
                    for y in 0..z {
                        for x in 0..y {
                            if found.is_none() && h.has(x, y, z) != value {
                                found = Some([x, y, z]);
                            }
                        }
                    }
                }
                let Some(triple) = found else {
                    continue;
                };
                let s = h.structure();
                let result = separate(&theory, g, &s, triple);
                let good = result.found && result.value_is_one && result.failures == 0 && result.second_pass == result.joint_types && result.phi_failures == 0;
                println!(
                    "  [R(g)] = {}; S with R-values {:?}; t = {:?}: joint types {}, rank {}, separating function found: {}, its value at u is 1: {}, second pass: {} joint types, {} failures; direct test with phi: {} failures",
                    value as u8,
                    values(&s),
                    triple,
                    result.joint_types,
                    result.rank,
                    result.found,
                    result.value_is_one,
                    result.second_pass,
                    result.failures,
                    result.phi_failures
                );
                ok &= good;
            }
        }
    }
    ok
}

// ---------------------------------------------------------------------
// Part `second-pass`.
// ---------------------------------------------------------------------

/// A test of the function `OmegaSpan::vanishes_on_all_translates` of the
/// crate, which is the second pass of `evans::separation`. Over F_2, let S
/// be the structure with 4 points and no element of R, and let g be bd of a
/// triple outside R. Let f be the function that is 1 at the pair {0, 1} of S
/// and 0 at every other orbit over S. The translate of g to the points
/// 0, 1, 2 of S has the coefficient 1 at {0, 1}. So f is not zero on
/// Omega_S of this translate, and a correct second pass must report this.
fn part_second_pass() -> bool {
    println!("second-pass: the function vanishes_on_all_translates of the crate, on a function f that is not zero on a translate");
    let theory = TwoGraph;
    let s = Hyper { n : 4, mask : 0 }.structure();
    let g : Generator<F2> = Generator::new(&Hyper { n : 3, mask : 0 }.structure(), &[(pair(0, 1), F2::one()), (pair(0, 2), F2::one()), (pair(1, 2), F2::one())]);
    let generators = [g.clone()];
    let mut f : SparseRow<F2> = SparseRow::new();
    // The coordinate 0 is the first pair of S in the order of `subsets`.
    assert_eq!(subsets(4, 2)[0], pair(0, 1));
    f.insert(0, F2::one());
    let mut span = OmegaSpan::new(&theory, &s, 2);
    let complete = span.add_joint_types(&generators, false, None, usize::MAX);
    let reported = span.vanishes_on_all_translates(&generators, &f);
    // A complete pass that counts every failure, for each number j of
    // points of the translate outside S.
    let mut omega = Omega::new(&s, 2);
    let mut by_block : Vec<(usize, usize, usize)> = Vec::new();
    for j in 0..=g.support.size() {
        let (mut count, mut failures) = (0usize, 0usize);
        search_joint_types(&theory, &s, &g.support, j, false, &mut |joint| {
            let row = omega.row(&g, &joint.u, &joint.s_points, &joint.b_points);
            count += 1;
            if !sparse_dot(&f, &row).is_zero() {
                failures += 1;
            }
            true
        });
        by_block.push((j, count, failures));
    }
    let failures : usize = by_block.iter().map(|b| b.2).sum();
    println!("  the first pass is complete: {complete}");
    println!("  a complete pass: (points outside S, joint types, joint types where f is not zero) = {by_block:?}; total number of failures: {failures}");
    println!("  vanishes_on_all_translates reports that f is zero on all translates: {reported}");
    println!("  the function of the crate is correct on this input: {}", reported == (failures == 0));
    reported == (failures == 0)
}

fn main() {
    let part = std::env::args().nth(1);
    if part.as_deref() == Some("second-pass") {
        part_second_pass();
        return;
    }
    if part.as_deref() == Some("separation") {
        println!("every vector u is separated, and every test passes: {}", part_separation());
        return;
    }
    if part.as_deref() == Some("windows") || part.as_deref() == Some("squares") {
        let squares = part.as_deref() == Some("squares");
        let rounds = std::env::args().nth(3).map_or(36, |x| x.parse().unwrap());
        let decided = match std::env::args().nth(2).as_deref() {
            Some("2") => part_windows::<F2>(rounds, squares),
            Some("3") => part_windows::<F3>(rounds, squares),
            _ => {
                eprintln!("usage: check_twograph_bruteforce windows|squares 2|3 [ROUNDS]");
                return;
            }
        };
        println!("every instance is decided: {decided}");
        return;
    }
    let wanted = |name : &str| part.as_deref().is_none_or(|p| p == name);
    let mut results : Vec<(&str, bool)> = Vec::new();
    if wanted("lists") {
        results.push(("lists", part_lists()));
    }
    if wanted("theory") {
        results.push(("theory", part_theory()));
    }
    if wanted("amalgamation") {
        results.push(("amalgamation", part_amalgamation()));
    }
    if wanted("conditions") {
        results.push(("conditions", part_conditions()));
    }
    if wanted("primitive") {
        results.push(("primitive", part_primitive()));
    }
    if wanted("cocycle") {
        results.push(("cocycle", part_cocycle()));
    }
    if wanted("local") {
        results.push(("local", part_local::<F2>() & part_local::<F3>()));
    }
    println!("summary: {results:?}");
    println!("all checks passed: {}", !results.is_empty() && results.iter().all(|r| r.1));
}
