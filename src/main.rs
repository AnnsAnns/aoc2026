use std::env;

mod utils;
#[path = "2025/mod.rs"]
mod year2025;
#[path = "2026/mod.rs"]
mod year2026;

fn parse_args() -> (u16, u8) {
    let mut args = env::args();
    let program = args.next().unwrap_or_else(|| "adventofcode".to_string());
    let year = args.next().and_then(|arg| arg.parse::<u16>().ok());
    let day = args.next().and_then(|arg| arg.parse::<u8>().ok());

    let (Some(year), Some(day)) = (year, day) else {
        eprintln!("Usage: {program} <year> <day_number>");
        std::process::exit(1);
    };

    (year, day)
}

fn main() {
    let (year, day) = parse_args();

    match year {
        2025 => year2025::run(day),
        2026 => year2026::run(day),
        _ => {
            eprintln!("Invalid year: {year}.");
            std::process::exit(1);
        }
    }
}