use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 5: Rhythmic Factory", parse, part1, part2)
}

type Int = usize;

const DISPLAY_LIMIT: Int = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Append(Int),
    Mul(Int),
    Div(Int),
    Replace(Int, Int),
    Oct,
    Bksp,
}

impl Button {
    fn parse(key: &str) -> Option<Self> {
        let button = if key == "oct" {
            Self::Oct
        } else if key == "bksp" {
            Self::Bksp
        } else if let Some(factor) = key.strip_prefix('*') {
            Self::Mul(factor.parse().ok()?)
        } else if let Some(divisor) = key.strip_prefix('/') {
            Self::Div(divisor.parse().ok().filter(|&x| x != 0)?)
        } else if let Some((from, to)) = key.split_once("->") {
            Self::Replace(parse_digit(from)?, parse_digit(to)?)
        } else {
            Self::Append(parse_digit(key)?)
        };
        Some(button)
    }

    fn press(self, value: Int) -> Int {
        match self {
            Self::Append(digit) => value * 10 + digit,
            Self::Mul(factor) => value * factor,
            Self::Div(divisor) => value / divisor,
            Self::Replace(from, to) => map_digits(value, 10, |d| if d == from { to } else { d }),
            Self::Oct => map_digits(value, 8, |d| d),
            Self::Bksp => value / 10,
        }
    }
}

fn parse(input: &str) -> Result<Vec<Button>> {
    input
        .split_whitespace()
        .map(|token| {
            token
                .strip_prefix('[')
                .and_then(|key| key.strip_suffix(']'))
                .and_then(Button::parse)
                .ok_or_else(|| format!("unknown button {token}").into())
        })
        .collect()
}

fn part1(buttons: &[Button]) -> Result<Int> {
    let mut seen = HashSet::from([0]);
    Ok(sum_reachable(buttons, 3, |x| seen.insert(x)))
}

fn part2(buttons: &[Button]) -> Result<Int> {
    let mut seen = [false; DISPLAY_LIMIT];
    seen[0] = true;
    let is_new = |x: Int| x < DISPLAY_LIMIT && !std::mem::replace(&mut seen[x], true);
    Ok(sum_reachable(buttons, usize::MAX, is_new))
}

fn sum_reachable(
    buttons: &[Button],
    max_presses: usize,
    mut is_new: impl FnMut(Int) -> bool,
) -> Int {
    let mut sum = 0;
    let mut frontier = vec![0];
    for _ in 0..max_presses {
        if frontier.is_empty() {
            break;
        }
        let mut next = Vec::new();
        for button in buttons {
            for &value in &frontier {
                let x = button.press(value);
                if is_new(x) {
                    sum += x;
                    next.push(x);
                }
            }
        }
        frontier = next;
    }
    sum
}

fn map_digits(mut value: Int, radix: Int, map: impl Fn(Int) -> Int) -> Int {
    let mut result = 0;
    let mut place = 1;
    loop {
        result += map(value % radix) * place;
        value /= radix;
        if value == 0 {
            return result;
        }
        place *= 10;
    }
}

fn parse_digit(s: &str) -> Option<Int> {
    let mut chars = s.chars();
    let digit = chars.next()?.to_digit(10)?;
    chars.next().is_none().then_some(digit as Int)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn example() -> Result<()> {
        let buttons = parse(EXAMPLE)?;
        assert_eq!(part1(&buttons)?, 4268);
        assert_eq!(part2(&buttons)?, 35332647);
        Ok(())
    }
}
