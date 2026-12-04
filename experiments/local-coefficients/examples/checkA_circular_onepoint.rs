//! Referee check A (report `proof/08-check-A.md`, Section 6).
//!
//! The structure A_1 of `rmk:conj-false` is a circular order with an
//! independent linear order. This program tests, by brute force on small
//! finite structures, the following one-point property (P), which the
//! report uses to show that A_1 has least supports for all lengths.
//!
//! (P) Let E be a finite set, let c, d be distinct points outside E, and let
//!     e be a point outside E such that the map that fixes E and sends c to
//!     e is an isomorphism. Then there is a new point * such that
//!       (alpha) the map that fixes E u {d} and sends c to * is an
//!               isomorphism, and
//!       (beta)  the map that fixes E u {c} and sends * to e is an
//!               isomorphism.
//!
//! The age of A_1 consists of all finite sets with a linear order and a
//! circular order, with no condition that connects them. So (P) for A_1 is
//! the following finite statement, for every such structure on E u {c, d, e}
//! (or on E u {c, d} if e = d): some one-point extension by * satisfies
//! (alpha) and (beta). The program checks this for |E| <= 3. As a negative
//! control, it runs the same test for a linear order with an independent
//! equivalence relation, where (P) fails.
//!
//! Usage: cargo run --release --example checkA_circular_onepoint [MAX_E]

/// A finite structure: `rank[x]` is the rank of x in the linear order. If
/// `circular`, then `pos[x]` is the position of x on the circle (the
/// circular order is the cyclic order of the positions). Otherwise `pos[x]`
/// is the class of x in an equivalence relation (negative control).
#[derive(Clone)]
struct Structure {
    rank: Vec<usize>,
    pos: Vec<usize>,
    circular: bool,
}

impl Structure {
    fn n(&self) -> usize {
        self.rank.len()
    }

    fn less(&self, x: usize, y: usize) -> bool {
        self.rank[x] < self.rank[y]
    }

    /// R(x, y, z) for distinct x, y, z: going around the circle from x, we
    /// meet y before z.
    fn circ(&self, x: usize, y: usize, z: usize) -> bool {
        let n = self.n();
        let dy = (self.pos[y] + n - self.pos[x]) % n;
        let dz = (self.pos[z] + n - self.pos[x]) % n;
        dy < dz
    }

    /// Is the map with `dom[i] -> img[i]` an isomorphism of the induced
    /// substructures? Both lists consist of distinct points.
    fn iso(&self, dom: &[usize], img: &[usize]) -> bool {
        let k = dom.len();
        for i in 0..k {
            for j in 0..k {
                if i != j && self.less(dom[i], dom[j]) != self.less(img[i], img[j]) {
                    return false;
                }
            }
        }
        if !self.circular {
            for i in 0..k {
                for j in 0..k {
                    if (self.pos[dom[i]] == self.pos[dom[j]]) != (self.pos[img[i]] == self.pos[img[j]]) {
                        return false;
                    }
                }
            }
            return true;
        }
        for i in 0..k {
            for j in 0..k {
                for l in 0..k {
                    if i != j && j != l && i != l
                        && self.circ(dom[i], dom[j], dom[l]) != self.circ(img[i], img[j], img[l])
                    {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// The structure with one new point (the last label) at rank `r` and, for
    /// a circular order, on the circle directly after the point at position
    /// `p` (p < n); for an equivalence relation, in the class `p` (p <= n; the
    /// class n is a new class).
    fn extend(&self, r: usize, p: usize) -> Structure {
        let mut rank: Vec<usize> = self.rank.iter().map(|&x| if x >= r { x + 1 } else { x }).collect();
        rank.push(r);
        if self.circular {
            let mut pos: Vec<usize> = self.pos.iter().map(|&x| if x > p { x + 1 } else { x }).collect();
            pos.push(p + 1);
            Structure { rank, pos, circular: true }
        } else {
            let mut pos = self.pos.clone();
            pos.push(p);
            Structure { rank, pos, circular: false }
        }
    }
}

/// All permutations of 0..n, as vectors.
fn permutations(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    for p in permutations(n - 1) {
        for i in 0..=p.len() {
            let mut q = p.clone();
            q.insert(i, n - 1);
            out.push(q);
        }
    }
    out
}

/// Checks (P) for all structures on E u {c, d, e} with |E| = k. If
/// `e_is_d`, then e = d and the structure has the points E u {c, d}.
/// Labels: E = 0..k, c = k, d = k + 1, e = k + 2 (or e = d).
/// Returns (number of configurations, number with a good extension).
fn check(k: usize, e_is_d: bool, circular: bool) -> (usize, usize) {
    let n = if e_is_d { k + 2 } else { k + 3 };
    let c = k;
    let d = k + 1;
    let e = if e_is_d { d } else { k + 2 };
    let star = n;
    let es: Vec<usize> = (0..k).collect();
    let ranks = permutations(n);
    // Circular orders: fix the position of point 0 at 0 (all cyclic orders
    // arise once in this way).
    let mut circles = Vec::new();
    if circular {
        for p in permutations(n - 1) {
            let mut pos = vec![0; n];
            for (i, &x) in p.iter().enumerate() {
                pos[i + 1] = x + 1;
            }
            circles.push(pos);
        }
    } else {
        // All functions from the points to classes 0..n (repetitions of
        // the same partition do not matter for the test).
        let mut f = vec![0; n];
        loop {
            circles.push(f.clone());
            let mut i = 0;
            while i < n && f[i] == n - 1 {
                f[i] = 0;
                i += 1;
            }
            if i == n {
                break;
            }
            f[i] += 1;
        }
    }
    let mut total = 0;
    let mut good = 0;
    for rank in &ranks {
        for pos in &circles {
            let s = Structure { rank: rank.clone(), pos: pos.clone(), circular };
            // Precondition: the map that fixes E and sends c to e.
            let mut dom0 = es.clone();
            dom0.push(c);
            let mut img0 = es.clone();
            img0.push(e);
            if !s.iso(&dom0, &img0) {
                continue;
            }
            total += 1;
            let mut found = false;
            let classes = if circular { n } else { n + 1 };
            'ext: for r in 0..=n {
                for p in 0..classes {
                    let t = s.extend(r, p);
                    // (alpha): fixes E u {d}, sends c to *.
                    let mut dom1 = es.clone();
                    dom1.push(d);
                    dom1.push(c);
                    let mut img1 = es.clone();
                    img1.push(d);
                    img1.push(star);
                    // (beta): fixes E u {c}, sends * to e.
                    let mut dom2 = es.clone();
                    dom2.push(c);
                    dom2.push(star);
                    let mut img2 = es.clone();
                    img2.push(c);
                    img2.push(e);
                    if t.iso(&dom1, &img1) && t.iso(&dom2, &img2) {
                        found = true;
                        break 'ext;
                    }
                }
            }
            if found {
                good += 1;
            }
        }
    }
    (total, good)
}

fn main() {
    let max_e: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(3);
    let mut all_good = true;
    for k in 0..=max_e {
        for &e_is_d in &[false, true] {
            let (total, good) = check(k, e_is_d, true);
            println!(
                "circular order: |E| = {}, {}: configurations {}, with a good extension {}",
                k,
                if e_is_d { "e = d" } else { "e new" },
                total,
                good
            );
            if good != total {
                all_good = false;
            }
        }
    }
    println!("circular order: property (P) holds in all tested cases: {}", all_good);
    // Negative control: a linear order with an independent equivalence
    // relation. (P) fails here, for example for E empty, c E d and e in
    // another class.
    for k in 0..=1 {
        let (total, good) = check(k, false, false);
        println!(
            "control (equivalence relation): |E| = {}, e new: configurations {}, with a good extension {}",
            k, total, good
        );
    }
}
