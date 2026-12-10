use algo::HyperPoint;
use launcher::{ExitCode, Result};
use num_integer::lcm;

fn main() -> ExitCode {
    launcher::run("Day 12: The N-Body Problem", parse, part1, part2)
}

type Int = i64;
type Point = HyperPoint<Int, 3>;

fn gravity_vector(moon: Point, other: Point) -> Point {
    let gravity = |a: Int, b: Int| -> Int {
        if a > b {
            return -1;
        }
        if a < b {
            return 1;
        }
        0
    };
    HyperPoint([
        gravity(moon.x(), other.x()),
        gravity(moon.y(), other.y()),
        gravity(moon.z(), other.z()),
    ])
}

fn energy(point: Point) -> Int {
    point.manhattan_distance(Point::zero())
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
                let g = gravity_vector(*i_pos, *j_pos);
                self.gravity[i] += g;
                self.gravity[j] -= g;
            }
        }
        self.velocity
            .iter_mut()
            .zip(self.gravity.iter())
            .for_each(|(v, a)| *v += *a);
        self.position
            .iter_mut()
            .zip(self.velocity.iter())
            .for_each(|(p, v)| *p += *v);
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
            .map(|(a, b)| energy(*a) * energy(*b))
            .sum::<Int>()
    }
}

fn parse_moon(value: &str) -> Result<Point> {
    Ok(HyperPoint(parsing::exact_numbers(value)?))
}

fn parse(input: &str) -> Result<Vec<Point>> {
    let moons = parsing::lines_with(input, parse_moon)?;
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
            if p.x() == moons[i].x() && v.x() == 0 {
                x_count += 1;
            }
            if p.y() == moons[i].y() && v.y() == 0 {
                y_count += 1;
            }
            if p.z() == moons[i].z() && v.z() == 0 {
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
        let point = parse_moon(inp).expect("Failed to parse");
        assert_eq!(point, HyperPoint([-15, -14, 12]));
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
