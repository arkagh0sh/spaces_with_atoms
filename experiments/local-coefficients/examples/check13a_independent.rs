//! Independent checks for the referee report proof/13a-eppa-method-check.md.
//! Written without reading the code of eppa13a_checks.rs.
//!
//! P1. Proposition 5.1 of 13a: coarse and refined local coefficients in the
//!     random graph, computed from canonical forms of pairs (a, b) and (a, b-bar).
//! P2. Examples 3.7 and 5.13 of 13a: the functional phi on the cycle space of
//!     finite two-graphs over F_2 (apex independence on a spanning set, cone
//!     identity, local coefficients of boundaries of triangles).
//! P3. Groups of Example 3.6 and Section 5.6: odd-order groups x -> a x + b
//!     (a a non-zero square) of F_q, q = 3 mod 4, regular on 2-subsets; AGL(1, 2^k)
//!     sharply 2-transitive; averaging over F_2.
//! P4. Lemma 5.5 of 13a (extraction for injective tuples) for the pure set.
//! P5. Symmetrised cogs (Lemma 5.7 of 13a): R_tau R_sigma = R_(sigma tau),
//!     S_lambda is symmetric, and sum_sigma T_sigma(lambda cog) = S_lambda.
//! P6. Finite analogues of Lemma 3.1 / Example 3.6: v in J(v) over F_p for
//!     Sym(n) acting on injective pairs and on 2-sets.
//!
//! Run: cargo run --release --example check13a_independent

use std::collections::{BTreeMap, BTreeSet};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D) >> 11
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn perms(n: usize) -> Vec<Vec<usize>> {
    // all permutations of 0..n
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

// ------------------------------------------------------------------ P1

struct G {
    adj: Vec<Vec<bool>>,
}
impl G {
    fn new(n: usize) -> G {
        G { adj: vec![vec![false; n]; n] }
    }
    fn edge(&mut self, x: usize, y: usize) {
        self.adj[x][y] = true;
        self.adj[y][x] = true;
    }
    fn is_path3(&self, a: &[usize]) -> bool {
        let e = (self.adj[a[0]][a[1]] as u32) + (self.adj[a[0]][a[2]] as u32) + (self.adj[a[1]][a[2]] as u32);
        e == 2
    }
}

/// Canonical label of (graph on the set a, the subset b), up to isomorphism.
fn coarse_label(g: &G, a: &[usize], b: &BTreeSet<usize>) -> Vec<u8> {
    let n = a.len();
    let mut best: Option<Vec<u8>> = None;
    for p in perms(n) {
        // p[i] = index into a of the i-th vertex of the relabelled structure
        let mut lab = Vec::new();
        for i in 0..n {
            lab.push(b.contains(&a[p[i]]) as u8);
        }
        for i in 0..n {
            for j in (i + 1)..n {
                lab.push(g.adj[a[p[i]]][a[p[j]]] as u8);
            }
        }
        if best.as_ref().map_or(true, |bb| lab < *bb) {
            best = Some(lab);
        }
    }
    best.unwrap()
}

/// Canonical label of (graph on a, enumerated tuple bbar), up to isomorphism
/// fixing the enumeration.
fn refined_label(g: &G, a: &[usize], bbar: &[usize]) -> Vec<u8> {
    let rest: Vec<usize> = a.iter().copied().filter(|x| !bbar.contains(x)).collect();
    let mut best: Option<Vec<u8>> = None;
    for p in perms(rest.len()) {
        let mut order: Vec<usize> = bbar.to_vec();
        for i in 0..rest.len() {
            order.push(rest[p[i]]);
        }
        let mut lab = vec![bbar.len() as u8];
        for i in 0..order.len() {
            for j in (i + 1)..order.len() {
                lab.push(g.adj[order[i]][order[j]] as u8);
            }
        }
        if best.as_ref().map_or(true, |bb| lab < *bb) {
            best = Some(lab);
        }
    }
    best.unwrap()
}

type Vec3 = BTreeMap<[usize; 3], i64>;

fn coarse_coeff(g: &G, v: &Vec3, b: &BTreeSet<usize>) -> BTreeMap<Vec<u8>, i64> {
    let mut out: BTreeMap<Vec<u8>, i64> = BTreeMap::new();
    for (a, &c) in v {
        if b.iter().all(|x| a.contains(x)) {
            *out.entry(coarse_label(g, a, b)).or_insert(0) += c;
        }
    }
    out.retain(|_, c| *c != 0);
    out
}

fn refined_coeff(g: &G, v: &Vec3, bbar: &[usize]) -> BTreeMap<Vec<u8>, i64> {
    let mut out: BTreeMap<Vec<u8>, i64> = BTreeMap::new();
    for (a, &c) in v {
        if bbar.iter().all(|x| a.contains(x)) {
            *out.entry(refined_label(g, a, bbar)).or_insert(0) += c;
        }
    }
    out.retain(|_, c| *c != 0);
    out
}

/// alpha_v(p, q): sum over 3-sets {p, q, x} in Q_3 with centre p.
fn alpha(g: &G, v: &Vec3, p: usize, q: usize) -> i64 {
    let mut s = 0;
    for (a, &c) in v {
        if a.contains(&p) && a.contains(&q) && g.is_path3(a) {
            let x = *a.iter().find(|&&x| x != p && x != q).unwrap();
            if g.adj[p][x] && !g.adj[q][x] {
                s += c;
            }
        }
    }
    s
}

fn s3(a: usize, b: usize, c: usize) -> [usize; 3] {
    let mut t = [a, b, c];
    t.sort();
    t
}

fn p1() -> bool {
    let mut ok = true;
    // Window: y0,y1,y2 = 0,1,2 (triangle); z_i = 3+i adjacent to y_i only.
    // w1 on 6..=10: y = 6 adjacent to q,x,r,s = 7,8,9,10 (pairwise non-adjacent).
    let n = 11;
    let mut g = G::new(n);
    g.edge(0, 1);
    g.edge(1, 2);
    g.edge(0, 2);
    for i in 0..3 {
        g.edge(i, 3 + i);
    }
    for t in 7..=10 {
        g.edge(6, t);
    }
    let mut v: Vec3 = BTreeMap::new();
    for i in 0..3 {
        let (yi, yn, yp, zi) = (i, (i + 1) % 3, (i + 2) % 3, 3 + i);
        *v.entry(s3(yi, yn, zi)).or_insert(0) += 1;
        *v.entry(s3(yi, yp, zi)).or_insert(0) -= 1;
    }
    for a in v.keys() {
        ok &= g.is_path3(a);
    }
    let mut w1: Vec3 = BTreeMap::new();
    w1.insert(s3(6, 7, 8), 1);
    w1.insert(s3(6, 9, 10), 1);
    w1.insert(s3(6, 7, 9), -1);
    w1.insert(s3(6, 8, 10), -1);
    for a in w1.keys() {
        ok &= g.is_path3(a);
    }
    // w1 in W: alpha_w1(p, q) = 0 for all ordered adjacent pairs.
    let mut w1_in_w = true;
    for p in 0..n {
        for q in 0..n {
            if p != q && g.adj[p][q] && alpha(&g, &w1, p, q) != 0 {
                w1_in_w = false;
            }
        }
    }
    ok &= w1_in_w;
    // E^c at a non-edge contains a vector with non-zero Q_3 coordinate: w1 at {7, 8}.
    let b78: BTreeSet<usize> = [7, 8].into_iter().collect();
    let c78 = coarse_coeff(&g, &w1, &b78);
    ok &= c78.len() == 1 && c78.values().all(|&c| c == 1);
    // v: coarse coefficients at all points, all edges and the empty set vanish.
    let mut bad = Vec::new();
    let pts: Vec<usize> = (0..6).collect();
    let empty: BTreeSet<usize> = BTreeSet::new();
    if !coarse_coeff(&g, &v, &empty).is_empty() {
        bad.push("empty".to_string());
    }
    for &x in &pts {
        let b: BTreeSet<usize> = [x].into_iter().collect();
        if !coarse_coeff(&g, &v, &b).is_empty() {
            bad.push(format!("point {}", x));
        }
    }
    let mut nonedge_nonzero = 0;
    for &x in &pts {
        for &y in &pts {
            if x < y {
                let b: BTreeSet<usize> = [x, y].into_iter().collect();
                let c = coarse_coeff(&g, &v, &b);
                if g.adj[x][y] {
                    if !c.is_empty() {
                        bad.push(format!("edge {{{},{}}}", x, y));
                    }
                } else if !c.is_empty() {
                    nonedge_nonzero += 1;
                }
            }
        }
    }
    ok &= bad.is_empty();
    // v not in W, and refined coefficient at the enumerated edge (0,1) is (1,-1).
    let a01 = alpha(&g, &v, 0, 1);
    let a10 = alpha(&g, &v, 1, 0);
    ok &= a01 == 1 && a10 == -1;
    let r01 = refined_coeff(&g, &v, &[0, 1]);
    let mut rv: Vec<i64> = r01.values().copied().collect();
    rv.sort();
    ok &= rv == vec![-1, 1];
    // the coarse orbit merges the two centres; the refined orbit separates them.
    let lab_p = coarse_label(&g, &[0, 1, 3], &[0, 1].into_iter().collect());
    let lab_q = coarse_label(&g, &[0, 1, 4], &[0, 1].into_iter().collect());
    let rlab_p = refined_label(&g, &[0, 1, 3], &[0, 1]);
    let rlab_q = refined_label(&g, &[0, 1, 4], &[0, 1]);
    ok &= lab_p == lab_q && rlab_p != rlab_q;
    println!(
        "P1. v in Lin Q_3: true; w1 in W: {}; coarse w1 at non-edge {{7,8}}: {:?}; \
         bad coarse coefficients of v at points/edges/empty: {:?}; non-edges with non-zero coefficient: {}; \
         alpha(0,1) = {}, alpha(1,0) = {}; refined at (0,1): {:?}; coarse labels merge: {}, refined labels differ: {}",
        w1_in_w, c78.values().collect::<Vec<_>>(), bad, nonedge_nonzero, a01, a10, rv,
        lab_p == lab_q, rlab_p != rlab_q
    );
    ok
}

// ------------------------------------------------------------------ P2

fn p2() -> bool {
    let mut rng = Rng(0x9e3779b97f4a7c15);
    let mut ok = true;
    let mut ntests = 0;
    for &n in &[7usize, 9, 10] {
        for _rep in 0..15 {
            // random graph e, two-graph R = triples with an odd number of edges
            let mut e = vec![vec![0u8; n]; n];
            for i in 0..n {
                for j in (i + 1)..n {
                    let b = (rng.below(2)) as u8;
                    e[i][j] = b;
                    e[j][i] = b;
                }
            }
            let r = |x: usize, y: usize, z: usize| -> u8 { (e[x][y] + e[x][z] + e[y][z]) % 2 };
            // two-graph condition
            for a in 0..n {
                for b in (a + 1)..n {
                    for c in (b + 1)..n {
                        for d in (c + 1)..n {
                            if (r(a, b, c) + r(a, b, d) + r(a, c, d) + r(b, c, d)) % 2 != 0 {
                                ok = false;
                            }
                        }
                    }
                }
            }
            // phi_o(z) = sum over 2-sets e in supp z with o not in e of [e + o in R]
            let phi = |z: &BTreeSet<(usize, usize)>, o: usize| -> u8 {
                let mut s = 0u8;
                for &(x, y) in z {
                    if x != o && y != o {
                        s ^= r(x, y, o);
                    }
                }
                s
            };
            let bd3 = |x: usize, y: usize, w: usize| -> BTreeSet<(usize, usize)> {
                let mut s = BTreeSet::new();
                for (p, q) in [(x, y), (x, w), (y, w)] {
                    s.insert((p.min(q), p.max(q)));
                }
                s
            };
            // phi_o(bd t) = [t in R] for every triple t and every apex o
            for x in 0..n {
                for y in (x + 1)..n {
                    for w in (y + 1)..n {
                        let z = bd3(x, y, w);
                        for o in 0..n {
                            ntests += 1;
                            if phi(&z, o) != r(x, y, w) {
                                ok = false;
                            }
                        }
                    }
                }
            }
            // cone identity: z = sum over e in supp z, o not in e, of bd(e + o), for random cycles z
            for _ in 0..20 {
                // random cycle = sum of random triangle boundaries
                let mut z: BTreeSet<(usize, usize)> = BTreeSet::new();
                for _ in 0..(1 + rng.below(6)) {
                    let x = rng.below(n as u64) as usize;
                    let mut y = rng.below(n as u64) as usize;
                    while y == x {
                        y = rng.below(n as u64) as usize;
                    }
                    let mut w = rng.below(n as u64) as usize;
                    while w == x || w == y {
                        w = rng.below(n as u64) as usize;
                    }
                    for p in bd3(x, y, w) {
                        if !z.remove(&p) {
                            z.insert(p);
                        }
                    }
                }
                for o in 0..n {
                    let mut s: BTreeSet<(usize, usize)> = BTreeSet::new();
                    for &(x, y) in &z {
                        if x != o && y != o {
                            for p in bd3(x, y, o) {
                                if !s.remove(&p) {
                                    s.insert(p);
                                }
                            }
                        }
                    }
                    if s != z {
                        ok = false;
                    }
                }
            }
        }
    }
    // Example 5.13: the boundary of a triangle has degree 0 at every point and coefficient sum 3 = 1.
    let z: [(usize, usize); 3] = [(0, 1), (0, 2), (1, 2)];
    let mut deg = [0u8; 3];
    for &(x, y) in &z {
        deg[x] ^= 1;
        deg[y] ^= 1;
    }
    ok &= deg == [0, 0, 0] && (z.len() % 2) == 1;
    println!("P2. phi_o(bd t) = [t in R] for all t and all apexes o ({} tests), cone identity, 4-set condition, Example 5.13 coefficients: {}", ntests, ok);
    ok
}

// ------------------------------------------------------------------ P3

fn gf2k_mul(a: u32, b: u32, k: u32, poly: u32) -> u32 {
    let mut r = 0u32;
    let mut a = a;
    let mut b = b;
    while b != 0 {
        if b & 1 != 0 {
            r ^= a;
        }
        b >>= 1;
        a <<= 1;
        if a & (1 << k) != 0 {
            a ^= poly;
        }
    }
    r
}

fn p3() -> bool {
    let mut ok = true;
    let mut rng = Rng(12345);
    let mut report = Vec::new();
    for &q in &[3u64, 7, 11, 19, 23, 31, 43, 47] {
        let squares: BTreeSet<u64> = (1..q).map(|x| x * x % q).collect();
        let order = q * squares.len() as u64;
        let odd = order % 2 == 1;
        // regular on 2-subsets: the map from the group to 2-subsets, g -> g({0,1}), is a bijection
        let mut images: BTreeSet<(u64, u64)> = BTreeSet::new();
        for &a in &squares {
            for b in 0..q {
                let u = b % q;
                let w = (a + b) % q;
                images.insert((u.min(w), u.max(w)));
            }
        }
        let regular = images.len() as u64 == q * (q - 1) / 2 && order == q * (q - 1) / 2;
        // averaging over F_2: sum_x x(v) = 0 for sum-zero v on 2-subsets
        let mut avg_ok = true;
        for _ in 0..30 {
            let mut v: BTreeMap<(u64, u64), u8> = BTreeMap::new();
            let max_even = ((q * (q - 1) / 2) / 2 * 2).min(8);
            let k = (2 * (1 + rng.below(4))).min(max_even);
            while v.len() < k as usize {
                let u = rng.below(q);
                let mut w = rng.below(q);
                while w == u {
                    w = rng.below(q);
                }
                v.insert((u.min(w), u.max(w)), 1);
            }
            let mut acc: BTreeMap<(u64, u64), u8> = BTreeMap::new();
            for &a in &squares {
                for b in 0..q {
                    for &(u, w) in v.keys() {
                        let (u2, w2) = ((a * u + b) % q, (a * w + b) % q);
                        *acc.entry((u2.min(w2), u2.max(w2))).or_insert(0) ^= 1;
                    }
                }
            }
            if acc.values().any(|&c| c != 0) {
                avg_ok = false;
            }
        }
        ok &= odd && regular && avg_ok;
        report.push(format!("q={} order={} odd={} regular={} avg={}", q, order, odd, regular, avg_ok));
    }
    // AGL(1, 2^k): sharply 2-transitive
    let polys = [(2u32, 0b111u32), (3, 0b1011), (4, 0b10011), (5, 0b100101), (6, 0b1000011)];
    for &(k, poly) in &polys {
        let n = 1u32 << k;
        let mut count: BTreeMap<(u32, u32), u32> = BTreeMap::new();
        for a in 1..n {
            for b in 0..n {
                let img0 = b;
                let img1 = gf2k_mul(a, 1, k, poly) ^ b;
                *count.entry((img0, img1)).or_insert(0) += 1;
            }
        }
        let sharp = count.len() as u32 == n * (n - 1) && count.values().all(|&c| c == 1);
        ok &= sharp;
        report.push(format!("AGL(1,2^{}) sharply 2-transitive: {}", k, sharp));
    }
    for &p in &[3u64, 5, 7, 11, 13] {
        let ks: Vec<u32> = (1..=12).filter(|&k| ((1u64 << k) - 1) % p != 0).collect();
        report.push(format!("p={}: k<=12 with p not dividing 2^k-1: {:?}", p, ks));
        ok &= !ks.is_empty();
    }
    println!("P3. {}", report.join("; "));
    ok
}

// ------------------------------------------------------------------ P4, P5

type TV = BTreeMap<Vec<usize>, i64>;

fn add(v: &mut TV, t: Vec<usize>, c: i64) {
    let e = v.entry(t.clone()).or_insert(0);
    *e += c;
    if *e == 0 {
        v.remove(&t);
    }
}

fn mixed(a: &[usize], b: &[usize], k: u32) -> Vec<usize> {
    (0..a.len()).map(|j| if k & (1 << j) != 0 { b[j] } else { a[j] }).collect()
}

fn cog(a: &[usize], b: &[usize]) -> TV {
    let m = a.len();
    let mut v = TV::new();
    for k in 0..(1u32 << m) {
        let sign = if k.count_ones() % 2 == 0 { 1 } else { -1 };
        add(&mut v, mixed(a, b, k), sign);
    }
    v
}

fn compose(a: &[usize], s: &[usize]) -> Vec<usize> {
    // (a o s)_j = a_(s(j))
    s.iter().map(|&j| a[j]).collect()
}

fn p4() -> bool {
    let mut rng = Rng(777);
    let mut ok = true;
    let mut tests = 0;
    for m in 1..=4usize {
        for mp in 1..=m {
            for _ in 0..40 {
                // points: a = 0..m, extra points m..m+3, b = 100..100+m
                let a: Vec<usize> = (0..m).collect();
                let b: Vec<usize> = (100..100 + m).collect();
                let dset: Vec<usize> = (0..m + 3).collect();
                // random u on injective mp-tuples with entries in D; bias towards relabellings of a
                let mut u = TV::new();
                for _ in 0..6 {
                    let t: Vec<usize> = if mp == m && rng.below(2) == 0 {
                        let ps = perms(m);
                        compose(&a, &ps[rng.below(ps.len() as u64) as usize])
                    } else {
                        let mut t = Vec::new();
                        while t.len() < mp {
                            let x = dset[rng.below(dset.len() as u64) as usize];
                            if !t.contains(&x) {
                                t.push(x);
                            }
                        }
                        t
                    };
                    add(&mut u, t, rng.below(7) as i64 - 3);
                }
                // P = (1 - pi_m) ... (1 - pi_1), pi_j = transposition (a_j b_j)
                let mut cur = u.clone();
                for j in 0..m {
                    let mut next = cur.clone();
                    for (t, &c) in &cur {
                        let t2: Vec<usize> = t
                            .iter()
                            .map(|&x| if x == a[j] { b[j] } else if x == b[j] { a[j] } else { x })
                            .collect();
                        add(&mut next, t2, -c);
                    }
                    cur = next;
                }
                // formula
                let mut f = TV::new();
                if mp == m {
                    for s in perms(m) {
                        let as_ = compose(&a, &s);
                        let bs = compose(&b, &s);
                        let c = *u.get(&as_).unwrap_or(&0);
                        if c != 0 {
                            for (t, &d) in &cog(&as_, &bs) {
                                add(&mut f, t.clone(), c * d);
                            }
                        }
                    }
                }
                tests += 1;
                if cur != f {
                    ok = false;
                }
            }
        }
    }
    println!("P4. extraction formula of Lemma 5.5 for the pure set: {} random tests, all equal: {}", tests, ok);
    ok
}

/// Coordinates: injections iota: {0..m-1} -> {0..d-1}, as vectors.
fn injections(m: usize, d: usize) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    fn rec(cur: &mut Vec<usize>, m: usize, d: usize, out: &mut Vec<Vec<usize>>) {
        if cur.len() == m {
            out.push(cur.clone());
            return;
        }
        for i in 0..d {
            if !cur.contains(&i) {
                cur.push(i);
                rec(cur, m, d, out);
                cur.pop();
            }
        }
    }
    rec(&mut Vec::new(), m, d, &mut out);
    out
}

type Lam = BTreeMap<Vec<usize>, i64>; // coordinate iota -> value

fn r_sigma(lam: &Lam, s: &[usize]) -> Lam {
    // (R_s x)_(iota o s) = x_iota
    let mut out = Lam::new();
    for (iota, &c) in lam {
        out.insert(compose(iota, s), c);
    }
    out
}

type LV = BTreeMap<Vec<usize>, Lam>; // tuple -> vector in F^I

fn lv_add(v: &mut LV, t: Vec<usize>, lam: &Lam, c: i64) {
    let e = v.entry(t.clone()).or_default();
    for (k, &x) in lam {
        let y = e.entry(k.clone()).or_insert(0);
        *y += c * x;
        if *y == 0 {
            e.remove(k);
        }
    }
    if e.is_empty() {
        v.remove(&t);
    }
}

fn s_lambda(lam: &Lam, a: &[usize], b: &[usize], sigmas: &[Vec<usize>]) -> LV {
    let mut out = LV::new();
    for s in sigmas {
        let rl = r_sigma(lam, s);
        for (t, &c) in &cog(&compose(a, s), &compose(b, s)) {
            lv_add(&mut out, t.clone(), &rl, c);
        }
    }
    out
}

fn inverse(s: &[usize]) -> Vec<usize> {
    let mut inv = vec![0; s.len()];
    for (i, &j) in s.iter().enumerate() {
        inv[j] = i;
    }
    inv
}

fn p5() -> bool {
    let mut rng = Rng(4242);
    let mut ok = true;
    for &(m, d) in &[(2usize, 2usize), (2, 3), (3, 3), (3, 4)] {
        let sig = perms(m);
        let coords = injections(m, d);
        // R_tau R_sigma = R_(sigma o tau)
        for _ in 0..10 {
            let mut lam = Lam::new();
            for c in &coords {
                let x = rng.below(5) as i64 - 2;
                if x != 0 {
                    lam.insert(c.clone(), x);
                }
            }
            for s in &sig {
                for t in &sig {
                    let lhs = r_sigma(&r_sigma(&lam, s), t);
                    let st = compose(s, t); // (s o t)(j) = s(t(j))
                    let rhs = r_sigma(&lam, &st);
                    if lhs != rhs {
                        ok = false;
                    }
                }
            }
            // S_lambda symmetric: S(c o tau) = R_tau(S(c))
            let a: Vec<usize> = (0..m).collect();
            let b: Vec<usize> = (10..10 + m).collect();
            let sv = s_lambda(&lam, &a, &b, &sig);
            for (c, val) in &sv {
                for t in &sig {
                    let ct = compose(c, t);
                    let lhs = sv.get(&ct).cloned().unwrap_or_default();
                    if lhs != r_sigma(val, t) {
                        ok = false;
                    }
                }
            }
            // sum_sigma T_sigma(lam . cog(a,b)) = S_lam(a,b), (T_s x)(c) = R_s(x(c o s^-1))
            let mut base = LV::new();
            for (t, &c) in &cog(&a, &b) {
                lv_add(&mut base, t.clone(), &lam, c);
            }
            let mut tot = LV::new();
            for s in &sig {
                let sinv = inverse(s);
                // T_s base: value at c is R_s(base(c o s^-1)); support: c = t o s for t in supp(base)
                for (t, val) in &base {
                    let c = compose(t, s);
                    // check c o s^-1 = t
                    if compose(&c, &sinv) != *t {
                        ok = false;
                    }
                    lv_add(&mut tot, c, &r_sigma(val, s), 1);
                }
            }
            if tot != sv {
                ok = false;
            }
        }
    }
    println!("P5. R_tau R_sigma = R_(sigma tau), S_lambda symmetric, sum of T_sigma(lambda cog) = S_lambda: {}", ok);
    ok
}

// ------------------------------------------------------------------ P6

fn rank_mod_p(rows: &mut Vec<Vec<u64>>, p: u64) -> usize {
    let ncols = if rows.is_empty() { 0 } else { rows[0].len() };
    let mut r = 0;
    for c in 0..ncols {
        let piv = (r..rows.len()).find(|&i| rows[i][c] % p != 0);
        if let Some(pi) = piv {
            rows.swap(r, pi);
            let inv = modpow(rows[r][c], p - 2, p);
            for x in rows[r].iter_mut() {
                *x = *x * inv % p;
            }
            for i in 0..rows.len() {
                if i != r && rows[i][c] != 0 {
                    let f = rows[i][c];
                    for j in 0..ncols {
                        rows[i][j] = (rows[i][j] + p * p - f * rows[r][j] % p) % p;
                    }
                }
            }
            r += 1;
        }
    }
    r
}

fn modpow(b: u64, e: u64, p: u64) -> u64 {
    let mut r = 1;
    let mut b = b % p;
    let mut e = e;
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % p;
        }
        b = b * b % p;
        e >>= 1;
    }
    r
}

/// Is v in J(v) = span{g v - v : g in Sym(n)} over F_p? Basis: the given list of objects.
fn in_j(n: usize, objs: &[Vec<usize>], v: &[u64], p: u64, sets: bool) -> bool {
    let idx: BTreeMap<Vec<usize>, usize> = objs.iter().cloned().enumerate().map(|(i, o)| (o, i)).collect();
    let mut rows: Vec<Vec<u64>> = Vec::new();
    for g in perms(n) {
        let mut gv = vec![0u64; objs.len()];
        for (i, o) in objs.iter().enumerate() {
            if v[i] != 0 {
                let mut img: Vec<usize> = o.iter().map(|&x| g[x]).collect();
                if sets {
                    img.sort();
                }
                gv[idx[&img]] = (gv[idx[&img]] + v[i]) % p;
            }
        }
        let row: Vec<u64> = (0..objs.len()).map(|i| (gv[i] + p - v[i]) % p).collect();
        rows.push(row);
    }
    let mut r1 = rows.clone();
    let rk = rank_mod_p(&mut r1, p);
    rows.push(v.to_vec());
    let rk2 = rank_mod_p(&mut rows, p);
    rk == rk2
}

fn p6() -> bool {
    let mut ok = true;
    let mut rep = Vec::new();
    // injective pairs of [5], v = (0,1) + (1,0)
    let n = 5;
    let pairs: Vec<Vec<usize>> = (0..n).flat_map(|x| (0..n).filter(move |&y| y != x).map(move |y| vec![x, y])).collect();
    for &p in &[2u64, 3, 5] {
        let mut v = vec![0u64; pairs.len()];
        v[pairs.iter().position(|o| *o == vec![0, 1]).unwrap()] = 1;
        v[pairs.iter().position(|o| *o == vec![1, 0]).unwrap()] = 1;
        if p != 2 {
            // make the coefficient sum zero: subtract 2 (2,3)
            v[pairs.iter().position(|o| *o == vec![2, 3]).unwrap()] = p - 2;
        }
        let r = in_j(n, &pairs, &v, p, false);
        rep.push(format!("Inj_2([5]) over F_{}: v in J(v) = {}", p, r));
        ok &= if p == 2 { !r } else { r };
    }
    // 2-sets of [7] and [5] over F_2, v = {0,1} + {2,3}
    for &n in &[5usize, 7] {
        let sets: Vec<Vec<usize>> = (0..n).flat_map(|x| ((x + 1)..n).map(move |y| vec![x, y])).collect();
        let mut v = vec![0u64; sets.len()];
        v[sets.iter().position(|o| *o == vec![0, 1]).unwrap()] = 1;
        v[sets.iter().position(|o| *o == vec![2, 3]).unwrap()] = 1;
        let r = in_j(n, &sets, &v, 2, true);
        rep.push(format!("binom([{}],2) over F_2: v in J(v) = {}", n, r));
        if n == 7 {
            ok &= r;
        }
    }
    println!("P6. {}", rep.join("; "));
    ok
}

fn main() {
    let r1 = p1();
    let r2 = p2();
    let r3 = p3();
    let r4 = p4();
    let r5 = p5();
    let r6 = p6();
    println!(
        "RESULT: P1 {} P2 {} P3 {} P4 {} P5 {} P6 {}",
        r1, r2, r3, r4, r5, r6
    );
    if r1 && r2 && r3 && r4 && r5 && r6 {
        println!("ALL PASS");
    } else {
        println!("SOME CHECK FAILED");
    }
}
