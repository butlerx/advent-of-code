# Advent of Code Solutions

Solutions for [adventofcode.com](https://adventofcode.com)

## Years

<!-- YEARS BEGIN -->

| Year          | Puzzles                                                |
| ------------- | ------------------------------------------------------ |
| [2026](2026/) | [adventofcode.com/2026](https://adventofcode.com/2026) |
| [2025](2025/) | [adventofcode.com/2025](https://adventofcode.com/2025) |
| [2024](2024/) | [adventofcode.com/2024](https://adventofcode.com/2024) |
| [2023](2023/) | [adventofcode.com/2023](https://adventofcode.com/2023) |
| [2022](2022/) | [adventofcode.com/2022](https://adventofcode.com/2022) |
| [2021](2021/) | [adventofcode.com/2021](https://adventofcode.com/2021) |
| [2020](2020/) | [adventofcode.com/2020](https://adventofcode.com/2020) |
| [2019](2019/) | [adventofcode.com/2019](https://adventofcode.com/2019) |
| [2018](2018/) | [adventofcode.com/2018](https://adventofcode.com/2018) |

<!-- YEARS END -->

## Repository Structure

| Crate                              | Description                                                  |
| ---------------------------------- | ------------------------------------------------------------ |
| [`YYYY/`](#years)                  | Yearly solutions, one crate per year                         |
| [`aoc_shared/`](aoc_shared/)       | Shared library (`Grid`, `Point`, timer helpers, scaffolding) |
| [`systems_check/`](systems_check/) | [Systems Check](https://systemscheck.dev) mission solutions  |

See each crate's README for structure, run, and test instructions.

## Development

This repository uses [prek](https://prek.j178.dev) for git hooks:

- **aoc-progress** — Updates the progress table in each year's README from your
  AoC leaderboard times.
- **cargo-check** — Runs `cargo check --workspace` to catch compilation errors.
- **clippy** — Runs Clippy with `-D warnings` and auto-fixes where possible.

```sh
prek install
```
