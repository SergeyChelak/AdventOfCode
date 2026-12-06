use algo::{Direction, Point2d};
use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};

fn main() -> ExitCode {
    launcher::run("Day 7: Laboratories", parse, part1, part2)
}

type Int = usize;
type Point = Point2d<Int>;

struct Manifold {
    splitters: HashSet<Point>,
    start: Point,
    height: Int,
}

fn parse(input: &str) -> Result<Manifold> {
    let mut splitters = HashSet::new();
    let mut start = Point::zero();

    for (row, line) in input.lines().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let point = Point::new(col, row);
            match ch {
                'S' => {
                    start = point;
                }
                '^' => {
                    splitters.insert(point);
                }
                _ => {}
            }
        }
    }

    Ok(Manifold {
        splitters,
        start,
        height: input.lines().count(),
    })
}

fn part1(manifold: &Manifold) -> Result<usize> {
    let mut beams = HashSet::new();
    beams.insert(manifold.start);
    let mut row = 0usize;
    let mut splits = 0;
    while row < manifold.height {
        let mut next = HashSet::new();
        for beam in beams {
            let tmp = beam.moved_by(&Direction::Down);
            if manifold.splitters.contains(&tmp) {
                splits += 1;
                let left = tmp.moved_by(&Direction::Left);
                if !manifold.splitters.contains(&left) {
                    next.insert(left);
                }
                let right = tmp.moved_by(&Direction::Right);
                if !manifold.splitters.contains(&right) {
                    next.insert(right);
                }
            } else {
                next.insert(tmp);
            }
        }
        beams = next;
        row += 1;
    }
    Ok(splits)
}

fn part2(manifold: &Manifold) -> Result<usize> {
    fn dfs(
        current: Point,
        splitters: &HashSet<Point>,
        height: usize,
        memo: &mut HashMap<Point, usize>,
    ) -> usize {
        if let Some(value) = memo.get(&current) {
            return *value;
        }
        if current.y == height {
            return 1;
        }

        let tmp = current.moved_by(&Direction::Down);
        let value = if splitters.contains(&current) {
            let left = tmp.moved_by(&Direction::Left);
            let right = tmp.moved_by(&Direction::Right);
            dfs(left, splitters, height, memo) + dfs(right, splitters, height, memo)
        } else {
            dfs(tmp, splitters, height, memo)
        };

        memo.insert(current, value);
        value
    }

    Ok(dfs(
        manifold.start,
        &manifold.splitters,
        manifold.height,
        &mut HashMap::new(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 21);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 40);
        Ok(())
    }

    fn example() -> Result<Manifold> {
        let lines = [
            ".......S.......",
            "...............",
            ".......^.......",
            "...............",
            "......^.^......",
            "...............",
            ".....^.^.^.....",
            "...............",
            "....^.^...^....",
            "...............",
            "...^.^...^.^...",
            "...............",
            "..^...^.....^..",
            "...............",
            ".^.^.^.^.^...^.",
            "...............",
        ];
        parse(&lines.join("\n"))
    }
}
