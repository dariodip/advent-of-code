use std::collections::HashMap;

use crate::common::parse_lines;
use crate::input::Input;
use itertools::Itertools;

pub fn solve(input: &mut Input) -> Result<u32, String> {
    let inventory = parse_lines::<u32>(input.text)?;

    if input.is_part_one() {
        solve_part_one(inventory)
    } else {
        solve_part_two(inventory)
    }
}

pub fn solve_problem(inventory: Vec<u32>, ascending: bool) -> Result<u32, String> {
    let counts: HashMap<u32, usize> = inventory.iter().cloned().counts();

    let top3: Vec<_> = counts
        .into_iter()
        .collect::<Vec<_>>()
        .into_iter()
        .sorted_by(|a, b| {
            if ascending {
                a.1.cmp(&b.1)
            } else {
                b.1.cmp(&a.1)
            }
        })
        .take(3)
        .collect();

    Ok(top3.iter().map(|i| i.0).product())
}

pub fn solve_part_one(inventory: Vec<u32>) -> Result<u32, String> {
    solve_problem(inventory, false)
}

pub fn solve_part_two(inventory: Vec<u32>) -> Result<u32, String> {
    solve_problem(inventory, true)
}

#[test]
pub fn test_example() -> Result<(), String> {
    use crate::input::{test_part_one, test_part_two};
    let example_input = r#"
    57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;

    test_part_one!(example_input => 186276);
    test_part_two!(example_input => 193050);
    Ok(())
}
