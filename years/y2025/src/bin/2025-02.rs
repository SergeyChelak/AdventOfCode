use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 2: Gift Shop", parse, part1, part2)
}

type Int = usize;

struct Range {
    first: Int,
    last: Int,
}

impl FromStr for Range {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown range `{value}`");
        let (first, last) = value.split_once('-').ok_or_else(unknown)?;
        let first = first.parse::<Int>().map_err(|_| unknown())?;
        let last = last.parse::<Int>().map_err(|_| unknown())?;
        Ok(Self { first, last })
    }
}

impl Range {
    fn id_sum(&self, criteria: impl Fn(Int) -> bool) -> usize {
        (self.first..=self.last)
            .filter(|x| criteria(*x))
            .sum::<usize>()
    }
}

fn digits_repeating(value: Int) -> bool {
    let digits = 1 + value.ilog10();
    'inner: for size in 1..=digits >> 1 {
        let factor = 10usize.pow(size);
        let first = value % factor;
        if first == 0 || first.ilog10() != size - 1 {
            continue;
        }
        let mut x = value / factor;
        while x > 0 {
            let next = x % factor;
            if first != next {
                continue 'inner;
            }
            x /= factor;
        }
        return true;
    }
    false
}

/*
fn digits_repeating(x: Int) -> bool {
    let chars = x.to_string().chars().collect::<Vec<_>>();
    for size in 1..=chars.len() >> 1 {
        let mut chunks = chars.chunks(size);
        let Some(first) = chunks.next() else {
            continue;
        };
        if chunks.all(|chunk| chunk == first) {
            return true;
        }
    }
    false
}
 */

fn digits_repeat_twice(x: Int) -> bool {
    let digits = 1 + x.ilog10();
    if !digits.is_multiple_of(2) {
        return false;
    }
    let factor = 10usize.pow(digits >> 1);
    let left = x / factor;
    let right = x % factor;
    left == right
}

fn parse(input: &str) -> Result<Vec<Range>> {
    input.trim().split(',').map(str::parse).collect()
}

fn part1(ranges: &[Range]) -> Result<Int> {
    Ok(calculate(ranges, digits_repeat_twice))
}

fn part2(ranges: &[Range]) -> Result<Int> {
    Ok(calculate(ranges, digits_repeating))
}

fn calculate(ranges: &[Range], criteria: impl Fn(Int) -> bool) -> Int {
    ranges.iter().map(|x| x.id_sum(&criteria)).sum::<Int>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digit_repeat_twice_test() {
        assert!(digits_repeat_twice(11));
        assert!(digits_repeat_twice(22));
        assert!(!digits_repeat_twice(10));
        assert!(digits_repeat_twice(1010));
        assert!(digits_repeat_twice(1188511885));
        assert!(digits_repeat_twice(38593859));
    }

    #[test]
    fn digits_repeating_test() {
        assert!(digits_repeating(11));
        assert!(!digits_repeating(10));
        assert!(digits_repeating(1111111));
        assert!(digits_repeating(22));
        assert!(digits_repeating(999));
        assert!(digits_repeating(1010));
        assert!(digits_repeating(1188511885));
        assert!(digits_repeating(2121212121));
        assert!(digits_repeating(824824824));
        assert!(!digits_repeating(1001001));
    }

    #[test]
    fn case_2() -> Result<()> {
        let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";
        let ranges = parse(input)?;
        assert_eq!(part2(&ranges)?, 4174379265);
        Ok(())
    }
}
