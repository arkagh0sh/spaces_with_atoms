//! Tests of the sequence model of the convexly ordered binary branching
//! C-relation (file `c-relation.tex` of the repository, Section 1.3).
//!
//! The model. Heights are integers (in the text: rational numbers). A colouring
//! `side` maps every height to left or right. A *leaf* is a finite strictly
//! decreasing sequence of heights (the empty sequence is a leaf). A *node* is
//! a non-empty leaf sequence. For distinct leaves s and t, let r be their
//! longest common prefix and m the largest entry at the next position among
//! those that exist. The meet of s and t is the node r followed by m. The
//! leaf whose next entry is m *turns* at the meet. The order of the nodes,
//! the relation C and the order < of the leaves are as in the text.
//!
//! The program tests, on random finite sets of leaves:
//!   (a) < is a linear order;
//!   (b) for three distinct leaves exactly one of C(a; b, c), C(b; a, c),
//!       C(c; a, b) holds;
//!   (c) if C(a; b, c) holds, then a does not lie between b and c;
//!   (d) if C(a; b, c) holds, then C(a; d, c) or C(d; b, c) holds for every
//!       further leaf d (an axiom of C-relations);
//!   (e) the number of types of one new leaf over a set X of n leaves, realised
//!       by the leaves of a pool, is exactly 2 (2 n - 1). This is the number
//!       of ways to attach one new leaf to a planar binary tree with n leaves:
//!       2 n - 1 places (above each node or leaf) and 2 sides.
//!
//! Usage: crel_sequence_model [TRIALS] [SEED]

type Leaf = Vec<i64>;

fn side_is_left(height: i64) -> bool {
    height.rem_euclid(2) == 1
}

/// The meet of two distinct leaves, and whether the first leaf turns there.
fn meet(s: &Leaf, t: &Leaf) -> (Leaf, bool) {
    assert!(s != t);
    let mut i = 0;
    while i < s.len() && i < t.len() && s[i] == t[i] {
        i += 1;
    }
    let a = s.get(i).copied();
    let b = t.get(i).copied();
    let (m, first_turns) = match (a, b) {
        (Some(x), Some(y)) => {
            if x > y {
                (x, true)
            } else {
                (y, false)
            }
        }
        (Some(x), None) => (x, true),
        (None, Some(y)) => (y, false),
        (None, None) => unreachable!(),
    };
    let mut node: Leaf = s[..i].to_vec();
    node.push(m);
    (node, first_turns)
}

/// n1 <= n2 in the order of the nodes (n1 is below n2 or equal to it).
fn node_le(n1: &Leaf, n2: &Leaf) -> bool {
    let k = n2.len();
    if n1.len() < k {
        return false;
    }
    n1[..k - 1] == n2[..k - 1] && n1[k - 1] <= n2[k - 1]
}

fn node_lt(n1: &Leaf, n2: &Leaf) -> bool {
    n1 != n2 && node_le(n1, n2)
}

/// C(a; b, c) for pairwise distinct leaves.
fn c_rel(a: &Leaf, b: &Leaf, c: &Leaf) -> bool {
    let (bc, _) = meet(b, c);
    let (ab, _) = meet(a, b);
    node_lt(&bc, &ab)
}

/// s < t for distinct leaves.
fn less(s: &Leaf, t: &Leaf) -> bool {
    let (node, s_turns) = meet(s, t);
    let left = side_is_left(*node.last().unwrap());
    if s_turns {
        left
    } else {
        !left
    }
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// A random leaf with entries in `heights` and length at most `max_len`.
fn random_leaf(rng: &mut Rng, heights: &[i64], max_len: usize) -> Leaf {
    let len = rng.below(max_len as u64 + 1) as usize;
    let mut chosen: Vec<i64> = Vec::new();
    while chosen.len() < len.min(heights.len()) {
        let h = heights[rng.below(heights.len() as u64) as usize];
        if !chosen.contains(&h) {
            chosen.push(h);
        }
    }
    chosen.sort_by(|x, y| y.cmp(x));
    chosen
}

fn random_set(rng: &mut Rng, heights: &[i64], max_len: usize, size: usize) -> Vec<Leaf> {
    let mut set: Vec<Leaf> = Vec::new();
    let mut tries = 0;
    while set.len() < size && tries < 10_000 {
        let leaf = random_leaf(rng, heights, max_len);
        if !set.contains(&leaf) {
            set.push(leaf);
        }
        tries += 1;
    }
    set
}

/// All strictly decreasing sequences over `heights` (sorted increasingly)
/// of length at most `max_len`.
fn all_leaves(heights: &[i64], max_len: usize) -> Vec<Leaf> {
    let mut result: Vec<Leaf> = vec![Vec::new()];
    let mut frontier: Vec<Leaf> = vec![Vec::new()];
    for _ in 0..max_len {
        let mut next: Vec<Leaf> = Vec::new();
        for leaf in &frontier {
            for &h in heights {
                if leaf.last().map_or(true, |&last| h < last) {
                    let mut longer = leaf.clone();
                    longer.push(h);
                    next.push(longer);
                }
            }
        }
        result.extend(next.iter().cloned());
        frontier = next;
    }
    result
}

/// Tests (a) to (d) on one set. Returns the number of failures.
fn test_axioms(set: &[Leaf]) -> usize {
    let n = set.len();
    let mut failures = 0;
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            // (a) exactly one of s < t and t < s.
            if less(&set[i], &set[j]) == less(&set[j], &set[i]) {
                failures += 1;
            }
            for k in 0..n {
                if k == i || k == j {
                    continue;
                }
                // (a) transitivity.
                if less(&set[i], &set[j]) && less(&set[j], &set[k]) && !less(&set[i], &set[k]) {
                    failures += 1;
                }
                let (a, b, c) = (&set[i], &set[j], &set[k]);
                // (b) exactly one of the three statements.
                let count = [c_rel(a, b, c), c_rel(b, a, c), c_rel(c, a, b)]
                    .iter()
                    .filter(|&&x| x)
                    .count();
                if count != 1 {
                    failures += 1;
                }
                if c_rel(a, b, c) {
                    // (c) a is not between b and c.
                    let between = (less(b, a) && less(a, c)) || (less(c, a) && less(a, b));
                    if between {
                        failures += 1;
                    }
                    // (d) the axiom with a fourth leaf.
                    for l in 0..n {
                        if l == i || l == j || l == k {
                            continue;
                        }
                        let d = &set[l];
                        if !(c_rel(a, d, c) || c_rel(d, b, c)) {
                            failures += 1;
                        }
                    }
                }
            }
        }
    }
    failures
}

/// The type of a new leaf z over the set: its order relations and, for each
/// pair, which of the three statements holds.
fn type_over(z: &Leaf, set: &[Leaf]) -> Vec<u8> {
    let mut t: Vec<u8> = Vec::new();
    for x in set {
        t.push(less(z, x) as u8);
    }
    for i in 0..set.len() {
        for j in (i + 1)..set.len() {
            let (x, y) = (&set[i], &set[j]);
            let code = if c_rel(z, x, y) {
                0
            } else if c_rel(x, z, y) {
                1
            } else {
                2
            };
            t.push(code);
        }
    }
    t
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let trials: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(2000);
    let seed: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut rng = Rng(seed);

    // Part 1: the axioms (a) to (d) on random sets over all heights 0..=15.
    let fine: Vec<i64> = (0..=15).collect();
    let mut axiom_failures = 0;
    for _ in 0..trials {
        let size = 3 + rng.below(5) as usize;
        let set = random_set(&mut rng, &fine, 4, size);
        axiom_failures += test_axioms(&set);
    }
    println!("axioms (a)-(d): {} random sets, {} failures", trials, axiom_failures);

    // Part 2: the count (e). The set X uses the heights 4, 8, 12, 16 and
    // sequences of length at most 3. The pool uses all heights 0..=19 and
    // length at most 4, so every gap between two heights of X contains
    // heights of both sides.
    let coarse: Vec<i64> = vec![4, 8, 12, 16];
    let pool_heights: Vec<i64> = (0..=19).collect();
    let pool = all_leaves(&pool_heights, 4);
    let mut count_failures = 0;
    let mut sets_tested = 0;
    for _ in 0..(trials / 20).max(1) {
        let size = 1 + rng.below(5) as usize;
        let set = random_set(&mut rng, &coarse, 3, size);
        let n = set.len();
        let mut types: std::collections::BTreeSet<Vec<u8>> = std::collections::BTreeSet::new();
        for z in &pool {
            if set.contains(z) {
                continue;
            }
            types.insert(type_over(z, &set));
        }
        let expected = 2 * (2 * n - 1);
        sets_tested += 1;
        if types.len() != expected {
            count_failures += 1;
            println!("  set {:?}: {} types, expected {}", set, types.len(), expected);
        }
    }
    println!(
        "count (e): {} random sets, pool of {} leaves, {} failures",
        sets_tested,
        pool.len(),
        count_failures
    );

    // Part 3: a negative control. If the new leaf may use left heights only,
    // the count (e) must fail: fewer types occur.
    let set: Vec<Leaf> = vec![vec![], vec![8], vec![8, 4]];
    let mut types: std::collections::BTreeSet<Vec<u8>> = std::collections::BTreeSet::new();
    for z in &pool {
        if set.contains(z) || z.iter().any(|&h| !side_is_left(h)) {
            continue;
        }
        types.insert(type_over(z, &set));
    }
    println!(
        "control: pool restricted to left heights gives {} types over 3 leaves (full count is 10)",
        types.len()
    );

    if axiom_failures == 0 && count_failures == 0 {
        println!("PASS");
    } else {
        println!("FAIL");
        std::process::exit(1);
    }
}
