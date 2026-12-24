//! Adversarial tests for C-relations with three or more branches at a node
//! (`proof/19b-branching-computations.md`). The methods are those of
//! `crel18c_tests.rs`; the trees are new.
//!
//! ```text
//! MODE is k3, k4, ... (every node has exactly k branches with an index) or inf.
//! crel19b_tests MODE counts D                     closed subsets, by the axioms and by the formula
//! crel19b_tests MODE relations D [MAXTYPES SEED]  claim (C1)
//! crel19b_tests MODE moves MINLEAVES MAXLEAVES MAXELEMENTS SIDES SEED
//! crel19b_tests MODE rmoves TRIALS MINLEAVES MAXLEAVES MAXELEMENTS SEED
//! crel19b_tests MODE extract MINLEAVES MAXLEAVES MAXELEMENTS SIDES MAXROWS SEED [FOCUS]
//! crel19b_tests MODE window MINLEAVES MAXLEAVES MAXROWS
//! crel19b_tests MODE span LEVEL MINY MAXY SIDES SAMPLE SEED MAXVARS COMPLETE [FULL]
//! crel19b_tests MODE controls
//! ```
//!
//! The variable THREADS sets the number of threads (default 4).
//!
//! An element of the tree is a leaf, a node or (mode inf only) a branch. The
//! closure of a finite set is a finite plane tree. In mode k a node has k
//! slots. In mode inf a node has an ordered list of branches, and a branch is
//! empty or contains a tree. Trees are stored with hash-consing. A label is a
//! set of bits: it says to which of the given sets the element belongs. The
//! label 0 marks an element of the closure that is in none of the sets.

use rayon::prelude::*;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::Arc;
use std::time::Instant;

// ---------------------------------------------------------------- hashing, random numbers

#[derive(Default, Clone, Copy)]
struct Fx(u64);
impl Hasher for Fx {
    fn finish(&self) -> u64 { self.0 ^ (self.0 >> 29) }
    fn write(&mut self, bytes : &[u8]) { for &b in bytes { self.write_u64(b as u64); } }
    fn write_u8(&mut self, x : u8) { self.write_u64(x as u64) }
    fn write_u32(&mut self, x : u32) { self.write_u64(x as u64) }
    fn write_usize(&mut self, x : usize) { self.write_u64(x as u64) }
    fn write_u64(&mut self, x : u64) { self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x9E37_79B9_7F4A_7C15); }
}
type Map<K, V> = HashMap<K, V, BuildHasherDefault<Fx>>;

struct Rng(u64);
impl Rng {
    fn new(seed : u64) -> Rng {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x1234_5678_9ABC_DEF1);
        if r.0 == 0 { r.0 = 1; }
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
    fn below(&mut self, n : usize) -> usize { ((self.next() >> 20) % (n as u64)) as usize }
    fn shuffle<T>(&mut self, v : &mut [T]) {
        for i in (1..v.len()).rev() { let j = self.below(i + 1); v.swap(i, j); }
    }
}

// ---------------------------------------------------------------- labelled trees

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode { K(usize), Inf }

type Id = u32;
const LEAF : u8 = 0;
const NODE : u8 = 1;
const BRANCH : u8 = 2;

/// Mode k: `ch` has k entries (0, content). Mode inf: `ch` lists the branches
/// (label, content) from left to right. The content 0 is the empty tree.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Key { kind : u8, lab : u64, ch : Box<[(u64, Id)]> }

struct Forest {
    mode : Mode,
    keys : Vec<Arc<Key>>,
    map : Map<Arc<Key>, Id>,
    memo : Map<(Id, Id), Arc<Vec<Id>>>,
}

impl Forest {
    fn new(mode : Mode) -> Forest {
        Forest { mode, keys : vec![Arc::new(Key { kind : 9, lab : 0, ch : Box::new([]) })], map : Map::default(), memo : Map::default() }
    }
    fn mk(&mut self, kind : u8, lab : u64, ch : &[(u64, Id)]) -> Id {
        let key = Arc::new(Key { kind, lab, ch : ch.into() });
        if let Some(&id) = self.map.get(&key) { return id; }
        let id = self.keys.len() as Id;
        self.keys.push(key.clone());
        self.map.insert(key, id);
        id
    }
    fn leaf(&mut self, lab : u64) -> Id { self.mk(LEAF, lab, &[]) }
    fn node(&mut self, lab : u64, ch : &[(u64, Id)]) -> Id { self.mk(NODE, lab, ch) }
    /// Mode k: a node with the given (slot, content) pairs.
    fn knode(&mut self, lab : u64, parts : &[(usize, Id)]) -> Id {
        let Mode::K(k) = self.mode else { panic!() };
        let mut ch = vec![(0u64, 0 as Id); k];
        for &(i, c) in parts { ch[i].1 = c; }
        self.mk(NODE, lab, &ch)
    }
    /// All joint types of the closed sets s and t (0 is the empty set).
    ///
    /// Let a and b be the largest elements of s and t. Exactly one case holds:
    /// a = b; a is below b; b is below a; a and b are incomparable. In mode
    /// inf, an element below b is in a branch of the list of b or in a new
    /// branch in one of the gaps of the list; if a = b, the two lists of
    /// branches interleave, and two branches can be equal.
    fn merge(&mut self, s : Id, t : Id) -> Arc<Vec<Id>> {
        if s == 0 { return Arc::new(vec![t]); }
        if t == 0 { return Arc::new(vec![s]); }
        if let Some(v) = self.memo.get(&(s, t)) { return v.clone(); }
        let a = self.keys[s as usize].clone();
        let b = self.keys[t as usize].clone();
        let mut out : Vec<Id> = Vec::new();
        if a.kind == b.kind {
            let lists : Vec<Vec<(u64, Id)>> = match self.mode {
                _ if a.kind == LEAF => vec![vec![]],
                Mode::K(k) => {
                    let mut lists : Vec<Vec<(u64, Id)>> = vec![vec![]];
                    for i in 0..k {
                        let m = self.merge(a.ch[i].1, b.ch[i].1);
                        lists = lists.iter().flat_map(|l| m.iter().map(move |&x| { let mut l = l.clone(); l.push((0, x)); l })).collect();
                    }
                    lists
                }
                Mode::Inf => self.interleave(&a.ch, &b.ch),
            };
            for l in lists { let x = self.mk(a.kind, a.lab | b.lab, &l); out.push(x); }
        }
        for (low, high) in [(s, &b), (t, &a)] {
            if high.kind != NODE { continue; }
            for i in 0..high.ch.len() {
                let m = self.merge(low, high.ch[i].1);
                for &x in m.iter() {
                    let mut ch = high.ch.to_vec();
                    ch[i].1 = x;
                    out.push(self.mk(NODE, high.lab, &ch));
                }
            }
            if self.mode == Mode::Inf {
                for i in 0..=high.ch.len() {
                    let mut ch = high.ch.to_vec();
                    ch.insert(i, (0, low));
                    out.push(self.mk(NODE, high.lab, &ch));
                }
            }
        }
        match self.mode {
            Mode::K(k) => for i in 0..k { for j in 0..k { if i != j { let x = self.knode(0, &[(i, s), (j, t)]); out.push(x); } } },
            Mode::Inf => {
                let x = self.node(0, &[(0, s), (0, t)]);
                out.push(x);
                let x = self.node(0, &[(0, t), (0, s)]);
                out.push(x);
            }
        }
        let out = Arc::new(out);
        self.memo.insert((s, t), out.clone());
        out
    }
    fn interleave(&mut self, a : &[(u64, Id)], b : &[(u64, Id)]) -> Vec<Vec<(u64, Id)>> {
        if a.is_empty() { return vec![b.to_vec()]; }
        if b.is_empty() { return vec![a.to_vec()]; }
        let mut out = Vec::new();
        let mut push = |head : (u64, Id), tails : &Vec<Vec<(u64, Id)>>| for t in tails { let mut l = vec![head]; l.extend(t); out.push(l); };
        let tails = self.interleave(&a[1..], b);
        push(a[0], &tails);
        let tails = self.interleave(a, &b[1..]);
        push(b[0], &tails);
        let tails = self.interleave(&a[1..], &b[1..]);
        for &c in self.merge(a[0].1, b[0].1).iter() { push((a[0].0 | b[0].0, c), &tails); }
        out
    }
    /// The closure of the set of the elements with f(label) != 0, with the
    /// new labels f(label).
    fn restrict(&mut self, t : Id, f : &dyn Fn(u64) -> u64) -> Id {
        if t == 0 { return 0; }
        let k = self.keys[t as usize].clone();
        let lab = f(k.lab);
        if k.kind == LEAF { return if lab != 0 { self.leaf(lab) } else { 0 }; }
        let mut ch : Vec<(u64, Id)> = Vec::with_capacity(k.ch.len());
        let mut content = 0;
        let mut occupied = 0;
        let mut marked = false;
        for &(bl, c) in k.ch.iter() {
            let bl = if self.mode == Mode::Inf { f(bl) } else { 0 };
            let c = self.restrict(c, f);
            if c != 0 { occupied += 1; content = c; }
            if bl != 0 { marked = true; }
            if self.mode != Mode::Inf || bl != 0 || c != 0 { ch.push((bl, c)); }
        }
        if lab != 0 || marked || occupied >= 2 { self.mk(NODE, lab, &ch) } else { content }
    }
    fn labels(&self, t : Id, out : &mut Vec<u64>) {
        if t == 0 { return; }
        let k = &self.keys[t as usize];
        out.push(k.lab);
        for &(b, c) in k.ch.iter() {
            if self.mode == Mode::Inf { out.push(b); }
            self.labels(c, out);
        }
    }
    fn show(&self, t : Id) -> String {
        if t == 0 { return "-".into(); }
        let k = &self.keys[t as usize];
        let mark = |x : u64| if x == 0 { String::new() } else { format!("{x:x}") };
        if k.kind == LEAF { return format!("l{}", mark(k.lab)); }
        let parts : Vec<String> = k.ch.iter().map(|&(b, c)| if self.mode == Mode::Inf { format!("{}:{}", mark(b), self.show(c)) } else { self.show(c) }).collect();
        format!("n{}({})", mark(k.lab), parts.join(","))
    }
}

// ---------------------------------------------------------------- shapes

/// The isomorphism type of a closed set. Mode k: a node lists its occupied
/// slots, each with a tree. Mode inf: a node lists its branches; the slot is 0.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
enum Tree { Leaf, Node(Vec<(u8, Option<Tree>)>) }

impl Tree {
    fn show(&self, mode : Mode) -> String {
        match self {
            Tree::Leaf => "l".into(),
            Tree::Node(ch) => {
                let p : Vec<String> = ch.iter().map(|(i, c)| {
                    let c = c.as_ref().map_or("-".into(), |c| c.show(mode));
                    if mode == Mode::Inf { c } else { format!("{}:{c}", i + 1) }
                }).collect();
                format!("n({})", p.join(","))
            }
        }
    }
    fn permute(&self, perm : &[u8]) -> Tree {
        match self {
            Tree::Leaf => Tree::Leaf,
            Tree::Node(ch) => {
                let mut ch : Vec<(u8, Option<Tree>)> = ch.iter().map(|(i, c)| (perm[*i as usize], c.as_ref().map(|c| c.permute(perm)))).collect();
                ch.sort_by_key(|x| x.0);
                Tree::Node(ch)
            }
        }
    }
}

fn permutations(k : usize) -> Vec<Vec<u8>> {
    if k == 0 { return vec![vec![]]; }
    permutations(k - 1).into_iter().flat_map(|p| (0..k).map(move |i| { let mut q = p.clone(); q.insert(i, (k - 1) as u8); q })).collect()
}

/// A permutation of the k indices normalises G. So a test for one tree also
/// decides the test for the permuted tree.
fn is_least(mode : Mode, t : &Tree) -> bool {
    match mode { Mode::Inf => true, Mode::K(k) => permutations(k).iter().all(|p| *t <= t.permute(p)) }
}

/// A closed set with its elements in preorder.
#[derive(Clone, Debug)]
struct Shape {
    mode : Mode,
    tree : Option<Tree>,
    kind : Vec<u8>,
    parent : Vec<usize>,
    slot : Vec<u8>,
    kids : Vec<Vec<usize>>,
    cone : Vec<u64>, // the elements below or equal to the element
}

const NONE : usize = usize::MAX;

impl Shape {
    fn new(mode : Mode, tree : Option<Tree>) -> Shape {
        fn add(s : &mut Shape, t : &Tree, parent : usize, slot : u8) -> usize {
            let v = s.kind.len();
            s.kind.push(if *t == Tree::Leaf { LEAF } else { NODE });
            s.parent.push(parent);
            s.slot.push(slot);
            s.kids.push(vec![]);
            s.cone.push(1 << v);
            if let Tree::Node(ch) = t {
                for (i, c) in ch {
                    if s.mode == Mode::Inf {
                        let b = s.kind.len();
                        s.kind.push(BRANCH);
                        s.parent.push(v);
                        s.slot.push(0);
                        s.kids.push(vec![]);
                        s.cone.push(1 << b);
                        s.kids[v].push(b);
                        if let Some(c) = c { let w = add(s, c, b, 0); s.kids[b].push(w); s.cone[b] |= s.cone[w]; }
                        s.cone[v] |= s.cone[b];
                    } else {
                        let w = add(s, c.as_ref().unwrap(), v, *i);
                        s.kids[v].push(w);
                        s.cone[v] |= s.cone[w];
                    }
                }
            }
            v
        }
        let mut s = Shape { mode, tree : tree.clone(), kind : vec![], parent : vec![], slot : vec![], kids : vec![], cone : vec![] };
        if let Some(t) = tree { add(&mut s, &t, NONE, 0); }
        assert!(s.kind.len() < 60);
        s
    }
    fn len(&self) -> usize { self.kind.len() }
    fn all(&self) -> u64 { (1u64 << self.len()) - 1 }
    fn show(&self) -> String { self.tree.as_ref().map_or("empty".into(), |t| t.show(self.mode)) }
    fn put(&self, f : &mut Forest, lab : &dyn Fn(usize) -> u64) -> Id {
        fn go(s : &Shape, f : &mut Forest, v : usize, lab : &dyn Fn(usize) -> u64) -> Id {
            if s.kind[v] == LEAF { return f.leaf(lab(v)); }
            if s.mode == Mode::Inf {
                let ch : Vec<(u64, Id)> = s.kids[v].iter().map(|&b| (lab(b), s.kids[b].first().map_or(0, |&c| go(s, f, c, lab)))).collect();
                f.node(lab(v), &ch)
            } else {
                let ch : Vec<(usize, Id)> = s.kids[v].iter().map(|&c| (s.slot[c] as usize, go(s, f, c, lab))).collect();
                f.knode(lab(v), &ch)
            }
        }
        if self.len() == 0 { 0 } else { go(self, f, 0, lab) }
    }
    /// The closed subsets, by recursion.
    fn closed_subsets(&self) -> Vec<u64> {
        fn go(s : &Shape, v : usize) -> Vec<u64> {
            if s.kind[v] == LEAF { return vec![0, 1 << v]; }
            let mut out = vec![0];
            let mut with = vec![1u64 << v];
            for &c in &s.kids[v] {
                let inner = if s.kind[c] == BRANCH { s.kids[c].first().map_or(vec![0], |&w| go(s, w)) } else { go(s, c) };
                out.extend(inner.iter().filter(|&&x| x != 0));
                let options : Vec<u64> = if s.kind[c] == BRANCH { std::iter::once(0).chain(inner.iter().map(|x| x | 1 << c)).collect() } else { inner };
                with = with.iter().flat_map(|a| options.iter().map(move |b| a | b)).collect();
            }
            out.extend(with);
            out
        }
        if self.len() == 0 { vec![0] } else { let mut v = go(self, 0); v.sort(); v }
    }
    /// The axioms of the task, word for word. `below(y, n)`: y is below n.
    fn closed_by_axioms(&self, set : u64) -> bool {
        let has = |v : usize| set >> v & 1 == 1;
        let below = |y : usize, n : usize| y != n && self.cone[n] >> y & 1 == 1;
        let branch_at = |n : usize, y : usize| self.kids[n].iter().copied().find(|&b| self.cone[b] >> y & 1 == 1).unwrap();
        let meet = |a : usize, b : usize| (0..self.len()).filter(|&n| self.kind[n] == NODE && below(a, n) && below(b, n)).min_by_key(|&n| self.cone[n].count_ones());
        for a in (0..self.len()).filter(|&a| has(a)) {
            if self.kind[a] == BRANCH && !has(self.parent[a]) { return false; }
            for b in (0..self.len()).filter(|&b| has(b) && b != a) {
                if self.mode == Mode::Inf && self.kind[b] == NODE && below(a, b) && !has(branch_at(b, a)) { return false; }
                if !below(a, b) && !below(b, a) {
                    let n = meet(a, b).unwrap();
                    if !has(n) { return false; }
                    if self.mode == Mode::Inf && !(has(branch_at(n, a)) && has(branch_at(n, b))) { return false; }
                }
            }
        }
        true
    }
    fn subset(&self, set : u64) -> Shape {
        let mut f = Forest::new(self.mode);
        let t = self.put(&mut f, &|v| set >> v & 1);
        let t = f.restrict(t, &|x| x);
        Shape::new(self.mode, tree_of(&f, t))
    }
    /// The minimal pieces whose removal leaves a closed set, by structure:
    /// a leaf; a node without a kid; a branch without a content; a node with
    /// exactly one occupied branch (in mode inf: together with this branch, if
    /// the branch has a content and the node has no other branch).
    fn pieces(&self) -> Vec<u64> {
        let mut out = Vec::new();
        for v in 0..self.len() {
            match self.kind[v] {
                LEAF => out.push(1 << v),
                NODE if self.kids[v].is_empty() => out.push(1 << v),
                NODE if self.kids[v].len() == 1 => {
                    let c = self.kids[v][0];
                    if self.mode != Mode::Inf { out.push(1 << v) } else if !self.kids[c].is_empty() { out.push(1 << v | 1 << c) }
                }
                BRANCH if self.kids[v].is_empty() => out.push(1 << v),
                _ => (),
            }
        }
        out.sort();
        out
    }
    fn leaf_set(&self) -> u64 { (0..self.len()).filter(|&v| self.kind[v] == LEAF).fold(0, |m, v| m | 1 << v) }
}

fn tree_of(f : &Forest, t : Id) -> Option<Tree> {
    if t == 0 { return None; }
    let k = &f.keys[t as usize];
    if k.kind == LEAF { return Some(Tree::Leaf); }
    let mut ch = Vec::new();
    for (i, &(_, c)) in k.ch.iter().enumerate() {
        if f.mode == Mode::Inf { ch.push((0, tree_of(f, c))); } else if c != 0 { ch.push((i as u8, tree_of(f, c))); }
    }
    Some(Tree::Node(ch))
}

/// All closed sets with 1, ..., n elements up to isomorphism, by size.
fn closed_types(mode : Mode, n : usize) -> Vec<Vec<Option<Tree>>> {
    let mut table : Vec<Vec<Option<Tree>>> = vec![vec![None]];
    for m in 1..=n {
        let mut list : Vec<Option<Tree>> = Vec::new();
        if m == 1 { list.push(Some(Tree::Leaf)); }
        // Partial lists of kids with the number of the elements that they use.
        let mut lists : Vec<(usize, Vec<(u8, Option<Tree>)>)> = vec![(0, vec![])];
        match mode {
            Mode::K(k) => for i in 0..k {
                let mut next = Vec::new();
                for (used, l) in &lists {
                    for a in 0..m - used {
                        for t in &table[a] {
                            let mut l = l.clone();
                            if t.is_some() { l.push((i as u8, t.clone())); }
                            next.push((used + a, l));
                        }
                    }
                }
                lists = next;
            },
            Mode::Inf => {
                let mut done = Vec::new();
                while !lists.is_empty() {
                    let mut next = Vec::new();
                    for (used, l) in &lists {
                        for a in 0..(m - 1 - used) {
                            for t in &table[a] {
                                let mut l = l.clone();
                                l.push((0, t.clone()));
                                next.push((used + a + 1, l));
                            }
                        }
                    }
                    done.extend(lists);
                    lists = next;
                }
                lists = done;
            }
        }
        list.extend(lists.into_iter().filter(|(used, _)| *used == m - 1).map(|(_, l)| Some(Tree::Node(l))));
        table.push(list);
    }
    table
}

/// The closures of the d-sets of leaves, up to isomorphism.
fn full_trees(mode : Mode, d : usize) -> Vec<Tree> {
    let mut table : Vec<Vec<Tree>> = vec![vec![], vec![Tree::Leaf]];
    for m in 2..=d {
        let mut out = Vec::new();
        let mut lists : Vec<(usize, u8, Vec<(u8, Option<Tree>)>)> = vec![(0, 0, vec![])];
        while let Some((used, slot, l)) = lists.pop() {
            if used == m { if l.len() >= 2 { out.push(Tree::Node(l)); } continue; }
            let slots : Vec<u8> = match mode { Mode::K(k) => (slot..k as u8).collect(), Mode::Inf => vec![0] };
            for i in slots {
                for a in 1..=(m - used).min(m - 1) {
                    for t in &table[a] {
                        let mut l = l.clone();
                        l.push((i, Some(t.clone())));
                        lists.push((used + a, i + 1, l));
                    }
                }
            }
        }
        out.sort();
        table.push(out);
    }
    table.swap_remove(d)
}

/// The types of the closed subsets of the closures of d leaves.
fn types_at_level(mode : Mode, d : usize) -> Vec<Shape> {
    let mut set : BTreeSet<Option<Tree>> = BTreeSet::new();
    for t in full_trees(mode, d) {
        let s = Shape::new(mode, Some(t));
        for x in s.closed_subsets() { set.insert(s.subset(x).tree); }
    }
    let mut list : Vec<Shape> = set.into_iter().map(|t| Shape::new(mode, t)).collect();
    list.sort_by_key(|s| s.len());
    list
}

// ---------------------------------------------------------------- elimination (from crel18c_tests.rs)

/// Exact elimination over F_p (p > 0), or over the integers with pivots 1 and
/// -1 only (p = 0). In the second case a row that reduces to a non-zero row
/// without an entry 1 or -1 is refused; so `rank` is a lower bound for the
/// rank over every field, because the pivots give a minor 1 or -1.
struct Elim { p : i64, pivot_of : Vec<u32>, rows : Vec<(u32, Vec<(u32, i64)>)>, acc : Vec<i64> }

const BIG : i64 = 2_147_483_647;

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
    fn new(p : i64, n : usize) -> Elim { Elim { p, pivot_of : vec![u32::MAX; n], rows : Vec::new(), acc : vec![0; n] } }
    fn rank(&self) -> usize { self.rows.len() }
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
        while let Some(Reverse(i)) = heap.pop() {
            let (c, _) = self.rows[i as usize];
            let x = self.acc[c as usize];
            if x == 0 { continue; }
            for &(k, y) in &self.rows[i as usize].1 {
                let old = self.acc[k as usize];
                let new = if p > 0 { (old + (p - x) * y).rem_euclid(p) } else { old.checked_sub(x.checked_mul(y).expect("overflow")).expect("overflow") };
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
    fn insert(&mut self, row : &[(u32, i64)]) -> bool {
        let mut red = self.reduce(row);
        if red.is_empty() { return false; }
        let k = if self.p > 0 { Some(red.len() - 1) } else { red.iter().rposition(|&(_, x)| x == 1 || x == -1) };
        let Some(k) = k else { return false };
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

// ---------------------------------------------------------------- C1: counts

fn run_counts(mode : Mode, dmax : usize) {
    fn formula(mode : Mode, t : &Tree) -> usize {
        match t {
            Tree::Leaf => 2,
            Tree::Node(ch) => {
                let c : Vec<usize> = ch.iter().map(|(_, c)| formula(mode, c.as_ref().unwrap())).collect();
                1 + c.iter().map(|x| x - 1).sum::<usize>() + c.iter().map(|x| if mode == Mode::Inf { x + 1 } else { *x }).product::<usize>()
            }
        }
    }
    for d in 1..=dmax {
        let trees = full_trees(mode, d);
        println!("d = {d}: {} orbits of d-sets", trees.len());
        let mut table : BTreeMap<usize, usize> = BTreeMap::new();
        for t in &trees {
            let s = Shape::new(mode, Some(t.clone()));
            let brute = (0..1u64 << s.len()).filter(|&x| s.closed_by_axioms(x)).count();
            let list = s.closed_subsets();
            assert!(list.iter().all(|&x| s.closed_by_axioms(x)));
            assert_eq!(list.iter().collect::<HashSet<_>>().len(), list.len());
            if brute != formula(mode, t) || brute != list.len() { println!("  DIFFERENCE at {}: axioms {brute}, recursion {}, formula {}", s.show(), list.len(), formula(mode, t)); }
            *table.entry(brute).or_default() += 1;
            if trees.len() <= 20 { println!("  {} : {} elements, {brute} closed subsets", s.show(), s.len()); }
            // The pieces are the complements of the maximal proper closed subsets.
            for &x in &list {
                let sub = s.subset(x);
                let l = sub.closed_subsets();
                let all = sub.all();
                let mut max : Vec<u64> = l.iter().copied().filter(|&a| a != all && !l.iter().any(|&b| b != all && b != a && a & !b == 0)).map(|a| all & !a).collect();
                max.sort();
                assert_eq!(max, sub.pieces(), "pieces of {}", sub.show());
            }
        }
        println!("  closed subsets by the axioms -> number of orbits: {table:?}; recursion and formula agree");
    }
    for d in 1..=dmax { let t = types_at_level(mode, d); let mut m : BTreeMap<usize, usize> = BTreeMap::new(); for s in &t { *m.entry(s.len()).or_default() += 1; } println!("types of closed subsets at level {d}: {} (by size {m:?})", t.len()); }
}

// ---------------------------------------------------------------- C1: relations

struct Relations { n : usize, forest : Forest, third : Id, orbitals : Vec<Id>, index : Map<Id, usize>, agree : Vec<u64>, converse : Vec<usize>, identity : usize }

impl Relations {
    fn new(p : &Shape) -> Relations {
        let n = p.len();
        let mut f = Forest::new(p.mode);
        let a = p.put(&mut f, &|v| 1 << v);
        let b = p.put(&mut f, &|v| 1 << (n + v));
        let c = p.put(&mut f, &|v| 1 << (2 * n + v));
        let orbitals : Vec<Id> = f.merge(a, b).to_vec();
        let index : Map<Id, usize> = orbitals.iter().enumerate().map(|(i, &t)| (t, i)).collect();
        assert_eq!(index.len(), orbitals.len(), "merge lists every joint type once");
        let low = p.all();
        let agree = orbitals.iter().map(|&t| {
            let mut labels = Vec::new();
            f.labels(t, &mut labels);
            labels.iter().fold(0, |m, &x| m | (x & (x >> n) & low))
        }).collect::<Vec<u64>>();
        let converse = orbitals.iter().map(|&t| index[&f.restrict(t, &|x| ((x & low) << n) | (x >> n & low))]).collect::<Vec<usize>>();
        let identity = (0..orbitals.len()).find(|&i| agree[i] == low).unwrap();
        assert_eq!(agree.iter().filter(|&&x| x == low).count(), 1);
        Relations { n, forest : f, third : c, orbitals, index, agree, converse, identity }
    }
    /// All (k, m) with (a, b) in i, (b, c) in k and (a, c) in m for some a, b, c.
    fn compositions(&mut self, i : usize) -> Vec<(u32, u32)> {
        let n = self.n;
        let low = (1u64 << n) - 1;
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

/// The orbitals (a, c) such that steps in the generators and their converses
/// lead from a to c (as in crel18c_tests.rs).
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
                if !seen[x] { seen[x] = true; queue.push(x); }
            }
        }
    }
    (0..seen.len()).filter(|&i| seen[i]).collect()
}

fn run_relations(mode : Mode, d : usize, maxtypes : usize, seed : u64) {
    let trees = full_trees(mode, d);
    let all = trees.len();
    let mut least : Vec<Tree> = trees.into_iter().filter(|t| is_least(mode, t)).collect();
    println!("d = {d}: {all} orbits of d-sets, {} up to a permutation of the indices", least.len());
    if maxtypes < least.len() { Rng::new(seed).shuffle(&mut least); least.truncate(maxtypes); least.sort(); }
    let (mut bad, mut total) = (0, Instant::now());
    let begin = total;
    for t in least {
        let start = Instant::now();
        let p = Shape::new(mode, Some(t));
        let rel = Relations::new(&p);
        let count = rel.orbitals.len();
        let chunks : Vec<Vec<usize>> = (0..48).map(|c| (0..count).filter(|i| i % 48 == c).collect()).collect();
        let table : HashMap<usize, Vec<(u32, u32)>> = chunks.par_iter().flat_map_iter(|chunk| {
            let mut own = Relations::new(&p);
            let mut out = Vec::new();
            for &i in chunk {
                if own.forest.keys.len() > 1_500_000 { own = Relations::new(&p); }
                out.push((i, own.compositions(i)));
            }
            out
        }).collect();
        let closed = p.closed_subsets();
        let same : HashMap<u64, BTreeSet<usize>> = closed.iter().map(|&s| (s, (0..count).filter(|&i| rel.agree[i] & s == s).collect())).collect();
        assert!(rel.agree.iter().all(|a| closed.contains(a)), "every agreement set is closed");
        assert_eq!(same.values().collect::<HashSet<_>>().len(), closed.len(), "the relations same X' are distinct");
        let principal : Vec<BTreeSet<usize>> = (0..count).into_par_iter().map(|i| component(&rel, &table, &[i])).collect();
        let mut failures = 0;
        for i in 0..count {
            if principal[i] != same[&rel.agree[i]] {
                failures += 1;
                if failures <= 5 { println!("  REFUTED: orbital {} with agreement {:b} generates {} orbitals, same X' has {}", rel.forest.show(rel.orbitals[i]), rel.agree[i], principal[i].len(), same[&rel.agree[i]].len()); }
            }
        }
        let distinct : BTreeSet<BTreeSet<usize>> = principal.iter().cloned().collect();
        let mut list : Vec<(BTreeSet<usize>, Vec<usize>)> = distinct.iter().map(|r| (r.clone(), vec![(0..count).find(|&i| principal[i] == *r).unwrap()])).collect();
        let mut known : HashSet<BTreeSet<usize>> = distinct.iter().cloned().collect();
        let mut first = 0;
        while first < list.len() {
            for second in 0..first {
                // A join of comparable relations is the larger one.
                if list[first].0.is_subset(&list[second].0) || list[second].0.is_subset(&list[first].0) { continue; }
                let mut g = list[first].1.clone();
                g.extend(&list[second].1);
                let join = component(&rel, &table, &g);
                if known.insert(join.clone()) { list.push((join, g)); }
            }
            first += 1;
        }
        let all_same = list.iter().all(|x| same.values().any(|s| *s == x.0));
        // Control: closed sets without the branches (mode inf), and leaves only.
        let weak : HashSet<u64> = closed.iter().map(|&s| s & !(0..p.len()).filter(|&v| p.kind[v] == BRANCH).fold(0u64, |m, v| m | 1 << v)).collect();
        println!("  {} : {} elements, {count} orbitals, {} triples; principal relations {}, all relations {}, closed subsets {}; every relation is same X': {}; failures {failures}; controls: sets of leaves and nodes {}, sets of leaves {}; {:.1} s",
            p.show(), p.len(), table.values().map(|v| v.len()).sum::<usize>(), distinct.len(), list.len(), closed.len(), all_same, weak.len(), 1u64 << p.leaf_set().count_ones(), start.elapsed().as_secs_f64());
        if failures > 0 || !all_same || list.len() != closed.len() { bad += 1; }
        total = Instant::now();
    }
    println!("types with a failure: {bad}; total {:.1} s", (total - begin).as_secs_f64());
}

// ---------------------------------------------------------------- cogs

/// The options for the new element of each piece. Mode k: a leaf has the
/// options (i, j) with i != j (the old leaf is in slot i of the new node, the
/// new leaf in slot j); a node without a kid has the options i (it is in slot
/// i of the new node); a node with one occupied slot has one option. Mode inf:
/// a leaf and an empty branch have two options (old element on the left or on
/// the right); a node has one option.
fn options(x : &Shape) -> Vec<Vec<(u8, u8)>> {
    x.pieces().iter().map(|&p| {
        let v = p.trailing_zeros() as usize;
        match (x.mode, x.kind[v]) {
            (Mode::K(k), LEAF) => (0..k as u8).flat_map(|i| (0..k as u8).filter(move |&j| i != j).map(move |j| (i, j))).collect(),
            (Mode::K(k), _) if x.kids[v].is_empty() => (0..k as u8).map(|i| (i, 0)).collect(),
            (Mode::K(_), _) => vec![(x.slot[x.kids[v][0]], 0)],
            (Mode::Inf, NODE) => vec![(0, 0)],
            (Mode::Inf, _) => vec![(0, 0), (1, 0)],
        }
    }).collect()
}

type Side = Vec<(u8, u8)>;

/// All choices (limit = 0), or `limit` random choices without repetition.
fn side_choices(x : &Shape, limit : usize, rng : &mut Rng) -> Vec<Side> {
    let o = options(x);
    let total : usize = o.iter().map(|v| v.len()).product();
    let decode = |mut m : usize| -> Side { o.iter().map(|v| { let e = v[m % v.len()]; m /= v.len(); e }).collect() };
    if limit == 0 || total <= limit { return (0..total).map(decode).collect(); }
    let mut set = BTreeSet::new();
    while set.len() < limit { set.insert(rng.below(total)); }
    set.into_iter().map(decode).collect()
}

/// The tree of the closure of X and X': the element v of X has the bit v, the
/// new element v' has the bit n + v.
fn cog_tree(x : &Shape, side : &Side, f : &mut Forest) -> Id {
    let pieces = x.pieces();
    let n = x.len();
    fn go(x : &Shape, side : &Side, pieces : &[u64], n : usize, f : &mut Forest, v : usize) -> Id {
        let choice = |e : u64| pieces.iter().position(|&p| p == e).map(|i| side[i]);
        if x.kind[v] == LEAF {
            let (i, j) = choice(1 << v).unwrap();
            let old = f.leaf(1 << v);
            let new = f.leaf(1 << (n + v));
            return match x.mode {
                Mode::K(_) => f.knode(0, &[(i as usize, old), (j as usize, new)]),
                Mode::Inf => if i == 0 { f.node(0, &[(0, old), (0, new)]) } else { f.node(0, &[(0, new), (0, old)]) },
            };
        }
        if let Mode::K(_) = x.mode {
            let ch : Vec<(usize, Id)> = x.kids[v].iter().map(|&c| (x.slot[c] as usize, go(x, side, pieces, n, f, c))).collect();
            let old = f.knode(1 << v, &ch);
            return match choice(1 << v) { Some((i, _)) => f.knode(1 << (n + v), &[(i as usize, old)]), None => old };
        }
        let mut ch : Vec<(u64, Id)> = Vec::new();
        for &b in &x.kids[v] {
            if let Some(&c) = x.kids[b].first() { let t = go(x, side, pieces, n, f, c); ch.push((1 << b, t)); continue; }
            let (i, _) = choice(1 << b).unwrap();
            if i == 0 { ch.extend([(1 << b, 0), (1 << (n + b), 0)]) } else { ch.extend([(1 << (n + b), 0), (1 << b, 0)]) }
        }
        let old = f.node(1 << v, &ch);
        if x.kids[v].is_empty() { return f.node(1 << (n + v), &[(0, old)]); }
        let b = x.kids[v][0];
        if x.kids[v].len() == 1 && !x.kids[b].is_empty() { return f.node(1 << (n + v), &[(1 << (n + b), old)]); }
        old
    }
    if n == 0 { 0 } else { go(x, side, &pieces, n, f, 0) }
}

/// The label map of X_U; u is the union of the pieces in U.
const YBIT : u64 = 1 << 62;
fn corner(n : usize, u : u64) -> impl Fn(u64) -> u64 {
    let low = (1u64 << n) - 1;
    move |x| (x & low & !u) | ((x >> n) & u) | (x & YBIT)
}

fn corners(pieces : &[u64]) -> Vec<(u64, i64)> {
    (0..1u32 << pieces.len()).map(|m| {
        let u = pieces.iter().enumerate().filter(|(i, _)| m >> i & 1 == 1).fold(0, |a, (_, &p)| a | p);
        (u, if m.count_ones() % 2 == 0 { 1 } else { -1 })
    }).collect()
}

// ---------------------------------------------------------------- C3: spanning

#[derive(Clone, Default, Debug)]
struct SpanResult { vars : usize, equations : usize, dim_b : Vec<usize>, dim_a : Vec<usize>, easy_failures : usize }

/// The dimension of A (the G_Y-invariant functions on the orbit of X that
/// vanish on the alternating sums) and of B (the sums of the functions that
/// depend on X restricted to one of the `faces`), for each prime (0 = the
/// integers with unit pivots). `cogs`: the closures of X and X' (one tree for
/// each choice of the sides). If `complete`, all equations are used; otherwise
/// the search stops when rank(equations) + dim B = N.
fn span_test(f : &mut Forest, x : &Shape, cogs : &[Id], corners : &[(u64, i64)], faces : &[u64], y : &Shape, primes : &[i64], complete : bool, seed : u64) -> SpanResult {
    let n = x.len();
    let xt = x.put(f, &|v| 1 << v);
    let yt = y.put(f, &|_| YBIT);
    let vars = f.merge(xt, yt);
    let index : Map<Id, u32> = vars.iter().enumerate().map(|(i, &t)| (t, i as u32)).collect();
    assert_eq!(index.len(), vars.len());
    let count = vars.len();
    let mut groups : Vec<Vec<u32>> = Vec::new();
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
    let mut list : Vec<Id> = Vec::new();
    for &cog in cogs { list.extend(f.merge(cog, yt).iter()); }
    Rng::new(seed).shuffle(&mut list);
    let mut result = SpanResult { vars : count, equations : list.len(), ..Default::default() };
    let easy = |row : &[(u32, i64)]| groups.iter().all(|g| {
        let mut sums : Vec<(u32, i64)> = Vec::new();
        for &(c, s) in row {
            let k = g[c as usize];
            match sums.iter_mut().find(|e| e.0 == k) { Some(e) => e.1 += s, None => sums.push((k, s)) }
        }
        sums.iter().all(|e| e.1 == 0)
    });
    let mut rows : Vec<Option<Vec<(u32, i64)>>> = vec![None; list.len()];
    for &p in primes {
        let mut b = Elim::new(p, count);
        for row in &brows { b.insert(row); }
        let dim_b = b.rank();
        let mut e = Elim::new(p, count);
        for (i, &t) in list.iter().enumerate() {
            if !complete && e.rank() + dim_b >= count { break; }
            if rows[i].is_none() {
                let row : Vec<(u32, i64)> = corners.iter().map(|&(u, s)| {
                    let c = f.restrict(t, &corner(n, u));
                    (*index.get(&c).expect("every corner is in the orbit of X"), s)
                }).collect();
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

fn faces(x : &Shape) -> Vec<u64> { x.pieces().iter().map(|&p| x.all() & !p).collect() }

const PRIMES : [i64; 4] = [2, 3, BIG, 0];

fn run_span(mode : Mode, level : usize, miny : usize, maxy : usize, sides : usize, sample : usize, seed : u64, maxvars : usize, complete : bool, full : bool) {
    let xs = types_at_level(mode, level);
    let mut r = Rng::new(1);
    println!("{} types X at level {level}, {} pairs (X, sides); primes 2, 3, {BIG}, and unit pivots", xs.len(), xs.iter().map(|x| side_choices(x, 0, &mut r).len()).sum::<usize>());
    let total = Instant::now();
    // Y: all closed sets with m elements, or (full) the closures of m leaves.
    let tables : Vec<Vec<Option<Tree>>> = if full { (0..=maxy).map(|m| if m == 0 { vec![] } else { full_trees(mode, m).into_iter().map(Some).collect() }).collect() } else { closed_types(mode, maxy) };
    for (m, table) in tables.into_iter().enumerate().skip(miny) {
        let start = Instant::now();
        let all = table.len();
        let mut ys : Vec<Option<Tree>> = table.into_iter().filter(|t| t.as_ref().is_none_or(|t| is_least(mode, t))).collect();
        let least = ys.len();
        if sample > 0 && sample < ys.len() { Rng::new(seed + 1000 * m as u64).shuffle(&mut ys); ys.truncate(sample); }
        let ys : Vec<Shape> = ys.into_iter().map(|t| Shape::new(mode, t)).collect();
        let jobs : Vec<(usize, usize)> = (0..ys.len()).flat_map(|j| (0..xs.len()).map(move |i| (i, j))).collect();
        let results : Vec<(usize, SpanResult, bool, String)> = jobs.par_iter().flat_map_iter(|&(i, j)| {
            let (x, y) = (&xs[i], &ys[j]);
            let mut f = Forest::new(mode);
            let xt = x.put(&mut f, &|v| 1 << v);
            let yt = y.put(&mut f, &|_| YBIT);
            let count = f.merge(xt, yt).len();
            if count > maxvars { return vec![(i, SpanResult { vars : count, ..Default::default() }, true, String::new())]; }
            let mut rng = Rng::new(seed ^ ((i * 7919 + j) as u64 + 77));
            let c = corners(&x.pieces());
            side_choices(x, sides, &mut rng).iter().map(|side| {
                let cog = cog_tree(x, side, &mut f);
                let r = span_test(&mut f, x, &[cog], &c, &faces(x), y, &PRIMES, complete, seed + 17);
                let bad = r.dim_a[..3] != r.dim_b[..3] || r.easy_failures > 0;
                let note = if bad { format!("X = {}, side {:?}, Y = {}: {:?}", x.show(), side, y.show(), r) } else { String::new() };
                (i, r, false, note)
            }).collect()
        }).collect();
        let done : Vec<_> = results.iter().filter(|r| !r.2).collect();
        let bad : Vec<_> = done.iter().filter(|r| !r.3.is_empty()).collect();
        println!("{}: {} of {least} types of Y ({all} without the permutations of the indices), {} instances (X, side, Y), {} pairs (X, Y) skipped (more than {maxvars} variables); largest: {} variables, {} equations; all equations used: {complete}; easy inclusion failures {}; dim A < N in {}; equality over every field (unit pivots) in {}; REFUTATIONS {}; {:.1} s",
            if full { format!("Y = closure of {m} leaves") } else { format!("|Y| = {m}") }, ys.len(), done.len(), results.len() - done.len(), done.iter().map(|r| r.1.vars).max().unwrap_or(0), done.iter().map(|r| r.1.equations).max().unwrap_or(0),
            done.iter().map(|r| r.1.easy_failures).sum::<usize>(), done.iter().filter(|r| r.1.dim_a[0] < r.1.vars).count(),
            done.iter().filter(|r| r.3.is_empty() && r.1.dim_a[3] == r.1.dim_b[3]).count(), bad.len(), start.elapsed().as_secs_f64());
        for r in bad.iter().take(10) { println!("   {}", r.3); }
        let skipped : BTreeSet<usize> = results.iter().filter(|r| r.2).map(|r| r.0).collect();
        if !skipped.is_empty() { println!("   types X with a skipped pair: {}", skipped.iter().map(|&i| xs[i].show()).collect::<Vec<_>>().join(" ")); }
    }
    println!("total {:.1} s", total.elapsed().as_secs_f64());
}

// ---------------------------------------------------------------- C2: exact decision

/// The maximal closed subsets of D that do not contain X. Such a set misses an
/// element g of X. If g is a leaf or a branch, it misses the cone of g or (for
/// a branch) the node of g. If g is a node, it has elements in at most one
/// branch of g.
fn maximal_missing(d : &Shape, x : u64) -> Vec<u64> {
    let all = d.all();
    let mut out = BTreeSet::new();
    for g in (0..d.len()).filter(|&g| x >> g & 1 == 1) {
        out.insert(all & !d.cone[g]);
        if d.kind[g] == NODE {
            for &c in &d.kids[g] {
                let keep = if d.kind[c] == BRANCH { d.cone[c] & !(1 << c) } else { d.cone[c] };
                out.insert(all & !d.cone[g] | keep);
            }
        }
    }
    let list : Vec<u64> = out.into_iter().collect();
    list.iter().copied().filter(|&a| !list.iter().any(|&b| a != b && a & !b == 0)).collect()
}

struct Decision { rows : usize, cols : usize, yes : bool, checked : bool }

/// Decides whether the goal is in the span of the rows, with a checked
/// certificate if it is not (p > 0).
fn in_span(rows : &[Vec<(u32, i64)>], cols : usize, goal : &[(u32, i64)], p : i64) -> Decision {
    let mut e = Elim::new(p, cols);
    let mut order : Vec<usize> = (0..rows.len()).collect();
    Rng::new(5).shuffle(&mut order);
    let mut next = 64;
    for (i, &r) in order.iter().enumerate() {
        e.insert(&rows[r]);
        if i == next { next *= 2; if e.reduce(goal).is_empty() { return Decision { rows : rows.len(), cols, yes : true, checked : true }; } }
    }
    let rest = e.reduce(goal);
    if rest.is_empty() { return Decision { rows : rows.len(), cols, yes : true, checked : true }; }
    if p == 0 { return Decision { rows : rows.len(), cols, yes : false, checked : false }; }
    let func = e.functional(rest[0].0);
    let value = |row : &[(u32, i64)]| row.iter().map(|&(c, s)| s as i128 * func[c as usize] as i128).sum::<i128>().rem_euclid(p as i128);
    let checked = rows.iter().all(|r| value(r) == 0) && value(goal) != 0;
    Decision { rows : rows.len(), cols, yes : false, checked }
}

/// The linear system of [12d] Lemma 1.3 and Proposition 1.4. Rows: the joint
/// types of D and z = the closure of X and X'. Columns: the types over z of
/// the copies of X and of the copies of each killed set y.
fn dual_system(f : &mut Forest, d : &Shape, x : u64, killed : &[u64], z : Id, target : &[(Id, i64)], maxrows : usize) -> Option<(Vec<Vec<(u32, i64)>>, usize, Vec<(u32, i64)>)> {
    let dt = d.put(f, &|v| 1 << v);
    let copies = f.merge(dt, z);
    if copies.len() > maxrows { return None; }
    let mut index : Map<(u32, Id), u32> = Map::default();
    let mut rows = Vec::with_capacity(copies.len());
    for &t in copies.iter() {
        let mut row = Vec::with_capacity(killed.len() + 1);
        for (j, &y) in std::iter::once(&x).chain(killed).enumerate() {
            let s = f.restrict(t, &|l| (if l & y != 0 { 1 } else { 0 }) | (l & YBIT));
            let next = index.len() as u32;
            row.push((*index.entry((j as u32, s)).or_insert(next), 1));
        }
        rows.push(row);
    }
    let goal = target.iter().map(|&(t, s)| (*index.get(&(0, t)).expect("the type of a corner is the type of a copy of X"), s)).collect();
    Some((rows, index.len(), goal))
}

/// z = the closure of X and X' with the label YBIT, and the corners as types over z.
fn cog_target(f : &mut Forest, x : &Shape, cog : Id) -> (Id, Vec<(Id, i64)>) {
    fn mark(f : &mut Forest, t : Id, g : &dyn Fn(u64) -> u64) -> Id {
        if t == 0 { return 0; }
        let k = f.keys[t as usize].clone();
        let inf = f.mode == Mode::Inf;
        let ch : Vec<(u64, Id)> = k.ch.iter().map(|&(b, c)| (if inf { g(b) } else { 0 }, mark(f, c, g))).collect();
        f.mk(k.kind, g(k.lab), &ch)
    }
    let z = mark(f, cog, &|_| YBIT);
    let n = x.len();
    let target = corners(&x.pieces()).into_iter().map(|(u, s)| {
        let c = corner(n, u);
        (mark(f, cog, &|l| (if c(l) != 0 { 1 } else { 0 }) | YBIT), s)
    }).collect();
    (z, target)
}

/// `focus`: only the new cases, X = {n} with at least three occupied branches
/// of n in D, and (mode inf) X = {n, b} with a leaf of D in b.
fn run_extract(mode : Mode, minleaves : usize, maxleaves : usize, maxelements : usize, sides : usize, maxrows : usize, seed : u64, focus : bool) {
    for k in minleaves..=maxleaves {
        let start = Instant::now();
        let mut jobs : Vec<(Shape, u64)> = Vec::new();
        for t in full_trees(mode, k).into_iter().filter(|t| is_least(mode, t)) {
            let d = Shape::new(mode, Some(t));
            for x in d.closed_subsets() {
                if x == 0 || x.count_ones() as usize > maxelements { continue; }
                if focus {
                    let g = x.trailing_zeros() as usize;
                    let one = x.count_ones() == 1 && d.kind[g] == NODE && d.kids[g].len() >= 3;
                    let two = mode == Mode::Inf && x.count_ones() == 2;
                    if !one && !two { continue; }
                }
                if k <= 4 {
                    let l : Vec<u64> = d.closed_subsets().into_iter().filter(|y| x & !y != 0).collect();
                    let mut m : Vec<u64> = l.iter().copied().filter(|&a| !l.iter().any(|&b| a != b && a & !b == 0)).collect();
                    m.sort();
                    assert_eq!(m, maximal_missing(&d, x));
                }
                jobs.push((d.clone(), x));
            }
        }
        let results : Vec<(usize, usize, usize, usize, usize, Vec<String>)> = jobs.par_iter().enumerate().map(|(i, (d, x))| {
            let shape = d.subset(*x);
            let (mut n, mut skipped, mut solved, mut mr, mut mc, mut bad) = (0, 0, 0, 0, 0, Vec::new());
            for side in side_choices(&shape, sides, &mut Rng::new(seed + i as u64)) {
                let mut f = Forest::new(mode);
                let cog = cog_tree(&shape, &side, &mut f);
                let (z, target) = cog_target(&mut f, &shape, cog);
                let Some((rows, cols, goal)) = dual_system(&mut f, d, *x, &maximal_missing(d, *x), z, &target, maxrows) else { skipped += 1; continue };
                n += 1;
                mr = mr.max(rows.len());
                mc = mc.max(cols);
                if in_span(&rows, cols, &goal, 0).yes { solved += 1; continue; }
                for p in [2, 3, BIG] {
                    let r = in_span(&rows, cols, &goal, p);
                    if !r.yes { bad.push(format!("D = {}, X = {:b}, side {side:?}, p = {p}: not in the span, certificate checked: {}", d.show(), x, r.checked)); }
                }
            }
            (n, skipped, solved, mr, mc, bad)
        }).collect();
        let bad : Vec<&String> = results.iter().flat_map(|r| &r.5).collect();
        println!("D with {k} leaves: {} pairs (D, X), {} instances (D, X, side), {} skipped (more than {maxrows} rows); solved over Z (so over every field): {}; largest system {} rows, {} columns; REFUTATIONS {}; {:.1} s",
            jobs.len(), results.iter().map(|r| r.0).sum::<usize>(), results.iter().map(|r| r.1).sum::<usize>(), results.iter().map(|r| r.2).sum::<usize>(),
            results.iter().map(|r| r.3).max().unwrap_or(0), results.iter().map(|r| r.4).max().unwrap_or(0), bad.len(), start.elapsed().as_secs_f64());
        for b in bad.iter().take(10) { println!("   {b}"); }
    }
}

// ---------------------------------------------------------------- C2: explicit products

/// A finite closed set that grows. In mode k the elements are leaves and
/// nodes, and `slot` is the index of the branch at the parent. In mode inf the
/// elements are leaves, nodes and branches, and `kids` is ordered.
#[derive(Clone)]
struct Ambient { mode : Mode, kind : Vec<u8>, parent : Vec<usize>, slot : Vec<u8>, kids : Vec<Vec<usize>>, root : usize }

impl Ambient {
    fn from_shape(s : &Shape) -> Ambient {
        Ambient { mode : s.mode, kind : s.kind.clone(), parent : s.parent.clone(), slot : s.slot.clone(), kids : s.kids.clone(), root : 0 }
    }
    fn fresh(&mut self, kind : u8, parent : usize, slot : u8) -> usize {
        self.kind.push(kind);
        self.parent.push(parent);
        self.slot.push(slot);
        self.kids.push(vec![]);
        self.kind.len() - 1
    }
    /// A new node w on the edge directly above the leaf or node v; v is in
    /// slot i of w (mode k) or in a new branch of w (mode inf). Returns w and
    /// the new branch.
    fn insert_above(&mut self, v : usize, i : u8) -> (usize, usize) {
        let p = self.parent[v];
        let w = self.fresh(NODE, p, self.slot[v]);
        if p == NONE { self.root = w; } else { let at = self.kids[p].iter().position(|&c| c == v).unwrap(); self.kids[p][at] = w; }
        if self.mode == Mode::Inf {
            let b = self.fresh(BRANCH, w, 0);
            self.kids[w].push(b);
            self.kids[b].push(v);
            self.parent[v] = b;
            (w, b)
        } else {
            self.kids[w].push(v);
            self.parent[v] = w;
            self.slot[v] = i;
            (w, NONE)
        }
    }
    /// A copy of the subtree at v below the element w, at the given place.
    fn copy_below(&mut self, v : usize, w : usize, place : usize, map : &mut [usize]) -> usize {
        let c = self.fresh(self.kind[v], w, self.slot[v]);
        self.kids[w].insert(place, c);
        map[v] = c;
        for (i, x) in self.kids[v].clone().into_iter().enumerate() { self.copy_below(x, c, i, map); }
        c
    }
    fn typ(&self, f : &mut Forest, lab : &dyn Fn(usize) -> u64) -> Id {
        fn go(a : &Ambient, f : &mut Forest, v : usize, lab : &dyn Fn(usize) -> u64) -> Id {
            if a.kind[v] == LEAF { return f.leaf(lab(v)); }
            if a.mode == Mode::Inf {
                let ch : Vec<(u64, Id)> = a.kids[v].iter().map(|&b| (lab(b), a.kids[b].first().map_or(0, |&c| go(a, f, c, lab)))).collect();
                f.node(lab(v), &ch)
            } else {
                let ch : Vec<(usize, Id)> = a.kids[v].iter().map(|&c| (a.slot[c] as usize, go(a, f, c, lab))).collect();
                f.knode(lab(v), &ch)
            }
        }
        let t = go(self, f, self.root, lab);
        f.restrict(t, &|x| x)
    }
    /// The move that keeps the content of one branch of the node g: g and all
    /// other branches of g go to a new node directly above g. `keep` is a slot
    /// (mode k), or a branch at g or NONE (mode inf).
    fn lift(&mut self, g : usize, keep : usize, map : &mut [usize]) -> usize {
        let kids = self.kids[g].clone();
        let (w, beta) = self.insert_above(g, if self.mode == Mode::Inf { 0 } else { keep as u8 });
        map[g] = w;
        let mut left = true;
        for c in kids {
            if self.mode == Mode::Inf {
                if c == keep { map[c] = beta; left = false; continue; }
                // Branches to the left of the kept branch stay on its left.
                let at = self.kids[w].iter().position(|&x| x == beta).unwrap();
                let place = if left && keep != NONE { at } else { self.kids[w].len() };
                self.copy_below(c, w, place, map);
            } else if self.slot[c] as usize != keep {
                let place = self.kids[w].len();
                self.copy_below(c, w, place, map);
            }
        }
        w
    }
}

type Sum = HashMap<Vec<usize>, i64>;

fn difference(sum : &Sum, map : &[usize]) -> Sum {
    let mut out = sum.clone();
    for (set, &c) in sum {
        let mut image : Vec<usize> = set.iter().map(|&v| map[v]).collect();
        image.sort();
        *out.entry(image).or_default() -= c;
    }
    out.retain(|_, c| *c != 0);
    out
}

fn product(maps : &[Vec<usize>], y : &[usize]) -> Sum {
    let mut sum = Sum::from([(y.to_vec(), 1)]);
    for map in maps { sum = difference(&sum, map); }
    sum
}

#[derive(Default, Clone, Debug)]
struct MoveCheck { not_isomorphism : usize, wrong_value : usize, wrong_type : usize, not_killed : usize, killed : usize, containing_zero : usize, factors : usize }
impl MoveCheck {
    fn bad(&self) -> bool { self.not_isomorphism + self.wrong_value + self.wrong_type + self.not_killed > 0 }
    fn add(self, b : MoveCheck) -> MoveCheck {
        MoveCheck { not_isomorphism : self.not_isomorphism + b.not_isomorphism, wrong_value : self.wrong_value + b.wrong_value, wrong_type : self.wrong_type + b.wrong_type,
            not_killed : self.not_killed + b.not_killed, killed : self.killed + b.killed, containing_zero : self.containing_zero + b.containing_zero, factors : self.factors.max(b.factors) }
    }
}

/// The maps of the product for (D, X, side) and the new elements.
///
/// Leaf: one move to a new leaf. Node with one occupied branch in X (mode inf:
/// the pair node and branch): one `lift` that keeps this branch. Node without
/// a branch in X: one `lift` for each branch of the node; the last one keeps
/// the slot of the side. Empty branch b (mode inf): the move of b with its
/// content to a new branch next to b; if b is the only branch of its node in
/// X, a `lift` that keeps the content of b comes before it.
///
/// `skip` is a control: it leaves out the first `skip` lifts of each node or
/// branch that has more than one factor.
fn build_moves(d : &Shape, x : u64, side : &Side, rng : &mut Rng, skip : usize) -> (Ambient, Vec<Vec<usize>>, Vec<usize>, usize) {
    let shape = d.subset(x);
    let elements : Vec<usize> = (0..d.len()).filter(|v| x >> v & 1 == 1).collect();
    let mut a = Ambient::from_shape(d);
    let mut maps : Vec<Vec<usize>> = Vec::new();
    let mut new : Vec<usize> = vec![NONE; shape.len()];
    let mut order : Vec<usize> = (0..side.len()).collect();
    rng.shuffle(&mut order);
    let pieces = shape.pieces();
    let mut f = Forest::new(d.mode);
    let mut not_isomorphism = 0;
    for &q in &order {
        let v = pieces[q].trailing_zeros() as usize;
        let g = elements[v];
        let (i, j) = side[q];
        // The steps: (Some(kept branch) for a lift, None for the final move of a leaf or a branch).
        let mut steps : Vec<Option<usize>> = Vec::new();
        match (d.mode, shape.kind[v]) {
            (_, LEAF) => steps.push(None),
            (Mode::K(k), _) => {
                if shape.kids[v].is_empty() {
                    let mut other : Vec<usize> = (0..k).filter(|&s| s != i as usize).collect();
                    rng.shuffle(&mut other);
                    steps.extend(other.into_iter().map(Some));
                }
                steps.push(Some(i as usize));
            }
            (Mode::Inf, NODE) => {
                if shape.kids[v].is_empty() {
                    let mut b = a.kids[g].clone();
                    if b.is_empty() { b.push(NONE); }
                    rng.shuffle(&mut b);
                    steps.extend(b.into_iter().map(Some));
                } else {
                    steps.push(Some(elements[shape.kids[v][0]]));
                }
            }
            (Mode::Inf, _) => {
                if shape.kids[shape.parent[v]].len() == 1 { steps.push(Some(g)); }
                steps.push(None);
            }
        }
        if steps.len() > 1 { steps.drain(..skip.min(steps.len() - 1)); }
        for step in steps {
            let before = a.kind.len();
            let old = a.clone();
            let mut map : Vec<usize> = (0..before).collect();
            match (step, shape.kind[v]) {
                (Some(keep), kind) => {
                    let node = if kind == BRANCH { a.parent[g] } else { g };
                    a.lift(node, keep, &mut map);
                }
                (None, LEAF) => {
                    let (w, _) = a.insert_above(g, i);
                    let c = if d.mode == Mode::Inf {
                        let b = a.fresh(BRANCH, w, 0);
                        a.kids[w].insert(if i == 0 { 1 } else { 0 }, b);
                        let c = a.fresh(LEAF, b, 0);
                        a.kids[b].push(c);
                        c
                    } else {
                        let c = a.fresh(LEAF, w, j);
                        a.kids[w].push(c);
                        c
                    };
                    map[g] = c;
                }
                (None, _) => {
                    let n = a.parent[g];
                    let at = a.kids[n].iter().position(|&b| b == g).unwrap();
                    a.copy_below(g, n, if i == 0 { at + 1 } else { at }, &mut map);
                }
            }
            for e in (0..shape.len()).filter(|&e| pieces[q] >> e & 1 == 1) { new[e] = map[elements[e]]; }
            // The map is an isomorphism of closed sets.
            let t = old.typ(&mut f, &|v| 1 + v as u64);
            let back : HashMap<usize, u64> = map.iter().enumerate().map(|(v, &w)| (w, 1 + v as u64)).collect();
            let s = a.typ(&mut f, &|v| back.get(&v).copied().unwrap_or(0));
            if s != t || back.len() != before { not_isomorphism += 1; }
            maps.push(map);
        }
    }
    (a, maps, new, not_isomorphism)
}

fn move_check(d : &Shape, x : u64, side : &Side, rng : &mut Rng, all_subsets : bool, skip : usize) -> MoveCheck {
    let shape = d.subset(x);
    let elements : Vec<usize> = (0..d.len()).filter(|v| x >> v & 1 == 1).collect();
    let (a, maps, new, not_isomorphism) = build_moves(d, x, side, rng, skip);
    let mut check = MoveCheck { not_isomorphism, factors : maps.len(), ..Default::default() };
    let mut expected = Sum::new();
    for (u, s) in corners(&shape.pieces()) {
        let mut set : Vec<usize> = (0..shape.len()).map(|e| if u >> e & 1 == 1 { new[e] } else { elements[e] }).collect();
        set.sort();
        *expected.entry(set).or_default() += s;
    }
    if product(&maps, &elements) != expected { check.wrong_value += 1; }
    let mut f = Forest::new(d.mode);
    let cog = cog_tree(&shape, side, &mut f);
    let n = shape.len();
    let t = a.typ(&mut f, &|v| elements.iter().position(|&e| e == v).map_or(0, |e| 1 << e) | new.iter().position(|&e| e == v).map_or(0, |e| 1 << (n + e)));
    if t != cog { check.wrong_type += 1; }
    let list = if all_subsets { d.closed_subsets().into_iter().filter(|y| x & !y != 0).collect() } else { maximal_missing(d, x) };
    let members = |y : u64| -> Vec<usize> { (0..d.len()).filter(|v| y >> v & 1 == 1).collect() };
    for y in list { if product(&maps, &members(y)).is_empty() { check.killed += 1 } else { check.not_killed += 1 } }
    if all_subsets { for y in d.closed_subsets().into_iter().filter(|y| x & !y == 0) { if product(&maps, &members(y)).is_empty() { check.containing_zero += 1; } } }
    check
}

fn run_moves(mode : Mode, minleaves : usize, maxleaves : usize, maxelements : usize, sides : usize, seed : u64, skip : usize) {
    for k in minleaves..=maxleaves {
        let start = Instant::now();
        let trees : Vec<Tree> = full_trees(mode, k).into_iter().filter(|t| is_least(mode, t)).collect();
        let (count, bad, sum, notes) = trees.par_iter().enumerate().map(|(i, t)| {
            let d = Shape::new(mode, Some(t.clone()));
            let mut rng = Rng::new(seed * 1_000_003 + i as u64);
            let (mut count, mut bad, mut total, mut notes) = (0, 0, MoveCheck::default(), Vec::new());
            for x in d.closed_subsets() {
                if x == 0 || x.count_ones() as usize > maxelements { continue; }
                for side in side_choices(&d.subset(x), sides, &mut rng) {
                    let c = move_check(&d, x, &side, &mut rng, true, skip);
                    count += 1;
                    if c.bad() { bad += 1; if notes.len() < 2 { notes.push(format!("D = {}, X = {:b}, side {side:?}: {c:?}", d.show(), x)); } }
                    total = total.add(c);
                }
            }
            (count, bad, total, notes)
        }).reduce(|| (0, 0, MoveCheck::default(), vec![]), |mut a, b| { a.3.extend(b.3); (a.0 + b.0, a.1 + b.1, a.2.add(b.2), a.3) });
        println!("all D with {k} leaves ({} up to permutation), all closed X with at most {maxelements} elements, {} sides: {count} products, {bad} with a failure; {sum:?}; {:.1} s",
            trees.len(), if sides == 0 { "all".to_string() } else { format!("at most {sides} random") }, start.elapsed().as_secs_f64());
        for n in notes.iter().take(5) { println!("   {n}"); }
    }
}

fn random_full(mode : Mode, rng : &mut Rng, n : usize) -> Tree {
    if n == 1 { return Tree::Leaf; }
    let most = match mode { Mode::K(k) => k.min(n), Mode::Inf => n.min(5) };
    let m = 2 + rng.below(most - 1);
    let mut sizes = vec![1; m];
    let heavy = rng.below(m);
    for _ in m..n { let i = if rng.below(2) == 0 { heavy } else { rng.below(m) }; sizes[i] += 1; }
    let mut slots : Vec<u8> = match mode { Mode::K(k) => (0..k as u8).collect(), Mode::Inf => vec![0; m] };
    rng.shuffle(&mut slots);
    slots.truncate(m);
    slots.sort();
    Tree::Node(slots.into_iter().zip(sizes).map(|(s, a)| (s, Some(random_full(mode, rng, a)))).collect())
}

fn closure(d : &Shape, mut set : u64) -> u64 {
    // The least closed set that contains `set`: the closed sets are closed
    // under intersection, and the axioms add one element at a time.
    loop {
        let old = set;
        for a in 0..d.len() {
            if set >> a & 1 == 0 { continue; }
            if d.kind[a] == BRANCH { set |= 1 << d.parent[a]; }
            if d.kind[a] == NODE { for &b in &d.kids[a] { if d.kind[b] == BRANCH && set & d.cone[b] != 0 { set |= 1 << b; } } }
        }
        for n in 0..d.len() { if d.kind[n] == NODE && d.kids[n].iter().filter(|&&c| set & d.cone[c] != 0).count() >= 2 { set |= 1 << n; } }
        if set == old { return set; }
    }
}

fn run_random_moves(mode : Mode, trials : usize, minleaves : usize, maxleaves : usize, maxelements : usize, seed : u64) {
    let start = Instant::now();
    let (count, bad, sum, sizes, notes) = (0..64u64).into_par_iter().map(|c| {
        let mut rng = Rng::new(seed * 1000 + c);
        let (mut count, mut bad, mut total, mut sizes, mut notes) = (0, 0, MoveCheck::default(), vec![0usize; maxelements + 1], Vec::new());
        while count < trials / 64 {
            let n = minleaves + rng.below(maxleaves - minleaves + 1);
            let d = Shape::new(mode, Some(random_full(mode, &mut rng, n)));
            let mut x = 0u64;
            for _ in 0..1 + rng.below(maxelements) { x |= 1 << rng.below(d.len()); }
            let x = closure(&d, x);
            if x.count_ones() as usize > maxelements { continue; }
            let side = side_choices(&d.subset(x), 1, &mut rng).pop().unwrap();
            let c = move_check(&d, x, &side, &mut rng, false, 0);
            count += 1;
            sizes[x.count_ones() as usize] += 1;
            if c.bad() { bad += 1; if notes.len() < 2 { notes.push(format!("D = {}, X = {:b}, side {side:?}: {c:?}", d.show(), x)); } }
            total = total.add(c);
        }
        (count, bad, total, sizes, notes)
    }).reduce(|| (0, 0, MoveCheck::default(), vec![0; maxelements + 1], vec![]), |mut a, b| {
        for i in 0..a.3.len() { a.3[i] += b.3[i]; }
        a.4.extend(b.4);
        (a.0 + b.0, a.1 + b.1, a.2.add(b.2), a.3, a.4)
    });
    println!("random D with {minleaves} to {maxleaves} leaves, seed {seed}: {count} products, {bad} with a failure; {sum:?}; by |X| {sizes:?}; {:.1} s", start.elapsed().as_secs_f64());
    for n in notes.iter().take(5) { println!("   {n}"); }
}

// ---------------------------------------------------------------- C2: windows

/// All copies of D in the finite closed set M, as maps from the elements of D.
fn copies(d : &Shape, m : &Ambient) -> Vec<Vec<usize>> {
    fn below(m : &Ambient, v : usize, out : &mut Vec<usize>) { if m.kind[v] != BRANCH { out.push(v); } for &c in &m.kids[v] { below(m, c, out); } }
    // The copies of the subtree of D at v inside the subtree of M at w.
    fn inside(d : &Shape, v : usize, m : &Ambient, w : usize) -> Vec<Vec<(usize, usize)>> {
        let mut places = Vec::new();
        below(m, w, &mut places);
        places.into_iter().flat_map(|p| at(d, v, m, p)).collect()
    }
    fn at(d : &Shape, v : usize, m : &Ambient, p : usize) -> Vec<Vec<(usize, usize)>> {
        if d.kind[v] != m.kind[p] { return vec![]; }
        let mut list : Vec<(usize, Vec<(usize, usize)>)> = vec![(0, vec![(v, p)])];
        for &c in &d.kids[v] {
            let mut next = Vec::new();
            for (from, l) in &list {
                for (i, &q) in m.kids[p].iter().enumerate().skip(*from) {
                    if d.mode != Mode::Inf && m.slot[q] != d.slot[c] { continue; }
                    let parts = if d.mode == Mode::Inf {
                        match (d.kids[c].first(), m.kids[q].first()) {
                            (None, _) => vec![vec![(c, q)]],
                            (Some(_), None) => vec![],
                            (Some(&x), Some(&y)) => inside(d, x, m, y).into_iter().map(|mut l| { l.push((c, q)); l }).collect(),
                        }
                    } else { inside(d, c, m, q) };
                    for part in parts { let mut l = l.clone(); l.extend(part); next.push((if d.mode == Mode::Inf { i + 1 } else { 0 }, l)); }
                }
            }
            list = next;
        }
        list.into_iter().map(|x| x.1).collect()
    }
    inside(d, 0, m, m.root).into_iter().map(|l| { let mut map = vec![NONE; d.len()]; for (a, b) in l { map[a] = b; } map }).collect()
}

/// The condition of [12d] Lemma 1.2 in a window M: a combination of copies of
/// D in M with P(y) = 0 for every killed y and P(X) = the alternating sum. The
/// unknowns are the weights of ALL copies of D in M. A solution is a proof
/// that P exists; it does not use the Ramsey property.
fn window_system(d : &Shape, x : u64, killed : &[u64], m : &Ambient, target : &[(Vec<usize>, i64)]) -> (Vec<Vec<(u32, i64)>>, usize, Option<Vec<(u32, i64)>>) {
    let mut index : HashMap<(usize, Vec<usize>), u32> = HashMap::new();
    let mut rows = Vec::new();
    for map in copies(d, m) {
        let mut row = Vec::new();
        for (j, &y) in std::iter::once(&x).chain(killed).enumerate() {
            let mut set : Vec<usize> = (0..d.len()).filter(|v| y >> v & 1 == 1).map(|v| map[v]).collect();
            set.sort();
            let next = index.len() as u32;
            row.push((*index.entry((j, set)).or_insert(next), 1));
        }
        rows.push(row);
    }
    let goal = target.iter().map(|(s, c)| index.get(&(0, s.clone())).map(|&i| (i, *c))).collect();
    (rows, index.len(), goal)
}

/// The window for the new cases: a chain n_0 below n_1 below ... below n_h of
/// nodes; in every free branch of each n_i there is a copy of the content of
/// the same branch of n in D. Here n is the root of D and X = {n} or {n, b}.
fn chain_window(d : &Shape, h : usize, through : usize, copies_of_b : usize, b : usize) -> (Ambient, Vec<usize>, Vec<usize>) {
    let mut a = Ambient::from_shape(d);
    let mut nodes = vec![0];
    let mut twins = Vec::new();
    if d.mode == Mode::Inf && b != NONE {
        for _ in 0..copies_of_b {
            let mut map = vec![0; a.kind.len()];
            let at = a.kids[0].iter().position(|&c| c == b).unwrap();
            twins.push(a.copy_below(b, 0, at + 1, &mut map));
        }
    }
    let base = a.clone();
    for level in 0..h {
        let g = *nodes.last().unwrap();
        // The next node keeps the branch `through` + level (cyclically).
        let kids = base.kids[0].clone();
        let keep = kids[(through + level) % kids.len()];
        let (w, beta) = a.insert_above(g, if d.mode == Mode::Inf { 0 } else { base.slot[keep] });
        let mut left = true;
        for c in kids {
            if c == keep { left = false; continue; }
            let mut map = vec![0; a.kind.len()];
            let place = if d.mode == Mode::Inf && left { a.kids[w].iter().position(|&x| x == beta).unwrap() } else { a.kids[w].len() };
            a.copy_below(c, w, place, &mut map);
        }
        nodes.push(w);
    }
    (a, nodes, twins)
}

fn run_window(mode : Mode, minleaves : usize, maxleaves : usize, maxrows : usize) {
    for k in minleaves..=maxleaves {
        let start = Instant::now();
        let trees : Vec<Tree> = full_trees(mode, k).into_iter().filter(|t| is_least(mode, t)).collect();
        let results : Vec<(usize, usize, usize, usize, usize, Vec<String>)> = trees.par_iter().map(|t| {
            let d = Shape::new(mode, Some(t.clone()));
            let m = d.kids[0].len();
            let (mut n, mut solved, mut skipped, mut least_rows, mut most_rows, mut notes) = (0, 0, 0, 0usize, 0usize, Vec::new());
            // X = {n}: every order in which the chain passes through the branches.
            let mut cases : Vec<(u64, usize)> = if m >= 3 { vec![(1, NONE)] } else { vec![] };
            if mode == Mode::Inf { for &b in &d.kids[0] { cases.push((1 | 1 << b, b)); } }
            for (x, b) in cases {
                for through in 0..m {
                    let (window, nodes, twins) = chain_window(&d, if b == NONE { m } else { 1 }, through, if b == NONE { 0 } else { 1 }, b);
                    let target : Vec<(Vec<usize>, i64)> = if b == NONE { vec![(vec![nodes[0]], 1), (vec![nodes[1]], -1)] } else { vec![(vec![0, b], 1), (vec![0, twins[0]], -1)] };
                    // For X = {n, b} the first node of the chain must keep the content of b.
                    if b != NONE && d.kids[0][through] != b { continue; }
                    let (rows, cols, goal) = window_system(&d, x, &maximal_missing(&d, x), &window, &target);
                    if rows.len() > maxrows { skipped += 1; continue; }
                    n += 1;
                    least_rows = least_rows.max(cols);
                    most_rows = most_rows.max(rows.len());
                    if goal.as_ref().is_some_and(|g| in_span(&rows, cols, g, 0).yes) { solved += 1; } else {
                        let over : Vec<bool> = [2, 3, BIG].iter().map(|&p| goal.as_ref().is_some_and(|g| in_span(&rows, cols, g, p).yes)).collect();
                        notes.push(format!("D = {}, X = {x:b}, through {through}: no solution over Z with unit pivots in this window; over F_2, F_3, F_p: {over:?}", d.show()));
                    }
                }
            }
            (n, solved, skipped, least_rows, most_rows, notes)
        }).collect();
        let notes : Vec<&String> = results.iter().flat_map(|r| &r.5).collect();
        println!("D with {k} leaves, n = the root of D, chain windows: {} instances, {} solved over Z (a proof over every field), {} skipped; largest system {} copies, {} columns; {:.1} s",
            results.iter().map(|r| r.0).sum::<usize>(), results.iter().map(|r| r.1).sum::<usize>(), results.iter().map(|r| r.2).sum::<usize>(),
            results.iter().map(|r| r.4).max().unwrap_or(0), results.iter().map(|r| r.3).max().unwrap_or(0), start.elapsed().as_secs_f64());
        for s in notes.iter().take(10) { println!("   {s}"); }
    }
}

// ---------------------------------------------------------------- C4: controls

fn run_controls(mode : Mode) {
    println!("== control 1: the functions of B forget one leaf and see only leaves");
    let ys : Vec<Shape> = full_trees(mode, 3).into_iter().filter(|t| is_least(mode, t)).map(|t| Shape::new(mode, Some(t))).collect();
    let larger : Vec<Shape> = full_trees(mode, 4).into_iter().filter(|t| is_least(mode, t)).map(|t| Shape::new(mode, Some(t))).collect();
    let (mut detected, mut missed) = (0, 0);
    let mut table : BTreeMap<String, BTreeSet<(usize, usize, usize)>> = BTreeMap::new();
    for t in full_trees(mode, 2) {
        let x = Shape::new(mode, Some(t));
        let leaves = x.leaf_set();
        let bad_faces : Vec<u64> = (0..x.len()).filter(|&v| leaves >> v & 1 == 1).map(|v| leaves & !(1 << v)).collect();
        for y in &ys {
            let mut f = Forest::new(mode);
            let side = side_choices(&x, 0, &mut Rng::new(1))[0].clone();
            let cog = cog_tree(&x, &side, &mut f);
            let r = span_test(&mut f, &x, &[cog], &corners(&x.pieces()), &bad_faces, y, &[2, 3, BIG], true, 3);
            if r.dim_a != r.dim_b { detected += 1 } else { missed += 1 }
            table.entry(x.show()).or_default().insert((r.vars, r.dim_a[0], r.dim_b[0]));
        }
    }
    println!("  detected {detected}, not detected {missed}; (N, dim A, dim B) over F_2: {table:?}");
    if mode == Mode::Inf {
        println!("== control 2: closed sets without the branches: a function of B forgets a leaf and its branch");
        let (mut detected, mut missed) = (0, 0);
        let mut table : BTreeMap<String, BTreeSet<(usize, usize, usize)>> = BTreeMap::new();
        for d in [2, 3] {
            for t in full_trees(mode, d) {
                let x = Shape::new(mode, Some(t));
                // The faces X minus a leaf, or minus a node with one branch, without the branches that become empty.
                let strip = |s : u64| (0..x.len()).filter(|&b| x.kind[b] == BRANCH && s & x.cone[b] & !(1 << b) == 0).fold(s, |s, b| s & !(1 << b));
                let bad_faces : Vec<u64> = faces(&x).into_iter().map(strip).collect();
                for y in if d == 2 { &ys } else { &larger } {
                    let mut f = Forest::new(mode);
                    let side = side_choices(&x, 0, &mut Rng::new(1))[0].clone();
                    let cog = cog_tree(&x, &side, &mut f);
                    let r = span_test(&mut f, &x, &[cog], &corners(&x.pieces()), &bad_faces, y, &[2, 3, BIG], true, 3);
                    if r.dim_a != r.dim_b { detected += 1 } else { missed += 1 }
                    table.entry(x.show()).or_default().insert((r.vars, r.dim_a[0], r.dim_b[0]));
                }
            }
        }
        println!("  detected {detected}, not detected {missed}; (N, dim A, dim B) over F_2: {table:?}");
        println!("== control 2b: the same mistake in (C2): a new leaf x' in a new branch of the node");
        // X = the closure of (x, y); D = X; the new leaf x' is in a new branch at the node of X.
        let x = Shape::new(mode, Some(Tree::Node(vec![(0, Some(Tree::Leaf)), (0, Some(Tree::Leaf))])));
        // elements: 0 node, 1 branch, 2 x, 3 branch, 4 y
        for (name, pieces, z) in [
            ("X = closure of (x, y), only x moves", vec![2usize, 1], { let mut f = Forest::new(mode); let l : Vec<Id> = [1u64 << 2, 1 << 7, 1 << 4].iter().map(|&b| f.leaf(b)).collect(); let t = f.node(1, &[(1 << 1, l[0]), (1 << 6, l[1]), (1 << 3, l[2])]); (f, t) }),
        ] {
            let (mut f, cog) = z;
            let u = pieces.iter().fold(0u64, |a, &e| a | 1 << e);
            let (zt, _) = cog_target(&mut f, &x, cog);
            fn mark(f : &mut Forest, t : Id, g : &dyn Fn(u64) -> u64) -> Id {
                if t == 0 { return 0; }
                let k = f.keys[t as usize].clone();
                let ch : Vec<(u64, Id)> = k.ch.iter().map(|&(b, c)| (g(b), mark(f, c, g))).collect();
                f.mk(k.kind, g(k.lab), &ch)
            }
            let target : Vec<(Id, i64)> = [(0u64, 1i64), (u, -1)].iter().map(|&(u, s)| { let c = corner(5, u); (mark(&mut f, cog, &|l| (if c(l) != 0 { 1 } else { 0 }) | YBIT), s) }).collect();
            let (rows, cols, goal) = dual_system(&mut f, &x, x.all(), &maximal_missing(&x, x.all()), zt, &target, usize::MAX).unwrap();
            for p in [2, 3, BIG] { let r = in_span(&rows, cols, &goal, p); println!("  {name}: p = {p}: {} rows, {} columns, P exists: {}, certificate checked: {}", r.rows, r.cols, r.yes, r.checked); }
        }
    }
    println!("== control 3: a new element on a wrong edge, or a cog in which one generator does not move");
    // Partial cogs: for all D with 2 and 3 leaves and all X with at least two
    // generators, the generator number 0 does not move.
    for k in [2, 3] {
        let (mut n, mut none, mut checked) = (0, 0, 0);
        for t in full_trees(mode, k).into_iter().filter(|t| is_least(mode, t)) {
            let d = Shape::new(mode, Some(t));
            for x in d.closed_subsets() {
                let shape = d.subset(x);
                let pieces = shape.pieces();
                if pieces.len() < 2 || x.count_ones() > 5 { continue; }
                let mut f = Forest::new(mode);
                let side = side_choices(&shape, 1, &mut Rng::new(x)).pop().unwrap();
                let cog = cog_tree(&shape, &side, &mut f);
                let (z, target) = cog_target(&mut f, &shape, cog);
                let partial : Vec<(Id, i64)> = corners(&pieces).iter().zip(&target).filter(|(c, _)| c.0 & pieces[0] == 0).map(|(_, t)| *t).collect();
                let Some((rows, cols, goal)) = dual_system(&mut f, &d, x, &maximal_missing(&d, x), z, &partial, 200_000) else { continue };
                for p in [2, 3] { let r = in_span(&rows, cols, &goal, p); n += 1; if !r.yes { none += 1; if r.checked { checked += 1; } } }
            }
        }
        println!("  partial cogs, D with {k} leaves: {n} instances over F_2 and F_3; no P exists in {none}; certificates checked {checked}");
    }
    wrong_edge(mode);
    if let Mode::K(_) = mode { wrong_order(mode); }
    println!("== control 4: products with too few factors");
    for skip in [1, 2] { println!("skip the first {skip} factors of a node or branch with more than one factor:"); run_moves(mode, 3, 4, 2, 0, 1, skip); }
    two_sides(mode);
}

/// Control 5: X = {n}, n has at least three occupied branches in D, and the
/// product has two factors. Each factor moves n and ONE branch of n to a new
/// node above n, and it fixes the other branches.
fn two_sides(mode : Mode) {
    println!("== control 5: X = {{n}}, two factors, each moves one side of n only");
    let (mut products, mut factors, mut not_iso, mut formal_zero, mut value) = (0, 0, 0, 0, 0);
    for leaves in [3, 4] {
        for t in full_trees(mode, leaves).into_iter().filter(|t| is_least(mode, t)) {
            let d = Shape::new(mode, Some(t));
            for n in (0..d.len()).filter(|&n| d.kind[n] == NODE && d.kids[n].len() >= 3) {
                let kids = d.kids[n].clone();
                for first in 0..kids.len() { for second in 0..kids.len() {
                    if first == second { continue; }
                    let third = (0..kids.len()).find(|&i| i != first && i != second).unwrap();
                    let mut a = Ambient::from_shape(&d);
                    let mut f = Forest::new(mode);
                    let mut maps = Vec::new();
                    for side in [first, second] {
                        let before = a.kind.len();
                        let old = a.clone();
                        let mut map : Vec<usize> = (0..before).collect();
                        let (w, beta) = a.insert_above(n, if mode == Mode::Inf { 0 } else { d.slot[kids[third]] });
                        let at = if mode == Mode::Inf && side < third { a.kids[w].iter().position(|&x| x == beta).unwrap() } else { a.kids[w].len() };
                        a.copy_below(kids[side], w, at, &mut map);
                        map[n] = w;
                        let t = old.typ(&mut f, &|v| 1 + v as u64);
                        let back : HashMap<usize, u64> = map.iter().enumerate().map(|(v, &w)| (w, 1 + v as u64)).collect();
                        let s = a.typ(&mut f, &|v| back.get(&v).copied().unwrap_or(0));
                        factors += 1;
                        if s != t { not_iso += 1; }
                        maps.push(map);
                    }
                    products += 1;
                    let x = 1u64 << n;
                    let members = |y : u64| -> Vec<usize> { (0..d.len()).filter(|v| y >> v & 1 == 1).collect() };
                    if maximal_missing(&d, x).iter().all(|&y| product(&maps, &members(y)).is_empty()) { formal_zero += 1; }
                    if !product(&maps, &[n]).is_empty() { value += 1; }
                } }
            }
        }
    }
    println!("  {products} products; {not_iso} of {factors} factors are not isomorphisms of closed sets; the formal product kills all sets Y in {formal_zero} and has a non-zero value at X in {value}");
}

/// Control (mode k): X = {g, h} with h below g, and the new nodes in the wrong
/// order h < g' < h' < g.
fn wrong_order(mode : Mode) {
    let Mode::K(k) = mode else { return };
    let mut f = Forest::new(mode);
    // labels: g 1, h 2, g' 4, h' 8
    let (mut n, mut none, mut checked) = (0, 0, 0);
    for i in 0..k {
        let chain = |f : &mut Forest, lab : &dyn Fn(u64) -> u64| {
            let mut t = f.knode(lab(2), &[]);
            for b in [4, 8, 1] { t = f.knode(lab(b), &[(i, t)]); }
            t
        };
        let z = chain(&mut f, &|_| YBIT);
        let target : Vec<(Id, i64)> = [(3u64, 1i64), (6, -1), (9, -1), (12, 1)].iter().map(|&(s, c)| (chain(&mut f, &|b| YBIT | (b & s != 0) as u64), c)).collect();
        for t in full_trees(mode, 3) {
            let d = Shape::new(mode, Some(t));
            for x in d.closed_subsets().into_iter().filter(|x| x.count_ones() == 2) {
                let e : Vec<usize> = (0..d.len()).filter(|v| x >> v & 1 == 1).collect();
                if d.kind[e[0]] != NODE || d.kind[e[1]] != NODE || d.slot[e[1]] as usize != i { continue; }
                let (rows, cols, goal) = dual_system(&mut f, &d, x, &maximal_missing(&d, x), z, &target, usize::MAX).unwrap();
                for p in [2, 3, BIG] { let r = in_span(&rows, cols, &goal, p); n += 1; if !r.yes { none += 1; if r.checked { checked += 1; } } }
            }
        }
    }
    println!("  wrong order h < g' < h' < g for X = {{g, h}}, D with 3 leaves: {n} instances over F_2, F_3, F_p; no P exists in {none}; certificates checked {checked}");
}

/// X = the closure of (x, y) with node n. The new leaf x' is attached above n
/// and not on the edge between x and n.
fn wrong_edge(mode : Mode) {
    let pair = full_trees(mode, 2)[0].clone();
    let x = Shape::new(mode, Some(pair));
    let n = x.len();
    let (px, py) = if mode == Mode::Inf { (2, 4) } else { (1, 2) };
    // The closure of the leaves x, y, x' where x' branches off above n; the
    // set {x', y} has the same type as {x, y}. y' is on the correct edge.
    let mut f = Forest::new(mode);
    let lx = f.leaf(1 << px);
    let lx2 = f.leaf(1 << (n + px));
    let ly = f.leaf(1 << py);
    let cog = if let Mode::K(_) = mode {
        let (i, j) = (x.slot[1] as usize, x.slot[2] as usize);
        let old = f.knode(1, &[(i, lx), (j, ly)]);
        f.knode(1 << n, &[(i, lx2), (j, old)])
    } else {
        let old = f.node(1, &[(1 << 1, lx), (1 << 3, ly)]);
        f.node(1 << n, &[(1 << (n + 1), lx2), (1 << (n + 3), old)])
    };
    // X_{x} = the closure of x' and y: the new node and (mode inf) its branches.
    let u : u64 = if mode == Mode::Inf { 1 | 1 << 1 | 1 << 2 | 1 << 3 } else { 1 | 1 << 1 };
    fn mark(f : &mut Forest, t : Id, g : &dyn Fn(u64) -> u64) -> Id {
        if t == 0 { return 0; }
        let k = f.keys[t as usize].clone();
        let inf = f.mode == Mode::Inf;
        let ch : Vec<(u64, Id)> = k.ch.iter().map(|&(b, c)| (if inf { g(b) } else { 0 }, mark(f, c, g))).collect();
        f.mk(k.kind, g(k.lab), &ch)
    }
    let z = mark(&mut f, cog, &|_| YBIT);
    let c0 = mark(&mut f, cog, &|l| (if l & x.all() != 0 { 1 } else { 0 }) | YBIT);
    let c = corner(n, u);
    let c1 = mark(&mut f, cog, &|l| (if c(l) != 0 { 1 } else { 0 }) | YBIT);
    for t in full_trees(mode, 2).into_iter().take(1) {
        let d = Shape::new(mode, Some(t));
        let (rows, cols, goal) = dual_system(&mut f, &d, d.all(), &maximal_missing(&d, d.all()), z, &[(c0, 1), (c1, -1)], usize::MAX).unwrap();
        for p in [2, 3, BIG] { let r = in_span(&rows, cols, &goal, p); println!("  wrong edge: X = D = {}, target X - (x', y) with x' above the node of X: p = {p}: {} rows, {} columns, P exists: {}, certificate checked: {}", d.show(), r.rows, r.cols, r.yes, r.checked); }
    }
}

// ---------------------------------------------------------------- main

fn main() {
    rayon::ThreadPoolBuilder::new().num_threads(std::env::var("THREADS").ok().and_then(|s| s.parse().ok()).unwrap_or(4)).build_global().unwrap();
    let args : Vec<String> = std::env::args().skip(1).collect();
    let mode = match args.first().map(|s| s.as_str()) {
        Some("inf") => Mode::Inf,
        Some(s) if s.starts_with('k') => Mode::K(s[1..].parse().expect("k and a number")),
        _ => panic!("the first argument is k3, k4, ... or inf"),
    };
    let num = |i : usize, default : usize| args.get(i).map_or(default, |s| s.parse().expect("a number"));
    match args.get(1).map(|s| s.as_str()) {
        Some("counts") => run_counts(mode, num(2, 3)),
        Some("relations") => run_relations(mode, num(2, 2), num(3, usize::MAX), num(4, 1) as u64),
        Some("moves") => run_moves(mode, num(2, 1), num(3, 4), num(4, 5), num(5, 0), num(6, 1) as u64, num(7, 0)),
        Some("rmoves") => run_random_moves(mode, num(2, 6400), num(3, 5), num(4, 10), num(5, 5), num(6, 1) as u64),
        Some("extract") => run_extract(mode, num(2, 1), num(3, 3), num(4, 99), num(5, 0), num(6, 200_000), num(7, 1) as u64, num(8, 0) == 1),
        Some("window") => run_window(mode, num(2, 3), num(3, 4), num(4, 200_000)),
        Some("span") => run_span(mode, num(2, 2), num(3, 0), num(4, 4), num(5, 0), num(6, 0), num(7, 1) as u64, num(8, 1_000_000), num(9, 0) == 1, num(10, 0) == 1),
        Some("controls") => run_controls(mode),
        _ => panic!("unknown command"),
    }
}
