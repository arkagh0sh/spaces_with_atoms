//! Gap G2 of `proof/02-gaps.md`: slice replacement for relations of arity 3.
//! The report is `proof/03-example-G2.md`.
//!
//! The structures are the random ordered 3-uniform hypergraph (`hypergraph`)
//! and the random 3-uniform hypergraph with two generic linear orders
//! (`hypergraph-two-orders`, defined in this file).
//!
//! A *cog type* of an orbit Q of increasing d-tuples is a structure on 2d
//! points a_1, b_1, ..., a_d, b_d (the points 0, 1, ..., 2d - 1) such that
//! (a_1, ..., a_d) is in Q and, for each i, the map that sends a_i to b_i and
//! fixes the other 2d - 2 points is an isomorphism (the pair is *exchangeable*).
//! For the two structures of this file, every such pair (a, b) lies in a duo
//! orbit (the report, Lemma 3.1). So the cogs of Q inside a finite window are
//! the translates of the cogs of the cog types.
//!
//! Usage:
//!   gap2_slice check PART [SIZE]
//!       tests of `hypergraph-two-orders`. PART is `age` (numbers of structures,
//!       closed under substructures), `amalgamation` (one-point amalgamation
//!       over bases with at most SIZE points) or `primitive` (the exact test of
//!       primitivity on tuples of length SIZE)
//!   gap2_slice e2 THEORY FIELD
//!       the example with d = 2 of the report
//!   gap2_slice e3 THEORY FIELD
//!       the example with d = 3 of the report
//!   gap2_slice scan THEORY FIELD [BUDGET]
//!       all squares on four points p_0 < p_1 < z < z' (d = 2); the search
//!       over the windows with at most one more point is complete; BUDGET is
//!       the number of random windows with two more points that the search
//!       visits after that (default 0: none; the seed is fixed)
//!   gap2_slice mainstep THEORY D FIELD N [MAX_S] [EXTRA]
//!       certificates for the main step: for each orbit Q of d-tuples and
//!       each structure S with N points (a sample of MAX_S), the dimension of
//!       the balanced vectors of Q in S and of the combinations of cogs
//!       inside windows with at most EXTRA more points (default 1)
//!
//! THEORY: hypergraph | hypergraph-two-orders
//! FIELD: 2 | 3 | q

use local_coefficients::field::{Field, Rng, F2, F3, Q};
use local_coefficients::instance::sample;
use local_coefficients::linalg::{span, Echelon};
use local_coefficients::local::{local_data, local_side, Generator, PointSet};
use local_coefficients::primitive::primitive_on_tuples;
use local_coefficients::structure::{mask_of, points_of, subsets, Structure};
use local_coefficients::theories::OrderedHypergraph;
use local_coefficients::theory::{check_hereditary, check_one_point_amalgamation, types, Slot, Theory};
use local_coefficients::window::{embeddings, image_of, window_trace};
use rayon::prelude::*;
use std::collections::{BTreeMap, HashSet};
use std::time::Instant;

/// The random 3-uniform hypergraph with two generic linear orders. The
/// relation 0 is the hypergraph. The relation 1 is the second linear order.
/// The first linear order is the order of the points.
struct HypergraphTwoOrders;

impl Theory for HypergraphTwoOrders {
    fn name(&self) -> &'static str {
        "random 3-uniform hypergraph with two linear orders"
    }

    fn arities(&self) -> Vec<usize> {
        vec![3, 2]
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
                    // The second order is transitive.
                    if a != b && b != c && a != c && s.holds(1, &[a, b]) && s.holds(1, &[b, c]) && !s.holds(1, &[a, c]) {
                        return false;
                    }
                }
                // The second order is irreflexive and total.
                if a == b && s.holds(1, &[a, a]) {
                    return false;
                }
                if a != b && s.holds(1, &[a, b]) == s.holds(1, &[b, a]) {
                    return false;
                }
            }
        }
        true
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let old : Vec<usize> = (0..s.size()).filter(|&q| q != p).collect();
        let mut slots = Vec::new();
        for (i, &q) in old.iter().enumerate() {
            for &r in &old[..i] {
                let edge = vec![(0, vec![p, q, r]), (0, vec![p, r, q]), (0, vec![q, p, r]), (0, vec![q, r, p]), (0, vec![r, p, q]), (0, vec![r, q, p])];
                slots.push(vec![vec![], edge]);
            }
        }
        for &q in &old {
            slots.push(vec![vec![(1, vec![q, p])], vec![(1, vec![p, q])]]);
        }
        slots
    }

    /// This program does not use the criterion of Evans. So the value is
    /// not used, and `false` is the safe value. (The report cites a theorem
    /// that gives the Ramsey property of this class; the program does not
    /// depend on it.)
    fn is_ramsey(&self) -> bool {
        false
    }
}

fn by_name(name : &str) -> Option<Box<dyn Theory>> {
    Some(match name {
        "hypergraph" => Box::new(OrderedHypergraph),
        "hypergraph-two-orders" => Box::new(HypergraphTwoOrders),
        _ => return None,
    })
}

/// The structure of `theory` on n points with the given hyperedges. If the
/// theory has a second order, it is the order of the numbers `second[x]`
/// (the order of the points if `second` is `None`).
fn build(theory : &dyn Theory, n : usize, edges : &[[usize; 3]], second : Option<&[usize]>) -> Structure {
    let arities = theory.arities();
    let mut s = Structure::discrete(&arities, n);
    for e in edges {
        for (i, j, k) in [(0, 1, 2), (0, 2, 1), (1, 0, 2), (1, 2, 0), (2, 0, 1), (2, 1, 0)] {
            s.set(0, &[e[i], e[j], e[k]], true);
        }
    }
    if arities.len() == 2 {
        let rank = |x : usize| second.map_or(x, |r| r[x]);
        for x in 0..n {
            for y in 0..n {
                if rank(x) < rank(y) {
                    s.set(1, &[x, y], true);
                }
            }
        }
    }
    assert!(theory.admits(&s), "the structure is not in the age");
    s
}

/// A vector: the non-zero coefficients of the d-sets of a finite structure.
type Vector<F> = BTreeMap<PointSet, F>;

fn add_term<F : Field>(v : &mut Vector<F>, points : &[usize], c : i64) {
    let set = mask_of(points);
    assert_eq!(set.count_ones() as usize, points.len(), "the points of a tuple are distinct");
    let sum = v.get(&set).map_or(F::from_int(c), |x| x.add(&F::from_int(c)));
    if sum.is_zero() {
        v.remove(&set);
    } else {
        v.insert(set, sum);
    }
}

fn vector<F : Field>(terms : &[(&[usize], i64)]) -> Vector<F> {
    let mut v = Vector::new();
    for (points, c) in terms {
        add_term(&mut v, points, *c);
    }
    v
}

fn minus<F : Field>(a : &Vector<F>, b : &Vector<F>) -> Vector<F> {
    let mut out = a.clone();
    for (set, c) in b {
        let x = out.get(set).map_or(c.neg(), |y| y.sub(c));
        if x.is_zero() {
            out.remove(set);
        } else {
            out.insert(*set, x);
        }
    }
    out
}

fn plus<F : Field>(a : &Vector<F>, b : &Vector<F>) -> Vector<F> {
    let negative : Vector<F> = b.iter().map(|(s, c)| (*s, c.neg())).collect();
    minus(a, &negative)
}

/// Whether all sums of the coefficients over the d-sets with a given
/// (d - 1)-subset at given positions are zero: the vector is balanced.
fn is_balanced<F : Field>(v : &Vector<F>) -> bool {
    let mut sums : BTreeMap<(usize, PointSet), F> = BTreeMap::new();
    for (a, c) in v {
        for (j, p) in points_of(*a).into_iter().enumerate() {
            let key = (j, a & !(1u32 << p));
            let sum = sums.get(&key).map_or(c.clone(), |x| x.add(c));
            sums.insert(key, sum);
        }
    }
    sums.values().all(|x| x.is_zero())
}

/// Whether every d-set of the support of `v` induces the structure `q`.
fn in_orbit<F : Field>(x : &Structure, v : &Vector<F>, q : &Structure) -> bool {
    v.keys().all(|a| x.induced_mask(*a) == *q)
}

fn show<F : Field>(v : &Vector<F>, names : &[&str]) -> String {
    let mut out = String::new();
    for (a, c) in v {
        let tuple : Vec<&str> = points_of(*a).into_iter().map(|p| names[p]).collect();
        out.push_str(&format!(" {:+}*({})", SignedDisplay(c.clone()), tuple.join(",")));
    }
    out
}

/// Prints a coefficient with its sign.
struct SignedDisplay<F : Field>(F);

impl<F : Field> std::fmt::Display for SignedDisplay<F> {
    fn fmt(&self, f : &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = format!("{}", self.0);
        if f.sign_plus() && !text.starts_with('-') {
            write!(f, "+{text}")
        } else {
            write!(f, "{text}")
        }
    }
}

/// Whether the map that sends the point p to the point p + 1 and fixes the
/// other points is an isomorphism from the structure without p + 1 to the
/// structure without p.
fn exchangeable(s : &Structure, p : usize) -> bool {
    let n = s.size();
    let without = |q : usize| -> Vec<usize> { (0..n).filter(|&x| x != q).collect() };
    s.induced(&without(p)) == s.induced(&without(p + 1))
}

/// All cog types of the orbit `q`: the structures on 2d points in which the
/// even points induce `q` and the points 2i, 2i + 1 are exchangeable for
/// every i.
///
/// Correctness: the search adds b_1, ..., b_d in this order. A restriction of
/// an isomorphism is an isomorphism, so the pairs (a_i, b_i) that are present
/// are exchangeable at every stage. `extensions` gives all structures of the
/// age that extend a structure by one point.
fn cog_types(theory : &dyn Theory, q : &Structure) -> Vec<Structure> {
    let d = q.size();
    let mut current = vec![q.clone()];
    for j in 0..d {
        let mut next = Vec::new();
        for s in &current {
            for e in theory.extensions(s, 2 * j + 1) {
                if (0..=j).all(|k| exchangeable(&e, 2 * k)) {
                    next.push(e);
                }
            }
        }
        current = next;
    }
    for x in &current {
        let even : Vec<usize> = (0..d).map(|i| 2 * i).collect();
        assert!(x.induced(&even) == *q);
    }
    current
}

/// The cog of a cog type: the sum over all sets K of positions of (-1)^|K|
/// times the tuple with b_i for i in K and a_i otherwise.
fn cog_vector<F : Field>(d : usize) -> Vec<(PointSet, F)> {
    let mut coefficients = Vec::new();
    for k in 0u32..(1 << d) {
        let points : Vec<usize> = (0..d).map(|i| 2 * i + ((k >> i) & 1) as usize).collect();
        let sign = if k.count_ones() % 2 == 0 { F::one() } else { F::from_int(-1) };
        coefficients.push((mask_of(&points), sign));
    }
    coefficients
}

fn cog_generators<F : Field>(theory : &dyn Theory, q : &Structure) -> Vec<Generator<F>> {
    cog_types(theory, q).iter().map(|x| Generator::new(x, &cog_vector::<F>(q.size()))).collect()
}

/// The cog of the pair (a, b) of d-tuples of points of the structure `x`, if
/// the structure on these 2d points is a cog type (with a_i, b_i in any
/// order); `None` otherwise.
fn cog_of_pair<F : Field>(x : &Structure, a : &[usize], b : &[usize]) -> Option<Vector<F>> {
    let d = a.len();
    let mut points : Vec<usize> = a.iter().chain(b.iter()).copied().collect();
    points.sort();
    points.dedup();
    if points.len() != 2 * d {
        return None;
    }
    let sub = x.induced(&points);
    for i in 0..d {
        // a_i and b_i are neighbours among the 2d points, at the places 2i, 2i + 1.
        let (lo, hi) = (a[i].min(b[i]), a[i].max(b[i]));
        if points[2 * i] != lo || points[2 * i + 1] != hi || !exchangeable(&sub, 2 * i) {
            return None;
        }
    }
    let mut v = Vector::new();
    for k in 0u32..(1 << d) {
        let tuple : Vec<usize> = (0..d).map(|i| if (k >> i) & 1 == 1 { b[i] } else { a[i] }).collect();
        add_term(&mut v, &tuple, if k.count_ones() % 2 == 0 { 1 } else { -1 });
    }
    Some(v)
}

/// The coordinates of a vector on the points `s_points` of a window, in the
/// order of `subsets(s_points.len(), d)`.
fn coordinates<F : Field>(v : &Vector<F>, s_points : &[usize], d : usize) -> Vec<F> {
    let inside : Vec<PointSet> = subsets(s_points.len(), d).into_iter().map(|a| image_of(a, s_points)).collect();
    assert!(v.keys().all(|a| inside.contains(a)), "the vector is not supported in S");
    inside.iter().map(|a| v.get(a).cloned().unwrap_or(F::zero())).collect()
}

/// Whether `v` (on the points `s_points` of the window `u`) is a combination
/// of translates of the generators inside `u`.
fn certified<F : Field>(u : &Structure, s_points : &[usize], generators : &[Generator<F>], d : usize, v : &Vector<F>) -> bool {
    let trace = window_trace(u, s_points, generators, d);
    let width = subsets(s_points.len(), d).len();
    span(&trace, width).contains(&coordinates(v, s_points, d))
}

/// The number of translates of the generators inside the structure `u`. For
/// cog types this is the number of the 2d-sets of `u` that induce a cog type.
fn translates<F : Field>(u : &Structure, generators : &[Generator<F>]) -> usize {
    generators.iter().map(|g| embeddings(u, &g.support).len()).sum()
}

/// As `certified`, for the translates that satisfy `keep`. The argument of
/// `keep` is the embedding: the images of the points 0, ..., 2d - 1.
fn certified_where<F : Field>(u : &Structure, generators : &[Generator<F>], d : usize, v : &Vector<F>, keep : &dyn Fn(&[usize]) -> bool) -> bool {
    let columns = subsets(u.size(), d);
    let index : BTreeMap<PointSet, usize> = columns.iter().enumerate().map(|(i, a)| (*a, i)).collect();
    let mut echelon : Echelon<F> = Echelon::new(columns.len());
    for g in generators {
        for embedding in embeddings(u, &g.support) {
            if !keep(&embedding) {
                continue;
            }
            let mut row = vec![F::zero(); columns.len()];
            for (a, value) in &g.coefficients {
                row[index[&image_of(*a, &embedding)]] = value.clone();
            }
            echelon.insert(row);
        }
    }
    let mut target = vec![F::zero(); columns.len()];
    for (a, c) in v {
        target[index[a]] = c.clone();
    }
    echelon.contains(&target)
}

/// All windows that extend the window (u, s_points) by one point.
fn one_more_point(theory : &dyn Theory, u : &Structure, s_points : &[usize]) -> Vec<(Structure, Vec<usize>)> {
    let mut out = Vec::new();
    for pos in 0..=u.size() {
        let points : Vec<usize> = s_points.iter().map(|&p| if p >= pos { p + 1 } else { p }).collect();
        for e in theory.extensions(u, pos) {
            out.push((e, points.clone()));
        }
    }
    out
}

/// The vector `v` on the points `s_points` of a window: the point p of S is
/// the point s_points[p] of the window.
fn moved<F : Field>(v : &Vector<F>, s_points : &[usize]) -> Vector<F> {
    v.iter().map(|(a, c)| (image_of(*a, s_points), c.clone())).collect()
}

/// The result of `smallest_window`.
#[allow(dead_code)]
enum Smallest {
    /// The smallest number of more points, and a window.
    Found(usize, Structure, Vec<usize>),
    /// No window with at most this number of more points; the search was
    /// complete.
    NoneUpTo(usize),
    /// No window with at most this number of more points (complete search),
    /// and none among the given number of random windows with one point more.
    NoneInBudget(usize, usize),
}

/// The smallest number k such that `v` is a combination of translates of the
/// generators inside a window with k more points. The search is complete for
/// k = 0 and k = 1. For k = 2 it visits `budget` random windows (the seed is
/// fixed, so the result can be repeated). A window that is found is a
/// certificate; the number 2 is then the smallest number, because the search
/// for k = 0 and k = 1 is complete.
fn smallest_window<F : Field>(theory : &dyn Theory, s : &Structure, generators : &[Generator<F>], d : usize, v : &Vector<F>, budget : usize) -> Smallest {
    let all : Vec<usize> = (0..s.size()).collect();
    if certified(s, &all, generators, d, v) {
        return Smallest::Found(0, s.clone(), all);
    }
    let level = one_more_point(theory, s, &all);
    for (u, s_points) in &level {
        if certified(u, s_points, generators, d, &moved(v, s_points)) {
            return Smallest::Found(1, u.clone(), s_points.clone());
        }
    }
    if budget == 0 {
        return Smallest::NoneUpTo(1);
    }
    let mut rng = Rng::new(5);
    for _ in 0..budget {
        let (w, points) = random_more_points(theory, s, &all, 2, &mut rng);
        if w.size() == s.size() + 2 && certified(&w, &points, generators, d, &moved(v, &points)) {
            return Smallest::Found(2, w, points);
        }
    }
    Smallest::NoneInBudget(1, budget)
}

/// A random window that extends (u, s_points) by `extra` points.
fn random_more_points(theory : &dyn Theory, u : &Structure, s_points : &[usize], extra : usize, rng : &mut Rng) -> (Structure, Vec<usize>) {
    let mut current = u.clone();
    let mut points = s_points.to_vec();
    for _ in 0..extra {
        let pos = rng.below(current.size() + 1);
        if let Some(next) = theory.random_extension(&current, pos, rng) {
            for p in points.iter_mut() {
                if *p >= pos {
                    *p += 1;
                }
            }
            current = next;
        }
    }
    (current, points)
}

fn check(part : &str, size : usize) {
    let theory = HypergraphTwoOrders;
    println!("{}", theory.name());
    let start = Instant::now();
    match part {
        "age" => {
            let counts : Vec<usize> = (0..=4).map(|k| types(&theory, k).len()).collect();
            println!("  structures with 0, 1, ... points: {counts:?}");
            println!("  closed under substructures up to 4 points: {}", check_hereditary(&theory, 4));
        }
        "amalgamation" => {
            let result = check_one_point_amalgamation(&theory, size);
            println!("  one-point amalgamation over bases with at most {size} points: amalgamation {}, strong {} ({:.1} s)", result.amalgamation, result.strong, start.elapsed().as_secs_f64());
        }
        "primitive" => {
            let result = primitive_on_tuples(&theory, size);
            println!("  primitive on tuples of length {size}: {} ({} orbits, at most {} orbitals, {:.1} s)", result.exotic.is_none(), result.orbits, result.orbitals, start.elapsed().as_secs_f64());
        }
        _ => println!("  unknown part"),
    }
}

/// The example with d = 2. The points are p_0 < p_1 < z < z' < y. The
/// hyperedges are {p_1, z, z'}, {p_0, z, y} and {p_0, z', y}. The second
/// order, if there is one, is the first order. The window has one more point
/// z_1 between z and z', in no hyperedge.
fn e2<F : Field>(theory : &dyn Theory) {
    let d = 2;
    let names = ["p0", "p1", "z", "z'", "y"];
    let x = build(theory, 5, &[[1, 2, 3], [0, 2, 4], [0, 3, 4]], None);
    println!("{} | d = 2 | {}", theory.name(), F::field_name());
    println!("X: points p0 < p1 < z < z' < y; {x:?}");
    let q = x.induced(&[0, 2]);
    let v : Vector<F> = vector(&[(&[0, 2], 1), (&[1, 2], -1), (&[0, 4], -1), (&[1, 4], 1)]);
    let v1 : Vector<F> = vector(&[(&[0, 3], 1), (&[1, 3], -1), (&[0, 4], -1), (&[1, 4], 1)]);
    let u = minus(&v, &v1);
    println!("v  ={}", show(&v, &names));
    println!("v' ={}", show(&v1, &names));
    println!("u = v - v' ={}", show(&u, &names));
    println!("v balanced: {} | v' balanced: {} | u balanced: {} | all tuples in one orbit Q: {}", is_balanced(&v), is_balanced(&v1), is_balanced(&u), in_orbit(&x, &v, &q) && in_orbit(&x, &v1, &q) && in_orbit(&x, &u, &q));
    println!("(i) z' has the type of z over P = {{p0, p1}}: {}", x.induced(&[0, 1, 2]) == x.induced(&[0, 1, 3]));
    println!("p0 and p1 have the same type over {{z, z'}}: {}", x.induced(&[0, 2, 3]) == x.induced(&[1, 2, 3]));
    let generators : Vec<Generator<F>> = cog_generators(theory, &q);
    println!("cog types of Q: {}", generators.len());
    // The square alone.
    let s4 = x.induced(&[0, 1, 2, 3]);
    let all : Vec<usize> = (0..4).collect();
    // A vector with the support {a_1, b_1} x {a_2, b_2} is a cog, or the
    // negative of a cog, if and only if the structure on the four points is a
    // cog type.
    println!("v is a cog of the pair ((p0, z), (p1, y)): {} | v' is a cog of the pair ((p0, z'), (p1, y)): {}", cog_of_pair::<F>(&x, &[0, 2], &[1, 4]).is_some(), cog_of_pair::<F>(&x, &[0, 3], &[1, 4]).is_some());
    println!("u is a cog of the pair ((p0, z), (p1, z')): {}", cog_of_pair::<F>(&x, &[0, 2], &[1, 3]).is_some());
    println!("u is a combination of cogs inside {{p0, p1, z, z'}}: {}", certified(&s4, &all, &generators, d, &u));
    println!("u is a combination of cogs inside X: {}", certified(&x, &all, &generators, d, &u));
    println!("number of cogs inside X (sets of four points that induce a cog type): {}", translates(&x, &generators));
    // The window with the point z1 between z and z'.
    let w = build(theory, 6, &[[1, 2, 4], [0, 2, 5], [0, 4, 5]], None);
    let wnames = ["p0", "p1", "z", "z1", "z'", "y"];
    let uw = moved(&u, &[0, 1, 2, 4]);
    let c1 = cog_of_pair::<F>(&w, &[0, 2], &[1, 3]);
    let c2 = cog_of_pair::<F>(&w, &[0, 3], &[1, 4]);
    println!("window: points p0 < p1 < z < z1 < z' < y; {w:?}");
    println!("((p0, z), (p1, z1)) is a cog type: {} | ((p0, z1), (p1, z')) is a cog type: {}", c1.is_some(), c2.is_some());
    if let (Some(c1), Some(c2)) = (c1, c2) {
        println!("c1 ={}", show(&c1, &wnames));
        println!("c2 ={}", show(&c2, &wnames));
        println!("u = c1 + c2: {}", plus(&c1, &c2) == uw);
    }
    println!("u is a combination of cogs inside the window (linear algebra): {}", certified(&w, &[0, 1, 2, 4], &generators, d, &uw));
    // The point z1 at each of the three places above p1, in no hyperedge.
    for (place, text) in [(2, "p1 < z1 < z"), (3, "z < z1 < z'"), (4, "z' < z1")] {
        // The points p0, p1, z, z' of the window on five points.
        let at : Vec<usize> = (0..4).map(|p| if p >= place { p + 1 } else { p }).collect();
        let w = build(theory, 5, &[[at[1], at[2], at[3]]], None);
        let c1 = cog_of_pair::<F>(&w, &[at[0], at[2]], &[at[1], place]);
        let c2 = cog_of_pair::<F>(&w, &[at[0], place], &[at[1], at[3]]);
        let good = match (c1, c2) {
            (Some(c1), Some(c2)) => plus(&c1, &c2) == moved(&u, &at),
            _ => false,
        };
        println!("z1 in no hyperedge, {text}: u = cog((p0, z), (p1, z1)) + cog((p0, z1), (p1, z')): {good}");
    }
    match smallest_window(theory, &s4, &generators, d, &u, 0) {
        Smallest::Found(k, _, _) => println!("smallest number of more points for a combination of cogs (complete search): {k}"),
        _ => println!("no window with at most one more point"),
    }
    // The cogs with the atoms z, z' at the second position.
    special(theory, &s4, &generators, d, &u, 2, 1, &[(2, 2000), (3, 1000)]);
}

/// Tests whether `u` is a combination of the cogs whose atoms at the last
/// position are the points `z` and `z + 1` of S: in all windows with at most
/// `exhaustive` more points, and in random windows; `random` lists pairs
/// (number of more points, number of windows).
fn special<F : Field>(theory : &dyn Theory, s : &Structure, generators : &[Generator<F>], d : usize, u : &Vector<F>, z : usize, exhaustive : usize, random : &[(usize, usize)]) {
    let all : Vec<usize> = (0..s.size()).collect();
    let test = |w : &Structure, s_points : &[usize]| -> bool {
        let (z0, z1) = (s_points[z], s_points[z + 1]);
        let keep = |e : &[usize]| (e[2 * d - 2] == z0 && e[2 * d - 1] == z1) || (e[2 * d - 2] == z1 && e[2 * d - 1] == z0);
        certified_where(w, generators, d, &moved(u, s_points), &keep)
    };
    let mut level : Vec<(Structure, Vec<usize>)> = vec![(s.clone(), all.clone())];
    for k in 0..=exhaustive {
        let count = level.par_iter().filter(|(w, s_points)| test(w, s_points)).count();
        println!("all {} windows with {k} more points: u is a combination of cogs with the atoms z, z' at the last position in {count} of them", level.len());
        if k == exhaustive {
            break;
        }
        let mut seen : HashSet<(Structure, Vec<usize>)> = HashSet::new();
        let mut next = Vec::new();
        for (w, s_points) in &level {
            for window in one_more_point(theory, w, s_points) {
                if seen.insert(window.clone()) {
                    next.push(window);
                }
            }
        }
        level = next;
    }
    let mut rng = Rng::new(11);
    for &(extra, count) in random {
        let windows : Vec<(Structure, Vec<usize>)> = (0..count).map(|_| random_more_points(theory, s, &all, extra, &mut rng)).collect();
        let good = windows.par_iter().filter(|(w, s_points)| test(w, s_points)).count();
        println!("{} random windows with {extra} more points: u is a combination of cogs with the atoms z, z' at the last position in {good} of them", windows.len());
    }
}

/// The example with d = 3. The points are p_0 < p_1 < q_0 < q_1 < z < z' < y.
/// The hyperedges are {p_1, z, z'}, {p_0, z, y} and {p_0, z', y}. The window
/// has one more point z_1 between z and z', in no hyperedge.
fn e3<F : Field>(theory : &dyn Theory) {
    let d = 3;
    let names = ["p0", "p1", "q0", "q1", "z", "z'", "y"];
    let x = build(theory, 7, &[[1, 4, 5], [0, 4, 6], [0, 5, 6]], None);
    println!("{} | d = 3 | {}", theory.name(), F::field_name());
    println!("X: points p0 < p1 < q0 < q1 < z < z' < y; {x:?}");
    let q = x.induced(&[0, 2, 4]);
    let slice : [(usize, usize, i64); 4] = [(0, 2, 1), (1, 2, -1), (0, 3, -1), (1, 3, 1)];
    let insert = |last : usize| -> Vector<F> {
        let mut v = Vector::new();
        for (a, b, c) in slice {
            add_term(&mut v, &[a, b, last], c);
        }
        v
    };
    let (at_z, at_z1, at_y) = (insert(4), insert(5), insert(6));
    let v = minus(&at_z, &at_y);
    let v1 = minus(&at_z1, &at_y);
    let u = minus(&v, &v1);
    println!("slice w = (p0,q0) - (p1,q0) - (p0,q1) + (p1,q1)");
    println!("v  ={}", show(&v, &names));
    println!("v' ={}", show(&v1, &names));
    println!("u = v - v' ={}", show(&u, &names));
    println!("v balanced: {} | v' balanced: {} | u balanced: {} | all tuples in one orbit Q: {}", is_balanced(&v), is_balanced(&v1), is_balanced(&u), in_orbit(&x, &v, &q) && in_orbit(&x, &v1, &q));
    println!("(i) z' has the type of z over P = {{p0, p1, q0, q1}}: {}", x.induced(&[0, 1, 2, 3, 4]) == x.induced(&[0, 1, 2, 3, 5]));
    println!("the slice is the cog of the pair ((p0, q0), (p1, q1)) over the parameter z: {}", x.induced(&[0, 2, 3, 4]) == x.induced(&[1, 2, 3, 4]) && x.induced(&[0, 1, 2, 4]) == x.induced(&[0, 1, 3, 4]));
    println!("p0 and p1 have the same type over {{q0, q1, z, z'}}: {}", x.induced(&[0, 2, 3, 4, 5]) == x.induced(&[1, 2, 3, 4, 5]));
    let start = Instant::now();
    let generators : Vec<Generator<F>> = cog_generators(theory, &q);
    println!("cog types of Q: {} ({:.1} s)", generators.len(), start.elapsed().as_secs_f64());
    let s6 = x.induced(&[0, 1, 2, 3, 4, 5]);
    let all : Vec<usize> = (0..6).collect();
    println!("u is a cog of the pair ((p0, q0, z), (p1, q1, z')): {}", cog_of_pair::<F>(&x, &[0, 2, 4], &[1, 3, 5]).is_some());
    println!("u is a combination of cogs inside {{p0, p1, q0, q1, z, z'}}: {}", certified(&s6, &all, &generators, d, &u));
    println!("u is a combination of cogs inside X: {}", certified(&x, &all, &generators, d, &u));
    println!("number of cogs inside X (sets of six points that induce a cog type): {}", translates(&x, &generators));
    // The window with the point z1 between z and z'.
    let w = build(theory, 8, &[[1, 4, 6], [0, 4, 7], [0, 6, 7]], None);
    let wnames = ["p0", "p1", "q0", "q1", "z", "z1", "z'", "y"];
    let s_points = [0, 1, 2, 3, 4, 6];
    let uw = moved(&u, &s_points);
    let c1 = cog_of_pair::<F>(&w, &[0, 2, 4], &[1, 3, 5]);
    let c2 = cog_of_pair::<F>(&w, &[0, 2, 5], &[1, 3, 6]);
    println!("window: points p0 < p1 < q0 < q1 < z < z1 < z' < y; {w:?}");
    println!("((p0, q0, z), (p1, q1, z1)) is a cog type: {} | ((p0, q0, z1), (p1, q1, z')) is a cog type: {}", c1.is_some(), c2.is_some());
    if let (Some(c1), Some(c2)) = (c1, c2) {
        println!("c1 ={}", show(&c1, &wnames));
        println!("c2 ={}", show(&c2, &wnames));
        println!("u = c1 + c2: {}", plus(&c1, &c2) == uw);
    }
    let w7 = w.induced(&[0, 1, 2, 3, 4, 5, 6]);
    println!("u is a combination of cogs inside the window without y (linear algebra): {}", certified(&w7, &s_points, &generators, d, &uw));
    // The point z1 at each of the three places above q1, in no hyperedge.
    for (place, text) in [(4, "q1 < z1 < z"), (5, "z < z1 < z'"), (6, "z' < z1")] {
        // The points p0, p1, q0, q1, z, z' of the window on seven points.
        let at : Vec<usize> = (0..6).map(|p| if p >= place { p + 1 } else { p }).collect();
        let w = build(theory, 7, &[[at[1], at[4], at[5]]], None);
        let c1 = cog_of_pair::<F>(&w, &[at[0], at[2], at[4]], &[at[1], at[3], place]);
        let c2 = cog_of_pair::<F>(&w, &[at[0], at[2], place], &[at[1], at[3], at[5]]);
        let good = match (c1, c2) {
            (Some(c1), Some(c2)) => plus(&c1, &c2) == moved(&u, &at),
            _ => false,
        };
        println!("z1 in no hyperedge, {text}: u = cog((p0, q0, z), (p1, q1, z1)) + cog((p0, q0, z1), (p1, q1, z')): {good}");
    }
    // Only the window with no more point is searched completely. A complete
    // search over the 7 * 2^15 windows of the ordered hypergraph with one
    // more point does not end within 300 seconds with two threads.
    special(theory, &s6, &generators, d, &u, 4, 0, &[(1, 1500), (2, 500)]);
}

/// All squares u = (p0, z) - (p1, z) - (p0, z') + (p1, z') on four points
/// p0 < p1 < z < z' whose four pairs lie in one orbit.
fn scan<F : Field>(theory : &dyn Theory, budget : usize) {
    let d = 2;
    println!("{} | d = 2 | {} | all structures on p0 < p1 < z < z'", theory.name(), F::field_name());
    let u : Vector<F> = vector(&[(&[0, 2], 1), (&[1, 2], -1), (&[0, 3], -1), (&[1, 3], 1)]);
    let structures = types(theory, 4);
    // (z' has the type of z over p0, p1; p0 has the type of p1 over z, z';
    // smallest number of more points, or 9 if none was found) -> count.
    let rows : Vec<Option<(bool, bool, usize, bool)>> = structures
        .par_iter()
        .map(|x| {
            let q = x.induced(&[0, 2]);
            if !in_orbit(x, &u, &q) {
                return None;
            }
            let generators : Vec<Generator<F>> = cog_generators(theory, &q);
            let condition = exchangeable(x, 2);
            let uniform = exchangeable(x, 0);
            let k = match smallest_window(theory, x, &generators, d, &u, budget) {
                Smallest::Found(k, _, _) => k,
                Smallest::NoneUpTo(k) => 10 + k,
                Smallest::NoneInBudget(_, _) => 20,
            };
            // With one more point: is u a combination of cogs with the atoms z, z'
            // at the second position?
            let mut by_special = false;
            let all : Vec<usize> = (0..4).collect();
            let mut windows = vec![(x.clone(), all.clone())];
            windows.extend(one_more_point(theory, x, &all));
            for (w, s_points) in &windows {
                let (z0, z1) = (s_points[2], s_points[3]);
                let keep = |e : &[usize]| (e[2] == z0 && e[3] == z1) || (e[2] == z1 && e[3] == z0);
                if certified_where(w, &generators, d, &moved(&u, s_points), &keep) {
                    by_special = true;
                }
            }
            Some((condition, uniform, k, by_special))
        })
        .collect();
    let mut table : BTreeMap<(bool, bool, usize, bool), usize> = BTreeMap::new();
    let mut skipped = 0;
    for row in rows {
        match row {
            Some(key) => *table.entry(key).or_insert(0) += 1,
            None => skipped += 1,
        }
    }
    println!("structures: {} | the four pairs are not in one orbit: {skipped}", structures.len());
    println!("| z' has the type of z over {{p0, p1}} | p0 has the type of p1 over {{z, z'}} | smallest number of more points for a combination of cogs | with at most one more point, cogs with the atoms z, z' at the second position suffice | structures |");
    println!("|---|---|---|---|---|");
    for ((condition, uniform, k, by_special), count) in table {
        let text = match k {
            0..=2 => k.to_string(),
            11 => "more than 1 (windows with 2 more points not searched)".to_string(),
            _ => format!("more than 1; none among {budget} random windows with 2 more points"),
        };
        println!("| {condition} | {uniform} | {text} | {by_special} | {count} |");
    }
}

/// Certificates for the main step.
fn mainstep<F : Field>(theory : &dyn Theory, d : usize, n : usize, max_s : usize, max_extra : usize) {
    let mut rng = Rng::new(7);
    let all_s = types(theory, n);
    let tests = sample(&all_s, max_s, &mut rng);
    println!("{} | d = {} | {} | S: {} of the {} structures with {} points | windows with at most {} more points", theory.name(), d, F::field_name(), tests.len(), all_s.len(), n, max_extra);
    println!("| orbit Q | cog types | instances | balanced space not zero | largest dimension | certificate | undecided | seconds |");
    println!("|---|---|---|---|---|---|---|---|");
    for q in types(theory, d) {
        let start = Instant::now();
        let generators : Vec<Generator<F>> = cog_generators(theory, &q);
        if generators.is_empty() {
            println!("| {q:?} | 0 | no cog type |");
            continue;
        }
        let data = local_data(&generators[..1], d, true);
        let results : Vec<(usize, usize, String)> = tests
            .par_iter()
            .map(|s| {
                let local = local_side(&data, s).len();
                let width = subsets(s.size(), d).len();
                let mut found : Echelon<F> = Echelon::new(width);
                let all : Vec<usize> = (0..s.size()).collect();
                let mut level : Vec<(Structure, Vec<usize>)> = vec![(s.clone(), all)];
                for k in 0..=max_extra {
                    for (u, s_points) in &level {
                        for v in window_trace(u, s_points, &generators, d) {
                            found.insert(v);
                        }
                        if found.rank() == local {
                            break;
                        }
                    }
                    if found.rank() == local || k == max_extra {
                        break;
                    }
                    let mut seen : HashSet<(Structure, Vec<usize>)> = HashSet::new();
                    let mut next = Vec::new();
                    for (u, s_points) in &level {
                        for window in one_more_point(theory, u, s_points) {
                            if seen.insert(window.clone()) {
                                next.push(window);
                            }
                        }
                    }
                    level = next;
                }
                assert!(found.rank() <= local, "a combination of cogs is not balanced");
                (local, found.rank(), format!("{s:?}"))
            })
            .collect();
        let nonzero = results.iter().filter(|r| r.0 > 0).count();
        let largest = results.iter().map(|r| r.0).max().unwrap_or(0);
        let good = results.iter().filter(|r| r.0 == r.1).count();
        println!("| {:?} | {} | {} | {} | {} | {} | {} | {:.1} |", q, generators.len(), results.len(), nonzero, largest, good, results.len() - good, start.elapsed().as_secs_f64());
        if let Some(bad) = results.iter().find(|r| r.0 != r.1) {
            println!("  first undecided instance: S = {}; balanced {} certified {}", bad.2, bad.0, bad.1);
        }
    }
}

fn main() {
    let arguments : Vec<String> = std::env::args().skip(1).collect();
    let usage = "usage: gap2_slice check PART [SIZE] | e2 THEORY FIELD | e3 THEORY FIELD | scan THEORY FIELD [BUDGET] | mainstep THEORY D FIELD N [MAX_S] [EXTRA]";
    let number = |i : usize, default : usize| -> usize { arguments.get(i).and_then(|x| x.parse().ok()).unwrap_or(default) };
    match arguments.first().map(|x| x.as_str()) {
        Some("check") if arguments.len() >= 2 => check(&arguments[1], number(2, 2)),
        Some(command @ ("e2" | "e3" | "scan")) if arguments.len() >= 3 => {
            let Some(theory) = by_name(&arguments[1]) else {
                println!("{usage}");
                return;
            };
            let theory = theory.as_ref();
            match (command, arguments[2].as_str()) {
                ("e2", "2") => e2::<F2>(theory),
                ("e2", "3") => e2::<F3>(theory),
                ("e2", "q") => e2::<Q>(theory),
                ("e3", "2") => e3::<F2>(theory),
                ("e3", "3") => e3::<F3>(theory),
                ("e3", "q") => e3::<Q>(theory),
                ("scan", "2") => scan::<F2>(theory, number(3, 0)),
                ("scan", "3") => scan::<F3>(theory, number(3, 0)),
                ("scan", "q") => scan::<Q>(theory, number(3, 0)),
                _ => println!("{usage}"),
            }
        }
        Some("mainstep") if arguments.len() >= 5 => {
            let Some(theory) = by_name(&arguments[1]) else {
                println!("{usage}");
                return;
            };
            let theory = theory.as_ref();
            let (d, n, max_s, extra) = (number(2, 2), number(4, 4), number(5, 100_000), number(6, 1));
            match arguments[3].as_str() {
                "2" => mainstep::<F2>(theory, d, n, max_s, extra),
                "3" => mainstep::<F3>(theory, d, n, max_s, extra),
                "q" => mainstep::<Q>(theory, d, n, max_s, extra),
                _ => println!("{usage}"),
            }
        }
        _ => println!("{usage}"),
    }
}
