//! No algebraicity for Cherlin's primitive metric classes (row 9 of the table
//! of `proof/09-least-supports.md`), checked by a finite test.
//!
//! Let K be the class A^delta_(K1,K2,C0,C1) of [ABH], Definition 1.6, with
//! admissible parameters (Cherlin's theorem, [ABH], Theorem 3.2), and let G
//! be its Fraisse limit (it exists by Cherlin's theorem). G is binary and
//! determined by triples (a metric space with distances 1..delta whose
//! triangles are allowed). For a finite set X and y outside X, let C be the
//! set of the distances d(y, x), x in X. The types of pairs of distinct points
//! of the orbit R of y under Aut(G/X) are the distances t with {t, c, c}
//! allowed for every c in C (Step 1 of Theorem 2.12 of the report; it uses
//! only the extension property). Call this set O(C).
//!
//! Claim: R is infinite if and only if O(C) contains a distance t such that
//! the triangle {t, t, t} is allowed. (If R is infinite, Ramsey's theorem
//! gives three points of R with one distance t. Conversely, if {t, t, t} is
//! allowed and t is in O(C), then for every m the structure on X and m new
//! points with the distances of y to X and the distance t between them has
//! all its triangles allowed, so it embeds into G over X.) So G has no
//! algebraicity if and only if this holds for every realisable set C.
//!
//! The program tests the condition for every set C of distances; if it fails
//! for a set C, it searches a metric configuration y, x_c (c in C) with
//! d(y, x_c) = c and all triangles allowed. A homogeneous structure has no
//! algebraicity if and only if its age has strong amalgamation (the note,
//! Theorem 1.28), and then the class of free orderings has strong
//! amalgamation too (Lemma 2.14 of the report).
//!
//! Usage: check09_cherlin_h1 DMAX [antipodal]
//! (with `antipodal`: the admissible antipodal classes, C1 = 2 delta + 1, as
//! negative controls; they have algebraicity)

fn metric(a : usize, b : usize, c : usize) -> bool {
    a <= b + c && b <= a + c && c <= a + b
}

/// [ABH], Definition 1.6.
fn allowed(k1 : usize, k2 : usize, c0 : usize, c1 : usize, a : usize, b : usize, c : usize) -> bool {
    if !metric(a, b, c) {
        return false;
    }
    let p = a + b + c;
    let m = a.min(b).min(c);
    if p % 2 == 1 {
        2 * k1 < p && p < 2 * k2 + 2 * m && p < c1
    } else {
        p < c0
    }
}

/// [ABH], Definition 3.1 (acceptable, finite delta, finite K1), Theorem 3.2
/// cases (II) and (III), and Definition 4.1 (primitive).
fn primitive_params(dmax : usize, antipodal : bool) -> Vec<[usize; 5]> {
    let mut v = Vec::new();
    for d in 3..=dmax {
        for k1 in 1..=2 * d {
            for k2 in k1..=2 * d {
                for c0 in (2 * d + 1)..=(3 * d + 2) {
                    for c1 in (2 * d + 1)..=(3 * d + 2) {
                        if c0 % 2 == 1 || c1 % 2 == 0 {
                            continue;
                        }
                        let (c, cp) = (c0.min(c1), c0.max(c1));
                        let case2 = c <= 2 * d + k1
                            && c == 2 * k1 + 2 * k2 + 1
                            && k1 + k2 >= d
                            && k1 + 2 * k2 <= 2 * d - 1
                            && (cp == c + 1 || (cp > c + 1 && k1 == k2 && 3 * k2 == 2 * d - 1));
                        let case3 = c > 2 * d + k1
                            && k1 + 2 * k2 >= 2 * d - 1
                            && 3 * k2 >= 2 * d
                            && (k1 + 2 * k2 != 2 * d - 1 || c >= 2 * d + k1 + 2)
                            && (cp <= c + 1 || c >= 2 * d + k2);
                        if !(case2 || case3) {
                            continue;
                        }
                        // primitive: C0, C1 >= 2 delta + 2 and some triangle (delta, delta, a), a >= 1, allowed
                        // (negative control: the antipodal classes, C1 = 2 delta + 1)
                        if antipodal {
                            if c1 != 2 * d + 1 {
                                continue;
                            }
                            v.push([d, k1, k2, c0, c1]);
                            continue;
                        }
                        if c0 < 2 * d + 2 || c1 < 2 * d + 2 {
                            continue;
                        }
                        if !(1..=d).any(|a| allowed(k1, k2, c0, c1, d, d, a)) {
                            continue;
                        }
                        v.push([d, k1, k2, c0, c1]);
                    }
                }
            }
        }
    }
    v
}

/// Search distances between points x_0, ..., x_(m-1) with d(y, x_i) = cs[i]
/// and all triangles allowed.
fn realisable(d : usize, ok : &dyn Fn(usize, usize, usize) -> bool, cs : &[usize]) -> bool {
    let m = cs.len();
    let mut e = vec![vec![0usize; m]; m];
    fn rec(d : usize, ok : &dyn Fn(usize, usize, usize) -> bool, cs : &[usize], e : &mut Vec<Vec<usize>>, i : usize, j : usize) -> bool {
        let m = cs.len();
        if j >= m {
            return true;
        }
        if i == j {
            return rec(d, ok, cs, e, 0, j + 1);
        }
        for t in 1..=d {
            if !ok(cs[i], cs[j], t) {
                continue;
            }
            if (0..i).any(|h| !ok(e[h][i], e[h][j], t)) {
                continue;
            }
            e[i][j] = t;
            if rec(d, ok, cs, e, i + 1, j) {
                return true;
            }
        }
        false
    }
    rec(d, ok, cs, &mut e, 0, 1)
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let dmax : usize = args.get(1).map(|s| s.parse().unwrap()).unwrap_or(14);
    let antipodal = args.get(2).map(|s| s == "antipodal").unwrap_or(false);
    let params = primitive_params(dmax, antipodal);
    // distinct classes = distinct sets of allowed triangles
    let mut seen = std::collections::BTreeSet::new();
    let mut classes = 0;
    let mut pass = 0;
    let mut searched = 0;
    for p in &params {
        let [d, k1, k2, c0, c1] = *p;
        let ok = |a : usize, b : usize, c : usize| allowed(k1, k2, c0, c1, a, b, c);
        let mut key = Vec::new();
        for a in 1..=d {
            for b in a..=d {
                for c in b..=d {
                    key.push(ok(a, b, c));
                }
            }
        }
        if !seen.insert((d, key)) {
            continue;
        }
        classes += 1;
        let mono : Vec<bool> = (0..=d).map(|t| t >= 1 && ok(t, t, t)).collect();
        let mut good = true;
        for cset in 0u32..(1u32 << d) {
            let cs : Vec<usize> = (1..=d).filter(|&c| cset & (1 << (c - 1)) != 0).collect();
            let has = (1..=d).any(|t| mono[t] && cs.iter().all(|&c| ok(t, c, c)));
            if has {
                continue;
            }
            searched += 1;
            if realisable(d, &ok, &cs) {
                println!("ALGEBRAICITY: params {:?}, realisable distance set {:?} has no t in O(C) with ttt allowed", p, cs);
                good = false;
                break;
            }
        }
        if good {
            pass += 1;
        }
    }
    println!(
        "parameter sets: {}  distinct classes: {}  no algebraicity: {}  (sets C that needed the realisability search: {})",
        params.len(),
        classes,
        pass,
        searched
    );
}
