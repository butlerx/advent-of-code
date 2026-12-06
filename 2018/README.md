# Advent of Code 2018

Solutions for [Advent of Code 2018](https://adventofcode.com/2018) in Rust.

## Structure

- `src/main.rs` — CLI entrypoint, lists the day modules and dispatches to the
  selected day solver.
- `src/day_XX.rs` — Solution for each day (parts 1 and 2).
- `input/XX.txt` — Puzzle input for each day.

## Running

```sh
cargo run --package aoc_2018 -- 1
```

Run a single part:

```sh
cargo run --package aoc_2018 -- 1 --part 1
```

## Testing

```sh
cargo test --package aoc_2018
```

Run the tests for a single day:

```sh
cargo test --package aoc_2018 day_01::
```

<!-- AOC PROGRESS BEGIN -->

## Progress

**14 ⭐**

|                                      Day | Part 1  |  Rank | Part 2  |  Rank | Solution                       |
| ---------------------------------------: | :------ | ----: | :------ | ----: | :----------------------------- |
| [1](https://adventofcode.com/2018/day/1) | ⭐ >24h | 94463 | ⭐ >24h | 73879 | [src/day_01.rs](src/day_01.rs) |
| [2](https://adventofcode.com/2018/day/2) | ⭐ >24h | 65132 | ⭐ >24h | 58182 | [src/day_02.rs](src/day_02.rs) |
| [3](https://adventofcode.com/2018/day/3) | ⭐ >24h | 47340 | ⭐ >24h | 44848 | [src/day_03.rs](src/day_03.rs) |
| [4](https://adventofcode.com/2018/day/4) | ⭐ >24h | 34012 | ⭐ >24h | 32823 | [src/day_04.rs](src/day_04.rs) |
| [5](https://adventofcode.com/2018/day/5) | ⭐ >24h | 34741 | ⭐ >24h | 33429 | [src/day_05.rs](src/day_05.rs) |
| [6](https://adventofcode.com/2018/day/6) | ⭐ >24h | 24296 | ⭐ >24h | 23252 | [src/day_06.rs](src/day_06.rs) |
| [7](https://adventofcode.com/2018/day/7) | ⭐ >24h | 23607 | ⭐ >24h | 19325 | [src/day_07.rs](src/day_07.rs) |

<!-- AOC PROGRESS END -->
