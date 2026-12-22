//! Exact check of the examples of Chapter 2 ("Balanced vectors and cogs") of
//! `ramsey-least-supports.tex` (file `ramsey-parts/ch2.tex`).
//!
//! All checked examples live in Ord = (Q, <). A vector is a finite formal sum
//! of increasing tuples of rational numbers with integer coefficients. An
//! automorphism of Ord is given as a piecewise linear increasing bijection of
//! Q (finitely many breakpoints, slope 1 outside the breakpoints).
//!
//! The program checks, with exact arithmetic:
//!  * eg:balanced (2): the projections of the running vector
//!    v = (1,3) - (1,4) - (2,3) + (2,4), and of w0 = (1,3) - (1,5);
//!  * eg:switch (1), (2): the conditions (sw1), (sw2), (sw3), and lem:switch (3)
//!    for the switch (2,4) of (1,3) over {1,3,5};
//!  * eg:cogs: the mixed tuples, cog(3,4), cog((1,3),(2,4)) = v, and the mixed
//!    tuple (3,2) of ((1,2),(3,4));
//!  * eg:local-closure-ord: the local coefficients of w0, the condition
//!    (2.1) for v and for (1,3) - (2,3), and a brute-force comparison of W
//!    and its local closure in the window {1,...,7};
//!  * eg:extraction: P(w0) = v, P on the tuple (1,5), on the tuple (1), and on
//!    the local coefficients of w0;
//!  * eg:lifting: w'' = P(w0) = v and w' = g(v) = cog((1,3),(2,5)), with its
//!    local coefficients (the program also checks a lifting for m = 1 that
//!    the text does not show);
//!  * eg:reconstruction: the local coefficients of
//!    u = (1,3) - (1,4) - (2,3) + (2,5), the vector w_1 = (1,5) - (1,4), and
//!    u = w_1 + cog((1,3),(2,5)).
//!
//! Usage: cargo run --release --example doc16_ch2_examples

use num_rational::Ratio;
use std::collections::BTreeMap;

type Q = Ratio<i64>;
type Tuple = Vec<Q>;
/// A vector of Lin_Z X: a finite formal sum of tuples.
type V = BTreeMap<Tuple, i64>;
/// A vector of Z^2 (x) Lin_Z X: the local coefficients at points for d = 2.
type V2 = BTreeMap<Tuple, (i64, i64)>;

fn q(n: i64) -> Q {
    Q::from_integer(n)
}
fn qf(n: i64, d: i64) -> Q {
    Q::new(n, d)
}
fn tup(xs: &[i64]) -> Tuple {
    xs.iter().map(|&x| q(x)).collect()
}

fn add_term(v: &mut V, t: Tuple, c: i64) {
    let e = v.entry(t.clone()).or_insert(0);
    *e += c;
    if *e == 0 {
        v.remove(&t);
    }
}
fn vec_of(terms: &[(i64, &[i64])]) -> V {
    let mut v = V::new();
    for (c, t) in terms {
        add_term(&mut v, tup(t), *c);
    }
    v
}
fn add(a: &V, b: &V) -> V {
    let mut r = a.clone();
    for (t, c) in b {
        add_term(&mut r, t.clone(), *c);
    }
    r
}
fn scale(a: &V, s: i64) -> V {
    let mut r = V::new();
    for (t, c) in a {
        add_term(&mut r, t.clone(), s * c);
    }
    r
}
fn sub(a: &V, b: &V) -> V {
    add(a, &scale(b, -1))
}

/// A piecewise linear increasing bijection of Q.
#[derive(Clone)]
struct Auto {
    pts: Vec<(Q, Q)>,
}
impl Auto {
    fn new(pts: &[(Q, Q)]) -> Auto {
        for w in pts.windows(2) {
            assert!(w[0].0 < w[1].0 && w[0].1 < w[1].1, "not increasing");
        }
        assert!(!pts.is_empty());
        Auto { pts: pts.to_vec() }
    }
    /// The automorphism through the integer points (x_i -> y_i).
    fn ints(pts: &[(i64, i64)]) -> Auto {
        let p: Vec<(Q, Q)> = pts.iter().map(|&(x, y)| (q(x), q(y))).collect();
        Auto::new(&p)
    }
    fn at(&self, x: Q) -> Q {
        let n = self.pts.len();
        if x <= self.pts[0].0 {
            return x + (self.pts[0].1 - self.pts[0].0);
        }
        if x >= self.pts[n - 1].0 {
            return x + (self.pts[n - 1].1 - self.pts[n - 1].0);
        }
        for w in self.pts.windows(2) {
            let (x0, y0) = w[0];
            let (x1, y1) = w[1];
            if x >= x0 && x <= x1 {
                return y0 + (x - x0) * (y1 - y0) / (x1 - x0);
            }
        }
        unreachable!()
    }
    fn on_tuple(&self, t: &Tuple) -> Tuple {
        let r: Tuple = t.iter().map(|&x| self.at(x)).collect();
        for w in r.windows(2) {
            assert!(w[0] < w[1]);
        }
        r
    }
    fn on(&self, v: &V) -> V {
        let mut r = V::new();
        for (t, c) in v {
            add_term(&mut r, self.on_tuple(t), *c);
        }
        r
    }
    fn on2(&self, v: &V2) -> V2 {
        let mut r = V2::new();
        for (t, c) in v {
            add2(&mut r, self.on_tuple(t), *c);
        }
        r
    }
}

fn add2(v: &mut V2, t: Tuple, c: (i64, i64)) {
    let e = v.entry(t.clone()).or_insert((0, 0));
    e.0 += c.0;
    e.1 += c.1;
    if *e == (0, 0) {
        v.remove(&t);
    }
}
fn sub2(a: &V2, b: &V2) -> V2 {
    let mut r = a.clone();
    for (t, c) in b {
        add2(&mut r, t.clone(), (-c.0, -c.1));
    }
    r
}

/// (1 - pi)(v).
fn one_minus(pi: &Auto, v: &V) -> V {
    sub(v, &pi.on(v))
}
fn one_minus2(pi: &Auto, v: &V2) -> V2 {
    sub2(v, &pi.on2(v))
}

/// The projection v_iota for a vector on increasing tuples of length m and
/// the map delta_j (delete position j, 1-based).
fn project_delete(v: &V, j: usize) -> V {
    let mut r = V::new();
    for (t, c) in v {
        let mut s = t.clone();
        s.remove(j - 1);
        add_term(&mut r, s, *c);
    }
    r
}

/// Local coefficients of a vector on pairs (Ord, d = 2) at the points:
/// the component (O, iota_1) is the sum over the pairs with first entry a,
/// the component (O, iota_2) is the sum over the pairs with second entry a.
fn local_points(v: &V) -> V2 {
    let mut r = V2::new();
    for (t, c) in v {
        assert_eq!(t.len(), 2);
        add2(&mut r, vec![t[0]], (*c, 0));
        add2(&mut r, vec![t[1]], (0, *c));
    }
    r
}
/// Local coefficient at the empty tuple: the sum of all coefficients.
fn local_empty(v: &V) -> i64 {
    v.values().sum()
}

fn mixed(a: &Tuple, b: &Tuple, k: u32) -> Tuple {
    (0..a.len())
        .map(|j| if (k >> j) & 1 == 1 { b[j] } else { a[j] })
        .collect()
}
/// The alternating sum of the mixed tuples.
fn cog(a: &[i64], b: &[i64]) -> V {
    let (a, b) = (tup(a), tup(b));
    let m = a.len();
    let mut r = V::new();
    for k in 0..(1u32 << m) {
        let sign = if k.count_ones() % 2 == 0 { 1 } else { -1 };
        add_term(&mut r, mixed(&a, &b, k), sign);
    }
    r
}

/// Checks (sw1), (sw2), (sw3) of defn:switch for S = {}.
fn is_switch(a: &Tuple, d: &[Q], b: &Tuple, pis: &[Auto]) -> bool {
    let m = a.len();
    for j in 0..m {
        for &c in d {
            if c != a[j] && pis[j].at(c) != c {
                return false; // (sw1)
            }
        }
        if pis[j].at(a[j]) != b[j] || b[j] == a[j] {
            return false; // (sw2)
        }
        for k in 0..m {
            if k != j && pis[j].at(b[k]) != b[k] {
                return false; // (sw3)
            }
        }
    }
    true
}

fn show(v: &V) -> String {
    let mut s = String::new();
    for (t, c) in v {
        let ts: Vec<String> = t.iter().map(|x| format!("{}", x)).collect();
        s.push_str(&format!("{:+}*({}) ", c, ts.join(",")));
    }
    if s.is_empty() {
        s.push('0');
    }
    s
}
fn show2(v: &V2) -> String {
    let mut s = String::new();
    for (t, c) in v {
        let ts: Vec<String> = t.iter().map(|x| format!("{}", x)).collect();
        s.push_str(&format!("({},{})*({}) ", c.0, c.1, ts.join(",")));
    }
    if s.is_empty() {
        s.push('0');
    }
    s
}

/// Rank of an integer matrix over the rational numbers.
fn rank(rows: &[Vec<i64>]) -> usize {
    let mut m: Vec<Vec<Q>> = rows
        .iter()
        .map(|r| r.iter().map(|&x| q(x)).collect())
        .collect();
    let ncols = if m.is_empty() { 0 } else { m[0].len() };
    let mut rk = 0;
    for col in 0..ncols {
        if let Some(p) = (rk..m.len()).find(|&i| m[i][col] != q(0)) {
            m.swap(rk, p);
            let piv = m[rk][col];
            for x in m[rk].iter_mut() {
                *x = *x / piv;
            }
            for i in 0..m.len() {
                if i != rk && m[i][col] != q(0) {
                    let f = m[i][col];
                    let row = m[rk].clone();
                    for (x, y) in m[i].iter_mut().zip(row.iter()) {
                        *x = *x - f * *y;
                    }
                }
            }
            rk += 1;
        }
    }
    rk
}

fn main() {
    // The running vector of eg:balanced (2).
    let v = vec_of(&[(1, &[1, 3]), (-1, &[1, 4]), (-1, &[2, 3]), (1, &[2, 4])]);
    let w0 = vec_of(&[(1, &[1, 3]), (-1, &[1, 5])]);

    // ---- eg:balanced (2) ----
    assert!(project_delete(&v, 1).is_empty() && project_delete(&v, 2).is_empty());
    // (a,b) - (a,c) is not balanced: its image under iota_2 (delete position 1)
    // is 1 at b.
    let p = project_delete(&w0, 1);
    assert_eq!(p, vec_of(&[(1, &[3]), (-1, &[5])]));
    assert!(project_delete(&w0, 2).is_empty());
    println!("eg:balanced: v = {} is balanced; w0 = {} is not", show(&v), show(&w0));

    // ---- eg:switch (1) ----
    // pi(c) = c/2 + 1/2 for c <= 1, pi(c) = c for c >= 1. On c <= 1 the map
    // has slope 1/2, so we test it at many points against the formula.
    let pi_half = |c: Q| if c <= q(1) { c / q(2) + qf(1, 2) } else { c };
    assert_eq!(pi_half(q(0)), qf(1, 2));
    assert_eq!(pi_half(q(1)), q(1));
    let mut last = pi_half(qf(-1000, 1));
    for n in -3999..4000 {
        let y = pi_half(qf(n, 4));
        assert!(y > last);
        last = y;
    }
    println!("eg:switch (1): pi_1(0) = 1/2, pi_1(1) = 1, pi_1 is increasing");

    // ---- eg:switch (2) ----
    // pi_1: 1 -> 2, fixes 3, 4, 5. pi_2: 3 -> 4, fixes 1, 2, 5.
    let pi1 = Auto::ints(&[(1, 2), (3, 3), (4, 4), (5, 5)]);
    let pi2 = Auto::ints(&[(1, 1), (2, 2), (3, 4), (5, 5)]);
    let a = tup(&[1, 3]);
    let b = tup(&[2, 4]);
    let dset = [q(1), q(3), q(5)];
    assert!(is_switch(&a, &dset, &b, &[pi1.clone(), pi2.clone()]));
    // lem:switch (3): both orders of composition give the mixed tuples.
    assert_eq!(pi1.on_tuple(&a), mixed(&a, &b, 0b01));
    assert_eq!(pi2.on_tuple(&a), mixed(&a, &b, 0b10));
    assert_eq!(pi2.on_tuple(&pi1.on_tuple(&a)), mixed(&a, &b, 0b11));
    assert_eq!(pi1.on_tuple(&pi2.on_tuple(&a)), mixed(&a, &b, 0b11));
    println!("eg:switch (2): (2,4) with pi_1, pi_2 is a switch of (1,3) over {{1,3,5}}");

    // ---- eg:cogs ----
    assert_eq!(cog(&[3], &[4]), vec_of(&[(1, &[3]), (-1, &[4])]));
    assert_eq!(mixed(&a, &b, 0b00), tup(&[1, 3]));
    assert_eq!(mixed(&a, &b, 0b01), tup(&[2, 3]));
    assert_eq!(mixed(&a, &b, 0b10), tup(&[1, 4]));
    assert_eq!(mixed(&a, &b, 0b11), tup(&[2, 4]));
    assert_eq!(cog(&[1, 3], &[2, 4]), v);
    // The mixed tuple of ((1,2),(3,4)) for K = {1} is (3,2): not increasing.
    assert_eq!(mixed(&tup(&[1, 2]), &tup(&[3, 4]), 0b01), tup(&[3, 2]));
    println!("eg:cogs: cog((1,3),(2,4)) = {}", show(&cog(&[1, 3], &[2, 4])));

    // ---- eg:local-closure-ord ----
    let lw0 = local_points(&w0);
    let mut expect = V2::new();
    add2(&mut expect, tup(&[3]), (0, 1));
    add2(&mut expect, tup(&[5]), (0, -1));
    assert_eq!(lw0, expect);
    assert_eq!(local_empty(&w0), 0);
    println!("eg:local-closure-ord: local coefficients of w0 at points: {}", show2(&lw0));
    // v satisfies the condition (first components all 0); (1,3) - (2,3) does not.
    assert!(local_points(&v).is_empty());
    let bad = vec_of(&[(1, &[1, 3]), (-1, &[2, 3])]);
    assert_eq!(local_points(&bad).get(&tup(&[1])), Some(&(1, 0)));
    // Brute force in the window {1,...,7}: the span of the vectors
    // (a,b) - (a,c) with a < b < c (the images of w0 inside the window) has
    // the same dimension as the space of all vectors of the window whose
    // sums over the pairs with a fixed first entry are 0.
    let n = 7i64;
    let mut pairs: Vec<(i64, i64)> = Vec::new();
    for x in 1..=n {
        for y in (x + 1)..=n {
            pairs.push((x, y));
        }
    }
    let idx = |x: i64, y: i64| pairs.iter().position(|&p| p == (x, y)).unwrap();
    let mut gens: Vec<Vec<i64>> = Vec::new();
    for x in 1..=n {
        for y in (x + 1)..=n {
            for z in (y + 1)..=n {
                let mut row = vec![0i64; pairs.len()];
                row[idx(x, y)] = 1;
                row[idx(x, z)] = -1;
                gens.push(row);
            }
        }
    }
    let mut conds: Vec<Vec<i64>> = Vec::new();
    for x in 1..=n {
        let mut row = vec![0i64; pairs.len()];
        for y in (x + 1)..=n {
            row[idx(x, y)] = 1;
        }
        if row.iter().any(|&c| c != 0) {
            conds.push(row);
        }
    }
    let dim_span = rank(&gens);
    let dim_closure = pairs.len() - rank(&conds);
    assert_eq!(dim_span, dim_closure);
    println!(
        "eg:local-closure-ord: window {{1..{}}}: dim span = {}, dim of the local closure = {}",
        n, dim_span, dim_closure
    );

    // ---- eg:extraction ----
    let step1 = one_minus(&pi1, &w0);
    assert_eq!(
        step1,
        vec_of(&[(1, &[1, 3]), (-1, &[1, 5]), (-1, &[2, 3]), (1, &[2, 5])])
    );
    assert_eq!(
        pi2.on(&step1),
        vec_of(&[(1, &[1, 4]), (-1, &[1, 5]), (-1, &[2, 4]), (1, &[2, 5])])
    );
    let pw0 = one_minus(&pi2, &step1);
    assert_eq!(pw0, v);
    // On the single tuple (1,5): P_1 = (1,5) - (2,5), P_2 = 0.
    let c15 = vec_of(&[(1, &[1, 5])]);
    assert_eq!(one_minus(&pi1, &c15), vec_of(&[(1, &[1, 5]), (-1, &[2, 5])]));
    assert!(one_minus(&pi2, &one_minus(&pi1, &c15)).is_empty());
    // Part (2): the local coefficients of w0 at points, and the tuple (1).
    assert!(one_minus2(&pi1, &lw0).is_empty());
    let c1 = vec_of(&[(1, &[1])]);
    assert_eq!(one_minus(&pi1, &c1), vec_of(&[(1, &[1]), (-1, &[2])]));
    assert!(one_minus(&pi2, &one_minus(&pi1, &c1)).is_empty());
    println!("eg:extraction: P(w0) = {}", show(&pw0));

    // ---- eg:local-closure-ord (1) ----
    // w0 restricted to the empty tuple is 0, and its local coefficients at
    // points sum to (0,0): they form a balanced vector.
    let s = lw0.values().fold((0, 0), |acc, c| (acc.0 + c.0, acc.1 + c.1));
    assert_eq!(s, (0, 0));

    // ---- a lifting for m = 1 (not shown in the text) ----
    // Switch 4 of 3 over D = {1,3,5}: rho maps 3 to 4 and fixes 1 and 5.
    let rho = Auto::ints(&[(1, 1), (3, 4), (5, 5)]);
    assert!(is_switch(&tup(&[3]), &dset, &tup(&[4]), &[rho.clone()]));
    let w2 = one_minus(&rho, &w0);
    assert_eq!(w2, vec_of(&[(1, &[1, 3]), (-1, &[1, 4])]));
    // No automorphism fixes 5 and maps 3 to 7 (3 < 5 < 7).
    // g fixes 1 and 3 and maps 4 to 7.
    let g = Auto::ints(&[(1, 1), (3, 3), (4, 7)]);
    let w1 = g.on(&w2);
    assert_eq!(w1, vec_of(&[(1, &[1, 3]), (-1, &[1, 7])]));
    let mut expect = V2::new();
    add2(&mut expect, tup(&[3]), (0, 1));
    add2(&mut expect, tup(&[7]), (0, -1));
    assert_eq!(local_points(&w1), expect);
    assert_eq!(local_empty(&w1), 0);
    println!("lifting for m = 1: w'' = {}, w' = {}", show(&w2), show(&w1));
    // ---- eg:lifting: w'' = P(w0) = v has local coefficients 0 at points ----
    assert!(local_points(&pw0).is_empty() && local_empty(&pw0) == 0);
    // v = pi(w0) - pi'(w0) with pi: (1,3,5) -> (1,3,4), pi': (1,3,5) -> (2,3,4).
    let p1 = Auto::ints(&[(1, 1), (3, 3), (5, 4)]);
    let p2 = Auto::ints(&[(1, 2), (3, 3), (5, 4)]);
    assert_eq!(sub(&p1.on(&w0), &p2.on(&w0)), v);

    // ---- eg:reconstruction ----
    let u = vec_of(&[(1, &[1, 3]), (-1, &[1, 4]), (-1, &[2, 3]), (1, &[2, 5])]);
    assert_eq!(local_empty(&u), 0);
    let lu = local_points(&u);
    let mut expect = V2::new();
    add2(&mut expect, tup(&[5]), (0, 1));
    add2(&mut expect, tup(&[4]), (0, -1));
    assert_eq!(lu, expect);
    // Lifting of (0,1) * cog(5,4): start from -w0, switch 4 of 5 over {1,3,5}.
    let sigma = Auto::ints(&[(1, 1), (3, 3), (5, 4)]);
    assert!(is_switch(&tup(&[5]), &dset, &tup(&[4]), &[sigma.clone()]));
    let minus_w0 = scale(&w0, -1);
    assert_eq!(local_points(&minus_w0).get(&tup(&[5])), Some(&(0, 1)));
    let w_1 = one_minus(&sigma, &minus_w0);
    assert_eq!(w_1, vec_of(&[(1, &[1, 5]), (-1, &[1, 4])]));
    assert_eq!(local_points(&w_1), expect);
    assert_eq!(local_empty(&w_1), 0);
    let rest = sub(&u, &w_1);
    assert_eq!(rest, cog(&[1, 3], &[2, 5]));
    assert!(local_points(&rest).is_empty() && local_empty(&rest) == 0);
    // g' fixes 1, 2, 3 and maps 4 to 5; it maps v to cog((1,3),(2,5)).
    let g2 = Auto::ints(&[(1, 1), (2, 2), (3, 3), (4, 5)]);
    let w_2 = g2.on(&v);
    assert_eq!(w_2, cog(&[1, 3], &[2, 5]));
    assert!(sub(&rest, &w_2).is_empty());
    assert_eq!(add(&w_1, &w_2), u);
    println!(
        "eg:reconstruction: u = {} = [{}] + [{}]",
        show(&u),
        show(&w_1),
        show(&w_2)
    );
    println!("All checks passed.");
}
