use algo::Vec2;
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 4: Ceres Search", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec2<char>> {
    let letters = input
        .lines()
        .map(|s| s.chars().collect::<Vec<char>>())
        .collect::<Vec2<char>>();
    if letters.iter().any(|row| row.len() != letters[0].len()) {
        return Err("lines of different length".into());
    }
    Ok(letters)
}

fn part1(letters: &Vec2<char>) -> Result<usize> {
    let mut total = 0;

    let directions = [
        (CounterState::Inc, CounterState::None),
        (CounterState::Dec, CounterState::None),
        (CounterState::None, CounterState::Inc),
        (CounterState::None, CounterState::Dec),
        (CounterState::Inc, CounterState::Inc),
        (CounterState::Inc, CounterState::Dec),
        (CounterState::Dec, CounterState::Inc),
        (CounterState::Dec, CounterState::Dec),
    ];

    for (row, arr) in letters.iter().enumerate() {
        for (col, val) in arr.iter().enumerate() {
            if *val != 'X' {
                continue;
            }
            total += directions
                .iter()
                .filter_map(|d| collect_string(letters, row, d.0, col, d.1))
                // .inspect(|val| println!("{val}"))
                .filter(|s| s == "XMAS")
                .count();
        }
    }
    Ok(total)
}

fn part2(letters: &Vec2<char>) -> Result<usize> {
    let mut total = 0;
    for (row, arr) in letters.iter().enumerate() {
        if row == 0 || row == letters.len() - 1 {
            continue;
        }
        for (col, val) in arr.iter().enumerate() {
            if col == 0 || col == arr.len() - 1 {
                continue;
            }
            if *val != 'A' {
                continue;
            }
            if is_x_pattern(letters, row, col) {
                total += 1;
            }
        }
    }
    Ok(total)
}

#[derive(Debug, Clone, Copy)]
enum CounterState {
    None,
    Inc,
    Dec,
}

fn collect_string(
    arr: &Vec2<char>,
    mut row: usize,
    row_state: CounterState,
    mut col: usize,
    col_state: CounterState,
) -> Option<String> {
    let mut output = Vec::new();

    let modify = |val: usize, max_val: usize, modifier: CounterState| -> Option<usize> {
        match modifier {
            CounterState::None => Some(val),
            CounterState::Dec if val > 0 => Some(val - 1),
            CounterState::Inc if val < max_val - 1 => Some(val + 1),
            _ => None,
        }
    };
    output.push(arr[row][col]);
    for _ in 0..3 {
        row = modify(row, arr.len(), row_state)?;
        col = modify(col, arr[row].len(), col_state)?;
        output.push(arr[row][col]);
    }
    Some(output.iter().collect::<String>())
}

fn is_x_pattern(arr: &Vec2<char>, row: usize, col: usize) -> bool {
    let up_left = arr[row - 1][col - 1];
    let up_right = arr[row - 1][col + 1];
    let down_left = arr[row + 1][col - 1];
    let down_right = arr[row + 1][col + 1];
    let check = |a: char, b: char| -> bool { a == 'M' && b == 'S' || b == 'M' && a == 'S' };
    check(up_left, down_right) && check(up_right, down_left)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let letters = example()?;
        assert_eq!(part1(&letters)?, 18);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let letters = example()?;
        assert_eq!(part2(&letters)?, 9);
        Ok(())
    }

    fn example() -> Result<Vec2<char>> {
        let input = [
            "MMMSXXMASM",
            "MSAMXMSMSA",
            "AMXSXMAAMM",
            "MSAMASMSMX",
            "XMASAMXAMM",
            "XXAMMXXAMA",
            "SMSMSASXSS",
            "SAXAMASAAA",
            "MAMMMXMMMM",
            "MXMXAXMASX",
        ];
        parse(&input.join("\n"))
    }
}
