use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 18: Like a Rogue", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<bool>> {
    let row = input.trim().chars().map(|ch| ch == '.').collect();
    Ok(row)
}

fn part1(first_row: &[bool]) -> Result<usize> {
    Ok(safe_cells_count(first_row, 40))
}

fn part2(first_row: &[bool]) -> Result<usize> {
    Ok(safe_cells_count(first_row, 400000))
}

fn safe_cells_count(first_row: &[bool], rows: usize) -> usize {
    let mut row = first_row.to_vec();
    let mut count = 0;
    for _ in 0..rows {
        count += row.iter().filter(|&item| *item).count();
        row = next_row(&row);
    }
    count
}

fn next_row(row: &[bool]) -> Vec<bool> {
    let len = row.len();
    let mut next = vec![false; len];
    for i in 0..len {
        let left = if i > 0 { row[i - 1] } else { true };
        let right = if i < len - 1 { row[i + 1] } else { true };
        let is_trap = !left && right || left && !right;
        next[i] = !is_trap;
    }
    next
}
