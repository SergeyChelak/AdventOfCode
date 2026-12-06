use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 1: Secret Entrance", parse, part1, part2)
}

enum RotateDirection {
    Left,
    Right,
}

struct Rotation {
    direction: RotateDirection,
    count: usize,
}

const DIAL_SIZE: usize = 100;

impl FromStr for Rotation {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown rotation `{value}`");
        let (dir, count) = value.split_at_checked(1).ok_or_else(unknown)?;
        let direction = match dir {
            "L" => RotateDirection::Left,
            "R" => RotateDirection::Right,
            _ => return Err(unknown().into()),
        };
        let count = count.parse::<usize>().map_err(|_| unknown())?;

        Ok(Self { direction, count })
    }
}

fn parse(input: &str) -> Result<Vec<Rotation>> {
    input.lines().map(str::parse).collect()
}

fn part1(rotations: &[Rotation]) -> Result<usize> {
    let mut point = 50usize;
    let mut password = 0usize;
    for rot in rotations {
        let count = rot.count % DIAL_SIZE;
        point = match rot.direction {
            RotateDirection::Left => point + DIAL_SIZE - count,
            RotateDirection::Right => point + count,
        } % DIAL_SIZE;
        if point == 0 {
            password += 1;
        }
    }
    Ok(password)
}

fn part2(rotations: &[Rotation]) -> Result<usize> {
    let mut point = 50usize;
    let mut password = 0usize;
    for rot in rotations {
        let count = rot.count % DIAL_SIZE;
        password += rot.count / DIAL_SIZE;
        let new_point = match rot.direction {
            RotateDirection::Left => point + DIAL_SIZE - count,
            RotateDirection::Right => point + count,
        } % DIAL_SIZE;

        match rot.direction {
            _ if new_point == 0 => password += 1,
            _ if point == 0 => {}
            RotateDirection::Left if new_point > point => password += 1,
            RotateDirection::Right if new_point < point => password += 1,
            _ => {}
        }
        point = new_point;
    }
    Ok(password)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Result<Vec<Rotation>> {
        let input = [
            "L68", "L30", "R48", "L5", "R60", "L55", "L1", "L99", "R14", "L82",
        ];
        parse(&input.join("\n"))
    }

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 3);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 6);
        Ok(())
    }
}
