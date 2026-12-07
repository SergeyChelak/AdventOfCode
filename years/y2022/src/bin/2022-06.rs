use launcher::{ExitCode, Result};

use std::collections::HashSet;

fn main() -> ExitCode {
    launcher::run("Day 6: Tuning Trouble", parse, part1, part2)
}

fn parse(data: &str) -> Result<Vec<char>> {
    Ok(data.trim_end().chars().collect())
}

fn post_marker_index(datastream: &[char], window_size: usize) -> Result<usize> {
    // not too much efficient but quick in the implementation
    for (index, window) in datastream.windows(window_size).enumerate() {
        let set = window.iter().collect::<HashSet<_>>();
        if set.len() == window_size {
            return Ok(window_size + index);
        }
    }
    Err("no marker in the datastream".into())
}

fn part1(datastream: &[char]) -> Result<usize> {
    post_marker_index(datastream, 4)
}

fn part2(datastream: &[char]) -> Result<usize> {
    post_marker_index(datastream, 14)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let cases = [
            ("bvwbjplbgvbhsrlpgdmjqwftvncz", 5),
            ("nppdvjthqldpwncqszvftbrmjlhg", 6),
            ("nznrnfrfntjfmvfwmzdfjlvtqnbhcprsg", 10),
            ("zcfzfwzzqfrljwzlrfnpqdbhtmscgvjw", 11),
        ];
        for (inp, out) in cases {
            let datastream = parse(inp)?;
            assert_eq!(part1(&datastream)?, out);
        }
        Ok(())
    }
}
