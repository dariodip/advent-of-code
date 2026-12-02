use advent_of_code::solve;
use advent_of_code::years::YEARS;
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use std::fs::read_to_string;

pub fn criterion_benchmark(c: &mut Criterion) {
    for year in YEARS {
        for day in 1..=year.solvers.len() as u8 {
            let input_path = format!("src/year{}/day{day:02}_input.txt", year.year);
            // Puzzle inputs are not committed, so skip days that have not been downloaded.
            let Ok(input) = read_to_string(&input_path) else {
                continue;
            };

            // Days without puzzle input are not implemented yet.
            if input.is_empty() {
                continue;
            }

            for part in 1..=2 {
                if solve(year.year, day, part, &input).is_err() {
                    continue;
                }

                let benchmark_name = format!("{}_{day:02}_{part}", year.year);
                c.bench_function(&benchmark_name, |b| {
                    b.iter(|| {
                        solve(
                            black_box(year.year),
                            black_box(day),
                            black_box(part),
                            black_box(&input),
                        )
                    });
                });
            }
        }
    }
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
