use algo::Vec2;
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 3: Binary Diagnostic", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec2<char>> {
    let report = input
        .lines()
        .map(|x| x.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    if report.iter().any(|x| x.len() != report[0].len()) {
        return Err("lines of different length".into());
    }
    Ok(report)
}

fn part1(report: &Vec2<char>) -> Result<usize> {
    let mut gamma = 0usize;
    let mut epsilon = 0usize;
    let Some(width) = report.first().map(|x| x.len()) else {
        return Err("the report is empty".into());
    };

    let height = report.len();
    for col in 0..width {
        let ones = ones_count(report, col);
        let zeros = height - ones;
        let bit = ones > zeros;
        push_bit(&mut gamma, bit);
        push_bit(&mut epsilon, !bit);
    }
    Ok(gamma * epsilon)
}

fn part2(report: &Vec2<char>) -> Result<usize> {
    let generator = calculate(report, |ones, zeros| if ones >= zeros { '1' } else { '0' })?;
    let scrubber = calculate(report, |ones, zeros| if ones >= zeros { '0' } else { '1' })?;
    Ok(generator * scrubber)
}

fn calculate(input: &Vec2<char>, crit: impl Fn(usize, usize) -> char) -> Result<usize> {
    let Some(width) = input.first().map(|x| x.len()) else {
        return Ok(0);
    };
    let mut input = input.clone();
    for col in 0..width {
        let len = input.len();
        if len == 1 {
            break;
        }
        let ones = ones_count(&input, col);
        let zeros = len - ones;
        let val = crit(ones, zeros);
        input.retain(|x| x[col] == val);
    }
    let number = input.first().ok_or("no number meets the bit criteria")?;
    Ok(chars_to_int(number))
}

fn ones_count(input: &Vec2<char>, col: usize) -> usize {
    input.iter().filter(|x| x[col] == '1').count()
}

fn chars_to_int(input: &[char]) -> usize {
    input.iter().fold(0usize, |mut acc, val| {
        push_bit(&mut acc, *val == '1');
        acc
    })
}

fn push_bit(input: &mut usize, bit: bool) {
    let bit = if bit { 1 } else { 0 };
    *input = (*input << 1) | bit;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 230);
        Ok(())
    }

    fn example() -> Result<Vec2<char>> {
        #[rustfmt::skip]
        let lines = [
            "00100",
            "11110",
            "10110",
            "10111",
            "10101",
            "01111",
            "00111",
            "11100",
            "10000",
            "11001",
            "00010",
            "01010",
        ];
        parse(&lines.join("\n"))
    }
}
