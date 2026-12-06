use algo::hyper_point::HyperPoint;
use launcher::{ExitCode, Result};

use std::collections::{HashSet, VecDeque};

fn main() -> ExitCode {
    launcher::run("Day 18: Boiling Boulders", parse, part1, part2)
}

type Int = i32;
type Point = HyperPoint<Int>;

fn parse(data: &str) -> Result<Vec<Point>> {
    let cubes = data
        .lines()
        .map(|x| match Point::from_csv(x) {
            Ok(point) if point.dimension() == 3 => Ok(point),
            _ => Err(format!("unknown cube `{x}`")),
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if cubes.is_empty() {
        return Err("no cubes".into());
    }
    Ok(cubes)
}

fn part1(cubes: &[Point]) -> Result<usize> {
    let all_points = cubes.iter().cloned().collect::<HashSet<_>>();
    let mut surface = 0;
    for point in cubes.iter() {
        surface += 6 - deltas()
            .iter()
            .map(|delta| point.add(delta))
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

    let all_points = cubes.iter().cloned().collect::<HashSet<_>>();
    let start = Point::from(vec![min_x, min_y, min_z]);
    let mut seen = HashSet::new();
    seen.insert(start.clone());

    let mut queue = VecDeque::new();
    queue.push_back(start);

    let mut surface = 0usize;
    while let Some(point) = queue.pop_back() {
        deltas()
            .iter()
            .map(|delta| point.add(delta))
            .filter(|p| {
                // if point in allowed range
                (min_x..=max_x).contains(&p.0[0])
                    && (min_y..=max_y).contains(&p.0[1])
                    && (min_z..=max_z).contains(&p.0[2])
            })
            .for_each(|p| {
                if all_points.contains(&p) {
                    surface += 1;
                } else if seen.insert(p.clone()) {
                    queue.push_front(p);
                }
            });
    }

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
        Point::from(vec![1, 0, 0]),
        Point::from(vec![-1, 0, 0]),
        Point::from(vec![0, 1, 0]),
        Point::from(vec![0, -1, 0]),
        Point::from(vec![0, 0, 1]),
        Point::from(vec![0, 0, -1]),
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
