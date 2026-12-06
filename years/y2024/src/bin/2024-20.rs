use algo::{Direction, Point2d, Vec2, get_first_position};
use launcher::{ExitCode, Result};

use std::collections::{HashMap, VecDeque};

fn main() -> ExitCode {
    launcher::run("Day 20: Race Condition", parse, part1, part2)
}

type Int = usize;
type Position = Point2d<Int>;
const WALL: char = '#';

fn parse(input: &str) -> Result<Vec2<char>> {
    let map = input
        .lines()
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .map(|x| x.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    if map.iter().any(|row| row.len() != map[0].len()) {
        return Err("lines of different length".into());
    }
    Ok(map)
}

fn part1(map: &Vec2<char>) -> Result<usize> {
    let start = get_first_position(map, 'S').ok_or("start position not found")?;
    let distances = distances_with_bfs(map, start);
    let mut total = 0;
    let rows = map.len();
    let cols = map[0].len();
    for r in 1..rows - 1 {
        for c in 1..cols - 1 {
            if map[r][c] == WALL {
                continue;
            }
            let dist = *distances
                .get(&Position::new(c, r))
                .ok_or("a tile cannot be reached from the start")?;
            let mut positions = Vec::new();
            if r < rows - 2 {
                positions.push(Position::new(c, r + 2));
            }
            if c < cols - 2 {
                positions.push(Position::new(c + 2, r));
            }
            positions.push(Position::new(c + 1, r + 1));
            positions.push(Position::new(c + 1, r - 1));
            for p in positions {
                if map[p.y][p.x] == WALL {
                    continue;
                }
                let val = *distances
                    .get(&p)
                    .ok_or("a tile cannot be reached from the start")?;
                if val.abs_diff(dist) >= 102 {
                    total += 1;
                }
            }
        }
    }
    Ok(total)
}

fn part2(map: &Vec2<char>) -> Result<usize> {
    let start = get_first_position(map, 'S').ok_or("start position not found")?;
    let distances = distances_with_bfs(map, start);
    let mut total = 0;
    for (pos1, dist1) in distances.iter() {
        for (pos2, dist2) in distances.iter() {
            if pos1 == pos2 {
                continue;
            }
            let val = pos1.y.abs_diff(pos2.y) + pos1.x.abs_diff(pos2.x);
            if val > 20 {
                continue;
            }
            if *dist1 + val + 100 <= *dist2 {
                total += 1;
            }
        }
    }
    Ok(total)
}

fn distances_with_bfs(map: &[Vec<char>], start: Position) -> HashMap<Position, usize> {
    let mut queue = VecDeque::new();
    queue.push_back(start);

    let mut distances = HashMap::new();
    distances.insert(start, 0usize);

    let rows = map.len();
    let cols = map[0].len();

    while let Some(elem) = queue.pop_front() {
        let dist = *distances.get(&elem).expect("check code (1)");
        for next in Direction::all()
            .iter()
            .filter_map(|dir| elem.safe_moved_by(dir))
            .filter(|p| p.x < cols && p.y < rows)
        {
            if map[next.y][next.x] == WALL {
                continue;
            }
            if distances.contains_key(&next) {
                continue;
            }
            distances.insert(next, 1 + dist);
            queue.push_back(next);
        }
    }
    distances
}
