//! Advent of Code 2026 - Day 1
//!
//! <https://adventofcode.com/2026/day/1>
//!
use std::cmp::Reverse;

fn parse_input(input: &str) -> Vec<u32> {
    input
        .lines()
        .map(|line| line.trim().parse::<usize>().expect("Invalid number"))
        .fold(Vec::new(), |mut counts, num| {
            if num >= counts.len() {
                counts.resize(num + 1, 0);
            }
            counts[num] += 1;
            counts
        })
}

fn by_frequency(input: &str) -> impl DoubleEndedIterator<Item = usize> {
    let mut ranked: Vec<_> = parse_input(input)
        .into_iter()
        .enumerate()
        .filter(|&(_, count)| count > 0)
        .map(|(num, count)| (Reverse(count), num))
        .collect();
    ranked.sort_unstable();
    ranked.into_iter().map(|(_, num)| num)
}

#[must_use]
pub fn part_1(input: &str) -> usize {
    by_frequency(input).take(3).product()
}

#[must_use]
pub fn part_2(input: &str) -> usize {
    by_frequency(input).rev().take(3).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(TEST_INPUT), 186_276);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(TEST_INPUT), 193_050);
    }
}
