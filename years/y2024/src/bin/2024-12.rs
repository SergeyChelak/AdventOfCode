use algo::{Direction, Point2d, Vec2};
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 12: Garden Groups", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec2<char>> {
    let garden = input
        .lines()
        .map(|row| row.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    if garden.iter().any(|row| row.len() != garden[0].len()) {
        return Err("lines of different length".into());
    }
    Ok(garden)
}

fn part1(garden: &Vec2<char>) -> Result<usize> {
    let price =
        |region: &[Vec<char>], position: Position, visited: &mut HashSet<Position>| -> usize {
            let area = find_area(region, position, visited);
            find_perimeter(&area) * area.len()
        };
    Ok(calculate(garden, price))
}

fn part2(garden: &Vec2<char>) -> Result<usize> {
    let price =
        |region: &[Vec<char>], position: Position, visited: &mut HashSet<Position>| -> usize {
            let area = find_area(region, position, visited);
            find_sides(&area) * area.len()
        };
    Ok(calculate(garden, price))
}

type Position = Point2d<usize>;

fn calculate(
    region: &[Vec<char>],
    f: impl Fn(&[Vec<char>], Position, &mut HashSet<Position>) -> usize,
) -> usize {
    let mut visited = HashSet::new();
    let mut total = 0;
    for (row, arr) in region.iter().enumerate() {
        for (col, _) in arr.iter().enumerate() {
            let position = Position::new(col, row);
            if visited.contains(&position) {
                continue;
            }
            total += f(region, position, &mut visited);
        }
    }
    total
}

fn find_sides(area: &HashSet<Position>) -> usize {
    let area = area
        .iter()
        .map(|p| (p.y as isize * 10, p.x as isize * 10))
        .collect::<HashSet<_>>();
    let mut all_corners = HashSet::new();
    let offsets = [(-5, -5), (5, -5), (5, 5), (-5, 5)];
    for (row, col) in &area {
        for (dr, dc) in offsets {
            let r = row + dr;
            let c = col + dc;
            all_corners.insert((r, c));
        }
    }
    let mut total = 0;
    for (r, c) in &all_corners {
        let config = offsets
            .iter()
            .map(|(dr, dc)| (r + dr, c + dc))
            .map(|p| area.contains(&p))
            .collect::<Vec<_>>();
        let count = config.iter().filter(|x| **x).count();
        match count {
            1 => total += 1,
            2 if config == vec![true, false, true, false]
                || config == vec![false, true, false, true] =>
            {
                total += 2
            }
            3 => total += 1,
            _ => (),
        }
    }
    total
}

fn find_perimeter(area: &HashSet<Position>) -> usize {
    let mut perimeter = 0;
    for pos in area {
        // let Position { y: row, x: col } = *pos;
        perimeter += 4 - Direction::all()
            .iter()
            .filter_map(|dir| pos.safe_moved_by(dir))
            .filter(|p| area.contains(p))
            .count();
    }
    perimeter
}

fn find_area(
    region: &[Vec<char>],
    from: Position,
    visited: &mut HashSet<Position>,
) -> HashSet<Position> {
    let mut area = HashSet::new();
    let plot_id = region[from.y][from.x];
    let mut queue = vec![from];
    let rows = region.len();
    while let Some(pos) = queue.pop() {
        if visited.contains(&pos) {
            continue;
        }
        visited.insert(pos);
        area.insert(pos);
        let cols = region[pos.y].len();
        for adj in Direction::all()
            .iter()
            .filter_map(|dir| pos.safe_moved_by(dir))
            .filter(|p| p.y < rows && p.x < cols)
        {
            if region[adj.y][adj.x] != plot_id || visited.contains(&adj) {
                continue;
            }
            queue.push(adj);
        }
    }
    area
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let garden = example()?;
        assert_eq!(part1(&garden)?, 1930);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let garden = example()?;
        assert_eq!(part2(&garden)?, 1206);
        Ok(())
    }

    fn example() -> Result<Vec2<char>> {
        let lines = [
            "RRRRIICCFF",
            "RRRRIICCCF",
            "VVRRRCCFFF",
            "VVRCCCJFFF",
            "VVVVCJJCFE",
            "VVIVCCJJEE",
            "VVIIICJJEE",
            "MIIIIIJJEE",
            "MIIISIJEEE",
            "MMMISSJEEE",
        ];
        parse(&lines.join("\n"))
    }
}
