use algo::{Grid, Point2d};
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 18: RAM Run", parse, part1, part2)
}

type Int = isize;
type Position = Point2d<Int>;
type CorruptionMap = Grid<bool, Int>;

struct MemorySpace {
    coordinates: Vec<Position>,
    target: Position,
    limit: usize,
}

impl MemorySpace {
    fn make_map(&self, limit: usize) -> Result<CorruptionMap> {
        build_map(
            &self.coordinates,
            limit,
            self.target.x + 1,
            self.target.y + 1,
        )
    }
}

fn parse(input: &str) -> Result<MemorySpace> {
    parse_memory_space(input, Position::new(70, 70), 1024)
}

fn parse_memory_space(input: &str, target: Position, limit: usize) -> Result<MemorySpace> {
    let coordinates = input
        .lines()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| {
            let unknown = || format!("unknown coordinates `{s}`");
            let (x, y) = s.split_once(',').ok_or_else(unknown)?;
            let x = x.parse::<Int>().map_err(|_| unknown())?;
            let y = y.parse::<Int>().map_err(|_| unknown())?;
            Ok(Position { x, y })
        })
        .collect::<Result<Vec<_>>>()?;
    // part 2 begins its search after `limit` coordinates
    if coordinates.len() < limit {
        let count = coordinates.len();
        return Err(format!("at least {limit} coordinates are expected, not {count}").into());
    }
    Ok(MemorySpace {
        coordinates,
        target,
        limit,
    })
}

fn part1(space: &MemorySpace) -> Result<usize> {
    let map = space.make_map(space.limit)?;
    dfs(&map, space.target).ok_or("no path to the exit".into())
}

fn part2(space: &MemorySpace) -> Result<String> {
    let mut left = space.limit;
    let mut right = space.coordinates.len() - 1;
    while left < right {
        let mid = (left + right) >> 1;
        let map = space.make_map(mid)?;
        if dfs(&map, space.target).is_none() {
            right = mid;
        } else {
            left = mid + 1;
        }
    }

    let p = space.coordinates[left - 1];
    Ok(format!("{},{}", p.x, p.y))
}

fn build_map(
    positions: &[Position],
    limit: usize,
    width: Int,
    height: Int,
) -> Result<CorruptionMap> {
    let limit = limit.min(positions.len());
    let set = positions[..limit].iter().collect::<HashSet<_>>();
    Ok(Grid::from_fn(width, height, |p| set.contains(&p))?)
}

fn dfs(map: &CorruptionMap, target: Position) -> Option<usize> {
    let mut elements = vec![Position::new(0, 0)];
    let mut visited = HashSet::new();
    let mut step = 0;
    while !elements.is_empty() {
        let mut next = Vec::new();
        for pos in elements {
            if pos == target {
                return Some(step);
            }
            if visited.contains(&pos) {
                continue;
            }
            visited.insert(pos);
            map.neighbors(pos)
                .filter(|(_, is_corrupted)| !**is_corrupted)
                .for_each(|(p, _)| {
                    next.push(p);
                });
        }
        elements = next;
        step += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let space = example()?;
        assert_eq!(part1(&space)?, 22);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let space = example()?;
        assert_eq!(part2(&space)?, "6,1");
        Ok(())
    }

    fn example() -> Result<MemorySpace> {
        let input = [
            "5,4", "4,2", "4,5", "3,0", "2,1", "6,3", "2,4", "1,5", "0,6", "3,3", "2,6", "5,1",
            "1,2", "5,5", "2,5", "6,5", "1,4", "0,4", "6,4", "1,1", "6,1", "1,0", "0,5", "1,6",
            "2,0",
        ];
        parse_memory_space(&input.join("\n"), Position::new(6, 6), 12)
    }
}
