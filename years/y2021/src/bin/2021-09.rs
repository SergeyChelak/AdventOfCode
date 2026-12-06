use algo::{Grid, Point2d};
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 9: Smoke Basin", parse, part1, part2)
}

type Int = u32;
type Point = Point2d<usize>;
type HeightMap = Grid<Int, usize>;

fn parse(input: &str) -> Result<HeightMap> {
    input.parse::<Grid<char, usize>>()?.try_map(|ch| {
        ch.to_digit(10)
            .ok_or_else(|| format!("input must contain digits only: `{ch}`").into())
    })
}

fn part1(heightmap: &HeightMap) -> Result<Int> {
    Ok(heightmap
        .iter()
        .filter(|(pos, val)| heightmap.neighbors(*pos).all(|(_, adj)| adj > *val))
        .map(|(_, val)| 1 + val)
        .sum())
}

fn part2(heightmap: &HeightMap) -> Result<usize> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for (start, val) in heightmap.iter() {
        if *val == 9 || seen.contains(&start) {
            continue;
        }
        let size = search(heightmap, start, &mut seen);
        result.push(size);
    }
    result.sort();
    Ok(result.iter().rev().take(3).product::<usize>())
}

fn search(heightmap: &HeightMap, start: Point, seen: &mut HashSet<Point>) -> usize {
    let mut size = 0;
    let mut coordinates = vec![start];

    while let Some(p) = coordinates.pop() {
        if seen.contains(&p) {
            continue;
        }
        seen.insert(p);
        let adjacent = heightmap
            .neighbors(p)
            .filter(|(adj, val)| **val != 9 && !seen.contains(adj))
            .map(|(adj, _)| adj);
        coordinates.extend(adjacent);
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

    fn example() -> Result<HeightMap> {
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
