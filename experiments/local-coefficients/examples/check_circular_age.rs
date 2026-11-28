//! Independent checks of counterexample 1 of `proof/04-refutation-nonfree.md`:
//! a circular order C (arity 3) with an independent linear order `<`.
//! The report on these checks is `proof/04-refutation-nonfree-check-1.md`.
//!
//! Usage:
//!   check_circular_age age
//!       the theory `Circular` against a brute-force list of the age
//!   check_circular_age primitive
//!       the invariant equivalence relations on points and on pairs, by a
//!       search that uses neither `src/theory.rs` nor `src/primitive.rs`
//!   check_circular_age compose
//!       the orbitals and the compositions of `src/primitive.rs` against the
//!       brute-force search
//!   check_circular_age cuts
//!       the cuts of all structures with at most 7 points: the function phi
//!       does not depend on the cut
//!   check_circular_age local
//!       the sets E_Q and the local side of the generator of Theorem 5.3
//!   check_circular_age joint
//!       the numbers of joint types of Section 9.2 of the report
//!   check_circular_age all
//!       all of the above
//!
//! The theory `Circular` below is a copy of the theory of
//! `examples/refute_nonfree_cocycle.rs` (lines 45 to 159 of that file). All
//! other code of this file is new. It gives a structure of the age by a
//! *cyclic sequence*: the points 0 < 1 < ... < n - 1 in the order of a cut.

use local_coefficients::field::{Field, F2, F3, F5, Q};
use local_coefficients::linalg::span;
use local_coefficients::local::{local_data, local_side, Generator};
use local_coefficients::primitive::{primitive_on_tuples, Orbitals};
use local_coefficients::structure::{mask_of, points_of, subsets, Structure};
use local_coefficients::theory::{types, Slot, Theory};
use std::collections::{BTreeMap, BTreeSet};

// ---------------------------------------------------------------------------
// Copy of lines 45 to 159 of `examples/refute_nonfree_cocycle.rs`.
// ---------------------------------------------------------------------------

/// The old points of a structure with the new point `p`.
fn old_points(s : &Structure, p : usize) -> Vec<usize> {
    (0..s.size()).filter(|&q| q != p).collect()
}

/// Whether (i, j, k) is a cyclic rotation of an increasing triple.
fn cyclic(i : usize, j : usize, k : usize) -> bool {
    (i < j && j < k) || (j < k && k < i) || (k < i && i < j)
}

/// A generic circular order with an independent generic linear order.
///
/// The age: the finite structures (X, C, <) such that `<` is a linear order
/// on X and C is the circular order of some linear order on X: C(x, y, z)
/// holds if and only if (x, y, z) is a cyclic rotation of an increasing
/// triple of that linear order.
struct Circular;

impl Circular {
    /// The points of `points` in the linear order "C(base, y, z)", where
    /// `base` is the first point of `points` and is the least element.
    /// `None` if this relation is not a linear order.
    fn cut(s : &Structure, points : &[usize]) -> Option<Vec<usize>> {
        let Some((&base, rest)) = points.split_first() else {
            return Some(Vec::new());
        };
        let before = |y : usize, z : usize| s.holds(0, &[base, y, z]);
        for &y in rest {
            for &z in rest {
                if y != z && before(y, z) == before(z, y) {
                    return None;
                }
                for &w in rest {
                    if y != z && z != w && y != w && before(y, z) && before(z, w) && !before(y, w) {
                        return None;
                    }
                }
            }
        }
        let mut sorted = rest.to_vec();
        sorted.sort_by(|&y, &z| if y == z { std::cmp::Ordering::Equal } else if before(y, z) { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater });
        let mut out = vec![base];
        out.extend(sorted);
        Some(out)
    }
}

impl Theory for Circular {
    fn name(&self) -> &'static str {
        "circular order with a linear order"
    }

    fn arities(&self) -> Vec<usize> {
        vec![3]
    }

    /// C is the circular order of a linear order if and only if it is the
    /// circular order of its cut at the point 0 (Lemma 4.3 of the report).
    fn admits(&self, s : &Structure) -> bool {
        let n = s.size();
        let all : Vec<usize> = (0..n).collect();
        let Some(order) = Circular::cut(s, &all) else {
            return false;
        };
        let mut rank = vec![0usize; n];
        for (i, &x) in order.iter().enumerate() {
            rank[x] = i;
        }
        for x in 0..n {
            for y in 0..n {
                for z in 0..n {
                    let expected = x != y && y != z && x != z && cyclic(rank[x], rank[y], rank[z]);
                    if s.holds(0, &[x, y, z]) != expected {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// One slot: the place of the new point in the cyclic sequence of the
    /// old points. With n >= 2 old points there are n places, and they give
    /// n different structures. With fewer old points, C has no tuple.
    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let old = old_points(s, p);
        if old.len() < 2 {
            return vec![];
        }
        let order = Circular::cut(s, &old).expect("the old points are not circularly ordered");
        let mut slot : Slot = Vec::new();
        for place in 1..=order.len() {
            let mut sequence = order.clone();
            sequence.insert(place, p);
            let mut choice = Vec::new();
            for (i, &x) in sequence.iter().enumerate() {
                for (j, &y) in sequence.iter().enumerate() {
                    for (k, &z) in sequence.iter().enumerate() {
                        if (x == p || y == p || z == p) && i != j && j != k && i != k && cyclic(i, j, k) {
                            choice.push((0, vec![x, y, z]));
                        }
                    }
                }
            }
            slot.push(choice);
        }
        vec![slot]
    }

    /// Not known to the author of this file as a published theorem. So the
    /// program uses no Ramsey property for this structure.
    fn is_ramsey(&self) -> bool {
        false
    }
}

// ---------------------------------------------------------------------------
// End of the copy. The age by brute force.
// ---------------------------------------------------------------------------

/// All orders of the numbers 0, ..., k - 1, as sequences.
fn permutations(k : usize) -> Vec<Vec<usize>> {
    let mut out : Vec<Vec<usize>> = vec![Vec::new()];
    for _ in 0..k {
        let mut longer = Vec::new();
        for prefix in &out {
            for x in (0..k).filter(|x| !prefix.contains(x)) {
                let mut next = prefix.clone();
                next.push(x);
                longer.push(next);
            }
        }
        out = longer;
    }
    out
}

/// The cyclic sequences of the numbers 0, ..., n - 1, each one in the
/// rotation that starts with 0.
fn sequences(n : usize) -> Vec<Vec<usize>> {
    permutations(n).into_iter().filter(|p| p.first().is_none_or(|&x| x == 0)).collect()
}

/// The structure ({0, ..., k - 1}; C_L, <), where `<` is the order of the
/// numbers and L is the linear order given by `sequence`. This is
/// Definition 4.1 of the report: C_L(x, y, z) holds if and only if
/// x L y L z or y L z L x or z L x L y.
fn circular_structure(sequence : &[usize]) -> Structure {
    let k = sequence.len();
    let mut rank = vec![0usize; k];
    for (i, &x) in sequence.iter().enumerate() {
        rank[x] = i;
    }
    let chain = |x : usize, y : usize, z : usize| rank[x] < rank[y] && rank[y] < rank[z];
    let mut s = Structure::discrete(&[3], k);
    for x in 0..k {
        for y in 0..k {
            for z in 0..k {
                if chain(x, y, z) || chain(y, z, x) || chain(z, x, y) {
                    s.set(0, &[x, y, z], true);
                }
            }
        }
    }
    s
}

/// The structures of the age with k points: the circular orders of all k!
/// linear orders L on the points 0 < 1 < ... < k - 1.
fn brute_force(k : usize) -> BTreeSet<Structure> {
    permutations(k).iter().map(|p| circular_structure(p)).collect()
}

fn factorial(n : usize) -> usize {
    (1..=n).product()
}

/// Compares the theory `Circular` with the brute-force list, for the
/// structures with at most `max` points.
fn check_age(max : usize) -> bool {
    let mut ok = true;
    let lists : Vec<BTreeSet<Structure>> = (0..=max).map(brute_force).collect();
    println!("the age: the theory `Circular` against the circular orders of all linear orders");
    for k in 0..=max {
        let expected = if k == 0 { 1 } else { factorial(k - 1) };
        let listed = types(&Circular, k);
        let listed_set : BTreeSet<Structure> = listed.iter().cloned().collect();
        let no_duplicate = listed.len() == listed_set.len();
        let equal = listed_set == lists[k];
        let admitted = lists[k].iter().all(|s| Circular.admits(s));
        println!(
            "  {k} points: {} linear orders L, {} structures (expected {expected}); `types` lists {} structures, no duplicate: {no_duplicate}, same set: {equal}; `admits` accepts all: {admitted}",
            factorial(k),
            lists[k].len(),
            listed.len()
        );
        ok &= lists[k].len() == expected && no_duplicate && equal && admitted;
    }
    // The one-point extensions at every position.
    for k in 1..=max {
        let (mut cases, mut good, mut total) = (0, 0, 0);
        for s in &lists[k - 1] {
            for pos in 0..k {
                let rest : Vec<usize> = (0..k).filter(|&q| q != pos).collect();
                let expected : BTreeSet<Structure> = lists[k].iter().filter(|t| t.induced(&rest) == *s).cloned().collect();
                let found = Circular.extensions(s, pos);
                let found_set : BTreeSet<Structure> = found.iter().cloned().collect();
                cases += 1;
                total += found.len();
                if found.len() == found_set.len() && found_set == expected {
                    good += 1;
                }
            }
        }
        println!("  extensions from {} to {k} points: {cases} cases (structure, position of the new point), {total} extensions, equal to the brute-force list in {good} cases", k - 1);
        ok &= cases == good;
    }
    // Substructures: removing a point gives a structure of the list.
    let mut hereditary = true;
    for k in 1..=max {
        for s in &lists[k] {
            for p in 0..k {
                let rest : Vec<usize> = (0..k).filter(|&q| q != p).collect();
                hereditary &= lists[k - 1].contains(&s.induced(&rest));
            }
        }
    }
    println!("  every substructure with one point less is in the list: {hereditary}");
    ok &= hereditary;
    // `admits` rejects every structure that differs from a structure of the
    // list in one tuple.
    for k in 3..=max.min(5) {
        let (mut flips, mut rejected) = (0usize, 0usize);
        for s in &lists[k] {
            for x in 0..k {
                for y in 0..k {
                    for z in 0..k {
                        let mut t = s.clone();
                        t.set(0, &[x, y, z], !s.holds(0, &[x, y, z]));
                        flips += 1;
                        rejected += !Circular.admits(&t) as usize;
                    }
                }
            }
        }
        println!("  {k} points: `admits` rejects {rejected} of {flips} structures that differ from the list in one tuple");
        ok &= flips == rejected;
    }
    // All 2^27 ternary relations on three points, in the order of a Gray code.
    let mut s = Structure::discrete(&[3], 3);
    let (mut accepted, mut wrong) = (0usize, 0usize);
    let steps : u32 = 1 << 27;
    for g in 0..steps {
        let admitted = Circular.admits(&s);
        accepted += admitted as usize;
        wrong += (admitted != lists[3].contains(&s)) as usize;
        if g + 1 < steps {
            let bit = (g + 1).trailing_zeros() as usize;
            let tuple = [bit % 3, (bit / 3) % 3, bit / 9];
            let value = s.holds(0, &tuple);
            s.set(0, &tuple, !value);
        }
    }
    println!("  3 points: of all 2^27 ternary relations, `admits` accepts {accepted}; differences from the list: {wrong}");
    ok &= accepted == 2 && wrong == 0;
    ok
}

// ---------------------------------------------------------------------------
// Orbits of pairs of tuples, by brute force.
// ---------------------------------------------------------------------------

/// The code of the substructure induced on `points` (in increasing order) of
/// the structure with the cyclic sequence `sequence`: the cyclic sequence of
/// the ranks of the points, in the rotation that starts with 0.
///
/// Two structures of the age on the points 0 < ... < r - 1 are equal if and
/// only if their codes are equal: the code is the cut at the least point,
/// and this cut determines the circular order and is determined by it
/// (Lemma 4.3 of the report).
fn induced_code(sequence : &[usize], points : &[usize]) -> Vec<usize> {
    let mut code : Vec<usize> = sequence.iter().filter_map(|x| points.iter().position(|p| p == x)).collect();
    if let Some(start) = code.iter().position(|&r| r == 0) {
        code.rotate_left(start);
    }
    code
}

/// An orbit of pairs (a, c) of increasing m-tuples: the code of the
/// structure on the points of a and c, and the positions of a and of c among
/// these points, as bit masks.
type Key = (Vec<usize>, u32, u32);

fn key(sequence : &[usize], a : u32, c : u32) -> Key {
    let points = points_of(a | c);
    let mark = |set : u32| points.iter().enumerate().filter(|(_, p)| (set >> **p) & 1 == 1).fold(0u32, |m, (i, _)| m | (1 << i));
    (induced_code(sequence, &points), mark(a), mark(c))
}

/// The orbits of pairs of increasing m-tuples (orbitals), and the triples
/// (i, k, l) of orbitals such that some tuples a, b, c have (a, b) in i,
/// (b, c) in k and (a, c) in l.
///
/// Correctness: three m-tuples of the homogeneous structure lie in a set of
/// 3 m points. The structures on 3 m points are the cyclic sequences. So
/// every orbital and every triple occurs in some structure with 3 m points.
struct BruteOrbitals {
    m : usize,
    keys : Vec<Key>,
    index : BTreeMap<Key, usize>,
    converse : Vec<usize>,
    identity : usize,
    triples : BTreeSet<(usize, usize, usize)>,
}

impl BruteOrbitals {
    fn new(m : usize) -> Self {
        let n = 3 * m;
        let sets = subsets(n, m);
        let mut keys : Vec<Key> = Vec::new();
        let mut index : BTreeMap<Key, usize> = BTreeMap::new();
        let mut triples = BTreeSet::new();
        let mut converses : BTreeSet<(usize, usize)> = BTreeSet::new();
        let mut identities : BTreeSet<usize> = BTreeSet::new();
        for sequence in sequences(n) {
            let mut table = vec![vec![0usize; sets.len()]; sets.len()];
            for (i, &a) in sets.iter().enumerate() {
                for (j, &c) in sets.iter().enumerate() {
                    let k = key(&sequence, a, c);
                    let next = keys.len();
                    let id = *index.entry(k.clone()).or_insert(next);
                    if id == next {
                        keys.push(k);
                    }
                    table[i][j] = id;
                }
            }
            for i in 0..sets.len() {
                identities.insert(table[i][i]);
                for j in 0..sets.len() {
                    converses.insert((table[i][j], table[j][i]));
                    for l in 0..sets.len() {
                        triples.insert((table[i][j], table[j][l], table[i][l]));
                    }
                }
            }
        }
        assert_eq!(identities.len(), 1, "the m-tuples are one orbit");
        assert_eq!(converses.len(), keys.len(), "the converse is a function");
        assert!(keys.len() <= 64);
        let mut converse = vec![0usize; keys.len()];
        for (i, k) in converses {
            converse[i] = k;
        }
        BruteOrbitals { m, keys, index, converse, identity : identities.into_iter().next().unwrap(), triples }
    }

    /// The coordinates at which the two tuples of the orbital agree.
    fn agreement(&self, i : usize) -> u32 {
        let (_, a, c) = &self.keys[i];
        let (a, c) = (points_of(*a), points_of(*c));
        (0..self.m).filter(|&t| a[t] == c[t]).fold(0, |mask, t| mask | (1 << t))
    }

    /// The smallest set of orbitals that contains `start` and is an
    /// equivalence relation: it contains the identity, the converse of each
    /// of its orbitals, and l for every triple (i, k, l) with i and k in it.
    fn closure(&self, start : u64) -> u64 {
        let mut relation = start | (1 << self.identity);
        loop {
            let mut next = relation;
            for i in 0..self.keys.len() {
                if (relation >> i) & 1 == 1 {
                    next |= 1 << self.converse[i];
                }
            }
            for &(i, k, l) in &self.triples {
                if (relation >> i) & 1 == 1 && (relation >> k) & 1 == 1 {
                    next |= 1 << l;
                }
            }
            if next == relation {
                return relation;
            }
            relation = next;
        }
    }

    /// All invariant equivalence relations, as sets of orbitals.
    ///
    /// Correctness: let R be an invariant equivalence relation. The search
    /// starts with the equality relation, which is inside R. If a relation R'
    /// of the list is inside R and is not R, take an orbital i of R outside
    /// R'. The search adds the closure of R' and i, which is inside R and
    /// larger than R'. After finitely many steps this gives R.
    fn all_relations(&self) -> Vec<u64> {
        let mut found = vec![self.closure(0)];
        let mut first = 0;
        while first < found.len() {
            let relation = found[first];
            for i in 0..self.keys.len() {
                if (relation >> i) & 1 == 0 {
                    let larger = self.closure(relation | (1 << i));
                    if !found.contains(&larger) {
                        found.push(larger);
                    }
                }
            }
            first += 1;
        }
        found
    }

    /// The set J of the coordinates at which all pairs of the relation
    /// agree, and whether the relation is J-equality.
    fn equality_on_coordinates(&self, relation : u64) -> (u32, bool) {
        let members = |r : u64| (0..self.keys.len()).filter(move |&i| (r >> i) & 1 == 1);
        let common = members(relation).fold((1u32 << self.m) - 1, |mask, i| mask & self.agreement(i));
        let equality = (0..self.keys.len()).filter(|&i| self.agreement(i) & common == common).fold(0u64, |r, i| r | (1 << i));
        (common, relation == equality)
    }
}

/// The value T(x, y, z) = [C(x, y, z)] of the structure with the given
/// cyclic sequence, for x < y < z.
fn value(sequence : &[usize], x : usize, y : usize, z : usize) -> bool {
    assert!(x < y && y < z);
    circular_structure(sequence).holds(0, &[x, y, z])
}

/// Lists all invariant equivalence relations on the increasing m-tuples, for
/// m = 1 and m = 2, and tests the conditions (C1) and (C2) of Lemma 3.4.
fn check_primitive() -> bool {
    let mut ok = true;
    println!("invariant equivalence relations, by a search over all structures with 3 m points");
    for m in 1..=2 {
        let orbitals = BruteOrbitals::new(m);
        let relations = orbitals.all_relations();
        println!("  m = {m}: {} structures with {} points, {} orbitals, {} triples of orbitals, {} invariant equivalence relations", sequences(3 * m).len(), 3 * m, orbitals.keys.len(), orbitals.triples.len(), relations.len());
        for &relation in &relations {
            let (common, equality) = orbitals.equality_on_coordinates(relation);
            let coordinates : Vec<usize> = (0..m).filter(|&t| (common >> t) & 1 == 1).map(|t| t + 1).collect();
            println!("    a relation with {} orbitals; all its pairs agree at the coordinates J = {coordinates:?}; it is J-equality: {equality}", relation.count_ones());
            ok &= equality;
        }
        ok &= relations.len() == 1 << m;
    }
    // (C1): the given points are x' = 0 and {y', z'} = {1, 2}; the new point
    // is w = 3. (C2): the new point is w = 0, and the given points are
    // {x', y'} = {1, 2} and z' = 3.
    let four = sequences(4);
    for (name, old, first, second) in [("(C1)", [0usize, 1, 2], [0usize, 1, 3], [0usize, 2, 3]), ("(C2)", [1, 2, 3], [0, 1, 3], [0, 2, 3])] {
        let mut all = true;
        for given in sequences(3) {
            for t in [false, true] {
                let exists = four.iter().any(|u| induced_code(u, &old) == given && value(u, first[0], first[1], first[2]) == t && value(u, second[0], second[1], second[2]) == t);
                all &= exists;
            }
        }
        println!("  condition {name} of Lemma 3.4, for both structures on the given points and both values of t: a point w exists: {all}");
        ok &= all;
    }
    ok
}

/// The cyclic sequence, in the rotation that starts with 0, of a structure
/// of the age.
fn code_of(u : &Structure) -> Vec<usize> {
    sequences(u.size()).into_iter().find(|s| circular_structure(s) == *u).expect("not a circular order")
}

/// Compares the orbitals, the converses and the compositions of
/// `src/primitive.rs`, for the theory `Circular`, with the brute-force
/// search.
fn check_compose() -> bool {
    let mut ok = true;
    println!("`src/primitive.rs` against the brute-force search");
    for m in 1..=2 {
        let brute = BruteOrbitals::new(m);
        let p = circular_structure(&(0..m).collect::<Vec<usize>>());
        let mut orbitals = Orbitals::new(&Circular, &p);
        let to_brute : Vec<usize> = (0..orbitals.len())
            .map(|i| {
                let (u, first, second) = orbitals.orbital(i);
                brute.index[&(code_of(u), *first, *second)]
            })
            .collect();
        let distinct : BTreeSet<usize> = to_brute.iter().copied().collect();
        let same_orbitals = orbitals.len() == brute.keys.len() && distinct.len() == brute.keys.len();
        let same_identity = to_brute[orbitals.identity()] == brute.identity;
        let same_converse = (0..orbitals.len()).all(|i| to_brute[orbitals.converse(i)] == brute.converse[to_brute[i]]);
        let same_agreement = (0..orbitals.len()).all(|i| orbitals.agreement(i) == brute.agreement(to_brute[i]));
        let (mut pairs, mut equal, mut total) = (0, 0, 0);
        for i in 0..orbitals.len() {
            for k in 0..orbitals.len() {
                let found : BTreeSet<usize> = orbitals.compose(i, k).into_iter().map(|x| to_brute[x]).collect();
                let expected : BTreeSet<usize> = brute.triples.range((to_brute[i], to_brute[k], 0)..=(to_brute[i], to_brute[k], usize::MAX)).map(|t| t.2).collect();
                pairs += 1;
                total += found.len();
                equal += (found == expected) as usize;
            }
        }
        println!("  m = {m}: {} orbitals in both lists: {same_orbitals}; same identity: {same_identity}; same converses: {same_converse}; same coordinates of agreement: {same_agreement}", orbitals.len());
        println!("  m = {m}: compositions: {pairs} pairs of orbitals, {total} results, equal to the brute-force search in {equal} pairs");
        let result = primitive_on_tuples(&Circular, m);
        println!("  m = {m}: `primitive_on_tuples` finds an exotic relation: {}", result.exotic.is_some());
        ok &= same_orbitals && same_identity && same_converse && same_agreement && pairs == equal && result.exotic.is_none();
    }
    ok
}

// ---------------------------------------------------------------------------
// The cuts and the function phi.
// ---------------------------------------------------------------------------

/// For every structure with n points, and for the n cuts of its circular
/// order (the rotations of the cyclic sequence):
///
/// (a) e_L(y, z) - e_L(x, z) + e_L(x, y) = [C(x, y, z)] for all x < y < z,
///     where e_L(x, y) = [x L y] (Lemma 4.2 of the report);
/// (b) for two cuts L and L', the difference e_L - e_L' is h(y) - h(x) for a
///     function h on the points with values -1, 0, 1. Then the sum of
///     v(x, y) (e_L - e_L')(x, y) is the sum of h(p) (c_p(v) - r_p(v)), which
///     is 0 for v in D.
fn check_cuts(n : usize) -> bool {
    let (mut structures, mut identities, mut pairs_of_cuts) = (0usize, 0usize, 0usize);
    let mut ok = true;
    for sequence in sequences(n) {
        structures += 1;
        let c = circular_structure(&sequence);
        let cuts : Vec<Vec<Vec<i64>>> = (0..n)
            .map(|p| {
                let mut cut = sequence.clone();
                cut.rotate_left(sequence.iter().position(|&x| x == p).unwrap());
                assert!(circular_structure(&cut) == c, "a rotation is not a cut");
                let mut rank = vec![0usize; n];
                for (i, &x) in cut.iter().enumerate() {
                    rank[x] = i;
                }
                (0..n).map(|x| (0..n).map(|y| (rank[x] < rank[y]) as i64).collect()).collect()
            })
            .collect();
        for e in &cuts {
            for x in 0..n {
                for y in x + 1..n {
                    for z in y + 1..n {
                        identities += 1;
                        ok &= e[y][z] - e[x][z] + e[x][y] == c.holds(0, &[x, y, z]) as i64;
                    }
                }
            }
        }
        for e in &cuts {
            for e2 in &cuts {
                pairs_of_cuts += 1;
                let h : Vec<i64> = (0..n).map(|y| if y == 0 { 0 } else { e[0][y] - e2[0][y] }).collect();
                ok &= h.iter().all(|&v| (-1..=1).contains(&v));
                for x in 0..n {
                    for y in x + 1..n {
                        ok &= e[x][y] - e2[x][y] == h[y] - h[x];
                    }
                }
            }
        }
    }
    println!("  {n} points: {structures} structures; identity (a) in {identities} cases (cut, triple); identity (b) for {pairs_of_cuts} pairs of cuts; all hold: {ok}");
    ok
}

// ---------------------------------------------------------------------------
// The local side.
// ---------------------------------------------------------------------------

/// The sets E_Q of the subspace generated by g = bd(x', y', z') with
/// C(x', z', y'), and the local side on every structure S with at most `max`
/// points: it must be the space of the vectors on S whose row sum and column
/// sum agree at every point. This space has the dimension
/// binom(n, 2) - (n - 1).
fn check_local<F : Field>(max : usize, print : bool) -> bool {
    let support = circular_structure(&[0, 2, 1]);
    assert!(support.holds(0, &[0, 2, 1]) && !support.holds(0, &[0, 1, 2]));
    let pair = |x : usize, y : usize| mask_of(&[x, y]);
    let g : Generator<F> = Generator::new(&support, &[(pair(1, 2), F::one()), (pair(0, 2), F::from_int(-1)), (pair(0, 1), F::one())]);
    let data = local_data(&[g], 2, true);
    if print {
        let mut orbits : Vec<&Structure> = data.spans.keys().collect();
        orbits.sort();
        for q in orbits {
            let vectors : Vec<Vec<(u32, String)>> = data.spans[q].iter().map(|v| v.iter().map(|(k, x)| (k.iota, format!("{x}"))).collect()).collect();
            println!("    E_Q for the orbit Q of the tuples of length {}: spanned by the vectors (injection as a bit mask, entry) {vectors:?}", q.size());
        }
    }
    let mut ok = true;
    let mut count = 0;
    for n in 0..=max {
        let columns = subsets(n, 2);
        let expected = if n == 0 { 0 } else { columns.len() - (n - 1) };
        for s in brute_force(n) {
            let basis = local_side(&data, &s);
            let balanced = basis.iter().all(|v| {
                (0..n).all(|p| {
                    let mut difference = F::zero();
                    for (a, x) in columns.iter().zip(v) {
                        let points = points_of(*a);
                        if points[0] == p {
                            difference = difference.add(x);
                        }
                        if points[1] == p {
                            difference = difference.sub(x);
                        }
                    }
                    difference.is_zero()
                })
            });
            count += 1;
            ok &= balanced && basis.len() == expected && span(&basis, columns.len()).rank() == expected;
        }
    }
    println!("  {}: the local side is D on all {count} structures S with at most {max} points: {ok}", F::field_name());
    ok
}

// ---------------------------------------------------------------------------
// Numbers of joint types.
// ---------------------------------------------------------------------------

/// The number of triples (U, S', B') such that U is a structure of the age,
/// S' and B' are sets of points of U that cover U, S' induces the structure
/// with the code `s`, and B' induces the structure with a code of
/// `generators` (counted once for each such code).
fn count_joint_types(s : &[usize], generators : &[Vec<usize>]) -> usize {
    let ns = s.len();
    let mut count = 0;
    for g in generators {
        let nb = g.len();
        for j in 0..=nb {
            if nb - j > ns {
                continue;
            }
            let n = ns + j;
            let all : u32 = (1u32 << n) - 1;
            for sequence in sequences(n) {
                for s_set in subsets(n, ns) {
                    if induced_code(&sequence, &points_of(s_set)) != s {
                        continue;
                    }
                    let new = all & !s_set;
                    for b_set in subsets(n, nb) {
                        if b_set & new == new && induced_code(&sequence, &points_of(b_set)) == *g {
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    count
}

fn check_joint() -> bool {
    println!("numbers of joint types, by a search over all structures (Section 9.2 of the report)");
    let boundary = count_joint_types(&[0, 1, 2], &[vec![0, 2, 1]]);
    println!("  S with three points and T = 1, generator with T = 0: {boundary} (the report has 796)");
    let odd = |s : &Vec<usize>| value(s, 0, 1, 2) != value(s, 0, 1, 3);
    let even : Vec<Vec<usize>> = sequences(4).into_iter().filter(|s| !odd(s)).collect();
    let mut ok = boundary == 796 && even.len() == 4;
    for s in sequences(4).into_iter().filter(odd) {
        let squares = count_joint_types(&s, &even);
        println!("  S = odd square with the cyclic sequence {s:?}, generators: the {} even squares: {squares} (the report has 51636)", even.len());
        ok &= squares == 51636;
    }
    ok
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let part = args.get(1).map_or("", |s| s.as_str());
    let all = part == "all";
    let mut known = false;
    let mut ok = true;
    if all || part == "age" {
        known = true;
        ok &= check_age(6);
    }
    if all || part == "primitive" {
        known = true;
        ok &= check_primitive();
    }
    if all || part == "compose" {
        known = true;
        ok &= check_compose();
    }
    if all || part == "cuts" {
        known = true;
        println!("the cuts of a circular order");
        for n in 3..=7 {
            ok &= check_cuts(n);
        }
    }
    if all || part == "local" {
        known = true;
        println!("the sets E_Q and the local side of g = bd(x', y', z') with C(x', z', y')");
        ok &= check_local::<Q>(6, true);
        ok &= check_local::<F2>(6, false);
        ok &= check_local::<F3>(6, false);
        ok &= check_local::<F5>(6, false);
    }
    if all || part == "joint" {
        known = true;
        ok &= check_joint();
    }
    if !known {
        eprintln!("usage: check_circular_age age | primitive | compose | cuts | local | joint | all");
        std::process::exit(2);
    }
    println!("all checks of this run passed: {ok}");
}
