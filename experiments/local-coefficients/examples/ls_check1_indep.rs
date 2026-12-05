//! Independent check of Theorem 2.12 and Corollary 2.13 of
//! `proof/09-least-supports.md` (referee report `proof/09-check-1.md`).
//!
//! This program does not share code with `ls_binary.rs`. It uses a different
//! encoding of the structures and a different algorithm for the closed sets:
//! for every set P of types it enumerates ALL subsets C of Orb(P) and tests
//! the two conditions of "closed in Orb(P)" directly (it does not compute
//! closures of {t, t^-1}). The number of closed sets is the number of
//! invariant equivalence relations on the orbit (Theorem 2.12 (2)); the
//! orbit is primitive if and only if this number is at most 2.
//! Realisability of a profile is decided by a backtracking search over the
//! types of the pairs of the points of X.
//!
//! Usage: ls_check1_indep            (all structures)
//!        ls_check1_indep NAME       (one structure, all profiles printed)

use std::env;

/// A finite structure on at most three points: for every relation index i
/// a matrix rel[i][p][q] (irreflexive binary relations), or, for the
/// coloured structures, a distance matrix and an order.
#[derive(Clone)]
struct Small {
    m : usize,
    rel : Vec<[[bool; 3]; 3]>,
}

/// One binary structure: the list of types of ordered pairs and the table
/// of allowed 3-point structures.
struct Structure {
    name : String,
    expected : &'static str,
    tnames : Vec<String>,
    inv : Vec<usize>,
    /// tri[a][b][c]: the 3-point structure with tau(0,1) = a, tau(1,2) = b,
    /// tau(0,2) = c is in the age
    tri : Vec<Vec<Vec<bool>>>,
}

/// Build a structure from k irreflexive binary relations and an age
/// predicate on structures with 2 or 3 points.
fn from_axioms(name : &str, expected : &'static str, k : usize, axioms : &dyn Fn(&Small) -> bool) -> Structure {
    // enumerate the 2-point structures on {0, 1}
    let mut types : Vec<Vec<(bool, bool)>> = Vec::new();
    for code in 0..(1u32 << (2 * k)) {
        let mut s = Small { m : 2, rel : vec![[[false; 3]; 3]; k] };
        let mut t = Vec::new();
        for i in 0..k {
            let f = (code >> (2 * i)) & 1 == 1;
            let b = (code >> (2 * i + 1)) & 1 == 1;
            s.rel[i][0][1] = f;
            s.rel[i][1][0] = b;
            t.push((f, b));
        }
        if axioms(&s) {
            types.push(t);
        }
    }
    let n = types.len();
    let inv : Vec<usize> = (0..n)
        .map(|a| {
            let r : Vec<(bool, bool)> = types[a].iter().map(|&(f, b)| (b, f)).collect();
            types.iter().position(|t| *t == r).unwrap()
        })
        .collect();
    let put = |s : &mut Small, t : &Vec<(bool, bool)>, p : usize, q : usize| {
        for i in 0..k {
            s.rel[i][p][q] = t[i].0;
            s.rel[i][q][p] = t[i].1;
        }
    };
    let mut tri = vec![vec![vec![false; n]; n]; n];
    for a in 0..n {
        for b in 0..n {
            for c in 0..n {
                let mut s = Small { m : 3, rel : vec![[[false; 3]; 3]; k] };
                put(&mut s, &types[a], 0, 1);
                put(&mut s, &types[b], 1, 2);
                put(&mut s, &types[c], 0, 2);
                tri[a][b][c] = axioms(&s);
            }
        }
    }
    let tnames = types
        .iter()
        .map(|t| {
            t.iter()
                .enumerate()
                .map(|(i, &(f, b))| format!("R{}{}", i, match (f, b) { (true, true) => "=", (true, false) => ">", (false, true) => "<", _ => "0" }))
                .collect::<Vec<_>>()
                .join("")
        })
        .collect();
    Structure { name : name.to_string(), expected, tnames, inv, tri }
}

/// A metric structure with distances 1..=delta and a free linear order;
/// `forbidden` lists sorted triangles that are not allowed.
fn metric(name : &str, expected : &'static str, delta : usize, forbidden : &[[usize; 3]]) -> Structure {
    // type = (distance, up): up means u < v
    let mut types = Vec::new();
    for d in 1..=delta {
        for up in [true, false] {
            types.push((d, up));
        }
    }
    let n = types.len();
    let inv : Vec<usize> = (0..n).map(|a| types.iter().position(|&t| t == (types[a].0, !types[a].1)).unwrap()).collect();
    let mut tri = vec![vec![vec![false; n]; n]; n];
    for a in 0..n {
        for b in 0..n {
            for c in 0..n {
                let (d01, u01) = types[a];
                let (d12, u12) = types[b];
                let (d02, u02) = types[c];
                // order: is there a linear order of {0,1,2} with these comparisons?
                let perms = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
                let pos = |p : &[usize; 3], x : usize| p.iter().position(|&y| y == x).unwrap();
                let ord_ok = perms.iter().any(|p| {
                    (pos(p, 0) < pos(p, 1)) == u01 && (pos(p, 1) < pos(p, 2)) == u12 && (pos(p, 0) < pos(p, 2)) == u02
                });
                let mut s = [d01, d12, d02];
                s.sort();
                let met = s[2] <= s[0] + s[1];
                tri[a][b][c] = ord_ok && met && !forbidden.contains(&s);
            }
        }
    }
    let tnames = types.iter().map(|&(d, up)| format!("d{}{}", d, if up { "^" } else { "v" })).collect();
    Structure { name : name.to_string(), expected, tnames, inv, tri }
}

// ---------------------------------------------------------------- axioms

fn pts(s : &Small) -> Vec<usize> {
    (0..s.m).collect()
}

fn strict_linear(s : &Small, i : usize) -> bool {
    let p = pts(s);
    for &a in &p {
        for &b in &p {
            if a != b && (s.rel[i][a][b] == s.rel[i][b][a]) {
                return false; // not total or not antisymmetric
            }
            for &c in &p {
                if a != b && b != c && a != c && s.rel[i][a][b] && s.rel[i][b][c] && !s.rel[i][a][c] {
                    return false;
                }
            }
        }
    }
    true
}

fn sym(s : &Small, i : usize) -> bool {
    let p = pts(s);
    p.iter().all(|&a| p.iter().all(|&b| a == b || s.rel[i][a][b] == s.rel[i][b][a]))
}

fn triangle_free(s : &Small, i : usize) -> bool {
    !(s.m == 3 && s.rel[i][0][1] && s.rel[i][1][2] && s.rel[i][0][2])
}

/// E (without the diagonal) is the restriction of an equivalence relation.
fn equiv(s : &Small, i : usize) -> bool {
    if !sym(s, i) {
        return false;
    }
    let p = pts(s);
    for &a in &p {
        for &b in &p {
            for &c in &p {
                if a != b && b != c && a != c && s.rel[i][a][b] && s.rel[i][b][c] && !s.rel[i][a][c] {
                    return false;
                }
            }
        }
    }
    true
}

/// The classes of E (index e) are convex for the order (index o).
fn convex(s : &Small, o : usize, e : usize) -> bool {
    let p = pts(s);
    for &a in &p {
        for &b in &p {
            for &c in &p {
                if a != b && b != c && a != c && s.rel[o][a][b] && s.rel[o][b][c] && s.rel[e][a][c] && !s.rel[e][a][b] {
                    return false;
                }
            }
        }
    }
    true
}

fn all_structures() -> Vec<Structure> {
    vec![
        from_axioms("random ordered graph", "yes", 2, &|s| strict_linear(s, 0) && sym(s, 1)),
        from_axioms("random ordered K3-free graph", "yes", 2, &|s| strict_linear(s, 0) && sym(s, 1) && triangle_free(s, 1)),
        metric("U_3 of the note (1..4, no (1,1,1))", "yes", 4, &[[1, 1, 1]]),
        metric("M_3^c (1..3, no (2,3,3), (3,3,3))", "yes", 3, &[[2, 3, 3], [3, 3, 3]]),
        metric("M_6 (1..6)", "yes", 6, &[]),
        from_axioms("(Q, E, <), dense classes", "no", 2, &|s| strict_linear(s, 0) && equiv(s, 1)),
        from_axioms("convexly ordered equivalence", "no", 2, &|s| strict_linear(s, 0) && equiv(s, 1) && convex(s, 0, 1)),
    ]
}

// ---------------------------------------------------------------- analysis

/// Orb(P) as a list of booleans.
fn orb(st : &Structure, p : &[usize]) -> Vec<bool> {
    let n = st.tnames.len();
    (0..n).map(|t| p.iter().all(|&q| st.tri[t][q][q])).collect()
}

/// All closed subsets of Orb(P), by enumeration of all subsets.
fn closed_sets(st : &Structure, o : &[bool]) -> Vec<Vec<usize>> {
    let elems : Vec<usize> = (0..o.len()).filter(|&t| o[t]).collect();
    let k = elems.len();
    let mut out = Vec::new();
    for mask in 0u64..(1u64 << k) {
        let inc = |t : usize| -> bool {
            match elems.iter().position(|&e| e == t) {
                Some(j) => (mask >> j) & 1 == 1,
                None => false,
            }
        };
        let c : Vec<usize> = (0..k).filter(|&j| (mask >> j) & 1 == 1).map(|j| elems[j]).collect();
        // (i) closed under inverse
        if !c.iter().all(|&t| inc(st.inv[t])) {
            continue;
        }
        // (ii) t1, t2 in C, t3 in Orb(P), Y(t1, t2, t3) in the age => t3 in C
        let mut good = true;
        'outer: for &t1 in &c {
            for &t2 in &c {
                for &t3 in &elems {
                    if st.tri[t1][t2][t3] && !inc(t3) {
                        good = false;
                        break 'outer;
                    }
                }
            }
        }
        if good {
            out.push(c);
        }
    }
    out
}

/// Is there a finite set X = {x_q : q in P} and a point y with
/// tau(y, x_q) = q, all of whose 3-point substructures are in the age?
fn realisable(st : &Structure, p : &[usize]) -> bool {
    let k = p.len();
    let n = st.tnames.len();
    // pairs (i, j), i < j, in the order (0,1), (0,2), (1,2), (0,3), (1,3), (2,3), ...
    let mut pairs = Vec::new();
    for j in 0..k {
        for i in 0..j {
            pairs.push((i, j));
        }
    }
    let mut s = vec![vec![usize::MAX; k]; k];
    fn go(st : &Structure, p : &[usize], pairs : &[(usize, usize)], idx : usize, s : &mut Vec<Vec<usize>>, n : usize) -> bool {
        if idx == pairs.len() {
            return true;
        }
        let (i, j) = pairs[idx];
        for t in 0..n {
            // the triangle y, x_i, x_j: tau(y, x_i) = p_i, tau(x_i, x_j) = t, tau(y, x_j) = p_j
            if !st.tri[p[i]][t][p[j]] {
                continue;
            }
            // triangles x_h, x_i, x_j with h < i: all their pairs are assigned
            let mut ok = true;
            for h in 0..i {
                if !st.tri[s[h][i]][t][s[h][j]] {
                    ok = false;
                    break;
                }
            }
            if ok {
                // The pairs are set column by column. A triangle x_a, x_b, x_c
                // (a < b < c) is checked when its last pair (b, c) is set,
                // as the case h = a, i = b, j = c above.
                s[i][j] = t;
                if go(st, p, pairs, idx + 1, s, n) {
                    return true;
                }
                s[i][j] = usize::MAX;
            }
        }
        false
    }
    go(st, p, &pairs, 0, &mut s, n)
}

fn main() {
    let args : Vec<String> = env::args().collect();
    let only = args.get(1).cloned();
    let mut unexpected = 0;
    for st in all_structures() {
        if let Some(o) = &only {
            if !st.name.contains(o.as_str()) {
                continue;
            }
        }
        let n = st.tnames.len();
        let mut ls = true;
        let mut nonprim_unrealised = 0;
        let mut witness = String::new();
        let mut profiles = 0;
        let mut realised = 0;
        for mask in 0u32..(1u32 << n) {
            let p : Vec<usize> = (0..n).filter(|&q| (mask >> q) & 1 == 1).collect();
            profiles += 1;
            let r = realisable(&st, &p);
            if r {
                realised += 1;
            }
            let o = orb(&st, &p);
            let cs = closed_sets(&st, &o);
            let prim = cs.len() <= 2;
            if only.is_some() && r {
                println!(
                    "  P = {:?}: Orb(P) = {:?}, closed sets {}",
                    p.iter().map(|&q| st.tnames[q].clone()).collect::<Vec<_>>(),
                    (0..n).filter(|&t| o[t]).map(|t| st.tnames[t].clone()).collect::<Vec<_>>(),
                    cs.len()
                );
            }
            if !prim {
                if r {
                    if ls {
                        let mid = cs.iter().find(|c| !c.is_empty() && c.len() < o.iter().filter(|&&b| b).count()).unwrap();
                        witness = format!(
                            "P = {:?}, Orb(P) = {:?}, closed {:?}, {} closed sets",
                            p.iter().map(|&q| st.tnames[q].clone()).collect::<Vec<_>>(),
                            (0..n).filter(|&t| o[t]).map(|t| st.tnames[t].clone()).collect::<Vec<_>>(),
                            mid.iter().map(|&t| st.tnames[t].clone()).collect::<Vec<_>>(),
                            cs.len()
                        );
                    }
                    ls = false;
                } else {
                    nonprim_unrealised += 1;
                }
            }
        }
        let got = if ls { "yes" } else { "no" };
        if got != st.expected {
            unexpected += 1;
        }
        println!(
            "{:<40} types {:>2}  profiles {:>5} (realisable {:>5})  least supports: {}  (expected {}; non-primitive unrealisable sets {})",
            st.name, n, profiles, realised, got, st.expected, nonprim_unrealised
        );
        if !ls {
            println!("    witness: {}", witness);
        }
    }
    println!("unexpected: {}", unexpected);
}
