use algo::Direction;
use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 14: Parabolic Reflector Dish", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<Vec<char>>> {
    let platform = input
        .lines()
        .map(|row| row.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let cols = platform.first().ok_or("empty platform")?.len();
    if platform.iter().any(|row| row.len() != cols) {
        return Err("lines of different length".into());
    }
    Ok(platform)
}

fn part1(input: &[Vec<char>]) -> Result<usize> {
    let mut platform = input.to_vec();
    slide(Direction::Up, &mut platform);
    Ok(total_load(&platform))
}

fn part2(input: &[Vec<char>]) -> Result<usize> {
    let cycles = 1000000000_usize;
    let mut platform = input.to_vec();
    let mut load = Vec::new();
    let mut map = HashMap::new();
    for i in 0..cycles {
        // north, then west, then south, then east
        slide(Direction::Up, &mut platform);
        slide(Direction::Left, &mut platform);
        slide(Direction::Down, &mut platform);
        slide(Direction::Right, &mut platform);
        if let Some(from) = map.get(&platform) {
            let in_loop: &[usize] = &load[*from..];
            return Ok(in_loop[(cycles - i - 1) % in_loop.len()]);
        }
        load.push(total_load(&platform));
        map.insert(platform.clone(), i);
    }

    Err("the platform never repeats its state".into())
}

fn slide(direction: Direction, platform: &mut [Vec<char>]) {
    let rows = platform.len();
    for row in 0..rows {
        let cols = platform[row].len();
        for col in 0..cols {
            let mut r = row;
            let mut c = col;
            // remap current row, cols
            if direction == Direction::Down {
                r = rows - row - 1
            };
            if direction == Direction::Right {
                c = cols - col - 1
            }
            if platform[r][c] != 'O' {
                continue;
            }

            loop {
                let prev_r = r;
                let prev_c = c;
                match direction {
                    Direction::Up if r > 0 => {
                        r -= 1;
                    }
                    Direction::Down if r < rows - 1 => {
                        r += 1;
                    }
                    Direction::Left if c > 0 => {
                        c -= 1;
                    }
                    Direction::Right if c < cols - 1 => {
                        c += 1;
                    }
                    _ => {}
                }
                if platform[r][c] != '.' {
                    break;
                }
                platform[prev_r][prev_c] = '.';
                platform[r][c] = 'O';
            }
        }
    }
}

#[allow(clippy::needless_range_loop)]
fn total_load(input: &[Vec<char>]) -> usize {
    let mut total = 0;
    for col in 0..input[0].len() {
        let len = input.len();
        for row in 0..len {
            if input[row][col] == 'O' {
                total += len - row;
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 136);
        Ok(())
    }

    #[test]
    fn ex2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 64);
        Ok(())
    }

    fn example() -> Result<Vec<Vec<char>>> {
        let input = [
            "O....#....",
            "O.OO#....#",
            ".....##...",
            "OO.#O....O",
            ".O.....O#.",
            "O.#..O.#.#",
            "..O..#O..O",
            ".......O..",
            "#....###..",
            "#OO..#....",
        ];
        parse(&input.join("\n"))
    }
}
