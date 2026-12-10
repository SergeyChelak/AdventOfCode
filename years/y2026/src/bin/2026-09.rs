use std::collections::HashMap;

use algo::{Counter, Direction, Grid, Point2d, search::reachable};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 9: Peaceful Parlor", parse, part1, part2)
}

type Input = Grid<char>;
type Output = usize;
type Point = Point2d<i32>;

fn parse(input: &str) -> Result<Input> {
    Ok(Grid::from_rows(input.lines().map(|s| s.trim().chars()))?)
}

fn part1(input: &Input) -> Result<Output> {
    let grid = deduce_missing_points(input.clone());
    Ok(print_cost(&grid))
}

fn part2(input: &Input) -> Result<Output> {
    let grid = build_circuit(input.clone());
    if grid.cells().any(|ch| *ch == '.') {
        return Err("Not found".into());
    }
    Ok(print_cost(&grid))
}

fn deduce_missing_points(mut grid: Input) -> Input {
    while repair(&mut grid, |_, _| true) {}
    grid
}

fn build_circuit(mut grid: Input) -> Input {
    let traces = grid.cells().filter(|ch| **ch != '#').count();
    loop {
        grid = deduce_missing_points(grid);

        let pieces = trace_pieces(&grid);
        let lengths = pieces.values().collect::<Counter<_>>();
        let closes_early = |point: Point, shape: char| {
            let Some(ends) = connections(shape) else {
                return false;
            };
            match ends.map(|direction| pieces.get(&point.step(direction))) {
                [Some(first), Some(second)] if first == second => {
                    let outside = pieces.get(&point) != Some(first);
                    lengths.get(&first) + usize::from(outside) != traces
                }
                _ => false,
            }
        };

        if !repair(&mut grid, |point, shape| !closes_early(point, shape)) {
            return grid;
        }
    }
}

fn trace_pieces(grid: &Input) -> HashMap<Point, Point> {
    let joined = |&point: &Point| {
        Direction::ALL.into_iter().filter_map(move |direction| {
            let (next, shape) = grid.neighbor(point, direction)?;
            (connects(grid[point], direction) || connects(*shape, direction.opposite()))
                .then_some(next)
        })
    };

    let mut pieces = HashMap::new();
    for (start, ch) in grid.iter() {
        if *ch == '#' || pieces.contains_key(&start) {
            continue;
        }
        for (point, _) in reachable([start], joined) {
            pieces.insert(point, start);
        }
    }
    pieces
}

fn repair(grid: &mut Input, allowed: impl Fn(Point, char) -> bool) -> bool {
    let deduced = grid
        .iter()
        .filter(|(_, ch)| **ch == '.')
        .filter_map(|(point, _)| {
            let mut shapes = possible_shapes(grid, point).filter(|shape| allowed(point, *shape));
            let shape = shapes.next()?;
            shapes.next().is_none().then_some((point, shape))
        })
        .collect::<Vec<_>>();

    for (point, shape) in &deduced {
        grid[*point] = *shape;
    }
    !deduced.is_empty()
}

fn possible_shapes(grid: &Input, point: Point) -> impl Iterator<Item = char> {
    "|-F7LJ".chars().filter(move |shape| {
        Direction::ALL.into_iter().all(|direction| {
            neighbor_connects(grid, point, direction)
                .is_none_or(|known| known == connects(*shape, direction))
        })
    })
}

fn neighbor_connects(grid: &Input, point: Point, direction: Direction) -> Option<bool> {
    match grid.neighbor(point, direction) {
        Some((_, '.')) => None,
        Some((_, shape)) => Some(connects(*shape, direction.opposite())),
        None => Some(false),
    }
}

fn connects(shape: char, direction: Direction) -> bool {
    connections(shape).is_some_and(|ends| ends.contains(&direction))
}

fn connections(shape: char) -> Option<[Direction; 2]> {
    use Direction::*;
    match shape {
        '|' => Some([Up, Down]),
        '-' => Some([Left, Right]),
        'F' => Some([Down, Right]),
        '7' => Some([Down, Left]),
        'L' => Some([Up, Right]),
        'J' => Some([Up, Left]),
        _ => None,
    }
}

fn print_cost(grid: &Input) -> usize {
    grid.iter().map(|(point, ch)| point_cost(point, *ch)).sum()
}

fn point_cost(point: Point, ch: char) -> usize {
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
    fn test_example1() {
        let grid = make_test_input().unwrap();
        assert_eq!(part1(&grid).unwrap(), 290521);
    }

    #[test]
    fn test_example2() {
        let grid = make_test_input().unwrap();
        assert_eq!(part2(&grid).unwrap(), 662985);
    }

    #[test]
    fn larger_example1() {
        let grid = make_larger_test_input().unwrap();
        assert_eq!(part1(&grid).unwrap(), 1853455);
    }

    #[test]
    fn larger_example2() {
        let grid = make_larger_test_input().unwrap();
        assert_eq!(part2(&grid).unwrap(), 2663193);
    }

    #[test]
    fn deduced_board() {
        let grid = deduce_missing_points(make_test_input().unwrap());
        let expected = parse(
            "F-7#F7
            L.....
            F..JF.
            L..7..
            F.....
            L-J#LJ",
        )
        .unwrap();
        assert_eq!(grid.to_string(), expected.to_string());
    }

    #[test]
    fn repaired_board() {
        let grid = build_circuit(make_test_input().unwrap());
        let expected = parse(
            "F-7#F7
            L7|FJ|
            FJLJFJ
            L7F7L7
            FJ|L7|
            L-J#LJ",
        )
        .unwrap();
        assert_eq!(grid.to_string(), expected.to_string());
    }

    #[test]
    fn ambiguous_board_has_no_answer() {
        let grid = parse(
            "....
            ....
            ....
            ....",
        )
        .unwrap();
        assert!(part2(&grid).is_err());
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

    fn make_larger_test_input() -> Result<Input> {
        parse(
            "..........
            .|.F..|...
            ..|....-..
            ...L.F-..J
            L...#...-.
            .....-...|
            ..7#L..|..
            |.........
            ..||..-.-.
            ..........",
        )
    }
}
