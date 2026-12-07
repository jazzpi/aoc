use crate::Part;

pub fn run_part(part: Part, input: &str) -> String {
    let result = match part {
        Part::One => part1(input),
        Part::Two => part2(input),
    };
    format!("{result}")
}

fn part1(barcodes: &str) -> i64 {
    // TODO: This is a very naive brute-force implementation. Since all the barcodes are short it's
    // not really an issue. But probably this will break for part 2.
    let mut instructions = 0;
    'outer: for barcode in barcodes.lines() {
        for n in 1..barcode.len() {
            if produces(barcode, n) {
                instructions += n;
                continue 'outer;
            }
        }
        instructions += barcode.len()
    }
    instructions as i64
}

fn produces(barcode: &str, len: usize) -> bool {
    let mut inst = vec![None; len];
    for (n, b) in barcode.chars().enumerate() {
        if b == '?' {
            continue;
        }
        let i = &mut inst[n % len];
        let Some(i) = *i else {
            *i = Some(b);
            continue;
        };
        if i != b {
            return false;
        }
    }
    true
}

fn part2(barcode: &str) -> i64 {
    let barcode = barcode.trim().replace('\n', "");
    for n in 1..barcode.len() {
        if produces(&barcode, n) {
            return n as i64;
        }
    }
    barcode.len() as i64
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

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(
                "
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"
            ),
            16
        )
    }
}
