//! Task G2 of the work on imaginaries: the reconstruction step for imaginary
//! local coefficients (`proof/11c-imaginaries-reconstruction.md`, Section 9).
//!
//! Part 1 lists the invariant equivalence relations on the orbits of
//! increasing tuples of length 1 and 2, for (Q, E, <) with infinitely many
//! dense classes and for the convexly ordered equivalence relation
//! (Q^2, E, <_lex). These relations are the quotients of the orbits, so they
//! give the imaginary sorts for d <= 2. Each relation is named by the
//! coordinates that it keeps: a point a_i or its class [a_i].
//!
//! Part 2 checks, on finite complete graphs, the facts of linear algebra of
//! Lemma 8.2 of the report (4-cycles in the graph of classes).
//!
//! The counterexamples of Proposition 8.6 (characteristic 2): the program
//! computes the invariants c_Z, Phi and Psi = Phi + (sum on OE), checks that
//! the test vector lies in the imaginary local closure, and (with EXPANDED)
//! computes the bound of Evans in the expansion of (Q, E, <) by a convex order.
//!
//! Part 3 tests d = 2 on finite instances. It computes the imaginary local
//! closure W^eq ∩ V_S with the imaginary sorts of Part 1, the local closure
//! Ŵ ∩ V_S of the note, and a lower bound for W ∩ V_S by translates in windows
//! (and, for the Ramsey structure, the bound of Evans, which is exact). Every
//! vector of a window must lie in W^eq ∩ V_S; the program checks this. With
//! EXPANDED, every instance of (Q, E, <) without a certificate also gets the
//! bound of Evans in the expansion by a convex order <': a vector outside this
//! bound is not in W (this needs nothing); if the age of the expansion is a
//! Ramsey class, the bound is W ∩ V_S.
//!
//! Usage: cargo run --release --example imaginaries_reconstruction [N]
//! (N generators of each size; default 60). Environment variables: ONLY
//! (eq2, eq3, eq5, conv2, conv3), MAXK and MAXS (largest generator and test
//! structure), ATTEMPTS and LARGEST (windows), EXPANDED, SHOW_UNDECIDED,
//! COUNTEREXAMPLE (only the counterexamples), SPECIAL (large windows for one
//! instance over F_5).

use local_coefficients::evans::OmegaSpan;
use local_coefficients::field::{Field, Fp, Rng, F2, F3};
use local_coefficients::instance::{all_generators, sample};
use local_coefficients::linalg::{nullspace, Echelon};
use local_coefficients::local::{Generator, PointSet};
use local_coefficients::primitive::Orbitals;
use local_coefficients::structure::{mask_of, points_of, subsets, Structure};
use local_coefficients::theories::OrderedEquivalence;
use local_coefficients::theory::{random_window, sparse_window, types, Slot, Theory};
use local_coefficients::window::window_trace;
use std::collections::{BTreeMap, BTreeSet};

type F5 = Fp<5>;

// ---------------------------------------------------------------------------
// The convexly ordered equivalence relation (copied from imaginaries_d1.rs).
// ---------------------------------------------------------------------------

/// Whether relation 0 is an equivalence relation on distinct points.
fn is_equivalence(s : &Structure) -> bool {
    let n = s.size();
    for a in 0..n {
        if s.holds(0, &[a, a]) {
            return false;
        }
        for b in 0..n {
            if s.holds(0, &[a, b]) != s.holds(0, &[b, a]) {
                return false;
            }
            if a == b || !s.holds(0, &[a, b]) {
                continue;
            }
            for c in 0..n {
                if c != a && c != b && s.holds(0, &[b, c]) && !s.holds(0, &[a, c]) {
                    return false;
                }
            }
        }
    }
    true
}

/// The slot "the new point p and the old point q are equivalent, or not".
fn pair_slot(p : usize, q : usize) -> Slot {
    vec![vec![], vec![(0, vec![p, q]), (0, vec![q, p])]]
}

/// (Q^2, E, <_lex): finite ordered sets with an equivalence relation with
/// convex classes. Ramsey: Kechris, Pestov and Todorcevic, Theorem 6.6 and
/// Corollary 6.8.
struct ConvexClasses;

impl Theory for ConvexClasses {
    fn name(&self) -> &'static str {
        "(Q^2, E, <_lex), convex classes"
    }

    fn arities(&self) -> Vec<usize> {
        vec![2]
    }

    fn admits(&self, s : &Structure) -> bool {
        if !is_equivalence(s) {
            return false;
        }
        let n = s.size();
        for a in 0..n {
            for c in a + 2..n {
                if s.holds(0, &[a, c]) && (a + 1..c).any(|b| !s.holds(0, &[a, b])) {
                    return false;
                }
            }
        }
        true
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        (0..s.size()).filter(|&q| q != p).map(|q| pair_slot(p, q)).collect()
    }

    fn is_ramsey(&self) -> bool {
        true
    }
}

/// The class of every point of a finite structure, as the smallest point of
/// the class.
fn class_of(s : &Structure) -> Vec<usize> {
    let n = s.size();
    (0..n).map(|a| (0..n).find(|&b| b == a || s.holds(0, &[a, b])).unwrap()).collect()
}

// ---------------------------------------------------------------------------
// Part 1: the invariant equivalence relations on orbits of tuples.
// ---------------------------------------------------------------------------

/// All invariant equivalence relations on the orbit of `orbitals`.
///
/// Correctness: every invariant equivalence relation is the join of the
/// relations generated by its orbitals. The list starts with the relations
/// generated by one orbital and adds joins until nothing changes.
fn all_relations(orbitals : &mut Orbitals) -> Vec<BTreeSet<usize>> {
    let mut relations : Vec<BTreeSet<usize>> = Vec::new();
    for i in 0..orbitals.len() {
        let r = orbitals.closure(&BTreeSet::from([i]));
        if !relations.contains(&r) {
            relations.push(r);
        }
    }
    let mut first = 0;
    while first < relations.len() {
        for second in 0..first {
            let union : BTreeSet<usize> = relations[first].union(&relations[second]).copied().collect();
            let join = orbitals.closure(&union);
            if !relations.contains(&join) {
                relations.push(join);
            }
        }
        first += 1;
    }
    relations.sort_by_key(|r| r.len());
    relations
}

/// For a pair (a, b) of tuples of an orbital: same[i][j] says a_i = b_j, and
/// class[i][j] says that a_i and b_j are in one class.
type Relations = (Vec<Vec<bool>>, Vec<Vec<bool>>);

fn coordinate_relations(orbital : &(Structure, u32, u32), m : usize) -> Relations {
    let (u, first, second) = orbital;
    let a = points_of(*first);
    let b = points_of(*second);
    let same = (0..m).map(|i| (0..m).map(|j| a[i] == b[j]).collect()).collect();
    let class = (0..m).map(|i| (0..m).map(|j| a[i] == b[j] || u.holds(0, &[a[i], b[j]])).collect()).collect();
    (same, class)
}

type Predicate = Box<dyn Fn(&Relations) -> bool>;

/// The named relations: the coordinates that they keep.
fn named_relations(m : usize) -> Vec<(&'static str, Predicate)> {
    if m == 1 {
        return vec![
            ("equality", Box::new(|r : &Relations| r.0[0][0])),
            ("[a1] (same class)", Box::new(|r : &Relations| r.1[0][0])),
            ("everything", Box::new(|_ : &Relations| true)),
        ];
    }
    vec![
        ("equality", Box::new(|r : &Relations| r.0[0][0] && r.0[1][1])),
        ("a1", Box::new(|r : &Relations| r.0[0][0])),
        ("a2", Box::new(|r : &Relations| r.0[1][1])),
        ("(a1, [a2])", Box::new(|r : &Relations| r.0[0][0] && r.1[1][1])),
        ("([a1], a2)", Box::new(|r : &Relations| r.1[0][0] && r.0[1][1])),
        ("([a1], [a2])", Box::new(|r : &Relations| r.1[0][0] && r.1[1][1])),
        ("{[a1], [a2]}", Box::new(|r : &Relations| (r.1[0][0] && r.1[1][1]) || (r.1[0][1] && r.1[1][0]))),
        ("[a1]", Box::new(|r : &Relations| r.1[0][0])),
        ("[a2]", Box::new(|r : &Relations| r.1[1][1])),
        ("everything", Box::new(|_ : &Relations| true)),
    ]
}

fn part1(theory : &dyn Theory) {
    println!("## Part 1: quotients of orbits, {}", theory.name());
    for m in 1..=2 {
        for p in types(theory, m) {
            let mut orbitals = Orbitals::new(theory, &p);
            let relations = all_relations(&mut orbitals);
            let same_class = m == 2 && p.holds(0, &[0, 1]);
            println!("orbit of length {m}{}: {} orbitals, {} invariant equivalence relations", if m == 2 { if same_class { " (a1 E a2)" } else { " (not a1 E a2)" } } else { "" }, orbitals.len(), relations.len());
            let names = named_relations(m);
            for relation in &relations {
                let matching : Vec<&str> = names
                    .iter()
                    .filter(|(_, predicate)| {
                        let set : BTreeSet<usize> = (0..orbitals.len()).filter(|&i| predicate(&coordinate_relations(orbitals.orbital(i), m))).collect();
                        set == *relation
                    })
                    .map(|(name, _)| *name)
                    .collect();
                println!("  {} orbitals: {}", relation.len(), if matching.is_empty() { "NO NAME".to_string() } else { matching.join(" = ") });
            }
        }
    }
    println!();
}

// ---------------------------------------------------------------------------
// Part 2: linear algebra on the complete graph K_n (the classes).
// ---------------------------------------------------------------------------

fn part2<F : Field>(n : usize) {
    let edges : Vec<(usize, usize)> = (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).collect();
    let e = edges.len();
    let index = |i : usize, j : usize| -> usize { edges.iter().position(|&x| x == (i.min(j), i.max(j))).unwrap() };
    // The degree map: Lin Z -> Lin X, {C, D} -> C + D.
    let degree : Vec<Vec<F>> = (0..n).map(|v| edges.iter().map(|&(i, j)| if i == v || j == v { F::one() } else { F::zero() }).collect()).collect();
    let kernel = nullspace(&degree, e);
    let total : Vec<F> = vec![F::one(); e];
    let mut kernel_and_total = degree.clone();
    kernel_and_total.push(total.clone());
    let kernel_even = nullspace(&kernel_and_total, e);
    // The alternating 4-cycles [CD] - [DE] + [EF] - [FC].
    let mut cycles : Echelon<F> = Echelon::new(e);
    let mut inside = true;
    for c in 0..n {
        for d in 0..n {
            for x in 0..n {
                for f in 0..n {
                    let set : BTreeSet<usize> = [c, d, x, f].into_iter().collect();
                    if set.len() < 4 {
                        continue;
                    }
                    let mut v = vec![F::zero(); e];
                    for (k, (p, q)) in [(c, d), (d, x), (x, f), (f, c)].into_iter().enumerate() {
                        let sign = if k % 2 == 0 { F::one() } else { F::one().neg() };
                        v[index(p, q)] = v[index(p, q)].add(&sign);
                    }
                    inside &= degree.iter().all(|row| row.iter().zip(&v).fold(F::zero(), |s, (a, b)| s.add(&a.mul(b))).is_zero());
                    cycles.insert(v);
                }
            }
        }
    }
    // The flows: antisymmetric functions on ordered pairs, given by their
    // values on the edges (i, j) with i < j; the divergence at each vertex.
    let divergence : Vec<Vec<F>> = (0..n).map(|v| edges.iter().map(|&(i, j)| if i == v { F::one() } else if j == v { F::one().neg() } else { F::zero() }).collect()).collect();
    let flows = nullspace(&divergence, e);
    let mut directed : Echelon<F> = Echelon::new(e);
    for c in 0..n {
        for d in 0..n {
            for x in 0..n {
                for f in 0..n {
                    let set : BTreeSet<usize> = [c, d, x, f].into_iter().collect();
                    if set.len() < 4 {
                        continue;
                    }
                    let mut v = vec![F::zero(); e];
                    for (p, q) in [(c, d), (d, x), (x, f), (f, c)] {
                        let sign = if p < q { F::one() } else { F::one().neg() };
                        v[index(p, q)] = v[index(p, q)].add(&sign);
                    }
                    directed.insert(v);
                }
            }
        }
    }
    println!(
        "| {} | {n} | {} | {} | {} | {} | {} | {} |",
        F::field_name(),
        kernel.len(),
        kernel_even.len(),
        cycles.rank(),
        inside,
        flows.len(),
        directed.rank()
    );
}

// ---------------------------------------------------------------------------
// Part 3: d = 2, the imaginary local closure on finite instances.
// ---------------------------------------------------------------------------

/// The sorts of imaginaries for d = 2 (Section 8 of the report), with the
/// number of their components (the size of J_2(I)).
///
/// (Q, E, <) with infinitely many classes: ON, OE (the two orbits of pairs),
/// Y = {(b, D) : D != [b]} with the maps (a1, [a2]) and (a2, [a1]), X2 = the
/// ordered pairs of distinct classes with the maps ([a1], [a2]) and
/// ([a2], [a1]), Z = the unordered pairs of distinct classes, A = the points
/// (maps a1, a2 on ON and on OE), X = the classes (maps [a1], [a2] on ON and
/// the class on OE), and the sort with one element.
///
/// Convex classes: ON, OE, Y1 = {(b, D) : [b] < D} with the map (a1, [a2]),
/// Y2 = {(C, b) : C < [b]} with the map ([a1], a2), X2 = the increasing pairs
/// of classes with the map ([a1], [a2]), A, X and the sort with one element.

fn components(convex : bool) -> [usize; 9] {
    if convex { [1, 1, 1, 1, 1, 0, 4, 3, 2] } else { [1, 1, 2, 0, 2, 1, 4, 3, 2] }
}

/// The imaginary local coefficients of a vector on the pairs of the finite
/// structure `x`: for each sort, a map from the imaginaries (given by points
/// and classes of `x`, a class by its smallest point) to vectors in F^J.
/// If `real_only` is true, only the sorts of the note (ON, OE, A, *) are kept.
fn coefficients<F : Field>(x : &Structure, vector : &[(PointSet, F)], convex : bool, real_only : bool) -> Vec<BTreeMap<Vec<usize>, Vec<F>>> {
    let sizes = components(convex);
    let mut out : Vec<BTreeMap<Vec<usize>, Vec<F>>> = vec![BTreeMap::new(); 9];
    let classes = class_of(x);
    let mut add = |sort : usize, key : Vec<usize>, component : usize, value : &F| {
        if real_only && ![0, 1, 6, 8].contains(&sort) {
            return;
        }
        let entry = out[sort].entry(key).or_insert_with(|| vec![F::zero(); sizes[sort]]);
        entry[component] = entry[component].add(value);
    };
    for (pair, value) in vector {
        let p = points_of(*pair);
        let (a1, a2) = (p[0], p[1]);
        let (c, d) = (classes[a1], classes[a2]);
        if c == d {
            add(1, vec![a1, a2], 0, value);
            add(6, vec![a1], 2, value);
            add(6, vec![a2], 3, value);
            add(7, vec![c], 2, value);
            add(8, vec![], 1, value);
        } else {
            add(0, vec![a1, a2], 0, value);
            if convex {
                add(2, vec![a1, d], 0, value);
                add(3, vec![c, a2], 0, value);
                add(4, vec![c, d], 0, value);
            } else {
                add(2, vec![a1, d], 0, value);
                add(2, vec![a2, c], 1, value);
                add(4, vec![c, d], 0, value);
                add(4, vec![d, c], 1, value);
                add(5, vec![c.min(d), c.max(d)], 0, value);
            }
            add(6, vec![a1], 0, value);
            add(6, vec![a2], 1, value);
            add(7, vec![c], 0, value);
            add(7, vec![d], 1, value);
            add(8, vec![], 0, value);
        }
    }
    out
}

/// The spaces E_I: for each sort, the span of the coefficients of the
/// generators at all imaginaries. By equivariance, this is the set of the
/// coefficients of the vectors of W at one imaginary of the sort.
fn coefficient_spaces<F : Field>(generators : &[Generator<F>], convex : bool, real_only : bool) -> Vec<Echelon<F>> {
    let sizes = components(convex);
    let mut spaces : Vec<Echelon<F>> = sizes.iter().map(|&k| Echelon::new(k)).collect();
    for g in generators {
        let c = coefficients(&g.support, &g.coefficients, convex, real_only);
        for (sort, map) in c.into_iter().enumerate() {
            for (_, v) in map {
                spaces[sort].insert(v);
            }
        }
    }
    spaces
}

/// The linear conditions on V_S (coordinates: the pairs of S, in the order of
/// `subsets(n, 2)`) that say that every coefficient lies in its space E_I.
fn local_conditions<F : Field>(spaces : &[Echelon<F>], s : &Structure, convex : bool, real_only : bool) -> Vec<Vec<F>> {
    let sizes = components(convex);
    let pairs = subsets(s.size(), 2);
    let width = pairs.len();
    // The coefficients of each unit vector of V_S.
    let mut matrices : Vec<BTreeMap<Vec<usize>, Vec<Vec<F>>>> = vec![BTreeMap::new(); 9];
    for (column, pair) in pairs.iter().enumerate() {
        let c = coefficients(s, &[(*pair, F::one())], convex, real_only);
        for (sort, map) in c.into_iter().enumerate() {
            for (key, v) in map {
                let matrix = matrices[sort].entry(key).or_insert_with(|| vec![vec![F::zero(); width]; sizes[sort]]);
                for (component, value) in v.into_iter().enumerate() {
                    matrix[component][column] = matrix[component][column].add(&value);
                }
            }
        }
    }
    let mut rows = Vec::new();
    for sort in 0..9 {
        if sizes[sort] == 0 {
            continue;
        }
        // The functions on F^J that vanish on E_I.
        let annihilator = nullspace(spaces[sort].rows(), sizes[sort]);
        for matrix in matrices[sort].values() {
            for f in &annihilator {
                let row : Vec<F> = (0..width).map(|col| (0..sizes[sort]).fold(F::zero(), |acc, comp| acc.add(&f[comp].mul(&matrix[comp][col])))).collect();
                if row.iter().any(|x| !x.is_zero()) {
                    rows.push(row);
                }
            }
        }
    }
    rows
}

#[derive(Default, Debug)]
struct Counts {
    instances : usize,
    eq_smaller : usize,
    exact : usize,
    undecided : usize,
}

/// One instance: returns (W^eq ∩ V_S < Ŵ ∩ V_S, certified W ∩ V_S = W^eq ∩ V_S).
fn instance<F : Field>(theory : &dyn Theory, generators : &[Generator<F>], s : &Structure, convex : bool, rng : &mut Rng) -> (bool, bool) {
    let width = subsets(s.size(), 2).len();
    let eq_rows = local_conditions(&coefficient_spaces(generators, convex, false), s, convex, false);
    let hat_rows = local_conditions(&coefficient_spaces(generators, convex, true), s, convex, true);
    let eq = nullspace(&eq_rows, width);
    let hat = nullspace(&hat_rows, width);
    let smaller = eq.len() < hat.len();
    let in_eq = |v : &[F]| eq_rows.iter().all(|row| row.iter().zip(v).fold(F::zero(), |acc, (a, b)| acc.add(&a.mul(b))).is_zero());
    let mut certified : Echelon<F> = Echelon::new(width);
    let all : Vec<usize> = (0..s.size()).collect();
    let add = |vectors : Vec<Vec<F>>, certified : &mut Echelon<F>| {
        for v in vectors {
            assert!(in_eq(&v), "a combination of translates lies outside W^eq: the coefficient maps are wrong");
            certified.insert(v);
        }
    };
    add(window_trace(s, &all, generators, 2), &mut certified);
    let attempts = std::env::var("ATTEMPTS").map_or(6, |x| x.parse().unwrap());
    let largest = std::env::var("LARGEST").map_or(8, |x| x.parse().unwrap());
    for extra in 2..=largest {
        for attempt in 0..attempts {
            if certified.rank() == eq.len() {
                break;
            }
            let (u, s_points) = if attempt % 2 == 0 { random_window(theory, s, extra, rng) } else { sparse_window(theory, s, extra, 4, false, rng) };
            add(window_trace(&u, &s_points, generators, 2), &mut certified);
        }
    }
    if std::env::var("SHOW_UNDECIDED").is_ok() && certified.rank() < eq.len() {
        let edges = |x : &Structure| -> Vec<Vec<usize>> { x.tuples(0).into_iter().filter(|t| t[0] < t[1]).collect() };
        for g in generators {
            println!("undecided: generator E = {:?}, coefficients {:?}", edges(&g.support), g.coefficients.iter().map(|(a, x)| (points_of(*a), x.to_string())).collect::<Vec<_>>());
        }
        println!("  S: {} points, E = {:?}; dim Ŵ ∩ V_S = {}, dim W^eq ∩ V_S = {}, certified = {}", s.size(), edges(s), hat.len(), eq.len(), certified.rank());
        let pairs = subsets(s.size(), 2);
        for v in &eq {
            if !certified.contains(v) {
                println!("  not certified: {:?}", pairs.iter().zip(v).filter(|(_, x)| !x.is_zero()).map(|(p, x)| (points_of(*p), x.to_string())).collect::<Vec<_>>());
            }
        }
    }
    if certified.rank() == eq.len() {
        return (smaller, true);
    }
    if !theory.is_ramsey() && std::env::var("SHOW_UNDECIDED").is_ok() {
        // The bound of Evans is an upper bound for W ∩ V_S for every
        // structure: if Omega_S(u) is not in Omega_S(W), then u is not in W.
        let mut omega : OmegaSpan<F> = OmegaSpan::new(theory, s, 2);
        let complete = omega.add_joint_types(generators, false, None, 2_000_000);
        let basis = omega.basis();
        let inside = basis.iter().filter(|v| in_eq(v)).count();
        println!("  upper bound of Evans: dimension {} (complete search: {complete}), basis vectors inside W^eq: {inside}; dim W^eq ∩ V_S = {}", basis.len(), eq.len());
    }
    if !theory.is_ramsey() && std::env::var("EXPANDED").is_ok() {
        let edges = |x : &Structure| -> Vec<Vec<usize>> { x.tuples(0).into_iter().filter(|t| t[0] < t[1]).collect() };
        println!("instance: generator E = {:?}, coefficients {:?}; S: {} points, E = {:?}; dim W^eq ∩ V_S = {}, certified = {}", edges(&generators[0].support), generators[0].coefficients.iter().map(|(a, x)| (points_of(*a), x.to_string())).collect::<Vec<_>>(), s.size(), edges(s), eq.len(), certified.rank());
        let (expanded, complete) = expanded_bound(generators, s);
        let both = expanded.iter().filter(|v| in_eq(v)).count();
        println!("  upper bound of Evans in the expansion by a convex order: dimension {} (complete search: {complete}), basis vectors inside W^eq: {both}", expanded.len());
    }
    if theory.is_ramsey() {
        // The criterion of Evans: for a Ramsey structure the bound is W ∩ V_S.
        let mut omega : OmegaSpan<F> = OmegaSpan::new(theory, s, 2);
        let complete = omega.add_joint_types(generators, false, None, 400_000);
        let basis = omega.basis();
        for v in &basis {
            assert!(in_eq(v), "the bound of Evans lies outside W^eq");
        }
        if complete && basis.len() == eq.len() {
            return (smaller, true);
        }
    }
    (smaller, false)
}

fn part3<F : Field>(theory : &dyn Theory, convex : bool, per_size : usize, seed : u64) {
    let mut rng = Rng::new(seed);
    let mut counts = Counts::default();
    let mut first_undecided : Option<String> = None;
    let max_s : usize = std::env::var("MAXS").map_or(4, |x| x.parse().unwrap());
    let max_k : usize = std::env::var("MAXK").map_or(4, |x| x.parse().unwrap());
    let tests : Vec<Structure> = (2..=max_s).flat_map(|k| types(theory, k)).collect();
    for k in 2..=max_k {
        let all = all_generators::<F>(theory, 2, k);
        for g in sample(&all, per_size, &mut rng) {
            for s in &tests {
                let (smaller, exact) = instance(theory, &[g.clone()], s, convex, &mut rng);
                counts.instances += 1;
                counts.eq_smaller += usize::from(smaller);
                if exact {
                    counts.exact += 1;
                } else {
                    counts.undecided += 1;
                    if first_undecided.is_none() {
                        let edges = |x : &Structure| -> Vec<Vec<usize>> { x.tuples(0).into_iter().filter(|t| t[0] < t[1]).collect() };
                        first_undecided = Some(format!("generator E = {:?}, coefficients {:?}; S: {} points, E = {:?}", edges(&g.support), g.coefficients.iter().map(|(a, x)| (points_of(*a), x.to_string())).collect::<Vec<_>>(), s.size(), edges(s)));
                    }
                }
            }
        }
    }
    println!("| {} | {} | {} | {} | {} | {} |", theory.name(), F::field_name(), counts.instances, counts.eq_smaller, counts.exact, counts.undecided);
    if let Some(text) = first_undecided {
        println!("first instance without certificate: {text}");
    }
}

/// The structure on points 0, ..., n - 1 whose classes are given by labels.
fn with_classes(labels : &[usize]) -> Structure {
    let mut s = Structure::empty(&[2]);
    for _ in 0..labels.len() {
        let size = s.size();
        s = s.with_new_point(size);
    }
    for a in 0..labels.len() {
        for b in 0..labels.len() {
            if a != b && labels[a] == labels[b] {
                s.set(0, &[a, b], true);
            }
        }
    }
    s
}

/// The invariant Phi of Proposition 8.6 over F_2: for a vector with c_Z = 0,
/// the sum over the unordered pairs of classes {C, D} of the coefficient of
/// (C, D) in X2, for one orientation. Returns (c_Z = 0, Phi).
fn phi(x : &Structure, vector : &[(PointSet, F2)]) -> (bool, F2) {
    let c = coefficients(x, vector, false, false);
    let z_zero = c[5].values().all(|v| v[0].is_zero());
    let value = c[4].iter().filter(|(key, _)| key[0] < key[1]).fold(F2::zero(), |acc, (_, v)| acc.add(&v[0]));
    (z_zero, value)
}

/// The counterexample of Proposition 8.6: the generator
/// g = (x, y) + (y', x) + (x, w) + (w', x), with y' < w' < x < y < w, where
/// y', y lie in a class D, w', w in a class F and x in a class C; the vector
/// v = (q1, q2) + (q0, q1) on S = {q0 < q1 < q2}, with q0, q2 in one class.
fn counterexample() {
    counterexample_three_points();
    println!("## The counterexample of Proposition 8.6 (5 points) over F_2");
    // Points 0..5: y' (D), w' (F), x (C), y (D), w (F).
    let x = with_classes(&[0, 1, 2, 0, 1]);
    let pair = |a : usize, b : usize| -> PointSet { mask_of(&[a, b]) };
    let g = Generator::new(&x, &[(pair(2, 3), F2::one()), (pair(0, 2), F2::one()), (pair(2, 4), F2::one()), (pair(1, 2), F2::one())]);
    let (g_z, g_phi) = phi(&g.support, &g.coefficients);
    println!("generator: c_Z(g) = 0: {g_z}, Phi(g) = {g_phi}");
    let s = with_classes(&[0, 1, 0]);
    let v_coefficients = [(pair(1, 2), F2::one()), (pair(0, 1), F2::one())];
    let (v_z, v_phi) = phi(&s, &v_coefficients);
    println!("vector v: c_Z(v) = 0: {v_z}, Phi(v) = {v_phi}");
    let generators = vec![g];
    let eq_rows = local_conditions(&coefficient_spaces(&generators, false, false), &s, false, false);
    let pairs = subsets(3, 2);
    let mut v = vec![F2::zero(); pairs.len()];
    for (set, value) in &v_coefficients {
        v[pairs.iter().position(|p| p == set).unwrap()] = *value;
    }
    let in_eq = eq_rows.iter().all(|row| row.iter().zip(&v).fold(F2::zero(), |acc, (a, b)| acc.add(&a.mul(b))).is_zero());
    println!("v lies in W^eq ∩ V_S: {in_eq}");
    // No window may show that v lies in W.
    let mut rng = Rng::new(11);
    let mut certified : Echelon<F2> = Echelon::new(pairs.len());
    for extra in [2, 4, 6, 8, 10] {
        for attempt in 0..20 {
            let (u, s_points) = if attempt % 2 == 0 { random_window(&OrderedEquivalence, &s, extra, &mut rng) } else { sparse_window(&OrderedEquivalence, &s, extra, 4, false, &mut rng) };
            for row in window_trace(&u, &s_points, &generators, 2) {
                certified.insert(row);
            }
        }
    }
    println!("windows: dimension of the certified part of W ∩ V_S = {}, v in it: {}", certified.rank(), certified.contains(&v));
    let eq = nullspace(&eq_rows, pairs.len());
    println!("dimension of W^eq ∩ V_S = {}", eq.len());
    // The bound of Evans in the expansion by a convex order. Every vector
    // outside it is outside W. If the age of the expansion is a Ramsey class,
    // the bound is W ∩ V_S, so it must not contain v (Phi(v) = 1).
    if std::env::var("EXPANDED").is_err() {
        println!();
        return;
    }
    let (expanded, complete) = expanded_bound(&generators, &s);
    let bound = {
        let mut e : Echelon<F2> = Echelon::new(pairs.len());
        for row in &expanded {
            e.insert(row.clone());
        }
        e
    };
    println!("bound of Evans in the expansion: dimension {} (complete search: {complete}), v in it: {}", bound.rank(), bound.contains(&v));
    println!();
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let per_size : usize = args.get(1).map_or(60, |x| x.parse().unwrap());
    if std::env::var("COUNTEREXAMPLE").is_ok() {
        counterexample();
        return;
    }
    if std::env::var("SPECIAL").is_ok() {
        special_f5();
        special_f5_oe();
        return;
    }
    if std::env::var("ONLY").is_err() {
        part1(&OrderedEquivalence);
        part1(&ConvexClasses);
        println!("## Part 2: the complete graph K_n");
        println!("| field | n | dim ker ∂ | dim (ker ∂ ∩ ker Σ) | rank of the alternating 4-cycles | 4-cycles in ker ∂ | dim of the flows | rank of the directed 4-cycles |");
        println!("|---|---|---|---|---|---|---|---|");
        for n in 4..=7 {
            part2::<F2>(n);
            part2::<F3>(n);
            part2::<F5>(n);
        }
        println!();
        counterexample();
    }
    println!("## Part 3: d = 2, W^eq ∩ V_S against translates in windows");
    println!("| structure | field | instances | W^eq ∩ V_S < Ŵ ∩ V_S | W ∩ V_S = W^eq ∩ V_S certified | not certified |");
    println!("|---|---|---|---|---|---|");
    let only = std::env::var("ONLY").unwrap_or_default();
    if only.is_empty() || only == "eq3" {
        part3::<F3>(&OrderedEquivalence, false, per_size, 1);
    }
    if only.is_empty() || only == "eq5" {
        part3::<F5>(&OrderedEquivalence, false, per_size, 2);
    }
    if only.is_empty() || only == "eq2" {
        part3::<F2>(&OrderedEquivalence, false, per_size, 3);
    }
    if only.is_empty() || only == "conv2" {
        part3::<F2>(&ConvexClasses, true, per_size, 4);
    }
    if only.is_empty() || only == "conv3" {
        part3::<F3>(&ConvexClasses, true, per_size, 5);
    }
}

/// A special test for one instance over F_5 that the random windows did not
/// certify: larger windows with many classes.
#[allow(dead_code)]
pub fn special_f5() {
    let x = with_classes(&[0, 1, 1, 0]);
    let pair = |a : usize, b : usize| -> PointSet { mask_of(&[a, b]) };
    let c = |v : i64| F5::from_int(v);
    let g = Generator::new(&x, &[(pair(0, 1), c(1)), (pair(0, 2), c(2)), (pair(1, 2), c(3)), (pair(1, 3), c(3)), (pair(2, 3), c(4))]);
    let generators = vec![g];
    let mut rng = Rng::new(5);
    let mut certified : Echelon<F5> = Echelon::new(1);
    for extra in [8, 12, 16, 20, 24] {
        for _ in 0..30 {
            // A window: S together with `extra` new points in at most six new classes.
            let mut labels : Vec<(usize, usize)> = vec![(1000, 0), (2000, 0)];
            for _ in 0..extra {
                labels.push((rng.below(3000), 1 + rng.below(6)));
            }
            labels.sort();
            let classes : Vec<usize> = labels.iter().map(|&(_, l)| l).collect();
            let u = with_classes(&classes);
            let s_points : Vec<usize> = labels.iter().enumerate().filter(|(_, (p, _))| *p == 1000 || *p == 2000).map(|(i, _)| i).collect();
            if s_points.len() != 2 {
                continue;
            }
            for row in window_trace(&u, &s_points, &generators, 2) {
                certified.insert(row);
            }
        }
        println!("extra {extra}: certified dimension {}", certified.rank());
        if certified.rank() == 1 {
            break;
        }
    }
}

/// For the instance of `special_f5`: in large windows, the span of the
/// translates of g, intersected with the vectors supported on pairs of
/// equivalent points (the orbit OE). Prints the dimension of this
/// intersection and whether one of its vectors has a non-zero sum.
#[allow(dead_code)]
pub fn special_f5_oe() {
    let x = with_classes(&[0, 1, 1, 0]);
    let pair = |a : usize, b : usize| -> PointSet { mask_of(&[a, b]) };
    let c = |v : i64| F5::from_int(v);
    let g = Generator::new(&x, &[(pair(0, 1), c(1)), (pair(0, 2), c(2)), (pair(1, 2), c(3)), (pair(1, 3), c(3)), (pair(2, 3), c(4))]);
    let mut rng = Rng::new(7);
    for (classes, per_class) in [(3, 4), (4, 4), (5, 3), (4, 5), (6, 3)] {
        for _ in 0..3 {
            let mut labels : Vec<(usize, usize)> = Vec::new();
            for class in 0..classes {
                for _ in 0..per_class {
                    labels.push((rng.below(1_000_000), class));
                }
            }
            labels.sort();
            let u = with_classes(&labels.iter().map(|&(_, l)| l).collect::<Vec<_>>());
            let n = u.size();
            let pairs = subsets(n, 2);
            let is_oe = |p : &PointSet| { let q = points_of(*p); u.holds(0, &[q[0], q[1]]) };
            let mut order : Vec<PointSet> = pairs.iter().copied().filter(|p| !is_oe(p)).collect();
            let first_oe = order.len();
            order.extend(pairs.iter().copied().filter(|p| is_oe(p)));
            let column : BTreeMap<PointSet, usize> = order.iter().enumerate().map(|(i, p)| (*p, i)).collect();
            let mut echelon : Echelon<F5> = Echelon::new(order.len());
            let mut translates = 0;
            for embedding in local_coefficients::window::embeddings(&u, &g.support) {
                let mut row = vec![F5::zero(); order.len()];
                for (a, value) in &g.coefficients {
                    row[column[&local_coefficients::window::image_of(*a, &embedding)]] = *value;
                }
                echelon.insert(row);
                translates += 1;
            }
            let oe_part = echelon.rows_from_column(first_oe);
            let nonzero_sum = oe_part.iter().any(|row| row[first_oe..].iter().fold(F5::zero(), |s, x| s.add(x)) != F5::zero());
            println!("{classes} classes x {per_class} points: {translates} translates, rank {}, dim (span ∩ Lin OE) = {}, some vector with non-zero sum: {nonzero_sum}", echelon.rank(), oe_part.len());
        }
    }
}

/// The expansion (Q, E, <, <') of (Q, E, <) by a linear order <' that is
/// convex for E (relation 1), independent of <. Its automorphism group G' is a
/// subgroup of the automorphism group H of (Q, E, <). For a vector u with
/// support in S, and an expansion S' of S: if Omega'_S'(u) is not in
/// Omega'_S'(W), then u is not in W (this needs nothing). If the age of the
/// expansion is a Ramsey class, the converse holds by the theorem of Evans.
struct ExpandedEquivalence;

impl Theory for ExpandedEquivalence {
    fn name(&self) -> &'static str {
        "(Q, E, <, <'), <' convex"
    }

    fn arities(&self) -> Vec<usize> {
        vec![2, 2]
    }

    fn admits(&self, s : &Structure) -> bool {
        if !is_equivalence(s) {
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
                    if a != b && b != c && a != c && s.holds(1, &[a, b]) && s.holds(1, &[b, c]) {
                        if !s.holds(1, &[a, c]) {
                            return false;
                        }
                        // Convexity: a E c and a <' b <' c imply a E b.
                        if s.holds(0, &[a, c]) && !s.holds(0, &[a, b]) {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let mut out = Vec::new();
        for q in 0..s.size() {
            if q == p {
                continue;
            }
            out.push(pair_slot(p, q));
            out.push(vec![vec![(1, vec![p, q])], vec![(1, vec![q, p])]]);
        }
        out
    }

    fn is_ramsey(&self) -> bool {
        true
    }
}

/// All expansions of a structure with relation E by a convex order <'.
fn expansions(x : &Structure) -> Vec<Structure> {
    let n = x.size();
    let mut out = Vec::new();
    let mut order : Vec<usize> = (0..n).collect();
    // Heap's algorithm would also do; the sizes here are at most 5.
    fn permute(k : usize, order : &mut Vec<usize>, x : &Structure, out : &mut Vec<Structure>) {
        if k == order.len() {
            let mut s = Structure::empty(&[2, 2]);
            for _ in 0..x.size() {
                let size = s.size();
                s = s.with_new_point(size);
            }
            for a in 0..x.size() {
                for b in 0..x.size() {
                    if a != b && x.holds(0, &[a, b]) {
                        s.set(0, &[a, b], true);
                    }
                }
            }
            for i in 0..order.len() {
                for j in i + 1..order.len() {
                    s.set(1, &[order[i], order[j]], true);
                }
            }
            if ExpandedEquivalence.admits(&s) {
                out.push(s);
            }
            return;
        }
        for i in k..order.len() {
            order.swap(k, i);
            permute(k + 1, order, x, out);
            order.swap(k, i);
        }
    }
    permute(0, &mut order, x, &mut out);
    out
}

/// The bound of Evans in the expansion: the vectors u of V_S with
/// Omega'_S'(u) in Omega'_S'(W). Returns its basis and whether the search was
/// complete.
fn expanded_bound<F : Field>(generators : &[Generator<F>], s : &Structure) -> (Vec<Vec<F>>, bool) {
    let mut expanded : Vec<Generator<F>> = Vec::new();
    for g in generators {
        for support in expansions(&g.support) {
            expanded.push(Generator { support, coefficients : g.coefficients.clone() });
        }
    }
    let s_expanded = expansions(s).into_iter().next().expect("a convex order exists");
    let mut omega : OmegaSpan<F> = OmegaSpan::new(&ExpandedEquivalence, &s_expanded, 2);
    let complete = omega.add_joint_types(&expanded, false, None, 4_000_000);
    (omega.basis(), complete)
}

/// The counterexample of Proposition 8.6 (4) with three points: the generator
/// g = (p0, p1) + (p0, p2) + (p1, p2), p0 < p1 < p2, p0 E p2, and the vector
/// u = (s0, s1) + (s0, s2) + (s1, s2), s0 < s1 < s2, s1 E s2, over F_2. The
/// invariant is Psi = Phi + (the sum of the coefficients on OE).
fn counterexample_three_points() {
    println!("## The counterexample of Proposition 8.6 (4) over F_2");
    let pair = |a : usize, b : usize| -> PointSet { mask_of(&[a, b]) };
    let x = with_classes(&[0, 1, 0]);
    let g = Generator::new(&x, &[(pair(0, 1), F2::one()), (pair(0, 2), F2::one()), (pair(1, 2), F2::one())]);
    let oe_sum = |y : &Structure, vector : &[(PointSet, F2)]| -> F2 {
        vector.iter().filter(|(p, _)| { let q = points_of(*p); y.holds(0, &[q[0], q[1]]) }).fold(F2::zero(), |acc, (_, v)| acc.add(v))
    };
    let (g_z, g_phi) = phi(&g.support, &g.coefficients);
    println!("generator: c_Z(g) = 0: {g_z}, Phi(g) = {g_phi}, Psi(g) = {}", g_phi.add(&oe_sum(&g.support, &g.coefficients)));
    let s = with_classes(&[0, 1, 1]);
    let u_coefficients = [(pair(0, 1), F2::one()), (pair(0, 2), F2::one()), (pair(1, 2), F2::one())];
    let (u_z, u_phi) = phi(&s, &u_coefficients);
    println!("vector u: c_Z(u) = 0: {u_z}, Phi(u) = {u_phi}, Psi(u) = {}", u_phi.add(&oe_sum(&s, &u_coefficients)));
    let generators = vec![g];
    let eq_rows = local_conditions(&coefficient_spaces(&generators, false, false), &s, false, false);
    let pairs = subsets(3, 2);
    let mut u = vec![F2::zero(); pairs.len()];
    for (set, value) in &u_coefficients {
        u[pairs.iter().position(|p| p == set).unwrap()] = *value;
    }
    let in_eq = eq_rows.iter().all(|row| row.iter().zip(&u).fold(F2::zero(), |acc, (a, b)| acc.add(&a.mul(b))).is_zero());
    let eq = nullspace(&eq_rows, pairs.len());
    println!("u lies in W^eq ∩ V_S: {in_eq}; dimension of W^eq ∩ V_S = {}", eq.len());
    let (expanded, complete) = expanded_bound(&generators, &s);
    let mut bound : Echelon<F2> = Echelon::new(pairs.len());
    for row in &expanded {
        bound.insert(row.clone());
    }
    println!("bound of Evans in the expansion by a convex order: dimension {} (complete search: {complete}), u in it: {}", bound.rank(), bound.contains(&u));
    println!();
}
