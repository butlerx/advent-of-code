//! Advent of Code 2026 - Day 3
//!
//! <https://adventofcode.com/2026/day/3>

use aoc_shared::{Grid, Point};

#[must_use]
pub fn part_1(input: &str) -> usize {
    count_squares(input, false)
}

#[must_use]
pub fn part_2(input: &str) -> usize {
    count_squares(input, true)
}

fn count_squares(input: &str, rotated: bool) -> usize {
    let grid = input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect::<Grid<bool>>();
    let trees: Vec<Point> = grid
        .iter()
        .filter(|&(_, &tree)| tree)
        .map(|(point, _)| point)
        .collect();

    trees
        .iter()
        .enumerate()
        .map(|(i, &left)| {
            let max_dy = if rotated { left.x } else { 0 };
            trees[i + 1..]
                .iter()
                .take_while(|&&right| right.y - left.y <= max_dy)
                .filter(|&&right| {
                    let edge = right - left;
                    if edge.x <= 0 {
                        return false;
                    }
                    let turned = Point::new(-edge.y, edge.x);
                    grid.get(left + turned) == Some(true) && grid.get(right + turned) == Some(true)
                })
                .count()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE_SQUARE: [&str; 4] = [
        "#...#
.....
.....
.....
#...#",
        ".#..#
.....
.....
.#..#
.....",
        ".....
.....
.##..
.##..
.....",
        "#.###
.##.#
##.##
.#.#.
.##.#",
    ];

    const TWO_SQUARES: [&str; 4] = [
        "#..#
.##.
.##.
#..#",
        "#...#
.....
..#.#
.....
#.#.#",
        "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
        ".##..
.##.#
.....
#.##.
..##.",
    ];

    const FIVE_SQUARES: &str = "#.#.#
.....
#.#.#
.....
#.#.#";

    const THIRTY_SQUARES: &str = "#####
#####
#####
#####
#####";

    const ROTATED_ONE_SQUARE: [&str; 4] = [
        "#...#
.....
.....
.....
#...#",
        ".#...
....#
.....
#....
...#.",
        "..#..
.....
#...#
.....
..#..",
        "....#..
.......
#......
.......
......#
.......
..#....",
    ];

    const ROTATED_SIX_SQUARES: [&str; 2] = [
        "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
    ];

    const FULL_7X7: &str = "#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn test_part_1_one_square() {
        for map in ONE_SQUARE {
            assert_eq!(part_1(map), 1, "map:\n{map}");
        }
    }

    #[test]
    fn test_part_1_two_squares() {
        for map in TWO_SQUARES {
            assert_eq!(part_1(map), 2, "map:\n{map}");
        }
    }

    #[test]
    fn test_part_1_five_squares() {
        assert_eq!(part_1(FIVE_SQUARES), 5);
    }

    #[test]
    fn test_part_1_thirty_squares() {
        assert_eq!(part_1(THIRTY_SQUARES), 30);
    }

    #[test]
    fn test_part_2_one_square() {
        for map in ROTATED_ONE_SQUARE {
            assert_eq!(part_2(map), 1, "map:\n{map}");
        }
    }

    #[test]
    fn test_part_2_six_squares() {
        for map in ROTATED_SIX_SQUARES {
            assert_eq!(part_2(map), 6, "map:\n{map}");
        }
    }

    #[test]
    fn test_part_2_five_squares() {
        assert_eq!(part_2(ONE_SQUARE[3]), 5);
    }

    #[test]
    fn test_part_2_full_grid() {
        assert_eq!(part_2(FULL_7X7), 196);
    }
}
