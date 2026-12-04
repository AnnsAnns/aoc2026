use crate::utils::{self, Timer};

pub mod day_one;
pub mod day_three;
pub mod day_two;
pub mod day_four;

pub fn run(day: u8) {
    match day {
        1 => {
            let input = utils::file_to_string("./inputs/2026/day_one.txt");
            println!("Day 1 A: {}", day_one::run(input.as_str(), true));
            println!("Day 1 B: {}", day_one::run(input.as_str(), false));
        }
        2 => {
            let input = utils::file_to_string("./inputs/2026/day_two.txt");

            let timer = Timer::start();
            let a_solution = day_two::run(input.as_str(), true);
            timer.finish_and_print("Day 2");
            println!("Day 2 A: {}", a_solution);

            let timer = Timer::start();
            let b_solution = day_two::run(input.as_str(), false);
            timer.finish_and_print("Day 2");
            println!("Day 2 B: {}", b_solution);
        }
        3 => {
            let input = utils::file_to_string("./inputs/2026/day_three.txt");

            let timer = Timer::start();
            let a_solution = day_three::run(input.as_str(), true);
            timer.finish_and_print("Day 3");
            println!("Day 3 A: {}", a_solution);
        }
        4 => {
            let input = utils::file_to_string("./inputs/2026/day_four.txt");

            let timer = Timer::start();
            let a_solution = day_four::run(input.as_str());
            timer.finish_and_print("Day 4");
            println!("Day 4 A: {}", a_solution);

            let input = utils::the_newline_removeificator(&input);
            let timer = Timer::start();
            let b_solution = day_four::run(input.as_str());
            timer.finish_and_print("Day 4");
            println!("Day 4 B: {}", b_solution);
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
