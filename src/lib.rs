#![forbid(unsafe_code)]

pub mod input;
pub mod years;

mod common;
mod year2021;
mod year2026;

use crate::input::{Input, Part};
use crate::years::YEARS;

const MAX_INPUT_LEN: usize = 200_000;

/// Solves `day` (1-25) of the given Advent of Code `year` for `part` (1 or 2).
pub fn solve(year: u16, day: u8, part: u8, input: &str) -> Result<String, String> {
    validate_input(input)?;

    let year_data = YEARS
        .iter()
        .find(|year_data| year_data.year == year)
        .ok_or_else(|| format!("Unsupported year {}", year))?;

    let day_index = match day {
        1..=25 => usize::from(day) - 1,
        _ => return Err("Invalid day provided".to_string()),
    };
    let solver = *year_data
        .solvers
        .get(day_index)
        .ok_or_else(|| format!("Day {} of {} is not implemented", day, year))?;

    let part = match part {
        1 => Part::One,
        2 => Part::Two,
        _ => return Err("Invalid part provided".to_string()),
    };

    let mut input = Input { part, text: input };
    solver(&mut input)
}

fn validate_input(input: &str) -> Result<(), String> {
    if input.is_empty() {
        Err("No input provided".to_string())
    } else if input.len() > MAX_INPUT_LEN {
        Err("Input too large".to_string())
    } else if !input.is_ascii() {
        Err("Non-ASCII input provided".to_string())
    } else {
        Ok(())
    }
}

/// A version of [solve](fn.solve.html) that takes strings as arguments and parses them to the required types.
pub fn solve_raw(year: &str, day: &str, part: &str, input: &str) -> Result<String, String> {
    let year = year.parse::<u16>().map_err(|_| "Invalid year")?;
    let day = day.parse::<u8>().map_err(|_| "Invalid day")?;
    let part = part.parse::<u8>().map_err(|_| "Invalid part")?;
    solve(year, day, part, input)
}

#[cfg(test)]
mod tests {
    use super::{solve, solve_raw};
    use crate::years::YEARS;

    #[test]
    fn rejects_empty_input() {
        assert_eq!(solve(2021, 1, 1, ""), Err("No input provided".to_string()));
    }

    #[test]
    fn rejects_oversized_input() {
        let input = "1".repeat(super::MAX_INPUT_LEN + 1);
        assert_eq!(
            solve(2021, 1, 1, &input),
            Err("Input too large".to_string())
        );
    }

    #[test]
    fn rejects_non_ascii_input() {
        assert_eq!(
            solve(2021, 1, 1, "1\n\u{e9}"),
            Err("Non-ASCII input provided".to_string())
        );
    }

    #[test]
    fn rejects_invalid_day() {
        assert_eq!(
            solve(2021, 0, 1, "1"),
            Err("Invalid day provided".to_string())
        );
        assert_eq!(
            solve(2021, 26, 1, "1"),
            Err("Invalid day provided".to_string())
        );
    }

    #[test]
    fn rejects_invalid_part() {
        assert_eq!(
            solve(2021, 1, 0, "1"),
            Err("Invalid part provided".to_string())
        );
        assert_eq!(
            solve(2021, 1, 3, "1"),
            Err("Invalid part provided".to_string())
        );
    }

    #[test]
    fn rejects_unsupported_year() {
        assert_eq!(
            solve(1999, 1, 1, "1"),
            Err("Unsupported year 1999".to_string())
        );
    }

    #[test]
    fn rejects_unimplemented_day() {
        let implemented = YEARS
            .iter()
            .find(|year| year.year == 2026)
            .expect("2026 is registered")
            .solvers
            .len();

        if implemented < 25 {
            let day = u8::try_from(implemented + 1).expect("day fits in u8");
            assert_eq!(
                solve(2026, day, 1, "1"),
                Err(format!("Day {} of 2026 is not implemented", day))
            );
        }
    }

    #[test]
    fn solve_raw_parses_arguments() {
        assert_eq!(solve_raw("2021", "1", "1", "1\n2"), Ok("1".to_string()));
        assert_eq!(
            solve_raw("x", "1", "1", "1"),
            Err("Invalid year".to_string())
        );
        assert_eq!(
            solve_raw("2021", "x", "1", "1"),
            Err("Invalid day".to_string())
        );
        assert_eq!(
            solve_raw("2021", "1", "x", "1"),
            Err("Invalid part".to_string())
        );
    }
}
