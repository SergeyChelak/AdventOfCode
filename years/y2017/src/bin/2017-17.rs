use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 17: Spinlock", parse, part1, part2)
}

fn parse(input: &str) -> Result<usize> {
    Ok(input.trim_end().parse::<usize>()?)
}

fn part1(steps_count: &usize) -> Result<i32> {
    let mut buffer = Vec::new();
    buffer.push(0);
    let mut pos = 0usize;
    for val in 1..=2017 {
        let index = (pos + steps_count) % buffer.len() + 1;
        buffer.insert(index, val);
        pos = index;
    }
    let next = buffer
        .get(pos + 1)
        .ok_or("2017 is at the end of the buffer")?;
    Ok(*next)
}

fn part2(steps_count: &usize) -> Result<i32> {
    let mut pos = 0usize;
    let mut result = 0;
    for (len, val) in (1..).zip(1..=50000000) {
        let index = (pos + steps_count) % len + 1;
        pos = index;
        if pos == 1 {
            result = val;
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        assert_eq!(part1(&3)?, 638);
        Ok(())
    }
}
