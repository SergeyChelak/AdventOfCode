use algo::{
    HyperPoint,
    linear::{self, Solution},
};
use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 24: Never Tell Me The Odds", parse, part1, part2)
}

type Number = f64;

type Vector3d = HyperPoint<Number, 3>;

struct Hailstone {
    position: Vector3d,
    velocity: Vector3d,
}

impl FromStr for Hailstone {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let (position, velocity) = parsing::pair(value, " @ ")?;
        Ok(Self {
            position: parsing::value(position)?,
            velocity: parsing::value(velocity)?,
        })
    }
}

impl Hailstone {
    fn position(&self, time: Number) -> Vector3d {
        self.position + self.velocity * time
    }
}

fn parse(input: &str) -> Result<Vec<Hailstone>> {
    let hailstones = parsing::lines::<Hailstone>(input)?;
    if hailstones.is_empty() {
        return Err("no hailstones".into());
    }
    Ok(hailstones)
}

fn path_cross_count(hailstones: &[Hailstone], min: Number, max: Number) -> usize {
    let mut count = 0;
    let len = hailstones.len();
    for (c, item1) in hailstones.iter().take(len - 1).enumerate() {
        for item2 in hailstones.iter().skip(c + 1) {
            let Some((t1, t2)) = intersection(item1, item2) else {
                continue;
            };
            if t1 < 0.0 || t2 < 0.0 {
                continue;
            }
            let HyperPoint([x, y, _]) = item2.position(t2);
            if x > min && x < max && y > min && y < max {
                count += 1;
            }
        }
    }
    count
}

fn part1(hailstones: &[Hailstone]) -> Result<usize> {
    Ok(path_cross_count(
        hailstones,
        200000000000000.0,
        400000000000000.0,
    ))
}

fn part2(hailstones: &[Hailstone]) -> Result<Number> {
    // https://www.reddit.com/r/adventofcode/comments/18pnycy/2023_day_24_solutions/
    if hailstones.len() < 3 {
        return Err("three hailstones are needed at least".into());
    }
    let relative = |a: usize, b: usize| -> (Vector3d, Vector3d) {
        let p = hailstones[a].position - hailstones[b].position;
        let v = hailstones[a].velocity - hailstones[b].velocity;
        (p, v)
    };
    let (p1, v1) = relative(1, 0);
    let (p2, v2) = relative(2, 0);
    // t1 = -((p1 x p2) * v2) / ((v1 x p2) * v2)
    let t1 = -p1.cross(p2).dot(v2) / v1.cross(p2).dot(v2);
    // t2 = -((p1 x p2) * v1) / ((p1 x v2) * v1)
    let t2 = -p1.cross(p2).dot(v1) / p1.cross(v2).dot(v1);
    // c1 = position_1 + t1 * velocity_1
    let c1 = hailstones[1].position(t1);
    // c2 = position_2 + t2 * velocity_2
    let c2 = hailstones[2].position(t2);
    let v = (c2 - c1) / (t2 - t1);
    let p = c1 - t1 * v;

    Ok(p.0.iter().sum())
}

/// The times at which each of the two hailstones is at the point where their paths cross.
fn intersection(a: &Hailstone, b: &Hailstone) -> Option<(Number, Number)> {
    // a.position + t1 * a.velocity = b.position + t2 * b.velocity: along x, and along y
    let HyperPoint([dx, dy, _]) = b.position - a.position;
    let HyperPoint([ax, ay, _]) = a.velocity;
    let HyperPoint([bx, by, _]) = b.velocity;
    let equations = [([ax, -bx], dx), ([ay, -by], dy)];
    match linear::solve(&equations) {
        Ok(Solution::Unique(times)) => Some((*times.first()?, *times.get(1)?)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() -> Result<()> {
        let input = [
            "19, 13, 30 @ -2,  1, -2",
            "18, 19, 22 @ -1, -1, -2",
            "20, 25, 34 @ -2, -2, -4",
            "12, 31, 28 @ -1, -2, -1",
            "20, 19, 15 @  1, -5, -3",
        ];
        let hailstones = parse(&input.join("\n"))?;
        assert_eq!(path_cross_count(&hailstones, 7.0, 27.0), 2);
        Ok(())
    }

    #[test]
    fn ex2() -> Result<()> {
        let input = [
            "19, 13, 30 @ -2,  1, -2",
            "18, 19, 22 @ -1, -1, -2",
            "20, 25, 34 @ -2, -2, -4",
            "12, 31, 28 @ -1, -2, -1",
            "20, 19, 15 @  1, -5, -3",
        ];
        let hailstones = parse(&input.join("\n"))?;
        assert_eq!(part2(&hailstones)?, 47.0);
        Ok(())
    }
}
