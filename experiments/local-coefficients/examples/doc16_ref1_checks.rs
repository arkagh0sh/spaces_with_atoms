// doc16_ref1_checks.rs: independent checks of referee 1 for the document
// ramsey-least-supports.tex (report: proof/16-document-check-1.md).
//
// The program uses only the standard library. It checks, by exhaustive
// finite computations, the numerical claims of the new material:
//   (1) the identity (eq:circular-identity) of eg:circular-subspace (3);
//   (2) the colouring of eg:ramsey-class (2);
//   (3) lem:orbit-count-ord and the numbers 7, 25, 41, 129;
//   (4) eg:evans: the 25 vectors Omega_S(p) span the sum-zero vectors of F^7;
//   (5) eg:local-closure-pairs: a finite form of "W-hat is a subset of W";
//   (6) the vector identities of eg:local-closure-pairs, eg:extraction,
//       eg:lifting, eg:reconstruction, eg:fixed-classes,
//       eg:twin-rule-cogs, eg:generic-slice-replacement;
//   (7) the decomposition of the clique vector of eg:reducts into squares;
//   (8) rmk:orbit-count-ord: the leading coefficient.
//
// Run: cargo run --release --example doc16_ref1_checks

use std::collections::BTreeMap;

// ---------- small tools ----------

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

/// rank[x] = position of x in the linear order L. Then x L y iff rank[x] < rank[y].
fn in_circular(rank: &[usize], a: usize, b: usize, c: usize) -> bool {
    let l = |x: usize, y: usize| rank[x] < rank[y];
    (l(a, b) && l(b, c)) || (l(b, c) && l(c, a)) || (l(c, a) && l(a, b))
}

fn binom(n: u64, k: u64) -> u64 {
    if k > n {
        return 0;
    }
    let mut r: u64 = 1;
    for i in 0..k {
        r = r * (n - i) / (i + 1);
    }
    r
}

/// Rank of a matrix over F_p (rows are vectors).
fn rank_mod(rows: &[Vec<i64>], p: i64) -> usize {
    let mut m: Vec<Vec<i64>> = rows
        .iter()
        .map(|r| r.iter().map(|x| ((x % p) + p) % p).collect())
        .collect();
    if m.is_empty() {
        return 0;
    }
    let cols = m[0].len();
    let mut rank = 0;
    for c in 0..cols {
        let mut piv = None;
        for r in rank..m.len() {
            if m[r][c] != 0 {
                piv = Some(r);
                break;
            }
        }
        let Some(pr) = piv else { continue };
        m.swap(rank, pr);
        let inv = mod_inv(m[rank][c], p);
        for x in m[rank].iter_mut() {
            *x = *x * inv % p;
        }
        for r in 0..m.len() {
            if r != rank && m[r][c] != 0 {
                let f = m[r][c];
                for k in 0..cols {
                    m[r][k] = ((m[r][k] - f * m[rank][k]) % p + p) % p;
                }
            }
        }
        rank += 1;
    }
    rank
}

fn mod_inv(a: i64, p: i64) -> i64 {
    let mut r = 1;
    let mut b = ((a % p) + p) % p;
    let mut e = p - 2;
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % p;
        }
        b = b * b % p;
        e >>= 1;
    }
    r
}

// A vector of Lin Q^2 with rational entries, written with numerators over 2:
// the point 7/2 is stored as 7, the point 3 as 6.
type Vector = BTreeMap<(i64, i64), i64>;

fn vec_of(terms: &[(i64, (i64, i64))]) -> Vector {
    let mut v = Vector::new();
    for &(c, t) in terms {
        *v.entry((2 * t.0, 2 * t.1)).or_insert(0) += c;
    }
    v.retain(|_, c| *c != 0);
    v
}

fn vec_of_half(terms: &[(i64, (i64, i64))]) -> Vector {
    let mut v = Vector::new();
    for &(c, t) in terms {
        *v.entry(t).or_insert(0) += c;
    }
    v.retain(|_, c| *c != 0);
    v
}

fn add(a: &Vector, b: &Vector, s: i64) -> Vector {
    let mut v = a.clone();
    for (k, c) in b {
        *v.entry(*k).or_insert(0) += s * c;
    }
    v.retain(|_, c| *c != 0);
    v
}

/// Apply a map of points (given on doubled numerators) to a vector.
fn apply(v: &Vector, f: &dyn Fn(i64) -> i64) -> Vector {
    let mut w = Vector::new();
    for (&(x, y), &c) in v {
        let (x2, y2) = (f(x), f(y));
        assert!(x2 < y2, "the map must preserve the order on the atoms");
        *w.entry((x2, y2)).or_insert(0) += c;
    }
    w.retain(|_, c| *c != 0);
    w
}

/// cog((a1, a2), (b1, b2)) = (a1,a2) - (b1,a2) - (a1,b2) + (b1,b2), on doubled numerators.
fn cog2(a: (i64, i64), b: (i64, i64)) -> Vector {
    vec_of_half(&[
        (1, (a.0, a.1)),
        (-1, (b.0, a.1)),
        (-1, (a.0, b.1)),
        (1, (b.0, b.1)),
    ])
}

fn r_sum(v: &Vector, x: i64) -> i64 {
    v.iter().filter(|(k, _)| k.0 == x).map(|(_, c)| *c).sum()
}
fn s_sum(v: &Vector, x: i64) -> i64 {
    v.iter().filter(|(k, _)| k.1 == x).map(|(_, c)| *c).sum()
}

// ---------- the checks ----------

fn check_circular_identity() {
    // points p = 0, a = 1, b = 2, c = 3; all 24 linear orders L
    for rank in permutations(4) {
        let i = |x: usize, y: usize, z: usize| in_circular(&rank, x, y, z) as i64;
        // the formula [(x,y,z) in R] = s(x,y) + s(y,z) - s(x,z)
        let s = |x: usize, y: usize| (rank[x] < rank[y]) as i64;
        for x in 0..4 {
            for y in 0..4 {
                for z in 0..4 {
                    if x != y && y != z && x != z {
                        assert_eq!(i(x, y, z), s(x, y) + s(y, z) - s(x, z));
                    }
                }
            }
        }
        // (eq:circular-identity)
        assert_eq!(i(0, 2, 3) - i(0, 1, 3) + i(0, 1, 2), i(1, 2, 3));
        // the form used in item (4): p, q, a, b in place of p, a, b, c
        assert_eq!(i(0, 2, 3) - i(1, 2, 3), i(0, 1, 3) - i(0, 1, 2));
    }
    println!("(1) eq:circular-identity for the 24 linear orders: ok");
}

fn check_ramsey_class_example() {
    // L: 0 L 2 L 1 L 3, so rank = [0, 2, 1, 3]
    let rank_l = vec![0usize, 2, 1, 3];
    assert!(in_circular(&rank_l, 0, 1, 3));
    assert!(!in_circular(&rank_l, 0, 1, 2));
    // For every linear order M on {0,1,2,3} with (0,1,2) not in C_M and
    // (0,1,3) in C_M, the colouring chi({a,b}) = [a M b] (a < b) is not constant.
    let mut count = 0;
    for rank in permutations(4) {
        let t012 = in_circular(&rank, 0, 1, 2);
        let t013 = in_circular(&rank, 0, 1, 3);
        let mut colours = Vec::new();
        for a in 0..4 {
            for b in (a + 1)..4 {
                colours.push(rank[a] < rank[b]);
            }
        }
        let constant = colours.iter().all(|c| *c == colours[0]);
        if constant {
            // M agrees with < or with the reverse order: both triples in, or both out
            assert_eq!(t012, t013);
        }
        if !t012 && t013 {
            assert!(!constant);
            count += 1;
        }
    }
    println!(
        "(2) eg:ramsey-class (2): {} of 24 orders M give the two triples of D; chi is never constant: ok",
        count
    );
}

/// Brute-force count of the orbits of Aut(Ord/S) on increasing d-tuples.
/// Model: the points 0, 1, ..., with S = the points congruent to d modulo (d+1),
/// so that each of the n + 1 open cells has d points. An orbit is determined
/// by the sequence of cells (lem:orbit-count-ord, Step 1); the model has
/// enough points to realise every possible sequence (Step 2).
fn orbit_count_ord_bruteforce(n: usize, d: usize) -> u64 {
    let total = n * (d + 1) + d; // points 0..total
    let cell = |x: usize| -> usize {
        // cells are numbered 1..2n+1 as in conv:cells
        let block = x / (d + 1);
        let pos = x % (d + 1);
        if pos == d && block < n {
            2 * (block + 1)
        } else {
            2 * block + 1
        }
    };
    let mut seen = std::collections::BTreeSet::new();
    let mut idx: Vec<usize> = (0..d).collect();
    if d > total {
        return 0;
    }
    loop {
        let key: Vec<usize> = idx.iter().map(|&x| cell(x)).collect();
        seen.insert(key);
        // next combination
        let mut i = d;
        loop {
            if i == 0 {
                return seen.len() as u64;
            }
            i -= 1;
            if idx[i] != i + total - d {
                break;
            }
            if i == 0 {
                return seen.len() as u64;
            }
        }
        idx[i] += 1;
        for j in (i + 1)..d {
            idx[j] = idx[j - 1] + 1;
        }
    }
}

fn orbit_count_ord_formula(n: u64, d: u64) -> u64 {
    (0..=d).map(|j| binom(n, j) * binom(n + d - j, d - j)).sum()
}

fn check_orbit_counts() {
    for n in 0..=5usize {
        for d in 0..=4usize {
            let brute = if d == 0 { 1 } else { orbit_count_ord_bruteforce(n, d) };
            assert_eq!(brute, orbit_count_ord_formula(n as u64, d as u64), "n={n} d={d}");
        }
    }
    assert_eq!(orbit_count_ord_formula(3, 1), 7);
    assert_eq!(orbit_count_ord_formula(3, 2), 25);
    assert_eq!(orbit_count_ord_formula(4, 2), 41);
    assert_eq!(orbit_count_ord_formula(4, 3), 129);
    for n in 0..10u64 {
        assert_eq!(orbit_count_ord_formula(n, 1), 2 * n + 1);
    }
    // rmk:orbit-count-ord: d! * (leading coefficient) = sum_j binom(d, j) = 2^d
    for d in 0..12u64 {
        assert_eq!((0..=d).map(|j| binom(d, j)).sum::<u64>(), 1 << d);
    }
    println!("(3) lem:orbit-count-ord for n <= 5, d <= 4; N_1 = 7, N_2 = 25 (n = 3); N_2 = 41, N_3 = 129 (n = 4): ok");
}

fn check_evans_example() {
    // the 25 orbits on pairs for n = 3: non-decreasing pairs (i, i') of cells
    // 1..7 in which no even cell occurs twice
    let mut rows: Vec<Vec<i64>> = Vec::new();
    for i in 1..=7usize {
        for j in i..=7usize {
            if i == j && i % 2 == 0 {
                continue;
            }
            let mut v = vec![0i64; 7];
            v[i - 1] += 1;
            v[j - 1] -= 1;
            rows.push(v);
        }
    }
    assert_eq!(rows.len(), 25);
    let u = vec![0i64, 3, 0, -1, 0, -2, 0];
    for p in [2i64, 3, 5, 7, 1_000_003] {
        let r = rank_mod(&rows, p);
        assert_eq!(r, 6);
        let mut with_u = rows.clone();
        with_u.push(u.clone());
        assert_eq!(rank_mod(&with_u, p), 6);
        // a vector with sum 1 is not in the span
        let mut with_e = rows.clone();
        with_e.push(vec![1, 0, 0, 0, 0, 0, 0]);
        assert_eq!(rank_mod(&with_e, p), 7);
    }
    println!("(4) eg:evans: 25 vectors, rank 6, Omega_S(u) in the span (p = 2, 3, 5, 7, 1000003): ok");
}

fn check_local_closure_pairs() {
    // Finite form of eg:local-closure-pairs on the points 0, ..., n-1:
    // the span of the vectors t(a,b,c) with a < b < c contains every vector v
    // with atoms in {1, ..., n-1} and r_x(v) = s_x(v) for all x (take p = 0).
    for n in [5usize, 6, 7] {
        let pairs: Vec<(usize, usize)> = (0..n)
            .flat_map(|a| ((a + 1)..n).map(move |b| (a, b)))
            .collect();
        let pos = |a: usize, b: usize| pairs.iter().position(|p| *p == (a, b)).unwrap();
        let mut ts: Vec<Vec<i64>> = Vec::new();
        for a in 0..n {
            for b in (a + 1)..n {
                for c in (b + 1)..n {
                    let mut v = vec![0i64; pairs.len()];
                    v[pos(b, c)] += 1;
                    v[pos(a, c)] -= 1;
                    v[pos(a, b)] += 1;
                    ts.push(v);
                }
            }
        }
        // the conditions r_x = s_x, x = 0..n-1, and "no atom 0"
        // dimension of {v on pairs of {1..n-1} : r_x = s_x for all x}
        let m = n - 1;
        let inner: Vec<(usize, usize)> = pairs.iter().cloned().filter(|p| p.0 >= 1).collect();
        let mut conds: Vec<Vec<i64>> = Vec::new();
        for x in 1..n {
            let mut row = vec![0i64; inner.len()];
            for (k, &(a, b)) in inner.iter().enumerate() {
                if a == x {
                    row[k] += 1;
                }
                if b == x {
                    row[k] -= 1;
                }
            }
            conds.push(row);
        }
        for p in [2i64, 3, 5] {
            let dim_d = inner.len() - rank_mod(&conds, p);
            // span of the t(a,b,c) with a >= 1 lies in this space; compare dimensions
            let ts_inner: Vec<Vec<i64>> = ts
                .iter()
                .filter(|v| pairs.iter().enumerate().all(|(k, q)| q.0 >= 1 || v[k] == 0))
                .map(|v| {
                    pairs
                        .iter()
                        .enumerate()
                        .filter(|(_, q)| q.0 >= 1)
                        .map(|(k, _)| v[k])
                        .collect()
                })
                .collect();
            let dim_inner_span = rank_mod(&ts_inner, p);
            assert!(dim_inner_span <= dim_d);
            // (all t)-span intersected with vectors without the atom 0 has
            // dimension rank(ts) + #inner - rank(ts + unit vectors of inner pairs)
            let mut both = ts.clone();
            for (k, q) in pairs.iter().enumerate() {
                if q.0 >= 1 {
                    let mut e = vec![0i64; pairs.len()];
                    e[k] = 1;
                    both.push(e);
                }
            }
            let dim_meet = rank_mod(&ts, p) + inner.len() - rank_mod(&both, p);
            assert_eq!(dim_meet, dim_d, "n={n} p={p}");
            let _ = m;
        }
    }
    println!("(5) eg:local-closure-pairs, finite form for n = 5, 6, 7 over F_2, F_3, F_5: ok");
}

fn check_vector_identities() {
    let v = vec_of(&[(1, (1, 3)), (-1, (1, 4)), (-1, (2, 3)), (1, (2, 4))]);
    let t = |a: i64, b: i64, c: i64| vec_of(&[(1, (b, c)), (-1, (a, c)), (1, (a, b))]);
    // eg:local-closure-pairs: v = t(1,3,4) - t(2,3,4), r_x = s_x = 0
    assert_eq!(v, add(&t(1, 3, 4), &t(2, 3, 4), -1));
    for x in [2, 4, 6, 8] {
        assert_eq!(r_sum(&v, x), 0);
        assert_eq!(s_sum(&v, x), 0);
    }
    // local coefficients of t(a,b,c): (0,0), (1,1), (0,0)
    let tt = t(1, 2, 3);
    assert_eq!((r_sum(&tt, 2), s_sum(&tt, 2)), (0, 0));
    assert_eq!((r_sum(&tt, 4), s_sum(&tt, 4)), (1, 1));
    assert_eq!((r_sum(&tt, 6), s_sum(&tt, 6)), (0, 0));

    // eg:extraction: w0 = (1,3) - (1,5); pi_1: 1 -> 2; pi_2: 3 -> 4
    let w0 = vec_of(&[(1, (1, 3)), (-1, (1, 5))]);
    let pi1 = |x: i64| if x == 2 { 4 } else { x };
    let pi2 = |x: i64| if x == 6 { 8 } else { x };
    let step1 = add(&w0, &apply(&w0, &pi1), -1);
    assert_eq!(
        step1,
        vec_of(&[(1, (1, 3)), (-1, (1, 5)), (-1, (2, 3)), (1, (2, 5))])
    );
    let p_w0 = add(&step1, &apply(&step1, &pi2), -1);
    assert_eq!(p_w0, v);
    assert_eq!(p_w0, cog2((2, 6), (4, 8)));

    // eg:lifting: g fixes 1, 2, 3 and maps 4 to 5
    let g = |x: i64| if x == 8 { 10 } else { x };
    let w_prime = apply(&p_w0, &g);
    assert_eq!(w_prime, cog2((2, 6), (4, 10)));
    assert_eq!(
        w_prime,
        vec_of(&[(1, (1, 3)), (-1, (1, 5)), (-1, (2, 3)), (1, (2, 5))])
    );

    // eg:reconstruction: u = (1,3) - (1,4) - (2,3) + (2,5)
    let u = vec_of(&[(1, (1, 3)), (-1, (1, 4)), (-1, (2, 3)), (1, (2, 5))]);
    assert_eq!((r_sum(&u, 2), r_sum(&u, 4)), (0, 0));
    assert_eq!((s_sum(&u, 6), s_sum(&u, 8), s_sum(&u, 10)), (0, -1, 1));
    let minus_w0 = add(&Vector::new(), &w0, -1);
    assert_eq!(s_sum(&minus_w0, 10), 1);
    let pi = |x: i64| if x == 10 { 8 } else { x }; // fixes 1, 3; 5 -> 4
    let w1 = add(&minus_w0, &apply(&minus_w0, &pi), -1);
    assert_eq!(w1, vec_of(&[(1, (1, 5)), (-1, (1, 4))]));
    assert_eq!(add(&u, &w1, -1), cog2((2, 6), (4, 10)));

    // eg:fixed-classes: rho_1 fixes 1, 2, 3, maps 4 to 5; rho_2 fixes 1, 2, maps 3 to 4, 4 to 5
    let rho1 = |x: i64| if x == 8 { 10 } else { x };
    let rho2 = |x: i64| match x {
        6 => 8,
        8 => 10,
        _ => x,
    };
    assert_eq!(add(&apply(&v, &rho1), &apply(&v, &rho2), -1), v);

    // eg:twin-rule-cogs (2): cog((1,3),(2,4)) = I_3((1)-(2)) - I_4((1)-(2)) = v
    assert_eq!(cog2((2, 6), (4, 8)), v);
    // (3): pi_1(x) = (x+3)/2 for x <= 3, 2x - 3 for x >= 3; kappa_1 fixes x <= 3,
    // maps x to (x+3)/2 for x >= 3; on doubled numerators X = 2x:
    // pi_1: X -> (X + 6)/2 (X <= 6), 2X - 6 (X >= 6); kappa_1: X -> (X + 6)/2 (X >= 6)
    let pi1d = |x: i64| if x <= 6 { (x + 6) / 2 } else { 2 * x - 6 };
    let kappa = |x: i64| if x <= 6 { x } else { (x + 6) / 2 };
    assert_eq!(pi1d(2), 4); // 1 -> 2
    assert_eq!(pi1d(6), 6); // fixes 3
    assert_eq!(pi1d(8), 10); // 4 -> 5
    assert_eq!(kappa(10), 8); // 5 -> 4
    for x in [6i64, 8, 10, 14, 20] {
        assert_eq!(kappa(pi1d(x)), x); // kappa_1 pi_1 fixes every x >= 3
    }
    assert_eq!(kappa(pi1d(2)), 4); // kappa_1 pi_1 maps 1 to 2

    // eg:generic-slice-replacement (2), (3): h fixes 1, 2, 4 and maps 3 to 7/2
    let h = |x: i64| if x == 6 { 7 } else { x };
    let hv = apply(&v, &h);
    let diff = add(&hv, &v, -1);
    assert_eq!(diff, add(&Vector::new(), &cog2((2, 6), (4, 7)), -1));
    // (5): u2 = (1,4) - (1,3) + (2,3) - (2,5) + (3,5) - (3,4)
    let u2 = vec_of(&[
        (1, (1, 4)),
        (-1, (1, 3)),
        (1, (2, 3)),
        (-1, (2, 5)),
        (1, (3, 5)),
        (-1, (3, 4)),
    ]);
    for x in [2, 4, 6, 8, 10] {
        assert_eq!(r_sum(&u2, x), 0);
        assert_eq!(s_sum(&u2, x), 0);
    }
    let hu = apply(&u2, &h);
    let d2 = add(&hu, &u2, -1);
    let expect = add(&cog2((2, 6), (4, 7)), &cog2((6, 8), (7, 10)), 1);
    assert_eq!(d2, expect);
    println!("(6) vector identities of the examples of Chapters 1, 2 and 3: ok");
}

fn check_reducts_decomposition() {
    // points y1..y4 = 0..3 (pairwise adjacent), s = 4, t = 5.
    // s is adjacent to y2, y4, t; t is adjacent to y1, y3, s.
    let mut adj = [[false; 6]; 6];
    let mut set = |a: usize, b: usize| {
        adj[a][b] = true;
        adj[b][a] = true;
    };
    for a in 0..4 {
        for b in (a + 1)..4 {
            set(a, b);
        }
    }
    set(4, 1);
    set(4, 3);
    set(4, 5);
    set(5, 0);
    set(5, 2);
    let is_square = |x: [usize; 4]| {
        adj[x[0]][x[1]]
            && adj[x[1]][x[2]]
            && adj[x[2]][x[3]]
            && adj[x[3]][x[0]]
            && !adj[x[0]][x[2]]
            && !adj[x[1]][x[3]]
    };
    type V = BTreeMap<(usize, usize), i64>;
    let gamma = |x: [usize; 4]| -> V {
        let mut v = V::new();
        let e = |a: usize, b: usize| (a.min(b), a.max(b));
        *v.entry(e(x[0], x[1])).or_insert(0) += 1;
        *v.entry(e(x[1], x[2])).or_insert(0) -= 1;
        *v.entry(e(x[2], x[3])).or_insert(0) += 1;
        *v.entry(e(x[3], x[0])).or_insert(0) -= 1;
        v
    };
    let squares = [[0, 1, 4, 5], [2, 1, 4, 5], [2, 3, 4, 5], [0, 3, 4, 5]];
    let signs = [1i64, -1, 1, -1];
    let mut total = V::new();
    for (sq, sg) in squares.iter().zip(signs.iter()) {
        assert!(is_square(*sq));
        for (k, c) in gamma(*sq) {
            *total.entry(k).or_insert(0) += sg * c;
        }
    }
    total.retain(|_, c| *c != 0);
    assert!(!is_square([0, 1, 2, 3]));
    let mut clique = gamma([0, 1, 2, 3]);
    clique.retain(|_, c| *c != 0);
    assert_eq!(total, clique);
    println!("(7) eg:reducts: the clique vector is a combination of four squares: ok");
}

fn main() {
    check_circular_identity();
    check_ramsey_class_example();
    check_orbit_counts();
    check_evans_example();
    check_local_closure_pairs();
    check_vector_identities();
    check_reducts_decomposition();
    println!("All checks of referee 1 passed.");
}
