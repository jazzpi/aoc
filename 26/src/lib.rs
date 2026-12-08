use clap::ValueEnum;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Part {
    One,
    Two,
}

pub mod day1;
pub mod day2;
pub mod day3;
pub mod day4;
pub mod day5;
pub mod day6;
pub mod day7;
pub mod day8;

pub fn run(day: u8, part: Part, input: &str) -> String {
    match day {
        1 => day1::run_part(part, input),
        2 => day2::run_part(part, input),
        3 => day3::run_part(part, input),
        4 => day4::run_part(part, input),
        5 => day5::run_part(part, input),
        6 => day6::run_part(part, input),
        7 => day7::run_part(part, input),
        8 => day8::run_part(part, input),
        _ => panic!("Day {} is not implemented yet.", day),
    }
}
