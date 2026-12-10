use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 6: Memory Reallocation", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<usize>> {
    Ok(parsing::words(input)?)
}

fn part1(banks: &[usize]) -> Result<usize> {
    Ok(redistribute_steps(banks).0)
}

fn part2(banks: &[usize]) -> Result<usize> {
    Ok(redistribute_steps(banks).1)
}

fn redistribute_steps(banks: &[usize]) -> (usize, usize) {
    let mut map = HashMap::new();
    let mut banks = banks.to_vec();
    let len = banks.len();
    let mut steps = 0usize;
    loop {
        map.insert(banks.clone(), steps);
        steps += 1;
        let mut idx = 0;
        for i in 1..len {
            if banks[i] > banks[idx] {
                idx = i;
            }
        }
        let val = banks[idx];
        banks[idx] = 0;
        for i in 1..=val {
            banks[(idx + i) % len] += 1;
        }
        if let Some(val) = map.get(&banks) {
            break (steps, steps - *val);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        let banks = [0, 2, 7, 0];
        assert_eq!(part1(&banks)?, 5);
        assert_eq!(part2(&banks)?, 4);
        Ok(())
    }

    #[test]
    fn banks_stand_apart_by_tabs() -> Result<()> {
        assert_eq!(parse("0\t2\t7\t0\n")?, vec![0, 2, 7, 0]);
        Ok(())
    }

    #[test]
    fn input_without_banks_is_an_error() {
        assert!(parse("\n").is_err());
    }
}
