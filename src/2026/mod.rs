use crate::utils;

pub mod day_one;
pub mod day_two;

pub fn run(day: u8) {
    match day {
        1 => {
            let input = utils::file_to_string("./inputs/2026/day_one.txt");
            println!("Day 1 A: {}", day_one::run(input.as_str(), true));
            println!("Day 1 B: {}", day_one::run(input.as_str(), false));
        }
        2 => {
            let input = utils::file_to_string("./inputs/2026/day_two.txt");
            println!("Day 2 A: {}", day_two::run(input.as_str(), true));
            println!("Day 2 B: {}", day_two::run(input.as_str(), false));
        }
        3 => {
            // Implementation for day 3
        }
        4 => {
            // Implementation for day 4
        }
        5 => {
            // Implementation for day 5
        }
        6 => {
            // Implementation for day 6
        }
        7 => {
            // Implementation for day 7
        }
        8 => {
            // Implementation for day 8
        }
        9 => {
            // Implementation for day 9
        }
        10 => {
            // Implementation for day 10
        }
        _ => {
            println!("not implemented yet.");
            std::process::exit(1);
        }
    }
}
