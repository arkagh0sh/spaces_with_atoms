//! Tests sparse random windows on one instance over F_2: the number of
//! windows until method C reaches the local side.
//!
//! Usage: windows THEORY D GENERATOR_POINTS TEST_POINTS G S EXTRA WINDOWS [RARITY] [dense]
//!
//! G and S are the numbers of the generator and of the test structure, as
//! the example `slow` prints them.
use local_coefficients::evans::OmegaSpan;
use local_coefficients::field::{Rng, F2};
use local_coefficients::instance::all_generators;
use local_coefficients::local::{local_data, local_side};
use local_coefficients::theories::by_name;
use local_coefficients::theory::{sparse_window, types};
use std::time::Instant;

fn main() {
    let args : Vec<String> = std::env::args().collect();
    let theory = by_name(&args[1]).expect("unknown theory");
    let theory = theory.as_ref();
    let number = |i : usize| -> usize { args[i].parse().unwrap() };
    let (d, k, points, gi, si, extra, windows) = (number(2), number(3), number(4), number(5), number(6), number(7), number(8));
    let rarity : usize = args.get(9).map_or(8, |x| x.parse().unwrap());
    let dense = args.get(10).is_some();
    let g = all_generators::<F2>(theory, d, k)[gi].clone();
    let s = types(theory, points)[si].clone();
    let data = local_data(&[g.clone()], d, true);
    let local = local_side(&data, &s);
    let mut rng = Rng::new(1);
    let mut omega : OmegaSpan<F2> = OmegaSpan::new(theory, &s, d);
    let start = Instant::now();
    for w in 0..windows {
        let (u, s_points) = sparse_window(theory, &s, extra, rarity, dense, &mut rng);
        omega.add_window(&u, &s_points, &[g.clone()]);
        if w % 50 == 0 || omega.dimension() == local.len() {
            println!("window {w}: {} points, {} translates, rank {}, orbits {}, dimension {} of {}, {:.2}s", u.size(), omega.translates, omega.rank(), omega.orbits(), omega.dimension(), local.len(), start.elapsed().as_secs_f64());
        }
        if omega.dimension() == local.len() {
            return;
        }
    }
}
