use algo::{Direction, Grid, Point2d};
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 3: Gear Ratios", parse, part1, part2)
}

type Point = Point2d<usize>;
type Schematic = Grid<char, usize>;

fn parse(input: &str) -> Result<Schematic> {
    Ok(input.parse()?)
}

fn part1(schematic: &Schematic) -> Result<u32> {
    let mut total = 0;
    for (y, row) in schematic.rows().enumerate() {
        let mut acc = 0;
        let mut has_symbol = false;
        for (x, val) in row.iter().enumerate() {
            if val.is_numeric() {
                let digit = val
                    .to_digit(10)
                    .ok_or_else(|| format!("`{val}` is not a decimal digit"))?;
                acc = acc * 10 + digit;
                has_symbol |= has_adjacent_symbol(schematic, Point::new(x, y));
                continue;
            }
            if acc > 0 {
                if has_symbol {
                    total += acc;
                }
                acc = 0;
                has_symbol = false;
            }
        }
        if has_symbol && acc > 0 {
            total += acc;
        }
    }
    Ok(total)
}

fn part2(schematic: &Schematic) -> Result<u32> {
    let mut total = 0;
    for (point, val) in schematic.iter() {
        if *val != '*' {
            continue;
        }
        let positions = adjacent_digits(schematic, point)?;
        if positions.len() == 2 {
            total += positions[0] * positions[1];
        }
    }
    Ok(total)
}

fn has_adjacent_symbol(schematic: &Schematic, point: Point) -> bool {
    schematic
        .neighbors_with_diagonals(point)
        .filter(|(_, ch)| !matches!(ch, '.' | '0'..='9'))
        .count()
        > 0
}

fn adjacent_digits(schematic: &Schematic, point: Point) -> Result<Vec<u32>> {
    schematic
        .neighbors_with_diagonals(point)
        .filter(|(_, ch)| ch.is_numeric())
        .map(|(digit, _)| (digit.y, calc_digit_range(schematic, digit)))
        .collect::<HashSet<_>>()
        .iter()
        .map(|(y, (begin, end))| {
            let digits = (*begin..=*end).map(|x| schematic[Point::new(x, *y)]);
            let number = String::from_iter(digits);
            number
                .parse::<u32>()
                .map_err(|_| format!("unknown number `{number}`").into())
        })
        .collect()
}

fn calc_digit_range(schematic: &Schematic, digit: Point) -> (usize, usize) {
    let last_digit = |direction| {
        let digits = schematic.ray(digit, direction);
        digits
            .take_while(|(_, ch)| ch.is_numeric())
            .last()
            .map_or(digit.x, |(point, _)| point.x)
    };
    (last_digit(Direction::Left), last_digit(Direction::Right))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() -> Result<()> {
        assert_eq!(part1(&input())?, 4361);
        Ok(())
    }

    #[test]
    fn ex2() -> Result<()> {
        assert_eq!(part2(&input())?, 467835);
        Ok(())
    }

    fn input() -> Schematic {
        [
            "467..114..",
            "...*......",
            "..35..633.",
            "......#...",
            "617*......",
            ".....+.58.",
            "..592.....",
            "......755.",
            "...$.*....",
            ".664.598..",
        ]
        .join("\n")
        .parse()
        .expect("the rows of the example are of the same length")
    }
}
