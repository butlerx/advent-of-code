# Advent of Code 2021

Solutions for [Advent of Code 2021](https://adventofcode.com/2021) in Rust.

## Structure

- `src/main.rs` — CLI entrypoint, lists the day modules and dispatches to the
  selected day solver.
- `src/day_XX.rs` — Solution for each day (parts 1 and 2).
- `input/XX.txt` — Puzzle input for each day.

## Running

```sh
cargo run --package aoc_2021 -- 1
```

Run a single part:

```sh
cargo run --package aoc_2021 -- 1 --part 1
```

## Testing

```sh
cargo test --package aoc_2021
```

Run the tests for a single day:

```sh
cargo test --package aoc_2021 day_01::
```

<!-- AOC PROGRESS BEGIN -->

## Progress

**50 ⭐**

|                                        Day | Part 1      |  Rank | Part 2      |  Rank | Solution                       |
| -----------------------------------------: | :---------- | ----: | :---------- | ----: | :----------------------------- |
|   [1](https://adventofcode.com/2021/day/1) | ⭐ 02:12:15 | 15457 | ⭐ 02:16:35 | 13631 | [src/day_01.rs](src/day_01.rs) |
|   [2](https://adventofcode.com/2021/day/2) | ⭐ 02:10:21 | 22467 | ⭐ 02:16:24 | 21327 | [src/day_02.rs](src/day_02.rs) |
|   [3](https://adventofcode.com/2021/day/3) | ⭐ 02:43:27 | 24957 | ⭐ 02:46:28 | 14849 | [src/day_03.rs](src/day_03.rs) |
|   [4](https://adventofcode.com/2021/day/4) | ⭐ 04:01:11 | 15077 | ⭐ 04:13:23 | 13707 | [src/day_04.rs](src/day_04.rs) |
|   [5](https://adventofcode.com/2021/day/5) | ⭐ 04:23:16 | 17258 | ⭐ 05:04:19 | 16603 | [src/day_05.rs](src/day_05.rs) |
|   [6](https://adventofcode.com/2021/day/6) | ⭐ 04:06:04 | 24750 | ⭐ 04:15:48 | 18495 | [src/day_06.rs](src/day_06.rs) |
|   [7](https://adventofcode.com/2021/day/7) | ⭐ 03:25:07 | 24323 | ⭐ 03:43:28 | 23248 | [src/day_07.rs](src/day_07.rs) |
|   [8](https://adventofcode.com/2021/day/8) | ⭐ 03:50:40 | 23125 | ⭐ 03:50:51 | 10803 | [src/day_08.rs](src/day_08.rs) |
|   [9](https://adventofcode.com/2021/day/9) | ⭐ 03:42:47 | 20409 | ⭐ 03:51:10 | 13227 | [src/day_09.rs](src/day_09.rs) |
| [10](https://adventofcode.com/2021/day/10) | ⭐ 03:10:31 | 16798 | ⭐ 03:13:51 | 14830 | [src/day_10.rs](src/day_10.rs) |
| [11](https://adventofcode.com/2021/day/11) | ⭐ 02:21:26 |  8949 | ⭐ 02:27:58 |  8883 | [src/day_11.rs](src/day_11.rs) |
| [12](https://adventofcode.com/2021/day/12) | ⭐ 03:24:12 |  9726 | ⭐ 03:28:44 |  8364 | [src/day_12.rs](src/day_12.rs) |
| [13](https://adventofcode.com/2021/day/13) | ⭐ 03:30:11 | 13157 | ⭐ 03:36:50 | 12256 | [src/day_13.rs](src/day_13.rs) |
| [14](https://adventofcode.com/2021/day/14) | ⭐ 03:37:58 | 16046 | ⭐ 03:59:15 |  9688 | [src/day_14.rs](src/day_14.rs) |
| [15](https://adventofcode.com/2021/day/15) | ⭐ 02:46:28 |  7808 | ⭐ 02:47:39 |  5203 | [src/day_15.rs](src/day_15.rs) |
| [16](https://adventofcode.com/2021/day/16) | ⭐ 03:44:23 |  6463 | ⭐ 03:50:44 |  5464 | [src/day_16.rs](src/day_16.rs) |
| [17](https://adventofcode.com/2021/day/17) | ⭐ 04:16:53 |  9738 | ⭐ 04:17:01 |  8311 | [src/day_17.rs](src/day_17.rs) |
| [18](https://adventofcode.com/2021/day/18) | ⭐ 04:04:26 |  3187 | ⭐ 04:05:18 |  3035 | [src/day_18.rs](src/day_18.rs) |
| [19](https://adventofcode.com/2021/day/19) | ⭐ 04:33:17 |  2001 | ⭐ 04:34:30 |  1854 | [src/day_19.rs](src/day_19.rs) |
| [20](https://adventofcode.com/2021/day/20) | ⭐ 04:44:16 |  6482 | ⭐ 04:44:49 |  6135 | [src/day_20.rs](src/day_20.rs) |
| [21](https://adventofcode.com/2021/day/21) | ⭐ 03:18:34 |  8204 | ⭐ 03:19:25 |  3902 | [src/day_21.rs](src/day_21.rs) |
| [22](https://adventofcode.com/2021/day/22) | ⭐ 03:32:13 |  6804 | ⭐ 03:34:04 |  2186 | [src/day_22.rs](src/day_22.rs) |
| [23](https://adventofcode.com/2021/day/23) | ⭐ 04:08:38 |  3478 | ⭐ 04:35:43 |  1785 | [src/day_23.rs](src/day_23.rs) |
| [24](https://adventofcode.com/2021/day/24) | ⭐ 03:21:45 |  1268 | ⭐ 03:21:55 |  1158 | [src/day_24.rs](src/day_24.rs) |
| [25](https://adventofcode.com/2021/day/25) | ⭐ 02:22:38 |  3609 | ⭐ 02:23:42 |  2480 | [src/day_25.rs](src/day_25.rs) |

<!-- AOC PROGRESS END -->
