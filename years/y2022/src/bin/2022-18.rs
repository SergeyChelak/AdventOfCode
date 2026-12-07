use algo::{HyperPoint, search};
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 18: Boiling Boulders", parse, part1, part2)
}

type Int = i32;
type Point = HyperPoint<Int, 3>;

fn parse(data: &str) -> Result<Vec<Point>> {
    let cubes: Vec<Point> = parsing::lines(data)?;
    if cubes.is_empty() {
        return Err("no cubes".into());
    }
    Ok(cubes)
}

fn part1(cubes: &[Point]) -> Result<usize> {
    let all_points = cubes.iter().copied().collect::<HashSet<_>>();
    let mut surface = 0;
    for point in cubes.iter() {
        surface += 6 - deltas()
            .iter()
            .map(|delta| *point + *delta)
            .filter(|p| all_points.contains(p))
            .count();
    }
    Ok(surface)
}

fn part2(cubes: &[Point]) -> Result<usize> {
    let (min_x, max_x) = (
        get_min(cubes, |p| p.0[0]) - 1,
        get_max(cubes, |p| p.0[0]) + 1,
    );
    let (min_y, max_y) = (
        get_min(cubes, |p| p.0[1]) - 1,
        get_max(cubes, |p| p.0[1]) + 1,
    );
    let (min_z, max_z) = (
        get_min(cubes, |p| p.0[2]) - 1,
        get_max(cubes, |p| p.0[2]) + 1,
    );

    let all_points = cubes.iter().copied().collect::<HashSet<_>>();
    let start = HyperPoint([min_x, min_y, min_z]);
    let steam = search::reachable([start], |point| {
        let adjacent = deltas().map(|delta| *point + delta);
        adjacent.into_iter().filter(|p| {
            let in_range = (min_x..=max_x).contains(&p.0[0])
                && (min_y..=max_y).contains(&p.0[1])
                && (min_z..=max_z).contains(&p.0[2]);
            in_range && !all_points.contains(p)
        })
    });

    let surface = steam
        .map(|(point, _)| {
            deltas()
                .iter()
                .map(|delta| point + *delta)
                .filter(|p| all_points.contains(p))
                .count()
        })
        .sum();

    Ok(surface)
}

fn get_min(input: &[Point], transform: impl Fn(&Point) -> Int) -> Int {
    input.iter().map(transform).min().unwrap()
}

fn get_max(input: &[Point], transform: impl Fn(&Point) -> Int) -> Int {
    input.iter().map(transform).max().unwrap()
}

fn deltas() -> [Point; 6] {
    [
        HyperPoint([1, 0, 0]),
        HyperPoint([-1, 0, 0]),
        HyperPoint([0, 1, 0]),
        HyperPoint([0, -1, 0]),
        HyperPoint([0, 0, 1]),
        HyperPoint([0, 0, -1]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 64);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 58);
        Ok(())
    }

    fn example() -> Result<Vec<Point>> {
        let lines = [
            "2,2,2", "1,2,2", "3,2,2", "2,1,2", "2,3,2", "2,2,1", "2,2,3", "2,2,4", "2,2,6",
            "1,2,5", "3,2,5", "2,1,5", "2,3,5",
        ];
        parse(&lines.join("\n"))
    }
}
