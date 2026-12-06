use algo::{Direction, Point2d, Vec2};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 4: Printing Department", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec2<char>> {
    let diagram = input
        .lines()
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .map(|x| x.chars().collect::<Vec<_>>())
        .collect::<Vec2<_>>();
    Ok(diagram)
}

fn part1(diagram: &Vec2<char>) -> Result<usize> {
    Ok(reachable_positions(diagram).len())
}

fn part2(diagram: &Vec2<char>) -> Result<usize> {
    let mut diagram = diagram.clone();
    let mut count = 0;
    loop {
        let positions = reachable_positions(&diagram);
        let len = positions.len();
        if len == 0 {
            break;
        }
        count += len;
        for p in positions {
            diagram[p.y][p.x] = DIAGRAM_EMPTY;
        }
    }
    Ok(count)
}

const DIAGRAM_ROLL: char = '@';
const DIAGRAM_EMPTY: char = '.';

type Position = Point2d<usize>;

fn reachable_positions(diagram: &Vec2<char>) -> Vec<Position> {
    let mut positions = Vec::new();
    let directions = Direction::circular_directions();
    for (row, arr) in diagram.iter().enumerate() {
        for (col, ch) in arr.iter().enumerate() {
            if *ch != DIAGRAM_ROLL {
                continue;
            }
            let p = Point2d::new(col, row);
            let adjacent_count = directions
                .iter()
                .filter_map(|dir| p.safe_moved_with_dirs(dir))
                .filter(|adj| {
                    let Some(val) = diagram.get(adj.y).and_then(|v| v.get(adj.x)) else {
                        return false;
                    };
                    *val == DIAGRAM_ROLL
                })
                .count();
            if adjacent_count < 4 {
                positions.push(p);
            }
        }
    }
    positions
}
