use crate::input::Input;

const WAYPOINTS: &str = "roygbv";

pub fn solve(input: &mut Input) -> Result<u32, String> {
    let program = input.text.trim();

    if input.is_part_one() {
        solve_part_one(program)
    } else {
        solve_part_two(program)
    }
}

pub fn solve_part_one(program: &str) -> Result<u32, String> {
    let mut distance = 0usize;
    let mut cursor = 0usize;

    for c in program.chars() {
        let index = WAYPOINTS
            .find(c)
            .ok_or_else(|| format!("Found a wrong waypoint: {c}"))?;

        let steps = (index + WAYPOINTS.len() - cursor) % WAYPOINTS.len();
        distance += if steps == 0 { WAYPOINTS.len() } else { steps };
        cursor = index;
    }

    Ok(distance as u32)
}

pub fn solve_part_two(program: &str) -> Result<u32, String> {
    let order = "rvbgyo";

    let mut chars: Vec<char> = program.chars().collect();
    chars.sort_by_key(|c| order.find(*c).unwrap_or(usize::MAX));

    solve_part_one(&chars.into_iter().collect::<String>())
}

#[test]
pub fn test_example() -> Result<(), String> {
    use crate::input::{test_part_one, test_part_two};
    let example_input = "obbvb";

    test_part_one!(example_input => 16);
    test_part_one!("rvvvbg" => 33);
    test_part_two!("rybryb" => 32);
    Ok(())
}
