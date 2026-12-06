use algo::Point2d;
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 3: Foggy Forest", parse, part1, part2)
}

type Int = isize;
type Position = Point2d<Int>;

fn parse(input: &str) -> Result<HashSet<Position>> {
    let positions = input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, ch)| *ch == '#')
                .map(move |(col, _)| Position::new(col as isize, row as isize))
        })
        .collect();
    Ok(positions)
}

fn part1(positions: &HashSet<Position>) -> Result<usize> {
    Ok(solve(positions, true))
}

fn part2(positions: &HashSet<Position>) -> Result<usize> {
    Ok(solve(positions, false))
}

fn solve(positions: &HashSet<Position>, aligned_only: bool) -> usize {
    let mut count = 0;
    for p in positions.iter() {
        for q in positions.iter() {
            let Position { x, y } = p.sub(q);

            if x <= 0 || y < 0 {
                continue;
            }

            if aligned_only && y != 0 {
                continue;
            }

            let shift = Position::new(-y, x);
            if [p, q]
                .into_iter()
                .map(|v| v.add(&shift))
                .all(|v| positions.contains(&v))
            {
                count += 1;
            }
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_fill_1() -> Result<()> {
        #[rustfmt::skip]
        let positions = parse(&[
            "#####",
            "#####",
            "#####",
            "#####",
            "#####",
        ].join("\n"))?;
        assert_eq!(positions.len(), 25, "Incorrect parsed input");
        assert_eq!(part1(&positions)?, 30, "Part 1 failed");
        Ok(())
    }

    #[test]
    fn example_fill_2() -> Result<()> {
        #[rustfmt::skip]
        let positions = parse(&[
            "#######",
            "#######",
            "#######",
            "#######",
            "#######",
            "#######",
            "#######",
        ].join("\n"))?;
        assert_eq!(positions.len(), 49, "Incorrect parsed input");
        assert_eq!(part2(&positions)?, 196, "Part 2 failed");
        Ok(())
    }

    #[test]
    fn example1() -> Result<()> {
        #[rustfmt::skip]
        let positions = parse(&[
            ".#...",
            "....#",
            ".....",
            "#....",
            "...#.",
        ].join("\n"))?;
        assert_eq!(part2(&positions)?, 1);
        Ok(())
    }

    #[test]
    fn example3() -> Result<()> {
        #[rustfmt::skip]
        let positions = parse(&[
            "....#..",
            ".......",
            "#......",
            ".......",
            "......#",
            ".......",
            "..#....",
        ].join("\n"))?;
        assert_eq!(part2(&positions)?, 1);
        Ok(())
    }

    #[test]
    fn example4() -> Result<()> {
        #[rustfmt::skip]
        let positions = parse(&[
            "#..#..#",
            ".......",
            ".......",
            "#..#..#",
            ".......",
            ".......",
            "#..#..#",
        ].join("\n"))?;
        assert_eq!(part2(&positions)?, 6);
        Ok(())
    }

    #[test]
    fn example5() -> Result<()> {
        #[rustfmt::skip]
        let positions = parse(&[
            "..#....",
            "....#..",
            ".#....#",
            "...#...",
            "#....#.",
            "..#....",
            "....#..",
        ].join("\n"))?;
        assert_eq!(part2(&positions)?, 6);
        Ok(())
    }

    #[test]
    fn example6() -> Result<()> {
        #[rustfmt::skip]
        let positions = parse(&[
            "#.###",
            ".##.#",
            "##.##",
            ".#.#.",
            ".##.#",
        ].join("\n"))?;
        assert_eq!(part2(&positions)?, 5);
        Ok(())
    }

    #[test]
    fn example2() -> Result<()> {
        #[rustfmt::skip]
        let positions = parse(&[
            "..#..",
            ".....",
            "#...#",
            ".....",
            "..#..",
        ].join("\n"))?;
        assert_eq!(part2(&positions)?, 1);
        Ok(())
    }
}
