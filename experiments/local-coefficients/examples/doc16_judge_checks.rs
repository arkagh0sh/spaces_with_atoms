//! Checks of the examples that the final edit of
//! `ramsey-least-supports.tex` adds (file `proof/16-document-judgement.md`):
//! eg:binary-relations, eg:projections, eg:cogs-graph, eg:character,
//! the last part of eg:support, and eg:orbit-count-graph.
//!
//! Standard library only. Run with
//! `cargo run --release --example doc16_judge_checks`
//! in the folder `experiments/local-coefficients`.

use std::collections::{BTreeMap, BTreeSet};

/// A vector of Lin_Z X: a finite map from tuples to integers, without zeros.
type V = BTreeMap<Vec<i64>, i64>;

fn vec_of(terms: &[(i64, &[i64])]) -> V {
    let mut v = V::new();
    for (c, t) in terms {
        add(&mut v, t.to_vec(), *c);
    }
    v
}

fn add(v: &mut V, t: Vec<i64>, c: i64) {
    let x = v.entry(t.clone()).or_insert(0);
    *x += c;
    if *x == 0 {
        v.remove(&t);
    }
}

/// The projection v_iota of defn:balanced: the positions of iota are 1-based.
fn proj(v: &V, iota: &[usize]) -> V {
    let mut w = V::new();
    for (t, c) in v {
        let s: Vec<i64> = iota.iter().map(|&i| t[i - 1]).collect();
        add(&mut w, s, *c);
    }
    w
}

fn apply(v: &V, f: &dyn Fn(i64) -> i64) -> V {
    let mut w = V::new();
    for (t, c) in v {
        add(&mut w, t.iter().map(|&x| f(x)).collect(), *c);
    }
    w
}

// ---------------------------------------------------------------- relations

type Rel = BTreeSet<(i64, i64)>;

fn rel(pairs: &[(i64, i64)]) -> Rel {
    pairs.iter().cloned().collect()
}
fn irreflexive(s: &[i64], e: &Rel) -> bool {
    s.iter().all(|&a| !e.contains(&(a, a)))
}
fn symmetric(e: &Rel) -> bool {
    e.iter().all(|&(a, b)| e.contains(&(b, a)))
}
fn adjacent(e: &Rel, a: i64, b: i64) -> bool {
    e.contains(&(a, b)) || e.contains(&(b, a))
}
fn is_graph(s: &[i64], e: &Rel) -> bool {
    irreflexive(s, e) && symmetric(e)
}
fn is_digraph(s: &[i64], e: &Rel) -> bool {
    irreflexive(s, e) && e.iter().all(|&(a, b)| !e.contains(&(b, a)))
}
fn total(s: &[i64], e: &Rel) -> bool {
    s.iter().all(|&a| s.iter().all(|&b| a == b || adjacent(e, a, b)))
}
fn is_tournament(s: &[i64], e: &Rel) -> bool {
    is_digraph(s, e) && total(s, e)
}
fn transitive(e: &Rel) -> bool {
    e.iter()
        .all(|&(a, b)| e.iter().all(|&(b2, c)| b != b2 || e.contains(&(a, c))))
}
fn is_partial_order(s: &[i64], e: &Rel) -> bool {
    irreflexive(s, e) && transitive(e)
}
fn is_linear_order(s: &[i64], e: &Rel) -> bool {
    is_partial_order(s, e) && total(s, e)
}

fn check_binary_relations() {
    let s = [1, 2, 3];
    let e1 = rel(&[(1, 2), (2, 1), (2, 3), (3, 2)]);
    let e2 = rel(&[(1, 2), (2, 3), (3, 1)]);
    let e3 = rel(&[(1, 2), (1, 3)]);
    let e4 = rel(&[(1, 2), (1, 3), (2, 3)]);
    assert!(is_graph(&s, &e1) && adjacent(&e1, 1, 2) && !adjacent(&e1, 1, 3));
    assert!(is_digraph(&s, &e2) && is_tournament(&s, &e2));
    assert!(!is_partial_order(&s, &e2));
    assert!(e2.contains(&(1, 2)) && e2.contains(&(2, 3)) && !e2.contains(&(1, 3)));
    assert!(is_partial_order(&s, &e3) && !is_linear_order(&s, &e3));
    assert!(!adjacent(&e3, 2, 3));
    assert!(is_linear_order(&s, &e4) && is_tournament(&s, &e4));
    println!("(1) eg:binary-relations: the four relations have the stated properties: ok");
}

// -------------------------------------------------------------- projections

fn check_projections() {
    let u = vec_of(&[(1, &[1, 2, 3]), (-1, &[1, 2, 4])]);
    // delta_1 in Inj(2, 3) is (2, 3); delta_1 in Inj(1, 2) is (2);
    // their composition maps 1 to 3.
    let iota = [2usize, 3];
    let iota1 = [2usize];
    let comp = [3usize];
    let u_iota = proj(&u, &iota);
    assert_eq!(u_iota, vec_of(&[(1, &[2, 3]), (-1, &[2, 4])]));
    assert_eq!(proj(&u_iota, &iota1), vec_of(&[(1, &[3]), (-1, &[4])]));
    assert_eq!(proj(&u, &comp), proj(&u_iota, &iota1));
    // part (2): the automorphism a -> a + 1
    let shift = |x: i64| x + 1;
    let pu = apply(&u, &shift);
    assert_eq!(pu, vec_of(&[(1, &[2, 3, 4]), (-1, &[2, 3, 5])]));
    assert_eq!(proj(&pu, &iota), apply(&u_iota, &shift));
    assert_eq!(proj(&pu, &iota), vec_of(&[(1, &[3, 4]), (-1, &[3, 5])]));
    // u is not balanced; u_{delta_3} = 0, where delta_3 = (1, 2)
    assert!(!u_iota.is_empty());
    assert!(proj(&u, &[1, 2]).is_empty());
    // part (3): the running vector v is balanced, and v_iota() = 0
    let v = vec_of(&[(1, &[1, 3]), (-1, &[1, 4]), (-1, &[2, 3]), (1, &[2, 4])]);
    assert!(proj(&v, &[1]).is_empty() && proj(&v, &[2]).is_empty());
    assert!(proj(&v, &[]).is_empty());
    println!("(2) eg:projections: parts (1), (2), (3): ok");
}

// ---------------------------------------------------------------- cogs-graph

/// An ordered graph on rational points coded by integers: the order is the
/// usual order, `adj` is the set of the adjacent pairs {x, y} with x < y.
#[derive(Clone)]
struct OG {
    pts: BTreeSet<i64>,
    adj: BTreeSet<(i64, i64)>,
}
impl OG {
    fn is_adj(&self, x: i64, y: i64) -> bool {
        x != y && self.adj.contains(&(x.min(y), x.max(y)))
    }
    fn set_adj(&mut self, x: i64, y: i64) {
        self.adj.insert((x.min(y), x.max(y)));
    }
    /// Is the map `f` on `dom` an isomorphism between induced substructures?
    fn partial_iso(&self, dom: &[i64], f: &dyn Fn(i64) -> i64) -> bool {
        for &x in dom {
            for &y in dom {
                if x == y {
                    continue;
                }
                if f(x) == f(y) {
                    return false;
                }
                if (x < y) != (f(x) < f(y)) {
                    return false;
                }
                if self.is_adj(x, y) != self.is_adj(f(x), f(y)) {
                    return false;
                }
            }
        }
        true
    }
}

fn check_cogs_graph() {
    // a_1 = 100, a_2 = 200; further points of D at the positions 50, 150, 250
    // (below a_1, between a_1 and a_2, above a_2). The new points are
    // b_1 = 101 and b_2 = 201: no element of D lies between a_1 and b_1,
    // and no element of D + b_1 lies between a_2 and b_2.
    let (a1, a2, b1, b2) = (100i64, 200i64, 101i64, 201i64);
    let extra_all = [50i64, 150, 250];
    let mut cases = 0usize;
    for mask in 0u32..8 {
        let extra: Vec<i64> =
            (0..3).filter(|i| mask >> i & 1 == 1).map(|i| extra_all[i]).collect();
        let mut d: Vec<i64> = vec![a1, a2];
        d.extend(extra.iter().cloned());
        d.sort();
        // all pairs of D other than {a1, a2}; the pair {a1, a2} is adjacent
        let mut pairs = vec![];
        for (i, &x) in d.iter().enumerate() {
            for &y in &d[i + 1..] {
                if (x, y) != (a1, a2) {
                    pairs.push((x, y));
                }
            }
        }
        for g in 0u64..(1u64 << pairs.len()) {
            let mut og = OG { pts: d.iter().cloned().collect(), adj: BTreeSet::new() };
            og.set_adj(a1, a2);
            for (i, &(x, y)) in pairs.iter().enumerate() {
                if g >> i & 1 == 1 {
                    og.set_adj(x, y);
                }
            }
            // b_1: adjacent to the same elements of D \ {a_1} as a_1, not to a_1
            og.pts.insert(b1);
            for &x in &d {
                if x != a1 && og.is_adj(a1, x) {
                    og.set_adj(b1, x);
                }
            }
            // b_2: adjacent to the same elements of (D + b_1) \ {a_2} as a_2
            let dplus: Vec<i64> = og.pts.iter().cloned().collect();
            og.pts.insert(b2);
            for &x in &dplus {
                if x != a2 && og.is_adj(a2, x) {
                    og.set_adj(b2, x);
                }
            }
            assert!(a1 < b1 && b1 < a2 && a2 < b2);
            // the adjacent pairs among the four points
            assert!(og.is_adj(b1, a2) && og.is_adj(b2, a1) && og.is_adj(b2, b1));
            assert!(!og.is_adj(a1, b1) && !og.is_adj(a2, b2));
            // the two maps of the example are isomorphisms
            let mut dom1: Vec<i64> = d.clone();
            dom1.push(b2);
            let f1 = |x: i64| if x == a1 { b1 } else { x };
            assert!(og.partial_iso(&dom1, &f1));
            let mut dom2: Vec<i64> = d.clone();
            dom2.push(b1);
            let f2 = |x: i64| if x == a2 { b2 } else { x };
            assert!(og.partial_iso(&dom2, &f2));
            // (sw1), (sw2), (sw3) for these two maps
            assert!(d.iter().all(|&c| c == a1 || f1(c) == c) && f1(a1) == b1 && f1(b2) == b2);
            assert!(d.iter().all(|&c| c == a2 || f2(c) == c) && f2(a2) == b2 && f2(b1) == b1);
            cases += 1;
        }
    }
    // the cog and the vector gamma(a1, a2, b1, b2) of eg:reducts
    let cog = vec_of(&[(1, &[a1, a2]), (-1, &[b1, a2]), (-1, &[a1, b2]), (1, &[b1, b2])]);
    let set = |x: i64, y: i64| vec![x.min(y), x.max(y)];
    let x = [a1, a2, b1, b2];
    let mut gamma = V::new();
    add(&mut gamma, set(x[0], x[1]), 1);
    add(&mut gamma, set(x[1], x[2]), -1);
    add(&mut gamma, set(x[2], x[3]), 1);
    add(&mut gamma, set(x[3], x[0]), -1);
    assert_eq!(cog, gamma);
    println!(
        "(3) eg:cogs-graph: {} ordered graphs D; the two maps are isomorphisms, the six \
         pairs among a1, b1, a2, b2 are as stated, and the cog is gamma(a1, a2, b1, b2): ok",
        cases
    );
}

// ----------------------------------------------------------------- character

fn check_character() {
    // F = F_2, Q = points. A vector is a finite set of points (its atoms).
    // chi(u) = (number of atoms mod 2) / 2 in R/Z; we store 2 * chi(u) mod 2.
    let chi2 = |u: &BTreeSet<i64>| (u.len() % 2) as i64;
    let v: BTreeSet<i64> = [1].into_iter().collect();
    assert_eq!(chi2(&v), 1); // chi(v) = 1/2
    let w: BTreeSet<i64> = [2, 3].into_iter().collect();
    assert_eq!(chi2(&w), 0);
    // additive: chi(u + u') = chi(u) + chi(u'), where + is the symmetric difference
    let sets: Vec<BTreeSet<i64>> = (0u32..32)
        .map(|m| (0..5).filter(|i| m >> i & 1 == 1).map(|i| i as i64).collect())
        .collect();
    for a in &sets {
        for b in &sets {
            let s: BTreeSet<i64> = a.symmetric_difference(b).cloned().collect();
            assert_eq!(chi2(&s), (chi2(a) + chi2(b)) % 2);
        }
        // chi is 0 on U: the vectors with an even number of atoms
        if a.len() % 2 == 0 {
            assert_eq!(chi2(a), 0);
        }
        // invariant under the automorphism x -> x + 1
        let sh: BTreeSet<i64> = a.iter().map(|x| x + 1).collect();
        assert_eq!(chi2(&sh), chi2(a));
    }
    // pi(v) - v lies in U for pi: x -> x + 1, and v is not in U
    let pv: BTreeSet<i64> = v.iter().map(|x| x + 1).collect();
    let diff: BTreeSet<i64> = pv.symmetric_difference(&v).cloned().collect();
    assert!(diff.len() % 2 == 0 && v.len() % 2 == 1);
    println!("(4) eg:character: chi is additive, 0 on U, invariant, chi(v) = 1/2: ok");
}

// ------------------------------------------------------------------- support

fn check_support() {
    // Points are doubled, so that 7/2 is the integer 7.
    let t: BTreeSet<i64> = [2, 4, 6, 8].into_iter().collect();
    let mut y = t.clone();
    for &z in &t {
        // h_z moves z to z + 1/2 and fixes the other points of T
        let hz: BTreeSet<i64> = t.iter().map(|&c| if c == z { c + 1 } else { c }).collect();
        if z == 6 {
            let expect: BTreeSet<i64> = [2, 4, 7, 8].into_iter().collect();
            assert_eq!(hz, expect);
            let inter: BTreeSet<i64> = t.intersection(&hz).cloned().collect();
            let e2: BTreeSet<i64> = [2, 4, 8].into_iter().collect();
            assert_eq!(inter, e2);
        }
        y = y.intersection(&hz).cloned().collect();
    }
    assert!(y.is_empty());
    println!("(5) eg:support, last part: the sets h_z(T) and T have an empty intersection: ok");
}

// --------------------------------------------------------------- orbit count

fn check_orbit_count_graph() {
    // S = {s}: the orbits on A \ S are the pairs (l, nu) with l in {0, 1}
    // and nu a subset of S (lem:orbit-count-graph, Steps 1 and 2).
    let n = 1u32;
    let types: Vec<(u32, u32)> =
        (0..=n).flat_map(|l| (0..(1u32 << n)).map(move |nu| (l, nu))).collect();
    assert_eq!(types.len(), 4);
    assert_eq!(n + (n + 1) * (1 << n), 5);
    assert_eq!(n as usize + types.len(), 5);
    println!("(6) eg:orbit-count-graph: N_1(S) = 5 for S with one element: ok");
}

fn main() {
    check_binary_relations();
    check_projections();
    check_cogs_graph();
    check_character();
    check_support();
    check_orbit_count_graph();
    println!("All checks of the judge passed.");
}
