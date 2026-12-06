use algo::{Direction, Grid};
use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 14: Parabolic Reflector Dish", parse, part1, part2)
}

type Platform = Grid<char, usize>;

fn parse(input: &str) -> Result<Platform> {
    let platform: Platform = input.parse()?;
    if platform.is_empty() {
        return Err("empty platform".into());
    }
    Ok(platform)
}

fn part1(input: &Platform) -> Result<usize> {
    let mut platform = input.clone();
    slide(Direction::Up, &mut platform);
    Ok(total_load(&platform))
}

fn part2(input: &Platform) -> Result<usize> {
    let cycles = 1000000000_usize;
    let mut platform = input.clone();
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

fn slide(direction: Direction, platform: &mut Platform) {
    let (width, height) = (platform.width(), platform.height());
    for point in platform.points() {
        let mut rock = point;
        // remap current row, cols
        if direction == Direction::Down {
            rock.y = height - point.y - 1
        };
        if direction == Direction::Right {
            rock.x = width - point.x - 1
        }
        if platform[rock] != 'O' {
            continue;
        }

        while let Some((next, '.')) = platform.neighbor(rock, direction) {
            platform[rock] = '.';
            platform[next] = 'O';
            rock = next;
        }
    }
}

fn total_load(platform: &Platform) -> usize {
    let mut total = 0;
    for (point, tile) in platform.iter() {
        if *tile == 'O' {
            total += platform.height() - point.y;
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

    fn example() -> Result<Platform> {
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
