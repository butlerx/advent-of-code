//! Advent of Code 2026 - Day 6
//!
//! <https://adventofcode.com/2026/day/6>

use aoc_shared::{Graph, Grid, Point};
use std::collections::HashSet;

fn parse_input(input: &str) -> Graph<usize> {
    input
        .trim()
        .lines()
        .filter_map(|line| {
            let (num_str, connection_str) = line.split_once('-')?;
            let num: usize = num_str.parse().ok()?;
            Some((num, connection_str))
        })
        .flat_map(|(num, connection_str)| {
            connection_str
                .split(',')
                .filter_map(|s| s.parse::<usize>().ok())
                .map(move |other| (num, other))
        })
        .collect()
}

fn peel(adj: &Graph<usize>) -> Graph<usize> {
    let ring: HashSet<usize> = adj.nodes().filter(|&id| adj.degree(id) < 4).collect();
    adj.without(&ring)
}

fn layout(adj: &Graph<usize>) -> Option<Grid<usize>> {
    let edge = i64::try_from(adj.len().isqrt()).ok()? - 1;
    let is_corner = |id: &usize| adj.degree(*id) == 2;

    let a = adj.nodes().find(is_corner)?;
    let da = adj.bfs(a);
    let b = adj
        .nodes()
        .find(|id| is_corner(id) && da.get(id) == Some(&edge))?;
    let db = adj.bfs(b);

    Some(
        da.iter()
            .filter_map(|(&id, &d1)| {
                let d2 = *db.get(&id)?;
                Some((
                    id,
                    Point::new(i64::midpoint(d1 - d2, edge), i64::midpoint(d1 + d2, -edge)),
                ))
            })
            .fold(
                Grid::new(Point::new(edge, edge), 0),
                |mut grid, (id, pos)| {
                    if grid.in_bounds(pos) {
                        grid.set(pos, id);
                    }
                    grid
                },
            ),
    )
}

fn locate(adj: &Graph<usize>, anchors: [(usize, Point); 3], target: usize) -> Point {
    let [(id1, p1), (id2, p2), (id3, p3)] = anchors;
    layout(adj)
        .into_iter()
        .flat_map(|grid| grid.orientations())
        .find_map(|grid| {
            let offset = p1 - grid.find_position(id1)?;
            (grid.find_position(id2)? + offset == p2 && grid.find_position(id3)? + offset == p3)
                .then(|| grid.find_position(target))
                .flatten()
                .map(|pos| pos + offset)
        })
        .expect("no orientation fits the anchors")
}

#[must_use]
pub fn part_1(input: &str) -> usize {
    let adj = parse_input(input);

    std::iter::successors(Some(adj), |adj| (adj.len() > 1).then(|| peel(adj)))
        .last()
        .and_then(|adj| adj.nodes().next())
        .unwrap_or_default()
}

/// # Panics
///
/// Panics if no orientation puts lights 1, 2 and 3 on their anchors.
#[must_use]
pub fn part_2(input: &str) -> Point {
    let anchors = [
        (1, Point::new(47, 30)),
        (2, Point::new(29, 59)),
        (3, Point::new(56, 35)),
    ];
    let adj = parse_input(input);
    locate(&adj, anchors, 2026)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(TEST_INPUT), 6);
    }

    #[test]
    fn test_layout() {
        let local = layout(&parse_input(TEST_INPUT)).expect("example should lay out");
        assert_eq!((local.width, local.height), (3, 3));
        assert_eq!(local.get(Point::new(1, 1)), Some(6));
    }

    #[test]
    fn test_locate() {
        let anchors = [
            (1, Point::new(11, 20)),
            (2, Point::new(10, 22)),
            (3, Point::new(12, 20)),
        ];
        assert_eq!(
            locate(&parse_input(TEST_INPUT), anchors, 7),
            Point::new(12, 22)
        );
    }
}
