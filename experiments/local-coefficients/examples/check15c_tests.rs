//! check15c_tests: independent checks of `proof/15c-eppa-rationals-computations.md`
//! (referee file `proof/15c-eppa-rationals-computations-check.md`).
//!
//! Everything here is written from scratch: fields, row reduction, reducts,
//! keys of local coefficients, versions (by brute force over all structures
//! of B on the points of the generator) and twin cogs. Only the crates
//! num-bigint and num-rational are used.
//!
//! Two methods.
//!   (L) Ramsey-free lower bound. W ∩ V_S contains the span of all images
//!       e(g) of the generator under embeddings e of its support into a finite
//!       structure S' ⊇ S of A, intersected with V_S. If the dimension of this
//!       lower bound equals dim(Ŵ^A ∩ V_S), the instance is exact, with no
//!       theorem on B (since W ⊆ Ŵ^A).
//!   (B) The method of 15c, reimplemented: W ∩ V_S = Ŵ^B ∩ V_S computed from
//!       the versions (this uses `cor:ramsey-main` for B).
//!   A failure is checked by a vector u ∈ Ŵ^A ∩ V_S outside Ŵ^B ∩ V_S; the
//!   printed separating conditions are checked to vanish on the sets E^B.
//!
//! Usage:
//!   check15c_tests examples          (printed examples of 15c)
//!   check15c_tests lower CASE FIELD D N TRIES WINDOW EXTRA [seed]
//!       cog tests (R1) with all twin cogs of length D, TRIES random S with
//!       N points, lower bound from windows with N + EXTRA points.
//!   check15c_tests compare CASE FIELD D K N MAXGEN MAXS [seed] [local]
//!       random generators with coefficients in {0, ±1} on K points against
//!       random S with N points: dim Ŵ^A ∩ V_S, dim by method (B), and the
//!       lower bound (L).

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Zero};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Debug;

// ---------------------------------------------------------------------------
// Fields.
// ---------------------------------------------------------------------------

trait Fl : Clone + PartialEq + Debug {
    fn zero() -> Self;
    fn one() -> Self;
    fn is_zero(&self) -> bool;
    fn add(&self, o : &Self) -> Self;
    fn sub(&self, o : &Self) -> Self;
    fn mul(&self, o : &Self) -> Self;
    fn inv(&self) -> Self;
    fn from_i64(x : i64) -> Self;
    fn name() -> &'static str;
}

#[derive(Clone, PartialEq, Debug)]
struct Rat(BigRational);

impl Fl for Rat {
    fn zero() -> Self {
        Rat(BigRational::zero())
    }
    fn one() -> Self {
        Rat(BigRational::one())
    }
    fn is_zero(&self) -> bool {
        self.0.is_zero()
    }
    fn add(&self, o : &Self) -> Self {
        Rat(&self.0 + &o.0)
    }
    fn sub(&self, o : &Self) -> Self {
        Rat(&self.0 - &o.0)
    }
    fn mul(&self, o : &Self) -> Self {
        Rat(&self.0 * &o.0)
    }
    fn inv(&self) -> Self {
        Rat(self.0.recip())
    }
    fn from_i64(x : i64) -> Self {
        Rat(BigRational::from_integer(BigInt::from(x)))
    }
    fn name() -> &'static str {
        "Q"
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Fp<const P : i64>(i64);

impl<const P : i64> Fl for Fp<P> {
    fn zero() -> Self {
        Fp(0)
    }
    fn one() -> Self {
        Fp(1)
    }
    fn is_zero(&self) -> bool {
        self.0 == 0
    }
    fn add(&self, o : &Self) -> Self {
        Fp((self.0 + o.0) % P)
    }
    fn sub(&self, o : &Self) -> Self {
        Fp((self.0 - o.0 + P) % P)
    }
    fn mul(&self, o : &Self) -> Self {
        Fp((self.0 * o.0) % P)
    }
    fn inv(&self) -> Self {
        assert!(self.0 != 0);
        let mut r = 1;
        let mut b = self.0;
        let mut e = P - 2;
        while e > 0 {
            if e & 1 == 1 {
                r = r * b % P;
            }
            b = b * b % P;
            e >>= 1;
        }
        Fp(r)
    }
    fn from_i64(x : i64) -> Self {
        Fp(((x % P) + P) % P)
    }
    fn name() -> &'static str {
        match P {
            2 => "F_2",
            3 => "F_3",
            _ => "F_p",
        }
    }
}

// ---------------------------------------------------------------------------
// Row reduction (reduced row echelon form, built incrementally).
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct Ech<F : Fl> {
    width : usize,
    rows : Vec<Vec<F>>,
    piv : Vec<usize>,
}

impl<F : Fl> Ech<F> {
    fn new(width : usize) -> Self {
        Ech { width, rows : vec![], piv : vec![] }
    }
    fn reduce(&self, v : &[F]) -> Vec<F> {
        let mut v = v.to_vec();
        for (r, &p) in self.rows.iter().zip(&self.piv) {
            if !v[p].is_zero() {
                let c = v[p].clone();
                for j in 0..self.width {
                    if !r[j].is_zero() {
                        v[j] = v[j].sub(&c.mul(&r[j]));
                    }
                }
            }
        }
        v
    }
    fn insert(&mut self, v : &[F]) -> bool {
        let mut v = self.reduce(v);
        let Some(j) = v.iter().position(|x| !x.is_zero()) else { return false };
        let s = v[j].inv();
        for x in v.iter_mut() {
            *x = x.mul(&s);
        }
        for r in self.rows.iter_mut() {
            if !r[j].is_zero() {
                let c = r[j].clone();
                for t in 0..self.width {
                    if !v[t].is_zero() {
                        r[t] = r[t].sub(&c.mul(&v[t]));
                    }
                }
            }
        }
        self.rows.push(v);
        self.piv.push(j);
        true
    }
    fn contains(&self, v : &[F]) -> bool {
        self.reduce(v).iter().all(|x| x.is_zero())
    }
    fn rank(&self) -> usize {
        self.rows.len()
    }
    /// A basis of {x : r · x = 0 for every row r}.
    fn kernel(&self) -> Vec<Vec<F>> {
        let mut out = vec![];
        for f in 0..self.width {
            if self.piv.contains(&f) {
                continue;
            }
            let mut x = vec![F::zero(); self.width];
            x[f] = F::one();
            for (r, &p) in self.rows.iter().zip(&self.piv) {
                x[p] = F::zero().sub(&r[f]);
            }
            out.push(x);
        }
        out
    }
}

fn dot<F : Fl>(a : &[F], b : &[F]) -> F {
    a.iter().zip(b).fold(F::zero(), |s, (x, y)| s.add(&x.mul(y)))
}

// ---------------------------------------------------------------------------
// Structures. A structure of B is a gain matrix: p = 2 is a graph (symmetric),
// p = 3 an oriented graph (e(x, y) = 1 for x -> y, 2 for y -> x, 0 otherwise).
// The order of B is the numbering of the points.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    A3,
    T3Ord,
    T,
    T3,
    R,
}

impl Kind {
    fn parse(s : &str) -> Kind {
        match s {
            "a3" => Kind::A3,
            "t3ord" => Kind::T3Ord,
            "twograph" => Kind::T,
            "t3" => Kind::T3,
            "graph" => Kind::R,
            _ => panic!("unknown case"),
        }
    }
    fn p(self) -> u8 {
        match self {
            Kind::A3 | Kind::T | Kind::R => 2,
            _ => 3,
        }
    }
    fn ordered(self) -> bool {
        matches!(self, Kind::A3 | Kind::T3Ord)
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct BS {
    p : u8,
    e : Vec<Vec<u8>>,
}

impl BS {
    fn n(&self) -> usize {
        self.e.len()
    }
    fn empty(p : u8, n : usize) -> BS {
        BS { p, e : vec![vec![0; n]; n] }
    }
    fn set(&mut self, x : usize, y : usize, v : u8) {
        let p = self.p;
        self.e[x][y] = v % p;
        self.e[y][x] = (p - v % p) % p;
    }
    /// Graph with the given edges, or oriented graph with the given arcs.
    fn from_pairs(p : u8, n : usize, pairs : &[(usize, usize)]) -> BS {
        let mut b = BS::empty(p, n);
        for &(x, y) in pairs {
            b.set(x, y, 1);
        }
        b
    }
}

/// The encoding of the structure of A on the list of points (an
/// isomorphism invariant of the list: two lists have the same encoding if
/// and only if the map between them is an isomorphism of A).
fn enc_a(kind : Kind, b : &BS, l : &[usize]) -> Vec<u8> {
    let k = l.len();
    let mut out = vec![];
    match kind {
        Kind::R => {
            for i in 0..k {
                for j in i + 1..k {
                    out.push(b.e[l[i]][l[j]]);
                }
            }
        }
        Kind::A3 | Kind::T => {
            for i in 0..k {
                for j in i + 1..k {
                    for t in j + 1..k {
                        out.push((b.e[l[i]][l[j]] + b.e[l[j]][l[t]] + b.e[l[i]][l[t]]) % 2);
                    }
                }
            }
        }
        Kind::T3Ord | Kind::T3 => {
            for i in 0..k {
                for j in i + 1..k {
                    for t in j + 1..k {
                        out.push((b.e[l[i]][l[j]] + b.e[l[j]][l[t]] + b.e[l[t]][l[i]]) % 3);
                    }
                }
            }
        }
    }
    out
}

/// The encoding of the structure of B on an increasing list.
fn enc_b(b : &BS, l : &[usize]) -> Vec<u8> {
    let mut out = vec![];
    for i in 0..l.len() {
        for j in i + 1..l.len() {
            out.push(b.e[l[i]][l[j]]);
        }
    }
    out
}

fn perms(k : usize) -> Vec<Vec<usize>> {
    if k == 0 {
        return vec![vec![]];
    }
    let mut out = vec![];
    for p in perms(k - 1) {
        for pos in 0..=p.len() {
            let mut q = p.clone();
            q.insert(pos, k - 1);
            out.push(q);
        }
    }
    out
}

fn combos(n : usize, m : usize) -> Vec<Vec<usize>> {
    let mut out = vec![];
    let mut cur = vec![];
    fn rec(start : usize, n : usize, m : usize, cur : &mut Vec<usize>, out : &mut Vec<Vec<usize>>) {
        if cur.len() == m {
            out.push(cur.clone());
            return;
        }
        for x in start..n {
            cur.push(x);
            rec(x + 1, n, m, cur, out);
            cur.pop();
        }
    }
    rec(0, n, m, &mut cur, &mut out);
    out
}

fn arrangements(n : usize, m : usize) -> Vec<Vec<usize>> {
    let mut out = vec![];
    for c in combos(n, m) {
        for p in perms(m) {
            out.push(p.iter().map(|&i| c[i]).collect());
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Keys of local coefficients.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Keys {
    /// The note's keys for the ordered structure A (R1).
    OrdA,
    /// The note's keys for B.
    OrdB,
    /// Refined keys of 13a, Definition 5.2 (enumerated subsets).
    Refined,
    /// Coarse keys (pairs of sets).
    Coarse,
}

fn tuples(keys : Keys, n : usize, m : usize) -> Vec<Vec<usize>> {
    match keys {
        Keys::Refined => arrangements(n, m),
        _ => combos(n, m),
    }
}

fn orbit_key(kind : Kind, keys : Keys, b : &BS, c : &[usize]) -> Vec<u8> {
    match keys {
        Keys::OrdA | Keys::Refined => enc_a(kind, b, c),
        Keys::OrdB => enc_b(b, c),
        Keys::Coarse => perms(c.len()).iter().map(|p| enc_a(kind, b, &p.iter().map(|&i| c[i]).collect::<Vec<_>>())).min().unwrap(),
    }
}

/// The key of the d-set a (increasing list) at the tuple c (a subset of a).
fn local_key(kind : Kind, keys : Keys, b : &BS, a : &[usize], c : &[usize]) -> Vec<u8> {
    match keys {
        Keys::OrdA | Keys::OrdB => {
            let mut k = if keys == Keys::OrdA { enc_a(kind, b, a) } else { enc_b(b, a) };
            for x in a {
                k.push(u8::from(c.contains(x)));
            }
            k
        }
        Keys::Refined => {
            let rest : Vec<usize> = a.iter().copied().filter(|x| !c.contains(x)).collect();
            let mut best = perms(rest.len())
                .iter()
                .map(|p| {
                    let mut l = c.to_vec();
                    l.extend(p.iter().map(|&i| rest[i]));
                    enc_a(kind, b, &l)
                })
                .min()
                .unwrap();
            best.push(c.len() as u8);
            best
        }
        Keys::Coarse => {
            let rest : Vec<usize> = a.iter().copied().filter(|x| !c.contains(x)).collect();
            let mut best : Option<Vec<u8>> = None;
            for p in perms(c.len()) {
                for q in perms(rest.len()) {
                    let mut l : Vec<usize> = p.iter().map(|&i| c[i]).collect();
                    l.extend(q.iter().map(|&i| rest[i]));
                    let e = enc_a(kind, b, &l);
                    if best.as_ref().is_none_or(|x| e < *x) {
                        best = Some(e);
                    }
                }
            }
            let mut best = best.unwrap();
            best.push(c.len() as u8);
            best
        }
    }
}

/// A vector on the structure b: coefficients of increasing d-sets.
#[derive(Clone)]
struct Gen<F : Fl> {
    b : BS,
    coef : Vec<(Vec<usize>, F)>,
}

/// The sets E_Q: orbit -> (key index, echelon form).
type Spaces<F> = HashMap<Vec<u8>, (BTreeMap<Vec<u8>, usize>, Vec<BTreeMap<Vec<u8>, F>>)>;

fn local_spaces<F : Fl>(kind : Kind, keys : Keys, gens : &[Gen<F>], d : usize) -> Spaces<F> {
    let mut out : Spaces<F> = HashMap::new();
    let mut seen : std::collections::HashSet<String> = std::collections::HashSet::new();
    for g in gens {
        let k = g.b.n();
        for m in 0..=d {
            for c in tuples(keys, k, m) {
                let mut local : BTreeMap<Vec<u8>, F> = BTreeMap::new();
                for (a, x) in &g.coef {
                    if !c.iter().all(|y| a.contains(y)) {
                        continue;
                    }
                    let key = local_key(kind, keys, &g.b, a, &c);
                    let e = local.entry(key).or_insert(F::zero());
                    *e = e.add(x);
                }
                local.retain(|_, x| !x.is_zero());
                if local.is_empty() {
                    continue;
                }
                let ok = orbit_key(kind, keys, &g.b, &c);
                if !seen.insert(format!("{ok:?}{local:?}")) {
                    continue;
                }
                let entry = out.entry(ok).or_insert((BTreeMap::new(), vec![]));
                for key in local.keys() {
                    let next = entry.0.len();
                    entry.0.entry(key.clone()).or_insert(next);
                }
                entry.1.push(local);
            }
        }
    }
    out
}

/// The conditions of the local closure on V_S, with their tuples c.
fn conditions<F : Fl>(kind : Kind, keys : Keys, spaces : &Spaces<F>, s : &BS, d : usize) -> (Vec<Vec<usize>>, Vec<(Vec<usize>, Vec<F>)>) {
    let n = s.n();
    let cols = combos(n, d);
    let mut rows = vec![];
    for m in 0..=d.min(n) {
        for c in tuples(keys, n, m) {
            let col_keys : Vec<Option<Vec<u8>>> = cols.iter().map(|a| c.iter().all(|y| a.contains(y)).then(|| local_key(kind, keys, s, a, &c))).collect();
            let mut index : BTreeMap<Vec<u8>, usize> = BTreeMap::new();
            let sp = spaces.get(&orbit_key(kind, keys, s, &c));
            if let Some((idx, _)) = sp {
                for k in idx.keys() {
                    let next = index.len();
                    index.entry(k.clone()).or_insert(next);
                }
            }
            for k in col_keys.iter().flatten() {
                let next = index.len();
                index.entry(k.clone()).or_insert(next);
            }
            let w = index.len();
            if w == 0 {
                continue;
            }
            let mut e = Ech::<F>::new(w);
            if let Some((_, vecs)) = sp {
                for v in vecs {
                    let mut r = vec![F::zero(); w];
                    for (k, x) in v {
                        r[index[k]] = x.clone();
                    }
                    e.insert(&r);
                }
            }
            for f in e.kernel() {
                let row : Vec<F> = col_keys.iter().map(|k| k.as_ref().map_or(F::zero(), |k| f[index[k]].clone())).collect();
                if row.iter().any(|x| !x.is_zero()) {
                    rows.push((c.clone(), row));
                }
            }
        }
    }
    (cols, rows)
}

fn closure<F : Fl>(rows : &[(Vec<usize>, Vec<F>)], width : usize) -> Vec<Vec<F>> {
    let mut e = Ech::<F>::new(width);
    for (_, r) in rows {
        e.insert(r);
    }
    e.kernel()
}

// ---------------------------------------------------------------------------
// Versions by brute force.
// ---------------------------------------------------------------------------

/// All structures of B on k points.
fn all_b(p : u8, k : usize) -> Vec<BS> {
    let pairs = combos(k, 2);
    let total = (p as usize).pow(pairs.len() as u32);
    let mut out = Vec::with_capacity(total);
    for code in 0..total {
        let mut b = BS::empty(p, k);
        let mut c = code;
        for pr in &pairs {
            b.set(pr[0], pr[1], (c % p as usize) as u8);
            c /= p as usize;
        }
        out.push(b);
    }
    out
}

/// Fibres of the reduct map on k points: A-encoding -> structures of B.
fn fibres(kind : Kind, k : usize) -> HashMap<Vec<u8>, Vec<BS>> {
    let mut out : HashMap<Vec<u8>, Vec<BS>> = HashMap::new();
    let id : Vec<usize> = (0..k).collect();
    for b in all_b(kind.p(), k) {
        out.entry(enc_a(kind, &b, &id)).or_default().push(b);
    }
    out
}

/// The structure whose point i is the point s[i] of b.
fn relabel(b : &BS, s : &[usize]) -> BS {
    let k = s.len();
    let mut out = BS::empty(b.p, k);
    for i in 0..k {
        for j in 0..k {
            if i != j {
                out.e[i][j] = b.e[s[i]][s[j]];
            }
        }
    }
    out
}

/// The structures of B on the points of y with the same reduct as y: for a
/// Γ-two-graph the switching class (checked against `fibres` in `selftest`),
/// for the random graph y itself.
fn fibre_of(kind : Kind, y : &BS) -> Vec<BS> {
    if kind == Kind::R {
        return vec![y.clone()];
    }
    let k = y.n();
    let p = y.p as usize;
    let mut out = vec![];
    if k == 0 {
        return vec![y.clone()];
    }
    for code in 0..p.pow((k - 1) as u32) {
        let mut f = vec![0usize; k];
        let mut c = code;
        for slot in f.iter_mut().skip(1) {
            *slot = c % p;
            c /= p;
        }
        let mut z = BS::empty(y.p, k);
        for a in 0..k {
            for b in 0..k {
                if a != b {
                    // e'(a, b) = e(a, b) + f(b) − f(a).
                    z.e[a][b] = ((y.e[a][b] as usize + f[b] + p - f[a]) % p) as u8;
                }
            }
        }
        out.push(z);
    }
    out
}

fn versions<F : Fl>(kind : Kind, g : &Gen<F>, _fib : &HashMap<Vec<u8>, Vec<BS>>) -> Vec<Gen<F>> {
    let k = g.b.n();
    let sigmas = if kind.ordered() { vec![(0..k).collect::<Vec<_>>()] } else { perms(k) };
    let mut out = vec![];
    for s in sigmas {
        // Point i of the version is the point s[i] of the generator.
        let y0 = relabel(&g.b, &s);
        let mut inv = vec![0; k];
        for (i, &x) in s.iter().enumerate() {
            inv[x] = i;
        }
        let coef : Vec<(Vec<usize>, F)> = g
            .coef
            .iter()
            .map(|(a, x)| {
                let mut a2 : Vec<usize> = a.iter().map(|&y| inv[y]).collect();
                a2.sort();
                (a2, x.clone())
            })
            .collect();
        for y in fibre_of(kind, &y0) {
            out.push(Gen { b : y, coef : coef.clone() });
        }
    }
    out
}

fn selftest() {
    // Switching classes are the fibres of the reduct map.
    for kind in [Kind::A3, Kind::T3Ord, Kind::T, Kind::T3, Kind::R] {
        for k in 2..=5 {
            let fib = fibres(kind, k);
            let id : Vec<usize> = (0..k).collect();
            for (code, list) in &fib {
                let mut ours = fibre_of(kind, &list[0]);
                ours.sort_by(|a, b| a.e.cmp(&b.e));
                ours.dedup();
                let mut theirs = list.clone();
                theirs.sort_by(|a, b| a.e.cmp(&b.e));
                assert_eq!(ours, theirs, "fibre mismatch");
                for y in &ours {
                    assert_eq!(&enc_a(kind, y, &id), code);
                }
            }
            println!("selftest: {kind:?}, {k} points: {} reducts, every fibre is the switching class (or a single structure for R)", fib.len());
        }
    }
    // Numbers of structures of A_3 and T_3^< with n points (2^C(n-1,2), 3^C(n-1,2)).
    for (kind, n) in [(Kind::A3, 6), (Kind::T3Ord, 5)] {
        let id : Vec<usize> = (0..n).collect();
        let mut codes : Vec<Vec<u8>> = all_b(kind.p(), n).iter().map(|b| enc_a(kind, b, &id)).collect();
        codes.sort();
        codes.dedup();
        println!("selftest: {kind:?}: {} structures with {n} points", codes.len());
    }
}

// ---------------------------------------------------------------------------
// The lower bound (L).
// ---------------------------------------------------------------------------

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n : usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// A random structure of B on n + extra points that contains s, with the
/// points of s at the returned positions.
fn random_window(s : &BS, extra : usize, rng : &mut Rng) -> (BS, Vec<usize>) {
    let n = s.n();
    let total = n + extra;
    // Choose the positions of the old points.
    let mut is_old = vec![true; n];
    is_old.extend(vec![false; extra]);
    for i in (1..total).rev() {
        let j = rng.below(i + 1);
        is_old.swap(i, j);
    }
    let pos : Vec<usize> = (0..total).filter(|&i| is_old[i]).collect();
    let mut w = BS::empty(s.p, total);
    for x in 0..total {
        for y in x + 1..total {
            w.set(x, y, (rng.below(s.p as usize)) as u8);
        }
    }
    for i in 0..n {
        for j in 0..n {
            if i != j {
                w.e[pos[i]][pos[j]] = s.e[i][j];
            }
        }
    }
    (w, pos)
}

/// Adds to `acc` (over the columns of s) the vectors of
/// span{e(g) : e embedding of the support of g into the window} ∩ V_S.
fn lower_bound_window<F : Fl>(kind : Kind, gens : &[Gen<F>], win : &BS, pos : &[usize], d : usize, acc : &mut Ech<F>) {
    let total = win.n();
    let cols = combos(total, d);
    let inside : Vec<bool> = cols.iter().map(|a| a.iter().all(|x| pos.contains(x))).collect();
    // Order: outside columns first.
    let mut order : Vec<usize> = (0..cols.len()).filter(|&i| !inside[i]).collect();
    let n_out = order.len();
    order.extend((0..cols.len()).filter(|&i| inside[i]));
    let col_index : HashMap<Vec<usize>, usize> = order.iter().enumerate().map(|(j, &i)| (cols[i].clone(), j)).collect();
    let mut e = Ech::<F>::new(cols.len());
    for g in gens {
        let k = g.b.n();
        let target = enc_a(kind, &g.b, &(0..k).collect::<Vec<_>>());
        let maps = if kind.ordered() { combos(total, k) } else { arrangements(total, k) };
        for phi in maps {
            if enc_a(kind, win, &phi) != target {
                continue;
            }
            let mut v = vec![F::zero(); cols.len()];
            for (a, x) in &g.coef {
                let mut img : Vec<usize> = a.iter().map(|&y| phi[y]).collect();
                img.sort();
                let j = col_index[&img];
                v[j] = v[j].add(x);
            }
            e.insert(&v);
        }
    }
    // Rows with a pivot among the inside columns span the intersection.
    let s_cols = combos(pos.len(), d);
    for (r, &p) in e.rows.iter().zip(&e.piv) {
        if p < n_out {
            continue;
        }
        let v : Vec<F> = s_cols
            .iter()
            .map(|a| {
                let img : Vec<usize> = a.iter().map(|&i| pos[i]).collect();
                r[col_index[&img]].clone()
            })
            .collect();
        acc.insert(&v);
    }
}

// ---------------------------------------------------------------------------
// Twin cogs (written from the definition in 15c, Lemma 1.5).
// ---------------------------------------------------------------------------

fn twin_cogs<F : Fl>(kind : Kind, m : usize, above : bool) -> Vec<Gen<F>> {
    let p = kind.p();
    let mut out = vec![];
    for y in all_b(p, m) {
        for code in 0..(p as usize).pow(m as u32) {
            let eps : Vec<u8> = (0..m).map(|i| ((code / (p as usize).pow(i as u32)) % p as usize) as u8).collect();
            let a_of = |i : usize| if above { 2 * i } else { 2 * i + 1 };
            let b_of = |i : usize| if above { 2 * i + 1 } else { 2 * i };
            let mut z = BS::empty(p, 2 * m);
            for i in 0..m {
                for j in 0..m {
                    if i < j {
                        for u in [a_of(i), b_of(i)] {
                            for w in [a_of(j), b_of(j)] {
                                z.set(u, w, y.e[i][j]);
                            }
                        }
                    }
                }
                z.set(a_of(i), b_of(i), eps[i]);
            }
            let mut coef = vec![];
            for kk in 0u32..(1 << m) {
                let mut set : Vec<usize> = (0..m).map(|i| if (kk >> i) & 1 == 1 { b_of(i) } else { a_of(i) }).collect();
                set.sort();
                let sign = if kk.count_ones() % 2 == 0 { 1 } else { -1 };
                coef.push((set, F::from_i64(sign)));
            }
            out.push(Gen { b : z, coef });
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Instances.
// ---------------------------------------------------------------------------

struct Outcome<F : Fl> {
    cols : Vec<Vec<usize>>,
    hat_a : Vec<Vec<F>>,
    dim_a : usize,
    dim_b : usize,
    rows_b : Vec<(Vec<usize>, Vec<F>)>,
    span_b : Ech<F>,
}

fn instance<F : Fl>(kind : Kind, keys_a : Keys, gens : &[Gen<F>], s : &BS, d : usize, fib : &HashMap<Vec<u8>, Vec<BS>>) -> Outcome<F> {
    let sa = local_spaces(kind, keys_a, gens, d);
    let (cols, rows_a) = conditions(kind, keys_a, &sa, s, d);
    let hat_a = closure(&rows_a, cols.len());
    let mut vers = vec![];
    for g in gens {
        vers.extend(versions(kind, g, fib));
    }
    let sb = local_spaces(kind, Keys::OrdB, &vers, d);
    let (_, rows_b) = conditions(kind, Keys::OrdB, &sb, s, d);
    let wb = closure(&rows_b, cols.len());
    let mut span_b = Ech::<F>::new(cols.len());
    for v in &wb {
        span_b.insert(v);
    }
    let mut span_a = Ech::<F>::new(cols.len());
    for v in &hat_a {
        span_a.insert(v);
    }
    for v in &wb {
        assert!(span_a.contains(v), "Ŵ^B ∩ V_S is not inside Ŵ^A ∩ V_S");
    }
    Outcome { dim_a : hat_a.len(), dim_b : wb.len(), cols, hat_a, rows_b, span_b }
}

fn lower_bound<F : Fl>(kind : Kind, gens : &[Gen<F>], s : &BS, d : usize, windows : usize, extra : usize, target : usize, rng : &mut Rng) -> usize {
    let mut acc = Ech::<F>::new(combos(s.n(), d).len());
    let id : Vec<usize> = (0..s.n()).collect();
    lower_bound_window(kind, gens, s, &id, d, &mut acc);
    for _ in 0..windows {
        if acc.rank() >= target {
            break;
        }
        let (w, pos) = random_window(s, extra, rng);
        lower_bound_window(kind, gens, &w, &pos, d, &mut acc);
    }
    acc.rank()
}

fn vec_of<F : Fl>(cols : &[Vec<usize>], entries : &[(&[usize], i64)]) -> Vec<F> {
    let mut v = vec![F::zero(); cols.len()];
    for (a, x) in entries {
        let j = cols.iter().position(|c| c.as_slice() == *a).expect("column");
        v[j] = v[j].add(&F::from_i64(*x));
    }
    v
}

/// Checks a printed failure: u ∈ Ŵ^A ∩ V_S, u ∉ Ŵ^B ∩ V_S, and the printed
/// f is a condition of B (a combination of the computed conditions) with
/// f(u) as printed.
fn check_failure<F : Fl>(label : &str, kind : Kind, keys_a : Keys, gens : &[Gen<F>], s : &BS, d : usize, u : &[(&[usize], i64)], f : Option<&[(&[usize], i64)]>, fu : Option<i64>) {
    let fib : HashMap<Vec<u8>, Vec<BS>> = HashMap::new();
    let vcount : usize = gens.iter().map(|g| versions(kind, g, &fib).len()).sum();
    let o = instance(kind, keys_a, gens, s, d, &fib);
    let uu : Vec<F> = vec_of(&o.cols, u);
    let mut sa = Ech::<F>::new(o.cols.len());
    for v in &o.hat_a {
        sa.insert(v);
    }
    let in_a = sa.contains(&uu);
    let in_b = o.span_b.contains(&uu);
    print!("{label}: {} | versions {vcount} | dim Ŵ^A ∩ V_S = {} | dim Ŵ^B ∩ V_S = {} | u in Ŵ^A: {in_a} | u in Ŵ^B: {in_b}", F::name(), o.dim_a, o.dim_b);
    if let Some(f) = f {
        let ff : Vec<F> = vec_of(&o.cols, f);
        // f is a condition of B iff it lies in the span of the condition rows.
        let mut rs = Ech::<F>::new(o.cols.len());
        for (_, r) in &o.rows_b {
            rs.insert(r);
        }
        let is_cond = rs.contains(&ff);
        // Is it a combination of the conditions at the stated tuple size?
        print!(" | printed f is a condition of B: {is_cond} | f(u) = {:?}", dot(&ff, &uu));
        if let Some(x) = fu {
            print!(" (printed {x}: {})", dot(&ff, &uu) == F::from_i64(x));
        }
    }
    println!();
}

fn examples() {
    // Example 2.1: T_3^<, F_3, d = 2, the twin cog of the B-structure with no arc.
    {
        let x = BS::empty(3, 4);
        let g = Gen::<Fp<3>> { b : x, coef : vec![(vec![0, 2], Fp(1)), (vec![1, 2], Fp(2)), (vec![0, 3], Fp(2)), (vec![1, 3], Fp(1))] };
        let s = BS::from_pairs(3, 5, &[(0, 3), (1, 3), (0, 4), (1, 4), (2, 4)]);
        let u : &[(&[usize], i64)] = &[(&[0, 3], 1), (&[2, 3], 2), (&[0, 4], 2), (&[2, 4], 1)];
        let f : &[(&[usize], i64)] = &[(&[0, 1], 2), (&[0, 2], 2), (&[1, 2], 2), (&[0, 3], 1), (&[1, 3], 1), (&[2, 3], 2), (&[0, 4], 1), (&[1, 4], 1), (&[2, 4], 1), (&[3, 4], 2)];
        check_failure("Example 2.1 (T_3^<, d = 2)", Kind::T3Ord, Keys::OrdA, &[g], &s, 2, u, Some(f), Some(2));
    }
    // Observation 2.2.2: A_3, F_2, d = 2.
    {
        let x = BS::empty(2, 4);
        let g = Gen::<Fp<2>> { b : x, coef : vec![(vec![0, 2], Fp(1)), (vec![1, 2], Fp(1)), (vec![0, 3], Fp(1)), (vec![1, 3], Fp(1))] };
        let s = BS::from_pairs(2, 6, &[(1, 5), (2, 5), (3, 5)]);
        let u : &[(&[usize], i64)] = &[(&[0, 2], 1), (&[1, 2], 1), (&[0, 5], 1), (&[1, 5], 1)];
        let mut f : Vec<(&[usize], i64)> = vec![];
        let pairs = combos(6, 2);
        let nonedges : Vec<Vec<usize>> = pairs.into_iter().filter(|a| s.e[a[0]][a[1]] == 0).collect();
        for a in &nonedges {
            f.push((a.as_slice(), 1));
        }
        check_failure("Observation 2.2.2 (A_3, d = 2)", Kind::A3, Keys::OrdA, &[g], &s, 2, u, Some(&f), Some(1));
    }
    // Observation 2.2.4: A_3, F_2, d = 3.
    {
        let x = BS::empty(2, 4);
        let g = Gen::<Fp<2>> { b : x, coef : vec![(vec![0, 1, 2], Fp(1)), (vec![0, 1, 3], Fp(1)), (vec![1, 2, 3], Fp(1))] };
        let s = BS::from_pairs(2, 7, &[(1, 2), (1, 6), (2, 4), (3, 4), (3, 6), (4, 6)]);
        let u : &[(&[usize], i64)] = &[(&[0, 1, 3], 1), (&[0, 2, 3], 1), (&[0, 1, 4], 1), (&[1, 2, 4], 1)];
        let f : &[(&[usize], i64)] = &[(&[1, 2, 4], 1), (&[2, 3, 4], 1), (&[1, 3, 6], 1), (&[1, 4, 6], 1), (&[2, 4, 6], 1)];
        check_failure("Observation 2.2.4 (A_3, d = 3)", Kind::A3, Keys::OrdA, &[g], &s, 3, u, Some(f), Some(1));
    }
    // Section 2.3, Observation 4: T_3^<, F_3, d = 3.
    {
        let x = BS::empty(3, 4);
        let g = Gen::<Fp<3>> { b : x, coef : vec![(vec![0, 1, 2], Fp(1)), (vec![0, 1, 3], Fp(2)), (vec![1, 2, 3], Fp(1))] };
        let s = BS::from_pairs(3, 5, &[(1, 3), (0, 4), (1, 4), (2, 4)]);
        let u : &[(&[usize], i64)] = &[(&[0, 1, 2], 1), (&[0, 2, 3], 1), (&[0, 1, 4], -1), (&[1, 3, 4], 1)];
        let f : &[(&[usize], i64)] = &[(&[0, 1, 4], 1), (&[0, 2, 4], 1), (&[1, 2, 4], 1)];
        check_failure("Section 2.3, Obs. 4 (T_3^<, d = 3)", Kind::T3Ord, Keys::OrdA, &[g], &s, 3, u, Some(f), Some(-1));
    }
    // Example 3.1: T_3, d = 3, coarse. A 4-point structure of T_3 with all
    // four 3-sets chiral: the oriented graph with the single arc 3 -> 0 has
    // c ≠ 0 exactly on the 3-sets that contain 0 and 3; we need all four.
    // Search the 4-point oriented graphs for one with c ≠ 0 on all 3-sets.
    {
        let id : Vec<usize> = (0..4).collect();
        let x = all_b(3, 4).into_iter().find(|b| enc_a(Kind::T3, b, &id) == vec![1, 2, 2, 1]).unwrap();
        let g = Gen::<Rat> { b : x, coef : vec![(vec![0, 1, 2], Rat::from_i64(1)), (vec![0, 1, 3], Rat::from_i64(1)), (vec![0, 2, 3], Rat::from_i64(-1)), (vec![1, 2, 3], Rat::from_i64(-1))] };
        let s = BS::from_pairs(3, 6, &[(5, 0)]);
        let u : &[(&[usize], i64)] = &[(&[0, 1, 5], -1), (&[0, 2, 5], 1)];
        let f : &[(&[usize], i64)] = &[(&[0, 1, 5], 1)];
        println!("  (Example 3.1: generator structure {:?}, c on 3-sets {:?})", g.b.e, enc_a(Kind::T3, &g.b, &id));
        check_failure("Example 3.1 (T_3, d = 3, coarse)", Kind::T3, Keys::Coarse, &[g.clone()], &s, 3, u, Some(f), Some(-1));
        check_failure("Example 3.1 (T_3, d = 3, refined)", Kind::T3, Keys::Refined, &[g], &s, 3, u, None, None);
    }
    // Example 3.2: R, d = 3, coarse: sum of the 3-subsets of the perfect
    // matching 02, 13; S = perfect matching 02, 13, 45.
    {
        let x = BS::from_pairs(2, 4, &[(0, 2), (1, 3)]);
        let one = Rat::from_i64(1);
        let g = Gen::<Rat> { b : x, coef : vec![(vec![0, 1, 2], one.clone()), (vec![0, 1, 3], one.clone()), (vec![0, 2, 3], one.clone()), (vec![1, 2, 3], one)] };
        let s = BS::from_pairs(2, 6, &[(0, 2), (1, 3), (4, 5)]);
        // u = 1/2 {0,1,2} + 1/2 {0,2,3} − {0,2,4} + {1,3,4}; scale by 2.
        let u : &[(&[usize], i64)] = &[(&[0, 1, 2], 1), (&[0, 2, 3], 1), (&[0, 2, 4], -2), (&[1, 3, 4], 2)];
        check_failure("Example 3.2 (R, d = 3, coarse; u scaled by 2)", Kind::R, Keys::Coarse, &[g.clone()], &s, 3, u, None, None);
        check_failure("Example 3.2 (R, d = 3, refined)", Kind::R, Keys::Refined, &[g], &s, 3, u, None, None);
    }
    // Example 3.3: R, d = 4, coarse.
    {
        let x = BS::from_pairs(2, 5, &[(0, 2), (0, 4), (1, 3)]);
        let g = Gen::<Rat> { b : x, coef : vec![(vec![0, 1, 2, 4], Rat::from_i64(1)), (vec![0, 2, 3, 4], Rat::from_i64(1)), (vec![1, 2, 3, 4], Rat::from_i64(-1))] };
        let s = BS::from_pairs(2, 6, &[(0, 2), (0, 5), (1, 3), (1, 5)]);
        let u : &[(&[usize], i64)] = &[
            (&[0, 2, 3, 4], 1),
            (&[1, 2, 3, 4], -1),
            (&[0, 2, 3, 5], 1),
            (&[1, 2, 3, 5], -1),
            (&[0, 2, 4, 5], -1),
            (&[1, 2, 4, 5], 1),
            (&[0, 3, 4, 5], -1),
            (&[1, 3, 4, 5], 1),
        ];
        let f : &[(&[usize], i64)] = &[(&[1, 2, 3, 4], 1), (&[0, 2, 3, 5], 1), (&[0, 2, 4, 5], 1)];
        check_failure("Example 3.3 (R, d = 4, coarse)", Kind::R, Keys::Coarse, &[g.clone()], &s, 4, u, Some(f), Some(-1));
        check_failure("Example 3.3 (R, d = 4, refined)", Kind::R, Keys::Refined, &[g], &s, 4, u, None, None);
    }
}

/// Example 3.1, second paragraph: the length-3 twin cog of T_3 (coarse).
fn ex31b() {
    let mut z = BS::empty(3, 6);
    // a_i = 2i, b_i = 2i + 1 (b_i directly above a_i). The B-type of a: the
    // arc a_1 -> a_3, copied to all pairs of copies.
    for u in [0, 1] {
        for w in [4, 5] {
            z.set(u, w, 1);
        }
    }
    // eps: the arc b_2 -> a_2, no arc between a_1, b_1 and between a_3, b_3.
    z.set(3, 2, 1);
    let mut coef = vec![];
    for kk in 0u32..8 {
        let mut set : Vec<usize> = (0..3).map(|i| if (kk >> i) & 1 == 1 { 2 * i + 1 } else { 2 * i }).collect();
        set.sort();
        coef.push((set, Rat::from_i64(if kk.count_ones() % 2 == 0 { 1 } else { -1 })));
    }
    let g = Gen { b : z, coef };
    let s = BS::from_pairs(3, 6, &[(3, 0), (4, 1), (5, 2)]);
    let fib : HashMap<Vec<u8>, Vec<BS>> = HashMap::new();
    for keys in [Keys::Coarse, Keys::Refined] {
        let o = instance(Kind::T3, keys, std::slice::from_ref(&g), &s, 3, &fib);
        let support : Vec<String> = o.hat_a.first().map_or(vec![], |v| o.cols.iter().zip(v).filter(|(_, x)| !x.is_zero()).map(|(a, x)| format!("{a:?}: {x:?}")).collect());
        println!("Example 3.1 (cog, T_3, d = 3, {keys:?}): dim Ŵ^A ∩ V_S = {} | dim Ŵ^B ∩ V_S = {} | basis vector of the local side: {} entries: {}", o.dim_a, o.dim_b, support.len(), support.join(", "));
    }
}

/// Random structure of B on n points.
fn random_b(p : u8, n : usize, rng : &mut Rng) -> BS {
    let mut b = BS::empty(p, n);
    for x in 0..n {
        for y in x + 1..n {
            b.set(x, y, rng.below(p as usize) as u8);
        }
    }
    b
}

fn lower<F : Fl>(kind : Kind, d : usize, n : usize, tries : usize, windows : usize, extra : usize, seed : u64, around : bool) {
    let mut rng = Rng(seed);
    let fib : HashMap<Vec<u8>, Vec<BS>> = HashMap::new();
    let mut cogs = twin_cogs::<F>(kind, d, true);
    cogs.extend(twin_cogs::<F>(kind, d, false));
    let (mut inst, mut nonzero, mut exact_l, mut exact_b, mut fail_b) = (0, 0, 0, 0, 0);
    let mut worst = 0;
    for g in &cogs {
        for _ in 0..tries {
            // around: S is the support of the cog with n − 2d random points added.
            let s = if around { random_window(&g.b, n - 2 * d, &mut rng).0 } else { random_b(kind.p(), n, &mut rng) };
            let o = instance(kind, Keys::OrdA, std::slice::from_ref(g), &s, d, &fib);
            inst += 1;
            if o.dim_a == 0 {
                continue;
            }
            nonzero += 1;
            if o.dim_b == o.dim_a {
                exact_b += 1;
            } else {
                fail_b += 1;
            }
            let lb = lower_bound(kind, std::slice::from_ref(g), &s, d, windows, extra, o.dim_a, &mut rng);
            assert!(lb <= o.dim_b, "the lower bound exceeds the B-side: a bug");
            if lb == o.dim_a {
                exact_l += 1;
            } else {
                worst = worst.max(o.dim_a - lb);
            }
        }
    }
    println!(
        "lower {kind:?} {} d = {d} | {} twin cogs (both sides) | S with {n} points{}, {tries} per cog | instances {inst} | non-zero local side {nonzero} | method (B): exact {exact_b}, not exact {fail_b} | lower bound (L) reaches dim Ŵ^A ∩ V_S in {exact_l} | largest remaining gap {worst}",
        F::name(),
        cogs.len(),
        if around { " (around the cog)" } else { "" }
    );
}

fn random_pm1<F : Fl>(kind : Kind, k : usize, d : usize, rng : &mut Rng) -> Gen<F> {
    loop {
        let b = random_b(kind.p(), k, rng);
        let mut coef = vec![];
        let mut used = vec![false; k];
        for a in combos(k, d) {
            let v = rng.below(3) as i64 - 1;
            if v != 0 {
                for &x in &a {
                    used[x] = true;
                }
                coef.push((a, F::from_i64(v)));
            }
        }
        if used.iter().all(|&u| u) {
            return Gen { b, coef };
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn compare<F : Fl>(kind : Kind, d : usize, k : usize, n : usize, maxgen : usize, maxs : usize, seed : u64, keys_a : Keys, windows : usize, extra : usize) {
    let mut rng = Rng(seed);
    let fib : HashMap<Vec<u8>, Vec<BS>> = HashMap::new();
    let (mut inst, mut nonzero, mut exact_b, mut exact_l) = (0, 0, 0, 0);
    let mut fails = vec![];
    for _ in 0..maxgen {
        let g = random_pm1::<F>(kind, k, d, &mut rng);
        for _ in 0..maxs {
            let s = random_b(kind.p(), n, &mut rng);
            let o = instance(kind, keys_a, std::slice::from_ref(&g), &s, d, &fib);
            inst += 1;
            if o.dim_a == 0 {
                continue;
            }
            nonzero += 1;
            if o.dim_a == o.dim_b {
                exact_b += 1;
            } else {
                fails.push((o.dim_a, o.dim_b));
            }
            if windows > 0 {
                let lb = lower_bound(kind, std::slice::from_ref(&g), &s, d, windows, extra, o.dim_a, &mut rng);
                assert!(lb <= o.dim_b);
                if lb == o.dim_a {
                    exact_l += 1;
                }
            }
        }
    }
    println!(
        "compare {kind:?} {} d = {d} keys {keys_a:?} | {maxgen} random {{0,±1}} generators on {k} points × {maxs} random S with {n} points | instances {inst} | non-zero local side {nonzero} | method (B) exact {exact_b}, not exact {} | lower bound (L) reaches the local side in {exact_l} (windows {windows}, +{extra} points)",
        F::name(),
        fails.len()
    );
    if !fails.is_empty() {
        println!("  first failures (dim A, dim B): {:?}", &fails[..fails.len().min(5)]);
    }
}


/// phi CASE N: for d = 2, all twin cogs (both sides) and all structures S
/// with N points (switching normal form e(0, y) = 0), over F_p with p = 2
/// (A_3) or p = 3 (T_3^<). Tests whether W ∩ V_S = Ŵ^A ∩ V_S ∩ ker(φ_T),
/// where φ_T(v) = Σ_{x<y} v(x, y) e(x, y) for the B-structure e on S
/// (the cocycle functional of 13b, Theorem 2.5, on balanced vectors).
fn phi<F : Fl>(kind : Kind, n : usize, maxs : usize) {
    let p = kind.p();
    let fib : HashMap<Vec<u8>, Vec<BS>> = HashMap::new();
    let mut cogs : Vec<Gen<F>> = twin_cogs(kind, 2, true);
    cogs.extend(twin_cogs(kind, 2, false));
    let mut ss = vec![];
    for b in all_b(p, n) {
        if (1..n).all(|y| b.e[0][y] == 0) {
            ss.push(b);
        }
    }
    if ss.len() > maxs {
        let stride = ss.len() / maxs;
        ss = ss.into_iter().step_by(stride).take(maxs).collect();
    }
    let (mut inst, mut fail, mut identity, mut phi_on_w, mut unbalanced, mut phi_nonzero) = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
    let mut maxdiff = 0usize;
    for g in &cogs {
        for s in &ss {
            inst += 1;
            let o = instance(kind, Keys::OrdA, std::slice::from_ref(g), s, 2, &fib);
            let phirow : Vec<F> = o.cols.iter().map(|a| F::from_i64(s.e[a[0]][a[1]] as i64)).collect();
            // balance of the local side
            for v in &o.hat_a {
                for x in 0..n {
                    let mut r = F::zero();
                    let mut c = F::zero();
                    for (j, a) in o.cols.iter().enumerate() {
                        if a[0] == x { r = r.add(&v[j]); }
                        if a[1] == x { c = c.add(&v[j]); }
                    }
                    if !r.is_zero() || !c.is_zero() { unbalanced += 1; }
                }
            }
            let nz = o.hat_a.iter().any(|v| !dot(&phirow, v).is_zero());
            if nz { phi_nonzero += 1; }
            if o.span_b.rows.iter().any(|v| !dot(&phirow, v).is_zero()) { phi_on_w += 1; }
            let dim_ker = o.dim_a - if nz { 1 } else { 0 };
            if dim_ker == o.dim_b { identity += 1; }
            if o.dim_a != o.dim_b { fail += 1; maxdiff = maxdiff.max(o.dim_a - o.dim_b); }
        }
    }
    println!("phi {:?} {} d = 2 | {} twin cogs (both sides) | {} structures S with {} points | instances {} | not exact {} (largest difference {}) | φ_T non-zero on Ŵ^A ∩ V_S: {} | φ_T non-zero on W ∩ V_S: {} | identity W ∩ V_S = Ŵ^A ∩ V_S ∩ ker φ_T holds: {} | unbalanced local-side vectors: {}", kind, F::name(), cogs.len(), ss.len(), n, inst, fail, maxdiff, phi_nonzero, phi_on_w, identity, unbalanced);
}

/// isocount CASE N: the number of isomorphism types of structures of the
/// unordered reduct A (T, T3 or R) on N points, by canonical forms over all
/// permutations (structures of B in switching normal form e(0, y) = 0).
fn isocount(kind : Kind, n : usize) {
    let ps = perms(n);
    let mut seen : std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
    for b in all_b(kind.p(), n) {
        if kind != Kind::R && !(1..n).all(|y| b.e[0][y] == 0) {
            continue;
        }
        let canon = ps.iter().map(|l| enc_a(kind, &b, l)).min().unwrap();
        seen.insert(canon);
    }
    println!("isocount {:?} n = {}: {} isomorphism types", kind, n, seen.len());
}

/// aside CASE FIELD D K N (ordered cases): all generators with coefficients in
/// {0, ±1} up to sign on all structures of A with K points (every point in a
/// d-set with a non-zero coefficient), against all structures S of A with N
/// points. Prints the number of instances with Ŵ^A ∩ V_S ≠ 0 and the sum of
/// the dimensions: a fingerprint of the A-side of the report's runs.
fn aside<F : Fl>(kind : Kind, d : usize, k : usize, n : usize) {
    let p = kind.p();
    let norm = |m : usize| -> Vec<BS> { all_b(p, m).into_iter().filter(|b| (1..m).all(|y| b.e[0][y] == 0)).collect() };
    let xs = norm(k);
    let ss = norm(n);
    let sets = combos(k, d);
    let mut gens : Vec<Gen<F>> = vec![];
    let total = 3usize.pow(sets.len() as u32);
    for x in &xs {
        for code in 1..total {
            let mut c = code;
            let mut coef = vec![];
            for a in &sets {
                let t = c % 3;
                c /= 3;
                if t == 1 { coef.push((a.clone(), F::one())); }
                if t == 2 { coef.push((a.clone(), F::from_i64(-1))); }
            }
            // first non-zero coefficient positive
            if coef[0].1 != F::one() { continue; }
            let covered = (0..k).all(|y| coef.iter().any(|(a, _)| a.contains(&y)));
            if !covered { continue; }
            gens.push(Gen { b : x.clone(), coef });
        }
    }
    let (mut inst, mut nz, mut sum) = (0usize, 0usize, 0usize);
    for g in &gens {
        let sa = local_spaces(kind, Keys::OrdA, std::slice::from_ref(g), d);
        for s in &ss {
            let (cols, rows) = conditions(kind, Keys::OrdA, &sa, s, d);
            let dim = closure(&rows, cols.len()).len();
            inst += 1;
            if dim > 0 { nz += 1; }
            sum += dim;
        }
    }
    println!("aside {:?} {} d = {} | {} generators on {} points | {} structures S with {} points | instances {} | with a non-zero local side {} (sum of dimensions {})", kind, F::name(), d, gens.len(), k, ss.len(), n, inst, nz, sum);
}

fn main() {
    let args : Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("examples") => examples(),
        Some("selftest") => selftest(),
        Some("ex31b") => ex31b(),
        Some("aside") => {
            let kind = Kind::parse(&args[1]);
            let d : usize = args[3].parse().unwrap();
            let k : usize = args[4].parse().unwrap();
            let n : usize = args[5].parse().unwrap();
            match args[2].as_str() {
                "0" => aside::<Rat>(kind, d, k, n),
                "2" => aside::<Fp<2>>(kind, d, k, n),
                "3" => aside::<Fp<3>>(kind, d, k, n),
                _ => panic!("field"),
            }
        }
        Some("isocount") => {
            let kind = Kind::parse(&args[1]);
            for n in 0..=args[2].parse::<usize>().unwrap() {
                isocount(kind, n);
            }
        }
        Some("phi") => {
            let kind = Kind::parse(&args[1]);
            let n : usize = args[2].parse().unwrap();
            let maxs : usize = args.get(3).map_or(usize::MAX, |s| s.parse().unwrap());
            match kind {
                Kind::A3 => phi::<Fp<2>>(kind, n, maxs),
                Kind::T3Ord => phi::<Fp<3>>(kind, n, maxs),
                _ => panic!("phi is for a3 and t3ord"),
            }
        }
        Some("lower") => {
            let kind = Kind::parse(&args[1]);
            let d : usize = args[3].parse().unwrap();
            let n : usize = args[4].parse().unwrap();
            let tries : usize = args[5].parse().unwrap();
            let windows : usize = args[6].parse().unwrap();
            let extra : usize = args[7].parse().unwrap();
            let seed : u64 = args.get(8).map_or(12345, |s| s.parse().unwrap());
            let around = args.get(9).is_some_and(|s| s == "around");
            match args[2].as_str() {
                "0" => lower::<Rat>(kind, d, n, tries, windows, extra, seed, around),
                "2" => lower::<Fp<2>>(kind, d, n, tries, windows, extra, seed, around),
                "3" => lower::<Fp<3>>(kind, d, n, tries, windows, extra, seed, around),
                _ => panic!("field"),
            }
        }
        Some("compare") => {
            let kind = Kind::parse(&args[1]);
            let d : usize = args[3].parse().unwrap();
            let k : usize = args[4].parse().unwrap();
            let n : usize = args[5].parse().unwrap();
            let maxgen : usize = args[6].parse().unwrap();
            let maxs : usize = args[7].parse().unwrap();
            let seed : u64 = args.get(8).map_or(999, |s| s.parse().unwrap());
            let keys = match args.get(9).map(|s| s.as_str()) {
                Some("refined") => Keys::Refined,
                Some("coarse") => Keys::Coarse,
                _ => Keys::OrdA,
            };
            let windows : usize = args.get(10).map_or(0, |s| s.parse().unwrap());
            let extra : usize = args.get(11).map_or(3, |s| s.parse().unwrap());
            match args[2].as_str() {
                "0" => compare::<Rat>(kind, d, k, n, maxgen, maxs, seed, keys, windows, extra),
                "2" => compare::<Fp<2>>(kind, d, k, n, maxgen, maxs, seed, keys, windows, extra),
                "3" => compare::<Fp<3>>(kind, d, k, n, maxgen, maxs, seed, keys, windows, extra),
                _ => panic!("field"),
            }
        }
        _ => println!("usage: check15c_tests examples | lower CASE FIELD D N TRIES WINDOWS EXTRA [seed] | compare CASE FIELD D K N MAXGEN MAXS [seed] [ordered|refined|coarse] [windows] [extra]"),
    }
}
