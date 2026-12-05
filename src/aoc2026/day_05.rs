use crate::solution::Solution;
use crate::utils::*;

use std::collections::HashSet;
use std::io;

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

pub struct AoC2026_05 {
    buttons: Vec<Button>,
}

impl AoC2026_05 {
    pub fn new() -> io::Result<Self> {
        let data = std::fs::read_to_string("input/aoc2026_05")?;
        Ok(Self::parse_data(&data))
    }

    fn parse_data(data: &str) -> Self {
        let buttons = data
            .split_whitespace()
            .map(|token| {
                Button::parse(remove_first_and_last(token))
                    .unwrap_or_else(|| panic!("Unknown button {token}"))
            })
            .collect();
        Self { buttons }
    }
}

impl Solution for AoC2026_05 {
    fn part_one(&self) -> String {
        let mut seen = HashSet::from([0]);
        sum_reachable(&self.buttons, 3, |x| seen.insert(x)).to_string()
    }

    fn part_two(&self) -> String {
        let mut seen = [false; DISPLAY_LIMIT];
        seen[0] = true;
        let is_new = |x: Int| x < DISPLAY_LIMIT && !std::mem::replace(&mut seen[x], true);
        sum_reachable(&self.buttons, usize::MAX, is_new).to_string()
    }

    fn description(&self) -> String {
        "Day 5: Rhythmic Factory".to_string()
    }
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
mod test {
    use super::*;

    #[test]
    fn aoc2026_05_input_load_test() -> io::Result<()> {
        let sol = make_solution()?;
        assert!(!sol.buttons.is_empty());
        Ok(())
    }

    #[test]
    fn aoc2026_05_correctness_part_1() -> io::Result<()> {
        let sol = make_solution()?;
        assert_eq!(sol.part_one(), "18957");
        Ok(())
    }

    #[test]
    fn aoc2026_05_correctness_part_2() -> io::Result<()> {
        let sol = make_solution()?;
        assert_eq!(sol.part_two(), "40767683");
        Ok(())
    }

    #[test]
    fn aoc2026_05_ex1() {
        let sol = make_test_solution();
        assert_eq!(sol.part_one(), "4268");
    }

    #[test]
    fn aoc2026_05_ex2() {
        let sol = make_test_solution();
        assert_eq!(sol.part_two(), "35332647");
    }

    fn make_test_solution() -> AoC2026_05 {
        AoC2026_05::parse_data("[9] [*9] [/2] [1->9] [oct] [bksp]")
    }

    fn make_solution() -> io::Result<AoC2026_05> {
        AoC2026_05::new()
    }
}
