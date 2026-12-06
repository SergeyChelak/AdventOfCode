use algo::{Grid, Point2d};
use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 19: A Series of Tubes", parse, part1, part2)
}

type Diagram = Grid<char, usize>;

#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
enum Direction {
    Vertical,
    Horizontal,
    Any,
}

impl Direction {
    fn from_char(ch: char) -> Option<Self> {
        match ch {
            '-' => Some(Self::Horizontal),
            '|' => Some(Self::Vertical),
            '+' => Some(Self::Any),
            _ => None,
        }
    }

    fn invert(&self) -> Self {
        match self {
            Self::Horizontal => Self::Vertical,
            Self::Vertical => Self::Horizontal,
            _ => Self::Any,
        }
    }
}

type Location = Point2d<usize>;

#[derive(Default, Hash)]
struct VisitKind {
    horizontal: bool,
    vertical: bool,
}

fn parse(input: &str) -> Result<Diagram> {
    Ok(input.parse()?)
}

fn input_location(maze: &Diagram) -> Result<Location> {
    let col = maze
        .row(0)
        .and_then(|top_row| top_row.iter().position(|ch| !ch.is_whitespace()))
        .ok_or("input should be present at the top row")?;
    Ok(Location::new(col, 0))
}

fn route(maze: &Diagram) -> Result<(String, usize)> {
    let mut loc = input_location(maze)?;
    let mut direction = Direction::from_char(maze[loc]).ok_or("direction not determined")?;
    if direction == Direction::Any {
        return Err("invalid direction".into());
    }
    let mut prev_steps: HashMap<Location, VisitKind> = HashMap::new();
    let mut chars: Vec<char> = Vec::new();
    let mut steps = 0;
    loop {
        steps += 1;
        let ch = maze[loc];
        assert!(!ch.is_whitespace());
        if ch.is_alphabetic() {
            chars.push(ch);
        }
        let mut step_direction = direction;
        if ch == '+' {
            direction = direction.invert();
            step_direction = Direction::Any;
        }
        let kind = prev_steps.entry(loc).or_default();
        match step_direction {
            Direction::Horizontal => kind.horizontal = true,
            Direction::Vertical => kind.vertical = true,
            _ => {
                kind.horizontal = true;
                kind.vertical = true;
            }
        }
        let is_allowed = |adj: &Location| {
            if maze[*adj].is_whitespace() {
                return false;
            }
            if let Some(step_kind) = prev_steps.get(adj) {
                match step_direction {
                    Direction::Horizontal => !step_kind.horizontal,
                    Direction::Vertical => !step_kind.vertical,
                    _ => false,
                }
            } else {
                true
            }
        };
        let sides = match direction {
            Direction::Horizontal => [algo::Direction::Left, algo::Direction::Right],
            Direction::Vertical => [algo::Direction::Up, algo::Direction::Down],
            _ => panic!("Unexpected direction"),
        };
        let next = sides
            .into_iter()
            .filter_map(|side| maze.neighbor(loc, side))
            .map(|(adj, _)| adj)
            .find(is_allowed);
        if let Some(next) = next {
            loc = next;
        } else {
            break;
        }
    }
    Ok((chars.into_iter().collect(), steps))
}

fn part1(maze: &Diagram) -> Result<String> {
    Ok(route(maze)?.0)
}

fn part2(maze: &Diagram) -> Result<usize> {
    Ok(route(maze)?.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        let maze = r#"        |          
        |  +--+    
        A  |  C    
    F---|----E|--+ 
        |  |  |  D 
        +B-+  +--+ "#
            .parse::<Diagram>()?;
        assert_eq!(part1(&maze)?, "ABCDEF");
        Ok(())
    }
}
