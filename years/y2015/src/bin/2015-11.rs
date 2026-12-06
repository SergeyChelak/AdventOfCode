use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 11: Corporate Policy", parse, part1, part2)
}

fn increment(s: &str) -> String {
    let offset = b'a';
    let mut carry = 1;
    let mut chars = s.chars().collect::<Vec<char>>();
    for ch in chars.iter_mut().rev() {
        let val = *ch as u8 - offset + carry;
        carry = val / 26;
        *ch = (val % 26 + offset) as char;
        if carry == 0 {
            break;
        }
    }
    chars.into_iter().collect()
}

fn is_valid(s: &str) -> bool {
    let chars = s.chars().collect::<Vec<char>>();
    let has_forbidden_chars = ['i', 'o', 'l'].iter().any(|ch| chars.contains(ch));
    if has_forbidden_chars {
        return false;
    }

    let mut has_sequence = false;
    for i in 0..chars.len() - 2 {
        let a = chars[i] as u8 as i32;
        let b = chars[i + 1] as u8 as i32;
        let c = chars[i + 2] as u8 as i32;
        if b - a == 1 && c - b == 1 {
            has_sequence = true;
            break;
        }
    }
    if !has_sequence {
        return false;
    }

    let mut prev = '\0';
    let mut count = 0;
    let mut is_group = false;
    for ch in chars {
        if ch == prev {
            if !is_group {
                count += 1;
            }
            is_group = true;
        } else {
            is_group = false;
        }
        prev = ch;
    }
    count > 1
}

fn next_valid_password(s: &str) -> String {
    let mut pass = s.to_string();
    loop {
        pass = increment(&pass);
        if is_valid(&pass) {
            break pass;
        }
    }
}

fn parse(input: &str) -> Result<String> {
    let password = input.trim_end();
    // a straight and two pairs take five letters: a shorter password has no valid successor
    if password.len() < 5 || !password.chars().all(|ch| ch.is_ascii_lowercase()) {
        return Err(format!(
            "a password of at least five lowercase letters is expected, not `{password}`"
        )
        .into());
    }
    Ok(password.to_string())
}

fn part1(password: &str) -> Result<String> {
    Ok(next_valid_password(password))
}

fn part2(password: &str) -> Result<String> {
    Ok(next_valid_password(&next_valid_password(password)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increment_examples() {
        assert_eq!(increment("xx"), "xy");
        assert_eq!(increment("xy"), "xz");
        assert_eq!(increment("xz"), "ya");
        assert_eq!(increment("ya"), "yb");
    }

    #[test]
    fn is_valid_password() {
        assert!(!is_valid("hijklmmn"));
        assert!(!is_valid("abbceffg"));
        assert!(!is_valid("abbcegjk"));
        assert!(is_valid("abcdffaa"));
        assert!(is_valid("ghjaabcc"));
    }
}
