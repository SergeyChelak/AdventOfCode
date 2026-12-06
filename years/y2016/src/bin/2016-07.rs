use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 7: Internet Protocol Version 7", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<String>> {
    input
        .lines()
        .map(|line| {
            check_address(line)?;
            Ok(line.to_string())
        })
        .collect()
}

/// What the parts rely on: one byte per character, a `]` after every `[`, and room for
/// an ABA in every sequence outside the brackets.
fn check_address(s: &str) -> Result<()> {
    if !s.is_ascii() {
        return Err(format!("unexpected characters in `{s}`").into());
    }
    if s.rsplit_once('[')
        .is_some_and(|(_, rest)| !rest.contains(']'))
    {
        return Err(format!("`[` is not closed in `{s}`").into());
    }
    if split_address(s)
        .iter()
        .step_by(2)
        .any(|supernet| supernet.len() < 3)
    {
        return Err(format!("a sequence outside the brackets is too short in `{s}`").into());
    }
    Ok(())
}

fn part1(addresses: &[String]) -> Result<usize> {
    let count = addresses.iter().filter(|s| is_tls_supported(s)).count();
    Ok(count)
}

fn part2(addresses: &[String]) -> Result<usize> {
    let count = addresses.iter().filter(|s| is_ssl_supported(s)).count();
    Ok(count)
}

#[allow(clippy::needless_range_loop)]
fn is_tls_supported(s: &str) -> bool {
    let arr = split_address(s);
    let mut result = false;
    for i in 0..arr.len() {
        let is_notated = is_abba_notated(&arr[i]);
        if i % 2 != 0 {
            if is_notated {
                return false;
            }
        } else {
            result |= is_notated;
        }
    }
    result
}

fn is_abba_notated(s: &str) -> bool {
    let len = s.len();
    if len < 4 {
        return false;
    }
    let chars = s.chars().collect::<Vec<char>>();
    for i in 0..=chars.len() - 4 {
        if chars[i] != chars[i + 1] && chars[i] == chars[i + 3] && chars[i + 1] == chars[i + 2] {
            return true;
        }
    }
    false
}

fn is_ssl_supported(s: &str) -> bool {
    let arr = split_address(s);
    for i in (0..arr.len()).step_by(2) {
        let chars = arr[i].chars().collect::<Vec<char>>();
        for ch in 0..=chars.len() - 3 {
            if chars[ch] != chars[ch + 1] && chars[ch] == chars[ch + 2] {
                let inv = [chars[ch + 1], chars[ch], chars[ch + 1]]
                    .iter()
                    .collect::<String>();
                for j in (1..arr.len()).step_by(2) {
                    if arr[j].contains(&inv) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

fn split_address(s: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut s = s;
    while let Some((p1, rest)) = s.split_once('[') {
        result.push(p1.to_string());
        let (p2, r) = rest
            .split_once(']')
            .expect("Close square bracket should be present");
        result.push(p2.to_string());
        s = r;
    }
    result.push(s.to_string());
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split() {
        let comps = split_address(
            "kajqeqlafxtmzirn[mkftybdukmghmyoclxd]plvjnikiozkikifpodt[cmufoktkndkhaeqbztz]drjixnnsdxqnrmn[cmzsnhlirtskunngcee]upgxlcjhmoethppx",
        );
        assert_eq!(comps[0], "kajqeqlafxtmzirn");
        assert_eq!(comps[1], "mkftybdukmghmyoclxd");
        assert_eq!(comps[2], "plvjnikiozkikifpodt");
        assert_eq!(comps[3], "cmufoktkndkhaeqbztz");
        assert_eq!(comps[4], "drjixnnsdxqnrmn");
        assert_eq!(comps[5], "cmzsnhlirtskunngcee");
        assert_eq!(comps[6], "upgxlcjhmoethppx");
        assert_eq!(comps.len(), 7);
    }

    #[test]
    fn abba_notate() {
        assert!(is_abba_notated("abba"));
        assert!(is_abba_notated("bddb"));
        assert!(is_abba_notated("xyyx"));
        assert!(!is_abba_notated("qwer"));
        assert!(!is_abba_notated("aaaa"));
    }

    #[test]
    fn ssl_support() {
        assert!(is_ssl_supported("aba[bab]xyz"));
        assert!(!is_ssl_supported("xyx[xyx]xyx"));
        assert!(is_ssl_supported("aaa[kek]eke"));
        assert!(is_ssl_supported("zazbz[bzb]cdb"));
    }
}
