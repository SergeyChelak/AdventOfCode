use launcher::{ExitCode, Result};
use regex::Regex;

fn main() -> ExitCode {
    launcher::run(
        "Day 23: Experimental Emergency Teleportation",
        parse,
        part1,
        part2,
    )
}

type Int = isize;
#[derive(Debug, Clone, Copy)]
struct Point3d<T> {
    x: T,
    y: T,
    z: T,
}

impl<T> Point3d<T> {
    fn new(x: T, y: T, z: T) -> Self {
        Self { x, y, z }
    }
}

type Coordinate3d = Point3d<Int>;

impl Coordinate3d {
    fn zero() -> Self {
        Self { x: 0, y: 0, z: 0 }
    }

    fn distance(&self, other: &Self) -> Int {
        (self.x - other.x).abs() + (self.y - other.y).abs() + (self.z - other.z).abs()
    }

    fn length(&self) -> Int {
        self.distance(&Self::zero())
    }
}

#[derive(Debug, Clone, Copy)]
struct Nanobot {
    point: Point3d<Int>,
    radius: Int,
}

impl Nanobot {
    fn dist(&self, other: &Nanobot) -> Int {
        self.point.distance(&other.point)
    }

    fn is_reachable(&self, other: &Nanobot) -> bool {
        self.radius >= self.dist(other)
    }
}

struct Parser {
    regex: Regex,
}

impl Parser {
    fn new() -> Option<Self> {
        let Ok(regex) = Regex::new(r"-?\d+") else {
            return None;
        };
        Some(Self { regex })
    }

    fn parse(&self, value: &str) -> Result<Nanobot> {
        let values = self
            .regex
            .find_iter(value)
            .filter_map(|x| x.as_str().parse::<Int>().ok())
            .collect::<Vec<Int>>();
        if values.len() != 4 {
            return Err(format!("unknown nanobot `{value}`").into());
        }
        let point = Point3d::new(values[0], values[1], values[2]);
        Ok(Nanobot {
            point,
            radius: values[3],
        })
    }
}

fn parse(input: &str) -> Result<Vec<Nanobot>> {
    let parser = Parser::new().expect("Failed to create parser");
    let bots = input
        .lines()
        .map(|s| parser.parse(s))
        .collect::<Result<Vec<_>>>()?;
    if bots.is_empty() {
        return Err("no nanobots".into());
    }
    Ok(bots)
}

fn reached_bots(bots: &[Nanobot], bot: &Nanobot) -> usize {
    bots.iter().filter(|x| bot.is_reachable(x)).count()
}

fn part1(bots: &[Nanobot]) -> Result<usize> {
    let strongest = bots.iter().max_by(|a, b| a.radius.cmp(&b.radius)).unwrap();

    Ok(reached_bots(bots, strongest))
}

fn part2(bots: &[Nanobot]) -> Result<isize> {
    Ok(find_distance(bots).expect("Input shouldn't be empty"))
}

fn find_distance(bots: &[Nanobot]) -> Option<isize> {
    let (mut x_min, mut x_max) = range(bots, |b| b.point.x)?;
    let (mut y_min, mut y_max) = range(bots, |b| b.point.y)?;
    let (mut z_min, mut z_max) = range(bots, |b| b.point.z)?;

    let largest_range = x_max
        .abs_diff(x_min)
        .max(y_max.abs_diff(y_min))
        .max(z_max.abs_diff(z_min));
    let mut step = 1;
    while step < largest_range {
        step <<= 1;
    }
    let shift_range = |value: Int, step: usize| -> (Int, Int) {
        let step = step as Int;
        (value - step, value + step)
    };
    let mut result = Coordinate3d::zero();
    while step > 1 {
        let mut best = Coordinate3d::zero();
        let mut max_count = 0;
        for x in (x_min..=x_max).step_by(step) {
            for y in (y_min..=y_max).step_by(step) {
                for z in (z_min..=z_max).step_by(step) {
                    let coordinate = Coordinate3d::new(x, y, z);
                    let count = bots
                        .iter()
                        .filter(|bot| bot.point.distance(&coordinate) <= bot.radius)
                        .count();
                    if count > max_count {
                        best = coordinate;
                        max_count = count;
                    }
                    if count == max_count && coordinate.length() < best.length() {
                        best = coordinate;
                    }
                }
            }
        }
        (x_min, x_max) = shift_range(best.x, step);
        (y_min, y_max) = shift_range(best.y, step);
        (z_min, z_max) = shift_range(best.z, step);
        step >>= 1;
        result = best;
    }
    Some(result.length())
}

fn range(bots: &[Nanobot], predicate: impl Fn(&Nanobot) -> Int) -> Option<(Int, Int)> {
    let min = bots.iter().map(&predicate).min()?;
    let max = bots.iter().map(&predicate).max()?;
    Some((min, max))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex_1() -> Result<()> {
        let input = [
            "pos=<0,0,0>, r=4",
            "pos=<1,0,0>, r=1",
            "pos=<4,0,0>, r=3",
            "pos=<0,2,0>, r=1",
            "pos=<0,5,0>, r=3",
            "pos=<0,0,3>, r=1",
            "pos=<1,1,1>, r=1",
            "pos=<1,1,2>, r=1",
            "pos=<1,3,1>, r=1",
        ];
        let bots = parse(&input.join("\n"))?;
        assert_eq!(part1(&bots)?, 7);
        Ok(())
    }

    #[test]
    fn ex_2() -> Result<()> {
        let input = [
            "pos=<10,12,12>, r=2",
            "pos=<12,14,12>, r=2",
            "pos=<16,12,12>, r=4",
            "pos=<14,14,14>, r=6",
            "pos=<50,50,50>, r=200",
            "pos=<10,10,10>, r=5",
        ];
        let bots = parse(&input.join("\n"))?;
        assert_eq!(part2(&bots)?, 36);
        Ok(())
    }

    #[test]
    fn parser_nanobot() -> Result<()> {
        let inp = "pos=<123,234,345>, r=456";
        let parser = Parser::new().unwrap();
        let nanobot = parser.parse(inp)?;
        assert_eq!(nanobot.point.x, 123);
        assert_eq!(nanobot.point.y, 234);
        assert_eq!(nanobot.point.z, 345);
        assert_eq!(nanobot.radius, 456);
        Ok(())
    }

    #[test]
    fn parser_nanobot_negative_coordinates() -> Result<()> {
        let inp = "pos=<-123,234,-345>, r=456";
        let parser = Parser::new().unwrap();
        let nanobot = parser.parse(inp)?;
        assert_eq!(nanobot.point.x, -123);
        assert_eq!(nanobot.point.y, 234);
        assert_eq!(nanobot.point.z, -345);
        assert_eq!(nanobot.radius, 456);
        Ok(())
    }
}
