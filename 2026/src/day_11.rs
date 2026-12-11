//! Advent of Code 2026 - Day 11
//!
//! <https://adventofcode.com/2026/day/11>

const ITEM: i64 = 2026;

enum Op {
    Add(i64),
    Sub(i64),
}

enum Cond {
    Always,
    Less(i64),
    Greater(i64),
}

struct Instruction {
    op: Op,
    cond: Cond,
}

impl From<&str> for Instruction {
    fn from(line: &str) -> Self {
        let rhs = line.trim().trim_start_matches("acc = ");
        let (expr, cond) = match rhs.split_once(" if acc ") {
            Some((expr, cond)) => {
                let (cmp, value) = cond.split_once(' ').expect("comparison and value");
                let value = value.parse().expect("valid condition value");
                (
                    expr,
                    if cmp == "<" {
                        Cond::Less(value)
                    } else {
                        Cond::Greater(value)
                    },
                )
            }
            None => (rhs, Cond::Always),
        };
        let op = match expr.strip_prefix("acc + ") {
            Some(x) => Op::Add(x.parse().expect("valid addend")),
            None => Op::Sub(
                expr.strip_suffix(" - acc")
                    .expect("subtract expression")
                    .parse()
                    .expect("valid minuend"),
            ),
        };
        Instruction { op, cond }
    }
}

type Range = (i64, i64);

impl Instruction {
    fn runs(&self, acc: i64) -> bool {
        match self.cond {
            Cond::Always => true,
            Cond::Less(y) => acc < y,
            Cond::Greater(y) => acc > y,
        }
    }

    fn apply(&self, acc: i64) -> i64 {
        match (self.runs(acc), &self.op) {
            (false, _) => acc,
            (true, Op::Add(x)) => acc + x,
            (true, Op::Sub(x)) => x - acc,
        }
    }

    fn domains(&self) -> (Range, Option<Range>) {
        match self.cond {
            Cond::Always => ((i64::MIN, i64::MAX), None),
            Cond::Less(y) => ((i64::MIN, y - 1), Some((y, i64::MAX))),
            Cond::Greater(y) => ((y + 1, i64::MAX), Some((i64::MIN, y))),
        }
    }

    fn invert(&self, (lo, hi): Range) -> Range {
        match self.op {
            Op::Add(x) => (lo - x, hi - x),
            Op::Sub(x) => (x - hi, x - lo),
        }
    }

    fn preimage(&self, outputs: &[Range]) -> Vec<Range> {
        let (run, skip) = self.domains();
        let mut ran: Vec<Range> = outputs
            .iter()
            .filter_map(|&r| clamp(self.invert(r), run))
            .collect();
        if matches!(self.op, Op::Sub(_)) {
            ran.reverse();
        }
        let skipped = skip
            .into_iter()
            .flat_map(|s| outputs.iter().filter_map(move |&r| clamp(r, s)));
        let (mut a, mut b) = (ran.into_iter().peekable(), skipped.peekable());
        std::iter::from_fn(move || match (a.peek(), b.peek()) {
            (Some(x), Some(y)) if y < x => b.next(),
            (Some(_), _) => a.next(),
            (None, _) => b.next(),
        })
        .fold(Vec::new(), |mut merged, (lo, hi)| {
            match merged.last_mut() {
                Some(last) if lo <= last.1 + 1 => last.1 = last.1.max(hi),
                _ => merged.push((lo, hi)),
            }
            merged
        })
    }
}

fn clamp((lo, hi): Range, (min, max): Range) -> Option<Range> {
    let (lo, hi) = (lo.max(min), hi.min(max));
    (lo <= hi).then_some((lo, hi))
}

fn parse_input(input: &str) -> impl DoubleEndedIterator<Item = Instruction> + '_ {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(Instruction::from)
}

#[must_use]
pub fn part_1(input: &str) -> i64 {
    parse_input(input).fold(ITEM, |acc, instruction| instruction.apply(acc))
}

#[must_use]
pub fn part_2(input: &str) -> i64 {
    parse_input(input)
        .rev()
        .fold(vec![(ITEM, ITEM)], |outputs, instruction| {
            instruction.preimage(&outputs)
        })
        .iter()
        .map(|(lo, hi)| hi - lo + 1)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(TEST_INPUT), 3545);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(TEST_INPUT), 40);
    }
}
