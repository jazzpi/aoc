use std::collections::BTreeSet;

use crate::Part;

pub fn run_part(part: Part, input: &str) -> String {
    let map = parse(input);
    let result = match part {
        Part::One => part1(&map),
        Part::Two => part2(&map),
    };
    format!("{result}")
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

    pub fn rows(&self) -> &[BTreeSet<usize>] {
        &self.trees
    }

    pub fn trees(&self) -> impl Iterator<Item = (usize, usize)> {
        self.trees
            .iter()
            .enumerate()
            .map(|(y, row)| row.iter().map(move |x| (y, *x)))
            .flatten()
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
    for (y, row) in map.rows().iter().enumerate() {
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

fn part2(map: &Map) -> i64 {
    let mut squares = 0;

    let trees: Vec<(usize, usize)> = map.trees().collect();
    let rows = map.rows().len();
    for (i, &(y, x)) in trees.iter().enumerate() {
        for &(y2, x2) in &trees[i + 1..] {
            // We only want trees to the right and down (or level). `trees` is sorted by
            // (row, column) so dy >= 0, but we might get trees to the left (or directly down).
            if x2 <= x {
                continue;
            }
            let dy = y2 - y;
            let dx = x2 - x;
            // We have the top & right corners. So we only need to check bottom & left corners.
            // First check if they're out of bounds: left corner will be left of the top corner by
            // `dy`, bottom corner will be below the right corner by `dx`.
            if dy > x || y2 + dx >= rows {
                continue;
            }
            let br = (y2 + dx, x2 - dy);
            let bl = (br.0 - dy, br.1 - dx);
            if map.is_tree(br.0, br.1) && map.is_tree(bl.0, bl.1) {
                squares += 1;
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

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(&parse(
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
            part2(&parse(
                "
.#...
....#
.....
#....
...#.
"
            )),
            1
        );
        assert_eq!(
            part2(&parse(
                "
..#..
.....
#...#
.....
..#..
"
            )),
            1
        );
        assert_eq!(
            part2(&parse(
                "
....#..
.......
#......
.......
......#
.......
..#....
"
            )),
            1
        );
        assert_eq!(
            part2(&parse(
                "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"
            )),
            6
        );
        assert_eq!(
            part2(&parse(
                "
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"
            )),
            6
        );
        assert_eq!(
            part2(&parse(
                "
#.###
.##.#
##.##
.#.#.
.##.#
"
            )),
            5
        );
        assert_eq!(
            part2(&parse(
                "
#######
#######
#######
#######
#######
#######
#######
"
            )),
            196
        );
    }
}
