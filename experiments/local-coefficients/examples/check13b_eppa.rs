//! Independent check of Theorem 3.4 of `proof/13b-eppa-counterexamples.md`
//! (EPPA for Z/p-two-graphs), written by the referee.
//!
//! The program does not use the map theta of the proof. It builds the base
//! of the structure B of valuation functions as a Z/p-two-graph c_B on the
//! set of fibres, checks that c_B is alternating and a cocycle on all
//! 4-sets, checks that the generic copy psi is an embedding of (X, c), and
//! then searches by backtracking, for every partial isomorphism phi of
//! (X, c), for an automorphism of (base B, c_B) that extends
//! psi phi psi^(-1).
//!
//! Usage: `check13b_eppa P N SEEDS` (random gain graphs on N points), and
//! `check13b_eppa control P N SEEDS`: the same search with B replaced by
//! (X, c) itself; failures are expected (a negative control).

use local_coefficients::field::Rng;
use std::env;

fn md(a : i64, p : i64) -> i64 {
    a.rem_euclid(p)
}

/// A finite Z/p-two-graph given by its values on all ordered triples.
struct TwoGraph {
    n : usize,
    p : i64,
    c : Vec<i64>,
}

impl TwoGraph {
    fn get(&self, x : usize, y : usize, z : usize) -> i64 {
        self.c[(x * self.n + y) * self.n + z]
    }

    fn from_fn(n : usize, p : i64, f : impl Fn(usize, usize, usize) -> i64) -> Self {
        let mut c = vec![0; n * n * n];
        for x in 0..n {
            for y in 0..n {
                for z in 0..n {
                    if x != y && y != z && x != z {
                        c[(x * n + y) * n + z] = md(f(x, y, z), p);
                    }
                }
            }
        }
        TwoGraph { n, p, c }
    }

    /// Alternating on all triples and a cocycle on all 4-tuples.
    fn check_two_graph(&self) -> bool {
        let n = self.n;
        let p = self.p;
        for x in 0..n {
            for y in 0..n {
                for z in 0..n {
                    if x == y || y == z || x == z {
                        continue;
                    }
                    let v = self.get(x, y, z);
                    if md(self.get(y, x, z) + v, p) != 0 || md(self.get(x, z, y) + v, p) != 0 {
                        return false;
                    }
                }
            }
        }
        for x in 0..n {
            for y in x + 1..n {
                for z in y + 1..n {
                    for w in z + 1..n {
                        let s = self.get(y, z, w) - self.get(x, z, w) + self.get(x, y, w)
                            - self.get(x, y, z);
                        if md(s, p) != 0 {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }
}

/// Backtracking search for an automorphism of t that extends the partial map
/// given by `fixed` (pairs (point, image)).
fn extend(t : &TwoGraph, fixed : &[(usize, usize)]) -> Option<Vec<usize>> {
    let n = t.n;
    let mut img = vec![usize::MAX; n];
    let mut used = vec![false; n];
    let mut order : Vec<usize> = Vec::new();
    for &(a, b) in fixed {
        if img[a] != usize::MAX || used[b] {
            return None;
        }
        img[a] = b;
        used[b] = true;
        order.push(a);
    }
    // consistency of the fixed part
    for i in 0..order.len() {
        for j in 0..order.len() {
            for k in 0..order.len() {
                let (a, b, c) = (order[i], order[j], order[k]);
                if a != b && b != c && a != c && t.get(a, b, c) != t.get(img[a], img[b], img[c]) {
                    return None;
                }
            }
        }
    }
    // Forward checking: dom[u] is the set of images of u that are consistent
    // with all triples (a, b, u) for assigned a, b.
    let mut dom : Vec<Vec<usize>> = vec![Vec::new(); n];
    for u in 0..n {
        if img[u] != usize::MAX {
            continue;
        }
        dom[u] = (0..n)
            .filter(|&x| {
                !used[x]
                    && order.iter().all(|&a| {
                        order.iter().all(|&b| a == b || t.get(a, b, u) == t.get(img[a], img[b], x))
                    })
            })
            .collect();
    }
    fn rec(t : &TwoGraph, order : &mut Vec<usize>, img : &mut Vec<usize>, dom : &Vec<Vec<usize>>) -> bool {
        // choose the unassigned point with the smallest domain
        let mut best : Option<usize> = None;
        for u in 0..t.n {
            if img[u] == usize::MAX && best.map_or(true, |b| dom[u].len() < dom[b].len()) {
                best = Some(u);
            }
        }
        let v = match best {
            None => return true,
            Some(v) => v,
        };
        for &w in &dom[v] {
            let mut nd = dom.clone();
            let mut dead = false;
            for u in 0..t.n {
                if img[u] != usize::MAX || u == v {
                    continue;
                }
                nd[u].retain(|&x| x != w && order.iter().all(|&a| t.get(a, v, u) == t.get(img[a], w, x)));
                if nd[u].is_empty() {
                    dead = true;
                    break;
                }
            }
            if dead {
                continue;
            }
            img[v] = w;
            order.push(v);
            if rec(t, order, img, &nd) {
                return true;
            }
            order.pop();
            img[v] = usize::MAX;
        }
        false
    }
    if rec(t, &mut order, &mut img, &dom) {
        Some(img)
    } else {
        None
    }
}

/// All partial isomorphisms of t, as lists of pairs.
fn partial_isos(t : &TwoGraph) -> Vec<Vec<(usize, usize)>> {
    let n = t.n;
    let mut out = Vec::new();
    for mask in 0u32..(1 << n) {
        let dom : Vec<usize> = (0..n).filter(|&i| mask >> i & 1 == 1).collect();
        let mut cur : Vec<(usize, usize)> = Vec::new();
        fn rec(t : &TwoGraph, dom : &[usize], cur : &mut Vec<(usize, usize)>, out : &mut Vec<Vec<(usize, usize)>>) {
            if cur.len() == dom.len() {
                out.push(cur.clone());
                return;
            }
            let a = dom[cur.len()];
            for b in 0..t.n {
                if cur.iter().any(|&(_, y)| y == b) {
                    continue;
                }
                let mut ok = true;
                for i in 0..cur.len() {
                    for j in 0..cur.len() {
                        if i != j {
                            let (x, fx) = cur[i];
                            let (y, fy) = cur[j];
                            if t.get(x, y, a) != t.get(fx, fy, b) {
                                ok = false;
                            }
                        }
                    }
                }
                if ok {
                    cur.push((a, b));
                    rec(t, dom, cur, out);
                    cur.pop();
                }
            }
        }
        rec(t, &dom, &mut cur, &mut out);
    }
    out
}

fn main() {
    let args : Vec<String> = env::args().collect();
    let control = args.len() > 1 && args[1] == "control";
    let off = if control { 2 } else { 1 };
    let p : i64 = args[off].parse().unwrap();
    let n : usize = args[off + 1].parse().unwrap();
    let seeds : u64 = args[off + 2].parse().unwrap();
    let mut total = 0usize;
    let mut failures = 0usize;
    for seed in 0..seeds {
        let mut rng = Rng::new(1000 + seed);
        // random gain graph e on n points
        let mut e = vec![vec![0i64; n]; n];
        for x in 0..n {
            for y in x + 1..n {
                let v = rng.below(p as usize) as i64;
                e[x][y] = v;
                e[y][x] = md(-v, p);
            }
        }
        let x = TwoGraph::from_fn(n, p, |a, b, c| e[b][c] - e[a][c] + e[a][b]);
        assert!(x.check_two_graph());
        let pis = partial_isos(&x);
        if control {
            let mut f = 0;
            for phi in &pis {
                if extend(&x, phi).is_none() {
                    f += 1;
                }
            }
            println!("control p = {p}, n = {n}, seed {seed}: {} partial isomorphisms of (X, c), {} do not extend to Aut(X, c)", pis.len(), f);
            continue;
        }
        // Base of B: fibres (E, [chi]) with chi(0) = 0 as normal form.
        // A fibre is (E, chi) with chi in (Z/p)^n, chi[0] = 0.
        let pn1 = (p as usize).pow((n - 1) as u32);
        let nb = n * pn1;
        let decode = |k : usize| -> (usize, Vec<i64>) {
            let ee = k / pn1;
            let mut r = k % pn1;
            let mut chi = vec![0i64; n];
            for j in 1..n {
                chi[j] = (r % p as usize) as i64;
                r /= p as usize;
            }
            (ee, chi)
        };
        let encode = |ee : usize, chi : &[i64]| -> usize {
            let mut r = 0usize;
            for j in (1..n).rev() {
                r = r * p as usize + md(chi[j] - chi[0], p) as usize;
            }
            ee * pn1 + r
        };
        // lambda_B on representatives: chi'(E) - chi(E')
        let lam = |u : &(usize, Vec<i64>), v : &(usize, Vec<i64>)| -> i64 { v.1[u.0] - u.1[v.0] };
        let fib : Vec<(usize, Vec<i64>)> = (0..nb).map(decode).collect();
        let base = TwoGraph::from_fn(nb, p, |a, b, c| {
            -(lam(&fib[a], &fib[b]) + lam(&fib[b], &fib[c]) + lam(&fib[c], &fib[a]))
        });
        let ok_tg = base.check_two_graph();
        // generic copy: chi_i(E_j) = lambda_Y(y_j, y_i) = e(x_i, x_j) for j < i, else 0
        let psi : Vec<usize> = (0..n)
            .map(|i| {
                let chi : Vec<i64> = (0..n).map(|j| if j < i { e[i][j] } else { 0 }).collect();
                encode(i, &chi)
            })
            .collect();
        let mut ok_emb = true;
        for a in 0..n {
            for b in 0..n {
                for c in 0..n {
                    if a != b && b != c && a != c && x.get(a, b, c) != base.get(psi[a], psi[b], psi[c]) {
                        ok_emb = false;
                    }
                }
            }
        }
        let mut f = 0;
        let mut gens : Vec<Vec<usize>> = Vec::new();
        for phi in &pis {
            let moved : Vec<(usize, usize)> = phi.iter().map(|&(a, b)| (psi[a], psi[b])).collect();
            match extend(&base, &moved) {
                Some(g) => {
                    // verify g
                    for a in 0..nb {
                        for b in 0..nb {
                            for c in 0..nb {
                                if a != b && b != c && a != c && base.get(a, b, c) != base.get(g[a], g[b], g[c]) {
                                    panic!("not an automorphism");
                                }
                            }
                        }
                    }
                    gens.push(g);
                }
                None => f += 1,
            }
        }
        // orbits of the group generated by the extensions (Lemma 3.9, Cor. 3.10)
        let mut parent : Vec<usize> = (0..nb).collect();
        fn find(par : &mut Vec<usize>, x : usize) -> usize {
            let mut r = x;
            while par[r] != r {
                r = par[r];
            }
            par[x] = r;
            r
        }
        for g in &gens {
            for a in 0..nb {
                let (ra, rb) = (find(&mut parent, a), find(&mut parent, g[a]));
                if ra != rb {
                    parent[ra] = rb;
                }
            }
        }
        let mut sizes = std::collections::BTreeMap::new();
        for a in 0..nb {
            let r = find(&mut parent, a);
            *sizes.entry(r).or_insert(0usize) += 1;
        }
        let nontrivial = (0..n).any(|a| (0..n).any(|b| (0..n).any(|cc| a != b && b != cc && a != cc && x.get(a, b, cc) != x.get(0, 1, 2) )))
            || (p > 2 && n >= 3 && x.get(0, 1, 2) != 0);
        let all_div = sizes.values().all(|&s| s % (p as usize) == 0);
        println!("    orbit sizes of the generated group: {:?}; c non-trivial on X: {nontrivial}; all orbit sizes divisible by p: {all_div}", sizes.values().collect::<Vec<_>>());
        total += pis.len();
        failures += f;
        println!(
            "p = {p}, n = {n}, seed {seed}: |base B| = {nb}, base is a Z/p-two-graph: {ok_tg}, psi embedding: {ok_emb}, partial isomorphisms: {}, without extension: {f}",
            pis.len()
        );
    }
    if !control {
        println!("total: {total} partial isomorphisms, {failures} without extension");
    }
}
