use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 2: Cube Conundrum", parse, part1, part2)
}

const MAX_RED_CUBES: usize = 12;
const MAX_GREEN_CUBES: usize = 13;
const MAX_BLUE_CUBES: usize = 14;

struct CubeSet {
    red: usize,
    green: usize,
    blue: usize,
}

impl CubeSet {
    fn is_possible(&self) -> bool {
        self.red <= MAX_RED_CUBES && self.green <= MAX_GREEN_CUBES && self.blue <= MAX_BLUE_CUBES
    }
}

impl FromStr for CubeSet {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let mut output = Self {
            red: 0,
            green: 0,
            blue: 0,
        };
        for line in value.split(',').map(|s| s.trim()) {
            let unknown = || format!("unknown cubes `{line}`");
            let (value, color) = line.split_once(' ').ok_or_else(unknown)?;
            let val = value.parse::<usize>().map_err(|_| unknown())?;
            match color {
                "green" => output.green = val,
                "blue" => output.blue = val,
                "red" => output.red = val,
                _ => return Err(format!("unexpected color name `{color}`").into()),
            }
        }
        Ok(output)
    }
}

fn cube_set_power(arr: &[CubeSet]) -> usize {
    let mut red = 0;
    let mut green = 0;
    let mut blue = 0;
    for x in arr {
        red = red.max(x.red);
        green = green.max(x.green);
        blue = blue.max(x.blue);
    }
    let mut result = 1;
    if red > 0 {
        result *= red;
    }
    if blue > 0 {
        result *= blue;
    }
    if green > 0 {
        result *= green;
    }
    result
}

fn parse(input: &str) -> Result<Vec<Vec<CubeSet>>> {
    input.lines().map(parse_line).collect()
}

fn parse_line(line: &str) -> Result<Vec<CubeSet>> {
    let (_, sets) = line
        .split_once(": ")
        .ok_or_else(|| format!("no `: ` after the game id in `{line}`"))?;
    sets.split(';').map(str::parse).collect()
}

fn part1(games: &[Vec<CubeSet>]) -> Result<usize> {
    let mut sum = 0usize;
    for (i, game_set) in games.iter().enumerate() {
        let is_possible = game_set.iter().all(|x| x.is_possible());
        if is_possible {
            sum += i + 1;
        }
    }
    Ok(sum)
}

fn part2(games: &[Vec<CubeSet>]) -> Result<usize> {
    Ok(games.iter().map(|x| cube_set_power(x)).sum::<usize>())
}
