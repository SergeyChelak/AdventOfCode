use crate::solution::Solution;

use std::io;

const PATTERN: &[u8] = b"roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";

pub struct AoC2026_02 {
    input: Vec<u8>,
}

impl AoC2026_02 {
    pub fn new() -> io::Result<Self> {
        let data = std::fs::read_to_string("input/aoc2026_02")?;
        Ok(Self::parse_data(&data))
    }

    fn parse_data(data: &str) -> Self {
        let input = data.trim().bytes().collect::<Vec<_>>();
        Self { input }
    }
}

impl Solution for AoC2026_02 {
    fn part_one(&self) -> String {
        let len = PATTERN.len();

        let mut ptr = 0usize;
        let mut distance = 0usize;

        assert!(self.input.iter().all(|b| PATTERN.contains(b)));

        for target in &self.input {
            loop {
                ptr = (ptr + 1) % len;
                distance += 1;
                if PATTERN[ptr] == *target {
                    break;
                }
            }
        }

        distance.to_string()
    }

    fn part_two(&self) -> String {
        todo!()
    }

    fn description(&self) -> String {
        "Day 2: Fulminating Farmland".to_string()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn aoc2026_02_input_load_test() -> io::Result<()> {
        let sol = make_solution()?;
        assert!(!sol.input.is_empty());
        Ok(())
    }

    #[test]
    fn aoc2026_02_correctness_part_1() -> io::Result<()> {
        let sol = make_solution()?;
        assert_eq!(sol.part_one(), "3756");
        Ok(())
    }

    #[test]
    fn aoc2026_02_correctness_part_2() -> io::Result<()> {
        let sol = make_solution()?;
        assert_eq!(sol.part_two(), "");
        Ok(())
    }

    fn make_solution() -> io::Result<AoC2026_02> {
        AoC2026_02::new()
    }
}
