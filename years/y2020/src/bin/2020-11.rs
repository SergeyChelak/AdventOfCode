use algo::{Direction, Point2d, Vec2};
use launcher::{ExitCode, Result};

use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::mem;

fn main() -> ExitCode {
    launcher::run("Day 11: Seating System", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec2<char>> {
    let layout = input
        .lines()
        .map(|x| x.chars().collect::<Vec<_>>())
        .collect();
    Ok(layout)
}

fn occupied_count(
    layout: &Vec2<char>,
    criteria: impl Fn(&Vec2<char>, Position) -> usize,
    tolerance: usize,
) -> usize {
    let mut hashes = HashSet::new();
    let mut arr_in = layout.clone();
    let mut arr_out = layout.clone();

    let buf_in = &mut arr_in;
    let buf_out = &mut arr_out;

    loop {
        let mut hasher = std::hash::DefaultHasher::new();
        buf_in.hash(&mut hasher);
        let hash = hasher.finish();
        if hashes.contains(&hash) {
            break;
        }
        hashes.insert(hash);
        next_generation(buf_in, &criteria, tolerance, buf_out);
        mem::swap(buf_in, buf_out);
    }
    total_occupied_count(buf_in)
}

fn part1(layout: &Vec2<char>) -> Result<usize> {
    Ok(occupied_count(layout, close_adjacent_occupied, 4))
}

fn part2(layout: &Vec2<char>) -> Result<usize> {
    Ok(occupied_count(layout, far_adjacent_occupied, 5))
}

type Position = Point2d<usize>;

const POSITION_EMPTY: char = 'L';
const POSITION_OCCUPIED: char = '#';
const POSITION_FLOOR: char = '.';

fn next_generation(
    matrix: &Vec2<char>,
    adj_count: &impl Fn(&Vec2<char>, Position) -> usize,
    tolerance: usize,
    output: &mut Vec2<char>,
) {
    for (i, row) in matrix.iter().enumerate() {
        for (j, val) in row.iter().enumerate() {
            if *val == POSITION_FLOOR {
                output[i][j] = *val;
                continue;
            }
            let pos = Position::new(j, i);
            let occupied = adj_count(matrix, pos);
            let val_next = match (*val, occupied) {
                (POSITION_EMPTY, 0) => POSITION_OCCUPIED,
                (POSITION_OCCUPIED, x) if x >= tolerance => POSITION_EMPTY,
                (x, _) => x,
            };
            output[i][j] = val_next;
        }
    }
}

fn close_adjacent_occupied(matrix: &Vec2<char>, pos: Position) -> usize {
    Direction::circular_directions()
        .iter()
        .filter_map(|dir| pos.safe_moved_with_dirs(dir))
        .filter_map(|p| matrix.get(p.y)?.get(p.x))
        .filter(|ch| **ch == POSITION_OCCUPIED)
        .count()
}

fn far_adjacent_occupied(matrix: &Vec2<char>, pos: Position) -> usize {
    let mut count = 0;
    for dir in Direction::circular_directions() {
        let mut tmp = pos;
        while let Some(next) = tmp.safe_moved_with_dirs(&dir) {
            let Some(ch) = matrix.get(next.y).and_then(|row| row.get(next.x)) else {
                break;
            };
            match *ch {
                POSITION_FLOOR => {
                    tmp = next;
                    continue;
                }
                x => {
                    if x == POSITION_OCCUPIED {
                        count += 1;
                    }
                    break;
                }
            };
        }
    }

    count
}

fn total_occupied_count(matrix: &Vec2<char>) -> usize {
    matrix
        .iter()
        .flatten()
        .filter(|ch| **ch == POSITION_OCCUPIED)
        .count()
}
