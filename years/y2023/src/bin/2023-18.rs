use algo::Direction;
use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 18: Lavaduct Lagoon", parse, part1, part2)
}

// The last hexadecimal digit encodes the direction to dig: 0 means R, 1 means D, 2 means L, and 3 means U.
fn direction(value: &str) -> Result<Direction> {
    match value {
        "3" | "U" => Ok(Direction::Up),
        "1" | "D" => Ok(Direction::Down),
        "2" | "L" => Ok(Direction::Left),
        "0" | "R" => Ok(Direction::Right),
        _ => Err(format!("unknown direction `{value}`").into()),
    }
}

type Int = i64;

struct PlanItem {
    direction: Direction,
    depth: Int,
    color: String,
}

impl FromStr for PlanItem {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown plan item `{value}`");
        let tokens = value.split(' ').collect::<Vec<_>>();
        let [dir, depth, color, ..] = tokens.as_slice() else {
            return Err(unknown().into());
        };
        let direction = direction(dir)?;
        let depth = depth.parse::<Int>().map_err(|_| unknown())?;
        Ok(Self {
            direction,
            depth,
            color: color.to_string(),
        })
    }
}

fn parse(input: &str) -> Result<Vec<PlanItem>> {
    input.lines().map(str::parse).collect()
}

fn part1(plan: &[PlanItem]) -> Result<Int> {
    Ok(plan_square(plan))
}

fn part2(plan: &[PlanItem]) -> Result<Int> {
    let plan = plan
        .iter()
        .map(|item| -> Result<PlanItem> {
            let unknown = || format!("unknown color `{}`", item.color);
            let color = item
                .color
                .strip_prefix("(#")
                .and_then(|color| color.strip_suffix(')'))
                .ok_or_else(unknown)?;
            let (depth, dir) = color.split_at_checked(5).ok_or_else(unknown)?;
            let depth = Int::from_str_radix(depth, 16).map_err(|_| unknown())?;
            let direction = direction(dir)?;
            Ok(PlanItem {
                depth,
                direction,
                color: "".to_string(),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(plan_square(&plan))
}

type Vertex = (Int, Int);

fn plan_square(plan: &[PlanItem]) -> Int {
    let mut vertex = vec![(0, 0)];
    let mut boundary_points = 0;
    let (mut row, mut col) = (0, 0);
    for item in plan {
        let val = item.depth;
        boundary_points += val;
        match item.direction {
            Direction::Up => row -= val,
            Direction::Down => row += val,
            Direction::Left => col -= val,
            Direction::Right => col += val,
        };
        vertex.push((row, col));
    }
    // Pike's theorem
    // https://en.wikipedia.org/wiki/Pick%27s_theorem
    let a = square(&vertex);
    let i = a - (boundary_points >> 1) + 1;
    i + boundary_points
}

// Shoelace formula
// TODO: make generics, move to math module
fn square(vertex: &[Vertex]) -> Int {
    let n = vertex.len();
    let mut upper_sum = vertex[n - 1].0 * vertex[0].1;
    let mut lower_sum = vertex[0].0 * vertex[n - 1].1;
    for i in 0..n - 1 {
        upper_sum += vertex[i].0 * vertex[i + 1].1;
        lower_sum += vertex[i + 1].0 * vertex[i].1;
    }
    (upper_sum.abs_diff(lower_sum) >> 1) as Int
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 62);
        Ok(())
    }

    #[test]
    fn ex2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 952408144115);
        Ok(())
    }

    fn example() -> Result<Vec<PlanItem>> {
        let lines = [
            "R 6 (#70c710)",
            "D 5 (#0dc571)",
            "L 2 (#5713f0)",
            "D 2 (#d2c081)",
            "R 2 (#59c680)",
            "D 2 (#411b91)",
            "L 5 (#8ceee2)",
            "U 2 (#caa173)",
            "L 1 (#1b58a2)",
            "U 2 (#caa171)",
            "R 2 (#7807d2)",
            "U 3 (#a77fa3)",
            "L 2 (#015232)",
            "U 2 (#7a21e3)",
        ];
        parse(&lines.join("\n"))
    }

    #[test]
    fn gauss_square() {
        let vertex = [(3, 4), (5, 11), (12, 8), (9, 5), (5, 6)];
        assert_eq!(square(&vertex), 30);

        let vertex = [(-1000, 500), (-500, 1000), (2, 10), (35, 60)];
        assert_eq!(square(&vertex), 339865);

        let vertex = [
            (51, -20),
            (15, 3),
            (45, 200),
            (100, -100),
            (201, 55),
            (70, -80),
            (25, 333),
            (999, 0),
            (500, 77),
            (5, -6),
        ];
        assert_eq!(square(&vertex), 124562);

        let vertex = [(13, -92), (44, 0), (-800, 30), (27, 2), (1, 2)];
        assert_eq!(square(&vertex), 1446);
    }
}
