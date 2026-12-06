use algo::{Direction, Point2d};
use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};

fn main() -> ExitCode {
    launcher::run("Day 18: Many-Worlds Interpretation", parse, part1, part2)
}

type Int = isize;
type Maze = HashMap<Point, char>;
type Point = Point2d<Int>;

const TILE_OPEN: char = '.';
const TILE_WALL: char = '#';
const TILE_START: char = '@';

struct Vault {
    maze: Maze,
    start: Point,
}

fn parse(input: &str) -> Result<Vault> {
    let mut maze = HashMap::new();
    let mut start: Option<Point> = None;
    for (row, line) in input.lines().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let point = Point::new(col as Int, row as Int);
            let mut value = ch;
            if ch == TILE_START {
                start = Some(point);
                value = TILE_OPEN;
            };
            maze.insert(point, value);
        }
    }
    Ok(Vault {
        maze,
        start: start.ok_or("initial position not found")?,
    })
}

fn part1(vault: &Vault) -> Result<usize> {
    Ok(shortest_path_len(&vault.maze, &[vault.start]))
}

fn part2(vault: &Vault) -> Result<usize> {
    let start = vault.start;
    let adjacent = Direction::all()
        .iter()
        .map(|dir| start.moved_by(dir))
        .collect::<Vec<_>>();
    let start_points = [
        start.moved_by(&Direction::Up).moved_by(&Direction::Left),
        start.moved_by(&Direction::Up).moved_by(&Direction::Right),
        start.moved_by(&Direction::Down).moved_by(&Direction::Left),
        start.moved_by(&Direction::Down).moved_by(&Direction::Right),
    ];

    let is_valid_area = adjacent.iter().chain(start_points.iter()).all(|p| {
        let Some(ch) = vault.maze.get(p) else {
            return false;
        };
        *ch != TILE_WALL
    });
    if !is_valid_area {
        return Err("the area around the initial position is not open".into());
    }

    let mut maze = vault.maze.clone();
    adjacent.iter().for_each(|p| {
        maze.insert(*p, TILE_WALL);
    });

    Ok(shortest_path_len(&maze, &start_points))
}

type Keys = [bool; 26];
type PointData = (Point, usize);
type PointDataCollection = Vec<PointData>;
type MemoKey = (Point, Keys);
type Memo = HashMap<MemoKey, PointDataCollection>;

#[derive(Clone)]
struct StackElement {
    positions: Vec<Point>,
    keys: Keys,
    distance: usize,
}

impl StackElement {
    fn with_points(points: &[Point]) -> Self {
        Self {
            positions: points.to_owned(),
            keys: [false; 26],
            distance: 0,
        }
    }
}

fn shortest_path_len(map: &Maze, start: &[Point]) -> usize {
    let mut stack = vec![StackElement::with_points(start)];

    let mut min_distance = usize::MAX;
    let mut distances = HashMap::new();
    // no reason to insert initial position as it doesn't impact the search

    let mut memo = Memo::new();

    while !stack.is_empty() {
        let data = stack.last().unwrap().clone();

        let mut vault_points = Vec::new();
        let mut available_keys_count = 0;
        for memo_key in data.positions.iter().map(|p| (*p, data.keys)) {
            let available = memo
                .entry(memo_key)
                .or_insert_with(|| get_available_points(map, memo_key.0, &memo_key.1));
            available_keys_count += available.len();
            vault_points.push(available.clone());
        }

        let mut has_next = false;
        if available_keys_count == 0 {
            min_distance = min_distance.min(data.distance);
        } else {
            for (vault, points) in vault_points.iter().enumerate() {
                for (point, dist) in points.iter() {
                    let acc_distance = dist + data.distance;
                    if acc_distance >= min_distance {
                        continue;
                    }

                    let distance_key = (*point, data.keys);
                    let existing_distance = distances.get(&distance_key).unwrap_or(&usize::MAX);
                    if *existing_distance <= acc_distance {
                        continue;
                    }
                    distances.insert(distance_key, acc_distance);

                    let mut keys = data.keys;
                    let index = key_index(map, *point).expect("Missing value");
                    keys[index] = true;

                    let mut positions = data.positions.clone();
                    positions[vault] = *point;

                    let elem = StackElement {
                        positions,
                        keys,
                        distance: acc_distance,
                    };
                    stack.push(elem);
                    has_next = true;
                }
            }
        }
        if !has_next {
            stack.pop();
        }
    }

    min_distance
}

fn get_available_points(map: &Maze, start: Point, keys: &Keys) -> PointDataCollection {
    let mut result = PointDataCollection::new();
    let mut current = vec![start];
    let mut seen = HashSet::new();
    let mut step = 0;
    while !current.is_empty() {
        step += 1;
        let mut next = HashSet::new();
        for point in &current {
            seen.insert(*point);
            for dir in Direction::all() {
                let adjacent = point.moved_by(&dir);
                if seen.contains(&adjacent) {
                    continue;
                }
                let Some(ch) = map.get(&adjacent) else {
                    continue;
                };
                if *ch == TILE_WALL {
                    continue;
                }
                if is_key(ch) && !keys[char_to_index(*ch)] {
                    seen.insert(adjacent);
                    result.push((adjacent, step));
                    continue;
                }
                if is_door(ch) && !keys[char_to_index(ch.to_ascii_lowercase())] {
                    continue;
                }
                next.insert(adjacent);
            }
        }
        current = next.into_iter().collect::<Vec<_>>();
    }
    result
}

fn char_to_index(ch: char) -> usize {
    (ch as u8 - b'a') as usize
}

fn key_index(map: &Maze, position: Point) -> Option<usize> {
    let ch = map.get(&position)?;
    if !is_key(ch) {
        return None;
    }
    Some(char_to_index(*ch))
}

fn is_key(ch: &char) -> bool {
    ch.is_ascii_lowercase()
}

fn is_door(ch: &char) -> bool {
    ch.is_ascii_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        #[rustfmt::skip]
        let input = [
            "#########",
            "#b.A.@.a#",
            "#########",
        ];
        let vault = parse(&input.join("\n"))?;
        assert_eq!(part1(&vault)?, 8);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        #[rustfmt::skip]
        let input = [
            "########################",
            "#f.D.E.e.C.b.A.@.a.B.c.#",
            "######################.#",
            "#d.....................#",
            "########################",
        ];
        let vault = parse(&input.join("\n"))?;
        assert_eq!(part1(&vault)?, 86);
        Ok(())
    }

    #[test]
    fn case_3() -> Result<()> {
        #[rustfmt::skip]
        let input = [
            "########################",
            "#...............b.C.D.f#",
            "#.######################",
            "#.....@.a.B.c.d.A.e.F.g#",
            "########################",
        ];
        let vault = parse(&input.join("\n"))?;
        assert_eq!(part1(&vault)?, 132);
        Ok(())
    }

    #[test]
    fn case_4() -> Result<()> {
        #[rustfmt::skip]
        let input = [
            "#################",
            "#i.G..c...e..H.p#",
            "########.########",
            "#j.A..b...f..D.o#",
            "########@########",
            "#k.E..a...g..B.n#",
            "########.########",
            "#l.F..d...h..C.m#",
            "#################",
        ];
        let vault = parse(&input.join("\n"))?;
        assert_eq!(part1(&vault)?, 136);
        Ok(())
    }

    #[test]
    fn case_pt2_1() -> Result<()> {
        #[rustfmt::skip]
        let input = [
            "#######",
            "#a.#Cd#",
            "##...##",
            "##.@.##",
            "##...##",
            "#cB#Ab#",
            "#######",
        ];
        let vault = parse(&input.join("\n"))?;
        assert_eq!(part2(&vault)?, 8);
        Ok(())
    }
}
