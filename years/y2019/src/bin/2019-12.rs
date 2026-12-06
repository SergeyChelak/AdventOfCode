use algo::lcm;
use launcher::{ExitCode, Result};
use regex::Regex;

fn main() -> ExitCode {
    launcher::run("Day 12: The N-Body Problem", parse, part1, part2)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Point3D<T> {
    x: T,
    y: T,
    z: T,
}

impl<T> Point3D<T> {
    fn new(x: T, y: T, z: T) -> Self {
        Self { x, y, z }
    }
}

type Int = i64;
type Point = Point3D<Int>;

impl Point {
    fn zero() -> Self {
        Self::new(0, 0, 0)
    }

    fn add(&mut self, other: &Self) {
        self.x += other.x;
        self.y += other.y;
        self.z += other.z;
    }

    fn negative(&self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }

    fn gravity_vector(&self, other: &Self) -> Self {
        let gravity = |a: Int, b: Int| -> Int {
            if a > b {
                return -1;
            }
            if a < b {
                return 1;
            }
            0
        };
        Self {
            x: gravity(self.x, other.x),
            y: gravity(self.y, other.y),
            z: gravity(self.z, other.z),
        }
    }

    fn energy(&self) -> Int {
        [self.x, self.y, self.z].iter().map(|x| x.abs()).sum()
    }
}

struct Simulation {
    position: Vec<Point>,
    velocity: Vec<Point>,
    gravity: Vec<Point>,
}

impl Simulation {
    fn new(initial: &[Point]) -> Self {
        let count = initial.len();
        let position = initial.to_owned();
        let velocity = vec![Point::zero(); count];
        let gravity = vec![Point::zero(); count];
        Self {
            position,
            velocity,
            gravity,
        }
    }

    fn step_simulate(&mut self) {
        let count = self.position.len();
        self.gravity.iter_mut().for_each(|x| {
            *x = Point::zero();
        });
        for (i, i_pos) in self.position.iter().enumerate().take(count - 1) {
            for (j, j_pos) in self.position.iter().enumerate().skip(1 + i) {
                let g = i_pos.gravity_vector(j_pos);
                self.gravity[i].add(&g);
                self.gravity[j].add(&g.negative());
            }
        }
        self.velocity
            .iter_mut()
            .zip(self.gravity.iter())
            .for_each(|(v, a)| v.add(a));
        self.position
            .iter_mut()
            .zip(self.velocity.iter())
            .for_each(|(p, v)| p.add(v));
    }

    fn simulate(&mut self, steps: usize) {
        for _ in 0..steps {
            self.step_simulate();
        }
    }

    fn total_energy(&self) -> Int {
        self.position
            .iter()
            .zip(self.velocity.iter())
            .map(|(a, b)| a.energy() * b.energy())
            .sum::<Int>()
    }
}

impl TryFrom<&str> for Point {
    type Error = launcher::Error;

    fn try_from(value: &str) -> Result<Self> {
        let Some(captures) = Regex::new(r"<x=(-?\d*), y=(-?\d*), z=(-?\d*)>")
            .map_err(|e| format!("regex parse error: {e:?}"))?
            .captures(value)
        else {
            return Err(format!("unknown moon `{value}`").into());
        };
        let coordinates = captures
            .iter()
            .skip(1)
            .filter_map(|x| x.map(|x| x.as_str()))
            .map_while(|x| x.parse::<Int>().ok())
            .collect::<Vec<_>>();
        if coordinates.len() != 3 {
            return Err(format!(
                "failed to parse `{value}`: only {} coordinates passed",
                coordinates.len()
            )
            .into());
        }
        Ok(Self {
            x: coordinates[0],
            y: coordinates[1],
            z: coordinates[2],
        })
    }
}

fn parse(input: &str) -> Result<Vec<Point>> {
    let moons = input
        .lines()
        .map(Point::try_from)
        .collect::<Result<Vec<_>>>()?;
    if moons.is_empty() {
        return Err("no moons".into());
    }
    Ok(moons)
}

fn part1(moons: &[Point]) -> Result<Int> {
    let mut simulation = Simulation::new(moons);
    simulation.simulate(1000);
    Ok(simulation.total_energy())
}

fn part2(moons: &[Point]) -> Result<usize> {
    let count = moons.len();

    let mut simulation = Simulation::new(moons);
    let mut step = 0usize;

    let mut axes = [0usize; 3];

    while axes.contains(&0) {
        simulation.step_simulate();
        step += 1;
        let mut x_count = 0;
        let mut y_count = 0;
        let mut z_count = 0;
        for (i, (p, v)) in simulation
            .position
            .iter()
            .zip(simulation.velocity.iter())
            .enumerate()
        {
            if p.x == moons[i].x && v.x == 0 {
                x_count += 1;
            }
            if p.y == moons[i].y && v.y == 0 {
                y_count += 1;
            }
            if p.z == moons[i].z && v.z == 0 {
                z_count += 1;
            }
        }

        if x_count == count && axes[0] == 0 {
            axes[0] = step;
        }

        if y_count == count && axes[1] == 0 {
            axes[1] = step;
        }

        if z_count == count && axes[2] == 0 {
            axes[2] = step;
        }
    }
    Ok(axes.iter().fold(1, |acc, x| lcm(acc, *x)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_example() {
        let inp = "<x=-15, y=-14, z=12>";
        let point = Point::try_from(inp).expect("Failed to parse");
        assert_eq!(point.x, -15);
        assert_eq!(point.y, -14);
        assert_eq!(point.z, 12);
    }

    #[test]
    fn simulate() -> Result<()> {
        let inp = [
            "<x=-1, y=0, z=2>",
            "<x=2, y=-10, z=-7>",
            "<x=4, y=-8, z=8>",
            "<x=3, y=5, z=-1>",
        ];
        let moons = parse(&inp.join("\n"))?;
        let mut simulation = Simulation::new(&moons);
        simulation.simulate(10);
        assert_eq!(simulation.total_energy(), 179);
        Ok(())
    }

    #[test]
    fn case_1() -> Result<()> {
        let inp = [
            "<x=-1, y=0, z=2>",
            "<x=2, y=-10, z=-7>",
            "<x=4, y=-8, z=8>",
            "<x=3, y=5, z=-1>",
        ];
        let moons = parse(&inp.join("\n"))?;
        assert_eq!(part2(&moons)?, 2772);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let inp = [
            "<x=-8, y=-10, z=0>",
            "<x=5, y=5, z=10>",
            "<x=2, y=-7, z=3>",
            "<x=9, y=-8, z=-3>",
        ];
        let moons = parse(&inp.join("\n"))?;
        assert_eq!(part2(&moons)?, 4686774924);
        Ok(())
    }
}
