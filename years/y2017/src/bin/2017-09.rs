use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 9: Stream Processing", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<char>> {
    let chars = input.bytes().map(|b| b as char).collect::<Vec<char>>();
    Ok(chars)
}

fn part1(chars: &[char]) -> Result<usize> {
    Ok(scores(chars)?.0)
}

fn part2(chars: &[char]) -> Result<usize> {
    Ok(scores(chars)?.1)
}

fn scores(chars: &[char]) -> Result<(usize, usize)> {
    let mut scores = 0;
    let mut garbage_len = 0;
    let mut depth = 0usize;
    // flags
    let mut is_garbage = false;
    let mut is_skip_next = false;
    for ch in chars {
        if is_skip_next {
            is_skip_next = false;
            continue;
        }
        match *ch {
            '!' => is_skip_next = true,
            '>' if is_garbage => is_garbage = false,
            '<' => {
                if is_garbage {
                    garbage_len += 1;
                } else {
                    is_garbage = true;
                }
            }
            '{' if !is_garbage => depth += 1,
            '}' if !is_garbage => {
                scores += depth;
                depth = depth
                    .checked_sub(1)
                    .ok_or("group is closed but was not opened")?;
            }
            _ => {
                if is_garbage {
                    garbage_len += 1;
                }
            }
        };
    }
    Ok((scores, garbage_len))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() -> Result<()> {
        assert_eq!(scores_from_str("{}")?, 1);
        assert_eq!(scores_from_str("{{{}}}")?, 6);
        assert_eq!(scores_from_str("{{},{}}")?, 5);
        assert_eq!(scores_from_str("{{{},{},{{}}}}")?, 16);
        assert_eq!(scores_from_str("{<a>,<a>,<a>,<a>}")?, 1);
        assert_eq!(scores_from_str("{{<ab>},{<ab>},{<ab>},{<ab>}}")?, 9);
        assert_eq!(scores_from_str("{{<!!>},{<!!>},{<!!>},{<!!>}}")?, 9);
        assert_eq!(scores_from_str("{{<a!>},{<a!>},{<a!>},{<ab>}}")?, 3);
        Ok(())
    }

    #[test]
    fn example2() -> Result<()> {
        assert_eq!(garbage_len_from_str("<>,")?, 0);
        assert_eq!(garbage_len_from_str("<random characters>")?, 17);
        assert_eq!(garbage_len_from_str("<<<<>")?, 3);
        assert_eq!(garbage_len_from_str("<{!>}>")?, 2);
        assert_eq!(garbage_len_from_str("<!!>")?, 0);
        assert_eq!(garbage_len_from_str("<!!!>>")?, 0);
        assert_eq!(garbage_len_from_str("<{o\"i!a,<{i<a>")?, 10);
        Ok(())
    }

    fn scores_from_str(s: &str) -> Result<usize> {
        part1(&parse(s)?)
    }

    fn garbage_len_from_str(s: &str) -> Result<usize> {
        part2(&parse(s)?)
    }
}
