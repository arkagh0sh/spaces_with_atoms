//! Exact check of the examples and counts of Chapter 4 ("Scope and
//! applications") of `ramsey-least-supports.tex` (file `ramsey-parts/ch4.tex`).
//!
//! The program uses integers only. Linear algebra is done over the prime
//! fields F_p for p = 2, 3, 5, 7 and 1000003.
//!
//! The program checks:
//!  * lem:orbit-count-ord: the formula for N_d(S) in Ord, for 0 <= n <= 5 and
//!    0 <= d <= 4, against a count of the types of increasing d-tuples over S
//!    on a finite grid; the values 7, 25 (n = 3) and 41, 129 (n = 4) of
//!    rmk:orbit-count-ord and eg:local-test-pairs; N_1 = 2n + 1; and the
//!    leading coefficient 2^d / d! (by finite differences);
//!  * lem:orbit-count-graph: the number (n + 1) 2^n of one-point extensions
//!    of an ordered graph on n points, for n <= 4, by a search over all
//!    patterns of the two relations on the pairs that contain the new point;
//!    and the bound of rmk:orbit-count-bound for Ord and for ordered graphs;
//!  * eg:omega, eg:evans, eg:local-test: the vector Omega_S(u), the 25 orbits
//!    of pairs, the span of the vectors Omega_S(p), and the two tests;
//!  * eg:local-test-pairs: the local coefficients of t_0 and u, the 41
//!    orbits of pairs and the 129 orbits of triples over S = {1, 2, 3, 4},
//!    and the test of Evans for u (the vector Omega_S(u) lies in the span of
//!    the 129 vectors Omega_S(p));
//!  * eg:ramsey-needed: the local coefficients of t(a', b', c');
//!  * rmk:every-length: the vector v_k is balanced and has 4k atoms, k <= 6;
//!  * eg:reducts: the local coefficients of gamma(x) for all 24 orders of
//!    the points of a square. As a finite test of the result of the example,
//!    the program takes the Paley graphs of order 29, 37 and 41 and compares
//!    the span of the vectors gamma(x) of their squares with the space of
//!    the vectors that have the three properties of the example. This finite
//!    test is not used in the text.
//!
//! Usage: cargo run --release --example doc16_ch4_examples

use std::collections::{BTreeMap, BTreeSet};

const PRIMES: [u64; 5] = [2, 3, 5, 7, 1_000_003];

// ---------------------------------------------------------------------
// Linear algebra over F_p
// ---------------------------------------------------------------------

fn modp(x: i64, p: u64) -> u64 {
    let p = p as i64;
    (((x % p) + p) % p) as u64
}

fn pow_mod(mut b: u64, mut e: u64, p: u64) -> u64 {
    let mut r = 1u64;
    b %= p;
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % p;
        }
        b = b * b % p;
        e >>= 1;
    }
    r
}

fn inv_mod(a: u64, p: u64) -> u64 {
    pow_mod(a, p - 2, p)
}

/// An echelon basis over F_p: the map from the pivot column to a row whose
/// first non-zero entry is 1 at this column.
struct Echelon {
    p: u64,
    rows: BTreeMap<usize, Vec<u64>>,
}

impl Echelon {
    fn new(p: u64) -> Self {
        Echelon { p, rows: BTreeMap::new() }
    }
    fn rank(&self) -> usize {
        self.rows.len()
    }
    /// Reduces `v` by the basis. Returns the reduced vector.
    fn reduce(&self, mut v: Vec<u64>) -> Vec<u64> {
        let p = self.p;
        for (&c, row) in &self.rows {
            let f = v[c];
            if f != 0 {
                for j in c..v.len() {
                    v[j] = (v[j] + (p - f) * row[j]) % p;
                }
            }
        }
        v
    }
    /// Adds `v` to the basis. Returns true if the rank grows.
    fn insert(&mut self, v: Vec<u64>) -> bool {
        let p = self.p;
        let mut v = self.reduce(v);
        match v.iter().position(|&x| x != 0) {
            None => false,
            Some(c) => {
                let inv = inv_mod(v[c], p);
                for x in v.iter_mut() {
                    *x = *x * inv % p;
                }
                self.rows.insert(c, v);
                true
            }
        }
    }
    fn contains(&self, v: Vec<u64>) -> bool {
        self.reduce(v).iter().all(|&x| x == 0)
    }
}

fn to_mod(v: &[i64], p: u64) -> Vec<u64> {
    v.iter().map(|&x| modp(x, p)).collect()
}

// ---------------------------------------------------------------------
// Counting helpers
// ---------------------------------------------------------------------

fn binom(n: u64, k: u64) -> u64 {
    if k > n {
        return 0;
    }
    let mut r = 1u64;
    for i in 0..k {
        r = r * (n - i) / (i + 1);
    }
    r
}

/// The formula of lem:orbit-count-ord.
fn n_ord(n: u64, d: u64) -> u64 {
    (0..=d).map(|j| binom(n, j) * binom(n + d - j, d - j)).sum()
}

/// All increasing k-tuples of elements of `xs` (which is increasing).
fn combinations(xs: &[i64], k: usize) -> Vec<Vec<i64>> {
    fn rec(xs: &[i64], k: usize, start: usize, cur: &mut Vec<i64>, out: &mut Vec<Vec<i64>>) {
        if cur.len() == k {
            out.push(cur.clone());
            return;
        }
        for i in start..xs.len() {
            cur.push(xs[i]);
            rec(xs, k, i + 1, cur, out);
            cur.pop();
        }
    }
    let mut out = Vec::new();
    rec(xs, k, 0, &mut Vec::new(), &mut out);
    out
}

/// The type of an increasing tuple over the set `s` in Ord: for each entry,
/// the number of elements of `s` below it, and whether it lies in `s`. Two
/// increasing tuples lie in one orbit of Aut(Ord/s) if and only if the map
/// that fixes `s` and sends one tuple to the other preserves the order, i.e.,
/// if and only if they have the same type.
fn ord_type(t: &[i64], s: &[i64]) -> Vec<(usize, bool)> {
    t.iter()
        .map(|&x| (s.iter().filter(|&&y| y < x).count(), s.contains(&x)))
        .collect()
}

/// A grid of integers and a set S = {m, 2m, ..., n m} with m = d + 1, such
/// that every cell of S that is not a point of S contains at least d grid
/// points. The grid stands for a set of rational numbers.
fn grid(n: usize, d: usize) -> (Vec<i64>, Vec<i64>) {
    let m = (d + 1) as i64;
    let s: Vec<i64> = (1..=n as i64).map(|i| i * m).collect();
    let g: Vec<i64> = (0..=(n as i64 + 1) * m).collect();
    (g, s)
}

// ---------------------------------------------------------------------
// lem:orbit-count-ord, rmk:orbit-count-ord
// ---------------------------------------------------------------------

fn check_orbit_count_ord() {
    for n in 0..=5usize {
        for d in 0..=4usize {
            let (g, s) = grid(n, d);
            let types: BTreeSet<Vec<(usize, bool)>> =
                combinations(&g, d).iter().map(|t| ord_type(t, &s)).collect();
            assert_eq!(
                types.len() as u64,
                n_ord(n as u64, d as u64),
                "lem:orbit-count-ord fails for n = {n}, d = {d}"
            );
        }
    }
    assert_eq!(n_ord(3, 1), 7);
    assert_eq!(n_ord(3, 2), 25);
    assert_eq!(n_ord(4, 2), 41);
    assert_eq!(n_ord(4, 3), 129);
    for n in 0..=20u64 {
        assert_eq!(n_ord(n, 1), 2 * n + 1);
    }
    // The d-th finite difference of a polynomial of degree d is d! times
    // its leading coefficient. So it must be 2^d.
    for d in 0..=6u64 {
        for n0 in 0..=5u64 {
            let mut vals: Vec<i64> = (0..=d + 1).map(|i| n_ord(n0 + i, d) as i64).collect();
            for _ in 0..d {
                vals = vals.windows(2).map(|w| w[1] - w[0]).collect();
            }
            assert!(vals.iter().all(|&x| x == 1i64 << d), "leading coefficient, d = {d}");
        }
    }
    println!("lem:orbit-count-ord and rmk:orbit-count-ord: ok");
}

// ---------------------------------------------------------------------
// lem:orbit-count-graph, rmk:orbit-count-bound
// ---------------------------------------------------------------------

/// Counts the structures on S + {*} of the type (E, <) that extend a fixed
/// ordered graph on S = {0, ..., n-1} (with the usual order) and are ordered
/// graphs. A pattern says, for each relation, which of the 2n + 1 pairs that
/// contain * are in the relation. By homogeneity, these structures
/// correspond to the orbits of Aut(A/S) on the points outside S.
fn count_one_point_extensions(n: usize) -> u64 {
    // pairs with *: (*, s) for s < n, (s, *) for s < n, (*, *).
    let m = 2 * n + 1;
    let mut count = 0u64;
    for e_pat in 0u32..(1 << m) {
        let e_out = |s: usize| e_pat >> s & 1 == 1; // (*, s) in E
        let e_in = |s: usize| e_pat >> (n + s) & 1 == 1; // (s, *) in E
        let e_loop = e_pat >> (2 * n) & 1 == 1;
        // E is a graph: irreflexive and symmetric.
        if e_loop || (0..n).any(|s| e_out(s) != e_in(s)) {
            continue;
        }
        for o_pat in 0u32..(1 << m) {
            let above = |s: usize| o_pat >> s & 1 == 1; // * < s
            let below = |s: usize| o_pat >> (n + s) & 1 == 1; // s < *
            let o_loop = o_pat >> (2 * n) & 1 == 1;
            if o_loop {
                continue;
            }
            // exactly one of * < s and s < *.
            if (0..n).any(|s| above(s) == below(s)) {
                continue;
            }
            // transitivity with the order 0 < 1 < ... < n-1 on S:
            // s < * and s' < s imply s' < *; * < s and s < s' imply * < s'.
            let mut ok = true;
            for s in 0..n {
                for s2 in 0..n {
                    if s2 < s && below(s) && !below(s2) {
                        ok = false;
                    }
                    if s < s2 && above(s) && !above(s2) {
                        ok = false;
                    }
                }
            }
            if ok {
                count += 1;
            }
        }
    }
    count
}

fn check_orbit_count_graph() {
    for n in 0..=4usize {
        let c = count_one_point_extensions(n);
        assert_eq!(c, (n as u64 + 1) << n, "lem:orbit-count-graph, n = {n}");
        // rmk:orbit-count-bound with r = 2, k_1 = k_2 = 2.
        let exponent = 2 * ((n as u64 + 1).pow(2) - (n as u64).pow(2));
        assert!(n as u64 + c <= n as u64 + (1u64 << exponent));
    }
    // rmk:orbit-count-bound for Ord: r = 1, k_1 = 2.
    for n in 0..=20u64 {
        let exponent = (n + 1).pow(2) - n.pow(2);
        assert!(2 * n + 1 <= n + (1u64 << exponent));
    }
    println!("lem:orbit-count-graph and rmk:orbit-count-bound: ok");
}

// ---------------------------------------------------------------------
// Vectors of Lin binom(Ord, d) and the map Omega_S
// ---------------------------------------------------------------------

type Tuple = Vec<i64>;
type V = BTreeMap<Tuple, i64>;

fn vec_of(terms: &[(i64, &[i64])]) -> V {
    let mut v = V::new();
    for (c, t) in terms {
        let e = v.entry(t.to_vec()).or_insert(0);
        *e += *c;
    }
    v.retain(|_, c| *c != 0);
    v
}

fn atoms(v: &V) -> BTreeSet<i64> {
    v.keys().flat_map(|t| t.iter().copied()).collect()
}

/// The list of the types of increasing d-tuples over `s` that occur on the
/// grid `g`, each with one tuple.
fn type_list(g: &[i64], s: &[i64], d: usize) -> Vec<(Vec<(usize, bool)>, Tuple)> {
    let mut m: BTreeMap<Vec<(usize, bool)>, Tuple> = BTreeMap::new();
    for t in combinations(g, d) {
        m.entry(ord_type(&t, s)).or_insert(t);
    }
    m.into_iter().collect()
}

/// Omega_S(v) for Ord: the sums of the coefficients over the orbits of
/// Aut(Ord/S), in the order of `types`.
fn omega(v: &V, s: &[i64], types: &[(Vec<(usize, bool)>, Tuple)]) -> Vec<i64> {
    let mut out = vec![0i64; types.len()];
    for (t, c) in v {
        let ty = ord_type(t, s);
        let i = types.iter().position(|(x, _)| *x == ty).expect("type not on the grid");
        out[i] += c;
    }
    out
}

// ---------------------------------------------------------------------
// eg:omega, eg:evans, eg:local-test
// ---------------------------------------------------------------------

fn check_evans_points() {
    // S = {a, b, c}. On the grid of `grid(3, 2)`: a = 3, b = 6, c = 9.
    let (g, s) = grid(3, 2);
    let cells = type_list(&g, &s, 1);
    assert_eq!(cells.len(), 7, "eg:orbit-count");
    let (a, b, c) = (s[0], s[1], s[2]);
    let u = vec_of(&[(3, &[a]), (-1, &[b]), (-2, &[c])]);
    let om_u = omega(&u, &s, &cells);
    assert_eq!(om_u, vec![0, 3, 0, -1, 0, -2, 0], "eg:omega");
    // The orbits of Aut(Ord/S) on the vectors pi(t_0) = (x') - (y'), x' < y'.
    let pairs = type_list(&g, &s, 2);
    assert_eq!(pairs.len(), 25, "eg:evans: N_2(S) = 25");
    let mut all_pairs_occur = BTreeSet::new();
    let om_p: Vec<Vec<i64>> = pairs
        .iter()
        .map(|(_, t)| {
            let p = vec_of(&[(1, &[t[0]]), (-1, &[t[1]])]);
            let o = omega(&p, &s, &cells);
            let i = cells.iter().position(|(x, _)| *x == ord_type(&[t[0]], &s)).unwrap();
            let j = cells.iter().position(|(x, _)| *x == ord_type(&[t[1]], &s)).unwrap();
            assert!(i <= j);
            if i < j {
                all_pairs_occur.insert((i, j));
                let mut expect = vec![0i64; 7];
                expect[i] = 1;
                expect[j] = -1;
                assert_eq!(o, expect);
            } else {
                assert!(o.iter().all(|&x| x == 0));
            }
            o
        })
        .collect();
    assert_eq!(all_pairs_occur.len(), 21, "all pairs i < i' occur");
    for p in PRIMES {
        let mut ech = Echelon::new(p);
        for o in &om_p {
            ech.insert(to_mod(o, p));
        }
        assert_eq!(ech.rank(), 6, "the span is the space of the vectors with sum 0");
        assert!(ech.contains(to_mod(&om_u, p)), "eg:evans: u is in W");
        // a vector whose coefficients do not sum to 0 is not in the span
        assert!(!ech.contains(to_mod(&[0, 1, 0, 0, 0, 0, 0], p)));
    }
    // eg:local-test: E_{Q_1} = F and E_{Q_0} = {0}; the sum of u is 0.
    let t0 = vec_of(&[(1, &[g[1]]), (-1, &[g[2]])]);
    assert_eq!(t0.values().sum::<i64>(), 0);
    assert_eq!(u.values().sum::<i64>(), 0);
    println!("eg:omega, eg:evans, eg:local-test: ok");
}

// ---------------------------------------------------------------------
// Local coefficients for d = 2 in Ord
// ---------------------------------------------------------------------

/// (r_x(v), s_x(v)) = (sum of v(x, y) over y > x, sum of v(y, x) over y < x).
fn local_at_point(v: &V, x: i64) -> (i64, i64) {
    let mut r = 0;
    let mut s = 0;
    for (t, c) in v {
        if t[0] == x {
            r += c;
        }
        if t[1] == x {
            s += c;
        }
    }
    (r, s)
}

fn check_pairs_example() {
    // eg:local-test-pairs with S = {1, 2, 3, 4}. For the grid we multiply
    // all numbers by 4: the point i of the text is the grid point 4 i.
    let (g, s) = grid(4, 3);
    let k = 4i64;
    let t0 = vec_of(&[(1, &[1 * k, 3 * k]), (-1, &[1 * k, 5 * k])]);
    let u = vec_of(&[
        (1, &[1 * k, 3 * k]),
        (-1, &[1 * k, 4 * k]),
        (-1, &[2 * k, 3 * k]),
        (1, &[2 * k, 4 * k]),
    ]);
    assert_eq!(atoms(&u).into_iter().collect::<Vec<_>>(), s);
    // local coefficients of t_0 at its atoms 1, 3, 5
    assert_eq!(local_at_point(&t0, 1 * k), (0, 0));
    assert_eq!(local_at_point(&t0, 3 * k), (0, 1));
    assert_eq!(local_at_point(&t0, 5 * k), (0, -1));
    assert_eq!(t0.values().sum::<i64>(), 0);
    // local coefficients of u at 1, 2, 3, 4: all (0, 0), a vector of
    // E_{Q_1} = {(0, lambda)}; the sum of the coefficients is 0.
    for i in 1..=4 {
        assert_eq!(local_at_point(&u, i * k), (0, 0));
    }
    assert_eq!(u.values().sum::<i64>(), 0);

    // The test of Evans.
    let pair_types = type_list(&g, &s, 2);
    assert_eq!(pair_types.len(), 41, "N_2(S) = 41");
    let triple_types = type_list(&g, &s, 3);
    assert_eq!(triple_types.len(), 129, "N_3(S) = 129");
    let om_u = omega(&u, &s, &pair_types);
    assert_eq!(om_u.len(), 41);
    // One vector p = (x1, x2) - (x1, x3) for each orbit of triples. Different
    // triples give different vectors, so these are 129 vectors.
    let ps: Vec<V> = triple_types
        .iter()
        .map(|(_, t)| vec_of(&[(1, &[t[0], t[1]]), (-1, &[t[0], t[2]])]))
        .collect();
    let distinct: BTreeSet<&V> = ps.iter().collect();
    assert_eq!(distinct.len(), 129);
    for p in PRIMES {
        let mut ech = Echelon::new(p);
        for v in &ps {
            ech.insert(to_mod(&omega(v, &s, &pair_types), p));
        }
        assert!(ech.contains(to_mod(&om_u, p)), "eg:local-test-pairs: test of Evans, p = {p}");
        // A vector outside W: (1, 3) - (2, 3) (its local coefficient at the
        // point 1 is (1, 0), which is not in E_{Q_1}).
        let bad = vec_of(&[(1, &[1 * k, 3 * k]), (-1, &[2 * k, 3 * k])]);
        assert_eq!(local_at_point(&bad, 1 * k), (1, 0));
        assert!(!ech.contains(to_mod(&omega(&bad, &s, &pair_types), p)));
    }
    println!("eg:local-test-pairs: ok (41 orbits of pairs, 129 orbits of triples)");
}

// ---------------------------------------------------------------------
// eg:ramsey-needed, rmk:every-length
// ---------------------------------------------------------------------

fn check_ramsey_needed() {
    // w = t(a', b', c') = (b', c') - (a', c') + (a', b') with a' < b' < c'.
    let (a, b, c) = (1, 2, 3);
    let w = vec_of(&[(1, &[b, c]), (-1, &[a, c]), (1, &[a, b])]);
    assert_eq!(w[&vec![a, b]], 1);
    assert_eq!(local_at_point(&w, b), (1, 1));
    assert_eq!(local_at_point(&w, a), (0, 0));
    assert_eq!(local_at_point(&w, c), (0, 0));
    assert_eq!(w.values().sum::<i64>(), 1);
    println!("eg:ramsey-needed (local coefficients of t(a', b', c')): ok");
}

fn check_every_length() {
    for k in 1..=6i64 {
        let mut v = V::new();
        for j in 0..k {
            for (c, t) in [
                (1, [4 * j + 1, 4 * j + 3]),
                (-1, [4 * j + 1, 4 * j + 4]),
                (-1, [4 * j + 2, 4 * j + 3]),
                (1, [4 * j + 2, 4 * j + 4]),
            ] {
                *v.entry(t.to_vec()).or_insert(0) += c;
            }
        }
        v.retain(|_, c| *c != 0);
        let at = atoms(&v);
        assert_eq!(at.len() as i64, 4 * k);
        // balanced: both projections are 0 at every point.
        for &x in &at {
            assert_eq!(local_at_point(&v, x), (0, 0));
        }
    }
    println!("rmk:every-length: ok");
}

// ---------------------------------------------------------------------
// eg:reducts
// ---------------------------------------------------------------------

/// The local coefficient (p, q, p', q') at the point `x` of a vector on the
/// 2-subsets of an ordered graph. `rank[x]` gives the order; `adj` the graph.
fn local_graph(
    v: &BTreeMap<(usize, usize), i64>,
    x: usize,
    rank: &[usize],
    adj: &dyn Fn(usize, usize) -> bool,
) -> (i64, i64, i64, i64) {
    let (mut p, mut q, mut p2, mut q2) = (0, 0, 0, 0);
    for (&(a, b), &c) in v {
        let y = if a == x {
            b
        } else if b == x {
            a
        } else {
            continue;
        };
        match (rank[y] > rank[x], adj(x, y)) {
            (true, true) => p += c,
            (false, true) => q += c,
            (true, false) => p2 += c,
            (false, false) => q2 += c,
        }
    }
    (p, q, p2, q2)
}

fn key(a: usize, b: usize) -> (usize, usize) {
    if a < b { (a, b) } else { (b, a) }
}

fn gamma(x: [usize; 4]) -> BTreeMap<(usize, usize), i64> {
    let mut v = BTreeMap::new();
    for (i, sign) in [(0usize, 1i64), (1, -1), (2, 1), (3, -1)] {
        *v.entry(key(x[i], x[(i + 1) % 4])).or_insert(0) += sign;
    }
    v
}

fn permutations(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    for p in permutations(n - 1) {
        for i in 0..n {
            let mut q = p.clone();
            q.insert(i, n - 1);
            out.push(q);
        }
    }
    out
}

fn check_reducts_local() {
    // The square on the points 0, 1, 2, 3 (x_1 = 0, ..., x_4 = 3).
    let adj = |a: usize, b: usize| (a + 1) % 4 == b || (b + 1) % 4 == a;
    let u = gamma([0, 1, 2, 3]);
    assert_eq!(u.len(), 4);
    assert_eq!(u.values().sum::<i64>(), 0);
    assert_eq!(u[&key(0, 1)], 1);
    let mut found = false;
    for rank in permutations(4) {
        for x in 0..4 {
            let (p, q, p2, q2) = local_graph(&u, x, &rank, &adj);
            assert_eq!(p + q, 0);
            assert_eq!((p2, q2), (0, 0));
        }
        // x_4 < x_1 < x_2
        if rank[3] < rank[0] && rank[0] < rank[1] {
            assert_eq!(local_graph(&u, 0, &rank, &adj), (1, -1, 0, 0));
            found = true;
        }
    }
    assert!(found);
    println!("eg:reducts (local coefficients of gamma for the 24 orders): ok");
}

/// The finite test of eg:reducts in the Paley graph of prime order q = 1 mod 4.
fn check_reducts_paley(q: usize) {
    let squares_mod: BTreeSet<usize> = (1..q).map(|x| x * x % q).collect();
    let adj = |a: usize, b: usize| a != b && squares_mod.contains(&((a + q - b) % q));
    // edges
    let mut edge_index: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for a in 0..q {
        for b in a + 1..q {
            if adj(a, b) {
                let i = edge_index.len();
                edge_index.insert((a, b), i);
            }
        }
    }
    let ne = edge_index.len();
    assert_eq!(ne, q * (q - 1) / 4);
    // squares, up to rotation and reflection: x1 is the least point and
    // x2 < x4.
    let mut squares: Vec<[usize; 4]> = Vec::new();
    for x1 in 0..q {
        for x2 in x1 + 1..q {
            if !adj(x1, x2) {
                continue;
            }
            for x4 in x2 + 1..q {
                if !adj(x1, x4) || adj(x2, x4) {
                    continue;
                }
                for x3 in x1 + 1..q {
                    if x3 == x2 || x3 == x4 {
                        continue;
                    }
                    if adj(x2, x3) && adj(x3, x4) && !adj(x1, x3) {
                        squares.push([x1, x2, x3, x4]);
                    }
                }
            }
        }
    }
    // a clique with four points and a triangle
    let mut clique: Option<[usize; 4]> = None;
    'outer: for a in 0..q {
        for b in a + 1..q {
            for c in b + 1..q {
                for d in c + 1..q {
                    if adj(a, b) && adj(a, c) && adj(a, d) && adj(b, c) && adj(b, d) && adj(c, d) {
                        clique = Some([a, b, c, d]);
                        break 'outer;
                    }
                }
            }
        }
    }
    let to_vec = |v: &BTreeMap<(usize, usize), i64>, p: u64| -> Vec<u64> {
        let mut out = vec![0u64; ne];
        for (e, c) in v {
            out[edge_index[e]] = modp(*c, p);
        }
        out
    };
    for p in [2u64, 3, 5] {
        // the span of the vectors gamma(x)
        let mut span = Echelon::new(p);
        for sq in &squares {
            span.insert(to_vec(&gamma(*sq), p));
        }
        // the space of the vectors with the three properties: the vectors on
        // the edges with sum 0 at every point and total sum 0. Its dimension
        // is ne - rank(conditions).
        let mut cond = Echelon::new(p);
        for x in 0..q {
            let mut row = vec![0u64; ne];
            for (&(a, b), &i) in &edge_index {
                if a == x || b == x {
                    row[i] = 1;
                }
            }
            cond.insert(row);
        }
        cond.insert(vec![1u64; ne]);
        let dim = ne - cond.rank();
        let equal = span.rank() == dim;
        let mut clique_in = None;
        if let Some(c) = clique {
            let v = gamma(c);
            clique_in = Some(span.contains(to_vec(&v, p)));
        }
        println!(
            "  Paley graph of order {q}, F_{p}: {} edges, {} squares, span of gamma: {}, \
             space of the three properties: {}, equal: {}, clique vector in the span: {:?}",
            ne,
            squares.len(),
            span.rank(),
            dim,
            equal,
            clique_in
        );
        assert!(span.rank() <= dim);
        if p == 2 {
            // a triangle has the first two properties over F_2, and its
            // coefficients sum to 1. So it is not in the span.
            if let Some(c) = clique {
                let mut tri = BTreeMap::new();
                tri.insert(key(c[0], c[1]), 1i64);
                tri.insert(key(c[1], c[2]), 1i64);
                tri.insert(key(c[0], c[2]), 1i64);
                assert!(!span.contains(to_vec(&tri, p)));
            }
        }
    }
}

fn main() {
    check_orbit_count_ord();
    check_orbit_count_graph();
    check_evans_points();
    check_pairs_example();
    check_ramsey_needed();
    check_every_length();
    check_reducts_local();
    println!("Finite test for eg:reducts (not used in the text):");
    for q in [29usize, 37, 41] {
        check_reducts_paley(q);
    }
    println!("All checks of the examples of Chapter 4 passed.");
}
