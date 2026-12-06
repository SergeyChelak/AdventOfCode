use algo::Vec2;
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 6: Trash Compactor", parse, part1, part2)
}

type Int = usize;

fn parse(input: &str) -> Result<Vec2<String>> {
    let lines = input.lines().collect::<Vec<_>>();
    let [_, .., operations] = lines.as_slice() else {
        return Err("lines of numbers and a line of operations are expected".into());
    };
    let mut columns = Vec::new();
    let ranges = column_ranges(operations);
    for window in ranges.windows(2) {
        let start = window[0];
        let end = window[1];
        let column = lines
            .iter()
            .map(|s| s.get(start..end).map(str::to_string))
            .collect::<Option<Vec<_>>>()
            .ok_or("lines of different length")?;
        columns.push(column);
    }
    Ok(columns)
}

fn compute(columns: &Vec2<String>, transform: impl Fn(usize) -> Result<Vec<Int>>) -> Result<Int> {
    let add: Block = |a, b| a + b;
    let mul: Block = |a, b| a * b;
    let mut result = 0;
    for (idx, column) in columns.iter().enumerate() {
        let op = column.last().ok_or("empty column")?.trim();
        let (initial, block) = match op {
            "+" => (0, add),
            "*" => (1, mul),
            _ => return Err(format!("unexpected operation {op}").into()),
        };
        let items = transform(idx)?;
        result += items.into_iter().fold(initial, block);
    }
    Ok(result)
}

type Block = fn(Int, Int) -> Int;

fn part1(columns: &Vec2<String>) -> Result<Int> {
    compute(columns, |col| {
        columns[col]
            .iter()
            .take(columns[col].len() - 1)
            .map(|s| s.trim())
            .map(|s| {
                s.parse::<Int>()
                    .map_err(|_| format!("Failed to parse {s}").into())
            })
            .collect()
    })
}

fn part2(columns: &Vec2<String>) -> Result<Int> {
    compute(columns, |col| {
        let items = columns[col]
            .iter()
            .take(columns[col].len() - 1)
            .map(|s| s.chars().rev().collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let mut result = Vec::new();
        let width = items[0].len();
        for i in 0..width {
            let value = items
                .iter()
                .map(|arr| arr[i])
                .filter_map(|ch| ch.to_digit(10))
                .fold(0, |acc, val| acc * 10 + val as usize);
            if value > 0 {
                result.push(value);
            }
        }
        Ok(result)
    })
}

fn column_ranges(line: &str) -> Vec<usize> {
    #[derive(Clone, Copy)]
    enum State {
        NoPayload,
        Payload,
        OutOfPayload,
    }

    let mut result = vec![0usize];
    let mut state = State::NoPayload;
    for (idx, ch) in line.chars().enumerate() {
        let is_whitespace = ch.is_whitespace();
        match (state, is_whitespace) {
            (State::NoPayload, false) => {
                state = State::Payload;
            }
            (State::Payload, true) => {
                state = State::OutOfPayload;
            }
            (State::OutOfPayload, false) => {
                result.push(idx);
                state = State::Payload;
            }
            _ => {}
        }
    }
    result.push(line.len());
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_2() -> Result<()> {
        let input = [
            "123 328  51 64 ",
            " 45 64  387 23 ",
            "  6 98  215 314",
            "*   +   *   +  ",
        ];
        let columns = parse(&input.join("\n"))?;
        assert_eq!(part2(&columns)?, 3263827);
        Ok(())
    }
}
