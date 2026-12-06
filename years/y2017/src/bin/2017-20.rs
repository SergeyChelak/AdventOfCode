use algo::remove_first_and_last;
use launcher::{ExitCode, Result};

use std::collections::HashMap;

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

impl Value3d {
    fn from_str(s: &str) -> Result<Self> {
        let unknown = || format!("unknown vector `{s}`");
        let tokens = s.split_once('=').ok_or_else(unknown)?;
        let tokens = remove_first_and_last(tokens.1)
            .split(',')
            .collect::<Vec<&str>>();
        if tokens.len() < 3 {
            return Err(unknown().into());
        }
        let x = tokens[0].parse::<Value>().map_err(|_| unknown())?;
        let y = tokens[1].parse::<Value>().map_err(|_| unknown())?;
        let z = tokens[2].parse::<Value>().map_err(|_| unknown())?;
        Ok(Value3d { x, y, z })
    }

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

impl Particle {
    fn from_str(s: &str) -> Result<Self> {
        let parts = s.split(", ").collect::<Vec<&str>>();
        if parts.len() < 3 {
            return Err(format!("unknown particle `{s}`").into());
        }
        let position = Value3d::from_str(parts[0])?;
        let speed = Value3d::from_str(parts[1])?;
        let acceleration = Value3d::from_str(parts[2])?;
        Ok(Self {
            position,
            speed,
            acceleration,
        })
    }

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
    input.lines().map(Particle::from_str).collect()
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
