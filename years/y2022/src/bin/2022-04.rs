use algo::PlainInterval;
use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 4: Camp Cleanup", parse, part1, part2)
}

type Int = isize;
type Interval = PlainInterval<Int>;
type Pair = (Interval, Interval);

fn parse(input: &str) -> Result<Vec<Pair>> {
    input.lines().map(parse_pair).collect()
}

fn part1(pairs: &[Pair]) -> Result<usize> {
    Ok(pairs.iter().filter(|x| is_full_overlap(x)).count())
}

fn part2(pairs: &[Pair]) -> Result<usize> {
    Ok(pairs.iter().filter(|x| x.0.has_intersection(&x.1)).count())
}

fn parse_pair(value: &str) -> Result<Pair> {
    let (first, second) = value
        .split_once(',')
        .ok_or_else(|| format!("unknown pair of intervals `{value}`"))?;
    Ok((Interval::parse(first, "-")?, Interval::parse(second, "-")?))
}

fn is_full_overlap(pair: &Pair) -> bool {
    let len = |interval: &Interval| -> Int { interval.end - interval.begin };

    let len_f = len(&pair.0);
    let len_s = len(&pair.1);

    let Some(intersection) = pair.0.intersection(&pair.1) else {
        return false;
    };

    let len_i = len(&intersection);

    len_i == len_f || len_i == len_s
}
