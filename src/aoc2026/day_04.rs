use crate::solution::Solution;

use std::io;

pub struct AoC2026_04 {
    input: Vec<String>,
}

impl AoC2026_04 {
    pub fn new() -> io::Result<Self> {
        let data = std::fs::read_to_string("input/aoc2026_04")?;
        Ok(Self::parse_data(&data))
    }

    fn parse_data(data: &str) -> Self {
        Self::parse_lines(&data.lines().collect::<Vec<_>>())
    }

    fn parse_lines<T: AsRef<str>>(lines: &[T]) -> Self {
        let input = lines.iter().map(|s| s.as_ref().to_string()).collect();
        Self { input }
    }
}

impl Solution for AoC2026_04 {
    fn part_one(&self) -> String {
        self.input
            .iter()
            .map(|s| min_pattern_size(s.as_str()))
            .sum::<usize>()
            .to_string()
    }

    fn part_two(&self) -> String {
        let joined = self.input.join("");
        min_pattern_size(&joined).to_string()
    }

    fn description(&self) -> String {
        "Day 4: Perilous Pier".to_string()
    }
}

fn min_pattern_size(s: &str) -> usize {
    let len = s.len();
    let src = s.chars().collect::<Vec<_>>();
    let mut buffer = vec!['\0'; len];
    (1..=len)
        .find(|size| is_match(&src, &mut buffer, *size))
        .unwrap_or(len)
}

fn is_match(src: &[char], pattern: &mut [char], len: usize) -> bool {
    pattern.copy_from_slice(&src);
    for (s_i, s_ch) in src.iter().enumerate() {
        let p_i = s_i % len;
        let p_ch = pattern[p_i];
        if *s_ch == p_ch {
            continue;
        }

        if p_ch == '?' {
            pattern[p_i] = *s_ch;
            continue;
        }

        if p_ch != *s_ch && *s_ch != '?' {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn aoc2026_04_input_load_test() -> io::Result<()> {
        let sol = make_solution()?;
        assert!(!sol.input.is_empty());
        Ok(())
    }

    #[test]
    fn aoc2026_04_correctness_part_1() -> io::Result<()> {
        let sol = make_solution()?;
        assert_eq!(sol.part_one(), "7843");
        Ok(())
    }

    #[test]
    fn aoc2026_04_correctness_part_2() -> io::Result<()> {
        let sol = make_solution()?;
        assert_eq!(sol.part_two(), "1581");
        Ok(())
    }

    #[test]
    fn aoc2026_04_pattern_check() {
        assert_eq!(min_pattern_size("rgbrgbrgbr"), 3);
        assert_eq!(min_pattern_size("o??v???y"), 5);
        assert_eq!(min_pattern_size("??bg?v??"), 4);
        assert_eq!(min_pattern_size("??b?????"), 1);
        assert_eq!(min_pattern_size("?????"), 1);
    }

    #[test]
    fn aoc2026_04_example2() {
        assert_eq!(
            min_pattern_size(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            ),
            16
        );
    }

    fn make_solution() -> io::Result<AoC2026_04> {
        AoC2026_04::new()
    }
}
