//
// Shared Assembunny Virtual Machine for AoC 2016
// Applied to day 12, 23 and 25
//
use launcher::Result;

use std::cmp::Ordering;

type Reg = usize;
type Val = i32;

#[derive(Copy, Clone)]
enum Arg {
    Reg(Reg),
    Value(Val),
}

#[derive(Copy, Clone)]
enum Op {
    Cpy(Arg, Arg),
    Inc(Reg),
    Dec(Reg),
    Jnz(Arg, Arg),
    Tgl(Reg),
    Out(Arg),
}

impl Op {
    fn parse(s: &str) -> Result<Self> {
        let tokens = s.split(' ').collect::<Vec<&str>>();
        match tokens[0] {
            "cpy" => Self::parse_cpy(&tokens),
            "inc" => Self::parse_inc(&tokens),
            "dec" => Self::parse_dec(&tokens),
            "jnz" => Self::parse_jnz(&tokens),
            "tgl" => Self::parse_tgl(&tokens),
            "out" => Self::parse_out(&tokens),
            _ => Err(format!("unknown instruction `{}`", tokens[0]).into()),
        }
    }

    fn parse_out(tokens: &[&str]) -> Result<Self> {
        Ok(Self::Out(Self::parse_arg(Self::token(tokens, 1)?)?))
    }

    fn parse_tgl(tokens: &[&str]) -> Result<Self> {
        Ok(Self::Tgl(Self::parse_reg(Self::token(tokens, 1)?)?))
    }

    fn parse_inc(tokens: &[&str]) -> Result<Self> {
        Ok(Self::Inc(Self::parse_reg(Self::token(tokens, 1)?)?))
    }

    fn parse_dec(tokens: &[&str]) -> Result<Self> {
        Ok(Self::Dec(Self::parse_reg(Self::token(tokens, 1)?)?))
    }

    fn parse_cpy(tokens: &[&str]) -> Result<Self> {
        let arg1 = Self::parse_arg(Self::token(tokens, 1)?)?;
        let arg2 = Self::parse_arg(Self::token(tokens, 2)?)?;
        Ok(Self::Cpy(arg1, arg2))
    }

    fn parse_jnz(tokens: &[&str]) -> Result<Self> {
        let arg1 = Self::parse_arg(Self::token(tokens, 1)?)?;
        let arg2 = Self::parse_arg(Self::token(tokens, 2)?)?;
        Ok(Self::Jnz(arg1, arg2))
    }

    fn token<'a>(tokens: &[&'a str], idx: usize) -> Result<&'a str> {
        let missing = || format!("missing argument in `{}`", tokens.join(" "));
        Ok(tokens.get(idx).copied().ok_or_else(missing)?)
    }

    fn parse_arg(s: &str) -> Result<Arg> {
        if let Ok(val) = s.parse::<Val>() {
            Ok(Arg::Value(val))
        } else {
            let reg_idx = Self::parse_reg(s)?;
            Ok(Arg::Reg(reg_idx))
        }
    }

    fn parse_reg(s: &str) -> Result<Reg> {
        match s {
            "a" => Ok(0),
            "b" => Ok(1),
            "c" => Ok(2),
            "d" => Ok(3),
            _ => Err(format!("unknown register `{s}`").into()),
        }
    }
}

pub struct Machine {
    reg: [i32; 4],
    pc: usize,
    program: Vec<Op>,
    output_buf: Vec<Val>,
}

impl Machine {
    pub fn with_lines(lines: &[String]) -> Result<Self> {
        let program = lines.iter().map(|s| Op::parse(s)).collect::<Result<_>>()?;
        Ok(Self::with_program(program))
    }

    fn with_program(program: Vec<Op>) -> Self {
        Self {
            reg: [0; 4],
            pc: 0,
            program,
            output_buf: Vec::with_capacity(1000),
        }
    }

    pub fn get_output_buf(&self) -> &Vec<Val> {
        &self.output_buf
    }

    pub fn run(&mut self) {
        while self.is_running() {
            self.do_step()
        }
    }

    pub fn is_running(&self) -> bool {
        self.pc < self.program.len()
    }

    pub fn do_step(&mut self) {
        match self.program[self.pc] {
            Op::Cpy(src, dest) => self.op_copy(src, dest),
            Op::Inc(reg) => self.op_inc(reg),
            Op::Dec(reg) => self.op_dec(reg),
            Op::Jnz(value, offset) => self.op_jnz(value, offset),
            Op::Tgl(reg) => self.op_tgl(reg),
            Op::Out(value) => self.op_out(value),
        }
    }

    pub fn reset(&mut self) {
        self.pc = 0;
        self.reg.iter_mut().for_each(|reg| *reg = 0);
        self.output_buf.clear();
    }

    fn op_out(&mut self, value: Arg) {
        let val = self.value(value);
        self.output_buf.push(val);
        self.pc += 1;
    }

    fn op_tgl(&mut self, reg: Reg) {
        if let Some(pos) = self.offset_pointer(self.reg[reg]) {
            match self.program[pos] {
                Op::Cpy(src, dest) => self.program[pos] = Op::Jnz(src, dest),
                Op::Inc(reg) => self.program[pos] = Op::Dec(reg),
                Op::Dec(reg) | Op::Tgl(reg) => self.program[pos] = Op::Inc(reg),
                Op::Jnz(value, offset) => self.program[pos] = Op::Cpy(value, offset),
                Op::Out(_) => {}
            }
        }
        self.pc += 1;
    }

    fn op_inc(&mut self, reg: Reg) {
        self.reg[reg] += 1;
        self.pc += 1;
    }

    fn op_dec(&mut self, reg: Reg) {
        self.reg[reg] -= 1;
        self.pc += 1;
    }

    fn op_copy(&mut self, src: Arg, dest: Arg) {
        match (src, dest) {
            (Arg::Value(value), Arg::Reg(reg_idx)) => self.reg[reg_idx] = value,
            (Arg::Reg(src_reg_idx), Arg::Reg(reg_idx)) => self.reg[reg_idx] = self.reg[src_reg_idx],
            _ => {
                // invalid operation, just ignore
            }
        }
        self.pc += 1;
    }

    fn op_jnz(&mut self, val: Arg, offset: Arg) {
        let value = self.value(val);
        if value != 0 {
            let offset = self.value(offset);
            if let Some(new_pc) = self.offset_pointer(offset) {
                self.pc = new_pc;
                return;
            }
        }
        self.pc += 1;
    }

    fn value(&self, arg: Arg) -> Val {
        match arg {
            Arg::Value(v) => v,
            Arg::Reg(idx) => self.reg[idx],
        }
    }

    fn offset_pointer(&self, offset: Val) -> Option<usize> {
        match offset.cmp(&0) {
            Ordering::Equal => Some(self.pc),
            Ordering::Greater => {
                let position = offset as usize + self.pc;
                if position < self.program.len() {
                    Some(position)
                } else {
                    None
                }
            }
            Ordering::Less => {
                let offset = (-offset) as usize;
                if offset < self.pc {
                    Some(self.pc - offset)
                } else {
                    None
                }
            }
        }
    }

    pub fn reg_a(&self) -> Val {
        self.reg[0]
    }

    pub fn set_reg_a(&mut self, value: Val) {
        self.reg[0] = value
    }

    pub fn set_reg_c(&mut self, value: Val) {
        self.reg[2] = value
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn machine_reset() {
        let mut vm = Machine::with_program(Vec::new());
        vm.reg
            .iter_mut()
            .enumerate()
            .for_each(|(i, val)| *val = i as i32 + 1);
        vm.pc = 123;
        vm.output_buf.push(123);
        assert_ne!(vm.pc, 0);
        assert!(!vm.output_buf.is_empty());
        vm.reg.iter().for_each(|val| assert_ne!(*val, 0));
        vm.reset();
        assert_eq!(vm.pc, 0);
        assert!(vm.output_buf.is_empty());
        vm.reg.iter().for_each(|val| assert_eq!(*val, 0));
    }
}
