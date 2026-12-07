use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 4: Camp Cleanup", parse, part1, part2)
}

type Int = isize;
type Interval = algo::Interval<Int>;
type Pair = (Interval, Interval);

fn parse(input: &str) -> Result<Vec<Pair>> {
    Ok(parsing::lines_with(input, parse_pair)?)
}

fn part1(pairs: &[Pair]) -> Result<usize> {
    Ok(pairs.iter().filter(|x| is_full_overlap(x)).count())
}

fn part2(pairs: &[Pair]) -> Result<usize> {
    Ok(pairs.iter().filter(|x| x.0.intersects(&x.1)).count())
}

fn parse_pair(value: &str) -> Result<Pair> {
    let (first, second) = parsing::pair(value, ',')?;
    Ok((Interval::parse(first, "-")?, Interval::parse(second, "-")?))
}

fn is_full_overlap(pair: &Pair) -> bool {
    let Some(intersection) = pair.0.intersection(pair.1) else {
        return false;
    };

    intersection == pair.0 || intersection == pair.1
}
