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

fn part2(_input: &Input) -> Result<Output> {
    Err("not solved yet".into())
}

fn password(seed: &str, start: usize, length: usize) -> String {
    assert!(seed.len() < 2 * start);

    let mut buffer = Vec::<char>::with_capacity(2 * start);
    buffer.extend(seed.chars());

    let mut counter = 0usize;
    while buffer.len() < start + length + 1 {
        for idx in (counter..2 * counter + 1).rev() {
            buffer.push(buffer[idx]);
        }
        counter += 1;
    }

    let start = start - 1;

    buffer[start..start + length].iter().collect::<String>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() {
        let pass = password("abcde", 60, 8);
        assert_eq!(pass, "dceacbed");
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
