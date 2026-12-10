use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 8: Word Pass", parse, part1, part2)
}

struct Parameters {
    seed: String,
    start: usize,
    length: usize,
}

impl TryFrom<&str> for Parameters {
    type Error = String;

    fn try_from(value: &str) -> std::prelude::v1::Result<Self, Self::Error> {
        let mut lines = value.lines();

        let seed = lines
            .next()
            .and_then(|s| s.trim().strip_prefix("Seed:"))
            .map(|s| s.trim())
            .ok_or("Missing seed string")?
            .to_string();
        let start = lines
            .next()
            .and_then(|s| s.trim().strip_prefix("Password start:"))
            .map(|s| s.trim())
            .ok_or("Missing start string")?
            .parse::<usize>()
            .map_err(|_| "Failed to parse start value")?;
        let length = lines
            .next()
            .and_then(|s| s.trim().strip_prefix("Password length:"))
            .map(|s| s.trim())
            .ok_or("Missing length string")?
            .parse::<usize>()
            .map_err(|_| "Failed to parse length value")?;

        Ok(Self {
            seed,
            start,
            length,
        })
    }
}

type Input = Parameters;
type Output = String;

fn parse(input: &str) -> Result<Input> {
    Ok(Parameters::try_from(input)?)
}

fn part1(input: &Input) -> Result<Output> {
    Ok(password(&input.seed, input.start, input.length))
}

fn part2(input: &Input) -> Result<Output> {
    Ok(password(
        &input.seed,
        input.start + 100000000000000,
        input.length,
    ))
}

fn password(seed: &str, start: usize, length: usize) -> String {
    let chars = seed.chars().collect::<Vec<_>>();
    (0..length).map(|i| get_char(&chars, i + start)).collect()
}

fn get_char(seed: &[char], index: usize) -> char {
    let len = seed.len();
    let mut position = index;

    while position > len {
        // N * (N + 1) >= q
        // (N - 1) * N / 2 <= q - 1
        // (2N - 1)^2 <= 8 * q - 7
        let q = position - len;
        let n = (8 * q - 7).isqrt().div_ceil(2);
        let k = q - n * (n - 1) / 2;
        position = 2 * n - k;
    }

    seed[position - 1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() {
        let input = make_test_input().unwrap();
        assert_eq!(part1(&input).unwrap(), "dceacbed");
    }

    #[test]
    fn example2() {
        let input = make_test_input().unwrap();
        assert_eq!(part2(&input).unwrap(), "edebcaac");
    }

    #[test]
    fn parse_input() {
        let input = make_test_input().unwrap();
        assert_eq!(input.seed, "abcde");
        assert_eq!(input.start, 60);
        assert_eq!(input.length, 8);
    }

    fn make_test_input() -> Result<Input> {
        let data = "Seed: abcde
            Password start: 60
            Password length: 8";
        parse(data)
    }
}
