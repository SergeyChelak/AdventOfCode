use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 1: Inverse Captcha", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<u32>> {
    let digits = input
        .chars()
        .filter_map(|ch| ch.to_digit(10))
        .collect::<Vec<u32>>();
    Ok(digits)
}

fn part1(digits: &[u32]) -> Result<usize> {
    Ok(matched_sum(digits, 1))
}

fn part2(digits: &[u32]) -> Result<usize> {
    let offset = digits.len() / 2;
    Ok(matched_sum(digits, offset))
}

fn matched_sum(digits: &[u32], offset: usize) -> usize {
    let mut sum = 0usize;
    let len = digits.len();
    for (i, _) in digits.iter().enumerate() {
        if digits[i] == digits[(i + offset) % len] {
            sum += digits[i] as usize;
        }
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() -> Result<()> {
        assert_eq!(part1(&parse("1122")?)?, 3);
        assert_eq!(part1(&parse("1111")?)?, 4);
        assert_eq!(part1(&parse("1234")?)?, 0);
        assert_eq!(part1(&parse("91212129")?)?, 9);
        Ok(())
    }
}
