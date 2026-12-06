use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("${TITLE}", parse, part1, part2)
}

type Input = Vec<String>;

fn parse(input: &str) -> Result<Input> {
    Ok(input.lines().map(str::to_string).collect())
}

fn part1(_input: &[String]) -> Result<usize> {
    Err("not solved yet".into())
}

fn part2(_input: &[String]) -> Result<usize> {
    Err("not solved yet".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    fn example() -> Result<()> {
        let input = parse(EXAMPLE)?;
        assert_eq!(part1(&input)?, 0);
        assert_eq!(part2(&input)?, 0);
        Ok(())
    }
}
