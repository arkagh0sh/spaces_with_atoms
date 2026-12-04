//! Independent check of Lemma 8.1 (1) and Proposition 7.1 (1) of
//! `proof/11c-imaginaries-reconstruction.md`: the invariant equivalence
//! relations on the orbits of increasing pairs of (Q, E, <) with infinitely
//! many dense classes, and of the convexly ordered equivalence relation
//! (Q^2, E, <_lex).
//!
//! This program does not use the library of the crate. A structure on
//! labelled points is a weak order on the labels (equal rank = equal point)
//! together with an equivalence relation on the ranks. The age of
//! (Q, E, <) with n = omega is the class of all finite structures with a
//! linear order and an equivalence relation; the age of (Q^2, E, <_lex) is
//! the subclass in which the classes are convex. Both structures are
//! homogeneous, so an orbit of tuples is a type, and an orbital (an orbit of
//! pairs of tuples) is a type of the concatenated tuple. The composition of
//! two orbitals is read off from all structures on three tuples.
//!
//! Run: `cargo run --release --example check11c_relations` (Part 1: the
//! invariant equivalence relations), and
//! `PART2=1 cargo run --release --example check11c_relations` (Part 2: the
//! G-maps from the orbits of pairs to the quotients, the sets J_2(I), the
//! groups H of bijective G-maps, the types and the order on the types).

use std::collections::{BTreeSet, HashMap};

/// A structure on labels 0..n: rank of each label and class of each label.
/// Normal form: ranks are 0..k without gaps; classes are numbered in the
/// order of the first occurrence along the ranks.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
struct Config {
    rank : Vec<u8>,
    class : Vec<u8>,
}

fn normalize(rank : &[u8], class : &[u8]) -> Config {
    let n = rank.len();
    let mut ranks : Vec<u8> = rank.to_vec();
    ranks.sort();
    ranks.dedup();
    let r : Vec<u8> = rank.iter().map(|x| ranks.iter().position(|y| y == x).unwrap() as u8).collect();
    // order labels by rank, then number classes by first occurrence
    let mut order : Vec<usize> = (0..n).collect();
    order.sort_by_key(|&i| r[i]);
    let mut map : HashMap<u8, u8> = HashMap::new();
    for &i in &order {
        let next = map.len() as u8;
        map.entry(class[i]).or_insert(next);
    }
    let c : Vec<u8> = class.iter().map(|x| map[x]).collect();
    Config { rank : r, class : c }
}

/// All weak orders on n labels (as rank vectors with ranks 0..k).
fn weak_orders(n : usize) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut cur = vec![0u8; n];
    fn rec(i : usize, n : usize, cur : &mut Vec<u8>, out : &mut Vec<Vec<u8>>) {
        if i == n {
            let mut ranks : Vec<u8> = cur.clone();
            ranks.sort();
            ranks.dedup();
            if ranks.iter().enumerate().all(|(j, &x)| j as u8 == x) {
                out.push(cur.clone());
            }
            return;
        }
        for v in 0..n as u8 {
            cur[i] = v;
            rec(i + 1, n, cur, out);
        }
    }
    rec(0, n, &mut cur, &mut out);
    out
}

/// All set partitions of 0..k as restricted growth strings.
fn partitions(k : usize) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut cur = vec![0u8; k];
    fn rec(i : usize, k : usize, mx : u8, cur : &mut Vec<u8>, out : &mut Vec<Vec<u8>>) {
        if i == k {
            out.push(cur.clone());
            return;
        }
        for v in 0..=mx + 1 {
            if i == 0 && v > 0 {
                break;
            }
            cur[i] = v;
            let nmx = if i == 0 { 0 } else { mx.max(v) };
            rec(i + 1, k, nmx, cur, out);
        }
    }
    if k == 0 {
        out.push(Vec::new());
    } else {
        rec(0, k, 0, &mut cur, &mut out);
    }
    out
}

/// All structures on n labels in the age (convex = classes convex).
fn structures(n : usize, convex : bool) -> Vec<Config> {
    let mut out = Vec::new();
    for w in weak_orders(n) {
        let k = *w.iter().max().unwrap() as usize + 1;
        for p in partitions(k) {
            // p[b] = class of rank b
            if convex {
                // classes along the ranks must form contiguous runs
                let mut ok = true;
                let mut seen : BTreeSet<u8> = BTreeSet::new();
                let mut last = 255u8;
                for &c in &p {
                    if c != last {
                        if seen.contains(&c) {
                            ok = false;
                            break;
                        }
                        seen.insert(c);
                        last = c;
                    }
                }
                if !ok {
                    continue;
                }
            }
            let class : Vec<u8> = w.iter().map(|&r| p[r as usize]).collect();
            out.push(normalize(&w, &class));
        }
    }
    out.sort();
    out.dedup();
    out
}

fn restrict(c : &Config, labels : &[usize]) -> Config {
    let r : Vec<u8> = labels.iter().map(|&i| c.rank[i]).collect();
    let cl : Vec<u8> = labels.iter().map(|&i| c.class[i]).collect();
    normalize(&r, &cl)
}

/// The orbit of tuples: m labels, a predicate on the structure of a tuple.
struct Orbit {
    m : usize,
    name : &'static str,
    member : fn(&Config, &[usize]) -> bool,
}

fn increasing(c : &Config, t : &[usize]) -> bool {
    t.windows(2).all(|w| c.rank[w[0]] < c.rank[w[1]])
}

fn point(c : &Config, t : &[usize]) -> bool {
    increasing(c, t)
}

fn pair_n(c : &Config, t : &[usize]) -> bool {
    increasing(c, t) && c.class[t[0]] != c.class[t[1]]
}

fn pair_e(c : &Config, t : &[usize]) -> bool {
    increasing(c, t) && c.class[t[0]] == c.class[t[1]]
}

struct Orbitals {
    list : Vec<Config>,
    index : HashMap<Config, usize>,
    comp : Vec<Vec<BTreeSet<usize>>>,
    inv : Vec<usize>,
    diag : usize,
}

fn orbitals(orbit : &Orbit, convex : bool) -> Orbitals {
    let m = orbit.m;
    let a : Vec<usize> = (0..m).collect();
    let b : Vec<usize> = (m..2 * m).collect();
    let mut list : Vec<Config> = Vec::new();
    for c in structures(2 * m, convex) {
        if (orbit.member)(&c, &a) && (orbit.member)(&c, &b) {
            list.push(c);
        }
    }
    list.sort();
    list.dedup();
    let index : HashMap<Config, usize> = list.iter().cloned().enumerate().map(|(i, c)| (c, i)).collect();
    // inverse
    let swap : Vec<usize> = b.iter().chain(a.iter()).cloned().collect();
    let inv : Vec<usize> = list.iter().map(|c| index[&restrict(c, &swap)]).collect();
    let diag = (0..list.len())
        .find(|&i| (0..m).all(|j| list[i].rank[j] == list[i].rank[m + j]))
        .unwrap();
    // composition from structures on three tuples
    let cc : Vec<usize> = (2 * m..3 * m).collect();
    let mut comp = vec![vec![BTreeSet::new(); list.len()]; list.len()];
    for c in structures(3 * m, convex) {
        if !((orbit.member)(&c, &a) && (orbit.member)(&c, &b) && (orbit.member)(&c, &cc)) {
            continue;
        }
        let ab : Vec<usize> = a.iter().chain(b.iter()).cloned().collect();
        let bc : Vec<usize> = b.iter().chain(cc.iter()).cloned().collect();
        let ac : Vec<usize> = a.iter().chain(cc.iter()).cloned().collect();
        let t1 = index[&restrict(&c, &ab)];
        let t2 = index[&restrict(&c, &bc)];
        let t3 = index[&restrict(&c, &ac)];
        comp[t1][t2].insert(t3);
    }
    Orbitals { list, index, comp, inv, diag }
}

fn closure(o : &Orbitals, gens : &BTreeSet<usize>) -> BTreeSet<usize> {
    let mut s : BTreeSet<usize> = gens.clone();
    s.insert(o.diag);
    loop {
        let mut add : BTreeSet<usize> = BTreeSet::new();
        for &x in &s {
            add.insert(o.inv[x]);
            for &y in &s {
                for &z in &o.comp[x][y] {
                    add.insert(z);
                }
            }
        }
        let before = s.len();
        s.extend(add);
        if s.len() == before {
            return s;
        }
    }
}

fn all_relations(o : &Orbitals) -> Vec<BTreeSet<usize>> {
    let mut rels : BTreeSet<BTreeSet<usize>> = BTreeSet::new();
    for i in 0..o.list.len() {
        rels.insert(closure(o, &[i].into_iter().collect()));
    }
    loop {
        let cur : Vec<BTreeSet<usize>> = rels.iter().cloned().collect();
        let mut new = false;
        for x in &cur {
            for y in &cur {
                let u : BTreeSet<usize> = x.union(y).cloned().collect();
                let c = closure(o, &u);
                if rels.insert(c) {
                    new = true;
                }
            }
        }
        if !new {
            break;
        }
    }
    let mut v : Vec<BTreeSet<usize>> = rels.into_iter().collect();
    v.sort_by_key(|s| s.len());
    v
}

/// Check that a set of orbitals is an equivalence relation (sanity check).
fn is_equivalence(o : &Orbitals, s : &BTreeSet<usize>) -> bool {
    if !s.contains(&o.diag) {
        return false;
    }
    for &x in s {
        if !s.contains(&o.inv[x]) {
            return false;
        }
        for &y in s {
            if !o.comp[x][y].is_subset(s) {
                return false;
            }
        }
    }
    true
}

type Named = (&'static str, fn(&Config, usize) -> bool);

// Named relations; the first tuple has labels 0..m, the second m..2m.
fn same(c : &Config, i : usize, j : usize) -> bool {
    c.rank[i] == c.rank[j]
}
fn ecl(c : &Config, i : usize, j : usize) -> bool {
    c.class[i] == c.class[j]
}

fn names_pairs() -> Vec<Named> {
    vec![
        ("equality", |c, _| same(c, 0, 2) && same(c, 1, 3)),
        ("a1", |c, _| same(c, 0, 2)),
        ("a2", |c, _| same(c, 1, 3)),
        ("(a1,[a2])", |c, _| same(c, 0, 2) && ecl(c, 1, 3)),
        ("([a1],a2)", |c, _| ecl(c, 0, 2) && same(c, 1, 3)),
        ("([a1],[a2])", |c, _| ecl(c, 0, 2) && ecl(c, 1, 3)),
        ("{[a1],[a2]}", |c, _| (ecl(c, 0, 2) && ecl(c, 1, 3)) || (ecl(c, 0, 3) && ecl(c, 1, 2))),
        ("[a1]", |c, _| ecl(c, 0, 2)),
        ("[a2]", |c, _| ecl(c, 1, 3)),
        ("class", |c, _| ecl(c, 0, 2)),
        ("everything", |_, _| true),
    ]
}

fn names_points() -> Vec<Named> {
    vec![
        ("equality", |c, _| same(c, 0, 1)),
        ("E", |c, _| ecl(c, 0, 1)),
        ("everything", |_, _| true),
    ]
}

fn report(theory : &str, convex : bool, orbit : &Orbit) {
    let o = orbitals(orbit, convex);
    let rels = all_relations(&o);
    let named = if orbit.m == 1 { names_points() } else { names_pairs() };
    let named_sets : Vec<(&str, BTreeSet<usize>)> = named
        .iter()
        .map(|(n, f)| (*n, (0..o.list.len()).filter(|&i| f(&o.list[i], 0)).collect()))
        .collect();
    println!("{} / {}: {} orbitals, {} invariant equivalence relations", theory, orbit.name, o.list.len(), rels.len());
    for r in &rels {
        assert!(is_equivalence(&o, r));
        let names : Vec<&str> = named_sets.iter().filter(|(_, s)| s == r).map(|(n, _)| *n).collect();
        println!("   {:>3} orbitals: {}", r.len(), if names.is_empty() { "UNNAMED".to_string() } else { names.join(" = ") });
    }
    let _ = &o.index;
}

fn main() {
    if std::env::var("PART2").is_ok() {
        part2("(Q, E, <), n = omega", false);
        part2("(Q^2, E, <_lex)", true);
        return;
    }
    let orbits = [
        Orbit { m : 1, name : "points", member : point },
        Orbit { m : 2, name : "O_N (pairs in two classes)", member : pair_n },
        Orbit { m : 2, name : "O_E (pairs in one class)", member : pair_e },
    ];
    // Sanity: numbers of structures on k labelled points that are pairwise
    // distinct. Expected: k! Bell(k) for all classes, k! 2^(k-1) for convex
    // classes.
    let bell = [1usize, 1, 2, 5, 15, 52];
    for k in 1..=5 {
        let fact : usize = (1..=k).product();
        let all = structures(k, false).iter().filter(|c| c.rank.iter().collect::<BTreeSet<_>>().len() == k).count();
        let convex = structures(k, true).iter().filter(|c| c.rank.iter().collect::<BTreeSet<_>>().len() == k).count();
        println!("structures on {} distinct labelled points: all {} (expected {}), convex {} (expected {})",
            k, all, fact * bell[k], convex, fact << (k - 1));
        assert_eq!(all, fact * bell[k]);
        assert_eq!(convex, fact << (k - 1));
    }
    for orbit in &orbits {
        report("(Q, E, <), n = omega", false, orbit);
    }
    for orbit in &orbits {
        report("(Q^2, E, <_lex)", true, orbit);
    }
}

// ---------------------------------------------------------------------
// Part 2: G-maps between the quotients of the orbits of pairs (d = 2).
//
// For orbits O_i, O_j of 2-sets, an orbital between them is a type of a
// concatenated tuple (c, b) with c in O_i and b in O_j. A G-map
// p : O_j -> O_i/~ is given by its graph {(c, b) : c in p(b)}, a union of
// orbitals whose fibre over each b is one class of ~. The graph is ~ o rho
// for each orbital rho inside it, and an orbital rho gives a G-map if and
// only if rho o rho^(-1) is inside ~. The kernel of the map is
// rho^(-1) o ~ o rho.
// ---------------------------------------------------------------------

struct Multi {
    orbits : Vec<Orbit>,
    /// orbitals between orbit i and orbit j
    list : HashMap<(usize, usize), Vec<Config>>,
    index : HashMap<(usize, usize), HashMap<Config, usize>>,
    /// comp[(i, j, k)][(x, y)] = set of orbitals (i, k)
    comp : HashMap<(usize, usize, usize), HashMap<(usize, usize), BTreeSet<usize>>>,
}

fn multi(orbits : Vec<Orbit>, convex : bool) -> Multi {
    let m = 2usize;
    let n = orbits.len();
    let mut list = HashMap::new();
    let mut index = HashMap::new();
    let a : Vec<usize> = (0..m).collect();
    let b : Vec<usize> = (m..2 * m).collect();
    let c2 = structures(2 * m, convex);
    for i in 0..n {
        for j in 0..n {
            let mut l : Vec<Config> = c2
                .iter()
                .filter(|c| (orbits[i].member)(c, &a) && (orbits[j].member)(c, &b))
                .cloned()
                .collect();
            l.sort();
            l.dedup();
            let idx : HashMap<Config, usize> = l.iter().cloned().enumerate().map(|(t, c)| (c, t)).collect();
            list.insert((i, j), l);
            index.insert((i, j), idx);
        }
    }
    let mut comp : HashMap<(usize, usize, usize), HashMap<(usize, usize), BTreeSet<usize>>> = HashMap::new();
    let cc : Vec<usize> = (2 * m..3 * m).collect();
    let ab : Vec<usize> = a.iter().chain(b.iter()).cloned().collect();
    let bc : Vec<usize> = b.iter().chain(cc.iter()).cloned().collect();
    let ac : Vec<usize> = a.iter().chain(cc.iter()).cloned().collect();
    for s in structures(3 * m, convex) {
        for i in 0..n {
            if !(orbits[i].member)(&s, &a) {
                continue;
            }
            for j in 0..n {
                if !(orbits[j].member)(&s, &b) {
                    continue;
                }
                for k in 0..n {
                    if !(orbits[k].member)(&s, &cc) {
                        continue;
                    }
                    let t1 = index[&(i, j)][&restrict(&s, &ab)];
                    let t2 = index[&(j, k)][&restrict(&s, &bc)];
                    let t3 = index[&(i, k)][&restrict(&s, &ac)];
                    comp.entry((i, j, k)).or_default().entry((t1, t2)).or_default().insert(t3);
                }
            }
        }
    }
    Multi { orbits, list, index, comp }
}

impl Multi {
    fn compose(&self, i : usize, j : usize, k : usize, x : &BTreeSet<usize>, y : &BTreeSet<usize>) -> BTreeSet<usize> {
        let mut out = BTreeSet::new();
        if let Some(table) = self.comp.get(&(i, j, k)) {
            for &p in x {
                for &q in y {
                    if let Some(s) = table.get(&(p, q)) {
                        out.extend(s.iter().cloned());
                    }
                }
            }
        }
        out
    }
    fn inverse(&self, i : usize, j : usize, x : &BTreeSet<usize>) -> BTreeSet<usize> {
        let swap : Vec<usize> = vec![2, 3, 0, 1];
        x.iter().map(|&t| self.index[&(j, i)][&restrict(&self.list[&(i, j)][t], &swap)]).collect()
    }
    fn all(&self, i : usize, j : usize) -> usize {
        self.list[&(i, j)].len()
    }
}

/// G-maps from O_j to O_i/~ (rel = ~ as a set of orbitals (i, i)); returns
/// the list of (graph, kernel) with the graph a set of orbitals (i, j) and
/// the kernel a set of orbitals (j, j).
fn gmaps(mu : &Multi, i : usize, j : usize, rel : &BTreeSet<usize>) -> Vec<(BTreeSet<usize>, BTreeSet<usize>)> {
    let mut out : Vec<(BTreeSet<usize>, BTreeSet<usize>)> = Vec::new();
    for t in 0..mu.all(i, j) {
        let rho : BTreeSet<usize> = [t].into_iter().collect();
        let rinv = mu.inverse(i, j, &rho);
        let rr = mu.compose(i, j, i, &rho, &rinv);
        if !rr.is_subset(rel) {
            continue;
        }
        let graph = mu.compose(i, i, j, rel, &rho);
        let ginv = mu.inverse(i, j, &graph);
        let kernel = mu.compose(j, i, j, &ginv, &graph);
        if !out.iter().any(|(g, _)| *g == graph) {
            out.push((graph, kernel));
        }
    }
    out
}

fn part2(theory : &str, convex : bool) {
    let orbits = vec![
        Orbit { m : 2, name : "O_N", member : pair_n },
        Orbit { m : 2, name : "O_E", member : pair_e },
    ];
    // the invariant equivalence relations on each orbit (from Part 1)
    let mut quotients : Vec<(usize, BTreeSet<usize>, String)> = Vec::new();
    for (i, orbit) in orbits.iter().enumerate() {
        let o = orbitals(orbit, convex);
        let named = names_pairs();
        for r in all_relations(&o) {
            let names : Vec<&str> = named
                .iter()
                .filter(|(_, f)| (0..o.list.len()).filter(|&t| f(&o.list[t], 0)).collect::<BTreeSet<usize>>() == r)
                .map(|(nm, _)| *nm)
                .collect();
            // translate to the indices of Multi (same enumeration order: sorted configs)
            quotients.push((i, r, format!("{}/{}", orbit.name, names.first().unwrap_or(&"?"))));
        }
    }
    let mu = multi(orbits, convex);
    // sanity: the orbital lists of Part 1 and of Multi agree for (i, i)
    for i in 0..2 {
        let o = orbitals(&mu.orbits[i], convex);
        assert_eq!(o.list, mu.list[&(i, i)]);
    }
    let q = quotients.len();
    // maps[a][b] = number of G-maps from quotient a to quotient b; a G-map
    // O_i/~ -> O_k/~' is a G-map O_i -> O_k/~' whose kernel contains ~.
    let mut iso_class : Vec<usize> = (0..q).collect();
    let mut maps = vec![vec![0usize; q]; q];
    let mut bij = vec![vec![0usize; q]; q];
    for a in 0..q {
        for b in 0..q {
            let (i, ref rel_a, _) = quotients[a];
            let (k, ref rel_b, _) = quotients[b];
            for (_, kernel) in gmaps(&mu, k, i, rel_b) {
                if rel_a.is_subset(&kernel) {
                    maps[a][b] += 1;
                    if *rel_a == kernel {
                        bij[a][b] += 1;
                    }
                }
            }
        }
    }
    for a in 0..q {
        for b in 0..a {
            if bij[a][b] > 0 && iso_class[a] == a {
                iso_class[a] = iso_class[b];
            }
        }
    }
    let types : BTreeSet<usize> = iso_class.iter().cloned().collect();
    println!("{}, d = 2: {} quotients of the orbits of pairs, {} types", theory, q, types.len());
    for &t in &types {
        let (i, ref rel, ref name) = quotients[t];
        let j_from : Vec<usize> = (0..2).map(|j| gmaps(&mu, i, j, rel).len()).collect();
        let members : Vec<&str> = (0..q).filter(|&a| iso_class[a] == t).map(|a| quotients[a].2.as_str()).collect();
        let below : Vec<&str> = types
            .iter()
            .filter(|&&u| u != t && maps[t][u] > 0)
            .map(|&u| quotients[u].2.as_str())
            .collect();
        println!(
            "  type {:<22} |J| from O_N = {}, from O_E = {}, total {}; |H| = {}; members: {:?}; maps onto: {:?}",
            name, j_from[0], j_from[1], j_from[0] + j_from[1], bij[t][t], members, below
        );
    }
}
