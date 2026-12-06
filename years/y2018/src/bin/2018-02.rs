use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 2: Inventory Management System", parse, part1, part2)
}

fn profile(s: &str) -> (usize, usize) {
    let mut char_count = [0usize; 26];
    s.chars().map(|ch| ch as u8 - b'a').for_each(|byte| {
        char_count[byte as usize] += 1;
    });
    let mut twice_rep = 0;
    let mut triple_rep = 0;
    char_count.iter().for_each(|x| match x {
        2 => twice_rep = 1,
        3 => triple_rep = 1,
        _ => {}
    });
    (twice_rep, triple_rep)
}

fn check_diff(a: &str, b: &str) -> Option<String> {
    let diff = a
        .chars()
        .zip(b.chars())
        .filter(|(x, y)| *x == *y)
        .map(|(ch, _)| ch)
        .collect::<String>();
    if a.len() - diff.len() == 1 {
        Some(diff)
    } else {
        None
    }
}

fn parse(input: &str) -> Result<Vec<String>> {
    input
        .lines()
        .map(|line| {
            if line.chars().all(|ch| ch.is_ascii_lowercase()) {
                Ok(line.to_string())
            } else {
                Err(format!("unexpected box id `{line}`").into())
            }
        })
        .collect()
}

fn part1(ids: &[String]) -> Result<usize> {
    let count = ids
        .iter()
        .map(|s| profile(s))
        .fold((0usize, 0usize), |acc, x| (acc.0 + x.0, acc.1 + x.1));
    Ok(count.0 * count.1)
}

fn part2(ids: &[String]) -> Result<String> {
    for (i, a) in ids.iter().enumerate() {
        for (_, b) in ids.iter().enumerate().skip(i) {
            if let Some(str) = check_diff(a, b) {
                return Ok(str);
            }
        }
    }
    Err("no two box ids differ by one letter".into())
}
