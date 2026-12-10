use algo::{Counter, HyperPoint};
use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 20: Particle Swarm", parse, part1, part2)
}

type Value = i32;
type Value3d = HyperPoint<Value, 3>;

fn parse_vector(s: &str) -> Result<Value3d> {
    Ok(HyperPoint(parsing::exact_numbers(s)?))
}

#[derive(Clone, Copy)]
struct Particle {
    position: Value3d,
    speed: Value3d,
    acceleration: Value3d,
}

impl FromStr for Particle {
    type Err = launcher::Error;

    fn from_str(s: &str) -> Result<Self> {
        let vectors = s
            .split(", ")
            .map(parse_vector)
            .collect::<Result<Vec<_>>>()?;
        let &[position, speed, acceleration] = vectors.as_slice() else {
            return Err("a particle is described by its position, speed and acceleration".into());
        };
        Ok(Self {
            position,
            speed,
            acceleration,
        })
    }
}

impl Particle {
    fn distance(&self) -> Value {
        self.position.manhattan_distance(Value3d::zero())
    }

    fn teak(&mut self) {
        self.speed += self.acceleration;
        self.position += self.speed;
    }
}

fn parse(input: &str) -> Result<Vec<Particle>> {
    Ok(parsing::lines(input)?)
}

fn part1(particles: &[Particle]) -> Result<usize> {
    let mut particles = particles.to_vec();
    for _ in 0..1000 {
        particles.iter_mut().for_each(|p| p.teak());
    }
    let closest = particles
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.distance().cmp(&b.1.distance()))
        .ok_or("particles list shouldn't be empty")?
        .0;
    Ok(closest)
}

fn part2(particles: &[Particle]) -> Result<usize> {
    let mut particles = particles.to_vec();
    for _ in 0..1000 {
        particles.iter_mut().for_each(Particle::teak);
        let positions = particles.iter().map(|p| p.position).collect::<Counter<_>>();
        particles.retain(|p| positions.get(&p.position) < 2);
    }
    Ok(particles.len())
}
