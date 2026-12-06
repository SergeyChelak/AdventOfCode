use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 19: Linen Layout", parse, part1, part2)
}

struct Onsen {
    patterns: Vec<String>,
    designs: Vec<String>,
}

fn parse(s: &str) -> Result<Onsen> {
    let (pattern, design) = s
        .split_once("\n\n")
        .ok_or("no empty line between patterns and designs")?;

    let pattern = pattern
        .split(", ")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();

    let design = design
        .split('\n')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();

    Ok(Onsen {
        patterns: pattern,
        designs: design,
    })
}

fn part1(onsen: &Onsen) -> Result<usize> {
    let mut total = 0usize;
    let mut memo = HashMap::new();
    for design in &onsen.designs {
        if path_count(design, &onsen.patterns, &mut memo) > 0 {
            total += 1;
        }
    }
    Ok(total)
}

fn part2(onsen: &Onsen) -> Result<usize> {
    let mut total = 0usize;
    let mut memo = HashMap::new();
    for design in &onsen.designs {
        total += path_count(design, &onsen.patterns, &mut memo);
    }
    Ok(total)
}

fn path_count(design: &str, patterns: &[String], memo: &mut HashMap<String, usize>) -> usize {
    if design.is_empty() {
        return 1;
    }

    if let Some(val) = memo.get(design) {
        return *val;
    }

    let mut result = 0;
    for pattern in patterns.iter().filter(|p| design.starts_with(*p)) {
        result += path_count(&design[pattern.len()..], patterns, memo);
    }

    memo.insert(design.to_string(), result);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let onsen = example()?;
        assert_eq!(part1(&onsen)?, 6);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let onsen = example()?;
        assert_eq!(part2(&onsen)?, 16);
        Ok(())
    }

    fn example() -> Result<Onsen> {
        let s = "r, wr, b, g, bwu, rb, gb, br

brwrr
bggr
gbbr
rrbgbr
ubwu
bwurrg
brgr
bbrgwb";
        parse(s)
    }
}
