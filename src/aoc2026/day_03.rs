use crate::solution::Solution;
use crate::utils::*;

use std::collections::HashSet;
use std::io;

type Int = isize;
type Position = Point2d<Int>;

pub struct AoC2026_03 {
    input: HashSet<Position>,
}

fn manhattan_distance(a: &Position, b: &Position) -> usize {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y)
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
}

impl Solution for AoC2026_03 {
    fn part_one(&self) -> String {
        let mut count = 0;
        let bounds = bounds(&self.input).expect("Input is empty");
        let max_side = bounds.high.x.max(bounds.high.y);

        for point in self.input.iter() {
            let correction = point.y.max(point.x);
            for side in 1..=max_side - correction {
                let bottom = Position::new(0, side);
                let right = Position::new(side, 0);
                // point is Top Left (TL)
                let tr = point.add(&right);
                let bl = point.add(&bottom);
                let br = bl.add(&right);

                let exist = [tr, bl, br].iter().all(|p| self.input.get(p).is_some());
                if exist {
                    count += 1;
                }
            }
        }

        count.to_string()
    }

    fn part_two(&self) -> String {
        let Some(bounds) = bounds(&self.input) else {
            return not_found();
        };

        let max_side = bounds.high.x.max(bounds.high.y);
        let mut count = 0;

        for tl in self.input.iter() {
            let correction = 0; //point.y.max(point.x);
            for side in 1..=max_side - correction {
                for rotate in 0..side {
                    let tr = tl.add(&Position::new(side - rotate, rotate));
                    let br = tr.add(&Position::new(-rotate, side - rotate));
                    let bl = br.add(&Position::new(rotate - side, -rotate));

                    let exist = [tr, bl, br].iter().all(|p| self.input.get(p).is_some());
                    let same_dist = [
                        manhattan_distance(tl, &tr),
                        manhattan_distance(&tr, &br),
                        manhattan_distance(&br, &bl),
                        manhattan_distance(&bl, tl),
                    ]
                    .into_iter()
                    .all(|dist| dist == side as usize);
                    if exist {
                        assert!(same_dist);
                        count += 1;
                    }
                }
            }
        }

        count.to_string()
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
    fn aoc2026_03_example() {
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
