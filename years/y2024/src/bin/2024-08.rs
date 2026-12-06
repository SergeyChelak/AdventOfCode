use algo::Point2d;
use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};

fn main() -> ExitCode {
    launcher::run("Day 8: Resonant Collinearity", parse, part1, part2)
}

type Coordinate = Point2d<isize>;

type CoordinateSet = HashSet<Coordinate>;
type CharCoordinateMap = HashMap<char, Vec<Coordinate>>;

fn parse(input: &str) -> Result<Vec<Vec<char>>> {
    let grid = input
        .lines()
        .map(|s| s.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    // for the i-th antenna of a frequency the parts take the width of the grid from row i
    if make_char_coordinate_map(&grid)
        .values()
        .any(|antennas| antennas.len() > grid.len())
    {
        return Err("a frequency has more antennas than the grid has rows".into());
    }
    Ok(grid)
}

fn part1(grid: &[Vec<char>]) -> Result<usize> {
    let map = make_char_coordinate_map(grid);
    let mut locations = CoordinateSet::new();
    for entry in map.values() {
        if entry.len() < 2 {
            continue;
        }
        let rows = grid.len() as isize;
        let arr = entry.iter().collect::<Vec<_>>();
        for (i, a) in arr.iter().enumerate() {
            let cols = grid[i].len() as isize;
            for b in arr.iter().skip(i + 1) {
                let d_row = b.y - a.y;
                let d_col = b.x - a.x;
                [
                    Coordinate::new(a.y - d_row, a.x - d_col),
                    Coordinate::new(b.y + d_row, b.x + d_col),
                ]
                .iter()
                .filter(|coord| is_valid(coord, rows, cols))
                .for_each(|coord| {
                    locations.insert(*coord);
                });
            }
        }
    }
    Ok(locations.len())
}

fn part2(grid: &[Vec<char>]) -> Result<usize> {
    let map = make_char_coordinate_map(grid);
    let mut locations = CoordinateSet::new();

    for entry in map.values() {
        if entry.len() < 2 {
            continue;
        }
        let rows = grid.len() as isize;
        let arr = entry.iter().collect::<Vec<_>>();
        for (i, a) in arr.iter().enumerate() {
            let cols = grid[i].len() as isize;
            let mut append_from_line = |coord: &Coordinate, d_row: isize, d_col: isize| {
                for k in 0.. {
                    let coord = Coordinate::new(coord.y - k * d_row, coord.x - k * d_col);
                    if !is_valid(&coord, rows, cols) {
                        break;
                    }
                    locations.insert(coord);
                }
            };
            for b in arr.iter().skip(i + 1) {
                let d_row = b.y - a.y;
                let d_col = b.x - a.x;
                append_from_line(a, -d_row, -d_col);
                append_from_line(b, d_row, d_col);
            }
        }
    }
    Ok(locations.len())
}

fn make_char_coordinate_map(input: &[Vec<char>]) -> CharCoordinateMap {
    let mut map = CharCoordinateMap::new();
    for (row, arr) in input.iter().enumerate() {
        for (col, ch) in arr.iter().enumerate() {
            if *ch == '.' {
                continue;
            }
            let entry = map.entry(*ch).or_default();
            entry.push(Coordinate::new(col as isize, row as isize));
        }
    }
    map
}

fn is_valid(coord: &Coordinate, rows: isize, cols: isize) -> bool {
    coord.y >= 0 && coord.y < rows && coord.x >= 0 && coord.x < cols
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let grid = example()?;
        assert_eq!(part1(&grid)?, 14);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let grid = example()?;
        assert_eq!(part2(&grid)?, 34);
        Ok(())
    }

    fn example() -> Result<Vec<Vec<char>>> {
        let input = [
            "............",
            "........0...",
            ".....0......",
            ".......0....",
            "....0.......",
            "......A.....",
            "............",
            "............",
            "........A...",
            ".........A..",
            "............",
            "............",
        ];
        parse(&input.join("\n"))
    }
}
