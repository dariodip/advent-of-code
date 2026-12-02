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

    if args.len() != 3 {
        usage();
    }

    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| format!("Error reading input: {}", error))?;

    println!("{}", solve_raw(&args[1], &args[2], &input)?);

    Ok(())
}

fn usage() -> ! {
    eprintln!("Arguments: <day> <part>");
    eprintln!("    where: day is 1-25");
    eprintln!("       and part is 1 or 2");
    std::process::exit(1);
}
