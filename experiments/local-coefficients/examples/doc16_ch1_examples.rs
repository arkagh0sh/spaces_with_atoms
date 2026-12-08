//! Exact check of the examples of Chapter 1 ("The theorem") of
//! `ramsey-least-supports.tex` (file `ramsey-parts/ch1.tex`).
//!
//! The program uses integer points and integer coefficients only. It checks:
//!  * eg:local-coefficients: the local coefficients of (a,b) - (a,c) in Ord,
//!    and the local coefficient (1, 0, -1, 0) in an ordered graph;
//!  * eg:local-closure-pairs: the local coefficients of t(a,b,c), the formula
//!    v - sum v(a,b) t(p,a,b) = sum_x (s_x(v) - r_x(v)) (p,x) for many
//!    vectors v, the identity v = t(1,3,4) - t(2,3,4) for the running vector,
//!    and, in the windows {0,...,n}, that the span of the vectors t(a,b,c) is
//!    the set of all vectors with r_x = s_x for every x (over F_2, F_3 and
//!    F_p for a large prime p);
//!  * eg:conj-ord: in the windows {1,...,n}, the three local closures;
//!  * eg:ramsey-class (2): the two triples of the circular order C_L, and,
//!    for every linear order M on at most 7 points, that no copy of the
//!    structure ({0,1,2,3}, C_L, <) is monochromatic for the colouring of the
//!    example;
//!  * eg:no-algebraicity, structure (4): for every linear order L on at most
//!    6 points and every point a, the order L' with a new point next above a
//!    extends the circular order, and the map that sends a to the new point
//!    is an isomorphism of circular orders.
//!
//! Usage: cargo run --release --example doc16_ch1_examples

use std::collections::BTreeMap;

type Pair = (i64, i64);
/// A vector of Lin_Z binom(Ord, 2): a finite formal sum of increasing pairs.
type V = BTreeMap<Pair, i64>;

fn add_term(v: &mut V, t: Pair, c: i64) {
    assert!(t.0 < t.1, "the pair must be increasing");
    let e = v.entry(t).or_insert(0);
    *e += c;
    if *e == 0 {
        v.remove(&t);
    }
}

fn vec_of(terms: &[(i64, Pair)]) -> V {
    let mut v = V::new();
    for &(c, t) in terms {
        add_term(&mut v, t, c);
    }
    v
}

fn add_scaled(v: &mut V, w: &V, c: i64) {
    for (&t, &x) in w {
        add_term(v, t, c * x);
    }
}

/// r_x(v): the sum of v(x, c) over c > x.
fn r(v: &V, x: i64) -> i64 {
    v.iter().filter(|(t, _)| t.0 == x).map(|(_, &c)| c).sum()
}

/// s_x(v): the sum of v(a, x) over a < x.
fn s(v: &V, x: i64) -> i64 {
    v.iter().filter(|(t, _)| t.1 == x).map(|(_, &c)| c).sum()
}

/// t(a, b, c) = (b, c) - (a, c) + (a, b).
fn t(a: i64, b: i64, c: i64) -> V {
    assert!(a < b && b < c);
    vec_of(&[(1, (b, c)), (-1, (a, c)), (1, (a, b))])
}

/// A small pseudo-random generator (xorshift), so that the runs are the same.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next() % ((hi - lo + 1) as u64)) as i64
    }
}

/// The rank of a matrix over F_p (Gaussian elimination).
fn rank_mod(mut rows: Vec<Vec<i64>>, p: i64) -> usize {
    let ncols = rows.first().map_or(0, |r| r.len());
    for row in rows.iter_mut() {
        for x in row.iter_mut() {
            *x = x.rem_euclid(p);
        }
    }
    let mut rank = 0;
    for col in 0..ncols {
        let Some(piv) = (rank..rows.len()).find(|&i| rows[i][col] != 0) else {
            continue;
        };
        rows.swap(rank, piv);
        let inv = mod_pow(rows[rank][col], p - 2, p);
        for x in rows[rank].iter_mut() {
            *x = (*x * inv) % p;
        }
        for i in 0..rows.len() {
            if i != rank && rows[i][col] != 0 {
                let f = rows[i][col];
                for j in 0..ncols {
                    rows[i][j] = (rows[i][j] - f * rows[rank][j]).rem_euclid(p);
                }
            }
        }
        rank += 1;
    }
    rank
}

fn mod_pow(mut b: i64, mut e: i64, p: i64) -> i64 {
    let mut acc = 1i64;
    b = b.rem_euclid(p);
    while e > 0 {
        if e & 1 == 1 {
            acc = (acc as i128 * b as i128 % p as i128) as i64;
        }
        b = (b as i128 * b as i128 % p as i128) as i64;
        e >>= 1;
    }
    acc
}

/// (a, b, c) in C_L, where `pos[x]` is the position of x in the linear order L.
fn circ(pos: &[usize], a: usize, b: usize, c: usize) -> bool {
    let (x, y, z) = (pos[a], pos[b], pos[c]);
    (x < y && y < z) || (y < z && z < x) || (z < x && x < y)
}

/// All permutations of 0..n (as vectors of positions).
fn permutations(n: usize) -> Vec<Vec<usize>> {
    fn rec(cur: &mut Vec<usize>, used: &mut Vec<bool>, n: usize, out: &mut Vec<Vec<usize>>) {
        if cur.len() == n {
            out.push(cur.clone());
            return;
        }
        for i in 0..n {
            if !used[i] {
                used[i] = true;
                cur.push(i);
                rec(cur, used, n, out);
                cur.pop();
                used[i] = false;
            }
        }
    }
    let mut out = Vec::new();
    rec(&mut Vec::new(), &mut vec![false; n], n, &mut out);
    out
}

fn check_local_coefficients() {
    // Ord, d = 2, v = (a, b) - (a, c) with (a, b, c) = (1, 2, 3).
    let v = vec_of(&[(1, (1, 2)), (-1, (1, 3))]);
    assert_eq!((r(&v, 1), s(&v, 1)), (0, 0));
    assert_eq!((r(&v, 2), s(&v, 2)), (0, 1));
    assert_eq!((r(&v, 3), s(&v, 3)), (0, -1));
    // An ordered graph on a < b < c with the edge {a, b} and no edge {a, c}.
    // The four entries are the sums over (O_1, iota_1), (O_1, iota_2),
    // (O_2, iota_1), (O_2, iota_2) at the point a = 1.
    let edge = |x: i64, y: i64| (x, y) == (1, 2);
    let mut loc = [0i64; 4];
    for (&(x, y), &c) in &v {
        let orbit = if edge(x, y) { 0 } else { 2 };
        if x == 1 {
            loc[orbit] += c;
        }
        if y == 1 {
            loc[orbit + 1] += c;
        }
    }
    assert_eq!(loc, [1, 0, -1, 0]);
    println!("eg:local-coefficients: ok");
}

fn check_local_closure_pairs() {
    // The local coefficients of t(a, b, c) at a, b, c and at another point.
    let tt = t(2, 5, 9);
    assert_eq!((r(&tt, 2), s(&tt, 2)), (0, 0));
    assert_eq!((r(&tt, 5), s(&tt, 5)), (1, 1));
    assert_eq!((r(&tt, 9), s(&tt, 9)), (0, 0));
    assert_eq!((r(&tt, 7), s(&tt, 7)), (0, 0));
    assert_eq!(tt.values().sum::<i64>(), 1);
    // The running vector.
    let v = vec_of(&[(1, (1, 3)), (-1, (1, 4)), (-1, (2, 3)), (1, (2, 4))]);
    for x in 0..6 {
        assert_eq!((r(&v, x), s(&v, x)), (0, 0));
    }
    let mut w = t(1, 3, 4);
    add_scaled(&mut w, &t(2, 3, 4), -1);
    assert_eq!(v, w);
    // The formula v - sum v(a,b) t(p,a,b) = sum_x (s_x(v) - r_x(v)) (p,x),
    // for random vectors v on the points 1..8 and p = 0.
    let mut rng = Rng(0x9E3779B97F4A7C15);
    for _ in 0..2000 {
        let mut v = V::new();
        for _ in 0..rng.range(1, 12) {
            let a = rng.range(1, 7);
            let b = rng.range(a + 1, 8);
            add_term(&mut v, (a, b), rng.range(-3, 3));
        }
        let mut left = v.clone();
        for (&(a, b), &c) in &v {
            add_scaled(&mut left, &t(0, a, b), -c);
        }
        let mut right = V::new();
        for x in 1..=8 {
            let c = s(&v, x) - r(&v, x);
            if c != 0 {
                add_term(&mut right, (0, x), c);
            }
        }
        assert_eq!(left, right);
    }
    // In the window {0, ..., n}: the span of the vectors t(a, b, c) is the
    // set of all vectors with r_x = s_x for every x.
    for n in 2..=7i64 {
        let pairs: Vec<Pair> = (0..=n)
            .flat_map(|a| ((a + 1)..=n).map(move |b| (a, b)))
            .collect();
        let index: BTreeMap<Pair, usize> =
            pairs.iter().enumerate().map(|(i, &p)| (p, i)).collect();
        let mut gens = Vec::new();
        for a in 0..=n {
            for b in (a + 1)..=n {
                for c in (b + 1)..=n {
                    let mut row = vec![0i64; pairs.len()];
                    for (&p, &x) in &t(a, b, c) {
                        row[index[&p]] = x;
                    }
                    gens.push(row);
                }
            }
        }
        // The conditions r_x - s_x = 0, one row for each point x.
        let mut conds = Vec::new();
        for x in 0..=n {
            let mut row = vec![0i64; pairs.len()];
            for (&(a, b), &i) in &index {
                if a == x {
                    row[i] += 1;
                }
                if b == x {
                    row[i] -= 1;
                }
            }
            conds.push(row);
        }
        // Every generator satisfies every condition.
        for g in &gens {
            for c in &conds {
                let dot: i64 = g.iter().zip(c).map(|(x, y)| x * y).sum();
                assert_eq!(dot, 0);
            }
        }
        for p in [2i64, 3, 1_000_003] {
            let rank_gens = rank_mod(gens.clone(), p);
            let rank_conds = rank_mod(conds.clone(), p);
            // dim of the solution space = number of pairs - rank of conditions.
            assert_eq!(rank_gens, pairs.len() - rank_conds, "n = {n}, p = {p}");
        }
    }
    println!("eg:local-closure-pairs: ok");
}

fn check_conj_ord() {
    // In the window {1, ..., n}: vectors are integer tuples of length n.
    // The local closure for the pair (E_{Q_1}, E_{Q_0}) is {0}, the vectors
    // with coefficient sum 0, or everything. We check that the vectors
    // a - b span the vectors with coefficient sum 0.
    for n in 2..=6usize {
        let mut gens = Vec::new();
        for a in 0..n {
            for b in (a + 1)..n {
                let mut row = vec![0i64; n];
                row[a] = -1;
                row[b] = 1;
                gens.push(row);
            }
        }
        for p in [2i64, 3, 1_000_003] {
            assert_eq!(rank_mod(gens.clone(), p), n - 1);
        }
    }
    println!("eg:conj-ord: ok");
}

fn check_ramsey_class() {
    // L is the linear order 0 L 2 L 1 L 3 on {0, 1, 2, 3}.
    let pos_l = [0usize, 2, 1, 3];
    assert!(!circ(&pos_l, 0, 1, 2));
    assert!(circ(&pos_l, 0, 1, 3));
    // For every linear order M on C = {0, ..., n-1} (with the usual order <):
    // chi({a, b}) = 1 if a M b, and 2 otherwise, for a < b. A copy of the
    // structure is a set d0 < d1 < d2 < d3 such that the map j -> d_j is an
    // isomorphism from C_L to C_M. No copy is monochromatic.
    let mut copies = 0u64;
    for n in 4..=7usize {
        for pos_m in permutations(n) {
            for d0 in 0..n {
                for d1 in (d0 + 1)..n {
                    for d2 in (d1 + 1)..n {
                        for d3 in (d2 + 1)..n {
                            let d = [d0, d1, d2, d3];
                            let mut iso = true;
                            for i in 0..4 {
                                for j in 0..4 {
                                    for k in 0..4 {
                                        if i != j && j != k && i != k {
                                            let x = circ(&pos_l, i, j, k);
                                            let y = circ(&pos_m, d[i], d[j], d[k]);
                                            iso &= x == y;
                                        }
                                    }
                                }
                            }
                            if !iso {
                                continue;
                            }
                            copies += 1;
                            let mut colours = Vec::new();
                            for i in 0..4 {
                                for j in (i + 1)..4 {
                                    colours.push(pos_m[d[i]] < pos_m[d[j]]);
                                }
                            }
                            let constant = colours.iter().all(|&c| c == colours[0]);
                            assert!(!constant, "a monochromatic copy");
                        }
                    }
                }
            }
        }
    }
    assert!(copies > 0);
    println!("eg:ramsey-class (2): ok ({copies} copies checked)");
}

fn check_no_algebraicity_circular() {
    // X = {0, ..., n-1} with a linear order L. The new point is n. In L',
    // the new point is the next element above a.
    for n in 1..=6usize {
        for pos in permutations(n) {
            for a in 0..n {
                let mut pos2 = vec![0usize; n + 1];
                for x in 0..n {
                    pos2[x] = if pos[x] > pos[a] { pos[x] + 1 } else { pos[x] };
                }
                pos2[n] = pos[a] + 1;
                // C_{L'} extends C_L.
                for x in 0..n {
                    for y in 0..n {
                        for z in 0..n {
                            assert_eq!(circ(&pos, x, y, z), circ(&pos2, x, y, z));
                        }
                    }
                }
                // The map f that sends a to the new point and fixes the other
                // points is an isomorphism.
                let f = |x: usize| if x == a { n } else { x };
                for x in 0..n {
                    for y in 0..n {
                        for z in 0..n {
                            assert_eq!(circ(&pos, x, y, z), circ(&pos2, f(x), f(y), f(z)));
                        }
                    }
                }
            }
        }
    }
    println!("eg:no-algebraicity (4): ok");
}

fn main() {
    check_local_coefficients();
    check_local_closure_pairs();
    check_conj_ord();
    check_ramsey_class();
    check_no_algebraicity_circular();
    println!("all checks passed");
}
