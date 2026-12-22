//! Report `proof/14a-acl-theory.md`, Example 4.4 and Theorem 4.1: a test of
//! the construction of Theorem 4.1 (essential algebraicity breaks the local
//! closure of the note) on the ordered grid G2 = Q x Q (rows, columns, the
//! lexicographic order) at level d = 2.
//!
//! Points x1 = (r1, c1), x = (r1, c2), x2 = (r2, c2) with r1 < r2, c1 < c2.
//! Y = {x1, x2} defines x. The generator is y - y' with y = (x1, x2) and
//! y' = (x1, x). Let O be the orbit of y (different rows, increasing
//! columns) and O' the orbit of y' (same row). The map phi : O -> O' sends
//! (p, q) to (p, corner(p, q)), where corner(p, q) is the point in the row of
//! p and the column of q. Theorem 4.1 says:
//!
//!   W = { u - phi_*(u) : u in Lin O } = Ŵ^cl,   and   W ≠ Ŵ.
//!
//! For every test structure S (all isomorphism types with a given number of
//! points), the program computes
//!   - W ∩ V_S by the complete search of the criterion of Evans (exact, since
//!     the age of the grid is a Ramsey class),
//!   - Ŵ ∩ V_S by the local side of the note (`local_side`),
//!   - Ŵ^cl ∩ V_S = W' ∩ V_S from the explicit description of Theorem 4.1 (3):
//!     v vanishes outside O ∪ O', and v(b') + phi_*(v|_O)(b') = 0 for every
//!     b' in O' (also for the b' with a corner outside S),
//! and it checks W ∩ V_S = W' ∩ V_S ⊆ Ŵ ∩ V_S. It counts the S with
//! W ∩ V_S ≠ Ŵ ∩ V_S.
//!
//! Usage: cargo run --release --example acl14a_h9_grid [MAX_TEST_POINTS]

use local_coefficients::evans::OmegaSpan;
use local_coefficients::field::{Field, Rng, F2, F3, F5};
use local_coefficients::linalg::{nullspace, span};
use local_coefficients::local::{local_data, local_side, Generator};
use local_coefficients::structure::{points_of, subsets, Structure};
use local_coefficients::theory::{types, Slot, Theory};

// ---------------------------------------------------------------------------
// The grid (copied from examples/imaginaries_tests.rs, which is not a library)
// ---------------------------------------------------------------------------

fn is_equivalence(s : &Structure, r : usize) -> bool {
    let n = s.size();
    for a in 0..n {
        if s.holds(r, &[a, a]) {
            return false;
        }
        for b in 0..n {
            if s.holds(r, &[a, b]) != s.holds(r, &[b, a]) {
                return false;
            }
            if a == b || !s.holds(r, &[a, b]) {
                continue;
            }
            for c in 0..n {
                if c != a && c != b && s.holds(r, &[b, c]) && !s.holds(r, &[a, c]) {
                    return false;
                }
            }
        }
    }
    true
}

fn is_convex(s : &Structure, r : usize) -> bool {
    let n = s.size();
    for a in 0..n {
        for c in a + 2..n {
            if s.holds(r, &[a, c]) && (a + 1..c).any(|b| !s.holds(r, &[a, b])) {
                return false;
            }
        }
    }
    true
}

fn equivalence_slot(p : usize, q : usize, levels : usize) -> Slot {
    let mut slot : Slot = vec![vec![]];
    for t in (0..levels).rev() {
        let mut choice = Vec::new();
        for r in t..levels {
            choice.push((r, vec![p, q]));
            choice.push((r, vec![q, p]));
        }
        slot.push(choice);
    }
    slot
}

/// The grid Q x Q with the lexicographic order <, relation 0 = "same first
/// coordinate" (rows) and relation 1 = "smaller second coordinate". The
/// columns are the pairs of distinct points with neither relation 1 nor its
/// converse. Aut = Aut(Q, <) x Aut(Q, <).
struct Grid;

impl Grid {
    fn column_levels(s : &Structure) -> Vec<usize> {
        let n = s.size();
        (0..n).map(|a| (0..n).filter(|&b| s.holds(1, &[b, a])).count()).collect()
    }

    fn all_extensions(&self, s : &Structure, pos : usize) -> Vec<Structure> {
        let n = s.size();
        let new = |q : usize| if q >= pos { q + 1 } else { q };
        let mut row_choices : Vec<Option<usize>> = vec![None];
        if pos > 0 {
            row_choices.push(Some(pos - 1));
        }
        if pos < n {
            row_choices.push(Some(pos));
        }
        let levels = Self::column_levels(s);
        let mut distinct : Vec<usize> = levels.clone();
        distinct.sort();
        distinct.dedup();
        let mut out = Vec::new();
        for row in &row_choices {
            for choice in 0..(2 * distinct.len() + 1) {
                let mut c = s.with_new_point(pos);
                if let Some(q) = row {
                    for t in 0..n {
                        if t == *q || s.holds(0, &[t, *q]) {
                            c.set(0, &[pos, new(t)], true);
                            c.set(0, &[new(t), pos], true);
                        }
                    }
                }
                for t in 0..n {
                    let j = distinct.iter().position(|&l| l == levels[t]).unwrap();
                    let ct = 2 * j + 1;
                    if ct < choice {
                        c.set(1, &[new(t), pos], true);
                    } else if ct > choice {
                        c.set(1, &[pos, new(t)], true);
                    }
                }
                if self.admits(&c) && !out.contains(&c) {
                    out.push(c);
                }
            }
        }
        out
    }
}

impl Theory for Grid {
    fn name(&self) -> &'static str {
        "the grid (Q x Q, rows, columns, <_lex)"
    }

    fn arities(&self) -> Vec<usize> {
        vec![2, 2]
    }

    fn admits(&self, s : &Structure) -> bool {
        if !is_equivalence(s, 0) || !is_convex(s, 0) {
            return false;
        }
        let n = s.size();
        for a in 0..n {
            if s.holds(1, &[a, a]) {
                return false;
            }
            for b in 0..n {
                if a == b {
                    continue;
                }
                if s.holds(1, &[a, b]) && s.holds(1, &[b, a]) {
                    return false;
                }
                if s.holds(0, &[a, b]) && a < b && !s.holds(1, &[a, b]) {
                    return false;
                }
                for c in 0..n {
                    if s.holds(1, &[a, b]) && s.holds(1, &[b, c]) && !s.holds(1, &[a, c]) {
                        return false;
                    }
                    let inc = |x : usize, y : usize| !s.holds(1, &[x, y]) && !s.holds(1, &[y, x]);
                    if c != a && c != b && inc(a, b) && inc(b, c) && !inc(a, c) {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        let mut slots : Vec<Slot> = (0..s.size()).filter(|&q| q != p).map(|q| equivalence_slot(p, q, 1)).collect();
        for q in (0..s.size()).filter(|&q| q != p) {
            slots.push(vec![vec![], vec![(1, vec![p, q])], vec![(1, vec![q, p])]]);
        }
        slots
    }

    fn is_ramsey(&self) -> bool {
        true
    }

    fn restricted_extensions(&self, s : &Structure, pos : usize, _first_only : &dyn Fn(&[usize]) -> bool) -> Vec<Structure> {
        self.all_extensions(s, pos)
    }

    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        let all = self.all_extensions(s, pos);
        (!all.is_empty()).then(|| all[rng.below(all.len())].clone())
    }
}

// ---------------------------------------------------------------------------
// The test
// ---------------------------------------------------------------------------

fn same_row(s : &Structure, p : usize, q : usize) -> bool {
    p != q && s.holds(0, &[p, q])
}

fn same_column(s : &Structure, p : usize, q : usize) -> bool {
    p != q && !s.holds(1, &[p, q]) && !s.holds(1, &[q, p])
}

/// (p, q) with p < q lies in O: different rows and col(p) < col(q).
fn in_o(s : &Structure, p : usize, q : usize) -> bool {
    !same_row(s, p, q) && s.holds(1, &[p, q])
}

/// The 2-set of S with points p < q, as an index into `subsets(n, 2)`.
fn index_of(columns : &[u32], p : usize, q : usize) -> usize {
    let mask = (1u32 << p) | (1u32 << q);
    columns.iter().position(|&m| m == mask).unwrap()
}

/// A basis of W' ∩ V_S, from the explicit description of Theorem 4.1 (3).
fn explicit_side<F : Field>(s : &Structure) -> Vec<Vec<F>> {
    let n = s.size();
    let columns = subsets(n, 2);
    let width = columns.len();
    let mut rows : Vec<Vec<F>> = Vec::new();
    // v vanishes outside O ∪ O'.
    for (i, &m) in columns.iter().enumerate() {
        let pq = points_of(m);
        let (p, q) = (pq[0], pq[1]);
        if !in_o(s, p, q) && !same_row(s, p, q) {
            let mut row = vec![F::zero(); width];
            row[i] = F::one();
            rows.push(row);
        }
    }
    // The key of an O-pair (p, q): p and the column of q, given by the
    // smallest point of S in the column of q.
    let column_rep = |q : usize| (0..n).find(|&t| t == q || same_column(s, t, q)).unwrap();
    let mut keys : Vec<(usize, usize)> = Vec::new();
    for p in 0..n {
        for q in p + 1..n {
            if in_o(s, p, q) && !keys.contains(&(p, column_rep(q))) {
                keys.push((p, column_rep(q)));
            }
        }
    }
    // For each image b' = phi(a): v(b') + sum of v(a) over the O-pairs a with
    // phi(a) = b' is 0. If the corner is outside S, v(b') = 0.
    let mut hit : Vec<usize> = Vec::new();
    for &(p, c) in &keys {
        let mut row = vec![F::zero(); width];
        for q in p + 1..n {
            if in_o(s, p, q) && column_rep(q) == c {
                row[index_of(&columns, p, q)] = F::one();
            }
        }
        if let Some(t) = (0..n).find(|&t| same_row(s, t, p) && (t == c || same_column(s, t, c))) {
            let (lo, hi) = if p < t { (p, t) } else { (t, p) };
            let i = index_of(&columns, lo, hi);
            row[i] = row[i].add(&F::one());
            hit.push(i);
        }
        rows.push(row);
    }
    // The O'-pairs that are not an image of an O-pair of S.
    for (i, &m) in columns.iter().enumerate() {
        let pq = points_of(m);
        if same_row(s, pq[0], pq[1]) && !hit.contains(&i) {
            let mut row = vec![F::zero(); width];
            row[i] = F::one();
            rows.push(row);
        }
    }
    if rows.is_empty() {
        return (0..width).map(|i| (0..width).map(|j| if i == j { F::one() } else { F::zero() }).collect()).collect();
    }
    nullspace(&rows, width)
}

fn run<F : Field>(max_points : usize) {
    let grid = Grid;
    let three = types(&grid, 3);
    let x = three
        .iter()
        .find(|s| same_row(s, 0, 1) && !same_row(s, 0, 2) && !same_row(s, 1, 2) && s.holds(1, &[0, 1]) && s.holds(1, &[0, 2]) && same_column(s, 1, 2))
        .expect("the configuration x1 < x < x2");
    // y = {0, 2} = (x1, x2) with coefficient 1, y' = {0, 1} = (x1, x) with -1.
    let g = Generator::new(x, &[(0b101, F::one()), (0b011, F::zero().sub(&F::one()))]);
    let data = local_data(&[g.clone()], 2, true);
    let (mut instances, mut incomplete, mut agree, mut disagree, mut not_in_hat, mut strictly_smaller) = (0, 0, 0, 0, 0, 0);
    let mut example : Option<String> = None;
    for size in 2..=max_points {
        for s in types(&grid, size) {
            instances += 1;
            let width = subsets(size, 2).len();
            let hat = local_side(&data, &s);
            let hat_span = span(&hat, width);
            let explicit = explicit_side::<F>(&s);
            let explicit_span = span(&explicit, width);
            let mut omega : OmegaSpan<F> = OmegaSpan::new(&grid, &s, 2);
            if !omega.add_joint_types(&[g.clone()], false, None, 20_000_000) {
                incomplete += 1;
                continue;
            }
            let w = omega.basis();
            let w_in_explicit = w.iter().all(|v| explicit_span.contains(v));
            if w_in_explicit && w.len() == explicit.len() {
                agree += 1;
            } else {
                disagree += 1;
                println!("disagreement on {s:?}: dim W ∩ V_S = {}, dim explicit = {}, W ⊆ explicit: {w_in_explicit}", w.len(), explicit.len());
            }
            if explicit.iter().any(|v| !hat_span.contains(v)) {
                not_in_hat += 1;
            }
            if w.len() < hat.len() {
                strictly_smaller += 1;
                if example.is_none() {
                    example = Some(format!("S = {s:?}: dim W ∩ V_S = {}, dim Ŵ ∩ V_S = {}", w.len(), hat.len()));
                }
            }
        }
    }
    println!(
        "| {} | {} | {} | {} | {} | {} | {} | {} |",
        F::field_name(),
        max_points,
        instances,
        incomplete,
        agree,
        disagree,
        not_in_hat,
        strictly_smaller
    );
    if let Some(text) = example {
        println!("first S with W ∩ V_S ≠ Ŵ ∩ V_S: {text}");
    }
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let max_points : usize = args.get(1).map_or(4, |x| x.parse().unwrap());
    let grid = Grid;
    for k in 1..=4 {
        println!("isomorphism types of the grid with {k} points: {}", types(&grid, k).len());
    }
    println!("| field | max |S| | instances | search incomplete | W = W' (explicit Ŵ^cl) | W ≠ W' | W' ⊄ Ŵ | W ≠ Ŵ |");
    println!("|---|---|---|---|---|---|---|---|");
    run::<F2>(max_points);
    run::<F3>(max_points);
    run::<F5>(max_points);
}
