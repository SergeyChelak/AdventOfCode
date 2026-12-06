use algo::remove_first_and_last;
use launcher::{ExitCode, Result};
use num_integer::lcm;

use std::collections::HashMap;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 8: Haunted Wasteland", parse, part1, part2)
}

struct Maneuver {
    left: String,
    right: String,
}

impl FromStr for Maneuver {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let (left, right) = remove_first_and_last(value)
            .split_once(", ")
            .ok_or_else(|| format!("unknown maneuver `{value}`"))?;
        Ok(Self {
            left: left.to_string(),
            right: right.to_string(),
        })
    }
}

struct Documents {
    map: HashMap<String, Maneuver>,
    route: String,
}

fn parse(input: &str) -> Result<Documents> {
    let lines = input.lines().collect::<Vec<_>>();
    if lines.len() < 2 || lines[0].is_empty() || !lines[1].is_empty() {
        return Err("a route and an empty line are expected before the map".into());
    }
    let map: HashMap<String, Maneuver> = lines
        .iter()
        .skip(2)
        .map(|s| {
            let (pos, maneuver) = s
                .split_once(" = ")
                .ok_or_else(|| format!("unknown map item `{s}`"))?;
            Ok((pos.to_string(), maneuver.parse()?))
        })
        .collect::<Result<_>>()?;
    for pos in map.values().flat_map(|m| [&m.left, &m.right]) {
        if !map.contains_key(pos) {
            return Err(format!("item not found {pos}").into());
        }
    }
    Ok(Documents {
        route: lines[0].to_string(),
        map,
    })
}

fn part1(documents: &Documents) -> Result<usize> {
    let mut steps = 0usize;
    let route = documents.route.chars().collect::<Vec<char>>();
    let len = route.len();
    let mut current = "AAA";
    loop {
        if current == "ZZZ" {
            break;
        }
        let Some(m) = documents.map.get(current) else {
            return Err(format!("item not found {current}").into());
        };
        current = if route[steps % len] == 'L' {
            &m.left
        } else {
            &m.right
        };
        steps += 1;
    }
    Ok(steps)
}

fn part2(documents: &Documents) -> Result<usize> {
    let route = documents.route.chars().collect::<Vec<char>>();
    let len = route.len();
    let cycle_info = documents
        .map
        .keys()
        .filter(|s| s.ends_with('A'))
        .map(|s| {
            let mut cur = s.as_str();
            let mut steps = 0usize;
            let mut initial = 0usize;
            let mut pass = 0;
            loop {
                let m = documents.map.get(cur).expect("Item not found (2)");
                cur = if route[steps % len] == 'L' {
                    &m.left
                } else {
                    &m.right
                };
                steps += 1;
                if cur.ends_with('Z') {
                    pass += 1;
                }
                if pass == 1 {
                    initial = steps;
                    pass = 2;
                }
                if pass == 3 {
                    break (initial, steps - initial);
                }
            }
        })
        .collect::<Vec<_>>();

    let result = cycle_info.iter().fold(1, |acc, (_, x)| lcm(acc, *x));
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex2() -> Result<()> {
        let lines = [
            "LR",
            "",
            "11A = (11B, XXX)",
            "11B = (XXX, 11Z)",
            "11Z = (11B, XXX)",
            "22A = (22B, XXX)",
            "22B = (22C, 22C)",
            "22C = (22Z, 22Z)",
            "22Z = (22B, 22B)",
            "XXX = (XXX, XXX)",
        ];
        let documents = parse(&lines.join("\n"))?;
        assert_eq!(part2(&documents)?, 6);
        Ok(())
    }
}
