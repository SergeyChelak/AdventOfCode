use algo::Vec2;
use launcher::{ExitCode, NoAnswer, Result};

fn main() -> ExitCode {
    launcher::run("Day 25: Sea Cucumber", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec2<char>> {
    let sea_floor = input
        .lines()
        .map(|s| s.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    if sea_floor.iter().any(|row| row.len() != sea_floor[0].len()) {
        return Err("lines of different length".into());
    }
    Ok(sea_floor)
}

fn part1(sea_floor: &Vec2<char>) -> Result<usize> {
    let mut buffer_1 = sea_floor.clone();
    let mut buffer_2 = sea_floor.clone();

    let input = &mut buffer_1;
    let output = &mut buffer_2;

    for step in 1.. {
        let east_moved = make_movement(EAST, input, output);
        let south_moved = make_movement(SOUTH, output, input);
        if !east_moved && !south_moved {
            return Ok(step);
        }
    }
    Err("the sea cucumbers never stop moving".into())
}

/// The last day of the year has one part.
fn part2(_: &Vec2<char>) -> Result<NoAnswer> {
    Ok(NoAnswer)
}

const EAST: char = '>';
const SOUTH: char = 'v';
const EMPTY: char = '.';

fn make_movement(template: char, input: &Vec2<char>, output: &mut Vec2<char>) -> bool {
    let (d_row, d_col) = match template {
        EAST => (0, 1),
        SOUTH => (1, 0),
        _ => unreachable!(),
    };

    let mut moved = Vec::new();

    let rows = input.len();
    for (row, array) in input.iter().enumerate() {
        let cols = array.len();
        for (col, ch) in array.iter().enumerate() {
            output[row][col] = *ch;
            if *ch != template {
                continue;
            }
            let (n_row, n_col) = ((row + d_row) % rows, (col + d_col) % cols);
            if input[n_row][n_col] == EMPTY {
                moved.push((row, col, n_row, n_col));
            }
        }
    }
    if moved.is_empty() {
        return false;
    }

    for (row, col, n_row, n_col) in moved {
        output[row][col] = EMPTY;
        output[n_row][n_col] = template;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 58);
        Ok(())
    }

    fn example() -> Result<Vec2<char>> {
        let lines = [
            "v...>>.vv>",
            ".vv>>.vv..",
            ">>.>v>...v",
            ">>v>>.>.v.",
            "v>v.vv.v..",
            ">.>>..v...",
            ".vv..>.>v.",
            "v.v..>>v.v",
            "....v..v.>",
        ];
        parse(&lines.join("\n"))
    }
}
