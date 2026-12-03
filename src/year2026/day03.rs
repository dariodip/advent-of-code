use crate::common::parse_lines::clean_lines;
use crate::input::Input;

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

pub fn solve(input: &mut Input) -> Result<u32, String> {
    let lines = clean_lines(input.text);

    if input.is_part_one() {
        solve_part_one(&lines)
    } else {
        solve_part_two(&lines)
    }
}

pub fn solve_part_one(map: &[&str]) -> Result<u32, String> {
    let line_size = map_size(map)?;
    let lines_count = map.len();
    let mut total_squares = 0u32;

    for square_size in 1..line_size {
        for i in 0..line_size - square_size {
            for j in 0..lines_count - square_size {
                let start_point = Point {
                    x: i as i32,
                    y: j as i32,
                };
                if is_square(map, &start_point, square_size) {
                    total_squares += 1;
                }
            }
        }
    }

    Ok(total_squares)
}
pub fn solve_part_two(map: &[&str]) -> Result<u32, String> {
    let line_size = map_size(map)?;
    let lines_count = map.len();
    let mut total_squares = 0u32;

    // A square with side vector (a, b) spans a + b in both axes.
    let max_a = line_size.min(lines_count) as i32;

    for a in 1..max_a {
        let max_b = max_a - 1 - a;

        for b in 0..=max_b {
            // P3.x = x - b >= 0  =>  x >= b
            // P1.x = x + a <= width - 1  =>  x <= width - 1 - a
            for x in b..=(line_size as i32 - 1 - a) {
                // P2.y = y + b + a <= height - 1
                for y in 0..=(lines_count as i32 - 1 - a - b) {
                    let start = Point { x, y };
                    let vertices = square_vertices(&start, a, b);

                    if is_valid_square(map, &vertices) {
                        total_squares += 1;
                    }
                }
            }
        }
    }

    Ok(total_squares)
}

fn square_vertices(start: &Point, a: i32, b: i32) -> [Point; 4] {
    let x = start.x;
    let y = start.y;

    [
        Point { x, y },
        Point { x: x + a, y: y + b },
        Point {
            x: x + a - b,
            y: y + b + a,
        },
        Point { x: x - b, y: y + a },
    ]
}

fn is_square(map: &[&str], start_point: &Point, size: usize) -> bool {
    let size: i32 = size as i32;
    is_tree(map, start_point.x, start_point.y)
        && is_tree(map, start_point.x, start_point.y + size)
        && is_tree(map, start_point.x + size, start_point.y)
        && is_tree(map, start_point.x + size, start_point.y + size)
}

fn is_valid_square(map: &[&str], vertices: &[Point; 4]) -> bool {
    vertices.iter().all(|point| {
        if point.x < 0 || point.y < 0 {
            return false;
        }

        let x = point.x as usize;
        let y = point.y as usize;

        map.get(y)
            .and_then(|line| line.as_bytes().get(x))
            .is_some_and(|&cell| cell == b'#')
    })
}

fn is_tree(map: &[&str], i: i32, j: i32) -> bool {
    map.get(i as usize)
        .and_then(|line| line.as_bytes().get(j as usize))
        .is_some_and(|&c| c == b'#')
}

fn map_size(map: &[&str]) -> Result<usize, String> {
    let line_size = map.first().ok_or_else(|| "Invalid map".to_string())?.len();

    if !map.iter().all(|line| line.len() == line_size) {
        Err("Map lines have different sizes".to_string())
    } else {
        Ok(line_size)
    }
}

#[test]
pub fn test_part_one() -> Result<(), String> {
    use crate::input::test_part_one;
    let input_5 = r#"#.#.#
.....
#.#.#
.....
#.#.#"#;
    let input_30 = r#"#####
#####
#####
#####
#####"#;

    test_part_one!(input_5 => 5);
    test_part_one!(input_30 => 30);
    Ok(())
}

#[test]
pub fn test_part_two() -> Result<(), String> {
    use crate::input::test_part_two;
    let input_1 = r#"#...#
.....
.....
.....
#...#"#;
    let input_1_1 = r#".#...
....#
.....
#....
...#."#;

    let input_6 = r#"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."#;

    let input_5 = r#"#.###
.##.#
##.##
.#.#.
.##.#"#;

    let input_196 = r#"#######
#######
#######
#######
#######
#######
#######"#;

    test_part_two!(input_1=> 1);
    test_part_two!(input_1_1 => 1);
    test_part_two!(input_6 => 6);
    test_part_two!(input_5 => 5);
    test_part_two!(input_196 => 196);
    Ok(())
}
