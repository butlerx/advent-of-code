//! Scaffolds a new Advent of Code year directory.
//!
//! Creates the standard directory layout with input files, library modules, and
//! Cargo configuration for a given year:
//!
//! ```text
//! <year>/
//! ├── Cargo.toml
//! ├── input/
//! │   ├── 01.txt ... 12.txt
//! └── src/
//!     ├── main.rs
//!     ├── day_01.rs ... day_12.rs
//! ```
//!
//! # Usage
//!
//! ```sh
//! cargo run --package aoc_shared --bin new_year [YEAR]
//! ```
//!
//! If `YEAR` is omitted, the current calendar year is used. The year is also
//! added to the workspace `members` list in the root `Cargo.toml`.

use std::{
    env,
    fmt::Write as _,
    fs::{self, File},
    io::Write,
    process,
};

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let year = if args.len() > 1 {
        args[1].clone()
    } else {
        chrono::Local::now().format("%Y").to_string()
    };

    let base_dir = env::current_dir()?;
    let year_dir = base_dir.join(&year);

    if year_dir.exists() {
        eprintln!("Year {} already exists at {}", year, year_dir.display());
        process::exit(1);
    }

    let crate_name = format!("aoc_{year}");

    fs::create_dir_all(year_dir.join("src"))?;
    fs::create_dir_all(year_dir.join("input"))?;
    File::create(year_dir.join("input/.gitkeep"))?;

    write_day_modules(&year_dir, &year)?;
    write_main(&year_dir)?;
    write_cargo_toml(&year_dir, &year, &crate_name)?;
    write_readme(&year_dir, &year, &crate_name)?;
    add_to_workspace(&base_dir, &year)?;
    update_root_readme(&base_dir)?;

    println!("Created Advent of Code directory for {year}");
    Ok(())
}

const LAST_DAY: u32 = 12;

const YEARS_BEGIN: &str = "<!-- YEARS BEGIN -->";
const YEARS_END: &str = "<!-- YEARS END -->";

fn update_root_readme(base_dir: &std::path::Path) -> std::io::Result<()> {
    let readme_path = base_dir.join("README.md");
    let readme = fs::read_to_string(&readme_path)?;
    let (Some(start), Some(end)) = (readme.find(YEARS_BEGIN), readme.find(YEARS_END)) else {
        eprintln!("Could not find {YEARS_BEGIN} in README.md; add the year manually");
        return Ok(());
    };

    let mut years: Vec<String> = fs::read_dir(base_dir)?
        .filter_map(Result::ok)
        .filter(|entry| entry.path().join("Cargo.toml").exists())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.len() == 4 && name.chars().all(|c| c.is_ascii_digit()))
        .collect();
    years.sort_unstable_by(|a, b| b.cmp(a));

    let mut table = String::from("| Year | Puzzles |\n| ---- | ------- |\n");
    for year in &years {
        let _ = writeln!(
            table,
            "| [{year}]({year}/) | [adventofcode.com/{year}](https://adventofcode.com/{year}) |"
        );
    }

    let updated = format!(
        "{}{YEARS_BEGIN}\n\n{table}\n{}",
        &readme[..start],
        &readme[end..]
    );
    fs::write(readme_path, updated)
}

/// Adds the year to the explicit `members` list in the root `Cargo.toml`.
///
/// Members are listed explicitly (dependabot can't expand globs), so the new
/// entry is inserted after the last existing numeric year to keep the list sorted.
fn add_to_workspace(base_dir: &std::path::Path, year: &str) -> std::io::Result<()> {
    let manifest_path = base_dir.join("Cargo.toml");
    let manifest = fs::read_to_string(&manifest_path)?;
    let entry = format!("\"{year}\"");

    if manifest
        .lines()
        .any(|line| line.trim().trim_end_matches(',') == entry)
    {
        return Ok(());
    }

    let mut lines: Vec<&str> = manifest.lines().collect();
    let year_member = |line: &str| {
        let name = line
            .trim()
            .trim_end_matches(',')
            .trim_matches('"')
            .to_owned();
        (name.len() == 4 && name.chars().all(|c| c.is_ascii_digit())).then_some(name)
    };
    let year_idxs: Vec<usize> = (0..lines.len())
        .filter(|&i| year_member(lines[i]).is_some())
        .collect();
    let Some(&last_year_idx) = year_idxs.last() else {
        eprintln!("Could not find workspace members in Cargo.toml; add \"{year}\" manually");
        return Ok(());
    };

    // Insert before the first later year, otherwise after the last year.
    let insert_idx = year_idxs
        .iter()
        .copied()
        .find(|&i| year_member(lines[i]).is_some_and(|name| name.as_str() > year))
        .unwrap_or(last_year_idx + 1);

    let indent: String = lines[last_year_idx]
        .chars()
        .take_while(|c| c.is_whitespace())
        .collect();
    let new_line = format!("{indent}{entry},");
    lines.insert(insert_idx, &new_line);

    let mut updated = lines.join("\n");
    updated.push('\n');
    fs::write(manifest_path, updated)?;
    println!("Added {year} to workspace members");
    Ok(())
}

fn write_day_modules(year_dir: &std::path::Path, year: &str) -> std::io::Result<()> {
    for day in 1..=LAST_DAY {
        let day_str = format!("{day:02}");
        let module_path = year_dir.join(format!("src/day_{day_str}.rs"));
        let input_path = year_dir.join(format!("input/{day_str}.txt"));

        let (part_2, test_part_2) = if day == LAST_DAY {
            (String::new(), String::new())
        } else {
            (
                "
#[must_use]
pub fn part_2(_input: &str) -> usize {
    0
}
"
                .to_owned(),
                "
    #[test]
    fn test_part_2() {
        assert_eq!(part_2(TEST_INPUT), 0);
    }
"
                .to_owned(),
            )
        };
        let module_template = format!(
            r#"//! Advent of Code {year} - Day {day}
//!
//! <https://adventofcode.com/{year}/day/{day}>

#[must_use]
pub fn part_1(_input: &str) -> usize {{
    0
}}
{part_2}
#[cfg(test)]
mod tests {{
    use super::*;

    const TEST_INPUT: &str = "";

    #[test]
    fn test_part_1() {{
        assert_eq!(part_1(TEST_INPUT), 0);
    }}
{test_part_2}}}
"#
        );

        let mut module_file = File::create(module_path)?;
        module_file.write_all(module_template.as_bytes())?;

        File::create(input_path)?;
    }
    Ok(())
}

fn write_main(year_dir: &std::path::Path) -> std::io::Result<()> {
    let main_path = year_dir.join("src/main.rs");
    let days = (1..LAST_DAY)
        .map(|day| format!("day_{day:02}"))
        .chain(std::iter::once(format!("day_{LAST_DAY:02}(part_1_only)")))
        .collect::<Vec<_>>()
        .join(",\n    ");
    let main_content = format!(
        r#"aoc_shared::days!(
    {days}
);

fn main() {{
    aoc_shared::run(env!("CARGO_PKG_NAME"), env!("CARGO_MANIFEST_DIR"), DAYS);
}}
"#
    );
    let mut main_file = File::create(main_path)?;
    main_file.write_all(main_content.as_bytes())
}

fn write_cargo_toml(
    year_dir: &std::path::Path,
    year: &str,
    crate_name: &str,
) -> std::io::Result<()> {
    let cargo_path = year_dir.join("Cargo.toml");
    let cargo_content = format!(
        r#"[package]
name                 = "{crate_name}"
version.workspace    = true
authors.workspace    = true
edition.workspace    = true
description          = "Advent of Code {year} solutions"
readme               = "README.md"
repository.workspace = true

[dependencies]
aoc_shared.workspace = true

[lints]
workspace = true
"#
    );
    let mut cargo_file = File::create(cargo_path)?;
    cargo_file.write_all(cargo_content.as_bytes())
}

fn write_readme(year_dir: &std::path::Path, year: &str, crate_name: &str) -> std::io::Result<()> {
    let readme_path = year_dir.join("README.md");
    let readme_content = format!(
        r"# Advent of Code {year}

Solutions for [Advent of Code {year}](https://adventofcode.com/{year}) in Rust.

## Structure

- `src/main.rs` — CLI entrypoint, lists the day modules and dispatches to the selected day solver.
- `src/day_XX.rs` — Solution for each day (parts 1 and 2; the final day has only part 1).
- `input/XX.txt` — Puzzle input for each day.

## Running

```sh
cargo run --package {crate_name} -- 1
```

Run a single part:

```sh
cargo run --package {crate_name} -- 1 --part 1
```

## Testing

```sh
cargo test --package {crate_name}
```

Run the tests for a single day:

```sh
cargo test --package {crate_name} day_01::
```
"
    );
    let mut readme_file = File::create(readme_path)?;
    readme_file.write_all(readme_content.as_bytes())
}
