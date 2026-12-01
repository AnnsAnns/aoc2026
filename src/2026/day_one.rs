use std::{collections::HashMap, hash::Hash};

pub fn run(input: &str, part_one: bool) -> usize {
    let mut inputs: HashMap<usize, usize> = HashMap::new();

    for line in input.lines() {
        let key = line.trim().parse::<usize>().unwrap();

        inputs
            .entry(key)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    // get Vec of (key, count) pairs, sort by value
    let mut sorted_inputs: Vec<(usize, usize)> = inputs.into_iter().collect();
    if part_one {
        sorted_inputs.sort_by(|a, b| b.1.cmp(&a.1));
    } else {
        sorted_inputs.sort_by(|a, b| a.1.cmp(&b.1));
    }

    sorted_inputs[0].0 * sorted_inputs[1].0 * sorted_inputs[2].0
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    const TEST_OUTPUT_A: usize = 186276;
    const TEST_OUTPUT_B: usize = 193050;

    #[test]
    fn test_run_a() {
        let result = run(TEST_INPUT, true);
        assert_eq!(result, TEST_OUTPUT_A);
    }

    #[test]
    fn test_run_b() {
        let result = run(TEST_INPUT, false);
        assert_eq!(result, TEST_OUTPUT_B);
    }
}
