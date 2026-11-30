//! Method C of the plan: membership by the theorem of Evans.
//!
//! D. M. Evans, Permutation modules for Ramsey structures (arXiv:2603.29606),
//! Theorem 2.8: let M be a Ramsey structure, W an invariant subspace, and u a
//! vector with support in a finite set S. Then
//!
//! ```text
//! u is in W   if and only if   Omega_S(u) is in Omega_S(W),
//! ```
//!
//! where Omega_S sums the coefficients of a vector over each orbit of the
//! pointwise stabiliser of S. The implication from left to right holds for
//! every structure, so the right-hand side always gives an upper bound.
//!
//! The orbits of d-sets over S are the isomorphism types of the structures on
//! S and the d-set, with S and the d-set marked. Omega_S(W) is spanned by the
//! images of one translate of each generator for each joint type of S and the
//! support of the generator (Evans, proof of Theorem 1.4).

use crate::field::Field;
use crate::linalg::{sparse_dot, Quotient, SparseRow};
use crate::local::{Generator, PointSet};
use crate::structure::{subsets, Structure};
use crate::theory::{search_joint_types, Theory};
use crate::window::embeddings;
use std::collections::HashMap;

/// An orbit of d-sets over S that is not a d-set of S: the structure on S and
/// the d-set, the points of S in it, and the points of the d-set in it.
type OrbitKey = (Structure, u32, u32);

/// The map Omega_S for a fixed structure S, with the numbering of the orbits
/// that have been seen. The d-sets of S have the first coordinates, in the
/// order of `subsets`.
pub struct Omega<'a> {
    s : &'a Structure,
    d : usize,
    inside : HashMap<PointSet, u32>,
    outside : HashMap<OrbitKey, u32>,
}

impl<'a> Omega<'a> {
    pub fn new(s : &'a Structure, d : usize) -> Self {
        let inside = subsets(s.size(), d).into_iter().enumerate().map(|(i, a)| (a, i as u32)).collect();
        Omega { s, d, inside, outside : HashMap::new() }
    }

    /// The number of coordinates of V_S.
    pub fn inside_coordinates(&self) -> usize {
        self.inside.len()
    }

    /// The number of orbits seen so far that are not d-sets of S.
    pub fn outside_coordinates(&self) -> usize {
        self.outside.len()
    }

    /// The coordinate of the orbit over S of the d-set `image` of the
    /// structure `u`, where `s_points` are the points of the copy of S in `u`.
    fn coordinate(&mut self, u : &Structure, s_points : &[usize], image : &[usize]) -> u32 {
        let rank_in_s = |p : usize| s_points.iter().position(|q| *q == p);
        if image.iter().all(|&p| rank_in_s(p).is_some()) {
            let set = image.iter().fold(0, |m, &p| m | (1 << rank_in_s(p).unwrap()));
            return self.inside[&set];
        }
        // The structure on S and the image, with both sets marked.
        let mut points : Vec<usize> = s_points.to_vec();
        points.extend(image.iter().filter(|&&p| rank_in_s(p).is_none()));
        points.sort();
        let mark = |set : &[usize]| points.iter().enumerate().filter(|(_, p)| set.contains(p)).fold(0u32, |m, (i, _)| m | (1 << i));
        let key = (u.induced(&points), mark(s_points), mark(image));
        let next = (self.inside.len() + self.outside.len()) as u32;
        *self.outside.entry(key).or_insert(next)
    }

    /// Omega_S of the translate of `g` to the points `b_points` of the
    /// structure `u`, where `s_points` are the points of the copy of S.
    pub fn row<F : Field>(&mut self, g : &Generator<F>, u : &Structure, s_points : &[usize], b_points : &[usize]) -> SparseRow<F> {
        debug_assert_eq!(u.induced(s_points), *self.s);
        debug_assert_eq!(u.induced(b_points), g.support);
        let mut row : SparseRow<F> = SparseRow::new();
        for (a, value) in &g.coefficients {
            debug_assert_eq!(a.count_ones() as usize, self.d);
            let image : Vec<usize> = b_points.iter().enumerate().filter(|(i, _)| (a >> *i) & 1 == 1).map(|(_, p)| *p).collect();
            let c = self.coordinate(u, s_points, &image);
            let sum = row.get(&c).map_or(value.clone(), |y| y.add(value));
            if sum.is_zero() {
                row.remove(&c);
            } else {
                row.insert(c, sum);
            }
        }
        row
    }

    /// The vector of V_S with the given dense coordinates, as a sparse row.
    pub fn inside_vector<F : Field>(&self, v : &[F]) -> SparseRow<F> {
        assert_eq!(v.len(), self.inside.len());
        v.iter().enumerate().filter(|(_, x)| !x.is_zero()).map(|(i, x)| (i as u32, x.clone())).collect()
    }
}

/// The span of Omega_S of the translates that were added, for a fixed
/// structure S.
pub struct OmegaSpan<'a, F : Field> {
    theory : &'a dyn Theory,
    s : &'a Structure,
    omega : Omega<'a>,
    quotient : Quotient<F>,
    /// The number of translates that were added.
    pub translates : usize,
}

/// The dimension of the trace is computed again after this number of rows.
const CHECK_EVERY : usize = 256;

impl<'a, F : Field> OmegaSpan<'a, F> {
    pub fn new(theory : &'a dyn Theory, s : &'a Structure, d : usize) -> Self {
        OmegaSpan { theory, s, omega : Omega::new(s, d), quotient : Quotient::new(), translates : 0 }
    }

    /// The number of orbits over S that were seen.
    pub fn orbits(&self) -> usize {
        self.omega.inside_coordinates() + self.omega.outside_coordinates()
    }

    /// The dimension of the span.
    pub fn rank(&self) -> usize {
        self.quotient.rank()
    }

    fn inside(&self) -> Vec<u32> {
        (0..self.omega.inside_coordinates() as u32).collect()
    }

    /// A basis of the vectors u of V_S with Omega_S(u) in the span. The
    /// coordinates are the d-sets of S.
    ///
    /// Correctness: for u in V_S, Omega_S(u) is u itself in the coordinates of
    /// the d-sets of S, and 0 in the other coordinates.
    pub fn basis(&self) -> Vec<Vec<F>> {
        self.quotient.trace(&self.inside())
    }

    /// The dimension of `basis`.
    pub fn dimension(&self) -> usize {
        self.quotient.trace_dimension(&self.inside())
    }

    /// Adds Omega_S of one translate of each generator for each joint type of
    /// S and the support of the generator. The joint types are visited by
    /// increasing number of new points.
    ///
    /// The search stops when the dimension of `basis` reaches `stop_at`, or
    /// when more than `limit` translates were added in this call. The result
    /// is whether all joint types were visited. If `sparse` is true, only
    /// the part of the joint types of `search_joint_types` is visited.
    pub fn add_joint_types(&mut self, generators : &[Generator<F>], sparse : bool, stop_at : Option<usize>, limit : usize) -> bool {
        let reached = |span : &Self| stop_at.is_some_and(|target| span.dimension() >= target);
        if reached(self) {
            return false;
        }
        let largest = generators.iter().map(|g| g.support.size()).max().unwrap_or(0);
        let (theory, s) = (self.theory, self.s);
        // The dimension is computed again when the span has grown and
        // enough rows were added since the last time.
        let (mut since_check, mut grown) = (0, false);
        let start = self.translates;
        for j in 0..=largest {
            for g in generators {
                let complete = search_joint_types(theory, s, &g.support, j, sparse, &mut |joint| {
                    let row = self.omega.row(g, &joint.u, &joint.s_points, &joint.b_points);
                    self.translates += 1;
                    since_check += 1;
                    grown |= self.quotient.insert(&row);
                    if self.translates - start > limit {
                        return false;
                    }
                    if grown && since_check >= CHECK_EVERY {
                        (since_check, grown) = (0, false);
                        return !reached(self);
                    }
                    true
                });
                if !complete {
                    return false;
                }
            }
            if j < largest && reached(self) {
                return false;
            }
        }
        true
    }

    /// Adds Omega_S of all translates of the generators inside the window
    /// `u`, where `s_points` are the points of the copy of S.
    pub fn add_window(&mut self, u : &Structure, s_points : &[usize], generators : &[Generator<F>]) {
        for g in generators {
            for embedding in embeddings(u, &g.support) {
                let row = self.omega.row(g, u, s_points, &embedding);
                self.translates += 1;
                self.quotient.insert(&row);
            }
        }
    }

    /// A function f on the orbits over S with f . r = 0 for every row r that
    /// was added and f . Omega_S(u) = 1, for a vector u of V_S; `None` if
    /// Omega_S(u) is in the span.
    pub fn separating_function(&self, u : &[F]) -> Option<SparseRow<F>> {
        self.quotient.separating_function(&self.omega.inside_vector(u))
    }

    /// Visits all joint types again and tests that `f` is zero on Omega_S of
    /// each translate. The numbering of the orbits is the same as before.
    pub fn vanishes_on_all_translates(&mut self, generators : &[Generator<F>], f : &SparseRow<F>) -> bool {
        let (theory, s) = (self.theory, self.s);
        for g in generators {
            for j in 0..=g.support.size() {
                // The search stops at the first translate on which `f` is
                // not zero. Then its result is false.
                let all_zero = search_joint_types(theory, s, &g.support, j, false, &mut |joint| {
                    let row = self.omega.row(g, &joint.u, &joint.s_points, &joint.b_points);
                    sparse_dot(f, &row).is_zero()
                });
                if !all_zero {
                    return false;
                }
            }
        }
        true
    }

    /// For measurements: the number of free coordinates in the normal forms
    /// and the total length of the normal forms.
    pub fn sizes(&self) -> (usize, usize) {
        self.quotient.sizes()
    }
}

/// The result of method C.
pub struct OmegaTrace<F : Field> {
    /// A basis of the vectors u of V_S with Omega_S(u) in the span of the rows
    /// that were visited. The coordinates are the d-sets of S.
    pub basis : Vec<Vec<F>>,
    /// Whether all joint types were visited. Then the span is Omega_S(W).
    pub complete : bool,
    /// The number of joint types that were visited.
    pub joint_types : usize,
    /// The number of orbits over S that were seen.
    pub orbits : usize,
}

/// Method C. The joint types are visited by increasing number of new points.
/// The search stops early when the dimension of the result reaches `stop_at`,
/// or when more than `limit` joint types were visited.
pub fn omega_trace<F : Field>(theory : &dyn Theory, generators : &[Generator<F>], s : &Structure, d : usize, stop_at : Option<usize>, limit : usize) -> OmegaTrace<F> {
    let mut span = OmegaSpan::new(theory, s, d);
    let complete = span.add_joint_types(generators, false, stop_at, limit);
    OmegaTrace { basis : span.basis(), complete, joint_types : span.translates, orbits : span.orbits() }
}

/// A certificate that a vector u of V_S is not in the subspace W generated by
/// the generators: a function f on the orbits over S, with f . Omega_S(t) = 0
/// for every translate t of a generator and f . Omega_S(u) = 1. The function
/// f, composed with Omega_S, is a linear function that is invariant under the
/// stabiliser of S, vanishes on W and does not vanish on u. This certificate
/// does not use the Ramsey property.
///
/// It returns `None` if Omega_S(u) is in Omega_S(W). The certificate is
/// checked again against all translates, by a second pass over the joint
/// types.
pub fn separation<F : Field>(theory : &dyn Theory, generators : &[Generator<F>], s : &Structure, d : usize, u : &[F]) -> Option<SparseRow<F>> {
    let mut span = OmegaSpan::new(theory, s, d);
    let complete = span.add_joint_types(generators, false, None, usize::MAX);
    assert!(complete);
    let f = span.separating_function(u)?;
    assert!(sparse_dot(&f, &span.omega.inside_vector(u)) == F::one(), "the function does not separate");
    assert!(span.vanishes_on_all_translates(generators, &f), "the function does not vanish on a translate");
    Some(f)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::{Rng, F2, F3, Q};
    use crate::linalg::span;
    use crate::theories::{Ord, OrderedGraph, TwoOrders};
    use crate::theory::{random_window, types};
    use crate::window::window_trace;

    fn binomial(n : usize, k : usize) -> usize {
        if k > n {
            return 0;
        }
        (0..k).fold(1, |b, i| b * (n - i) / (i + 1))
    }

    /// For (Q, <), the orbits of d-sets over a set with s points: choose j new
    /// points, their places, and the d - j old points. A generator that is one
    /// d-set visits all of them.
    #[test]
    fn numbers_of_orbits() {
        for d in 1..=3 {
            for s in 0..=4 {
                let structure = &types(&Ord, s)[0];
                let atom = Generator::new(&types(&Ord, d)[0], &[((1 << d) - 1, Q::one())]);
                let result = omega_trace(&Ord, &[atom], structure, d, None, usize::MAX);
                let expected : usize = (0..=d).map(|j| binomial(s, d - j) * binomial(s + j, j)).sum();
                assert_eq!(result.orbits, expected, "d = {d}, s = {s}");
                assert!(result.complete);
                // One d-set generates the full space.
                assert_eq!(result.basis.len(), binomial(s, d));
            }
        }
        // The number of the plan: d = 2 and four points.
        let four = &types(&Ord, 4)[0];
        let atom = Generator::new(&types(&Ord, 2)[0], &[(0b11, Q::one())]);
        assert_eq!(omega_trace(&Ord, &[atom], four, 2, None, usize::MAX).orbits, 41);
    }

    /// The three examples of `window.rs`, now decided exactly: the pair is in
    /// the subspace, although no translate lies inside the two points.
    #[test]
    fn exact_membership() {
        let pair = &types(&Ord, 2)[0];
        let g2 = Generator::new(&types(&Ord, 4)[0], &[(0b1001, F2::one()), (0b1010, F2::one()), (0b1100, F2::one())]);
        assert_eq!(omega_trace(&Ord, &[g2], pair, 2, None, usize::MAX).basis.len(), 1);
        let gq = Generator::new(&types(&Ord, 3)[0], &[(0b101, Q::one()), (0b110, Q::one())]);
        assert_eq!(omega_trace(&Ord, &[gq], pair, 2, None, usize::MAX).basis.len(), 1);
        // Over F_2, the pair (a, c) is not in the subspace generated by
        // (a, c) + (b, c): every translate has an even number of pairs with a
        // given second point.
        let g = Generator::new(&types(&Ord, 3)[0], &[(0b101, F2::one()), (0b110, F2::one())]);
        assert_eq!(omega_trace(&Ord, &[g.clone()], pair, 2, None, usize::MAX).basis.len(), 0);
        let f = separation(&Ord, &[g], pair, 2, &[F2::one()]);
        assert!(f.is_some());
    }

    /// A random generator with d + 1 points and a random structure S with
    /// d + 1 points.
    fn random_instance<F : Field>(theory : &dyn Theory, d : usize, rng : &mut Rng) -> Option<(Generator<F>, Structure)> {
        let supports = types(theory, d + 1);
        let support = &supports[rng.below(supports.len())];
        let coefficients : Vec<(PointSet, F)> = subsets(support.size(), d).into_iter().map(|a| (a, F::random(rng))).collect();
        let g = Generator::new(support, &coefficients);
        if g.is_zero() {
            return None;
        }
        Some((g, supports[rng.below(supports.len())].clone()))
    }

    /// Method B is contained in method C, and they agree for large windows,
    /// on random instances over three Ramsey structures. The rows of a
    /// window give a subspace between the two.
    fn compare<F : Field>(theory : &dyn Theory, d : usize, seed : u64) {
        let mut rng = Rng::new(seed);
        let mut reached = 0;
        let rounds = 12;
        for _ in 0..rounds {
            let Some((g, s)) = random_instance::<F>(theory, d, &mut rng) else {
                continue;
            };
            let exact = omega_trace(theory, &[g.clone()], &s, d, None, usize::MAX);
            assert!(exact.complete);
            let exact_span = span(&exact.basis, binomial(s.size(), d));
            let (u, s_points) = random_window(theory, &s, 9, &mut rng);
            let lower = window_trace(&u, &s_points, &[g.clone()], d);
            for v in &lower {
                assert!(exact_span.contains(v), "a certified vector is outside the exact answer");
            }
            if lower.len() == exact.basis.len() {
                reached += 1;
            }
            // The rows of the window: between the two.
            let mut partial = OmegaSpan::new(theory, &s, d);
            partial.add_window(&u, &s_points, &[g.clone()]);
            assert!(partial.dimension() >= lower.len());
            for v in partial.basis() {
                assert!(exact_span.contains(&v));
            }
            // An early stop gives the same dimension.
            let early = omega_trace(theory, &[g], &s, d, Some(exact.basis.len()), usize::MAX);
            assert_eq!(early.basis.len(), exact.basis.len());
        }
        assert!(reached * 2 >= rounds, "the windows reach the exact answer too rarely: {reached} of {rounds}");
    }

    #[test]
    fn windows_against_evans() {
        compare::<F2>(&Ord, 2, 1);
        compare::<F3>(&Ord, 2, 2);
        compare::<Q>(&Ord, 1, 3);
        compare::<F2>(&OrderedGraph, 2, 4);
        compare::<F3>(&TwoOrders, 2, 5);
        compare::<F2>(&TwoOrders, 1, 6);
    }

    /// The second pass finds a function that is not zero on a translate of an
    /// early block of the search, even if the function is zero on all later
    /// translates. Here (Q, <), d = 1, the generator is one point and S is one
    /// point; the translate at the point of S comes first in the search.
    #[test]
    fn second_pass_remembers_failures() {
        let point = &types(&Ord, 1)[0];
        let atom = Generator::new(point, &[(0b1, Q::one())]);
        let mut span = OmegaSpan::new(&Ord, point, 1);
        assert!(span.add_joint_types(&[atom.clone()], false, None, usize::MAX));
        // The function that is 1 at the point of S and 0 at the other orbits.
        let f : SparseRow<Q> = [(0u32, Q::one())].into_iter().collect();
        assert!(!span.vanishes_on_all_translates(&[atom.clone()], &f));
        // The zero function is zero on all translates.
        assert!(span.vanishes_on_all_translates(&[atom], &SparseRow::new()));
    }

    /// Every vector outside the result has a separating function, which is
    /// checked against all translates.
    #[test]
    fn separating_functions() {
        let mut rng = Rng::new(7);
        let mut separated = 0;
        for _ in 0..20 {
            let Some((g, s)) = random_instance::<F3>(&OrderedGraph, 2, &mut rng) else {
                continue;
            };
            let exact = omega_trace(&OrderedGraph, &[g.clone()], &s, 2, None, usize::MAX);
            let exact_span = span(&exact.basis, 3);
            let u : Vec<F3> = (0..3).map(|_| F3::random(&mut rng)).collect();
            let f = separation(&OrderedGraph, &[g], &s, 2, &u);
            assert_eq!(f.is_none(), exact_span.contains(&u));
            separated += f.is_some() as usize;
        }
        assert!(separated > 0);
    }
}
