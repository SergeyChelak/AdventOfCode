use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 4: High-Entropy Passphrases", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<String>> {
    input.lines().map(parse_phrase).collect()
}

fn parse_phrase(line: &str) -> Result<String> {
    if line.trim().is_empty() {
        return Err("passphrase without words".into());
    }
    let is_expected = |ch: &char| ch.is_ascii_lowercase() || ch.is_whitespace();
    if let Some(ch) = line.chars().find(|ch| !is_expected(ch)) {
        return Err(format!("unexpected character `{ch}` in passphrase `{line}`").into());
    }
    Ok(line.to_string())
}

fn part1(phrases: &[String]) -> Result<usize> {
    let count = phrases
        .iter()
        .filter(|s| has_duplicates(s))
        .map(|_| 1)
        .sum::<usize>();
    Ok(count)
}

fn part2(phrases: &[String]) -> Result<usize> {
    let count = phrases
        .iter()
        .filter(|s| has_no_anagrams(s))
        .map(|_| 1)
        .sum::<usize>();
    Ok(count)
}

fn has_duplicates(s: &str) -> bool {
    let words = s.split_whitespace().collect::<Vec<&str>>();
    let mut set: HashSet<&str> = HashSet::new();
    for word in words {
        if set.contains(word) {
            return false;
        }
        set.insert(word);
    }
    true
}

fn has_no_anagrams(s: &str) -> bool {
    let words = s.split_whitespace().collect::<Vec<&str>>();
    let len = words.len();
    for i in 0..len - 1 {
        for j in i + 1..len {
            if is_anagram(words[i], words[j]) {
                return false;
            }
        }
    }
    true
}

fn is_anagram(w1: &str, w2: &str) -> bool {
    let f1 = footprint(w1);
    let f2 = footprint(w2);
    for (&a, &b) in f1.iter().zip(f2.iter()) {
        if a != b {
            return false;
        }
    }
    true
}

fn footprint(word: &str) -> [u32; 26] {
    let mut arr = [0; 26];
    word.chars().for_each(|ch| {
        let index = ch as u8 - b'a';
        arr[index as usize] += 1;
    });
    arr
}
