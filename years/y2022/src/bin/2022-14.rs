use algo::{Direction, Point2d, Vec2, bounds};
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 14: Regolith Reservoir", parse, part1, part2)
}

type Int = isize;
type Point = Point2d<Int>;

type Rocks = HashSet<Point>;

fn parse(data: &str) -> Result<Vec2<Point>> {
    data.lines()
        .map(|s| {
            s.split(" -> ")
                .map(|p| {
                    let unknown = || format!("unknown point `{p}`");
                    let (x, y) = p.split_once(',').ok_or_else(unknown)?;
                    let x = x.parse::<Int>().map_err(|_| unknown())?;
                    let y = y.parse::<Int>().map_err(|_| unknown())?;
                    Ok(Point::new(x, y))
                })
                .collect::<Result<Vec<_>>>()
        })
        .collect()
}

fn part1(paths: &Vec2<Point>) -> Result<usize> {
    let rock_map = make_map(paths)?;
    let bounds = bounds(&rock_map.iter().cloned().collect::<Vec<_>>()).ok_or("no rocks")?;
    Ok(simulate(|p| rock_map.contains(p), |p| p.y <= bounds.high.y))
}

fn part2(paths: &Vec2<Point>) -> Result<usize> {
    let rock_map = make_map(paths)?;
    let bounds = bounds(&rock_map.iter().cloned().collect::<Vec<_>>()).ok_or("no rocks")?;
    Ok(simulate(
        |p| p.y == bounds.high.y + 2 || rock_map.contains(p),
        |_| true,
    ))
}

fn simulate(is_rock: impl Fn(&Point) -> bool, in_range: impl Fn(&Point) -> bool) -> usize {
    let mut sands = HashSet::<Point>::new();
    let mut units = 0;
    let sand_source = Point::new(500, 0);
    'outer: loop {
        let mut position = sand_source;
        let mut is_in_range = true;

        'movement: loop {
            let down = position.moved_by(&Direction::Down);
            let down_left = down.moved_by(&Direction::Left);
            let down_right = down.moved_by(&Direction::Right);

            for next in [down, down_left, down_right] {
                if !is_in_range {
                    break;
                }
                let is_blocked = is_rock(&next) || sands.contains(&next);
                if !is_blocked {
                    position = next;
                    is_in_range = in_range(&position);
                    continue 'movement;
                }
            }
            if position == sand_source {
                units += 1;
                break 'outer;
            }

            sands.insert(position);

            if is_in_range {
                break;
            } else {
                break 'outer;
            }
        }
        units += 1;
    }

    units
}

fn make_map(input: &Vec2<Point>) -> Result<Rocks> {
    let mut map = Rocks::new();
    for line in input {
        for window in line.windows(2) {
            let (dx, dy, steps) = if window[0].x == window[1].x {
                let steps = window[1].y - window[0].y;
                (0, steps.signum(), steps.abs())
            } else if window[0].y == window[1].y {
                let steps = window[1].x - window[0].x;
                (steps.signum(), 0, steps.abs())
            } else {
                return Err(format!("unexpected points combination: {window:?}").into());
            };
            let mut p = window[0];
            for _ in 0..=steps {
                map.insert(p);
                p.x += dx;
                p.y += dy;
            }
        }
    }
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() -> Result<()> {
        let paths = example_paths()?;
        assert_eq!(part1(&paths)?, 24);
        assert_eq!(part2(&paths)?, 93);
        Ok(())
    }

    fn example_paths() -> Result<Vec2<Point>> {
        let input = [
            "498,4 -> 498,6 -> 496,6",
            "503,4 -> 502,4 -> 502,9 -> 494,9",
        ];
        parse(&input.join("\n"))
    }
}
