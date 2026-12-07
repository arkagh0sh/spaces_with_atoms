//! Referee check of `proof/14a-acl-theory.md` (file `proof/14a-acl-theory-check.md`).
//!
//! An independent computation of the closed local closure Ŵ^cl, the variant
//! Ŵ^var and the local closure Ŵ of the note in the ordered grid
//! G2 = Q x Q (rows, columns, lexicographic order), with G = Aut(Q, <)^2.
//! This program shares no code with the crate or with the programs of [14a]
//! and [14b]: it has its own model of G2 and its own linear algebra mod p.
//!
//! The model. A point is a pair (row, column) of integers. Two increasing
//! tuples lie in one orbit if and only if they have the same *pattern*: the
//! list of the pairs (rank of the row, rank of the column) of the entries,
//! with ranks taken inside the tuple. dcl(X) = rows(X) x cols(X). So the
//! closed sets are the empty set and the rectangles R x C, and the orbit of
//! R x C is given by (|R|, |C|). By Lemma 1.5 (1) of [14a], the G-maps from
//! the orbit of a d-tuple a to closed orbits are the maps
//! a ↦ rows_a[ρ] x cols_a[γ] for sets ρ, γ of ranks (both empty, or both
//! non-empty). The key of such a map is (pattern, ρ, γ).
//!
//! For each finite test set S (all isomorphism types with at most M points)
//! and each test subspace W (spanned by the translates of finitely many
//! generators), the program computes on V_S = Lin_F binom(S, d):
//!   - Ŵ^cl ∩ V_S, Ŵ^var ∩ V_S and Ŵ ∩ V_S, with E_Q spanned by the
//!     coefficients of the generators at all targets (Lemma 1.6 (2) of [11a]);
//!   - W ∩ V_S from an explicit description of W (proved in [14a] or in the
//!     check).
//!
//! Tests:
//!   T1 (Theorem 4.1, d = 2 and d = 3): W = span of the orbit of y - y',
//!       W = {u - φ_*(u)}; check W ∩ V_S = Ŵ^cl ∩ V_S, count W ≠ Ŵ.
//!   T2 (Proposition 2.8 (4), d = 2): W = {v on O : κ_*(v) = 0};
//!       check W = Ŵ^cl, count Ŵ^var ≠ Ŵ^cl.
//!   T3 (Proposition 7.3 (2), d = 1): W = row sums 0; check
//!       Ŵ^cl = Ŵ = (sum 0), count W ≠ Ŵ^cl.
//! In all tests it also checks Ŵ^cl ⊆ Ŵ^var ⊆ Ŵ and W ⊆ Ŵ^cl.
//!
//! Usage: check14a_closed MAX_POINTS_D2 MAX_POINTS_D3 PRIME [PRIME ...]

use std::collections::{BTreeMap, BTreeSet};

type Pt = (i32, i32);

// ---------------------------------------------------------------------------
// Arithmetic and linear algebra mod p
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Fp {
    p : u64,
}

impl Fp {
    fn add(&self, a : u64, b : u64) -> u64 {
        (a + b) % self.p
    }
    fn sub(&self, a : u64, b : u64) -> u64 {
        (a + self.p - b) % self.p
    }
    fn mul(&self, a : u64, b : u64) -> u64 {
        (a * b) % self.p
    }
    fn neg(&self, a : u64) -> u64 {
        (self.p - a) % self.p
    }
    fn inv(&self, a : u64) -> u64 {
        let (mut base, mut e, mut r) = (a % self.p, self.p - 2, 1u64);
        while e > 0 {
            if e & 1 == 1 {
                r = self.mul(r, base);
            }
            base = self.mul(base, base);
            e >>= 1;
        }
        r
    }
    fn of(&self, x : i64) -> u64 {
        x.rem_euclid(self.p as i64) as u64
    }
}

/// Reduced row echelon form: the non-zero rows and their pivot columns.
fn rref(rows : &[Vec<u64>], width : usize, f : Fp) -> (Vec<Vec<u64>>, Vec<usize>) {
    let mut m : Vec<Vec<u64>> = rows.to_vec();
    let mut pivots = Vec::new();
    let mut r = 0;
    for c in 0..width {
        let Some(i) = (r..m.len()).find(|&i| m[i][c] != 0) else { continue };
        m.swap(r, i);
        let inv = f.inv(m[r][c]);
        for x in m[r].iter_mut() {
            *x = f.mul(*x, inv);
        }
        for i in 0..m.len() {
            if i != r && m[i][c] != 0 {
                let t = m[i][c];
                for j in 0..width {
                    let s = f.mul(t, m[r][j]);
                    m[i][j] = f.sub(m[i][j], s);
                }
            }
        }
        pivots.push(c);
        r += 1;
        if r == m.len() {
            break;
        }
    }
    m.truncate(r);
    (m, pivots)
}

/// A basis of { x : row · x = 0 for every row }.
fn nullspace(rows : &[Vec<u64>], width : usize, f : Fp) -> Vec<Vec<u64>> {
    let (m, pivots) = rref(rows, width, f);
    let free : Vec<usize> = (0..width).filter(|c| !pivots.contains(c)).collect();
    free.iter()
        .map(|&j| {
            let mut x = vec![0u64; width];
            x[j] = 1;
            for (i, &pc) in pivots.iter().enumerate() {
                x[pc] = f.neg(m[i][j]);
            }
            x
        })
        .collect()
}

/// Whether v lies in the row space of the reduced matrix (m, pivots).
fn in_span(m : &[Vec<u64>], pivots : &[usize], v : &[u64], f : Fp) -> bool {
    let mut w = v.to_vec();
    for (i, &pc) in pivots.iter().enumerate() {
        if w[pc] != 0 {
            let t = w[pc];
            for j in 0..w.len() {
                let s = f.mul(t, m[i][j]);
                w[j] = f.sub(w[j], s);
            }
        }
    }
    w.iter().all(|&x| x == 0)
}

/// Whether span(a) ⊆ span(b).
fn subspace(a : &[Vec<u64>], b : &[Vec<u64>], width : usize, f : Fp) -> bool {
    let (m, piv) = rref(b, width, f);
    a.iter().all(|v| in_span(&m, &piv, v, f))
}

// ---------------------------------------------------------------------------
// The grid
// ---------------------------------------------------------------------------

/// Rows, columns (sorted, distinct) and the pattern of a tuple.
fn pattern(a : &[Pt]) -> (Vec<i32>, Vec<i32>, Vec<(u8, u8)>) {
    let rows : Vec<i32> = a.iter().map(|x| x.0).collect::<BTreeSet<_>>().into_iter().collect();
    let cols : Vec<i32> = a.iter().map(|x| x.1).collect::<BTreeSet<_>>().into_iter().collect();
    let pat = a
        .iter()
        .map(|x| (rows.iter().position(|&r| r == x.0).unwrap() as u8, cols.iter().position(|&c| c == x.1).unwrap() as u8))
        .collect();
    (rows, cols, pat)
}

fn pick<T : Copy>(v : &[T], mask : u32) -> Vec<T> {
    (0..v.len()).filter(|&i| mask >> i & 1 == 1).map(|i| v[i]).collect()
}

/// The d-subsets of a sorted set of points, as sorted tuples (lexicographic).
fn d_subsets(s : &[Pt], d : usize) -> Vec<Vec<Pt>> {
    let n = s.len();
    let mut out = Vec::new();
    for mask in 0u32..(1 << n) {
        if mask.count_ones() as usize == d {
            out.push(pick(s, mask));
        }
    }
    out
}

type ClTarget = (Vec<i32>, Vec<i32>);
type ClKey = (Vec<(u8, u8)>, u32, u32);

/// Whether the closed set rows[ρ] x cols[γ] is the closure of a sub-tuple.
fn is_variant(pat : &[(u8, u8)], rho : u32, gamma : u32) -> bool {
    let d = pat.len();
    (0u32..(1 << d)).any(|t| {
        let r : u32 = (0..d).filter(|&i| t >> i & 1 == 1).map(|i| 1u32 << pat[i].0).fold(0, |x, y| x | y);
        let c : u32 = (0..d).filter(|&i| t >> i & 1 == 1).map(|i| 1u32 << pat[i].1).fold(0, |x, y| x | y);
        r == rho && c == gamma
    })
}

/// The closed coefficients: (target, key) for every G-map from the orbit of
/// `a` to a closed orbit. With `variant`, only the maps of the variant.
fn closed_entries(a : &[Pt], variant : bool) -> Vec<(ClTarget, ClKey)> {
    let (rows, cols, pat) = pattern(a);
    let mut out = Vec::new();
    for rho in 0u32..(1 << rows.len()) {
        for gamma in 0u32..(1 << cols.len()) {
            if (rho == 0) != (gamma == 0) {
                continue;
            }
            if variant && !is_variant(&pat, rho, gamma) {
                continue;
            }
            out.push(((pick(&rows, rho), pick(&cols, gamma)), (pat.clone(), rho, gamma)));
        }
    }
    out
}

/// The coefficients of the note: (sub-tuple, (pattern of a, positions)).
fn note_entries(a : &[Pt]) -> Vec<(Vec<Pt>, (Vec<(u8, u8)>, u32))> {
    let (_, _, pat) = pattern(a);
    (0u32..(1 << a.len())).map(|m| (pick(a, m), (pat.clone(), m))).collect()
}

type Vector = Vec<(Vec<Pt>, i64)>;

/// A basis of the closure of W (spanned by the translates of `gens`) inside
/// V_S, for the coefficients given by `entries` and the orbit map `orbit`.
fn closure<T : Ord + Clone, K : Ord + Clone, O : Ord + Clone>(
    gens : &[Vector],
    tuples : &[Vec<Pt>],
    entries : &dyn Fn(&[Pt]) -> Vec<(T, K)>,
    orbit : &dyn Fn(&T) -> O,
    f : Fp,
) -> Vec<Vec<u64>> {
    // E_Q: spanned by the coefficients of the generators at all targets.
    let mut e : BTreeMap<O, Vec<BTreeMap<K, u64>>> = BTreeMap::new();
    for g in gens {
        let mut coeff : BTreeMap<T, BTreeMap<K, u64>> = BTreeMap::new();
        for (a, c) in g {
            for (t, k) in entries(a) {
                let slot = coeff.entry(t).or_default().entry(k).or_insert(0);
                *slot = f.add(*slot, f.of(*c));
            }
        }
        for (t, vec) in coeff {
            e.entry(orbit(&t)).or_default().push(vec);
        }
    }
    // The targets of the tuples of S.
    let mut targets : BTreeMap<T, Vec<(K, usize)>> = BTreeMap::new();
    for (i, a) in tuples.iter().enumerate() {
        for (t, k) in entries(a) {
            targets.entry(t).or_default().push((k, i));
        }
    }
    let mut by_orbit : BTreeMap<O, Vec<T>> = BTreeMap::new();
    for t in targets.keys() {
        by_orbit.entry(orbit(t)).or_default().push(t.clone());
    }
    let width = tuples.len();
    let mut rows : Vec<Vec<u64>> = Vec::new();
    for (o, ts) in by_orbit {
        let mut keys : BTreeSet<K> = BTreeSet::new();
        let empty = Vec::new();
        let ev = e.get(&o).unwrap_or(&empty);
        for vec in ev {
            keys.extend(vec.keys().cloned());
        }
        for t in &ts {
            keys.extend(targets[t].iter().map(|(k, _)| k.clone()));
        }
        let keys : Vec<K> = keys.into_iter().collect();
        let idx = |k : &K| keys.binary_search(k).unwrap();
        let emat : Vec<Vec<u64>> = ev
            .iter()
            .map(|vec| {
                let mut row = vec![0u64; keys.len()];
                for (k, &x) in vec {
                    row[idx(k)] = x;
                }
                row
            })
            .collect();
        let ann = nullspace(&emat, keys.len(), f);
        for t in &ts {
            for lambda in &ann {
                let mut row = vec![0u64; width];
                for (k, i) in &targets[t] {
                    row[*i] = f.add(row[*i], lambda[idx(k)]);
                }
                if row.iter().any(|&x| x != 0) {
                    rows.push(row);
                }
            }
        }
    }
    nullspace(&rows, width, f)
}

fn cl_space(gens : &[Vector], tuples : &[Vec<Pt>], f : Fp) -> Vec<Vec<u64>> {
    closure(gens, tuples, &|a| closed_entries(a, false), &|t : &ClTarget| (t.0.len(), t.1.len()), f)
}

fn var_space(gens : &[Vector], tuples : &[Vec<Pt>], f : Fp) -> Vec<Vec<u64>> {
    closure(gens, tuples, &|a| closed_entries(a, true), &|t : &ClTarget| (t.0.len(), t.1.len()), f)
}

fn hat_space(gens : &[Vector], tuples : &[Vec<Pt>], f : Fp) -> Vec<Vec<u64>> {
    closure(gens, tuples, &note_entries, &|t : &Vec<Pt>| pattern(t).2, f)
}

/// All sets of m points in normal form (rows 0..R, columns 0..C, every row
/// and every column used): one set for each isomorphism type.
fn normal_sets(m : usize) -> Vec<Vec<Pt>> {
    fn combos(cells : &[Pt], m : usize, start : usize, cur : &mut Vec<Pt>, out : &mut Vec<Vec<Pt>>) {
        if cur.len() == m {
            out.push(cur.clone());
            return;
        }
        for i in start..cells.len() {
            if cells.len() - i < m - cur.len() {
                break;
            }
            cur.push(cells[i]);
            combos(cells, m, i + 1, cur, out);
            cur.pop();
        }
    }
    let mut out = Vec::new();
    if m == 0 {
        out.push(Vec::new());
        return out;
    }
    for r in 1..=m {
        for c in 1..=m {
            if r * c < m {
                continue;
            }
            let cells : Vec<Pt> = (0..r as i32).flat_map(|i| (0..c as i32).map(move |j| (i, j))).collect();
            let mut all = Vec::new();
            combos(&cells, m, 0, &mut Vec::new(), &mut all);
            for set in all {
                let rows : BTreeSet<i32> = set.iter().map(|x| x.0).collect();
                let cols : BTreeSet<i32> = set.iter().map(|x| x.1).collect();
                if rows.len() == r && cols.len() == c {
                    out.push(set);
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// The explicit descriptions of W
// ---------------------------------------------------------------------------

/// Theorem 4.1 (1): W = { u - φ_*(u) : u ∈ Lin O }, with φ(y) = y'.
/// The entries of y' are given by (row rank, column rank) in y.
fn explicit_thm41(y : &[Pt], yp : &[Pt], tuples : &[Vec<Pt>], f : Fp) -> Vec<Vec<u64>> {
    let (yr, yc, ypat) = pattern(y);
    let (_, _, yppat) = pattern(yp);
    let ranks : Vec<(usize, usize)> = yp.iter().map(|x| (yr.iter().position(|&r| r == x.0).unwrap(), yc.iter().position(|&c| c == x.1).unwrap())).collect();
    let phi = |a : &[Pt]| -> Vec<Pt> {
        let (ar, ac, _) = pattern(a);
        let mut b : Vec<Pt> = ranks.iter().map(|&(i, j)| (ar[i], ac[j])).collect();
        b.sort();
        b
    };
    let width = tuples.len();
    let mut rows : Vec<Vec<u64>> = Vec::new();
    let mut groups : BTreeMap<Vec<Pt>, Vec<usize>> = BTreeMap::new();
    for (i, a) in tuples.iter().enumerate() {
        let p = pattern(a).2;
        if p == ypat {
            let b = phi(a);
            assert_eq!(pattern(&b).2, yppat, "φ(a) must lie in O'");
            groups.entry(b).or_default().push(i);
        } else if p == yppat {
            groups.entry(a.clone()).or_default();
        } else {
            let mut row = vec![0u64; width];
            row[i] = 1;
            rows.push(row);
        }
    }
    for (b, sources) in groups {
        let mut row = vec![0u64; width];
        if let Some(j) = tuples.iter().position(|t| *t == b) {
            row[j] = 1;
        }
        for i in sources {
            row[i] = f.add(row[i], 1);
        }
        rows.push(row);
    }
    nullspace(&rows, width, f)
}

/// Proposition 2.8 (4): v vanishes outside O (pattern (0,0),(1,1)) and
/// κ_*(v) = 0, κ(x, y) = (r(x), s(y)).
fn explicit_kernel(tuples : &[Vec<Pt>], f : Fp) -> Vec<Vec<u64>> {
    let width = tuples.len();
    let o = vec![(0u8, 0u8), (1u8, 1u8)];
    let mut rows : Vec<Vec<u64>> = Vec::new();
    let mut groups : BTreeMap<Pt, Vec<usize>> = BTreeMap::new();
    for (i, a) in tuples.iter().enumerate() {
        if pattern(a).2 == o {
            groups.entry((a[0].0, a[1].1)).or_default().push(i);
        } else {
            let mut row = vec![0u64; width];
            row[i] = 1;
            rows.push(row);
        }
    }
    for (_, g) in groups {
        let mut row = vec![0u64; width];
        for i in g {
            row[i] = 1;
        }
        rows.push(row);
    }
    nullspace(&rows, width, f)
}

/// Row sums 0 (d = 1).
fn explicit_rows(tuples : &[Vec<Pt>], f : Fp) -> Vec<Vec<u64>> {
    let width = tuples.len();
    let mut groups : BTreeMap<i32, Vec<usize>> = BTreeMap::new();
    for (i, a) in tuples.iter().enumerate() {
        groups.entry(a[0].0).or_default().push(i);
    }
    let rows : Vec<Vec<u64>> = groups
        .values()
        .map(|g| {
            let mut row = vec![0u64; width];
            for &i in g {
                row[i] = 1;
            }
            row
        })
        .collect();
    nullspace(&rows, width, f)
}

// ---------------------------------------------------------------------------
// The tests
// ---------------------------------------------------------------------------

#[derive(Default, Debug, Clone)]
struct Counts {
    sets : usize,
    w_eq_cl : usize,
    w_ne_cl : usize,
    w_not_in_cl : usize,
    chain_fail : usize,
    w_ne_hat : usize,
    cl_ne_var : usize,
    cl_ne_hat : usize,
}

fn run_case(gens : &[Vector], d : usize, max_points : usize, explicit : &dyn Fn(&[Vec<Pt>]) -> Vec<Vec<u64>>, f : Fp, sets : &[Vec<Vec<Pt>>]) -> Counts {
    let mut c = Counts::default();
    for m in d..=max_points {
        for s in &sets[m] {
            let tuples = d_subsets(s, d);
            let width = tuples.len();
            let w = explicit(&tuples);
            let cl = cl_space(gens, &tuples, f);
            let var = var_space(gens, &tuples, f);
            let hat = hat_space(gens, &tuples, f);
            c.sets += 1;
            let w_in_cl = subspace(&w, &cl, width, f);
            if !w_in_cl {
                c.w_not_in_cl += 1;
            }
            if w_in_cl && w.len() == cl.len() {
                c.w_eq_cl += 1;
            } else {
                c.w_ne_cl += 1;
            }
            if !subspace(&cl, &var, width, f) || !subspace(&var, &hat, width, f) {
                c.chain_fail += 1;
            }
            if w.len() < hat.len() {
                c.w_ne_hat += 1;
            }
            if cl.len() < var.len() {
                c.cl_ne_var += 1;
            }
            if cl.len() < hat.len() {
                c.cl_ne_hat += 1;
            }
        }
    }
    c
}

fn sorted(v : &[Pt]) -> Vec<Pt> {
    let mut w = v.to_vec();
    w.sort();
    w
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let max2 : usize = args.get(1).map_or(4, |x| x.parse().unwrap());
    let max3 : usize = args.get(2).map_or(4, |x| x.parse().unwrap());
    let primes : Vec<u64> = if args.len() > 3 { args[3..].iter().map(|x| x.parse().unwrap()).collect() } else { vec![2, 3, 5] };
    let top = max2.max(max3);
    let sets : Vec<Vec<Vec<Pt>>> = (0..=top).map(normal_sets).collect();
    for m in 1..=top {
        println!("isomorphism types of G2 with {m} points: {}", sets[m].len());
    }
    println!();
    println!("| test | field | max |S| | sets | W = Ŵ^cl | W ≠ Ŵ^cl | W ⊄ Ŵ^cl | chain fails | W ≠ Ŵ | Ŵ^cl ≠ Ŵ^var | Ŵ^cl ≠ Ŵ |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|");
    for &p in &primes {
        let f = Fp { p };
        // T3: d = 1, row sums.
        let g : Vector = vec![(vec![(0, 0)], 1), (vec![(0, 1)], -1)];
        let c = run_case(&[g], 1, max2, &|t| explicit_rows(t, f), f, &sets);
        println!("| T3 rows d=1 | F_{p} | {max2} | {} | {} | {} | {} | {} | {} | {} | {} |", c.sets, c.w_eq_cl, c.w_ne_cl, c.w_not_in_cl, c.chain_fail, c.w_ne_hat, c.cl_ne_var, c.cl_ne_hat);
        // T2: Proposition 2.8 (4).
        let g1 : Vector = vec![(vec![(0, 0), (1, 1)], 1), (vec![(0, 0), (2, 1)], -1)];
        let g2 : Vector = vec![(vec![(0, 0), (1, 2)], 1), (vec![(0, 1), (1, 2)], -1)];
        let c = run_case(&[g1, g2], 2, max2, &|t| explicit_kernel(t, f), f, &sets);
        println!("| T2 kernel κ d=2 | F_{p} | {max2} | {} | {} | {} | {} | {} | {} | {} | {} |", c.sets, c.w_eq_cl, c.w_ne_cl, c.w_not_in_cl, c.chain_fail, c.w_ne_hat, c.cl_ne_var, c.cl_ne_hat);
        // T1: Theorem 4.1, all configurations at d = 2 and d = 3.
        for d in [2usize, 3] {
            let maxp = if d == 2 { max2 } else { max3 };
            if maxp < d {
                continue;
            }
            let mut total = Counts::default();
            let mut configs = 0;
            let mut configs_with_gap = 0;
            let mut negative = Counts::default();
            let mut negative_configs = 0;
            for y in &sets[d] {
                let rows : BTreeSet<i32> = y.iter().map(|x| x.0).collect();
                let cols : BTreeSet<i32> = y.iter().map(|x| x.1).collect();
                let dcl : Vec<Pt> = rows.iter().flat_map(|&r| cols.iter().map(move |&c| (r, c))).collect();
                for yp in d_subsets(&dcl, d) {
                    if yp == *y {
                        continue;
                    }
                    assert_ne!(pattern(y).2, pattern(&yp).2, "Lemma 1.5 (3)");
                    // Hypothesis: some point of Y' \ Y is not in dcl(Y ∩ Y').
                    let common : Vec<Pt> = y.iter().filter(|x| yp.contains(x)).copied().collect();
                    let cr : BTreeSet<i32> = common.iter().map(|x| x.0).collect();
                    let cc : BTreeSet<i32> = common.iter().map(|x| x.1).collect();
                    let hyp = yp.iter().any(|x| !y.contains(x) && !(cr.contains(&x.0) && cc.contains(&x.1)));
                    let g : Vector = vec![(sorted(y), 1), (sorted(&yp), -1)];
                    let c = run_case(&[g], d, maxp, &|t| explicit_thm41(y, &yp, t, f), f, &sets);
                    if d == 2 {
                        println!(
                            "|   d=2 config y = {:?}, y' = {:?} | F_{p} | {maxp} | {} | {} | {} | {} | {} | {} | {} | {} |",
                            y, yp, c.sets, c.w_eq_cl, c.w_ne_cl, c.w_not_in_cl, c.chain_fail, c.w_ne_hat, c.cl_ne_var, c.cl_ne_hat
                        );
                    }
                    let target = if hyp { &mut total } else { &mut negative };
                    if hyp {
                        configs += 1;
                        if c.w_ne_hat > 0 {
                            configs_with_gap += 1;
                        }
                    } else {
                        negative_configs += 1;
                    }
                    target.sets += c.sets;
                    target.w_eq_cl += c.w_eq_cl;
                    target.w_ne_cl += c.w_ne_cl;
                    target.w_not_in_cl += c.w_not_in_cl;
                    target.chain_fail += c.chain_fail;
                    target.w_ne_hat += c.w_ne_hat;
                    target.cl_ne_var += c.cl_ne_var;
                    target.cl_ne_hat += c.cl_ne_hat;
                }
            }
            let c = &total;
            println!(
                "| T1 Thm 4.1 d={d} ({configs} configs; {configs_with_gap} with W ≠ Ŵ on some S) | F_{p} | {maxp} | {} | {} | {} | {} | {} | {} | {} | {} |",
                c.sets, c.w_eq_cl, c.w_ne_cl, c.w_not_in_cl, c.chain_fail, c.w_ne_hat, c.cl_ne_var, c.cl_ne_hat
            );
            let c = &negative;
            println!(
                "| (info) d={d}, hypothesis of Thm 4.1 fails ({negative_configs} configs) | F_{p} | {maxp} | {} | {} | {} | {} | {} | {} | {} | {} |",
                c.sets, c.w_eq_cl, c.w_ne_cl, c.w_not_in_cl, c.chain_fail, c.w_ne_hat, c.cl_ne_var, c.cl_ne_hat
            );
        }
    }
}
