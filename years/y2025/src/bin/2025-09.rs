use algo::{Interval, Point2d};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 9: Movie Theater", parse, part1, part2)
}

type Int = isize;
type Point = Point2d<Int>;

fn parse(input: &str) -> Result<Vec<Point>> {
    input.lines().map(|s| Ok(Point::parse_csv(s)?)).collect()
}

fn part1(points: &[Point]) -> Result<Int> {
    let mut result = 0;
    for (i, a) in points.iter().enumerate() {
        for b in points.iter().skip(i + 1) {
            let square = Interval2d::with(a, b).square();
            result = result.max(square);
        }
    }
    Ok(result)
}

fn part2(points: &[Point]) -> Result<Int> {
    let len = points.len();
    let intervals = points
        .iter()
        .enumerate()
        .map(|(i, cur)| {
            let next = points[(i + 1) % len];
            Interval2d::with(cur, &next)
        })
        .collect::<Vec<_>>();

    let mut result = 0;
    for (i, a) in points.iter().enumerate() {
        for b in points.iter().skip(i + 1) {
            let diagonal = Interval2d::with(a, b);
            let square = diagonal.square();
            if square <= result {
                continue;
            }
            let mut is_valid = true;
            for segment in intervals.iter() {
                let Some(intersection) = diagonal.intersection(segment) else {
                    continue;
                };

                // edge check
                if intersection.x_interval.len() == 1 {
                    // if vertical
                    let x = intersection.x_interval.start;
                    if is_edge(&diagonal.x_interval, x) {
                        continue;
                    }
                }
                if intersection.y_interval.len() == 1 {
                    // if horizontal
                    let y = intersection.y_interval.start;
                    if is_edge(&diagonal.y_interval, y) {
                        continue;
                    }
                }
                is_valid = false;
                break;
            }
            if is_valid {
                result = square;
            }
        }
    }
    Ok(result)
}

struct Interval2d {
    x_interval: Interval<Int>,
    y_interval: Interval<Int>,
}

impl Interval2d {
    fn with(a: &Point, b: &Point) -> Self {
        Self {
            x_interval: Interval::between(a.x, b.x),
            y_interval: Interval::between(a.y, b.y),
        }
    }

    fn square(&self) -> Int {
        self.x_interval.len() * self.y_interval.len()
    }

    fn intersection(&self, other: &Self) -> Option<Self> {
        let x_interval = self.x_interval.intersection(other.x_interval)?;
        let y_interval = self.y_interval.intersection(other.y_interval)?;
        Some(Self {
            x_interval,
            y_interval,
        })
    }
}

fn is_edge(interval: &Interval<Int>, value: Int) -> bool {
    value == interval.start || value == interval.end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 24);
        Ok(())
    }

    fn example() -> Result<Vec<Point>> {
        let lines = ["7,1", "11,1", "11,7", "9,7", "9,5", "2,5", "2,3", "7,3"];
        parse(&lines.join("\n"))
    }
}
