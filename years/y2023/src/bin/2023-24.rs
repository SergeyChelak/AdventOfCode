use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 24: Never Tell Me The Odds", parse, part1, part2)
}

type Number = f64;
const TOLERANCE: Number = 1e-10;

#[derive(Debug, Copy, Clone)]
struct Vector3d {
    x: Number,
    y: Number,
    z: Number,
}

impl Vector3d {
    fn sum(&self, other: &Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
        }
    }

    fn diff(&self, other: &Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }

    fn scalar_mul(&self, scalar: Number) -> Self {
        Self {
            x: self.x * scalar,
            y: self.y * scalar,
            z: self.z * scalar,
        }
    }

    fn scalar_div(&self, scalar: Number) -> Self {
        Self {
            x: self.x / scalar,
            y: self.y / scalar,
            z: self.z / scalar,
        }
    }

    fn dot_product(&self, other: &Self) -> Number {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    fn cross_product(&self, other: &Self) -> Vector3d {
        Self {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }
}

impl FromStr for Vector3d {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown vector `{value}`");
        let values = value
            .split(", ")
            .map(|s| s.trim().parse::<Number>().map_err(|_| unknown()))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let [x, y, z, ..] = values[..] else {
            return Err(unknown().into());
        };
        Ok(Self { x, y, z })
    }
}

struct Hailstone {
    position: Vector3d,
    velocity: Vector3d,
}

impl FromStr for Hailstone {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let (position, velocity) = value
            .split_once(" @ ")
            .ok_or_else(|| format!("unknown hailstone `{value}`"))?;
        Ok(Self {
            position: position.parse()?,
            velocity: velocity.parse()?,
        })
    }
}

impl Hailstone {
    fn position(&self, time: Number) -> Vector3d {
        self.position.sum(&self.velocity.scalar_mul(time))
    }
}

fn parse(input: &str) -> Result<Vec<Hailstone>> {
    let hailstones = input
        .lines()
        .map(str::parse)
        .collect::<Result<Vec<Hailstone>>>()?;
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
            let Vector3d { x, y, .. } = item2.position(t2);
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
        let p = hailstones[a].position.diff(&hailstones[b].position);
        let v = hailstones[a].velocity.diff(&hailstones[b].velocity);
        (p, v)
    };
    let (p1, v1) = relative(1, 0);
    let (p2, v2) = relative(2, 0);
    // t1 = -((p1 x p2) * v2) / ((v1 x p2) * v2)
    let t1 = -p1.cross_product(&p2).dot_product(&v2) / (v1.cross_product(&p2).dot_product(&v2));
    // t2 = -((p1 x p2) * v1) / ((p1 x v2) * v1)
    let t2 = -p1.cross_product(&p2).dot_product(&v1) / (p1.cross_product(&v2).dot_product(&v1));
    // c1 = position_1 + t1 * velocity_1
    let c1 = hailstones[1].position(t1);
    // c2 = position_2 + t2 * velocity_2
    let c2 = hailstones[2].position(t2);
    // v = (c2 - c1) / (t2 - t1)
    let v = c2.diff(&c1).scalar_div(t2 - t1);
    // p = c1 - t1 * v
    let p = c1.diff(&v.scalar_mul(t1));

    Ok(p.x + p.y + p.z)
}

fn intersection(a: &Hailstone, b: &Hailstone) -> Option<(Number, Number)> {
    let a_x = a.position.x; // A
    let a_dx = a.velocity.x; // alpha
    if a_dx.abs() < TOLERANCE {
        return None;
    }

    let a_y = a.position.y; // C
    let a_dy = a.velocity.y; // gamma

    let b_x = b.position.x; // B
    let b_dx = b.velocity.x; // beta

    let b_y = b.position.y; // D
    let b_dy = b.velocity.y; // delta

    // linear equation
    // a_x + t1 * a_dx = b_x + t2 * b_dx
    // a_y + t1 * a_dy = b_y + t2 * b_dy

    // solution
    // t2 = (alpha * D - alpha * C - gamma * B + gamma * A) / (gamma * beta - alpha * delta)
    // t1 = (B - A + beta * t2) / alpha

    let denom: Number = a_dy * b_dx - a_dx * b_dy;
    if denom.abs() < TOLERANCE {
        return None;
    }

    let t2 = (a_dx * b_y - a_dx * a_y - a_dy * b_x + a_dy * a_x) / denom;

    let t1 = (b_x - a_x + b_dx * t2) / a_dx;

    Some((t1, t2))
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
}
