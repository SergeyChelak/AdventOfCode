use algo::{PlainInterval, Point2d};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 9: Movie Theater", parse, part1, part2)
}

type Int = isize;
type Point = Point2d<Int>;

fn parse(input: &str) -> Result<Vec<Point>> {
    input.lines().map(|s| Ok(Point::parse_csv(s)?)).collect()
}

fn part1(points: &[Point]) -> Result<usize> {
    let mut result = 0;
    for (i, a) in points.iter().enumerate() {
        for b in points.iter().skip(i + 1) {
            let square = Interval2d::with(a, b).square();
            result = result.max(square);
        }
    }
    Ok(result)
}

fn part2(points: &[Point]) -> Result<usize> {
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
                    let x = intersection.x_interval.begin;
                    if diagonal.x_interval.is_edge(x) {
                        continue;
                    }
                }
                if intersection.y_interval.len() == 1 {
                    // if horizontal
                    let y = intersection.y_interval.begin;
                    if diagonal.y_interval.is_edge(y) {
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
    x_interval: PlainInterval<Int>,
    y_interval: PlainInterval<Int>,
}

impl Interval2d {
    fn with(a: &Point, b: &Point) -> Self {
        Self {
            x_interval: PlainInterval::with_arbitrary(a.x, b.x),
            y_interval: PlainInterval::with_arbitrary(a.y, b.y),
        }
    }

    fn square(&self) -> usize {
        self.x_interval.len() * self.y_interval.len()
    }

    fn intersection(&self, other: &Self) -> Option<Self> {
        let x_interval = self.x_interval.intersection(&other.x_interval)?;
        let y_interval = self.y_interval.intersection(&other.y_interval)?;
        Some(Self {
            x_interval,
            y_interval,
        })
    }
}

trait IntervalExt {
    fn is_edge(&self, value: Int) -> bool;
    fn len(&self) -> usize;
}

impl IntervalExt for PlainInterval<Int> {
    fn is_edge(&self, value: Int) -> bool {
        value == self.begin || value == self.end
    }

    fn len(&self) -> usize {
        self.begin.abs_diff(self.end) + 1
    }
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
