use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 8: I Heard You Like Registers", parse, part1, part2)
}

type Value = i32;

struct Expression {
    target_reg: String,
    op_sign: Value,
    op_value: Value,
    cond_reg: String,
    cond_type: String,
    cond_value: Value,
}

impl Expression {
    fn parse(s: &str) -> Result<Self> {
        let tokens = s.split(' ').collect::<Vec<&str>>();
        if tokens.len() < 7 {
            return Err(format!("unknown instruction `{s}`").into());
        }
        let target_reg = tokens[0].to_string();
        let op_sign = if tokens[1] == "dec" { -1 } else { 1 };
        let op_value = tokens[2]
            .parse::<Value>()
            .map_err(|_| format!("integer value expected as operation argument in `{s}`"))?;
        let cond_reg = tokens[4].to_string();
        let cond_type = tokens[5].to_string();
        let cond_value = tokens[6]
            .parse::<Value>()
            .map_err(|_| format!("integer value expected as condition argument in `{s}`"))?;
        Ok(Self {
            target_reg,
            op_sign,
            op_value,
            cond_reg,
            cond_type,
            cond_value,
        })
    }
}

struct Machine {
    register: HashMap<String, Value>,
    reg_max: Value,
}

impl Machine {
    fn new() -> Self {
        Self {
            register: HashMap::new(),
            reg_max: Value::MIN,
        }
    }

    fn run(&mut self, program: &[Expression]) -> Result<()> {
        program.iter().try_for_each(|expr| self.execute(expr))
    }

    fn execute(&mut self, expr: &Expression) -> Result<()> {
        let mut reg_val = *self.register.entry(expr.target_reg.clone()).or_insert(0);

        let cond_reg_val = *self.register.entry(expr.cond_reg.clone()).or_insert(0);
        let val = expr.cond_value;
        let cond_val = match expr.cond_type.as_str() {
            ">" => cond_reg_val > val,
            ">=" => cond_reg_val >= val,
            "<" => cond_reg_val < val,
            "<=" => cond_reg_val <= val,
            "==" => cond_reg_val == val,
            "!=" => cond_reg_val != val,
            _ => return Err(format!("unexpected condition `{}`", expr.cond_type).into()),
        };
        if cond_val {
            reg_val += expr.op_sign * expr.op_value;
            self.register.insert(expr.target_reg.clone(), reg_val);
        }
        self.reg_max = self.reg_max.max(reg_val);
        Ok(())
    }

    fn largest_reg_value(&self) -> Value {
        self.register
            .values()
            .copied()
            .max()
            .expect("Registers set shouldn't be empty")
    }
}

fn parse(input: &str) -> Result<Vec<Expression>> {
    let expressions = input
        .lines()
        .map(Expression::parse)
        .collect::<Result<Vec<Expression>>>()?;
    if expressions.is_empty() {
        return Err("no instructions".into());
    }
    Ok(expressions)
}

fn part1(expressions: &[Expression]) -> Result<Value> {
    let mut machine = Machine::new();
    machine.run(expressions)?;
    Ok(machine.largest_reg_value())
}

fn part2(expressions: &[Expression]) -> Result<Value> {
    let mut machine = Machine::new();
    machine.run(expressions)?;
    Ok(machine.reg_max)
}
