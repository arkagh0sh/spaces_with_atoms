//! Referee check of report 11b (`proof/11b-imaginaries-main-step-check.md`):
//! a global test of the pivot lemma (Lemma 3.4 of the report) on the structure
//! A_1 of Remark 2.24 of the note.
//!
//! A_1 = (A, R, <) is the generic structure with a linear order < and a circular
//! order R. It is not Ramsey, but it has twin rules: tau(D) = the points y with
//! z < y, no point of D between z and y in <, and no point of D between z and y
//! in the circular order (going forward from z). The proofs of Lemmas 3.1, 3.2
//! and 3.4 of the report use only (t1) to (t4) and no algebraicity, so they hold
//! for A_1. In A_1 the minimal block of z over a non-empty finite set X is the
//! orbit of z over X (the orbit carries two generic linear orders, and the
//! universal permutation is primitive). So, for S empty and the orbit Q of
//! increasing pairs, the pivot lemma says: a balanced vector whose support has a
//! pivot at position 1 or 2 is a linear combination of cogs.
//!
//! The functional phi of Remark 2.24 of the note,
//!   phi(v) = sum of v(a, b) over the pairs with (p, a, b) in R,
//! for a point p below all atoms, vanishes on all cogs (Lemma 3.21 of the note,
//! applied to the equivariant subspace ker(phi) of the balanced vectors). So the
//! pivot lemma predicts: phi(v) = 0 for every balanced v whose support has a
//! pivot. The program enumerates all balanced vectors with entries in a random
//! finite set T (over F_2 or F_3) and tests this prediction. It also checks that
//! phi(v) does not depend on the circular position of p.
//!
//! Pivot at position 1: a new point y with y below all second entries and, for
//! every first entry z and all partners p, p' of z, R(y, p, p') iff R(z, p, p').
//! Since < and R are independent (free superposition), such y exists if and only
//! if some gap of the circular order of the partners satisfies the second
//! condition. Position 2 is symmetric (y above all first entries).
//!
//! Usage: check11b_a1_pivot N TRIALS SEED FIELD   (FIELD is 2 or 3)
use local_coefficients::field::{Field, Fp, Rng, F2};
use local_coefficients::linalg::nullspace;
use std::collections::{BTreeMap, BTreeSet};

/// The circular order: (x, y, z) in R iff the values are in cyclic order.
fn cyc(a : usize, b : usize, c : usize) -> bool {
    (a < b && b < c) || (b < c && c < a) || (c < a && a < b)
}

fn random_permutation(n : usize, rng : &mut Rng) -> Vec<usize> {
    let mut p : Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        let j = rng.below(i + 1);
        p.swap(i, j);
    }
    p
}

/// Whether some new point y satisfies the circular conditions of a pivot for
/// the rows (z, partners of z). Circular values: 2 * circ[x] for the points of
/// T, odd values for the gaps.
fn pivot_exists(circ : &[usize], rows : &BTreeMap<usize, BTreeSet<usize>>) -> bool {
    let n = circ.len();
    for g in 0..=n {
        let y = 2 * g + 1;
        let mut ok = true;
        'rows: for (&z, ps) in rows {
            let ps : Vec<usize> = ps.iter().copied().collect();
            for i in 0..ps.len() {
                for j in 0..ps.len() {
                    if i == j {
                        continue;
                    }
                    let (p, q) = (2 * circ[ps[i]], 2 * circ[ps[j]]);
                    if cyc(y, p, q) != cyc(2 * circ[z], p, q) {
                        ok = false;
                        break 'rows;
                    }
                }
            }
        }
        if ok {
            return true;
        }
    }
    false
}

#[derive(Default, Debug)]
struct Counts {
    vectors : usize,
    phi_nonzero : usize,
    phi_nonzero_with_pivot : usize,
    phi_zero_with_pivot : usize,
    phi_zero_without_pivot : usize,
    phi_depends_on_p : usize,
}

fn run<F : Field>(n : usize, trials : usize, seed : u64) {
    let mut rng = Rng::new(seed);
    let mut counts = Counts::default();
    let elements = F::elements().expect("finite field");
    for _ in 0..trials {
        let circ = random_permutation(n, &mut rng);
        // The increasing pairs of T = {0, ..., n-1} (the linear order is the index order).
        let pairs : Vec<(usize, usize)> = (0..n).flat_map(|a| (a + 1..n).map(move |b| (a, b))).collect();
        // Balanced: for each point a, the sum over (a, b) and the sum over (b, a) vanish.
        let mut rows : Vec<Vec<F>> = Vec::new();
        for a in 0..n {
            let r1 : Vec<F> = pairs.iter().map(|&(x, _)| if x == a { F::one() } else { F::zero() }).collect();
            let r2 : Vec<F> = pairs.iter().map(|&(_, y)| if y == a { F::one() } else { F::zero() }).collect();
            rows.push(r1);
            rows.push(r2);
        }
        let basis = nullspace(&rows, pairs.len());
        let dim = basis.len();
        // All combinations of the basis.
        let total = elements.len().pow(dim as u32);
        for code in 1..total {
            let mut c = code;
            let mut v = vec![F::zero(); pairs.len()];
            for b in &basis {
                let coef = elements[c % elements.len()].clone();
                c /= elements.len();
                for i in 0..pairs.len() {
                    v[i] = v[i].add(&coef.mul(&b[i]));
                }
            }
            if v.iter().all(|x| x.is_zero()) {
                continue;
            }
            counts.vectors += 1;
            // phi for every circular position of p (p is below all points in <).
            let phis : Vec<F> = (0..=n).map(|g| {
                let pc = 2 * g + 1;
                let mut s = F::zero();
                for (i, &(a, b)) in pairs.iter().enumerate() {
                    if cyc(pc, 2 * circ[a], 2 * circ[b]) {
                        s = s.add(&v[i]);
                    }
                }
                s
            }).collect();
            if phis.iter().any(|x| *x != phis[0]) {
                counts.phi_depends_on_p += 1;
            }
            let phi = phis[0].clone();
            // Pivots.
            let mut rows1 : BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
            let mut rows2 : BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
            for (i, &(a, b)) in pairs.iter().enumerate() {
                if !v[i].is_zero() {
                    rows1.entry(a).or_default().insert(b);
                    rows2.entry(b).or_default().insert(a);
                }
            }
            let pivot = pivot_exists(&circ, &rows1) || pivot_exists(&circ, &rows2);
            match (phi.is_zero(), pivot) {
                (false, true) => {
                    counts.phi_nonzero += 1;
                    counts.phi_nonzero_with_pivot += 1;
                    eprintln!("CONTRADICTION: circ {:?}, v {:?}", circ, v);
                }
                (false, false) => counts.phi_nonzero += 1,
                (true, true) => counts.phi_zero_with_pivot += 1,
                (true, false) => counts.phi_zero_without_pivot += 1,
            }
        }
    }
    println!("A_1, n = {}, trials = {}, field {}: {:?}", n, trials, F::field_name(), counts);
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    if args.len() < 5 {
        eprintln!("usage: check11b_a1_pivot N TRIALS SEED FIELD");
        return;
    }
    let n : usize = args[1].parse().unwrap();
    let trials : usize = args[2].parse().unwrap();
    let seed : u64 = args[3].parse().unwrap();
    match args[4].as_str() {
        "2" => run::<F2>(n, trials, seed),
        "3" => run::<Fp<3>>(n, trials, seed),
        _ => panic!("field: 2 or 3"),
    }
}
