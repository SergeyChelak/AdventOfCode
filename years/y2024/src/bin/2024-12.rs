use algo::{Direction, Grid, Point2d};
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 12: Garden Groups", parse, part1, part2)
}

type Garden = Grid<char, usize>;

fn parse(input: &str) -> Result<Garden> {
    Ok(input.parse()?)
}

fn part1(garden: &Garden) -> Result<usize> {
    let price = |garden: &Garden, position: Position, visited: &mut HashSet<Position>| -> usize {
        let area = find_area(garden, position, visited);
        find_perimeter(&area) * area.len()
    };
    Ok(calculate(garden, price))
}

fn part2(garden: &Garden) -> Result<usize> {
    let price = |garden: &Garden, position: Position, visited: &mut HashSet<Position>| -> usize {
        let area = find_area(garden, position, visited);
        find_sides(&area) * area.len()
    };
    Ok(calculate(garden, price))
}

type Position = Point2d<usize>;

fn calculate(
    garden: &Garden,
    f: impl Fn(&Garden, Position, &mut HashSet<Position>) -> usize,
) -> usize {
    let mut visited = HashSet::new();
    let mut total = 0;
    for position in garden.points() {
        if visited.contains(&position) {
            continue;
        }
        total += f(garden, position, &mut visited);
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
        perimeter += 4 - Direction::ALL
            .iter()
            .filter_map(|dir| pos.checked_step(*dir))
            .filter(|p| area.contains(p))
            .count();
    }
    perimeter
}

fn find_area(
    garden: &Garden,
    from: Position,
    visited: &mut HashSet<Position>,
) -> HashSet<Position> {
    let mut area = HashSet::new();
    let plot_id = garden[from];
    let mut queue = vec![from];
    while let Some(pos) = queue.pop() {
        if visited.contains(&pos) {
            continue;
        }
        visited.insert(pos);
        area.insert(pos);
        for (adj, plot) in garden.neighbors(pos) {
            if *plot != plot_id || visited.contains(&adj) {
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

    fn example() -> Result<Garden> {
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
