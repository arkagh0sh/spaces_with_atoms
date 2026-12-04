//! Task F of the work on imaginaries: the case d = 1
//! (`proof/11a-imaginaries-d1.md`, Section 7).
//!
//! For d = 1 the program compares three subspaces of V_S:
//!
//! ```text
//! W ∩ V_S  ⊆  W^eq ∩ V_S  ⊆  Ŵ ∩ V_S,
//! ```
//!
//! where Ŵ is the local closure of the note and W^eq is the imaginary local
//! closure (Definition 1.4 of the report). The structures are (Q, E, <) with
//! n = 2, n = 3 and n = omega dense classes (not Ramsey), and the convexly
//! ordered equivalence relation (Q^2, E, <_lex) (Ramsey: Kechris, Pestov and
//! Todorcevic, Theorem 6.6 and Corollary 6.8).
//!
//! For these structures the sorts are A, the set X of the classes, and a point
//! (Propositions 4.4 and 4.7 of the report). The imaginary local coefficient at
//! a point a is v(a), at the point sort it is the sum of all coefficients, and
//! at a class C it is the class sum s_C(v); for n = 2 it is the pair
//! (s_C(v), s_C'(v)), where C' is the other class. The first two are part of the
//! local side of the note. So W^eq ∩ V_S is the subspace of Ŵ ∩ V_S cut out by
//! the conditions at the classes.
//!
//! W ∩ V_S is bounded as in the main program: from below by the translates in
//! windows (method B) and, for the Ramsey structure, by the criterion of Evans
//! (method C); from above by a complete search of method C.
//!
//! Usage: cargo run --release --example imaginaries_d1 [MAX_GENERATOR_POINTS] [MAX_TEST_POINTS]

use local_coefficients::evans::OmegaSpan;
use local_coefficients::field::{Field, Rng, F2, F3};
use local_coefficients::instance::all_generators;
use local_coefficients::linalg::{nullspace, span, Echelon};
use local_coefficients::local::{local_data, local_side, Generator};
use local_coefficients::structure::{points_of, subsets, Structure};
use local_coefficients::theories::OrderedEquivalence;
use local_coefficients::theory::{check_hereditary, check_one_point_amalgamation, random_window, sparse_window, types, Slot, Theory};
use local_coefficients::window::window_trace;

/// Whether relation 0 is an equivalence relation on distinct points: it holds
/// for no pair (a, a), it is symmetric, and it is transitive on distinct points.
fn is_equivalence(s : &Structure) -> bool {
    let n = s.size();
    for a in 0..n {
        if s.holds(0, &[a, a]) {
            return false;
        }
        for b in 0..n {
            if s.holds(0, &[a, b]) != s.holds(0, &[b, a]) {
                return false;
            }
            if a == b || !s.holds(0, &[a, b]) {
                continue;
            }
            for c in 0..n {
                if c != a && c != b && s.holds(0, &[b, c]) && !s.holds(0, &[a, c]) {
                    return false;
                }
            }
        }
    }
    true
}

/// The class of every point, as the smallest point of the class.
fn class_of(s : &Structure) -> Vec<usize> {
    let n = s.size();
    (0..n).map(|a| (0..n).find(|&b| b == a || s.holds(0, &[a, b])).unwrap()).collect()
}

/// The number of classes.
fn class_count(s : &Structure) -> usize {
    let classes = class_of(s);
    (0..s.size()).filter(|&a| classes[a] == a).count()
}

/// The slot "the new point p and the old point q are equivalent, or not".
fn pair_slot(p : usize, q : usize) -> Slot {
    vec![vec![], vec![(0, vec![p, q]), (0, vec![q, p])]]
}

/// Puts the new point at `pos` of `s.with_new_point(pos)` into the class of the
/// old point `representative`, or into a new class if it is `None`.
fn join(s : &Structure, pos : usize, representative : Option<usize>) -> Structure {
    let mut out = s.with_new_point(pos);
    if let Some(r) = representative {
        // The number of the representative after the insertion.
        let r = if r >= pos { r + 1 } else { r };
        for q in 0..out.size() {
            if q != pos && (q == r || out.holds(0, &[q, r])) {
                out.set(0, &[pos, q], true);
                out.set(0, &[q, pos], true);
            }
        }
    }
    out
}

/// (Q, E, <) with exactly n dense classes, for n finite: entry 30 of the table
/// of the note. The age is the class of finite ordered sets with an
/// equivalence relation with at most n classes. Relation 0 is E on distinct
/// points.
struct FiniteClasses(usize);

impl Theory for FiniteClasses {
    fn name(&self) -> &'static str {
        match self.0 {
            2 => "(Q, E, <) with 2 dense classes",
            3 => "(Q, E, <) with 3 dense classes",
            _ => "(Q, E, <) with n dense classes",
        }
    }

    fn arities(&self) -> Vec<usize> {
        vec![2]
    }

    fn admits(&self, s : &Structure) -> bool {
        is_equivalence(s) && class_count(s) <= self.0
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        (0..s.size()).filter(|&q| q != p).map(|q| pair_slot(p, q)).collect()
    }

    /// Kechris, Pestov and Todorcevic, Section 6 (A): the automorphism group
    /// acts without fixed point on the finite set of classes.
    fn is_ramsey(&self) -> bool {
        false
    }

    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        let classes = class_of(s);
        let representatives : Vec<usize> = (0..s.size()).filter(|&a| classes[a] == a).collect();
        let choices = representatives.len() + usize::from(representatives.len() < self.0);
        let choice = rng.below(choices);
        Some(join(s, pos, representatives.get(choice).copied()))
    }
}

/// The convexly ordered equivalence relation (Q^2, E, <_lex): the Fraisse limit
/// of the finite ordered sets with an equivalence relation whose classes are
/// convex. Relation 0 is E on distinct points.
struct ConvexClasses;

impl Theory for ConvexClasses {
    fn name(&self) -> &'static str {
        "(Q^2, E, <_lex), convex classes"
    }

    fn arities(&self) -> Vec<usize> {
        vec![2]
    }

    fn admits(&self, s : &Structure) -> bool {
        if !is_equivalence(s) {
            return false;
        }
        let n = s.size();
        for a in 0..n {
            for c in a + 2..n {
                if s.holds(0, &[a, c]) && (a + 1..c).any(|b| !s.holds(0, &[a, b])) {
                    return false;
                }
            }
        }
        true
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        (0..s.size()).filter(|&q| q != p).map(|q| pair_slot(p, q)).collect()
    }

    /// Kechris, Pestov and Todorcevic, Theorem 6.6 and Corollary 6.8.
    fn is_ramsey(&self) -> bool {
        true
    }

    /// The new point joins the class of its left neighbour or of its right
    /// neighbour, or it is a new class; if both neighbours are in one class,
    /// it must join that class.
    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        let left = pos.checked_sub(1);
        let right = (pos < s.size()).then_some(pos);
        if let (Some(l), Some(r)) = (left, right) {
            if s.holds(0, &[l, r]) {
                return Some(join(s, pos, Some(l)));
            }
        }
        let mut options : Vec<Option<usize>> = vec![None];
        options.extend(left.map(Some));
        options.extend(right.map(Some));
        let choice = options[rng.below(options.len())];
        Some(join(s, pos, choice))
    }
}

/// The class conditions of the imaginary local closure on V_S, as rows of
/// linear functions on V_S (coordinates: the points of S).
///
/// `pairs` is false for n != 2: then the coefficient at a class C is s_C(v) and
/// E_X is a subspace of F; the condition is s_C(v) = 0 for every class C of S
/// if E_X = 0. For n = 2 the coefficient at C is (s_C(v), s_C'(v)), and E_X is
/// a subspace of F^2 that is invariant under the exchange of the two entries.
fn class_conditions<F : Field>(generators : &[Generator<F>], s : &Structure, pairs : bool) -> Vec<Vec<F>> {
    let n = s.size();
    let sums = |x : &Structure, coefficient : &dyn Fn(usize) -> F| -> Vec<F> {
        // The class sums, one for each class, in the order of the classes.
        let classes = class_of(x);
        (0..x.size()).filter(|&c| classes[c] == c).map(|c| (0..x.size()).filter(|&a| classes[a] == c).fold(F::zero(), |sum, a| sum.add(&coefficient(a)))).collect()
    };
    let generator_sums = |g : &Generator<F>| -> Vec<F> {
        let coefficient = |a : usize| -> F { g.coefficients.iter().find(|(set, _)| points_of(*set) == vec![a]).map_or(F::zero(), |(_, x)| x.clone()) };
        sums(&g.support, &coefficient)
    };
    let classes = class_of(s);
    let reps : Vec<usize> = (0..n).filter(|&c| classes[c] == c).collect();
    let indicator = |c : usize| -> Vec<F> { (0..n).map(|a| if classes[a] == c { F::one() } else { F::zero() }).collect() };
    if !pairs {
        let e_x_is_zero = generators.iter().all(|g| generator_sums(g).iter().all(|x| x.is_zero()));
        if e_x_is_zero { reps.iter().map(|&c| indicator(c)).collect() } else { Vec::new() }
    } else {
        // E_X is spanned by (s_C(g), s_C'(g)) and (s_C'(g), s_C(g)), where C
        // runs over the classes of the support of g and C' is the other class
        // (with class sum 0 if the support does not meet it).
        let mut e_x : Vec<Vec<F>> = Vec::new();
        for g in generators {
            let mut sum = generator_sums(g);
            sum.resize(2, F::zero());
            e_x.push(vec![sum[0].clone(), sum[1].clone()]);
            e_x.push(vec![sum[1].clone(), sum[0].clone()]);
        }
        // The conditions: lambda . (s_C1(v), s_C2(v)) = 0 for lambda in the
        // annihilator of E_X, where C1, C2 are the classes of S (s_C2 = 0 if S
        // meets one class only).
        let mut rows = Vec::new();
        for lambda in nullspace(&e_x, 2) {
            let mut row = vec![F::zero(); n];
            for (k, &c) in reps.iter().enumerate() {
                for (a, x) in indicator(c).iter().enumerate() {
                    if !x.is_zero() {
                        row[a] = row[a].add(&lambda[k]);
                    }
                }
            }
            rows.push(row);
        }
        rows
    }
}

/// The intersection of the span of `basis` with the kernel of the `rows`.
fn restrict<F : Field>(basis : &[Vec<F>], rows : &[Vec<F>], width : usize) -> Vec<Vec<F>> {
    if rows.is_empty() {
        return basis.to_vec();
    }
    // The values of the conditions on the basis vectors.
    let matrix : Vec<Vec<F>> = rows.iter().map(|r| basis.iter().map(|b| r.iter().zip(b).fold(F::zero(), |sum, (x, y)| sum.add(&x.mul(y)))).collect()).collect();
    nullspace(&matrix, basis.len()).into_iter().map(|c| (0..width).map(|i| basis.iter().zip(&c).fold(F::zero(), |sum, (b, x)| sum.add(&b[i].mul(x)))).collect()).collect()
}

#[derive(Default, Debug)]
struct Counts {
    instances : usize,
    eq_proper : usize,
    eq_exact : usize,
    eq_counter : usize,
    eq_undecided : usize,
    hat_counter : usize,
}

/// The test of one instance. It returns (W^eq ∩ V_S < Ŵ ∩ V_S, status for W^eq,
/// W ∩ V_S < Ŵ ∩ V_S proved). The status is 0 for exact, 1 for a proved
/// counterexample, 2 for undecided.
fn test<F : Field>(theory : &dyn Theory, g : &Generator<F>, s : &Structure, pairs : bool, rng : &mut Rng) -> (bool, u8, bool) {
    let d = 1;
    let width = s.size();
    let generators = vec![g.clone()];
    let data = local_data(&generators, d, true);
    let hat = local_side(&data, s);
    let eq = restrict(&hat, &class_conditions(&generators, s, pairs), width);
    let eq_span = span(&eq, width);
    let proper = eq.len() < hat.len();
    // Method B: translates in windows.
    let all : Vec<usize> = (0..width).collect();
    let mut certified : Echelon<F> = Echelon::new(width);
    let add = |vectors : Vec<Vec<F>>, certified : &mut Echelon<F>| {
        for v in vectors {
            assert!(eq_span.contains(&v), "a combination of translates is outside W^eq");
            certified.insert(v);
        }
    };
    add(window_trace(s, &all, &generators, d), &mut certified);
    for extra in [2, 4, 6, 8, 10, 12] {
        for attempt in 0..8 {
            if certified.rank() == eq.len() {
                break;
            }
            let (u, s_points) = if attempt % 2 == 0 { random_window(theory, s, extra, rng) } else { sparse_window(theory, s, extra, 6, false, rng) };
            add(window_trace(&u, &s_points, &generators, d), &mut certified);
        }
    }
    if certified.rank() == eq.len() {
        // Then W ∩ V_S = W^eq ∩ V_S, so W ≠ Ŵ is proved if W^eq ∩ V_S < Ŵ ∩ V_S.
        return (proper, 0, proper);
    }
    // Method C: the complete search over the joint types.
    let mut omega : OmegaSpan<F> = OmegaSpan::new(theory, s, d);
    let complete = omega.add_joint_types(&generators, false, None, 2_000_000);
    let basis = omega.basis();
    for v in &basis {
        assert!(eq_span.contains(v), "the bound of Evans is outside W^eq");
    }
    let hat_counter = complete && basis.len() < hat.len();
    if theory.is_ramsey() && basis.len() == eq.len() {
        // For a Ramsey structure the bound of Evans is W ∩ V_S.
        return (proper, 0, proper);
    }
    if complete && basis.len() < eq.len() {
        return (proper, 1, hat_counter);
    }
    (proper, 2, hat_counter)
}

fn run<F : Field>(theory : &dyn Theory, pairs : bool, max_k : usize, max_s : usize, seed : u64) {
    let mut rng = Rng::new(seed);
    let mut counts = Counts::default();
    let mut first_counter : Option<String> = None;
    for k in 1..=max_k {
        for g in all_generators::<F>(theory, 1, k) {
            for size in 1..=max_s {
                for s in types(theory, size) {
                    let (proper, status, hat_counter) = test(theory, &g, &s, pairs, &mut rng);
                    counts.instances += 1;
                    counts.eq_proper += usize::from(proper);
                    counts.hat_counter += usize::from(hat_counter);
                    match status {
                        0 => counts.eq_exact += 1,
                        1 => {
                            counts.eq_counter += 1;
                            if first_counter.is_none() {
                                let edges = |x : &Structure| -> Vec<Vec<usize>> { x.tuples(0).into_iter().filter(|t| t[0] < t[1]).collect() };
                                first_counter = Some(format!("generator on {} points, E = {:?}, coefficients {:?}; S: {} points, E = {:?}", g.support.size(), edges(&g.support), g.coefficients.iter().map(|(a, x)| (points_of(*a), x.to_string())).collect::<Vec<_>>(), s.size(), edges(&s)));
                            }
                        }
                        _ => {
                            counts.eq_undecided += 1;
                            if std::env::var("SHOW_UNDECIDED").is_ok() {
                                let edges = |x : &Structure| -> Vec<Vec<usize>> { x.tuples(0).into_iter().filter(|t| t[0] < t[1]).collect() };
                                println!("undecided: generator E = {:?}, coefficients {:?}; S: {} points, E = {:?}", edges(&g.support), g.coefficients.iter().map(|(a, x)| (points_of(*a), x.to_string())).collect::<Vec<_>>(), s.size(), edges(&s));
                            }
                        }
                    }
                }
            }
        }
    }
    println!("| {} | {} | {} | {} | {} | {} | {} | {} |", theory.name(), F::field_name(), counts.instances, counts.eq_proper, counts.eq_exact, counts.eq_counter, counts.eq_undecided, counts.hat_counter);
    if let Some(text) = first_counter {
        println!("first counterexample to W = W^eq: {text}");
    }
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let max_k : usize = args.get(1).map_or(3, |x| x.parse().unwrap());
    let max_s : usize = args.get(2).map_or(4, |x| x.parse().unwrap());
    // Sanity checks of the two new theories.
    for (theory, name) in [(&FiniteClasses(2) as &dyn Theory, "n = 2"), (&FiniteClasses(3), "n = 3"), (&ConvexClasses, "convex")] {
        let a = check_one_point_amalgamation(theory, 4);
        println!("{name}: hereditary {}, amalgamation {}, strong amalgamation {}", check_hereditary(theory, 6), a.amalgamation, a.strong);
    }
    for k in 1..=5 {
        let counts : Vec<usize> = [&FiniteClasses(2) as &dyn Theory, &FiniteClasses(3), &ConvexClasses, &OrderedEquivalence].iter().map(|t| types(*t, k).len()).collect();
        println!("structures with {k} points (n = 2, n = 3, convex, n = omega): {counts:?}");
    }
    println!();
    println!("| structure | field | instances | W^eq < Ŵ | W = W^eq | W ≠ W^eq | undecided | W ≠ Ŵ proved |");
    println!("|---|---|---|---|---|---|---|---|");
    let width_check = subsets(3, 1).len();
    assert_eq!(width_check, 3);
    run::<F2>(&ConvexClasses, false, max_k, max_s, 1);
    run::<F3>(&ConvexClasses, false, max_k, max_s, 2);
    run::<F2>(&OrderedEquivalence, false, max_k, max_s, 3);
    run::<F3>(&OrderedEquivalence, false, max_k, max_s, 4);
    run::<F2>(&FiniteClasses(3), false, max_k, max_s, 5);
    run::<F3>(&FiniteClasses(3), false, max_k, max_s, 6);
    run::<F2>(&FiniteClasses(2), true, max_k, max_s, 7);
    run::<F3>(&FiniteClasses(2), true, max_k, max_s, 8);
}
