//! Referee check B-twin of the draft Chapter 4 (report `proof/08-check-B.md`).
//!
//! Tests of `lem:twin-rule-cogs` and `lem:generic-slice-replacement` in two
//! homogeneous structures whose duo orbits have an explicit description:
//!
//! * H: the random ordered 3-uniform hypergraph;
//! * G: the random ordered graph.
//!
//! In both structures, a pair of tuples of one S-orbit lies in a duo orbit if
//! and only if it is exchangeable over S (`proof/03-example-G2.md`, Lemma 3.1 (b),
//! for H; the same proof works for G). Types over a finite set are
//! quantifier-free types, since both structures are homogeneous.
//!
//! Twin rules:
//! * G: the rule of `eg:twin-rule-graph` (y directly above z, same edges to
//!   D \ {z} as z, and (y, z) not an edge; variant: (y, z) an edge);
//! * H: the rule q^+ of `proof/03-example-G2.md`, Lemma 3.1 (d) (y directly above
//!   z, R(y, c, c') iff R(z, c, c') for c, c' in D \ {z}, and R(y, z, c) for no c;
//!   variant: for all c).
//!
//! Negative control (H only): the same point, but R(y, z, c) holds for one
//! chosen point c only. This rule has (t1), (t2), (t3), but not (t4).
//!
//! Usage: cargo run --release --example checkB_twin_rule [trials] [seed]

use std::collections::HashMap;

const N: usize = 40; // capacity: maximal number of points of a configuration

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % (n as u64)) as usize
    }
    fn coin(&mut self) -> bool {
        self.next() & 1 == 1
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Hyper,
    Graph,
}

/// A finite ordered structure: an order (by keys), a symmetric binary relation
/// E (used for G) and a symmetric ternary relation R (used for H).
#[derive(Clone)]
struct Conf {
    kind: Kind,
    key: Vec<f64>,
    e: Vec<bool>,
    r: Vec<bool>,
}

impl Conf {
    fn new(kind: Kind) -> Self {
        Conf { kind, key: vec![], e: vec![false; N * N], r: vec![false; N * N * N] }
    }
    fn n(&self) -> usize {
        self.key.len()
    }
    fn add(&mut self, key: f64) -> usize {
        assert!(self.n() < N);
        self.key.push(key);
        self.n() - 1
    }
    fn lt(&self, x: usize, y: usize) -> bool {
        self.key[x] < self.key[y]
    }
    fn get_e(&self, x: usize, y: usize) -> bool {
        self.e[x * N + y]
    }
    fn set_e(&mut self, x: usize, y: usize, v: bool) {
        self.e[x * N + y] = v;
        self.e[y * N + x] = v;
    }
    fn get_r(&self, x: usize, y: usize, w: usize) -> bool {
        self.r[(x * N + y) * N + w]
    }
    fn set_r(&mut self, x: usize, y: usize, w: usize, v: bool) {
        for (p, q, s) in [(x, y, w), (x, w, y), (y, x, w), (y, w, x), (w, x, y), (w, y, x)] {
            self.r[(p * N + q) * N + s] = v;
        }
    }
    /// Is the map dom[k] -> img[k] an isomorphism of induced substructures?
    fn is_iso(&self, dom: &[usize], img: &[usize]) -> bool {
        let k = dom.len();
        for p in 0..k {
            for q in p + 1..k {
                if dom[p] == dom[q] || img[p] == img[q] {
                    return false;
                }
                if self.lt(dom[p], dom[q]) != self.lt(img[p], img[q]) {
                    return false;
                }
                if self.kind == Kind::Graph && self.get_e(dom[p], dom[q]) != self.get_e(img[p], img[q]) {
                    return false;
                }
                if self.kind == Kind::Hyper {
                    for s in q + 1..k {
                        if self.get_r(dom[p], dom[q], dom[s]) != self.get_r(img[p], img[q], img[s]) {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }
    /// The smallest key above the key of x (or key(x) + 1).
    fn next_key_above(&self, x: usize) -> f64 {
        let kx = self.key[x];
        let mut best = kx + 1.0;
        for &k in &self.key {
            if k > kx && k < best {
                best = k;
            }
        }
        best
    }
}

fn increasing(c: &Conf, t: &[usize]) -> bool {
    t.windows(2).all(|w| c.lt(w[0], w[1]))
}

fn same_type_over(c: &Conf, s: &[usize], a: &[usize], b: &[usize]) -> bool {
    let mut dom = s.to_vec();
    let mut img = s.to_vec();
    dom.extend_from_slice(a);
    img.extend_from_slice(b);
    c.is_iso(&dom, &img)
}

/// (a, b) is exchangeable over S: the 2m entries are distinct and outside S, and
/// for every j the map that sends a_j to b_j and fixes S and the other 2m - 2
/// entries is an isomorphism.
fn exchangeable(c: &Conf, s: &[usize], a: &[usize], b: &[usize]) -> bool {
    let m = a.len();
    let mut all: Vec<usize> = a.iter().chain(b.iter()).cloned().collect();
    all.sort();
    all.dedup();
    if all.len() != 2 * m || all.iter().any(|x| s.contains(x)) {
        return false;
    }
    for j in 0..m {
        let mut dom = s.to_vec();
        let mut img = s.to_vec();
        for k in 0..m {
            if k == j {
                dom.push(a[j]);
                img.push(b[j]);
            } else {
                dom.push(a[k]);
                img.push(a[k]);
                dom.push(b[k]);
                img.push(b[k]);
            }
        }
        if !c.is_iso(&dom, &img) {
            return false;
        }
    }
    true
}

/// A pair lies in a duo orbit of the S-orbit of a (H, G): a and b are
/// increasing, have the same type over S, and are exchangeable over S.
fn duo_pair(c: &Conf, s: &[usize], a: &[usize], b: &[usize]) -> bool {
    increasing(c, a) && increasing(c, b) && same_type_over(c, s, a, b) && exchangeable(c, s, a, b)
}

fn insert(t: &[usize], i: usize, y: usize) -> Vec<usize> {
    // i is 1-based: y becomes the i-th entry
    let mut u = t.to_vec();
    u.insert(i - 1, y);
    u
}

/// The cog of (a, b) as a map from tuples to integer coefficients.
fn cog(a: &[usize], b: &[usize]) -> HashMap<Vec<usize>, i64> {
    let m = a.len();
    let mut out = HashMap::new();
    for mask in 0u32..(1 << m) {
        let t: Vec<usize> = (0..m).map(|j| if mask >> j & 1 == 1 { b[j] } else { a[j] }).collect();
        let sign = if mask.count_ones() % 2 == 0 { 1 } else { -1 };
        *out.entry(t).or_insert(0) += sign;
    }
    out.retain(|_, v| *v != 0);
    out
}

fn insert_vec(w: &HashMap<Vec<usize>, i64>, i: usize, y: usize) -> HashMap<Vec<usize>, i64> {
    w.iter().map(|(t, &v)| (insert(t, i, y), v)).collect()
}

fn sub(p: &HashMap<Vec<usize>, i64>, q: &HashMap<Vec<usize>, i64>) -> HashMap<Vec<usize>, i64> {
    let mut out = p.clone();
    for (t, &v) in q {
        *out.entry(t.clone()).or_insert(0) -= v;
    }
    out.retain(|_, v| *v != 0);
    out
}

/// Random relations on all pairs (G) or triples (H) of the given points.
fn random_relations(c: &mut Conf, rng: &mut Rng, pts: &[usize]) {
    for p in 0..pts.len() {
        for q in p + 1..pts.len() {
            if c.kind == Kind::Graph {
                let v = rng.coin();
                c.set_e(pts[p], pts[q], v);
            } else {
                for s in q + 1..pts.len() {
                    let v = rng.coin();
                    c.set_r(pts[p], pts[q], pts[s], v);
                }
            }
        }
    }
}

/// Places a new point z2 directly above z with respect to all points, with the
/// relations of z to all other points. `with_z` is the relation of z2 to z:
/// E(z2, z) for G, and R(z2, z, c) for all c (H). `special`: for H, R(z2, z, c)
/// is flipped for this one point c (the negative control).
fn twin_above(c: &mut Conf, z: usize, with_z: bool, special: Option<usize>) -> usize {
    let nk = c.next_key_above(z);
    let kz = c.key[z];
    let old: Vec<usize> = (0..c.n()).collect();
    let z2 = c.add((kz + nk) / 2.0);
    for &x in &old {
        if x == z {
            continue;
        }
        if c.kind == Kind::Graph {
            let v = c.get_e(z, x);
            c.set_e(z2, x, v);
        } else {
            for &y in &old {
                if y == z || y <= x {
                    continue;
                }
                let v = c.get_r(z, x, y);
                c.set_r(z2, x, y, v);
            }
            let v = if special == Some(x) { !with_z } else { with_z };
            c.set_r(z2, z, x, v);
        }
    }
    if c.kind == Kind::Graph {
        c.set_e(z2, z, with_z);
    }
    z2
}

struct CogsCounts {
    trials: usize,
    generator_ok: usize,
    t2_ok: usize,
    conclusion_ok: usize,
    formula_ok: usize,
    bad_trials: usize,
    bad_conclusion_ok: usize,
}

/// Test of lem:twin-rule-cogs: S with s_n points, length m, position i,
/// n_extra more points in D_0.
fn test_cogs(rng: &mut Rng, kind: Kind, s_n: usize, m: usize, i: usize, n_extra: usize, cnt: &mut CogsCounts) {
    // keys with gaps of at least 1e-4
    let total = s_n + m + n_extra;
    let keys: Vec<f64> = loop {
        let mut ks: Vec<f64> = (0..total).map(|_| rng.unit()).collect();
        let mut sorted = ks.clone();
        sorted.sort_by(|x, y| x.partial_cmp(y).unwrap());
        if sorted.windows(2).all(|w| w[1] - w[0] > 1e-4) {
            break std::mem::take(&mut ks);
        }
    };
    let mut c = Conf::new(kind);
    let s: Vec<usize> = (0..s_n).map(|k| c.add(keys[k])).collect();
    let mut slot: Vec<f64> = keys[s_n..s_n + m].to_vec();
    slot.sort_by(|x, y| x.partial_cmp(y).unwrap());
    let mut z = usize::MAX;
    let mut a = vec![];
    for (t, &k) in slot.iter().enumerate() {
        if t + 1 == i {
            z = c.add(k);
        } else {
            a.push(c.add(k));
        }
    }
    let mut extra: Vec<usize> = (0..n_extra).map(|k| c.add(keys[s_n + m + k])).collect();
    let base: Vec<usize> = (0..c.n()).collect();
    random_relations(&mut c, rng, &base);
    // the tuple b: b_j directly next to a_j
    let mut b = vec![];
    for &aj in &a {
        let delta = 1e-7 * (1.0 + rng.unit());
        let k = if rng.coin() { c.key[aj] + delta } else { c.key[aj] - delta };
        b.push(c.add(k));
    }
    let rmap = |x: usize, a: &[usize], b: &[usize]| -> usize {
        match b.iter().position(|&y| y == x) {
            Some(k) => a[k],
            None => x,
        }
    };
    let core: Vec<usize> = s.iter().cloned().chain([z]).chain(a.iter().cloned()).chain(b.iter().cloned()).collect();
    let pair_of = |x: usize, y: usize, a: &[usize], b: &[usize]| -> Option<usize> {
        (0..a.len()).find(|&k| (a[k] == x && b[k] == y) || (a[k] == y && b[k] == x))
    };
    let mut f: HashMap<(usize, usize), bool> = HashMap::new();
    let all: Vec<usize> = (0..c.n()).collect();
    for p in 0..all.len() {
        for q in p + 1..all.len() {
            let (x, y) = (all[p], all[q]);
            if kind == Kind::Graph {
                if !b.contains(&x) && !b.contains(&y) {
                    continue;
                }
                let v = if core.contains(&x) && core.contains(&y) && pair_of(x, y, &a, &b).is_none() {
                    c.get_e(rmap(x, &a, &b), rmap(y, &a, &b))
                } else {
                    rng.coin()
                };
                c.set_e(x, y, v);
            } else {
                for t in q + 1..all.len() {
                    let w = all[t];
                    if !b.contains(&x) && !b.contains(&y) && !b.contains(&w) {
                        continue;
                    }
                    let v = if core.contains(&x) && core.contains(&y) && core.contains(&w) {
                        let pr = [(x, y, w), (x, w, y), (y, w, x)]
                            .iter()
                            .find_map(|&(p1, p2, third)| pair_of(p1, p2, &a, &b).map(|j| (j, third)));
                        match pr {
                            Some((j, third)) => {
                                let key = (j, rmap(third, &a, &b));
                                *f.entry(key).or_insert_with(|| rng.coin())
                            }
                            None => c.get_r(rmap(x, &a, &b), rmap(y, &a, &b), rmap(w, &a, &b)),
                        }
                    } else {
                        rng.coin()
                    };
                    c.set_r(x, y, w, v);
                }
            }
        }
    }
    // sometimes one more point of D_0 between a_1 and b_1
    if n_extra > 0 && rng.coin() {
        let k = (c.key[a[0]] + c.key[b[0]]) / 2.0;
        let x = c.add(k);
        let others: Vec<usize> = (0..x).collect();
        for p in 0..others.len() {
            if kind == Kind::Graph {
                let v = rng.coin();
                c.set_e(x, others[p], v);
            } else {
                for q in p + 1..others.len() {
                    let v = rng.coin();
                    c.set_r(x, others[p], others[q], v);
                }
            }
        }
        extra.push(x);
    }
    let _ = &extra;
    cnt.trials += 1;
    let sz: Vec<usize> = s.iter().cloned().chain([z]).collect();
    let za = insert(&a, i, z);
    let zb = insert(&b, i, z);
    let gen_ok = duo_pair(&c, &sz, &a, &b) && increasing(&c, &za) && increasing(&c, &zb) && same_type_over(&c, &s, &za, &zb);
    if !gen_ok {
        return;
    }
    cnt.generator_ok += 1;
    let d0: Vec<usize> = (0..c.n()).collect();
    for bad in [false, true] {
        if bad && kind == Kind::Graph {
            continue;
        }
        let mut c2 = c.clone();
        let with_z = rng.coin();
        let special = if bad { Some(b[0]) } else { None };
        let z2 = twin_above(&mut c2, z, with_z, special);
        // (t2): the map that fixes D_0 \ {z} and sends z to z2 is an isomorphism
        let dom: Vec<usize> = d0.clone();
        let img: Vec<usize> = d0.iter().map(|&x| if x == z { z2 } else { x }).collect();
        let t2 = c2.is_iso(&dom, &img);
        let ahat = insert(&a, i, z);
        let bhat = insert(&b, i, z2);
        let concl = duo_pair(&c2, &s, &ahat, &bhat);
        if !bad {
            if t2 {
                cnt.t2_ok += 1;
            }
            if concl {
                cnt.conclusion_ok += 1;
            }
            // formula (eq:twin-rule-cog)
            let lhs = cog(&ahat, &bhat);
            let cab = cog(&a, &b);
            let rhs = sub(&insert_vec(&cab, i, z), &insert_vec(&cab, i, z2));
            if lhs == rhs {
                cnt.formula_ok += 1;
            }
        } else {
            assert!(t2);
            cnt.bad_trials += 1;
            if concl {
                cnt.bad_conclusion_ok += 1;
            }
        }
    }
}

// ---------- linear algebra modulo a prime ----------

fn inv_mod(x: i64, p: i64) -> i64 {
    let mut r = 1i64;
    let mut b = x.rem_euclid(p);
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

/// Is target in the span of rows, modulo p?
fn in_span(rows: &[Vec<i64>], target: &[i64], p: i64) -> bool {
    let ncol = target.len();
    let mut basis: Vec<(usize, Vec<i64>)> = vec![]; // (pivot column, row with 1 at pivot)
    let reduce = |v: &mut Vec<i64>, basis: &Vec<(usize, Vec<i64>)>| {
        for (piv, row) in basis {
            let f = v[*piv];
            if f != 0 {
                for k in 0..ncol {
                    v[k] = (v[k] - f * row[k]).rem_euclid(p);
                }
            }
        }
    };
    for r in rows {
        let mut v: Vec<i64> = r.iter().map(|x| x.rem_euclid(p)).collect();
        reduce(&mut v, &basis);
        if let Some(piv) = (0..ncol).find(|&k| v[k] != 0) {
            let inv = inv_mod(v[piv], p);
            for k in 0..ncol {
                v[k] = v[k] * inv % p;
            }
            // keep the basis reduced at the new pivot
            for (_, row) in basis.iter_mut() {
                let f = row[piv];
                if f != 0 {
                    for k in 0..ncol {
                        row[k] = (row[k] - f * v[k]).rem_euclid(p);
                    }
                }
            }
            basis.push((piv, v));
        }
    }
    let mut t: Vec<i64> = target.iter().map(|x| x.rem_euclid(p)).collect();
    reduce(&mut t, &basis);
    t.iter().all(|&x| x == 0)
}

struct SliceCounts {
    trials: usize,
    two_positions: usize,
    in_span: [usize; 3],
    tested: [usize; 3],
    bad_tested: [usize; 3],
    bad_in_span: [usize; 3],
}

const PRIMES: [i64; 3] = [2, 3, 1_000_003];

/// Test of lem:generic-slice-replacement for m = 2 and S empty.
fn test_slices(rng: &mut Rng, kind: Kind, n_pts: usize, n_sq: usize, cnt: &mut SliceCounts) {
    let mut c = Conf::new(kind);
    let keys: Vec<f64> = loop {
        let ks: Vec<f64> = (0..n_pts).map(|_| rng.unit()).collect();
        let mut sorted = ks.clone();
        sorted.sort_by(|x, y| x.partial_cmp(y).unwrap());
        if sorted.windows(2).all(|w| w[1] - w[0] > 1e-4) {
            break ks;
        }
    };
    for &k in &keys {
        c.add(k);
    }
    let pts: Vec<usize> = (0..n_pts).collect();
    random_relations(&mut c, rng, &pts);
    let qe = rng.coin(); // for G: the orbit of the pairs with E = qe
    let in_q = |c: &Conf, x: usize, y: usize| -> bool { c.lt(x, y) && (c.kind == Kind::Hyper || c.get_e(x, y) == qe) };
    // v: a sum of random squares of Q (every square is balanced)
    let mut v: HashMap<(usize, usize), i64> = HashMap::new();
    let mut made = 0;
    let mut tries = 0;
    while made < n_sq && tries < 10_000 {
        tries += 1;
        let (x1, x2, y1, y2) = (rng.below(n_pts), rng.below(n_pts), rng.below(n_pts), rng.below(n_pts));
        let mut d = vec![x1, x2, y1, y2];
        d.sort();
        d.dedup();
        if d.len() < 4 {
            continue;
        }
        if !(in_q(&c, x1, y1) && in_q(&c, x1, y2) && in_q(&c, x2, y1) && in_q(&c, x2, y2)) {
            continue;
        }
        let coef = [-3i64, -2, -1, 1, 2, 3][rng.below(6)];
        for (x, y, sg) in [(x1, y1, 1), (x2, y1, -1), (x1, y2, -1), (x2, y2, 1)] {
            *v.entry((x, y)).or_insert(0) += coef * sg;
        }
        made += 1;
    }
    v.retain(|_, x| *x != 0);
    if v.is_empty() {
        return;
    }
    // atoms and positions
    let mut first = vec![false; c.n()];
    let mut second = vec![false; c.n()];
    for &(x, y) in v.keys() {
        first[x] = true;
        second[y] = true;
    }
    let atoms: Vec<usize> = (0..c.n()).filter(|&x| first[x] || second[x]).collect();
    let both: Vec<usize> = atoms.iter().cloned().filter(|&x| first[x] && second[x]).collect();
    let z = if !both.is_empty() && rng.coin() { both[rng.below(both.len())] } else { atoms[rng.below(atoms.len())] };
    cnt.trials += 1;
    if first[z] && second[z] {
        cnt.two_positions += 1;
    }
    for bad in [false, true] {
        if bad && kind == Kind::Graph {
            continue;
        }
        let mut c2 = c.clone();
        let with_z = rng.coin();
        let special = if bad {
            let others: Vec<usize> = atoms.iter().cloned().filter(|&x| x != z).collect();
            Some(others[rng.below(others.len())])
        } else {
            None
        };
        let z2 = twin_above(&mut c2, z, with_z, special);
        let h = |x: usize| if x == z { z2 } else { x };
        // u = h(v) - v
        let mut u: HashMap<(usize, usize), i64> = HashMap::new();
        for (&(x, y), &val) in &v {
            *u.entry((h(x), h(y))).or_insert(0) += val;
            *u.entry((x, y)).or_insert(0) -= val;
        }
        u.retain(|_, x| *x != 0);
        // the window X: all points and z2; coordinates: pairs of Q inside X
        let xs: Vec<usize> = (0..c2.n()).collect();
        let mut index: HashMap<(usize, usize), usize> = HashMap::new();
        for &x in &xs {
            for &y in &xs {
                if x != y && in_q(&c2, x, y) {
                    let k = index.len();
                    index.insert((x, y), k);
                }
            }
        }
        // the cogs of Q inside X: squares sq(x, x'; y, y') of exchangeable pairs
        let mut rows: Vec<Vec<i64>> = vec![];
        for &x in &xs {
            for &x2 in &xs {
                if !(x < x2) {
                    continue;
                }
                for &y in &xs {
                    for &y2 in &xs {
                        if !(y < y2) || y == x || y == x2 || y2 == x || y2 == x2 {
                            continue;
                        }
                        if !(in_q(&c2, x, y) && in_q(&c2, x, y2) && in_q(&c2, x2, y) && in_q(&c2, x2, y2)) {
                            continue;
                        }
                        if !duo_pair(&c2, &[], &[x, y], &[x2, y2]) {
                            continue;
                        }
                        let mut row = vec![0i64; index.len()];
                        row[index[&(x, y)]] += 1;
                        row[index[&(x2, y)]] -= 1;
                        row[index[&(x, y2)]] -= 1;
                        row[index[&(x2, y2)]] += 1;
                        rows.push(row);
                    }
                }
            }
        }
        let mut target = vec![0i64; index.len()];
        for (&(x, y), &val) in &u {
            target[index[&(x, y)]] = val;
        }
        for (pi, &p) in PRIMES.iter().enumerate() {
            if target.iter().all(|&x| x.rem_euclid(p) == 0) {
                continue;
            }
            let ok = in_span(&rows, &target, p);
            if !bad {
                cnt.tested[pi] += 1;
                if ok {
                    cnt.in_span[pi] += 1;
                }
            } else {
                cnt.bad_tested[pi] += 1;
                if ok {
                    cnt.bad_in_span[pi] += 1;
                }
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let trials: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(2000);
    let seed: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(20261204);
    let mut rng = Rng(seed);
    println!("checkB_twin_rule: trials = {trials}, seed = {seed}");
    println!();
    println!("Test 1 (lem:twin-rule-cogs): (a, b) exchangeable over S u {{z}}, z' in tau(D_0).");
    for kind in [Kind::Graph, Kind::Hyper] {
        let mut cnt = CogsCounts { trials: 0, generator_ok: 0, t2_ok: 0, conclusion_ok: 0, formula_ok: 0, bad_trials: 0, bad_conclusion_ok: 0 };
        for _ in 0..trials {
            let s_n = rng.below(3);
            let m = 2 + rng.below(3);
            let i = 1 + rng.below(m);
            let n_extra = rng.below(4);
            test_cogs(&mut rng, kind, s_n, m, i, n_extra, &mut cnt);
        }
        println!(
            "  {:?}: configurations {} | generator gives a pair of a duo orbit of Theta: {} | (t2) holds for z': {} | conclusion (pair in a duo orbit of Q): {} | formula (eq:twin-rule-cog): {}",
            kind, cnt.trials, cnt.generator_ok, cnt.t2_ok, cnt.conclusion_ok, cnt.formula_ok
        );
        if kind == Kind::Hyper {
            println!(
                "  {:?}, negative control (rule without (t4)): configurations {} | conclusion holds: {}",
                kind, cnt.bad_trials, cnt.bad_conclusion_ok
            );
        }
    }
    println!();
    println!("Test 2 (lem:generic-slice-replacement, m = 2, S empty): is h(v) - v a combination of cogs with atoms in D_0 u {{z'}}?");
    for kind in [Kind::Graph, Kind::Hyper] {
        let mut cnt = SliceCounts { trials: 0, two_positions: 0, in_span: [0; 3], tested: [0; 3], bad_tested: [0; 3], bad_in_span: [0; 3] };
        for _ in 0..(trials / 4).max(1) {
            let n_pts = 5 + rng.below(4);
            let n_sq = 1 + rng.below(4);
            test_slices(&mut rng, kind, n_pts, n_sq, &mut cnt);
        }
        println!("  {:?}: vectors {} (z with two positions: {})", kind, cnt.trials, cnt.two_positions);
        for (pi, &p) in PRIMES.iter().enumerate() {
            println!("    F_{}: in the span: {} of {}", p, cnt.in_span[pi], cnt.tested[pi]);
        }
        if kind == Kind::Hyper {
            println!("  {:?}, negative control (rule without (t4)):", kind);
            for (pi, &p) in PRIMES.iter().enumerate() {
                println!("    F_{}: in the span: {} of {}", p, cnt.bad_in_span[pi], cnt.bad_tested[pi]);
            }
        }
    }
}
