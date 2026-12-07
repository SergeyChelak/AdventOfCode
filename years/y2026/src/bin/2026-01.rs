use algo::Counter;
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 1: Dusty Shed", parse, part1, part2)
}

type Int = u32;

fn parse(input: &str) -> Result<Vec<Int>> {
    Ok(parsing::lines(input)?)
}

fn part1(numbers: &[Int]) -> Result<Int> {
    Ok(by_frequency(numbers)?.iter().take(3).product())
}

fn part2(numbers: &[Int]) -> Result<Int> {
    Ok(by_frequency(numbers)?.iter().rev().take(3).product())
}

fn by_frequency(numbers: &[Int]) -> Result<Vec<Int>> {
    let frequencies = numbers.iter().copied().collect::<Counter<_>>();
    let ranked = frequencies.most_common();
    if ranked.len() < 3 {
        return Err("fewer than three different numbers".into());
    }
    Ok(ranked.into_iter().map(|(number, _)| *number).collect())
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
