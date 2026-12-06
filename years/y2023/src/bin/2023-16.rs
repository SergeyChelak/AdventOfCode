use algo::{Direction, Grid, Point2d};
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

type Location = Point2d<usize>;
type Contraption = Grid<char, usize>;

#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
struct Beam {
    dir: Direction,
    loc: Location,
}

fn parse(input: &str) -> Result<Contraption> {
    let contraption: Contraption = input.parse()?;
    if contraption.is_empty() {
        return Err("empty contraption".into());
    }
    Ok(contraption)
}

fn next(contraption: &Contraption, beam: &Beam) -> Vec<Beam> {
    let ch = contraption[beam.loc];
    let mut res = Vec::new();
    for dir in turn(&beam.dir, ch) {
        if let Some((loc, _)) = contraption.neighbor(beam.loc, dir) {
            res.push(Beam { dir, loc });
        }
    }
    res
}

fn energized(contraption: &Contraption, start: Beam) -> usize {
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

fn part1(contraption: &Contraption) -> Result<usize> {
    let start = Beam {
        dir: Direction::Right,
        loc: Location::new(0, 0),
    };
    Ok(energized(contraption, start))
}

fn part2(contraption: &Contraption) -> Result<usize> {
    let (width, height) = (contraption.width(), contraption.height());
    let mut directions = Vec::new();
    for row in 0..height {
        let right = Beam {
            dir: Direction::Right,
            loc: Location::new(0, row),
        };

        let left = Beam {
            dir: Direction::Left,
            loc: Location::new(width - 1, row),
        };
        directions.push(left);
        directions.push(right);
    }
    for col in 0..width {
        let down = Beam {
            dir: Direction::Down,
            loc: Location::new(col, 0),
        };

        let up = Beam {
            dir: Direction::Left,
            loc: Location::new(col, height - 1),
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

    fn example() -> Result<Contraption> {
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
