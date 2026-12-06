use launcher::{Context, ExitCode, NoAnswer, Result};

use std::collections::HashSet;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 10: Cathode-Ray Tube", parse, part1, part2)
}

type Int = i32;

#[derive(Debug, Clone)]
enum Op {
    Add(Int),
    Nop,
}

impl FromStr for Op {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        if value == "noop" {
            return Ok(Self::Nop);
        }
        let Some(num) = value.strip_prefix("addx ") else {
            return Err(format!("invalid instruction `{value}`").into());
        };
        let num = num
            .parse::<Int>()
            .map_err(|_| format!("addx argument must be integer: `{value}`"))?;
        Ok(Self::Add(num))
    }
}

fn parse(input: &str) -> Result<Vec<Op>> {
    input.lines().map(str::parse).collect()
}

fn part1(ops: &[Op]) -> Result<Int> {
    let set = [20, 60, 100, 140, 180, 220].iter().collect::<HashSet<_>>();
    let sum = signal_log(ops)
        .into_iter()
        .enumerate()
        .map(|(i, x)| (i + 1, x))
        .filter(|(i, _)| set.contains(i))
        .map(|(i, x)| i as Int * x)
        .sum::<Int>();
    Ok(sum)
}

fn part2(ops: &[Op], ctx: &mut Context) -> Result<NoAnswer> {
    let strength = signal_log(ops);
    const WIDTH: Int = 40;
    let mut iter = strength.into_iter();
    let mut lines = Vec::new();
    for row in 0..6 {
        let mut line = String::new();
        for col in 0..WIDTH {
            let Some(x) = iter.next() else {
                return Err("empty signal".into());
            };
            let sprite_center = row * WIDTH + x;
            let pos = col + row * WIDTH;
            let ch = if ((sprite_center - 1)..=(sprite_center + 1)).contains(&pos) {
                '#'
            } else {
                ' '
            };
            line.push(ch);
        }
        lines.push(line);
    }
    ctx.show(lines.join("\n"));
    Ok(NoAnswer)
}

struct OpData {
    operation: Op,
    cycles: Int,
}

impl OpData {
    fn new(operation: Op, cycles: Int) -> Self {
        Self { operation, cycles }
    }
}

fn signal_log(ops: &[Op]) -> Vec<Int> {
    let mut output = Vec::new();
    let mut x: Int = 1;

    let mut data: Option<OpData> = None;

    let mut iter = ops.iter();
    'runloop: loop {
        if data.is_none() {
            let Some(op) = iter.next() else {
                break 'runloop;
            };
            let cycles = match op {
                Op::Nop => 1,
                Op::Add(_) => 2,
            };
            data = Some(OpData::new(op.clone(), cycles));
        }

        let Some(op_data) = &mut data else {
            break 'runloop;
        };

        output.push(x);

        if op_data.cycles == 1 {
            match op_data.operation {
                Op::Add(val) => x += val,
                _ => {
                    // no op
                }
            }
        }
        op_data.cycles -= 1;
        if op_data.cycles == 0 {
            data = None;
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        assert_eq!(part1(&example()?)?, 13140);
        Ok(())
    }

    fn example() -> Result<Vec<Op>> {
        let input = [
            "addx 15", "addx -11", "addx 6", "addx -3", "addx 5", "addx -1", "addx -8", "addx 13",
            "addx 4", "noop", "addx -1", "addx 5", "addx -1", "addx 5", "addx -1", "addx 5",
            "addx -1", "addx 5", "addx -1", "addx -35", "addx 1", "addx 24", "addx -19", "addx 1",
            "addx 16", "addx -11", "noop", "noop", "addx 21", "addx -15", "noop", "noop",
            "addx -3", "addx 9", "addx 1", "addx -3", "addx 8", "addx 1", "addx 5", "noop", "noop",
            "noop", "noop", "noop", "addx -36", "noop", "addx 1", "addx 7", "noop", "noop", "noop",
            "addx 2", "addx 6", "noop", "noop", "noop", "noop", "noop", "addx 1", "noop", "noop",
            "addx 7", "addx 1", "noop", "addx -13", "addx 13", "addx 7", "noop", "addx 1",
            "addx -33", "noop", "noop", "noop", "addx 2", "noop", "noop", "noop", "addx 8", "noop",
            "addx -1", "addx 2", "addx 1", "noop", "addx 17", "addx -9", "addx 1", "addx 1",
            "addx -3", "addx 11", "noop", "noop", "addx 1", "noop", "addx 1", "noop", "noop",
            "addx -13", "addx -19", "addx 1", "addx 3", "addx 26", "addx -30", "addx 12",
            "addx -1", "addx 3", "addx 1", "noop", "noop", "noop", "addx -9", "addx 18", "addx 1",
            "addx 2", "noop", "noop", "addx 9", "noop", "noop", "noop", "addx -1", "addx 2",
            "addx -37", "addx 1", "addx 3", "noop", "addx 15", "addx -21", "addx 22", "addx -6",
            "addx 1", "noop", "addx 2", "addx 1", "noop", "addx -10", "noop", "noop", "addx 20",
            "addx 1", "addx 2", "addx 2", "addx -6", "addx -11", "noop", "noop", "noop",
        ];
        parse(&input.join("\n"))
    }
}
