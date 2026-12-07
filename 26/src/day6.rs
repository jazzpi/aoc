use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::{self},
};

use itertools::Itertools;

use crate::Part;

pub fn run_part(part: Part, input: &str) -> i64 {
    let data = parse(input);
    match part {
        Part::One => part1(&data),
        Part::Two => {
            // This joker created a part where the answer is not one number...
            let (row, col) = part2(&data, DEFAULT_COORDS, 2026);
            row * 100 + col
        }
    }
}

type Connections = HashMap<usize, HashSet<usize>>;

fn parse(input: &str) -> Connections {
    let mut result = Connections::new();

    for line in input.trim().lines() {
        let (from, to) = line.split_once('-').unwrap();
        let from: usize = from.parse::<usize>().unwrap() - 1;
        let to: Vec<usize> = to
            .split(',')
            .map(|s| s.parse::<usize>().unwrap() - 1)
            .collect();
        for &t in &to {
            result.entry(t).or_default().insert(from);
        }
        let entry = result.entry(from).or_default();
        entry.extend(to);
    }

    result
}

fn part1(connections: &Connections) -> i64 {
    let grid = solve_grid(connections);
    grid.center().unwrap() as i64 + 1
}

fn solve_grid(connections: &Connections) -> Grid {
    let n = connections.len();
    let mut grid = Grid::new(n);
    println!("Solving {n} lights ({}x{} grid)", grid.side, grid.side);
    let corner = find_corner(connections);
    grid.place(corner, (0, 0), &connections[&corner]);
    let mut to_place: VecDeque<usize> = connections[&corner]
        .iter()
        .copied()
        .sorted_unstable_by_key(|l| connections[l].len())
        .collect();
    while let Some(light) = to_place.pop_front() {
        // println!("{grid:?}");
        grid.find_place(light, &connections[&light]);
        for &l in &connections[&light] {
            if !grid.is_placed(l) && !to_place.contains(&l) {
                let idx =
                    to_place.partition_point(|&other| grid.edge_dist(other) < grid.edge_dist(l));
                to_place.insert(idx, l);
            }
        }
    }
    grid
}

fn find_corner(connections: &Connections) -> usize {
    for (&src, dest) in connections {
        if dest.len() == 2 {
            return src;
        }
    }
    panic!("No corner found!");
}

struct Grid {
    fwd: Vec<Vec<Option<usize>>>,
    bwd: HashMap<usize, (usize, usize)>,
    edge_dist: HashMap<usize, usize>,
    side: usize,
}

impl Grid {
    pub fn new(n: usize) -> Self {
        let side = n.isqrt();
        assert!(side % 2 == 1, "Even-sided square does not have a center");
        assert_eq!(side * side, n, "Not a square ({n} entries)");
        Self {
            fwd: vec![vec![None; side]; side],
            bwd: HashMap::new(),
            edge_dist: HashMap::new(),
            side,
        }
    }

    pub fn edge_dist(&self, light: usize) -> usize {
        self.edge_dist.get(&light).copied().unwrap_or(usize::MAX)
    }

    pub fn center(&self) -> Option<usize> {
        let i = self.side / 2;
        self.fwd[i][i]
    }

    pub fn place(&mut self, light: usize, at: (usize, usize), connections: &HashSet<usize>) {
        assert!(
            self.fwd[at.0][at.1].is_none(),
            "{at:?} is already occupied!"
        );
        self.fwd[at.0][at.1] = Some(light);
        self.bwd.insert(light, at);
        if self.bwd.len() == 1 {
            // First point to be inserted -- seed `edge_dist`
            self.edge_dist.insert(light, 0);
        }
        let next_dist = self.edge_dist(light) + 1;
        for &neighbor in connections {
            let entry = self.edge_dist.entry(neighbor).or_insert(usize::MAX);
            *entry = (*entry).min(next_dist);
        }
    }

    pub fn find_place(&mut self, light: usize, connections: &HashSet<usize>) {
        assert!(!connections.is_empty());
        let neighbor = connections
            .iter()
            .copied()
            .filter(|l| self.bwd.contains_key(l))
            .min_by_key(|&l| self.edge_dist(l))
            .unwrap();
        let neighbor = self.bwd[&neighbor];
        for coord in self.adjacent(neighbor) {
            let x_edge = coord.0 == 0 || coord.0 == self.side - 1;
            let y_edge = coord.1 == 0 || coord.1 == self.side - 1;
            let edge = x_edge || y_edge;
            let corner = x_edge && y_edge;
            match (connections.len(), edge, corner) {
                (4, false, false) => (),
                (3, true, false) => (),
                (2, true, true) => (),
                _ => continue,
            }
            if self.is_valid(coord, connections) {
                if edge {
                    self.edge_dist.insert(light, 0);
                }
                self.place(light, coord, connections);
                return;
            }
        }
        panic!("Couldn't find valid place for {light} in {self:?}");
    }

    pub fn is_placed(&self, light: usize) -> bool {
        self.bwd.contains_key(&light)
    }

    fn is_valid(&self, at: (usize, usize), connections: &HashSet<usize>) -> bool {
        if self.fwd[at.0][at.1].is_some() {
            return false;
        }
        for neighbor in connections {
            let Some(neighbor) = self.bwd.get(neighbor) else {
                continue;
            };
            if at.0.abs_diff(neighbor.0) > 1 || at.1.abs_diff(neighbor.1) > 1 {
                return false;
            }
        }
        for coord in self.adjacent(at) {
            if let Some(neighbor) = self.fwd[coord.0][coord.1]
                && !connections.contains(&neighbor)
            {
                return false;
            }
        }
        true
    }

    fn adjacent(&self, coord: (usize, usize)) -> impl Iterator<Item = (usize, usize)> + use<> {
        let side = self.side as isize;
        [(-1, 0), (1, 0), (0, -1), (0, 1)]
            .iter()
            .filter_map(move |off| {
                let c = (coord.0 as isize + off.0, coord.1 as isize + off.1);
                if c.0 < 0 || c.0 >= side || c.1 < 0 || c.1 >= side {
                    None
                } else {
                    Some((c.0 as usize, c.1 as usize))
                }
            })
    }

    pub fn backward_map(&self) -> &HashMap<usize, (usize, usize)> {
        &self.bwd
    }
}

impl fmt::Debug for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let width = (self.side * self.side).ilog10() as usize + 1;
        let write_light = |f: &mut fmt::Formatter<'_>, l| match l {
            Some(l) => write!(f, "{:^1$}", l, width),
            None => write!(f, "{:^1$}", "?", width),
        };
        let write_row = |f: &mut fmt::Formatter<'_>, row: &[Option<usize>]| -> Result<_, _> {
            write!(f, "  ")?;
            write_light(f, row[0])?;
            for col in &row[1..] {
                write!(f, "--")?;
                write_light(f, *col)?;
            }
            writeln!(f)?;
            Ok(())
        };
        writeln!(f, "Grid {{")?;
        write_row(f, &self.fwd[0])?;
        for row in &self.fwd[1..] {
            for _ in 0..self.side {
                write!(f, "  {:^1$}", "|", width)?;
            }
            writeln!(f)?;
            write_row(f, row)?;
        }
        write!(f, "}}")
    }
}

const DEFAULT_COORDS: [(isize, isize); 3] = [(47, 30), (29, 59), (56, 35)];

fn part2(connections: &Connections, coords: [(isize, isize); 3], target: usize) -> (i64, i64) {
    let grid = solve_grid(connections);
    let mut bwd: HashMap<usize, (isize, isize)> = grid
        .backward_map()
        .iter()
        .map(|(&k, &c)| (k, (c.0 as isize, c.1 as isize)))
        .collect();
    let delta = |a: (isize, isize), b: (isize, isize)| (b.0 - a.0, b.1 - a.1);
    let expected_d1 = delta(coords[0], coords[1]);
    let c1 = bwd[&0];
    let c2 = bwd[&1];
    let actual_d1 = delta(c1, c2);
    if (actual_d1.0 != 0 && actual_d1.0.abs() != expected_d1.0.abs())
        || (actual_d1.1 != 0 && actual_d1.1.abs() != expected_d1.1.abs())
    {
        transpose(&mut bwd, c1);
    }
    let c2 = bwd[&1];
    let actual_d1 = delta(c1, c2);
    if actual_d1.0 == -expected_d1.0 {
        flip_y(&mut bwd, c1.0);
    } else if actual_d1.0 != expected_d1.0 {
        panic!("Wrong operations...");
    }
    let c2 = bwd[&1];
    let actual_d1 = delta(c1, c2);
    if actual_d1.1 == -expected_d1.1 {
        flip_x(&mut bwd, c1.1);
    } else if actual_d1.0 != expected_d1.0 {
        panic!("Wrong operations...")
    }
    translate(&mut bwd, delta(c1, coords[0]));
    assert_eq!(bwd[&0], coords[0]);
    assert_eq!(bwd[&1], coords[1]);
    assert_eq!(bwd[&2], coords[2]);

    assert!(target >= 1);
    let target = bwd[&(target - 1)];
    (target.0 as i64, target.1 as i64)
}

fn transpose(bwd: &mut HashMap<usize, (isize, isize)>, about: (isize, isize)) {
    for coord in bwd.values_mut() {
        *coord = (about.0 + coord.1 - about.1, about.1 + coord.0 - about.0)
    }
}

fn translate(bwd: &mut HashMap<usize, (isize, isize)>, delta: (isize, isize)) {
    for coord in bwd.values_mut() {
        *coord = (coord.0 + delta.0, coord.1 + delta.1)
    }
}

fn flip_y(bwd: &mut HashMap<usize, (isize, isize)>, about: isize) {
    for coord in bwd.values_mut() {
        *coord = (about - (coord.0 - about), coord.1)
    }
}

fn flip_x(bwd: &mut HashMap<usize, (isize, isize)>, about: isize) {
    for coord in bwd.values_mut() {
        *coord = (coord.0, about - (coord.1 - about))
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
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"
            )),
            6
        );
    }

    #[test]
    fn part2_example() {
        const COORDS: [(isize, isize); 3] = [(11, 20), (10, 22), (12, 20)];
        assert_eq!(
            part2(
                &parse(
                    "
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"
                ),
                COORDS,
                7
            ),
            (12, 22)
        );
    }
}
