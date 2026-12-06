use launcher::{ExitCode, Result};

use std::collections::HashMap;
use std::fmt;

fn main() -> ExitCode {
    launcher::run("Day 14: Space Stoichiometry", parse, part1, part2)
}

#[derive(Debug, Clone, Copy)]
enum ParseError {
    ElementFormat,
    InvalidAmount,
    EquationFormat,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ElementFormat => "an element must be an amount and a name",
            Self::InvalidAmount => "the amount of an element is not a number",
            Self::EquationFormat => "an equation must have ` => ` before its output",
        })
    }
}

type Amount = isize;

#[derive(Debug, Clone)]
struct Element {
    name: String,
    amount: Amount,
}

impl Element {
    fn new(name: &str, amount: Amount) -> Self {
        Self {
            name: name.to_string(),
            amount,
        }
    }

    fn one_fuel() -> Self {
        Self::fuel(1)
    }

    fn fuel(amount: Amount) -> Self {
        Self::new("FUEL", amount)
    }
}

impl TryFrom<&str> for Element {
    type Error = ParseError;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let Some((amount, name)) = value.split_once(' ') else {
            return Err(ParseError::ElementFormat);
        };

        let amount = amount
            .parse::<Amount>()
            .map_err(|_| ParseError::InvalidAmount)?;

        Ok(Self {
            name: name.to_string(),
            amount,
        })
    }
}

#[derive(Clone)]
struct Equation {
    inputs: Vec<Element>,
    output: Element,
}

impl TryFrom<&str> for Equation {
    type Error = ParseError;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let Some((inputs, output)) = value.split_once(" => ") else {
            return Err(ParseError::EquationFormat);
        };

        let output = Element::try_from(output)?;

        let (inputs, failures): (Vec<_>, Vec<_>) = inputs
            .split(',')
            .map(|x| x.trim())
            .map(Element::try_from)
            .partition(|x| x.is_ok());

        if let Some(err) = failures.first().and_then(|x| x.as_ref().err()) {
            return Err(*err);
        }

        let inputs = inputs.into_iter().map(|x| x.unwrap()).collect::<Vec<_>>();
        Ok(Self { inputs, output })
    }
}

type EquationMap = HashMap<String, Equation>;

fn parse(input: &str) -> Result<EquationMap> {
    input
        .lines()
        .map(|x| {
            let equation = Equation::try_from(x).map_err(|err| format!("{err}: `{x}`"))?;
            if equation.output.amount <= 0 {
                return Err(format!("the produced amount must be positive: `{x}`").into());
            }
            Ok((equation.output.name.clone(), equation))
        })
        .collect()
}

fn part1(equations: &EquationMap) -> Result<Amount> {
    let element = Element::one_fuel();
    ore_amount(equations, &element)
}

fn part2(equations: &EquationMap) -> Result<Amount> {
    let total: Amount = 1000000000000;
    let mut right = {
        let mut val = 1;
        loop {
            let elem = Element::fuel(val);
            let amount = ore_amount(equations, &elem)?;
            if amount > total {
                break;
            }
            val <<= 1;
        }
        val
    };
    let mut left = right >> 1;
    let mut mid = 0;
    while left < right {
        mid = (left + right) >> 1;
        let element = Element::fuel(mid);
        let val = ore_amount(equations, &element)?;
        if val == total {
            return Ok(mid);
        }
        if val > total {
            right = mid - 1;
            continue;
        }
        if val < total {
            left = mid + 1;
            continue;
        }
    }
    Ok(mid)
}

fn ore_amount(equations: &EquationMap, from: &Element) -> Result<Amount> {
    let mut requirements = HashMap::new();
    requirements.insert(from.name.clone(), from.amount);
    let mut result = 0;
    while let Some((key, needed)) = requirements.iter().find(|(_, val)| **val > 0) {
        let rule = equations
            .get(key)
            .ok_or_else(|| format!("no reaction produces {key}"))?;
        let times = ceil(*needed, rule.output.amount);
        requirements.insert(key.clone(), *needed - times * rule.output.amount);

        for input in &rule.inputs {
            if input.name == "ORE" {
                result += times * input.amount;
                continue;
            }
            let entry = requirements.entry(input.name.clone()).or_default();
            *entry += times * input.amount;
        }
    }
    Ok(result)
}

fn ceil(a: Amount, b: Amount) -> Amount {
    a / b + (a % b > 0) as Amount
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_test() {
        let input = "7 ZLQW, 3 BMBT, 9 XCVML, 26 XMNCP, 1 WPTQ, 2 MZWV, 1 RJRHP => 4 PLWSL";
        let equation = Equation::try_from(input).unwrap();
        assert_eq!(equation.inputs.len(), 7);
        assert_eq!(equation.inputs[0].name, "ZLQW");
        assert_eq!(equation.inputs[0].amount, 7);

        assert_eq!(equation.inputs[6].name, "RJRHP");
        assert_eq!(equation.inputs[6].amount, 1);

        assert_eq!(equation.output.name, "PLWSL");
        assert_eq!(equation.output.amount, 4);
    }

    #[test]
    fn case_1() -> Result<()> {
        let input = [
            "10 ORE => 10 A",
            "1 ORE => 1 B",
            "7 A, 1 B => 1 C",
            "7 A, 1 C => 1 D",
            "7 A, 1 D => 1 E",
            "7 A, 1 E => 1 FUEL",
        ];
        let equations = parse(&input.join("\n"))?;
        assert_eq!(part1(&equations)?, 31);
        Ok(())
    }

    #[test]
    fn case_2() -> Result<()> {
        let input = [
            "9 ORE => 2 A",
            "8 ORE => 3 B",
            "7 ORE => 5 C",
            "3 A, 4 B => 1 AB",
            "5 B, 7 C => 1 BC",
            "4 C, 1 A => 1 CA",
            "2 AB, 3 BC, 4 CA => 1 FUEL",
        ];
        let equations = parse(&input.join("\n"))?;
        assert_eq!(part1(&equations)?, 165);
        Ok(())
    }

    #[test]
    fn case_3() -> Result<()> {
        let input = [
            "157 ORE => 5 NZVS",
            "165 ORE => 6 DCFZ",
            "44 XJWVT, 5 KHKGT, 1 QDVJ, 29 NZVS, 9 GPVTF, 48 HKGWZ => 1 FUEL",
            "12 HKGWZ, 1 GPVTF, 8 PSHF => 9 QDVJ",
            "179 ORE => 7 PSHF",
            "177 ORE => 5 HKGWZ",
            "7 DCFZ, 7 PSHF => 2 XJWVT",
            "165 ORE => 2 GPVTF",
            "3 DCFZ, 7 NZVS, 5 HKGWZ, 10 PSHF => 8 KHKGT",
        ];
        let equations = parse(&input.join("\n"))?;
        assert_eq!(part1(&equations)?, 13312);
        Ok(())
    }
}
