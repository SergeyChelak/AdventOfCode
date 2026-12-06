use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 19: A Series of Tubes", parse, part1, part2)
}

type Matrix = Vec<Vec<char>>;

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

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
struct Location {
    row: usize,
    col: usize,
}

#[derive(Default, Hash)]
struct VisitKind {
    horizontal: bool,
    vertical: bool,
}

fn parse(input: &str) -> Result<Matrix> {
    let maze = input
        .lines()
        .map(|s| s.chars().collect::<Vec<char>>())
        .collect::<Matrix>();
    let width = maze.first().ok_or("empty maze")?.len();
    if maze.iter().any(|row| row.len() != width) {
        return Err("rows of different length".into());
    }
    Ok(maze)
}

fn input_location(maze: &Matrix) -> Result<Location> {
    let col = maze[0]
        .iter()
        .enumerate()
        .find(|(_, ch)| !ch.is_whitespace())
        .ok_or("input should be present at the top row")?
        .0;
    Ok(Location { row: 0, col })
}

fn get(maze: &Matrix, location: &Location) -> char {
    maze[location.row][location.col]
}

fn route(maze: &Matrix) -> Result<(String, usize)> {
    let mut loc = input_location(maze)?;
    let mut direction = Direction::from_char(get(maze, &loc)).ok_or("direction not determined")?;
    if direction == Direction::Any {
        return Err("invalid direction".into());
    }
    let mut prev_steps: HashMap<Location, VisitKind> = HashMap::new();
    let mut chars: Vec<char> = Vec::new();
    let mut steps = 0;
    loop {
        steps += 1;
        let ch = get(maze, &loc);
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
            if get(maze, adj).is_whitespace() {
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
        let next = match direction {
            Direction::Horizontal => {
                let block = |loc: &Location| {
                    if loc.col > 0 {
                        let next = Location {
                            col: loc.col - 1,
                            ..*loc
                        };
                        if is_allowed(&next) {
                            return Some(next);
                        }
                    }
                    if loc.col < maze[loc.row].len() - 1 {
                        let next = Location {
                            col: loc.col + 1,
                            ..*loc
                        };
                        if is_allowed(&next) {
                            return Some(next);
                        }
                    }
                    None
                };
                block(&loc)
            }
            Direction::Vertical => {
                let block = |loc: &Location| {
                    if loc.row > 0 {
                        let next = Location {
                            row: loc.row - 1,
                            ..*loc
                        };
                        if is_allowed(&next) {
                            return Some(next);
                        }
                    }
                    if loc.row < maze.len() - 1 {
                        let next = Location {
                            row: loc.row + 1,
                            ..*loc
                        };
                        if is_allowed(&next) {
                            return Some(next);
                        }
                    }
                    None
                };
                block(&loc)
            }
            _ => panic!("Unexpected direction"),
        };
        if let Some(next) = next {
            loc = next;
        } else {
            break;
        }
    }
    Ok((chars.into_iter().collect(), steps))
}

fn part1(maze: &Matrix) -> Result<String> {
    Ok(route(maze)?.0)
}

fn part2(maze: &Matrix) -> Result<usize> {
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
        +B-+  +--+     
        "#
        .split('\n')
        .map(|s| s.chars().collect::<Vec<char>>())
        .collect::<Matrix>();
        assert_eq!(part1(&maze)?, "ABCDEF");
        Ok(())
    }
}
