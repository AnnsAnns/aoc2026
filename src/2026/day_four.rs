use std::{collections::HashMap, hash::Hash};


#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Instructions {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown
}

impl Instructions {
    pub fn from_char(c: char) -> Instructions {
        match c {
            'r' => Instructions::Red,
            'o' => Instructions::Orange,
            'y' => Instructions::Yellow,
            'g' => Instructions::Green,
            'b' => Instructions::Blue,
            'v' => Instructions::Violet,
            '?' => Instructions::Unknown,
            _ => panic!("Invalid character: {}", c),
        }
    }
}

pub fn run_a(input: &str) -> usize {
    let mut total = 0;

    for line in input.lines() {
        let instructions: Vec<Instructions> = line.chars().map(Instructions::from_char).collect();

        if instructions.len() == 0 {
            continue;
        }

        // Two known colors at distance d forbid every period that divides d.
        let mut forbidden = vec![false; instructions.len()];
        for left in 0..instructions.len() {
            if instructions[left] == Instructions::Unknown {
                continue;
            }

            for right in (left + 1)..instructions.len() {
                if instructions[right] == Instructions::Unknown {
                    continue;
                }

                if instructions[left] != instructions[right] {
                    forbidden[right - left] = true;
                }
            }
        }

        let period = (1..=instructions.len())
            .find(|&period| {
                (period..instructions.len())
                    .step_by(period)
                    .all(|distance| !forbidden[distance])
            })
            .unwrap();

        total += period;
    }

    total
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

    const EXAMPLE_INPUT: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    const EXAMPLE_OUTPUT: usize = 16;

    // (barcode, minimum number of instructions)
    const BARCODES: [(&str, usize); 6] = [
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ];

    #[test]
    fn test_example_total() {
        assert_eq!(run(EXAMPLE_INPUT, true), EXAMPLE_OUTPUT);
    }

    #[test]
    fn test_each_barcode() {
        for (barcode, expected) in BARCODES {
            assert_eq!(run(barcode, true), expected, "barcode: {barcode}");
        }
    }

    #[test]
    fn test_fully_illegible_barcode() {
        for barcode in ["?", "??", "??????"] {
            assert_eq!(run(barcode, true), 1, "barcode: {barcode}");
        }
    }

    #[test]
    fn test_single_repeating_instruction() {
        assert_eq!(run("rrrrrr", true), 1);
        assert_eq!(run("roygbvroygbv", true), 6);
    }

    #[test]
    fn test_conflict_reaches_across_unknowns() {
        // Known colors three positions apart rule out periods 1 and 3, but not 2.
        assert_eq!(run("??b??v??", true), 2);

        // r at 0 and g at 4 conflict at distance 4, so periods 1 and 2 fail.
        assert_eq!(run("r???g?", true), 3);
    }
}
