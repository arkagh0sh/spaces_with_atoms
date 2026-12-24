//! Adversarial tests for the convexly ordered binary branching C-relation at
//! level d >= 3 (`proof/18c-crel-computations.md`).
//!
//! ```text
//! cargo run --release --example crel18c_tests -- relations D
//! cargo run --release --example crel18c_tests -- moves SYSTEMATIC TRIALS MAXLEAVES MAXELEMENTS SEED
//! cargo run --release --example crel18c_tests -- extract MINLEAVES MAXLEAVES MAXELEMENTS
//! cargo run --release --example crel18c_tests -- span LEVEL MINY MAXY [SAMPLE SEED MAXVARS COMPLETE]
//! cargo run --release --example crel18c_tests -- controls
//! cargo run --release --example crel18c_tests -- level D MAXLEAVES SLEAVES TRIALS SEED
//! ```
//!
//! T is the set of the leaves and the nodes. A finite closed subset of T is a
//! finite tree in which every vertex has a kind (leaf or node) and at most one
//! left child and at most one right child; a leaf has no child. Two closed
//! sets are in one G-orbit if and only if these trees are equal, and an
//! isomorphism of such trees extends to an automorphism (the finite tree is
//! contained in the tree of a finite set of leaves, and homogeneity applies).
//!
//! The program stores labelled trees with hash-consing. The label of a vertex
//! is a set of bits that says to which of the given sets the vertex belongs.
//! A vertex with label 0 is the meet of its two children. So the joint type of
//! several closed sets X_1, ..., X_k is one labelled tree: the closure of the
//! union with its labels. `merge` lists all joint types of two trees.

use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet};
use std::cmp::Reverse;
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::Arc;
use std::time::Instant;

// ---------------------------------------------------------------- hashing

#[derive(Default, Clone, Copy)]
struct Fx(u64);
impl Hasher for Fx {
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 29)
    }
    fn write(&mut self, bytes : &[u8]) {
        for &b in bytes {
            self.write_u64(b as u64);
        }
    }
    fn write_u8(&mut self, x : u8) { self.write_u64(x as u64) }
    fn write_u32(&mut self, x : u32) { self.write_u64(x as u64) }
    fn write_usize(&mut self, x : usize) { self.write_u64(x as u64) }
    fn write_u64(&mut self, x : u64) {
        self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
}
type Map<K, V> = HashMap<K, V, BuildHasherDefault<Fx>>;

struct Rng(u64);
impl Rng {
    fn new(seed : u64) -> Rng {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x1234_5678_9ABC_DEF1);
        for _ in 0..8 { r.next(); }
        r
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n : usize) -> usize {
        ((self.next() >> 20) % (n as u64)) as usize
    }
    fn shuffle<T>(&mut self, v : &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
}

// ---------------------------------------------------------------- labelled trees

type Id = u32;
const LEAF : u8 = 0;
const NODE : u8 = 1;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    kind : u8,
    lab : u32,
    l : Id,
    r : Id,
}

struct Forest {
    keys : Vec<Key>,
    map : Map<Key, Id>,
    memo : Map<(Id, Id), Arc<Vec<Id>>>,
}

impl Forest {
    fn new() -> Forest {
        Forest { keys : vec![Key { kind : 9, lab : 0, l : 0, r : 0 }], map : Map::default(), memo : Map::default() }
    }
    fn mk(&mut self, kind : u8, lab : u32, l : Id, r : Id) -> Id {
        let key = Key { kind, lab, l, r };
        if let Some(&id) = self.map.get(&key) {
            return id;
        }
        let id = self.keys.len() as Id;
        self.keys.push(key);
        self.map.insert(key, id);
        id
    }
    /// All joint types of the closed sets s and t (0 is the empty set).
    ///
    /// Correctness: let a and b be the largest elements of the two sets. Then
    /// exactly one of these cases holds: a = b; b is above a, and s lies on
    /// one side of b; a is above b, and t lies on one side of a; a and b are
    /// incomparable, and their meet is the top of the closure.
    fn merge(&mut self, s : Id, t : Id) -> Arc<Vec<Id>> {
        if s == 0 {
            return Arc::new(vec![t]);
        }
        if t == 0 {
            return Arc::new(vec![s]);
        }
        if let Some(v) = self.memo.get(&(s, t)) {
            return v.clone();
        }
        let a = self.keys[s as usize];
        let b = self.keys[t as usize];
        let mut out = Vec::new();
        if a.kind == b.kind {
            let ls = self.merge(a.l, b.l);
            let rs = self.merge(a.r, b.r);
            for &x in ls.iter() {
                for &y in rs.iter() {
                    out.push(self.mk(a.kind, a.lab | b.lab, x, y));
                }
            }
        }
        if b.kind == NODE {
            for &x in self.merge(s, b.l).iter() {
                out.push(self.mk(NODE, b.lab, x, b.r));
            }
            for &x in self.merge(s, b.r).iter() {
                out.push(self.mk(NODE, b.lab, b.l, x));
            }
        }
        if a.kind == NODE {
            for &x in self.merge(a.l, t).iter() {
                out.push(self.mk(NODE, a.lab, x, a.r));
            }
            for &x in self.merge(a.r, t).iter() {
                out.push(self.mk(NODE, a.lab, a.l, x));
            }
        }
        out.push(self.mk(NODE, 0, s, t));
        out.push(self.mk(NODE, 0, t, s));
        let out = Arc::new(out);
        self.memo.insert((s, t), out.clone());
        out
    }
    /// The closure of the set of the vertices v with f(label of v) != 0, with
    /// the new labels f(label of v).
    fn restrict(&mut self, t : Id, f : &dyn Fn(u32) -> u32) -> Id {
        if t == 0 {
            return 0;
        }
        let k = self.keys[t as usize];
        let l = self.restrict(k.l, f);
        let r = self.restrict(k.r, f);
        let lab = f(k.lab);
        if lab != 0 || (l != 0 && r != 0) {
            self.mk(k.kind, lab, l, r)
        } else {
            l | r
        }
    }
    fn show(&self, t : Id) -> String {
        if t == 0 {
            return "-".to_string();
        }
        let k = self.keys[t as usize];
        let mark = if k.lab == 0 { "".to_string() } else { format!("{:x}", k.lab) };
        if k.kind == LEAF {
            format!("l{mark}")
        } else {
            format!("n{}({},{})", mark, self.show(k.l), self.show(k.r))
        }
    }
    fn labels(&self, t : Id, out : &mut Vec<u32>) {
        if t != 0 {
            let k = self.keys[t as usize];
            out.push(k.lab);
            self.labels(k.l, out);
            self.labels(k.r, out);
        }
    }
}

// ---------------------------------------------------------------- shapes

/// A closed set as an explicit tree. The elements are numbered in preorder.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Shape {
    kind : Vec<u8>,
    l : Vec<Option<usize>>,
    r : Vec<Option<usize>>,
}

impl Shape {
    fn empty() -> Shape {
        Shape { kind : vec![], l : vec![], r : vec![] }
    }
    fn len(&self) -> usize {
        self.kind.len()
    }
    fn top(kind : u8, l : &Shape, r : &Shape) -> Shape {
        let mut s = Shape { kind : vec![kind], l : vec![None], r : vec![None] };
        for (side, part) in [(0, l), (1, r)] {
            if part.len() > 0 {
                let base = s.len();
                if side == 0 { s.l[0] = Some(base) } else { s.r[0] = Some(base) }
                for v in 0..part.len() {
                    s.kind.push(part.kind[v]);
                    s.l.push(part.l[v].map(|x| x + base));
                    s.r.push(part.r[v].map(|x| x + base));
                }
            }
        }
        s
    }
    /// The leaves, and the nodes with an empty side.
    fn generators(&self) -> Vec<usize> {
        (0..self.len()).filter(|&v| self.l[v].is_none() || self.r[v].is_none()).collect()
    }
    /// The generators with a free choice of the side of the new element.
    fn free_sides(&self) -> Vec<usize> {
        (0..self.len()).filter(|&v| self.l[v].is_none() && self.r[v].is_none()).collect()
    }
    fn subset(&self, set : u32) -> Shape {
        let mut f = Forest::new();
        let t = self.tree(&mut f, 0, &|v| if set >> v & 1 == 1 { 1 } else { 0 });
        let t = f.restrict(t, &|x| x);
        shape_of(&f, t)
    }
    fn tree(&self, f : &mut Forest, v : usize, lab : &dyn Fn(usize) -> u32) -> Id {
        if self.len() == 0 {
            return 0;
        }
        let l = self.l[v].map_or(0, |c| self.tree(f, c, lab));
        let r = self.r[v].map_or(0, |c| self.tree(f, c, lab));
        f.mk(self.kind[v], lab(v), l, r)
    }
    /// Whether the subset is closed under meets.
    fn is_closed(&self, set : u32) -> bool {
        self.closure(set) == set
    }
    fn closure(&self, set : u32) -> u32 {
        // below[v] = the elements of the set below or equal to v.
        let mut result = set;
        for v in 0..self.len() {
            let l = self.l[v].map_or(0, |c| self.cone(c));
            let r = self.r[v].map_or(0, |c| self.cone(c));
            if set & l != 0 && set & r != 0 {
                result |= 1 << v;
            }
        }
        result
    }
    fn cone(&self, v : usize) -> u32 {
        (1 << v) | self.l[v].map_or(0, |c| self.cone(c)) | self.r[v].map_or(0, |c| self.cone(c))
    }
    fn closed_subsets(&self) -> Vec<u32> {
        (0..1u32 << self.len()).filter(|&s| self.is_closed(s)).collect()
    }
    fn show(&self) -> String {
        let mut f = Forest::new();
        let t = self.tree(&mut f, 0, &|_| 0);
        f.show(t)
    }
    fn leaves(&self) -> u32 {
        (0..self.len()).filter(|&v| self.kind[v] == LEAF).fold(0, |m, v| m | 1 << v)
    }
}

fn shape_of(f : &Forest, t : Id) -> Shape {
    if t == 0 {
        return Shape::empty();
    }
    let k = f.keys[t as usize];
    Shape::top(k.kind, &shape_of(f, k.l), &shape_of(f, k.r))
}

/// All closed sets with n elements, up to isomorphism.
fn closed_types(n : usize) -> Vec<Shape> {
    let mut table : Vec<Vec<Shape>> = vec![vec![Shape::empty()]];
    for m in 1..=n {
        let mut list = Vec::new();
        if m == 1 {
            list.push(Shape::top(LEAF, &Shape::empty(), &Shape::empty()));
        }
        for a in 0..m {
            for l in &table[a] {
                for r in &table[m - 1 - a] {
                    list.push(Shape::top(NODE, l, r));
                }
            }
        }
        table.push(list);
    }
    table.pop().unwrap()
}

/// The full binary trees with n leaves: the closures of the n-sets of leaves.
fn full_trees(n : usize) -> Vec<Shape> {
    if n == 1 {
        return vec![Shape::top(LEAF, &Shape::empty(), &Shape::empty())];
    }
    let mut list = Vec::new();
    for a in 1..n {
        for l in &full_trees(a) {
            for r in &full_trees(n - a) {
                list.push(Shape::top(NODE, l, r));
            }
        }
    }
    list
}

/// The types of the closed subsets of the closures of d leaves.
fn types_at_level(d : usize) -> Vec<Shape> {
    let mut set = BTreeSet::new();
    for t in full_trees(d) {
        for s in t.closed_subsets() {
            set.insert(t.subset(s));
        }
    }
    let mut list : Vec<Shape> = set.into_iter().collect();
    list.sort_by_key(|s| (s.len(), s.clone()));
    list
}

// ---------------------------------------------------------------- elimination

/// Exact elimination over F_p (p > 0), or over the integers with pivots 1 and
/// -1 only (p = 0). In the second case a row that reduces to a non-zero row
/// without an entry 1 or -1 is refused; so `rank` is a lower bound for the
/// rank over every field, because the pivots give a minor 1 or -1.
struct Elim {
    p : i64,
    pivot_of : Vec<u32>,
    rows : Vec<(u32, Vec<(u32, i64)>)>,
    acc : Vec<i64>,
}

fn inverse(a : i64, p : i64) -> i64 {
    let (mut r, mut e, mut b) = (1i64, p - 2, a.rem_euclid(p));
    while e > 0 {
        if e & 1 == 1 { r = (r as i128 * b as i128 % p as i128) as i64; }
        b = (b as i128 * b as i128 % p as i128) as i64;
        e >>= 1;
    }
    r
}

impl Elim {
    fn new(p : i64, n : usize) -> Elim {
        Elim { p, pivot_of : vec![u32::MAX; n], rows : Vec::new(), acc : vec![0; n] }
    }
    fn rank(&self) -> usize {
        self.rows.len()
    }
    /// Reduces the vector. The result has no entry at a pivot column.
    fn reduce(&mut self, row : &[(u32, i64)]) -> Vec<(u32, i64)> {
        let p = self.p;
        let mut heap : BinaryHeap<Reverse<u32>> = BinaryHeap::new();
        let mut touched : Vec<u32> = Vec::with_capacity(row.len());
        for &(c, x) in row {
            touched.push(c);
            let y = self.acc[c as usize] + x;
            self.acc[c as usize] = if p > 0 { y.rem_euclid(p) } else { y };
            if self.pivot_of[c as usize] != u32::MAX { heap.push(Reverse(self.pivot_of[c as usize])); }
        }
        // A row has no entry at the pivots of the rows before it. So the
        // pivots are removed in increasing order of the rows.
        while let Some(Reverse(i)) = heap.pop() {
            let (c, _) = self.rows[i as usize];
            let x = self.acc[c as usize];
            if x == 0 { continue; }
            // The entry of row i at its pivot is 1.
            for &(k, y) in &self.rows[i as usize].1 {
                let old = self.acc[k as usize];
                let new = if p > 0 {
                    if p < (1 << 31) { (old + (p - x) * y).rem_euclid(p) } else { unreachable!() }
                } else {
                    old.checked_sub(x.checked_mul(y).expect("overflow")).expect("overflow")
                };
                self.acc[k as usize] = new;
                if old == 0 && new != 0 {
                    touched.push(k);
                    let q = self.pivot_of[k as usize];
                    if q != u32::MAX { heap.push(Reverse(q)); }
                }
            }
        }
        touched.sort_unstable();
        touched.dedup();
        let mut out = Vec::new();
        for c in touched {
            let x = std::mem::take(&mut self.acc[c as usize]);
            if x != 0 { out.push((c, x)); }
        }
        out
    }
    /// Returns true if the rank grows.
    fn insert(&mut self, row : &[(u32, i64)]) -> bool {
        let mut red = self.reduce(row);
        if red.is_empty() {
            return false;
        }
        let k = if self.p > 0 { Some(red.len() - 1) } else { red.iter().rposition(|&(_, x)| x == 1 || x == -1) };
        let Some(k) = k else {
            return false;
        };
        let (c, x) = red[k];
        if self.p > 0 {
            let inv = inverse(x, self.p);
            for e in red.iter_mut() { e.1 = e.1 * inv % self.p; }
        } else if x == -1 {
            for e in red.iter_mut() { e.1 = -e.1; }
        }
        self.pivot_of[c as usize] = self.rows.len() as u32;
        self.rows.push((c, red));
        true
    }
    /// A function f on the columns that vanishes on all rows, with f(c) = 1
    /// at the free column c and 0 at the other free columns (p > 0 only).
    fn functional(&self, c : u32) -> Vec<i64> {
        let mut f = vec![0i64; self.acc.len()];
        f[c as usize] = 1;
        for (piv, row) in self.rows.iter().rev() {
            let s : i128 = row.iter().filter(|e| e.0 != *piv).map(|&(k, x)| x as i128 * f[k as usize] as i128).sum();
            f[*piv as usize] = (-s).rem_euclid(self.p as i128) as i64;
        }
        f
    }
}

// ---------------------------------------------------------------- C1: relations

const BIG : i64 = 2_147_483_647;

/// The bits of the elements of the first, second and third tuple.
struct Relations {
    n : usize,
    forest : Forest,
    /// The closure of the tuple with the labels of the third tuple.
    third : Id,
    orbitals : Vec<Id>,
    index : Map<Id, usize>,
    agree : Vec<u32>,
    converse : Vec<usize>,
    identity : usize,
}

impl Relations {
    fn new(p : &Shape) -> Relations {
        let n = p.len();
        let mut f = Forest::new();
        let a = p.tree(&mut f, 0, &|v| 1 << v);
        let b = p.tree(&mut f, 0, &|v| 1 << (n + v));
        let c = p.tree(&mut f, 0, &|v| 1 << (2 * n + v));
        let orbitals : Vec<Id> = f.merge(a, b).to_vec();
        let index : Map<Id, usize> = orbitals.iter().enumerate().map(|(i, &t)| (t, i)).collect();
        assert_eq!(index.len(), orbitals.len(), "merge lists every joint type once");
        let low = (1u32 << n) - 1;
        let agree = orbitals.iter().map(|&t| {
            let mut labels = Vec::new();
            f.labels(t, &mut labels);
            labels.iter().fold(0, |m, &x| m | (x & (x >> n) & low))
        }).collect::<Vec<u32>>();
        let converse = orbitals.iter().map(|&t| {
            let s = f.restrict(t, &|x| ((x & low) << n) | (x >> n & low));
            index[&s]
        }).collect::<Vec<usize>>();
        let identity = (0..orbitals.len()).find(|&i| agree[i] == low).unwrap();
        assert_eq!(agree.iter().filter(|&&x| x == low).count(), 1);
        Relations { n, forest : f, third : c, orbitals, index, agree, converse, identity }
    }
    /// All pairs (k, m) such that (a, b) in i, (b, c) in k, (a, c) in m for
    /// some tuples a, b, c.
    fn compositions(&mut self, i : usize) -> Vec<(u32, u32)> {
        let n = self.n;
        let low = (1u32 << n) - 1;
        // The memo holds the lists of all pairs of subtrees; it is emptied
        // here to bound the memory.
        self.forest.memo.clear();
        let list = self.forest.merge(self.orbitals[i], self.third);
        let mut out = Vec::with_capacity(list.len());
        for &t in list.iter() {
            let bc = self.forest.restrict(t, &|x| x >> n);
            let ac = self.forest.restrict(t, &|x| (x & low) | ((x >> (2 * n) & low) << n));
            out.push((self.index[&bc] as u32, self.index[&ac] as u32));
        }
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// The classes of the relation that the orbitals of `generators` generate:
/// the orbitals (a, c) such that c is reached from a by steps in a generator
/// or a converse of a generator.
///
/// table[i] lists (k, m) as in `compositions`. If (a, c) is in l and (c, c')
/// is in i, then (c', c) is in i^-1, (c, a) is in l^-1 and (c', a) is in m
/// for some (l^-1, m) in table[i^-1]; and the converse of m contains (a, c').
fn component(rel : &Relations, table : &HashMap<usize, Vec<(u32, u32)>>, generators : &[usize]) -> BTreeSet<usize> {
    let mut steps : Vec<usize> = generators.iter().flat_map(|&i| [i, rel.converse[i]]).collect();
    steps.sort();
    steps.dedup();
    let mut seen = vec![false; rel.orbitals.len()];
    seen[rel.identity] = true;
    let mut queue = vec![rel.identity];
    while let Some(l) = queue.pop() {
        let lc = rel.converse[l] as u32;
        for &i in &steps {
            let list = &table[&rel.converse[i]];
            let start = list.partition_point(|&(k, _)| k < lc);
            for &(k, m) in &list[start..] {
                if k != lc { break; }
                let x = rel.converse[m as usize];
                if !seen[x] {
                    seen[x] = true;
                    queue.push(x);
                }
            }
        }
    }
    (0..seen.len()).filter(|&i| seen[i]).collect()
}

fn run_relations(d : usize) {
    for p in full_trees(d) {
        let start = Instant::now();
        let rel = Relations::new(&p);
        let count = rel.orbitals.len();
        println!("type {} : {} elements, {} orbitals", p.show(), rel.n, count);
        let chunks : Vec<Vec<usize>> = (0..24).map(|c| (0..count).filter(|i| i % 24 == c).collect()).collect();
        let table : HashMap<usize, Vec<(u32, u32)>> = chunks.par_iter().flat_map_iter(|chunk| {
            let mut own = Relations::new(&p);
            let mut out = Vec::new();
            for &i in chunk {
                out.push((i, own.compositions(i)));
            }
            out
        }).collect();
        println!("  composition table: {} triples (i, k, m), {:.1} s", table.values().map(|v| v.len()).sum::<usize>(), start.elapsed().as_secs_f64());
        let closed = p.closed_subsets();
        let same : HashMap<u32, BTreeSet<usize>> = closed.iter().map(|&s| (s, (0..count).filter(|&i| rel.agree[i] & s == s).collect())).collect();
        // Every agreement set is closed.
        assert!(rel.agree.iter().all(|a| closed.contains(a)));
        assert_eq!(same.values().collect::<HashSet<_>>().len(), closed.len(), "the relations same X' are distinct");
        // The principal relations.
        let principal : Vec<BTreeSet<usize>> = (0..count).into_par_iter().map(|i| component(&rel, &table, &[i])).collect();
        let mut failures = 0;
        for i in 0..count {
            if principal[i] != same[&rel.agree[i]] {
                failures += 1;
                if failures <= 5 {
                    println!("  REFUTED: orbital {} with agreement {:b} generates {} orbitals, same X' has {}", rel.forest.show(rel.orbitals[i]), rel.agree[i], principal[i].len(), same[&rel.agree[i]].len());
                }
            }
        }
        let distinct : BTreeSet<BTreeSet<usize>> = principal.iter().cloned().collect();
        // One orbital for each principal relation, for the joins.
        let mut list : Vec<(BTreeSet<usize>, Vec<usize>)> = Vec::new();
        for r in &distinct {
            let i = (0..count).find(|&i| principal[i] == *r).unwrap();
            list.push((r.clone(), vec![i]));
        }
        let mut first = 0;
        while first < list.len() {
            for second in 0..first {
                let mut g = list[first].1.clone();
                g.extend(&list[second].1);
                let join = component(&rel, &table, &g);
                if !list.iter().any(|x| x.0 == join) {
                    list.push((join, g));
                }
            }
            first += 1;
        }
        let all_same = list.iter().all(|x| same.values().any(|s| *s == x.0));
        println!("  principal relations: {} distinct, {} orbitals whose relation is not same X'", distinct.len(), failures);
        println!("  all invariant equivalence relations: {}; closed subsets: {}; every relation is same X': {}; {:.1} s", list.len(), closed.len(), all_same, start.elapsed().as_secs_f64());
        let leaf_only = (0..1u32 << rel.n).filter(|s| s & !p.leaves() == 0).count();
        println!("  control: relations \"same set of leaves\" alone would be {leaf_only}");
    }
}

// ---------------------------------------------------------------- cogs

/// The tree of the closure of X and X' (Section "cogs" of the report): the
/// element v of X has the bit v, the new element v' has the bit n + v.
/// `side[v]` = 0: v is on the left side of v' (for a leaf: of the new node).
/// The side is forced for a node with one empty side.
fn cog_tree(x : &Shape, side : &[u8], f : &mut Forest) -> Id {
    fn build(x : &Shape, side : &[u8], f : &mut Forest, v : usize) -> Id {
        let n = x.len();
        if x.kind[v] == LEAF {
            let old = f.mk(LEAF, 1 << v, 0, 0);
            let new = f.mk(LEAF, 1 << (n + v), 0, 0);
            return if side[v] == 0 { f.mk(NODE, 0, old, new) } else { f.mk(NODE, 0, new, old) };
        }
        let l = x.l[v].map_or(0, |c| build(x, side, f, c));
        let r = x.r[v].map_or(0, |c| build(x, side, f, c));
        let old = f.mk(NODE, 1 << v, l, r);
        if l != 0 && r != 0 {
            return old;
        }
        let left = if l != 0 { true } else if r != 0 { false } else { side[v] == 0 };
        if left { f.mk(NODE, 1 << (n + v), old, 0) } else { f.mk(NODE, 1 << (n + v), 0, old) }
    }
    if x.len() == 0 { 0 } else { build(x, side, f, 0) }
}

/// The label map of the set X_U: the element v of X keeps the bit v, or the
/// new element v' gets the bit v if v is in U. The bit `YBIT` is kept.
const YBIT : u32 = 1 << 30;
fn corner(n : usize, u : u32) -> impl Fn(u32) -> u32 {
    let low = (1u32 << n) - 1;
    move |x| (x & low & !u) | ((x >> n) & u) | (x & YBIT)
}

fn subsets(set : &[usize]) -> Vec<(u32, i64)> {
    (0..1u32 << set.len()).map(|m| {
        let u = set.iter().enumerate().filter(|(i, _)| m >> i & 1 == 1).fold(0, |a, (_, &g)| a | 1 << g);
        (u, if m.count_ones() % 2 == 0 { 1 } else { -1 })
    }).collect()
}

fn side_choices(x : &Shape) -> Vec<Vec<u8>> {
    let free = x.free_sides();
    (0..1u32 << free.len()).map(|m| {
        let mut side = vec![0u8; x.len()];
        for (i, &v) in free.iter().enumerate() { side[v] = (m >> i & 1) as u8; }
        side
    }).collect()
}

/// The result of the comparison of dimensions for one X, one side choice and
/// one Y.
#[derive(Clone, Default, Debug)]
struct SpanResult {
    vars : usize,
    equations : usize,
    dim_b : Vec<usize>,
    dim_a : Vec<usize>,
    /// Equations that a function depending on X \ {g} violates.
    easy_failures : usize,
}

/// For the primes in `primes` (0 = the integers with unit pivots): the
/// dimension of A (the invariant functions that vanish on the cogs) and of B
/// (the sums of the functions that depend on X \ {g}).
///
/// `cog` is the tree of X and X' (normally `cog_tree`), `faces` the subsets of
/// X on which the functions in B depend. If `complete`, all equations are
/// used; otherwise the search stops when rank(A-equations) + dim B = N, which
/// is the largest possible value because B is contained in A.
fn span_test(f : &mut Forest, x : &Shape, cog : Id, corners : &[(u32, i64)], faces : &[u32], y : &Shape, primes : &[i64], complete : bool, seed : u64) -> SpanResult {
    let n = x.len();
    let xt = x.tree(f, 0, &|v| 1 << v);
    let yt = y.tree(f, 0, &|_| YBIT);
    let vars = f.merge(xt, yt);
    let index : Map<Id, u32> = vars.iter().enumerate().map(|(i, &t)| (t, i as u32)).collect();
    assert_eq!(index.len(), vars.len());
    let count = vars.len();
    // The rows of B.
    let mut groups : Vec<Vec<u32>> = Vec::new(); // groups[face][var] = group
    let mut brows : Vec<Vec<(u32, i64)>> = Vec::new();
    for &face in faces {
        let mut ids : Map<Id, u32> = Map::default();
        let mut g = Vec::with_capacity(count);
        let base = brows.len();
        for (i, &t) in vars.iter().enumerate() {
            let s = f.restrict(t, &|l| l & (face | YBIT));
            let next = ids.len() as u32;
            let k = *ids.entry(s).or_insert(next);
            if k == next { brows.push(Vec::new()); }
            brows[base + k as usize].push((i as u32, 1));
            g.push(k);
        }
        groups.push(g);
    }
    let mut list : Vec<Id> = f.merge(cog, yt).to_vec();
    let mut rng = Rng::new(seed);
    rng.shuffle(&mut list);
    let mut result = SpanResult { vars : count, equations : list.len(), ..Default::default() };
    let equation = |f : &mut Forest, t : Id| -> Option<Vec<(u32, i64)>> {
        let mut row : Vec<(u32, i64)> = Vec::with_capacity(corners.len());
        for &(u, s) in corners {
            let c = f.restrict(t, &corner(n, u));
            row.push((*index.get(&c)?, s));
        }
        Some(row)
    };
    let easy = |row : &[(u32, i64)]| -> bool {
        groups.iter().all(|g| {
            let mut sums : Vec<(u32, i64)> = Vec::new();
            for &(c, s) in row {
                let k = g[c as usize];
                match sums.iter_mut().find(|e| e.0 == k) { Some(e) => e.1 += s, None => sums.push((k, s)) }
            }
            sums.iter().all(|e| e.1 == 0)
        })
    };
    let mut rows : Vec<Option<Vec<(u32, i64)>>> = vec![None; list.len()];
    for &p in primes {
        let mut b = Elim::new(p, count);
        for row in &brows { b.insert(row); }
        let dim_b = b.rank();
        let mut e = Elim::new(p, count);
        for (i, &t) in list.iter().enumerate() {
            if !complete && e.rank() + dim_b >= count { break; }
            if rows[i].is_none() {
                let row = equation(f, t).expect("every corner is in the orbit of X");
                if !easy(&row) { result.easy_failures += 1; }
                rows[i] = Some(row);
            }
            e.insert(rows[i].as_ref().unwrap());
        }
        result.dim_b.push(dim_b);
        result.dim_a.push(count - e.rank());
    }
    result
}

/// The faces X \ {g}.
fn faces(x : &Shape) -> Vec<u32> {
    let all = (1u32 << x.len()) - 1;
    x.generators().iter().map(|&g| all & !(1 << g)).collect()
}

const PRIMES : [i64; 4] = [2, 3, BIG, 0];

fn run_span(level : usize, miny : usize, maxy : usize, sample : usize, seed : u64, maxvars : usize, complete : bool) {
    let xs = types_at_level(level);
    println!("types X at level {level}: {}", xs.len());
    let total = Instant::now();
    for m in miny..=maxy {
        let start = Instant::now();
        let mut ys = closed_types(m);
        let all = ys.len();
        let mut rng = Rng::new(seed + 1000 * m as u64);
        if sample > 0 && sample < ys.len() {
            rng.shuffle(&mut ys);
            ys.truncate(sample);
        }
        let jobs : Vec<(usize, usize)> = (0..ys.len()).flat_map(|j| (0..xs.len()).map(move |i| (i, j))).collect();
        let results : Vec<(usize, usize, usize, SpanResult, String)> = jobs.par_iter().flat_map_iter(|&(i, j)| {
            let x = &xs[i];
            let y = &ys[j];
            let mut out = Vec::new();
            let mut f = Forest::new();
            let corners = subsets(&x.generators());
            let xt = x.tree(&mut f, 0, &|v| 1 << v);
            let yt = y.tree(&mut f, 0, &|_| YBIT);
            let count = f.merge(xt, yt).len();
            if count > maxvars {
                out.push((i, j, 0, SpanResult { vars : count, ..Default::default() }, "skipped".to_string()));
                return out;
            }
            let mut choices = side_choices(x);
            if sample > 0 {
                let mut r = Rng::new(seed ^ ((i * 7919 + j) as u64));
                let k = r.below(choices.len());
                choices = vec![choices[k].clone()];
            }
            for (k, side) in choices.iter().enumerate() {
                let cog = cog_tree(x, side, &mut f);
                let r = span_test(&mut f, x, cog, &corners, &faces(x), y, &PRIMES, complete, seed + 17);
                // PRIMES ends with 0: a difference there only means that the
                // unit pivots do not decide every field.
                let last = PRIMES.len() - 1;
                let bad = r.dim_a[..last] != r.dim_b[..last] || r.easy_failures > 0;
                let note = if bad { format!("X = {}, side {:?}, Y = {}: {:?}", x.show(), side, y.show(), r) } else { String::new() };
                out.push((i, j, k, r, note));
            }
            out
        }).collect();
        let done : Vec<_> = results.iter().filter(|r| r.4 != "skipped").collect();
        let bad : Vec<_> = done.iter().filter(|r| !r.4.is_empty()).collect();
        let skipped = results.len() - done.len();
        let every_field = done.iter().filter(|r| r.4.is_empty() && r.3.dim_a.last() == r.3.dim_b.last()).count();
        let non_trivial = done.iter().filter(|r| r.3.dim_a[0] < r.3.vars).count();
        let maxv = done.iter().map(|r| r.3.vars).max().unwrap_or(0);
        let maxe = done.iter().map(|r| r.3.equations).max().unwrap_or(0);
        println!("|Y| = {m}: {} of {} types of Y, {} instances (X, side, Y), {} skipped (more than {maxvars} variables); largest: {maxv} variables, {maxe} equations; all equations used: {complete}; easy inclusion failures {}, {non_trivial} instances with dim A < N; dim A = dim B over every field (unit pivots) in {every_field}; REFUTATIONS {}; {:.1} s",
            ys.len(), all, done.len(), skipped, done.iter().map(|r| r.3.easy_failures).sum::<usize>(), bad.len(), start.elapsed().as_secs_f64());
        for r in bad.iter().take(10) {
            println!("   {}", r.4);
        }
        if m == miny {
            let mut by : BTreeMap<usize, (usize, usize)> = BTreeMap::new();
            for r in &done { let e = by.entry(xs[r.0].len()).or_default(); e.0 += 1; e.1 = e.1.max(r.3.dim_a[0]); }
            println!("   by |X|: (instances, largest dim A over F_2) {by:?}");
        }
    }
    println!("total {:.1} s", total.elapsed().as_secs_f64());
}

// ---------------------------------------------------------------- C2: exact decision

/// The maximal closed subsets of the closed set D that do not contain X: for a
/// generator g of X, D without g and one side of g. (If Y is closed and X is
/// not contained in Y, then Y misses a generator of X; if Y misses a node g,
/// then Y misses one side of g.)
fn maximal_missing(d : &Shape, x : u32) -> Vec<u32> {
    let all = (1u32 << d.len()) - 1;
    let mut out = BTreeSet::new();
    for g in 0..d.len() {
        if x >> g & 1 == 0 { continue; }
        if d.kind[g] == LEAF {
            out.insert(all & !(1 << g));
            continue;
        }
        let sides = [d.l[g].map_or(0, |c| d.cone(c)), d.r[g].map_or(0, |c| d.cone(c))];
        for s in sides {
            let y = all & !(1 << g) & !s;
            debug_assert!(d.is_closed(y));
            out.insert(y);
        }
    }
    let list : Vec<u32> = out.into_iter().collect();
    list.iter().copied().filter(|&a| !list.iter().any(|&b| a != b && a & !b == 0)).collect()
}

/// Decides whether some P in F[G] kills all closed subsets of D that do not
/// contain X and maps X to the vector `target` (a combination of corners of
/// the tree `z`).
///
/// Rows: the joint types of D and the closed set z. The row of a copy g(D) has
/// a 1 at the type of g(X) over z and a 1 at the type of g(y) over z for every
/// maximal y. By [12d] Lemma 1.3 and Proposition 1.4 such a P exists if and
/// only if the vector (target, 0) is in the span of the rows ("only if" holds
/// for every structure; "if" uses the Ramsey property and [Ev] Cor. 1.5).
///
/// Returns (rows, columns, in the span?, certificate checked?).
fn extract_test(f : &mut Forest, d : &Shape, x : u32, z : Id, target : &[(Id, i64)], p : i64) -> (usize, usize, bool, bool) {
    let dt = d.tree(f, 0, &|v| 1 << v);
    let ys = maximal_missing(d, x);
    let copies = f.merge(dt, z);
    let mut index : Map<(u32, Id), u32> = Map::default();
    let mut rows : Vec<Vec<(u32, i64)>> = Vec::with_capacity(copies.len());
    for &t in copies.iter() {
        let mut row = Vec::with_capacity(ys.len() + 1);
        let xs = f.restrict(t, &|l| (if l & x != 0 { 1 } else { 0 }) | (l & YBIT));
        let next = index.len() as u32;
        row.push((*index.entry((0, xs)).or_insert(next), 1));
        for (j, &y) in ys.iter().enumerate() {
            let s = f.restrict(t, &|l| (if l & y != 0 { 1 } else { 0 }) | (l & YBIT));
            let next = index.len() as u32;
            row.push((*index.entry((1 + j as u32, s)).or_insert(next), 1));
        }
        rows.push(row);
    }
    let mut goal : Vec<(u32, i64)> = Vec::new();
    for &(t, s) in target {
        match index.get(&(0, t)) {
            Some(&c) => goal.push((c, s)),
            None => panic!("the type of a corner is the type of some copy of X"),
        }
    }
    let cols = index.len();
    let mut e = Elim::new(p, cols);
    let mut rng = Rng::new(5);
    let mut order : Vec<usize> = (0..rows.len()).collect();
    rng.shuffle(&mut order);
    let mut next_test = 64;
    for (i, &r) in order.iter().enumerate() {
        e.insert(&rows[r]);
        if i == next_test {
            next_test *= 2;
            if e.reduce(&goal).is_empty() { return (rows.len(), cols, true, true); }
        }
    }
    let rest = e.reduce(&goal);
    if rest.is_empty() {
        return (rows.len(), cols, true, true);
    }
    if p == 0 { return (rows.len(), cols, false, false); }
    let func = e.functional(rest[0].0);
    let value = |row : &[(u32, i64)]| row.iter().map(|&(c, s)| s as i128 * func[c as usize] as i128).sum::<i128>().rem_euclid(p as i128);
    let checked = rows.iter().all(|r| value(r) == 0) && value(&goal) != 0;
    (rows.len(), cols, false, checked)
}

/// The labels of z: the bit YBIT for the elements of X and X'; the corners as
/// types over z.
fn cog_target(f : &mut Forest, x : &Shape, cog : Id) -> (Id, Vec<(Id, i64)>) {
    let n = x.len();
    // Every vertex of the tree becomes an element of z (the closure).
    fn mark(f : &mut Forest, t : Id, g : &dyn Fn(u32) -> u32) -> Id {
        if t == 0 { return 0; }
        let k = f.keys[t as usize];
        let l = mark(f, k.l, g);
        let r = mark(f, k.r, g);
        f.mk(k.kind, g(k.lab), l, r)
    }
    let z = mark(f, cog, &|_| YBIT);
    let mut target = Vec::new();
    for (u, s) in subsets(&x.generators()) {
        let c = corner(n, u);
        target.push((mark(f, cog, &|l| (if c(l) != 0 { 1 } else { 0 }) | YBIT), s));
    }
    (z, target)
}

fn run_extract(minleaves : usize, maxleaves : usize, maxelements : usize) {
    for k in minleaves..=maxleaves {
        let start = Instant::now();
        let mut jobs : Vec<(Shape, u32)> = Vec::new();
        for d in full_trees(k) {
            for x in d.closed_subsets() {
                if x != 0 && x.count_ones() as usize <= maxelements { jobs.push((d.clone(), x)); }
            }
        }
        let results : Vec<(usize, usize, usize, usize, usize, Vec<String>)> = jobs.par_iter().map(|(d, x)| {
            let shape = d.subset(*x);
            let (mut n, mut zpos, mut mr, mut mc, mut bad) = (0, 0, 0, 0, Vec::new());
            for side in side_choices(&shape) {
                let mut f = Forest::new();
                let cog = cog_tree(&shape, &side, &mut f);
                let (z, target) = cog_target(&mut f, &shape, cog);
                n += 1;
                let r = extract_test(&mut f, d, *x, z, &target, 0);
                mr = mr.max(r.0);
                mc = mc.max(r.1);
                if r.2 { zpos += 1; continue; }
                for p in [2, 3, BIG] {
                    let r = extract_test(&mut f, d, *x, z, &target, p);
                    if !r.2 { bad.push(format!("D = {}, X = {:b}, side {:?}, p = {p}: not in the span, certificate checked: {}", d.show(), x, side, r.3)); }
                }
            }
            (n, zpos, mr, mc, 0, bad)
        }).collect();
        let bad : Vec<&String> = results.iter().flat_map(|r| &r.5).collect();
        println!("D with {k} leaves: {} pairs (D, X), {} instances (D, X, side); solved over Z (so over every field): {}; largest system {} rows, {} columns; REFUTATIONS {}; {:.1} s",
            jobs.len(), results.iter().map(|r| r.0).sum::<usize>(), results.iter().map(|r| r.1).sum::<usize>(),
            results.iter().map(|r| r.2).max().unwrap(), results.iter().map(|r| r.3).max().unwrap(), bad.len(), start.elapsed().as_secs_f64());
        for b in bad.iter().take(10) { println!("   {b}"); }
    }
}

// ---------------------------------------------------------------- C2: explicit products

/// A finite closed set in T that grows. Every vertex is an element of T.
#[derive(Clone)]
struct Ambient {
    kind : Vec<u8>,
    parent : Vec<Option<usize>>,
    child : Vec<[Option<usize>; 2]>,
    root : usize,
}

impl Ambient {
    fn from_shape(s : &Shape) -> Ambient {
        let mut a = Ambient { kind : s.kind.clone(), parent : vec![None; s.len()], child : vec![[None; 2]; s.len()], root : 0 };
        for v in 0..s.len() {
            for (i, c) in [s.l[v], s.r[v]].into_iter().enumerate() {
                if let Some(c) = c { a.child[v][i] = Some(c); a.parent[c] = Some(v); }
            }
        }
        a
    }
    fn fresh(&mut self, kind : u8) -> usize {
        self.kind.push(kind);
        self.parent.push(None);
        self.child.push([None; 2]);
        self.kind.len() - 1
    }
    /// A new node on the edge directly above v; v is on the given side.
    fn insert_above(&mut self, v : usize, side : usize) -> usize {
        let w = self.fresh(NODE);
        let p = self.parent[v];
        self.parent[w] = p;
        match p {
            Some(p) => { let i = if self.child[p][0] == Some(v) { 0 } else { 1 }; self.child[p][i] = Some(w); }
            None => self.root = w,
        }
        self.child[w][side] = Some(v);
        self.parent[v] = Some(w);
        w
    }
    /// A copy of the subtree at v below w on the given side; returns the pairs.
    fn copy_below(&mut self, v : usize, w : usize, side : usize, map : &mut Vec<usize>) {
        let c = self.fresh(self.kind[v]);
        self.child[w][side] = Some(c);
        self.parent[c] = Some(w);
        map[v] = c;
        for i in 0..2 {
            if let Some(x) = self.child[v][i] { self.copy_below(x, c, i, map); }
        }
    }
    fn tree(&self, f : &mut Forest, v : usize, lab : &dyn Fn(usize) -> u32) -> Id {
        let l = self.child[v][0].map_or(0, |c| self.tree(f, c, lab));
        let r = self.child[v][1].map_or(0, |c| self.tree(f, c, lab));
        f.mk(self.kind[v], lab(v), l, r)
    }
    /// The type of the set with labels.
    fn typ(&self, f : &mut Forest, lab : &dyn Fn(usize) -> u32) -> Id {
        let t = self.tree(f, self.root, lab);
        f.restrict(t, &|x| x)
    }
}

type Sum = HashMap<Vec<usize>, i64>;

fn apply(sum : &Sum, map : &[usize]) -> Sum {
    let mut out = Sum::new();
    for (set, &c) in sum {
        let mut image : Vec<usize> = set.iter().map(|&v| map[v]).collect();
        image.sort();
        *out.entry(image).or_default() += c;
    }
    out
}

/// sum - map(sum)
fn difference(sum : &Sum, map : &[usize]) -> Sum {
    let mut out = sum.clone();
    for (set, c) in apply(sum, map) { *out.entry(set).or_default() -= c; }
    out.retain(|_, c| *c != 0);
    out
}

fn random_full(rng : &mut Rng, n : usize) -> Shape {
    if n == 1 { return Shape::top(LEAF, &Shape::empty(), &Shape::empty()); }
    // Half of the trees are close to a chain.
    let a = if rng.below(2) == 0 { 1 + rng.below(n - 1) } else if rng.below(2) == 0 { 1 } else { n - 1 };
    let l = random_full(rng, a);
    let r = random_full(rng, n - a);
    Shape::top(NODE, &l, &r)
}

/// The outcome of one explicit product.
#[derive(Default, Clone, Debug)]
struct MoveCheck {
    not_isomorphism : usize,
    wrong_value : usize,
    wrong_type : usize,
    not_killed : usize,
    killed : usize,
    containing : usize,
    containing_zero : usize,
}

/// `variant`: 0 = the construction of the report; 1 = control, for a node with
/// two empty sides the second new node is above the first; 2 = control, the
/// new leaf is attached above the parent of the leaf.
fn move_check(d : &Shape, x : u32, side : &[u8], rng : &mut Rng, all_subsets : bool, variant : u8) -> MoveCheck {
    let mut check = MoveCheck::default();
    let shape = d.subset(x);
    let elements : Vec<usize> = (0..d.len()).filter(|v| x >> v & 1 == 1).collect(); // preorder in D and in X
    let mut a = Ambient::from_shape(d);
    let mut maps : Vec<Vec<usize>> = Vec::new();
    let mut new = vec![usize::MAX; shape.len()];
    let mut order = shape.generators();
    rng.shuffle(&mut order);
    let mut f = Forest::new();
    for &i in &order {
        let g = elements[i];
        // The moves: (vertex of the move, side of g that moves).
        let mut moves : Vec<Option<usize>> = Vec::new();
        if shape.kind[i] == LEAF {
            moves.push(None);
        } else if shape.l[i].is_none() && shape.r[i].is_none() {
            // side 0: g is on the left side of g', so the right side moves last.
            let last = if side[i] == 0 { 1 } else { 0 };
            moves.push(Some(1 - last));
            moves.push(Some(last));
        } else if shape.r[i].is_none() {
            moves.push(Some(1));
        } else {
            moves.push(Some(0));
        }
        let mut first_new = usize::MAX;
        for (step, m) in moves.iter().enumerate() {
            let before = a.kind.len();
            let old = a.clone();
            let mut map : Vec<usize> = (0..before).collect();
            match m {
                None => {
                    let at = if variant == 2 { a.parent[g].unwrap_or(g) } else { g };
                    let p = a.insert_above(at, side[i] as usize);
                    a.copy_below(g, p, 1 - side[i] as usize, &mut map);
                    new[i] = map[g];
                }
                Some(s) => {
                    let at = if variant == 1 && step == 1 { first_new } else { g };
                    let w = a.insert_above(at, 1 - s);
                    if let Some(c) = a.child[g][*s] { a.copy_below(c, w, *s, &mut map); }
                    map[g] = w;
                    new[i] = w;
                    first_new = w;
                }
            }
            // The map is an isomorphism of closed sets: the labelled types
            // agree. (The labels are the numbers of the vertices.)
            let t = old.tree(&mut f, old.root, &|v| 1 + v as u32);
            let mut inverse : HashMap<usize, u32> = HashMap::new();
            for (v, &w) in map.iter().enumerate() { inverse.insert(w, 1 + v as u32); }
            let s = a.typ(&mut f, &|v| inverse.get(&v).copied().unwrap_or(0));
            if s != t || inverse.len() != before { check.not_isomorphism += 1; }
            maps.push(map);
        }
    }
    let product = |y : &[usize]| -> Sum {
        let mut sum = Sum::new();
        sum.insert(y.to_vec(), 1);
        for map in &maps { sum = difference(&sum, map); }
        sum
    };
    // P(X) = c(X, X').
    let mut expected = Sum::new();
    for (u, s) in subsets(&shape.generators()) {
        let mut set : Vec<usize> = (0..shape.len()).map(|i| if u >> i & 1 == 1 { new[i] } else { elements[i] }).collect();
        set.sort();
        *expected.entry(set).or_default() += s;
    }
    if product(&elements) != expected { check.wrong_value += 1; }
    // (X, X') has the type of the cog tree.
    let cog = cog_tree(&shape, side, &mut f);
    let n = shape.len();
    let t = a.typ(&mut f, &|v| {
        elements.iter().position(|&e| e == v).map_or(0, |i| 1 << i) | new.iter().position(|&e| e == v).map_or(0, |i| 1 << (n + i))
    });
    if t != cog { check.wrong_type += 1; }
    // The killed sets.
    let list = if all_subsets { d.closed_subsets().into_iter().filter(|y| x & !y != 0).collect() } else { maximal_missing(d, x) };
    for y in list {
        let set : Vec<usize> = (0..d.len()).filter(|v| y >> v & 1 == 1).collect();
        if product(&set).is_empty() { check.killed += 1 } else { check.not_killed += 1 }
    }
    if all_subsets {
        for y in d.closed_subsets().into_iter().filter(|y| x & !y == 0) {
            let set : Vec<usize> = (0..d.len()).filter(|v| y >> v & 1 == 1).collect();
            check.containing += 1;
            if product(&set).is_empty() { check.containing_zero += 1; }
        }
    }
    check
}

fn add(a : MoveCheck, b : MoveCheck) -> MoveCheck {
    MoveCheck {
        not_isomorphism : a.not_isomorphism + b.not_isomorphism,
        wrong_value : a.wrong_value + b.wrong_value,
        wrong_type : a.wrong_type + b.wrong_type,
        not_killed : a.not_killed + b.not_killed,
        killed : a.killed + b.killed,
        containing : a.containing + b.containing,
        containing_zero : a.containing_zero + b.containing_zero,
    }
}

fn run_moves(systematic : usize, trials : usize, maxleaves : usize, maxelements : usize, seed : u64, variant : u8) {
    println!("variant {variant}");
    for k in 1..=systematic {
        let start = Instant::now();
        let trees = full_trees(k);
        let (count, bad, sum) = trees.par_iter().map(|d| {
            let mut rng = Rng::new(seed);
            let mut total = MoveCheck::default();
            let (mut count, mut bad) = (0, 0);
            for x in d.closed_subsets() {
                if x == 0 || x.count_ones() as usize > maxelements { continue; }
                for side in side_choices(&d.subset(x)) {
                    let c = move_check(d, x, &side, &mut rng, true, variant);
                    count += 1;
                    if c.not_isomorphism + c.wrong_value + c.wrong_type + c.not_killed > 0 { bad += 1; }
                    total = add(total, c);
                }
            }
            (count, bad, total)
        }).reduce(|| (0, 0, MoveCheck::default()), |a, b| (a.0 + b.0, a.1 + b.1, add(a.2, b.2)));
        println!("all D with {k} leaves, all closed X with at most {maxelements} elements, all sides: {count} products, {bad} with a failure; {sum:?}; {:.1} s", start.elapsed().as_secs_f64());
    }
    if trials > 0 {
        let start = Instant::now();
        let (count, bad, sum, sizes) = (0..64u64).into_par_iter().map(|c| {
            let mut rng = Rng::new(seed * 1000 + c);
            let mut total = MoveCheck::default();
            let (mut count, mut bad) = (0, 0);
            let mut sizes = [0usize; 32];
            while count < trials / 64 {
                let n = systematic + 1 + rng.below(maxleaves - systematic);
                let d = random_full(&mut rng, n);
                let mut x = 0u32;
                for _ in 0..1 + rng.below(maxelements) { x |= 1 << rng.below(d.len()); }
                let x = d.closure(x);
                if x.count_ones() as usize > maxelements { continue; }
                let choices = side_choices(&d.subset(x));
                let side = choices[rng.below(choices.len())].clone();
                let c = move_check(&d, x, &side, &mut rng, false, variant);
                count += 1;
                sizes[x.count_ones() as usize] += 1;
                if c.not_isomorphism + c.wrong_value + c.wrong_type + c.not_killed > 0 { bad += 1; }
                total = add(total, c);
            }
            (count, bad, total, sizes)
        }).reduce(|| (0, 0, MoveCheck::default(), [0; 32]), |a, b| {
            let mut s = a.3;
            for i in 0..32 { s[i] += b.3[i]; }
            (a.0 + b.0, a.1 + b.1, add(a.2, b.2), s)
        });
        println!("random D with {} to {maxleaves} leaves, seed {seed}: {count} products, {bad} with a failure; {sum:?}; by |X| {:?}; {:.1} s", systematic + 1, &sizes[..=maxelements], start.elapsed().as_secs_f64());
    }
}

// ---------------------------------------------------------------- C4: controls

fn run_controls() {
    let leaf = || Shape::top(LEAF, &Shape::empty(), &Shape::empty());
    println!("== control 1: the functions of B depend on proper sets of leaves only");
    for d in [2, 3] {
        for x in full_trees(d) {
            let leaves = x.leaves();
            let faces : Vec<u32> = (0..x.len()).filter(|&v| leaves >> v & 1 == 1).map(|v| leaves & !(1 << v)).collect();
            let corners = subsets(&x.generators());
            for y in full_trees(4) {
                let mut f = Forest::new();
                let cog = cog_tree(&x, &vec![0; x.len()], &mut f);
                let r = span_test(&mut f, &x, cog, &corners, &faces, &y, &[2, 3, BIG], true, 3);
                println!("  X = {}, Y = {}: {} variables, dim A = {:?}, dim B(leaves only) = {:?}, easy failures {}: {}", x.show(), y.show(), r.vars, r.dim_a, r.dim_b, r.easy_failures, if r.dim_a == r.dim_b { "NOT DETECTED" } else { "detected (dimensions differ)" });
            }
        }
    }
    println!("== control 1b: the cherry vector (x,y) - (x',y) - (x,y') + (x',y') with x', y a cherry");
    {
        // Y = the closure of the leaves x < x' < y < y' with tree ((x,(x',y)),y').
        let cherry = Shape::top(NODE, &leaf(), &leaf());
        let y = Shape::top(NODE, &Shape::top(NODE, &leaf(), &cherry), &leaf());
        let q = Shape::top(NODE, &leaf(), &leaf());
        // preorder of Y: 0 root, 1 node, 2 = x, 3 cherry node, 4 = x', 5 = y, 6 = y'.
        let pair = |a : usize, b : usize| y.closure(1 << a | 1 << b);
        let vector = [(pair(2, 5), 1i64), (pair(4, 5), -1), (pair(2, 6), -1), (pair(4, 6), 1)];
        let sums = |key : &dyn Fn(u32) -> u32| {
            let mut m : BTreeMap<u32, i64> = BTreeMap::new();
            for &(s, c) in &vector { *m.entry(key(s)).or_default() += c; }
            m.retain(|_, c| *c != 0);
            m
        };
        let low = |s : u32| { let l = s & y.leaves(); 1u32 << l.trailing_zeros() };
        let high = |s : u32| { let l = s & y.leaves(); 1u32 << (31 - l.leading_zeros()) };
        println!("  sums over \"same x\": {:?}; \"same y\": {:?}; full: {:?}", sums(&|s| low(s)), sums(&|s| high(s)), sums(&|_| 0));
        println!("  sums over \"same y and node\": {:?}; \"same node\": {:?}", sums(&|s| s & !low(s)), sums(&|s| s & !y.leaves()));
        for p in [2, 3, BIG] {
            // Is the vector in the span of the cogs? By [Ev] Theorem 2.8, a
            // vector with support in Y is in the span if and only if its
            // class is in the span of the equations over Y.
            let mut f = Forest::new();
            let cog = cog_tree(&q, &[0, 0, 0], &mut f);
            let qt = q.tree(&mut f, 0, &|v| 1 << v);
            let yt = y.tree(&mut f, 0, &|_| YBIT);
            let vars = f.merge(qt, yt);
            let index : Map<Id, u32> = vars.iter().enumerate().map(|(i, &t)| (t, i as u32)).collect();
            let mut e = Elim::new(p, vars.len());
            let mut rows = Vec::new();
            for &t in f.merge(cog, yt).iter() {
                let row : Vec<(u32, i64)> = subsets(&q.generators()).iter().map(|&(u, s)| (index[&f.restrict(t, &corner(3, u))], s)).collect();
                e.insert(&row);
                rows.push(row);
            }
            let goal : Vec<(u32, i64)> = vector.iter().map(|&(s, c)| {
                let els : Vec<usize> = (0..y.len()).filter(|v| s >> v & 1 == 1).collect();
                let t = y.tree(&mut f, 0, &|v| YBIT | els.iter().position(|&e| e == v).map_or(0, |i| 1 << i));
                (index[&t], c)
            }).collect();
            let rest = e.reduce(&goal);
            if rest.is_empty() {
                println!("  p = {p}: the cherry vector is in the span of the cogs: NOT DETECTED");
            } else {
                let func = e.functional(rest[0].0);
                let value = |row : &[(u32, i64)]| row.iter().map(|&(c, s)| s as i128 * func[c as usize] as i128).sum::<i128>().rem_euclid(p as i128);
                println!("  p = {p}: the cherry vector is not in the span of the cogs; an invariant function vanishes on all {} equations: {}, value at the cherry vector {}: detected", rows.len(), rows.iter().all(|r| value(r) == 0), value(&goal));
            }
        }
    }
    println!("== control 2: cogs with g' on a wrong edge");
    // Each entry: a name, X, and the tree of X and X' (bits v and n + v).
    let mut list : Vec<(String, Shape, Id, Forest)> = Vec::new();
    {
        // Q = {x, y, node}: x' is attached above the node, on the left.
        let q = Shape::top(NODE, &leaf(), &leaf());
        let mut f = Forest::new();
        let x = f.mk(LEAF, 1 << 1, 0, 0);
        let y = f.mk(LEAF, 1 << 2, 0, 0);
        let y1 = f.mk(LEAF, 1 << 5, 0, 0);
        let ys = f.mk(NODE, 0, y, y1);
        let node = f.mk(NODE, 1, x, ys);
        let x1 = f.mk(LEAF, 1 << 4, 0, 0);
        let t = f.mk(NODE, 1 << 3, x1, node);
        list.push(("pair of leaves, x' attached above meet(x,y), node of X_U = meet of its leaves".into(), q, t, f));
    }
    {
        // Two nodes h < g with h on the left side of g; the wrong order h < g' < h' < g.
        let c = Shape::top(NODE, &Shape::top(NODE, &Shape::empty(), &Shape::empty()), &Shape::empty());
        let mut f = Forest::new();
        let h = f.mk(NODE, 1 << 1, 0, 0);
        let g1 = f.mk(NODE, 1 << 2, h, 0);
        let h1 = f.mk(NODE, 1 << 3, g1, 0);
        let g = f.mk(NODE, 1, h1, 0);
        list.push(("chain of two nodes h < g, new nodes in the order h < g' < h' < g".into(), c, g, f));
    }
    for (name, x, cog, mut f) in list {
        println!("  {name}: tree {}", f.show(cog));
        let n = x.len();
        // The corners as sets of leaves or nodes: the label map must give the
        // orbit of X. For the pair the node of X_U is recomputed as the meet;
        // for the chain the roles of the two nodes are exchanged if needed.
        let gens = x.generators();
        let corner_type = |f : &mut Forest, t : Id, u : u32| -> Id {
            let gen_mask = gens.iter().fold(0u32, |m, &g| m | 1 << g);
            let c = corner(n, u);
            let s = f.restrict(t, &|l| {
                let b = c(l) & (gen_mask | YBIT);
                b
            });
            // The type of the generated set, without the names of the elements.
            f.restrict(s, &|l| (l & YBIT) | (if l & !YBIT != 0 { 1 } else { 0 }))
        };
        for y in full_trees(3).into_iter().chain(closed_types(2)) {
            let xt = x.tree(&mut f, 0, &|v| if gens.contains(&v) { 1 } else { 0 });
            let xt = f.restrict(xt, &|l| l);
            let yt = y.tree(&mut f, 0, &|_| YBIT);
            let vars = f.merge(xt, yt);
            let index : Map<Id, u32> = vars.iter().enumerate().map(|(i, &t)| (t, i as u32)).collect();
            let full : Vec<Id> = { let t = x.tree(&mut f, 0, &|v| 1 << v); f.merge(t, yt).to_vec() };
            let mut fail = 0;
            let mut total = 0;
            for &t in f.merge(cog, yt).iter() {
                total += 1;
                let row : Vec<(u32, i64)> = subsets(&gens).iter().map(|&(u, s)| (index[&corner_type(&mut f, t, u)], s)).collect();
                // Easy inclusion: the sums over the classes "same X \ {g}".
                let mut ok = true;
                for &face in &faces(&x) {
                    let mut sums : BTreeMap<Id, i64> = BTreeMap::new();
                    for &(c, s) in &row {
                        let v = full.iter().find(|&&w| f.restrict(w, &|l| { let b = l & gens.iter().fold(0u32, |m, &g| m | 1 << g); (l & YBIT) | (if b != 0 { 1 } else { 0 }) }) == vars[c as usize]).copied().unwrap();
                        let k = f.restrict(v, &|l| l & (face | YBIT));
                        *sums.entry(k).or_default() += s;
                    }
                    if sums.values().any(|&s| s != 0) { ok = false; }
                }
                if !ok { fail += 1; }
            }
            println!("    Y = {}: the easy inclusion fails on {fail} of {total} equations: {}", y.show(), if fail > 0 { "detected" } else { "NOT DETECTED" });
        }
        // The exact decision of (C2) with the wrong vector, D = the least tree.
        for d in full_trees(x.len().max(3)).into_iter().take(5) {
            for xs in d.closed_subsets() {
                if d.subset(xs) != x { continue; }
                fn mark(f : &mut Forest, t : Id, g : &dyn Fn(u32) -> u32) -> Id {
                    if t == 0 { return 0; }
                    let k = f.keys[t as usize];
                    let l = mark(f, k.l, g);
                    let r = mark(f, k.r, g);
                    f.mk(k.kind, g(k.lab), l, r)
                }
                let z = mark(&mut f, cog, &|_| YBIT);
                let mut target = Vec::new();
                for (u, s) in subsets(&gens) {
                    // The set X_U in the tree z: the generators, then the closure.
                    let gen_mask = gens.iter().fold(0u32, |m, &g| m | 1 << g);
                    let c = corner(n, u);
                    let shape = shape_of(&f, cog);
                    let mut labels = Vec::new();
                    f.labels(cog, &mut labels);
                    let set = labels.iter().enumerate().filter(|(_, l)| c(**l) & gen_mask != 0).fold(0u32, |m, (i, _)| m | 1 << i);
                    let set = shape.closure(set);
                    let t = shape.tree(&mut f, 0, &|v| YBIT | (set >> v & 1));
                    target.push((t, s));
                }
                for p in [2, 3, BIG] {
                    let r = extract_test(&mut f, &d, xs, z, &target, p);
                    println!("    D = {}, X = {:b}, p = {p}: {} rows, {} columns: {}", d.show(), xs, r.0, r.1, if r.2 { "extractable: NOT DETECTED".to_string() } else { format!("no P exists; certificate checked: {}", r.3) });
                }
                break;
            }
        }
    }
    println!("== control 3: explicit products with wrong moves");
    run_moves(4, 0, 0, 5, 1, 1);
    run_moves(4, 0, 0, 5, 1, 2);
}

// ---------------------------------------------------------------- the conclusion W = W^eq

/// One instance: W is generated by the vectors `gens` on the d-sets of leaves
/// of D (all d-sets as closed subsets of D), S is a set of leaves. Returns the
/// dimensions of W, W^eq and W-hat on the vectors with support in S.
///
/// W: by [Ev] Theorem 2.8 a vector v with support in S is in W if and only if
/// its class over S is in the span of the classes of the copies of the
/// generators. So dim(W in S) = rank(all) - rank(columns outside S).
/// W^eq: the coefficient at a closed set e is indexed by the pairs (type of the
/// d-set a, place of e in the closure of a); by claim (C1) these are all
/// relevant imaginaries at level d. W-hat uses the closures of sets of leaves
/// only.
fn level_instance(f : &mut Forest, d : usize, big : &Shape, gens : &[Vec<(u32, i64)>], s : &Shape, p : i64) -> (usize, usize, usize, usize) {
    let bt = big.tree(f, 0, &|v| 1 << v);
    let st = s.tree(f, 0, &|_| YBIT);
    // The d-sets of S as types over S.
    let leaves : Vec<usize> = (0..s.len()).filter(|&v| s.kind[v] == LEAF).collect();
    let mut inside : Vec<u32> = Vec::new();
    for m in 0u32..1 << leaves.len() {
        if m.count_ones() as usize == d {
            inside.push(s.closure(leaves.iter().enumerate().filter(|(i, _)| m >> i & 1 == 1).fold(0, |a, (_, &v)| a | 1 << v)));
        }
    }
    let mut index : Map<Id, u32> = Map::default();
    for (i, &a) in inside.iter().enumerate() {
        let t = s.tree(f, 0, &|v| YBIT | (a >> v & 1));
        assert!(index.insert(t, i as u32).is_none());
    }
    let mut rows = Vec::new();
    for &t in f.merge(bt, st).to_vec().iter() {
        for g in gens {
            let mut row = Vec::new();
            for &(a, c) in g {
                let k = f.restrict(t, &|l| (if l & a & !YBIT != 0 { 1 } else { 0 }) | (l & YBIT));
                let next = index.len() as u32;
                row.push((*index.entry(k).or_insert(next), c));
            }
            rows.push(row);
        }
    }
    let n = inside.len() as u32;
    let mut all = Elim::new(p, index.len());
    let mut outside = Elim::new(p, index.len());
    for row in &rows {
        all.insert(row);
        let part : Vec<(u32, i64)> = row.iter().filter(|e| e.0 >= n).copied().collect();
        outside.insert(&part);
    }
    let w = all.rank() - outside.rank();
    // The coefficients: for a closed set e in a tree, the vector indexed by
    // (type of a with e marked).
    let coefficient = |f : &mut Forest, tree : &Shape, vector : &[(u32, usize, i64)], e : u32, names : &mut Map<Id, u32>| -> BTreeMap<(u32, usize), i64> {
        let mut out : BTreeMap<(u32, usize), i64> = BTreeMap::new();
        for &(a, unknown, c) in vector {
            if e & !a != 0 { continue; }
            let t = tree.tree(f, 0, &|v| (a >> v & 1) | ((e >> v & 1) << 1));
            let t = f.restrict(t, &|x| x);
            let next = names.len() as u32;
            let j = *names.entry(t).or_insert(next);
            *out.entry((j, unknown)).or_default() += c;
        }
        out
    };
    let mut dims = Vec::new();
    for real in [false, true] {
        let mut names : Map<Id, u32> = Map::default();
        let mut spaces : BTreeMap<Shape, Vec<BTreeMap<u32, i64>>> = BTreeMap::new();
        let is_real = |shape : &Shape, set : u32| shape.closure(set & shape.leaves()) == set;
        for g in gens {
            for e in big.closed_subsets() {
                if real && !is_real(big, e) { continue; }
                let v : Vec<(u32, usize, i64)> = g.iter().map(|&(a, c)| (a, 0, c)).collect();
                let c = coefficient(f, big, &v, e, &mut names);
                if !c.is_empty() { spaces.entry(big.subset(e)).or_default().push(c.into_iter().map(|((j, _), x)| (j, x)).collect()); }
            }
        }
        // The conditions on v = sum of x_i a_i over the d-sets a_i of S.
        let v : Vec<(u32, usize, i64)> = inside.iter().enumerate().map(|(i, &a)| (a, i, 1)).collect();
        let mut conditions = Elim::new(p, inside.len().max(1));
        for e in s.closed_subsets() {
            if real && !is_real(s, e) { continue; }
            let c = coefficient(f, s, &v, e, &mut names);
            if c.is_empty() { continue; }
            let m = names.len();
            let mut space = Elim::new(p, m);
            for r in spaces.get(&s.subset(e)).map_or(&vec![], |x| x) {
                space.insert(&r.iter().map(|(&j, &x)| (j, x)).collect::<Vec<_>>());
            }
            // The functionals that vanish on the space, one for each free column.
            let used : BTreeSet<u32> = c.keys().map(|k| k.0).chain(space.rows.iter().flat_map(|r| r.1.iter().map(|x| x.0))).collect();
            for &j in &used {
                if space.pivot_of[j as usize] != u32::MAX { continue; }
                let func = space.functional(j);
                let mut row : BTreeMap<u32, i64> = BTreeMap::new();
                for (&(k, i), &x) in &c {
                    let y = row.entry(i as u32).or_default();
                    *y = ((*y as i128 + x as i128 * func[k as usize] as i128).rem_euclid(p as i128)) as i64;
                }
                conditions.insert(&row.into_iter().filter(|e| e.1 != 0).collect::<Vec<_>>());
            }
        }
        dims.push(inside.len() - conditions.rank());
    }
    (inside.len(), w, dims[0], dims[1])
}

fn run_level(d : usize, maxbig : usize, sleaves : usize, trials : usize, seed : u64) {
    let start = Instant::now();
    let results : Vec<(usize, usize, usize, usize, i64, String)> = (0..trials).into_par_iter().map(|c| {
        let mut rng = Rng::new(seed * 100_000 + c as u64);
        let p = [2, 3][rng.below(2)];
        let n = d + 1 + rng.below(maxbig - d);
        let big = random_full(&mut rng, n);
        let all = full_trees(sleaves);
        let s = all[rng.below(all.len())].clone();
        let leaves : Vec<usize> = (0..big.len()).filter(|&v| big.kind[v] == LEAF).collect();
        let sets : Vec<u32> = (0u32..1 << leaves.len()).filter(|m| m.count_ones() as usize == d)
            .map(|m| big.closure(leaves.iter().enumerate().filter(|(i, _)| m >> i & 1 == 1).fold(0, |a, (_, &v)| a | 1 << v))).collect();
        let gens : Vec<Vec<(u32, i64)>> = (0..1 + rng.below(2)).map(|_| {
            // Half of the generators are products of differences (cogs of
            // random sets), so that W is not too large.
            let mut v : BTreeMap<u32, i64> = BTreeMap::new();
            if rng.below(2) == 0 {
                for _ in 0..1 + rng.below(5) { v.insert(sets[rng.below(sets.len())], 1 + rng.below(p as usize - 1) as i64); }
            } else {
                let a = sets[rng.below(sets.len())];
                let b = sets[rng.below(sets.len())];
                let (x, y) : (Vec<usize>, Vec<usize>) = (leaves.iter().copied().filter(|&v| a >> v & 1 == 1).collect(), leaves.iter().copied().filter(|&v| b >> v & 1 == 1).collect());
                let skip = rng.below(1 << d);
                for u in 0..1usize << d {
                    if u & skip != 0 { continue; }
                    let set = big.closure((0..d).fold(0, |m, i| m | 1 << if u >> i & 1 == 1 { y[i] } else { x[i] }));
                    if (set & big.leaves()).count_ones() as usize == d { *v.entry(set).or_default() += if u.count_ones() % 2 == 0 { 1 } else { p - 1 }; }
                }
            }
            v.into_iter().map(|(a, c)| (a, c % p)).filter(|x| x.1 != 0).collect()
        }).collect();
        let mut f = Forest::new();
        let r = level_instance(&mut f, d, &big, &gens, &s, p);
        let note = if r.1 != r.2 { format!("p = {p}, D = {}, S = {}, generators {:?}: dimensions {:?}", big.show(), s.show(), gens, r) } else { String::new() };
        (r.0, r.1, r.2, r.3, p, note)
    }).collect();
    let bad : Vec<_> = results.iter().filter(|r| r.1 != r.2).collect();
    println!("level {d}: {trials} random instances (generators in a tree with at most {maxbig} leaves, S with {sleaves} leaves, F_2 or F_3, seed {seed}); W proper and not 0 on S: {}; W^eq < W-hat: {}; W not in W^eq: {}; W != W^eq: {}; {:.1} s",
        results.iter().filter(|r| r.1 > 0 && r.1 < r.0).count(), results.iter().filter(|r| r.2 < r.3).count(), results.iter().filter(|r| r.1 > r.2).count(), bad.len(), start.elapsed().as_secs_f64());
    for r in bad.iter().take(5) { println!("   {}", r.5); }
}

/// Controls for the exact decision of (C2): vectors that are not balanced, and
/// a killed set that contains X.
fn extract_controls() {
    println!("== control 4: the exact decision with partial cogs (one generator does not move)");
    for k in 2..=4 {
        let mut jobs = Vec::new();
        for d in full_trees(k) {
            for x in d.closed_subsets() {
                if x != 0 && x.count_ones() <= 5 && d.subset(x).generators().len() >= 2 { jobs.push((d.clone(), x)); }
            }
        }
        let out : Vec<(usize, usize, usize)> = jobs.par_iter().map(|(d, x)| {
            let shape = d.subset(*x);
            let gens = shape.generators();
            let (mut n, mut no, mut checked) = (0, 0, 0);
            for &omit in &gens {
                let mut f = Forest::new();
                let cog = cog_tree(&shape, &vec![0; shape.len()], &mut f);
                let (z, target) = cog_target(&mut f, &shape, cog);
                let partial : Vec<(Id, i64)> = subsets(&gens).iter().zip(&target).filter(|((u, _), _)| u >> omit & 1 == 0).map(|(_, t)| *t).collect();
                for p in [2, 3] {
                    let r = extract_test(&mut f, d, *x, z, &partial, p);
                    n += 1;
                    if !r.2 { no += 1; }
                    if r.3 && !r.2 { checked += 1; }
                }
            }
            (n, no, checked)
        }).collect();
        println!("  D with {k} leaves: {} instances, no P exists in {}, certificate checked in {}", out.iter().map(|x| x.0).sum::<usize>(), out.iter().map(|x| x.1).sum::<usize>(), out.iter().map(|x| x.2).sum::<usize>());
    }
}

fn main() {
    rayon::ThreadPoolBuilder::new().num_threads(6).stack_size(64 << 20).build_global().unwrap();
    let args : Vec<String> = std::env::args().skip(1).collect();
    let num = |i : usize, default : usize| args.get(i).map_or(default, |s| s.parse().expect("a number"));
    match args.first().map(|s| s.as_str()) {
        Some("relations") => run_relations(num(1, 3)),
        Some("moves") => run_moves(num(1, 5), num(2, 0), num(3, 12), num(4, 5), num(5, 1) as u64, 0),
        Some("extract") => run_extract(num(1, 1), num(2, 3), num(3, 5)),
        Some("span") => run_span(num(1, 3), num(2, 0), num(3, 3), num(4, 0), num(5, 1) as u64, num(6, 1_000_000), num(7, 0) == 1),
        Some("controls") => { run_controls(); extract_controls(); }
        Some("level") => run_level(num(1, 3), num(2, 5), num(3, 4), num(4, 100), num(5, 1) as u64),
        Some("types") => for s in types_at_level(num(1, 3)) { println!("{} : {}", s.len(), s.show()); },
        _ => println!("commands: relations D | moves SYSTEMATIC TRIALS MAXLEAVES MAXELEMENTS SEED | extract MIN MAX MAXELEMENTS | span LEVEL MINY MAXY SAMPLE SEED MAXVARS COMPLETE(0/1) | controls | level D MAXLEAVES SLEAVES TRIALS SEED | types LEVEL"),
    }
}
