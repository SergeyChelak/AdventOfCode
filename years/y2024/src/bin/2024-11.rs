use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 11: Plutonian Pebbles", parse, part1, part2)
}

type Int = u64;

fn parse(s: &str) -> Result<Vec<Int>> {
    s.split_whitespace()
        .map(|s| {
            s.parse::<Int>()
                .map_err(|_| format!("non numerical value `{s}` found").into())
        })
        .collect()
}

fn part1(numbers: &[Int]) -> Result<usize> {
    Ok(simulate(numbers, 25))
}

fn part2(numbers: &[Int]) -> Result<usize> {
    Ok(simulate(numbers, 75))
}

fn simulate(numbers: &[Int], times: u8) -> usize {
    let mut memo = HashMap::new();
    let mut total = 0;
    for value in numbers {
        total += count(*value, times, &mut memo);
    }
    total
}

fn count(value: Int, times: u8, memo: &mut HashMap<(Int, u8), usize>) -> usize {
    if times == 0 {
        return 1;
    }
    let key = (value, times);
    if let Some(result) = memo.get(&key) {
        return *result;
    }
    let result = if value == 0 {
        count(1, times - 1, memo)
    } else {
        let digits = digits_count(value);
        if digits.is_multiple_of(2) {
            let (a, b) = split(value, digits / 2);
            count(a, times - 1, memo) + count(b, times - 1, memo)
        } else {
            count(value * 2024, times - 1, memo)
        }
    };
    memo.insert(key, result);
    result
}

fn split(value: Int, at: u8) -> (Int, Int) {
    let f = pow10(at);
    let a = value / f;
    let b = value % f;
    (a, b)
}

fn pow10(i: u8) -> Int {
    if i == 0 {
        return 1;
    }
    (0..i).fold(1, |acc, _| acc * 10)
}

fn digits_count(value: Int) -> u8 {
    (value as f32).log10() as u8 + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let numbers = example()?;
        assert_eq!(part1(&numbers)?, 55312);
        Ok(())
    }

    #[test]
    fn digits_count_examples() {
        assert_eq!(1, digits_count(1));
        assert_eq!(2, digits_count(12));
        assert_eq!(3, digits_count(234));
        assert_eq!(4, digits_count(3456));
        assert_eq!(5, digits_count(45678));
    }

    #[test]
    fn pow10_examples() {
        assert_eq!(1, pow10(0));
        assert_eq!(10, pow10(1));
        assert_eq!(100, pow10(2));
        assert_eq!(1000, pow10(3));
        assert_eq!(10000, pow10(4));
    }

    #[test]
    fn split_examples() {
        assert_eq!(split(10, 1), (1, 0));
        assert_eq!(split(12, 1), (1, 2));
        assert_eq!(split(2340, 2), (23, 40));
        assert_eq!(split(2304, 2), (23, 4));
        assert_eq!(split(2345, 2), (23, 45));
        assert_eq!(split(234567, 3), (234, 567));
    }

    fn example() -> Result<Vec<Int>> {
        parse("125 17")
    }
}
