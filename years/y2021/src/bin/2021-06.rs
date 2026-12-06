use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 6: Lanternfish", parse, part1, part2)
}

type Int = isize;

fn parse(data: &str) -> Result<Vec<Int>> {
    data.trim()
        .split(',')
        .map(|s| {
            s.parse::<Int>()
                .map_err(|_| format!("input must be numbers: `{s}`").into())
        })
        .collect()
}

fn part1(timers: &[Int]) -> Result<Int> {
    Ok(calculate(timers, 80))
}

fn part2(timers: &[Int]) -> Result<Int> {
    Ok(calculate(timers, 256))
}

fn calculate(input: &[Int], days: Int) -> Int {
    let mut cache = HashMap::<Int, Int>::new();
    let mut acc = 0;
    for counter in input.iter() {
        if let Some(count) = cache.get(counter) {
            acc += *count;
            continue;
        }
        // +1 means including self
        let amount = count(*counter, days, &mut cache) + 1;
        cache.insert(*counter, amount);
        acc += amount;
    }
    acc
}

fn count(val: Int, days: Int, memo: &mut HashMap<Int, Int>) -> Int {
    if let Some(cached) = memo.get(&val) {
        return *cached;
    }
    if days < val {
        return 0;
    }
    let mut acc = 0;
    for day in (val + 1..=days).step_by(7) {
        acc += 1 + count(day + 8, days, memo);
    }
    memo.insert(val, acc);
    acc
}
