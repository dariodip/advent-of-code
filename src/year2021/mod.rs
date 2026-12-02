use crate::input::Input;

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
mod day11;
mod day12;
mod day13;
mod day14;
mod day15;
mod day16;
mod day17;
mod day18;
mod day19;
mod day20;
mod day21;
mod day22;
mod day23;
mod day24;
mod day25;

pub type Solver = fn(&mut Input) -> Result<String, String>;

/// Adapts a day solver, which may return any `Display` type, to a [`Solver`].
macro_rules! solver {
    ($day:ident) => {{
        fn run(input: &mut Input) -> Result<String, String> {
            $day::solve(input).map(|answer| answer.to_string())
        }
        run
    }};
}

/// Indexed by day: `SOLVERS[0]` solves day 1, `SOLVERS[24]` solves day 25.
pub static SOLVERS: [Solver; 25] = [
    solver!(day01),
    solver!(day02),
    solver!(day03),
    solver!(day04),
    solver!(day05),
    solver!(day06),
    solver!(day07),
    solver!(day08),
    solver!(day09),
    solver!(day10),
    solver!(day11),
    solver!(day12),
    solver!(day13),
    solver!(day14),
    solver!(day15),
    solver!(day16),
    solver!(day17),
    solver!(day18),
    solver!(day19),
    solver!(day20),
    solver!(day21),
    solver!(day22),
    solver!(day23),
    solver!(day24),
    solver!(day25),
];
