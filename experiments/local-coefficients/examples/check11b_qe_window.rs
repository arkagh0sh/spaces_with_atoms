//! Referee check of report 11b (`proof/11b-imaginaries-main-step-check.md`):
//! window certificates for (MS^eq) in the structure (Q, E, <) with n dense
//! classes and a generic order (classes are not convex). This structure is not
//! Ramsey, but it has twin rules (the points of the class of z just above z) and
//! the pivot property (P) at position 1. So the argument of Theorem 3.6 of the
//! report, with twin rules in place of the Ramsey property, predicts
//! BLin^loc(Q) = Cog(Q) for every orbit Q (S empty).
//!
//! The program follows `imaginary_main_step.rs`: for each orbit Q of increasing
//! m-tuples with entries in T, it computes a basis of BLin^loc(Q) n Lin(Q_T) and
//! tests each basis vector for membership in the span of the cogs with entries
//! in a window W that contains T. The minimal block of z over a finite set X is
//! the set of points of the class of z with no point of X between them and z
//! (in the order <). A pair (a, b) of tuples of Q is a duo pair if its 2m points
//! are distinct and b_j lies in the minimal block of a_j over the other 2m - 2
//! points (sound: the type of (a, b) is then determined by the type of a and
//! the order of a_j and b_j, and the classes are dense). The control: balanced
//! vectors outside BLin^loc must not lie in the span. The pivot test: position 1
//! of each basis vector (split by Xi-classes, which are the sets of tuples with
//! the same sequence of classes).
//!
//! Usage: check11b_qe_window N_CLASSES M T EXTRA TRIALS SEED FIELD (FIELD 2, 3 or q)
use local_coefficients::field::{Field, Fp, Rng, F2, Q};
use local_coefficients::linalg::{nullspace, span, Quotient, SparseRow};
use std::collections::{BTreeMap, BTreeSet};

struct Qe {
    class : Vec<usize>,
    pos : Vec<usize>,
}

impl Qe {
    /// The isomorphism type of an increasing tuple: the pattern of equal classes.
    fn tuple_type(&self, a : &[usize]) -> Vec<i64> {
        a.iter().map(|&x| a.iter().position(|&y| self.class[y] == self.class[x]).unwrap() as i64).collect()
    }
    fn xi_key(&self, a : &[usize]) -> Vec<i64> {
        a.iter().map(|&x| self.class[x] as i64).collect()
    }
    /// y in the minimal block of z over x: same class, no point of x between.
    fn in_block(&self, z : usize, y : usize, x : &[usize]) -> bool {
        if self.class[y] != self.class[z] {
            return false;
        }
        let (lo, hi) = if self.pos[z] < self.pos[y] { (self.pos[z], self.pos[y]) } else { (self.pos[y], self.pos[z]) };
        !x.iter().any(|&p| lo < self.pos[p] && self.pos[p] < hi)
    }
    /// A common point of the minimal blocks of the z over the x (infinite structure).
    fn common_point(&self, rows : &[(usize, Vec<usize>)]) -> bool {
        let c = self.class[rows[0].0];
        if rows.iter().any(|(z, _)| self.class[*z] != c) {
            return false;
        }
        let mut lo = 0usize;
        let mut hi = usize::MAX;
        for (z, x) in rows {
            for &p in x {
                if self.pos[p] < self.pos[*z] {
                    lo = lo.max(self.pos[p] + 1);
                } else {
                    hi = hi.min(self.pos[p]);
                }
            }
        }
        lo < hi
    }
}

fn without(a : &[usize], j : usize) -> Vec<usize> {
    a.iter().enumerate().filter(|(i, _)| *i != j).map(|(_, &x)| x).collect()
}

fn increasing_tuples(model : &Qe, points : &[usize], m : usize) -> Vec<Vec<usize>> {
    let mut sorted = points.to_vec();
    sorted.sort_by_key(|&x| model.pos[x]);
    let mut out = Vec::new();
    fn rec(sorted : &[usize], start : usize, m : usize, current : &mut Vec<usize>, out : &mut Vec<Vec<usize>>) {
        if current.len() == m {
            out.push(current.clone());
            return;
        }
        for i in start..sorted.len() {
            current.push(sorted[i]);
            rec(sorted, i + 1, m, current, out);
            current.pop();
        }
    }
    rec(&sorted, 0, m, &mut Vec::new(), &mut out);
    out
}

#[derive(Default, Debug)]
struct Counts {
    orbits : usize,
    loc_dim : usize,
    certified : usize,
    balanced_extra : usize,
    control_failures : usize,
    parts : usize,
    parts_without_pivot_at_1 : usize,
}

fn test_orbit<F : Field>(model : &Qe, t : usize, m : usize, key : &[i64], counts : &mut Counts) {
    let n = model.class.len();
    let all : Vec<usize> = (0..n).collect();
    let q_w : Vec<Vec<usize>> = increasing_tuples(model, &all, m).into_iter().filter(|a| model.tuple_type(a) == key).collect();
    let index : BTreeMap<Vec<usize>, u32> = q_w.iter().enumerate().map(|(i, a)| (a.clone(), i as u32)).collect();
    let q_t : Vec<Vec<usize>> = q_w.iter().filter(|a| a.iter().all(|&x| x < t)).cloned().collect();
    if q_t.len() < 2 {
        return;
    }
    let mut loc_rows : BTreeSet<Vec<usize>> = BTreeSet::new();
    let mut bal_rows : BTreeSet<Vec<usize>> = BTreeSet::new();
    for a in &q_t {
        for j in 0..m {
            let class : Vec<usize> = (0..q_t.len()).filter(|&i| {
                (0..m).all(|l| l == j || q_t[i][l] == a[l]) && (q_t[i][j] == a[j] || model.in_block(a[j], q_t[i][j], &without(a, j)))
            }).collect();
            loc_rows.insert(class);
            let fiber : Vec<usize> = (0..q_t.len()).filter(|&i| (0..m).all(|l| l == j || q_t[i][l] == a[l])).collect();
            bal_rows.insert(fiber);
        }
    }
    let to_dense = |rows : &BTreeSet<Vec<usize>>| -> Vec<Vec<F>> {
        rows.iter().map(|r| {
            let mut v = vec![F::zero(); q_t.len()];
            for &i in r {
                v[i] = F::one();
            }
            v
        }).collect()
    };
    let loc = nullspace(&to_dense(&loc_rows), q_t.len());
    let bal = nullspace(&to_dense(&bal_rows), q_t.len());
    if loc.is_empty() && bal.is_empty() {
        return;
    }
    counts.orbits += 1;
    let mut quotient : Quotient<F> = Quotient::new();
    for a in &q_w {
        let cands : Vec<Vec<usize>> = (0..m).map(|j| {
            let rest = without(a, j);
            (0..n).filter(|&y| y != a[j] && !a.contains(&y) && model.in_block(a[j], y, &rest)).collect()
        }).collect();
        if cands.iter().any(|c| c.is_empty()) {
            continue;
        }
        let mut choice = vec![0usize; m];
        loop {
            let b : Vec<usize> = (0..m).map(|j| cands[j][choice[j]]).collect();
            let mut points : Vec<usize> = a.iter().chain(b.iter()).copied().collect();
            points.sort();
            points.dedup();
            let duo = points.len() == 2 * m && (0..m).all(|j| {
                let others : Vec<usize> = a.iter().chain(b.iter()).copied().filter(|&p| p != a[j] && p != b[j]).collect();
                model.in_block(a[j], b[j], &others)
            });
            if duo {
                let mut row : SparseRow<F> = SparseRow::new();
                for mask in 0..(1usize << m) {
                    let c : Vec<usize> = (0..m).map(|j| if mask >> j & 1 == 1 { b[j] } else { a[j] }).collect();
                    let i = *index.get(&c).expect("a mixed tuple of a duo pair is not in Q");
                    let sign = if mask.count_ones() % 2 == 0 { F::one() } else { F::one().neg() };
                    row.insert(i, sign);
                }
                quotient.insert(&row);
            }
            let mut i = 0;
            while i < m {
                choice[i] += 1;
                if choice[i] < cands[i].len() {
                    break;
                }
                choice[i] = 0;
                i += 1;
            }
            if i == m {
                break;
            }
        }
    }
    let lift = |v : &Vec<F>| -> SparseRow<F> {
        let mut row = SparseRow::new();
        for (i, x) in v.iter().enumerate() {
            if !x.is_zero() {
                row.insert(index[&q_t[i]], x.clone());
            }
        }
        row
    };
    counts.loc_dim += loc.len();
    for v in &loc {
        if quotient.contains(&lift(v)) {
            counts.certified += 1;
        }
        let mut parts : BTreeMap<Vec<i64>, Vec<usize>> = BTreeMap::new();
        for (i, x) in v.iter().enumerate() {
            if !x.is_zero() {
                parts.entry(model.xi_key(&q_t[i])).or_default().push(i);
            }
        }
        for part in parts.values() {
            counts.parts += 1;
            let mut rows : BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
            for &i in part {
                rows.entry(q_t[i][0]).or_default().extend(without(&q_t[i], 0));
            }
            let rows : Vec<(usize, Vec<usize>)> = rows.into_iter().map(|(z, x)| (z, x.into_iter().collect())).collect();
            if !model.common_point(&rows) {
                counts.parts_without_pivot_at_1 += 1;
            }
        }
    }
    let loc_span = span(&loc, q_t.len());
    for v in &bal {
        if !loc_span.contains(v) {
            counts.balanced_extra += 1;
            if quotient.contains(&lift(v)) {
                counts.control_failures += 1;
            }
        }
    }
}

fn run<F : Field>(args : &[String]) {
    let classes : usize = args[1].parse().unwrap();
    let m : usize = args[2].parse().unwrap();
    let t : usize = args[3].parse().unwrap();
    let extra : usize = args[4].parse().unwrap();
    let trials : usize = args[5].parse().unwrap();
    let seed : u64 = args[6].parse().unwrap();
    let mut rng = Rng::new(seed);
    let mut total = Counts::default();
    for _ in 0..trials {
        let n = t + extra;
        let class : Vec<usize> = (0..n).map(|_| rng.below(classes)).collect();
        let pos : Vec<usize> = (0..n).map(|i| rng.below(100000) * 64 + i).collect();
        let model = Qe { class, pos };
        let tpoints : Vec<usize> = (0..t).collect();
        let keys : BTreeSet<Vec<i64>> = increasing_tuples(&model, &tpoints, m).iter().map(|a| model.tuple_type(a)).collect();
        for key in keys {
            test_orbit::<F>(&model, t, m, &key, &mut total);
        }
    }
    println!("(Q, E, <) with {} classes, m = {}, |T| = {}, extra {}, {} trials, field {}: {:?}", classes, m, t, extra, trials, F::field_name(), total);
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    if args.len() < 8 {
        eprintln!("usage: check11b_qe_window N_CLASSES M T EXTRA TRIALS SEED FIELD");
        return;
    }
    match args[7].as_str() {
        "2" => run::<F2>(&args),
        "3" => run::<Fp<3>>(&args),
        "q" => run::<Q>(&args),
        _ => panic!("field: 2, 3 or q"),
    }
}
