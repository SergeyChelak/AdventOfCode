use launcher::{ExitCode, Result};

use std::collections::HashMap;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 14: Docking Data", parse, part1, part2)
}

type Int = usize;

struct Group {
    mask: String,
    collection: Vec<(usize, Int)>,
}

impl FromStr for Group {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let elems = value.trim().split('\n').collect::<Vec<_>>();

        let mask = elems[0];
        if mask.len() > Int::BITS as usize {
            return Err(format!("mask `{mask}` has more bits than a value").into());
        }
        if elems.len() <= 1 {
            return Err(format!("no memory writes after mask `{mask}`").into());
        }

        let mut collection = Vec::new();

        for row in elems[1..].iter() {
            let row = row.trim();
            let unknown = || format!("unknown memory write `{row}`");
            let (index, v) = row
                .strip_prefix("mem[")
                .and_then(|rest| rest.split_once("] = "))
                .ok_or_else(unknown)?;
            let index = index.parse::<usize>().map_err(|_| unknown())?;
            let v = v.parse::<Int>().map_err(|_| unknown())?;

            collection.push((index, v));
        }

        Ok(Self {
            mask: mask.to_string(),
            collection,
        })
    }
}

fn apply_bit_mask(mask: &str, value: Int) -> Int {
    mask.chars()
        .rev()
        .enumerate()
        .fold(value, |value, (idx, val)| {
            let x = 1 << idx;
            match val {
                '0' => value & !x,
                '1' => value | x,
                _ => value,
            }
        })
}

fn fill(mask: &[char], bit: usize, acc: usize, value: Int, mem: &mut HashMap<usize, Int>) {
    if bit == mask.len() {
        mem.insert(acc, value);
        return;
    }

    let (set, remove) = match mask[bit] {
        '0' => (false, false),
        '1' => (true, false),
        _ => (true, true),
    };

    if !set && !remove {
        fill(mask, bit + 1, acc, value, mem);
        return;
    }

    let x = 1 << bit;
    if set {
        fill(mask, bit + 1, acc | x, value, mem);
    }
    if remove {
        fill(mask, bit + 1, acc & !x, value, mem);
    }
}

fn parse(data: &str) -> Result<Vec<Group>> {
    data.split("mask = ")
        .filter(|x| !x.is_empty())
        .map(str::parse)
        .collect()
}

fn values_sum(groups: &[Group], mem_fill: impl Fn(&Group, &mut HashMap<usize, Int>)) -> usize {
    let mut memory = HashMap::<usize, Int>::new();
    for group in groups.iter() {
        mem_fill(group, &mut memory);
    }
    memory.values().sum::<usize>()
}

fn part1(groups: &[Group]) -> Result<usize> {
    Ok(values_sum(groups, |group, memory| {
        for (key, val) in &group.collection {
            memory.insert(*key, apply_bit_mask(&group.mask, *val));
        }
    }))
}

fn part2(groups: &[Group]) -> Result<usize> {
    Ok(values_sum(groups, |group, memory| {
        let mask = group.mask.chars().rev().collect::<Vec<_>>();
        for (idx, val) in group.collection.iter() {
            fill(&mask, 0, *idx, *val, memory);
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case2() -> Result<()> {
        let data = "mask = 000000000000000000000000000000X1001X
        mem[42] = 100
        mask = 00000000000000000000000000000000X0XX
        mem[26] = 1";
        let groups = parse(data)?;
        assert_eq!(part2(&groups)?, 208);
        Ok(())
    }
}
