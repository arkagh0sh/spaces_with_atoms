//! Checks for proof/15b-eppa-rationals-unordered.md.
//!
//! The two structures of Section 2:
//!   K_Q ("relative orientation"): every ordered pair (e, f) of disjoint
//!       2-subsets carries an orientation of f.
//!   K_P ("relative pointing"): every ordered pair (e, f) of a 2-subset e
//!       and a disjoint 3-subset f carries a point of f.
//! All choices are independent, so a structure on n points is any function
//! on the set of "slots" (e, f).
//!
//! A. K_Q, points {z=0, a=1, b=2, *=3}: no structure is invariant under the
//!    permutation (a b) that fixes z and * (Proposition 2.6, no twin rule).
//! B. K_Q: for n = 4..7, the permutations g of {0..n-1} that preserve some
//!    structure all have odd order (Proposition 2.7). For n = 4 also a direct
//!    check: all 64 structures, automorphism groups by brute force.
//! C. K_P, points {z=0, a=1, b=2, c=3, *=4}: no structure is invariant under
//!    (a b c) fixing z and * (Proposition 2.8, no twin rule).
//! D. K_P: for n = 5..7, the cycle types of the permutations that preserve
//!    some structure; no such permutation has a 3-cycle and two fixed points
//!    (Proposition 2.8, last claim).
//!
//! Criterion used in B and D (proved in the report, Section 5): a
//! permutation g preserves some structure if and only if, for every slot s
//! with g-orbit of length k, the power g^k (which maps s to itself) fixes
//! some value of s. Then the values can be propagated along the orbit.
//!
//! Run: cargo run --release --example eppaq15b_checks

use std::collections::BTreeMap;

fn perms(n: usize) -> Vec<Vec<usize>> {
    fn rec(n: usize, cur: &mut Vec<usize>, used: &mut Vec<bool>, out: &mut Vec<Vec<usize>>) {
        if cur.len() == n {
            out.push(cur.clone());
            return;
        }
        for i in 0..n {
            if !used[i] {
                used[i] = true;
                cur.push(i);
                rec(n, cur, used, out);
                cur.pop();
                used[i] = false;
            }
        }
    }
    let mut out = Vec::new();
    rec(n, &mut Vec::new(), &mut vec![false; n], &mut out);
    out
}

fn subsets(n: usize, k: usize) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    for mask in 0u32..(1u32 << n) {
        if mask.count_ones() as usize == k {
            out.push((0..n).filter(|i| mask >> i & 1 == 1).collect());
        }
    }
    out
}

fn sorted(mut v: Vec<usize>) -> Vec<usize> {
    v.sort();
    v
}

fn order(g: &[usize]) -> usize {
    let n = g.len();
    let mut seen = vec![false; n];
    let mut l = 1usize;
    for i in 0..n {
        if !seen[i] {
            let mut c = 0;
            let mut j = i;
            while !seen[j] {
                seen[j] = true;
                j = g[j];
                c += 1;
            }
            l = lcm(l, c);
        }
    }
    l
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}
fn lcm(a: usize, b: usize) -> usize {
    a / gcd(a, b) * b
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

fn compose_pow(g: &[usize], k: usize) -> Vec<usize> {
    let n = g.len();
    (0..n)
        .map(|i| {
            let mut j = i;
            for _ in 0..k {
                j = g[j];
            }
            j
        })
        .collect()
}

/// A slot is (e, f) with e, f disjoint sorted sets. Values: for K_Q an
/// ordered pair (u, w) with {u, w} = f; for K_P a point of f.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Q,
    P,
}

fn slots(n: usize, kind: Kind) -> Vec<(Vec<usize>, Vec<usize>)> {
    let fk = if kind == Kind::Q { 2 } else { 3 };
    let mut out = Vec::new();
    for e in subsets(n, 2) {
        for f in subsets(n, fk) {
            if e.iter().all(|x| !f.contains(x)) {
                out.push((e.clone(), f));
            }
        }
    }
    out
}

/// Values of a slot, as vectors of points: K_Q: (u, w) and (w, u);
/// K_P: [p] for p in f.
fn values(f: &[usize], kind: Kind) -> Vec<Vec<usize>> {
    match kind {
        Kind::Q => vec![vec![f[0], f[1]], vec![f[1], f[0]]],
        Kind::P => f.iter().map(|&p| vec![p]).collect(),
    }
}

/// Does g preserve some structure of the given kind on n points?
fn has_invariant(g: &[usize], kind: Kind, sl: &[(Vec<usize>, Vec<usize>)]) -> bool {
    let idx: BTreeMap<(Vec<usize>, Vec<usize>), usize> =
        sl.iter().cloned().enumerate().map(|(i, s)| (s, i)).collect();
    let img = |s: &(Vec<usize>, Vec<usize>)| -> usize {
        let e = sorted(s.0.iter().map(|&x| g[x]).collect());
        let f = sorted(s.1.iter().map(|&x| g[x]).collect());
        idx[&(e, f)]
    };
    let mut done = vec![false; sl.len()];
    for i in 0..sl.len() {
        if done[i] {
            continue;
        }
        // orbit of slot i
        let mut k = 0;
        let mut j = i;
        loop {
            done[j] = true;
            j = img(&sl[j]);
            k += 1;
            if j == i {
                break;
            }
        }
        let gk = compose_pow(g, k);
        let ok = values(&sl[i].1, kind)
            .iter()
            .any(|val| val.iter().all(|&x| gk[x] == x));
        if !ok {
            return false;
        }
    }
    true
}

fn main() {
    let mut all_ok = true;

    // ---------------- A
    {
        let sl = slots(4, Kind::Q);
        assert_eq!(sl.len(), 6);
        let sigma = vec![0, 2, 1, 3]; // z=0 fixed, a=1 <-> b=2, *=3 fixed
        let mut inv = 0;
        for mask in 0u32..(1 << sl.len()) {
            // structure: slot s gets value index (mask>>s)&1
            let val = |s: usize| values(&sl[s].1, Kind::Q)[((mask >> s) & 1) as usize].clone();
            let mut ok = true;
            for s in 0..sl.len() {
                let e2 = sorted(sl[s].0.iter().map(|&x| sigma[x]).collect());
                let f2 = sorted(sl[s].1.iter().map(|&x| sigma[x]).collect());
                let t = sl.iter().position(|q| q.0 == e2 && q.1 == f2).unwrap();
                let mapped: Vec<usize> = val(s).iter().map(|&x| sigma[x]).collect();
                if mapped != val(t) {
                    ok = false;
                    break;
                }
            }
            if ok {
                inv += 1;
            }
        }
        println!("A. K_Q on {{z,a,b,*}}: 64 structures, invariant under (a b): {}", inv);
        let pass = inv == 0 && !has_invariant(&sigma, Kind::Q, &sl);
        println!("A. {}", if pass { "PASS" } else { "FAIL" });
        all_ok &= pass;
    }

    // ---------------- B
    {
        let mut pass = true;
        // direct check, n = 4
        let sl = slots(4, Kind::Q);
        let ps = perms(4);
        let mut aut_orders: BTreeMap<usize, usize> = BTreeMap::new();
        let mut union_auts = vec![false; ps.len()];
        for mask in 0u32..(1 << sl.len()) {
            let val = |s: usize| values(&sl[s].1, Kind::Q)[((mask >> s) & 1) as usize].clone();
            let mut aut = 0usize;
            for (pi, g) in ps.iter().enumerate() {
                let mut ok = true;
                for s in 0..sl.len() {
                    let e2 = sorted(sl[s].0.iter().map(|&x| g[x]).collect());
                    let f2 = sorted(sl[s].1.iter().map(|&x| g[x]).collect());
                    let t = sl.iter().position(|q| q.0 == e2 && q.1 == f2).unwrap();
                    let mapped: Vec<usize> = val(s).iter().map(|&x| g[x]).collect();
                    if mapped != val(t) {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    aut += 1;
                    union_auts[pi] = true;
                }
            }
            *aut_orders.entry(aut).or_insert(0) += 1;
            if aut % 2 == 0 {
                pass = false;
            }
        }
        println!("B. K_Q, n = 4, direct: |Aut| -> number of structures: {:?}", aut_orders);
        // compare with the criterion
        for (pi, g) in ps.iter().enumerate() {
            if has_invariant(g, Kind::Q, &sl) != union_auts[pi] {
                pass = false;
                println!("B. criterion disagrees for g = {:?}", g);
            }
        }
        for n in 4..=7 {
            let sl = slots(n, Kind::Q);
            let mut types: BTreeMap<Vec<usize>, usize> = BTreeMap::new();
            for g in perms(n) {
                if has_invariant(&g, Kind::Q, &sl) {
                    *types.entry(cycle_type(&g)).or_insert(0) += 1;
                    if order(&g) % 2 == 0 {
                        pass = false;
                    }
                }
            }
            println!(
                "B. K_Q, n = {}: cycle types of permutations preserving some structure: {:?}",
                n,
                types.keys().collect::<Vec<_>>()
            );
        }
        println!("B. {}", if pass { "PASS" } else { "FAIL" });
        all_ok &= pass;
    }

    // ---------------- C
    {
        let sl = slots(5, Kind::P);
        assert_eq!(sl.len(), 10);
        let sigma = vec![0, 2, 3, 1, 4]; // z=0, a->b->c->a, *=4
        let mut inv = 0u64;
        let total = 3u64.pow(sl.len() as u32);
        for code in 0..total {
            let mut c = code;
            let mut choice = vec![0usize; sl.len()];
            for s in 0..sl.len() {
                choice[s] = (c % 3) as usize;
                c /= 3;
            }
            let val = |s: usize| sl[s].1[choice[s]];
            let mut ok = true;
            for s in 0..sl.len() {
                let e2 = sorted(sl[s].0.iter().map(|&x| sigma[x]).collect());
                let f2 = sorted(sl[s].1.iter().map(|&x| sigma[x]).collect());
                let t = sl.iter().position(|q| q.0 == e2 && q.1 == f2).unwrap();
                if sigma[val(s)] != val(t) {
                    ok = false;
                    break;
                }
            }
            if ok {
                inv += 1;
            }
        }
        println!(
            "C. K_P on {{z,a,b,c,*}}: {} structures, invariant under (a b c): {}",
            total, inv
        );
        let pass = inv == 0 && !has_invariant(&sigma, Kind::P, &sl);
        println!("C. {}", if pass { "PASS" } else { "FAIL" });
        all_ok &= pass;
    }

    // ---------------- D
    {
        let mut pass = true;
        for n in 5..=7 {
            let sl = slots(n, Kind::P);
            let mut types: BTreeMap<Vec<usize>, usize> = BTreeMap::new();
            let mut orders: BTreeMap<usize, usize> = BTreeMap::new();
            for g in perms(n) {
                if has_invariant(&g, Kind::P, &sl) {
                    let ct = cycle_type(&g);
                    let fixed = ct.iter().filter(|&&c| c == 1).count();
                    if ct.contains(&3) && fixed >= 2 {
                        pass = false;
                    }
                    *types.entry(ct).or_insert(0) += 1;
                    *orders.entry(order(&g)).or_insert(0) += 1;
                }
            }
            println!(
                "D. K_P, n = {}: cycle types preserving some structure: {:?}",
                n,
                types.keys().collect::<Vec<_>>()
            );
            println!("D. K_P, n = {}: element orders that occur: {:?}", n, orders.keys().collect::<Vec<_>>());
        }
        println!("D. {}", if pass { "PASS" } else { "FAIL" });
        all_ok &= pass;
    }

    // ---------------- E
    // Example 3.1: points z=0, z'=1, x=2, y=3, w=4. The lifting conditions
    //   P1: {z,z',y,w} ~ {z,z',x,w} via y -> x (z, z', w fixed)
    //   P2: {z,z',x,w} ~ {z,z',x,y} via w -> y (z, z', x fixed)
    //   P3: {z,z',x,y} ~ {z,z',y,w} via x -> w (z, z', y fixed)
    // have no common solution in K_Q (structures on the three 4-sets).
    {
        let n = 5;
        let sl = slots(n, Kind::Q);
        // slots inside a 4-set U
        let inside = |u: &[usize]| -> Vec<usize> {
            (0..sl.len())
                .filter(|&s| sl[s].0.iter().chain(sl[s].1.iter()).all(|x| u.contains(x)))
                .collect()
        };
        let sets: Vec<Vec<usize>> = vec![vec![0, 1, 2, 3], vec![0, 1, 2, 4], vec![0, 1, 3, 4]];
        let ins: Vec<Vec<usize>> = sets.iter().map(|u| inside(u)).collect();
        // constraints: (from set index, to set index, point map as full permutation of 0..5)
        // P1: X_yw -> X_xw, y->x, x->y (x not in X_yw, so any completion), w,z,z' fixed
        let cons: Vec<(usize, usize, Vec<usize>)> = vec![
            (2, 1, vec![0, 1, 3, 2, 4]), // y(3)->x(2)
            (1, 0, vec![0, 1, 2, 4, 3]), // w(4)->y(3)
            (0, 2, vec![0, 1, 4, 3, 2]), // x(2)->w(4)
        ];
        // count solutions for all three constraints, and for P1, P2 only (control)
        let mut solutions = 0u64;
        let mut control = 0u64;
        // a structure on the union of the three sets: value bit per slot
        let all_slots: Vec<usize> = {
            let mut v: Vec<usize> = ins.iter().flatten().cloned().collect();
            v.sort();
            v.dedup();
            v
        };
        for mask in 0u64..(1u64 << all_slots.len()) {
            let bit = |s: usize| -> usize {
                let k = all_slots.iter().position(|&t| t == s).unwrap();
                ((mask >> k) & 1) as usize
            };
            let val = |s: usize| values(&sl[s].1, Kind::Q)[bit(s)].clone();
            let mut sat = vec![true; cons.len()];
            for (ci, (from, _to, g)) in cons.iter().enumerate() {
                for &s in &ins[*from] {
                    let e2 = sorted(sl[s].0.iter().map(|&x| g[x]).collect());
                    let f2 = sorted(sl[s].1.iter().map(|&x| g[x]).collect());
                    let t = sl.iter().position(|q| q.0 == e2 && q.1 == f2).unwrap();
                    let mapped: Vec<usize> = val(s).iter().map(|&x| g[x]).collect();
                    if mapped != val(t) {
                        sat[ci] = false;
                    }
                }
            }
            if sat.iter().all(|&b| b) {
                solutions += 1;
            }
            if sat[0] && sat[1] {
                control += 1;
            }
        }
        println!("E. control: structures satisfying P1 and P2 only: {} (expected 64)", control);
        println!(
            "E. K_Q: structures on the three 4-sets {{z,z',p,q}} satisfying P1, P2, P3: {} (of 2^{})",
            solutions,
            all_slots.len()
        );
        let pass = solutions == 0 && control == 64;
        println!("E. {}", if pass { "PASS" } else { "FAIL" });
        all_ok &= pass;
    }

    println!("ALL: {}", if all_ok { "PASS" } else { "FAIL" });
}
