use algo::{Direction, Point2d, Vec2};
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 11: Dumbo Octopus", parse, part1, part2)
}

type Int = u32;

fn parse(input: &str) -> Result<Vec2<Int>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|ch| {
                    ch.to_digit(10)
                        .ok_or_else(|| format!("input must be digits only: `{line}`").into())
                })
                .collect::<Result<Vec<_>>>()
        })
        .collect()
}

fn part1(energy_levels: &Vec2<Int>) -> Result<usize> {
    let mut matrix = energy_levels.clone();
    let mut acc = 0;
    for _ in 0..100 {
        acc += simulate(&mut matrix);
    }
    Ok(acc)
}

fn part2(energy_levels: &Vec2<Int>) -> Result<usize> {
    let mut matrix = energy_levels.clone();
    for step in 1..usize::MAX {
        let flashes = simulate(&mut matrix);
        if flashes == 100 {
            return Ok(step);
        }
    }
    Err("the octopuses never flash simultaneously".into())
}

type Point = Point2d<usize>;

fn simulate(input: &mut Vec2<Int>) -> usize {
    let mut flashes = HashSet::new();

    for (r, row) in input.iter_mut().enumerate() {
        for (c, val) in row.iter_mut().enumerate() {
            *val += 1;
            if *val > 9 {
                let point = Point::new(c, r);
                flashes.insert(point);
            }
        }
    }

    let mut seen = HashSet::new();
    while !flashes.is_empty() {
        let mut new_flashes = HashSet::new();
        for p in flashes.into_iter() {
            if seen.contains(&p) {
                continue;
            }
            Direction::circular_directions()
                .iter()
                .filter_map(|dirs| p.safe_moved_with_dirs(dirs))
                .for_each(|adj| {
                    if input.get(adj.y).and_then(|row| row.get(adj.x)).is_none() {
                        return;
                    }
                    input[adj.y][adj.x] += 1;
                    if input[adj.y][adj.x] > 9 {
                        new_flashes.insert(adj);
                    }
                });
            seen.insert(p);
        }
        flashes = new_flashes;
    }
    for p in seen.iter() {
        input[p.y][p.x] = 0;
    }
    seen.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 1656);
        Ok(())
    }

    fn example() -> Result<Vec2<Int>> {
        let lines = [
            "5483143223",
            "2745854711",
            "5264556173",
            "6141336146",
            "6357385478",
            "4167524645",
            "2176841721",
            "6882881134",
            "4846848554",
            "5283751526",
        ];
        parse(&lines.join("\n"))
    }
}
