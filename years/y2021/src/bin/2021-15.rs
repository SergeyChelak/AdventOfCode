use algo::{Direction, Grid, Point2d};
use launcher::{ExitCode, Result};

use std::collections::{HashMap, VecDeque};

fn main() -> ExitCode {
    launcher::run("Day 15: Chiton", parse, part1, part2)
}

type Int = u32;
type RiskLevels = Grid<Int, usize>;

fn parse(input: &str) -> Result<RiskLevels> {
    let risk_levels = input
        .parse::<Grid<char, usize>>()?
        .try_map(|ch| -> Result<Int> {
            // the levels of the full map wrap from 9 to 1, there is no level 0
            ch.to_digit(10)
                .filter(|level| *level > 0)
                .ok_or_else(|| format!("input must be digits from 1 to 9 only: `{ch}`").into())
        })?;
    if risk_levels.is_empty() {
        return Err("the map of risk levels is empty".into());
    }
    Ok(risk_levels)
}

type Point = Point2d<usize>;

fn part1(risk_levels: &RiskLevels) -> Result<Int> {
    let rows = risk_levels.height();
    let cols = risk_levels.width();

    let dp = risk(|p| risk_levels.get(*p).copied(), Point::zero());
    dp.get(&Point::new(cols - 1, rows - 1))
        .copied()
        .ok_or("no path to the bottom right corner".into())
}

fn part2(risk_levels: &RiskLevels) -> Result<Int> {
    let tile_rows = risk_levels.height();
    let tile_cols = risk_levels.width();

    let rows = 5 * tile_rows;
    let cols = 5 * tile_cols;

    let dp = risk(
        |p| {
            if p.y >= rows || p.x >= cols {
                return None;
            }
            let times_row = (p.y / tile_rows) as Int;
            let times_col = (p.x / tile_cols) as Int;

            let mut value = risk_levels[Point::new(p.x % tile_cols, p.y % tile_rows)];
            value = (value - 1 + times_col + times_row) % 9 + 1;
            Some(value)
        },
        Point::zero(),
    );
    dp.get(&Point::new(cols - 1, rows - 1))
        .copied()
        .ok_or("no path to the bottom right corner".into())
}

fn risk(area: impl Fn(&Point) -> Option<Int>, start: Point) -> HashMap<Point, Int> {
    let mut dp = HashMap::<Point, Int>::new();
    dp.insert(start, 0);

    let mut queue = VecDeque::new();
    queue.push_front(start);
    while let Some(point) = queue.pop_back() {
        let weight = dp.get(&point).copied().unwrap();
        for (adj_p, adj_w) in Direction::ALL
            .iter()
            .filter_map(|dir| point.checked_step(*dir))
            .filter_map(|p| {
                let w = area(&p)?;
                Some((p, w))
            })
        {
            let tmp = weight + adj_w;
            let is_better = if let Some(adj_weight) = dp.get(&adj_p) {
                *adj_weight > tmp
            } else {
                true
            };
            if is_better {
                dp.insert(adj_p, tmp);
                queue.push_front(adj_p);
            }
        }
    }
    dp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 315);
        Ok(())
    }

    fn example() -> Result<RiskLevels> {
        let lines = [
            "1163751742",
            "1381373672",
            "2136511328",
            "3694931569",
            "7463417111",
            "1319128137",
            "1359912421",
            "3125421639",
            "1293138521",
            "2311944581",
        ];
        parse(&lines.join("\n"))
    }
}
