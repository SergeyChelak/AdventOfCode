use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 1: Dusty Shed", parse, part1, part2)
}

type Int = u32;
type FreqMap = HashMap<Int, usize>;

fn parse(input: &str) -> Result<Vec<Int>> {
    input.lines().map(|line| Ok(line.parse()?)).collect()
}

fn part1(numbers: &[Int]) -> Result<Int> {
    solve(numbers, |map| map.iter().max_by_key(|x| *x.1).map(|x| *x.0))
}

fn part2(numbers: &[Int]) -> Result<Int> {
    solve(numbers, |map| map.iter().min_by_key(|x| *x.1).map(|x| *x.0))
}

fn solve(numbers: &[Int], search: impl Fn(&FreqMap) -> Option<Int>) -> Result<Int> {
    let mut map = FreqMap::new();
    numbers.iter().for_each(|x| {
        let entry = map.entry(*x).or_default();
        *entry += 1;
    });

    let mut result = 1;
    for _ in 0..3 {
        let k = search(&map).ok_or("fewer than three different numbers")?;
        result *= k;
        map.remove(&k);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: [Int; 21] = [
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];

    #[test]
    fn example1() -> Result<()> {
        assert_eq!(part1(&EXAMPLE)?, 186276);
        Ok(())
    }

    #[test]
    fn example2() -> Result<()> {
        assert_eq!(part2(&EXAMPLE)?, 193050);
        Ok(())
    }
}
