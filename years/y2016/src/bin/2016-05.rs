use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run(
        "Day 5: How About a Nice Game of Chess?",
        parse,
        part1,
        part2,
    )
}

fn parse(input: &str) -> Result<String> {
    Ok(input.trim_end().to_string())
}

fn part1(door_id: &str) -> Result<String> {
    let mut password = String::new();
    for i in 0..usize::MAX {
        let input = format!("{door_id}{i}");
        let hash = format!("{:x}", md5::compute(input));
        if hash.starts_with("00000") {
            password.push_str(&hash[5..6]);
            if password.len() == 8 {
                return Ok(password);
            }
        }
    }
    Err("no password found".into())
}

fn part2(door_id: &str) -> Result<String> {
    let len = 8;
    let mut password = vec!['\0'; len];
    for i in 0..usize::MAX {
        let input = format!("{door_id}{i}");
        let hash = format!("{:x}", md5::compute(input));
        if !hash.starts_with("00000") {
            continue;
        }
        let hash = hash.chars().collect::<Vec<char>>();
        if let Some(index) = hash[5].to_digit(10) {
            let index = index as usize;
            if index < len && password[index] == '\0' {
                password[index] = hash[6];
                if !password.contains(&'\0') {
                    return Ok(password.iter().collect());
                }
            }
        }
    }
    Err("no password found".into())
}
