use algo::{Grid, Point2d};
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

fn max_square(grid: &FuelCells, dim: usize) -> (Position, Int) {
    let mut position = Position::zero();
    let mut max = Int::MIN;
    for x in 0..GRID_SIZE - dim {
        for y in 0..GRID_SIZE - dim {
            let corner = Position::new(x, y);
            let sum = sum(grid, corner, dim);
            if max < sum {
                max = sum;
                position = corner;
            }
        }
    }
    (position, max)
}

fn part1(serial_number: &Int) -> Result<String> {
    let grid = make_grid(*serial_number)?;
    let (pos, _) = max_square(&grid, 3);
    Ok(format!("{},{}", pos.x + 1, pos.y + 1))
}

fn part2(serial_number: &Int) -> Result<String> {
    let grid = make_grid(*serial_number)?;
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
type FuelCells = Grid<Int, usize>;

fn make_grid(serial_number: Int) -> Result<FuelCells> {
    let power_level = |cell: Position| {
        let x = (cell.x + 1) as Int;
        let y = (cell.y + 1) as Int;
        let rack_id = x + 10;
        let mut power = (rack_id * y + serial_number) * rack_id;
        let mut modulus = 0;
        for _ in 0..3 {
            modulus = power % 10;
            power /= 10;
        }
        modulus - 5
    };
    Ok(Grid::from_fn(GRID_SIZE, GRID_SIZE, power_level)?)
}

fn sum(grid: &FuelCells, corner: Position, size: usize) -> Int {
    let mut sum = 0;
    for dy in 0..size {
        for dx in 0..size {
            sum += grid[Position::new(corner.x + dx, corner.y + dy)];
        }
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn make_grid_examples() -> Result<()> {
        let grid = make_grid(8)?;
        assert_eq!(grid[Position::new(2, 4)], 4);

        let grid = make_grid(57)?;
        assert_eq!(grid[Position::new(121, 78)], -5);

        let grid = make_grid(39)?;
        assert_eq!(grid[Position::new(216, 195)], 0);

        let grid = make_grid(71)?;
        assert_eq!(grid[Position::new(100, 152)], 4);
        Ok(())
    }
}
