//! Finite ordered structures.
//!
//! A finite structure has the points 0, ..., n - 1. The relation `<` is the
//! order of the numbers, so it is not stored. The other relations are stored as
//! tables.
//!
//! An isomorphism between two such structures preserves `<`, so it is the
//! identity. Hence two structures are isomorphic if and only if they are equal:
//! a structure is the canonical form of its isomorphism type.

use std::fmt::{Debug, Formatter, Result};

/// A finite ordered structure. The table of a relation of arity a has n^a
/// bits; the tuple (t_0, ..., t_{a-1}) has the position t_0 + t_1 n + ... .
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Structure {
    n : usize,
    arities : Vec<usize>,
    tables : Vec<Vec<u64>>,
}

/// The number of 64-bit words for a table of `bits` bits.
fn words(bits : usize) -> usize {
    bits.div_ceil(64)
}

/// Calls `f` on every tuple of length `arity` of numbers smaller than `n`.
pub fn for_each_tuple(n : usize, arity : usize, mut f : impl FnMut(&[usize])) {
    if arity > 0 && n == 0 {
        return;
    }
    let mut t = vec![0usize; arity];
    loop {
        f(&t);
        let mut i = 0;
        loop {
            if i == arity {
                return;
            }
            t[i] += 1;
            if t[i] < n {
                break;
            }
            t[i] = 0;
            i += 1;
        }
    }
}

impl Structure {
    /// The structure with no points, for relations of the given arities.
    pub fn empty(arities : &[usize]) -> Self {
        Structure { n : 0, arities : arities.to_vec(), tables : arities.iter().map(|_| vec![0; 1]).collect() }
    }

    /// The structure with `n` points in which no relation holds.
    pub fn discrete(arities : &[usize], n : usize) -> Self {
        Structure {
            n,
            arities : arities.to_vec(),
            tables : arities.iter().map(|&a| vec![0; words(n.pow(a as u32)).max(1)]).collect(),
        }
    }

    pub fn size(&self) -> usize {
        self.n
    }

    pub fn arities(&self) -> &[usize] {
        &self.arities
    }

    fn position(&self, r : usize, tuple : &[usize]) -> usize {
        debug_assert_eq!(tuple.len(), self.arities[r], "wrong number of arguments");
        debug_assert!(tuple.iter().all(|&t| t < self.n), "a point is out of range");
        tuple.iter().rev().fold(0, |p, &t| p * self.n + t)
    }

    /// Whether the relation number `r` holds for `tuple`.
    pub fn holds(&self, r : usize, tuple : &[usize]) -> bool {
        let p = self.position(r, tuple);
        (self.tables[r][p / 64] >> (p % 64)) & 1 == 1
    }

    /// Sets the value of the relation number `r` at `tuple`.
    pub fn set(&mut self, r : usize, tuple : &[usize], value : bool) {
        let p = self.position(r, tuple);
        if value {
            self.tables[r][p / 64] |= 1u64 << (p % 64);
        } else {
            self.tables[r][p / 64] &= !(1u64 << (p % 64));
        }
    }

    /// The tuples for which the relation number `r` holds.
    pub fn tuples(&self, r : usize) -> Vec<Vec<usize>> {
        let mut out = Vec::new();
        for_each_tuple(self.n, self.arities[r], |t| {
            if self.holds(r, t) {
                out.push(t.to_vec());
            }
        });
        out
    }

    /// The structure with one more point at the position `pos`: the old points
    /// below `pos` keep their numbers, and the others are shifted by one. No
    /// tuple that contains the new point is in a relation.
    pub fn with_new_point(&self, pos : usize) -> Structure {
        assert!(pos <= self.n, "the position is out of range");
        let mut out = Structure::discrete(&self.arities, self.n + 1);
        let shift = |t : usize| if t < pos { t } else { t + 1 };
        let mut image = Vec::new();
        for r in 0..self.arities.len() {
            for_each_tuple(self.n, self.arities[r], |t| {
                if self.holds(r, t) {
                    image.clear();
                    image.extend(t.iter().map(|&x| shift(x)));
                    out.set(r, &image, true);
                }
            });
        }
        out
    }

    /// The substructure induced on `points`, which must be listed in
    /// increasing order. Its point number i is `points[i]`.
    pub fn induced(&self, points : &[usize]) -> Structure {
        debug_assert!(points.windows(2).all(|w| w[0] < w[1]), "the points must be increasing");
        let mut out = Structure::discrete(&self.arities, points.len());
        let mut image = Vec::new();
        for r in 0..self.arities.len() {
            for_each_tuple(points.len(), self.arities[r], |t| {
                image.clear();
                image.extend(t.iter().map(|&x| points[x]));
                if self.holds(r, &image) {
                    out.set(r, t, true);
                }
            });
        }
        out
    }

    /// The substructure induced on the points of the bit mask `mask`.
    pub fn induced_mask(&self, mask : u32) -> Structure {
        self.induced(&points_of(mask))
    }
}

/// The points of a bit mask, in increasing order.
pub fn points_of(mask : u32) -> Vec<usize> {
    (0..32).filter(|&i| (mask >> i) & 1 == 1).collect()
}

/// The bit mask of a set of points.
pub fn mask_of(points : &[usize]) -> u32 {
    points.iter().fold(0, |m, &p| m | (1u32 << p))
}

/// All bit masks with `k` bits among the lowest `n` bits, in increasing order
/// as numbers.
pub fn subsets(n : usize, k : usize) -> Vec<u32> {
    assert!(n <= 31, "at most 31 points");
    let mut out = Vec::new();
    if k > n {
        return out;
    }
    if k == 0 {
        out.push(0);
        return out;
    }
    // Gosper's hack: the next number with the same number of bits.
    let mut x : u32 = (1u32 << k) - 1;
    let limit : u32 = 1u32 << n;
    while x < limit {
        out.push(x);
        let c = x & x.wrapping_neg();
        let r = x + c;
        x = (((r ^ x) >> 2) / c) | r;
    }
    out
}

impl Debug for Structure {
    fn fmt(&self, f : &mut Formatter<'_>) -> Result {
        write!(f, "{} points", self.n)?;
        for r in 0..self.arities.len() {
            write!(f, "; R{} = {:?}", r, self.tuples(r))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tuples_are_all_visited() {
        let mut count = 0;
        for_each_tuple(3, 2, |_| count += 1);
        assert_eq!(count, 9);
        count = 0;
        for_each_tuple(4, 0, |t| {
            assert!(t.is_empty());
            count += 1
        });
        assert_eq!(count, 1);
        count = 0;
        for_each_tuple(0, 2, |_| count += 1);
        assert_eq!(count, 0);
    }

    #[test]
    fn subsets_are_counted() {
        assert_eq!(subsets(5, 2).len(), 10);
        assert_eq!(subsets(6, 3).len(), 20);
        assert_eq!(subsets(4, 0), vec![0]);
        assert_eq!(subsets(3, 3), vec![7]);
        assert!(subsets(2, 3).is_empty());
        assert!(subsets(6, 3).iter().all(|m| m.count_ones() == 3));
        assert_eq!(points_of(0b1011), vec![0, 1, 3]);
        assert_eq!(mask_of(&[0, 1, 3]), 0b1011);
    }

    /// A new point shifts the points above it, and the induced substructure
    /// on the old points is the old structure.
    #[test]
    fn new_point_and_induced_substructure() {
        let mut s = Structure::discrete(&[2, 1], 3);
        s.set(0, &[0, 2], true);
        s.set(0, &[2, 1], true);
        s.set(1, &[1], true);
        let t = s.with_new_point(1);
        assert_eq!(t.size(), 4);
        assert!(t.holds(0, &[0, 3]));
        assert!(t.holds(0, &[3, 2]));
        assert!(t.holds(1, &[2]));
        assert!(!t.holds(1, &[1]));
        assert_eq!(t.tuples(0).len(), 2);
        assert_eq!(t.induced(&[0, 2, 3]), s);
        assert_eq!(t.induced_mask(0b1101), s);
        // The induced substructure on two points.
        let u = s.induced(&[0, 2]);
        assert!(u.holds(0, &[0, 1]));
        assert_eq!(u.tuples(0).len(), 1);
        assert!(u.tuples(1).is_empty());
    }

    #[test]
    fn equality_is_isomorphism() {
        let mut a = Structure::discrete(&[2], 2);
        let mut b = Structure::discrete(&[2], 2);
        a.set(0, &[0, 1], true);
        b.set(0, &[1, 0], true);
        assert_ne!(a, b);
        b.set(0, &[1, 0], false);
        b.set(0, &[0, 1], true);
        assert_eq!(a, b);
    }
}
