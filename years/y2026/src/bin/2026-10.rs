use std::collections::HashMap;
use std::ops::Index;

use algo::{
    Direction, Grid, Point2d,
    search::{bfs, dijkstra, reachable},
};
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
    let shelters = region.iter().filter(|(_, ch)| **ch == 'S').map(|(p, _)| p);
    let to_shelter = reachable(shelters, |p| {
        region
            .neighbors(*p)
            .filter(|(_, ch)| **ch != '#')
            .map(|(p, _)| p)
    })
    .collect::<HashMap<_, _>>();
    let remaining = |state: &[Point]| state.iter().map(|p| to_shelter[p]).max().unwrap_or(0);

    let start = region
        .iter()
        .filter(|(_, ch)| **ch == '@')
        .map(|(p, _)| p)
        .collect::<Vec<_>>();

    let wasted = dijkstra(
        start.clone(),
        |state| {
            let state = state.clone();
            let before = remaining(&state);
            Direction::ALL.into_iter().map(move |direction| {
                let moved = state
                    .iter()
                    .map(|point| {
                        let step = point.step(direction);
                        let step_ch = region.get(step).unwrap_or(&'#');
                        if *step_ch == '#' { *point } else { step }
                    })
                    .collect::<Vec<_>>();
                let waste = remaining(&moved) + 1 - before;
                (moved, waste)
            })
        },
        |state| remaining(state) == 0,
    )
    .expect("Solution not found");

    remaining(&start) + wasted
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
