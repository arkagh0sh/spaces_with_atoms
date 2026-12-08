//! Exact check of the examples of Chapter 3 ("The proof") of
//! `ramsey-least-supports.tex` (file `ramsey-parts/ch3.tex`).
//!
//! The examples in Ord = (Q, <) use finite formal sums of increasing tuples
//! of rational numbers with integer coefficients. An automorphism of Ord is
//! given as an increasing bijection of Q (a Rust closure); the program only
//! evaluates it at finitely many points.
//!
//! The program checks, with exact arithmetic:
//!  * eg:fixed-classes: rho_1(v), rho_2(v) and rho_1(v) - rho_2(v) = v for the
//!    running vector v = (1,3) - (1,4) - (2,3) + (2,4); also a fact that the
//!    text does not show: the vector u = (1,3) has the coefficient sum 1, and
//!    pi(u) - u has the coefficient sum 0;
//!  * eg:circular-subspace and eg:fixed-classes-fails: for every linear order
//!    L on at most 6 points, the vectors t(a,b,c) are in D, the value
//!    phi(t(a,b,c)) does not depend on the point p and is 1 exactly if
//!    (a,b,c) is in C_L; the four triples of the order p L c' L b' L a';
//!  * eg:support: one step of the claim, on sample automorphisms;
//!  * eg:slice and eg:slice-lemma: the slices of v, the formula
//!    v = I_3(w) - I_4(w), and the projection of the slice;
//!  * eg:twin-rule-exists: the two intervals with condition (t2);
//!  * eg:twin-rule-cogs: the formula of lem:twin-rule-cogs for
//!    ((1,3),(2,4)), the mixed tuples, and the corrected switch;
//!  * eg:generic-slice-replacement: h(v) - v = -cog((1,3),(2,7/2)), and the
//!    vector u with an atom at two positions;
//!  * a formula that the text does not show:
//!    cog((1,3,5),(2,4,6)) = I_5(v) - I_6(v).
//!
//! Usage: cargo run --release --example doc16_ch3_examples

use num_rational::Ratio;
use std::collections::BTreeMap;

type Q = Ratio<i64>;
type Tuple = Vec<Q>;
/// A vector of Lin_Z X: a finite formal sum of tuples.
type V = BTreeMap<Tuple, i64>;

fn q(n: i64) -> Q {
    Q::from_integer(n)
}
fn qf(n: i64, d: i64) -> Q {
    Q::new(n, d)
}

fn add_term(v: &mut V, t: Tuple, c: i64) {
    let e = v.entry(t.clone()).or_insert(0);
    *e += c;
    if *e == 0 {
        v.remove(&t);
    }
}
fn vec_of(terms: &[(i64, &[Q])]) -> V {
    let mut v = V::new();
    for (c, t) in terms {
        add_term(&mut v, t.to_vec(), *c);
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
fn coefficient_sum(v: &V) -> i64 {
    v.values().sum()
}

/// The image of a vector under an increasing map of Q.
fn apply(f: &dyn Fn(Q) -> Q, v: &V) -> V {
    let mut r = V::new();
    for (t, c) in v {
        let s: Tuple = t.iter().map(|&x| f(x)).collect();
        for w in s.windows(2) {
            assert!(w[0] < w[1], "the map is not increasing on the atoms");
        }
        add_term(&mut r, s, *c);
    }
    r
}

/// The increasing piecewise linear bijection of Q through the given points,
/// with slope 1 below the first point and above the last point.
fn through(pts: Vec<(Q, Q)>) -> impl Fn(Q) -> Q {
    for w in pts.windows(2) {
        assert!(w[0].0 < w[1].0 && w[0].1 < w[1].1, "not increasing");
    }
    move |x: Q| {
        let n = pts.len();
        if x <= pts[0].0 {
            return x + (pts[0].1 - pts[0].0);
        }
        if x >= pts[n - 1].0 {
            return x + (pts[n - 1].1 - pts[n - 1].0);
        }
        for w in pts.windows(2) {
            let (x0, y0) = w[0];
            let (x1, y1) = w[1];
            if x >= x0 && x <= x1 {
                return y0 + (x - x0) * (y1 - y0) / (x1 - x0);
            }
        }
        unreachable!()
    }
}

/// The projection for delta_j (delete position j, 1-based).
fn project_delete(v: &V, j: usize) -> V {
    let mut r = V::new();
    for (t, c) in v {
        let mut s = t.clone();
        s.remove(j - 1);
        add_term(&mut r, s, *c);
    }
    r
}
fn is_balanced(v: &V, m: usize) -> bool {
    (1..=m).all(|j| project_delete(v, j).is_empty())
}

/// The slice of v at (i, z): the coefficient of t is v(I_z(t)).
fn slice(v: &V, i: usize, z: Q) -> V {
    let mut r = V::new();
    for (t, c) in v {
        if t[i - 1] == z {
            let mut s = t.clone();
            s.remove(i - 1);
            add_term(&mut r, s, *c);
        }
    }
    r
}
/// The linear map I_y: insert y at position i.
fn insert(w: &V, i: usize, y: Q) -> V {
    let mut r = V::new();
    for (t, c) in w {
        let mut s = t.clone();
        s.insert(i - 1, y);
        for x in s.windows(2) {
            assert!(x[0] < x[1], "the tuple with the inserted point is not increasing");
        }
        add_term(&mut r, s, *c);
    }
    r
}

fn mixed(a: &Tuple, b: &Tuple, k: u32) -> Tuple {
    (0..a.len())
        .map(|j| if (k >> j) & 1 == 1 { b[j] } else { a[j] })
        .collect()
}
/// The alternating sum of the mixed tuples; all mixed tuples must be
/// increasing.
fn cog(a: &[Q], b: &[Q]) -> V {
    let (a, b) = (a.to_vec(), b.to_vec());
    let m = a.len();
    let mut r = V::new();
    for k in 0..(1u32 << m) {
        let t = mixed(&a, &b, k);
        for w in t.windows(2) {
            assert!(w[0] < w[1], "a mixed tuple is not increasing");
        }
        let sign = if k.count_ones() % 2 == 0 { 1 } else { -1 };
        add_term(&mut r, t, sign);
    }
    r
}

fn running_vector() -> V {
    vec_of(&[
        (1, &[q(1), q(3)]),
        (-1, &[q(1), q(4)]),
        (-1, &[q(2), q(3)]),
        (1, &[q(2), q(4)]),
    ])
}

// ---------------------------------------------------------------------------
// eg:fixed-classes
// ---------------------------------------------------------------------------
fn check_fixed_classes() {
    let v = running_vector();
    assert_eq!(coefficient_sum(&v), 0);
    let rho1 = through(vec![(q(1), q(1)), (q(2), q(2)), (q(3), q(3)), (q(4), q(5))]);
    let rho2 = through(vec![(q(1), q(1)), (q(2), q(2)), (q(3), q(4)), (q(4), q(5))]);
    let r1 = apply(&rho1, &v);
    let r2 = apply(&rho2, &v);
    assert_eq!(
        r1,
        vec_of(&[
            (1, &[q(1), q(3)]),
            (-1, &[q(1), q(5)]),
            (-1, &[q(2), q(3)]),
            (1, &[q(2), q(5)]),
        ])
    );
    assert_eq!(
        r2,
        vec_of(&[
            (1, &[q(1), q(4)]),
            (-1, &[q(1), q(5)]),
            (-1, &[q(2), q(4)]),
            (1, &[q(2), q(5)]),
        ])
    );
    assert_eq!(sub(&r1, &r2), v);
    assert_eq!(sub(&sub(&r1, &v), &sub(&r2, &v)), v);
    // Not in the text: u = (1,3); pi(u) - u has coefficient sum 0, u has
    // sum 1. So the hypothesis of lem:fixed-classes on the sum is necessary.
    let u = vec_of(&[(1, &[q(1), q(3)])]);
    assert_eq!(coefficient_sum(&u), 1);
    assert_eq!(coefficient_sum(&sub(&apply(&rho2, &u), &u)), 0);
    println!("eg:fixed-classes: rho_1(v) - rho_2(v) = v                     ok");
}

// ---------------------------------------------------------------------------
// eg:circular-subspace, eg:fixed-classes-fails
// ---------------------------------------------------------------------------

/// All permutations of 0..n.
fn permutations(n: usize) -> Vec<Vec<usize>> {
    fn rec(cur: &mut Vec<usize>, used: &mut Vec<bool>, n: usize, out: &mut Vec<Vec<usize>>) {
        if cur.len() == n {
            out.push(cur.clone());
            return;
        }
        for x in 0..n {
            if !used[x] {
                used[x] = true;
                cur.push(x);
                rec(cur, used, n, out);
                cur.pop();
                used[x] = false;
            }
        }
    }
    let mut out = Vec::new();
    rec(&mut Vec::new(), &mut vec![false; n], n, &mut out);
    out
}

/// The circular order C_L of the linear order L; `pos[x]` is the position of
/// the point x in L.
fn in_c(pos: &[usize], a: usize, b: usize, c: usize) -> bool {
    let (x, y, z) = (pos[a], pos[b], pos[c]);
    (x < y && y < z) || (y < z && z < x) || (z < x && x < y)
}

/// The vector t(a,b,c) = (b,c) - (a,c) + (a,b) on the points 0..n, as a map
/// from pairs to coefficients.
fn t_vec(a: usize, b: usize, c: usize) -> BTreeMap<(usize, usize), i64> {
    let mut v = BTreeMap::new();
    v.insert((b, c), 1);
    v.insert((a, c), -1);
    v.insert((a, b), 1);
    v
}

/// phi computed with the point p.
fn phi(pos: &[usize], p: usize, v: &BTreeMap<(usize, usize), i64>) -> i64 {
    v.iter()
        .filter(|&(&(a, b), _)| {
            assert!(p < a && a < b);
            in_c(pos, p, a, b)
        })
        .map(|(_, &c)| c)
        .sum()
}

fn check_circular() {
    // t(a,b,c) is in D: both sums are 1 at b and 0 at every other point.
    let n = 6;
    for a in 0..n {
        for b in (a + 1)..n {
            for c in (b + 1)..n {
                let t = t_vec(a, b, c);
                for x in 0..n {
                    let row: i64 = t.iter().filter(|&(&(u, _), _)| u == x).map(|(_, &k)| k).sum();
                    let col: i64 = t.iter().filter(|&(&(_, w), _)| w == x).map(|(_, &k)| k).sum();
                    let expect = if x == b { 1 } else { 0 };
                    assert_eq!((row, col), (expect, expect));
                }
            }
        }
    }
    // For every linear order L on 6 points: phi(t(a,b,c)) does not depend on
    // the point p in {0, 1} below a, and it is 1 exactly if (a,b,c) is in C_L.
    let mut count = 0usize;
    for l in permutations(n) {
        let mut pos = vec![0usize; n];
        for (i, &x) in l.iter().enumerate() {
            pos[x] = i;
        }
        for a in 2..n {
            for b in (a + 1)..n {
                for c in (b + 1)..n {
                    let t = t_vec(a, b, c);
                    let v0 = phi(&pos, 0, &t);
                    let v1 = phi(&pos, 1, &t);
                    let expect = if in_c(&pos, a, b, c) { 1 } else { 0 };
                    assert_eq!(v0, expect);
                    assert_eq!(v1, expect);
                    count += 1;
                }
            }
        }
        // The same for differences of two triangles (vectors with sum 0).
        let t1 = t_vec(2, 3, 4);
        let t2 = t_vec(3, 4, 5);
        let mut d = t1.clone();
        for (k, c) in &t2 {
            *d.entry(*k).or_insert(0) -= c;
        }
        assert_eq!(phi(&pos, 0, &d), phi(&pos, 1, &d));
    }
    // eg:fixed-classes-fails: p < a' < b' < c' are the points 0 < 1 < 2 < 3,
    // and L is the order p L c' L b' L a'.
    let l = [0usize, 3, 2, 1];
    let mut pos = vec![0usize; 4];
    for (i, &x) in l.iter().enumerate() {
        pos[x] = i;
    }
    assert!(!in_c(&pos, 0, 2, 3));
    assert!(!in_c(&pos, 0, 1, 3));
    assert!(!in_c(&pos, 0, 1, 2));
    assert!(!in_c(&pos, 1, 2, 3));
    assert_eq!(phi(&pos, 0, &t_vec(1, 2, 3)), 0);
    // For the usual order, (a,b,c) is in C_L and phi(t(a,b,c)) = 1.
    let pos_id: Vec<usize> = (0..4).collect();
    assert!(in_c(&pos_id, 1, 2, 3));
    assert_eq!(phi(&pos_id, 0, &t_vec(1, 2, 3)), 1);
    println!(
        "eg:circular-subspace, eg:fixed-classes-fails: {} cases          ok",
        count
    );
}

// ---------------------------------------------------------------------------
// eg:support
// ---------------------------------------------------------------------------
fn check_support() {
    // T' = {1,2,3,4}, z = 4. h_4 fixes 1,2,3 and maps 4 to 9/2. Let pi fix
    // 1,2,3 and map 4 to 7. The map that fixes T' and sends 9/2 to 7
    // preserves <; g is an automorphism that extends it.
    let h4 = through(vec![(q(3), q(3)), (q(4), qf(9, 2))]);
    let pi = through(vec![(q(3), q(3)), (q(4), q(7))]);
    let g = through(vec![(q(4), q(4)), (qf(9, 2), q(7))]);
    for c in [q(1), q(2), q(3)] {
        assert_eq!(h4(c), c);
        assert_eq!(pi(c), c);
        assert_eq!(g(c), c);
    }
    assert_eq!(g(q(4)), q(4));
    // g h_4 maps 4 to pi(4) and fixes 1, 2, 3.
    assert_eq!(g(h4(q(4))), pi(q(4)));
    for c in [q(1), q(2), q(3)] {
        assert_eq!(g(h4(c)), c);
    }
    println!("eg:support: g h_4 and pi agree on T'                          ok");
}

// ---------------------------------------------------------------------------
// eg:slice, eg:slice-lemma
// ---------------------------------------------------------------------------
fn check_slices() {
    let v = running_vector();
    assert!(is_balanced(&v, 2));
    let w = slice(&v, 2, q(3));
    assert_eq!(w, vec_of(&[(1, &[q(1)]), (-1, &[q(2)])]));
    assert_eq!(slice(&v, 2, q(4)), scale(&w, -1));
    assert!(slice(&v, 1, q(3)).is_empty());
    assert_eq!(sub(&insert(&w, 2, q(3)), &insert(&w, 2, q(4))), v);
    // The slice is balanced: its coefficients sum to 0.
    assert_eq!(coefficient_sum(&w), 0);
    assert!(is_balanced(&w, 1));
    // The projection of v for delta_1 at (3) is v(1,3) + v(2,3) = 0.
    let p = project_delete(&v, 1);
    assert_eq!(p.get(&vec![q(3)]).copied().unwrap_or(0), 0);
    println!("eg:slice, eg:slice-lemma                                      ok");
}

// ---------------------------------------------------------------------------
// eg:twin-rule-exists
// ---------------------------------------------------------------------------
fn check_twin_rule_space() {
    // D = {1,2,3,4}, z = 3. One point of each interval of Q \ D.
    let d = [q(1), q(2), q(3), q(4)];
    let z = q(3);
    let reps = [q(0), qf(3, 2), qf(5, 2), qf(7, 2), q(5)];
    let mut good = Vec::new();
    for &y in &reps {
        // (t2): the map that fixes D \ {z} and sends z to y preserves <.
        let ok = d.iter().filter(|&&c| c != z).all(|&c| (c < z) == (c < y));
        if ok {
            good.push(y);
        }
    }
    assert_eq!(good, vec![qf(5, 2), qf(7, 2)]);
    println!("eg:twin-rule-exists: (t2) holds for the two intervals at z    ok");
}

// ---------------------------------------------------------------------------
// eg:twin-rule-cogs
// ---------------------------------------------------------------------------
fn check_twin_rule_cogs() {
    let v = running_vector();
    // (2) The formula.
    let c12 = cog(&[q(1)], &[q(2)]);
    assert_eq!(c12, vec_of(&[(1, &[q(1)]), (-1, &[q(2)])]));
    let lhs = cog(&[q(1), q(3)], &[q(2), q(4)]);
    let rhs = sub(&insert(&c12, 2, q(3)), &insert(&c12, 2, q(4)));
    assert_eq!(lhs, rhs);
    assert_eq!(lhs, v);
    let a: Tuple = vec![q(1), q(3)];
    let b: Tuple = vec![q(2), q(4)];
    // K = {} and K = {1}: the tuples I_3(1), I_3(2).
    assert_eq!(mixed(&a, &b, 0b00), vec![q(1), q(3)]);
    assert_eq!(mixed(&a, &b, 0b01), vec![q(2), q(3)]);
    // K = {2} and K = {1,2}: the tuples I_4(1), I_4(2).
    assert_eq!(mixed(&a, &b, 0b10), vec![q(1), q(4)]);
    assert_eq!(mixed(&a, &b, 0b11), vec![q(2), q(4)]);

    // (3) The switch. pi_1(x) = (x+3)/2 for x <= 3 and 2x - 3 for x >= 3.
    let pi1 = |x: Q| if x <= q(3) { (x + q(3)) / q(2) } else { q(2) * x - q(3) };
    // kappa_1 fixes x <= 3 and maps x >= 3 to (x+3)/2.
    let kappa1 = |x: Q| if x <= q(3) { x } else { (x + q(3)) / q(2) };
    let rho = through(vec![(q(2), q(2)), (q(3), q(4))]);
    // pi_1 and kappa_1 are increasing on a grid, and pi_1 is onto the grid
    // points through its inverse.
    let grid: Vec<Q> = (-40..=80).map(|k| qf(k, 8)).collect();
    for w in grid.windows(2) {
        assert!(pi1(w[0]) < pi1(w[1]));
        assert!(kappa1(w[0]) < kappa1(w[1]));
    }
    let pi1_inv = |y: Q| if y <= q(3) { q(2) * y - q(3) } else { (y + q(3)) / q(2) };
    for &x in &grid {
        assert_eq!(pi1(pi1_inv(x)), x);
        assert_eq!(pi1_inv(pi1(x)), x);
    }
    assert_eq!(pi1(q(1)), q(2));
    assert_eq!(pi1(q(3)), q(3));
    assert_eq!(pi1(q(4)), q(5)); // (sw3) fails for pi_1 and the entry 4
    assert_eq!(kappa1(q(2)), q(2));
    assert_eq!(kappa1(q(3)), q(3));
    assert_eq!(kappa1(q(5)), q(4));
    let corrected = |x: Q| kappa1(pi1(x));
    for &x in &grid {
        if x <= q(3) {
            assert_eq!(corrected(x), (x + q(3)) / q(2));
        } else {
            assert_eq!(corrected(x), x);
        }
    }
    // (2,4) with kappa_1 pi_1 and rho is a switch of (1,3) over D = {1,3}.
    // (sw1)
    assert_eq!(corrected(q(3)), q(3));
    assert_eq!(rho(q(1)), q(1));
    // (sw2)
    assert_eq!(corrected(q(1)), q(2));
    assert_eq!(rho(q(3)), q(4));
    // (sw3)
    assert_eq!(corrected(q(4)), q(4));
    assert_eq!(rho(q(2)), q(2));

    // Not in the text: cog((1,3,5),(2,4,6)) = I_5(v) - I_6(v).
    let lhs3 = cog(&[q(1), q(3), q(5)], &[q(2), q(4), q(6)]);
    let rhs3 = sub(&insert(&v, 3, q(5)), &insert(&v, 3, q(6)));
    assert_eq!(lhs3, rhs3);
    assert!(is_balanced(&lhs3, 3));
    assert_eq!(slice(&lhs3, 3, q(5)), v);
    println!("eg:twin-rule-cogs: formula, mixed tuples, corrected switch    ok");
}

// ---------------------------------------------------------------------------
// eg:generic-slice-replacement
// ---------------------------------------------------------------------------
fn check_move_one_atom() {
    let v = running_vector();
    let z1 = qf(7, 2);
    // tau(D_0) for D_0 = {1,2,3,4} and z = 3 is the open interval (3, 4).
    assert!(q(3) < z1 && z1 < q(4));
    let h = through(vec![(q(2), q(2)), (q(3), z1), (q(4), q(4))]);
    for c in [q(1), q(2), q(4)] {
        assert_eq!(h(c), c);
    }
    let hv = apply(&h, &v);
    assert_eq!(
        hv,
        vec_of(&[
            (1, &[q(1), z1]),
            (-1, &[q(1), q(4)]),
            (-1, &[q(2), z1]),
            (1, &[q(2), q(4)]),
        ])
    );
    let diff = sub(&hv, &v);
    assert_eq!(diff, scale(&cog(&[q(1), q(3)], &[q(2), z1]), -1));
    let w = slice(&v, 2, q(3));
    assert_eq!(diff, sub(&insert(&w, 2, z1), &insert(&w, 2, q(3))));

    // Item (5): the vector u with the atom 3 at the positions 1 and 2.
    let u = vec_of(&[
        (1, &[q(1), q(4)]),
        (-1, &[q(1), q(3)]),
        (1, &[q(2), q(3)]),
        (-1, &[q(2), q(5)]),
        (1, &[q(3), q(5)]),
        (-1, &[q(3), q(4)]),
    ]);
    assert!(is_balanced(&u, 2));
    let w2 = slice(&u, 2, q(3));
    let w1 = slice(&u, 1, q(3));
    assert_eq!(w2, vec_of(&[(1, &[q(2)]), (-1, &[q(1)])]));
    assert_eq!(w1, vec_of(&[(1, &[q(5)]), (-1, &[q(4)])]));
    assert_eq!(w2, scale(&cog(&[q(1)], &[q(2)]), -1));
    assert_eq!(w1, scale(&cog(&[q(4)], &[q(5)]), -1));
    let h5 = through(vec![(q(2), q(2)), (q(3), z1), (q(4), q(4))]);
    for c in [q(1), q(2), q(4), q(5)] {
        assert_eq!(h5(c), c);
    }
    let du = sub(&apply(&h5, &u), &u);
    let by_slices = add(
        &sub(&insert(&w2, 2, z1), &insert(&w2, 2, q(3))),
        &sub(&insert(&w1, 1, z1), &insert(&w1, 1, q(3))),
    );
    assert_eq!(du, by_slices);
    let by_cogs = add(
        &cog(&[q(1), q(3)], &[q(2), z1]),
        &cog(&[q(3), q(4)], &[z1, q(5)]),
    );
    assert_eq!(du, by_cogs);
    println!("eg:generic-slice-replacement: h(v) - v and h(u) - u           ok");
}

fn main() {
    check_fixed_classes();
    check_circular();
    check_support();
    check_slices();
    check_twin_rule_space();
    check_twin_rule_cogs();
    check_move_one_atom();
    println!("All checks of the examples of Chapter 3 passed.");
}
