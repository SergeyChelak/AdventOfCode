use launcher::{ExitCode, Result};

use std::cmp::Ordering;

fn main() -> ExitCode {
    launcher::run("Day 17: No Such Thing as Too Much", parse, part1, part2)
}

struct Containers {
    values: Vec<i32>,
    target: i32,
}

fn parse(input: &str) -> Result<Containers> {
    let values = input
        .lines()
        .map(|s| {
            s.parse::<i32>()
                .map_err(|_| format!("non integer value found: `{s}`"))
        })
        .collect::<std::result::Result<Vec<i32>, _>>()?;
    Ok(Containers {
        values,
        target: 150,
    })
}

fn calc(containers: &Containers, idx: usize, sum: i32, count: &mut i32) {
    if sum == containers.target {
        *count += 1;
    } else if sum < containers.target && idx < containers.values.len() {
        for i in idx..containers.values.len() {
            calc(containers, i + 1, sum + containers.values[i], count);
        }
    }
}

fn calc_min(
    containers: &Containers,
    idx: usize,
    sum: i32,
    depth: i32,
    min_depth: &mut i32,
    count: &mut i32,
) {
    if sum == containers.target {
        match depth.cmp(min_depth) {
            Ordering::Equal => *count += 1,
            Ordering::Less => {
                *min_depth = depth;
                *count = 1;
            }
            _ => {}
        }
    } else if sum < containers.target && idx < containers.values.len() {
        for i in idx..containers.values.len() {
            calc_min(
                containers,
                i + 1,
                sum + containers.values[i],
                depth + 1,
                min_depth,
                count,
            );
        }
    }
}

fn part1(containers: &Containers) -> Result<i32> {
    let mut count = 0;
    calc(containers, 0, 0, &mut count);
    Ok(count)
}

fn part2(containers: &Containers) -> Result<i32> {
    let mut count = 0;
    let mut min_depth = i32::MAX;
    calc_min(containers, 0, 0, 0, &mut min_depth, &mut count);
    Ok(count)
}
