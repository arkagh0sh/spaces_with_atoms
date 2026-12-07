//! Independent check of `proof/13d-eppa-computations.md` (referee file
//! `proof/13d-eppa-computations-check.md`). This program uses nothing from the
//! crate: it has its own prime fields, linear algebra, canonical forms, keys
//! of local coefficients and enumerations.
//!
//! For an instance (g, S) of a reduct A of B (A without order, B with an
//! order) it computes three spaces inside V_S (the vectors on the d-subsets
//! of S):
//!   hatA : the local closure of W for A, reading (R2), coarse or refined keys
//!          (refined: conditions at ALL enumerations of each subset);
//!   hatB : the local closure of W for B, local coefficients of the note
//!          (orbits of increasing tuples and positions), computed from the
//!          versions of g;
//!   low  : the span of the images e(g), for all embeddings e of the support
//!          X of g into finite extensions S' of S, intersected with V_S.
//! Always low ⊆ W ∩ V_S ⊆ hatB ∩ hatA (no theorem is needed for these
//! inclusions). So low = hatA proves exactness, and hatB < hatA proves a
//! failure, without `cor:ramsey-main`.
//!
//! Usage:
//!   check13d_independent prop51            Proposition 5.1 of 13d
//!   check13d_independent run KIND P D K N KEYING [low=R] [t=T] [ext=E] [seed=X]
//!     KIND: set | graph | k3free | twograph; P: 2 | 3 | 5; KEYING: coarse |
//!     refined. All generators with exactly K points up to isomorphism and
//!     scalars, all structures S with exactly N points. low=R: for every
//!     failure and for every instance with index divisible by R, compute the
//!     lower bound with E random extensions (default 4) by T new points
//!     (default 3).

use std::collections::{HashMap, HashSet};

// ---------------------------------------------------------------------------
// Prime fields and linear algebra.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Fp {
    p : u32,
}

impl Fp {
    fn add(&self, a : u32, b : u32) -> u32 {
        (a + b) % self.p
    }
    fn sub(&self, a : u32, b : u32) -> u32 {
        (a + self.p - b) % self.p
    }
    fn mul(&self, a : u32, b : u32) -> u32 {
        (a * b) % self.p
    }
    fn inv(&self, a : u32) -> u32 {
        let mut r = 1u32;
        let mut base = a % self.p;
        let mut e = self.p - 2;
        while e > 0 {
            if e & 1 == 1 {
                r = self.mul(r, base);
            }
            base = self.mul(base, base);
            e >>= 1;
        }
        r
    }
}

/// Reduced row echelon form in place; returns the pivot columns.
fn rref(f : Fp, m : &mut Vec<Vec<u32>>, ncols : usize) -> Vec<usize> {
    let mut r = 0;
    let mut pivots = Vec::new();
    for c in 0..ncols {
        if r == m.len() {
            break;
        }
        let Some(i) = (r..m.len()).find(|&i| m[i][c] != 0) else { continue };
        m.swap(r, i);
        let inv = f.inv(m[r][c]);
        for x in m[r].iter_mut() {
            *x = f.mul(*x, inv);
        }
        for i in 0..m.len() {
            if i != r && m[i][c] != 0 {
                let t = m[i][c];
                for j in 0..ncols {
                    m[i][j] = f.sub(m[i][j], f.mul(t, m[r][j]));
                }
            }
        }
        pivots.push(c);
        r += 1;
    }
    m.truncate(r);
    pivots
}

fn rank(f : Fp, rows : &[Vec<u32>], ncols : usize) -> usize {
    let mut m = rows.to_vec();
    rref(f, &mut m, ncols).len()
}

fn nullspace(f : Fp, rows : &[Vec<u32>], ncols : usize) -> Vec<Vec<u32>> {
    let mut m = rows.to_vec();
    let piv = rref(f, &mut m, ncols);
    let is_piv : HashSet<usize> = piv.iter().copied().collect();
    let mut out = Vec::new();
    for fc in 0..ncols {
        if is_piv.contains(&fc) {
            continue;
        }
        let mut x = vec![0u32; ncols];
        x[fc] = 1;
        for (i, &pc) in piv.iter().enumerate() {
            x[pc] = f.sub(0, m[i][fc]);
        }
        out.push(x);
    }
    out
}

fn dot(f : Fp, a : &[u32], b : &[u32]) -> u32 {
    a.iter().zip(b).fold(0, |s, (x, y)| f.add(s, f.mul(*x, *y)))
}

/// An echelon basis with rows sorted by pivot (not fully reduced).
struct Echelon {
    rows : Vec<(usize, Vec<u32>)>,
}

impl Echelon {
    fn new() -> Echelon {
        Echelon { rows : Vec::new() }
    }
    fn insert(&mut self, f : Fp, mut v : Vec<u32>) -> bool {
        for (c, r) in &self.rows {
            if v[*c] != 0 {
                let t = v[*c];
                for j in *c..v.len() {
                    v[j] = f.sub(v[j], f.mul(t, r[j]));
                }
            }
        }
        let Some(c) = v.iter().position(|&x| x != 0) else { return false };
        let inv = f.inv(v[c]);
        for x in v.iter_mut() {
            *x = f.mul(*x, inv);
        }
        let pos = self.rows.iter().position(|(d, _)| *d > c).unwrap_or(self.rows.len());
        self.rows.insert(pos, (c, v));
        true
    }
}

// ---------------------------------------------------------------------------
// Structures. A structure is given by a graph on 0..n-1 (bit masks). For
// KIND = twograph the structure of A is the two-graph of the graph (triples
// with an odd number of edges), and the graph is one structure of B on it.
// For set the graph has no edges.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Set,
    Graph,
    K3Free,
    TwoGraph,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Str {
    n : usize,
    adj : Vec<u16>,
}

impl Str {
    fn empty(n : usize) -> Str {
        Str { n, adj : vec![0; n] }
    }
    fn e(&self, i : usize, j : usize) -> bool {
        (self.adj[i] >> j) & 1 == 1
    }
    fn set(&mut self, i : usize, j : usize, v : bool) {
        if v {
            self.adj[i] |= 1 << j;
            self.adj[j] |= 1 << i;
        } else {
            self.adj[i] &= !(1 << j);
            self.adj[j] &= !(1 << i);
        }
    }
    fn triple(&self, i : usize, j : usize, l : usize) -> bool {
        (self.e(i, j) as u8 + self.e(j, l) as u8 + self.e(i, l) as u8) % 2 == 1
    }
    fn has_triangle(&self) -> bool {
        for i in 0..self.n {
            for j in i + 1..self.n {
                for l in j + 1..self.n {
                    if self.e(i, j) && self.e(j, l) && self.e(i, l) {
                        return true;
                    }
                }
            }
        }
        false
    }
    /// The structure of A on the listed points, in the listed order.
    fn enc_a(&self, kind : Kind, list : &[usize]) -> u64 {
        let mut code = 0u64;
        let mut bit = 0;
        match kind {
            Kind::Set => {}
            Kind::Graph | Kind::K3Free => {
                for i in 0..list.len() {
                    for j in i + 1..list.len() {
                        if self.e(list[i], list[j]) {
                            code |= 1 << bit;
                        }
                        bit += 1;
                    }
                }
            }
            Kind::TwoGraph => {
                for i in 0..list.len() {
                    for j in i + 1..list.len() {
                        for l in j + 1..list.len() {
                            if self.triple(list[i], list[j], list[l]) {
                                code |= 1 << bit;
                            }
                            bit += 1;
                        }
                    }
                }
            }
        }
        code
    }
    /// The structure of B (the graph) on the listed points, in the listed
    /// order.
    fn enc_b(&self, list : &[usize]) -> u64 {
        let mut code = 0u64;
        let mut bit = 0;
        for i in 0..list.len() {
            for j in i + 1..list.len() {
                if self.e(list[i], list[j]) {
                    code |= 1 << bit;
                }
                bit += 1;
            }
        }
        code
    }
}

fn all_perms(k : usize) -> Vec<Vec<usize>> {
    if k == 0 {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    for p in all_perms(k - 1) {
        for pos in 0..=p.len() {
            let mut q = p.clone();
            q.insert(pos, k - 1);
            out.push(q);
        }
    }
    out
}

struct Perms {
    by_size : Vec<Vec<Vec<usize>>>,
}

impl Perms {
    fn new() -> Perms {
        Perms { by_size : (0..=7).map(all_perms).collect() }
    }
    fn of(&self, k : usize) -> &Vec<Vec<usize>> {
        &self.by_size[k]
    }
}

fn points(mask : u32) -> Vec<usize> {
    (0..32).filter(|&i| (mask >> i) & 1 == 1).collect()
}

fn subsets(n : usize, m : usize) -> Vec<u32> {
    (0u32..(1u32 << n)).filter(|x| x.count_ones() as usize == m).collect()
}

/// Canonical code of the A-structure of s (all points).
fn canon_a(kind : Kind, s : &Str, perms : &Perms) -> u64 {
    perms.of(s.n).iter().map(|p| s.enc_a(kind, p)).min().unwrap()
}

// ---------------------------------------------------------------------------
// Keys of local coefficients.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Keying {
    Coarse,
    Refined,
    Note,
}

type Key = (u8, u64, u32);

/// The sites of a structure with n points: m-subsets c with one enumeration
/// (coarse, note: increasing) or all enumerations (refined).
fn sites(n : usize, m : usize, keying : Keying, perms : &Perms) -> Vec<(u32, Vec<usize>)> {
    let mut out = Vec::new();
    for c in subsets(n, m) {
        let pts = points(c);
        if keying == Keying::Refined {
            for p in perms.of(m) {
                out.push((c, p.iter().map(|&i| pts[i]).collect()));
            }
        } else {
            out.push((c, pts));
        }
    }
    out
}

/// The orbit of the site (c, e).
fn orbit_key(kind : Kind, s : &Str, c : u32, e : &[usize], keying : Keying, perms : &Perms) -> Key {
    let m = e.len();
    match keying {
        Keying::Coarse => {
            let pts = points(c);
            let best = perms.of(m).iter().map(|p| s.enc_a(kind, &p.iter().map(|&i| pts[i]).collect::<Vec<_>>())).min().unwrap();
            (m as u8, best, 0)
        }
        Keying::Refined => (m as u8, s.enc_a(kind, e), 1),
        Keying::Note => (m as u8, s.enc_b(&points(c)), 2),
    }
}

/// The orbit of the pair (a, site (c, e)).
fn pair_key(kind : Kind, s : &Str, a : u32, c : u32, e : &[usize], keying : Keying, perms : &Perms) -> Key {
    let pa = points(a);
    match keying {
        Keying::Coarse => {
            let mut best : Option<(u64, u32)> = None;
            for p in perms.of(pa.len()) {
                let list : Vec<usize> = p.iter().map(|&i| pa[i]).collect();
                let code = s.enc_a(kind, &list);
                let mark = list.iter().enumerate().filter(|(_, x)| (c >> **x) & 1 == 1).fold(0u32, |m, (i, _)| m | (1 << i));
                let cand = (code, mark);
                if best.is_none_or(|b| cand < b) {
                    best = Some(cand);
                }
            }
            let (code, mark) = best.unwrap();
            (pa.len() as u8, code, mark)
        }
        Keying::Refined => {
            let rest : Vec<usize> = pa.iter().copied().filter(|x| (c >> x) & 1 == 0).collect();
            let best = perms
                .of(rest.len())
                .iter()
                .map(|p| {
                    let mut list = e.to_vec();
                    list.extend(p.iter().map(|&i| rest[i]));
                    s.enc_a(kind, &list)
                })
                .min()
                .unwrap();
            (pa.len() as u8, best, (1u32 << e.len()) - 1)
        }
        Keying::Note => {
            let mark = pa.iter().enumerate().filter(|(_, x)| (c >> **x) & 1 == 1).fold(0u32, |m, (i, _)| m | (1 << i));
            (pa.len() as u8, s.enc_b(&pa), mark)
        }
    }
}

/// A generator: a structure on 0..k-1 and a vector on its d-subsets.
#[derive(Clone)]
struct Gen {
    s : Str,
    v : Vec<(u32, u32)>,
}

type Spaces = HashMap<Key, (Vec<Key>, Vec<Vec<u32>>)>;

/// The sets E_Q, spanned by the local coefficients of the generators.
fn e_spaces(f : Fp, kind : Kind, gens : &[Gen], d : usize, keying : Keying, perms : &Perms) -> Spaces {
    let mut raw : HashMap<Key, Vec<HashMap<Key, u32>>> = HashMap::new();
    for g in gens {
        for m in 0..=d {
            for (c, e) in sites(g.s.n, m, keying, perms) {
                let mut loc : HashMap<Key, u32> = HashMap::new();
                for &(a, x) in &g.v {
                    if c & !a != 0 {
                        continue;
                    }
                    let k = pair_key(kind, &g.s, a, c, &e, keying, perms);
                    let entry = loc.entry(k).or_insert(0);
                    *entry = f.add(*entry, x);
                }
                loc.retain(|_, x| *x != 0);
                if !loc.is_empty() {
                    raw.entry(orbit_key(kind, &g.s, c, &e, keying, perms)).or_default().push(loc);
                }
            }
        }
    }
    let mut out = HashMap::new();
    for (q, vecs) in raw {
        let mut keys : Vec<Key> = Vec::new();
        let mut index : HashMap<Key, usize> = HashMap::new();
        for v in &vecs {
            for k in v.keys() {
                if !index.contains_key(k) {
                    index.insert(*k, keys.len());
                    keys.push(*k);
                }
            }
        }
        let mut rows : Vec<Vec<u32>> = vecs
            .iter()
            .map(|v| {
                let mut r = vec![0; keys.len()];
                for (k, x) in v {
                    r[index[k]] = *x;
                }
                r
            })
            .collect();
        rref(f, &mut rows, keys.len());
        out.insert(q, (keys, rows));
    }
    out
}

/// The conditions of the local closure on V_S (columns: the d-subsets of S
/// in the order of `subsets`).
fn conditions(f : Fp, kind : Kind, s : &Str, d : usize, keying : Keying, sp : &Spaces, perms : &Perms) -> Vec<Vec<u32>> {
    let cols = subsets(s.n, d);
    let mut out = Vec::new();
    for m in 0..=d {
        for (c, e) in sites(s.n, m, keying, perms) {
            let q = orbit_key(kind, s, c, &e, keying, perms);
            let col_keys : Vec<Option<Key>> = cols.iter().map(|&a| (c & !a == 0).then(|| pair_key(kind, s, a, c, &e, keying, perms))).collect();
            let mut keys : Vec<Key> = Vec::new();
            let mut index : HashMap<Key, usize> = HashMap::new();
            let space = sp.get(&q);
            for k in col_keys.iter().flatten().chain(space.iter().flat_map(|(ks, _)| ks.iter())) {
                if !index.contains_key(k) {
                    index.insert(*k, keys.len());
                    keys.push(*k);
                }
            }
            if keys.is_empty() {
                continue;
            }
            let erows : Vec<Vec<u32>> = space
                .map(|(ks, rows)| {
                    rows.iter()
                        .map(|r| {
                            let mut x = vec![0; keys.len()];
                            for (j, val) in r.iter().enumerate() {
                                x[index[&ks[j]]] = *val;
                            }
                            x
                        })
                        .collect()
                })
                .unwrap_or_default();
            for form in nullspace(f, &erows, keys.len()) {
                let row : Vec<u32> = col_keys.iter().map(|k| k.map_or(0, |k| form[index[&k]])).collect();
                if row.iter().any(|&x| x != 0) {
                    out.push(row);
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Versions, generators, classes.
// ---------------------------------------------------------------------------

/// The structures of B on the points of x whose reduct is the structure of A
/// of x (as graphs on the same points).
fn presentations(kind : Kind, x : &Str) -> Vec<Str> {
    if kind != Kind::TwoGraph {
        return vec![x.clone()];
    }
    let mut out : Vec<Str> = Vec::new();
    for u in 0u32..(1 << x.n) {
        let mut y = x.clone();
        for i in 0..x.n {
            for j in i + 1..x.n {
                let switch = ((u >> i) & 1) != ((u >> j) & 1);
                if switch {
                    y.set(i, j, !x.e(i, j));
                }
            }
        }
        if !out.contains(&y) {
            out.push(y);
        }
    }
    out
}

/// The versions of a generator: every structure of B on the support, with
/// every numbering of the points (the order of B is the order of the new
/// numbers).
fn versions(kind : Kind, g : &Gen, perms : &Perms) -> Vec<Gen> {
    let mut seen : HashSet<(Str, Vec<(u32, u32)>)> = HashSet::new();
    let mut out = Vec::new();
    for y in presentations(kind, &g.s) {
        for p in perms.of(g.s.n) {
            // new point i is old point p[i]
            let mut z = Str::empty(g.s.n);
            for i in 0..g.s.n {
                for j in i + 1..g.s.n {
                    z.set(i, j, y.e(p[i], p[j]));
                }
            }
            let mut v : Vec<(u32, u32)> = g
                .v
                .iter()
                .map(|&(a, x)| ((0..g.s.n).filter(|&i| (a >> p[i]) & 1 == 1).fold(0u32, |m, i| m | (1 << i)), x))
                .collect();
            v.sort();
            if seen.insert((z.clone(), v.clone())) {
                out.push(Gen { s : z, v });
            }
        }
    }
    out
}

/// One structure (a graph presenting it) for each isomorphism type of the
/// structures of A with n points.
fn classes(kind : Kind, n : usize, perms : &Perms) -> Vec<Str> {
    if kind == Kind::Set {
        return vec![Str::empty(n)];
    }
    let mut graphs : HashMap<u64, Str> = HashMap::new();
    let gn = if kind == Kind::TwoGraph { n.saturating_sub(1) } else { n };
    let pairs : Vec<(usize, usize)> = (0..gn).flat_map(|i| (i + 1..gn).map(move |j| (i, j))).collect();
    for code in 0u64..(1u64 << pairs.len()) {
        let mut s = Str::empty(gn);
        for (b, &(i, j)) in pairs.iter().enumerate() {
            if (code >> b) & 1 == 1 {
                s.set(i, j, true);
            }
        }
        if kind == Kind::K3Free && s.has_triangle() {
            continue;
        }
        let c = canon_a(Kind::Graph, &s, perms);
        graphs.entry(c).or_insert(s);
    }
    if kind != Kind::TwoGraph {
        let mut v : Vec<(u64, Str)> = graphs.into_iter().collect();
        v.sort_by_key(|x| x.0);
        return v.into_iter().map(|x| x.1).collect();
    }
    // Two-graphs on n points: a graph on n - 1 points and an isolated point.
    let mut out : HashMap<u64, Str> = HashMap::new();
    for (_, g) in graphs {
        let mut s = Str::empty(n);
        for i in 0..gn {
            for j in i + 1..gn {
                s.set(i, j, g.e(i, j));
            }
        }
        let c = canon_a(Kind::TwoGraph, &s, perms);
        out.entry(c).or_insert(s);
    }
    let mut v : Vec<(u64, Str)> = out.into_iter().collect();
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}

/// The automorphisms of the A-structure of x.
fn automorphisms(kind : Kind, x : &Str, perms : &Perms) -> Vec<Vec<usize>> {
    let id : Vec<usize> = (0..x.n).collect();
    let base = x.enc_a(kind, &id);
    perms.of(x.n).iter().filter(|p| x.enc_a(kind, p) == base).cloned().collect()
}

/// All vectors on the d-subsets of x with support exactly x, up to the
/// automorphisms of x and scalars.
fn generators(f : Fp, kind : Kind, x : &Str, d : usize, perms : &Perms) -> Vec<Vec<(u32, u32)>> {
    let sets = subsets(x.n, d);
    let pos : HashMap<u32, usize> = sets.iter().enumerate().map(|(i, &a)| (a, i)).collect();
    let auts = automorphisms(kind, x, perms);
    // p[i] = image... an automorphism maps point p[i] -> i in the encoding sense;
    // we only need the induced permutation group on sets, use set image under p.
    let moves : Vec<Vec<usize>> = auts
        .iter()
        .map(|p| sets.iter().map(|&a| pos[&points(a).iter().fold(0u32, |m, &i| m | (1 << p[i]))]).collect())
        .collect();
    let normalize = |v : &Vec<u32>| -> Vec<u32> {
        let Some(first) = v.iter().find(|&&x| x != 0) else { return v.clone() };
        let inv = f.inv(*first);
        v.iter().map(|&x| f.mul(x, inv)).collect()
    };
    let total = (f.p as u64).pow(sets.len() as u32);
    let mut out = Vec::new();
    for code in 1..total {
        let mut v = vec![0u32; sets.len()];
        let mut c = code;
        for x in v.iter_mut() {
            *x = (c % f.p as u64) as u32;
            c /= f.p as u64;
        }
        if *v.iter().find(|&&x| x != 0).unwrap() != 1 {
            continue;
        }
        let used = sets.iter().zip(&v).filter(|(_, x)| **x != 0).fold(0u32, |m, (a, _)| m | a);
        if used.count_ones() as usize != x.n {
            continue;
        }
        let minimal = moves.iter().all(|mv| {
            let mut img = vec![0u32; sets.len()];
            for j in 0..sets.len() {
                img[mv[j]] = v[j];
            }
            normalize(&img) >= v
        });
        if minimal {
            out.push(sets.iter().zip(&v).filter(|(_, x)| **x != 0).map(|(a, x)| (*a, *x)).collect());
        }
    }
    out
}

// ---------------------------------------------------------------------------
// The lower bound.
// ---------------------------------------------------------------------------

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn coin(&mut self) -> bool {
        self.next() & 1 == 1
    }
}

/// A random extension of s by t points (an extension of the structure of B,
/// so also of A).
fn extension(kind : Kind, s : &Str, t : usize, rng : &mut Rng) -> Str {
    let n = s.n + t;
    let mut y = Str::empty(n);
    for i in 0..s.n {
        for j in i + 1..s.n {
            y.set(i, j, s.e(i, j));
        }
    }
    if kind == Kind::Set {
        return y;
    }
    for new in s.n..n {
        loop {
            let mut z = y.clone();
            // With probability 1/2 the new point is a twin of an earlier
            // point x (the same adjacency to all other earlier points, and a
            // random adjacency to x); otherwise its adjacency is random.
            let twin = if rng.coin() { Some((rng.next() % new as u64) as usize) } else { None };
            for old in 0..new {
                let value = match twin {
                    Some(x) if old != x => y.e(x, old),
                    _ => rng.coin(),
                };
                z.set(old, new, value);
            }
            if kind != Kind::K3Free || !z.has_triangle() {
                y = z;
                break;
            }
        }
    }
    y
}

/// Whether the map phi (point i of x to phi[i]) is an embedding of the
/// structure of A.
fn embeds(kind : Kind, x : &Str, y : &Str, phi : &[usize]) -> bool {
    let k = x.n;
    match kind {
        Kind::Set => true,
        Kind::Graph | Kind::K3Free => (0..k).all(|i| (i + 1..k).all(|j| x.e(i, j) == y.e(phi[i], phi[j]))),
        Kind::TwoGraph => (0..k).all(|i| (i + 1..k).all(|j| (j + 1..k).all(|l| x.triple(i, j, l) == y.triple(phi[i], phi[j], phi[l])))),
    }
}

/// Adds to `acc` (coordinates: the d-subsets of S) the space
/// span{e(g) : e an embedding of x into y} ∩ V_S.
fn lower_bound(f : Fp, kind : Kind, g : &Gen, s_n : usize, y : &Str, d : usize, acc : &mut Echelon) {
    let cols_s = subsets(s_n, d);
    let all = subsets(y.n, d);
    let outside : Vec<u32> = all.iter().copied().filter(|a| a >> s_n != 0).collect();
    let mut index : HashMap<u32, usize> = HashMap::new();
    for (i, a) in outside.iter().enumerate() {
        index.insert(*a, i);
    }
    for (i, a) in cols_s.iter().enumerate() {
        index.insert(*a, outside.len() + i);
    }
    let width = index.len();
    let mut ech = Echelon::new();
    let k = g.s.n;
    let mut phi = vec![0usize; k];
    fn rec(f : Fp, kind : Kind, g : &Gen, y : &Str, depth : usize, used : u32, phi : &mut Vec<usize>, index : &HashMap<u32, usize>, width : usize, ech : &mut Echelon) {
        let k = g.s.n;
        if depth == k {
            if !embeds(kind, &g.s, y, phi) {
                return;
            }
            let mut v = vec![0u32; width];
            for &(a, x) in &g.v {
                let img = points(a).iter().fold(0u32, |m, &i| m | (1 << phi[i]));
                v[index[&img]] = f.add(v[index[&img]], x);
            }
            ech.insert(f, v);
            return;
        }
        for p in 0..y.n {
            if (used >> p) & 1 == 0 {
                phi[depth] = p;
                // prune: check pairs for graphs
                let ok = match kind {
                    Kind::Graph | Kind::K3Free => (0..depth).all(|i| g.s.e(i, depth) == y.e(phi[i], p)),
                    _ => true,
                };
                if ok {
                    rec(f, kind, g, y, depth + 1, used | (1 << p), phi, index, width, ech);
                }
            }
        }
    }
    rec(f, kind, g, y, 0, 0, &mut phi, &index, width, &mut ech);
    for (c, r) in ech.rows {
        if c >= outside.len() {
            acc.insert(f, r[outside.len()..].to_vec());
        }
    }
}

// ---------------------------------------------------------------------------
// Instances.
// ---------------------------------------------------------------------------

struct Result {
    dim_a : usize,
    dim_b : usize,
    b_in_a : bool,
    witness : Option<Vec<u32>>,
    sep_b : Option<Vec<u32>>,
}

fn instance(f : Fp, kind : Kind, g : &Gen, vers : &[Gen], s : &Str, d : usize, keying : Keying, sp_a : &Spaces, sp_b : &Spaces, perms : &Perms) -> Result {
    let _ = (g, vers);
    let width = subsets(s.n, d).len();
    let rows_a = conditions(f, kind, s, d, keying, sp_a, perms);
    let rows_b = conditions(f, kind, s, d, Keying::Note, sp_b, perms);
    let hat_a = nullspace(f, &rows_a, width);
    let hat_b = nullspace(f, &rows_b, width);
    let b_in_a = hat_b.iter().all(|v| rows_a.iter().all(|r| dot(f, r, v) == 0));
    let mut witness = None;
    let mut sep_b = None;
    if hat_a.len() > hat_b.len() {
        let u = hat_a.iter().find(|u| rows_b.iter().any(|r| dot(f, r, u) != 0)).cloned();
        if let Some(u) = &u {
            sep_b = rows_b.iter().find(|r| dot(f, r, u) != 0).cloned();
        }
        witness = u;
    }
    Result { dim_a : hat_a.len(), dim_b : hat_b.len(), b_in_a, witness, sep_b }
}

fn vec_name(n : usize, d : usize, v : &[u32]) -> String {
    let cols = subsets(n, d);
    let parts : Vec<String> = cols
        .iter()
        .zip(v)
        .filter(|(_, x)| **x != 0)
        .map(|(a, x)| format!("{}{}", if *x == 1 { String::new() } else { format!("{x}*") }, format!("{:?}", points(*a)).replace(' ', "")))
        .collect();
    if parts.is_empty() { "0".into() } else { parts.join(" + ") }
}

fn run(kind : Kind, p : u32, d : usize, k : usize, n : usize, keying : Keying, low : usize, t : usize, seed : u64, ext : usize) {
    let f = Fp { p };
    let perms = Perms::new();
    let xs = classes(kind, k, &perms);
    let ss = classes(kind, n, &perms);
    let mut rng = Rng(seed | 1);
    let mut gens_total = 0;
    let (mut inst, mut exact, mut fail, mut bad_incl) = (0usize, 0usize, 0usize, 0usize);
    let (mut low_done, mut low_eq_a, mut low_eq_b, mut low_viol) = (0usize, 0usize, 0usize, 0usize);
    let mut fail_gens = 0;
    let mut printed = 0;
    let mut unresolved_printed = 0;
    for x in &xs {
        for v in generators(f, kind, x, d, &perms) {
            gens_total += 1;
            let g = Gen { s : x.clone(), v };
            let vers = versions(kind, &g, &perms);
            let sp_a = e_spaces(f, kind, &[g.clone()], d, keying, &perms);
            let sp_b = e_spaces(f, kind, &vers, d, Keying::Note, &perms);
            let mut gen_failed = false;
            for s in &ss {
                let r = instance(f, kind, &g, &vers, s, d, keying, &sp_a, &sp_b, &perms);
                inst += 1;
                if !r.b_in_a {
                    bad_incl += 1;
                }
                let failed = r.dim_a > r.dim_b;
                if failed {
                    fail += 1;
                    gen_failed = true;
                    if printed < 3 {
                        printed += 1;
                        println!("  failure: generator on graph {:?}: {}; S graph {:?}; dims A {} B {}; witness {}; B-condition {}", x.adj, vec_name(x.n, d, &g.v.iter().fold(vec![0; subsets(x.n, d).len()], |mut acc, (a, val)| { let i = subsets(x.n, d).iter().position(|b| b == a).unwrap(); acc[i] = *val; acc })), s.adj, r.dim_a, r.dim_b, r.witness.as_ref().map_or("-".into(), |u| vec_name(s.n, d, u)), r.sep_b.as_ref().map_or("-".into(), |u| vec_name(s.n, d, u)));
                    }
                } else {
                    exact += 1;
                }
                if low > 0 && (failed || inst % low == 0) {
                    let mut acc = Echelon::new();
                    for _ in 0..ext {
                        let y = extension(kind, s, t, &mut rng);
                        lower_bound(f, kind, &g, s.n, &y, d, &mut acc);
                    }
                    let dim_low = acc.rows.len();
                    low_done += 1;
                    if dim_low == r.dim_a {
                        low_eq_a += 1;
                    }
                    if dim_low == r.dim_b {
                        low_eq_b += 1;
                    }
                    if dim_low > r.dim_b {
                        low_viol += 1;
                    }
                    if dim_low < r.dim_b && unresolved_printed < 3 {
                        unresolved_printed += 1;
                        println!("  unresolved: generator on graph {:?} with {:?}; S graph {:?}; dims A {} B {} low {}", x.adj, g.v, s.adj, r.dim_a, r.dim_b, dim_low);
                    }
                }
            }
            if gen_failed {
                fail_gens += 1;
            }
        }
    }
    println!(
        "check13d {:?} F_{} d={} {:?} | K={} generators {} | N={} S {} | instances {} | A=B {} | A>B {} ({} generators) | B not inside A {} | lower bound computed {}: low=A {}, low=B {}, low>B {}",
        kind, p, d, keying, k, gens_total, n, ss.len(), inst, exact, fail, fail_gens, bad_incl, low_done, low_eq_a, low_eq_b, low_viol
    );
}


/// One instance of the random graph, given by adjacency masks, with a long
/// search for the lower bound: `single P D KEYING XADJ XVEC SADJ T EXT`,
/// where XADJ and SADJ are comma-separated masks and XVEC is a
/// comma-separated list mask:value.
fn single(args : &[String]) {
    let perms = Perms::new();
    let kind = Kind::Graph;
    let f = Fp { p : args[0].parse().unwrap() };
    let d : usize = args[1].parse().unwrap();
    let keying = if args[2] == "refined" { Keying::Refined } else { Keying::Coarse };
    let parse_adj = |t : &str| -> Str {
        let adj : Vec<u16> = t.split(',').map(|x| x.parse().unwrap()).collect();
        Str { n : adj.len(), adj }
    };
    let x = parse_adj(&args[3]);
    let v : Vec<(u32, u32)> = args[4].split(',').map(|e| { let (a, b) = e.split_once(':').unwrap(); (a.parse().unwrap(), b.parse().unwrap()) }).collect();
    let s = parse_adj(&args[5]);
    let t : usize = args[6].parse().unwrap();
    let ext : usize = args[7].parse().unwrap();
    let g = Gen { s : x, v };
    let vers = versions(kind, &g, &perms);
    let sp_a = e_spaces(f, kind, &[g.clone()], d, keying, &perms);
    let sp_b = e_spaces(f, kind, &vers, d, Keying::Note, &perms);
    let r = instance(f, kind, &g, &vers, &s, d, keying, &sp_a, &sp_b, &perms);
    println!("dims: hatA {} hatB {} (B inside A: {})", r.dim_a, r.dim_b, r.b_in_a);
    let width = subsets(s.n, d).len();
    let rows_a = conditions(f, kind, &s, d, keying, &sp_a, &perms);
    for u in nullspace(f, &rows_a, width) {
        println!("  basis of hatA: {}", vec_name(s.n, d, &u));
    }
    let mut rng = Rng(98765);
    let mut acc = Echelon::new();
    if args.len() > 8 && args[8] == "multiset" {
        // All extensions of S by t points, up to the order of the new
        // points: the adjacency codes of the new points to S are
        // non-decreasing, and the adjacency among new points is arbitrary.
        let n = s.n + t;
        let codes = 1u32 << s.n;
        let inner = t * (t - 1) / 2;
        let mut list : Vec<Vec<u32>> = vec![vec![]];
        for _ in 0..t {
            let mut next = Vec::new();
            for l in &list {
                let start = l.last().copied().unwrap_or(0);
                for c in start..codes {
                    let mut m = l.clone();
                    m.push(c);
                    next.push(m);
                }
            }
            list = next;
        }
        println!("  multiset: {} code lists x {} inner adjacencies", list.len(), 1u64 << inner);
        for l in &list {
            for bits in 0u64..(1u64 << inner) {
                let mut y = Str::empty(n);
                for i in 0..s.n {
                    for j in i + 1..s.n {
                        y.set(i, j, s.e(i, j));
                    }
                }
                let mut b = 0;
                for (j, &c) in l.iter().enumerate() {
                    for i in 0..s.n {
                        y.set(i, s.n + j, (c >> i) & 1 == 1);
                    }
                    for j2 in 0..j {
                        y.set(s.n + j2, s.n + j, (bits >> b) & 1 == 1);
                        b += 1;
                    }
                }
                lower_bound(f, kind, &g, s.n, &y, d, &mut acc);
            }
        }
        println!("  multiset lower bound: {}", acc.rows.len());
        for (_, r) in &acc.rows {
            println!("  lower bound vector: {}", vec_name(s.n, d, r));
        }
        return;
    }
    if args.len() > 8 && args[8] == "twins" {
        // All extensions of S by t points, where each new point is a twin of
        // an earlier point x (the same adjacency to every other earlier
        // point) with either adjacency to x.
        let n = s.n + t;
        let mut choices : Vec<usize> = Vec::new();
        let mut total : u64 = 1;
        for j in 0..t {
            choices.push(2 * (s.n + j));
            total *= 2 * (s.n + j) as u64;
        }
        println!("  twins: {total} extensions by {t} points");
        for code in 0..total {
            let mut y = Str::empty(n);
            for i in 0..s.n {
                for j in i + 1..s.n {
                    y.set(i, j, s.e(i, j));
                }
            }
            let mut c = code;
            for j in 0..t {
                let ch = (c % choices[j] as u64) as usize;
                c /= choices[j] as u64;
                let x = ch / 2;
                let new = s.n + j;
                for old in 0..new {
                    let v = if old == x { ch % 2 == 1 } else { y.e(x, old) };
                    y.set(old, new, v);
                }
            }
            lower_bound(f, kind, &g, s.n, &y, d, &mut acc);
        }
        println!("  twin lower bound: {}", acc.rows.len());
        for (_, r) in &acc.rows {
            println!("  lower bound vector: {}", vec_name(s.n, d, r));
        }
        return;
    }
    if args.len() > 8 && args[8] == "systematic" {
        // All extensions of S by t points (every adjacency to the earlier
        // points), for the graph case.
        let total_bits : usize = (0..t).map(|i| s.n + i).sum();
        let count = 1u64 << total_bits;
        println!("  systematic: {count} extensions by {t} points");
        for code in 0..count {
            let n = s.n + t;
            let mut y = Str::empty(n);
            for i in 0..s.n {
                for j in i + 1..s.n {
                    y.set(i, j, s.e(i, j));
                }
            }
            let mut bit = 0;
            for new in s.n..n {
                for old in 0..new {
                    y.set(old, new, (code >> bit) & 1 == 1);
                    bit += 1;
                }
            }
            lower_bound(f, kind, &g, s.n, &y, d, &mut acc);
        }
        println!("  systematic lower bound: {}", acc.rows.len());
        for (_, r) in &acc.rows {
            println!("  lower bound vector: {}", vec_name(s.n, d, r));
        }
        return;
    }
    for round in 0..ext {
        let y = extension(kind, &s, t, &mut rng);
        lower_bound(f, kind, &g, s.n, &y, d, &mut acc);
        if (round + 1) % (ext / 10).max(1) == 0 {
            println!("  after {} extensions by {} points: lower bound {}", round + 1, t, acc.rows.len());
        }
    }
    for (_, r) in &acc.rows {
        println!("  lower bound vector: {}", vec_name(s.n, d, r));
    }
}

fn prop51() {
    let perms = Perms::new();
    let kind = Kind::Graph;
    let f = Fp { p : 2 };
    let d = 3;
    let mut x = Str::empty(4);
    x.set(0, 2, true);
    x.set(1, 3, true);
    let v : Vec<(u32, u32)> = subsets(4, 3).into_iter().map(|a| (a, 1)).collect();
    let g = Gen { s : x, v };
    let mut s = Str::empty(6);
    for (i, j) in [(0, 2), (2, 4), (4, 1), (1, 3), (3, 0)] {
        s.set(i, j, true);
    }
    let vers = versions(kind, &g, &perms);
    println!("versions: {}", vers.len());
    for keying in [Keying::Coarse, Keying::Refined] {
        let sp_a = e_spaces(f, kind, &[g.clone()], d, keying, &perms);
        let sp_b = e_spaces(f, kind, &vers, d, Keying::Note, &perms);
        let r = instance(f, kind, &g, &vers, &s, d, keying, &sp_a, &sp_b, &perms);
        println!("{:?}: dim hatA = {}, dim hatB = {}, hatB inside hatA = {}", keying, r.dim_a, r.dim_b, r.b_in_a);
        let rows_a = conditions(f, kind, &s, d, keying, &sp_a, &perms);
        let hat_a = nullspace(f, &rows_a, 20);
        for u in &hat_a {
            println!("  basis of hatA: {}", vec_name(6, 3, u));
        }
        // the function h of Step 3
        let cols = subsets(6, 3);
        let mut hrow = vec![0u32; cols.len()];
        for (i, &a) in cols.iter().enumerate() {
            let p = points(a);
            let edges : Vec<(usize, usize)> = [(0, 1), (0, 2), (1, 2)].into_iter().filter(|&(i, j)| s.e(p[i], p[j])).collect();
            if edges.len() == 1 {
                let (e0, e1) = edges[0];
                let iso = 3 - e0 - e1;
                if p[iso] > p[e0].min(p[e1]) && p[iso] < p[e0].max(p[e1]) {
                    hrow[i] = 1;
                }
            }
        }
        println!("  h on S: {}", vec_name(6, 3, &hrow));
        for u in &hat_a {
            println!("  h(u) = {}", dot(f, &hrow, u));
        }
        // h vanishes on the versions
        for w in &vers {
            let mut val = 0;
            for &(a, c) in &w.v {
                let p = points(a);
                let edges : Vec<(usize, usize)> = [(0, 1), (0, 2), (1, 2)].into_iter().filter(|&(i, j)| w.s.e(p[i], p[j])).collect();
                if edges.len() == 1 {
                    let (e0, e1) = edges[0];
                    let iso = 3 - e0 - e1;
                    if p[iso] > p[e0].min(p[e1]) && p[iso] < p[e0].max(p[e1]) {
                        val = f.add(val, c);
                    }
                }
            }
            println!("  h on version {:?}: {}", w.s.adj, val);
        }
    }
    // lower bound
    let mut rng = Rng(12345);
    let mut acc = Echelon::new();
    for _ in 0..6 {
        let y = extension(kind, &s, 3, &mut rng);
        lower_bound(f, kind, &g, 6, &y, d, &mut acc);
    }
    println!("lower bound dim (6 extensions by 3 points): {}", acc.rows.len());
}

fn main() {
    let args : Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("prop51") => prop51(),
        Some("single") => single(&args[1..]),
        Some("run") => {
            let kind = match args[1].as_str() {
                "set" => Kind::Set,
                "graph" => Kind::Graph,
                "k3free" => Kind::K3Free,
                "twograph" => Kind::TwoGraph,
                _ => panic!("kind"),
            };
            let p : u32 = args[2].parse().unwrap();
            let d : usize = args[3].parse().unwrap();
            let k : usize = args[4].parse().unwrap();
            let n : usize = args[5].parse().unwrap();
            let keying = match args[6].as_str() {
                "coarse" => Keying::Coarse,
                "refined" => Keying::Refined,
                _ => panic!("keying"),
            };
            let mut low = 0;
            let mut t = 3;
            let mut seed = 7;
            let mut ext = 4;
            for a in &args[7..] {
                let (key, val) = a.split_once('=').unwrap();
                match key {
                    "low" => low = val.parse().unwrap(),
                    "t" => t = val.parse().unwrap(),
                    "seed" => seed = val.parse().unwrap(),
                    "ext" => ext = val.parse().unwrap(),
                    _ => panic!("option"),
                }
            }
            run(kind, p, d, k, n, keying, low, t, seed, ext);
        }
        _ => println!("usage: check13d_independent prop51 | run KIND P D K N KEYING [low=R] [t=T] [seed=X]"),
    }
}
