use algo::Point2d;
use launcher::{ExitCode, Result};

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};

fn main() -> ExitCode {
    launcher::run("Day 10: Pipe Maze", parse, part1, part2)
}

#[derive(Debug, Eq, Hash, PartialEq, Clone, Copy)]
enum Pipe {
    NorthSouth, // | is a vertical pipe connecting north and south
    EastWest,   // - is a horizontal pipe connecting east and west
    NorthEast,  // L is a 90-degree bend connecting north and east
    NorthWest,  // J is a 90-degree bend connecting north and west
    SouthWest,  // 7 is a 90-degree bend connecting south and west
    SouthEast,  // F is a 90-degree bend connecting south and east
    Ground,
}

impl TryFrom<char> for Pipe {
    type Error = launcher::Error;

    fn try_from(value: char) -> Result<Self> {
        use Pipe::*;
        match value {
            '|' => Ok(NorthSouth),
            '-' => Ok(EastWest),
            'L' => Ok(NorthEast),
            'J' => Ok(NorthWest),
            '7' => Ok(SouthWest),
            'F' => Ok(SouthEast),
            '.' => Ok(Ground),
            _ => Err(format!("unknown pipe type `{value}`").into()),
        }
    }
}

type Int = i32;
type Position = Point2d<Int>;

type Maze = HashMap<Position, Pipe>;

struct Sketch {
    maze: RefCell<Maze>,
    start: Position,
    rows: Int,
    cols: Int,
}

fn parse(input: &str) -> Result<Sketch> {
    let lines = input.lines().collect::<Vec<_>>();
    if lines.iter().any(|line| line.len() != lines[0].len()) {
        return Err("lines of different length".into());
    }
    let mut start: Option<Position> = None;
    let mut maze: Maze = HashMap::new();
    for (r, line) in lines.iter().enumerate() {
        for (c, ch) in line.chars().enumerate() {
            let pos = Position::new(c as Int, r as Int);
            if ch == 'S' {
                start = Some(pos);
            } else {
                let val = Pipe::try_from(ch)?;
                maze.insert(pos, val);
            }
        }
    }
    let Some(start) = start else {
        return Err("start position should be present".into());
    };
    let Some(start_value) = calc_start_value(&maze, start) else {
        return Err("failed to calculate start value".into());
    };
    maze.insert(start, start_value);
    Ok(Sketch {
        maze: RefCell::new(maze),
        start,
        rows: lines.len() as Int,
        cols: lines[0].len() as Int,
    })
}

fn calc_start_value(maze: &Maze, start: Position) -> Option<Pipe> {
    let up = maze.get(&start.up());
    let down = maze.get(&start.down());
    let left = maze.get(&start.left());
    let right = maze.get(&start.right());

    use Pipe::*;
    let allowed_up = HashSet::from([SouthWest, NorthSouth, SouthEast]);
    let allowed_down = HashSet::from([NorthWest, NorthSouth, NorthEast]);
    let allowed_left = HashSet::from([EastWest, NorthEast, SouthEast]);
    let allowed_right = HashSet::from([EastWest, SouthWest, NorthWest]);

    if let (Some(up), Some(down)) = (up, down)
        && allowed_up.contains(up)
        && allowed_down.contains(down)
    {
        return Some(NorthSouth);
    }
    if let (Some(left), Some(right)) = (left, right)
        && allowed_left.contains(left)
        && allowed_right.contains(right)
    {
        return Some(EastWest);
    }

    if let (Some(up), Some(left)) = (up, left)
        && allowed_left.contains(left)
        && allowed_up.contains(up)
    {
        return Some(NorthWest);
    }

    if let (Some(down), Some(left)) = (down, left)
        && allowed_left.contains(left)
        && allowed_down.contains(down)
    {
        return Some(SouthWest);
    }
    if let (Some(up), Some(right)) = (up, right)
        && allowed_up.contains(up)
        && allowed_right.contains(right)
    {
        return Some(NorthEast);
    }
    if let (Some(down), Some(right)) = (down, right)
        && allowed_down.contains(down)
        && allowed_right.contains(right)
    {
        return Some(SouthEast);
    }
    None
}

fn find_loop(sketch: &Sketch) -> Result<HashSet<Position>> {
    let mut seen = HashSet::new();
    let mut deque: VecDeque<Position> = VecDeque::from([sketch.start]);
    while !deque.is_empty() {
        let pos = deque.pop_front().expect("Deque shouldn't be empty");
        let value = {
            let maze = sketch.maze.borrow();
            let Some(val) = maze.get(&pos) else {
                return Err("a pipe of the loop leads out of the sketch".into());
            };
            *val
        };
        use Pipe::*;
        let adjacent = match value {
            NorthSouth => [pos.up(), pos.down()],
            EastWest => [pos.left(), pos.right()],
            NorthEast => [pos.up(), pos.right()],
            NorthWest => [pos.up(), pos.left()],
            SouthWest => [pos.down(), pos.left()],
            SouthEast => [pos.down(), pos.right()],
            Ground => return Err("a pipe of the loop leads to the ground".into()),
        };
        adjacent.iter().for_each(|p| {
            if !seen.contains(p) {
                seen.insert(*p);
                deque.push_back(*p)
            }
        });
    }
    Ok(seen)
}

fn part1(sketch: &Sketch) -> Result<usize> {
    let path = find_loop(sketch)?;
    Ok(path.len() / 2)
}

fn part2(sketch: &Sketch) -> Result<Int> {
    let path = find_loop(sketch)?;
    // simplify maze
    {
        let mut maze = sketch.maze.borrow_mut();
        for row in 0..sketch.rows {
            for col in 0..sketch.cols {
                let pos = Position::new(col, row);
                if !path.contains(&pos) {
                    maze.insert(pos, Pipe::Ground);
                }
            }
        }
    }
    let maze = sketch.maze.borrow();
    let mut outside: HashSet<Position> = HashSet::new();
    for row in 0..sketch.rows {
        let mut is_within = false;
        let mut edge_start = EdgeStart::Nope;
        for col in 0..sketch.cols {
            let pos = Position::new(col, row);
            let item = *maze.get(&pos).expect("Expected item (3)");
            match item {
                Pipe::NorthSouth => {
                    // |
                    expect_loop(edge_start == EdgeStart::Nope)?;
                    is_within = !is_within;
                }
                Pipe::EastWest => {
                    // -
                    expect_loop(edge_start != EdgeStart::Nope)?;
                }
                Pipe::NorthEast => {
                    // L
                    expect_loop(edge_start == EdgeStart::Nope)?;
                    edge_start = EdgeStart::North;
                }
                Pipe::SouthEast => {
                    // F
                    expect_loop(edge_start == EdgeStart::Nope)?;
                    edge_start = EdgeStart::South;
                }
                Pipe::NorthWest => {
                    // J
                    expect_loop(edge_start != EdgeStart::Nope)?;
                    if edge_start == EdgeStart::South {
                        is_within = !is_within;
                    }
                    edge_start = EdgeStart::Nope;
                }
                Pipe::SouthWest => {
                    // 7
                    expect_loop(edge_start != EdgeStart::Nope)?;
                    if edge_start == EdgeStart::North {
                        is_within = !is_within;
                    }
                    edge_start = EdgeStart::Nope;
                }
                Pipe::Ground => {
                    if !is_within {
                        outside.insert(pos);
                    }
                }
            }
        }
    }
    let result = sketch.rows * sketch.cols - outside.len() as Int - path.len() as Int;
    Ok(result)
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
enum EdgeStart {
    North,
    South,
    Nope,
}

/// Fails when a tile of the loop does not continue the tiles before it in the row.
fn expect_loop(continues: bool) -> Result<()> {
    if continues {
        Ok(())
    } else {
        Err("the pipes do not form a loop".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1_1() -> Result<()> {
        #[rustfmt::skip]
        let inp = [
            ".....",
            ".S-7.",
            ".|.|.",
            ".L-J.",
            ".....",
        ];
        let sketch = parse(&inp.join("\n"))?;
        assert_eq!(part1(&sketch)?, 4);
        Ok(())
    }

    #[test]
    fn ex2_1() -> Result<()> {
        #[rustfmt::skip]
        let inp = [
            "...........",
            ".S-------7.",
            ".|F-----7|.",
            ".||.....||.",
            ".||.....||.",
            ".|L-7.F-J|.",
            ".|..|.|..|.",
            ".L--J.L--J.",
            "...........",
        ];
        let sketch = parse(&inp.join("\n"))?;
        assert_eq!(part2(&sketch)?, 4);
        Ok(())
    }

    #[test]
    fn ex2_2() -> Result<()> {
        #[rustfmt::skip]
        let inp = [
            "FF7FSF7F7F7F7F7F---7",
            "L|LJ||||||||||||F--J",
            "FL-7LJLJ||||||LJL-77",
            "F--JF--7||LJLJ7F7FJ-",
            "L---JF-JLJ.||-FJLJJ7",
            "|F|F-JF---7F7-L7L|7|",
            "|FFJF7L7F-JF7|JL---7",
            "7-L-JL7||F7|L7F-7F7|",
            "L.L7LFJ|||||FJL7||LJ",
            "L7JLJL-JLJLJL--JLJ.L",
        ];
        let sketch = parse(&inp.join("\n"))?;
        assert_eq!(part2(&sketch)?, 10);
        Ok(())
    }
}
