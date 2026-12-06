use crate::{Args, read_input, time_execution_us};

pub type Solver = fn(&str) -> String;

#[macro_export]
macro_rules! days {
    (@part_2 $day:ident part_1_only) => {
        None
    };
    (@part_2 $day:ident) => {
        Some((|input: &str| $day::part_2(input).to_string()) as $crate::Solver)
    };
    ($($day:ident $(($flag:ident))?),* $(,)?) => {
        $(mod $day;)*

        pub const DAYS: &[($crate::Solver, Option<$crate::Solver>)] = &[
            $((
                |input: &str| $day::part_1(input).to_string(),
                $crate::days!(@part_2 $day $($flag)?),
            ),)*
        ];
    };
}

pub fn run(program_name: &str, manifest_dir: &str, days: &[(Solver, Option<Solver>)]) {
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
    match (args.part, part_2) {
        (Some(1), _) => {}
        (_, Some(part_2)) => {
            let (res, duration) = time_execution_us(|| part_2(&input));
            println!("📌 Part 2: {res}, complete in {duration} us");
        }
        (Some(2), None) => eprintln!("Day {} has no part 2", args.day),
        (_, None) => {}
    }
}
