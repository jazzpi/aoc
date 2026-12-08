use crate::Part;

pub fn run_part(part: Part, input: &str) -> String {
    let data = parse(input);
    match part {
        Part::One => part1(&data),
        Part::Two => todo!(),
    }
}

struct Input {
    pub seed: String,
    pub start: usize,
    pub length: usize,
}

fn parse(input: &str) -> Input {
    let lines: Vec<_> = input.trim().lines().collect();
    assert_eq!(lines.len(), 3);
    let (t, seed) = lines[0].split_once(": ").unwrap();
    assert_eq!(t, "Seed");
    let (t, start) = lines[1].split_once(": ").unwrap();
    assert_eq!(t, "Password start");
    let (t, length) = lines[2].split_once(": ").unwrap();
    assert_eq!(t, "Password length");
    Input {
        seed: seed.to_owned(),
        start: start.parse().unwrap(),
        length: length.parse().unwrap(),
    }
}

fn part1(input: &Input) -> String {
    let start = input.start - 1;
    let end = start + input.length;
    let mut expanded = input.seed.clone();
    for step in 1.. {
        if expanded.len() >= end {
            break;
        }
        expand(&mut expanded, step);
    }
    expanded[start..end].to_owned()
}

fn expand(pass: &mut String, step: usize) {
    let start = step - 1;
    let end = start + step;
    pass.push_str(&pass[start..end].chars().rev().collect::<String>());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(&parse(
                "
Seed: abcde
Password start: 60
Password length: 8
"
            )),
            "dceacbed"
        );
    }
}
