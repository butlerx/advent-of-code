//! Advent of Code 2026 - Day 8
//!
//! <https://adventofcode.com/2026/day/8>

use std::iter::successors;

struct Conf<'a> {
    seed: &'a [u8],
    start: usize,
    length: usize,
}

impl<'a> Conf<'a> {
    fn parse(input: &'a str) -> Option<Self> {
        let mut values = input.lines().filter_map(|l| l.split_once(": ")).map(|(_, v)| v.trim());
        Some(Self {
            seed: values.next()?.as_bytes(),
            start: values.next()?.parse().ok()?,
            length: values.next()?.parse().ok()?,
        })
    }
}

impl<'a> From<&'a str> for Conf<'a> {
    fn from(input: &'a str) -> Self {
        Self::parse(input).expect("valid puzzle input")
    }
}

impl Conf<'_> {
    fn source(&self, pos: usize) -> Option<usize> {
        let offset = pos.checked_sub(self.seed.len())?;
        let step = (1 + 8 * offset).isqrt().div_ceil(2);
        Some(2 * step - 2 - (offset - step * (step - 1) / 2))
    }

    fn char_at(&self, pos: usize) -> char {
        successors(Some(pos), |&p| self.source(p))
            .last()
            .map(|p| self.seed[p] as char)
            .expect("position resolves to seed")
    }

    fn password(&self, padding: usize) -> String {
        let begin = padding + self.start - 1;
        (begin..begin + self.length)
            .map(|pos| self.char_at(pos))
            .collect()
    }
}

#[must_use]
pub fn part_1(input: &str) -> String {
    Conf::from(input).password(0)
}

#[must_use]
pub fn part_2(input: &str) -> String {
    Conf::from(input).password(100_000_000_000_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(TEST_INPUT), "dceacbed");
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(TEST_INPUT), "edebcaac");
    }
}
