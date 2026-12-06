use launcher::{ExitCode, Result};

use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 11: Monkey in the Middle", parse, part1, part2)
}

type Int = u64;

#[derive(Debug, Clone)]
struct Monkey {
    items: Vec<Int>,
    transform: Transform,
    logic: Logic,
}

impl Monkey {
    fn throw(&mut self, worry_div: Int) -> Vec<Throw> {
        let result = self
            .items
            .iter()
            .map(|x| self.transform.interpret(*x))
            .map(|x| x / worry_div)
            .map(|value| {
                let to = self.logic.index(value);
                Throw { to, value }
            })
            .collect::<Vec<_>>();
        self.items.clear();
        result
    }
}

struct Throw {
    to: usize,
    value: Int,
}

#[derive(Debug, Clone)]
enum Token {
    Arg,
    Add,
    Mul,
    Val(Int),
}

#[derive(Debug, Clone)]
struct Transform {
    tokens: Vec<Token>,
}

#[derive(Debug, Clone)]
struct Logic {
    divider: Int,
    true_idx: usize,
    false_idx: usize,
}

impl Transform {
    fn interpret(&self, arg: Int) -> Int {
        // dummy implementation
        assert!(self.tokens.len() == 3);
        let val = |t: &Token| -> Int {
            match t {
                Token::Arg => arg,
                Token::Val(x) => *x,
                _ => unreachable!(),
            }
        };

        let left = val(&self.tokens[0]);
        let right = val(&self.tokens[2]);

        match self.tokens[1] {
            Token::Add => left + right,
            Token::Mul => left * right,
            _ => unreachable!(),
        }
    }
}

impl Logic {
    fn index(&self, arg: Int) -> usize {
        if arg.is_multiple_of(self.divider) {
            self.true_idx
        } else {
            self.false_idx
        }
    }

    fn with(lines: &[&str]) -> Result<Self> {
        let divider = Self::parse::<Int>(lines[0], "Test: divisible by ")?;
        let true_idx = Self::parse::<usize>(lines[1], "If true: throw to monkey ")?;
        let false_idx = Self::parse::<usize>(lines[2], "If false: throw to monkey ")?;
        Ok(Logic {
            divider,
            true_idx,
            false_idx,
        })
    }

    fn parse<T: FromStr>(input: &str, prefix: &str) -> Result<T> {
        let unknown = || format!("`{prefix}` with a number is expected instead of `{input}`");
        input
            .strip_prefix(prefix)
            .ok_or_else(unknown)?
            .parse::<T>()
            .map_err(|_| unknown().into())
    }
}

impl FromStr for Monkey {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let lines = value
            .split("\n")
            .skip(1)
            .map(|x| x.trim())
            .collect::<Vec<_>>();
        if lines.len() < 5 {
            return Err(format!("a monkey takes six lines, not `{value}`").into());
        }

        let items = lines[0]
            .strip_prefix("Starting items: ")
            .ok_or_else(|| format!("invalid items format `{}`", lines[0]))?
            .split(", ")
            .map(|x| {
                x.parse::<Int>()
                    .map_err(|_| format!("item must be integer: `{x}`"))
            })
            .collect::<std::result::Result<Vec<_>, _>>()?;

        let transform = lines[1].parse::<Transform>()?;

        let logic = Logic::with(&lines[2..])?;

        Ok(Monkey {
            items,
            transform,
            logic,
        })
    }
}

impl FromStr for Transform {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        let tokens = value
            .strip_prefix("Operation: new = ")
            .ok_or_else(|| format!("transform data format is wrong: `{value}`"))?
            .split_ascii_whitespace()
            .map(|t| match t {
                "+" => Ok(Token::Add),
                "*" => Ok(Token::Mul),
                "old" => Ok(Token::Arg),
                _ => t
                    .parse::<Int>()
                    .map(Token::Val)
                    .map_err(|_| format!("integer is expected in the expression: `{value}`")),
            })
            .collect::<std::result::Result<Vec<_>, _>>()?;
        // the only form `interpret` knows
        if !matches!(
            tokens.as_slice(),
            [
                Token::Arg | Token::Val(_),
                Token::Add | Token::Mul,
                Token::Arg | Token::Val(_)
            ]
        ) {
            return Err(format!("two values and an operation are expected: `{value}`").into());
        }
        Ok(Self { tokens })
    }
}

fn parse(data: &str) -> Result<Vec<Monkey>> {
    let monkeys = data
        .split("\n\n")
        .map(str::parse)
        .collect::<Result<Vec<Monkey>>>()?;
    for monkey in monkeys.iter() {
        let logic = &monkey.logic;
        if logic.divider == 0 {
            return Err("a test of divisibility by zero".into());
        }
        if logic.true_idx >= monkeys.len() || logic.false_idx >= monkeys.len() {
            return Err("a throw to a monkey that does not exist".into());
        }
    }
    Ok(monkeys)
}

fn simulate(monkeys: &[Monkey], steps: usize, worry_div: Int) -> usize {
    let mut monkeys = monkeys.to_vec();

    // less common multiple
    // Not general case!
    // this works only because input values are prime
    let lcm = monkeys.iter().map(|m| m.logic.divider).product::<Int>();

    let mut inspected = vec![0; monkeys.len()];
    for _ in 0..steps {
        for i in 0..monkeys.len() {
            let arr = monkeys[i].throw(worry_div);
            inspected[i] += arr.len();
            for throw in arr {
                monkeys[throw.to].items.push(throw.value % lcm);
            }
        }
    }

    inspected.sort();
    inspected.iter().rev().take(2).product::<usize>()
}

fn part1(monkeys: &[Monkey]) -> Result<usize> {
    Ok(simulate(monkeys, 20, 3))
}

fn part2(monkeys: &[Monkey]) -> Result<usize> {
    Ok(simulate(monkeys, 10000, 1))
}
