//! Referee check of `proof/13d-eppa-computations.md`: for one instance of the
//! random graph (A) as a reduct of the random ordered graph (B), compute
//! W ∩ V_S with Evans, Theorem 2.8 (crate module `evans`), as a second
//! method beside the local closure for B (`cor:ramsey-main`).
//!
//! Usage: check13d_evans P D XADJ XVEC SADJ
//!   XADJ, SADJ: comma-separated adjacency masks; XVEC: mask:value list.

use local_coefficients::evans::omega_trace;
use local_coefficients::field::{Field, F2, F3, F5};
use local_coefficients::linalg::span;
use local_coefficients::local::Generator;
use local_coefficients::structure::Structure;
use local_coefficients::theories::OrderedGraph;

fn graph(adj : &[u32], order : &[usize]) -> Structure {
    // point i of the result is point order[i] of the graph
    let n = order.len();
    let mut s = Structure::discrete(&[2], n);
    for i in 0..n {
        for j in 0..n {
            if i != j && (adj[order[i]] >> order[j]) & 1 == 1 {
                s.set(0, &[i, j], true);
            }
        }
    }
    s
}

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

fn go<F : Field>(args : &[String]) {
    let d : usize = args[0].parse().unwrap();
    let xadj : Vec<u32> = args[1].split(',').map(|x| x.parse().unwrap()).collect();
    let xvec : Vec<(u32, i64)> = args[2].split(',').map(|e| { let (a, b) = e.split_once(':').unwrap(); (a.parse().unwrap(), b.parse().unwrap()) }).collect();
    let sadj : Vec<u32> = args[3].split(',').map(|x| x.parse().unwrap()).collect();
    let k = xadj.len();
    let mut vers : Vec<Generator<F>> = Vec::new();
    for p in perms(k) {
        let y = graph(&xadj, &p);
        let cs : Vec<(u32, F)> = xvec
            .iter()
            .map(|&(a, v)| ((0..k).filter(|&i| (a >> p[i]) & 1 == 1).fold(0u32, |m, i| m | (1 << i)), F::from_int(v)))
            .collect();
        vers.push(Generator::new(&y, &cs));
    }
    let n = sadj.len();
    let s = graph(&sadj, &(0..n).collect::<Vec<_>>());
    let trace = omega_trace(&OrderedGraph, &vers, &s, d, None, usize::MAX);
    let width = (0..(1u32 << n)).filter(|x| x.count_ones() as usize == d).count();
    let rank = span(&trace.basis, width).rank();
    println!("Evans: complete {} | joint types {} | orbits {} | dim W ∩ V_S = {}", trace.complete, trace.joint_types, trace.orbits, rank);
}

fn main() {
    let args : Vec<String> = std::env::args().skip(1).collect();
    match args[0].as_str() {
        "2" => go::<F2>(&args[1..]),
        "3" => go::<F3>(&args[1..]),
        "5" => go::<F5>(&args[1..]),
        _ => panic!("field"),
    }
}
