//! Referee check of report 11b (`proof/11b-imaginaries-main-step-check.md`):
//! an exact test of the key lemma (Lemma 2.5 of the report) for S empty.
//!
//! Lemma 2.5: every invariant equivalence relation on an orbit Q of increasing
//! m-tuples, other than equality, contains one of the relations R_1, ..., R_m,
//! where (a, b) is in R_j if a and b agree outside position j and b_j lies in
//! the minimal block of a_j over the other entries of a.
//!
//! The program lists all invariant equivalence relations on each orbit Q, as
//! sets of orbitals (with `local_coefficients::primitive::Orbitals`: the
//! closures of single orbitals and all joins of relations found), computes R_j
//! as a set of orbitals, checks that R_j is an equivalence relation, and checks
//! the conclusion of Lemma 2.5 for every relation.
//!
//! Minimal blocks (no algebraicity; the points of a finite structure are
//! 0, ..., n-1 in the order <):
//! - `equivalence`, (Q, E, <) with infinitely many dense classes: y is in the
//!   block of z over X iff y E z and no point of X lies between z and y;
//! - `permutation`, two generic orders: y is in the block of z over X iff no
//!   point of X lies between z and y in either order (least supports: the
//!   block is the orbit).
//!
//! Usage: check11b_key_lemma THEORY M
use local_coefficients::primitive::Orbitals;
use local_coefficients::structure::Structure;
use local_coefficients::theories::{OrderedEquivalence, TwoOrders};
use local_coefficients::theory::{types, Theory};
use std::collections::BTreeSet;

fn points_of(mask : u32, n : usize) -> Vec<usize> {
    (0..n).filter(|&x| mask >> x & 1 == 1).collect()
}

/// Whether y lies strictly between z and w in the order given by `less`.
fn between(less : &dyn Fn(usize, usize) -> bool, z : usize, y : usize, p : usize) -> bool {
    (less(z, p) && less(p, y)) || (less(y, p) && less(p, z))
}

fn in_block(theory : &str, u : &Structure, z : usize, y : usize, x : &[usize]) -> bool {
    if z == y {
        return true;
    }
    let main = |a : usize, b : usize| a < b;
    match theory {
        "equivalence" => u.holds(0, &[z, y]) && !x.iter().any(|&p| between(&main, z, y, p)),
        "permutation" => {
            let second = |a : usize, b : usize| u.holds(0, &[a, b]);
            !x.iter().any(|&p| between(&main, z, y, p) || between(&second, z, y, p))
        }
        _ => panic!("unknown theory"),
    }
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: check11b_key_lemma THEORY M");
        return;
    }
    let name = args[1].as_str();
    let m : usize = args[2].parse().unwrap();
    let theory : Box<dyn Theory> = match name {
        "equivalence" => Box::new(OrderedEquivalence),
        "permutation" => Box::new(TwoOrders),
        _ => panic!("unknown theory"),
    };
    let mut total_relations = 0;
    let mut failures = 0;
    for p in types(theory.as_ref(), m) {
        let mut orbitals = Orbitals::new(theory.as_ref(), &p);
        let k = orbitals.len();
        // R_j as sets of orbitals.
        let mut r : Vec<BTreeSet<usize>> = Vec::new();
        for j in 0..m {
            let mut set = BTreeSet::new();
            for i in 0..k {
                let (u, first, second) = orbitals.orbital(i).clone();
                let a = points_of(first, u.size());
                let b = points_of(second, u.size());
                let agree = (0..m).all(|t| t == j || a[t] == b[t]);
                let others : Vec<usize> = (0..m).filter(|&t| t != j).map(|t| a[t]).collect();
                if agree && in_block(name, &u, a[j], b[j], &others) {
                    set.insert(i);
                }
            }
            let closed = orbitals.closure(&set);
            assert_eq!(closed, set, "R_{} is not an equivalence relation", j + 1);
            r.push(set);
        }
        // All invariant equivalence relations.
        let mut relations : Vec<BTreeSet<usize>> = Vec::new();
        for i in 0..k {
            let rel = orbitals.closure(&BTreeSet::from([i]));
            if !relations.contains(&rel) {
                relations.push(rel);
            }
        }
        let mut first = 0;
        while first < relations.len() {
            for second in 0..first {
                let union : BTreeSet<usize> = relations[first].union(&relations[second]).copied().collect();
                let join = orbitals.closure(&union);
                if !relations.contains(&join) {
                    relations.push(join);
                }
            }
            first += 1;
        }
        let identity = BTreeSet::from([orbitals.identity()]);
        let mut contains_counts = vec![0usize; m];
        for rel in &relations {
            if *rel == identity {
                continue;
            }
            total_relations += 1;
            let mut ok = false;
            for j in 0..m {
                if r[j].is_subset(rel) {
                    ok = true;
                    contains_counts[j] += 1;
                }
            }
            if !ok {
                failures += 1;
                eprintln!("FAILURE on the orbit of {:?}: relation with {} orbitals", p, rel.len());
            }
        }
        println!("orbit with {} orbitals: {} invariant equivalence relations (with equality); sizes of R_j {:?}; relations containing R_j {:?}",
            k, relations.len(), r.iter().map(|s| s.len()).collect::<Vec<_>>(), contains_counts);
    }
    println!("{} m = {}: {} relations other than equality, {} failures of Lemma 2.5", theory.name(), m, total_relations, failures);
}
