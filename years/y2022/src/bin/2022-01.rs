use algo::Vec2;
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 1: Calorie Counting", parse, part1, part2)
}

type Int = usize;

fn parse(data: &str) -> Result<Vec2<Int>> {
    Ok(parsing::blocks_with(data, parsing::lines)?)
}

fn part1(inventories: &[Vec<Int>]) -> Result<Int> {
    inventories
        .iter()
        .map(|arr| arr.iter().sum::<Int>())
        .max()
        .ok_or("no inventories".into())
}

fn part2(inventories: &[Vec<Int>]) -> Result<Int> {
    let mut array = inventories
        .iter()
        .map(|arr| arr.iter().sum::<Int>())
        .collect::<Vec<_>>();
    array.sort();
    Ok(array.into_iter().rev().take(3).sum::<Int>())
}
