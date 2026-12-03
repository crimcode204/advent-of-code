use std::{fmt::Display, time::Instant};

pub fn run<T1, T2>(
    day: &str,
    part_1: impl FnOnce(&str) -> T1,
    part_2: Option<impl FnOnce(&str) -> T2>,
) where
    T1: Display,
    T2: Display,
{
    let path = format!("inputs/{day}.txt");
    let raw_input =
        std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("failed to read {path}: {err}"));

    println!(
        "[Advent of Code 2026 - Day {}]\n",
        day.strip_prefix("day").unwrap_or(day)
    );

    let start = Instant::now();
    let solution = part_1(&raw_input);
    let elapsed_1 = start.elapsed();

    println!("Part 1 solution: {}", solution);

    let mut elapsed_2 = None;
    if let Some(part_2) = part_2 {
        let start = Instant::now();
        let solution = part_2(&raw_input);
        elapsed_2 = Some(start.elapsed());
        println!("Part 2 solution: {}", solution);
    }

    println!("\nPart 1 duration: {:.2?}", elapsed_1);
    if let Some(elapsed_2) = elapsed_2 {
        println!("Part 2 duration: {:.2?}", elapsed_2);
    }
}

#[macro_export]
macro_rules! solve {
    ($p1:expr) => {
        fn main() {
            $crate::run(
                env!("CARGO_BIN_NAME"),
                $p1,
                None::<fn(&str) -> &'static str>,
            );
        }
    };
    ($p1:expr, $p2:expr) => {
        fn main() {
            $crate::run(env!("CARGO_BIN_NAME"), $p1, Some($p2));
        }
    };
}
