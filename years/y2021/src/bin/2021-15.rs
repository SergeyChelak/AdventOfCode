use algo::{Direction, Grid, Point2d, search};
use launcher::{ExitCode, Result};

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

    risk(
        |p| risk_levels.get(*p).copied(),
        Point::zero(),
        Point::new(cols - 1, rows - 1),
    )
    .ok_or("no path to the bottom right corner".into())
}

fn part2(risk_levels: &RiskLevels) -> Result<Int> {
    let tile_rows = risk_levels.height();
    let tile_cols = risk_levels.width();

    let rows = 5 * tile_rows;
    let cols = 5 * tile_cols;

    risk(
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
        Point::new(cols - 1, rows - 1),
    )
    .ok_or("no path to the bottom right corner".into())
}

fn risk(area: impl Fn(&Point) -> Option<Int>, start: Point, end: Point) -> Option<Int> {
    let adjacent = |&point: &Point| {
        let steps = Direction::ALL.iter();
        let points = steps.filter_map(move |dir| point.checked_step(*dir));
        points.filter_map(|p| Some((p, area(&p)?)))
    };
    search::dijkstra(start, adjacent, |point| *point == end)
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
