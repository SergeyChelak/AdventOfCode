use algo::{Point2d, search};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run(
        "Day 13: A Maze of Twisty Little Cubicles",
        parse,
        part1,
        part2,
    )
}

type Coordinate = Point2d<u32>;

const START: Coordinate = Coordinate::new(1, 1);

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

    fn min_steps(&self, x: u32, y: u32) -> Option<usize> {
        let target = Coordinate { x, y };
        search::bfs(START, |pos| self.open_adjacent(pos), |pos| *pos == target)
    }

    fn distinct_locations(&self, steps: usize) -> usize {
        search::reachable([START], |pos| self.open_adjacent(pos))
            .take_while(|(_, distance)| *distance <= steps)
            .count()
    }

    fn open_adjacent(&self, pos: &Coordinate) -> Vec<Coordinate> {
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
        adj.retain(|p| self.is_open(p));
        adj
    }
}

fn parse(input: &str) -> Result<u32> {
    Ok(input.trim_end().parse::<u32>()?)
}

fn part1(fav_number: &u32) -> Result<usize> {
    Maze::with_fav_number(*fav_number)
        .min_steps(31, 39)
        .ok_or("position isn't reachable".into())
}

fn part2(fav_number: &u32) -> Result<usize> {
    Ok(Maze::with_fav_number(*fav_number).distinct_locations(50))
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
