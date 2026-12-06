use launcher::{ExitCode, Result};

use std::collections::HashMap;
use std::str::FromStr;

fn main() -> ExitCode {
    launcher::run("Day 21: Monkey Math", parse, part1, part2)
}

type Int = i64;

enum Operation {
    Add,
    Sub,
    Mul,
    Div,
}

enum Value {
    Expression(String, Operation, String),
    Const(Int),
}

fn parse_expression(input: &str) -> Result<(String, Value)> {
    let unknown = || format!("unknown expression `{input}`");
    let (name, expr) = input.split_once(": ").ok_or_else(unknown)?;

    let tokens = expr.split_ascii_whitespace().collect::<Vec<_>>();
    let value = match tokens.len() {
        3 => {
            let l = tokens[0].to_string();
            let op = tokens[1].parse()?;
            let r = tokens[2].to_string();
            Value::Expression(l, op, r)
        }
        1 => {
            let val = tokens[0].parse::<Int>().map_err(|_| unknown())?;
            Value::Const(val)
        }
        _ => return Err(unknown().into()),
    };

    Ok((name.to_string(), value))
}

impl FromStr for Operation {
    type Err = launcher::Error;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "+" => Ok(Self::Add),
            "-" => Ok(Self::Sub),
            "*" => Ok(Self::Mul),
            "/" => Ok(Self::Div),
            _ => Err(format!("unknown operation `{value}`").into()),
        }
    }
}

type Expressions = HashMap<String, Value>;

fn parse(data: &str) -> Result<Expressions> {
    data.lines().map(parse_expression).collect()
}

fn part1(exprs: &Expressions) -> Result<Int> {
    eval(ROOT, None, exprs).ok_or("the number of the root monkey cannot be computed".into())
}

fn part2(exprs: &Expressions) -> Result<Int> {
    calc(exprs).ok_or("no number passes the equality test of the root monkey".into())
}

const ROOT: &str = "root";
const HUMAN: &str = "humn";

fn calc(exprs: &Expressions) -> Option<Int> {
    let root = exprs.get(ROOT)?;
    match root {
        Value::Expression(l, _, r) => {
            let eval_left = eval(l, Some(HUMAN), exprs);
            let eval_right = eval(r, Some(HUMAN), exprs);
            match (eval_left, eval_right) {
                (None, Some(x)) => find_value(l, x, exprs),
                (Some(x), None) => find_value(r, x, exprs),
                _ => None,
            }
        }
        _ => None,
    }
}

fn find_value(key: &str, target: Int, exprs: &Expressions) -> Option<Int> {
    if key == HUMAN {
        return Some(target);
    }
    let val = exprs.get(key)?;
    match val {
        Value::Expression(l, op, r) => {
            let eval_left = eval(l, Some(HUMAN), exprs);
            let eval_right = eval(r, Some(HUMAN), exprs);

            match (eval_left, eval_right) {
                (None, Some(x)) => {
                    // target = X op Const
                    let expected = match op {
                        Operation::Add => target - x,
                        Operation::Sub => target + x,
                        Operation::Mul => target / x,
                        Operation::Div => target * x,
                    };

                    find_value(l, expected, exprs)
                }
                (Some(x), None) => {
                    // target = Const op X
                    let expected = match op {
                        Operation::Add => target - x,
                        Operation::Sub => x - target,
                        Operation::Mul => target / x,
                        Operation::Div => x / target,
                    };

                    find_value(r, expected, exprs)
                }
                _ => None,
            }
        }
        _ => None,
    }
}

fn eval(key: &str, var: Option<&str>, exprs: &Expressions) -> Option<Int> {
    if Some(key) == var {
        return None;
    }
    let val = exprs.get(key)?;
    match val {
        Value::Const(x) => Some(*x),
        Value::Expression(l, op, r) => {
            let l_val = eval(l.as_str(), var, exprs)?;
            let r_val = eval(r.as_str(), var, exprs)?;
            let calc = match op {
                Operation::Add => l_val + r_val,
                Operation::Sub => l_val - r_val,
                Operation::Mul => l_val * r_val,
                Operation::Div => l_val / r_val,
            };
            Some(calc)
        }
    }
}
