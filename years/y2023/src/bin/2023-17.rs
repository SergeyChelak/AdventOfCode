use algo::{Direction, Grid, Point2d, search};
use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 17: Clumsy Crucible", parse, part1, part2)
}

type Int = u32;
type Point = Point2d<usize>;
type HeatLossMap = Grid<Int, usize>;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
struct Node {
    point: Point,
    direction: Direction,
    stripe: u8,
}

impl Node {
    fn new(point: Point, direction: Direction, stripe: u8) -> Self {
        Self {
            point,
            direction,
            stripe,
        }
    }
}

fn valid_points(map: &HeatLossMap, point: Point) -> HashMap<Direction, Point> {
    Direction::ALL
        .iter()
        .filter_map(|dir| {
            let (p, _) = map.neighbor(point, *dir)?;
            Some((*dir, p))
        })
        .collect()
}

fn adjacent_pt1(map: &HeatLossMap, node: Node) -> Vec<Node> {
    let mut adj = Vec::new();
    let stripe = node.stripe;
    for (direction, point) in valid_points(map, node.point) {
        if direction == node.direction.opposite() {
            continue;
        }
        if direction != node.direction {
            adj.push(Node::new(point, direction, 1));
        } else if stripe < 3 {
            adj.push(Node::new(point, direction, 1 + stripe));
        }
    }
    adj
}

fn adjacent_pt2(map: &HeatLossMap, node: Node) -> Vec<Node> {
    let mut adj = Vec::new();
    let stripe = node.stripe;
    for (direction, point) in valid_points(map, node.point) {
        if direction == node.direction.opposite() {
            continue;
        }
        if direction != node.direction && stripe >= 4 {
            adj.push(Node::new(point, direction, 1));
        } else if direction == node.direction && stripe < 10 {
            adj.push(Node::new(point, direction, 1 + stripe));
        }
    }
    adj
}

type Adjacent = dyn Fn(&HeatLossMap, Node) -> Vec<Node>;

fn dijkstra(map: &HeatLossMap, start: Point, target: Point, adjacent: &Adjacent) -> Option<Int> {
    let starts = [
        Node::new(start, Direction::Down, 0),
        Node::new(start, Direction::Right, 0),
    ];
    let moves = |node: &Node| {
        let nodes = adjacent(map, *node);
        nodes.into_iter().map(|adj| (adj, map[adj.point]))
    };
    search::cheapest(starts, moves)
        .find(|(node, _)| node.point == target)
        .map(|(_, heat_loss)| heat_loss)
}

fn parse(input: &str) -> Result<HeatLossMap> {
    let map = input.parse::<Grid<char, usize>>()?.try_map(|ch| {
        ch.to_digit(10)
            .ok_or_else(|| format!("`{ch}` is not a digit"))
    })?;
    if map.is_empty() {
        return Err("empty map".into());
    }
    Ok(map)
}

fn start() -> Point {
    Point::new(0, 0)
}

fn target(map: &HeatLossMap) -> Point {
    Point::new(map.width() - 1, map.height() - 1)
}

fn part1(map: &HeatLossMap) -> Result<Int> {
    let val = dijkstra(map, start(), target(map), &adjacent_pt1).ok_or("no path to the target")?;
    Ok(val)
}

fn part2(map: &HeatLossMap) -> Result<Int> {
    let val = dijkstra(map, start(), target(map), &adjacent_pt2).ok_or("no path to the target")?;
    Ok(val)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Result<HeatLossMap> {
        let lines = [
            "2413432311323",
            "3215453535623",
            "3255245654254",
            "3446585845452",
            "4546657867536",
            "1438598798454",
            "4457876987766",
            "3637877979653",
            "4654967986887",
            "4564679986453",
            "1224686865563",
            "2546548887735",
            "4322674655533",
        ];
        parse(&lines.join("\n"))
    }

    #[test]
    fn ex1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 102);
        Ok(())
    }

    #[test]
    fn ex2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 94);
        Ok(())
    }
}
