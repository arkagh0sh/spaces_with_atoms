//! Referee check of `proof/14a-acl-theory.md` (file `proof/14a-acl-theory-check.md`).
//!
//! Two tests with the exact membership test of the crate (the criterion of
//! Evans, exact for Ramsey structures):
//!
//!   B (Ord^c, claims 11 and 25 of [14a]): Ord^c = {c} ∪ Q with c below Q
//!     and a unary relation for c. Its group is Aut(Q, <), so its age is a
//!     Ramsey class; it has algebraicity (c ∈ dcl(∅)) but no essential
//!     algebraicity. [14a], Proposition 7.2 (2), claims W = Ŵ for every d
//!     and W. The program compares W ∩ V_S (Evans) with Ŵ ∩ V_S (local side
//!     of the note) for all generators with at most k points.
//!
//!   C (`paired` = Q[2], claim 25 / Proposition 7.2 (3) of [14a]): W = Ŵ^cl
//!     for every W at every level. The program computes Ŵ^cl ∩ V_S with its
//!     own closed local coefficients (written for this check): in `paired`
//!     the closed sets are the unions of units {(q, 0), (q, 1)}, the orbit of
//!     a closed set is its number of units, and the G-maps from the orbit of
//!     a d-tuple a to closed orbits are a ↦ (a set of the units of a). The key
//!     of such a map is (pattern of a, set of unit ranks), where the pattern
//!     lists, for each entry, the rank of its unit in a and whether it is a
//!     lower point. It compares Ŵ^cl ∩ V_S with W ∩ V_S (Evans) at d = 1, 2.
//!
//! Usage: check14a_crate [ord_c|paired] D MAX_GENERATOR_POINTS MAX_TEST_POINTS

use std::collections::{BTreeMap, BTreeSet};

use local_coefficients::evans::OmegaSpan;
use local_coefficients::field::{Field, F2, F3, F5};
use local_coefficients::instance::all_generators;
use local_coefficients::linalg::{nullspace, span};
use local_coefficients::local::{local_data, local_side, Generator};
use local_coefficients::structure::{points_of, subsets, Structure};
use local_coefficients::theories::PairedOrder;
use local_coefficients::theory::{types, Slot, Theory};

/// Ord^c: relation 0 (unary) holds only at the least point.
struct OrdC;

impl Theory for OrdC {
    fn name(&self) -> &'static str {
        "Ord^c"
    }
    fn arities(&self) -> Vec<usize> {
        vec![1]
    }
    fn admits(&self, s : &Structure) -> bool {
        (0..s.size()).all(|p| p == 0 || !s.holds(0, &[p]))
    }
    fn slots(&self, _s : &Structure, p : usize) -> Vec<Slot> {
        vec![vec![vec![], vec![(0, vec![p])]]]
    }
    /// The group is Aut(Q, <) (extremely amenable, [KPT] Theorem 6.5).
    fn is_ramsey(&self) -> bool {
        true
    }
}

fn identity<F : Field>(n : usize) -> Vec<Vec<F>> {
    (0..n).map(|i| (0..n).map(|j| if i == j { F::one() } else { F::zero() }).collect()).collect()
}

fn kernel<F : Field>(rows : &[Vec<F>], width : usize) -> Vec<Vec<F>> {
    if rows.is_empty() {
        identity(width)
    } else {
        nullspace(rows, width)
    }
}

// ---------------------------------------------------------------------------
// Closed local coefficients in `paired`
// ---------------------------------------------------------------------------

/// The unit of each point (the least point of its unit in the structure) and
/// whether it is a lower point. Relation 0 is "lower", relation 1 "paired".
fn units(x : &Structure) -> Vec<(usize, bool)> {
    let n = x.size();
    (0..n)
        .map(|p| {
            let partner = (0..n).find(|&q| q != p && x.holds(1, &[p, q]));
            (partner.map_or(p, |q| p.min(q)), x.holds(0, &[p]))
        })
        .collect()
}

type Key = (Vec<(usize, bool)>, u32);

/// The closed coefficients of the d-set `a` of `x`: (target = a set of units
/// of x, key = (pattern, set of unit ranks)).
fn paired_entries(x : &Structure, a : u32) -> Vec<(Vec<usize>, Key)> {
    let u = units(x);
    let pts = points_of(a);
    let unit_list : Vec<usize> = pts.iter().map(|&p| u[p].0).collect::<BTreeSet<_>>().into_iter().collect();
    let pat : Vec<(usize, bool)> = pts.iter().map(|&p| (unit_list.iter().position(|&w| w == u[p].0).unwrap(), u[p].1)).collect();
    (0u32..(1 << unit_list.len()))
        .map(|rho| {
            let target : Vec<usize> = (0..unit_list.len()).filter(|&i| rho >> i & 1 == 1).map(|i| unit_list[i]).collect();
            (target, (pat.clone(), rho))
        })
        .collect()
}

/// Ŵ^cl ∩ V_S in `paired`, in the coordinates `subsets(n, d)`.
fn paired_closed<F : Field>(gens : &[Generator<F>], s : &Structure, d : usize) -> Vec<Vec<F>> {
    let mut e : BTreeMap<usize, Vec<BTreeMap<Key, F>>> = BTreeMap::new();
    for g in gens {
        let mut coeff : BTreeMap<Vec<usize>, BTreeMap<Key, F>> = BTreeMap::new();
        for (a, c) in &g.coefficients {
            for (t, k) in paired_entries(&g.support, *a) {
                let slot = coeff.entry(t).or_default().entry(k).or_insert(F::zero());
                *slot = slot.add(c);
            }
        }
        for (t, vec) in coeff {
            e.entry(t.len()).or_default().push(vec);
        }
    }
    let columns = subsets(s.size(), d);
    let mut targets : BTreeMap<Vec<usize>, Vec<(Key, usize)>> = BTreeMap::new();
    for (i, &a) in columns.iter().enumerate() {
        for (t, k) in paired_entries(s, a) {
            targets.entry(t).or_default().push((k, i));
        }
    }
    let width = columns.len();
    let mut rows : Vec<Vec<F>> = Vec::new();
    let empty = Vec::new();
    for (t, list) in &targets {
        let ev = e.get(&t.len()).unwrap_or(&empty);
        let mut keys : BTreeSet<Key> = BTreeSet::new();
        for vec in ev {
            keys.extend(vec.keys().cloned());
        }
        keys.extend(list.iter().map(|(k, _)| k.clone()));
        let keys : Vec<Key> = keys.into_iter().collect();
        let idx = |k : &Key| keys.binary_search(k).unwrap();
        let emat : Vec<Vec<F>> = ev
            .iter()
            .map(|vec| {
                let mut row = vec![F::zero(); keys.len()];
                for (k, x) in vec {
                    row[idx(k)] = x.clone();
                }
                row
            })
            .collect();
        for lambda in kernel(&emat, keys.len()) {
            let mut row = vec![F::zero(); width];
            for (k, i) in list {
                row[*i] = row[*i].add(&lambda[idx(k)]);
            }
            if row.iter().any(|x| !x.is_zero()) {
                rows.push(row);
            }
        }
    }
    kernel(&rows, width)
}

// ---------------------------------------------------------------------------
// The runs
// ---------------------------------------------------------------------------

fn run<F : Field>(which : &str, d : usize, max_k : usize, max_s : usize) {
    let theory : Box<dyn Theory> = if which == "ord_c" { Box::new(OrdC) } else { Box::new(PairedOrder) };
    let theory = theory.as_ref();
    let (mut instances, mut incomplete, mut w_eq, mut w_ne, mut not_in, mut hat_ne) = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
    let mut control = 0usize;
    let mut first : Option<String> = None;
    for k in 1..=max_k {
        for g in all_generators::<F>(theory, d, k) {
            let gens = vec![g.clone()];
            let data = local_data(&gens, d, true);
            for size in d..=max_s {
                for s in types(theory, size) {
                    instances += 1;
                    let width = subsets(size, d).len();
                    let hat = local_side(&data, &s);
                    // The closure to compare with W: Ŵ for Ord^c, Ŵ^cl for paired.
                    let target = if which == "ord_c" { hat.clone() } else { paired_closed(&gens, &s, d) };
                    let target_span = span(&target, width);
                    let mut omega : OmegaSpan<F> = OmegaSpan::new(theory, &s, d);
                    if !omega.add_joint_types(&gens, false, None, 5_000_000) {
                        incomplete += 1;
                        continue;
                    }
                    let w = omega.basis();
                    let inside = w.iter().all(|v| target_span.contains(v));
                    if !inside {
                        not_in += 1;
                    }
                    if inside && w.len() == target.len() {
                        w_eq += 1;
                    } else {
                        w_ne += 1;
                        if first.is_none() {
                            first = Some(format!("{:?} on {:?}; S = {:?}: dim W = {}, dim closure = {}", g.coefficients, g.support, s, w.len(), target.len()));
                        }
                    }
                    if w.len() < hat.len() {
                        hat_ne += 1;
                    }
                    // Negative control: the local side without orbits.
                    if which == "ord_c" {
                        let weak = local_side(&local_data(&gens, d, false), &s);
                        if w.len() < weak.len() {
                            control += 1;
                        }
                    }
                }
            }
        }
    }
    let closure = if which == "ord_c" { "Ŵ" } else { "Ŵ^cl" };
    println!("| {} | {} | {d} | ({max_k}, {max_s}) | {instances} | {incomplete} | W = {closure}: {w_eq} | W ≠ {closure}: {w_ne} | W ⊄ {closure}: {not_in} | W ≠ Ŵ: {hat_ne} | control (W ≠ local side without orbits): {control} |", theory.name(), F::field_name());
    if let Some(t) = first {
        println!("first instance with W ≠ {closure}: {t}");
    }
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let which = args.get(1).map_or("ord_c".to_string(), |x| x.clone());
    let d : usize = args.get(2).map_or(1, |x| x.parse().unwrap());
    let max_k : usize = args.get(3).map_or(2, |x| x.parse().unwrap());
    let max_s : usize = args.get(4).map_or(4, |x| x.parse().unwrap());
    for k in 1..=4 {
        let t : Box<dyn Theory> = if which == "ord_c" { Box::new(OrdC) } else { Box::new(PairedOrder) };
        println!("types of {} with {k} points: {}", t.name(), types(t.as_ref(), k).len());
    }
    println!("| structure | field | d | (k, s) | instances | incomplete | equal | not equal | W not inside | W ≠ Ŵ |");
    println!("|---|---|---|---|---|---|---|---|---|---|");
    run::<F2>(&which, d, max_k, max_s);
    run::<F3>(&which, d, max_k, max_s);
    if std::env::var("WITH_F5").is_ok() {
        run::<F5>(&which, d, max_k, max_s);
    }
}
