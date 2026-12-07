use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run(
        "Day 3: Perfectly Spherical Houses in a Vacuum",
        parse,
        part1,
        part2,
    )
}

fn parse(input: &str) -> Result<Vec<char>> {
    Ok(input.trim_end().chars().collect())
}

fn part1(directions: &[char]) -> Result<usize> {
    let mut coord = (0i32, 0i32);
    let mut set: HashSet<(i32, i32)> = HashSet::new();
    set.insert(coord);
    for ch in directions.iter() {
        let mut x = 0;
        let mut y = 0;
        match ch {
            '>' => x = 1,
            '<' => x = -1,
            '^' => y = 1,
            'v' => y = -1,
            _ => return Err(format!("unexpected value `{ch}`").into()),
        };
        coord.0 += x;
        coord.1 += y;
        set.insert(coord);
    }
    Ok(set.len())
}

fn part2(directions: &[char]) -> Result<usize> {
    let mut pos_santa = (0i32, 0i32);
    let mut pos_robo = pos_santa;
    let mut set: HashSet<(i32, i32)> = HashSet::new();
    set.insert(pos_santa);
    let mut is_santa = true;
    for ch in directions.iter() {
        let coord = if is_santa {
            &mut pos_santa
        } else {
            &mut pos_robo
        };
        match ch {
            '>' => coord.0 += 1,
            '<' => coord.0 -= 1,
            '^' => coord.1 += 1,
            'v' => coord.1 -= 1,
            _ => return Err(format!("unexpected value `{ch}`").into()),
        };
        set.insert(*coord);
        is_santa = !is_santa;
    }
    Ok(set.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pt1_case1() -> Result<()> {
        let result = part1(&['>'])?;
        assert_eq!(result, 2);
        Ok(())
    }

    #[test]
    fn pt1_case2() -> Result<()> {
        let result = part1(&['^', '>', 'v', '<'])?;
        assert_eq!(result, 4);
        Ok(())
    }

    #[test]
    fn pt1_case3() -> Result<()> {
        let result = part1(&['^', 'v', '^', 'v', '^', 'v', '^', 'v', '^', 'v'])?;
        assert_eq!(result, 2);
        Ok(())
    }
}
