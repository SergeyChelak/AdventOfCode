use algo::{Direction, Point2d, Vec2};
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 9: Smoke Basin", parse, part1, part2)
}

type Int = u32;
type Point = Point2d<usize>;

fn parse(input: &str) -> Result<Vec2<Int>> {
    input
        .lines()
        .map(|row| {
            row.chars()
                .map(|ch| {
                    ch.to_digit(10)
                        .ok_or_else(|| format!("input must contain digits only: `{row}`").into())
                })
                .collect::<Result<Vec<_>>>()
        })
        .collect()
}

fn part1(heightmap: &Vec2<Int>) -> Result<Int> {
    let mut acc = 0;
    for (row, arr) in heightmap.iter().enumerate() {
        for (col, val) in arr.iter().enumerate() {
            let pos = Point::new(col, row);
            let low_point = Direction::all()
                .iter()
                .filter_map(|dir| pos.safe_moved_by(dir))
                .filter_map(|adj| heightmap.get(adj.y).and_then(|r| r.get(adj.x)))
                .all(|adj| adj > val);
            if low_point {
                acc += 1 + val;
            }
        }
    }
    Ok(acc)
}

fn part2(heightmap: &Vec2<Int>) -> Result<usize> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for (row, arr) in heightmap.iter().enumerate() {
        for (col, val) in arr.iter().enumerate() {
            if *val == 9 {
                continue;
            }
            let start = Point::new(col, row);
            if seen.contains(&start) {
                continue;
            }
            let size = search(heightmap, start, &mut seen);
            result.push(size);
        }
    }
    result.sort();
    Ok(result.iter().rev().take(3).product::<usize>())
}

fn search(matrix: &Vec2<Int>, start: Point, seen: &mut HashSet<Point>) -> usize {
    let mut size = 0;
    let mut coordinates = vec![start];

    while let Some(p) = coordinates.pop() {
        if seen.contains(&p) {
            continue;
        }
        seen.insert(p);
        let mut adjacent = Direction::all()
            .iter()
            .filter_map(|dir| p.safe_moved_by(dir))
            .filter(|adj| !seen.contains(adj))
            .filter(|adj| {
                let Some(adj_val) = matrix.get(adj.y).and_then(|r| r.get(adj.x)) else {
                    return false;
                };
                *adj_val != 9
            })
            .collect::<Vec<_>>();
        coordinates.append(&mut adjacent);
        size += 1;
    }
    size
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 15);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 1134);
        Ok(())
    }

    fn example() -> Result<Vec2<Int>> {
        let input = [
            "2199943210",
            "3987894921",
            "9856789892",
            "8767896789",
            "9899965678",
        ];
        parse(&input.join("\n"))
    }
}
