use algo::Point2d;
use launcher::{ExitCode, Result};

use std::collections::HashSet;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 14: Restroom Redoubt", parse, part1, part2)
}

type Int = isize;
type Point = Point2d<Int>;

#[derive(Debug, Clone, Copy)]
struct Robot {
    position: Point,
    velocity: Point,
}

impl FromStr for Robot {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown robot `{value}`");
        let (p, v) = value.split_once(' ').ok_or_else(unknown)?;
        let parse_point = |s: &str| -> Result<Point> {
            let (_, data) = s.split_once('=').ok_or_else(unknown)?;
            let (x, y) = data.split_once(',').ok_or_else(unknown)?;
            let x = x.parse::<Int>().map_err(|_| unknown())?;
            let y = y.parse::<Int>().map_err(|_| unknown())?;
            Ok(Point::new(x, y))
        };
        Ok(Self {
            position: parse_point(p)?,
            velocity: parse_point(v)?,
        })
    }
}

/// The space the robots move in.
struct Space {
    robots: Vec<Robot>,
    rows: Int,
    cols: Int,
}

fn parse(input: &str) -> Result<Space> {
    parse_space(input, 103, 101)
}

fn parse_space(input: &str, rows: Int, cols: Int) -> Result<Space> {
    let robots = input.lines().map(str::parse).collect::<Result<Vec<_>>>()?;
    Ok(Space { robots, rows, cols })
}

fn part1(space: &Space) -> Result<usize> {
    let mut robots = space.robots.clone();
    for _ in 0..100 {
        simulate(&mut robots, space.rows, space.cols);
    }
    Ok(safety_factor(&robots, space.rows, space.cols))
}

fn part2(space: &Space) -> Result<usize> {
    let mut robots = space.robots.clone();
    let mut seconds = 0;
    let len = robots.len();
    loop {
        seconds += 1;
        simulate(&mut robots, space.rows, space.cols);
        let set = robots.iter().map(|r| r.position).collect::<HashSet<_>>();
        if set.len() == len {
            break;
        }
    }
    Ok(seconds)
}

fn simulate(robots: &mut [Robot], rows: Int, cols: Int) {
    assert!(rows > 0 && cols > 0);
    robots.iter_mut().for_each(|r| {
        let x = (r.position.x + cols + r.velocity.x) % cols;
        let y = (r.position.y + rows + r.velocity.y) % rows;
        r.position = Point::new(x, y);
    });
}

fn safety_factor(robots: &[Robot], rows: Int, cols: Int) -> usize {
    let quadrants = {
        let q1 = (0..cols / 2, 0..rows / 2);
        let q4 = (0..cols / 2, rows / 2 + 1..rows);
        let q3 = (cols / 2 + 1..cols, 0..rows / 2);
        let q2 = (cols / 2 + 1..cols, rows / 2 + 1..rows);
        [q1, q2, q3, q4]
    };
    let mut count = [0usize; 4];
    for robot in robots {
        let p = robot.position;
        for (i, q) in quadrants.iter().enumerate() {
            if q.0.contains(&p.x) && q.1.contains(&p.y) {
                count[i] += 1;
            }
        }
    }
    count[0] * count[1] * count[2] * count[3]
}

// fn dump(robots: &[Robot], rows: Int, cols: Int) {
//     let set = robots.iter().map(|r| r.position).collect::<HashSet<_>>();
//     for row in 0..rows {
//         for col in 0..cols {
//             let point = Point::new(col, row);
//             if set.contains(&point) {
//                 print!("*")
//             } else {
//                 print!(" ")
//             }
//         }
//         println!()
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_test() -> Result<()> {
        let robot = "p=0,4 v=3,-3".parse::<Robot>()?;
        assert_eq!(0, robot.position.x);
        assert_eq!(4, robot.position.y);
        assert_eq!(3, robot.velocity.x);
        assert_eq!(-3, robot.velocity.y);
        Ok(())
    }

    #[test]
    fn case_1() -> Result<()> {
        let space = example()?;
        assert_eq!(12, part1(&space)?);
        Ok(())
    }

    fn example() -> Result<Space> {
        let lines = [
            "p=0,4 v=3,-3",
            "p=6,3 v=-1,-3",
            "p=10,3 v=-1,2",
            "p=2,0 v=2,-1",
            "p=0,0 v=1,3",
            "p=3,0 v=-2,-2",
            "p=7,6 v=-1,-3",
            "p=3,0 v=-1,-2",
            "p=9,3 v=2,3",
            "p=7,3 v=-1,2",
            "p=2,4 v=2,-3",
            "p=9,5 v=-3,-3",
        ];
        parse_space(&lines.join("\n"), 7, 11)
    }
}
