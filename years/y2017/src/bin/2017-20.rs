use launcher::{ExitCode, Result};

use std::collections::HashMap;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 20: Particle Swarm", parse, part1, part2)
}

type Value = i32;

#[derive(Clone, Copy, Hash, Eq, PartialEq)]
struct Value3d {
    x: Value,
    y: Value,
    z: Value,
}

impl FromStr for Value3d {
    type Err = launcher::Error;

    fn from_str(s: &str) -> Result<Self> {
        let [x, y, z] = parsing::exact_numbers(s)?;
        Ok(Value3d { x, y, z })
    }
}

impl Value3d {
    fn plus(&mut self, other: &Self) {
        self.x += other.x;
        self.y += other.y;
        self.z += other.z;
    }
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
        let vectors = parsing::list(s, ", ")?;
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
        let p = &self.position;
        p.x.abs() + p.y.abs() + p.z.abs()
    }

    fn teak(&mut self) {
        self.speed.plus(&self.acceleration);
        self.position.plus(&self.speed);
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
        let mut pos_map: HashMap<Value3d, usize> = HashMap::new();
        particles.iter_mut().for_each(|p| {
            p.teak();
            let count = pos_map.entry(p.position).or_default();
            *count += 1;
        });
        particles.retain(|p| {
            let count = pos_map.get(&p.position).unwrap_or(&0);
            *count < 2
        });
    }
    Ok(particles.len())
}
