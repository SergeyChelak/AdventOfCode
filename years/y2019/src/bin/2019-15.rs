use algo::{Direction, Point2d};
use launcher::{ExitCode, Result};
use y2019::intcode_computer::{ExecutionStatus, Int, IntcodeComputer, Memory, parse_program};

use std::collections::{HashMap, HashSet};

fn main() -> ExitCode {
    launcher::run("Day 15: Oxygen System", parse, part1, part2)
}

fn parse(input: &str) -> Result<Memory> {
    Ok(parse_program(input))
}

fn part1(program: &[Int]) -> Result<Int> {
    let data = traverse_environment(program)?;
    let distance = data
        .oxygen_position
        .and_then(|p| data.distance_map.get(&p))
        .ok_or("the oxygen system is not found")?;
    Ok(*distance)
}

fn part2(program: &[Int]) -> Result<usize> {
    let mut data = traverse_environment(program)?;
    let start = data
        .oxygen_position
        .ok_or("the oxygen system is not found")?;
    Ok(fill(&mut data.map, start))
}

type Position = Point2d<isize>;

const DIRECTION_NORTH: Int = 1;
const DIRECTION_SOUTH: Int = 2;
const DIRECTION_WEST: Int = 3;
const DIRECTION_EAST: Int = 4;

fn movement_command(direction: Direction) -> Int {
    match direction {
        Direction::Up => DIRECTION_NORTH,
        Direction::Down => DIRECTION_SOUTH,
        Direction::Left => DIRECTION_WEST,
        Direction::Right => DIRECTION_EAST,
    }
}

const TILE_UNDEFINED: Int = -1;
const TILE_WALL: Int = 0;
const TILE_FREE: Int = 1;
const TILE_OXYGEN: Int = 2;

type TileMap = HashMap<Position, Int>;
type DistanceMap = HashMap<Position, Int>;

struct Environment {
    map: TileMap,
    distance_map: DistanceMap,
    oxygen_position: Option<Position>,
}

fn traverse_environment(input: &[Int]) -> Result<Environment> {
    let mut computer = IntcodeComputer::with_size(10 * 1024);
    computer.load_program(input);

    let mut position = Position::zero();
    let mut path: Vec<Direction> = Vec::new();

    let mut oxygen_position: Option<Position> = None;

    let mut map = TileMap::new();
    let mut distance_map: HashMap<Position, Int> = HashMap::new();
    map.insert(position, TILE_FREE);

    loop {
        let mut is_backtracking = false;
        // has adjacent?
        if let Some(dir) = Direction::all().iter().find(|dir| {
            let p = position.moved_by(dir);
            let distance = distance_map.get(&p).unwrap_or(&Int::MAX);
            *distance > path.len() as Int + 1
        }) {
            path.push(*dir);
        } else if let Some(dir) = path.pop() {
            // backtrack
            path.push(dir.reverse());
            is_backtracking = true;
        }
        let Some(dir) = path.pop() else {
            break;
        };
        computer.push_input(movement_command(dir));
        let status = computer.run();
        if !matches!(status, ExecutionStatus::WaitForInput) {
            return Err(format!("unexpected execution status: {status:?}").into());
        }
        let Some(output) = computer.pop_output() else {
            return Err("empty output".into());
        };

        let next = position.moved_by(&dir);
        map.insert(next, output);
        if output != TILE_WALL {
            position = next;
            if !is_backtracking {
                path.push(dir);
            }
        }
        distance_map.insert(next, path.len() as Int);

        if output == TILE_OXYGEN {
            oxygen_position = Some(next)
        }
    }
    Ok(Environment {
        map,
        distance_map,
        oxygen_position,
    })
}

fn fill(map: &mut TileMap, start: Position) -> usize {
    let mut positions: HashSet<Position> = HashSet::new();
    positions.insert(start);
    let mut steps = 0;

    while !positions.is_empty() {
        let mut next = HashSet::new();
        for p in positions.iter() {
            Direction::all()
                .iter()
                .map(|dir| p.moved_by(dir))
                .filter(|p| {
                    let tile = map.get(p).unwrap_or(&TILE_UNDEFINED);
                    *tile == TILE_FREE
                })
                .for_each(|p| {
                    next.insert(p);
                });
        }
        next.iter().for_each(|p| {
            map.insert(*p, TILE_OXYGEN);
        });
        positions = next;
        if !positions.is_empty() {
            steps += 1;
        }
    }
    steps
}
