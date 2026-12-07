//! Reading R2 of `proof/13b-eppa-counterexamples.md`: structures without a
//! linear order, Lin_F of the d-element subsets, and local coefficients
//! indexed by the orbits of pairs (a, b) with b a subset of a. This program
//! tests the "chirality" counterexamples of Section 6.
//!
//! Let O be an orbit of d-sets whose setwise stabilisers act on each a in O
//! by even permutations only. Then each a in O has a canonical orientation
//! (an ordering up to even permutations), and the oriented boundary
//!   bd(a) = sum_i (-1)^i (a_0, ..., a_{i-1}, a_{i+1}, ..., a_{d-1})
//! is an equivariant map from Lin_F O to the alternating (d-1)-chains.
//! W = ker bd is an equivariant subspace. For a finite window G:
//!   W_G     = the vectors of W with support in G (computed exactly);
//!   E_G(Q)  = the span of the local coefficients of W_G at the subsets of G
//!             in the orbit Q (a subspace of the true E_Q);
//!   Wh_G    = the vectors v of Lin_F O with support in G whose local
//!             coefficients lie in the spaces E_G(Q) (a subspace of the
//!             local closure of W, intersected with the vectors on G).
//! W_G is contained in Wh_G. If dim Wh_G > dim W_G, then the local closure of
//! W is not W.
//!
//! Cases:
//!   graph N SEED FIELD   : the random graph, d = 4, O = the 4-sets that induce
//!                          a path P_4 (canonical order: along the path);
//!                          window: a random graph on N vertices (SEED), or
//!                          SEED = c56: the disjoint union of C_5 and C_6
//!   twograph3 N SEED FIELD : the generic Z/3-two-graph, d = 3, O = the
//!                          3-sets with c != 0 (canonical order: c = 1);
//!                          window: a random Z/3-two-graph on N points
//! FIELD: 2 | 3 | 5 | q

use local_coefficients::field::{F2, F3, F5, Field, Q, Rng};
use local_coefficients::linalg::{nullspace, span};
use std::collections::BTreeMap;
use std::env;

/// The sign of the permutation that sorts `t` (distinct entries).
fn sort_sign(t : &[usize]) -> i64 {
    let mut s = 1;
    for i in 0..t.len() {
        for j in i + 1..t.len() {
            if t[i] > t[j] {
                s = -s;
            }
        }
    }
    s
}

struct Chiral {
    n : usize,
    d : usize,
    /// The sets of O, each as its canonical ordering.
    sets : Vec<Vec<usize>>,
    /// The position type of a set of positions J (a bit mask over 0..d).
    ptype : Box<dyn Fn(u32) -> u32>,
    /// The orbit class of a subset b of the window (a bit mask over 0..n).
    qclass : Box<dyn Fn(u32) -> u32>,
}

fn analyse<F : Field>(ch : &Chiral, verbose : bool) -> (usize, usize) {
    let m = ch.sets.len();
    // Boundary matrix: rows = (d-1)-subsets of the window, columns = sets of O.
    let mut rows_map : BTreeMap<u32, Vec<F>> = BTreeMap::new();
    for (col, a) in ch.sets.iter().enumerate() {
        for i in 0..ch.d {
            let face : Vec<usize> = a.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, &x)| x).collect();
            let sign = if i % 2 == 0 { 1 } else { -1 } * sort_sign(&face);
            let mask = face.iter().fold(0u32, |acc, &x| acc | (1 << x));
            let row = rows_map.entry(mask).or_insert_with(|| vec![F::zero(); m]);
            row[col] = row[col].add(&F::from_int(sign));
        }
    }
    let bd_rows : Vec<Vec<F>> = rows_map.values().cloned().collect();
    let w_basis = nullspace(&bd_rows, m);
    // Local coefficients: for each subset b with |b| < d that lies in some
    // set of O, the vector indexed by the position types of size |b|.
    // Collect the subsets b and the contributions.
    let mut contrib : BTreeMap<u32, Vec<(u32, usize)>> = BTreeMap::new(); // b -> list of (type, column)
    for (col, a) in ch.sets.iter().enumerate() {
        for j in 0u32..(1 << ch.d) - 1 {
            let mut b = 0u32;
            for k in 0..ch.d {
                if j >> k & 1 == 1 {
                    b |= 1 << a[k];
                }
            }
            contrib.entry(b).or_default().push(((ch.ptype)(j), col));
        }
    }
    // Coordinates: for each class Q, the list of types that occur.
    let mut types_of : BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for (b, list) in &contrib {
        let q = (ch.qclass)(*b);
        let e = types_of.entry(q).or_default();
        for (t, _) in list {
            if !e.contains(t) {
                e.push(*t);
            }
        }
    }
    let local = |v : &[F], b : u32| -> Vec<F> {
        let q = (ch.qclass)(b);
        let ts = &types_of[&q];
        let mut out = vec![F::zero(); ts.len()];
        for (t, col) in &contrib[&b] {
            let k = ts.iter().position(|x| x == t).unwrap();
            out[k] = out[k].add(&v[*col]);
        }
        out
    };
    // E_G(Q).
    let mut e_rows : BTreeMap<u32, Vec<Vec<F>>> = BTreeMap::new();
    for b in contrib.keys() {
        let q = (ch.qclass)(*b);
        for w in &w_basis {
            e_rows.entry(q).or_default().push(local(w, *b));
        }
    }
    // Conditions for Wh_G: for each b and each functional in the annihilator of E_G(Q).
    let mut cond_rows : Vec<Vec<F>> = Vec::new();
    for (q, ts) in &types_of {
        let rows = e_rows.get(q).cloned().unwrap_or_default();
        let ann = nullspace(&rows, ts.len());
        if verbose {
            let e = span(&rows, ts.len());
            println!("  class {q:#b}: coordinates {}, dim E_G = {}", ts.len(), e.rank());
        }
        for (b, list) in &contrib {
            if (ch.qclass)(*b) != *q {
                continue;
            }
            for lam in &ann {
                let mut row = vec![F::zero(); m];
                for (t, col) in list {
                    let k = ts.iter().position(|x| x == t).unwrap();
                    row[*col] = row[*col].add(&lam[k]);
                }
                cond_rows.push(row);
            }
        }
    }
    let wh = nullspace(&cond_rows, m);
    if verbose {
        // A vector of Wh_G outside W_G, with its boundary.
        let ws = span(&w_basis, m);
        for v in &wh {
            if !ws.contains(v) {
                let support : Vec<String> = v.iter().enumerate().filter(|(_, x)| !x.is_zero()).map(|(k, x)| format!("{}*{:?}", x, ch.sets[k])).collect();
                let bdv : usize = bd_rows.iter().filter(|r| {
                    let mut s = F::zero();
                    for (a, b) in r.iter().zip(v.iter()) {
                        s = s.add(&a.mul(b));
                    }
                    !s.is_zero()
                }).count();
                println!("  a vector of Wh_G outside W_G: {} ; its boundary has {} non-zero coefficients", support.join(" + "), bdv);
                break;
            }
        }
    }
    (w_basis.len(), wh.len())
}

fn graph_case(n : usize, seed : &str) -> Chiral {
    let mut adj = vec![vec![false; n.max(11)]; n.max(11)];
    let n = if seed == "c56" {
        // C_5 on 0..5 and C_6 on 5..11.
        for i in 0..5 {
            adj[i][(i + 1) % 5] = true;
            adj[(i + 1) % 5][i] = true;
        }
        for i in 0..6 {
            adj[5 + i][5 + (i + 1) % 6] = true;
            adj[5 + (i + 1) % 6][5 + i] = true;
        }
        11
    } else {
        let mut rng = Rng::new(seed.parse::<u64>().unwrap());
        for i in 0..n {
            for j in i + 1..n {
                if rng.coin() {
                    adj[i][j] = true;
                    adj[j][i] = true;
                }
            }
        }
        n
    };
    let mut sets = Vec::new();
    for a in 0..n {
        for b in a + 1..n {
            for c in b + 1..n {
                for d in c + 1..n {
                    let pts = [a, b, c, d];
                    // Is the induced graph a path? Find an ordering x0-x1-x2-x3.
                    let edges : Vec<(usize, usize)> = (0..4).flat_map(|i| (i + 1..4).map(move |j| (i, j))).filter(|&(i, j)| adj[pts[i]][pts[j]]).collect();
                    if edges.len() != 3 {
                        continue;
                    }
                    let deg : Vec<usize> = (0..4).map(|i| edges.iter().filter(|&&(x, y)| x == i || y == i).count()).collect();
                    let mut ds = deg.clone();
                    ds.sort();
                    if ds != vec![1, 1, 2, 2] {
                        continue;
                    }
                    // Walk from an end.
                    let start = (0..4).find(|&i| deg[i] == 1).unwrap();
                    let mut order = vec![start];
                    while order.len() < 4 {
                        let last = *order.last().unwrap();
                        let next = (0..4).find(|&j| !order.contains(&j) && adj[pts[last]][pts[j]]).unwrap();
                        order.push(next);
                    }
                    sets.push(order.iter().map(|&i| pts[i]).collect());
                }
            }
        }
    }
    let adj2 = adj.clone();
    Chiral {
        n,
        d : 4,
        sets,
        // Positions modulo the reversal i -> 3 - i.
        ptype : Box::new(|j : u32| {
            let r = (0..4).fold(0u32, |acc, i| if j >> i & 1 == 1 { acc | (1 << (3 - i)) } else { acc });
            j.min(r)
        }),
        // The isomorphism type of a set of at most 3 vertices: size and number of edges.
        qclass : Box::new(move |b : u32| {
            let pts : Vec<usize> = (0..32).filter(|i| b >> i & 1 == 1).collect();
            let mut e = 0;
            for i in 0..pts.len() {
                for j in i + 1..pts.len() {
                    if adj2[pts[i]][pts[j]] {
                        e += 1;
                    }
                }
            }
            (pts.len() as u32) * 16 + e
        }),
    }
}

fn twograph3_case(n : usize, seed : u64) -> Chiral {
    let mut rng = Rng::new(seed);
    let mut e = vec![vec![0i64; n]; n];
    for i in 0..n {
        for j in i + 1..n {
            let v = rng.below(3) as i64;
            e[i][j] = v;
            e[j][i] = (3 - v) % 3;
        }
    }
    let c = |x : usize, y : usize, z : usize| (e[y][z] - e[x][z] + e[x][y]).rem_euclid(3);
    let mut sets = Vec::new();
    for a in 0..n {
        for b in a + 1..n {
            for d in b + 1..n {
                match c(a, b, d) {
                    0 => {}
                    1 => sets.push(vec![a, b, d]),
                    _ => sets.push(vec![b, a, d]),
                }
            }
        }
    }
    Chiral {
        n,
        d : 3,
        sets,
        // Rotations act transitively on the positions of each size.
        ptype : Box::new(|j : u32| j.count_ones()),
        // For at most 2 points there is one orbit of each size.
        qclass : Box::new(|b : u32| b.count_ones()),
    }
}

fn run<F : Field>(ch : &Chiral) {
    let (w, wh) = analyse::<F>(ch, true);
    println!("  field {}: window with {} points, |O| = {}, dim W_G = {}, dim Wh_G = {}, local closure strictly larger: {}", F::field_name(), ch.n, ch.sets.len(), w, wh, wh > w);
}

/// Search for the smallest random window (graph case) with dim Wh_G > dim W_G.
fn search() {
    for n in 6..=10 {
        let mut found = 0;
        let mut tried = 0;
        for seed in 1..=400u64 {
            let ch = graph_case(n, &seed.to_string());
            if ch.sets.is_empty() {
                continue;
            }
            tried += 1;
            let (w, wh) = analyse::<Q>(&ch, false);
            if wh > w {
                found += 1;
                if found == 1 {
                    println!("n = {n}: first window with a larger local closure: seed {seed}, |O| = {}, dim W_G = {w}, dim Wh_G = {wh}", ch.sets.len());
                    println!("  P_4-sets (canonical order): {:?}", ch.sets);
                    let (w2, wh2) = analyse::<Q>(&ch, true);
                    assert_eq!((w2, wh2), (w, wh));
                }
            }
        }
        println!("n = {n}: {found} of {tried} random windows have dim Wh_G > dim W_G (over Q)");
    }
}

fn main() {
    let args : Vec<String> = env::args().collect();
    if args.get(1).map(|s| s.as_str()) == Some("search") {
        search();
        return;
    }
    let case = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let n : usize = args.get(2).map(|s| s.parse().unwrap()).unwrap_or(9);
    let seed = args.get(3).cloned().unwrap_or("1".into());
    let field = args.get(4).cloned().unwrap_or("3".into());
    let ch = match case {
        "graph" => graph_case(n, &seed),
        "twograph3" => twograph3_case(n, seed.parse().unwrap()),
        _ => {
            eprintln!("usage: eppa13b_chirality graph|twograph3 N SEED FIELD");
            return;
        }
    };
    println!("{case} N = {n} seed {seed}");
    match field.as_str() {
        "2" => run::<F2>(&ch),
        "3" => run::<F3>(&ch),
        "5" => run::<F5>(&ch),
        _ => run::<Q>(&ch),
    }
}
