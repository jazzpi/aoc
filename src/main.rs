use std::path::PathBuf;

use aoc25::{Part, run};
use clap::Parser;

#[derive(Parser)]
struct Cli {
    #[arg(value_parser = clap::value_parser!(u8).range(1..=12))]
    day: u8,
    part: Part,
    input: PathBuf,
}

fn main() {
    let args = Cli::parse();

    flexi_logger::init();

    let input = std::fs::read_to_string(&args.input).expect("Failed to read input file");

    let result = run(args.day, args.part, &input);
    println!("Result: {}", result);
}
