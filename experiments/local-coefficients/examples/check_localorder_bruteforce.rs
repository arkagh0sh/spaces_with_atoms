//! Brute-force checks for counterexample 2 of `proof/04-refutation-nonfree.md`:
//! the local order with an independent linear order. The report of these
//! checks is `proof/04-refutation-nonfree-check-2.md`.
//!
//! The program lists the finite local orders by three definitions that do not
//! use the crate: presentations, points on a circle (four different grids),
//! and locally transitive tournaments. It compares the lists with the theory
//! `LocalOrder` of `examples/refute_nonfree_cocycle.rs`. Then it tests, on
//! these lists, the statements that the proofs of the report use. The names
//! "Lemma 3.4", "Lemma 6.1", "Lemma 6.3", "Lemma 6.4", "Theorem 6.6" and
//! "Proposition 8.3" in this file and in its output are statements of
//! `proof/04-refutation-nonfree.md`.
//!
//! Usage:
//!   check_localorder_bruteforce [MAX]
//!       MAX is the largest number of points of the lists: 5 or 6 (default 6).
//!
//! The parts of the output:
//!   A  the lists of local orders, and the theory of the program
//!   B  the normal form (Lemma 6.1) and the circular order (Lemma 6.3)
//!   C  strong amalgamation
//!   D  the hypothesis (H2): Lemma 6.4, and an independent exact test
//!   E  the cocycle T, the coboundaries, the sets E_Q
//!   F  the squares and the hexagon (Proposition 8.3)
//!   G  the local side of the crate for the generators of Theorem 6.6

use local_coefficients::field::{Field, F2, F3, F5, Q};
use local_coefficients::local::{local_data, local_side, Generator, PointSet};
use local_coefficients::primitive::primitive_on_tuples;
use local_coefficients::structure::{mask_of, points_of, subsets, Structure};
use local_coefficients::theory::{check_hereditary, check_one_point_amalgamation, types, Slot, Theory};
use std::collections::{BTreeMap, BTreeSet};

// ---------------------------------------------------------------------------
// A copy of the theory of `examples/refute_nonfree_cocycle.rs`. The functions
// `old_points`, `colour`, `before`, `admits` and `slots` are copied without a
// change. The theory is in an example file, so it cannot be imported.
// ---------------------------------------------------------------------------

/// The old points of a structure with the new point `p`.
fn old_points(s : &Structure, p : usize) -> Vec<usize> {
    (0..s.size()).filter(|&q| q != p).collect()
}

struct LocalOrder;

impl LocalOrder {
    /// The colour of `x` when `base` has the colour 0 and is the first point.
    fn colour(s : &Structure, base : usize, x : usize) -> bool {
        x != base && !s.holds(0, &[base, x])
    }

    /// Whether x is before y in the order `pi` normalised at `base`.
    fn before(s : &Structure, base : usize, x : usize, y : usize) -> bool {
        if LocalOrder::colour(s, base, x) == LocalOrder::colour(s, base, y) { s.holds(0, &[x, y]) } else { s.holds(0, &[y, x]) }
    }
}

impl Theory for LocalOrder {
    fn name(&self) -> &'static str {
        "local order S(2) with a linear order"
    }

    fn arities(&self) -> Vec<usize> {
        vec![2]
    }

    /// A tournament has a pair (pi, c) if and only if the relation `before`
    /// normalised at the point 0 is transitive (Lemma 6.1 of the report).
    fn admits(&self, s : &Structure) -> bool {
        let n = s.size();
        for x in 0..n {
            if s.holds(0, &[x, x]) {
                return false;
            }
            for y in 0..x {
                if s.holds(0, &[x, y]) == s.holds(0, &[y, x]) {
                    return false;
                }
            }
        }
        for x in 0..n {
            for y in 0..n {
                for z in 0..n {
                    if x != y && y != z && x != z && LocalOrder::before(s, 0, x, y) && LocalOrder::before(s, 0, y, z) && !LocalOrder::before(s, 0, x, z) {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// One slot: the colour of the new point and its place in the order
    /// `pi` normalised at the first old point. With n >= 1 old points there
    /// are 2 n choices, and they give 2 n different structures.
    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let old = old_points(s, p);
        let Some(&base) = old.first() else {
            return vec![];
        };
        let mut order = old.clone();
        order.sort_by(|&x, &y| if x == y { std::cmp::Ordering::Equal } else if LocalOrder::before(s, base, x, y) { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater });
        let mut slot : Slot = Vec::new();
        for place in 1..=order.len() {
            for colour in [false, true] {
                let mut choice = Vec::new();
                for (i, &q) in order.iter().enumerate() {
                    let same = LocalOrder::colour(s, base, q) == colour;
                    // The new point is before q in `pi` if and only if i >= place.
                    let forward = if same { i >= place } else { i < place };
                    choice.push((0, if forward { vec![p, q] } else { vec![q, p] }));
                }
                slot.push(choice);
            }
        }
        vec![slot]
    }

    /// Not known to the author of this file as a published theorem. So no
    /// Ramsey property is used.
    fn is_ramsey(&self) -> bool {
        false
    }
}

// ---------------------------------------------------------------------------
// Binary relations on at most 8 points, without the crate.
// ---------------------------------------------------------------------------

/// A binary relation E on the points 0, ..., n - 1, for n <= 8. The bit
/// 8 x + y is set if (x, y) is in E. In an ordered structure, the order `<`
/// is the order of the numbers.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
struct Rel {
    n : usize,
    bits : u64,
}

impl Rel {
    fn empty(n : usize) -> Rel {
        assert!(n <= 8);
        Rel { n, bits : 0 }
    }

    fn arc(&self, x : usize, y : usize) -> bool {
        (self.bits >> (8 * x + y)) & 1 == 1
    }

    fn add(&mut self, x : usize, y : usize) {
        self.bits |= 1u64 << (8 * x + y);
    }

    /// No loop, and exactly one of (x, y), (y, x) for distinct x, y.
    fn is_tournament(&self) -> bool {
        (0..self.n).all(|x| !self.arc(x, x) && (0..x).all(|y| self.arc(x, y) != self.arc(y, x)))
    }

    /// The relation induced on `points`. The point number i of the result is
    /// `points[i]`.
    fn induced(&self, points : &[usize]) -> Rel {
        let mut out = Rel::empty(points.len());
        for (i, &x) in points.iter().enumerate() {
            for (j, &y) in points.iter().enumerate() {
                if self.arc(x, y) {
                    out.add(i, j);
                }
            }
        }
        out
    }

    fn to_structure(self) -> Structure {
        let mut s = Structure::discrete(&[2], self.n);
        for x in 0..self.n {
            for y in 0..self.n {
                if self.arc(x, y) {
                    s.set(0, &[x, y], true);
                }
            }
        }
        s
    }

    fn from_structure(s : &Structure) -> Rel {
        let mut out = Rel::empty(s.size());
        for x in 0..s.size() {
            for y in 0..s.size() {
                if s.holds(0, &[x, y]) {
                    out.add(x, y);
                }
            }
        }
        out
    }

    /// The arcs, as a short text.
    fn arcs(&self) -> String {
        let mut parts = Vec::new();
        for x in 0..self.n {
            for y in 0..self.n {
                if self.arc(x, y) {
                    parts.push(format!("{x}>{y}"));
                }
            }
        }
        parts.join(" ")
    }
}

/// All tournaments on n points.
fn all_tournaments(n : usize) -> Vec<Rel> {
    let pairs : Vec<(usize, usize)> = (0..n).flat_map(|y| (0..y).map(move |x| (x, y))).collect();
    (0u32..(1u32 << pairs.len()))
        .map(|bits| {
            let mut t = Rel::empty(n);
            for (i, &(x, y)) in pairs.iter().enumerate() {
                if (bits >> i) & 1 == 1 {
                    t.add(x, y);
                } else {
                    t.add(y, x);
                }
            }
            t
        })
        .collect()
}

/// All orders of the points 0, ..., n - 1, as lists from the least element.
fn permutations(n : usize) -> Vec<Vec<usize>> {
    fn go(n : usize, current : &mut Vec<usize>, used : &mut Vec<bool>, out : &mut Vec<Vec<usize>>) {
        if current.len() == n {
            out.push(current.clone());
            return;
        }
        for x in 0..n {
            if !used[x] {
                used[x] = true;
                current.push(x);
                go(n, current, used, out);
                current.pop();
                used[x] = false;
            }
        }
    }
    let mut out = Vec::new();
    go(n, &mut Vec::new(), &mut vec![false; n], &mut out);
    out
}

/// Definition 1 (the report): the tournament with the presentation (L, c).
/// `order` lists the points from the least element of L, and the bit x of
/// `colour` is c(x). The rule (R): (x, y) is an arc if and only if either
/// c(x) = c(y) and x L y, or c(x) != c(y) and y L x.
fn presented(order : &[usize], colour : u32) -> Rel {
    let n = order.len();
    let mut rank = vec![0usize; n];
    for (i, &x) in order.iter().enumerate() {
        rank[x] = i;
    }
    let mut t = Rel::empty(n);
    for x in 0..n {
        for y in 0..n {
            if x == y {
                continue;
            }
            let same = (colour >> x) & 1 == (colour >> y) & 1;
            if (same && rank[x] < rank[y]) || (!same && rank[y] < rank[x]) {
                t.add(x, y);
            }
        }
    }
    t
}

/// Definition 2 (the note, entry 8 of Table 1.1): points on a circle. The
/// point x is at the angle `positions[x]` / `modulus` turns. The result is
/// `None` if two points are equal or antipodal. Otherwise (x, y) is an arc
/// if and only if the counterclockwise angle from x to y is less than a half
/// turn.
fn circle(positions : &[usize], modulus : usize) -> Option<Rel> {
    let n = positions.len();
    let mut t = Rel::empty(n);
    for x in 0..n {
        for y in 0..n {
            if x == y {
                continue;
            }
            let turn = (positions[y] + modulus - positions[x]) % modulus;
            if turn == 0 || 2 * turn == modulus {
                return None;
            }
            if 2 * turn < modulus {
                t.add(x, y);
            }
        }
    }
    Some(t)
}

/// All tournaments of n points at the places 0, ..., modulus - 1 of a circle.
/// The point 0 is at the place 0: a rotation of all points does not change
/// the angles between them.
fn circle_tournaments(n : usize, modulus : usize) -> BTreeSet<Rel> {
    let mut out = BTreeSet::new();
    if n == 0 {
        out.insert(Rel::empty(0));
        return out;
    }
    let mut positions = vec![0usize; n];
    loop {
        if let Some(t) = circle(&positions, modulus) {
            out.insert(t);
        }
        // The next vector of places of the points 1, ..., n - 1.
        let mut i = 1;
        loop {
            if i == n {
                return out;
            }
            positions[i] += 1;
            if positions[i] < modulus {
                break;
            }
            positions[i] = 0;
            i += 1;
        }
    }
}

/// Definition 3 (Cameron; Lachlan): for every point v, the points with an arc
/// from v contain no cycle of three arcs, and the points with an arc to v
/// contain no cycle of three arcs.
fn locally_transitive(t : &Rel) -> bool {
    let n = t.n;
    for v in 0..n {
        for out in [true, false] {
            let side : Vec<usize> = (0..n).filter(|&x| x != v && t.arc(v, x) == out).collect();
            for &a in &side {
                for &b in &side {
                    for &c in &side {
                        if a != b && b != c && a != c && t.arc(a, b) && t.arc(b, c) && t.arc(c, a) {
                            return false;
                        }
                    }
                }
            }
        }
    }
    true
}

fn factorial(n : usize) -> usize {
    (1..=n).product()
}

/// The subsets of {0, ..., n - 1} with k elements, as lists in increasing
/// order.
fn subsets_of(n : usize, k : usize) -> Vec<Vec<usize>> {
    (0u32..(1u32 << n)).filter(|m| m.count_ones() as usize == k).map(|m| (0..n).filter(|&i| (m >> i) & 1 == 1).collect()).collect()
}

// ---------------------------------------------------------------------------
// The cocycle T and the normal form.
// ---------------------------------------------------------------------------

/// T(x, y, z) for x < y < z: 1 if at least two of (x, y), (y, z), (z, x) are
/// arcs, and 0 otherwise.
fn t_value(u : &Rel, x : usize, y : usize, z : usize) -> i64 {
    assert!(x < y && y < z);
    let count = u.arc(x, y) as i64 + u.arc(y, z) as i64 + u.arc(z, x) as i64;
    (count >= 2) as i64
}

/// The relation C_E for three distinct points, in any order.
fn majority(u : &Rel, x : usize, y : usize, z : usize) -> bool {
    (u.arc(x, y) as u32 + u.arc(y, z) as u32 + u.arc(z, x) as u32) >= 2
}

/// The order L° of a presentation: first the points of colour 0, then the
/// points of colour 1, with the order L inside each colour. The result is the
/// rank of each point in L°.
fn straightened(order : &[usize], colour : u32) -> Vec<usize> {
    let mut list : Vec<usize> = order.iter().copied().filter(|&x| (colour >> x) & 1 == 0).collect();
    list.extend(order.iter().copied().filter(|&x| (colour >> x) & 1 == 1));
    let mut rank = vec![0usize; order.len()];
    for (i, &x) in list.iter().enumerate() {
        rank[x] = i;
    }
    rank
}

/// The circular order of a linear order, given by ranks.
fn cyclic(rank : &[usize], x : usize, y : usize, z : usize) -> bool {
    let (i, j, k) = (rank[x], rank[y], rank[z]);
    (i < j && j < k) || (j < k && k < i) || (k < i && i < j)
}

// ---------------------------------------------------------------------------
// The orbits of pairs of tuples (orbitals), without the crate.
// ---------------------------------------------------------------------------

/// The structure on the points of two tuples, and the two tuples as sets of
/// points of this structure (bit masks).
type Key = (Rel, u32, u32);

fn key(u : &Rel, a : u32, b : u32) -> Key {
    let points : Vec<usize> = (0..u.n).filter(|&p| ((a | b) >> p) & 1 == 1).collect();
    let mark = |set : u32| points.iter().enumerate().filter(|(_, p)| (set >> **p) & 1 == 1).fold(0u32, |mask, (i, _)| mask | (1 << i));
    (u.induced(&points), mark(a), mark(b))
}

/// The orbitals of one orbit O of increasing tuples of length m, and the
/// composition of orbitals. Everything is computed from the list of all
/// ordered structures with at most 3 m points.
struct Orbitals {
    m : usize,
    keys : Vec<Key>,
    index : BTreeMap<Key, usize>,
    composition : BTreeMap<(usize, usize), BTreeSet<usize>>,
}

impl Orbitals {
    /// `lists[n]` is the list of all ordered structures of the age with n
    /// points. `orbit` is the structure of a tuple of O.
    ///
    /// Correctness: let a, b, c be tuples of O in the homogeneous structure.
    /// The structure on the points of a, b and c is in the age and has at
    /// most 3 m points. Conversely every structure of the age embeds. So the
    /// orbital of (a, c) is in the composition of the orbitals of (a, b) and
    /// (b, c) if and only if the three orbitals arise from some structure U
    /// of the lists and tuples a, b, c of O that cover U.
    fn new(lists : &[BTreeSet<Rel>], orbit : &Rel) -> Orbitals {
        let m = orbit.n;
        let mut out = Orbitals { m, keys : Vec::new(), index : BTreeMap::new(), composition : BTreeMap::new() };
        for n in m..=3 * m {
            let full : u32 = (1u32 << n) - 1;
            for u in &lists[n] {
                let tuples : Vec<u32> = subsets_of(n, m).into_iter().filter(|points| u.induced(points) == *orbit).map(|points| points.iter().fold(0u32, |mask, &p| mask | (1 << p))).collect();
                for &a in &tuples {
                    for &b in &tuples {
                        for &c in &tuples {
                            if a | b | c != full {
                                continue;
                            }
                            let i = out.id(key(u, a, b));
                            let k = out.id(key(u, b, c));
                            let x = out.id(key(u, a, c));
                            out.composition.entry((i, k)).or_default().insert(x);
                        }
                    }
                }
            }
        }
        out
    }

    fn id(&mut self, key : Key) -> usize {
        if let Some(&i) = self.index.get(&key) {
            return i;
        }
        let i = self.keys.len();
        self.index.insert(key, i);
        self.keys.push(key);
        i
    }

    fn len(&self) -> usize {
        self.keys.len()
    }

    fn identity(&self) -> usize {
        let found : Vec<usize> = (0..self.len()).filter(|&i| self.keys[i].1 == self.keys[i].2).collect();
        assert_eq!(found.len(), 1, "exactly one orbital is the identity");
        found[0]
    }

    fn converse(&self, i : usize) -> usize {
        let (u, a, b) = self.keys[i];
        self.index[&(u, b, a)]
    }

    /// The coordinates at which the two tuples of the orbital agree.
    fn agreement(&self, i : usize) -> u32 {
        let (u, a, b) = self.keys[i];
        let first : Vec<usize> = (0..u.n).filter(|&p| (a >> p) & 1 == 1).collect();
        let second : Vec<usize> = (0..u.n).filter(|&p| (b >> p) & 1 == 1).collect();
        (0..self.m).filter(|&t| first[t] == second[t]).fold(0u32, |mask, t| mask | (1 << t))
    }

    /// The smallest invariant equivalence relation that contains the given
    /// orbitals.
    fn closure(&self, generators : &BTreeSet<usize>) -> BTreeSet<usize> {
        let mut relation = generators.clone();
        relation.insert(self.identity());
        for &g in generators {
            relation.insert(self.converse(g));
        }
        loop {
            let snapshot : Vec<usize> = relation.iter().copied().collect();
            let mut changed = false;
            for &i in &snapshot {
                for &k in &snapshot {
                    if let Some(results) = self.composition.get(&(i, k)) {
                        for &x in results {
                            changed |= relation.insert(x);
                            changed |= relation.insert(self.converse(x));
                        }
                    }
                }
            }
            if !changed {
                return relation;
            }
        }
    }

    /// The set J such that the relation is J-equality, if there is one.
    fn equality_set(&self, relation : &BTreeSet<usize>) -> Option<u32> {
        let common = relation.iter().fold((1u32 << self.m) - 1, |mask, &i| mask & self.agreement(i));
        let expected : BTreeSet<usize> = (0..self.len()).filter(|&i| self.agreement(i) & common == common).collect();
        (*relation == expected).then_some(common)
    }

    /// All invariant equivalence relations: the relations generated by one
    /// orbital, and their joins.
    fn all_relations(&self) -> Vec<BTreeSet<usize>> {
        let mut relations : Vec<BTreeSet<usize>> = Vec::new();
        for i in 0..self.len() {
            let relation = self.closure(&BTreeSet::from([i]));
            if !relations.contains(&relation) {
                relations.push(relation);
            }
        }
        let mut first = 0;
        while first < relations.len() {
            for second in 0..first {
                let union : BTreeSet<usize> = relations[first].union(&relations[second]).copied().collect();
                let join = self.closure(&union);
                if !relations.contains(&join) {
                    relations.push(join);
                }
            }
            first += 1;
        }
        relations
    }
}

fn set_name(mask : u32, m : usize) -> String {
    let items : Vec<String> = (0..m).filter(|&t| (mask >> t) & 1 == 1).map(|t| format!("{}", t + 1)).collect();
    format!("{{{}}}", items.join(", "))
}

/// Prints all invariant equivalence relations on an orbit. The result is
/// whether each one is J-equality.
fn report_relations(lists : &[BTreeSet<Rel>], orbit : &Rel, label : &str) -> bool {
    let orbitals = Orbitals::new(lists, orbit);
    let relations = orbitals.all_relations();
    let mut all_equalities = true;
    let mut names = Vec::new();
    for relation in &relations {
        match orbitals.equality_set(relation) {
            Some(j) => names.push(format!("J = {} ({} orbitals)", set_name(j, orbit.n), relation.len())),
            None => {
                all_equalities = false;
                names.push(format!("NOT J-equality ({} orbitals)", relation.len()));
            }
        }
    }
    println!("  orbit {label}: {} orbitals; invariant equivalence relations: {}; all are J-equality: {all_equalities}", orbitals.len(), names.join("; "));
    all_equalities
}

// ---------------------------------------------------------------------------
// Integer linear algebra for the sets E_Q.
// ---------------------------------------------------------------------------

fn gcd(a : i64, b : i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn determinant(matrix : &[Vec<i64>]) -> i64 {
    let n = matrix.len();
    if n == 0 {
        return 1;
    }
    let mut sum = 0;
    for (j, &entry) in matrix[0].iter().enumerate() {
        if entry == 0 {
            continue;
        }
        let minor : Vec<Vec<i64>> = matrix[1..].iter().map(|row| row.iter().enumerate().filter(|(k, _)| *k != j).map(|(_, &x)| x).collect()).collect();
        sum += if j % 2 == 0 { entry * determinant(&minor) } else { -entry * determinant(&minor) };
    }
    sum
}

/// The greatest common divisor of all minors of size k (0 if all vanish).
/// If it is 1, the rows span a space of dimension at least k over every
/// field.
fn gcd_of_minors(rows : &[Vec<i64>], k : usize) -> i64 {
    let columns = rows.first().map_or(0, |r| r.len());
    let mut g = 0;
    for row_set in subsets_of(rows.len(), k) {
        for column_set in subsets_of(columns, k) {
            let minor : Vec<Vec<i64>> = row_set.iter().map(|&i| column_set.iter().map(|&j| rows[i][j]).collect()).collect();
            g = gcd(g, determinant(&minor));
        }
    }
    g
}

/// The coefficients of bd(0, 1, 2) = (1, 2) - (0, 2) + (0, 1).
const BOUNDARY : [(usize, usize, i64); 3] = [(1, 2, 1), (0, 2, -1), (0, 1, 1)];

/// The local coefficient at the point b of a vector on the ordered structure
/// u, in the coordinates (r^+, c^+, r^-, c^-).
fn local_at_point(u : &Rel, vector : &[(usize, usize, i64)], b : usize) -> Vec<i64> {
    let mut out = vec![0i64; 4];
    for &(x, y, value) in vector {
        assert!(x < y);
        let minus = if u.arc(x, y) { 0 } else { 2 };
        if x == b {
            out[minus] += value;
        }
        if y == b {
            out[minus + 1] += value;
        }
    }
    out
}

/// The local coefficient at the empty tuple: (sum over O_+, sum over O_-).
fn local_at_empty(u : &Rel, vector : &[(usize, usize, i64)]) -> Vec<i64> {
    let mut out = vec![0i64; 2];
    for &(x, y, value) in vector {
        out[if u.arc(x, y) { 0 } else { 1 }] += value;
    }
    out
}

/// The local side of the crate (the vectors with support in S whose local
/// coefficients are in the sets E_Q), for the subspace generated by the
/// vectors bd(x, y, z) with T(x, y, z) = 0, and for every structure S with at
/// most `max` points. The result is the list of the dimensions for
/// 0, 1, ... points, if the local side is always the set of the vectors with
/// support in S whose row sum and column sum agree at every point (this set
/// has the dimension (n - 1)(n - 2) / 2 for n >= 1 points), and `None`
/// otherwise.
fn local_closure_dimensions<F : Field>(max : usize) -> Option<Vec<usize>> {
    let generators : Vec<Generator<F>> = types(&LocalOrder, 3)
        .iter()
        .filter(|s| t_value(&Rel::from_structure(s), 0, 1, 2) == 0)
        .map(|s| {
            let coefficients : Vec<(PointSet, F)> = BOUNDARY.iter().map(|&(x, y, value)| (mask_of(&[x, y]), F::from_int(value))).collect();
            Generator::new(s, &coefficients)
        })
        .collect();
    let data = local_data(&generators, 2, true);
    let mut dimensions = Vec::new();
    for n in 0..=max {
        let pairs : Vec<Vec<usize>> = subsets(n, 2).into_iter().map(points_of).collect();
        let expected = if n >= 1 { (n - 1) * (n - 2) / 2 } else { 0 };
        for s in types(&LocalOrder, n) {
            let basis = local_side(&data, &s);
            if basis.len() != expected {
                return None;
            }
            for v in &basis {
                for b in 0..n {
                    // The row sum minus the column sum at the point b.
                    let mut difference = F::zero();
                    for (pair, value) in pairs.iter().zip(v) {
                        if pair[0] == b {
                            difference = difference.add(value);
                        }
                        if pair[1] == b {
                            difference = difference.sub(value);
                        }
                    }
                    if !difference.is_zero() {
                        return None;
                    }
                }
            }
        }
        dimensions.push(expected);
    }
    Some(dimensions)
}

fn main() {
    let max : usize = std::env::args().nth(1).map_or(6, |x| x.parse().expect("MAX must be 5 or 6"));
    assert!(max == 5 || max == 6, "MAX must be 5 or 6");
    let mut ok = true;
    let mut check = |condition : bool, text : &str| {
        if !condition {
            println!("  FAILED: {text}");
        }
        ok &= condition;
    };

    // ----- A. The lists ----------------------------------------------------
    println!("A. Local orders with at most {max} points, by three definitions (six lists)");
    let mut lists : Vec<BTreeSet<Rel>> = Vec::new();
    for n in 0..=max {
        let tournaments = all_tournaments(n);
        let orders = permutations(n);
        // Definition 1: the presentations.
        let mut by_presentation : BTreeSet<Rel> = BTreeSet::new();
        for order in &orders {
            for colour in 0u32..(1u32 << n) {
                by_presentation.insert(presented(order, colour));
            }
        }
        // Definition 2: a circle with an odd number of places (no two places
        // are antipodal), and a circle with an even number of places.
        let odd_small = circle_tournaments(n, 2 * n + 1);
        let odd_large = circle_tournaments(n, 4 * n + 3);
        let even_small = circle_tournaments(n, (2 * n).max(2));
        let even_large = circle_tournaments(n, (4 * n).max(2));
        // Definition 3: locally transitive tournaments.
        let local : BTreeSet<Rel> = tournaments.iter().copied().filter(locally_transitive).collect();
        let expected = if n == 0 { 1 } else { factorial(n - 1) << (n - 1) };
        let equal = by_presentation == odd_small && by_presentation == odd_large && by_presentation == even_small && by_presentation == even_large && by_presentation == local;
        println!(
            "  {n} points: {} tournaments; presentations {}; circle with {}, {}, {}, {} places: {}, {}, {}, {}; locally transitive {}; (n-1)! 2^(n-1) = {expected}; all lists equal: {equal}",
            tournaments.len(),
            by_presentation.len(),
            2 * n + 1,
            4 * n + 3,
            (2 * n).max(2),
            (4 * n).max(2),
            odd_small.len(),
            odd_large.len(),
            even_small.len(),
            even_large.len(),
            local.len()
        );
        check(equal && by_presentation.len() == expected, "the lists of local orders differ");
        check(by_presentation.iter().all(|t| t.is_tournament()), "a presentation gives no tournament");
        lists.push(by_presentation);
    }

    println!("A. The theory `LocalOrder` of the program against the lists");
    for n in 0..=max {
        // `admits` on all tournaments; for n <= 4 on all binary relations.
        let mut wrong = 0usize;
        let mut tested = 0usize;
        if n <= 4 {
            for bits in 0u64..(1u64 << (n * n)) {
                let mut t = Rel::empty(n);
                for x in 0..n {
                    for y in 0..n {
                        if (bits >> (n * x + y)) & 1 == 1 {
                            t.add(x, y);
                        }
                    }
                }
                tested += 1;
                if LocalOrder.admits(&t.to_structure()) != lists[n].contains(&t) {
                    wrong += 1;
                }
            }
        } else {
            for t in all_tournaments(n) {
                tested += 1;
                if LocalOrder.admits(&t.to_structure()) != lists[n].contains(&t) {
                    wrong += 1;
                }
            }
        }
        let listed = types(&LocalOrder, n);
        let as_set : BTreeSet<Rel> = listed.iter().map(Rel::from_structure).collect();
        let types_equal = as_set == lists[n] && listed.len() == lists[n].len();
        println!(
            "  {n} points: `admits` tested on {tested} {}: {wrong} wrong answers; `types` gives {} structures, {} distinct; equal to the list: {types_equal}",
            if n <= 4 { "binary relations" } else { "tournaments" },
            listed.len(),
            as_set.len()
        );
        check(wrong == 0 && types_equal, "the theory of the program differs from the list");
    }
    // `extensions` (that is, `slots` and `admits`) for a new point at every
    // position: the result must be the list of all structures with one more
    // point that induce the old structure on the old points, each one once.
    for n in 0..max {
        let mut expected : BTreeMap<(Rel, usize), BTreeSet<Rel>> = BTreeMap::new();
        for u in &lists[n + 1] {
            for pos in 0..=n {
                let rest : Vec<usize> = (0..=n).filter(|&q| q != pos).collect();
                expected.entry((u.induced(&rest), pos)).or_default().insert(*u);
            }
        }
        let (mut equal, mut cases) = (true, 0usize);
        let mut sizes : BTreeSet<usize> = BTreeSet::new();
        for s in &lists[n] {
            for pos in 0..=n {
                let found = LocalOrder.extensions(&s.to_structure(), pos);
                let as_set : BTreeSet<Rel> = found.iter().map(Rel::from_structure).collect();
                equal &= found.len() == as_set.len() && expected.get(&(*s, pos)) == Some(&as_set);
                sizes.insert(found.len());
                cases += 1;
            }
        }
        println!("  {n} points: `extensions` at every position, {cases} cases: equal to the list and without repetition: {equal}; numbers of extensions: {sizes:?}");
        check(equal, "`extensions` differs from the list");
    }
    let hereditary = check_hereditary(&LocalOrder, max);
    let amalgamation = check_one_point_amalgamation(&LocalOrder, max - 2);
    println!("  crate: closed under substructures up to {max} points: {hereditary}; one-point amalgamation over bases with at most {} points: amalgamation {}, strong {}", max - 2, amalgamation.amalgamation, amalgamation.strong);
    check(hereditary && amalgamation.amalgamation && amalgamation.strong, "the tests of the crate fail");

    // ----- B. Normal form and circular order -------------------------------
    println!("B. Lemma 6.1 (normal form) and Lemma 6.3 (C_E is the circular order of L°), on all presentations");
    for n in 1..=max {
        // The number of presentations of each local order, and the number of
        // presentations with a given least element p and c(p) = 0.
        let mut total : BTreeMap<Rel, usize> = BTreeMap::new();
        let mut normal : BTreeMap<(Rel, usize), usize> = BTreeMap::new();
        let (mut colour_rule, mut circular) = (true, true);
        for order in permutations(n) {
            for colour in 0u32..(1u32 << n) {
                let t = presented(&order, colour);
                *total.entry(t).or_default() += 1;
                let p = order[0];
                if (colour >> p) & 1 == 0 {
                    *normal.entry((t, p)).or_default() += 1;
                    colour_rule &= (0..n).filter(|&x| x != p).all(|x| ((colour >> x) & 1 == 0) == t.arc(p, x));
                }
                let rank = straightened(&order, colour);
                for x in 0..n {
                    for y in 0..n {
                        for z in 0..n {
                            if x != y && y != z && x != z {
                                circular &= majority(&t, x, y, z) == cyclic(&rank, x, y, z);
                            }
                        }
                    }
                }
            }
        }
        let unique = lists[n].iter().all(|t| (0..n).all(|p| normal.get(&(*t, p)) == Some(&1)));
        let counts : BTreeSet<usize> = total.values().copied().collect();
        println!("  {n} points: each local order and each point p have exactly one presentation with p least and c(p) = 0: {unique}; in it c(x) = 0 iff (p, x) is an arc: {colour_rule}; numbers of presentations of one local order: {counts:?}; C_E = C_(L°) for all presentations: {circular}");
        check(unique && colour_rule && circular && counts == BTreeSet::from([2 * n]), "Lemma 6.1 or Lemma 6.3 fails");
    }

    // ----- C. Strong amalgamation ------------------------------------------
    println!("C. Strong amalgamation of local orders: B_0 = first n0 points, B_1 = B_0 + n1 points, B_2 = B_0 + n2 points");
    println!("   (pairs = pairs (B_1, B_2) of local orders that agree on B_0; solved = pairs with a local order on the union that induces both)");
    let mut lines = Vec::new();
    for n in 2..=max {
        for n0 in 0..=n - 2 {
            for n1 in 1..=(n - n0) / 2 {
                let n2 = n - n0 - n1;
                let part1 : Vec<usize> = (0..n0 + n1).collect();
                let part2 : Vec<usize> = (0..n0).chain(n0 + n1..n).collect();
                let base : Vec<usize> = (0..n0).collect();
                let mut solved : BTreeMap<(Rel, Rel), usize> = BTreeMap::new();
                for t in &lists[n] {
                    *solved.entry((t.induced(&part1), t.induced(&part2))).or_default() += 1;
                }
                let inside = solved.keys().all(|(t1, t2)| lists[n0 + n1].contains(t1) && lists[n0 + n2].contains(t2) && t1.induced(&base) == t2.induced(&base));
                let mut first : BTreeMap<Rel, usize> = BTreeMap::new();
                for t in &lists[n0 + n1] {
                    *first.entry(t.induced(&base)).or_default() += 1;
                }
                let mut second : BTreeMap<Rel, usize> = BTreeMap::new();
                for t in &lists[n0 + n2] {
                    *second.entry(t.induced(&base)).or_default() += 1;
                }
                let pairs : usize = first.iter().map(|(b, count)| count * second.get(b).copied().unwrap_or(0)).sum();
                let fewest = solved.values().copied().min().unwrap_or(0);
                let most = solved.values().copied().max().unwrap_or(0);
                lines.push(format!("({n0},{n1},{n2}): pairs {pairs}, solved {}, amalgams per pair {fewest} to {most}", solved.len()));
                check(inside && pairs == solved.len(), "an amalgamation problem has no solution");
            }
        }
    }
    for chunk in lines.chunks(3) {
        println!("  {}", chunk.join(" | "));
    }
    // Linear orders: every two linear orders that agree on the common part
    // have a common extension (Lemma 3.1).
    let mut orders_ok = true;
    for n in 2..=max {
        for n0 in 0..=n - 2 {
            for n1 in 1..=(n - n0) / 2 {
                let n2 = n - n0 - n1;
                let part1 : Vec<usize> = (0..n0 + n1).collect();
                let part2 : Vec<usize> = (0..n0).chain(n0 + n1..n).collect();
                let restrict = |order : &[usize], part : &[usize]| -> Vec<usize> { order.iter().filter_map(|x| part.iter().position(|q| q == x)).collect() };
                let solved : BTreeSet<(Vec<usize>, Vec<usize>)> = permutations(n).iter().map(|order| (restrict(order, &part1), restrict(order, &part2))).collect();
                let base : Vec<usize> = (0..n0).collect();
                let mut pairs = 0usize;
                let seconds = permutations(n0 + n2);
                for o1 in permutations(n0 + n1) {
                    let b1 = restrict(&o1, &base);
                    pairs += seconds.iter().filter(|o2| restrict(o2, &base) == b1).count();
                }
                orders_ok &= pairs == solved.len();
            }
        }
    }
    println!("  linear orders: every amalgamation problem with at most {max} points has a solution on the union: {orders_ok}");
    check(orders_ok, "linear orders");

    // ----- D. The hypothesis (H2) ------------------------------------------
    // An ordered structure is a local order on 0 < 1 < ... < n - 1. The pair
    // (x, y) with x < y is in O_+ if (x, y) is an arc, and in O_- otherwise.
    println!("D. (H2), length 1, as in the proof of Lemma 6.4: for x < y and an orbit O, a point w > y with (x, w), (y, w) in O");
    for plus in [true, false] {
        for g in &lists[2] {
            let witnesses = lists[3].iter().filter(|u| u.induced(&[0, 1]) == *g && u.arc(0, 2) == plus && u.arc(1, 2) == plus).count();
            println!("  O = O_{}, structure on x < y: [{}]: {} structures with such a point w", if plus { "+" } else { "-" }, g.arcs(), witnesses);
            check(witnesses >= 1, "length 1");
        }
    }
    println!("D. (H2), length 2: the conditions (C1) and (C2) of Lemma 3.4, on all structures with 4 points");
    for plus in [true, false] {
        let name = if plus { "O_+" } else { "O_-" };
        // (C1): the model triple x < y < z has (x, y), (x, z) in O. The given
        // points are x' = 0 and y', z' = 1, 2. The point w = 3 is above them.
        let models : Vec<Rel> = lists[3].iter().copied().filter(|m| m.arc(0, 1) == plus && m.arc(0, 2) == plus).collect();
        let mut fewest = usize::MAX;
        let mut cases = 0;
        for model in &models {
            for given in &models {
                let witnesses = lists[4].iter().filter(|u| u.induced(&[0, 1, 2]) == *given && u.induced(&[0, 1, 3]) == *model && u.induced(&[0, 2, 3]) == *model).count();
                fewest = fewest.min(witnesses);
                cases += 1;
            }
        }
        println!("  (C1) for {name}: {} model triples, {cases} cases, at least {fewest} points w in each case", models.len());
        check(fewest >= 1 && models.len() == 2, "(C1)");
        // (C2): the model triple x < y < z has (x, z), (y, z) in O. The given
        // points are x', y' = 1, 2 and z' = 3. The point w = 0 is below them.
        let models : Vec<Rel> = lists[3].iter().copied().filter(|m| m.arc(0, 2) == plus && m.arc(1, 2) == plus).collect();
        let mut fewest = usize::MAX;
        let mut cases = 0;
        for model in &models {
            for given in &models {
                let witnesses = lists[4].iter().filter(|u| u.induced(&[1, 2, 3]) == *given && u.induced(&[0, 1, 3]) == *model && u.induced(&[0, 2, 3]) == *model).count();
                fewest = fewest.min(witnesses);
                cases += 1;
            }
        }
        println!("  (C2) for {name}: {} model triples, {cases} cases, at least {fewest} points w in each case", models.len());
        check(fewest >= 1 && models.len() == 2, "(C2)");
    }
    println!("D. (H2): all invariant equivalence relations, by composition of orbitals (needs structures with at most 3 m points)");
    let point = Rel::empty(1);
    check(report_relations(&lists, &point, "of points (m = 1)"), "length 1");
    if max >= 6 {
        let mut plus = Rel::empty(2);
        plus.add(0, 1);
        let mut minus = Rel::empty(2);
        minus.add(1, 0);
        check(report_relations(&lists, &plus, "O_+ (m = 2)"), "length 2, O_+");
        check(report_relations(&lists, &minus, "O_- (m = 2)"), "length 2, O_-");
    } else {
        println!("  (m = 2 needs MAX = 6)");
    }
    for m in 1..=2 {
        let result = primitive_on_tuples(&LocalOrder, m);
        println!("  crate, `primitive_on_tuples` with m = {m}: primitive {} ({} orbits, at most {} orbitals)", result.exotic.is_none(), result.orbits, result.orbitals);
        check(result.exotic.is_none(), "the test of the crate");
    }

    // ----- E. The cocycle --------------------------------------------------
    println!("E. The structures on x < y < z (points 0, 1, 2): arcs, T, and delta e for e = alpha on O_+, beta on O_-");
    let mut equations : BTreeMap<Rel, (i64, i64, i64)> = BTreeMap::new();
    for u in &lists[3] {
        let (mut alpha, mut beta) = (0i64, 0i64);
        for &(x, y, value) in &BOUNDARY {
            if u.arc(x, y) {
                alpha += value;
            } else {
                beta += value;
            }
        }
        let t = t_value(u, 0, 1, 2);
        equations.insert(*u, (alpha, beta, t));
        println!("  [{}]: T = {t}; delta e = {alpha} alpha + {beta} beta", u.arcs());
    }
    let transitive = presented(&[0, 1, 2], 0);
    let reversed = presented(&[2, 1, 0], 0);
    let cycle = presented(&[0, 2, 1], 0b100);
    let (e1, e2, e3) = (equations[&transitive], equations[&reversed], equations[&cycle]);
    let combination = (e3.0 - 2 * e1.0 + e2.0, e3.1 - 2 * e1.1 + e2.1, e3.2 - 2 * e1.2 + e2.2);
    println!("  equation of [{}] minus 2 times equation of [{}] plus equation of [{}]: {} alpha + {} beta = {}", cycle.arcs(), transitive.arcs(), reversed.arcs(), combination.0, combination.1, combination.2);
    check(combination == (0, 0, -1), "the system T = delta e should be inconsistent over every field");
    let mut cocycle = true;
    let mut quadruples = 0usize;
    for n in 4..=max {
        for u in &lists[n] {
            for q in subsets_of(n, 4) {
                let (x, y, z, w) = (q[0], q[1], q[2], q[3]);
                quadruples += 1;
                cocycle &= t_value(u, y, z, w) - t_value(u, x, z, w) + t_value(u, x, y, w) - t_value(u, x, y, z) == 0;
            }
        }
    }
    println!("  cocycle equation over the integers, on all {quadruples} quadruples of all structures with 4 to {max} points: {cocycle}");
    check(cocycle, "T is not a cocycle");
    // T = delta s for s(x, y) = [x L° y], for every presentation.
    let mut coboundary = true;
    for n in 3..=max {
        for order in permutations(n) {
            for colour in 0u32..(1u32 << n) {
                let u = presented(&order, colour);
                let rank = straightened(&order, colour);
                let s = |x : usize, y : usize| (rank[x] < rank[y]) as i64;
                for q in subsets_of(n, 3) {
                    let (x, y, z) = (q[0], q[1], q[2]);
                    coboundary &= t_value(&u, x, y, z) == s(y, z) - s(x, z) + s(x, y);
                }
            }
        }
    }
    println!("  T(x, y, z) = s(y, z) - s(x, z) + s(x, y) with s(x, y) = [x L° y], for all presentations with 3 to {max} points: {coboundary}");
    check(coboundary, "T is not delta s");

    println!("E. The sets E_Q of W, from the vectors bd(x, y, z) with T(x, y, z) = 0 (they are in W)");
    let mut at_points : Vec<Vec<i64>> = Vec::new();
    let mut at_empty : Vec<Vec<i64>> = Vec::new();
    let (mut plus_one, mut minus_one) = (false, false);
    for u in lists[3].iter().filter(|u| t_value(u, 0, 1, 2) == 0) {
        let rows : Vec<Vec<i64>> = (0..3).map(|b| local_at_point(u, &BOUNDARY, b)).collect();
        let empty = local_at_empty(u, &BOUNDARY);
        println!("  [{}]: (r+, c+, r-, c-) at x, y, z: {:?}, {:?}, {:?}; (sum on O_+, sum on O_-): {:?}", u.arcs(), rows[0], rows[1], rows[2], empty);
        for &(x, y, value) in &BOUNDARY {
            if value.abs() == 1 {
                if u.arc(x, y) {
                    plus_one = true;
                } else {
                    minus_one = true;
                }
            }
        }
        at_points.extend(rows);
        at_empty.push(empty);
    }
    let balanced = at_points.iter().all(|r| r[0] + r[2] == r[1] + r[3]);
    let (g3, g4, g2) = (gcd_of_minors(&at_points, 3), gcd_of_minors(&at_points, 4), gcd_of_minors(&at_empty, 2));
    println!("  m = 2: a coefficient 1 or -1 at a pair of O_+: {plus_one}; at a pair of O_-: {minus_one}");
    println!("  m = 1: all vectors satisfy r+ + r- = c+ + c-: {balanced}; gcd of the minors of size 3: {g3}; of size 4: {g4}");
    println!("  m = 0: gcd of the minors of size 2: {g2}");
    check(plus_one && minus_one && balanced && g3 == 1 && g4 == 0 && g2 == 1, "the sets E_Q");
    for u in lists[3].iter().filter(|u| t_value(u, 0, 1, 2) == 1) {
        let rows : Vec<Vec<i64>> = (0..3).map(|b| local_at_point(u, &BOUNDARY, b)).collect();
        check(rows.iter().all(|r| r[0] + r[2] == r[1] + r[3]), "a boundary is not in D");
    }

    // ----- F. Squares and the hexagon --------------------------------------
    println!("F. Squares with support in O_+ and the hexagon of Proposition 8.3");
    let squares : Vec<Rel> = lists[4].iter().copied().filter(|u| u.arc(0, 2) && u.arc(0, 3) && u.arc(1, 2) && u.arc(1, 3)).collect();
    let values : Vec<i64> = squares.iter().map(|u| t_value(u, 0, 1, 3) - t_value(u, 0, 1, 2)).collect();
    println!("  structures on a < a' < b < b' with arcs from a, a' to b, b': {}; phi_T of the square = T(a, a', b') - T(a, a', b): {values:?}", squares.len());
    check(squares.len() == 4 && values.iter().all(|&v| v == 0), "squares");
    // The points a1, a2, a3, b1, b2, b3 are 0, ..., 5. The order L is
    // a1, b3, a3, b2, a2, b1, and a3, b2 have the colour 1.
    let (order, colour) = ([0usize, 5, 2, 4, 1, 3], 0b010100u32);
    let hexagon = presented(&order, colour);
    let by_angles = circle(&[0, 160, 320, 170, 330, 130], 360).expect("no two points are equal or antipodal");
    println!("  the hexagon structure: [{}]; equal to the tournament of the angles 0, 160, 320, 170, 330, 130: {}", hexagon.arcs(), hexagon == by_angles);
    check(hexagon == by_angles, "the two descriptions of the hexagon differ");
    let edges : [(usize, usize, i64); 6] = [(0, 3, 1), (1, 3, -1), (1, 4, 1), (2, 4, -1), (2, 5, 1), (0, 5, -1)];
    let forward = edges.iter().all(|&(x, y, _)| hexagon.arc(x, y));
    let zero_sums = (0..6).all(|b| local_at_point(&hexagon, &edges, b) == vec![0, 0, 0, 0]);
    println!("  the six pairs of h are in O_+: {forward}; all row sums and column sums of h are 0: {zero_sums}");
    check(forward && zero_sums, "the hexagon is not balanced in O_+");
    let triples = [(0usize, 1usize, 3usize), (1, 2, 4), (0, 2, 5), (0, 1, 2)];
    let t : Vec<i64> = triples.iter().map(|&(x, y, z)| t_value(&hexagon, x, y, z)).collect();
    println!("  T(a1, a2, b1), T(a2, a3, b2), T(a1, a3, b3), T(a1, a2, a3) = {t:?}; phi_T(h) = -T - T + T + T = {}", -t[0] - t[1] + t[2] + t[3]);
    check(-t[0] - t[1] + t[2] + t[3] == -1, "phi_T(h)");
    // phi_T(h) by the definition, with an apex p below the six points: all
    // ways to add a least point p.
    let mut seven : BTreeSet<Rel> = BTreeSet::new();
    for order in permutations(7) {
        for colour in 0u32..(1u32 << 7) {
            let u = presented(&order, colour);
            if u.induced(&[1, 2, 3, 4, 5, 6]) == hexagon {
                seven.insert(u);
            }
        }
    }
    let by_apex : BTreeSet<i64> = seven.iter().map(|u| edges.iter().map(|&(x, y, value)| value * t_value(u, 0, x + 1, y + 1)).sum()).collect();
    println!("  structures with 7 points that add a least point p to the hexagon structure: {}; values of the sum of h(x, y) T(p, x, y): {by_apex:?}", seven.len());
    check(seven.len() == 12 && by_apex == BTreeSet::from([-1]), "phi_T(h) by the apex formula");
    let rank = straightened(&order, colour);
    let by_cut : i64 = edges.iter().map(|&(x, y, value)| value * (rank[x] < rank[y]) as i64).sum();
    println!("  the sum of h(x, y) [x L° y]: {by_cut}");
    check(by_cut == -1, "phi_T(h) by a cut");

    // ----- G. The local side of the crate ----------------------------------
    println!("G. The local side of the crate for the generators bd(x, y, z) with T = 0, on all structures S with at most {max} points");
    let results = [("F_2", local_closure_dimensions::<F2>(max)), ("F_3", local_closure_dimensions::<F3>(max)), ("F_5", local_closure_dimensions::<F5>(max)), ("Q", local_closure_dimensions::<Q>(max))];
    for (name, result) in results {
        println!("  {name}: the local side is the set of the vectors on S with equal row sum and column sum at every point: {}; dimensions for 0, 1, ... points: {:?}", result.is_some(), result.clone().unwrap_or_default());
        check(result.is_some(), "the local side is not D");
    }

    println!("{}", if ok { "ALL CHECKS PASSED" } else { "SOME CHECK FAILED" });
    if !ok {
        std::process::exit(1);
    }
}
