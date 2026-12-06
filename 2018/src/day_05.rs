fn parse_input(input: &[u8]) -> Vec<u8> {
    input.iter().fold(vec![], |mut result, a| {
        if result.last().as_ref().is_some_and(|&b| a ^ b == 0x20) {
            result.pop();
        } else {
            result.push(*a);
        }
        result
    })
}
pub fn part_1(input: &str) -> usize {
    parse_input(input.as_bytes()).len()
}

pub fn part_2(input: &str) -> usize {
    (b'a'..=b'x')
        .map(|unit| {
            input
                .bytes()
                .filter(|&b| b | 0x60 != unit)
                .collect::<Vec<_>>()
        })
        .map(|polymer| parse_input(&polymer).len())
        .min()
        .expect("valid puzzle input")
}

#[cfg(test)]
mod day_5_tests {
    use super::*;
    static INPUT_TXT: &str = include_str!("../input/05.txt");
    static INPUT: &str = "dabAcCaCBAcCcaDA";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(INPUT), 10);
        assert_eq!(part_1(INPUT_TXT), 10368);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(INPUT), 4);
        assert_eq!(part_2(INPUT_TXT), 4122);
    }
}
