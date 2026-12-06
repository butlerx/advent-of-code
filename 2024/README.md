# Advent of Code 2024

Solutions for [Advent of Code 2024](https://adventofcode.com/2024) in Rust.

## Structure

- `src/main.rs` — CLI entrypoint, lists the day modules and dispatches to the
  selected day solver.
- `src/day_XX.rs` — Solution for each day (parts 1 and 2).
- `input/XX.txt` — Puzzle input for each day.

## Running

```sh
cargo run --package aoc_2024 -- 1
```

Run a single part:

```sh
cargo run --package aoc_2024 -- 1 --part 1
```

## Testing

```sh
cargo test --package aoc_2024
```

Run the tests for a single day:

```sh
cargo test --package aoc_2024 day_01::
```

<!-- AOC PROGRESS BEGIN -->

## Progress

**50 ⭐**

|                                        Day | Part 1      |  Rank | Part 2      |  Rank | Solution                       |
| -----------------------------------------: | :---------- | ----: | :---------- | ----: | :----------------------------- |
|   [1](https://adventofcode.com/2024/day/1) | ⭐ 01:35:24 | 12300 | ⭐ 01:42:53 | 11726 | [src/day_01.rs](src/day_01.rs) |
|   [2](https://adventofcode.com/2024/day/2) | ⭐ 00:38:41 | 11133 | ⭐ 00:42:39 |  6457 | [src/day_02.rs](src/day_02.rs) |
|   [3](https://adventofcode.com/2024/day/3) | ⭐ 00:46:31 | 13587 | ⭐ 01:06:12 | 11478 | [src/day_03.rs](src/day_03.rs) |
|   [4](https://adventofcode.com/2024/day/4) | ⭐ 00:43:25 |  8423 | ⭐ 00:53:26 |  6852 | [src/day_04.rs](src/day_04.rs) |
|   [5](https://adventofcode.com/2024/day/5) | ⭐ 01:50:27 | 15269 | ⭐ 02:01:56 | 11963 | [src/day_05.rs](src/day_05.rs) |
|   [6](https://adventofcode.com/2024/day/6) | ⭐ 00:10:35 |  1282 | ⭐ 00:26:56 |  1307 | [src/day_06.rs](src/day_06.rs) |
|   [7](https://adventofcode.com/2024/day/7) | ⭐ 01:47:16 | 10899 | ⭐ 02:02:11 | 10173 | [src/day_07.rs](src/day_07.rs) |
|   [8](https://adventofcode.com/2024/day/8) | ⭐ 02:07:37 | 10693 | ⭐ 02:11:53 |  9577 | [src/day_08.rs](src/day_08.rs) |
|   [9](https://adventofcode.com/2024/day/9) | ⭐ 02:26:40 | 12396 | ⭐ 02:29:08 |  6979 | [src/day_09.rs](src/day_09.rs) |
| [10](https://adventofcode.com/2024/day/10) | ⭐ 00:21:44 |  3352 | ⭐ 00:23:43 |  2762 | [src/day_10.rs](src/day_10.rs) |
| [11](https://adventofcode.com/2024/day/11) | ⭐ 01:39:27 | 12502 | ⭐ 02:05:01 |  8056 | [src/day_11.rs](src/day_11.rs) |
| [12](https://adventofcode.com/2024/day/12) | ⭐ 00:20:25 |  2123 | ⭐ 01:16:03 |  2624 | [src/day_12.rs](src/day_12.rs) |
| [13](https://adventofcode.com/2024/day/13) | ⭐ 02:17:53 |  9655 | ⭐ 02:18:49 |  6107 | [src/day_13.rs](src/day_13.rs) |
| [14](https://adventofcode.com/2024/day/14) | ⭐ 02:03:18 |  8425 | ⭐ 02:11:41 |  5942 | [src/day_14.rs](src/day_14.rs) |
| [15](https://adventofcode.com/2024/day/15) | ⭐ 00:52:05 |  4352 | ⭐ 00:55:02 |   892 | [src/day_15.rs](src/day_15.rs) |
| [16](https://adventofcode.com/2024/day/16) | ⭐ 02:16:00 |  6145 | ⭐ 02:18:23 |  3724 | [src/day_16.rs](src/day_16.rs) |
| [17](https://adventofcode.com/2024/day/17) | ⭐ 02:47:34 |  8318 | ⭐ 02:52:43 |  2430 | [src/day_17.rs](src/day_17.rs) |
| [18](https://adventofcode.com/2024/day/18) | ⭐ 00:49:05 |  4754 | ⭐ 00:53:13 |  4066 | [src/day_18.rs](src/day_18.rs) |
| [19](https://adventofcode.com/2024/day/19) | ⭐ 01:54:26 |  6968 | ⭐ 01:55:24 |  5564 | [src/day_19.rs](src/day_19.rs) |
| [20](https://adventofcode.com/2024/day/20) | ⭐ 00:49:18 |  2640 | ⭐ 00:52:58 |  1142 | [src/day_20.rs](src/day_20.rs) |
| [21](https://adventofcode.com/2024/day/21) | ⭐ 03:22:48 |  2859 | ⭐ 03:37:10 |  1514 | [src/day_21.rs](src/day_21.rs) |
| [22](https://adventofcode.com/2024/day/22) | ⭐ 01:39:36 |  5316 | ⭐ 03:00:58 |  4810 | [src/day_22.rs](src/day_22.rs) |
| [23](https://adventofcode.com/2024/day/23) | ⭐ 01:50:08 |  5561 | ⭐ 01:52:45 |  4073 | [src/day_23.rs](src/day_23.rs) |
| [24](https://adventofcode.com/2024/day/24) | ⭐ 02:20:32 |  6097 | ⭐ 03:45:50 |  2118 | [src/day_24.rs](src/day_24.rs) |
| [25](https://adventofcode.com/2024/day/25) | ⭐ 01:12:42 |  4890 | ⭐ 01:12:52 |  3544 | [src/day_25.rs](src/day_25.rs) |

<!-- AOC PROGRESS END -->
