use algo::{Direction, Point2d, Vec2, get_first_position};
use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};

fn main() -> ExitCode {
    launcher::run("Day 16: Reindeer Maze", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec2<char>> {
    let map = input
        .split('\n')
        // .map(|s| s.trim())
        // .filter(|s| !s.is_empty())
        .map(|s| s.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    // the search steps from a tile to its neighbours without looking at the edges of the map
    for (row, tiles) in map.iter().enumerate() {
        for (col, _) in tiles.iter().enumerate().filter(|(_, ch)| **ch != WALL) {
            let is_on_map = |r: usize| map.get(r).is_some_and(|tiles| col < tiles.len());
            let is_inside = row > 0
                && col > 0
                && col + 1 < tiles.len()
                && is_on_map(row - 1)
                && is_on_map(row + 1);
            if !is_inside {
                return Err("the maze is not surrounded by walls".into());
            }
        }
    }

    Ok(map)
}

fn part1(map: &Vec2<char>) -> Result<usize> {
    let start = get_first_position(map, START).ok_or("start position not found")?;
    let end = get_first_position(map, END).ok_or("end position not found")?;
    calc_lower_cost(map, start, end, &mut HashMap::new())
        .map(|x| x.0)
        .ok_or("path not found".into())
}

fn part2(map: &Vec2<char>) -> Result<usize> {
    let start = get_first_position(map, START).ok_or("start position not found")?;
    let end = get_first_position(map, END).ok_or("end position not found")?;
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

fn calc_lower_cost(
    map: &[Vec<char>],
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

        for next in Direction::all().iter().map(|dir| (p.moved_by(dir), *dir)) {
            let (n_pos, n_dir) = next;
            if map[n_pos.y][n_pos.x] == WALL {
                continue;
            }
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
    for dir in Direction::all() {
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
    // Direction::all()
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
