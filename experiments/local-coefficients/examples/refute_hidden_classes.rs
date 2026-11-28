//! Structures with a hidden invariant, for the conjecture on local
//! coefficients. See `proof/04-refutation-hidden.md`.
//!
//! Each structure has a linear order `<` and one more relation. The relation
//! comes from a second, hidden linear order, of which only a reduct is kept.
//!
//! 1. `separation`: the separation relation S (arity 4) of a circular order.
//!    The conclusion of the conjecture fails for d = 2. The structure is
//!    primitive on tuples up to length 2, and not for length 3.
//! 2. `circular`: the circular order C (arity 3). The conclusion fails for
//!    d = 2. This repeats a structure of `refute_nonfree_cocycle.rs` with an
//!    independent implementation.
//! 3. `betweenness`: the betweenness relation B (arity 3) of a linear order.
//!    The structure is not primitive on tuples of length 2, so it is not a
//!    counterexample. The conclusion fails for d = 2.
//! 4. `tree`: a binary tree on the points (a C-relation) for which `<` is a
//!    convex order. The structure is not primitive on tuples of length 2.
//!
//! Usage:
//!   refute_hidden_classes check
//!       the ages (numbers of structures, substructures, amalgamation) and
//!       the test of primitivity for the lengths 1 and 2
//!   refute_hidden_classes primitive THEORY M
//!       the test of primitivity for the length M
//!   refute_hidden_classes squares THEORY
//!       d = 2: the generators are the squares on which the hidden function
//!       vanishes; S is the support of a square on which it does not vanish
//!   refute_hidden_classes pairs
//!       d = 2 for `betweenness`: the generator is a difference of two
//!       disjoint pairs with the same hidden direction
//!   refute_hidden_classes d1 THEORY
//!       d = 1: all single generators with at most 3 points over F_2 and F_3

use local_coefficients::evans::separation;
use local_coefficients::field::{Field, Rng, F2, F3, Q};
use local_coefficients::instance::{all_generators, run, run_instance, Settings, Status};
use local_coefficients::linalg::span;
use local_coefficients::local::{local_data, local_side, Generator, PointSet};
use local_coefficients::primitive::primitive_on_tuples;
use local_coefficients::structure::{mask_of, points_of, subsets, Structure};
use local_coefficients::theory::{check_hereditary, check_one_point_amalgamation, types, Slot, Theory};
use std::time::Instant;

/// The old points of a structure with the new point `p`.
fn old_points(s : &Structure, p : usize) -> Vec<usize> {
    (0..s.size()).filter(|&q| q != p).collect()
}

/// Whether i, j, k are distinct and (i, j, k) is a cyclic rotation of an
/// increasing triple.
fn cyclic(i : usize, j : usize, k : usize) -> bool {
    (i < j && j < k) || (j < k && k < i) || (k < i && i < j)
}

/// Whether the positions i, j, k, l of a cyclic sequence are distinct and
/// {i, j} separates {k, l}: exactly one of k and l is on the way from i to j.
fn separates(i : usize, j : usize, k : usize, l : usize) -> bool {
    i != j && k != l && i != k && i != l && j != k && j != l && (cyclic(i, k, j) != cyclic(i, l, j))
}

/// The position of each point in a sequence of all points.
fn ranks(sequence : &[usize]) -> Vec<usize> {
    let mut rank = vec![0usize; sequence.len()];
    for (i, &x) in sequence.iter().enumerate() {
        rank[x] = i;
    }
    rank
}

// ---------------------------------------------------------------------------
// 1. The separation relation with a linear order.
// ---------------------------------------------------------------------------

/// The age: the finite structures (X, S, <) such that `<` is a linear order
/// on X and S is the separation relation of some circular order on X:
/// S(x, y, z, w) holds if and only if x, y, z, w are distinct and exactly
/// one of z, w is on the way from x to y.
struct Separation;

impl Separation {
    /// A cyclic sequence of `points` whose separation relation can be the
    /// relation of `s`. With at most three points, every sequence is one.
    /// With more points, the first three points are taken in their given
    /// order, and every further point x goes between two cyclic neighbours
    /// u, v such that {u, v} separates x from another point of the sequence.
    /// `None` if the number of such places is not 1.
    fn sequence(s : &Structure, points : &[usize]) -> Option<Vec<usize>> {
        if points.len() <= 3 {
            return Some(points.to_vec());
        }
        let mut sequence : Vec<usize> = points[..3].to_vec();
        for &x in &points[3..] {
            let len = sequence.len();
            let places : Vec<usize> = (0..len).filter(|&i| s.holds(0, &[sequence[i], sequence[(i + 1) % len], x, sequence[(i + 2) % len]])).collect();
            if places.len() != 1 {
                return None;
            }
            sequence.insert(places[0] + 1, x);
        }
        Some(sequence)
    }
}

impl Theory for Separation {
    fn name(&self) -> &'static str {
        "separation relation with a linear order"
    }

    fn arities(&self) -> Vec<usize> {
        vec![4]
    }

    /// If S is the separation relation of a circular order, then `sequence`
    /// finds this circular order or its reverse, and the test below
    /// succeeds. If the test succeeds, then S is the separation relation of
    /// the sequence.
    fn admits(&self, s : &Structure) -> bool {
        let n = s.size();
        let all : Vec<usize> = (0..n).collect();
        let Some(sequence) = Separation::sequence(s, &all) else {
            return false;
        };
        let rank = ranks(&sequence);
        for x in 0..n {
            for y in 0..n {
                for z in 0..n {
                    for w in 0..n {
                        if s.holds(0, &[x, y, z, w]) != separates(rank[x], rank[y], rank[z], rank[w]) {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }

    /// One slot: the place of the new point in the cyclic sequence of the
    /// old points. With n >= 3 old points there are n places, and they give
    /// n different structures: the old points fix the circular order up to
    /// reversal, and S says which two cyclic neighbours separate the new
    /// point from the other old points. With fewer old points, S has no
    /// tuple.
    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let old = old_points(s, p);
        if old.len() < 3 {
            return vec![];
        }
        let order = Separation::sequence(s, &old).expect("the old points have no circular order");
        let mut slot : Slot = Vec::new();
        for place in 1..=order.len() {
            let mut sequence = order.clone();
            sequence.insert(place, p);
            let len = sequence.len();
            let mut choice = Vec::new();
            for i in 0..len {
                for j in 0..len {
                    for k in 0..len {
                        for l in 0..len {
                            let tuple = [sequence[i], sequence[j], sequence[k], sequence[l]];
                            if tuple.contains(&p) && separates(i, j, k, l) {
                                choice.push((0, tuple.to_vec()));
                            }
                        }
                    }
                }
            }
            slot.push(choice);
        }
        vec![slot]
    }

    /// Not a Ramsey structure, by Proposition 9.1 of the report: the space
    /// of the vectors with zero sums in every row and column has an
    /// equivariant subspace of codimension 1.
    fn is_ramsey(&self) -> bool {
        false
    }
}

// ---------------------------------------------------------------------------
// 2. The circular order with a linear order.
// ---------------------------------------------------------------------------

/// The age: the finite structures (X, C, <) such that `<` is a linear order
/// on X and C is the circular order of some linear order on X: C(x, y, z)
/// holds if and only if (x, y, z) is a cyclic rotation of an increasing
/// triple of that linear order.
struct Circular;

impl Circular {
    /// The sequence of `points` that starts with the first point `base` and
    /// puts y at the position 1 + |{z : C(base, z, y)}|. `None` if two
    /// points get the same position.
    fn sequence(s : &Structure, points : &[usize]) -> Option<Vec<usize>> {
        let Some((&base, rest)) = points.split_first() else {
            return Some(Vec::new());
        };
        let mut sequence = vec![usize::MAX; points.len()];
        sequence[0] = base;
        for &y in rest {
            let position = 1 + rest.iter().filter(|&&z| z != y && s.holds(0, &[base, z, y])).count();
            if sequence[position] != usize::MAX {
                return None;
            }
            sequence[position] = y;
        }
        Some(sequence)
    }
}

impl Theory for Circular {
    fn name(&self) -> &'static str {
        "circular order with a linear order"
    }

    fn arities(&self) -> Vec<usize> {
        vec![3]
    }

    /// If C is the circular order of a linear order, then it is the circular
    /// order of the rotation of this linear order that starts with the point
    /// 0, and `sequence` finds this rotation.
    fn admits(&self, s : &Structure) -> bool {
        let n = s.size();
        let all : Vec<usize> = (0..n).collect();
        let Some(sequence) = Circular::sequence(s, &all) else {
            return false;
        };
        let rank = ranks(&sequence);
        for x in 0..n {
            for y in 0..n {
                for z in 0..n {
                    if s.holds(0, &[x, y, z]) != cyclic(rank[x], rank[y], rank[z]) {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// One slot: the place of the new point in the cyclic sequence of the
    /// old points. With n >= 2 old points there are n places, and they give
    /// n different structures.
    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let old = old_points(s, p);
        if old.len() < 2 {
            return vec![];
        }
        let order = Circular::sequence(s, &old).expect("the old points have no circular order");
        let mut slot : Slot = Vec::new();
        for place in 1..=order.len() {
            let mut sequence = order.clone();
            sequence.insert(place, p);
            let len = sequence.len();
            let mut choice = Vec::new();
            for i in 0..len {
                for j in 0..len {
                    for k in 0..len {
                        let tuple = [sequence[i], sequence[j], sequence[k]];
                        if tuple.contains(&p) && cyclic(i, j, k) {
                            choice.push((0, tuple.to_vec()));
                        }
                    }
                }
            }
            slot.push(choice);
        }
        vec![slot]
    }

    /// Not a Ramsey structure, by Proposition 9.1 of the report.
    fn is_ramsey(&self) -> bool {
        false
    }
}

// ---------------------------------------------------------------------------
// 3. The betweenness relation with a linear order.
// ---------------------------------------------------------------------------

/// The age: the finite structures (X, B, <) such that `<` is a linear order
/// on X and B is the betweenness relation of some linear order on X:
/// B(x, y, z) holds if and only if y is strictly between x and z.
struct Betweenness;

impl Betweenness {
    /// A sequence of `points` whose betweenness relation can be the relation
    /// of `s`. The first two points are taken in their given order, and
    /// every further point goes to a place that B allows. `None` if the
    /// number of such places is not 1.
    fn sequence(s : &Structure, points : &[usize]) -> Option<Vec<usize>> {
        if points.len() <= 2 {
            return Some(points.to_vec());
        }
        let mut sequence : Vec<usize> = points[..2].to_vec();
        for &x in &points[2..] {
            let len = sequence.len();
            let mut places : Vec<usize> = Vec::new();
            if s.holds(0, &[x, sequence[0], sequence[1]]) {
                places.push(0);
            }
            for i in 0..len - 1 {
                if s.holds(0, &[sequence[i], x, sequence[i + 1]]) {
                    places.push(i + 1);
                }
            }
            if s.holds(0, &[sequence[len - 2], sequence[len - 1], x]) {
                places.push(len);
            }
            if places.len() != 1 {
                return None;
            }
            sequence.insert(places[0], x);
        }
        Some(sequence)
    }
}

impl Theory for Betweenness {
    fn name(&self) -> &'static str {
        "betweenness relation with a linear order"
    }

    fn arities(&self) -> Vec<usize> {
        vec![3]
    }

    fn admits(&self, s : &Structure) -> bool {
        let n = s.size();
        let all : Vec<usize> = (0..n).collect();
        let Some(sequence) = Betweenness::sequence(s, &all) else {
            return false;
        };
        let rank = ranks(&sequence);
        for x in 0..n {
            for y in 0..n {
                for z in 0..n {
                    let expected = (rank[x] < rank[y] && rank[y] < rank[z]) || (rank[z] < rank[y] && rank[y] < rank[x]);
                    if s.holds(0, &[x, y, z]) != expected {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// One slot: the place of the new point in the sequence of the old
    /// points. With n >= 2 old points there are n + 1 places, and they give
    /// n + 1 different structures.
    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let old = old_points(s, p);
        if old.len() < 2 {
            return vec![];
        }
        let order = Betweenness::sequence(s, &old).expect("the old points have no linear order");
        let mut slot : Slot = Vec::new();
        for place in 0..=order.len() {
            let mut sequence = order.clone();
            sequence.insert(place, p);
            let len = sequence.len();
            let mut choice = Vec::new();
            for i in 0..len {
                for j in i + 1..len {
                    for k in j + 1..len {
                        let (x, y, z) = (sequence[i], sequence[j], sequence[k]);
                        if x == p || y == p || z == p {
                            choice.push((0, vec![x, y, z]));
                            choice.push((0, vec![z, y, x]));
                        }
                    }
                }
            }
            slot.push(choice);
        }
        vec![slot]
    }

    /// Not known to the author of this file as a published theorem.
    fn is_ramsey(&self) -> bool {
        false
    }
}

// ---------------------------------------------------------------------------
// 4. Binary trees with a convex order of the leaves.
// ---------------------------------------------------------------------------

/// The age: the finite structures (X, R, <) for which there is a rooted
/// binary tree with the set of leaves X, drawn in the plane, such that `<`
/// is the order of the leaves from left to right, and R(x, y, z) holds if
/// and only if x < y < z and the meet of x and y is strictly below the meet
/// of y and z (the triple has the shape xy|z). For x < y < z, the other
/// shape is x|yz, since the order is convex.
struct ConvexTree;

impl ConvexTree {
    /// The values (R(w, x, y), R(w, x, z), R(w, y, z), R(x, y, z)) of the
    /// five trees with four leaves w < x < y < z:
    /// (((w x) y) z), ((w (x y)) z), ((w x) (y z)), (w ((x y) z)),
    /// (w (x (y z))).
    const FOUR : [[bool; 4]; 5] = [[true, true, true, true], [false, true, true, true], [true, true, false, false], [false, false, false, true], [false, false, false, false]];
}

impl Theory for ConvexTree {
    fn name(&self) -> &'static str {
        "binary tree with a convex order"
    }

    fn arities(&self) -> Vec<usize> {
        vec![3]
    }

    /// R holds only for increasing triples, and every four points carry one
    /// of the five trees. The command `check` compares the numbers of
    /// structures with the Catalan numbers.
    fn admits(&self, s : &Structure) -> bool {
        let n = s.size();
        for x in 0..n {
            for y in 0..n {
                for z in 0..n {
                    if s.holds(0, &[x, y, z]) && !(x < y && y < z) {
                        return false;
                    }
                }
            }
        }
        for mask in subsets(n, 4) {
            let q = points_of(mask);
            let pattern = [s.holds(0, &[q[0], q[1], q[2]]), s.holds(0, &[q[0], q[1], q[3]]), s.holds(0, &[q[0], q[2], q[3]]), s.holds(0, &[q[1], q[2], q[3]])];
            if !ConvexTree::FOUR.contains(&pattern) {
                return false;
            }
        }
        true
    }

    /// One slot for each pair of old points: the shape of the triple of the
    /// new point and the pair. Most combinations are not in the age, so this
    /// is only for small structures.
    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let old = old_points(s, p);
        let mut slots = Vec::new();
        for (i, &q) in old.iter().enumerate() {
            for &r in &old[..i] {
                let mut triple = vec![p, q, r];
                triple.sort();
                slots.push(vec![vec![], vec![(0, triple)]]);
            }
        }
        slots
    }

    /// Returned as false: the author of this file did not check a published
    /// statement of the Ramsey property for this class.
    fn is_ramsey(&self) -> bool {
        false
    }

    /// The new leaf becomes the sibling of a neighbour q in the order. So a
    /// triple with the new leaf and q has the new leaf and q together, and
    /// every other triple with the new leaf has the shape of the triple
    /// with q in its place.
    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        let mut out = s.with_new_point(pos);
        let n = out.size();
        if n < 3 {
            return Some(out);
        }
        let q = if pos == 0 { 1 } else if pos == n - 1 || rng.coin() { pos - 1 } else { pos + 1 };
        for x in 0..n {
            for y in x + 1..n {
                if x == pos || y == pos {
                    continue;
                }
                let mut triple = vec![pos, x, y];
                triple.sort();
                let value = if x == q || y == q {
                    // The new leaf and q are the two lowest points.
                    let other = if x == q { y } else { x };
                    other > pos.max(q)
                } else {
                    let mut with_q = vec![q, x, y];
                    with_q.sort();
                    out.holds(0, &with_q)
                };
                out.set(0, &triple, value);
            }
        }
        debug_assert!(self.admits(&out));
        Some(out)
    }
}

// ---------------------------------------------------------------------------
// The commands.
// ---------------------------------------------------------------------------

fn by_name(name : &str) -> Option<Box<dyn Theory>> {
    match name {
        "separation" => Some(Box::new(Separation)),
        "circular" => Some(Box::new(Circular)),
        "betweenness" => Some(Box::new(Betweenness)),
        "tree" => Some(Box::new(ConvexTree)),
        _ => None,
    }
}

fn pair(x : usize, y : usize) -> PointSet {
    mask_of(&[x, y])
}

/// A vector with support in `s`, in the coordinates of `subsets(n, 2)`.
fn vector<F : Field>(s : &Structure, entries : &[(usize, usize, i64)]) -> Vec<F> {
    subsets(s.size(), 2).into_iter().map(|a| entries.iter().filter(|(x, y, _)| pair(*x, *y) == a).fold(F::zero(), |sum, (_, _, c)| sum.add(&F::from_int(*c)))).collect()
}

/// The entries of the square (0, 2) - (0, 3) - (1, 2) + (1, 3) on four
/// points 0 < 1 < 2 < 3.
const SQUARE : [(usize, usize, i64); 4] = [(0, 2, 1), (0, 3, -1), (1, 2, -1), (1, 3, 1)];

fn generator<F : Field>(support : &Structure, entries : &[(usize, usize, i64)]) -> Generator<F> {
    let coefficients : Vec<(PointSet, F)> = entries.iter().map(|&(x, y, c)| (pair(x, y), F::from_int(c))).collect();
    Generator::new(support, &coefficients)
}

/// Prints the tests of the age of a theory and the test of primitivity for
/// the lengths 1 and 2.
fn check(theory : &dyn Theory, expected_types : &[usize], base : usize) {
    let counts : Vec<usize> = (0..expected_types.len()).map(|k| types(theory, k).len()).collect();
    println!("{}", theory.name());
    println!("  structures with 0, 1, ... points: {counts:?}; expected {expected_types:?}; equal: {}", counts == expected_types);
    println!("  closed under substructures up to {} points: {}", base + 1, check_hereditary(theory, base + 1));
    let result = check_one_point_amalgamation(theory, base);
    println!("  one-point amalgamation over bases with at most {base} points: amalgamation {}, strong {}", result.amalgamation, result.strong);
    for m in 1..=2 {
        primitive(theory, m);
    }
}

/// Prints the result of the test of primitivity for the length `m`.
fn primitive(theory : &dyn Theory, m : usize) {
    let start = Instant::now();
    let result = primitive_on_tuples(theory, m);
    println!("  {}: primitive on tuples of length {m}: {} ({} orbits, at most {} orbitals, {:.1} s)", theory.name(), result.exotic.is_none(), result.orbits, result.orbitals, start.elapsed().as_secs_f64());
    if let Some((orbit, relation)) = &result.exotic {
        println!("    an invariant equivalence relation that is not equality on coordinates: {} orbitals on the orbit {:?}", relation.len(), orbit);
        for (u, first, second) in relation.iter().take(6) {
            println!("      tuples {:?} and {:?} in {:?}", points_of(*first), points_of(*second), u);
        }
    }
}

/// One instance: the generators, the set S and a vector u with support in S.
/// It prints the dimension of the local side, whether u is on the local
/// side, the result of the program, and whether a separating function for u
/// was found and checked against all translates.
fn instance<F : Field>(theory : &dyn Theory, generators : &[Generator<F>], s : &Structure, u : &[F], label : &str) {
    let start = Instant::now();
    let mut settings = Settings::new(2);
    settings.limit = usize::MAX / 2;
    let data = local_data(generators, 2, true);
    let local = local_side(&data, s);
    let width = subsets(s.size(), 2).len();
    let on_local_side = span(&local, width).contains(u);
    let mut rng = Rng::new(1);
    let report = run_instance(theory, generators, &data, s, &settings, &mut rng);
    let separated = if report.status == Status::Counterexample { format!("{}", separation(theory, generators, s, 2, u).is_some()) } else { "not tested".to_string() };
    println!(
        "  {} | {} | generators {} | S: {} points | dim local side {} | u on local side: {} | dim certified {} | dim omega {:?} | joint types {} | status {:?} | separating function for u found and checked: {} | {:.1} s",
        label,
        F::field_name(),
        generators.len(),
        s.size(),
        report.local,
        on_local_side,
        report.certified,
        report.omega,
        report.joint_types,
        report.status,
        separated,
        start.elapsed().as_secs_f64()
    );
}

/// Whether the hidden function does not vanish on the square on the four
/// points 0 < 1 < 2 < 3 of `s`: the points 0 and 1 separate the points 2
/// and 3 in the circular order.
fn crossing(theory : &dyn Theory, s : &Structure) -> bool {
    if theory.arities() == [4] { s.holds(0, &[0, 1, 2, 3]) } else { s.holds(0, &[0, 1, 2]) != s.holds(0, &[0, 1, 3]) }
}

/// The instances with squares, for `separation` and `circular`.
fn square_instances<F : Field>(theory : &dyn Theory) {
    let four = types(theory, 4);
    let generators : Vec<Generator<F>> = four.iter().filter(|s| !crossing(theory, s)).map(|s| generator(s, &SQUARE)).collect();
    println!("  structures with four points: {}; squares that do not cross: {}; squares that cross: {}", four.len(), generators.len(), four.len() - generators.len());
    for s in &four {
        let u = vector::<F>(s, &SQUARE);
        instance(theory, &generators, s, &u, if crossing(theory, s) { "S = crossing square    " } else { "S = non-crossing square" });
    }
}

/// The instance for `betweenness`: the generators are the vectors
/// (0, 1) - (2, 3) on the structures with four points in which the pairs
/// (0, 1) and (2, 3) have the same direction in the hidden order.
fn pair_instances<F : Field>() {
    let theory = Betweenness;
    let four = types(&theory, 4);
    let same = |s : &Structure| {
        let all : Vec<usize> = (0..4).collect();
        let rank = ranks(&Betweenness::sequence(s, &all).unwrap());
        (rank[0] < rank[1]) == (rank[2] < rank[3])
    };
    let entries = [(0, 1, 1), (2, 3, -1)];
    let generators : Vec<Generator<F>> = four.iter().filter(|s| same(s)).map(|s| generator(s, &entries)).collect();
    println!("  structures with four points: {}; same direction: {}", four.len(), generators.len());
    let mut done = [false, false];
    for s in &four {
        let index = usize::from(same(s));
        if done[index] {
            continue;
        }
        done[index] = true;
        let u = vector::<F>(s, &entries);
        instance(&theory, &generators, s, &u, if same(s) { "S = same direction    " } else { "S = opposite direction" });
    }
}

/// d = 1: all single generators with at most three points, on all test
/// structures with three and four points.
fn dimension_one<F : Field>(theory : &dyn Theory) {
    let mut settings = Settings::new(1);
    settings.limit = 3_000_000;
    for test_size in [3, 4] {
        let tests = types(theory, test_size);
        for k in 1..=3 {
            let sets : Vec<Vec<Generator<F>>> = all_generators::<F>(theory, 1, k).into_iter().map(|g| vec![g]).collect();
            let summary = run(theory, &sets, &tests, &settings, 1);
            println!(
                "  {} | d 1 | {} | {} single generators with {k} points | S: {test_size} points, {} structures | instances {} | proper {} | certificate {} | counterexamples {} | undecided {} | {:.1} s",
                theory.name(),
                F::field_name(),
                sets.len(),
                tests.len(),
                summary.instances,
                summary.proper,
                summary.certificate,
                summary.counterexamples,
                summary.undecided,
                summary.seconds
            );
        }
    }
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("check") => {
            // (k - 1)! / 2 separation relations for k >= 3; (k - 1)! circular
            // orders; k! / 2 betweenness relations for k >= 2; the Catalan
            // numbers for the trees.
            check(&Separation, &[1, 1, 1, 1, 3, 12, 60], 4);
            check(&Circular, &[1, 1, 1, 2, 6, 24, 120], 4);
            check(&Betweenness, &[1, 1, 1, 3, 12, 60], 3);
            check(&ConvexTree, &[1, 1, 1, 2, 5, 14, 42], 4);
        }
        Some("primitive") => {
            let theory = by_name(&args[2]).expect("unknown theory");
            primitive(theory.as_ref(), args[3].parse().expect("the length"));
        }
        Some("squares") => {
            let theory = by_name(&args[2]).expect("unknown theory");
            println!("{}: the generators are the squares that do not cross", theory.name());
            square_instances::<F2>(theory.as_ref());
            square_instances::<F3>(theory.as_ref());
            square_instances::<Q>(theory.as_ref());
        }
        Some("pairs") => {
            println!("{}: the generators are the differences of two disjoint pairs with the same direction", Betweenness.name());
            pair_instances::<F2>();
            pair_instances::<F3>();
            pair_instances::<Q>();
        }
        Some("d1") => {
            let theory = by_name(&args[2]).expect("unknown theory");
            dimension_one::<F2>(theory.as_ref());
            dimension_one::<F3>(theory.as_ref());
        }
        _ => eprintln!("usage: refute_hidden_classes check | primitive THEORY M | squares THEORY | pairs | d1 THEORY"),
    }
}
