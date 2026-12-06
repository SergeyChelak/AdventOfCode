use algo::{Permutable, Point2d};
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 24: Air Duct Spelunking", parse, part1, part2)
}

type Position = Point2d<usize>;

type Grid = Vec<Vec<char>>;

fn bfs_path_len(grid: &Grid, start: &Position, finish: &Position) -> usize {
    let mut steps = 0;
    let mut positions = vec![*start];
    let mut visited = HashSet::new();
    visited.insert(*start);
    'outer: while !positions.is_empty() {
        steps += 1;
        let mut next = Vec::new();
        for pos in positions {
            let (row, col) = (pos.y, pos.x);
            let mut adj = Vec::new();
            if row > 0 {
                adj.push(Position { y: row - 1, x: col })
            }
            if row < grid.len() - 1 {
                adj.push(Position { y: row + 1, x: col })
            }
            if col > 0 {
                adj.push(Position { y: row, x: col - 1 })
            }
            if col < grid[row].len() - 1 {
                adj.push(Position { y: row, x: col + 1 })
            }
            for p in adj {
                if grid[p.y][p.x] == '#' || visited.contains(&p) {
                    continue;
                }
                if p == *finish {
                    break 'outer;
                }
                visited.insert(p);
                next.push(p);
            }
        }
        positions = next;
    }
    steps
}

type Weights = Vec<Vec<usize>>;

fn parse(input: &str) -> Result<Weights> {
    let mut grid = Grid::new();
    let mut points = Vec::new();
    for (row, item) in input.lines().enumerate() {
        let chars = item.chars().collect::<Vec<char>>();
        for (col, ch) in chars.iter().enumerate() {
            if ch.is_numeric() {
                let number = ch
                    .to_digit(10)
                    .ok_or_else(|| format!("unexpected char `{ch}`"))?;
                let pos = Position { y: row, x: col };
                points.push((number as usize, pos));
            }
        }
        grid.push(chars);
    }
    if grid.iter().any(|row| row.len() != grid[0].len()) {
        return Err("lines of different length".into());
    }
    if points.is_empty() {
        return Err("no numbered locations".into());
    }
    points.sort_by_key(|a| a.0);
    let points = points
        .iter()
        .map(|(_, pos)| *pos)
        .collect::<Vec<Position>>();

    let len = points.len();
    let mut weights = vec![vec![usize::MAX; len]; len];
    for i in 0..len - 1 {
        for j in i + 1..len {
            let a = points[i];
            let b = points[j];
            let dist = bfs_path_len(&grid, &a, &b);
            weights[i][j] = dist;
            weights[j][i] = dist;
        }
    }
    Ok(weights)
}

fn part1(weights: &Weights) -> Result<usize> {
    let len = weights.len();
    let mut total = usize::MAX;
    (1..len)
        .collect::<Vec<usize>>()
        .permut_iter()
        .for_each(|arr| {
            let mut sum = 0usize;
            let mut prev = 0;
            for idx in arr {
                sum += weights[prev][idx];
                prev = idx;
            }
            total = total.min(sum);
        });
    Ok(total)
}

fn part2(weights: &Weights) -> Result<usize> {
    let len = weights.len();
    let mut total = usize::MAX;
    (1..len)
        .collect::<Vec<usize>>()
        .permut_iter()
        .for_each(|arr| {
            let mut sum = 0usize;
            let mut prev = 0;
            for idx in arr {
                sum += weights[prev][idx];
                prev = idx;
            }
            sum += weights[prev][0];
            total = total.min(sum);
        });
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() -> Result<()> {
        let lines = [
            "###########",
            "#0.1.....2#",
            "#.#######.#",
            "#4.......3#",
            "###########",
        ];
        let weights = parse(&lines.join("\n"))?;
        assert_eq!(part1(&weights)?, 14);
        Ok(())
    }
}
