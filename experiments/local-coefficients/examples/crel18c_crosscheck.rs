//! Second implementation for `proof/18c-crel-computations.md`. It shares no
//! code with `crel18c_tests.rs`: it works with subsets of one large finite
//! tree with parent pointers, and it never enumerates joint types by merging.
//!
//! ```text
//! cargo run --release --example crel18c_crosscheck -- count D
//! cargo run --release --example crel18c_crosscheck -- classes D LEAVES TREES SEED
//! cargo run --release --example crel18c_crosscheck -- direct K MAXSIZE SEED SAMPLES LEAVES LEAFONLY
//! ```
//!
//! `count`: the number of the orbitals of the d-sets, by brute force over all
//! full binary trees with at most 2d leaves.
//! `classes`: for each orbital i, the connected components of the graph of i
//! on the d-sets of a random finite tree. Two d-sets in one component are in
//! the relation that i generates. The program collects the orbitals that occur
//! inside the components, and compares them with the relation "same X'".
//! `direct`: for a finite closed set M and a refinement M' of M, it checks that
//! every balanced vector on the copies of X inside M is a combination of cogs
//! inside M'.

use std::collections::{BTreeMap, BTreeSet, HashMap};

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
    fn below(&mut self, n : usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// A finite closed subset of T: parent, side below the parent, depth.
#[derive(Clone, Default)]
struct Tree {
    parent : Vec<usize>,
    side : Vec<u8>,
    leaf : Vec<bool>,
    /// anc[v] = the list of (ancestor, side of v at the ancestor), from v up.
    anc : Vec<Vec<(usize, u8)>>,
}

const NONE : usize = usize::MAX;

impl Tree {
    fn add(&mut self, parent : usize, side : u8, leaf : bool) -> usize {
        self.parent.push(parent);
        self.side.push(side);
        self.leaf.push(leaf);
        self.parent.len() - 1
    }
    fn finish(&mut self) {
        self.anc = (0..self.parent.len()).map(|v| {
            let mut list = Vec::new();
            let mut w = v;
            while self.parent[w] != NONE {
                list.push((self.parent[w], self.side[w]));
                w = self.parent[w];
            }
            list
        }).collect();
    }
    fn len(&self) -> usize {
        self.parent.len()
    }
    /// The side of b on which a lies, if a is strictly below b.
    fn below(&self, a : usize, b : usize) -> Option<u8> {
        self.anc[a].iter().find(|x| x.0 == b).map(|x| x.1)
    }
    fn meet(&self, a : usize, b : usize) -> usize {
        if a == b || self.below(b, a).is_some() { return a; }
        if self.below(a, b).is_some() { return b; }
        self.anc[a].iter().find(|x| self.below(b, x.0).is_some()).unwrap().0
    }
    fn relation(&self, a : usize, b : usize) -> u8 {
        // 0 equal, 1/2 a below b on the left/right, 3/4 b below a, 5/6 incomparable, a left/right of b
        if a == b { return 0; }
        if let Some(s) = self.below(a, b) { return 1 + s; }
        if let Some(s) = self.below(b, a) { return 3 + s; }
        let m = self.meet(a, b);
        5 + self.below(a, m).unwrap()
    }
    fn full(rng : &mut Rng, n : usize) -> Tree {
        fn build(t : &mut Tree, rng : &mut Rng, n : usize, parent : usize, side : u8) {
            let v = t.add(parent, side, n == 1);
            if n > 1 {
                let a = 1 + rng.below(n - 1);
                build(t, rng, a, v, 0);
                build(t, rng, n - a, v, 1);
            }
        }
        let mut t = Tree::default();
        build(&mut t, rng, n, NONE, 0);
        t.finish();
        t
    }
    /// The leaves from left to right.
    fn leaves(&self) -> Vec<usize> {
        let mut l : Vec<usize> = (0..self.len()).filter(|&v| self.leaf[v]).collect();
        l.sort_by(|&a, &b| if self.relation(a, b) == 5 { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater });
        l
    }
    /// The type of a sequence of elements: the relations of all pairs, the
    /// kinds, and the relations of all pairs with all meets of pairs.
    fn signature(&self, seq : &[usize]) -> Vec<u8> {
        let mut out : Vec<u8> = seq.iter().map(|&v| self.leaf[v] as u8).collect();
        let mut all = seq.to_vec();
        for (i, &a) in seq.iter().enumerate() {
            for &b in &seq[..i] { all.push(self.meet(a, b)); }
        }
        for (i, &a) in all.iter().enumerate() {
            for &b in &all[..i] { out.push(self.relation(a, b)); }
        }
        out
    }
}

fn all_full(n : usize) -> Vec<Vec<(usize, u8, bool)>> {
    // Lists of (parent, side, leaf), root first.
    if n == 1 { return vec![vec![(NONE, 0, true)]]; }
    let mut out = Vec::new();
    for a in 1..n {
        for l in all_full(a) {
            for r in all_full(n - a) {
                let mut t = vec![(NONE, 0, false)];
                for (part, side) in [(&l, 0u8), (&r, 1u8)] {
                    let base = t.len();
                    for &(p, s, f) in part { t.push(if p == NONE { (0, side, f) } else { (p + base, s, f) }); }
                }
                out.push(t);
            }
        }
    }
    out
}

fn to_tree(list : &[(usize, u8, bool)]) -> Tree {
    let mut t = Tree::default();
    for &(p, s, f) in list { t.add(p, s, f); }
    t.finish();
    t
}

fn combinations(n : usize, k : usize) -> Vec<Vec<usize>> {
    (0u32..1 << n).filter(|m| m.count_ones() as usize == k).map(|m| (0..n).filter(|i| m >> i & 1 == 1).collect()).collect()
}

fn run_count(d : usize) {
    let shapes : Vec<Vec<u8>> = all_full(d).iter().map(|l| { let t = to_tree(l); t.signature(&t.leaves()) }).collect();
    let mut counts = vec![0usize; shapes.len()];
    let mut distinct : BTreeSet<Vec<u8>> = BTreeSet::new();
    for n in d..=2 * d {
        for l in all_full(n) {
            let t = to_tree(&l);
            let leaves = t.leaves();
            let sets : Vec<(Vec<usize>, Vec<u8>, u32)> = combinations(n, d).into_iter().map(|c| {
                let s : Vec<usize> = c.iter().map(|&i| leaves[i]).collect();
                let sig = t.signature(&s);
                (s, sig, c.iter().fold(0, |m, &i| m | 1 << i))
            }).collect();
            for a in &sets {
                for b in &sets {
                    if a.2 | b.2 != (1 << n) - 1 || a.1 != b.1 { continue; }
                    let k = shapes.iter().position(|s| *s == a.1).unwrap();
                    counts[k] += 1;
                    let mut seq = a.0.clone();
                    seq.extend(&b.0);
                    assert!(distinct.insert(t.signature(&seq)), "two different pairs with one signature");
                }
            }
        }
    }
    println!("d = {d}: numbers of orbitals by type of d-set: {counts:?}");
}

fn find(p : &mut Vec<usize>, x : usize) -> usize {
    let mut r = x;
    while p[r] != r { r = p[r]; }
    let mut y = x;
    while p[y] != r { let z = p[y]; p[y] = r; y = z; }
    r
}

fn run_classes(d : usize, leaves : usize, trees : usize, seed : u64) {
    let mut rng = Rng(seed);
    for l in all_full(d) {
        let start = std::time::Instant::now();
        let shape = { let t = to_tree(&l); t.signature(&t.leaves()) };
        let mut index : HashMap<Vec<u8>, usize> = HashMap::new();
        let mut agree : Vec<u32> = Vec::new();
        let mut reached : Vec<BTreeSet<usize>> = Vec::new();
        let mut stored : Vec<(usize, Vec<usize>)> = Vec::new();
        for _ in 0..trees {
            let t = Tree::full(&mut rng, leaves);
            let order = t.leaves();
            // The d-sets with their closures as lists in a fixed order: the
            // leaves, then the meets of the pairs without repetition.
            let sets : Vec<(Vec<usize>, Vec<usize>)> = combinations(leaves, d).into_iter().map(|c| c.iter().map(|&i| order[i]).collect::<Vec<usize>>())
                .filter(|s| t.signature(s) == shape)
                .map(|s| {
                    let mut c = s.clone();
                    for i in 0..d { for j in 0..i { let m = t.meet(s[i], s[j]); if !c.contains(&m) { c.push(m); } } }
                    (s, c)
                }).collect();
            let n = sets.len();
            let mut edges : BTreeMap<usize, Vec<(usize, usize)>> = BTreeMap::new();
            let mut typ = vec![0usize; n * n];
            for a in 0..n {
                for b in 0..n {
                    let mut seq = sets[a].0.clone();
                    seq.extend(&sets[b].0);
                    let sig = t.signature(&seq);
                    let next = index.len();
                    let k = *index.entry(sig).or_insert(next);
                    if k == next {
                        agree.push((0..sets[a].1.len()).filter(|&i| sets[a].1[i] == sets[b].1[i]).fold(0, |m, i| m | 1 << i));
                        reached.push(BTreeSet::new());
                    }
                    typ[a * n + b] = k;
                    edges.entry(k).or_default().push((a, b));
                }
            }
            for &k in edges.keys() { reached[k].insert(k); }
            stored.push((n, typ));
        }
        // Rounds: if the relation generated by i contains all orbitals in
        // reached[i], then it contains every orbital that occurs inside a
        // component of the graph of these orbitals.
        let mut rounds = 0;
        loop {
            rounds += 1;
            let mut changed = false;
            for i in 0..index.len() {
                for (n, typ) in &stored {
                    let n = *n;
                    let mut p : Vec<usize> = (0..n).collect();
                    for a in 0..n { for b in 0..n { if reached[i].contains(&typ[a * n + b]) {
                        let (x, y) = (find(&mut p, a), find(&mut p, b));
                        p[x] = y;
                    } } }
                    let roots : Vec<usize> = (0..n).map(|x| find(&mut p, x)).collect();
                    for a in 0..n { for b in 0..n { if roots[a] == roots[b] && reached[i].insert(typ[a * n + b]) { changed = true; } } }
                }
            }
            if !changed || rounds == 6 { break; }
        }
        let count = index.len();
        let mut complete = 0;
        let mut beyond = 0;
        for i in 0..count {
            let same : BTreeSet<usize> = (0..count).filter(|&j| agree[j] & agree[i] == agree[i]).collect();
            if reached[i] == same { complete += 1; }
            if !reached[i].is_subset(&same) { beyond += 1; }
        }
        let distinct : BTreeSet<u32> = agree.iter().copied().collect();
        println!("d = {d}, type {:?}, {trees} random trees with {leaves} leaves, seed {seed}: {count} orbitals found; {complete} of them generate all of \"same X'\" already inside the trees ({rounds} rounds); {beyond} leave \"same X'\"; {} agreement sets; {:.1} s",
            l.iter().map(|x| if x.2 { 'l' } else { 'n' }).collect::<String>(), distinct.len(), start.elapsed().as_secs_f64());
    }
}

// ---------------------------------------------------------------- direct test of the spanning claim

struct Mod {
    p : i64,
    rows : HashMap<usize, Vec<i64>>,
    order : Vec<usize>,
}
impl Mod {
    fn reduce(&self, v : &mut [i64]) -> Option<usize> {
        for &c in &self.order {
            if v[c] != 0 {
                let x = v[c];
                for (a, b) in v.iter_mut().zip(&self.rows[&c]) { *a = (*a + (self.p - x) * b) % self.p; }
            }
        }
        v.iter().position(|&x| x != 0)
    }
    fn insert(&mut self, mut v : Vec<i64>) -> bool {
        let Some(c) = self.reduce(&mut v) else { return false; };
        let (mut inv, mut e, mut b) = (1i64, self.p - 2, v[c]);
        while e > 0 { if e & 1 == 1 { inv = inv * b % self.p; } b = b * b % self.p; e >>= 1; }
        for a in v.iter_mut() { *a = *a * inv % self.p; }
        self.rows.insert(c, v);
        self.order.push(c);
        true
    }
}

/// A basis of the solutions of the homogeneous system with the given rows.
fn kernel(rows : &[Vec<i64>], n : usize, p : i64) -> Vec<Vec<i64>> {
    let mut m = Mod { p, rows : HashMap::new(), order : vec![] };
    for r in rows { m.insert(r.clone()); }
    let pivots : BTreeSet<usize> = m.order.iter().copied().collect();
    (0..n).filter(|c| !pivots.contains(c)).map(|c| {
        let mut v = vec![0i64; n];
        v[c] = 1;
        for &q in m.order.iter().rev() {
            let r = &m.rows[&q];
            let s : i64 = (0..n).filter(|&k| k != q).fold(0, |s, k| (s + r[k] * v[k]) % p);
            v[q] = (p - s) % p;
        }
        v
    }).collect()
}

/// All closed subsets of the tree with the signature `sig`, as sequences in the
/// order of the model sequence.
fn copies(t : &Tree, sig : &dyn Fn(&[usize]) -> bool, k : usize, inside : &[usize]) -> Vec<Vec<usize>> {
    fn go(t : &Tree, sig : &dyn Fn(&[usize]) -> bool, k : usize, inside : &[usize], cur : &mut Vec<usize>, out : &mut Vec<Vec<usize>>) {
        if cur.len() == k { out.push(cur.clone()); return; }
        for &v in inside {
            cur.push(v);
            if sig(cur) { go(t, sig, k, inside, cur, out); }
            cur.pop();
        }
    }
    let mut out = Vec::new();
    go(t, sig, k, inside, &mut Vec::new(), &mut out);
    out
}

fn random_closed(rng : &mut Rng, n : usize) -> Tree {
    // A random closed set: a tree in which a node has 0, 1 or 2 children.
    fn build(t : &mut Tree, rng : &mut Rng, n : usize, parent : usize, side : u8) {
        if n == 0 { return; }
        let leaf = n == 1 && rng.below(3) > 0;
        let v = t.add(parent, side, leaf);
        if n > 1 {
            let a = rng.below(n);
            build(t, rng, a, v, 0);
            build(t, rng, n - 1 - a, v, 1);
        }
    }
    let mut t = Tree::default();
    build(&mut t, rng, n, NONE, 0);
    t.finish();
    t
}

/// M' : above every vertex v of M, k new nodes with v on alternating sides and
/// a new leaf on the other side; below every empty side of a node of M a leaf.
fn refine(m : &Tree, k : usize) -> (Tree, Vec<usize>) {
    let mut t = Tree::default();
    let mut image = vec![NONE; m.len()];
    // The vertices of M are in preorder, so parents come first.
    for v in 0..m.len() {
        let (mut p, mut s) = if m.parent[v] == NONE { (NONE, 0) } else { (image[m.parent[v]], m.side[v]) };
        for i in 0..k {
            let w = t.add(p, s, false);
            let side = (i % 2) as u8;
            t.add(w, 1 - side, true);
            p = w;
            s = side;
        }
        image[v] = t.add(p, s, m.leaf[v]);
    }
    for v in 0..m.len() {
        if m.leaf[v] { continue; }
        for s in 0..2u8 {
            if !(0..m.len()).any(|c| m.parent[c] == v && m.side[c] == s) { t.add(image[v], s, true); }
        }
    }
    t.finish();
    (t, image)
}

fn run_direct(k : usize, maxsize : usize, seed : u64, samples : usize, leaves : usize, leaf_only : bool) {
    // The models X: the closed subsets of the closures of three leaves.
    let mut models : BTreeMap<Vec<u8>, (Tree, Vec<usize>)> = BTreeMap::new();
    for l in all_full(3) {
        let t = to_tree(&l);
        for m in 1u32..1 << t.len() {
            let set : Vec<usize> = (0..t.len()).filter(|v| m >> v & 1 == 1).collect();
            if set.iter().all(|&a| set.iter().all(|&b| set.contains(&t.meet(a, b)))) {
                models.entry(t.signature(&set)).or_insert_with(|| (t.clone(), set));
            }
        }
    }
    println!("{} non-empty types X", models.len());
    let mut rng = Rng(seed);
    let mut windows : Vec<Tree> = all_full(leaves).iter().map(|l| to_tree(l)).collect();
    let full = windows.len();
    for _ in 0..samples { let n = 3 + rng.below(maxsize - 2); windows.push(random_closed(&mut rng, n)); }
    let start = std::time::Instant::now();
    let results : Vec<(usize, usize, usize, String)> = std::thread::scope(|scope| {
        let models = &models;
        let windows = &windows;
        let handles : Vec<_> = (0..6).map(|th| scope.spawn(move || {
            let mut out = Vec::new();
            for (wi, m) in windows.iter().enumerate() {
                if wi % 6 != th { continue; }
                let (t, image) = refine(m, k);
                let everything : Vec<usize> = (0..t.len()).collect();
                for (model, set) in models.values() {
                    // The control applies to the closures of sets of leaves.
                    if leaf_only && !set.iter().all(|&v| model.leaf[v] || set.iter().any(|&a| set.iter().any(|&b| model.leaf[a] && model.leaf[b] && a != b && model.meet(a, b) == v))) { continue; }
                    let prefix : Vec<Vec<u8>> = (0..=set.len()).map(|i| model.signature(&set[..i])).collect();
                    let sig = |s : &[usize]| t.signature(s) == prefix[s.len()];
                    let cols = copies(&t, &sig, set.len(), &everything);
                    let index : HashMap<&[usize], usize> = cols.iter().enumerate().map(|(i, c)| (&c[..], i)).collect();
                    let n = set.len();
                    // The generators of X and their parents in X.
                    let below = |a : usize, b : usize| model.below(set[a], set[b]);
                    let mut gens : Vec<(usize, Option<usize>, Option<u8>)> = Vec::new();
                    for g in 0..n {
                        let sides : BTreeSet<u8> = (0..n).filter_map(|h| below(h, g)).collect();
                        if sides.len() == 2 { continue; }
                        let parent = (0..n).filter(|&h| below(g, h).is_some()).max_by_key(|&h| (0..n).filter(|&j| below(h, j).is_some()).count());
                        gens.push((g, parent, sides.first().copied()));
                    }
                    let inside : Vec<usize> = image.clone();
                    let small : Vec<usize> = (0..cols.len()).filter(|&i| cols[i].iter().all(|v| inside.contains(v))).collect();
                    for p in [2i64, 3, 1_000_003] {
                        // The balanced vectors on the copies inside M.
                        let mut rows : Vec<Vec<i64>> = Vec::new();
                        for &(g, _, _) in &gens {
                            let mut classes : BTreeMap<Vec<usize>, Vec<i64>> = BTreeMap::new();
                            for (j, &i) in small.iter().enumerate() {
                                let mut face = cols[i].clone();
                                face.remove(g);
                                if leaf_only { face.retain(|&v| t.leaf[v]); }
                                classes.entry(face).or_insert_with(|| vec![0; small.len()])[j] = 1;
                            }
                            rows.extend(classes.into_values());
                        }
                        let balanced = kernel(&rows, small.len(), p);
                        if balanced.is_empty() { out.push((small.len(), 0, cols.len(), String::new())); continue; }
                        // The cogs inside M' with the side 0 (g on the left).
                        let mut span = Mod { p, rows : HashMap::new(), order : vec![] };
                        let mut cogs = 0;
                        for x in &cols {
                            let options : Vec<Vec<usize>> = gens.iter().map(|&(g, parent, side)| {
                                everything.iter().copied().filter(|&v| {
                                    if v == x[g] || t.leaf[v] != t.leaf[x[g]] { return false; }
                                    let w = if t.leaf[v] { t.meet(v, x[g]) } else { v };
                                    // w is strictly above g, strictly below the parent.
                                    let Some(s) = t.below(x[g], w) else { return false; };
                                    if s != side.unwrap_or(0) { return false; }
                                    parent.is_none_or(|a| t.below(w, x[a]).is_some())
                                }).collect()
                            }).collect();
                            let total : usize = options.iter().map(|o| o.len()).product();
                            for code in 0..total {
                                let mut c = code;
                                let mut new = Vec::new();
                                for o in &options { new.push(o[c % o.len()]); c /= o.len(); }
                                let mut row = vec![0i64; cols.len()];
                                for u in 0..1u32 << gens.len() {
                                    let mut y = x.clone();
                                    for (i, &(g, _, _)) in gens.iter().enumerate() { if u >> i & 1 == 1 { y[g] = new[i]; } }
                                    let i = index[&y[..]];
                                    row[i] = (row[i] + if u.count_ones() % 2 == 0 { 1 } else { p - 1 }) % p;
                                }
                                cogs += 1;
                                span.insert(row);
                            }
                        }
                        let mut missing = 0;
                        for b in &balanced {
                            let mut v = vec![0i64; cols.len()];
                            for (j, &i) in small.iter().enumerate() { v[i] = b[j]; }
                            if span.reduce(&mut v).is_some() { missing += 1; }
                        }
                        let note = if missing > 0 { format!("M = {:?}, X = {:?}, p = {p}: {missing} of {} balanced basis vectors are not in the span of {cogs} cogs in M' (no conclusion, or a larger M' is necessary)", (&m.parent, &m.side, &m.leaf), set, balanced.len()) } else { String::new() };
                        out.push((small.len(), balanced.len(), cols.len(), note));
                    }
                }
            }
            out
        })).collect();
        handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let missing : Vec<&(usize, usize, usize, String)> = results.iter().filter(|r| !r.3.is_empty()).collect();
    println!("{}{} windows M ({full} full trees with {leaves} leaves, {samples} random closed sets with 3 to {maxsize} elements, seed {seed}), refinement k = {k}: {} instances (M, X, p), {} with a non-zero balanced vector (dimension up to {}), up to {} copies of X in M'; {} instances with a balanced vector outside the span inside M'; {:.1} s",
        if leaf_only { "CONTROL (balance conditions at sets of leaves only): " } else { "" }, windows.len(), results.len(), results.iter().filter(|r| r.1 > 0).count(), results.iter().map(|r| r.1).max().unwrap(), results.iter().map(|r| r.2).max().unwrap(), missing.len(), start.elapsed().as_secs_f64());
    for r in missing.iter().take(8) { println!("   {}", r.3); }
}

fn main() {
    let args : Vec<String> = std::env::args().skip(1).collect();
    let num = |i : usize, default : usize| args.get(i).map_or(default, |s| s.parse().expect("a number"));
    match args.first().map(|s| s.as_str()) {
        Some("count") => run_count(num(1, 3)),
        Some("classes") => run_classes(num(1, 3), num(2, 12), num(3, 5), num(4, 1) as u64),
        Some("direct") => run_direct(num(1, 2), num(2, 6), num(3, 1) as u64, num(4, 20), num(5, 4), num(6, 0) == 1),
        _ => println!("commands: count D | classes D LEAVES TREES SEED | direct K MAXSIZE SEED SAMPLES LEAVES LEAFONLY(0/1)"),
    }
}
