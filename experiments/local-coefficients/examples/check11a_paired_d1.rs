//! Referee check of `proof/11a-imaginaries-d1.md`, Remark 3.12 (c) and
//! Theorem 3.3, on the structure `paired` (Q x {0, 1} with the lexicographic
//! order, the pairs and the lower points). This structure has algebraicity,
//! and its automorphism group is the group of (Q, <), so it is a Ramsey
//! structure and the criterion of Evans decides membership exactly.
//!
//! The report claims that `paired` satisfies (D1) and (D2), so that every
//! equivariant subspace W of Lin_F A satisfies W = W^eq for d = 1, although
//! W ≠ Ŵ for some W.
//!
//! The imaginary local coefficients for d = 1 (derived by hand in the check,
//! independently of the report): the sorts are the lower points, the upper
//! points (isomorphic to the lower points by the partner map), and the sort
//! with one element. A "unit" is a rational number q, with the lower point
//! (q, 0) and the upper point (q, 1). The coefficient at a unit is the pair
//! (v(q, 0), v(q, 1)) in F^2; the coefficient at the sort with one element is
//! (sum of v over the lower points, sum of v over the upper points). So
//!
//! ```text
//! W^eq ∩ V_S = { v in V_S : (v(l), v(u)) ∈ E_pair for every unit of S,
//!                           (Σ_lower v, Σ_upper v) ∈ E_star },
//! ```
//!
//! where E_pair and E_star are spanned by the same data of the generator.
//! The program computes W^eq ∩ V_S from these conditions alone (not from the
//! local side of the note), W ∩ V_S by the complete search of the criterion
//! of Evans, and Ŵ ∩ V_S by the local side of the note.
//!
//! Usage: cargo run --release --example check11a_paired_d1 [MAX_GENERATOR_POINTS] [MAX_TEST_POINTS]

use local_coefficients::evans::OmegaSpan;
use local_coefficients::field::{Field, F2, F3, F5};
use local_coefficients::instance::all_generators;
use local_coefficients::linalg::{nullspace, span};
use local_coefficients::local::{local_data, local_side, Generator};
use local_coefficients::structure::{points_of, Structure};
use local_coefficients::theories::PairedOrder;
use local_coefficients::theory::{types, Theory};

/// For every point of a finite structure of the age of `paired`: the number
/// of its unit (the smallest point of the unit) and whether it is a lower
/// point. Relation 0 is "lower", relation 1 is "paired".
fn units(x : &Structure) -> Vec<(usize, bool)> {
    let n = x.size();
    (0..n)
        .map(|p| {
            let lower = x.holds(0, &[p]);
            let partner = (0..n).find(|&q| q != p && x.holds(1, &[p, q]));
            let unit = partner.map_or(p, |q| p.min(q));
            (unit, lower)
        })
        .collect()
}

/// The coefficient of a generator at a point of its support.
fn coefficient<F : Field>(g : &Generator<F>, p : usize) -> F {
    g.coefficients.iter().find(|(set, _)| points_of(*set) == vec![p]).map_or(F::zero(), |(_, x)| x.clone())
}

/// The rows of the linear conditions of W^eq ∩ V_S on the coordinates of V_S
/// (the points of `s`).
fn eq_conditions<F : Field>(g : &Generator<F>, s : &Structure) -> Vec<Vec<F>> {
    // E_pair and E_star of the generator.
    let gu = units(&g.support);
    let mut e_pair : Vec<Vec<F>> = Vec::new();
    let mut star = vec![F::zero(), F::zero()];
    for p in 0..g.support.size() {
        let (unit, lower) = gu[p];
        let c = coefficient(g, p);
        let slot = if lower { 0 } else { 1 };
        star[slot] = star[slot].add(&c);
        if unit == p {
            // The pair (g(lower), g(upper)) of this unit.
            let mut pair = vec![F::zero(), F::zero()];
            for q in 0..g.support.size() {
                if gu[q].0 == unit {
                    let slot_q = if gu[q].1 { 0 } else { 1 };
                    pair[slot_q] = coefficient(g, q);
                }
            }
            e_pair.push(pair);
        }
    }
    // Control (environment variable MUTANT): forget the coupling of the two
    // entries of the pair, i.e., replace E_pair by the product of its two
    // projections. These are the conditions of the note at the points, so
    // the control must find W ≠ "W^eq" exactly where W ≠ Ŵ.
    if std::env::var("MUTANT").is_ok() {
        let mut split = Vec::new();
        for pair in &e_pair {
            split.push(vec![pair[0].clone(), F::zero()]);
            split.push(vec![F::zero(), pair[1].clone()]);
        }
        e_pair = split;
    }
    let e_star = vec![star];
    let n = s.size();
    let su = units(s);
    let mut rows = Vec::new();
    // Conditions at the units of S.
    for lambda in nullspace(&e_pair, 2) {
        for unit in 0..n {
            if su[unit].0 != unit {
                continue;
            }
            let mut row = vec![F::zero(); n];
            for p in 0..n {
                if su[p].0 == unit {
                    row[p] = lambda[if su[p].1 { 0 } else { 1 }].clone();
                }
            }
            rows.push(row);
        }
    }
    // The condition at the sort with one element.
    for lambda in nullspace(&e_star, 2) {
        let row : Vec<F> = (0..n).map(|p| lambda[if su[p].1 { 0 } else { 1 }].clone()).collect();
        rows.push(row);
    }
    rows
}

/// The kernel of `rows` on F^width, as a basis.
fn kernel<F : Field>(rows : &[Vec<F>], width : usize) -> Vec<Vec<F>> {
    if rows.is_empty() {
        return (0..width).map(|i| (0..width).map(|j| if i == j { F::one() } else { F::zero() }).collect()).collect();
    }
    nullspace(rows, width)
}

#[derive(Default, Debug)]
struct Counts {
    instances : usize,
    incomplete : usize,
    w_eq_weq : usize,
    w_ne_weq : usize,
    weq_not_in_hat : usize,
    w_ne_hat : usize,
}

fn run<F : Field>(theory : &dyn Theory, max_k : usize, max_s : usize) {
    let mut counts = Counts::default();
    let mut first_bad : Option<String> = None;
    for k in 1..=max_k {
        for g in all_generators::<F>(theory, 1, k) {
            let generators = vec![g.clone()];
            let data = local_data(&generators, 1, true);
            for size in 1..=max_s {
                for s in types(theory, size) {
                    counts.instances += 1;
                    let width = s.size();
                    let hat = local_side(&data, &s);
                    let hat_span = span(&hat, width);
                    let weq = kernel(&eq_conditions(&g, &s), width);
                    let weq_span = span(&weq, width);
                    if weq.iter().any(|v| !hat_span.contains(v)) {
                        counts.weq_not_in_hat += 1;
                    }
                    let mut omega : OmegaSpan<F> = OmegaSpan::new(theory, &s, 1);
                    let complete = omega.add_joint_types(&generators, false, None, 5_000_000);
                    if !complete {
                        counts.incomplete += 1;
                        continue;
                    }
                    let w = omega.basis();
                    let w_in_weq = w.iter().all(|v| weq_span.contains(v));
                    if w_in_weq && w.len() == weq.len() {
                        counts.w_eq_weq += 1;
                    } else {
                        counts.w_ne_weq += 1;
                        if first_bad.is_none() {
                            first_bad = Some(format!("generator {:?} on {:?}; S = {:?}; dim W ∩ V_S = {}, dim W^eq ∩ V_S = {}, W ⊆ W^eq: {}", g.coefficients, g.support, s, w.len(), weq.len(), w_in_weq));
                        }
                    }
                    if w.len() < hat.len() {
                        counts.w_ne_hat += 1;
                    }
                }
            }
        }
    }
    println!(
        "| {} | {} | ({}, {}) | {} | {} | {} | {} | {} | {} |",
        theory.name(),
        F::field_name(),
        max_k,
        max_s,
        counts.instances,
        counts.incomplete,
        counts.w_eq_weq,
        counts.w_ne_weq,
        counts.weq_not_in_hat,
        counts.w_ne_hat
    );
    if let Some(text) = first_bad {
        println!("first instance with W ≠ W^eq: {text}");
    }
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let max_k : usize = args.get(1).map_or(3, |x| x.parse().unwrap());
    let max_s : usize = args.get(2).map_or(4, |x| x.parse().unwrap());
    let theory = PairedOrder;
    println!("| structure | field | (k, s) | instances | search incomplete | W = W^eq | W ≠ W^eq | W^eq ⊄ Ŵ | W ≠ Ŵ |");
    println!("|---|---|---|---|---|---|---|---|---|");
    run::<F2>(&theory, max_k, max_s);
    run::<F3>(&theory, max_k, max_s);
    run::<F5>(&theory, max_k.min(2), max_s);
}
