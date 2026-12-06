# Advent of Code 2023

Solutions for [Advent of Code 2023](https://adventofcode.com/2023) in Rust.

## Structure

- `src/main.rs` — CLI entrypoint, lists the day modules and dispatches to the
  selected day solver.
- `src/day_XX.rs` — Solution for each day (parts 1 and 2).
- `input/XX.txt` — Puzzle input for each day.

## Running

```sh
cargo run --package aoc_2023 -- 1
```

Run a single part:

```sh
cargo run --package aoc_2023 -- 1 --part 1
```

## Testing

```sh
cargo test --package aoc_2023
```

Run the tests for a single day:

```sh
cargo test --package aoc_2023 day_01::
```

<!-- AOC PROGRESS BEGIN -->

## Progress

**50 ⭐**

|                                        Day | Part 1      |  Rank | Part 2      |  Rank | Solution                       |
| -----------------------------------------: | :---------- | ----: | :---------- | ----: | :----------------------------- |
|   [1](https://adventofcode.com/2023/day/1) | ⭐ 02:11:31 | 20370 | ⭐ 02:28:24 | 13171 | [src/day_01.rs](src/day_01.rs) |
|   [2](https://adventofcode.com/2023/day/2) | ⭐ 00:27:54 |  6406 | ⭐ 00:36:09 |  6428 | [src/day_02.rs](src/day_02.rs) |
|   [3](https://adventofcode.com/2023/day/3) | ⭐ 00:46:20 |  5320 | ⭐ 00:49:49 |  3391 | [src/day_03.rs](src/day_03.rs) |
|   [4](https://adventofcode.com/2023/day/4) | ⭐ 00:24:26 |  8816 | ⭐ 01:15:16 | 10865 | [src/day_04.rs](src/day_04.rs) |
|   [5](https://adventofcode.com/2023/day/5) | ⭐ 00:51:36 |  6615 | ⭐ 01:40:07 |  3448 | [src/day_05.rs](src/day_05.rs) |
|   [6](https://adventofcode.com/2023/day/6) | ⭐ 01:33:29 | 15183 | ⭐ 01:38:11 | 14482 | [src/day_06.rs](src/day_06.rs) |
|   [7](https://adventofcode.com/2023/day/7) | ⭐ 02:10:53 | 12428 | ⭐ 02:26:11 |  9830 | [src/day_07.rs](src/day_07.rs) |
|   [8](https://adventofcode.com/2023/day/8) | ⭐ 00:33:46 |  8574 | ⭐ 01:15:38 |  6053 | [src/day_08.rs](src/day_08.rs) |
|   [9](https://adventofcode.com/2023/day/9) | ⭐ 06:07:50 | 25119 | ⭐ 06:10:40 | 24033 | [src/day_09.rs](src/day_09.rs) |
| [10](https://adventofcode.com/2023/day/10) | ⭐ 02:52:29 |  9760 | ⭐ 03:00:06 |  4106 | [src/day_10.rs](src/day_10.rs) |
| [11](https://adventofcode.com/2023/day/11) | ⭐ 02:22:56 | 11105 | ⭐ 02:25:16 |  9617 | [src/day_11.rs](src/day_11.rs) |
| [12](https://adventofcode.com/2023/day/12) | ⭐ 02:22:21 |  7614 | ⭐ 02:23:49 |  2618 | [src/day_12.rs](src/day_12.rs) |
| [13](https://adventofcode.com/2023/day/13) | ⭐ 03:07:05 |  9318 | ⭐ 03:08:52 |  6897 | [src/day_13.rs](src/day_13.rs) |
| [14](https://adventofcode.com/2023/day/14) | ⭐ 03:05:21 | 11672 | ⭐ 03:20:26 |  6877 | [src/day_14.rs](src/day_14.rs) |
| [15](https://adventofcode.com/2023/day/15) | ⭐ 01:09:07 |  8358 | ⭐ 01:21:54 |  6219 | [src/day_15.rs](src/day_15.rs) |
| [16](https://adventofcode.com/2023/day/16) | ⭐ 05:51:21 | 11523 | ⭐ 05:53:59 | 10508 | [src/day_16.rs](src/day_16.rs) |
| [17](https://adventofcode.com/2023/day/17) | ⭐ 03:59:54 |  4397 | ⭐ 04:02:28 |  3763 | [src/day_17.rs](src/day_17.rs) |
| [18](https://adventofcode.com/2023/day/18) | ⭐ 03:08:13 |  6959 | ⭐ 03:15:58 |  3869 | [src/day_18.rs](src/day_18.rs) |
| [19](https://adventofcode.com/2023/day/19) | ⭐ 02:32:10 |  6792 | ⭐ 02:40:37 |  3231 | [src/day_19.rs](src/day_19.rs) |
| [20](https://adventofcode.com/2023/day/20) | ⭐ 04:01:20 |  5536 | ⭐ 06:44:05 |  4439 | [src/day_20.rs](src/day_20.rs) |
| [21](https://adventofcode.com/2023/day/21) | ⭐ 02:47:02 |  7013 | ⭐ 03:58:41 |  1900 | [src/day_21.rs](src/day_21.rs) |
| [22](https://adventofcode.com/2023/day/22) | ⭐ 03:40:15 |  3993 | ⭐ 03:45:45 |  3285 | [src/day_22.rs](src/day_22.rs) |
| [23](https://adventofcode.com/2023/day/23) | ⭐ 10:46:46 |  9292 | ⭐ 11:19:57 |  5831 | [src/day_23.rs](src/day_23.rs) |
| [24](https://adventofcode.com/2023/day/24) | ⭐ 01:54:22 |  2942 | ⭐ 02:34:05 |  1145 | [src/day_24.rs](src/day_24.rs) |
| [25](https://adventofcode.com/2023/day/25) | ⭐ 02:37:29 |  2895 | ⭐ 02:38:08 |  2431 | [src/day_25.rs](src/day_25.rs) |

<!-- AOC PROGRESS END -->
