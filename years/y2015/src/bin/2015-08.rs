use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 8: Matchsticks", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<String>> {
    Ok(input.lines().map(str::to_string).collect())
}

fn unescaped_len(s: &str) -> Result<usize> {
    let chars = s.chars().collect::<Vec<char>>();
    let mut len = chars.len();
    if len <= 1 {
        return Err(format!("string `{s}` is too short").into());
    }
    let count = len - 1;
    if chars[0] == '\"' && chars[len - 1] == '\"' {
        len -= 2;
    } else {
        return Err(format!("string `{s}` isn't wrapped with quotes").into());
    }
    let mut pos = 1usize;
    while pos < count {
        let ch = chars[pos];
        if ch == '\\' {
            if chars[pos + 1] == 'x' {
                len -= 3;
                pos += 3;
            } else {
                len -= 1;
                pos += 2;
            }
        } else {
            pos += 1;
        }
    }
    Ok(len)
}

fn escaped_len(s: &str) -> usize {
    s.chars().fold(2usize, |acc, ch| {
        acc + match ch {
            '\"' | '\\' => 2,
            '\'' => 3,
            _ => 1,
        }
    })
}

fn part1(strings: &[String]) -> Result<usize> {
    strings
        .iter()
        .map(|s| Ok(s.len() - unescaped_len(s)?))
        .sum::<Result<usize>>()
}

fn part2(strings: &[String]) -> Result<usize> {
    Ok(strings
        .iter()
        .map(|s| escaped_len(s) - s.len())
        .sum::<usize>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unescaped_len_test() -> Result<()> {
        assert_eq!(unescaped_len("\"\"")?, 0);
        assert_eq!(unescaped_len("\"abc\"")?, 3);
        assert_eq!(unescaped_len("\"aaa\\\"aaa\"")?, 7);
        assert_eq!(unescaped_len("\"\\x27\"")?, 1);
        Ok(())
    }

    #[test]
    fn escaped_len_test() {
        assert_eq!(escaped_len("\"\""), 6);
        assert_eq!(escaped_len("\"abc\""), 9);
        assert_eq!(escaped_len("\"aaa\\\"aaa\""), 16);
        assert_eq!(escaped_len("\"\\x27\""), 11);
    }
}
