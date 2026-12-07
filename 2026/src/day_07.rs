//! Advent of Code 2026 - Day 7
//!
//! <https://adventofcode.com/2026/day/7>

use aoc_shared::Point;
use std::collections::HashMap;

type Equation<'a> = (HashMap<&'a str, i64>, Point);

enum Instruction<'a> {
    At(Point),
    Offset(Point, &'a str),
    Between(&'a str, &'a str),
}

impl<'a> Instruction<'a> {
    fn equation(self, name: &'a str) -> Equation<'a> {
        let (terms, rhs) = match self {
            Self::At(p) => (vec![(name, 1)], p),
            Self::Offset(d, from) => (vec![(name, 1), (from, -1)], d),
            Self::Between(a, b) => (vec![(name, 2), (a, -1), (b, -1)], Point::new(0, 0)),
        };
        normalize((
            terms.into_iter().fold(HashMap::new(), |mut row, (n, c)| {
                *row.entry(n).or_insert(0) += c;
                row
            }),
            rhs,
        ))
    }
}

fn parse_pair(s: &str) -> Option<Point> {
    let (x, y) = s.split_once(',')?;
    Some(Point::new(x.parse().ok()?, y.parse().ok()?))
}

fn parse_input(input: &str) -> impl Iterator<Item = Equation<'_>> {
    input.trim().lines().filter_map(|l| {
        let (name, rest) = l.split_once(" is ")?;
        let instruction = if let Some(coords) = rest.strip_prefix("at ") {
            Instruction::At(parse_pair(coords)?)
        } else if let Some((offset, from)) = rest.split_once(" from ") {
            Instruction::Offset(parse_pair(offset)?, from)
        } else {
            let (a, b) = rest.strip_prefix("between ")?.split_once(" and ")?;
            Instruction::Between(a, b)
        };
        Some(instruction.equation(name))
    })
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn normalize((mut row, rhs): Equation<'_>) -> Equation<'_> {
    row.retain(|_, c| *c != 0);
    let g = row
        .values()
        .chain([&rhs.x, &rhs.y])
        .fold(0, |g, &c| gcd(g, c))
        .max(1);
    (row.into_iter().map(|(n, c)| (n, c / g)).collect(), rhs / g)
}

fn eliminate<'a>(eq: Equation<'a>, var: &str, (pivot, pivot_rhs): &Equation<'a>) -> Equation<'a> {
    let Some(&k) = eq.0.get(var) else {
        return eq;
    };
    let p = pivot[var];
    let (row, rhs) = eq;
    let row = pivot.iter().fold(
        row.into_iter()
            .map(|(n, c)| (n, c * p))
            .collect::<HashMap<_, _>>(),
        |mut row, (&n, &c)| {
            *row.entry(n).or_insert(0) -= k * c;
            row
        },
    );
    normalize((row, rhs * p - *pivot_rhs * k))
}

fn solve<'a>(equations: impl Iterator<Item = Equation<'a>>) -> HashMap<&'a str, Point> {
    equations
        .fold(HashMap::<&str, Equation>::new(), |pivots, eq| {
            let eq = pivots
                .iter()
                .fold(eq, |eq, (var, pivot)| eliminate(eq, var, pivot));
            let Some(&var) = eq.0.keys().next() else {
                return pivots;
            };
            let mut pivots: HashMap<_, _> = pivots
                .into_iter()
                .map(|(v, pivot)| (v, eliminate(pivot, var, &eq)))
                .collect();
            pivots.insert(var, eq);
            pivots
        })
        .into_iter()
        .filter(|(_, (row, _))| row.len() == 1)
        .map(|(var, (row, rhs))| (var, rhs / row[var]))
        .collect()
}

fn locate(input: &str, target: &str) -> Point {
    solve(parse_input(input))
        .get(target)
        .copied()
        .expect("target location is determined")
}

#[must_use]
pub fn part_1(input: &str) -> Point {
    locate(input, "SHOVEL")
}

#[must_use]
pub fn part_2(input: &str) -> Point {
    locate(input, "X")
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_locate() {
        assert_eq!(locate(TEST_INPUT, "SHOVEL"), Point::new(10185, 13797));
    }
}
