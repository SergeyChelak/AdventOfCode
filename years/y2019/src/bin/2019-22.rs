use launcher::{ExitCode, Result};
use mod_exp::mod_exp;

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 22: Slam Shuffle", parse, part1, part2)
}

type Int = i128;

enum Shuffle {
    NewStack,
    Cut(Int),
    Increment(Int),
}

impl FromStr for Shuffle {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        if value == "deal into new stack" {
            return Ok(Self::NewStack);
        }
        let unknown = || format!("unknown shuffle `{value}`");
        let number = value
            .split(' ')
            .next_back()
            .and_then(|x| x.parse::<Int>().ok())
            .ok_or_else(unknown)?;
        if value.starts_with("deal with increment") {
            return Ok(Shuffle::Increment(number));
        }
        if value.starts_with("cut") {
            return Ok(Shuffle::Cut(number));
        }
        Err(unknown().into())
    }
}

fn parse(input: &str) -> Result<Vec<Shuffle>> {
    input.lines().map(str::parse).collect()
}

fn part1(rules: &[Shuffle]) -> Result<Int> {
    Ok(position(rules, 2019, 10007))
}

fn part2(rules: &[Shuffle]) -> Result<Int> {
    let total: Int = 119315717514047;
    let steps: Int = 101741582076661;
    Ok(card(rules, 2020, total, steps))
}

fn position(rules: &[Shuffle], card: Int, total: Int) -> Int {
    rules.iter().fold(card, |acc, val| match *val {
        Shuffle::NewStack => total - acc - 1,
        Shuffle::Cut(n) => {
            let tmp = acc - n;
            if tmp < 0 { tmp + total } else { tmp % total }
        }
        Shuffle::Increment(n) => (acc * n) % total,
    })
}

fn card(rules: &[Shuffle], position: Int, total: Int, steps: Int) -> Int {
    // Convert the whole process to a linear equation: ax + b
    let (a, b) = rules.iter().rev().fold((1, 0), |(a, b), shuffle| {
        let (a_new, b_new) = match *shuffle {
            Shuffle::NewStack => (-a, -b - 1),
            Shuffle::Cut(n) => (a, b + n),
            Shuffle::Increment(n) => {
                let n = mod_exp(n, total - 2, total);
                (a * n, b * n)
            }
        };
        (a_new % total, b_new % total)
    });

    // Applying the function n times simplifies to:
    // x * a^n + b * (a^n - 1) / (a-1)
    let term1 = position * mod_exp(a, steps, total) % total;
    let tmp = (mod_exp(a, steps, total) - 1) * mod_exp(a - 1, total - 2, total) % total;
    let term2 = b * tmp % total;
    (term1 + term2) % total
}
