//! Referee check C (report proof/08-check-C.md).
//!
//! Part A checks the finite computations of Example `eg:fixed-classes-fails`
//! of the draft Chapter 4 (the structure A_1 with a circular order R and a
//! linear order <):
//!   (A1) for every linear order L on {p, a, b, c} with p < a < b < c, the
//!        value phi_p(t(a, b, c)) is 1 if (a, b, c) is in C_L, and 0 otherwise;
//!   (A2) for L = (p, c', b', a'), the four triples (a', b', c'), (p, b', c'),
//!        (p, a', c'), (p, a', b') are not in C_L;
//!   (A3) on n points, for every linear order L and every vector v of a basis
//!        of the space D (restricted to pairs of "high" points), the value
//!        phi_p(v) is the same for all "low" points p.
//!
//! Part B checks the formulas of the coinduction proof that an open subgroup
//! of an extremely amenable group is extremely amenable, in a finite model:
//! G = S_4, H = stabiliser of the point 3, and finite H-sets Y.
//!   (B1) alpha(w, g) = s(w) g s(wg)^{-1} lies in H;
//!   (B2) alpha(w, g1 g2) = alpha(w, g1) alpha(w g1, g2);
//!   (B3) (g . xi)(w) = alpha(w, g) . xi(w g) is a left action on Y^(H\G);
//!   (B4) the map xi -> xi(H) is a bijection from the G-fixed points of
//!        Y^(H\G) onto the H-fixed points of Y;
//!   (B5) the same for the space Map_H(G, Y) of all xi : G -> Y with
//!        xi(g h) = h^{-1} . xi(g), with the action (g . xi)(k) = xi(g^{-1} k).
//!
//! Composition convention: (p q)(x) = p(q(x)), as for automorphisms in the note.
//!
//! Run: cargo run --release --example checkC_topology

use std::collections::HashMap;

// ---------------------------------------------------------------- Part A

/// All permutations of 0..n as vectors.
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

/// rank[x] = position of x in the linear order L given as a sequence.
fn ranks(seq: &[usize]) -> Vec<usize> {
    let mut r = vec![0; seq.len()];
    for (i, &x) in seq.iter().enumerate() {
        r[x] = i;
    }
    r
}

/// (x, y, z) in C_L.
fn in_c(r: &[usize], x: usize, y: usize, z: usize) -> bool {
    let (a, b, c) = (r[x], r[y], r[z]);
    (a < b && b < c) || (b < c && c < a) || (c < a && a < b)
}

/// phi_p(v) for v given as a map from pairs (x, y) with x < y to integers.
fn phi(r: &[usize], p: usize, v: &HashMap<(usize, usize), i64>) -> i64 {
    v.iter()
        .filter(|&(&(x, y), _)| in_c(r, p, x, y))
        .map(|(_, &c)| c)
        .sum()
}

fn t_vec(a: usize, b: usize, c: usize) -> HashMap<(usize, usize), i64> {
    let mut v = HashMap::new();
    *v.entry((b, c)).or_insert(0) += 1;
    *v.entry((a, c)).or_insert(0) -= 1;
    *v.entry((a, b)).or_insert(0) += 1;
    v
}

/// Basis (over Q, as integer vectors) of the kernel of an integer matrix,
/// by Gaussian elimination over the rationals with i128 fractions kept small.
fn kernel_basis(rows: &[Vec<i64>], ncols: usize) -> Vec<Vec<i64>> {
    // Work with f64-free exact arithmetic: use i128 and fraction-free elimination.
    let mut m: Vec<Vec<i128>> = rows.iter().map(|r| r.iter().map(|&x| x as i128).collect()).collect();
    let mut pivots: Vec<usize> = Vec::new();
    let mut row = 0;
    for col in 0..ncols {
        if row >= m.len() {
            break;
        }
        let Some(pr) = (row..m.len()).find(|&i| m[i][col] != 0) else { continue };
        m.swap(row, pr);
        for i in 0..m.len() {
            if i != row && m[i][col] != 0 {
                let (f, g) = (m[i][col], m[row][col]);
                for j in 0..ncols {
                    m[i][j] = m[i][j] * g - m[row][j] * f;
                }
                let gcd = m[i].iter().fold(0i128, |acc, &x| gcd_i(acc, x.abs()));
                if gcd > 1 {
                    for x in m[i].iter_mut() {
                        *x /= gcd;
                    }
                }
            }
        }
        pivots.push(col);
        row += 1;
    }
    let free: Vec<usize> = (0..ncols).filter(|c| !pivots.contains(c)).collect();
    let mut basis = Vec::new();
    for &f in &free {
        // x_f = L (common multiple), solve the pivot variables.
        let lcm = pivots
            .iter()
            .enumerate()
            .fold(1i128, |acc, (i, &pc)| lcm_i(acc, m[i][pc].abs()));
        let mut x = vec![0i128; ncols];
        x[f] = lcm;
        for (i, &pc) in pivots.iter().enumerate() {
            // m[i][pc] * x_pc + m[i][f] * x_f = 0 (other free variables are 0)
            x[pc] = -m[i][f] * lcm / m[i][pc];
        }
        basis.push(x.iter().map(|&y| y as i64).collect());
    }
    basis
}

fn gcd_i(a: i128, b: i128) -> i128 {
    if b == 0 { a } else { gcd_i(b, a % b) }
}
fn lcm_i(a: i128, b: i128) -> i128 {
    if a == 0 || b == 0 { a.max(b) } else { a / gcd_i(a, b) * b }
}

fn part_a() -> bool {
    let mut ok = true;
    // (A1)
    let (p, a, b, c) = (0, 1, 2, 3);
    let mut count = 0;
    for seq in permutations(4) {
        let r = ranks(&seq);
        let lhs = phi(&r, p, &t_vec(a, b, c));
        let rhs = if in_c(&r, a, b, c) { 1 } else { 0 };
        if lhs != rhs {
            ok = false;
            println!("(A1) FAIL for L = {:?}: phi = {}, [abc in C_L] = {}", seq, lhs, rhs);
        }
        count += 1;
    }
    println!("(A1) checked {} linear orders on 4 points: {}", count, if ok { "ok" } else { "FAIL" });

    // (A2): L = (p, c', b', a') with p, a', b', c' = 0, 1, 2, 3.
    let r = ranks(&[0, 3, 2, 1]);
    let triples = [(1, 2, 3), (0, 2, 3), (0, 1, 3), (0, 1, 2)];
    let a2 = triples.iter().all(|&(x, y, z)| !in_c(&r, x, y, z));
    println!("(A2) the four triples are not in C_L: {}", if a2 { "ok" } else { "FAIL" });
    ok &= a2;

    // (A3): n points, low points 0..lo, high points lo..n.
    for &(n, lo) in &[(6usize, 2usize), (7, 3), (7, 2)] {
        let high: Vec<usize> = (lo..n).collect();
        let pairs: Vec<(usize, usize)> = high
            .iter()
            .flat_map(|&x| high.iter().filter(move |&&y| y > x).map(move |&y| (x, y)))
            .collect();
        // D: for every x, sum_{y > x} v(x, y) = sum_{y < x} v(y, x).
        let rows: Vec<Vec<i64>> = high
            .iter()
            .map(|&x| {
                pairs
                    .iter()
                    .map(|&(u, w)| {
                        let mut e = 0;
                        if u == x {
                            e += 1;
                        }
                        if w == x {
                            e -= 1;
                        }
                        e
                    })
                    .collect()
            })
            .collect();
        let basis = kernel_basis(&rows, pairs.len());
        // sanity: basis vectors satisfy the equations
        for bv in &basis {
            for rw in &rows {
                let s: i64 = rw.iter().zip(bv).map(|(x, y)| x * y).sum();
                assert_eq!(s, 0);
            }
        }
        let mut bad = 0;
        let mut checked = 0;
        for seq in permutations(n) {
            let r = ranks(&seq);
            for bv in &basis {
                let v: HashMap<(usize, usize), i64> =
                    pairs.iter().cloned().zip(bv.iter().cloned()).filter(|(_, c)| *c != 0).collect();
                let vals: Vec<i64> = (0..lo).map(|p| phi(&r, p, &v)).collect();
                if vals.iter().any(|&x| x != vals[0]) {
                    bad += 1;
                }
                checked += 1;
            }
        }
        println!(
            "(A3) n = {}, low points = {}, dim D = {}: {} checks, {} failures",
            n,
            lo,
            basis.len(),
            checked,
            bad
        );
        ok &= bad == 0;
    }
    ok
}

// ---------------------------------------------------------------- Part B

type Perm = [usize; 4];

fn compose(p: &Perm, q: &Perm) -> Perm {
    // (p q)(x) = p(q(x))
    let mut r = [0; 4];
    for x in 0..4 {
        r[x] = p[q[x]];
    }
    r
}

fn inverse(p: &Perm) -> Perm {
    let mut r = [0; 4];
    for x in 0..4 {
        r[p[x]] = x;
    }
    r
}

fn part_b() -> bool {
    let mut ok = true;
    let g_all: Vec<Perm> = permutations(4)
        .into_iter()
        .map(|v| [v[0], v[1], v[2], v[3]])
        .collect();
    let id: Perm = [0, 1, 2, 3];
    let in_h = |p: &Perm| p[3] == 3;
    let h_all: Vec<Perm> = g_all.iter().filter(|p| in_h(p)).cloned().collect();
    // Right coset H g is determined by g^{-1}(3): H g = {h g}, and (h g)^{-1}(3) = g^{-1}(h^{-1}(3)) = g^{-1}(3).
    let coset = |g: &Perm| inverse(g)[3];
    // Section s: for each coset label c, a representative with s(H) = id (label of H is 3).
    let mut s: HashMap<usize, Perm> = HashMap::new();
    s.insert(3, id);
    for g in &g_all {
        s.entry(coset(g)).or_insert(*g);
    }
    let cos_labels: Vec<usize> = (0..4).collect();
    let alpha = |w: usize, g: &Perm| -> Perm {
        let sw = s[&w];
        let wg = coset(&compose(&sw, g));
        compose(&compose(&sw, g), &inverse(&s[&wg]))
    };
    let mul_coset = |w: usize, g: &Perm| coset(&compose(&s[&w], g));
    // (B1), (B2)
    let mut b1 = true;
    let mut b2 = true;
    for &w in &cos_labels {
        for g1 in &g_all {
            if !in_h(&alpha(w, g1)) {
                b1 = false;
            }
            for g2 in &g_all {
                let lhs = alpha(w, &compose(g1, g2));
                let rhs = compose(&alpha(w, g1), &alpha(mul_coset(w, g1), g2));
                if lhs != rhs {
                    b2 = false;
                }
            }
        }
    }
    println!("(B1) alpha takes values in H: {}", if b1 { "ok" } else { "FAIL" });
    println!("(B2) cocycle identity: {}", if b2 { "ok" } else { "FAIL" });
    ok &= b1 && b2;

    // H-sets Y: H acts on Y = {0, 1, 2} (natural), or on Y = {0, 1, 2, 3} (natural, 3 fixed),
    // or on Y = {0, 1} by the sign.
    let sign = |p: &Perm| -> usize {
        let mut inv = 0;
        for i in 0..4 {
            for j in (i + 1)..4 {
                if p[i] > p[j] {
                    inv += 1;
                }
            }
        }
        inv % 2
    };
    let ysets: Vec<(&str, usize, Box<dyn Fn(&Perm, usize) -> usize>)> = vec![
        ("natural on {0,1,2}", 3, Box::new(|h: &Perm, y: usize| h[y])),
        ("natural on {0,1,2,3}", 4, Box::new(|h: &Perm, y: usize| h[y])),
        ("sign on {0,1}", 2, Box::new(move |h: &Perm, y: usize| (y + sign(h)) % 2)),
        ("trivial on {0,1}", 2, Box::new(|_h: &Perm, y: usize| y)),
    ];
    for (name, ny, act) in &ysets {
        // check it is an H-action
        for h1 in &h_all {
            for h2 in &h_all {
                for y in 0..*ny {
                    assert_eq!(act(&compose(h1, h2), y), act(h1, act(h2, y)));
                }
            }
        }
        let h_fixed: Vec<usize> = (0..*ny).filter(|&y| h_all.iter().all(|h| act(h, y) == y)).collect();
        // Y^(H\G): xi as array indexed by coset label 0..4.
        let total = ny.pow(4);
        let decode = |mut code: usize| -> [usize; 4] {
            let mut xi = [0; 4];
            for w in 0..4 {
                xi[w] = code % ny;
                code /= ny;
            }
            xi
        };
        let act_xi = |g: &Perm, xi: &[usize; 4]| -> [usize; 4] {
            let mut out = [0; 4];
            for w in 0..4 {
                out[w] = act(&alpha(w, g), xi[mul_coset(w, g)]);
            }
            out
        };
        let mut b3 = true;
        let mut fixed_vals = Vec::new();
        for code in 0..total {
            let xi = decode(code);
            if act_xi(&id, &xi) != xi {
                b3 = false;
            }
            for g1 in &g_all {
                for g2 in &g_all {
                    if act_xi(g1, &act_xi(g2, &xi)) != act_xi(&compose(g1, g2), &xi) {
                        b3 = false;
                    }
                }
            }
            if g_all.iter().all(|g| act_xi(g, &xi) == xi) {
                fixed_vals.push(xi[3]);
            }
        }
        fixed_vals.sort();
        let b4 = fixed_vals == h_fixed;
        // Map_H(G, Y): xi determined by values on left coset representatives r_c
        // (g H determined by g(3)); xi(r h) = h^{-1} . xi(r).
        let mut lrep: HashMap<usize, Perm> = HashMap::new();
        lrep.insert(3, id);
        for g in &g_all {
            lrep.entry(g[3]).or_insert(*g);
        }
        let eval = |vals: &[usize; 4], k: &Perm| -> usize {
            let r = lrep[&k[3]];
            let h = compose(&inverse(&r), k); // k = r h
            assert!(in_h(&h));
            act(&inverse(&h), vals[k[3]])
        };
        let mut b5_fixed = Vec::new();
        for code in 0..total {
            let vals = decode(code);
            // G-fixed: xi(g^{-1} k) = xi(k) for all g, k
            let fixed = g_all
                .iter()
                .all(|g| g_all.iter().all(|k| eval(&vals, &compose(&inverse(g), k)) == eval(&vals, k)));
            if fixed {
                b5_fixed.push(eval(&vals, &id));
            }
        }
        b5_fixed.sort();
        let b5 = b5_fixed == h_fixed;
        println!(
            "Y = {}: (B3) action {}, (B4) fixed points {:?} vs H-fixed {:?}: {}, (B5) {:?}: {}",
            name,
            if b3 { "ok" } else { "FAIL" },
            fixed_vals,
            h_fixed,
            if b4 { "ok" } else { "FAIL" },
            b5_fixed,
            if b5 { "ok" } else { "FAIL" }
        );
        ok &= b3 && b4 && b5;
    }
    ok
}

fn main() {
    let a = part_a();
    let b = part_b();
    println!("Part A: {}", if a { "all checks passed" } else { "FAILURES" });
    println!("Part B: {}", if b { "all checks passed" } else { "FAILURES" });
}
