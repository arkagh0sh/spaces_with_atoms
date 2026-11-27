//! The hypothesis of the conjecture: the structure is primitive on tuples.
//!
//! Let O be an orbit of increasing tuples of length m, given by a structure
//! P with m points. An equivalence relation on O that all automorphisms
//! preserve is a union of orbits of pairs of tuples (orbitals). An orbital is
//! a joint type of two copies of P. For a set J of coordinates, two tuples
//! are J-equal if they agree at the coordinates in J; this is an invariant
//! equivalence relation. The structure is *primitive on tuples of length m*
//! if every invariant equivalence relation on every such orbit is J-equality
//! for some J.
//!
//! The test is a finite computation: the invariant equivalence relations are
//! the sets of orbitals that contain the identity and are closed under
//! converse and composition. The composition of two orbitals is found from
//! the joint types of three copies of P.

use crate::structure::{mask_of, Structure};
use crate::theory::{joint_types, search_joint_types_where, types, Theory};
use std::collections::{BTreeSet, HashMap};

/// An orbit of pairs of tuples: the structure on the points of both tuples,
/// the points of the first tuple and the points of the second tuple.
pub type Orbital = (Structure, u32, u32);

/// The orbitals of the orbit given by `p`, with their compositions.
pub struct Orbitals<'a> {
    theory : &'a dyn Theory,
    m : usize,
    list : Vec<Orbital>,
    /// The joint structure of each orbital, with the two tuples.
    joints : Vec<(Structure, Vec<usize>, Vec<usize>)>,
    index : HashMap<Orbital, usize>,
    compositions : HashMap<(usize, usize), Vec<usize>>,
}

impl<'a> Orbitals<'a> {
    pub fn new(theory : &'a dyn Theory, p : &Structure) -> Self {
        let mut orbitals = Orbitals { theory, m : p.size(), list : Vec::new(), joints : Vec::new(), index : HashMap::new(), compositions : HashMap::new() };
        for joint in joint_types(theory, p, p) {
            let key = (joint.u.clone(), mask_of(&joint.s_points), mask_of(&joint.b_points));
            orbitals.index.insert(key.clone(), orbitals.list.len());
            orbitals.list.push(key);
            orbitals.joints.push((joint.u, joint.s_points, joint.b_points));
        }
        orbitals
    }

    /// The number of orbitals.
    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn orbital(&self, i : usize) -> &Orbital {
        &self.list[i]
    }

    /// The orbital of the pairs (a, a).
    pub fn identity(&self) -> usize {
        (0..self.len()).find(|&i| self.list[i].1 == self.list[i].2).expect("the identity is an orbital")
    }

    /// The orbital of the pairs (c, a) for the pairs (a, c) of the orbital i.
    pub fn converse(&self, i : usize) -> usize {
        let (u, first, second) = &self.list[i];
        self.index[&(u.clone(), *second, *first)]
    }

    /// The coordinates at which the two tuples of the orbital agree, as a
    /// set of numbers below m.
    pub fn agreement(&self, i : usize) -> u32 {
        let (_, first, second) = &self.joints[i];
        (0..self.m).filter(|&t| first[t] == second[t]).fold(0, |mask, t| mask | (1 << t))
    }

    /// The orbitals of the pairs of tuples that agree at the coordinates of
    /// `coordinates`.
    pub fn equality_on(&self, coordinates : u32) -> BTreeSet<usize> {
        (0..self.len()).filter(|&i| self.agreement(i) & coordinates == coordinates).collect()
    }

    /// The orbitals of the pairs (a, c) such that (a, b) is in the orbital i
    /// and (b, c) is in the orbital k, for some tuple b.
    ///
    /// Correctness: the structure on the points of a, b and c is a joint type
    /// of the structure on a and b and the structure on b and c, in which the
    /// two copies of b are the same points. The search visits all of them.
    pub fn compose(&mut self, i : usize, k : usize) -> Vec<usize> {
        if let Some(known) = self.compositions.get(&(i, k)) {
            return known.clone();
        }
        let m = self.m;
        let (u1, a1, b1) = self.joints[i].clone();
        let (u2, b2, c2) = self.joints[k].clone();
        let same_middle = |s_points : &[usize], b_points : &[usize]| (0..m).all(|t| s_points[b1[t]] == b_points[b2[t]]);
        let mut found : BTreeSet<usize> = BTreeSet::new();
        for j in 0..=u2.size().saturating_sub(m) {
            search_joint_types_where(self.theory, &u1, &u2, j, false, &same_middle, &mut |joint| {
                let a : Vec<usize> = a1.iter().map(|&x| joint.s_points[x]).collect();
                let c : Vec<usize> = c2.iter().map(|&x| joint.b_points[x]).collect();
                let mut points : Vec<usize> = a.iter().chain(&c).copied().collect();
                points.sort();
                points.dedup();
                let mark = |tuple : &[usize]| points.iter().enumerate().filter(|(_, p)| tuple.contains(p)).fold(0u32, |mask, (x, _)| mask | (1 << x));
                let key = (joint.u.induced(&points), mark(&a), mark(&c));
                found.insert(self.index[&key]);
                true
            });
        }
        let result : Vec<usize> = found.into_iter().collect();
        self.compositions.insert((i, k), result.clone());
        result
    }

    /// The smallest invariant equivalence relation that contains the given
    /// orbitals.
    pub fn closure(&mut self, generators : &BTreeSet<usize>) -> BTreeSet<usize> {
        let mut relation : BTreeSet<usize> = generators.clone();
        relation.insert(self.identity());
        for &i in generators {
            relation.insert(self.converse(i));
        }
        let mut done : BTreeSet<(usize, usize)> = BTreeSet::new();
        loop {
            // All orbitals: nothing can be added.
            if relation.len() == self.len() {
                return relation;
            }
            let pair = relation.iter().flat_map(|&i| relation.iter().map(move |&k| (i, k))).find(|pair| !done.contains(pair));
            let Some((i, k)) = pair else {
                return relation;
            };
            done.insert((i, k));
            for x in self.compose(i, k) {
                relation.insert(x);
                relation.insert(self.converse(x));
            }
        }
    }

    /// Whether the relation is J-equality for some set J of coordinates.
    ///
    /// Correctness: let J be the set of the coordinates at which all pairs of
    /// the relation agree. If the relation is K-equality for some K, then K
    /// is contained in J, so J-equality is contained in the relation. The
    /// relation is contained in J-equality by the choice of J.
    pub fn is_equality_on_coordinates(&self, relation : &BTreeSet<usize>) -> bool {
        let common = relation.iter().fold(u32::MAX, |mask, &i| mask & self.agreement(i)) & ((1u32 << self.m) - 1);
        *relation == self.equality_on(common)
    }

    /// An invariant equivalence relation on the orbit that is not J-equality
    /// for any J, if there is one.
    ///
    /// Correctness: every invariant equivalence relation is the join of the
    /// relations generated by its orbitals. So it is enough to test the
    /// relations generated by one orbital, and the joins of two relations
    /// that were found.
    pub fn exotic_relation(&mut self) -> Option<BTreeSet<usize>> {
        let mut relations : Vec<BTreeSet<usize>> = Vec::new();
        for i in 0..self.len() {
            // An orbital of a relation that was found generates a relation
            // inside it; the search still needs this smaller relation.
            let relation = self.closure(&BTreeSet::from([i]));
            if !self.is_equality_on_coordinates(&relation) {
                return Some(relation);
            }
            if !relations.contains(&relation) {
                relations.push(relation);
            }
        }
        // The joins. New relations are added until nothing changes.
        let mut first = 0;
        while first < relations.len() {
            for second in 0..first {
                let union : BTreeSet<usize> = relations[first].union(&relations[second]).copied().collect();
                let join = self.closure(&union);
                if !self.is_equality_on_coordinates(&join) {
                    return Some(join);
                }
                if !relations.contains(&join) {
                    relations.push(join);
                }
            }
            first += 1;
        }
        None
    }
}

/// The result of the test for one length of tuples.
#[derive(Clone, Debug)]
pub struct Primitivity {
    /// The number of orbits of increasing tuples.
    pub orbits : usize,
    /// The largest number of orbitals of an orbit.
    pub orbitals : usize,
    /// An orbit with an invariant equivalence relation that is not
    /// J-equality, and the orbitals of this relation.
    pub exotic : Option<(Structure, Vec<Orbital>)>,
}

/// Tests whether the structure is primitive on tuples of length `m`.
pub fn primitive_on_tuples(theory : &dyn Theory, m : usize) -> Primitivity {
    let orbits = types(theory, m);
    let mut result = Primitivity { orbits : orbits.len(), orbitals : 0, exotic : None };
    for p in orbits {
        let mut orbitals = Orbitals::new(theory, &p);
        result.orbitals = result.orbitals.max(orbitals.len());
        if let Some(relation) = orbitals.exotic_relation() {
            result.exotic = Some((p.clone(), relation.iter().map(|&i| orbitals.orbital(i).clone()).collect()));
            return result;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theories::{Ord, OrderedEquivalence, OrderedGraph, OrderedHypergraph, PartialOrderWithExtension, TwoOrders};

    /// For (Q, <) and pairs, the orbitals are the relative positions of two
    /// pairs. The composition of "same first point" with "same second point"
    /// gives every relative position.
    #[test]
    fn orbitals_of_the_dense_order() {
        let pair = &types(&Ord, 2)[0];
        let mut orbitals = Orbitals::new(&Ord, pair);
        // 1 with two points, 6 with three points, 6 with four points.
        assert_eq!(orbitals.len(), 13);
        let identity = orbitals.identity();
        assert_eq!(orbitals.agreement(identity), 0b11);
        assert_eq!(orbitals.compose(identity, identity), vec![identity]);
        for i in 0..orbitals.len() {
            assert_eq!(orbitals.compose(identity, i), vec![i]);
            assert_eq!(orbitals.converse(orbitals.converse(i)), i);
        }
        // Equality at the first coordinate: the identity and two more.
        let first = orbitals.equality_on(0b01);
        assert_eq!(first.len(), 3);
        assert_eq!(orbitals.closure(&first), first);
        assert!(orbitals.is_equality_on_coordinates(&first));
        let second = orbitals.equality_on(0b10);
        let both : BTreeSet<usize> = first.union(&second).copied().collect();
        assert!(!orbitals.is_equality_on_coordinates(&both));
        assert_eq!(orbitals.closure(&both).len(), 13);
    }

    /// The structures of the runs are primitive on tuples of length 1 and 2.
    /// The dense order also for length 3.
    #[test]
    fn primitive_structures() {
        for m in 1..=3 {
            assert!(primitive_on_tuples(&Ord, m).exotic.is_none(), "m = {m}");
        }
        let theories : [&dyn Theory; 4] = [&OrderedGraph, &TwoOrders, &PartialOrderWithExtension, &OrderedHypergraph];
        for theory in theories {
            assert!(primitive_on_tuples(theory, 1).exotic.is_none(), "{}", theory.name());
        }
        let pairs : [&dyn Theory; 3] = [&OrderedGraph, &TwoOrders, &PartialOrderWithExtension];
        for theory in pairs {
            assert!(primitive_on_tuples(theory, 2).exotic.is_none(), "{}", theory.name());
        }
    }

    /// The structure (Q, E, <) is not primitive on tuples of length 2
    /// either. The relation that is found is invariant and is not equality
    /// on coordinates: its pairs of tuples agree at no common coordinate,
    /// but it does not contain all orbitals.
    #[test]
    fn the_equivalence_relation_on_pairs() {
        let result = primitive_on_tuples(&OrderedEquivalence, 2);
        assert!(result.exotic.is_some());
        assert_eq!(result.orbits, 2);
    }

    /// The structure (Q, E, <) is not primitive on tuples of length 1: the
    /// relation E is an invariant equivalence relation.
    #[test]
    fn the_equivalence_relation_is_found() {
        let result = primitive_on_tuples(&OrderedEquivalence, 1);
        let (_, relation) = result.exotic.expect("E is an exotic relation");
        // The identity and the two orbitals of equivalent distinct points.
        assert_eq!(relation.len(), 3);
        assert!(relation.iter().all(|(u, _, _)| u.size() == 1 || u.holds(0, &[0, 1])));
    }
}
