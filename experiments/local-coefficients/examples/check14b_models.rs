//! Independent checks of the theories of `acl14b_closed.rs`
//! (referee report `proof/14b-acl-computations-check.md`).
//!
//! The theories and the closure code of `acl14b_closed.rs` (its lines 63 to
//! 1401) are copied below without change, so that this program can call
//! them. The new part (after the copied block) builds each structure from an
//! explicit finite model (a finite grid, a finite complete binary tree, a
//! finite product with a chain), lists the substructures with n elements in
//! the encoding of `acl14b_closed.rs`, and compares:
//!
//! 1. the set of these structures with `types(theory, n)` (the age);
//! 2. for every structure s with n − 1 points and every position, the
//!    extensions of s at that position with the structures of the model;
//! 3. the closure `Closer::closure` and `Closer::dcl_in` with the closure in
//!    the model (rows × columns for the grids, the meet-closure for the tree,
//!    the union of the blocks for the chain products, the set itself for CE).
//!
//! Usage: check14b_models THEORY NMAX NCLOSURE
//! (THEORY: paired, paired2, triples, pairedgraph, grid2, grid3, tree, ce).

#![allow(dead_code)]
use local_coefficients::field::{Fp, Rng};
use local_coefficients::structure::{for_each_tuple, mask_of, points_of, subsets, Structure};
use local_coefficients::theories::{Ord, OrderedGraph, PairedOrder};
use local_coefficients::theory::{types, Slot, Theory};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Mutex;

// ===========================================================================
// BEGIN of the block copied without change from acl14b_closed.rs (lines 63 to 1401)
// ===========================================================================
type F5 = Fp<5>;

// ---------------------------------------------------------------------------
// Generic helpers for theories
// ---------------------------------------------------------------------------

/// One slot for each relation and each tuple that contains the new point p:
/// the tuple is in the relation or not. Every structure on the points of s
/// that extends the old points arises from exactly one choice in each slot.
fn all_tuple_slots(arities : &[usize], s : &Structure, p : usize) -> Vec<Slot> {
    let n = s.size();
    let mut slots = Vec::new();
    for (r, &a) in arities.iter().enumerate() {
        for_each_tuple(n, a, |t| {
            if t.contains(&p) {
                slots.push(vec![vec![], vec![(r, t.to_vec())]]);
            }
        });
    }
    slots
}

/// The extensions of `s` by a new point at `pos`, by a brute force over all
/// tuples that contain the new point, filtered by `admits`.
fn brute_extensions(theory : &dyn Theory, s : &Structure, pos : usize) -> Vec<Structure> {
    let base = s.with_new_point(pos);
    let slots = all_tuple_slots(&theory.arities(), &base, pos);
    let k = slots.len();
    assert!(k <= 26, "too many tuples for the brute force");
    let mut out = Vec::new();
    for bits in 0u64..(1u64 << k) {
        let mut c = base.clone();
        for (i, slot) in slots.iter().enumerate() {
            if (bits >> i) & 1 == 1 {
                for (r, t) in &slot[1] {
                    c.set(*r, t, true);
                }
            }
        }
        if theory.admits(&c) {
            out.push(c);
        }
    }
    out
}

/// Ranks of keys: equal keys get equal ranks, and smaller keys smaller ranks.
fn ranks(keys : &[usize]) -> Vec<usize> {
    let mut distinct : Vec<usize> = keys.to_vec();
    distinct.sort();
    distinct.dedup();
    keys.iter().map(|k| distinct.binary_search(k).unwrap()).collect()
}

fn distinct_entries(v : &[usize]) -> bool {
    (0..v.len()).all(|i| (i + 1..v.len()).all(|j| v[i] != v[j]))
}

// ---------------------------------------------------------------------------
// Theory 1: the lexicographic product of a base structure with a finite chain
// ---------------------------------------------------------------------------

/// The lexicographic product B × {0, …, m − 1} of a base structure B (whose
/// relations hold only on tuples of distinct points) with a chain of m
/// points. The order is lexicographic. Relations: P_0, …, P_{m−2} (unary,
/// relations 0..m−1: the point has this index; the last index has no
/// predicate), E (relation m − 1: two distinct points of one block), and the
/// relations of B lifted (relation k + m holds on a tuple of points with
/// pairwise distinct blocks if relation k of B holds on the blocks).
///
/// Aut(B × m) = Aut(B), acting on the blocks. The structure is homogeneous if
/// B is (a partial isomorphism induces a partial isomorphism of B on the
/// blocks, since it preserves E, the indices and the lifted relations), and
/// its age is a Ramsey class if the age of B is (Kechris, Pestov and
/// Todorcevic, Theorem 4.8, twice: the automorphism groups are isomorphic as
/// topological groups). For B = Ord and m = 2 this is `paired`; for m = 3
/// it is Q × {0, 1, 2} with the triples.
struct ChainProduct {
    base : Box<dyn Theory>,
    m : usize,
    name : &'static str,
}

impl ChainProduct {
    fn new(base : Box<dyn Theory>, m : usize, name : &'static str) -> Self {
        assert!(m >= 2);
        ChainProduct { base, m, name }
    }

    fn e(&self) -> usize {
        self.m - 1
    }

    /// The quotient structure on the blocks, the block of each point and the
    /// index of each point. `None` if the unary predicates are inconsistent.
    fn decode(&self, s : &Structure) -> Option<(Structure, Vec<usize>, Vec<usize>)> {
        let n = s.size();
        let m = self.m;
        let mut index = vec![0usize; n];
        for t in 0..n {
            let preds : Vec<usize> = (0..m - 1).filter(|&i| s.holds(i, &[t])).collect();
            index[t] = match preds.len() {
                0 => m - 1,
                1 => preds[0],
                _ => return None,
            };
        }
        let mut block = vec![0usize; n];
        let mut count = 0;
        let mut start = 0;
        for t in 0..n {
            if t == 0 || !s.holds(self.e(), &[start, t]) {
                start = t;
                count += 1;
            }
            block[t] = count - 1;
        }
        let reps : Vec<usize> = (0..count).map(|v| block.iter().position(|&b| b == v).unwrap()).collect();
        let arities = self.base.arities();
        let mut q = Structure::discrete(&arities, count);
        for (k, &ar) in arities.iter().enumerate() {
            for_each_tuple(count, ar, |t| {
                if distinct_entries(t) {
                    let image : Vec<usize> = t.iter().map(|&v| reps[v]).collect();
                    if s.holds(k + m, &image) {
                        q.set(k, t, true);
                    }
                }
            });
        }
        Some((q, block, index))
    }

    fn encode(&self, q : &Structure, block : &[usize], index : &[usize]) -> Structure {
        let n = block.len();
        let m = self.m;
        let mut c = Structure::discrete(&self.arities(), n);
        for t in 0..n {
            if index[t] < m - 1 {
                c.set(index[t], &[t], true);
            }
            for u in 0..n {
                if t != u && block[t] == block[u] {
                    c.set(self.e(), &[t, u], true);
                }
            }
        }
        for (k, &ar) in self.base.arities().iter().enumerate() {
            for_each_tuple(n, ar, |t| {
                let blocks : Vec<usize> = t.iter().map(|&x| block[x]).collect();
                if distinct_entries(&blocks) && q.holds(k, &blocks) {
                    c.set(k + m, t, true);
                }
            });
        }
        c
    }

    fn all_extensions(&self, s : &Structure, pos : usize) -> Vec<Structure> {
        let (q, block, index) = self.decode(s).expect("a structure of the age");
        let n = s.size();
        let blocks = q.size();
        let mut start = vec![n; blocks + 1];
        for v in (0..blocks).rev() {
            start[v] = block.iter().position(|&b| b == v).unwrap();
        }
        let mut out = Vec::new();
        // The new point joins a block with an unused index.
        for v in 0..blocks {
            let used : Vec<usize> = (0..n).filter(|&t| block[t] == v).map(|t| index[t]).collect();
            for i in 0..self.m {
                if used.contains(&i) {
                    continue;
                }
                let p = start[v] + used.iter().filter(|&&j| j < i).count();
                if p != pos {
                    continue;
                }
                let mut nb = block.clone();
                nb.insert(pos, v);
                let mut ni = index.clone();
                ni.insert(pos, i);
                out.push(self.encode(&q, &nb, &ni));
            }
        }
        // The new point forms a new block, between two blocks.
        for qp in 0..=blocks {
            if start[qp] != pos {
                continue;
            }
            for e in self.base.extensions(&q, qp) {
                for i in 0..self.m {
                    let mut nb : Vec<usize> = block.iter().map(|&v| if v >= qp { v + 1 } else { v }).collect();
                    nb.insert(pos, qp);
                    let mut ni = index.clone();
                    ni.insert(pos, i);
                    out.push(self.encode(&e, &nb, &ni));
                }
            }
        }
        out
    }
}

impl Theory for ChainProduct {
    fn name(&self) -> &'static str {
        self.name
    }

    fn arities(&self) -> Vec<usize> {
        let mut a = vec![1; self.m - 1];
        a.push(2);
        a.extend(self.base.arities());
        a
    }

    fn admits(&self, s : &Structure) -> bool {
        let Some((q, block, index)) = self.decode(s) else {
            return false;
        };
        let n = s.size();
        if (1..n).any(|t| block[t] == block[t - 1] && index[t] <= index[t - 1]) {
            return false;
        }
        self.base.admits(&q) && self.encode(&q, &block, &index) == *s
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        all_tuple_slots(&self.arities(), s, p)
    }

    fn is_ramsey(&self) -> bool {
        self.base.is_ramsey()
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
// Theory 2: the ordered grid G2 of (H7)
// ---------------------------------------------------------------------------

/// The ordered grid G2 = (Q × Q; same row, same column, row order, column
/// order, lexicographic order). Relation 0: same row (distinct points);
/// relation 1: same column; relation 2: row(a) < row(b); relation 3:
/// col(a) < col(b). The order `<` of the points is lexicographic.
///
/// Aut(G2) is the set of the maps (r, s) ↦ (f(r), g(s)) with f, g in
/// Aut(Q, <): an automorphism permutes the rows and the columns, preserves
/// their orders, and a point is the only point in its row and its column. A
/// partial isomorphism between finite substructures induces increasing
/// partial maps on the rows and on the columns, which extend to f and g; so
/// G2 is homogeneous. Aut(Q, <) × Aut(Q, <) is extremely amenable ([KPT],
/// Theorem 6.5 and Lemma 6.7 (iii)), so the age of G2 is a Ramsey class
/// ([KPT], Theorem 4.8).
struct Grid2;

impl Grid2 {
    fn encode(rows : &[usize], cols : &[usize]) -> Structure {
        let n = rows.len();
        let mut c = Structure::discrete(&[2, 2, 2, 2], n);
        for a in 0..n {
            for b in 0..n {
                if a == b {
                    continue;
                }
                if rows[a] == rows[b] {
                    c.set(0, &[a, b], true);
                }
                if cols[a] == cols[b] {
                    c.set(1, &[a, b], true);
                }
                if rows[a] < rows[b] {
                    c.set(2, &[a, b], true);
                }
                if cols[a] < cols[b] {
                    c.set(3, &[a, b], true);
                }
            }
        }
        c
    }

    /// The row and column levels of the points.
    fn decode(s : &Structure) -> (Vec<usize>, Vec<usize>) {
        let n = s.size();
        let rk : Vec<usize> = (0..n).map(|a| (0..n).filter(|&b| s.holds(2, &[b, a])).count()).collect();
        let ck : Vec<usize> = (0..n).map(|a| (0..n).filter(|&b| s.holds(3, &[b, a])).count()).collect();
        (ranks(&rk), ranks(&ck))
    }

    /// The points are in strictly increasing lexicographic order.
    fn valid(rows : &[usize], cols : &[usize]) -> bool {
        (1..rows.len()).all(|t| (rows[t - 1], cols[t - 1]) < (rows[t], cols[t]))
    }

    fn all_extensions(&self, s : &Structure, pos : usize) -> Vec<Structure> {
        let (rows, cols) = Self::decode(s);
        let n = s.size();
        let nr = rows.iter().max().map_or(0, |&x| x + 1);
        let nc = cols.iter().max().map_or(0, |&x| x + 1);
        // A choice: (level, inserted) where inserted means a new level at
        // this place (the old levels from there on move up by one).
        let choices = |k : usize| -> Vec<(usize, bool)> { (0..k).map(|l| (l, false)).chain((0..=k).map(|g| (g, true))).collect() };
        let mut out = Vec::new();
        for (rl, rnew) in choices(nr) {
            for &(cl, cnew) in &choices(nc) {
                let r2 : Vec<usize> = rows.iter().map(|&r| if rnew && r >= rl { r + 1 } else { r }).collect();
                let c2 : Vec<usize> = cols.iter().map(|&c| if cnew && c >= cl { c + 1 } else { c }).collect();
                if (0..n).any(|t| r2[t] == rl && c2[t] == cl) {
                    continue;
                }
                let p = (0..n).filter(|&t| (r2[t], c2[t]) < (rl, cl)).count();
                if p != pos {
                    continue;
                }
                let mut r3 = r2.clone();
                r3.insert(pos, rl);
                let mut c3 = c2.clone();
                c3.insert(pos, cl);
                out.push(Self::encode(&r3, &c3));
            }
        }
        out
    }
}

impl Theory for Grid2 {
    fn name(&self) -> &'static str {
        "the ordered grid G2 (rows, columns, row order, column order, <_lex)"
    }

    fn arities(&self) -> Vec<usize> {
        vec![2, 2, 2, 2]
    }

    fn admits(&self, s : &Structure) -> bool {
        let (rows, cols) = Self::decode(s);
        Self::valid(&rows, &cols) && Self::encode(&rows, &cols) == *s
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        all_tuple_slots(&self.arities(), s, p)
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
// Theory 3: rows, columns and grid points in one sort
// ---------------------------------------------------------------------------

/// An element of the three-sorted grid: a row (with its level), a column, or
/// a grid point (row level, column level).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Kind {
    Row(usize),
    Col(usize),
    Pt(usize, usize),
}

impl Kind {
    /// The key of the global order: rows < columns < grid points; rows and
    /// columns by level, grid points lexicographically.
    fn key(&self) -> (usize, usize, usize) {
        match *self {
            Kind::Row(l) => (0, l, 0),
            Kind::Col(l) => (1, l, 0),
            Kind::Pt(r, c) => (2, r, c),
        }
    }

    fn shift(&self, row_gap : Option<usize>, col_gap : Option<usize>) -> Kind {
        let up = |l : usize, gap : Option<usize>| if gap.is_some_and(|g| l >= g) { l + 1 } else { l };
        match *self {
            Kind::Row(l) => Kind::Row(up(l, row_gap)),
            Kind::Col(l) => Kind::Col(up(l, col_gap)),
            Kind::Pt(r, c) => Kind::Pt(up(r, row_gap), up(c, col_gap)),
        }
    }
}

/// The grid with its rows and columns as elements: M = R ⊔ C ⊔ (R × C) with
/// R = C = Q. Relations: 0 U_R (a row), 1 U_C (a column), 2 E_R (grid points
/// in one row), 3 E_C (grid points in one column), 4 col(p) < col(q) for grid
/// points, 5 row(p) = r, 6 row(p) < r (grid point p, row r), 7 col(p) = c,
/// 8 col(p) < c (grid point p, column c). The order `<` puts the rows first
/// (in their order), then the columns, then the grid points
/// (lexicographically).
///
/// Aut(M) = Aut(Q, <) × Aut(Q, <), as for G2, and the same argument shows
/// that M is homogeneous: a partial isomorphism induces increasing partial
/// maps on all rows that occur (as elements or as rows of grid points) and on
/// all columns that occur. So the age is a Ramsey class ([KPT], Theorem 6.5,
/// Lemma 6.7 (iii) and Theorem 4.8). Every open subgroup of
/// Aut(Q, <) × Aut(Q, <) is the stabiliser of a finite set of rows and
/// columns, so M eliminates imaginaries to finite sets of elements. The
/// closure is not unary: the grid point (r, c) is in dcl(r, c).
struct Grid3;

impl Grid3 {
    const ARITIES : [usize; 9] = [1, 1, 2, 2, 2, 2, 2, 2, 2];

    fn encode(kinds : &[Kind]) -> Structure {
        let n = kinds.len();
        let mut c = Structure::discrete(&Self::ARITIES, n);
        for t in 0..n {
            match kinds[t] {
                Kind::Row(_) => c.set(0, &[t], true),
                Kind::Col(_) => c.set(1, &[t], true),
                Kind::Pt(..) => {}
            }
        }
        for t in 0..n {
            let Kind::Pt(r1, c1) = kinds[t] else {
                continue;
            };
            for u in 0..n {
                if t == u {
                    continue;
                }
                match kinds[u] {
                    Kind::Pt(r2, c2) => {
                        if r1 == r2 {
                            c.set(2, &[t, u], true);
                        }
                        if c1 == c2 {
                            c.set(3, &[t, u], true);
                        }
                        if c1 < c2 {
                            c.set(4, &[t, u], true);
                        }
                    }
                    Kind::Row(r) => {
                        if r1 == r {
                            c.set(5, &[t, u], true);
                        }
                        if r1 < r {
                            c.set(6, &[t, u], true);
                        }
                    }
                    Kind::Col(cc) => {
                        if c1 == cc {
                            c.set(7, &[t, u], true);
                        }
                        if c1 < cc {
                            c.set(8, &[t, u], true);
                        }
                    }
                }
            }
        }
        c
    }

    /// The kinds of the elements, read from the relations. The result is
    /// meaningful only for a structure of the age; `admits` checks it by
    /// encoding it again.
    fn decode(s : &Structure) -> Option<Vec<Kind>> {
        let n = s.size();
        #[derive(Clone, Copy, PartialEq)]
        enum Sort {
            R,
            C,
            P,
        }
        let mut sort = Vec::with_capacity(n);
        for t in 0..n {
            sort.push(match (s.holds(0, &[t]), s.holds(1, &[t])) {
                (true, false) => Sort::R,
                (false, true) => Sort::C,
                (false, false) => Sort::P,
                _ => return None,
            });
        }
        use std::cmp::Ordering::{self, Equal, Greater, Less};
        let row_cmp = |t : usize, u : usize| -> Ordering {
            match (sort[t], sort[u]) {
                (Sort::R, Sort::R) => t.cmp(&u),
                (Sort::P, Sort::R) => {
                    if s.holds(5, &[t, u]) {
                        Equal
                    } else if s.holds(6, &[t, u]) {
                        Less
                    } else {
                        Greater
                    }
                }
                (Sort::R, Sort::P) => {
                    if s.holds(5, &[u, t]) {
                        Equal
                    } else if s.holds(6, &[u, t]) {
                        Greater
                    } else {
                        Less
                    }
                }
                _ => {
                    if t == u || s.holds(2, &[t, u]) {
                        Equal
                    } else {
                        t.cmp(&u)
                    }
                }
            }
        };
        let col_cmp = |t : usize, u : usize| -> Ordering {
            match (sort[t], sort[u]) {
                (Sort::C, Sort::C) => t.cmp(&u),
                (Sort::P, Sort::C) => {
                    if s.holds(7, &[t, u]) {
                        Equal
                    } else if s.holds(8, &[t, u]) {
                        Less
                    } else {
                        Greater
                    }
                }
                (Sort::C, Sort::P) => {
                    if s.holds(7, &[u, t]) {
                        Equal
                    } else if s.holds(8, &[u, t]) {
                        Greater
                    } else {
                        Less
                    }
                }
                _ => {
                    if t == u || s.holds(3, &[t, u]) {
                        Equal
                    } else if s.holds(4, &[t, u]) {
                        Less
                    } else {
                        Greater
                    }
                }
            }
        };
        let row_objects : Vec<usize> = (0..n).filter(|&t| sort[t] != Sort::C).collect();
        let col_objects : Vec<usize> = (0..n).filter(|&t| sort[t] != Sort::R).collect();
        let row_keys : Vec<usize> = row_objects.iter().map(|&t| row_objects.iter().filter(|&&u| row_cmp(u, t) == Less).count()).collect();
        let col_keys : Vec<usize> = col_objects.iter().map(|&t| col_objects.iter().filter(|&&u| col_cmp(u, t) == Less).count()).collect();
        let row_level = ranks(&row_keys);
        let col_level = ranks(&col_keys);
        let level_of = |objects : &[usize], levels : &[usize], t : usize| levels[objects.iter().position(|&x| x == t).unwrap()];
        let kinds : Vec<Kind> = (0..n)
            .map(|t| match sort[t] {
                Sort::R => Kind::Row(level_of(&row_objects, &row_level, t)),
                Sort::C => Kind::Col(level_of(&col_objects, &col_level, t)),
                Sort::P => Kind::Pt(level_of(&row_objects, &row_level, t), level_of(&col_objects, &col_level, t)),
            })
            .collect();
        Some(kinds)
    }

    /// The elements are in strictly increasing global order.
    fn valid(kinds : &[Kind]) -> bool {
        (1..kinds.len()).all(|t| kinds[t - 1].key() < kinds[t].key())
    }

    fn all_extensions(&self, s : &Structure, pos : usize) -> Vec<Structure> {
        let kinds = Self::decode(s).expect("a structure of the age");
        let mut row_levels : BTreeSet<usize> = BTreeSet::new();
        let mut col_levels : BTreeSet<usize> = BTreeSet::new();
        let mut explicit_rows : BTreeSet<usize> = BTreeSet::new();
        let mut explicit_cols : BTreeSet<usize> = BTreeSet::new();
        for k in &kinds {
            match *k {
                Kind::Row(l) => {
                    row_levels.insert(l);
                    explicit_rows.insert(l);
                }
                Kind::Col(l) => {
                    col_levels.insert(l);
                    explicit_cols.insert(l);
                }
                Kind::Pt(r, c) => {
                    row_levels.insert(r);
                    col_levels.insert(c);
                }
            }
        }
        let nr = row_levels.len();
        let nc = col_levels.len();
        let mut candidates : Vec<(Vec<Kind>, Kind)> = Vec::new();
        // A new row: at an implicit level, or at a new level.
        for l in 0..nr {
            if !explicit_rows.contains(&l) {
                candidates.push((kinds.clone(), Kind::Row(l)));
            }
        }
        for g in 0..=nr {
            candidates.push((kinds.iter().map(|k| k.shift(Some(g), None)).collect(), Kind::Row(g)));
        }
        for l in 0..nc {
            if !explicit_cols.contains(&l) {
                candidates.push((kinds.clone(), Kind::Col(l)));
            }
        }
        for g in 0..=nc {
            candidates.push((kinds.iter().map(|k| k.shift(None, Some(g))).collect(), Kind::Col(g)));
        }
        // A new grid point.
        let choices = |k : usize| -> Vec<(usize, bool)> { (0..k).map(|l| (l, false)).chain((0..=k).map(|g| (g, true))).collect() };
        for (rl, rnew) in choices(nr) {
            for &(cl, cnew) in &choices(nc) {
                let shifted : Vec<Kind> = kinds.iter().map(|k| k.shift(rnew.then_some(rl), cnew.then_some(cl))).collect();
                let new = Kind::Pt(rl, cl);
                if shifted.contains(&new) {
                    continue;
                }
                candidates.push((shifted, new));
            }
        }
        let mut out = Vec::new();
        for (old, new) in candidates {
            let p = old.iter().filter(|k| k.key() < new.key()).count();
            if p != pos {
                continue;
            }
            let mut all = old;
            all.insert(pos, new);
            debug_assert!(Self::valid(&all));
            out.push(Self::encode(&all));
        }
        out.sort();
        out.dedup();
        out
    }
}

impl Theory for Grid3 {
    fn name(&self) -> &'static str {
        "the grid with rows and columns as elements (M = R ⊔ C ⊔ R × C)"
    }

    fn arities(&self) -> Vec<usize> {
        Self::ARITIES.to_vec()
    }

    fn admits(&self, s : &Structure) -> bool {
        match Self::decode(s) {
            Some(kinds) => Self::valid(&kinds) && Self::encode(&kinds) == *s,
            None => false,
        }
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        all_tuple_slots(&self.arities(), s, p)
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

fn binom(n : i128, r : i128) -> i128 {
    if r < 0 || r > n {
        return 0;
    }
    (0..r).fold(1i128, |acc, i| acc * (n - i) / (i + 1))
}

/// The number of structures of the age of Grid3 with n elements, counted
/// from the configurations: numbers nr and nc of row and column levels, sets
/// of explicit rows and columns, and a set of grid points, such that every
/// level is used (a row level is used if it is explicit or contains a grid
/// point). Inclusion and exclusion over the unused non-explicit levels.
/// Independent of the extension procedure.
fn grid3_count(n : usize) -> usize {
    let n = n as i128;
    let mut total = 0i128;
    for nr in 0..=n {
        for nc in 0..=n {
            for er in 0..=nr {
                for ec in 0..=nc {
                    let points = n - er - ec;
                    if points < 0 {
                        continue;
                    }
                    let mut covering = 0i128;
                    for i in 0..=(nr - er) {
                        for j in 0..=(nc - ec) {
                            let sign = if (i + j) % 2 == 0 { 1 } else { -1 };
                            covering += sign * binom(nr - er, i) * binom(nc - ec, j) * binom((nr - i) * (nc - j), points);
                        }
                    }
                    total += binom(nr, er) * binom(nc, ec) * covering;
                }
            }
        }
    }
    total as usize
}

/// The number of structures of the age of G2 with n points: the n-subsets of
/// an nr × nc grid that meet every row and every column, summed over nr and
/// nc (inclusion and exclusion; an independent count).
fn grid2_count(n : usize) -> usize {
    let n = n as i128;
    let mut total = 0i128;
    for nr in 0..=n {
        for nc in 0..=n {
            for i in 0..=nr {
                for j in 0..=nc {
                    let sign = if (i + j) % 2 == 0 { 1 } else { -1 };
                    total += sign * binom(nr, i) * binom(nc, j) * binom((nr - i) * (nc - j), n);
                }
            }
        }
    }
    total as usize
}

// ---------------------------------------------------------------------------
// Theory 4: the convexly ordered equivalence relation CE = (Q², E, <_lex)
// ---------------------------------------------------------------------------

/// CE = (Q², E, <_lex): relation 0 is E (distinct points with the same first
/// coordinate). No algebraicity, no least supports ([11a], Proposition 4.7);
/// the age is a Ramsey class ([KPT], Theorem 6.6 and Corollary 6.8).
struct ConvexEquivalence;

impl ConvexEquivalence {
    fn classes(s : &Structure) -> Vec<usize> {
        let n = s.size();
        let mut class = vec![0usize; n];
        let mut count = 0;
        let mut start = 0;
        for t in 0..n {
            if t == 0 || !s.holds(0, &[start, t]) {
                start = t;
                count += 1;
            }
            class[t] = count - 1;
        }
        class
    }

    fn encode(class : &[usize]) -> Structure {
        let n = class.len();
        let mut c = Structure::discrete(&[2], n);
        for a in 0..n {
            for b in 0..n {
                if a != b && class[a] == class[b] {
                    c.set(0, &[a, b], true);
                }
            }
        }
        c
    }
}

impl Theory for ConvexEquivalence {
    fn name(&self) -> &'static str {
        "CE = (Q², E, <_lex)"
    }

    fn arities(&self) -> Vec<usize> {
        vec![2]
    }

    fn admits(&self, s : &Structure) -> bool {
        Self::encode(&Self::classes(s)) == *s
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        all_tuple_slots(&self.arities(), s, p)
    }

    fn is_ramsey(&self) -> bool {
        true
    }

    fn restricted_extensions(&self, s : &Structure, pos : usize, _first_only : &dyn Fn(&[usize]) -> bool) -> Vec<Structure> {
        let class = Self::classes(s);
        let n = s.size();
        let mut out = Vec::new();
        let mut options : Vec<Option<usize>> = Vec::new();
        if pos > 0 {
            options.push(Some(class[pos - 1]));
        }
        if pos < n && !options.contains(&Some(class[pos])) {
            options.push(Some(class[pos]));
        }
        if pos == 0 || pos == n || class[pos - 1] != class[pos] {
            options.push(None);
        }
        for o in options {
            let mut c2 : Vec<usize> = Vec::with_capacity(n + 1);
            match o {
                Some(k) => {
                    c2.extend_from_slice(&class[..pos]);
                    c2.push(k);
                    c2.extend_from_slice(&class[pos..]);
                }
                None => {
                    let k = if pos == 0 { 0 } else { class[pos - 1] + 1 };
                    c2.extend_from_slice(&class[..pos]);
                    c2.push(k);
                    c2.extend(class[pos..].iter().map(|&x| x + 1));
                }
            }
            out.push(Self::encode(&c2));
        }
        out
    }

    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        let all = self.restricted_extensions(s, pos, &|_| false);
        (!all.is_empty()).then(|| all[rng.below(all.len())].clone())
    }
}

// ---------------------------------------------------------------------------
// Theory 5: the convexly ordered binary branching tree with leaves and nodes
// ---------------------------------------------------------------------------

/// A vertex of the meet-closure τ of a finite set X of leaves and nodes: a
/// leaf of the C-relation or a node; a member of X, or an auxiliary meet of
/// two members; its parent and its side (0 left, 1 right) at the parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TVertex {
    leaf : bool,
    member : bool,
    parent : Option<usize>,
    side : usize,
}

type Tau = Vec<TVertex>;

/// The tree T = L ⊔ N of the convexly ordered binary branching C-relation
/// A_C = (L; C, <), with its nodes N (the meets of pairs of leaves) as
/// elements. Relation 0 (unary) U_N: the element is a node. Relation 1
/// (ternary) R(a, b, c): meet(a, b) ≤ c in the tree order (meet(a, b) is an
/// ancestor of c or equal to c; meet(a, a) = a). The order `<` is the
/// in-order: for a node n, L_n < n < R_n.
///
/// The relations on a finite set X determine its meet-closure τ (the meets
/// of pairs of elements, with the tree order given by R and the sides given
/// by `<`), and an isomorphism between finite substructures extends to the
/// meet-closures and then to an automorphism. Aut(T) = Aut(A_C) as
/// topological groups, which is extremely amenable since the age of A_C is a
/// Ramsey class ([Bod12], Example 8.1.8, as cited in [11b], Section 4.2).
/// The closure is not unary: meet(x, y) ∈ dcl(x, y).
struct Tree;

impl Tree {
    fn children(tau : &Tau, i : usize) -> [Option<usize>; 2] {
        let mut c = [None, None];
        for (j, v) in tau.iter().enumerate() {
            if v.parent == Some(i) {
                c[v.side] = Some(j);
            }
        }
        c
    }

    fn root(tau : &Tau) -> Option<usize> {
        tau.iter().position(|v| v.parent.is_none())
    }

    /// The vertices below and including i in in-order.
    fn inorder_from(tau : &Tau, i : usize, out : &mut Vec<usize>) {
        let c = Self::children(tau, i);
        if let Some(l) = c[0] {
            Self::inorder_from(tau, l, out);
        }
        out.push(i);
        if let Some(r) = c[1] {
            Self::inorder_from(tau, r, out);
        }
    }

    /// The members of τ in in-order.
    fn members(tau : &Tau) -> Vec<usize> {
        let mut all = Vec::new();
        if let Some(r) = Self::root(tau) {
            Self::inorder_from(tau, r, &mut all);
        }
        all.into_iter().filter(|&i| tau[i].member).collect()
    }

    fn ancestors(tau : &Tau, i : usize) -> Vec<usize> {
        let mut out = vec![i];
        let mut x = i;
        while let Some(p) = tau[x].parent {
            out.push(p);
            x = p;
        }
        out
    }

    fn meet(tau : &Tau, i : usize, j : usize) -> usize {
        let ai = Self::ancestors(tau, i);
        let aj = Self::ancestors(tau, j);
        *ai.iter().find(|x| aj.contains(x)).expect("a common ancestor")
    }

    fn encode(tau : &Tau) -> Structure {
        let m = Self::members(tau);
        let n = m.len();
        let mut c = Structure::discrete(&[1, 3], n);
        for a in 0..n {
            if !tau[m[a]].leaf {
                c.set(0, &[a], true);
            }
        }
        let anc : Vec<Vec<usize>> = m.iter().map(|&i| Self::ancestors(tau, i)).collect();
        for a in 0..n {
            for b in 0..n {
                let k = Self::meet(tau, m[a], m[b]);
                for cc in 0..n {
                    if anc[cc].contains(&k) {
                        c.set(1, &[a, b, cc], true);
                    }
                }
            }
        }
        c
    }

    /// Auxiliary vertices are nodes with two children; leaves are members
    /// without children; one root; at most one child on each side.
    fn valid(tau : &Tau) -> bool {
        if tau.iter().filter(|v| v.parent.is_none()).count() > 1 {
            return false;
        }
        for (i, v) in tau.iter().enumerate() {
            let kids : Vec<usize> = (0..tau.len()).filter(|&j| tau[j].parent == Some(i)).collect();
            let sides : Vec<usize> = kids.iter().map(|&j| tau[j].side).collect();
            if sides.len() == 2 && sides[0] == sides[1] || kids.len() > 2 {
                return false;
            }
            if v.leaf && (!v.member || !kids.is_empty()) {
                return false;
            }
            if !v.member && kids.len() != 2 {
                return false;
            }
        }
        true
    }

    /// The meet-closure of a structure, read from R and `<`; `None` if the
    /// relations are not those of a tree.
    fn decode(s : &Structure) -> Option<Tau> {
        let n = s.size();
        if n == 0 {
            return Some(Vec::new());
        }
        let r = |a : usize, b : usize, c : usize| s.holds(1, &[a, b, c]);
        let objs : Vec<(usize, usize)> = (0..n).flat_map(|a| (a..n).map(move |b| (a, b))).collect();
        let le = |o : (usize, usize), p : (usize, usize)| r(o.0, o.1, p.0) && r(o.0, o.1, p.1);
        // Classes of objects with the same meet.
        let mut reps : Vec<(usize, usize)> = Vec::new();
        let mut class_of_member = vec![usize::MAX; n];
        for &o in &objs {
            if !le(o, o) {
                return None;
            }
            let k = match reps.iter().position(|&q| le(o, q) && le(q, o)) {
                Some(k) => k,
                None => {
                    reps.push(o);
                    reps.len() - 1
                }
            };
            if o.0 == o.1 {
                if class_of_member.contains(&k) {
                    return None;
                }
                class_of_member[o.0] = k;
            }
        }
        let kc = reps.len();
        let anc = |k1 : usize, k2 : usize| le(reps[k1], reps[k2]);
        // A tree order with one root.
        for a in 0..kc {
            for b in 0..kc {
                if a != b && anc(a, b) && anc(b, a) {
                    return None;
                }
                for c in 0..kc {
                    if anc(a, b) && anc(b, c) && !anc(a, c) {
                        return None;
                    }
                    if anc(a, c) && anc(b, c) && !anc(a, b) && !anc(b, a) {
                        return None;
                    }
                }
            }
        }
        let depth : Vec<usize> = (0..kc).map(|k| (0..kc).filter(|&j| j != k && anc(j, k)).count()).collect();
        if depth.iter().filter(|&&x| x == 0).count() != 1 {
            return None;
        }
        let member_of_class : Vec<Option<usize>> = (0..kc).map(|k| class_of_member.iter().position(|&c| c == k)).collect();
        let mut tau : Tau = (0..kc)
            .map(|k| {
                let leaf = member_of_class[k].is_some_and(|t| !s.holds(0, &[t]));
                TVertex { leaf, member : member_of_class[k].is_some(), parent : None, side : 0 }
            })
            .collect();
        for k in 0..kc {
            if depth[k] == 0 {
                continue;
            }
            let p = (0..kc).filter(|&j| j != k && anc(j, k)).max_by_key(|&j| depth[j]).unwrap();
            tau[k].parent = Some(p);
        }
        // Sides: the members below a child are on one side of the parent.
        let below = |k : usize| -> Vec<usize> { (0..n).filter(|&t| anc(k, class_of_member[t])).collect() };
        for p in 0..kc {
            let kids : Vec<usize> = (0..kc).filter(|&k| tau[k].parent == Some(p)).collect();
            match member_of_class[p] {
                Some(e) => {
                    for &k in &kids {
                        let b = below(k);
                        if b.iter().all(|&t| t < e) {
                            tau[k].side = 0;
                        } else if b.iter().all(|&t| t > e) {
                            tau[k].side = 1;
                        } else {
                            return None;
                        }
                    }
                }
                None => {
                    if kids.len() != 2 {
                        return None;
                    }
                    let (b0, b1) = (below(kids[0]), below(kids[1]));
                    if b0.iter().all(|x| b1.iter().all(|y| x < y)) {
                        tau[kids[0]].side = 0;
                        tau[kids[1]].side = 1;
                    } else if b1.iter().all(|x| b0.iter().all(|y| x < y)) {
                        tau[kids[1]].side = 0;
                        tau[kids[0]].side = 1;
                    } else {
                        return None;
                    }
                }
            }
        }
        Some(tau)
    }

    fn all_extensions(&self, s : &Structure, pos : usize) -> Vec<Structure> {
        let tau = Self::decode(s).expect("a structure of the age");
        let k = tau.len();
        let mut cands : Vec<(Tau, usize)> = Vec::new();
        let vertex = |leaf : bool, member : bool, parent : Option<usize>, side : usize| TVertex { leaf, member, parent, side };
        if k == 0 {
            for leaf in [true, false] {
                cands.push((vec![vertex(leaf, true, None, 0)], 0));
            }
        }
        // An auxiliary meet becomes a member.
        for i in 0..k {
            if !tau[i].member {
                let mut t = tau.clone();
                t[i].member = true;
                cands.push((t, i));
            }
        }
        for i in 0..k {
            if tau[i].leaf {
                continue;
            }
            let kids = Self::children(&tau, i);
            for side in 0..2 {
                match kids[side] {
                    None => {
                        for leaf in [true, false] {
                            let mut t = tau.clone();
                            t.push(vertex(leaf, true, Some(i), side));
                            cands.push((t, k));
                        }
                    }
                    Some(c) => {
                        // A new node on the edge from i to c, with c on one side.
                        for cside in 0..2 {
                            let mut t = tau.clone();
                            t.push(vertex(false, true, Some(i), side));
                            t[c].parent = Some(k);
                            t[c].side = cside;
                            cands.push((t, k));
                        }
                        // A new meet on the edge, with c and the new element
                        // on its two sides.
                        for eside in 0..2 {
                            for leaf in [true, false] {
                                let mut t = tau.clone();
                                t.push(vertex(false, false, Some(i), side));
                                t.push(vertex(leaf, true, Some(k), eside));
                                t[c].parent = Some(k);
                                t[c].side = 1 - eside;
                                cands.push((t, k + 1));
                            }
                        }
                    }
                }
            }
        }
        if let Some(r) = Self::root(&tau) {
            for rside in 0..2 {
                let mut t = tau.clone();
                t.push(vertex(false, true, None, 0));
                t[r].parent = Some(k);
                t[r].side = rside;
                cands.push((t, k));
            }
            for eside in 0..2 {
                for leaf in [true, false] {
                    let mut t = tau.clone();
                    t.push(vertex(false, false, None, 0));
                    t.push(vertex(leaf, true, Some(k), eside));
                    t[r].parent = Some(k);
                    t[r].side = 1 - eside;
                    cands.push((t, k + 1));
                }
            }
        }
        let mut out = Vec::new();
        for (t, e) in cands {
            debug_assert!(Self::valid(&t));
            if Self::members(&t).iter().position(|&x| x == e) == Some(pos) {
                out.push(Self::encode(&t));
            }
        }
        out.sort();
        out.dedup();
        out
    }
}

impl Theory for Tree {
    fn name(&self) -> &'static str {
        "the binary branching tree with leaves and nodes (C-relation with its meets)"
    }

    fn arities(&self) -> Vec<usize> {
        vec![1, 3]
    }

    fn admits(&self, s : &Structure) -> bool {
        match Self::decode(s) {
            Some(tau) => Self::valid(&tau) && Self::encode(&tau) == *s,
            None => false,
        }
    }

    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot> {
        all_tuple_slots(&self.arities(), s, p)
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

/// The number of meet-closures with m members: a leaf; a member node with
/// two optional sides; or an auxiliary node with two non-empty sides
/// (an independent count of the structures of the age of `Tree`).
fn tree_count(m : usize) -> usize {
    let mut t = vec![0usize; m + 1];
    for k in 1..=m {
        let opt = |j : usize, t : &[usize]| if j == 0 { 1 } else { t[j] };
        let mut x = usize::from(k == 1);
        for l in 0..k {
            x += opt(l, &t) * opt(k - 1 - l, &t);
        }
        for l in 1..k {
            x += t[l] * t[k - l];
        }
        t[k] = x;
    }
    t[m]
}

fn theory_by_name(name : &str) -> Box<dyn Theory> {
    match name {
        "paired" => Box::new(PairedOrder),
        "paired2" => Box::new(ChainProduct::new(Box::new(Ord), 2, "Q × {0,1} (chain product)")),
        "triples" => Box::new(ChainProduct::new(Box::new(Ord), 3, "Q × {0,1,2} with the triples")),
        "pairedgraph" => Box::new(ChainProduct::new(Box::new(OrderedGraph), 2, "random ordered graph × {0,1}")),
        "grid2" => Box::new(Grid2),
        "grid3" => Box::new(Grid3),
        "tree" => Box::new(Tree),
        "ce" => Box::new(ConvexEquivalence),
        "ord" => Box::new(Ord),
        "graph" => Box::new(OrderedGraph),
        _ => panic!("unknown theory {name}"),
    }
}

// ---------------------------------------------------------------------------
// Definable closure from the age
// ---------------------------------------------------------------------------

/// Computes definable closures in the homogeneous structure from its age.
struct Closer<'a> {
    theory : &'a dyn Theory,
    cache : Mutex<HashMap<(Structure, usize), bool>>,
    closures : Mutex<HashMap<Structure, (Structure, Vec<usize>)>>,
}

impl<'a> Closer<'a> {
    fn new(theory : &'a dyn Theory) -> Self {
        Closer { theory, cache : Mutex::new(HashMap::new()), closures : Mutex::new(HashMap::new()) }
    }

    /// Whether the point p of s is algebraic over the other points of s:
    /// whether the structure s has no amalgam with itself over s − p in which
    /// the two copies of p are distinct. In A, this says that p is the only
    /// realisation of its type over the other points (homogeneity), so p is
    /// in their definable closure. The second copy lies in the same gap of the
    /// other points as p, so it is the next point above or below p.
    fn algebraic(&self, s : &Structure, p : usize) -> bool {
        if let Some(&b) = self.cache.lock().unwrap().get(&(s.clone(), p)) {
            return b;
        }
        let n = s.size();
        let mut two = false;
        'search : for (qx, qy) in [(p, p + 1), (p + 1, p)] {
            for z in self.theory.extensions(s, qy) {
                let without_first : Vec<usize> = (0..n + 1).filter(|&t| t != qx).collect();
                if z.induced(&without_first) == *s {
                    two = true;
                    break 'search;
                }
            }
        }
        let result = !two;
        self.cache.lock().unwrap().insert((s.clone(), p), result);
        result
    }

    /// The closure dcl(x) as a structure X, and the points of x in X.
    /// Correctness: a point added is algebraic over the current points, which
    /// lie in dcl(x), so it lies in dcl(x). When no one-point extension of the
    /// current structure is algebraic, the current set is closed, since every
    /// point of dcl(current) outside it gives such an extension.
    fn closure(&self, x : &Structure) -> (Structure, Vec<usize>) {
        if let Some(c) = self.closures.lock().unwrap().get(x) {
            return c.clone();
        }
        let mut current = x.clone();
        let mut emb : Vec<usize> = (0..x.size()).collect();
        'outer : loop {
            let n = current.size();
            for pos in 0..=n {
                for e in self.theory.extensions(&current, pos) {
                    if self.algebraic(&e, pos) {
                        for q in emb.iter_mut() {
                            if *q >= pos {
                                *q += 1;
                            }
                        }
                        current = e;
                        assert!(current.size() <= 30, "the closure is too large");
                        continue 'outer;
                    }
                }
            }
            break;
        }
        let result = (current, emb);
        self.closures.lock().unwrap().insert(x.clone(), result.clone());
        result
    }

    /// The closure of the set y (a mask over the points of the closed
    /// structure big): the points u of big with u in y or u algebraic over y.
    /// Since dcl(y) ⊆ dcl(big) = big, this is dcl(y).
    fn dcl_in(&self, big : &Structure, y : u32) -> u32 {
        let mut out = y;
        for u in 0..big.size() {
            if (y >> u) & 1 == 1 {
                continue;
            }
            let pts = points_of(y | (1 << u));
            let p = pts.iter().position(|&q| q == u).unwrap();
            if self.algebraic(&big.induced(&pts), p) {
                out |= 1 << u;
            }
        }
        out
    }

    /// Whether the set b ⊆ within is closed, where within is closed.
    fn closed_within(&self, big : &Structure, b : u32, within : u32) -> bool {
        for u in points_of(within & !b) {
            let pts = points_of(b | (1 << u));
            let p = pts.iter().position(|&q| q == u).unwrap();
            if self.algebraic(&big.induced(&pts), p) {
                return false;
            }
        }
        true
    }
}
// ===========================================================================
// END of the copied block
// ===========================================================================

// ===========================================================================
// New code: explicit finite models
// ===========================================================================

/// An explicit finite model: elements 0, …, size − 1, numbered in the order
/// of the structure; `encode` gives the structure on an increasing list of
/// elements in the encoding of the theory; `closure` gives the closure of an
/// increasing list (increasing).
struct Model {
    size : usize,
    encode : Box<dyn Fn(&[usize]) -> Structure>,
    closure : Box<dyn Fn(&[usize]) -> Vec<usize>>,
}

/// Calls f on every increasing list of k elements of 0..n.
fn combinations(n : usize, k : usize, f : &mut dyn FnMut(&[usize])) {
    if k > n {
        return;
    }
    let mut c : Vec<usize> = (0..k).collect();
    loop {
        f(&c);
        // The rightmost entry that can still grow.
        let mut i = k;
        while i > 0 && c[i - 1] == n - k + i - 1 {
            i -= 1;
        }
        if i == 0 {
            return;
        }
        c[i - 1] += 1;
        for j in i..k {
            c[j] = c[j - 1] + 1;
        }
    }
}

fn sorted(mut v : Vec<usize>) -> Vec<usize> {
    v.sort();
    v.dedup();
    v
}

/// The grid G2 on k × k: element r * k + c is the point (r, c); the
/// lexicographic order is the order of the numbers.
fn grid2_model(k : usize) -> Model {
    let rc = move |e : usize| (e / k, e % k);
    let encode = move |xs : &[usize]| {
        let n = xs.len();
        let mut s = Structure::discrete(&[2, 2, 2, 2], n);
        for a in 0..n {
            for b in 0..n {
                if a == b {
                    continue;
                }
                let (ra, ca) = rc(xs[a]);
                let (rb, cb) = rc(xs[b]);
                if ra == rb {
                    s.set(0, &[a, b], true);
                }
                if ca == cb {
                    s.set(1, &[a, b], true);
                }
                if ra < rb {
                    s.set(2, &[a, b], true);
                }
                if ca < cb {
                    s.set(3, &[a, b], true);
                }
            }
        }
        s
    };
    let closure = move |xs : &[usize]| {
        let rows : BTreeSet<usize> = xs.iter().map(|&e| rc(e).0).collect();
        let cols : BTreeSet<usize> = xs.iter().map(|&e| rc(e).1).collect();
        let mut out = Vec::new();
        for &r in &rows {
            for &c in &cols {
                out.push(r * k + c);
            }
        }
        sorted(out)
    };
    Model { size : k * k, encode : Box::new(encode), closure : Box::new(closure) }
}

/// Grid3 on k rows and k columns: elements 0..k are the rows, k..2k the
/// columns, 2k + r * k + c the grid point (r, c). Relations (documentation
/// of `Grid3`): 0 U_R, 1 U_C, 2 E_R (two distinct grid points in one row),
/// 3 E_C, 4 col(p) < col(q) for grid points, 5 row(p) = r, 6 row(p) < r,
/// 7 col(p) = c, 8 col(p) < c (p a grid point, r a row, c a column).
#[derive(Clone, Copy, PartialEq)]
enum G3 {
    R(usize),
    C(usize),
    P(usize, usize),
}

fn grid3_model(k : usize) -> Model {
    let kind = move |e : usize| -> G3 {
        if e < k {
            G3::R(e)
        } else if e < 2 * k {
            G3::C(e - k)
        } else {
            G3::P((e - 2 * k) / k, (e - 2 * k) % k)
        }
    };
    let encode = move |xs : &[usize]| {
        let n = xs.len();
        let mut s = Structure::discrete(&[1, 1, 2, 2, 2, 2, 2, 2, 2], n);
        for a in 0..n {
            match kind(xs[a]) {
                G3::R(_) => s.set(0, &[a], true),
                G3::C(_) => s.set(1, &[a], true),
                G3::P(..) => {}
            }
            for b in 0..n {
                if a == b {
                    continue;
                }
                if let G3::P(r1, c1) = kind(xs[a]) {
                    match kind(xs[b]) {
                        G3::P(r2, c2) => {
                            if r1 == r2 {
                                s.set(2, &[a, b], true);
                            }
                            if c1 == c2 {
                                s.set(3, &[a, b], true);
                            }
                            if c1 < c2 {
                                s.set(4, &[a, b], true);
                            }
                        }
                        G3::R(r) => {
                            if r1 == r {
                                s.set(5, &[a, b], true);
                            }
                            if r1 < r {
                                s.set(6, &[a, b], true);
                            }
                        }
                        G3::C(c) => {
                            if c1 == c {
                                s.set(7, &[a, b], true);
                            }
                            if c1 < c {
                                s.set(8, &[a, b], true);
                            }
                        }
                    }
                }
            }
        }
        s
    };
    let closure = move |xs : &[usize]| {
        let mut rows = BTreeSet::new();
        let mut cols = BTreeSet::new();
        for &e in xs {
            match kind(e) {
                G3::R(r) => {
                    rows.insert(r);
                }
                G3::C(c) => {
                    cols.insert(c);
                }
                G3::P(r, c) => {
                    rows.insert(r);
                    cols.insert(c);
                }
            }
        }
        let mut out : Vec<usize> = rows.iter().copied().chain(cols.iter().map(|&c| k + c)).collect();
        for &r in &rows {
            for &c in &cols {
                out.push(2 * k + r * k + c);
            }
        }
        sorted(out)
    };
    Model { size : 2 * k + k * k, encode : Box::new(encode), closure : Box::new(closure) }
}

/// The complete binary tree of depth `depth`: heap numbers 1..2^(depth+1);
/// the numbers ≥ 2^depth are the leaves; the elements are numbered by the
/// in-order. U_N (relation 0): an internal vertex. R (relation 1):
/// meet(a, b) is an ancestor of c or equal to c.
fn tree_model(depth : usize) -> Model {
    let total = (1usize << (depth + 1)) - 1;
    let first_leaf = 1usize << depth;
    // In-order of the heap numbers.
    fn inorder(v : usize, total : usize, out : &mut Vec<usize>) {
        if v > total {
            return;
        }
        inorder(2 * v, total, out);
        out.push(v);
        inorder(2 * v + 1, total, out);
    }
    let mut order = Vec::new();
    inorder(1, total, &mut order);
    let heap : Vec<usize> = order.clone(); // element e is the heap number heap[e]
    let mut rank = vec![0usize; total + 1];
    for (e, &v) in heap.iter().enumerate() {
        rank[v] = e;
    }
    let depth_of = |v : usize| (usize::BITS - 1 - v.leading_zeros()) as usize;
    let meet = move |mut a : usize, mut b : usize| -> usize {
        while a != b {
            if depth_of(a) >= depth_of(b) {
                a /= 2;
            } else {
                b /= 2;
            }
        }
        a
    };
    let anc_or_eq = move |m : usize, mut c : usize| -> bool {
        loop {
            if c == m {
                return true;
            }
            if c <= 1 {
                return false;
            }
            c /= 2;
        }
    };
    let h1 = heap.clone();
    let encode = move |xs : &[usize]| {
        let n = xs.len();
        let v : Vec<usize> = xs.iter().map(|&e| h1[e]).collect();
        let mut s = Structure::discrete(&[1, 3], n);
        for a in 0..n {
            if v[a] < first_leaf {
                s.set(0, &[a], true);
            }
            for b in 0..n {
                let m = meet(v[a], v[b]);
                for c in 0..n {
                    if anc_or_eq(m, v[c]) {
                        s.set(1, &[a, b, c], true);
                    }
                }
            }
        }
        s
    };
    let h2 = heap.clone();
    let closure = move |xs : &[usize]| {
        let mut out = Vec::new();
        for &a in xs {
            for &b in xs {
                out.push(rank[meet(h2[a], h2[b])]);
            }
        }
        sorted(out)
    };
    Model { size : total, encode : Box::new(encode), closure : Box::new(closure) }
}

/// CE on k × k: element i * k + j is (i, j); relation 0: same first
/// coordinate, distinct.
fn ce_model(k : usize) -> Model {
    let encode = move |xs : &[usize]| {
        let n = xs.len();
        let mut s = Structure::discrete(&[2], n);
        for a in 0..n {
            for b in 0..n {
                if a != b && xs[a] / k == xs[b] / k {
                    s.set(0, &[a, b], true);
                }
            }
        }
        s
    };
    Model { size : k * k, encode : Box::new(encode), closure : Box::new(|xs : &[usize]| xs.to_vec()) }
}

/// `paired` (crate): k pairs; element 2i + b is (i, b). Relation 0: b = 0
/// (the lower point); relation 1: the two points of one pair.
fn paired_model(k : usize) -> Model {
    let encode = move |xs : &[usize]| {
        let n = xs.len();
        let mut s = Structure::discrete(&[1, 2], n);
        for a in 0..n {
            if xs[a] % 2 == 0 {
                s.set(0, &[a], true);
            }
            for b in 0..n {
                if a != b && xs[a] / 2 == xs[b] / 2 {
                    s.set(1, &[a, b], true);
                }
            }
        }
        s
    };
    let closure = move |xs : &[usize]| sorted(xs.iter().flat_map(|&e| [2 * (e / 2), 2 * (e / 2) + 1]).collect());
    Model { size : 2 * k, encode : Box::new(encode), closure : Box::new(closure) }
}

/// The chain product B × m for B = Ord (graph = None) or for a graph on the
/// k blocks: element i * m + j is (i, j). Relations: P_t (t < m − 1): the
/// index is t; E (relation m − 1): two distinct points of one block; the
/// edge relation (relation m) on points of distinct adjacent blocks.
fn chain_model(k : usize, m : usize, graph : Option<Vec<Vec<bool>>>) -> Model {
    let arities : Vec<usize> = { let mut a = vec![1; m - 1]; a.push(2); if graph.is_some() { a.push(2); } a };
    let encode = move |xs : &[usize]| {
        let n = xs.len();
        let mut s = Structure::discrete(&arities, n);
        for a in 0..n {
            let (ia, ja) = (xs[a] / m, xs[a] % m);
            if ja < m - 1 {
                s.set(ja, &[a], true);
            }
            for b in 0..n {
                if a == b {
                    continue;
                }
                let ib = xs[b] / m;
                if ia == ib {
                    s.set(m - 1, &[a, b], true);
                } else if let Some(g) = &graph {
                    if g[ia][ib] {
                        s.set(m, &[a, b], true);
                    }
                }
            }
        }
        s
    };
    let closure = move |xs : &[usize]| sorted(xs.iter().flat_map(|&e| (0..m).map(move |j| (e / m) * m + j)).collect());
    Model { size : k * m, encode : Box::new(encode), closure : Box::new(closure) }
}

fn models(name : &str, n : usize) -> Vec<Model> {
    match name {
        "paired" => vec![paired_model(n)],
        "paired2" => vec![chain_model(n, 2, None)],
        "triples" => vec![chain_model(n, 3, None)],
        "pairedgraph" => {
            let pairs : Vec<(usize, usize)> = (0..n).flat_map(|a| (a + 1..n).map(move |b| (a, b))).collect();
            (0u64..(1u64 << pairs.len()))
                .map(|bits| {
                    let mut g = vec![vec![false; n]; n];
                    for (i, &(a, b)) in pairs.iter().enumerate() {
                        if (bits >> i) & 1 == 1 {
                            g[a][b] = true;
                            g[b][a] = true;
                        }
                    }
                    chain_model(n, 2, Some(g))
                })
                .collect()
        }
        "grid2" => vec![grid2_model(n)],
        "grid3" => vec![grid3_model(n)],
        "tree" => vec![tree_model(5)],
        "ce" => vec![ce_model(n)],
        _ => panic!("unknown theory"),
    }
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let name = args[1].as_str();
    let nmax : usize = args[2].parse().unwrap();
    let ncl : usize = args[3].parse().unwrap();
    let theory = theory_by_name(name);
    let t = theory.as_ref();
    let closer = Closer::new(t);
    let start = std::time::Instant::now();
    let mut all_ok = true;
    // previous: the model structures with n − 1 points.
    let mut previous : BTreeSet<Structure> = BTreeSet::new();
    previous.insert(Structure::empty(&t.arities()));
    for n in 1..=nmax {
        // 1. The age.
        let mut found : BTreeMap<Structure, (usize, Vec<usize>)> = BTreeMap::new();
        let ms = models(name, n);
        for (mi, m) in ms.iter().enumerate() {
            combinations(m.size, n, &mut |xs| {
                let s = (m.encode)(xs);
                found.entry(s).or_insert_with(|| (mi, xs.to_vec()));
            });
        }
        let computed : BTreeSet<Structure> = types(t, n).into_iter().collect();
        let model_set : BTreeSet<Structure> = found.keys().cloned().collect();
        let age_ok = computed == model_set;
        all_ok &= age_ok;
        println!("{name}, n = {n}: types: {}, model: {}, equal: {age_ok}", computed.len(), model_set.len());
        if !age_ok {
            println!("  in the model only: {}; in types only: {}", model_set.difference(&computed).count(), computed.difference(&model_set).count());
        }
        // 2. The extensions at every position.
        let mut by_restriction : HashMap<(Structure, usize), BTreeSet<Structure>> = HashMap::new();
        for s in &model_set {
            for p in 0..n {
                let rest : Vec<usize> = (0..n).filter(|&q| q != p).collect();
                by_restriction.entry((s.induced(&rest), p)).or_default().insert(s.clone());
            }
        }
        let mut ext_ok = true;
        let mut cases = 0;
        for s in &previous {
            for pos in 0..n {
                let a : BTreeSet<Structure> = t.extensions(s, pos).into_iter().collect();
                let b = by_restriction.get(&(s.clone(), pos)).cloned().unwrap_or_default();
                cases += 1;
                if a != b {
                    ext_ok = false;
                    println!("  extensions differ at {s:?}, position {pos}: {} against {}", a.len(), b.len());
                }
            }
        }
        all_ok &= ext_ok;
        println!("  extensions at all positions agree with the model ({cases} cases): {ext_ok}");
        // 3. The closures.
        if n <= ncl {
            let mut cl_ok = true;
            let mut sub_cases = 0;
            for (s, (mi, xs)) in &found {
                let m = &ms[*mi];
                let y = (m.closure)(xs);
                let expected = (m.encode)(&y);
                let pos : Vec<usize> = xs.iter().map(|e| y.iter().position(|f| f == e).unwrap()).collect();
                let (big, emb) = closer.closure(s);
                if big != expected || emb != pos {
                    cl_ok = false;
                    println!("  closure differs at {s:?}: program {} points, model {} points", big.size(), y.len());
                    continue;
                }
                if y.len() <= 12 {
                    for mask in 0u32..(1u32 << y.len()) {
                        let sub : Vec<usize> = points_of(mask).iter().map(|&i| y[i]).collect();
                        let ysub = (m.closure)(&sub);
                        let want = mask_of(&ysub.iter().map(|e| y.iter().position(|f| f == e).unwrap()).collect::<Vec<_>>());
                        sub_cases += 1;
                        if closer.dcl_in(&big, mask) != want {
                            cl_ok = false;
                            println!("  dcl_in differs at {s:?}, subset {mask:b}");
                        }
                    }
                }
            }
            all_ok &= cl_ok;
            println!("  closures of all {} structures and dcl_in on {sub_cases} subsets agree with the model: {cl_ok}", found.len());
        }
        previous = model_set;
    }
    println!("{name}: all checks passed: {all_ok} ({:.1} s)", start.elapsed().as_secs_f64());
}
