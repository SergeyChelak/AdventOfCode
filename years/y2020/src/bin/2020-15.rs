use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 15: Rambunctious Recitation", parse, part1, part2)
}

type Int = usize;

struct Turn {
    current: usize,
    previous: Option<usize>,
}

impl Turn {
    fn initial(value: Int) -> Self {
        Self {
            current: value,
            previous: None,
        }
    }

    fn distance(&self) -> usize {
        let Some(prev) = self.previous else {
            return 0;
        };
        self.current - prev
    }
}

type StoreData = HashMap<Int, Turn>;

struct Store {
    data: StoreData,
    last: Int,
    turns: usize,
}

impl Store {
    fn new(initial: &[Int]) -> Result<Self> {
        if initial.is_empty() {
            return Err("no starting numbers".into());
        }
        let mut last = 0;

        let mut data = StoreData::new();
        let mut turns = 0;
        for (i, val) in initial.iter().enumerate() {
            if data.contains_key(val) {
                return Err(format!("starting number {val} is repeated").into());
            }
            data.insert(*val, Turn::initial(i + 1));
            last = *val;
            turns += 1;
        }

        Ok(Self { data, last, turns })
    }

    fn next_turn(&mut self) {
        let turn = self
            .data
            .get(&self.last)
            .expect("Last element should be always present");
        let next = turn.distance();
        self.push(next);
    }

    fn push(&mut self, value: Int) {
        self.turns += 1;
        self.last = value;

        let Some(turn) = self.data.get_mut(&value) else {
            self.data.insert(value, Turn::initial(self.turns));
            return;
        };

        turn.previous = Some(turn.current);
        turn.current = self.turns;
    }
}

fn parse(data: &str) -> Result<Vec<Int>> {
    data.split(",")
        .map(|s| s.trim())
        .map(|x| {
            x.parse::<Int>()
                .map_err(|_| format!("invalid starting number `{x}`").into())
        })
        .collect()
}

fn spoken_number(numbers: &[Int], index: usize) -> Result<Int> {
    let mut store = Store::new(numbers)?;
    while store.turns < index {
        store.next_turn();
    }
    Ok(store.last)
}

fn part1(numbers: &[Int]) -> Result<Int> {
    spoken_number(numbers, 2020)
}

fn part2(numbers: &[Int]) -> Result<Int> {
    spoken_number(numbers, 30000000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases1() -> Result<()> {
        let data = [
            ("1,3,2", 1),
            ("2,1,3", 10),
            ("1,2,3", 27),
            ("2,3,1", 78),
            ("3,2,1", 438),
            ("3,1,2", 1836),
        ];
        for (inp, out) in data {
            let numbers = parse(inp)?;
            assert_eq!(part1(&numbers)?, out);
        }
        Ok(())
    }
}
