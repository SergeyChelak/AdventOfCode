use launcher::{ExitCode, Result};

use std::cmp::Ordering;

fn main() -> ExitCode {
    launcher::run("Day 6: Signals and Noise", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<String>> {
    let lines = input.lines().map(str::to_string).collect::<Vec<_>>();
    let first = lines.first().ok_or("no messages")?;
    // the letters are counted in a table of 26 columns per position of the first line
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
    Ok(correct_message(lines, Ordering::Less))
}

fn part2(lines: &[String]) -> Result<String> {
    Ok(correct_message(lines, Ordering::Greater))
}

fn correct_message(lines: &[String], ordering: Ordering) -> String {
    let len = lines[0].len();
    let mut freq_matrix = vec![vec![0; 26]; len];
    for line in lines {
        let chars = line.chars().collect::<Vec<char>>();
        for i in 0..chars.len() {
            let pos = chars[i] as u8 - b'a';
            freq_matrix[i][pos as usize] += 1;
        }
    }
    freq_matrix
        .iter()
        .map(|freq| {
            let mut iter = freq.iter().enumerate();
            let init = iter.next().expect("Array shouldn't be empty");
            iter.fold(init, |(res_idx, res_val), (v_idx, v_val)| {
                let ord = res_val.cmp(v_val);
                if ord == ordering {
                    (v_idx, v_val)
                } else {
                    (res_idx, res_val)
                }
            })
            .0
        })
        .map(|val| (val as u8 + b'a') as char)
        .collect::<String>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_case1() -> Result<()> {
        let lines = [
            "eedadn", "drvtee", "eandsr", "raavrd", "atevrs", "tsrnev", "sdttsa", "rasrtv",
            "nssdts", "ntnada", "svetve", "tesnvt", "vntsnd", "vrdear", "dvrsen", "enarar",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<String>>();
        assert_eq!(part1(&lines)?, "easter");
        Ok(())
    }
}
