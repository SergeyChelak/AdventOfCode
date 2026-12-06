use algo::{Direction, Point2d};
use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

fn main() -> ExitCode {
    launcher::run("Day 22: Grid Computing", parse, part1, part2)
}

#[derive(Copy, Clone)]
struct StorageInfo {
    size: usize,
    used: usize,
}

impl StorageInfo {
    fn avail(&self) -> usize {
        self.size - self.used
    }

    fn is_empty(&self) -> bool {
        self.used == 0
    }

    /// Check if node would fit on other node
    fn is_fit(&self, other: &Self) -> bool {
        self.used <= other.avail()
    }
}

type Coordinate = Point2d<usize>;

#[derive(Copy, Clone, Hash, Eq, PartialEq)]
struct SearchState {
    empty: Coordinate,
    target: Coordinate,
}

type Grid = HashMap<Coordinate, StorageInfo>;

fn make_search_state(grid: &Grid) -> Result<SearchState> {
    let target = {
        let max_x = grid
            .keys()
            .copied()
            .max_by(|&a, &b| a.x.cmp(&b.x))
            .ok_or("no nodes")?
            .x;
        Coordinate { x: max_x, y: 0 }
    };

    let empty = *grid
        .iter()
        .find(|(_, info)| info.is_empty())
        .ok_or("no empty node")?
        .0;

    Ok(SearchState { empty, target })
}

fn bfs_fewest_steps(grid: &Grid) -> Result<usize> {
    let mut visited: HashSet<SearchState> = HashSet::new();
    let mut states = Vec::new();
    let state = make_search_state(grid)?;
    states.push(state);
    let empty = grid
        .get(&state.empty)
        .expect("Empty node should be present");
    let grid = grid
        .iter()
        .filter(|(_, info)| info.is_fit(empty))
        .map(|(&pos, &info)| (pos, info))
        .collect::<Grid>();
    let mut steps = 0;
    'outer: while !states.is_empty() {
        steps += 1;
        let mut next_states = Vec::new();
        for state in states {
            let adjacent = adjacent_nodes(&grid, &state.empty);
            for pos in adjacent {
                let target = if pos == state.target {
                    state.empty
                } else {
                    state.target
                };
                let state = SearchState { empty: pos, target };
                if visited.contains(&state) {
                    continue;
                }
                if target.x == 0 && target.y == 0 {
                    break 'outer;
                }
                visited.insert(state);
                next_states.push(state);
            }
        }
        states = next_states;
    }
    Ok(steps)
}

fn adjacent_nodes(grid: &Grid, position: &Coordinate) -> Vec<Coordinate> {
    Direction::all()
        .iter()
        .filter_map(|dir| position.safe_moved_by(dir))
        .filter(|pos| grid.contains_key(pos))
        .collect()
}

fn parse(input: &str) -> Result<Grid> {
    let lines = input.lines().collect::<Vec<_>>();
    let nodes = lines
        .get(2..)
        .ok_or("the command and the header of the table are expected")?;
    parse_nodes(nodes)
}

fn parse_nodes(lines: &[&str]) -> Result<Grid> {
    let mut grid = HashMap::new();
    for s in lines {
        let (pos, info) = parse_node_info(s)?;
        grid.insert(pos, info);
    }
    Ok(grid)
}

fn parse_node_info(s: &str) -> Result<(Coordinate, StorageInfo)> {
    let unknown = || format!("unknown node `{s}`");
    let tokens = s.split_whitespace().collect::<Vec<&str>>();
    let position = {
        let name = tokens
            .first()
            .ok_or_else(unknown)?
            .split('-')
            .collect::<Vec<&str>>();
        let coordinate_of =
            |index: usize| -> Option<usize> { name.get(index)?.get(1..)?.parse::<usize>().ok() };
        let x = coordinate_of(1).ok_or_else(unknown)?;
        let y = coordinate_of(2).ok_or_else(unknown)?;
        Coordinate { x, y }
    };
    let value_of = |index: usize| -> Option<usize> {
        let token = tokens.get(index)?;
        token.get(0..token.len() - 1)?.parse::<usize>().ok()
    };

    let size = value_of(1).ok_or_else(unknown)?;
    let used = value_of(2).ok_or_else(unknown)?;
    if used > size {
        return Err(unknown().into());
    }
    let info = StorageInfo { size, used };
    Ok((position, info))
}

fn part1(grid: &Grid) -> Result<usize> {
    let mut count = 0usize;
    for (i, (_, info_i)) in grid.iter().enumerate() {
        if info_i.is_empty() {
            continue;
        }
        for (j, (_, info_j)) in grid.iter().enumerate() {
            if i != j && info_i.is_fit(info_j) {
                count += 1;
            }
        }
    }
    Ok(count)
}

fn part2(grid: &Grid) -> Result<usize> {
    bfs_fewest_steps(grid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_example() -> Result<()> {
        let (pos, info) = parse_node_info("/dev/grid/node-x2-y5     87T   65T    22T   74%")?;
        assert_eq!(pos.x, 2);
        assert_eq!(pos.y, 5);
        assert_eq!(info.size, 87);
        assert_eq!(info.used, 65);
        Ok(())
    }

    #[test]
    fn fewest_steps() -> Result<()> {
        let lines = [
            "/dev/grid/node-x0-y0   10T    8T     2T   80%",
            "/dev/grid/node-x0-y1   11T    6T     5T   54%",
            "/dev/grid/node-x0-y2   32T   28T     4T   87%",
            "/dev/grid/node-x1-y0    9T    7T     2T   77%",
            "/dev/grid/node-x1-y1    8T    0T     8T    0%",
            "/dev/grid/node-x1-y2   11T    7T     4T   63%",
            "/dev/grid/node-x2-y0   10T    6T     4T   60%",
            "/dev/grid/node-x2-y1    9T    8T     1T   88%",
            "/dev/grid/node-x2-y2    9T    6T     3T   66%",
        ];
        let grid = parse_nodes(&lines)?;
        assert_eq!(part2(&grid)?, 7);
        Ok(())
    }
}
