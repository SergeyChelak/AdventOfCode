use algo::{Direction, Point2d, Vec2};
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 10: Hoof It", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec2<u8>> {
    let map = input
        .lines()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| {
            s.chars()
                .map(|ch| {
                    ch.to_digit(10)
                        .map(|x| x as u8)
                        .ok_or_else(|| format!("non digit character `{ch}` found").into())
                })
                .collect::<Result<Vec<_>>>()
        })
        .collect::<Result<Vec<_>>>()?;
    if map.iter().any(|row| row.len() != map[0].len()) {
        return Err("lines of different length".into());
    }
    Ok(map)
}

fn part1(map: &Vec2<u8>) -> Result<usize> {
    let sum = find_trailheads(map)
        .iter()
        .map(|coord| trailhead_value(map, *coord, SearchMode::Score))
        .sum::<usize>();
    Ok(sum)
}

fn part2(map: &Vec2<u8>) -> Result<usize> {
    let sum = find_trailheads(map)
        .iter()
        .map(|coord| trailhead_value(map, *coord, SearchMode::Rate))
        .sum::<usize>();
    Ok(sum)
}

type Coordinate = Point2d<usize>;

fn find_trailheads(map: &[Vec<u8>]) -> Vec<Coordinate> {
    let mut result = Vec::new();
    for (row, arr) in map.iter().enumerate() {
        for (col, val) in arr.iter().enumerate() {
            if *val == 0 {
                result.push(Coordinate::new(col, row));
            }
        }
    }
    result
}

enum SearchMode {
    Score,
    Rate,
}

fn trailhead_value(map: &[Vec<u8>], start: Coordinate, mode: SearchMode) -> usize {
    assert!(map[start.y][start.x] == 0);
    let mut stack = vec![start];
    let mut visited: HashSet<Coordinate> = HashSet::new();
    let mut count = 0;
    while let Some(coordinate) = stack.pop() {
        if matches!(mode, SearchMode::Score) {
            visited.insert(coordinate);
        }
        let Coordinate { y: row, x: col } = coordinate;
        if map[row][col] == 9 {
            count += 1;
            continue;
        }
        get_adjacent(map, coordinate)
            .iter()
            .filter(|c| match mode {
                SearchMode::Score => !visited.contains(c),
                SearchMode::Rate => true,
            })
            .for_each(|c| {
                stack.push(*c);
            });
    }
    count
}

fn get_adjacent(map: &[Vec<u8>], coordinate: Coordinate) -> Vec<Coordinate> {
    let Coordinate { y: row, x: col } = coordinate;
    let rows = map.len();
    let cols = map[row].len();
    let expected_value = map[row][col] + 1;
    Direction::all()
        .iter()
        .filter_map(|dir| coordinate.safe_moved_by(dir))
        .filter(|p| p.x < cols && p.y < rows)
        .filter(|c| map[c.y][c.x] == expected_value)
        .collect::<Vec<_>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let map = example()?;
        assert_eq!(part1(&map)?, 36);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let map = example()?;
        assert_eq!(part2(&map)?, 81);
        Ok(())
    }

    fn example() -> Result<Vec2<u8>> {
        #[rustfmt::skip]
        let input = [
            "89010123",
            "78121874",
            "87430965",
            "96549874",
            "45678903",
            "32019012",
            "01329801",
            "10456732",
        ];
        parse(&input.join("\n"))
    }
}
