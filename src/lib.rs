#![forbid(unsafe_code)]

mod common;
mod input;
mod year2021;

use crate::input::{Input, Part};

const MAX_INPUT_LEN: usize = 200_000;

/// Solves `day` (1-25) of Advent of Code 2021 for `part` (1 or 2).
pub fn solve(day: u8, part: u8, input: &str) -> Result<String, String> {
    validate_input(input)?;

    let day_index = match day {
        1..=25 => usize::from(day) - 1,
        _ => return Err("Invalid day provided".to_string()),
    };
    let part = match part {
        1 => Part::One,
        2 => Part::Two,
        _ => return Err("Invalid part provided".to_string()),
    };

    let mut input = Input { part, text: input };
    (year2021::SOLVERS[day_index])(&mut input)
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
pub fn solve_raw(day: &str, part: &str, input: &str) -> Result<String, String> {
    let day = day.parse::<u8>().map_err(|_| "Invalid day")?;
    let part = part.parse::<u8>().map_err(|_| "Invalid part")?;
    solve(day, part, input)
}

#[cfg(test)]
mod tests {
    use super::{solve, solve_raw};

    #[test]
    fn rejects_empty_input() {
        assert_eq!(solve(1, 1, ""), Err("No input provided".to_string()));
    }

    #[test]
    fn rejects_oversized_input() {
        let input = "1".repeat(super::MAX_INPUT_LEN + 1);
        assert_eq!(solve(1, 1, &input), Err("Input too large".to_string()));
    }

    #[test]
    fn rejects_non_ascii_input() {
        assert_eq!(
            solve(1, 1, "1\n\u{e9}"),
            Err("Non-ASCII input provided".to_string())
        );
    }

    #[test]
    fn rejects_invalid_day() {
        assert_eq!(solve(0, 1, "1"), Err("Invalid day provided".to_string()));
        assert_eq!(solve(26, 1, "1"), Err("Invalid day provided".to_string()));
    }

    #[test]
    fn rejects_invalid_part() {
        assert_eq!(solve(1, 0, "1"), Err("Invalid part provided".to_string()));
        assert_eq!(solve(1, 3, "1"), Err("Invalid part provided".to_string()));
    }

    #[test]
    fn solve_raw_parses_arguments() {
        assert_eq!(solve_raw("1", "1", "1\n2"), Ok("1".to_string()));
        assert_eq!(solve_raw("x", "1", "1"), Err("Invalid day".to_string()));
        assert_eq!(solve_raw("1", "x", "1"), Err("Invalid part".to_string()));
    }
}
