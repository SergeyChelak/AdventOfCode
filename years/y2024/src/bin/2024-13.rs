use algo::Point2d;
use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 13: Claw Contraption", parse, part1, part2)
}

type Int = isize;
type Point = Point2d<Int>;

const COST_A: Int = 3;
const COST_B: Int = 1;

struct Machine {
    step_a: Point,
    step_b: Point,
    target: Point,
}

impl FromStr for Machine {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let parse = |line: &str| -> Result<Point> {
            let unknown = || format!("invalid format `{line}`");
            let (_, s) = line.split_once(": ").ok_or_else(unknown)?;
            let coords = s
                .split(", ")
                .map(|x| {
                    let x = x.get(2..).ok_or_else(unknown)?;
                    x.parse::<Int>()
                        .map_err(|_| format!("non numeric value `{x}`"))
                })
                .collect::<std::result::Result<Vec<_>, _>>()?;
            let [x, y] = coords[..] else {
                return Err(unknown().into());
            };
            Ok(Point::new(x, y))
        };

        let lines = value
            .split('\n')
            .map(|x| x.trim())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>();
        let [step_a, step_b, target] = lines[..] else {
            return Err(format!("three lines of a machine are expected, not `{value}`").into());
        };
        let machine = Self {
            step_a: parse(step_a)?,
            step_b: parse(step_b)?,
            target: parse(target)?,
        };

        // `get_cost` divides by both
        let Point { x: ax, y: ay } = machine.step_a;
        let Point { x: bx, y: by } = machine.step_b;
        if ax == 0 || ax * by - ay * bx == 0 {
            return Err(format!("unsupported buttons `{step_a}`, `{step_b}`").into());
        }

        Ok(machine)
    }
}

fn parse(input: &str) -> Result<Vec<Machine>> {
    input.split("\n\n").map(str::parse).collect()
}

fn part1(machines: &[Machine]) -> Result<Int> {
    Ok(machines.iter().filter_map(get_cost).sum::<Int>())
}

fn part2(machines: &[Machine]) -> Result<Int> {
    let val = 10000000000000;
    let cost = machines
        .iter()
        .map(|machine| {
            let Point { x, y } = machine.target;
            Machine {
                target: Point::new(x + val, y + val),
                ..*machine
            }
        })
        .filter_map(|m| get_cost(&m))
        .sum::<Int>();
    Ok(cost)
}

fn get_cost(machine: &Machine) -> Option<Int> {
    let Point { x: tx, y: ty } = machine.target;
    let Point { x: ax, y: ay } = machine.step_a;
    let Point { x: bx, y: by } = machine.step_b;
    let valid_root = |nominator: Int, denominator: Int| -> Option<Int> {
        if nominator % denominator != 0 {
            return None;
        }
        let val = nominator / denominator;
        if val < 0 {
            return None;
        }
        Some(val)
    };
    let b_taps = valid_root(ty * ax - ay * tx, ax * by - ay * bx)?;
    let a_taps = valid_root(tx - bx * b_taps, ax)?;
    Some(a_taps * COST_A + b_taps * COST_B)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_machine() -> Result<()> {
        let input = "Button A: X+11, Y+67\nButton B: X+17, Y+16\nPrize: X=2413, Y=6293";
        let machine = input.parse::<Machine>()?;
        assert_eq!(machine.step_a.x, 11);
        assert_eq!(machine.step_a.y, 67);

        assert_eq!(machine.step_b.x, 17);
        assert_eq!(machine.step_b.y, 16);

        assert_eq!(machine.target.x, 2413);
        assert_eq!(machine.target.y, 6293);
        Ok(())
    }

    #[test]
    fn case_1() -> Result<()> {
        let machines = example()?;
        assert_eq!(part1(&machines)?, 480);
        Ok(())
    }

    fn example() -> Result<Vec<Machine>> {
        let input = "Button A: X+94, Y+34
Button B: X+22, Y+67
Prize: X=8400, Y=5400

Button A: X+26, Y+66
Button B: X+67, Y+21
Prize: X=12748, Y=12176

Button A: X+17, Y+86
Button B: X+84, Y+37
Prize: X=7870, Y=6450

Button A: X+69, Y+23
Button B: X+27, Y+71
Prize: X=18641, Y=10279";
        parse(input)
    }
}
