# Advent of Code 2019

Solutions for [Advent of Code 2019](https://adventofcode.com/2019) in Rust.

## Structure

- `src/main.rs` — CLI entrypoint, lists the day modules and dispatches to the
  selected day solver.
- `src/day_XX.rs` — Solution for each day (parts 1 and 2).
- `input/XX.txt` — Puzzle input for each day.

## Running

```sh
cargo run --package aoc_2019 -- 1
```

Run a single part:

```sh
cargo run --package aoc_2019 -- 1 --part 1
```

## Testing

```sh
cargo test --package aoc_2019
```

Run the tests for a single day:

```sh
cargo test --package aoc_2019 day_01::
```

<!-- AOC PROGRESS BEGIN -->

## Progress

**19 ⭐**

|                                        Day | Part 1  |   Rank | Part 2  |  Rank | Solution                       |
| -----------------------------------------: | :------ | -----: | :------ | ----: | :----------------------------- |
|   [1](https://adventofcode.com/2019/day/1) | ⭐ >24h | 113806 | ⭐ >24h | 99608 | [src/day_01.rs](src/day_01.rs) |
|   [2](https://adventofcode.com/2019/day/2) | ⭐ >24h |  83154 | ⭐ >24h | 75052 | [src/day_02.rs](src/day_02.rs) |
|   [3](https://adventofcode.com/2019/day/3) | ⭐ >24h |  54914 | ⭐ >24h | 48050 | [src/day_03.rs](src/day_03.rs) |
|   [4](https://adventofcode.com/2019/day/4) | ⭐ >24h |  54415 | ⭐ >24h | 50246 | [src/day_04.rs](src/day_04.rs) |
|   [5](https://adventofcode.com/2019/day/5) | ⭐ >24h |  36773 | ⭐ >24h | 35097 | [src/day_05.rs](src/day_05.rs) |
|   [6](https://adventofcode.com/2019/day/6) | ⭐ >24h |  34170 | ⭐ >24h | 32285 | [src/day_06.rs](src/day_06.rs) |
|   [7](https://adventofcode.com/2019/day/7) | ⭐ >24h |  27912 | ⭐ >24h | 22290 | [src/day_07.rs](src/day_07.rs) |
|   [8](https://adventofcode.com/2019/day/8) | ⭐ >24h |  28414 | ⭐ >24h | 27296 | [src/day_08.rs](src/day_08.rs) |
|   [9](https://adventofcode.com/2019/day/9) | ⭐ >24h |  20985 | ⭐ >24h | 20881 | [src/day_09.rs](src/day_09.rs) |
| [10](https://adventofcode.com/2019/day/10) | ⭐ >24h |  21832 |         |       | [src/day_10.rs](src/day_10.rs) |

<!-- AOC PROGRESS END -->
