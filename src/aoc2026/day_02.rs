use crate::solution::Solution;

use std::{collections::HashMap, io};

const PATTERN: &[u8] = b"roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";
const PATTERN_LEN: usize = PATTERN.len();

fn calc_distance(ptr: &mut usize, target: u8) -> usize {
    let mut distance = 0usize;
    loop {
        *ptr = (*ptr + 1) % PATTERN_LEN;
        distance += 1;
        if PATTERN[*ptr] == target {
            return distance;
        }
    }
}

type FrequencyMap = HashMap<u8, usize>;
type DestinationMap = HashMap<Target, Destination>;

fn make_destination_map(freq_map: &FrequencyMap) -> DestinationMap {
    let mut dist_map = HashMap::new();
    for instr in freq_map.keys() {
        for p in 0..PATTERN_LEN {
            let mut ptr = p;
            let d = calc_distance(&mut ptr, *instr);

            let key = Target {
                target: *instr,
                position: p,
            };

            let value = Destination {
                distance: d,
                position: ptr,
            };
            dist_map.insert(key, value);
        }
    }
    dist_map
}

#[derive(Debug, Hash, Eq, PartialEq)]
struct Target {
    position: usize,
    target: u8,
}

#[derive(Debug, Clone)]
struct Destination {
    position: usize,
    distance: usize,
}

struct Selection {
    target: u8,
    destination: Destination,
}

pub struct AoC2026_02 {
    input: Vec<u8>,
}

impl AoC2026_02 {
    pub fn new() -> io::Result<Self> {
        let data = std::fs::read_to_string("input/aoc2026_02")?;
        Ok(Self::parse_data(&data))
    }

    fn parse_data(data: &str) -> Self {
        let input = data.trim().bytes().collect::<Vec<_>>();
        Self { input }
    }
}

impl Solution for AoC2026_02 {
    fn part_one(&self) -> String {
        let mut ptr = 0usize;
        let mut distance = 0usize;

        assert!(self.input.iter().all(|b| PATTERN.contains(b)));

        for target in &self.input {
            distance += calc_distance(&mut ptr, *target);
        }

        distance.to_string()
    }

    fn part_two(&self) -> String {
        let mut freq_map = FrequencyMap::new();
        for instr in self.input.iter() {
            let entry = freq_map.entry(*instr).or_default();
            *entry += 1;
        }

        let dist_map = make_destination_map(&freq_map);

        let mut total = 0;
        let mut row = 0;
        loop {
            let mut selected: Option<Selection> = None;

            let mut best = 0;
            for target in freq_map.keys() {
                let key = Target {
                    target: *target,
                    position: row,
                };
                let Some(dest) = dist_map.get(&key) else {
                    continue;
                };

                if dest.distance > best {
                    best = dest.distance;
                    let sel = Selection {
                        target: *target,
                        destination: dest.clone(),
                    };
                    selected = Some(sel);
                }
            }

            let Some(sel) = selected else {
                break;
            };

            total += sel.destination.distance;
            row = sel.destination.position;

            let entry = freq_map.entry(sel.target).or_default();
            *entry = entry.saturating_sub(1);
            if *entry == 0 {
                freq_map.remove(&sel.target);
            }
        }

        total.to_string()
    }

    fn description(&self) -> String {
        "Day 2: Fulminating Farmland".to_string()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn aoc2026_02_input_load_test() -> io::Result<()> {
        let sol = make_solution()?;
        assert!(!sol.input.is_empty());
        Ok(())
    }

    #[test]
    fn aoc2026_02_correctness_part_1() -> io::Result<()> {
        let sol = make_solution()?;
        assert_eq!(sol.part_one(), "3756");
        Ok(())
    }

    #[test]
    fn aoc2026_02_correctness_part_2() -> io::Result<()> {
        let sol = make_solution()?;
        assert_eq!(sol.part_two(), "6247");
        Ok(())
    }

    fn make_solution() -> io::Result<AoC2026_02> {
        AoC2026_02::new()
    }
}
