use algo::Grid;
use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 11: Dumbo Octopus", parse, part1, part2)
}

type Int = u32;
type EnergyLevels = Grid<Int, usize>;

fn parse(input: &str) -> Result<EnergyLevels> {
    input.parse::<Grid<char, usize>>()?.try_map(|ch| {
        ch.to_digit(10)
            .ok_or_else(|| format!("input must be digits only: `{ch}`").into())
    })
}

fn part1(energy_levels: &EnergyLevels) -> Result<usize> {
    let mut matrix = energy_levels.clone();
    let mut acc = 0;
    for _ in 0..100 {
        acc += simulate(&mut matrix);
    }
    Ok(acc)
}

fn part2(energy_levels: &EnergyLevels) -> Result<usize> {
    let mut matrix = energy_levels.clone();
    for step in 1..usize::MAX {
        let flashes = simulate(&mut matrix);
        if flashes == matrix.len() {
            return Ok(step);
        }
    }
    Err("the octopuses never flash simultaneously".into())
}

fn simulate(energy_levels: &mut EnergyLevels) -> usize {
    let mut flashes = HashSet::new();

    for (point, val) in energy_levels.iter_mut() {
        *val += 1;
        if *val > 9 {
            flashes.insert(point);
        }
    }

    let mut seen = HashSet::new();
    while !flashes.is_empty() {
        let mut new_flashes = HashSet::new();
        for p in flashes.into_iter() {
            if seen.contains(&p) {
                continue;
            }
            let adjacent = energy_levels
                .neighbors_with_diagonals(p)
                .map(|(adj, _)| adj)
                .collect::<Vec<_>>();
            for adj in adjacent {
                energy_levels[adj] += 1;
                if energy_levels[adj] > 9 {
                    new_flashes.insert(adj);
                }
            }
            seen.insert(p);
        }
        flashes = new_flashes;
    }
    for p in seen.iter() {
        energy_levels[*p] = 0;
    }
    seen.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 1656);
        Ok(())
    }

    fn example() -> Result<EnergyLevels> {
        let lines = [
            "5483143223",
            "2745854711",
            "5264556173",
            "6141336146",
            "6357385478",
            "4167524645",
            "2176841721",
            "6882881134",
            "4846848554",
            "5283751526",
        ];
        parse(&lines.join("\n"))
    }
}
