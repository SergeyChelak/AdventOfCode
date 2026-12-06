use algo::{Grid, Point2d};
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

type Coordinate = Point2d<usize>;

fn parse_coordinate(s: &str) -> Result<Coordinate> {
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
    Ok(Coordinate::new(x, y))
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
            from: parse_coordinate(from_str)?,
            to: parse_coordinate(to_str)?,
        })
    }
}

type Lights = Grid<i32, usize>;

const DIM: usize = 1000;

fn parse(input: &str) -> Result<Vec<Instruction>> {
    input.lines().map(Instruction::from_str).collect()
}

fn create_lights() -> Result<Lights> {
    Ok(Grid::filled(DIM, DIM, 0)?)
}

fn get_lit_count(lights: &Lights) -> usize {
    lights
        .cells()
        .map(|u| if *u > 0 { *u } else { 0 } as usize)
        .sum()
}

fn part1(instructions: &[Instruction]) -> Result<usize> {
    let mut lights = create_lights()?;
    for cmd in instructions {
        let from = &cmd.from;
        let to = &cmd.to;
        for y in from.y..=to.y {
            for x in from.x..=to.x {
                let light = &mut lights[Coordinate::new(x, y)];
                *light = match &cmd.command {
                    Command::TurnOn => 1,
                    Command::TurnOff => 0,
                    Command::Toggle => 1 - *light,
                };
            }
        }
    }
    Ok(get_lit_count(&lights))
}

fn part2(instructions: &[Instruction]) -> Result<usize> {
    let mut lights = create_lights()?;
    for cmd in instructions {
        let from = &cmd.from;
        let to = &cmd.to;
        for y in from.y..=to.y {
            for x in from.x..=to.x {
                let light = &mut lights[Coordinate::new(x, y)];
                *light += match &cmd.command {
                    Command::TurnOn => 1,
                    Command::TurnOff => -1,
                    Command::Toggle => 2,
                };
                *light = (*light).max(0);
            }
        }
    }
    Ok(get_lit_count(&lights))
}
