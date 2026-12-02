use std::{collections::HashMap, hash::Hash};

#[derive(Copy, Clone, PartialEq)]
pub enum Position {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Position {
    pub fn from(string: &str) -> Position {
        match string {
            "r" => Position::Red,
            "o" => Position::Orange,
            "y" => Position::Yellow,
            "g" => Position::Green,
            "b" => Position::Blue,
            "v" => Position::Violet,
            _ => panic!("Invalid position string: {}", string),
        }
    }

    pub fn index(&self) -> usize {
        *self as usize
    }

    pub fn forward_steps(&self, other: Position) -> usize {
        if self == &other {
            return 6;
        }

        let current_index = self.index() as isize;
        let other_index = other.index() as isize;
        let steps = (other_index - current_index + 6) % 6;
        steps as usize
    }
}

pub fn run(input: &str, part_one: bool) -> usize {
    let chars: Vec<char> = input.chars().collect();
    let mut current_pos = Position::Red;
    let mut total_steps: usize = 0;

    for char in chars {
        let next_pos = Position::from(&char.to_string());
        total_steps += current_pos.forward_steps(next_pos);
        current_pos = next_pos;
    }

    total_steps
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT_A: &str = "obbvb";
    const TEST_OUTPUT_A: usize = 16;

    const TEST_INPUT_B: &str = "roygbv";
    const TEST_OUTPUT_B: usize = 11;

    const TEST_INPUT_C: &str = "vbgyor";
    const TEST_OUTPUT_C: usize = 30;

    const TEST_INPUT_D: &str = "vvvvvv";
    const TEST_OUTPUT_D: usize = 35;

    #[test]
    fn test_run() {
        assert_eq!(run(TEST_INPUT_A, true), TEST_OUTPUT_A);
        assert_eq!(run(TEST_INPUT_B, true), TEST_OUTPUT_B);
        assert_eq!(run(TEST_INPUT_C, true), TEST_OUTPUT_C);
        assert_eq!(run(TEST_INPUT_D, true), TEST_OUTPUT_D);
    }
}
