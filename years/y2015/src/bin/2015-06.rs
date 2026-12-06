use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 6: Probably a Fire Hazard", parse, part1, part2)
}

enum Command {
    TurnOn,
    TurnOff,
    Toggle,
}

impl Command {
    fn parse(s: &str) -> Result<Self> {
        if s.starts_with("turn on") {
            Ok(Self::TurnOn)
        } else if s.starts_with("turn off") {
            Ok(Self::TurnOff)
        } else if s.starts_with("toggle") {
            Ok(Self::Toggle)
        } else {
            Err(format!("unexpected command `{s}`").into())
        }
    }
}

struct Coordinate(usize, usize);

impl Coordinate {
    fn parse(s: &str) -> Result<Self> {
        let items: Vec<&str> = s.split(',').collect();
        let [x, y, ..] = items[..] else {
            return Err(format!("unknown coordinate `{s}`").into());
        };
        let x = x
            .parse::<usize>()
            .map_err(|_| format!("wrong x value `{x}`, expected usize"))?;
        let y = y
            .parse::<usize>()
            .map_err(|_| format!("wrong y value `{y}`, expected usize"))?;
        if x >= DIM || y >= DIM {
            return Err(format!("coordinate `{s}` is out of the grid").into());
        }
        Ok(Self(x, y))
    }
}

struct Instruction {
    command: Command,
    from: Coordinate,
    to: Coordinate,
}

impl Instruction {
    fn from_str(s: &str) -> Result<Self> {
        let tokens: Vec<&str> = s.split(' ').collect();
        if tokens.len() < 3 {
            return Err(format!("unknown instruction `{s}`").into());
        }
        let from_str = tokens[tokens.len() - 3];
        let to_str = tokens[tokens.len() - 1];
        Ok(Self {
            command: Command::parse(s)?,
            from: Coordinate::parse(from_str)?,
            to: Coordinate::parse(to_str)?,
        })
    }
}

type Matrix = Vec<Vec<i32>>;

const DIM: usize = 1000;

fn parse(input: &str) -> Result<Vec<Instruction>> {
    input.lines().map(Instruction::from_str).collect()
}

fn create_matrix() -> Matrix {
    vec![vec![0; DIM]; DIM]
}

fn get_lit_count(matrix: &Matrix) -> usize {
    matrix
        .iter()
        .map(|v| {
            v.iter()
                .map(|u| if *u > 0 { *u } else { 0 } as usize)
                .sum::<usize>()
        })
        .sum()
}

#[allow(clippy::needless_range_loop)]
fn part1(instructions: &[Instruction]) -> Result<usize> {
    let mut matrix = create_matrix();
    for cmd in instructions {
        let from = &cmd.from;
        let to = &cmd.to;
        for row in from.0..=to.0 {
            for col in from.1..=to.1 {
                matrix[row][col] = match &cmd.command {
                    Command::TurnOn => 1,
                    Command::TurnOff => 0,
                    Command::Toggle => 1 - matrix[row][col],
                };
            }
        }
    }
    Ok(get_lit_count(&matrix))
}

#[allow(clippy::needless_range_loop)]
fn part2(instructions: &[Instruction]) -> Result<usize> {
    let mut matrix = create_matrix();
    for cmd in instructions {
        let from = &cmd.from;
        let to = &cmd.to;
        for row in from.0..=to.0 {
            for col in from.1..=to.1 {
                matrix[row][col] += match &cmd.command {
                    Command::TurnOn => 1,
                    Command::TurnOff => -1,
                    Command::Toggle => 2,
                };
                matrix[row][col] = matrix[row][col].max(0);
            }
        }
    }
    Ok(get_lit_count(&matrix))
}
