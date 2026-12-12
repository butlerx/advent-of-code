//! Advent of Code 2026 - Day 12
//!
//! <https://adventofcode.com/2026/day/12>

use aoc_shared::{Grid, Point};
use std::{cmp::Reverse, collections::BinaryHeap, iter::once};

const NORTH: usize = 0;
const EAST: usize = 1;
const SOUTH: usize = 2;
const WEST: usize = 3;
const EXPANSIONS: u32 = 8;

type Port = (usize, usize);
type Summary = Vec<Door>;

struct Door {
    port: Port,
    links: Vec<(usize, usize)>,
}

pub struct Room {
    pub name: u8,
    pub recursive: Grid<u8>,
    pub mundane: Grid<u8>,
}

fn parse_grid(block: &str) -> Grid<u8> {
    block.lines().map(|l| l.bytes().collect()).collect()
}

impl From<&str> for Room {
    fn from(section: &str) -> Self {
        let mut blocks = section.split("\n\n");
        let name = blocks
            .next()
            .expect("room name")
            .trim()
            .trim_start_matches("Room ")
            .trim_end_matches(':')
            .trim_matches('"')
            .bytes()
            .next()
            .expect("room name character");
        let recursive = blocks.next().map(parse_grid).expect("recursive grid");
        let mundane = blocks.next().map(parse_grid).expect("mundane grid");
        Room {
            name,
            recursive,
            mundane,
        }
    }
}

fn door(side: usize, width: i64) -> Point {
    let mid = width / 2;
    match side {
        NORTH => Point::new(mid, 0),
        EAST => Point::new(width - 1, mid),
        SOUTH => Point::new(mid, width - 1),
        _ => Point::new(0, mid),
    }
}

fn compact(ports: &[Port], dist: &[Vec<Option<usize>>]) -> Summary {
    let live: Vec<usize> = (0..ports.len())
        .filter(|&i| {
            dist[i]
                .iter()
                .enumerate()
                .any(|(j, d)| j != i && d.is_some())
        })
        .collect();
    live.iter()
        .map(|&i| Door {
            port: ports[i],
            links: live
                .iter()
                .enumerate()
                .filter(|&(_, &j)| j != i)
                .filter_map(|(k, &j)| dist[i][j].map(|d| (k, d)))
                .collect(),
        })
        .collect()
}

fn mundane_summary(grid: &Grid<u8>) -> Summary {
    let width = i64::try_from(grid.width).expect("room too large");
    let index =
        |point: Point| usize::try_from(point.y * width + point.x).expect("point inside room");
    let flood = |start: Point| {
        let mut dist = vec![None; grid.width * grid.height];
        dist[index(start)] = Some(0);
        let mut frontier = vec![start];
        let mut steps = 0;
        while !frontier.is_empty() {
            steps += 1;
            frontier = frontier
                .iter()
                .flat_map(Point::neighbours)
                .filter(|&next| grid.get(next) == Some(b'.'))
                .filter(|&next| dist[index(next)].is_none())
                .collect();
            for &next in &frontier {
                dist[index(next)] = Some(steps);
            }
        }
        dist
    };
    let ports: Vec<Port> = (0..4).map(|side| (side, 0)).collect();
    let dist: Vec<Vec<Option<usize>>> = (0..4)
        .map(|from| {
            let reached = flood(door(from, width));
            (0..4).map(|to| reached[index(door(to, width))]).collect()
        })
        .collect();
    compact(&ports, &dist)
}

struct Edges {
    starts: Vec<usize>,
    targets: Vec<(usize, usize)>,
}

impl Edges {
    fn new<I: Iterator<Item = (usize, usize)>>(count: usize, links: impl Fn(usize) -> I) -> Self {
        Edges {
            starts: once(0)
                .chain((0..count).scan(0, |total, node| {
                    *total += links(node).count();
                    Some(*total)
                }))
                .collect(),
            targets: (0..count).flat_map(&links).collect(),
        }
    }

    fn len(&self) -> usize {
        self.starts.len() - 1
    }

    fn from(&self, node: usize) -> &[(usize, usize)] {
        &self.targets[self.starts[node]..self.starts[node + 1]]
    }
}

fn shortest_paths(edges: &Edges, start: usize, targets: &[usize]) -> Vec<Option<usize>> {
    let mut dist = vec![usize::MAX; edges.len()];
    dist[start] = 0;
    let mut remaining = targets.iter().filter(|&&node| node != start).count();
    let mut heap = BinaryHeap::from([Reverse((0, start))]);
    while let Some(Reverse((steps, node))) = heap.pop() {
        if steps > dist[node] {
            continue;
        }
        if node != start && targets.contains(&node) {
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
        for &(next, cost) in edges.from(node) {
            let total = steps + cost;
            if total < dist[next] {
                dist[next] = total;
                heap.push(Reverse((total, next)));
            }
        }
    }
    targets
        .iter()
        .map(|&node| Some(dist[node]).filter(|&d| d != usize::MAX))
        .collect()
}

fn recursive_summary<'a>(grid: &Grid<u8>, level: u32, below: impl Fn(u8) -> &'a Summary) -> Summary {
    let size = grid.width;
    let span = size.pow(level - 1);
    let children: Vec<&Summary> = grid.iter().map(|(_, &name)| below(name)).collect();
    let offsets: Vec<usize> = children
        .iter()
        .scan(0, |total, child| {
            let start = *total;
            *total += child.len();
            Some(start)
        })
        .collect();
    let nodes: Vec<(usize, &Door)> = children
        .iter()
        .enumerate()
        .flat_map(|(cell, child)| child.iter().map(move |door| (cell, door)))
        .collect();
    let neighbour = |cell: usize, (side, index): Port| -> Option<usize> {
        let (y, x) = (cell / size, cell % size);
        let (ny, nx) = match side {
            NORTH => (y.checked_sub(1)?, x),
            SOUTH => (y + 1, x),
            WEST => (y, x.checked_sub(1)?),
            _ => (y, x + 1),
        };
        let other = (ny < size && nx < size).then_some(ny * size + nx)?;
        let port = ((side + 2) % 4, index);
        children[other]
            .iter()
            .position(|door| door.port == port)
            .map(|k| offsets[other] + k)
    };
    let across: Vec<Option<usize>> = nodes
        .iter()
        .map(|&(cell, door)| neighbour(cell, door.port))
        .collect();
    let edges = Edges::new(nodes.len(), |node| {
        let (cell, door) = nodes[node];
        let base = offsets[cell];
        door.links
            .iter()
            .map(move |&(other, steps)| (base + other, steps))
            .chain(across[node].map(|next| (next, 1)))
    });
    let (targets, ports): (Vec<usize>, Vec<Port>) = nodes
        .iter()
        .enumerate()
        .filter_map(|(node, &(cell, door))| {
            let (y, x) = (cell / size, cell % size);
            let (edge, index) = door.port;
            match edge {
                NORTH if y == 0 => Some((node, (NORTH, x * span + index))),
                SOUTH if y == size - 1 => Some((node, (SOUTH, x * span + index))),
                WEST if x == 0 => Some((node, (WEST, y * span + index))),
                EAST if x == size - 1 => Some((node, (EAST, y * span + index))),
                _ => None,
            }
        })
        .unzip();
    let dist: Vec<Vec<Option<usize>>> = targets
        .iter()
        .map(|&start| shortest_paths(&edges, start, &targets))
        .collect();
    compact(&ports, &dist)
}

struct Workshop {
    rooms: Vec<Room>,
    slots: Vec<Option<usize>>,
}

impl Workshop {
    fn new(input: &str) -> Self {
        let rooms: Vec<Room> = input.trim().split("\n\n\n").map(Room::from).collect();
        let slots = (0..=u8::MAX)
            .map(|name| rooms.iter().position(|room| room.name == name))
            .collect();
        Workshop { rooms, slots }
    }

    fn slot(&self, name: u8) -> usize {
        self.slots[usize::from(name)].expect("room defined")
    }

    fn expand(&self, levels: u32) -> Vec<Summary> {
        let mundane = self
            .rooms
            .iter()
            .map(|room| mundane_summary(&room.mundane))
            .collect();
        (1..=levels).fold(mundane, |below: Vec<Summary>, level| {
            self.rooms
                .iter()
                .map(|room| {
                    recursive_summary(&room.recursive, level, |name| &below[self.slot(name)])
                })
                .collect()
        })
    }
}

#[must_use]
pub fn part_1(input: &str) -> usize {
    let workshop = Workshop::new(input);
    let summaries = workshop.expand(EXPANSIONS + 1);
    let top = &summaries[workshop.slot(b'T')];
    top.iter()
        .filter(|door| door.port.0 == WEST)
        .flat_map(|door| &door.links)
        .filter(|&&(other, _)| top[other].port.0 == EAST)
        .map(|&(_, steps)| steps)
        .min()
        .expect("path across workshop")
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = r#"
Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(TEST_INPUT), 19_472_200);
    }
}
