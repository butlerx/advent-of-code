# Advent of Code 2026

Solutions for [Advent of Code 2026](https://adventofcode.com/2026) in Rust.

## Structure

- `src/main.rs` — CLI entrypoint, lists the day modules and dispatches to the
  selected day solver.
- `src/day_XX.rs` — Solution for each day (parts 1 and 2).
- `input/XX.txt` — Puzzle input for each day.

## Running

```sh
cargo run --package aoc_2026 -- 1
```

Run a single part:

```sh
cargo run --package aoc_2026 -- 1 --part 1
```

## Testing

```sh
cargo test --package aoc_2026
```

Run the tests for a single day:

```sh
cargo test --package aoc_2026 day_01::
```

<!-- AOC PROGRESS BEGIN -->

## Progress

**24 ⭐**

|                                        Day | Part 1      | Part 2      | Solution                       |
| -----------------------------------------: | :---------- | :---------- | :----------------------------- |
|   [1](https://adventofcode.com/2026/day/1) | ⭐ 03:36:47 | ⭐ 03:40:01 | [src/day_01.rs](src/day_01.rs) |
|   [2](https://adventofcode.com/2026/day/2) | ⭐ 01:03:14 | ⭐ 01:34:22 | [src/day_02.rs](src/day_02.rs) |
|   [3](https://adventofcode.com/2026/day/3) | ⭐ 03:30:15 | ⭐ 03:42:20 | [src/day_03.rs](src/day_03.rs) |
|   [4](https://adventofcode.com/2026/day/4) | ⭐ 04:55:02 | ⭐ 05:07:38 | [src/day_04.rs](src/day_04.rs) |
|   [5](https://adventofcode.com/2026/day/5) | ⭐ 05:02:50 | ⭐ 05:19:22 | [src/day_05.rs](src/day_05.rs) |
|   [6](https://adventofcode.com/2026/day/6) | ⭐ 03:13:42 | ⭐ 03:36:40 | [src/day_06.rs](src/day_06.rs) |
|   [7](https://adventofcode.com/2026/day/7) | ⭐ 03:27:54 | ⭐ 03:38:48 | [src/day_07.rs](src/day_07.rs) |
|   [8](https://adventofcode.com/2026/day/8) | ⭐ 05:30:32 | ⭐ 06:33:03 | [src/day_08.rs](src/day_08.rs) |
|   [9](https://adventofcode.com/2026/day/9) | ⭐ 02:12:23 | ⭐ 02:15:05 | [src/day_09.rs](src/day_09.rs) |
| [10](https://adventofcode.com/2026/day/10) | ⭐ >24h     | ⭐ >24h     | [src/day_10.rs](src/day_10.rs) |
| [11](https://adventofcode.com/2026/day/11) | ⭐ 05:20:18 | ⭐ 05:24:56 | [src/day_11.rs](src/day_11.rs) |
| [12](https://adventofcode.com/2026/day/12) | ⭐ 05:21:08 | ⭐ 05:27:50 | [src/day_12.rs](src/day_12.rs) |

<!-- AOC PROGRESS END -->
