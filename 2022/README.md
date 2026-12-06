# Advent of Code 2022

Solutions for [Advent of Code 2022](https://adventofcode.com/2022) in Rust.

## Structure

- `src/main.rs` — CLI entrypoint, lists the day modules and dispatches to the
  selected day solver.
- `src/day_XX.rs` — Solution for each day (parts 1 and 2).
- `input/XX.txt` — Puzzle input for each day.

## Running

```sh
cargo run --package aoc_2022 -- 1
```

Run a single part:

```sh
cargo run --package aoc_2022 -- 1 --part 1
```

## Testing

```sh
cargo test --package aoc_2022
```

Run the tests for a single day:

```sh
cargo test --package aoc_2022 day_01::
```

<!-- AOC PROGRESS BEGIN -->

## Progress

**50 ⭐**

|                                        Day | Part 1      |  Rank | Part 2      |  Rank | Solution                       |
| -----------------------------------------: | :---------- | ----: | :---------- | ----: | :----------------------------- |
|   [1](https://adventofcode.com/2022/day/1) | ⭐ 02:28:55 | 21231 | ⭐ 02:33:22 | 20205 | [src/day_01.rs](src/day_01.rs) |
|   [2](https://adventofcode.com/2022/day/2) | ⭐ 00:44:31 | 14427 | ⭐ 00:47:25 | 12166 | [src/day_02.rs](src/day_02.rs) |
|   [3](https://adventofcode.com/2022/day/3) | ⭐ 01:27:17 | 17523 | ⭐ 01:43:32 | 16315 | [src/day_03.rs](src/day_03.rs) |
|   [4](https://adventofcode.com/2022/day/4) | ⭐ 00:49:00 | 14598 | ⭐ 00:54:19 | 13814 | [src/day_04.rs](src/day_04.rs) |
|   [5](https://adventofcode.com/2022/day/5) | ⭐ 01:31:19 | 15243 | ⭐ 01:41:13 | 14874 | [src/day_05.rs](src/day_05.rs) |
|   [6](https://adventofcode.com/2022/day/6) | ⭐ 01:02:56 | 19264 | ⭐ 01:04:39 | 18492 | [src/day_06.rs](src/day_06.rs) |
|   [7](https://adventofcode.com/2022/day/7) | ⭐ 01:05:13 |  6600 | ⭐ 01:07:27 |  5522 | [src/day_07.rs](src/day_07.rs) |
|   [8](https://adventofcode.com/2022/day/8) | ⭐ 01:14:03 | 12005 | ⭐ 01:18:57 |  8556 | [src/day_08.rs](src/day_08.rs) |
|   [9](https://adventofcode.com/2022/day/9) | ⭐ 01:15:34 |  9831 | ⭐ 01:18:48 |  5838 | [src/day_09.rs](src/day_09.rs) |
| [10](https://adventofcode.com/2022/day/10) | ⭐ 02:58:21 | 15992 | ⭐ 02:59:10 | 13103 | [src/day_10.rs](src/day_10.rs) |
| [11](https://adventofcode.com/2022/day/11) | ⭐ 02:56:18 | 11993 | ⭐ 03:02:39 |  8208 | [src/day_11.rs](src/day_11.rs) |
| [12](https://adventofcode.com/2022/day/12) | ⭐ 01:38:49 |  6361 | ⭐ 01:40:08 |  5765 | [src/day_12.rs](src/day_12.rs) |
| [13](https://adventofcode.com/2022/day/13) | ⭐ 02:09:00 |  7345 | ⭐ 02:22:34 |  6939 | [src/day_13.rs](src/day_13.rs) |
| [14](https://adventofcode.com/2022/day/14) | ⭐ 03:39:32 | 10707 | ⭐ 03:45:00 |  9709 | [src/day_14.rs](src/day_14.rs) |
| [15](https://adventofcode.com/2022/day/15) | ⭐ 02:13:53 |  7242 | ⭐ 02:22:22 |  3904 | [src/day_15.rs](src/day_15.rs) |
| [16](https://adventofcode.com/2022/day/16) | ⭐ 02:05:10 |  1972 | ⭐ 02:36:27 |   836 | [src/day_16.rs](src/day_16.rs) |
| [17](https://adventofcode.com/2022/day/17) | ⭐ 03:13:09 |  4024 | ⭐ 03:38:28 |  2192 | [src/day_17.rs](src/day_17.rs) |
| [18](https://adventofcode.com/2022/day/18) | ⭐ 03:06:21 |  6449 | ⭐ 03:13:45 |  4338 | [src/day_18.rs](src/day_18.rs) |
| [19](https://adventofcode.com/2022/day/19) | ⭐ 02:16:35 |  1401 | ⭐ 03:28:31 |  1518 | [src/day_19.rs](src/day_19.rs) |
| [20](https://adventofcode.com/2022/day/20) | ⭐ 02:15:22 |  3260 | ⭐ 02:17:19 |  2721 | [src/day_20.rs](src/day_20.rs) |
| [21](https://adventofcode.com/2022/day/21) | ⭐ 02:53:34 |  6707 | ⭐ 03:26:22 |  4805 | [src/day_21.rs](src/day_21.rs) |
| [22](https://adventofcode.com/2022/day/22) | ⭐ 02:23:38 |  3604 | ⭐ 02:29:31 |   881 | [src/day_22.rs](src/day_22.rs) |
| [23](https://adventofcode.com/2022/day/23) | ⭐ 04:05:47 |  4634 | ⭐ 04:06:56 |  4408 | [src/day_23.rs](src/day_23.rs) |
| [24](https://adventofcode.com/2022/day/24) | ⭐ 02:02:17 |  2199 | ⭐ 02:03:07 |  1914 | [src/day_24.rs](src/day_24.rs) |
| [25](https://adventofcode.com/2022/day/25) | ⭐ 03:22:04 |  4713 | ⭐ 03:22:53 |  3549 | [src/day_25.rs](src/day_25.rs) |

<!-- AOC PROGRESS END -->
