use algo::Direction;
use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};

fn main() -> ExitCode {
    launcher::run("Day 22: Sporifica Virus", parse, part1, part2)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Clean,
    Weakened,
    Infected,
    Flagged,
}

impl State {
    fn next_state(&self) -> Self {
        match self {
            Self::Clean => Self::Weakened,
            Self::Weakened => Self::Infected,
            Self::Infected => Self::Flagged,
            Self::Flagged => Self::Clean,
        }
    }
}

type PointScalar = isize;

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
struct Point {
    row: PointScalar,
    col: PointScalar,
}

impl Point {
    fn move_dir(&mut self, dir: &Direction) {
        match dir {
            Direction::Up => self.row -= 1,
            Direction::Left => self.col -= 1,
            Direction::Down => self.row += 1,
            Direction::Right => self.col += 1,
        }
    }
}

struct Grid {
    center: Point,
    infected: HashSet<Point>,
}

fn parse(input: &str) -> Result<Grid> {
    let lines = input.lines().collect::<Vec<_>>();
    if lines.is_empty() {
        return Err("empty grid".into());
    }
    let mut infected = HashSet::new();
    lines.iter().enumerate().for_each(|(row, line)| {
        line.chars()
            .enumerate()
            .filter(|(_, ch)| *ch == '#')
            .for_each(|(col, _)| {
                let point = Point {
                    row: row as PointScalar,
                    col: col as PointScalar,
                };
                infected.insert(point);
            });
    });
    let center = {
        let rows = lines.len() as PointScalar;
        let cols = lines[0].chars().count() as PointScalar;
        Point {
            row: rows / 2,
            col: cols / 2,
        }
    };
    Ok(Grid { center, infected })
}

fn part1(grid: &Grid) -> Result<usize> {
    let mut state = grid.infected.clone();
    let mut ptr = grid.center;
    let mut dir = Direction::Up;
    let mut count = 0;
    for _ in 0..10_000 {
        let is_infected = state.contains(&ptr);
        dir = if is_infected {
            state.remove(&ptr);
            dir.turn_right()
        } else {
            count += 1;
            state.insert(ptr);
            dir.turn_left()
        };
        ptr.move_dir(&dir);
    }
    Ok(count)
}

fn part2(grid: &Grid) -> Result<usize> {
    let mut count = 0;
    let mut cluster = {
        let mut map: HashMap<Point, State> = HashMap::new();
        grid.infected.iter().for_each(|x| {
            map.insert(*x, State::Infected);
        });
        map
    };
    let mut dir = Direction::Up;
    let mut ptr = grid.center;
    for _ in 0..10000000 {
        let state = cluster.entry(ptr).or_insert(State::Clean);
        dir = match state {
            State::Clean => dir.turn_left(),
            State::Weakened => dir,
            State::Infected => dir.turn_right(),
            State::Flagged => dir.opposite(),
        };
        *state = state.next_state();
        if *state == State::Infected {
            count += 1;
        }
        ptr.move_dir(&dir);
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        let lines = ["..#", "#..", "..."];
        let grid = parse(&lines.join("\n"))?;
        assert_eq!(part1(&grid)?, 5587);
        Ok(())
    }
}
