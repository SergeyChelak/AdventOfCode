use algo::Point2d;
use launcher::{ExitCode, Result};

use std::collections::HashMap;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 4: Giant Squid", parse, part1, part2)
}

type Int = isize;
type Position = Point2d<usize>;

#[derive(Clone)]
struct Board {
    data: HashMap<Int, Position>,
    marked: HashMap<Int, bool>,
    filled_rows_count: Vec<usize>,
    filled_cols_count: Vec<usize>,
}

impl FromStr for Board {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let mut data = HashMap::<Int, Position>::new();
        let mut marked = HashMap::<Int, bool>::new();
        let mut rows = 0usize;
        let mut cols = 0usize;
        for (row, line) in value.split('\n').enumerate() {
            rows = rows.max(row);
            for (col, token) in line.split_ascii_whitespace().enumerate() {
                cols = cols.max(col);
                let value = token
                    .parse::<Int>()
                    .map_err(|_| format!("board values must be integer: `{token}`"))?;
                let pos = Position::new(col, row);
                data.insert(value, pos);
                marked.insert(value, false);
            }
        }
        Ok(Self {
            data,
            marked,
            filled_rows_count: vec![0; rows + 1],
            filled_cols_count: vec![0; cols + 1],
        })
    }
}

impl Board {
    fn put(&mut self, value: Int) {
        let (Some(pos), Some(marked)) = (
            self.data.get(&value).cloned(),
            self.marked.get(&value).copied(),
        ) else {
            return;
        };
        if marked {
            return;
        }
        self.marked.insert(value, true);
        self.filled_rows_count[pos.y] += 1;
        self.filled_cols_count[pos.x] += 1;
    }

    fn is_bingo(&self) -> bool {
        self.filled_rows_count.contains(&5) || self.filled_cols_count.contains(&5)
    }

    fn unmarked_sum(&self) -> Int {
        self.marked
            .iter()
            .filter(|(_, v)| !**v)
            .map(|(k, _)| *k)
            .sum()
    }
}

struct Bingo {
    numbers: Vec<Int>,
    boards: Vec<Board>,
}

fn parse(data: &str) -> Result<Bingo> {
    let sections = data.split("\n\n").collect::<Vec<_>>();
    let numbers = parse_numbers(sections[0])?;
    let boards = sections
        .into_iter()
        .skip(1)
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(str::parse)
        .collect::<Result<Vec<_>>>()?;

    Ok(Bingo { numbers, boards })
}

fn parse_numbers(input: &str) -> Result<Vec<Int>> {
    input
        .split(',')
        .map(|x| {
            x.parse::<Int>()
                .map_err(|_| format!("invalid numbers format: `{x}`").into())
        })
        .collect()
}

fn part1(bingo: &Bingo) -> Result<Int> {
    let mut boards = bingo.boards.clone();
    for value in bingo.numbers.iter() {
        for board in boards.iter_mut() {
            board.put(*value);
            if board.is_bingo() {
                return Ok(board.unmarked_sum() * *value);
            }
        }
    }
    Err("no board wins".into())
}

fn part2(bingo: &Bingo) -> Result<Int> {
    let mut boards = bingo.boards.clone();
    let mut result = 0;
    for value in bingo.numbers.iter() {
        let mut wins = 0;
        for board in boards.iter_mut() {
            board.put(*value);
            let mut tmp = 0;
            if board.is_bingo() {
                wins += 1;
                tmp = if wins == 1 {
                    board.unmarked_sum() * *value
                } else {
                    0
                };
            }
            if wins == 1 {
                result = tmp;
            }
        }
        boards.retain(|b| !b.is_bingo());
    }
    Ok(result)
}
