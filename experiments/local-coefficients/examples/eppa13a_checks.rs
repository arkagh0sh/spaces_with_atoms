//! Checks for proof/13a-eppa-method.md.
//!
//! A. Proposition 5.1: the coarse local coefficients of a vector v on paths
//!    of length 2 in the random graph, and of the witnesses w1, w2.
//! B. Example 3.7: the functional phi on the cycle space of a finite
//!    two-graph is well defined and does not depend on the apex.
//! C. Proposition 4.10 (d): i -> 2i mod 5 is an anti-isomorphism of the
//!    pentagon that fixes 0.
//! D. Example 5.9: a balanced vector on injective pairs of a set is the
//!    sum of the cogs v(x,y) cog((x,y),(o1,o2)).
//! E. Example 3.6: the group x -> a x + b (a a non-zero square) of F_7
//!    has odd order 21, is transitive on 2-subsets, and averaging over it
//!    kills every sum-zero vector over F_2.
//!
//! Run: cargo run --release --example eppa13a_checks

use std::collections::BTreeMap;

// ---------------------------------------------------------------- utils

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn sorted3(a: usize, b: usize, c: usize) -> [usize; 3] {
    let mut t = [a, b, c];
    t.sort();
    t
}

// ------------------------------------------------------------- check A

struct Graph {
    n: usize,
    adj: Vec<Vec<bool>>,
}

impl Graph {
    fn new(n: usize) -> Self {
        Graph { n, adj: vec![vec![false; n]; n] }
    }
    fn edge(&mut self, a: usize, b: usize) {
        self.adj[a][b] = true;
        self.adj[b][a] = true;
    }
    fn e(&self, a: usize, b: usize) -> bool {
        self.adj[a][b]
    }
    /// The centre of a 3-set that induces a path with two edges, if any.
    fn centre(&self, t: [usize; 3]) -> Option<usize> {
        let [a, b, c] = t;
        let ab = self.e(a, b);
        let ac = self.e(a, c);
        let bc = self.e(b, c);
        match (ab, ac, bc) {
            (true, true, false) => Some(a),
            (true, false, true) => Some(b),
            (false, true, true) => Some(c),
            _ => None,
        }
    }
}

type Vector = BTreeMap<[usize; 3], i64>;

struct Coeffs {
    alpha: BTreeMap<(usize, usize), i64>,
    beta: BTreeMap<(usize, usize), i64>,
    c: Vec<i64>,
    e: Vec<i64>,
    total: i64,
}

fn coeffs(g: &Graph, v: &Vector) -> Coeffs {
    let mut alpha = BTreeMap::new();
    let mut beta = BTreeMap::new();
    let mut c = vec![0i64; g.n];
    let mut e = vec![0i64; g.n];
    let mut total = 0;
    for (&t, &val) in v.iter() {
        let p = g.centre(t).expect("support must lie in Q_3");
        let ends: Vec<usize> = t.iter().copied().filter(|&x| x != p).collect();
        let (q, x) = (ends[0], ends[1]);
        // alpha(p,q) counts sets with centre p containing the edge pq.
        *alpha.entry((p, q)).or_insert(0) += val;
        *alpha.entry((p, x)).or_insert(0) += val;
        // beta at the non-edge {q,x}.
        let key = (q.min(x), q.max(x));
        *beta.entry(key).or_insert(0) += val;
        c[p] += val;
        e[q] += val;
        e[x] += val;
        total += val;
    }
    Coeffs { alpha, beta, c, e, total }
}

fn alpha_of(cf: &Coeffs, p: usize, q: usize) -> i64 {
    *cf.alpha.get(&(p, q)).unwrap_or(&0)
}

fn check_a() -> bool {
    let mut ok = true;
    // Points: y0,y1,y2 = 0,1,2; z0,z1,z2 = 3,4,5.
    // w1: y = 6 with neighbours q,x,r,s = 7,8,9,10.
    // w2: y = 11 with neighbours q,x,r = 12,13,14.
    let mut g = Graph::new(15);
    g.edge(0, 1);
    g.edge(1, 2);
    g.edge(0, 2);
    g.edge(0, 3);
    g.edge(1, 4);
    g.edge(2, 5);
    for k in 7..=10 {
        g.edge(6, k);
    }
    for k in 12..=14 {
        g.edge(11, k);
    }
    // v = sum_i (b_i^+ - b_i^-)
    let mut v: Vector = BTreeMap::new();
    for i in 0..3 {
        let yi = i;
        let yn = (i + 1) % 3;
        let yp = (i + 2) % 3;
        let zi = 3 + i;
        *v.entry(sorted3(yi, yn, zi)).or_insert(0) += 1;
        *v.entry(sorted3(yi, yp, zi)).or_insert(0) -= 1;
    }
    let cf = coeffs(&g, &v);
    println!("A. vector v: {:?}", v);
    // edge conditions alpha(p,q) + alpha(q,p) = 0 on every edge
    for p in 0..g.n {
        for q in 0..g.n {
            if p < q && g.e(p, q) {
                let s = alpha_of(&cf, p, q) + alpha_of(&cf, q, p);
                if s != 0 {
                    println!("   edge {p}{q}: alpha sum {s} != 0");
                    ok = false;
                }
            }
        }
    }
    let cmax = cf.c.iter().map(|x| x.abs()).max().unwrap();
    let emax = cf.e.iter().map(|x| x.abs()).max().unwrap();
    println!(
        "   alpha(y0,y1) = {}, alpha(y1,y0) = {}, max|c_y| = {}, max|e_y| = {}, total = {}",
        alpha_of(&cf, 0, 1),
        alpha_of(&cf, 1, 0),
        cmax,
        emax,
        cf.total
    );
    ok &= alpha_of(&cf, 0, 1) == 1 && cmax == 0 && emax == 0 && cf.total == 0;
    // w1
    let mut w1: Vector = BTreeMap::new();
    *w1.entry(sorted3(6, 7, 8)).or_insert(0) += 1;
    *w1.entry(sorted3(6, 9, 10)).or_insert(0) += 1;
    *w1.entry(sorted3(6, 7, 9)).or_insert(0) -= 1;
    *w1.entry(sorted3(6, 8, 10)).or_insert(0) -= 1;
    let c1 = coeffs(&g, &w1);
    let all_zero = c1.alpha.values().all(|&x| x == 0);
    let beta78 = *c1.beta.get(&(7, 8)).unwrap_or(&0);
    println!("   w1: all alpha = 0: {all_zero}; beta({{7,8}}) = {beta78}; c_6 = {}", c1.c[6]);
    ok &= all_zero && beta78 == 1;
    // w2
    let mut w2: Vector = BTreeMap::new();
    *w2.entry(sorted3(11, 12, 13)).or_insert(0) += 1;
    *w2.entry(sorted3(11, 13, 14)).or_insert(0) += 1;
    *w2.entry(sorted3(11, 12, 14)).or_insert(0) += 1;
    let c2 = coeffs(&g, &w2);
    let all_even = c2.alpha.values().all(|&x| x % 2 == 0);
    println!("   w2: all alpha even: {all_even}; c_11 = {}; total = {}", c2.c[11], c2.total);
    ok &= all_even && c2.c[11] % 2 != 0;
    println!("A. {}", if ok { "PASS" } else { "FAIL" });
    ok
}

// ------------------------------------------------------------- check B

fn check_b() -> bool {
    let mut ok = true;
    let n = 9usize;
    let mut rng = Lcg(20261207);
    let mut trials_total = 0;
    for graph_trial in 0..20 {
        // random graph e
        let mut e = vec![vec![false; n]; n];
        for a in 0..n {
            for b in (a + 1)..n {
                let bit = rng.below(2) == 1;
                e[a][b] = bit;
                e[b][a] = bit;
            }
        }
        let r = |a: usize, b: usize, c: usize| -> u8 {
            (e[a][b] as u8 + e[b][c] as u8 + e[a][c] as u8) % 2
        };
        // two-graph condition
        for a in 0..n {
            for b in (a + 1)..n {
                for c in (b + 1)..n {
                    for d in (c + 1)..n {
                        let s = r(a, b, c) + r(a, b, d) + r(a, c, d) + r(b, c, d);
                        if s % 2 != 0 {
                            ok = false;
                        }
                    }
                }
            }
        }
        // random chains of triangles; their boundaries are cycles
        for _ in 0..50 {
            trials_total += 1;
            let k = 1 + rng.below(6) as usize;
            let mut def_phi = 0u8;
            let mut z: BTreeMap<(usize, usize), u8> = BTreeMap::new();
            for _ in 0..k {
                let mut t = loop {
                    let t = [rng.below(n as u64) as usize, rng.below(n as u64) as usize, rng.below(n as u64) as usize];
                    if t[0] != t[1] && t[1] != t[2] && t[0] != t[2] {
                        break t;
                    }
                };
                t.sort();
                def_phi ^= r(t[0], t[1], t[2]);
                for (x, y) in [(t[0], t[1]), (t[0], t[2]), (t[1], t[2])] {
                    *z.entry((x, y)).or_insert(0) ^= 1;
                }
            }
            z.retain(|_, v| *v == 1);
            // degrees are even
            let mut deg = vec![0u8; n];
            for &(x, y) in z.keys() {
                deg[x] ^= 1;
                deg[y] ^= 1;
            }
            if deg.iter().any(|&d| d != 0) {
                ok = false;
            }
            // apex formula for every o
            for o in 0..n {
                let mut val = 0u8;
                for &(x, y) in z.keys() {
                    if x != o && y != o {
                        val ^= r(o, x, y);
                    }
                }
                if val != def_phi {
                    println!("B. mismatch: graph {graph_trial}, apex {o}");
                    ok = false;
                }
            }
        }
    }
    println!("B. {} cycles in 20 random two-graphs on {} points: phi independent of the apex and of the presentation: {}", trials_total, n, ok);
    println!("B. {}", if ok { "PASS" } else { "FAIL" });
    ok
}

// ------------------------------------------------------------- check C

fn check_c() -> bool {
    let e = |i: usize, j: usize| -> bool { (i + 5 - j) % 5 == 1 || (j + 5 - i) % 5 == 1 };
    let mut ok = true;
    for i in 0..5 {
        for j in 0..5 {
            if i != j {
                let (a, b) = ((2 * i) % 5, (2 * j) % 5);
                if e(a, b) == e(i, j) {
                    ok = false;
                }
            }
        }
    }
    println!("C. i -> 2i mod 5 is an anti-isomorphism of the pentagon fixing 0: {}", ok);
    println!("C. {}", if ok { "PASS" } else { "FAIL" });
    ok
}

// ------------------------------------------------------------- check D

fn check_d() -> bool {
    let mut ok = true;
    let mut rng = Lcg(77);
    let n = 7usize; // points 0..n-1; o1 = n, o2 = n+1
    for _ in 0..200 {
        // a random balanced vector: a random sum of 2x2 rectangles with
        // four distinct points
        let mut w = vec![vec![0i64; n + 2]; n + 2];
        for _ in 0..6 {
            let mut p = [0usize; 4];
            loop {
                for k in 0..4 {
                    p[k] = rng.below(n as u64) as usize;
                }
                let s: std::collections::BTreeSet<usize> = p.iter().copied().collect();
                if s.len() == 4 {
                    break;
                }
            }
            let c = rng.below(5) as i64 - 2;
            // rectangle (p0,p1) - (p2,p1) - (p0,p3) + (p2,p3)
            w[p[0]][p[1]] += c;
            w[p[2]][p[1]] -= c;
            w[p[0]][p[3]] -= c;
            w[p[2]][p[3]] += c;
        }
        // w is balanced; check the decomposition
        let (o1, o2) = (n, n + 1);
        let mut s = vec![vec![0i64; n + 2]; n + 2];
        for x in 0..n {
            for y in 0..n {
                let c = w[x][y];
                if c != 0 {
                    s[x][y] += c;
                    s[o1][y] -= c;
                    s[x][o2] -= c;
                    s[o1][o2] += c;
                }
            }
        }
        if s != w {
            ok = false;
        }
    }
    println!("D. 200 random balanced vectors on injective pairs: decomposition into cogs with new points o1,o2 holds: {}", ok);
    println!("D. {}", if ok { "PASS" } else { "FAIL" });
    ok
}

// ------------------------------------------------------------- check E

fn check_e() -> bool {
    let q = 7usize;
    let squares: Vec<usize> = (1..q).map(|a| (a * a) % q).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
    let mut group: Vec<(usize, usize)> = Vec::new();
    for &a in &squares {
        for b in 0..q {
            group.push((a, b));
        }
    }
    let order = group.len();
    // 2-subsets of F_7, indexed
    let mut subsets: Vec<(usize, usize)> = Vec::new();
    for x in 0..q {
        for y in (x + 1)..q {
            subsets.push((x, y));
        }
    }
    let idx = |x: usize, y: usize| -> usize {
        let (a, b) = (x.min(y), x.max(y));
        subsets.iter().position(|&s| s == (a, b)).unwrap()
    };
    // transitivity on 2-subsets
    let mut orbit = std::collections::BTreeSet::new();
    for &(a, b) in &group {
        let x = (a * 0 + b) % q;
        let y = (a * 1 + b) % q;
        orbit.insert(idx(x, y));
    }
    let transitive = orbit.len() == subsets.len();
    // averaging kills sum-zero vectors over F_2
    let mut rng = Lcg(5);
    let mut ok = transitive && order % 2 == 1;
    for _ in 0..100 {
        let mut v = vec![0u8; subsets.len()];
        for k in 0..subsets.len() {
            v[k] = rng.below(2) as u8;
        }
        let s: u8 = v.iter().fold(0, |acc, &x| acc ^ x);
        if s == 1 {
            v[0] ^= 1;
        }
        let mut avg = vec![0u8; subsets.len()];
        for &(a, b) in &group {
            for (k, &(x, y)) in subsets.iter().enumerate() {
                if v[k] == 1 {
                    let j = idx((a * x + b) % q, (a * y + b) % q);
                    avg[j] ^= 1;
                }
            }
        }
        // |P|^{-1} = 1 in F_2 since |P| is odd
        if avg.iter().any(|&x| x != 0) {
            ok = false;
        }
    }
    println!(
        "E. group of order {} (odd: {}), transitive on the {} 2-subsets of F_7: {}; averaging kills 100 random sum-zero vectors over F_2: {}",
        order,
        order % 2 == 1,
        subsets.len(),
        transitive,
        ok
    );
    println!("E. {}", if ok { "PASS" } else { "FAIL" });
    ok
}

fn main() {
    let a = check_a();
    let b = check_b();
    let c = check_c();
    let d = check_d();
    let e = check_e();
    let all = a && b && c && d && e;
    println!("ALL: {}", if all { "PASS" } else { "FAIL" });
}
