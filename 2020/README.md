# Advent of Code 2020

Solutions for [Advent of Code 2020](https://adventofcode.com/2020) in Rust.

## Structure

- `src/main.rs` — CLI entrypoint, lists the day modules and dispatches to the
  selected day solver.
- `src/day_XX.rs` — Solution for each day (parts 1 and 2).
- `input/XX.txt` — Puzzle input for each day.

## Running

```sh
cargo run --package aoc_2020 -- 1
```

Run a single part:

```sh
cargo run --package aoc_2020 -- 1 --part 1
```

## Testing

```sh
cargo test --package aoc_2020
```

Run the tests for a single day:

```sh
cargo test --package aoc_2020 day_01::
```

<!-- AOC PROGRESS BEGIN -->

## Progress

**50 ⭐**

|                                        Day | Part 1      |  Rank | Part 2      |  Rank | Solution                       |
| -----------------------------------------: | :---------- | ----: | :---------- | ----: | :----------------------------- |
|   [1](https://adventofcode.com/2020/day/1) | ⭐ 03:58:27 | 15176 | ⭐ 05:08:41 | 17971 | [src/day_01.rs](src/day_01.rs) |
|   [2](https://adventofcode.com/2020/day/2) | ⭐ 04:19:55 | 22762 | ⭐ 04:56:15 | 23372 | [src/day_02.rs](src/day_02.rs) |
|   [3](https://adventofcode.com/2020/day/3) | ⭐ 00:45:32 |  8101 | ⭐ 00:49:54 |  7016 | [src/day_03.rs](src/day_03.rs) |
|   [4](https://adventofcode.com/2020/day/4) | ⭐ 01:01:19 |  9307 | ⭐ 01:49:34 |  7826 | [src/day_04.rs](src/day_04.rs) |
|   [5](https://adventofcode.com/2020/day/5) | ⭐ 01:37:29 | 10202 | ⭐ 01:40:10 |  9364 | [src/day_05.rs](src/day_05.rs) |
|   [6](https://adventofcode.com/2020/day/6) | ⭐ 00:36:36 |  8581 | ⭐ 01:08:51 |  8973 | [src/day_06.rs](src/day_06.rs) |
|   [7](https://adventofcode.com/2020/day/7) | ⭐ 01:37:34 |  7726 | ⭐ 01:37:44 |  5437 | [src/day_07.rs](src/day_07.rs) |
|   [8](https://adventofcode.com/2020/day/8) | ⭐ 01:44:59 | 11824 | ⭐ 02:16:28 | 10542 | [src/day_08.rs](src/day_08.rs) |
|   [9](https://adventofcode.com/2020/day/9) | ⭐ 02:40:24 | 14720 | ⭐ 02:53:38 | 13486 | [src/day_09.rs](src/day_09.rs) |
| [10](https://adventofcode.com/2020/day/10) | ⭐ 01:16:01 | 10305 | ⭐ 01:29:07 |  4693 | [src/day_10.rs](src/day_10.rs) |
| [11](https://adventofcode.com/2020/day/11) | ⭐ 01:40:08 |  7270 | ⭐ 01:48:38 |  5325 | [src/day_11.rs](src/day_11.rs) |
| [12](https://adventofcode.com/2020/day/12) | ⭐ 02:33:38 |  8971 | ⭐ 02:47:32 |  7510 | [src/day_12.rs](src/day_12.rs) |
| [13](https://adventofcode.com/2020/day/13) | ⭐ 02:28:04 |  9501 | ⭐ 02:37:07 |  3995 | [src/day_13.rs](src/day_13.rs) |
| [14](https://adventofcode.com/2020/day/14) | ⭐ 03:42:42 | 10416 | ⭐ 04:19:18 |  7912 | [src/day_14.rs](src/day_14.rs) |
| [15](https://adventofcode.com/2020/day/15) | ⭐ 03:45:30 | 11456 | ⭐ 03:47:50 |  9649 | [src/day_15.rs](src/day_15.rs) |
| [16](https://adventofcode.com/2020/day/16) | ⭐ 02:40:00 |  8583 | ⭐ 03:54:20 |  6675 | [src/day_16.rs](src/day_16.rs) |
| [17](https://adventofcode.com/2020/day/17) | ⭐ 02:35:17 |  5311 | ⭐ 02:36:32 |  4716 | [src/day_17.rs](src/day_17.rs) |
| [18](https://adventofcode.com/2020/day/18) | ⭐ 02:25:44 |  5625 | ⭐ 03:22:02 |  5322 | [src/day_18.rs](src/day_18.rs) |
| [19](https://adventofcode.com/2020/day/19) | ⭐ 10:40:45 |  9409 | ⭐ 10:46:53 |  6430 | [src/day_19.rs](src/day_19.rs) |
| [20](https://adventofcode.com/2020/day/20) | ⭐ 14:15:51 |  9733 | ⭐ 16:23:07 |  5014 | [src/day_20.rs](src/day_20.rs) |
| [21](https://adventofcode.com/2020/day/21) | ⭐ 04:25:00 |  5245 | ⭐ 04:33:23 |  5033 | [src/day_21.rs](src/day_21.rs) |
| [22](https://adventofcode.com/2020/day/22) | ⭐ 03:41:10 |  7120 | ⭐ 04:19:19 |  4970 | [src/day_22.rs](src/day_22.rs) |
| [23](https://adventofcode.com/2020/day/23) | ⭐ 05:02:53 |  6381 | ⭐ 05:53:59 |  3648 | [src/day_23.rs](src/day_23.rs) |
| [24](https://adventofcode.com/2020/day/24) | ⭐ 10:57:35 |  9852 | ⭐ 11:17:50 |  8565 | [src/day_24.rs](src/day_24.rs) |
| [25](https://adventofcode.com/2020/day/25) | ⭐ 02:08:47 |  4161 | ⭐ 02:09:59 |  3324 | [src/day_25.rs](src/day_25.rs) |

<!-- AOC PROGRESS END -->
