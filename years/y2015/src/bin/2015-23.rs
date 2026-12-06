use launcher::{ExitCode, Result};

fn main() -> ExitCode {
    launcher::run("Day 23: Opening the Turing Lock", parse, part1, part2)
}

#[derive(Debug, Copy, Clone)]
enum Instruction {
    Hlf(usize),
    Tpl(usize),
    Inc(usize),
    Jmp(isize),
    Jie(usize, isize),
    Jio(usize, isize),
}

impl Instruction {
    fn from_str(s: &str) -> Result<Self> {
        let (instr, param) = s
            .split_once(' ')
            .ok_or_else(|| format!("incorrect instruction `{s}`"))?;
        Ok(match instr {
            "hlf" => Self::Hlf(Self::parse_reg(param)?),
            "tpl" => Self::Tpl(Self::parse_reg(param)?),
            "inc" => Self::Inc(Self::parse_reg(param)?),
            "jmp" => Self::Jmp(Self::parse_offset(param)?),
            "jie" => {
                let (reg, offs) = Self::parse_reg_offset(param)?;
                Self::Jie(reg, offs)
            }
            "jio" => {
                let (reg, offs) = Self::parse_reg_offset(param)?;
                Self::Jio(reg, offs)
            }
            _ => return Err(format!("unexpected instruction `{s}`").into()),
        })
    }

    fn parse_reg(s: &str) -> Result<usize> {
        match s {
            "a" => Ok(0),
            "b" => Ok(1),
            _ => Err(format!("unexpected register name `{s}`").into()),
        }
    }

    fn parse_offset(s: &str) -> Result<isize> {
        s.parse()
            .map_err(|_| format!("signed value expected for offset value, not `{s}`").into())
    }

    fn parse_reg_offset(s: &str) -> Result<(usize, isize)> {
        let (reg, offs) = s
            .split_once(", ")
            .ok_or_else(|| format!("invalid format of <reg, offset> arguments `{s}`"))?;
        Ok((Self::parse_reg(reg)?, Self::parse_offset(offs)?))
    }
}

struct Computer {
    pc: usize, // program counter
    register: [usize; 2],
    memory: Vec<Instruction>,
}

impl Computer {
    fn with_program(memory: Vec<Instruction>) -> Self {
        Self {
            pc: 0,
            register: [0usize; 2],
            memory,
        }
    }

    fn run(&mut self) {
        while self.pc < self.memory.len() {
            let inst = self.memory[self.pc];
            self.do_instruction(inst);
        }
    }

    fn do_instruction(&mut self, inst: Instruction) {
        match inst {
            Instruction::Hlf(reg) => {
                self.register[reg] >>= 1;
                self.pc += 1;
            }
            Instruction::Tpl(reg) => {
                self.register[reg] *= 3;
                self.pc += 1;
            }
            Instruction::Inc(reg) => {
                self.register[reg] += 1;
                self.pc += 1;
            }
            Instruction::Jmp(offset) => {
                self.pc = (self.pc as isize + offset) as usize;
            }
            Instruction::Jie(reg, offset) => {
                if self.register[reg].is_multiple_of(2) {
                    self.pc = (self.pc as isize + offset) as usize;
                } else {
                    self.pc += 1;
                }
            }
            Instruction::Jio(reg, offset) => {
                if self.register[reg] == 1 {
                    self.pc = (self.pc as isize + offset) as usize;
                } else {
                    self.pc += 1;
                }
            }
        }
    }

    fn reg_b(&self) -> usize {
        self.register[1]
    }
}

fn parse(input: &str) -> Result<Vec<Instruction>> {
    input.lines().map(Instruction::from_str).collect()
}

fn part1(program: &[Instruction]) -> Result<usize> {
    let mut computer = Computer::with_program(program.to_vec());
    computer.run();
    Ok(computer.reg_b())
}

fn part2(program: &[Instruction]) -> Result<usize> {
    let mut computer = Computer::with_program(program.to_vec());
    computer.register[0] = 1;
    computer.run();
    Ok(computer.reg_b())
}
