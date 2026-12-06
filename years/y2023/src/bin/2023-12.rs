use launcher::{ExitCode, Result};

use std::collections::HashMap;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 12: Hot Springs", parse, part1, part2)
}

#[derive(Debug)]
struct SpringGroup {
    pattern: Vec<char>,
    sizes: Vec<usize>,
}

impl FromStr for SpringGroup {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let unknown = || format!("unknown spring group `{value}`");
        let (springs, sizes) = value.split_once(' ').ok_or_else(unknown)?;
        let sizes = sizes
            .split(',')
            .map(|s| s.parse::<usize>().map_err(|_| unknown()))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(Self {
            pattern: springs.chars().collect(),
            sizes,
        })
    }
}

impl SpringGroup {
    // Original solution is here:
    // https://github.com/hyper-neutrino/advent-of-code/blob/main/2023/day12p2.py
    // It's a dynamic programming method. Rewrite with tabulation approach
    fn arrangements_count(&self) -> usize {
        fn count<'a>(
            pattern: &'a [char],
            sizes: &'a [usize],
            memo: &mut HashMap<(&'a [char], &'a [usize]), usize>,
        ) -> usize {
            if pattern.is_empty() {
                return if sizes.is_empty() { 1 } else { 0 };
            }
            if sizes.is_empty() {
                return if pattern.contains(&'#') { 0 } else { 1 };
            }
            let key = (pattern, sizes);
            if let Some(val) = memo.get(&key) {
                return *val;
            }
            let mut result = 0usize;
            if matches!(pattern[0], '.' | '?') {
                result += count(&pattern[1..], sizes, memo);
            }
            if matches!(pattern[0], '#' | '?')
                && sizes[0] <= pattern.len()
                && !pattern[..sizes[0]].contains(&'.')
                && (sizes[0] == pattern.len() || pattern[sizes[0]] != '#')
            {
                let next = if sizes[0] + 1 < pattern.len() {
                    &pattern[sizes[0] + 1..]
                } else {
                    &[]
                };
                result += count(next, &sizes[1..], memo)
            }
            memo.insert(key, result);
            result
        }

        count(&self.pattern, &self.sizes, &mut HashMap::new())
    }

    #[allow(clippy::useless_vec)]
    fn unfolded(&self) -> Self {
        let sizes = vec![self.sizes.clone(); 5]
            .iter()
            .flatten()
            .copied()
            .collect::<Vec<_>>();

        let sep = ['?'];
        let pattern = vec![self.pattern.clone(); 5].join(&sep[..]);

        Self { sizes, pattern }
    }
}

fn parse(input: &str) -> Result<Vec<SpringGroup>> {
    input.lines().map(str::parse).collect()
}

fn part1(groups: &[SpringGroup]) -> Result<usize> {
    let count = groups
        .iter()
        .map(|elem| elem.arrangements_count())
        .sum::<usize>();
    Ok(count)
}

fn part2(groups: &[SpringGroup]) -> Result<usize> {
    let count = groups
        .iter()
        .map(|elem| elem.unfolded())
        .map(|elem| elem.arrangements_count())
        .sum::<usize>();
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrangements() {
        [
            ("???.### 1,1,3", 1),
            (".??..??...?##. 1,1,3", 4),
            ("?#?#?#?#?#?#?#? 1,3,1,6", 1),
            ("????.#...#... 4,1,1", 1),
            ("????.######..#####. 1,6,5", 4),
            ("?###???????? 3,2,1", 10),
        ]
        .iter()
        .for_each(|(inp, expected)| {
            let group = inp.parse::<SpringGroup>().unwrap();
            assert_eq!(group.arrangements_count(), *expected);
        });
    }

    #[test]
    fn ex1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 21);
        Ok(())
    }

    #[test]
    fn ex2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 525152);
        Ok(())
    }

    fn example() -> Result<Vec<SpringGroup>> {
        let lines = [
            "???.### 1,1,3",
            ".??..??...?##. 1,1,3",
            "?#?#?#?#?#?#?#? 1,3,1,6",
            "????.#...#... 4,1,1",
            "????.######..#####. 1,6,5",
            "?###???????? 3,2,1",
        ];
        parse(&lines.join("\n"))
    }
}
