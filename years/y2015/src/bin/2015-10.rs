use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 10: Elves Look, Elves Say", parse, part1, part2)
}

fn parse(input: &str) -> Result<String> {
    let sequence = input.trim_end();
    // look_say needs at least one character and keeps '\0' for itself
    if sequence.is_empty() || !sequence.chars().all(|ch| ch.is_ascii_digit()) {
        return Err(format!("a sequence of digits is expected, not `{sequence}`").into());
    }
    Ok(sequence.to_string())
}

fn look_say(s: &str) -> String {
    let mut prev = '\0';
    let mut count = 0usize;
    let mut buffer = Vec::new();
    let mut chars = s.chars().collect::<Vec<char>>();
    chars.push(prev);
    for ch in chars {
        if ch == prev {
            count += 1;
        } else {
            buffer.push(count.to_string());
            buffer.push(prev.to_string());
            prev = ch;
            count = 1;
        }
    }
    buffer[2..].join("")
}

fn play_look_say(times: usize, initial: &str) -> usize {
    let mut s = initial.to_string();
    for _ in 0..times {
        s = look_say(&s);
    }
    s.len()
}

fn part1(sequence: &str) -> Result<usize> {
    Ok(play_look_say(40, sequence))
}

fn part2(sequence: &str) -> Result<usize> {
    Ok(play_look_say(50, sequence))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn look_say_test() {
        assert_eq!(look_say("1"), "11");
        assert_eq!(look_say("11"), "21");
        assert_eq!(look_say("21"), "1211");
        assert_eq!(look_say("1211"), "111221");
        assert_eq!(look_say("111221"), "312211");
    }
}
