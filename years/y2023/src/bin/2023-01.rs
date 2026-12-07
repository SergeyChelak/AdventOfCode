use launcher::{ExitCode, Result};

use std::char::from_digit;

fn main() -> ExitCode {
    launcher::run("Day 1: Trebuchet?!", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<String>> {
    // a spelled digit is replaced at its byte position in a line taken as characters
    if !input.is_ascii() {
        return Err("the calibration document is not ASCII text".into());
    }
    Ok(input.lines().map(str::to_string).collect())
}

fn part1(lines: &[String]) -> Result<u32> {
    lines.iter().map(|x| get_digit(x)).sum()
}

fn part2(lines: &[String]) -> Result<u32> {
    lines.iter().map(|x| get_spelled_digit(x)).sum()
}

fn get_digit(s: &str) -> Result<u32> {
    let digits = s
        .chars()
        .filter_map(|c| c.to_digit(10))
        .collect::<Vec<u32>>();
    let (Some(first), Some(last)) = (digits.first(), digits.last()) else {
        return Err(format!("no digit in `{s}`").into());
    };
    Ok(first * 10 + last)
}

fn get_spelled_digit(s: &str) -> Result<u32> {
    let words = [
        "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
    ];
    let mut output = s.chars().collect::<Vec<char>>();
    for (digit, w) in words.iter().enumerate() {
        s.match_indices(w).map(|(idx, _)| idx).for_each(|pos| {
            let ch = from_digit((digit + 1) as u32, 10)
                .expect("Impossible value during converting to char");
            output[pos] = ch;
        });
    }
    let out = String::from_iter(output);
    get_digit(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex_2() -> Result<()> {
        let arr = [
            ("two1nine", 29),
            ("eightwothree", 83),
            ("abcone2threexyz", 13),
            ("xtwone3four", 24),
            ("4nineeightseven2", 42),
            ("zoneight234", 14),
            ("7pqrstsixteen", 76),
        ];
        for (inp, out) in arr {
            assert_eq!(get_spelled_digit(inp)?, out)
        }
        Ok(())
    }
}
