use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 3: Lobby", parse, part1, part2)
}

type Int = u32;
type Digits = Vec<Int>;

fn str_to_digits(s: &str) -> Result<Digits> {
    s.chars()
        .map(|ch| match ch.to_digit(10) {
            Some(digit) if digit != 0 => Ok(digit),
            _ => Err(format!("`{ch}` is not a joltage").into()),
        })
        .collect::<Result<Digits>>()
}

fn parse(input: &str) -> Result<Vec<Digits>> {
    Ok(parsing::lines_with(input, str_to_digits)?)
}

fn part1(batteries: &[Digits]) -> Result<usize> {
    calculate(batteries, max_joltage_2)
}

fn part2(batteries: &[Digits]) -> Result<usize> {
    calculate(batteries, max_joltage_12)
}

fn calculate(batteries: &[Digits], criteria: impl Fn(&[Int]) -> Result<usize>) -> Result<usize> {
    batteries.iter().map(|x| criteria(x)).sum()
}

fn max_joltage_2(battery: &[Int]) -> Result<usize> {
    let size = battery.len();
    if size < 2 {
        return Err("a battery of less than 2 digits".into());
    }
    let (mut f, mut s) = (0, 0);
    for (i, elem) in battery.iter().enumerate() {
        assert_ne!(*elem, 0);
        let has_next = i < size - 1;
        if has_next && f < *elem {
            f = *elem;
            s = 0;
        } else if s < *elem {
            s = *elem;
        }
    }
    assert!(f < 10);
    assert!(s < 10);
    Ok((f * 10 + s) as usize)
}

fn max_joltage_12(battery: &[Int]) -> Result<usize> {
    const SLOTS: usize = 12;
    let mut digits: [Int; SLOTS] = [0; SLOTS];
    let len = battery.len();
    if len < SLOTS {
        return Err(format!("a battery of less than {SLOTS} digits").into());
    }
    let mut start_idx = 0;
    for (slot, digit) in digits.iter_mut().enumerate() {
        let end_idx = len + slot - SLOTS;
        for (i, item) in battery.iter().enumerate().take(end_idx + 1).skip(start_idx) {
            if item > digit {
                *digit = *item;
                start_idx = i + 1;
            }
        }
    }
    let joltage = digits
        .iter()
        .inspect(|x| assert_ne!(0, **x))
        .fold(0, |acc, x| acc * 10 + *x as usize);
    Ok(joltage)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_joltage_2() -> Result<()> {
        let data = [
            ("987654321111111", 98),
            ("811111111111119", 89),
            ("234234234234278", 78),
            ("818181911112111", 92),
        ];
        for (s, exp) in data {
            let digits = str_to_digits(s)?;
            assert_eq!(super::max_joltage_2(&digits)?, exp);
        }
        Ok(())
    }

    #[test]
    fn max_joltage_12() -> Result<()> {
        let data = [
            ("987654321111111", 987654321111),
            ("811111111111119", 811111111119),
            ("234234234234278", 434234234278),
            ("818181911112111", 888911112111),
        ];
        for (s, exp) in data {
            let digits = str_to_digits(s)?;
            assert_eq!(super::max_joltage_12(&digits)?, exp);
        }
        Ok(())
    }
}
