//! Exact test of least supports for binary structures determined by triples
//! (`proof/09-least-supports.md`, Theorem 2.12 and Section 7).
//!
//! Setting. A is a homogeneous structure with binary relations only, all
//! irreflexive (so all points have one 1-type), whose age is determined by
//! the structures with at most three points, and which has no algebraicity.
//! A *type* is the isomorphism type of an ordered pair (u, v) of distinct
//! points. For a finite set X and a point y outside X, the *profile* of y
//! over X is the set P of the types of the pairs (y, x), x in X.
//!
//! Theorem 2.12 of the report: the orbit R of y under Aut(A/X) has, as types
//! of pairs of distinct points, the set Orb(P) of all types t such that the
//! structure on {u, v, x} with tau(u, v) = t and tau(u, x) = tau(v, x) = q
//! is in the age, for every q in P. The invariant equivalence relations on R
//! correspond to the subsets C of Orb(P) that are closed under inverses and
//! under "t1, t2 in C, t3 in Orb(P), (t1, t2, t3) a triangle of the age
//! => t3 in C". So Aut(A/X) is primitive on R if and only if, for every t in
//! Orb(P), the closure of {t, t^-1} in Orb(P) is Orb(P).
//!
//! The program computes, for each structure, the family of all sets Orb(P)
//! (P any set of types; Orb(P) is the intersection of the sets Orb({q})),
//! and tests primitivity for each of them. If every member passes, A has
//! least supports for every length (Lemma 1.3 of the report). If a member
//! fails, the program searches for a realisable profile P with this Orb(P).
//!
//! Usage:
//!   ls_binary list            the names of the built-in structures
//!   ls_binary all             test all built-in structures
//!   ls_binary NAME            test one structure, with details
//!   ls_binary cherlin DMAX    test Cherlin's primitive metric classes
//!                             A^delta_(K1,K2,C0,C1) (no Henson constraints)
//!                             with free orders, 3 <= delta <= DMAX
//!   ls_binary metric DMAX     test M_delta (all ordered metric spaces with
//!                             distances 1..delta) for delta <= DMAX
//!   ls_binary selftest        a synthetic table that fails at a non-empty
//!                             profile, and a comparison of the realisability
//!                             search with a brute-force search
//!   ls_binary aptest DMAX     compare the one-point amalgamation test with
//!                             Cherlin's admissibility theorem, delta <= DMAX
//!   ls_binary search3         all tables of allowed triangles on 3 colours
//!                             with one-point amalgamation: which have least
//!                             supports up to length 1 but not for all lengths
//!   ls_binary search4 N SEED  the same for N random tables on 4 colours

use std::collections::BTreeSet;

// ------------------------------------------------------------------ theories

/// A binary theory: the types of pairs, the inverse map and the allowed
/// 3-point structures.
struct Theory {
    name : String,
    types : Vec<String>,
    inv : Vec<usize>,
    /// ok3[(a * n + b) * n + c]: the structure on the points 0, 1, 2 with
    /// tau(0, 1) = a, tau(1, 2) = b and tau(0, 2) = c is in the age.
    ok3 : Vec<bool>,
}

impl Theory {
    fn n(&self) -> usize {
        self.types.len()
    }
    fn ok(&self, a : usize, b : usize, c : usize) -> bool {
        let n = self.n();
        self.ok3[(a * n + b) * n + c]
    }
}

/// Relations on at most three points 0, 1, 2: r[i][p][q] is R_i(p, q).
struct Rel {
    r : Vec<[[bool; 3]; 3]>,
}

impl Rel {
    fn get(&self, i : usize, p : usize, q : usize) -> bool {
        self.r[i][p][q]
    }
}

/// A theory with `nrel` irreflexive binary relations. `check` decides
/// whether the structure on the points `pts` (two or three of 0, 1, 2) is in
/// the age. A type is a bitmask: bit 2i is R_i(u, v), bit 2i+1 is R_i(v, u).
fn relational(name : &str, nrel : usize, rel_names : &[&str], check : impl Fn(&Rel, &[usize]) -> bool) -> Theory {
    let set_pair = |r : &mut Rel, m : usize, p : usize, q : usize| {
        for i in 0..nrel {
            r.r[i][p][q] = (m >> (2 * i)) & 1 == 1;
            r.r[i][q][p] = (m >> (2 * i + 1)) & 1 == 1;
        }
    };
    let mut masks = Vec::new();
    for m in 0..(1usize << (2 * nrel)) {
        let mut r = Rel { r : vec![[[false; 3]; 3]; nrel] };
        set_pair(&mut r, m, 0, 1);
        if check(&r, &[0, 1]) {
            masks.push(m);
        }
    }
    let n = masks.len();
    let swap = |m : usize| {
        let mut out = 0;
        for i in 0..nrel {
            if (m >> (2 * i)) & 1 == 1 {
                out |= 1 << (2 * i + 1);
            }
            if (m >> (2 * i + 1)) & 1 == 1 {
                out |= 1 << (2 * i);
            }
        }
        out
    };
    let inv : Vec<usize> = masks
        .iter()
        .map(|&m| masks.iter().position(|&m2| m2 == swap(m)).expect("types are closed under inverse"))
        .collect();
    let mut ok3 = vec![false; n * n * n];
    for a in 0..n {
        for b in 0..n {
            for c in 0..n {
                let mut r = Rel { r : vec![[[false; 3]; 3]; nrel] };
                set_pair(&mut r, masks[a], 0, 1);
                set_pair(&mut r, masks[b], 1, 2);
                set_pair(&mut r, masks[c], 0, 2);
                ok3[(a * n + b) * n + c] = check(&r, &[0, 1, 2]);
            }
        }
    }
    let types = masks
        .iter()
        .map(|&m| {
            let mut s = Vec::new();
            for i in 0..nrel {
                let f = (m >> (2 * i)) & 1 == 1;
                let b = (m >> (2 * i + 1)) & 1 == 1;
                // "+R": R(u, v) only; "-R": R(v, u) only; "=R": both
                match (f, b) {
                    (true, true) => s.push(format!("={}", rel_names[i])),
                    (true, false) => s.push(format!("+{}", rel_names[i])),
                    (false, true) => s.push(format!("-{}", rel_names[i])),
                    (false, false) => {}
                }
            }
            if s.is_empty() { "none".to_string() } else { s.join(",") }
        })
        .collect();
    Theory { name : name.to_string(), types, inv, ok3 }
}

/// A theory of coloured sets with a free linear order: colours 1..=k, and
/// the allowed triangles given by `tri` (a symmetric predicate on three
/// colours). A type is (colour, o), where o = 0 means u < v.
fn coloured(name : &str, k : usize, tri : impl Fn(usize, usize, usize) -> bool) -> Theory {
    let mut types = Vec::new();
    let mut cols = Vec::new();
    let mut ors = Vec::new();
    for c in 1..=k {
        for o in 0..2 {
            types.push(format!("{}{}", c, if o == 0 { "+" } else { "-" }));
            cols.push(c);
            ors.push(o);
        }
    }
    let n = types.len();
    let inv : Vec<usize> = (0..n).map(|t| t ^ 1).collect();
    let mut ok3 = vec![false; n * n * n];
    for a in 0..n {
        for b in 0..n {
            for c in 0..n {
                // orders: 0 < 1 iff ors[a] == 0; 1 < 2 iff ors[b] == 0; 0 < 2 iff ors[c] == 0
                let l01 = ors[a] == 0;
                let l12 = ors[b] == 0;
                let l02 = ors[c] == 0;
                // a cycle 0 < 1 < 2 < 0 or 0 > 1 > 2 > 0 is not a linear order
                let cyc = (l01 && l12 && !l02) || (!l01 && !l12 && l02);
                ok3[(a * n + b) * n + c] = !cyc && tri(cols[a], cols[b], cols[c]);
            }
        }
    }
    Theory { name : name.to_string(), types, inv, ok3 }
}

// ------------------------------------------------------------ the structures

/// Irreflexive and transitive on the points `pts`.
fn transitive(r : &Rel, i : usize, pts : &[usize]) -> bool {
    for &p in pts {
        for &q in pts {
            for &s in pts {
                if p != q && q != s && r.get(i, p, q) && r.get(i, q, s) && !(p != s && r.get(i, p, s)) {
                    return false;
                }
            }
        }
    }
    true
}

/// Total and antisymmetric on distinct points.
fn total(r : &Rel, i : usize, pts : &[usize]) -> bool {
    for &p in pts {
        for &q in pts {
            if p < q && (r.get(i, p, q) == r.get(i, q, p)) {
                return false;
            }
        }
    }
    true
}

fn antisymmetric(r : &Rel, i : usize, pts : &[usize]) -> bool {
    for &p in pts {
        for &q in pts {
            if p < q && r.get(i, p, q) && r.get(i, q, p) {
                return false;
            }
        }
    }
    true
}

fn symmetric(r : &Rel, i : usize, pts : &[usize]) -> bool {
    for &p in pts {
        for &q in pts {
            if p != q && r.get(i, p, q) != r.get(i, q, p) {
                return false;
            }
        }
    }
    true
}

fn linear(r : &Rel, i : usize, pts : &[usize]) -> bool {
    total(r, i, pts) && transitive(r, i, pts)
}

fn partial(r : &Rel, i : usize, pts : &[usize]) -> bool {
    antisymmetric(r, i, pts) && transitive(r, i, pts)
}

/// R_i is contained in R_j.
fn inside(r : &Rel, i : usize, j : usize, pts : &[usize]) -> bool {
    for &p in pts {
        for &q in pts {
            if p != q && r.get(i, p, q) && !r.get(j, p, q) {
                return false;
            }
        }
    }
    true
}

fn no_triangle(r : &Rel, i : usize, pts : &[usize]) -> bool {
    pts.len() < 3 || !(r.get(i, 0, 1) && r.get(i, 1, 2) && r.get(i, 0, 2))
}

/// Symmetric and transitive on distinct points ("same class" without the
/// diagonal).
fn equivalence(r : &Rel, i : usize, pts : &[usize]) -> bool {
    symmetric(r, i, pts) && {
        let mut ok = true;
        for &p in pts {
            for &q in pts {
                for &s in pts {
                    if p != q && q != s && p != s && r.get(i, p, q) && r.get(i, q, s) && !r.get(i, p, s) {
                        ok = false;
                    }
                }
            }
        }
        ok
    }
}

fn metric(a : usize, b : usize, c : usize) -> bool {
    a <= b + c && b <= a + c && c <= a + b
}

/// [ABH], Definition 1.6.
fn cherlin_allowed(k1 : usize, k2 : usize, c0 : usize, c1 : usize, a : usize, b : usize, c : usize) -> bool {
    if !metric(a, b, c) {
        return false;
    }
    let p = a + b + c;
    let m = a.min(b).min(c);
    if p % 2 == 1 { 2 * k1 < p && p < 2 * k2 + 2 * m && p < c1 } else { p < c0 }
}

fn builtin() -> Vec<(Theory, &'static str)> {
    let mut v : Vec<(Theory, &'static str)> = Vec::new();
    v.push((relational("ord", 1, &["<"], |r, p| linear(r, 0, p)), "pass"));
    v.push((relational("permutation", 2, &["<", "L"], |r, p| linear(r, 0, p) && linear(r, 1, p)), "pass"));
    v.push((
        relational("ordered-graph", 2, &["<", "E"], |r, p| linear(r, 0, p) && symmetric(r, 1, p)),
        "pass",
    ));
    v.push((
        relational("ordered-K3-free", 2, &["<", "E"], |r, p| {
            linear(r, 0, p) && symmetric(r, 1, p) && no_triangle(r, 1, p)
        }),
        "pass",
    ));
    v.push((
        relational("ordered-tournament", 2, &["<", "E"], |r, p| linear(r, 0, p) && total(r, 1, p)),
        "pass",
    ));
    v.push((
        relational("poset-extension", 2, &["<", "P"], |r, p| {
            linear(r, 0, p) && partial(r, 1, p) && inside(r, 1, 0, p)
        }),
        "pass",
    ));
    v.push((
        relational("PL", 3, &["<", "P", "L"], |r, p| {
            linear(r, 0, p) && partial(r, 1, p) && inside(r, 1, 0, p) && linear(r, 2, p)
        }),
        "pass",
    ));
    v.push((
        relational("PG", 3, &["<", "P", "E"], |r, p| {
            linear(r, 0, p) && partial(r, 1, p) && inside(r, 1, 0, p) && symmetric(r, 2, p)
        }),
        "pass",
    ));
    v.push((
        relational("2P", 4, &["<", "P1", "L", "P2"], |r, p| {
            linear(r, 0, p)
                && partial(r, 1, p)
                && inside(r, 1, 0, p)
                && linear(r, 2, p)
                && partial(r, 3, p)
                && inside(r, 3, 2, p)
        }),
        "pass",
    ));
    v.push((
        relational("GL", 3, &["<", "E", "L"], |r, p| linear(r, 0, p) && symmetric(r, 1, p) && linear(r, 2, p)),
        "pass",
    ));
    v.push((
        relational("L3", 3, &["<", "L2", "L3"], |r, p| linear(r, 0, p) && linear(r, 1, p) && linear(r, 2, p)),
        "pass",
    ));
    v.push((
        relational("PK", 3, &["<", "P", "E"], |r, p| {
            linear(r, 0, p)
                && partial(r, 1, p)
                && inside(r, 1, 0, p)
                && symmetric(r, 2, p)
                && no_triangle(r, 2, p)
        }),
        "pass",
    ));
    v.push((coloured("U=M_4", 4, |a, b, c| metric(a, b, c)), "pass"));
    v.push((
        coloured("U_3(note)", 4, |a, b, c| metric(a, b, c) && !(a == 1 && b == 1 && c == 1)),
        "pass",
    ));
    v.push((
        coloured("M_3^c", 3, |a, b, c| {
            let mut t = [a, b, c];
            t.sort();
            metric(a, b, c) && t != [2, 3, 3] && t != [3, 3, 3]
        }),
        "pass",
    ));
    v.push((coloured("M_5", 5, |a, b, c| metric(a, b, c)), "pass"));
    // Negative controls: structures with no algebraicity and without least
    // supports up to length 1.
    v.push((
        relational("ordered-equivalence(n=omega)", 2, &["<", "E"], |r, p| {
            linear(r, 0, p) && equivalence(r, 1, p)
        }),
        "fail",
    ));
    v.push((
        relational("convex-equivalence", 2, &["<", "E"], |r, p| {
            linear(r, 0, p) && equivalence(r, 1, p) && {
                // if a < b < c and a E c, then a E b
                let mut ok = true;
                for &a in p {
                    for &b in p {
                        for &c in p {
                            if a != b && b != c && a != c && r.get(0, a, b) && r.get(0, b, c) && r.get(1, a, c) && !r.get(1, a, b) {
                                ok = false;
                            }
                        }
                    }
                }
                ok
            }
        }),
        "fail",
    ));
    v.push((
        relational("blocks-of-reversed", 2, &["<", "L"], |r, p| {
            // "equal, or ordered differently by < and L" is an equivalence relation
            linear(r, 0, p) && linear(r, 1, p) && {
                let diff = |a : usize, b : usize| r.get(0, a, b) != r.get(1, a, b);
                let mut ok = true;
                for &a in p {
                    for &b in p {
                        for &c in p {
                            if a != b && b != c && a != c && diff(a, b) && diff(b, c) && !diff(a, c) {
                                ok = false;
                            }
                        }
                    }
                }
                ok
            }
        }),
        "fail",
    ));
    v
}

// ------------------------------------------------------------------- analysis

type Set = u64;

fn bits(s : Set) -> Vec<usize> {
    (0..64).filter(|&i| (s >> i) & 1 == 1).collect()
}

/// The closure of {t, t^-1} inside S.
fn closure(th : &Theory, s : Set, t : usize) -> Set {
    let mut c : Set = (1 << t) | (1 << th.inv[t]);
    loop {
        let mut add : Set = 0;
        for t1 in bits(c) {
            for t2 in bits(c) {
                for t3 in bits(s & !c) {
                    if th.ok(t1, t2, t3) {
                        add |= (1 << t3) | (1 << th.inv[t3]);
                    }
                }
            }
        }
        if add & !c == 0 {
            return c;
        }
        c |= add;
    }
}

/// None if Aut(A/X) is primitive on an orbit with Orb(P) = S; otherwise a
/// type t whose closure is a proper subset.
fn primitive(th : &Theory, s : Set) -> Option<(usize, Set)> {
    for t in bits(s) {
        let c = closure(th, s, t);
        if c != s {
            return Some((t, c));
        }
    }
    None
}

/// Search a structure on y = 0 and points x_1..x_k with tau(y, x_j) = q_j.
fn realisable(th : &Theory, q : &[usize]) -> Option<Vec<Vec<usize>>> {
    let k = q.len();
    let n = th.n();
    // s[i][j] for i < j: tau(x_i, x_j)
    let mut s = vec![vec![usize::MAX; k]; k];
    fn rec(th : &Theory, q : &[usize], s : &mut Vec<Vec<usize>>, i : usize, j : usize, n : usize) -> bool {
        let k = q.len();
        if i >= k {
            return true;
        }
        if j >= k {
            return rec(th, q, s, i + 1, i + 2, n);
        }
        for t in 0..n {
            // triangle (y, x_i, x_j): tau(0,1) = q_i, tau(1,2) = t, tau(0,2) = q_j
            if !th.ok(q[i], t, q[j]) {
                continue;
            }
            s[i][j] = t;
            // The pairs are assigned row by row, so (i, j) is the last pair of
            // the triangles (x_h, x_i, x_j) with h < i; check them now. The
            // triangles (x_i, x_h, x_j) with i < h < j are checked when the
            // pair (h, j) is assigned.
            let mut good = true;
            for h in 0..i {
                if !th.ok(s[h][i], t, s[h][j]) {
                    good = false;
                    break;
                }
            }
            if good && rec(th, q, s, i, j + 1, n) {
                return true;
            }
        }
        s[i][j] = usize::MAX;
        false
    }
    if rec(th, q, &mut s, 0, 1, n) { Some(s) } else { None }
}

/// The same as `realisable`, by brute force over all assignments (for tests).
fn realisable_brute(th : &Theory, q : &[usize]) -> bool {
    let k = q.len();
    let n = th.n();
    let pairs : Vec<(usize, usize)> = (0..k).flat_map(|i| ((i + 1)..k).map(move |j| (i, j))).collect();
    let m = pairs.len();
    let total = n.pow(m as u32);
    for code in 0..total {
        let mut s = vec![vec![0usize; k]; k];
        let mut c = code;
        for &(i, j) in &pairs {
            s[i][j] = c % n;
            c /= n;
        }
        let mut good = true;
        for &(i, j) in &pairs {
            if !th.ok(q[i], s[i][j], q[j]) {
                good = false;
            }
        }
        for a in 0..k {
            for b in (a + 1)..k {
                for c3 in (b + 1)..k {
                    if !th.ok(s[a][b], s[b][c3], s[a][c3]) {
                        good = false;
                    }
                }
            }
        }
        if good {
            return true;
        }
    }
    false
}

/// Compare `realisable` with `realisable_brute` on all sets of at most
/// `kmax` types; return the number of sets and of disagreements.
fn compare_realisable(th : &Theory, kmax : usize) -> (usize, usize, usize) {
    let n = th.n();
    let (mut sets, mut real, mut bad) = (0, 0, 0);
    for mask in 0u64..(1u64 << n) {
        let p : Vec<usize> = bits(mask);
        if p.len() > kmax {
            continue;
        }
        sets += 1;
        let a = realisable(th, &p).is_some();
        let b = realisable_brute(th, &p);
        if a {
            real += 1;
        }
        if a != b {
            bad += 1;
        }
    }
    (sets, real, bad)
}

#[derive(Clone)]
struct Outcome {
    pass : bool,
    family : usize,
    /// The number of members of the family that are not primitive
    /// (realisable or not). If it is 0, the answer does not depend on the
    /// realisability search.
    nonprim : usize,
    twins : Vec<usize>,
    witness : Option<(Vec<usize>, usize, Set, Set)>,
}

fn analyse(th : &Theory, verbose : bool) -> Outcome {
    let n = th.n();
    assert!(n <= 64);
    let all : Set = if n == 64 { !0 } else { (1u64 << n) - 1 };
    // Orb({q}) = { t : ok3(t, q, q) }
    let orb1 : Vec<Set> = (0..n)
        .map(|q| {
            let mut s = 0;
            for t in 0..n {
                if th.ok(t, q, q) {
                    s |= 1 << t;
                }
            }
            s
        })
        .collect();
    let twins = bits(orb1.iter().fold(all, |a, &b| a & b));
    // the family of all intersections
    let mut fam : BTreeSet<Set> = BTreeSet::new();
    fam.insert(all);
    let mut frontier = vec![all];
    while let Some(s) = frontier.pop() {
        for q in 0..n {
            let s2 = s & orb1[q];
            if fam.insert(s2) {
                frontier.push(s2);
            }
        }
    }
    let mut witness = None;
    let mut unrealised = 0usize;
    let mut nonprim = 0usize;
    for &s in fam.iter() {
        if s == 0 {
            continue;
        }
        if let Some((t, c)) = primitive(th, s) {
            nonprim += 1;
            // P_max = { q : s ⊆ Orb({q}) }; search a realisable P ⊆ P_max with Orb(P) = s
            let pmax : Vec<usize> = (0..n).filter(|&q| s & !orb1[q] == 0).collect();
            let mut found = None;
            // breadth-first by size, subsets of pmax (pmax is small in practice)
            assert!(pmax.len() <= 20, "P_max too large for the realisability search");
            if pmax.len() <= 20 {
                let m = pmax.len();
                let mut subsets : Vec<u32> = (0u32..(1u32 << m)).collect();
                subsets.sort_by_key(|x| x.count_ones());
                for sub in subsets {
                    let p : Vec<usize> = (0..m).filter(|&i| (sub >> i) & 1 == 1).map(|i| pmax[i]).collect();
                    let orb = p.iter().fold(all, |a, &q| a & orb1[q]);
                    if orb != s {
                        continue;
                    }
                    if realisable(th, &p).is_some() {
                        found = Some(p);
                        break;
                    }
                }
            }
            match found {
                Some(p) => {
                    witness = Some((p, t, c, s));
                    break;
                }
                None => {
                    unrealised += 1;
                    if verbose {
                        println!(
                            "  non-primitive set {:?} has no realisable profile (P_max = {:?})",
                            bits(s).iter().map(|&i| th.types[i].clone()).collect::<Vec<_>>(),
                            pmax.iter().map(|&i| th.types[i].clone()).collect::<Vec<_>>()
                        );
                    }
                }
            }
        }
    }
    if verbose && unrealised > 0 {
        println!("  {} non-primitive sets without a realisable profile", unrealised);
    }
    Outcome { pass : witness.is_none(), family : fam.len(), nonprim, twins, witness }
}

fn show(th : &Theory, verbose : bool) -> bool {
    let out = analyse(th, verbose);
    let names = |v : &[usize]| v.iter().map(|&i| th.types[i].clone()).collect::<Vec<_>>().join(" ");
    println!(
        "{:<30} types {:>2}  family {:>4}  non-primitive {:>2}  twin types [{}]  least supports: {}",
        th.name,
        th.n(),
        out.family,
        out.nonprim,
        names(&out.twins),
        if out.pass { "YES (all lengths)" } else { "NO" }
    );
    if let Some((p, t, c, s)) = &out.witness {
        println!(
            "    witness: profile P = [{}], Orb(P) = [{}], closure of {} = [{}]",
            names(p),
            names(&bits(*s)),
            th.types[*t],
            names(&bits(*c))
        );
    }
    if verbose {
        println!("  types: {}", th.types.join(" "));
        let n = th.n();
        for q in 0..n {
            let mut s = Vec::new();
            for t in 0..n {
                if th.ok(t, q, q) {
                    s.push(th.types[t].clone());
                }
            }
            println!("  Orb({{{}}}) = [{}]", th.types[q], s.join(" "));
        }
    }
    out.pass
}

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
                        if c <= 2 * delta + k1 && c == 2 * k1 + 2 * k2 + 1 && k1 + k2 >= delta && k1 + 2 * k2 <= 2 * delta - 1 {
                            if cp == c + 1 {
                                case = "IIA";
                            } else if cp > c + 1 && k1 == k2 && 3 * k2 == 2 * delta - 1 {
                                case = "IIB";
                            }
                        }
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
                        // primitive ([ABH], Definition 4.1): C0, C1 >= 2 delta + 2 and
                        // some triangle (delta, delta, a) with a >= 1 is permitted
                        if c0 < 2 * delta + 2 || c1 < 2 * delta + 2 {
                            continue;
                        }
                        if !(1..=delta).any(|a| cherlin_allowed(k1, k2, c0, c1, delta, delta, a)) {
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

/// Setting 2.9 with k colours and the allowed triangles `allowed` (indexed
/// by sorted triples of colours 1..=k): one-point amalgamation over every
/// base. The age is "all ordered coloured sets whose triangles are allowed".
/// One-point amalgamation of B_0 + x and B_0 + y needs a colour c for {x, y}
/// with every triangle {c, c(x, b), c(y, b)} allowed. A set S of pairs
/// (c(x, b), c(y, b)) is realisable if some base B_0 with one point for each
/// pair gives structures B_0 + x and B_0 + y of the age. It suffices to
/// test the inclusion-minimal sets S whose constraints have no common colour.
fn one_point_amalgamation(k : usize, tri : &dyn Fn(usize, usize, usize) -> bool) -> bool {
    let pairs : Vec<(usize, usize)> = (1..=k).flat_map(|a| (1..=k).map(move |b| (a, b))).collect();
    let np = pairs.len();
    let cols = |pr : (usize, usize)| -> u32 {
        let mut m = 0;
        for c in 1..=k {
            if tri(c, pr.0, pr.1) {
                m |= 1 << c;
            }
        }
        m
    };
    let cmask : Vec<u32> = pairs.iter().map(|&pr| cols(pr)).collect();
    let all : u32 = ((1u32 << (k + 1)) - 1) & !1;
    let mut failing_minimal : Vec<u32> = Vec::new();
    let mut sets : Vec<u32> = (0u32..(1u32 << np)).collect();
    sets.sort_by_key(|x| x.count_ones());
    for &set in &sets {
        let inter = (0..np).filter(|&i| (set >> i) & 1 == 1).fold(all, |a, i| a & cmask[i]);
        if inter != 0 {
            continue;
        }
        if failing_minimal.iter().any(|&m| m & set == m) {
            continue;
        }
        failing_minimal.push(set);
    }
    for set in failing_minimal {
        let pts : Vec<(usize, usize)> = (0..np).filter(|&i| (set >> i) & 1 == 1).map(|i| pairs[i]).collect();
        let n = pts.len();
        let mut sc = vec![vec![0usize; n]; n];
        fn rec(k : usize, tri : &dyn Fn(usize, usize, usize) -> bool, pts : &[(usize, usize)], sc : &mut Vec<Vec<usize>>, i : usize, j : usize) -> bool {
            let n = pts.len();
            if i >= n {
                return true;
            }
            if j >= n {
                return rec(k, tri, pts, sc, i + 1, i + 2);
            }
            for c in 1..=k {
                if !tri(c, pts[i].0, pts[j].0) || !tri(c, pts[i].1, pts[j].1) {
                    continue;
                }
                let mut good = true;
                for h in 0..i {
                    if !tri(sc[h][i], c, sc[h][j]) {
                        good = false;
                        break;
                    }
                }
                if !good {
                    continue;
                }
                sc[i][j] = c;
                if rec(k, tri, pts, sc, i, j + 1) {
                    return true;
                }
            }
            false
        }
        if rec(k, tri, &pts, &mut sc, 0, 1) {
            return false;
        }
    }
    true
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("all");
    match cmd {
        "list" => {
            for (th, exp) in builtin() {
                println!("{} (expected: {})", th.name, exp);
            }
        }
        "all" => {
            let mut bad = 0;
            for (th, exp) in builtin() {
                let pass = show(&th, false);
                if (exp == "pass") != pass {
                    bad += 1;
                    println!("    UNEXPECTED (expected {})", exp);
                }
            }
            println!("unexpected results: {}", bad);
        }
        "selftest" => {
            // A synthetic table of triangles (not claimed to be an amalgamation
            // class): colours 1, 2, 3, all triangles except {1,1,2} and {2,2,3}.
            // Orb({2}) = {1, 2} (both orientations), and {1} is closed in it,
            // since {1,1,2} is forbidden. So the test must fail with a profile
            // that contains a type of colour 2; the empty profile passes.
            let th = coloured("synthetic-112-223", 3, |a, b, c| {
                let mut t = [a, b, c];
                t.sort();
                t != [1, 1, 2] && t != [2, 2, 3]
            });
            let pass = show(&th, true);
            println!("selftest {}", if pass { "FAILED (expected NO)" } else { "passed" });
            // The realisability search against brute force.
            let mut tests = vec![th];
            // A table with profiles that are not realisable: only the
            // triangles {1,1,1} and {2,2,2} are allowed.
            tests.push(coloured("synthetic-111-222", 2, |a, b, c| a == b && b == c));
            for (t, _) in builtin() {
                if ["M_3^c", "PK", "ordered-K3-free", "U_3(note)", "PL"].contains(&t.name.as_str()) {
                    tests.push(t);
                }
            }
            for t in &tests {
                let (sets, real, bad) = compare_realisable(t, 4);
                println!("realisable vs brute force, {}: {} sets of at most 4 types, {} realisable, {} disagreements", t.name, sets, real, bad);
            }
        }
        "search3" => {
            // All tables of allowed triangles on the colours 1, 2, 3 with
            // one-point amalgamation and some monochromatic triangle; report
            // the classes with least supports up to length 1 (the empty
            // profile passes) but without least supports.
            let triples : Vec<[usize; 3]> = {
                let mut v = Vec::new();
                for a in 1..=3 {
                    for b in a..=3 {
                        for c in b..=3 {
                            v.push([a, b, c]);
                        }
                    }
                }
                v
            };
            let (mut nap, mut npass, mut nfail0, mut nfail1, mut npass_unreal) = (0, 0, 0, 0, 0);
            for mask in 0u32..(1u32 << triples.len()) {
                let tri = |a : usize, b : usize, c : usize| {
                    let mut t = [a, b, c];
                    t.sort();
                    let i = triples.iter().position(|x| *x == t).unwrap();
                    (mask >> i) & 1 == 1
                };
                if !(1..=3).any(|c| tri(c, c, c)) {
                    continue;
                }
                if !one_point_amalgamation(3, &tri) {
                    continue;
                }
                nap += 1;
                let th = coloured(&format!("table {:010b}", mask), 3, tri);
                let out = analyse(&th, false);
                if out.pass {
                    npass += 1;
                    if out.nonprim > 0 {
                        npass_unreal += 1;
                    }
                    continue;
                }
                let all : Set = (1u64 << th.n()) - 1;
                if primitive(&th, all).is_some() {
                    // not primitive on the points: no least supports up to length 1
                    nfail0 += 1;
                } else {
                    nfail1 += 1;
                    let allowed : Vec<String> = triples.iter().enumerate().filter(|(i, _)| (mask >> i) & 1 == 1).map(|(_, t)| format!("{}{}{}", t[0], t[1], t[2])).collect();
                    println!("allowed {:?}", allowed);
                    show(&th, false);
                }
            }
            println!("tables with amalgamation: {}  least supports: {} (of which {} have a non-primitive set Orb(P) for a set P that is not realisable)  fail at the empty profile: {}  fail only at a larger profile: {}", nap, npass, npass_unreal, nfail0, nfail1);
        }
        "aptest" => {
            // Compare the one-point amalgamation test with Cherlin's
            // admissibility theorem ([ABH], Theorem 3.2) for all acceptable
            // parameters with K1 finite and 3 <= delta <= DMAX: an admissible
            // primitive class must pass (strong amalgamation, by [ABH], text
            // before Definition 4.1); a class that is not admissible must
            // fail (no amalgamation). Admissible classes that are not
            // primitive are counted separately.
            let dmax : usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(4);
            let prim : BTreeSet<(usize, usize, usize, usize, usize)> =
                cherlin_primitive(dmax).into_iter().map(|(d, a, b, c, e, _)| (d, a, b, c, e)).collect();
            let (mut agree, mut disagree, mut other_pass, mut other_fail, mut skipped) = (0, 0, 0, 0, 0);
            for delta in 3..=dmax {
                for k1 in 1..=2 * delta {
                    for k2 in k1..=2 * delta {
                        for c0 in ((2 * delta + 1)..=(3 * delta + 2)).filter(|c| c % 2 == 0) {
                            for c1 in ((2 * delta + 1)..=(3 * delta + 2)).filter(|c| c % 2 == 1) {
                                let tri = |a : usize, b : usize, c : usize| cherlin_allowed(k1, k2, c0, c1, a, b, c);
                                if !(1..=delta).any(|c| tri(c, c, c)) {
                                    continue;
                                }
                                // Skip the parameters that allow no triangle with odd
                                // perimeter: their class is a bipartite class of case (I),
                                // with other parameters (K1 infinite).
                                let mut odd = false;
                                for a in 1..=delta {
                                    for b in a..=delta {
                                        for c in b..=delta {
                                            if (a + b + c) % 2 == 1 && tri(a, b, c) {
                                                odd = true;
                                            }
                                        }
                                    }
                                }
                                if !odd {
                                    skipped += 1;
                                    continue;
                                }
                                let ap = one_point_amalgamation(delta, &tri);
                                let c = c0.min(c1);
                                let cp = c0.max(c1);
                                let adm2 = c <= 2 * delta + k1 && c == 2 * k1 + 2 * k2 + 1 && k1 + k2 >= delta && k1 + 2 * k2 <= 2 * delta - 1
                                    && (cp == c + 1 || (cp > c + 1 && k1 == k2 && 3 * k2 == 2 * delta - 1));
                                let adm3 = c > 2 * delta + k1 && k1 + 2 * k2 >= 2 * delta - 1 && 3 * k2 >= 2 * delta
                                    && (k1 + 2 * k2 != 2 * delta - 1 || c >= 2 * delta + k1 + 2) && (cp <= c + 1 || c >= 2 * delta + k2);
                                let admissible = adm2 || adm3;
                                let primitive = prim.contains(&(delta, k1, k2, c0, c1));
                                if primitive {
                                    if ap { agree += 1 } else { disagree += 1; println!("primitive but fails: {:?}", (delta, k1, k2, c0, c1)); }
                                } else if !admissible {
                                    if !ap { agree += 1 } else { disagree += 1; println!("not admissible but passes: {:?}", (delta, k1, k2, c0, c1)); }
                                } else if ap {
                                    other_pass += 1;
                                } else {
                                    other_fail += 1;
                                }
                            }
                        }
                    }
                }
            }
            println!("agree: {}  disagree: {}  admissible, not primitive: {} pass, {} fail  (skipped, no odd triangle: {})", agree, disagree, other_pass, other_fail, skipped);
        }
        "search4" => {
            // Random tables of allowed triangles on four colours (each of the
            // 20 triangles allowed with probability 1/2 or 3/4); the same
            // classification as `search3`.
            let count : usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2000);
            let mut seed : u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
            let mut next = || {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                seed
            };
            let triples : Vec<[usize; 3]> = {
                let mut v = Vec::new();
                for a in 1..=4 {
                    for b in a..=4 {
                        for c in b..=4 {
                            v.push([a, b, c]);
                        }
                    }
                }
                v
            };
            let (mut nap, mut npass, mut nfail0, mut nfail1) = (0, 0, 0, 0);
            for i in 0..count {
                let dense = i % 2 == 1;
                let mut mask : u32 = 0;
                for j in 0..triples.len() {
                    let r = next() % 4;
                    if r < if dense { 3 } else { 2 } {
                        mask |= 1 << j;
                    }
                }
                let tri = |a : usize, b : usize, c : usize| {
                    let mut t = [a, b, c];
                    t.sort();
                    let i = triples.iter().position(|x| *x == t).unwrap();
                    (mask >> i) & 1 == 1
                };
                if !(1..=4).any(|c| tri(c, c, c)) {
                    continue;
                }
                if !one_point_amalgamation(4, &tri) {
                    continue;
                }
                nap += 1;
                let th = coloured(&format!("table {:020b}", mask), 4, tri);
                let out = analyse(&th, false);
                if out.pass {
                    npass += 1;
                    continue;
                }
                let all : Set = (1u64 << th.n()) - 1;
                if primitive(&th, all).is_some() {
                    nfail0 += 1;
                } else {
                    nfail1 += 1;
                    let allowed : Vec<String> = triples.iter().enumerate().filter(|(i, _)| (mask >> i) & 1 == 1).map(|(_, t)| format!("{}{}{}", t[0], t[1], t[2])).collect();
                    println!("allowed {:?}", allowed);
                    show(&th, false);
                }
            }
            println!("sampled: {}  with amalgamation: {}  least supports: {}  fail at the empty profile: {}  fail only at a larger profile: {}", count, nap, npass, nfail0, nfail1);
        }
        "search4c" => {
            // Random tables on the colours a = 1, e = 2, p = 3, f = 4 with the
            // constraints of a possible failure at the profile {p} with the
            // closed set {a} in Orb({p}) = {a, e}: {a,p,p}, {e,p,p} allowed;
            // {p,p,p}, {f,p,p}, {a,a,e} forbidden; no colour c with {c,a,a}
            // and {c,a,e} both allowed. The other triangles are random.
            let count : usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(2000);
            let mut seed : u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
            // RESTRICT=0 drops the condition on the colours c with {c,a,a} and
            // {c,a,e} (it is not needed for the closed set {a}).
            let restrict = std::env::var("RESTRICT").map(|v| v != "0").unwrap_or(true);
            let mut next = || {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                seed
            };
            let triples : Vec<[usize; 3]> = {
                let mut v = Vec::new();
                for a in 1..=4 {
                    for b in a..=4 {
                        for c in b..=4 {
                            v.push([a, b, c]);
                        }
                    }
                }
                v
            };
            let idx = |t : [usize; 3]| triples.iter().position(|x| *x == t).unwrap();
            let (mut ntried, mut nap, mut npass, mut nfail0, mut nfail1) = (0, 0, 0, 0, 0);
            for _ in 0..count {
                let mut mask : u32 = 0;
                for j in 0..triples.len() {
                    if next() % 2 == 0 {
                        mask |= 1 << j;
                    }
                }
                mask |= 1 << idx([1, 3, 3]);
                mask |= 1 << idx([2, 3, 3]);
                mask &= !(1 << idx([3, 3, 3]));
                mask &= !(1 << idx([3, 3, 4]));
                mask &= !(1 << idx([1, 1, 2]));
                let tri = |a : usize, b : usize, c : usize| {
                    let mut t = [a, b, c];
                    t.sort();
                    (mask >> idx(t)) & 1 == 1
                };
                if restrict && (1..=4).any(|c| tri(c, 1, 1) && tri(c, 1, 2)) {
                    continue;
                }
                if !(1..=4).any(|c| tri(c, c, c)) {
                    continue;
                }
                ntried += 1;
                if !one_point_amalgamation(4, &tri) {
                    continue;
                }
                nap += 1;
                let th = coloured(&format!("table {:020b}", mask), 4, tri);
                let out = analyse(&th, false);
                if out.pass {
                    npass += 1;
                    continue;
                }
                let all : Set = (1u64 << th.n()) - 1;
                if let Some((t, c)) = primitive(&th, all) {
                    nfail0 += 1;
                    if nfail0 <= 12 {
                        let allowed : Vec<String> = triples.iter().enumerate().filter(|(i, _)| (mask >> i) & 1 == 1).map(|(_, t)| format!("{}{}{}", t[0], t[1], t[2])).collect();
                        let cl : Vec<String> = bits(c).iter().map(|&i| th.types[i].clone()).collect();
                        println!("allowed {:?}: closure of {} at the empty profile = {:?}", allowed, th.types[t], cl);
                    }
                } else {
                    nfail1 += 1;
                    let allowed : Vec<String> = triples.iter().enumerate().filter(|(i, _)| (mask >> i) & 1 == 1).map(|(_, t)| format!("{}{}{}", t[0], t[1], t[2])).collect();
                    println!("allowed {:?}", allowed);
                    show(&th, false);
                }
            }
            println!("tables meeting the constraints: {}  with amalgamation: {}  least supports: {}  fail at the empty profile: {}  fail only at a larger profile: {}", ntried, nap, npass, nfail0, nfail1);
        }
        "metric" => {
            let dmax : usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(12);
            for delta in 1..=dmax {
                let th = coloured(&format!("M_{}", delta), delta, |a, b, c| metric(a, b, c));
                show(&th, false);
            }
        }
        "cherlin" => {
            let dmax : usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(8);
            let params = cherlin_primitive(dmax);
            let mut seen : BTreeSet<(usize, Vec<bool>)> = BTreeSet::new();
            let (mut npass, mut nfail, mut ndup, mut nnonprim) = (0, 0, 0, 0);
            for (delta, k1, k2, c0, c1, case) in params {
                let mut key = Vec::new();
                for a in 1..=delta {
                    for b in 1..=delta {
                        for c in 1..=delta {
                            key.push(cherlin_allowed(k1, k2, c0, c1, a, b, c));
                        }
                    }
                }
                if !seen.insert((delta, key)) {
                    ndup += 1;
                    continue;
                }
                let name = format!("A^{}_({},{},{},{}) {}", delta, k1, k2, c0, c1, case);
                let th = coloured(&name, delta, |a, b, c| cherlin_allowed(k1, k2, c0, c1, a, b, c));
                let out = analyse(&th, false);
                if out.nonprim > 0 {
                    nnonprim += 1;
                }
                if out.pass {
                    npass += 1;
                } else {
                    nfail += 1;
                    show(&th, false);
                }
            }
            println!("distinct classes: {}  pass: {}  fail: {}  classes with a non-primitive member of the family: {}  (duplicate parameter sets: {})", npass + nfail, npass, nfail, nnonprim, ndup);
        }
        name => {
            let mut found = false;
            for (th, _) in builtin() {
                if th.name == name {
                    show(&th, true);
                    found = true;
                }
            }
            if !found {
                println!("unknown structure {}", name);
            }
        }
    }
}
