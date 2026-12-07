use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 6: Memory Reallocation", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<usize>> {
    let banks = input
        .split_whitespace()
        .map(|s| {
            s.parse::<usize>()
                .map_err(|_| format!("int value is expected instead of `{s}`").into())
        })
        .collect::<Result<Vec<usize>>>()?;
    if banks.is_empty() {
        return Err("no memory banks".into());
    }
    Ok(banks)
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
}
