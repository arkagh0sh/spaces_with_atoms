//! Independent checks (by the referee) of Propositions 6.5 and 6.6 and of
//! Theorem 6.3 (1) of `proof/13b-eppa-counterexamples.md` (reading R2).
//!
//! Reading R2: Lin_F of d-sets; the local coefficient of v at an m-set b is
//! indexed by the orbits P of pairs (a, b) with a a d-set, b a subset of a,
//! and v_P(b) is the sum of v(a) over the a with (a, b) in P. In a
//! homogeneous structure, the orbit of (a, b) is the isomorphism type of the
//! finite structure on a with the subset b named. The program computes these
//! types by a canonical form (minimum over all orderings of a).
//!
//! Mode `p66 FIELD`: the random graph, d = 4, O = 4-sets inducing P_4. It
//! checks that w_0 (the five 4-subsets of C_5) has boundary 0, that the local
//! coefficients of v = u - pi(u) of Proposition 6.6 lie in the span of the
//! local coefficients of w_0 of the same orbit Q (a subspace of E_Q), and
//! that bd(v) is not 0.
//! Mode `p65 FIELD`: T_3, d = 3, O = 3-sets with c != 0, the vector a - a'.
//! Mode `o6 SEEDS`: Theorem 6.3 (1) on random finite two-graphs over F_2.
//! FIELD is one of 2, 3, 5, 7, q.

use local_coefficients::field::{F2, F3, F5, Field, Fp, Q, Rng};
use local_coefficients::linalg::span;
use std::collections::BTreeMap;
use std::env;

type F7 = Fp<7>;

fn perms(k : usize) -> Vec<Vec<usize>> {
    if k == 0 {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    for p in perms(k - 1) {
        for pos in 0..=p.len() {
            let mut q = p.clone();
            q.insert(pos, k - 1);
            out.push(q);
        }
    }
    out
}

fn sign(p : &[usize]) -> i64 {
    let mut s = 1;
    for i in 0..p.len() {
        for j in i + 1..p.len() {
            if p[i] > p[j] {
                s = -s;
            }
        }
    }
    s
}

/// A finite window of a homogeneous structure: `code(seq)` encodes the
/// relations among the points of the sequence `seq` (in this order).
trait Window {
    fn code(&self, seq : &[usize]) -> Vec<i64>;
}

struct Graph {
    adj : BTreeMap<(usize, usize), bool>,
}

impl Graph {
    fn new(edges : &[(usize, usize)]) -> Self {
        let mut adj = BTreeMap::new();
        for &(a, b) in edges {
            adj.insert((a, b), true);
            adj.insert((b, a), true);
        }
        Graph { adj }
    }
    fn e(&self, a : usize, b : usize) -> bool {
        *self.adj.get(&(a, b)).unwrap_or(&false)
    }
}

impl Window for Graph {
    fn code(&self, seq : &[usize]) -> Vec<i64> {
        let mut out = Vec::new();
        for i in 0..seq.len() {
            for j in i + 1..seq.len() {
                out.push(self.e(seq[i], seq[j]) as i64);
            }
        }
        out
    }
}

struct Zp {
    p : i64,
    gain : BTreeMap<(usize, usize), i64>,
}

impl Zp {
    fn e(&self, a : usize, b : usize) -> i64 {
        if let Some(v) = self.gain.get(&(a, b)) {
            *v
        } else if let Some(v) = self.gain.get(&(b, a)) {
            (-v).rem_euclid(self.p)
        } else {
            0
        }
    }
    fn c(&self, x : usize, y : usize, z : usize) -> i64 {
        (self.e(y, z) - self.e(x, z) + self.e(x, y)).rem_euclid(self.p)
    }
}

impl Window for Zp {
    fn code(&self, seq : &[usize]) -> Vec<i64> {
        let mut out = Vec::new();
        for i in 0..seq.len() {
            for j in i + 1..seq.len() {
                for k in j + 1..seq.len() {
                    out.push(self.c(seq[i], seq[j], seq[k]));
                }
            }
        }
        out
    }
}

/// Canonical type of (a, b): minimum over orderings of a of
/// (code of the ordered a, membership bits of b).
fn pair_type<W : Window>(w : &W, a : &[usize], b : &[usize]) -> Vec<i64> {
    let mut best : Option<Vec<i64>> = None;
    for p in perms(a.len()) {
        let seq : Vec<usize> = p.iter().map(|&i| a[i]).collect();
        let mut code = w.code(&seq);
        for x in &seq {
            code.push(b.contains(x) as i64);
        }
        if best.as_ref().map_or(true, |bb| code < *bb) {
            best = Some(code);
        }
    }
    best.unwrap()
}

fn subsets(a : &[usize]) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    for mask in 0u32..(1 << a.len()) {
        out.push((0..a.len()).filter(|&i| mask >> i & 1 == 1).map(|i| a[i]).collect());
    }
    out
}

fn sorted(mut v : Vec<usize>) -> Vec<usize> {
    v.sort();
    v
}

/// A vector on d-sets: sorted set -> coefficient (as an integer).
type Vect = BTreeMap<Vec<usize>, i64>;

/// Local coefficients of v at all subsets b of its atoms: (type of b) ->
/// (b -> (pair type -> value)).
fn local<W : Window>(w : &W, v : &Vect) -> BTreeMap<Vec<i64>, BTreeMap<Vec<usize>, BTreeMap<Vec<i64>, i64>>> {
    let mut out : BTreeMap<Vec<i64>, BTreeMap<Vec<usize>, BTreeMap<Vec<i64>, i64>>> = BTreeMap::new();
    for (a, &x) in v {
        if x == 0 {
            continue;
        }
        for b in subsets(a) {
            let qt = pair_type(w, &b, &[]);
            let pt = pair_type(w, a, &b);
            *out.entry(qt).or_default().entry(b.clone()).or_default().entry(pt).or_insert(0) += x;
        }
    }
    out
}

/// Oriented boundary: oriented (d-1)-faces as sorted sets with signs.
fn boundary(v : &Vect, orient : &dyn Fn(&[usize]) -> Vec<usize>) -> BTreeMap<Vec<usize>, i64> {
    let mut out : BTreeMap<Vec<usize>, i64> = BTreeMap::new();
    for (a, &x) in v {
        let o = orient(a);
        for i in 0..o.len() {
            let face : Vec<usize> = o.iter().enumerate().filter(|&(j, _)| j != i).map(|(_, &y)| y).collect();
            let s = sorted(face.clone());
            let perm : Vec<usize> = face.iter().map(|y| s.iter().position(|z| z == y).unwrap()).collect();
            let sg = sign(&perm) * if i % 2 == 0 { 1 } else { -1 };
            *out.entry(s).or_insert(0) += sg * x;
        }
    }
    out
}

fn nonzero<F : Field>(m : &BTreeMap<Vec<usize>, i64>) -> usize {
    m.values().filter(|&&x| !F::from_int(x).is_zero()).count()
}

/// Checks that every local coefficient of `v` lies in the span of the local
/// coefficients of the vectors in `ws` (same type of b). Returns the number
/// of failures.
fn check_in_span<F : Field, W : Window>(w : &W, ws : &[Vect], v : &Vect) -> usize {
    let mut lw = Vec::new();
    for x in ws {
        lw.push(local(w, x));
    }
    let lv = local(w, v);
    let mut fails = 0;
    for (qt, at_b) in &lv {
        // coordinates: all pair types seen for this qt
        let mut coords : Vec<Vec<i64>> = Vec::new();
        for l in lw.iter().chain(std::iter::once(&lv)) {
            if let Some(m) = l.get(qt) {
                for vals in m.values() {
                    for pt in vals.keys() {
                        if !coords.contains(pt) {
                            coords.push(pt.clone());
                        }
                    }
                }
            }
        }
        let row = |vals : &BTreeMap<Vec<i64>, i64>| -> Vec<F> {
            coords.iter().map(|c| F::from_int(*vals.get(c).unwrap_or(&0))).collect()
        };
        let mut rows = Vec::new();
        for l in &lw {
            if let Some(m) = l.get(qt) {
                for vals in m.values() {
                    rows.push(row(vals));
                }
            }
        }
        let ech = span(&rows, coords.len());
        for (b, vals) in at_b {
            let r = row(vals);
            if !ech.contains(&r) {
                fails += 1;
                println!("    not in span: b = {:?}, value {:?}", b, vals.values().collect::<Vec<_>>());
            }
        }
    }
    fails
}

fn p66<F : Field>() {
    // the window of Proposition 6.6, step 3
    let edges = [(0, 1), (0, 2), (0, 4), (0, 6), (1, 3), (3, 6), (2, 6), (2, 4), (1, 8), (6, 8)];
    // C_5 on 11..15, disjoint from the window
    let mut all : Vec<(usize, usize)> = edges.to_vec();
    for i in 0..5 {
        all.push((11 + i, 11 + (i + 1) % 5));
    }
    let g = Graph::new(&all);
    let path_order = |a : &[usize]| -> Vec<usize> {
        // a induces P_4; start at an end, walk
        let deg = |x : usize| a.iter().filter(|&&y| y != x && g.e(x, y)).count();
        let ends : Vec<usize> = a.iter().copied().filter(|&x| deg(x) == 1).collect();
        assert_eq!(ends.len(), 2, "not a path: {:?}", a);
        assert_eq!(a.iter().filter(|&&x| deg(x) == 2).count(), 2, "not a path: {:?}", a);
        let mut o = vec![ends[0]];
        while o.len() < 4 {
            let last = *o.last().unwrap();
            let nxt = a.iter().copied().find(|&y| !o.contains(&y) && g.e(last, y)).unwrap();
            o.push(nxt);
        }
        o
    };
    // w_0
    let mut w0 = Vect::new();
    for j in 0..5 {
        let a : Vec<usize> = (0..5).filter(|&i| i != j).map(|i| 11 + i).collect();
        path_order(&a);
        w0.insert(a, 1);
    }
    let bw0 = boundary(&w0, &path_order);
    println!("  {}: bd(w_0) has {} non-zero coefficients", F::field_name(), nonzero::<F>(&bw0));
    // u and v
    let sets : [(i64, [usize; 4]); 5] = [(-1, [2, 0, 1, 3]), (2, [4, 0, 1, 3]), (-1, [4, 0, 6, 3]), (-1, [1, 3, 6, 2]), (-1, [4, 2, 6, 3])];
    let mut v = Vect::new();
    for (coef, s) in sets.iter() {
        let o = path_order(s);
        // the order written in the file must be the path order or its reverse
        let rev : Vec<usize> = o.iter().rev().copied().collect();
        assert!(o == s.to_vec() || rev == s.to_vec(), "path order differs for {:?}", s);
        *v.entry(sorted(s.to_vec())).or_insert(0) += coef;
        let t : Vec<usize> = s.iter().map(|&x| if x == 3 { 8 } else { x }).collect();
        path_order(&t);
        *v.entry(sorted(t)).or_insert(0) -= coef;
    }
    let fails = check_in_span::<F, _>(&g, &[w0], &v);
    let bv = boundary(&v, &path_order);
    println!(
        "  {}: local coefficients of v outside the span of those of w_0: {}; bd(v) has {} non-zero coefficients; coefficient of bd(v) at {{0,1,3}}: {}",
        F::field_name(),
        fails,
        nonzero::<F>(&bv),
        F::from_int(*bv.get(&vec![0, 1, 3]).unwrap_or(&0))
    );
}

fn p65<F : Field>() {
    // gain graph: 0..3 with e(1,2) = e(1,3) = e(2,3) = 1; 4,5,6 with e(4,5) = 1
    let mut gain = BTreeMap::new();
    gain.insert((1, 2), 1);
    gain.insert((1, 3), 1);
    gain.insert((2, 3), 1);
    gain.insert((4, 5), 1);
    let t = Zp { p : 3, gain };
    for (x, y, z) in [(1, 2, 3), (0, 2, 3), (0, 1, 3), (0, 1, 2), (4, 5, 6)] {
        assert_eq!(t.c(x, y, z), 1);
    }
    let orient = |a : &[usize]| -> Vec<usize> {
        let (x, y, z) = (a[0], a[1], a[2]);
        match t.c(x, y, z) {
            1 => vec![x, y, z],
            2 => vec![y, x, z],
            _ => panic!("c = 0"),
        }
    };
    let mut w = Vect::new();
    w.insert(vec![1, 2, 3], 1);
    w.insert(vec![0, 2, 3], -1);
    w.insert(vec![0, 1, 3], 1);
    w.insert(vec![0, 1, 2], -1);
    let bw = boundary(&w, &orient);
    let mut v = Vect::new();
    v.insert(vec![0, 1, 2], 1);
    v.insert(vec![4, 5, 6], -1);
    let fails = check_in_span::<F, _>(&t, &[w], &v);
    let bv = boundary(&v, &orient);
    println!(
        "  {}: bd(w) non-zero coefficients {}; local coefficients of a - a' outside the span: {}; bd(a - a') non-zero coefficients {}",
        F::field_name(),
        nonzero::<F>(&bw),
        fails,
        nonzero::<F>(&bv)
    );
}

fn o6(seeds : u64) {
    for seed in 0..seeds {
        let mut rng = Rng::new(77 + seed);
        let n = 9;
        let mut e = vec![vec![0u8; n]; n];
        for x in 0..n {
            for y in x + 1..n {
                let b = rng.coin() as u8;
                e[x][y] = b;
                e[y][x] = b;
            }
        }
        let r = |x : usize, y : usize, z : usize| -> u8 { e[x][y] ^ e[x][z] ^ e[y][z] };
        // random cycle: sum of random triangles boundaries and 4-cycles
        let mut v = vec![vec![0u8; n]; n];
        for _ in 0..6 {
            let mut pts = Vec::new();
            while pts.len() < 3 {
                let x = rng.below(n - 2);
                if !pts.contains(&x) {
                    pts.push(x);
                }
            }
            for (a, b) in [(pts[0], pts[1]), (pts[0], pts[2]), (pts[1], pts[2])] {
                v[a][b] ^= 1;
                v[b][a] ^= 1;
            }
        }
        let phi = |q : usize| -> u8 {
            let mut s = 0u8;
            for x in 0..n {
                for y in x + 1..n {
                    if v[x][y] == 1 && q != x && q != y {
                        s ^= r(q, x, y);
                    }
                }
            }
            s
        };
        let vals : Vec<u8> = (0..n).map(phi).collect();
        let all_equal = vals.iter().all(|&s| s == vals[0]);
        println!("  seed {seed}: Phi_q(v) for q = 0..{}: {:?}; independent of q: {all_equal}", n - 1, vals);
    }
}

fn main() {
    let args : Vec<String> = env::args().collect();
    let mode = args[1].as_str();
    let fld = args.get(2).map(|s| s.as_str()).unwrap_or("q");
    match mode {
        "p66" => match fld {
            "2" => p66::<F2>(),
            "3" => p66::<F3>(),
            "5" => p66::<F5>(),
            "7" => p66::<F7>(),
            _ => p66::<Q>(),
        },
        "p65" => match fld {
            "2" => p65::<F2>(),
            "3" => p65::<F3>(),
            "5" => p65::<F5>(),
            "7" => p65::<F7>(),
            _ => p65::<Q>(),
        },
        "o6" => o6(fld.parse().unwrap_or(5)),
        _ => panic!("unknown mode"),
    }
}
