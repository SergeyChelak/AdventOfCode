use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 2: Corruption Checksum", parse, part1, part2)
}

type Value = u32;
type Grid = Vec<Vec<Value>>;

fn checksum_min_max(grid: &Grid) -> Value {
    grid.iter()
        .map(|row| {
            let max = row.iter().max().expect("Row shouldn't be empty");
            let min = row.iter().min().expect("Row shouldn't be empty");
            max - min
        })
        .sum()
}

fn checksum_mod(grid: &Grid) -> Value {
    grid.iter()
        .map(|row| {
            let len = row.len();
            for i in 0..len - 1 {
                for j in i + 1..len {
                    let (a, b) = (row[i].min(row[j]), row[i].max(row[j]));
                    if b % a == 0 {
                        return b / a;
                    }
                }
            }
            0
        })
        .sum()
}

fn parse(input: &str) -> Result<Grid> {
    input
        .lines()
        .map(|line| {
            let row = line
                .split_whitespace()
                .map(parse_value)
                .collect::<Result<Vec<Value>>>()?;
            if row.is_empty() {
                return Err("row shouldn't be empty".into());
            }
            Ok(row)
        })
        .collect()
}

fn parse_value(token: &str) -> Result<Value> {
    match token.parse::<Value>() {
        // the values of a row are divided by each other
        Ok(0) => Err("zero value in a row".into()),
        Ok(value) => Ok(value),
        Err(_) => Err(format!("can't parse `{token}` value").into()),
    }
}

fn part1(grid: &Grid) -> Result<Value> {
    Ok(checksum_min_max(grid))
}

fn part2(grid: &Grid) -> Result<Value> {
    Ok(checksum_mod(grid))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksum() {
        let grid = vec![vec![5, 1, 9, 5], vec![7, 5, 3], vec![2, 4, 6, 8]];
        assert_eq!(checksum_min_max(&grid), 18)
    }
}
