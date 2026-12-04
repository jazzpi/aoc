use itertools::{Itertools, izip, repeat_n};

use crate::Part;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn run_part(part: Part, input: &str) -> i64 {
    let data = parse(input);
    match part {
        Part::One => part1(&data),
        Part::Two => todo!(),
    }
}

fn parse(input: &str) -> Vec<Vec<char>> {
    input
        .trim()
        .lines()
        .map(|s| s.trim().chars().collect())
        .collect()
}

fn part1(barcodes: &[Vec<char>]) -> i64 {
    // TODO: This is a very naive brute-force implementation. Since all the barcodes are short it's
    // not really an issue. But probably this will break for part 2.
    let mut instructions = 0;
    'outer: for barcode in barcodes {
        for n in 1..barcode.len() {
            for inst in repeat_n(COLORS.iter().copied(), n).multi_cartesian_product() {
                if produces(barcode, &inst) {
                    instructions += n;
                    continue 'outer;
                }
            }
        }
        instructions += barcode.len()
    }
    instructions as i64
}

fn produces(barcode: &[char], instructions: &[char]) -> bool {
    for (b, i) in izip!(barcode, instructions.iter().cycle()) {
        match b {
            '?' => continue,
            c => {
                if c != i {
                    return false;
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse("rgbrgbrgbr")), 3);
        assert_eq!(part1(&parse("?rv")), 2);
        assert_eq!(part1(&parse("o??v???y")), 5);
        assert_eq!(part1(&parse("??bg?v??")), 4);
        assert_eq!(part1(&parse("??b?????")), 1);
        assert_eq!(part1(&parse("???")), 1);
        assert_eq!(
            part1(&parse(
                "
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"
            )),
            16
        );
    }

    #[test]
    fn part1_repeats() {
        // This failed in the first implementation because it used permutations (without
        // replacements) instead of the self-cartesian product
        assert_eq!(part1(&parse("??g?y?y?")), 3);
    }
}
