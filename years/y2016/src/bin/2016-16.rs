use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 16: Dragon Checksum", parse, part1, part2)
}

fn parse(input: &str) -> Result<String> {
    Ok(input.trim_end().to_string())
}

fn part1(initial_state: &str) -> Result<String> {
    Ok(checksum(&fill(initial_state, 272)))
}

fn part2(initial_state: &str) -> Result<String> {
    Ok(checksum(&fill(initial_state, 35651584)))
}

fn fill(s: &str, size: usize) -> String {
    let mut data = s.to_string();
    while data.len() < size {
        data = transform(&data);
    }
    data.truncate(size);
    data
}

fn transform(s: &str) -> String {
    let b = s
        .chars()
        .rev()
        .map(|ch| if ch == '0' { '1' } else { '0' })
        .collect::<String>();
    format!("{s}0{b}")
}

fn checksum(s: &str) -> String {
    let mut data = s.to_string();
    while data.len().is_multiple_of(2) {
        data = data
            .chars()
            .collect::<Vec<char>>()
            .chunks(2)
            .map(|chunk| if chunk[0] == chunk[1] { '1' } else { '0' })
            .collect::<String>();
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transform_examples() {
        assert_eq!(transform("1"), "100");
        assert_eq!(transform("0"), "001");
        assert_eq!(transform("11111"), "11111000000");
        assert_eq!(transform("111100001010"), "1111000010100101011110000");
    }

    #[test]
    fn fill_example() {
        assert_eq!(fill("10000", 20), "10000011110010000111");
    }

    #[test]
    fn checksum_examples() {
        assert_eq!(checksum("10000011110010000111"), "01100");
        assert_eq!(checksum("110010110100"), "100");
    }
}
