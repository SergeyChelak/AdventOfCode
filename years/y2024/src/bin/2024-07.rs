use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 7: Bridge Repair", parse, part1, part2)
}

type EqNumber = i64;

struct Equation {
    result: EqNumber,
    numbers: Vec<EqNumber>,
}

impl FromStr for Equation {
    type Err = launcher::Error;

    fn from_str(s: &str) -> Result<Self> {
        let unknown = || format!("unknown equation `{s}`");
        let (value, numbers) = s.split_once(": ").ok_or_else(unknown)?;
        let result = value.parse::<EqNumber>().map_err(|_| unknown())?;
        let numbers = numbers
            .split(" ")
            .filter(|s| !s.is_empty())
            .map(|s| s.parse::<EqNumber>().map_err(|_| unknown()))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        if numbers.is_empty() {
            return Err(unknown().into());
        }
        Ok(Self { result, numbers })
    }
}

fn parse(input: &str) -> Result<Vec<Equation>> {
    input.lines().map(str::parse).collect()
}

fn part1(equations: &[Equation]) -> Result<EqNumber> {
    Ok(calibration_result(equations, &part_one_operators))
}

fn part2(equations: &[Equation]) -> Result<EqNumber> {
    Ok(calibration_result(equations, &part_two_operators))
}

type OpDataProvider = dyn Fn(usize, EqNumber, EqNumber) -> Vec<OpData>;

fn calibration_result(equations: &[Equation], ops: &OpDataProvider) -> EqNumber {
    equations
        .iter()
        .filter(|x| can_evaluate(x, ops))
        .map(|x| x.result)
        .sum::<EqNumber>()
}

fn part_one_operators(next_index: usize, acc: EqNumber, next_value: EqNumber) -> Vec<OpData> {
    vec![
        sum_operator_data(next_index, acc, next_value),
        mul_operator_data(next_index, acc, next_value),
    ]
}

fn part_two_operators(next_index: usize, acc: EqNumber, next_value: EqNumber) -> Vec<OpData> {
    vec![
        sum_operator_data(next_index, acc, next_value),
        mul_operator_data(next_index, acc, next_value),
        concat_operator_data(next_index, acc, next_value),
    ]
}

fn sum_operator_data(next_index: usize, acc: EqNumber, next_value: EqNumber) -> OpData {
    OpData {
        index: next_index,
        accumulator: acc + next_value,
    }
}

fn mul_operator_data(next_index: usize, acc: EqNumber, next_value: EqNumber) -> OpData {
    OpData {
        index: next_index,
        accumulator: acc * next_value,
    }
}

fn concat_operator_data(next_index: usize, acc: EqNumber, next_value: EqNumber) -> OpData {
    OpData {
        index: next_index,
        accumulator: concat(acc, next_value),
    }
}

fn concat(mut a: EqNumber, b: EqNumber) -> EqNumber {
    let mut tmp = b;
    while tmp > 0 {
        a *= 10;
        tmp /= 10;
    }
    a + b
}

struct OpData {
    index: usize,
    accumulator: EqNumber,
}

fn can_evaluate(equation: &Equation, op_provider: &OpDataProvider) -> bool {
    let mut stack = vec![OpData {
        index: 0,
        accumulator: equation.numbers[0],
    }];
    let last_index = equation.numbers.len() - 1;
    while let Some(data) = stack.pop() {
        let acc = data.accumulator;
        if acc == equation.result && data.index == last_index {
            return true;
        }
        let next = data.index + 1;
        if acc > equation.result || next > last_index {
            continue;
        }
        let mut ops = op_provider(next, acc, equation.numbers[next]);
        stack.append(&mut ops);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let equations = example()?;
        assert_eq!(part1(&equations)?, 3749);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let equations = example()?;
        assert_eq!(part2(&equations)?, 11387);
        Ok(())
    }

    fn example() -> Result<Vec<Equation>> {
        let input = [
            "190: 10 19",
            "3267: 81 40 27",
            "83: 17 5",
            "156: 15 6",
            "7290: 6 8 6 15",
            "161011: 16 10 13",
            "192: 17 8 14",
            "21037: 9 7 18 13",
            "292: 11 6 16 20",
        ];
        parse(&input.join("\n"))
    }
}
