use algo::{Point2d, Vec2};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 3: Toboggan Trajectory", parse, part1, part2)
}

type Position = Point2d<usize>;

fn parse(input: &str) -> Result<Vec2<char>> {
    let map = input
        .lines()
        .map(|x| x.chars().collect::<Vec<_>>())
        .collect::<Vec2<_>>();
    if map.iter().any(|row| row.is_empty()) {
        return Err("empty row in the map".into());
    }
    Ok(map)
}

fn trees_count(map: &Vec2<char>, step: &Position) -> usize {
    let mut current = Position::zero();
    let mut trees = 0usize;
    while current.y < map.len() {
        let width = map[current.y].len();
        if map[current.y][current.x % width] == '#' {
            trees += 1;
        }
        current = current.add(step);
    }
    trees
}

fn part1(map: &Vec2<char>) -> Result<usize> {
    let step = Position::new(3, 1);
    Ok(trees_count(map, &step))
}

fn part2(map: &Vec2<char>) -> Result<usize> {
    let product = [(1, 1), (3, 1), (5, 1), (7, 1), (1, 2)]
        .iter()
        .map(|(x, y)| Position::new(*x, *y))
        .map(|step| trees_count(map, &step))
        .product::<usize>();
    Ok(product)
}
