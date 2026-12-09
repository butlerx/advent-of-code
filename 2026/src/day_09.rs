//! Advent of Code 2026 - Day 9
//!
//! <https://adventofcode.com/2026/day/9>

use aoc_shared::{Grid, Point};
use std::iter::successors;

const UP: u8 = 1;
const DOWN: u8 = 2;
const LEFT: u8 = 4;
const RIGHT: u8 = 8;

const SHAPES: [(u8, u8, usize); 6] = [
    (b'|', UP | DOWN, 2),
    (b'-', LEFT | RIGHT, 3),
    (b'F', DOWN | RIGHT, 5),
    (b'7', DOWN | LEFT, 7),
    (b'L', UP | RIGHT, 11),
    (b'J', UP | LEFT, 13),
];

const ALL: u8 = (1 << SHAPES.len()) - 1;

const NEIGHBOURS: [(Point, u8, u8); 4] = [
    (Point::new(0, -1), UP, DOWN),
    (Point::new(0, 1), DOWN, UP),
    (Point::new(-1, 0), LEFT, RIGHT),
    (Point::new(1, 0), RIGHT, LEFT),
];

fn parse_input(input: &str) -> Grid<u8> {
    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            l.bytes()
                .map(|b| match b {
                    b'#' => 0,
                    b'.' => ALL,
                    _ => SHAPES
                        .iter()
                        .position(|&(c, _, _)| c == b)
                        .map_or(0, |i| 1 << i),
                })
                .collect()
        })
        .collect()
}

fn shapes(set: u8) -> impl Iterator<Item = (usize, u8)> {
    SHAPES
        .iter()
        .enumerate()
        .filter(move |&(i, _)| set & (1 << i) != 0)
        .map(|(i, &(_, d, _))| (i, d))
}

fn narrow(grid: &Grid<u8>, pos: Point, set: u8) -> u8 {
    NEIGHBOURS.iter().fold(set, |set, &(offset, dir, opp)| {
        let neighbour = grid.get(pos + offset).unwrap_or(0);
        let allowed = |d: u8| {
            let wants = d & dir != 0;
            if neighbour == 0 {
                !wants
            } else {
                shapes(neighbour).any(|(_, n)| (n & opp != 0) == wants)
            }
        };
        shapes(set)
            .filter(|&(_, d)| allowed(d))
            .fold(0, |acc, (i, _)| acc | (1 << i))
    })
}

fn step(grid: &Grid<u8>) -> Option<Grid<u8>> {
    let changes: Vec<_> = grid
        .iter()
        .map(|(pos, &set)| (pos, narrow(grid, pos, set)))
        .filter(|&(pos, set)| grid.get(pos) != Some(set))
        .collect();
    (!changes.is_empty()).then(|| {
        changes
            .into_iter()
            .fold(grid.clone(), |mut next, (pos, set)| {
                next.set(pos, set);
                next
            })
    })
}

fn print_time(grid: &Grid<u8>) -> usize {
    grid.iter()
        .filter(|&(_, set)| set.is_power_of_two())
        .map(|(pos, set)| {
            SHAPES[set.trailing_zeros() as usize].2
                * usize::try_from(1 + pos.y + 1000 * pos.x).expect("in bounds")
        })
        .sum()
}

fn settle(grid: Grid<u8>) -> Grid<u8> {
    successors(Some(grid), step).last().expect("starts with a grid")
}

fn fixed(set: u8) -> u8 {
    shapes(set).fold(UP | DOWN | LEFT | RIGHT, |acc, (_, d)| acc & d)
}

fn possible(set: u8) -> u8 {
    shapes(set).fold(0, |acc, (_, d)| acc | d)
}

fn neighbour(dir: u8) -> (Point, u8) {
    NEIGHBOURS
        .iter()
        .find(|&&(_, d, _)| d == dir)
        .map(|&(offset, _, opp)| (offset, opp))
        .expect("single direction")
}

fn other_end(grid: &Grid<u8>, start: Point) -> (Point, usize) {
    let first = fixed(grid.get(start).unwrap_or(0));
    successors(Some((start, first, 1)), |&(pos, out, len)| {
        (out != 0).then(|| {
            let (offset, from) = neighbour(out);
            let next = pos + offset;
            (next, fixed(grid.get(next).unwrap_or(0)) & !from, len + 1)
        })
    })
    .last()
    .map(|(pos, _, len)| (pos, len))
    .expect("path has an end")
}

fn close_loops(grid: &Grid<u8>, cells: usize) -> Option<Grid<u8>> {
    let changes: Vec<_> = grid
        .iter()
        .filter(|&(_, &set)| fixed(set).is_power_of_two())
        .filter_map(|(pos, &set)| {
            let (end, len) = other_end(grid, pos);
            NEIGHBOURS
                .iter()
                .find(|&&(offset, dir, _)| {
                    pos + offset == end && possible(set) & dir != 0 && len < cells
                })
                .map(|&(_, dir, _)| {
                    let keep = shapes(set)
                        .filter(|&(_, d)| d & dir == 0)
                        .fold(0, |acc, (i, _)| acc | (1 << i));
                    (pos, keep)
                })
        })
        .collect();
    (!changes.is_empty()).then(|| {
        changes
            .into_iter()
            .fold(grid.clone(), |mut next, (pos, set)| {
                next.set(pos, set);
                next
            })
    })
}

fn deduce(grid: Grid<u8>, cells: usize) -> Grid<u8> {
    successors(Some(settle(grid)), |g| close_loops(g, cells).map(settle))
        .last()
        .expect("starts with a grid")
}

fn is_single_loop(grid: &Grid<u8>, cells: usize) -> bool {
    grid.iter()
        .find(|&(_, &set)| set != 0)
        .is_some_and(|(start, &set)| {
            successors(Some((start, possible(set) & !(possible(set) - 1))), |&(pos, out)| {
                let (offset, from) = neighbour(out);
                let next = pos + offset;
                (next != start).then(|| (next, possible(grid.get(next).unwrap_or(0)) & !from))
            })
            .count()
                == cells
        })
}

fn solve(grid: Grid<u8>, cells: usize) -> Option<Grid<u8>> {
    let grid = deduce(grid, cells);
    let live = grid.iter().filter(|&(_, &set)| set != 0).count();
    if live < cells {
        return None;
    }
    match grid
        .iter()
        .filter(|&(_, &set)| set.count_ones() > 1)
        .min_by_key(|&(_, &set)| set.count_ones())
    {
        None => is_single_loop(&grid, cells).then_some(grid),
        Some((pos, &set)) => shapes(set).find_map(|(i, _)| {
            let mut guess = grid.clone();
            guess.set(pos, 1 << i);
            solve(guess, cells)
        }),
    }
}

#[must_use]
pub fn part_1(input: &str) -> usize {
    print_time(&settle(parse_input(input)))
}

#[must_use]
pub fn part_2(input: &str) -> usize {
    let grid = parse_input(input);
    let cells = grid.iter().filter(|&(_, &set)| set != 0).count();
    solve(grid, cells).map_or(0, |grid| print_time(&grid))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "...#..
......
F...F.
L..7..
......
...#..";
    const TEST_INPUT_SMALL: &str = "F-7
|#|
L-J";
    const TEST_INPUT_LARGE: &str = "
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(TEST_INPUT), 290_521);
        assert_eq!(part_1(TEST_INPUT_SMALL), 50_104);
        assert_eq!(part_1(TEST_INPUT_LARGE), 1_853_455);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(TEST_INPUT), 662_985);
        assert_eq!(part_2(TEST_INPUT_LARGE), 2_663_193);
    }
}
