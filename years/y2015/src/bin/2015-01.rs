use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 1: Not Quite Lisp", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<char>> {
    Ok(input.trim_end().chars().collect())
}

fn floor_changes(instructions: &[char]) -> impl Iterator<Item = i32> + '_ {
    instructions
        .iter()
        .map(|ch| if *ch == '(' { 1 } else { -1 })
}

fn part1(instructions: &[char]) -> Result<i32> {
    Ok(floor_changes(instructions).sum::<i32>())
}

fn part2(instructions: &[char]) -> Result<usize> {
    let mut level = 0;
    let mut index: Option<usize> = None;
    for (i, val) in floor_changes(instructions).enumerate() {
        level += val;
        if level == -1 {
            index = Some(1 + i);
            break;
        }
    }
    index.ok_or("the basement is never entered".into())
}
