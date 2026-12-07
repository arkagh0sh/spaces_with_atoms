//! Finite checks for proof/13c-eppa-ramsey-literature.md.
//!
//! The program has no dependencies. It checks the finite combinatorial facts
//! that the proofs of the report use:
//!   (1) Lemma 2.4 and Lemma 2.6: for n <= 6, R(G) is a two-graph for every graph G,
//!       every two-graph is R(G) for some G, and two graphs with the same R differ
//!       by a switch.
//!   (2) Proposition 2.5: every graph G on 4 points whose two-graph has exactly two
//!       triples has an edge and a non-edge.
//!   (3) Lemma 5.1: for every linear extension of the 6-point partial order B, the
//!       incomparable pairs x < y are not all coloured the same way.
//!   (4) Lemma 5.2: the cyclic order (1,3,2,4) is not induced by < or by its reverse.
//!   (5) Proposition 2.2: the EPPA-witness construction for finite equivalence
//!       relations, checked on all equivalence relations with at most 4 points and
//!       all their partial automorphisms (the extension is built as in the proof and
//!       then verified to be an automorphism of C that extends p).
//!
//! Run: rustc -O examples/eppa13c_checks.rs -o /tmp/eppa13c && /tmp/eppa13c

fn pair_index(n: usize, i: usize, j: usize) -> usize {
    // index of the pair {i, j} with i < j among the pairs of [n]
    let (a, b) = if i < j { (i, j) } else { (j, i) };
    let mut idx = 0;
    for x in 0..a {
        idx += n - 1 - x;
    }
    idx + (b - a - 1)
}

fn triples(n: usize) -> Vec<[usize; 3]> {
    let mut v = Vec::new();
    for a in 0..n {
        for b in a + 1..n {
            for c in b + 1..n {
                v.push([a, b, c]);
            }
        }
    }
    v
}

/// Two-graph of the graph with edge mask g: bit t set iff triple t has an odd number of edges.
fn two_graph(n: usize, g: u64, tr: &[[usize; 3]]) -> u64 {
    let mut r = 0u64;
    for (t, &[a, b, c]) in tr.iter().enumerate() {
        let e = ((g >> pair_index(n, a, b)) & 1) + ((g >> pair_index(n, a, c)) & 1) + ((g >> pair_index(n, b, c)) & 1);
        if e % 2 == 1 {
            r |= 1 << t;
        }
    }
    r
}

fn is_two_graph(n: usize, r: u64, tr: &[[usize; 3]]) -> bool {
    let idx = |s: [usize; 3]| tr.iter().position(|&t| t == s).unwrap();
    for a in 0..n {
        for b in a + 1..n {
            for c in b + 1..n {
                for d in c + 1..n {
                    let cnt = [[a, b, c], [a, b, d], [a, c, d], [b, c, d]]
                        .iter()
                        .map(|&s| (r >> idx(s)) & 1)
                        .sum::<u64>();
                    if cnt % 2 == 1 {
                        return false;
                    }
                }
            }
        }
    }
    true
}

fn switch(n: usize, g: u64, s: u64) -> u64 {
    let mut h = g;
    for i in 0..n {
        for j in i + 1..n {
            if ((s >> i) & 1) != ((s >> j) & 1) {
                h ^= 1 << pair_index(n, i, j);
            }
        }
    }
    h
}

fn check_two_graphs() {
    for n in 3..=6 {
        let tr = triples(n);
        let np = n * (n - 1) / 2;
        let mut by_r: std::collections::HashMap<u64, Vec<u64>> = std::collections::HashMap::new();
        for g in 0..(1u64 << np) {
            let r = two_graph(n, g, &tr);
            assert!(is_two_graph(n, r, &tr), "R(G) is not a two-graph");
            by_r.entry(r).or_default().push(g);
        }
        // every two-graph is some R(G)
        let mut n_two_graphs = 0;
        for r in 0..(1u64 << tr.len()) {
            if is_two_graph(n, r, &tr) {
                n_two_graphs += 1;
                assert!(by_r.contains_key(&r), "two-graph not represented");
            }
        }
        // graphs with the same two-graph differ by a switch
        let mut ok = true;
        for gs in by_r.values() {
            let g0 = gs[0];
            for &g in gs {
                if !(0..(1u64 << n)).any(|s| switch(n, g0, s) == g) {
                    ok = false;
                }
            }
        }
        assert!(ok);
        println!(
            "(1) n = {}: {} graphs, {} two-graphs, all represented, switching classes = fibres: ok",
            n,
            1u64 << np,
            n_two_graphs
        );
    }
}

fn check_four_point() {
    let n = 4;
    let tr = triples(n);
    let mut count = 0;
    for g in 0..(1u64 << 6) {
        let r = two_graph(n, g, &tr);
        if r.count_ones() == 2 {
            count += 1;
            assert!(g != 0 && g != 63, "complete or empty graph with two triples");
        }
    }
    println!("(2) graphs on 4 points whose two-graph has exactly 2 triples: {}; none is complete or empty: ok", count);
}

fn permutations(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    for p in permutations(n - 1) {
        for pos in 0..=p.len() {
            let mut q = p.clone();
            q.insert(pos, n - 1);
            out.push(q);
        }
    }
    out
}

fn check_poset() {
    // points 0..6 = x1 y1 z1 x2 y2 z2 in the order <; z1 <_P x1 and x2 <_P z2.
    let less_p = |a: usize, b: usize| (a == 2 && b == 0) || (a == 3 && b == 5);
    let comparable = |a: usize, b: usize| less_p(a, b) || less_p(b, a);
    let mut n_ext = 0;
    for perm in permutations(6) {
        // perm lists the points in the order of the linear extension
        let mut pos = [0usize; 6];
        for (i, &p) in perm.iter().enumerate() {
            pos[p] = i;
        }
        if !(pos[2] < pos[0] && pos[3] < pos[5]) {
            continue;
        }
        n_ext += 1;
        let mut red = 0;
        let mut blue = 0;
        for a in 0..6 {
            for b in a + 1..6 {
                if !comparable(a, b) {
                    if pos[a] < pos[b] {
                        red += 1
                    } else {
                        blue += 1
                    }
                }
            }
        }
        assert!(red > 0 && blue > 0, "monochromatic linear extension");
    }
    println!("(3) linear extensions of the 6-point poset B: {}; none makes the incomparable pairs monochromatic: ok", n_ext);
}

fn cyc_of_order(seq: &[usize]) -> std::collections::BTreeSet<(usize, usize, usize)> {
    // all cyclic triples (a,b,c) such that a, b, c occur in this cyclic order
    let n = seq.len();
    let mut s = std::collections::BTreeSet::new();
    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                if i != j && j != k && i != k {
                    let (a, b, c) = (seq[i], seq[j], seq[k]);
                    // cyclic order i -> j -> k
                    let d1 = (j + n - i) % n;
                    let d2 = (k + n - i) % n;
                    if d1 < d2 {
                        s.insert((a, b, c));
                    }
                }
            }
        }
    }
    s
}

fn check_circular() {
    let target = cyc_of_order(&[1, 3, 2, 4]);
    let up = cyc_of_order(&[1, 2, 3, 4]);
    let down = cyc_of_order(&[4, 3, 2, 1]);
    assert!(target != up && target != down);
    println!("(4) the cyclic order (1,3,2,4) differs from the cyclic orders of < and of >: ok");
}

/// Equivalence relations on [m] as class labels in restricted growth form.
fn set_partitions(m: usize) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    fn rec(m: usize, cur: &mut Vec<usize>, maxl: usize, out: &mut Vec<Vec<usize>>) {
        if cur.len() == m {
            out.push(cur.clone());
            return;
        }
        for l in 0..=maxl {
            cur.push(l);
            rec(m, cur, if l == maxl { maxl + 1 } else { maxl }, out);
            cur.pop();
        }
    }
    let mut cur = Vec::new();
    rec(m, &mut cur, 0, &mut out);
    out
}

fn check_equivalence_eppa() {
    // K_(n,k) for n, k in {2, 3, omega}; omega is encoded as usize::MAX.
    let omega = usize::MAX;
    let mut checked = 0u64;
    for &(nn, kk) in &[(omega, omega), (2, omega), (omega, 2), (3, 3), (2, 2)] {
        for m in 1..=4 {
            for lab in set_partitions(m) {
                let ncls = lab.iter().max().unwrap() + 1;
                let mut sizes = vec![0usize; ncls];
                for &l in &lab {
                    sizes[l] += 1;
                }
                if ncls > nn || sizes.iter().any(|&s| s > kk) {
                    continue; // B not in K_(n,k)
                }
                let s = if kk == omega { m } else { kk };
                let t = if nn == omega { m } else { nn };
                // C has points (class c, slot i); B's point x is (lab[x], rank of x in its class)
                let mut rank = vec![0usize; m];
                let mut seen = vec![0usize; ncls];
                for x in 0..m {
                    rank[x] = seen[lab[x]];
                    seen[lab[x]] += 1;
                }
                let emb = |x: usize| (lab[x], rank[x]);
                // all partial automorphisms p of B: injective partial maps preserving E both ways
                let maps = partial_injections(m);
                for p in maps {
                    // p[x] = Some(y)
                    let dom: Vec<usize> = (0..m).filter(|&x| p[x].is_some()).collect();
                    let mut ok = true;
                    for &x in &dom {
                        for &y in &dom {
                            let e1 = lab[x] == lab[y];
                            let e2 = lab[p[x].unwrap()] == lab[p[y].unwrap()];
                            if e1 != e2 {
                                ok = false;
                            }
                        }
                    }
                    if !ok {
                        continue;
                    }
                    // build sigma on classes as in the proof
                    let mut sigma: Vec<Option<usize>> = vec![None; t];
                    for &x in &dom {
                        sigma[lab[x]] = Some(lab[p[x].unwrap()]);
                    }
                    let used: Vec<usize> = sigma.iter().flatten().cloned().collect();
                    let mut free: Vec<usize> = (0..t).filter(|c| !used.contains(c)).collect();
                    for c in 0..t {
                        if sigma[c].is_none() {
                            sigma[c] = Some(free.remove(0));
                        }
                    }
                    // build g on C
                    let mut g = std::collections::HashMap::new();
                    for c in 0..t {
                        let tc = sigma[c].unwrap();
                        let mut taken = vec![false; s];
                        let mut fixed = vec![None; s];
                        for &x in &dom {
                            if lab[x] == c {
                                let (_, i) = emb(x);
                                let (c2, j) = emb(p[x].unwrap());
                                assert_eq!(c2, tc);
                                fixed[i] = Some(j);
                                taken[j] = true;
                            }
                        }
                        let mut rest: Vec<usize> = (0..s).filter(|&j| !taken[j]).collect();
                        for i in 0..s {
                            let j = match fixed[i] {
                                Some(j) => j,
                                None => rest.remove(0),
                            };
                            g.insert((c, i), (tc, j));
                        }
                    }
                    // verify: g is a bijection of C preserving E both ways, and extends p
                    let img: std::collections::HashSet<_> = g.values().cloned().collect();
                    assert_eq!(img.len(), t * s);
                    for (&(c1, _), &(d1, _)) in g.iter() {
                        for (&(c2, _), &(d2, _)) in g.iter() {
                            assert_eq!(c1 == c2, d1 == d2);
                        }
                    }
                    for &x in &dom {
                        assert_eq!(g[&emb(x)], emb(p[x].unwrap()));
                    }
                    checked += 1;
                }
            }
        }
    }
    println!("(5) EPPA-witness construction of Proposition 2.2: {} (B, p) pairs checked: ok", checked);
}

fn partial_injections(m: usize) -> Vec<Vec<Option<usize>>> {
    let mut out = Vec::new();
    fn rec(m: usize, x: usize, cur: &mut Vec<Option<usize>>, used: &mut Vec<bool>, out: &mut Vec<Vec<Option<usize>>>) {
        if x == m {
            out.push(cur.clone());
            return;
        }
        cur.push(None);
        rec(m, x + 1, cur, used, out);
        cur.pop();
        for y in 0..m {
            if !used[y] {
                used[y] = true;
                cur.push(Some(y));
                rec(m, x + 1, cur, used, out);
                cur.pop();
                used[y] = false;
            }
        }
    }
    let mut cur = Vec::new();
    let mut used = vec![false; m];
    rec(m, 0, &mut cur, &mut used, &mut out);
    out
}

fn main() {
    check_two_graphs();
    check_four_point();
    check_poset();
    check_circular();
    check_equivalence_eppa();
    println!("all checks passed");
}
