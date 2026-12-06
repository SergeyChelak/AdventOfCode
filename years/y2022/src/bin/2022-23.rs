use algo::{Direction, Point2d, bounds};
use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};

fn main() -> ExitCode {
    launcher::run("Day 23: Unstable Diffusion", parse, part1, part2)
}

type Int = i32;
type Point = Point2d<Int>;

fn parse(data: &str) -> Result<HashSet<Point>> {
    let elves = data
        .lines()
        .enumerate()
        .flat_map(|(row, s)| {
            s.trim()
                .chars()
                .enumerate()
                .filter(|(_, ch)| *ch == '#')
                .map(|(col, _)| Point::new(col as Int, row as Int))
                .collect::<HashSet<_>>()
        })
        .collect::<HashSet<_>>();
    Ok(elves)
}

fn part1(elves: &HashSet<Point>) -> Result<usize> {
    let mut positions = elves.clone();
    for step in 0..10 {
        let len_before = positions.len();
        let Some(p) = simulate_step(&positions, step) else {
            break;
        };
        positions = p;
        assert_eq!(len_before, positions.len(), "failed at step {step}");
    }
    calc_free_space(&positions).ok_or("no elves".into())
}

fn part2(elves: &HashSet<Point>) -> Result<usize> {
    let mut positions = elves.clone();
    for step in 0.. {
        let len_before = positions.len();
        let Some(p) = simulate_step(&positions, step) else {
            return Ok(step + 1);
        };
        positions = p;
        assert_eq!(len_before, positions.len(), "failed at step {step}");
    }
    Err("the elves never stop moving".into())
}

fn simulate_step(positions: &HashSet<Point>, step: usize) -> Option<HashSet<Point>> {
    let rules = [
        // If there is no Elf in the N, NE, or NW adjacent positions, the Elf proposes moving north one step.
        (
            [
                vec![Direction::Up],
                vec![Direction::Up, Direction::Right],
                vec![Direction::Up, Direction::Left],
            ],
            Direction::Up,
        ),
        // If there is no Elf in the S, SE, or SW adjacent positions, the Elf proposes moving south one step.
        (
            [
                vec![Direction::Down],
                vec![Direction::Down, Direction::Right],
                vec![Direction::Down, Direction::Left],
            ],
            Direction::Down,
        ),
        // If there is no Elf in the W, NW, or SW adjacent positions, the Elf proposes moving west one step.
        (
            [
                vec![Direction::Left],
                vec![Direction::Left, Direction::Up],
                vec![Direction::Left, Direction::Down],
            ],
            Direction::Left,
        ),
        // If there is no Elf in the E, NE, or SE adjacent positions, the Elf proposes moving east one step.
        (
            [
                vec![Direction::Right],
                vec![Direction::Right, Direction::Up],
                vec![Direction::Right, Direction::Down],
            ],
            Direction::Right,
        ),
    ];

    let mut attempt = HashMap::<Point, Point>::new();
    let mut point_count = HashMap::<Point, usize>::new();

    let mut result = HashSet::new();

    for p in positions.iter() {
        let all_empty = |directions: &[Vec<Direction>]| -> bool {
            directions
                .iter()
                .map(|directions| p.moved_with_dirs(directions))
                .all(|point| !positions.contains(&point))
        };
        // check if all empty
        let mut destination: Option<Point> = None;
        if !all_empty(&Direction::circular_directions()) {
            for rule_id in 0..rules.len() {
                let index = (rule_id + step) % rules.len();
                let (adj, dir) = &rules[index];
                if all_empty(adj) {
                    destination = Some(p.moved_by(dir));
                    break;
                }
            }
        }
        if let Some(d) = destination {
            *point_count.entry(d).or_insert(0) += 1;
            attempt.insert(*p, d);
        } else {
            result.insert(*p);
        }
    }

    if attempt.is_empty() {
        return None;
    }

    for (from, to) in attempt.into_iter() {
        if *point_count.get(&to).expect("missing mapping") == 1 {
            result.insert(to);
        } else {
            result.insert(from);
        }
    }

    Some(result)
}

fn calc_free_space(input: &HashSet<Point>) -> Option<usize> {
    let bounds = bounds(&input.iter().cloned().collect::<Vec<_>>())?;
    let square =
        (1 + bounds.high.x.abs_diff(bounds.low.x)) * (1 + bounds.high.y.abs_diff(bounds.low.y));
    Some(square as usize - input.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 110);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 20);
        Ok(())
    }

    #[rustfmt::skip]
    fn example() -> Result<HashSet<Point>> {
        parse(&[
            "..............",
            "..............",
            ".......#......",
            ".....###.#....",
            "...#...#.#....",
            "....#...##....",
            "...#.###......",
            "...##.#.##....",
            "....#..#......",
            "..............",
            "..............",
            "..............",
        ].join("\n"))
    }
}
