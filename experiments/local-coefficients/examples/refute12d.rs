//! Computations for `proof/12d-sorts-refuter.md` (Strategy D for Problem 5.2).
//!
//! Commands (run in `experiments/local-coefficients`):
//!
//! ```text
//! cargo run --release --example refute12d -- mobius N
//! cargo run --release --example refute12d -- complexes N TRIALS SEED
//! cargo run --release --example refute12d -- classgrid TRIALS MAXPOINTS SEED
//! cargo run --release --example refute12d -- sorts TRIALS MAXPOINTS SEED
//! cargo run --release --example refute12d -- control3 TRIALS SEED
//! ```
//!
//! `mobius N`: for every graph Γ on N vertices with at least one edge, the
//! set S of corners of {0,1}^N is the set of indicator vectors of the
//! independent sets of Γ, together with the all-ones vector 1. The program
//! checks that the indicator of 1 is not a sum of functions on S that each
//! depend on one coordinate or on the two coordinates of a non-edge (Lemma
//! 2.1 of the report). Fields F_2, F_3, Q.
//!
//! `complexes N TRIALS SEED`: the same test for random simplicial complexes K
//! that contain all singletons, a random set M outside K, and the functions
//! that depend on the coordinates of a face of K of size at most 2.
//!
//! `classgrid`: an explicit finite model of the structure of Section 3 (points,
//! classes, a partial function F from pairs of points to classes, one linear
//! order on points and classes). For a random configuration D of points and
//! the class e of some pair of D, it builds the grid of Proposition 3.6, checks
//! that every corner is a copy of D (same type), lists the coordinates that the
//! extractability condition must kill, and solves the linear system. It
//! reports whether some solution has a non-zero image at the class sort.
//!
//! `sorts`: for every level-2 sort of the structure (classes, flags, pairs,
//! points) and random configurations D, it builds the grid of the report,
//! checks that every corner is a copy of D, and tests whether the expected
//! vector (c' - c, a rectangle, or a difference) is the image of a vector on
//! the corners with zero marginals at every killed coordinate.
//!
//! `control3`: (Q, E, <) with three classes at level 1 (not Ramsey). The sort
//! is the set of classes; the windows are random. With D = one point in each
//! other class the image is always 0 (the known obstruction); with D = one
//! point in one other class it is not 0.

use local_coefficients::field::{F2, F3, Field, Q, Rng};
use local_coefficients::linalg::nullspace;
use std::collections::{BTreeMap, BTreeSet, HashMap};

// ---------------------------------------------------------------------------
// Part 1: the Mobius lemma.
// ---------------------------------------------------------------------------

/// Whether the indicator of `m` (a mask) is NOT in the span of the functions
/// on the set `corners` (masks) that depend only on the coordinates of one
/// face in `faces` (masks). Exact linear algebra over F.
fn not_in_span<F : Field>(corners : &[u32], faces : &[u32], m : u32) -> bool {
    // Columns: the corners. Rows: indicator functions of (face, values).
    let ncol = corners.len();
    let mut rows : Vec<Vec<F>> = Vec::new();
    for &t in faces {
        // All values of the coordinates in t.
        let bits : Vec<u32> = (0..32).filter(|i| t >> i & 1 == 1).collect();
        for v in 0..(1u32 << bits.len()) {
            let mut val = 0u32;
            for (j, &b) in bits.iter().enumerate() {
                if v >> j & 1 == 1 {
                    val |= 1 << b;
                }
            }
            let row : Vec<F> = corners.iter().map(|&c| if c & t == val { F::one() } else { F::zero() }).collect();
            rows.push(row);
        }
    }
    // The indicator of m is in the row space iff it is orthogonal to the
    // nullspace of the rows (finite dimension). So: not in span iff some w in
    // the nullspace has w(m) != 0.
    let pos = corners.iter().position(|&c| c == m).expect("m is a corner");
    let ns = nullspace(&rows, ncol);
    ns.iter().any(|w| !w[pos].is_zero())
}

fn mobius(n : usize) {
    let pairs : Vec<(usize, usize)> = (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).collect();
    let full : u32 = (1u32 << n) - 1;
    let mut graphs = 0usize;
    let mut fails = [0usize; 3];
    for gmask in 1u64..(1u64 << pairs.len()) {
        let edges : Vec<(usize, usize)> = pairs.iter().enumerate().filter(|(k, _)| gmask >> k & 1 == 1).map(|(_, &e)| e).collect();
        let is_edge = |i : usize, j : usize| edges.iter().any(|&(a, b)| (a == i && b == j) || (a == j && b == i));
        let mut corners : Vec<u32> = (0..=full).filter(|&s| edges.iter().all(|&(a, b)| !(s >> a & 1 == 1 && s >> b & 1 == 1))).collect();
        corners.push(full);
        let mut faces : Vec<u32> = (0..n).map(|i| 1u32 << i).collect();
        for &(i, j) in &pairs {
            if !is_edge(i, j) {
                faces.push(1 << i | 1 << j);
            }
        }
        graphs += 1;
        if !not_in_span::<F2>(&corners, &faces, full) {
            fails[0] += 1;
        }
        if !not_in_span::<F3>(&corners, &faces, full) {
            fails[1] += 1;
        }
        if n <= 5 && !not_in_span::<Q>(&corners, &faces, full) {
            fails[2] += 1;
        }
    }
    println!("mobius n = {n}: {graphs} graphs with an edge; failures F_2 {}, F_3 {}, Q {}{}", fails[0], fails[1], fails[2], if n > 5 { " (Q not run for n > 5)" } else { "" });
}

fn complexes(n : usize, trials : usize, seed : u64) {
    let mut rng = Rng::new(seed);
    let full : u32 = (1u32 << n) - 1;
    let mut fails = [0usize; 2];
    let mut done = 0;
    for _ in 0..trials {
        // A random complex: generated by random sets, closed downwards.
        let mut gens : Vec<u32> = Vec::new();
        for _ in 0..(1 + rng.below(6)) {
            gens.push(rng.below(full as usize + 1) as u32);
        }
        for i in 0..n {
            gens.push(1 << i);
        }
        let in_k = |s : u32| gens.iter().any(|&g| s & !g == 0);
        let kset : Vec<u32> = (0..=full).filter(|&s| in_k(s)).collect();
        let outside : Vec<u32> = (0..=full).filter(|&s| !in_k(s)).collect();
        if outside.is_empty() {
            continue;
        }
        let m = outside[rng.below(outside.len())];
        let mut corners = kset.clone();
        corners.push(m);
        let faces : Vec<u32> = kset.iter().copied().filter(|s| s.count_ones() >= 1 && s.count_ones() <= 2).collect();
        done += 1;
        if !not_in_span::<F2>(&corners, &faces, m) {
            fails[0] += 1;
        }
        if !not_in_span::<F3>(&corners, &faces, m) {
            fails[1] += 1;
        }
    }
    println!("complexes n = {n}: {done} random complexes with a set outside; failures F_2 {}, F_3 {}", fails[0], fails[1]);
}

// ---------------------------------------------------------------------------
// Part 2: an explicit model of the structure of Section 3.
// ---------------------------------------------------------------------------

/// A finite structure: points and classes with positions in one linear order,
/// and a partial function F from pairs of distinct points to classes.
#[derive(Clone, Debug)]
struct Model {
    point_pos : Vec<i64>,
    class_pos : Vec<i64>,
    f : HashMap<(usize, usize), usize>,
}

impl Model {
    fn get_f(&self, x : usize, y : usize) -> Option<usize> {
        let key = if self.point_pos[x] < self.point_pos[y] { (x, y) } else { (y, x) };
        self.f.get(&key).copied()
    }

    fn set_f(&mut self, x : usize, y : usize, k : usize) {
        let key = if self.point_pos[x] < self.point_pos[y] { (x, y) } else { (y, x) };
        self.f.insert(key, k);
    }

    /// The type of a configuration (a list of points, in increasing order),
    /// together with a distinguished class `e` (or None): the interleaving of
    /// the points and of the classes of their pairs, the table of F, and the
    /// place of e among these classes.
    fn type_of(&self, conf : &[usize], e : Option<usize>) -> (Vec<u8>, Vec<Option<usize>>, Option<usize>) {
        let mut classes : BTreeSet<(i64, usize)> = BTreeSet::new();
        for i in 0..conf.len() {
            for j in i + 1..conf.len() {
                if let Some(k) = self.get_f(conf[i], conf[j]) {
                    classes.insert((self.class_pos[k], k));
                }
            }
        }
        if let Some(e) = e {
            classes.insert((self.class_pos[e], e));
        }
        let class_list : Vec<usize> = classes.iter().map(|&(_, k)| k).collect();
        let index : HashMap<usize, usize> = class_list.iter().enumerate().map(|(i, &k)| (k, i)).collect();
        let mut tokens : Vec<(i64, u8)> = conf.iter().map(|&p| (self.point_pos[p], 0u8)).collect();
        tokens.extend(class_list.iter().map(|&k| (self.class_pos[k], 1u8)));
        tokens.sort();
        for w in tokens.windows(2) {
            assert!(w[0].0 != w[1].0, "two elements at the same position");
        }
        let pattern : Vec<u8> = tokens.iter().map(|&(_, t)| t).collect();
        let mut table = Vec::new();
        for i in 0..conf.len() {
            for j in i + 1..conf.len() {
                table.push(self.get_f(conf[i], conf[j]).map(|k| index[&k]));
            }
        }
        (pattern, table, e.map(|e| index[&e]))
    }
}

/// A random configuration: n points at positions 10, 20, ...; classes at
/// positions 10 r + o with o in {3, 5, 7}; every pair undefined, in e (class
/// 0) or in one of `others` other classes. At least one pair lies in e.
fn random_configuration(rng : &mut Rng, n : usize, others : usize) -> Model {
    loop {
        let point_pos : Vec<i64> = (0..n).map(|i| 10 * (i as i64 + 1)).collect();
        let mut used = BTreeSet::new();
        let mut class_pos = Vec::new();
        while class_pos.len() < others + 1 {
            let r = rng.below(n + 1) as i64;
            let o = [3i64, 5, 7][rng.below(3)];
            let p = 10 * r + o;
            if used.insert(p) {
                class_pos.push(p);
            }
        }
        let mut model = Model { point_pos, class_pos, f : HashMap::new() };
        let mut has_e = false;
        for i in 0..n {
            for j in i + 1..n {
                let r = rng.below(10);
                if r < 3 {
                    continue;
                }
                let k = if r < 6 { 0 } else { 1 + rng.below(others.max(1)).min(others.saturating_sub(1)) };
                let k = if others == 0 { 0 } else { k };
                if k == 0 {
                    has_e = true;
                }
                model.f.insert((i, j), k);
            }
        }
        if has_e {
            return model;
        }
    }
}

/// A coordinate that the extractability condition may have to kill: an
/// element of the level-2 imaginaries supported on the configuration.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Coord {
    Point(usize),
    Pair(usize, usize),
    Class(usize, usize),
    FlagMin(usize, usize),
    FlagMax(usize, usize),
    /// The flag (point s, class of the pair (u, v)), for any s.
    FlagX(usize, usize, usize),
    Star,
}

/// The value of a coordinate on a configuration (a list of points of a model).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Value {
    P(usize),
    PP(usize, usize),
    C(usize),
    PC(usize, usize),
    Star,
    Undefined,
}

fn value(model : &Model, conf : &[usize], c : &Coord) -> Value {
    match *c {
        Coord::Point(s) => Value::P(conf[s]),
        Coord::Pair(s, t) => Value::PP(conf[s], conf[t]),
        Coord::Class(s, t) => model.get_f(conf[s], conf[t]).map(Value::C).unwrap_or(Value::Undefined),
        Coord::FlagMin(s, t) => model.get_f(conf[s], conf[t]).map(|k| Value::PC(conf[s], k)).unwrap_or(Value::Undefined),
        Coord::FlagMax(s, t) => model.get_f(conf[s], conf[t]).map(|k| Value::PC(conf[t], k)).unwrap_or(Value::Undefined),
        Coord::FlagX(s, u, v) => model.get_f(conf[u], conf[v]).map(|k| Value::PC(conf[s], k)).unwrap_or(Value::Undefined),
        Coord::Star => Value::Star,
    }
}

/// The coordinates of the level-2 imaginaries supported on a configuration of
/// n points, with a flag that says whether the coordinate defines the target.
/// `defines` decides this from the coordinate and the base configuration.
fn coordinates(model : &Model, conf : &[usize], defines : &dyn Fn(&Coord) -> bool) -> Vec<(Coord, bool)> {
    let n = conf.len();
    let mut out = vec![(Coord::Star, defines(&Coord::Star))];
    for s in 0..n {
        out.push((Coord::Point(s), defines(&Coord::Point(s))));
    }
    for s in 0..n {
        for t in s + 1..n {
            out.push((Coord::Pair(s, t), defines(&Coord::Pair(s, t))));
            if model.get_f(conf[s], conf[t]).is_some() {
                for c in [Coord::Class(s, t), Coord::FlagMin(s, t), Coord::FlagMax(s, t)] {
                    let d = defines(&c);
                    out.push((c, d));
                }
                // Flags (x, class of {s, t}) for every point x of the
                // configuration: elements of level 2 with a support in D.
                for x in 0..n {
                    let c = Coord::FlagX(x, s, t);
                    let d = defines(&c);
                    out.push((c, d));
                }
            }
        }
    }
    out
}

/// Solves: w on the corners, with zero marginals at every killed coordinate.
/// Returns the dimension of the solution space and the dimension of its image
/// under `target` (the map from corners to the values of the target sort).
fn solve<F : Field>(model : &Model, corners : &[Vec<usize>], killed : &[Coord], target : &dyn Fn(&[usize]) -> Value) -> (usize, usize) {
    let ncol = corners.len();
    let mut rows : Vec<Vec<F>> = Vec::new();
    for c in killed {
        let mut by_value : BTreeMap<Value, Vec<usize>> = BTreeMap::new();
        for (i, conf) in corners.iter().enumerate() {
            by_value.entry(value(model, conf, c)).or_default().push(i);
        }
        for (_, idx) in by_value {
            let mut row = vec![F::zero(); ncol];
            for i in idx {
                row[i] = F::one();
            }
            rows.push(row);
        }
    }
    let ns = nullspace(&rows, ncol);
    // Image: for each solution, the vector of sums over each target value.
    let mut values : BTreeMap<Value, Vec<usize>> = BTreeMap::new();
    for (i, conf) in corners.iter().enumerate() {
        values.entry(target(conf)).or_default().push(i);
    }
    let images : Vec<Vec<F>> = ns
        .iter()
        .map(|w| values.values().map(|idx| idx.iter().fold(F::zero(), |acc, &i| acc.add(&w[i]))).collect())
        .collect();
    let rank = local_coefficients::linalg::span(&images, values.len()).rank();
    (ns.len(), rank)
}

/// Builds the grid model of Proposition 3.6 for the class e = 0 of the base
/// configuration `base` (points 0..n-1 of the base model). Returns the grid
/// model, the list of corners (as configurations) and the class c' (= new).
fn class_grid(base : &Model, n : usize) -> (Model, Vec<Vec<usize>>, Vec<u32>) {
    // Grid points: (s, a) has number 2 s + a and position pos(s) + a.
    let mut point_pos = Vec::new();
    for s in 0..n {
        point_pos.push(base.point_pos[s]);
        point_pos.push(base.point_pos[s] + 1);
    }
    let mut class_pos = base.class_pos.clone();
    let c_new = class_pos.len();
    class_pos.push(base.class_pos[0] + 1);
    let mut grid = Model { point_pos, class_pos, f : HashMap::new() };
    for s in 0..n {
        for t in s + 1..n {
            if let Some(k) = base.get_f(s, t) {
                for a in 0..2 {
                    for b in 0..2 {
                        let kk = if k == 0 && a == 1 && b == 1 { c_new } else { k };
                        grid.set_f(2 * s + a, 2 * t + b, kk);
                    }
                }
            }
        }
    }
    let gamma : Vec<(usize, usize)> = (0..n).flat_map(|s| (s + 1..n).map(move |t| (s, t))).filter(|&(s, t)| base.get_f(s, t) == Some(0)).collect();
    let full : u32 = (1u32 << n) - 1;
    let mut masks : Vec<u32> = (0..=full).filter(|&m| gamma.iter().all(|&(s, t)| !(m >> s & 1 == 1 && m >> t & 1 == 1))).collect();
    masks.push(full);
    let corners : Vec<Vec<usize>> = masks.iter().map(|&m| (0..n).map(|s| 2 * s + (m >> s & 1) as usize).collect()).collect();
    (grid, corners, masks)
}

fn classgrid(trials : usize, maxpoints : usize, seed : u64) {
    let mut rng = Rng::new(seed);
    let mut stats = [0usize; 6];
    for trial in 0..trials {
        let n = 2 + rng.below(maxpoints - 1);
        let others = rng.below(3);
        let base = random_configuration(&mut rng, n, others);
        let conf : Vec<usize> = (0..n).collect();
        let base_type = base.type_of(&conf, Some(0));
        let (grid, corners, _masks) = class_grid(&base, n);
        // Every corner must be a copy of (e, D): the class of a Γ-pair plays e.
        let mut all_copies = true;
        let mut e_values = Vec::new();
        for c in &corners {
            // The class of the corner: the class of some pair that is in e in D.
            let (s, t) = (0..n).flat_map(|s| (s + 1..n).map(move |t| (s, t))).find(|&(s, t)| base.get_f(s, t) == Some(0)).unwrap();
            let ec = grid.get_f(c[s], c[t]).unwrap();
            e_values.push(ec);
            if grid.type_of(c, Some(ec)) != base_type {
                all_copies = false;
            }
        }
        // The coordinates and whether they define e (Lemma 3.4).
        let defines = |c : &Coord| -> bool {
            match *c {
                Coord::Pair(s, t) | Coord::Class(s, t) | Coord::FlagMin(s, t) | Coord::FlagMax(s, t) => base.get_f(s, t) == Some(0),
                Coord::FlagX(_, u, v) => base.get_f(u, v) == Some(0),
                _ => false,
            }
        };
        let killed : Vec<Coord> = coordinates(&base, &conf, &defines).into_iter().filter(|(_, d)| !d).map(|(c, _)| c).collect();
        let (gs, gt) = (0..n).flat_map(|s| (s + 1..n).map(move |t| (s, t))).find(|&(s, t)| base.get_f(s, t) == Some(0)).unwrap();
        let target = |c : &[usize]| Value::C(grid.get_f(c[gs], c[gt]).unwrap());
        let (d2, r2) = solve::<F2>(&grid, &corners, &killed, &target);
        let (d3, r3) = solve::<F3>(&grid, &corners, &killed, &target);
        let (dq, rq) = if corners.len() <= 40 { solve::<Q>(&grid, &corners, &killed, &target) } else { (0, 1) };
        stats[0] += 1;
        if all_copies {
            stats[1] += 1;
        }
        if r2 > 0 {
            stats[2] += 1;
        }
        if r3 > 0 {
            stats[3] += 1;
        }
        if rq > 0 {
            stats[4] += 1;
        }
        if trial < 5 {
            println!("trial {trial}: {n} points, {} corners, copies {all_copies}, solutions F_2 {d2} (image rank {r2}), F_3 {d3} ({r3}), Q {dq} ({rq})", corners.len());
        }
        if !all_copies || r2 == 0 || r3 == 0 || rq == 0 {
            stats[5] += 1;
            println!("PROBLEM in trial {trial}: {:?}", base);
        }
    }
    println!("classgrid: {} trials; all corners copies in {}; non-zero image: F_2 {}, F_3 {}, Q {}; problems {}", stats[0], stats[1], stats[2], stats[3], stats[4], stats[5]);
}

// ---------------------------------------------------------------------------
// Part 3: all level-2 sorts of the structure, with the grids of Section 3.
// ---------------------------------------------------------------------------

/// The element e of a level-2 sort, given on the base configuration: the
/// class 0 (Class), the flag (point a, class 0) with a below the class (Flag),
/// the pair of points a < b (Pair), or the point a (Point).
#[derive(Clone, Copy, Debug)]
enum Target {
    Class,
    Flag(usize),
    Pair(usize, usize),
    Point(usize),
}

/// Whether a coordinate defines the target. This uses Lemma 3.4 of the report:
/// the quotients of a pair {s, t} with class k are the pair, the flags (s, k)
/// and (t, k), the points s and t, the class k and the one-point sort; a
/// coordinate defines a and k iff it is one of the listed elements.
fn defines_target(base : &Model, target : Target, c : &Coord) -> bool {
    let k0 = Some(0usize);
    match target {
        Target::Class => match *c {
            Coord::Pair(s, t) | Coord::Class(s, t) | Coord::FlagMin(s, t) | Coord::FlagMax(s, t) => base.get_f(s, t) == k0,
            Coord::FlagX(_, u, v) => base.get_f(u, v) == k0,
            _ => false,
        },
        Target::Flag(a) => match *c {
            Coord::FlagX(x, u, v) => x == a && base.get_f(u, v) == k0,
            Coord::Pair(s, t) => (s == a || t == a) && base.get_f(s, t) == k0,
            Coord::FlagMin(s, t) => s == a && base.get_f(s, t) == k0,
            Coord::FlagMax(s, t) => t == a && base.get_f(s, t) == k0,
            _ => false,
        },
        Target::Pair(a, b) => matches!(*c, Coord::Pair(s, t) if s == a && t == b),
        Target::Point(a) => match *c {
            Coord::FlagX(x, _, _) => x == a,
            Coord::Point(s) => s == a,
            Coord::Pair(s, t) => s == a || t == a,
            Coord::FlagMin(s, _) => s == a,
            Coord::FlagMax(_, t) => t == a,
            _ => false,
        },
    }
}

/// The grid model: the point (s, x) of the base point s and the bit x has the
/// number 2 s + x and the position pos(s) + x. The classes are those of the
/// base and one new class c' (number = number of base classes), placed just
/// above the class 0. `rule(s, t, x, y)` gives the class of the pair
/// ((s, x), (t, y)) for a defined base pair (s, t); undefined base pairs stay
/// undefined, and so do the pairs ((s, 0), (s, 1)).
fn build_grid(base : &Model, n : usize, rule : &dyn Fn(usize, usize, usize, usize) -> usize) -> Model {
    let mut point_pos = Vec::new();
    for s in 0..n {
        point_pos.push(base.point_pos[s]);
        point_pos.push(base.point_pos[s] + 1);
    }
    let mut class_pos = base.class_pos.clone();
    class_pos.push(base.class_pos[0] + 1);
    let mut grid = Model { point_pos, class_pos, f : HashMap::new() };
    for s in 0..n {
        for t in s + 1..n {
            if base.get_f(s, t).is_some() {
                for x in 0..2 {
                    for y in 0..2 {
                        grid.set_f(2 * s + x, 2 * t + y, rule(s, t, x, y));
                    }
                }
            }
        }
    }
    grid
}

/// Solves for w on the corners with zero marginals at the killed coordinates,
/// and tests whether `expected` (a vector indexed by target values) lies in the
/// image of the solutions under the map "sum over each target value".
/// Returns (dimension of solutions, rank of the image, expected in image).
fn solve_contains<F : Field>(model : &Model, corners : &[Vec<usize>], killed : &[Coord], target : &dyn Fn(&[usize]) -> Value, expected : &[(Value, i64)]) -> (usize, usize, bool) {
    let ncol = corners.len();
    let mut rows : Vec<Vec<F>> = Vec::new();
    for c in killed {
        let mut by_value : BTreeMap<Value, Vec<usize>> = BTreeMap::new();
        for (i, conf) in corners.iter().enumerate() {
            by_value.entry(value(model, conf, c)).or_default().push(i);
        }
        for (_, idx) in by_value {
            let mut row = vec![F::zero(); ncol];
            for i in idx {
                row[i] = F::one();
            }
            rows.push(row);
        }
    }
    let ns = nullspace(&rows, ncol);
    let mut values : BTreeMap<Value, Vec<usize>> = BTreeMap::new();
    for (i, conf) in corners.iter().enumerate() {
        values.entry(target(conf)).or_default().push(i);
    }
    for (v, _) in expected {
        values.entry(v.clone()).or_default();
    }
    let keys : Vec<Value> = values.keys().cloned().collect();
    let images : Vec<Vec<F>> = ns.iter().map(|w| values.values().map(|idx| idx.iter().fold(F::zero(), |acc, &i| acc.add(&w[i]))).collect()).collect();
    let ech = local_coefficients::linalg::span(&images, keys.len());
    let mut exp = vec![F::zero(); keys.len()];
    for (v, c) in expected {
        let i = keys.iter().position(|k| k == v).unwrap();
        exp[i] = exp[i].add(&F::from_int(*c));
    }
    (ns.len(), ech.rank(), ech.contains(&exp))
}

/// One test: builds the grid of the report for the target, checks that every
/// corner is a copy of the base configuration, and solves over F_2, F_3, Q.
/// Returns (all corners are copies, expected vector in the image over F_2,
/// F_3, Q), or None if the configuration does not fit the target.
fn sort_test(base : &Model, n : usize, target : Target) -> Option<(bool, [bool; 3], usize)> {
    let gamma : Vec<(usize, usize)> = (0..n).flat_map(|s| (s + 1..n).map(move |t| (s, t))).filter(|&(s, t)| base.get_f(s, t) == Some(0)).collect();
    let c_new = base.class_pos.len();
    let conf : Vec<usize> = (0..n).collect();
    let point = |s : usize, x : usize| 2 * s + x;
    // Bits of the corners, and the grid.
    let (grid, bits_list, target_value, expected) : (Model, Vec<Vec<usize>>, Box<dyn Fn(&Model, &[usize]) -> Value>, Vec<(Value, i64)>) = match target {
        Target::Class => {
            if gamma.is_empty() {
                return None;
            }
            let rule = |s : usize, t : usize, x : usize, y : usize| {
                let k = base.get_f(s, t).unwrap();
                if k == 0 && x == 1 && y == 1 { c_new } else { k }
            };
            let grid = build_grid(base, n, &rule);
            // Corners: the empty set, singletons, non-edges, everything.
            let mut bits_list = vec![vec![0; n]];
            for s in 0..n {
                let mut b = vec![0; n];
                b[s] = 1;
                bits_list.push(b);
            }
            for s in 0..n {
                for t in s + 1..n {
                    if !gamma.contains(&(s, t)) {
                        let mut b = vec![0; n];
                        b[s] = 1;
                        b[t] = 1;
                        bits_list.push(b);
                    }
                }
            }
            bits_list.push(vec![1; n]);
            let (gs, gt) = gamma[0];
            let tv : Box<dyn Fn(&Model, &[usize]) -> Value> = Box::new(move |g : &Model, c : &[usize]| Value::C(g.get_f(c[gs], c[gt]).unwrap()));
            (grid, bits_list, tv, vec![(Value::C(c_new), 1), (Value::C(0), -1)])
        }
        Target::Flag(a) => {
            if gamma.is_empty() || base.point_pos[a] > base.class_pos[0] {
                return None;
            }
            let na : Vec<usize> = (0..n).filter(|&t| t != a && base.get_f(a, t) == Some(0)).collect();
            let r : Vec<usize> = (0..n).filter(|&t| t != a && !na.contains(&t)).collect();
            if na.is_empty() && r.len() < 2 {
                return None;
            }
            let rule = |s : usize, t : usize, x : usize, y : usize| {
                let k = base.get_f(s, t).unwrap();
                if k != 0 {
                    k
                } else if s == a {
                    if y == 1 { c_new } else { 0 }
                } else if t == a {
                    if x == 1 { c_new } else { 0 }
                } else if x == 1 && y == 1 {
                    c_new
                } else {
                    0
                }
            };
            let grid = build_grid(base, n, &rule);
            let mut bits_list = Vec::new();
            for alpha in 0..2 {
                // beta = 0, R all 0.
                let mut b = vec![0; n];
                b[a] = alpha;
                bits_list.push(b.clone());
                for &x in &r {
                    let mut bb = b.clone();
                    bb[x] = 1;
                    bits_list.push(bb);
                }
                // The special corner: beta = 1 and all of R moved.
                let mut bb = vec![1; n];
                bb[a] = alpha;
                bits_list.push(bb);
            }
            let (gs, gt) = gamma[0];
            let tv : Box<dyn Fn(&Model, &[usize]) -> Value> = Box::new(move |g : &Model, c : &[usize]| Value::PC(c[a], g.get_f(c[gs], c[gt]).unwrap()));
            let exp = vec![
                (Value::PC(point(a, 0), 0), 1),
                (Value::PC(point(a, 1), 0), -1),
                (Value::PC(point(a, 0), c_new), -1),
                (Value::PC(point(a, 1), c_new), 1),
            ];
            (grid, bits_list, tv, exp)
        }
        Target::Pair(a, b) => {
            let rule = |s : usize, t : usize, _x : usize, _y : usize| base.get_f(s, t).unwrap();
            let grid = build_grid(base, n, &rule);
            let mut bits_list = Vec::new();
            for x in 0..2 {
                for y in 0..2 {
                    let mut bb = vec![0; n];
                    bb[a] = x;
                    bb[b] = y;
                    bits_list.push(bb);
                }
            }
            let tv : Box<dyn Fn(&Model, &[usize]) -> Value> = Box::new(move |_g : &Model, c : &[usize]| Value::PP(c[a], c[b]));
            let exp = vec![
                (Value::PP(point(a, 0), point(b, 0)), 1),
                (Value::PP(point(a, 1), point(b, 0)), -1),
                (Value::PP(point(a, 0), point(b, 1)), -1),
                (Value::PP(point(a, 1), point(b, 1)), 1),
            ];
            (grid, bits_list, tv, exp)
        }
        Target::Point(a) => {
            let rule = |s : usize, t : usize, _x : usize, _y : usize| base.get_f(s, t).unwrap();
            let grid = build_grid(base, n, &rule);
            let mut bits_list = Vec::new();
            for x in 0..2 {
                let mut bb = vec![0; n];
                bb[a] = x;
                bits_list.push(bb);
            }
            let tv : Box<dyn Fn(&Model, &[usize]) -> Value> = Box::new(move |_g : &Model, c : &[usize]| Value::P(c[a]));
            (grid, bits_list, tv, vec![(Value::P(point(a, 0)), 1), (Value::P(point(a, 1)), -1)])
        }
    };
    let corners : Vec<Vec<usize>> = bits_list.iter().map(|b| (0..n).map(|s| point(s, b[s])).collect()).collect();
    // The type of the base, with the class 0 if the target involves it.
    let with_class = matches!(target, Target::Class | Target::Flag(_));
    let base_type = base.type_of(&conf, if with_class { Some(0) } else { None });
    let mut copies = true;
    for c in &corners {
        let e = if with_class {
            let (gs, gt) = gamma[0];
            Some(grid.get_f(c[gs], c[gt]).unwrap())
        } else {
            None
        };
        if grid.type_of(c, e) != base_type {
            copies = false;
        }
    }
    let killed : Vec<Coord> = coordinates(base, &conf, &|c| defines_target(base, target, c)).into_iter().filter(|(_, d)| !d).map(|(c, _)| c).collect();
    let tf = |c : &[usize]| target_value(&grid, c);
    let (_, _, ok2) = solve_contains::<F2>(&grid, &corners, &killed, &tf, &expected);
    let (_, _, ok3) = solve_contains::<F3>(&grid, &corners, &killed, &tf, &expected);
    let (_, _, okq) = solve_contains::<Q>(&grid, &corners, &killed, &tf, &expected);
    Some((copies, [ok2, ok3, okq], corners.len()))
}

fn sorts(trials : usize, maxpoints : usize, seed : u64) {
    let mut rng = Rng::new(seed);
    let names = ["class", "flag", "pair", "point"];
    let mut stats = vec![[0usize; 5]; 4];
    for _ in 0..trials {
        let n = 2 + rng.below(maxpoints - 1);
        let others = rng.below(3);
        let base = random_configuration(&mut rng, n, others);
        let a = rng.below(n);
        let mut b = rng.below(n);
        if b == a {
            b = (a + 1) % n;
        }
        let (a2, b2) = if a < b { (a, b) } else { (b, a) };
        let targets = [Target::Class, Target::Flag(a), Target::Pair(a2, b2), Target::Point(a)];
        for (i, &t) in targets.iter().enumerate() {
            if let Some((copies, oks, _)) = sort_test(&base, n, t) {
                stats[i][0] += 1;
                if copies {
                    stats[i][1] += 1;
                }
                for f in 0..3 {
                    if oks[f] {
                        stats[i][2 + f] += 1;
                    }
                }
                if !copies || oks.iter().any(|&o| !o) {
                    println!("PROBLEM: target {:?}, copies {copies}, {:?}, base {:?}", t, oks, base);
                }
            }
        }
    }
    for i in 0..4 {
        println!("sort {:5}: {} configurations; all corners copies {}; expected vector in the image: F_2 {}, F_3 {}, Q {}", names[i], stats[i][0], stats[i][1], stats[i][2], stats[i][3], stats[i][4]);
    }
}

// ---------------------------------------------------------------------------
// Part 4: control with (Q, E, <) and three classes, level 1.
// ---------------------------------------------------------------------------

fn control3(trials : usize, seed : u64) {
    let mut rng = Rng::new(seed);
    let mut zero_two = 0usize;
    let mut nonzero_one = 0usize;
    for _ in 0..trials {
        // A window: points 0..m-1 in order, with random classes in {0, 1, 2}.
        let m = 6 + rng.below(6);
        let class : Vec<usize> = (0..m).map(|_| rng.below(3)).collect();
        // D = (y1 < y2) in two different classes, e = the third class. Copies:
        // all pairs (y1' < y2') of the window with distinct classes, with the
        // same pattern of classes up to a permutation of the three classes
        // (every permutation is induced by an automorphism). Killed: y1, y2,
        // [y1], [y2].
        let mut corners : Vec<(usize, usize, usize)> = Vec::new();
        for i in 0..m {
            for j in i + 1..m {
                if class[i] != class[j] {
                    corners.push((i, j, 3 - class[i] - class[j]));
                }
            }
        }
        if corners.is_empty() {
            continue;
        }
        let ncol = corners.len();
        let mut rows : Vec<Vec<F3>> = Vec::new();
        for key in 0..4 {
            let mut by : BTreeMap<usize, Vec<usize>> = BTreeMap::new();
            for (idx, &(i, j, _)) in corners.iter().enumerate() {
                let v = match key {
                    0 => i,
                    1 => j,
                    2 => 100 + class[i],
                    _ => 100 + class[j],
                };
                by.entry(v + 1000 * key).or_default().push(idx);
            }
            for (_, idx) in by {
                let mut row = vec![F3::zero(); ncol];
                for k in idx {
                    row[k] = F3::one();
                }
                rows.push(row);
            }
        }
        let ns = nullspace(&rows, ncol);
        let image_nonzero = ns.iter().any(|w| {
            (0..3).any(|e| corners.iter().enumerate().filter(|(_, c)| c.2 == e).fold(F3::zero(), |a, (k, _)| a.add(&w[k])) != F3::zero())
        });
        if !image_nonzero {
            zero_two += 1;
        }
        // D = (y1) in one other class: copies (y1', e') with class(y1') != e'.
        let mut corners1 : Vec<(usize, usize)> = Vec::new();
        for i in 0..m {
            for e in 0..3 {
                if e != class[i] {
                    corners1.push((i, e));
                }
            }
        }
        let ncol1 = corners1.len();
        let mut rows1 : Vec<Vec<F3>> = Vec::new();
        for key in 0..2 {
            let mut by : BTreeMap<usize, Vec<usize>> = BTreeMap::new();
            for (idx, &(i, _)) in corners1.iter().enumerate() {
                let v = if key == 0 { i } else { 100 + class[i] };
                by.entry(v + 1000 * key).or_default().push(idx);
            }
            for (_, idx) in by {
                let mut row = vec![F3::zero(); ncol1];
                for k in idx {
                    row[k] = F3::one();
                }
                rows1.push(row);
            }
        }
        let ns1 = nullspace(&rows1, ncol1);
        let nz1 = ns1.iter().any(|w| (0..3).any(|e| corners1.iter().enumerate().filter(|(_, c)| c.1 == e).fold(F3::zero(), |a, (k, _)| a.add(&w[k])) != F3::zero()));
        if nz1 {
            nonzero_one += 1;
        }
    }
    println!("control3: {trials} windows; image 0 for D = two points in the two other classes: {zero_two}; image non-zero for D = one point: {nonzero_one}");
}

/// Negative controls for the class sort: (1) also kill the pairs of e and the
/// flags of e (as if they did not define e); (2) drop the special corner.
/// In both cases the expected vector c' - c should not be in the image.
fn controls(trials : usize, maxpoints : usize, seed : u64) {
    let mut rng = Rng::new(seed);
    let mut counts = [0usize; 3];
    for _ in 0..trials {
        let n = 2 + rng.below(maxpoints - 1);
        let others = rng.below(3);
        let base = random_configuration(&mut rng, n, others);
        let gamma : Vec<(usize, usize)> = (0..n).flat_map(|s| (s + 1..n).map(move |t| (s, t))).filter(|&(s, t)| base.get_f(s, t) == Some(0)).collect();
        let c_new = base.class_pos.len();
        let rule = |s : usize, t : usize, x : usize, y : usize| {
            let k = base.get_f(s, t).unwrap();
            if k == 0 && x == 1 && y == 1 { c_new } else { k }
        };
        let grid = build_grid(&base, n, &rule);
        let mut bits_list = vec![vec![0; n]];
        for s in 0..n {
            let mut b = vec![0; n];
            b[s] = 1;
            bits_list.push(b);
        }
        for s in 0..n {
            for t in s + 1..n {
                if !gamma.contains(&(s, t)) {
                    let mut b = vec![0; n];
                    b[s] = 1;
                    b[t] = 1;
                    bits_list.push(b);
                }
            }
        }
        let corners_nospecial : Vec<Vec<usize>> = bits_list.iter().map(|b| (0..n).map(|s| 2 * s + b[s]).collect()).collect();
        bits_list.push(vec![1; n]);
        let corners : Vec<Vec<usize>> = bits_list.iter().map(|b| (0..n).map(|s| 2 * s + b[s]).collect()).collect();
        let conf : Vec<usize> = (0..n).collect();
        let (gs, gt) = gamma[0];
        let tf = |c : &[usize]| Value::C(grid.get_f(c[gs], c[gt]).unwrap());
        let expected = vec![(Value::C(c_new), 1), (Value::C(0), -1)];
        // (1) kill everything except the class coordinates of e.
        let killed1 : Vec<Coord> = coordinates(&base, &conf, &|c| matches!(*c, Coord::Class(s, t) if base.get_f(s, t) == Some(0))).into_iter().filter(|(_, d)| !d).map(|(c, _)| c).collect();
        let (_, _, ok1) = solve_contains::<F3>(&grid, &corners, &killed1, &tf, &expected);
        // (2) correct killing, no special corner.
        let killed2 : Vec<Coord> = coordinates(&base, &conf, &|c| defines_target(&base, Target::Class, c)).into_iter().filter(|(_, d)| !d).map(|(c, _)| c).collect();
        let (_, _, ok2) = solve_contains::<F3>(&grid, &corners_nospecial, &killed2, &tf, &expected);
        counts[0] += 1;
        if !ok1 {
            counts[1] += 1;
        }
        if !ok2 {
            counts[2] += 1;
        }
    }
    println!("controls: {} configurations; expected vector NOT in the image when the pairs of e are killed: {}; NOT in the image without the special corner: {}", counts[0], counts[1], counts[2]);
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let num = |i : usize, d : u64| -> u64 { args.get(i).and_then(|s| s.parse().ok()).unwrap_or(d) };
    match args.get(1).map(|s| s.as_str()) {
        Some("mobius") => mobius(num(2, 4) as usize),
        Some("complexes") => complexes(num(2, 5) as usize, num(3, 1000) as usize, num(4, 1)),
        Some("classgrid") => classgrid(num(2, 200) as usize, num(3, 5) as usize, num(4, 1)),
        Some("sorts") => sorts(num(2, 200) as usize, num(3, 5) as usize, num(4, 1)),
        Some("controls") => controls(num(2, 200) as usize, num(3, 5) as usize, num(4, 1)),
        Some("control3") => control3(num(2, 200) as usize, num(3, 1)),
        _ => eprintln!("usage: refute12d mobius N | complexes N TRIALS SEED | classgrid TRIALS MAXPOINTS SEED | sorts TRIALS MAXPOINTS SEED | control3 TRIALS SEED"),
    }
}
