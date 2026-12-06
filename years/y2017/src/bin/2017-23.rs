use launcher::{ExitCode, Result};
use y2017::vm_utils::{Op, OpValue, Value};

fn main() -> ExitCode {
    launcher::run("Day 23: Coprocessor Conflagration", parse, part1, part2)
}

// Most of this code is copy-paste from the day 18
// TODO: find the way to generalize Virtual Machine
struct Machine<'a> {
    register: [Value; 26],
    pc: usize,
    ops: &'a [Op],
    mul_cnt: usize,
}

impl<'a> Machine<'a> {
    fn new(ops: &'a [Op]) -> Self {
        Self {
            register: [0; 26],
            pc: 0,
            ops,
            mul_cnt: 0,
        }
    }

    fn run(&mut self) {
        while self.pc < self.ops.len() {
            match &self.ops[self.pc] {
                Op::Set(reg, op_value) => self.op_set(*reg, op_value),
                Op::Sub(reg, op_value) => self.op_sub(*reg, op_value),
                Op::Mul(reg, op_value) => self.op_mul(*reg, op_value),
                Op::Jnz(op_value, offset) => self.op_jnz(op_value, offset),
                _ => panic!("Unsupported operation"),
            }
        }
    }

    fn get_value(&self, op_value: &OpValue) -> Value {
        match op_value {
            OpValue::Reg(reg) => self.register[*reg],
            OpValue::Val(val) => *val,
        }
    }

    fn pc_offset(&mut self, offset: Value) {
        if offset > 0 {
            self.pc += offset as usize;
        } else {
            let offset = (-offset) as usize;
            self.pc -= offset;
        }
    }

    fn op_set(&mut self, reg: usize, op_value: &OpValue) {
        let val = self.get_value(op_value);
        self.register[reg] = val;
        self.pc += 1;
    }

    fn op_sub(&mut self, reg: usize, op_value: &OpValue) {
        let val = self.get_value(op_value);
        self.register[reg] -= val;
        self.pc += 1;
    }

    fn op_mul(&mut self, reg: usize, op_value: &OpValue) {
        self.mul_cnt += 1;
        let val = self.get_value(op_value);
        self.register[reg] *= val;
        self.pc += 1;
    }

    fn op_jnz(&mut self, op_value: &OpValue, offset: &OpValue) {
        let x = self.get_value(op_value);
        if x != 0 {
            let offset = self.get_value(offset);
            self.pc_offset(offset);
        } else {
            self.pc += 1;
        }
    }
}

fn parse(input: &str) -> Result<Vec<Op>> {
    input
        .lines()
        .map(|s| match Op::from_str(s) {
            op @ (Op::Set(..) | Op::Sub(..) | Op::Mul(..) | Op::Jnz(..)) => Ok(op),
            _ => Err(format!("unsupported operation `{s}`").into()),
        })
        .collect()
}

fn part1(ops: &[Op]) -> Result<usize> {
    let mut vm = Machine::new(ops);
    vm.run();
    Ok(vm.mul_cnt)
}

/// The program of the input rewritten by hand; it takes its start value from the first
/// instruction (`set b <number>`).
fn part2(ops: &[Op]) -> Result<Value> {
    let register_b = (b'b' - b'a') as usize;
    let start = match ops.first() {
        Some(Op::Set(reg, OpValue::Val(val))) if *reg == register_b => *val,
        _ => return Err("the program should start with `set b <number>`".into()),
    };
    // init
    let a: Value = 1;
    let mut h: Value = 0;
    let mut from: Value = start;
    let mut to: Value = from;
    if a != 0 {
        from = from * 100 + 100000;
        to = from + 17000;
    }
    // calc
    for b in (from..=to).step_by(17) {
        'first: for d in 2..b {
            'second: for e in 2..b {
                match b.cmp(&(d * e)) {
                    std::cmp::Ordering::Equal => {
                        h += 1;
                        break 'first;
                    }
                    std::cmp::Ordering::Less => {
                        break 'second;
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(h)
}
