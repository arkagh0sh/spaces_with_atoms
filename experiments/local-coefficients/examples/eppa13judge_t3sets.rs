//! eppa13judge_t3sets: an independent check (no crate code) of a failure of
//! reading (R2) with refined local coefficients for the generic
//! Z/3-two-graph T_3, d = 3, over F_3 (see `proof/13-eppa.md`, Section 4).
//!
//! T_3 is the reduct c = δe of the generic ordered oriented graph B, where
//! e(x, y) = 1 if x -> y, e(x, y) = 2 if y -> x, e(x, y) = 0 otherwise, and
//! c(x, y, z) = e(y, z) - e(x, z) + e(x, y) in Z/3.
//!
//! W is the Aut(T_3)-invariant subspace of Lin_{F_3} binom(T_3, 3) generated
//! by g = the sum of the four 3-subsets of a 4-set Y with c = 0 on Y.
//!
//! Part 1 (the B-side). On a 4-set with c = 0 we have e(x, y) = φ(y) - φ(x)
//! for a function φ (δe = 0). An increasing triple p < q < r with c = 0 has
//! the B-type (α, β) = (e(p, q), e(q, r)), and e(p, r) = α + β. The program
//! computes all functions h on the 9 types with Σ_{t ⊆ Y} h(type t) = 0 for
//! every ordered 4-set Y with δe = 0 (all φ in (Z/3)^4). Such an h gives the
//! linear function F(v) = Σ_a v(a) h(type_B(a)) on vectors supported on 3-sets
//! with c = 0. F vanishes on every translate of g, so on W.
//!
//! Part 2 (the A-side). For the witnesses u found by `eppaq15c_tests`, the
//! program checks: every set of supp(u) has c = 0, and for every point x the
//! sum of u over the sets that contain x is 0 in F_3. By the hand computation
//! of `proof/13-eppa.md`, Section 4, these are the conditions of the refined
//! local closure of W. Then it evaluates F(u) for a basis of the functions h.
//! F(u) ≠ 0 shows u ∉ W.
//!
//! Usage: rustc -O --edition 2021 eppa13judge_t3sets.rs -o t3sets && ./t3sets

fn m3(x : i64) -> i64 { ((x % 3) + 3) % 3 }

/// Null space of a matrix over F_3 (rows of length n); returns a basis.
fn nullspace(rows : &[Vec<i64>], n : usize) -> Vec<Vec<i64>> {
    let mut a : Vec<Vec<i64>> = rows.iter().map(|r| r.iter().map(|&x| m3(x)).collect()).collect();
    let mut pivots = Vec::new();
    let mut r = 0;
    for col in 0..n {
        let Some(p) = (r..a.len()).find(|&i| a[i][col] != 0) else { continue };
        a.swap(r, p);
        let inv = if a[r][col] == 1 { 1 } else { 2 };
        for j in 0..n { a[r][j] = m3(a[r][j] * inv); }
        for i in 0..a.len() {
            if i != r && a[i][col] != 0 {
                let f = a[i][col];
                for j in 0..n { a[i][j] = m3(a[i][j] - f * a[r][j]); }
            }
        }
        pivots.push(col);
        r += 1;
    }
    let free : Vec<usize> = (0..n).filter(|c| !pivots.contains(c)).collect();
    let mut basis = Vec::new();
    for &fc in &free {
        let mut v = vec![0i64; n];
        v[fc] = 1;
        for (i, &pc) in pivots.iter().enumerate() { v[pc] = m3(-a[i][fc]); }
        basis.push(v);
    }
    basis
}

fn ty(alpha : i64, beta : i64) -> usize { (m3(alpha) * 3 + m3(beta)) as usize }

/// An ordered oriented graph on points 0..n (order = labels), e antisymmetric.
struct Ob { n : usize, e : Vec<Vec<i64>> }

impl Ob {
    fn new(n : usize, arcs : &[(usize, usize)]) -> Ob {
        let mut e = vec![vec![0i64; n]; n];
        for &(x, y) in arcs { e[x][y] = 1; e[y][x] = 2; }
        Ob { n, e }
    }
    fn c(&self, x : usize, y : usize, z : usize) -> i64 { m3(self.e[y][z] - self.e[x][z] + self.e[x][y]) }
}

fn main() {
    // Part 1.
    let triples4 = [(0, 1, 2), (0, 1, 3), (0, 2, 3), (1, 2, 3)];
    let mut rows = Vec::new();
    for code in 0..81 {
        let phi = [code % 3, (code / 3) % 3, (code / 9) % 3, (code / 27) % 3];
        let mut row = vec![0i64; 9];
        for &(p, q, r) in &triples4 {
            row[ty(phi[q] - phi[p], phi[r] - phi[q])] += 1;
        }
        rows.push(row);
    }
    let hs = nullspace(&rows, 9);
    println!("Part 1: dimension of the space of functions h on the 9 types: {}", hs.len());
    for h in &hs {
        let s : Vec<String> = (0..9).filter(|&t| h[t] != 0).map(|t| format!("h({},{})={}", t / 3, t % 3, h[t])).collect();
        println!("  basis vector: {}", s.join(", "));
    }
    // Part 2: the two witnesses printed by `eppaq15c_tests run t3 3 3 4 6 local=refined`.
    let cases : Vec<(&str, Vec<(usize, usize)>, Vec<([usize; 3], i64)>)> = vec![
        ("instance 1", vec![(5, 1), (5, 2), (0, 5)],
         vec![([0, 1, 2], 2), ([0, 2, 3], 2), ([0, 1, 4], 2), ([1, 2, 5], 2), ([3, 4, 5], 1)]),
        ("instance 2", vec![(0, 5), (1, 5)],
         vec![([0, 1, 2], 2), ([0, 1, 3], 2), ([0, 1, 5], 2), ([2, 3, 5], 1)]),
    ];
    let mut all_ok = true;
    for (name, arcs, u) in &cases {
        let s = Ob::new(6, arcs);
        let c_zero = u.iter().all(|(a, _)| s.c(a[0], a[1], a[2]) == 0);
        let mut deg_ok = true;
        for x in 0..s.n {
            let d : i64 = u.iter().filter(|(a, _)| a.contains(&x)).map(|(_, k)| *k).sum();
            if m3(d) != 0 { deg_ok = false; }
        }
        let values : Vec<i64> = hs.iter().map(|h| {
            m3(u.iter().map(|(a, k)| k * h[ty(s.e[a[0]][a[1]], s.e[a[1]][a[2]])]).sum())
        }).collect();
        let separated = values.iter().any(|&v| v != 0);
        println!("Part 2, {name}: c = 0 on supp(u): {c_zero}; all point sums of u are 0: {deg_ok}; F(u) for the basis of h: {values:?}; u not in W: {separated}");
        all_ok &= c_zero && deg_ok && separated;
    }
    // Part 3: the general witness of Proposition J1 of `proof/13-eppa.md` for
    // T_p, d = p, F_p (p = 2, 3, 5, 7), with random switchings.
    for &p in &[2i64, 3, 5, 7] {
        all_ok &= part3(p);
    }
    println!("RESULT: {}", if all_ok { "PASS (u is in the refined local closure and not in W)" } else { "FAIL" });
}

fn mp(x : i64, p : i64) -> i64 { ((x % p) + p) % p }

/// Witness for T_p, d = p: K = b0 ∪ b1 ∪ {k}, z; e(y, z) = 1 for y in b1, all
/// other e = 0. u = (b1 ∪ z) - (b0 ∪ z) + Σ_i [(C_i ∪ x_i) - (C_i ∪ y_i)].
fn part3(p : i64) -> bool {
    let q = (p - 1) as usize;
    let n = 2 * q + 2; // points 0..q-1 = b0, q..2q-1 = b1, 2q = k, 2q+1 = z
    let z = 2 * q + 1;
    let mut e = vec![vec![0i64; n]; n];
    for y in q..2 * q { e[y][z] = 1; e[z][y] = mp(-1, p); }
    let mut u : Vec<(Vec<usize>, i64)> = Vec::new();
    let mut b1z : Vec<usize> = (q..2 * q).collect(); b1z.push(z);
    let mut b0z : Vec<usize> = (0..q).collect(); b0z.push(z);
    u.push((b1z, 1));
    u.push((b0z, mp(-1, p)));
    for i in 0..q {
        let (x, y) = (i, q + i);
        // C_i: p - 1 points of K \ {x, y}.
        let c : Vec<usize> = (0..=2 * q).filter(|&w| w != x && w != y).take(q).collect();
        let mut cx = c.clone(); cx.push(x);
        let mut cy = c.clone(); cy.push(y);
        u.push((cx, 1));
        u.push((cy, mp(-1, p)));
    }
    let c_of = |e : &Vec<Vec<i64>>, a : usize, b : usize, d : usize| mp(e[b][d] - e[a][d] + e[a][b], p);
    let czero = |e : &Vec<Vec<i64>>, s : &Vec<usize>| {
        for i in 0..s.len() { for j in 0..s.len() { for k in 0..s.len() {
            if i != j && j != k && i != k && c_of(e, s[i], s[j], s[k]) != 0 { return false; }
        } } }
        true
    };
    // H(a) = Σ_{x in a} φ(x) with φ(a_0) = 0 and φ(x) = e(a_0, x).
    let h_of = |e : &Vec<Vec<i64>>, s : &Vec<usize>| mp(s.iter().map(|&x| if x == s[0] { 0 } else { e[s[0]][x] }).sum::<i64>(), p);
    let all_czero = u.iter().all(|(s, _)| s.len() == p as usize && czero(&e, s));
    let mut deg_ok = true;
    for x in 0..n {
        let d : i64 = u.iter().filter(|(s, _)| s.contains(&x)).map(|(_, k)| *k).sum();
        if mp(d, p) != 0 { deg_ok = false; }
    }
    let phi_u = mp(u.iter().map(|(s, k)| k * h_of(&e, s)).sum(), p);
    // Random switchings e' = e + δs give the same value on u (u has zero point sums).
    let mut seed : u64 = 12345 + p as u64;
    let mut next = || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; seed };
    let mut switch_ok = true;
    for _ in 0..200 {
        let s : Vec<i64> = (0..n).map(|_| (next() % p as u64) as i64).collect();
        let mut e2 = e.clone();
        for a in 0..n { for b in 0..n { if a != b { e2[a][b] = mp(e[a][b] + s[b] - s[a], p); } } }
        let v2 = mp(u.iter().map(|(s, k)| k * h_of(&e2, s)).sum(), p);
        if v2 != phi_u || !u.iter().all(|(s, _)| czero(&e2, s)) { switch_ok = false; }
    }
    // Φ(g_Y) = 0 for random (p+1)-sets Y with c = 0 (e = δφ on Y).
    let mut gy_ok = true;
    for _ in 0..200 {
        let m = p as usize + 1;
        let f : Vec<i64> = (0..m).map(|_| (next() % p as u64) as i64).collect();
        let mut ey = vec![vec![0i64; m]; m];
        for a in 0..m { for b in 0..m { if a != b { ey[a][b] = mp(f[b] - f[a], p); } } }
        let mut total = 0;
        for omit in 0..m {
            let s : Vec<usize> = (0..m).filter(|&w| w != omit).collect();
            total += h_of(&ey, &s);
        }
        if mp(total, p) != 0 { gy_ok = false; }
    }
    let ok = all_czero && deg_ok && phi_u != 0 && switch_ok && gy_ok;
    println!("Part 3, p = {p}: |supp u| = {}; c = 0 on supp(u): {all_czero}; point sums 0: {deg_ok}; Φ(u) = {phi_u}; Φ(u) unchanged by 200 random switchings: {switch_ok}; Φ(g_Y) = 0 for 200 random Y: {gy_ok}", u.len());
    ok
}
