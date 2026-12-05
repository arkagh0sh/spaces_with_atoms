// judge09_cherlin.rs
//
// Independent check, written for proof/09-check-judgement.md, of row 9 of
// proof/09-least-supports.md: Cherlin's primitive metric classes with free
// orders, no Henson constraints, 3 <= delta <= 14.
//
// Own encoding (from [ABH], Definition 1.6, Definition 3.1, Theorem 3.2 (II),
// (III), Definition 4.1, "in other words" form) and own tests. No code is
// shared with ls_binary.rs or check09_cherlin_h1.rs.
//
// Setting 2.9 of the report (coloured sets with a free order). By Theorem 2.12
// of the report, specialised to this setting:
//   O(C) = { l : {l, c, c} allowed for all c in C }   (C = colours of y to X)
//   a set K of colours inside O(C) is closed iff
//     k1, k2 in K, l in O(C), {k1, k2, l} allowed  ==>  l in K;
//   G_X is primitive on the orbit iff the closure of {l} is O(C) for all l in O(C).
// (H1) test: the orbit is infinite iff some l in O(C) has {l, l, l} allowed.
// Both tests are run for EVERY set C of colours (realisable or not); if all
// pass, (H1) and (PR) hold for every orbit, and (LS) follows (Lemma 1.3).
//
// Usage: judge09_cherlin [maxdelta]   (default 14)

use std::collections::BTreeSet;

type Table = Vec<Vec<Vec<bool>>>; // allowed[a][b][c], colours 1..=delta, index 0 unused

fn metric(a: usize, b: usize, c: usize) -> bool {
    a <= b + c && b <= a + c && c <= a + b
}

/// [ABH], Definition 1.6.
fn cherlin_table(delta: usize, k1: usize, k2: usize, c0: usize, c1: usize) -> Table {
    let mut t = vec![vec![vec![false; delta + 1]; delta + 1]; delta + 1];
    for a in 1..=delta {
        for b in 1..=delta {
            for c in 1..=delta {
                if !metric(a, b, c) {
                    continue;
                }
                let p = a + b + c;
                let m = a.min(b).min(c);
                let ok = if p % 2 == 1 {
                    2 * k1 < p && p < 2 * k2 + 2 * m && p < c1
                } else {
                    p < c0
                };
                t[a][b][c] = ok;
            }
        }
    }
    t
}

fn all_metric_table(delta: usize) -> Table {
    let mut t = vec![vec![vec![false; delta + 1]; delta + 1]; delta + 1];
    for a in 1..=delta {
        for b in 1..=delta {
            for c in 1..=delta {
                t[a][b][c] = metric(a, b, c);
            }
        }
    }
    t
}

fn table_from_list(n: usize, allowed: &[[usize; 3]]) -> Table {
    let mut t = vec![vec![vec![false; n + 1]; n + 1]; n + 1];
    for tr in allowed {
        let [a, b, c] = *tr;
        for &(x, y, z) in &[(a, b, c), (a, c, b), (b, a, c), (b, c, a), (c, a, b), (c, b, a)] {
            t[x][y][z] = true;
        }
    }
    t
}

/// Admissible ([ABH], Theorem 3.2, cases (II) and (III)) and acceptable (Definition 3.1),
/// K1 finite, and primitive ([ABH], Definition 4.1: C0, C1 >= 2 delta + 2 and some
/// triangle (delta, delta, a) with a >= 1 permitted).
fn primitive_admissible(delta: usize, k1: usize, k2: usize, c0: usize, c1: usize) -> bool {
    // acceptable
    if !(delta >= 3 && 1 <= k1 && k1 <= k2 && k2 <= 2 * delta) {
        return false;
    }
    if !(2 * delta + 1 <= c0 && c0 <= 3 * delta + 2 && 2 * delta + 1 <= c1 && c1 <= 3 * delta + 2) {
        return false;
    }
    if c0 % 2 != 0 || c1 % 2 != 1 {
        return false;
    }
    let c = c0.min(c1);
    let cp = c0.max(c1);
    let case2 = c <= 2 * delta + k1
        && c == 2 * k1 + 2 * k2 + 1
        && k1 + k2 >= delta
        && k1 + 2 * k2 <= 2 * delta - 1
        && (cp == c + 1 || (cp > c + 1 && k1 == k2 && 3 * k2 == 2 * delta - 1));
    let case3 = c > 2 * delta + k1
        && k1 + 2 * k2 >= 2 * delta - 1
        && 3 * k2 >= 2 * delta
        && (k1 + 2 * k2 != 2 * delta - 1 || c >= 2 * delta + k1 + 2)
        && (cp <= c + 1 || c >= 2 * delta + k2);
    if !(case2 || case3) {
        return false;
    }
    if c0 < 2 * delta + 2 || c1 < 2 * delta + 2 {
        return false;
    }
    let t = cherlin_table(delta, k1, k2, c0, c1);
    (1..=delta).any(|a| t[delta][delta][a])
}

fn o_of(t: &Table, n: usize, cset: u32) -> Vec<usize> {
    (1..=n)
        .filter(|&l| (1..=n).all(|c| cset & (1 << c) == 0 || t[l][c][c]))
        .collect()
}

fn closure(t: &Table, o: &[usize], start: usize) -> BTreeSet<usize> {
    let mut k: BTreeSet<usize> = BTreeSet::new();
    k.insert(start);
    loop {
        let mut added = false;
        let cur: Vec<usize> = k.iter().cloned().collect();
        for &l in o {
            if k.contains(&l) {
                continue;
            }
            if cur.iter().any(|&a| cur.iter().any(|&b| t[a][b][l])) {
                k.insert(l);
                added = true;
            }
        }
        if !added {
            return k;
        }
    }
}

/// Returns (h1_ok, pr_ok, first failing set C for (H1), first failing set C for (PR)).
fn test(t: &Table, n: usize) -> (bool, bool, Option<u32>, Option<u32>) {
    let mut h1 = true;
    let mut pr = true;
    let mut fh = None;
    let mut fp = None;
    for cset in 0u32..(1u32 << (n + 1)) {
        if cset & 1 == 1 {
            continue; // bit 0 unused
        }
        let o = o_of(t, n, cset);
        if !o.iter().any(|&l| t[l][l][l]) {
            if h1 {
                fh = Some(cset);
            }
            h1 = false;
        }
        for &l in &o {
            if closure(t, &o, l).len() != o.len() {
                if pr {
                    fp = Some(cset);
                }
                pr = false;
                break;
            }
        }
    }
    (h1, pr, fh, fp)
}

fn fmt_set(cset: Option<u32>, n: usize) -> String {
    match cset {
        None => "-".to_string(),
        Some(s) => format!("{:?}", (1..=n).filter(|c| s & (1 << c) != 0).collect::<Vec<_>>()),
    }
}

fn main() {
    let maxdelta: usize = std::env::args().nth(1).map(|s| s.parse().unwrap()).unwrap_or(14);

    // Controls.
    println!("controls (expected: H1 yes, PR yes for M_delta, U_3, M_3^c; PR no for (Q,E,<))");
    for d in 1..=8 {
        let (h, p, _, fp) = test(&all_metric_table(d), d);
        println!("  M_{:<2}            H1 {:5} PR {:5} first PR failure {}", d, h, p, fmt_set(fp, d));
    }
    {
        // U_3 of the note: distances 1..4, no (1,1,1).
        let mut t = all_metric_table(4);
        t[1][1][1] = false;
        let (h, p, _, _) = test(&t, 4);
        println!("  U_3 (note)       H1 {:5} PR {:5}", h, p);
        // M_3^c: distances 1..3, no (2,3,3), (3,3,3).
        let mut t = all_metric_table(3);
        for &(a, b, c) in &[(2, 3, 3), (3, 2, 3), (3, 3, 2), (3, 3, 3)] {
            t[a][b][c] = false;
        }
        let (h, p, _, _) = test(&t, 3);
        println!("  M_3^c            H1 {:5} PR {:5}", h, p);
        // (Q,E,<) with dense classes: colour 1 = E, 2 = N; allowed EEE, ENN, NNN.
        let t = table_from_list(2, &[[1, 1, 1], [1, 2, 2], [2, 2, 2]]);
        let (h, p, _, fp) = test(&t, 2);
        println!("  (Q,E,<)          H1 {:5} PR {:5} first PR failure {}", h, p, fmt_set(fp, 2));
    }

    {
        // Negative control for (H1): the antipodal class (3, 1, 2, 8, 7) of [ABH], Table 1
        // (the edges of length delta form a matching, so it has algebraicity).
        let t = cherlin_table(3, 1, 2, 8, 7);
        let (h, p, fh, _) = test(&t, 3);
        println!("  antipodal (3,1,2,8,7)  H1 {:5} PR {:5} first H1 failure {}  (expected H1 false)", h, p, fmt_set(fh, 3));
    }
    // Cherlin classes.
    let mut seen: BTreeSet<(usize, Vec<bool>)> = BTreeSet::new();
    let mut nparams = 0usize;
    let (mut nh1, mut npr) = (0usize, 0usize);
    let mut per_delta = vec![0usize; maxdelta + 1];
    for delta in 3..=maxdelta {
        for k1 in 1..=2 * delta {
            for k2 in k1..=2 * delta {
                for c0 in (2 * delta + 1)..=(3 * delta + 2) {
                    for c1 in (2 * delta + 1)..=(3 * delta + 2) {
                        if !primitive_admissible(delta, k1, k2, c0, c1) {
                            continue;
                        }
                        nparams += 1;
                        let t = cherlin_table(delta, k1, k2, c0, c1);
                        let mut bits: Vec<bool> = Vec::new();
                        for a in 1..=delta {
                            for b in 1..=delta {
                                for c in 1..=delta {
                                    bits.push(t[a][b][c]);
                                }
                            }
                        }
                        let key2 = (delta, bits);
                        if !seen.insert(key2) {
                            continue;
                        }
                        per_delta[delta] += 1;
                        let (h, p, fh, fp) = test(&t, delta);
                        if h {
                            nh1 += 1;
                        } else {
                            println!("  H1 FAILS  {:?}  C = {}", (delta, k1, k2, c0, c1), fmt_set(fh, delta));
                        }
                        if p {
                            npr += 1;
                        } else {
                            println!("  PR FAILS  {:?}  C = {}", (delta, k1, k2, c0, c1), fmt_set(fp, delta));
                        }
                    }
                }
            }
        }
    }
    println!(
        "cherlin 3..={}: parameter sets {}  distinct classes {}  (H1) pass {}  (PR) pass {}",
        maxdelta,
        nparams,
        seen.len(),
        nh1,
        npr
    );
    println!("distinct classes per delta: {:?}", &per_delta[3..]);
}
