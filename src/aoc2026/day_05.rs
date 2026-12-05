use crate::solution::Solution;
use crate::utils::cartesian::RepeativeCartesianIter;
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
}

impl Solution for AoC2026_05 {
    fn part_one(&self) -> String {
        let all_keys = self.input.split_whitespace().collect::<Vec<_>>();
        let mut numbers = HashSet::new();
        for size in 1..=3 {
            all_keys
                .cartesian_iter(size)
                .map(|s| process_keys(s.as_ref()))
                .for_each(|x| {
                    numbers.insert(x);
                });
        }

        numbers.iter().sum::<Int>().to_string()
    }

    // fn part_two(&self) -> String {
    // }

    fn description(&self) -> String {
        "Day 5: Rhythmic Factory".to_string()
    }
}

fn process_keys(input: &[&str]) -> Int {
    let mut value = 0;
    for full_key in input {
        {
            // validate
            let mut iter = full_key.chars();
            assert_eq!(iter.next(), Some('['));
            assert_eq!(iter.next_back(), Some(']'));
        }
        let key = remove_first_and_last(full_key);
        match key {
            "bksp" => value = bksp(key, value),
            "oct" => value = oct(key, value),
            _ if key.starts_with('*') => value = mul(key, value),
            _ if key.starts_with('/') => value = div(key, value),
            _ if key.contains("->") => value = replace(key, value),
            _ => value = append(key, value),
        }
    }
    value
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
        .expect(&format!("failed to get digit from {key}"))
        .to_digit(10)
        .expect(&format!("failed to parse number from {key}"));
    acc * digit as Int
}

fn div(key: &str, acc: Int) -> Int {
    assert_eq!(&key[..1], "/");
    assert_eq!(key.len(), 2, "unexpected value in {key} for [/A]");
    let digit = key
        .chars()
        .next_back()
        .expect(&format!("failed to get digit from {key}"))
        .to_digit(10)
        .expect(&format!("failed to parse number from {key}"));
    acc / digit as Int
}

fn append(key: &str, acc: Int) -> Int {
    assert_eq!(key.len(), 1, "unexpected value in {key} for [A]");
    let digit = key
        .chars()
        .next()
        .expect(&format!("failed to get digit from {key}"))
        .to_digit(10)
        .expect(&format!("failed to parse number from {key}"));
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
        assert_eq!(sol.part_two(), "");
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

    #[test]
    fn aoc2026_05_calc() {
        assert_eq!(calc(""), 0);
        assert_eq!(1, calc("[9] [oct] [bksp]"));
        assert_eq!(2, calc("[9] [/2] [/2]"));
        assert_eq!(4, calc("[9] [/2]"));
        assert_eq!(5, calc("[9] [oct] [/2]"));
        assert_eq!(8, calc("[9] [*9] [bksp]"));
        assert_eq!(9, calc("[9]"));
        assert_eq!(11, calc("[9] [oct]"));
        assert_eq!(13, calc("[9] [oct] [oct]"));
        assert_eq!(36, calc("[9] [/2] [*9]"));
        assert_eq!(40, calc("[9] [*9] [/2]"));
        assert_eq!(49, calc("[9] [9] [/2]"));
        assert_eq!(81, calc("[9] [*9]"));
        assert_eq!(89, calc("[9] [*9] [1->9]"));
        assert_eq!(99, calc("[9] [9]"));
        assert_eq!(119, calc("[9] [oct] [9]"));
        assert_eq!(121, calc("[9] [*9] [oct]"));
        assert_eq!(143, calc("[9] [9] [oct]"));
        assert_eq!(729, calc("[9] [*9] [*9]"));
        assert_eq!(819, calc("[9] [*9] [9]"));
        assert_eq!(891, calc("[9] [9] [*9]"));
        assert_eq!(999, calc("[9] [9] [9]"));
    }

    fn calc(s: &str) -> Int {
        let arr = s.split_whitespace().collect::<Vec<_>>();
        process_keys(&arr)
    }

    fn make_solution() -> io::Result<AoC2026_05> {
        AoC2026_05::new()
    }
}
