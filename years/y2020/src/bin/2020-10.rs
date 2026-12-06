use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 10: Adapter Array", parse, part1, part2)
}

type Int = usize;

fn parse(input: &str) -> Result<Vec<Int>> {
    let lines = input.lines().collect::<Vec<_>>();
    let adapters: Vec<Int> = algo::parse(&lines)?;
    if adapters.contains(&0) {
        return Err("an adapter of 0 jolts".into());
    }
    Ok(adapters)
}

fn part1(adapters: &[Int]) -> Result<usize> {
    let mut arr = adapters.to_vec();
    arr.push(0);
    arr.sort();
    let (mut d1, mut d3) = (0, 1);
    for w in arr.windows(2) {
        match w[1] - w[0] {
            1 => d1 += 1,
            3 => d3 += 1,
            _ => continue,
        }
    }
    Ok(d1 * d3)
}

fn part2(adapters: &[Int]) -> Result<usize> {
    let mut arr = adapters.to_vec();
    arr.sort();
    let device = arr.last().ok_or("no adapters")? + 3;
    arr.push(device);

    let mut map = HashMap::new();
    map.insert(0usize, 1usize);

    for val in arr.iter() {
        let mut count = 0;
        for step in 1..=3 {
            if *val < step {
                continue;
            }
            count += map.get(&(*val - step)).cloned().unwrap_or_default();
        }
        map.insert(*val, count);
    }

    map.get(&device)
        .copied()
        .ok_or("no arrangement reaches the device".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case2() -> Result<()> {
        let inp = ["16", "10", "15", "5", "1", "11", "7", "19", "6", "12", "4"];
        let adapters = parse(&inp.join("\n"))?;
        assert_eq!(part2(&adapters)?, 8);
        Ok(())
    }

    #[test]
    fn case2_1() -> Result<()> {
        let inp = [
            "28", "33", "18", "42", "31", "14", "46", "20", "48", "47", "24", "23", "49", "45",
            "19", "38", "39", "11", "1", "32", "25", "35", "8", "17", "7", "9", "4", "2", "34",
            "10", "3",
        ];
        let adapters = parse(&inp.join("\n"))?;
        assert_eq!(part2(&adapters)?, 19208);
        Ok(())
    }
}
