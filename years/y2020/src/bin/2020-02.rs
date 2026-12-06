use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 2: Password Philosophy", parse, part1, part2)
}

struct Record {
    low: usize,
    high: usize,
    ch: char,
    password: String,
}

impl Record {
    fn is_valid_by_range(&self) -> bool {
        let count = self.password.chars().filter(|x| *x == self.ch).count();
        (self.low..=self.high).contains(&count)
    }

    fn is_valid_by_position(&self) -> bool {
        let chars = self.password.chars().collect::<Vec<_>>();
        if self.low == 0 || self.high == 0 {
            return false;
        }
        let (Some(&a), Some(&b)) = (chars.get(self.low - 1), chars.get(self.high - 1)) else {
            return false;
        };

        (a == self.ch || b == self.ch) && a != b
    }
}

impl FromStr for Record {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown record `{value}`");
        let (policy, password) = value.split_once(": ").ok_or_else(unknown)?;
        let (range, ch) = policy.split_once(" ").ok_or_else(unknown)?;
        let (low, high) = range.split_once("-").ok_or_else(unknown)?;
        let low = low.parse::<usize>().map_err(|_| unknown())?;
        let high = high.parse::<usize>().map_err(|_| unknown())?;
        let ch = ch.chars().next().ok_or_else(unknown)?;
        Ok(Self {
            low,
            high,
            ch,
            password: password.to_string(),
        })
    }
}

fn parse(input: &str) -> Result<Vec<Record>> {
    input.lines().map(str::parse).collect()
}

fn password_count(records: &[Record], criteria: impl Fn(&Record) -> bool) -> usize {
    records.iter().filter(|x| criteria(x)).count()
}

fn part1(records: &[Record]) -> Result<usize> {
    Ok(password_count(records, |x| x.is_valid_by_range()))
}

fn part2(records: &[Record]) -> Result<usize> {
    Ok(password_count(records, |x| x.is_valid_by_position()))
}
