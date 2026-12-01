use std::path::PathBuf;

use aoc25::{Part, run};
use clap::Parser;
use flexi_logger::{LogSpecification, Logger};

#[derive(Parser)]
struct Cli {
    #[arg(value_parser = clap::value_parser!(u8).range(1..=12))]
    day: u8,
    part: Part,
    input: PathBuf,
    #[arg(short, long, action = clap::ArgAction::SetTrue)]
    verbose: bool,
}

fn main() {
    let args = Cli::parse();

    let logger = Logger::try_with_env_or_str("info")
        .unwrap_or_else(|_e| Logger::with(LogSpecification::info()))
        .log_to_stderr()
        .start()
        .unwrap();
    if args.verbose {
        logger.set_new_spec(LogSpecification::debug());
    }

    let input = std::fs::read_to_string(&args.input).expect("Failed to read input file");

    let result = run(args.day, args.part, &input);
    println!("Result: {}", result);
}
