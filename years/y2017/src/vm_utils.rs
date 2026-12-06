use launcher::Result;

use std::str::FromStr;

pub type Register = usize;
pub type Value = i64;

#[derive(Clone, Copy)]
pub enum OpValue {
    Val(Value),
    Reg(Register),
}

#[derive(Clone, Copy)]
pub enum Op {
    Snd(OpValue),
    Set(Register, OpValue),
    Add(Register, OpValue),
    Sub(Register, OpValue),
    Mul(Register, OpValue),
    Mod(Register, OpValue),
    Rcv(Register),
    Jgz(OpValue, OpValue),
    Jnz(OpValue, OpValue),
}

impl FromStr for Op {
    type Err = launcher::Error;

    fn from_str(s: &str) -> Result<Self> {
        let tokens = s.split(' ').collect::<Vec<&str>>();
        let token = |idx: usize| {
            let missing = || format!("missing operand in `{s}`");
            tokens.get(idx).copied().ok_or_else(missing)
        };
        let reg = |idx| Self::parse_reg(token(idx)?);
        let op_value = |idx| Self::parse_op_value(token(idx)?);
        Ok(match tokens[0] {
            "snd" => Self::Snd(op_value(1)?),
            "set" => Self::Set(reg(1)?, op_value(2)?),
            "add" => Self::Add(reg(1)?, op_value(2)?),
            "sub" => Self::Sub(reg(1)?, op_value(2)?),
            "mul" => Self::Mul(reg(1)?, op_value(2)?),
            "mod" => Self::Mod(reg(1)?, op_value(2)?),
            "rcv" => Self::Rcv(reg(1)?),
            "jgz" => Self::Jgz(op_value(1)?, op_value(2)?),
            "jnz" => Self::Jnz(op_value(1)?, op_value(2)?),
            command => return Err(format!("unknown command `{command}`").into()),
        })
    }
}

impl Op {
    fn parse_op_value(s: &str) -> Result<OpValue> {
        if let Ok(val) = s.parse::<Value>() {
            Ok(OpValue::Val(val))
        } else {
            Ok(OpValue::Reg(Self::parse_reg(s)?))
        }
    }

    fn parse_reg(s: &str) -> Result<Register> {
        match s.parse::<char>() {
            Ok(ch @ 'a'..='z') => Ok((ch as u8 - b'a') as usize),
            _ => Err(format!("register `{s}` is not a lowercase letter").into()),
        }
    }
}
