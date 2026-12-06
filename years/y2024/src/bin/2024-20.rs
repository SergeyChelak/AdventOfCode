use algo::{Grid, Point2d, search};
use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 20: Race Condition", parse, part1, part2)
}

type Int = usize;
type Position = Point2d<Int>;
const WALL: char = '#';

type Racetrack = Grid<char, usize>;

fn parse(input: &str) -> Result<Racetrack> {
    Ok(input.parse()?)
}

fn part1(map: &Racetrack) -> Result<usize> {
    let start = map
        .position(|tile| *tile == 'S')
        .ok_or("start position not found")?;
    let distances = distances_with_bfs(map, start);
    let mut total = 0;
    for (pos, tile) in map.iter() {
        if *tile == WALL {
            continue;
        }
        let dist = *distances
            .get(&pos)
            .ok_or("a tile cannot be reached from the start")?;
        let positions = [
            Some(Position::new(pos.x, pos.y + 2)),
            Some(Position::new(pos.x + 2, pos.y)),
            Some(Position::new(pos.x + 1, pos.y + 1)),
            pos.y.checked_sub(1).map(|y| Position::new(pos.x + 1, y)),
        ];
        for p in positions.into_iter().flatten() {
            if matches!(map.get(p), None | Some(&WALL)) {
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
    Ok(total)
}

fn part2(map: &Racetrack) -> Result<usize> {
    let start = map
        .position(|tile| *tile == 'S')
        .ok_or("start position not found")?;
    let distances = distances_with_bfs(map, start);
    let mut total = 0;
    for (pos1, dist1) in distances.iter() {
        for (pos2, dist2) in distances.iter() {
            if pos1 == pos2 {
                continue;
            }
            let val = pos1.manhattan_distance(*pos2);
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

fn distances_with_bfs(map: &Racetrack, start: Position) -> HashMap<Position, usize> {
    let track = |from: &Position| {
        let tiles = map.neighbors(*from).filter(|(_, tile)| **tile != WALL);
        tiles.map(|(next, _)| next)
    };
    search::reachable([start], track).collect()
}
