use algo::{Grid, Point2d};
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 10: Hoof It", parse, part1, part2)
}

type TopographicMap = Grid<u8, usize>;

fn parse(input: &str) -> Result<TopographicMap> {
    input.parse::<Grid<char, usize>>()?.try_map(|ch| {
        ch.to_digit(10)
            .map(|x| x as u8)
            .ok_or_else(|| format!("non digit character `{ch}` found").into())
    })
}

fn part1(map: &TopographicMap) -> Result<usize> {
    let sum = find_trailheads(map)
        .iter()
        .map(|coord| trailhead_value(map, *coord, SearchMode::Score))
        .sum::<usize>();
    Ok(sum)
}

fn part2(map: &TopographicMap) -> Result<usize> {
    let sum = find_trailheads(map)
        .iter()
        .map(|coord| trailhead_value(map, *coord, SearchMode::Rate))
        .sum::<usize>();
    Ok(sum)
}

type Coordinate = Point2d<usize>;

fn find_trailheads(map: &TopographicMap) -> Vec<Coordinate> {
    map.iter()
        .filter(|(_, val)| **val == 0)
        .map(|(coordinate, _)| coordinate)
        .collect()
}

enum SearchMode {
    Score,
    Rate,
}

fn trailhead_value(map: &TopographicMap, start: Coordinate, mode: SearchMode) -> usize {
    assert!(map[start] == 0);
    let mut stack = vec![start];
    let mut visited: HashSet<Coordinate> = HashSet::new();
    let mut count = 0;
    while let Some(coordinate) = stack.pop() {
        if matches!(mode, SearchMode::Score) {
            visited.insert(coordinate);
        }
        if map[coordinate] == 9 {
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

fn get_adjacent(map: &TopographicMap, coordinate: Coordinate) -> Vec<Coordinate> {
    let expected_value = map[coordinate] + 1;
    map.neighbors(coordinate)
        .filter(|(_, val)| **val == expected_value)
        .map(|(adjacent, _)| adjacent)
        .collect()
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

    fn example() -> Result<TopographicMap> {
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
