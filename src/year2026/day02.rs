use crate::input::Input;
use std::collections::HashMap;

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
    let mut distance: i32 = 0;
    let mut cursor: usize = 0;

    for c in program.chars() {
        let Some(index) = WAYPOINTS.find(c) else {
            return Err(format!("Found a wrong waypoint {c}"));
        };

        let offset: i32 = index as i32 - cursor as i32;

        if offset <= 0 {
            distance += WAYPOINTS.len() as i32 + offset;
        } else {
            distance += offset;
        }
        cursor = index;
    }

    Ok(distance as u32)
}

pub fn solve_part_two(program: &str) -> Result<u32, String> {
    let mut weights = HashMap::new();
    weights.insert('r', 0);
    weights.insert('v', 1);
    weights.insert('b', 2);
    weights.insert('g', 3);
    weights.insert('y', 4);
    weights.insert('o', 5);

    let mut chars: Vec<char> = program.chars().collect();
    chars.sort_by(|a, b| {
        weights
            .get(a)
            .unwrap_or(&u32::MAX)
            .cmp(weights.get(b).unwrap_or(&u32::MAX))
    });
    let sorted: String = chars.into_iter().collect();

    solve_part_one(&sorted)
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
