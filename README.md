# Advent of Code solutions

[![Pipeline](https://github.com/dariodip/advent-of-code/actions/workflows/rust.yml/badge.svg?branch=master)](https://github.com/dariodip/advent-of-code/actions/workflows/rust.yml)

Solutions to [Advent of Code](https://adventofcode.com/) problems in Rust.

This repository holds a single Rust project that contains all the days, organized by year under `src/yearNNNN`.

## Run the solutions

The command line tool takes `<year> <day> <part>` as arguments and reads the problem input from `stdin`, or from an optional file path.
To run the first part of day 1 for 2021:
```sh
$ cat src/year2021/day01_input.txt | cargo run -q 2021 1 1
```
Or pass the input file directly:
```sh
$ cargo run -q 2026 1 1 src/year2026/day01_input.txt
```

## Add new solutions

To add a new solution (*day*) to an existing year:
- Download the input into `src/yearNNNN/dayNN_input.txt` (see `scripts/download_aoc.sh`);
- Create a file `dayNN.rs` under `src/yearNNNN`;
- Add a function `pub fn solve(input: &mut Input) -> Result<T, String>` under that file, where `T` implements `Display` (for example `u32`, `u64`, or `String`);
- Add `dayNN` to the `days!(...)` list in `src/yearNNNN/mod.rs`.

To add a new year:
- Create `src/yearNNNN/mod.rs` with `use crate::years::days; days!(day01);`;
- Add `mod yearNNNN;` to `src/lib.rs`;
- Add a `Year { year: NNNN, solvers: yearNNNN::SOLVERS }` entry to `YEARS` in `src/years.rs`.

## Git hooks configuration
Execute this command to setup git hooks:
```
git config --local core.hooksPath ./hooks
```
# advent-of-code-ex
