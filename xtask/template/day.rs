use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("${TITLE}", parse, part1, part2)
}

type Input = Vec<String>;
type Output = usize;

fn parse(input: &str) -> Result<Input> {
    Ok(input.lines().map(str::to_string).collect())
}

fn part1(_input: &Input) -> Result<Output> {
    Err("not solved yet".into())
}

fn part2(_input: &Input) -> Result<Output> {
    Err("not solved yet".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() -> Result<()> {
        Ok(())
    }

    fn make_test_input() -> Result<Input> {
        todo!()
    }
}
