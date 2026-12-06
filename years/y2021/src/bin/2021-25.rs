use algo::{Grid, Point2d};
use launcher::{ExitCode, NoAnswer, Result};

fn main() -> ExitCode {
    launcher::run("Day 25: Sea Cucumber", parse, part1, part2)
}

type Point = Point2d<usize>;
type SeaFloor = Grid<char, usize>;

fn parse(input: &str) -> Result<SeaFloor> {
    Ok(input.parse()?)
}

fn part1(sea_floor: &SeaFloor) -> Result<usize> {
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
fn part2(_: &SeaFloor) -> Result<NoAnswer> {
    Ok(NoAnswer)
}

const EAST: char = '>';
const SOUTH: char = 'v';
const EMPTY: char = '.';

fn make_movement(template: char, input: &SeaFloor, output: &mut SeaFloor) -> bool {
    let (d_row, d_col) = match template {
        EAST => (0, 1),
        SOUTH => (1, 0),
        _ => unreachable!(),
    };

    let mut moved = Vec::new();

    for (point, ch) in input.iter() {
        output[point] = *ch;
        if *ch != template {
            continue;
        }
        let next = Point::new(
            (point.x + d_col) % input.width(),
            (point.y + d_row) % input.height(),
        );
        if input[next] == EMPTY {
            moved.push((point, next));
        }
    }
    if moved.is_empty() {
        return false;
    }

    for (point, next) in moved {
        output[point] = EMPTY;
        output[next] = template;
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

    fn example() -> Result<SeaFloor> {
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
