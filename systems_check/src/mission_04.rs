//! Systems Check - Mission 4
//!
//! <https://systemscheck.dev/missions/4>

fn parse_input(input: &str) -> impl Iterator<Item = (usize, &str)> {
    input.trim().lines().filter_map(|l| {
        let (rest, checksum) = l.rsplit_once('|')?;
        let checksum = checksum.parse::<usize>().ok()?;
        let calc = rest.bytes().fold(b'|', |acc, b| acc ^ b);
        let (_, pairs) = rest.split_once('|')?;
        (usize::from(calc) != checksum).then_some((checksum, pairs))
    })
}

#[must_use]
pub fn part_1(input: &str) -> usize {
    parse_input(input).map(|(checksum, _)| checksum).sum()
}

#[must_use]
pub fn part_2(input: &str) -> usize {
    let mut counts = [0usize; 26 * 26];
    for [a, b] in parse_input(input).flat_map(|(_, pairs)| pairs.as_bytes().as_chunks::<2>().0) {
        counts[usize::from(a - b'A') * 26 + usize::from(b - b'A')] += 1;
    }
    let (first, second) = counts
        .into_iter()
        .fold((0, 0), |(first, second), c| match c {
            c if c > first => (c, first),
            c if c > second => (first, c),
            _ => (first, second),
        });
    first * second
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "1:5|RKGCLMJKFKPQ|47
1:1|PQJKLMAB|56
2:5|JKGCPQFKDDLMRKGGTY|33
4:4|ABGCDDGGLM|60
2:4|ABJKRK|39
3:2|DDFKPQTYAB|57
4:6|JKGGGCDDFK|48
2:1|GGPQTYABRKLMDDJKFK|33
1:6|FKJKABTYLMGGPQ|63
3:1|ABFKGGRKLMPQ|44";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(TEST_INPUT), 77);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(TEST_INPUT), 4);
    }
}
