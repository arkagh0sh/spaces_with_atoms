//! Prints the instances that take long, with the time of each step.
//!
//! Usage: slow THEORY GENERATOR_POINTS TEST_POINTS [MAX_SECONDS]
use local_coefficients::field::{Rng, F2};
use local_coefficients::instance::{all_generators, run_instance, Settings};
use local_coefficients::local::local_data;
use local_coefficients::theories::by_name;
use local_coefficients::theory::types;
use std::time::Instant;

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let theory = by_name(&args[1]).expect("unknown theory");
    let theory = theory.as_ref();
    let k : usize = args[2].parse().unwrap();
    let points : usize = args[3].parse().unwrap();
    let seconds : u64 = args.get(4).map_or(100, |s| s.parse().unwrap());
    let settings = Settings::new(2);
    let generators = all_generators::<F2>(theory, 2, k);
    let tests = types(theory, points);
    let mut rng = Rng::new(1);
    let start = Instant::now();
    let mut count = 0;
    for (gi, g) in generators.iter().enumerate() {
        let data = local_data(&[g.clone()], 2, true);
        for (si, s) in tests.iter().enumerate() {
            let t = Instant::now();
            let report = run_instance(theory, &[g.clone()], &data, s, &settings, &mut rng);
            let elapsed = t.elapsed();
            count += 1;
            if elapsed.as_millis() > 100 {
                println!("g {gi} {:?} {:?} | S {si} {:?} | {:?} local {} certified {} omega {:?} joint types {} status {:?}", g.support, g.coefficients, s, elapsed, report.local, report.certified, report.omega, report.joint_types, report.status);
            }
            if start.elapsed().as_secs() > seconds {
                println!("stopped after {count} instances");
                return;
            }
        }
    }
    println!("{count} instances in {:?}", start.elapsed());
}
