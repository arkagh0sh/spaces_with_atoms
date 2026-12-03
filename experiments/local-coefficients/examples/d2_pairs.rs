//! Tests for `proof/06-d2-technique.md`: the main step for pairs (d = 2).
//!
//! The report reduces the main step for an orbit Q of increasing pairs to two
//! statements: (Sq) every square is a combination of cogs, and (Span) the
//! squares span the balanced vectors. For binary structures with chains of
//! twin pairs, (Sq) holds, and (Span) follows from a *cone*: every finite set
//! of first entries has a common second entry (Lemma 3.3, Corollary 3.5).
//!
//! Usage:
//!   d2_pairs cones THEORY K
//!       for every orbit of increasing pairs (x, y): the largest k <= K such
//!       that every structure X of the age with k points has a point c above
//!       X with (x, c) in the orbit for all x in X; the first X that fails
//!   d2_pairs check THEORY HEREDITARY BASE M
//!       closure under substructures, one-point amalgamation, twin types,
//!       and the exact test of primitivity on tuples of the lengths 1..M
//!   d2_pairs run THEORY FIELD N COUNT KIND [SEED] [ORBITS]
//!       the main step for every orbit Q of pairs: instances (cogs of Q, S)
//!       for COUNT structures S with N points; KIND is `all` (all
//!       structures with N points, a sample of COUNT if there are more) or
//!       `random` (random structures whose balanced space is not zero)
//!
//!   d2_pairs octagon FIELD
//!       the octagon of PK (report, Section 6.3): a balanced vector of an
//!       orbit of edges whose first entries contain an edge
//!
//! THEORY: pl | pg | 2p | gl | l3 | pk (defined here), or a name of the
//!         crate: graph | triangle-free | permutation | tournament | partial-order
//! FIELD: 2 | 3 | 5 | q
//!
//! pl, pg, 2p, gl, l3 are the structures PL, PG, 2P, GL, L3 of
//! `proof/05-refutation-ramsey.md` (the same axioms as in
//! `examples/ramsey_r4.rs`). pk is the generic partial order with a linear
//! extension and an independent triangle-free graph (report, Section 3.2).

use local_coefficients::field::{Field, Rng, F2, F3, F5, Q};
use local_coefficients::instance::{run_instance, sample, Settings, Status};
use local_coefficients::local::{local_data, local_side, Generator, PointSet};
use local_coefficients::linalg::Echelon;
use local_coefficients::primitive::primitive_on_tuples;
use local_coefficients::window::window_trace;
use local_coefficients::structure::{mask_of, Structure};
use local_coefficients::theory::{check_hereditary, check_one_point_amalgamation, empty_structure, types, Slot, Theory};
use rayon::prelude::*;
use std::time::Instant;

// ---------------------------------------------------------------------------
// Axioms of binary relations.

fn irreflexive(s : &Structure, r : usize) -> bool {
    (0..s.size()).all(|a| !s.holds(r, &[a, a]))
}

fn symmetric(s : &Structure, r : usize) -> bool {
    let n = s.size();
    (0..n).all(|a| (0..a).all(|b| s.holds(r, &[a, b]) == s.holds(r, &[b, a])))
}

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

fn one_direction(s : &Structure, r : usize) -> bool {
    let n = s.size();
    (0..n).all(|a| (0..a).all(|b| s.holds(r, &[a, b]) != s.holds(r, &[b, a])))
}

/// R(a, b) implies a < b, the order of the points.
fn inside_order(s : &Structure, r : usize) -> bool {
    let n = s.size();
    (0..n).all(|a| (0..=a).all(|b| !s.holds(r, &[a, b])))
}

/// R(a, b) implies L(a, b).
fn inside(s : &Structure, r : usize, l : usize) -> bool {
    let n = s.size();
    (0..n).all(|a| (0..n).all(|b| !s.holds(r, &[a, b]) || s.holds(l, &[a, b])))
}

fn linear_order(s : &Structure, r : usize) -> bool {
    irreflexive(s, r) && one_direction(s, r) && transitive_on_distinct(s, r)
}

fn graph(s : &Structure, r : usize) -> bool {
    irreflexive(s, r) && symmetric(s, r)
}

fn has_triangle(s : &Structure, r : usize) -> bool {
    let n = s.size();
    for a in 0..n {
        for b in a + 1..n {
            if !s.holds(r, &[a, b]) {
                continue;
            }
            for c in b + 1..n {
                if s.holds(r, &[a, c]) && s.holds(r, &[b, c]) {
                    return true;
                }
            }
        }
    }
    false
}

// ---------------------------------------------------------------------------
// The theories of this file.

/// The kind of one relation: it fixes the choices for a new point p and an
/// old point q.
#[derive(Clone, Copy)]
enum Rel {
    /// A strict partial order inside the order of the points.
    PosetInOrder,
    /// A strict partial order inside another relation (a linear order).
    PosetInside,
    /// A linear order.
    Linear,
    /// A graph.
    Graph,
}

fn choices(kind : Rel, r : usize, p : usize, q : usize) -> Slot {
    match kind {
        Rel::PosetInOrder => vec![vec![], vec![(r, if q < p { vec![q, p] } else { vec![p, q] })]],
        Rel::PosetInside => vec![vec![], vec![(r, vec![p, q])], vec![(r, vec![q, p])]],
        Rel::Linear => vec![vec![(r, vec![p, q])], vec![(r, vec![q, p])]],
        Rel::Graph => vec![vec![], vec![(r, vec![p, q]), (r, vec![q, p])]],
    }
}

#[derive(Clone, Copy)]
enum Kind {
    PL,
    PG,
    TwoP,
    GL,
    L3,
    PK,
}

struct Axioms {
    kind : Kind,
}

impl Axioms {
    fn relations(&self) -> Vec<Rel> {
        match self.kind {
            // P (inside <), L
            Kind::PL => vec![Rel::PosetInOrder, Rel::Linear],
            // P (inside <), E
            Kind::PG => vec![Rel::PosetInOrder, Rel::Graph],
            // P_1 (inside <), P_2 (inside L), L
            Kind::TwoP => vec![Rel::PosetInOrder, Rel::PosetInside, Rel::Linear],
            // E, L
            Kind::GL => vec![Rel::Graph, Rel::Linear],
            // L_1, L_2
            Kind::L3 => vec![Rel::Linear, Rel::Linear],
            // P (inside <), E without triangles
            Kind::PK => vec![Rel::PosetInOrder, Rel::Graph],
        }
    }
}

impl Theory for Axioms {
    fn name(&self) -> &'static str {
        match self.kind {
            Kind::PL => "PL: partial order with a linear extension and a second linear order",
            Kind::PG => "PG: partial order with a linear extension and a graph",
            Kind::TwoP => "2P: two partial orders with linear extensions < and L",
            Kind::GL => "GL: graph with two linear orders",
            Kind::L3 => "L3: three linear orders",
            Kind::PK => "PK: partial order with a linear extension and a triangle-free graph",
        }
    }

    fn arities(&self) -> Vec<usize> {
        vec![2; self.relations().len()]
    }

    fn admits(&self, s : &Structure) -> bool {
        let poset_in_order = |r| inside_order(s, r) && transitive_on_distinct(s, r);
        match self.kind {
            Kind::PL => poset_in_order(0) && linear_order(s, 1),
            Kind::PG => poset_in_order(0) && graph(s, 1),
            Kind::TwoP => poset_in_order(0) && linear_order(s, 2) && irreflexive(s, 1) && inside(s, 1, 2) && transitive_on_distinct(s, 1),
            Kind::GL => graph(s, 0) && linear_order(s, 1),
            Kind::L3 => linear_order(s, 0) && linear_order(s, 1),
            Kind::PK => poset_in_order(0) && graph(s, 1) && !has_triangle(s, 1),
        }
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let relations = self.relations();
        let mut out = Vec::new();
        for q in (0..s.size()).filter(|&q| q != p) {
            for (r, &kind) in relations.iter().enumerate() {
                out.push(choices(kind, r, p, q));
            }
        }
        out
    }

    /// Cited in the report: Bodirsky, New Ramsey classes from old.
    fn is_ramsey(&self) -> bool {
        true
    }
}

fn by_name(name : &str) -> Option<Box<dyn Theory>> {
    let kind = match name {
        "pl" => Kind::PL,
        "pg" => Kind::PG,
        "2p" => Kind::TwoP,
        "gl" => Kind::GL,
        "l3" => Kind::L3,
        "pk" => Kind::PK,
        _ => return local_coefficients::theories::by_name(name),
    };
    Some(Box::new(Axioms { kind }))
}

// ---------------------------------------------------------------------------
// Twin types and cogs (as in `examples/ramsey_r4.rs`).

/// Puts the structure `c` on two points onto the points u < v of `s`.
fn put(s : &mut Structure, c : &Structure, u : usize, v : usize) {
    let map = [u, v];
    for r in 0..c.arities().len() {
        for x in 0..2 {
            for y in 0..2 {
                s.set(r, &[map[x], map[y]], c.holds(r, &[x, y]));
            }
        }
    }
}

/// The structures t on two points a < b such that x, a, b with c on {x, a}
/// and on {x, b} and t on {a, b} is in the age, for every structure c on two
/// points and x below a or above b (report, Section 3.1).
fn twin_types(theory : &dyn Theory) -> Vec<Structure> {
    let pairs = types(theory, 2);
    pairs
        .iter()
        .filter(|t| {
            pairs.iter().all(|c| {
                let mut below = Structure::discrete(&theory.arities(), 3);
                put(&mut below, c, 0, 1);
                put(&mut below, c, 0, 2);
                put(&mut below, t, 1, 2);
                let mut above = Structure::discrete(&theory.arities(), 3);
                put(&mut above, t, 0, 1);
                put(&mut above, c, 0, 2);
                put(&mut above, c, 1, 2);
                theory.admits(&below) && theory.admits(&above)
            })
        })
        .cloned()
        .collect()
}

/// The pair (a, b) for the orbit `q` of pairs and the twin types t_1, t_2:
/// a = (0, 2), b = (1, 3).
fn twin_pair(theory : &dyn Theory, q : &Structure, t : &[&Structure]) -> Structure {
    let mut s = Structure::discrete(&theory.arities(), 4);
    for u in [0, 1] {
        for v in [2, 3] {
            put(&mut s, q, u, v);
        }
    }
    put(&mut s, t[0], 0, 1);
    put(&mut s, t[1], 2, 3);
    assert!(theory.admits(&s), "the pair (a, b) is not in the age");
    s
}

fn cog<F : Field>(pair : &Structure) -> Generator<F> {
    let mut coefficients : Vec<(PointSet, F)> = Vec::new();
    for k in 0u32..4 {
        let points = [(k & 1) as usize, 2 + ((k >> 1) & 1) as usize];
        let sign = if k.count_ones() % 2 == 0 { F::one() } else { F::from_int(-1) };
        coefficients.push((mask_of(&points), sign));
    }
    Generator::new(pair, &coefficients)
}

/// The cogs of all choices of twin types at the two positions.
fn cogs<F : Field>(theory : &dyn Theory, q : &Structure) -> Vec<Generator<F>> {
    let twins = twin_types(theory);
    assert!(!twins.is_empty(), "no twin type");
    let mut out = Vec::new();
    for t1 in &twins {
        for t2 in &twins {
            out.push(cog::<F>(&twin_pair(theory, q, &[t1, t2])));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// The commands.

fn cones(theory : &dyn Theory, kmax : usize) {
    println!("{}: cones for the orbits of increasing pairs, sets with at most {kmax} points", theory.name());
    let sets : Vec<Vec<Structure>> = (0..=kmax).map(|k| types(theory, k)).collect();
    println!("  structures with 1..{kmax} points: {:?}", (1..=kmax).map(|k| sets[k].len()).collect::<Vec<_>>());
    for (index, q) in types(theory, 2).iter().enumerate() {
        let start = Instant::now();
        let mut good = 0;
        let mut failure : Option<Structure> = None;
        for (k, list) in sets.iter().enumerate().skip(1) {
            let bad = list.par_iter().find_any(|x| {
                let extensions = theory.extensions(x, k);
                !extensions.iter().any(|e| (0..k).all(|j| e.induced(&[j, k]) == *q))
            });
            match bad {
                None => good = k,
                Some(x) => {
                    failure = Some(x.clone());
                    break;
                }
            }
        }
        match failure {
            None => println!("  orbit {index}: {q:?}: cone for all sets with at most {good} points ({:.1} s)", start.elapsed().as_secs_f64()),
            Some(x) => println!("  orbit {index}: {q:?}: cone for all sets with at most {good} points; no common neighbour for X = {x:?} ({:.1} s)", start.elapsed().as_secs_f64()),
        }
    }
}

fn check(theory : &dyn Theory, hereditary : usize, base : usize, max_m : usize) {
    println!("{}", theory.name());
    println!("  structures with 0, ..., 4 points: {:?}", (0..=4).map(|k| types(theory, k).len()).collect::<Vec<_>>());
    let start = Instant::now();
    println!("  closed under substructures up to {hereditary} points: {} ({:.1} s)", check_hereditary(theory, hereditary), start.elapsed().as_secs_f64());
    let start = Instant::now();
    let a = check_one_point_amalgamation(theory, base);
    println!("  one-point amalgamation over bases with at most {base} points: {:?} ({:.1} s)", a, start.elapsed().as_secs_f64());
    let twins = twin_types(theory);
    println!("  twin types ({} of {} structures on two points): {:?}", twins.len(), types(theory, 2).len(), twins);
    for m in 1..=max_m {
        let start = Instant::now();
        let p = primitive_on_tuples(theory, m);
        println!("  primitivity on tuples of length {m}: {:?} ({:.1} s)", p, start.elapsed().as_secs_f64());
    }
}

fn random_structure(theory : &dyn Theory, n : usize, rng : &mut Rng) -> Option<Structure> {
    let mut s = empty_structure(theory);
    for size in 0..n {
        let pos = rng.below(size + 1);
        s = theory.random_extension(&s, pos, rng)?;
    }
    Some(s)
}

fn run<F : Field>(theory : &dyn Theory, n : usize, count : usize, kind : &str, seed : u64, orbits : Option<Vec<usize>>) {
    let d = 2;
    let settings = Settings::new(d);
    let mut rng = Rng::new(seed);
    let all = if kind == "all" { types(theory, n) } else { Vec::new() };
    let fixed : Vec<Structure> = if kind == "all" { sample(&all, count, &mut rng) } else { Vec::new() };
    println!("{} | d = 2 | {} | S: {n} points, {kind}, count {count}{}, seed {seed} | generators: cogs of all pairs of twin types", theory.name(), F::field_name(), if kind == "all" { format!(" of {}", all.len()) } else { String::new() });
    println!("| orbit Q | cogs | instances | balanced space not zero | largest dimension | certificate | Evans | counterexample | undecided | seconds |");
    println!("|---|---|---|---|---|---|---|---|---|---|");
    let mut total = [0usize; 6];
    for (index, q) in types(theory, d).into_iter().enumerate() {
        if let Some(list) = &orbits {
            if !list.contains(&index) {
                continue;
            }
        }
        let start = Instant::now();
        let generators = cogs::<F>(theory, &q);
        let data = local_data(&generators, d, true);
        let tests : Vec<Structure> = if kind == "all" {
            fixed.clone()
        } else {
            let mut kept = Vec::new();
            let mut attempts = 0;
            while kept.len() < count && attempts < 300 * count {
                attempts += 1;
                if let Some(s) = random_structure(theory, n, &mut rng) {
                    if !local_side(&data, &s).is_empty() {
                        kept.push(s);
                    }
                }
            }
            kept
        };
        let results : Vec<(usize, Status, String)> = tests
            .par_iter()
            .enumerate()
            .map(|(i, s)| {
                let mut rng = Rng::new(seed.wrapping_mul(1000).wrapping_add(i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
                let report = run_instance(theory, &generators, &data, s, &settings, &mut rng);
                (report.local, report.status, format!("S = {s:?}; local {} certified {} omega {:?} witness {:?}", report.local, report.certified, report.omega, report.witness))
            })
            .collect();
        let nonzero = results.iter().filter(|r| r.0 > 0).count();
        let largest = results.iter().map(|r| r.0).max().unwrap_or(0);
        let count_of = |st : Status| results.iter().filter(|r| r.1 == st).count();
        let (c, e, x, u) = (count_of(Status::Certificate), count_of(Status::Evans), count_of(Status::Counterexample), count_of(Status::Undecided));
        println!("| {index}: {q:?} | {} | {} | {nonzero} | {largest} | {c} | {e} | {x} | {u} | {:.1} |", generators.len(), results.len(), start.elapsed().as_secs_f64());
        if let Some(bad) = results.iter().find(|r| r.1 == Status::Counterexample || r.1 == Status::Undecided) {
            println!("  first instance that is not exact or not decided: {:?}: {}", bad.1, bad.2);
        }
        for (slot, value) in [results.len(), nonzero, c, e, x, u].iter().enumerate() {
            total[slot] += value;
        }
    }
    println!("total: instances {} | balanced space not zero {} | certificate {} | Evans {} | counterexample {} | undecided {}", total[0], total[1], total[2], total[3], total[4], total[5]);
}

/// The octagon of the report, Section 6.3: points x_1 < x_2 < x_3 < x_4 <
/// y_1 < y_2 < y_3 < y_4 of PK (numbers 0, ..., 7) with no relation of the
/// partial order, the edges x_1 y_1, x_2 y_1, x_2 y_2, x_3 y_2, x_3 y_3,
/// x_4 y_3, x_4 y_4, x_1 y_4, and the edge x_1 x_3 between two first entries.
/// The balanced vector (x_1, y_1) - (x_2, y_1) + (x_2, y_2) - ... - (x_1, y_4)
/// lies in the orbit 2 (no relation of the partial order, an edge). Its first
/// entries x_1, x_3 are adjacent, so they have no common neighbour.
fn octagon<F : Field>() {
    let theory = Axioms { kind : Kind::PK };
    let mut s = Structure::discrete(&theory.arities(), 8);
    let edges = [(0, 4), (1, 4), (1, 5), (2, 5), (2, 6), (3, 6), (3, 7), (0, 7), (0, 2)];
    for (a, b) in edges {
        s.set(1, &[a, b], true);
        s.set(1, &[b, a], true);
    }
    assert!(theory.admits(&s), "the octagon is not in the age");
    let q = types(&theory, 2).into_iter().nth(2).expect("orbit 2");
    let generators = cogs::<F>(&theory, &q);
    let data = local_data(&generators, 2, true);
    let local = local_side(&data, &s);
    let settings = Settings::new(2);
    let mut rng = Rng::new(5);
    let start = Instant::now();
    let report = run_instance(&theory, &generators, &data, &s, &settings, &mut rng);
    println!("octagon of PK, orbit 2 = {q:?}, {}: balanced space of dimension {} | certified {} | omega {:?} | status {:?} | {:.1} s", F::field_name(), local.len(), report.certified, report.omega, report.status, start.elapsed().as_secs_f64());
    // The window of the proof of Proposition 3.8: x'_i directly above x_i,
    // adjacent exactly to the partners of x_i, and the cone point c above
    // all points, adjacent exactly to x'_1, ..., x'_4. The points of the
    // window are x_1 x'_1 x_2 x'_2 x_3 x'_3 x_4 x'_4 y_1 y_2 y_3 y_4 c.
    let s_points = [0usize, 2, 4, 6, 8, 9, 10, 11];
    let mut u = Structure::discrete(&theory.arities(), 13);
    let mut edge = |a : usize, b : usize| {
        u.set(1, &[a, b], true);
        u.set(1, &[b, a], true);
    };
    for (a, b) in edges {
        edge(s_points[a], s_points[b]);
    }
    let partners = [(0, [4, 7]), (1, [4, 5]), (2, [5, 6]), (3, [6, 7])];
    for (i, ys) in partners {
        for y in ys {
            edge(2 * i + 1, s_points[y]);
        }
        edge(2 * i + 1, 12);
    }
    assert!(theory.admits(&u), "the window is not in the age");
    assert_eq!(u.induced(&s_points), s, "the window does not contain the octagon");
    let width = local_coefficients::structure::subsets(8, 2).len();
    let mut certified : Echelon<F> = Echelon::new(width);
    for v in window_trace(&u, &s_points, &generators, 2) {
        certified.insert(v);
    }
    let all_in = local.iter().all(|v| certified.contains(v));
    println!("  window of the proof (13 points): rank of the translates in V_S {} | balanced space contained in it: {all_in}", certified.rank());
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let usage = "usage: d2_pairs cones THEORY K | check THEORY HEREDITARY BASE M | run THEORY FIELD N COUNT KIND [SEED] [ORBITS] | octagon FIELD";
    if args.len() < 3 {
        eprintln!("{usage}");
        std::process::exit(1);
    }
    if args[1] == "octagon" {
        match args[2].as_str() {
            "2" => octagon::<F2>(),
            "3" => octagon::<F3>(),
            "5" => octagon::<F5>(),
            "q" => octagon::<Q>(),
            _ => panic!("FIELD must be 2, 3, 5 or q"),
        }
        return;
    }
    let theory = by_name(&args[2]).unwrap_or_else(|| panic!("unknown theory {}", args[2]));
    let number = |i : usize, default : usize| args.get(i).map_or(default, |x| x.parse().expect("a number"));
    match args[1].as_str() {
        "cones" => cones(theory.as_ref(), number(3, 3)),
        "check" => check(theory.as_ref(), number(3, 4), number(4, 2), number(5, 1)),
        "run" => {
            let field = args.get(3).map(String::as_str).unwrap_or("2");
            let n = number(4, 5);
            let count = number(5, 50);
            let kind = args.get(6).map(String::as_str).unwrap_or("random");
            let seed = args.get(7).map_or(1, |x| x.parse().expect("a seed"));
            let orbits : Option<Vec<usize>> = args.get(8).map(|x| x.split(',').map(|y| y.parse().expect("an orbit number")).collect());
            match field {
                "2" => run::<F2>(theory.as_ref(), n, count, kind, seed, orbits),
                "3" => run::<F3>(theory.as_ref(), n, count, kind, seed, orbits),
                "5" => run::<F5>(theory.as_ref(), n, count, kind, seed, orbits),
                "q" => run::<Q>(theory.as_ref(), n, count, kind, seed, orbits),
                _ => panic!("FIELD must be 2, 3, 5 or q"),
            }
        }
        _ => {
            eprintln!("{usage}");
            std::process::exit(1);
        }
    }
}
