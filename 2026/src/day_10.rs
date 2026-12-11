//! Advent of Code 2026 - Day 10
//!
//! <https://adventofcode.com/2026/day/10>

use aoc_shared::{Graph, Point, astar, distances_to};
use std::collections::HashMap;

const DIRECTIONS: [Point; 4] = [
    Point::new(0, -1),
    Point::new(0, 1),
    Point::new(-1, 0),
    Point::new(1, 0),
];

struct Region {
    graph: Graph<Point>,
    robots: Vec<Point>,
    shelters: Vec<Point>,
}

impl From<&str> for Region {
    fn from(section: &str) -> Self {
        let tiles: HashMap<Point, char> = section
            .lines()
            .zip(0..)
            .flat_map(|(line, y)| {
                line.chars()
                    .zip(0..)
                    .filter(|&(c, _)| c != '#')
                    .map(move |(c, x)| (Point::new(x, y), c))
            })
            .collect();
        let find = |target| {
            tiles
                .iter()
                .filter(move |&(_, &c)| c == target)
                .map(|(&p, _)| p)
        };
        Region {
            graph: tiles
                .keys()
                .flat_map(|&pos| {
                    pos.neighbours()
                        .into_iter()
                        .filter(|n| tiles.contains_key(n))
                        .map(move |n| (pos, n))
                })
                .collect(),
            robots: find('@').collect(),
            shelters: find('S').collect(),
        }
    }
}

struct Maze {
    moves: Vec<[usize; 4]>,
    shelter: Vec<bool>,
    start: usize,
}

impl Maze {
    fn pair_distances(&self, other: &Self) -> Vec<Option<usize>> {
        let width = other.moves.len();
        distances_to(
            self.moves.len() * width,
            |s| {
                let (p, q) = (s / width, s % width);
                (0..4).map(move |d| self.moves[p][d] * width + other.moves[q][d])
            },
            (0..self.moves.len() * width)
                .filter(|&s| self.shelter[s / width] && other.shelter[s % width]),
        )
    }
}

impl Region {
    fn find_moves(&self) -> usize {
        let costs: Vec<Vec<Option<usize>>> = self
            .robots
            .iter()
            .map(|&robot| {
                let dist = self.graph.bfs(robot);
                self.shelters
                    .iter()
                    .map(|shelter| dist.get(shelter).and_then(|&d| usize::try_from(d).ok()))
                    .collect()
            })
            .collect();
        let n = self.shelters.len();
        let start: Vec<Option<usize>> = (0..1usize << n).map(|m| (m == 0).then_some(0)).collect();
        costs
            .iter()
            .fold(start, |best, row| {
                (0..1usize << n)
                    .map(|mask| {
                        row.iter()
                            .enumerate()
                            .filter(|&(j, _)| mask & (1 << j) != 0)
                            .filter_map(|(j, &cost)| Some(best[mask ^ (1 << j)]? + cost?))
                            .min()
                    })
                    .collect()
            })
            .into_iter()
            .flatten()
            .min()
            .expect("every robot reaches a shelter")
    }

    fn maze(&self, robot: Point) -> Maze {
        let tiles: Vec<Point> = self.graph.reachable(robot).into_iter().collect();
        let index: HashMap<Point, usize> = tiles.iter().zip(0..).map(|(&p, i)| (p, i)).collect();
        Maze {
            moves: tiles
                .iter()
                .map(|&pos| {
                    DIRECTIONS.map(|dir| {
                        let next = pos + dir;
                        index[if self.graph.has_edge(pos, next) { &next } else { &pos }]
                    })
                })
                .collect(),
            shelter: tiles.iter().map(|p| self.shelters.contains(p)).collect(),
            start: index[&robot],
        }
    }

    fn find_broadcast_moves(&self) -> usize {
        let mazes: Vec<Maze> = self.robots.iter().map(|&r| self.maze(r)).collect();
        let pairs: Vec<(usize, usize, Vec<Option<usize>>)> = (0..mazes.len())
            .flat_map(|i| (i + 1..mazes.len()).map(move |j| (i, j)))
            .map(|(i, j)| (i, j, mazes[i].pair_distances(&mazes[j])))
            .collect();
        astar(
            mazes.iter().map(|m| m.start).collect::<Vec<_>>(),
            |robots| {
                [0, 1, 2, 3].map(|d| {
                    robots
                        .iter()
                        .zip(&mazes)
                        .map(|(&t, m)| m.moves[t][d])
                        .collect::<Vec<_>>()
                })
            },
            |robots| {
                pairs
                    .iter()
                    .map(|(i, j, dist)| dist[robots[*i] * mazes[*j].moves.len() + robots[*j]])
                    .try_fold(0, |acc, d| d.map(|d| acc.max(d)))
            },
            |robots| robots.iter().zip(&mazes).all(|(&t, m)| m.shelter[t]),
        )
        .expect("robots can all reach shelters")
    }
}

#[must_use]
pub fn part_1(input: &str) -> usize {
    input
        .trim()
        .split("\n\n")
        .map(Region::from)
        .map(|region| region.find_moves())
        .product()
}

#[must_use]
pub fn part_2(input: &str) -> usize {
    input
        .trim()
        .split("\n\n")
        .map(Region::from)
        .map(|region| region.find_broadcast_moves())
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(TEST_INPUT), 48384);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(TEST_INPUT), 11_424);
    }
}
