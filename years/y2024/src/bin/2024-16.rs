use algo::{Direction, Grid, Point2d};
use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};

fn main() -> ExitCode {
    launcher::run("Day 16: Reindeer Maze", parse, part1, part2)
}

type Maze = Grid<char, usize>;

fn parse(input: &str) -> Result<Maze> {
    Ok(input.parse()?)
}

fn part1(map: &Maze) -> Result<usize> {
    let start = position(map, START).ok_or("start position not found")?;
    let end = position(map, END).ok_or("end position not found")?;
    calc_lower_cost(map, start, end, &mut HashMap::new())
        .map(|x| x.0)
        .ok_or("path not found".into())
}

fn part2(map: &Maze) -> Result<usize> {
    let start = position(map, START).ok_or("start position not found")?;
    let end = position(map, END).ok_or("end position not found")?;
    let mut path_map = HashMap::new();
    let Some((_, dir)) = calc_lower_cost(map, start, end, &mut path_map) else {
        return Ok(0);
    };

    let mut nodes = path_map.get(&(end, dir)).expect("????").clone();
    let mut path = HashSet::new();

    while !nodes.is_empty() {
        let mut next = HashSet::new();
        for node in &nodes {
            path.insert(node.0);
            let Some(adj) = path_map.get(node) else {
                continue;
            };
            for elem in adj {
                next.insert(*elem);
            }
        }
        nodes = next;
    }

    Ok(1 + path.len())
}

const WALL: char = '#';
const START: char = 'S';
const END: char = 'E';

const STEP_COST: usize = 1;
const TURN_COST: usize = 1000;

type Position = Point2d<usize>;
type Node = (Position, Direction);

fn position(map: &Maze, tile: char) -> Option<Position> {
    map.position(|ch| *ch == tile)
}

fn calc_lower_cost(
    map: &Maze,
    start: Position,
    end: Position,
    path_map: &mut HashMap<Node, HashSet<Node>>,
) -> Option<(usize, Direction)> {
    let mut queue = vec![(start, Direction::Right)];
    let mut table = HashMap::new();
    for item in &queue {
        table.insert(*item, 0usize);
    }
    ///////
    while let Some(elem) = queue.pop() {
        let (p, dir) = elem;
        if p == end {
            continue;
        }

        let cost = *table.get(&elem).expect("cost not found: bug in code (1)");

        let is_vertical = dir.is_vertical();

        for n_dir in Direction::ALL {
            let Some((n_pos, tile)) = map.neighbor(p, n_dir) else {
                continue;
            };
            if *tile == WALL {
                continue;
            }
            let next = (n_pos, n_dir);
            let next_cost = cost
                + if is_vertical == n_dir.is_vertical() {
                    STEP_COST
                } else {
                    STEP_COST + TURN_COST
                };

            let mut is_better = true;
            let mut is_equal = false;
            if let Some(old_cost) = table.get(&next) {
                is_better = *old_cost > next_cost;
                is_equal = *old_cost == next_cost;
            }

            let path_entry = path_map.entry(next).or_default();
            if is_better {
                table.insert(next, next_cost);
                queue.push(next);
                path_entry.clear();
                path_entry.insert(elem);
            } else if is_equal {
                path_entry.insert(elem);
            }
        }
    }
    ///////
    let mut result: Option<(usize, Direction)> = None;
    for dir in Direction::ALL {
        let pos = (end, dir);
        let Some(val) = table.get(&pos) else {
            continue;
        };
        let mut is_better = true;
        if let Some(cur) = result {
            is_better = cur.0 > *val
        }
        if is_better {
            result = Some((*val, dir));
        }
    }
    result
    // Direction::ALL
    //     .iter()
    //     .map(|dir| (end, *dir))
    //     .filter_map(|tuple| table.get(&tuple))
    //     .copied()
    //     .inspect(|x| println!("{x}"))
    //     .min()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let input = "###############
#.......#....E#
#.#.###.#.###.#
#.....#.#...#.#
#.###.#####.#.#
#.#.#.......#.#
#.#.#####.###.#
#...........#.#
###.#.#####.#.#
#...#.....#.#.#
#.#.#.###.#.#.#
#.....#...#.#.#
#.###.#.#.#.#.#
#S..#.....#...#
###############";
        let map = parse(input)?;
        assert_eq!(7036, part1(&map)?);
        assert_eq!(45, part2(&map)?);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let input = "#################
#...#...#...#..E#
#.#.#.#.#.#.#.#.#
#.#.#.#...#...#.#
#.#.#.#.###.#.#.#
#...#.#.#.....#.#
#.#.#.#.#.#####.#
#.#...#.#.#.....#
#.#.#####.#.###.#
#.#.#.......#...#
#.#.###.#####.###
#.#.#...#.....#.#
#.#.#.#####.###.#
#.#.#.........#.#
#.#.#.#########.#
#S#.............#
#################";
        let map = parse(input)?;
        // assert_eq!(11048, part1(&map)?);
        assert_eq!(64, part2(&map)?);
        Ok(())
    }
}
