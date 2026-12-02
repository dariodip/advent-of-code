#![forbid(unsafe_code)]
use std::env;
use std::io::Read;

use advent_of_code::solve_raw;

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {}", error);
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();

    if args.iter().any(|s| s == "-v" || s == "--version") {
        println!("{}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    if !(4..=5).contains(&args.len()) {
        usage();
    }

    let input = match args.get(4) {
        Some(path) => std::fs::read_to_string(path.as_str())
            .map_err(|error| format!("Error reading {}: {}", path, error))?,
        None => {
            let mut input = String::new();
            std::io::stdin()
                .read_to_string(&mut input)
                .map_err(|error| format!("Error reading input: {}", error))?;
            input
        }
    };

    println!("{}", solve_raw(&args[1], &args[2], &args[3], &input)?);

    Ok(())
}

fn usage() -> ! {
    eprintln!("Arguments: <year> <day> <part> [input_file]");
    eprintln!("    where: year is e.g. 2021 or 2026");
    eprintln!("           day is 1-25");
    eprintln!("       and part is 1 or 2");
    eprintln!("    input is read from stdin when input_file is omitted");
    std::process::exit(1);
}
