use algo::Point2d;
use launcher::{ExitCode, Result};

use std::collections::HashMap;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 5: Hydrothermal Venture", parse, part1, part2)
}

type Int = isize;
type Point = Point2d<Int>;

struct Line {
    begin: Point,
    end: Point,
}

impl Line {
    fn is_vertical(&self) -> bool {
        self.begin.x == self.end.x
    }

    fn is_horizontal(&self) -> bool {
        self.begin.y == self.end.y
    }
}

fn parse(input: &str) -> Result<Vec<Line>> {
    input.lines().map(str::parse).collect()
}

fn part1(lines: &[Line]) -> Result<usize> {
    Ok(calculate(lines, |line| {
        line.is_horizontal() || line.is_vertical()
    }))
}

fn part2(lines: &[Line]) -> Result<usize> {
    Ok(calculate(lines, |_| true))
}

fn calculate(lines: &[Line], crit: impl Fn(&Line) -> bool) -> usize {
    let mut area = HashMap::<Point, usize>::new();
    for line in lines.iter() {
        if crit(line) {
            fill(&mut area, line);
        }
    }
    area.values().filter(|x| **x > 1).count()
}

fn fill(area: &mut HashMap<Point, usize>, line: &Line) {
    let dx = line.end.x - line.begin.x;
    let dy = line.end.y - line.begin.y;
    let steps = dx.abs().max(dy.abs());
    let delta = Point::new(dx.signum(), dy.signum());
    let mut p = line.begin;
    for _ in 0..=steps {
        let entry = area.entry(p).or_default();
        *entry += 1;
        p = p.add(&delta);
    }
}

impl FromStr for Line {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let (begin, end) = value
            .split_once(" -> ")
            .ok_or_else(|| format!("unknown line `{value}`"))?;
        let begin = Point::parse_csv(begin)?;
        let end = Point::parse_csv(end)?;
        Ok(Self { begin, end })
    }
}
