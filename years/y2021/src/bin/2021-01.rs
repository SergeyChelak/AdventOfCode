use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 1: Sonar Sweep", parse, part1, part2)
}

type Int = isize;

fn parse(input: &str) -> Result<Vec<Int>> {
    input
        .lines()
        .map(|x| {
            x.parse::<Int>()
                .map_err(|_| format!("unknown depth `{x}`").into())
        })
        .collect()
}

fn part1(depths: &[Int]) -> Result<usize> {
    Ok(increase_count(depths))
}

fn part2(depths: &[Int]) -> Result<usize> {
    let arr = depths
        .windows(3)
        .map(|w| w.iter().sum())
        .collect::<Vec<_>>();
    Ok(increase_count(&arr))
}

fn increase_count(arr: &[Int]) -> usize {
    arr.windows(2).filter(|w| w[1] - w[0] > 0).count()
}
