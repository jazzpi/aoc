use std::collections::BTreeSet;

use crate::Part;

pub fn run_part(part: Part, input: &str) -> i64 {
    let map = parse(input);
    match part {
        Part::One => part1(&map),
        Part::Two => todo!(),
    }
}

struct Map {
    rows: usize,
    cols: usize,
    trees: Vec<BTreeSet<usize>>,
}

impl Map {
    pub fn new(cols: usize, trees: Vec<BTreeSet<usize>>) -> Self {
        Self {
            rows: trees.len(),
            cols,
            trees,
        }
    }

    pub fn in_bounds(&self, row: usize, col: usize) -> bool {
        row < self.rows && col < self.cols
    }

    pub fn is_tree(&self, row: usize, col: usize) -> bool {
        self.trees[row].contains(&col)
    }

    pub fn trees(&self) -> &[BTreeSet<usize>] {
        &self.trees
    }
}

fn parse(input: &str) -> Map {
    let mut trees = Vec::new();
    let mut cols = None;

    for line in input.trim().lines() {
        let len = line.len();
        match cols {
            Some(cols) => assert_eq!(len, cols),
            None => cols = Some(len),
        }

        let row: BTreeSet<usize> = line
            .chars()
            .enumerate()
            .filter_map(|(col, c)| match c {
                '#' => Some(col),
                _ => None,
            })
            .collect();
        trees.push(row);
    }

    Map::new(cols.expect("Empty input?"), trees)
}

fn part1(map: &Map) -> i64 {
    let mut squares = 0;
    for (y, row) in map.trees().iter().enumerate() {
        for (i, &x) in row.iter().enumerate() {
            // TODO: we could bound the search space a bit: e.g. if we're in the second to last row
            // we only have to check the cell directly to the right
            for &right in row.iter().skip(i + 1) {
                let down = y + right - x;
                if !map.in_bounds(down, right) {
                    continue;
                }
                if map.is_tree(down, x) && map.is_tree(down, right) {
                    squares += 1;
                }
            }
        }
    }
    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(&parse(
                "
#...#
.....
.....
.....
#...#
"
            )),
            1
        );
        assert_eq!(
            part1(&parse(
                "
.#..#
.....
.....
.#..#
.....

"
            )),
            1
        );
        assert_eq!(
            part1(&parse(
                "
.....
.....
.##..
.##..
.....
"
            )),
            1
        );
        assert_eq!(
            part1(&parse(
                "
#.###
.##.#
##.##
.#.#.
.##.#
"
            )),
            1
        );
        assert_eq!(
            part1(&parse(
                "
#..#
.##.
.##.
#..#
"
            )),
            2
        );
        assert_eq!(
            part1(&parse(
                "
#...#
.....
..#.#
.....
#.#.#
"
            )),
            2
        );
        assert_eq!(
            part1(&parse(
                "
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"
            )),
            2
        );
        assert_eq!(
            part1(&parse(
                "
.##..
.##.#
.....
#.##.
..##.
"
            )),
            2
        );
        assert_eq!(
            part1(&parse(
                "
#.#.#
.....
#.#.#
.....
#.#.#
"
            )),
            5
        );
        assert_eq!(
            part1(&parse(
                "
#####
#####
#####
#####
#####
"
            )),
            30
        );
    }
}
