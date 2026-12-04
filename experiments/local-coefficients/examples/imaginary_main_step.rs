//! Tests the imaginary main step on finite windows (proof/11b-imaginaries-main-step.md).
//!
//! For an orbit Q of increasing m-tuples (base S = empty) and a finite set T of
//! points, the program computes
//!
//!   BLin^loc(Q) n Lin(Q_T): the vectors on the tuples of Q with entries in T
//!   whose sums over the classes of R_1, ..., R_m vanish,
//!
//! where (a, b) is in R_j if a and b agree outside position j and b_j lies in the
//! minimal block of a_j over the other entries of a. Then it tests whether each
//! basis vector is a linear combination of cogs whose entries lie in a finite
//! window W that contains T. A positive answer is a certificate that the vector
//! lies in Cog(Q). The duo pairs (a, b) are recognised by the criterion: all 2m
//! points are distinct and b_j lies in the minimal block of a_j over the other
//! 2m - 2 points, for every j (see Section 6 of the report).
//!
//! As a control, it also tests the balanced vectors (sums over "all but one
//! coordinate equal" vanish) that are not in BLin^loc: none of them may lie in
//! the span of the cogs, since every cog lies in BLin^loc.
//!
//! It also records whether the support of each tested vector (split by
//! Xi-classes) satisfies the pivot property (P) of the report: some position i
//! such that the minimal blocks of the i-th entries over their partners have a
//! common point in the infinite structure. The same test is made for random
//! subsets of Q_T, as a control of the test itself.
//!
//! Models (finite windows of homogeneous structures):
//!   ce K       the convexly ordered equivalence relation, with K extra generic
//!              linear orders (K = 0: KPT Theorem 6.6; K >= 1: free
//!              superposition, Bodirsky, EJC 21(2) 2014, Theorem 1.3)
//!   cepat 2    as ce 2, with T built around four classes and a pattern of the
//!              two extra orders in which no position is extremal in both
//!              (CLASSES is the noise of the values of the extra orders)
//!   permpat 1  the universal homogeneous permutation (one class, one extra
//!              order), with T built around the pattern 2413 (CLASSES is the
//!              noise); a structure with least supports, as a control
//!   crel G     the convexly ordered binary branching C-relation; G = 1 adds a
//!              generic graph (CLASSES is the depth of the binary tree and
//!              PER_CLASS the size of T)
//!
//! Usage: imaginary_main_step MODEL K M CLASSES PER_CLASS EXTRA TRIALS SEED FIELD
//!   FIELD is 2, 3 or q. Environment: ONLY_KEY=k1,k2,... restricts the test to
//!   one orbit (its type key); SHOW_KEYS, DEBUG_PIVOT and DEBUG_RANDOM print
//!   details to the standard error.
use local_coefficients::field::{Field, Fp, Rng, F2, Q};
use local_coefficients::linalg::{nullspace, Quotient, SparseRow};
use std::collections::{BTreeMap, BTreeSet};

/// A finite window of a homogeneous structure with a linear order.
trait Model {
    fn n(&self) -> usize;
    /// The linear order of the structure (tuples are increasing in it).
    fn lt(&self, x : usize, y : usize) -> bool;
    /// A key for the isomorphism type of an increasing tuple.
    fn tuple_type(&self, a : &[usize]) -> Vec<i64>;
    /// Whether y lies in the minimal block of z over the finite set x
    /// (with y != z and y, z not in x).
    fn in_block(&self, z : usize, y : usize, x : &[usize]) -> bool;
    /// A key of the Xi-class of a tuple (Xi = R_1 v ... v R_m), for the models
    /// where it is known; tuples with equal keys lie in one Xi-class.
    fn xi_key(&self, a : &[usize]) -> Vec<i64>;
    /// Whether the minimal blocks of the points z over the sets x, for the given
    /// pairs (z, x), have a common point in the infinite structure.
    fn common_point(&self, rows : &[(usize, Vec<usize>)]) -> bool;
}

/// The convexly ordered equivalence relation with k extra generic orders. A
/// point has a class and a position; the order is lexicographic. The extra
/// orders are given by ranks.
struct Ce {
    class : Vec<usize>,
    pos : Vec<usize>,
    ranks : Vec<Vec<usize>>,
}

impl Model for Ce {
    fn xi_key(&self, a : &[usize]) -> Vec<i64> {
        a.iter().map(|&x| self.class[x] as i64).collect()
    }
    fn common_point(&self, rows : &[(usize, Vec<usize>)]) -> bool {
        // All points in one class; then the open intervals cut out by the
        // other points must intersect, in the order inside the class and in
        // every extra order. The class is dense and the extra orders are
        // generic, so this is also sufficient.
        let c = self.class[rows[0].0];
        if rows.iter().any(|(z, _)| self.class[*z] != c) {
            return false;
        }
        let interval = |key : &dyn Fn(usize) -> i64, z : usize, x : &[usize], only_class : bool| -> (i64, i64) {
            let mut lo = i64::MIN;
            let mut hi = i64::MAX;
            for &p in x {
                if only_class && self.class[p] != c {
                    continue;
                }
                let v = key(p);
                if v < key(z) {
                    lo = lo.max(v);
                } else {
                    hi = hi.min(v);
                }
            }
            (lo, hi)
        };
        let mut orders : Vec<(Box<dyn Fn(usize) -> i64 + '_>, bool)> = vec![(Box::new(|p : usize| self.pos[p] as i64), true)];
        for r in &self.ranks {
            orders.push((Box::new(move |p : usize| r[p] as i64), false));
        }
        for (key, only_class) in &orders {
            let mut lo = i64::MIN;
            let mut hi = i64::MAX;
            for (z, x) in rows {
                let (l, h) = interval(key.as_ref(), *z, x, *only_class);
                lo = lo.max(l);
                hi = hi.min(h);
            }
            if lo >= hi {
                return false;
            }
        }
        true
    }
    fn n(&self) -> usize {
        self.class.len()
    }
    fn lt(&self, x : usize, y : usize) -> bool {
        (self.class[x], self.pos[x]) < (self.class[y], self.pos[y])
    }
    fn tuple_type(&self, a : &[usize]) -> Vec<i64> {
        let mut key = Vec::new();
        for w in a.windows(2) {
            key.push((self.class[w[0]] == self.class[w[1]]) as i64);
        }
        for r in &self.ranks {
            for i in 0..a.len() {
                key.push(a.iter().filter(|&&b| r[b] < r[a[i]]).count() as i64);
            }
        }
        key
    }
    fn in_block(&self, z : usize, y : usize, x : &[usize]) -> bool {
        if self.class[y] != self.class[z] {
            return false;
        }
        let between = |r : &dyn Fn(usize) -> (usize, usize), p : usize| {
            let (lo, hi) = if r(z) < r(y) { (r(z), r(y)) } else { (r(y), r(z)) };
            lo < r(p) && r(p) < hi
        };
        let main = |p : usize| (self.class[p], self.pos[p]);
        for &p in x {
            if self.class[p] == self.class[z] && between(&main, p) {
                return false;
            }
            for r in &self.ranks {
                let rr = |q : usize| (r[q], 0);
                if between(&rr, p) {
                    return false;
                }
            }
        }
        true
    }
}

/// The convexly ordered binary branching C-relation: leaves of the complete
/// binary tree of a given depth, with the lexicographic order. Optionally a
/// generic graph.
struct CRel {
    bits : Vec<u64>,
    depth : u32,
    adj : Option<Vec<Vec<bool>>>,
}

impl CRel {
    fn lcp(&self, x : usize, y : usize) -> u32 {
        let d = self.bits[x] ^ self.bits[y];
        if d == 0 {
            return self.depth;
        }
        let top = 63 - d.leading_zeros();
        self.depth - 1 - top
    }
}

impl CRel {
    /// The cone K_x(z): the prefix of z of length max lcp(z, p) + 1.
    fn cone(&self, z : usize, x : &[usize]) -> (u32, u64) {
        let len = x.iter().map(|&p| self.lcp(z, p) + 1).max().unwrap_or(0);
        let prefix = if len == 0 { 0 } else { self.bits[z] >> (self.depth - len) };
        (len, prefix)
    }
}

impl Model for CRel {
    fn xi_key(&self, a : &[usize]) -> Vec<i64> {
        let mut key = Vec::new();
        for j in 0..a.len() {
            let (len, prefix) = self.cone(a[j], &without(a, j));
            key.push(len as i64);
            key.push(prefix as i64);
        }
        key
    }
    fn common_point(&self, rows : &[(usize, Vec<usize>)]) -> bool {
        // The cones are nested or disjoint; they must all contain the deepest.
        let cones : Vec<(u32, u64)> = rows.iter().map(|(z, x)| self.cone(*z, x)).collect();
        let &(dl, dp) = cones.iter().max_by_key(|c| c.0).unwrap();
        for &(l, p) in &cones {
            if (dp >> (dl - l)) != p {
                return false;
            }
        }
        if let Some(adj) = &self.adj {
            // The required adjacency to each partner must be consistent.
            let mut need : BTreeMap<usize, bool> = BTreeMap::new();
            for (z, x) in rows {
                for &p in x {
                    if let Some(&e) = need.get(&p) {
                        if e != adj[*z][p] {
                            return false;
                        }
                    }
                    need.insert(p, adj[*z][p]);
                }
            }
        }
        true
    }
    fn n(&self) -> usize {
        self.bits.len()
    }
    fn lt(&self, x : usize, y : usize) -> bool {
        self.bits[x] < self.bits[y]
    }
    fn tuple_type(&self, a : &[usize]) -> Vec<i64> {
        let l : Vec<u32> = a.windows(2).map(|w| self.lcp(w[0], w[1])).collect();
        let mut key : Vec<i64> = l.iter().map(|&x| l.iter().filter(|&&y| y < x).count() as i64).collect();
        if let Some(adj) = &self.adj {
            for i in 0..a.len() {
                for j in i + 1..a.len() {
                    key.push(adj[a[i]][a[j]] as i64);
                }
            }
        }
        key
    }
    fn in_block(&self, z : usize, y : usize, x : &[usize]) -> bool {
        let m = x.iter().map(|&p| self.lcp(z, p)).max();
        if let Some(m) = m {
            if self.lcp(y, z) <= m {
                return false;
            }
        }
        if let Some(adj) = &self.adj {
            for &p in x {
                if adj[y][p] != adj[z][p] {
                    return false;
                }
            }
        }
        true
    }
}

fn random_permutation(n : usize, rng : &mut Rng) -> Vec<usize> {
    let mut p : Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        let j = rng.below(i + 1);
        p.swap(i, j);
    }
    p
}

/// A window of the convexly ordered equivalence relation: `classes` classes with
/// `per_class` points of T each, and `extra` further points in random places
/// (old classes or new classes). The points of T come first.
fn ce_window(k : usize, classes : usize, per_class : usize, extra : usize, rng : &mut Rng) -> (Ce, usize) {
    let mut class = Vec::new();
    let mut pos = Vec::new();
    for c in 0..classes {
        for _ in 0..per_class {
            class.push(2 * c + 1);
            pos.push(rng.below(1000));
        }
    }
    let t = class.len();
    for _ in 0..extra {
        // An old class (odd number) or a new class between old ones (even).
        let c = rng.below(2 * classes + 1);
        class.push(c);
        pos.push(rng.below(1000));
    }
    let n = class.len();
    // Make the positions distinct inside each class.
    for i in 0..n {
        pos[i] = pos[i] * 64 + i;
    }
    let ranks = (0..k).map(|_| random_permutation(n, rng)).collect();
    (Ce { class, pos, ranks }, t)
}

/// A window of the convexly ordered equivalence relation with two extra orders,
/// built around a pattern of four classes in which no position is extremal in
/// both extra orders. The points of T lie in the four classes, with values of the
/// extra orders near the centres of the pattern (with noise, so that the blocks
/// interleave). The extra points are random.
fn ce_pattern_window(per_class : usize, extra : usize, noise : usize, rng : &mut Rng) -> (Ce, usize) {
    // Ranks of the four positions in the two extra orders.
    let centre2 = [1usize, 4, 2, 3];
    let centre3 = [2usize, 3, 1, 4];
    let scale = 10usize;
    let mut class = Vec::new();
    let mut pos = Vec::new();
    let mut v2 = Vec::new();
    let mut v3 = Vec::new();
    for j in 0..4 {
        for _ in 0..per_class {
            class.push(2 * j + 1);
            pos.push(rng.below(1000));
            v2.push(centre2[j] * scale * 4 + rng.below(2 * noise + 1) * 4);
            v3.push(centre3[j] * scale * 4 + rng.below(2 * noise + 1) * 4);
        }
    }
    let t = class.len();
    for _ in 0..extra {
        class.push(rng.below(9));
        pos.push(rng.below(1000));
        v2.push(rng.below(6 * scale * 4));
        v3.push(rng.below(6 * scale * 4));
    }
    let n = class.len();
    for i in 0..n {
        pos[i] = pos[i] * 64 + i;
    }
    let rank_of = |v : &Vec<usize>| -> Vec<usize> {
        let mut idx : Vec<usize> = (0..n).collect();
        idx.sort_by_key(|&i| (v[i], i));
        let mut r = vec![0; n];
        for (k, &i) in idx.iter().enumerate() {
            r[i] = k;
        }
        r
    };
    let ranks = vec![rank_of(&v2), rank_of(&v3)];
    (Ce { class, pos, ranks }, t)
}

/// A window of the universal homogeneous permutation (one class, one extra
/// order), built around the pattern 2413, in which no position is extremal in
/// both orders. This structure has least supports; it is a control for the pivot
/// property (P).
fn perm_pattern_window(per_pos : usize, extra : usize, noise : usize, rng : &mut Rng) -> (Ce, usize) {
    let centre1 = [1usize, 2, 3, 4];
    let centre2 = [2usize, 4, 1, 3];
    let scale = 40usize;
    let mut v1 = Vec::new();
    let mut v2 = Vec::new();
    for j in 0..4 {
        for _ in 0..per_pos {
            v1.push(centre1[j] * scale * 4 + rng.below(2 * noise + 1) * 4);
            v2.push(centre2[j] * scale * 4 + rng.below(2 * noise + 1) * 4);
        }
    }
    let t = v1.len();
    for _ in 0..extra {
        v1.push(rng.below(6 * scale * 4));
        v2.push(rng.below(6 * scale * 4));
    }
    let n = v1.len();
    let rank_of = |v : &Vec<usize>| -> Vec<usize> {
        let mut idx : Vec<usize> = (0..n).collect();
        idx.sort_by_key(|&i| (v[i], i));
        let mut r = vec![0; n];
        for (k, &i) in idx.iter().enumerate() {
            r[i] = k;
        }
        r
    };
    let pos = rank_of(&v1);
    let ranks = vec![rank_of(&v2)];
    (Ce { class : vec![1; n], pos, ranks }, t)
}

/// A window of the C-relation: `t` random leaves of T, then `extra` more.
fn crel_window(graph : bool, depth : u32, t : usize, extra : usize, rng : &mut Rng) -> (CRel, usize) {
    let mut seen = BTreeSet::new();
    let mut bits = Vec::new();
    while bits.len() < t + extra {
        let b = rng.next_u64() & ((1u64 << depth) - 1);
        if seen.insert(b) {
            bits.push(b);
        }
    }
    let n = bits.len();
    let adj = if graph {
        let mut a = vec![vec![false; n]; n];
        for i in 0..n {
            for j in i + 1..n {
                let e = rng.coin();
                a[i][j] = e;
                a[j][i] = e;
            }
        }
        Some(a)
    } else {
        None
    };
    (CRel { bits, depth, adj }, t)
}

/// All increasing m-tuples of the given points.
fn increasing_tuples(model : &dyn Model, points : &[usize], m : usize) -> Vec<Vec<usize>> {
    let mut sorted = points.to_vec();
    sorted.sort_by(|&x, &y| if model.lt(x, y) { std::cmp::Ordering::Less } else if model.lt(y, x) { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Equal });
    let mut out = Vec::new();
    let mut current = Vec::new();
    fn rec(sorted : &[usize], start : usize, m : usize, current : &mut Vec<usize>, out : &mut Vec<Vec<usize>>) {
        if current.len() == m {
            out.push(current.clone());
            return;
        }
        for i in start..sorted.len() {
            current.push(sorted[i]);
            rec(sorted, i + 1, m, current, out);
            current.pop();
        }
    }
    rec(&sorted, 0, m, &mut current, &mut out);
    out
}

fn without(a : &[usize], j : usize) -> Vec<usize> {
    a.iter().enumerate().filter(|(i, _)| *i != j).map(|(_, &x)| x).collect()
}

/// R_j: b agrees with a outside j and b_j is a_j or lies in the minimal block of
/// a_j over the other entries of a.
fn related(model : &dyn Model, a : &[usize], b : &[usize], j : usize) -> bool {
    for i in 0..a.len() {
        if i != j && a[i] != b[i] {
            return false;
        }
    }
    a[j] == b[j] || model.in_block(a[j], b[j], &without(a, j))
}

#[derive(Default, Debug)]
struct Counts {
    orbits : usize,
    loc_dim : usize,
    certified : usize,
    balanced_extra : usize,
    control_failures : usize,
    cogs : usize,
    parts : usize,
    parts_without_pivot : usize,
    certified_without_pivot : usize,
    random_parts : usize,
    random_parts_without_pivot : usize,
}

fn test_orbit<F : Field>(model : &dyn Model, t : usize, m : usize, key : &[i64], counts : &mut Counts) {
    let n = model.n();
    let all : Vec<usize> = (0..n).collect();
    let tpoints : Vec<usize> = (0..t).collect();
    let q_w : Vec<Vec<usize>> = increasing_tuples(model, &all, m).into_iter().filter(|a| model.tuple_type(a) == key).collect();
    let index : BTreeMap<Vec<usize>, u32> = q_w.iter().enumerate().map(|(i, a)| (a.clone(), i as u32)).collect();
    let q_t : Vec<Vec<usize>> = q_w.iter().filter(|a| a.iter().all(|&x| x < t)).cloned().collect();
    let _ = tpoints;
    if q_t.len() < 2 {
        return;
    }
    // The constraints of BLin^loc and of BLin on Lin(Q_T).
    let mut loc_rows : BTreeSet<Vec<usize>> = BTreeSet::new();
    let mut bal_rows : BTreeSet<Vec<usize>> = BTreeSet::new();
    for a in &q_t {
        for j in 0..m {
            let class : Vec<usize> = (0..q_t.len()).filter(|&i| related(model, a, &q_t[i], j)).collect();
            loc_rows.insert(class);
            let fiber : Vec<usize> = (0..q_t.len()).filter(|&i| (0..m).all(|l| l == j || q_t[i][l] == a[l])).collect();
            bal_rows.insert(fiber);
        }
    }
    let to_dense = |rows : &BTreeSet<Vec<usize>>| -> Vec<Vec<F>> {
        rows.iter().map(|r| {
            let mut v = vec![F::zero(); q_t.len()];
            for &i in r {
                v[i] = F::one();
            }
            v
        }).collect()
    };
    let loc = nullspace(&to_dense(&loc_rows), q_t.len());
    let bal = nullspace(&to_dense(&bal_rows), q_t.len());
    if loc.is_empty() && bal.is_empty() {
        return;
    }
    counts.orbits += 1;
    // The cogs with entries in the window.
    let mut quotient : Quotient<F> = Quotient::new();
    for a in &q_w {
        let cands : Vec<Vec<usize>> = (0..m).map(|j| {
            let rest = without(a, j);
            (0..n).filter(|&y| y != a[j] && !a.contains(&y) && model.in_block(a[j], y, &rest)).collect()
        }).collect();
        if cands.iter().any(|c| c.is_empty()) {
            continue;
        }
        let mut choice = vec![0usize; m];
        loop {
            let b : Vec<usize> = (0..m).map(|j| cands[j][choice[j]]).collect();
            let mut points : Vec<usize> = a.iter().chain(b.iter()).copied().collect();
            points.sort();
            points.dedup();
            let duo = points.len() == 2 * m && (0..m).all(|j| {
                let others : Vec<usize> = a.iter().chain(b.iter()).copied().filter(|&p| p != a[j] && p != b[j]).collect();
                model.in_block(a[j], b[j], &others)
            });
            if duo {
                let mut row : SparseRow<F> = SparseRow::new();
                let mut ok = true;
                for mask in 0..(1usize << m) {
                    let c : Vec<usize> = (0..m).map(|j| if mask >> j & 1 == 1 { b[j] } else { a[j] }).collect();
                    match index.get(&c) {
                        Some(&i) => {
                            let sign = if mask.count_ones() % 2 == 0 { F::one() } else { F::one().neg() };
                            row.insert(i, sign);
                        }
                        None => ok = false,
                    }
                }
                assert!(ok, "a mixed tuple of a duo pair is not in Q");
                quotient.insert(&row);
                counts.cogs += 1;
            }
            let mut i = 0;
            loop {
                if i == m {
                    break;
                }
                choice[i] += 1;
                if choice[i] < cands[i].len() {
                    break;
                }
                choice[i] = 0;
                i += 1;
            }
            if i == m {
                break;
            }
        }
    }
    let lift = |v : &Vec<F>| -> SparseRow<F> {
        let mut row = SparseRow::new();
        for (i, x) in v.iter().enumerate() {
            if !x.is_zero() {
                row.insert(index[&q_t[i]], x.clone());
            }
        }
        row
    };
    counts.loc_dim += loc.len();
    // Besides the basis, test random combinations of it (larger supports). They
    // lie in the span of the cogs if the basis does; here only the pivot
    // property of their supports is recorded.
    let mut tested : Vec<Vec<F>> = loc.clone();
    let mut rng = Rng::new(q_t.len() as u64 * 7919 + loc.len() as u64);
    for _ in 0..20 {
        let mut v = vec![F::zero(); q_t.len()];
        for b in &loc {
            let c = F::random(&mut rng);
            for i in 0..q_t.len() {
                v[i] = v[i].add(&c.mul(&b[i]));
            }
        }
        if v.iter().any(|x| !x.is_zero()) {
            tested.push(v);
        }
    }
    let basis_len = loc.len();
    // Random subsets of Q_T (not supports of balanced vectors): pivot property.
    {
        let mut rs = Rng::new(q_t.len() as u64 * 104729 + 17);
        for _ in 0..50 {
            let f : Vec<usize> = (0..q_t.len()).filter(|_| rs.coin()).collect();
            if f.is_empty() {
                continue;
            }
            let mut parts : BTreeMap<Vec<i64>, Vec<usize>> = BTreeMap::new();
            for &i in &f {
                parts.entry(model.xi_key(&q_t[i])).or_default().push(i);
            }
            for part in parts.values() {
                counts.random_parts += 1;
                let mut found = false;
                for pos in 0..m {
                    let mut rows : BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
                    for &i in part {
                        rows.entry(q_t[i][pos]).or_default().extend(without(&q_t[i], pos));
                    }
                    let rows : Vec<(usize, Vec<usize>)> = rows.into_iter().map(|(z, x)| (z, x.into_iter().collect())).collect();
                    if model.common_point(&rows) {
                        found = true;
                        break;
                    }
                }
                if !found {
                    counts.random_parts_without_pivot += 1;
                }
                if std::env::var("DEBUG_RANDOM").is_ok() && part.len() >= 6 && counts.random_parts < 3 {
                    eprintln!("random part with {} tuples; pivot {}", part.len(), found);
                    for &i in part {
                        eprintln!("  tuple {:?} type {:?}", q_t[i], model.tuple_type(&q_t[i]));
                    }
                    for pos in 0..m {
                        let mut rows : BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
                        for &i in part {
                            rows.entry(q_t[i][pos]).or_default().extend(without(&q_t[i], pos));
                        }
                        let rows : Vec<(usize, Vec<usize>)> = rows.into_iter().map(|(z, x)| (z, x.into_iter().collect())).collect();
                        eprintln!("  position {}: rows {:?} common {}", pos, rows, model.common_point(&rows));
                    }
                }
            }
        }
    }
    for (index_v, v) in tested.iter().enumerate() {
        let is_basis = index_v < basis_len;
        let certified = quotient.contains(&lift(v));
        if certified && is_basis {
            counts.certified += 1;
        }
        // Split the support by Xi-classes, and test the pivot property (P).
        let mut parts : BTreeMap<Vec<i64>, Vec<usize>> = BTreeMap::new();
        for (i, x) in v.iter().enumerate() {
            if !x.is_zero() {
                parts.entry(model.xi_key(&q_t[i])).or_default().push(i);
            }
        }
        let mut no_pivot = false;
        for part in parts.values() {
            counts.parts += 1;
            let mut found = false;
            for pos in 0..m {
                let mut rows : BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
                for &i in part {
                    let a = &q_t[i];
                    rows.entry(a[pos]).or_default().extend(without(a, pos));
                }
                let rows : Vec<(usize, Vec<usize>)> = rows.into_iter().map(|(z, x)| (z, x.into_iter().collect())).collect();
                if model.common_point(&rows) {
                    found = true;
                    break;
                }
            }
            if !found {
                counts.parts_without_pivot += 1;
                no_pivot = true;
            }
            if std::env::var("DEBUG_PIVOT").is_ok() && !is_basis && part.len() > 8 {
                eprintln!("part with {} tuples, pivot found: {}", part.len(), found);
                for pos in 0..m {
                    let zs : BTreeSet<usize> = part.iter().map(|&i| q_t[i][pos]).collect();
                    eprintln!("  position {}: {} rows", pos, zs.len());
                }
            }
        }
        if no_pivot && certified {
            counts.certified_without_pivot += 1;
        }
    }
    // Control: balanced vectors outside BLin^loc must not be in the span.
    let loc_span = local_coefficients::linalg::span(&loc, q_t.len());
    for v in &bal {
        if !loc_span.contains(v) {
            counts.balanced_extra += 1;
            if quotient.contains(&lift(v)) {
                counts.control_failures += 1;
            }
        }
    }
}

fn run<F : Field>(args : &[String]) {
    let model_name = &args[1];
    let k : usize = args[2].parse().unwrap();
    let m : usize = args[3].parse().unwrap();
    let classes : usize = args[4].parse().unwrap();
    let per_class : usize = args[5].parse().unwrap();
    let extra : usize = args[6].parse().unwrap();
    let trials : usize = args[7].parse().unwrap();
    let seed : u64 = args[8].parse().unwrap();
    let mut rng = Rng::new(seed);
    let mut total = Counts::default();
    for _ in 0..trials {
        let (model, t) : (Box<dyn Model>, usize) = match model_name.as_str() {
            "ce" => {
                let (w, t) = ce_window(k, classes, per_class, extra, &mut rng);
                (Box::new(w), t)
            }
            "cepat" => {
                let (w, t) = ce_pattern_window(per_class, extra, classes, &mut rng);
                (Box::new(w), t)
            }
            "permpat" => {
                let (w, t) = perm_pattern_window(per_class, extra, classes, &mut rng);
                (Box::new(w), t)
            }
            "crel" => {
                let (w, t) = crel_window(k == 1, classes as u32, per_class, extra, &mut rng);
                (Box::new(w), t)
            }
            _ => panic!("unknown model"),
        };
        let tpoints : Vec<usize> = (0..t).collect();
        let keys : BTreeSet<Vec<i64>> = increasing_tuples(model.as_ref(), &tpoints, m).iter().map(|a| model.tuple_type(a)).collect();
        for key in keys {
            if let Ok(want) = std::env::var("ONLY_KEY") {
                let w : Vec<i64> = want.split(',').map(|x| x.parse().unwrap()).collect();
                if w != key {
                    continue;
                }
            }
            if std::env::var("SHOW_KEYS").is_ok() {
                eprintln!("orbit key {:?}", key);
            }
            test_orbit::<F>(model.as_ref(), t, m, &key, &mut total);
        }
    }
    println!("{} k={} m={} field={}: orbits {}, dim BLin^loc n Lin(Q_T) total {}, certified {}, cogs inserted {}, balanced vectors outside BLin^loc {}, of them in the cog span {}; Xi-parts {}, parts without a pivot {}, certified vectors with such a part {}; random subsets: parts {}, without a pivot {}",
        model_name, k, m, F::field_name(), total.orbits, total.loc_dim, total.certified, total.cogs, total.balanced_extra, total.control_failures, total.parts, total.parts_without_pivot, total.certified_without_pivot, total.random_parts, total.random_parts_without_pivot);
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    if args.len() < 10 {
        eprintln!("usage: imaginary_main_step MODEL K M CLASSES PER_CLASS EXTRA TRIALS SEED FIELD");
        return;
    }
    match args[9].as_str() {
        "2" => run::<F2>(&args),
        "3" => run::<Fp<3>>(&args),
        "q" => run::<Q>(&args),
        _ => panic!("field: 2, 3 or q"),
    }
}
