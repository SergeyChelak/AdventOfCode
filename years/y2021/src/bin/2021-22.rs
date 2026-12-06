use algo::PlainInterval;
use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 22: Reactor Reboot", parse, part1, part2)
}

#[derive(Debug, Clone)]
struct Interval3<T> {
    x: PlainInterval<T>,
    y: PlainInterval<T>,
    z: PlainInterval<T>,
}

type Int = isize;
type Cube = Interval3<Int>;

impl FromStr for Cube {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let arr = value
            .split(',')
            .map(|s| {
                let (_, s) = s
                    .split_once('=')
                    .ok_or_else(|| format!("invalid interval format: `{s}`"))?;
                let interval = PlainInterval::parse(s, "..")?;
                if interval.begin > interval.end {
                    return Err(format!("the interval `{s}` ends before it begins").into());
                }
                Ok(interval)
            })
            .collect::<Result<Vec<_>>>()?;
        let &[x, y, z] = arr.as_slice() else {
            return Err(format!("three intervals are expected: `{value}`").into());
        };
        Ok(Self { x, y, z })
    }
}

impl Cube {
    fn is_small(&self) -> bool {
        [&self.x, &self.y, &self.z]
            .iter()
            .all(|i| i.begin >= -50 && i.end <= 50)
    }

    fn intersection(&self, other: &Self) -> Option<Cube> {
        let x = self.x.intersection(&other.x)?;
        let y = self.y.intersection(&other.y)?;
        let z = self.z.intersection(&other.z)?;
        let cube = Self { x, y, z };
        Some(cube)
    }

    fn square(&self) -> Int {
        [&self.x, &self.y, &self.z]
            .iter()
            .map(|int| length(int))
            .product()
    }
}

fn length(interval: &PlainInterval<Int>) -> isize {
    interval.end - interval.begin + 1
}

#[derive(Debug, Clone)]
struct Cuboid {
    cube: Cube,
    weight: Int,
}

impl FromStr for Cuboid {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let (is_on, interval) = value
            .split_once(' ')
            .ok_or_else(|| format!("invalid entry format: `{value}`"))?;
        let cube = interval.parse()?;
        let weight = if is_on == "on" { 1 } else { -1 };
        Ok(Self { weight, cube })
    }
}

fn parse(input: &str) -> Result<Vec<Cuboid>> {
    input.lines().map(str::parse).collect()
}

fn part1(cuboids: &[Cuboid]) -> Result<Int> {
    Ok(calculate(
        cuboids
            .iter()
            .filter(|val| val.cube.is_small())
            .cloned()
            .collect(),
    ))
}

fn part2(cuboids: &[Cuboid]) -> Result<Int> {
    Ok(calculate(cuboids.to_vec()))
}

fn calculate(input: Vec<Cuboid>) -> Int {
    let mut elements = input.into_iter().rev().collect::<Vec<_>>();
    let mut aligned = Vec::<Cuboid>::new();
    while let Some(n) = elements.pop() {
        let mut intersections = aligned
            .iter()
            .filter_map(|c| {
                let inter = c.cube.intersection(&n.cube)?;
                let next = Cuboid {
                    cube: inter,
                    weight: -c.weight,
                };
                Some(next)
            })
            .collect::<Vec<_>>();
        if n.weight > 0 {
            aligned.push(n);
        }
        aligned.append(&mut intersections);
    }

    aligned
        .into_iter()
        .map(|val| val.weight * val.cube.square())
        .sum::<Int>()
}
