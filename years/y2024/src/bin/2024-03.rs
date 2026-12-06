use regex::Regex;

use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 3: Mull It Over", launcher::text, part1, part2)
}

fn part1(memory: &str) -> Result<i32> {
    Regex::new(r"mul\(\d*,\d*\)")
        .expect("regex format isn't valid")
        .find_iter(memory)
        .map(|s| mul(s.as_str()))
        .sum()
}

fn part2(memory: &str) -> Result<i32> {
    let sum = Regex::new(r"mul\(\d*,\d*\)|do\(\)|don't\(\)")
        .expect("regex format isn't valid")
        .find_iter(memory)
        .map(|s| s.as_str())
        .try_fold((0, true), |acc, value| -> Result<_> {
            let sum = acc.0;
            let doable = acc.1;
            if value == "don't()" {
                return Ok((sum, false));
            }
            if value == "do()" {
                return Ok((sum, true));
            }
            if doable {
                return Ok((sum + mul(value)?, true));
            }
            Ok(acc)
        })?
        .0;
    Ok(sum)
}

fn mul(s: &str) -> Result<i32> {
    let unknown = || format!("unknown instruction `{s}`");
    let (a, b) = s[4..s.len() - 1].split_once(',').ok_or_else(unknown)?;
    let a = a.parse::<i32>().map_err(|_| unknown())?;
    let b = b.parse::<i32>().map_err(|_| unknown())?;
    Ok(a * b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let memory = r"xmul(2,4)%&mul[3,7]!@^do_not_mul(5,5)+mul(32,64]then(mul(11,8)mul(8,5))";
        assert_eq!(part1(memory)?, 161);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let memory = r"xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))";
        assert_eq!(part2(memory)?, 48);
        Ok(())
    }
}
