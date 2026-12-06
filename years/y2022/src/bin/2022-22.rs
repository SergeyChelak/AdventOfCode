use algo::{Direction, Point2d};
use launcher::{ExitCode, Result};

use std::collections::HashMap;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 22: Monkey Map", parse, part1, part2)
}

type Int = i32;
type Point = Point2d<Int>;
type Map = HashMap<Point, char>;

enum RouteElement {
    Move(usize),
    Left,
    Right,
}
type Route = Vec<RouteElement>;
type MapRange = HashMap<Int, (Int, Int)>;

struct MapData {
    map: Map,
    col_range: MapRange,
    row_range: MapRange,
    start: Point,
}

const WALL: char = '#';
const TILE: char = '.';

struct Notes {
    map_data: MapData,
    route: Route,
}

fn parse(data: &str) -> Result<Notes> {
    let (map, route) = data
        .split_once("\n\n")
        .ok_or("no empty line between the map and the route")?;
    let map_data = map.parse()?;
    let route = parse_route(route)?;
    Ok(Notes { map_data, route })
}

fn part1(notes: &Notes) -> Result<Int> {
    simulate_movement(&notes.map_data, &notes.route, |point, dir| {
        let data = &notes.map_data;
        let mut next = point.moved_by(dir);
        if !data.map.contains_key(&next) {
            let (min_x, max_x) = data.col_range.get(&point.y).expect("x range is missing");
            let (min_y, max_y) = data.row_range.get(&point.x).expect("y range is missing");
            match dir {
                Direction::Up => next.y = *max_y,
                Direction::Down => next.y = *min_y,
                Direction::Left => next.x = *max_x,
                Direction::Right => next.x = *min_x,
            }
        }
        (next, *dir)
    })
}

fn part2(notes: &Notes) -> Result<Int> {
    simulate_movement(&notes.map_data, &notes.route, |point, dir| {
        let mut next = point.moved_by(dir);
        let mut next_dir = *dir;

        if !notes.map_data.map.contains_key(&next) {
            let x = point.x;
            let y = point.y;
            match dir {
                Direction::Right => {
                    if y < 50 {
                        // Face 2 -> Face 5 (Upside down)
                        next = Point::new(99, 149 - y);
                        next_dir = Direction::Left;
                    } else if y < 100 {
                        // Face 3 -> Face 2
                        next = Point::new(100 + (y - 50), 49);
                        next_dir = Direction::Up;
                    } else if y < 150 {
                        // Face 5 -> Face 2 (Upside down)
                        next = Point::new(149, 149 - y);
                        next_dir = Direction::Left;
                    } else {
                        // Face 6 -> Face 5
                        next = Point::new(50 + (y - 150), 149);
                        next_dir = Direction::Up;
                    }
                }
                Direction::Left => {
                    if y < 50 {
                        // Face 1 -> Face 4 (Upside down)
                        next = Point::new(0, 149 - y);
                        next_dir = Direction::Right;
                    } else if y < 100 {
                        // Face 3 -> Face 4
                        next = Point::new(y - 50, 100);
                        next_dir = Direction::Down;
                    } else if y < 150 {
                        // Face 4 -> Face 1 (Upside down)
                        next = Point::new(50, 149 - y);
                        next_dir = Direction::Right;
                    } else {
                        // Face 6 -> Face 1
                        next = Point::new(50 + (y - 150), 0);
                        next_dir = Direction::Down;
                    }
                }
                Direction::Up => {
                    if x < 50 {
                        // Face 4 -> Face 3
                        next = Point::new(50, 50 + x);
                        next_dir = Direction::Right;
                    } else if x < 100 {
                        // Face 1 -> Face 6
                        next = Point::new(0, 150 + (x - 50));
                        next_dir = Direction::Right;
                    } else {
                        // Face 2 -> Face 6
                        next = Point::new(x - 100, 199);
                        next_dir = Direction::Up;
                    }
                }
                Direction::Down => {
                    if x < 50 {
                        // Face 6 -> Face 2
                        next = Point::new(100 + x, 0);
                        next_dir = Direction::Down;
                    } else if x < 100 {
                        // Face 5 -> Face 6
                        next = Point::new(49, 150 + (x - 50));
                        next_dir = Direction::Left;
                    } else {
                        // Face 2 -> Face 3
                        next = Point::new(99, 50 + (x - 100));
                        next_dir = Direction::Left;
                    }
                }
            }
        }
        (next, next_dir)
    })
}

fn simulate_movement(
    data: &MapData,
    route: &Route,
    movement: impl Fn(&Point, &Direction) -> (Point, Direction),
) -> Result<Int> {
    let mut point = data.start;
    let mut dir = Direction::Right;

    for elem in route {
        match elem {
            RouteElement::Left => dir = dir.turn_left(),
            RouteElement::Right => dir = dir.turn_right(),
            RouteElement::Move(times) => {
                for _ in 0..*times {
                    let (next, next_dir) = movement(&point, &dir);
                    if !data.map.contains_key(&next) {
                        let Point { x, y } = next;
                        return Err(format!("the step to {x},{y} leads outside the map").into());
                    }
                    if Some(&WALL) == data.map.get(&next) {
                        break;
                    }
                    point = next;
                    dir = next_dir;
                }
            }
        }
    }
    Ok(password(&point, &dir))
}

fn password(point: &Point, dir: &Direction) -> Int {
    let dir_val = match dir {
        Direction::Right => 0,
        Direction::Down => 1,
        Direction::Left => 2,
        Direction::Up => 3,
    };
    (1 + point.y) * 1000 + (1 + point.x) * 4 + dir_val
}

impl FromStr for MapData {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let mut start: Option<Point> = None;
        let mut map = Map::new();
        let mut col_range = MapRange::new();
        let mut row_range = MapRange::new();
        let allowed = [WALL, TILE];
        for (row, s) in value.split("\n").enumerate() {
            for (col, ch) in s.chars().enumerate() {
                if !allowed.contains(&ch) {
                    continue;
                }

                let point = Point::new(col as Int, row as Int);
                if ch == TILE && start.is_none() {
                    start = Some(point)
                }
                map.insert(point, ch);

                {
                    let entry = col_range.entry(point.y).or_insert((point.x, point.x));
                    entry.0 = entry.0.min(point.x);
                    entry.1 = entry.1.max(point.x);
                }

                {
                    let entry = row_range.entry(point.x).or_insert((point.y, point.y));
                    entry.0 = entry.0.min(point.y);
                    entry.1 = entry.1.max(point.y);
                }
            }
        }
        Ok(Self {
            map,
            col_range,
            row_range,
            start: start.ok_or("no open tile on the map")?,
        })
    }
}

fn parse_route(input: &str) -> Result<Route> {
    let mut output = Vec::new();
    let mut acc = String::new();

    let mut iter = input.trim().chars().peekable();

    while let Some(ch) = iter.next() {
        if ch == 'L' {
            output.push(RouteElement::Left);
            continue;
        }
        if ch == 'R' {
            output.push(RouteElement::Right);
            continue;
        }

        if !ch.is_ascii_digit() {
            return Err(format!("unknown route element `{ch}`").into());
        }
        acc.push(ch);

        if iter.peek().map(|x| x.is_ascii_digit()).unwrap_or(false) {
            continue;
        }
        let value = acc
            .parse::<usize>()
            .map_err(|_| format!("unknown number of steps `{acc}`"))?;
        acc.clear();
        output.push(RouteElement::Move(value));
    }

    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 6032);
        Ok(())
    }

    fn example() -> Result<Notes> {
        let input = "        ...#
        .#..
        #...
        ....
...#.......#
........#...
..#....#....
..........#.
        ...#....
        .....#..
        .#......
        ......#.

10R5L5R10L4R5L5
";
        parse(input)
    }
}
