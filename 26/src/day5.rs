use std::collections::HashSet;

use itertools::{Itertools, repeat_n};

use crate::Part;

pub fn run_part(part: Part, input: &str) -> String {
    let data = parse(input);
    let result = match part {
        Part::One => part1(&data),
        Part::Two => part2(&data),
    };
    format!("{result}")
}

#[derive(Clone, Copy)]
enum Button {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    Oct,
    Bksp,
}

fn parse(input: &str) -> Vec<Button> {
    input
        .trim()
        .split(' ')
        .map(|b| {
            assert!(b.starts_with('[') && b.ends_with(']'));
            let b = &b[1..b.len() - 1];
            let n = b.len();
            let parse = |s: &str| s.parse().expect("Invalid digit");
            if n == 1 {
                Button::Append(parse(b))
            } else if n == 2 && b.starts_with('*') {
                Button::Multiply(parse(&b[1..]))
            } else if n == 2 && b.starts_with('/') {
                Button::Divide(parse(&b[1..]))
            } else if n == 4 && &b[1..3] == "->" {
                Button::Replace(parse(&b[0..1]), parse(&b[3..]))
            } else if b == "oct" {
                Button::Oct
            } else if b == "bksp" {
                Button::Bksp
            } else {
                panic!("Unknown button: {b}");
            }
        })
        .collect()
}

fn part1(buttons: &[Button]) -> i64 {
    let mut numbers = HashSet::new();
    for n in 1..=3 {
        for sequence in repeat_n(buttons.iter().copied(), n).multi_cartesian_product() {
            numbers.insert(sequence.iter().fold(0, |acc, &btn| apply(acc, btn)));
        }
    }
    numbers.iter().sum()
}

fn apply(acc: i64, btn: Button) -> i64 {
    match btn {
        Button::Append(d) => acc * 10 + d,
        Button::Multiply(d) => acc * d,
        Button::Divide(d) => acc / d,
        Button::Replace(a, b) => acc
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse()
            .unwrap(),
        Button::Oct => format!("{acc:o}").parse().unwrap(),
        Button::Bksp => acc / 10,
    }
}

fn part2(buttons: &[Button]) -> i64 {
    let mut numbers = HashSet::new();
    let mut fresh = HashSet::new();
    fresh.insert(0);
    while !fresh.is_empty() {
        let mut next = HashSet::new();
        for &acc in &fresh {
            numbers.insert(acc);
            for &btn in buttons {
                let n = apply(acc, btn);
                if n <= 9999 && !numbers.contains(&n) && !fresh.contains(&n) {
                    next.insert(n);
                }
            }
        }
        fresh = next;
    }
    numbers.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse("[9] [*9] [/2] [1->9] [oct] [bksp]")), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse("[9] [*9] [/2] [1->9] [oct] [bksp]")), 35332647);
    }
}
