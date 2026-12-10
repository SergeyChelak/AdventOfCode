use algo::{Grid, Point2d, binary_search, search};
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
    let coordinates = parsing::lines::<Position>(input)?;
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
    steps_to_target(&map, space.target).ok_or("no path to the exit".into())
}

fn part2(space: &MemorySpace) -> Result<String> {
    let is_cut_off = |count: usize| -> Result<bool> {
        let map = space.make_map(count)?;
        Ok(steps_to_target(&map, space.target).is_none())
    };
    let counts = space.limit..=space.coordinates.len();
    let count = binary_search(counts, is_cut_off)?.ok_or("the exit is never cut off")?;
    let p = space.coordinates[count - 1];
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

fn steps_to_target(map: &CorruptionMap, target: Position) -> Option<usize> {
    let safe_neighbors = |from: &Position| {
        let safe = map
            .neighbors(*from)
            .filter(|(_, is_corrupted)| !**is_corrupted);
        safe.map(|(next, _)| next)
    };
    search::bfs(Position::new(0, 0), safe_neighbors, |pos| *pos == target)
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

    #[test]
    fn last_byte_may_be_the_one_that_cuts_the_exit_off() -> Result<()> {
        let space = parse_memory_space("1,0\n0,1", Position::new(1, 1), 1)?;
        assert_eq!(part2(&space)?, "0,1");
        Ok(())
    }

    #[test]
    fn exit_that_is_never_cut_off_is_an_error() -> Result<()> {
        let space = parse_memory_space("1,0", Position::new(1, 1), 1)?;
        assert!(part2(&space).is_err());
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
