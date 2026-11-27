//! Measurements for method C: for each instance where the random windows do
//! not reach the local side, the dimension and the time of the search with
//! an early stop and of the complete search.
//!
//! Usage: profile THEORY GENERATOR_POINTS TEST_POINTS [FIELD] [MAX_SECONDS]
use local_coefficients::evans::OmegaSpan;
use local_coefficients::field::{Field, Rng, F2, F3};
use local_coefficients::instance::all_generators;
use local_coefficients::linalg::Echelon;
use local_coefficients::local::{local_data, local_side};
use local_coefficients::structure::subsets;
use local_coefficients::theories::by_name;
use local_coefficients::theory::{random_window, types, Theory};
use local_coefficients::window::window_trace;
use std::time::Instant;

fn measure<F : Field>(theory : &dyn Theory, k : usize, points : usize, seconds : u64) {
    let d = 2;
    let generators = all_generators::<F>(theory, d, k);
    let tests = types(theory, points);
    let mut rng = Rng::new(1);
    let start = Instant::now();
    let (mut instances, mut hard, mut slowest) = (0, 0, 0.0f64);
    let mut times = [0.0f64; 2];
    for (gi, g) in generators.iter().enumerate() {
        let data = local_data(&[g.clone()], d, true);
        for (si, s) in tests.iter().enumerate() {
            instances += 1;
            let local = local_side(&data, s);
            let width = subsets(s.size(), d).len();
            let mut certified : Echelon<F> = Echelon::new(width);
            for extra in [0, 4, 8, 12] {
                for _ in 0..2 {
                    let (u, s_points) = random_window(theory, s, extra, &mut rng);
                    for v in window_trace(&u, &s_points, &[g.clone()], d) {
                        certified.insert(v);
                    }
                }
            }
            if certified.rank() == local.len() {
                continue;
            }
            hard += 1;
            let gens = [g.clone()];
            let t = Instant::now();
            let mut early = OmegaSpan::new(theory, s, d);
            early.add_joint_types(&gens, Some(local.len()), usize::MAX);
            let (early_dimension, early_translates, early_time) = (early.dimension(), early.translates, t.elapsed().as_secs_f64());
            let t = Instant::now();
            let mut full = OmegaSpan::new(theory, s, d);
            full.add_joint_types(&gens, None, usize::MAX);
            let full_time = t.elapsed().as_secs_f64();
            let (free, total) = full.sizes();
            times[0] += early_time;
            times[1] += full_time;
            if full.dimension() != local.len() || full_time > slowest {
                slowest = slowest.max(full_time);
                println!("g {gi} {:?} {:?} | S {si} {:?}", g.support, g.coefficients, s);
                println!("  local {} windows {} | early {} ({} translates, {:.3}s) | full {} ({} translates, {} orbits, rank {}, free {}, length {}, {:.3}s)", local.len(), certified.rank(), early_dimension, early_translates, early_time, full.dimension(), full.translates, full.orbits(), full.rank(), free, total, full_time);
            }
            if start.elapsed().as_secs() > seconds {
                println!("stopped: {instances} instances, {hard} hard; seconds: early {:.2}, full {:.2}", times[0], times[1]);
                return;
            }
        }
    }
    println!("{instances} instances, {hard} hard; seconds: early {:.2}, full {:.2}", times[0], times[1]);
}

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let theory = by_name(&args[1]).expect("unknown theory");
    let k : usize = args[2].parse().unwrap();
    let points : usize = args[3].parse().unwrap();
    let field = args.get(4).map_or("2", |s| s.as_str());
    let seconds : u64 = args.get(5).map_or(120, |s| s.parse().unwrap());
    match field {
        "2" => measure::<F2>(theory.as_ref(), k, points, seconds),
        "3" => measure::<F3>(theory.as_ref(), k, points, seconds),
        _ => panic!("field must be 2 or 3"),
    }
}
