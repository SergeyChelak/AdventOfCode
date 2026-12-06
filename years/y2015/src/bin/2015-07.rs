use launcher::{ExitCode, Result};

use std::collections::HashMap;

fn main() -> ExitCode {
    launcher::run("Day 7: Some Assembly Required", parse, part1, part2)
}

type Int = u16;
type Memo = HashMap<String, Int>;

enum Argument {
    Const(Int),
    Token(String),
}

impl Argument {
    fn from_str(s: &str) -> Self {
        if let Ok(value) = s.parse::<Int>() {
            Argument::Const(value)
        } else {
            Argument::Token(s.to_string())
        }
    }
}

enum Token {
    Value(Argument),
    Function(String, Vec<Argument>),
}

struct Interpreter {
    tokens: HashMap<String, Token>,
}

impl Interpreter {
    pub fn with_commands(lines: &[String]) -> Result<Self> {
        Ok(Self {
            tokens: Self::parse_lines(lines)?,
        })
    }

    fn parse_lines(lines: &[String]) -> Result<HashMap<String, Token>> {
        lines
            .iter()
            .map(|line| Self::parse_line(line))
            .collect::<Result<HashMap<String, Token>>>()
    }

    fn parse_line(line: &str) -> Result<(String, Token)> {
        let components = line.split(' ').collect::<Vec<&str>>();
        let count = components.len();
        if count < 2 || components[count - 2] != "->" {
            return Err(format!("invalid expression `{line}`").into());
        }
        let token_name = components.last().expect("Input line shouldn't be empty");
        let token = match count {
            3 => Self::parse_assign(&components),
            4 => Self::parse_unary(&components),
            5 => Self::parse_binary(&components),
            _ => return Err(format!("invalid expression `{line}`").into()),
        };
        Ok((token_name.to_string(), token))
    }

    fn parse_assign(comp: &[&str]) -> Token {
        let arg = Argument::from_str(comp[0]);
        Token::Value(arg)
    }

    fn parse_unary(comp: &[&str]) -> Token {
        let fn_name = comp[0].to_string();
        let arg = Argument::from_str(comp[1]);
        Token::Function(fn_name, vec![arg])
    }

    fn parse_binary(comp: &[&str]) -> Token {
        let arg1 = Argument::from_str(comp[0]);
        let fn_name = comp[1].to_string();
        let arg2 = Argument::from_str(comp[2]);
        Token::Function(fn_name, vec![arg1, arg2])
    }

    pub fn get_signal(&self, wire: &str) -> Result<Int> {
        let mut memo: Memo = HashMap::new();
        self.eval(wire, &mut memo)
    }

    fn eval(&self, name: &str, memo: &mut Memo) -> Result<Int> {
        if let Some(value) = memo.get(name) {
            return Ok(*value);
        }
        let Some(token) = self.tokens.get(name) else {
            return Err(format!("token `{name}` not found").into());
        };
        let value = match token {
            Token::Value(arg) => self.eval_arg(arg, memo)?,
            Token::Function(fn_name, args) => {
                let params = args
                    .iter()
                    .map(|arg| self.eval_arg(arg, memo))
                    .collect::<Result<Vec<Int>>>()?;
                Self::compute(fn_name, &params)?
            }
        };
        memo.insert(name.to_string(), value);
        Ok(value)
    }

    fn eval_arg(&self, arg: &Argument, memo: &mut Memo) -> Result<Int> {
        match arg {
            Argument::Const(v) => Ok(*v),
            Argument::Token(other) => self.eval(other, memo),
        }
    }

    fn compute(fn_name: &str, params: &[Int]) -> Result<Int> {
        let value = match (fn_name, params) {
            ("AND", [a, b]) => a & b,
            ("OR", [a, b]) => a | b,
            ("NOT", [a, ..]) => !a,
            ("RSHIFT", [a, b]) => a >> b,
            ("LSHIFT", [a, b]) => a << b,
            _ => {
                let count = params.len();
                return Err(format!("unknown function `{fn_name}` of {count} arguments").into());
            }
        };
        Ok(value)
    }
}

fn parse(input: &str) -> Result<Vec<String>> {
    Ok(input.lines().map(str::to_string).collect())
}

fn part1(lines: &[String]) -> Result<Int> {
    let interp = Interpreter::with_commands(lines)?;
    interp.get_signal("a")
}

fn part2(lines: &[String]) -> Result<Int> {
    let interp = Interpreter::with_commands(lines)?;
    let signal = interp.get_signal("a")?;
    let mut interp = Interpreter::with_commands(lines)?;
    interp
        .tokens
        .insert("b".to_string(), Token::Value(Argument::Const(signal)));
    interp.get_signal("a")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() -> Result<()> {
        let input = [
            "123 -> x",
            "456 -> y",
            "x AND y -> d",
            "x OR y -> e",
            "x LSHIFT 2 -> f",
            "y RSHIFT 2 -> g",
            "NOT x -> h",
            "NOT y -> i",
        ]
        .iter()
        .map(|x| x.to_string())
        .collect::<Vec<String>>();
        let interpreter = Interpreter::with_commands(&input)?;
        assert_eq!(interpreter.get_signal("d")?, 72);
        assert_eq!(interpreter.get_signal("e")?, 507);
        assert_eq!(interpreter.get_signal("f")?, 492);
        assert_eq!(interpreter.get_signal("g")?, 114);
        assert_eq!(interpreter.get_signal("h")?, 65412);
        assert_eq!(interpreter.get_signal("i")?, 65079);
        assert_eq!(interpreter.get_signal("x")?, 123);
        assert_eq!(interpreter.get_signal("y")?, 456);
        Ok(())
    }
}
