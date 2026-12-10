use std::ops::Index;

use algo::{Direction, Grid, Point2d, search::bfs};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 10: Icy Expanse", parse, part1, part2)
}

type Input = Vec<Grid<char>>;
type Output = usize;
type Int = i32;
type Point = Point2d<Int>;
type Region = Grid<char, Int>;

fn parse(input: &str) -> Result<Input> {
    let regions = input
        .split("\n\n")
        .map(|region| region.lines().map(|s| s.trim().chars()))
        .map(Region::from_rows)
        .map(|result| result.map_err(Into::into))
        .collect::<Result<_>>()?;
    Ok(regions)
}

fn part1(input: &[Region]) -> Result<Output> {
    Ok(input.iter().map(sum_all_steps).product())
}

fn part2(input: &[Region]) -> Result<Output> {
    Ok(input.iter().map(broadcast_step_count).product())
}

fn broadcast_step_count(region: &Region) -> usize {
    let start = region
        .iter()
        .filter(|(_, ch)| **ch == '@')
        .map(|(p, _)| p)
        .collect::<Vec<_>>();

    bfs(
        start,
        |state| {
            let state = state.clone();
            Direction::ALL.into_iter().map(move |direction| {
                state
                    .iter()
                    .map(|point| {
                        let step = point.step(direction);
                        let step_ch = region.get(step).unwrap_or(&'#');
                        if *step_ch == '#' { *point } else { step }
                    })
                    .collect::<Vec<_>>()
            })
        },
        |state| state.iter().all(|p| *region.index(*p) == 'S'),
    )
    .expect("Solution not found")
}

fn sum_all_steps(region: &Region) -> usize {
    region
        .iter()
        .filter(|(_, ch)| **ch == '@')
        .map(|(point, _)| step_count(region, point))
        .sum()
}

fn step_count(region: &Region, start: Point) -> usize {
    bfs(
        start,
        |p| {
            region
                .neighbors(*p)
                .filter(|(_, ch)| **ch != '#')
                .map(|(p, _)| p)
        },
        |p| *region.index(*p) == 'S',
    )
    .expect("Path not found")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() -> Result<()> {
        Ok(())
    }

    // fn make_test_input() -> Result<Input> {
    //     todo!()
    // }
}
