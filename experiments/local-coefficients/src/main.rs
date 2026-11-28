//! The command-line program of the experiment. See `README.md`.

use local_coefficients::field::{Field, Rng, F2, F3, F5, Q};
use local_coefficients::instance::{all_generators, random_generator, run, sample, Settings, Summary};
use local_coefficients::local::Generator;
use local_coefficients::primitive::primitive_on_tuples;
use local_coefficients::structure::Structure;
use local_coefficients::theories::{by_name, NAMES};
use local_coefficients::theory::{check_hereditary, check_one_point_amalgamation, types, Theory};
use std::collections::HashMap;
use std::process::ExitCode;

const USAGE : &str = "\
usage:
  local_coefficients check
      test the axioms of every theory on small structures
  local_coefficients run THEORY [options]
      test the conjecture on one structure
  local_coefficients primitive THEORY M
      test whether the structure is primitive on tuples of length 1, ..., M
  local_coefficients controls [--quick]
      the structures where the conjecture is known, and the negative controls
  local_coefficients suite [--quick]
      all runs of the report, as a table

theories: ord, graph, triangle-free, permutation, tournament, partial-order,
          hypergraph, equivalence, paired

options of `run`:
  --d D                 the length of the tuples (default 2)
  --field F             2, 3, 5 or q (default 2)
  --gen K               the largest support of a generator (default 2 d)
  --test S              the number of points of the test structures (default 2 d)
  --sets N              use N random sets of generators instead of all single generators
  --set-size R          the number of generators in a random set (default 2)
  --max-generators N    use at most N single generators for each size (default 2000)
  --max-tests N         use at most N test structures (default 200)
  --limit N             the largest number of joint types in one search (default 300000)
  --window-limit N      the largest number of translates from sparse windows (default 600000)
  --no-orbits           index the local coefficients by the injection alone
  --seed X              the seed of the random choices (default 1)
";

/// The options of a run.
#[derive(Clone, Debug)]
struct Options {
    d : usize,
    field : String,
    gen_size : usize,
    test_size : usize,
    sets : Option<usize>,
    set_size : usize,
    max_generators : usize,
    max_tests : usize,
    limit : usize,
    window_limit : usize,
    with_orbits : bool,
    seed : u64,
}

impl Options {
    fn new(d : usize, field : &str) -> Self {
        Options { d, field : field.to_string(), gen_size : 2 * d, test_size : 2 * d, sets : None, set_size : 2, max_generators : 2000, max_tests : 200, limit : 300_000, window_limit : 600_000, with_orbits : true, seed : 1 }
    }
}

fn parse(arguments : &[String]) -> Result<Options, String> {
    let mut values : HashMap<String, String> = HashMap::new();
    let mut flags : Vec<String> = Vec::new();
    let mut i = 0;
    while i < arguments.len() {
        let name = arguments[i].clone();
        if name == "--no-orbits" {
            flags.push(name);
            i += 1;
        } else if name.starts_with("--") && i + 1 < arguments.len() {
            values.insert(name, arguments[i + 1].clone());
            i += 2;
        } else {
            return Err(format!("unexpected argument {name}"));
        }
    }
    let number = |name : &str, default : usize| -> Result<usize, String> {
        match values.get(name) {
            None => Ok(default),
            Some(v) => v.parse().map_err(|_| format!("{name} needs a number")),
        }
    };
    let d = number("--d", 2)?;
    let mut options = Options::new(d, values.get("--field").map_or("2", |s| s.as_str()));
    options.gen_size = number("--gen", 2 * d)?;
    options.test_size = number("--test", 2 * d)?;
    options.sets = match values.get("--sets") {
        None => None,
        Some(v) => Some(v.parse().map_err(|_| "--sets needs a number".to_string())?),
    };
    options.set_size = number("--set-size", 2)?;
    options.max_generators = number("--max-generators", 2000)?;
    options.max_tests = number("--max-tests", 200)?;
    options.limit = number("--limit", 300_000)?;
    options.window_limit = number("--window-limit", 600_000)?;
    options.seed = number("--seed", 1)? as u64;
    options.with_orbits = flags.is_empty();
    let known = ["--d", "--field", "--gen", "--test", "--sets", "--set-size", "--max-generators", "--max-tests", "--limit", "--window-limit", "--seed"];
    if let Some(unknown) = values.keys().find(|k| !known.contains(&k.as_str())) {
        return Err(format!("unknown option {unknown}"));
    }
    Ok(options)
}

/// The sets of generators of a run: all single generators up to a scalar (a
/// sample for large numbers, random ones for Q), or random sets.
fn generator_sets<F : Field>(theory : &dyn Theory, options : &Options, rng : &mut Rng) -> Vec<Vec<Generator<F>>> {
    let d = options.d;
    let sizes : Vec<usize> = (d..=options.gen_size).collect();
    if let Some(count) = options.sets {
        return (0..count)
            .map(|_| (0..options.set_size).map(|_| random_generator(theory, d, sizes[rng.below(sizes.len())], rng)).collect())
            .collect();
    }
    let mut sets = Vec::new();
    for &k in &sizes {
        if F::elements().is_some() {
            let all = all_generators::<F>(theory, d, k);
            sets.extend(sample(&all, options.max_generators, rng).into_iter().map(|g| vec![g]));
        } else {
            let count = options.max_generators.min(200);
            sets.extend((0..count).map(|_| vec![random_generator(theory, d, k, rng)]));
        }
    }
    sets
}

/// One run for a field, and the line of the table.
fn run_field<F : Field>(theory : &dyn Theory, options : &Options) -> Summary<F> {
    let mut rng = Rng::new(options.seed);
    let sets = generator_sets::<F>(theory, options, &mut rng);
    let tests : Vec<Structure> = sample(&types(theory, options.test_size), options.max_tests, &mut rng);
    let mut settings = Settings::new(options.d);
    settings.with_orbits = options.with_orbits;
    settings.limit = options.limit;
    settings.window_limit = options.window_limit;
    run(theory, &sets, &tests, &settings, options.seed)
}

/// The heading of the table of results.
fn heading() -> String {
    "| structure | d | field | generators | points of S | instances | proper | certificate | Evans | counterexamples | undecided | seconds |\n|---|---|---|---|---|---|---|---|---|---|---|---|".to_string()
}

fn line<F : Field>(theory : &dyn Theory, options : &Options, summary : &Summary<F>) -> String {
    let generators = match options.sets {
        Some(n) => format!("{n} random sets of {}, at most {} points", options.set_size, options.gen_size),
        None => format!("single, at most {} points", options.gen_size),
    };
    let name = if options.with_orbits { theory.name().to_string() } else { format!("{} (without orbits)", theory.name()) };
    format!(
        "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {:.1} |",
        name,
        options.d,
        F::field_name(),
        generators,
        options.test_size,
        summary.instances,
        summary.proper,
        summary.certificate,
        summary.evans,
        summary.counterexamples,
        summary.undecided,
        summary.seconds
    )
}

/// A description of the first counterexample of a run.
fn describe<F : Field>(summary : &Summary<F>) -> Option<String> {
    let first = summary.first.as_ref()?;
    let mut text = String::from("first counterexample:\n");
    for g in &first.generators {
        text.push_str(&format!("  generator on {:?}\n    coefficients {:?}\n", g.support, g.coefficients));
    }
    text.push_str(&format!("  S: {:?}\n  vector of the local side that is not in W: {:?}\n", first.s, first.witness));
    text.push_str(&format!("  separating invariant function found and checked: {}\n", first.separated));
    Some(text)
}

/// The result of one run: the line of the table, the description of a
/// counterexample, and the numbers of instances with each result.
struct Outcome {
    text : String,
    description : Option<String>,
    instances : usize,
    certificate : usize,
    evans : usize,
    counterexamples : usize,
    undecided : usize,
}

/// Runs one line of the table for the field named in the options.
fn execute(theory : &dyn Theory, options : &Options) -> Result<Outcome, String> {
    fn finish<F : Field>(theory : &dyn Theory, options : &Options) -> Outcome {
        let summary = run_field::<F>(theory, options);
        Outcome {
            text : line(theory, options, &summary),
            description : describe(&summary),
            instances : summary.instances,
            certificate : summary.certificate,
            evans : summary.evans,
            counterexamples : summary.counterexamples,
            undecided : summary.undecided,
        }
    }
    match options.field.as_str() {
        "2" => Ok(finish::<F2>(theory, options)),
        "3" => Ok(finish::<F3>(theory, options)),
        "5" => Ok(finish::<F5>(theory, options)),
        "q" | "Q" => Ok(finish::<Q>(theory, options)),
        other => Err(format!("unknown field {other}")),
    }
}

fn check() -> bool {
    println!("| structure | closed under substructures | amalgamation | strong amalgamation | Ramsey |\n|---|---|---|---|---|");
    let mut good = true;
    for name in NAMES {
        let theory = by_name(name).unwrap();
        let size = if name == "hypergraph" { 3 } else { 4 };
        let hereditary = check_hereditary(theory.as_ref(), size + 1);
        let result = check_one_point_amalgamation(theory.as_ref(), size);
        println!("| {} | {} | {} | {} | {} |", theory.name(), hereditary, result.amalgamation, result.strong, theory.is_ramsey());
        good &= hereditary && result.amalgamation && (result.strong || name == "paired");
    }
    good
}

/// Tests whether a structure is primitive on tuples of length 1, ..., `max`,
/// and prints one line for each length. It returns whether it is.
fn primitive(theory : &dyn Theory, max : usize) -> bool {
    println!("| structure | length of the tuples | orbits | orbitals | primitive | seconds |\n|---|---|---|---|---|---|");
    let mut good = true;
    for m in 1..=max {
        let start = std::time::Instant::now();
        let result = primitive_on_tuples(theory, m);
        println!("| {} | {} | {} | {} | {} | {:.1} |", theory.name(), m, result.orbits, result.orbitals, result.exotic.is_none(), start.elapsed().as_secs_f64());
        if let Some((orbit, relation)) = result.exotic {
            good = false;
            println!("\nan invariant equivalence relation that is not equality on coordinates:\n  orbit of {orbit:?}\n  {} orbitals of pairs of tuples (the structure, the points of the first tuple, the points of the second tuple):", relation.len());
            for (u, first, second) in relation.iter().take(8) {
                println!("    {u:?}; {first:#b}; {second:#b}");
            }
            println!();
        }
    }
    good
}

/// A run of the suite: the theory, the options, and whether a counterexample
/// is expected.
struct Planned {
    theory : &'static str,
    options : Options,
    expect_counterexample : bool,
}

fn planned(theory : &'static str, d : usize, field : &str, gen_size : usize, test_size : usize) -> Planned {
    let mut options = Options::new(d, field);
    options.gen_size = gen_size;
    options.test_size = test_size;
    Planned { theory, options, expect_counterexample : false }
}

fn with_sets(mut p : Planned, sets : usize, set_size : usize) -> Planned {
    p.options.sets = Some(sets);
    p.options.set_size = set_size;
    p
}

fn limited(mut p : Planned, max_generators : usize, max_tests : usize) -> Planned {
    p.options.max_generators = max_generators;
    p.options.max_tests = max_tests;
    p
}

fn searches(mut p : Planned, limit : usize, window_limit : usize) -> Planned {
    p.options.limit = limit;
    p.options.window_limit = window_limit;
    p
}

fn negative(mut p : Planned, with_orbits : bool) -> Planned {
    p.options.with_orbits = with_orbits;
    p.expect_counterexample = true;
    p
}

/// The controls: the three structures where the conjecture is a theorem, and
/// the two negative controls.
fn control_runs(quick : bool) -> Vec<Planned> {
    let scale = if quick { 1 } else { 4 };
    vec![
        planned("ord", 1, "2", 2, 3),
        planned("ord", 1, "q", 2, 3),
        planned("ord", 2, "2", 4, 4),
        planned("ord", 2, "3", 4, 4),
        limited(planned("ord", 2, "5", 4, 4), 300 * scale, 200),
        planned("ord", 2, "q", 4, 4),
        with_sets(planned("ord", 2, "q", 4, 5), 50 * scale, 2),
        limited(planned("graph", 2, "2", 3, 4), 2000, 64),
        limited(planned("graph", 2, "3", 3, 4), 2000, 64),
        limited(planned("graph", 2, "2", 4, 4), 150 * scale, 16 * scale),
        with_sets(limited(planned("graph", 2, "q", 4, 4), 2000, 16 * scale), 40 * scale, 2),
        limited(planned("triangle-free", 2, "2", 4, 4), 150 * scale, 41),
        limited(planned("triangle-free", 2, "3", 3, 4), 2000, 41),
        negative(planned("paired", 1, "2", 2, 2), true),
        negative(planned("paired", 1, "q", 2, 3), true),
        negative(planned("graph", 2, "2", 3, 3), false),
        negative(planned("graph", 2, "3", 3, 3), false),
    ]
}

/// The runs on the structures where the conjecture is open.
fn open_runs(quick : bool) -> Vec<Planned> {
    let scale = if quick { 1 } else { 4 };
    let mut runs = Vec::new();
    for theory in ["permutation", "tournament", "partial-order"] {
        runs.push(planned(theory, 1, "2", 2, 3));
        runs.push(planned(theory, 1, "3", 2, 3));
        runs.push(limited(planned(theory, 2, "2", 3, 4), 2000, 64));
        runs.push(limited(planned(theory, 2, "3", 3, 4), 2000, 64));
        runs.push(limited(planned(theory, 2, "2", 4, 4), 100 * scale, 12 * scale));
        runs.push(limited(planned(theory, 2, "3", 4, 4), 50 * scale, 8 * scale));
        runs.push(with_sets(limited(planned(theory, 2, "5", 4, 4), 2000, 8 * scale), 25 * scale, 2));
        runs.push(with_sets(limited(planned(theory, 2, "q", 4, 4), 2000, 8 * scale), 25 * scale, 2));
    }
    // The hypergraph: tuples of length 2 and 3. There are too many joint
    // types for a complete search, so the searches are short and the sparse
    // windows do most of the work.
    runs.push(planned("hypergraph", 1, "2", 2, 3));
    runs.push(limited(planned("hypergraph", 2, "2", 3, 4), 2000, 16));
    runs.push(limited(planned("hypergraph", 2, "3", 3, 4), 2000, 16));
    runs.push(limited(planned("hypergraph", 2, "2", 4, 4), 100 * scale, 16));
    runs.push(searches(limited(planned("hypergraph", 3, "2", 4, 4), 2000, 16), 30_000, 1_500_000));
    runs.push(searches(limited(planned("hypergraph", 3, "3", 4, 4), 40 * scale, 16), 30_000, 1_500_000));
    runs.push(searches(with_sets(limited(planned("hypergraph", 3, "q", 4, 4), 2000, 16), 10 * scale, 2), 30_000, 600_000));
    runs
}

/// The runs on the structure (Q, E, <), where the conjecture fails. The
/// structure is not a Ramsey structure, so an instance without a certificate
/// and without a separating function is undecided.
fn refuted_runs() -> Vec<Planned> {
    vec![
        negative(planned("equivalence", 1, "2", 2, 3), true),
        negative(planned("equivalence", 1, "3", 2, 3), true),
        negative(limited(planned("equivalence", 2, "2", 3, 4), 2000, 15), true),
        negative(limited(planned("equivalence", 2, "3", 3, 4), 2000, 15), true),
    ]
}

/// The numbers of a group of runs with the same structure and the same d:
/// instances, certificate, Evans, counterexamples, undecided.
type Totals = Vec<(String, usize, [usize; 5])>;

/// Runs the planned runs and prints the table. It adds the numbers to
/// `totals`, and returns whether every run had the expected result.
fn execute_all(runs : &[Planned], totals : &mut Totals) -> bool {
    println!("{}", heading());
    let mut good = true;
    let mut notes = Vec::new();
    for p in runs {
        let theory = by_name(p.theory).unwrap();
        match execute(theory.as_ref(), &p.options) {
            Ok(Outcome { text, description, instances, certificate, evans, counterexamples, undecided }) => {
                println!("{text}");
                let name = if p.options.with_orbits { theory.name().to_string() } else { format!("{} (without orbits)", theory.name()) };
                let numbers = [instances, certificate, evans, counterexamples, undecided];
                match totals.iter_mut().find(|(n, d, _)| *n == name && *d == p.options.d) {
                    Some((_, _, sums)) => sums.iter_mut().zip(numbers).for_each(|(sum, x)| *sum += x),
                    None => totals.push((name, p.options.d, numbers)),
                }
                let expected = if p.expect_counterexample { counterexamples > 0 } else { counterexamples == 0 };
                if !expected {
                    good = false;
                    notes.push(format!("UNEXPECTED result for {} (d = {}, field {})", theory.name(), p.options.d, p.options.field));
                }
                if undecided > 0 && !p.expect_counterexample {
                    notes.push(format!("{undecided} undecided instances for {} (d = {}, field {})", theory.name(), p.options.d, p.options.field));
                }
                if let Some(description) = description {
                    notes.push(format!("{} (d = {}, field {}), {description}", theory.name(), p.options.d, p.options.field));
                }
            }
            Err(message) => {
                good = false;
                notes.push(message);
            }
        }
    }
    println!();
    for note in notes {
        println!("{note}");
    }
    good
}

fn main() -> ExitCode {
    let arguments : Vec<String> = std::env::args().skip(1).collect();
    let good = match arguments.first().map(|s| s.as_str()) {
        Some("check") => check(),
        Some("run") => {
            let Some(theory) = arguments.get(1).and_then(|name| by_name(name)) else {
                eprint!("{USAGE}");
                return ExitCode::from(2);
            };
            match parse(&arguments[2..]).and_then(|options| execute(theory.as_ref(), &options)) {
                Ok(outcome) => {
                    println!("{}\n{}", heading(), outcome.text);
                    if let Some(description) = outcome.description {
                        println!("\n{description}");
                    }
                    outcome.counterexamples == 0
                }
                Err(message) => {
                    eprintln!("{message}\n{USAGE}");
                    return ExitCode::from(2);
                }
            }
        }
        Some("primitive") => {
            let theory = arguments.get(1).and_then(|name| by_name(name));
            let max = arguments.get(2).and_then(|x| x.parse::<usize>().ok());
            let (Some(theory), Some(max)) = (theory, max) else {
                eprint!("{USAGE}");
                return ExitCode::from(2);
            };
            primitive(theory.as_ref(), max)
        }
        Some("controls") => execute_all(&control_runs(arguments.iter().any(|a| a == "--quick")), &mut Vec::new()),
        Some("suite") => {
            let quick = arguments.iter().any(|a| a == "--quick");
            let mut totals = Vec::new();
            let controls = execute_all(&control_runs(quick), &mut totals);
            println!();
            let open = execute_all(&open_runs(quick), &mut totals);
            println!();
            let refuted = execute_all(&refuted_runs(), &mut totals);
            println!("\n| structure | d | instances | certificate | Evans | counterexamples | undecided |\n|---|---|---|---|---|---|---|");
            for (name, d, [instances, certificate, evans, counterexamples, undecided]) in &totals {
                println!("| {name} | {d} | {instances} | {certificate} | {evans} | {counterexamples} | {undecided} |");
            }
            controls && open && refuted
        }
        _ => {
            eprint!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    if good {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
