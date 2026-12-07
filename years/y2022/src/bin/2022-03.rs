use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 3: Rucksack Reorganization", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<String>> {
    input
        .lines()
        .map(|line| {
            if !line.chars().all(|ch| ch.is_ascii_alphabetic()) {
                return Err(format!("unknown item in rucksack `{line}`").into());
            }
            Ok(line.to_string())
        })
        .collect()
}

fn part1(rucksacks: &[String]) -> Result<usize> {
    let sum = rucksacks
        .iter()
        .filter_map(|x| wrong_char(x))
        .map(priority)
        .sum::<usize>();
    Ok(sum)
}

fn part2(rucksacks: &[String]) -> Result<usize> {
    let mut seen = HashSet::<&String>::new();
    let mut sum = 0usize;
    'outer: for (i, a) in rucksacks.iter().enumerate() {
        if seen.contains(&a) {
            continue;
        }
        let set_a = a.chars().collect::<HashSet<_>>();
        for (j, b) in rucksacks.iter().enumerate().skip(i + 1) {
            if seen.contains(&b) {
                continue;
            }
            let set_b = b.chars().collect::<HashSet<_>>();
            for c in rucksacks.iter().skip(j + 1) {
                if seen.contains(&c) {
                    continue;
                }
                let set_c = c.chars().collect::<HashSet<_>>();

                let result = set_a
                    .iter()
                    .filter(|c| set_b.contains(c) && set_c.contains(c))
                    .cloned()
                    .collect::<Vec<_>>();
                if result.len() == 1 {
                    sum += priority(result[0]);
                    seen.insert(a);
                    seen.insert(b);
                    seen.insert(c);
                    continue 'outer;
                }
            }
        }
    }
    Ok(sum)
}

fn wrong_char(inp: &str) -> Option<char> {
    let med = inp.len() / 2;

    let left = inp[..med].chars().collect::<HashSet<_>>();
    let right = inp[med..].chars().collect::<HashSet<_>>();

    left.intersection(&right).next().copied()
}

fn priority(ch: char) -> usize {
    let offset = if ch.is_uppercase() { 26 } else { 0 };
    let ch = ch.to_ascii_lowercase();
    (ch as u8 - b'a') as usize + offset + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priority_examples() {
        let data = [
            (16, 'p'),
            (38, 'L'),
            (42, 'P'),
            (22, 'v'),
            (20, 't'),
            (19, 's'),
        ];
        for (exp, ch) in data {
            assert_eq!(priority(ch), exp);
        }
    }

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 157);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        assert_eq!(part2(&example()?)?, 70);
        Ok(())
    }

    fn example() -> Result<Vec<String>> {
        let input = [
            "vJrwpWtwJgWrhcsFMMfFFhFp",
            "jqHRNqRjqzjGDLGLrsFMfFZSrLrFZsSL",
            "PmmdzqPrVvPwwTWBwg",
            "wMqvLMZHhHMvwLHjbvcjnnSBnvTQFn",
            "ttgJtRGJQctTZtZT",
            "CrZsJsPPZsGzwwsLwLmpwMDw",
        ];
        parse(&input.join("\n"))
    }
}
