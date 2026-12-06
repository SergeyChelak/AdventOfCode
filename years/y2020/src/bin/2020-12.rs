use algo::{Direction, Point2d};
use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 12: Rain Risk", parse, part1, part2)
}

type Int = isize;
type Position = Point2d<Int>;

enum Command {
    North,
    South,
    East,
    West,
    Left,
    Right,
    Forward,
}

struct Instruction {
    command: Command,
    param: Int,
}

impl Instruction {
    fn new(command: Command, param: Int) -> Self {
        Self { command, param }
    }
}

impl FromStr for Instruction {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown instruction `{value}`");
        let (cmd, param) = value.split_at_checked(1).ok_or_else(unknown)?;
        let param = param.parse::<Int>().map_err(|_| unknown())?;
        if matches!(cmd, "L" | "R") && param % 90 != 0 {
            return Err(format!("turn `{value}` is not a multiple of 90 degrees").into());
        }
        match cmd {
            "N" => Ok(Self::new(Command::North, param)),
            "S" => Ok(Self::new(Command::South, param)),
            "E" => Ok(Self::new(Command::East, param)),
            "W" => Ok(Self::new(Command::West, param)),
            "L" => Ok(Self::new(Command::Left, param)),
            "R" => Ok(Self::new(Command::Right, param)),
            "F" => Ok(Self::new(Command::Forward, param)),
            _ => Err(unknown().into()),
        }
    }
}

trait Navigation {
    fn movement(&mut self, instr: &Instruction);

    fn position(&self) -> Position;
}

struct SimpleNavigation {
    dir: Direction,
    pos: Position,
}

impl Navigation for SimpleNavigation {
    fn movement(&mut self, instr: &Instruction) {
        let value = instr.param;
        match instr.command {
            Command::North => self.pos.y -= value,
            Command::South => self.pos.y += value,
            Command::East => self.pos.x += value,
            Command::West => self.pos.x -= value,
            Command::Left => self.rotate_direction(|dir| dir.turn_left(), value),
            Command::Right => self.rotate_direction(|dir| dir.turn_right(), value),
            Command::Forward => self.move_in_direction(value),
        }
    }

    fn position(&self) -> Position {
        self.pos
    }
}

impl SimpleNavigation {
    fn new() -> Self {
        Self {
            dir: Direction::Right,
            pos: Position::zero(),
        }
    }

    fn rotate_direction(&mut self, modifier: impl Fn(&Direction) -> Direction, value: Int) {
        self.dir = rotate(self.dir, modifier, value);
    }

    fn move_in_direction(&mut self, value: Int) {
        match self.dir {
            Direction::Up => self.pos.y -= value,
            Direction::Down => self.pos.y += value,
            Direction::Left => self.pos.x -= value,
            Direction::Right => self.pos.x += value,
        }
    }
}

struct WaypointNavigation {
    pos: Position,
    waypoint: Position,
}

impl Navigation for WaypointNavigation {
    fn movement(&mut self, instr: &Instruction) {
        let value = instr.param;
        match instr.command {
            Command::North => self.waypoint.y -= value,
            Command::South => self.waypoint.y += value,
            Command::East => self.waypoint.x += value,
            Command::West => self.waypoint.x -= value,
            Command::Left => self.rotate_waypoint(rotate_left, value),
            Command::Right => self.rotate_waypoint(rotate_right, value),
            Command::Forward => {
                self.pos.x += value * self.waypoint.x;
                self.pos.y += value * self.waypoint.y;
            }
        }
    }

    fn position(&self) -> Position {
        self.pos
    }
}

impl WaypointNavigation {
    fn new() -> Self {
        Self {
            pos: Position::zero(),
            waypoint: Position::new(10, -1),
        }
    }

    fn rotate_waypoint(&mut self, modifier: impl Fn(&Position) -> Position, value: Int) {
        self.waypoint = rotate(self.waypoint, modifier, value);
    }
}

fn rotate<T>(initial: T, modifier: impl Fn(&T) -> T, value: Int) -> T {
    assert!(value % 90 == 0);
    let value = value % 360;
    let mut output = initial;
    for _ in 0..(value / 90) {
        output = modifier(&output);
    }
    output
}

fn rotate_right(position: &Position) -> Position {
    Position::new(-position.y, position.x)
}

fn rotate_left(position: &Position) -> Position {
    Position::new(position.y, -position.x)
}

fn manhattan_distance(position: &Position) -> Int {
    position.x.abs() + position.y.abs()
}

fn parse(input: &str) -> Result<Vec<Instruction>> {
    input.lines().map(str::parse).collect()
}

fn distance(instructions: &[Instruction], mut navigation: impl Navigation) -> Int {
    instructions
        .iter()
        .for_each(|instr| navigation.movement(instr));
    manhattan_distance(&navigation.position())
}

fn part1(instructions: &[Instruction]) -> Result<Int> {
    Ok(distance(instructions, SimpleNavigation::new()))
}

fn part2(instructions: &[Instruction]) -> Result<Int> {
    Ok(distance(instructions, WaypointNavigation::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case2() -> Result<()> {
        let lines = ["F10", "N3", "F7", "R90", "F11"];
        let instructions = parse(&lines.join("\n"))?;
        assert_eq!(part2(&instructions)?, 286);
        Ok(())
    }
}
