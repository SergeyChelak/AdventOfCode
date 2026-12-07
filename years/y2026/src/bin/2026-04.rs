use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 4: Perilous Pier", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<String>> {
    Ok(input.lines().map(str::to_string).collect())
}

fn part1(lines: &[String]) -> Result<usize> {
    Ok(lines.iter().map(|s| min_pattern_size(s.as_str())).sum())
}

fn part2(lines: &[String]) -> Result<usize> {
    let joined = lines.join("");
    Ok(min_pattern_size(&joined))
}

fn min_pattern_size(s: &str) -> usize {
    let len = s.len();
    let src = s.chars().collect::<Vec<_>>();
    let mut buffer = vec!['\0'; len];
    (1..=len)
        .find(|size| is_match(&src, &mut buffer, *size))
        .unwrap_or(len)
}

fn is_match(src: &[char], pattern: &mut [char], len: usize) -> bool {
    pattern.copy_from_slice(src);
    for (s_i, s_ch) in src.iter().enumerate() {
        let p_i = s_i % len;
        let p_ch = pattern[p_i];
        if *s_ch == p_ch {
            continue;
        }

        if p_ch == '?' {
            pattern[p_i] = *s_ch;
            continue;
        }

        if p_ch != *s_ch && *s_ch != '?' {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pattern_check() {
        assert_eq!(min_pattern_size("rgbrgbrgbr"), 3);
        assert_eq!(min_pattern_size("o??v???y"), 5);
        assert_eq!(min_pattern_size("??bg?v??"), 4);
        assert_eq!(min_pattern_size("??b?????"), 1);
        assert_eq!(min_pattern_size("?????"), 1);
    }

    #[test]
    fn example2() {
        assert_eq!(
            min_pattern_size(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            ),
            16
        );
    }
}
