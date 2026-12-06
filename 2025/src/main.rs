aoc_shared::days!(
    day_01,
    day_02,
    day_03,
    day_04,
    day_05,
    day_06,
    day_07,
    day_08,
    day_09,
    day_10,
    day_11,
    day_12(part_1_only)
);

fn main() {
    aoc_shared::run(env!("CARGO_PKG_NAME"), env!("CARGO_MANIFEST_DIR"), DAYS);
}
