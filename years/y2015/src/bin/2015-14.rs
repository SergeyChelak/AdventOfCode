use launcher::{ExitCode, Result};

use std::cmp::Ordering;
use std::collections::HashMap;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 14: Reindeer Olympics", parse, part1, part2)
}

struct Reindeer {
    name: String,
    speed: i32,
    fly_time: i32,
    rest_time: i32,
}

impl Reindeer {
    fn distance(&self, time: i32) -> i32 {
        let interval = self.fly_time + self.rest_time;
        let count = time / interval;
        let mut dist = self.speed * count * self.fly_time;
        dist += (time % interval).min(self.fly_time) * self.speed;
        dist
    }
}

impl FromStr for Reindeer {
    type Err = launcher::Error;

    fn from_str(s: &str) -> Result<Self> {
        let unknown = || format!("unknown reindeer `{s}`");
        let items = s.split(' ').collect::<Vec<&str>>();
        if items.len() < 7 {
            return Err(unknown().into());
        }
        let name = items[0].to_string();
        let speed = items[3].parse::<i32>().map_err(|_| unknown())?;
        let fly_time = items[6].parse::<i32>().map_err(|_| unknown())?;
        let rest_time = items[items.len() - 2]
            .parse::<i32>()
            .map_err(|_| unknown())?;
        // the distance is counted by whole periods of flight and rest
        if fly_time + rest_time == 0 {
            return Err(format!("reindeer `{s}` neither flies nor rests").into());
        }
        Ok(Self {
            name,
            speed,
            fly_time,
            rest_time,
        })
    }
}

struct Race {
    reindeers: Vec<Reindeer>,
    duration: i32,
}

fn parse(input: &str) -> Result<Race> {
    let reindeers = input
        .lines()
        .map(str::parse)
        .collect::<Result<Vec<Reindeer>>>()?;
    Ok(Race {
        duration: 2503,
        reindeers,
    })
}

fn part1(race: &Race) -> Result<i32> {
    race.reindeers
        .iter()
        .map(|r| r.distance(race.duration))
        .max()
        .ok_or("no reindeer in the race".into())
}

fn part2(race: &Race) -> Result<usize> {
    let mut scores: HashMap<String, usize> = HashMap::new();
    for i in 1..=race.duration {
        let mut score = 0;
        let mut best: Vec<String> = Vec::new();
        for reindeer in race.reindeers.iter() {
            let distance = reindeer.distance(i);
            match distance.cmp(&score) {
                Ordering::Greater => {
                    best.clear();
                    score = distance;
                    best.push(reindeer.name.clone());
                }
                Ordering::Equal => {
                    best.push(reindeer.name.clone());
                }
                _ => {}
            }
        }
        for name in best.iter() {
            let total = scores.get(name).unwrap_or(&0);
            let total = 1 + *total;
            scores.insert(name.clone(), total);
        }
    }
    scores
        .values()
        .max()
        .copied()
        .ok_or("no reindeer has a point".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_case1() {
        let reindeer = Reindeer {
            name: String::from(""),
            speed: 8,
            fly_time: 8,
            rest_time: 53,
        };
        assert_eq!(reindeer.distance(1), 8);
        assert_eq!(reindeer.distance(2), 16);
        assert_eq!(reindeer.distance(8), 64);
        assert_eq!(reindeer.distance(10), 64);
        assert_eq!(reindeer.distance(53), 64);
        assert_eq!(reindeer.distance(62), 72);
    }

    #[test]
    fn distance_case2() {
        let reindeer = Reindeer {
            name: String::from(""),
            speed: 14,
            fly_time: 10,
            rest_time: 127,
        };
        assert_eq!(reindeer.distance(1), 14);
        assert_eq!(reindeer.distance(11), 140);
        assert_eq!(reindeer.distance(12), 140);
        assert_eq!(reindeer.distance(1000), 1120);
    }

    #[test]
    fn distance_case3() {
        let reindeer = Reindeer {
            name: String::from(""),
            speed: 16,
            fly_time: 11,
            rest_time: 162,
        };
        assert_eq!(reindeer.distance(1), 16);
        assert_eq!(reindeer.distance(10), 160);
        assert_eq!(reindeer.distance(12), 176);
        assert_eq!(reindeer.distance(1000), 1056);
    }
}
