//! Checks for Section 5 of `proof/13b-eppa-counterexamples.md`.
//!
//! A Z/p-two-graph on a set X is a function c on the injective triples of X
//! with values in Z/p that is alternating and satisfies the cocycle
//! equation c(y,z,w) - c(x,z,w) + c(x,y,w) - c(x,y,z) = 0. Every such c is
//! the coboundary of a gain graph e (an antisymmetric function on pairs):
//! c(x,y,z) = e(y,z) - e(x,z) + e(x,y).
//!
//! Mode `eppa P N SEEDS [SAMPLE]`: for SEEDS random gain graphs e on N points,
//! the program builds the cover Y = X x Z/p, the structure B of valuation
//! functions (the construction of Evans, Hubicka, Konecny, Nesetril, Section 3,
//! with Z/2 replaced by Z/p), the generic copy psi of Y in B, and, for every
//! partial isomorphism phi of (X, c), the map theta of the proof. It checks:
//!   (a) psi is injective and preserves the action and lambda;
//!   (b) the lift f of phi exists (e(phi x, phi y) - e(x, y) = f(y) - f(x));
//!   (c) tau is symmetric on the domain;
//!   (d) theta is a bijection of B, commutes with the action of Z/p,
//!       preserves lambda (on all pairs, or on SAMPLE random pairs), and
//!       extends psi phi' psi^(-1);
//!   (e) the base of B is a Z/p-two-graph on the sampled 4-sets of fibres,
//!       and psi induces an embedding of (X, c) into it.
//!
//! Mode `cohomology`: the invariant 2-cocycles modulo the invariant
//! coboundaries of the ordered Z/p-two-graph (generic order), for p = 2, 3, 5
//! and the fields F_2, F_3, F_5, Q. Increasing triples have p types (the value
//! of c); increasing pairs have one type.

use local_coefficients::field::{F2, F3, F5, Field, Q, Rng};
use local_coefficients::linalg::{nullspace, span};
use rayon::prelude::*;
use std::env;
use std::time::Instant;

fn md(a : i64, p : i64) -> i64 {
    a.rem_euclid(p)
}

/// A vertex (E, chi) of B, chi in (Z/p)^n, stored as E and the vector chi.
#[derive(Clone, PartialEq, Eq, Debug)]
struct Vx {
    e : usize,
    chi : Vec<i64>,
}

struct Setup {
    p : i64,
    n : usize,
    gain : Vec<Vec<i64>>,
    /// chi_i of the generic copy.
    chis : Vec<Vec<i64>>,
}

impl Setup {
    fn c(&self, x : usize, y : usize, z : usize) -> i64 {
        md(self.gain[y][z] - self.gain[x][z] + self.gain[x][y], self.p)
    }

    fn code(&self, v : &Vx) -> usize {
        let mut k = 0usize;
        for j in (0..self.n).rev() {
            k = k * self.p as usize + v.chi[j] as usize;
        }
        v.e * (self.p as usize).pow(self.n as u32) + k
    }

    fn vertex(&self, code : usize) -> Vx {
        let q = (self.p as usize).pow(self.n as u32);
        let e = code / q;
        let mut k = code % q;
        let mut chi = vec![0i64; self.n];
        for j in 0..self.n {
            chi[j] = (k % self.p as usize) as i64;
            k /= self.p as usize;
        }
        Vx { e, chi }
    }

    fn size(&self) -> usize {
        self.n * (self.p as usize).pow(self.n as u32)
    }

    fn same_fibre(&self, u : &Vx, v : &Vx) -> bool {
        if u.e != v.e {
            return false;
        }
        let d = md(v.chi[0] - u.chi[0], self.p);
        (0..self.n).all(|j| md(v.chi[j] - u.chi[j], self.p) == d)
    }

    /// lambda_B((E, chi), (F, eta)) = eta(E) - chi(F), for different fibres.
    fn lam(&self, u : &Vx, v : &Vx) -> i64 {
        md(v.chi[u.e] - u.chi[v.e], self.p)
    }

    fn shift(&self, u : &Vx, h : i64) -> Vx {
        Vx { e : u.e, chi : u.chi.iter().map(|&x| md(x + h, self.p)).collect() }
    }

    /// psi(i, g) = (E_i, chi_i + g).
    fn psi(&self, i : usize, g : i64) -> Vx {
        self.shift(&Vx { e : i, chi : self.chis[i].clone() }, g)
    }

    /// lambda_Y((i, g), (j, h)) = h - g - e(i, j).
    fn lam_y(&self, i : usize, g : i64, j : usize, h : i64) -> i64 {
        md(h - g - self.gain[i][j], self.p)
    }
}

/// All partial isomorphisms of (X, c): pairs (domain, images).
fn partial_isos(s : &Setup) -> Vec<(Vec<usize>, Vec<usize>)> {
    let n = s.n;
    let mut out = Vec::new();
    for mask in 0u32..(1 << n) {
        let dom : Vec<usize> = (0..n).filter(|i| mask >> i & 1 == 1).collect();
        let mut img = vec![0usize; dom.len()];
        let mut used = vec![false; n];
        fn rec(s : &Setup, dom : &[usize], k : usize, img : &mut Vec<usize>, used : &mut Vec<bool>, out : &mut Vec<(Vec<usize>, Vec<usize>)>) {
            if k == dom.len() {
                out.push((dom.to_vec(), img.clone()));
                return;
            }
            for t in 0..s.n {
                if used[t] {
                    continue;
                }
                img[k] = t;
                // Check c on the triples that end at position k.
                let mut ok = true;
                'outer: for a in 0..k {
                    for b in a + 1..k {
                        if s.c(dom[a], dom[b], dom[k]) != s.c(img[a], img[b], img[k]) {
                            ok = false;
                            break 'outer;
                        }
                    }
                }
                if ok {
                    used[t] = true;
                    rec(s, dom, k + 1, img, used, out);
                    used[t] = false;
                }
            }
        }
        rec(s, &dom, 0, &mut img, &mut used, &mut out);
    }
    out
}

fn run_eppa(p : i64, n : usize, seeds : u64, sample : usize) {
    let start = Instant::now();
    let mut total_maps = 0usize;
    for seed in 0..seeds {
        let mut rng = Rng::new(1000 + seed);
        let mut gain = vec![vec![0i64; n]; n];
        for i in 0..n {
            for j in i + 1..n {
                let v = rng.below(p as usize) as i64;
                gain[i][j] = v;
                gain[j][i] = md(-v, p);
            }
        }
        // chi_i(E_j) = 0 for j >= i, and lambda_Y(y_j, y_i) = e(i, j) for j < i.
        let chis : Vec<Vec<i64>> = (0..n).map(|i| (0..n).map(|j| if j >= i { 0 } else { md(-gain[j][i], p) }).collect()).collect();
        let s = Setup { p, n, gain, chis };
        let size = s.size();
        // (a) psi is injective and preserves lambda and the action.
        let mut seen = std::collections::HashSet::new();
        for i in 0..n {
            for g in 0..p {
                assert!(seen.insert(s.code(&s.psi(i, g))), "psi not injective");
                for j in 0..n {
                    for h in 0..p {
                        if i != j {
                            assert_eq!(s.lam(&s.psi(i, g), &s.psi(j, h)), s.lam_y(i, g, j, h), "psi does not preserve lambda");
                        }
                    }
                }
                assert_eq!(s.psi(i, g), s.shift(&s.psi(i, 0), g));
            }
        }
        // (e) the base two-graph of B restricted to psi(X) is c.
        let cb = |u : &Vx, v : &Vx, w : &Vx| md(-(s.lam(u, v) + s.lam(v, w) + s.lam(w, u)), p);
        for x in 0..n {
            for y in 0..n {
                for z in 0..n {
                    if x != y && y != z && x != z {
                        assert_eq!(cb(&s.psi(x, 0), &s.psi(y, 0), &s.psi(z, 0)), s.c(x, y, z), "psi-bar is not an embedding");
                    }
                }
            }
        }
        // (e) cocycle equation of the base of B on random 4-tuples of vertices in distinct fibres.
        let mut rng2 = Rng::new(77 + seed);
        let mut tested = 0;
        while tested < 2000 {
            let q : Vec<Vx> = (0..4).map(|_| s.vertex(rng2.below(size))).collect();
            let distinct = (0..4).all(|a| (a + 1..4).all(|b| !s.same_fibre(&q[a], &q[b])));
            if !distinct {
                continue;
            }
            let v = md(cb(&q[1], &q[2], &q[3]) - cb(&q[0], &q[2], &q[3]) + cb(&q[0], &q[1], &q[3]) - cb(&q[0], &q[1], &q[2]), p);
            assert_eq!(v, 0, "base of B is not a cocycle");
            // The base value does not depend on the points of the fibres.
            let h = rng2.below(p as usize) as i64;
            assert_eq!(cb(&s.shift(&q[0], h), &q[1], &q[2]), cb(&q[0], &q[1], &q[2]));
            tested += 1;
        }
        let maps = partial_isos(&s);
        total_maps += maps.len();
        let failures : usize = maps.par_iter().map(|(dom, img)| {
            // (b) the lift f.
            let mut f = vec![0i64; n];
            if let Some(&u0) = dom.first() {
                let phi = |x : usize| img[dom.iter().position(|&d| d == x).unwrap()];
                for &y in dom.iter() {
                    f[y] = md(s.gain[phi(u0)][phi(y)] - s.gain[u0][y], p);
                }
                f[u0] = 0;
                for &x in dom.iter() {
                    for &y in dom.iter() {
                        if x != y {
                            assert_eq!(md(s.gain[phi(x)][phi(y)] - s.gain[x][y], p), md(f[y] - f[x], p), "no lift");
                        }
                    }
                }
            }
            // phi-hat: order-preserving matching of the complements.
            let mut hat = vec![usize::MAX; n];
            for (k, &d) in dom.iter().enumerate() {
                hat[d] = img[k];
            }
            let rest_d : Vec<usize> = (0..n).filter(|x| !dom.contains(x)).collect();
            let rest_r : Vec<usize> = (0..n).filter(|x| !img.contains(x)).collect();
            for (a, b) in rest_d.iter().zip(rest_r.iter()) {
                hat[*a] = *b;
            }
            // tau(E, F) = chi_{phi E}(hat F) + f(E) - chi_E(F) for E in the domain.
            let mut tau = vec![vec![0i64; n]; n];
            let indom = |x : usize| dom.contains(&x);
            for &e in dom.iter() {
                for ff in 0..n {
                    tau[e][ff] = md(s.chis[hat[e]][hat[ff]] + f[e] - s.chis[e][ff], p);
                }
            }
            // (c) symmetry on the domain.
            for &e in dom.iter() {
                for &ff in dom.iter() {
                    assert_eq!(tau[e][ff], tau[ff][e], "tau is not symmetric");
                }
            }
            for e in 0..n {
                for ff in 0..n {
                    if !indom(e) && indom(ff) {
                        tau[e][ff] = tau[ff][e];
                    } else if !indom(e) && !indom(ff) {
                        tau[e][ff] = 0;
                    }
                }
            }
            let theta = |u : &Vx| -> Vx {
                let mut chi = vec![0i64; n];
                for ff in 0..n {
                    chi[hat[ff]] = md(u.chi[ff] + tau[u.e][ff], p);
                }
                Vx { e : hat[u.e], chi }
            };
            let mut bad = 0usize;
            // (d) bijection and action.
            let mut hit = vec![false; size];
            let verts : Vec<Vx> = (0..size).map(|k| s.vertex(k)).collect();
            let images : Vec<Vx> = verts.iter().map(|u| theta(u)).collect();
            for k in 0..size {
                let kk = s.code(&images[k]);
                if hit[kk] {
                    bad += 1;
                }
                hit[kk] = true;
                if theta(&s.shift(&verts[k], 1)) != s.shift(&images[k], 1) {
                    bad += 1;
                }
            }
            // (d) lambda on all pairs or on a sample.
            if sample == 0 {
                for a in 0..size {
                    for b in 0..size {
                        if !s.same_fibre(&verts[a], &verts[b]) && s.lam(&images[a], &images[b]) != s.lam(&verts[a], &verts[b]) {
                            bad += 1;
                        }
                    }
                }
            } else {
                let mut r = Rng::new(dom.len() as u64 * 7919 + img.iter().sum::<usize>() as u64);
                for _ in 0..sample {
                    let u = s.vertex(r.below(size));
                    let v = s.vertex(r.below(size));
                    if !s.same_fibre(&u, &v) && s.lam(&theta(&u), &theta(&v)) != s.lam(&u, &v) {
                        bad += 1;
                    }
                }
            }
            // (d) theta extends psi phi' psi^(-1).
            for (k, &x) in dom.iter().enumerate() {
                for g in 0..p {
                    if theta(&s.psi(x, g)) != s.psi(img[k], md(g + f[x], p)) {
                        bad += 1;
                    }
                }
            }
            bad
        }).sum();
        println!("p = {p}, n = {n}, seed {seed}: |B| = {size}, partial isomorphisms of (X, c): {}, failures: {failures}", maps.len());
        assert_eq!(failures, 0);
    }
    println!("all checks passed: {seeds} gain graphs, {total_maps} partial isomorphisms, {:.1} s", start.elapsed().as_secs_f64());
}

/// dim of (invariant cocycles) / (invariant coboundaries) over F, for the
/// ordered Z/p-two-graph.
fn h2<F : Field>(p : i64) -> (usize, usize, usize) {
    // Unknowns T(0), ..., T(p-1). Equations: for every valid 4-type.
    let mut rows : Vec<Vec<F>> = Vec::new();
    for a in 0..p {
        for b in 0..p {
            for c in 0..p {
                for d in 0..p {
                    // (c_123, c_023, c_013, c_012) = (a, b, c, d)
                    if md(a - b + c - d, p) == 0 {
                        let mut row = vec![F::zero(); p as usize];
                        row[a as usize] = row[a as usize].add(&F::one());
                        row[b as usize] = row[b as usize].sub(&F::one());
                        row[c as usize] = row[c as usize].add(&F::one());
                        row[d as usize] = row[d as usize].sub(&F::one());
                        rows.push(row);
                    }
                }
            }
        }
    }
    let cocycles = nullspace(&rows, p as usize);
    // Coboundaries: delta of the constant e on increasing pairs is the constant e.
    let cob = span(&[vec![F::one(); p as usize]], p as usize);
    (cocycles.len(), cob.rank(), cocycles.len() - cob.rank())
}

fn run_cohomology() {
    for p in [2i64, 3, 5] {
        let r2 = h2::<F2>(p);
        let r3 = h2::<F3>(p);
        let r5 = h2::<F5>(p);
        let rq = h2::<Q>(p);
        println!("Z/{p}-two-graph with a generic order: dim H^2 over F_2, F_3, F_5, Q = {} {} {} {} (cocycles {} {} {} {})", r2.2, r3.2, r5.2, rq.2, r2.0, r3.0, r5.0, rq.0);
    }
}

fn main() {
    let args : Vec<String> = env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("eppa") => {
            let p : i64 = args[2].parse().unwrap();
            let n : usize = args[3].parse().unwrap();
            let seeds : u64 = args[4].parse().unwrap();
            let sample : usize = args.get(5).map(|s| s.parse().unwrap()).unwrap_or(0);
            run_eppa(p, n, seeds, sample);
        }
        Some("cohomology") => run_cohomology(),
        _ => eprintln!("usage: eppa13b_zp_eppa eppa P N SEEDS [SAMPLE] | cohomology"),
    }
}
