use advent_of_code::solve;
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use std::fs::read_to_string;

const YEAR: u16 = 2021;
const LAST_DAY: u8 = 25;

pub fn criterion_benchmark(c: &mut Criterion) {
    for day in 1..=LAST_DAY {
        let input_path = format!("src/year{YEAR}/day{day:02}_input.txt");
        let input = read_to_string(&input_path)
            .unwrap_or_else(|error| panic!("cannot read {input_path}: {error}"));

        // Days without puzzle input are not implemented yet.
        if input.is_empty() {
            continue;
        }

        for part in 1..=2 {
            if solve(day, part, &input).is_err() {
                continue;
            }

            let benchmark_name = format!("{YEAR}_{day:02}_{part}");
            c.bench_function(&benchmark_name, |b| {
                b.iter(|| solve(black_box(day), black_box(part), black_box(&input)));
            });
        }
    }
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
