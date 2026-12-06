# Advent of Code 2025

Solutions for [Advent of Code 2025](https://adventofcode.com/2025) in Rust.

## Structure

- `src/main.rs` — CLI entrypoint, lists the day modules and dispatches to the
  selected day solver.
- `src/day_XX.rs` — Solution for each day (parts 1 and 2).
- `input/XX.txt` — Puzzle input for each day.

## Running

```sh
cargo run --package aoc_2025 -- 1
```

Run a single part:

```sh
cargo run --package aoc_2025 -- 1 --part 1
```

## Testing

```sh
cargo test --package aoc_2025
```

Run the tests for a single day:

```sh
cargo test --package aoc_2025 day_01::
```

<!-- AOC PROGRESS BEGIN -->

## Progress

**24 ⭐**

|                                        Day | Part 1      | Part 2      | Solution                       |
| -----------------------------------------: | :---------- | :---------- | :----------------------------- |
|   [1](https://adventofcode.com/2025/day/1) | ⭐ 01:42:34 | ⭐ 02:23:21 | [src/day_01.rs](src/day_01.rs) |
|   [2](https://adventofcode.com/2025/day/2) | ⭐ 00:47:28 | ⭐ 00:50:47 | [src/day_02.rs](src/day_02.rs) |
|   [3](https://adventofcode.com/2025/day/3) | ⭐ 01:17:07 | ⭐ 01:29:13 | [src/day_03.rs](src/day_03.rs) |
|   [4](https://adventofcode.com/2025/day/4) | ⭐ 00:39:24 | ⭐ 00:59:09 | [src/day_04.rs](src/day_04.rs) |
|   [5](https://adventofcode.com/2025/day/5) | ⭐ 00:12:36 | ⭐ 00:18:30 | [src/day_05.rs](src/day_05.rs) |
|   [6](https://adventofcode.com/2025/day/6) | ⭐ 03:40:50 | ⭐ 04:02:30 | [src/day_06.rs](src/day_06.rs) |
|   [7](https://adventofcode.com/2025/day/7) | ⭐ 00:30:43 | ⭐ 00:42:47 | [src/day_07.rs](src/day_07.rs) |
|   [8](https://adventofcode.com/2025/day/8) | ⭐ 00:36:33 | ⭐ 00:39:22 | [src/day_08.rs](src/day_08.rs) |
|   [9](https://adventofcode.com/2025/day/9) | ⭐ 00:38:44 | ⭐ 00:54:59 | [src/day_09.rs](src/day_09.rs) |
| [10](https://adventofcode.com/2025/day/10) | ⭐ 03:46:24 | ⭐ 09:06:42 | [src/day_10.rs](src/day_10.rs) |
| [11](https://adventofcode.com/2025/day/11) | ⭐ 03:41:22 | ⭐ 05:23:05 | [src/day_11.rs](src/day_11.rs) |
| [12](https://adventofcode.com/2025/day/12) | ⭐ 02:53:27 | ⭐ 02:59:49 | [src/day_12.rs](src/day_12.rs) |

<!-- AOC PROGRESS END -->
