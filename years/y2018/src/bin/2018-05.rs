use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 5: Alchemical Reduction", parse, part1, part2)
}

const REGISTER_DISTANCE: u8 = 32;

fn react(input: &[char]) -> Vec<char> {
    let mut polymers = input.to_owned();
    loop {
        let count = polymers.len();
        let mut buffer: Vec<char> = Vec::new();
        let mut idx = 0;
        while idx < count {
            let cur = polymers[idx];
            if idx < count - 1 {
                let next = polymers[idx + 1];
                if (cur as u8).abs_diff(next as u8) == REGISTER_DISTANCE {
                    idx += 2;
                    continue;
                };
            }
            buffer.push(cur);
            idx += 1;
        }
        if count == buffer.len() {
            break;
        }
        polymers = buffer;
    }
    polymers
}

fn parse(input: &str) -> Result<Vec<char>> {
    let units = input
        .chars()
        .filter(|&x| x.is_alphabetic())
        .collect::<Vec<char>>();
    Ok(units)
}

fn part1(units: &[char]) -> Result<usize> {
    Ok(react(units).len())
}

fn part2(units: &[char]) -> Result<usize> {
    let mut shortest = usize::MAX;
    for ch in 'A'..='Z' {
        let polymer = units
            .iter()
            .filter(|&x| {
                let dist = (ch as u8).abs_diff(*x as u8);
                dist != 0 && dist != REGISTER_DISTANCE
            })
            .copied()
            .collect::<Vec<char>>();
        shortest = shortest.min(react(&polymer).len());
    }
    Ok(shortest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        let units = parse("dabAcCaCBAcCcaDA")?;
        assert_eq!(part1(&units)?, 10);
        Ok(())
    }
}
