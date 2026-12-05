//! Independent check of the structure claims of `proof/09-least-supports.md`
//! (referee report `proof/09-check-2.md`).
//!
//! The program does not use Theorem 2.12 of the report. It uses only
//! Lemma 2.6 (twin pairs = pairs with a twin type, under (H1)) and
//! Lemma 1.7 (3) (chains of twin pairs give primitivity), and the fact that
//! the ages are determined by triples.
//!
//! For a binary structure with irreflexive relations whose age is given by
//! the structures with at most three points, a type is the isomorphism type
//! of an ordered pair (u, v) of distinct points. For a set P of types (the
//! profile of a point y over a finite set X), the types of pairs of distinct
//! points of the orbit R of y under Aut(A/X) are the types t such that the
//! structure {u, v, x} with tau(u, v) = t, tau(u, x) = tau(v, x) = q is in
//! the age for every q in P (Step 1 of Theorem 2.12; this step only uses the
//! extension property). Call this set S(P). A *twin type* is a type t such
//! that the structure above is in the age for every type q.
//!
//! The program searches, for every set P of types and every t in S(P), a
//! finite structure on points w_0, ..., w_k with: all types in S(P); the
//! type of (w_(i-1), w_i) a twin type; the type of (w_0, w_k) equal to t; all
//! 3-point substructures in the age. Such a structure, together with X,
//! embeds into A over X with w_0, w_k sent to any two points u, v of R with
//! tau(u, v) = t (the age is determined by triples). So u and v are joined
//! by a chain of twin pairs over X, and Aut(A/X) is primitive on R by
//! Lemma 1.7 (3). The program prints the largest minimal chain length.
//!
//! The program also tests (H1): the orbit R is infinite if and only if S(P)
//! contains a type t such that three points u < v < w (in some enumeration)
//! with all three pairs of type t form a structure of the age (Ramsey's
//! theorem gives such points in an infinite R; conversely such a t gives
//! arbitrarily large finite subsets of R by the extension property). If this
//! holds for every set P, then A has no algebraicity.
//!
//! Usage: check09_chains [KMAX]   (default KMAX = 6)

use std::collections::BTreeSet;

/// A 3-point structure: rel[i][p][q] = R_i(p, q), for p != q in {0, 1, 2}.
type R3 = Vec<[[bool; 3]; 3]>;

struct Th {
    name : String,
    labels : Vec<String>,
    inv : Vec<usize>,
    /// ok[(a * n + b) * n + c]: tau(0, 1) = a, tau(0, 2) = b, tau(1, 2) = c
    /// gives a structure of the age.
    ok : Vec<bool>,
}

impl Th {
    fn n(&self) -> usize {
        self.labels.len()
    }
    fn tri(&self, a : usize, b : usize, c : usize) -> bool {
        let n = self.n();
        self.ok[(a * n + b) * n + c]
    }
}

/// Build a theory from k relations and an axiom checker on point sets.
fn from_axioms(name : &str, k : usize, names : &[&str], ax : &dyn Fn(&R3, &[usize]) -> bool) -> Th {
    // a pair type is a vector of 2k bits: (R_i(u, v), R_i(v, u)) for each i
    let put = |r : &mut R3, code : usize, p : usize, q : usize| {
        for i in 0..k {
            r[i][p][q] = code & (1 << (2 * i)) != 0;
            r[i][q][p] = code & (1 << (2 * i + 1)) != 0;
        }
    };
    let mut codes = Vec::new();
    for code in 0..(1usize << (2 * k)) {
        let mut r : R3 = vec![[[false; 3]; 3]; k];
        put(&mut r, code, 0, 1);
        if ax(&r, &[0, 1]) {
            codes.push(code);
        }
    }
    let n = codes.len();
    let rev = |code : usize| -> usize {
        let mut out = 0;
        for i in 0..k {
            if code & (1 << (2 * i)) != 0 {
                out |= 1 << (2 * i + 1);
            }
            if code & (1 << (2 * i + 1)) != 0 {
                out |= 1 << (2 * i);
            }
        }
        out
    };
    let inv = codes.iter().map(|&c| codes.iter().position(|&d| d == rev(c)).unwrap()).collect();
    let mut ok = vec![false; n * n * n];
    for a in 0..n {
        for b in 0..n {
            for c in 0..n {
                let mut r : R3 = vec![[[false; 3]; 3]; k];
                put(&mut r, codes[a], 0, 1);
                put(&mut r, codes[b], 0, 2);
                put(&mut r, codes[c], 1, 2);
                ok[(a * n + b) * n + c] = ax(&r, &[0, 1, 2]);
            }
        }
    }
    let labels = codes
        .iter()
        .map(|&c| {
            let mut s = String::new();
            for i in 0..k {
                let f = c & (1 << (2 * i)) != 0;
                let b = c & (1 << (2 * i + 1)) != 0;
                if f || b {
                    s.push_str(match (f, b) {
                        (true, true) => "=",
                        (true, false) => ">",
                        _ => "<",
                    });
                    s.push_str(names[i]);
                    s.push(' ');
                }
            }
            s.trim().to_string()
        })
        .collect();
    Th { name : name.to_string(), labels, inv, ok }
}

/// Coloured sets with a free linear order: a type is (colour, u < v).
fn coloured(name : &str, k : usize, allowed : &dyn Fn(usize, usize, usize) -> bool) -> Th {
    let mut labels = Vec::new();
    for c in 1..=k {
        labels.push(format!("{}u<v", c));
        labels.push(format!("{}v<u", c));
    }
    let n = 2 * k;
    let inv = (0..n).map(|t| if t % 2 == 0 { t + 1 } else { t - 1 }).collect();
    let mut ok = vec![false; n * n * n];
    for a in 0..n {
        for b in 0..n {
            for c in 0..n {
                // order: a says 0 < 1 iff even; b says 0 < 2 iff even; c says 1 < 2 iff even
                let l01 = a % 2 == 0;
                let l02 = b % 2 == 0;
                let l12 = c % 2 == 0;
                // a linear order on 3 points: no cycle 0 < 1 < 2 < 0 and no cycle 0 > 1 > 2 > 0
                let lin = !(l01 && l12 && !l02) && !(!l01 && !l12 && l02);
                ok[(a * n + b) * n + c] = lin && allowed(a / 2 + 1, b / 2 + 1, c / 2 + 1);
            }
        }
    }
    Th { name : name.to_string(), labels, inv, ok }
}

// ------------------------------------------------------------- the axioms

fn lin(r : &R3, i : usize, s : &[usize]) -> bool {
    for &p in s {
        for &q in s {
            if p != q && r[i][p][q] == r[i][q][p] {
                return false;
            }
        }
    }
    trans(r, i, s)
}
fn trans(r : &R3, i : usize, s : &[usize]) -> bool {
    for &p in s {
        for &q in s {
            for &w in s {
                if p != q && q != w && p != w && r[i][p][q] && r[i][q][w] && !r[i][p][w] {
                    return false;
                }
            }
        }
    }
    true
}
fn spo(r : &R3, i : usize, s : &[usize]) -> bool {
    for &p in s {
        for &q in s {
            if p != q && r[i][p][q] && r[i][q][p] {
                return false;
            }
        }
    }
    trans(r, i, s)
}
fn sym(r : &R3, i : usize, s : &[usize]) -> bool {
    s.iter().all(|&p| s.iter().all(|&q| p == q || r[i][p][q] == r[i][q][p]))
}
fn tour(r : &R3, i : usize, s : &[usize]) -> bool {
    s.iter().all(|&p| s.iter().all(|&q| p == q || r[i][p][q] != r[i][q][p]))
}
fn sub(r : &R3, i : usize, j : usize, s : &[usize]) -> bool {
    s.iter().all(|&p| s.iter().all(|&q| p == q || !r[i][p][q] || r[j][p][q]))
}
fn k3free(r : &R3, i : usize, s : &[usize]) -> bool {
    s.len() < 3 || !(r[i][0][1] && r[i][0][2] && r[i][1][2])
}
fn equiv(r : &R3, i : usize, s : &[usize]) -> bool {
    sym(r, i, s) && trans_sym(r, i, s)
}
fn trans_sym(r : &R3, i : usize, s : &[usize]) -> bool {
    for &p in s {
        for &q in s {
            for &w in s {
                if p != q && q != w && p != w && r[i][p][q] && r[i][q][w] && !r[i][p][w] {
                    return false;
                }
            }
        }
    }
    true
}
fn metric(a : usize, b : usize, c : usize) -> bool {
    a <= b + c && b <= a + c && c <= a + b
}

// ----------------------------------------------------------------- search

type Set = u64;

fn members(s : Set) -> Vec<usize> {
    (0..64).filter(|&i| s & (1u64 << i) != 0).collect()
}

/// Is there a chain w_0, ..., w_k as in the header with tau(w_0, w_k) = t?
/// tau[i][j] (i < j) are the chosen types.
fn chain(th : &Th, s : Set, twin : Set, t : usize, k : usize) -> bool {
    let mut tau = vec![vec![usize::MAX; k + 1]; k + 1];
    // fill point j = 1..=k; for point j, choose tau[i][j] for i = 0..j-1
    fn rec(th : &Th, s : Set, twin : Set, t : usize, k : usize, tau : &mut Vec<Vec<usize>>, j : usize, i : usize) -> bool {
        if j > k {
            return true;
        }
        if i == j {
            return rec(th, s, twin, t, k, tau, j + 1, 0);
        }
        let mut cand : Set = s;
        if i + 1 == j {
            cand &= twin;
        }
        if i == 0 && j == k {
            cand &= 1u64 << t;
        }
        for c in members(cand) {
            // triangles (i', i, j) with i' < i: tau(i', i), tau(i', j), tau(i, j)
            let mut good = true;
            for ip in 0..i {
                if !th.tri(tau[ip][i], tau[ip][j], c) {
                    good = false;
                    break;
                }
            }
            if !good {
                continue;
            }
            tau[i][j] = c;
            if rec(th, s, twin, t, k, tau, j, i + 1) {
                return true;
            }
        }
        tau[i][j] = usize::MAX;
        false
    }
    rec(th, s, twin, t, k, &mut tau, 1, 0)
}

struct Res {
    /// sets S(P) without a type t such that three points with all pairs of
    /// type t (in increasing order) form a structure of the age
    h1_bad : usize,
    family : usize,
    twins : Vec<usize>,
    max_len : Option<usize>,
    failure : Option<(Set, usize)>,
}

fn analyse(th : &Th, kmax : usize) -> Res {
    let n = th.n();
    assert!(n <= 64);
    let all : Set = if n == 64 { !0 } else { (1u64 << n) - 1 };
    // S({q}) for each type q
    let s1 : Vec<Set> = (0..n).map(|q| (0..n).filter(|&t| th.tri(t, q, q)).fold(0, |a, t| a | (1u64 << t))).collect();
    let twin = s1.iter().fold(all, |a, &b| a & b);
    // twin types are closed under inverses (Definition 2.5 is symmetric)
    assert!(members(twin).iter().all(|&t| twin & (1u64 << th.inv[t]) != 0));
    // all sets S(P): closure of {all} under intersection with the S({q})
    let mut fam : BTreeSet<Set> = BTreeSet::new();
    let mut todo = vec![all];
    fam.insert(all);
    while let Some(s) = todo.pop() {
        for q in 0..n {
            let s2 = s & s1[q];
            if fam.insert(s2) {
                todo.push(s2);
            }
        }
    }
    // (H1) test: the orbit is infinite iff S(P) has a type t with the
    // triangle (t, t, t) in the age (Ramsey's theorem; extension property)
    let h1_bad = fam.iter().filter(|&&s| !members(s).iter().any(|&t| th.tri(t, t, t))).count();
    let mut max_len = 0;
    for &s in &fam {
        for t in members(s) {
            let mut found = false;
            for k in 1..=kmax {
                if chain(th, s, twin, t, k) {
                    max_len = max_len.max(k);
                    found = true;
                    break;
                }
            }
            if !found {
                return Res { h1_bad, family : fam.len(), twins : members(twin), max_len : None, failure : Some((s, t)) };
            }
        }
    }
    Res { h1_bad, family : fam.len(), twins : members(twin), max_len : Some(max_len), failure : None }
}

fn report(th : &Th, kmax : usize) {
    let r = analyse(th, kmax);
    let lab = |v : &[usize]| v.iter().map(|&i| format!("[{}]", th.labels[i])).collect::<Vec<_>>().join(" ");
    match (r.max_len, r.failure) {
        (Some(m), _) => println!(
            "{:<26} types {:>2}  sets S(P) {:>2}  (H1)-test failures {}  twin types {}  chains: YES, max length {}",
            th.name,
            th.n(),
            r.family,
            r.h1_bad,
            lab(&r.twins),
            m
        ),
        (None, Some((s, t))) => println!(
            "{:<26} types {:>2}  sets S(P) {:>2}  (H1)-test failures {}  twin types {}  chains: NO chain of length <= {} for t = [{}] in S(P) = {}",
            th.name,
            th.n(),
            r.family,
            r.h1_bad,
            lab(&r.twins),
            kmax,
            th.labels[t],
            lab(&members(s))
        ),
        _ => unreachable!(),
    }
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let kmax : usize = args.get(1).map(|s| s.parse().unwrap()).unwrap_or(6);
    let mut v : Vec<Th> = Vec::new();
    v.push(from_axioms("ord", 1, &["<"], &|r, s| lin(r, 0, s)));
    v.push(from_axioms("permutation", 2, &["<", "<2"], &|r, s| lin(r, 0, s) && lin(r, 1, s)));
    v.push(from_axioms("ordered graph", 2, &["<", "E"], &|r, s| lin(r, 0, s) && sym(r, 1, s)));
    v.push(from_axioms("ordered K3-free graph", 2, &["<", "E"], &|r, s| {
        lin(r, 0, s) && sym(r, 1, s) && k3free(r, 1, s)
    }));
    v.push(from_axioms("ordered tournament", 2, &["<", "E"], &|r, s| lin(r, 0, s) && tour(r, 1, s)));
    v.push(from_axioms("poset + linear ext.", 2, &["<", "P"], &|r, s| {
        lin(r, 0, s) && spo(r, 1, s) && sub(r, 1, 0, s)
    }));
    v.push(from_axioms("PL", 3, &["<", "P", "L"], &|r, s| {
        lin(r, 0, s) && spo(r, 1, s) && sub(r, 1, 0, s) && lin(r, 2, s)
    }));
    v.push(from_axioms("PG", 3, &["<", "P", "E"], &|r, s| {
        lin(r, 0, s) && spo(r, 1, s) && sub(r, 1, 0, s) && sym(r, 2, s)
    }));
    v.push(from_axioms("2P", 4, &["<", "P1", "L", "P2"], &|r, s| {
        lin(r, 0, s) && spo(r, 1, s) && sub(r, 1, 0, s) && lin(r, 2, s) && spo(r, 3, s) && sub(r, 3, 2, s)
    }));
    v.push(from_axioms("GL", 3, &["<", "E", "L"], &|r, s| lin(r, 0, s) && sym(r, 1, s) && lin(r, 2, s)));
    v.push(from_axioms("L3", 3, &["<", "L", "M"], &|r, s| lin(r, 0, s) && lin(r, 1, s) && lin(r, 2, s)));
    v.push(from_axioms("PK", 3, &["<", "P", "E"], &|r, s| {
        lin(r, 0, s) && spo(r, 1, s) && sub(r, 1, 0, s) && sym(r, 2, s) && k3free(r, 2, s)
    }));
    v.push(coloured("U = M_4", 4, &|a, b, c| metric(a, b, c)));
    v.push(coloured("U_3 (no 111)", 4, &|a, b, c| metric(a, b, c) && !(a == 1 && b == 1 && c == 1)));
    v.push(coloured("M_3^c (no 233, 333)", 3, &|a, b, c| {
        let mut t = [a, b, c];
        t.sort();
        metric(a, b, c) && t != [2, 3, 3] && t != [3, 3, 3]
    }));
    for d in 1..=10 {
        v.push(coloured(&format!("M_{}", d), d, &|a, b, c| metric(a, b, c)));
    }
    // negative controls (no least supports up to length 1)
    v.push(from_axioms("(Q,E,<), E dense classes", 2, &["<", "E"], &|r, s| lin(r, 0, s) && equiv(r, 1, s)));
    v.push(from_axioms("convex equivalence", 2, &["<", "E"], &|r, s| {
        lin(r, 0, s) && equiv(r, 1, s) && {
            // p < q < w and E(p, w) imply E(p, q)
            let mut good = true;
            for &p in s {
                for &q in s {
                    for &w in s {
                        if p != q && q != w && p != w && r[0][p][q] && r[0][q][w] && r[1][p][w] && !r[1][p][q] {
                            good = false;
                        }
                    }
                }
            }
            good
        }
    }));
    // negative control for the (H1) test: the antipodal metric class
    // A^3_(1,2,8,7) of [ABH] (Table 1, "Antipodal"), with free orders; a point
    // at distance 3 from a point x is unique, so this structure has algebraicity
    v.push(coloured("antipodal A^3_(1,2,8,7)", 3, &|a, b, c| {
        let p = a + b + c;
        let m = a.min(b).min(c);
        metric(a, b, c) && if p % 2 == 1 { 2 < p && p < 4 + 2 * m && p < 7 } else { p < 8 }
    }));
    for th in &v {
        report(th, kmax);
    }
}
