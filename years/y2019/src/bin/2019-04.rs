use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 4: Secure Container", parse, part1, part2)
}

type Int = i64;

struct PasswordRange {
    from: Int,
    to: Int,
}

fn parse(input: &str) -> Result<PasswordRange> {
    let s = input.trim_end();
    let unknown = || format!("unknown range `{s}`");
    let (from, to) = s.split_once('-').ok_or_else(unknown)?;
    let from = from.parse::<Int>().map_err(|_| unknown())?;
    let to = to.parse::<Int>().map_err(|_| unknown())?;
    Ok(PasswordRange { from, to })
}

fn part1(range: &PasswordRange) -> Result<usize> {
    Ok(solve(range.from, range.to, any_double))
}

fn part2(range: &PasswordRange) -> Result<usize> {
    Ok(solve(range.from, range.to, exact_double))
}

fn solve<C>(from: Int, to: Int, criteria: C) -> usize
where
    C: Fn(&[u8]) -> bool,
{
    let mut count = 0;
    for val in from..=to {
        if is_valid(val, &criteria) {
            count += 1;
        }
    }
    count
}

fn is_valid<C>(value: Int, criteria: C) -> bool
where
    C: Fn(&[u8]) -> bool,
{
    let mut usage = [0; 10];
    let mut rest = value;
    let mut prev = 11;
    while rest > 0 {
        let x = rest % 10;
        usage[x as usize] += 1;
        if x > prev {
            return false;
        }
        prev = x;
        rest /= 10;
    }
    criteria(&usage)
}

fn any_double(arr: &[u8]) -> bool {
    arr.iter().any(|x| *x > 1)
}

fn exact_double(arr: &[u8]) -> bool {
    arr.contains(&2)
}
