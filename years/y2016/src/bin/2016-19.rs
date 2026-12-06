use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 19: An Elephant Named Joseph", parse, part1, part2)
}

fn parse(input: &str) -> Result<usize> {
    let elves = input.trim_end().parse::<usize>()?;
    if elves == 0 {
        return Err("at least one elf is expected".into());
    }
    Ok(elves)
}

fn part1(&elves: &usize) -> Result<usize> {
    // https://en.wikipedia.org/wiki/Josephus_problem
    let prev = elves - (elves.next_power_of_two() >> 1);
    Ok(2 * prev + 1)
}

fn part2(&elves: &usize) -> Result<usize> {
    // this solved by https://www.youtube.com/watch?v=5Zqs6e5DwWQ
    let mut i = 1;
    while 3 * i < elves {
        i *= 3;
    }
    i = if elves < 2 * i {
        elves - i
    } else {
        2 * elves - 3 * i
    };
    Ok(i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        let res = part1(&5)?;
        assert_eq!(res, 3);
        Ok(())
    }

    #[test]
    fn example2() -> Result<()> {
        let res = part2(&5)?;
        assert_eq!(res, 2);
        Ok(())
    }
}
