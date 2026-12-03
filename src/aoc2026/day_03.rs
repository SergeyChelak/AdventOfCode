use crate::solution::Solution;
use crate::utils::*;

use std::collections::HashSet;
use std::io;

type Int = isize;
type Position = Point2d<Int>;

pub struct AoC2026_03 {
    input: HashSet<Position>,
}

impl AoC2026_03 {
    pub fn new() -> io::Result<Self> {
        let data = std::fs::read_to_string("input/aoc2026_03")?;
        Ok(Self::parse_data(&data))
    }

    fn parse_data(data: &str) -> Self {
        Self::parse_lines(&data.lines().collect::<Vec<_>>())
    }

    fn parse_lines<T: AsRef<str>>(lines: &[T]) -> Self {
        let input = lines
            .iter()
            .enumerate()
            .flat_map(|(row, arr)| {
                arr.as_ref()
                    .chars()
                    .enumerate()
                    .filter(|(_, ch)| *ch == '#')
                    .map(move |(col, _)| Position::new(col as isize, row as isize))
            })
            .collect::<HashSet<_>>();
        Self { input }
    }

    fn solve(&self, allow_rotate: bool) -> String {
        let Some(bounds) = bounds(&self.input) else {
            return not_found();
        };

        let max_side = bounds.high.x.max(bounds.high.y);
        let mut count = 0;

        for tl in self.input.iter() {
            let correction = tl.y.min(tl.x);
            for side in 1..=max_side - correction {
                let depth = if allow_rotate { side } else { 1 };
                for rotate in 0..depth {
                    let tr = tl.add(&Position::new(side - rotate, rotate));
                    let br = tr.add(&Position::new(-rotate, side - rotate));
                    let bl = br.add(&Position::new(rotate - side, -rotate));

                    let exist = [tr, bl, br].iter().all(|p| self.input.get(p).is_some());
                    if exist {
                        count += 1;
                    }
                }
            }
        }

        count.to_string()
    }
}

impl Solution for AoC2026_03 {
    fn part_one(&self) -> String {
        self.solve(false)
    }

    fn part_two(&self) -> String {
        self.solve(true)
    }

    fn description(&self) -> String {
        "Day 3: Foggy Forest".to_string()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn aoc2026_03_input_load_test() -> io::Result<()> {
        let sol = make_solution()?;
        assert!(!sol.input.is_empty());
        Ok(())
    }

    #[test]
    fn aoc2026_03_correctness_part_1() -> io::Result<()> {
        let sol = make_solution()?;
        assert_eq!(sol.part_one(), "290");
        Ok(())
    }

    #[test]
    fn aoc2026_03_correctness_part_2() -> io::Result<()> {
        let sol = make_solution()?;
        assert_eq!(sol.part_two(), "1115");
        Ok(())
    }

    #[test]
    fn aoc2026_03_example_fill_1() {
        #[rustfmt::skip]
        let sol = AoC2026_03::parse_lines(&[
            "#####",
            "#####",
            "#####",
            "#####",
            "#####",
        ]);
        assert_eq!(sol.input.len(), 25, "Incorrect parsed input");
        assert_eq!(sol.part_one(), "30", "Part 1 failed");
    }

    #[test]
    fn aoc2026_03_example_fill_2() {
        #[rustfmt::skip]
        let sol = AoC2026_03::parse_lines(&[
            "#######",
            "#######",
            "#######",
            "#######",
            "#######",
            "#######",
            "#######",
        ]);
        assert_eq!(sol.input.len(), 49, "Incorrect parsed input");
        assert_eq!(sol.part_two(), "196", "Part 2 failed");
    }

    #[test]
    fn aoc2026_03_example1() {
        #[rustfmt::skip]
        let sol = AoC2026_03::parse_lines(&[
            ".#...",
            "....#",
            ".....",
            "#....",
            "...#.",
        ]);
        assert_eq!(sol.part_two(), "1");
    }

    #[test]
    fn aoc2026_03_example3() {
        #[rustfmt::skip]
        let sol = AoC2026_03::parse_lines(&[
            "....#..",
            ".......",
            "#......",
            ".......",
            "......#",
            ".......",
            "..#....",
        ]);
        assert_eq!(sol.part_two(), "1");
    }

    #[test]
    fn aoc2026_03_example4() {
        #[rustfmt::skip]
        let sol = AoC2026_03::parse_lines(&[
            "#..#..#",
            ".......",
            ".......",
            "#..#..#",
            ".......",
            ".......",
            "#..#..#",
        ]);
        assert_eq!(sol.part_two(), "6");
    }

    #[test]
    fn aoc2026_03_example5() {
        #[rustfmt::skip]
        let sol = AoC2026_03::parse_lines(&[
            "..#....",
            "....#..",
            ".#....#",
            "...#...",
            "#....#.",
            "..#....",
            "....#..",
        ]);
        assert_eq!(sol.part_two(), "6");
    }

    #[test]
    fn aoc2026_03_example6() {
        #[rustfmt::skip]
        let sol = AoC2026_03::parse_lines(&[
            "#.###",
            ".##.#",
            "##.##",
            ".#.#.",
            ".##.#",
        ]);
        assert_eq!(sol.part_two(), "5");
    }

    #[test]
    fn aoc2026_03_example2() {
        #[rustfmt::skip]
        let sol = AoC2026_03::parse_lines(&[
            "..#..",
            ".....",
            "#...#",
            ".....",
            "..#..",
        ]);
        assert_eq!(sol.part_two(), "1");
    }

    fn make_solution() -> io::Result<AoC2026_03> {
        AoC2026_03::new()
    }
}
