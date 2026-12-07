use algo::{Bounds, Point2d};
use launcher::{ExitCode, Result};

use std::cmp::Ordering;
use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 6: Chronal Coordinates", parse, part1, part2)
}

type Int = i32;
type UInt = u32;
type Point = Point2d<Int>;

fn distance(point: &Point, x: Int, y: Int) -> UInt {
    point.x.abs_diff(x) + point.y.abs_diff(y)
}

#[derive(Copy, Clone)]
enum Cell {
    Inf(UInt),
    Owned(usize, UInt), // owner, distance
}

fn parse(input: &str) -> Result<Vec<Point>> {
    let points = input
        .lines()
        .map(|s| {
            s.parse::<Point>()
                .map_err(|err| format!("failed to parse coordinate from `{s}`: {err}").into())
        })
        .collect::<Result<Vec<Point>>>()?;
    if points.is_empty() {
        return Err("no coordinates".into());
    }
    Ok(points)
}

fn normalized_input(points: &[Point]) -> (Vec<Point>, Point) {
    let bounds = Bounds::enclosing(points).expect("Bounds input is empty");
    let norm_points = points.iter().map(|p| bounds.relative(*p)).collect();
    let dim = Point::new(bounds.width(), bounds.height());
    (norm_points, dim)
}

fn part1(points: &[Point]) -> Result<usize> {
    let (norm, dim) = normalized_input(points);
    let mut matrix = vec![vec![Cell::Inf(UInt::MAX); dim.y as usize]; dim.x as usize];
    norm.iter()
        .enumerate()
        .for_each(|(i, p)| matrix[p.x as usize][p.y as usize] = Cell::Owned(i, 0));

    norm.iter().enumerate().for_each(|(id, p)| {
        for (x, row) in matrix.iter_mut().enumerate() {
            for (y, val) in row.iter_mut().enumerate() {
                let distance = distance(p, x as Int, y as Int);
                match val {
                    Cell::Owned(other_id, other_dist) if *other_id != id => {
                        match distance.cmp(other_dist) {
                            Ordering::Equal => *val = Cell::Inf(distance),
                            Ordering::Less => *val = Cell::Owned(id, distance),
                            _ => {}
                        }
                    }
                    Cell::Inf(other_dist) if distance < *other_dist => {
                        *val = Cell::Owned(id, distance);
                    }
                    _ => {}
                }
            }
        }
    });

    let mut squares = vec![0usize; norm.len()];
    for row in matrix.iter() {
        for val in row.iter() {
            if let Cell::Owned(id, _) = val {
                squares[*id] += 1;
            }
        }
    }

    let infinites = edge_values(&matrix);
    let largest = squares
        .iter()
        .enumerate()
        .filter(|(id, _)| !infinites.contains(id))
        .map(|(_, dist)| *dist)
        .max()
        .ok_or("every area is infinite")?;
    Ok(largest)
}

fn part2(points: &[Point]) -> Result<usize> {
    let (points, dim) = normalized_input(points);
    let max = 10000;
    let mut count = 0;
    for x in 0..=dim.x {
        for y in 0..=dim.y {
            let sum = points.iter().fold(0, |acc, p| acc + distance(p, x, y));
            if sum < max {
                count += 1;
            }
        }
    }
    Ok(count)
}

fn edge_values(matrix: &[Vec<Cell>]) -> HashSet<usize> {
    enum Direction {
        Left,
        Right,
        Up,
        Down,
    }
    let mut infinites: HashSet<usize> = HashSet::new();
    let instructions = [
        Direction::Right,
        Direction::Down,
        Direction::Left,
        Direction::Up,
    ];
    let (mut x, mut y) = (0usize, 0usize);
    let mut ptr = 0usize;
    while ptr < instructions.len() {
        match instructions[ptr] {
            Direction::Right => {
                if x == matrix.len() - 1 {
                    ptr += 1;
                    continue;
                }
                x += 1;
            }
            Direction::Left => {
                if x == 0 {
                    ptr += 1;
                    continue;
                }
                x -= 1;
            }
            Direction::Down => {
                if y == matrix[x].len() - 1 {
                    ptr += 1;
                    continue;
                }
                y += 1;
            }
            Direction::Up => {
                if y == 0 {
                    ptr += 1;
                    continue;
                }
                y -= 1;
            }
        }
        if let Cell::Owned(id, _) = matrix[x][y] {
            infinites.insert(id);
        }
    }
    infinites
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        let lines = ["1, 1", "1, 6", "8, 3", "3, 4", "5, 5", "8, 9"];
        let points = parse(&lines.join("\n"))?;
        assert_eq!(part1(&points)?, 17);
        Ok(())
    }
}
