use crate::solution::Solution;
use crate::utils::*;

use std::collections::HashSet;
use std::io;

type Int = isize;

pub struct AoC2026_05 {
    input: String,
}

impl AoC2026_05 {
    pub fn new() -> io::Result<Self> {
        let data = std::fs::read_to_string("input/aoc2026_05")?;
        Ok(Self::parse_data(&data))
    }

    fn parse_data(data: &str) -> Self {
        Self {
            input: data.trim().to_string(),
        }
    }

    fn solve(
        &self,
        validate_generation: &impl Fn(usize) -> bool,
        validate_value: &impl Fn(Int) -> bool,
    ) -> String {
        let keys = self
            .input
            .split_whitespace()
            .map(remove_first_and_last)
            .collect::<Vec<_>>();

        collect_unique_outputs(&keys, validate_generation, validate_value)
            .iter()
            .sum::<Int>()
            .to_string()
    }
}

impl Solution for AoC2026_05 {
    fn part_one(&self) -> String {
        self.solve(&|gen| gen < 3, &|_| true)
    }

    fn part_two(&self) -> String {
        self.solve(&|_| true, &|x| x < 10_000)
    }

    fn description(&self) -> String {
        "Day 5: Rhythmic Factory".to_string()
    }
}

fn collect_unique_outputs(
    keys: &[&str],
    validate_generation: &impl Fn(usize) -> bool,
    validate_value: &impl Fn(Int) -> bool,
) -> HashSet<Int> {
    let mut store = HashSet::new();

    let mut current = HashSet::new();
    current.insert(0);

    let mut generation = 0;

    while !current.is_empty() {
        let mut next = HashSet::new();
        for value in current {
            if !validate_generation(generation) {
                continue;
            }
            for key in keys.iter() {
                let x = process_key(value, key);
                if !validate_value(x) {
                    continue;
                }
                if store.insert(x) {
                    next.insert(x);
                }
            }
        }
        current = next;
        generation += 1;
    }

    store
}

fn process_key(value: Int, key: &str) -> Int {
    match key {
        "bksp" => bksp(key, value),
        "oct" => oct(key, value),
        _ if key.starts_with('*') => mul(key, value),
        _ if key.starts_with('/') => div(key, value),
        _ if key.contains("->") => replace(key, value),
        _ => append(key, value),
    }
}

fn oct(key: &str, acc: Int) -> Int {
    assert_eq!(key, "oct");
    format!("{:o}", acc).parse::<Int>().unwrap()
}

fn bksp(key: &str, acc: Int) -> Int {
    assert_eq!(key, "bksp");
    acc / 10
}

fn replace(key: &str, acc: Int) -> Int {
    assert_eq!(key.len(), 4);
    acc.to_string()
        .replace(&key[..1], &key[key.len() - 1..])
        .parse::<Int>()
        .unwrap()
}

fn mul(key: &str, acc: Int) -> Int {
    assert_eq!(&key[..1], "*");
    assert_eq!(key.len(), 2, "unexpected value in {key} for [*A]");
    let digit = key
        .chars()
        .next_back()
        .unwrap_or_else(|| panic!("failed to get digit from {key}"))
        .to_digit(10)
        .unwrap_or_else(|| panic!("failed to parse number from {key}"));
    acc * digit as Int
}

fn div(key: &str, acc: Int) -> Int {
    assert_eq!(&key[..1], "/");
    assert_eq!(key.len(), 2, "unexpected value in {key} for [/A]");
    let digit = key
        .chars()
        .next_back()
        .unwrap_or_else(|| panic!("failed to get digit from {key}"))
        .to_digit(10)
        .unwrap_or_else(|| panic!("failed to parse number from {key}"));
    acc / digit as Int
}

fn append(key: &str, acc: Int) -> Int {
    assert_eq!(key.len(), 1, "unexpected value in {key} for [A]");
    let digit = key
        .chars()
        .next()
        .unwrap_or_else(|| panic!("failed to get digit from {key}"))
        .to_digit(10)
        .unwrap_or_else(|| panic!("failed to parse number from {key}"));
    acc * 10 + digit as Int
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn aoc2026_05_input_load_test() -> io::Result<()> {
        let sol = make_solution()?;
        assert!(!sol.input.is_empty());
        Ok(())
    }

    #[test]
    fn aoc2026_05_correctness_part_1() -> io::Result<()> {
        let sol = make_solution()?;
        assert_eq!(sol.part_one(), "18957");
        Ok(())
    }

    #[test]
    fn aoc2026_05_correctness_part_2() -> io::Result<()> {
        let sol = make_solution()?;
        assert_eq!(sol.part_two(), "40767683");
        Ok(())
    }

    #[test]
    fn aoc2026_05_op_bksp() {
        assert_eq!(bksp("bksp", 33), 3);
        assert_eq!(bksp("bksp", 3), 0);
        assert_eq!(bksp("bksp", 0), 0);
    }

    #[test]
    fn aoc2026_05_op_replace() {
        assert_eq!(replace("1->2", 10013), 20023);
        assert_eq!(replace("3->4", 3), 4);
        assert_eq!(replace("0->1", 1), 1);
        assert_eq!(replace("0->1", 0), 1);
    }

    #[test]
    fn aoc2026_05_op_octal() {
        assert_eq!(oct("oct", 123), 173);
        assert_eq!(oct("oct", 173), 255);
    }

    #[test]
    fn aoc2026_05_op_mul() {
        assert_eq!(mul("*5", 5), 25);
    }

    #[test]
    fn aoc2026_05_op_div() {
        assert_eq!(div("/5", 25), 5);
    }

    #[test]
    fn aoc2026_05_ex1() {
        let sol = make_test_solution();
        assert_eq!(sol.part_one(), "4268");
    }

    #[test]
    fn aoc2026_05_ex2() {
        let sol = make_test_solution();
        assert_eq!(sol.part_two(), "35332647");
    }

    fn make_test_solution() -> AoC2026_05 {
        AoC2026_05 {
            input: "[9] [*9] [/2] [1->9] [oct] [bksp]".to_string(),
        }
    }

    fn make_solution() -> io::Result<AoC2026_05> {
        AoC2026_05::new()
    }
}
