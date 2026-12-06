use std::collections::HashSet;

fn marker_pos(input: &[u8], window_size: usize) -> usize {
    input
        .windows(window_size)
        .enumerate()
        .find(|(_, s)| s.iter().collect::<HashSet<_>>().len() == s.len())
        .expect("valid puzzle input")
        .0
        + window_size
}

#[cfg(test)]
fn marker_pos_or(input: &[u8], window_size: usize) -> usize {
    input
        .windows(window_size)
        .enumerate()
        .find(|(_, s)| {
            (0..window_size)
                .fold(0u32, |set, j| set | 1 << (u32::from(s[j]) - 'a' as u32))
                .count_ones() as usize
                == window_size
        })
        .expect("valid puzzle input")
        .0
        + window_size
}

#[cfg(test)]
fn marker_pos_xor(input: &[u8], window_size: usize) -> usize {
    let mut set = 0u32;
    for i in 0..input.len() {
        set ^= 1 << (u32::from(input[i]) - 'a' as u32);
        if i >= window_size {
            set ^= 1 << (u32::from(input[i - window_size]) - 'a' as u32);
        }
        if set.count_ones() as usize == window_size {
            return i + 1;
        }
    }
    unreachable!()
}

pub fn part_1(input: &str) -> usize {
    marker_pos(input.as_bytes(), 4)
}

pub fn part_2(input: &str) -> usize {
    marker_pos(input.as_bytes(), 14)
}

#[cfg(test)]
mod day_6_tests {
    use super::*;
    static INPUT_TXT: &str = include_str!("../input/06.txt");
    static INPUT_1: &str = "mjqjpqmgbljsphdztnvjfqwrcgsmlb";
    static INPUT_2: &str = "bvwbjplbgvbhsrlpgdmjqwftvncz";
    static INPUT_3: &str = "nppdvjthqldpwncqszvftbrmjlhg";
    static INPUT_4: &str = "nznrnfrfntjfmvfwmzdfjlvtqnbhcprsg";
    static INPUT_5: &str = "zcfzfwzzqfrljwzlrfnpqdbhtmscgvjw";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(INPUT_1), 7);
        assert_eq!(part_1(INPUT_2), 5);
        assert_eq!(part_1(INPUT_3), 6);
        assert_eq!(part_1(INPUT_4), 10);
        assert_eq!(part_1(INPUT_5), 11);
        assert_eq!(part_1(INPUT_TXT), 1155);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(INPUT_1), 19);
        assert_eq!(part_2(INPUT_2), 23);
        assert_eq!(part_2(INPUT_3), 23);
        assert_eq!(part_2(INPUT_4), 29);
        assert_eq!(part_2(INPUT_5), 26);
        assert_eq!(part_2(INPUT_TXT), 2789);
    }

    #[test]
    fn test_bitwise() {
        assert_eq!(marker_pos_or(INPUT_1.as_bytes(), 14), 19);
        assert_eq!(marker_pos_or(INPUT_2.as_bytes(), 14), 23);
        assert_eq!(marker_pos_or(INPUT_3.as_bytes(), 14), 23);
        assert_eq!(marker_pos_or(INPUT_4.as_bytes(), 14), 29);
        assert_eq!(marker_pos_or(INPUT_5.as_bytes(), 14), 26);
        assert_eq!(marker_pos_or(INPUT_TXT.as_bytes(), 14), 2789);
        assert_eq!(marker_pos_xor(INPUT_1.as_bytes(), 14), 19);
        assert_eq!(marker_pos_xor(INPUT_2.as_bytes(), 14), 23);
        assert_eq!(marker_pos_xor(INPUT_3.as_bytes(), 14), 23);
        assert_eq!(marker_pos_xor(INPUT_4.as_bytes(), 14), 29);
        assert_eq!(marker_pos_xor(INPUT_5.as_bytes(), 14), 26);
        assert_eq!(marker_pos_xor(INPUT_TXT.as_bytes(), 14), 2789);
    }
}
