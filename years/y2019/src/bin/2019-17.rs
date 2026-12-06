use algo::{Direction, Point2d};
use launcher::{ExitCode, Result};
use y2019::intcode_computer::{ExecutionStatus, Int, IntcodeComputer, Memory, parse_program};

use std::collections::{HashMap, HashSet};

fn main() -> ExitCode {
    launcher::run("Day 17: Set and Forget", parse, part1, part2)
}

fn parse(input: &str) -> Result<Memory> {
    Ok(parse_program(input))
}

fn part1(program: &[Int]) -> Result<Int> {
    let map = build_map(program)?;
    let sum = map
        .keys()
        .filter(|p| {
            Direction::all()
                .iter()
                .map(|dir| p.moved_by(dir))
                .map(|adj| map.contains_key(&adj) as u8)
                .sum::<u8>()
                > 2
        })
        .map(|p| p.x * p.y)
        .sum::<Int>();
    Ok(sum)
}

fn part2(program: &[Int]) -> Result<Int> {
    let map = build_map(program)?;
    let pos = bot_position(&map).ok_or("bot not found")?;
    let bot = map.get(&pos).ok_or("failed to determine direction")?;
    let direction = bot_direction(*bot)?;
    let path = {
        let stack = build_path(&map, pos, direction)?;
        extract_path(&stack)
    };
    //
    let input = build_movement_instructions(&path)?;
    let mut computer = IntcodeComputer::with_size(10 * 1024);
    let mut program = program.to_vec();
    program[0] = 2;
    computer.load_program(&program);
    computer.push_input_str(&input);

    let status = computer.run();
    if !matches!(status, ExecutionStatus::Halted) {
        return Err(format!("unexpected execution status: {status:?}").into());
    }
    computer.pop_output().ok_or("output is empty".into())
}

fn build_movement_instructions(input: &[String]) -> Result<String> {
    if input.is_empty() {
        return Err("the path is empty".into());
    }
    let max_length = 20;
    let path = input.join(",");

    let mut dictionary = HashSet::<String>::new();

    for from in 0..input.len() - 1 {
        for len in 1..input.len() - from {
            let pattern = input[from..from + len].join(",");
            if dictionary.contains(&pattern) {
                continue;
            }
            if !(3..=max_length).contains(&pattern.len()) {
                continue;
            }
            let count = path.matches(&pattern).count();
            if count > 1 {
                dictionary.insert(pattern);
            }
        }
    }

    let patterns = dictionary.into_iter().collect::<Vec<_>>();
    let allowed_set = [',', 'A', 'B', 'C'].into_iter().collect::<HashSet<_>>();
    for (a, a_pattern) in patterns.iter().enumerate() {
        let compressed = path.replace(a_pattern, "A");
        for (b, b_pattern) in patterns.iter().enumerate().skip(a) {
            let compressed = compressed.replace(b_pattern, "B");
            for c_pattern in patterns.iter().skip(b) {
                let compressed = compressed.replace(c_pattern, "C");
                if compressed.len() > max_length {
                    continue;
                }
                let is_valid = compressed.chars().all(|ch| allowed_set.contains(&ch));
                if is_valid {
                    return Ok([
                        compressed,
                        a_pattern.clone(),
                        b_pattern.clone(),
                        c_pattern.clone(),
                        "n\n".to_string(),
                    ]
                    .join("\n"));
                }
            }
        }
    }

    Err("the path cannot be split into three movement functions".into())
}

fn extract_path(stack: &[StackNode]) -> Vec<String> {
    stack
        .iter()
        .skip(1)
        .map(|x| match x.path_element {
            PathElement::Direct => x.distance.to_string(),
            PathElement::Left => "L".to_string(),
            PathElement::Right => "R".to_string(),
        })
        .collect::<Vec<_>>()
}

type Point = Point2d<Int>;
type ScaffoldMap = HashMap<Point, Int>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PathElement {
    Left,
    Right,
    Direct,
}
#[derive(Debug, Clone)]
struct StackNode {
    path_element: PathElement,
    distance: usize,
    direction: Direction,
    position: Point,
}

fn build_path(
    map: &ScaffoldMap,
    start_position: Point,
    initial_direction: Direction,
) -> Result<Vec<StackNode>> {
    let total_nodes = map.keys().len();
    let mut visited = HashSet::<Point>::new();

    let mut stack = Vec::new();
    stack.push(StackNode {
        path_element: PathElement::Direct,
        distance: 0,
        direction: initial_direction,
        position: start_position,
    });

    while let Some(node) = stack.last() {
        visited.insert(node.position);
        if visited.len() == total_nodes {
            break;
        }

        // get adjacent
        let adjacent = Direction::all()
            .iter()
            .map(|dir| (*dir, node.position.moved_by(dir)))
            .filter(|(_, p)| map.get(p).is_some())
            .collect::<HashMap<_, _>>();

        // can move in current direction
        if let Some(point) = adjacent.get(&node.direction) {
            let next = StackNode {
                path_element: PathElement::Direct,
                distance: 1 + node.distance,
                direction: node.direction,
                position: *point,
            };
            if next.path_element == node.path_element {
                _ = stack.pop();
            }
            stack.push(next);
            continue;
        }

        // can turn left
        if adjacent.contains_key(&node.direction.turn_left()) {
            let next = StackNode {
                path_element: PathElement::Left,
                distance: 0,
                direction: node.direction.turn_left(),
                position: node.position,
            };
            stack.push(next);
            continue;
        }

        // can turn right
        if adjacent.contains_key(&node.direction.turn_right()) {
            let next = StackNode {
                path_element: PathElement::Right,
                distance: 0,
                direction: node.direction.turn_right(),
                position: node.position,
            };
            stack.push(next);
            continue;
        }
        return Err("the scaffold has a dead end before all of it is visited".into());
    }

    Ok(stack)
}

fn bot_position(map: &ScaffoldMap) -> Option<Point> {
    map.iter()
        .find(|(_, v)| b"^v<>".contains(&(**v as u8)))
        .map(|(k, _)| *k)
}

fn build_map(input: &[Int]) -> Result<ScaffoldMap> {
    let mut computer = IntcodeComputer::with_size(10 * 1024);
    computer.load_program(input);
    let status = computer.run();
    if !matches!(status, ExecutionStatus::Halted) {
        return Err(format!("unexpected execution status: {status:?}").into());
    }
    let output = computer.sink_outputs();
    Ok(convert_map(&output))
}

fn convert_map(output: &[Int]) -> ScaffoldMap {
    let mut result = ScaffoldMap::new();
    let mut point = Point::zero();
    for val in output {
        match *val {
            46 => {}
            10 => {
                point = Point::new(0, point.y + 1);
                continue;
            }
            _ => {
                result.insert(point, *val);
            }
        }
        point = Point::new(point.x + 1, point.y);
    }
    result
}

fn bot_direction(value: Int) -> Result<Direction> {
    match value as u8 {
        b'^' => Ok(Direction::Up),
        b'v' => Ok(Direction::Down),
        b'<' => Ok(Direction::Left),
        b'>' => Ok(Direction::Right),
        _ => Err(format!("unexpected direction value {value}").into()),
    }
}
