# Advent of Code 2026

Solutions for [Advent of Code 2026](https://adventofcode.com/2026) in Rust.

## Structure

- `src/main.rs` — CLI entrypoint, dispatches to the selected day solver.
- `src/day_XX.rs` — Solution for each day (parts 1 and 2).
- `src/lib.rs` — Shared utilities for the year.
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
