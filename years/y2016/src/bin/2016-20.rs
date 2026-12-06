use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 20: Firewall Rules", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<(usize, usize)>> {
    let mut ranges = input
        .lines()
        .map(|s| {
            let unknown = || format!("unknown range `{s}`");
            let (from, to) = s.split_once('-').ok_or_else(unknown)?;
            let from = from.parse::<usize>().map_err(|_| unknown())?;
            let to = to.parse::<usize>().map_err(|_| unknown())?;
            // the parts count on ranges of 32-bit addresses
            if from > to || to > u32::MAX as usize {
                return Err(unknown().into());
            }
            Ok((from, to))
        })
        .collect::<Result<Vec<(usize, usize)>>>()?;
    if ranges.is_empty() {
        return Err("no ranges".into());
    }
    Ok(merge_ranges(&mut ranges))
}

fn merge_ranges(ranges: &mut [(usize, usize)]) -> Vec<(usize, usize)> {
    ranges.sort_by_key(|(a, _)| *a);
    let mut merged = Vec::new();
    let (mut from, mut to) = (ranges[0].0, ranges[0].1);
    for (a, b) in ranges.iter() {
        if *a <= to + 1 {
            to = to.max(*b);
        } else {
            merged.push((from, to));
            from = *a;
            to = *b;
        }
    }
    merged.push((from, to));
    merged
}

fn part1(ranges: &[(usize, usize)]) -> Result<usize> {
    let lowest = match ranges.len() {
        0 => 0,
        _ => {
            let (l, h) = ranges[0];
            if l == 0 { h + 1 } else { l - 1 }
        }
    };
    Ok(lowest)
}

fn part2(ranges: &[(usize, usize)]) -> Result<usize> {
    Ok(4294967296 - ranges.iter().map(|(l, h)| *h - *l + 1).sum::<usize>())
}
