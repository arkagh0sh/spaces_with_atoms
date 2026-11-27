//! Prints generators and test structures by index, and the local side.
//!
//! Usage: show THEORY D GENERATOR_POINTS TEST_POINTS G S
use local_coefficients::field::{Field, F2};
use local_coefficients::instance::all_generators;
use local_coefficients::local::{local_data, local_side};
use local_coefficients::structure::{points_of, subsets};
use local_coefficients::theories::by_name;
use local_coefficients::theory::types;

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let theory = by_name(&args[1]).expect("unknown theory");
    let theory = theory.as_ref();
    let d : usize = args[2].parse().unwrap();
    let k : usize = args[3].parse().unwrap();
    let points : usize = args[4].parse().unwrap();
    let gi : usize = args[5].parse().unwrap();
    let si : usize = args[6].parse().unwrap();
    let g = &all_generators::<F2>(theory, d, k)[gi];
    let s = &types(theory, points)[si];
    let tuples = |x : &local_coefficients::structure::Structure| -> Vec<Vec<usize>> { x.tuples(0).into_iter().filter(|t| t.windows(2).all(|w| w[0] < w[1])).collect() };
    println!("g {gi}: relation on {:?}, vector on {:?}", tuples(&g.support), g.coefficients.iter().map(|(a, _)| points_of(*a)).collect::<Vec<_>>());
    println!("S {si}: relation on {:?}", tuples(s));
    let data = local_data(&[g.clone()], d, true);
    let sets = subsets(points, d);
    for v in local_side(&data, s) {
        let support : Vec<Vec<usize>> = sets.iter().zip(&v).filter(|(_, x)| !x.is_zero()).map(|(a, _)| points_of(*a)).collect();
        println!("  local side: {:?}", support);
    }
}
