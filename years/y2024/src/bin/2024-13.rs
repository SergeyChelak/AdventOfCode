use algo::Point2d;
use algo::linear::{self, Solution};
use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 13: Claw Contraption", parse, part1, part2)
}

type Int = i64;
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
        let [ax, ay, bx, by, target_x, target_y]: [Int; 6] = parsing::exact_numbers(value)?;

        // buttons that move the claw along one line leave no single way to the prize
        if ax * by - ay * bx == 0 {
            return Err(format!("unsupported buttons X+{ax}, Y+{ay} and X+{bx}, Y+{by}").into());
        }

        Ok(Self {
            step_a: Point::new(ax, ay),
            step_b: Point::new(bx, by),
            target: Point::new(target_x, target_y),
        })
    }
}

fn parse(input: &str) -> Result<Vec<Machine>> {
    Ok(parsing::blocks(input)?)
}

fn part1(machines: &[Machine]) -> Result<Int> {
    let costs = machines.iter().map(get_cost);
    costs.filter_map(Result::transpose).sum()
}

fn part2(machines: &[Machine]) -> Result<Int> {
    let val = 10000000000000;
    let costs = machines
        .iter()
        .map(|machine| {
            let Point { x, y } = machine.target;
            Machine {
                target: Point::new(x + val, y + val),
                ..*machine
            }
        })
        .map(|m| get_cost(&m));
    costs.filter_map(Result::transpose).sum()
}

/// The cost of the taps that bring the claw to the prize, if whole numbers of taps do it.
fn get_cost(machine: &Machine) -> Result<Option<Int>> {
    let (a, b, target) = (machine.step_a, machine.step_b, machine.target);
    // the taps of A and of B move the claw to the prize: along x, and along y
    let equations = [([a.x, b.x], target.x), ([a.y, b.y], target.y)];
    let Solution::Unique(taps) = linear::solve_exact(&equations)? else {
        return Ok(None);
    };
    let Some(&[a_taps, b_taps]) = linear::whole_numbers(&taps)?.as_deref() else {
        return Ok(None);
    };
    let cost = a_taps * COST_A + b_taps * COST_B;
    Ok((a_taps >= 0 && b_taps >= 0).then_some(cost))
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
