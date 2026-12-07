use algo::{Grid, Point2d};
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 18: Like a GIF For Your Yard", parse, part1, part2)
}

type Point = Point2d<usize>;
type Lights = Grid<i32, usize>;

fn switch_lights(input: &Lights) -> Lights {
    let mut result = input.clone();
    for (point, light) in input.iter() {
        let on_count = input
            .neighbors_with_diagonals(point)
            .map(|(_, adjacent)| *adjacent)
            .sum::<i32>();
        result[point] = if *light == 1 {
            if matches!(on_count, 2 | 3) { 1 } else { 0 }
        } else if on_count == 3 {
            1
        } else {
            0
        }
    }
    result
}

fn lights_count(input: &Lights) -> i32 {
    input.cells().sum()
}

fn turn_on_corners(lights: &mut Lights) {
    let right = lights.width() - 1;
    let bottom = lights.height() - 1;
    lights[Point::new(0, 0)] = 1;
    lights[Point::new(right, 0)] = 1;
    lights[Point::new(0, bottom)] = 1;
    lights[Point::new(right, bottom)] = 1;
}

fn parse(input: &str) -> Result<Lights> {
    let grid = input
        .parse::<Grid<char, usize>>()?
        .map(|ch| if ch == '.' { 0 } else { 1 });
    // an empty grid has no corners to turn on
    if grid.is_empty() {
        return Err("a grid of lights is expected".into());
    }
    Ok(grid)
}

fn part1(grid: &Lights) -> Result<i32> {
    let mut lights = grid.clone();
    for _ in 0..100 {
        lights = switch_lights(&lights);
    }
    Ok(lights_count(&lights))
}

fn part2(grid: &Lights) -> Result<i32> {
    let mut lights = grid.clone();
    turn_on_corners(&mut lights);
    for _ in 0..100 {
        lights = switch_lights(&lights);
        turn_on_corners(&mut lights);
    }
    Ok(lights_count(&lights))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case6x6() -> Result<()> {
        let mut grid =
            lines_to_grid(&[".#.#.#", "...##.", "#....#", "..#...", "#.#..#", "####.."])?;

        for _ in 0..4 {
            grid = switch_lights(&grid);
        }

        let expected_grid =
            lines_to_grid(&["......", "......", "..##..", "..##..", "......", "......"])?;

        assert_eq!(grid, expected_grid);
        Ok(())
    }

    fn lines_to_grid(input: &[&str]) -> Result<Lights> {
        parse(&input.join("\n"))
    }
}
