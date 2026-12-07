use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run(
        "Day 5: Doesn't He Have Intern-Elves For This?",
        parse,
        part1,
        part2,
    )
}

fn parse(input: &str) -> Result<Vec<String>> {
    input
        .lines()
        .map(|line| {
            // the second criteria takes the string by pairs of bytes
            if line.len() < 2 || !line.is_ascii() {
                return Err(
                    format!("string `{line}` is shorter than two letters or not ascii").into(),
                );
            }
            Ok(line.to_string())
        })
        .collect()
}

fn is_nice_str_pt1(s: &str) -> bool {
    for sub_str in &["ab", "cd", "pq", "xy"] {
        if s.contains(sub_str) {
            return false;
        }
    }
    let mut vowel_count = 0;
    let vowels: HashSet<char> = vec!['a', 'e', 'i', 'o', 'u'].into_iter().collect();
    let mut prev_char = '\0';
    let mut has_rep = false;
    for ch in s.chars() {
        if vowels.contains(&ch) {
            vowel_count += 1;
        }
        has_rep = has_rep || prev_char == ch;
        prev_char = ch;
    }
    vowel_count > 2 && has_rep
}

fn is_nice_str_pt2(s: &str) -> bool {
    let chars: Vec<char> = s.chars().collect();
    {
        let mut crit_2 = false;
        for i in 0..(chars.len() - 2) {
            crit_2 = crit_2 || chars[i] == chars[i + 2];
            if crit_2 {
                break;
            }
        }
        if !crit_2 {
            return false;
        }
    }
    {
        for i in 0..(chars.len() - 2) {
            let pair = &s[i..=(i + 1)];
            let substr = &s[(i + 2)..];
            if substr.contains(pair) {
                return true;
            }
        }
    }
    false
}

fn count_nice_strings<C>(strings: &[String], criteria: C) -> usize
where
    C: Fn(&str) -> bool,
{
    strings.iter().filter(|v| criteria(v)).count()
}

fn part1(strings: &[String]) -> Result<usize> {
    Ok(count_nice_strings(strings, is_nice_str_pt1))
}

fn part2(strings: &[String]) -> Result<usize> {
    Ok(count_nice_strings(strings, is_nice_str_pt2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_nice_str_p1_test() {
        assert!(is_nice_str_pt1("ugknbfddgicrmopn"));
        assert!(is_nice_str_pt1("aaa"));
        assert!(!is_nice_str_pt1("jchzalrnumimnmhp"));
        assert!(!is_nice_str_pt1("haegwjzuvuyypxyu"));
        assert!(!is_nice_str_pt1("dvszwmarrgswjxmb"));
    }

    #[test]
    fn is_nice_str_p2_test() {
        assert!(is_nice_str_pt2("qjhvhtzxzqqjkmpb"));
        assert!(is_nice_str_pt2("xxyxx"));
        assert!(!is_nice_str_pt2("uurcxstgmygtbstg"));
        assert!(!is_nice_str_pt2("ieodomkazucvgmuy"));
    }
}
