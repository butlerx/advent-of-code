//! Advent of Code 2026 - Day 4
//!
//! <https://adventofcode.com/2026/day/4>

fn min_instructions(line: &[u8]) -> usize {
    let length = line.len();
    let mut seen = vec![b'?'; length];
    (1..=length)
        .find(|&p| {
            seen[..p].fill(b'?');
            line.iter().enumerate().all(|(i, &c)| {
                if c == b'?' {
                    return true;
                }
                let slot = &mut seen[i % p];
                if *slot == b'?' {
                    *slot = c;
                    true
                } else {
                    *slot == c
                }
            })
        })
        .expect("p = n always works")
}

#[must_use]
pub fn part_1(input: &str) -> usize {
    input
        .trim()
        .lines()
        .map(|line| min_instructions(line.as_bytes()))
        .sum()
}

#[must_use]
pub fn part_2(input: &str) -> usize {
    let line = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect::<Vec<_>>();
    min_instructions(&line)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const TEST_INPUT_2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(TEST_INPUT), 16);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(TEST_INPUT_2), 16);
    }
}
