use launcher::{ExitCode, Result};

use std::collections::HashMap;
use std::hash::{Hash, Hasher};

fn main() -> ExitCode {
    launcher::run("Day 18: Settlers of The North Pole", parse, part1, part2)
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Hash)]
enum Acre {
    OpenGround,
    Trees,
    Lumberyard,
}

impl TryFrom<char> for Acre {
    type Error = launcher::Error;

    fn try_from(value: char) -> Result<Self> {
        match value {
            '.' => Ok(Acre::OpenGround),
            '|' => Ok(Acre::Trees),
            '#' => Ok(Acre::Lumberyard),
            _ => Err(format!("unknown acre `{value}`").into()),
        }
    }
}

type Area = Vec<Vec<Acre>>;

fn parse(input: &str) -> Result<Area> {
    let lines = input.lines().collect::<Vec<_>>();
    let mut result = Vec::with_capacity(lines.len());
    for array in lines {
        let mut row = Vec::with_capacity(array.len());
        for value in array.chars() {
            let acre = Acre::try_from(value)?;
            row.push(acre);
        }
        result.push(row);
    }
    if result.iter().any(|row| row.len() != result[0].len()) {
        return Err("lines of different length".into());
    }
    Ok(result)
}

fn compute(area: &Area, minutes: usize) -> usize {
    let mut hashes = HashMap::<u64, usize>::new();
    let mut state = area.clone();
    let mut values = Vec::new();
    let mut offset: Option<usize> = None;
    let mut period: Option<usize> = None;
    for step in 0..=minutes {
        let hash = hash(&state);
        if let Some(prev) = hashes.get(&hash) {
            period = Some(step - prev);
            offset = Some(*prev);
            break;
        }
        let value = resource_value(&state);
        values.push(value);
        hashes.insert(hash, step);
        state = update(&state);
    }

    if let (Some(offset), Some(period)) = (offset, period) {
        let pos = (minutes - offset) % period;
        values[pos + offset]
    } else {
        *values.last().unwrap()
    }
}

fn part1(area: &Area) -> Result<usize> {
    Ok(compute(area, 10))
}

fn part2(area: &Area) -> Result<usize> {
    Ok(compute(area, 1_000_000_000))
}

fn update(input: &Area) -> Area {
    let mut adj = Vec::<Acre>::with_capacity(8);
    let mut output = input.clone();
    let rows = input.len();
    for (row, arr) in input.iter().enumerate() {
        let cols = arr.len();
        for (col, value) in arr.iter().enumerate() {
            adj.clear();
            let up = row > 0;
            let left = col > 0;
            let down = row < rows - 1;
            let right = col < cols - 1;
            if up {
                adj.push(input[row - 1][col])
            }
            if down {
                adj.push(input[row + 1][col])
            }
            if left {
                adj.push(input[row][col - 1])
            }
            if right {
                adj.push(input[row][col + 1])
            }
            if up && left {
                adj.push(input[row - 1][col - 1])
            }
            if up && right {
                adj.push(input[row - 1][col + 1])
            }
            if down && left {
                adj.push(input[row + 1][col - 1])
            }
            if down && right {
                adj.push(input[row + 1][col + 1])
            }
            let (mut trees, mut lumberyard) = (0, 0);
            adj.iter().for_each(|x| match x {
                Acre::Trees => trees += 1,
                Acre::Lumberyard => lumberyard += 1,
                _ => {}
            });
            output[row][col] = next_acre(*value, trees, lumberyard);
        }
    }
    output
}

fn next_acre(current: Acre, trees: usize, lumberyard: usize) -> Acre {
    match current {
        // An open acre will become filled with trees if three or more adjacent acres contained trees
        Acre::OpenGround if trees > 2 => Acre::Trees,
        // An acre filled with trees will become a lumberyard if three or more adjacent acres were lumberyards
        Acre::Trees if lumberyard > 2 => Acre::Lumberyard,
        Acre::Lumberyard if lumberyard == 0 || trees == 0 => {
            // An acre containing a lumberyard will remain a lumberyard if it was adjacent to at least one other lumberyard and at least one acre containing trees.
            // Otherwise, it becomes open.
            Acre::OpenGround
        }
        _ => current,
    }
}

fn resource_value(input: &Area) -> usize {
    count(input, Acre::Trees) * count(input, Acre::Lumberyard)
}

fn count(input: &Area, value: Acre) -> usize {
    input.iter().flatten().filter(|&x| *x == value).count()
}

fn hash(area: &Area) -> u64 {
    let mut hasher = std::hash::DefaultHasher::new();
    area.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_case_1() -> Result<()> {
        let area = parse(&initial_state())?;
        assert_eq!(part1(&area)?, 1147);
        Ok(())
    }

    #[test]
    fn transition_1() -> Result<()> {
        let input = initial_state();
        let area = parse(&input)?;
        let next = update(&area);
        let new_area = parse(&min_1_state())?;
        assert_eq!(next, new_area);
        Ok(())
    }

    #[test]
    fn resource_value_example() -> Result<()> {
        let input = final_state();
        let area = parse(&input)?;
        let val = resource_value(&area);
        assert_eq!(val, 1147);
        Ok(())
    }

    fn convert(inp: &[&str]) -> String {
        inp.join("\n")
    }

    fn initial_state() -> String {
        convert(&[
            ".#.#...|#.",
            ".....#|##|",
            ".|..|...#.",
            "..|#.....#",
            "#.#|||#|#|",
            "...#.||...",
            ".|....|...",
            "||...#|.#|",
            "|.||||..|.",
            "...#.|..|.",
        ])
    }

    fn min_1_state() -> String {
        convert(&[
            ".......##.",
            "......|###",
            ".|..|...#.",
            "..|#||...#",
            "..##||.|#|",
            "...#||||..",
            "||...|||..",
            "|||||.||.|",
            "||||||||||",
            "....||..|.",
        ])
    }

    fn final_state() -> String {
        convert(&[
            ".||##.....",
            "||###.....",
            "||##......",
            "|##.....##",
            "|##.....##",
            "|##....##|",
            "||##.####|",
            "||#####|||",
            "||||#|||||",
            "||||||||||",
        ])
    }
}
