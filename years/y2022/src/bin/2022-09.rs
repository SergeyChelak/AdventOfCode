use algo::{Direction, Point2d};
use launcher::{ExitCode, Result};

use std::collections::HashSet;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 9: Rope Bridge", parse, part1, part2)
}

type Int = i32;
type Point = Point2d<Int>;

#[derive(Debug, Clone)]
struct Movement {
    dir: Direction,
    count: usize,
}

impl FromStr for Movement {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown movement `{value}`");
        let (dir, steps) = value.split_once(' ').ok_or_else(unknown)?;
        let dir = match dir {
            "D" => Direction::Down,
            "U" => Direction::Up,
            "R" => Direction::Right,
            "L" => Direction::Left,
            _ => return Err(unknown().into()),
        };

        let count = steps.parse::<usize>().map_err(|_| unknown())?;

        Ok(Self { dir, count })
    }
}

fn parse(input: &str) -> Result<Vec<Movement>> {
    input.lines().map(str::parse).collect()
}

fn simulate(movements: &[Movement], knots: usize) -> usize {
    assert!(knots > 1);
    let mut visited = HashSet::<Point>::new();
    visited.insert(Point::zero());
    let mut rope = vec![Point::zero(); knots];
    for movement in movements.iter() {
        for _ in 0..movement.count {
            rope[0] = rope[0].moved_by(&movement.dir);
            for i in 1..knots {
                rope[i] = next_tail_position(&rope[i - 1], &rope[i]);
            }
            visited.insert(rope[knots - 1]);
        }
    }
    visited.len()
}

fn part1(movements: &[Movement]) -> Result<usize> {
    Ok(simulate(movements, 2))
}

fn part2(movements: &[Movement]) -> Result<usize> {
    Ok(simulate(movements, 10))
}

fn next_tail_position(head: &Point, t: &Point) -> Point {
    let mut tail = *t;
    let dx = head.x - tail.x;
    let dy = head.y - tail.y;

    // If the knot is further than 1 step in any direction
    if dx.abs() > 1 || dy.abs() > 1 {
        // Use signum to move 1 step (-1, 0, or 1) in the direction of the leader
        tail.x += dx.signum();
        tail.y += dy.signum();
    }

    tail
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let movements = example()?;
        assert_eq!(part1(&movements)?, 13);
        assert_eq!(part2(&movements)?, 1);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let input = ["R 5", "U 8", "L 8", "D 3", "R 17", "D 10", "L 25", "U 20"];
        let movements = parse(&input.join("\n"))?;
        assert_eq!(part2(&movements)?, 36);
        Ok(())
    }

    fn example() -> Result<Vec<Movement>> {
        let input = ["R 4", "U 4", "L 3", "D 1", "R 4", "D 1", "L 5", "R 2"];
        parse(&input.join("\n"))
    }
}
