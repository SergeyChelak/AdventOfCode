use algo::{Direction, Point2d, Vec2};
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 6: Guard Gallivant", parse, part1, part2)
}

type Position = Point2d<usize>;

struct Lab {
    map: Vec2<char>,
    start_position: Position,
}

fn parse(input: &str) -> Result<Lab> {
    let arr = input.lines().collect::<Vec<_>>();
    let mut map = Vec::with_capacity(arr.len());
    let mut start: Option<Position> = None;

    for (row, s) in arr.iter().enumerate() {
        let chars = s.chars().collect::<Vec<_>>();
        if let Some(col) = chars.iter().position(|x| *x == '^') {
            start = Some(Position::new(col, row));
        }
        map.push(chars);
    }
    if map.iter().any(|row| row.len() != map[0].len()) {
        return Err("lines of different length".into());
    }

    Ok(Lab {
        map,
        start_position: start.ok_or("initial position not found")?,
    })
}

fn part1(lab: &Lab) -> Result<usize> {
    let mut visited = HashSet::<Position>::new();
    let mut direction = Direction::Up;
    let mut position = lab.start_position;
    loop {
        visited.insert(position);
        let Some(next) = next_position(&lab.map, position, direction) else {
            break;
        };
        if lab.map[next.y][next.x] == '#' {
            direction = direction.turn_right();
            continue;
        }
        position = next;
    }
    Ok(visited.len())
}

fn part2(lab: &Lab) -> Result<usize> {
    let mut total = 0;
    let mut matrix = lab.map.clone();
    for row in 0..matrix.len() {
        for col in 0..matrix[row].len() {
            if matrix[row][col] != '.' {
                continue;
            }
            matrix[row][col] = '#';
            if is_stuck(&matrix, lab.start_position, Direction::Up) {
                total += 1;
            }
            matrix[row][col] = '.';
        }
    }
    Ok(total)
}

fn is_stuck(matrix: &[Vec<char>], mut position: Position, mut direction: Direction) -> bool {
    let mut visited = HashSet::<Visit>::new();
    loop {
        let visit = Visit {
            position,
            direction,
        };
        if visited.contains(&visit) {
            return true;
        }
        visited.insert(visit);
        let Some(next) = next_position(matrix, position, direction) else {
            return false;
        };
        if matrix[next.y][next.x] == '#' {
            direction = direction.turn_right();
            continue;
        }
        position = next;
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct Visit {
    position: Position,
    direction: Direction,
}

fn next_position(
    matrix: &[Vec<char>],
    position: Position,
    direction: Direction,
) -> Option<Position> {
    let result = position.safe_moved_by(&direction)?;
    if result.y < matrix.len() && result.x < matrix[position.y].len() {
        return Some(result);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let lab = example()?;
        assert_eq!(41, part1(&lab)?);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let lab = example()?;
        assert_eq!(6, part2(&lab)?);
        Ok(())
    }

    fn example() -> Result<Lab> {
        let lines = [
            "....#.....",
            ".........#",
            "..........",
            "..#.......",
            ".......#..",
            "..........",
            ".#..^.....",
            "........#.",
            "#.........",
            "......#...",
        ];
        parse(&lines.join("\n"))
    }
}
