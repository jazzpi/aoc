use crate::Part;

pub fn run_part(part: Part, input: &str) -> i64 {
    let map = parse(input);
    match part {
        Part::One => part1(&map),
        Part::Two => todo!(),
    }
}

#[derive(PartialEq, Clone, Copy)]
enum Cell {
    Tree,
    Ground,
}

impl Cell {
    pub fn from(c: char) -> Self {
        match c {
            '#' => Cell::Tree,
            '.' => Cell::Ground,
            _ => panic!("Unknown cell: {c}"),
        }
    }
}

type Map = Vec<Vec<Cell>>;

fn parse(input: &str) -> Map {
    let mut map = Map::new();
    let mut line_length = None;

    for line in input.trim().lines() {
        let len = line.len();
        match line_length {
            Some(line_length) => assert_eq!(len, line_length),
            None => line_length = Some(len),
        }

        let row: Vec<Cell> = line.chars().map(Cell::from).collect();
        map.push(row);
    }

    map
}

fn part1(map: &Map) -> i64 {
    let mut squares = 0;
    let max_row = map.len() - 1;
    for (y, row) in map.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell == Cell::Ground {
                continue;
            }
            // TODO: we could bound the search space a bit: e.g. if we're in the second to last row
            // we only have to check the cell directly to the right
            // TODO: if we have a row "#.#.#.#" we will check a ground cell 9 times
            for right in right_trees(row, x) {
                let down = y + right - x;
                if down > max_row {
                    continue;
                }
                if map[down][x] == Cell::Tree && map[down][right] == Cell::Tree {
                    squares += 1;
                }
            }
        }
    }
    squares
}

fn right_trees(row: &[Cell], x: usize) -> TreeIterator<'_> {
    TreeIterator { row, x: x + 1 }
}

struct TreeIterator<'a> {
    row: &'a [Cell],
    x: usize,
}
impl<'a> Iterator for TreeIterator<'a> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        while self.x < self.row.len() {
            let x = self.x;
            self.x += 1;
            if self.row[x] == Cell::Tree {
                return Some(x);
            }
        }
        None
    }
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
