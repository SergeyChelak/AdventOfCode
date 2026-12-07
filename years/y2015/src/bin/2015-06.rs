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
            Err("unexpected command".into())
        }
    }
}

type Coordinate = Point2d<usize>;

fn coordinate(x: usize, y: usize) -> Result<Coordinate> {
    if x >= DIM || y >= DIM {
        return Err(format!("coordinate {x},{y} is out of the grid").into());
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
        let [from_x, from_y, to_x, to_y]: [usize; 4] = parsing::exact_numbers(s)?;
        Ok(Self {
            command: Command::parse(s)?,
            from: coordinate(from_x, from_y)?,
            to: coordinate(to_x, to_y)?,
        })
    }
}

type Lights = Grid<i32, usize>;

const DIM: usize = 1000;

fn parse(input: &str) -> Result<Vec<Instruction>> {
    Ok(parsing::lines_with(input, Instruction::from_str)?)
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
