use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 7: The Treachery of Whales", parse, part1, part2)
}

type Int = isize;

// never empty: a text without a number is an error
fn parse(data: &str) -> Result<Vec<Int>> {
    data.trim()
        .split(',')
        .map(|s| {
            s.parse::<Int>()
                .map_err(|_| format!("unknown position `{s}`").into())
        })
        .collect()
}

fn calculate(positions: &[Int], consumption: impl Fn(Int, Int) -> usize) -> usize {
    let low = *positions.iter().min().expect("Input shouldn't be empty");
    let high = *positions.iter().max().expect("Input shouldn't be empty");

    let mut amount = usize::MAX;
    for pos in low..=high {
        let tmp = positions
            .iter()
            .map(|x| consumption(*x, pos))
            .sum::<usize>();
        amount = amount.min(tmp);
    }
    amount
}

fn part1(positions: &[Int]) -> Result<usize> {
    Ok(calculate(positions, |x, pos| x.abs_diff(pos)))
}

fn part2(positions: &[Int]) -> Result<usize> {
    Ok(calculate(positions, |x, pos| {
        let n = x.abs_diff(pos);
        (n + 1) * n / 2
    }))
}
