use algo::{Direction, Point2d};
use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet, VecDeque};

fn main() -> ExitCode {
    launcher::run("Day 12: Hill Climbing Algorithm", parse, part1, part2)
}

type Int = isize;
type Point = Point2d<Int>;

type Map = HashMap<Point, char>;

struct Heightmap {
    map: Map,
    start: Point,
    end: Point,
}

fn parse(input: &str) -> Result<Heightmap> {
    let mut map = input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars()
                .enumerate()
                .map(|(col, ch)| (Point::new(col as Int, row as Int), ch))
                .collect::<Vec<_>>()
        })
        .collect::<Map>();
    if let Some(ch) = map.values().find(|ch| !ch.is_ascii()) {
        return Err(format!("unknown height `{ch}`").into());
    }

    let find_point = |map: &Map, ch: char| -> Option<Point> {
        map.iter().find(|(_, v)| **v == ch).map(|(k, _)| k).cloned()
    };

    let start = find_point(&map, 'S').ok_or("starting point not found")?;
    map.insert(start, 'a');

    let end = find_point(&map, 'E').ok_or("end point not found")?;
    map.insert(end, 'z');

    Ok(Heightmap { map, start, end })
}

fn part1(heightmap: &Heightmap) -> Result<usize> {
    bfs(
        &heightmap.map,
        heightmap.start,
        can_move_forward,
        |_map, p| p == heightmap.end,
    )
    .ok_or("no path to the end point".into())
}

fn part2(heightmap: &Heightmap) -> Result<usize> {
    bfs(
        &heightmap.map,
        heightmap.end,
        can_move_backward,
        |map, p| map.get(&p) == Some(&'a'),
    )
    .ok_or("no path from the lowest elevation".into())
}

fn bfs(
    map: &Map,
    start: Point,
    can_move: impl Fn(char, char) -> bool,
    is_target: impl Fn(&Map, Point) -> bool,
) -> Option<usize> {
    struct Elem {
        point: Point,
        length: usize,
    }

    let mut dequeue = VecDeque::new();
    dequeue.push_front(Elem {
        point: start,
        length: 0,
    });

    let mut seen = HashSet::<Point>::new();

    while let Some(elem) = dequeue.pop_back() {
        if !seen.insert(elem.point) {
            continue;
        }

        let Some(value) = map.get(&elem.point) else {
            unreachable!()
        };

        if is_target(map, elem.point) {
            return Some(elem.length);
        }

        for dir in Direction::all() {
            let next_point = elem.point.moved_by(&dir);
            if seen.contains(&next_point) {
                continue;
            }
            let Some(next_value) = map.get(&next_point) else {
                continue;
            };

            if can_move(*value, *next_value) {
                dequeue.push_front(Elem {
                    point: next_point,
                    length: 1 + elem.length,
                });
            }
        }
    }
    None
}

fn can_move_forward(current: char, next: char) -> bool {
    (0..=current as u8 + 1).contains(&(next as u8))
}

fn can_move_backward(current: char, next: char) -> bool {
    can_move_forward(next, current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 31);
        Ok(())
    }

    fn example() -> Result<Heightmap> {
        let input = ["Sabqponm", "abcryxxl", "accszExk", "acctuvwj", "abdefghi"];
        parse(&input.join("\n"))
    }
}
