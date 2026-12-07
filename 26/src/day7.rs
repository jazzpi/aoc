use regex::regex;
use std::collections::{HashMap, HashSet};

use crate::Part;

pub fn run_part(part: Part, input: &str) -> String {
    let data = parse(input);
    let (row, col) = match part {
        Part::One => part1(&data),
        Part::Two => part2(data),
    };
    format!("{row},{col}")
}

#[derive(PartialEq, Eq, Hash, Clone)]
enum Instruction {
    Fixed(isize, isize),
    Offset(String, isize, isize),
    Between(String, String),
    /// Inverse of between. `A is between B and C` implies `C is beyond B and A` and `B is beyond C
    /// and A`.
    Beyond(String, String),
}

type Instructions = HashMap<String, HashSet<Instruction>>;

fn parse(input: &str) -> Instructions {
    let fixed = regex!(r"([A-Z]+) is at ([+\-0-9]+),([+\-0-9]+)");
    let offset = regex!(r"([A-Z]+) is ([+\-0-9]+),([+\-0-9]+) from ([A-Z]+)");
    let between = regex!(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)");

    let mut result: Instructions = Instructions::new();
    for line in input.trim().lines() {
        if let Some(matches) = fixed.captures(line) {
            let loc = matches[1].to_owned();
            let x = matches[2].parse().unwrap();
            let y = matches[3].parse().unwrap();
            result
                .entry(loc)
                .or_default()
                .insert(Instruction::Fixed(x, y));
        } else if let Some(matches) = offset.captures(line) {
            let loc = matches[1].to_owned();
            let from = matches[4].to_owned();
            let dx = matches[2].parse().unwrap();
            let dy = matches[3].parse().unwrap();
            result
                .entry(loc.clone())
                .or_default()
                .insert(Instruction::Offset(from.clone(), dx, dy));
            result
                .entry(from)
                .or_default()
                .insert(Instruction::Offset(loc, -dx, -dy));
        } else if let Some(matches) = between.captures(line) {
            let loc = matches[1].to_owned();
            let a = matches[2].to_owned();
            let b = matches[3].to_owned();
            result
                .entry(loc.clone())
                .or_default()
                .insert(Instruction::Between(a.clone(), b.clone()));
            result
                .entry(a.clone())
                .or_default()
                .insert(Instruction::Beyond(b.clone(), loc.clone()));
            result
                .entry(b)
                .or_default()
                .insert(Instruction::Beyond(a, loc));
        } else {
            panic!("Unknown line format: {line}");
        }
    }

    result
}

fn part1(instructions: &Instructions) -> (isize, isize) {
    solve(instructions, "SHOVEL")
}

fn part2(mut instructions: Instructions) -> (isize, isize) {
    let equivalent = dedup(&mut instructions);
    solve(&instructions, equivalent.get("X").map_or("X", |v| v))
}

fn solve(instructions: &Instructions, target: &str) -> (isize, isize) {
    let mut queries = HashSet::new();
    let mut coords = HashMap::new();
    let mut to_check = vec![target.to_owned()];

    while let Some(query) = to_check.pop() {
        if queries.contains(&query) {
            // to_check is a Vec so we might store duplicate queries in there
            continue;
        }
        for inst in &instructions[&query] {
            match inst {
                Instruction::Fixed(x, y) => {
                    coords.insert(query.clone(), (*x, *y));
                }
                Instruction::Offset(from, _, _) => {
                    queries.insert(query.clone());
                    to_check.push(from.clone());
                }
                Instruction::Between(a, b) => {
                    queries.insert(query.clone());
                    to_check.push(a.clone());
                    to_check.push(b.clone());
                }
                Instruction::Beyond(a, b) => {
                    queries.insert(query.clone());
                    to_check.push(a.clone());
                    to_check.push(b.clone());
                }
            };
        }
    }

    while !queries.is_empty() {
        let mut remove = Vec::new();
        for query in &queries {
            if let Some(coord) = solve_one(&coords, instructions, query) {
                if query == target {
                    return coord;
                }
                coords.insert(query.clone(), coord);
                remove.push(query.clone());
            }
        }
        if remove.is_empty() {
            panic!("No queries solved! Aborting");
        }
        for query in remove {
            queries.remove(&query);
        }
    }

    panic!("All queries solved, and no coordinate found!");
}

fn solve_one(
    coords: &HashMap<String, (isize, isize)>,
    instructions: &Instructions,
    query: &str,
) -> Option<(isize, isize)> {
    for inst in &instructions[query] {
        match inst {
            Instruction::Fixed(x, y) => return Some((*x, *y)),
            Instruction::Offset(from, x, y) => {
                let Some(from) = coords.get(from) else {
                    continue;
                };
                return Some((from.0 + x, from.1 + y));
            }
            Instruction::Between(a, b) => {
                let Some(a) = coords.get(a) else {
                    continue;
                };
                let Some(b) = coords.get(b) else {
                    continue;
                };
                return Some((a.0 + (b.0 - a.0) / 2, a.1 + (b.1 - a.1) / 2));
            }
            Instruction::Beyond(a, b) => {
                let Some(a) = coords.get(a) else {
                    continue;
                };
                let Some(b) = coords.get(b) else {
                    continue;
                };
                return Some((a.0 + 2 * (b.0 - a.0), a.1 + 2 * (b.1 - a.1)));
            }
        }
    }
    None
}

fn dedup(instructions: &mut Instructions) -> HashMap<String, String> {
    let mut equivalent = HashMap::new();
    let mut inverse: HashMap<Instruction, String> = HashMap::new();

    for (loc, loc_instructions) in instructions.iter() {
        for instruction in loc_instructions.iter() {
            if inverse.contains_key(instruction) {
                equivalent.insert(loc.clone(), inverse[instruction].clone());
            } else {
                inverse.insert(instruction.clone(), loc.clone());
            }
        }
    }

    for (from, mut to) in &equivalent {
        while equivalent.contains_key(to) {
            to = &equivalent[to];
        }
        let insts = instructions.get(from).unwrap().clone();
        let to_insts = instructions.get_mut(to).unwrap();
        for inst in insts.iter() {
            to_insts.insert(inst.clone());
        }
        instructions.remove(from);

        for insts in instructions.values_mut() {
            let mut remove = Vec::new();
            let mut insert = Vec::new();
            for inst in insts.iter() {
                match inst {
                    Instruction::Fixed(_, _) => (),
                    Instruction::Offset(a, x, y) => {
                        if a == from {
                            remove.push(inst.clone());
                            insert.push(Instruction::Offset(to.clone(), *x, *y));
                        }
                    }
                    Instruction::Between(a, b) => {
                        if a == from {
                            remove.push(inst.clone());
                            insert.push(Instruction::Between(to.clone(), b.clone()))
                        } else if b == from {
                            remove.push(inst.clone());
                            insert.push(Instruction::Between(a.clone(), to.clone()))
                        }
                    }
                    Instruction::Beyond(a, b) => {
                        if a == from {
                            remove.push(inst.clone());
                            insert.push(Instruction::Beyond(to.clone(), b.clone()))
                        } else if b == from {
                            remove.push(inst.clone());
                            insert.push(Instruction::Beyond(a.clone(), to.clone()))
                        }
                    }
                }
            }
            for inst in remove {
                insts.remove(&inst);
            }
            for inst in insert {
                insts.insert(inst);
            }
        }
    }

    equivalent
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

    #[test]
    fn inverse_instruction() {
        const INPUT: &str = "
A is at 10,20
B is at 60,120
A is -25,0 from C
E is between A and B
E is between C and D
";
        assert_eq!(solve(&parse(INPUT), "E"), (35, 70));
        assert_eq!(solve(&parse(INPUT), "D"), (35, 120));
    }

    #[test]
    fn equivalent_locations() {
        const INPUT: &str = "
C is between A and B
D is between A and B
C is +20,0 from E
E is at 0,0
";
        let mut instructions = parse(INPUT);
        let equivalent = dedup(&mut instructions);
        if instructions.get("D").is_none_or(|v| v.is_empty()) {
            assert_eq!(equivalent["D"], "C");
            assert_eq!(solve(&instructions, "C"), (20, 0));
        } else {
            assert!(instructions.get("C").is_none_or(|v| v.is_empty()));
            assert_eq!(equivalent["C"], "D");
            assert_eq!(solve(&instructions, "D"), (20, 0));
        }
    }
}
