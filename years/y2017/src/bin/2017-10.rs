use launcher::{ExitCode, Result};
use y2017::knot_hash::{KnotHashable, tie_knot};

fn main() -> ExitCode {
    launcher::run("Day 10: Knot Hash", parse, part1, part2)
}

fn parse(input: &str) -> Result<String> {
    Ok(input.trim().to_string())
}

fn part1(lengths: &str) -> Result<u32> {
    let inp = lengths
        .split(',')
        .map(|s| {
            s.parse::<u8>()
                .map_err(|_| format!("integer value expected instead of `{s}`").into())
        })
        .collect::<Result<Vec<u8>>>()?;
    let arr = tie_knot(256, 1, &inp);
    Ok(arr[0] as u32 * arr[1] as u32)
}

fn part2(lengths: &str) -> Result<String> {
    Ok(lengths.knot_hash())
}
