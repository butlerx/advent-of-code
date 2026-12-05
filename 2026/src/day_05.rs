//! Advent of Code 2026 - Day 5
//!
//! <https://adventofcode.com/2026/day/5>
//!
/// Largest value a four-digit screen can show.
const MAX_DISPLAY: usize = 9999;

#[derive(Debug)]
enum Token {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
}

impl From<&str> for Token {
    fn from(s: &str) -> Self {
        match s {
            token if token.starts_with('[') && token.ends_with(']') => {
                let inner = &token[1..token.len() - 1];
                if let Some(n) = inner.strip_prefix('*') {
                    Token::Multiply(n.parse().expect("Invalid multiply token"))
                } else if let Some(n) = inner.strip_prefix('/') {
                    Token::Divide(n.parse().expect("Invalid divide token"))
                } else if let Some((from, to)) = inner.split_once("->") {
                    Token::Replace(
                        from.parse().expect("Invalid replace token"),
                        to.parse().expect("Invalid replace token"),
                    )
                } else if inner == "oct" {
                    Token::Octal
                } else if inner == "bksp" {
                    Token::Divide(10)
                } else {
                    Token::Append(inner.parse().expect("Invalid append token"))
                }
            }
            _ => panic!("Invalid token format"),
        }
    }
}

impl Token {
    fn apply(&self, acc: usize) -> usize {
        match self {
            Token::Append(n) if acc == 0 => *n,
            Token::Append(n) => acc * 10 + n,
            Token::Multiply(n) => acc * n,
            Token::Divide(n) => acc / n,
            Token::Replace(from, to) => map_digits(acc, 10, |d| if d == *from { *to } else { d }),
            Token::Octal => map_digits(acc, 8, |d| d),
        }
    }
}

fn map_digits(acc: usize, base: usize, f: impl Fn(usize) -> usize) -> usize {
    std::iter::successors(Some(acc), |&rest| (rest >= base).then_some(rest / base))
        .zip(std::iter::successors(Some(1), |place: &usize| {
            place.checked_mul(10)
        }))
        .map(|(rest, place)| f(rest % base) * place)
        .sum()
}

fn parse_input(input: &str) -> Vec<Token> {
    input
        .split_whitespace()
        .map(Token::from)
        .collect::<Vec<_>>()
}

fn explore(
    tokens: &[Token],
    seen: Vec<bool>,
    frontier: &[usize],
    presses_left: usize,
) -> Vec<bool> {
    if presses_left == 0 || frontier.is_empty() {
        return seen;
    }
    let (seen, next) = frontier
        .iter()
        .flat_map(|&acc| tokens.iter().map(move |t| t.apply(acc)))
        .filter(|&n| n <= MAX_DISPLAY)
        .fold((seen, Vec::new()), |(mut seen, mut next), n| {
            if !seen[n] {
                seen[n] = true;
                next.push(n);
            }
            (seen, next)
        });

    explore(tokens, seen, &next, presses_left - 1)
}

fn sum_reachable(tokens: &[Token], max_presses: usize) -> usize {
    let start = (0..=MAX_DISPLAY).map(|n| n == 0).collect();
    explore(tokens, start, &[0], max_presses)
        .into_iter()
        .enumerate()
        .filter_map(|(n, reached)| reached.then_some(n))
        .sum()
}

#[must_use]
pub fn part_1(input: &str) -> usize {
    sum_reachable(&parse_input(input), 3)
}

#[must_use]
pub fn part_2(input: &str) -> usize {
    sum_reachable(&parse_input(input), usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(TEST_INPUT), 4268);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(TEST_INPUT), 35_332_647);
    }
}
