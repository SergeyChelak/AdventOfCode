use launcher::{ExitCode, NoAnswer, Result};

fn main() -> ExitCode {
    launcher::run("Day 25: Full of Hot Air", parse, part1, part2)
}

fn parse(data: &str) -> Result<Vec<String>> {
    data.lines()
        .map(|x| x.trim())
        .map(|x| {
            if x.chars().all(|ch| "210-=".contains(ch)) {
                Ok(x.to_string())
            } else {
                Err(format!("unknown number `{x}`").into())
            }
        })
        .collect()
}

fn part1(numbers: &[String]) -> Result<String> {
    let total = numbers
        .iter()
        .fold("0".to_string(), |acc, x| sum(acc.as_str(), x.as_str()));
    Ok(total)
}

/// The last day of the year has one part.
fn part2(_: &[String]) -> Result<NoAnswer> {
    Ok(NoAnswer)
}

fn sum(x: &str, y: &str) -> String {
    let mut carry: i8 = 0;

    let mut x_iter = x.chars().map(ch2i).rev().peekable();
    let mut y_iter = y.chars().map(ch2i).rev().peekable();

    let mut acc = Vec::new();
    let mut digit: i8;
    while x_iter.peek().is_some() || y_iter.peek().is_some() || carry != 0 {
        let l = x_iter.next().unwrap_or(0);
        let r = y_iter.next().unwrap_or(0);
        (carry, digit) = add(l, r, carry);
        acc.push(digit);
    }
    acc.into_iter().map(i2ch).rev().collect::<String>()
}

fn add(x: i8, y: i8, carry: i8) -> (i8, i8) {
    let sum = x + y + carry;
    let carry = (sum + 2).div_euclid(5);
    let digit = (sum + 2).rem_euclid(5) - 2;
    (carry, digit)
}

fn ch2i(val: char) -> i8 {
    match val {
        '2' => 2,
        '1' => 1,
        '0' => 0,
        '-' => -1,
        '=' => -2,
        _ => unreachable!(),
    }
}

fn i2ch(val: i8) -> char {
    match val {
        2 => '2',
        1 => '1',
        0 => '0',
        -1 => '-',
        -2 => '=',
        _ => unreachable!(),
    }
}
