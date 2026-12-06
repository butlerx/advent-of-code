use reqwest::{
    blocking::Client,
    header::{COOKIE, HeaderMap, HeaderValue},
};
use std::{
    collections::BTreeSet,
    env,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
    process,
    time::Duration,
};

const BEGIN: &str = "<!-- AOC PROGRESS BEGIN -->";
const END: &str = "<!-- AOC PROGRESS END -->";
const SESSION_FILE: &str = ".aoc_session";
const USER_AGENT: &str = "github.com/butlerx/advent-of-code aoc_progress";

struct Part {
    time: String,
    rank: Option<String>,
}

struct Day {
    day: u32,
    parts: [Option<Part>; 2],
}

fn main() {
    let root = env::current_dir().unwrap_or_else(|e| fail(&format!("no working directory: {e}")));
    let years = requested_years(&root, env::args().skip(1));
    if years.is_empty() {
        return;
    }

    let Some(session) = session(&root) else {
        eprintln!("aoc_progress: no session found in $AOC_SESSION or {SESSION_FILE}, skipping");
        return;
    };

    let client = client(&session);
    for year in years {
        let html = fetch(&client, year);
        let days = parse(&html);
        let table = render(&root, year, &days);
        update_readme(&root.join(year.to_string()).join("README.md"), &table);
    }
}

fn fail(msg: &str) -> ! {
    eprintln!("aoc_progress: {msg}");
    process::exit(1);
}

fn requested_years(root: &Path, args: impl Iterator<Item = String>) -> BTreeSet<u32> {
    let args: Vec<String> = args.collect();
    let years: BTreeSet<u32> = if args.is_empty() {
        fs::read_dir(root)
            .unwrap_or_else(|e| fail(&format!("cannot read {}: {e}", root.display())))
            .filter_map(Result::ok)
            .filter_map(|entry| entry.file_name().to_str()?.parse().ok())
            .collect()
    } else {
        args.iter()
            .filter_map(|arg| {
                let first = Path::new(arg).components().next()?;
                first.as_os_str().to_str()?.parse().ok()
            })
            .collect()
    };
    years
        .into_iter()
        .filter(|year| root.join(year.to_string()).join("Cargo.toml").exists())
        .collect()
}

fn session(root: &Path) -> Option<String> {
    env::var("AOC_SESSION")
        .ok()
        .or_else(|| fs::read_to_string(root.join(SESSION_FILE)).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn client(session: &str) -> Client {
    let mut cookie = HeaderValue::from_str(&format!("session={session}"))
        .unwrap_or_else(|e| fail(&format!("invalid session cookie: {e}")));
    cookie.set_sensitive(true);
    let mut headers = HeaderMap::new();
    headers.insert(COOKIE, cookie);
    Client::builder()
        .user_agent(USER_AGENT)
        .default_headers(headers)
        .timeout(Duration::from_secs(20))
        .build()
        .unwrap_or_else(|e| fail(&format!("cannot build HTTP client: {e}")))
}

fn fetch(client: &Client, year: u32) -> String {
    let url = format!("https://adventofcode.com/{year}/leaderboard/self");
    client
        .get(&url)
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
        .and_then(reqwest::blocking::Response::text)
        .unwrap_or_else(|e| fail(&format!("fetching {url} failed: {e}")))
}

fn parse(html: &str) -> Vec<Day> {
    let Some(start) = html.find("<pre>") else {
        return Vec::new();
    };
    let pre = &html[start + 5..];
    let pre = &pre[..pre.find("</pre>").unwrap_or(pre.len())];
    let text = strip_tags(pre).replace("&gt;", ">").replace("&lt;", "<");

    let mut days: Vec<Day> = text.lines().filter_map(parse_line).collect();
    days.sort_by_key(|d| d.day);
    days
}

fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

fn parse_line(line: &str) -> Option<Day> {
    let mut tokens = line.split_whitespace();
    let day = tokens.next()?.parse().ok()?;
    let rest: Vec<&str> = tokens.collect();
    if rest.is_empty() || !rest.len().is_multiple_of(2) {
        return None;
    }
    let width = rest.len() / 2;
    let part = |chunk: &[&str]| {
        (chunk[0] != "-").then(|| Part {
            time: chunk[0].to_string(),
            rank: chunk.get(1).map(ToString::to_string),
        })
    };
    Some(Day {
        day,
        parts: [part(&rest[..width]), part(&rest[width..])],
    })
}

fn solution_path(root: &Path, year: u32, day: u32) -> Option<PathBuf> {
    [
        format!("src/day_{day:02}.rs"),
        format!("src/bin/{day:02}.rs"),
    ]
    .into_iter()
    .map(PathBuf::from)
    .find(|rel| root.join(year.to_string()).join(rel).exists())
}

fn render(root: &Path, year: u32, days: &[Day]) -> String {
    let stars: usize = days.iter().map(|d| d.parts.iter().flatten().count()).sum();
    let with_rank = days
        .iter()
        .flat_map(|d| d.parts.iter().flatten())
        .any(|p| p.rank.is_some());

    let headers: &[(&str, bool)] = if with_rank {
        &[
            ("Day", true),
            ("Part 1", false),
            ("Rank", true),
            ("Part 2", false),
            ("Rank", true),
            ("Solution", false),
        ]
    } else {
        &[
            ("Day", true),
            ("Part 1", false),
            ("Part 2", false),
            ("Solution", false),
        ]
    };

    let rows: Vec<Vec<String>> = days
        .iter()
        .map(|d| {
            let mut cells = vec![format!(
                "[{}](https://adventofcode.com/{year}/day/{})",
                d.day, d.day
            )];
            for part in &d.parts {
                let (time, rank) = match part {
                    Some(p) => (format!("⭐ {}", p.time), p.rank.clone().unwrap_or_default()),
                    None => (String::new(), String::new()),
                };
                cells.push(time);
                if with_rank {
                    cells.push(rank);
                }
            }
            cells.push(
                solution_path(root, year, d.day)
                    .map_or_default(|p| format!("[{}]({})", p.display(), p.display())),
            );
            cells
        })
        .collect();

    let widths: Vec<usize> = headers
        .iter()
        .enumerate()
        .map(|(i, (name, _))| {
            rows.iter()
                .map(|row| display_width(&row[i]))
                .chain([display_width(name), 3])
                .max()
                .unwrap_or(3)
        })
        .collect();

    let pad = |text: &str, width: usize, right: bool| {
        let fill = " ".repeat(width - display_width(text));
        if right {
            format!("{fill}{text}")
        } else {
            format!("{text}{fill}")
        }
    };

    let mut out = format!("## Progress\n\n**{stars} ⭐**\n\n");
    let header: Vec<String> = headers
        .iter()
        .zip(&widths)
        .map(|(&(name, right), &w)| pad(name, w, right))
        .collect();
    let _ = writeln!(out, "| {} |", header.join(" | "));
    let separator: Vec<String> = headers
        .iter()
        .zip(&widths)
        .map(|(&(_, right), &w)| {
            if right {
                format!("{}:", "-".repeat(w - 1))
            } else {
                format!(":{}", "-".repeat(w - 1))
            }
        })
        .collect();
    let _ = writeln!(out, "| {} |", separator.join(" | "));
    for row in &rows {
        let cells: Vec<String> = row
            .iter()
            .zip(headers.iter().zip(&widths))
            .map(|(cell, (&(_, right), &w))| pad(cell, w, right))
            .collect();
        let _ = writeln!(out, "| {} |", cells.join(" | "));
    }
    out
}

fn display_width(text: &str) -> usize {
    text.chars().map(|c| if c == '⭐' { 2 } else { 1 }).sum()
}

fn update_readme(path: &Path, table: &str) {
    let current = fs::read_to_string(path).unwrap_or_default();
    let block = format!("{BEGIN}\n\n{table}\n{END}");
    let updated = match (current.find(BEGIN), current.find(END)) {
        (Some(start), Some(end)) if start < end => {
            format!(
                "{}{block}{}",
                &current[..start],
                &current[end + END.len()..]
            )
        }
        _ => format!("{}\n\n{block}\n", current.trim_end()),
    };
    if updated != current {
        fs::write(path, updated)
            .unwrap_or_else(|e| fail(&format!("cannot write {}: {e}", path.display())));
        println!("aoc_progress: updated {}", path.display());
    }
}
