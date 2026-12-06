use launcher::{ExitCode, Result};

use std::collections::HashMap;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 6: Universal Orbit Map", parse, part1, part2)
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Element {
    center: String,
    orbit: String,
}

impl FromStr for Element {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let (center, orbit) = value
            .split_once(')')
            .ok_or_else(|| format!("unknown orbit `{value}`"))?;
        Ok(Self {
            center: center.to_string(),
            orbit: orbit.to_string(),
        })
    }
}

fn parse(input: &str) -> Result<Vec<Element>> {
    input.lines().map(str::parse).collect()
}

fn part1(elements: &[Element]) -> Result<usize> {
    Ok(orbit_count(elements))
}

fn part2(elements: &[Element]) -> Result<usize> {
    let map = make_distance_map(elements);
    let restore_path = |target: &str| -> Vec<String> {
        let mut current = target;
        let mut output = Vec::<String>::new();
        while let Some(info) = map.get(current) {
            output.push(info.prev.clone());
            current = &info.prev;
        }
        output
    };

    let mut you_path = restore_path("YOU");
    let mut san_path = restore_path("SAN");
    while let (Some(you_last), Some(san_last)) = (you_path.last(), san_path.last()) {
        if you_last != san_last {
            break;
        };
        _ = you_path.pop();
        _ = san_path.pop();
    }

    Ok(you_path.len() + san_path.len())
}

fn orbit_count(input: &[Element]) -> usize {
    let length = make_distance_map(input);
    length.values().map(|x| x.length).sum::<usize>()
}

struct DistanceInfo {
    length: usize,
    prev: String,
}

impl Default for DistanceInfo {
    fn default() -> Self {
        Self {
            length: 0,
            prev: "".to_string(),
        }
    }
}

fn make_distance_map(input: &[Element]) -> HashMap<String, DistanceInfo> {
    let mut distances = HashMap::<String, DistanceInfo>::new();
    let links = make_map(input);
    let mut queue = vec!["COM".to_string()];
    while let Some(node) = queue.pop() {
        let Some(orbits) = links.get(&node) else {
            // leaf node, do nothing
            continue;
        };
        let dist = distances.get(&node).map(|x| x.length).unwrap_or(0);
        for orbit in orbits {
            let info = DistanceInfo {
                length: dist + 1,
                prev: node.clone(),
            };
            distances.insert(orbit.clone(), info);
            queue.push(orbit.clone());
        }
    }
    distances
}

fn make_map(input: &[Element]) -> HashMap<String, Vec<String>> {
    let mut map = HashMap::<String, Vec<String>>::new();
    for elem in input {
        let entry = map.entry(elem.center.clone()).or_default();
        entry.push(elem.orbit.clone());
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let lines = [
            "COM)B", "B)C", "C)D", "D)E", "E)F", "B)G", "G)H", "D)I", "E)J", "J)K", "K)L",
        ];
        let elements = parse(&lines.join("\n"))?;
        assert_eq!(part1(&elements)?, 42);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let lines = [
            "COM)B", "B)C", "C)D", "D)E", "E)F", "B)G", "G)H", "D)I", "E)J", "J)K", "K)L", "K)YOU",
            "I)SAN",
        ];
        let elements = parse(&lines.join("\n"))?;
        assert_eq!(part2(&elements)?, 4);
        Ok(())
    }
}
