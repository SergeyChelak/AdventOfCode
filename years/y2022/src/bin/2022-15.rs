use algo::{Point2d, bounds};
use launcher::{ExitCode, Result};
use regex::Regex;

fn main() -> ExitCode {
    launcher::run("Day 15: Beacon Exclusion Zone", parse, part1, part2)
}

type Int = isize;
type Point = Point2d<Int>;

struct Element {
    sensor: Point,
    beacon: Point,
}

impl Element {
    fn is_beacon_not_expected(&self, point: &Point) -> bool {
        if *point == self.beacon {
            return false;
        }
        manhattan(&self.sensor, point) <= self.distance()
    }

    fn distance(&self) -> usize {
        manhattan(&self.sensor, &self.beacon)
    }
}

fn manhattan(a: &Point, b: &Point) -> usize {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y)
}

fn parse(data: &str) -> Result<Vec<Element>> {
    let Ok(regex) = Regex::new(r"-?\d+") else {
        panic!("Invalid regexp")
    };
    let elements = data
        .lines()
        .filter(|x| !x.is_empty())
        .map(|s| {
            let unknown = || format!("unknown sensor `{s}`");
            let arr = regex
                .find_iter(s)
                .map(|x| x.as_str().parse::<Int>().map_err(|_| unknown()))
                .collect::<std::result::Result<Vec<_>, _>>()?;
            if arr.len() != 4 {
                return Err(unknown().into());
            }
            Ok(Element {
                sensor: Point::new(arr[0], arr[1]),
                beacon: Point2d::new(arr[2], arr[3]),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    if elements.is_empty() {
        return Err("no sensors".into());
    }
    Ok(elements)
}

fn simulate(elements: &[Element], y: Int) -> usize {
    let max_distance = elements
        .iter()
        .map(|x| x.distance())
        .max()
        .expect("Input is empty?") as Int;

    let flat_list = elements
        .iter()
        .flat_map(|x| [x.sensor, x.beacon])
        .collect::<Vec<_>>();
    let bounds = bounds(&flat_list).expect("failed to calculate bounds");
    // println!("{:?} - {:?}", bounds.low, bounds.h);
    let mut total = 0;
    let from = bounds.low.x - max_distance;
    let to = bounds.high.x + max_distance;
    for x in from..to {
        let p = Point::new(x, y);
        if elements.iter().any(|x| x.is_beacon_not_expected(&p)) {
            total += 1;
        }
    }
    total
}

fn part1(elements: &[Element]) -> Result<usize> {
    Ok(simulate(elements, 2000000))
}

fn part2(elements: &[Element]) -> Result<Int> {
    let in_range = |p: &Point| -> bool {
        let limit = 4_000_000;
        (0..=limit).contains(&p.x) && (0..=limit).contains(&p.y)
    };
    for element in elements.iter() {
        let sensor = element.sensor;
        let r = element.distance() as Int;
        for i in 0..=r + 1 {
            let moves = {
                let dx = i;
                let dy = (r + 1) - i;
                [(dx, dy), (dx, -dy), (-dx, dy), (-dx, -dy)]
            };
            for (dx, dy) in moves {
                let p = sensor.add(&Point::new(dx, dy));
                if !in_range(&p) {
                    continue;
                }
                if !elements.iter().any(|x| x.is_beacon_not_expected(&p)) {
                    return Ok(4_000_000 * p.x + p.y);
                }
            }
        }
    }
    Err("no position left for the distress beacon".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_example() -> Result<()> {
        let lines = ["Sensor at x=2, y=18: closest beacon is at x=-2, y=15"];
        let elements = parse(&lines.join("\n"))?;
        let item = elements.first().unwrap();
        assert_eq!(item.sensor, Point::new(2, 18));
        assert_eq!(item.beacon, Point::new(-2, 15));
        Ok(())
    }

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(simulate(&example()?, 10), 26);
        Ok(())
    }

    fn example() -> Result<Vec<Element>> {
        let lines = [
            "Sensor at x=2, y=18: closest beacon is at x=-2, y=15",
            "Sensor at x=9, y=16: closest beacon is at x=10, y=16",
            "Sensor at x=13, y=2: closest beacon is at x=15, y=3",
            "Sensor at x=12, y=14: closest beacon is at x=10, y=16",
            "Sensor at x=10, y=20: closest beacon is at x=10, y=16",
            "Sensor at x=14, y=17: closest beacon is at x=10, y=16",
            "Sensor at x=8, y=7: closest beacon is at x=2, y=10",
            "Sensor at x=2, y=0: closest beacon is at x=2, y=10",
            "Sensor at x=0, y=11: closest beacon is at x=2, y=10",
            "Sensor at x=20, y=14: closest beacon is at x=25, y=17",
            "Sensor at x=17, y=20: closest beacon is at x=21, y=22",
            "Sensor at x=16, y=7: closest beacon is at x=15, y=3",
            "Sensor at x=14, y=3: closest beacon is at x=15, y=3",
            "Sensor at x=20, y=1: closest beacon is at x=15, y=3",
        ];
        parse(&lines.join("\n"))
    }
}
