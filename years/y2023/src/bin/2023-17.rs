use algo::{Direction, Point2d};
use launcher::{ExitCode, Result};

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

fn main() -> ExitCode {
    launcher::run("Day 17: Clumsy Crucible", parse, part1, part2)
}

type Int = u32;
type Point = Point2d<usize>;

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

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct QueueItem {
    weight: Int,
    node: Node,
}

impl Ord for QueueItem {
    fn cmp(&self, other: &Self) -> Ordering {
        // Notice that the we flip the ordering on costs.
        // In case of a tie we compare positions - this step is necessary
        // to make implementations of `PartialEq` and `Ord` consistent.
        other
            .weight
            .cmp(&self.weight)
            .then(self.node.cmp(&other.node))
    }
}

// `PartialOrd` needs to be implemented as well.
impl PartialOrd for QueueItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn valid_points(point: Point, rows: usize, cols: usize) -> HashMap<Direction, Point> {
    Direction::all()
        .iter()
        .filter_map(|dir| {
            let p = point.safe_moved_by(dir)?;
            Some((*dir, p))
        })
        .filter(|(_, p)| p.y < rows && p.x < cols)
        .collect()
}

fn adjacent_pt1(map: &[Vec<Int>], node: Node) -> Vec<Node> {
    let rows = map.len();
    let cols = map[0].len();
    let mut adj = Vec::new();
    let stripe = node.stripe;
    for (direction, point) in valid_points(node.point, rows, cols) {
        if direction.is_reversed(&node.direction) {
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

fn adjacent_pt2(map: &[Vec<Int>], node: Node) -> Vec<Node> {
    let rows = map.len();
    let cols = map[0].len();
    let mut adj = Vec::new();
    let stripe = node.stripe;
    for (direction, point) in valid_points(node.point, rows, cols) {
        if direction.is_reversed(&node.direction) {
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

type Adjacent = dyn Fn(&[Vec<Int>], Node) -> Vec<Node>;

fn dijkstra(map: &[Vec<Int>], start: Point, target: Point, adjacent: &Adjacent) -> Option<Int> {
    // init
    let mut weights: HashMap<Node, Int> = HashMap::new();
    let mut queue: BinaryHeap<QueueItem> = BinaryHeap::new();
    [
        Node::new(start, Direction::Down, 0),
        Node::new(start, Direction::Right, 0),
    ]
    .iter()
    .for_each(|node| {
        weights.insert(*node, 0);
        queue.push(QueueItem {
            node: *node,
            weight: 0,
        });
    });
    // main loop
    while let Some(item) = queue.pop() {
        let QueueItem { node, weight } = item;
        if node.point == target {
            return Some(weight);
        }
        for adj in adjacent(map, node) {
            let new_weight = weight + map[adj.point.y][adj.point.x];
            if let Some(old_weight) = weights.get(&adj)
                && new_weight >= *old_weight
            {
                continue;
            }
            weights.insert(adj, new_weight);
            queue.push(QueueItem {
                node: adj,
                weight: new_weight,
            });
        }
    }
    None
}

fn parse(input: &str) -> Result<Vec<Vec<Int>>> {
    let map = input
        .lines()
        .map(|s| {
            s.chars()
                .map(|ch| {
                    ch.to_digit(10)
                        .ok_or_else(|| format!("`{ch}` is not a digit").into())
                })
                .collect::<Result<Vec<_>>>()
        })
        .collect::<Result<Vec<_>>>()?;
    let cols = map.first().map_or(0, Vec::len);
    if cols == 0 {
        return Err("empty map".into());
    }
    if map.iter().any(|row| row.len() != cols) {
        return Err("lines of different length".into());
    }
    Ok(map)
}

fn start() -> Point {
    Point::new(0, 0)
}

fn target(map: &[Vec<Int>]) -> Point {
    Point::new(map.len() - 1, map[0].len() - 1)
}

fn part1(map: &[Vec<Int>]) -> Result<Int> {
    let val = dijkstra(map, start(), target(map), &adjacent_pt1).ok_or("no path to the target")?;
    Ok(val)
}

fn part2(map: &[Vec<Int>]) -> Result<Int> {
    let val = dijkstra(map, start(), target(map), &adjacent_pt2).ok_or("no path to the target")?;
    Ok(val)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Result<Vec<Vec<Int>>> {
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
