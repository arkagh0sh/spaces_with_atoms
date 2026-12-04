//! Referee check of `proof/11a-imaginaries-d1.md`, Theorem 3.3, on a new
//! structure: the convexly ordered equivalence relation with every point
//! doubled, A = Q x Q x {0, 1} with the lexicographic order, the relation
//! "lower" (third coordinate 0), the relation "paired" (same first two
//! coordinates) and the relation E (same first coordinate).
//!
//! The automorphism group is the group of (Q^2, E, <_lex), acting on both
//! points of each pair, so it is extremely amenable (Kechris, Pestov and
//! Todorcevic, Theorem 6.6), and the criterion of Evans decides membership
//! exactly. The structure has algebraicity (a point defines its partner) and
//! no least supports up to length 1 (the classes of E). By the check, it
//! satisfies (D1) and (D2) of the report, so Theorem 3.3 predicts W = W^eq for
//! every equivariant W and d = 1.
//!
//! The imaginary local coefficients for d = 1 (derived by hand in the check):
//! up to isomorphism the sorts with J_1 non-empty are the lower points L (the
//! upper points are isomorphic to L by the partner map), the set X of the
//! classes (L/E and U/E are both isomorphic to X), and a sort with one
//! element. J_1(L) = {(L, id), (U, partner)}, J_1(X) = {(L, class), (U, class)},
//! J_1(point) = {(L, const), (U, const)}. So the coefficients of v are
//!
//! ```text
//! at a unit (r, s):  (v(r, s, 0), v(r, s, 1))                 in F^2,
//! at a class r:      (sum of v over the lower points of the class,
//!                     sum of v over the upper points of the class) in F^2,
//! at the point:      (sum of v over L, sum of v over U)        in F^2.
//! ```
//!
//! Controls (environment variable CONTROL): "decouple-units" and
//! "decouple-classes" replace the space E at the units or at the classes by
//! the product of its two projections; "no-classes" drops the conditions at
//! the classes. Each control gives a larger closure, so it can only report
//! more instances with W ≠ closure.
//!
//! Usage: cargo run --release --example check11a_paired_convex_d1 [MAX_GENERATOR_POINTS] [MAX_TEST_POINTS]

use local_coefficients::evans::OmegaSpan;
use local_coefficients::field::{Field, F2, F3};
use local_coefficients::instance::all_generators;
use local_coefficients::linalg::{nullspace, span};
use local_coefficients::local::{local_data, local_side, Generator};
use local_coefficients::structure::{points_of, Structure};
use local_coefficients::theory::{check_hereditary, check_one_point_amalgamation, types, Slot, Theory};

const LOWER : usize = 0;
const PAIRED : usize = 1;
const CLASS : usize = 2;

fn symmetric_slot(r : usize, p : usize, q : usize) -> Slot {
    vec![vec![], vec![(r, vec![p, q]), (r, vec![q, p])]]
}

/// The age of Q x Q x {0, 1}: "paired" is symmetric and irreflexive, a pair
/// x < y is adjacent with x lower and y upper, and paired points are in one
/// class; E is an equivalence relation on distinct points with convex
/// classes.
struct PairedConvex;

impl Theory for PairedConvex {
    fn name(&self) -> &'static str {
        "Q x Q x {0, 1} (doubled convex classes)"
    }

    fn arities(&self) -> Vec<usize> {
        vec![1, 2, 2]
    }

    fn admits(&self, s : &Structure) -> bool {
        let n = s.size();
        for a in 0..n {
            if s.holds(PAIRED, &[a, a]) || s.holds(CLASS, &[a, a]) {
                return false;
            }
            for b in 0..n {
                if s.holds(PAIRED, &[a, b]) != s.holds(PAIRED, &[b, a]) || s.holds(CLASS, &[a, b]) != s.holds(CLASS, &[b, a]) {
                    return false;
                }
            }
        }
        for x in 0..n {
            for y in x + 1..n {
                if s.holds(PAIRED, &[x, y]) && (y != x + 1 || !s.holds(LOWER, &[x]) || s.holds(LOWER, &[y]) || !s.holds(CLASS, &[x, y])) {
                    return false;
                }
            }
        }
        for a in 0..n {
            for b in 0..n {
                if a == b || !s.holds(CLASS, &[a, b]) {
                    continue;
                }
                for c in 0..n {
                    if c != a && c != b && s.holds(CLASS, &[b, c]) && !s.holds(CLASS, &[a, c]) {
                        return false;
                    }
                }
            }
        }
        for a in 0..n {
            for c in a + 2..n {
                if s.holds(CLASS, &[a, c]) && (a + 1..c).any(|b| !s.holds(CLASS, &[a, b])) {
                    return false;
                }
            }
        }
        true
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let mut slots = vec![vec![vec![], vec![(LOWER, vec![p])]]];
        for q in (0..s.size()).filter(|&q| q != p) {
            slots.push(symmetric_slot(PAIRED, p, q));
            slots.push(symmetric_slot(CLASS, p, q));
        }
        slots
    }

    /// The automorphism group is that of (Q^2, E, <_lex), which is extremely
    /// amenable.
    fn is_ramsey(&self) -> bool {
        true
    }
}

/// For every point: its unit (the smaller point of its pair, or itself) and
/// whether it is lower.
fn units(x : &Structure) -> Vec<(usize, bool)> {
    let n = x.size();
    (0..n)
        .map(|p| {
            let partner = (0..n).find(|&q| q != p && x.holds(PAIRED, &[p, q]));
            (partner.map_or(p, |q| p.min(q)), x.holds(LOWER, &[p]))
        })
        .collect()
}

/// For every point: its class, as the smallest point of the class.
fn classes(x : &Structure) -> Vec<usize> {
    let n = x.size();
    (0..n).map(|p| (0..n).find(|&q| q == p || x.holds(CLASS, &[p, q])).unwrap()).collect()
}

fn coefficient<F : Field>(g : &Generator<F>, p : usize) -> F {
    g.coefficients.iter().find(|(set, _)| points_of(*set) == vec![p]).map_or(F::zero(), |(_, x)| x.clone())
}

/// The pairs (sum over the lower points, sum over the upper points) of the
/// coefficients `c` over the groups given by `group`.
fn group_pairs<F : Field>(x : &Structure, c : &dyn Fn(usize) -> F, group : &[usize]) -> Vec<Vec<F>> {
    let lower = units(x);
    let mut ids : Vec<usize> = group.to_vec();
    ids.sort();
    ids.dedup();
    ids.iter()
        .map(|&id| {
            let mut pair = vec![F::zero(), F::zero()];
            for p in 0..x.size() {
                if group[p] == id {
                    let slot = if lower[p].1 { 0 } else { 1 };
                    pair[slot] = pair[slot].add(&c(p));
                }
            }
            pair
        })
        .collect()
}

/// Replaces a spanning set of a subspace of F^2 by a spanning set of the
/// product of its two projections.
fn decouple<F : Field>(rows : Vec<Vec<F>>) -> Vec<Vec<F>> {
    rows.iter().flat_map(|r| vec![vec![r[0].clone(), F::zero()], vec![F::zero(), r[1].clone()]]).collect()
}

/// The rows of the conditions of W^eq ∩ V_S on the points of `s`.
fn eq_conditions<F : Field>(g : &Generator<F>, s : &Structure) -> Vec<Vec<F>> {
    let control = std::env::var("CONTROL").unwrap_or_default();
    let gc = |p : usize| coefficient(g, p);
    let g_units : Vec<usize> = units(&g.support).iter().map(|u| u.0).collect();
    let g_classes = classes(&g.support);
    let g_all = vec![0usize; g.support.size()];
    let mut e_unit = group_pairs(&g.support, &gc, &g_units);
    let mut e_class = group_pairs(&g.support, &gc, &g_classes);
    let e_star = group_pairs(&g.support, &gc, &g_all);
    if control == "decouple-units" {
        e_unit = decouple(e_unit);
    }
    if control == "decouple-classes" {
        e_class = decouple(e_class);
    }
    let n = s.size();
    let s_lower = units(s);
    let s_units : Vec<usize> = s_lower.iter().map(|u| u.0).collect();
    let s_classes = classes(s);
    let s_all = vec![0usize; n];
    let mut rows = Vec::new();
    let mut add = |space : &[Vec<F>], group : &[usize]| {
        let mut ids : Vec<usize> = group.to_vec();
        ids.sort();
        ids.dedup();
        for lambda in nullspace(space, 2) {
            for &id in &ids {
                let row : Vec<F> = (0..n).map(|p| if group[p] == id { lambda[if s_lower[p].1 { 0 } else { 1 }].clone() } else { F::zero() }).collect();
                rows.push(row);
            }
        }
    };
    add(&e_unit, &s_units);
    if control != "no-classes" {
        add(&e_class, &s_classes);
    }
    add(&e_star, &s_all);
    rows
}

fn kernel<F : Field>(rows : &[Vec<F>], width : usize) -> Vec<Vec<F>> {
    if rows.is_empty() {
        return (0..width).map(|i| (0..width).map(|j| if i == j { F::one() } else { F::zero() }).collect()).collect();
    }
    nullspace(rows, width)
}

fn run<F : Field>(theory : &dyn Theory, max_k : usize, max_s : usize) {
    let (mut instances, mut incomplete, mut equal, mut different, mut not_in_hat, mut differs_from_hat) = (0, 0, 0, 0, 0, 0);
    let mut first_bad : Option<String> = None;
    for k in 1..=max_k {
        for g in all_generators::<F>(theory, 1, k) {
            let generators = vec![g.clone()];
            let data = local_data(&generators, 1, true);
            for size in 1..=max_s {
                for s in types(theory, size) {
                    instances += 1;
                    let width = s.size();
                    let hat = local_side(&data, &s);
                    let hat_span = span(&hat, width);
                    let weq = kernel(&eq_conditions(&g, &s), width);
                    let weq_span = span(&weq, width);
                    if weq.iter().any(|v| !hat_span.contains(v)) {
                        not_in_hat += 1;
                    }
                    let mut omega : OmegaSpan<F> = OmegaSpan::new(theory, &s, 1);
                    if !omega.add_joint_types(&generators, false, None, 5_000_000) {
                        incomplete += 1;
                        continue;
                    }
                    let w = omega.basis();
                    let w_in_weq = w.iter().all(|v| weq_span.contains(v));
                    if w_in_weq && w.len() == weq.len() {
                        equal += 1;
                    } else {
                        different += 1;
                        if first_bad.is_none() {
                            first_bad = Some(format!("generator {:?} on {:?}; S = {:?}; dim W ∩ V_S = {}, dim closure ∩ V_S = {}, W ⊆ closure: {}", g.coefficients, g.support, s, w.len(), weq.len(), w_in_weq));
                        }
                    }
                    if w.len() < hat.len() {
                        differs_from_hat += 1;
                    }
                }
            }
        }
    }
    println!("| {} | ({}, {}) | {} | {} | {} | {} | {} | {} |", F::field_name(), max_k, max_s, instances, incomplete, equal, different, not_in_hat, differs_from_hat);
    if let Some(text) = first_bad {
        println!("first instance with W ≠ closure: {text}");
    }
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let max_k : usize = args.get(1).map_or(3, |x| x.parse().unwrap());
    let max_s : usize = args.get(2).map_or(3, |x| x.parse().unwrap());
    let theory = PairedConvex;
    let a = check_one_point_amalgamation(&theory, 3);
    println!("hereditary {}, amalgamation {}, strong amalgamation {}", check_hereditary(&theory, 5), a.amalgamation, a.strong);
    let counts : Vec<usize> = (1..=5).map(|k| types(&theory, k).len()).collect();
    println!("structures with 1..5 points: {counts:?} (expected [2, 9, 40, 178, 792])");
    println!("control: {:?}", std::env::var("CONTROL").unwrap_or_default());
    println!();
    println!("| field | (k, s) | instances | search incomplete | W = W^eq | W ≠ W^eq | W^eq ⊄ Ŵ | W ≠ Ŵ |");
    println!("|---|---|---|---|---|---|---|---|");
    run::<F2>(&theory, max_k, max_s);
    run::<F3>(&theory, max_k.min(2), max_s);
}
