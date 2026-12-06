use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 4: The Ideal Stocking Stuffer", parse, part1, part2)
}

fn parse(input: &str) -> Result<String> {
    Ok(input.trim_end().to_string())
}

fn search(secret_key: &str, prefix: &str) -> Result<usize> {
    for i in 1..usize::MAX {
        let input = format!("{secret_key}{i}");
        let hash = format!("{:x}", md5::compute(input));
        if hash.starts_with(prefix) {
            return Ok(i);
        }
    }
    Err("no number gives such a hash".into())
}

fn part1(secret_key: &str) -> Result<usize> {
    search(secret_key, "00000")
}

fn part2(secret_key: &str) -> Result<usize> {
    search(secret_key, "000000")
}
