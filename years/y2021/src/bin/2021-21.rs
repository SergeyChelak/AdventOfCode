use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 21: Dirac Dice", parse, part1, part2)
}

struct StartingPositions {
    first: usize,
    second: usize,
}

fn parse(input: &str) -> Result<StartingPositions> {
    let position = |s: &str| -> Result<usize> {
        let unknown = || format!("unknown starting position `{s}`");
        let (_, val) = s.split_once(": ").ok_or_else(unknown)?;
        Ok(val.parse::<usize>().map_err(|_| unknown())?)
    };
    let mut lines = input.lines();
    let (Some(first), Some(second)) = (lines.next(), lines.next()) else {
        return Err("starting positions of two players are expected".into());
    };
    Ok(StartingPositions {
        first: position(first)?,
        second: position(second)?,
    })
}

fn part1(start: &StartingPositions) -> Result<usize> {
    Ok(simulate(start.first, start.second))
}

fn part2(start: &StartingPositions) -> Result<usize> {
    let first = PlayerState::new(start.first);
    let second = PlayerState::new(start.second);
    let frequency_map = make_frequency_map();
    let stats = simulate_21(&frequency_map, &first, &second, 0, &mut Memo::new());
    Ok(stats[0].max(stats[1]))
}

#[derive(Clone, Hash, PartialEq, Eq)]
struct PlayerState {
    position: usize,
    score: usize,
}

impl PlayerState {
    fn new(position: usize) -> Self {
        Self { position, score: 0 }
    }

    fn moved_by(&self, value: usize) -> Self {
        let pos = self.position + value;
        let position = 1 + (pos - 1) % 10;
        assert!(position > 0 && position < 11);
        let score = self.score + position;
        Self { position, score }
    }
}

#[derive(Clone, Hash, PartialEq, Eq)]
struct Key {
    first: PlayerState,
    second: PlayerState,
    turn_idx: usize,
}

impl Key {
    fn new(first: &PlayerState, second: &PlayerState, turn_idx: usize) -> Self {
        Self {
            first: first.clone(),
            second: second.clone(),
            turn_idx,
        }
    }
}

type Memo = HashMap<Key, [usize; 2]>;
type FrequencyMap = HashMap<usize, usize>;

fn make_frequency_map() -> FrequencyMap {
    let mut f_map = FrequencyMap::new();
    for val1 in [1, 2, 3] {
        for val2 in [1, 2, 3] {
            for val3 in [1, 2, 3] {
                let key = val3 + val2 + val1;
                *f_map.entry(key).or_default() += 1;
            }
        }
    }
    f_map
}

fn simulate_21(
    frequency_map: &FrequencyMap,
    first: &PlayerState,
    second: &PlayerState,
    idx: usize,
    memo: &mut Memo,
) -> [usize; 2] {
    let mut wins = [0, 0];
    let opposite_idx = (idx + 1) % 2;
    {
        let arr = [first, second];
        if arr[opposite_idx].score >= 21 {
            wins[opposite_idx] += 1;
            return wins;
        }
    }

    let key = Key::new(first, second, idx);

    if let Some(result) = memo.get(&key) {
        return *result;
    }

    for (val, times) in frequency_map {
        let (f, s) = match idx {
            0 => (&first.moved_by(*val), second),
            1 => (first, &second.moved_by(*val)),
            _ => unreachable!(),
        };
        let tmp = simulate_21(frequency_map, f, s, opposite_idx, memo);
        wins[0] += tmp[0] * times;
        wins[1] += tmp[1] * times;
    }
    memo.insert(key, wins);
    wins
}

fn simulate(start_first: usize, start_second: usize) -> usize {
    let mut counter = 0;
    let mut next = move || -> usize {
        let v = counter % 100 + 1;
        counter += 1;
        v
    };

    let mut stats = [
        PlayerState::new(start_first),
        PlayerState::new(start_second),
    ];

    let mut ptr = 0;

    let mut rolls = 0;
    while stats.iter().all(|x| x.score < 1000) {
        let offset = next() + next() + next();
        stats[ptr] = stats[ptr].moved_by(offset);
        rolls += 3;
        ptr = (ptr + 1) % 2;
    }
    rolls * stats[0].score.min(stats[1].score)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() -> Result<()> {
        assert_eq!(part1(&example())?, 739785);
        Ok(())
    }

    #[test]
    fn case2() -> Result<()> {
        assert_eq!(part2(&example())?, 444356092776315);
        Ok(())
    }

    fn example() -> StartingPositions {
        StartingPositions {
            first: 4,
            second: 8,
        }
    }
}
