use algo::remove_first_and_last;
use algo::simplex::solve_ilp_bnb;
use launcher::{ExitCode, Result};

use std::collections::{HashMap, VecDeque};
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 10: Factory", parse, part1, part2)
}

struct MachineConfiguration {
    indicators: usize,
    buttons: Vec<Vec<usize>>,
    joltage: Vec<usize>,
}

fn parse(input: &str) -> Result<Vec<MachineConfiguration>> {
    input.lines().map(str::parse).collect()
}

fn part1(machines: &[MachineConfiguration]) -> Result<usize> {
    let presses = machines
        .iter()
        .filter_map(|x| indicator_setup_presses(x.indicators, &x.buttons))
        .sum::<usize>();
    Ok(presses)
}

fn part2(machines: &[MachineConfiguration]) -> Result<usize> {
    let presses = machines
        .iter()
        .map(solve_lp)
        .map(|x| x as usize)
        .sum::<usize>();
    Ok(presses)
}

fn bitmap(arr: &[usize]) -> usize {
    arr.iter().fold(0, |acc, x| acc | (1 << *x))
}

fn indicator_setup_presses(target: usize, buttons: &[Vec<usize>]) -> Option<usize> {
    let bitmaps = buttons.iter().map(|arr| bitmap(arr)).collect::<Vec<_>>();
    let mut queue = VecDeque::new();
    queue.push_back(0usize);
    let mut count_map = HashMap::<usize, usize>::new();
    count_map.insert(0usize, 0);
    while let Some(state) = queue.pop_back() {
        let count = 1 + count_map.get(&state).expect("Value must be preserved");
        for bitmap in &bitmaps {
            let next = state ^ *bitmap;
            if count_map.contains_key(&next) {
                continue;
            }
            if next == target {
                return Some(count);
            }
            count_map.insert(next, count);
            queue.push_front(next);
        }
    }
    None
}

impl FromStr for MachineConfiguration {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let mut iter = value.split(' ');
        let indicators =
            parse_indicators(iter.next().ok_or("Empty str for machine configuration")?);
        let joltage = parse_csv(
            iter.next_back()
                .ok_or("Not enough data for machine config")?,
        )?;
        let buttons = iter.map(parse_csv).collect::<Result<Vec<_>>>()?;
        if buttons.iter().flatten().any(|x| *x >= joltage.len()) {
            return Err(format!("a button without its joltage counter in `{value}`").into());
        }
        Ok(Self {
            indicators,
            buttons,
            joltage,
        })
    }
}

fn parse_csv(s: &str) -> Result<Vec<usize>> {
    remove_first_and_last(s)
        .split(',')
        .map(|val| Ok(val.parse::<usize>()?))
        .collect()
}

fn parse_indicators(s: &str) -> usize {
    let mut iter = s.chars();
    iter.next();
    iter.next_back();
    iter.rev()
        .fold(0usize, |acc, ch| acc << 1 | if ch == '#' { 1 } else { 0 })
}

fn solve_lp(config: &MachineConfiguration) -> f64 {
    let num_goals = config.joltage.len();
    let num_buttons = config.buttons.len();

    let rows = 2 * num_goals + num_buttons;
    let cols = num_buttons + 1;

    let mut matrix = vec![vec![0.0; cols]; rows];

    for (j, row) in matrix.iter_mut().rev().take(num_buttons).enumerate() {
        row[j] = -1.0;
    }

    for (j, button) in config.buttons.iter().enumerate() {
        for &i in button {
            matrix[i][j] = 1.0;
            matrix[i + num_goals][j] = -1.0;
        }
    }

    for i in 0..num_goals {
        let val = config.joltage[i] as f64;
        matrix[i][cols - 1] = val;
        matrix[i + num_goals][cols - 1] = -val;
    }

    let obj_coeffs = vec![1.0; num_buttons];
    let val = solve_ilp_bnb(matrix, &obj_coeffs);
    val.round()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitmap_button_test() {
        assert_eq!(0b1000, bitmap(&[3]));
        assert_eq!(0b1010, bitmap(&[1, 3]));
        assert_eq!(0b101, bitmap(&[0, 2]));
    }

    #[test]
    fn parse_machine_config() -> Result<()> {
        let input = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}";
        let config = MachineConfiguration::from_str(input)?;
        assert_eq!(config.indicators, 0b110);
        assert_eq!(config.joltage, [3, 5, 4, 7]);
        assert_eq!(config.buttons.len(), 6);
        assert_eq!(config.buttons[0], [3]);
        assert_eq!(config.buttons[1], [1, 3]);
        assert_eq!(config.buttons[2], [2]);
        assert_eq!(config.buttons[3], [2, 3]);
        assert_eq!(config.buttons[4], [0, 2]);
        assert_eq!(config.buttons[5], [0, 1]);
        Ok(())
    }
}
