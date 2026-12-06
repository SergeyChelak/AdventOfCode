use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 1: Report Repair", parse, part1, part2)
}

fn parse(input: &str) -> Result<Vec<usize>> {
    input
        .lines()
        .map(|x| {
            x.parse::<usize>()
                .map_err(|_| format!("invalid value `{x}` in the report").into())
        })
        .collect()
}

fn part1(entries: &[usize]) -> Result<usize> {
    for (i, a) in entries.iter().enumerate() {
        for b in entries.iter().skip(i + 1) {
            if *a + *b != 2020 {
                continue;
            }
            return Ok(*a * *b);
        }
    }
    Err("no two entries sum to 2020".into())
}

fn part2(entries: &[usize]) -> Result<usize> {
    for (i, a) in entries.iter().enumerate() {
        for (j, b) in entries.iter().enumerate().skip(i + 1) {
            for c in entries.iter().skip(j + 1) {
                if *a + *b + *c != 2020 {
                    continue;
                }
                return Ok(*a * *b * *c);
            }
        }
    }
    Err("no three entries sum to 2020".into())
}
