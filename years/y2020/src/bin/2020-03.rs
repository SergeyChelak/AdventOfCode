use algo::{Grid, Point2d};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 3: Toboggan Trajectory", parse, part1, part2)
}

type Position = Point2d<usize>;
type Map = Grid<char, usize>;

fn parse(input: &str) -> Result<Map> {
    let map: Map = input.parse()?;
    if map.is_empty() {
        return Err("the map is empty".into());
    }
    Ok(map)
}

fn trees_count(map: &Map, step: &Position) -> usize {
    let mut current = Position::zero();
    let mut trees = 0usize;
    while current.y < map.height() {
        let wrapped = Position::new(current.x % map.width(), current.y);
        if map[wrapped] == '#' {
            trees += 1;
        }
        current += *step;
    }
    trees
}

fn part1(map: &Map) -> Result<usize> {
    let step = Position::new(3, 1);
    Ok(trees_count(map, &step))
}

fn part2(map: &Map) -> Result<usize> {
    let product = [(1, 1), (3, 1), (5, 1), (7, 1), (1, 2)]
        .iter()
        .map(|(x, y)| Position::new(*x, *y))
        .map(|step| trees_count(map, &step))
        .product::<usize>();
    Ok(product)
}
