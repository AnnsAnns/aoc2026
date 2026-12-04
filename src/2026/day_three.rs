use std::{collections::HashMap, hash::Hash};

#[derive(Clone)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}

pub struct Square {
    pub top_left: Position,
    pub top_right: Position,
    pub bottom_left: Position,
    pub bottom_right: Position,
}

impl Square {
    pub fn distance_x(&self) -> usize {
        self.top_right.x - self.top_left.x
    }
}

pub fn run_a(input: &str) -> usize {
    let grid: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect();

    let height = grid.len();
    let width = grid.first().unwrap().len();
    let mut total_squares = 0;

    for y in 0..height {
        for x in 0..width {
            if !grid[y][x] {
                continue;
            }

            // Try every side length. A single cell (d == 0) is not a square.
            let max_side = (width - x).min(height - y);
            for d in 1..max_side {
                let square = Square {
                    top_left: Position { x, y },
                    top_right: Position { x: x + d, y },
                    bottom_left: Position { x, y: y + d },
                    bottom_right: Position { x: x + d, y: y + d },
                };

                if grid[square.top_right.y][square.top_right.x]
                    && grid[square.bottom_left.y][square.bottom_left.x]
                    && grid[square.bottom_right.y][square.bottom_right.x]
                {
                    total_squares += 1;
                }
            }
        }
    }

    total_squares
}

pub fn run_b(input: &str) -> usize {
    0
}

pub fn run(input: &str, part_one: bool) -> usize {
    if part_one { run_a(input) } else { run_b(input) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE_SQUARE: [&str; 4] = [
        "#...#\n.....\n.....\n.....\n#...#",
        ".#..#\n.....\n.....\n.#..#\n.....",
        ".....\n.....\n.##..\n.##..\n.....",
        "#.###\n.##.#\n##.##\n.#.#.\n.##.#",
    ];

    const TWO_SQUARES: [&str; 4] = [
        "#..#\n.##.\n.##.\n#..#",
        "#...#\n.....\n..#.#\n.....\n#.#.#",
        "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
        ".##..\n.##.#\n.....\n#.##.\n..##.",
    ];

    const FIVE_SQUARES: &str = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
    const THIRTY_SQUARES: &str = "#####\n#####\n#####\n#####\n#####";

    #[test]
    fn test_one_square() {
        for map in ONE_SQUARE {
            assert_eq!(run(map, true), 1, "map:\n{map}");
        }
    }

    #[test]
    fn test_two_squares() {
        for map in TWO_SQUARES {
            assert_eq!(run(map, true), 2, "map:\n{map}");
        }
    }

    #[test]
    fn test_five_squares() {
        assert_eq!(run(FIVE_SQUARES, true), 5);
    }

    #[test]
    fn test_thirty_squares() {
        assert_eq!(run(THIRTY_SQUARES, true), 30);
    }

    // const ONE_SQUARE_B: [&str; 4] = [
    //     "#...#\n.....\n.....\n.....\n#...#",
    //     ".#...\n....#\n.....\n#....\n...#.",
    //     "..#..\n.....\n#...#\n.....\n..#..",
    //     "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
    // ];

    // const SIX_SQUARES_B: [&str; 2] = [
    //     "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
    //     "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
    // ];

    // const FIVE_SQUARES_B: &str = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
    // const SQUARES_196_B: &str =
    //     "#######\n#######\n#######\n#######\n#######\n#######\n#######";

    // #[test]
    // fn test_b_one_square() {
    //     for map in ONE_SQUARE_B {
    //         assert_eq!(run(map, false), 1, "map:\n{map}");
    //     }
    // }

    // #[test]
    // fn test_b_six_squares() {
    //     for map in SIX_SQUARES_B {
    //         assert_eq!(run(map, false), 6, "map:\n{map}");
    //     }
    // }

    // #[test]
    // fn test_b_five_squares() {
    //     assert_eq!(run(FIVE_SQUARES_B, false), 5);
    // }

    // #[test]
    // fn test_b_196_squares() {
    //     assert_eq!(run(SQUARES_196_B, false), 196);
    // }
}
