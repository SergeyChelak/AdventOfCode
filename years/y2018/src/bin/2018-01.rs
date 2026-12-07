use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 1: Chronal Calibration", parse, part1, part2)
}

type Int = i64;

fn parse(input: &str) -> Result<Vec<Int>> {
    let changes = input
        .lines()
        .filter_map(|s| s.parse::<Int>().ok())
        .collect::<Vec<_>>();
    if changes.is_empty() {
        return Err("no frequency changes".into());
    }
    Ok(changes)
}

fn part1(changes: &[Int]) -> Result<Int> {
    Ok(changes.iter().sum::<Int>())
}

fn part2(changes: &[Int]) -> Result<Int> {
    let mut set: HashSet<Int> = HashSet::new();
    let mut freq = 0;
    set.insert(0);
    'main: loop {
        for x in changes {
            freq += x;
            if set.contains(&freq) {
                break 'main;
            }
            set.insert(freq);
        }
    }
    Ok(freq)
}
