use regex::regex;
use std::collections::{HashMap, HashSet};

use crate::Part;

pub fn run_part(part: Part, input: &str) -> String {
    let data = parse(input);
    match part {
        Part::One => {
            let (row, col) = part1(&data);
            format!("{row},{col}")
        }
        Part::Two => todo!(),
    }
}

enum Instruction {
    Fixed(isize, isize),
    Offset(String, isize, isize),
    Between(String, String),
}

type Instructions = HashMap<String, Instruction>;

fn parse(input: &str) -> Instructions {
    let fixed = regex!(r"([A-Z]+) is at ([+\-0-9]+),([+\-0-9]+)");
    let offset = regex!(r"([A-Z]+) is ([+\-0-9]+),([+\-0-9]+) from ([A-Z]+)");
    let between = regex!(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)");

    input
        .trim()
        .lines()
        .map(|line| {
            if let Some(matches) = fixed.captures(line) {
                (
                    matches[1].to_owned(),
                    Instruction::Fixed(matches[2].parse().unwrap(), matches[3].parse().unwrap()),
                )
            } else if let Some(matches) = offset.captures(line) {
                (
                    matches[1].to_owned(),
                    Instruction::Offset(
                        matches[4].to_owned(),
                        matches[2].parse().unwrap(),
                        matches[3].parse().unwrap(),
                    ),
                )
            } else if let Some(matches) = between.captures(line) {
                (
                    matches[1].to_owned(),
                    Instruction::Between(matches[2].to_owned(), matches[3].to_owned()),
                )
            } else {
                panic!("Unknown line format: {line}");
            }
        })
        .collect()
}

fn part1(instructions: &Instructions) -> (isize, isize) {
    let mut queries = HashSet::new();
    let mut coords = HashMap::new();
    let mut to_check = vec!["SHOVEL".to_owned()];

    while let Some(query) = to_check.pop() {
        if queries.contains(&query) {
            // to_check is a Vec so we might store duplicate queries in there
            continue;
        }
        match &instructions[&query] {
            Instruction::Fixed(x, y) => {
                coords.insert(query, (*x, *y));
            }
            Instruction::Offset(from, _, _) => {
                queries.insert(query);
                to_check.push(from.clone());
            }
            Instruction::Between(a, b) => {
                queries.insert(query);
                to_check.push(a.clone());
                to_check.push(b.clone());
            }
        };
    }

    while !queries.is_empty() {
        let mut remove = Vec::new();
        for query in &queries {
            if let Some(coord) = solve(&coords, instructions, query) {
                coords.insert(query.clone(), coord);
                remove.push(query.clone());
            }
        }
        for query in remove {
            queries.remove(&query);
        }
    }

    coords["SHOVEL"]
}

fn solve(
    coords: &HashMap<String, (isize, isize)>,
    instructions: &Instructions,
    query: &str,
) -> Option<(isize, isize)> {
    match &instructions[query] {
        Instruction::Fixed(x, y) => Some((*x, *y)),
        Instruction::Offset(from, x, y) => {
            let from = coords.get(from)?;
            Some((from.0 + x, from.1 + y))
        }
        Instruction::Between(a, b) => {
            let a = coords.get(a)?;
            let b = coords.get(b)?;
            Some((a.0 + (b.0 - a.0) / 2, a.1 + (b.1 - a.1) / 2))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(&parse(
                "
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"
            )),
            (10185, 13797)
        );
    }
}
