//! Independent check of the grid constructions of `proof/12d-sorts-refuter.md`
//! (Propositions 3.6, 3.7, 3.8), written for the referee check
//! `proof/12d-sorts-refuter-check1.md`. It does not use the code of
//! `refute12d.rs`.
//!
//! Run in `experiments/local-coefficients`:
//!
//! ```text
//! cargo run --release --example check12d_grids -- TRIALS MAXPOINTS SEED
//! ```
//!
//! A configuration is a finite structure of the class of Definition 3.1 of
//! [12d]: points and classes in one linear order, and a partial symmetric
//! function F from 2-sets of points to classes. For a target e (a class, a
//! flag below or above its class, a 2-set, a point), the program builds the
//! grid of [12d], and for every corner it builds the map phi from cl(D)
//! (and the class of e, if it is not in cl(D)) to the grid, and checks that
//! phi is an isomorphism onto its image (F, undefined pairs, order). The
//! killed coordinates are the sets Z_y of [12d] Corollary 3.5 inside cl(D)
//! with Z_e not contained in Z_y; the value of y at a corner is phi(Z_y).
//! The program solves for weights w on the corners with zero sums over each
//! value of each killed coordinate, and tests whether the expected vector
//! (c' - k, a rectangle, a difference) lies in the image "sum of w over the
//! corners with a given value of phi(Z_e)". It covers the cases k not in
//! cl(D) and the flags with the class below the point, which the program of
//! [12d] does not test. For classes it also uses all corners of the grid
//! that are copies (not only the faces and the special corner).

use local_coefficients::field::{F2, F3, Field, Q, Rng};
use local_coefficients::linalg::{nullspace, span};
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum El {
    P(usize),
    C(usize),
}

#[derive(Clone, Debug)]
struct Model {
    ppos : Vec<i64>,
    cpos : Vec<i64>,
    f : HashMap<(usize, usize), usize>,
}

impl Model {
    fn key(x : usize, y : usize) -> (usize, usize) {
        if x < y { (x, y) } else { (y, x) }
    }
    fn get(&self, x : usize, y : usize) -> Option<usize> {
        self.f.get(&Model::key(x, y)).copied()
    }
    fn pos(&self, e : El) -> i64 {
        match e {
            El::P(i) => self.ppos[i],
            El::C(i) => self.cpos[i],
        }
    }
}

/// The classes of cl(D) for the set of all points of the base.
fn classes_of(base : &Model) -> BTreeSet<usize> {
    base.f.values().copied().collect()
}

/// The map phi of a corner: bits[x] chooses x^0 or x^1 (grid point 2x + bit).
/// `extra` is the class of e when it is not in cl(D), with its image.
/// Returns None if phi is not an isomorphism onto its image.
fn corner_map(base : &Model, grid : &Model, bits : &[usize], extra : Option<(usize, usize)>) -> Option<HashMap<El, El>> {
    let n = base.ppos.len();
    let mut phi : HashMap<El, El> = HashMap::new();
    for x in 0..n {
        phi.insert(El::P(x), El::P(2 * x + bits[x]));
    }
    for x in 0..n {
        for y in x + 1..n {
            let g = grid.get(2 * x + bits[x], 2 * y + bits[y]);
            match (base.get(x, y), g) {
                (None, None) => {}
                (Some(l), Some(m)) => {
                    if let Some(&old) = phi.get(&El::C(l)) {
                        if old != El::C(m) {
                            return None;
                        }
                    }
                    phi.insert(El::C(l), El::C(m));
                }
                _ => return None,
            }
        }
    }
    if let Some((k, img)) = extra {
        phi.insert(El::C(k), El::C(img));
    }
    // Injective and order preserving.
    let dom : Vec<El> = phi.keys().copied().collect();
    let imgs : BTreeSet<El> = phi.values().copied().collect();
    if imgs.len() != dom.len() {
        return None;
    }
    for &u in &dom {
        for &v in &dom {
            if u != v && (base.pos(u) < base.pos(v)) != (grid.pos(phi[&u]) < grid.pos(phi[&v])) {
                return None;
            }
        }
    }
    // The image of a class that is not an F-value of the corner would break
    // closedness; this cannot happen, since the classes of cl(D) are F-values.
    Some(phi)
}

/// The sets Z_y of the level-2 imaginaries with a support in D.
fn z_sets(base : &Model) -> Vec<Vec<El>> {
    let n = base.ppos.len();
    let cls = classes_of(base);
    let mut out : BTreeSet<Vec<El>> = BTreeSet::new();
    out.insert(vec![]);
    for x in 0..n {
        out.insert(vec![El::P(x)]);
        for &l in &cls {
            out.insert(vec![El::P(x), El::C(l)]);
        }
    }
    for &l in &cls {
        out.insert(vec![El::C(l)]);
    }
    for x in 0..n {
        for y in x + 1..n {
            let mut z = vec![El::P(x), El::P(y)];
            if let Some(l) = base.get(x, y) {
                z.push(El::C(l));
            }
            z.sort();
            out.insert(z);
        }
    }
    out.into_iter().collect()
}

fn image(phi : &HashMap<El, El>, z : &[El]) -> Vec<El> {
    let mut v : Vec<El> = z.iter().map(|e| phi[e]).collect();
    v.sort();
    v
}

/// Solves the linear system and tests whether `expected` lies in the image.
fn test<F : Field>(phis : &[HashMap<El, El>], killed : &[Vec<El>], ze : &[El], expected : &[(Vec<El>, i64)]) -> bool {
    let ncol = phis.len();
    let mut rows : Vec<Vec<F>> = Vec::new();
    for z in killed {
        let mut by : BTreeMap<Vec<El>, Vec<usize>> = BTreeMap::new();
        for (i, phi) in phis.iter().enumerate() {
            by.entry(image(phi, z)).or_default().push(i);
        }
        for (_, idx) in by {
            let mut row = vec![F::zero(); ncol];
            for i in idx {
                row[i] = F::one();
            }
            rows.push(row);
        }
    }
    let ns = nullspace(&rows, ncol);
    let mut vals : BTreeMap<Vec<El>, Vec<usize>> = BTreeMap::new();
    for (i, phi) in phis.iter().enumerate() {
        vals.entry(image(phi, ze)).or_default().push(i);
    }
    for (v, _) in expected {
        vals.entry(v.clone()).or_default();
    }
    let keys : Vec<Vec<El>> = vals.keys().cloned().collect();
    let imgs : Vec<Vec<F>> = ns.iter().map(|w| vals.values().map(|idx| idx.iter().fold(F::zero(), |a, &i| a.add(&w[i]))).collect()).collect();
    let ech = span(&imgs, keys.len());
    let mut exp = vec![F::zero(); keys.len()];
    for (v, c) in expected {
        let i = keys.iter().position(|k| k == v).unwrap();
        exp[i] = exp[i].add(&F::from_int(*c));
    }
    ech.contains(&exp)
}

fn all_fields(phis : &[HashMap<El, El>], killed : &[Vec<El>], ze : &[El], expected : &[(Vec<El>, i64)]) -> [bool; 3] {
    [test::<F2>(phis, killed, ze, expected), test::<F3>(phis, killed, ze, expected), test::<Q>(phis, killed, ze, expected)]
}

/// A random base: n points, m classes (class 0 is the class k of the target).
fn random_base(rng : &mut Rng, n : usize, m : usize, gamma_nonempty : bool) -> Model {
    loop {
        let ppos : Vec<i64> = (0..n).map(|i| 100 * (i as i64 + 1)).collect();
        let mut used = BTreeSet::new();
        let mut cpos = Vec::new();
        while cpos.len() < m {
            let p = 100 * rng.below(n + 1) as i64 + 10 * (1 + rng.below(8)) as i64;
            if used.insert(p) {
                cpos.push(p);
            }
        }
        let mut f = HashMap::new();
        for x in 0..n {
            for y in x + 1..n {
                if rng.below(10) < 3 {
                    continue;
                }
                let l = rng.below(m);
                if !gamma_nonempty && l == 0 {
                    continue;
                }
                f.insert((x, y), l);
            }
        }
        let model = Model { ppos, cpos, f };
        let has_k = model.f.values().any(|&l| l == 0);
        if has_k == gamma_nonempty {
            return model;
        }
    }
}

/// The grid: point 2x + b at position pos(x) + b; classes of the base and a
/// new class (index m) directly after class 0. `rule(x, y, bx, by)` is the
/// class of (x^bx, y^by) for a defined base pair; undefined pairs stay
/// undefined, and so do the twin pairs.
fn grid_of(base : &Model, rule : &dyn Fn(usize, usize, usize, usize, usize) -> usize) -> Model {
    let n = base.ppos.len();
    let mut ppos = Vec::new();
    for x in 0..n {
        ppos.push(base.ppos[x]);
        ppos.push(base.ppos[x] + 1);
    }
    let mut cpos = base.cpos.clone();
    cpos.push(base.cpos[0] + 1);
    let mut f = HashMap::new();
    for x in 0..n {
        for y in x + 1..n {
            if let Some(l) = base.get(x, y) {
                for bx in 0..2 {
                    for by in 0..2 {
                        f.insert(Model::key(2 * x + bx, 2 * y + by), rule(x, y, bx, by, l));
                    }
                }
            }
        }
    }
    Model { ppos, cpos, f }
}

struct Stats {
    name : &'static str,
    runs : usize,
    copies : usize,
    ok : [usize; 3],
}

fn record(st : &mut Stats, copies : bool, ok : [bool; 3]) {
    st.runs += 1;
    if copies {
        st.copies += 1;
    }
    for i in 0..3 {
        if ok[i] {
            st.ok[i] += 1;
        }
    }
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let trials : usize = args.get(1).map(|s| s.parse().unwrap()).unwrap_or(500);
    let maxp : usize = args.get(2).map(|s| s.parse().unwrap()).unwrap_or(6);
    let seed : u64 = args.get(3).map(|s| s.parse().unwrap()).unwrap_or(1);
    let mut rng = Rng::new(seed);
    let mut st : Vec<Stats> = ["class, k in cl(D), faces + special corner", "class, k in cl(D), all corners that are copies", "class, k not in cl(D)", "flag below class, k in cl(D)", "flag above class, k in cl(D)", "flag, k not in cl(D)", "2-set, F empty", "2-set, F defined", "point", "CONTROL class: Gamma and flags of k killed (ok = NOT in image)", "CONTROL class: no special corner (ok = NOT in image)"]
        .iter()
        .map(|&name| Stats { name, runs : 0, copies : 0, ok : [0; 3] })
        .collect();
    for _ in 0..trials {
        let n = 2 + rng.below(maxp - 1);
        let m = 1 + rng.below(3);
        let gamma = rng.below(4) != 0;
        let base = random_base(&mut rng, n, m, gamma);
        let zs = z_sets(&base);
        let k = 0usize;
        let new = m; // index of the new class c'
        let gam : Vec<(usize, usize)> = base.f.iter().filter(|&(_, &l)| l == k).map(|(&p, _)| p).collect();
        // ---- the class k.
        {
            let ze = vec![El::C(k)];
            let killed : Vec<Vec<El>> = zs.iter().filter(|z| !ze.iter().all(|e| z.contains(e))).cloned().collect();
            if gamma {
                let grid = grid_of(&base, &|_x, _y, bx, by, l| if l == k && bx == 1 && by == 1 { new } else { l });
                // Faces: empty set, singletons, 2-sets not in Gamma; special corner: all.
                let mut bl : Vec<Vec<usize>> = vec![vec![0; n]];
                for x in 0..n {
                    let mut b = vec![0; n];
                    b[x] = 1;
                    bl.push(b);
                }
                for x in 0..n {
                    for y in x + 1..n {
                        if base.get(x, y) != Some(k) {
                            let mut b = vec![0; n];
                            b[x] = 1;
                            b[y] = 1;
                            bl.push(b);
                        }
                    }
                }
                bl.push(vec![1; n]);
                let maps : Vec<Option<HashMap<El, El>>> = bl.iter().map(|b| corner_map(&base, &grid, b, None)).collect();
                let copies = maps.iter().all(|p| p.is_some());
                let phis : Vec<HashMap<El, El>> = maps.into_iter().flatten().collect();
                let exp = vec![(vec![El::C(new)], 1), (vec![El::C(k)], -1)];
                let ok = all_fields(&phis, &killed, &ze, &exp);
                record(&mut st[0], copies, ok);
                // All 2^n corners, keeping the copies.
                let mut phis2 = Vec::new();
                for mask in 0..(1usize << n) {
                    let b : Vec<usize> = (0..n).map(|x| mask >> x & 1).collect();
                    if let Some(p) = corner_map(&base, &grid, &b, None) {
                        phis2.push(p);
                    }
                }
                let ok2 = all_fields(&phis2, &killed, &ze, &exp);
                record(&mut st[1], true, ok2);
                // Negative controls: (i) kill also the 2-sets of Gamma and the
                // flags of k (every Z_y other than {k}); (ii) drop the special corner.
                let killed_c : Vec<Vec<El>> = zs.iter().filter(|z| z.as_slice() != [El::C(k)]).cloned().collect();
                let okc = all_fields(&phis2, &killed_c, &ze, &exp);
                record(&mut st[9], true, [!okc[0], !okc[1], !okc[2]]);
                let phis3 : Vec<HashMap<El, El>> = phis[..phis.len() - 1].to_vec();
                let okd = all_fields(&phis3, &killed, &ze, &exp);
                record(&mut st[10], true, [!okd[0], !okd[1], !okd[2]]);
                let _ = &gam;
            } else {
                let grid = grid_of(&base, &|_x, _y, _bx, _by, l| l);
                let bl = vec![vec![0; n], vec![0; n]];
                let maps = vec![corner_map(&base, &grid, &bl[0], Some((k, k))), corner_map(&base, &grid, &bl[1], Some((k, new)))];
                let copies = maps.iter().all(|p| p.is_some());
                let phis : Vec<HashMap<El, El>> = maps.into_iter().flatten().collect();
                let exp = vec![(vec![El::C(new)], 1), (vec![El::C(k)], -1)];
                let ok = all_fields(&phis, &killed, &ze, &exp);
                record(&mut st[2], copies, ok);
            }
        }
        // ---- the flag (a, k).
        {
            let a = rng.below(n);
            let below = base.ppos[a] < base.cpos[k];
            let ze = { let mut v = vec![El::P(a), El::C(k)]; v.sort(); v };
            let killed : Vec<Vec<El>> = zs.iter().filter(|z| !ze.iter().all(|e| z.contains(e))).cloned().collect();
            let a0 = El::P(2 * a);
            let a1 = El::P(2 * a + 1);
            let fl = |p : El, c : usize| { let mut v = vec![p, El::C(c)]; v.sort(); v };
            let exp = vec![(fl(a0, k), 1), (fl(a1, k), -1), (fl(a0, new), -1), (fl(a1, new), 1)];
            if gamma {
                let na : Vec<usize> = (0..n).filter(|&t| t != a && base.get(a, t) == Some(k)).collect();
                let r : Vec<usize> = (0..n).filter(|&t| t != a && !na.contains(&t)).collect();
                let grid = grid_of(&base, &|x, y, bx, by, l| {
                    if l != k {
                        l
                    } else if x == a {
                        if by == 1 { new } else { k }
                    } else if y == a {
                        if bx == 1 { new } else { k }
                    } else if bx == 1 && by == 1 {
                        new
                    } else {
                        k
                    }
                });
                let mut bl = Vec::new();
                for al in 0..2 {
                    let mut b = vec![0; n];
                    b[a] = al;
                    bl.push(b.clone());
                    for &x in &r {
                        let mut bb = b.clone();
                        bb[x] = 1;
                        bl.push(bb);
                    }
                    let mut bb = vec![1; n];
                    bb[a] = al;
                    bl.push(bb);
                }
                let maps : Vec<Option<HashMap<El, El>>> = bl.iter().map(|b| corner_map(&base, &grid, b, None)).collect();
                let copies = maps.iter().all(|p| p.is_some());
                let phis : Vec<HashMap<El, El>> = maps.into_iter().flatten().collect();
                let ok = all_fields(&phis, &killed, &ze, &exp);
                record(&mut st[if below { 3 } else { 4 }], copies, ok);
            } else {
                let grid = grid_of(&base, &|_x, _y, _bx, _by, l| l);
                let mut maps = Vec::new();
                let mut wts = Vec::new();
                for al in 0..2 {
                    for (kk, s) in [(k, 1i64), (new, -1i64)] {
                        let mut b = vec![0; n];
                        b[a] = al;
                        maps.push(corner_map(&base, &grid, &b, Some((k, kk))));
                        wts.push(s);
                    }
                }
                let copies = maps.iter().all(|p| p.is_some());
                let phis : Vec<HashMap<El, El>> = maps.into_iter().flatten().collect();
                let ok = all_fields(&phis, &killed, &ze, &exp);
                record(&mut st[5], copies, ok);
            }
        }
        // ---- a 2-set {a < b} and a point a.
        {
            let a = rng.below(n);
            let mut b = rng.below(n);
            if b == a {
                b = (a + 1) % n;
            }
            let (a, b) = if a < b { (a, b) } else { (b, a) };
            let mut ze = vec![El::P(a), El::P(b)];
            if let Some(l) = base.get(a, b) {
                ze.push(El::C(l));
            }
            ze.sort();
            let killed : Vec<Vec<El>> = zs.iter().filter(|z| !ze.iter().all(|e| z.contains(e))).cloned().collect();
            let grid = grid_of(&base, &|_x, _y, _bx, _by, l| l);
            let mut maps = Vec::new();
            for bx in 0..2 {
                for by in 0..2 {
                    let mut bb = vec![0; n];
                    bb[a] = bx;
                    bb[b] = by;
                    maps.push(corner_map(&base, &grid, &bb, None));
                }
            }
            let copies = maps.iter().all(|p| p.is_some());
            let phis : Vec<HashMap<El, El>> = maps.into_iter().flatten().collect();
            let pr = |x : usize, y : usize| {
                let mut v = vec![El::P(x), El::P(y)];
                if let Some(l) = base.get(a, b) {
                    v.push(El::C(l));
                }
                v.sort();
                v
            };
            let exp = vec![(pr(2 * a, 2 * b), 1), (pr(2 * a + 1, 2 * b), -1), (pr(2 * a, 2 * b + 1), -1), (pr(2 * a + 1, 2 * b + 1), 1)];
            let ok = all_fields(&phis, &killed, &ze, &exp);
            record(&mut st[if base.get(a, b).is_none() { 6 } else { 7 }], copies, ok);
            // The point a.
            let ze = vec![El::P(a)];
            let killed : Vec<Vec<El>> = zs.iter().filter(|z| !z.contains(&El::P(a))).cloned().collect();
            let mut maps = Vec::new();
            for bx in 0..2 {
                let mut bb = vec![0; n];
                bb[a] = bx;
                maps.push(corner_map(&base, &grid, &bb, None));
            }
            let copies = maps.iter().all(|p| p.is_some());
            let phis : Vec<HashMap<El, El>> = maps.into_iter().flatten().collect();
            let exp = vec![(vec![El::P(2 * a)], 1), (vec![El::P(2 * a + 1)], -1)];
            let ok = all_fields(&phis, &killed, &ze, &exp);
            record(&mut st[8], copies, ok);
        }
    }
    for s in &st {
        println!("{:66}: {:5} runs; all corners copies {:5}; expected vector in the image: F_2 {:5}, F_3 {:5}, Q {:5}", s.name, s.runs, s.copies, s.ok[0], s.ok[1], s.ok[2]);
    }
}
