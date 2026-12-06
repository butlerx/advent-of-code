use crate::{Args, read_input, time_execution_us};

pub type Solver = fn(&str) -> String;

#[macro_export]
macro_rules! days {
    ($($day:ident),* $(,)?) => {
        $(pub mod $day;)*

        pub const DAYS: &[($crate::Solver, $crate::Solver)] = &[
            $((
                |input: &str| $day::part_1(input).to_string(),
                |input: &str| $day::part_2(input).to_string(),
            ),)*
        ];
    };
}

pub fn run(program_name: &str, manifest_dir: &str, days: &[(Solver, Solver)]) {
    let args = Args::parse(program_name);
    let solvers = usize::try_from(args.day)
        .ok()
        .and_then(|day| day.checked_sub(1))
        .and_then(|idx| days.get(idx));
    let Some(&(part_1, part_2)) = solvers else {
        eprintln!("Unknown day: {} (1 to {})", args.day, days.len());
        std::process::exit(1);
    };
    let input = read_input(manifest_dir, args.day);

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
