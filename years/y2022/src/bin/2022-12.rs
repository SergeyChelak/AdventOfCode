use algo::search::bfs;
use algo::{Grid, Point2d};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 12: Hill Climbing Algorithm", parse, part1, part2)
}

type Int = isize;
type Point = Point2d<Int>;

type Map = Grid<char, Int>;

struct Heightmap {
    map: Map,
    start: Point,
    end: Point,
}

fn parse(input: &str) -> Result<Heightmap> {
    let mut map: Map = input.parse()?;
    if let Some(ch) = map.cells().find(|ch| !ch.is_ascii()) {
        return Err(format!("unknown height `{ch}`").into());
    }

    let find_point = |map: &Map, ch: char| map.position(|cell| *cell == ch);

    let start = find_point(&map, 'S').ok_or("starting point not found")?;
    map[start] = 'a';

    let end = find_point(&map, 'E').ok_or("end point not found")?;
    map[end] = 'z';

    Ok(Heightmap { map, start, end })
}

fn part1(heightmap: &Heightmap) -> Result<usize> {
    let map = &heightmap.map;
    bfs(
        heightmap.start,
        |&point| moves(map, point, can_move_forward),
        |&point| point == heightmap.end,
    )
    .ok_or("no path to the end point".into())
}

fn part2(heightmap: &Heightmap) -> Result<usize> {
    let map = &heightmap.map;
    bfs(
        heightmap.end,
        |&point| moves(map, point, can_move_backward),
        |&point| map[point] == 'a',
    )
    .ok_or("no path from the lowest elevation".into())
}

fn moves(map: &Map, from: Point, can_move: fn(char, char) -> bool) -> impl Iterator<Item = Point> {
    map.neighbors(from)
        .filter(move |(_, height)| can_move(map[from], **height))
        .map(|(next, _)| next)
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
