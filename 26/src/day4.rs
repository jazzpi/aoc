use itertools::{Itertools, izip, repeat_n};

use crate::Part;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn run_part(part: Part, input: &str) -> i64 {
    match part {
        Part::One => part1(input),
        Part::Two => todo!(),
    }
}

fn part1(barcodes: &str) -> i64 {
    // TODO: This is a very naive brute-force implementation. Since all the barcodes are short it's
    // not really an issue. But probably this will break for part 2.
    let mut instructions = 0;
    'outer: for barcode in barcodes.lines() {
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

fn produces(barcode: &str, instructions: &[char]) -> bool {
    for (b, &i) in izip!(barcode.chars(), instructions.iter().cycle()) {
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
        assert_eq!(part1("rgbrgbrgbr"), 3);
        assert_eq!(part1("?rv"), 2);
        assert_eq!(part1("o??v???y"), 5);
        assert_eq!(part1("??bg?v??"), 4);
        assert_eq!(part1("??b?????"), 1);
        assert_eq!(part1("???"), 1);
        assert_eq!(
            part1(
                "
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"
            ),
            16
        );
    }

    #[test]
    fn part1_repeats() {
        // This failed in the first implementation because it used permutations (without
        // replacements) instead of the self-cartesian product
        assert_eq!(part1("??g?y?y?"), 3);
    }
}
