//! Advent of Code 2026 - Day 2
//!
//! <https://adventofcode.com/2026/day/2>

use std::iter::successors;

/// Position of a colour on the wheel r→o→y→g→b→v→r.
const fn idx(b: u8) -> Option<usize> {
    match b {
        b'r' => Some(0),
        b'o' => Some(1),
        b'y' => Some(2),
        b'g' => Some(3),
        b'b' => Some(4),
        b'v' => Some(5),
        _ => None,
    }
}

pub fn parse_input(input: &str) -> impl Iterator<Item = usize> + '_ {
    input.bytes().filter_map(idx)
}

#[must_use]
pub fn distance(a: usize, b: usize) -> usize {
    (b + 5 - a) % 6 + 1
}

#[must_use]
pub fn part_1(input: &str) -> usize {
    parse_input(input)
        .fold((0, 0), |(acc, prev), cur| (acc + distance(prev, cur), cur))
        .0
}

#[must_use]
pub fn part_2(input: &str) -> usize {
    let counts = parse_input(input).fold([0usize; 6], |mut acc, cur| {
        acc[cur] += 1;
        acc
    });
    successors(Some((counts, 0, 0)), |&(counts, pos, _)| {
        let next = (0..6)
            .filter(|&c| counts[c] > 0)
            .max_by_key(|&c| distance(pos, c))?;
        let step = distance(pos, next) + 6 * (counts[next] - 1);
        let counts = std::array::from_fn(|c| if c == next { 0 } else { counts[c] });
        Some((counts, next, step))
    })
    .map(|(_, _, step)| step)
    .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        assert_eq!(part_1("obbvb"), 16);
        assert_eq!(part_1("roygbv"), 11);
        assert_eq!(part_1("vbgyor"), 30);
        assert_eq!(part_1("vvvvvv"), 35);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2("rybryb"), 32);
        assert_eq!(part_2("vrvbvg"), 33);
        assert_eq!(part_2("groovyyoyo"), 55);
        assert_eq!(part_2("roygbvroygbvroygbv"), 103);
    }
}
