//! Independent checks for the report `proof/03-example-G1.md` (check report
//! `proof/03-example-G1-check.md`). This program uses only the standard
//! library. It does not use the code of `gap1_metric.rs`.
//!
//! Commands:
//!   neutral DMAX   all neutral sets (N, nu, e) for the distances 1..delta,
//!                  3 <= delta <= DMAX (Lemma 3.5, Remark 3.11, Section 3.7)
//!   lemma_m        Lemma (M) on all metric spaces S + {a, t}, |S| <= 3
//!   octagon        the windows A and B and the identity of Proposition 3.10

fn metric(a : usize, b : usize, c : usize) -> bool {
    a <= b + c && b <= a + c && c <= a + b
}

/// For the distances 1..delta: (n1) for a set N (bit mask over 1..delta).
fn n1(delta : usize, set : &[usize]) -> bool {
    set.iter().all(|&n| set.iter().all(|&n2| (1..=delta).all(|c| metric(n, n2, c))))
}

/// The values v in N that nu(a) may take by (n2).
fn n2_values(delta : usize, set : &[usize], a : usize) -> Vec<usize> {
    set.iter()
        .copied()
        .filter(|&v| (1..=delta).all(|b| (1..=delta).all(|c| !metric(a, b, c) || metric(v, b, c))))
        .collect()
}

fn n3(delta : usize, e : usize) -> bool {
    (1..=delta).all(|c| metric(e, c, c))
}

fn neutral(dmax : usize) {
    for delta in 3..=dmax {
        let mut found = 0;
        for mask in 1u32..(1 << delta) {
            let set : Vec<usize> = (1..=delta).filter(|&n| mask >> (n - 1) & 1 == 1).collect();
            if !n1(delta, &set) {
                continue;
            }
            let values : Vec<Vec<usize>> = (1..=delta).map(|a| n2_values(delta, &set, a)).collect();
            if values.iter().any(|v| v.is_empty()) {
                continue;
            }
            let es : Vec<usize> = set.iter().copied().filter(|&e| n3(delta, e)).collect();
            found += 1;
            println!("delta {} | N = {:?} | (n1) true | allowed nu(a) for a = 1..delta: {:?} | e with (n3): {:?}", delta, set, values, es);
        }
        println!("delta {} | number of sets N with (n1) and a map nu with (n2): {}", delta, found);
    }
    // Lemma 3.5 itself, for delta = 4 and the map of the report.
    let nu = |a : usize| if a <= 2 { 2 } else { 3 };
    let mut ok = true;
    for a in 1..=4 {
        for b in 1..=4 {
            for c in 1..=4 {
                if (a == 2 || a == 3) && (b == 2 || b == 3) && !metric(a, b, c) {
                    ok = false;
                }
                if metric(a, b, c) && !metric(nu(a), b, c) {
                    ok = false;
                }
            }
        }
        if !metric(2, a, a) {
            ok = false;
        }
    }
    println!("Lemma 3.5 for nu(1) = nu(2) = 2, nu(3) = nu(4) = 3: {}", ok);
}

/// All symmetric tables with values in 1..4 on k points that are metric.
fn metric_tables(k : usize) -> Vec<Vec<Vec<usize>>> {
    let pairs : Vec<(usize, usize)> = (0..k).flat_map(|i| (0..i).map(move |j| (i, j))).collect();
    let mut out = Vec::new();
    let total = 4usize.pow(pairs.len() as u32);
    for code in 0..total {
        let mut t = vec![vec![0; k]; k];
        let mut c = code;
        for &(i, j) in &pairs {
            let v = 1 + c % 4;
            c /= 4;
            t[i][j] = v;
            t[j][i] = v;
        }
        let mut good = true;
        'outer: for i in 0..k {
            for j in 0..i {
                for l in 0..j {
                    if !metric(t[i][j], t[i][l], t[j][l]) {
                        good = false;
                        break 'outer;
                    }
                }
            }
        }
        if good {
            out.push(t);
        }
    }
    out
}

/// Lemma (M): S = points 0..s-1, a_k = point s, t = point s + 1. The values
/// sigma(x) = d(a_k, x) form a Katetov function on S. The lemma says that
/// M = max(2, max |sigma(x) - d(x, t)|) is 2 or 3 and that
/// (M, sigma(x), d(x, t)) is metric for all x in S.
/// The program checks this on all metric spaces on S + {a_k, t}; it also
/// checks it when a_k and t are not required to be at a metric distance
/// from each other (only S + {a_k} and S + {t} are metric spaces).
fn lemma_m() {
    for s in 0..=3 {
        let mut count = 0;
        let mut failures = 0;
        let k = s + 2;
        // Only the tables on S + {a} and on S + {t} need to be metric;
        // enumerate S + {a, t} with an arbitrary value of d(a, t) and filter.
        let pairs : Vec<(usize, usize)> = (0..k).flat_map(|i| (0..i).map(move |j| (i, j))).collect();
        let total = 4usize.pow(pairs.len() as u32);
        for code in 0..total {
            let mut t = vec![vec![0; k]; k];
            let mut c = code;
            for &(i, j) in &pairs {
                let v = 1 + c % 4;
                c /= 4;
                t[i][j] = v;
                t[j][i] = v;
            }
            let check = |pts : &[usize]| {
                for (x, &i) in pts.iter().enumerate() {
                    for (y, &j) in pts.iter().enumerate().take(x) {
                        for &l in pts.iter().take(y) {
                            if !metric(t[i][j], t[i][l], t[j][l]) {
                                return false;
                            }
                        }
                    }
                }
                true
            };
            let with_a : Vec<usize> = (0..=s).collect();
            let with_t : Vec<usize> = (0..s).chain(std::iter::once(s + 1)).collect();
            if !check(&with_a) || !check(&with_t) || t[s][s + 1] != 1 {
                continue; // d(a, t) is not used; keep one value
            }
            count += 1;
            let l = (0..s).map(|x| t[s][x].abs_diff(t[x][s + 1])).max().unwrap_or(0);
            let m = l.max(2);
            let fits = (0..s).all(|x| metric(m, t[s][x], t[x][s + 1]));
            if !(m == 2 || m == 3) || !fits {
                failures += 1;
            }
        }
        println!("Lemma (M), |S| = {}: configurations {} | failures {}", s, count, failures);
    }
    let _ = metric_tables(0);
}

/// Path metric of a graph, with the value 99 for no path.
fn graph_metric(n : usize, edges : &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut t = vec![vec![99; n]; n];
    for (i, row) in t.iter_mut().enumerate() {
        row[i] = 0;
    }
    for &(a, b) in edges {
        t[a][b] = 1;
        t[b][a] = 1;
    }
    for k in 0..n {
        for a in 0..n {
            for b in 0..n {
                t[a][b] = t[a][b].min(t[a][k] + t[k][b]);
            }
        }
    }
    t
}

fn octagon() {
    // Points: c_i = i (0..8), E_j = 8 + j (0..4), y = 12.
    let c = |i : i64| (i.rem_euclid(8)) as usize;
    let e = |j : i64| 8 + (j.rem_euclid(4)) as usize;
    let y = 12usize;
    // Order: c0 < c2 < c4 < c6 < E0 < E1 < E2 < E3 < c1 < c3 < c5 < c7 < y.
    let order = [0usize, 2, 4, 6, 8, 9, 10, 11, 1, 3, 5, 7, 12];
    let mut rank = [0usize; 13];
    for (r, &p) in order.iter().enumerate() {
        rank[p] = r;
    }
    for window in ["A", "B"] {
        let mut edges = Vec::new();
        for i in 0..8 {
            edges.push((c(i), c(i + 1)));
        }
        for j in 0..4 {
            edges.push((e(j), c(2 * j - 1)));
            if window == "A" {
                edges.push((e(j), c(2 * j)));
            }
            edges.push((e(j), c(2 * j + 1)));
            edges.push((y, e(j)));
        }
        let d = graph_metric(13, &edges);
        let max = (0..13).flat_map(|a| (0..13).map(move |b| (a, b))).map(|(a, b)| d[a][b]).max().unwrap();
        let mut octagon_ok = true;
        for i in 0..8i64 {
            for j in 0..8i64 {
                let cyc = (i - j).rem_euclid(8).min((j - i).rem_euclid(8)) as usize;
                if d[c(i)][c(j)] != cyc {
                    octagon_ok = false;
                }
            }
        }
        // Formal sums over ordered pairs (p, q) with p < q in the order.
        use std::collections::BTreeMap;
        let mut v8 : BTreeMap<(usize, usize), i64> = BTreeMap::new();
        let mut sum : BTreeMap<(usize, usize), i64> = BTreeMap::new();
        let mut in_q1 = true;
        let pair = |p : usize, q : usize| if rank[p] < rank[q] { (p, q) } else { (q, p) };
        for i in 0..8i64 {
            let sign = if i % 2 == 0 { 1 } else { -1 };
            *v8.entry(pair(c(i), c(i + 1))).or_insert(0) += sign;
        }
        let mut duo_ok = true;
        let mut distances = Vec::new();
        let mut cogs : Vec<([usize; 2], [usize; 2])> = Vec::new();
        for j in 0..4i64 {
            cogs.push(([c(2 * j), c(2 * j + 1)], [e(j), c(2 * j - 1)]));
        }
        for j in 0..4i64 {
            cogs.push(([e(j), c(2 * j + 1)], [e(j + 1), y]));
        }
        for (a, b) in &cogs {
            // mixed tuples with signs
            for k in 0..4u32 {
                let t0 = if k & 1 == 1 { b[0] } else { a[0] };
                let t1 = if k & 2 == 2 { b[1] } else { a[1] };
                let sign = if k.count_ones() % 2 == 0 { 1 } else { -1 };
                if !(rank[t0] < rank[t1] && d[t0][t1] == 1) {
                    in_q1 = false;
                }
                *sum.entry((t0, t1)).or_insert(0) += sign;
            }
            // (t1), (t2), (t3) of Lemma 3.3 (b), S empty.
            let pts = [a[0], a[1], b[0], b[1]];
            let distinct = (0..4).all(|i| (0..i).all(|j| pts[i] != pts[j]));
            let mut ok = distinct;
            for i in 0..2 {
                if d[a[i]][b[i]] > 2 {
                    ok = false;
                }
                for &x in &pts {
                    if x == a[i] || x == b[i] {
                        continue;
                    }
                    if d[b[i]][x] != d[a[i]][x] {
                        ok = false;
                    }
                    let (lo, hi) = if rank[a[i]] < rank[b[i]] { (rank[a[i]], rank[b[i]]) } else { (rank[b[i]], rank[a[i]]) };
                    if lo < rank[x] && rank[x] < hi {
                        ok = false;
                    }
                }
            }
            duo_ok &= ok;
            distances.push((d[a[0]][b[0]], d[a[1]][b[1]]));
        }
        v8.retain(|_, v| *v != 0);
        sum.retain(|_, v| *v != 0);
        println!(
            "window {} | maximal distance {} | octagon metric on c_0..c_7: {} | all mixed tuples in Q_1: {} | (t1)-(t3) for the 8 pairs: {} | v_8 = sum of the 8 cogs over Z: {} | distances (d(a_1,b_1), d(a_2,b_2)): {:?}",
            window, max, octagon_ok, in_q1, duo_ok, v8 == sum, distances
        );
    }
}

fn main() {
    let args : Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("neutral") => neutral(args.get(1).and_then(|s| s.parse().ok()).unwrap_or(8)),
        Some("lemma_m") => lemma_m(),
        Some("octagon") => octagon(),
        _ => eprintln!("usage: checkg1_neutral (neutral DMAX | lemma_m | octagon)"),
    }
}
