use algo::{Direction, Point2d, Vec2};
use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 15: Warehouse Woes", parse, part1, part2)
}

type Position = Point2d<usize>;

const ROBOT: char = '@';
const WALL: char = '#';
const EMPTY: char = '.';
const BOX: char = 'O';

const BOX_L: char = '[';
const BOX_R: char = ']';

struct Warehouse {
    map: Vec2<char>,
    path: Vec<Direction>,
}

fn parse(input: &str) -> Result<Warehouse> {
    let (map, path) = input
        .split_once("\n\n")
        .ok_or("no empty line between the map and the path")?;
    let map = map
        .split('\n')
        .map(|s| s.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    check_map(&map)?;
    let path = path
        .split('\n')
        .map(|s| s.trim())
        .flat_map(|s| s.chars())
        .map(|ch| match ch {
            'v' => Ok(Direction::Down),
            '>' => Ok(Direction::Right),
            '^' => Ok(Direction::Up),
            '<' => Ok(Direction::Left),
            _ => Err(format!("unexpected path character `{ch}`").into()),
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Warehouse { map, path })
}

/// What the moves rely on: known tiles, one robot, walls all around.
fn check_map(map: &[Vec<char>]) -> Result<()> {
    let mut tiles = map.iter().flatten();
    if let Some(ch) = tiles.find(|ch| ![ROBOT, WALL, EMPTY, BOX].contains(ch)) {
        return Err(format!("unexpected map character `{ch}`").into());
    }
    if map.iter().flatten().filter(|ch| **ch == ROBOT).count() != 1 {
        return Err("one robot is expected on the map".into());
    }
    if map.iter().any(|row| row.len() != map[0].len()) {
        return Err("lines of different length".into());
    }
    let is_wall = |ch: &char| *ch == WALL;
    let is_enclosed = map[0].iter().all(is_wall)
        && map[map.len() - 1].iter().all(is_wall)
        && map
            .iter()
            .all(|row| row.first() == Some(&WALL) && row.last() == Some(&WALL));
    if !is_enclosed {
        return Err("the map is not surrounded by walls".into());
    }
    Ok(())
}

fn part1(warehouse: &Warehouse) -> Result<usize> {
    let mut map = warehouse.map.clone();
    let mut pos = get_robot_position(&map).expect("robot position not found");
    map[pos.y][pos.x] = EMPTY;
    for dir in &warehouse.path {
        simple_move(&mut map, &mut pos, *dir);
    }
    Ok(calc_gps_sum(&map))
}

fn part2(warehouse: &Warehouse) -> Result<usize> {
    let mut map = expand_map(&warehouse.map);
    let mut pos = get_robot_position(&map).expect("robot position not found");
    for dir in &warehouse.path {
        wide_move(&mut map, &mut pos, *dir);
    }
    Ok(calc_gps_sum(&map))
}

fn expand_map(map: &[Vec<char>]) -> Vec2<char> {
    let mut result = Vec::new();
    for row in map.iter() {
        let mut tmp = Vec::new();
        for elem in row {
            match *elem {
                EMPTY => {
                    tmp.push(EMPTY);
                    tmp.push(EMPTY);
                }
                BOX => {
                    tmp.push(BOX_L);
                    tmp.push(BOX_R);
                }
                ROBOT => {
                    tmp.push(ROBOT);
                    tmp.push(EMPTY);
                }
                WALL => {
                    tmp.push(WALL);
                    tmp.push(WALL);
                }
                _ => unreachable!("failed to expand the map"),
            }
        }
        result.push(tmp);
    }
    result
}

fn get_robot_position(map: &[Vec<char>]) -> Option<Position> {
    for (r, row) in map.iter().enumerate() {
        for (c, elem) in row.iter().enumerate() {
            if *elem == ROBOT {
                return Some(Position::new(c, r));
            }
        }
    }
    None
}

fn simple_move(map: &mut [Vec<char>], pos: &mut Position, direction: Direction) {
    let mut current = *pos;
    let mut box_position: Option<Position> = None;
    loop {
        current = current.moved_by(&direction);
        match map[current.y][current.x] {
            WALL => {
                return;
            }
            BOX => {
                if box_position.is_none() {
                    box_position = Some(current);
                }
            }
            EMPTY => {
                break;
            }
            _ => unreachable!("???"),
        }
    }
    map[pos.y][pos.x] = EMPTY;
    if let Some(bp) = box_position {
        *pos = bp;
        map[current.y][current.x] = BOX;
    } else {
        *pos = current;
    }
    map[pos.y][pos.x] = EMPTY;
}

fn wide_move(map: &mut [Vec<char>], robot_position: &mut Position, direction: Direction) {
    let mut layers = vec![vec![*robot_position]];
    loop {
        let Some(layer) = layers.last() else {
            unreachable!("????")
        };
        let mut cells = Vec::new();
        for pos in layer {
            let next = pos.moved_by(&direction);
            match map[next.y][next.x] {
                WALL => return,
                BOX => panic!("Only wide boxes are expected"),
                BOX_L => {
                    cells.push(next);
                    if direction.is_vertical() {
                        cells.push(next.moved_by(&Direction::Right));
                    }
                }
                BOX_R => {
                    cells.push(next);
                    if direction.is_vertical() {
                        cells.push(next.moved_by(&Direction::Left));
                    }
                }
                _ => {
                    //
                }
            }
        }
        if cells.is_empty() {
            break;
        }
        layers.push(cells);
    }

    let preserved_values = {
        let mut store = HashMap::new();
        for p in layers.iter().flatten() {
            let val = map[p.y][p.x];
            store.insert(*p, val);
        }
        store
    };

    while let Some(layer) = layers.pop() {
        for p in layer {
            let val = preserved_values.get(&p).expect("Preserved value not found");
            let next = p.moved_by(&direction);
            map[next.y][next.x] = *val;
            map[p.y][p.x] = EMPTY;
        }
    }
    *robot_position = robot_position.moved_by(&direction);
}

fn calc_gps_sum(map: &[Vec<char>]) -> usize {
    let mut total = 0;
    for (r, row) in map.iter().enumerate() {
        for (c, elem) in row.iter().enumerate() {
            total += match *elem {
                BOX | BOX_L => r * 100 + c,
                // this should match to condition:
                // >> For these larger boxes, distances are measured from
                // >> the edge of the map to the closest edge of the box in question
                // but is it doesn't fit to the expected sum gps coordinates in example
                // Also, the statement above means that the rule should be applied to the rows as well
                // BOX_L => r * 100 + c.min(cols - c),
                _ => 0,
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_case_1() -> Result<()> {
        let input = "########
#..O.O.#
##@.O..#
#...O..#
#.#.O..#
#...O..#
#......#
########

<^^>>>vv<v>>v<<";
        let warehouse = parse(input)?;
        assert_eq!(2028, part1(&warehouse)?);
        Ok(())
    }

    #[test]
    fn small_case_2() -> Result<()> {
        let input = "##########
#..O..O.O#
#......O.#
#.OO..O.O#
#..O@..O.#
#O#..O...#
#O..O..O.#
#.OO.O.OO#
#....O...#
##########

<vv>^<v^>v>^vv^v>v<>v^v<v<^vv<<<^><<><>>v<vvv<>^v^>^<<<><<v<<<v^vv^v>^
vvv<<^>^v^^><<>>><>^<<><^vv^^<>vvv<>><^^v>^>vv<>v<<<<v<^v>^<^^>>>^<v<v
><>vv>v^v^<>><>>>><^^>vv>v<^^^>>v^v^<^^>v^^>v^<^v>v<>>v^v^<v>v^^<^^vv<
<<v<^>>^^^^>>>v^<>vvv^><v<<<>^^^vv^<vvv>^>v<^^^^v<>^>vvvv><>>v^<<^^^^^
^><^><>>><>^^<<^^v>>><^<v>^<vv>>v>>>^v><>^v><<<<v>>v<v<v>vvv>^<><<>^><
^>><>^v<><^vvv<^^<><v<<<<<><^v<<<><<<^^<v<^^^><^>>^<v^><<<^>>^v<v^v<v^
>^>>^v>vv>^<<^v<>><<><<v<<v><>v<^vv<<<>^^v^>^^>>><<^v>>v^v><^^>>^<>vv^
<><^^>^^^<><vvvvv^v<v<<>^v<v>v<<^><<><<><<<^^<<<^<<>><<><^^^>^^<>^>v<>
^^>vv<^v^v<vv>^<><v<^v>^^^>>>^^vvv^>vvv<>>>^<^>>>>>^<<^v>^vvv<>^<><<v>
v^^>>><<^^<>>^v^<v^vv<>v^<<>^<^v^v><^<<<><<^<v><v<>vv>>v><v^<vv<>v^<<^";
        let warehouse = parse(input)?;
        assert_eq!(9021, part2(&warehouse)?);
        Ok(())
    }

    #[test]
    fn large_gps_check() {
        let map = "####################
##[].......[].[][]##
##[]...........[].##
##[]........[][][]##
##[]......[]....[]##
##..##......[]....##
##..[]............##
##..@......[].[][]##
##......[][]..[]..##
####################"
            .split('\n')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();
        assert_eq!(calc_gps_sum(&map), 9021);
    }
}
