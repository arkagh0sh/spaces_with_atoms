//! Theories: a homogeneous structure is given by its age.
//!
//! A theory has a signature (the arities of its relations besides `<`) and a
//! test `admits`, which says whether a finite ordered structure satisfies the
//! axioms. The finite structures that satisfy the axioms are the age. By
//! Fraisse's theorem, a homogeneous structure is determined by its age.
//!
//! This follows the symbolic atoms of Oligo-poly. The difference is that the
//! finite models are listed by a direct search, without a SAT solver.

use crate::field::Rng;
use crate::structure::{mask_of, points_of, subsets, Structure};

/// The tuples that one choice puts into the relations: pairs (relation, tuple).
pub type Choice = Vec<(usize, Vec<usize>)>;

/// A slot: the choices for a group of tuples that contain a new point.
pub type Slot = Vec<Choice>;

/// A theory of finite ordered structures. The implementation declares, and the
/// tests check on small structures, that the age is closed under
/// substructures and has the amalgamation property.
pub trait Theory : Send + Sync {
    /// A short name of the homogeneous structure.
    fn name(&self) -> &'static str;

    /// The arities of the relations besides `<`.
    fn arities(&self) -> Vec<usize>;

    /// Whether the structure satisfies the axioms.
    fn admits(&self, s : &Structure) -> bool;

    /// The slots for the new point `p` of `s`, in which no tuple that contains
    /// `p` is in a relation yet. Every structure of the age that extends the
    /// old points by `p` must come from exactly one choice in each slot.
    fn slots(&self, s : &Structure, p : usize) -> Vec<Slot>;

    /// Whether the homogeneous structure is a Ramsey structure. Then the
    /// criterion of Evans decides membership exactly.
    fn is_ramsey(&self) -> bool;

    /// All structures of the age that extend `s` by one new point at the
    /// position `pos`. Each one appears once, by the condition on `slots`.
    fn extensions(&self, s : &Structure, pos : usize) -> Vec<Structure> {
        self.restricted_extensions(s, pos, &|_| false)
    }

    /// The extensions of `s` by one new point at the position `pos` in which
    /// some slots have their first choice: the slots for which `first_only`
    /// is true. The argument of `first_only` is the set of the old points in
    /// the tuples of the slot, as numbers of the extension.
    fn restricted_extensions(&self, s : &Structure, pos : usize, first_only : &dyn Fn(&[usize]) -> bool) -> Vec<Structure> {
        let base = s.with_new_point(pos);
        let mut slots = self.slots(&base, pos);
        for slot in slots.iter_mut() {
            let mut points : Vec<usize> = slot.iter().flatten().flat_map(|(_, tuple)| tuple.iter().copied()).filter(|&q| q != pos).collect();
            points.sort();
            points.dedup();
            if first_only(&points) {
                slot.truncate(1);
            }
        }
        let mut out = Vec::new();
        let mut choice = vec![0usize; slots.len()];
        if slots.iter().any(|slot| slot.is_empty()) {
            return out;
        }
        loop {
            let mut candidate = base.clone();
            for (slot, &c) in slots.iter().zip(&choice) {
                for (r, tuple) in &slot[c] {
                    candidate.set(*r, tuple, true);
                }
            }
            if self.admits(&candidate) {
                out.push(candidate);
            }
            // The next combination of choices.
            let mut i = 0;
            loop {
                if i == slots.len() {
                    return out;
                }
                choice[i] += 1;
                if choice[i] < slots[i].len() {
                    break;
                }
                choice[i] = 0;
                i += 1;
            }
        }
    }

    /// A random structure of the age that extends `s` by one new point at the
    /// position `pos`, or `None` if the search finds none. The default tries
    /// random choices in the slots. A theory with strong axioms should give
    /// its own construction.
    fn random_extension(&self, s : &Structure, pos : usize, rng : &mut Rng) -> Option<Structure> {
        let base = s.with_new_point(pos);
        let slots = self.slots(&base, pos);
        if slots.iter().any(|slot| slot.is_empty()) {
            return None;
        }
        for _ in 0..200 {
            let mut candidate = base.clone();
            for slot in &slots {
                for (r, tuple) in &slot[rng.below(slot.len())] {
                    candidate.set(*r, tuple, true);
                }
            }
            if self.admits(&candidate) {
                return Some(candidate);
            }
        }
        None
    }
}

/// The empty structure of a theory.
pub fn empty_structure(theory : &dyn Theory) -> Structure {
    Structure::empty(&theory.arities())
}

/// All structures of the age with `k` points.
///
/// Correctness: a structure with k points restricts to a structure of the age
/// on its first k - 1 points (the age is closed under substructures), and it
/// extends this restriction by a new point at the last position. So each
/// structure appears once.
pub fn types(theory : &dyn Theory, k : usize) -> Vec<Structure> {
    let mut current = vec![empty_structure(theory)];
    for size in 0..k {
        current = current.iter().flat_map(|s| theory.extensions(s, size)).collect();
    }
    current
}

/// A joint type of two finite structures S and B: a structure `u` of the age
/// whose points are covered by a copy of S and a copy of B.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JointType {
    pub u : Structure,
    /// The points of the copy of S, in increasing order.
    pub s_points : Vec<usize>,
    /// The points of the copy of B, in increasing order.
    pub b_points : Vec<usize>,
}

/// Calls `f` on every joint type of `s` and `b` in which exactly `j` points of
/// the copy of `b` are outside the copy of `s`.
///
/// In the homogeneous structure, fix a copy of `s`. The joint types are the
/// orbits of the copies of `b` under the automorphisms that fix this copy of
/// `s` pointwise (in Oligo-poly: the orbits in the product of the two orbits).
///
/// Correctness: a joint type with n = |s| + j points is determined by the set
/// of its new points, by the set of points of `s` that belong to the copy of
/// `b`, and by the structure. The search goes through all these sets, and adds
/// the new points in increasing order; each structure of the age arises once
/// in this way, since the age is closed under substructures. A branch is cut as
/// soon as the points of the copy of `b` that are present do not induce the
/// right substructure of `b`; this is sound for the same reason.
pub fn for_each_joint_type(theory : &dyn Theory, s : &Structure, b : &Structure, j : usize, f : &mut dyn FnMut(&JointType)) {
    search_joint_types(theory, s, b, j, false, &mut |joint| {
        f(joint);
        true
    });
}

/// As `for_each_joint_type`, with two additions. The search stops when `f`
/// returns false; then the result is false. If `sparse` is true, only a part
/// of the joint types is visited: a slot of a new point has its first choice
/// (for most theories: no relation) if its tuples contain a point of the copy
/// of `s` outside the copy of `b`, and no point of both copies.
pub fn search_joint_types(theory : &dyn Theory, s : &Structure, b : &Structure, j : usize, sparse : bool, f : &mut dyn FnMut(&JointType) -> bool) -> bool {
    search_joint_types_where(theory, s, b, j, sparse, &|_, _| true, f)
}

/// As `search_joint_types`, for the joint types whose points satisfy a
/// condition. The arguments of `accept` are the points of the copy of `s` and
/// the points of the copy of `b`, both in increasing order.
pub fn search_joint_types_where(theory : &dyn Theory, s : &Structure, b : &Structure, j : usize, sparse : bool, accept : &dyn Fn(&[usize], &[usize]) -> bool, f : &mut dyn FnMut(&JointType) -> bool) -> bool {
    let (ns, nb) = (s.size(), b.size());
    if j > nb || nb - j > ns {
        return true;
    }
    let n = ns + j;
    for new_mask in subsets(n, j) {
        let all : u32 = if n == 0 { 0 } else { (1u32 << n) - 1 };
        let s_points = points_of(all & !new_mask);
        let new_points = points_of(new_mask);
        // The points of s that also belong to the copy of b.
        for shared in subsets(ns, nb - j) {
            let shared_points : Vec<usize> = points_of(shared).iter().map(|&i| s_points[i]).collect();
            let b_mask = new_mask | mask_of(&shared_points);
            let b_points = points_of(b_mask);
            if !accept(&s_points, &b_points) {
                continue;
            }
            // The copy of b restricted to the shared points must agree with s.
            let shared_in_b : Vec<usize> = shared_points.iter().map(|p| b_points.iter().position(|q| q == p).unwrap()).collect();
            if s.induced(&points_of(shared)) != b.induced(&shared_in_b) {
                continue;
            }
            let mut search = JointSearch { theory, b, s_points : &s_points, b_points : &b_points, new_points : &new_points, sparse, f };
            if !search.add(s.clone(), 0) {
                return false;
            }
        }
    }
    true
}

/// The search of `for_each_joint_type` for fixed sets of points.
struct JointSearch<'a> {
    theory : &'a dyn Theory,
    b : &'a Structure,
    s_points : &'a [usize],
    b_points : &'a [usize],
    new_points : &'a [usize],
    sparse : bool,
    f : &'a mut dyn FnMut(&JointType) -> bool,
}

impl JointSearch<'_> {
    /// `current` has the points of `s` and the first `t` new points. The
    /// result is false if the search must stop.
    fn add(&mut self, current : Structure, t : usize) -> bool {
        if t == self.new_points.len() {
            let joint = JointType { u : current, s_points : self.s_points.to_vec(), b_points : self.b_points.to_vec() };
            return (self.f)(&joint);
        }
        // All points below the new point are present, so its position in the
        // current structure is its final position.
        let position = self.new_points[t];
        // The final points that are present after this step.
        let present = |p : usize| !self.new_points[t + 1..].contains(&p);
        // The number of final points below p that are present after this step.
        let rank = |p : usize| p - self.new_points[t + 1..].iter().filter(|&&q| q < p).count();
        let b_present : Vec<usize> = (0..self.b_points.len()).filter(|&i| present(self.b_points[i])).collect();
        let b_current : Vec<usize> = b_present.iter().map(|&i| rank(self.b_points[i])).collect();
        let expected = self.b.induced(&b_present);
        // The points of both copies, and the points of the copy of s outside
        // the copy of b, in the current numbering.
        let shared : Vec<usize> = self.s_points.iter().filter(|p| self.b_points.contains(p)).map(|&p| rank(p)).collect();
        let outside : Vec<usize> = self.s_points.iter().filter(|p| !self.b_points.contains(p)).map(|&p| rank(p)).collect();
        let first_only = |points : &[usize]| self.sparse && points.iter().any(|q| outside.contains(q)) && !points.iter().any(|q| shared.contains(q));
        for extension in self.theory.restricted_extensions(&current, position, &first_only) {
            if extension.induced(&b_current) != expected {
                continue;
            }
            if !self.add(extension, t + 1) {
                return false;
            }
        }
        true
    }
}

/// All joint types of `s` and `b`.
pub fn joint_types(theory : &dyn Theory, s : &Structure, b : &Structure) -> Vec<JointType> {
    let mut out = Vec::new();
    for j in 0..=b.size() {
        for_each_joint_type(theory, s, b, j, &mut |joint| out.push(joint.clone()));
    }
    out
}

/// Whether the structures of the age with at most `max_size` points are closed
/// under substructures: removing one point of a structure of the age gives a
/// structure that `admits` accepts.
pub fn check_hereditary(theory : &dyn Theory, max_size : usize) -> bool {
    for k in 1..=max_size {
        for s in types(theory, k) {
            for p in 0..k {
                let rest : Vec<usize> = (0..k).filter(|&q| q != p).collect();
                if !theory.admits(&s.induced(&rest)) {
                    return false;
                }
            }
        }
    }
    true
}

/// The result of the test of amalgamation for one-point extensions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Amalgamation {
    /// Two one-point extensions of a common base always have a joint type.
    pub amalgamation : bool,
    /// They always have a joint type in which the two new points are distinct.
    pub strong : bool,
}

/// Tests amalgamation for all pairs of one-point extensions of all bases with
/// at most `max_base` points.
///
/// A joint type of two one-point extensions `x` and `y` of the base either has
/// one point more than the base (then x = y as structures, and the new points
/// are identified) or two points more.
pub fn check_one_point_amalgamation(theory : &dyn Theory, max_base : usize) -> Amalgamation {
    let mut result = Amalgamation { amalgamation : true, strong : true };
    for size in 0..=max_base {
        for base in types(theory, size) {
            // All one-point extensions, with the position of the new point.
            let mut extensions : Vec<(usize, Structure)> = Vec::new();
            for pos in 0..=size {
                for e in theory.extensions(&base, pos) {
                    extensions.push((pos, e));
                }
            }
            for (px, x) in &extensions {
                for (py, y) in &extensions {
                    // The new points are distinct: add the new point of y to x,
                    // below or above the new point of x.
                    let mut strong = false;
                    for (qx, qy) in two_positions(*px, *py) {
                        // qx and qy are the final positions of the two new points.
                        let position_of_y = qy;
                        for z in theory.extensions(x, position_of_y) {
                            let without_x : Vec<usize> = (0..size + 2).filter(|&p| p != qx).collect();
                            if z.induced(&without_x) == *y {
                                strong = true;
                            }
                        }
                    }
                    let identified = px == py && x == y;
                    if !strong {
                        result.strong = false;
                        if !identified {
                            result.amalgamation = false;
                        }
                    }
                }
            }
        }
    }
    result
}

/// The final positions (qx, qy) of two distinct new points, where the first
/// one has the position `px` and the second one the position `py` among the
/// points of the base alone. If px = py, the two orders of the new points give
/// two cases.
fn two_positions(px : usize, py : usize) -> Vec<(usize, usize)> {
    if px < py {
        vec![(px, py + 1)]
    } else if px > py {
        vec![(px + 1, py)]
    } else {
        vec![(px, px + 1), (px + 1, px)]
    }
}

/// A random structure of the age that extends `s` by one new point at the
/// position `pos`. Each slot has its preferred choice with probability
/// 1 - 1 / `rarity`, and a random other choice otherwise. The preferred choice
/// is the first choice (for most theories: no relation), or the last choice
/// if `dense` is true. So the structures have few relations, or few missing
/// relations, and the same small structures occur often.
pub fn sparse_extension(theory : &dyn Theory, s : &Structure, pos : usize, rarity : usize, dense : bool, rng : &mut Rng) -> Option<Structure> {
    let base = s.with_new_point(pos);
    let slots = theory.slots(&base, pos);
    if slots.iter().any(|slot| slot.is_empty()) {
        return None;
    }
    for _ in 0..50 {
        let mut candidate = base.clone();
        for slot in &slots {
            let preferred = if dense { slot.len() - 1 } else { 0 };
            // A random choice that is not the preferred one.
            let other = |rng : &mut Rng| (preferred + 1 + rng.below(slot.len() - 1)) % slot.len();
            let choice = if slot.len() == 1 || rng.below(rarity) != 0 { preferred } else { other(rng) };
            for (r, tuple) in &slot[choice] {
                candidate.set(*r, tuple, true);
            }
        }
        if theory.admits(&candidate) {
            return Some(candidate);
        }
    }
    theory.random_extension(s, pos, rng)
}

/// As `random_window`, with the extensions of `sparse_extension`.
pub fn sparse_window(theory : &dyn Theory, s : &Structure, extra : usize, rarity : usize, dense : bool, rng : &mut Rng) -> (Structure, Vec<usize>) {
    let mut current = s.clone();
    let mut s_points : Vec<usize> = (0..s.size()).collect();
    let mut added = 0;
    let mut failures = 0;
    while added < extra && failures < 50 {
        let pos = rng.below(current.size() + 1);
        match sparse_extension(theory, &current, pos, rarity, dense, rng) {
            Some(next) => {
                for p in s_points.iter_mut() {
                    if *p >= pos {
                        *p += 1;
                    }
                }
                current = next;
                added += 1;
            }
            None => failures += 1,
        }
    }
    (current, s_points)
}

/// A random structure of the age that contains `s`, with `extra` more points
/// (fewer if the search fails). It returns the structure and the points of the
/// copy of `s`, in increasing order.
pub fn random_window(theory : &dyn Theory, s : &Structure, extra : usize, rng : &mut Rng) -> (Structure, Vec<usize>) {
    let mut current = s.clone();
    let mut s_points : Vec<usize> = (0..s.size()).collect();
    let mut added = 0;
    let mut failures = 0;
    while added < extra && failures < 50 {
        let pos = rng.below(current.size() + 1);
        match theory.random_extension(&current, pos, rng) {
            Some(next) => {
                for p in s_points.iter_mut() {
                    if *p >= pos {
                        *p += 1;
                    }
                }
                current = next;
                added += 1;
            }
            None => failures += 1,
        }
    }
    (current, s_points)
}
