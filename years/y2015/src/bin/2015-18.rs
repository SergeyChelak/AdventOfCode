use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 18: Like a GIF For Your Yard", parse, part1, part2)
}

type Grid = Vec<Vec<i32>>;

fn switch_lights(input: &Grid) -> Grid {
    let rows = input.len();
    let mut result = Grid::with_capacity(rows);
    input.iter().map(|arr| arr.len()).for_each(|s| {
        result.push(vec![0; s]);
    });

    for i in 0..rows {
        let cols = input[i].len();
        for j in 0..cols {
            let offs = [
                (-1, -1), // 1
                (0, -1),  // 2
                (1, -1),  // 3
                (-1, 0),  // 4
                (1, 0),   // 5
                (-1, 1),  // 6
                (0, 1),   // 7
                (1, 1),   // 8
            ];
            let on_count = offs
                .iter()
                .map(|(dx, dy)| (i as i32 + *dx, j as i32 + *dy))
                .filter(|(r, c)| (0..rows as i32).contains(r) && (0..cols as i32).contains(c))
                .map(|(x, y)| input[x as usize][y as usize])
                .sum::<i32>();
            result[i][j] = if input[i][j] == 1 {
                if matches!(on_count, 2 | 3) { 1 } else { 0 }
            } else if on_count == 3 {
                1
            } else {
                0
            }
        }
    }
    result
}

fn lights_count(input: &Grid) -> i32 {
    input.iter().map(|arr| arr.iter().sum::<i32>()).sum()
}

fn turn_on_corners(lights: &mut Grid) {
    let n = lights.len() - 1;
    lights[0][0] = 1;
    lights[0][n] = 1;
    lights[n][0] = 1;
    lights[n][n] = 1;
}

fn parse(input: &str) -> Result<Grid> {
    let grid = input
        .lines()
        .map(|s| {
            s.chars()
                .map(|ch| if ch == '.' { 0 } else { 1 })
                .collect::<Vec<i32>>()
        })
        .collect::<Grid>();
    // the corners are found by the number of rows
    if grid.is_empty() || grid.iter().any(|row| row.len() != grid.len()) {
        return Err("a square grid of lights is expected".into());
    }
    Ok(grid)
}

fn part1(grid: &Grid) -> Result<i32> {
    let mut lights = grid.clone();
    for _ in 0..100 {
        lights = switch_lights(&lights);
    }
    Ok(lights_count(&lights))
}

fn part2(grid: &Grid) -> Result<i32> {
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

        for i in 0..grid.len() {
            for j in 0..grid[i].len() {
                assert_eq!(grid[i][j], expected_grid[i][j]);
            }
        }
        Ok(())
    }

    fn lines_to_grid(input: &[&str]) -> Result<Grid> {
        parse(&input.join("\n"))
    }
}
