//! Checks for the report `proof/07-d2-centre.md`: the main step for pairs by a
//! common centre point. This program uses only the standard library.
//!
//! A *class* is given by a number k of colours 1..=k and a set of allowed
//! triangles (a symmetric set of triples of colours). Its members are the
//! finite sets with a symmetric colouring of the pairs, all triangles allowed,
//! and any linear order (the order is free).
//!
//! Commands:
//!   check05                 finite checks of the triangle claims of Section 5
//!                           of `proof/05-refutation-ramsey.md`
//!   sim05 RUNS SEED         simulate the proofs of Theorems 5.7 and 5.10 of
//!                           `proof/05` on random balanced vectors
//!   conditions DMAX UMAX    the conditions of the centre theorem for the
//!                           metric classes U_delta (delta <= UMAX) and for
//!                           Cherlin's primitive classes with delta <= DMAX
//!   simA RUNS SEED DMAX     simulate the centre algorithm (Theorem 4.2 of the
//!                           report) on random balanced vectors
//!   bipartite DMAX          the conditions of Theorem 5.5 of the report for
//!                           the bipartite classes with delta <= DMAX
//!   simB RUNS SEED DMAX     simulate the centre algorithm on the bipartite
//!                           classes (parts and a convex order)
//!   path DELTA K1 K2 C0 C1 R C MAXLEN   print a twin path inside N_R for the
//!                           colour C in a Cherlin class (R = 0: all colours)
//!   cherlin_list DMAX       list Cherlin's primitive admissible parameters

use std::collections::{HashMap, HashSet, VecDeque};

// ---------------------------------------------------------------- random

fn env(name : &str, d : usize) -> usize {
    std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(d)
}
/// Sizes of the random instances: NMIN + (0..NSPAN) points.
fn nmin() -> usize {
    env("NMIN", 8)
}
fn nspan() -> usize {
    env("NSPAN", 8)
}
/// Negative controls: MUTATE=1 truncates at 5 instead of 4 in M_5;
/// MUTATE=2 gives the value 2 to every y in step (B) of Proposition 5.9;
/// MUTATE=3 uses t + 1 in place of t in the centre algorithm.
fn mutate() -> usize {
    env("MUTATE", 0)
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn below(&mut self, n : usize) -> usize {
        (self.next() % (n as u64)) as usize
    }
    fn coin(&mut self, num : u64, den : u64) -> bool {
        self.next() % den < num
    }
}

// ---------------------------------------------------------------- classes

#[derive(Clone)]
struct Class {
    name : String,
    k : usize,
    ok : Vec<bool>,
}

impl Class {
    fn idx(&self, a : usize, b : usize, c : usize) -> usize {
        (a * (self.k + 1) + b) * (self.k + 1) + c
    }
    fn allowed(&self, a : usize, b : usize, c : usize) -> bool {
        self.ok[self.idx(a, b, c)]
    }
    fn from_fn(name : &str, k : usize, f : impl Fn(usize, usize, usize) -> bool) -> Class {
        let mut cl = Class { name : name.to_string(), k, ok : vec![false; (k + 1) * (k + 1) * (k + 1)] };
        for a in 1..=k {
            for b in 1..=k {
                for c in 1..=k {
                    let v = f(a, b, c);
                    assert_eq!(v, f(b, a, c));
                    assert_eq!(v, f(a, c, b));
                    let i = cl.idx(a, b, c);
                    cl.ok[i] = v;
                }
            }
        }
        cl
    }
    fn colours(&self) -> Vec<usize> {
        (1..=self.k).collect()
    }
    /// Twin colours: e with (e, c, c) allowed for every colour c.
    fn twins(&self) -> Vec<usize> {
        self.colours().into_iter().filter(|&e| (1..=self.k).all(|c| self.allowed(e, c, c))).collect()
    }
    /// N_t = { c : (t, t, c) allowed }, as a mask indexed by colour.
    fn nset(&self, t : usize) -> Vec<bool> {
        (0..=self.k).map(|c| c >= 1 && self.allowed(t, t, c)).collect()
    }
    fn subset(&self, a : &[bool], b : &[bool]) -> bool {
        (1..=self.k).all(|c| !a[c] || b[c])
    }
    fn key(&self) -> Vec<bool> {
        self.ok.clone()
    }
}

fn metric(a : usize, b : usize, c : usize) -> bool {
    a <= b + c && b <= a + c && c <= a + b
}

fn metric_class(delta : usize) -> Class {
    Class::from_fn(&format!("U_{}", delta), delta, |a, b, c| metric(a, b, c))
}

/// [ABH], Definition 1.6.
fn cherlin_allowed(k1 : usize, k2 : usize, c0 : usize, c1 : usize, a : usize, b : usize, c : usize) -> bool {
    if !metric(a, b, c) {
        return false;
    }
    let p = a + b + c;
    let m = a.min(b).min(c);
    if p % 2 == 1 {
        2 * k1 < p && p < 2 * k2 + 2 * m && p < c1
    } else {
        p < c0
    }
}

fn cherlin_class(delta : usize, k1 : usize, k2 : usize, c0 : usize, c1 : usize) -> Class {
    Class::from_fn(&format!("A^{}_({},{},{},{})", delta, k1, k2, c0, c1), delta, |a, b, c| {
        cherlin_allowed(k1, k2, c0, c1, a, b, c)
    })
}

fn m3c() -> Class {
    Class::from_fn("M_3^c", 3, |a, b, c| {
        let mut t = [a, b, c];
        t.sort();
        metric(a, b, c) && t != [2, 3, 3] && t != [3, 3, 3]
    })
}

/// Acceptable and admissible (case (II) or (III)) and primitive parameters,
/// by [ABH], Definition 3.1, Theorem 3.2 and Definition 4.1.
fn cherlin_primitive(dmax : usize) -> Vec<(usize, usize, usize, usize, usize, &'static str)> {
    let mut out = Vec::new();
    for delta in 3..=dmax {
        for k1 in 1..=2 * delta {
            for k2 in k1..=2 * delta {
                for c0 in (2 * delta + 1)..=(3 * delta + 2) {
                    if c0 % 2 != 0 {
                        continue;
                    }
                    for c1 in (2 * delta + 1)..=(3 * delta + 2) {
                        if c1 % 2 != 1 {
                            continue;
                        }
                        let c = c0.min(c1);
                        let cp = c0.max(c1);
                        let mut case = "";
                        // (II)
                        if c <= 2 * delta + k1
                            && c == 2 * k1 + 2 * k2 + 1
                            && k1 + k2 >= delta
                            && k1 + 2 * k2 <= 2 * delta - 1
                        {
                            if cp == c + 1 {
                                case = "IIA";
                            } else if cp > c + 1 && k1 == k2 && 3 * k2 == 2 * delta - 1 {
                                case = "IIB";
                            }
                        }
                        // (III)
                        if c > 2 * delta + k1
                            && k1 + 2 * k2 >= 2 * delta - 1
                            && 3 * k2 >= 2 * delta
                            && (k1 + 2 * k2 != 2 * delta - 1 || c >= 2 * delta + k1 + 2)
                            && (cp <= c + 1 || c >= 2 * delta + k2)
                        {
                            case = "III";
                        }
                        if case.is_empty() {
                            continue;
                        }
                        // primitive: C0, C1 >= 2 delta + 2
                        if c0 < 2 * delta + 2 || c1 < 2 * delta + 2 {
                            continue;
                        }
                        out.push((delta, k1, k2, c0, c1, case));
                    }
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------- spaces

/// A finite coloured ordered set. Points are never removed; `alive` marks the
/// points that later steps may still use.
struct Space {
    col : Vec<Vec<usize>>,
    order : Vec<usize>,
    alive : Vec<bool>,
    /// For the bipartite classes: the part (0 or 1) of every point; the
    /// order is convex (part 0 below part 1).
    part : Option<Vec<usize>>,
}

impl Space {
    fn new() -> Space {
        Space { col : Vec::new(), order : Vec::new(), alive : Vec::new(), part : None }
    }
    fn len(&self) -> usize {
        self.col.len()
    }
    fn pos(&self, p : usize) -> usize {
        self.order.iter().position(|&q| q == p).unwrap()
    }
    fn less(&self, p : usize, q : usize) -> bool {
        self.pos(p) < self.pos(q)
    }
    fn c(&self, p : usize, q : usize) -> usize {
        self.col[p][q]
    }
    fn alive_points(&self) -> Vec<usize> {
        (0..self.len()).filter(|&p| self.alive[p]).collect()
    }
    /// Check all triangles among the alive points that contain p.
    fn check_point(&self, cl : &Class, p : usize) -> Result<(), String> {
        let al = self.alive_points();
        for (i, &a) in al.iter().enumerate() {
            if a == p {
                continue;
            }
            for &b in &al[i + 1..] {
                if b == p {
                    continue;
                }
                let (x, y, z) = (self.c(p, a), self.c(p, b), self.c(a, b));
                if !cl.allowed(x, y, z) {
                    return Err(format!("triangle ({}, {}, {}) at points {}, {}, {} is not allowed", x, y, z, p, a, b));
                }
            }
        }
        Ok(())
    }
    /// Add a point with the prescribed colours on some alive points. The other
    /// colours to alive points are found by a backtracking search (or given by
    /// `full` if it is Some). The new point is placed above all points of
    /// `above` and below all points of `below`, at a random admissible place.
    fn add_point(
        &mut self,
        cl : &Class,
        prescribed : &[(usize, usize)],
        above : &[usize],
        below : &[usize],
        rng : &mut Rng,
        bias : Option<usize>,
    ) -> Result<usize, String> {
        let al = self.alive_points();
        let mut val : HashMap<usize, usize> = HashMap::new();
        for &(y, c) in prescribed {
            assert!(self.alive[y], "prescribed colour on a dead point");
            if let Some(&old) = val.get(&y) {
                if old != c {
                    return Err(format!("two prescribed colours at point {}", y));
                }
            }
            val.insert(y, c);
        }
        // check the prescribed part
        let pre : Vec<usize> = val.keys().copied().collect();
        for (i, &a) in pre.iter().enumerate() {
            for &b in &pre[i + 1..] {
                if !cl.allowed(val[&a], val[&b], self.c(a, b)) {
                    return Err(format!(
                        "prescribed colours are not a one-point extension: ({}, {}, {})",
                        val[&a],
                        val[&b],
                        self.c(a, b)
                    ));
                }
            }
        }
        let free : Vec<usize> = al.iter().copied().filter(|p| !val.contains_key(p)).collect();
        // domains
        let mut dom : Vec<Vec<usize>> = Vec::new();
        for &z in &free {
            let mut d : Vec<usize> = (1..=cl.k)
                .filter(|&v| pre.iter().all(|&y| cl.allowed(val[&y], v, self.c(y, z))))
                .collect();
            // random value order, with an optional preferred colour first
            for i in (1..d.len()).rev() {
                let j = rng.below(i + 1);
                d.swap(i, j);
            }
            if let Some(b) = bias {
                if let Some(i) = d.iter().position(|&v| v == b) {
                    if rng.coin(1, 2) {
                        let v = d.remove(i);
                        d.insert(0, v);
                    }
                }
            }
            if d.is_empty() {
                return Err("empty domain: no completion".to_string());
            }
            dom.push(d);
        }
        let mut assign : Vec<usize> = vec![0; free.len()];
        let mut budget : u64 = 2_000_000;
        fn bt(
            sp : &Space,
            cl : &Class,
            free : &[usize],
            dom : &[Vec<usize>],
            assign : &mut Vec<usize>,
            i : usize,
            budget : &mut u64,
        ) -> bool {
            if i == free.len() {
                return true;
            }
            if *budget == 0 {
                return false;
            }
            *budget -= 1;
            for &v in &dom[i] {
                let z = free[i];
                if (0..i).all(|j| cl.allowed(assign[j], v, sp.c(free[j], z))) {
                    assign[i] = v;
                    if bt(sp, cl, free, dom, assign, i + 1, budget) {
                        return true;
                    }
                }
            }
            false
        }
        if !bt(self, cl, &free, &dom, &mut assign, 0, &mut budget) {
            return Err("no completion found".to_string());
        }
        for (j, &z) in free.iter().enumerate() {
            val.insert(z, assign[j]);
        }
        // the place in the order
        let mut lo = above.iter().map(|&p| self.pos(p) + 1).max().unwrap_or(0);
        let mut hi = below.iter().map(|&p| self.pos(p)).min().unwrap_or(self.order.len());
        let mut newpart = 0;
        if let Some(parts) = &self.part {
            // the part of the new point is given by the parity of its colours
            let y = al[0];
            newpart = parts[y] ^ (val[&y] % 2);
            for &z in &al {
                if parts[z] ^ (val[&z] % 2) != newpart {
                    return Err("parities of the colours do not give one part".to_string());
                }
            }
            for (i, &q) in self.order.iter().enumerate() {
                if parts[q] < newpart {
                    lo = lo.max(i + 1);
                }
                if parts[q] > newpart {
                    hi = hi.min(i);
                }
            }
        }
        if lo > hi {
            return Err("no admissible place in the order".to_string());
        }
        let place = lo + rng.below(hi - lo + 1);
        let n = self.len();
        for row in self.col.iter_mut() {
            row.push(0);
        }
        let mut row = vec![0; n + 1];
        for p in 0..n {
            let v = if self.alive[p] { val[&p] } else { 0 };
            row[p] = v;
            self.col[p][n] = v;
        }
        self.col.push(row);
        self.alive.push(true);
        if let Some(parts) = &mut self.part {
            parts.push(newpart);
        }
        self.order.insert(place, n);
        self.check_point(cl, n)?;
        Ok(n)
    }
}

// ---------------------------------------------------------------- vectors

type Vector = HashMap<(usize, usize), i64>;

fn add_to(v : &mut Vector, key : (usize, usize), c : i64) {
    let e = v.entry(key).or_insert(0);
    *e += c;
    if *e == 0 {
        v.remove(&key);
    }
}

fn is_balanced(v : &Vector) -> bool {
    let mut rows : HashMap<usize, i64> = HashMap::new();
    let mut cols : HashMap<usize, i64> = HashMap::new();
    for (&(x, y), &c) in v {
        *rows.entry(x).or_insert(0) += c;
        *cols.entry(y).or_insert(0) += c;
    }
    rows.values().all(|&c| c == 0) && cols.values().all(|&c| c == 0)
}

fn left_atoms(v : &Vector) -> Vec<usize> {
    let mut s : Vec<usize> = v.keys().map(|k| k.0).collect::<HashSet<_>>().into_iter().collect();
    s.sort();
    s
}
fn right_atoms(v : &Vector) -> Vec<usize> {
    let mut s : Vec<usize> = v.keys().map(|k| k.1).collect::<HashSet<_>>().into_iter().collect();
    s.sort();
    s
}
fn partners_left(v : &Vector, x : usize) -> Vec<usize> {
    let mut s : Vec<usize> = v.keys().filter(|k| k.0 == x).map(|k| k.1).collect();
    s.sort();
    s
}
fn partners_right(v : &Vector, y : usize) -> Vec<usize> {
    let mut s : Vec<usize> = v.keys().filter(|k| k.1 == y).map(|k| k.0).collect();
    s.sort();
    s
}

/// coef * (x - x2) (x) (y - y2)
#[derive(Clone, Copy, Debug)]
struct Prod {
    coef : i64,
    x : usize,
    x2 : usize,
    y : usize,
    y2 : usize,
}

fn expand(ps : &[Prod]) -> Vector {
    let mut v = Vector::new();
    for p in ps {
        add_to(&mut v, (p.x, p.y), p.coef);
        add_to(&mut v, (p.x, p.y2), -p.coef);
        add_to(&mut v, (p.x2, p.y), -p.coef);
        add_to(&mut v, (p.x2, p.y2), p.coef);
    }
    v
}

fn diff(a : &Vector, b : &Vector) -> Vector {
    let mut v = a.clone();
    for (&k, &c) in b {
        add_to(&mut v, k, -c);
    }
    v
}

/// An r-square: x, x2 below y, y2 and the four cross colours are r.
fn check_square(sp : &Space, r : usize, p : &Prod) -> Result<(), String> {
    if p.x == p.x2 || p.y == p.y2 {
        return Ok(());
    }
    for &(a, b) in &[(p.x, p.y), (p.x, p.y2), (p.x2, p.y), (p.x2, p.y2)] {
        if !sp.less(a, b) {
            return Err(format!("order: {} is not below {}", a, b));
        }
        if sp.c(a, b) != r {
            return Err(format!("cross colour {} is not r = {}", sp.c(a, b), r));
        }
    }
    Ok(())
}

/// Replace the left atom x by x2. Returns the products of u - u'.
fn replace_left(u : &mut Vector, x : usize, x2 : usize) -> Vec<Prod> {
    let ps = partners_left(u, x);
    let y0 = ps[0];
    let mut out = Vec::new();
    for &y in &ps {
        let c = u[&(x, y)];
        out.push(Prod { coef : c, x, x2, y, y2 : y0 });
    }
    for &y in &ps {
        let c = u.remove(&(x, y)).unwrap();
        add_to(u, (x2, y), c);
    }
    out
}

/// Replace the right atom y by y2. Returns the products of u - u'.
fn replace_right(u : &mut Vector, y : usize, y2 : usize) -> Vec<Prod> {
    let ps = partners_right(u, y);
    let x0 = ps[0];
    let mut out = Vec::new();
    for &x in &ps {
        let c = u[&(x, y)];
        out.push(Prod { coef : c, x, x2 : x0, y, y2 });
    }
    for &x in &ps {
        let c = u.remove(&(x, y)).unwrap();
        add_to(u, (x, y2), c);
    }
    out
}

/// v above all left atoms, colour r to all of them: u = sum of products.
fn cone_left(u : &Vector, v : usize) -> Vec<Prod> {
    let mut out = Vec::new();
    for y in right_atoms(u) {
        let ps = partners_right(u, y);
        let x0 = ps[0];
        for &x in &ps {
            out.push(Prod { coef : u[&(x, y)], x, x2 : x0, y, y2 : v });
        }
    }
    out
}

/// v below all right atoms, colour r to all of them.
fn cone_right(u : &Vector, v : usize) -> Vec<Prod> {
    let mut out = Vec::new();
    for x in left_atoms(u) {
        let ps = partners_left(u, x);
        let y0 = ps[0];
        for &y in &ps {
            out.push(Prod { coef : u[&(x, y)], x, x2 : v, y, y2 : y0 });
        }
    }
    out
}

/// Check one step: u_old - u_new = expand(ps), all products are r-squares.
fn check_step(sp : &Space, r : usize, old : &Vector, new : &Vector, ps : &[Prod]) -> Result<(), String> {
    for p in ps {
        check_square(sp, r, p)?;
    }
    let d = diff(&diff(old, new), &expand(ps));
    if !d.is_empty() {
        return Err("the identity of the step fails".to_string());
    }
    if !is_balanced(new) {
        return Err("the new vector is not balanced".to_string());
    }
    Ok(())
}

// ---------------------------------------------------------------- instances

/// A random structure with n points and a random balanced vector on Q_r.
/// If `bip` is true, the points get parts (the parity of the distance to the
/// first point), the order is made convex, and for even r all atoms lie in
/// one part.
fn random_instance_b(cl : &Class, r : usize, n : usize, rng : &mut Rng, bip : bool) -> Option<(Space, Vector)> {
    let mut sp = Space::new();
    for _ in 0..n {
        sp.add_point(cl, &[], &[], &[], rng, Some(r)).ok()?;
    }
    let mut onepart : Option<usize> = None;
    if bip {
        let parts : Vec<usize> = (0..n).map(|p| if p == 0 { 0 } else { sp.c(0, p) % 2 }).collect();
        let mut ord : Vec<usize> = sp.order.iter().copied().filter(|&p| parts[p] == 0).collect();
        ord.extend(sp.order.iter().copied().filter(|&p| parts[p] == 1));
        sp.order = ord;
        sp.part = Some(parts);
        if r % 2 == 0 {
            onepart = Some(rng.below(2));
        }
    }
    // edges of Q_r
    let mut edges : Vec<(usize, usize)> = Vec::new();
    for x in 0..n {
        for y in 0..n {
            if x != y && sp.less(x, y) && sp.c(x, y) == r {
                if let (Some(q), Some(parts)) = (onepart, &sp.part) {
                    if parts[x] != q {
                        continue;
                    }
                }
                edges.push((x, y));
            }
        }
    }
    if edges.is_empty() {
        return None;
    }
    let mut u = Vector::new();
    for _ in 0..(1 + rng.below(3)) {
        // a closed alternating walk
        let (x0, y0) = edges[rng.below(edges.len())];
        let mut walk : Vec<((usize, usize), i64)> = vec![((x0, y0), 1)];
        let mut at_right = y0;
        let mut closed = false;
        for _ in 0..40 {
            // from a right vertex: an edge (x, at_right) with sign -1
            let cand : Vec<usize> =
                edges.iter().filter(|e| e.1 == at_right).map(|e| e.0).collect();
            let x = cand[rng.below(cand.len())];
            walk.push(((x, at_right), -1));
            if x == x0 {
                closed = true;
                break;
            }
            let cand : Vec<usize> = edges.iter().filter(|e| e.0 == x).map(|e| e.1).collect();
            let y = cand[rng.below(cand.len())];
            walk.push(((x, y), 1));
            at_right = y;
        }
        if !closed {
            continue;
        }
        let c = [1i64, -1, 2, -2, 3][rng.below(5)];
        for (k, s) in walk {
            add_to(&mut u, k, c * s);
        }
    }
    if u.is_empty() {
        return None;
    }
    assert!(is_balanced(&u));
    Some((sp, u))
}

fn set_alive(sp : &mut Space, u : &Vector, extra : &[usize]) {
    for p in 0..sp.len() {
        sp.alive[p] = false;
    }
    for (&(x, y), _) in u {
        sp.alive[x] = true;
        sp.alive[y] = true;
    }
    for &p in extra {
        sp.alive[p] = true;
    }
}

fn random_instance(cl : &Class, r : usize, n : usize, rng : &mut Rng) -> Option<(Space, Vector)> {
    random_instance_b(cl, r, n, rng, false)
}

// ---------------------------------------------------------------- (P_r)

/// Search a structure z_0, ..., z_k with colours in N_r, twin colours on
/// consecutive points, and colour c between z_0 and z_k. Iterative deepening
/// on k; the colours of a new point are tried in the order of a line.
fn find_path(cl : &Class, nr : &[bool], tw : &[usize], c : usize, maxlen : usize) -> Option<Vec<Vec<usize>>> {
    let res = find_path_raw(cl, nr, tw, c, maxlen);
    if let Some(m) = &res {
        assert!(verify_path(cl, nr, tw, c, m), "the path search returned a wrong structure");
    }
    res
}

/// Independent check of a structure for (P_r): colours in N_r, all
/// triangles allowed, twin colours on consecutive points, colour c between
/// the first and the last point.
fn verify_path(cl : &Class, nr : &[bool], tw : &[usize], c : usize, m : &[Vec<usize>]) -> bool {
    let n = m.len();
    if n < 2 || m[0][n - 1] != c {
        return false;
    }
    for a in 0..n {
        for b in 0..n {
            if a != b && (m[a][b] != m[b][a] || m[a][b] == 0 || m[a][b] > cl.k || !nr[m[a][b]]) {
                return false;
            }
        }
        if a + 1 < n && !tw.contains(&m[a][a + 1]) {
            return false;
        }
        for b in a + 1..n {
            for e in b + 1..n {
                if !cl.allowed(m[a][b], m[b][e], m[a][e]) {
                    return false;
                }
            }
        }
    }
    true
}

fn find_path_raw(cl : &Class, nr : &[bool], tw : &[usize], c : usize, maxlen : usize) -> Option<Vec<Vec<usize>>> {
    if !nr[c] {
        return None;
    }
    if tw.contains(&c) {
        return Some(vec![vec![0, c], vec![c, 0]]);
    }
    fn dfs(
        cl : &Class,
        nr : &[bool],
        tw : &[usize],
        c : usize,
        steps : usize,
        mat : &mut Vec<Vec<usize>>,
        budget : &mut u64,
    ) -> bool {
        let i = mat.len();
        if i > steps {
            return false;
        }
        let last = i == steps;
        let mut row = vec![0usize; i];
        // order of the earlier points: previous point, then z_0, then the rest
        let mut order : Vec<usize> = vec![i - 1];
        if i - 1 != 0 {
            order.push(0);
        }
        for p in 1..i - 1 {
            order.push(p);
        }
        fn assign(
            cl : &Class,
            nr : &[bool],
            tw : &[usize],
            c : usize,
            steps : usize,
            last : bool,
            mat : &mut Vec<Vec<usize>>,
            row : &mut Vec<usize>,
            order : &[usize],
            j : usize,
            budget : &mut u64,
        ) -> bool {
            if *budget == 0 {
                return false;
            }
            *budget -= 1;
            let i = mat.len();
            if j == order.len() {
                for (p, r) in mat.iter_mut().enumerate() {
                    r.push(row[p]);
                }
                let mut nrow = row.clone();
                nrow.push(0);
                mat.push(nrow);
                if row[0] == c {
                    return true;
                }
                if dfs(cl, nr, tw, c, steps, mat, budget) {
                    return true;
                }
                mat.pop();
                for r in mat.iter_mut() {
                    r.pop();
                }
                return false;
            }
            let p = order[j];
            let mut cands : Vec<usize> = if p == i - 1 {
                tw.iter().copied().filter(|&v| nr[v]).collect()
            } else if p == 0 && last {
                vec![c]
            } else {
                let mut v : Vec<usize> = (1..=cl.k).filter(|&v| nr[v]).collect();
                let target = mat[p][i - 1] as i64 + row[i - 1] as i64;
                v.sort_by_key(|&x| (x as i64 - target).abs());
                v
            };
            cands.retain(|&v| order[..j].iter().all(|&q| cl.allowed(v, row[q], mat[p][q])));
            for v in cands {
                row[p] = v;
                if assign(cl, nr, tw, c, steps, last, mat, row, order, j + 1, budget) {
                    return true;
                }
            }
            false
        }
        assign(cl, nr, tw, c, steps, last, mat, &mut row, &order, 0, budget)
    }
    // first try the points 0, s, 2s, ... on a line or on a cycle of length L
    // with the cycle metric
    for &st in tw {
        let mut lens : Vec<usize> = vec![0];
        lens.extend(3..=(3 * cl.k + 3));
        for &len in &lens {
            let dist = |a : usize, b : usize| -> usize {
                let d = (a as i64 - b as i64).unsigned_abs() as usize * st;
                if len == 0 { d } else { let d = d % len; d.min(len - d) }
            };
            if dist(0, 1) != st {
                continue; // the consecutive points must have the twin colour st
            }
            for k in 1..=maxlen {
                let d0 = dist(0, k);
                if d0 != c {
                    continue;
                }
                let mut good = true;
                'outer: for a in 0..=k {
                    for b in a + 1..=k {
                        let dab = dist(a, b);
                        if dab == 0 || dab > cl.k || !nr[dab] {
                            good = false;
                            break 'outer;
                        }
                        for e in b + 1..=k {
                            if !cl.allowed(dab, dist(b, e), dist(a, e)) {
                                good = false;
                                break 'outer;
                            }
                        }
                    }
                }
                if good {
                    let m : Vec<Vec<usize>> = (0..=k).map(|a| (0..=k).map(|b| dist(a, b)).collect()).collect();
                    return Some(m);
                }
            }
        }
    }
    for steps in 2..=maxlen {
        let mut mat : Vec<Vec<usize>> = vec![vec![0]];
        let mut budget : u64 = env("PATH_BUDGET", 400_000) as u64;
        if dfs(cl, nr, tw, c, steps, &mut mat, &mut budget) {
            return Some(mat);
        }
    }
    None
}

/// (P_r): every colour of N_r is joined by a twin path inside N_r.
fn condition_p(cl : &Class, r : usize, maxlen : usize) -> Result<(), usize> {
    let nr = cl.nset(r);
    let tw = cl.twins();
    for c in 1..=cl.k {
        if nr[c] && find_path(cl, &nr, &tw, c, maxlen).is_none() {
            return Err(c);
        }
    }
    Ok(())
}

/// The chain condition: a shortest list (rho_i, t_i) with C in N_rho_1,
/// N_t_(i-1) in N_rho_i, (r, t_i, rho_i) allowed, N_t_k in N_r. Returns
/// Some(empty) if r itself is universal.
fn chain(cl : &Class, r : usize) -> Option<Vec<(usize, usize)>> {
    let all : Vec<bool> = (0..=cl.k).map(|c| c >= 1).collect();
    chain_from(cl, r, &all)
}

/// The same with a given set `all` of the colours that two atoms of one side
/// can have at the start (all colours in Setting 1.1; the even colours in the
/// bipartite case).
fn chain_from(cl : &Class, r : usize, all : &[bool]) -> Option<Vec<(usize, usize)>> {
    let all = all.to_vec();
    let nr = cl.nset(r);
    if cl.subset(&all, &nr) {
        return Some(Vec::new());
    }
    let ns : Vec<Vec<bool>> = (0..=cl.k).map(|t| if t == 0 { vec![] } else { cl.nset(t) }).collect();
    // BFS over colours t (the current bound N_t of one side)
    let mut prev : HashMap<usize, (Option<usize>, usize)> = HashMap::new(); // t -> (previous t, rho)
    let mut queue = VecDeque::new();
    for rho in 1..=cl.k {
        if cl.subset(&all, &ns[rho]) {
            for t in 1..=cl.k {
                if cl.allowed(r, t, rho) && !prev.contains_key(&t) {
                    prev.insert(t, (None, rho));
                    queue.push_back(t);
                }
            }
        }
    }
    while let Some(t) = queue.pop_front() {
        if cl.subset(&ns[t], &nr) {
            let mut out = Vec::new();
            let mut cur = t;
            loop {
                let (p, rho) = prev[&cur];
                out.push((rho, cur));
                match p {
                    Some(q) => cur = q,
                    None => break,
                }
            }
            out.reverse();
            return Some(out);
        }
        for rho in 1..=cl.k {
            if cl.subset(&ns[t], &ns[rho]) {
                for t2 in 1..=cl.k {
                    if cl.allowed(r, t2, rho) && !prev.contains_key(&t2) {
                        prev.insert(t2, (Some(t), rho));
                        queue.push_back(t2);
                    }
                }
            }
        }
    }
    None
}

// ---------------------------------------------------------------- the centre algorithm

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Left,
    Right,
}

/// Run the centre algorithm of Theorem 4.2 on (sp, u). Every new point is
/// checked, and every step is checked as an identity of r-squares.
fn run_centre(
    cl : &Class,
    r : usize,
    ch : &[(usize, usize)],
    sp : &mut Space,
    u : &mut Vector,
    rng : &mut Rng,
) -> Result<usize, String> {
    let ns : Vec<Vec<bool>> = (0..=cl.k).map(|t| if t == 0 { vec![] } else { cl.nset(t) }).collect();
    let mut nsquares = 0;
    let mut side = Side::Left;
    let mut last : Option<Side> = None;
    set_alive(sp, u, &[]);
    for &(rho, t) in ch {
        // the side that is not replaced must have its colours in N_rho
        let other = if side == Side::Left { right_atoms(u) } else { left_atoms(u) };
        for (i, &p) in other.iter().enumerate() {
            for &q in &other[i + 1..] {
                if !ns[rho][sp.c(p, q)] {
                    return Err(format!("colour {} between two atoms is not in N_{}", sp.c(p, q), rho));
                }
            }
        }
        let pre : Vec<(usize, usize)> = other.iter().map(|&p| (p, rho)).collect();
        let w = sp.add_point(cl, &pre, &[], &[], rng, None)?;
        let movers = if side == Side::Left { left_atoms(u) } else { right_atoms(u) };
        for x in movers {
            let ps = if side == Side::Left { partners_left(u, x) } else { partners_right(u, x) };
            let mut pre : Vec<(usize, usize)> = ps.iter().map(|&p| (p, r)).collect();
            pre.push((w, if mutate() == 3 { (t + 1).min(cl.k) } else { t }));
            let e = if side == Side::Left {
                sp.add_point(cl, &pre, &[], &ps, rng, None)?
            } else {
                sp.add_point(cl, &pre, &ps, &[], rng, None)?
            };
            let old = u.clone();
            let prods = if side == Side::Left { replace_left(u, x, e) } else { replace_right(u, x, e) };
            check_step(sp, r, &old, u, &prods)?;
            nsquares += prods.len();
            set_alive(sp, u, &[w]);
        }
        let moved = if side == Side::Left { left_atoms(u) } else { right_atoms(u) };
        for (i, &p) in moved.iter().enumerate() {
            for &q in &moved[i + 1..] {
                if !ns[t][sp.c(p, q)] {
                    return Err(format!("new atoms have the colour {} outside N_{}", sp.c(p, q), t));
                }
            }
        }
        set_alive(sp, u, &[]);
        last = Some(side);
        side = if side == Side::Left { Side::Right } else { Side::Left };
    }
    // the cone
    let prods = match last {
        Some(Side::Left) => {
            let l = left_atoms(u);
            let pre : Vec<(usize, usize)> = l.iter().map(|&p| (p, r)).collect();
            let v = sp.add_point(cl, &pre, &l, &[], rng, None)?;
            cone_left(u, v)
        }
        _ => {
            let rr = right_atoms(u);
            let pre : Vec<(usize, usize)> = rr.iter().map(|&p| (p, r)).collect();
            let v = sp.add_point(cl, &pre, &[], &rr, rng, None)?;
            cone_right(u, v)
        }
    };
    let zero = Vector::new();
    check_step(sp, r, u, &zero, &prods)?;
    nsquares += prods.len();
    Ok(nsquares)
}

// ---------------------------------------------------------------- check05

fn check05() {
    let u5 = metric_class(5);
    let m3 = m3c();
    // Lemma 5.6 (a)
    let mut ok = true;
    for a in 1..=5 {
        for b in 1..=5 {
            for c in 1..=5 {
                if metric(a, b, c) && !metric(a.min(4), b.min(4), c) {
                    ok = false;
                }
            }
        }
        if !metric(2, a.min(4), a) {
            ok = false;
        }
    }
    println!("Lemma 5.6 (a) (all triples of M_5): {}", ok);
    // Lemma 5.6 (b)
    let mut ok = true;
    for a in 1..=3 {
        for b in 1..=3 {
            for c in 1..=3 {
                if m3.allowed(a, b, c) && !m3.allowed(a.min(2), b.min(2), c) {
                    ok = false;
                }
            }
        }
        if !m3.allowed(1, a, a.min(2)) {
            ok = false;
        }
    }
    println!("Lemma 5.6 (b) (all triples of M_3^c): {}", ok);
    // the age of M_3^c is the class A^3_(1,3,8,9) of [ABH], Definition 1.6
    println!("M_3^c equals A^3_(1,3,8,9) of [ABH], Definition 1.6: {}", m3.key() == cherlin_class(3, 1, 3, 8, 9).key());
    println!("U_4 equals A^4_(1,4,14,13): {}; U_5 equals A^5_(1,5,16,17): {}", metric_class(4).key() == cherlin_class(4, 1, 4, 14, 13).key(), u5.key() == cherlin_class(5, 1, 5, 16, 17).key());
    // twin types
    println!("twin colours of M_5: {:?}; of M_3^c: {:?}", u5.twins(), m3.twins());
    // (R2): points x, x', p, p', m
    let mut ok = true;
    for dxx in 1..=2 {
        for dd in 3..=4 {
            // order: x=0, x'=1, p=2, p'=3, m=4
            let mut d = [[0usize; 5]; 5];
            let set = |d : &mut [[usize; 5]; 5], i : usize, j : usize, v : usize| {
                d[i][j] = v;
                d[j][i] = v;
            };
            set(&mut d, 0, 1, dxx);
            set(&mut d, 2, 3, dd);
            for i in 0..2 {
                for j in 2..4 {
                    set(&mut d, i, j, 2);
                }
            }
            set(&mut d, 4, 0, 2);
            set(&mut d, 4, 1, 2);
            set(&mut d, 4, 2, 2);
            set(&mut d, 4, 3, dd - 2);
            for i in 0..5 {
                for j in i + 1..5 {
                    for k in j + 1..5 {
                        if !metric(d[i][j], d[j][k], d[i][k]) {
                            ok = false;
                        }
                    }
                }
            }
        }
    }
    println!("(R2) of Theorem 5.7: the point m exists in all cases: {}", ok);
    // (R2')
    let mut ok = true;
    for dpp in 1..=2 {
        let mut d = [[0usize; 5]; 5];
        let set = |d : &mut [[usize; 5]; 5], i : usize, j : usize, v : usize| {
            d[i][j] = v;
            d[j][i] = v;
        };
        set(&mut d, 0, 1, 2);
        set(&mut d, 2, 3, dpp);
        for i in 0..2 {
            for j in 2..4 {
                set(&mut d, i, j, 1);
            }
        }
        for i in 0..4 {
            set(&mut d, 4, i, 1);
        }
        for i in 0..5 {
            for j in i + 1..5 {
                for k in j + 1..5 {
                    if !m3.allowed(d[i][j], d[j][k], d[i][k]) {
                        ok = false;
                    }
                }
            }
        }
    }
    println!("(R2') of Proposition 5.8: the point m exists in all cases: {}", ok);
    // Proposition 5.4: the window, for k = 3..20
    for k in 3..=20 {
        let res = window_54(&m3, k);
        println!("Proposition 5.4, k = {}: {}", k, match res {
            Ok(()) => "window in the age, identity holds, all terms are cogs".to_string(),
            Err(e) => format!("FAILURE: {}", e),
        });
    }
    // the amalgamation rule of Section 3.3 of proof/05
    amalgamation_m3c(&m3);
    // the (H2) constructions of Sections 3.1 and 3.3
    let mut ok = true;
    for dd in 3..=5 {
        for c in 1..=5 {
            if !metric(dd, c, c) {
                continue; // x, y, s with d(x,s) = d(y,s) = c
            }
            // z: d(z,x) = 2, d(z,y) = dd - 2, d(z,s) = c
            if !(metric(2, dd - 2, dd) && metric(2, c, c) && metric(dd - 2, c, c)) {
                ok = false;
            }
        }
    }
    println!("(H2) construction for M_5 (Section 3.1): {}", ok);
    let mut ok = true;
    for c in 1..=3 {
        // D = 2: z with d(z,x) = d(z,y) = 1, d(z,s) = c
        if m3.allowed(2, c, c) && !(m3.allowed(1, c, c) && m3.allowed(1, 1, 2)) {
            ok = false;
        }
        // D = 3 needs c = 2
        if m3.allowed(3, c, c) && c != 2 {
            ok = false;
        }
    }
    // D = 3, c = 2: z with d(z,s) = 2, d(z,x) = 1, d(z,y) = 2, and (2,2,e) for two points s, s'
    if !(m3.allowed(1, 2, 2) && m3.allowed(2, 2, 2) && m3.allowed(1, 2, 3) && (1..=3).all(|e| m3.allowed(2, 2, e))) {
        ok = false;
    }
    println!("(H2) construction for M_3^c (Section 3.3): {}", ok);
}

fn window_54(m3 : &Class, k : usize) -> Result<(), String> {
    // points: x_i = i, y_i = k + i, x'_i = 2k + i, w = 3k (indices 0..k-1)
    let n = 3 * k + 1;
    let mut d = vec![vec![0usize; n]; n];
    let adj = |i : usize, j : usize| (i + 1) % k == j || (j + 1) % k == i;
    let mut set = |i : usize, j : usize, v : usize| {
        d[i][j] = v;
        d[j][i] = v;
    };
    for i in 0..k {
        for j in 0..k {
            if i != j {
                let v = if adj(i, j) { 1 } else { 2 };
                set(i, j, v);
                set(k + i, k + j, v);
                set(2 * k + i, 2 * k + j, 1);
            }
            // d(x_i, y_j) = 3 if j = i or j = i - 1
            let v = if j == i || (j + 1) % k == i { 3 } else { 2 };
            set(i, k + j, v);
            set(2 * k + i, k + j, v);
            set(2 * k + i, j, 1);
        }
        set(3 * k, i, 2);
        set(3 * k, 2 * k + i, 3);
        set(3 * k, k + i, 1);
    }
    for i in 0..n {
        for j in i + 1..n {
            for l in j + 1..n {
                if !m3.allowed(d[i][j], d[j][l], d[i][l]) {
                    return Err(format!("triangle {:?} at {}, {}, {}", (d[i][j], d[j][l], d[i][l]), i, j, l));
                }
            }
        }
    }
    // order: x < x' < y < w
    let rank = |p : usize| -> usize {
        if p < k {
            p
        } else if p < 2 * k {
            2 * k + (p - k)
        } else if p < 3 * k {
            k + (p - 2 * k)
        } else {
            3 * k
        }
    };
    let x = |i : usize| i % k;
    let y = |i : usize| k + (i % k);
    let xp = |i : usize| 2 * k + (i % k);
    let w = 3 * k;
    let mut vk = Vector::new();
    for i in 0..k {
        add_to(&mut vk, (x(i), y(i)), 1);
        add_to(&mut vk, (x(i), y(i + k - 1)), -1);
    }
    if !is_balanced(&vk) {
        return Err("v_k is not balanced".to_string());
    }
    let mut prods = Vec::new();
    for i in 0..k {
        prods.push(Prod { coef : 1, x : x(i), x2 : xp(i), y : y(i), y2 : y(i + k - 1) });
    }
    for j in 0..k {
        prods.push(Prod { coef : 1, x : xp(j), x2 : xp(j + 1), y : y(j), y2 : w });
    }
    if !diff(&vk, &expand(&prods)).is_empty() {
        return Err("identity fails".to_string());
    }
    for p in &prods {
        // cog: inner distances 1 (the only twin colour), cross distances 3, order
        if d[p.x][p.x2] != 1 || d[p.y][p.y2] != 1 {
            return Err("inner distance is not 1".to_string());
        }
        for &(a, b) in &[(p.x, p.y), (p.x, p.y2), (p.x2, p.y), (p.x2, p.y2)] {
            if d[a][b] != 3 || rank(a) >= rank(b) {
                return Err("cross distance or order".to_string());
            }
        }
    }
    Ok(())
}

/// The rule of Section 3.3 of proof/05: B_1 = B_0 + 2 points, B_2 = B_0 + 2
/// points, |B_0| <= 3, all structures; check that the rule gives a member.
fn amalgamation_m3c(m3 : &Class) {
    // all colourings of a set of n points with all triangles allowed
    fn all_spaces(m3 : &Class, n : usize) -> Vec<Vec<Vec<usize>>> {
        let pairs : Vec<(usize, usize)> = (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).collect();
        let mut out = Vec::new();
        let mut d = vec![vec![0usize; n]; n];
        fn rec(m3 : &Class, n : usize, pairs : &[(usize, usize)], i : usize, d : &mut Vec<Vec<usize>>, out : &mut Vec<Vec<Vec<usize>>>) {
            if i == pairs.len() {
                for a in 0..n {
                    for b in a + 1..n {
                        for c in b + 1..n {
                            if !m3.allowed(d[a][b], d[b][c], d[a][c]) {
                                return;
                            }
                        }
                    }
                }
                out.push(d.clone());
                return;
            }
            let (a, b) = pairs[i];
            for v in 1..=3 {
                d[a][b] = v;
                d[b][a] = v;
                rec(m3, n, pairs, i + 1, d, out);
            }
        }
        rec(m3, n, &pairs, 0, &mut d, &mut out);
        out
    }
    let mut total = 0u64;
    let mut bad = 0u64;
    for b0 in 0..=3 {
        let n = b0 + 2;
        let sp = all_spaces(m3, n);
        // group by the structure on the first b0 points
        let mut groups : HashMap<Vec<usize>, Vec<usize>> = HashMap::new();
        for (idx, d) in sp.iter().enumerate() {
            let mut key = Vec::new();
            for a in 0..b0 {
                for b in a + 1..b0 {
                    key.push(d[a][b]);
                }
            }
            groups.entry(key).or_default().push(idx);
        }
        for (_, g) in &groups {
            for &i1 in g {
                for &i2 in g {
                    total += 1;
                    let d1 = &sp[i1];
                    let d2 = &sp[i2];
                    // amalgam on b0 + 4 points: B_0 = 0..b0, x = b0, b0+1 from d1, y = b0+2, b0+3 from d2
                    let m = b0 + 4;
                    let mut d = vec![vec![0usize; m]; m];
                    let map1 = |i : usize| i; // 0..b0+2
                    let map2 = |i : usize| if i < b0 { i } else { i + 2 };
                    for a in 0..n {
                        for b in 0..n {
                            if a != b {
                                d[map1(a)][map1(b)] = d1[a][b];
                                d[map2(a)][map2(b)] = d2[a][b];
                            }
                        }
                    }
                    for x in b0..b0 + 2 {
                        for y in b0 + 2..b0 + 4 {
                            let one = (0..b0).any(|b| d[x][b] == 3 && d[y][b] == 3);
                            let v = if one { 1 } else { 2 };
                            d[x][y] = v;
                            d[y][x] = v;
                        }
                    }
                    let mut good = true;
                    for a in 0..m {
                        for b in a + 1..m {
                            for c in b + 1..m {
                                if !m3.allowed(d[a][b], d[b][c], d[a][c]) {
                                    good = false;
                                }
                            }
                        }
                    }
                    if !good {
                        bad += 1;
                    }
                }
            }
        }
    }
    println!(
        "amalgamation rule of proof/05, Section 3.3 (|B_0| <= 3, two new points on each side): {} amalgams, {} not in the age",
        total, bad
    );
}

// ---------------------------------------------------------------- sim05

/// The proofs of proof/05 for M_5 (r = 1, 2) and M_3^c (r = 1, 3), with the
/// colours that the proofs prescribe.
fn sim05(runs : usize, seed : u64) {
    let mut rng = Rng(seed | 1);
    let u5 = metric_class(5);
    let m3 = m3c();
    let cases : Vec<(&Class, usize, &str)> = vec![
        (&u5, 1, "M_5 r=1 (Thm 5.7 + Prop 5.5)"),
        (&u5, 2, "M_5 r=2 (Thm 5.7)"),
        (&u5, 3, "M_5 r=3 (Prop 5.2)"),
        (&u5, 4, "M_5 r=4 (Prop 5.2)"),
        (&u5, 5, "M_5 r=5 (Prop 5.2)"),
        (&m3, 1, "M_3^c r=1 (Prop 5.8)"),
        (&m3, 2, "M_3^c r=2 (Prop 5.3)"),
        (&m3, 3, "M_3^c r=3 (Prop 5.9)"),
    ];
    for (cl, r, name) in cases {
        let mut done = 0;
        let mut fails = 0;
        let mut atoms = 0usize;
        let mut tries = 0;
        while done < runs && tries < 50 * runs {
            tries += 1;
            let n = nmin() + rng.below(nspan());
            let Some((mut sp, mut u)) = random_instance(cl, r, n, &mut rng) else { continue };
            atoms += left_atoms(&u).len() + right_atoms(&u).len();
            let res = if cl.k == 5 {
                proof05_m5(cl, r, &mut sp, &mut u, &mut rng)
            } else {
                proof05_m3(cl, r, &mut sp, &mut u, &mut rng)
            };
            done += 1;
            if let Err(e) = res {
                fails += 1;
                if fails <= 3 {
                    println!("  {}: FAILURE: {}", name, e);
                }
            }
        }
        println!("{}: {} random balanced vectors (average {:.1} atoms), {} failures", name, done, atoms as f64 / done.max(1) as f64, fails);
    }
}

/// all points, alive
fn all_alive(sp : &mut Space) {
    for p in 0..sp.len() {
        sp.alive[p] = true;
    }
}

/// Products of proof/05 for M_5: (R1) or (R2). Checks the conditions, and for
/// (R2) builds the point m and checks it.
fn check_r1_r2(cl : &Class, r : usize, sp : &mut Space, p : &Prod, rng : &mut Rng) -> Result<(), String> {
    check_square(sp, r, p)?;
    if p.x == p.x2 || p.y == p.y2 {
        return Ok(());
    }
    let a = sp.c(p.x, p.x2);
    let b = sp.c(p.y, p.y2);
    if a <= 2 && b <= 2 {
        return Ok(()); // (R1)
    }
    if r == 2 && ((a <= 2 && b <= 4) || (b <= 2 && a <= 4)) {
        // (R2): build m
        let saved : Vec<bool> = sp.alive.clone();
        for q in 0..sp.len() {
            sp.alive[q] = false;
        }
        for &q in &[p.x, p.x2, p.y, p.y2] {
            sp.alive[q] = true;
        }
        let res = if a <= 2 {
            let pre = [(p.x, 2), (p.x2, 2), (p.y, 2), (p.y2, b - 2)];
            sp.add_point(cl, &pre, &[p.x, p.x2], &[], rng, None).map(|_| ())
        } else {
            let pre = [(p.y, 2), (p.y2, 2), (p.x, 2), (p.x2, a - 2)];
            sp.add_point(cl, &pre, &[], &[p.y, p.y2], rng, None).map(|_| ())
        };
        let n = sp.len();
        sp.alive = saved;
        if sp.alive.len() < n {
            sp.alive.push(false);
        }
        return res;
    }
    Err(format!("product with inner distances {} and {} is not covered by (R1), (R2) for r = {}", a, b, r))
}

fn proof05_m5(cl : &Class, r : usize, sp : &mut Space, u : &mut Vector, rng : &mut Rng) -> Result<(), String> {
    all_alive(sp);
    let lemma51 = |sp : &Space, p : &Prod| -> Result<(), String> {
        // Lemma 5.1 window: lines with steps <= 2 and cross distance r;
        // needs (c(z,z'), r, r) metric for distances up to the inner ones.
        check_square(sp, r, p)?;
        let a = sp.c(p.x, p.x2);
        let b = sp.c(p.y, p.y2);
        for dd in 1..=a.max(b) {
            if !metric(dd, r, r) {
                return Err("Lemma 5.1 window is not metric".to_string());
            }
        }
        Ok(())
    };
    if r >= 3 {
        // Prop 5.2: w above all, distance r to the support
        let at : Vec<usize> = left_atoms(u).into_iter().chain(right_atoms(u)).collect::<HashSet<_>>().into_iter().collect();
        let pre : Vec<(usize, usize)> = at.iter().map(|&p| (p, r)).collect();
        let all : Vec<usize> = sp.alive_points();
        let w = sp.add_point(cl, &pre, &all, &[], rng, None)?;
        let prods = cone_left(u, w);
        for p in &prods {
            lemma51(sp, p)?;
        }
        check_step(sp, r, u, &Vector::new(), &prods)?;
        return Ok(());
    }
    // truncated copies of the right atoms, above all points
    for p in right_atoms(u) {
        let all : Vec<usize> = sp.alive_points();
        let cap = if mutate() == 1 { 5 } else { 4 };
        let pre : Vec<(usize, usize)> = all.iter().filter(|&&y| y != p).map(|&y| (y, sp.c(p, y).min(cap))).chain(std::iter::once((p, 2))).collect();
        let g = sp.add_point(cl, &pre, &all, &[], rng, None)?;
        let old = u.clone();
        let prods = replace_right(u, p, g);
        for q in &prods {
            check_r1_r2(cl, r, sp, q, rng)?;
        }
        check_step(sp, r, &old, u, &prods)?;
    }
    if r == 2 {
        // truncated copies of the left atoms, below all points
        for x in left_atoms(u) {
            let all : Vec<usize> = sp.alive_points();
            let pre : Vec<(usize, usize)> = all.iter().filter(|&&y| y != x).map(|&y| (y, sp.c(x, y).min(4))).chain(std::iter::once((x, 2))).collect();
            let f = sp.add_point(cl, &pre, &[], &all, rng, None)?;
            let old = u.clone();
            let prods = replace_left(u, x, f);
            for q in &prods {
                check_r1_r2(cl, r, sp, q, rng)?;
            }
            check_step(sp, r, &old, u, &prods)?;
        }
    }
    // the centre w
    let rr = right_atoms(u);
    for (i, &p) in rr.iter().enumerate() {
        for &q in &rr[i + 1..] {
            if sp.c(p, q) > 4 {
                return Err("right atoms at distance 5 after the truncated copies".to_string());
            }
        }
    }
    let ll = left_atoms(u);
    let all : Vec<usize> = sp.alive_points();
    let w = if r == 1 {
        // Prop 5.5: 2 on R, 3 on L minus R; other points by completion
        let mut pre : Vec<(usize, usize)> = rr.iter().map(|&p| (p, 2)).collect();
        for &x in &ll {
            if !rr.contains(&x) {
                pre.push((x, 3));
            }
        }
        sp.add_point(cl, &pre, &all, &[], rng, None)?
    } else {
        // Thm 5.7 r = 2: 2 on R, 3 on all other current points
        let pre : Vec<(usize, usize)> = all.iter().map(|&p| (p, if rr.contains(&p) { 2 } else { 3 })).collect();
        sp.add_point(cl, &pre, &all, &[], rng, None)?
    };
    let mut es : Vec<usize> = Vec::new();
    for x in left_atoms(u) {
        let ps = partners_left(u, x);
        let rr = right_atoms(u);
        let e = if r == 1 {
            let mut pre : Vec<(usize, usize)> = ps.iter().map(|&p| (p, 1)).collect();
            pre.push((w, 1));
            pre.push((x, 2));
            sp.add_point(cl, &pre, &[], &rr, rng, None)?
        } else {
            let two : HashSet<usize> = ps.iter().copied().chain([x, w]).chain(es.iter().copied()).collect();
            let all : Vec<usize> = sp.alive_points();
            let pre : Vec<(usize, usize)> = all.iter().map(|&p| (p, if two.contains(&p) { 2 } else { 3 })).collect();
            sp.add_point(cl, &pre, &[], &rr, rng, None)?
        };
        es.push(e);
        let old = u.clone();
        let prods = replace_left(u, x, e);
        for q in &prods {
            check_r1_r2(cl, r, sp, q, rng)?;
        }
        check_step(sp, r, &old, u, &prods)?;
    }
    // the cone with w
    for x in left_atoms(u) {
        if sp.c(x, w) != r || !sp.less(x, w) {
            return Err("w is not a common partner of the left atoms".to_string());
        }
    }
    let prods = cone_left(u, w);
    for q in &prods {
        // (R1)
        if q.x != q.x2 && sp.c(q.x, q.x2) > 2 {
            return Err("final product: left inner distance > 2".to_string());
        }
        if sp.c(q.y, q.y2) > 2 {
            return Err("final product: right inner distance > 2".to_string());
        }
    }
    check_step(sp, r, u, &Vector::new(), &prods)?;
    Ok(())
}

fn proof05_m3(cl : &Class, r : usize, sp : &mut Space, u : &mut Vector, rng : &mut Rng) -> Result<(), String> {
    all_alive(sp);
    // products: inner distances must be <= 2 for r = 1 ((R1') and (R2')),
    // and exactly 1 for r = 3
    let check_prod = |sp : &Space, q : &Prod| -> Result<(), String> {
        check_square(sp, r, q)?;
        if q.x == q.x2 || q.y == q.y2 {
            return Ok(());
        }
        let a = sp.c(q.x, q.x2);
        let b = sp.c(q.y, q.y2);
        match r {
            1 if a <= 2 && b <= 2 => Ok(()),
            3 if a == 1 && b == 1 => Ok(()),
            2 => Ok(()),
            _ => Err(format!("product with inner distances {}, {} for r = {}", a, b, r)),
        }
    };
    if r == 2 {
        let at : Vec<usize> = left_atoms(u).into_iter().chain(right_atoms(u)).collect::<HashSet<_>>().into_iter().collect();
        let pre : Vec<(usize, usize)> = at.iter().map(|&p| (p, 2)).collect();
        let all : Vec<usize> = sp.alive_points();
        let w = sp.add_point(cl, &pre, &all, &[], rng, None)?;
        let prods = cone_left(u, w);
        check_step(sp, r, u, &Vector::new(), &prods)?;
        return Ok(());
    }
    if r == 1 {
        for p in right_atoms(u) {
            let all : Vec<usize> = sp.alive_points();
            let pre : Vec<(usize, usize)> = all.iter().filter(|&&y| y != p).map(|&y| (y, sp.c(p, y).min(2))).chain(std::iter::once((p, 1))).collect();
            let g = sp.add_point(cl, &pre, &all, &[], rng, None)?;
            let old = u.clone();
            let prods = replace_right(u, p, g);
            for q in &prods {
                check_prod(sp, q)?;
            }
            check_step(sp, r, &old, u, &prods)?;
        }
        for x in left_atoms(u) {
            let all : Vec<usize> = sp.alive_points();
            let pre : Vec<(usize, usize)> = all.iter().filter(|&&y| y != x).map(|&y| (y, sp.c(x, y).min(2))).chain(std::iter::once((x, 1))).collect();
            let f = sp.add_point(cl, &pre, &[], &all, rng, None)?;
            let old = u.clone();
            let prods = replace_left(u, x, f);
            for q in &prods {
                check_prod(sp, q)?;
            }
            check_step(sp, r, &old, u, &prods)?;
        }
        let at : Vec<usize> = left_atoms(u).into_iter().chain(right_atoms(u)).collect();
        let pre : Vec<(usize, usize)> = at.iter().map(|&p| (p, 1)).collect();
        let all : Vec<usize> = sp.alive_points();
        let w = sp.add_point(cl, &pre, &all, &[], rng, None)?;
        let prods = cone_left(u, w);
        for q in &prods {
            check_prod(sp, q)?;
        }
        check_step(sp, r, u, &Vector::new(), &prods)?;
        return Ok(());
    }
    // r = 3, Proposition 5.9
    // (A) right atoms
    for p in right_atoms(u) {
        let ps = partners_right(u, p);
        let all : Vec<usize> = sp.alive_points();
        let mut pre : Vec<(usize, usize)> = Vec::new();
        for &y in &all {
            if y == p {
                pre.push((y, 1));
            } else if ps.contains(&y) {
                pre.push((y, 3));
            } else {
                pre.push((y, sp.c(p, y).min(2)));
            }
        }
        let g = sp.add_point(cl, &pre, &all, &[], rng, None)?;
        let old = u.clone();
        let prods = replace_right(u, p, g);
        for q in &prods {
            check_prod(sp, q)?;
        }
        check_step(sp, r, &old, u, &prods)?;
    }
    let rr = right_atoms(u);
    for (i, &p) in rr.iter().enumerate() {
        for &q in &rr[i + 1..] {
            if sp.c(p, q) > 2 {
                return Err("(A): right atoms at distance 3".to_string());
            }
        }
    }
    if left_atoms(u).iter().any(|x| rr.contains(x)) {
        return Err("(A): a point is a left and a right atom".to_string());
    }
    // (B) left atoms
    let mut news : Vec<usize> = Vec::new();
    let lefts = left_atoms(u);
    for (idx, &x) in lefts.iter().enumerate() {
        let ps = partners_left(u, x);
        let rr = right_atoms(u);
        let mut pre : Vec<(usize, usize)> = vec![(x, 1)];
        for &q in &rr {
            pre.push((q, if ps.contains(&q) { 3 } else { 2 }));
        }
        for &y in &lefts[idx + 1..] {
            let one = ps.iter().any(|&p| sp.c(y, p) == 3) && mutate() != 2;
            pre.push((y, if one { 1 } else { 2 }));
        }
        for &z in &news {
            pre.push((z, 1));
        }
        let e = sp.add_point(cl, &pre, &[], &rr, rng, None)?;
        news.push(e);
        let old = u.clone();
        let prods = replace_left(u, x, e);
        for q in &prods {
            check_prod(sp, q)?;
        }
        check_step(sp, r, &old, u, &prods)?;
    }
    // (C) centre
    let ll = left_atoms(u);
    let rr = right_atoms(u);
    let mut pre : Vec<(usize, usize)> = ll.iter().map(|&p| (p, 3)).collect();
    pre.extend(rr.iter().map(|&p| (p, 1)));
    let all : Vec<usize> = sp.alive_points();
    let w = sp.add_point(cl, &pre, &all, &[], rng, None)?;
    let prods = cone_left(u, w);
    for q in &prods {
        check_prod(sp, q)?;
    }
    check_step(sp, r, u, &Vector::new(), &prods)?;
    Ok(())
}

// ---------------------------------------------------------------- conditions

fn report_class(cl : &Class, maxlen : usize, verbose : bool) -> (usize, usize) {
    let tw = cl.twins();
    let univ : Vec<usize> = (1..=cl.k).filter(|&t| (1..=cl.k).all(|c| cl.allowed(t, t, c))).collect();
    let mut good = 0;
    // (P_*): every colour is joined by a twin path (no restriction on colours)
    let allm : Vec<bool> = (0..=cl.k).map(|c| c >= 1).collect();
    let pstar = (1..=cl.k).all(|c| find_path(cl, &allm, &tw, c, maxlen).is_some());
    let mut line = format!("{}: twin colours {:?}, universal colours {:?}, P_* {} |", cl.name, tw, univ, pstar);
    for r in 1..=cl.k {
        let p = condition_p(cl, r, maxlen);
        let ch = chain(cl, r);
        let ok = p.is_ok() && ch.is_some();
        if ok {
            good += 1;
        }
        let ps = match p {
            Ok(()) => "P".to_string(),
            Err(c) => format!("P fails? (colour {} not found)", c),
        };
        let cs = match &ch {
            Some(v) if v.is_empty() => "cone".to_string(),
            Some(v) => format!("{} rounds {:?}", v.len(), v),
            None => "no chain".to_string(),
        };
        if verbose {
            line += &format!(" r={}: {}, {};", r, ps, cs);
        } else {
            let short = match &ch {
                Some(v) => format!("{}", v.len()),
                None => "-".to_string(),
            };
            line += &format!(" r={}:{}{}", r, if p.is_ok() { "" } else { "P?" }, short);
        }
    }
    println!("{}", line);
    (good, cl.k)
}

fn conditions(dmax : usize, umax : usize) {
    println!("== metric classes U_delta (all finite metric spaces with distances 1..delta)");
    for delta in 1..=umax {
        let cl = metric_class(delta);
        let (g, k) = report_class(&cl, 2 + delta, delta <= 8);
        if g != k {
            println!("   U_{}: the conditions fail for {} colours", delta, k - g);
        }
    }
    println!("== M_3^c");
    report_class(&m3c(), 8, true);
    println!("== Cherlin's primitive classes (distinct triangle sets), delta <= {}", dmax);
    let list = cherlin_primitive(dmax);
    let mut seen : HashSet<Vec<bool>> = HashSet::new();
    let mut classes = 0;
    let mut all_good = 0;
    let mut bad : Vec<String> = Vec::new();
    for (delta, k1, k2, c0, c1, case) in list {
        let cl = cherlin_class(delta, k1, k2, c0, c1);
        if !seen.insert(cl.key()) {
            continue;
        }
        classes += 1;
        print!("[{}] ", case);
        let (g, k) = report_class(&cl, 2 * delta + 2, delta <= 4);
        if g == k {
            all_good += 1;
        } else {
            bad.push(cl.name.clone());
        }
    }
    println!(
        "Cherlin primitive classes with delta <= {}: {} distinct classes, conditions hold for all r in {}; not for: {:?}",
        dmax, classes, all_good, bad
    );
}

/// The bipartite classes A^delta_(infinity, 0, C0, 2 delta + 1) with
/// C0 > 2 delta + 3 ([ABH], Section 6): no triangle with odd perimeter.
fn bipartite(dmax : usize) {
    let mut seen : HashSet<Vec<bool>> = HashSet::new();
    let mut n = 0;
    let mut good = 0;
    for delta in 3..=dmax {
        for c0 in (2 * delta + 4)..=(3 * delta + 2) {
            if c0 % 2 != 0 {
                continue;
            }
            let cl = Class::from_fn(&format!("B^{}_(C0={})", delta, c0), delta, |a, b, c| {
                cherlin_allowed(1000, 0, c0, 2 * delta + 1, a, b, c)
            });
            if !seen.insert(cl.key()) {
                continue;
            }
            n += 1;
            // the colours inside one part are the even colours
            let even : Vec<bool> = (0..=cl.k).map(|c| c >= 1 && c % 2 == 0).collect();
            let tw = cl.twins();
            let pstar = (1..=cl.k).filter(|c| c % 2 == 0).all(|c| find_path(&cl, &even, &tw, c, 2 * delta + 2).is_some());
            let mut line = format!("{}: twin colours {:?}, P_* (even colours) {} |", cl.name, tw, pstar);
            let mut ok_all = pstar;
            for r in 1..=cl.k {
                let p = condition_p(&cl, r, 2 * delta + 2);
                let ch = chain_from(&cl, r, &even);
                if p.is_err() || ch.is_none() {
                    ok_all = false;
                }
                line += &format!(" r={}:{}{}", r, if p.is_ok() { "" } else { "P?" }, match &ch { Some(v) => format!("{}", v.len()), None => "-".to_string() });
                if delta <= 4 {
                    line += &format!("{:?}", ch.unwrap_or_default());
                }
            }
            println!("{}", line);
            if ok_all {
                good += 1;
            }
        }
    }
    println!("bipartite classes with delta <= {}: {} distinct classes, (P_r) and (CH_r) for all r in {}", dmax, n, good);
}

fn cherlin_list(dmax : usize) {
    let list = cherlin_primitive(dmax);
    let mut seen : HashSet<Vec<bool>> = HashSet::new();
    for (delta, k1, k2, c0, c1, case) in list {
        let cl = cherlin_class(delta, k1, k2, c0, c1);
        let new = seen.insert(cl.key());
        // the triangle (delta, delta, a) for some a
        let dda = (1..=delta).any(|a| cl.allowed(delta, delta, a));
        println!("delta {} K1 {} K2 {} C0 {} C1 {} case {} | new class: {} | some delta-delta-a allowed: {} | twins {:?}", delta, k1, k2, c0, c1, case, new, dda, cl.twins());
    }
}

// ---------------------------------------------------------------- simA

fn sim_a(runs : usize, seed : u64, dmax : usize) {
    let mut rng = Rng(seed | 1);
    let mut classes : Vec<Class> = Vec::new();
    for delta in 3..=12 {
        classes.push(metric_class(delta));
    }
    classes.push(m3c());
    let mut seen : HashSet<Vec<bool>> = HashSet::new();
    for (delta, k1, k2, c0, c1, _) in cherlin_primitive(dmax) {
        let cl = cherlin_class(delta, k1, k2, c0, c1);
        if seen.insert(cl.key()) {
            classes.push(cl);
        }
    }
    let mut total = 0;
    let mut total_fail = 0;
    for cl in &classes {
        let mut line = format!("{}:", cl.name);
        for r in 1..=cl.k {
            let Some(ch) = chain(cl, r) else {
                line += &format!(" r={} no chain;", r);
                continue;
            };
            let mut done = 0;
            let mut fails = 0;
            let mut tries = 0;
            let mut first_err = String::new();
            let mut atoms = 0usize;
            while done < runs && tries < 30 * runs {
                tries += 1;
                let n = nmin() + rng.below(nspan());
                let Some((mut sp, mut u)) = random_instance(cl, r, n, &mut rng) else { continue };
                done += 1;
                atoms += left_atoms(&u).len() + right_atoms(&u).len();
                if let Err(e) = run_centre(cl, r, &ch, &mut sp, &mut u, &mut rng) {
                    fails += 1;
                    if first_err.is_empty() {
                        first_err = e;
                    }
                }
            }
            total += done;
            total_fail += fails;
            line += &format!(" r={} {}/{} ({:.1} atoms)", r, done - fails, done, atoms as f64 / done.max(1) as f64);
            if fails > 0 {
                line += &format!(" (FAIL: {})", first_err);
            }
            line += ";";
        }
        println!("{}", line);
    }
    println!("total runs {}, failures {}", total, total_fail);
}

/// The centre algorithm on the bipartite classes (colours only; the order of
/// the simulation is free, the convex order is treated by hand in the report).
fn sim_b(runs : usize, seed : u64, dmax : usize) {
    let mut rng = Rng(seed | 1);
    let mut total = 0;
    let mut fails_total = 0;
    let mut seen : HashSet<Vec<bool>> = HashSet::new();
    for delta in 3..=dmax {
        for c0 in (2 * delta + 4)..=(3 * delta + 2) {
            if c0 % 2 != 0 {
                continue;
            }
            let cl = Class::from_fn(&format!("B^{}_(C0={})", delta, c0), delta, |a, b, c| {
                cherlin_allowed(1000, 0, c0, 2 * delta + 1, a, b, c)
            });
            if !seen.insert(cl.key()) {
                continue;
            }
            let even : Vec<bool> = (0..=cl.k).map(|c| c >= 1 && c % 2 == 0).collect();
            let mut line = format!("{}:", cl.name);
            for r in 1..=cl.k {
                let Some(ch) = chain_from(&cl, r, &even) else {
                    line += &format!(" r={} no chain;", r);
                    continue;
                };
                let mut done = 0;
                let mut fails = 0;
                let mut tries = 0;
                let mut first_err = String::new();
                while done < runs && tries < 30 * runs {
                    tries += 1;
                    let n = nmin() + rng.below(nspan());
                    let Some((mut sp, mut u)) = random_instance_b(&cl, r, n, &mut rng, true) else { continue };
                    done += 1;
                    // in the first round the side that is not replaced lies in one part
                    if let Err(e) = run_centre(&cl, r, &ch, &mut sp, &mut u, &mut rng) {
                        fails += 1;
                        if first_err.is_empty() {
                            first_err = e;
                        }
                    }
                }
                total += done;
                fails_total += fails;
                line += &format!(" r={} {}/{}", r, done - fails, done);
                if fails > 0 {
                    line += &format!(" (FAIL: {})", first_err);
                }
                line += ";";
            }
            println!("{}", line);
        }
    }
    println!("total runs {}, failures {}", total, fails_total);
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let num = |i : usize, d : u64| -> u64 { args.get(i).and_then(|s| s.parse().ok()).unwrap_or(d) };
    match cmd {
        "check05" => check05(),
        "sim05" => sim05(num(2, 200) as usize, num(3, 1)),
        "conditions" => conditions(num(2, 8) as usize, num(3, 20) as usize),
        "simA" => sim_a(num(2, 30) as usize, num(3, 1), num(4, 6) as usize),
        "path" => {
            // path DELTA K1 K2 C0 C1 R C MAXLEN: a twin path inside N_R for the colour C (R = 0: no restriction)
            let v : Vec<usize> = (2..10).map(|i| num(i, 0) as usize).collect();
            let cl = cherlin_class(v[0], v[1], v[2], v[3], v[4]);
            let nr : Vec<bool> = if v[5] == 0 { (0..=cl.k).map(|c| c >= 1).collect() } else { cl.nset(v[5]) };
            match find_path(&cl, &nr, &cl.twins(), v[6], v[7]) {
                Some(m) => {
                    println!("{}: found a structure with {} points:", cl.name, m.len());
                    for row in m {
                        println!("  {:?}", row);
                    }
                }
                None => println!("{}: not found", cl.name),
            }
        }
        "simB" => sim_b(num(2, 20) as usize, num(3, 1), num(4, 6) as usize),
        "bipartite" => bipartite(num(2, 8) as usize),
        "cherlin_list" => cherlin_list(num(2, 5) as usize),
        _ => {
            eprintln!("commands: check05 | sim05 RUNS SEED | conditions DMAX | simA RUNS SEED DMAX | cherlin_list DMAX");
        }
    }
}
