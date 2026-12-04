use rand::{self, RngExt};
use rayon::iter::{IntoParallelIterator, ParallelIterator};
use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(short, long, default_value_t = 10_000_000)]
    samples: u64,

    #[arg(short, long)]
    parallel: bool,
}

fn estimate_pi(samples: u64) -> f64 {
    let mut rng = rand::rng();
    let mut inside_circle: u64 = 0;

    for _ in 0..samples {
        let x: f64 = rng.random_range(0.0..1.0);
        let y: f64 = rng.random_range(0.0..1.0);

        // a^2 + b^2 = c^2
        // c^2 = 1 within the circle
        if x * x + y * y <= 1.0 {
            inside_circle += 1;
        }
    }

    // A circle has area pi * r^2
    // A unit circle has area pi
    // A quarter unit circle has area pi / 4
    // Therefore pi = 4.0 * quarter_unit_circle_area
    4.0 * (inside_circle as f64) / (samples as f64)
}

fn estimate_pi_parallel(samples: u64) -> f64 {
    let inside_circle: u64 = (0..samples).into_par_iter()
        .map_init(rand::rng, |rng, _| {
            let x: f64 = rng.random_range(0.0..1.0);
            let y: f64 = rng.random_range(0.0..1.0);
            if x * x + y * y <= 1.0 { 1 } else { 0 }
        })
        .sum();

    4.0 * (inside_circle as f64) / (samples as f64)
}

fn main() {
    let args = Args::parse();

    let pi_estimate = if args.parallel {
        estimate_pi_parallel(args.samples)
    } else {
        estimate_pi(args.samples)
    };

    let error = (std::f64::consts::PI - pi_estimate).abs();
    println!("Estimated pi with {} samples (parallel={}): {}",
        args.samples, args.parallel, pi_estimate);

    println!("Error: {error}")
}
