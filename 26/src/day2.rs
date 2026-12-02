use crate::Part;

pub fn run_part(part: Part, input: &str) -> i64 {
    let data = parse(input);
    match part {
        Part::One => part1(&data),
        Part::Two => todo!(),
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

fn part1(program: &[u64]) -> i64 {
    let mut pos = 0i64;
    for c in program {
        let dist = (*c as i64 - (pos % NUM_COLORS)).rem_euclid(NUM_COLORS);
        pos += if dist == 0 { NUM_COLORS } else { dist };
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
}
