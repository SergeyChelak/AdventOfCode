use algo::Direction;
use launcher::{ExitCode, Result};

use std::collections::{HashSet, VecDeque};

fn main() -> ExitCode {
    launcher::run("Day 16: The Floor Will Be Lava", parse, part1, part2)
}

fn turn(dir: &Direction, ch: char) -> Vec<Direction> {
    match (ch, dir) {
        ('/', Direction::Left) => vec![Direction::Down],
        ('/', Direction::Down) => vec![Direction::Left],
        ('/', Direction::Right) => vec![Direction::Up],
        ('/', Direction::Up) => vec![Direction::Right],

        ('\\', Direction::Left) => vec![Direction::Up],
        ('\\', Direction::Up) => vec![Direction::Left],
        ('\\', Direction::Right) => vec![Direction::Down],
        ('\\', Direction::Down) => vec![Direction::Right],

        ('-', Direction::Up) | ('-', Direction::Down) => vec![Direction::Left, Direction::Right],
        ('|', Direction::Left) | ('|', Direction::Right) => vec![Direction::Up, Direction::Down],
        _ => vec![*dir],
    }
}

#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
struct Location {
    row: usize,
    col: usize,
}

#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
struct Beam {
    dir: Direction,
    loc: Location,
}

fn parse(input: &str) -> Result<Vec<Vec<char>>> {
    let contraption = input
        .lines()
        .map(|s| s.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let cols = contraption.first().map_or(0, Vec::len);
    if cols == 0 {
        return Err("empty contraption".into());
    }
    if contraption.iter().any(|row| row.len() != cols) {
        return Err("lines of different length".into());
    }
    Ok(contraption)
}

fn next(contraption: &[Vec<char>], beam: &Beam) -> Vec<Beam> {
    let (row, col) = (beam.loc.row, beam.loc.col);
    let ch = contraption[row][col];
    let mut res = Vec::new();
    for dir in turn(&beam.dir, ch) {
        match dir {
            Direction::Up if row > 0 => res.push(Beam {
                dir,
                loc: Location { row: row - 1, col },
            }),
            Direction::Down if row < contraption.len() - 1 => res.push(Beam {
                dir,
                loc: Location { row: row + 1, col },
            }),
            Direction::Left if col > 0 => res.push(Beam {
                dir,
                loc: Location { row, col: col - 1 },
            }),
            Direction::Right if col < contraption[row].len() - 1 => res.push(Beam {
                dir,
                loc: Location { row, col: col + 1 },
            }),
            _ => {
                // no op
            }
        }
    }
    res
}

fn energized(contraption: &[Vec<char>], start: Beam) -> usize {
    let mut energized = HashSet::from([start]);
    let mut beams = VecDeque::from([start]);
    while !beams.is_empty() {
        let beam = beams
            .pop_front()
            .expect("Beams must contain 1 item at least");
        for next in next(contraption, &beam) {
            if energized.contains(&next) {
                continue;
            }
            energized.insert(next);
            beams.push_back(next);
        }
    }
    energized
        .iter()
        .map(|beam| beam.loc)
        .collect::<HashSet<_>>()
        .len()
}

fn part1(contraption: &[Vec<char>]) -> Result<usize> {
    let start = Beam {
        dir: Direction::Right,
        loc: Location { row: 0, col: 0 },
    };
    Ok(energized(contraption, start))
}

#[allow(clippy::needless_range_loop)]
fn part2(contraption: &[Vec<char>]) -> Result<usize> {
    let mut directions = Vec::new();
    for row in 0..contraption.len() {
        let right = Beam {
            dir: Direction::Right,
            loc: Location { row, col: 0 },
        };

        let left = Beam {
            dir: Direction::Left,
            loc: Location {
                row,
                col: contraption[row].len() - 1,
            },
        };
        directions.push(left);
        directions.push(right);
    }
    for col in 0..contraption[0].len() {
        let down = Beam {
            dir: Direction::Down,
            loc: Location { row: 0, col },
        };

        let up = Beam {
            dir: Direction::Left,
            loc: Location {
                row: contraption.len() - 1,
                col,
            },
        };
        directions.push(up);
        directions.push(down);
    }
    let max = directions
        .iter()
        .map(|beam| energized(contraption, *beam))
        .max()
        .expect("Expected at least 1 energized configuration");
    Ok(max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 46);
        Ok(())
    }

    #[test]
    fn ex2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 51);
        Ok(())
    }

    fn example() -> Result<Vec<Vec<char>>> {
        let lines = [
            r#".|...\...."#,
            r#"|.-.\....."#,
            r#".....|-..."#,
            r#"........|."#,
            r#".........."#,
            r#".........\"#,
            r#"..../.\\.."#,
            r#".-.-/..|.."#,
            r#".|....-|.\"#,
            r#"..//.|...."#,
        ];
        parse(&lines.join("\n"))
    }
}
