#![warn(clippy::pedantic, clippy::perf)]

use aoc_shared::{Args, read_input, time_execution_us};

type Solver = fn(&str) -> usize;

fn main() {
    let args = Args::parse("aoc_2026");
    let input = read_input(env!("CARGO_MANIFEST_DIR"), args.day);

    let (part_1, part_2): (Solver, Solver) = match args.day {
        1 => (aoc_2026::day_01::part_1, aoc_2026::day_01::part_2),
        2 => (aoc_2026::day_02::part_1, aoc_2026::day_02::part_2),
        3 => (aoc_2026::day_03::part_1, aoc_2026::day_03::part_2),
        4 => (aoc_2026::day_04::part_1, aoc_2026::day_04::part_2),
        5 => (aoc_2026::day_05::part_1, aoc_2026::day_05::part_2),
        6 => (aoc_2026::day_06::part_1, aoc_2026::day_06::part_2),
        7 => (aoc_2026::day_07::part_1, aoc_2026::day_07::part_2),
        8 => (aoc_2026::day_08::part_1, aoc_2026::day_08::part_2),
        9 => (aoc_2026::day_09::part_1, aoc_2026::day_09::part_2),
        10 => (aoc_2026::day_10::part_1, aoc_2026::day_10::part_2),
        11 => (aoc_2026::day_11::part_1, aoc_2026::day_11::part_2),
        12 => (aoc_2026::day_12::part_1, aoc_2026::day_12::part_2),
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
