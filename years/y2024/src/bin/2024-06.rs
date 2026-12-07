use algo::{Direction, Grid, Point2d};
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 6: Guard Gallivant", parse, part1, part2)
}

type Position = Point2d<usize>;

type Map = Grid<char, usize>;

struct Lab {
    map: Map,
    start_position: Position,
}

fn parse(input: &str) -> Result<Lab> {
    let map: Map = input.parse()?;
    let start_position = map
        .position(|tile| *tile == '^')
        .ok_or("initial position not found")?;
    Ok(Lab {
        map,
        start_position,
    })
}

fn part1(lab: &Lab) -> Result<usize> {
    let mut visited = HashSet::<Position>::new();
    let mut direction = Direction::Up;
    let mut position = lab.start_position;
    loop {
        visited.insert(position);
        let Some((next, tile)) = lab.map.neighbor(position, direction) else {
            break;
        };
        if *tile == '#' {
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
    for point in matrix.points() {
        if matrix[point] != '.' {
            continue;
        }
        matrix[point] = '#';
        if is_stuck(&matrix, lab.start_position, Direction::Up) {
            total += 1;
        }
        matrix[point] = '.';
    }
    Ok(total)
}

fn is_stuck(matrix: &Map, mut position: Position, mut direction: Direction) -> bool {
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
        let Some((next, tile)) = matrix.neighbor(position, direction) else {
            return false;
        };
        if *tile == '#' {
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
