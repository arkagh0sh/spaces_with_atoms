//! A second implementation for `proof/19b-branching-computations.md`. It
//! shares no code with `crel19b_tests.rs`.
//!
//! ```text
//! MODE is k3, k4, ... or inf.
//! crel19b_crosscheck MODE count D
//! crel19b_crosscheck MODE classes D LEAVES TREES SEED [PREFIX]
//! crel19b_crosscheck MODE direct D MINLEAVES MAXLEAVES TREES SIDES SEED [LEAVESONLY]
//! ```
//!
//! The variable THREADS sets the number of threads (default 4).
//!
//! `count`: the number of joint types of two d-sets, by brute force over all
//! finite trees with at most 2d leaves.
//!
//! `classes`: certificates for claim (C1). In random finite trees, two d-sets
//! are connected if their orbital is in R_i, where R_i starts as {i}. Every
//! orbital inside a connected component is added to R_i, until nothing
//! changes. So R_i is contained in the relation <i> that i generates, and <i>
//! is contained in "same X'", where X' is the set of the common elements. If
//! R_i = "same X'", then <i> = "same X'". This conclusion is exact. PREFIX
//! selects the types of d-sets whose text starts with it.
//!
//! `direct`: claim (C3) on vectors, without the duality. M is a finite tree
//! and u is a vector on the copies of X in M whose sums over all classes
//! "same X minus one piece" are 0. The program tests whether u is a
//! combination of alternating sums with X in M and X' in a refinement of M.
//! A success is a proof for the vectors with support in M.

use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode { K(usize), Inf }

/// A finite tree. Each leaf, node and branch has a number. A branch is
/// (number, slot, content).
#[derive(Clone, Debug)]
enum T { Leaf(usize), Node(usize, Vec<(usize, usize, T)>) }

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); z ^ (z >> 31) }
    fn below(&mut self, n : usize) -> usize { (self.next() >> 11) as usize % n }
}

fn random_tree(mode : Mode, n : usize, rng : &mut Rng) -> T {
    if n == 1 { return T::Leaf(0); }
    let most = match mode { Mode::K(k) => k.min(n), Mode::Inf => n };
    let m = 2 + rng.below(most - 1);
    // A random composition of n in m parts; half of the time one part is large.
    let mut size = vec![1; m];
    let big = if rng.below(2) == 0 { Some(rng.below(m)) } else { None };
    for _ in m..n { let i = big.filter(|_| rng.below(4) > 0).unwrap_or(rng.below(m)); size[i] += 1; }
    let mut slots : BTreeSet<usize> = BTreeSet::new();
    match mode { Mode::K(k) => while slots.len() < m { slots.insert(rng.below(k)); }, Mode::Inf => slots.extend(0..m) }
    T::Node(0, slots.into_iter().zip(size).map(|(s, a)| (0, s, random_tree(mode, a, rng))).collect())
}

fn all_trees(mode : Mode, n : usize) -> Vec<T> {
    if n == 1 { return vec![T::Leaf(0)]; }
    fn parts(mode : Mode, n : usize, whole : usize, slot : usize, acc : &mut Vec<(usize, usize, T)>, out : &mut Vec<T>) {
        if n == 0 { if acc.len() >= 2 { out.push(T::Node(0, acc.clone())); } return; }
        let last = match mode { Mode::K(k) => k, Mode::Inf => slot + 1 };
        for s in slot..last { for a in 1..=n { if a == whole { continue; } for t in all_trees(mode, a) { acc.push((0, s, t)); parts(mode, n - a, whole, s + 1, acc, out); acc.pop(); } } }
    }
    let mut out = Vec::new();
    parts(mode, n, n, 0, &mut vec![], &mut out);
    out
}

/// Gives numbers to all elements, in preorder.
fn number(t : &T, next : &mut usize) -> T {
    let mut take = || { *next += 1; *next - 1 };
    match t {
        T::Leaf(_) => T::Leaf(take()),
        T::Node(_, ch) => {
            let v = take();
            let mut out = Vec::new();
            for (_, s, c) in ch { *next += 1; let b = *next - 1; out.push((b, *s, number(c, next))); }
            T::Node(v, out)
        }
    }
}

fn leaves(t : &T, out : &mut Vec<usize>) { match t { T::Leaf(v) => out.push(*v), T::Node(_, ch) => for c in ch { leaves(&c.2, out) } } }

/// The type of the closure of a labelled set as a text, and the elements of
/// the closure in preorder. In mode k the branches are not elements.
fn closure(mode : Mode, t : &T, lab : &dyn Fn(usize) -> u32, kept : &mut Vec<usize>) -> String {
    match t {
        T::Leaf(v) => if lab(*v) != 0 { kept.push(*v); format!("L{}", lab(*v)) } else { String::new() },
        T::Node(v, ch) => {
            let parts : Vec<(usize, u32, usize, String, Vec<usize>)> = ch.iter().map(|(b, s, c)| {
                let mut k = Vec::new();
                let text = closure(mode, c, lab, &mut k);
                (*b, if mode == Mode::Inf { lab(*b) } else { 0 }, *s, text, k)
            }).collect();
            let occupied = parts.iter().filter(|p| !p.3.is_empty()).count();
            let marked = parts.iter().any(|p| p.1 != 0);
            if lab(*v) == 0 && !marked && occupied < 2 {
                for p in parts { kept.extend(p.4); if !p.3.is_empty() { return p.3; } }
                return String::new();
            }
            kept.push(*v);
            let mut text = format!("N{}[", lab(*v));
            for p in parts {
                if p.3.is_empty() && p.1 == 0 { continue; }
                if mode == Mode::Inf { kept.push(p.0); text += &format!("{}:{};", p.1, p.3); } else { text += &format!("s{}:{};", p.2, p.3); }
                kept.extend(p.4);
            }
            text + "]"
        }
    }
}

fn subsets_of_size(items : &[usize], d : usize) -> Vec<Vec<usize>> {
    if d == 0 { return vec![vec![]]; }
    if items.len() < d { return vec![]; }
    let mut out : Vec<Vec<usize>> = subsets_of_size(&items[1..], d - 1).into_iter().map(|mut v| { v.insert(0, items[0]); v }).collect();
    out.extend(subsets_of_size(&items[1..], d));
    out
}

fn set_closure(mode : Mode, t : &T, set : &[usize]) -> (String, Vec<usize>) {
    let mut kept = Vec::new();
    let text = closure(mode, t, &|v| set.contains(&v) as u32, &mut kept);
    (text, kept)
}
fn pair_type(mode : Mode, t : &T, a : &[usize], b : &[usize]) -> String {
    closure(mode, t, &|v| a.contains(&v) as u32 + 2 * b.contains(&v) as u32, &mut Vec::new())
}

fn run_count(mode : Mode, d : usize) {
    let start = Instant::now();
    let mut table : BTreeMap<String, HashSet<(usize, usize, Vec<usize>, Vec<usize>)>> = BTreeMap::new();
    for m in d..=2 * d {
        for (i, t) in all_trees(mode, m).iter().enumerate() {
            let t = number(t, &mut 0);
            let mut l = Vec::new();
            leaves(&t, &mut l);
            let sets = subsets_of_size(&l, d);
            for a in &sets { for b in &sets {
                if l.iter().any(|x| !a.contains(x) && !b.contains(x)) { continue; }
                let (ta, tb) = (set_closure(mode, &t, a).0, set_closure(mode, &t, b).0);
                if ta == tb { table.entry(ta).or_default().insert((m, i, a.clone(), b.clone())); }
            } }
        }
    }
    println!("d = {d}: joint types of two d-sets of one type, by brute force:");
    let mut counts : BTreeMap<usize, usize> = BTreeMap::new();
    for (t, s) in &table { *counts.entry(s.len()).or_default() += 1; if table.len() <= 20 { println!("  {t}: {}", s.len()); } }
    println!("  number of joint types -> number of types: {counts:?}; {:.1} s", start.elapsed().as_secs_f64());
}

fn run_classes(mode : Mode, d : usize, q : usize, trees : usize, seed : u64, prefix : &str) {
    // The types of d-sets are listed up to nothing: every type that occurs is tested.
    let start = Instant::now();
    let mut rng = Rng(seed);
    let ambient : Vec<T> = (0..trees).map(|_| number(&random_tree(mode, q, &mut rng), &mut 0)).collect();
    // For each type: for each tree the d-sets (their closures as lists of elements).
    let mut sets : BTreeMap<String, Vec<(usize, Vec<Vec<usize>>)>> = BTreeMap::new();
    let parts : Vec<BTreeMap<String, Vec<Vec<usize>>>> = ambient.par_iter().map(|t| {
        let mut l = Vec::new();
        leaves(t, &mut l);
        let mut own : BTreeMap<String, Vec<Vec<usize>>> = BTreeMap::new();
        for s in subsets_of_size(&l, d) { let (code, kept) = set_closure(mode, t, &s); if code.starts_with(prefix) { own.entry(code).or_default().push(kept); } }
        own
    }).collect();
    for (i, own) in parts.into_iter().enumerate() { for (c, v) in own { sets.entry(c).or_default().push((i, v)); } }
    println!("d = {d}, {trees} random trees with {q} leaves, seed {seed}: {} types", sets.len());
    let mut all_good = true;
    for (code, list) in &sets {
        // The matrices of the orbitals; an orbital has a number and an agreement set.
        let mut index : HashMap<String, u32> = HashMap::new();
        let mut agree : Vec<u64> = Vec::new();
        let mut matrices : Vec<(usize, Vec<u32>)> = Vec::new();
        for chunk in list.chunks(200) {
            let blocks : Vec<(usize, Vec<(String, u64)>)> = chunk.par_iter().map(|(i, v)| {
                let mut out = Vec::new();
                for a in v { for b in v {
                    let agree = a.iter().zip(b).enumerate().filter(|(_, (x, y))| x == y).fold(0u64, |m, (j, _)| m | 1 << j);
                    out.push((pair_type(mode, &ambient[*i], a, b), agree));
                } }
                (v.len(), out)
            }).collect();
            for (n, v) in blocks {
                matrices.push((n, v.into_iter().map(|(t, a)| {
                    let k = index.len() as u32;
                    let j = *index.entry(t).or_insert(k);
                    if j == k { agree.push(a); } else { assert_eq!(agree[j as usize], a); }
                    j
                }).collect()));
            }
        }
        let count = agree.len();
        let (good, rounds) = (0..count).into_par_iter().map(|i| {
            let goal : Vec<bool> = agree.iter().map(|a| a & agree[i] == agree[i]).collect();
            let mut r = vec![false; count];
            r[i] = true;
            let mut rounds = 0;
            loop {
                rounds += 1;
                let mut grown = false;
                for (n, m) in &matrices {
                    let mut root : Vec<usize> = (0..*n).collect();
                    fn find(root : &mut [usize], mut x : usize) -> usize { while root[x] != x { root[x] = root[root[x]]; x = root[x]; } x }
                    for a in 0..*n { for b in 0..*n { if r[m[a * n + b] as usize] { let (x, y) = (find(&mut root, a), find(&mut root, b)); root[x] = y; } } }
                    let comp : Vec<usize> = (0..*n).map(|a| find(&mut root, a)).collect();
                    for a in 0..*n { for b in 0..*n { if comp[a] == comp[b] && !r[m[a * n + b] as usize] { r[m[a * n + b] as usize] = true; grown = true; } } }
                }
                assert!(r.iter().zip(&goal).all(|(x, y)| !x || *y), "R_i is inside same X'");
                if !grown || r == goal { break; }
            }
            ((r == goal) as usize, rounds)
        }).reduce(|| (0, 0), |a, b| (a.0 + b.0, a.1.max(b.1)));
        let distinct = agree.iter().collect::<HashSet<_>>().len();
        if good != count { all_good = false; }
        println!("  {code}: {count} orbitals occur; R_i = same X' for {good} of them; {distinct} different sets X'; at most {rounds} rounds");
    }
    println!("  all occurring orbitals confirmed: {all_good}; {:.1} s", start.elapsed().as_secs_f64());
}

// ---------------------------------------------------------------- the direct test

/// The refinement M' of M. Above each leaf or node v of M there are new
/// nodes: mode k, one node up[v][i] for each slot i, with v in slot i and a
/// new leaf in each other slot; mode inf, one node with a new leaf on each
/// side. Mode inf: on both sides of each branch of M there is a new branch
/// with a new leaf.
struct Refined {
    tree : T,
    up : HashMap<(usize, usize), (usize, usize)>,       // (v, i) -> (new node, its branch that contains v)
    leaf : HashMap<(usize, usize, usize), usize>,       // (v, i, j) -> the new leaf in slot j; mode inf: i = 0, j = 0 left, 1 right
    twin : HashMap<(usize, usize), usize>,              // (branch, 0 left / 1 right) -> new branch
    top : HashMap<(usize, usize), usize>,               // mode k: (node, slot), mode inf: (branch, 0) -> the largest element of M there
    branches : HashMap<usize, Vec<usize>>,              // mode inf: node -> its branches in M
    root : usize,
}

fn refine(mode : Mode, m : &T, next : &mut usize) -> Refined {
    let id = |t : &T| match t { T::Leaf(v) => *v, T::Node(v, _) => *v };
    let mut r = Refined { tree : m.clone(), up : HashMap::new(), leaf : HashMap::new(), twin : HashMap::new(), top : HashMap::new(), branches : HashMap::new(), root : id(m) };
    fn go(mode : Mode, t : &T, next : &mut usize, r : &mut Refined) -> T {
        let mut fresh = || { *next += 1; *next - 1 };
        let (v, mut cur) = match t {
            T::Leaf(v) => (*v, T::Leaf(*v)),
            T::Node(v, ch) => {
                let mut out = Vec::new();
                for (b, s, c) in ch {
                    let w = match c { T::Leaf(w) => *w, T::Node(w, _) => *w };
                    r.top.insert(if mode == Mode::Inf { (*b, 0) } else { (*v, *s) }, w);
                    if mode == Mode::Inf {
                        r.branches.entry(*v).or_default().push(*b);
                        let (l, lb, rr, rb) = (fresh(), fresh(), fresh(), fresh());
                        r.twin.insert((*b, 0), lb);
                        r.twin.insert((*b, 1), rb);
                        out.push((lb, 0, T::Leaf(l)));
                        out.push((*b, 0, T::Leaf(usize::MAX)));
                        out.push((rb, 0, T::Leaf(rr)));
                    } else { out.push((*b, *s, T::Leaf(usize::MAX))); }
                }
                for (b, _, c) in ch { let c = go(mode, c, next, r); out.iter_mut().find(|x| x.0 == *b).unwrap().2 = c; }
                (*v, T::Node(*v, out))
            }
        };
        let mut fresh = || { *next += 1; *next - 1 };
        match mode {
            Mode::K(k) => for i in 0..k {
                let (w, mid) = (fresh(), fresh());
                r.up.insert((v, i), (w, mid));
                let mut ch = Vec::new();
                for j in 0..k { if j != i { let l = fresh(); r.leaf.insert((v, i, j), l); ch.push((fresh(), j, T::Leaf(l))); } }
                ch.push((mid, i, cur));
                ch.sort_by_key(|x| x.1);
                cur = T::Node(w, ch);
            },
            Mode::Inf => {
                let (w, mid, l, lb, rr, rb) = (fresh(), fresh(), fresh(), fresh(), fresh(), fresh());
                r.up.insert((v, 0), (w, mid));
                r.leaf.insert((v, 0, 0), l);
                r.leaf.insert((v, 0, 1), rr);
                cur = T::Node(w, vec![(lb, 0, T::Leaf(l)), (mid, 0, cur), (rb, 0, T::Leaf(rr))]);
            }
        }
        cur
    }
    r.tree = go(mode, m, next, &mut r);
    r
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Kind { Leaf, Node, Branch }

/// Position data of a type of closed sets: for each position the kind and the
/// position directly above it, and the slot there.
struct Type { kind : Vec<Kind>, above : Vec<Option<usize>>, slot : Vec<usize>, pieces : Vec<Vec<usize>> }

fn describe(mode : Mode, m : &T, x : &[usize]) -> Type {
    // The chains of the elements above each element, from M itself.
    fn chains(t : &T, chain : &mut Vec<(usize, usize)>, kinds : &mut HashMap<usize, (Kind, Vec<(usize, usize)>)>) {
        match t {
            T::Leaf(v) => { kinds.insert(*v, (Kind::Leaf, chain.clone())); }
            T::Node(v, ch) => {
                kinds.insert(*v, (Kind::Node, chain.clone()));
                for (b, s, c) in ch { chain.push((*v, *s)); kinds.insert(*b, (Kind::Branch, chain.clone())); chain.push((*b, 0)); chains(c, chain, kinds); chain.pop(); chain.pop(); }
            }
        }
    }
    let mut kinds = HashMap::new();
    chains(m, &mut vec![], &mut kinds);
    let mut ty = Type { kind : vec![], above : vec![], slot : vec![], pieces : vec![] };
    for v in x {
        let (k, chain) = &kinds[v];
        ty.kind.push(k.clone());
        let a = chain.iter().rev().find(|(a, _)| x.contains(a));
        ty.above.push(a.map(|(a, _)| x.iter().position(|y| y == a).unwrap()));
        ty.slot.push(a.map_or(0, |a| a.1));
    }
    // The pieces: complements of the maximal proper closed subsets.
    let n = x.len();
    let closed : Vec<u32> = (0..1u32 << n).filter(|&s| {
        let set : Vec<usize> = (0..n).filter(|i| s >> i & 1 == 1).map(|i| x[i]).collect();
        let (_, kept) = set_closure(mode, m, &set);
        kept.len() == set.len()
    }).collect();
    let all = (1u32 << n) - 1;
    for &s in &closed { if s != all && !closed.iter().any(|&t| t != all && t != s && s & !t == 0) { ty.pieces.push((0..n).filter(|i| s >> i & 1 == 0).collect()); } }
    ty.pieces.sort();
    ty
}

/// The number of the options for the new element of a piece.
fn option_count(mode : Mode, ty : &Type, piece : &[usize]) -> usize {
    let v = piece[0];
    let empty = !ty.above.contains(&Some(v));
    match (mode, &ty.kind[v]) {
        (Mode::K(k), Kind::Leaf) => k * (k - 1),
        (Mode::K(k), _) => if empty { k } else { 1 },
        (Mode::Inf, Kind::Node) => 1,
        (Mode::Inf, _) => 2,
    }
}

/// The new elements for a piece of the copy x: as high as possible, so that
/// they depend only on the rest of x.
fn new_elements(mode : Mode, ty : &Type, x : &[usize], piece : &[usize], option : usize, r : &Refined) -> Vec<usize> {
    let v = piece[0];
    let place = match ty.above[v] { None => r.root, Some(a) => if mode == Mode::Inf { if ty.kind[a] == Kind::Branch { r.top[&(x[a], 0)] } else { usize::MAX } } else { r.top[&(x[a], ty.slot[v])] } };
    match (mode, &ty.kind[v]) {
        (Mode::K(k), Kind::Leaf) => { let (i, j) = (option / (k - 1), option % (k - 1)); let j = if j >= i { j + 1 } else { j }; vec![r.leaf[&(place, i, j)]] }
        (Mode::K(_), _) => {
            let below = (0..x.len()).find(|&w| ty.above[w] == Some(v));
            vec![r.up[&(place, below.map_or(option, |w| ty.slot[w]))].0]
        }
        (Mode::Inf, Kind::Leaf) => vec![r.leaf[&(place, 0, 1 - option)]],
        (Mode::Inf, Kind::Node) => { let (w, mid) = r.up[&(place, 0)]; if piece.len() == 2 { vec![w, mid] } else { vec![w] } }
        (Mode::Inf, Kind::Branch) => {
            // option 0: the new branch is on the right, directly before the
            // next branch of x at this node or after all branches of M.
            let n = x[ty.above[v].unwrap()];
            let all = &r.branches[&n];
            let at = |b : usize| all.iter().position(|&c| c == b).unwrap();
            let mine = at(x[v]);
            let others : Vec<usize> = (0..x.len()).filter(|&w| w != v && ty.above[w] == ty.above[v] && ty.kind[w] == Kind::Branch).map(|w| at(x[w])).collect();
            if option == 0 {
                match others.iter().filter(|&&c| c > mine).min() { Some(&c) => vec![r.twin[&(all[c], 0)]], None => vec![r.twin[&(*all.last().unwrap(), 1)]] }
            } else {
                match others.iter().filter(|&&c| c < mine).max() { Some(&c) => vec![r.twin[&(all[c], 1)]], None => vec![r.twin[&(all[0], 0)]] }
            }
        }
    }
}

/// Mode inf: let b < c be empty branches of x at one node, next to each other
/// in x, where b' is on the right of b and c' on the left of c. The order must
/// be b < b' < c' < c. Then b' cannot depend on c only and c' on b only. So
/// this function returns all pairs of new branches between b and c in the
/// correct order. All other new elements stay as they are.
fn repair(mode : Mode, ty : &Type, x : &[usize], chosen : &[usize], news : Vec<Vec<usize>>, r : &Refined) -> Vec<Vec<Vec<usize>>> {
    let mut list = vec![news];
    if mode != Mode::Inf { return list; }
    let single = |w : usize| ty.pieces.iter().position(|p| p.len() == 1 && p[0] == w && ty.kind[w] == Kind::Branch);
    for n in (0..x.len()).filter(|&n| ty.kind[n] == Kind::Node) {
        let b : Vec<usize> = (0..x.len()).filter(|&w| ty.above[w] == Some(n) && ty.kind[w] == Kind::Branch).collect();
        for pair in b.windows(2) {
            let (Some(i), Some(j)) = (single(pair[0]), single(pair[1])) else { continue };
            if chosen[i] != 0 || chosen[j] != 1 { continue; }
            let all = &r.branches[&x[n]];
            let at = |c : usize| all.iter().position(|&d| d == c).unwrap();
            let mut between = Vec::new();
            for q in at(x[pair[0]])..at(x[pair[1]]) { between.push(r.twin[&(all[q], 1)]); between.push(r.twin[&(all[q + 1], 0)]); }
            list = list.into_iter().flat_map(|l| {
                let mut out = Vec::new();
                for s in 0..between.len() { for t in s + 1..between.len() { let mut l = l.clone(); l[i] = vec![between[s]]; l[j] = vec![between[t]]; out.push(l); } }
                out
            }).collect();
        }
    }
    list
}

struct Echelon { p : i64, rows : Vec<(usize, BTreeMap<usize, i64>)> }
fn power(mut b : i64, mut e : i64, p : i64) -> i64 { let mut r = 1; b %= p; while e > 0 { if e & 1 == 1 { r = r * b % p; } b = b * b % p; e >>= 1; } r }
impl Echelon {
    fn reduce(&self, mut v : BTreeMap<usize, i64>) -> BTreeMap<usize, i64> {
        for (c, row) in &self.rows {
            let x = v.get(c).copied().unwrap_or(0);
            if x != 0 { for (k, y) in row { let e = v.entry(*k).or_insert(0); *e = (*e + (self.p - x) * y) % self.p; } v.retain(|_, y| *y != 0); }
        }
        v
    }
    fn insert(&mut self, v : BTreeMap<usize, i64>) -> bool {
        let v = self.reduce(v.into_iter().map(|(k, x)| (k, x.rem_euclid(self.p))).filter(|x| x.1 != 0).collect());
        let Some((&c, &x)) = v.iter().next() else { return false };
        let inv = power(x, self.p - 2, self.p);
        self.rows.push((c, v.into_iter().map(|(k, y)| (k, y * inv % self.p)).collect()));
        true
    }
}

/// A basis of the kernel of the matrix with the given rows on n columns.
fn kernel(rows : &[Vec<(usize, i64)>], n : usize, p : i64) -> Vec<Vec<i64>> {
    let mut a : Vec<Vec<i64>> = rows.iter().map(|r| { let mut v = vec![0; n]; for &(c, x) in r { v[c] = x.rem_euclid(p); } v }).collect();
    let mut pivots = Vec::new();
    let mut row = 0;
    for c in 0..n {
        let Some(i) = (row..a.len()).find(|&i| a[i][c] != 0) else { continue };
        a.swap(row, i);
        let inv = power(a[row][c], p - 2, p);
        for x in a[row].iter_mut() { *x = *x * inv % p; }
        let r = a[row].clone();
        for (i, other) in a.iter_mut().enumerate() { if i != row && other[c] != 0 { let x = other[c]; for (o, y) in other.iter_mut().zip(&r) { *o = (*o + (p - x) * y) % p; } } }
        pivots.push(c);
        row += 1;
    }
    (0..n).filter(|c| !pivots.contains(c)).map(|c| { let mut v = vec![0; n]; v[c] = 1; for (i, &q) in pivots.iter().enumerate() { v[q] = (p - a[i][c]) % p; } v }).collect()
}

fn run_direct(mode : Mode, d : usize, minleaves : usize, maxleaves : usize, trees : usize, sides : usize, seed : u64, leaves_only : bool) {
    for q in minleaves..=maxleaves {
        let start = Instant::now();
        let windows : Vec<T> = if trees == 0 { all_trees(mode, q) } else { let mut rng = Rng(seed + 100 * q as u64); (0..trees).map(|_| random_tree(mode, q, &mut rng)).collect() };
        let results : Vec<(usize, usize, usize, usize, usize, HashMap<String, HashSet<String>>, Vec<String>)> = windows.par_iter().enumerate().map(|(wi, m)| {
            let mut rng = Rng(seed * 7919 + wi as u64);
            let mut next = 0;
            let m = number(m, &mut next);
            let r = refine(mode, &m, &mut next);
            let mut l = Vec::new();
            leaves(&m, &mut l);
            // All copies in M of the types of closed subsets at level d.
            let mut types : BTreeMap<String, BTreeSet<Vec<usize>>> = BTreeMap::new();
            for s in subsets_of_size(&l, d.min(l.len())) {
                let (_, c) = set_closure(mode, &m, &s);
                for mask in 1u32..1 << c.len() {
                    let set : Vec<usize> = (0..c.len()).filter(|i| mask >> i & 1 == 1).map(|i| c[i]).collect();
                    let (code, kept) = set_closure(mode, &m, &set);
                    if kept.len() == set.len() { types.entry(code).or_default().insert(kept); }
                }
            }
            let (mut tests, mut nonzero, mut vectors, mut bad, mut largest) = (0, 0, 0, 0, 0);
            let mut pair_types : HashMap<String, HashSet<String>> = HashMap::new();
            let mut notes = Vec::new();
            for (code, copies) in &types {
                let copies : Vec<&Vec<usize>> = copies.iter().collect();
                let ty = describe(mode, &m, copies[0]);
                if leaves_only && !ty.kind.contains(&Kind::Leaf) { continue; }
                // The balance conditions.
                let mut classes : HashMap<(usize, Vec<usize>), Vec<(usize, i64)>> = HashMap::new();
                for (i, x) in copies.iter().enumerate() {
                    if leaves_only {
                        let own : Vec<usize> = (0..x.len()).filter(|&j| ty.kind[j] == Kind::Leaf).collect();
                        for &g in &own { classes.entry((g, own.iter().filter(|&&j| j != g).map(|&j| x[j]).collect())).or_default().push((i, 1)); }
                    } else {
                        for (g, piece) in ty.pieces.iter().enumerate() { classes.entry((g, (0..x.len()).filter(|j| !piece.contains(j)).map(|j| x[j]).collect())).or_default().push((i, 1)); }
                    }
                }
                let rows : Vec<Vec<(usize, i64)>> = classes.into_values().collect();
                let options : Vec<usize> = ty.pieces.iter().map(|p| option_count(mode, &ty, p)).collect();
                let total : usize = options.iter().product();
                let choices : Vec<usize> = if sides == 0 || total <= sides { (0..total).collect() } else { (0..sides).map(|_| rng.below(total)).collect() };
                for p in [2i64, 3, 1_000_003] {
                    let basis = kernel(&rows, copies.len(), p);
                    largest = largest.max(basis.len());
                    for &choice in &choices {
                        tests += 1;
                        if basis.is_empty() { continue; }
                        nonzero += 1;
                        let mut index : HashMap<Vec<usize>, usize> = copies.iter().enumerate().map(|(i, x)| ((*x).clone(), i)).collect();
                        let mut e = Echelon { p, rows : vec![] };
                        for x in &copies {
                            let mut c = choice;
                            let chosen : Vec<usize> = options.iter().map(|&o| { let v = c % o; c /= o; v }).collect();
                            let news : Vec<Vec<usize>> = ty.pieces.iter().zip(&chosen).map(|(piece, &v)| new_elements(mode, &ty, x, piece, v, &r)).collect();
                            for news in repair(mode, &ty, x, &chosen, news, &r) {
                                let mut vector : BTreeMap<usize, i64> = BTreeMap::new();
                                for u in 0..1u32 << ty.pieces.len() {
                                    let mut y = (*x).clone();
                                    for (j, piece) in ty.pieces.iter().enumerate() { if u >> j & 1 == 1 { for (&pos, &new) in piece.iter().zip(&news[j]) { y[pos] = new; } } }
                                    if p == 2 {
                                        let (t, kept) = set_closure(mode, &r.tree, &y);
                                        assert_eq!(&t, code, "X_U has the type of X");
                                        assert_eq!(kept, y, "X_U is closed, and the positions agree");
                                        if u + 1 == 1 << ty.pieces.len() { pair_types.entry(format!("{code} side {choice}")).or_default().insert(pair_type(mode, &r.tree, x, &y)); }
                                    }
                                    let k = index.len();
                                    let i = *index.entry(y).or_insert(k);
                                    *vector.entry(i).or_default() += if u.count_ones() % 2 == 0 { 1 } else { -1 };
                                }
                                e.insert(vector);
                            }
                        }
                        for b in &basis {
                            vectors += 1;
                            if !e.reduce(b.iter().enumerate().filter(|x| *x.1 != 0).map(|(i, &x)| (i, x)).collect()).is_empty() { bad += 1; if notes.len() < 2 { notes.push(format!("p = {p}, X = {code}, option {choice}, M = {}", set_closure(mode, &m, &l).0)); } }
                        }
                    }
                }
            }
            (tests, nonzero, vectors, bad, largest, pair_types, notes)
        }).collect();
        let mut pairs : HashMap<String, HashSet<String>> = HashMap::new();
        for r in &results { for (k, v) in &r.5 { pairs.entry(k.clone()).or_default().extend(v.iter().cloned()); } }
        println!("windows M with {q} leaves: {} ({}), level {d}{}: {} tests (M, X, sides, p), {} with a non-zero balanced vector, {} balanced basis vectors, {} outside the span; largest balanced space {}; pairs (X, sides) {}, each with one type of (X, X'): {}; {:.1} s",
            windows.len(), if trees == 0 { "all".to_string() } else { format!("random, seed {seed}") }, if leaves_only { ", CONTROL balance at leaves only" } else { "" },
            results.iter().map(|r| r.0).sum::<usize>(), results.iter().map(|r| r.1).sum::<usize>(), results.iter().map(|r| r.2).sum::<usize>(), results.iter().map(|r| r.3).sum::<usize>(),
            results.iter().map(|r| r.4).max().unwrap_or(0), pairs.len(), pairs.values().all(|s| s.len() == 1), start.elapsed().as_secs_f64());
        for n in results.iter().flat_map(|r| &r.6).take(5) { println!("   {n}"); }
    }
}

fn main() {
    rayon::ThreadPoolBuilder::new().num_threads(std::env::var("THREADS").ok().and_then(|s| s.parse().ok()).unwrap_or(4)).build_global().unwrap();
    let args : Vec<String> = std::env::args().skip(1).collect();
    let mode = match args.first().map(|s| s.as_str()) { Some("inf") => Mode::Inf, Some(s) if s.starts_with('k') => Mode::K(s[1..].parse().unwrap()), _ => panic!("k3, k4, ... or inf") };
    let num = |i : usize, default : usize| args.get(i).map_or(default, |s| s.parse().unwrap());
    match args.get(1).map(|s| s.as_str()) {
        Some("count") => run_count(mode, num(2, 2)),
        Some("classes") => run_classes(mode, num(2, 2), num(3, 10), num(4, 20), num(5, 1) as u64, args.get(6).map_or("", |s| s.as_str())),
        Some("direct") => run_direct(mode, num(2, 3), num(3, 4), num(4, 5), num(5, 0), num(6, 0), num(7, 1) as u64, num(8, 0) == 1),
        _ => panic!("unknown command"),
    }
}
