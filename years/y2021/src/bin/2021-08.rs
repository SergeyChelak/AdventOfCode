use algo::PermutationIterator;
use launcher::{ExitCode, Result};

use std::collections::HashMap;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 8: Seven Segment Search", parse, part1, part2)
}

type Chars = Vec<char>;

struct Record {
    pattern: Vec<Chars>,
    output: Vec<Chars>,
}

fn parse(input: &str) -> Result<Vec<Record>> {
    input.lines().map(str::parse).collect()
}

fn part1(records: &[Record]) -> Result<usize> {
    let mut count = 0;
    for output in records.iter().map(|rec| &rec.output) {
        for val in output {
            match val.len() {
                2 | 3 | 4 | 7 => count += 1,
                _ => {}
            }
        }
    }
    Ok(count)
}

fn part2(records: &[Record]) -> Result<usize> {
    let display_map = display_mapping();
    let sum = records
        .iter()
        .fold(0, |acc, x| acc + x.deduce(&display_map).unwrap_or_default());
    Ok(sum)
}

impl FromStr for Record {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let (patterns, outputs) = value
            .split_once(" | ")
            .ok_or_else(|| format!("unknown record `{value}`"))?;
        let parse = |input: &str| -> Vec<Chars> {
            input
                .trim()
                .split_ascii_whitespace()
                .map(|s| s.chars().collect::<Chars>())
                .collect::<Vec<_>>()
        };
        let pattern = parse(patterns);
        let output = parse(outputs);
        // the wires are looked up by these letters
        let is_segment = |ch: &char| ('a'..='g').contains(ch);
        if !pattern.iter().chain(&output).flatten().all(is_segment) {
            return Err(format!("unknown segment in `{value}`").into());
        }
        Ok(Self { pattern, output })
    }
}

impl Record {
    fn deduce(&self, display_map: &HashMap<usize, usize>) -> Option<usize> {
        let arr = "abcdefg".chars().collect::<Chars>();
        for mapping in PermutationIterator::from_array(&arr) {
            let is_valid = self
                .pattern
                .iter()
                .map(|x| transform(x, &mapping))
                .map(|x| bitmap(&x))
                .all(|x| display_map.contains_key(&x));
            if !is_valid {
                continue;
            }
            let result = self
                .output
                .iter()
                .map(|x| transform(x, &mapping))
                .map(|x| bitmap(&x))
                .filter_map(|x| display_map.get(&x))
                .fold(0usize, |acc, x| acc * 10 + *x);
            return Some(result);
        }
        None
    }
}

fn transform(input: &Chars, map: &[char]) -> Chars {
    input
        .iter()
        .map(|ch| {
            let idx = (*ch as u8 - b'a') as usize;
            map[idx]
        })
        .collect()
}

fn display_mapping() -> HashMap<usize, usize> {
    #[rustfmt::skip]
    let segments = [
    "abcefg",
    "cf",
    "acdeg",
    "acdfg",
    "bcdf",
    "abdfg",
    "abdefg",
    "acf",
    "abcdefg",
    "abcdfg",
    ];
    segments
        .iter()
        .map(|s| bitmap(&s.chars().collect::<Chars>()))
        .enumerate()
        .map(|(num, set)| (set, num))
        .collect::<HashMap<_, _>>()
}

fn bitmap(value: &[char]) -> usize {
    // abcdefg
    // 6543210
    value.iter().fold(0, |acc, ch| {
        let shift = match ch {
            'a' => 6,
            'b' => 5,
            'c' => 4,
            'd' => 3,
            'e' => 2,
            'f' => 1,
            'g' => 0,
            _ => panic!("unexpected value"),
        };
        acc | (1 << shift)
    })
}
