use algo::{Direction, Point2d};
use launcher::{ExitCode, Result};

use std::collections::{HashMap, HashSet};

fn main() -> ExitCode {
    launcher::run("Day 23: A Long Walk", parse, part1, part2)
}

type Position = Point2d<usize>;

const MAP_PATH: char = '.';
const MAP_FOREST: char = '#';
const MAP_SLOPE_UP: char = '^';
const MAP_SLOPE_DOWN: char = 'v';
const MAP_SLOPE_LEFT: char = '<';
const MAP_SLOPE_RIGHT: char = '>';

type DirectionProvider = dyn Fn(char) -> Vec<Direction>;
type Graph = HashMap<Position, Vec<(Position, usize)>>;

fn parse(input: &str) -> Result<Vec<Vec<char>>> {
    let maze = input
        .lines()
        .map(|s| s.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let cols = maze.first().ok_or("empty maze")?.len();
    if maze.iter().any(|row| row.len() != cols) {
        return Err("lines of different length".into());
    }
    Ok(maze)
}

fn path_position(maze: &[Vec<char>], row: usize) -> Option<Position> {
    let col = maze[row].iter().position(|x| *x == MAP_PATH)?;
    Some(Position::new(col, row))
}

fn position_start(maze: &[Vec<char>]) -> Result<Position> {
    path_position(maze, 0).ok_or("start position not found".into())
}

fn position_end(maze: &[Vec<char>]) -> Result<Position> {
    let row = maze.len() - 1;
    path_position(maze, row).ok_or("end position not found".into())
}

fn find_longest_path(maze: &[Vec<char>], provider: &DirectionProvider) -> Result<usize> {
    let branch_points = branch_points(maze, provider)?;
    // downsize complexity
    let mut graph = Graph::new();
    for point in &branch_points {
        let mut stack = vec![(*point, 0)];
        let mut seen = HashSet::from([*point]);
        while let Some((other, steps)) = stack.pop() {
            if steps != 0 && branch_points.contains(&other) {
                let entry = graph.entry(*point).or_default();
                entry.push((other, steps));
                continue;
            }
            for next in adjacent(maze, other, provider) {
                if seen.contains(&next) {
                    continue;
                }
                seen.insert(next);
                stack.push((next, 1 + steps));
            }
        }
    }
    bfs(
        &graph,
        position_end(maze)?,
        position_start(maze)?,
        &mut HashSet::new(),
    )
    .ok_or("no path from the start to the end".into())
}

fn branch_points(maze: &[Vec<char>], provider: &DirectionProvider) -> Result<Vec<Position>> {
    let mut result = vec![position_start(maze)?, position_end(maze)?];
    for (r, row) in maze.iter().enumerate() {
        for (c, _) in row.iter().enumerate() {
            let pos = Position::new(c, r);
            let adj = adjacent(maze, pos, provider);
            if adj.len() > 2 {
                result.push(pos);
            }
        }
    }
    Ok(result)
}

fn adjacent(maze: &[Vec<char>], pos: Position, provider: &DirectionProvider) -> Vec<Position> {
    let rows = maze.len();
    let cols = maze[rows - 1].len();
    let possible = Direction::all()
        .iter()
        .filter_map(|dir| {
            let p = pos.safe_moved_by(dir)?;
            Some((*dir, p))
        })
        .filter(|(_, p)| p.x < cols && p.y < rows)
        .collect::<HashMap<_, _>>();
    provider(maze[pos.y][pos.x])
        .iter()
        .filter_map(|dir| possible.get(dir))
        .filter(|Position { y: r, x: c }| maze[*r][*c] != MAP_FOREST)
        .copied()
        .collect::<Vec<_>>()
}

fn part1(maze: &[Vec<char>]) -> Result<usize> {
    let provider = |ch: char| -> Vec<Direction> {
        match ch {
            MAP_PATH => vec![
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right,
            ],
            MAP_SLOPE_UP => vec![Direction::Up],
            MAP_SLOPE_DOWN => vec![Direction::Down],
            MAP_SLOPE_LEFT => vec![Direction::Left],
            MAP_SLOPE_RIGHT => vec![Direction::Right],
            _ => vec![],
        }
    };
    find_longest_path(maze, &provider)
}

fn part2(maze: &[Vec<char>]) -> Result<usize> {
    let provider = |ch: char| -> Vec<Direction> {
        match ch {
            MAP_FOREST => vec![],
            _ => vec![
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right,
            ],
        }
    };
    find_longest_path(maze, &provider)
}

fn bfs(
    graph: &Graph,
    target: Position,
    pos: Position,
    seen: &mut HashSet<Position>,
) -> Option<usize> {
    if pos == target {
        return Some(0);
    }
    let linked = graph.get(&pos)?;
    let mut res = None;
    seen.insert(pos);
    for (next, steps) in linked {
        if seen.contains(next) {
            continue;
        }
        if let Some(val) = bfs(graph, target, *next, seen) {
            let val = steps + val;
            res = Some(res.unwrap_or(0).max(val));
        }
    }
    seen.remove(&pos);
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 94);
        Ok(())
    }

    #[test]
    fn ex2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 154);
        Ok(())
    }

    fn example() -> Result<Vec<Vec<char>>> {
        let input = [
            "#.#####################",
            "#.......#########...###",
            "#######.#########.#.###",
            "###.....#.>.>.###.#.###",
            "###v#####.#v#.###.#.###",
            "###.>...#.#.#.....#...#",
            "###v###.#.#.#########.#",
            "###...#.#.#.......#...#",
            "#####.#.#.#######.#.###",
            "#.....#.#.#.......#...#",
            "#.#####.#.#.#########v#",
            "#.#...#...#...###...>.#",
            "#.#.#v#######v###.###v#",
            "#...#.>.#...>.>.#.###.#",
            "#####v#.#.###v#.#.###.#",
            "#.....#...#...#.#.#...#",
            "#.#########.###.#.#.###",
            "#...###...#...#...#.###",
            "###.###.#.###v#####v###",
            "#...#...#.#.>.>.#.>.###",
            "#.###.###.#.###.#.#v###",
            "#.....###...###...#...#",
            "#####################.#",
        ];
        parse(&input.join("\n"))
    }
}
