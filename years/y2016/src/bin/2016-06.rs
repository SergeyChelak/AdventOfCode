use algo::Counter;
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 6: Signals and Noise", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<String>> {
    let lines = input.lines().map(str::to_string).collect::<Vec<_>>();
    let first = lines.first().ok_or("no messages")?;
    // the letters are counted per position of the first line
    for line in &lines {
        if !line.bytes().all(|byte| byte.is_ascii_lowercase()) {
            return Err(format!("only letters from a to z are expected in `{line}`").into());
        }
        if line.len() > first.len() {
            return Err(format!("`{line}` is longer than the first message").into());
        }
    }
    Ok(lines)
}

fn part1(lines: &[String]) -> Result<String> {
    Ok(correct_message(lines, <[char]>::first))
}

fn part2(lines: &[String]) -> Result<String> {
    Ok(correct_message(lines, <[char]>::last))
}

fn correct_message(lines: &[String], pick: impl Fn(&[char]) -> Option<&char>) -> String {
    let mut columns = vec![Counter::new(); lines[0].len()];
    for line in lines {
        for (column, ch) in columns.iter_mut().zip(line.chars()) {
            column.inc(ch);
        }
    }
    columns
        .iter()
        .filter_map(|column| {
            let letters = column
                .most_common()
                .into_iter()
                .map(|(ch, _)| *ch)
                .collect::<Vec<_>>();
            pick(&letters).copied()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_case1() -> Result<()> {
        assert_eq!(part1(&example())?, "easter");
        Ok(())
    }

    #[test]
    fn demo_case2() -> Result<()> {
        assert_eq!(part2(&example())?, "advent");
        Ok(())
    }

    fn example() -> Vec<String> {
        [
            "eedadn", "drvtee", "eandsr", "raavrd", "atevrs", "tsrnev", "sdttsa", "rasrtv",
            "nssdts", "ntnada", "svetve", "tesnvt", "vntsnd", "vrdear", "dvrsen", "enarar",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect()
    }
}
