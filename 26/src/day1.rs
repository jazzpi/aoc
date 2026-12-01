use std::collections::HashMap;

use crate::Part;

pub fn run_part(part: Part, input: &str) -> i64 {
    let ids = parse(input);
    match part {
        Part::One => part1(&ids),
        Part::Two => todo!(),
    }
}

fn parse(input: &str) -> Vec<u64> {
    input
        .lines()
        .map(|line| str::parse(line).unwrap())
        .collect()
}

fn part1(ids: &[u64]) -> i64 {
    let mut counts = HashMap::new();
    for id in ids {
        *counts.entry(*id).or_insert(0u64) += 1;
    }
    let n = counts.len();
    if n < 3 {
        log::error!("Not enough IDs");
    }

    // TODO: why is the map() necessary?
    let mut counts: Vec<_> = counts.iter().map(|(k, v)| (*k, *v)).collect();
    counts.sort_by_key(|&(_, count)| count);
    (counts[n - 3].0 * counts[n - 2].0 * counts[n - 1].0) as i64
}

#[cfg(test)]
mod tests {
    const EXAMPLE_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_example() {
        assert_eq!(super::part1(&super::parse(EXAMPLE_INPUT)), 186276);
    }
}
