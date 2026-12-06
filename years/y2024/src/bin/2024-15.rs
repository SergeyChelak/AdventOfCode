use algo::{Direction, Grid, Point2d};
use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 15: Warehouse Woes", parse, part1, part2)
}

type Position = Point2d<usize>;
type Map = Grid<char, usize>;

const ROBOT: char = '@';
const WALL: char = '#';
const EMPTY: char = '.';
const BOX: char = 'O';

const BOX_L: char = '[';
const BOX_R: char = ']';

struct Warehouse {
    map: Map,
    path: Vec<Direction>,
}

fn parse(input: &str) -> Result<Warehouse> {
    let (map, path) = input
        .split_once("\n\n")
        .ok_or("no empty line between the map and the path")?;
    let map: Map = map.parse()?;
    check_map(&map)?;
    let path = path
        .split('\n')
        .map(|s| s.trim())
        .flat_map(|s| s.chars())
        .map(|ch| {
            Direction::from_arrow(ch)
                .ok_or_else(|| format!("unexpected path character `{ch}`").into())
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Warehouse { map, path })
}

/// What the moves rely on: known tiles, one robot.
fn check_map(map: &Map) -> Result<()> {
    let mut tiles = map.cells();
    if let Some(ch) = tiles.find(|ch| ![ROBOT, WALL, EMPTY, BOX].contains(ch)) {
        return Err(format!("unexpected map character `{ch}`").into());
    }
    if map.cells().filter(|ch| **ch == ROBOT).count() != 1 {
        return Err("one robot is expected on the map".into());
    }
    Ok(())
}

fn part1(warehouse: &Warehouse) -> Result<usize> {
    let mut map = warehouse.map.clone();
    let mut pos = get_robot_position(&map).expect("robot position not found");
    map[pos] = EMPTY;
    for dir in &warehouse.path {
        simple_move(&mut map, &mut pos, *dir);
    }
    Ok(calc_gps_sum(&map))
}

fn part2(warehouse: &Warehouse) -> Result<usize> {
    let mut map = expand_map(&warehouse.map)?;
    let mut pos = get_robot_position(&map).expect("robot position not found");
    for dir in &warehouse.path {
        wide_move(&mut map, &mut pos, *dir);
    }
    Ok(calc_gps_sum(&map))
}

fn expand_map(map: &Map) -> Result<Map> {
    let rows = map.rows().map(|row| {
        row.iter().flat_map(|elem| match *elem {
            EMPTY => [EMPTY, EMPTY],
            BOX => [BOX_L, BOX_R],
            ROBOT => [ROBOT, EMPTY],
            WALL => [WALL, WALL],
            _ => unreachable!("failed to expand the map"),
        })
    });
    Ok(Grid::from_rows(rows)?)
}

fn get_robot_position(map: &Map) -> Option<Position> {
    map.position(|elem| *elem == ROBOT)
}

fn simple_move(map: &mut Map, pos: &mut Position, direction: Direction) {
    let mut current = *pos;
    let mut box_position: Option<Position> = None;
    loop {
        let Some((next, elem)) = map.neighbor(current, direction) else {
            return;
        };
        current = next;
        match *elem {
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
    map[*pos] = EMPTY;
    if let Some(bp) = box_position {
        *pos = bp;
        map[current] = BOX;
    } else {
        *pos = current;
    }
    map[*pos] = EMPTY;
}

fn wide_move(map: &mut Map, robot_position: &mut Position, direction: Direction) {
    let mut layers = vec![vec![*robot_position]];
    loop {
        let Some(layer) = layers.last() else {
            unreachable!("????")
        };
        let mut cells = Vec::new();
        for pos in layer {
            let Some((next, elem)) = map.neighbor(*pos, direction) else {
                return;
            };
            match *elem {
                WALL => return,
                BOX => panic!("Only wide boxes are expected"),
                BOX_L => {
                    cells.push(next);
                    if direction.is_vertical() {
                        cells.push(next.step(Direction::Right));
                    }
                }
                BOX_R => {
                    cells.push(next);
                    if direction.is_vertical() {
                        cells.push(next.step(Direction::Left));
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
            let val = map[*p];
            store.insert(*p, val);
        }
        store
    };

    while let Some(layer) = layers.pop() {
        for p in layer {
            let val = preserved_values.get(&p).expect("Preserved value not found");
            let next = p.step(direction);
            map[next] = *val;
            map[p] = EMPTY;
        }
    }
    *robot_position = robot_position.step(direction);
}

fn calc_gps_sum(map: &Map) -> usize {
    let mut total = 0;
    for (Position { x: c, y: r }, elem) in map.iter() {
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
    fn large_gps_check() -> Result<()> {
        let map: Map = "####################
##[].......[].[][]##
##[]...........[].##
##[]........[][][]##
##[]......[]....[]##
##..##......[]....##
##..[]............##
##..@......[].[][]##
##......[][]..[]..##
####################"
            .parse()?;
        assert_eq!(calc_gps_sum(&map), 9021);
        Ok(())
    }
}
