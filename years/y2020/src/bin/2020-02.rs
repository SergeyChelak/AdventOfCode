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
        let (policy, password) = parsing::pair(value, ": ")?;
        let (range, ch) = parsing::pair(policy, ' ')?;
        let (low, high) = parsing::pair(range, '-')?;
        Ok(Self {
            low: parsing::value(low)?,
            high: parsing::value(high)?,
            ch: parsing::value(ch)?,
            password: password.to_string(),
        })
    }
}

fn parse(input: &str) -> Result<Vec<Record>> {
    Ok(parsing::lines(input)?)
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
