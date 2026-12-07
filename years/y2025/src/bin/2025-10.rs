use algo::linear::{self, Solution};
use itertools::Itertools;
use launcher::{ExitCode, Result};

use std::cmp::Reverse;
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
    Ok(parsing::lines(input)?)
}

fn part1(machines: &[MachineConfiguration]) -> Result<usize> {
    let presses = machines
        .iter()
        .filter_map(|x| indicator_setup_presses(x.indicators, &x.buttons))
        .sum::<usize>();
    Ok(presses)
}

fn part2(machines: &[MachineConfiguration]) -> Result<usize> {
    let mut presses = 0;
    for machine in machines {
        let fewest = fewest_joltage_presses(machine)?;
        presses += fewest.ok_or("the buttons of a machine cannot set its joltage")?;
    }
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
            parse_indicators(iter.next().ok_or("Empty str for machine configuration")?)?;
        let joltage = iter
            .next_back()
            .ok_or("Not enough data for machine config")?;
        let joltage = parse_csv(parsing::enclosed(joltage, '{', '}')?)?;
        let buttons = iter
            .map(|button| parse_csv(parsing::enclosed(button, '(', ')')?))
            .collect::<Result<Vec<_>>>()?;
        if buttons.iter().flatten().any(|x| *x >= joltage.len()) {
            return Err("a button without its joltage counter".into());
        }
        Ok(Self {
            indicators,
            buttons,
            joltage,
        })
    }
}

fn parse_csv(s: &str) -> Result<Vec<usize>> {
    Ok(parsing::list(s, ',')?)
}

fn parse_indicators(s: &str) -> Result<usize> {
    let lights = parsing::enclosed(s, '[', ']')?.chars();
    Ok(lights
        .rev()
        .fold(0usize, |acc, ch| acc << 1 | if ch == '#' { 1 } else { 0 }))
}

/// The fewest presses that bring every joltage counter to its level, if the buttons can do it.
fn fewest_joltage_presses(config: &MachineConfiguration) -> Result<Option<usize>> {
    // a button is pressed at most as many times as the lowest counter it feeds allows
    let limit = |button: &[usize]| {
        let counters = button.iter().map(|counter| config.joltage[*counter]);
        i64::try_from(counters.min().unwrap_or(0))
    };
    // the presses that the equations leave open are tried one by one, and it is the last
    // unknowns that stay open: so the buttons with the lowest limits go last
    let mut buttons = Vec::new();
    for button in &config.buttons {
        buttons.push((limit(button)?, button));
    }
    buttons.sort_by_key(|(limit, _)| Reverse(*limit));

    // an equation for every counter: the presses of the buttons that feed it add up to its joltage
    let mut equations = Vec::new();
    for (counter, joltage) in config.joltage.iter().enumerate() {
        let feeds = |(_, button): &(i64, &Vec<usize>)| i64::from(button.contains(&counter));
        let presses = buttons.iter().map(feeds).collect::<Vec<_>>();
        equations.push((presses, i64::try_from(*joltage)?));
    }

    // no total for presses below zero
    let total = |presses: Vec<i64>| -> Option<usize> {
        let presses = presses.into_iter().map(|count| usize::try_from(count).ok());
        presses.sum()
    };
    match linear::solve_exact(&equations)? {
        Solution::None => Ok(None),
        Solution::Unique(presses) => Ok(linear::whole_numbers(&presses)?.and_then(total)),
        Solution::Family(family) => {
            let open = family.free().iter().map(|button| 0..=buttons[*button].0);
            let mut fewest: Option<usize> = None;
            for presses in open.multi_cartesian_product() {
                if let Some(count) = family.whole_at(&presses)?.and_then(total) {
                    fewest = Some(fewest.map_or(count, |fewest| fewest.min(count)));
                }
            }
            Ok(fewest)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";

    #[test]
    fn example() -> Result<()> {
        let machines = parse(EXAMPLE)?;
        assert_eq!(part1(&machines)?, 7);
        assert_eq!(part2(&machines)?, 33);
        Ok(())
    }

    #[test]
    fn joltage_out_of_reach_is_an_error() -> Result<()> {
        // the only button feeds both counters, which must differ
        let machines = parse("[..] (0,1) {1,2}")?;
        assert!(part2(&machines).is_err());
        Ok(())
    }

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
