use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 1: No Time for a Taxicab", parse, part1, part2)
}

enum Maneuver {
    Left(i32),
    Right(i32),
}

impl Maneuver {
    fn with_str(s: &str) -> Result<Self> {
        let unknown = || format!("unknown maneuver `{s}`");
        let (dir, steps) = s.split_at_checked(1).ok_or_else(unknown)?;
        let steps = steps.parse::<i32>().map_err(|_| unknown())?;
        match dir {
            "L" => Ok(Maneuver::Left(steps)),
            "R" => Ok(Maneuver::Right(steps)),
            _ => Err(unknown().into()),
        }
    }
}

enum Pole {
    North,
    South,
    East,
    West,
}

impl Pole {
    fn next(&self, maneuver: &Maneuver) -> Self {
        let is_left = matches!(maneuver, Maneuver::Left(_));
        match self {
            Pole::North => {
                if is_left {
                    Pole::West
                } else {
                    Pole::East
                }
            }
            Pole::West => {
                if is_left {
                    Pole::South
                } else {
                    Pole::North
                }
            }
            Pole::East => {
                if is_left {
                    Pole::North
                } else {
                    Pole::South
                }
            }
            Pole::South => {
                if is_left {
                    Pole::East
                } else {
                    Pole::West
                }
            }
        }
    }
}

type Location = [i32; 2];

fn calc_distance(pos: Option<Location>) -> i32 {
    if let Some(pos) = pos {
        pos.iter().map(|x| x.abs()).sum()
    } else {
        0
    }
}

struct NavigationIterator<'a> {
    pole: Pole,
    route: &'a [Maneuver],
    position: usize,
    location: Location,
}

impl<'a> NavigationIterator<'a> {
    fn new(pole: Pole, route: &'a [Maneuver]) -> Self {
        Self {
            pole,
            route,
            position: 0,
            location: [0, 0],
        }
    }
}

impl Iterator for NavigationIterator<'_> {
    type Item = Location;

    fn next(&mut self) -> Option<Self::Item> {
        if self.position < self.route.len() {
            let coord = if matches!(self.pole, Pole::North | Pole::South) {
                0
            } else {
                1
            };
            let item = &self.route[self.position];
            let mut steps = match item {
                Maneuver::Left(s) => -*s,
                Maneuver::Right(s) => *s,
            };
            if matches!(self.pole, Pole::South | Pole::East) {
                steps = -steps;
            }
            self.location[coord] += steps;
            self.pole = self.pole.next(item);
            self.position += 1;
            Some(self.location)
        } else {
            None
        }
    }
}

fn parse(input: &str) -> Result<Vec<Maneuver>> {
    input.trim().split(", ").map(Maneuver::with_str).collect()
}

fn part1(route: &[Maneuver]) -> Result<i32> {
    let pos = NavigationIterator::new(Pole::North, route).last();
    Ok(calc_distance(pos))
}

fn part2(route: &[Maneuver]) -> Result<i32> {
    let mut locations: HashSet<[i32; 2]> = HashSet::new();
    let mut prev = [0i32, 0i32];
    for pos in NavigationIterator::new(Pole::North, route) {
        let axe = if pos[0] == prev[0] { 1 } else { 0 };
        let step = if pos[axe] > prev[axe] { 1 } else { -1 };
        let mut coord = prev;
        while coord[axe] != pos[axe] {
            coord[axe] += step;
            if locations.contains(&coord) {
                return Ok(calc_distance(Some(coord)));
            }
            locations.insert(coord);
        }
        prev = pos;
    }
    Err("no location is visited twice".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_case1() -> Result<()> {
        let route = vec![Maneuver::Right(2), Maneuver::Left(3)];
        assert_eq!(part1(&route)?, 5);
        Ok(())
    }

    #[test]
    fn path_case2() -> Result<()> {
        let route = vec![Maneuver::Right(2), Maneuver::Right(2), Maneuver::Right(2)];
        assert_eq!(part1(&route)?, 2);
        Ok(())
    }

    #[test]
    fn path_case3() -> Result<()> {
        let route = vec![
            Maneuver::Right(5),
            Maneuver::Left(5),
            Maneuver::Right(5),
            Maneuver::Right(3),
        ];
        assert_eq!(part1(&route)?, 12);
        Ok(())
    }

    #[test]
    fn pt2() -> Result<()> {
        let route = vec![
            Maneuver::Right(8),
            Maneuver::Right(4),
            Maneuver::Right(4),
            Maneuver::Right(8),
        ];
        assert_eq!(part2(&route)?, 4);
        Ok(())
    }
}
