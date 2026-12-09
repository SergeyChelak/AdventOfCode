use std::ops::IndexMut;

use algo::{Grid, Point2d};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 9: Peaceful Parlor", parse, part1, part2)
}

type Input = Grid<char>;
type Output = usize;

fn parse(input: &str) -> Result<Input> {
    Ok(Grid::from_rows(input.lines().map(|s| s.trim().chars()))?)
}

fn part1(input: &Input) -> Result<Output> {
    let grid = deduce_missing_points(input.clone());
    Ok(print_cost(&grid))
}

fn part2(input: &Input) -> Result<Output> {
    let mut grid = deduce_missing_points(input.clone());
    build_circuit(&mut grid);
    Ok(print_cost(&grid))
}

fn build_circuit(grid: &mut Input) {
    todo!()
}

fn deduce_missing_points(grid: Input) -> Input {
    let mut grid = grid;

    let mut next = Vec::<(Point2d<i32>, char)>::new();
    loop {
        next.clear();
        for point in grid.points() {
            if grid.get(point).cloned() != Some('.') {
                continue;
            }

            let (up, down, left, right) = (
                grid.get(point.up()),
                grid.get(point.down()),
                grid.get(point.left()),
                grid.get(point.right()),
            );

            if let Some(deduced) = inference(up, down, left, right) {
                next.push((point, deduced));
            }
        }

        if next.is_empty() {
            break;
        }

        for (point, ch) in next.iter() {
            *grid.index_mut(*point) = *ch;
        }
    }

    grid
}

fn inference(
    up: Option<&char>,
    down: Option<&char>,
    left: Option<&char>,
    right: Option<&char>,
) -> Option<char> {
    let cast = |ch: Option<&char>| -> char { *ch.unwrap_or(&'#') };

    let up = cast(up);
    let down = cast(down);
    let left = cast(left);
    let right = cast(right);

    if "FL-".contains(left) && "J7-".contains(right) || "J-L#".contains(up) && "F-7#".contains(down)
    {
        return Some('-');
    }

    if "F7|".contains(up) && "JL|".contains(down) || "7J#|".contains(left) && "#|FL".contains(right)
    {
        return Some('|');
    }

    if "FL-".contains(left) && "JL|".contains(down) || "FL|#".contains(right) && "JL-#".contains(up)
    {
        return Some('7');
    }

    if "|JL".contains(down) && "7-J".contains(right) || "-JL#".contains(up) && "7|J#".contains(left)
    {
        return Some('F');
    }

    if "7F|".contains(up) && "-J7".contains(right) || "7F-#".contains(down) && "|J7#".contains(left)
    {
        return Some('L');
    }

    if "FL-".contains(left) && "|7F".contains(up) || "FL|#".contains(right) && "-7F#".contains(down)
    {
        return Some('J');
    }

    None
}

fn print_cost(grid: &Grid<char>) -> usize {
    grid.iter().map(|(point, ch)| point_cost(point, *ch)).sum()
}

fn point_cost(point: Point2d<i32>, ch: char) -> usize {
    let coef = 1 + point.y as usize + point.x as usize * 1000;
    coef * base_cost(ch)
}

fn base_cost(ch: char) -> usize {
    match ch {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_example() {
        let grid = make_test_input().unwrap();
        assert_eq!(grid.height(), 6);
        assert_eq!(grid.width(), 6);
    }

    #[test]
    fn test_example() {
        let grid = make_test_input().unwrap();
        assert_eq!(part1(&grid).unwrap(), 290521);
    }

    #[test]
    fn print_cost_test() {
        let grid = parse(
            "F-7
            |#|
            L-J",
        )
        .unwrap();
        assert_eq!(grid.height(), 3);
        assert_eq!(grid.width(), 3);

        assert_eq!(print_cost(&grid), 50104);
    }

    #[test]
    fn point_cost_test() {
        let p = Point2d::<i32>::new(2, 25);
        assert_eq!(point_cost(p, 'J'), 26338);
    }

    fn make_test_input() -> Result<Input> {
        parse(
            "...#..
            ......
            F...F.
            L..7..
            ......
            ...#..",
        )
    }
}
