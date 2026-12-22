//! Referee computation for `proof/12b-sorts-group-check1.md`.
//!
//! It tests the constructions of Propositions 5.5 and 5.6 of
//! `proof/12b-sorts-group.md` (the convexly ordered binary branching
//! C-relation at level 2) on random finite configurations.
//!
//! ```text
//! cargo run --release --example check12b_crel_moves -- TRIALS MAXLEAVES SEED
//! ```
//!
//! A finite configuration D of leaves is the leaf set of a random finite
//! rooted binary tree with sides. New leaves are added to the same ambient
//! tree, as in the proofs (new nodes on edges, copies of induced subtrees).
//! The C-relation and the order of all leaves are read off the ambient tree.
//!
//! For Proposition 5.5 (node n), the program builds n_1, q_1, the moves
//! pi_1 (mirror form of Lemma 5.3 for D, n, n_1) and pi_2 (Lemma 5.3 for
//! D_1, n, q_1), and checks:
//! (a) pi_1 and pi_2 are partial isomorphisms (order and C on all pairs and
//!     triples of their domains), so they extend to automorphisms;
//! (b) P(n) = n - q_1 for P = (1 - pi_2)(1 - pi_1), and (n, q_1) is in O_L;
//! (c) for every element z of S_2 that is the class of an increasing pair of
//!     D (seven kinds), and that does not define n: if some pair of D is a
//!     support of z that misses L_n or R_n, then P(z) = 0.
//! It also counts the z without such a support among the pairs of D.
//!
//! For Proposition 5.6 (flag (u, m) in F_L), the same with the move of u and
//! the move of the right branch of m to m_1, with "misses u or misses R_m".
//!
//! Sanity count: P(z) != 0 for the elements z that define n (resp. (u, m)).
//! Negative control: Proposition 5.5 with q_1 above n_1 (the hypothesis
//! D_1 cap cone(q_1) in cone(n) of Lemma 5.3 then fails).
//!
//! Elements of S_2 (classes of an increasing pair (a, b) with meet k):
//! Pair(a,b), FR(b,k) (relation R_1), FL(a,k) (relation R_2), LY(b) ("same y"),
//! LX(a) ("same x"), Node(k) ("same meet"), Star (full relation).

use std::collections::BTreeMap;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % (n as u64)) as usize
    }
}

#[derive(Clone)]
struct Nd {
    parent: Option<usize>,
    left: Option<usize>,
    right: Option<usize>,
}

struct Tree {
    nd: Vec<Nd>,
    root: usize,
}

impl Tree {
    fn new_node(&mut self) -> usize {
        self.nd.push(Nd { parent: None, left: None, right: None });
        self.nd.len() - 1
    }
    fn is_leaf(&self, v: usize) -> bool {
        self.nd[v].left.is_none()
    }
    fn random(rng: &mut Rng, k: usize) -> Tree {
        let mut t = Tree { nd: Vec::new(), root: 0 };
        let r = t.build(rng, k);
        t.root = r;
        t
    }
    fn build(&mut self, rng: &mut Rng, k: usize) -> usize {
        let v = self.new_node();
        if k == 1 {
            return v;
        }
        let i = 1 + rng.below(k - 1);
        let l = self.build(rng, i);
        let r = self.build(rng, k - i);
        self.nd[v].left = Some(l);
        self.nd[v].right = Some(r);
        self.nd[l].parent = Some(v);
        self.nd[r].parent = Some(v);
        v
    }
    /// Insert a new inner node w on the edge above v; `child` hangs on the
    /// left of w if `child_left`, and v on the other side. Returns w.
    fn insert_above(&mut self, v: usize, child: usize, child_left: bool) -> usize {
        let p = self.nd[v].parent;
        let w = self.new_node();
        self.nd[w].parent = p;
        match p {
            None => self.root = w,
            Some(p) => {
                if self.nd[p].left == Some(v) {
                    self.nd[p].left = Some(w);
                } else {
                    self.nd[p].right = Some(w);
                }
            }
        }
        self.nd[v].parent = Some(w);
        self.nd[child].parent = Some(w);
        if child_left {
            self.nd[w].left = Some(child);
            self.nd[w].right = Some(v);
        } else {
            self.nd[w].left = Some(v);
            self.nd[w].right = Some(child);
        }
        w
    }
    /// Copy of the tree induced on the leaf set `b` (with sides). Returns
    /// the root of the copy and the map from old leaves to new leaves.
    fn copy_induced(&mut self, b: &[usize]) -> (usize, BTreeMap<usize, usize>) {
        let mut map = BTreeMap::new();
        let r = self.copy_rec(self.root, b, &mut map).expect("non-empty");
        (r, map)
    }
    fn copy_rec(&mut self, v: usize, b: &[usize], map: &mut BTreeMap<usize, usize>) -> Option<usize> {
        if self.is_leaf(v) {
            if b.contains(&v) {
                let c = self.new_node();
                map.insert(v, c);
                return Some(c);
            }
            return None;
        }
        let (l, r) = (self.nd[v].left.unwrap(), self.nd[v].right.unwrap());
        let cl = self.copy_rec(l, b, map);
        let cr = self.copy_rec(r, b, map);
        match (cl, cr) {
            (Some(x), Some(y)) => {
                let w = self.new_node();
                self.nd[w].left = Some(x);
                self.nd[w].right = Some(y);
                self.nd[x].parent = Some(w);
                self.nd[y].parent = Some(w);
                Some(w)
            }
            (Some(x), None) => Some(x),
            (None, Some(y)) => Some(y),
            (None, None) => None,
        }
    }
    fn leaves_below(&self, v: usize, out: &mut Vec<usize>) {
        if self.is_leaf(v) {
            out.push(v);
        } else {
            self.leaves_below(self.nd[v].left.unwrap(), out);
            self.leaves_below(self.nd[v].right.unwrap(), out);
        }
    }
    fn inner_nodes(&self) -> Vec<usize> {
        (0..self.nd.len()).filter(|&v| !self.is_leaf(v) && self.reachable(v)).collect()
    }
    fn reachable(&self, v: usize) -> bool {
        let mut x = v;
        while let Some(p) = self.nd[x].parent {
            x = p;
        }
        x == self.root
    }
    fn is_anc(&self, a: usize, v: usize) -> bool {
        // a is an ancestor of v or equal to v
        let mut x = v;
        loop {
            if x == a {
                return true;
            }
            match self.nd[x].parent {
                None => return false,
                Some(p) => x = p,
            }
        }
    }
    fn lca(&self, a: usize, b: usize) -> usize {
        let mut x = a;
        loop {
            if self.is_anc(x, b) {
                return x;
            }
            x = self.nd[x].parent.unwrap();
        }
    }
    fn in_left(&self, n: usize, leaf: usize) -> bool {
        self.is_anc(self.nd[n].left.unwrap(), leaf)
    }
    fn in_right(&self, n: usize, leaf: usize) -> bool {
        self.is_anc(self.nd[n].right.unwrap(), leaf)
    }
    fn positions(&self) -> BTreeMap<usize, usize> {
        let mut v = Vec::new();
        self.leaves_below(self.root, &mut v);
        v.into_iter().enumerate().map(|(i, l)| (l, i)).collect()
    }
    /// C(a; b, c): lca(b, c) is a proper descendant of lca(a, b).
    fn c_rel(&self, a: usize, b: usize, c: usize) -> bool {
        let x = self.lca(b, c);
        let y = self.lca(a, b);
        x != y && self.is_anc(y, x)
    }
}

fn partial_iso(t: &Tree, pos: &BTreeMap<usize, usize>, f: &BTreeMap<usize, usize>) -> bool {
    let dom: Vec<usize> = f.keys().cloned().collect();
    let img: Vec<usize> = dom.iter().map(|a| f[a]).collect();
    let mut s = img.clone();
    s.sort();
    s.dedup();
    if s.len() != img.len() {
        return false;
    }
    for i in 0..dom.len() {
        for j in 0..dom.len() {
            if i == j {
                continue;
            }
            if (pos[&dom[i]] < pos[&dom[j]]) != (pos[&img[i]] < pos[&img[j]]) {
                return false;
            }
            for k in 0..dom.len() {
                if k == i || k == j {
                    continue;
                }
                if t.c_rel(dom[i], dom[j], dom[k]) != t.c_rel(img[i], img[j], img[k]) {
                    return false;
                }
            }
        }
    }
    true
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum E {
    Pair(usize, usize),
    FR(usize, usize),
    FL(usize, usize),
    LY(usize),
    LX(usize),
    Node(usize),
    Star,
}

/// The class of kind `kind` of the increasing pair (a, b).
fn class(t: &Tree, kind: usize, a: usize, b: usize) -> E {
    let k = t.lca(a, b);
    match kind {
        0 => E::Pair(a, b),
        1 => E::FR(b, k),
        2 => E::FL(a, k),
        3 => E::LY(b),
        4 => E::LX(a),
        5 => E::Node(k),
        _ => E::Star,
    }
}

/// The leaves of the canonical support of the class of kind `kind` of (a, b).
fn support(kind: usize, a: usize, b: usize) -> Vec<usize> {
    match kind {
        3 => vec![b],
        4 => vec![a],
        6 => vec![],
        _ => vec![a, b],
    }
}

type Sum = BTreeMap<E, i64>;
fn add(s: &mut Sum, e: E, c: i64) {
    let x = s.entry(e).or_insert(0);
    *x += c;
    if *x == 0 {
        s.remove(&e);
    }
}

/// P(z) for P = (1 - pi2)(1 - pi1), z the class of kind `kind` of (a, b);
/// (a, b) must lie in the domain of pi1, and pi1(a), pi1(b), a, b in the
/// domain of pi2.
fn p_of(t: &Tree, pos: &BTreeMap<usize, usize>, pi1: &BTreeMap<usize, usize>, pi2: &BTreeMap<usize, usize>, kind: usize, a: usize, b: usize) -> Sum {
    let mut s = Sum::new();
    let ord = |x: usize, y: usize| if pos[&x] < pos[&y] { (x, y) } else { (y, x) };
    add(&mut s, class(t, kind, a, b), 1);
    let (a1, b1) = ord(pi1[&a], pi1[&b]);
    add(&mut s, class(t, kind, a1, b1), -1);
    let (a2, b2) = ord(pi2[&a], pi2[&b]);
    add(&mut s, class(t, kind, a2, b2), -1);
    let (a3, b3) = ord(pi2[&pi1[&a]], pi2[&pi1[&b]]);
    add(&mut s, class(t, kind, a3, b3), 1);
    s
}

#[derive(Default, Debug)]
struct Stats {
    trials: usize,
    iso_fail: usize,
    pe_fail: usize,
    orbit_fail: usize,
    side_fail: usize,
    z_tested: usize,
    z_nonzero: usize,
    z_no_good_support: usize,
    z_defining: usize,
    bad_support_nonzero: usize,
    defining_nonzero: usize,
}

fn identity_on(d: &[usize]) -> BTreeMap<usize, usize> {
    d.iter().map(|&x| (x, x)).collect()
}

/// Proposition 5.5: one random trial.
fn trial_node(rng: &mut Rng, maxleaves: usize, st: &mut Stats, reversed: bool) {
    let k = 2 + rng.below(maxleaves - 1);
    let mut t = Tree::random(rng, k);
    let mut d = Vec::new();
    t.leaves_below(t.root, &mut d);
    let inner = t.inner_nodes();
    let n = inner[rng.below(inner.len())];
    let mut dl = Vec::new();
    t.leaves_below(t.nd[n].left.unwrap(), &mut dl);
    let mut dr = Vec::new();
    t.leaves_below(t.nd[n].right.unwrap(), &mut dr);
    let x = dl[rng.below(dl.len())];
    let y = dr[rng.below(dr.len())];
    // n_1: new leaf e on the left of a new node directly above n.
    let e = t.new_node();
    let n1 = t.insert_above(n, e, true);
    // q_1: new leaf f on the right of a new node between n and n_1.
    let f = t.new_node();
    // control: q_1 above n_1 instead of between n and n_1
    let q1 = if reversed { t.insert_above(n1, f, false) } else { t.insert_above(n, f, false) };
    // pi_1: mirror form of Lemma 5.3 for D, n, n_1: copy of tau(D cap L_n)
    // on the right side of a new node on the edge between n_1 and e.
    let (c1, map1) = t.copy_induced(&dl);
    t.insert_above(e, c1, false);
    let mut pi1 = identity_on(&d);
    for (&o, &c) in &map1 {
        pi1.insert(o, c);
    }
    let mut d1 = d.clone();
    d1.extend(map1.values().cloned());
    // pi_2: Lemma 5.3 for D_1, n, q_1: copy of tau(D_1 cap R_n) on the left
    // side of a new node on the edge between q_1 and f.
    let br: Vec<usize> = dr.clone();
    let (c2, map2) = t.copy_induced(&br);
    t.insert_above(f, c2, true);
    let mut pi2 = identity_on(&d1);
    for (&o, &c) in &map2 {
        pi2.insert(o, c);
    }
    let pos = t.positions();
    st.trials += 1;
    if !partial_iso(&t, &pos, &pi1) || !partial_iso(&t, &pos, &pi2) {
        st.iso_fail += 1;
    }
    // side conditions of the proof
    let side_ok = map1.values().all(|&c| t.in_left(n1, c))
        && map2.values().all(|&c| t.in_right(q1, c))
        && d1.iter().all(|&l| !t.is_anc(q1, l) || t.is_anc(n, l))
        && t.is_anc(t.nd[n1].right.unwrap(), q1);
    let _ = reversed;
    if !side_ok {
        st.side_fail += 1;
    }
    // (n, q_1) in O_L
    if !(q1 != n && t.is_anc(t.nd[q1].left.unwrap(), n)) {
        st.orbit_fail += 1;
    }
    // P(n) = n - q_1
    let pn = p_of(&t, &pos, &pi1, &pi2, 5, x, y);
    let mut want = Sum::new();
    add(&mut want, E::Node(n), 1);
    add(&mut want, E::Node(q1), -1);
    if pn != want {
        st.pe_fail += 1;
    }
    // elements z of S_2 with a pair-support in D
    let mut best: BTreeMap<E, Option<(usize, usize, usize)>> = BTreeMap::new();
    for &a in &d {
        for &b in &d {
            if pos[&a] >= pos[&b] {
                continue;
            }
            for kind in 0..7 {
                let z = class(&t, kind, a, b);
                let defines = match z {
                    E::Pair(p, q) => t.lca(p, q) == n,
                    E::Node(kk) => kk == n,
                    E::FL(_, kk) | E::FR(_, kk) => kk == n,
                    _ => false,
                };
                if defines {
                    if !best.contains_key(&z) && !p_of(&t, &pos, &pi1, &pi2, kind, a, b).is_empty() {
                        st.defining_nonzero += 1;
                    }
                    best.insert(z, Some((usize::MAX, 0, 0)));
                    continue;
                }
                let sup = support(kind, a, b);
                let good = sup.iter().all(|&l| !t.in_left(n, l)) || sup.iter().all(|&l| !t.in_right(n, l));
                if !good && !p_of(&t, &pos, &pi1, &pi2, kind, a, b).is_empty() {
                    st.bad_support_nonzero += 1;
                }
                let entry = best.entry(z).or_insert(None);
                if good && entry.is_none() {
                    *entry = Some((kind, a, b));
                }
            }
        }
    }
    for (_, v) in best {
        match v {
            Some((kind, a, b)) if kind == usize::MAX => {
                let _ = (a, b);
                st.z_defining += 1;
            }
            Some((kind, a, b)) => {
                st.z_tested += 1;
                if !p_of(&t, &pos, &pi1, &pi2, kind, a, b).is_empty() {
                    st.z_nonzero += 1;
                }
            }
            None => st.z_no_good_support += 1,
        }
    }
}

/// Proposition 5.6: one random trial.
fn trial_flag(rng: &mut Rng, maxleaves: usize, st: &mut Stats) {
    let k = 3 + rng.below(maxleaves.max(3) - 2);
    let mut t = Tree::random(rng, k);
    let mut d = Vec::new();
    t.leaves_below(t.root, &mut d);
    let inner = t.inner_nodes();
    let cands: Vec<usize> = inner
        .into_iter()
        .filter(|&m| {
            let mut l = Vec::new();
            t.leaves_below(t.nd[m].left.unwrap(), &mut l);
            l.len() >= 2
        })
        .collect();
    if cands.is_empty() {
        return;
    }
    let m = cands[rng.below(cands.len())];
    let mut dl = Vec::new();
    t.leaves_below(t.nd[m].left.unwrap(), &mut dl);
    let mut dr = Vec::new();
    t.leaves_below(t.nd[m].right.unwrap(), &mut dr);
    let iu = rng.below(dl.len());
    let u = dl[iu];
    let w = dr[rng.below(dr.len())];
    // the move of u: new leaf u_1 on the right of a new node above u
    let u1 = t.new_node();
    t.insert_above(u, u1, false);
    let mut pi1 = identity_on(&d);
    pi1.insert(u, u1);
    let mut d1 = d.clone();
    d1.push(u1);
    // m_1: new leaf e on the right of a new node directly above m
    let e = t.new_node();
    let m1 = t.insert_above(m, e, false);
    // pi_2: Lemma 5.3 for D_1, m, m_1
    let br: Vec<usize> = dr.clone();
    let (c2, map2) = t.copy_induced(&br);
    t.insert_above(e, c2, true);
    let mut pi2 = identity_on(&d1);
    for (&o, &c) in &map2 {
        pi2.insert(o, c);
    }
    let pos = t.positions();
    st.trials += 1;
    if !partial_iso(&t, &pos, &pi1) || !partial_iso(&t, &pos, &pi2) {
        st.iso_fail += 1;
    }
    let side_ok = t.in_left(m, u1) && map2.values().all(|&c| t.in_right(m1, c));
    if !side_ok {
        st.side_fail += 1;
    }
    // (u, u_1, m, m_1) in Phi
    if !(pos[&u] < pos[&u1] && t.in_left(m, u) && t.in_left(m, u1) && m1 != m && t.is_anc(t.nd[m1].left.unwrap(), m)) {
        st.orbit_fail += 1;
    }
    let pe = p_of(&t, &pos, &pi1, &pi2, 2, u, w);
    let mut want = Sum::new();
    add(&mut want, E::FL(u, m), 1);
    add(&mut want, E::FL(u1, m), -1);
    add(&mut want, E::FL(u, m1), -1);
    add(&mut want, E::FL(u1, m1), 1);
    if pe != want {
        st.pe_fail += 1;
    }
    let mut best: BTreeMap<E, Option<(usize, usize, usize)>> = BTreeMap::new();
    for &a in &d {
        for &b in &d {
            if pos[&a] >= pos[&b] {
                continue;
            }
            for kind in 0..7 {
                let z = class(&t, kind, a, b);
                let defines = match z {
                    E::FL(aa, kk) => aa == u && kk == m,
                    E::Pair(p, q) => p == u && t.lca(p, q) == m,
                    _ => false,
                };
                if defines {
                    if !best.contains_key(&z) && !p_of(&t, &pos, &pi1, &pi2, kind, a, b).is_empty() {
                        st.defining_nonzero += 1;
                    }
                    best.insert(z, Some((usize::MAX, 0, 0)));
                    continue;
                }
                let sup = support(kind, a, b);
                let good = !sup.contains(&u) || sup.iter().all(|&l| !t.in_right(m, l));
                if !good && !p_of(&t, &pos, &pi1, &pi2, kind, a, b).is_empty() {
                    st.bad_support_nonzero += 1;
                }
                let entry = best.entry(z).or_insert(None);
                if good && entry.is_none() {
                    *entry = Some((kind, a, b));
                }
            }
        }
    }
    for (_, v) in best {
        match v {
            Some((kind, _, _)) if kind == usize::MAX => st.z_defining += 1,
            Some((kind, a, b)) => {
                st.z_tested += 1;
                if !p_of(&t, &pos, &pi1, &pi2, kind, a, b).is_empty() {
                    st.z_nonzero += 1;
                }
            }
            None => st.z_no_good_support += 1,
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let trials: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(2000);
    let maxleaves: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(10);
    let seed: u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    let mut s1 = Stats::default();
    let mut s2 = Stats::default();
    let mut s3 = Stats::default();
    for _ in 0..trials {
        trial_node(&mut rng, maxleaves, &mut s1, false);
        trial_flag(&mut rng, maxleaves, &mut s2);
        trial_node(&mut rng, maxleaves, &mut s3, true);
    }
    println!("Proposition 5.5 (nodes): {:?}", s1);
    println!("Proposition 5.6 (flags F_L): {:?}", s2);
    println!("control, Proposition 5.5 with q_1 above n_1: {:?}", s3);
}
