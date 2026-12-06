use algo::Point2d;
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run(
        "Day 13: A Maze of Twisty Little Cubicles",
        parse,
        part1,
        part2,
    )
}

type Coordinate = Point2d<u32>;

fn is_equal(pos: &Coordinate, other: &Option<Coordinate>) -> bool {
    if let Some(other) = other {
        pos == other
    } else {
        false
    }
}

struct Maze {
    fav_number: u32,
}

impl Maze {
    fn with_fav_number(fav_number: u32) -> Self {
        Self { fav_number }
    }

    fn is_open(&self, pos: &Coordinate) -> bool {
        let (x, y) = (pos.x, pos.y);
        let mut val = x * x + 3 * x + 2 * x * y + y + y * y + self.fav_number;
        let mut bits = 0;
        while val > 0 {
            if val & 1 == 1 {
                bits += 1;
            }
            val >>= 1;
        }
        bits % 2 == 0
    }

    fn min_steps(&self, x: u32, y: u32) -> Option<u32> {
        self.search(Some(Coordinate { x, y }), None).map(|v| v.0)
    }

    fn distinct_locations(&self, steps: u32) -> Option<u32> {
        self.search(None, Some(steps)).map(|v| v.1)
    }

    fn search(
        &self,
        target_pos: Option<Coordinate>,
        target_steps: Option<u32>,
    ) -> Option<(u32, u32)> {
        let mut positions = Vec::new();
        let mut visited = HashSet::new();
        {
            let pos = Coordinate::new(1, 1);
            positions.push(pos);
            visited.insert(pos);
        }
        let mut steps = 0;
        let mut locations = 1;
        while !positions.is_empty() {
            if let Some(val) = target_steps
                && val == steps
            {
                return Some((steps, locations));
            }
            let mut next_positions = Vec::with_capacity(4 * positions.len());
            for pos in positions {
                if is_equal(&pos, &target_pos) {
                    return Some((steps, locations));
                } else {
                    let (i, j) = (pos.x, pos.y);
                    let mut adj = Vec::with_capacity(4);
                    if i > 0 {
                        adj.push(Coordinate::new(i - 1, j));
                    }
                    if j > 0 {
                        adj.push(Coordinate::new(i, j - 1));
                    }
                    adj.push(Coordinate::new(i + 1, j));
                    adj.push(Coordinate::new(i, j + 1));
                    for p in adj.iter() {
                        if !visited.contains(p) && self.is_open(p) {
                            visited.insert(*p);
                            next_positions.push(*p);
                            locations += 1;
                        }
                    }
                }
            }
            steps += 1;
            positions = next_positions;
        }
        None
    }
}

fn parse(input: &str) -> Result<u32> {
    Ok(input.trim_end().parse::<u32>()?)
}

fn part1(fav_number: &u32) -> Result<u32> {
    Maze::with_fav_number(*fav_number)
        .min_steps(31, 39)
        .ok_or("position isn't reachable".into())
}

fn part2(fav_number: &u32) -> Result<u32> {
    Maze::with_fav_number(*fav_number)
        .distinct_locations(50)
        .ok_or("can't reach the specified amount of steps".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo() {
        let value = Maze::with_fav_number(10)
            .min_steps(7, 4)
            .expect("should be found");
        assert_eq!(value, 11);
    }
}
