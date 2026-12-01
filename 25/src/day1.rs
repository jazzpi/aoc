use log::debug;

use crate::Part;

pub fn run_part(part: Part, input: &str) -> i64 {
    let rotations = parse(input);
    match part {
        Part::One => part1(rotations),
        Part::Two => part2(rotations),
    }
}

#[derive(Debug)]
enum Direction {
    Left,
    Right,
}
#[derive(Debug)]
struct Rotation {
    pub direction: Direction,
    pub distance: u64,
}

fn parse(input: &str) -> Vec<Rotation> {
    input
        .lines()
        .map(|line| {
            let (dir_char, dist_str) = line.split_at(1);
            let direction = match dir_char {
                "L" => Direction::Left,
                "R" => Direction::Right,
                _ => panic!("Invalid direction character"),
            };
            let distance = dist_str.parse::<u64>().expect("Invalid distance number");
            Rotation {
                direction,
                distance,
            }
        })
        .collect()
}

fn part1(rotations: Vec<Rotation>) -> i64 {
    let mut active = 50;
    let mut zeroes = 0;
    for rotation in rotations {
        match rotation.direction {
            Direction::Left => {
                active = (active + 100 - (rotation.distance % 100)) % 100;
            }
            Direction::Right => {
                active = (active + rotation.distance) % 100;
            }
        }
        if active == 0 {
            zeroes += 1;
        }
    }
    zeroes
}

fn rotate_0x434c49434b(initial_pos: u64, rotation: &Rotation) -> (u64, u64) {
    let mut dist = rotation.distance as i64;
    let mut zeroes = 0;
    let mut pos = initial_pos as i64;
    while dist > 0 {
        let step = dist.min(100) as i64;
        dist -= step;
        match rotation.direction {
            Direction::Left => {
                let new_pos = pos - step;
                if pos > 0 && new_pos <= 0 || new_pos == -100 {
                    zeroes += 1;
                }
                pos = (new_pos + 100) % 100;
            }
            Direction::Right => {
                let new_pos = pos + step;
                if new_pos >= 100 {
                    zeroes += 1;
                }
                pos = new_pos % 100;
            }
        }
    }
    (pos as u64, zeroes)
}

fn part2(rotations: Vec<Rotation>) -> i64 {
    let mut active = 50;
    let mut zeroes = 0;
    for rotation in rotations {
        let (new_active, new_zeroes) = rotate_0x434c49434b(active, &rotation);
        debug!(
            "After rotation {:?}, active: {}, new zeroes: {}",
            rotation, new_active, new_zeroes
        );
        active = new_active;
        zeroes += new_zeroes;
    }
    zeroes as i64
}

#[cfg(test)]
mod tests {
    const EXAMPLE_INPUT: &str = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";

    #[test]
    fn part1_example() {
        assert_eq!(super::part1(super::parse(EXAMPLE_INPUT)), 3);
    }

    #[test]
    fn part2_example() {
        assert_eq!(super::part2(super::parse(EXAMPLE_INPUT)), 6);
    }
}
