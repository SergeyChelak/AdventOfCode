use algo::Point2d;
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 11: Chronal Charge", parse, part1, part2)
}

type Int = isize;
type Position = Point2d<usize>;

fn parse(input: &str) -> Result<Int> {
    let serial_number = input.trim_end();
    serial_number
        .parse::<Int>()
        .map_err(|_| format!("a serial number is expected, not `{serial_number}`").into())
}

fn max_square(grid: &Grid, dim: usize) -> (Position, Int) {
    let (mut x, mut y) = (0, 0);
    let mut max = Int::MIN;
    for (i, row) in grid.iter().enumerate().take(GRID_SIZE - dim) {
        for (j, _) in row.iter().enumerate().take(GRID_SIZE - dim) {
            let sum = sum(grid, i, j, dim);
            if max < sum {
                max = sum;
                x = i;
                y = j;
            }
        }
    }
    let position = Position { x, y };
    (position, max)
}

fn part1(serial_number: &Int) -> Result<String> {
    let grid = make_grid(*serial_number);
    let (pos, _) = max_square(&grid, 3);
    Ok(format!("{},{}", pos.x + 1, pos.y + 1))
}

fn part2(serial_number: &Int) -> Result<String> {
    let grid = make_grid(*serial_number);
    let mut position = Position { x: 0, y: 0 };
    let mut size = 0;
    let mut max = Int::MIN;
    for dim in 0..GRID_SIZE {
        let (pos, power) = max_square(&grid, dim);
        if max < power {
            max = power;
            position = pos;
            size = dim;
        }
    }
    Ok(format!("{},{},{}", position.x + 1, position.y + 1, size))
}

const GRID_SIZE: usize = 300;
type Grid = Vec<Vec<Int>>; //[[Int; GRID_SIZE]; GRID_SIZE];

fn make_grid(serial_number: Int) -> Grid {
    let mut grid = vec![vec![0; GRID_SIZE]; GRID_SIZE];
    for (i, row) in grid.iter_mut().enumerate() {
        for (j, val) in row.iter_mut().enumerate() {
            let x = (i + 1) as Int;
            let y = (j + 1) as Int;
            let rack_id = x + 10;
            let mut power = (rack_id * y + serial_number) * rack_id;
            let mut modulus = 0;
            for _ in 0..3 {
                modulus = power % 10;
                power /= 10;
            }
            *val = modulus - 5;
        }
    }
    grid
}

fn sum(grid: &Grid, i: usize, j: usize, size: usize) -> Int {
    let mut sum = 0;
    for r in 0..size {
        for c in 0..size {
            sum += grid[i + r][j + c];
        }
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn make_grid_examples() {
        let grid = make_grid(8);
        assert_eq!(grid[2][4], 4);

        let grid = make_grid(57);
        assert_eq!(grid[121][78], -5);

        let grid = make_grid(39);
        assert_eq!(grid[216][195], 0);

        let grid = make_grid(71);
        assert_eq!(grid[100][152], 4);
    }
}
