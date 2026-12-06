use algo::{Direction, Point2d};
use launcher::{ExitCode, Result};

use std::collections::HashMap;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 3: Crossed Wires", parse, part1, part2)
}

type Int = i32;

#[derive(Debug, Clone, Copy)]
struct WireNode {
    value: Int,
    direction: Direction,
}

impl FromStr for WireNode {
    type Err = launcher::Error;

    fn from_str(s: &str) -> Result<Self> {
        let unknown_direction = || format!("unknown direction in `{s}`");
        let (direction, value) = s.split_at_checked(1).ok_or_else(unknown_direction)?;
        let direction = match direction {
            "U" => Direction::Up,
            "D" => Direction::Down,
            "L" => Direction::Left,
            "R" => Direction::Right,
            _ => return Err(unknown_direction().into()),
        };
        let value = value
            .parse::<Int>()
            .map_err(|_| format!("invalid value in `{s}`"))?;
        Ok(Self { value, direction })
    }
}

type Position = Point2d<Int>;
type WirePositions = HashMap<Position, usize>;
type Wire = Vec<WireNode>;

fn wire_positions(wire: &Wire) -> WirePositions {
    let mut positions = WirePositions::new();
    let mut position = Position::zero();
    let mut steps = 0;
    for node in wire {
        let times = node.value;
        for _ in 0..times {
            position = position.moved_by(&node.direction);
            steps += 1;
            if positions.contains_key(&position) {
                continue;
            };

            positions.insert(position, steps);
        }
    }
    positions
}

fn min_dist(first: &WirePositions, second: &WirePositions) -> Option<usize> {
    first
        .iter()
        .filter(|(k, _)| second.contains_key(k))
        .map(|(k, _)| (k.x.abs() + k.y.abs()) as usize)
        .min()
}

fn min_steps(first: &WirePositions, second: &WirePositions) -> Option<usize> {
    first
        .iter()
        .filter_map(|(k, v)| {
            let other_v = second.get(k)?;
            Some(*other_v + *v)
        })
        .min()
}

fn solve<R>(wire_1: &Wire, wire_2: &Wire, resolver: R) -> Result<usize>
where
    R: Fn(&WirePositions, &WirePositions) -> Option<usize>,
{
    let first = wire_positions(wire_1);
    let second = wire_positions(wire_2);
    resolver(&first, &second).ok_or("the wires do not cross".into())
}

fn parse(input: &str) -> Result<Vec<Wire>> {
    let parse_wire_path =
        |s: &str| -> Result<Wire> { s.split(',').map(WireNode::from_str).collect() };
    let wires = input
        .lines()
        .map(parse_wire_path)
        .collect::<Result<Vec<Wire>>>()?;
    if wires.len() < 2 {
        return Err("two wires are expected".into());
    }
    Ok(wires)
}

fn part1(wires: &[Wire]) -> Result<usize> {
    solve(&wires[0], &wires[1], min_dist)
}

fn part2(wires: &[Wire]) -> Result<usize> {
    solve(&wires[0], &wires[1], min_steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let lines = ["R8,U5,L5,D3", "U7,R6,D4,L4"];
        let wires = parse(&lines.join("\n"))?;
        assert_eq!(part1(&wires)?, 6);
        Ok(())
    }
}
