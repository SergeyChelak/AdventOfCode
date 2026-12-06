use algo::{Direction8, Grid, Point2d};
use launcher::{ExitCode, Result};

use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::mem;

fn main() -> ExitCode {
    launcher::run("Day 11: Seating System", parse, part1, part2)
}

type Layout = Grid<char, usize>;

fn parse(input: &str) -> Result<Layout> {
    Ok(input.parse()?)
}

fn occupied_count(
    layout: &Layout,
    criteria: impl Fn(&Layout, Position) -> usize,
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

fn part1(layout: &Layout) -> Result<usize> {
    Ok(occupied_count(layout, close_adjacent_occupied, 4))
}

fn part2(layout: &Layout) -> Result<usize> {
    Ok(occupied_count(layout, far_adjacent_occupied, 5))
}

type Position = Point2d<usize>;

const POSITION_EMPTY: char = 'L';
const POSITION_OCCUPIED: char = '#';
const POSITION_FLOOR: char = '.';

fn next_generation(
    matrix: &Layout,
    adj_count: &impl Fn(&Layout, Position) -> usize,
    tolerance: usize,
    output: &mut Layout,
) {
    for (pos, val) in matrix.iter() {
        if *val == POSITION_FLOOR {
            output[pos] = *val;
            continue;
        }
        let occupied = adj_count(matrix, pos);
        let val_next = match (*val, occupied) {
            (POSITION_EMPTY, 0) => POSITION_OCCUPIED,
            (POSITION_OCCUPIED, x) if x >= tolerance => POSITION_EMPTY,
            (x, _) => x,
        };
        output[pos] = val_next;
    }
}

fn close_adjacent_occupied(matrix: &Layout, pos: Position) -> usize {
    matrix
        .neighbors_with_diagonals(pos)
        .filter(|(_, ch)| **ch == POSITION_OCCUPIED)
        .count()
}

fn far_adjacent_occupied(matrix: &Layout, pos: Position) -> usize {
    Direction8::ALL
        .into_iter()
        .filter(|direction| {
            let mut seats = matrix.ray(pos, *direction).map(|(_, ch)| *ch);
            seats.find(|ch| *ch != POSITION_FLOOR) == Some(POSITION_OCCUPIED)
        })
        .count()
}

fn total_occupied_count(matrix: &Layout) -> usize {
    matrix
        .cells()
        .filter(|ch| **ch == POSITION_OCCUPIED)
        .count()
}
