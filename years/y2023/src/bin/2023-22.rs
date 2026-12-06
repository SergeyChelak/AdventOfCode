use algo::PlainInterval;
use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet, VecDeque};
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 22: Sand Slabs", parse, part1, part2)
}

type Int = i32;

#[derive(Debug, Clone)]
struct Point3d {
    x: Int,
    y: Int,
    z: Int,
}

impl Point3d {
    fn from_csv(s: &str) -> Result<Self> {
        let unknown = || format!("unknown point `{s}`");
        let values = s
            .split(',')
            .map(|x| x.parse::<Int>().map_err(|_| unknown()))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let [x, y, z] = values[..] else {
            return Err(unknown().into());
        };
        Ok(Self { x, y, z })
    }
}

#[derive(Debug, Clone)]
struct Brick(Point3d, Point3d);

impl Brick {
    fn altitude_add(&mut self, value: Int) {
        self.0.z += value;
        self.1.z += value;
    }

    fn lowest_altitude(&self) -> Int {
        let altitude = self.0.z;
        assert!(altitude <= self.1.z);
        altitude
    }

    fn highest_altitude(&self) -> Int {
        let altitude = self.1.z;
        assert!(altitude >= self.0.z);
        altitude
    }

    fn is_touching(&self, other: &Self) -> bool {
        self.lowest_altitude() == 1 + other.highest_altitude()
            && self.x_interval().has_intersection(&other.x_interval())
            && self.y_interval().has_intersection(&other.y_interval())
    }

    fn x_interval(&self) -> PlainInterval<Int> {
        assert!(self.0.x <= self.1.x);
        PlainInterval::new(self.0.x, self.1.x)
    }

    fn y_interval(&self) -> PlainInterval<Int> {
        assert!(self.0.y <= self.1.y);
        PlainInterval::new(self.0.y, self.1.y)
    }
}

impl FromStr for Brick {
    type Err = launcher::Error;

    fn from_str(s: &str) -> Result<Self> {
        let (a, b) = s
            .split_once('~')
            .ok_or_else(|| format!("unknown brick `{s}`"))?;
        let (a, b) = (Point3d::from_csv(a)?, Point3d::from_csv(b)?);
        if a.x > b.x || a.y > b.y || a.z > b.z {
            return Err(format!("the ends of brick `{s}` are not in ascending order").into());
        }
        Ok(Self(a, b))
    }
}

fn parse(input: &str) -> Result<Vec<Brick>> {
    input.lines().map(str::parse).collect()
}

fn part1(bricks: &[Brick]) -> Result<usize> {
    let data = simulate_falling_down(bricks);

    let mut count = 0;
    for idx in 0..data.bricks.len() {
        let Some(strut) = data.struts_map.get(&idx) else {
            count += 1;
            continue;
        };
        if strut.top.is_empty() {
            count += 1;
            continue;
        }
        let can_disintegrate = strut
            .top
            .iter()
            .filter_map(|idx| data.struts_map.get(idx))
            .all(|s| s.bottom.len() > 1);
        if can_disintegrate {
            count += 1;
        }
    }
    Ok(count)
}

fn part2(bricks: &[Brick]) -> Result<usize> {
    let data = simulate_falling_down(bricks);

    let mut total = 0;
    for strut in data.struts_map.values() {
        let mut dequeue = VecDeque::new();
        let mut fall = HashSet::new();
        strut.top.iter().for_each(|i| {
            if data.struts_map.get(i).expect("(1)").bottom.len() == 1 {
                dequeue.push_back(*i);
                fall.insert(*i);
            }
        });
        while let Some(idx) = dequeue.pop_front() {
            data.struts_map
                .get(&idx)
                .expect("(2)")
                .top
                .difference(&fall)
                .filter(|i| {
                    let bottom = &data.struts_map.get(i).expect("(3)").bottom;
                    fall.is_superset(bottom)
                })
                .copied()
                .collect::<HashSet<_>>()
                .into_iter()
                .for_each(|i| {
                    dequeue.push_back(i);
                    fall.insert(i);
                });
        }
        total += fall.len()
    }
    Ok(total)
}

#[derive(Default)]
struct Strut {
    top: HashSet<usize>,
    bottom: HashSet<usize>,
}

type StrutsMap = HashMap<usize, Strut>;

struct SimulationData {
    bricks: Vec<Brick>,
    struts_map: StrutsMap,
}

fn simulate_falling_down(input: &[Brick]) -> SimulationData {
    let mut bricks = input.to_vec().clone();
    bricks.sort_by_key(|a| a.lowest_altitude());

    let mut max_height = 0;
    let mut stacked: Vec<Brick> = Vec::new();
    let mut struts_map = StrutsMap::new();
    for mut brick in bricks.into_iter() {
        let steps = max_height + 1 - brick.lowest_altitude();
        if steps < 0 {
            brick.altitude_add(steps);
        }
        while brick.lowest_altitude() > 0 {
            brick.altitude_add(-1);
            let top_idx = stacked.len();
            let mut touched = false;
            for (bottom_idx, other) in stacked.iter().enumerate() {
                if !brick.is_touching(other) {
                    continue;
                }
                // update upper strut set for bottom_idx
                struts_map
                    .entry(bottom_idx)
                    .or_default()
                    .top
                    .insert(top_idx);
                // update strut for current brick
                struts_map
                    .entry(top_idx)
                    .or_default()
                    .bottom
                    .insert(bottom_idx);
                touched = true;
            }
            if touched {
                break;
            }
        }
        max_height = max_height.max(1 + brick.highest_altitude());
        stacked.push(brick);
    }
    SimulationData {
        bricks: stacked,
        struts_map,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 5);
        Ok(())
    }

    #[test]
    fn ex2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 7);
        Ok(())
    }

    fn example() -> Result<Vec<Brick>> {
        let input = [
            "1,0,1~1,2,1",
            "0,0,2~2,0,2",
            "0,2,3~2,2,3",
            "0,0,4~0,2,4",
            "2,0,5~2,2,5",
            "0,1,6~2,1,6",
            "1,1,8~1,1,9",
        ];
        parse(&input.join("\n"))
    }
}
