# aoc_shared

Shared library for the Advent of Code workspace. Provides reusable types and
helpers used across all year crates.

## Exports

- `Grid` — 2D grid structure for storing and manipulating values.
- `Point` — 2D integer coordinates with neighbor and distance utilities.
- `Args` — CLI argument parser for selecting day/part.
- `read_input` — Reads puzzle input from a crate's `input/` directory.
- `time_execution` / `time_execution_us` — Timer helpers for benchmarking
  solutions.

## Binaries

### `new_year`

Scaffolds a new year's directory with the standard layout:

```sh
cargo run --package aoc_shared --bin new_year [YEAR]
```

If `YEAR` is omitted, the current calendar year is used. It adds the year to the
workspace `members` in `Cargo.toml` and regenerates the year table in the root
`README.md` (between `<!-- YEARS BEGIN -->` and `<!-- YEARS END -->`). Creates:

```
<year>/
├── Cargo.toml
├── input/
│   ├── 01.txt ... 12.txt
└── src/
    ├── lib.rs
    ├── main.rs
    └── day_01.rs ... day_12.rs
```

### `aoc_progress`

Writes a progress table (stars, times, ranks, solution links) into each year's
`README.md`, between `<!-- AOC PROGRESS BEGIN -->` and
`<!-- AOC PROGRESS END -->`. Times come from
`https://adventofcode.com/<year>/leaderboard/self`.

```sh
cargo run --package aoc_shared --bin aoc_progress [PATH...]
```

With no arguments every year is updated. Paths like `2026/src/day_01.rs` limit
it to those years; the `aoc-progress` prek hook passes staged files this way.

The session cookie is read from `$AOC_SESSION` or a gitignored `.aoc_session`
file at the repo root. Without one the binary exits cleanly and does nothing.
