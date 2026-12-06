use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run(
        "Day 5: A Maze of Twisty Trampolines, All Alike",
        parse,
        part1,
        part2,
    )
}

fn parse(input: &str) -> Result<Vec<i32>> {
    let jumps = input
        .lines()
        .map(|s| {
            s.parse::<i32>()
                .map_err(|_| format!("integer value is expected instead of `{s}`").into())
        })
        .collect::<Result<Vec<i32>>>()?;
    if jumps.is_empty() {
        return Err("no jumps".into());
    }
    Ok(jumps)
}

fn part1(jumps: &[i32]) -> Result<usize> {
    Ok(do_jumps(jumps, |v| v + 1))
}

fn part2(jumps: &[i32]) -> Result<usize> {
    Ok(do_jumps(jumps, |v| if v > 2 { v - 1 } else { v + 1 }))
}

#[allow(clippy::comparison_chain)]
fn do_jumps(jumps: &[i32], modifier: impl Fn(i32) -> i32) -> usize {
    let mut ptr = 0usize;
    let mut jumps = jumps.to_vec();
    let len = jumps.len();
    let mut steps = 0;
    loop {
        let val = jumps[ptr];
        jumps[ptr] = modifier(val);
        steps += 1;
        if val > 0 {
            ptr += val as usize;
            if ptr >= len {
                break;
            }
        } else if val < 0 {
            let val = (-val) as usize;
            if val > ptr {
                break;
            }
            ptr -= val;
        }
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        let jumps = [0, 3, 0, 1, -3];
        assert_eq!(part1(&jumps)?, 5);
        Ok(())
    }
}
