use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 2: Dive!", parse, part1, part2)
}

type Int = isize;

struct Command {
    cmd_type: CommandType,
    amount: Int,
}

enum CommandType {
    Forward,
    Down,
    Up,
}

fn parse(input: &str) -> Result<Vec<Command>> {
    Ok(parsing::lines_with(input, Command::try_from)?)
}

fn part1(commands: &[Command]) -> Result<Int> {
    let mut depth: Int = 0;
    let mut horizontal: Int = 0;
    commands.iter().for_each(|cmd| match cmd.cmd_type {
        CommandType::Forward => horizontal += cmd.amount,
        CommandType::Down => depth += cmd.amount,
        CommandType::Up => depth -= cmd.amount,
    });
    Ok(depth * horizontal)
}

fn part2(commands: &[Command]) -> Result<Int> {
    let mut aim: Int = 0;
    let mut horizontal: Int = 0;
    let mut depth: Int = 0;
    commands.iter().for_each(|cmd| match cmd.cmd_type {
        CommandType::Forward => {
            horizontal += cmd.amount;
            depth += aim * cmd.amount;
        }
        CommandType::Down => aim += cmd.amount,
        CommandType::Up => aim -= cmd.amount,
    });
    Ok(depth * horizontal)
}

impl TryFrom<&str> for Command {
    type Error = launcher::Error;

    fn try_from(value: &str) -> Result<Self> {
        let (cmd_type, amount) = parsing::pair(value, ' ')?;
        let cmd_type = CommandType::try_from(cmd_type)?;
        let amount = parsing::value::<Int>(amount)?;
        Ok(Self { cmd_type, amount })
    }
}

impl TryFrom<&str> for CommandType {
    type Error = launcher::Error;

    fn try_from(value: &str) -> Result<Self> {
        match value {
            "forward" => Ok(Self::Forward),
            "up" => Ok(Self::Up),
            "down" => Ok(Self::Down),
            _ => Err(format!("Unknown direction {value}").into()),
        }
    }
}
