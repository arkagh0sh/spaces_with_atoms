//! Exact linear algebra over a field: Gaussian elimination with dense rows
//! and with sparse rows.

use crate::field::Field;
use std::collections::BTreeMap;

/// A set of independent rows in echelon form: every row has a pivot column,
/// where its first non-zero entry is 1, and the pivot columns are distinct.
/// A row can be non-zero at the pivot columns of rows with a larger pivot.
#[derive(Clone, Debug)]
pub struct Echelon<F : Field> {
    columns : usize,
    rows : Vec<Vec<F>>,
    /// The pivot column of each row.
    pivots : Vec<usize>,
    /// The row whose pivot is a given column.
    row_of_column : Vec<Option<usize>>,
}

impl<F : Field> Echelon<F> {
    pub fn new(columns : usize) -> Self {
        Echelon { columns, rows : Vec::new(), pivots : Vec::new(), row_of_column : vec![None; columns] }
    }

    pub fn columns(&self) -> usize {
        self.columns
    }

    /// The dimension of the span of the rows.
    pub fn rank(&self) -> usize {
        self.rows.len()
    }

    pub fn rows(&self) -> &[Vec<F>] {
        &self.rows
    }

    pub fn pivots(&self) -> &[usize] {
        &self.pivots
    }

    /// Subtracts multiples of the rows from `v`, so that `v` becomes zero at
    /// every pivot column. The result is zero if and only if `v` was in the
    /// span.
    ///
    /// Correctness: the columns are visited in increasing order. A row with
    /// pivot c is zero before c, so subtracting it does not change the
    /// columns visited before.
    pub fn reduce(&self, v : &mut [F]) {
        assert_eq!(v.len(), self.columns, "wrong number of columns");
        for c in 0..self.columns {
            if v[c].is_zero() {
                continue;
            }
            if let Some(r) = self.row_of_column[c] {
                let factor = v[c].clone();
                let row = &self.rows[r];
                for k in c..self.columns {
                    if !row[k].is_zero() {
                        v[k] = v[k].sub(&factor.mul(&row[k]));
                    }
                }
            }
        }
    }

    /// Adds `v` to the rows if it is not in their span. It returns whether the
    /// rank grew.
    pub fn insert(&mut self, mut v : Vec<F>) -> bool {
        self.reduce(&mut v);
        let Some(pivot) = v.iter().position(|x| !x.is_zero()) else {
            return false;
        };
        let inverse = v[pivot].inv();
        for x in v[pivot..].iter_mut() {
            if !x.is_zero() {
                *x = x.mul(&inverse);
            }
        }
        self.row_of_column[pivot] = Some(self.rows.len());
        self.pivots.push(pivot);
        self.rows.push(v);
        true
    }

    /// Whether `v` is in the span of the rows.
    pub fn contains(&self, v : &[F]) -> bool {
        let mut copy = v.to_vec();
        self.reduce(&mut copy);
        copy.iter().all(|x| x.is_zero())
    }

    /// A basis of the vectors of the span that are zero at all columns before
    /// `first`: the rows whose pivot is at least `first`.
    ///
    /// Correctness: such a row is zero before its pivot. Conversely, take a
    /// combination of rows that is zero before `first`, and the row with the
    /// smallest pivot c among the rows with a non-zero coefficient. The other
    /// rows of the combination are zero at c, so the combination is not zero
    /// at c. Hence c is at least `first`.
    pub fn rows_from_column(&self, first : usize) -> Vec<Vec<F>> {
        self.rows.iter().zip(&self.pivots).filter(|(_, p)| **p >= first).map(|(row, _)| row.clone()).collect()
    }
}

/// The span of `rows`, in echelon form.
pub fn span<F : Field>(rows : &[Vec<F>], columns : usize) -> Echelon<F> {
    let mut echelon = Echelon::new(columns);
    for row in rows {
        echelon.insert(row.clone());
    }
    echelon
}

/// A basis of the vectors x with r . x = 0 for every row r of `rows`.
///
/// Correctness: the rows are brought into reduced echelon form, where each
/// pivot column is zero in all other rows. Then the equation of a row with
/// pivot p gives x_p in terms of the free columns. For each free column f, the
/// solution with x_f = 1 and with 0 at the other free columns has
/// x_p = -r_f for the row r with pivot p.
pub fn nullspace<F : Field>(rows : &[Vec<F>], columns : usize) -> Vec<Vec<F>> {
    let echelon = span(rows, columns);
    // The rows in the order of their pivots.
    let mut order : Vec<usize> = (0..echelon.rank()).collect();
    order.sort_by_key(|&i| echelon.pivots[i]);
    let mut reduced : Vec<Vec<F>> = order.iter().map(|&i| echelon.rows[i].clone()).collect();
    let pivots : Vec<usize> = order.iter().map(|&i| echelon.pivots[i]).collect();
    // Clear each pivot column in the rows above, from the last row upwards.
    for i in (0..reduced.len()).rev() {
        for l in i + 1..reduced.len() {
            let factor = reduced[i][pivots[l]].clone();
            if !factor.is_zero() {
                let lower = reduced[l].clone();
                for k in pivots[l]..columns {
                    if !lower[k].is_zero() {
                        reduced[i][k] = reduced[i][k].sub(&factor.mul(&lower[k]));
                    }
                }
            }
        }
    }
    let mut is_pivot = vec![false; columns];
    for &p in &pivots {
        is_pivot[p] = true;
    }
    let mut basis = Vec::new();
    for f in (0..columns).filter(|&c| !is_pivot[c]) {
        let mut x = vec![F::zero(); columns];
        x[f] = F::one();
        for (row, &p) in reduced.iter().zip(&pivots) {
            x[p] = row[f].neg();
        }
        basis.push(x);
    }
    basis
}

/// The scalar product of two vectors of the same length.
pub fn dot<F : Field>(a : &[F], b : &[F]) -> F {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).fold(F::zero(), |sum, (x, y)| if x.is_zero() || y.is_zero() { sum } else { sum.add(&x.mul(y)) })
}

/// A sparse row: the non-zero entries, by coordinate.
pub type SparseRow<F> = BTreeMap<u32, F>;

/// A sparse vector: the non-zero entries, sorted by coordinate.
pub type Sorted<F> = Vec<(u32, F)>;

/// The vector `a + factor * b`, for a non-zero factor. The coordinates where
/// `b` is not zero and `a` is zero are pushed to `fill`.
fn combine<F : Field>(a : &[(u32, F)], b : &[(u32, F)], factor : &F, fill : &mut Vec<u32>) -> Sorted<F> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);
    while i < a.len() || j < b.len() {
        if j == b.len() || (i < a.len() && a[i].0 < b[j].0) {
            out.push(a[i].clone());
            i += 1;
        } else if i == a.len() || b[j].0 < a[i].0 {
            out.push((b[j].0, factor.mul(&b[j].1)));
            fill.push(b[j].0);
            j += 1;
        } else {
            let sum = a[i].1.add(&factor.mul(&b[j].1));
            if !sum.is_zero() {
                out.push((a[i].0, sum));
            }
            i += 1;
            j += 1;
        }
    }
    out
}

/// The quotient of the space of sparse vectors by the span of the rows that
/// were inserted.
///
/// Each coordinate is free or bound. A bound coordinate c has a normal form
/// n(c): a combination of free coordinates. The invariant is
///
/// ```text
/// span of the rows  =  span of the vectors e_c - n(c), for the bound c.
/// ```
///
/// So the free coordinates are a basis of the quotient, and the image of a
/// vector in the quotient is found by replacing each bound coordinate by its
/// normal form. A vector is in the span if and only if its image is zero.
///
/// The rows of the experiment are short, and there are many more rows than
/// coordinates. A new row binds the free coordinate that occurs in the fewest
/// normal forms; often this is a coordinate that no earlier row contains, and
/// then no normal form changes.
#[derive(Clone, Debug)]
pub struct Quotient<F : Field> {
    /// The normal form of each bound coordinate.
    normal : Vec<Option<Sorted<F>>>,
    /// For each free coordinate, the bound coordinates whose normal form
    /// contains it. The list may also contain other bound coordinates.
    users : Vec<Vec<u32>>,
    rank : usize,
}

impl<F : Field> Default for Quotient<F> {
    fn default() -> Self {
        Self::new()
    }
}

impl<F : Field> Quotient<F> {
    pub fn new() -> Self {
        Quotient { normal : Vec::new(), users : Vec::new(), rank : 0 }
    }

    /// The dimension of the span of the rows.
    pub fn rank(&self) -> usize {
        self.rank
    }

    fn normal_form(&self, c : u32) -> Option<&Sorted<F>> {
        self.normal.get(c as usize).and_then(|n| n.as_ref())
    }

    fn number_of_users(&self, c : u32) -> usize {
        self.users.get(c as usize).map_or(0, |u| u.len())
    }

    /// The image of `v` in the quotient: a combination of free coordinates.
    pub fn image(&self, v : &SparseRow<F>) -> Sorted<F> {
        let mut free : Sorted<F> = Vec::new();
        let mut bound : Sorted<F> = Vec::new();
        let mut fill = Vec::new();
        for (k, x) in v {
            match self.normal_form(*k) {
                None => free.push((*k, x.clone())),
                Some(n) => bound = combine(&bound, n, x, &mut fill),
            }
        }
        combine(&bound, &free, &F::one(), &mut fill)
    }

    /// Whether `v` is in the span of the rows.
    pub fn contains(&self, v : &SparseRow<F>) -> bool {
        self.image(v).is_empty()
    }

    /// Adds `v` to the rows. It returns whether the span grew.
    ///
    /// Correctness: let r be the image of `v`. Then `v - r` is in the span, so
    /// the new span is the old span plus r. Let c be a coordinate of r, and
    /// write r = r_c (e_c - m), where m does not contain c. The coordinate c
    /// becomes bound, with n(c) = m. An old normal form n(p) that contains c
    /// with the coefficient x is replaced by n(p) - x e_c + x m. This changes
    /// e_p - n(p) by a multiple of e_c - m, so the invariant holds, and all
    /// normal forms are again combinations of free coordinates.
    pub fn insert(&mut self, v : &SparseRow<F>) -> bool {
        let r = self.image(v);
        let Some(&(c, _)) = r.iter().min_by_key(|(k, _)| self.number_of_users(*k)) else {
            return false;
        };
        let value = &r.iter().find(|(k, _)| *k == c).unwrap().1;
        let factor = value.inv().neg();
        let m : Sorted<F> = r.iter().filter(|(k, _)| *k != c).map(|(k, x)| (*k, factor.mul(x))).collect();
        let size = r.last().unwrap().0 as usize + 1;
        if self.normal.len() < size {
            self.normal.resize(size, None);
            self.users.resize(size, Vec::new());
        }
        let users = std::mem::take(&mut self.users[c as usize]);
        let mut fill = Vec::new();
        for p in users {
            let Some(n) = self.normal[p as usize].as_mut() else {
                continue;
            };
            let Ok(at) = n.binary_search_by_key(&c, |(k, _)| *k) else {
                continue;
            };
            let (_, x) = n.remove(at);
            fill.clear();
            *n = combine(n, &m, &x, &mut fill);
            for &k in &fill {
                self.users[k as usize].push(p);
            }
        }
        for (k, _) in &m {
            self.users[*k as usize].push(c);
        }
        self.normal[c as usize] = Some(m);
        self.rank += 1;
        true
    }

    /// The image of the unit vector of the coordinate `c`.
    fn unit_image(&self, c : u32) -> Sorted<F> {
        match self.normal_form(c) {
            Some(n) => n.clone(),
            None => vec![(c, F::one())],
        }
    }

    /// A basis of the vectors u, with one entry for each of the given distinct
    /// coordinates, such that the sparse vector with these entries is in the
    /// span of the rows.
    ///
    /// Correctness: the sparse vector is in the span if and only if its image
    /// is zero. The image is the combination of the images of the unit
    /// vectors. So each free coordinate gives one linear condition on u.
    pub fn trace(&self, coordinates : &[u32]) -> Vec<Vec<F>> {
        let images : Vec<Sorted<F>> = coordinates.iter().map(|&c| self.unit_image(c)).collect();
        let mut free : Vec<u32> = images.iter().flat_map(|image| image.iter().map(|(k, _)| *k)).collect();
        free.sort();
        free.dedup();
        let entry = |image : &Sorted<F>, k : u32| image.binary_search_by_key(&k, |(c, _)| *c).map_or(F::zero(), |i| image[i].1.clone());
        let conditions : Vec<Vec<F>> = free.iter().map(|&k| images.iter().map(|image| entry(image, k)).collect()).collect();
        nullspace(&conditions, coordinates.len())
    }

    /// The dimension of `trace`.
    pub fn trace_dimension(&self, coordinates : &[u32]) -> usize {
        self.trace(coordinates).len()
    }

    /// A function f on the coordinates with f . r = 0 for every row r and
    /// f . v = 1, if `v` is not in the span; otherwise `None`. The function is
    /// given by its non-zero values.
    ///
    /// Correctness: let r be the image of `v`, and c a coordinate of r. Let
    /// f(x) be the coefficient of c in the image of x, divided by r_c. This is
    /// a linear function. It is zero on the span, because the image of a
    /// vector of the span is zero. And f(v) = r_c / r_c = 1.
    pub fn separating_function(&self, v : &SparseRow<F>) -> Option<SparseRow<F>> {
        let r = self.image(v);
        let (c, value) = r.iter().min_by_key(|(k, _)| self.number_of_users(*k))?;
        let scale = value.inv();
        let mut f : SparseRow<F> = BTreeMap::new();
        f.insert(*c, scale.clone());
        for &p in self.users.get(*c as usize).map_or(&[][..], |u| &u[..]) {
            let Some(n) = self.normal_form(p) else {
                continue;
            };
            if let Ok(at) = n.binary_search_by_key(c, |(k, _)| *k) {
                f.insert(p, n[at].1.mul(&scale));
            }
        }
        Some(f)
    }

    /// The number of free coordinates that occur in a normal form, and the
    /// total length of the normal forms. For measurements.
    pub fn sizes(&self) -> (usize, usize) {
        let mut free : Vec<u32> = self.normal.iter().flatten().flat_map(|n| n.iter().map(|(k, _)| *k)).collect();
        let total = free.len();
        free.sort();
        free.dedup();
        (free.len(), total)
    }
}

/// The scalar product of two sparse rows.
pub fn sparse_dot<F : Field>(a : &SparseRow<F>, b : &SparseRow<F>) -> F {
    let mut sum = F::zero();
    for (k, x) in a {
        if let Some(y) = b.get(k) {
            sum = sum.add(&x.mul(y));
        }
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::{Rng, F2, F3, F5, Q};

    fn random_matrix<F : Field>(rows : usize, columns : usize, rng : &mut Rng) -> Vec<Vec<F>> {
        (0..rows).map(|_| (0..columns).map(|_| if rng.below(3) == 0 { F::random(rng) } else { F::zero() }).collect()).collect()
    }

    /// Rank and nullity add up to the number of columns, and the vectors of
    /// the null space are orthogonal to the rows.
    fn check_nullspace<F : Field>(seed : u64) {
        let mut rng = Rng::new(seed);
        for _ in 0..200 {
            let (r, c) = (rng.below(6), 1 + rng.below(6));
            let matrix : Vec<Vec<F>> = random_matrix(r, c, &mut rng);
            let echelon = span(&matrix, c);
            let kernel = nullspace(&matrix, c);
            assert_eq!(echelon.rank() + kernel.len(), c);
            assert_eq!(span(&kernel, c).rank(), kernel.len());
            for x in &kernel {
                for row in &matrix {
                    assert!(dot(row, x).is_zero());
                }
            }
            for row in &matrix {
                assert!(echelon.contains(row));
            }
        }
    }

    #[test]
    fn nullspaces() {
        check_nullspace::<F2>(1);
        check_nullspace::<F3>(2);
        check_nullspace::<F5>(3);
        check_nullspace::<Q>(4);
    }

    /// The rows with a late pivot span the vectors of the span that vanish on
    /// the first columns: compare the dimension with the null space of the
    /// conditions.
    fn check_intersection<F : Field>(seed : u64) {
        let mut rng = Rng::new(seed);
        for _ in 0..200 {
            let (r, c) = (rng.below(6), 2 + rng.below(5));
            let first = rng.below(c);
            let matrix : Vec<Vec<F>> = random_matrix(r, c, &mut rng);
            let echelon = span(&matrix, c);
            let late = echelon.rows_from_column(first);
            for row in &late {
                assert!(row[..first].iter().all(|x| x.is_zero()));
                assert!(echelon.contains(row));
            }
            // dim (U ∩ V) = dim U + dim V - dim (U + V), with V the vectors
            // that are zero before `first`.
            let mut sum = echelon.clone();
            for k in first..c {
                let mut unit = vec![F::zero(); c];
                unit[k] = F::one();
                sum.insert(unit);
            }
            assert_eq!(late.len() + sum.rank(), echelon.rank() + (c - first));
        }
    }

    #[test]
    fn intersections_with_coordinate_subspaces() {
        check_intersection::<F2>(5);
        check_intersection::<F3>(6);
        check_intersection::<Q>(7);
    }

    /// The quotient agrees with the dense echelon form: the rank, membership,
    /// the trace on a set of coordinates, and the separating function.
    fn check_sparse<F : Field>(seed : u64) {
        let mut rng = Rng::new(seed);
        for round in 0..300 {
            let (r, c) = (rng.below(9), 2 + rng.below(7));
            let matrix : Vec<Vec<F>> = random_matrix(r, c, &mut rng);
            let dense = span(&matrix, c);
            let to_sparse = |row : &Vec<F>| -> SparseRow<F> { row.iter().enumerate().filter(|(_, x)| !x.is_zero()).map(|(k, x)| (k as u32, x.clone())).collect() };
            let mut sparse = Quotient::new();
            let mut grew = 0;
            for row in &matrix {
                if sparse.insert(&to_sparse(row)) {
                    grew += 1;
                }
            }
            assert_eq!(sparse.rank(), dense.rank());
            assert_eq!(grew, dense.rank());
            for row in &matrix {
                assert!(sparse.contains(&to_sparse(row)));
            }
            // The trace on the last coordinates, against the rows of the
            // dense form with a late pivot; then on a random set.
            let first = rng.below(c);
            let last : Vec<u32> = (first as u32..c as u32).collect();
            let trace = sparse.trace(&last);
            assert_eq!(trace.len(), dense.rows_from_column(first).len(), "round {round}");
            let chosen : Vec<u32> = (0..c as u32).filter(|_| rng.coin()).collect();
            for (coordinates, basis) in [(&last, trace), (&chosen, sparse.trace(&chosen))] {
                assert_eq!(span(&basis, coordinates.len()).rank(), basis.len());
                for u in &basis {
                    let mut v = vec![F::zero(); c];
                    for (k, x) in coordinates.iter().zip(u) {
                        v[*k as usize] = x.clone();
                    }
                    assert!(dense.contains(&v));
                }
            }
            // The dimension of the trace on a random set: dim (U ∩ V) =
            // dim U + dim V - dim (U + V), with V spanned by unit vectors.
            let mut sum = dense.clone();
            for &k in &chosen {
                let mut unit = vec![F::zero(); c];
                unit[k as usize] = F::one();
                sum.insert(unit);
            }
            assert_eq!(sparse.trace_dimension(&chosen) + sum.rank(), dense.rank() + chosen.len());
            for _ in 0..5 {
                let v : Vec<F> = (0..c).map(|_| F::random(&mut rng)).collect();
                let sv = to_sparse(&v);
                assert_eq!(sparse.contains(&sv), dense.contains(&v));
                match sparse.separating_function(&sv) {
                    None => assert!(dense.contains(&v)),
                    Some(f) => {
                        assert!(!dense.contains(&v));
                        assert_eq!(sparse_dot(&f, &sv), F::one());
                        for row in &matrix {
                            assert!(sparse_dot(&f, &to_sparse(row)).is_zero());
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn sparse_rows() {
        check_sparse::<F2>(8);
        check_sparse::<F3>(9);
        check_sparse::<F5>(10);
        check_sparse::<Q>(11);
    }
}
