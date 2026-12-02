use std::collections::HashMap;

use crate::Part;

pub fn run_part(part: Part, input: &str) -> i64 {
    let data = parse(input);
    match part {
        Part::One => part1(&data),
        Part::Two => part2(&data),
    }
}

const NUM_COLORS: i64 = 6;

fn parse(input: &str) -> Vec<u64> {
    input.trim().chars().map(to_num).collect()
}

fn to_num(c: char) -> u64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unexpected color: {c}"),
    }
}

fn dist(pos: i64, color: u64) -> i64 {
    let dist = (color as i64 - (pos % NUM_COLORS)).rem_euclid(NUM_COLORS);
    if dist == 0 { NUM_COLORS } else { dist }
}

fn part1(program: &[u64]) -> i64 {
    let mut pos = 0i64;
    for c in program {
        pos += dist(pos, *c);
    }
    pos
}

fn part2(program: &[u64]) -> i64 {
    let mut counts = HashMap::new();
    for c in program {
        *counts.entry(*c).or_insert(0u64) += 1;
    }
    // Reassign red from 0 to 6 so it sorts first
    let red = counts.remove(&0u64).unwrap_or(0);
    counts.insert(NUM_COLORS as u64, red);

    let mut pos = 0i64;
    for c in (1u64..=NUM_COLORS as u64).rev() {
        let mut count = counts.get(&c).copied().unwrap_or(0);
        if count == 0 {
            continue;
        }
        // Going from current color to this color
        pos += dist(pos, c);
        count -= 1;
        // Repeatedly going to this color
        pos += count as i64 * NUM_COLORS;
    }
    pos
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse("obbvb")), 16);
        assert_eq!(part1(&parse("roygbv")), 11);
        assert_eq!(part1(&parse("vbgyor")), 30);
        assert_eq!(part1(&parse("vvvvvv")), 35);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse("rybryb")), 32);
        assert_eq!(part2(&parse("vrvbvg")), 33);
        assert_eq!(part2(&parse("groovyyoyo")), 55);
        assert_eq!(part2(&parse("roygbvroygbvroygbv")), 103);
    }
}
