#![warn(clippy::pedantic, clippy::perf)]

use aoc_shared::{Args, read_input, time_execution_us};

type Solver = fn(&str) -> String;

macro_rules! day {
    ($day:ident) => {
        (
            |input: &str| aoc_2026::$day::part_1(input).to_string(),
            |input: &str| aoc_2026::$day::part_2(input).to_string(),
        )
    };
}

fn main() {
    let args = Args::parse("aoc_2026");
    let input = read_input(env!("CARGO_MANIFEST_DIR"), args.day);

    let (part_1, part_2): (Solver, Solver) = match args.day {
        1 => day!(day_01),
        2 => day!(day_02),
        3 => day!(day_03),
        4 => day!(day_04),
        5 => day!(day_05),
        6 => day!(day_06),
        7 => day!(day_07),
        8 => day!(day_08),
        9 => day!(day_09),
        10 => day!(day_10),
        11 => day!(day_11),
        12 => day!(day_12),
        _ => panic!("Unknown day: {}", args.day),
    };

    println!("🌟 --- Day {} Results --- 🌟", args.day);
    if args.part != Some(2) {
        let (res, duration) = time_execution_us(|| part_1(&input));
        println!("📌 Part 1: {res}, complete in {duration} us");
    }
    if args.part != Some(1) {
        let (res, duration) = time_execution_us(|| part_2(&input));
        println!("📌 Part 2: {res}, complete in {duration} us");
    }
}
