use crate::utils;

pub mod day_eight;
pub mod day_eleven;
pub mod day_five;
pub mod day_four;
pub mod day_nine;
pub mod day_one;
pub mod day_seven;
pub mod day_six;
pub mod day_ten;
pub mod day_three;
pub mod day_two;

pub fn run(day: u8) {
    match day {
        1 => {
            let day_one_input = utils::file_to_string("./inputs/day_one.txt");
            let mut day_one_solver = day_one::DayOne::new(&day_one_input);
            day_one_solver.calculate_position();
            println!("Day One: {:?}", day_one_solver.get_number_of_zeroes());
        }
        2 => {
            let day_two_input = utils::file_to_string("./inputs/day_two.txt");
            let mut day_two_solver = day_two::DayTwo::new(&day_two_input);
            day_two_solver.find_wrong_ids();
            day_two_solver.print_wrong_ids();
            println!("Day Two Answer: {:?}", day_two_solver.get_total_wrong_ids());
        }
        3 => {
            let day_three_input = utils::file_to_string("./inputs/day_three.txt");
            let mut day_three = day_three::DayThree::new(&day_three_input);
            day_three.process_input(12);
            println!("Day Three Answer Part 1: {:?}", day_three.get_total());
        }
        4 => {
            let day_four_input = utils::file_to_string("./inputs/day_four.txt");
            let mut day_four = day_four::DayFour::new(&day_four_input);
            day_four.repeat_until_no_changes();
            println!("Day Four Answer: {:?}", day_four.get_total());
        }
        5 => {
            let day_five_input = utils::file_to_string("./inputs/day_five.txt");
            let mut day_five = day_five::DayFive::new(&day_five_input);
            day_five.calc_total();
            println!("Day Five Answer: {:?}", day_five.get_total_valid());
            day_five.calc_covered_ranges();
            println!(
                "Valid {}",
                day_five.calculate_all_valid_ids_from_covered_range()
            );
        }
        6 => {
            let day_six_input = utils::file_to_string("./inputs/day_six.txt");
            let day_six = day_six::DaySix::new(&day_six_input);
            day_six.process_grid();
        }
        7 => {
            let mut day_seven = day_seven::DaySeven::new(day_seven::GRID_DATA);
            day_seven.draw_beams();
            println!(
                "Day Seven Result:\n{}",
                day_seven.tree_to_string(&day_seven.tree)
            );
            println!("Day Seven Splits Done: {}", day_seven.get_splits_done());

            let tree = day_seven.tree_to_binary_tree();

            // Display the binary tree with proper formatting
            if let Some(tree_display) = day_seven.display_binary_tree() {
                println!("\nBinary Tree Visualization:");
                println!("{}", tree_display);
            }

            let paths = day_seven.calculate_all_possible_paths(&tree.unwrap());
            println!("Possible Paths: {:?}", paths);
        }
        8 => {
            let day_eight_input = utils::file_to_string("./inputs/day_eight.txt");
            let mut day_eight = day_eight::DayEight::new(&day_eight_input);
            day_eight.find_closest_boxes(1000);
            day_eight.print_junctions();
        }
        9 => {
            let day_nine_input = utils::file_to_string("./inputs/day_nine.txt");
            let day_nine = day_nine::DayNine::new(&day_nine_input);
            println!("Part 1 - {}", day_nine.find_largest_rectangle());
            let timer = utils::Timer::start();
            let part_2_val = day_nine.find_largest_rectangle_inside_polygon();
            timer.finish_and_print("Day 9 Part 2");
            println!(
                "Part 2 - Largest rectangle (only red/green tiles): {}",
                part_2_val
            );
        }
        10 => {
            let day_ten = day_ten::DayTen::parse(day_ten::INPUT);
            day_ten.calculate();
        }
        11 => {
            let day_eleven_input = utils::file_to_string("./inputs/day_eleven.txt");
            let mut day_eleven = day_eleven::DayEleven::new(&day_eleven_input, false);

            // Part 1
            let timer = utils::Timer::start();
            let result = day_eleven.depth_first_search("you", day_eleven::Filter::new());
            timer.finish_and_print("Day 11 Part 1");
            println!("Result: {}", result);

            // Part 2
            let mut day_eleven_two = day_eleven::DayEleven::new(&day_eleven_input, true);
            let timer = utils::Timer::start();
            let result = day_eleven_two.depth_first_search("svr", day_eleven::Filter::new());
            timer.finish_and_print("Day 11 Part 2");
            println!("Result: {}", result);
        }
        _ => {
            eprintln!("Invalid 2025 day: {day}. Please choose 1-11.");
            std::process::exit(1);
        }
    }
}
