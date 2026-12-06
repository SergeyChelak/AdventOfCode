use algo::Point2d;
use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};

fn main() -> ExitCode {
    launcher::run("Day 17: Reservoir Research", parse, part1, part2)
}

type Int = i32;

type Coordinate = Point2d<Int>;

#[derive(Clone, Copy)]
enum HorizontalDirection {
    Left,
    Right,
}

fn horizontal_move(coordinate: &Coordinate, dir: HorizontalDirection) -> Coordinate {
    match dir {
        HorizontalDirection::Left => coordinate.left(),
        HorizontalDirection::Right => coordinate.right(),
    }
}

#[derive(Clone, Copy)]
enum Scan {
    Clay,
    StillWater,
    FlowingWater,
    Sand,
}

type GroundMap = HashMap<Coordinate, Scan>;

struct Ground {
    clay: HashSet<Coordinate>,
    min_y: Int,
    max_y: Int,
}

fn parse(input: &str) -> Result<Ground> {
    let mut clay = HashSet::new();
    let mut max_y: Int = 0;
    let mut min_y: Int = Int::MAX;
    for line in input.lines() {
        let unknown = || format!("unknown vein of clay `{line}`");
        let (part1, part2) = line.split_once(", ").ok_or_else(unknown)?;
        let (axe, val_1) = part1.split_once('=').ok_or_else(unknown)?;
        let (_, val_2) = part2.split_once('=').ok_or_else(unknown)?;
        let (range_start, range_end) = val_2.split_once("..").ok_or_else(unknown)?;
        let start = range_start.parse::<Int>().map_err(|_| unknown())?;
        let end = range_end.parse::<Int>().map_err(|_| unknown())?;
        let val = val_1.parse::<Int>().map_err(|_| unknown())?;
        for i in start..=end {
            let (x, y) = if axe == "x" { (val, i) } else { (i, val) };
            let coord = Coordinate { x, y };
            clay.insert(coord);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
    }
    Ok(Ground { clay, min_y, max_y })
}

fn start_coord() -> Coordinate {
    Coordinate { x: 500, y: 0 }
}

fn make_map(clay: &HashSet<Coordinate>) -> GroundMap {
    clay.iter().map(|coord| (*coord, Scan::Clay)).collect()
}

fn fill(ground: &Ground) -> (usize, usize) {
    let mut map = make_map(&ground.clay);
    let mut flow = Vec::from([start_coord()]);
    while !flow.is_empty() {
        let position = *flow.last().expect("Unreachable (1)");
        if position.y > ground.max_y {
            _ = flow.pop();
            continue;
        }
        let down = position.down();
        match map.get(&down).unwrap_or(&Scan::Sand) {
            Scan::Sand => {
                flow.push(down);
                map.insert(down, Scan::FlowingWater);
            }
            Scan::FlowingWater => {
                _ = flow.pop();
            }
            _ => {
                _ = flow.pop();
                let (left_tiles, left_flowing) =
                    horizontal_flow(position, HorizontalDirection::Left, &map);
                let (right_tiles, right_flowing) =
                    horizontal_flow(position, HorizontalDirection::Right, &map);
                let merged = [left_tiles, right_tiles].concat();
                if !left_flowing && !right_flowing {
                    map.insert(position, Scan::StillWater);
                    merged.iter().for_each(|coord| {
                        map.insert(*coord, Scan::StillWater);
                    })
                } else {
                    merged.iter().for_each(|coord| {
                        if !map.contains_key(coord) && !flow.contains(coord) {
                            flow.push(*coord);
                        }
                        map.insert(*coord, Scan::FlowingWater);
                    });
                }
            }
        }
    }
    map.iter()
        .filter(|(coord, _)| coord.y >= ground.min_y && coord.y <= ground.max_y)
        .fold((0, 0), |acc, val| match val.1 {
            Scan::FlowingWater => (acc.0 + 1, acc.1),
            Scan::StillWater => (acc.0, acc.1 + 1),
            _ => acc,
        })
}

fn part1(ground: &Ground) -> Result<usize> {
    let (flowing, still) = fill(ground);
    Ok(flowing + still)
}

fn part2(ground: &Ground) -> Result<usize> {
    let (_, still) = fill(ground);
    Ok(still)
}

fn horizontal_flow(
    position: Coordinate,
    direction: HorizontalDirection,
    map: &GroundMap,
) -> (Vec<Coordinate>, bool) {
    let mut cur = position;
    let mut tiles = Vec::new();
    loop {
        let next = horizontal_move(&cur, direction);
        let mut is_clay = false;
        if let Some(Scan::Clay) = map.get(&next) {
            is_clay = true;
        } else {
            tiles.push(next);
        };
        let scan = map.get(&next.down()).unwrap_or(&Scan::Sand);
        if matches!(scan, Scan::Sand | Scan::FlowingWater) {
            return (tiles, true);
        }
        if is_clay {
            return (tiles, false);
        }
        cur = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() -> Result<()> {
        let input = [
            "x=495, y=2..7",
            "y=7, x=495..501",
            "x=501, y=3..7",
            "x=498, y=2..4",
            "x=506, y=1..2",
            "x=498, y=10..13",
            "x=504, y=10..13",
            "y=13, x=498..504",
        ];
        let ground = parse(&input.join("\n"))?;
        assert_eq!(ground.max_y, 13);
        assert_eq!(part1(&ground)?, 57);
        Ok(())
    }
}
