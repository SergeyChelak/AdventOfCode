use crate::solution::Solution;

use std::collections::HashMap;
use std::io;

type Int = u32;
type FreqMap = HashMap<Int, usize>;

pub struct AoC2026_01 {
    input: Vec<Int>,
}

impl AoC2026_01 {
    pub fn new() -> io::Result<Self> {
        let data = std::fs::read_to_string("input/aoc2026_01")?;
        Ok(Self::parse_data(&data))
    }

    fn parse_data(data: &str) -> Self {
        Self::parse_lines(&data.lines().collect::<Vec<_>>())
    }

    fn parse_lines<T: AsRef<str>>(lines: &[T]) -> Self {
        let input = lines
            .iter()
            .map(|x| x.as_ref())
            .map(|x| x.parse::<Int>().expect("Invalid input value"))
            .collect();
        Self { input }
    }

    fn solve(&self, search: impl Fn(&FreqMap) -> Option<Int>) -> String {
        let mut map = HashMap::<Int, usize>::new();
        self.input.iter().for_each(|x| {
            let entry = map.entry(*x).or_default();
            *entry += 1;
        });

        let mut result = 1;
        for _ in 0..3 {
            let k = search(&map).unwrap();
            result *= k;
            map.remove(&k);
        }
        result.to_string()
    }
}

impl Solution for AoC2026_01 {
    fn part_one(&self) -> String {
        self.solve(|map| map.iter().max_by_key(|x| *x.1).map(|x| *x.0))
    }

    fn part_two(&self) -> String {
        self.solve(|map| map.iter().min_by_key(|x| *x.1).map(|x| *x.0))
    }

    fn description(&self) -> String {
        "Day 1: Dusty Shed".to_string()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn aoc2026_01_input_load_test() -> io::Result<()> {
        let sol = make_solution()?;
        assert!(!sol.input.is_empty());
        Ok(())
    }

    #[test]
    fn aoc2026_01_correctness_part_1() -> io::Result<()> {
        let sol = make_solution()?;
        assert_eq!(sol.part_one(), "236505828");
        Ok(())
    }

    #[test]
    fn aoc2026_01_correctness_part_2() -> io::Result<()> {
        let sol = make_solution()?;
        assert_eq!(sol.part_two(), "275757876");
        Ok(())
    }

    #[test]
    fn aoc2026_01_example1() {
        let sol = make_test_solution();
        assert_eq!(sol.part_one(), "186276");
    }

    #[test]
    fn aoc2026_01_example2() {
        let sol = make_test_solution();
        assert_eq!(sol.part_two(), "193050");
    }

    fn make_test_solution() -> AoC2026_01 {
        let input = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        AoC2026_01 { input }
    }

    fn make_solution() -> io::Result<AoC2026_01> {
        AoC2026_01::new()
    }
}
