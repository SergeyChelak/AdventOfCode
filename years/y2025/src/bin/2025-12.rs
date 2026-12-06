use launcher::{ExitCode, NoAnswer, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 12: Christmas Tree Farm", parse, part1, part2)
}

struct Region {
    width: usize,
    height: usize,
    amount: Vec<usize>,
}

impl Region {
    fn is_enough_space(&self, squares: &[usize]) -> bool {
        let shapes_square = self
            .amount
            .iter()
            .zip(squares.iter())
            .map(|(amount, square)| *amount * *square)
            .sum::<usize>();
        self.square() >= shapes_square
    }

    fn square(&self) -> usize {
        self.width * self.height
    }
}

impl FromStr for Region {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown region `{value}`");
        let (size, amount) = value.split_once(':').ok_or_else(unknown)?;

        let (width, height) = size.split_once('x').ok_or_else(unknown)?;

        let amount = amount
            .split_whitespace()
            .map(|x| x.parse::<usize>().map_err(|_| unknown()))
            .collect::<std::result::Result<Vec<_>, _>>()?;

        Ok(Self {
            width: width.parse::<usize>().map_err(|_| unknown())?,
            height: height.parse::<usize>().map_err(|_| unknown())?,
            amount,
        })
    }
}

struct Farm {
    regions: Vec<Region>,
    squares: Vec<usize>,
}

fn parse(data: &str) -> Result<Farm> {
    let blocks = data.split("\n\n").collect::<Vec<_>>();
    let mut iter = blocks.iter();
    let region_data = iter.next_back().ok_or("Empty input")?;
    let regions = parse_regions(region_data)?;
    let squares = iter.map(|s| shape_square(s)).collect::<Vec<_>>();
    Ok(Farm { regions, squares })
}

fn part1(farm: &Farm) -> Result<usize> {
    let count = farm
        .regions
        .iter()
        .filter(|r| r.is_enough_space(&farm.squares))
        .count();
    Ok(count)
}

/// The last day of the year has one part.
fn part2(_: &Farm) -> Result<NoAnswer> {
    Ok(NoAnswer)
}

fn parse_regions(data: &str) -> Result<Vec<Region>> {
    data.trim().split('\n').map(str::parse).collect()
}

fn shape_square(data: &str) -> usize {
    data.split('\n')
        .skip(1)
        .map(|s| s.chars().filter(|ch| *ch == '#').count())
        .sum::<usize>()
}
