//! Gap G1 of `proof/02-gaps.md`: a normal form that allows merging. The
//! report is `proof/03-example-G1.md`.
//!
//! The structure U: the generic metric space with the distances 1, 2, 3, 4
//! and a generic linear order. Its age is the class of all finite metric
//! spaces with these distances and any linear order. The variant U_n: no n
//! points have pairwise the distance 1.
//!
//! The main step for an orbit Q of increasing d-tuples says: every balanced
//! vector of Q is a combination of cogs. A cog is the alternating sum of the
//! 2^d mixed tuples of a pair (a, b), where b_i is directly above a_i, has the
//! distance 1 or 2 to a_i and has the distances of a_i to all other points.
//!
//! Usage:
//!   gap1_metric check [CLIQUE]
//!       the tests of the age, and the exact test of primitivity on tuples of
//!       the lengths 1 and 2
//!   gap1_metric octagon FIELD
//!       the octagon of the report: the balanced vector on a cycle with eight
//!       points, the explicit window with 13 points, and the exact test
//!   gap1_metric run D FIELD N COUNT KIND [SEED] [E] [CLIQUE] [LIMIT]
//!       the main step for every orbit Q of d-tuples on COUNT structures S
//!       with N points; KIND is `all` (all structures with N points; COUNT is
//!       then the largest number, a random sample if there are more),
//!       `uniform` (random metric spaces) or `graph` (metrics of random
//!       graphs); E = 0 (default) uses the cogs for all choices of the
//!       distances of a_i and b_i in {1, 2}; E = 1 or 2 uses one cog
//!   gap1_metric stages TRIALS [SEED] [CLIQUE]
//!       a simulation of the stages 0 to 4 of the proof of the report on
//!       random data: every new point must give a metric space, and at the
//!       end all atoms at one position must have the same type over T
//!
//! FIELD: 2 | 3 | q.  CLIQUE: 0 (no condition) or n >= 3.

use local_coefficients::field::{Field, Rng, F2, F3, Q};
use local_coefficients::instance::{run_instance, sample, Report, Settings, Status};
use local_coefficients::linalg::span;
use local_coefficients::local::{local_data, local_side, Generator, PointSet};
use local_coefficients::primitive::primitive_on_tuples;
use local_coefficients::structure::{mask_of, subsets, Structure};
use local_coefficients::theory::{check_hereditary, check_one_point_amalgamation, random_window, types, Slot, Theory};
use local_coefficients::window::window_trace;
use rayon::prelude::*;
use std::time::Instant;

/// The largest distance.
const DELTA : usize = 4;

/// The order of the choices in a slot. The first choice is the distance 2:
/// a point with the distance 2 to all points exists over every metric space.
const CHOICES : [usize; 4] = [2, 3, 4, 1];

/// The generic ordered metric space with the distances 1, ..., 4. The
/// relation number r - 1 holds for the pairs with the distance r. If `clique`
/// is n, no n points have pairwise the distance 1.
struct Metric {
    clique : Option<usize>,
}

/// The distance of two points; 0 for equal points and for a pair in no
/// relation.
fn distance(s : &Structure, a : usize, b : usize) -> usize {
    if a == b {
        return 0;
    }
    (1..=DELTA).find(|&r| s.holds(r - 1, &[a, b])).unwrap_or(0)
}

fn set_distance(s : &mut Structure, a : usize, b : usize, r : usize) {
    s.set(r - 1, &[a, b], true);
    s.set(r - 1, &[b, a], true);
}

/// The triangle inequality for three distances.
fn triangle(a : usize, b : usize, c : usize) -> bool {
    a <= b + c && b <= a + c && c <= a + b
}

/// Whether `size` points that contain all points of `chosen` have pairwise
/// the distance 1. The other points are taken above `from`.
fn extends_to_clique(s : &Structure, chosen : &mut Vec<usize>, from : usize, size : usize) -> bool {
    if chosen.len() == size {
        return true;
    }
    for p in from..s.size() {
        if chosen.contains(&p) || !chosen.iter().all(|&q| distance(s, p, q) == 1) {
            continue;
        }
        chosen.push(p);
        let found = extends_to_clique(s, chosen, p + 1, size);
        chosen.pop();
        if found {
            return true;
        }
    }
    false
}

fn has_clique(s : &Structure, size : usize) -> bool {
    extends_to_clique(s, &mut Vec::new(), 0, size)
}

/// Whether the point `p` lies in a set of `size` points with pairwise
/// distance 1.
fn has_clique_through(s : &Structure, p : usize, size : usize) -> bool {
    extends_to_clique(s, &mut vec![p], 0, size)
}

impl Theory for Metric {
    fn name(&self) -> &'static str {
        match self.clique {
            None => "ordered metric space with distances 1..4",
            Some(3) => "ordered metric space with distances 1..4, no 3 points at distance 1",
            Some(4) => "ordered metric space with distances 1..4, no 4 points at distance 1",
            Some(_) => "ordered metric space with distances 1..4, no n points at distance 1",
        }
    }

    fn arities(&self) -> Vec<usize> {
        vec![2; DELTA]
    }

    fn admits(&self, s : &Structure) -> bool {
        let n = s.size();
        for a in 0..n {
            for r in 0..DELTA {
                if s.holds(r, &[a, a]) {
                    return false;
                }
            }
            for b in 0..a {
                let mut count = 0;
                for r in 0..DELTA {
                    let holds = s.holds(r, &[a, b]);
                    if holds != s.holds(r, &[b, a]) {
                        return false;
                    }
                    count += holds as usize;
                }
                if count != 1 {
                    return false;
                }
            }
        }
        for a in 0..n {
            for b in 0..a {
                for c in 0..b {
                    if !triangle(distance(s, a, b), distance(s, a, c), distance(s, b, c)) {
                        return false;
                    }
                }
            }
        }
        self.clique.is_none_or(|size| !has_clique(s, size))
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        (0..s.size()).filter(|&q| q != p).map(|q| CHOICES.iter().map(|&r| vec![(r - 1, vec![p, q]), (r - 1, vec![q, p])]).collect()).collect()
    }

    /// The class of all finite metric spaces with distances in {1, ..., m} and
    /// all linear orders is a Ramsey class: J. Nesetril, Metric spaces are
    /// Ramsey, European J. Combin. 28 (2007); in the form used here it is
    /// Theorem 13 of L. Nguyen Van The, Structural Ramsey theory of metric
    /// spaces and topological dynamics of isometry groups, Mem. Amer. Math.
    /// Soc. 206 (2010), arXiv:0804.1593 (the sentence after the theorem names
    /// the distance sets {1, ..., m}).
    /// With a forbidden clique: A. Aranda, D. Bradley-Williams, J. Hubicka,
    /// M. Karamanlis, M. Kompatscher, M. Konecny, M. Pawliuk, Ramsey
    /// expansions of metrically homogeneous graphs, arXiv:1707.02612,
    /// Theorem 4.19 (parameters delta = 4, K_1 = 2, K_2 = 4, C_0 = 14,
    /// C_1 = 13 for n = 3) and Theorem 5.3 (K_1 = 1 and the Henson constraint
    /// K_n for n >= 4).
    fn is_ramsey(&self) -> bool {
        true
    }

    /// The extensions by a new point: all functions f from the old points to
    /// the distances with |f(x) - f(y)| <= d(x, y) <= f(x) + f(y). The search
    /// assigns the values point by point.
    fn restricted_extensions(&self, s : &Structure, pos : usize, first_only : &dyn Fn(&[usize]) -> bool) -> Vec<Structure> {
        let base = s.with_new_point(pos);
        let old : Vec<usize> = (0..base.size()).filter(|&q| q != pos).collect();
        let table : Vec<Vec<usize>> = old.iter().map(|&a| old.iter().map(|&b| distance(&base, a, b)).collect()).collect();
        let allowed : Vec<Vec<usize>> = old.iter().map(|&q| if first_only(&[q]) { vec![CHOICES[0]] } else { CHOICES.to_vec() }).collect();
        let mut out = Vec::new();
        let mut values : Vec<usize> = Vec::new();
        self.assign(&base, pos, &old, &table, &allowed, &mut values, &mut out);
        out
    }

    /// A random extension. The values are chosen point by point in a random
    /// order, inside the interval that the earlier values allow. A mode says
    /// which end of the interval is preferred.
    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        for attempt in 0..20 {
            let mut out = s.with_new_point(pos);
            let mut order : Vec<usize> = (0..out.size()).filter(|&q| q != pos).collect();
            for i in (1..order.len()).rev() {
                order.swap(i, rng.below(i + 1));
            }
            let mode = rng.below(4);
            let mut assigned : Vec<(usize, usize)> = Vec::new();
            for &q in &order {
                let (mut low, mut high) = (1, DELTA);
                for &(x, value) in &assigned {
                    let d = distance(&out, x, q);
                    low = low.max(value.abs_diff(d));
                    high = high.min(value + d);
                }
                // After ten failures (a clique), the distance 1 is avoided.
                if attempt >= 10 {
                    low = low.max(2);
                }
                assert!(low <= high, "the interval of a new distance is empty");
                let uniform = low + rng.below(high - low + 1);
                let value = match mode {
                    1 if rng.below(3) != 0 => low,
                    2 if rng.below(3) != 0 => high,
                    _ => uniform,
                };
                assigned.push((q, value));
            }
            for &(q, value) in &assigned {
                set_distance(&mut out, pos, q, value);
            }
            if self.clique.is_none_or(|size| !has_clique_through(&out, pos, size)) {
                return Some(out);
            }
        }
        None
    }
}

impl Metric {
    #[allow(clippy::too_many_arguments)]
    fn assign(&self, base : &Structure, pos : usize, old : &[usize], table : &[Vec<usize>], allowed : &[Vec<usize>], values : &mut Vec<usize>, out : &mut Vec<Structure>) {
        let i = values.len();
        if i == old.len() {
            let mut candidate = base.clone();
            for (&q, &value) in old.iter().zip(values.iter()) {
                set_distance(&mut candidate, pos, q, value);
            }
            if self.clique.is_none_or(|size| !has_clique_through(&candidate, pos, size)) {
                out.push(candidate);
            }
            return;
        }
        for &value in &allowed[i] {
            if (0..i).all(|j| triangle(value, values[j], table[i][j])) {
                values.push(value);
                self.assign(base, pos, old, table, allowed, values, out);
                values.pop();
            }
        }
    }
}

/// The structure with the given table of distances. The point number i of
/// the structure is the point `order[i]` of the table.
fn structure_of(table : &[Vec<usize>], order : &[usize]) -> Structure {
    let mut s = Structure::discrete(&vec![2; DELTA], order.len());
    for i in 0..order.len() {
        for j in 0..i {
            set_distance(&mut s, i, j, table[order[i]][order[j]]);
        }
    }
    s
}

/// The metric of a graph: the length of a shortest path, and DELTA if this
/// length is larger or if there is no path.
fn graph_metric(n : usize, edges : &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut table = vec![vec![DELTA; n]; n];
    for (i, row) in table.iter_mut().enumerate() {
        row[i] = 0;
    }
    for &(a, b) in edges {
        table[a][b] = 1;
        table[b][a] = 1;
    }
    for k in 0..n {
        for a in 0..n {
            for b in 0..n {
                table[a][b] = table[a][b].min(table[a][k] + table[k][b]);
            }
        }
    }
    table
}

/// The pair (a, b) for the orbit `q`: a_i is the point 2i, b_i is the point
/// 2i + 1, the distance of a_i and b_i is `e[i]`, and b_i has the distances
/// of a_i to the other points.
fn twins(q : &Structure, e : &[usize]) -> Structure {
    let d = q.size();
    let mut t = Structure::discrete(q.arities(), 2 * d);
    for i in 0..d {
        set_distance(&mut t, 2 * i, 2 * i + 1, e[i]);
        for j in 0..i {
            let r = distance(q, i, j);
            for (x, y) in [(2 * i, 2 * j), (2 * i, 2 * j + 1), (2 * i + 1, 2 * j), (2 * i + 1, 2 * j + 1)] {
                set_distance(&mut t, x, y, r);
            }
        }
    }
    t
}

/// The cog of the pair (a, b) on the structure `t` with 2d points.
fn cog<F : Field>(t : &Structure, d : usize) -> Generator<F> {
    let mut coefficients : Vec<(PointSet, F)> = Vec::new();
    for k in 0u32..(1 << d) {
        let points : Vec<usize> = (0..d).map(|i| 2 * i + ((k >> i) & 1) as usize).collect();
        let sign = if k.count_ones() % 2 == 0 { F::one() } else { F::from_int(-1) };
        coefficients.push((mask_of(&points), sign));
    }
    Generator::new(t, &coefficients)
}

/// The cogs of the orbit `q`. If `e` is 1 or 2: the one cog in which every
/// b_i has the distance `e` to a_i. If `e` is 0: the cogs for all choices of
/// the distances of a_i and b_i in {1, 2} (only 2 if a clique is forbidden,
/// because then two points with the distance 1 are not twins). Each of
/// these pairs (a, b) lies in a duo orbit (Lemma 3.3 of the report).
fn cogs<F : Field>(theory : &Metric, q : &Structure, e : usize) -> Vec<Generator<F>> {
    let d = q.size();
    let mut out = Vec::new();
    for code in 0u32..(1 << d) {
        let distances : Vec<usize> = (0..d).map(|i| if e == 0 { 1 + ((code >> i) & 1) as usize } else { e }).collect();
        if theory.clique.is_some() && distances.contains(&1) {
            continue;
        }
        let t = twins(q, &distances);
        if theory.admits(&t) {
            out.push(cog::<F>(&t, d));
        }
        if e != 0 {
            break;
        }
    }
    out
}

fn one<F : Field>(theory : &dyn Theory, generators : &[Generator<F>], s : &Structure, settings : &Settings, seed : u64) -> Report<F> {
    let data = local_data(generators, settings.d, true);
    let mut rng = Rng::new(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    run_instance(theory, generators, &data, s, settings, &mut rng)
}

fn check(clique : Option<usize>) {
    let theory = Metric { clique };
    println!("{}", theory.name());
    let counts : Vec<usize> = (0..=4).map(|k| types(&theory, k).len()).collect();
    println!("  structures with 0, 1, ... points: {counts:?}");
    // The same numbers by a search through all tables of distances.
    let brute : Vec<usize> = (0..=4)
        .map(|k| {
            let pairs : Vec<(usize, usize)> = (0..k).flat_map(|a| (0..a).map(move |b| (a, b))).collect();
            let mut count = 0;
            for code in 0..DELTA.pow(pairs.len() as u32) {
                let mut s = Structure::discrete(&vec![2; DELTA], k);
                let mut rest = code;
                for &(a, b) in &pairs {
                    set_distance(&mut s, a, b, 1 + rest % DELTA);
                    rest /= DELTA;
                }
                count += theory.admits(&s) as usize;
            }
            count
        })
        .collect();
    println!("  the same by a search through all tables: {brute:?}");
    println!("  closed under substructures up to 4 points: {}", check_hereditary(&theory, 4));
    let result = check_one_point_amalgamation(&theory, 3);
    println!("  one-point amalgamation over bases with at most 3 points: amalgamation {}, strong {}", result.amalgamation, result.strong);
    // (D3): a structure with 4 points is in the age if and only if all its
    // substructures with 3 points are.
    let four = types(&theory, 4).len();
    let by_triangles = types(&Metric { clique : None }, 4).len();
    println!("  structures with 4 points: {four}; structures with 4 points whose triangles are metric: {by_triangles}");
    for m in 1..=2 {
        let start = Instant::now();
        let result = primitive_on_tuples(&theory, m);
        println!("  primitive on tuples of length {m}: {} ({} orbits, at most {} orbitals, {:.1} s)", result.exotic.is_none(), result.orbits, result.orbitals, start.elapsed().as_secs_f64());
    }
}

/// The octagon: the points c_0, ..., c_7 of a cycle with the metric of the
/// cycle, in the order c_0 < c_2 < c_4 < c_6 < c_1 < c_3 < c_5 < c_7, and
/// the alternating sum v_8 of the eight pairs of neighbours.
fn octagon<F : Field>() {
    let theory = Metric { clique : None };
    let cycle : Vec<(usize, usize)> = (0..8).map(|i| (i, (i + 1) % 8)).collect();
    let order = [0, 2, 4, 6, 1, 3, 5, 7];
    let s = structure_of(&graph_metric(8, &cycle), &order);
    assert!(theory.admits(&s));
    let rank = |c : usize| order.iter().position(|&x| x == c).unwrap();
    let pairs = subsets(8, 2);
    let mut v8 = vec![F::zero(); pairs.len()];
    for i in 0..8 {
        let pair = mask_of(&[rank(i), rank((i + 1) % 8)]);
        let column = pairs.iter().position(|&a| a == pair).unwrap();
        v8[column] = F::from_int(if i % 2 == 0 { 1 } else { -1 });
    }
    // The orbit Q_1: two points with the distance 1.
    let q1 = types(&theory, 2).into_iter().find(|q| distance(q, 0, 1) == 1).unwrap();
    for e in [0, 2, 1] {
        let generators = cogs::<F>(&theory, &q1, e);
        let data = local_data(&generators, 2, true);
        let local = local_side(&data, &s);
        let balanced = span(&local, pairs.len()).contains(&v8);
        let all : Vec<usize> = (0..8).collect();
        let inside = window_trace(&s, &all, &generators, 2).len();
        let which = match e {
            0 => "the four cogs with distances 1 or 2 between a_i and b_i".to_string(),
            _ => format!("one cog, with distance {e} between a_i and b_i"),
        };
        println!("{} | {} | generators: {which} | S = the octagon | balanced vectors in S: dimension {} | v_8 balanced: {balanced} | combinations of cogs inside S: dimension {inside}", theory.name(), F::field_name(), local.len());
        // The window with 13 points: E_i has the distance 1 to c_(2i-1),
        // c_(2i), c_(2i+1); the point y has the distance 1 to E_0, ..., E_3.
        let mut edges = cycle.clone();
        for i in 0..4 {
            edges.push((8 + i, (2 * i + 7) % 8));
            edges.push((8 + i, 2 * i));
            edges.push((8 + i, 2 * i + 1));
            edges.push((12, 8 + i));
        }
        let window_order = [0, 2, 4, 6, 8, 9, 10, 11, 1, 3, 5, 7, 12];
        let table = graph_metric(13, &edges);
        let window = structure_of(&table, &window_order);
        assert!(theory.admits(&window));
        let s_points = [0, 1, 2, 3, 8, 9, 10, 11];
        assert_eq!(window.induced(&s_points), s);
        let certified = window_trace(&window, &s_points, &generators, 2);
        let found = span(&certified, pairs.len()).contains(&v8);
        println!("  window with 13 points (E_0, ..., E_3 and y): combinations of cogs with support in S: dimension {} | v_8 is such a combination: {found}", certified.len());
        // The exact test. For the one cog with distance 1 the search does
        // not end in the limits, so it is not run.
        if e == 1 {
            continue;
        }
        let start = Instant::now();
        let report = one(&theory, &generators, &s, &Settings::new(2), 1);
        println!(
            "  test of the instance (cog, S): local {} | certified {} (windows with at most {} more points) | omega {:?} | joint types {} | status {:?} | {:.1} s",
            report.local,
            report.certified,
            report.extra_points,
            report.omega,
            report.joint_types,
            report.status,
            start.elapsed().as_secs_f64()
        );
    }
}

/// The totals of one orbit Q.
#[derive(Default, Clone)]
struct Totals {
    instances : usize,
    nonzero : usize,
    largest : usize,
    certificate : usize,
    evans : usize,
    counterexample : usize,
    undecided : usize,
    first_bad : Option<String>,
}

impl Totals {
    fn merge(mut self, other : Totals) -> Totals {
        self.instances += other.instances;
        self.nonzero += other.nonzero;
        self.largest = self.largest.max(other.largest);
        self.certificate += other.certificate;
        self.evans += other.evans;
        self.counterexample += other.counterexample;
        self.undecided += other.undecided;
        if self.first_bad.is_none() {
            self.first_bad = other.first_bad;
        }
        self
    }
}

/// A random structure with `n` points: the metric of a random graph with a
/// random order of the points.
fn random_graph_structure(theory : &Metric, n : usize, rng : &mut Rng) -> Structure {
    loop {
        let percent = 20 + rng.below(50);
        let mut edges = Vec::new();
        for a in 0..n {
            for b in 0..a {
                if rng.below(100) < percent {
                    edges.push((a, b));
                }
            }
        }
        let mut order : Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            order.swap(i, rng.below(i + 1));
        }
        let s = structure_of(&graph_metric(n, &edges), &order);
        if theory.admits(&s) {
            return s;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn run<F : Field>(d : usize, n : usize, count : usize, kind : &str, seed : u64, e : usize, clique : Option<usize>, limit : usize) {
    let theory = Metric { clique };
    let mut settings = Settings::new(d);
    settings.limit = limit;
    let mut rng = Rng::new(seed);
    let tests : Vec<Structure> = match kind {
        "all" => {
            let all = types(&theory, n);
            println!("all structures with {n} points: {}", all.len());
            sample(&all, count, &mut rng)
        }
        "uniform" => {
            let empty = Structure::empty(&theory.arities());
            (0..count).map(|_| random_window(&theory, &empty, n, &mut rng).0).collect()
        }
        "graph" => (0..count).map(|_| random_graph_structure(&theory, n, &mut rng)).collect(),
        _ => panic!("KIND must be all, uniform or graph"),
    };
    let which = if e == 0 { "all cogs with distances 1 or 2 between a_i and b_i".to_string() } else { format!("one cog, with distance {e} between a_i and b_i") };
    println!("{} | d = {} | {} | S: {} structures with {} points ({kind}, seed {seed}) | generators: {which}", theory.name(), d, F::field_name(), tests.len(), n);
    println!("| orbit Q (distances) | instances | balanced space not zero | largest dimension | certificate | Evans | counterexample | undecided | seconds |");
    println!("|---|---|---|---|---|---|---|---|---|");
    let mut sum = Totals::default();
    for q in types(&theory, d) {
        let start = Instant::now();
        let generators = cogs::<F>(&theory, &q, e);
        if generators.is_empty() {
            println!("| {:?} | no pair (a, b) is in the age |", distances_of(&q));
            continue;
        }
        let totals = tests
            .par_iter()
            .enumerate()
            .map(|(i, s)| {
                let report = one(&theory, &generators, s, &settings, 100 + i as u64);
                let mut totals = Totals { instances : 1, largest : report.local, ..Totals::default() };
                if report.local > 0 {
                    totals.nonzero = 1;
                }
                match report.status {
                    Status::Certificate => totals.certificate = 1,
                    Status::Evans => totals.evans = 1,
                    Status::Counterexample => {
                        totals.counterexample = 1;
                        totals.first_bad = Some(format!("counterexample: S = {:?}; witness {:?}", distances_of(s), report.witness));
                    }
                    Status::Undecided => {
                        totals.undecided = 1;
                        totals.first_bad = Some(format!("undecided: S = {:?}; local {} certified {} omega {:?} joint types {}", distances_of(s), report.local, report.certified, report.omega, report.joint_types));
                    }
                }
                totals
            })
            .reduce(Totals::default, Totals::merge);
        println!(
            "| {:?} | {} | {} | {} | {} | {} | {} | {} | {:.1} |",
            distances_of(&q),
            totals.instances,
            totals.nonzero,
            totals.largest,
            totals.certificate,
            totals.evans,
            totals.counterexample,
            totals.undecided,
            start.elapsed().as_secs_f64()
        );
        if let Some(bad) = &totals.first_bad {
            println!("  first instance that is not exact or not decided: {bad}");
        }
        sum = sum.merge(totals);
    }
    println!("total: instances {} | balanced space not zero {} | certificate {} | Evans {} | counterexample {} | undecided {}", sum.instances, sum.nonzero, sum.certificate, sum.evans, sum.counterexample, sum.undecided);
}

/// The distances of a structure: the rows of the lower triangle.
fn distances_of(s : &Structure) -> Vec<Vec<usize>> {
    (1..s.size()).map(|a| (0..a).map(|b| distance(s, a, b)).collect()).collect()
}

/// A finite metric space with a linear order, for the simulation of the
/// proof. A point is a number; `alive` says whether it is still used.
struct World {
    table : Vec<Vec<usize>>,
    /// The points in increasing order.
    order : Vec<usize>,
    alive : Vec<bool>,
    clique : Option<usize>,
}

impl World {
    fn rank(&self, p : usize) -> usize {
        self.order.iter().position(|&x| x == p).unwrap()
    }

    fn below(&self, p : usize, q : usize) -> bool {
        self.rank(p) < self.rank(q)
    }

    /// Adds a point with the given distances to the points that are alive
    /// (`row[x]` is ignored for the other points), at the place `place` of
    /// the order. It panics if the result is not a metric space of the age.
    fn add(&mut self, row : &[usize], place : usize, why : &str) -> usize {
        let n = self.table.len();
        let live : Vec<usize> = (0..n).filter(|&x| self.alive[x]).collect();
        for &x in &live {
            assert!((1..=DELTA).contains(&row[x]), "{why}: the distance {} is not allowed", row[x]);
            for &y in &live {
                if y < x {
                    assert!(triangle(row[x], row[y], self.table[x][y]), "{why}: the triangle ({}, {}, {}) is not metric", row[x], row[y], self.table[x][y]);
                }
            }
        }
        if let Some(size) = self.clique {
            let near : Vec<usize> = live.iter().copied().filter(|&x| row[x] == 1).collect();
            assert!(!self.clique_inside(&near, size - 1), "{why}: the new point completes a clique");
        }
        for (x, line) in self.table.iter_mut().enumerate() {
            line.push(if x < row.len() { row[x] } else { 0 });
        }
        let mut line : Vec<usize> = row.to_vec();
        line.resize(n + 1, 0);
        self.table.push(line);
        self.alive.push(true);
        self.order.insert(place, n);
        n
    }

    /// Whether `size` points of `points` have pairwise the distance 1.
    fn clique_inside(&self, points : &[usize], size : usize) -> bool {
        fn search(world : &World, points : &[usize], chosen : &mut Vec<usize>, from : usize, size : usize) -> bool {
            if chosen.len() == size {
                return true;
            }
            for i in from..points.len() {
                if chosen.iter().all(|&q| world.table[points[i]][q] == 1) {
                    chosen.push(points[i]);
                    let found = search(world, points, chosen, i + 1, size);
                    chosen.pop();
                    if found {
                        return true;
                    }
                }
            }
            false
        }
        search(self, points, &mut Vec::new(), 0, size)
    }

    /// A random row for a new point: the values at `fixed` are given, and the
    /// other values are chosen inside the allowed intervals.
    fn random_row(&self, fixed : &[(usize, usize)], rng : &mut Rng) -> Vec<usize> {
        let n = self.table.len();
        for attempt in 0..20 {
            let mut row = vec![0; n];
            let mut assigned : Vec<usize> = Vec::new();
            for &(x, value) in fixed {
                row[x] = value;
                assigned.push(x);
            }
            let mut rest : Vec<usize> = (0..n).filter(|&x| self.alive[x] && !assigned.contains(&x)).collect();
            for i in (1..rest.len()).rev() {
                rest.swap(i, rng.below(i + 1));
            }
            for x in rest {
                let (mut low, mut high) = (1, DELTA);
                for &y in &assigned {
                    low = low.max(row[y].abs_diff(self.table[x][y]));
                    high = high.min(row[y] + self.table[x][y]);
                }
                // After ten rows with a clique, the distance 1 is avoided.
                if attempt >= 10 {
                    low = low.max(2);
                }
                assert!(low <= high, "no value for a random row");
                row[x] = low + rng.below(high - low + 1);
                assigned.push(x);
            }
            let near : Vec<usize> = (0..n).filter(|&x| self.alive[x] && row[x] == 1).collect();
            if self.clique.is_none_or(|size| !self.clique_inside(&near, size - 1)) {
                return row;
            }
        }
        panic!("no random row without a clique");
    }
}

/// One trial of the simulation of the stages 0 to 4. The result is the
/// number of new points.
fn stages_trial(rng : &mut Rng, clique : Option<usize>) -> usize {
    let mut world = World { table : Vec::new(), order : Vec::new(), alive : Vec::new(), clique };
    // The set S.
    let size_s = rng.below(4);
    for _ in 0..size_s {
        let row = world.random_row(&[], rng);
        let place = rng.below(world.order.len() + 1);
        world.add(&row, place, "S");
    }
    let s_points : Vec<usize> = (0..size_s).collect();
    // The positions: the type over S of position k is the row sigma[k] and
    // the cut cuts[k] (the number of the points of S below the position).
    let m = 2 + rng.below(3);
    let mut cuts : Vec<usize> = (0..m).map(|_| rng.below(size_s + 1)).collect();
    cuts.sort();
    let mut sigma : Vec<Vec<(usize, usize)>> = Vec::new();
    for _ in 0..m {
        // A random function on S that a point can realise: the row of a
        // random point over S alone.
        let mut only_s = World { table : world.table.clone(), order : world.order.clone(), alive : world.alive.clone(), clique };
        for x in size_s..only_s.alive.len() {
            only_s.alive[x] = false;
        }
        let row = only_s.random_row(&[], rng);
        sigma.push(s_points.iter().map(|&x| (x, row[x])).collect());
    }
    // The first place of the order above the points of S below position k,
    // and the place of the next point of S.
    let cut_start = |world : &World, k : usize| -> usize { if cuts[k] == 0 { 0 } else { let s_in_order : Vec<usize> = world.order.iter().copied().filter(|x| s_points.contains(x)).collect(); world.rank(s_in_order[cuts[k] - 1]) + 1 } };
    let cut_end = |world : &World, k : usize| -> usize { let s_in_order : Vec<usize> = world.order.iter().copied().filter(|x| s_points.contains(x)).collect(); if cuts[k] == size_s { world.order.len() } else { world.rank(s_in_order[cuts[k]]) } };
    // The atoms of the vector: some points for each position.
    let mut atoms : Vec<(usize, usize)> = Vec::new();
    for k in 0..m {
        for _ in 0..(2 + rng.below(3)) {
            let row = world.random_row(&sigma[k], rng);
            // Inside the cut of S, above the atoms of the positions below
            // k: at the end of the cut.
            let place = cut_end(&world, k);
            let p = world.add(&row, place, "atom");
            atoms.push((p, k));
        }
    }
    // The order of two atoms at different positions follows the positions.
    let ordered = |world : &World, atoms : &[(usize, usize)]| atoms.iter().all(|&(x, k)| atoms.iter().all(|&(y, l)| k >= l || world.below(x, y)));
    assert!(ordered(&world, &atoms));
    let t_points : Vec<usize> = (0..world.table.len()).collect();
    let outside_s : Vec<usize> = t_points.iter().copied().filter(|x| !s_points.contains(x)).collect();
    let original : Vec<Vec<usize>> = atoms.iter().map(|&(x, _)| atoms.iter().map(|&(y, _)| world.table[x][y]).collect()).collect();
    let mut created = 0;
    // The row of a twin of y: the distances of y, and 2 to y itself.
    let twin_row = |world : &World, y : usize| -> Vec<usize> {
        let mut row = world.table[y].clone();
        row[y] = 2;
        row
    };
    // Stage 0: every atom is replaced by a new point directly above it. The
    // old atom stays alive, because it is a point of T.
    for a in atoms.iter_mut() {
        let row = twin_row(&world, a.0);
        let place = world.rank(a.0) + 1;
        a.0 = world.add(&row, place, "stage 0");
        created += 1;
    }
    assert!(ordered(&world, &atoms));
    // Stage 1: the order. Positions from the last to the first.
    let mut moved : Vec<usize> = Vec::new();
    for k in (0..m).rev() {
        for i in 0..atoms.len() {
            if atoms[i].1 != k {
                continue;
            }
            let y = atoms[i].0;
            let (start, end) = (cut_start(&world, k), cut_end(&world, k));
            // The lowest moved atom of this cut, or the end of the cut.
            let place = (start..end).find(|&r| moved.contains(&world.order[r])).unwrap_or(end);
            // Invariant: no moved atom of the cut is below a point of T or
            // an atom that is not moved.
            assert!((place..end).all(|r| moved.contains(&world.order[r])), "stage 1: the invariant fails");
            let row = twin_row(&world, y);
            let new = world.add(&row, place, "stage 1");
            world.alive[y] = false;
            atoms[i].0 = new;
            moved.push(new);
            created += 1;
            // The partners of the new atom: all atoms at other positions.
            assert!(ordered(&world, &atoms), "stage 1: the order of two atoms changed");
        }
    }
    // Every atom is above all points of T in its cut of S.
    for &(x, k) in &atoms {
        let (start, end) = (cut_start(&world, k), cut_end(&world, k));
        let r = world.rank(x);
        assert!(start <= r && r < end);
        assert!((start..end).all(|q| !t_points.contains(&world.order[q]) || q < r));
    }
    // The lower bound L_k(t) and the target M_k(t) = max(2, L_k(t)).
    let lower = |world : &World, k : usize, t : usize| -> usize { sigma[k].iter().map(|&(s, value)| value.abs_diff(world.table[s][t])).max().unwrap_or(1).max(1) };
    // Stages 2, 3, 4: the distances to the points of T outside S.
    for stage in 2..=4 {
        for i in 0..atoms.len() {
            let (y, k) = atoms[i];
            let mut row = twin_row(&world, y);
            for &t in &outside_s {
                let p = world.table[y][t];
                row[t] = match stage {
                    2 => p.max(2),
                    3 => {
                        assert!(p >= 2);
                        p.min(3)
                    }
                    _ => {
                        assert!((2..=3).contains(&p));
                        lower(&world, k, t).max(2)
                    }
                };
                assert!(row[t].abs_diff(p) <= 1);
            }
            let place = world.rank(y) + 1;
            let new = world.add(&row, place, if stage == 2 { "stage 2" } else if stage == 3 { "stage 3" } else { "stage 4" });
            world.alive[y] = false;
            atoms[i].0 = new;
            created += 1;
        }
    }
    // The result: all atoms at one position have the same type over T, the
    // distances between the atoms did not change, and the order of the
    // atoms at different positions did not change.
    for &(x, k) in &atoms {
        for &(y, l) in &atoms {
            if k == l {
                for &t in &t_points {
                    assert_eq!(world.table[x][t], world.table[y][t], "two atoms at one position have different distances to a point of T");
                    assert_eq!(world.below(x, t), world.below(y, t), "two atoms at one position have different places over T");
                }
            }
        }
        for &(s, value) in &sigma[k] {
            assert_eq!(world.table[x][s], value);
        }
        for &t in &outside_s {
            assert_eq!(world.table[x][t], lower(&world, k, t).max(2));
        }
    }
    for i in 0..atoms.len() {
        for j in 0..atoms.len() {
            if i != j {
                assert_eq!(world.table[atoms[i].0][atoms[j].0], original[i][j], "the distance of two atoms changed");
            }
        }
    }
    assert!(ordered(&world, &atoms));
    created
}

fn stages(trials : usize, seed : u64, clique : Option<usize>) {
    let mut rng = Rng::new(seed);
    let mut created = 0;
    for _ in 0..trials {
        created += stages_trial(&mut rng, clique);
    }
    println!("stages 0 to 4 | clique {clique:?} | trials {trials} | new points {created} | every new point gave a metric space of the age | at the end all atoms at one position had the same type over T: true");
}

fn main() {
    let arguments : Vec<String> = std::env::args().skip(1).collect();
    let usage = "usage: gap1_metric check [CLIQUE] | octagon FIELD | run D FIELD N COUNT KIND [SEED] [E] [CLIQUE] [LIMIT] | stages TRIALS [SEED] [CLIQUE]";
    let clique_of = |x : Option<&String>| -> Option<usize> { x.map(|x| x.parse::<usize>().expect("CLIQUE")).filter(|&n| n >= 3) };
    match arguments.first().map(|s| s.as_str()) {
        Some("check") => check(clique_of(arguments.get(1))),
        Some("octagon") if arguments.len() >= 2 => match arguments[1].as_str() {
            "2" => octagon::<F2>(),
            "3" => octagon::<F3>(),
            "q" => octagon::<Q>(),
            _ => println!("{usage}"),
        },
        Some("run") if arguments.len() >= 6 => {
            let d : usize = arguments[1].parse().expect("D");
            let n : usize = arguments[3].parse().expect("N");
            let count : usize = arguments[4].parse().expect("COUNT");
            let kind = arguments[5].as_str();
            let seed : u64 = arguments.get(6).map_or(1, |x| x.parse().expect("SEED"));
            let e : usize = arguments.get(7).map_or(0, |x| x.parse().expect("E"));
            let clique = clique_of(arguments.get(8));
            let limit : usize = arguments.get(9).map_or(300_000, |x| x.parse().expect("LIMIT"));
            match arguments[2].as_str() {
                "2" => run::<F2>(d, n, count, kind, seed, e, clique, limit),
                "3" => run::<F3>(d, n, count, kind, seed, e, clique, limit),
                "q" => run::<Q>(d, n, count, kind, seed, e, clique, limit),
                _ => println!("{usage}"),
            }
        }
        Some("stages") if arguments.len() >= 2 => {
            let trials : usize = arguments[1].parse().expect("TRIALS");
            let seed : u64 = arguments.get(2).map_or(1, |x| x.parse().expect("SEED"));
            stages(trials, seed, clique_of(arguments.get(3)));
        }
        _ => println!("{usage}"),
    }
}
