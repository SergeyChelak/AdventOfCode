use algo::{Point2d, gcd};
use launcher::{ExitCode, Result};

use std::cmp::Ordering;
use std::collections::HashSet;
use std::f64::consts::PI;

fn main() -> ExitCode {
    launcher::run("Day 10: Monitoring Station", parse, part1, part2)
}

const MAP_ASTEROID: char = '#';

type Int = isize;
type Point = Point2d<Int>;

fn parse(input: &str) -> Result<HashSet<Point>> {
    let points = input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, ch)| *ch == MAP_ASTEROID)
                .map(|(col, _)| Point::new(col as Int, row as Int))
                .collect::<HashSet<_>>()
        })
        .collect();
    Ok(points)
}

fn monitoring_location(points: &HashSet<Point>) -> (Point, usize) {
    let mut result = (Point::zero(), 0);
    for first in points.iter() {
        let mut slope = HashSet::<(Int, Int)>::new();
        for second in points.iter() {
            let dx = second.x - first.x;
            let dy = second.y - first.y;
            if dx == 0 && dy == 0 {
                continue;
            }
            let divider = gcd(dx.abs_diff(0), dy.abs_diff(0)) as Int;
            let dx = dx / divider;
            let dy = dy / divider;
            slope.insert((dx, dy));
        }
        let count = slope.len();
        if count > result.1 {
            result.1 = count;
            result.0 = *first;
        }
    }
    result
}

fn points_by_angle(points: &HashSet<Point>, center: &Point) -> Vec<(f64, Point)> {
    let dist = |a: &Point, b: &Point| -> usize {
        let dx = a.x.abs_diff(b.x);
        let dy = a.y.abs_diff(b.y);
        dx * dx + dy * dy
    };
    let get_angle = |p: &Point| -> f64 {
        let dx = (p.x - center.x) as f64;
        let dy = (p.y - center.y) as f64;
        dy.atan2(dx)
    };
    let base = Point::new(center.x, center.y - 1);
    let base_angle = get_angle(&base);
    let mut arr = points
        .iter()
        .filter(|p| *p != center)
        .map(|p| {
            let angle = (2.0 * PI + get_angle(p) - base_angle) % (2.0 * PI);
            (angle, *p)
        })
        .collect::<Vec<_>>();
    arr.sort_by(|a, b| {
        if a.0 < b.0 {
            return Ordering::Less;
        }
        if a.0 > b.0 {
            return Ordering::Greater;
        }
        dist(&base, &a.1).cmp(&dist(&base, &b.1))
    });
    arr
}

fn part1(points: &HashSet<Point>) -> Result<usize> {
    Ok(monitoring_location(points).1)
}

fn part2(points: &HashSet<Point>) -> Result<Int> {
    let center = monitoring_location(points).0;
    let ordered_points = points_by_angle(points, &center);
    let count = ordered_points.len();
    let mut vaporized = Vec::<Point>::new();
    let mut visited: HashSet<usize> = HashSet::new();
    'main: while visited.len() < count {
        let mut prev = f64::MIN;
        for (i, (angle, point)) in ordered_points.iter().enumerate() {
            if visited.contains(&i) {
                continue;
            }
            if *angle > prev {
                prev = *angle;
                visited.insert(i);
                vaporized.push(*point);
            }
            if vaporized.len() == 200 {
                break 'main;
            }
        }
    }
    vaporized
        .get(199)
        .map(|p| p.x * 100 + p.y)
        .ok_or("less than 200 asteroids are vaporized".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        #[rustfmt::skip]
        let lines = [
            ".#..#",
            ".....",
            "#####",
            "....#",
            "...##",

        ];
        let points = parse(&lines.join("\n"))?;
        assert_eq!(part1(&points)?, 8);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        #[rustfmt::skip]
        let lines = [
            "......#.#.",
            "#..#.#....",
            "..#######.",
            ".#.#.###..",
            ".#..#.....",
            "..#....#.#",
            "#..#....#.",
            ".##.#..###",
            "##...#..#.",
            ".#....####",
        ];
        let points = parse(&lines.join("\n"))?;
        assert_eq!(part1(&points)?, 33);
        Ok(())
    }

    #[test]
    fn case_3() -> Result<()> {
        #[rustfmt::skip]
        let lines = [
            "#.#...#.#.",
            ".###....#.",
            ".#....#...",
            "##.#.#.#.#",
            "....#.#.#.",
            ".##..###.#",
            "..#...##..",
            "..##....##",
            "......#...",
            ".####.###.",
        ];
        let points = parse(&lines.join("\n"))?;
        assert_eq!(part1(&points)?, 35);
        Ok(())
    }

    #[test]
    fn case_5() -> Result<()> {
        let points = large_example()?;
        assert_eq!(part1(&points)?, 210);
        Ok(())
    }

    #[test]
    fn case_5_2() -> Result<()> {
        let points = large_example()?;
        assert_eq!(part2(&points)?, 802);
        Ok(())
    }

    fn large_example() -> Result<HashSet<Point>> {
        #[rustfmt::skip]
        let lines = [
            ".#..##.###...#######",
            "##.############..##.",
            ".#.######.########.#",
            ".###.#######.####.#.",
            "#####.##.#.##.###.##",
            "..#####..#.#########",
            "####################",
            "#.####....###.#.#.##",
            "##.#################",
            "#####.##.###..####..",
            "..######..##.#######",
            "####.##.####...##..#",
            ".#####..#.######.###",
            "##...#.##########...",
            "#.##########.#######",
            ".####.#.###.###.#.##",
            "....##.##.###..#####",
            ".#.#.###########.###",
            "#.#.#.#####.####.###",
            "###.##.####.##.#..##",
        ];
        parse(&lines.join("\n"))
    }
}
