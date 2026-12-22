//! Independent checks for the referee report
//! proof/15b-eppa-rationals-unordered-check.md.
//!
//! A structure of K_Q (k = 2) or K_P (k = 3) on a finite set of points is a
//! function that maps every "slot" (e, f), with e a 2-set, f a k-set and
//! e, f disjoint, to a point of f. For K_Q the point is the first point of
//! the orientation of f; for K_P it is the chosen point. A bijection phi
//! transports a slot (e, f) to (phi(e), phi(f)) and a value u to phi(u), in
//! both cases. Every function is a member of the class.
//!
//! The code does not use Lemma 5.1 of [15b]. Existence questions are solved
//! by a generic solver for constraints "val(t) = phi(val(s))" with phi a
//! bijection from f_s onto f_t (propagation in each connected component).
//!
//! Part 1. Permutations of n points that preserve some member: cycle types
//!         (K_Q, n = 4..7; K_P, n = 5..7). Compare with check B and D of the
//!         author.
//! Part 2. Example 3.1: (a) the six duo conditions are realisable on
//!         {z, x, y, w, w1, x1, y1}; (b) with a new point z', the twelve
//!         conditions of Lemma 3.1 are not realisable; (c) control: without
//!         the conditions of P3, realisable; (d) with z' = z the conditions
//!         of Lemma 3.1 are realisable (they are the duo conditions).
//! Part 3. The constructions of [15b] simulated on random finite data:
//!         (a) the twin pair construction in the proof of LS (Prop. 2.6,
//!             2.8), K_Q and K_P;
//!         (b) the switch construction in the duo criterion of Example 3.1
//!             (K_Q);
//!         (c) the switch construction in the proof of (LP_1) (Prop. 3.5),
//!             K_Q and K_P;
//!         (d) naturality of the twin extensions over S = {s} (Prop. 2.6,
//!             2.8): (g A)^+ = g (A^+) for permutations g fixing s and z.
//! Part 4. Lemma 2.5: free twin extensions of random Gamma-two-graphs
//!         (Gamma = Z/3, Z/4, Z/2 x Z/2) and of random switching
//!         hypergraphs (r = 2, 3) satisfy the axioms.
//!
//! Run: cargo run --release --example check15b_independent

use std::collections::{BTreeSet, HashMap, VecDeque};

type Slot = (u32, u32);

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn bits(m: u32) -> Vec<usize> {
    (0..32).filter(|i| m >> i & 1 == 1).collect()
}

fn combos(pts: &[usize], k: usize) -> Vec<u32> {
    let mut out = Vec::new();
    let n = pts.len();
    for mask in 0u32..(1u32 << n) {
        if mask.count_ones() as usize == k {
            let mut m = 0u32;
            for i in 0..n {
                if mask >> i & 1 == 1 {
                    m |= 1 << pts[i];
                }
            }
            out.push(m);
        }
    }
    out
}

fn slots_in(pts: &[usize], k: usize) -> Vec<Slot> {
    let mut out = Vec::new();
    for e in combos(pts, 2) {
        for f in combos(pts, k) {
            if e & f == 0 {
                out.push((e, f));
            }
        }
    }
    out
}

fn map_mask(m: u32, phi: &dyn Fn(usize) -> usize) -> u32 {
    bits(m).into_iter().map(|i| 1u32 << phi(i)).fold(0, |a, b| a | b)
}

fn map_slot(s: Slot, phi: &dyn Fn(usize) -> usize) -> Slot {
    (map_mask(s.0, phi), map_mask(s.1, phi))
}

// ---------------------------------------------------------------- solver

/// Constraints val(t) = phi(val(s)); phi given as a list of pairs (u, phi(u))
/// for u in f_s.
struct Csp {
    idx: HashMap<Slot, usize>,
    slots: Vec<Slot>,
    adj: Vec<Vec<(usize, Vec<(usize, usize)>)>>,
}

impl Csp {
    fn new(pts: &[usize], k: usize) -> Csp {
        let slots = slots_in(pts, k);
        let idx = slots.iter().cloned().enumerate().map(|(i, s)| (s, i)).collect();
        let adj = vec![Vec::new(); slots.len()];
        Csp { idx, slots, adj }
    }
    /// Add val(phi(s)) = phi(val(s)) for every slot s inside the point set
    /// `dom`, where phi is a bijection defined on dom.
    fn add_iso(&mut self, dom: &[usize], phi: &dyn Fn(usize) -> usize, k: usize) {
        for s in slots_in(dom, k) {
            let t = map_slot(s, phi);
            let (i, j) = (self.idx[&s], self.idx[&t]);
            let m: Vec<(usize, usize)> = bits(s.1).into_iter().map(|u| (u, phi(u))).collect();
            let minv: Vec<(usize, usize)> = m.iter().map(|&(a, b)| (b, a)).collect();
            self.adj[i].push((j, m));
            self.adj[j].push((i, minv));
        }
    }
    /// Number of solutions, as log2 if all components have 2 solutions, and
    /// generally as a product; returns None if unsatisfiable.
    fn count(&self) -> Option<f64> {
        let n = self.slots.len();
        let mut comp_done = vec![false; n];
        let mut log_count = 0.0f64;
        for r in 0..n {
            if comp_done[r] {
                continue;
            }
            // collect component
            let mut comp = Vec::new();
            let mut q = VecDeque::new();
            q.push_back(r);
            comp_done[r] = true;
            while let Some(x) = q.pop_front() {
                comp.push(x);
                for (y, _) in &self.adj[x] {
                    if !comp_done[*y] {
                        comp_done[*y] = true;
                        q.push_back(*y);
                    }
                }
            }
            let mut good = 0usize;
            for v0 in bits(self.slots[r].1) {
                let mut val: HashMap<usize, usize> = HashMap::new();
                val.insert(r, v0);
                let mut q = VecDeque::new();
                q.push_back(r);
                let mut ok = true;
                while let Some(x) = q.pop_front() {
                    let vx = val[&x];
                    for (y, m) in &self.adj[x] {
                        let vy = m.iter().find(|&&(a, _)| a == vx).unwrap().1;
                        match val.get(y) {
                            Some(&w) => {
                                if w != vy {
                                    ok = false;
                                }
                            }
                            None => {
                                val.insert(*y, vy);
                                q.push_back(*y);
                            }
                        }
                    }
                    if !ok {
                        break;
                    }
                }
                if ok {
                    good += 1;
                }
            }
            if good == 0 {
                return None;
            }
            log_count += (good as f64).log2();
        }
        Some(log_count)
    }
}

fn perms(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    for p in perms(n - 1) {
        for pos in 0..n {
            let mut q = p.clone();
            q.insert(pos, n - 1);
            out.push(q);
        }
    }
    out
}

fn cycle_type(g: &[usize]) -> Vec<usize> {
    let n = g.len();
    let mut seen = vec![false; n];
    let mut t = Vec::new();
    for i in 0..n {
        if !seen[i] {
            let mut c = 0;
            let mut j = i;
            while !seen[j] {
                seen[j] = true;
                j = g[j];
                c += 1;
            }
            t.push(c);
        }
    }
    t.sort_by(|a, b| b.cmp(a));
    t
}

fn order(g: &[usize]) -> usize {
    fn gcd(a: usize, b: usize) -> usize {
        if b == 0 { a } else { gcd(b, a % b) }
    }
    cycle_type(g).iter().fold(1, |l, &c| l / gcd(l, c) * c)
}

// ------------------------------------------------- explicit structures

#[derive(Clone)]
struct Str {
    val: HashMap<Slot, usize>,
}

fn random_str(pts: &[usize], k: usize, rng: &mut Rng) -> Str {
    let mut val = HashMap::new();
    for s in slots_in(pts, k) {
        let f = bits(s.1);
        val.insert(s, f[rng.below(f.len())]);
    }
    Str { val }
}

/// Is phi (defined on dom) an isomorphism from src|dom onto dst|phi(dom)?
fn is_iso(src: &Str, dst: &Str, dom: &[usize], phi: &dyn Fn(usize) -> usize, k: usize) -> bool {
    slots_in(dom, k).into_iter().all(|s| {
        let t = map_slot(s, phi);
        dst.val[&t] == phi(src.val[&s])
    })
}

fn rename(x: usize, from: usize, to: usize) -> usize {
    if x == from { to } else { x }
}

fn main() {
    let mut all_ok = true;

    // ============================================================ Part 1
    {
        let mut pass = true;
        for (k, name, range) in [(2usize, "K_Q", 4..=7usize), (3, "K_P", 5..=7)] {
            for n in range {
                let pts: Vec<usize> = (0..n).collect();
                let mut types: BTreeSet<Vec<usize>> = BTreeSet::new();
                let mut orders: BTreeSet<usize> = BTreeSet::new();
                for g in perms(n) {
                    let mut csp = Csp::new(&pts, k);
                    let gg = g.clone();
                    csp.add_iso(&pts, &move |x| gg[x], k);
                    if csp.count().is_some() {
                        types.insert(cycle_type(&g));
                        orders.insert(order(&g));
                    }
                }
                println!("1. {}, n = {}: cycle types {:?}", name, n, types);
                println!("1. {}, n = {}: orders {:?}", name, n, orders);
                if k == 2 && orders.iter().any(|o| o % 2 == 0) {
                    pass = false;
                }
                if k == 3 {
                    for t in &types {
                        if t.contains(&3) && t.iter().filter(|&&c| c == 1).count() >= 2 {
                            pass = false;
                        }
                    }
                }
            }
        }
        println!("1. {}", if pass { "PASS" } else { "FAIL" });
        all_ok &= pass;
    }

    // ============================================================ Part 2
    {
        // points
        let (z, x, y, w, w1, x1, y1, zp) = (0usize, 1, 2, 3, 4, 5, 6, 7);
        // a type condition: point b has the type of point a over the set par:
        // the map that fixes par and sends a to b is an isomorphism on
        // par + {a}.
        let cond = |csp: &mut Csp, a: usize, b: usize, par: &[usize]| {
            let mut dom: Vec<usize> = par.to_vec();
            dom.push(a);
            csp.add_iso(&dom, &move |t| rename(t, a, b), 2);
        };
        // duo conditions for P1 = ((x,w),(y,w1)), P2 = ((y,x),(w,x1)),
        // P3 = ((w,y),(x,y1)): b1 type of a1 over {z, a2, b2}; b2 type of a2
        // over {z, a1, b1}.
        let pairs = [((x, w), (y, w1)), ((y, x), (w, x1)), ((w, y), (x, y1))];
        let duo = |csp: &mut Csp| {
            for &((a1, a2), (b1, b2)) in &pairs {
                cond(csp, a1, b1, &[z, a2, b2]);
                cond(csp, a2, b2, &[z, a1, b1]);
            }
        };
        // Lemma 3.1 conditions with a second point zz in place of z'
        let lem = |csp: &mut Csp, zz: usize, which: &[usize]| {
            for &p in which {
                let ((a1, a2), (b1, b2)) = pairs[p];
                let mut par1 = vec![z, zz, a2, b2];
                par1.dedup();
                let mut par2 = vec![z, zz, a1, b1];
                par2.dedup();
                cond(csp, a1, b1, &par1);
                cond(csp, a2, b2, &par2);
            }
        };
        let seven: Vec<usize> = (0..7).collect();
        let eight: Vec<usize> = (0..8).collect();
        let mut c = Csp::new(&seven, 2);
        duo(&mut c);
        let ra = c.count();
        println!("2a. duo conditions on 7 points: log2(#solutions) = {:?}", ra);
        let mut c = Csp::new(&eight, 2);
        duo(&mut c);
        lem(&mut c, zp, &[0, 1, 2]);
        let rb = c.count();
        println!("2b. duo + Lemma 3.1 (P1, P2, P3) with new z': {:?}", rb);
        let mut c = Csp::new(&eight, 2);
        duo(&mut c);
        lem(&mut c, zp, &[0, 1]);
        let rc = c.count();
        println!("2c. control, duo + Lemma 3.1 (P1, P2 only): {:?}", rc);
        let mut c = Csp::new(&seven, 2);
        duo(&mut c);
        lem(&mut c, z, &[0, 1, 2]);
        let rd = c.count();
        println!("2d. duo + Lemma 3.1 (P1, P2, P3) with z' = z: {:?}", rd);
        // only the j = 1 conditions on the 4-sets {z, z', p, q} (author's E)
        let five = [z, zp, x, y, w];
        let mut c = Csp::new(&five, 2);
        cond(&mut c, y, x, &[z, zp, w]);
        cond(&mut c, w, y, &[z, zp, x]);
        cond(&mut c, x, w, &[z, zp, y]);
        let re = c.count();
        println!("2e. j = 1 conditions on X_xy, X_yw, X_xw only: {:?}", re);
        let pass = ra.is_some() && rb.is_none() && rc.is_some() && rd.is_some() && re.is_none();
        println!("2. {}", if pass { "PASS" } else { "FAIL" });
        all_ok &= pass;
    }

    // ============================================================ Part 3
    {
        let mut rng = Rng(0x9e3779b97f4a7c15);
        let mut pass = true;
        let trials = 200;

        // (a) twin pair construction for LS. X = {0..kx-1}, y = kx, D = 0..nd-1,
        // p = nd (a point of A outside D with the type of y over X), p* = nd+1.
        for k in [2usize, 3] {
            let mut ok_all = true;
            for t in 0..trials {
                let kx = t % 3; // |X| = 0, 1, 2
                let nd = kx + 1 + 1 + (t % 2) + if k == 3 { 1 } else { 0 };
                let (yy, p, ps) = (kx, nd, nd + 1);
                let xs: Vec<usize> = (0..kx).collect();
                let apts: Vec<usize> = (0..=nd).collect();
                let mut a = random_str(&apts, k, &mut rng);
                // p gets the type of y over X
                let mut xp = xs.clone();
                xp.push(p);
                for s in slots_in(&xp, k) {
                    if (s.0 | s.1) >> p & 1 == 1 {
                        let src = map_slot(s, &|q| rename(q, p, yy));
                        let v = a.val[&src];
                        a.val.insert(s, rename(v, yy, p));
                    }
                }
                // Y on D + {p*}
                let ypts: Vec<usize> = (0..nd).chain([ps]).collect();
                let mut yv = Str { val: HashMap::new() };
                let in_xyps = |m: u32| bits(m).iter().all(|&q| q < kx || q == yy || q == ps);
                for s in slots_in(&ypts, k) {
                    let u = s.0 | s.1;
                    let has_ps = u >> ps & 1 == 1;
                    let has_y = u >> yy & 1 == 1;
                    let v = if !has_ps {
                        a.val[&s]
                    } else if !has_y {
                        let src = map_slot(s, &|q| rename(q, ps, yy));
                        rename(a.val[&src], yy, ps)
                    } else if in_xyps(u) {
                        let src = map_slot(s, &|q| rename(q, ps, p));
                        rename(a.val[&src], p, ps)
                    } else {
                        let f = bits(s.1);
                        f[rng.below(f.len())]
                    };
                    yv.val.insert(s, v);
                }
                // (i) the map that fixes D \ {y} and sends y to p* is an iso
                let dpts: Vec<usize> = (0..nd).collect();
                let i1 = is_iso(&yv, &yv, &dpts, &|q| rename(q, yy, ps), k);
                // (ii) the map that fixes X + {y} and sends p* to p is an iso
                // from Y|(X+{y,p*}) onto A|(X+{y,p})
                let mut dom: Vec<usize> = xs.clone();
                dom.push(yy);
                dom.push(ps);
                let i2 = is_iso(&yv, &a, &dom, &|q| rename(q, ps, p), k);
                if !(i1 && i2) {
                    ok_all = false;
                }
            }
            println!("3a. LS twin-pair construction, k = {}: {} trials, all isomorphisms hold: {}", k, trials, ok_all);
            pass &= ok_all;
        }

        // (b) duo criterion switch of Example 3.1 (K_Q). z = 0, a1 = 1, a2 = 2,
        // D = 0..nd-1, b1 = nd, b2 = nd+1 (in A), b1* = nd+2, b2* = nd+3.
        for enforce in [true, false] {
            let k = 2;
            let mut ok_all = true;
            let mut failures = 0usize;
            for t in 0..trials {
                let nd = 3 + t % 3;
                let (z, a1, a2, b1, b2, s1, s2) = (0usize, 1, 2, nd, nd + 1, nd + 2, nd + 3);
                let apts: Vec<usize> = (0..nd + 2).collect();
                let mut a = random_str(&apts, k, &mut rng);
                // b1 type of a1 over {z,a2,b2}: copy {z,a2,b2,a1} to {z,a2,b2,b1}
                let todo: Vec<(usize, usize, [usize; 3])> =
                    if enforce { vec![(a1, b1, [z, a2, b2]), (a2, b2, [z, a1, b1])] } else { vec![] };
                for (src_pt, dst_pt, par) in todo {
                    let dom = [par[0], par[1], par[2], src_pt];
                    for s in slots_in(&dom, k) {
                        if (s.0 | s.1) >> src_pt & 1 == 1 {
                            let tt = map_slot(s, &|q| rename(q, src_pt, dst_pt));
                            let v = rename(a.val[&s], src_pt, dst_pt);
                            a.val.insert(tt, v);
                        }
                    }
                }
                // check the hypotheses hold now
                let h1 = is_iso(&a, &a, &[z, a2, b2, a1], &|q| rename(q, a1, b1), k);
                let h2 = is_iso(&a, &a, &[z, a1, b1, a2], &|q| rename(q, a2, b2), k);
                if enforce && !(h1 && h2) {
                    ok_all = false;
                    continue;
                }
                // build Y on D + {s1, s2} by the rules of [15b], Example 3.1
                let ypts: Vec<usize> = (0..nd).chain([s1, s2]).collect();
                let mut free: HashMap<Slot, usize> = HashMap::new();
                fn val_y(
                    s: Slot,
                    a: &Str,
                    free: &mut HashMap<Slot, usize>,
                    rng: &mut Rng,
                    pts: (usize, usize, usize, usize, usize, usize, usize),
                ) -> usize {
                    let (z, a1, a2, b1, b2, s1, s2) = pts;
                    let u = s.0 | s.1;
                    let has = |q: usize| u >> q & 1 == 1;
                    if !has(s1) && !has(s2) {
                        return a.val[&s];
                    }
                    if has(s1) && !has(a1) {
                        let t = map_slot(s, &|q| rename(q, s1, a1));
                        return rename(val_y(t, a, free, rng, pts), a1, s1);
                    }
                    if has(s2) && !has(a2) {
                        let t = map_slot(s, &|q| rename(q, s2, a2));
                        return rename(val_y(t, a, free, rng, pts), a2, s2);
                    }
                    let five = [z, a1, a2, s1, s2];
                    if bits(u).iter().all(|q| five.contains(q)) {
                        let phi = |q: usize| if q == s1 { b1 } else if q == s2 { b2 } else { q };
                        let t = map_slot(s, &phi);
                        let v = a.val[&t];
                        return if v == b1 { s1 } else if v == b2 { s2 } else { v };
                    }
                    if let Some(&v) = free.get(&s) {
                        return v;
                    }
                    let f = bits(s.1);
                    let v = f[rng.below(f.len())];
                    free.insert(s, v);
                    v
                }
                let mut yv = Str { val: HashMap::new() };
                for s in slots_in(&ypts, k) {
                    let v = val_y(s, &a, &mut free, &mut rng, (z, a1, a2, b1, b2, s1, s2));
                    yv.val.insert(s, v);
                }
                // phi1: a1 -> s1 fixing (D \ {a1}) + {s2}
                let dom1: Vec<usize> = (0..nd).chain([s2]).collect();
                let i1 = is_iso(&yv, &yv, &dom1, &|q| rename(q, a1, s1), k);
                let dom2: Vec<usize> = (0..nd).chain([s1]).collect();
                let i2 = is_iso(&yv, &yv, &dom2, &|q| rename(q, a2, s2), k);
                let i3 = is_iso(
                    &yv,
                    &a,
                    &[z, a1, a2, s1, s2],
                    &|q| if q == s1 { b1 } else if q == s2 { b2 } else { q },
                    k,
                );
                if !(i1 && i2 && i3) {
                    ok_all = false;
                    failures += 1;
                }
            }
            if enforce {
                println!("3b. duo criterion switch (Example 3.1): {} trials, all isomorphisms hold: {}", trials, ok_all);
                pass &= ok_all;
            } else {
                println!("3b. control without the two type conditions: {} of {} trials fail", failures, trials);
                pass &= failures > 0;
            }
        }

        // (c) LP_1 switch (Prop. 3.5). z = 0, a = 1, D' = 0..nd-1, z' = nd,
        // b = nd+1 (in A), z'' = nd+2, b'' = nd+3.
        for k in [2usize, 3] {
            let mut ok_all = true;
            for t in 0..trials {
                let nd = 2 + t % 4 + if k == 3 { 1 } else { 0 };
                let (z, aa, zp, b, zpp, bpp) = (0usize, 1, nd, nd + 1, nd + 2, nd + 3);
                let apts: Vec<usize> = (0..nd + 2).collect();
                let a = random_str(&apts, k, &mut rng);
                let ypts: Vec<usize> = (0..nd).chain([zpp, bpp]).collect();
                let mut free: HashMap<Slot, usize> = HashMap::new();
                fn val_y(
                    s: Slot,
                    a: &Str,
                    free: &mut HashMap<Slot, usize>,
                    rng: &mut Rng,
                    pts: (usize, usize, usize, usize, usize, usize),
                ) -> usize {
                    let (z, aa, zp, b, zpp, bpp) = pts;
                    let u = s.0 | s.1;
                    let has = |q: usize| u >> q & 1 == 1;
                    if !has(zpp) && !has(bpp) {
                        return a.val[&s];
                    }
                    if has(zpp) && !has(z) {
                        let t = map_slot(s, &|q| rename(q, zpp, z));
                        return rename(val_y(t, a, free, rng, pts), z, zpp);
                    }
                    if has(bpp) && !has(aa) {
                        let t = map_slot(s, &|q| rename(q, bpp, aa));
                        return rename(val_y(t, a, free, rng, pts), aa, bpp);
                    }
                    let four = [z, aa, zpp, bpp];
                    if bits(u).iter().all(|q| four.contains(q)) {
                        let phi = |q: usize| if q == zpp { zp } else if q == bpp { b } else { q };
                        let t = map_slot(s, &phi);
                        let v = a.val[&t];
                        return if v == zp { zpp } else if v == b { bpp } else { v };
                    }
                    if let Some(&v) = free.get(&s) {
                        return v;
                    }
                    let f = bits(s.1);
                    let v = f[rng.below(f.len())];
                    free.insert(s, v);
                    v
                }
                let mut yv = Str { val: HashMap::new() };
                for s in slots_in(&ypts, k) {
                    let v = val_y(s, &a, &mut free, &mut rng, (z, aa, zp, b, zpp, bpp));
                    yv.val.insert(s, v);
                }
                let dom1: Vec<usize> = (0..nd).chain([bpp]).collect();
                let i1 = is_iso(&yv, &yv, &dom1, &|q| rename(q, z, zpp), k);
                let dom2: Vec<usize> = (0..nd).chain([zpp]).collect();
                let i2 = is_iso(&yv, &yv, &dom2, &|q| rename(q, aa, bpp), k);
                let i3 = is_iso(
                    &yv,
                    &a,
                    &[z, aa, zpp, bpp],
                    &|q| if q == zpp { zp } else if q == bpp { b } else { q },
                    k,
                );
                if !(i1 && i2 && i3) {
                    ok_all = false;
                }
            }
            println!("3c. LP_1 switch, k = {}: {} trials, all isomorphisms hold: {}", k, trials, ok_all);
            pass &= ok_all;
        }

        // (d) naturality of the twin extension over S = {s}. s = 0, z = 1,
        // points 0..n-1, * = n.
        for k in [2usize, 3] {
            let mut ok_all = true;
            let n = if k == 2 { 6 } else { 7 };
            let star = n;
            let (s0, z) = (0usize, 1usize);
            let pts: Vec<usize> = (0..n).collect();
            let plus_pts: Vec<usize> = (0..=n).collect();
            let ext = |a: &Str| -> Str {
                let mut val = HashMap::new();
                for sl in slots_in(&plus_pts, k) {
                    let u = sl.0 | sl.1;
                    let has = |q: usize| u >> q & 1 == 1;
                    let v = if !has(star) {
                        a.val[&sl]
                    } else if !has(z) {
                        let t = map_slot(sl, &|q| rename(q, star, z));
                        rename(a.val[&t], z, star)
                    } else {
                        // both z and * occur
                        let e_zs = sl.0 == (1 << z | 1 << star);
                        if k == 2 {
                            if e_zs && sl.1 >> s0 & 1 == 0 {
                                a.val[&(1 << s0 | 1 << z, sl.1)]
                            } else if e_zs {
                                s0 // f = {s, u}: orientation (s, u)
                            } else if sl.1 == (1 << z | 1 << star) {
                                z // orientation (z, *)
                            } else if sl.0 >> z & 1 == 1 {
                                star // * in f = {*, u}: orientation (*, u)
                            } else {
                                z // * in e, z in f = {z, u}: orientation (z, u)
                            }
                        } else if e_zs && sl.1 >> s0 & 1 == 0 {
                            a.val[&(1 << s0 | 1 << z, sl.1)]
                        } else if e_zs {
                            s0
                        } else if sl.1 >> z & 1 == 1 {
                            z
                        } else {
                            star
                        }
                    };
                    val.insert(sl, v);
                }
                Str { val }
            };
            for _ in 0..trials {
                let a = random_str(&pts, k, &mut rng);
                // random permutation fixing s0 and z
                let mut rest: Vec<usize> = (2..n).collect();
                for i in (1..rest.len()).rev() {
                    let j = rng.below(i + 1);
                    rest.swap(i, j);
                }
                let mut g: Vec<usize> = vec![0, 1];
                g.extend(rest);
                g.push(star);
                let gc = g.clone();
                let gf = move |q: usize| gc[q];
                // transported structure gA
                let mut ga = Str { val: HashMap::new() };
                for sl in slots_in(&pts, k) {
                    ga.val.insert(map_slot(sl, &gf), gf(a.val[&sl]));
                }
                let ap = ext(&a);
                let gap = ext(&ga);
                // g is an isomorphism from A^+ onto (gA)^+
                if !is_iso(&ap, &gap, &plus_pts, &gf, k) {
                    ok_all = false;
                }
                // (e2): the map fixing A \ {z} and sending * to z is an
                // isomorphism from A^+ restricted to (A\{z})+{*} onto A
                let dom: Vec<usize> = (0..n).filter(|&q| q != z).chain([star]).collect();
                if !is_iso(&ap, &a, &dom, &|q| rename(q, star, z), k) {
                    ok_all = false;
                }
            }
            println!("3d. twin extension over {{s}}, k = {}: {} trials, natural and (e2): {}", k, trials, ok_all);
            pass &= ok_all;
        }
        println!("3. {}", if pass { "PASS" } else { "FAIL" });
        all_ok &= pass;
    }

    // ============================================================ Part 4
    {
        let mut rng = Rng(0x1234_5678_9abc_def1);
        let mut pass = true;
        // groups as (orders of cyclic factors)
        for gr in [vec![3usize], vec![4], vec![2, 2]] {
            let add = |a: &[usize], b: &[usize]| -> Vec<usize> {
                a.iter().zip(b).zip(&gr).map(|((x, y), m)| (x + y) % m).collect()
            };
            let neg = |a: &[usize]| -> Vec<usize> { a.iter().zip(&gr).map(|(x, m)| (m - x) % m).collect() };
            let zero: Vec<usize> = vec![0; gr.len()];
            let mut ok_all = true;
            for _ in 0..50 {
                let n = 6;
                // random gain graph e on 0..n-1 (e(y,x) = -e(x,y))
                let mut e: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
                for x in 0..n {
                    for y in x + 1..n {
                        let g: Vec<usize> = gr.iter().map(|&m| rng.below(m)).collect();
                        e.insert((y, x), neg(&g));
                        e.insert((x, y), g);
                    }
                }
                // c = delta e on injective triples
                let c = |x: usize, y: usize, w: usize| -> Vec<usize> {
                    add(&add(&e[&(y, w)], &neg(&e[&(x, w)])), &e[&(x, y)])
                };
                let zz = 2usize; // the point z
                let star = n;
                let c2 = |x: usize, y: usize, w: usize| -> Vec<usize> {
                    let t = [x, y, w];
                    let hs = t.contains(&star);
                    let hz = t.contains(&zz);
                    if hs && hz {
                        zero.clone()
                    } else if hs {
                        let r = |q: usize| if q == star { zz } else { q };
                        c(r(x), r(y), r(w))
                    } else {
                        c(x, y, w)
                    }
                };
                let all: Vec<usize> = (0..=n).collect();
                for &x in &all {
                    for &y in &all {
                        for &w in &all {
                            if x == y || y == w || x == w {
                                continue;
                            }
                            // alternating
                            if c2(y, x, w) != neg(&c2(x, y, w)) || c2(x, w, y) != neg(&c2(x, y, w)) {
                                ok_all = false;
                            }
                            for &v in &all {
                                if [x, y, w].contains(&v) {
                                    continue;
                                }
                                let s = add(
                                    &add(&c2(y, w, v), &neg(&c2(x, w, v))),
                                    &add(&c2(x, y, v), &neg(&c2(x, y, w))),
                                );
                                if s != zero {
                                    ok_all = false;
                                }
                            }
                        }
                    }
                }
            }
            println!("4. Lemma 2.5 (a), Gamma = {:?}: free twin extension is a Gamma-two-graph: {}", gr, ok_all);
            pass &= ok_all;
        }
        // (b) switching hypergraphs: H = delta G, G random r-uniform on n points
        for r in [2usize, 3] {
            let mut ok_all = true;
            let n = 7;
            for _ in 0..30 {
                let pts: Vec<usize> = (0..n).collect();
                let g: HashMap<u32, bool> = combos(&pts, r).into_iter().map(|m| (m, rng.below(2) == 1)).collect();
                let h = |m: u32| -> bool {
                    bits(m).iter().filter(|&&q| g[&(m & !(1 << q))]).count() % 2 == 1
                };
                let zz = 1usize;
                let star = n;
                let h2 = |m: u32| -> bool {
                    let hs = m >> star & 1 == 1;
                    let hz = m >> zz & 1 == 1;
                    if hs && hz {
                        false
                    } else if hs {
                        h(m & !(1 << star) | 1 << zz)
                    } else {
                        h(m)
                    }
                };
                let all: Vec<usize> = (0..=n).collect();
                for big in combos(&all, r + 2) {
                    let cnt = bits(big).iter().filter(|&&q| h2(big & !(1 << q))).count();
                    if cnt % 2 == 1 {
                        ok_all = false;
                    }
                }
            }
            println!("4. Lemma 2.5 (b), r = {}: free twin extension has even (r+2)-sets: {}", r, ok_all);
            pass &= ok_all;
        }
        println!("4. {}", if pass { "PASS" } else { "FAIL" });
        all_ok &= pass;
    }

    println!("ALL: {}", if all_ok { "PASS" } else { "FAIL" });
}
