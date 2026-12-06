use algo::Vec2;
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 2: Red-Nosed Reports", parse, part1, part2)
}

type Int = i32;

fn parse(input: &str) -> Result<Vec2<Int>> {
    let mut reports = Vec::new();
    for line in input.lines() {
        let report = parse_report(line)?;
        reports.push(report);
    }
    Ok(reports)
}

fn part1(reports: &Vec2<Int>) -> Result<usize> {
    Ok(safe_count(reports, is_safe))
}

fn part2(reports: &Vec2<Int>) -> Result<usize> {
    Ok(safe_count(reports, is_tolerate_safe))
}

fn safe_count(reports: &Vec2<Int>, predicate: impl Fn(&[Int]) -> bool) -> usize {
    reports.iter().filter(|rep| predicate(rep)).count()
}

fn parse_report(line: &str) -> Result<Vec<Int>> {
    line.split_whitespace()
        .map(|s| {
            s.parse::<Int>()
                .map_err(|_| format!("non integer value `{s}`").into())
        })
        .collect()
}

fn is_tolerate_safe(report: &[Int]) -> bool {
    let count = report.len();
    for index in 0..count {
        let filtered = report
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != index)
            .map(|(_, val)| *val)
            .collect::<Vec<Int>>();
        if is_safe(&filtered) {
            return true;
        }
    }
    false
}

fn is_safe(report: &[Int]) -> bool {
    let mut iter = report
        .iter()
        .zip(report.iter().skip(1))
        .map(|(l, r)| *l - *r);
    iter.clone().all(|val| (1..=3).contains(&val)) || iter.all(|val| (-3..=-1).contains(&val))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_safe_examples() -> Result<()> {
        let check = |s: &str| -> Result<bool> {
            let rep = parse_report(s)?;
            Ok(is_safe(&rep))
        };
        assert!(check("7 6 4 2 1")?);
        assert!(!check("1 2 7 8 9")?);
        assert!(!check("9 7 6 2 1")?);
        assert!(!check("1 3 2 4 5")?);
        assert!(!check("8 6 4 4 1")?);
        assert!(check("1 3 6 7 9")?);
        Ok(())
    }

    #[test]
    fn is_tolerate_safe_examples() -> Result<()> {
        let check = |s: &str| -> Result<bool> {
            let rep = parse_report(s)?;
            Ok(is_tolerate_safe(&rep))
        };
        assert!(check("7 6 4 2 1")?);
        assert!(!check("1 2 7 8 9")?);
        assert!(!check("9 7 6 2 1")?);
        assert!(check("1 3 2 4 5")?);
        assert!(check("8 6 4 4 1")?);
        assert!(check("1 3 6 7 9")?);
        Ok(())
    }
}
