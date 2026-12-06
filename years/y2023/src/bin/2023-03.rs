use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 3: Gear Ratios", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<Vec<char>>> {
    let schematic = input
        .lines()
        .map(|s| s.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    if schematic.iter().any(|row| row.len() != schematic[0].len()) {
        return Err("lines of different length".into());
    }
    Ok(schematic)
}

fn part1(schematic: &[Vec<char>]) -> Result<u32> {
    let mut total = 0;
    for (row, arr) in schematic.iter().enumerate() {
        let mut acc = 0;
        let mut has_symbol = false;
        for (col, val) in arr.iter().enumerate() {
            if val.is_numeric() {
                let digit = val
                    .to_digit(10)
                    .ok_or_else(|| format!("`{val}` is not a decimal digit"))?;
                acc = acc * 10 + digit;
                has_symbol |= has_adjacent_symbol(schematic, row, col);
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

fn part2(schematic: &[Vec<char>]) -> Result<u32> {
    let mut total = 0;
    for (row, arr) in schematic.iter().enumerate() {
        for (col, val) in arr.iter().enumerate() {
            if *val != '*' {
                continue;
            }
            let positions = adjacent_digits(schematic, row, col)?;
            if positions.len() == 2 {
                total += positions[0] * positions[1];
            }
        }
    }
    Ok(total)
}

fn has_adjacent_symbol(matrix: &[Vec<char>], row: usize, col: usize) -> bool {
    adjacent_positions(matrix, row, col)
        .iter()
        .map(|(r, c)| matrix[*r][*c])
        .filter(|ch| !matches!(ch, '.' | '0'..='9'))
        .count()
        > 0
}

fn adjacent_digits(matrix: &[Vec<char>], row: usize, col: usize) -> Result<Vec<u32>> {
    adjacent_positions(matrix, row, col)
        .into_iter()
        .filter(|(r, c)| matrix[*r][*c].is_numeric())
        .map(|(r, c)| (r, calc_digit_range(&matrix[r], c)))
        .collect::<HashSet<_>>()
        .iter()
        .map(|(r, (begin, end))| {
            let number = String::from_iter(&matrix[*r][*begin..=*end]);
            number
                .parse::<u32>()
                .map_err(|_| format!("unknown number `{number}`").into())
        })
        .collect()
}

fn adjacent_positions(matrix: &[Vec<char>], row: usize, col: usize) -> Vec<(usize, usize)> {
    let up = row > 0;
    let down = row < matrix.len() - 1;
    let left = col > 0;
    let right = col < matrix[row].len() - 1;

    let mut positions = Vec::with_capacity(8);
    if up {
        positions.push((row - 1, col));
    }
    if down {
        positions.push((row + 1, col));
    }
    if left {
        positions.push((row, col - 1));
    }
    if right {
        positions.push((row, col + 1));
    }
    if up && left {
        positions.push((row - 1, col - 1));
    }
    if up && right {
        positions.push((row - 1, col + 1));
    }
    if down && left {
        positions.push((row + 1, col - 1));
    }
    if down && right {
        positions.push((row + 1, col + 1));
    }
    positions
}

fn calc_digit_range(input: &[char], pos: usize) -> (usize, usize) {
    let mut begin = pos;
    while begin > 0 {
        if input[begin - 1].is_numeric() {
            begin -= 1;
        } else {
            break;
        }
    }
    let mut end = pos;
    while end < input.len() - 1 {
        if input[end + 1].is_numeric() {
            end += 1;
        } else {
            break;
        }
    }
    (begin, end)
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

    fn input() -> Vec<Vec<char>> {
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
        .iter()
        .map(|s| s.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>()
    }
}
